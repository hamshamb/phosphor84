use super::board::{Board, FullRows, GARBAGE, WIDTH};
use super::input::{self, Input};
use super::piece::{Active, Kind};
use super::random::PieceSource;
use super::rules::{DasStyle, Goal, Lock, LockInfo, Mode, RotateDirs, Rules};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Setup {
    pub mode: usize,
    pub start_level: u32,
    pub height: u32,
    pub preview: bool,
    pub heart: bool,
    pub seed: u64,
}

impl Default for Setup {
    fn default() -> Self {
        Setup {
            mode: 0,
            start_level: 0,
            height: 0,
            preview: true,
            heart: false,
            seed: 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Waiting before the next piece appears.
    Entry(u16),
    Falling,
    Clearing {
        timer: u16,
        rows: FullRows,
    },
    Over,
    Complete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Spawn,
    Shift,
    Rotate,
    SoftStep,
    HardDrop,
    Lock,
    Clear(u8),
    LevelUp,
    GameOver,
    Complete,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub pieces: [u32; 7],
    pub clears: [u32; 4],
}

#[derive(Clone)]
pub struct Game {
    pub rules: &'static Rules,
    pub setup: Setup,
    pub mode: Mode,
    pub board: Board,
    pub piece: Option<Active>,
    pub queue: [Kind; 3],
    pub phase: Phase,
    pub score: u64,
    pub lines: u32,
    pub level: u32,
    pub stats: Stats,
    /// Ticks since the game started (the game clock).
    pub ticks: u64,
    pub events: Vec<Event>,
    /// Points from the most recent lock, for score pop-ups.
    pub last_points: u64,
    source: PieceSource,
    gravity_count: u16,
    soft_count: u16,
    lock_count: u16,
    lock_resets: u8,
    das_dir: i8,
    das_count: u16,
    soft_rows: u32,
    fall_rows: u32,
    down_armed: bool,
    pending_entry: u16,
    carry: u8,
    time_limit: u64,
}

impl Game {
    pub fn new(rules: &'static Rules, setup: Setup) -> Self {
        let mode = rules.modes[setup.mode.min(rules.modes.len() - 1)];
        let mut source = PieceSource::new(rules.randomizer, setup.seed);
        let mut board = Board::new(rules.total_rows());
        if mode.garbage {
            fill_garbage(
                &mut board,
                rules.garbage_rows[setup.height.min(5) as usize],
                &mut source,
            );
        }
        let queue = [source.deal(), source.deal(), source.deal()];
        let time_limit = match mode.goal {
            Goal::Seconds(s) => s as u64 * rules.tick_uhz / 1_000_000,
            _ => u64::MAX,
        };
        let max_start = rules.start_levels.iter().copied().max().unwrap_or(0);
        let start_level = setup.start_level.min(max_start);
        Game {
            rules,
            setup: Setup {
                start_level,
                ..setup
            },
            mode,
            board,
            piece: None,
            queue,
            phase: Phase::Entry(rules.first_piece_frames.max(1)),
            score: 0,
            lines: 0,
            level: start_level,
            stats: Stats::default(),
            ticks: 0,
            events: Vec::with_capacity(16),
            last_points: 0,
            source,
            gravity_count: 0,
            soft_count: 0,
            lock_count: 0,
            lock_resets: 0,
            das_dir: 0,
            das_count: 0,
            soft_rows: 0,
            fall_rows: 0,
            down_armed: true,
            pending_entry: 1,
            carry: 0,
            time_limit,
        }
    }

    pub fn is_finished(&self) -> bool {
        matches!(self.phase, Phase::Over | Phase::Complete)
    }

    pub fn preview_visible(&self) -> bool {
        !self.rules.preview_toggle || self.setup.preview
    }

    pub fn seconds(&self) -> f64 {
        self.ticks as f64 / self.rules.tick_hz()
    }

    /// Seconds left in a timed mode.
    pub fn seconds_left(&self) -> Option<f64> {
        (self.time_limit != u64::MAX)
            .then(|| self.time_limit.saturating_sub(self.ticks) as f64 / self.rules.tick_hz())
    }

    /// Lines left in a line-goal mode.
    pub fn lines_left(&self) -> Option<u32> {
        match self.mode.goal {
            Goal::Lines(n) => Some(n.saturating_sub(self.lines)),
            _ => None,
        }
    }

    /// Row where the active piece would land, for cabinets that show it.
    pub fn landing_y(&self) -> Option<i8> {
        let mut p = self.piece?;
        while self
            .board
            .fits(&Active { y: p.y + 1, ..p }, self.rules.rotation)
        {
            p.y += 1;
        }
        Some(p.y)
    }

    pub fn tick(&mut self, mut input: Input) {
        self.events.clear();
        if self.is_finished() {
            return;
        }
        if self.rules.soft_drop.is_none() && self.rules.hard_drop && input.pressed(input::DOWN) {
            input.pressed |= input::DROP;
        }
        self.ticks += 1;
        match self.phase {
            Phase::Entry(t) if t > 1 => self.phase = Phase::Entry(t - 1),
            Phase::Entry(_) => {
                self.spawn(input);
                self.carry = input.pressed;
            }
            Phase::Falling => {
                input.pressed |= std::mem::take(&mut self.carry);
                self.falling(input)
            }
            Phase::Clearing { timer, rows } if timer > 1 => {
                self.phase = Phase::Clearing {
                    timer: timer - 1,
                    rows,
                }
            }
            Phase::Clearing { rows, .. } => {
                self.board.collapse(&rows);
                self.phase = Phase::Entry(self.pending_entry);
                self.check_line_goal();
            }
            Phase::Over | Phase::Complete => {}
        }
        if self.ticks >= self.time_limit && !self.is_finished() {
            self.finish(Phase::Complete);
        }
    }

    fn finish(&mut self, phase: Phase) {
        self.phase = phase;
        self.events.push(if phase == Phase::Over {
            Event::GameOver
        } else {
            Event::Complete
        });
    }

    fn check_line_goal(&mut self) {
        if let Goal::Lines(n) = self.mode.goal
            && self.lines >= n
        {
            self.finish(Phase::Complete);
        }
    }

    fn spawn(&mut self, input: Input) {
        let kind = self.queue[0];
        self.queue.rotate_left(1);
        self.queue[2] = self.source.deal();
        let table = self.rules.rotation;
        let top = table.cells(kind, 0).iter().map(|c| c.1).min().unwrap_or(0);
        let piece = Active {
            kind,
            rot: 0,
            x: self.rules.spawn_x,
            y: self.rules.hidden_rows as i8 - top,
        };
        self.piece = Some(piece);
        self.stats.pieces[kind.index()] += 1;
        self.gravity_count = 0;
        self.lock_count = 0;
        self.lock_resets = 0;
        self.soft_rows = 0;
        self.fall_rows = 0;
        if let Some(soft) = self.rules.soft_drop {
            self.down_armed = !(soft.needs_repress && input.held(input::DOWN));
        }
        self.events.push(Event::Spawn);
        if self.board.fits(&piece, table) {
            self.phase = Phase::Falling;
        } else {
            self.finish(Phase::Over);
        }
    }

    fn falling(&mut self, input: Input) {
        self.shift(input);
        self.rotate(input);
        if self.rules.hard_drop && input.pressed(input::DROP) {
            self.hard_drop();
            return;
        }
        if self.piece.is_none() {
            return;
        }
        let soft = self
            .rules
            .soft_drop
            .filter(|_| self.down_armed && input.held(input::DOWN));
        if let Some(rule) = self.rules.soft_drop {
            if !input.held(input::DOWN) {
                self.down_armed = true;
                if rule.continuous_only {
                    self.soft_rows = 0;
                }
            } else if input.pressed(input::DOWN) && self.down_armed {
                self.soft_count = rule.frames_per_row.saturating_sub(1);
            }
        }
        let gravity = self.rules.gravity_at(self.level, self.setup.heart).max(1);
        self.gravity_count += 1;
        match soft {
            Some(rule) if rule.frames_per_row < gravity => {
                self.soft_count += 1;
                if self.soft_count >= rule.frames_per_row {
                    self.soft_count = 0;
                    self.gravity_count = 0;
                    self.step_down(true);
                }
            }
            _ => {
                if self.gravity_count >= gravity {
                    self.gravity_count = 0;
                    self.step_down(soft.is_some());
                }
            }
        }
        if let (Lock::Delay { frames, .. }, Some(p)) = (self.rules.lock, self.piece)
            && !self.can_fall(&p)
        {
            self.lock_count += 1;
            if self.lock_count >= frames {
                self.lock_piece(0);
            }
        }
    }

    fn can_fall(&self, p: &Active) -> bool {
        self.board
            .fits(&Active { y: p.y + 1, ..*p }, self.rules.rotation)
    }

    fn step_down(&mut self, soft: bool) {
        let Some(p) = self.piece else { return };
        if self.can_fall(&p) {
            self.piece = Some(Active { y: p.y + 1, ..p });
            self.fall_rows += 1;
            self.lock_count = 0;
            if soft {
                self.soft_rows += 1;
                self.events.push(Event::SoftStep);
            }
        } else if self.rules.lock == Lock::OnContact {
            self.lock_piece(0);
        }
    }

    fn try_move(&mut self, candidate: Active) -> bool {
        if !self.board.fits(&candidate, self.rules.rotation) {
            return false;
        }
        let was_grounded = self.piece.is_some_and(|p| !self.can_fall(&p));
        self.piece = Some(candidate);
        if let Lock::Delay { resets, .. } = self.rules.lock
            && was_grounded
            && self.lock_resets < resets
        {
            self.lock_resets += 1;
            self.lock_count = 0;
        }
        true
    }

    fn shift(&mut self, input: Input) {
        let (l, r) = (input.held(input::LEFT), input.held(input::RIGHT));
        let (pl, pr) = (input.pressed(input::LEFT), input.pressed(input::RIGHT));
        let want: i8 = match (pl, pr, l, r) {
            (true, false, ..) => -1,
            (false, true, ..) => 1,
            (_, _, true, false) => -1,
            (_, _, false, true) => 1,
            (_, _, true, true) => self.das_dir,
            _ => 0,
        };
        if want == 0 {
            self.das_dir = 0;
            self.das_count = 0;
            return;
        }
        let fresh = (want < 0 && pl) || (want > 0 && pr) || want != self.das_dir;
        let Some(p) = self.piece else { return };
        let (delay, repeat) = (self.rules.das_delay, self.rules.das_repeat);
        let target = Active { x: p.x + want, ..p };
        if fresh {
            self.das_dir = want;
            self.das_count = 0;
            if self.try_move(target) {
                self.events.push(Event::Shift);
            } else if self.rules.das_style == DasStyle::WallCharge {
                self.das_count = delay;
            }
        } else {
            self.das_count = (self.das_count + 1).min(delay);
            if self.das_count >= delay && self.try_move(target) {
                self.das_count = delay - repeat;
                self.events.push(Event::Shift);
            }
        }
    }

    fn rotate(&mut self, input: Input) {
        let mut dir = match (input.pressed(input::CW), input.pressed(input::CCW)) {
            (true, false) => 1,
            (false, true) => -1,
            _ => return,
        };
        if self.rules.rotate_dirs == RotateDirs::CcwOnly {
            dir = -1;
        }
        let Some(p) = self.piece else { return };
        let rot = self.rules.rotation.turn(p.kind, p.rot, dir);
        for &kick in self.rules.kicks {
            if self.try_move(Active {
                rot,
                x: p.x + kick,
                ..p
            }) {
                self.events.push(Event::Rotate);
                return;
            }
        }
    }

    fn hard_drop(&mut self) {
        let Some(mut p) = self.piece else { return };
        let mut rows = 0;
        while self.can_fall(&p) {
            p.y += 1;
            rows += 1;
        }
        self.piece = Some(p);
        self.events.push(Event::HardDrop);
        self.lock_piece(rows);
    }

    fn lock_piece(&mut self, hard_rows: u32) {
        let Some(p) = self.piece.take() else { return };
        let rules = self.rules;
        let inside = self.board.place(&p, rules.rotation);
        let lowest = p.cells(rules.rotation).map(|c| c.1).max().unwrap_or(0);
        let rows_from_floor = (self.board.height() as i8 - 1 - lowest).max(0) as usize;
        let full = self.board.full_rows();
        let cleared = full.len() as u32;
        let level_before = self.level;
        self.lines += cleared;
        if !self.mode.fixed_level {
            self.level = rules
                .level_at(self.setup.start_level, self.lines)
                .clamp(level_before, rules.max_level.max(level_before));
        }
        let mut after = self.board.clone();
        after.collapse(&full);
        let info = LockInfo {
            lines: cleared,
            level_before,
            level_after: self.level,
            soft_rows: self.soft_rows,
            hard_rows,
            fall_rows: self.fall_rows,
            preview_on: self.preview_visible(),
            height_option: self.setup.height,
            board_empty: after.is_empty(),
            free_rows: (rules.visible_rows - after.stack_height().min(rules.visible_rows)) as u32,
        };
        self.last_points = rules.points(&info);
        self.score = (self.score + self.last_points).min(rules.score_cap);
        self.soft_rows = 0;
        self.fall_rows = 0;
        self.events.push(Event::Lock);
        if self.level > level_before {
            self.events.push(Event::LevelUp);
        }
        if cleared > 0 {
            self.stats.clears[cleared as usize - 1] += 1;
            self.events.push(Event::Clear(cleared as u8));
        }
        if !inside {
            self.finish(Phase::Over);
        } else if cleared > 0 {
            self.pending_entry = rules.entry_delay_at(rows_from_floor).max(1);
            self.phase = Phase::Clearing {
                timer: rules.line_clear_frames.max(1),
                rows: full,
            };
        } else {
            self.phase = Phase::Entry(rules.entry_delay_at(rows_from_floor).max(1));
        }
    }
}

fn fill_garbage(board: &mut Board, rows: usize, source: &mut PieceSource) {
    let h = board.height();
    for y in h - rows.min(h)..h {
        let hole = source.rng().below(WIDTH as u32) as usize;
        for x in 0..WIDTH {
            if x != hole && source.rng().below(8) < 5 {
                board.set(x, y, GARBAGE);
            }
        }
    }
}
