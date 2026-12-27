//! The interface in Portuguese (Agua de Coco). Drawing it takes no memory once it is warm, as
//! in English, and `LARP_LANG_SHOTS=<folder>` saves a picture of every tab there to be looked
//! at: `LARP_LANG_SHOTS_SIZE=2560x1440` draws them for another screen than the 4K one.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::path::PathBuf;
use std::sync::Mutex;

use larp_ingame_ui::achievements::{
    AchievementNotice, AchievementRowView, AchievementSettingsView, AchievementTier, AchievementToastPosition,
    AchievementToastsMode, AchievementsSnapshot,
};
use larp_ingame_ui::input::{InputEvent, InputKind, Key};
use larp_ingame_ui::line::Line;
use larp_ingame_ui::settings::{SettingId, Settings, Tab, value};
use larp_ingame_ui::shell::node;
use larp_ingame_ui::showcase::{RecordingHost, display_4k, gameplay_samples, perf_status, states};
use larp_ingame_ui::{OverlayShell, SheetState, ViewMode};
use larp_ui::hits::Part;
use larp_ui::lang;
use larp_ui::primitives::{FramePacket, OutputSpec, Rect};
use larp_ui::raster::{Image, render};
use larp_ui::shade::UiParams;
use larp_ui::text::{ATLAS_SIZE, TextSystem};

struct Counting;

thread_local! {
    static ALLOCS: Cell<u64> = const { Cell::new(0) };
}

/// Forwards each allocation and its safety contract to the system allocator.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.with(|c| c.set(c.get() + 1));
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCS.with(|c| c.set(c.get() + 1));
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

fn allocations(f: impl FnOnce()) -> u64 {
    let before = ALLOCS.with(Cell::get);
    f();
    ALLOCS.with(Cell::get) - before
}

/// The language is one for the whole process, so the tests here take turns.
static TURN: Mutex<()> = Mutex::new(());

fn in_language<R>(language: u8, f: impl FnOnce() -> R) -> R {
    let _turn = TURN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    lang::set(language);
    let out = f();
    lang::set(lang::ENGLISH);
    out
}

const SPEC: OutputSpec = OutputSpec::new(3840, 2160, 1);

fn row(id: u32, title: &str, description: &str, score: u16, tier: AchievementTier, of: u32) -> AchievementRowView {
    AchievementRowView {
        id,
        title: Line::format(format_args!("{title}")),
        description: Line::format(format_args!("{description}")),
        gamerscore: score,
        tier,
        max_value: of,
        ..AchievementRowView::default()
    }
}

