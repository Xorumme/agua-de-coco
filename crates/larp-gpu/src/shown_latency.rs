//! How long a frame takes from the start of its game tick to the end of the list that writes it to the
//! window's buffer (`LARP_SHOWN_LATENCY=1`, off by default). The same two points however the frame is
//! shown, so runs on different queues compare; what the screen adds afterwards is not in it.

use std::collections::VecDeque;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

/// Ticks kept: more than any frame is behind its tick.
const TICKS: usize = 16;
const EVERY: Duration = Duration::from_secs(5);

fn asked() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    *ASKED.get_or_init(|| std::env::var("LARP_SHOWN_LATENCY").is_ok_and(|v| v.trim() == "1"))
}

static BEGUN: Mutex<VecDeque<(u64, Instant)>> = Mutex::new(VecDeque::new());

/// Tick `frame` begins, its sleep over.
pub(crate) fn tick(frame: u64) {
    if !asked() {
        return;
    }
    let mut begun = BEGUN.lock().unwrap_or_else(PoisonError::into_inner);
    if begun.len() == TICKS {
        begun.pop_front();
    }
    begun.push_back((frame, Instant::now()));
}

struct Sent {
    value: u64,
    tick: Instant,
    present: Instant,
}

struct Probe {
    fence: ID3D12Fence,
    value: u64,
    to: Sender<Sent>,
}

static PROBE: Mutex<Option<Probe>> = Mutex::new(None);

fn percentile(sorted: &[f64], of: f64) -> f64 {
    sorted.get(((sorted.len() as f64 * of) as usize).min(sorted.len().saturating_sub(1))).copied().unwrap_or(0.0)
}

fn probe(device: &ID3D12Device) -> windows::core::Result<Probe> {
    // SAFETY: plain object creation.
    let (fence, event) = unsafe { (device.CreateFence::<ID3D12Fence>(0, D3D12_FENCE_FLAG_NONE)?, CreateEventW(None, false, false, None)?) };
    let (to, from) = channel::<Sent>();
    let (watched, event) = (fence.clone(), event.0 as usize);
    let _ = std::thread::Builder::new().name("shown latency".to_owned()).spawn(move || {
        let (mut of_tick, mut of_present, mut since) = (Vec::new(), Vec::new(), Instant::now());
        for sent in from {
            // SAFETY: our fence and event.
            unsafe {
                if watched.GetCompletedValue() < sent.value
                    && watched.SetEventOnCompletion(sent.value, HANDLE(event as *mut _)).is_ok()
                {
                    WaitForSingleObject(HANDLE(event as *mut _), 1000);
                }
            }
            of_tick.push(sent.tick.elapsed().as_secs_f64() * 1000.0);
            of_present.push(sent.present.elapsed().as_secs_f64() * 1000.0);
            if since.elapsed() >= EVERY {
                of_tick.sort_by(f64::total_cmp);
                of_present.sort_by(f64::total_cmp);
                tracing::info!(
                    frames = of_tick.len(),
                    "shown latency: tick to picture P50 {:.1} P95 {:.1} ms; present call to picture P50 {:.1} P95 {:.1} ms",
                    percentile(&of_tick, 0.5),
                    percentile(&of_tick, 0.95),
                    percentile(&of_present, 0.5),
                    percentile(&of_present, 0.95),
                );
                (of_tick, of_present, since) = (Vec::new(), Vec::new(), Instant::now());
            }
        }
    });
    Ok(Probe { fence, value: 0, to })
}

/// The list that writes the presented frame's picture has gone to `queue`; its present began at `present`.
pub(crate) fn sent(device: &ID3D12Device, queue: &ID3D12CommandQueue, present: Instant) {
    if !asked() {
        return;
    }
    let frame = crate::reflex::presenting();
    let tick = {
        let begun = BEGUN.lock().unwrap_or_else(PoisonError::into_inner);
        begun.iter().find(|(number, _)| *number == frame).map(|(_, at)| *at)
    };
    let Some(tick) = tick else { return };
    let mut held = PROBE.lock().unwrap_or_else(PoisonError::into_inner);
    if held.is_none() {
        *held = probe(device).ok();
    }
    let Some(p) = held.as_mut() else { return };
    // SAFETY: a live queue and our fence.
    if unsafe { queue.Signal(&p.fence, p.value + 1) }.is_ok() {
        p.value += 1;
        let _ = p.to.send(Sent { value: p.value, tick, present });
    }
}
