use super::{ENDLESS, LEVELS_0_9};
use crate::engine::piece::BOX_TOP;
use crate::engine::random::Randomizer;
use crate::engine::rules::{DasStyle, Lock, LockInfo, RotateDirs, Rules, level_every_ten};

/// Early PC rules. The game loop runs on the 18.2 Hz BIOS timer, which gives movement its
/// coarse, stepping feel.
pub static RULES: Rules = Rules {
    name: "micro86",
    tick_uhz: 18_206_500,
    visible_rows: 20,
    hidden_rows: 2,
    spawn_x: 3,
    rotation: &BOX_TOP,
    rotate_dirs: RotateDirs::CcwOnly,
    kicks: &[0],
    randomizer: Randomizer::Uniform,
    das_delay: 5,
    das_repeat: 1,
    das_style: DasStyle::Plain,
    lock: Lock::OnContact,
    soft_drop: None,
    hard_drop: true,
    preview: 1,
    preview_toggle: true,
    preview_default: false,
    line_clear_frames: 3,
    first_piece_frames: 4,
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
    const TABLE: [u16; 10] = [18, 16, 14, 12, 10, 8, 6, 4, 3, 2];
    TABLE[level.min(9) as usize]
}

/// Placement scoring: 24 + 3 x level, less one for every row the piece fell before it was
/// dropped. Lines pay nothing. With the preview on, a quarter is withheld.
pub fn score(info: &LockInfo) -> u64 {
    let points = (24 + 3 * info.level_before).saturating_sub(info.fall_rows) as u64;
    if info.preview_on {
        points * 3 / 4
    } else {
        points
    }
}