/// Rows of the engine's catalog in each state the tab draws one in.
fn achievements() -> AchievementsSnapshot {
    use AchievementTier::{Bronze, Gold, Mythic, Silver};
    let done = |r: AchievementRowView, date: &str| AchievementRowView {
        percent: 100,
        unlocked_date: Line::format(format_args!("{date}")),
        ..r
    };
    let at = |r: AchievementRowView, percent: u8| AchievementRowView { percent, ..r };
    let secret = |r: AchievementRowView| AchievementRowView { hidden: true, ..r };
    let rows = [
        secret(row(1, "Milestone 1", "Complete the opening story sequence.", 10, Bronze, 1)),
        done(secret(row(12, "Final Sunset", "Complete the main story finale.", 100, Gold, 1)), "2026-12-24"),
        at(row(13, "State Champion", "Reach 100% total game completion.", 100, Gold, 100), 37),
        done(row(14, "Daredevil Circuit", "Complete all 250 stunt challenges across the state.", 40, Silver, 250), "2026-12-17"),
        row(15, "Jack of All Trades", "Try all 9 distinct recreation and side activity types.", 15, Bronze, 1),
        row(18, "Street Legend", "Finish first in 20 sanctioned street and off-road races.", 15, Bronze, 20),
        done(row(19, "Clean Getaway", "Lose a maximum-level police pursuit.", 10, Bronze, 1), "Imported"),
        row(25, "Good Samaritan", "Step in to resolve a roadside world encounter.", 10, Bronze, 1),
        at(row(30, "Checked In Everywhere", "Log in at all 100 social check-in landmarks.", 40, Silver, 100), 63),
        done(row(48, "Air Support", "Land a helicopter on a downtown skyscraper pad.", 10, Bronze, 1), ""),
        row(49, "Precision Driver", "Finish a timed point-to-point run with zero collisions.", 10, Bronze, 1),
        row(50, "Arsenal Ready", "Customize a full loadout with optics and grips.", 10, Bronze, 1),
        at(row(54, "Scooter Duo", "Cruise 10 miles alongside your partner on scooters.", 10, Bronze, 10), 30),
        at(row(1000, "Completionist", "Unlock all 54 base achievements.", 0, Mythic, 54), 7),
    ];
    let mut snap = AchievementsSnapshot {
        settings: AchievementSettingsView {
            enabled: true,
            toasts: AchievementToastsMode::Auto,
            sound: true,
            volume: 50,
            position: AchievementToastPosition::TopCenter,
            hide_secrets: true,
            progress_toasts: false,
        },
        unlocked_base: 4,
        total_base: 54,
        earned_gamerscore: 160,
        total_gamerscore: 1000,
        external_mod: Line::format(format_args!("Achievements.dll")),
        len: rows.len(),
        ..AchievementsSnapshot::default()
    };
    snap.rows[..rows.len()].copy_from_slice(&rows);
    snap
}

fn notice(title: &str, subtitle: &str, score: u16, tier: AchievementTier) -> AchievementNotice {
    AchievementNotice {
        id: 14,
        title: Line::format(format_args!("{title}")),
        subtitle: Line::format(format_args!("{subtitle}")),
        gamerscore: score,
        tier,
        ..AchievementNotice::default()
    }
}

/// The shell with its sheet as the settings menu opens it, a host that has achievements, and
/// what a frame is drawn with.
struct Rig {
    shell: OverlayShell,
    host: RecordingHost,
    text: TextSystem,
    packet: FramePacket,
    spec: OutputSpec,
    t: f64,
    rev: u64,
}

impl Rig {
    fn closed(spec: OutputSpec) -> Self {
        let boot = Settings::defaults().with(SettingId::BootHint, value::OFF).with(SettingId::PerfHud, value::HUD_OFF);
        let mut shell = OverlayShell::new(boot, display_4k(), 0.0);
        shell.set_perf_status(perf_status());
        let host = RecordingHost { achievements: Some(achievements()), ..RecordingHost::default() };
        shell.adopt_timing(&host);
        Self { shell, host, text: TextSystem::new(), packet: FramePacket::with_capacity(), spec, t: 0.0, rev: 0 }
    }

    fn open(spec: OutputSpec) -> Self {
        let mut rig = Self::closed(spec);
        rig.frames(12);
        rig.shell.open_from_menu(rig.t, &rig.host);
        assert_eq!(rig.shell.sheet_state(), SheetState::Open);
        rig.frames(120);
        rig
    }

