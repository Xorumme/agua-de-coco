//! The launcher and the game's F10 menu show and change the same settings.
//!
//! The launcher keeps `settings.ini`, the engine and F10 `lmb.toml`. Before the game opens and after it closes, what
//! was changed in the launcher since the last time is written to `lmb.toml`, and then what `lmb.toml` holds is written
//! back to the launcher's file. The first time only the second is done: the game's settings are the ones that count.

use std::{collections::BTreeMap, fs, path::Path};

/// How the value of a key of `settings.ini` is written in `lmb.toml`.
enum As {
    Bool,
    /// The numbers the launcher lists: one that is not there is shown as the nearest.
    Number(&'static [u32]),
    /// `75%` as `75`, among the ones the launcher lists.
    Percent(&'static [u32]),
    /// 0 to 1 in tenths, 0 as `off`.
    Tenths,
    /// 0 (`off`) to 10 as 0 to 100.
    Level,
    Same,
    Name(&'static [(&'static str, &'static str)]),
}

struct Link {
    /// The key in `settings.ini`, and what the launcher leaves out of the file: its default. Empty is the game's own.
    ini: &'static str,
    default: &'static str,
    section: &'static str,
    key: &'static str,
    form: As,
}

const fn link(ini: &'static str, default: &'static str, section: &'static str, key: &'static str, form: As) -> Link {
    Link { ini, default, section, key, form }
}

const QUARTERS: As = As::Percent(&[0, 25, 50, 75, 100]);

const LINKS: &[Link] = &[
    link("frame_rate", "", "display", "frame_rate", As::Number(&[20, 30, 40, 60, 120])),
    link("resolution", "", "display", "resolution", As::Same),
    link("display_mode", "borderless", "display", "window_mode", As::Name(&[("borderless", "borderless"), ("windowed", "windowed")])),
    link("hdr", "off", "display", "hdr", As::Bool),
    link("hdr_paper_white", "150", "display", "hdr_paper_white", As::Number(&[80, 100, 120, 150, 180, 203, 250, 300, 400, 500])),
    link("hdr_tonemap_peak", "950", "display", "hdr_peak_nits", As::Number(&[500, 600, 700, 800, 900, 950, 1000, 1200, 1500, 2000])),
    link("hdr_tonemap", "off", "display", "hdr_tonemap", As::Name(&[("off", "vanilla"), ("aces", "aces"), ("reinhard", "reinhard")])),
    link("neural_rendering", "off", "graphics", "dlss_nr", As::Bool),
    link("neural_rendering_scale", "50%", "graphics", "dlss_nr_scale", As::Percent(&[25, 50, 75, 100])),
    link("neural_rendering_strength", "100%", "graphics", "dlss_nr_intensity", As::Percent(&[20, 40, 60, 80, 100])),
    link("neural_rendering_skin_detail", "", "graphics", "dlss_nr_skin", QUARTERS),
    link("neural_rendering_detail", "100%", "graphics", "dlss_nr_structure", QUARTERS),
    link("neural_rendering_local_tone", "0%", "graphics", "dlss_nr_tone", QUARTERS),
    link("upscaler", "", "graphics", "upscaler", As::Name(&[("off", "off"), ("dlss", "dlss")])),
    link(
        "upscaler_mode",
        "",
        "graphics",
        "upscaler_mode",
        As::Name(&[
            ("native", "native"),
            ("ultra quality", "ultra-quality"),
            ("quality", "quality"),
            ("balanced", "balanced"),
            ("performance", "perf"),
            ("ultra performance", "ultra-perf"),
        ]),
    ),
    link("upscaler_sharpening", "0.2", "graphics", "sharpening", As::Tenths),
    link("upscaler_sharpener", "", "graphics", "sharpen_mode", As::Name(&[("cas", "cas"), ("nis", "nis")])),
    link("frame_generation", "off", "graphics", "fg_multiplier", As::Name(&[("off", "off"), ("2x", "2x"), ("3x", "3x"), ("4x", "4x")])),
    link("fg_hud_sharp", "off", "graphics", "fg_hud_sharp", As::Bool),
    link("reflex", "on", "graphics", "latency_mode", As::Name(&[("off", "off"), ("on", "reflex"), ("boost", "reflex_boost")])),
    link("ray_reconstruction", "off", "graphics", "ray_reconstruction", As::Bool),
    link("texture_detail", "full", "graphics", "texture_detail", As::Same),
    link("anisotropic_filtering", "on", "graphics", "aniso_16", As::Bool),
    link("motion_blur", "", "graphics", "motion_blur", As::Bool),
    link("depth_of_field", "on", "graphics", "depth_of_field", As::Bool),
    link("vignette", "on", "graphics", "vignette", As::Bool),
    link("aim_vignette", "on", "graphics", "aim_vignette", As::Bool),
    link("heat_haze", "on", "graphics", "heatwave", As::Bool),
    link("rain_fix", "", "graphics", "rain_fix", As::Bool),
    link("first_person", "off", "controls", "first_person", As::Bool),
    link("controller_vibration_strength", "10", "controls", "ds_vibration", As::Level),
    link("perf_overlay", "off", "ui", "perf_overlay", As::Name(&[("off", "off"), ("simple", "mini"), ("full", "medium")])),
    link("directional_shadow_quality", "", "graphics", "directional_shadow_quality", As::Same),
    link("local_shadow_quality", "", "graphics", "local_shadow_quality", As::Same),
    link("lod_scale", "", "graphics", "lod_scale", As::Same),
    link("reflection_quality", "", "graphics", "reflection_quality", As::Same),
    link("shadow_soft_shadows", "", "graphics", "soft_shadows", As::Same),
    link("tree_tessellation_enabled", "", "graphics", "tree_tessellation", As::Bool),
    link("volumetrics_quality", "", "graphics", "volumetrics_quality", As::Same),
    link("water_quality", "", "graphics", "water_quality", As::Same),
];

/// The rest of the launcher's `[untested]` and of the engine's `[raw_block]` have the same names.
const UNTESTED: &str = "untested";
const RAW: &str = "raw_block";

const MODE: &str = "upscaler_mode";
const RR_MODE: &str = "rr_mode";

fn quoted(text: &str) -> Option<String> {
    let plain = !text.is_empty() && text.chars().all(|c| c.is_ascii_alphanumeric() || " ._-/+%".contains(c));
    plain.then(|| format!("\"{text}\""))
}

fn nearest(list: &[u32], to: u32) -> Option<u32> {
    list.iter().copied().min_by_key(|n| n.abs_diff(to))
}

impl As {
    /// `settings.ini` to `lmb.toml`. `None`: a value the engine has no equal of, left out.
    fn to_toml(&self, value: &str) -> Option<String> {
        match self {
            As::Bool => match value {
                "on" => Some("true".to_owned()),
                "off" => Some("false".to_owned()),
                _ => None,
            },
            As::Number(_) => value.parse::<u32>().ok().map(|n| n.to_string()),
            As::Percent(_) => value.strip_suffix('%')?.parse::<u32>().ok().filter(|n| *n <= 100).map(|n| n.to_string()),
            As::Tenths if value == "off" => Some("0.0".to_owned()),
            As::Tenths => value.parse::<f32>().ok().filter(|n| (0.0..=1.0).contains(n)).map(|n| format!("{n:?}")),
            As::Level if value == "off" => Some("0".to_owned()),
            As::Level => value.parse::<u32>().ok().filter(|n| *n <= 10).map(|n| (n * 10).to_string()),
            As::Same => quoted(value),
            As::Name(names) => names.iter().find(|(ini, _)| *ini == value).map(|(_, toml)| format!("\"{toml}\"")),
        }
    }

    /// The way back. `None`: a value the launcher has no equal of, what it shows is left as it is.
    fn to_ini(&self, value: &str) -> Option<String> {
        let text = value.trim_matches('"');
        match self {
            As::Bool => match value {
                "true" => Some("on".to_owned()),
                "false" => Some("off".to_owned()),
                _ => None,
            },
            As::Number(list) => nearest(list, text.parse().ok().filter(|n| *n > 0)?).map(|n| n.to_string()),
            As::Percent(list) => nearest(list, text.parse().ok()?).map(|n| format!("{n}%")),
            As::Tenths => match (text.parse::<f32>().ok().filter(|n| (0.0..=1.0).contains(n))? * 10.0).round() as u32 {
                0 => Some("off".to_owned()),
                10 => Some("1".to_owned()),
                n => Some(format!("0.{n}")),
            },
            As::Level => match (text.parse::<u32>().ok()?.min(100) + 5) / 10 {
                0 => Some("off".to_owned()),
                n => Some(n.to_string()),
            },
            As::Same => (text != "default").then(|| text.to_owned()),
            As::Name(names) => names.iter().find(|(_, toml)| *toml == text).map(|(ini, _)| (*ini).to_owned()),
        }
    }
}

/// The values of a file, each by its section and key.
fn values(text: &str) -> BTreeMap<(&str, &str), &str> {
    let mut section = "";
    let mut all = BTreeMap::new();
    for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.split(']').next()) {
            section = name;
        } else if let Some((key, value)) = line.split([';', '#']).next().and_then(|l| l.split_once('=')) {
            all.insert((section, key.trim()), value.trim());
        }
    }
    all
}

/// What the launcher would show for `link`. With Ray Reconstruction on, the size it renders at is its own row, if set.
fn in_game(settings: &BTreeMap<(&str, &str), &str>, link: &Link) -> Option<String> {
    let get = |key| settings.get(&(link.section, key)).copied();
    let own = (link.ini == MODE && get("ray_reconstruction") == Some("true")).then(|| get(RR_MODE)).flatten();
    own.and_then(|value| link.form.to_ini(value)).or_else(|| link.form.to_ini(get(link.key)?))
}

fn of<'a>(all: &BTreeMap<(&str, &str), &'a str>, key: &str) -> Option<&'a str> {
    all.iter().find(|((_, k), _)| *k == key).map(|(_, value)| *value)
}

