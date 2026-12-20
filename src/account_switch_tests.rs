//! Switching between accounts that are already connected: the account comes back as it
//! was left (its list, mailbox, selection and counts), at once, on the connection and store
//! already open for it, and what was on its way for the account left never lands in the
//! one shown (in GPUI's test app, with servers in memory, as `app_tests`).

use super::app_tests::{launched_with, rows};
use super::*;
use nimbra_core::testing::Fake;

/// A server with `count` conversations in the inbox, a minute apart: `{name}0` the newest.
fn inbox_of(email: &str, name: &str, count: usize) -> Arc<Fake> {
    let fake = Fake::new(email);
    let now = chrono::Utc::now().timestamp_millis();
    for i in 0..count {
        let at = now - (i as i64 + 1) * 60_000;
        fake.add(Fake::thread(&format!("{name}{i}"), &["INBOX"], at));
    }
    fake
}

/// Two accounts launched, the first shown, and the second connected in the background with
/// its store open, as they are a few seconds after launch.
fn two_connected(
    app: &mut gpui::TestAppContext,
) -> (
    super::app_tests::OneApp,
    Vec<String>,
    Entity<Nimbra>,
    &mut gpui::VisualTestContext,
) {
    let (work, home) = (
        inbox_of("me@work.example", "w", 60),
        inbox_of("me@home.example", "h", 60),
    );
    let (one, ids, nimbra, cx) = launched_with(app, &[work, home]);
    for _ in 0..50 {
        let ready = nimbra.read_with(cx, |nimbra, _| {
            nimbra.others.contains_key(&ids[1]) && nimbra.other_stores.contains_key(&ids[1])
        });
        if ready {
            return (one, ids, nimbra, cx);
        }
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
    }
    panic!("the second account never connected in the background");
}

fn shown(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> String {
    nimbra.read_with(cx, |nimbra, _| nimbra.account_id.clone())
}

/// Switches to `id`, and how long until its list was there to draw, running the app's work
/// a task at a time (wall clock: the store's and the keychain's work is real here). Whether
/// it was there as the switch returned, before any task ran.
fn timed_switch(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    id: &str,
) -> (Duration, bool) {
    let listed = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| {
            nimbra.status == Status::Ready && !nimbra.visible().is_empty()
        })
    };
    let began = std::time::Instant::now();
    nimbra.update(cx, |nimbra, cx| nimbra.switch_account(id.to_string(), cx));
    let at_once = listed(nimbra, cx);
    for _ in 0..10_000 {
        if listed(nimbra, cx) {
            break;
        }
        if !cx.executor().tick() {
            cx.executor().advance_clock(Duration::from_millis(10));
        }
    }
    (began.elapsed(), at_once)
}

#[test]
fn switching_to_a_connected_account_shows_its_list_at_once() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_connected(&mut app);
    let mut times = Vec::new();
    // To the other account and back, a few times: each switch is to one shown before.
    for round in 0..6 {
        let to = &ids[(round + 1) % 2];
        let (took, at_once) = timed_switch(&nimbra, cx, to);
        assert_eq!(&shown(&nimbra, cx), to);
        cx.run_until_parked();
        times.push((took, at_once));
    }
    for (took, at_once) in &times {
        eprintln!(
            "account switch: list there in {:.2} ms{}",
            took.as_secs_f64() * 1000.0,
            if *at_once {
                " (as the switch returned)"
            } else {
                ""
            }
        );
    }
    // Every switch after the first to each account is to one already shown.
    assert!(
        times.iter().skip(2).all(|(_, at_once)| *at_once),
        "{times:?}"
    );
}

