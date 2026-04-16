/*
@module KIMURA.SUBSTRATE.CODEX_APP_SERVER
Owns the narrow one-shot supervisor that drives a Codex app-server session over stdio for fire-and-forget task work and review runs.
*/
// @fileimplements KIMURA.SUBSTRATE.CODEX_APP_SERVER
use std::fs::File;
use std::io::ErrorKind;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::thread::sleep;
use std::time::Duration;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use crate::error::{CommandError, KimuraError, Result};
use crate::task_launch_types::SupervisedCodexSession;

const CODEX_APP_SERVER_IDLE_TIMEOUT_SECS_ENV: &str = "KIMURA_CODEX_APP_SERVER_IDLE_TIMEOUT_SECS";

pub(crate) fn run_supervised_session(session: SupervisedCodexSession) -> Result<()> {
    let auto_approval_execpolicy_exact_amendments =
        session.auto_approval_execpolicy_exact_amendments.clone();
    let auto_approval_execpolicy_prefix_amendments =
        session.auto_approval_execpolicy_prefix_amendments.clone();
    let mut wire_audit = WireAudit::open(session.wire_audit_path.as_deref())?;
    let rendered_command = std::iter::once(session.command.program.as_str())
        .chain(session.command.args.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join(" ");

    let mut child = Command::new(&session.command.program)
        .current_dir(&session.command.cwd)
        .args(&session.command.args)
        .env_clear()
        .envs(session.command.env.iter().cloned())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|source| CommandError::Spawn {
            program: rendered_command.clone(),
            source,
        })?;

    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| KimuraError::ConfigShape("missing app-server stdin pipe".to_string()))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| KimuraError::ConfigShape("missing app-server stdout pipe".to_string()))?;
    let reader = spawn_message_reader(stdout);
    let idle_timeout = app_server_idle_timeout();

    let initialize_id = 1;
    send_request(
        &mut stdin,
        &mut wire_audit,
        initialize_id,
        "initialize",
        json!({
            "clientInfo": {
                "name": "kimura",
                "version": env!("CARGO_PKG_VERSION"),
            }
        }),
    )?;
    let _ = await_response(
        &reader,
        &mut stdin,
        &mut wire_audit,
        initialize_id,
        &auto_approval_execpolicy_exact_amendments,
        &auto_approval_execpolicy_prefix_amendments,
        idle_timeout,
    )?;

    let thread_start_id = 2;
    send_request(
        &mut stdin,
        &mut wire_audit,
        thread_start_id,
        "thread/start",
        session.thread_params.clone(),
    )?;
    let thread = await_response(
        &reader,
        &mut stdin,
        &mut wire_audit,
        thread_start_id,
        &auto_approval_execpolicy_exact_amendments,
        &auto_approval_execpolicy_prefix_amendments,
        idle_timeout,
    )?;
    let thread_id = thread
        .get("thread")
        .and_then(|thread| thread.get("id"))
        .and_then(Value::as_str)
        .ok_or_else(|| {
            KimuraError::ConfigShape(
                "app-server thread/start response missing thread id".to_string(),
            )
        })?
        .to_string();

    let turn_start_id = 3;
    let mut turn_params = session
        .turn_params
        .as_object()
        .cloned()
        .ok_or_else(|| KimuraError::ConfigShape("turn params must be an object".to_string()))?;
    turn_params.insert("threadId".to_string(), Value::String(thread_id.clone()));
    send_request(
        &mut stdin,
        &mut wire_audit,
        turn_start_id,
        "turn/start",
        Value::Object(turn_params),
    )?;
    let _ = await_response(
        &reader,
        &mut stdin,
        &mut wire_audit,
        turn_start_id,
        &auto_approval_execpolicy_exact_amendments,
        &auto_approval_execpolicy_prefix_amendments,
        idle_timeout,
    )?;
    await_turn_completion(
        &reader,
        &mut stdin,
        &mut wire_audit,
        &thread_id,
        &auto_approval_execpolicy_exact_amendments,
        &auto_approval_execpolicy_prefix_amendments,
        idle_timeout,
    )?;

    drop(stdin);
    for _ in 0..10 {
        match child.try_wait().map_err(|source| KimuraError::Io {
            context: "waiting for app-server exit".to_string(),
            source,
        })? {
            Some(status) => return ensure_clean_app_server_exit(status),
            None => sleep(Duration::from_millis(25)),
        }
    }
    match child.kill() {
        Ok(()) => {}
        Err(source) if source.kind() == ErrorKind::InvalidInput => {}
        Err(source) => {
            return Err(KimuraError::Io {
                context: "killing app-server after turn completion".to_string(),
                source,
            });
        }
    }
    let _ = child.wait().map_err(|source| KimuraError::Io {
        context: "waiting for app-server exit after kill".to_string(),
        source,
    })?;
    Ok(())
}

