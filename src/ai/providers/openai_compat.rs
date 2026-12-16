//! Any endpoint that speaks OpenAI's Chat Completions: Ollama, LM Studio, llama.cpp's
//! server, Jan and Foundry Local on this machine, and OpenAI, OpenRouter or vLLM with a key.

use std::io::BufReader;

use serde_json::{Value, json};
use url::Url;

use super::super::cheapest::Listed;
use super::super::http;
use super::super::model::{AiError, Cancel, Model, Request};
use super::super::stream;
use super::Key;

pub struct OpenAiCompat {
    /// The API's base, ending in `/v1` for most (`http://localhost:11434/v1`).
    pub base: Url,
    pub model: String,
    /// None for a local runtime that takes no key.
    pub key: Option<Key>,
}

impl OpenAiCompat {
    fn body(&self, request: &Request) -> Value {
        json!({
            "model": self.model,
            "stream": true,
            "max_tokens": request.max_tokens,
            "messages": [
                { "role": "system", "content": request.system },
                { "role": "user", "content": request.user },
            ],
        })
    }
}

impl Model for OpenAiCompat {
    fn run(
        &self,
        request: &Request,
        cancel: &Cancel,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<(), AiError> {
        if self.model.trim().is_empty() {
            return Err(AiError::NotSetUp);
        }
        let url = http::join(&self.base, "chat/completions");
        let mut call = http::agent()
            .post(url.as_str())
            .header("Accept", "text/event-stream");
        if let Some(key) = &self.key {
            call = call.header("Authorization", &format!("Bearer {}", key.expose()));
        }
        let response = call.send_json(self.body(request)).map_err(http::failed)?;
        let mut reader = BufReader::new(response.into_body().into_reader());
        let mut done = false;
        stream::lines(&mut reader, cancel, &mut |line| {
            let Some(data) = stream::sse_data(line) else {
                return Ok(true);
            };
            if data.trim() == "[DONE]" {
                done = true;
                return Ok(false);
            }
            match event(data)? {
                Event::Text(text) => on_text(&text),
                Event::Finished => done = true,
                Event::Nothing => {}
            }
            Ok(true)
        })?;
        // Some servers end with `finish_reason` and no `[DONE]`; either is an ending.
        if done {
            Ok(())
        } else {
            Err(AiError::BadAnswer)
        }
    }
}

#[derive(Debug, PartialEq)]
enum Event {
    Text(String),
    Finished,
    Nothing,
}

fn event(data: &str) -> Result<Event, AiError> {
    let value: Value = serde_json::from_str(data).map_err(|_| AiError::BadAnswer)?;
    if value.get("error").is_some() {
        return Err(AiError::Provider);
    }
    let choice = &value["choices"][0];
    if let Some(text) = choice["delta"]["content"].as_str()
        && !text.is_empty()
    {
        return Ok(Event::Text(text.to_string()));
    }
    if choice["finish_reason"].is_string() {
        return Ok(match choice["finish_reason"].as_str() {
            Some("length") | Some("stop") | Some(_) => Event::Finished,
            None => Event::Nothing,
        });
    }
    Ok(Event::Nothing)
}

/// The models an endpoint offers (`GET /models`), for the picker.
/// Services that say what a model costs (OpenRouter) give `pricing.prompt` and
/// `pricing.completion` per token, as text; the two together are its price.
pub fn models(base: &Url, key: Option<&Key>) -> Result<Vec<Listed>, AiError> {
    let url = http::join(base, "models");
    let mut call = http::agent().get(url.as_str());
    if let Some(key) = key {
        call = call.header("Authorization", &format!("Bearer {}", key.expose()));
    }
    let value: Value = call
        .call()
        .map_err(http::failed)?
        .into_body()
        .read_json()
        .map_err(|_| AiError::BadAnswer)?;
    let price = |m: &Value, part: &str| {
        m["pricing"][part]
            .as_str()
            .and_then(|p| p.parse::<f64>().ok())
            .or_else(|| m["pricing"][part].as_f64())
    };
    let mut listed: Vec<Listed> = value["data"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|m| {
                    let id = m["id"].as_str()?.to_string();
                    let price = match (price(m, "prompt"), price(m, "completion")) {
                        (Some(a), Some(b)) => Some(a + b),
                        (a, b) => a.or(b),
                    };
                    Some(Listed { id, price })
                })
                .collect()
        })
        .unwrap_or_default();
    listed.sort_by(|a, b| a.id.cmp(&b.id));
    listed.dedup_by(|a, b| a.id == b.id);
    Ok(listed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_deltas() {
        let data = r#"{"choices":[{"index":0,"delta":{"content":"Hi"}}]}"#;
        assert_eq!(event(data), Ok(Event::Text("Hi".into())));
        let role_only = r#"{"choices":[{"index":0,"delta":{"role":"assistant"}}]}"#;
        assert_eq!(event(role_only), Ok(Event::Nothing));
        let stop = r#"{"choices":[{"index":0,"delta":{},"finish_reason":"stop"}]}"#;
        assert_eq!(event(stop), Ok(Event::Finished));
    }

    #[test]
    fn errors_are_errors() {
        assert_eq!(
            event(r#"{"error":{"message":"model not found"}}"#),
            Err(AiError::Provider)
        );
        assert_eq!(event("not json"), Err(AiError::BadAnswer));
    }

    #[test]
    fn body_has_no_tools() {
        let m = OpenAiCompat {
            base: http::endpoint("http://localhost:11434/v1").unwrap(),
            model: "qwen3.5:4b".into(),
            key: None,
        };
        let body = m.body(&Request {
            system: "s".into(),
            user: "u".into(),
            max_tokens: 100,
        });
        assert!(body.get("tools").is_none());
        assert_eq!(body["messages"][0]["role"], "system");
        assert_eq!(body["messages"][1]["content"], "u");
        assert_eq!(body["stream"], true);
    }
}
