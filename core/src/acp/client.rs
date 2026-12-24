//! The ACP client: one `agy acp` child, JSON-RPC over its stdio.
//!
//! Design: a reader thread owns stdout and routes replies to waiting callers
//! (control requests) or to the bounded event queue (prompt turns). Requests
//! from the agent are answered on the spot without blocking: every permission
//! request is denied and every unsupported method gets JSON-RPC `-32601`.
//! A separate writer thread owns stdin and drains a bounded queue, so a child
//! that stops reading can never block the reader, cancel or shutdown.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{self, BufRead, BufReader, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Stdio};
use std::str;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::error::AcpError;
use super::types::{
    CONFIG_MODE, CONFIG_MODEL, CONFIG_THOUGHT_LEVEL, ConfigValue, InitializeResult,
    PROTOCOL_VERSION, PromptEvent, PromptOutcome, PromptRequest, SessionConfigOption, SessionSetup,
    SessionUpdate, TextContent, parse_prompt_outcome, parse_session_update,
};
use crate::agy::ACP_SUBCOMMAND;
use crate::process::{ProcessTree, hidden_command};

const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(120);
const DEFAULT_PROMPT_TIMEOUT: Duration = Duration::from_secs(600);
const DEFAULT_SHUTDOWN_GRACE: Duration = Duration::from_secs(3);

/// Maximum length of one stdout line from the agent. A longer line closes the
/// connection with [`AcpError::LineTooLong`].
pub const MAX_AGENT_LINE_BYTES: usize = 8 * 1024 * 1024;

const WRITE_QUEUE_CAPACITY: usize = 64;
const CONTROL_RESERVE: usize = 64;
const EVENT_QUEUE_CAPACITY: usize = 1024;
const CANCEL_ENQUEUE_TIMEOUT: Duration = Duration::from_secs(1);
const SHUTDOWN_POLL: Duration = Duration::from_millis(10);
/// How long killed descendants get to disappear before shutdown returns.
const TREE_EXIT_WAIT: Duration = Duration::from_millis(500);

/// How to launch and talk to `agy acp`.
#[derive(Debug, Clone)]
pub struct AcpConfig {
    /// Path to the `agy` executable.
    pub program: PathBuf,
    /// App-owned working directory for the agent. Created if missing.
    pub cwd: PathBuf,
    /// Full argument list; defaults to `["acp"]`.
    pub args: Vec<String>,
    /// Extra environment variables for the child (never credentials).
    pub env: Vec<(String, String)>,
    /// Timeout for control requests (initialize, session setup, ...).
    pub request_timeout: Duration,
    /// Timeout for one prompt event, so a hung turn cannot block forever.
    pub prompt_timeout: Duration,
    /// How long shutdown waits before killing the child.
    pub shutdown_grace: Duration,
    /// Whether everything the agent starts dies with it. False during sign-in:
    /// the browser it opens may be its descendant, and it belongs to the user.
    pub owns_descendants: bool,
}

impl AcpConfig {
    pub fn new(program: impl Into<PathBuf>, cwd: impl Into<PathBuf>) -> Self {
        AcpConfig {
            program: program.into(),
            cwd: cwd.into(),
            args: vec![ACP_SUBCOMMAND.to_string()],
            env: Vec::new(),
            request_timeout: DEFAULT_REQUEST_TIMEOUT,
            prompt_timeout: DEFAULT_PROMPT_TIMEOUT,
            shutdown_grace: DEFAULT_SHUTDOWN_GRACE,
            owns_descendants: true,
        }
    }

    /// For a short-lived client that only runs `authenticate`. Closing it ends
    /// the agent but leaves the browser it opened alone.
    pub fn for_sign_in(mut self, wait: Duration) -> Self {
        self.request_timeout = wait;
        self.owns_descendants = false;
        self
    }

    pub fn with_timeouts(mut self, request: Duration, prompt: Duration) -> Self {
        self.request_timeout = request;
        self.prompt_timeout = prompt;
        self
    }

    pub fn with_shutdown_grace(mut self, grace: Duration) -> Self {
        self.shutdown_grace = grace;
        self
    }
}

/// Events produced by the reader thread for prompt turns.
#[derive(Debug)]
enum AcpEvent {
    Update {
        request_id: u64,
        session_id: String,
        update: SessionUpdate,
    },
    PromptFinished {
        request_id: u64,
        outcome: Result<PromptOutcome, AcpError>,
    },
    Warning(String),
}

/// Why the reader stopped reading stdout.
#[derive(Debug, Clone)]
enum CloseInfo {
    Eof,
    Io(String),
    LineTooLong { limit: usize },
}