fn ensure_clean_app_server_exit(status: std::process::ExitStatus) -> Result<()> {
    if status.success() {
        Ok(())
    } else {
        Err(CommandError::Failed {
            program: "codex app-server".to_string(),
            stderr: format!(" exited with {status}"),
        }
        .into())
    }
}

enum ReaderEvent {
    Line(String),
    Eof,
    Io(String),
}

fn spawn_message_reader(stdout: std::process::ChildStdout) -> Receiver<ReaderEvent> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            match line {
                Ok(line) => {
                    if tx.send(ReaderEvent::Line(line)).is_err() {
                        return;
                    }
                }
                Err(err) => {
                    let _ = tx.send(ReaderEvent::Io(err.to_string()));
                    return;
                }
            }
        }
        let _ = tx.send(ReaderEvent::Eof);
    });
    rx
}

fn app_server_idle_timeout() -> Duration {
    let secs = std::env::var(CODEX_APP_SERVER_IDLE_TIMEOUT_SECS_ENV)
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .filter(|secs| *secs > 0)
        .unwrap_or(120);
    Duration::from_secs(secs)
}

struct WireAudit {
    handle: Option<File>,
}

impl WireAudit {
    fn open(path: Option<&std::path::Path>) -> Result<Self> {
        let Some(path) = path else {
            return Ok(Self { handle: None });
        };
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|source| KimuraError::Io {
                context: format!("creating {}", parent.display()),
                source,
            })?;
        }
        let handle = File::create(path).map_err(|source| KimuraError::Io {
            context: format!("writing {}", path.display()),
            source,
        })?;
        Ok(Self {
            handle: Some(handle),
        })
    }

    fn log_message(&mut self, direction: &str, message: &Value) -> Result<()> {
        let Some(handle) = self.handle.as_mut() else {
            return Ok(());
        };
        let record = json!({
            "timestamp_ms": SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|elapsed| elapsed.as_millis())
                .unwrap_or(0),
            "direction": direction,
            "message": message,
        });
        let rendered =
            serde_json::to_string(&record).map_err(|source| KimuraError::JsonSerialize {
                context: "serializing app-server wire audit".to_string(),
                source,
            })?;
        handle
            .write_all(rendered.as_bytes())
            .and_then(|_| handle.write_all(b"\n"))
            .and_then(|_| handle.flush())
            .map_err(|source| KimuraError::Io {
                context: "writing app-server wire audit".to_string(),
                source,
            })
    }
}

fn send_request<W: Write>(
    writer: &mut W,
    wire_audit: &mut WireAudit,
    id: i64,
    method: &str,
    params: Value,
) -> Result<()> {
    let payload = json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": method,
        "params": params,
    });
    wire_audit.log_message("outbound", &payload)?;
    send_message(writer, &payload)
}

fn send_message<W: Write>(writer: &mut W, payload: &Value) -> Result<()> {
    let rendered = serde_json::to_string(payload).map_err(|source| KimuraError::JsonSerialize {
        context: "serializing app-server request".to_string(),
        source,
    })?;
    writer
        .write_all(rendered.as_bytes())
        .and_then(|_| writer.write_all(b"\n"))
        .and_then(|_| writer.flush())
        .map_err(|source| KimuraError::Io {
            context: "writing app-server request".to_string(),
            source,
        })
}

