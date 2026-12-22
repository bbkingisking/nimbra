//! A row that scrolls sideways when it holds more than fits: the Spaces' colour swatches
//! (the Space menu, New Space) and the Space switcher's icons. Two fingers sideways scroll
//! it, and so does a mouse's wheel over it (GPUI turns up-and-down into sideways for a row
//! that scrolls only sideways), and so does pressing and dragging it, like a scroll view.
//!
//! The row runs to the very edges of what it is in (the sidebar, the menu): at rest its
//! items sit `Look::inset` in from them, as the rest of that panel's content does, and
//! scrolled they glide on out to the edge. An end with more hidden past it fades into the
//! material under the row (`erase::fade_at`), from the edge over the inset and one item;
//! with everything in view, neither does.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::erase::{Edge, fade_at};
use crate::ui::{dp, from_screen, to_screen};
use gpui::{
    ClickEvent, DispatchPhase, Div, HitboxBehavior, Hsla, InteractiveElement as _, IntoElement,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement as _, ScrollHandle,
    StatefulInteractiveElement as _, Styled as _, div, point, px,
};

/// How far a press moves sideways before it pans the row (design points): less is a click.
pub const PAN_THRESHOLD: f32 = 4.;

/// How near either end an item dragged to reorder the row starts it scrolling (design
/// points), and how fast it scrolls at the end and past it (design points a second).
const EDGE_ZONE: f32 = 36.;
const EDGE_FASTEST: f32 = 600.;
/// The longest step it takes at once: a slow frame doesn't make the row jump.
const EDGE_MAX_STEP: Duration = Duration::from_millis(50);
/// How far above or below the row the pointer may be and still scroll it.
const EDGE_SLACK: f32 = 16.;

/// How a row is laid out.
#[derive(Clone, Copy)]
pub struct Look {
    /// Between items.
    pub gap: f32,
    /// The room before the first item and after the last, inside the scroll (left, right):
    /// where they rest, in line with the panel's other content.
    pub inset: (f32, f32),
    /// An item's width: each fade runs an item in past the inset.
    pub item: f32,
    /// What the row is on: its ends fade into it.
    pub material: Hsla,
    /// The list (`glide::slot_across`) its items reorder in by dragging: a press on an item
    /// then drags the item, and only one on the row between them pans it. While an item is
    /// dragged near either end the row scrolls on. `None`: a press anywhere pans.
    pub reorders: Option<&'static str>,
}

impl Look {
    /// How wide the fade at each end is (left, right): from the edge over the inset and
    /// one item, the same at both ends. An end whose own inset is only a gap (the switcher's,
    /// before its +) fades as wide as the other: narrower, the last item showing there would
    /// drop off within a few points and look cut.
    pub fn fades(&self) -> (f32, f32) {
        let width = self.inset.0.max(self.inset.1) + self.item;
        (width, width)
    }

    /// How far each end scrolls before its fade shows whole (left, right): its own inset,
    /// the room between the edge and its outermost item at rest. Any further and that item
    /// is cut by the edge, so by then the fade has to be all there; growing over an item's
    /// width instead, the switcher's right end (a gap's inset) cut its last item sharply
    /// while its fade was still faint.
    pub fn clears(&self) -> (f32, f32) {
        self.inset
    }
}

/// How strongly each end of a row laid out as `look`, scrolled to `offset` of at most `max`
/// (screen points), fades (left, right), from 0 to 1: as `strip`'s fades draw them.
#[cfg(test)]
pub fn strengths(look: &Look, offset: f32, max: f32) -> (f32, f32) {
    let (offset, max) = (point(px(offset), px(0.)), point(px(max), px(0.)));
    let (left, right) = look.clears();
    (
        crate::erase::strength(Edge::Left, offset, max, left),
        crate::erase::strength(Edge::Right, offset, max, right),
    )
}

/// A sideways row's scroll, an item to bring into view once the row is laid out (asked
/// for before it first was, or since it changed), and the press panning it.
#[derive(Clone, Default)]
pub struct SideScroll {
    pub scroll: ScrollHandle,
    pending: Rc<Cell<Option<usize>>>,
    /// The fades' widths as last drawn, for `reveal`.
    margins: Rc<Cell<(f32, f32)>>,
    press: Rc<Cell<Press>>,
    /// When the row last scrolled under an item dragged near its end.
    edge: Rc<Cell<Option<Instant>>>,
}

