//! Button remapping: what each button of the pad presses in the game instead
//! (F10's Button Situation and the rows under it). Only during gameplay: the
//! title's menus, its map and F10 get the buttons as they are. A button keeps
//! what it pressed until it is let go, whatever is shown or chosen meanwhile.
//!
//! There is a set of choices for each thing the player can steer ([`Set`]):
//! on foot, a car or a bike, a boat, an aircraft, a drone. A button pressed
//! takes the set of what is steered when it is pressed. Each is kept in
//! `lmb.toml` as one line of the buttons that are not themselves:
//! `controls.remap_drive = "cross=circle, l2=r2"`.
//!
//! Ported from VODKA (`gameinput/remap.rs`, GPL-3.0-or-later).

use std::sync::atomic::{AtomicU8, Ordering};

use super::{
    A, B, DOWN, LEFT, LEFT_SHOULDER, LEFT_STICK, MENU, PadState, RIGHT, RIGHT_SHOULDER, RIGHT_STICK, UP, VIEW, X, Y,
};
use crate::vehicle::Steering;

pub(crate) const COUNT: usize = 16;

/// The pad's buttons in the menu's order: their bits, then L2 and R2.
const BUTTONS: [(u32, bool, bool); COUNT] = [
    (A, false, false),
    (B, false, false),
    (X, false, false),
    (Y, false, false),
    (LEFT_SHOULDER, false, false),
    (RIGHT_SHOULDER, false, false),
    (0, true, false),
    (0, false, true),
    (LEFT_STICK, false, false),
    (RIGHT_STICK, false, false),
    (UP, false, false),
    (DOWN, false, false),
    (LEFT, false, false),
    (RIGHT, false, false),
    (MENU, false, false),
    (VIEW, false, false),
];

/// What the file calls them.
const NAMES: [&str; COUNT] = [
    "cross", "circle", "square", "triangle", "l1", "r1", "l2", "r2", "l3", "r3", "up", "down", "left", "right", "options",
    "touchpad",
];
const L2: usize = 6;
const R2: usize = 7;

/// What the player steers, for which set of choices a button takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Set {
    Foot,
    Drive,
    Boat,
    Fly,
    Drone,
}

impl Set {
    pub(crate) const ALL: [Set; 5] = [Set::Foot, Set::Drive, Set::Boat, Set::Fly, Set::Drone];

    fn of(steering: Steering) -> Self {
        match steering {
            Steering::Foot => Set::Foot,
            Steering::Land => Set::Drive,
            Steering::Boat => Set::Boat,
            Steering::Aircraft => Set::Fly,
            Steering::Drone => Set::Drone,
        }
    }

    /// Its line in `lmb.toml`, under `[controls]`.
    pub(crate) fn key(self) -> &'static str {
        ["remap_foot", "remap_drive", "remap_boat", "remap_fly", "remap_drone"][self as usize]
    }

    /// The same for this run.
    pub(crate) fn var(self) -> &'static str {
        ["LARP_REMAP_FOOT", "LARP_REMAP_DRIVE", "LARP_REMAP_BOAT", "LARP_REMAP_FLY", "LARP_REMAP_DRONE"][self as usize]
    }
}

/// What each button presses in each set, counted from 1; 0 is itself.
static CHOSEN: [[AtomicU8; COUNT]; 5] = [const { [const { AtomicU8::new(0) }; COUNT] }; 5];
/// Which sets F10's rows show and change: 0 is all of them, else one, from 1.
static EDITED: AtomicU8 = AtomicU8::new(0);

fn itself() -> [usize; COUNT] {
    std::array::from_fn(|own| own)
}

/// What each button presses in `set`.
fn chosen_in(set: Set) -> [usize; COUNT] {
    std::array::from_fn(|own| usize::from(CHOSEN[set as usize][own].load(Ordering::Relaxed)).checked_sub(1).unwrap_or(own))
}

fn choose(set: Set, own: usize, to: usize) {
    CHOSEN[set as usize][own].store(if own == to { 0 } else { to as u8 + 1 }, Ordering::Relaxed);
}

