//! The newsletter question ("Want news about new features?"): when it asks by itself, and
//! sending the address when someone says yes.
//!
//! It asks by itself once, ever: a minute into the third launch, or a later one if the app
//! was quit before that minute was up (or nothing could be shown then: `news_sheet.rs`).
//! Whether it has been shown, and how many launches there have been, are kept in
//! `news.json` in the data folder. It is marked as shown the moment it appears, so it never
//! appears by itself again, whatever the answer. Settings › About opens it at any time.
//!
//! Nothing is sent unless someone says yes: then the address they chose, and only that,
//! goes to nimbra.me, which adds it to the newsletter list (the website's
//! `app/api/subscribe`). Test copies and screenshots (`window_frame::kept`) never count a
//! launch, so they never ask by themselves.

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// The launch it first asks on.
pub const LAUNCH: u32 = 3;
/// How long into that launch it waits before asking.
pub const WAIT: Duration = Duration::from_secs(60);
/// How often it looks again when it could not be shown at that moment (the window in the
/// background, another sheet open, a message being written, no account yet).
pub const RETRY: Duration = Duration::from_secs(10);

const ENDPOINT: &str = "https://nimbra.me/api/subscribe";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NewsPrefs {
    /// Launches counted so far.
    pub launches: u32,
    /// The question has been shown (by itself, or from Settings).
    pub asked: bool,
}

impl NewsPrefs {
    /// Whether this launch should ask by itself (after `WAIT`).
    pub fn due(&self) -> bool {
        !self.asked && self.launches >= LAUNCH
    }

    /// The same, with one more launch counted.
    fn launched(self) -> NewsPrefs {
        NewsPrefs {
            launches: self.launches.saturating_add(1),
            ..self
        }
    }
}

fn path() -> Option<std::path::PathBuf> {
    crate::folders::data_file("news.json")
}

fn load() -> NewsPrefs {
    crate::window_frame::kept()
        .then(path)
        .flatten()
        .and_then(|path| std::fs::read(path).ok())
        .map(|bytes| parse(&bytes))
        .unwrap_or_default()
}

fn parse(bytes: &[u8]) -> NewsPrefs {
    serde_json::from_slice(bytes).unwrap_or_default()
}

/// Saves them off the main thread, written whole or not at all.
pub fn save(prefs: NewsPrefs) {
    let Some(path) = path().filter(|_| crate::window_frame::kept()) else {
        return;
    };
    std::thread::spawn(move || {
        let written = serde_json::to_vec(&prefs)
            .map_err(std::io::Error::other)
            .and_then(|json| crate::folders::write_whole(&path, &json));
        if written.is_err() {
            eprintln!("nimbra: could not save the newsletter question's state");
        }
    });
}

/// Counts this launch, and returns the state with it counted. A test copy or screenshot
/// counts nothing: it never asks by itself.
pub fn count_launch() -> NewsPrefs {
    if !crate::window_frame::kept() {
        return NewsPrefs::default();
    }
    let prefs = load().launched();
    save(prefs);
    prefs
}

/// Loosely an email address: one @ with something before it, a domain with a dot that
/// neither starts nor ends it, no spaces. The address is checked again where it is sent.
pub fn valid(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    email.len() <= 254
        && !local.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !email.chars().any(char::is_whitespace)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The address was refused as not one.
    Refused,
    /// nimbra.me could not be reached, or could not take it right now.
    Unreachable,
}

/// Where the address goes. A debug build may send it elsewhere (`NIMBRA_NEWS_URL`, such as
/// the website running on this computer); a release build only ever sends it to nimbra.me.
fn endpoint() -> String {
    if cfg!(debug_assertions)
        && let Some(url) = std::env::var("NIMBRA_NEWS_URL")
            .ok()
            .filter(|u| !u.trim().is_empty())
    {
        return url;
    }
    ENDPOINT.to_string()
}

/// Sends `email` to the newsletter list. Network, blocking: call it off the main thread.
pub fn subscribe(email: &str) -> Result<(), Failure> {
    let agent = crate::http::agent(
        crate::http::settings()
            .timeout_global(Some(Duration::from_secs(15)))
            .build(),
    );
    match agent
        .post(&endpoint())
        .send_json(serde_json::json!({ "email": email }))
    {
        Ok(_) => Ok(()),
        Err(ureq::Error::StatusCode(400)) => Err(Failure::Refused),
        Err(_) => Err(Failure::Unreachable),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_asks_from_the_third_launch_until_it_has_asked() {
        let first = NewsPrefs::default().launched();
        assert!(!first.due());
        let second = first.launched();
        assert!(!second.due());
        let third = second.launched();
        assert!(third.due());
        // Quit before it was shown: the next launch asks.
        assert!(third.launched().due());
        let asked = NewsPrefs {
            asked: true,
            ..third
        };
        assert!(!asked.due());
        assert!(!asked.launched().due());
    }

    #[test]
    fn its_state_survives_a_bad_or_old_file() {
        assert_eq!(parse(b"not json"), NewsPrefs::default());
        assert_eq!(parse(b"{}"), NewsPrefs::default());
        assert_eq!(
            parse(br#"{"launches":4,"asked":true}"#),
            NewsPrefs {
                launches: 4,
                asked: true
            }
        );
    }

    #[test]
    fn addresses_are_checked_loosely() {
        for good in ["mira@northwind.studio", "a.b+news@example.co.uk", "x@y.z"] {
            assert!(valid(good), "{good}");
        }
        for bad in [
            "",
            "mira",
            "@example.com",
            "mira@example",
            "mira@.com",
            "mira@example.",
            "mi ra@example.com",
            "a@b@example.com",
        ] {
            assert!(!valid(bad), "{bad}");
        }
        assert!(!valid(&format!("{}@example.com", "a".repeat(250))));
    }
}