/// The pointer pressed on the row: where (screen points), and the row's offset then.
#[derive(Clone, Copy, Default)]
struct Press {
    x: f32,
    from: f32,
    /// Still held, and on the row (not on an item that drags).
    held: bool,
    /// It moved past `PAN_THRESHOLD`: the row followed it, and it is no click.
    panned: bool,
}

impl SideScroll {
    /// Brings item `ix` into view, clear of the fades (`reveal`): now if the row was laid
    /// out, else as it next is.
    pub fn reveal(&self, ix: usize) {
        if self.scroll.bounds_for_item(ix).is_some() {
            reveal(&self.scroll, ix, self.margins.get());
        } else {
            self.pending.set(Some(ix));
        }
    }

    /// Whether `event` picks what it clicked: not when the press panned the row instead.
    pub fn clicks(&self, event: &ClickEvent) -> bool {
        event.is_keyboard() || !self.press.get().panned
    }

    /// The press on the row now: pressed at `x` (screen points), with the row at `from`.
    /// `on_item`: on an item that drags, which the row leaves to it.
    fn pressed(&self, x: f32, on_item: bool) {
        self.press.set(Press {
            x,
            from: f32::from(self.scroll.offset().x),
            held: !on_item,
            panned: false,
        });
    }

    /// The pointer held down moved to `x`: the row follows it once it is past the
    /// threshold. Whether the row moved.
    fn dragged(&self, x: f32) -> bool {
        let mut press = self.press.get();
        if !press.held {
            return false;
        }
        let dx = x - press.x;
        if !press.panned && from_screen(px(dx.abs())) > PAN_THRESHOLD {
            press.panned = true;
        }
        self.press.set(press);
        if !press.panned {
            return false;
        }
        let at = self.scroll.offset();
        let to = panned(press.from, dx, f32::from(self.scroll.max_offset().x));
        if to == f32::from(at.x) {
            return false;
        }
        self.scroll.set_offset(point(px(to), at.y));
        true
    }

    /// The button came up (or was found up): the press is over. Whether it panned stays,
    /// for the click that may follow (`clicks`).
    fn released(&self) {
        let mut press = self.press.get();
        press.held = false;
        self.press.set(press);
    }
}

/// `children`, in a row `id` that scrolls sideways with `side` when they don't fit, laid out
/// and faded as `look` says. The children keep their width (`flex_none`); the row takes the
/// room it is given, edge to edge, its items `look.inset` in from its ends.
pub fn strip(
    id: &'static str,
    side: &SideScroll,
    look: Look,
    children: impl IntoIterator<Item = impl IntoElement>,
) -> Div {
    let scroll = &side.scroll;
    let (fade_left, fade_right) = look.fades();
    let (clear_left, clear_right) = look.clears();
    side.margins.set((fade_left, fade_right));
    // Under the items, so they keep their own presses: a press on the row pans it, an item
    // asked for before the row was laid out is brought into view once it is (after the
    // row's own prepaint, so drawn so from the next frame), and an item dragged near an
    // end scrolls the row on.
    let driver = {
        let side = side.clone();
        gpui::canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |_, hitbox, window, cx| {
                let scroll = side.scroll.clone();
                if let Some(ix) = side.pending.take() {
                    if scroll.bounds_for_item(ix).is_some() {
                        reveal(&scroll, ix, side.margins.get());
                        window.refresh();
                    } else {
                        side.pending.set(Some(ix));
                    }
                }
                window.on_mouse_event({
                    let side = side.clone();
                    move |event: &MouseDownEvent, phase, window, _| {
                        if phase != DispatchPhase::Bubble
                            || event.button != MouseButton::Left
                            || !hitbox.is_hovered(window)
                        {
                            return;
                        }
                        let x = f32::from(event.position.x);
                        let on_item = look.reorders.is_some() && on_item(&side.scroll, x);
                        side.pressed(x, on_item);
                    }
                });
                window.on_mouse_event({
                    let side = side.clone();
                    move |event: &MouseMoveEvent, phase, window, _| {
                        if phase != DispatchPhase::Bubble {
                            return;
                        }
                        if event.pressed_button != Some(MouseButton::Left) {
                            side.released();
                        } else if side.dragged(f32::from(event.position.x)) {
                            window.refresh();
                        }
                    }
                });
                window.on_mouse_event({
                    let side = side.clone();
                    // Before anything under it hears the button come up.
                    move |_: &MouseUpEvent, phase, _, _| {
                        if phase == DispatchPhase::Capture {
                            side.released();
                        }
                    }
                });
                if let Some(list) = look.reorders {
                    edge_scroll(&side, list, window, cx);
                }
            },
        )
        .absolute()
        .inset_0()
    };
    div()
        .relative()
        .flex()
        .min_w(dp(0.))
        .child(driver)
        .child(
            div()
                .id(id)
                .flex()
                .flex_1()
                .min_w(dp(0.))
                .items_center()
                .gap(dp(look.gap))
                .pl(dp(look.inset.0))
                .pr(dp(look.inset.1))
                .overflow_x_scroll()
                .track_scroll(scroll)
                .children(children),
        )
        .child(fade_at(
            Edge::Left,
            fade_left,
            clear_left,
            look.material,
            scroll.clone(),
        ))
        .child(fade_at(
            Edge::Right,
            fade_right,
            clear_right,
            look.material,
            scroll.clone(),
        ))
        // Where each fade is (tests): over the row's ends, painted after its items.
        .child(marker(id, "fade-left").left_0().w(px(fade_left)))
        .child(marker(id, "fade-right").right_0().w(px(fade_right)))
}