impl CloseInfo {
    fn to_error(&self) -> AcpError {
        match self {
            CloseInfo::Eof => AcpError::Crashed("agent closed its output".into()),
            CloseInfo::Io(message) => {
                AcpError::Crashed(format!("agent output read failed: {message}"))
            }
            CloseInfo::LineTooLong { limit } => AcpError::LineTooLong { limit: *limit },
        }
    }
}

/// Bounded queue from callers to the writer thread that owns stdin.
#[derive(Debug)]
struct WriterQueue {
    state: Mutex<WriterState>,
    changed: Condvar,
}

#[derive(Debug)]
struct WriterState {
    queue: VecDeque<Value>,
    closing: bool,
    closed: bool,
}

impl WriterQueue {
    fn new() -> Self {
        WriterQueue {
            state: Mutex::new(WriterState {
                queue: VecDeque::new(),
                closing: false,
                closed: false,
            }),
            changed: Condvar::new(),
        }
    }

    /// Queue a message, waiting for space only until `deadline`.
    fn push_until(&self, message: Value, deadline: Instant) -> Result<(), AcpError> {
        let mut state = lock(&self.state);
        loop {
            if state.closing || state.closed {
                return Err(AcpError::Crashed("agent stdin is closed".into()));
            }
            if state.queue.len() < WRITE_QUEUE_CAPACITY {
                state.queue.push_back(message);
                self.changed.notify_all();
                return Ok(());
            }
            let now = Instant::now();
            if now >= deadline {
                return Err(AcpError::Timeout {
                    what: "agent write queue",
                });
            }
            let (guard, _) = self
                .changed
                .wait_timeout(state, deadline - now)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            state = guard;
        }
    }

    /// Queue without ever blocking. Used to answer the agent and to cancel, so
    /// it may use a reserve that ordinary requests cannot fill.
    fn try_push(&self, message: Value) -> bool {
        let mut state = lock(&self.state);
        if state.closing
            || state.closed
            || state.queue.len() >= WRITE_QUEUE_CAPACITY + CONTROL_RESERVE
        {
            return false;
        }
        state.queue.push_back(message);
        self.changed.notify_all();
        true
    }

    /// Graceful close: the writer drains what is queued, then drops stdin.
    fn close(&self) {
        let mut state = lock(&self.state);
        state.closing = true;
        self.changed.notify_all();
    }

    fn take_next(&self) -> Option<Value> {
        let mut state = lock(&self.state);
        loop {
            if let Some(message) = state.queue.pop_front() {
                self.changed.notify_all();
                return Some(message);
            }
            if state.closing || state.closed {
                return None;
            }
            state = self
                .changed
                .wait(state)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
    }

    fn mark_closed(&self) {
        let mut state = lock(&self.state);
        state.closed = true;
        state.closing = true;
        self.changed.notify_all();
    }
}

/// Bounded queue from the reader thread to the active `PromptStream`.
#[derive(Debug)]
struct EventQueue {
    state: Mutex<EventState>,
    ready: Condvar,
}

#[derive(Debug)]
struct EventState {
    events: VecDeque<AcpEvent>,
    closed: Option<CloseInfo>,
    overflow: bool,
}

enum EventPop {
    Event(AcpEvent),
    Closed(CloseInfo),
    Overflow,
    Timeout,
}

impl EventQueue {
    fn new() -> Self {
        EventQueue {
            state: Mutex::new(EventState {
                events: VecDeque::new(),
                closed: None,
                overflow: false,
            }),
            ready: Condvar::new(),
        }
    }

    /// Never blocks the reader: on overflow it records the condition and
    /// drops the event, so permission answers and shutdown keep working.
    fn push(&self, event: AcpEvent) -> bool {
        let mut state = lock(&self.state);
        if state.closed.is_some() || state.overflow {
            return false;
        }
        if state.events.len() >= EVENT_QUEUE_CAPACITY {
            state.overflow = true;
            self.ready.notify_all();
            return false;
        }
        state.events.push_back(event);
        self.ready.notify_one();
        true
    }

    fn close(&self, info: CloseInfo) {
        let mut state = lock(&self.state);
        if state.closed.is_none() {
            state.closed = Some(info);
        }
        self.ready.notify_all();
    }

    fn pop(&self, deadline: Instant) -> EventPop {
        let mut state = lock(&self.state);
        loop {
            if state.overflow {
                return EventPop::Overflow;
            }
            if let Some(event) = state.events.pop_front() {
                return EventPop::Event(event);
            }
            if let Some(info) = &state.closed {
                return EventPop::Closed(info.clone());
            }
            let now = Instant::now();
            if now >= deadline {
                return EventPop::Timeout;
            }
            let (guard, _) = self
                .ready
                .wait_timeout(state, deadline - now)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            state = guard;
        }
    }

