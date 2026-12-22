//! Settings › Spaces before there are Spaces (or with one): what they are, drawn. An
//! illustration of two Spaces' sidebars side by side (`Nimbra/SpaceSidebarMini`, from the
//! sidebar's own pieces, on sample data), three points, New Space and the switcher's setting.
//! With Spaces, the same in short: the switcher in a capsule beside one line.

use super::super::spaces::{
    CHIP_FILL, space_color, space_glyph, space_ink, space_key_text, space_letter,
};
use super::*;

/// The illustration's stage: its height, radius, and where its two sidebars sit.
const STAGE_H: f32 = 258.;
const STAGE_RADIUS: f32 = 16.;
/// A mini sidebar: the real sidebar's width, its height, and its top in the stage.
const MINI_W: f32 = 236.;
const MINI_H: f32 = 202.;
const MINI_TOP: f32 = 28.;
/// The sidebars' inset from the stage's sides, wide and narrow.
const MINI_SIDE: f32 = 28.;
const MINI_SIDE_NARROW: f32 = 12.;
/// The arrow chip between them, its top, and the gap to the key under it.
const ARROW: f32 = 32.;
const ARROW_TOP: f32 = 101.;
const ARROW_KEY_GAP: f32 = 8.;
/// The content width the page is drawn for; narrower, it stacks (`IntroLayout`).
pub(super) const INTRO_FULL: f32 = 568.;
/// Narrower than this, the two sidebars no longer fit side by side: only Work shows.
pub(super) const INTRO_TWO: f32 = 3. * MINI_SIDE_NARROW + 2. * MINI_W;
/// The switcher's items, as in the sidebar (`spaces.rs`).
const ITEM: f32 = 24.;
const ITEM_RADIUS: f32 = 7.;

/// How the page is laid out at a content width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct IntroLayout {
    /// The points in three columns and New Space beside its note (else stacked).
    pub wide: bool,
    /// Both sidebars (else only Work, centred, no arrow).
    pub two: bool,
    /// The key under the arrow.
    pub key: bool,
    /// The sidebars' inset from the stage's sides.
    pub side: f32,
}

impl IntroLayout {
    pub(super) fn at(width: f32) -> Self {
        let wide = width >= INTRO_FULL - 0.5;
        Self {
            wide,
            two: width >= INTRO_TWO,
            key: wide,
            side: if wide { MINI_SIDE } else { MINI_SIDE_NARROW },
        }
    }
}

/// A sample Space of the illustration (`spaces-sample-work`, `spaces-first-name`).
fn sample(name: SharedString, icon: &str, palette: usize) -> crate::settings::Space {
    crate::settings::Space {
        id: String::new(),
        name: name.to_string(),
        icon: Some(icon.to_string()),
        color: Some(nimbra_core::label_colors::PALETTE[palette].1.to_string()),
    }
}

/// A switcher item: active (on its colour's wash), with an unread dot, or plain.
fn band_item(t: &Theme, space: &crate::settings::Space, active: bool, dot: bool, bg: Hsla) -> Div {
    let color = space_color(t, space);
    div()
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(ITEM))
        .rounded(dp(ITEM_RADIUS))
        .when(active, |d| d.bg(color.opacity(CHIP_FILL)))
        .child(space_glyph(
            space,
            16.,
            if active {
                space_ink(t, space, bg)
            } else {
                t.text3
            },
        ))
        .when(dot && !active, |d| {
            d.child(
                div()
                    .absolute()
                    .left(dp(17. - 1.5))
                    .top(dp(1. - 1.5))
                    .size(dp(6. + 3.))
                    .rounded_full()
                    .border(dp(1.5))
                    .border_color(bg)
                    .bg(t.violet),
            )
        })
}

