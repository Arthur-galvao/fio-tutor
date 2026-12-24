//! Integration tests against the mock ACP agent binary.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::json;
use tutor_core::acp::{
    AcpClient, AcpConfig, AcpError, MAX_AGENT_LINE_BYTES, PromptEvent, PromptOutcome, PromptStream,
    StopReason,
};

#[cfg(unix)]
fn pid_alive(pid: u32) -> bool {
    // SAFETY: signal 0 only checks whether the process exists.
    unsafe { libc::kill(pid as i32, 0) == 0 }
}

#[cfg(windows)]
fn pid_alive(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, STILL_ACTIVE};
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    // SAFETY: OpenProcess returns either a live handle we close below or null;
    // the out pointer is valid for GetExitCodeProcess.
    unsafe {
        let handle: HANDLE = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return false;
        }
        let mut code: u32 = 0;
        let ok = GetExitCodeProcess(handle, &mut code);
        CloseHandle(handle);
        ok != 0 && code == STILL_ACTIVE as u32
    }
}

fn wait_for_pid_file(path: &Path) -> u32 {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        if let Ok(text) = std::fs::read_to_string(path)
            && let Ok(pid) = text.trim().parse::<u32>()
        {
            return pid;
        }
        assert!(
            Instant::now() < deadline,
            "pid file {} did not appear",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn mock_config(scenario: &str) -> (AcpConfig, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let program = PathBuf::from(env!("CARGO_BIN_EXE_mock-acp-agent"));
    let cwd = dir.path().join("agent-cwd");
    let mut config = AcpConfig::new(program, cwd)
        .with_timeouts(Duration::from_secs(10), Duration::from_secs(10))
        .with_shutdown_grace(Duration::from_millis(300));
    config
        .env
        .push(("MOCK_ACP_SCENARIO".to_string(), scenario.to_string()));
    (config, dir)
}

fn run_turn(stream: &mut PromptStream<'_>) -> (String, Option<PromptOutcome>, Vec<String>) {
    let mut text = String::new();
    let mut done = None;
    let mut warnings = Vec::new();
    loop {
        match stream.next_event().expect("prompt stream failed") {
            Some(PromptEvent::Text(chunk)) => text.push_str(&chunk),
            Some(PromptEvent::Warning(warning)) => warnings.push(warning),
            Some(PromptEvent::Done(outcome)) => {
                done = Some(outcome);
                break;
            }
            Some(_) => {}
            None => break,
        }
    }
    (text, done, warnings)
}

#[test]
fn full_turn_with_streaming_and_session_options() {
    let (config, dir) = mock_config("normal");
    let mut client = AcpClient::launch(config).unwrap();

    let init = client.initialize().unwrap();
    assert_eq!(init.protocol_version, 1);
    assert_eq!(init.agent_info.as_ref().unwrap().name, "mock-agent");
    assert!(init.supports_resume());
    assert!(init.auth_method("oauth-personal").is_some());

    let setup = client.new_session(dir.path()).unwrap();
    assert_eq!(setup.session_id, "sess_mock");
    assert_eq!(setup.current_model(), Some("model-a"));
    assert_eq!(setup.current_thought_level(), Some("Medium"));

    let options = client.set_model(&setup.session_id, "model-b").unwrap();
    let model = options.iter().find(|option| option.id == "model").unwrap();
    assert_eq!(model.current_value, json!("model-b"));

    let options = client.set_thought_level(&setup.session_id, "High").unwrap();
    let level = options
        .iter()
        .find(|option| option.id == "thought_level")
        .unwrap();
    assert_eq!(level.current_value, json!("High"));

    let options = client.set_mode(&setup.session_id, "plan").unwrap();
    let mode = options.iter().find(|option| option.id == "mode").unwrap();
    assert_eq!(mode.current_value, json!("plan"));

    let resumed = client.resume_session("sess_mock", dir.path()).unwrap();
    assert_eq!(resumed.session_id, "sess_mock");

    let mut stream = client.prompt(&setup.session_id, "say hello").unwrap();
    let (text, done, warnings) = run_turn(&mut stream);
    assert_eq!(text, "Hello world");
    assert_eq!(done.unwrap().stop_reason, StopReason::EndTurn);
    assert!(warnings.is_empty());
    drop(stream);

    client.shutdown().unwrap();
    assert!(!client.is_running());
}

#[test]
fn authentication_is_required_then_completed_through_acp() {
    let (config, dir) = mock_config("auth");
    let mut client = AcpClient::launch(config).unwrap();
    client.initialize().unwrap();

    let err = client.new_session(dir.path()).unwrap_err();
    assert!(matches!(err, AcpError::AuthRequired), "{err:?}");

    client.authenticate("oauth-personal").unwrap();
    let setup = client.new_session(dir.path()).unwrap();
    assert_eq!(setup.session_id, "sess_mock");
    client.shutdown().unwrap();
}

#[test]
fn permission_requests_are_denied_automatically() {
    let (config, dir) = mock_config("permission");
    let mut client = AcpClient::launch(config).unwrap();
    client.initialize().unwrap();
    let setup = client.new_session(dir.path()).unwrap();

    let mut stream = client.prompt(&setup.session_id, "read a file").unwrap();
    let (text, done, _) = run_turn(&mut stream);
    assert_eq!(text, "permission denied");
    assert_eq!(done.unwrap().stop_reason, StopReason::EndTurn);
    drop(stream);

    client.shutdown().unwrap();
}

#[test]
fn unsupported_agent_request_gets_method_not_found() {
    let (config, dir) = mock_config("unsupported");
    let mut client = AcpClient::launch(config).unwrap();
    client.initialize().unwrap();
    let setup = client.new_session(dir.path()).unwrap();

    let mut stream = client
        .prompt(&setup.session_id, "read /etc/passwd")
        .unwrap();
    let (text, done, _) = run_turn(&mut stream);
    assert_eq!(text, "unsupported method rejected");
    assert_eq!(done.unwrap().stop_reason, StopReason::EndTurn);
    drop(stream);

    client.shutdown().unwrap();
}

#[test]
fn crash_mid_turn_is_reported_as_crashed() {
    let (config, dir) = mock_config("crash");
    let mut client = AcpClient::launch(config).unwrap();
    client.initialize().unwrap();
    let setup = client.new_session(dir.path()).unwrap();

    let mut stream = client.prompt(&setup.session_id, "go").unwrap();
    assert_eq!(
        stream.next_event().unwrap(),
        Some(PromptEvent::Text("partial answer".into()))
    );
    let err = stream.next_event().unwrap_err();
    assert!(matches!(err, AcpError::Crashed(_)), "{err:?}");
    drop(stream);

    client.shutdown().unwrap();
}

#[test]
fn malformed_line_is_skipped_not_fatal() {
    let (config, dir) = mock_config("malformed");
    let mut client = AcpClient::launch(config).unwrap();
    client.initialize().unwrap();
    let setup = client.new_session(dir.path()).unwrap();

    let mut stream = client.prompt(&setup.session_id, "go").unwrap();
    let (text, done, warnings) = run_turn(&mut stream);
    assert_eq!(text, "after malformed line");
    assert_eq!(done.unwrap().stop_reason, StopReason::EndTurn);
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].contains("malformed"));
    drop(stream);

    client.shutdown().unwrap();
}