    fn frame(&mut self) -> u32 {
        self.t += 1.0 / 120.0;
        self.rev += 1;
        self.shell.tick(self.t, &mut self.host);
        self.shell.build(&mut self.packet, &mut self.text, self.spec, self.rev).unwrap()
    }

    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.frame();
        }
    }

    fn key(&mut self, key: Key) {
        for down in [true, false] {
            let kind = InputKind::Key { key, down };
            self.shell.handle(InputEvent { t: self.t, kind }, &mut self.host);
            self.frames(6);
        }
    }

    fn view(&mut self, mode: ViewMode) {
        if self.shell.view_mode() != mode {
            self.key(Key::M);
        }
        assert_eq!(self.shell.view_mode(), mode);
    }

    /// The tabs in the order the Tab key goes through them, from the one shown.
    fn tabs(&mut self) -> Vec<Tab> {
        let mut seen = vec![self.shell.tab()];
        loop {
            self.key(Key::Tab);
            if seen.contains(&self.shell.tab()) {
                return seen;
            }
            seen.push(self.shell.tab());
        }
    }

    fn go_to(&mut self, tab: Tab) {
        for _ in 0..Tab::ALL.len() {
            if self.shell.tab() == tab {
                break;
            }
            self.key(Key::Tab);
        }
        assert_eq!(self.shell.tab(), tab);
        self.frames(90);
    }

    /// The place in the tab's rows of the one the focus is on.
    fn focus(&self) -> Option<usize> {
        let focused = self.shell.focused()?;
        self.shell.rows().as_slice().iter().position(|&id| id == focused)
    }

    /// The tab's rows the last frame showed whole, by their place.
    fn whole_rows(&self) -> Vec<usize> {
        let rows = self.shell.rows();
        let whole = |id: SettingId| {
            let node = node::ROW_BASE + id.index() as u32;
            self.packet
                .hits()
                .iter()
                .any(|h| h.node == node && h.part == Part::Label && h.rect.y >= h.clip.y && h.rect.bottom() <= h.clip.bottom())
        };
        rows.as_slice().iter().enumerate().filter(|&(_, &id)| whole(id)).map(|(i, _)| i).collect()
    }

    fn sheet(&self) -> Option<Rect> {
        self.packet.hits().iter().find(|h| h.node == node::SHEET && h.part == Part::Row).map(|h| h.rect)
    }
}

/// The frames of a walk through every tab in both views, a row at a time down each.
fn walk(rig: &mut Rig) {
    for mode in [ViewMode::Simple, ViewMode::Advanced] {
        rig.view(mode);
        for tab in rig.tabs() {
            rig.go_to(tab);
            let steps = if tab == Tab::Achievements { 24 } else { rig.shell.rows().as_slice().len() + 3 };
            for _ in 0..steps {
                rig.key(Key::Down);
            }
        }
    }
    rig.view(ViewMode::Simple);
}

#[test]
fn the_showcase_states_take_no_memory_in_portuguese() {
    in_language(lang::PORTUGUESE, || {
        let mut text = TextSystem::new();
        let mut packet = FramePacket::with_capacity();
        let mut host = RecordingHost::default();
        for (name, mut shell) in states(SPEC).unwrap() {
            let mut t = shell.now();
            let samples = gameplay_samples();
            for rev in 0..120 {
                t += 1.0 / 120.0;
                // The stats panel has a face of its own: its figures are first drawn with a frame rate.
                shell.push_frame_sample(samples[rev as usize]);
                shell.tick(t, &mut host);
                shell.build(&mut packet, &mut text, SPEC, rev).unwrap();
            }
            let n = allocations(|| {
                for (rev, s) in samples.iter().take(240).enumerate() {
                    t += 1.0 / 120.0;
                    shell.push_frame_sample(*s);
                    shell.tick(t, &mut host);
                    shell.build(&mut packet, &mut text, SPEC, 1000 + rev as u64).unwrap();
                }
            });
            assert_eq!(n, 0, "{name}");
        }
    });
}

#[test]
fn a_tab_left_open_takes_no_memory_in_portuguese() {
    in_language(lang::PORTUGUESE, || {
        let mut rig = Rig::open(SPEC);
        for mode in [ViewMode::Simple, ViewMode::Advanced] {
            rig.view(mode);
            for tab in rig.tabs() {
                rig.go_to(tab);
                rig.key(Key::Down);
                rig.frames(120);
                let n = allocations(|| rig.frames(240));
                assert_eq!(n, 0, "{tab:?} in the {mode:?} view");
            }
        }
        rig.shell.close(rig.t);
        rig.shell.push_achievement_toast(notice("Daredevil Circuit", "Achievement Unlocked · 40G", 40, AchievementTier::Silver), rig.t);
        rig.frames(60);
        let n = allocations(|| rig.frames(120));
        assert_eq!(n, 0, "the toast of an achievement");
    });
}