fn await_response<W: Write>(
    reader: &Receiver<ReaderEvent>,
    writer: &mut W,
    wire_audit: &mut WireAudit,
    expected_id: i64,
    auto_approval_execpolicy_exact_amendments: &[Vec<String>],
    auto_approval_execpolicy_prefix_amendments: &[Vec<String>],
    idle_timeout: Duration,
) -> Result<Value> {
    loop {
        let message = next_message(reader, wire_audit, idle_timeout)?;
        if message.get("method").is_some() {
            if message.get("id").is_some() {
                handle_server_request(
                    writer,
                    wire_audit,
                    &message,
                    auto_approval_execpolicy_exact_amendments,
                    auto_approval_execpolicy_prefix_amendments,
                )?;
            } else {
                handle_notification(&message)?;
            }
            continue;
        }
        if let Some(id) = message.get("id").and_then(Value::as_i64) {
            if message.get("error").is_some() {
                return Err(app_server_error("app-server request failed", &message));
            }
            if id == expected_id {
                return Ok(message.get("result").cloned().unwrap_or(Value::Null));
            }
            continue;
        }
    }
}

fn await_turn_completion<W: Write>(
    reader: &Receiver<ReaderEvent>,
    writer: &mut W,
    wire_audit: &mut WireAudit,
    thread_id: &str,
    auto_approval_execpolicy_exact_amendments: &[Vec<String>],
    auto_approval_execpolicy_prefix_amendments: &[Vec<String>],
    idle_timeout: Duration,
) -> Result<()> {
    loop {
        let message = next_message(reader, wire_audit, idle_timeout)?;
        if message.get("method").is_some() && message.get("id").is_some() {
            handle_server_request(
                writer,
                wire_audit,
                &message,
                auto_approval_execpolicy_exact_amendments,
                auto_approval_execpolicy_prefix_amendments,
            )?;
            continue;
        }
        if message.get("method").is_none() && message.get("id").is_some() {
            if message.get("error").is_some() {
                return Err(app_server_error("app-server request failed", &message));
            }
            continue;
        }

        let Some(method) = message.get("method").and_then(Value::as_str) else {
            continue;
        };
        if method == "turn/completed" {
            let params = message.get("params").cloned().unwrap_or(Value::Null);
            if params.get("threadId").and_then(Value::as_str) != Some(thread_id) {
                continue;
            }
            let status = params
                .get("turn")
                .and_then(|turn| turn.get("status"))
                .and_then(Value::as_str)
                .unwrap_or("failed");
            if status == "completed" {
                return Ok(());
            }
            return Err(KimuraError::Command(CommandError::Failed {
                program: "codex app-server".to_string(),
                stderr: format!(" turn ended with status {status}"),
            }));
        }
        handle_notification(&message)?;
    }
}

fn next_message(
    reader: &Receiver<ReaderEvent>,
    wire_audit: &mut WireAudit,
    idle_timeout: Duration,
) -> Result<Value> {
    let line = match reader.recv_timeout(idle_timeout) {
        Ok(ReaderEvent::Line(line)) => line,
        Ok(ReaderEvent::Eof) => {
            return Err(KimuraError::Command(CommandError::Failed {
                program: "codex app-server".to_string(),
                stderr: " app-server exited before turn completion".to_string(),
            }));
        }
        Ok(ReaderEvent::Io(error)) => {
            return Err(KimuraError::Command(CommandError::Failed {
                program: "codex app-server".to_string(),
                stderr: format!(" failed reading app-server response: {error}"),
            }));
        }
        Err(RecvTimeoutError::Timeout) => {
            return Err(KimuraError::Command(CommandError::Failed {
                program: "codex app-server".to_string(),
                stderr: format!(
                    " app-server produced no protocol messages for {}s",
                    idle_timeout.as_secs()
                ),
            }));
        }
        Err(RecvTimeoutError::Disconnected) => {
            return Err(KimuraError::Command(CommandError::Failed {
                program: "codex app-server".to_string(),
                stderr: " app-server response stream disconnected".to_string(),
            }));
        }
    };
    let message =
        serde_json::from_str::<Value>(&line).map_err(|source| KimuraError::JsonParse {
            path: std::path::PathBuf::from("<app-server-stdio>"),
            source,
        })?;
    wire_audit.log_message("inbound", &message)?;
    Ok(message)
}