#[test]
fn slow_reply_times_out() {
    let (mut config, _dir) = mock_config("slow");
    config.request_timeout = Duration::from_millis(200);
    let mut client = AcpClient::launch(config).unwrap();

    let err = client.initialize().unwrap_err();
    assert!(matches!(err, AcpError::Timeout { .. }), "{err:?}");
    client.shutdown().unwrap();
}

#[test]
fn cancel_stops_the_turn() {
    let (config, dir) = mock_config("hold");
    let mut client = AcpClient::launch(config).unwrap();
    client.initialize().unwrap();
    let setup = client.new_session(dir.path()).unwrap();

    let mut stream = client.prompt(&setup.session_id, "long task").unwrap();
    client.cancel(&setup.session_id).unwrap();
    let (text, done, _) = run_turn(&mut stream);
    assert_eq!(text, "");
    assert!(done.unwrap().is_cancelled());
    drop(stream);

    client.shutdown().unwrap();
}

#[test]
fn shutdown_kills_a_stubborn_agent() {
    let (config, _dir) = mock_config("stubborn");
    let mut client = AcpClient::launch(config).unwrap();
    client.initialize().unwrap();
    assert!(client.is_running());
    let pid = client.pid().expect("child pid");
    assert!(pid_alive(pid));

    let started = Instant::now();
    client.shutdown().unwrap();
    assert!(started.elapsed() < Duration::from_secs(3));
    assert!(!client.is_running());
    assert!(!pid_alive(pid), "child process {pid} is still alive");
}

#[test]
fn missing_binary_is_not_installed() {
    let dir = tempfile::tempdir().unwrap();
    let config = AcpConfig::new(dir.path().join("no-such-agy"), dir.path().join("cwd"));
    assert!(matches!(
        AcpClient::launch(config),
        Err(AcpError::NotInstalled)
    ));
}

