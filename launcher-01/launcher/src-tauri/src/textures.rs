//! The state of the texture packs, as the core itself tells it.

use crate::{Reply, config, process};
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Textures {
    /// `ready`, `partial` or `none`.
    state: String,
    needed: u64,
    free: u64,
    folder: String,
}

fn parse(text: &str) -> Option<Textures> {
    let mut parts = text.lines().find_map(|l| l.strip_prefix("TEXTURES "))?.splitn(4, ' ');
    let state = parts.next().filter(|s| matches!(*s, "ready" | "partial" | "none"))?.to_owned();
    Some(Textures {
        state,
        needed: parts.next()?.parse().ok()?,
        free: parts.next()?.parse().ok()?,
        folder: parts.next()?.trim().to_owned(),
    })
}

fn read(exe: &Path, game: &Path) -> Result<Textures> {
    config::validate_runner_target(exe)?;
    config::validate_path("gameDir", game)?;
    let output = crate::platform::command(exe)
        .current_dir(process::runtime_dir(exe)?)
        .arg("textures")
        .arg(game)
        .arg("--state")
        .stdin(std::process::Stdio::null())
        .output()?;
    ensure!(output.status.success(), "The core could not tell the state of the textures");
    // A core from before this command answers with its usage instead.
    parse(&String::from_utf8_lossy(&output.stdout)).context("This core does not prepare textures")
}

/// Nothing, rather than an error, where the core is older or a folder is not set yet.
#[tauri::command]
pub(crate) async fn texture_state(larp_exe: PathBuf, game_dir: PathBuf) -> Reply<Option<Textures>> {
    tauri::async_runtime::spawn_blocking(move || read(&larp_exe, &game_dir).ok()).await.map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_core_says_is_read_whole_and_anything_else_is_not() {
        let said = parse("x\nTEXTURES partial 70 99 D:\\Minhas texturas\r\n").unwrap();
        assert_eq!((said.state.as_str(), said.needed, said.free, said.folder.as_str()), ("partial", 70, 99, "D:\\Minhas texturas"));
        for other in ["", "TEXTURES", "TEXTURES what 1 2 C:\\", "TEXTURES none x 2 C:\\", "TEXTURES none 1 2", "Uso: aguadecoco.exe run"] {
            assert_eq!(parse(other), None, "{other}");
        }
    }
}