    fn discard_prompt(&self, request_id: u64, clear_overflow: bool) {
        let mut state = lock(&self.state);
        state.events.retain(|event| match event {
            AcpEvent::Update { request_id: id, .. } => *id != request_id,
            AcpEvent::PromptFinished { request_id: id, .. } => *id != request_id,
            AcpEvent::Warning(_) => true,
        });
        if clear_overflow {
            state.overflow = false;
        }
        self.ready.notify_all();
    }
}

#[derive(Debug, Default)]
struct PromptState {
    active: Option<u64>,
    ids: HashSet<u64>,
    /// Cancelled turns the agent has not closed yet. Their late updates carry
    /// no turn id, so nothing is attributed to a new turn until they close.
    cancelled: HashSet<u64>,
}

/// State shared with the reader and writer threads.
#[derive(Debug)]
struct Shared {
    writer: WriterQueue,
    events: EventQueue,
    pending: Mutex<HashMap<u64, Sender<Result<Value, AcpError>>>>,
    prompts: Mutex<PromptState>,
    next_id: AtomicU64,
}

impl Shared {
    fn next_id(&self) -> u64 {
        self.next_id.fetch_add(1, Ordering::Relaxed)
    }

    fn active_prompt(&self) -> Option<u64> {
        lock(&self.prompts).active
    }

    /// The turn that an incoming update belongs to, if that is certain.
    fn update_target(&self) -> Option<u64> {
        let prompts = lock(&self.prompts);
        prompts.active.filter(|_| prompts.cancelled.is_empty())
    }

    /// True if `request_id` closes a turn that was cancelled earlier.
    fn close_cancelled(&self, request_id: u64) -> bool {
        lock(&self.prompts).cancelled.remove(&request_id)
    }

    fn start_prompt(&self, request_id: u64) -> Result<(), AcpError> {
        let mut prompts = lock(&self.prompts);
        if let Some(active) = prompts.active {
            return Err(AcpError::Busy(format!(
                "prompt request {active} is still running"
            )));
        }
        prompts.active = Some(request_id);
        prompts.ids.insert(request_id);
        Ok(())
    }

    fn is_prompt_active(&self, request_id: u64) -> bool {
        lock(&self.prompts).ids.contains(&request_id)
    }

    /// Mark a prompt response as routed; true if `id` was a prompt request.
    fn finish_prompt(&self, request_id: u64) -> bool {
        let mut prompts = lock(&self.prompts);
        let known = prompts.ids.remove(&request_id);
        if prompts.active == Some(request_id) {
            prompts.active = None;
        }
        known
    }

    fn unregister_prompt(&self, request_id: u64) -> bool {
        let mut prompts = lock(&self.prompts);
        prompts.ids.remove(&request_id);
        let was_active = prompts.active == Some(request_id);
        if was_active {
            prompts.active = None;
        }
        was_active
    }

