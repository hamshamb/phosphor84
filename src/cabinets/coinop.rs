use super::ENDLESS;
use crate::engine::piece::BOX_CENTRE;
use crate::engine::random::Randomizer;
use crate::engine::rules::{
    DasStyle, Lock, LockInfo, RotateDirs, Rules, SoftDrop, level_every_ten,
};

/// Arcade rules: a single rotate button with one-cell wall kicks, a half-second lock delay
/// that only resets when the piece falls, and bonuses for keeping the stack low.
pub static RULES: Rules = Rules {
    name: "coinop89",
    tick_uhz: 60_000_000,
    visible_rows: 20,
    hidden_rows: 2,
    spawn_x: 3,
    rotation: &BOX_CENTRE,
    rotate_dirs: RotateDirs::CcwOnly,
    kicks: &[0, 1, -1],
    randomizer: Randomizer::NoTriple,
    das_delay: 14,
    das_repeat: 4,
    das_style: DasStyle::Plain,
    lock: Lock::Delay {
        frames: 30,
        resets: 0,
    },
    soft_drop: Some(SoftDrop {
        frames_per_row: 1,
        continuous_only: false,
        needs_repress: false,
    }),
    hard_drop: false,
    preview: 1,
    preview_toggle: false,
    preview_default: true,
    line_clear_frames: 30,
    first_piece_frames: 60,
    start_levels: &[0, 3, 6, 9],
    start_labels: &["EASY", "MEDIUM", "HARD", "EXPERT"],
    max_level: 15,
    score_cap: 9_999_999,
    garbage_rows: [0; 6],
    heart_option: false,
    modes: &[ENDLESS],
    gravity,
    entry_delay: |_| 15,
    level_for: level_every_ten,
    score,
    tune: None,
};

fn gravity(level: u32, _heart: bool) -> u16 {
    const TABLE: [u16; 16] = [40, 34, 29, 24, 20, 16, 13, 10, 8, 6, 5, 4, 3, 3, 2, 1];
    TABLE[level.min(15) as usize]
}

/// Lines pay 100 / 300 / 700 / 1500 x (level + 1); soft drop pays a point a row.
/// Finishing a round (ten lines) pays 50 x new level for every empty row above the stack,
/// and emptying the well pays 2000 x (level + 1).
pub fn score(info: &LockInfo) -> u64 {
    const LINES: [u64; 5] = [0, 100, 300, 700, 1500];
    let mult = info.level_before as u64 + 1;
    let mut points = LINES[info.lines.min(4) as usize] * mult + info.soft_rows as u64;
    if info.level_after > info.level_before {
        points += 50 * info.level_after as u64 * info.free_rows as u64;
    }
    if info.lines > 0 && info.board_empty {
        points += 2000 * mult;
    }
    points
}
