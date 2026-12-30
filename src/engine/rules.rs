use super::piece::RotationTable;
use super::random::Randomizer;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RotateDirs {
    Both,
    /// Both rotate inputs turn the piece counter-clockwise.
    CcwOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DasStyle {
    /// Release-and-repeat. The charge survives between pieces while the key stays held.
    Plain,
    /// Like `Plain`, but pushing against a wall fully charges the counter.
    WallCharge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    /// The piece locks the moment gravity or a soft drop fails to move it down.
    OnContact,
    /// The piece locks after resting for `frames`. Moving down always restarts the timer;
    /// a successful shift or turn restarts it up to `resets` times per piece.
    Delay { frames: u16, resets: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoftDrop {
    pub frames_per_row: u16,
    /// Releasing the key forfeits the rows counted so far (only the final push scores).
    pub continuous_only: bool,
    /// The key has to be pressed again after a new piece appears.
    pub needs_repress: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    Endless,
    /// Finish after clearing this many lines.
    Lines(u32),
    /// Finish when the timer reaches this many seconds.
    Seconds(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ranking {
    Score,
    /// Lowest time wins (line races).
    Time,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mode {
    pub key: &'static str,
    pub name: &'static str,
    pub blurb: &'static str,
    pub goal: Goal,
    pub ranking: Ranking,
    /// Offers a garbage height choice (rows = `garbage_rows[height]`).
    pub garbage: bool,
    /// Level stays at the starting level for the whole game.
    pub fixed_level: bool,
}

/// What the scoring hook sees when a piece locks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LockInfo {
    pub lines: u32,
    pub level_before: u32,
    pub level_after: u32,
    pub soft_rows: u32,
    pub hard_rows: u32,
    /// Rows the piece travelled under gravity or soft drop before it locked or was dropped.
    pub fall_rows: u32,
    pub preview_on: bool,
    pub height_option: u32,
    pub board_empty: bool,
    /// Empty rows above the stack after the clear.
    pub free_rows: u32,
}

/// Everything that makes one cabinet play differently from another.
#[derive(Clone, Copy)]
pub struct Rules {
    pub name: &'static str,
    /// Simulation rate in micro-hertz (60.0988 Hz = 60_098_800).
    pub tick_uhz: u64,
    pub visible_rows: usize,
    pub hidden_rows: usize,
    pub spawn_x: i8,
    pub rotation: &'static RotationTable,
    pub rotate_dirs: RotateDirs,
    /// Horizontal offsets tried in order when turning; `[0]` means no kicks.
    pub kicks: &'static [i8],
    pub randomizer: Randomizer,
    pub das_delay: u16,
    pub das_repeat: u16,
    pub das_style: DasStyle,
    pub lock: Lock,
    pub soft_drop: Option<SoftDrop>,
    pub hard_drop: bool,
    /// Preview pieces when the preview is on.
    pub preview: usize,
    /// The player may switch the preview off (and the cabinet may reward that).
    pub preview_toggle: bool,
    pub line_clear_frames: u16,
    /// Delay before the very first piece.
    pub first_piece_frames: u16,
    /// Selectable starting levels.
    pub start_levels: &'static [u32],
    /// Names shown instead of numbers for the starting levels (empty for plain numbers).
    pub start_labels: &'static [&'static str],
    pub preview_default: bool,
    /// Highest level the counter reaches.
    pub max_level: u32,
    pub score_cap: u64,
    pub garbage_rows: [usize; 6],
    pub heart_option: bool,
    pub modes: &'static [Mode],
    /// Frames per row at a level (`heart` is the optional speed boost).
    pub gravity: fn(level: u32, heart: bool) -> u16,
    /// Entry delay after a piece locks, given the row its lowest block sits on (0 = floor).
    pub entry_delay: fn(rows_from_floor: usize) -> u16,
    pub level_for: fn(start: u32, lines: u32) -> u32,
    pub score: fn(&LockInfo) -> u64,
    /// Data overrides from a mod. Built-in cabinets leave this empty.
    pub tune: Option<&'static Tune>,
}

/// Table-driven replacements for the rule hooks, used by rule variants loaded from mods.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tune {
    /// Frames per row by level; levels past the end use the last entry.
    pub gravity: Option<Vec<u16>>,
    /// Points for 1 to 4 lines, times (level + 1). Replaces the cabinet's scoring.
    pub line_points: Option<[u32; 4]>,
    /// Points per row of soft or hard drop when `line_points` is set.
    pub drop_points: u32,
    pub entry_delay: Option<u16>,
    pub lines_per_level: Option<u32>,
}

impl Rules {
    pub fn gravity_at(&self, level: u32, heart: bool) -> u16 {
        match self.tune.and_then(|t| t.gravity.as_deref()) {
            Some(table) => table[(level as usize).min(table.len() - 1)],
            None => (self.gravity)(level, heart),
        }
    }

    pub fn entry_delay_at(&self, rows_from_floor: usize) -> u16 {
        match self.tune.and_then(|t| t.entry_delay) {
            Some(frames) => frames,
            None => (self.entry_delay)(rows_from_floor),
        }
    }

    pub fn level_at(&self, start: u32, lines: u32) -> u32 {
        match self.tune.and_then(|t| t.lines_per_level) {
            Some(n) => start + lines / n.max(1),
            None => (self.level_for)(start, lines),
        }
    }

    pub fn points(&self, info: &LockInfo) -> u64 {
        match self
            .tune
            .and_then(|t| t.line_points.map(|p| (p, t.drop_points)))
        {
            Some((table, drop)) => {
                let lines = match info.lines {
                    0 => 0,
                    n => table[n.min(4) as usize - 1] as u64,
                };
                lines * (info.level_before as u64 + 1)
                    + drop as u64 * (info.soft_rows + info.hard_rows) as u64
            }
            None => (self.score)(info),
        }
    }

    pub fn total_rows(&self) -> usize {
        self.visible_rows + self.hidden_rows
    }

    pub fn tick_hz(&self) -> f64 {
        self.tick_uhz as f64 / 1_000_000.0
    }
}

/// Level rises every ten lines from the chosen start.
pub fn level_every_ten(start: u32, lines: u32) -> u32 {
    start.max(lines / 10)
}

/// The standard 40 / 100 / 300 / 1200 line table, multiplied by level + 1.
pub fn line_table_points(lines: u32, level: u32) -> u64 {
    const TABLE: [u64; 5] = [0, 40, 100, 300, 1200];
    TABLE[lines.min(4) as usize] * (level as u64 + 1)
}
