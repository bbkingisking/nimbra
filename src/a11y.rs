//! What screen readers (VoiceOver, Narrator, NVDA, JAWS, Orca) are told about Nimbra's
//! windows, through GPUI's AccessKit tree. Brief: `tasks/desktop/accessibility.md`.
//!
//! An element is in the tree only with an `.id(..)` and a `.role(..)`; everything else is
//! invisible to a screen reader (decoration should stay so). The shared builders in `ui`
//! return a plain `Div`, so the caller names them once it has given them an id:
//!
//! ```ignore
//! use crate::a11y::Accessible as _;
//! // An icon button with a tooltip: the tooltip's words and key name it too.
//! icon_button(t, "x")
//!     .id("clear-search")
//!     .role(gpui::Role::Button)
//!     .labelled_tip(t.dark, t!("sidebar-clear-search"), "Esc")
//! // A text button: its own words.
//! button(t, ButtonKind::Primary, &label, None).id("save").a11y_button(label.clone())
//! ```
//!
//! A text field (`input::TextInput`) is named by its placeholder unless given a label with
//! `TextInput::set_label`. The main window's panes are landmarks already (`panes::Landmark`:
//! `Navigation` "sidebar", `Region` "thread-list", `Main` "reader"); an area's own
//! structure (a `Tree`, a `List`, a `Toolbar`) nests inside its pane.
//!
//! Work that only a screen reader needs (a row's spoken summary, say) waits for
//! `window.is_a11y_active()`: nothing extra is built while nobody listens. Where no window
//! is at hand (a builder in `ui`), `listening()` says the same for the app.

use gpui::{Live, Role, SharedString, StatefulInteractiveElement, Window};
use std::sync::atomic::{AtomicBool, Ordering};

/// A screen reader has been on for one of the app's windows (`note_listening`).
static LISTENING: AtomicBool = AtomicBool::new(false);

/// Notes whether a screen reader is on for `window`, as it draws. A window calls it first
/// thing in its frame (the main window does), or at the end (`csd::window`, for every
/// window that has one): then, the first time, it asks for another frame, so what was
/// built before it this frame is built again with the words.
///
/// Once on, it stays on: a screen reader connects to each window as it looks at it, and
/// stays, so a window it has not reached yet is labelled when it does. Off, the builders
/// that check it build nothing a screen reader alone needs.
pub fn note_listening(window: &mut Window) {
    if !LISTENING.load(Ordering::Relaxed) && window.is_a11y_active() {
        LISTENING.store(true, Ordering::Relaxed);
        // Not `request_animation_frame`: that names the view being drawn, so it panics
        // outside a draw (a test's update).
        window.on_next_frame(|window, _| window.refresh());
    }
}

/// Whether a screen reader has been on for any of the app's windows (`note_listening`):
/// whether to build what only it needs, where no `Window` is at hand to ask.
pub fn listening() -> bool {
    LISTENING.load(Ordering::Relaxed)
}

/// Words a screen reader says as one phrase ("Unread, Ana, Lunch"): the parts that aren't
/// blank, trimmed, with the pause the language puts between them (`spoken-separator-a11y`:
/// ", " in English, "、" in Japanese). Built only while one listens.
pub fn spoken_join<S: AsRef<str>>(parts: impl IntoIterator<Item = S>) -> String {
    join_spoken(parts, &t!("spoken-separator-a11y"))
}

/// Sentences a screen reader says one after the other ("Today. Failed"), blank ones left
/// out (`spoken-sentence-separator-a11y`: ". " in English, "。" in Japanese).
pub fn spoken_sentences<S: AsRef<str>>(parts: impl IntoIterator<Item = S>) -> String {
    join_spoken(parts, &t!("spoken-sentence-separator-a11y"))
}

/// Text drawn on several lines, said as one phrase: its lines, `spoken_join`ed.
pub fn spoken_lines(text: &str) -> String {
    spoken_join(text.lines())
}

fn join_spoken<S: AsRef<str>>(parts: impl IntoIterator<Item = S>, between: &str) -> String {
    let parts: Vec<S> = parts.into_iter().collect();
    parts
        .iter()
        .map(|part| part.as_ref().trim())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(between)
}

/// How a node that changes is said: a status when the reader is free, an alert at once.
pub fn live_of(role: Role) -> Option<Live> {
    match role {
        Role::Status => Some(Live::Polite),
        Role::Alert => Some(Live::Assertive),
        _ => None,
    }
}

/// Shorthands for the accessibility builder calls Nimbra repeats.
pub trait Accessible: StatefulInteractiveElement + Sized {
    /// A button for a screen reader, named `label` (a `t!` message: what it does, as
    /// "Archive", not how it looks).
    fn a11y_button(self, label: impl Into<SharedString>) -> Self {
        self.role(Role::Button).aria_label(label)
    }

    /// The tooltip `ui::tip` builds, and the same words as the element's name and its key
    /// as its shortcut for a screen reader: an icon button says what its tooltip says.
    /// `key` as `ui::tip` takes it (empty for none). Give the element its role too.
    fn labelled_tip(
        self,
        dark: bool,
        label: impl Into<SharedString>,
        key: impl Into<SharedString>,
    ) -> Self {
        let (label, key): (SharedString, SharedString) = (label.into(), key.into());
        let named = self.aria_label(label.clone());
        // The shortcut written out only for a screen reader (`listening`): it is formatted.
        let named = if key.is_empty() || !listening() {
            named
        } else {
            named.aria_keyshortcuts(crate::shortcuts::shown(&key))
        };
        named.tooltip(crate::ui::tip(dark, label, key))
    }
}

impl<E: StatefulInteractiveElement> Accessible for E {}
