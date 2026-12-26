// Adapted from VODKA v0.8.0 / larp-more-better v0.7.0, GPL-3.0-or-later (862f596).
//! Offline achievements: what the title reports is kept beside its saves, and
//! an unlock shows a card with a chime.
//!
//! The title's own XSAPI layer posts its progress. `xuser.rs::token_async`
//! sees that request on its way to `FAILED_TO_GET_TOKEN` and passes the body
//! here, read-only. No guest memory or import is patched, so achievement mods
//! keep working; while a known one is loaded only it shows notices.
//!
//! Settings: `achievements` (off, silent, on) and `achievement_volume`.
//! LARP_ACHIEVEMENT_PROGRESS=1 adds silent cards at 25%, 50% and 75%.

use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};

const OFF: u8 = 0;
const SILENT: u8 = 1;
const ON: u8 = 2;
static MODE: AtomicU8 = AtomicU8::new(ON);
const UNSET: u32 = u32::MAX;
const DEFAULT_VOLUME: u32 = 60;
static VOLUME: AtomicU32 = AtomicU32::new(UNSET);

/// Checked before touching any guest request data or starting the worker.
pub(super) fn enabled() -> bool {
    MODE.load(Ordering::Relaxed) != OFF
}

/// The `achievements` setting: 0 off, 1 recorded without notices, 2 on.
pub(crate) fn set_mode(value: Option<f64>) {
    MODE.store(value.map_or(ON, |v| (v as u8).min(ON)), Ordering::Relaxed);
}

/// The `achievement_volume` setting. A change during play is heard at once.
pub(crate) fn set_volume(value: Option<f64>) {
    let percent = value.map_or(DEFAULT_VOLUME, |v| (v * 100.0).round().clamp(0.0, 100.0) as u32);
    let before = VOLUME.swap(percent, Ordering::Relaxed);
    if before != UNSET && before != percent && percent > 0 && enabled() && !cfg!(test) {
        worker::preview();
    }
}

fn volume() -> u8 {
    match VOLUME.load(Ordering::Relaxed) {
        UNSET => DEFAULT_VOLUME as u8,
        percent => percent as u8,
    }
}

/// Whether the launcher is in English (`LARP_LANGUAGE`). Without it, as when the
/// game starts by its `.bat`, notices are in Portuguese like F10.
fn english() -> bool {
    static ENGLISH: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    !cfg!(test) && *ENGLISH.get_or_init(|| std::env::var("LARP_LANGUAGE").is_ok_and(|v| is_english(&v)))
}

fn is_english(tag: &str) -> bool {
    let tag = tag.trim().to_ascii_lowercase();
    tag == "en" || tag.starts_with("en-")
}

fn say<'a>(en: &'a str, pt: &'a str) -> &'a str {
    if english() { en } else { pt }
}

mod catalog;
mod json;
mod sound;
mod worker;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use self::catalog::{BASE_COUNT, Catalog, CatalogEntry, PLATINUM_ID};
use crate::runtime::Title;
#[cfg(test)]
pub(super) use worker::worker_started;
pub(super) use worker::{observe, show_summary};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AchievementTier {
    Bronze,
    Silver,
    Gold,
    Platinum,
}

impl AchievementTier {
    fn name(self) -> &'static str {
        match self {
            Self::Bronze => "Bronze",
            Self::Silver => say("Silver", "Prata"),
            Self::Gold => say("Gold", "Ouro"),
            Self::Platinum => say("Platinum", "Platina"),
        }
    }

    const fn is_rare(self) -> bool {
        matches!(self, Self::Gold | Self::Platinum)
    }
}

#[derive(Clone, Copy, Debug)]
struct AchievementsConfig {
    toasts: bool,
    progress_toasts: bool,
}

impl AchievementsConfig {
    fn current(progress_toasts: bool) -> Self {
        Self { toasts: MODE.load(Ordering::Relaxed) == ON, progress_toasts }
    }

    fn should_show_live_toast(self, external_mod_active: bool) -> bool {
        self.toasts && !external_mod_active
    }
}

#[derive(Debug, PartialEq, Eq)]
struct AchievementNotice {
    id: u32,
    title: String,
    detail: String,
    heading: &'static str,
    badge: String,
    tier: AchievementTier,
    chime: bool,
}

