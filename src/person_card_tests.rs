//! A person's card, as a user opens it: from a sender's name in the reader, over a real kept
//! store with a server in memory (`app_tests`).

use super::a11y_tests::{A11yTree, press, redraw, screen_reader_on};
use super::app_tests::{
    OneApp, downloaded, fake_provider, launched_after, open_the_top, sign_in_anew, wait,
};
use super::*;
use gpui::VisualTestContext;
use nimbra_core::testing::Fake;

const ANA: &str = "ana@example.com";
const TOM: &str = "tom@example.com";
const ME: &str = "me@example.com";

fn someone(name: &str, address: &str) -> mail::Person {
    mail::Person {
        name: name.into(),
        address: address.into(),
    }
}

/// `Fake` where Tom wrote first in `now`, the user wrote `mine` to Ana, and Tom wrote `trio`
/// with Ana in copy: everything else is the fake's.
struct Letters(Arc<Fake>);

impl mail::Provider for Letters {
    fake_provider!(but threads and downloads);

    fn thread(&self, id: &str) -> anyhow::Result<Vec<mail::Message>> {
        let mut messages = self.0.thread(id)?;
        match id {
            "now" => {
                let mut first = self.0.thread(id)?.remove(0);
                first.key = "now-0".into();
                first.message_id = "<now-0@example.com>".into();
                first.from = someone("Tom Weaver", TOM);
                first.address = TOM.into();
                first.sender = "Tom Weaver".into();
                first.timestamp_ms -= 60_000;
                messages.insert(0, first);
            }
            "mine" | "mine-2" | "mine-3" | "mine-4" => {
                messages[0].to = vec![someone("Ana Silva", ANA)]
            }
            "forged" => {
                messages[0].to = vec![someone("Ana Silva", ANA)];
                messages[0].authenticity = mail::Authenticity::Fail;
            }
            // In her name, by someone else.
            "posing" => messages[0].authenticity = mail::Authenticity::Fail,
            "trio" => messages[0].cc = vec![someone("Ana Silva", ANA)],
            _ => {}
        }
        Ok(messages)
    }
    fn download(&self, message: &str, attachment: &str) -> anyhow::Result<Vec<u8>> {
        self.0.download(message, attachment)
    }
    fn save_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.0.save_draft(id, outgoing)
    }
    fn send_draft(&self, id: &str, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.0.send_draft(id, outgoing)
    }
    fn keep_as_draft(
        &self,
        id: Option<&str>,
        outgoing: &mail::Outgoing,
    ) -> anyhow::Result<mail::SavedDraft> {
        self.0.keep_as_draft(id, outgoing)
    }
    fn send_message(&self, outgoing: &mail::Outgoing) -> anyhow::Result<()> {
        self.0.send_message(outgoing)
    }
}

/// Ana's mail, the newest open: `now`. Then, with her, `plan` (with a file of hers), `mine`
/// (with one of the user's), `trio`, `old`, and `forged`, sent to her in the user's name by
/// someone else; without her, `near`, from an address that ends as hers, and `other`; and
/// `bin`, in Trash.
fn server() -> Arc<Fake> {
    let fake = Fake::new(ME);
    let now = chrono::Utc::now().timestamp_millis();
    for (minutes, id, name, address, label) in [
        (1, "now", "Ana Silva", ANA, "INBOX"),
        (5, "bin", "Ana Silva", ANA, "TRASH"),
        (7, "near", "Ana Other", "other.ana@example.com", "INBOX"),
        (10, "plan", "Ana Silva", ANA, "INBOX"),
        (20, "mine", "Me", ME, "SENT"),
        (30, "trio", "Tom Weaver", TOM, "INBOX"),
        (40, "old", "Ana Silva", ANA, "INBOX"),
        (45, "forged", "Me", ME, "INBOX"),
        (50, "other", "Tom Weaver", TOM, "INBOX"),
    ] {
        let mut thread = Fake::thread(id, &[label], now - minutes * 60_000);
        thread.sender = name.into();
        thread.sender_address = address.into();
        thread.senders = vec![address.into()];
        if matches!(id, "plan" | "mine" | "near" | "bin" | "forged") {
            with_file(&fake, &mut thread);
        }
        fake.add(thread);
    }
    fake
}

