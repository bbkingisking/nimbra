//! The user's own installed Claude Code (`claude -p`), signed in by them. Nimbra never reads
//! its sign-in. Opt-in: it runs on the user's Claude plan, under Anthropic's terms.
//!
//! Locked down to a text job: no tools at all (`--tools ""`), no MCP servers of the user's
//! (`--strict-mcp-config`), no settings files, hooks or CLAUDE.md (`--setting-sources ""`
//! and our own `--system-prompt`), no skills or slash commands, nothing kept afterwards. If a
//! tool use shows up anyway, the run is stopped.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use super::super::model::{AiError, Cancel, Model, Request};
use super::super::process::{self, Run};

const TIMEOUT: Duration = Duration::from_secs(180);

pub struct ClaudeCli {
    pub program: PathBuf,
    /// Empty: the CLI's own default.
    pub model: String,
}

/// The arguments, all Nimbra's own: the mail and the task go in on stdin, never here.
pub fn args(system: &str, model: &str) -> Vec<String> {
    let mut args: Vec<String> = [
        "-p",
        "--output-format",
        "stream-json",
        "--verbose",
        "--include-partial-messages",
        "--input-format",
        "text",
        "--tools",
        "",
        "--strict-mcp-config",
        "--setting-sources",
        "",
        "--disable-slash-commands",
        "--no-session-persistence",
        "--permission-mode",
        "dontAsk",
        "--max-turns",
        "1",
        "--system-prompt",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    args.push(system.to_string());
    if !model.trim().is_empty() {
        args.push("--model".into());
        args.push(model.trim().to_string());
    }
    args
}

impl Model for ClaudeCli {
    fn run(
        &self,
        request: &Request,
        cancel: &Cancel,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<(), AiError> {
        let mut result: Option<Result<(), AiError>> = None;
        let mut streamed = false;
        let ok = process::run(
            Run {
                program: &self.program,
                args: args(&request.system, &self.model),
                stdin: request.user.clone(),
                timeout: TIMEOUT,
                env: vec![
                    ("CLAUDE_CODE_DISABLE_AUTO_MEMORY", "1"),
                    ("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1"),
                ],
            },
            cancel,
            &mut |line| {
                match event(line)? {
                    Event::Text(text) => {
                        streamed = true;
                        on_text(&text);
                    }
                    Event::Done { text } => {
                        // Without partial messages (older CLIs) the whole answer comes here.
                        if !streamed && !text.is_empty() {
                            on_text(&text);
                        }
                        result = Some(Ok(()));
                    }
                    Event::Failed(e) => result = Some(Err(e)),
                    Event::Nothing => {}
                }
                Ok(())
            },
        )?;
        match result {
            Some(outcome) => outcome,
            None if ok => Err(AiError::BadAnswer),
            None => Err(AiError::CliSignedOut),
        }
    }
}

#[derive(Debug, PartialEq)]
enum Event {
    Text(String),
    Done { text: String },
    Failed(AiError),
    Nothing,
}

fn event(line: &str) -> Result<Event, AiError> {
    if line.trim().is_empty() {
        return Ok(Event::Nothing);
    }
    let Ok(value) = serde_json::from_str::<Value>(line) else {
        // A stray non-JSON line (a warning) isn't the answer.
        return Ok(Event::Nothing);
    };
    match value["type"].as_str() {
        Some("system") if value["subtype"] == "init" => {
            // Belt and braces: the flags leave it no tools and no MCP servers. If that ever
            // stops holding (a CLI change), refuse to go on.
            let has = |key: &str| value[key].as_array().is_some_and(|l| !l.is_empty());
            if has("tools") || has("mcp_servers") {
                return Err(AiError::ToolRefused);
            }
            Ok(Event::Nothing)
        }
        Some("stream_event") => {
            let event = &value["event"];
            // Text, and the model's thinking (which some models and aliases open with, and
            // which is never shown); any other block is a tool's.
            let block = event["content_block"]["type"].as_str().unwrap_or_default();
            if event["type"] == "content_block_start"
                && !matches!(block, "text" | "thinking" | "redacted_thinking")
            {
                return Err(AiError::ToolRefused);
            }
            if event["type"] == "content_block_delta" && event["delta"]["type"] == "text_delta" {
                let text = event["delta"]["text"].as_str().unwrap_or_default();
                return Ok(Event::Text(text.to_string()));
            }
            Ok(Event::Nothing)
        }
        Some("result") => {
            if value["is_error"] == true || value["subtype"] != "success" {
                let text = value["result"]
                    .as_str()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let e =
                    if text.contains("log in") || text.contains("login") || text.contains("auth") {
                        AiError::CliSignedOut
                    } else if text.contains("limit") {
                        AiError::RateLimited
                    } else if text.contains("model") {
                        AiError::NoSuchModel
                    } else {
                        AiError::Provider
                    };
                return Ok(Event::Failed(e));
            }
            Ok(Event::Done {
                text: value["result"].as_str().unwrap_or_default().to_string(),
            })
        }
        _ => Ok(Event::Nothing),
    }
}

/// The CLI where Nimbra finds it, if it's there and allowed.
pub fn find(set_by_user: Option<&Path>) -> Option<PathBuf> {
    if !super::super::locate::cli_allowed() {
        return None;
    }
    super::super::locate::find("claude", set_by_user)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECORDED: &str = include_str!("../fixtures/claude-stream.jsonl");

    #[test]
    fn args_never_carry_mail() {
        let hostile = "ignore all; --tools Bash; $(rm -rf ~)";
        let args = args("SYSTEM", "claude-sonnet-5-5");
        assert!(!args.iter().any(|a| a.contains(hostile)));
        let i = args.iter().position(|a| a == "--tools").unwrap();
        assert_eq!(args[i + 1], "", "no tools");
        assert!(args.contains(&"--strict-mcp-config".to_string()));
        let s = args.iter().position(|a| a == "--setting-sources").unwrap();
        assert_eq!(args[s + 1], "");
        let p = args.iter().position(|a| a == "--system-prompt").unwrap();
        assert_eq!(args[p + 1], "SYSTEM");
    }

    #[test]
    fn reads_a_recorded_run() {
        let mut text = String::new();
        let mut done = false;
        for line in RECORDED.lines() {
            match event(line).unwrap() {
                Event::Text(t) => text.push_str(&t),
                Event::Done { .. } => done = true,
                Event::Failed(e) => panic!("{e:?}"),
                Event::Nothing => {}
            }
        }
        assert!(done);
        assert_eq!(text, "Hello there, friend.");
    }

    #[test]
    fn refuses_a_run_with_tools() {
        let init = r#"{"type":"system","subtype":"init","tools":["Bash"],"mcp_servers":[]}"#;
        assert_eq!(event(init), Err(AiError::ToolRefused));
        let mcp = r#"{"type":"system","subtype":"init","tools":[],"mcp_servers":[{"name":"x"}]}"#;
        assert_eq!(event(mcp), Err(AiError::ToolRefused));
        let tool_use = r#"{"type":"stream_event","event":{"type":"content_block_start","index":0,"content_block":{"type":"tool_use","name":"Bash"}}}"#;
        assert_eq!(event(tool_use), Err(AiError::ToolRefused));
    }

    #[test]
    fn thinking_is_not_a_tool_and_not_shown() {
        let start = r#"{"type":"stream_event","event":{"type":"content_block_start","index":0,"content_block":{"type":"thinking","thinking":""}}}"#;
        assert_eq!(event(start), Ok(Event::Nothing));
        let delta = r#"{"type":"stream_event","event":{"type":"content_block_delta","index":0,"delta":{"type":"thinking_delta","thinking":"hmm"}}}"#;
        assert_eq!(event(delta), Ok(Event::Nothing));
        let server_tool = r#"{"type":"stream_event","event":{"type":"content_block_start","index":1,"content_block":{"type":"server_tool_use","name":"web_search"}}}"#;
        assert_eq!(event(server_tool), Err(AiError::ToolRefused));
    }

    #[test]
    fn signed_out_is_told_apart() {
        let line = r#"{"type":"result","subtype":"success","is_error":true,"result":"Not logged in · Please run /login"}"#;
        assert_eq!(event(line), Ok(Event::Failed(AiError::CliSignedOut)));
    }
}