/// An empty box over the full height of the row, named `{id}-{what}` for tests' bounds.
fn marker(id: &'static str, what: &'static str) -> Div {
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .debug_selector(move || format!("{id}-{what}"))
}

/// Whether the press at `x` (screen points) is on one of the row's items, as they are
/// scrolled now.
fn on_item(scroll: &ScrollHandle, x: f32) -> bool {
    let at = f32::from(scroll.offset().x);
    (0..)
        .map_while(|ix| scroll.bounds_for_item(ix))
        .any(|item| x >= f32::from(item.left()) + at && x < f32::from(item.right()) + at)
}

/// While an item of `list` is dragged with the pointer near either end of the row: a step
/// of its scroll, the closer the faster, and the next frame for the one after.
fn edge_scroll(side: &SideScroll, list: &'static str, window: &mut gpui::Window, cx: &gpui::App) {
    let scroll = &side.scroll;
    let pointer = window.mouse_position();
    let view = scroll.bounds();
    let slack = to_screen(EDGE_SLACK);
    let near = pointer.y >= view.top() - slack && pointer.y <= view.bottom() + slack;
    let speed = if cx.has_active_drag() && crate::glide::dragging_in(list) && near {
        edge_speed(
            from_screen(pointer.x - view.left()),
            from_screen(view.size.width),
            EDGE_ZONE,
        )
    } else {
        0.
    };
    let now = Instant::now();
    let last = side.edge.replace(None);
    if speed == 0. {
        return;
    }
    let dt = last
        .map_or(Duration::ZERO, |last| now - last)
        .min(EDGE_MAX_STEP);
    let at = scroll.offset();
    let max = f32::from(scroll.max_offset().x);
    let to = (f32::from(at.x) - f32::from(to_screen(speed)) * dt.as_secs_f32()).clamp(-max, 0.);
    // At the row's end it is over, until the pointer moves again.
    if last.is_some() && to == f32::from(at.x) {
        return;
    }
    if to != f32::from(at.x) {
        scroll.set_offset(point(px(to), at.y));
        crate::glide::scrolled_across(px(to) - at.x, pointer);
    }
    side.edge.set(Some(now));
    window.request_animation_frame();
}

/// The row's offset (0 down to `-max`) with the pointer moved `dx` since the press, the row
/// at `from` then: it follows the pointer, and stops at its ends.
pub fn panned(from: f32, dx: f32, max: f32) -> f32 {
    (from + dx).clamp(-max.max(0.), 0.)
}

/// How fast a row `width` wide scrolls with a dragged item's pointer `x` in from its left
/// edge (design points a second): toward its end (the offset falling) is positive, 0 away
/// from the ends. Slow as the pointer comes into `zone` of an end, fastest at the end and
/// past it.
pub fn edge_speed(x: f32, width: f32, zone: f32) -> f32 {
    // Never more than a third of the row at either end: the middle always holds still.
    let zone = zone.min(width / 3.);
    if zone <= 0. {
        return 0.;
    }
    let into = |from_edge: f32| (1. - from_edge / zone).clamp(0., 1.);
    let (left, right) = (into(x), into(width - x));
    EDGE_FASTEST * (right * right - left * left)
}

/// Which ends of a row scrolled to `offset` (0 at the start, down to `-max`) have more past
/// them, and so fade: (left, right).
#[cfg(test)]
pub fn fades(offset: f32, max: f32) -> (bool, bool) {
    let (offset, max) = (point(px(offset), px(0.)), point(px(max), px(0.)));
    let shows = |edge| crate::erase::past(edge, offset, max) > px(0.);
    (shows(Edge::Left), shows(Edge::Right))
}

