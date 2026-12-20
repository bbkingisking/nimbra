//! Swiping between Spaces over the sidebar with two fingers, as Arc and Ardia page their
//! Spaces: the sidebar's rows follow the fingers with the next Space's beside them, past the
//! first or the last Space they stretch (a rubber band), and when the fingers lift the pages
//! settle on a critically damped spring, to the next Space after a flick or to the nearest
//! one after a slow drag. A mouse's sideways wheel pages one Space a turn of it.
//!
//! A switch any other way (a click on the switcher, a key, the palette, a notification)
//! slides the pages on the same spring: from the Space left straight to the one shown, the
//! two side by side whatever lies between them (`Slide`).
//!
//! This file holds what is decided without a window: where the pages are (`Pager`, a float
//! index into the Spaces: 1.25 is a quarter of the way from the second to the third), the
//! release, the spring and the wheel. `spaces.rs` feeds it the trackpad and draws it.

use std::time::{Duration, Instant};

use crate::swipe::{Lock, Phase, Step};

/// How far the pages move for the fingers' points: one to one, the rows under the fingers.
pub const TRACKING: f32 = 1.0;
/// Past the first or the last Space the pages stretch, ever slower, never past this (points).
pub const RUBBER_LIMIT: f32 = 120.0;
/// How stiff that stretch is: the larger, the further a pull goes.
pub const RUBBER_COEFFICIENT: f32 = 0.55;
/// A release this fast (Spaces a second) goes on to the next Space, however far it went.
pub const FLICK: f32 = 1.2;
/// The settle's spring (radians a second): critically damped, at rest in about a quarter
/// second, as Ardia's pager.
pub const SETTLE_OMEGA: f32 = 11.0 / 0.25;
/// Close enough to the target to stop.
pub const REST: f32 = 0.0005;
/// How long the fingers' speed is measured over before they lift.
const SAMPLE_WINDOW: Duration = Duration::from_millis(100);
/// A mouse's sideways wheel: the turns closer than this make one burst.
pub const WHEEL_BURST: Duration = Duration::from_millis(150);
/// How far a pointer's sideways wheel must turn in one burst to page (points; a line is one).
pub const WHEEL_PIXELS: f32 = 24.0;

/// Ever slower the further it goes, never past `RUBBER_LIMIT`.
pub fn rubber_band(over: f32) -> f32 {
    if over <= 0.0 {
        return 0.0;
    }
    RUBBER_LIMIT * (1.0 - 1.0 / (RUBBER_COEFFICIENT * over / RUBBER_LIMIT + 1.0))
}

/// `raw` (a float index) kept between `lo` and `hi`, stretching past them by the rubber
/// band, `unit` points a page.
pub fn banded(raw: f32, lo: f32, hi: f32, unit: f32) -> f32 {
    let unit = unit.max(1.0);
    if raw > hi {
        hi + rubber_band((raw - hi) * unit) / unit
    } else if raw < lo {
        lo - rubber_band((lo - raw) * unit) / unit
    } else {
        raw
    }
}

/// Where the pages go when the fingers lift at `position`, moving `velocity` Spaces a
/// second: after a flick, on to the next one that way; else the nearest. Never more than one
/// from `home`, where the gesture began, nor past the first or the last.
pub fn release_target(position: f32, velocity: f32, home: usize, pages: usize) -> usize {
    let Some(last) = pages.checked_sub(1).map(|l| l as f32) else {
        return 0;
    };
    let raw = if velocity.abs() >= FLICK {
        if velocity > 0.0 {
            position.floor() + 1.0
        } else {
            position.ceil() - 1.0
        }
    } else {
        position.round()
    };
    let home = (home as f32).min(last);
    raw.clamp((home - 1.0).max(0.0), (home + 1.0).min(last))
        .clamp(0.0, last) as usize
}

/// A critically damped spring from `from` toward `to`, started at `velocity`, `elapsed`
/// seconds on: where it is and how fast it goes. The start speed is held to what can't
/// overshoot.
pub fn critically_damped(from: f32, to: f32, velocity: f32, elapsed: f32) -> (f32, f32) {
    let omega = SETTLE_OMEGA;
    let limit = omega * (to - from);
    let velocity = velocity.clamp(limit.min(0.0), limit.max(0.0));
    let x0 = from - to;
    let b = velocity + omega * x0;
    let decay = (-omega * elapsed).exp();
    let x = (x0 + b * elapsed) * decay;
    let v = (b - omega * (x0 + b * elapsed)) * decay;
    (to + x, v)
}