#[test]
fn going_through_every_row_takes_no_more_memory_than_in_english() {
    let count = |language| {
        in_language(language, || {
            let mut rig = Rig::open(SPEC);
            walk(&mut rig);
            allocations(|| walk(&mut rig))
        })
    };
    let (english, portuguese) = (count(lang::ENGLISH), count(lang::PORTUGUESE));
    assert_eq!(portuguese, english, "a second walk through the tabs: {portuguese} allocations, {english} in English");
}

fn shots_size() -> OutputSpec {
    let asked = std::env::var("LARP_LANG_SHOTS_SIZE").ok();
    let size = asked.as_deref().and_then(|s| s.split_once('x')).and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
    let (width, height) = size.unwrap_or((SPEC.width, SPEC.height));
    OutputSpec::new(width, height, 1)
}

/// A coast at noon: bright sky, sea and sand, the hardest thing to read a sheet over.
fn scene(spec: OutputSpec) -> Image {
    let (w, h) = (spec.width, spec.height);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
            let sun = (1.0 - (u - 0.68).hypot((v - 0.14) * 0.6) / 0.45).max(0.0);
            let [r, g, b] = if v < 0.52 {
                [150.0 + 90.0 * sun + 50.0 * v, 200.0 + 50.0 * sun, 240.0 + 15.0 * sun]
            } else if v < 0.66 {
                let d = (v - 0.52) / 0.14;
                [40.0 + 60.0 * d, 150.0 + 50.0 * d, 190.0 + 20.0 * d]
            } else {
                let d = (v - 0.66) / 0.34;
                [226.0 - 50.0 * d, 206.0 - 60.0 * d, 160.0 - 60.0 * d]
            };
            rgba.extend([r.min(255.0) as u8, g.min(255.0) as u8, b.min(255.0) as u8, 255]);
        }
    }
    Image { width: w, height: h, rgba }
}

fn crop(img: &Image, x0: u32, y0: u32, x1: u32, y1: u32) -> Image {
    let (x1, y1) = (x1.min(img.width), y1.min(img.height));
    let (x0, y0) = (x0.min(x1), y0.min(y1));
    let mut rgba = Vec::with_capacity(((x1 - x0) * (y1 - y0) * 4) as usize);
    for y in y0..y1 {
        let line = (y * img.width) as usize * 4;
        rgba.extend_from_slice(&img.rgba[line + x0 as usize * 4..line + x1 as usize * 4]);
    }
    Image { width: x1 - x0, height: y1 - y0, rgba }
}