/// Reads a set's line; what is not understood in it is left as it was made.
fn parse(text: &str) -> [usize; COUNT] {
    let mut to = itself();
    let named = |name: &str| NAMES.iter().position(|n| n.eq_ignore_ascii_case(name.trim()));
    for (from, press) in text.split(',').filter_map(|pair| pair.split_once('=')) {
        if let (Some(from), Some(press)) = (named(from), named(press)) {
            to[from] = press;
        }
    }
    to
}

/// The set's line: the buttons that are not themselves, none if all are.
pub(crate) fn text(set: Set) -> Option<String> {
    let to = chosen_in(set);
    let pairs: Vec<_> =
        (0..COUNT).filter(|&own| to[own] != own).map(|own| format!("{}={}", NAMES[own], NAMES[to[own]])).collect();
    (!pairs.is_empty()).then(|| pairs.join(", "))
}

pub(crate) fn set_line(set: Set, text: Option<&str>) {
    for (own, to) in parse(text.unwrap_or_default()).into_iter().enumerate() {
        choose(set, own, to);
    }
}

/// Takes what the file asked for this run.
pub(super) fn load_asked() {
    for set in Set::ALL {
        let asked = std::env::var(set.var()).ok();
        set_line(set, asked.as_deref());
        if let Some(line) = text(set) {
            tracing::info!(?set, line, "remap: buttons changed");
        }
    }
}

/// The sets F10's rows show and change.
pub(crate) fn edited() -> impl Iterator<Item = Set> {
    let at = usize::from(EDITED.load(Ordering::Relaxed));
    Set::ALL.into_iter().filter(move |&set| at == 0 || set as usize + 1 == at)
}

/// F10's Button Situation: 0 is everywhere, then [`Set::ALL`].
pub(crate) fn situation() -> u16 {
    u16::from(EDITED.load(Ordering::Relaxed))
}

pub(crate) fn set_situation(to: u16) -> bool {
    let valid = usize::from(to) <= Set::ALL.len();
    if valid {
        EDITED.store(to as u8, Ordering::Relaxed);
    }
    valid
}

/// What F10's row of button `own` shows: where the sets shown differ, one that
/// is changed, so that putting the row back to its own is a change.
pub(crate) fn shown(own: usize) -> u16 {
    edited().map(|set| chosen_in(set)[own]).find(|&to| to != own).unwrap_or(own) as u16
}

/// Whether the sets shown press different things with button `own`.
pub(crate) fn differs(own: usize) -> bool {
    let mut all = edited().map(|set| chosen_in(set)[own]);
    let first = all.next();
    all.any(|to| Some(to) != first)
}

/// Makes button `own` press `to` in the sets shown.
pub(crate) fn set(own: usize, to: u16) -> bool {
    let valid = own < COUNT && usize::from(to) < COUNT;
    if valid {
        edited().for_each(|set| choose(set, own, usize::from(to)));
    }
    valid
}

/// A trigger below this is let go.
const REST: f32 = 0.05;
/// A trigger that presses a button does so from the first on, until it is back
/// under the second.
const PRESS: f32 = 0.5;
const LIFT: f32 = 0.3;