/// The two Spaces either side of `position` and how far it is from the first to the
/// second (0 to 1): what the sidebar's tint blends. Held to the first and the last Space
/// (a rubber band shows the end one's). `None` without Spaces.
pub fn tint_between(position: f32, pages: usize) -> Option<(usize, usize, f32)> {
    let last = pages.checked_sub(1)?;
    let at = position.clamp(0.0, last as f32);
    let lower = at.floor() as usize;
    let fraction = at - at.floor();
    if fraction < REST {
        Some((lower, lower, 0.0))
    } else if fraction > 1.0 - REST {
        Some((lower + 1, lower + 1, 0.0))
    } else {
        Some((lower, (lower + 1).min(last), fraction))
    }
}

/// The fingers' speed over the last moments, in points a second.
fn sample_velocity(samples: &[(Instant, f32)]) -> f32 {
    let (Some(first), Some(last)) = (samples.first(), samples.last()) else {
        return 0.0;
    };
    let span = last.0.saturating_duration_since(first.0).as_secs_f32();
    if span <= 0.0 {
        return 0.0;
    }
    (last.1 - first.1) / span
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Settle {
    from: f32,
    to: f32,
    /// Spaces a second.
    velocity: f32,
    start: Instant,
}

impl Settle {
    fn sample(self, now: Instant) -> (f32, f32) {
        let elapsed = now.saturating_duration_since(self.start).as_secs_f32();
        critically_damped(self.from, self.to, self.velocity, elapsed)
    }

    fn done(self, now: Instant) -> bool {
        let (x, v) = self.sample(now);
        (x - self.to).abs() < REST && v.abs() < 0.01
    }
}

/// A switch that was not a swipe, sliding the pages: the Space shown's page comes in from
/// beside the one left, which goes out the other way. Only these two are drawn, side by
/// side, however far apart the Spaces are.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Slide {
    /// The Space left's place, drawn beside the one shown.
    from: usize,
    /// Which side of the Space shown's page it is: -1 left (a later Space was shown), 1
    /// right.
    side: f32,
    /// Where the Space shown's page is (in pages from its place), settling to 0.
    settle: Settle,
}

impl Slide {
    /// The Space shown's page's offset at `now`, and how fast it moves (pages a second).
    fn sample(self, now: Instant) -> (f32, f32) {
        self.settle.sample(now)
    }
}

/// Where a slide has the pages at a moment: the Space left's place, and each page's offset
/// from its place in the sidebar (in pages: -1 is one page to the left).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slid {
    pub from: usize,
    pub shown: f32,
    pub left: f32,
}

impl Slid {
    /// How far the Space shown's page has come in, 0 to 1: what the tint blends by.
    pub fn fraction(&self) -> f32 {
        1.0 - self.shown.abs().min(1.0)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Gesture {
    /// Where the pages were when it began.
    start: f32,
    /// The Space shown when it began: it moves at most one Space from there.
    home: usize,
    /// Across, so far (points).
    along: f32,
    /// Where the pages were (points) and when, over the last moments.
    samples: Vec<(Instant, f32)>,
}

/// What a trackpad event over the sidebar comes to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    /// Not the pager's: the sidebar scrolls with it.
    Pass,
    /// The pager's (deciding, tracking or its momentum): the sidebar must not scroll.
    Taken,
    /// Just decided to be a scroll, after this much up or down was held back.
    Scroll(f32),
    /// The fingers lifted: the pages settle on this Space, to be shown now.
    Land(usize),
}

/// The Spaces' pages: where they are, the gesture moving them, and their settle.
#[derive(Clone, Debug)]
pub struct Pager {
    lock: Lock,
    position: f32,
    gesture: Option<Gesture>,
    settle: Option<Settle>,
    slide: Option<Slide>,
    wheel: Wheel,
}

impl Default for Pager {
    fn default() -> Self {
        Self {
            lock: Lock::default(),
            position: 0.0,
            gesture: None,
            settle: None,
            slide: None,
            wheel: Wheel::default(),
        }
    }
}

impl Pager {
    /// Where the pages are at `now` (the settle sampled, nothing changed). Mid-slide, as a
    /// swipe would have them: the Space shown's page that far from its place.
    pub fn position_at(&self, now: Instant) -> f32 {
        if let Some(slide) = self.slide {
            let shown = slide.sample(now).0.clamp(-1.0, 1.0);
            return self.position - shown;
        }
        match self.settle {
            Some(settle) if self.gesture.is_none() => settle.sample(now).0,
            _ => self.position,
        }
    }

