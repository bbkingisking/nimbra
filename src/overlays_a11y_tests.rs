//! The overlays as a screen reader gets them: a row's menu, the search panel and the
//! command palette, opened in the app's window (`a11y_tests` reads the tree).

use super::*;
use crate::app::a11y_tests::{A11yTree, redraw, screen_reader_on};
use crate::app::app_tests::{launched_with, wait};
use gpui::VisualTestContext;
use nimbra_core::testing::Fake;

/// An account whose inbox has `w1`, and whose older mail, out of the inbox, has `old`.
fn server() -> Arc<Fake> {
    let fake = Fake::new("me@work.example");
    fake.add(Fake::thread("w1", &["INBOX"], 2_000));
    fake.add(Fake::thread("old", &[], 1_000));
    fake
}

/// The app on `server()`, a screen reader connected.
fn launched(
    app: &mut gpui::TestAppContext,
) -> (
    crate::app::app_tests::OneApp,
    Entity<Nimbra>,
    &mut VisualTestContext,
) {
    let (one, _, nimbra, cx) = launched_with(app, &[server()]);
    screen_reader_on(cx);
    (one, nimbra, cx)
}

/// The tree of the window the open menu is drawn in: its own, or the app's
/// (`NOTICES_IN_WINDOW`).
fn menu_tree(nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext) -> A11yTree {
    let own = nimbra.read_with(cx, |n, _| n.menu_window);
    match own {
        Some(handle) => {
            let mut menu = VisualTestContext::from_window(handle.into(), &cx.cx);
            screen_reader_on(&mut menu);
            A11yTree::of(&mut menu)
        }
        None => {
            redraw(cx);
            A11yTree::of(cx)
        }
    }
}

#[test]
fn a_rows_menu_is_a_menu_of_items_with_their_keys() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    cx.update(|window, cx| {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.open_row_menu(0, gpui::point(px(40.), px(80.)), window, cx)
        })
    });
    cx.run_until_parked();
    let tree = menu_tree(&nimbra, cx);
    let menu = tree.expect("Menu", &t!("actions-menu-conversation-a11y"));
    let items: Vec<_> = tree
        .descendants(&menu)
        .into_iter()
        .filter(|n| n.role() == "MenuItem")
        .collect();
    let count = nimbra.read_with(cx, |n, _| n.row_actions.len());
    assert_eq!(items.len(), count, "{}", tree.dump());
    // Each says where it is, and the ones with a key say it.
    let star = tree.expect("MenuItem", &t!("actions-menu-star"));
    assert_eq!(star.size_of_set(), Some(count as u64));
    assert_eq!(
        star.keyboard_shortcut(),
        Some(crate::shortcuts::shown(&crate::shortcuts::label("toggle-star")).as_str())
    );
    assert!(star.actions().contains(&"Click"), "{:?}", star.actions());
    // Move to opens a menu beside it: not yet.
    let move_to = tree.expect("MenuItem", &t!("reading-move-to"));
    assert_eq!(move_to.expanded(), Some(false));

    // ↓ lights the first item: said as focused, where the menu's window has the focus.
    let shown = nimbra
        .read_with(cx, |n, _| {
            n.menu_window
                .map(Into::into)
                .or(n.menu_inline.as_ref().map(|m| m.2))
        })
        .expect("the menu is open");
    cx.cx.simulate_keystrokes(shown, "down");
    cx.run_until_parked();
    let tree = menu_tree(&nimbra, cx);
    let first = tree
        .descendants(&tree.expect("Menu", &t!("actions-menu-conversation-a11y")))
        .into_iter()
        .find(|n| n.role() == "MenuItem")
        .expect("an item");
    assert_eq!(first.position_in_set(), Some(1));
    assert_eq!(
        tree.focused().map(|n| n.key),
        Some(first.key),
        "{}",
        tree.dump()
    );
}

