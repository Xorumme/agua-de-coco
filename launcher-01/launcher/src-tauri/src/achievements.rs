//! What the game has written about its achievements, read from the saves it plays from.

use std::{collections::HashMap, fs::File, io::Read, path::{Path, PathBuf}};

use serde::{Deserialize, Serialize};

const LIMIT: u64 = 1024 * 1024;

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Progress {
    id: u32,
    percent: u8,
    unlocked_at: Option<u64>,
}

#[derive(Deserialize)]
struct Saved {
    #[serde(default)]
    entries: HashMap<String, Entry>,
}

#[derive(Deserialize)]
struct Entry {
    #[serde(default)]
    percent: f64,
    #[serde(default)]
    unlocked_at: Option<u64>,
}

fn read(folder: &Path) -> Option<Vec<Progress>> {
    let mut text = String::new();
    File::open(folder.join("7952987A/achievements.json")).ok()?.take(LIMIT).read_to_string(&mut text).ok()?;
    let saved: Saved = serde_json::from_str(&text).ok()?;
    let mut list: Vec<_> = saved
        .entries
        .into_iter()
        .filter_map(|(id, entry)| {
            Some(Progress { id: id.parse().ok()?, percent: entry.percent.clamp(0.0, 100.0) as u8, unlocked_at: entry.unlocked_at })
        })
        .collect();
    list.sort_by_key(|item| item.id);
    Some(list)
}

/// A save folder with nothing in it yet is a new game, not an error.
#[tauri::command(async)]
pub(crate) fn achievements(data_dir: PathBuf) -> Vec<Progress> {
    read(&crate::config::played_dir(&data_dir)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_the_game_wrote_and_nothing_from_a_missing_or_broken_file() {
        let dir = tempfile::tempdir().unwrap();
        assert!(achievements(dir.path().to_owned()).is_empty());
        let folder = dir.path().join("7952987A");
        std::fs::create_dir(&folder).unwrap();
        let file = folder.join("achievements.json");
        std::fs::write(
            &file,
            r#"{"schema":1,"title_id":"7952987A","entries":{"12":{"percent":140,"unlocked_at":1798000000},"1":{"percent":37.5,"unlocked_at":null,"imported":true},"x":{"percent":1}}}"#,
        )
        .unwrap();
        assert_eq!(
            achievements(dir.path().to_owned()),
            [Progress { id: 1, percent: 37, unlocked_at: None }, Progress { id: 12, percent: 100, unlocked_at: Some(1798000000) }]
        );
        std::fs::write(&file, "{").unwrap();
        assert!(achievements(dir.path().to_owned()).is_empty());
    }
}
