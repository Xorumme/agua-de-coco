//! The game as a Windows program: converted once from the player's own files, which are only read.
//!
//! `game` holds the converted executable (it carries the title's code: never distributed) and
//! links to the libraries the launcher downloads, laid out as the engine looks for them.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use crate::Res;

include!(concat!(env!("OUT_DIR"), "/tools.rs"));

const FOLDER: &str = "game";
/// What the folder was made from; written last, so a folder without it is not whole.
const STAMP: &str = "made-from.txt";
const FLAGS: [&str; 8] = [
    "--direct-boot", "--readonly-text", "--rehost-http", "--rehost-bink", "--tls-mode", "keep-index0", "--skip-shaders",
    "--skip-textures",
];

/// Where each library comes from beside this file, and where it goes in the game's folder.
const LIBRARIES: [(&str, &str); 17] = [
    ("D3D12/D3D12Core.dll", "D3D12/D3D12Core.dll"),
    ("SDL3.dll", "SDL3.dll"),
    ("directstorage/dstorage.dll", "dstorage.dll"),
    ("directstorage/dstoragecore.dll", "dstoragecore.dll"),
    ("dlss/nvngx_dlssnr.dll", "bin/dlssnr/fp8/nvngx_dlssnr.dll"),
    ("dlss/nvngx_dlss.dll", "bin/dlss/nvngx_dlss.dll"),
    ("dlss/nvngx_dlssd.dll", "bin/dlss/nvngx_dlssd.dll"),
    ("dlss/nvngx_dlss.dll", "bin/streamline/nvngx_dlss.dll"),
    ("dlss/nvngx_dlssd.dll", "bin/streamline/nvngx_dlssd.dll"),
    ("streamline/nvngx_dlssg.dll", "bin/streamline/nvngx_dlssg.dll"),
    ("streamline/sl.interposer.dll", "bin/streamline/sl.interposer.dll"),
    ("streamline/sl.common.dll", "bin/streamline/sl.common.dll"),
    ("streamline/sl.dlss.dll", "bin/streamline/sl.dlss.dll"),
    ("streamline/sl.dlss_d.dll", "bin/streamline/sl.dlss_d.dll"),
    ("streamline/sl.dlss_g.dll", "bin/streamline/sl.dlss_g.dll"),
    ("streamline/sl.pcl.dll", "bin/streamline/sl.pcl.dll"),
    ("streamline/sl.reflex.dll", "bin/streamline/sl.reflex.dll"),
];

/// What the launcher downloads only for who turns it on: DLSS 5 and Ray Reconstruction. Without them the engine leaves
/// these two off.
const CHOSEN: [&str; 2] = ["dlss/nvngx_dlssnr.dll", "dlss/nvngx_dlssd.dll"];

/// The game's folder, made if it is not there or was made from other files or by other tools.
pub fn prepare(here: &Path, title: &Path, engine: &Path) -> Res<PathBuf> {
    let folder = crate::place(here, FOLDER, "jogo-020");
    let stamp = stamp(title)?;
    let made_from = crate::place(&folder, STAMP, "preparado.txt");
    if !fs::read_to_string(&made_from).is_ok_and(|now| now == stamp) || !folder.join("larp.exe").is_file() {
        println!("Preparando o jogo para esta versao (so na primeira vez)...");
        convert(here, title, engine, &folder)?;
        fs::write(folder.join(STAMP), &stamp).map_err(|e| format!("{}: {e}", folder.display()))?;
        println!("Jogo preparado. Os arquivos originais nao foram alterados.");
    }
    let missing = link_libraries(here, &folder)?;
    if !missing.is_empty() {
        return Err(format!(
            "faltam arquivos que o Launcher baixa: {}. Abra o Launcher uma vez para ele baixar, e tente de novo",
            missing.join(", ")
        ));
    }
    Ok(folder)
}

/// Changes with the title's file and with the tools carried.
fn stamp(title: &Path) -> Res<String> {
    let meta = fs::metadata(title).map_err(|e| format!("{}: {e}", title.display()))?;
    let when = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    // FNV-1a, only to tell one set of tools from another.
    let tools = TOOLS.iter().flat_map(|(_, bytes)| bytes.iter()).fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3)
    });
    Ok(format!("{} {when} {tools:016x}\n", meta.len()))
}

