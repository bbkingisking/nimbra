//! Waiting for Gmail: a check belongs to the mailbox it was started for, and nothing that
//! shows as loading waits for ever.

use crate::mail::View;
use anyhow::Result;
use futures::{FutureExt as _, StreamExt as _, stream::FuturesUnordered};
use gpui::{BackgroundExecutor, FutureExt as _};
use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::time::Duration;

/// Each request has a timeout of its own, but not while the address is being looked up,
/// and one check makes dozens of them, some tried again.
const LIMIT: Duration = Duration::from_secs(60);

// When a mailbox was last asked about, and whether that still stands: the engine's.
pub use nimbra_core::listing::Asked;

/// Gmail did not answer within `LIMIT`.
#[derive(Debug)]
pub struct TooSlow;

impl std::fmt::Display for TooSlow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&t!("system-checking-too-slow"))
    }
}

impl std::error::Error for TooSlow {}

/// Work given up on (`within`) that is still going: it holds the account's connection, so
/// trying again before it ends only queues behind it (`still_going`).
static STILL_GOING: AtomicUsize = AtomicUsize::new(0);

/// Whether work given up on is still going (`STILL_GOING`).
pub fn still_going() -> bool {
    STILL_GOING.load(Ordering::Relaxed) > 0
}

/// Set once nobody waits for some work any more (`within_unless`): its requests that wait
/// for their turn give up their place, and its long loops stop at their next look
/// (`quota::unless`).
pub type Stop = Arc<AtomicBool>;

/// Runs `work` in the background and stops waiting after `LIMIT`. A request that is already
/// out is not interrupted, so this is for reads: a send given up on could still go out.
/// One given up on is told so, to end at its next request, and counted until it ends
/// (`still_going`).
pub async fn within<T: Send + 'static>(
    executor: &BackgroundExecutor,
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    within_unless(executor, Stop::default(), work).await
}

/// `within`, given up on as well once `stop` is set: a newer check took its place
/// (`Checks::stop_for`).
pub async fn within_unless<T: Send + 'static>(
    executor: &BackgroundExecutor,
    stop: Stop,
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    // 0 going, 1 given up on, 2 over.
    let state = Arc::new(AtomicU8::new(0));
    let (ended, given_up) = (state.clone(), stop.clone());
    let task = executor.spawn(async move {
        let result = nimbra_core::quota::unless(&given_up, work);
        over(&ended);
        result
    });
    match task.with_timeout(LIMIT, executor).await {
        Ok(result) => result,
        Err(_) => {
            give_up(&state, &stop);
            Err(TooSlow.into())
        }
    }
}

/// Work out of time: told to stop, and counted until it ends (`over`).
fn give_up(state: &AtomicU8, stop: &AtomicBool) {
    stop.store(true, Ordering::SeqCst);
    if state
        .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire)
        .is_ok()
    {
        STILL_GOING.fetch_add(1, Ordering::Relaxed);
    }
}

