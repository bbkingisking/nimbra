//! The backends a request can go to. Each is a `Model`.

pub mod anthropic;
pub mod antigravity;
pub mod claude_cli;
pub mod codex_cli;
pub mod openai_compat;

/// An API key, kept out of `Debug` output and logs.
#[derive(Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct Key(String);

impl Key {
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into().trim().to_string())
    }

    /// The key itself, only for the request header that carries it.
    pub fn expose(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl std::fmt::Debug for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0.is_empty() {
            f.write_str("Key(none)")
        } else {
            f.write_str("Key(…)")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_never_print() {
        let key = Key::new("  sk-ant-secret  ");
        assert_eq!(key.expose(), "sk-ant-secret");
        assert!(!format!("{key:?}").contains("secret"));
    }
}