impl AchievementNotice {
    fn unlock(meta: CatalogEntry) -> Self {
        Self {
            id: meta.id,
            title: meta.title,
            detail: meta.description,
            heading: if meta.tier == AchievementTier::Platinum {
                say("All achievements unlocked", "Todas as conquistas desbloqueadas")
            } else if meta.hidden {
                say("Secret achievement unlocked", "Conquista secreta desbloqueada")
            } else {
                say("Achievement unlocked", "Conquista desbloqueada")
            },
            badge: if meta.gamerscore > 0 {
                format!("{} · {}G", meta.tier.name(), meta.gamerscore)
            } else {
                meta.tier.name().to_owned()
            },
            tier: meta.tier,
            chime: true,
        }
    }

    fn progress(meta: CatalogEntry, percent: u8) -> Self {
        Self {
            id: meta.id,
            detail: if meta.hidden { String::new() } else { meta.description },
            title: if meta.hidden {
                say("Secret achievement", "Conquista secreta").into()
            } else {
                meta.title
            },
            heading: say("Achievement progress", "Progresso da conquista"),
            badge: format!("{percent}%"),
            tier: meta.tier,
            chime: false,
        }
    }
}

/// Hard upper bound on inspected HTTP request bodies from `token_async`.
pub(super) const MAX_PAYLOAD_BYTES: usize = 64 * 1024;
/// Maximum accepted numeric achievement ID (`1..=4096`).
const MAX_ACHIEVEMENT_ID: u32 = 4096;
/// The first reports of a save played before this existed are recorded without
/// notices for this long, instead of one card for each old achievement.
const QUIET_IMPORT_WINDOW: Duration = Duration::from_secs(30);
/// A save that reports no more than this many in the window was not catching
/// up: they were earned just now, and are shown when it ends.
const EARNED_IN_WINDOW: usize = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct AchievementEntry {
    percent: u8,
    unlocked_at: Option<u64>,
    imported: bool,
}

#[derive(Default)]
struct UpdateOutcome {
    dirty: bool,
    notices: Vec<AchievementNotice>,
}

/// Fast URL gate for `https://achievements.xboxlive.com/users/<user>/achievements/<scid>/update`.
///
/// Accepts case-insensitive scheme and host plus optional `:443`, and rejects
/// query strings, fragments, empty segments, or unexpected paths.
pub(super) fn is_achievements_update_url(url: &str) -> bool {
    if url.len() < 50 || url.contains('?') || url.contains('#') {
        return false;
    }
    let Some(rest) = strip_ascii_prefix(url, "https://") else {
        return false;
    };
    let Some((authority, path)) = rest.split_once('/') else {
        return false;
    };
    if !(authority.eq_ignore_ascii_case("achievements.xboxlive.com")
        || authority.eq_ignore_ascii_case("achievements.xboxlive.com:443"))
    {
        return false;
    }
    let mut parts = path.split('/');
    let Some("users") = parts.next() else {
        return false;
    };
    let Some(user) = parts.next() else {
        return false;
    };
    let Some("achievements") = parts.next() else {
        return false;
    };
    let Some(scid) = parts.next() else {
        return false;
    };
    let Some("update") = parts.next() else {
        return false;
    };
    if parts.next().is_some() {
        return false;
    }
    valid_path_segment(user) && valid_path_segment(scid)
}

fn strip_ascii_prefix<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let head = s.get(..prefix.len())?;
    if head.eq_ignore_ascii_case(prefix) {
        s.get(prefix.len()..)
    } else {
        None
    }
}

fn valid_path_segment(seg: &str) -> bool {
    !seg.is_empty()
        && seg != "."
        && seg != ".."
        && seg
            .bytes()
            .all(|b| b.is_ascii_graphic() && b != b'\\' && b != b'?')
}

/// Parses an XSAPI `progressUpdate` JSON payload using a strict RFC 8259 parser.
///
/// Expects `{"action":"progressUpdate",...,"achievements":[{"id":"<N>","percentComplete":<P>}]}`.
/// Accepts string or numeric IDs, ignores IDs `0` or `> 4096`, and clamps percent to `0..=100`.
fn parse_progress_update(body: &[u8]) -> Option<Vec<(u32, u8)>> {
    if body.is_empty() || body.len() > MAX_PAYLOAD_BYTES {
        return None;
    }
    let text = std::str::from_utf8(body).ok()?;
    let root = json::parse(text).ok()?;
    let obj = root.as_object()?;
    let action = obj.get("action")?.as_str()?;
    if action != "progressUpdate" {
        return None;
    }
    let list = obj.get("achievements")?.as_array()?;
    let mut out = Vec::with_capacity(list.len());
    for item in list {
        let Some(entry) = item.as_object() else {
            continue;
        };
        let Some(id) = entry.get("id").and_then(parse_achievement_id) else {
            continue;
        };
        if id == 0 || id > MAX_ACHIEVEMENT_ID {
            continue;
        }
        let Some(pct) = entry.get("percentComplete").and_then(parse_percent) else {
            continue;
        };
        out.push((id, pct));
    }
    Some(out)
}