/// `text` with `key = value` in `[section]`, in the place of the one there or as its first line; without it if `None`.
fn with(text: &str, section: &str, key: &str, value: Option<&str>) -> String {
    let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let line = value.map(|value| format!("{key} = {value}"));
    let mut lines: Vec<&str> = text.lines().collect();
    let header = format!("[{section}]");
    let start = lines.iter().position(|l| l.trim_start_matches('\u{feff}').trim() == header);
    let Some(start) = start else {
        return line.map_or_else(|| text.to_owned(), |line| format!("{}{end}{end}{header}{end}{line}{end}", text.trim_end()));
    };
    let last = lines[start + 1..].iter().position(|l| l.trim_start().starts_with('[')).map_or(lines.len(), |n| start + 1 + n);
    let at = lines[start + 1..last].iter().position(|l| l.split_once('=').is_some_and(|(k, _)| k.trim() == key));
    match (at.map(|n| start + 1 + n), &line) {
        (Some(n), Some(line)) => lines[n] = line,
        (Some(n), None) => drop(lines.remove(n)),
        (None, Some(line)) => lines.insert(start + 1, line),
        (None, None) => return text.to_owned(),
    }
    lines.join(end) + end
}

/// `toml` with what differs between the launcher's file `seen` and `now`, and the names of what was taken. `played`:
/// the game has just closed, and what F10 changed too stays as F10 left it, the later of the two.
fn taken(toml: &str, seen: &str, now: &str, played: bool) -> (String, Vec<String>) {
    let (seen, now, game) = (values(seen), values(now), values(toml));
    let mut out = toml.to_owned();
    let mut names = Vec::new();
    for link in LINKS {
        let (before, after) = (of(&seen, link.ini), of(&now, link.ini));
        if before == after {
            continue;
        }
        if played && in_game(&game, link).is_some_and(|value| value != before.unwrap_or(link.default)) {
            continue;
        }
        // A line that is gone is the launcher's default.
        let value = match after.unwrap_or(link.default) {
            "" | "default" | "auto" => None,
            value => match link.form.to_toml(value) {
                None => {
                    eprintln!("AVISO: {} = {value} nao existe neste motor, fica como estava", link.ini);
                    continue;
                }
                value => value,
            },
        };
        out = with(&out, link.section, link.key, value.as_deref());
        if link.ini == MODE {
            out = with(&out, link.section, RR_MODE, None);
        }
        names.push(link.ini.to_owned());
    }
    let raw = |all: &BTreeMap<(&str, &str), &str>| -> BTreeMap<String, String> {
        let own = |key: &str| LINKS.iter().any(|link| link.ini == key);
        all.iter().filter(|((s, k), _)| *s == UNTESTED && !own(k)).map(|((_, k), v)| ((*k).to_owned(), (*v).to_owned())).collect()
    };
    let (seen, now) = (raw(&seen), raw(&now));
    let gone = seen.keys().filter(|key| !now.contains_key(*key)).map(|key| (key, None));
    let changed = now.iter().filter(|(key, value)| seen.get(*key) != Some(value)).map(|(key, value)| (key, Some(value)));
    for (key, value) in gone.chain(changed) {
        let left = seen.get(key).map(String::as_str);
        if played && game.get(&(RAW, key.as_str())).and_then(|value| raw_to_ini(value)).is_some_and(|value| Some(value.as_str()) != left) {
            continue;
        }
        let value = match value.map(String::as_str) {
            None | Some("default") => None,
            Some(value) => match As::Bool.to_toml(value).or_else(|| quoted(value)) {
                None => continue,
                value => value,
            },
        };
        out = with(&out, RAW, key, value.as_deref());
        names.push(key.clone());
    }
    (out, names)
}

