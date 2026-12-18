//! Anthropic's Messages API, with the user's own API key.

use std::io::BufReader;

use serde_json::{Value, json};
use url::Url;

use super::super::cheapest::Listed;
use super::super::http;
use super::super::model::{AiError, Cancel, Ending, Model, Request};
use super::super::stream;
use super::Key;

pub const BASE: &str = "https://api.anthropic.com";
const VERSION: &str = "2023-06-01";

pub struct Anthropic {
    pub base: Url,
    pub model: String,
    pub key: Key,
}

impl Anthropic {
    fn body(&self, request: &Request) -> Value {
        json!({
            "model": self.model,
            "max_tokens": request.max_tokens,
            "stream": true,
            "system": request.system,
            "messages": [ { "role": "user", "content": request.user } ],
        })
    }
}

impl Model for Anthropic {
    fn run(
        &self,
        request: &Request,
        cancel: &Cancel,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<Ending, AiError> {
        if self.model.trim().is_empty() || self.key.expose().is_empty() {
            return Err(AiError::NotSetUp);
        }
        let url = http::join(&self.base, "v1/messages");
        let response = http::agent()
            .post(url.as_str())
            .header("x-api-key", self.key.expose())
            .header("anthropic-version", VERSION)
            .header("Accept", "text/event-stream")
            .send_json(self.body(request))
            .map_err(http::failed)?;
        let mut reader = BufReader::new(response.into_body().into_reader());
        let mut done = false;
        let mut ending = Ending::Whole;
        stream::lines(&mut reader, cancel, &mut |line| {
            let Some(data) = stream::sse_data(line) else {
                return Ok(true);
            };
            match event(data)? {
                Event::Text(text) => on_text(&text),
                Event::Cut => ending = Ending::Cut,
                Event::Stop => {
                    done = true;
                    return Ok(false);
                }
                Event::Nothing => {}
            }
            Ok(true)
        })?;
        if done {
            Ok(ending)
        } else {
            Err(AiError::BadAnswer)
        }
    }
}

#[derive(Debug, PartialEq)]
enum Event {
    Text(String),
    /// Stopped at `max_tokens`: the answer so far is unfinished.
    Cut,
    Stop,
    Nothing,
}

fn event(data: &str) -> Result<Event, AiError> {
    let value: Value = serde_json::from_str(data).map_err(|_| AiError::BadAnswer)?;
    match value["type"].as_str() {
        Some("content_block_delta") if value["delta"]["type"] == "text_delta" => Ok(Event::Text(
            value["delta"]["text"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
        )),
        Some("message_delta") if value["delta"]["stop_reason"] == "max_tokens" => Ok(Event::Cut),
        Some("message_stop") => Ok(Event::Stop),
        Some("error") => Err(match value["error"]["type"].as_str() {
            Some("overloaded_error") | Some("rate_limit_error") => AiError::RateLimited,
            Some("authentication_error") | Some("permission_error") => AiError::Unauthorized,
            Some("request_too_large") => AiError::TooLong,
            Some("not_found_error") => AiError::NoSuchModel,
            _ => AiError::Provider,
        }),
        _ => Ok(Event::Nothing),
    }
}

/// The models the key can use (`GET /v1/models`), for the picker.
pub fn models(base: &Url, key: &Key) -> Result<Vec<Listed>, AiError> {
    let url = http::join(base, "v1/models");
    let value: Value = http::agent()
        .get(url.as_str())
        .query("limit", "100")
        .header("x-api-key", key.expose())
        .header("anthropic-version", VERSION)
        .call()
        .map_err(http::failed)?
        .into_body()
        .read_json()
        .map_err(|_| AiError::BadAnswer)?;
    Ok(value["data"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|m| m["id"].as_str().map(Listed::named))
                .collect()
        })
        .unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_text_deltas() {
        let delta = r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Hel"}}"#;
        assert_eq!(event(delta), Ok(Event::Text("Hel".into())));
        assert_eq!(event(r#"{"type":"ping"}"#), Ok(Event::Nothing));
        assert_eq!(event(r#"{"type":"message_stop"}"#), Ok(Event::Stop));
        let cut = r#"{"type":"message_delta","delta":{"stop_reason":"max_tokens"}}"#;
        assert_eq!(event(cut), Ok(Event::Cut));
        let whole = r#"{"type":"message_delta","delta":{"stop_reason":"end_turn"}}"#;
        assert_eq!(event(whole), Ok(Event::Nothing));
    }

    #[test]
    fn maps_errors() {
        let overloaded = r#"{"type":"error","error":{"type":"overloaded_error","message":"x"}}"#;
        assert_eq!(event(overloaded), Err(AiError::RateLimited));
        let auth = r#"{"type":"error","error":{"type":"authentication_error","message":"x"}}"#;
        assert_eq!(event(auth), Err(AiError::Unauthorized));
    }

    #[test]
    fn body_has_no_tools() {
        let m = Anthropic {
            base: http::endpoint(BASE).unwrap(),
            model: "claude-sonnet-5-5".into(),
            key: Key::new("k"),
        };
        let body = m.body(&Request {
            system: "s".into(),
            user: "u".into(),
            max_tokens: 10,
        });
        assert!(body.get("tools").is_none());
        assert_eq!(body["system"], "s");
        assert_eq!(body["messages"][0]["role"], "user");
    }
}
