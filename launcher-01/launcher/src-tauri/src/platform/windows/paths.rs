use crate::config::{Config, GAME_EXE, Paths};
use std::{
    env,
    path::{Path, PathBuf},
};
const CORE_EXE: &str = "aguadecoco.exe";
/// The game's full path, shared with `Agua de Coco.bat`.
const GAME_NOTE: &str = "game-path.txt";
/// Its name in earlier versions, still read.
const OLD_GAME_NOTE: &str = "jogo.txt";

/// The folder of the game named in `game-path.txt`, if that file still exists.
fn known_game(dir: &Path) -> Option<PathBuf> {
    let text = std::fs::read(dir.join(GAME_NOTE)).or_else(|_| std::fs::read(dir.join(OLD_GAME_NOTE))).ok()?;
    let text = String::from_utf8_lossy(&text);
    let line = text.lines().next()?.trim_start_matches('\u{feff}').trim().trim_matches('"');
    let game = Path::new(line);
    (game.is_absolute() && game.is_file()).then(|| game.parent().map(Path::to_owned))?
}

/// Tell the .bat where the game is, unless it already knows a game that exists.
pub(crate) fn note_game(dir: &Path, paths: &Paths) -> std::io::Result<()> {
    let game = paths.game_dir.join(GAME_EXE);
    if !dir.join(CORE_EXE).is_file() || known_game(dir).is_some() || !game.is_absolute() || !game.is_file() {
        return Ok(());
    }
    // cmd reads the file in the console code page: only plain names survive.
    match game.to_str() {
        Some(path) if path.is_ascii() => std::fs::write(dir.join(GAME_NOTE), format!("{path}\r\n")),
        _ => Ok(()),
    }
}

#[test]
fn the_game_note_is_shared_with_the_bat() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("agua");
    let game = temp.path().join("jogo");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(game.join(GAME_EXE), "").unwrap();
    let paths = Paths { game_dir: game.clone(), ..Paths::default() };
    note_game(&dir, &paths).unwrap();
    assert!(!dir.join(GAME_NOTE).exists(), "only beside the core");
    std::fs::write(dir.join(CORE_EXE), "").unwrap();
    std::fs::write(dir.join(GAME_NOTE), "Z:\\nada\\game.exe\r\n").unwrap();
    assert_eq!(known_game(&dir), None);
    note_game(&dir, &paths).unwrap();
    assert_eq!(known_game(&dir), Some(game.clone()));
    let other = temp.path().join("outro");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join(GAME_EXE), "").unwrap();
    note_game(&dir, &Paths { game_dir: other, ..Paths::default() }).unwrap();
    assert_eq!(known_game(&dir), Some(game.clone()), "a game that exists is kept");
    std::fs::rename(dir.join(GAME_NOTE), dir.join(OLD_GAME_NOTE)).unwrap();
    assert_eq!(known_game(&dir), Some(game), "the earlier name is read");
}

/// Use the Windows display language, which may differ from the regional format.
pub fn system_language() -> Option<String> {
    #[cfg(windows)]
    {
        use windows::Win32::Globalization::{GetUserDefaultUILanguage, LCIDToLocaleName};
        let mut name = [0u16; 85];
        // SAFETY: the default sort ID is zero. The binding supplies the buffer length.
        let n =
            unsafe { LCIDToLocaleName(u32::from(GetUserDefaultUILanguage()), Some(&mut name), 0) };
        if n > 1 {
            return String::from_utf16(&name[..n as usize - 1]).ok();
        }
    }
    None
}