    /// Cancel and unregister an active prompt without blocking on the writer.
    fn cancel_prompt(&self, request_id: u64, session_id: &str) {
        let was_active = self.unregister_prompt(request_id);
        if was_active {
            lock(&self.prompts).cancelled.insert(request_id);
            let _ = self.writer.try_push(json!({
                "jsonrpc": "2.0",
                "method": "session/cancel",
                "params": { "sessionId": session_id },
            }));
            self.events.discard_prompt(request_id, true);
        } else {
            self.events.discard_prompt(request_id, false);
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // A panic in another thread must not make the tutor unable to talk.
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A running ACP connection. Dropping it shuts the child down.
#[derive(Debug)]
pub struct AcpClient {
    shared: Arc<Shared>,
    reader: Option<JoinHandle<()>>,
    writer: Option<JoinHandle<()>>,
    child: Option<Child>,
    tree: Option<ProcessTree>,
    request_timeout: Duration,
    prompt_timeout: Duration,
    shutdown_grace: Duration,
}

/// Ends the blocking calls of one client from another thread. The client is
/// then unusable; dropping it ends the agent process.
#[derive(Clone, Debug)]
pub struct Interrupt(Arc<Shared>);

impl Interrupt {
    pub fn fire(&self) {
        // Closing the writer first refuses requests that are not registered yet.
        self.0.writer.close();
        finish_reader(&self.0, CloseInfo::Eof);
    }
}

impl AcpClient {
    pub fn interrupt(&self) -> Interrupt {
        Interrupt(Arc::clone(&self.shared))
    }

    /// Spawn `<program> acp` with piped stdio and no console window on Windows.
    pub fn launch(config: AcpConfig) -> Result<Self, AcpError> {
        std::fs::create_dir_all(&config.cwd)?;
        let mut command = hidden_command(&config.program);
        command
            .args(&config.args)
            .current_dir(&config.cwd)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        for (key, value) in &config.env {
            command.env(key, value);
        }
        let mut child = command.spawn().map_err(|err| match err.kind() {
            ErrorKind::NotFound => AcpError::NotInstalled,
            _ => AcpError::Io(err),
        })?;

        let attached = if config.owns_descendants {
            ProcessTree::attach(&child).map(Some)
        } else {
            Ok(None)
        };
        let tree = match attached {
            Ok(tree) => tree,
            Err(err) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(AcpError::Io(err));
            }
        };

        let (stdin, stdout) = match (child.stdin.take(), child.stdout.take()) {
            (Some(stdin), Some(stdout)) => (stdin, stdout),
            _ => {
                if let Some(tree) = &tree {
                    let _ = tree.kill();
                }
                let _ = child.kill();
                let _ = child.wait();
                return Err(AcpError::Protocol(
                    "agent process was spawned without stdio pipes".into(),
                ));
            }
        };

        let shared = Arc::new(Shared {
            writer: WriterQueue::new(),
            events: EventQueue::new(),
            pending: Mutex::new(HashMap::new()),
            prompts: Mutex::new(PromptState::default()),
            next_id: AtomicU64::new(0),
        });
        let writer_shared = Arc::clone(&shared);
        let writer = thread::spawn(move || writer_loop(stdin, writer_shared));
        let reader_shared = Arc::clone(&shared);
        let reader = thread::spawn(move || read_loop(BufReader::new(stdout), reader_shared));

        Ok(AcpClient {
            shared,
            reader: Some(reader),
            writer: Some(writer),
            child: Some(child),
            tree,
            request_timeout: config.request_timeout,
            prompt_timeout: config.prompt_timeout,
            shutdown_grace: config.shutdown_grace,
        })
    }

    /// Process id of the child, for diagnostics.
    pub fn pid(&self) -> Option<u32> {
        self.child.as_ref().map(Child::id)
    }

    /// Whether the child is still running.
    pub fn is_running(&mut self) -> bool {
        match self.child.as_mut() {
            Some(child) => matches!(child.try_wait(), Ok(None)),
            None => false,
        }
    }

    /// Negotiate protocol version and capabilities.
    pub fn initialize(&self) -> Result<InitializeResult, AcpError> {
        let result = self.request(
            "initialize",
            json!({
                "protocolVersion": PROTOCOL_VERSION,
                "clientCapabilities": {},
                "clientInfo": {
                    "name": "tutor-core",
                    "title": "Tutor",
                    "version": env!("CARGO_PKG_VERSION"),
                },
            }),
        )?;
        let init: InitializeResult = serde_json::from_value(result)
            .map_err(|err| AcpError::Protocol(format!("bad initialize result: {err}")))?;
        if init.protocol_version != PROTOCOL_VERSION {
            return Err(AcpError::Protocol(format!(
                "agent speaks ACP version {}; this client speaks {PROTOCOL_VERSION}",
                init.protocol_version
            )));
        }
        Ok(init)
    }

    /// Complete an agent-handled sign-in, e.g. `oauth-personal`.
    ///
    /// Credentials stay inside `agy`; this only asks it to run the flow.
    pub fn authenticate(&self, method_id: &str) -> Result<(), AcpError> {
        self.request("authenticate", json!({ "methodId": method_id }))?;
        Ok(())
    }

    /// Create a session rooted at `cwd` (must be absolute).
    pub fn new_session(&self, cwd: &Path) -> Result<SessionSetup, AcpError> {
        let result = self.request(
            "session/new",
            json!({ "cwd": absolute_cwd(cwd)?, "mcpServers": [] }),
        )?;
        parse_setup(result)
    }

    /// Reopen a session without replaying history (needs the resume capability).
    pub fn resume_session(&self, session_id: &str, cwd: &Path) -> Result<SessionSetup, AcpError> {
        let result = self.request(
            "session/resume",
            json!({
                "sessionId": session_id,
                "cwd": absolute_cwd(cwd)?,
                "mcpServers": [],
            }),
        )?;
        parse_setup(result)
    }

    /// Change one session option and get the complete new option list back.
    pub fn set_config_option(
        &self,
        session_id: &str,
        config_id: &str,
        value: impl Into<ConfigValue>,
    ) -> Result<Vec<SessionConfigOption>, AcpError> {
        let value = value.into();
        let mut params = json!({
            "sessionId": session_id,
            "configId": config_id,
            "value": match &value {
                ConfigValue::Text(text) => Value::String(text.clone()),
                ConfigValue::Boolean(flag) => Value::Bool(*flag),
            },
        });
        if matches!(&value, ConfigValue::Boolean(_)) {
            params["type"] = json!("boolean");
        }
        let result = self.request("session/set_config_option", params)?;
        parse_config_options(&result)
    }

    /// Select the model (`model` option).
    pub fn set_model(
        &self,
        session_id: &str,
        model: &str,
    ) -> Result<Vec<SessionConfigOption>, AcpError> {
        self.set_config_option(session_id, CONFIG_MODEL, model)
    }

    /// Select the thinking level (`thought_level` option).
    pub fn set_thought_level(
        &self,
        session_id: &str,
        level: &str,
    ) -> Result<Vec<SessionConfigOption>, AcpError> {
        self.set_config_option(session_id, CONFIG_THOUGHT_LEVEL, level)
    }

    /// Select the session mode (`mode` option).
    pub fn set_mode(
        &self,
        session_id: &str,
        mode: &str,
    ) -> Result<Vec<SessionConfigOption>, AcpError> {
        self.set_config_option(session_id, CONFIG_MODE, mode)
    }

    /// Send a text prompt and stream the turn's events. Only one prompt may be
    /// active per client; a second one returns [`AcpError::Busy`].
    pub fn prompt(&self, session_id: &str, text: &str) -> Result<PromptStream<'_>, AcpError> {
        let request_id = self.shared.next_id();
        self.shared.start_prompt(request_id)?;
        let prompt_deadline = Instant::now() + self.prompt_timeout;
        let params = PromptRequest {
            session_id,
            prompt: vec![TextContent::from(text)],
        };
        let message = json!({
            "jsonrpc": "2.0",
            "id": request_id,
            "method": "session/prompt",
            "params": params,
        });
        let write_deadline = Instant::now() + self.request_timeout;
        if let Err(err) = self.shared.writer.push_until(message, write_deadline) {
            self.shared.unregister_prompt(request_id);
            self.shared.events.discard_prompt(request_id, true);
            return Err(err);
        }
        Ok(PromptStream {
            client: self,
            request_id,
            session_id: session_id.to_string(),
            deadline: prompt_deadline,
            finished: false,
        })
    }

    /// Ask the agent to stop the current turn (a notification, no reply).
    pub fn cancel(&self, session_id: &str) -> Result<(), AcpError> {
        self.notify("session/cancel", json!({ "sessionId": session_id }))
    }

    /// Close stdin, wait for exit, then kill the whole process tree.
    pub fn shutdown(&mut self) -> Result<(), AcpError> {
        // Dropping stdin is the protocol's graceful close: the agent sees EOF.
        // This only flags the writer; it never waits on a stdin lock.
        self.shared.writer.close();

        let mut wait_error = None;
        if let Some(mut child) = self.child.take() {
            let deadline = Instant::now() + self.shutdown_grace;
            loop {
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) if Instant::now() >= deadline => {
                        if let Some(tree) = &self.tree {
                            let _ = tree.kill();
                        }
                        let _ = child.kill();
                        let _ = child.wait();
                        break;
                    }
                    Ok(None) => thread::sleep(SHUTDOWN_POLL),
                    Err(err) => {
                        wait_error = Some(err);
                        if let Some(tree) = &self.tree {
                            let _ = tree.kill();
                        }
                        let _ = child.kill();
                        let _ = child.wait();
                        break;
                    }
                }
            }
        }