/// Work has ended: no longer counted if it was given up on (`give_up`).
fn over(state: &AtomicU8) {
    if state.swap(2, Ordering::AcqRel) == 1 {
        STILL_GOING.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Runs `work` ahead of every other request to the account (`quota::interactive`) when
/// `view` is a search, which someone is waiting on as they type; otherwise as it is.
pub fn searching<R>(view: View, work: impl FnOnce() -> R) -> R {
    interactive_if(view.base() == View::Search, work)
}

/// Reserve priority for the user's current action, leaving prefetch at its own priority.
pub fn interactive_if<R>(waiting: bool, work: impl FnOnce() -> R) -> R {
    if waiting {
        nimbra_core::quota::interactive(work)
    } else {
        work()
    }
}

/// How long a search of several accounts waits for all of them before it shows what has
/// come: the slower ones' results are put in at their dates when they come.
pub const SEARCH_GRACE: Duration = Duration::from_millis(1000);

/// Every account's other mailboxes (the Inbox and the like): what has come after this
/// shows, so one account slow to answer (a sign-in the server sits on) holds up only its
/// own rows. Long enough that, on a usual check, every account is in by then.
pub const EVERY_GRACE: Duration = Duration::from_millis(1500);

/// The answers that come within `grace`, or all of them if they are in sooner. The rest
/// are left in `pending`, to be waited for one by one.
pub async fn answered_within<F: Future>(
    executor: &BackgroundExecutor,
    pending: &mut FuturesUnordered<F>,
    grace: Duration,
) -> Vec<F::Output> {
    let mut answers = Vec::new();
    let mut timer = executor.timer(grace).fuse();
    loop {
        futures::select! {
            answer = pending.next() => match answer {
                Some(answer) => answers.push(answer),
                None => break,
            },
            _ = timer => break,
        }
    }
    answers
}

struct Check {
    serial: u64,
    view: View,
    query: String,
    /// Nobody asked for it: it does not show.
    quiet: bool,
    /// Its work's, each set once it is let go of (`Drop`).
    stops: Vec<Stop>,
}

/// A check let go of (a newer one took its place, it was forgotten, or it has its answer)
/// is given up on: what it still does is wanted by nobody.
impl Drop for Check {
    fn drop(&mut self) {
        for stop in &self.stops {
            stop.store(true, Ordering::SeqCst);
        }
    }
}

impl Check {
    fn is_for(&self, view: View, query: &str) -> bool {
        self.view == view && (view.base() != View::Search || self.query == query)
    }
}

/// The newest check. Whether it shows as running follows from what is on screen, so there
/// is no flag for an early return to leave set.
#[derive(Default)]
pub struct Checks {
    last: u64,
    running: Option<Check>,
}

impl Checks {
    /// Starts a check, in place of the one before, which is given up on.
    pub fn start(&mut self, view: View, query: &str) -> u64 {
        self.last += 1;
        self.running = Some(Check {
            serial: self.last,
            view,
            query: query.to_string(),
            quiet: false,
            stops: Vec::new(),
        });
        self.last
    }

    /// What gives up on a piece of check `serial`'s work (`within_unless`), set when the
    /// check is let go of, or already when it is not the one running. Each piece has its
    /// own: one out of time (an account of every account's mailbox) leaves the others.
    pub fn stop_for(&mut self, serial: u64) -> Stop {
        let stop = Stop::default();
        match &mut self.running {
            Some(check) if check.serial == serial => check.stops.push(stop.clone()),
            _ => stop.store(true, Ordering::SeqCst),
        }
        stop
    }

    /// The check just started is one nobody asked for.
    pub fn quiet(&mut self) {
        if let Some(check) = &mut self.running {
            check.quiet = true;
        }
    }

    /// Somebody asked while it was running.
    pub fn show(&mut self) {
        if let Some(check) = &mut self.running {
            check.quiet = false;
        }
    }

    /// Whether the screen says that it is checking.
    pub fn shows_for(&self, view: View, query: &str) -> bool {
        self.running
            .as_ref()
            .is_some_and(|check| !check.quiet && check.is_for(view, query))
    }

    /// Whether `serial` is still the check running, and what it is for is on screen: a
    /// part of its answer that comes early is still wanted.
    pub fn is_current(&self, serial: u64, view: View, query: &str) -> bool {
        self.running
            .as_ref()
            .is_some_and(|check| check.serial == serial && check.is_for(view, query))
    }

    /// Whether `serial` is the newest check, running or not: no other was started since
    /// (nor all of them let go of, `forget`).
    pub fn is_latest(&self, serial: u64) -> bool {
        self.last == serial
    }

    pub fn running_for(&self, view: View, query: &str) -> bool {
        self.running
            .as_ref()
            .is_some_and(|check| check.is_for(view, query))
    }

    /// The check has its answer. Whether that is still wanted: it is the newest, and what it
    /// was for is on screen.
    pub fn finish(&mut self, serial: u64, view: View, query: &str) -> bool {
        self.running
            .take_if(|check| check.serial == serial)
            .is_some_and(|check| check.is_for(view, query))
    }

    pub fn forget(&mut self) {
        self.running = None;
        // No check from before is the newest any more (`is_latest`).
        self.last += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prioritizing_a_visible_read_restores_the_original_queue() {
        use nimbra_core::quota::{self, Priority};
        quota::background(|| {
            assert_eq!(interactive_if(true, quota::current), Priority::Interactive);
            assert_eq!(interactive_if(false, quota::current), Priority::Background);
            assert_eq!(
                searching(View::Search, quota::current),
                Priority::Interactive
            );
            assert_eq!(searching(View::Inbox, quota::current), Priority::Background);
            assert_eq!(quota::current(), Priority::Background);
        });
    }

    #[test]
    fn a_check_left_behind_neither_shows_nor_blocks() {
        let mut checks = Checks::default();
        let starred = checks.start(View::Starred, "");
        assert!(checks.running_for(View::Starred, ""));
        assert!(!checks.running_for(View::Inbox, ""));
        // Its answer comes while the Inbox is shown: not used, and no longer running.
        assert!(!checks.finish(starred, View::Inbox, ""));
        assert!(!checks.running_for(View::Starred, ""));
    }

    #[test]
    fn an_early_part_of_an_answer_is_wanted_only_while_its_check_is_the_newest() {
        let mut checks = Checks::default();
        let first = checks.start(View::every(View::Search), "mira");
        assert!(checks.is_current(first, View::every(View::Search), "mira"));
        // Another search, or another mailbox on screen: its late parts are not wanted.
        assert!(!checks.is_current(first, View::every(View::Search), "deck"));
        assert!(!checks.is_current(first, View::Inbox, ""));
        let second = checks.start(View::every(View::Search), "deck");
        assert!(!checks.is_current(first, View::every(View::Search), "deck"));
        assert!(checks.is_current(second, View::every(View::Search), "deck"));
        assert!(checks.finish(second, View::every(View::Search), "deck"));
        assert!(!checks.is_current(second, View::every(View::Search), "deck"));
    }

    #[test]
    fn only_the_newest_answer_is_used() {
        let mut checks = Checks::default();
        let first = checks.start(View::Inbox, "");
        let second = checks.start(View::Inbox, "");
        assert!(!checks.finish(first, View::Inbox, ""));
        assert!(checks.running_for(View::Inbox, ""));
        assert!(checks.finish(second, View::Inbox, ""));
    }

    #[test]
    fn a_quiet_check_runs_without_showing_until_asked_for() {
        let mut checks = Checks::default();
        checks.start(View::Inbox, "");
        checks.quiet();
        assert!(checks.running_for(View::Inbox, "") && !checks.shows_for(View::Inbox, ""));
        checks.show();
        assert!(checks.shows_for(View::Inbox, ""));
    }

    #[test]
    fn a_search_is_for_its_words() {
        let mut checks = Checks::default();
        let search = checks.start(View::Search, "alpha");
        assert!(!checks.running_for(View::Search, "beta"));
        assert!(!checks.finish(search, View::Search, "beta"));
        // Every account's search too: another search's answer is not its own.
        let every = View::every(View::Search);
        let search = checks.start(every, "alpha");
        assert!(checks.running_for(every, "alpha"));
        assert!(!checks.running_for(every, "beta"));
        assert!(!checks.finish(search, every, "beta"));
    }

    #[test]
    fn a_forgotten_check_has_no_say() {
        let mut checks = Checks::default();
        let check = checks.start(View::Inbox, "");
        checks.forget();
        assert!(!checks.running_for(View::Inbox, ""));
        assert!(!checks.finish(check, View::Inbox, ""));
    }

    #[test]
    fn a_check_let_go_of_stops_its_work() {
        let mut checks = Checks::default();
        let first = checks.start(View::Inbox, "");
        let (one, two) = (checks.stop_for(first), checks.stop_for(first));
        // A newer check takes its place: its work is given up on.
        let second = checks.start(View::Inbox, "");
        let newer = checks.stop_for(second);
        assert!(one.load(Ordering::SeqCst) && two.load(Ordering::SeqCst));
        assert!(!newer.load(Ordering::SeqCst));
        // Work for it that starts late stops at once.
        assert!(checks.stop_for(first).load(Ordering::SeqCst));
        // Forgotten (another account, conversations turned on or off): its work too.
        checks.forget();
        assert!(newer.load(Ordering::SeqCst));
    }

    #[test]
    fn work_out_of_time_is_told_to_stop_and_counted_until_it_ends() {
        let (state, stop) = (AtomicU8::new(0), AtomicBool::new(false));
        give_up(&state, &stop);
        assert!(stop.load(Ordering::SeqCst));
        assert!(still_going());
        over(&state);
        assert!(!still_going());
        // Work that ended in time is never counted.
        let state = AtomicU8::new(0);
        over(&state);
        give_up(&state, &stop);
        assert!(!still_going());
    }

    #[test]
    fn work_given_up_on_sees_it_at_any_priority() {
        fn looks(stop: Stop) -> Option<(bool, bool)> {
            let app = gpui::TestAppContext::single();
            let executor = app.executor();
            let seen = Arc::new(std::sync::Mutex::new(None));
            let (waiting, into) = (executor.clone(), seen.clone());
            executor
                .spawn(async move {
                    let looked = within_unless(&waiting, stop, || {
                        Ok((
                            nimbra_core::quota::go_on().is_err(),
                            interactive_if(true, nimbra_core::quota::go_on).is_err(),
                        ))
                    });
                    *into.lock().unwrap() = looked.await.ok();
                })
                .detach();
            app.run_until_parked();
            seen.lock().unwrap().take()
        }
        assert_eq!(looks(Stop::default()), Some((false, false)));
        assert_eq!(looks(Arc::new(AtomicBool::new(true))), Some((true, true)));
        // Outside it, nothing is given up on.
        assert!(interactive_if(true, nimbra_core::quota::go_on).is_ok());
    }
}
