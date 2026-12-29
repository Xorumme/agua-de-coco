//! Faults of the title's own code put right, on the build they were found in.
//! Each file says where its fix comes from (all GPL-3.0-or-later). Every
//! place is compared with the bytes expected before anything is written: on
//! other bytes the title stays as it was, and the log says so.

mod constants_ring;
mod cull_area;
mod hair_tiles;
mod job_idle;
mod phone_exposure;

/// The build of the places here (Series X 1.0.2.1).
const BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

/// A place in the title's code: its RVA, what it is, and its bytes there.
#[derive(Debug, Clone, Copy)]
struct Site {
    at: usize,
    what: &'static str,
    bytes: &'static [u8],
}

/// The sites whose bytes are not the ones expected in the image of `size`
/// bytes at `base`, each as a line for the log.
///
/// # Safety
/// `base..base + size` is the mapped title image.
unsafe fn differing(base: usize, size: usize, sites: &[&Site]) -> Vec<String> {
    let mut bad = Vec::new();
    for site in sites {
        if site.at + site.bytes.len() > size {
            bad.push(format!("+{:#x} ({}): outside the image", site.at, site.what));
            continue;
        }
        // SAFETY: inside the mapped image (checked above).
        let got = unsafe { std::slice::from_raw_parts((base + site.at) as *const u8, site.bytes.len()) };
        if got != site.bytes {
            bad.push(format!("+{:#x} ({}): {got:02x?}", site.at, site.what));
        }
    }
    bad
}

/// The switch `name`: on unless it is `0`.
fn on(name: &str) -> bool {
    !std::env::var(name).is_ok_and(|value| value.trim() == "0")
}

/// # Safety
/// The image of `size` bytes at `base` is the mapped title whose original
/// hash is `hash`, it stays mapped, and no title thread runs yet.
pub unsafe fn install(hash: &str, base: usize, size: usize) {
    if hash != BUILD {
        return;
    }
    // SAFETY (each): the caller's promise.
    unsafe {
        constants_ring::install(base, size);
        job_idle::install(base, size);
        cull_area::install(base, size);
        phone_exposure::install(base, size);
        hair_tiles::install(base, size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_differing_site_is_reported() {
        let image = [0x11u8, 0x22, 0x33, 0x44];
        let same = Site { at: 1, what: "same", bytes: &[0x22, 0x33] };
        let other = Site { at: 2, what: "other", bytes: &[0x00] };
        let outside = Site { at: 3, what: "outside", bytes: &[0x44, 0x55] };
        // SAFETY: a buffer of ours standing for the image.
        let bad = unsafe { differing(image.as_ptr() as usize, image.len(), &[&same, &other, &outside]) };
        assert_eq!(bad.len(), 2);
        assert!(bad[0].contains("other") && bad[1].contains("outside"));
    }
}
