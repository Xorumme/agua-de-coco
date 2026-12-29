//! `LARP_FG_SHOT=<folder>`: what frame generation is given, on disk. While a file named `fgnow` is put
//! there, the next [`FRAMES`] presents are kept: the picture, the one without the interface, the depth and the
//! motion vectors, each as `<n>-<name>-<width>x<height>-<pitch>-<format>.raw`, and the constants in `<n>.txt`.

use super::*;
use std::sync::atomic::AtomicU64;

const FRAMES: u32 = 4;
/// Presents after which a list is taken to be done: more than are ever in flight.
const DONE_AFTER: u64 = 8;

struct Shot {
    at: u64,
    name: String,
    buffer: ID3D12Resource,
    footprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
}

#[derive(Default)]
struct Held {
    left: u32,
    shots: Vec<Shot>,
}

fn folder() -> Option<&'static Path> {
    static FOLDER: OnceLock<Option<PathBuf>> = OnceLock::new();
    FOLDER.get_or_init(|| std::env::var_os("LARP_FG_SHOT").map(PathBuf::from)).as_deref()
}

fn barrier(texture: &ID3D12Resource, from: u32, to: u32) -> Option<D3D12_RESOURCE_BARRIER> {
    (from != to).then(|| D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                // SAFETY: borrowed for the call that records it, not released.
                pResource: unsafe { std::mem::transmute_copy(texture) },
                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: D3D12_RESOURCE_STATES(from as i32),
                StateAfter: D3D12_RESOURCE_STATES(to as i32),
            }),
        },
    })
}

/// `textures`: each with its name and the state it is in and is left in.
pub(super) fn take(list: &ID3D12GraphicsCommandList, textures: &[(&str, Option<&ID3D12Resource>, u32)], said: impl FnOnce() -> String) {
    const COPY_SOURCE: u32 = 0x800;
    let Some(folder) = folder() else { return };
    static HELD: Mutex<Option<Held>> = Mutex::new(None);
    static PRESENT: AtomicU64 = AtomicU64::new(0);
    let now = PRESENT.fetch_add(1, Relaxed);
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    let held = held.get_or_insert_with(Held::default);
    let (done, wait) = std::mem::take(&mut held.shots).into_iter().partition(|shot: &Shot| now >= shot.at + DONE_AFTER);
    held.shots = wait;
    for shot in done {
        write(folder, &shot);
    }
    if held.left == 0 && std::fs::remove_file(folder.join("fgnow")).is_ok() {
        held.left = FRAMES;
    }
    if held.left == 0 {
        return;
    }
    held.left -= 1;
    let _ = std::fs::write(folder.join(format!("{now:06}.txt")), said());
    for &(name, texture, state) in textures {
        let Some(texture) = texture else { continue };
        let mut device: Option<ID3D12Device> = None;
        // SAFETY: a live texture and an open list; it is put back in the state it was in.
        unsafe {
            if texture.GetDevice(&mut device).is_err() {
                continue;
            }
            let Some(device) = device else { continue };
            if let Some(there) = barrier(texture, state, COPY_SOURCE) {
                list.ResourceBarrier(&[there]);
            }
            let copy = crate::capture::read_back(&device, list, texture);
            if let Some(back) = barrier(texture, COPY_SOURCE, state) {
                list.ResourceBarrier(&[back]);
            }
            if let Some((buffer, footprint)) = copy {
                held.shots.push(Shot { at: now, name: format!("{now:06}-{name}"), buffer, footprint });
            }
        }
    }
}

fn write(folder: &Path, shot: &Shot) {
    let at = &shot.footprint.Footprint;
    let len = at.RowPitch as usize * at.Height as usize;
    let mut data = std::ptr::null_mut();
    // SAFETY: a readback buffer whose copy is done; the last row may end before the pitch does.
    let bytes = unsafe {
        if shot.buffer.Map(0, None, Some(&mut data)).is_err() {
            return;
        }
        let whole = (shot.buffer.GetDesc().Width as usize).min(len);
        let bytes = std::slice::from_raw_parts(data.cast::<u8>(), whole).to_vec();
        shot.buffer.Unmap(0, None);
        bytes
    };
    let to = folder.join(format!("{}-{}x{}-{}-{}.raw", shot.name, at.Width, at.Height, at.RowPitch, at.Format.0));
    std::thread::spawn(move || std::fs::write(to, bytes));
}
