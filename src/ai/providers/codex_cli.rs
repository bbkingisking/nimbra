//! The user's own installed Codex CLI (`codex exec`), signed in by them (ChatGPT or an API
//! key). Nimbra never reads its sign-in.
//!
//! Codex is an agent with a shell, and its feature names change from release to release,
//! so disabling them by name would fail open. Instead it fails closed: the user's config,
//! rules and MCP servers are ignored (`--ignore-user-config`, `--ignore-rules`), the sandbox
//! is read-only in an empty folder, nothing is kept (`--ephemeral`), and the JSON events are
//! watched: anything but the agent's message and its reasoning (a command, a file change, a
//! tool or web call) ends the run at once, before its result can reach the model.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use super::super::model::{AiError, Cancel, Model, Request};
use super::super::process::{self, Run};

const TIMEOUT: Duration = Duration::from_secs(180);

/// The only items a text job may produce.
const ALLOWED_ITEMS: &[&str] = &["agent_message", "reasoning"];

pub struct CodexCli {
    pub program: PathBuf,
    /// Empty: the CLI's own default.
    pub model: String,
}

/// The arguments, all Nimbra's own; the prompt goes in on stdin (`-`).
pub fn args(model: &str) -> Vec<String> {
    let mut args: Vec<String> = [
        "exec",
        "--json",
        "--color",
        "never",
        "--ephemeral",
        "--ignore-user-config",
        "--ignore-rules",
        "--sandbox",
        "read-only",
        "--skip-git-repo-check",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    if !model.trim().is_empty() {
        args.push("--model".into());
        args.push(model.trim().to_string());
    }
    args.push("-".into());
    args
}

/// Codex has no system prompt of its own to replace: ours leads the input.
fn input(request: &Request) -> String {
    format!("{}\n\n{}", request.system, request.user)
}

impl Model for CodexCli {
    fn run(
        &self,
        request: &Request,
        cancel: &Cancel,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<(), AiError> {
        let mut answer: Option<String> = None;
        let mut failed: Option<AiError> = None;
        let ok = process::run(
            Run {
                program: &self.program,
                args: args(&self.model),
                stdin: input(request),
                timeout: TIMEOUT,
                env: vec![],
            },
            cancel,
            &mut |line| {
                match event(line)? {
                    Event::Message(text) => answer = Some(text),
                    Event::Failed(e) => failed = Some(e),
                    Event::Nothing => {}
                }
                Ok(())
            },
        )?;
        if let Some(e) = failed {
            return Err(e);
        }
        match answer {
            Some(text) => {
                on_text(&text);
                Ok(())
            }
            None if ok => Err(AiError::BadAnswer),
            None => Err(AiError::CliSignedOut),
        }
    }
}

#[derive(Debug, PartialEq)]
enum Event {
    /// A finished agent message; the last one is the answer.
    Message(String),
    Failed(AiError),
    Nothing,
}

fn event(line: &str) -> Result<Event, AiError> {
    let Ok(value) = serde_json::from_str::<Value>(line) else {
        return Ok(Event::Nothing);
    };
    let kind = value["type"].as_str().unwrap_or_default();
    if kind.starts_with("item.") {
        let item = value["item"]["type"].as_str().unwrap_or_default();
        if !ALLOWED_ITEMS.contains(&item) {
            if item == "error" {
                return Ok(Event::Failed(AiError::Provider));
            }
            return Err(AiError::ToolRefused);
        }
        if kind == "item.completed" && item == "agent_message" {
            let text = value["item"]["text"].as_str().unwrap_or_default();
            return Ok(Event::Message(text.to_string()));
        }
        return Ok(Event::Nothing);
    }
    match kind {
        "turn.failed" | "error" => {
            let text = value
                .pointer("/error/message")
                .or_else(|| value.get("message"))
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_ascii_lowercase();
            let e = if text.contains("login") || text.contains("auth") || text.contains("401") {
                AiError::CliSignedOut
            } else if text.contains("limit") || text.contains("429") {
                AiError::RateLimited
            } else {
                AiError::Provider
            };
            Ok(Event::Failed(e))
        }
        _ => Ok(Event::Nothing),
    }
}

/// The CLI where Nimbra finds it, if it's there and allowed.
pub fn find(set_by_user: Option<&Path>) -> Option<PathBuf> {
    if !super::super::locate::cli_allowed() {
        return None;
    }
    super::super::locate::find("codex", set_by_user)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_never_carry_mail_and_lock_it_down() {
        let args = args("");
        assert_eq!(
            args.last().map(String::as_str),
            Some("-"),
            "prompt on stdin"
        );
        for needed in [
            "--ephemeral",
            "--ignore-user-config",
            "--ignore-rules",
            "--skip-git-repo-check",
            "--json",
        ] {
            assert!(args.iter().any(|a| a == needed), "{needed}");
        }
        let s = args.iter().position(|a| a == "--sandbox").unwrap();
        assert_eq!(args[s + 1], "read-only");
        assert!(!args.iter().any(|a| a.contains("danger") || a == "--trust"));
    }

    #[test]
    fn takes_the_agent_message() {
        let line = r#"{"type":"item.completed","item":{"id":"item_1","type":"agent_message","text":"Hi Ana,"}}"#;
        assert_eq!(event(line), Ok(Event::Message("Hi Ana,".into())));
        let thinking =
            r#"{"type":"item.completed","item":{"id":"item_0","type":"reasoning","text":"..."}}"#;
        assert_eq!(event(thinking), Ok(Event::Nothing));
    }

    #[test]
    fn any_tool_ends_the_run() {
        for item in [
            "command_execution",
            "file_change",
            "mcp_tool_call",
            "web_search",
            "todo_list",
            "something_new",
        ] {
            let line = format!(r#"{{"type":"item.started","item":{{"id":"i","type":"{item}"}}}}"#);
            assert_eq!(event(&line), Err(AiError::ToolRefused), "{item}");
        }
    }

    #[test]
    fn failures_are_told_apart() {
        let signed_out =
            r#"{"type":"turn.failed","error":{"message":"401 Unauthorized: please login"}}"#;
        assert_eq!(event(signed_out), Ok(Event::Failed(AiError::CliSignedOut)));
        let limit = r#"{"type":"error","message":"usage limit reached"}"#;
        assert_eq!(event(limit), Ok(Event::Failed(AiError::RateLimited)));
    }
}