fn parse_achievement_id(val: &json::Value) -> Option<u32> {
    match val {
        json::Value::Str(s) => {
            if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            s.parse::<u32>().ok()
        }
        json::Value::Int(i) if *i >= 0 => u32::try_from(*i).ok(),
        json::Value::Float(f) if f.is_finite() && *f >= 0.0 && f.fract() == 0.0 => {
            (*f <= u32::MAX as f64).then_some(*f as u32)
        }
        _ => None,
    }
}

fn parse_percent(val: &json::Value) -> Option<u8> {
    match val {
        json::Value::Int(i) => Some((*i).clamp(0, 100) as u8),
        json::Value::Float(f) if f.is_finite() => {
            if *f <= 0.0 {
                Some(0)
            } else if *f >= 100.0 {
                Some(100)
            } else {
                // Floor below 100.0 so 99.6 never unlocks prematurely.
                Some(f.floor() as u8)
            }
        }
        _ => None,
    }
}

/// Parses LarpCity-compatible `achievements.txt` (`<id>\t<percent>` per line).
fn parse_achievements_txt(text: &str) -> BTreeMap<u32, u8> {
    let mut out = BTreeMap::new();
    for raw in text.lines() {
        let line = raw.trim_start_matches('\u{feff}').trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(id_str) = parts.next() else { continue };
        let Some(pct_str) = parts.next() else {
            continue;
        };
        let Ok(id) = id_str.parse::<u32>() else {
            continue;
        };
        let Ok(pct) = pct_str.parse::<u32>() else {
            continue;
        };
        if id == 0 || id > MAX_ACHIEVEMENT_ID {
            continue;
        }
        let clamped = pct.min(100) as u8;
        out.entry(id)
            .and_modify(|prev: &mut u8| {
                if clamped > *prev {
                    *prev = clamped;
                }
            })
            .or_insert(clamped);
    }
    out
}

/// Per-title achievement state, quiet-import state machine, and serializer.
#[derive(Clone, Debug)]
struct AchievementStore {
    title_id: u32,
    seeded_quiet_import: bool,
    quiet_window_started: Option<Instant>,
    quiet_unlocks: Vec<(u32, u64)>,
    json_path: Option<PathBuf>,
    catalog: Catalog,
    entries: BTreeMap<u32, AchievementEntry>,
}

impl AchievementStore {
    fn new(title_id: u32, json_path: Option<PathBuf>, catalog: Catalog) -> Self {
        Self {
            title_id,
            seeded_quiet_import: false,
            quiet_window_started: None,
            quiet_unlocks: Vec::new(),
            json_path,
            catalog,
            entries: BTreeMap::new(),
        }
    }

    /// Loads `<data>/<title_id>/achievements.json` or falls back to sibling `achievements.txt`.
    fn load_for_title(title: &Title) -> Self {
        let json_path = (!title.storage.as_os_str().is_empty())
            .then(|| title.storage.with_file_name("achievements.json"));
        let tsv_path = json_path
            .as_ref()
            .map(|p| p.with_file_name("achievements-catalog.tsv"));
        let catalog = Catalog::for_title(title.id, tsv_path.as_deref());
        let mut store = Self::new(title.id, json_path.clone(), catalog);

        let Some(path) = json_path else {
            return store;
        };

        match std::fs::read(&path) {
            Ok(bytes) => {
                if std::str::from_utf8(&bytes)
                    .ok()
                    .is_some_and(|text| store.load_json_str(text))
                {
                    return store;
                }
                let backup = backup_corrupt_json(&path);
                if backup.is_none() {
                    store.json_path = None;
                }
                tracing::warn!(
                    path = %path.display(),
                    backup = ?backup.as_ref().map(|p| p.display().to_string()),
                    "achievements: could not parse achievements.json; starting clean"
                );
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let txt_path = path.with_file_name("achievements.txt");
                if let Ok(text) = std::fs::read_to_string(&txt_path) {
                    let imported = parse_achievements_txt(&text);
                    if !imported.is_empty() {
                        let count = imported.len();
                        for (id, percent) in imported {
                            store.entries.insert(
                                id,
                                AchievementEntry {
                                    percent,
                                    unlocked_at: None,
                                    imported: true,
                                },
                            );
                        }
                        store.check_platinum_quiet();
                        tracing::info!(
                            path = %txt_path.display(),
                            count,
                            "achievements: silently imported existing achievements.txt"
                        );
                    }
                }
            }
            Err(e) => {
                // Never overwrite a store that was unreadable at startup.
                store.json_path = None;
                tracing::warn!(
                    path = %path.display(),
                    error = %e,
                    "achievements: could not read achievements.json; starting clean"
                );
            }
        }

        store
    }

