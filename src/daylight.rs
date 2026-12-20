//! The sun or the moon over Inbox Zero, where the clock puts it: the sun from six in the
//! morning to six in the evening, the moon through the night, each rising from the
//! horizon, highest halfway through, and setting on it again. Fixed hours, so no place is
//! needed to work it out. Each time Inbox Zero comes up, it rises into its place. When
//! one sets on the horizon and the other takes over, it turns into the other there: a
//! shadow slides across the sun and leaves the crescent, or slides off the moon to show
//! the sun, while its light changes with it.

use std::f32::consts::PI;
use std::time::{Duration, Instant};

use chrono::{NaiveTime, Timelike};

/// When the sun comes up and goes down, in hours of the local day.
const SUNRISE: f32 = 6.;
const SUNSET: f32 = 18.;
/// How long it takes to rise into its place, in seconds.
const RISE: f32 = 1.8;
/// How long the clock takes to fade in or out under the pointer, in seconds.
const CLOCK_FADE: f32 = 0.2;
/// How long the sun takes to turn into the moon, or the moon into the sun, in seconds.
const TURN: f32 = 2.4;
/// Where the shadow that cuts the crescent sits, from the moon's centre, in its radii:
/// up and to the right, as the crescent icon is drawn.
pub const SHADOW: (f32, f32) = (0.5, -0.227);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Body {
    Sun,
    Moon,
}

/// Which one is up at `time`, and how high: 0 on the horizon, 1 at its highest.
pub fn place(time: NaiveTime) -> (Body, f32) {
    let hours = time.hour() as f32 + time.minute() as f32 / 60. + time.second() as f32 / 3600.;
    let (body, up, length) = if (SUNRISE..SUNSET).contains(&hours) {
        (Body::Sun, SUNRISE, SUNSET - SUNRISE)
    } else {
        (Body::Moon, SUNSET, 24. - (SUNSET - SUNRISE))
    };
    let since = (hours - up).rem_euclid(24.);
    (body, (PI * since / length).sin().clamp(0., 1.))
}

/// How much of the night shows: all of it under the moon, fading out as the sun climbs.
pub fn stars(body: Body, height: f32) -> f32 {
    match body {
        Body::Moon => 1.,
        Body::Sun => 1. - height,
    }
}

/// How long until the sun or the moon next takes over from the other, at `time`.
pub fn to_next_turn(time: NaiveTime) -> Duration {
    let seconds = time.num_seconds_from_midnight() as f32 + time.nanosecond() as f32 / 1e9;
    let day = 24. * 3600.;
    let left = [SUNRISE, SUNSET, SUNRISE + 24.]
        .into_iter()
        .map(|hour| hour * 3600. - seconds)
        .find(|left| *left > 0.)
        .unwrap_or(day);
    // A hair past the hour, so the clock has turned when it wakes.
    Duration::from_secs_f32(left + 0.05)
}

/// The sun turning into the moon, or the moon into the sun, where it set.
#[derive(Clone, Copy, Debug)]
pub struct Turn {
    /// The one it turns into.
    pub to: Body,
    start: Instant,
}

impl Turn {
    pub fn into(to: Body) -> Self {
        Self {
            to,
            start: Instant::now(),
        }
    }

    fn progress(self) -> f32 {
        (self.start.elapsed().as_secs_f32() / TURN).clamp(0., 1.)
    }

    pub fn turning(self) -> bool {
        self.progress() < 1.
    }

    /// How far it is from the sun (0) to the moon (1): eased in and out, so it starts and
    /// settles gently.
    pub fn moon(self) -> f32 {
        let p = self.progress();
        let eased = p * p * p * (p * (6. * p - 15.) + 10.);
        match self.to {
            Body::Moon => eased,
            Body::Sun => 1. - eased,
        }
    }
}