/// What each button presses now, once a poll: itself out of play. What is
/// steered is looked up only while something is chosen.
pub(super) fn wanted(steering: impl FnOnce() -> Option<Steering>) -> [usize; COUNT] {
    if CHOSEN.iter().flatten().all(|to| to.load(Ordering::Relaxed) == 0) {
        return itself();
    }
    steering().map_or_else(itself, |s| chosen_in(Set::of(s)))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Held {
    #[default]
    No,
    /// Down, pressing this one of [`BUTTONS`] until it is let go.
    As(usize),
    /// Down since F10 was open: a button given another press does nothing until
    /// it is let go.
    Passed,
}

#[derive(Default)]
pub(super) struct Remap {
    held: [Held; COUNT],
    /// Whether L2 and R2 are pulled far enough to press a button.
    pulled: [bool; 2],
}

impl Remap {
    /// `pad` as the title gets it. `real` is what the pad holds, `pad` what F10
    /// left of it, none while the title gets no input: `menu` if F10 is open.
    /// `wanted` is what each button presses ([`wanted`]).
    pub(super) fn apply(
        &mut self,
        real: &PadState,
        pad: Option<PadState>,
        menu: bool,
        wanted: &[usize; COUNT],
    ) -> Option<PadState> {
        let level = |pad: &PadState, at: usize| if at == L2 { pad.left_trigger } else { pad.right_trigger };
        let down = |pad: &PadState, at: usize| {
            let (buttons, l2, r2) = BUTTONS[at];
            if l2 || r2 { level(pad, at) > REST } else { pad.buttons & buttons != 0 }
        };
        for at in 0..COUNT {
            if !down(real, at) {
                self.held[at] = Held::No;
            } else if menu {
                self.held[at] = Held::Passed;
            } else if let Some(pad) = &pad {
                if !down(pad, at) {
                    // F10 closed with it.
                    self.held[at] = Held::Passed;
                } else if self.held[at] == Held::No {
                    let to = wanted[at];
                    self.held[at] = Held::As(if to == at { at } else { to });
                }
            }
        }
        for (at, pulled) in [L2, R2].into_iter().zip(&mut self.pulled) {
            *pulled = level(real, at) >= if *pulled { LIFT } else { PRESS };
        }
        let presses = |at: usize| match self.held[at] {
            Held::As(to) => Some(to),
            Held::No | Held::Passed => (wanted[at] == at).then_some(at),
        };
        let own = (0..COUNT).all(|at| presses(at) == Some(at));
        let raw = pad?;
        if own {
            return pad;
        }
        let mut out = raw;
        for at in (0..COUNT).filter(|&at| presses(at) != Some(at)) {
            match at {
                L2 => out.left_trigger = 0.0,
                R2 => out.right_trigger = 0.0,
                _ => out.buttons &= !BUTTONS[at].0,
            }
        }
        for at in 0..COUNT {
            let Some(to) = presses(at).filter(|&to| to != at && down(&raw, at)) else { continue };
            let trigger = at == L2 || at == R2;
            let (buttons, l2, r2) = BUTTONS[to];
            if !trigger || l2 || r2 || self.pulled[at - L2] {
                out.buttons |= buttons;
            }
            // A trigger for the other keeps how far it is pulled.
            let pull = if trigger { level(&raw, at) } else { 1.0 };
            if l2 {
                out.left_trigger = out.left_trigger.max(pull);
            }
            if r2 {
                out.right_trigger = out.right_trigger.max(pull);
            }
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tests share the choices.
    fn alone() -> std::sync::MutexGuard<'static, ()> {
        static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let guard = ALONE.lock().unwrap_or_else(|e| e.into_inner());
        clear();
        guard
    }

    fn clear() {
        EDITED.store(0, Ordering::Relaxed);
        Set::ALL.into_iter().for_each(|set| set_line(set, None));
    }

    fn pad(buttons: u32) -> PadState {
        PadState { buttons, ..Default::default() }
    }

    fn pulled(left: f32, right: f32) -> PadState {
        PadState { left_trigger: left, right_trigger: right, ..Default::default() }
    }

    impl Remap {
        fn at(&mut self, steering: Option<Steering>, real: PadState) -> PadState {
            self.apply(&real, Some(real), false, &wanted(|| steering)).unwrap()
        }

        fn play(&mut self, real: PadState) -> PadState {
            self.at(Some(Steering::Foot), real)
        }

        fn title_menu(&mut self, real: PadState) -> PadState {
            self.at(None, real)
        }

        fn f10(&mut self, real: PadState) {
            assert_eq!(self.apply(&real, None, true, &wanted(|| Some(Steering::Foot))), None);
        }
    }

    #[test]
    fn a_line_is_read_and_written_and_nonsense_is_no_choice() {
        let _alone = alone();
        set_line(Set::Drive, Some(" Cross = circle,l2=r2, nothing=cross, up=99, square, r1=r1"));
        assert_eq!(text(Set::Drive).as_deref(), Some("cross=circle, l2=r2"));
        assert_eq!(text(Set::Foot), None);
        set_line(Set::Drive, None);
        assert_eq!(text(Set::Drive), None);
    }

    #[test]
    fn nothing_chosen_changes_nothing_and_looks_nothing_up() {
        let _alone = alone();
        let full = PadState { buttons: 0x3fff, left_trigger: 0.04, right_trigger: 0.7, left_x: 0.2, ..Default::default() };
        let wanted = wanted(|| unreachable!());
        assert_eq!(Remap::default().apply(&full, Some(full), false, &wanted), Some(full));
    }

    #[test]
    fn f10_changes_one_situation_or_all_of_them() {
        let _alone = alone();
        assert!(set(0, 1));
        assert!(Set::ALL.into_iter().all(|s| text(s).as_deref() == Some("cross=circle")));
        assert!((shown(0) == 1) && !differs(0));
        assert!(set_situation(2));
        assert!(set(0, 2) && set(3, 0));
        assert_eq!((shown(0), shown(3), differs(0)), (2, 0, false));
        assert_eq!(text(Set::Drive).as_deref(), Some("cross=square, triangle=cross"));
        assert_eq!(text(Set::Boat).as_deref(), Some("cross=circle"));
        // All again: a row they differ on shows one that is changed.
        assert!(set_situation(0));
        assert!(differs(0) && differs(3) && !differs(1));
        assert_eq!((shown(0), shown(3), shown(1)), (1, 0, 1));
        assert!(set(0, 0) && set(3, 3));
        assert!(Set::ALL.into_iter().all(|s| text(s).is_none()));
        assert!(!set_situation(6) && !set(0, 16) && !set(16, 0));
    }

    #[test]
    fn each_situation_has_its_own_buttons() {
        let _alone = alone();
        set_line(Set::Drive, Some("square=cross, cross=circle"));
        let mut remap = Remap::default();
        let mut press = |steering, buttons| {
            let out = remap.at(Some(steering), pad(buttons)).buttons;
            assert_eq!(remap.at(Some(steering), pad(0)), pad(0));
            out
        };
        assert_eq!(press(Steering::Land, X), A);
        assert_eq!(press(Steering::Land, A), B);
        for other in [Steering::Foot, Steering::Boat, Steering::Aircraft, Steering::Drone] {
            assert_eq!(press(other, A | X), A | X, "{other:?}");
        }
        // A button held while the seat changes keeps what it pressed.
        assert_eq!(remap.play(pad(A)).buttons, A);
        assert_eq!(remap.at(Some(Steering::Land), pad(A)).buttons, A);
        assert_eq!(remap.at(Some(Steering::Land), pad(0)), pad(0));
        assert_eq!(remap.at(Some(Steering::Land), pad(A)).buttons, B);
        assert_eq!(Set::ALL.map(Set::key), ["remap_foot", "remap_drive", "remap_boat", "remap_fly", "remap_drone"]);
    }

    #[test]
    fn every_button_can_be_every_other() {
        let _alone = alone();
        let pull = |on: bool| if on { 1.0 } else { 0.0 };
        for (from, &(buttons, l2, r2)) in BUTTONS.iter().enumerate() {
            for (to, &(expected, to_l2, to_r2)) in BUTTONS.iter().enumerate() {
                clear();
                choose(Set::Foot, from, to);
                let real = PadState { buttons, left_trigger: pull(l2), right_trigger: pull(r2), left_y: -0.5, ..Default::default() };
                let want = PadState { buttons: expected, left_trigger: pull(to_l2), right_trigger: pull(to_r2), left_y: -0.5, ..Default::default() };
                let mut remap = Remap::default();
                assert_eq!(remap.play(real), want, "{} to {}", NAMES[from], NAMES[to]);
                assert_eq!(remap.play(pad(0)), pad(0));
            }
        }
        clear();
    }

    #[test]
    fn two_buttons_swap_and_two_can_press_the_same() {
        let _alone = alone();
        set_line(Set::Foot, Some("cross=circle, circle=cross"));
        let mut remap = Remap::default();
        assert_eq!(remap.play(pad(A)).buttons, B);
        assert_eq!(remap.play(pad(A | B)).buttons, A | B);
        assert_eq!(remap.play(pad(B)).buttons, A);
        // Square as well presses cross: it stays down until both are up.
        choose(Set::Foot, 2, 0);
        assert_eq!(remap.play(pad(B | X)).buttons, A);
        assert_eq!(remap.play(pad(X)).buttons, A);
        assert_eq!(remap.play(pad(0)).buttons, 0);
        clear();
    }

    #[test]
    fn triggers_keep_their_travel_and_press_buttons_once() {
        let _alone = alone();
        set_line(Set::Foot, Some("l2=r2, r2=l2"));
        assert_eq!(Remap::default().play(pulled(0.3, 0.9)), pulled(0.9, 0.3));
        // R2 as square: no chatter about the middle.
        set_line(Set::Foot, Some("r2=square"));
        let mut remap = Remap::default();
        let seen = [0.1, 0.45, 0.55, 0.45, 0.35, 0.25, 0.45, 0.6, 0.0].map(|r| remap.play(pulled(0.0, r)));
        assert_eq!(seen.map(|p| p.buttons), [0, 0, X, X, X, 0, 0, X, 0]);
        assert!(seen.iter().all(|p| p.right_trigger == 0.0));
        clear();
    }

    #[test]
    fn a_hold_keeps_its_press_into_the_games_menus_and_back() {
        let _alone = alone();
        set_line(Set::Foot, Some("circle=options"));
        let mut remap = Remap::default();
        assert_eq!(remap.play(pad(B)).buttons, MENU);
        // The pause menu opened by it: no circle out of nowhere, no stuck press.
        assert_eq!(remap.title_menu(pad(B)).buttons, MENU);
        assert_eq!(remap.title_menu(pad(0)).buttons, 0);
        // There circle is circle, also while the menu closes with it held.
        assert_eq!(remap.title_menu(pad(B)).buttons, B);
        assert_eq!(remap.play(pad(B)).buttons, B);
        assert_eq!(remap.play(pad(0)).buttons, 0);
        assert_eq!(remap.play(pad(B)).buttons, MENU);
        clear();
    }

    #[test]
    fn a_hold_through_f10_does_nothing_until_it_is_let_go() {
        let _alone = alone();
        set_line(Set::Foot, Some("cross=square"));
        let mut remap = Remap::default();
        assert_eq!(remap.play(pad(A | Y)).buttons, X | Y);
        remap.f10(pad(A | Y));
        assert_eq!(remap.play(pad(A | Y)).buttons, Y, "only the remapped one waits");
        assert_eq!(remap.play(pad(0)).buttons, 0);
        assert_eq!(remap.play(pad(A)).buttons, X);
        // Pressed in F10 and held while it closes.
        remap.play(pad(0));
        remap.f10(pad(A));
        assert_eq!(remap.play(pad(A)).buttons, 0);
        assert_eq!(remap.play(pad(0)).buttons, 0);
        // A button F10 took for itself while it closes.
        set_line(Set::Foot, Some("options=cross, touchpad=circle"));
        let foot = wanted(|| Some(Steering::Foot));
        assert_eq!(remap.apply(&pad(VIEW | MENU), Some(pad(0)), false, &foot), Some(pad(0)));
        assert_eq!(remap.play(pad(MENU)).buttons, 0);
        assert_eq!(remap.play(pad(0)).buttons, 0);
        assert_eq!(remap.play(pad(MENU)).buttons, A);
        clear();
    }

    #[test]
    fn a_change_while_a_button_is_held_waits_for_the_next_press() {
        let _alone = alone();
        let mut remap = Remap::default();
        assert_eq!(remap.play(pad(LEFT_SHOULDER)).buttons, LEFT_SHOULDER);
        set_line(Set::Foot, Some("l1=cross"));
        assert_eq!(remap.play(pad(LEFT_SHOULDER)).buttons, LEFT_SHOULDER);
        remap.play(pad(0));
        assert_eq!(remap.play(pad(LEFT_SHOULDER)).buttons, A);
        clear();
        assert_eq!(remap.play(pad(LEFT_SHOULDER)).buttons, A);
        assert_eq!(remap.play(pad(0)).buttons, 0);
        assert_eq!(remap.play(pad(LEFT_SHOULDER)).buttons, LEFT_SHOULDER);
    }

    #[test]
    fn a_short_hold_up_of_the_input_changes_nothing() {
        let _alone = alone();
        set_line(Set::Foot, Some("cross=square, l2=r2"));
        let mut remap = Remap::default();
        let held = PadState { buttons: A, left_trigger: 1.0, ..Default::default() };
        let seen = PadState { buttons: X, right_trigger: 1.0, ..Default::default() };
        assert_eq!(remap.play(held), seen);
        let foot = wanted(|| Some(Steering::Foot));
        assert_eq!(remap.apply(&held, None, false, &foot), None);
        assert_eq!(remap.play(held), seen);
        assert_eq!(remap.play(pad(0)), pad(0));
        clear();
    }
}