/// A row's menu with Move to open beside it by the keys: only the submenu's lit item is
/// said as focused (two claims in one frame would panic in a debug build), and the row's
/// Move to is said as expanded. Esc closes the submenu, and the row's item claims again.
#[test]
fn a_submenus_lit_item_is_the_only_one_said_as_focused() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    cx.update(|window, cx| {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.open_row_menu(0, gpui::point(px(40.), px(80.)), window, cx)
        })
    });
    cx.run_until_parked();
    let at = nimbra
        .read_with(cx, |n, _| {
            n.row_actions.iter().position(|a| *a == RowAction::MoveTo)
        })
        .expect("the row menu offers Move to");
    let shown = |nimbra: &Entity<Nimbra>, cx: &mut VisualTestContext| {
        nimbra
            .read_with(cx, |n, _| {
                n.menu_window
                    .map(Into::into)
                    .or(n.menu_inline.as_ref().map(|m| m.2))
            })
            .expect("the menu is open")
    };
    let menu = shown(&nimbra, cx);
    cx.cx
        .simulate_keystrokes(menu, &format!("{}right", "down ".repeat(at + 1)));
    cx.run_until_parked();
    assert!(
        nimbra.read_with(cx, |n, _| n.sub_menu() == Some(Menu::MoveTo)),
        "Move to opens beside the menu"
    );
    let sub_window = nimbra.read_with(cx, |n, _| n.sub_window.map(|(_, h)| h));
    let sub_keys: gpui::AnyWindowHandle = sub_window.map(Into::into).unwrap_or(menu);
    cx.cx.simulate_keystrokes(sub_keys, "down");
    cx.run_until_parked();
    // Drawn with the screen reader on: no panic, and one item said as focused.
    let tree = menu_tree(&nimbra, cx);
    let move_to = tree.expect("MenuItem", &t!("reading-move-to"));
    assert_eq!(move_to.expanded(), Some(true), "{}", tree.dump());
    if sub_window.is_none() {
        let focused = tree.focused().expect("a node said as focused");
        assert_eq!(focused.role(), "MenuItem");
        assert_ne!(focused.key, move_to.key, "{}", tree.dump());
    }

    // Esc closes Move to alone: the row's Move to is lit, and said as focused again.
    cx.cx.simulate_keystrokes(sub_keys, "escape");
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.sub_menu().is_none()));
    let tree = menu_tree(&nimbra, cx);
    let move_to = tree.expect("MenuItem", &t!("reading-move-to"));
    assert_eq!(move_to.expanded(), Some(false), "{}", tree.dump());
    assert_eq!(tree.focused().map(|n| n.key), Some(move_to.key));
}

#[test]
fn the_search_panel_lists_its_results_as_options_with_a_count() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    cx.simulate_keystrokes("/");
    cx.simulate_input("Subject old");
    wait(cx, Duration::from_secs(2));
    redraw(cx);
    let tree = A11yTree::of(cx);
    tree.expect("Dialog", &t!("search-a11y"));
    // The field is named, and holds what was typed.
    let field = tree.expect("TextInput", &t!("search-a11y"));
    assert_eq!(field.value(), Some("Subject old"));
    // The rows: All results first and lit, then the conversation found.
    let list = tree.expect("ListBox", &t!("search-results-a11y"));
    let options: Vec<_> = tree
        .children(&list)
        .into_iter()
        .filter(|n| n.role() == "ListBoxOption")
        .collect();
    let hits = nimbra.read_with(cx, |n, _| n.finder_hits.len());
    assert_eq!(hits, 1);
    assert!(options.len() >= 2, "{}", tree.dump());
    assert_eq!(options[0].selected(), Some(true));
    assert_eq!(options[0].position_in_set(), Some(1));
    // The keyboard is in the field, and the lit row is said as focused (a combobox).
    assert_eq!(
        tree.focused().map(|n| n.key),
        Some(options[0].key.clone()),
        "{}",
        tree.dump()
    );
    assert_eq!(options[1].selected(), Some(false));
    assert!(
        options
            .iter()
            .all(|o| o.label().is_some_and(|l| !l.is_empty())),
        "{}",
        tree.dump()
    );
    // How many it found, said by its status.
    tree.expect("Status", &t!("search-count-a11y", n = 1));

    // ↓ lights the next row.
    cx.simulate_keystrokes("down");
    redraw(cx);
    let tree = A11yTree::of(cx);
    let list = tree.expect("ListBox", &t!("search-results-a11y"));
    let options: Vec<_> = tree
        .children(&list)
        .into_iter()
        .filter(|n| n.role() == "ListBoxOption")
        .collect();
    assert_eq!(options[0].selected(), Some(false));
    assert_eq!(options[1].selected(), Some(true));
    assert_eq!(tree.focused().map(|n| n.key), Some(options[1].key.clone()));
}