/// How far the shadow is from the disc's centre, in its radii, `moon` of the way from the
/// sun (just clear of the disc) to the moon (cutting the crescent).
pub fn shadow_reach(moon: f32) -> f32 {
    let crescent = (SHADOW.0 * SHADOW.0 + SHADOW.1 * SHADOW.1).sqrt();
    2. + (crescent - 2.) * moon.clamp(0., 1.)
}

/// The outline of a disc of radius 1 at the origin with the shadow `reach` radii away (in
/// the crescent's direction) taken out of it: `steps` points round the lit part, the full
/// disc when the shadow is clear of it.
pub fn lit_outline(reach: f32, steps: usize) -> Vec<(f32, f32)> {
    use std::f32::consts::TAU;
    let steps = steps.max(8);
    if reach >= 2. {
        return (0..steps)
            .map(|i| {
                let a = TAU * i as f32 / steps as f32;
                (a.cos(), a.sin())
            })
            .collect();
    }
    let toward = SHADOW.1.atan2(SHADOW.0);
    let (sx, sy) = (reach * toward.cos(), reach * toward.sin());
    // Where the two circles cross, as an angle either side of the shadow's direction.
    let cross = (reach / 2.).acos();
    let outer = steps * 2 / 3;
    let inner = steps - outer;
    // Round the disc the long way, away from the shadow...
    let disc = (0..=outer).map(|i| {
        let a = toward + cross + (TAU - 2. * cross) * i as f32 / outer as f32;
        (a.cos(), a.sin())
    });
    // ...then back along the shadow's edge, inside the disc.
    let edge = (1..inner).map(|i| {
        let a = toward + PI + cross - 2. * cross * i as f32 / inner as f32;
        (sx + a.cos(), sy + a.sin())
    });
    disc.chain(edge).collect()
}

/// The sun or the moon rising into its place, from just under the horizon.
#[derive(Clone, Copy, Debug)]
pub struct Rise {
    start: Instant,
}

impl Rise {
    /// Rising after `delay`.
    pub fn after(delay: Duration) -> Self {
        Self {
            start: Instant::now() + delay,
        }
    }

    /// Already in its place (Reduce Motion).
    pub fn settled() -> Self {
        Self {
            start: Instant::now() - Duration::from_secs_f32(RISE),
        }
    }

    fn progress(self) -> f32 {
        let since = Instant::now().saturating_duration_since(self.start);
        (since.as_secs_f32() / RISE).clamp(0., 1.)
    }

    pub fn rising(self) -> bool {
        self.progress() < 1.
    }

    /// How far up it is, 0 under the horizon to 1 in its place: quick at first, then
    /// slowing gently into place.
    pub fn up(self) -> f32 {
        let left = 1. - self.progress();
        1. - left.powi(5)
    }

    /// How bright its glow is: it swells a little past full as it arrives, then settles.
    pub fn glow(self) -> f32 {
        let p = ((self.progress() - 0.15) / 0.85).clamp(0., 1.);
        let ease = 1. - (1. - p).powi(3);
        ease * (1. + 0.35 * (PI * p).sin())
    }
}

/// The clock above the date, fading in while the pointer is on the sun or the moon and
/// out when it leaves.
#[derive(Clone, Copy, Debug)]
pub struct ClockHover {
    pub over: bool,
    since: Instant,
}

impl ClockHover {
    pub fn now(over: bool) -> Self {
        Self {
            over,
            since: Instant::now(),
        }
    }

    fn progress(self) -> f32 {
        (self.since.elapsed().as_secs_f32() / CLOCK_FADE).clamp(0., 1.)
    }

    /// How much of the clock shows.
    pub fn shown(self) -> f32 {
        let p = self.progress();
        let eased = p * p * (3. - 2. * p);
        if self.over { eased } else { 1. - eased }
    }

    pub fn fading(self) -> bool {
        self.progress() < 1.
    }

    /// Whether there is nothing left of it to draw.
    pub fn gone(self) -> bool {
        !self.over && !self.fading()
    }
}

