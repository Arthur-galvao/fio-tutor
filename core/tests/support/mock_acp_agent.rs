//! Mock ACP agent for the tutor-core integration tests.
//!
//! Not a real agent: it speaks just enough ACP v1 over stdio to exercise the
//! client. The scenario comes from `MOCK_ACP_SCENARIO`:
//! `normal`, `auth`, `permission`, `crash`, `malformed`, `slow`,
//! `unsupported`, `stubborn`, `hold`, `invalid_utf8`, `large`, `huge_line`,
//! `drip`, `lifecycle`, `flood`, `blocked_stdin`, `tree`, `browser`, `late`,
//! `auth_kept`, `lesson`, `lesson_muddled`, `lesson_crash`, `lesson_stall`,
//! `lesson_visual`, `auth_stall`.

use std::io::{BufRead, Write};
use std::time::Duration;

use serde_json::{Value, json};

const SESSION_ID: &str = "sess_mock";
const FLOOD_UPDATES: usize = 2_000;

fn main() {
    // Grandchild role for the process-tree test: announce our pid, hold the
    // inherited stdio pipes open and wait to be killed.
    if std::env::var("MOCK_ACP_ROLE").as_deref() == Ok("grandchild") {
        if let Ok(path) = std::env::var("MOCK_ACP_PID_FILE") {
            let _ = std::fs::write(path, std::process::id().to_string());
        }
        loop {
            std::thread::sleep(Duration::from_secs(60));
        }
    }

    let scenario = std::env::var("MOCK_ACP_SCENARIO").unwrap_or_else(|_| "normal".into());
    let stdin = std::io::stdin();
    let lines = stdin.lock().lines();

    let mut authenticated = false;
    let mut prompt_id: Option<Value> = None;
    let mut model = "model-a".to_string();
    let mut level = "Medium".to_string();
    let mut mode = "default".to_string();
    let mut permission_answered = false;
    let mut pending_new_session: Option<Value> = None;
    let mut flood_prompt_started = false;
    let mut lifecycle_cancelled = false;
    let mut prompt_count = 0usize;
    let mut late_prompt: Option<Value> = None;

    for line in lines {
        let Ok(line) = line else { continue };
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let id = message.get("id").cloned();
        let method = message.get("method").and_then(Value::as_str);

        // A response to a request this mock made.
        if method.is_none() {
            match id.as_ref().and_then(Value::as_u64) {
                Some(900) => {
                    let outcome = &message["result"]["outcome"];
                    let rejected = outcome["outcome"] == "cancelled"
                        || outcome["optionId"]
                            .as_str()
                            .is_some_and(|option| option.starts_with("reject"));
                    if scenario == "flood" {
                        if rejected {
                            permission_answered = true;
                            if let Some(new_id) = pending_new_session.take() {
                                reply(
                                    Some(new_id),
                                    json!({
                                        "sessionId": SESSION_ID,
                                        "configOptions": config_options(&model, &level, &mode)
                                    }),
                                );
                            }
                        }
                    } else if rejected {
                        text_update("permission denied");
                        finish_prompt(&mut prompt_id, "end_turn");
                    } else {
                        text_update("permission was not denied");
                        finish_prompt(&mut prompt_id, "refusal");
                    }
                }
                Some(901) => {
                    if message["error"]["code"] == -32601 {
                        text_update("unsupported method rejected");
                    } else {
                        text_update("unsupported method was not rejected");
                    }
                    finish_prompt(&mut prompt_id, "end_turn");
                }
                _ => {}
            }
            continue;
        }

        let method = method.unwrap_or_default();
        match method {
            "initialize" => {
                if scenario == "slow" {
                    std::thread::sleep(Duration::from_secs(2));
                }
                reply(
                    id,
                    json!({
                        "protocolVersion": 1,
                        "agentCapabilities": {
                            "promptCapabilities": {"image": true, "audio": true, "embeddedContext": true},
                            "sessionCapabilities": {"resume": {}, "close": {}, "options": {}}
                        },
                        "agentInfo": {"name": "mock-agent", "title": "Mock ACP Agent", "version": "0.1.0"},
                        "authMethods": [
                            {"id": "oauth-personal", "name": "Continue with Google"},
                            {"id": "gemini-api-key", "name": "Gemini API key"}
                        ]
                    }),
                );
                if scenario == "blocked_stdin" {
                    // Stop reading stdin and flood the client with requests
                    // that it would answer on stdin; a client that blocks its
                    // reader on writes deadlocks its own shutdown.
                    for request_id in 10_000..12_000u64 {
                        send(json!({
                            "jsonrpc": "2.0",
                            "id": request_id,
                            "method": "fs/read_text_file",
                            "params": {"sessionId": SESSION_ID, "path": "/etc/passwd"}
                        }));
                    }
                    loop {
                        std::thread::sleep(Duration::from_secs(60));
                    }
                }
            }
            "authenticate" if scenario == "auth_stall" => {}
            "authenticate" => {
                authenticated = true;
                if scenario == "auth_kept" {
                    let _ = std::fs::write("signed-in", "");
                }
                if scenario == "browser" {
                    spawn_grandchild();
                }
                reply(id, json!({}));
            }
            "session/new" => {
                if (matches!(scenario.as_str(), "auth" | "auth_stall") && !authenticated)
                    || (scenario == "auth_kept" && !std::path::Path::new("signed-in").exists())
                {
                    fail(id, -32000, "Authentication required");
                } else if scenario == "flood" && flood_prompt_started && !permission_answered {
                    pending_new_session = id;
                } else {
                    reply(
                        id,
                        json!({
                            "sessionId": SESSION_ID,
                            "configOptions": config_options(&model, &level, &mode)
                        }),
                    );
                }
            }
            "session/resume" => {
                reply(
                    id,
                    json!({
                        "sessionId": SESSION_ID,
                        "configOptions": config_options(&model, &level, &mode)
                    }),
                );
            }
            "session/set_config_option" => {
                let config_id = message["params"]["configId"].as_str().unwrap_or_default();
                let value = message["params"]["value"].clone();
                let value = match value {
                    Value::String(text) => text,
                    other => other.to_string(),
                };
                match config_id {
                    "model" => model = value,
                    "thought_level" => level = value,
                    "mode" => mode = value,
                    _ => {}
                }
                reply(
                    id,
                    json!({"configOptions": config_options(&model, &level, &mode)}),
                );
            }
            "session/prompt" => {
                prompt_id = id;
                match scenario.as_str() {
                    "crash" => {
                        text_update("partial answer");
                        std::process::exit(3);
                    }
                    "malformed" => {
                        raw_line("this is not json");
                        text_update("after malformed line");
                        finish_prompt(&mut prompt_id, "end_turn");
                    }
                    "invalid_utf8" => {
                        raw_bytes(b"\xff\xfe this is not utf-8\n");
                        text_update("after invalid utf8");
                        finish_prompt(&mut prompt_id, "end_turn");
                    }
                    "large" => {
                        let big = "x".repeat(2 * 1024 * 1024);
                        text_update(&big);
                        finish_prompt(&mut prompt_id, "end_turn");
                    }
                    "huge_line" => {
                        // One line above the client's cap; the client must
                        // stop reading and report a typed error.
                        let chunk = [b'a'; 8192];
                        let mut out = std::io::stdout().lock();
                        for _ in 0..(9 * 1024 * 1024 / chunk.len()) {
                            if out.write_all(&chunk).is_err() {
                                break;
                            }
                        }
                        let _ = out.write_all(b"\n");
                        let _ = out.flush();
                    }
                    "drip" => {
                        for _ in 0..1_000 {
                            text_update("tick");
                            std::thread::sleep(Duration::from_millis(50));
                        }
                    }
                    "lifecycle" => {
                        prompt_count += 1;
                        if prompt_count == 1 {
                            // Wait for cancel.
                        } else if lifecycle_cancelled {
                            text_update("second prompt ok");
                            finish_prompt(&mut prompt_id, "end_turn");
                        } else {
                            text_update("first prompt was not cancelled");
                            finish_prompt(&mut prompt_id, "end_turn");
                        }
                    }
                    "flood" => {
                        flood_prompt_started = true;
                        for _ in 0..FLOOD_UPDATES {
                            text_update("x");
                        }
                        send(json!({
                            "jsonrpc": "2.0",
                            "id": 900,
                            "method": "session/request_permission",
                            "params": {
                                "sessionId": SESSION_ID,
                                "toolCall": {"toolCallId": "call_1"},
                                "options": [
                                    {"optionId": "allow-once", "name": "Allow once", "kind": "allow_once"},
                                    {"optionId": "reject-once", "name": "Reject", "kind": "reject_once"}
                                ]
                            }
                        }));
                    }
                    "lesson" | "lesson_muddled" | "lesson_crash" | "lesson_stall"
                    | "lesson_visual" => {
                        let text = message["params"]["prompt"][0]["text"]
                            .as_str()
                            .unwrap_or_default();
                        log_prompt(text);
                        prompt_count += 1;
                        if scenario == "lesson_crash" && text.contains("\"event\":\"continue\"") {
                            // Only once: the marker file survives the crash.
                            let marker = std::path::Path::new("crashed");
                            if !marker.exists() {
                                let _ = std::fs::write(marker, "");
                                std::process::exit(3);
                            }
                        }
                        if scenario == "lesson_stall" && text.contains("\"event\":\"answer\"") {
                            // Never answers: the learner has to stop it.
                            continue;
                        }
                        if scenario == "lesson_muddled" && prompt_count == 1 {
                            text_update("Claro! Vamos aprender juntos.");
                        } else {
                            let mut turn = lesson_turn(text);
                            if scenario == "lesson_visual" {
                                // The first one is right; the second has a formula nobody knows.
                                let y = if prompt_count == 1 {
                                    "100*(1+r/100)^x"
                                } else {
                                    "q*x"
                                };
                                if prompt_count < 3 {
                                    turn["visual"] = json!({
                                        "type": "plot", "caption": "Mexa na taxa.",
                                        "x_min": 0, "x_max": 12, "lines": [{"label": "Total", "y": y}],
                                        "controls": [{"name": "r", "label": "Taxa", "unit": "%",
                                            "min": 0, "max": 20, "step": 1, "start": 10}]
                                    });
                                }
                            }
                            text_update(&turn.to_string());
                        }
                        finish_prompt(&mut prompt_id, "end_turn");
                    }
                    "late" => {
                        // The first turn is closed only after the second one
                        // was requested, with one more update in between.
                        if let Some(first) = late_prompt.take() {
                            text_update("late text");
                            finish_prompt(&mut Some(first), "cancelled");
                            text_update("fresh text");
                            finish_prompt(&mut prompt_id, "end_turn");
                        } else {
                            late_prompt = prompt_id.take();
                        }
                    }
                    "hold" => {
                        // Wait for session/cancel.
                    }
                    "permission" => {
                        send(json!({
                            "jsonrpc": "2.0",
                            "id": 900,
                            "method": "session/request_permission",
                            "params": {
                                "sessionId": SESSION_ID,
                                "toolCall": {"toolCallId": "call_1"},
                                "options": [
                                    {"optionId": "allow-once", "name": "Allow once", "kind": "allow_once"},
                                    {"optionId": "reject-once", "name": "Reject", "kind": "reject_once"}
                                ]
                            }
                        }));
                    }
                    "unsupported" => {
                        send(json!({
                            "jsonrpc": "2.0",
                            "id": 901,
                            "method": "fs/read_text_file",
                            "params": {"sessionId": SESSION_ID, "path": "/etc/passwd"}
                        }));
                    }
                    "tree" => {
                        spawn_grandchild();
                        finish_prompt(&mut prompt_id, "end_turn");
                    }
                    _ => {
                        text_update("Hello ");
                        text_update("world");
                        finish_prompt(&mut prompt_id, "end_turn");
                    }
                }
            }
            "session/cancel" => {
                if scenario == "lifecycle" {
                    lifecycle_cancelled = true;
                }
                finish_prompt(&mut prompt_id, "cancelled");
            }
            _ => {
                if let Some(id) = id {
                    fail(Some(id), -32601, "Method not found");
                }
            }
        }
    }

    if scenario == "stubborn" || scenario == "tree" {
        // Ignore EOF: the client must kill us (and our tree) on shutdown.
        loop {
            std::thread::sleep(Duration::from_secs(60));
        }
    }
}

