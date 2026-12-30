//! Data-only mods read once at start-up: colour themes, songs and rule variants.
//!
//! A mod is a `mod.json` file inside its own folder, or a loose `.json` file, in one of the
//! mod folders. Mods never run code. A mod with any error is skipped as a whole and the
//! error is shown on the mods screen.

use crate::audio::music::{self, Channel, Track};
use crate::cabinets::CabinetId;
use crate::engine::random::Randomizer;
use crate::engine::rules::{Goal, Lock, Mode, Ranking, RotateDirs, Rules, SoftDrop, Tune};
use crate::render::Rgb;
use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const MAX_FILE_BYTES: u64 = 256 * 1024;
const MAX_MODS: usize = 64;
const MAX_ITEMS: usize = 32;
const MAX_PARTS: usize = 6;

pub struct ThemeDef {
    pub name: String,
    pub stops: Vec<Rgb>,
    pub smooth: bool,
    pub strength: f32,
}

pub struct SongDef {
    pub track: Track,
    /// Cabinets that offer this song, by `CabinetId::index`.
    pub cabinets: [bool; 8],
}

pub struct Variant {
    pub cab: CabinetId,
    /// Its own rules, whose single mode is the variant.
    pub rules: &'static Rules,
}

pub struct ModEntry {
    pub name: String,
    pub author: String,
    pub path: PathBuf,
    /// What the mod added, or why it was skipped.
    pub result: Result<String, String>,
}

pub struct Mods {
    pub entries: Vec<ModEntry>,
    pub themes: Vec<ThemeDef>,
    pub songs: Vec<SongDef>,
    pub variants: Vec<Variant>,
    pub folders: Vec<PathBuf>,
}

static EMPTY: Mods = Mods {
    entries: Vec::new(),
    themes: Vec::new(),
    songs: Vec::new(),
    variants: Vec::new(),
    folders: Vec::new(),
};
static MODS: OnceLock<Mods> = OnceLock::new();

/// Loads every mod in `folders`. Later calls return the first result.
pub fn init(folders: Vec<PathBuf>) -> &'static Mods {
    MODS.get_or_init(|| scan(folders))
}

/// The loaded mods, or none if `init` has not run.
pub fn get() -> &'static Mods {
    MODS.get().unwrap_or(&EMPTY)
}

/// A playable mode: a built-in one of the cabinet, or a variant from a mod.
#[derive(Clone, Copy)]
pub struct Choice {
    pub rules: &'static Rules,
    pub index: usize,
}

impl Choice {
    pub fn mode(&self) -> &'static Mode {
        &self.rules.modes[self.index]
    }

    pub fn is_mod(&self) -> bool {
        self.rules.tune.is_some() || self.rules.name.starts_with("mod:")
    }
}

pub fn choices(cab: CabinetId) -> Vec<Choice> {
    let base = cab.cabinet().rules;
    (0..base.modes.len())
        .map(|index| Choice { rules: base, index })
        .chain(
            get()
                .variants
                .iter()
                .filter(|v| v.cab == cab)
                .map(|v| Choice {
                    rules: v.rules,
                    index: 0,
                }),
        )
        .collect()
}

pub fn choice(cab: CabinetId, pref: usize) -> Choice {
    let all = choices(cab);
    all[pref.min(all.len() - 1)]
}

/// Reads every mod in `folders` without registering anything.
pub fn scan(folders: Vec<PathBuf>) -> Mods {
    let mut mods = Mods {
        entries: Vec::new(),
        themes: Vec::new(),
        songs: Vec::new(),
        variants: Vec::new(),
        folders: Vec::new(),
    };
    for folder in folders {
        if mods.folders.contains(&folder) {
            continue;
        }
        let mut files: Vec<PathBuf> = fs::read_dir(&folder)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let path = e.path();
                if path.is_dir() {
                    Some(path.join("mod.json")).filter(|p| p.is_file())
                } else {
                    (path
                        .extension()
                        .is_some_and(|x| x.eq_ignore_ascii_case("json")))
                    .then_some(path)
                }
            })
            .collect();
        files.sort();
        for path in files {
            if mods.entries.len() >= MAX_MODS {
                break;
            }
            add(&mut mods, path);
        }
        mods.folders.push(folder);
    }
    mods
}