    /// Parses schema v1 `achievements.json` into `self`.
    fn load_json_str(&mut self, text: &str) -> bool {
        let Ok(root) = json::parse(text) else {
            return false;
        };
        let Some(obj) = root.as_object() else {
            return false;
        };
        if obj.get("schema").and_then(json::Value::as_i64) != Some(1) {
            return false;
        }
        let Some(entries_obj) = obj.get("entries").and_then(json::Value::as_object) else {
            return false;
        };
        self.seeded_quiet_import = obj
            .get("seeded_quiet_import")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        self.entries.clear();
        for (k, v) in entries_obj {
            let Ok(id) = k.parse::<u32>() else { continue };
            if id == 0 || id > MAX_ACHIEVEMENT_ID {
                continue;
            }
            let Some(eobj) = v.as_object() else { continue };
            let Some(pct) = eobj.get("percent").and_then(parse_percent) else {
                continue;
            };
            let unlocked_at = eobj
                .get("unlocked_at")
                .and_then(|u| u.as_i64())
                .and_then(|u| u64::try_from(u).ok());
            let imported = eobj
                .get("imported")
                .and_then(|b| b.as_bool())
                .unwrap_or(false);
            self.entries.insert(
                id,
                AchievementEntry {
                    percent: pct,
                    unlocked_at,
                    imported,
                },
            );
        }
        true
    }

    /// Applies monotonic progress updates through the quiet-import state machine.
    fn apply_updates(
        &mut self,
        updates: &[(u32, u8)],
        now: Instant,
        unix_now: u64,
        cfg: &AchievementsConfig,
        external_mod_active: bool,
    ) -> UpdateOutcome {
        let mut outcome = UpdateOutcome::default();
        if updates.is_empty() {
            return outcome;
        }

        if !self.seeded_quiet_import {
            self.quiet_window_started.get_or_insert(now);
            if self.maybe_finish_quiet_window(now) {
                outcome.dirty = true;
                outcome.notices = self.earned_in_window(cfg, external_mod_active);
            }
        }

        let quiet = !self.seeded_quiet_import;
        let allow_toast = !quiet && cfg.should_show_live_toast(external_mod_active);
        let mut unlocked_any_base = false;

        for &(id, raw_pct) in updates {
            if id == 0 || id > MAX_ACHIEVEMENT_ID {
                continue;
            }
            let new_pct = raw_pct.min(100);
            let old = self.entries.get(&id).copied().unwrap_or_default();
            if new_pct <= old.percent {
                continue;
            }
            let unlocked_now = old.percent < 100 && new_pct == 100;
            let entry = if quiet {
                AchievementEntry {
                    percent: new_pct,
                    unlocked_at: old.unlocked_at,
                    imported: true,
                }
            } else if unlocked_now {
                AchievementEntry {
                    percent: 100,
                    unlocked_at: Some(unix_now),
                    imported: false,
                }
            } else {
                AchievementEntry {
                    percent: new_pct,
                    unlocked_at: old.unlocked_at,
                    imported: old.imported,
                }
            };
            self.entries.insert(id, entry);
            outcome.dirty = true;

            if quiet && unlocked_now {
                self.quiet_unlocks.push((id, unix_now));
            }

            if unlocked_now && (1..=BASE_COUNT).contains(&id) {
                unlocked_any_base = true;
            }

            if allow_toast {
                if unlocked_now {
                    outcome
                        .notices
                        .push(AchievementNotice::unlock(self.catalog.resolve(id)));
                } else if cfg.progress_toasts && crossed_progress_milestone(old.percent, new_pct) {
                    outcome.notices.push(AchievementNotice::progress(
                        self.catalog.resolve(id),
                        new_pct,
                    ));
                }
            }
        }

        if unlocked_any_base && self.all_base_unlocked() && self.percent_of(PLATINUM_ID) < 100 {
            self.entries.insert(
                PLATINUM_ID,
                AchievementEntry {
                    percent: 100,
                    unlocked_at: if quiet { None } else { Some(unix_now) },
                    imported: quiet,
                },
            );
            outcome.dirty = true;
            if allow_toast {
                outcome
                    .notices
                    .push(AchievementNotice::unlock(self.catalog.resolve(PLATINUM_ID)));
            }
        }

        outcome
    }