/// Gives a conversation of `fake` a file named after it.
fn with_file(fake: &Fake, thread: &mut mail::Summary) {
    let id = thread.id.clone();
    thread.has_attachments = Some(true);
    let file = mail::Attachment {
        message_id: format!("{id}-1"),
        attachment_id: "a".into(),
        name: format!("{id}.pdf"),
        mime: "application/pdf".into(),
        size: 2048,
        rfc_message_id: None,
    };
    fake.files.lock().unwrap().insert(id, vec![file]);
}

/// Adds a conversation with a file, from `address`, `seconds` old: newer than all of
/// `server`'s but the open one from 61 on.
fn add_with_file(fake: &Fake, id: &str, address: &str, labels: &[&str], seconds: i64) {
    let now = chrono::Utc::now().timestamp_millis();
    let mut thread = Fake::thread(id, labels, now - seconds * 1_000);
    thread.sender_address = address.into();
    thread.senders = vec![address.into()];
    with_file(fake, &mut thread);
    fake.add(thread);
}

/// The app with all that mail kept, `now` open, and a screen reader on.
fn launched(app: &mut gpui::TestAppContext) -> (OneApp, Entity<Nimbra>, &mut VisualTestContext) {
    let (one, _, nimbra, cx) = launched_with_others(app, &[]);
    (one, nimbra, cx)
}

/// The same with other accounts after it.
fn launched_with_others<'a>(
    app: &'a mut gpui::TestAppContext,
    others: &[Arc<Fake>],
) -> (
    OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &'a mut VisualTestContext,
) {
    launched_on(app, server(), others)
}

