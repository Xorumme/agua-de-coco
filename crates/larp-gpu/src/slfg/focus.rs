//! DLSS frame generation beside another active window. Streamline's `sl.common` asks Windows which window has the focus
//! and generates nothing while it is not the game's: a game left in sight beside a browser or a chat went back to its
//! rendered frames. Its own import of `GetForegroundWindow` answers the game's window while frame generation presents
//! into it and it can be seen; for a window that is minimized or hidden, and for everyone else in the process, the answer
//! is Windows' own. Nothing takes the focus, and the game's input goes by Windows.
//!
//! The driver may have a newer `sl.common` of its own loaded in place of the one beside the game, under a name that is
//! only a number (`...\NGX\models\sl_common_override_0\versions\...\1B0_E658700.dll`): it goes by its folder.
//!
//! `LARP_FG_UNFOCUSED=0`: as Streamline does by itself.
//!
//! Adapted from Mandy (OreoFR, GPL-3.0-or-later, commit 5b6719e2d).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed, Ordering::SeqCst};

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, IsIconic, IsWindowVisible};
use windows::core::w;
use windows_sys::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::System::Memory::{PAGE_READWRITE, VirtualProtect};
use windows_sys::Win32::System::ProcessStatus::EnumProcessModules;
use windows_sys::Win32::System::Threading::GetCurrentProcess;

const SWITCH: &str = "LARP_FG_UNFOCUSED";

/// The window frame generation presents into; 0 while it does not.
static SHOWN_IN: AtomicUsize = AtomicUsize::new(0);

fn wanted(value: Option<&str>) -> bool {
    !value.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"))
}

fn asked() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| wanted(std::env::var(SWITCH).ok().as_deref()))
}

/// Frame generation presents into `hwnd` (`on`), or no longer does.
pub(crate) fn presents(hwnd: usize, on: bool) {
    SHOWN_IN.store(if on { hwnd } else { 0 }, Relaxed);
}

/// The window Streamline is told of: the game's while it can be seen (`seen`), else the one with the focus.
fn told(shown_in: usize, seen: impl Fn(HWND) -> bool, foreground: HWND) -> HWND {
    let ours = HWND(shown_in as *mut _);
    if shown_in != 0 && foreground != ours && seen(ours) { ours } else { foreground }
}

unsafe extern "system" fn foreground_window() -> HWND {
    // SAFETY: plain queries; a window that is gone is neither visible nor minimized.
    unsafe { told(SHOWN_IN.load(Relaxed), |h| IsWindowVisible(h).as_bool() && !IsIconic(h).as_bool(), GetForegroundWindow()) }
}

/// The slot of the import address table of the module at `base` that holds `function`.
///
/// # Safety
/// `base` is a loaded PE32+ image.
unsafe fn slot_of(base: usize, function: usize) -> Option<*mut usize> {
    // SAFETY: the headers of a loaded image, and the table they give the place and size of (data directory 12).
    unsafe {
        let headers = base + ((base + 0x3c) as *const u32).read_unaligned() as usize;
        let directory = (headers + 24 + 112 + 12 * 8) as *const u32;
        let (at, size) = (directory.read_unaligned() as usize, directory.add(1).read_unaligned() as usize);
        if at == 0 {
            return None;
        }
        (0..size / size_of::<usize>()).map(|i| ((base + at) as *mut usize).add(i)).find(|slot| slot.read() == function)
    }
}

/// Whether the module loaded from `path` is Streamline's `sl.common`, the game's copy or the driver's.
fn is_common(path: &str) -> bool {
    let path = path.to_ascii_lowercase().replace('/', "\\");
    let mut parts = path.rsplit('\\');
    let file = parts.next().unwrap_or_default();
    file == "sl.common.dll" || (file.ends_with(".dll") && parts.any(|folder| folder.starts_with("sl_common_")))
}

