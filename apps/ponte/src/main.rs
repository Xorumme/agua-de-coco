//! `aguadecoco.exe run <game_scarlett_master.exe> --execute [...]`, as the launcher and the .bat
//! of 0.1 call it, on the engine of 0.2.0.
//!
//! The engine and the converter travel inside this file and are unpacked beside it (`engine`,
//! `tools`). The first start prepares the game from the player's own files, which are
//! only read ([`game`], `game`). `aguadecoco.exe textures <game>` makes the texture packs from
//! them too ([`textures`]); until it has, packs made by Larp More Better are used where they are, if
//! there are any, and never written to. Saves, settings and shaders of 0.2.0 have folders
//! of their own (`saves`, `shader-cache`): the saves of 0.1 are copied on the first start and
//! stay as they are. Folders under the names of the first test versions are renamed ([`place`]).

mod game;
mod launcher;
mod textures;

use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::{Child, Command, ExitCode},
};

static ENGINE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/engine"));
static SETTINGS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/settings"));
/// Read by the launcher without running this file.
#[used]
static BUILD_ID: &str = concat!("VODKA-BUILD-ID:", env!("VODKA_BUILD_ID"), ";");
#[used]
static CPU: &str = "VODKA-CPU:x86-64-v3;";

const TITLE: &str = "7952987A";
/// What of the environment reaches the game: the rest of `LARP_*` is the launcher's of 0.1, whose
/// values this engine reads another way.
const KEPT: [&str; 4] = ["LARP_GAME_DIR", "LARP_LANGUAGE", "LARP_LOG_FILE", "LARP_LOG"];

type Res<T> = Result<T, String>;