pub fn initial(base: &Path) -> Config {
    let from_env = |key| {
        env::var_os(key)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let cwd = env::current_dir().ok();
    let launcher = env::current_exe().ok();
    let beside = launcher.as_deref().and_then(Path::parent);
    let game_dir = from_env("LARP_GAME_DIR")
        .or_else(|| {
            [cwd.as_deref(), beside, beside.and_then(Path::parent)]
                .into_iter()
                .flatten()
                .find(|dir| dir.join(GAME_EXE).is_file())
                .map(Path::to_owned)
        })
        .or_else(|| beside.and_then(known_game))
        .unwrap_or_default();
    // Agua de Coco keeps its data and cache in its own folder, like its .bat.
    let own = beside.filter(|dir| dir.is_absolute() && dir.join(CORE_EXE).is_file());
    let larp_exe = [beside, cwd.as_deref(), Some(game_dir.as_path())]
        .into_iter()
        .flatten()
        .filter(|dir| !dir.as_os_str().is_empty())
        .flat_map(|dir| {
            [
                dir.join(CORE_EXE),
                dir.join("bin").join("aguadecoco.exe"),
                dir.join("larp.exe"),
                dir.join("bin").join("larp.exe"),
            ]
        })
        .find(|file| file.is_file())
        .unwrap_or_default();
    let bindings = from_env("LARP_MNK_BINDINGS").unwrap_or_else(|| {
        // The core reads the one beside itself first.
        own.into_iter()
            .chain([game_dir.as_path()])
            .map(|dir| dir.join("bindings.ini"))
            .find(|file| file.is_absolute() && file.is_file())
            .unwrap_or_default()
    });
    let data_dir = from_env("LARP_DATA_DIR")
        .or_else(|| own.map(|dir| dir.join("data")))
        .or_else(|| existing_subdir(&game_dir, "data"))
        .or_else(|| beside.and_then(|dir| existing_subdir(dir, "data")))
        .unwrap_or_else(|| base.join("data"));
    // A portable install keeps its cache beside the launcher (#709).
    let cache_dir = from_env("LARP_CACHE_DIR")
        .or_else(|| own.map(|dir| dir.join("cache")))
        .or_else(|| beside.and_then(|dir| existing_subdir(dir, "cache")))
        .unwrap_or_else(|| base.join("cache"));
    Config {
        paths: Paths {
            game_dir,
            larp_exe,
            data_dir,
            bindings,
            cache_dir,
            shader_replace: from_env("LARP_SHADER_REPLACE").unwrap_or_default(),
            mods_dir: PathBuf::new(),
        },
        ..Config::default()
    }
}
/// `<dir>/<name>` when `dir` is absolute and already holds that folder:
/// the `data` and `cache` folders of a packaged or portable install.
pub(crate) fn existing_subdir(dir: &Path, name: &str) -> Option<PathBuf> {
    let sub = dir.join(name);
    (sub.is_absolute() && sub.is_dir()).then_some(sub)
}

/// On a drive letter that is neither a network share nor a removable drive.
pub(crate) fn fixed_drive(path: &Path) -> bool {
    use std::path::{Component, Prefix};
    use windows::{Win32::Storage::FileSystem::GetDriveTypeW, core::HSTRING};
    const DRIVE_FIXED: u32 = 3;
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        return false;
    };
    let (Prefix::Disk(letter) | Prefix::VerbatimDisk(letter)) = prefix.kind() else {
        return false;
    };
    let root = HSTRING::from(format!("{}:\\", char::from(letter)));
    // SAFETY: a terminated root path.
    unsafe { GetDriveTypeW(&root) == DRIVE_FIXED }
}

pub(crate) fn save_candidates() -> Vec<(PathBuf, String)> {
    use std::fs;
    let mut candidates: Vec<(PathBuf, String)> = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        candidates.push((local.join("larp").join("data"), "LarpCity (AppData)".into()));
        for entry in fs::read_dir(&local).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if !(name.contains("larp") || name.contains("americas") || name.contains("gta")) {
                continue;
            }
            for sub in fs::read_dir(entry.path()).into_iter().flatten().flatten() {
                candidates.push((
                    sub.path().join("data"),
                    entry.file_name().to_string_lossy().into_owned(),
                ));
                for deeper in fs::read_dir(sub.path()).into_iter().flatten().flatten() {
                    candidates.push((
                        deeper.path().join("data"),
                        entry.file_name().to_string_lossy().into_owned(),
                    ));
                }
            }
        }
    }
    candidates
}

pub(crate) fn base_dir(
    launcher: &Path,
    fallback: impl FnOnce() -> anyhow::Result<PathBuf>,
) -> anyhow::Result<PathBuf> {
    use crate::{portable_directory, use_legacy_directory};
    let legacy = Path::new("F:/UserData/larp-launcher");
    let portable = launcher.parent().map(Path::to_owned)
        .filter(|dir| portable_directory(dir));
    let base = if let Some(dir) = portable {
        dir
    } else if use_legacy_directory(legacy, cfg!(debug_assertions)) {
        legacy.to_owned()
    } else {
        fallback()?
    };
    Ok(base)
}

pub(crate) fn shader_dir(root: &Path) -> Option<PathBuf> {
    let source_shaders = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders/replace");
    [root.join("shader-replace"), source_shaders]
        .into_iter()
        .find(|p| p.is_dir())
}

pub(crate) use crate::config::validate_path as check_path;

pub(crate) use crate::config::migrate_core_exe as migrate_core;