/// The same on `fake`'s mail.
fn launched_on<'a>(
    app: &'a mut gpui::TestAppContext,
    fake: Arc<Fake>,
    others: &[Arc<Fake>],
) -> (
    OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &'a mut VisualTestContext,
) {
    let letters = Arc::new(Letters(fake.clone()));
    let mut servers = vec![fake];
    servers.extend(others.iter().cloned());
    let (one, ids, nimbra, cx) = launched_after(app, &servers, move |ids| {
        sign_in_anew(&ids[0], letters);
        let mut settings = crate::settings::load();
        settings.keep_mail = nimbra_core::mailstore::Window::Everything;
        crate::settings::save(&settings).expect("the tests' settings");
        crate::settings::flush();
    });
    for _ in 0..600 {
        if nimbra.read_with(cx, |n, _| {
            n.fills.len() == servers.len() && n.fills.values().all(|f| f.progress().done)
        }) {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
        wait(cx, Duration::from_secs(1));
    }
    downloaded(&nimbra, cx);
    open_the_top(cx);
    until(&nimbra, cx, "the conversation is read", |n| {
        n.open_mail().is_some_and(|m| m.earlier.len() == 1)
    });
    screen_reader_on(cx);
    (one, ids, nimbra, cx)
}

/// Waits for `done`: what the store answers comes from threads of its own.
fn until(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
    what: &str,
    done: impl Fn(&Nimbra) -> bool,
) {
    for _ in 0..300 {
        if nimbra.read_with(cx, |n, _| done(n)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
        wait(cx, Duration::from_millis(50));
    }
    panic!("not so: {what}");
}

fn on_name(name: &str) -> String {
    t!("reading-person-menu", name = name).to_string()
}

/// Presses the name of `name`, and waits for all their card shows.
fn opened(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, name: &str) {
    redraw(cx);
    let button = A11yTree::of(cx).expect("Button", &on_name(name));
    press(cx, &button);
    filled(nimbra, cx);
}

fn filled(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) {
    until(nimbra, cx, "the card is open, and full", |n| {
        n.menu_open() && n.person_card.as_ref().is_some_and(|c| c.is_full())
    });
    redraw(cx);
}

fn listed(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> (Vec<String>, Vec<String>) {
    nimbra.read_with(cx, |n, _| n.person_card.as_ref().expect("a card").listed())
}

fn open_id(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> Option<String> {
    nimbra.read_with(cx, |n, _| n.open_mail().and_then(|m| m.id.clone()))
}

#[test]
fn a_senders_name_opens_their_last_conversations_and_files_both_ways() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    assert!(
        !nimbra.read_with(cx, |n, _| n.menu_open()),
        "never by itself"
    );
    opened(&nimbra, cx, "Ana Silva");
    // Not the open one, nor what is in Trash, nor a fourth.
    let (talks, files) = listed(&nimbra, cx);
    assert_eq!(talks, ["Subject plan", "Subject mine", "Subject trio"]);
    assert_eq!(files, ["plan.pdf", "mine.pdf"]);

    let tree = A11yTree::of(cx);
    tree.expect("Heading", "Ana Silva");
    for name in ["Subject plan", "Subject mine", "plan.pdf", "mine.pdf"] {
        tree.expect("Button", name);
    }
    // Who wrote is said, but for the person themself.
    let line = |subject: &str| {
        let row = tree.expect("Button", subject);
        row.description().unwrap_or_default().to_string()
    };
    assert!(line("Subject plan").starts_with("Snippet plan"));
    let said = |name: &str, id: &str| {
        t!(
            "reading-person-said",
            name = name,
            text = format!("Snippet {id}")
        )
        .to_string()
    };
    assert!(line("Subject mine").starts_with(&said(&t!("files-you"), "mine")));
    assert!(line("Subject trio").starts_with(&said("Tom", "trio")));
}

#[test]
fn a_folded_messages_name_opens_its_own_senders_card() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Tom Weaver");
    assert_eq!(
        listed(&nimbra, cx).0,
        ["Subject trio", "Subject other"],
        "Tom's, with none Ana alone wrote"
    );
    A11yTree::of(cx).expect("Dialog", &on_name("Tom Weaver"));
    nimbra.read_with(cx, |n, _| {
        // The message is as folded as it was.
        let mail = n.open_mail().expect("the conversation");
        assert!(!mail.earlier[0].expanded);
    });
}

#[test]
fn escape_and_a_click_elsewhere_close_it_and_nothing_else_changes() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.menu_open()));
    // A while later: a click as it closes is taken for the one that closed it.
    nimbra.update(cx, |n, _| n.menu_dismissed = None);
    opened(&nimbra, cx, "Ana Silva");
    let size = cx.update(|window, _| window.viewport_size());
    let elsewhere = gpui::point(size.width - px(20.), size.height - px(20.));
    cx.simulate_click(elsewhere, gpui::Modifiers::none());
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.menu_open()));
    assert_eq!(open_id(&nimbra, cx).as_deref(), Some("now"));
}

#[test]
fn the_keys_go_through_it_and_return_opens_a_conversation() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    // Show all, then the conversations: Tab goes on as ↓ does, and Shift-Tab back.
    cx.simulate_keystrokes("down tab down tab shift-tab");
    redraw(cx);
    let on = A11yTree::of(cx).focused().expect("the keys are on a row");
    assert_eq!(on.label(), Some("Subject mine"));
    cx.simulate_keystrokes("enter");
    until(&nimbra, cx, "it is open", |n| {
        n.open_mail().and_then(|m| m.id.clone()).as_deref() == Some("mine")
    });
    nimbra.read_with(cx, |n, _| {
        assert!(!n.menu_open());
        // Among all mail with her: the next is a key away.
        assert!(n.mailbox.base() == View::Search);
        assert_eq!(n.query, format!("with:{ANA}"));
    });
}

#[test]
fn a_file_opens_at_its_message_and_show_all_goes_to_files() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    let file = A11yTree::of(cx).expect("Button", "plan.pdf");
    press(cx, &file);
    until(&nimbra, cx, "its message is open", |n| {
        n.open_mail().and_then(|m| m.id.clone()).as_deref() == Some("plan")
    });
    nimbra.read_with(cx, |n, _| {
        let (_, file) = n.person_file.as_ref().expect("the file looked for");
        assert_eq!(file.name, "plan.pdf");
    });

    opened(&nimbra, cx, "Ana Silva");
    let all = A11yTree::of(cx).expect("Button", &t!("files-show-all"));
    press(cx, &all);
    until(&nimbra, cx, "her files are listed", |n| {
        n.mailbox.base() == View::Files && n.files.shown.len() == 1
    });
}

