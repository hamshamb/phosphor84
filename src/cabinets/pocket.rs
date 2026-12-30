use super::{CLEAR_25, ENDLESS, LEVELS_0_9};
use crate::engine::piece::PIVOT_LEFT;
use crate::engine::random::Randomizer;
use crate::engine::rules::{
    DasStyle, Lock, LockInfo, RotateDirs, Rules, SoftDrop, level_every_ten, line_table_points,
};

/// Monochrome handheld rules: an 18-row well, left-handed pivot rotation, 24/9 auto shift,
/// a nearly instant entry delay and a long line clear.
pub static RULES: Rules = Rules {
    name: "pocket89",
    tick_uhz: 59_727_500,
    visible_rows: 18,
    hidden_rows: 2,
    spawn_x: 4,
    rotation: &PIVOT_LEFT,
    rotate_dirs: RotateDirs::Both,
    kicks: &[0],
    randomizer: Randomizer::BitwiseThreeTries,
    das_delay: 24,
    das_repeat: 9,
    das_style: DasStyle::Plain,
    lock: Lock::OnContact,
    soft_drop: Some(SoftDrop {
        frames_per_row: 3,
        continuous_only: true,
        needs_repress: false,
    }),
    hard_drop: false,
    preview: 1,
    preview_toggle: true,
    preview_default: true,
    line_clear_frames: 90,
    first_piece_frames: 2,
    start_levels: LEVELS_0_9,
    start_labels: &[],
    max_level: 20,
    score_cap: 999_999,
    garbage_rows: [0, 3, 5, 8, 10, 12],
    heart_option: true,
    modes: &[ENDLESS, CLEAR_25],
    gravity,
    entry_delay: |_| 2,
    level_for: level_every_ten,
    score,
    tune: None,
};

/// Frames per row at 59.73 Hz. The heart option plays ten levels faster.
pub fn gravity(level: u32, heart: bool) -> u16 {
    const TABLE: [u16; 21] = [
        53, 49, 45, 41, 37, 33, 28, 22, 17, 11, 10, 9, 8, 7, 6, 6, 5, 5, 4, 4, 3,
    ];
    let index = level + if heart { 10 } else { 0 };
    TABLE[index.min(20) as usize]
}

pub fn score(info: &LockInfo) -> u64 {
    line_table_points(info.lines, info.level_before) + info.soft_rows as u64
}