        // Also kill descendants that may still hold stdout/stdin open after
        // the child itself exited.
        let owned = self
            .tree
            .take()
            .map(|tree| tree.kill_and_wait(TREE_EXIT_WAIT))
            .is_some();
        // A surviving browser may hold the pipes open, so after a sign-in the
        // two threads are left to end by themselves instead of being joined.
        for thread in [self.writer.take(), self.reader.take()] {
            if let (true, Some(thread)) = (owned, thread) {
                let _ = thread.join();
            }
        }
        match wait_error {
            Some(err) => Err(err.into()),
            None => Ok(()),
        }
    }

    fn notify(&self, method: &str, params: Value) -> Result<(), AcpError> {
        let deadline = Instant::now() + self.request_timeout.min(CANCEL_ENQUEUE_TIMEOUT);
        self.shared.writer.push_until(
            json!({ "jsonrpc": "2.0", "method": method, "params": params }),
            deadline,
        )
    }

    fn request(&self, method: &str, params: Value) -> Result<Value, AcpError> {
        let id = self.shared.next_id();
        let (tx, rx) = mpsc::channel();
        lock(&self.shared.pending).insert(id, tx);
        let message = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        let deadline = Instant::now() + self.request_timeout;
        if let Err(err) = self.shared.writer.push_until(message, deadline) {
            lock(&self.shared.pending).remove(&id);
            return Err(err);
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(remaining) {
            Ok(result) => result,
            Err(RecvTimeoutError::Timeout) => {
                lock(&self.shared.pending).remove(&id);
                Err(AcpError::Timeout {
                    what: "agent response",
                })
            }
            Err(RecvTimeoutError::Disconnected) => Err(AcpError::Crashed(
                "agent connection closed before replying".into(),
            )),
        }
    }
}

impl Drop for AcpClient {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

/// The events of one prompt turn. Dropping it mid-turn cancels the prompt and
/// unregisters it so another prompt can start.
#[derive(Debug)]
pub struct PromptStream<'a> {
    client: &'a AcpClient,
    request_id: u64,
    session_id: String,
    deadline: Instant,
    finished: bool,
}

impl PromptStream<'_> {
    /// JSON-RPC id of the underlying `session/prompt` request.
    pub fn request_id(&self) -> u64 {
        self.request_id
    }

