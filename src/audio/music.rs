//! Original compositions in a small text notation, parsed once at start-up.
//!
//! Tokens: `C4`, `F#5`, `Bb3` notes; `.` rest; `-` holds the previous note one row longer;
//! `k` `s` `h` kick, snare and hat; `:n` sets a token's length in rows; `[ ... ]xN` repeats;
//! `|` is a bar line and is ignored.

use super::synth::{Inst, Wave};

#[derive(Clone)]
pub struct Note {
    pub start: u32,
    pub len: u32,
    pub pitch: u8,
}

#[derive(Clone)]
pub struct Channel {
    pub inst: Inst,
    pub pan: f32,
    pub length: u32,
    pub notes: Vec<Note>,
}

#[derive(Clone)]
pub struct Track {
    pub name: &'static str,
    pub rows_per_sec: f32,
    pub length: u32,
    pub channels: Vec<Channel>,
}

struct Part {
    inst: Inst,
    pan: f32,
    score: &'static str,
}

struct Song {
    name: &'static str,
    rows_per_sec: f32,
    parts: &'static [Part],
}

fn pitch(token: &str) -> Option<u8> {
    let mut chars = token.chars();
    let base = match chars.next()? {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest: String = chars.collect();
    let (shift, octave) = if let Some(o) = rest.strip_prefix('#') {
        (1, o)
    } else if let Some(o) = rest.strip_prefix('b') {
        (-1, o)
    } else {
        (0, rest.as_str())
    };
    let octave: i32 = octave.parse().ok()?;
    Some(((octave + 1) * 12 + base + shift) as u8)
}

fn expand(score: &str) -> Result<Vec<String>, String> {
    let mut stack: Vec<Vec<String>> = vec![Vec::new()];
    for t in score.split_whitespace() {
        if t == "|" {
            continue;
        }
        if t == "[" {
            if stack.len() > 8 {
                return Err("repeats nested too deeply".into());
            }
            stack.push(Vec::new());
        } else if let Some(n) = t.strip_prefix("]x") {
            let times: usize = n
                .parse()
                .ok()
                .filter(|n| (1..=64).contains(n))
                .ok_or_else(|| format!("bad repeat count {t}"))?;
            if stack.len() < 2 {
                return Err(format!("{t} without a matching ["));
            }
            let group = stack.pop().unwrap_or_default();
            let top = stack.last_mut().ok_or("repeat outside group")?;
            for _ in 0..times {
                top.extend(group.iter().cloned());
            }
            if top.len() > MAX_TOKENS {
                return Err("score is too long".into());
            }
        } else {
            stack.last_mut().ok_or("bad score")?.push(t.to_string());
        }
    }
    if stack.len() != 1 {
        return Err("a [ is never closed".into());
    }
    Ok(stack.pop().unwrap_or_default())
}

const MAX_TOKENS: usize = 20_000;

/// Parses one part of a score into notes and its length in rows.
pub fn parse(score: &str) -> Result<(Vec<Note>, u32), String> {
    let mut notes: Vec<Note> = Vec::new();
    let mut row = 0u32;
    for token in expand(score)? {
        let (head, len) = match token.split_once(':') {
            Some((h, l)) => (
                h,
                l.parse::<u32>()
                    .ok()
                    .filter(|l| (1..=256).contains(l))
                    .ok_or_else(|| format!("bad length in {token}"))?,
            ),
            None => (token.as_str(), 1),
        };
        match head {
            "." => {}
            "-" => {
                if let Some(last) = notes.last_mut() {
                    last.len += len;
                }
            }
            "k" | "s" | "h" => {
                let pitch = match head {
                    "k" => 36,
                    "s" => 38,
                    _ => 42,
                };
                notes.push(Note {
                    start: row,
                    len,
                    pitch,
                });
            }
            other => {
                let pitch = pitch(other)
                    .filter(|p| (12..=108).contains(p))
                    .ok_or_else(|| format!("unknown note {other}"))?;
                notes.push(Note {
                    start: row,
                    len,
                    pitch,
                });
            }
        }
        row += len;
    }
    if row == 0 {
        return Err("empty score".into());
    }
    Ok((notes, row))
}

fn build(song: &Song) -> Track {
    let channels: Vec<Channel> = song
        .parts
        .iter()
        .map(|part| {
            let (notes, length) = parse(part.score).expect("built-in score");
            Channel {
                inst: part.inst,
                pan: part.pan,
                length,
                notes,
            }
        })
        .collect();
    let length = channels.iter().map(|c| c.length).max().unwrap_or(1);
    Track {
        name: song.name,
        rows_per_sec: song.rows_per_sec,
        length,
        channels,
    }
}

/// Number of built-in songs; songs from mods are numbered after them.
pub const BUILT_IN: usize = SONGS.len();

pub fn song_name(index: usize) -> &'static str {
    match SONGS.get(index) {
        Some(s) => s.name,
        None => crate::mods::get()
            .songs
            .get(index - BUILT_IN)
            .map_or("", |s| s.track.name),
    }
}

