//! The texture packs, made from the player's own files by the baker carried in this file.
//!
//! They go to `textures`, or to the folder that `textures.txt` names (another disk, say). Packs
//! already whole are kept, so work that was stopped goes on from where it was. The game uses them
//! once all are made, which [`READY`] says, and never touches the player's files.

use std::{
    env, fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
    time::Duration,
};

use crate::Res;

static BAKER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/baker"));
const FOLDER: &str = "textures";
const NAMED: &str = "textures.txt";
/// What the packs were made from; written last, so a folder without it is not whole.
const READY: &str = "ready.txt";
/// The packs made so far, each with what it was made from, as in [`READY`].
const MADE: &str = "made.txt";
/// Held open by the one that is making them.
const BUSY: &str = "busy";
/// Left free on the disk, over what the packs take.
const SPARE: u64 = 3 << 30;

/// Where the packs of this installation go.
pub fn folder(here: &Path) -> PathBuf {
    let folder = named_folder(here);
    // One being filled by an earlier version keeps its names until that ends.
    if folder.join("em-uso").is_file() && fs::remove_file(folder.join("em-uso")).is_err() {
        return folder;
    }
    for (new, old) in [(READY, "prontas.txt"), (MADE, "feitas.txt")] {
        crate::place(&folder, new, old);
    }
    folder
}

fn named_folder(here: &Path) -> PathBuf {
    let named = fs::read_to_string(crate::place(here, NAMED, "texturas.txt")).unwrap_or_default();
    let named = named.trim_start_matches('\u{feff}').trim().trim_matches('"');
    if named.is_empty() { crate::place(here, FOLDER, "texturas-020") } else { here.join(named) }
}

/// The folder, if every pack in it was made from the game's files as they are now.
pub fn ready(here: &Path, game: &Path) -> Option<PathBuf> {
    let folder = folder(here);
    let made = fs::read_to_string(folder.join(READY)).ok()?;
    let found = archives(game).ok()?;
    (made == stamp(&found) && found.iter().all(|a| folder.join(a.pack()).is_file())).then_some(folder)
}

struct Archive {
    /// From the game's folder, with `/`.
    name: String,
    len: u64,
    when: u64,
}

impl Archive {
    fn pack(&self) -> PathBuf {
        Path::new(&self.name).with_extension("txp")
    }

    fn line(&self) -> String {
        format!("{} {} {}\n", self.len, self.when, self.name)
    }
}

/// Every texture archive of the game, in order.
fn archives(game: &Path) -> std::io::Result<Vec<Archive>> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<Archive>) -> std::io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                walk(root, &path, out)?;
            } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("ttpf")) {
                let meta = entry.metadata()?;
                let when = meta.modified()?.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
                let name = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
                out.push(Archive { name, len: meta.len(), when });
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(game, game, &mut out)?;
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

fn stamp(found: &[Archive]) -> String {
    found.iter().map(Archive::line).collect()
}

/// What is still to be written, from above: together the packs are less than a tenth larger than
/// their archives. One made from another version of its archive is made again, beside the old one.
fn still_needed(found: &[Archive], folder: &Path) -> u64 {
    let made = fs::read_to_string(folder.join(MADE)).unwrap_or_default();
    let made: std::collections::HashSet<_> = made.split_inclusive('\n').collect();
    let current = |a: &&Archive| made.contains(a.line().as_str()) && folder.join(a.pack()).is_file();
    found.iter().filter(|a| !current(a)).map(|a| a.len + a.len / 10).sum()
}

/// None while another is making the packs. Let go of by itself, however this process ends.
fn hold(folder: &Path) -> Option<fs::File> {
    let mut open = fs::OpenOptions::new();
    open.write(true).create(true).truncate(false);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        open.share_mode(0);
    }
    open.open(folder.join(BUSY)).ok()
}

/// What the player should know when the game opens without its own packs.
pub fn notice(here: &Path) -> Option<String> {
    let folder = folder(here);
    if here.join(NAMED).is_file() && !folder.is_dir() {
        return Some(format!("a pasta de texturas {} nao foi encontrada: o disco esta ligado?", folder.display()));
    }
    (folder.join(BUSY).is_file() && hold(&folder).is_none())
        .then(|| "as texturas ainda estao sendo preparadas: o jogo pode engasgar ate terminar".into())
}

#[cfg(windows)]
fn free_space(dir: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetDiskFreeSpaceExW(dir: *const u16, ours: *mut u64, total: *mut u64, free: *mut u64) -> i32;
    }
    let wide: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
    let mut ours = 0;
    // SAFETY: the name ends in zero and the place for the answer lives through the call.
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &raw mut ours, core::ptr::null_mut(), core::ptr::null_mut()) };
    (ok != 0).then_some(ours)
}