/// How long until the next whole second, when the clock ticks.
pub fn to_next_second() -> Duration {
    let nanos = chrono::Local::now().timestamp_subsec_nanos() as u64;
    Duration::from_nanos(1_000_000_000u64.saturating_sub(nanos).max(1_000_000))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(hour: u32, minute: u32) -> (Body, f32) {
        place(NaiveTime::from_hms_opt(hour, minute, 0).unwrap())
    }

    #[test]
    fn the_sun_by_day_and_the_moon_by_night() {
        assert_eq!(at(6, 0).0, Body::Sun);
        assert_eq!(at(12, 0), (Body::Sun, 1.));
        assert_eq!(at(17, 59).0, Body::Sun);
        assert_eq!(at(18, 0).0, Body::Moon);
        assert_eq!(at(0, 0), (Body::Moon, 1.));
        assert_eq!(at(5, 59).0, Body::Moon);
    }

    #[test]
    fn each_rises_from_the_horizon_and_sets_on_it() {
        assert!(at(6, 0).1 < 0.01);
        assert!(at(17, 59).1 < 0.01);
        assert!(at(18, 0).1 < 0.01);
        assert!(at(5, 59).1 < 0.01);
        assert!(at(9, 0).1 > 0.6 && at(9, 0).1 < 0.8);
        // Climbing all morning, coming down all afternoon.
        assert!(at(8, 0).1 < at(10, 0).1 && at(14, 0).1 > at(16, 0).1);
    }

    #[test]
    fn the_stars_go_as_the_sun_climbs() {
        assert_eq!(stars(Body::Moon, 0.3), 1.);
        assert_eq!(stars(Body::Sun, 1.), 0.);
        assert!(stars(Body::Sun, 0.2) > 0.7);
    }

    #[test]
    fn the_next_turn_is_at_six() {
        let wait = |h, m| to_next_turn(NaiveTime::from_hms_opt(h, m, 0).unwrap()).as_secs();
        assert_eq!(wait(17, 0), 3600);
        assert_eq!(wait(5, 59), 60);
        assert_eq!(wait(18, 0), 12 * 3600);
        assert_eq!(wait(23, 0), 7 * 3600);
    }

    #[test]
    fn a_turn_goes_all_the_way() {
        let turn = Turn {
            to: Body::Moon,
            start: Instant::now() - Duration::from_secs(10),
        };
        assert!(!turn.turning());
        assert_eq!(turn.moon(), 1.);
        let back = Turn {
            to: Body::Sun,
            ..turn
        };
        assert_eq!(back.moon(), 0.);
        let fresh = Turn::into(Body::Moon);
        assert!(fresh.turning() && fresh.moon() < 0.01);
    }

    #[test]
    fn the_shadow_cuts_nothing_from_the_sun_and_the_crescent_from_the_moon() {
        assert_eq!(shadow_reach(0.), 2.);
        let full = lit_outline(shadow_reach(0.), 64);
        assert!(
            full.iter()
                .all(|(x, y)| ((x * x + y * y).sqrt() - 1.).abs() < 1e-4)
        );
        let crescent = lit_outline(shadow_reach(1.), 96);
        // Every point is on the disc or on the shadow's edge, never inside the shadow.
        let (sx, sy) = SHADOW;
        for (x, y) in crescent {
            assert!((x * x + y * y).sqrt() < 1. + 1e-4);
            assert!(((x - sx).powi(2) + (y - sy).powi(2)).sqrt() > 1. - 1e-4);
        }
    }

    #[test]
    fn a_rise_ends_in_place_and_a_settled_one_is_there() {
        let done = Rise::settled();
        assert!(!done.rising());
        assert_eq!(done.up(), 1.);
        assert!((done.glow() - 1.).abs() < 1e-4);
        let waiting = Rise::after(Duration::from_secs(60));
        assert!(waiting.rising());
        assert_eq!(waiting.up(), 0.);
        assert_eq!(waiting.glow(), 0.);
    }
}
