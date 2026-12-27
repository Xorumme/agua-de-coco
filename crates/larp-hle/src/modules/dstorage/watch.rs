//! `LARP_DSTORAGE_WATCH=1`: how long the title's batches wait, by the
//! priority it gave their queue, one line a second, and what was pending as
//! each streaming pause of the title starts and ends. Off by default: then a
//! batch keeps no time and no thread runs.
use super::*;
use std::time::{Duration, Instant};

/// Milliseconds: a batch's wait falls in the first it is under.
const STEPS: [u64; 7] = [5, 20, 50, 100, 250, 1000, u64::MAX];

#[derive(Clone, Copy, Default)]
struct Waits {
    batches: u32,
    sum_ms: u64,
    max_ms: u64,
    steps: [u32; STEPS.len()],
}

static WAITS: Mutex<[Waits; PRIORITY_CLASSES]> = Mutex::new(
    [Waits { batches: 0, sum_ms: 0, max_ms: 0, steps: [0; STEPS.len()] }; PRIORITY_CLASSES],
);

pub(super) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("LARP_DSTORAGE_WATCH").as_deref() == Some("1".as_ref()))
}

pub(super) fn now() -> Option<Instant> {
    on().then(Instant::now)
}

fn step(ms: u64) -> usize {
    STEPS.iter().position(|&s| ms < s).unwrap_or(STEPS.len() - 1)
}

/// A batch's status entry was written, `at` its submission.
pub(super) fn done(class: usize, at: Option<Instant>) {
    let Some(at) = at else { return };
    let ms = at.elapsed().as_millis() as u64;
    let mut waits = WAITS.lock().unwrap_or_else(|e| e.into_inner());
    let w = &mut waits[class];
    w.batches += 1;
    w.sum_ms += ms;
    w.max_ms = w.max_ms.max(ms);
    w.steps[step(ms)] += 1;
}

/// By class: batches pending, the oldest's age in ms, reads waiting for a
/// worker and reads running or handed to the native queue.
fn pending(scheduler: &Scheduler) -> [(usize, u64, usize, usize); PRIORITY_CLASSES] {
    let mut out = [(0, 0, 0, 0); PRIORITY_CLASSES];
    for lane in scheduler.lock().lanes.values() {
        let o = &mut out[lane.class];
        o.0 += lane.statuses.len();
        let age = lane.statuses.front().and_then(|(_, s)| s.at).map_or(0, |a| a.elapsed().as_millis() as u64);
        o.1 = o.1.max(age);
        o.2 += lane.reads.len();
        o.3 += lane.running.len();
    }
    out
}

pub(super) fn start(scheduler: &'static Scheduler) {
    if !on() {
        return;
    }
    let _ = std::thread::Builder::new().name("dstorage watch".into()).spawn(move || {
        let mut paused: Option<Instant> = None;
        let mut said = Instant::now();
        loop {
            std::thread::sleep(Duration::from_millis(10));
            let now = larp_gpu::pager::streaming_paused();
            if now != paused.is_some() {
                let held_ms = paused.map_or(0, |p| p.elapsed().as_millis() as u64);
                paused = now.then(Instant::now);
                tracing::info!(on = now, held_ms, pending = ?pending(scheduler), "dstorage watch: streaming pause");
            }
            if said.elapsed() >= Duration::from_secs(1) {
                said = Instant::now();
                let waits = std::mem::take(&mut *WAITS.lock().unwrap_or_else(|e| e.into_inner()));
                for (class, w) in waits.iter().enumerate().filter(|(_, w)| w.batches != 0) {
                    tracing::info!(
                        class,
                        batches = w.batches,
                        mean_ms = w.sum_ms / u64::from(w.batches),
                        max_ms = w.max_ms,
                        steps = ?w.steps,
                        "dstorage watch: waits"
                    );
                }
                tracing::info!(pending = ?pending(scheduler), packs = ?larp_gpu::ttpf_packs::served(), "dstorage watch: second");
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wait_falls_in_the_first_step_it_is_under() {
        assert_eq!([0, 4, 5, 99, 100, 999, 1000, 90_000].map(step), [0, 0, 1, 3, 4, 5, 6, 6]);
    }

    #[test]
    fn the_title_reads_with_the_workers_unless_asked() {
        assert_eq!([None, Some("0"), Some(" 1 "), Some("on")].map(native_reads_asked), [false, false, true, false]);
    }
}