    /// The notices held back by a window that closed with nothing to import.
    fn earned_in_window(&mut self, cfg: &AchievementsConfig, external_mod_active: bool) -> Vec<AchievementNotice> {
        let held = std::mem::take(&mut self.quiet_unlocks);
        if held.len() > EARNED_IN_WINDOW {
            return Vec::new();
        }
        for &(id, at) in &held {
            if let Some(entry) = self.entries.get_mut(&id) {
                entry.unlocked_at = Some(at);
                entry.imported = false;
            }
        }
        if !cfg.should_show_live_toast(external_mod_active) {
            return Vec::new();
        }
        held.iter().map(|&(id, _)| AchievementNotice::unlock(self.catalog.resolve(id))).collect()
    }

    /// Flips `seeded_quiet_import` to `true` once the window has passed since the first burst.
    /// Returns `true` when state transitioned and should be persisted.
    fn maybe_finish_quiet_window(&mut self, now: Instant) -> bool {
        if self.seeded_quiet_import {
            return false;
        }
        let Some(started) = self.quiet_window_started else {
            return false;
        };
        if now.duration_since(started) >= QUIET_IMPORT_WINDOW {
            self.seeded_quiet_import = true;
            return true;
        }
        false
    }

    fn check_platinum_quiet(&mut self) {
        if self.catalog.has_platinum
            && self.all_base_unlocked()
            && self.percent_of(PLATINUM_ID) < 100
        {
            self.entries.insert(
                PLATINUM_ID,
                AchievementEntry {
                    percent: 100,
                    unlocked_at: None,
                    imported: true,
                },
            );
        }
    }

    fn all_base_unlocked(&self) -> bool {
        self.catalog.has_platinum && (1..=BASE_COUNT).all(|id| self.percent_of(id) >= 100)
    }

    fn percent_of(&self, id: u32) -> u8 {
        self.entries.get(&id).map_or(0, |e| e.percent)
    }

    /// Serializes Schema v1 `achievements.json` deterministically.
    fn serialize_json(&self) -> String {
        let mut out = String::with_capacity(256 + self.entries.len() * 72);
        out.push_str("{\n");
        out.push_str("  \"schema\": 1,\n");
        out.push_str(&format!("  \"title_id\": \"{:08X}\",\n", self.title_id));
        out.push_str(&format!(
            "  \"seeded_quiet_import\": {},\n",
            if self.seeded_quiet_import {
                "true"
            } else {
                "false"
            }
        ));
        if self.entries.is_empty() {
            out.push_str("  \"entries\": {}\n");
        } else {
            out.push_str("  \"entries\": {\n");
            let total = self.entries.len();
            for (idx, (id, entry)) in self.entries.iter().enumerate() {
                let unlocked_str = match entry.unlocked_at {
                    Some(ts) => ts.to_string(),
                    None => "null".to_owned(),
                };
                let comma = if idx + 1 < total { "," } else { "" };
                out.push_str(&format!(
                    "    \"{id}\": {{ \"percent\": {}, \"unlocked_at\": {unlocked_str}, \"imported\": {} }}{comma}\n",
                    entry.percent.min(100),
                    if entry.imported { "true" } else { "false" }
                ));
            }
            out.push_str("  }\n");
        }
        out.push_str("}\n");
        out
    }

    /// XGameUi requests a compact snapshot of this title's offline progress.
    fn summary(&self) -> AchievementNotice {
        let mut unlocked = 0;
        let mut earned = 0;
        let mut total = self.catalog.base_total_count() as usize;
        for (&id, entry) in &self.entries {
            if id == PLATINUM_ID || (self.catalog.has_platinum && id > BASE_COUNT) {
                continue;
            }
            if self.catalog.get(id).is_none() {
                total += 1;
            }
            if entry.percent == 100 {
                unlocked += 1;
                earned += self.catalog.get(id).map_or(0, |m| u32::from(m.gamerscore));
            }
        }
        AchievementNotice {
            id: 0,
            title: if total == 0 {
                "Nenhuma conquista registrada".to_owned()
            } else {
                format!("{unlocked} de {total} desbloqueadas")
            },
            detail: String::new(),
            heading: "Suas conquistas",
            badge: format!("{earned}G"),
            tier: AchievementTier::Silver,
            chime: false,
        }
    }
}

fn crossed_progress_milestone(old_pct: u8, new_pct: u8) -> bool {
    new_pct < 100 && (new_pct / 25) > (old_pct / 25)
}

