use super::{ENDLESS_HEIGHT, LEVELS_0_9};
use crate::engine::piece::BOX_TOP;
use crate::engine::random::Randomizer;
use crate::engine::rules::{
    DasStyle, Lock, LockInfo, RotateDirs, Rules, SoftDrop, level_every_ten,
};

/// Late-80s PC rules: a 60 Hz loop, both rotate directions, an unscored soft drop, and
/// placement scoring that rewards a high starting clutter.
pub static RULES: Rules = Rules {
    name: "pixel88",
    tick_uhz: 60_000_000,
    visible_rows: 20,
    hidden_rows: 2,
    spawn_x: 3,
    rotation: &BOX_TOP,
    rotate_dirs: RotateDirs::Both,
    kicks: &[0],
    randomizer: Randomizer::Uniform,
    das_delay: 12,
    das_repeat: 3,
    das_style: DasStyle::Plain,
    lock: Lock::OnContact,
    soft_drop: Some(SoftDrop {
        frames_per_row: 3,
        continuous_only: false,
        needs_repress: false,
    }),
    hard_drop: true,
    preview: 1,
    preview_toggle: true,
    preview_default: false,
    line_clear_frames: 20,
    first_piece_frames: 30,
    start_levels: LEVELS_0_9,
    start_labels: &[],
    max_level: 15,
    score_cap: 999_999,
    garbage_rows: [0, 2, 4, 6, 8, 10],
    heart_option: false,
    modes: &[ENDLESS_HEIGHT],
    gravity,
    entry_delay: |_| 6,
    level_for: level_every_ten,
    score,
    tune: None,
};

fn gravity(level: u32, _heart: bool) -> u16 {
    const TABLE: [u16; 16] = [48, 42, 36, 30, 25, 20, 16, 12, 9, 7, 6, 5, 4, 3, 2, 2];
    TABLE[level.min(15) as usize]
}

/// 21 + 3 x level + 2 x starting height, less the rows fallen before the drop key.
/// With the preview on, a quarter is withheld.
pub fn score(info: &LockInfo) -> u64 {
    let base = 21 + 3 * info.level_before + 2 * info.height_option;
    let points = base.saturating_sub(info.fall_rows) as u64;
    if info.preview_on {
        points * 3 / 4
    } else {
        points
    }
}