/// Scrolls the row the least that shows its laid out item `ix` whole, clear of the fades
/// (`margins`, left and right).
fn reveal(scroll: &ScrollHandle, ix: usize, margins: (f32, f32)) {
    let Some(item) = scroll.bounds_for_item(ix) else {
        return;
    };
    let view = scroll.bounds();
    let at = scroll.offset();
    let x = revealed(
        from_screen(at.x),
        (from_screen(view.left()), from_screen(view.right())),
        (from_screen(item.left()), from_screen(item.right())),
        from_screen(scroll.max_offset().x),
        margins,
    );
    scroll.set_offset(point(to_screen(x), at.y));
}

/// The offset (0 down to `-max`) that shows an item laid out at `item` (its start and end
/// as if not scrolled, left and right in a row, top and bottom in a column) in a view shown
/// at `view`, `margins` in from the ends where it can be, moving it the least from `offset`.
pub fn revealed(
    offset: f32,
    view: (f32, f32),
    item: (f32, f32),
    max: f32,
    margins: (f32, f32),
) -> f32 {
    // Never more than leaves the item room in the middle.
    let room = (view.1 - view.0) - (item.1 - item.0);
    let most = (room / 2.).max(0.);
    let (left, right) = (margins.0.min(most), margins.1.min(most));
    let mut x = offset;
    if item.0 + x < view.0 + left {
        x = view.0 + left - item.0;
    } else if item.1 + x > view.1 - right {
        x = view.1 - right - item.1;
    }
    x.clamp(-max.max(0.), 0.)
}