/// A scripted teacher for the tutor tests.
fn lesson_turn(text: &str) -> Value {
    let event = text
        .lines()
        .rev()
        .find_map(|line| serde_json::from_str::<Value>(line).ok())
        .unwrap_or_default();
    let step = |kind: &str, title: &str| {
        json!({
            "kind": kind, "title": title, "body": ["corpo"],
            "path": ["um", "dois"], "at": 0, "next": "dobrar o dinheiro"
        })
    };
    let question = |title: &str, choices: Value, right: Value| {
        let mut turn = step("question", title);
        turn["choices"] = choices;
        turn["check"] = json!({
            "concept": "juro sobre juro", "question": "Quanto dá R$ 100 a 10% em 2 meses?",
            "answer": "R$ 121", "right_choice": right
        });
        turn
    };
    match event["event"].as_str().unwrap_or_default() {
        "start" => step("explain", "O juro também rende"),
        "continue" => question("Quanto dá?", json!(["R$ 120", "R$ 121"]), json!("R$ 121")),
        "stuck" => question("Quanto é 10% de 110?", json!([]), Value::Null),
        "answer" => {
            let correct = event["correct"]
                .as_bool()
                .unwrap_or_else(|| event["text"] == "11");
            let mut turn = step("feedback", if correct { "Isso" } else { "Quase" });
            turn["correct"] = json!(correct);
            turn
        }
        // Tries to end too early, then does as it is told.
        "deeper" => step("end", "Fim"),
        _ => question("Então confira", json!([]), Value::Null),
    }
}

