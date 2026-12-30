use super::{CLEAR_25, ENDLESS, LEVELS_0_19, console_gravity};
use crate::engine::piece::PIVOT_RIGHT;
use crate::engine::random::Randomizer;
use crate::engine::rules::{
    DasStyle, Lock, LockInfo, RotateDirs, Rules, SoftDrop, line_table_points,
};

/// The 8-bit console rules: no kicks, no lock delay, 16/6 auto shift that charges against
/// walls, a one-reroll randomizer and the 40 / 100 / 300 / 1200 table.
pub static RULES: Rules = Rules {
    name: "cartridge89",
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
    das_style: DasStyle::WallCharge,
    lock: Lock::OnContact,
    soft_drop: Some(SoftDrop {
        frames_per_row: 2,
        continuous_only: true,
        needs_repress: true,
    }),
    hard_drop: false,
    preview: 1,
    preview_toggle: true,
    preview_default: true,
    line_clear_frames: 18,
    first_piece_frames: 20,
    start_levels: LEVELS_0_19,
    start_labels: &[],
    max_level: 99,
    score_cap: 999_999,
    garbage_rows: [0, 3, 5, 8, 10, 12],
    heart_option: false,
    modes: &[ENDLESS, CLEAR_25],
    gravity: |level, _| console_gravity(level),
    entry_delay,
    level_for,
    score,
    tune: None,
};

/// 10 frames when the piece locks on the bottom two rows, two more for every four rows above.
pub fn entry_delay(rows_from_floor: usize) -> u16 {
    10 + 2 * ((rows_from_floor as u16 + 2) / 4).min(4)
}

/// The first level-up comes after min(start x 10 + 10, max(100, start x 10 - 50)) lines,
/// then every ten lines. High starts therefore stay put for a long time.
pub fn level_for(start: u32, lines: u32) -> u32 {
    let first = (start * 10 + 10).min(100.max((start * 10).saturating_sub(50)));
    if lines < first {
        start
    } else {
        start + 1 + (lines - first) / 10
    }
}

/// Line table at the level the lines were cleared on, plus one point per row of the final
/// continuous soft drop.
pub fn score(info: &LockInfo) -> u64 {
    line_table_points(info.lines, info.level_before) + info.soft_rows as u64
}