fn handle_server_request<W: Write>(
    writer: &mut W,
    wire_audit: &mut WireAudit,
    message: &Value,
    auto_approval_execpolicy_exact_amendments: &[Vec<String>],
    auto_approval_execpolicy_prefix_amendments: &[Vec<String>],
) -> Result<()> {
    let Some(method) = message.get("method").and_then(Value::as_str) else {
        return Ok(());
    };
    let request_id = message
        .get("id")
        .cloned()
        .ok_or_else(|| KimuraError::ConfigShape("app-server request missing id".to_string()))?;

    match method {
        "item/commandExecution/requestApproval" => {
            let result = auto_approve_command_execution(
                message,
                auto_approval_execpolicy_exact_amendments,
                auto_approval_execpolicy_prefix_amendments,
            )?;
            let payload = json!({
                "jsonrpc": "2.0",
                "id": request_id,
                "result": result,
            });
            wire_audit.log_message("outbound", &payload)?;
            send_message(writer, &payload)
        }
        _ => Err(KimuraError::Command(CommandError::Failed {
            program: "codex app-server".to_string(),
            stderr: format!(" unsupported app-server request: {method}"),
        })),
    }
}

fn auto_approve_command_execution(
    message: &Value,
    auto_approval_execpolicy_exact_amendments: &[Vec<String>],
    auto_approval_execpolicy_prefix_amendments: &[Vec<String>],
) -> Result<Value> {
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let available_decisions = params
        .get("availableDecisions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let proposed_execpolicy_amendment = match params.get("proposedExecpolicyAmendment") {
        Some(value) => match strict_execpolicy_amendment(value) {
            Ok(amendment) => Some(amendment),
            Err(_) => return Ok(json!({ "decision": "decline" })),
        },
        None => None,
    };

    if let Some(amendment) = proposed_execpolicy_amendment.as_ref() {
        let exact_available = match available_decisions
            .iter()
            .map(decision_execpolicy_amendment)
            .collect::<Result<Vec<_>>>()
        {
            Ok(amendments) => amendments.iter().flatten().any(|value| value == amendment),
            Err(_) => return Ok(json!({ "decision": "decline" })),
        };
        if auto_approval_execpolicy_exact_amendments
            .iter()
            .any(|allowed| allowed == amendment)
            && exact_available
        {
            return Ok(json!({
                "decision": {
                    "acceptWithExecpolicyAmendment": {
                        "execpolicy_amendment": amendment,
                    }
                }
            }));
        }
        let prefix_available = match available_decisions
            .iter()
            .map(decision_execpolicy_amendment)
            .collect::<Result<Vec<_>>>()
        {
            Ok(amendments) => amendments.iter().flatten().any(|value| value == amendment),
            Err(_) => return Ok(json!({ "decision": "decline" })),
        };
        if auto_approval_execpolicy_prefix_amendments
            .iter()
            .any(|allowed| execpolicy_amendment_matches_prefix(allowed, amendment))
            && prefix_available
        {
            return Ok(json!({
                "decision": {
                    "acceptWithExecpolicyAmendment": {
                        "execpolicy_amendment": amendment,
                    }
                }
            }));
        }
    }

    if available_decisions
        .iter()
        .any(|decision| decision.as_str() == Some("decline"))
    {
        return Ok(json!({ "decision": "decline" }));
    }
    if available_decisions
        .iter()
        .any(|decision| decision.as_str() == Some("cancel"))
    {
        return Ok(json!({ "decision": "cancel" }));
    }
    Err(KimuraError::Command(CommandError::Failed {
        program: "codex app-server".to_string(),
        stderr: " unsupported approval decision surface".to_string(),
    }))
}

fn strict_execpolicy_amendment(value: &Value) -> Result<Vec<String>> {
    let items = value.as_array().ok_or_else(|| {
        KimuraError::ConfigShape("app-server execpolicy amendment must be an array".to_string())
    })?;
    items
        .iter()
        .map(|item| {
            item.as_str().map(ToOwned::to_owned).ok_or_else(|| {
                KimuraError::ConfigShape(
                    "app-server execpolicy amendment must contain only strings".to_string(),
                )
            })
        })
        .collect()
}

fn decision_execpolicy_amendment(decision: &Value) -> Result<Option<Vec<String>>> {
    let Some(value) = decision
        .get("acceptWithExecpolicyAmendment")
        .and_then(|value| value.get("execpolicy_amendment"))
    else {
        return Ok(None);
    };
    Ok(Some(strict_execpolicy_amendment(value)?))
}

