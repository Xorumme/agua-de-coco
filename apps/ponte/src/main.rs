//! `aguadecoco.exe run <game_scarlett_master.exe> --execute [...]`, as the launcher and the .bat
//! of 0.1 call it, on the engine of 0.2.0.
//!
//! The engine travels inside this file and is unpacked beside it (`motor-020`). The game prepared
//! by Larp More Better and its texture packs are used where they are and never written to. Saves,
//! settings and shaders of 0.2.0 have folders of their own (`dados-020`, `cache-020`): the saves
//! of 0.1 are copied on the first start and stay as they are.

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
const KEPT: [&str; 5] = ["LARP_GAME_DIR", "LARP_LANGUAGE", "LARP_LOG_FILE", "LARP_LOG", "LARP_ALIAS_SHARE"];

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
        "prepare-shaders" | "translate" => {
            println!("A 0.2.0 prepara os shaders ao abrir o jogo: nada a fazer aqui.");
            ExitCode::SUCCESS
        }
        // Not known: the launcher then shows it as unchecked and asks for nothing.
        "nvprofile" => ExitCode::from(1),
        _ => {
            println!("Agua de Coco {} {}\nUso: aguadecoco.exe run <game_scarlett_master.exe> --execute", env!("CARGO_PKG_VERSION"), &BUILD_ID[15..]);
            ExitCode::SUCCESS
        }
    }
}

fn run(game: Option<PathBuf>) -> Res<i32> {
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let here = exe.parent().ok_or("sem pasta")?;
    let game = game.or_else(|| env::var_os("LARP_GAME_DIR").map(|d| PathBuf::from(d).join("game_scarlett_master.exe")));
    let game_dir = game.as_deref().and_then(Path::parent).filter(|d| d.join("game_scarlett_master.exe").is_file());
    let game_dir = game_dir.ok_or("nao achei os arquivos do jogo (game_scarlett_master.exe)")?;
    let prepared = prepared_game(here)?;

    let engine = unpack_engine(here).map_err(|e| format!("nao consegui gravar o motor em motor-020: {e}"))?;
    let (data, cache, logs) = (here.join("dados-020"), here.join("cache-020"), here.join("logs"));
    for dir in [&data, &cache, &logs] {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let old = env::var_os("LARP_DATA_DIR").map_or_else(|| here.join("data"), PathBuf::from);
    if first_saves(&old, &data).map_err(|e| format!("nao consegui copiar os saves da 0.1: {e}"))? {
        println!("Saves da 0.1 copiados para dados-020 (os originais ficam como estao).");
    }
    let settings = here.join("lmb.toml");
    if !settings.exists() {
        fs::write(&settings, SETTINGS).map_err(|e| format!("{}: {e}", settings.display()))?;
    }

    let title = prepared.join("larp.exe");
    let mut child = Command::new(&title);
    child.current_dir(here);
    for (key, _) in env::vars_os() {
        let name = key.to_string_lossy().to_ascii_uppercase();
        if name.starts_with("LARP_") && !KEPT.contains(&name.as_str()) {
            child.env_remove(&key);
        }
    }
    let bin = prepared.join("bin");
    child
        .env("LARP_RUNTIME_DLL", &engine)
        .env("LARP_CONFIG", &settings)
        .env("LARP_DATA_DIR", &data)
        .env("LARP_CACHE_DIR", &cache)
        .env("LARP_PROGRESS_FILE", logs.join("preparo-020.json"))
        .env("LARP_GAME_DIR", game_dir)
        .env("LARP_TTPF_PACKS", prepared.join("packs"))
        .env("LARP_TTPF_PACKS_SEAL", "preflight")
        .env("LARP_PC_DSTORAGE", "1")
        .env("LARP_PREWARM_TIER", "smart")
        .env("LARP_SHADER_PACK_ONLY", "0")
        .env("LARP_STREAMLINE_DIR", bin.join("streamline"))
        .env("LARP_DLSS_PATH", bin.join("dlss"))
        .env("LARP_DLSS_NR_DIR", bin.join("dlssnr").join("fp8"));
    if env::var_os("LARP_LOG_FILE").is_none() {
        let log = logs.join("aguadecoco-020.log");
        let _ = fs::rename(&log, logs.join("aguadecoco-020-anterior.log"));
        child.env("LARP_LOG_FILE", log);
    }
    println!("Agua de Coco {} abrindo o jogo...", env!("CARGO_PKG_VERSION"));
    let mut game = child.spawn().map_err(|e| format!("{}: {e}", title.display()))?;
    let _job = close_with_us(&game);
    let status = game.wait().map_err(|e| e.to_string())?;
    Ok(status.code().unwrap_or(1))
}

/// The folder of the game prepared by Larp More Better: `lmb.txt` beside this file names it, else
/// it is looked for in `LMB\larp-more-better` beside one of the folders above.
fn prepared_game(here: &Path) -> Res<PathBuf> {
    let ready = |dir: &Path| dir.join("larp.exe").is_file() && dir.join("larp_hal.dll").is_file() && dir.join("packs").is_dir();
    if let Ok(text) = fs::read_to_string(here.join("lmb.txt")) {
        let dir = PathBuf::from(text.trim_start_matches('\u{feff}').trim().trim_matches('"'));
        return if ready(&dir) { Ok(dir) } else { Err(format!("lmb.txt aponta para uma pasta sem o jogo preparado: {}", dir.display())) };
    }
    here.ancestors()
        .skip(1)
        .map(|up| up.join("LMB").join("larp-more-better"))
        .find(|dir| ready(dir))
        .ok_or_else(|| "nao achei o jogo preparado pelo LMB (larp.exe e packs). Escreva o caminho da pasta dele em lmb.txt, ao lado do aguadecoco.exe".into())
}

fn unpack_engine(here: &Path) -> io::Result<PathBuf> {
    let dir = here.join("motor-020");
    let to = dir.join("larp_runtime.dll");
    if fs::read(&to).is_ok_and(|now| now == ENGINE) {
        return Ok(to);
    }
    fs::create_dir_all(&dir)?;
    let part = dir.join("larp_runtime.novo");
    fs::write(&part, ENGINE)?;
    fs::rename(&part, &to)?;
    Ok(to)
}

/// Copies the saves of 0.1, once: a folder already there is this version's and is left alone.
fn first_saves(old: &Path, data: &Path) -> io::Result<bool> {
    let (from, to) = (old.join(TITLE).join("saves"), data.join(TITLE).join("saves"));
    if to.exists() || !from.is_dir() {
        return Ok(false);
    }
    // Under another name until it is whole.
    let part = data.join(TITLE).join("saves-copiando");
    if part.exists() {
        fs::remove_dir_all(&part)?;
    }
    copy_dir(&from, &part)?;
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
        let (old, new) = (root.join("data"), root.join("dados-020"));
        assert!(!first_saves(&old, &new).unwrap(), "nothing to copy");
        let deep = old.join(TITLE).join("saves/0009/x/v1");
        fs::create_dir_all(&deep).unwrap();
        fs::write(deep.join("0"), b"one").unwrap();
        assert!(first_saves(&old, &new).unwrap());
        let copied = new.join(TITLE).join("saves/0009/x/v1/0");
        assert_eq!(fs::read(&copied).unwrap(), b"one");
        fs::write(deep.join("0"), b"two").unwrap();
        assert!(!first_saves(&old, &new).unwrap());
        assert_eq!(fs::read(&copied).unwrap(), b"one");
        fs::remove_dir_all(&root).unwrap();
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