    /// Block for the next event; `Ok(None)` once the turn is over.
    ///
    /// The whole turn shares one absolute deadline (`prompt_timeout`), so
    /// continuous streamed events cannot extend it forever.
    pub fn next_event(&mut self) -> Result<Option<PromptEvent>, AcpError> {
        loop {
            if self.finished {
                return Ok(None);
            }
            match self.client.shared.events.pop(self.deadline) {
                EventPop::Event(event) => match event {
                    AcpEvent::Update {
                        request_id,
                        session_id,
                        update,
                    } => {
                        if request_id != self.request_id || session_id != self.session_id {
                            continue;
                        }
                        if let Some(event) = update_to_event(update) {
                            return Ok(Some(event));
                        }
                    }
                    AcpEvent::PromptFinished {
                        request_id,
                        outcome,
                    } => {
                        if request_id != self.request_id {
                            continue;
                        }
                        self.finished = true;
                        return match outcome {
                            Ok(outcome) => Ok(Some(PromptEvent::Done(outcome))),
                            Err(err) => Err(err),
                        };
                    }
                    AcpEvent::Warning(warning) => {
                        return Ok(Some(PromptEvent::Warning(warning)));
                    }
                },
                EventPop::Closed(info) => {
                    self.finished = true;
                    return Err(info.to_error());
                }
                EventPop::Overflow => {
                    self.finished = true;
                    self.client
                        .shared
                        .cancel_prompt(self.request_id, &self.session_id);
                    return Err(AcpError::Overflow {
                        capacity: EVENT_QUEUE_CAPACITY,
                    });
                }
                EventPop::Timeout => {
                    self.finished = true;
                    self.client
                        .shared
                        .cancel_prompt(self.request_id, &self.session_id);
                    return Err(AcpError::Timeout {
                        what: "prompt reply",
                    });
                }
            }
        }
    }
}

impl Drop for PromptStream<'_> {
    fn drop(&mut self) {
        let was_active = self.client.shared.is_prompt_active(self.request_id);
        if was_active {
            // Mid-turn drop: cancel and unregister, freeing the client for a
            // new prompt without blocking on the writer.
            self.client
                .shared
                .cancel_prompt(self.request_id, &self.session_id);
        } else {
            self.client.shared.unregister_prompt(self.request_id);
            self.client
                .shared
                .events
                .discard_prompt(self.request_id, false);
        }
    }
}

fn update_to_event(update: SessionUpdate) -> Option<PromptEvent> {
    match update.kind.as_str() {
        "agent_message_chunk" => update
            .text()
            .map(|text| PromptEvent::Text(text.to_string())),
        "agent_thought_chunk" => update
            .thought()
            .map(|text| PromptEvent::Thought(text.to_string())),
        "tool_call" | "tool_call_update" => Some(PromptEvent::ToolCall {
            tool_call_id: update.tool_call_id().unwrap_or_default().to_string(),
            status: update.tool_status().map(|status| status.to_string()),
            title: update.tool_title().map(|title| title.to_string()),
        }),
        "config_option_update" => update.config_options().map(PromptEvent::ConfigOptions),
        _ => None,
    }
}

