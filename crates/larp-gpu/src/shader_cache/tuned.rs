//! The programs a shader tune table of this run translates otherwise than the table built in
//! (`packaging/shader_tune_table.json`) does. The key of a PC bindless pass is made of its
//! containers, not of the rules they are translated by: without these tags a table that is
//! changed goes on being served the translations made before it.
//!
//! A program tuned as it is built in has no tag, so its key is the one it always had.

use std::collections::HashMap;
use std::sync::OnceLock;

use larp_shader_abi::file_rules::{file_rules, tune_json_disabled};
use serde_json::{Map, Value};

const BUILT_IN: &str = include_str!("../../../../packaging/shader_tune_table.json");

/// What goes into the key for `program`, tuned otherwise than it is built in.
pub(super) fn tag(program: u64) -> Option<u64> {
    static TAGS: OnceLock<HashMap<u64, u64>> = OnceLock::new();
    TAGS.get_or_init(|| {
        let rules = file_rules();
        let named = std::env::var_os("LARP_SHADER_TUNE_JSON");
        let text = |read: &larp_shader_abi::file_rules::FileRead| read.text.clone().ok();
        let table = rules.tune.as_ref().and_then(|tune| text(&tune.read));
        let packs: Vec<String> = rules.overrides.iter().filter_map(text).collect();
        let tags = tags(BUILT_IN, tune_json_disabled(named.as_deref()), table.as_deref(), &packs);
        if !tags.is_empty() {
            tracing::info!(programs = tags.len(), "shader tune table: programs tuned otherwise than built in");
        }
        tags
    })
    .get(&program)
    .copied()
}

fn entries(text: &str) -> Map<String, Value> {
    match serde_json::from_str(text) {
        Ok(Value::Object(mut top)) => match top.remove("shaders") {
            Some(Value::Object(shaders)) => shaders,
            _ => top,
        },
        _ => Map::new(),
    }
}

fn tags(built_in: &str, disabled: bool, table: Option<&str>, packs: &[String]) -> HashMap<u64, u64> {
    let built = entries(built_in);
    let mut now = if disabled { Map::new() } else { built.clone() };
    for text in table.into_iter().chain(packs.iter().map(String::as_str)) {
        now.extend(entries(text));
    }
    let gone = built.keys().filter(|hash| !now.contains_key(*hash)).map(|hash| (hash, &Value::Null));
    now.iter()
        .filter(|(hash, tuned)| built.get(*hash) != Some(tuned))
        .chain(gone)
        .filter_map(|(hash, tuned)| {
            let program = u64::from_str_radix(hash.trim_start_matches("0x"), 16).ok().filter(|_| hash.len() >= 16)?;
            let digest = blake3::hash(tuned.to_string().as_bytes());
            Some((program, u64::from_le_bytes(digest.as_bytes()[..8].try_into().expect("8 bytes"))))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUILT: &str = r#"{"version":1,"shaders":{"00000000000000aa":{"byte_loop":true},"00000000000000bb":{"licm_mode":"Off"}}}"#;

    #[test]
    fn only_a_program_tuned_otherwise_is_tagged() {
        assert!(tags(BUILT, false, None, &[]).is_empty());
        assert!(tags(BUILT, false, Some(BUILT), &[]).is_empty());
        assert!(tags(BUILT, false, Some("not a table"), &[]).is_empty());
        let one = r#"{"shaders":{"00000000000000aa":{"byte_loop":true},"00000000000000cc":{"sink_lca":"Off"}}}"#;
        let tagged = tags(BUILT, false, Some(one), &[]);
        assert_eq!(tagged.keys().copied().collect::<Vec<_>>(), [0xcc]);
        let other = r#"{"shaders":{"00000000000000cc":{"sink_lca":"Full"}}}"#;
        assert_ne!(tags(BUILT, false, Some(other), &[])[&0xcc], tagged[&0xcc]);
        assert_eq!(tags(BUILT, false, None, &[one.to_owned()]), tagged);
    }

    #[test]
    fn a_table_turned_off_tags_what_is_built_in() {
        let mut off: Vec<u64> = tags(BUILT, true, None, &[]).into_keys().collect();
        off.sort_unstable();
        assert_eq!(off, [0xaa, 0xbb]);
    }

    #[test]
    fn the_packaged_table_leaves_every_key_as_it_was() {
        assert_eq!(entries(BUILT_IN).len(), 92);
        assert!(tags(BUILT_IN, false, Some(BUILT_IN), &[]).is_empty());
    }
}
