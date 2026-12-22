//! Settings › Appearance and the system's display settings (`display_prefs.rs`): every
//! interface size on offer, the system's text size followed or not, the contrast; and at
//! 200% on a small screen, what still fits the window.

use super::*;
use crate::app::a11y_tests::{A11yNode, A11yTree, press, redraw, screen_reader_on};
use crate::app::app_tests::{launched_with, server_with};
use crate::display_prefs::{Contrast, DisplayPrefs};
use gpui::{VisualTestContext, WindowHandle};

fn open_appearance(
    nimbra: &Entity<Nimbra>,
    cx: &mut VisualTestContext,
) -> (WindowHandle<SettingsWindow>, VisualTestContext) {
    cx.simulate_keystrokes("secondary-,");
    cx.run_until_parked();
    let settings = nimbra
        .read_with(cx, |nimbra, _| nimbra.settings_window)
        .expect("the Settings window opens");
    let mut scx = VisualTestContext::from_window(settings.into(), &cx.cx);
    screen_reader_on(&mut scx);
    settings
        .update(&mut scx, |s, _, cx| s.show(Tab::Appearance, None, cx))
        .expect("the Settings window is open");
    redraw(&mut scx);
    (settings, scx)
}

#[test]
fn every_interface_size_up_to_200_is_offered_and_picked_as_saved() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (_settings, mut scx) = open_appearance(&nimbra, cx);
    let tree = A11yTree::of(&mut scx);
    let group = tree.expect("RadioGroup", &t!("settings-interface-size"));
    let options = tree.children(&group);
    let labels: Vec<_> = options.iter().filter_map(|o| o.label()).collect();
    assert_eq!(
        labels,
        ["90%", "100%", "110%", "125%", "150%", "175%", "200%"],
        "{}",
        tree.dump()
    );
    // 200% is picked and kept as picked, though the engine's own steps stop at 175%.
    let biggest = options.last().unwrap().clone();
    press(&mut scx, &biggest);
    redraw(&mut scx);
    assert_eq!(nimbra.read_with(cx, |n, _| n.settings.interface_zoom), 200);
    // At 200% the sizes no longer fit side by side: a pop-up list, the size its value.
    let tree = A11yTree::of(&mut scx);
    let list = tree.expect("ComboBox", &t!("settings-interface-size"));
    assert_eq!(list.value(), Some("200%"), "{}", tree.dump());
    // Back to its own size, so the other tests' windows are drawn as theirs.
    nimbra.update(cx, |n, cx| n.set_interface_zoom(100, cx));
    assert_eq!(crate::ui::zoom(), 1.);
}

#[test]
fn the_systems_text_size_and_contrast_are_followed_unless_chosen_otherwise() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    let (_settings, mut scx) = open_appearance(&nimbra, cx);
    assert_eq!(crate::display_prefs::current(), DisplayPrefs::default());
    let tree = A11yTree::of(&mut scx);

    // A Mac has no system text size to follow: no switch there.
    if cfg!(target_os = "macos") {
        assert!(
            tree.find("Switch", &t!("settings-follow-text-size"))
                .is_none()
        );
    } else {
        let follow = tree.expect("Switch", &t!("settings-follow-text-size"));
        // Off unless turned on.
        assert_eq!(follow.toggled(), Some("False"));
        assert_eq!(
            follow.description(),
            Some(t!("settings-follow-text-size-detail").as_ref())
        );
        press(&mut scx, &follow);
        redraw(&mut scx);
        assert!(crate::display_prefs::current().follow_text_size);
        let tree = A11yTree::of(&mut scx);
        assert_eq!(
            tree.expect("Switch", &t!("settings-follow-text-size"))
                .toggled(),
            Some("True")
        );
    }

    // Contrast: System, or Increased whatever the system says.
    let tree = A11yTree::of(&mut scx);
    let contrast = tree.expect("RadioGroup", &t!("settings-contrast"));
    let options = tree.children(&contrast);
    let labels: Vec<_> = options.iter().filter_map(|o| o.label()).collect();
    assert_eq!(
        labels,
        [
            t!("settings-contrast-system").as_ref(),
            t!("settings-contrast-increased").as_ref()
        ]
    );
    assert_eq!(options[0].toggled(), Some("True"));
    assert!(!crate::display_prefs::increased_contrast());
    press(&mut scx, &options[1]);
    redraw(&mut scx);
    assert_eq!(
        crate::display_prefs::current().contrast,
        Contrast::Increased
    );
    assert!(crate::display_prefs::increased_contrast());
    assert!(crate::display_prefs::opaque_sidebar());
    crate::display_prefs::set(DisplayPrefs::default());
}