#[test]
fn relative_session_cwd_is_rejected() {
    let (config, _dir) = mock_config("normal");
    let mut client = AcpClient::launch(config).unwrap();
    client.initialize().unwrap();
    let err = client.new_session(Path::new("relative/path")).unwrap_err();
    assert!(matches!(err, AcpError::Protocol(_)), "{err:?}");
    client.shutdown().unwrap();
}

#[test]
fn shutdown_kills_the_whole_process_tree() {
    let (mut config, dir) = mock_config("tree");
    let pid_file = dir.path().join("grandchild.pid");
    config.env.push((
        "MOCK_ACP_PID_FILE".to_string(),
        pid_file.to_string_lossy().into_owned(),
    ));
    let mut client = AcpClient::launch(config).unwrap();
    client.initialize().unwrap();
    let setup = client.new_session(dir.path()).unwrap();
    let mut stream = client.prompt(&setup.session_id, "spawn a child").unwrap();
    let (text, done, _) = run_turn(&mut stream);
    assert_eq!(text, "");
    assert_eq!(done.unwrap().stop_reason, StopReason::EndTurn);
    drop(stream);

    let grandchild = wait_for_pid_file(&pid_file);
    assert!(
        pid_alive(grandchild),
        "grandchild {grandchild} was not running"
    );
    let started = Instant::now();
    client.shutdown().unwrap();
    assert!(started.elapsed() < Duration::from_secs(2));
    assert!(
        !pid_alive(grandchild),
        "grandchild process {grandchild} survived shutdown"
    );
}

fn end_process(pid: u32) {
    #[cfg(windows)]
    let mut command = {
        let mut command = std::process::Command::new("taskkill");
        command.args(["/F", "/PID"]);
        command
    };
    #[cfg(unix)]
    let mut command = {
        let mut command = std::process::Command::new("kill");
        command.arg("-9");
        command
    };
    let _ = command.arg(pid.to_string()).output();
}

#[test]
fn closing_a_sign_in_client_leaves_the_browser_open() {
    let (mut config, dir) = mock_config("browser");
    let pid_file = dir.path().join("browser.pid");
    config.env.push((
        "MOCK_ACP_PID_FILE".to_string(),
        pid_file.to_string_lossy().into_owned(),
    ));
    let mut client = AcpClient::launch(config.for_sign_in(Duration::from_secs(10))).unwrap();
    let agent = client.pid().expect("agent pid");
    client.initialize().unwrap();
    client.authenticate("oauth-personal").unwrap();
    let browser = wait_for_pid_file(&pid_file);

    // The browser still holds the agent's pipes; closing must not wait for it.
    let started = Instant::now();
    client.shutdown().unwrap();
    let took = started.elapsed();
    let (browser_alive, agent_alive) = (pid_alive(browser), pid_alive(agent));
    end_process(browser);

    assert!(took < Duration::from_secs(2), "shutdown took {took:?}");
    assert!(browser_alive, "the sign-in browser was closed");
    assert!(!agent_alive, "the agent survived shutdown");
}

#[test]
fn late_text_of_a_cancelled_turn_does_not_reach_the_next_one() {
    let (config, dir) = mock_config("late");
    let mut client = AcpClient::launch(config).unwrap();
    client.initialize().unwrap();
    let setup = client.new_session(dir.path()).unwrap();

    drop(client.prompt(&setup.session_id, "first").unwrap());
    let mut stream = client.prompt(&setup.session_id, "second").unwrap();
    let (text, done, _) = run_turn(&mut stream);
    assert_eq!(text, "fresh text");
    assert_eq!(done.unwrap().stop_reason, StopReason::EndTurn);
    drop(stream);
    client.shutdown().unwrap();
}

#[test]
fn shutdown_is_not_blocked_by_a_child_that_never_reads_stdin() {
    let (config, _dir) = mock_config("blocked_stdin");
    let mut client = AcpClient::launch(config).unwrap();
    let pid = client.pid().expect("child pid");
    client.initialize().unwrap();
    // Give the reader time to receive the flood of agent requests.
    std::thread::sleep(Duration::from_millis(300));

    let started = Instant::now();
    client.shutdown().unwrap();
    assert!(started.elapsed() < Duration::from_secs(2));
    assert!(!pid_alive(pid));
}