fn add(mods: &mut Mods, path: PathBuf) {
    let named = if path.file_name().is_some_and(|n| n == "mod.json") {
        path.parent().and_then(Path::file_name)
    } else {
        path.file_stem()
    };
    let fallback = named
        .map(|s| clean(&s.to_string_lossy(), 24))
        .unwrap_or_default();
    let mut entry = ModEntry {
        name: fallback,
        author: String::new(),
        path: path.clone(),
        result: Err(String::new()),
    };
    let parsed = read(&path).and_then(|raw: RawMod| {
        entry.name = clean(&raw.name, 24);
        entry.author = clean(&raw.author, 24);
        build(mods, raw, &slug(&entry.name))
    });
    entry.result = match parsed {
        Ok(built) => {
            let summary = built.summary();
            mods.themes.extend(built.themes);
            mods.songs.extend(built.songs);
            mods.variants.extend(built.variants);
            Ok(summary)
        }
        Err(e) => Err(e),
    };
    mods.entries.push(entry);
}

fn read(path: &Path) -> Result<RawMod, String> {
    let size = fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > MAX_FILE_BYTES {
        return Err(format!("file is over {} KB", MAX_FILE_BYTES / 1024));
    }
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

struct Built {
    themes: Vec<ThemeDef>,
    songs: Vec<SongDef>,
    variants: Vec<Variant>,
}

impl Built {
    fn summary(&self) -> String {
        let part = |n: usize, one: &str, many: &str| match n {
            0 => None,
            1 => Some(format!("1 {one}")),
            n => Some(format!("{n} {many}")),
        };
        let parts: Vec<String> = [
            part(self.themes.len(), "THEME", "THEMES"),
            part(self.songs.len(), "SONG", "SONGS"),
            part(self.variants.len(), "VARIANT", "VARIANTS"),
        ]
        .into_iter()
        .flatten()
        .collect();
        if parts.is_empty() {
            "NOTHING TO ADD".into()
        } else {
            parts.join(", ")
        }
    }
}

fn build(existing: &Mods, raw: RawMod, mod_slug: &str) -> Result<Built, String> {
    if raw.name.trim().is_empty() {
        return Err("the mod needs a name".into());
    }
    for (what, n) in [
        ("themes", raw.themes.len()),
        ("songs", raw.songs.len()),
        ("variants", raw.variants.len()),
    ] {
        if n > MAX_ITEMS {
            return Err(format!("more than {MAX_ITEMS} {what}"));
        }
    }
    let mut themes = Vec::new();
    for t in raw.themes {
        let theme = build_theme(t)?;
        let taken = existing
            .themes
            .iter()
            .chain(&themes)
            .any(|o: &ThemeDef| o.name == theme.name);
        if taken {
            return Err(format!("theme {} already exists", theme.name));
        }
        themes.push(theme);
    }
    let mut songs = Vec::new();
    for s in raw.songs {
        songs.push(build_song(s)?);
    }
    let mut variants = Vec::new();
    for v in raw.variants {
        let variant = build_variant(v, mod_slug)?;
        let key = variant.rules.modes[0].key;
        let taken = existing
            .variants
            .iter()
            .chain(&variants)
            .any(|o: &Variant| o.cab == variant.cab && o.rules.modes[0].key == key);
        if taken {
            return Err(format!(
                "variant {} already exists",
                variant.rules.modes[0].name
            ));
        }
        variants.push(variant);
    }
    Ok(Built {
        themes,
        songs,
        variants,
    })
}

/// Upper-cases and keeps only characters the bitmap font can draw.
pub fn clean(s: &str, max: usize) -> String {
    s.trim()
        .to_uppercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || " .,:;!?'-+/()&%#".contains(*c))
        .take(max)
        .collect::<String>()
        .trim()
        .to_string()
}

