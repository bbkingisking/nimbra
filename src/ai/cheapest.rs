//! The model picked for the user until they pick one: the cheapest that writes mail well.
//!
//! - A service that says what its models cost (OpenRouter) gets its lowest paid price. Free
//!   models are skipped: free tiers often keep or train on what they're sent.
//! - Otherwise it goes by name: Anthropic's Haiku, OpenAI's nano then mini, Gemini's
//!   Flash-Lite then Flash, and so on, a released model before a preview.
//!   Models that don't write text (embeddings, images, speech) are never picked.
//! - On this computer nothing costs money: the smallest model of 3B parameters or more,
//!   which is quick and still writes well.
//! - Claude Code gets its Haiku alias. Codex can't list its models, so it keeps its own.

use super::settings::Provider;

/// A model a provider listed, and what it costs when the provider says.
#[derive(Clone, Debug, PartialEq)]
pub struct Listed {
    pub id: String,
    /// Prompt plus answer price per token, when the provider gives one.
    pub price: Option<f64>,
}

impl Listed {
    pub fn named(id: &str) -> Self {
        Self {
            id: id.to_string(),
            price: None,
        }
    }
}

/// The model a CLI starts on until the user picks one.
pub fn cli_default(provider: Provider) -> Option<&'static str> {
    match provider {
        Provider::ClaudeCode => Some("haiku"),
        _ => None,
    }
}

/// The cheapest of `models` that can write mail, for `provider`.
pub fn pick(provider: Provider, models: &[Listed]) -> Option<String> {
    let usable: Vec<&Listed> = models.iter().filter(|m| writes_text(&m.id)).collect();
    if provider == Provider::Local {
        return smallest(&usable);
    }
    // What the service says it costs, when it says: the lowest paid price.
    let priced = usable
        .iter()
        .filter(|m| !m.id.ends_with(":free"))
        .filter_map(|m| m.price.filter(|p| *p > 0.).map(|p| (p, *m)))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((_, model)) = priced {
        return Some(model.id.clone());
    }
    usable
        .iter()
        .filter(|m| !m.id.ends_with(":free"))
        .min_by(|a, b| {
            tier(&a.id)
                .cmp(&tier(&b.id))
                // A released model before a preview, which can change or go away.
                .then(a.id.contains("preview").cmp(&b.id.contains("preview")))
                // An alias (`claude-haiku-5-5`) before a dated snapshot of it.
                .then(dated(&a.id).cmp(&dated(&b.id)))
                // Newer versions sort later by name: the newest first.
                .then(b.id.cmp(&a.id))
        })
        .map(|m| m.id.clone())
}

/// Whether a model writes text, by its name.
fn writes_text(id: &str) -> bool {
    let id = id.to_ascii_lowercase();
    const NOT_TEXT: &[&str] = &[
        "embed",
        "whisper",
        "tts",
        "dall-e",
        "image",
        "audio",
        "realtime",
        "moderation",
        "transcribe",
        "speech",
        "rerank",
        "search",
        "computer-use",
        "codex",
        // Google's video, music, robot and voice-conversation models.
        "veo",
        "lyria",
        "robotics",
        "live",
    ];
    !NOT_TEXT.iter().any(|w| id.contains(w))
}

/// Cheaper families first, by name.
fn tier(id: &str) -> u8 {
    let id = id.to_ascii_lowercase();
    let has = |w: &str| id.contains(w);
    if has("nano") || has("haiku") || has("flash-lite") || has("lite") {
        0
    } else if has("mini") || has("flash") || has("small") || has("8b") {
        1
    } else if has("opus") || has("-pro") || has("large") || has("ultra") || has("fable") {
        3
    } else {
        2
    }
}

/// Whether the name ends in a date (`-2026-08-14`, `-20260814`): a snapshot of an alias.
fn dated(id: &str) -> bool {
    let tail: String = id
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    tail.chars().filter(char::is_ascii_digit).count() >= 8
}

/// The smallest local model of at least 3B parameters; else the smallest whose size the
/// name says; else the first.
fn smallest(models: &[&Listed]) -> Option<String> {
    let sized: Vec<(f32, &Listed)> = models
        .iter()
        .filter_map(|m| size(&m.id).map(|s| (s, *m)))
        .collect();
    let best = |list: Vec<&(f32, &Listed)>| {
        list.into_iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, m)| m.id.clone())
    };
    best(sized.iter().filter(|(s, _)| *s >= 3.).collect())
        .or_else(|| best(sized.iter().collect()))
        .or_else(|| models.first().map(|m| m.id.clone()))
}

