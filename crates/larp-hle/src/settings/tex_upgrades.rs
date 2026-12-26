//! The title's cap on finer texture levels in one frame, raised while the card has room for them.
//!
//! The title asks for 5 a frame at most, which leaves large cards on coarse levels for long. On a card
//! with room the cap is 10, and the title's own again as soon as memory narrows or is short. A value the
//! player gave always wins, and `LARP_TITLE_TEX_UPGRADES=1` keeps the title's.
//!
//! After Tequila v0.7.0 and larp-more-better v0.8.1 (GPL-3.0-or-later). Tequila goes on to 20, with a
//! limit of bytes a frame that is not here: 10 is as far as this goes without one.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

pub(super) const KEY: &str = "max_tex_upgrades_per_frame";

const RAISED_TO: f64 = 10.0;
/// Cards that may use less than this keep the title's cap: a 12 GB card has a target of about 10.6 GiB.
const LEAST_TARGET: u64 = 10 << 30;
/// How much of the target (%) may be used while raised, and for it to be raised again.
const LEAVE_AT: u64 = 80;
const ENTER_AT: u64 = 76;

static RAISED: AtomicBool = AtomicBool::new(false);
/// Whether it was raised once: only then may our value be found back in the title's settings.
static EVER: AtomicBool = AtomicBool::new(false);

/// Whether the cap is raised next, on a card that holds `used` of `target` bytes.
fn roomy(was: bool, room: Option<larp_gpu::cardmem::CardRoom>) -> bool {
    room.is_some_and(|r| {
        let most = if was { LEAVE_AT } else { ENTER_AT };
        !r.short && r.target >= LEAST_TARGET && r.used.saturating_mul(100) < r.target.saturating_mul(most)
    })
}

fn keeps_title() -> bool {
    static KEEPS: OnceLock<bool> = OnceLock::new();
    *KEEPS.get_or_init(|| std::env::var("LARP_TITLE_TEX_UPGRADES").is_ok_and(|v| v.trim() == "1"))
}

/// Once a frame: whether it moved, so that the title has to be given its cap again.
pub(super) fn turns() -> bool {
    if keeps_title() {
        return false;
    }
    let (was, room) = (RAISED.load(Ordering::Relaxed), larp_gpu::cardmem::card_room());
    let now = roomy(was, room);
    if now == was {
        return false;
    }
    RAISED.store(now, Ordering::Relaxed);
    EVER.fetch_or(now, Ordering::Relaxed);
    tracing::info!(
        raised = now,
        used_mib = room.map_or(0, |r| r.used >> 20),
        target_mib = room.map_or(0, |r| r.target >> 20),
        "settings: max_tex_upgrades_per_frame follows the card's memory (LARP_TITLE_TEX_UPGRADES=1 keeps the title's)"
    );
    true
}

/// The cap in place of the title's own, while raised. `written`: the player's.
pub(super) fn floor(key: &str, written: Option<f64>, title: Option<f64>) -> Option<f64> {
    raised(key, written, title, RAISED.load(Ordering::Relaxed))
}

fn raised(key: &str, written: Option<f64>, title: Option<f64>, on: bool) -> Option<f64> {
    (key == KEY && on && written.is_none() && title.is_some_and(|t| t < RAISED_TO)).then_some(RAISED_TO)
}

/// Whether the value found in the title's settings is ours, not one the title chose.
pub(super) fn ours(key: &str, found: f64, title: Option<f64>) -> bool {
    EVER.load(Ordering::Relaxed) && is_ours(key, found, title)
}

fn is_ours(key: &str, found: f64, title: Option<f64>) -> bool {
    key == KEY && found == RAISED_TO && title.is_some_and(|t| t < found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use larp_gpu::cardmem::CardRoom;

    fn room(used: u64, target: u64) -> Option<CardRoom> {
        Some(CardRoom { used: used << 30, target: target << 30, short: false, over: false })
    }

    #[test]
    fn raised_with_room_and_let_go_as_it_narrows() {
        assert!(roomy(false, room(8, 14)));
        // 78%: kept if raised, not raised anew.
        let narrow = Some(CardRoom { used: 78 << 27, target: 100 << 27, short: false, over: false });
        assert!(roomy(true, narrow) && !roomy(false, narrow));
        assert!(!roomy(true, room(12, 14)));
        assert!(!roomy(true, room(15, 14)));
    }

    #[test]
    fn small_short_or_unknown_cards_keep_the_titles() {
        assert!(!roomy(true, room(0, 9)));
        assert!(!roomy(true, None));
        assert!(!roomy(true, room(1, 14).map(|r| CardRoom { short: true, ..r })));
    }

    #[test]
    fn only_a_lower_cap_of_the_title_is_raised_and_the_players_wins() {
        assert_eq!(raised(KEY, None, Some(5.0), true), Some(10.0));
        assert_eq!(raised(KEY, None, Some(5.0), false), None);
        assert_eq!(raised(KEY, Some(5.0), Some(5.0), true), None);
        assert_eq!(raised(KEY, None, Some(20.0), true), None);
        assert_eq!(raised(KEY, None, None, true), None);
        assert_eq!(raised("lod_scale", None, Some(5.0), true), None);
    }

    #[test]
    fn ours_found_back_is_not_taken_for_the_titles_own() {
        assert!(is_ours(KEY, 10.0, Some(5.0)));
        assert!(!is_ours(KEY, 5.0, Some(5.0)) && !is_ours(KEY, 10.0, Some(10.0)) && !is_ours(KEY, 10.0, None));
        assert!(!is_ours("lod_scale", 10.0, Some(5.0)));
    }
}