fn main() -> ExitCode {
    // Keeps both marks in the file.
    std::hint::black_box((BUILD_ID, CPU));
    let args: Vec<_> = env::args_os().skip(1).collect();
    let verb = args.first().and_then(|a| a.to_str()).unwrap_or_default().to_owned();
    match verb.as_str() {
        "run" => match run(args.get(1).map(PathBuf::from)) {
            Ok(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
            Err(why) => {
                eprintln!("ERRO: {why}");
                ExitCode::from(1)
            }
        },
        "textures" | "texturas" => match game_folder(args.get(1).map(PathBuf::from)).and_then(|game| {
            let here = here()?;
            if args.get(2).is_some_and(|a| a == "--state") {
                return textures::say_state(&here, &game);
            }
            textures::make(&here, &game)
        }) {
            Ok(()) => ExitCode::SUCCESS,
            Err(why) => {
                eprintln!("ERRO: {why}");
                ExitCode::from(1)
            }
        },
        "settings" | "ajustes" => {
            if let Ok(here) = here() {
                show_settings(&here);
            }
            ExitCode::SUCCESS
        }
        "prepare-shaders" | "translate" => {
            println!("A 0.2.0 prepara os shaders ao abrir o jogo: nada a fazer aqui.");
            ExitCode::SUCCESS
        }
        // Not known: the launcher then shows it as unchecked and asks for nothing.
        "nvprofile" => ExitCode::from(1),
        _ => {
            println!("Agua de Coco {} {}\nUso: aguadecoco.exe run <game_scarlett_master.exe> --execute\n     aguadecoco.exe textures <game_scarlett_master.exe>", env!("CARGO_PKG_VERSION"), &BUILD_ID[15..]);
            ExitCode::SUCCESS
        }
    }
}

/// `settings`: a launcher that never agreed with the game gets the settings the game has, to show them, and what is
/// changed there before the first start counts. The game's are only written when it has none, so it can be asked with the
/// game open.
fn show_settings(here: &Path) {
    let old = env::var_os("LARP_DATA_DIR").map_or_else(|| here.join("data"), PathBuf::from);
    let (shown, seen) = settings_files(here, &old);
    if shown.exists() && seen.exists() {
        return;
    }
    let settings = here.join("lmb.toml");
    let kept = seen.parent().is_some_and(|dir| fs::create_dir_all(dir).is_ok()) && fs::create_dir_all(old.join(TITLE)).is_ok();
    if kept && first_settings(&shown, &settings).is_ok() {
        launcher::agree(&shown, &seen, &settings, false);
    }
}

/// The factory settings, for a game with none. The launcher's file of 0.1 is about to show them, so a copy of it stays
/// beside it for who goes back.
fn first_settings(shown: &Path, settings: &Path) -> io::Result<()> {
    if settings.exists() {
        return Ok(());
    }
    let copy = shown.with_file_name("settings-0.1.ini");
    if shown.is_file() && !copy.exists() {
        fs::copy(shown, copy)?;
    }
    fs::write(settings, SETTINGS)
}

/// The launcher's settings, and how they were the last time both agreed.
fn settings_files(here: &Path, old: &Path) -> (PathBuf, PathBuf) {
    (old.join(TITLE).join("settings.ini"), place(&played(here, old), "launcher-settings.ini", "ajustes-do-launcher.ini"))
}

/// `new` in `dir`, taking over what an earlier version left there as `old`. While that is in use, as with the game
/// open, it cannot be renamed and is used where it is.
fn place(dir: &Path, new: &str, old: &str) -> PathBuf {
    let (to, from) = (dir.join(new), dir.join(old));
    if !to.exists() && from.exists() && fs::rename(&from, &to).is_err() { from } else { to }
}

/// The folder this file is in.
fn here() -> Res<PathBuf> {
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    Ok(exe.parent().ok_or("sem pasta")?.to_owned())
}

/// The game's folder, from its executable or itself, else from `LARP_GAME_DIR`.
fn game_folder(named: Option<PathBuf>) -> Res<PathBuf> {
    const TITLE_EXE: &str = "game_scarlett_master.exe";
    let named = named.or_else(|| env::var_os("LARP_GAME_DIR").map(PathBuf::from));
    let folder = named.as_deref().and_then(|at| if at.is_dir() { Some(at) } else { at.parent() });
    let folder = folder.filter(|d| d.join(TITLE_EXE).is_file());
    Ok(folder.ok_or("nao achei os arquivos do jogo (game_scarlett_master.exe)")?.to_owned())
}

fn run(game: Option<PathBuf>) -> Res<i32> {
    let (here, game_dir) = (here()?, game_folder(game)?);
    let (here, game_dir) = (here.as_path(), game_dir.as_path());

    let engine = unpack_engine(here).map_err(|e| format!("nao consegui gravar o motor em engine: {e}"))?;
    let old = env::var_os("LARP_DATA_DIR").map_or_else(|| here.join("data"), PathBuf::from);
    let (data, cache, logs) = (played(here, &old), place(here, "shader-cache", "cache-020"), here.join("logs"));
    // Not needed on every launch, so it would keep its earlier name for long.
    place(here, "tools", "ferramentas-020");
    for dir in [&data, &cache, &logs] {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    if first_saves(&old, &data).map_err(|e| format!("nao consegui copiar os saves da 0.1: {e}"))? {
        println!("Saves da 0.1 copiados para a pasta saves (os originais ficam como estao).");
    }
    let settings = here.join("lmb.toml");
    let (shown, seen) = settings_files(here, &old);
    first_settings(&shown, &settings).map_err(|e| format!("{}: {e}", settings.display()))?;
    launcher::agree(&shown, &seen, &settings, false);

    let own = game::prepare(here, &game_dir.join("game_scarlett_master.exe"), &engine)?;
    let title = own.join("larp.exe");
    let packs = textures::ready(here, game_dir);
    if let Some(why) = textures::notice(here) {
        println!("AVISO: {why}.");
    }
    let mut child = Command::new(&title);
    child.current_dir(here);
    for (key, _) in env::vars_os() {
        let name = key.to_string_lossy().to_ascii_uppercase();
        if name.starts_with("LARP_") && !KEPT.contains(&name.as_str()) {
            child.env_remove(&key);
        }
    }
    let bin = own.join("bin");
    if let Some(packs) = &packs {
        child.env("LARP_TTPF_PACKS", packs).env("LARP_TTPF_PACKS_SEAL", "preflight");
    }
    child
        .env("LARP_RUNTIME_DLL", &engine)
        .env("LARP_CONFIG", &settings)
        .env("LARP_DATA_DIR", &data)
        .env("LARP_CACHE_DIR", &cache)
        .env("LARP_PROGRESS_FILE", logs.join("prepare.json"))
        .env("LARP_GAME_DIR", game_dir)
        .env("LARP_PC_DSTORAGE", "1")
        // Everything is prepared before play, as LMB does by itself: nothing is left for the first time it is seen.
        .env("LARP_PREWARM_TIER", "full")
        .env("LARP_SHADER_PACK_ONLY", "0")
        // Behind DLSS, streamed textures are asked for at the size of the output, not of the render.
        .env("LARP_STREAM_OUTPUT_MIPS", "1")
        // Render targets keep memory of their own: +0.7 fps for 0.6 to 0.8 GB more of the card's memory.
        .env("LARP_ALIAS_SHARE", "0")
        // No dark trail behind cars: on flat ground, indirect light that has just changed is let go of, and
        // Ray Reconstruction is asked for the current frame there (share : frames of history).
        .env("LARP_GI_STEADY", "trail")
        .env("LARP_RR_LIGHT_CHANGE", "1.0:9")
        .env("LARP_STREAMLINE_DIR", bin.join("streamline"))
        .env("LARP_DLSS_PATH", bin.join("dlss"))
        .env("LARP_DLSS_NR_DIR", bin.join("dlssnr").join("fp8"));
    // Left by the game's "Restart Game" once it has saved and is about to end.
    let again = data.join("restart");
    child.env("LARP_RESTART_FILE", &again);
    let own_log = env::var_os("LARP_LOG_FILE").is_none();
    loop {
        asked_again(&again);
        if own_log {
            let log = logs.join("aguadecoco.log");
            let _ = fs::rename(&log, logs.join("aguadecoco-previous.log"));
            child.env("LARP_LOG_FILE", log);
        }
        println!("Agua de Coco {} abrindo o jogo...", env!("CARGO_PKG_VERSION"));
        let mut game = child.spawn().map_err(|e| format!("{}: {e}", title.display()))?;
        let _job = close_with_us(&game);
        let status = game.wait().map_err(|e| e.to_string())?;
        launcher::agree(&shown, &seen, &settings, true);
        if !asked_again(&again) {
            return Ok(status.code().unwrap_or(1));
        }
        println!("Reiniciando o jogo...");
    }
}

/// Whether the game asked to be opened again. The request is taken away, and one that cannot be
/// is not followed: the game would open for ever.
fn asked_again(file: &Path) -> bool {
    file.is_file() && fs::remove_file(file).is_ok()
}

fn unpack_engine(here: &Path) -> io::Result<PathBuf> {
    let dir = place(here, "engine", "motor-020");
    let to = dir.join("larp_runtime.dll");
    if fs::read(&to).is_ok_and(|now| now == ENGINE) {
        return Ok(to);
    }
    fs::create_dir_all(&dir)?;
    let part = dir.join("larp_runtime.new");
    fs::write(&part, ENGINE)?;
    fs::rename(&part, &to)?;
    Ok(to)
}

/// Where this version keeps its saves: apart from those of 0.1 (`data`, beside this file), or the
/// folder chosen in the launcher, whose saves page follows the same rule (`played_dir`).
fn played(here: &Path, chosen: &Path) -> PathBuf {
    let own = chosen.file_name().is_some_and(|n| n.eq_ignore_ascii_case("data"))
        && chosen.parent().is_some_and(|dir| dir == here || matches!((dir.canonicalize(), here.canonicalize()), (Ok(a), Ok(b)) if a == b));
    if own || !chosen.is_absolute() { place(here, "saves", "dados-020") } else { chosen.to_owned() }
}

/// Copies the saves of 0.1 and the achievements kept beside them, once: what is already there is this version's and
/// is left alone.
fn first_saves(old: &Path, data: &Path) -> io::Result<bool> {
    let (from, to) = (old.join(TITLE).join("saves"), data.join(TITLE).join("saves"));
    if to.exists() || !from.is_dir() {
        return Ok(false);
    }
    // Under another name until it is whole.
    let part = data.join(TITLE).join("saves-copying");
    if part.exists() {
        fs::remove_dir_all(&part)?;
    }
    copy_dir(&from, &part)?;
    const EARNED: &str = "achievements.json";
    let (earned, own) = (old.join(TITLE).join(EARNED), data.join(TITLE).join(EARNED));
    if earned.is_file() && !own.exists() {
        fs::copy(&earned, &own)?;
    }
    fs::rename(&part, &to)?;
    Ok(true)
}

fn copy_dir(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let dest = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &dest)?;
        } else {
            fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

/// The game closes if this process is closed, as when the launcher stops it.
#[cfg(windows)]
fn close_with_us(game: &Child) -> *mut core::ffi::c_void {
    use core::ffi::c_void;
    use std::os::windows::io::AsRawHandle;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateJobObjectW(security: *const c_void, name: *const u16) -> *mut c_void;
        fn SetInformationJobObject(job: *mut c_void, class: i32, info: *const c_void, len: u32) -> i32;
        fn AssignProcessToJobObject(job: *mut c_void, process: *mut c_void) -> i32;
    }
    /// `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`: 144 bytes, the flags at 16.
    #[repr(C, align(8))]
    struct Limits([u8; 144]);
    const EXTENDED_LIMITS: i32 = 9;
    // KILL_ON_JOB_CLOSE | BREAKAWAY_OK
    const FLAGS: u32 = 0x2000 | 0x800;
    let mut limits = Limits([0; 144]);
    limits.0[16..20].copy_from_slice(&FLAGS.to_ne_bytes());
    // SAFETY: the structure is the size and layout the call wants; the process handle is open.
    unsafe {
        let job = CreateJobObjectW(core::ptr::null(), core::ptr::null());
        if !job.is_null() && SetInformationJobObject(job, EXTENDED_LIMITS, (&raw const limits).cast(), 144) != 0 {
            AssignProcessToJobObject(job, game.as_raw_handle());
        }
        job
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_are_copied_once_and_never_over_ones_already_there() {
        let root = env::temp_dir().join(format!("ponte-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (old, new) = (root.join("data"), root.join("saves"));
        assert!(!first_saves(&old, &new).unwrap(), "nothing to copy");
        let deep = old.join(TITLE).join("saves/0009/x/v1");
        fs::create_dir_all(&deep).unwrap();
        fs::write(deep.join("0"), b"one").unwrap();
        let earned = |root: &Path| root.join(TITLE).join("achievements.json");
        fs::write(earned(&old), b"13").unwrap();
        assert!(first_saves(&old, &new).unwrap());
        assert_eq!(fs::read(earned(&new)).unwrap(), b"13");
        let copied = new.join(TITLE).join("saves/0009/x/v1/0");
        assert_eq!(fs::read(&copied).unwrap(), b"one");
        fs::write(deep.join("0"), b"two").unwrap();
        assert!(!first_saves(&old, &new).unwrap());
        assert_eq!(fs::read(&copied).unwrap(), b"one");
        // Achievements of this version are not replaced by those of 0.1.
        fs::remove_dir_all(new.join(TITLE).join("saves")).unwrap();
        fs::write(earned(&new), b"20").unwrap();
        assert!(first_saves(&old, &new).unwrap());
        assert_eq!(fs::read(earned(&new)).unwrap(), b"20");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn factory_settings_are_shown_before_the_first_start_and_what_is_changed_there_counts() {
        for upgraded in [false, true] {
            let root = env::temp_dir().join(format!("ponte-first-{}-{upgraded}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            let (shown, toml) = (root.join("data").join(TITLE).join("settings.ini"), root.join("lmb.toml"));
            fs::create_dir_all(shown.parent().unwrap()).unwrap();
            let old = "[picture]\nhdr = off\nneural_rendering = on\n";
            if upgraded {
                fs::write(&shown, old).unwrap();
            }
            show_settings(&root);
            let ini = fs::read_to_string(&shown).unwrap();
            for line in ["hdr = on", "upscaler_mode = quality", "neural_rendering = off", "ray_reconstruction = off"] {
                assert!(ini.lines().any(|l| l == line), "{line} in {ini}");
            }
            let copy = shown.with_file_name("settings-0.1.ini");
            assert_eq!(fs::read_to_string(&copy).ok().as_deref(), upgraded.then_some(old));
            // Changed in the launcher before the first start.
            fs::write(&shown, ini.replace("hdr = on", "hdr = off")).unwrap();
            show_settings(&root);
            let (shown, seen) = settings_files(&root, &root.join("data"));
            launcher::agree(&shown, &seen, &toml, false);
            assert!(fs::read_to_string(&toml).unwrap().lines().any(|l| l == "hdr = false"));
            fs::remove_dir_all(&root).unwrap();
        }
    }

    #[test]
    fn saves_are_apart_from_those_of_the_first_version_unless_a_folder_was_chosen() {
        let here = Path::new(r"C:\coco");
        assert_eq!(played(here, &here.join("data")), here.join("saves"));
        assert_eq!(played(here, &here.join("Data")), here.join("saves"));
        assert_eq!(played(here, Path::new("data")), here.join("saves"));
        assert_eq!(played(here, &here.join("saves")), here.join("saves"));
        assert_eq!(played(here, Path::new(r"D:\outra\data")), Path::new(r"D:\outra\data"));
        assert_eq!(played(here, Path::new(r"D:\saves")), Path::new(r"D:\saves"));
    }

    #[test]
    fn what_an_earlier_version_left_is_renamed_and_never_over_what_is_there() {
        let root = env::temp_dir().join(format!("ponte-place-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let old = root.join("dados-020");
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("save"), b"one").unwrap();
        // Something in it is open: it is used where it is.
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            let held = fs::OpenOptions::new().read(true).share_mode(1).open(old.join("save")).unwrap();
            assert_eq!(played(&root, &root.join("data")), old);
            drop(held);
        }
        let new = played(&root, &root.join("data"));
        assert_eq!(new, root.join("saves"));
        assert_eq!(fs::read(new.join("save")).unwrap(), b"one");
        assert!(!old.exists());
        fs::create_dir_all(&old).unwrap();
        fs::write(old.join("save"), b"two").unwrap();
        assert_eq!(played(&root, &root.join("data")), new);
        assert_eq!(fs::read(new.join("save")).unwrap(), b"one");
        assert!(old.join("save").is_file());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_request_to_open_the_game_again_is_followed_once() {
        let file = env::temp_dir().join(format!("ponte-reiniciar-{}", std::process::id()));
        assert!(!asked_again(&file));
        fs::write(&file, b"").unwrap();
        assert!(asked_again(&file));
        assert!(!asked_again(&file));
    }

    #[test]
    fn the_engine_is_unpacked_whole_and_replaced_when_it_differs() {
        let root = env::temp_dir().join(format!("ponte-motor-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let at = unpack_engine(&root).unwrap();
        assert_eq!(fs::read(&at).unwrap(), ENGINE);
        fs::write(&at, b"older").unwrap();
        assert_eq!(fs::read(unpack_engine(&root).unwrap()).unwrap(), ENGINE);
        fs::remove_dir_all(&root).unwrap();
    }
}