/// Instruments a mod song can use, by name.
pub const INSTRUMENTS: &[(&str, Inst)] = &[
    ("soft_lead", LEAD_SOFT),
    ("arp", ARP),
    ("triangle_bass", BASS_TRI),
    ("drums", DRUMS),
    ("speaker", SPEAKER),
    ("fm_lead", FM_LEAD),
    ("fm_bass", FM_BASS),
    ("pad", SINE_PAD),
    ("arcade_lead", ARCADE_LEAD),
    ("saw_bass", SAW_BASS),
    ("pulse_lead", PULSE_LEAD),
    ("pulse_harmony", PULSE_HARM),
    ("pocket_lead", POCKET_LEAD),
    ("pocket_wave", POCKET_WAVE),
    ("bell", BELL),
    ("saw_pad", SAW_PAD),
];

pub fn instrument(name: &str) -> Option<Inst> {
    INSTRUMENTS
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, i)| *i)
}

pub fn build_all() -> Vec<Track> {
    SONGS
        .iter()
        .map(build)
        .chain(crate::mods::get().songs.iter().map(|s| s.track.clone()))
        .collect()
}

const LEAD_SOFT: Inst = Inst::new(Wave::Pulse(0.25), 0.16)
    .env(0.01, 0.2, 0.55, 0.12)
    .vibrato(0.15, 5.0);
const ARP: Inst = Inst::new(Wave::Pulse(0.125), 0.06).env(0.002, 0.08, 0.3, 0.05);
const BASS_TRI: Inst = Inst::new(Wave::Triangle4, 0.26).env(0.002, 0.05, 0.9, 0.03);
const DRUMS: Inst = Inst::new(Wave::Drums, 0.22);
const SPEAKER: Inst = Inst::new(Wave::Pulse(0.5), 0.12).gated();
const FM_LEAD: Inst = Inst::new(
    Wave::Fm {
        ratio: 2.0,
        index: 1.2,
    },
    0.16,
)
.env(0.01, 0.3, 0.5, 0.15)
.vibrato(0.12, 5.5);
const FM_BASS: Inst = Inst::new(
    Wave::Fm {
        ratio: 1.0,
        index: 1.8,
    },
    0.22,
)
.env(0.003, 0.18, 0.5, 0.06);
const SINE_PAD: Inst = Inst::new(Wave::Triangle, 0.09).env(0.08, 0.4, 0.7, 0.3);
const ARCADE_LEAD: Inst = Inst::new(
    Wave::Fm {
        ratio: 3.0,
        index: 1.6,
    },
    0.15,
)
.env(0.002, 0.15, 0.6, 0.08);
const SAW_BASS: Inst = Inst::new(Wave::Saw, 0.12).env(0.002, 0.1, 0.7, 0.04);
const PULSE_LEAD: Inst = Inst::new(Wave::Pulse(0.5), 0.13)
    .env(0.005, 0.15, 0.6, 0.08)
    .vibrato(0.1, 6.0);
const PULSE_HARM: Inst = Inst::new(Wave::Pulse(0.25), 0.08).env(0.005, 0.1, 0.5, 0.06);
const POCKET_LEAD: Inst = Inst::new(Wave::Pulse(0.5), 0.13)
    .env(0.002, 0.25, 0.45, 0.08)
    .vibrato(0.12, 5.0);
