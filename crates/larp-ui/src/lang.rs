//! The interface's texts in another language, looked up by their English text. (Agua de Coco)
//!
//! The pages are written in English. Where a text is drawn ([`crate::views`]) it is looked up
//! here first, so a text without a translation is shown as written and a page needs no change
//! to be translated. A text is looked up whole in the table of `lang/`, sorted by the English
//! text; one a page wrote values into (`3 settings need a restart`) is then tried against the
//! shapes of `lang/`, which have `{}` where a value goes, and each value is looked up in turn.
//! Nothing here takes memory from the heap: a frame of the interface is drawn without it.

use std::fmt;
use std::ops::Deref;
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

pub const ENGLISH: u8 = 0;
pub const PORTUGUESE: u8 = 1;

static LANGUAGE: AtomicU8 = AtomicU8::new(ENGLISH);

/// The language a setting's word names (`pt`, `pt-BR`, `portugues`): English for any other.
pub fn parse(word: &str) -> u8 {
    let word = word.trim().to_ascii_lowercase();
    if word.starts_with("pt") || word.starts_with("portugu") { PORTUGUESE } else { ENGLISH }
}

pub fn set(language: u8) {
    LANGUAGE.store(language, Relaxed);
}

pub fn language() -> u8 {
    LANGUAGE.load(Relaxed)
}

/// A text as it is said: the page's own or the table's, or one made here from a shape.
#[derive(Clone, Copy)]
pub enum Said<'a> {
    As(&'a str),
    Made(Made),
}

/// The longest text made from a shape, in bytes: a longer one is shown as the page wrote it.
const MADE: usize = 240;

/// A text made from a shape and its values, held in place.
#[derive(Clone, Copy)]
pub struct Made {
    bytes: [u8; MADE],
    len: usize,
}

impl Made {
    fn new() -> Self {
        Self { bytes: [0; MADE], len: 0 }
    }

    /// Adds `text` whole, or says there is no room for it.
    fn push(&mut self, text: &str) -> Option<()> {
        let end = self.len.checked_add(text.len()).filter(|&end| end <= MADE)?;
        self.bytes[self.len..end].copy_from_slice(text.as_bytes());
        self.len = end;
        Some(())
    }

    /// Only whole texts were added, so the bytes are a text.
    fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len]).unwrap_or("")
    }
}

impl Deref for Said<'_> {
    type Target = str;

    fn deref(&self) -> &str {
        match self {
            Said::As(text) => text,
            Said::Made(made) => made.as_str(),
        }
    }
}

impl fmt::Display for Said<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self)
    }
}

impl fmt::Debug for Said<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, f)
    }
}

impl PartialEq<&str> for Said<'_> {
    fn eq(&self, other: &&str) -> bool {
        &**self == *other
    }
}

/// `text` in the language in use, or `text` itself where there is none for it.
#[inline]
pub fn tr(text: &str) -> Said<'_> {
    match LANGUAGE.load(Relaxed) {
        ENGLISH => Said::As(text),
        language => say(language, text, 0),
    }
}

/// `text` in `language`, whichever is in use: what a test of one language's widths asks.
pub fn in_language(language: u8, text: &str) -> Said<'_> {
    if language == ENGLISH { Said::As(text) } else { say(language, text, 0) }
}

type Pairs = &'static [(&'static str, &'static str)];

/// The whole texts of `language`, sorted by the English one, and its shapes.
pub fn tables(language: u8) -> (Pairs, Pairs) {
    if language == PORTUGUESE { (PORTUGUESE_TEXTS, PORTUGUESE_SHAPES) } else { (&[], &[]) }
}

/// A value of a shape is looked up as a text of its own, and no deeper than this.
const DEPTH: u8 = 2;

fn say(language: u8, text: &str, depth: u8) -> Said<'_> {
    let (texts, shapes) = tables(language);
    if let Ok(at) = texts.binary_search_by(|(english, _)| (*english).cmp(text)) {
        return Said::As(texts[at].1);
    }
    if depth < DEPTH {
        for (english, other) in shapes {
            if let Some(made) = fill(language, english, other, text, depth) {
                return Said::Made(made);
            }
        }
    }
    Said::As(text)
}

/// The most values a shape has.
const VALUES: usize = 4;