/// The bases and paths of the modules of this process.
fn modules() -> Vec<(usize, String)> {
    let mut found = vec![std::ptr::null_mut(); 1024];
    let mut needed = 0;
    // SAFETY: `found` holds the bytes named; this process's own handle.
    let listed = unsafe {
        EnumProcessModules(GetCurrentProcess(), found.as_mut_ptr(), (found.len() * size_of::<usize>()) as u32, &mut needed)
    };
    if listed == 0 {
        return Vec::new();
    }
    found.truncate(needed as usize / size_of::<usize>());
    let path_of = |module| {
        let mut path = [0u16; 1024];
        // SAFETY: a module just listed, and a buffer of the length named.
        let len = unsafe { GetModuleFileNameW(module, path.as_mut_ptr(), path.len() as u32) } as usize;
        String::from_utf16_lossy(&path[..len.min(path.len())])
    };
    found.into_iter().map(|module| (module as usize, path_of(module))).collect()
}

/// Points the import of `GetForegroundWindow` of the module at `base` at ours. False where it has none that is Windows'
/// own.
///
/// # Safety
/// `base` is a loaded PE32+ image that stays loaded.
unsafe fn answer_in(base: usize) -> bool {
    // SAFETY: the caller's word. The slot is aligned and mapped, writable until its page is protected again.
    unsafe {
        let user32 = GetModuleHandleW(w!("user32.dll").0);
        if user32.is_null() {
            return false;
        }
        let Some(windows) = GetProcAddress(user32, c"GetForegroundWindow".as_ptr().cast()) else { return false };
        let windows = windows as usize;
        let Some(slot) = slot_of(base, windows) else { return false };
        let mut before = 0;
        if VirtualProtect(slot.cast(), size_of::<usize>(), PAGE_READWRITE, &mut before) == 0 {
            return false;
        }
        let ours = foreground_window as *const () as usize;
        let done = AtomicUsize::from_ptr(slot).compare_exchange(windows, ours, SeqCst, SeqCst).is_ok();
        VirtualProtect(slot.cast(), size_of::<usize>(), before, &mut before);
        done
    }
}

/// Once Streamline has started, its plugins loaded.
pub(super) fn install() {
    if !asked() {
        return;
    }
    let mut done = false;
    for (base, path) in modules().into_iter().filter(|(_, path)| is_common(path)) {
        // SAFETY: a module of this process; Streamline keeps its plugins loaded.
        let answered = unsafe { answer_in(base) };
        tracing::info!(answered, path, "Streamline: the plugin that asks which window has the focus");
        done |= answered;
    }
    if done {
        tracing::info!("Streamline: DLSS frame generation goes on beside another active window ({SWITCH}=0: only with the focus)");
    } else {
        tracing::info!("Streamline: its question about the focus was not found; DLSS frame generation needs the focus");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_off_word_turns_it_off() {
        assert!(wanted(None) && wanted(Some("1")) && wanted(Some("")));
        assert!(!wanted(Some("0")) && !wanted(Some(" OFF ")));
    }

    #[test]
    fn streamline_is_told_of_the_game_s_window_only_while_it_can_be_seen() {
        let (ours, other) = (HWND(8 as *mut _), HWND(16 as *mut _));
        assert_eq!(told(8, |_| true, other), ours);
        assert_eq!(told(8, |_| true, HWND::default()), ours);
        assert_eq!(told(8, |_| true, ours), ours);
        // Minimized or hidden, or frame generation off: Windows' answer.
        assert_eq!(told(8, |_| false, other), other);
        assert_eq!(told(0, |_| true, other), other);
    }

    #[test]
    fn an_import_that_is_not_there_is_left() {
        // SAFETY: this test's own executable.
        let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
        assert_eq!(unsafe { slot_of(base, 1) }, None);
    }

    #[test]
    fn the_driver_s_copy_goes_by_its_folder() {
        assert!(is_common(r"G:\Jogo\bin\streamline/sl.common.dll"));
        assert!(is_common(r"C:\ProgramData\NVIDIA/NGX/models/sl_common_override_0\versions\134672\files\1B0_E658700.dll"));
        assert!(!is_common(r"C:\ProgramData\NVIDIA\NGX\models\sl_pcl_override_0\versions\134672\files\1B0_E658700.dll"));
        assert!(!is_common(r"C:\sl_common_0\notes.txt"));
    }

    #[test]
    fn this_process_s_modules_are_listed_with_their_paths() {
        let found = modules();
        assert!(found.iter().any(|(base, path)| *base != 0 && path.to_ascii_lowercase().ends_with("user32.dll")));
    }
}