const POCKET_WAVE: Inst = Inst::new(Wave::Triangle4, 0.24).env(0.002, 0.08, 0.8, 0.04);
const BELL: Inst = Inst::new(
    Wave::Fm {
        ratio: 3.5,
        index: 2.0,
    },
    0.12,
)
.env(0.002, 0.6, 0.2, 0.4);
const SAW_PAD: Inst = Inst::new(Wave::Saw, 0.045).env(0.15, 0.5, 0.7, 0.4);

const SONGS: &[Song] = &[
    Song {
        name: "AFTERGLOW",
        rows_per_sec: 4.0,
        parts: &[
            Part {
                inst: LEAD_SOFT,
                pan: 0.0,
                score: "A4:2 C5:2 E5:3 D5:1 | C5:2 B4:2 G4:4 | A4:2 C5:2 E5:2 G5:2 | F5:3 E5:1 D5:4 |
                        E5:2 D5:2 C5:2 B4:2 | C5:2 A4:2 E4:4 | F4:2 A4:2 C5:2 F5:2 | E5:4 G#4:4",
            },
            Part {
                inst: BASS_TRI,
                pan: 0.0,
                score: "[ A2:2 A3:2 ]x2 | [ G2:2 G3:2 ]x2 | [ A2:2 A3:2 ]x2 | [ D3:2 D2:2 ]x2 |
                        [ C3:2 C2:2 ]x2 | [ A2:2 A3:2 ]x2 | [ F2:2 F3:2 ]x2 | [ E2:2 E3:2 ]x2",
            },
            Part {
                inst: ARP,
                pan: 0.3,
                score: "[ A4 C5 E5 C5 ]x2 [ G4 B4 D5 B4 ]x2 [ A4 C5 E5 C5 ]x2 [ D5 F5 A5 F5 ]x2
                        [ C5 E5 G5 E5 ]x2 [ A4 C5 E5 C5 ]x2 [ F4 A4 C5 A4 ]x2 [ E4 G#4 B4 G#4 ]x2",
            },
            Part { inst: DRUMS, pan: 0.0, score: "k:2 h:2 s:2 h:2" },
        ],
    },
    Song {
        name: "SYSTEM TIMER",
        rows_per_sec: 9.0,
        parts: &[Part {
            inst: SPEAKER,
            pan: 0.0,
            score: "[ D4 F4 A4 D5 A4 F4 D4 F4 | C4 E4 G4 C5 G4 E4 C4 E4 |
                      Bb3 D4 F4 Bb4 F4 D4 Bb3 D4 | A3 C#4 E4 A4 G4 F4 E4 C#4 ]x2
                    D5:2 E5:2 F5:3 E5:1 D5:2 C5:2 A4:4 | Bb4:2 C5:2 D5:3 C5:1 Bb4:2 A4:2 G4:4 |
                    A4:2 Bb4:2 C5:2 D5:2 E5:2 F5:2 G5:2 E5:2 | F5:4 E5:4 D5:8",
        }],
    },
    Song {
        name: "CITADEL",
        rows_per_sec: 4.5,
        parts: &[
            Part {
                inst: FM_LEAD,
                pan: 0.0,
                score: "E4:3 F#4:1 G4:2 B4:2 | A4:3 G4:1 F#4:4 | E4:2 G4:2 B4:2 E5:2 | D5:3 C5:1 B4:4 |
                        C5:2 B4:2 A4:2 G4:2 | F#4:2 G4:2 A4:4 | B4:2 A4:2 G4:2 F#4:2 | E4:8",
            },
            Part {
                inst: FM_BASS,
                pan: 0.0,
                score: "E2:4 B2:4 | D2:4 A2:4 | C2:4 G2:4 | G2:4 D3:4 | A2:4 E3:4 | D2:4 A2:4 | B1:4 F#2:4 | E2:8",
            },
            Part { inst: SINE_PAD, pan: -0.2, score: "G3:8 F#3:8 E3:8 D3:8 E3:8 F#3:8 D#3:8 E3:8" },
        ],
    },
    Song {
        name: "HIGH ROLLER",
        rows_per_sec: 5.5,
        parts: &[
            Part {
                inst: ARCADE_LEAD,
                pan: 0.0,
                score: "[ G4 G4 Bb4 C5:2 Bb4 G4:2 | F4 F4 G4 Bb4:2 G4 F4:2 |
                          Eb4 F4 G4 Bb4 C5 Eb5 D5 C5 | Bb4:4 G4:4 ]x2
                        C5:2 Eb5:2 F5:2 G5:2 | F5 Eb5 D5 C5 Bb4:4 | Ab4:2 C5:2 Eb5:2 F5:2 | G5:4 .:2 G4:2 |
                        C5:2 Eb5:2 F5:2 G5:2 | Bb5 Ab5 G5 F5 Eb5:4 | D5:2 Eb5:2 F5:2 D5:2 | C5:6 .:2",
            },
            Part {
                inst: SAW_BASS,
                pan: 0.0,
                score: "[ [ C3 C4 ]x4 | [ Bb2 Bb3 ]x4 | [ Ab2 Ab3 ]x4 | G2 G3 G2 G3 G2 G3 B2 D3 ]x2
                        [ Ab2 Ab3 ]x4 | [ Bb2 Bb3 ]x4 | [ F2 F3 ]x4 | [ G2 G3 ]x4 |
                        [ Ab2 Ab3 ]x4 | [ Eb2 Eb3 ]x4 | [ G2 G3 ]x4 | [ C3 C4 ]x4",
            },
            Part { inst: DRUMS, pan: 0.0, score: "k h s h k k s h" },
        ],
    },
    Song {
        name: "SPRING STEP",
        rows_per_sec: 5.0,
        parts: &[
            Part {
                inst: PULSE_LEAD,
                pan: 0.0,
                score: "D5:2 B4 G4 B4:2 D5:2 | E5:2 C5 A4 C5:2 E5:2 | D5 C5 B4 A4 G4:2 B4:2 | A4:6 .:2 |
                        D5:2 B4 G4 B4:2 D5:2 | G5:2 F#5 E5 D5:2 B4:2 | C5 B4 A4 G4 F#4:2 A4:2 | G4:6 .:2",
            },
            Part {
                inst: PULSE_HARM,
                pan: 0.25,
                score: "B4:2 G4 D4 G4:2 B4:2 | C5:2 A4 E4 A4:2 C5:2 | B4 A4 G4 F#4 D4:2 G4:2 | F#4:6 .:2 |
                        B4:2 G4 D4 G4:2 B4:2 | B4:2 A4 G4 F#4:2 G4:2 | A4 G4 F#4 E4 D4:2 F#4:2 | D4:6 .:2",
            },
            Part {
                inst: BASS_TRI,
                pan: 0.0,
                score: "G2:2 D3:2 G2:2 D3:2 | C3:2 G3:2 C3:2 G3:2 | G2:2 D3:2 E3:2 B2:2 | D3:2 A2:2 D3:2 F#2:2 |
                        G2:2 D3:2 G2:2 D3:2 | E2:2 B2:2 E2:2 B2:2 | A2:2 E3:2 D3:2 D2:2 | G2:2 D3:2 G2:4",
            },
            Part { inst: DRUMS, pan: 0.0, score: "k:2 h h s:2 h:2" },
        ],
    },
    Song {
        name: "NIGHT SHIFT",
        rows_per_sec: 6.0,
        parts: &[
            Part {
                inst: PULSE_LEAD,
                pan: 0.0,
                score: "B4:3 C#5 D5:2 F#5:2 | E5:3 D5 C#5:4 | A4:3 B4 C#5:2 E5:2 | D5:3 C#5 B4:4 |
                        G4:2 B4:2 D5:2 G5:2 | F#5:2 E5:2 D5:2 C#5:2 | D5:2 B4:2 A#4:2 C#5:2 | B4:8",
            },
            Part {
                inst: BASS_TRI,
                pan: 0.0,
                score: "[ B2:2 F#2:2 ]x2 | [ A2:2 E2:2 ]x2 | [ F#2:2 C#3:2 ]x2 | [ B2:2 F#2:2 ]x2 |
                        [ G2:2 D3:2 ]x2 | [ A2:2 E2:2 ]x2 | [ F#2:2 C#3:2 ]x2 | [ B2:2 F#2:2 ]x2",
            },
            Part { inst: ARP, pan: -0.3, score: "[ . D4 F#4 B4 ]x2 [ . C#4 E4 A4 ]x2 [ . C#4 F#4 A#4 ]x2 [ . D4 F#4 B4 ]x2
                                                [ . D4 G4 B4 ]x2 [ . C#4 E4 A4 ]x2 [ . C#4 F#4 A#4 ]x2 [ . D4 F#4 B4 ]x2" },
            Part { inst: DRUMS, pan: 0.0, score: "k h s h k k s h" },
        ],
    },
    Song {
        name: "POCKET WALTZ",
        rows_per_sec: 4.5,
        parts: &[
            Part {
                inst: POCKET_LEAD,
                pan: -0.15,
                score: "C5:2 A4 F4 A4 C5 | D5:2 Bb4 G4 Bb4 D5 | C5 Bb4 A4 G4 F4:2 | G4:6 |
                        C5:2 A4 F4 A4 C5 | F5:2 E5 D5 C5 Bb4 | A4 G4 F4 E4 G4:2 | F4:6",
            },
            Part {
                inst: POCKET_WAVE,
                pan: 0.15,
                score: "F3:2 C3:2 C3:2 | Bb2:2 F3:2 F3:2 | F3:2 C3:2 A2:2 | C3:2 G2:2 C3:2 |
                        F3:2 C3:2 C3:2 | Bb2:2 F3:2 F3:2 | C3:2 G2:2 C3:2 | F3:2 C3:2 F2:2",
            },
            Part { inst: DRUMS, pan: 0.0, score: "k:2 h:2 h:2" },
        ],
    },
    Song {
        name: "ROOFTOP",
        rows_per_sec: 6.0,
        parts: &[
            Part {
                inst: Inst::new(Wave::Pulse(0.25), 0.13).env(0.002, 0.2, 0.5, 0.06),
                pan: -0.2,
                score: "E5 E5 . E5 D5 C5 D5:2 | C5 C5 . C5 B4 A4 B4:2 | A4 B4 C5 D5 E5:2 A5:2 | G5:2 F5 E5 D5:4 |
                        F5 F5 . F5 E5 D5 E5:2 | D5 D5 . D5 C5 B4 C5:2 | B4 C5 D5 E5 F5:2 B5:2 | A5:4 E5:4",
            },
            Part {
                inst: POCKET_WAVE,
                pan: 0.2,
                score: "[ A2 A3 ]x4 | [ F2 F3 ]x4 | [ A2 A3 ]x4 | [ G2 G3 ]x4 | [ D3 D4 ]x4 | [ E2 E3 ]x4 | [ F2 F3 ]x4 | [ E2 E3 ]x4",
            },
            Part { inst: DRUMS, pan: 0.0, score: "k h s h k h s s" },
        ],
    },
    Song {
        name: "SKYLINE DRIFT",
        rows_per_sec: 4.0,
        parts: &[
            Part {
                inst: Inst::new(Wave::Pulse(0.25), 0.12).env(0.01, 0.3, 0.6, 0.25).vibrato(0.18, 5.0),
                pan: 0.1,
                score: "F#5:3 E5 D5:2 A4:2 | B4:3 C#5 D5:4 | G5:3 F#5 E5:2 D5:2 | C#5:4 A4:4 |
                        F#5:3 E5 D5:2 A4:2 | B4:2 D5:2 G5:4 | F#5:2 E5:2 D5:2 C#5:2 | D5:8",
            },
            Part { inst: SAW_PAD, pan: -0.35, score: "A4:8 G4:8 B4:8 A4:8 A4:8 G4:8 A4:8 F#4:8" },
            Part { inst: SAW_PAD, pan: 0.35, score: "F#4:8 D4:8 G4:8 E4:8 F#4:8 D4:8 E4:8 D4:8" },
            Part {
                inst: FM_BASS,
                pan: 0.0,
                score: "D2:2 . D3 D2:2 A2:2 | G2:2 . G3 G2:2 D3:2 | E2:2 . E3 E2:2 B2:2 | A2:2 . A3 A2:2 C#3:2 |
                        D2:2 . D3 D2:2 A2:2 | G2:2 . G3 G2:2 D3:2 | A2:2 . A3 A2:2 E3:2 | D2:2 . D3 D2:4",
            },
            Part { inst: DRUMS, pan: 0.0, score: "k:2 h h s:2 h k" },
        ],
    },
    Song {
        name: "CRYSTAL CAVES",
        rows_per_sec: 5.0,
        parts: &[
            Part {
                inst: BELL,
                pan: 0.2,
                score: "E5 G5 B5 E5 G5 B5 A5:2 | D5 F#5 A5 D5 F#5 A5 G5:2 | C5 E5 G5 C5 E5 G5 F#5:2 | B4 D#5 F#5 B5 A5 F#5 D#5:2 |
                        B4:4 E5:4 | D5:2 C5:2 B4:4 | A4:4 C5:4 | B4:8",
            },
            Part { inst: SINE_PAD, pan: -0.2, score: "E3:8 D3:8 C3:8 B2:8 E3:8 G3:8 A3:8 B3:8" },
            Part { inst: FM_BASS, pan: 0.0, score: "E2:8 D2:8 C2:8 B1:8 E2:8 G2:8 A2:8 B1:8" },
            Part { inst: DRUMS, pan: 0.0, score: "k:4 s:4" },
        ],
    },
    Song {
        name: "SUNNY CIRCUIT",
        rows_per_sec: 6.0,
        parts: &[
            Part {
                inst: PULSE_LEAD,
                pan: -0.1,
                score: "C5 E5 G5:2 E5 G5 C6:2 | B5 A5 G5 F5 E5:2 D5:2 | F5 A5 C6:2 A5 F5 D5:2 | E5:2 G5:2 C5:4 |
                        C5 E5 G5:2 E5 G5 C6:2 | B5 A5 G5 F5 E5:2 D5:2 | D5 E5 F5 G5 A5 B5 C6:2 | G5:4 .:4",
            },
            Part {
                inst: BASS_TRI,
                pan: 0.0,
                score: "[ C3 C4 G2 G3 ]x2 | [ G2 G3 D3 D4 ]x2 | [ F2 F3 C3 C4 ]x2 | [ C3 C4 G2 G3 ]x2 |
                        [ C3 C4 G2 G3 ]x2 | [ G2 G3 D3 D4 ]x2 | [ F2 F3 G2 G3 ]x2 | [ G2 G3 B2 D3 ]x2",
            },
            Part { inst: ARP, pan: 0.3, score: "[ E4 G4 C5 G4 ]x2 [ D4 G4 B4 G4 ]x2 [ F4 A4 C5 A4 ]x2 [ E4 G4 C5 G4 ]x2
                                               [ E4 G4 C5 G4 ]x2 [ D4 G4 B4 G4 ]x2 [ F4 A4 D5 A4 ]x2 [ D4 G4 B4 G4 ]x2" },
            Part { inst: DRUMS, pan: 0.0, score: "k h s h k k s h" },
        ],
    },
    Song {
        name: "MOONLIT ARCADE",
        rows_per_sec: 5.0,
        parts: &[
            Part {
                inst: POCKET_LEAD,
                pan: 0.1,
                score: "A4:2 E5:2 D5 C5 B4:2 | C5:2 A4:2 B4:2 G4:2 | A4:2 E5:2 F5 E5 D5:2 | E5:6 .:2 |
                        F5:2 E5:2 D5:2 C5:2 | D5:2 C5:2 B4:2 A4:2 | B4:2 C5:2 D5:2 B4:2 | A4:8",
            },
            Part {
                inst: POCKET_WAVE,
                pan: -0.1,
                score: "[ A2:2 E3:2 ]x2 | [ G2:2 D3:2 ]x2 | [ F2:2 C3:2 ]x2 | [ E2:2 B2:2 ]x2 |
                        [ D3:2 A3:2 ]x2 | [ A2:2 E3:2 ]x2 | [ E2:2 B2:2 ]x2 | [ A2:2 E3:2 ]x2",
            },
            Part { inst: DRUMS, pan: 0.0, score: "k:2 h s h k:2 s" },
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_channel_loops_in_step_with_its_track() {
        for track in build_all() {
            for (i, ch) in track.channels.iter().enumerate() {
                assert!(ch.length > 0, "{} channel {i} empty", track.name);
                assert_eq!(
                    track.length % ch.length,
                    0,
                    "{} channel {i}: {} vs {}",
                    track.name,
                    ch.length,
                    track.length
                );
            }
        }
    }

    #[test]
    fn note_names_parse() {
        assert_eq!(pitch("A4"), Some(69));
        assert_eq!(pitch("C4"), Some(60));
        assert_eq!(pitch("Bb3"), Some(58));
        assert_eq!(pitch("F#5"), Some(78));
    }
}
