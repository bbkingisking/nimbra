//! Any endpoint that speaks OpenAI's Chat Completions: Ollama, LM Studio, llama.cpp's
//! server, Jan and Foundry Local on this machine, and OpenAI, OpenRouter or vLLM with a key.

use std::io::BufReader;

use serde_json::{Value, json};
use url::Url;

use super::super::cheapest::Listed;
use super::super::http;
use super::super::model::{AiError, Cancel, Ending, Model, Request};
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
        let mut body = json!({
            "model": self.model,
            "stream": true,
            "messages": [
                { "role": "system", "content": request.system },
                { "role": "user", "content": request.user },
            ],
        });
        // The user's limit, the same for every model: a thinking model's thinking counts
        // against it too.
        if self.uses_completion_tokens() {
            body["max_completion_tokens"] = json!(request.max_tokens);
        } else {
            body["max_tokens"] = json!(request.max_tokens);
        }
        // Gemini thinks at length by default, and mail needs little of it: a little is
        // quicker and cheaper, and every Gemini model takes `low`.
        if is_gemini_host(&self.base) {
            body["reasoning_effort"] = json!("low");
        }
        body
    }

    /// OpenAI accepts `max_completion_tokens` for every chat model and rejects legacy
    /// `max_tokens` on GPT-5 and o-series models. Remote gateways forwarding those models
    /// need the same field, while local runtimes still expect `max_tokens`.
    fn uses_completion_tokens(&self) -> bool {
        if http::is_local(&self.base) {
            return false;
        }
        is_openai_host(&self.base) || is_openai_reasoning_family(&self.model)
    }
}

/// Google's Gemini API (`settings::GEMINI`), chosen as itself or as another service.
fn is_gemini_host(url: &Url) -> bool {
    url.host_str().is_some_and(|h| {
        h.trim_end_matches('.')
            .eq_ignore_ascii_case("generativelanguage.googleapis.com")
    })
}

fn is_openai_host(url: &Url) -> bool {
    url.host_str().is_some_and(|h| {
        h.trim_end_matches('.')
            .eq_ignore_ascii_case("api.openai.com")
    })
}

/// Whether `model` is an OpenAI GPT-5+ or o-series model (with or without a gateway
/// prefix like `openai/` or fine-tune prefix `ft:`).
fn is_openai_reasoning_family(model: &str) -> bool {
    let name = model
        .trim()
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let name = name.strip_prefix("ft:").unwrap_or(&name);
    if let Some(rest) = name.strip_prefix("gpt-") {
        return version_at_least(rest, 5);
    }
    if let Some(rest) = name.strip_prefix('o') {
        return version_at_least(rest, 1);
    }
    false
}

fn version_at_least(rest: &str, min_major: u32) -> bool {
    let digit_len = rest.bytes().take_while(u8::is_ascii_digit).count();
    if digit_len == 0 {
        return false;
    }
    let Ok(major) = rest[..digit_len].parse::<u32>() else {
        return false;
    };
    let boundary = matches!(
        rest.as_bytes().get(digit_len),
        None | Some(b'-' | b'.' | b'_' | b':')
    );
    major >= min_major && boundary
}