fn gb(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / f64::from(1 << 30)).replace('.', ",")
}

/// For the launcher: `TEXTURES <ready|partial|none> <bytes to write> <bytes free> <folder>`.
pub fn say_state(here: &Path, game: &Path) -> Res<()> {
    let found = archives(game).map_err(|e| format!("{}: {e}", game.display()))?;
    let own = folder(here);
    let need = still_needed(&found, &own);
    // The folder may be still to be made: its disk is that of the nearest one there is.
    let free = own.ancestors().find(|d| d.is_dir()).and_then(free_space).unwrap_or(0);
    let (state, need, at) = if let Some(at) = ready(here, game) {
        ("ready", 0, at)
    } else if found.iter().any(|a| own.join(a.pack()).is_file()) {
        ("partial", need + SPARE, own)
    } else {
        ("none", need + SPARE, own)
    };
    println!("TEXTURES {state} {need} {free} {}", at.display());
    Ok(())
}

/// Makes the packs that are missing. `PROGRESS <done>/<total>`, in MiB, says how far it is, as the launcher reads it.
pub fn make(here: &Path, game: &Path) -> Res<()> {
    if let Some(at) = ready(here, game) {
        println!("Texturas ja prontas em {}.", at.display());
        return Ok(());
    }
    let found = archives(game).map_err(|e| format!("{}: {e}", game.display()))?;
    if found.is_empty() {
        return Err("nao achei as texturas nos arquivos do jogo (.ttpf)".into());
    }
    let to = folder(here);
    fs::create_dir_all(&to).map_err(|e| format!("{}: {e}", to.display()))?;
    let _hold = hold(&to).ok_or("as texturas ja estao sendo preparadas em outra janela")?;
    let need = still_needed(&found, &to) + SPARE;
    if let Some(free) = free_space(&to).filter(|free| *free < need) {
        return Err(format!(
            "falta espaco para as texturas em {}: precisa de {} GB livres e ha {} GB. Libere espaco, ou escreva em {NAMED} uma pasta de outro disco",
            to.display(), gb(need), gb(free)
        ));
    }
    let tools = crate::place(here, "tools", "ferramentas-020");
    let baker = tools.join("larp-baker.exe");
    if !fs::read(&baker).is_ok_and(|now| now == BAKER) {
        fs::create_dir_all(&tools).and_then(|()| fs::write(&baker, BAKER)).map_err(|e| format!("{}: {e}", baker.display()))?;
    }
    println!("Preparando as texturas em {} (so na primeira vez; pode parar e continuar depois)...", to.display());
    let mut command = Command::new(&baker);
    command.arg("ttpf-bake").arg("--game-dir").arg(game).arg("--out-dir").arg(&to);
    // Each pack is read back whole, the ones kept from before too: the game trusts them afterwards.
    let threads = thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(2).max(1));
    command.arg("--verify-after-write").arg("--threads").arg(threads.to_string());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const BELOW_NORMAL: u32 = 0x4000;
        command.creation_flags(BELOW_NORMAL);
    }
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("nao consegui abrir a ferramenta de texturas: {e}"))?;
    let _job = crate::close_with_us(&child);
    let errors = child.stderr.take().map(|from| thread::spawn(move || std::io::read_to_string(from).unwrap_or_default()));

    let total = found.iter().map(|a| a.len).sum::<u64>() >> 20;
    let (done, over) = (Arc::new(AtomicU64::new(0)), Arc::new(AtomicBool::new(false)));
    // The packs are made one at a time, in the order of `found`: the one under way counts too.
    let watch = {
        let (done, over, to) = (done.clone(), over.clone(), to.clone());
        let parts: Vec<_> = found.iter().map(|a| (a.pack().with_extension("txp.part"), a.len)).collect();
        thread::spawn(move || {
            let mut said = u64::MAX;
            while !over.load(Ordering::Acquire) {
                let now = done.load(Ordering::Acquire);
                let part = parts.iter().find_map(|(p, len)| fs::metadata(to.join(p)).ok().map(|m| m.len().min(*len))).unwrap_or(0);
                let now = ((now + part) >> 20).min(total);
                if now != said {
                    println!("PROGRESS {now}/{total}");
                    said = now;
                }
                thread::sleep(Duration::from_millis(700));
            }
        })
    };
    let mut made = String::new();
    for line in child.stdout.take().into_iter().flat_map(|out| BufReader::new(out).lines()).map_while(Result::ok) {
        let name = line.strip_prefix("kept ").or_else(|| line.strip_prefix("baked ").and_then(|l| l.split(" textures=").next()));
        if let Some(one) = name.and_then(|name| found.iter().find(|a| a.name == name)) {
            done.fetch_add(one.len, Ordering::AcqRel);
            made += &one.line();
            // Only for the count of the space still needed: the baker looks at the packs themselves.
            let _ = fs::write(to.join(MADE), &made);
        }
    }
    let status = child.wait().map_err(|e| e.to_string());
    over.store(true, Ordering::Release);
    let _ = watch.join();
    let why = errors.and_then(|t| t.join().ok()).unwrap_or_default();
    if !status?.success() {
        let why = why.lines().find(|l| !l.trim().is_empty()).unwrap_or("sem explicacao").to_owned();
        return Err(format!("nao consegui preparar as texturas. O que ja ficou pronto foi guardado. Detalhe: {why}"));
    }
    if let Some(missing) = found.iter().find(|a| !to.join(a.pack()).is_file()) {
        return Err(format!("a textura {} nao foi preparada", missing.name));
    }
    fs::write(to.join(READY), stamp(&found)).map_err(|e| format!("{}: {e}", to.display()))?;
    println!("PROGRESS {total}/{total}");
    println!("Texturas prontas: {} pacotes. Os arquivos originais nao foram alterados.", found.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(name: &str) -> PathBuf {
        let root = env::temp_dir().join(format!("ponte-texturas-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("jogo/data/ui")).unwrap();
        fs::create_dir_all(root.join("nosso")).unwrap();
        root
    }

    #[test]
    fn packs_are_used_only_whole_and_only_for_the_files_they_were_made_from() {
        let root = place("inteiras");
        let (here, game) = (root.join("nosso"), root.join("jogo"));
        fs::write(game.join("data/ui/a.ttpf"), [0; 100]).unwrap();
        fs::write(game.join("b.ttpf"), [0; 50]).unwrap();
        fs::write(game.join("b.txt"), "no").unwrap();
        let found = archives(&game).unwrap();
        assert_eq!(found.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["b.ttpf", "data/ui/a.ttpf"]);
        let to = here.join(FOLDER);
        assert_eq!(still_needed(&found, &to), 165);
        fs::create_dir_all(to.join("data/ui")).unwrap();
        fs::write(to.join("b.txp"), "b").unwrap();
        assert_eq!(still_needed(&found, &to), 165, "not known to be whole");
        fs::write(to.join(MADE), found[0].line()).unwrap();
        assert_eq!(still_needed(&found, &to), 110);
        fs::write(to.join(READY), stamp(&found)).unwrap();
        assert_eq!(ready(&here, &game), None, "one is missing");
        fs::write(to.join("data/ui/a.txp"), "a").unwrap();
        assert_eq!(ready(&here, &game), Some(to.clone()));
        fs::write(game.join("b.ttpf"), [0; 51]).unwrap();
        assert_eq!(ready(&here, &game), None, "the game changed");
        assert_eq!(still_needed(&archives(&game).unwrap(), &to), 56 + 110, "its pack is made again");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn another_folder_can_be_named() {
        let root = place("pasta");
        let here = root.join("nosso");
        assert_eq!(folder(&here), here.join(FOLDER));
        fs::write(here.join(NAMED), "\u{feff}\"D:\\Texturas\"\r\n").unwrap();
        assert_eq!(folder(&here), Path::new("D:\\Texturas"));
        fs::write(here.join(NAMED), " \r\n").unwrap();
        assert_eq!(folder(&here), here.join(FOLDER));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn only_one_makes_the_packs_and_the_game_says_when_they_are_not_there() {
        let root = place("trava");
        let here = root.join("nosso");
        assert_eq!(notice(&here), None);
        let to = here.join(FOLDER);
        fs::create_dir_all(&to).unwrap();
        let first = hold(&to);
        assert!(first.is_some() && hold(&to).is_none());
        assert!(notice(&here).unwrap().contains("sendo preparadas"));
        fs::write(root.join("jogo/a.ttpf"), "x").unwrap();
        assert!(make(&here, &root.join("jogo")).unwrap_err().contains("outra janela"));
        drop(first);
        assert!(hold(&to).is_some());
        assert_eq!(notice(&here), None);
        fs::write(here.join(NAMED), root.join("longe").to_str().unwrap()).unwrap();
        assert!(notice(&here).unwrap().contains("nao foi encontrada"));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn files_that_are_not_textures_are_refused_and_nothing_is_called_ready() {
        let root = place("erradas");
        let (here, game) = (root.join("nosso"), root.join("jogo"));
        assert!(make(&here, &game).unwrap_err().contains("nao achei"));
        fs::write(game.join("b.ttpf"), "not an archive").unwrap();
        assert!(make(&here, &game).unwrap_err().contains("nao consegui preparar"));
        assert_eq!(ready(&here, &game), None);
        fs::remove_dir_all(&root).unwrap();
    }
}