fn log_prompt(text: &str) {
    use std::fs::OpenOptions;
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open("prompts.log")
    {
        let _ = writeln!(file, "{text}\n----");
    }
}

/// Start a process that inherits our stdio, writes its pid and never exits.
fn spawn_grandchild() {
    let exe = std::env::current_exe().expect("current exe");
    let pid_file = std::env::var("MOCK_ACP_PID_FILE").expect("MOCK_ACP_PID_FILE");
    let child = std::process::Command::new(exe)
        .env("MOCK_ACP_ROLE", "grandchild")
        .env("MOCK_ACP_PID_FILE", pid_file)
        .spawn()
        .expect("spawn grandchild");
    std::mem::forget(child);
}

fn config_options(model: &str, level: &str, mode: &str) -> Value {
    json!([
        {
            "id": "model", "name": "Model", "category": "model", "type": "select",
            "currentValue": model,
            "options": [
                {"value": "model-a", "name": "Model A"},
                {"value": "model-b", "name": "Model B"}
            ]
        },
        {
            "id": "thought_level", "name": "Thinking level", "category": "thought_level", "type": "select",
            "currentValue": level,
            "options": [
                {"value": "None", "name": "None"},
                {"value": "Low", "name": "Low"},
                {"value": "Medium", "name": "Medium"},
                {"value": "High", "name": "High"}
            ]
        },
        {
            "id": "mode", "name": "Mode", "category": "mode", "type": "select",
            "currentValue": mode,
            "options": [
                {"value": "default", "name": "Default"},
                {"value": "plan", "name": "Plan"}
            ]
        }
    ])
}