/// What `text` has where `shape` has `{}`, if `text` is of that shape: the parts between the
/// `{}` are found in their order, the first at the start of `text` and the last at its end.
fn values<'a>(shape: &str, text: &'a str) -> Option<([&'a str; VALUES], usize)> {
    let mut parts = shape.split("{}");
    let mut rest = text.strip_prefix(parts.next()?)?;
    let mut parts = parts.peekable();
    let mut found = [""; VALUES];
    let mut n = 0;
    while let Some(part) = parts.next() {
        if n == VALUES {
            return None;
        }
        let at = if parts.peek().is_none() {
            if !rest.ends_with(part) {
                return None;
            }
            rest.len() - part.len()
        } else if part.is_empty() {
            return None;
        } else {
            rest.find(part)?
        };
        found[n] = &rest[..at];
        n += 1;
        rest = &rest[at + part.len()..];
    }
    (n > 0).then_some((found, n))
}

/// `other` with its `{0}`, `{1}`.. replaced by the values `text` has for `shape`.
fn fill(language: u8, shape: &str, other: &str, text: &str, depth: u8) -> Option<Made> {
    let (found, n) = values(shape, text)?;
    let mut out = Made::new();
    let mut rest = other;
    while let Some(open) = rest.find('{') {
        out.push(&rest[..open])?;
        let which = usize::from(rest.as_bytes().get(open + 1)?.wrapping_sub(b'0'));
        if which >= n || rest.as_bytes().get(open + 2) != Some(&b'}') {
            return None;
        }
        out.push(&say(language, found[which], depth + 1))?;
        rest = &rest[open + 3..];
    }
    out.push(rest)?;
    Some(out)
}

static PORTUGUESE_TEXTS: Pairs = include!("lang/pt.rs");
static PORTUGUESE_SHAPES: Pairs = include!("lang/pt_shapes.rs");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_sorted_and_names_each_text_once() {
        for pair in PORTUGUESE_TEXTS.windows(2) {
            assert!(pair[0].0 < pair[1].0, "{:?} is not before {:?}", pair[0].0, pair[1].0);
        }
    }

    #[test]
    fn a_whole_text_has_no_place_for_a_value_and_is_never_empty() {
        for (english, portuguese) in PORTUGUESE_TEXTS {
            assert!(!portuguese.is_empty(), "{english:?}");
            assert!(!english.contains('{') && !portuguese.contains('{'), "{english:?}");
        }
    }

    #[test]
    fn a_shape_names_only_the_values_it_has() {
        for (english, portuguese) in PORTUGUESE_SHAPES {
            let n = english.matches("{}").count();
            assert!((1..=VALUES).contains(&n), "{english:?}");
            assert!(!english.contains("{}{}"), "{english:?}: two values with nothing between");
            assert_eq!(english.matches('{').count(), n, "{english:?}");
            let probe: String = english.replace("{}", "7");
            let filled = fill(PORTUGUESE, english, portuguese, &probe, 0);
            assert!(filled.is_some(), "{english:?} names a value it has not: {portuguese:?}");
            for which in 0..n {
                assert!(portuguese.contains(&format!("{{{which}}}")), "{english:?} drops value {which}");
            }
        }
    }

    #[test]
    fn every_portuguese_text_can_be_drawn_in_both_weights() {
        let text = crate::text::TextSystem::new();
        for (english, portuguese) in PORTUGUESE_TEXTS.iter().chain(PORTUGUESE_SHAPES) {
            let missing = text.missing_glyphs(portuguese);
            assert!(missing.is_empty(), "{english:?} misses {missing:?}");
        }
    }

    #[test]
    fn a_text_values_were_written_into_is_said_with_them() {
        let pt = |text| in_language(PORTUGUESE, text).to_string();
        assert_eq!(pt("3 settings need a game restart to apply"), "3 ajustes precisam reiniciar o jogo para valer");
        assert_eq!(pt("1 setting needs a game restart to apply"), "1 ajuste precisa reiniciar o jogo para valer");
        assert_eq!(pt("Auto-Fix: Motion Blur turned Off"), "Autocorreção: Borrão de movimento passou para Desligado");
        assert_eq!(pt("Frame generation off"), "Geração de quadros desligada");
        assert_eq!(pt("12 / 40 Unlocked"), "12 / 40 liberadas");
    }

    #[test]
    fn the_values_of_a_shape_are_found_in_their_order() {
        assert_eq!(values("{} / {} Unlocked", "12 / 40 Unlocked"), Some((["12", "40", "", ""], 2)));
        assert_eq!(values("Search: {}", "Search: "), Some((["", "", "", ""], 1)));
        assert_eq!(values("Search: {}", "Research: x"), None);
        assert_eq!(values("{} changed but couldn't be saved", "HDR changed"), None);
        assert_eq!(values("no value here", "no value here"), None);
    }

    #[test]
    fn a_text_too_long_to_make_is_shown_as_written() {
        let long = format!("Screenshot saved to {}", "x".repeat(MADE));
        assert_eq!(in_language(PORTUGUESE, &long), long.as_str());
        let fits = format!("Screenshot saved to {}", "x".repeat(MADE - 40));
        assert!(in_language(PORTUGUESE, &fits).starts_with("Captura salva em x"));
    }

    #[test]
    fn a_text_without_a_translation_is_shown_as_written() {
        assert_eq!(in_language(PORTUGUESE, "no such text, by design"), "no such text, by design");
        assert_eq!(in_language(ENGLISH, "Off"), "Off");
        assert_eq!(in_language(PORTUGUESE, "Off"), "Desligado");
        assert_eq!(parse(" PT-br "), PORTUGUESE);
        assert_eq!(parse("Portugues"), PORTUGUESE);
        assert_eq!(parse("en"), ENGLISH);
        assert_eq!(parse(""), ENGLISH);
    }
}
