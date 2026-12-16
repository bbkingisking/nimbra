//! How long the main window's frames take, for finding what makes scrolling stutter.
//! Off unless `NIMBRA_FRAMES=1`: then each run of frames (a scroll, an animation) prints one
//! line when it ends, or every `REPORT_EVERY` frames while it lasts:
//!
//! `nimbra: frames 240 at 118/s, work 3.1/6.4/9.8 ms (build 1.2, layout 1.5, paint 0.4 at p95), 2 over 8.3 ms, 1 late`
//!
//! Work is the window's own CPU time for a frame, from the start of the root's `render` to
//! the end of its paint, as p50/p95/max; the three parts are their p95s: build is the root's
//! `render` (`begin` to `built`), layout the rest up to the end of prepaint (the views inside
//! it, which render as they are laid out, and layout itself), paint the rest. "Over" counts frames
//! whose work alone took longer than a 120 Hz refresh; "late" counts the frames that came
//! more than half a refresh after the one before, as the run's typical gap measures it.
//! Never mail content: times only.

use std::cell::RefCell;
use std::time::{Duration, Instant};

/// A gap this long after the last frame ends a run.
const RUN_GAP: Duration = Duration::from_millis(250);
/// A long run reports this often, so a scroll held for seconds is not one line.
const REPORT_EVERY: usize = 240;
/// A 120 Hz refresh: work longer than this misses a ProMotion frame.
const BUDGET: Duration = Duration::from_micros(8_333);

/// One frame's three parts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Frame {
    /// When it started (the root's `render`).
    at: Option<Instant>,
    build: Duration,
    layout: Duration,
    paint: Duration,
}

impl Frame {
    fn work(&self) -> Duration {
        self.build + self.layout + self.paint
    }
}

#[derive(Default)]
struct Meter {
    /// The frame being drawn: its start, and when its build ended.
    current: Option<(Instant, Option<Instant>, Option<Instant>)>,
    run: Vec<Frame>,
}

thread_local! {
    static METER: RefCell<Meter> = RefCell::default();
}

/// Whether frames are measured (`NIMBRA_FRAMES` set to anything but 0).
fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("NIMBRA_FRAMES").is_some_and(|v| v != "0"))
}

/// The root's `render` starts a frame.
pub fn begin() {
    if !on() {
        return;
    }
    let now = Instant::now();
    METER.with(|m| {
        let mut m = m.borrow_mut();
        let ended = m
            .run
            .last()
            .and_then(|f| f.at)
            .is_some_and(|at| now - at > RUN_GAP);
        if ended {
            report(&std::mem::take(&mut m.run));
        }
        m.current = Some((now, None, None));
    });
}

/// The root's `render` is about to return its tree: the frame's build is over.
pub fn built() {
    mark(|current, now| current.1 = Some(now));
}

/// The last child of the root: as it is prepainted the frame's layout is over (every other
/// element's prepaint came before), and as it is painted the frame.
pub fn marker() -> Option<gpui::AnyElement> {
    use gpui::{IntoElement as _, Styled as _};
    on().then(|| {
        gpui::canvas(
            |_, _, _| mark(|current, now| current.2 = Some(now)),
            |_, _, _, _| finish(),
        )
        .absolute()
        .size_0()
        .into_any_element()
    })
}

fn mark(set: impl FnOnce(&mut (Instant, Option<Instant>, Option<Instant>), Instant)) {
    if !on() {
        return;
    }
    let now = Instant::now();
    METER.with(|m| {
        if let Some(current) = m.borrow_mut().current.as_mut() {
            set(current, now);
        }
    });
}

fn finish() {
    let now = Instant::now();
    METER.with(|m| {
        let mut m = m.borrow_mut();
        let Some((start, built, laid)) = m.current.take() else {
            return;
        };
        let built = built.unwrap_or(start);
        let laid = laid.unwrap_or(built);
        m.run.push(Frame {
            at: Some(start),
            build: built - start,
            layout: laid - built,
            paint: now - laid,
        });
        if m.run.len() >= REPORT_EVERY {
            report(&std::mem::take(&mut m.run));
        }
    });
}

fn report(run: &[Frame]) {
    if let Some(line) = summary(run) {
        eprintln!("nimbra: {line}");
    }
}

/// The line for a run of frames; `None` for one too short to say anything.
fn summary(run: &[Frame]) -> Option<String> {
    if run.len() < 2 {
        return None;
    }
    let ms = |d: Duration| d.as_secs_f64() * 1000.;
    let p = |mut v: Vec<Duration>, q: f64| {
        v.sort();
        v[((v.len() - 1) as f64 * q).round() as usize]
    };
    let starts: Vec<Instant> = run.iter().filter_map(|f| f.at).collect();
    let gaps: Vec<Duration> = starts.windows(2).map(|w| w[1] - w[0]).collect();
    let span = starts.last()?.duration_since(*starts.first()?);
    let rate = (run.len() - 1) as f64 / span.as_secs_f64().max(1e-6);
    // The run's typical gap is its refresh: a frame half a refresh later than that was late.
    let typical = p(gaps.clone(), 0.25);
    let late = gaps.iter().filter(|g| **g > typical.mul_f64(1.5)).count();
    let work: Vec<Duration> = run.iter().map(Frame::work).collect();
    let over = work.iter().filter(|w| **w > BUDGET).count();
    let part = |f: fn(&Frame) -> Duration| ms(p(run.iter().map(f).collect(), 0.95));
    Some(format!(
        "frames {} at {:.0}/s, work {:.1}/{:.1}/{:.1} ms (build {:.1}, layout {:.1}, paint {:.1} at p95), {} over {:.1} ms, {} late",
        run.len(),
        rate,
        ms(p(work.clone(), 0.5)),
        ms(p(work.clone(), 0.95)),
        ms(p(work, 1.)),
        part(|f| f.build),
        part(|f| f.layout),
        part(|f| f.paint),
        over,
        ms(BUDGET),
        late,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(start: Instant, at_ms: u64, work_ms: u64) -> Frame {
        Frame {
            at: Some(start + Duration::from_millis(at_ms)),
            build: Duration::from_millis(work_ms),
            ..Frame::default()
        }
    }

    #[test]
    fn a_run_counts_slow_and_late_frames() {
        let start = Instant::now();
        // Every 8 ms, one frame of 12 ms work, one 20 ms late.
        let run = [
            frame(start, 0, 2),
            frame(start, 8, 2),
            frame(start, 16, 12),
            frame(start, 36, 2),
            frame(start, 44, 2),
        ];
        let line = summary(&run).unwrap();
        assert!(line.starts_with("frames 5 at 91/s"), "{line}");
        assert!(line.contains("1 over 8.3 ms, 1 late"), "{line}");
    }

    #[test]
    fn a_lone_frame_says_nothing() {
        assert_eq!(summary(&[frame(Instant::now(), 0, 1)]), None);
    }
}
