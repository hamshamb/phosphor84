use super::LEVELS_0_9;
use crate::engine::piece::PIVOT_LEFT;
use crate::engine::random::Randomizer;
use crate::engine::rules::{
    DasStyle, Goal, Lock, LockInfo, Mode, Ranking, RotateDirs, Rules, SoftDrop, level_every_ten,
    line_table_points,
};

const MARATHON: Mode = Mode {
    key: "marathon",
    name: "MARATHON",
    blurb: "Endless. Faster every ten lines.",
    goal: Goal::Endless,
    ranking: Ranking::Score,
    garbage: false,
    fixed_level: false,
};

const RUSH: Mode = Mode {
    key: "rush3",
    name: "3 MINUTE RUSH",
    blurb: "Score all you can in 3 minutes.",
    goal: Goal::Seconds(180),
    ..MARATHON
};

const SPRINT: Mode = Mode {
    key: "sprint40",
    name: "40 LINE SPRINT",
    blurb: "Clear 40 lines, fastest wins.",
    goal: Goal::Lines(40),
    ranking: Ranking::Time,
    ..MARATHON
};

/// Late-90s handheld rules: left-handed pivot rotation with one-cell kicks, a lock delay
/// with a limited number of resets, hard drop, and a line multiplier that stops at level 20.
pub static RULES: Rules = Rules {
    name: "pocketcolor98",
    tick_uhz: 59_727_500,
    visible_rows: 18,
    hidden_rows: 2,
    spawn_x: 4,
    rotation: &PIVOT_LEFT,
    rotate_dirs: RotateDirs::Both,
    kicks: &[0, -1, 1],
    randomizer: Randomizer::History { depth: 1, tries: 2 },
    das_delay: 14,
    das_repeat: 4,
    das_style: DasStyle::Plain,
    lock: Lock::Delay {
        frames: 30,
        resets: 8,
    },
    soft_drop: Some(SoftDrop {
        frames_per_row: 1,
        continuous_only: false,
        needs_repress: false,
    }),
    hard_drop: true,
    preview: 1,
    preview_toggle: true,
    preview_default: true,
    line_clear_frames: 40,
    first_piece_frames: 30,
    start_levels: LEVELS_0_9,
    start_labels: &[],
    max_level: 30,
    score_cap: 9_999_999,
    garbage_rows: [0; 6],
    heart_option: false,
    modes: &[MARATHON, RUSH, SPRINT],
    gravity,
    entry_delay: |_| 8,
    level_for: level_every_ten,
    score,
    tune: None,
};

pub fn gravity(level: u32, _heart: bool) -> u16 {
    const TABLE: [u16; 31] = [
        53, 49, 45, 41, 37, 33, 28, 22, 17, 11, 10, 9, 8, 7, 6, 6, 5, 5, 4, 4, 3, 3, 3, 2, 2, 2, 2,
        2, 1, 1, 1,
    ];
    TABLE[level.min(30) as usize]
}

/// Line table with the multiplier capped at level 20, plus a point per row of soft or hard drop.
pub fn score(info: &LockInfo) -> u64 {
    line_table_points(info.lines, info.level_before.min(20))
        + (info.soft_rows + info.hard_rows) as u64
}