#[test]
fn the_systems_text_size_scales_every_window_while_it_is_followed() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    // Windows' Text size at 150%, or GNOME's Large Text and more: told by the system.
    crate::integration::set_display_options_for_tests(crate::integration::DisplayOptions {
        text_scale: 150,
        ..Default::default()
    });
    nimbra.update(cx, |n, cx| n.display_options_changed(cx));
    // Not followed out of the box: the interface size alone.
    assert_eq!(crate::ui::zoom(), 1.);
    let followed = DisplayPrefs {
        follow_text_size: true,
        ..DisplayPrefs::default()
    };
    nimbra.update(cx, |n, cx| n.set_display_prefs(followed, cx));
    assert_eq!(crate::ui::zoom(), 1.5);
    nimbra.update(cx, |n, cx| n.set_display_prefs(DisplayPrefs::default(), cx));
    assert_eq!(crate::ui::zoom(), 1.);
    nimbra.update(cx, |n, cx| n.set_display_prefs(followed, cx));
    crate::integration::set_display_options_for_tests(Default::default());
    nimbra.update(cx, |n, cx| n.display_options_changed(cx));
    assert_eq!(crate::ui::zoom(), 1.);
}

/// What is cut off at a window's sides at 200% on a small screen (below the bottom is only
/// scrolled away: the panes and Settings scroll). Run alone (it draws every window
/// at 200%, which other tests running beside it would see):
/// `cargo test probe_200 -- --ignored --nocapture --test-threads=1`.
#[test]
fn a_change_in_the_systems_display_settings_reaches_the_running_app() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _, nimbra, cx) = launched_with(&mut app, &[server_with("me@work.example", "w1")]);
    // As the app runs: its window is the main window, which a change updates.
    let handle = cx.update(|window, _| window.window_handle());
    crate::MAIN_WINDOW.with(|main| main.set(Some(handle)));
    // Follow the system's text size turned on.
    crate::display_prefs::set(DisplayPrefs {
        follow_text_size: true,
        ..DisplayPrefs::default()
    });
    crate::integration::set_display_options_for_tests(crate::integration::DisplayOptions {
        text_scale: 125,
        reduce_transparency: true,
        ..Default::default()
    });
    // The event as the system's watcher hands it to the app (`watch_system`), from inside
    // the app's own update.
    nimbra.update(cx, |n, cx| {
        n.on_system_event(crate::integration::Event::DisplayOptions, cx)
    });
    cx.run_until_parked();
    assert_eq!(crate::ui::zoom(), 1.25);
    assert!(crate::display_prefs::opaque_sidebar());
    // Through Settings too (Follow the system's text size off), the same way.
    nimbra.update(cx, |n, cx| {
        n.set_display_prefs(
            DisplayPrefs {
                follow_text_size: false,
                ..DisplayPrefs::default()
            },
            cx,
        )
    });
    cx.run_until_parked();
    assert_eq!(crate::ui::zoom(), 1.);
    crate::integration::set_display_options_for_tests(Default::default());
    crate::display_prefs::set(DisplayPrefs::default());
    crate::MAIN_WINDOW.with(|main| main.set(None));
}

/// The nodes of `cx`'s window that reach past its left or right side.
fn cut_at_the_sides(cx: &mut VisualTestContext) -> Vec<String> {
    let (size, scale) = cx.update(|window, _| (window.viewport_size(), window.scale_factor()));
    let width = f64::from(f32::from(size.width) * scale);
    A11yTree::of(cx)
        .all()
        .into_iter()
        .filter(|n: &A11yNode| {
            n.bounds()
                .is_some_and(|[x0, _, x1, _]| x0 < -0.5 || x1 > width + 0.5)
        })
        .map(|n| format!("{} {:?} {:?}", n.role(), n.label(), n.bounds()))
        .collect()
}

#[test]
#[ignore]
fn probe_200_percent_on_small_screens() {
    for (width, height) in [(1366., 728.), (1920., 1032.)] {
        let mut app = gpui::TestAppContext::single();
        let (_one, _, nimbra, cx) =
            launched_with(&mut app, &[server_with("me@work.example", "w1")]);
        nimbra.update(cx, |n, cx| n.set_interface_zoom(200, cx));
        cx.simulate_resize(gpui::size(gpui::px(width), gpui::px(height)));
        screen_reader_on(cx);
        let cut = cut_at_the_sides(cx);
        println!(
            "main window {width}x{height} at 200%: {} cut: {cut:#?}",
            cut.len()
        );
        let (_settings, mut scx) = open_appearance(&nimbra, cx);
        scx.simulate_resize(gpui::size(gpui::px(width.min(1440.)), gpui::px(height)));
        redraw(&mut scx);
        let cut = cut_at_the_sides(&mut scx);
        println!(
            "settings {width}x{height} at 200%: {} cut: {cut:#?}",
            cut.len()
        );
        nimbra.update(cx, |n, cx| n.set_interface_zoom(100, cx));
    }
}