/// Billions of parameters, from a tag in the name: `qwen3.5:9b`, `gemma4:e4b`,
/// `llama3.2:3b-instruct-q4_K_M`.
fn size(id: &str) -> Option<f32> {
    id.to_ascii_lowercase()
        .split([':', '-', '_', '/', ' '])
        .filter_map(|token| {
            let token = token.strip_prefix('e').unwrap_or(token);
            let number = token.strip_suffix('b')?;
            number.parse::<f32>().ok().filter(|n| *n > 0.)
        })
        .next()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(ids: &[&str]) -> Vec<Listed> {
        ids.iter().map(|id| Listed::named(id)).collect()
    }

    #[test]
    fn anthropic_gets_the_newest_haiku() {
        let models = named(&[
            "claude-opus-5-5",
            "claude-sonnet-5-5",
            "claude-haiku-4-5-20251001",
            "claude-haiku-5-5",
            "claude-haiku-5-5-20260901",
        ]);
        assert_eq!(
            pick(Provider::Anthropic, &models).as_deref(),
            Some("claude-haiku-5-5")
        );
    }

    #[test]
    fn openai_gets_nano_then_mini_and_never_a_non_text_model() {
        let models = named(&[
            "text-embedding-3-small",
            "gpt-image-2",
            "gpt-5.5",
            "gpt-5.5-mini",
            "gpt-5.5-nano",
            "whisper-1",
            "gpt-realtime-mini",
        ]);
        assert_eq!(
            pick(Provider::OpenAi, &models).as_deref(),
            Some("gpt-5.5-nano")
        );
        let no_nano = named(&["gpt-5.5", "gpt-5.5-mini", "text-embedding-3-small"]);
        assert_eq!(
            pick(Provider::OpenAi, &no_nano).as_deref(),
            Some("gpt-5.5-mini")
        );
    }

    #[test]
    fn gemini_gets_the_newest_released_flash_lite_and_never_a_non_text_model() {
        let models = named(&[
            "models/gemini-3.8-flash",
            "models/gemini-3.1-flash-lite",
            "models/gemini-3.5-flash-lite",
            "models/gemini-3.6-flash-lite-preview",
            "models/gemini-3.5-flash-image",
            "models/gemini-3.5-flash-preview-tts",
            "models/gemini-live-3.5-flash",
            "models/gemini-embedding-2",
            "models/imagen-4.0-generate-001",
            "models/veo-3.1-generate-preview",
            "models/gemini-3.1-pro",
        ]);
        assert_eq!(
            pick(Provider::Gemini, &models).as_deref(),
            Some("models/gemini-3.5-flash-lite")
        );
        let no_lite = named(&["models/gemini-3.8-flash", "models/gemini-3.1-pro"]);
        assert_eq!(
            pick(Provider::Gemini, &no_lite).as_deref(),
            Some("models/gemini-3.8-flash")
        );
    }

    #[test]
    fn a_priced_service_gets_its_lowest_paid_price() {
        let models = vec![
            Listed {
                id: "big/model".into(),
                price: Some(0.00002),
            },
            Listed {
                id: "small/model".into(),
                price: Some(0.0000002),
            },
            Listed {
                id: "small/model:free".into(),
                price: Some(0.),
            },
            Listed {
                id: "odd/model".into(),
                price: Some(0.),
            },
        ];
        assert_eq!(
            pick(Provider::Custom, &models).as_deref(),
            Some("small/model")
        );
    }

    #[test]
    fn local_gets_the_smallest_that_writes_well() {
        let models = named(&[
            "nomic-embed-text:latest",
            "qwen3.5:9b",
            "gemma4:e4b",
            "qwen3.5:0.8b",
            "gemma4:26b",
        ]);
        assert_eq!(
            pick(Provider::Local, &models).as_deref(),
            Some("gemma4:e4b")
        );
        let tiny = named(&["qwen3.5:0.8b", "smollm:1.7b"]);
        assert_eq!(
            pick(Provider::Local, &tiny).as_deref(),
            Some("qwen3.5:0.8b")
        );
        let no_size = named(&["my-model"]);
        assert_eq!(pick(Provider::Local, &no_size).as_deref(), Some("my-model"));
    }

    #[test]
    fn nothing_usable_is_nothing() {
        assert_eq!(pick(Provider::OpenAi, &named(&["whisper-1"])), None);
        assert_eq!(pick(Provider::Anthropic, &[]), None);
    }

    #[test]
    fn claude_code_starts_on_haiku() {
        assert_eq!(cli_default(Provider::ClaudeCode), Some("haiku"));
        assert_eq!(cli_default(Provider::Codex), None);
    }

    #[test]
    fn reads_sizes() {
        assert_eq!(size("llama3.2:3b-instruct-q4_K_M"), Some(3.));
        assert_eq!(size("qwen3.5:9b"), Some(9.));
        assert_eq!(size("gemma4:e4b"), Some(4.));
        assert_eq!(size("qwen3.5"), None);
    }
}