fn current_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn backup_corrupt_json(path: &Path) -> Option<PathBuf> {
    let ts = current_unix_secs();
    let parent = path.parent()?;
    let base_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("achievements.json");
    let mut candidate = parent.join(format!("{base_name}.corrupt-{ts}"));
    let mut suffix = 1u32;
    while candidate.exists() && suffix < 1000 {
        candidate = parent.join(format!("{base_name}.corrupt-{ts}-{suffix}"));
        suffix += 1;
    }
    if candidate.exists() {
        return None;
    }
    if std::fs::rename(path, &candidate).is_ok() {
        return Some(candidate);
    }
    if std::fs::copy(path, &candidate).is_ok() {
        return Some(candidate);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHOW: AchievementsConfig = AchievementsConfig { toasts: true, progress_toasts: false };

    #[test]
    fn url_gate_accepts_valid_and_rejects_malformed_urls() {
        assert!(is_achievements_update_url(
            "https://achievements.xboxlive.com/users/xuid(2533274790395905)/achievements/00000000-0000-0000-0000-00007952987a/update"
        ));
        assert!(is_achievements_update_url(
            "HTTPS://ACHIEVEMENTS.XBOXLIVE.COM:443/users/xuid(1234)/achievements/scid-1/update"
        ));
        // Reject HTTP, wrong host, query, fragment, wrong path, traversal.
        assert!(!is_achievements_update_url(
            "http://achievements.xboxlive.com/users/xuid(1234)/achievements/scid-1/update"
        ));
        assert!(!is_achievements_update_url(
            "https://achievements.xboxlive.com:8443/users/xuid(1234)/achievements/scid-1/update"
        ));
        assert!(!is_achievements_update_url(
            "https://achievements.xboxlive.com/users/xuid(1234)/achievements/scid-1/update?foo=1"
        ));
        assert!(!is_achievements_update_url(
            "https://achievements.xboxlive.com/users/xuid(1234)/achievements/scid-1/update#frag"
        ));
        assert!(!is_achievements_update_url(
            "https://achievements.xboxlive.com/users//achievements/scid-1/update"
        ));
        assert!(!is_achievements_update_url(
            "https://evil.example.com/users/xuid(1234)/achievements/scid-1/update"
        ));
    }

    #[test]
    fn strict_json_parser_handles_progress_updates_and_clamping() {
        let body = br#"{"action":"progressUpdate","serviceConfigId":"scid","titleId":2035456122,"achievements":[{"id":"1","percentComplete":100},{"id":14,"percentComplete":48.9},{"id":"0","percentComplete":100},{"id":"4097","percentComplete":100},{"id":"5","percentComplete":150},{"id":"6","percentComplete":-12},{"id":"7","percentComplete":99.8}]}"#;
        let parsed = parse_progress_update(body).expect("valid payload");
        assert_eq!(parsed, vec![(1, 100), (14, 48), (5, 100), (6, 0), (7, 99)]);

        // Reject wrong action, trailing garbage, leading zeros, unescaped control chars.
        assert!(parse_progress_update(br#"{"action":"other","achievements":[]}"#).is_none());
        assert!(
            parse_progress_update(br#"{"action":"progressUpdate","achievements":[]} trailing"#)
                .is_none()
        );
        assert!(
            parse_progress_update(
                br#"{"action":"progressUpdate","achievements":[{"id":01,"percentComplete":100}]}"#
            )
            .is_none()
        );
        assert!(
            parse_progress_update(b"{\"action\":\"progressUpdate\n\",\"achievements\":[]}")
                .is_none()
        );
    }

    #[test]
    fn milestones_are_opt_in_quiet_and_mask_locked_secrets() {
        let mut store = AchievementStore::new(0x7952_987a, None, Catalog::builtin_primary());
        store.seeded_quiet_import = true;
        let t = Instant::now();
        let mut cfg = SHOW;
        assert!(
            store
                .apply_updates(&[(1, 25)], t, 1, &cfg, false)
                .notices
                .is_empty()
        );
        cfg.progress_toasts = true;
        let half = store.apply_updates(&[(1, 50)], t, 1, &cfg, false);
        assert_eq!(half.notices[0].title, "Conquista secreta");
        assert_eq!(half.notices[0].badge, "50%");
        assert!(!half.notices[0].chime);
        assert!(
            store
                .apply_updates(&[(1, 73)], t, 1, &cfg, false)
                .notices
                .is_empty()
        );
        let unlocked = store.apply_updates(&[(1, 100)], t, 2, &cfg, false);
        assert_eq!(unlocked.notices[0].title, "Igualzinho ao Paraiso");
        assert!(unlocked.notices[0].chime);
        cfg.toasts = false;
        assert!(
            store
                .apply_updates(&[(2, 100)], t, 3, &cfg, false)
                .notices
                .is_empty()
        );
        assert_eq!(store.percent_of(2), 100);
    }

    #[test]
    fn quiet_import_monotonic_dedup_and_platinum_auto_unlock() {
        let mut store = AchievementStore::new(0x7952_987A, None, Catalog::builtin_primary());
        let cfg = SHOW;
        let t0 = Instant::now();

        // First boot burst: silently imported, zero toasts, zero chime.
        let r1 = store.apply_updates(&[(1, 100), (14, 40)], t0, 1_797_494_400, &cfg, false);
        assert!(r1.dirty);
        assert!(r1.notices.is_empty());

        assert!(!store.seeded_quiet_import);
        assert_eq!(
            store.entries[&1],
            AchievementEntry {
                percent: 100,
                unlocked_at: None,
                imported: true
            }
        );
        assert_eq!(
            store.entries[&14],
            AchievementEntry {
                percent: 40,
                unlocked_at: None,
                imported: true
            }
        );

        // Still inside the window -> still quiet.
        let r2 = store.apply_updates(
            &[(2, 100)],
            t0 + Duration::from_secs(20),
            1_797_494_430,
            &cfg,
            false,
        );
        assert!(r2.notices.is_empty());
        assert!(!store.seeded_quiet_import);

        // Monotonic guard: lower percent is ignored.
        let r_reg = store.apply_updates(
            &[(14, 20), (1, 100)],
            t0 + Duration::from_secs(25),
            1_797_494_435,
            &cfg,
            false,
        );
        assert!(!r_reg.dirty);
        assert_eq!(store.percent_of(14), 40);

        // Window closes, seeded_quiet_import flips true, fresh unlock produces toast + chime.
        let r3 = store.apply_updates(
            &[(3, 100)],
            t0 + Duration::from_secs(61),
            1_797_494_461,
            &cfg,
            false,
        );
        assert!(store.seeded_quiet_import);
        assert_eq!(r3.notices.len(), 1);
        assert_eq!(r3.notices[0].id, 3);
        assert_eq!(r3.notices[0].tier, AchievementTier::Bronze);
        assert_eq!(
            store.entries[&3],
            AchievementEntry {
                percent: 100,
                unlocked_at: Some(1_797_494_461),
                imported: false
            }
        );

        // Re-sending already-unlocked ID 1 or 3 produces zero repeat popups.
        let r_dup = store.apply_updates(
            &[(1, 100), (3, 100)],
            t0 + Duration::from_secs(65),
            1_797_494_465,
            &cfg,
            false,
        );
        assert!(!r_dup.dirty);
        assert!(r_dup.notices.is_empty());

        // Unlock remaining 4..=54 -> auto-unlocks Platinum 1000 right behind ID 54!
        let remaining: Vec<(u32, u8)> = (4..=54).map(|id| (id, 100)).collect();
        let r_all = store.apply_updates(
            &remaining,
            t0 + Duration::from_secs(70),
            1_797_494_470,
            &cfg,
            false,
        );
        assert_eq!(store.percent_of(PLATINUM_ID), 100);
        assert_eq!(store.entries[&PLATINUM_ID].unlocked_at, Some(1_797_494_470));
        assert!(!store.entries[&PLATINUM_ID].imported);
        assert_eq!(r_all.notices.last().map(|n| n.id), Some(PLATINUM_ID));
        assert_eq!(r_all.notices.last().unwrap().tier, AchievementTier::Platinum);

        // JSON schema v1 round-trip.
        let json_text = store.serialize_json();
        let mut reloaded = AchievementStore::new(0x7952_987A, None, Catalog::builtin_primary());
        assert!(reloaded.load_json_str(&json_text));
        assert!(reloaded.seeded_quiet_import);
        assert_eq!(reloaded.entries, store.entries);
    }

    #[test]
    fn a_single_unlock_in_the_window_was_earned_now() {
        let t = Instant::now();
        let open = |ids: &[(u32, u8)]| {
            let mut store = AchievementStore::new(0x7952_987A, None, Catalog::builtin_primary());
            assert!(store.apply_updates(ids, t, 7, &SHOW, false).notices.is_empty());
            assert!(store.maybe_finish_quiet_window(t + QUIET_IMPORT_WINDOW));
            let notices = store.earned_in_window(&SHOW, false);
            assert!(store.earned_in_window(&SHOW, false).is_empty());
            (store, notices)
        };
        let (store, notices) = open(&[(1, 100), (13, 2)]);
        assert_eq!(notices.iter().map(|n| n.id).collect::<Vec<_>>(), [1]);
        assert_eq!(store.entries[&1], AchievementEntry { percent: 100, unlocked_at: Some(7), imported: false });
        let (store, notices) = open(&[(1, 100), (2, 100)]);
        assert!(notices.is_empty());
        assert!(store.entries[&1].imported && store.entries[&1].unlocked_at.is_none());
    }

    #[test]
    fn a_loaded_achievement_mod_shows_its_own_notices() {
        let mut store = AchievementStore::new(0x7952_987A, None, Catalog::builtin_primary());
        store.seeded_quiet_import = true;
        let t = Instant::now();

        let auto_cfg = SHOW;
        let r_auto = store.apply_updates(&[(19, 100)], t, 1_797_494_500, &auto_cfg, true);
        assert!(r_auto.dirty);
        assert!(r_auto.notices.is_empty());

        assert_eq!(store.percent_of(19), 100);

        let r_on = store.apply_updates(&[(20, 100)], t, 1_797_494_510, &auto_cfg, false);
        assert_eq!(r_on.notices.len(), 1);
        assert_eq!(r_on.notices[0].id, 20);
        assert_eq!(r_on.notices[0].tier, AchievementTier::Bronze);
    }

    #[test]
    fn larpcity_achievements_txt_auto_imports_quietly() {
        let nonce = std::time::SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("larp-ach-import-{nonce}"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("achievements.txt"),
            "1\t100\n14\t48\n14\t30\n# comment\n9999\t100\n",
        )
        .unwrap();

        let title = Title {
            id: 0x7952_987A,
            store_id: String::new(),
            storage: dir.join("storage"),
            storage_bytes: 0,
        };
        let store = AchievementStore::load_for_title(&title);
        assert_eq!(store.percent_of(1), 100);
        assert_eq!(store.entries[&1].unlocked_at, None);
        assert!(store.entries[&1].imported);
        assert_eq!(store.percent_of(14), 48);
        assert!(!store.entries.contains_key(&9999));

        let snap = store.summary();
        assert_eq!(snap.title, "1 de 54 desbloqueadas");
        assert_eq!(snap.badge, "5G");
        assert!(!snap.chime);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn strip_ascii_prefix_handles_multibyte_utf8_without_panic() {
        // "€€€" is 9 bytes (3 bytes/char), so byte index 8 ("https://".len()) is NOT a char boundary.
        assert_eq!(strip_ascii_prefix("€€€", "https://"), None);
        assert_eq!(strip_ascii_prefix("€€€", "€"), Some("€€"));
        assert!(!is_achievements_update_url(
            "€€€/users/xuid(1)/achievements/scid/update"
        ));
        assert_eq!(
            strip_ascii_prefix("HTTPS://example", "https://"),
            Some("example")
        );
    }

    #[test]
    fn corrupt_or_future_schema_json_is_backed_up_before_starting_clean() {
        let nonce = std::time::SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        for (label, payload) in [
            ("malformed", b"{not valid json".as_slice()),
            (
                "future-schema",
                br#"{"schema":2,"entries":{"1":{"percent":100}}}"#.as_slice(),
            ),
            (
                "utf8-bom",
                "\u{FEFF}{\"schema\":1,\"entries\":{\"1\":{\"percent\":100}}}".as_bytes(),
            ),
        ] {
            let dir = std::env::temp_dir().join(format!("larp-ach-corrupt-{label}-{nonce}"));
            std::fs::create_dir_all(&dir).unwrap();
            let json_path = dir.join("achievements.json");
            std::fs::write(&json_path, payload).unwrap();

            let title = Title {
                id: 0x7952_987A,
                store_id: String::new(),
                storage: dir.join("storage"),
                storage_bytes: 0,
            };
            let store = AchievementStore::load_for_title(&title);
            assert!(store.entries.is_empty(), "{label}: should start clean");
            assert!(
                !json_path.exists(),
                "{label}: corrupt json should be moved aside"
            );

            let backups: Vec<_> = std::fs::read_dir(&dir)
                .unwrap()
                .flatten()
                .filter(|e| {
                    e.file_name()
                        .to_string_lossy()
                        .starts_with("achievements.json.corrupt-")
                })
                .collect();
            assert_eq!(backups.len(), 1, "{label}: expected 1 corrupt backup");
            assert_eq!(
                std::fs::read(backups[0].path()).unwrap(),
                payload,
                "{label}: backup bytes"
            );
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}