#[test]
fn show_all_finds_all_the_mail_with_them() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    let all = A11yTree::of(cx).expect("Button", &t!("reading-person-show-all"));
    let said = t!("actions-menu-find-with", address = ANA);
    assert_eq!(all.description(), Some(said.as_ref()));
    press(cx, &all);
    until(&nimbra, cx, "the search", |n| {
        n.mailbox.base() == View::Search && n.query == format!("with:{ANA}")
    });
}

#[test]
fn a_note_is_on_its_conversation() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    nimbra.read_with(cx, |n, _| {
        let plan = n.mails.iter().find(|m| m.id.as_deref() == Some("plan"));
        let plan = plan.expect("the conversation");
        let note = "Ask about the canal\nand the boat";
        let key = message_window::key_of(plan);
        crate::notes::set(n.account_of(plan), &key, note, "Subject plan");
    });
    opened(&nimbra, cx, "Ana Silva");
    let notes = nimbra.read_with(cx, |n, _| n.person_card.as_ref().unwrap().notes());
    assert_eq!(notes, [Some("Ask about the canal".into()), None, None]);
}

#[test]
fn ones_own_name_opens_nothing_and_the_palette_opens_the_other_persons() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    let mine = A11yTree::of(cx).expect("Button", "Subject mine");
    press(cx, &mine);
    until(&nimbra, cx, "it is open", |n| {
        n.open_mail().and_then(|m| m.id.clone()).as_deref() == Some("mine")
    });
    redraw(cx);
    assert!(A11yTree::of(cx).find("Button", &on_name("Me")).is_none());
    // The user wrote all of it: whom they wrote to.
    cx.dispatch_action(ShowPerson);
    filled(&nimbra, cx);
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.person_card.as_ref().unwrap().person.address, ANA)
    });
    assert!(!listed(&nimbra, cx).0.contains(&"Subject mine".to_string()));
}

#[test]
fn an_account_picked_in_search_and_left_there_is_not_the_cards() {
    let other = Fake::new("home@example.com");
    // Of the same id as one of the first account's.
    let mut plan = Fake::thread("plan", &["INBOX"], chrono::Utc::now().timestamp_millis());
    plan.subject = "Another account's".into();
    plan.sender_address = ANA.into();
    other.add(plan);
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with_others(&mut app, &[other]);
    nimbra.update(cx, |n, _| {
        assert_eq!(n.account_id, ids[0]);
        n.finder_scope = Some(super::finder::Scope::Account(ids[1].clone()));
    });
    opened(&nimbra, cx, "Ana Silva");
    let (talks, _) = listed(&nimbra, cx);
    assert_eq!(talks, ["Subject plan", "Subject mine", "Subject trio"]);
    let plan = A11yTree::of(cx).expect("Button", "Subject plan");
    press(cx, &plan);
    until(&nimbra, cx, "it is open", |n| {
        n.open_mail().and_then(|m| m.id.clone()).as_deref() == Some("plan")
    });
    nimbra.read_with(cx, |n, _| {
        let mail = n.open_mail().expect("the conversation");
        assert_eq!(n.account_of(&mail), ids[0]);
        assert_eq!(
            n.search_scope,
            super::finder::Scope::Account(ids[0].clone())
        );
    });

    // From the other account's mail found by a search, all files are that account's.
    nimbra.update(cx, |n, cx| {
        let from = nimbra_core::mailstore::FileFrom::Address(ANA.into());
        let scope = super::finder::Scope::Account(ids[1].clone());
        n.show_files_from(from, "Ana".into(), scope, cx)
    });
    until(&nimbra, cx, "the other account's files", |n| {
        n.account_id == ids[1] && n.mailbox == View::Files
    });
}

