//! What the user can ask for. Each action knows what it works on and how long an answer it
//! may need; the words the model reads are in `prompt.rs`.

/// A change of voice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Friendlier,
    MoreFormal,
    MoreDirect,
    MoreConfident,
}

impl Tone {
    pub const ALL: [Tone; 4] = [
        Tone::Friendlier,
        Tone::MoreFormal,
        Tone::MoreDirect,
        Tone::MoreConfident,
    ];

    /// The id used for its message key and shortcut (`ai-tone-friendlier`).
    pub fn id(self) -> &'static str {
        match self {
            Tone::Friendlier => "friendlier",
            Tone::MoreFormal => "more-formal",
            Tone::MoreDirect => "more-direct",
            Tone::MoreConfident => "more-confident",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Writes a new email (or a reply, with the thread) from a short instruction.
    Write {
        instruction: String,
    },
    /// Drafts a reply to the thread, optionally with what to say ("accept", "decline").
    Reply {
        intent: String,
    },
    Improve,
    FixGrammar,
    Shorten,
    Expand,
    Tone(Tone),
    /// Into a language, named as the user would (in their app's language or any other).
    Translate {
        language: String,
    },
    /// Anything else, in the user's own words, on the text.
    Ask {
        instruction: String,
    },
    /// A short summary of the thread being read.
    Summarize,
    /// The message being read, in another language.
    TranslateMessage {
        language: String,
    },
    /// A whole email signature, as HTML, from what the user asks (Settings › Composing):
    /// `earlier` are their asks before this one, in order, so a follow-up ("smaller")
    /// refines the signature they made. The signature as it is now is the job's text.
    Signature {
        instruction: String,
        earlier: Vec<String>,
    },
}

/// What an action needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Needs {
    /// Text to change: the selection or the draft.
    Text,
    /// A thread to read.
    Thread,
    /// Nothing but the instruction (the thread helps if there is one).
    Instruction,
}

impl Action {
    pub fn needs(&self) -> Needs {
        match self {
            Action::Write { .. } | Action::Signature { .. } => Needs::Instruction,
            Action::Reply { .. } | Action::Summarize | Action::TranslateMessage { .. } => {
                Needs::Thread
            }
            Action::Improve
            | Action::FixGrammar
            | Action::Shorten
            | Action::Expand
            | Action::Tone(_)
            | Action::Translate { .. }
            | Action::Ask { .. } => Needs::Text,
        }
    }

    /// Whether the answer replaces text in the draft (vs. being shown in the reader).
    pub fn edits_draft(&self) -> bool {
        !matches!(self, Action::Summarize | Action::TranslateMessage { .. })
    }

    /// The longest answer to allow, in tokens, for `input_chars` of text to work on.
    pub fn max_tokens(&self, input_chars: usize) -> u32 {
        // About four characters a token; room for the text to grow a little.
        let as_long = (input_chars / 4) as u32;
        let wanted = match self {
            Action::Summarize => 700,
            Action::Shorten => as_long + 200,
            Action::Expand => as_long * 2 + 600,
            Action::Write { .. } | Action::Reply { .. } => 1500,
            // A signature's HTML, inline styles and all, at most about 10 KB.
            Action::Signature { .. } => 4000,
            Action::TranslateMessage { .. } | Action::Translate { .. } => as_long * 2 + 400,
            _ => as_long + as_long / 2 + 400,
        };
        wanted.clamp(256, 8000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budgets_are_bounded() {
        assert_eq!(Action::Summarize.max_tokens(1_000_000), 700);
        assert_eq!(Action::Improve.max_tokens(0), 400);
        assert_eq!(Action::Expand.max_tokens(10_000_000), 8000);
        assert!(Action::Shorten.max_tokens(4000) < Action::Expand.max_tokens(4000));
    }

    #[test]
    fn reader_actions_do_not_edit() {
        assert!(!Action::Summarize.edits_draft());
        assert!(Action::Tone(Tone::Friendlier).edits_draft());
    }
}
