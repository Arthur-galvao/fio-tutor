# tutor-core

Local learning engine for the tutor desktop app. Plain Rust, no Tauri, no UI,
no network calls of its own.

## Modules

- `acp` - client for the Agent Client Protocol v1 over stdio, driving
  `agy acp` (Antigravity CLI). Every permission request is denied; unsupported
  agent-to-client requests get JSON-RPC `-32601`. Sign-in only through ACP
  `authenticate`; credentials are never read or stored here. A dedicated writer
  thread drains a bounded queue; the event queue is bounded and never blocks
  the reader; one stdout line may be up to 8 MiB; one prompt at a time per
  client; dropping `PromptStream` cancels and unregisters the turn.
- `agy` - locate the `agy` binary (PATH, then the documented default folders)
  and read its version with a timeout/kill and bounded output. Official install
  commands are exposed as data with their source URL; nothing is ever installed.
- `store` - local SQLite memory (bundled SQLite) with versioned migrations
  run under `BEGIN IMMEDIATE`, busy timeout, unknown-version rejection, and
  transactional attempt + FSRS memory persistence.
- `schedule` - pure FSRS review scheduling and backlog capping, with injected
  time and no I/O. Elapsed days are fractional; the cap always applies.
- `protocol` - extract one JSON value from a model reply (plain, fenced or in
  prose) with typed errors suitable for one repair retry.

## Public API

```rust
// acp
AcpConfig::new(program, cwd)            // args default to ["acp"]
AcpConfig { args, env, request_timeout, prompt_timeout, shutdown_grace }
AcpClient::launch(config) -> Result<AcpClient, AcpError>
AcpClient::{pid, is_running, initialize, authenticate, new_session,
            resume_session, set_config_option, set_model, set_thought_level,
            set_mode, prompt, cancel, shutdown}
PromptStream::{request_id, next_event}     // Drop cancels + unregisters
MAX_AGENT_LINE_BYTES
AcpError                                 // NotInstalled, AuthRequired, QuotaExceeded,
                                         // Agent{code,message}, Timeout, Crashed,
                                         // Busy, LineTooLong, Overflow,
                                         // Protocol, Io, Json
InitializeResult, SessionSetup, SessionConfigOption, SessionUpdate,
PromptEvent, PromptOutcome, StopReason, ConfigValue

// agy
find_agy() -> Result<PathBuf, AgyError>
agy_version(&Path) -> Result<String, AgyError>     // runs only `agy --version`
agy_version_with_timeout(&Path, timeout) -> Result<String, AgyError>
VERSION_TIMEOUT, VERSION_OUTPUT_LIMIT
default_install_paths() -> Vec<PathBuf>
install_commands_for_current_os() -> Vec<&'static InstallCommand>
INSTALL_COMMANDS, DOCS_URL, ACP_SUBCOMMAND, InstallCommand, InstallOs, AgyError

// store
Store::{open, open_in_memory, schema_version,
        create_topic, create_concept, add_prerequisite, prerequisites_of,
        set_mastery, create_item, start_session, end_session,
        record_attempt, record_attempt_with_memory, concept_memory,
        record_assessment, due_items, export_json,
        delete_all, topic_exists}
NewAttempt, DueItem, AssessmentKind, StoreError

// schedule
next_review(previous, rating, elapsed_days: f32, now) -> Result<ReviewOutcome, ScheduleError>
next_review_with_retention(..., retention: f32)
is_absence(last_active, now) -> bool
cap_due(due, cap) -> DueWindow
plan_review(due, cap, last_active, now) -> DueWindow   // cap always applies
Memory, Rating, ReviewOutcome, DueWindow, ScheduleError

// protocol
extract_json::<T>(reply) -> Result<T, ExtractError>
extract_json_value(reply) -> Result<serde_json::Value, ExtractError>
ExtractError::{NotFound, NoMatch{detail}}   // .repair_hint()
```

## Notes

- Targets Windows 10+ x64 and Linux x64. Windows child processes are spawned
  with `CREATE_NO_WINDOW` and attached to a Job Object with
  `KILL_ON_JOB_CLOSE`; Unix children start in their own process group and are
  killed with `killpg`. Shutdown kills the whole tree before joining threads.
- `agy` is never started by the core except `agy --version` (and, at runtime,
  `agy acp` as configured by the app). No sign-in is ever triggered by tests.
- `schedule` validates retention (finite, strictly between 0 and 1), elapsed
  days (finite, not negative) and memory values against FSRS bounds; invalid
  input returns `ScheduleError::InvalidInput`. Same-day reviews use fractional
  elapsed days through `fsrs` 7.
- `store` rejects `user_version` newer than `SCHEMA_VERSION` or negative with
  `StoreError::UnsupportedSchema` before touching the file, and writes an
  attempt plus the concept's FSRS memory (`stability`, `difficulty`,
  `stability_fast`) in one `BEGIN IMMEDIATE` transaction.
- `acp` reader answers agent requests through a non-blocking bounded writer
  queue; invalid UTF-8 lines become warnings; a line above
  `MAX_AGENT_LINE_BYTES` closes the connection with `AcpError::LineTooLong`;
  an event queue overflow surfaces `AcpError::Overflow`; a second concurrent
  prompt returns `AcpError::Busy`; the prompt deadline is absolute.
- Dependencies: fsrs 7 (BSD-3-Clause), rusqlite 0.44 with bundled SQLite (MIT),
  serde/serde_json (MIT or Apache-2.0), thiserror (MIT or Apache-2.0),
  windows-sys 0.61 (MIT or Apache-2.0, Windows only), libc 0.2
  (MIT or Apache-2.0, Unix only).