#[test]
fn a_card_asked_for_before_another_account_is_shown_does_not_open() {
    let other = Fake::new("home@example.com");
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_with_others(&mut app, &[other]);
    redraw(cx);
    let button = A11yTree::of(cx).expect("Button", &on_name("Ana Silva"));
    press(cx, &button);
    nimbra.update(cx, |n, cx| n.switch_account(ids[1].clone(), cx));
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(10));
        wait(cx, Duration::from_millis(50));
    }
    assert!(!nimbra.read_with(cx, |n, _| n.menu_open()));
}

#[test]
fn mail_that_failed_the_checks_is_not_listed_as_theirs() {
    let fake = server();
    add_with_file(&fake, "posing", ANA, &["INBOX"], 120);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_on(&mut app, fake, &[]);
    opened(&nimbra, cx, "Ana Silva");
    let (talks, files) = listed(&nimbra, cx);
    assert_eq!(talks, ["Subject plan", "Subject mine", "Subject trio"]);
    assert_eq!(files, ["plan.pdf", "mine.pdf"]);
}

#[test]
fn all_files_are_theirs_when_the_newest_are_the_users_own() {
    let fake = server();
    for (at, id) in ["mine-2", "mine-3", "mine-4"].into_iter().enumerate() {
        add_with_file(&fake, id, ME, &["SENT"], 120 + at as i64);
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_on(&mut app, fake, &[]);
    opened(&nimbra, cx, "Ana Silva");
    assert_eq!(
        listed(&nimbra, cx).1,
        ["mine-2.pdf", "mine-3.pdf", "mine-4.pdf"]
    );
    let all = A11yTree::of(cx).expect("Button", &t!("files-show-all"));
    press(cx, &all);
    until(&nimbra, cx, "her files alone are listed", |n| {
        n.mailbox.base() == View::Files
            && n.files.shown.len() == 1
            && n.files.shown[0].file.attachment.name == "plan.pdf"
    });
}

#[test]
fn all_files_of_someone_who_sent_none_are_the_mail_with_files() {
    let fake = server();
    fake.files.lock().unwrap().remove("plan");
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_on(&mut app, fake, &[]);
    opened(&nimbra, cx, "Ana Silva");
    assert_eq!(listed(&nimbra, cx).1, ["mine.pdf"]);
    let all = A11yTree::of(cx).expect("Button", &t!("files-show-all"));
    press(cx, &all);
    until(&nimbra, cx, "the search", |n| {
        n.mailbox.base() == View::Search && n.query == format!("with:{ANA} has:attachment")
    });
}

#[test]
fn files_of_a_shared_mailbox_do_not_hide_the_accounts_own() {
    let fake = server();
    for at in 0..14 {
        let id = format!("shared-{at}");
        add_with_file(&fake, &id, ANA, &[mail::SHARED, "S1"], 120 + at);
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_on(&mut app, fake, &[]);
    opened(&nimbra, cx, "Ana Silva");
    assert_eq!(listed(&nimbra, cx).1, ["plan.pdf", "mine.pdf"]);
}

#[test]
fn a_file_two_accounts_have_is_listed_once() {
    let other = Fake::new("home@example.com");
    add_with_file(&other, "plan", ANA, &["INBOX"], 600);
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with_others(&mut app, &[other]);
    nimbra.update(cx, |n, cx| n.select_mailbox(View::every(View::Inbox), cx));
    until(&nimbra, cx, "every inbox is listed", |n| {
        n.mails.iter().any(|m| m.id.as_deref() == Some("now"))
    });
    open_row(&nimbra, cx, "now");
    opened(&nimbra, cx, "Ana Silva");
    nimbra.read_with(cx, |n, _| assert!(n.mailbox.is_every()));
    assert_eq!(listed(&nimbra, cx).1, ["plan.pdf", "mine.pdf"]);
}

/// Opens the conversation `id` in the list, and waits for its messages.
fn open_row(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext, id: &str) {
    nimbra.update(cx, |n, cx| {
        let row = n.mails.iter().position(|m| m.id.as_deref() == Some(id));
        n.open(row.expect("it is listed"));
        n.open_selected(cx);
    });
    until(nimbra, cx, "it is read", |n| {
        n.open_mail()
            .is_some_and(|m| m.id.as_deref() == Some(id) && m.loaded)
    });
}

#[test]
fn the_file_opened_is_not_looked_for_in_another_search() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    let file = A11yTree::of(cx).expect("Button", "plan.pdf");
    press(cx, &file);
    until(&nimbra, cx, "its message is open", |n| {
        n.open_mail().and_then(|m| m.id.clone()).as_deref() == Some("plan")
    });
    let file = nimbra.read_with(cx, |n, _| {
        let (_, file) = n.person_file.clone().expect("the file looked for");
        assert!(n.file_target(&file));
        file
    });
    nimbra.update(cx, |n, cx| n.search_for("plan", None, cx));
    until(&nimbra, cx, "another search", |n| n.query == "plan");
    assert!(!nimbra.read_with(cx, |n, _| n.file_target(&file)));
}

#[test]
fn a_card_that_grows_stays_in_the_window() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    cx.simulate_resize(gpui::size(px(1280.), px(480.)));
    opened(&nimbra, cx, "Ana Silva");
    // As it was while the mail was still read: short, near the window's end.
    nimbra.update(cx, |n, _| {
        let (_, bounds, _) = n.menu_inline.as_mut().expect("drawn in the window");
        (bounds.1, bounds.3) = (360., 100.);
    });
    wait(cx, Duration::from_millis(100));
    let (_, y, _, h) = nimbra.read_with(cx, |n, _| n.menu_inline.as_ref().expect("still open").1);
    let end = cx.update(|window, _| crate::ui::from_screen(window.viewport_size().height));
    assert!(h > 100. && y >= 8.);
    assert!(y + h <= end - 8. || y == 8., "{y} + {h} in {end}");
}

