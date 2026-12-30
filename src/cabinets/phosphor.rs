use super::{ENDLESS, LEVELS_0_9};
use crate::engine::piece::BOX_TOP;
use crate::engine::random::Randomizer;
use crate::engine::rules::{DasStyle, Lock, LockInfo, RotateDirs, Rules, level_every_ten};

/// Terminal rules: a 50 Hz loop, one rotate direction, instant drop and placement scoring.
pub static RULES: Rules = Rules {
    name: "phosphor84",
    tick_uhz: 50_000_000,
    visible_rows: 20,
    hidden_rows: 2,
    spawn_x: 3,
    rotation: &BOX_TOP,
    rotate_dirs: RotateDirs::CcwOnly,
    kicks: &[0],
    randomizer: Randomizer::Uniform,
    das_delay: 20,
    das_repeat: 4,
    das_style: DasStyle::Plain,
    lock: Lock::OnContact,
    soft_drop: None,
    hard_drop: true,
    preview: 1,
    preview_toggle: true,
    preview_default: false,
    line_clear_frames: 12,
    first_piece_frames: 25,
    start_levels: LEVELS_0_9,
    start_labels: &[],
    max_level: 9,
    score_cap: 999_999,
    garbage_rows: [0; 6],
    heart_option: false,
    modes: &[ENDLESS],
    gravity,
    entry_delay: |_| 1,
    level_for: level_every_ten,
    score,
    tune: None,
};

fn gravity(level: u32, _heart: bool) -> u16 {
    const TABLE: [u16; 10] = [40, 35, 30, 26, 22, 18, 14, 10, 7, 5];
    TABLE[level.min(9) as usize]
}

/// Each piece pays level + 1, plus one per row covered by the drop key.
/// Showing the next piece halves the payment.
pub fn score(info: &LockInfo) -> u64 {
    let points = (info.level_before + 1 + info.hard_rows) as u64;
    if info.preview_on {
        (points / 2).max(1)
    } else {
        points
    }
}