/// As `revealed`, for a view whose ends fade (`margins` deep) while anything is past them:
/// never scrolls to leave a sliver, less than a fade deep, past either end. Where that would
/// be, it goes all the way to that end, where the fade is gone, if the item still shows
/// clear of the other fade there; else a whole fade's depth past it. An item already clear
/// of the fades stays where it is: in a view that scrolls less than a fade's depth, either
/// end leaves a sliver at the other, and each step of the keys jumped it from end to end.
pub fn revealed_clear(
    offset: f32,
    view: (f32, f32),
    item: (f32, f32),
    max: f32,
    margins: (f32, f32),
) -> f32 {
    let max = max.max(0.);
    let x = revealed(offset, view, item, max, margins);
    if (x - offset).abs() < 0.5 {
        return offset;
    }
    let (top, bottom) = margins;
    if x < 0. && -x < top {
        // At the start the item rests where it is laid out.
        let fits = max == 0. || item.1 <= view.1 - bottom;
        return if fits { 0. } else { (-top).max(-max) };
    }
    if x > -max && max + x < bottom {
        let fits = item.0 - max >= view.0 + top;
        return if fits { -max } else { (bottom - max).min(0.) };
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    const MARGINS: (f32, f32) = (16., 16.);

    #[test]
    fn a_fading_view_leaves_no_sliver_under_a_fade() {
        let view = (0., 300.);
        // Clear of the top fade with 10 past it: all the way up instead.
        assert_eq!(
            revealed_clear(-200., view, (38., 68.), 500., (28., 28.)),
            0.
        );
        // Clear of the bottom fade with 10 left below: all the way down instead.
        assert_eq!(
            revealed_clear(0., view, (740., 770.), 500., (28., 28.)),
            -500.
        );
        // Well inside: just clear of the fade.
        assert_eq!(
            revealed_clear(0., view, (400., 430.), 500., (28., 28.)),
            -158.
        );
        assert_eq!(
            revealed_clear(-300., view, (200., 230.), 500., (28., 28.)),
            -172.
        );
        // The first scroll from the top would leave a sliver there, and the item would
        // sit under the bottom fade at the top: a whole fade's depth down.
        assert_eq!(
            revealed_clear(0., view, (250., 280.), 500., (28., 28.)),
            -28.
        );
    }

    #[test]
    fn a_view_scrolled_a_little_moves_only_for_an_item_under_a_fade() {
        // The sidebar a few points taller than its window: it scrolls 9.
        let (view, max, margins) = ((0., 300.), 9., (28., 28.));
        // An item clear of both fades stays put, scrolled or not.
        assert_eq!(revealed_clear(-9., view, (100., 130.), max, margins), -9.);
        assert_eq!(revealed_clear(0., view, (100., 130.), max, margins), 0.);
        assert_eq!(revealed_clear(-4., view, (150., 180.), max, margins), -4.);
        // The first item, under the top fade: all the way up.
        assert_eq!(revealed_clear(-9., view, (0., 30.), max, margins), 0.);
        // The last, under the bottom one: all the way down.
        assert_eq!(revealed_clear(0., view, (270., 300.), max, margins), -9.);
    }

    #[test]
    fn an_end_fades_only_with_more_past_it() {
        // Everything fits: no fade.
        assert_eq!(fades(0., 0.), (false, false));
        // At the start of a longer row: the right end only.
        assert_eq!(fades(0., 40.), (false, true));
        // Partway: both.
        assert_eq!(fades(-20., 40.), (true, true));
        // At the end: the left only.
        assert_eq!(fades(-40., 40.), (true, false));
    }

    #[test]
    fn the_fades_run_from_the_edge_over_the_inset_and_an_item() {
        let look = Look {
            gap: 4.,
            inset: (12., 4.),
            item: 24.,
            material: Hsla::default(),
            reorders: None,
        };
        // Both ends alike: the wider inset and an item.
        assert_eq!(look.fades(), (36., 36.));
    }

    #[test]
    fn an_item_is_brought_clear_of_the_fades_and_never_past_the_ends() {
        let view = (0., 200.);
        // In view already: nothing moves.
        assert_eq!(revealed(0., view, (50., 74.), 100., MARGINS), 0.);
        // Past the right end: just in, clear of the fade.
        assert_eq!(revealed(0., view, (250., 274.), 100., MARGINS), -90.);
        // Back past the left: the same at that end.
        assert_eq!(revealed(-90., view, (20., 44.), 100., MARGINS), -4.);
        // The first and last items go to the very ends, never beyond.
        assert_eq!(revealed(-90., view, (0., 24.), 100., MARGINS), 0.);
        assert_eq!(revealed(0., view, (276., 300.), 100., MARGINS), -100.);
        // A row that fits never scrolls.
        assert_eq!(revealed(0., view, (150., 174.), 0., MARGINS), 0.);
        // Each end keeps its own margin.
        assert_eq!(revealed(0., view, (250., 274.), 100., (36., 28.)), -100.);
        assert_eq!(revealed(-100., view, (40., 64.), 100., (36., 28.)), -4.);
    }

    #[test]
    fn a_pan_follows_the_pointer_and_stops_at_the_ends() {
        assert_eq!(panned(0., -30., 100.), -30.);
        assert_eq!(panned(-30., 10., 100.), -20.);
        // Never past either end.
        assert_eq!(panned(0., 30., 100.), 0.);
        assert_eq!(panned(-90., -30., 100.), -100.);
        // A row that fits never moves.
        assert_eq!(panned(0., -30., 0.), 0.);
    }

    #[test]
    fn a_press_pans_only_past_the_threshold_and_then_is_no_click() {
        let side = SideScroll::default();
        side.pressed(100., false);
        // A jiggle: still a click.
        assert!(!side.dragged(100. + f32::from(to_screen(PAN_THRESHOLD)) - 1.));
        assert!(!side.press.get().panned);
        side.released();
        assert!(!side.press.get().panned);
        // Past the threshold: it pans (the row here can't move, it fits), and the click
        // that follows is dropped.
        side.pressed(100., false);
        side.dragged(100. - f32::from(to_screen(PAN_THRESHOLD)) - 1.);
        side.released();
        assert!(side.press.get().panned);
        // The next press starts afresh.
        side.pressed(100., false);
        assert!(!side.press.get().panned);
        // A press on an item that drags never pans.
        side.pressed(100., true);
        side.dragged(40.);
        assert!(!side.press.get().panned);
    }

    #[test]
    fn a_dragged_item_scrolls_the_row_near_its_ends_faster_the_closer() {
        let (width, zone) = (200., 36.);
        // The middle holds still.
        assert_eq!(edge_speed(100., width, zone), 0.);
        assert_eq!(edge_speed(zone, width, zone), 0.);
        // Toward the end on the right, eased: faster the closer.
        let (near, nearer) = (edge_speed(180., width, zone), edge_speed(195., width, zone));
        assert!(0. < near && near < nearer, "{near} {nearer}");
        assert_eq!(edge_speed(width, width, zone), EDGE_FASTEST);
        // Past the end, over the +: as fast as at it.
        assert_eq!(edge_speed(width + 20., width, zone), EDGE_FASTEST);
        // Back toward the start on the left.
        assert!(edge_speed(10., width, zone) < 0.);
        assert_eq!(edge_speed(-5., width, zone), -EDGE_FASTEST);
        // A narrow row keeps a still middle.
        assert_eq!(edge_speed(30., 60., zone), 0.);
    }
}