#[test]
fn a_window_of_a_conversation_no_longer_listed_opens_the_card_too() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    cx.simulate_keystrokes("o");
    cx.run_until_parked();
    let handle = nimbra
        .read_with(cx, |n, _| n.message_windows.last().copied())
        .expect("a window of its own");
    // The main window moves on to Starred, which has nothing.
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Starred, cx));
    until(&nimbra, cx, "Starred is shown", |n| n.mails.is_empty());
    let mut own = VisualTestContext::from_window(handle.into(), &cx.cx);
    screen_reader_on(&mut own);
    opened(&nimbra, &mut own, "Ana Silva");
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.notice, None);
        assert_eq!(
            n.menu_inline.as_ref().map(|m| m.2),
            Some(handle.into()),
            "in the window it was opened from"
        );
    });
    let (talks, _) = listed(&nimbra, cx);
    assert_eq!(talks, ["Subject plan", "Subject mine", "Subject trio"]);
}

#[test]
fn tab_reaches_the_name_before_whom_the_message_went_to() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _nimbra, cx) = launched(&mut app);
    redraw(cx);
    let mut met = Vec::new();
    for _ in 0..12 {
        cx.simulate_keystrokes("tab");
        redraw(cx);
        let id = A11yTree::of(cx).focused().and_then(|n| n.element_id());
        met.push(id.unwrap_or_default());
    }
    let at = |what: &str| {
        met.iter()
            .position(|id| id.contains(what))
            .unwrap_or_else(|| panic!("no {what} in {met:?}"))
    };
    assert!(at("person-name") < at("recipients"), "{met:?}");
}

#[test]
fn its_parts_are_headings_and_what_it_says_in_their_place_is_a_status() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    opened(&nimbra, cx, "Ana Silva");
    let tree = A11yTree::of(cx);
    tree.expect("Heading", &t!("app-list-a11y"));
    tree.expect("Heading", &t!("app-view-files"));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    // Someone with no other conversation, a while later (`menu_dismissed`).
    nimbra.update(cx, |n, _| n.menu_dismissed = None);
    open_row(&nimbra, cx, "near");
    opened(&nimbra, cx, "Ana Other");
    let none = A11yTree::of(cx).expect("Status", &t!("reading-person-none"));
    assert_eq!(none.live(), Some("Polite"));
}