    /// The pages are moving: a gesture tracks them, they settle, or they slide.
    pub fn moving(&self) -> bool {
        self.gesture.is_some() || self.settle.is_some() || self.slide.is_some()
    }

    /// Where a switch's slide has the pages at `now`; `None` while none slides them.
    pub fn slid_at(&self, now: Instant) -> Option<Slid> {
        let slide = self.slide?;
        let shown = slide.sample(now).0;
        Some(Slid {
            from: slide.from,
            shown,
            left: shown + slide.side,
        })
    }

    /// A switch that was not a swipe, from the Space at place `from` to the one at `to`:
    /// the pages slide there on the settle's spring, the later Space coming in from the
    /// right. Caught mid-slide (or mid-settle), it goes on from where the pages are, at
    /// their speed, the page most in view going out. Nothing slides when a swipe's settle
    /// already goes there, nor with `instant` (Reduce Motion). Returns the place of the
    /// Space whose page goes out, to be drawn beside.
    pub fn slide(&mut self, from: usize, to: usize, instant: bool, now: Instant) -> Option<usize> {
        let swiped = self.gesture.is_none()
            && self.slide.is_none()
            && self.settle.is_some_and(|s| s.to == to as f32);
        if swiped {
            return None;
        }
        if instant || from == to {
            self.reset(to);
            return None;
        }
        // The page going out, where it is (pages from its place) and how fast it moves.
        let (out, at, velocity) = match self.slide {
            Some(slide) => {
                let (shown, velocity) = slide.sample(now);
                let left = shown + slide.side;
                if slide.from == to {
                    // Back to the Space being left: its page comes back from where it is.
                    (from, shown, velocity)
                } else if shown.abs() > 0.5 {
                    // Mostly the Space left before is in view: it is the one going out.
                    (slide.from, left, velocity)
                } else {
                    (from, shown, velocity)
                }
            }
            None if self.moving() => {
                // Mid-swipe or mid-settle: the Space shown's page is that far from its place.
                let p = self.position_at(now);
                let v = self
                    .settle
                    .filter(|_| self.gesture.is_none())
                    .map_or(0.0, |s| -s.sample(now).1);
                (from, from as f32 - p, v)
            }
            None => (from, 0.0, 0.0),
        };
        let toward = if to > out { 1.0 } else { -1.0 };
        let start = if self.slide.is_some_and(|s| s.from == to) {
            // Coming back: from where its page is now.
            at + self.slide.map_or(0.0, |s| s.side)
        } else {
            at + toward
        };
        self.gesture = None;
        self.settle = None;
        self.lock = Lock::default();
        self.position = to as f32;
        self.slide = Some(Slide {
            from: out,
            side: -toward,
            settle: Settle {
                from: start,
                to: 0.0,
                velocity,
                start: now,
            },
        });
        Some(out)
    }

    /// The fingers are on them.
    #[cfg(test)]
    pub fn tracking(&self) -> bool {
        self.gesture.is_some()
    }

    /// Where the settle goes, while it does.
    #[cfg(test)]
    pub fn settling_to(&self) -> Option<f32> {
        self.settle.filter(|_| self.gesture.is_none()).map(|s| s.to)
    }

    /// A frame: a settle at rest ends. Whether the pages still move.
    pub fn tick(&mut self, now: Instant) -> bool {
        if let Some(slide) = self.slide
            && slide.settle.done(now)
        {
            self.slide = None;
        }
        if self.gesture.is_none()
            && let Some(settle) = self.settle
        {
            if settle.done(now) {
                self.position = settle.to;
                self.settle = None;
            } else {
                self.position = settle.sample(now).0;
            }
        }
        self.moving()
    }