#[test]
fn event_queue_overflow_does_not_block_permissions_or_control() {
    let (config, dir) = mock_config("flood");
    let mut client = AcpClient::launch(config).unwrap();
    client.initialize().unwrap();
    let setup = client.new_session(dir.path()).unwrap();

    let mut stream = client.prompt(&setup.session_id, "flood me").unwrap();
    // Do not drain `stream`: the bounded queue overflows while the agent keeps
    // writing. The reader must still answer the permission request and route
    // this control response.
    let again = client.new_session(dir.path()).unwrap();
    assert_eq!(again.session_id, "sess_mock");
    let err = stream.next_event().unwrap_err();
    assert!(matches!(err, AcpError::Overflow { .. }), "{err:?}");
    drop(stream);

    client.shutdown().unwrap();
}

#[test]
fn oversized_line_closes_connection_with_typed_error() {
    let (config, dir) = mock_config("huge_line");
    let mut client = AcpClient::launch(config).unwrap();
    client.initialize().unwrap();
    let setup = client.new_session(dir.path()).unwrap();

    let mut stream = client.prompt(&setup.session_id, "too big").unwrap();
    let started = Instant::now();
    let err = stream.next_event().unwrap_err();
    assert!(
        matches!(err, AcpError::LineTooLong { limit } if limit == MAX_AGENT_LINE_BYTES),
        "{err:?}"
    );
    assert!(started.elapsed() < Duration::from_secs(5));
    drop(stream);

    let pid = client.pid().expect("child pid");
    let started = Instant::now();
    client.shutdown().unwrap();
    assert!(started.elapsed() < Duration::from_secs(3));
    assert!(!pid_alive(pid));
}

#[test]
fn multi_megabyte_line_is_accepted() {
    let (config, dir) = mock_config("large");
    let mut client = AcpClient::launch(config).unwrap();
    client.initialize().unwrap();
    let setup = client.new_session(dir.path()).unwrap();

    let mut stream = client.prompt(&setup.session_id, "big").unwrap();
    let (text, done, warnings) = run_turn(&mut stream);
    assert_eq!(text.len(), 2 * 1024 * 1024);
    assert_eq!(done.unwrap().stop_reason, StopReason::EndTurn);
    assert!(warnings.is_empty());
    drop(stream);
    client.shutdown().unwrap();
}

#[test]
fn invalid_utf8_line_is_a_warning_not_fatal() {
    let (config, dir) = mock_config("invalid_utf8");
    let mut client = AcpClient::launch(config).unwrap();
    client.initialize().unwrap();
    let setup = client.new_session(dir.path()).unwrap();

    let mut stream = client.prompt(&setup.session_id, "go").unwrap();
    let (text, done, warnings) = run_turn(&mut stream);
    assert_eq!(text, "after invalid utf8");
    assert_eq!(done.unwrap().stop_reason, StopReason::EndTurn);
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].contains("UTF-8"), "{warnings:?}");
    drop(stream);
    client.shutdown().unwrap();
}

#[test]
fn prompt_is_busy_until_drop_cancels_and_unregisters() {
    let (config, dir) = mock_config("lifecycle");
    let mut client = AcpClient::launch(config).unwrap();
    client.initialize().unwrap();
    let setup = client.new_session(dir.path()).unwrap();

    let stream = client.prompt(&setup.session_id, "first").unwrap();
    let err = client.prompt(&setup.session_id, "too early").unwrap_err();
    assert!(matches!(err, AcpError::Busy(_)), "{err:?}");
    drop(stream);

    let mut stream = client.prompt(&setup.session_id, "second").unwrap();
    let (text, done, warnings) = run_turn(&mut stream);
    assert_eq!(text, "second prompt ok");
    assert_eq!(done.unwrap().stop_reason, StopReason::EndTurn);
    assert!(warnings.is_empty());
    drop(stream);
    client.shutdown().unwrap();
}

#[test]
fn prompt_timeout_is_an_absolute_deadline() {
    let (mut config, dir) = mock_config("drip");
    config.prompt_timeout = Duration::from_millis(300);
    let mut client = AcpClient::launch(config).unwrap();
    client.initialize().unwrap();
    let setup = client.new_session(dir.path()).unwrap();

    let started = Instant::now();
    let mut stream = client.prompt(&setup.session_id, "drip").unwrap();
    let err = loop {
        match stream.next_event() {
            Ok(Some(PromptEvent::Done(_))) => panic!("turn finished unexpectedly"),
            Ok(Some(_)) => continue,
            Ok(None) => panic!("stream ended without timeout"),
            Err(err) => break err,
        }
    };
    let elapsed = started.elapsed();
    assert!(matches!(err, AcpError::Timeout { .. }), "{err:?}");
    assert!(elapsed >= Duration::from_millis(250), "{elapsed:?}");
    assert!(elapsed < Duration::from_secs(2), "{elapsed:?}");
    drop(stream);
    client.shutdown().unwrap();
}