fn slug(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn colour(s: &str) -> Result<Rgb, String> {
    let hex = s.trim().trim_start_matches('#');
    let v = u32::from_str_radix(hex, 16)
        .ok()
        .filter(|_| hex.len() == 6)
        .ok_or_else(|| format!("{s} is not a colour like #1a2b3c"))?;
    Ok(Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

fn cabinet(name: &str) -> Result<CabinetId, String> {
    let want = name.trim().to_lowercase().replace(['-', ' ', '\''], "");
    CabinetId::ALL
        .into_iter()
        .find(|c| {
            let key = c.key();
            key == want || key.trim_end_matches(|ch: char| ch.is_ascii_digit()) == want
        })
        .ok_or_else(|| format!("unknown cabinet {name}"))
}

fn check<T: PartialOrd + std::fmt::Display + Copy>(
    what: &str,
    v: T,
    lo: T,
    hi: T,
) -> Result<T, String> {
    if v < lo || v > hi {
        Err(format!("{what} must be from {lo} to {hi}"))
    } else {
        Ok(v)
    }
}

fn build_theme(t: RawTheme) -> Result<ThemeDef, String> {
    let name = clean(&t.name, 20);
    if name.is_empty() {
        return Err("a theme needs a name".into());
    }
    let n = check("theme colours", t.colors.len(), 2, 16).map_err(|e| format!("{name}: {e}"))?;
    let stops = t.colors[..n]
        .iter()
        .map(|c| colour(c))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("{name}: {e}"))?;
    Ok(ThemeDef {
        name,
        stops,
        smooth: t.smooth,
        strength: check("strength", t.strength, 0.0, 1.0)?,
    })
}

fn build_song(s: RawSong) -> Result<SongDef, String> {
    let name = clean(&s.name, 20);
    if name.is_empty() {
        return Err("a song needs a name".into());
    }
    let fail = |e: String| format!("{name}: {e}");
    let tempo = check("tempo", s.tempo, 1.0, 30.0).map_err(fail)?;
    check("parts", s.parts.len(), 1, MAX_PARTS).map_err(fail)?;
    let mut cabinets = [s.cabinets.is_empty(); 8];
    if !s.cabinets.is_empty() {
        for c in &s.cabinets {
            cabinets[cabinet(c).map_err(fail)?.index()] = true;
        }
    }
    if cabinets[CabinetId::Phosphor.index()] && !s.cabinets.is_empty() {
        return Err(fail("the terminal cabinet has no music".into()));
    }
    cabinets[CabinetId::Phosphor.index()] = false;
    let mut channels = Vec::new();
    for part in s.parts {
        let inst = music::instrument(&part.instrument).ok_or_else(|| {
            let names: Vec<&str> = music::INSTRUMENTS.iter().map(|(n, _)| *n).collect();
            fail(format!(
                "unknown instrument {}; use one of {}",
                part.instrument,
                names.join(", ")
            ))
        })?;
        let (notes, length) = music::parse(&part.score).map_err(fail)?;
        channels.push(Channel {
            inst,
            pan: check("pan", part.pan, -1.0, 1.0).map_err(fail)?,
            length,
            notes,
        });
    }
    let length = channels.iter().map(|c| c.length).max().unwrap_or(1);
    Ok(SongDef {
        track: Track {
            name: leak(name),
            rows_per_sec: tempo,
            length,
            channels,
        },
        cabinets,
    })
}

fn build_variant(v: RawVariant, mod_slug: &str) -> Result<Variant, String> {
    let name = clean(&v.name, 16);
    if name.is_empty() {
        return Err("a variant needs a name".into());
    }
    let fail = |e: String| format!("{name}: {e}");
    let cab = cabinet(&v.base).map_err(fail)?;
    let base = cab.cabinet().rules;
    let mut r: Rules = *base;
    let mut tune = Tune {
        drop_points: 1,
        ..Tune::default()
    };

    if let Some(g) = v.gravity {
        check("gravity entries", g.len(), 1, 100).map_err(fail)?;
        for &f in &g {
            check("gravity frames", f, 1, 255).map_err(fail)?;
        }
        tune.gravity = Some(g);
    }
    if let Some([delay, repeat]) = v.das {
        r.das_delay = check("das delay", delay, 1, 60).map_err(fail)?;
        r.das_repeat = check("das repeat", repeat, 1, 30).map_err(fail)?;
    }
    if let Some(frames) = v.lock_delay {
        r.lock = match check("lock delay", frames, 0, 120).map_err(fail)? {
            0 => Lock::OnContact,
            frames => Lock::Delay {
                frames,
                resets: check("lock resets", v.lock_resets.unwrap_or(0), 0, 30).map_err(fail)?,
            },
        };
    }
    if let Some(frames) = v.soft_drop {
        r.soft_drop = match check("soft drop", frames, 0, 10).map_err(fail)? {
            0 => None,
            frames => Some(SoftDrop {
                frames_per_row: frames,
                continuous_only: false,
                needs_repress: false,
            }),
        };
    }
    if let Some(on) = v.hard_drop {
        r.hard_drop = on;
    }
    if let Some(on) = v.kicks {
        r.kicks = match (on, base.kicks.len() > 1) {
            (false, _) => &[0],
            (true, true) => base.kicks,
            (true, false) => &[0, 1, -1],
        };
    }
    if let Some(turn) = v.turn {
        r.rotate_dirs = match turn.as_str() {
            "both" => RotateDirs::Both,
            "one" => RotateDirs::CcwOnly,
            other => return Err(fail(format!("turn {other} must be both or one"))),
        };
    }
    if let Some(name) = v.randomizer {
        r.randomizer = match name.as_str() {
            "uniform" => Randomizer::Uniform,
            "reroll" => Randomizer::Reroll8,
            "no_triple" => Randomizer::NoTriple,
            "bitwise" => Randomizer::BitwiseThreeTries,
            "history" => Randomizer::History { depth: 4, tries: 6 },
            other => {
                return Err(fail(format!(
                    "randomizer {other} must be uniform, reroll, no_triple, bitwise or history"
                )));
            }
        };
    }
    if let Some(on) = v.preview {
        r.preview_default = on;
    }
    if let Some(frames) = v.entry_delay {
        tune.entry_delay = Some(check("entry delay", frames, 0, 60).map_err(fail)?);
    }
    if let Some(frames) = v.line_clear {
        r.line_clear_frames = check("line clear", frames, 0, 120).map_err(fail)?;
    }
    if let Some(max) = v.max_start {
        check("max start", max, 0, 29).map_err(fail)?;
        r.start_levels = Box::leak((0..=max).collect::<Vec<u32>>().into_boxed_slice());
        r.start_labels = &[];
    }
    if let Some(max) = v.max_level {
        r.max_level = check("max level", max, 1, 99).map_err(fail)?;
    }
    let top_start = r.start_levels.iter().copied().max().unwrap_or(0);
    if r.max_level < top_start {
        return Err(fail("max level is below the highest start level".into()));
    }
    if let Some(points) = v.line_points {
        for p in points {
            check("line points", p, 0, 100_000).map_err(fail)?;
        }
        tune.line_points = Some(points);
        tune.drop_points = check("drop points", v.drop_points.unwrap_or(1), 0, 10).map_err(fail)?;
    } else if v.drop_points.is_some() {
        return Err(fail("drop points need line points".into()));
    }
    if let Some(n) = v.lines_per_level {
        tune.lines_per_level = Some(check("lines per level", n, 1, 100).map_err(fail)?);
    }

    let goal = match v.goal.unwrap_or(RawGoal::Endless) {
        RawGoal::Endless => Goal::Endless,
        RawGoal::Lines(n) => Goal::Lines(check("goal lines", n, 1, 999).map_err(fail)?),
        RawGoal::Seconds(s) => Goal::Seconds(check("goal seconds", s, 10, 3600).map_err(fail)?),
    };
    let ranking = match v.ranking.as_deref().unwrap_or("score") {
        "score" => Ranking::Score,
        "time" if matches!(goal, Goal::Lines(_)) => Ranking::Time,
        "time" => return Err(fail("time ranking needs a lines goal".into())),
        other => return Err(fail(format!("ranking {other} must be score or time"))),
    };
    let blurb = clean(&v.description, 32);
    let blurb = if blurb.is_empty() {
        format!("A VARIANT OF {}", cab.cabinet().name)
    } else {
        blurb
    };
    let mode = Mode {
        key: leak(format!("mod-{mod_slug}-{}", slug(&name))),
        name: leak(name),
        blurb: leak(blurb),
        goal,
        ranking,
        garbage: false,
        fixed_level: false,
    };
    r.name = leak(format!("mod:{}", mode.key));
    r.modes = Box::leak(Box::new([mode]));
    if tune
        != (Tune {
            drop_points: 1,
            ..Tune::default()
        })
    {
        r.tune = Some(Box::leak(Box::new(tune)));
    }
    Ok(Variant {
        cab,
        rules: Box::leak(Box::new(r)),
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMod {
    name: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    #[allow(dead_code)]
    description: String,
    #[serde(default)]
    #[allow(dead_code)]
    version: String,
    #[serde(default)]
    themes: Vec<RawTheme>,
    #[serde(default)]
    songs: Vec<RawSong>,
    #[serde(default)]
    variants: Vec<RawVariant>,
}

fn full() -> f32 {
    1.0
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTheme {
    name: String,
    colors: Vec<String>,
    #[serde(default)]
    smooth: bool,
    #[serde(default = "full")]
    strength: f32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSong {
    name: String,
    tempo: f32,
    #[serde(default)]
    cabinets: Vec<String>,
    parts: Vec<RawPart>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPart {
    instrument: String,
    #[serde(default)]
    pan: f32,
    score: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum RawGoal {
    Endless,
    Lines(u32),
    Seconds(u32),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawVariant {
    name: String,
    base: String,
    #[serde(default)]
    description: String,
    gravity: Option<Vec<u16>>,
    das: Option<[u16; 2]>,
    lock_delay: Option<u16>,
    lock_resets: Option<u8>,
    soft_drop: Option<u16>,
    hard_drop: Option<bool>,
    kicks: Option<bool>,
    turn: Option<String>,
    randomizer: Option<String>,
    preview: Option<bool>,
    entry_delay: Option<u16>,
    line_clear: Option<u16>,
    max_start: Option<u32>,
    max_level: Option<u32>,
    line_points: Option<[u32; 4]>,
    drop_points: Option<u32>,
    lines_per_level: Option<u32>,
    goal: Option<RawGoal>,
    ranking: Option<String>,
}

/// Parses one mod file's text the way the loader does, without registering anything.
/// Returns the summary line the mods screen would show.
pub fn validate(text: &str) -> Result<String, String> {
    let raw: RawMod = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let built = build(&EMPTY, raw, "test")?;
    Ok(built.summary())
}

/// Builds the variants of one mod file without registering them, for tests and tools.
pub fn variants_of(text: &str) -> Result<Vec<Variant>, String> {
    let raw: RawMod = serde_json::from_str(text).map_err(|e| e.to_string())?;
    Ok(build(&EMPTY, raw, "test")?.variants)
}