impl Model for OpenAiCompat {
    fn run(
        &self,
        request: &Request,
        cancel: &Cancel,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<Ending, AiError> {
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
        let mut ending = None;
        stream::lines(&mut reader, cancel, &mut |line| {
            let Some(data) = stream::sse_data(line) else {
                return Ok(true);
            };
            if data.trim() == "[DONE]" {
                ending.get_or_insert(Ending::Whole);
                return Ok(false);
            }
            match event(data)? {
                Event::Text(text) => on_text(&text),
                Event::Finished(end) => ending = Some(end),
                Event::Nothing => {}
            }
            Ok(true)
        })?;
        // Some servers end with `finish_reason` and no `[DONE]`; either is an ending.
        ending.ok_or(AiError::BadAnswer)
    }
}

#[derive(Debug, PartialEq)]
enum Event {
    Text(String),
    Finished(Ending),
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
    // `length`: stopped at `max_tokens`, unfinished. Anything else is the model's own end.
    match choice["finish_reason"].as_str() {
        Some("length") => return Ok(Event::Finished(Ending::Cut)),
        Some(_) => return Ok(Event::Finished(Ending::Whole)),
        None => {}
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
    use crate::ai::loopback::{Answer, Loopback};

    fn on(server: &Loopback, key: Option<&str>) -> OpenAiCompat {
        OpenAiCompat {
            base: http::endpoint(&server.base).unwrap(),
            model: "small".into(),
            key: key.map(Key::new),
        }
    }

    fn ask(model: &OpenAiCompat) -> (Vec<String>, Result<Ending, AiError>) {
        let request = Request {
            system: "Be brief.".into(),
            user: "Make this nicer: hi".into(),
            max_tokens: 64,
        };
        let mut parts = Vec::new();
        let ended = model.run(&request, &Cancel::new(), &mut |text| {
            parts.push(text.into())
        });
        (parts, ended)
    }

    #[test]
    fn an_answer_streams_in_parts_from_what_was_asked() {
        let server = Loopback::start(|_| Answer::Stream(vec!["Hello".into(), " there.".into()]));
        let (parts, ended) = ask(&on(&server, Some("sk-test")));
        assert_eq!(
            (parts, ended),
            (vec!["Hello".into(), " there.".into()], Ok(Ending::Whole))
        );
        let asked = server.asked();
        assert_eq!(asked.len(), 1);
        let (request, body) = (&asked[0], &asked[0].body);
        assert_eq!(
            (request.method.as_str(), request.path.as_str()),
            ("POST", "/v1/chat/completions")
        );
        assert_eq!(request.header("authorization"), Some("Bearer sk-test"));
        assert_eq!(request.header("accept"), Some("text/event-stream"));
        let body: Value = serde_json::from_str(body).unwrap();
        assert_eq!(body["model"], "small");
        assert_eq!(body["messages"][0]["content"], "Be brief.");
        assert_eq!(body["messages"][1]["content"], "Make this nicer: hi");
    }

    #[test]
    fn without_a_key_no_authorization_is_sent() {
        let server = Loopback::start(|_| Answer::Stream(vec!["ok".into()]));
        ask(&on(&server, None)).1.unwrap();
        assert_eq!(server.asked()[0].header("authorization"), None);
    }

    #[test]
    fn a_refusal_an_error_or_a_cut_answer_is_an_error() {
        let refused = Loopback::start(|_| Answer::Status(401));
        assert_eq!(ask(&on(&refused, None)).1, Err(AiError::Unauthorized));
        let error = r#"data: {"error":{"message":"no such model"}}"#;
        let failing = Loopback::start(move |_| Answer::Lines(vec![error.into()]));
        assert_eq!(ask(&on(&failing, None)).1, Err(AiError::Provider));
        let part = r#"data: {"choices":[{"delta":{"content":"Hel"}}]}"#;
        let cut = Loopback::start(move |_| Answer::Lines(vec![part.into()]));
        assert_eq!(
            ask(&on(&cut, None)),
            (vec!["Hel".into()], Err(AiError::BadAnswer))
        );
    }

    #[test]
    fn an_answer_ending_with_a_finish_reason_and_no_done_is_whole() {
        let stop = r#"data: {"choices":[{"delta":{},"finish_reason":"stop"}]}"#;
        let server = Loopback::start(move |_| Answer::Lines(vec![stop.into()]));
        assert_eq!(ask(&on(&server, None)).1, Ok(Ending::Whole));
    }

    #[test]
    fn an_answer_stopped_at_the_limit_is_cut() {
        let part = r#"data: {"choices":[{"delta":{"content":"Szia"}}]}"#;
        let length = r#"data: {"choices":[{"delta":{},"finish_reason":"length"}]}"#;
        let server = Loopback::start(move |_| {
            Answer::Lines(vec![part.into(), length.into(), "data: [DONE]".into()])
        });
        assert_eq!(
            ask(&on(&server, None)),
            (vec!["Szia".into()], Ok(Ending::Cut))
        );
    }

    #[test]
    fn the_models_are_listed_once_each_in_order_with_their_price() {
        let list = r#"{"data":[
            {"id":"zeta"},
            {"id":"alpha","pricing":{"prompt":"0.001","completion":"0.002"}},
            {"id":"zeta"},
            {"name":"no id"}
        ]}"#;
        let server = Loopback::start(move |_| Answer::Json(list.into()));
        let base = http::endpoint(&server.base).unwrap();
        let listed = models(&base, Some(&Key::new("sk-test"))).unwrap();
        let ids: Vec<_> = listed.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["alpha", "zeta"]);
        assert!((listed[0].price.unwrap() - 0.003).abs() < 1e-9);
        assert_eq!(listed[1].price, None);
        let asked = &server.asked()[0];
        assert_eq!(
            (asked.method.as_str(), asked.path.as_str()),
            ("GET", "/v1/models")
        );
        assert_eq!(asked.header("authorization"), Some("Bearer sk-test"));
    }

    #[test]
    fn reads_deltas() {
        let data = r#"{"choices":[{"index":0,"delta":{"content":"Hi"}}]}"#;
        assert_eq!(event(data), Ok(Event::Text("Hi".into())));
        let role_only = r#"{"choices":[{"index":0,"delta":{"role":"assistant"}}]}"#;
        assert_eq!(event(role_only), Ok(Event::Nothing));
        let stop = r#"{"choices":[{"index":0,"delta":{},"finish_reason":"stop"}]}"#;
        assert_eq!(event(stop), Ok(Event::Finished(Ending::Whole)));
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
        assert_eq!(body["max_tokens"], 100);
        assert!(body.get("max_completion_tokens").is_none());
    }

    #[test]
    fn only_gemini_is_asked_to_think_little() {
        let req = Request {
            system: "s".into(),
            user: "u".into(),
            max_tokens: 10_000,
        };
        let gemini = OpenAiCompat {
            base: http::endpoint(super::super::super::settings::GEMINI).unwrap(),
            model: "models/gemini-3.5-flash-lite".into(),
            key: Some(Key::new("k")),
        };
        let body = gemini.body(&req);
        assert_eq!(body["reasoning_effort"], "low");
        assert_eq!(body["max_tokens"], 10_000);
        assert!(body.get("max_completion_tokens").is_none());
        for base in ["https://openrouter.ai/api/v1", "http://localhost:11434/v1"] {
            let other = OpenAiCompat {
                base: http::endpoint(base).unwrap(),
                model: "google/gemini-3.5-flash-lite".into(),
                key: None,
            };
            assert!(other.body(&req).get("reasoning_effort").is_none(), "{base}");
        }
    }

    #[test]
    fn openai_uses_max_completion_tokens() {
        let req = Request {
            system: "s".into(),
            user: "u".into(),
            max_tokens: 400,
        };
        let nano = OpenAiCompat {
            base: http::endpoint("https://api.openai.com/v1").unwrap(),
            model: "gpt-5.4-nano".into(),
            key: Some(Key::new("k")),
        };
        let body = nano.body(&req);
        assert!(body.get("max_tokens").is_none());
        assert_eq!(body["max_completion_tokens"], 400);

        let o4 = OpenAiCompat {
            base: http::endpoint("https://api.openai.com/v1").unwrap(),
            model: "o4-mini".into(),
            key: Some(Key::new("k")),
        };
        let body = o4.body(&req);
        assert!(body.get("max_tokens").is_none());
        assert_eq!(body["max_completion_tokens"], 400);

        let gpt4o = OpenAiCompat {
            base: http::endpoint("https://api.openai.com/v1").unwrap(),
            model: "gpt-4o-mini".into(),
            key: Some(Key::new("k")),
        };
        let body = gpt4o.body(&req);
        assert!(body.get("max_tokens").is_none());
        assert_eq!(body["max_completion_tokens"], 400);
    }

    #[test]
    fn remote_gateways_use_max_completion_tokens_only_for_openai_reasoning_models() {
        let req = Request {
            system: "s".into(),
            user: "u".into(),
            max_tokens: 400,
        };
        for model in [
            "openai/gpt-5.4-nano",
            "gpt-5-mini",
            "gpt-5-chat-latest",
            "openai/o3-mini",
            "o1",
            "ft:gpt-5-nano:org::1",
        ] {
            let m = OpenAiCompat {
                base: http::endpoint("https://openrouter.ai/api/v1").unwrap(),
                model: model.into(),
                key: Some(Key::new("k")),
            };
            let body = m.body(&req);
            assert!(body.get("max_tokens").is_none(), "{model}");
            assert_eq!(body["max_completion_tokens"], 400, "{model}");
        }

        for model in [
            "anthropic/claude-haiku-4.5",
            "openai/gpt-4o-mini",
            "gpt-4.1-nano",
            "deepseek/deepseek-chat",
            "orca-2",
            "gpt-5b",
            "o0-test",
        ] {
            let m = OpenAiCompat {
                base: http::endpoint("https://openrouter.ai/api/v1").unwrap(),
                model: model.into(),
                key: Some(Key::new("k")),
            };
            let body = m.body(&req);
            assert_eq!(body["max_tokens"], 400, "{model}");
            assert!(body.get("max_completion_tokens").is_none(), "{model}");
        }

        // Local runtimes stay on `max_tokens` regardless of model name.
        let local = OpenAiCompat {
            base: http::endpoint("http://127.0.0.1:1234/v1").unwrap(),
            model: "gpt-5".into(),
            key: None,
        };
        let body = local.body(&req);
        assert_eq!(body["max_tokens"], 400);
        assert!(body.get("max_completion_tokens").is_none());
    }
}