fn convert(here: &Path, title: &Path, engine: &Path, folder: &Path) -> Res<()> {
    let said = |at: &Path| { let at = at.display().to_string(); move |e: std::io::Error| format!("{at}: {e}") };
    let tools = crate::place(here, "tools", "ferramentas-020");
    fs::create_dir_all(&tools).map_err(said(&tools))?;
    for (name, bytes) in TOOLS {
        let to = tools.join(name);
        if !fs::read(&to).is_ok_and(|now| now == *bytes) {
            fs::write(&to, bytes).map_err(said(&to))?;
        }
    }
    // Under another name until it is whole. Both folders are this file's own work.
    let part = here.join("game-making");
    for old in [&part, &folder.to_path_buf()] {
        if old.exists() {
            fs::remove_dir_all(old).map_err(said(old))?;
        }
    }
    let game = title.parent().ok_or("sem pasta do jogo")?;
    let out = Command::new(tools.join("larp-convert.exe"))
        .arg("convert")
        .args(FLAGS)
        .arg("--game-dir").arg(game)
        .arg("--title-exe").arg(title)
        .arg("--tools-dir").arg(&tools)
        .arg("--out-dir").arg(&part)
        .arg("--runtime-dll").arg(engine)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("nao consegui abrir o conversor: {e}"))?;
    if !out.status.success() {
        let text = String::from_utf8_lossy(&out.stderr);
        let why = text.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("sem explicacao").to_owned();
        return Err(format!("nao consegui preparar o jogo. A versao suportada e a 1.0.2.1 para Xbox Series. Detalhe: {why}"));
    }
    fs::rename(&part, folder).map_err(said(folder))
}

/// Puts each library in its place; gives back those that are not there and the game does not open without.
fn link_libraries(here: &Path, folder: &Path) -> Res<Vec<&'static str>> {
    let mut missing = Vec::new();
    for (from, to) in LIBRARIES {
        let (source, dest) = (here.join(from), folder.join(to));
        let Ok(meta) = fs::metadata(&source) else {
            if !missing.contains(&from) && !CHOSEN.contains(&from) {
                missing.push(from);
            }
            continue;
        };
        // A link shares both; a copy keeps the time.
        if fs::metadata(&dest).is_ok_and(|d| d.len() == meta.len() && d.modified().ok() == meta.modified().ok()) {
            continue;
        }
        let place = || -> std::io::Result<()> {
            fs::create_dir_all(dest.parent().unwrap_or(folder))?;
            if dest.exists() {
                fs::remove_file(&dest)?;
            }
            fs::hard_link(&source, &dest).or_else(|_| fs::copy(&source, &dest).map(drop))
        };
        place().map_err(|e| format!("{}: {e}", dest.display()))?;
    }
    Ok(missing)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn libraries_are_linked_again_when_they_change_and_the_missing_are_named_once() {
        let root = std::env::temp_dir().join(format!("ponte-libs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let folder = root.join(FOLDER);
        for (from, _) in LIBRARIES.iter().filter(|(f, _)| *f != "dlss/nvngx_dlss.dll") {
            let at = root.join(from);
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(at, from).unwrap();
        }
        assert_eq!(link_libraries(&root, &folder).unwrap(), ["dlss/nvngx_dlss.dll"]);
        fs::write(root.join("dlss/nvngx_dlss.dll"), "one").unwrap();
        assert!(link_libraries(&root, &folder).unwrap().is_empty());
        // Never turned on, never downloaded: the game opens all the same.
        let bare = root.join("bare");
        for chosen in CHOSEN {
            fs::remove_file(root.join(chosen)).unwrap();
        }
        assert!(link_libraries(&root, &bare).unwrap().is_empty());
        assert!(bare.join("bin/dlss/nvngx_dlss.dll").is_file() && !bare.join("bin/dlss/nvngx_dlssd.dll").exists());
        fs::remove_file(root.join("SDL3.dll")).unwrap();
        fs::write(root.join("SDL3.dll"), "newer one").unwrap();
        assert!(link_libraries(&root, &folder).unwrap().is_empty());
        assert_eq!(fs::read(folder.join("SDL3.dll")).unwrap(), b"newer one");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_title_that_is_not_the_supported_one_is_refused_and_nothing_is_left() {
        let root = std::env::temp_dir().join(format!("ponte-jogo-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let title = root.join("game_scarlett_master.exe");
        fs::write(&title, b"MZ not the game").unwrap();
        let engine = crate::unpack_engine(&root).unwrap();
        assert!(prepare(&root, &title, &engine).unwrap_err().contains("nao consegui preparar"));
        assert!(!root.join(FOLDER).exists() && !root.join("game-making").exists());
        fs::remove_dir_all(&root).unwrap();
    }
}