    /// The Space shown is `index`: unless the pages move, they are on it (a click, a key or
    /// a change of the Spaces moved it without them).
    pub fn sync(&mut self, index: usize) {
        if !self.moving() {
            self.position = index as f32;
        }
    }

    /// Stops wherever the pages are, on the Space `index` (the Spaces changed under them).
    pub fn reset(&mut self, index: usize) {
        self.gesture = None;
        self.settle = None;
        self.slide = None;
        self.lock = Lock::default();
        self.position = index as f32;
    }

    /// Holds the pages at `position`, as fingers resting mid-swipe would (screenshots of
    /// a swipe, `NIMBRA_SCREEN=space-swipe`).
    pub fn hold(&mut self, position: f32, home: usize) {
        self.settle = None;
        self.slide = None;
        self.position = position;
        self.gesture = Some(Gesture {
            start: position,
            home,
            along: 0.0,
            samples: Vec::new(),
        });
    }

    /// Holds a switch's slide from the Space at place `from` to the one at `to`, `fraction`
    /// of the way (screenshots of a slide, `NIMBRA_SCREEN=space-slide`).
    pub fn hold_slide(&mut self, from: usize, to: usize, fraction: f32, now: Instant) {
        let toward = if to > from { 1.0 } else { -1.0 };
        let shown = (1.0 - fraction.clamp(0.0, 1.0)) * toward;
        self.gesture = None;
        self.settle = None;
        self.position = to as f32;
        self.slide = Some(Slide {
            from,
            side: -toward,
            // Started a day from now: it stays where it is until then.
            settle: Settle {
                from: shown,
                to: 0.0,
                velocity: 0.0,
                start: now + Duration::from_secs(86_400),
            },
        });
    }

    /// A trackpad event: its phase, and its movement across (`dx`) and up or down (`dy`),
    /// in points. `unit` is a page's width, `index` the Space shown, `pages` how many.
    /// `instant` lands without the spring (Reduce Motion).
    #[allow(clippy::too_many_arguments)]
    pub fn scroll(
        &mut self,
        phase: Phase,
        dx: f32,
        dy: f32,
        unit: f32,
        index: usize,
        pages: usize,
        instant: bool,
        now: Instant,
    ) -> Outcome {
        if pages < 2 || unit <= 0.0 {
            return Outcome::Pass;
        }
        match self.lock.step(phase, dx, dy, now) {
            Step::Pass => Outcome::Pass,
            Step::Hold | Step::Swallow => Outcome::Taken,
            Step::Scroll(y) => Outcome::Scroll(y),
            Step::Begin(x) => {
                // Caught mid-settle: from where the pages are; else from the Space shown.
                let start = if self.moving() {
                    self.position_at(now)
                } else {
                    index as f32
                };
                self.settle = None;
                self.slide = None;
                self.position = start;
                self.gesture = Some(Gesture {
                    start,
                    home: index.min(pages - 1),
                    along: 0.0,
                    samples: Vec::new(),
                });
                self.track(x, unit, pages, now);
                Outcome::Taken
            }
            Step::Track(x) => {
                self.track(x, unit, pages, now);
                Outcome::Taken
            }
            Step::End => match self.gesture.take() {
                Some(gesture) => {
                    let velocity = -sample_velocity(&gesture.samples) * TRACKING / unit;
                    let target = release_target(self.position, velocity, gesture.home, pages);
                    self.land(target, velocity, instant, now);
                    Outcome::Land(target)
                }
                None => Outcome::Taken,
            },
        }
    }

    fn track(&mut self, dx: f32, unit: f32, pages: usize, now: Instant) {
        let Some(gesture) = self.gesture.as_mut() else {
            return;
        };
        gesture.along += dx;
        let last = (pages - 1) as f32;
        let home = gesture.home as f32;
        let (lo, hi) = ((home - 1.0).max(0.0), (home + 1.0).min(last));
        let raw = gesture.start - gesture.along * TRACKING / unit;
        self.position = banded(raw, lo, hi, unit);
        gesture.samples.push((now, gesture.along));
        gesture
            .samples
            .retain(|(at, _)| now.saturating_duration_since(*at) <= SAMPLE_WINDOW);
    }