fn absolute_cwd(cwd: &Path) -> Result<String, AcpError> {
    if !cwd.is_absolute() {
        return Err(AcpError::Protocol(format!(
            "session cwd must be absolute: {}",
            cwd.display()
        )));
    }
    cwd.to_str()
        .map(str::to_string)
        .ok_or_else(|| AcpError::Protocol("session cwd is not valid UTF-8".into()))
}

fn parse_setup(result: Value) -> Result<SessionSetup, AcpError> {
    serde_json::from_value(result)
        .map_err(|err| AcpError::Protocol(format!("bad session setup result: {err}")))
}

fn parse_config_options(result: &Value) -> Result<Vec<SessionConfigOption>, AcpError> {
    let options = result
        .get("configOptions")
        .cloned()
        .unwrap_or_else(|| Value::Array(Vec::new()));
    serde_json::from_value(options)
        .map_err(|err| AcpError::Protocol(format!("bad configOptions: {err}")))
}

/// Dedicated writer thread: owns stdin and drains the bounded queue.
fn writer_loop(mut stdin: ChildStdin, shared: Arc<Shared>) {
    while let Some(message) = shared.writer.take_next() {
        let result = (|| -> io::Result<()> {
            serde_json::to_writer(&mut stdin, &message)
                .map_err(|err| io::Error::new(ErrorKind::InvalidData, err))?;
            stdin.write_all(b"\n")?;
            stdin.flush()
        })();
        if result.is_err() {
            break;
        }
    }
    shared.writer.mark_closed();
    // Dropping stdin closes the pipe (EOF for the agent).
    drop(stdin);
}

enum BoundedLine {
    Eof,
    Line,
    TooLong,
}

/// Read one line without ever holding more than `limit` bytes, returning
/// `TooLong` as soon as the cap is exceeded.
fn read_line_bounded(
    reader: &mut impl BufRead,
    buf: &mut Vec<u8>,
    limit: usize,
) -> io::Result<BoundedLine> {
    buf.clear();
    loop {
        let mut to_consume = 0usize;
        let mut found_newline = false;
        let mut eof = false;
        {
            let available = reader.fill_buf()?;
            if available.is_empty() {
                eof = true;
            } else if let Some(position) = available.iter().position(|&byte| byte == b'\n') {
                if buf.len().saturating_add(position) > limit {
                    return Ok(BoundedLine::TooLong);
                }
                buf.extend_from_slice(&available[..position]);
                to_consume = position + 1;
                found_newline = true;
            } else {
                if buf.len().saturating_add(available.len()) > limit {
                    return Ok(BoundedLine::TooLong);
                }
                buf.extend_from_slice(available);
                to_consume = available.len();
            }
        }
        if eof {
            if buf.is_empty() {
                return Ok(BoundedLine::Eof);
            }
            strip_trailing_cr(buf);
            return Ok(BoundedLine::Line);
        }
        reader.consume(to_consume);
        if found_newline {
            strip_trailing_cr(buf);
            return Ok(BoundedLine::Line);
        }
    }
}

fn strip_trailing_cr(buf: &mut Vec<u8>) {
    if buf.last() == Some(&b'\r') {
        buf.pop();
    }
}

/// Read stdout until EOF or a fatal framing error, routing every message.
fn read_loop(mut stdout: impl BufRead, shared: Arc<Shared>) {
    let mut line = Vec::new();
    let close = loop {
        match read_line_bounded(&mut stdout, &mut line, MAX_AGENT_LINE_BYTES) {
            Ok(BoundedLine::Eof) => break CloseInfo::Eof,
            Ok(BoundedLine::TooLong) => {
                break CloseInfo::LineTooLong {
                    limit: MAX_AGENT_LINE_BYTES,
                };
            }
            Ok(BoundedLine::Line) => match str::from_utf8(&line) {
                Ok(text) => {
                    let trimmed = text.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    match serde_json::from_str::<Value>(trimmed) {
                        Ok(message) => handle_message(&shared, message),
                        Err(err) => push_warning(
                            &shared,
                            format!("malformed line from agent, skipped: {err}"),
                        ),
                    }
                }
                Err(err) => push_warning(
                    &shared,
                    format!("invalid UTF-8 line from agent, skipped: {err}"),
                ),
            },
            Err(err) => {
                push_warning(&shared, format!("read error from agent: {err}"));
                break CloseInfo::Io(err.to_string());
            }
        }
    };
    finish_reader(&shared, close);
}

fn finish_reader(shared: &Shared, close: CloseInfo) {
    shared.events.close(close.clone());
    let pending = std::mem::take(&mut *lock(&shared.pending));
    for (_, sender) in pending {
        let _ = sender.send(Err(close.to_error()));
    }
    {
        let mut prompts = lock(&shared.prompts);
        prompts.active = None;
        prompts.ids.clear();
        prompts.cancelled.clear();
    }
    shared.writer.close();
}