/// One of the illustration's sidebars: the Space's header, its accounts, and the switcher
/// with `active` shown and the other one's unread dot.
fn mini_sidebar(
    t: &Theme,
    spaces: &[crate::settings::Space; 2],
    active: usize,
    accounts: [(&str, u32); 2],
) -> Div {
    let space = &spaces[active];
    let bg = t.space_sidebar(space.color.as_deref());
    let color = space_color(t, space);
    let header = div()
        .flex()
        .items_center()
        .gap(dp(10.))
        .p(dp(4.))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(dp(28.))
                .rounded(dp(8.))
                .bg(color.opacity(CHIP_FILL))
                .child(space_glyph(space, 16., space_ink(t, space, bg))),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .min_w(dp(0.))
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text)
                        .truncate()
                        .child(space.name.clone()),
                )
                .child(meta(t!("settings-spaces-count", n = 2), t.text3)),
        );
    let rows = accounts.map(|(email, unread)| {
        div()
            .flex()
            .items_center()
            .gap(dp(10.))
            .h(dp(30.))
            .px(dp(10.))
            .child(avatar(
                crate::data::tone_for(email),
                &space_letter(email),
                18.,
            ))
            .child(
                div()
                    .flex_1()
                    .min_w(dp(0.))
                    .truncate()
                    .text_color(t.text2)
                    .child(email.to_string()),
            )
            .when(unread > 0, |d| {
                d.child(
                    div()
                        .flex_none()
                        .text_size(dp(12.))
                        .text_color(t.violet)
                        .child(unread.to_string()),
                )
            })
    });
    let band = div()
        .flex()
        .items_center()
        .gap(dp(4.))
        .h(dp(36.))
        .flex_none()
        .children(
            spaces
                .iter()
                .enumerate()
                .map(|(i, s)| band_item(t, s, i == active, i != active, bg)),
        )
        .child(div().flex_1())
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(dp(ITEM))
                .child(icon("plus", 16., t.text3)),
        );
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap(dp(1.))
        .w(dp(MINI_W))
        .h(dp(MINI_H))
        .pt(dp(8.))
        .px(dp(SIDEBAR_INSET))
        .pb(dp(4.))
        .rounded(dp(12.))
        .bg(bg)
        .border_1()
        .border_color(t.border)
        .shadow(vec![shadow(
            c(0x000000, if t.dark { 0.22 } else { 0.12 }),
            10.,
            28.,
            -4.,
        )])
        .overflow_hidden()
        .text_size(dp(13.))
        .line_height(dp(18.))
        .child(header)
        .child(
            div()
                .pt(dp(4. + 8.))
                .pb(dp(6.))
                .pl(dp(10.))
                .child(overline(t!("sidebar-section-accounts"), t.faint)),
        )
        .children(rows)
        .child(div().flex_1())
        .child(band)
}

/// The illustration: Work's sidebar and Personal's on a stage tinted blue to mint, the arrow
/// between them and the key that goes to the second (`width` the content's width).
pub(super) fn illustration(t: &Theme, width: f32) -> AnyElement {
    let layout = IntroLayout::at(width);
    let spaces = [
        sample(t!("spaces-sample-work"), "briefcase", 6),
        sample(t!("spaces-first-name"), "house", 4),
    ];
    let blue = space_color(t, &spaces[0]);
    let mint = space_color(t, &spaces[1]);
    let half = |from: Hsla, to: Hsla| {
        div().flex_1().h_full().bg(gpui::linear_gradient(
            90.,
            gpui::linear_color_stop(from, 0.),
            gpui::linear_color_stop(to, 1.),
        ))
    };
    let wash = div()
        .absolute()
        .inset_0()
        .flex()
        // Rounded as the stage inside its border: clipping cuts square corners only.
        .child(half(blue.opacity(0.10), blue.opacity(0.)).rounded_l(dp(STAGE_RADIUS - 1.)))
        .child(half(mint.opacity(0.), mint.opacity(0.10)).rounded_r(dp(STAGE_RADIUS - 1.)));
    let work = mini_sidebar(
        t,
        &spaces,
        0,
        [("mira@northwind.studio", 3), ("hello@northwind.studio", 0)],
    );
    let stage = div()
        .id("spaces-illustration")
        .debug_selector(|| "spaces-illustration".into())
        .relative()
        .flex_none()
        .w_full()
        .h(dp(STAGE_H))
        .rounded(dp(STAGE_RADIUS))
        .border_1()
        .border_color(t.border)
        .bg(t.raised)
        .overflow_hidden()
        // Decorative: no role, so screen readers pass it by; the lede and the points say
        // what it shows.
        .child(wash);
    if !layout.two {
        return stage
            .child(
                div()
                    .absolute()
                    .top(dp(MINI_TOP))
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .child(work),
            )
            .into_any_element();
    }
    let personal = mini_sidebar(
        t,
        &spaces,
        1,
        [("mira.kovac@gmail.com", 2), ("mira@icloud.com", 0)],
    );
    let arrow = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(ARROW))
        .rounded_full()
        .bg(t.raised)
        .border_1()
        .border_color(t.border_strong)
        .shadow(vec![shadow(c(0x000000, 0.25), 4., 12., -2.)])
        .child(icon("next", 16., t.text2));
    let key = layout.key.then(|| {
        div()
            .absolute()
            .top(dp(ARROW_TOP + ARROW + ARROW_KEY_GAP))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(kbd(t, &space_key_text(1)))
    });
    stage
        .child(
            div()
                .absolute()
                .top(dp(MINI_TOP))
                .left(dp(layout.side))
                .child(work),
        )
        .child(
            div()
                .absolute()
                .top(dp(MINI_TOP))
                .right(dp(layout.side))
                .child(personal),
        )
        .child(
            div()
                .absolute()
                .top(dp(ARROW_TOP))
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .child(arrow),
        )
        .children(key)
        .into_any_element()
}

