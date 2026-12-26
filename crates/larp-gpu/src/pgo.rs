//! The instrumented build's profile (`--cfg pgo_gen` with
//! `-Cprofile-generate`; `scripts/compilar-pgo.ps1`). Nothing in any other
//! build: a `--cfg`, not a feature, since a feature changes the names of a
//! crate's functions and the final build then finds no profile for them.
//!
//! The counters go back to zero once, at the second report line in a row with
//! the world drawn and no pipeline waited for, so that the start, the
//! shaders' preparation and the loading weigh nothing. They are written every
//! 30 s, as the game is often ended by force.
//!
//! Adapted from Mandy (GPL-3.0-or-later).
#![allow(unexpected_cfgs)]

#[cfg(any(pgo_gen, test))]
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

#[cfg(any(pgo_gen, test))]
struct Gate {
    steady: AtomicU32,
    done: AtomicBool,
}

#[cfg(any(pgo_gen, test))]
impl Gate {
    const fn new() -> Self {
        Self { steady: AtomicU32::new(0), done: AtomicBool::new(false) }
    }

    /// True once: 500 draws a frame or more, none dropped, four pipelines
    /// being made at most, two reports in a row.
    fn opens(&self, draws: f64, dropped: f64, making: u64) -> bool {
        if self.done.load(Ordering::Relaxed) {
            return false;
        }
        if draws >= 500.0 && dropped < 1.0 && making <= 4 {
            self.steady.fetch_add(1, Ordering::Relaxed) + 1 >= 2 && !self.done.swap(true, Ordering::SeqCst)
        } else {
            self.steady.store(0, Ordering::Relaxed);
            false
        }
    }
}

/// With each report line.
#[cfg_attr(not(pgo_gen), allow(unused_variables))]
pub(crate) fn report(draws: f64, dropped: f64, making: u64) {
    #[cfg(pgo_gen)]
    {
        unsafe extern "C" {
            fn __llvm_profile_reset_counters();
        }
        static GATE: Gate = Gate::new();
        if GATE.opens(draws, dropped, making) {
            // SAFETY: provided by the profile runtime that `-Cprofile-generate` links.
            unsafe { __llvm_profile_reset_counters() };
            tracing::info!(draws, "pgo: the game is played, the profile counters start from zero");
        }
    }
}

/// Writes the counters from now on.
pub fn start() {
    #[cfg(pgo_gen)]
    {
        unsafe extern "C" {
            fn __llvm_profile_get_filename() -> *const std::ffi::c_char;
            fn __llvm_profile_write_file() -> i32;
        }
        let _ = std::thread::Builder::new().name("larp-pgo".into()).spawn(|| loop {
            std::thread::sleep(std::time::Duration::from_secs(30));
            // SAFETY: provided by the profile runtime; the name is a C string
            // it leaves to the caller (a few bytes each time, never freed).
            let name = unsafe { __llvm_profile_get_filename() };
            // SAFETY: as above.
            let file = (!name.is_null()).then(|| unsafe { std::ffi::CStr::from_ptr(name) }.to_string_lossy().into_owned());
            // The runtime appends to the file it wrote before, and merging
            // adds every copy up: only the last state is kept. The one before
            // stays as `.previous` for a game stopped while writing.
            if let Some(file) = &file {
                let _ = std::fs::rename(file, format!("{file}.previous"));
            }
            // SAFETY: as above.
            let written = unsafe { __llvm_profile_write_file() };
            tracing::info!(written, file, "pgo: profile counters written");
        });
    }
}

#[cfg(test)]
mod tests {
    use super::Gate;

    #[test]
    fn it_opens_once_at_the_second_steady_report() {
        let gate = Gate::new();
        assert!(!gate.opens(5000.0, 0.0, 0));
        assert!(!gate.opens(5000.0, 3.0, 0), "draws dropped: from the start again");
        assert!(!gate.opens(5000.0, 0.0, 4));
        assert!(gate.opens(5000.0, 0.0, 0));
        assert!(!gate.opens(5000.0, 0.0, 0), "once");
    }

    #[test]
    fn menus_and_pipelines_being_made_do_not_count() {
        let gate = Gate::new();
        for _ in 0..5 {
            assert!(!gate.opens(11.0, 0.0, 0) && !gate.opens(6000.0, 0.0, 5));
        }
    }
}