    /// The pages go to `target`, on the spring from where they are, at the fingers' speed
    /// when it is toward it; at once with `instant`.
    pub fn land(&mut self, target: usize, velocity: f32, instant: bool, now: Instant) {
        self.gesture = None;
        self.slide = None;
        let to = target as f32;
        if instant || (self.position - to).abs() < REST {
            self.position = to;
            self.settle = None;
            return;
        }
        let toward = (to - self.position) * velocity > 0.0;
        self.settle = Some(Settle {
            from: self.position,
            to,
            velocity: if toward { velocity } else { 0.0 },
            start: now,
        });
    }

    /// A pointer's wheel turned sideways (`dx`) or up and down (`dy`): one Space that way
    /// (+1 the next, -1 the one before) once a burst has turned far enough across.
    pub fn wheel(&mut self, dx: f32, dy: f32, now: Instant) -> Option<i32> {
        self.wheel.read(dx, dy, now)
    }
}

/// A pointer's sideways wheel, paging one Space a burst.
#[derive(Clone, Debug, Default)]
struct Wheel {
    sum: f32,
    cross: f32,
    last: Option<Instant>,
    paged: Option<Instant>,
}

impl Wheel {
    fn read(&mut self, dx: f32, dy: f32, now: Instant) -> Option<i32> {
        if !dx.is_finite() || !dy.is_finite() {
            return None;
        }
        let quiet = self
            .last
            .is_none_or(|at| now.saturating_duration_since(at) > WHEEL_BURST);
        self.last = Some(now);
        if quiet {
            self.sum = 0.0;
            self.cross = 0.0;
            // A new burst pages again, however soon.
            self.paged = None;
        }
        // One page a burst, and none until it has cooled down.
        if self.paged.is_some() {
            return None;
        }
        self.sum += dx;
        self.cross += dy.abs();
        if self.sum.abs() < WHEEL_PIXELS || self.sum.abs() <= 1.5 * self.cross {
            return None;
        }
        let step = if self.sum > 0.0 { -1 } else { 1 };
        self.sum = 0.0;
        self.cross = 0.0;
        self.paged = Some(now);
        Some(step)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn the_rubber_band_slows_and_never_passes_its_limit() {
        assert_eq!(rubber_band(0.0), 0.0);
        assert_eq!(rubber_band(-5.0), 0.0);
        let (a, b) = (rubber_band(50.0), rubber_band(100.0));
        assert!(a > 0.0 && a < 50.0, "{a}");
        // Twice as far pulls less than twice as much.
        assert!(b > a && b < 2.0 * a, "{a} {b}");
        assert!(rubber_band(1.0e6) < RUBBER_LIMIT);
        // Inside its bounds nothing stretches; outside, less than the pull.
        assert_eq!(banded(0.4, 0.0, 1.0, 236.0), 0.4);
        let past = banded(1.5, 0.0, 1.0, 236.0);
        assert!(past > 1.0 && past < 1.5, "{past}");
        let before = banded(-0.5, 0.0, 1.0, 236.0);
        assert!(before < 0.0 && before > -0.5, "{before}");
        assert!((past - 1.0 + before).abs() < 1e-5, "the same either way");
    }

    #[test]
    fn a_slow_release_goes_to_the_nearest_space_and_a_flick_to_the_next() {
        assert_eq!(release_target(1.4, 0.2, 1, 4), 1);
        assert_eq!(release_target(1.6, 0.2, 1, 4), 2);
        assert_eq!(release_target(1.2, FLICK, 1, 4), 2);
        assert_eq!(release_target(0.8, -FLICK, 1, 4), 0);
        // A flick back toward where it began stays there.
        assert_eq!(release_target(1.3, -3.0, 1, 4), 1);
    }

    #[test]
    fn a_release_moves_one_space_at_most_and_never_past_the_ends() {
        assert_eq!(release_target(2.7, 9.0, 1, 4), 2);
        assert_eq!(release_target(-0.4, -9.0, 0, 4), 0);
        assert_eq!(release_target(3.3, 9.0, 3, 4), 3);
        // Spaces deleted while the fingers were on them.
        assert_eq!(release_target(4.6, 9.0, 5, 2), 1);
        assert_eq!(release_target(0.0, 0.0, 0, 0), 0);
    }

    #[test]
    fn the_settle_is_critically_damped_and_at_rest_in_a_quarter_second() {
        let (x, _) = critically_damped(0.0, 1.0, 0.0, 0.0);
        assert_eq!(x, 0.0);
        let mut last = 0.0;
        for i in 1..=30 {
            let (x, _) = critically_damped(0.0, 1.0, 0.0, i as f32 * 0.01);
            assert!(x >= last && x <= 1.0, "no overshoot: {x} at {i}");
            last = x;
        }
        let (x, v) = critically_damped(0.0, 1.0, 0.0, 0.25);
        assert!((x - 1.0).abs() < 0.01 && v.abs() < 0.5, "{x} {v}");
        // A fast start never carries it past the target.
        let (x, _) = critically_damped(0.0, 1.0, 1000.0, 0.05);
        assert!(x <= 1.0, "{x}");
    }

    #[test]
    fn the_tint_blends_the_two_spaces_either_side_of_the_pages() {
        assert_eq!(tint_between(1.0, 3), Some((1, 1, 0.0)));
        assert_eq!(tint_between(1.25, 3), Some((1, 2, 0.25)));
        assert_eq!(tint_between(0.5, 3), Some((0, 1, 0.5)));
        // Stretched past the ends: the end Space's alone.
        assert_eq!(tint_between(-0.2, 3), Some((0, 0, 0.0)));
        assert_eq!(tint_between(2.3, 3), Some((2, 2, 0.0)));
        assert_eq!(tint_between(0.9999, 3), Some((1, 1, 0.0)));
        assert_eq!(tint_between(0.5, 0), None);
    }

    /// The slide's pages at `now`, and whether it still moves after a frame then.
    fn slid(pager: &mut Pager, now: Instant) -> Option<Slid> {
        pager.tick(now);
        pager.slid_at(now)
    }

    #[test]
    fn a_switch_slides_from_the_space_left_to_the_one_shown() {
        let mut pager = Pager::default();
        pager.sync(0);
        let start = Instant::now();
        assert_eq!(pager.slide(0, 1, false, start), Some(0));
        // The Space left fills the sidebar; the next one waits on its right.
        let at = pager.slid_at(start).expect("sliding");
        assert_eq!((at.from, at.shown, at.left), (0, 1.0, 0.0));
        assert_eq!(at.fraction(), 0.0);
        // Both move left together, easing in.
        let mid = slid(&mut pager, start + ms(40)).expect("sliding");
        assert!(mid.shown > 0.0 && mid.shown < 1.0, "{mid:?}");
        assert!((mid.left - (mid.shown - 1.0)).abs() < 1e-6, "side by side");
        assert!(mid.fraction() > 0.0 && mid.fraction() < 1.0);
        // At rest on the Space shown within the swipe's settle time.
        assert!(!pager.tick(start + ms(260)));
        assert_eq!(pager.slid_at(start + ms(260)), None);
        assert_eq!(pager.position_at(start + ms(260)), 1.0);
    }

    #[test]
    fn an_earlier_space_comes_in_from_the_left() {
        let mut pager = Pager::default();
        pager.sync(2);
        let start = Instant::now();
        pager.slide(2, 1, false, start);
        let at = pager.slid_at(start).expect("sliding");
        assert_eq!((at.shown, at.left), (-1.0, 0.0));
    }

    #[test]
    fn a_jump_of_several_spaces_slides_the_two_pages_side_by_side() {
        let mut pager = Pager::default();
        pager.sync(0);
        let start = Instant::now();
        assert_eq!(pager.slide(0, 3, false, start), Some(0));
        let at = pager.slid_at(start).expect("sliding");
        // One page apart, not three: nothing between them is drawn.
        assert_eq!((at.from, at.shown, at.left), (0, 1.0, 0.0));
    }

    #[test]
    fn a_switch_mid_slide_goes_on_from_where_the_pages_are() {
        let mut pager = Pager::default();
        pager.sync(0);
        let start = Instant::now();
        pager.slide(0, 1, false, start);
        // Over halfway in: the second's page is the one most in view.
        let then = start + ms(50);
        let before = slid(&mut pager, then).expect("sliding");
        // On to the third: the second's page goes out from where it is, the third beside.
        assert_eq!(pager.slide(1, 2, false, then), Some(1));
        let after = pager.slid_at(then).expect("sliding");
        assert_eq!(after.from, 1);
        assert!(
            (after.left - before.shown).abs() < 1e-6,
            "{before:?} {after:?}"
        );
        assert!((after.shown - (before.shown + 1.0)).abs() < 1e-6);
        // Right at the start, the first is still most in view: it is the one going out.
        let mut pager = Pager::default();
        pager.slide(0, 1, false, start);
        pager.slide(1, 2, false, start);
        let at = pager.slid_at(start).expect("sliding");
        assert_eq!((at.from, at.left, at.shown), (0, 0.0, 1.0));
        // Back to the Space being left: its page comes back from where it is.
        let mut pager = Pager::default();
        pager.slide(0, 1, false, start);
        let before = slid(&mut pager, then).expect("sliding");
        pager.slide(1, 0, false, then);
        let back = pager.slid_at(then).expect("sliding");
        assert_eq!(back.from, 1);
        assert!(
            (back.shown - before.left).abs() < 1e-6,
            "{before:?} {back:?}"
        );
        assert!((back.left - before.shown).abs() < 1e-6);
        assert!(!pager.tick(then + ms(400)));
        assert_eq!(pager.position_at(then + ms(400)), 0.0);
    }

    #[test]
    fn a_held_slide_stays_where_it_is() {
        let mut pager = Pager::default();
        let now = Instant::now();
        pager.hold_slide(1, 2, 0.4, now);
        assert!(pager.tick(now + ms(500)));
        let at = pager.slid_at(now + ms(500)).expect("held");
        assert!(
            (at.shown - 0.6).abs() < 1e-6 && (at.left + 0.4).abs() < 1e-6,
            "{at:?}"
        );
        assert!((at.fraction() - 0.4).abs() < 1e-6);
    }

    #[test]
    fn reduce_motion_switches_without_a_slide() {
        let mut pager = Pager::default();
        pager.sync(0);
        let start = Instant::now();
        assert_eq!(pager.slide(0, 2, true, start), None);
        assert!(!pager.moving());
        assert_eq!(pager.position_at(start), 2.0);
    }

    #[test]
    fn a_swipes_own_landing_does_not_slide_again() {
        let mut pager = Pager::default();
        assert_eq!(swipe(&mut pager, 0, 3, -20.0, 10), Outcome::Land(1));
        assert_eq!(pager.slide(0, 1, false, Instant::now()), None);
        assert_eq!(pager.settling_to(), Some(1.0));
    }

    /// Feeds a swipe across of `steps` events of `dx` points, 8 ms apart, then lifts.
    fn swipe(pager: &mut Pager, index: usize, pages: usize, dx: f32, steps: u32) -> Outcome {
        let start = Instant::now();
        let unit = 236.0;
        pager.scroll(Phase::Started, 0.0, 0.0, unit, index, pages, false, start);
        for i in 1..=steps {
            let now = start + ms(8 * u64::from(i));
            pager.scroll(Phase::Moved, dx, 0.0, unit, index, pages, false, now);
        }
        let end = start + ms(8 * u64::from(steps + 1));
        pager.scroll(Phase::Ended, 0.0, 0.0, unit, index, pages, false, end)
    }

    #[test]
    fn the_pages_follow_the_fingers_across_and_land_on_the_next_space() {
        let mut pager = Pager::default();
        pager.sync(0);
        // Fingers to the left: the next Space comes in from the right.
        let start = Instant::now();
        pager.scroll(Phase::Started, 0.0, 0.0, 236.0, 0, 3, false, start);
        pager.scroll(Phase::Moved, -10.0, 0.0, 236.0, 0, 3, false, start + ms(8));
        assert!(pager.tracking());
        let at = pager.position_at(start + ms(8));
        assert!((at - 10.0 / 236.0).abs() < 1e-4, "{at}");
        let mut pager = Pager::default();
        assert_eq!(swipe(&mut pager, 0, 3, -20.0, 10), Outcome::Land(1));
        assert_eq!(pager.settling_to(), Some(1.0));
        // At rest a moment later.
        let later = Instant::now() + Duration::from_secs(1);
        assert!(!pager.tick(later));
        assert_eq!(pager.position_at(later), 1.0);
    }

    #[test]
    fn a_short_slow_swipe_springs_back() {
        let mut pager = Pager::default();
        pager.sync(1);
        // 30 points over 400 ms: slow, and an eighth of the way.
        let start = Instant::now();
        pager.scroll(Phase::Started, 0.0, 0.0, 236.0, 1, 3, false, start);
        for i in 1..=50u64 {
            pager.scroll(
                Phase::Moved,
                -0.6,
                0.0,
                236.0,
                1,
                3,
                false,
                start + ms(8 * i),
            );
        }
        let out = pager.scroll(Phase::Ended, 0.0, 0.0, 236.0, 1, 3, false, start + ms(408));
        assert_eq!(out, Outcome::Land(1));
    }

    #[test]
    fn past_the_last_space_the_pages_stretch_and_come_back() {
        let mut pager = Pager::default();
        pager.sync(2);
        let start = Instant::now();
        pager.scroll(Phase::Started, 0.0, 0.0, 236.0, 2, 3, false, start);
        for i in 1..=20u64 {
            pager.scroll(
                Phase::Moved,
                -30.0,
                0.0,
                236.0,
                2,
                3,
                false,
                start + ms(8 * i),
            );
        }
        let at = pager.position_at(start + ms(160));
        // 600 points pulled: stretched, by less than the band's limit.
        assert!(at > 2.0 && at < 2.0 + RUBBER_LIMIT / 236.0, "{at}");
        let out = pager.scroll(Phase::Ended, 0.0, 0.0, 236.0, 2, 3, false, start + ms(168));
        assert_eq!(out, Outcome::Land(2));
    }

    #[test]
    fn mostly_up_and_down_stays_a_scroll() {
        let mut pager = Pager::default();
        let now = Instant::now();
        assert_eq!(
            pager.scroll(Phase::Started, 1.0, 2.0, 236.0, 0, 3, false, now),
            Outcome::Taken,
            "held while it is not yet clear"
        );
        let out = pager.scroll(Phase::Moved, 1.0, 8.0, 236.0, 0, 3, false, now + ms(8));
        assert_eq!(out, Outcome::Scroll(10.0));
        assert_eq!(
            pager.scroll(Phase::Moved, 9.0, 0.0, 236.0, 0, 3, false, now + ms(16)),
            Outcome::Pass,
            "locked to a scroll until the fingers lift"
        );
        assert!(!pager.moving());
        // With one Space there is nothing to page.
        let mut one = Pager::default();
        assert_eq!(
            one.scroll(Phase::Started, -40.0, 0.0, 236.0, 0, 1, false, now),
            Outcome::Pass
        );
    }

    #[test]
    fn reduce_motion_lands_without_the_spring() {
        let mut pager = Pager::default();
        let start = Instant::now();
        pager.scroll(Phase::Started, 0.0, 0.0, 236.0, 0, 2, true, start);
        for i in 1..=10u64 {
            pager.scroll(
                Phase::Moved,
                -20.0,
                0.0,
                236.0,
                0,
                2,
                true,
                start + ms(8 * i),
            );
        }
        let out = pager.scroll(Phase::Ended, 0.0, 0.0, 236.0, 0, 2, true, start + ms(88));
        assert_eq!(out, Outcome::Land(1));
        assert!(!pager.moving());
        assert_eq!(pager.position_at(start + ms(88)), 1.0);
    }

    #[test]
    fn a_sideways_wheel_burst_pages_once() {
        let mut pager = Pager::default();
        let now = Instant::now();
        assert_eq!(pager.wheel(-10.0, 0.0, now), None);
        assert_eq!(pager.wheel(-20.0, 0.0, now + ms(20)), Some(1));
        // The rest of the burst does nothing.
        for i in 2..10u64 {
            assert_eq!(pager.wheel(-30.0, 0.0, now + ms(20 * i)), None);
        }
        // A new burst, after a pause, pages again (the other way).
        assert_eq!(pager.wheel(40.0, 0.0, now + ms(600)), Some(-1));
        // Mostly up and down never pages.
        let mut pager = Pager::default();
        assert_eq!(pager.wheel(-30.0, 40.0, now), None);
    }
}