fn raw_to_ini(value: &str) -> Option<String> {
    As::Bool.to_ini(value).or_else(|| As::Same.to_ini(value))
}

/// The launcher's file with what `toml` holds.
fn shown(ini: &str, toml: &str) -> String {
    let (settings, now) = (values(toml), values(ini));
    let mut out = ini.to_owned();
    let mut put = |section: &str, key: &str, value: Option<String>| {
        if let Some(value) = value.filter(|value| of(&now, key) != Some(value)) {
            out = with(&out, section, key, Some(&value));
        }
    };
    for link in LINKS {
        let section = match link.ini {
            _ if link.section == "graphics" && link.ini.ends_with("_quality") => UNTESTED,
            "lod_scale" | "shadow_soft_shadows" | "tree_tessellation_enabled" => UNTESTED,
            "controller_vibration_strength" => "controller",
            _ => "picture",
        };
        put(section, link.ini, in_game(&settings, link));
    }
    for ((section, key), value) in &settings {
        if *section == RAW {
            put(UNTESTED, key, raw_to_ini(value));
        }
    }
    out
}

fn replace(file: &Path, text: &str) -> std::io::Result<()> {
    let part = file.with_extension("novo");
    fs::write(&part, text)?;
    fs::rename(&part, file)
}

/// Makes the launcher's file (`ini`) and the engine's (`toml`) agree. `seen` is how the launcher's file was left the
/// last time, `played` whether the game has just closed. Nothing here keeps the game from opening.
pub fn agree(ini: &Path, seen: &Path, toml: &Path, played: bool) {
    // Until something is changed in the launcher it has no file: there is nothing of its own to take, only to show.
    let now = match fs::read_to_string(ini) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(_) => return,
        Ok(now) => now,
    };
    let Ok(settings) = fs::read_to_string(toml) else { return };
    let mut current = settings.clone();
    if let Ok(before) = fs::read_to_string(seen) {
        // A file with nothing in it was not written by the launcher: it says nothing about what was chosen.
        let damaged = values(&now).is_empty() && !values(&before).is_empty();
        let (out, names) = if damaged { (settings.clone(), vec![]) } else { taken(&settings, &before, &now, played) };
        if out != settings {
            if let Err(e) = fs::write(toml.with_extension("toml.bak"), &settings) {
                eprintln!("AVISO: sem copia do lmb.toml, os ajustes do launcher nao foram passados ao jogo: {e}");
                return;
            }
            if let Err(e) = replace(toml, &out) {
                eprintln!("AVISO: os ajustes do launcher nao chegaram ao jogo: {e}");
                return;
            }
            println!("Ajustes trocados no launcher: {}", names.join(", "));
            current = out;
        }
    }
    let show = shown(&now, &current);
    if show != now
        && let Err(e) = replace(ini, &show)
    {
        eprintln!("AVISO: os ajustes do F10 nao chegaram ao launcher: {e}");
        return;
    }
    let _ = fs::write(seen, show);
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOML: &str = "[display]\nframe_rate = 120\nhdr = true\n\n[graphics]\ndlss_nr_scale = 75\nmotion_blur = true\n";

    #[test]
    fn only_what_the_launcher_changed_is_taken_and_f10_keeps_the_rest() {
        let seen = "[picture]\nframe_rate = 120\nneural_rendering_scale = 50%\nmotion_blur = on\n";
        assert_eq!(taken(TOML, seen, seen, false), (TOML.to_owned(), vec![]));
        let now = "[picture]\nframe_rate = 60 ; mine\nneural_rendering_scale = 50%\nmotion_blur = off\nreflex = boost\n";
        let (out, names) = taken(TOML, seen, now, false);
        assert_eq!(names, ["frame_rate", "reflex", "motion_blur"]);
        assert_eq!(
            out,
            "[display]\nframe_rate = 60\nhdr = true\n\n[graphics]\nlatency_mode = \"reflex_boost\"\ndlss_nr_scale = 75\nmotion_blur = false\n"
        );
    }

    #[test]
    fn a_line_the_launcher_took_away_is_its_default() {
        let seen = "[picture]\nneural_rendering_scale = 75%\nhdr = on\nmotion_blur = on\n[untested]\nbvh_quality = high\n";
        let toml = format!("{TOML}\n[raw_block]\nbvh_quality = \"high\"\nmap_msaa = true\n");
        let (out, _) = taken(&toml, seen, "[picture]\n", false);
        assert_eq!(
            out,
            "[display]\nframe_rate = 120\nhdr = false\n\n[graphics]\ndlss_nr_scale = 50\n\n[raw_block]\nmap_msaa = true\n"
        );
    }

    #[test]
    fn a_section_is_made_and_a_value_with_no_equal_is_left_out() {
        let (out, names) =
            taken(TOML, "", "[picture]\nperf_overlay = full\nframe_rate = unlimited\nneural_rendering_scale = 900%\n[untested]\nmap_msaa = on\nx = \"\n", false);
        assert_eq!(names, ["perf_overlay", "map_msaa"]);
        assert!(out.ends_with("motion_blur = true\n\n[ui]\nperf_overlay = \"medium\"\n\n[raw_block]\nmap_msaa = true\n"), "{out}");
    }

    #[test]
    fn the_launcher_shows_what_f10_changed_and_keeps_its_own() {
        let toml = "[display]\nhdr_paper_white = 210\n[graphics]\ndlss_nr_scale = 75\nsharpening = 0.0\nwater_quality = \"ultra\"\n\
                    [controls]\nds_vibration = 80\n[raw_block]\nmap_msaa = false\nbvh_quality = \"low\"\n";
        let ini = "[picture]\r\ncolor_filter = 25%\r\nneural_rendering_scale = 50%\r\n[untested]\r\nbvh_quality = high\r\n";
        assert_eq!(
            shown(ini, toml),
            "[picture]\r\nupscaler_sharpening = off\r\nhdr_paper_white = 203\r\ncolor_filter = 25%\r\nneural_rendering_scale = 75%\r\n\
             [untested]\r\nmap_msaa = off\r\nwater_quality = ultra\r\nbvh_quality = low\r\n\r\n[controller]\r\ncontroller_vibration_strength = 8\r\n"
        );
    }

    #[test]
    fn the_size_shown_and_changed_is_the_one_in_use_with_ray_reconstruction() {
        let toml = "[graphics]\nray_reconstruction = true\nrr_mode = \"perf\"\nupscaler_mode = \"quality\"\n";
        assert!(shown("", toml).contains("upscaler_mode = performance"));
        assert!(shown("", &toml.replace("true", "false")).contains("upscaler_mode = quality"));
        let (out, _) = taken(toml, "[picture]\nupscaler_mode = performance\n", "[picture]\nupscaler_mode = balanced\n", false);
        assert_eq!(out, "[graphics]\nray_reconstruction = true\nupscaler_mode = \"balanced\"\n");
    }

    #[test]
    fn every_value_comes_back_as_it_went() {
        for link in LINKS {
            let texts: Vec<String> = match &link.form {
                As::Bool => vec!["on".into(), "off".into()],
                As::Number(list) => list.iter().map(u32::to_string).collect(),
                As::Percent(list) => list.iter().map(|n| format!("{n}%")).collect(),
                As::Tenths => ["off", "0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8", "0.9", "1"].map(String::from).to_vec(),
                As::Level => ["off", "1", "5", "10"].map(String::from).to_vec(),
                As::Same => ["high", "3840x2160", "1 level down"].map(String::from).to_vec(),
                As::Name(names) => names.iter().map(|(ini, _)| (*ini).to_owned()).collect(),
            };
            for text in texts {
                let toml = link.form.to_toml(&text).unwrap_or_else(|| panic!("{} {text}", link.ini));
                assert_eq!(link.form.to_ini(&toml).as_deref(), Some(text.as_str()), "{}", link.ini);
            }
            assert!(link.default.is_empty() || link.form.to_toml(link.default).is_some(), "{}", link.ini);
        }
    }

    #[test]
    fn the_first_time_the_game_counts_and_then_each_change_does() {
        let dir = std::env::temp_dir().join(format!("ponte-launcher-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let (ini, seen, toml) = (dir.join("settings.ini"), dir.join("visto.ini"), dir.join("lmb.toml"));
        let read = |file: &Path| fs::read_to_string(file).unwrap();
        fs::write(&toml, TOML).unwrap();
        fs::write(&ini, "[picture]\nhdr = off\nframe_rate = 60\n").unwrap();
        agree(&ini, &seen, &toml, false);
        assert_eq!(read(&toml), TOML);
        assert!(read(&ini).contains("hdr = on\nframe_rate = 120\n"), "{}", read(&ini));

        // One in the launcher and another in F10, both stay.
        fs::write(&ini, read(&ini).replace("frame_rate = 120", "frame_rate = 30")).unwrap();
        fs::write(&toml, read(&toml).replace("dlss_nr_scale = 75", "dlss_nr_scale = 50")).unwrap();
        agree(&ini, &seen, &toml, false);
        assert_eq!(read(&toml), TOML.replace("120", "30").replace("75", "50"));
        assert!(read(&ini).contains("neural_rendering_scale = 50%"));

        let (before, shown) = (read(&toml), read(&ini));
        agree(&ini, &seen, &toml, false);
        assert_eq!((read(&toml), read(&ini)), (before, shown));

        // Changed on both sides while the game was open: F10 had the last word.
        fs::write(&ini, read(&ini).replace("frame_rate = 30", "frame_rate = 40")).unwrap();
        fs::write(&toml, read(&toml).replace("frame_rate = 30", "frame_rate = 60")).unwrap();
        agree(&ini, &seen, &toml, true);
        assert!(read(&toml).contains("frame_rate = 60") && read(&ini).contains("frame_rate = 60"));

        // Emptied by a power cut, the launcher's file turns nothing off, and is filled again.
        let before = read(&toml);
        fs::write(&ini, "").unwrap();
        agree(&ini, &seen, &toml, false);
        assert_eq!(read(&toml), before);
        assert!(read(&ini).contains("hdr = on") && dir.join("lmb.toml.bak").is_file());

        // No file yet, as in a new install: it is made with what the game has, known before or not.
        for known in [true, false] {
            fs::remove_file(&ini).unwrap();
            if !known {
                fs::remove_file(&seen).unwrap();
            }
            agree(&ini, &seen, &toml, false);
            assert_eq!(read(&toml), before);
            assert!(read(&ini).contains("hdr = on") && read(&ini).contains("frame_rate = 60"));
        }
        fs::remove_dir_all(&dir).unwrap();
    }
}