fn send(value: Value) {
    let mut out = std::io::stdout().lock();
    serde_json::to_writer(&mut out, &value).expect("serialize");
    out.write_all(b"\n").expect("write");
    out.flush().expect("flush");
}

fn raw_line(line: &str) {
    let mut out = std::io::stdout().lock();
    out.write_all(line.as_bytes()).expect("write");
    out.write_all(b"\n").expect("write");
    out.flush().expect("flush");
}

fn raw_bytes(bytes: &[u8]) {
    let mut out = std::io::stdout().lock();
    out.write_all(bytes).expect("write");
    out.flush().expect("flush");
}

fn reply(id: Option<Value>, result: Value) {
    send(json!({"jsonrpc": "2.0", "id": id, "result": result}));
}

fn fail(id: Option<Value>, code: i64, message: &str) {
    send(json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}}));
}

fn text_update(text: &str) {
    send(json!({
        "jsonrpc": "2.0",
        "method": "session/update",
        "params": {
            "sessionId": SESSION_ID,
            "update": {
                "sessionUpdate": "agent_message_chunk",
                "content": {"type": "text", "text": text}
            }
        }
    }));
}

fn finish_prompt(prompt_id: &mut Option<Value>, stop_reason: &str) {
    if let Some(id) = prompt_id.take() {
        reply(Some(id), json!({"stopReason": stop_reason}));
    }
}