/// The three points under the illustration: in columns, or one row each when narrow.
pub(super) fn points(t: &Theme, width: f32) -> AnyElement {
    let layout = IntroLayout::at(width);
    let (first, last) = (space_key_text(0), space_key_text(8));
    let items = [
        (
            "inbox",
            t!("settings-spaces-point-inbox"),
            t!("settings-spaces-point-inbox-detail"),
        ),
        (
            "zap",
            t!("settings-spaces-point-switch"),
            t!(
                "settings-spaces-point-switch-detail",
                first = first,
                last = last
            ),
        ),
        (
            "bell-off",
            t!("settings-spaces-point-mute"),
            t!("settings-spaces-point-mute-detail"),
        ),
    ];
    let chip = |glyph: &str| {
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(dp(32.))
            .rounded(dp(9.))
            .bg(t.selected)
            .child(icon(glyph, 16., t.violet))
    };
    let text = |title: SharedString, detail: SharedString| {
        div()
            .flex()
            .flex_col()
            .gap(dp(2.))
            .min_w(dp(0.))
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(t.text)
                    .child(title),
            )
            .child(meta(detail, t.text2))
    };
    let mut out = div()
        .id("spaces-points")
        // What Spaces do, a list of three points, each its title then its words.
        .role(gpui::Role::List)
        .debug_selector(|| "spaces-points".into())
        .flex()
        .w_full();
    out = if layout.wide {
        out.gap(dp(20.))
    } else {
        out.flex_col().gap(dp(14.))
    };
    for (glyph, title, detail) in items {
        let (name, description) = (title.clone(), detail.clone());
        let spoken = move |point: Div| {
            point
                .id(glyph)
                .role(gpui::Role::ListItem)
                .aria_label(name)
                .aria_description(description)
        };
        let point = spoken(if layout.wide {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .flex_basis(dp(0.))
                .min_w(dp(0.))
                .gap(dp(10.))
                .child(chip(glyph))
                .child(text(title, detail))
        } else {
            // The chip on the title's top, however many lines the detail takes.
            div()
                .flex()
                .items_start()
                .gap(dp(12.))
                .child(chip(glyph))
                .child(text(title, detail).flex_1())
        });
        out = out.child(point);
    }
    out.into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_stacks_and_drops_a_sidebar_as_it_narrows() {
        let full = IntroLayout::at(INTRO_FULL);
        assert!(full.wide && full.two && full.key);
        assert_eq!(full.side, MINI_SIDE);
        // At 568 the two sidebars, their insets and the 40 between them fill it exactly.
        assert_eq!(2. * MINI_SIDE + 2. * MINI_W + 40., INTRO_FULL);
        let narrow = IntroLayout::at(512.);
        assert!(!narrow.wide && narrow.two && !narrow.key);
        assert!(2. * narrow.side + 2. * MINI_W <= 512.);
        let narrowest = IntroLayout::at(INTRO_TWO - 1.);
        assert!(!narrowest.two);
        // The settings' narrowest page (`PAGE_FLOOR` less its sides) still fits one sidebar.
        const { assert!(MINI_W + 2. * MINI_SIDE_NARROW <= super::super::PAGE_FLOOR - 2. * 24.) };
    }
}