fn push_warning(shared: &Shared, warning: String) {
    if shared.active_prompt().is_some() {
        let _ = shared.events.push(AcpEvent::Warning(warning));
    }
}

fn handle_message(shared: &Arc<Shared>, message: Value) {
    let method = message.get("method").and_then(Value::as_str);
    let id = message.get("id").cloned();
    match (method, id) {
        (Some(method), Some(id)) => {
            handle_agent_request(shared, &id, method, message.get("params"));
        }
        (None, Some(id)) => match id.as_u64() {
            Some(id) => route_response(shared, id, &message),
            None => {
                push_warning(shared, format!("reply with unsupported id {id}, ignored"));
            }
        },
        (Some(method), None) => handle_notification(shared, method, message.get("params")),
        (None, None) => {
            push_warning(
                shared,
                "agent sent a message with neither method nor id, ignored".into(),
            );
        }
    }
}

fn route_response(shared: &Shared, id: u64, message: &Value) {
    let outcome = match message.get("error") {
        Some(error) => Err(rpc_error(error)),
        None => Ok(message.get("result").cloned().unwrap_or(Value::Null)),
    };

    if shared.close_cancelled(id) {
        return;
    }
    if shared.finish_prompt(id) {
        let outcome = match outcome {
            Ok(result) => parse_prompt_outcome(&result),
            Err(err) => Err(err),
        };
        let _ = shared.events.push(AcpEvent::PromptFinished {
            request_id: id,
            outcome,
        });
        return;
    }

    if let Some(sender) = lock(&shared.pending).remove(&id) {
        let _ = sender.send(outcome);
    }
}

fn handle_notification(shared: &Shared, method: &str, params: Option<&Value>) {
    // No agent notification other than session/update is needed by the tutor.
    if method != "session/update" {
        return;
    }
    let Some(params) = params else {
        push_warning(shared, "session/update without params, skipped".into());
        return;
    };
    let Some(active) = shared.update_target() else {
        // No turn to give it to: do not let stray updates fill the bounded queue.
        return;
    };
    match parse_session_update(params) {
        Ok((session_id, update)) => {
            let _ = shared.events.push(AcpEvent::Update {
                request_id: active,
                session_id,
                update,
            });
        }
        Err(err) => {
            push_warning(shared, format!("invalid session/update, skipped: {err}"));
        }
    }
}

/// Answer a request initiated by the agent without blocking the reader.
fn handle_agent_request(shared: &Arc<Shared>, id: &Value, method: &str, params: Option<&Value>) {
    let response = match method {
        // The tutor has no tools: every permission request is denied.
        "session/request_permission" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": deny_permission(params),
        }),
        // Unsupported agent-to-client request: JSON-RPC method not found.
        _ => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": {
                "code": -32601,
                "message": format!("Method not found: {method}"),
            },
        }),
    };
    if !shared.writer.try_push(response) {
        push_warning(
            shared,
            format!("could not answer agent request {method}: write queue full"),
        );
    }
}

/// Pick a reject option when the agent offers one, else answer `cancelled`.
fn deny_permission(params: Option<&Value>) -> Value {
    let reject = params
        .and_then(|params| params.get("options"))
        .and_then(Value::as_array)
        .and_then(|options| {
            options.iter().find(|option| {
                matches!(
                    option.get("kind").and_then(Value::as_str),
                    Some("reject_once" | "reject_always")
                )
            })
        })
        .and_then(|option| option.get("optionId"))
        .and_then(Value::as_str);

    match reject {
        Some(option_id) => json!({
            "outcome": { "outcome": "selected", "optionId": option_id },
        }),
        None => json!({ "outcome": { "outcome": "cancelled" } }),
    }
}

fn rpc_error(error: &Value) -> AcpError {
    let code = error.get("code").and_then(Value::as_i64).unwrap_or(-32603);
    let message = error
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or("unknown agent error");
    AcpError::from_rpc(code, message)
}

#[cfg(test)]
mod queue_tests {
    use super::*;

    #[test]
    fn a_full_queue_still_accepts_denials_and_cancels() {
        let queue = WriterQueue::new();
        for _ in 0..WRITE_QUEUE_CAPACITY {
            queue.push_until(json!({}), Instant::now()).unwrap();
        }
        let full = queue.push_until(json!({}), Instant::now());
        assert!(matches!(full, Err(AcpError::Timeout { .. })), "{full:?}");
        assert!(queue.try_push(json!({"method": "session/cancel"})));
    }
}