#[test]
fn the_palette_lists_commands_with_their_keys() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    cx.simulate_keystrokes("secondary-k");
    cx.simulate_input("star");
    cx.run_until_parked();
    redraw(cx);
    let tree = A11yTree::of(cx);
    tree.expect("Dialog", &t!("palette-a11y"));
    let list = tree.expect("ListBox", &t!("palette-results-a11y"));
    let options: Vec<_> = tree
        .children(&list)
        .into_iter()
        .filter(|n| n.role() == "ListBoxOption")
        .collect();
    let rows = nimbra.read_with(cx, |n, _| n.palette_rows.len());
    assert_eq!(options.len(), rows, "{}", tree.dump());
    let first = &options[0];
    assert_eq!(first.selected(), Some(true));
    assert_eq!(
        tree.focused().map(|n| n.key),
        Some(first.key.clone()),
        "the lit row is said as focused: {}",
        tree.dump()
    );
    assert_eq!(first.size_of_set(), Some(rows as u64));
    let row = nimbra.read_with(cx, |n, _| n.palette_rows[0].clone());
    assert_eq!(first.label(), Some(row.label.as_str()));
    if !row.key.is_empty() {
        assert_eq!(
            first.keyboard_shortcut(),
            Some(crate::shortcuts::shown(&row.key).as_str())
        );
    }
    let status = tree.expect("Status", &t!("palette-count-a11y", n = rows));
    assert!(!status.get("live").is_null(), "the count is a live region");

    // ↓ moves the lit row, and what is said as focused with it.
    if rows > 1 {
        cx.simulate_keystrokes("down");
        redraw(cx);
        let tree = A11yTree::of(cx);
        let list = tree.expect("ListBox", &t!("palette-results-a11y"));
        let second = tree
            .children(&list)
            .into_iter()
            .filter(|n| n.role() == "ListBoxOption")
            .nth(1)
            .expect("a second row");
        assert_eq!(second.selected(), Some(true));
        assert_eq!(tree.focused().map(|n| n.key), Some(second.key));
    }
}

/// On the Mac and Windows a menu is a window of its own (`POPUP_OWN_SHADOW`), which takes
/// the keyboard: the menu holds the focus there, so its lit item is said as focused as the
/// arrows move.
#[test]
fn a_menu_in_its_own_window_says_its_lit_item_as_focused() {
    OWN_WINDOW.set(true);
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    cx.update(|window, cx| {
        nimbra.update(cx, |nimbra, cx| {
            nimbra.open_row_menu(0, gpui::point(px(40.), px(80.)), window, cx)
        })
    });
    cx.run_until_parked();
    let handle = nimbra
        .read_with(cx, |n, _| n.menu_window)
        .expect("the menu has a window of its own");
    assert!(nimbra.read_with(cx, |n, _| n.menu_inline.is_none()));
    let mut menu = VisualTestContext::from_window(handle.into(), &cx.cx);
    screen_reader_on(&mut menu);
    // Nothing lit: the menu itself has the focus.
    let tree = A11yTree::of(&mut menu);
    let root = tree.expect("Menu", &t!("actions-menu-conversation-a11y"));
    assert_eq!(tree.focused().map(|n| n.key), Some(root.key));
    // ↓ ↓: the second item is said as focused.
    cx.cx.simulate_keystrokes(handle.into(), "down down");
    cx.run_until_parked();
    redraw(&mut menu);
    let tree = A11yTree::of(&mut menu);
    let focused = tree.focused().expect("a node with the focus");
    assert_eq!(focused.role(), "MenuItem", "{}", tree.dump());
    assert_eq!(focused.position_in_set(), Some(2));
    OWN_WINDOW.set(false);
}

/// A row's menu closed as a user closes it (Esc, or an item picked with Return): it is gone
/// at once (`menu_open` false), and the list's lit row is what a screen reader is told has
/// the focus again.
#[test]
fn closing_a_rows_menu_gives_the_focus_back_to_the_list_row() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched(&mut app);
    // A row lit by the keyboard: the list claims the focus.
    cx.simulate_keystrokes("down");
    redraw(cx);
    let tree = A11yTree::of(cx);
    let lit = tree.focused().expect("a node with the focus");
    assert_eq!(lit.role(), "ListBoxOption", "{}", tree.dump());
    for keys in ["escape", "down enter"] {
        cx.update(|window, cx| {
            nimbra.update(cx, |nimbra, cx| {
                nimbra.open_row_menu(0, gpui::point(px(40.), px(80.)), window, cx)
            })
        });
        cx.run_until_parked();
        let menu = nimbra
            .read_with(cx, |n, _| {
                n.menu_window
                    .map(Into::into)
                    .or(n.menu_inline.as_ref().map(|m| m.2))
            })
            .expect("the menu is open");
        cx.cx.simulate_keystrokes(menu, keys);
        cx.run_until_parked();
        assert!(
            !nimbra.read_with(cx, |n, _| n.menu_open()),
            "{keys}: the menu is gone"
        );
        redraw(cx);
        let tree = A11yTree::of(cx);
        let focused = tree.focused().expect("a node with the focus");
        assert_eq!(focused.role(), "ListBoxOption", "{keys}:\n{}", tree.dump());
    }
}