fn execpolicy_amendment_matches_prefix(allowed_prefix: &[String], proposed: &[String]) -> bool {
    proposed.len() >= allowed_prefix.len()
        && allowed_prefix
            .iter()
            .zip(proposed.iter())
            .all(|(allowed, actual)| allowed == actual)
}

fn handle_notification(message: &Value) -> Result<()> {
    let Some(method) = message.get("method").and_then(Value::as_str) else {
        return Ok(());
    };
    match method {
        "item/agentMessage/delta" => {
            if let Some(delta) = message
                .get("params")
                .and_then(|params| params.get("delta"))
                .and_then(Value::as_str)
            {
                print!("{delta}");
                std::io::stdout()
                    .flush()
                    .map_err(|source| KimuraError::Io {
                        context: "flushing streamed app-server output".to_string(),
                        source,
                    })?;
            }
        }
        "error" => {
            let will_retry = message
                .get("params")
                .and_then(|params| params.get("willRetry"))
                .and_then(Value::as_bool)
                .unwrap_or(false);
            if will_retry {
                return Ok(());
            }
            return Err(app_server_error(
                "app-server notification reported an error",
                message,
            ));
        }
        _ => {}
    }
    Ok(())
}

fn app_server_error(context: &str, message: &Value) -> KimuraError {
    KimuraError::Command(CommandError::Failed {
        program: "codex app-server".to_string(),
        stderr: format!(" {context}: {}", message),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::process::Command;
    use std::sync::mpsc;

    #[test]
    fn retryable_error_notification_does_not_abort_session() {
        let message = json!({
            "method": "error",
            "params": {
                "willRetry": true,
                "error": {
                    "message": "Reconnecting... 2/5"
                }
            }
        });

        assert!(handle_notification(&message).is_ok());
    }

    #[test]
    fn non_retryable_error_notification_aborts_session() {
        let message = json!({
            "method": "error",
            "params": {
                "willRetry": false,
                "error": {
                    "message": "fatal"
                }
            }
        });

        let error = handle_notification(&message).expect_err("should fail");
        let rendered = format!("{error}");
        assert!(rendered.contains("app-server notification reported an error"));
        assert!(rendered.contains("fatal"));
    }

    #[test]
    fn auto_approves_allowed_execpolicy_amendment() {
        let message = json!({
            "method": "item/commandExecution/requestApproval",
            "params": {
                "availableDecisions": [
                    "accept",
                    {
                        "acceptWithExecpolicyAmendment": {
                            "execpolicy_amendment": ["kimura", "task", "status"]
                        }
                    },
                    "cancel"
                ],
                "proposedExecpolicyAmendment": ["kimura", "task", "status"]
            }
        });

        let result = auto_approve_command_execution(
            &message,
            &[],
            &[vec![
                "kimura".to_string(),
                "task".to_string(),
                "status".to_string(),
            ]],
        )
        .expect("approval response");

        assert_eq!(
            result,
            json!({
                "decision": {
                    "acceptWithExecpolicyAmendment": {
                        "execpolicy_amendment": ["kimura", "task", "status"]
                    }
                }
            })
        );
    }

    #[test]
    fn auto_approves_allowed_execpolicy_amendment_prefix_with_args() {
        let message = json!({
            "method": "item/commandExecution/requestApproval",
            "params": {
                "availableDecisions": [
                    "accept",
                    {
                        "acceptWithExecpolicyAmendment": {
                            "execpolicy_amendment": ["kimura", "do", "--help"]
                        }
                    },
                    "cancel"
                ],
                "proposedExecpolicyAmendment": ["kimura", "do", "--help"]
            }
        });

        let result = auto_approve_command_execution(
            &message,
            &[],
            &[vec!["kimura".to_string(), "do".to_string()]],
        )
        .expect("approval response");

        assert_eq!(
            result,
            json!({
                "decision": {
                    "acceptWithExecpolicyAmendment": {
                        "execpolicy_amendment": ["kimura", "do", "--help"]
                    }
                }
            })
        );
    }

    #[test]
    fn auto_approves_exact_execpolicy_amendment_only_for_matching_task_command() {
        let message = json!({
            "method": "item/commandExecution/requestApproval",
            "params": {
                "availableDecisions": [
                    "accept",
                    {
                        "acceptWithExecpolicyAmendment": {
                            "execpolicy_amendment": ["kimura", "task", "check", "7"]
                        }
                    },
                    "cancel"
                ],
                "proposedExecpolicyAmendment": ["kimura", "task", "check", "7"]
            }
        });

        let result = auto_approve_command_execution(
            &message,
            &[vec![
                "kimura".to_string(),
                "task".to_string(),
                "check".to_string(),
                "7".to_string(),
            ]],
            &[],
        )
        .expect("approval response");

        assert_eq!(
            result,
            json!({
                "decision": {
                    "acceptWithExecpolicyAmendment": {
                        "execpolicy_amendment": ["kimura", "task", "check", "7"]
                    }
                }
            })
        );
    }

    #[test]
    fn declines_exact_execpolicy_amendment_for_other_task() {
        let message = json!({
            "method": "item/commandExecution/requestApproval",
            "params": {
                "availableDecisions": [
                    "decline",
                    {
                        "acceptWithExecpolicyAmendment": {
                            "execpolicy_amendment": ["kimura", "task", "accept", "8"]
                        }
                    },
                    "cancel"
                ],
                "proposedExecpolicyAmendment": ["kimura", "task", "accept", "8"]
            }
        });

        let result = auto_approve_command_execution(
            &message,
            &[vec![
                "kimura".to_string(),
                "task".to_string(),
                "accept".to_string(),
                "7".to_string(),
            ]],
            &[],
        )
        .expect("approval response");

        assert_eq!(result, json!({ "decision": "decline" }));
    }

    #[test]
    fn declines_unapproved_command_execution_request() {
        let message = json!({
            "method": "item/commandExecution/requestApproval",
            "params": {
                "availableDecisions": ["decline", "cancel"],
                "proposedExecpolicyAmendment": ["kimura", "task", "accept"]
            }
        });

        let result = auto_approve_command_execution(&message, &[], &[]).expect("approval response");

        assert_eq!(result, json!({ "decision": "decline" }));
    }

    #[test]
    fn declines_malformed_proposed_execpolicy_amendment() {
        let message = json!({
            "method": "item/commandExecution/requestApproval",
            "params": {
                "availableDecisions": [
                    "decline",
                    {
                        "acceptWithExecpolicyAmendment": {
                            "execpolicy_amendment": ["kimura", "task", "status"]
                        }
                    }
                ],
                "proposedExecpolicyAmendment": ["kimura", 7]
            }
        });

        let result = auto_approve_command_execution(&message, &[], &[]).expect("approval response");

        assert_eq!(result, json!({ "decision": "decline" }));
    }

    #[test]
    fn declines_malformed_available_execpolicy_amendment() {
        let message = json!({
            "method": "item/commandExecution/requestApproval",
            "params": {
                "availableDecisions": [
                    "decline",
                    {
                        "acceptWithExecpolicyAmendment": {
                            "execpolicy_amendment": ["kimura", 7]
                        }
                    }
                ],
                "proposedExecpolicyAmendment": ["kimura", "task", "status"]
            }
        });

        let result = auto_approve_command_execution(
            &message,
            &[vec![
                "kimura".to_string(),
                "task".to_string(),
                "status".to_string(),
            ]],
            &[],
        )
        .expect("approval response");

        assert_eq!(result, json!({ "decision": "decline" }));
    }

    // @verifies TASK_LAUNCH.PRESETS.CODEX_WORK.FAILS_CLOSED_ON_APP_SERVER_IDLE_TIMEOUT
    #[test]
    fn next_message_times_out_when_app_server_goes_idle() {
        let (_tx, rx) = mpsc::channel();
        let mut wire_audit = WireAudit { handle: None };
        let error = next_message(&rx, &mut wire_audit, Duration::from_millis(10))
            .expect_err("idle channel should time out");
        assert!(error
            .to_string()
            .contains("app-server produced no protocol messages"));
    }

    // @verifies TASK_LAUNCH.PRESETS.CODEX.FAILS_ON_NONZERO_APP_SERVER_EXIT
    #[test]
    fn nonzero_app_server_exit_after_turn_completion_fails_closed() {
        let status = Command::new("/bin/sh")
            .args(["-lc", "exit 17"])
            .status()
            .expect("status");

        let error = ensure_clean_app_server_exit(status).expect_err("nonzero exit should fail");
        assert!(error.to_string().contains("codex app-server"));
        assert!(error.to_string().contains("17"));
    }
}
