use super::{CLEAR_25, ENDLESS, LEVELS_0_19, console_gravity};
use crate::engine::piece::PIVOT_RIGHT;
use crate::engine::random::Randomizer;
use crate::engine::rules::{
    DasStyle, Lock, LockInfo, RotateDirs, Rules, SoftDrop, level_every_ten, line_table_points,
};

/// 16-bit console rules: the console rotation and speed curve, but a steady level step from
/// any start, a fixed entry delay, no wall charge, a held soft drop and a seven digit counter.
pub static RULES: Rules = Rules {
    name: "super94",
    tick_uhz: 60_098_800,
    visible_rows: 20,
    hidden_rows: 2,
    spawn_x: 5,
    rotation: &PIVOT_RIGHT,
    rotate_dirs: RotateDirs::Both,
    kicks: &[0],
    randomizer: Randomizer::Reroll8,
    das_delay: 16,
    das_repeat: 6,
    das_style: DasStyle::Plain,
    lock: Lock::OnContact,
    soft_drop: Some(SoftDrop {
        frames_per_row: 2,
        continuous_only: true,
        needs_repress: false,
    }),
    hard_drop: false,
    preview: 1,
    preview_toggle: true,
    preview_default: true,
    line_clear_frames: 20,
    first_piece_frames: 20,
    start_levels: LEVELS_0_19,
    start_labels: &[],
    max_level: 30,
    score_cap: 9_999_999,
    garbage_rows: [0, 3, 5, 8, 10, 12],
    heart_option: false,
    modes: &[ENDLESS, CLEAR_25],
    gravity: |level, _| console_gravity(level),
    entry_delay: |_| 12,
    level_for: level_every_ten,
    score,
    tune: None,
};

pub fn score(info: &LockInfo) -> u64 {
    line_table_points(info.lines, info.level_before) + info.soft_rows as u64
}