/// The pixels the interface changed, with a margin around them.
fn drawn(img: &Image, backdrop: &Image) -> Option<Image> {
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for (i, (a, b)) in img.rgba.chunks_exact(4).zip(backdrop.rgba.chunks_exact(4)).enumerate() {
        if a != b {
            let (x, y) = (i as u32 % img.width, i as u32 / img.width);
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
    }
    (x0 <= x1).then(|| crop(img, x0.saturating_sub(24), y0.saturating_sub(24), x1 + 25, y1 + 25))
}

struct Shots {
    dir: Option<PathBuf>,
    backdrop: Image,
    taken: usize,
}

impl Shots {
    fn new(spec: OutputSpec) -> Self {
        let dir = std::env::var_os("LARP_LANG_SHOTS").map(PathBuf::from);
        if let Some(dir) = &dir {
            std::fs::create_dir_all(dir).unwrap();
        }
        Self { dir, backdrop: scene(spec), taken: 0 }
    }

    /// Counts the frame as shown, and saves it when a folder was given: the sheet where there
    /// is one, or what was drawn.
    fn take(&mut self, name: &str, packet: &FramePacket, text: &TextSystem, sheet: Option<Rect>) {
        self.taken += 1;
        let Some(dir) = &self.dir else {
            return;
        };
        let img = render(packet, &self.backdrop, text.atlas().pixels(), ATLAS_SIZE, UiParams::default());
        let part = match sheet {
            Some(r) => Some(crop(&img, (r.x - 16.0).max(0.0) as u32, 0, (r.right() + 16.0).max(0.0) as u32, img.height)),
            None => drawn(&img, &self.backdrop),
        };
        let part = part.unwrap_or_else(|| panic!("{name}: nothing was drawn"));
        larp_ui::soft::write_png(&part, &dir.join(format!("{:02}_{name}.png", self.taken))).unwrap();
    }
}

#[test]
fn every_tab_is_shown_whole_in_portuguese_and_saved_when_asked() {
    in_language(lang::PORTUGUESE, || {
        let spec = shots_size();
        let mut shots = Shots::new(spec);

        let mut rig = Rig::open(spec);
        for mode in [ViewMode::Simple, ViewMode::Advanced] {
            rig.view(mode);
            for tab in rig.tabs() {
                rig.go_to(tab);
                let name = format!("{mode:?}_{tab:?}").to_lowercase();
                if tab == Tab::Achievements {
                    if mode == ViewMode::Advanced {
                        continue;
                    }
                    rig.key(Key::Down);
                    for part in 0..3 {
                        rig.frames(90);
                        shots.take(&format!("{name}_{part}"), &rig.packet, &rig.text, rig.sheet());
                        for _ in 0..7 {
                            rig.key(Key::Down);
                        }
                    }
                    continue;
                }
                let rows = rig.shell.rows().as_slice().len();
                let mut shown = vec![false; rows];
                for part in 0.. {
                    rig.frames(90);
                    let whole = rig.whole_rows();
                    assert!(!whole.is_empty() || rows == 0, "{name}: no row is shown whole");
                    for &i in &whole {
                        shown[i] = true;
                    }
                    shots.take(&format!("{name}_{part}"), &rig.packet, &rig.text, rig.sheet());
                    let Some(next) = shown.iter().position(|&s| !s) else {
                        break;
                    };
                    assert!(part < rows, "{name}: row {next} is never shown whole");
                    let target = (next + whole.len().max(2) - 1).min(rows - 1);
                    for _ in 0..rows {
                        if rig.focus().is_some_and(|at| at >= target) {
                            break;
                        }
                        rig.key(Key::Down);
                    }
                }
            }
        }

        let mut text = TextSystem::new();
        let mut packet = FramePacket::with_capacity();
        for (i, (name, mut shell)) in states(spec).unwrap().into_iter().enumerate() {
            assert_ne!(shell.build(&mut packet, &mut text, spec, 10 + i as u64).unwrap(), 0, "{name}");
            let sheet = packet.hits().iter().find(|h| h.node == node::SHEET && h.part == Part::Row).map(|h| h.rect);
            shots.take(name.trim_end_matches("_4k.png"), &packet, &text, sheet);
        }

        let toasts = [
            ("toast_unlocked", notice("Daredevil Circuit", "Achievement Unlocked · 40G", 40, AchievementTier::Silver)),
            ("toast_secret", notice("Final Sunset", "Secret Achievement Unlocked · 100G", 100, AchievementTier::Gold)),
            ("toast_all", notice("Completionist", "All Achievements Unlocked · Mythic", 0, AchievementTier::Mythic)),
            ("toast_progress", notice("Scooter Duo", "Progress · 3 / 10 (30%)", 10, AchievementTier::Bronze)),
            ("toast_test", notice("Daredevil Circuit", "Test Preview · 40G", 40, AchievementTier::Silver)),
        ];
        for (name, toast) in toasts {
            let mut rig = Rig::closed(spec);
            rig.frames(12);
            rig.shell.push_achievement_toast(toast, rig.t);
            rig.frames(90);
            shots.take(name, &rig.packet, &rig.text, None);
        }
        assert!(shots.taken >= 20, "only {} pictures", shots.taken);
    });
}