#[test]
fn back_to_an_account_its_view_and_counts_are_as_they_were_left() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_connected(&mut app);
    // Work's list, a thread a few rows down picked, scrolled down a little.
    let scrolled = gpui::point(px(0.), px(-120.));
    nimbra.update(cx, |nimbra, cx| {
        nimbra.selected = 4;
        nimbra.list_scroll.set_offset(scrolled);
        cx.notify();
    });
    cx.run_until_parked();
    let left = |nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |nimbra, _| {
            (
                nimbra.mailbox,
                nimbra.selected,
                nimbra.counts.get("INBOX").copied(),
                nimbra.account.clone(),
            )
        })
    };
    let work_view = left(&nimbra, cx);
    let work_rows = rows(&nimbra, cx);
    assert!(work_rows.len() > 4);
    // To home: its own list, nothing of work's.
    nimbra.update(cx, |nimbra, cx| nimbra.switch_account(ids[1].clone(), cx));
    cx.run_until_parked();
    let home_rows = rows(&nimbra, cx);
    assert!(
        home_rows.iter().all(|id| id.starts_with('h')),
        "{home_rows:?}"
    );
    nimbra.update(cx, |nimbra, cx| {
        nimbra.selected = 2;
        cx.notify();
    });
    // Back to work: as it was left, as the switch returns.
    nimbra.update(cx, |nimbra, cx| nimbra.switch_account(ids[0].clone(), cx));
    assert_eq!(rows(&nimbra, cx), work_rows);
    assert_eq!(left(&nimbra, cx), work_view);
    cx.run_until_parked();
    assert_eq!(rows(&nimbra, cx), work_rows);
    assert_eq!(left(&nimbra, cx).1, 4, "the thread picked stays picked");
    let offset = nimbra.read_with(cx, |nimbra, _| nimbra.list_scroll.offset());
    assert_eq!(offset, scrolled, "scrolled as far as it was");
    // And home as it was left too.
    nimbra.update(cx, |nimbra, cx| nimbra.switch_account(ids[1].clone(), cx));
    assert_eq!(rows(&nimbra, cx), home_rows);
    assert_eq!(nimbra.read_with(cx, |n, _| n.selected), 2);
}

#[test]
fn what_was_on_its_way_for_the_account_left_does_not_land_in_the_one_shown() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_connected(&mut app);
    // A check of work's inbox on its way as the switch happens.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.refresh(cx);
        nimbra.switch_account(ids[1].clone(), cx);
    });
    cx.run_until_parked();
    let listed = rows(&nimbra, cx);
    assert!(!listed.is_empty());
    assert!(listed.iter().all(|id| id.starts_with('h')), "{listed:?}");
    // And one of work's, started before switching away and back, does not either: home's
    // check is the one that lands.
    nimbra.update(cx, |nimbra, cx| {
        nimbra.refresh(cx);
        nimbra.switch_account(ids[0].clone(), cx);
        nimbra.switch_account(ids[1].clone(), cx);
    });
    cx.run_until_parked();
    let listed = rows(&nimbra, cx);
    assert!(listed.iter().all(|id| id.starts_with('h')), "{listed:?}");
    assert_eq!(shown(&nimbra, cx), ids[1]);
}

#[test]
fn the_account_left_goes_back_to_the_background_checks_and_the_one_shown_leaves_them() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_connected(&mut app);
    let (work_store, home_store, home_db) = nimbra.read_with(cx, |nimbra, _| {
        (
            nimbra.store.clone().expect("work's store is open"),
            nimbra
                .other_stores
                .get(&ids[1])
                .cloned()
                .expect("home's store is open"),
            nimbra.db_of(&ids[1]).expect("home's mail is kept"),
        )
    });
    nimbra.update(cx, |nimbra, cx| nimbra.switch_account(ids[1].clone(), cx));
    // Connected as the switch returns: nothing is read from the keychain.
    nimbra.read_with(cx, |nimbra, _| {
        assert!(nimbra.connection.is_some());
        assert!(!nimbra.keychain.any());
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |nimbra, _| {
        // The same stores, handed over, not opened again.
        let shown = nimbra.store.clone().expect("home's store is shown");
        assert!(Arc::ptr_eq(&shown, &home_store), "home's store is reused");
        let db = nimbra.db_of(&ids[1]).expect("home's mail is kept");
        assert!(Arc::ptr_eq(&db, &home_db), "home's mail database is reused");
        let away = nimbra
            .other_stores
            .get(&ids[0])
            .expect("work's store stays open");
        assert!(Arc::ptr_eq(away, &work_store));
        // Work is checked in the background now, and home no longer is.
        assert!(nimbra.others.contains_key(&ids[0]));
        assert!(!nimbra.others.contains_key(&ids[1]));
        assert!(!nimbra.other_stores.contains_key(&ids[1]));
    });
}

#[test]
fn back_to_an_account_whose_picked_thread_was_cleared_the_next_one_is_picked() {
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = two_connected(&mut app);
    // Work's third and fifth rows cleared (archived, on their way out), the fifth picked.
    let next = nimbra.update(cx, |nimbra, cx| {
        nimbra.done[2] = true;
        nimbra.done[4] = true;
        nimbra.selected = 4;
        cx.notify();
        nimbra.mails[5].id.clone().expect("a thread")
    });
    nimbra.update(cx, |nimbra, cx| nimbra.switch_account(ids[1].clone(), cx));
    cx.run_until_parked();
    nimbra.update(cx, |nimbra, cx| nimbra.switch_account(ids[0].clone(), cx));
    // Back on work, the thread under it is picked, as after clearing it.
    let picked = nimbra.read_with(cx, |nimbra, _| nimbra.mails[nimbra.selected].id.clone());
    assert_eq!(picked, Some(next));
}
