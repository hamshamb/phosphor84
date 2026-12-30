use super::board::{Board, WIDTH};
use super::game::{Game, Phase};
use super::input::{self, Input};
use super::piece::{Active, Kind};
use super::random::Rng;
use super::rules::{RotateDirs, Rules};

/// How fast the bot plays: ticks between button taps and ticks spent "thinking" before the
/// first move of each piece. It speeds up on its own when gravity leaves no time for that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace {
    pub tap: u32,
    pub think: u32,
}

impl Pace {
    /// The quick, busy look of the menu previews.
    pub const DEMO: Pace = Pace { tap: 4, think: 0 };
}

/// A placement bot that plays through ordinary inputs, like a player would.
///
/// While the stack is low it builds flat with the right-hand column left open and saves
/// that well for four-line clears; once the stack gets high it plays for survival. It looks
/// one piece ahead using the preview queue.
pub struct Bot {
    rng: Rng,
    pace: Pace,
    target: Option<Target>,
    wait: u32,
    since: u32,
    mode: Mode,
}

#[derive(Clone, Copy, Debug)]
struct Target {
    rot: u8,
    x: i8,
    spawn_count: u32,
    interval: u32,
    turns_left: u8,
}

/// The column kept open for four-line clears.
const WELL: usize = WIDTH - 1;
/// First moves examined with the next piece as well.
const LOOKAHEAD: usize = 6;

impl Bot {
    pub fn new(seed: u64) -> Self {
        Bot::paced(seed, Pace::DEMO)
    }

    pub fn paced(seed: u64, pace: Pace) -> Self {
        Bot {
            rng: Rng::new(seed),
            pace: Pace {
                tap: pace.tap.max(1),
                think: pace.think,
            },
            target: None,
            wait: 0,
            since: 0,
            mode: Mode::Build,
        }
    }

    pub fn set_pace(&mut self, pace: Pace) {
        self.pace = Pace {
            tap: pace.tap.max(1),
            think: pace.think,
        };
    }

    pub fn input(&mut self, game: &Game) -> Input {
        let Some(piece) = game.piece.filter(|_| game.phase == Phase::Falling) else {
            return Input::default();
        };
        let spawned: u32 = game.stats.pieces.iter().sum();
        if self.target.is_none_or(|t| t.spawn_count != spawned) {
            let (target, landing) = self.plan(game, piece, spawned);
            // Time until the piece lands on its own; keep every move inside it.
            let gravity = game.rules.gravity_at(game.level, game.setup.heart).max(1) as u32;
            let avail = (landing - piece.y).max(0) as u32 * gravity;
            let moves = target.turns_left as u32 + (target.x - piece.x).unsigned_abs() as u32;
            let interval = (avail / (moves + 2)).clamp(1, self.pace.tap);
            self.wait = self
                .pace
                .think
                .min(avail.saturating_sub((moves + 1) * interval) / 2);
            self.since = interval;
            self.target = Some(Target { interval, ..target });
        }
        if self.wait > 0 {
            self.wait -= 1;
            return Input::default();
        }
        let target = self.target.as_mut().expect("planned");
        self.since += 1;
        let tap = |b: u8| Input {
            held: b,
            pressed: b,
        };
        let ready = self.since >= target.interval;
        if piece.rot != target.rot && target.turns_left > 0 {
            if !ready {
                return Input::default();
            }
            self.since = 0;
            target.turns_left -= 1;
            return tap(turn_button(game.rules));
        }
        if piece.x != target.x {
            if !ready {
                return Input::default();
            }
            self.since = 0;
            return tap(if piece.x > target.x {
                input::LEFT
            } else {
                input::RIGHT
            });
        }
        if game.rules.hard_drop {
            if ready {
                Input {
                    held: input::DROP,
                    pressed: input::DROP | input::DOWN,
                }
            } else {
                Input::default()
            }
        } else if game.rules.soft_drop.is_some() {
            Input {
                held: input::DOWN,
                pressed: if ready { input::DOWN } else { 0 },
            }
        } else {
            Input::default()
        }
    }

    /// Picks a placement and returns it with the row the piece will rest on.
    fn plan(&mut self, game: &Game, piece: Active, spawn_count: u32) -> (Target, i8) {
        let rules = game.rules;
        self.mode = self.mode.next(&game.board, rules);
        let mode = self.mode;
        let mut first: Vec<(f32, Placement)> = placements(&game.board, rules, piece)
            .into_iter()
            .map(|p| {
                (
                    p.value(rules, mode) + self.rng.below(100) as f32 / 2000.0,
                    p,
                )
            })
            .collect();
        first.sort_by(|a, b| b.0.total_cmp(&a.0));
        let next = spawn_piece(rules, game.queue[0]);
        let mut best = first.first().map(|f| (f.0, f.1.clone())).unwrap_or((
            0.0,
            Placement {
                piece,
                turns: 0,
                lines: 0,
                board: game.board.clone(),
            },
        ));
        if let Some(next) = next {
            let mut best_pair = f32::MIN;
            for (_, p) in first.iter().take(LOOKAHEAD) {
                let follow = placements(&p.board, rules, next)
                    .iter()
                    .map(|q| q.value(rules, mode) + p.move_value(rules, mode))
                    .fold(f32::MIN, f32::max);
                // A first move that leaves the next piece nowhere to go is a last resort.
                let total = if follow == f32::MIN {
                    p.value(rules, mode) - 1000.0
                } else {
                    follow
                };
                if total > best_pair {
                    best_pair = total;
                    best = (total, p.clone());
                }
            }
        }
        let p = best.1;
        (
            Target {
                rot: p.piece.rot,
                x: p.piece.x,
                spawn_count,
                interval: 1,
                turns_left: p.turns + 1,
            },
            p.piece.y,
        )
    }
}

fn turn_button(rules: &Rules) -> u8 {
    if rules.rotate_dirs == RotateDirs::CcwOnly {
        input::CCW
    } else {
        input::CW
    }
}

fn spawn_piece(rules: &Rules, kind: Kind) -> Option<Active> {
    let top = rules.rotation.cells(kind, 0).iter().map(|c| c.1).min()?;
    Some(Active {
        kind,
        rot: 0,
        x: rules.spawn_x,
        y: rules.hidden_rows as i8 - top,
    })
}

#[derive(Clone)]
struct Placement {
    piece: Active,
    turns: u8,
    lines: usize,
    board: Board,
}

/// Every resting place the bot can reach from `piece`: turn in place, slide along the row,
/// then drop straight down.
fn placements(board: &Board, rules: &Rules, piece: Active) -> Vec<Placement> {
    let table = rules.rotation;
    let dir = if rules.rotate_dirs == RotateDirs::CcwOnly {
        -1
    } else {
        1
    };
    let mut out = Vec::with_capacity(40);
    let mut start = piece;
    for turns in 0..table.state_count(piece.kind) {
        if turns > 0 {
            start.rot = table.turn(piece.kind, start.rot, dir);
            if !board.fits(&start, table) {
                break;
            }
        }
        for step in [-1i8, 1] {
            let mut at = start;
            if step == 1 {
                at.x += 1;
            }
            while board.fits(&at, table) {
                let mut rest = at;
                while board.fits(
                    &Active {
                        y: rest.y + 1,
                        ..rest
                    },
                    table,
                ) {
                    rest.y += 1;
                }
                let mut after = board.clone();
                after.place(&rest, table);
                let full = after.full_rows();
                after.collapse(&full);
                out.push(Placement {
                    piece: rest,
                    turns,
                    lines: full.len(),
                    board: after,
                });
                at.x += step;
            }
        }
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    /// Low stack: build around the well and wait for four-line clears.
    Build,
    /// High stack or a messy board: clear anything and stay alive.
    Survive,
}

impl Mode {
    /// Switches to survival when the stack gets tall or holey, and back to building only
    /// once it is low and clean again, so the bot does not flip between the two.
    fn next(self, board: &Board, rules: &Rules) -> Mode {
        let f = Features::of(board, None);
        let height = f.max_height as f32 / rules.visible_rows as f32;
        match self {
            Mode::Build if height > 0.6 || f.holes > 2 => Mode::Survive,
            Mode::Survive if height < 0.35 && f.holes == 0 => Mode::Build,
            same => same,
        }
    }
}

impl Placement {
    /// Score of the board this placement leaves, plus what the move itself earned.
    fn value(&self, rules: &Rules, mode: Mode) -> f32 {
        let well = (mode == Mode::Build).then_some(WELL);
        Features::of(&self.board, well).score(mode) + self.move_value(rules, mode)
    }

    /// The parts of the score that belong to the move rather than the final board.
    fn move_value(&self, rules: &Rules, mode: Mode) -> f32 {
        let table = rules.rotation;
        let h = (rules.visible_rows + rules.hidden_rows) as f32;
        let (sum, n) = self
            .piece
            .cells(table)
            .fold((0.0f32, 0.0f32), |(s, n), (_, y)| (s + y as f32, n + 1.0));
        let landing = h - sum / n.max(1.0) + self.lines as f32;
        let lines = match mode {
            Mode::Survive => 3.4 * self.lines as f32,
            Mode::Build => [0.0, -9.0, -7.0, -4.0, 40.0][self.lines.min(4)],
        };
        let in_well = mode == Mode::Build
            && self.lines < 4
            && self.piece.cells(table).any(|(x, _)| x as usize == WELL);
        -4.5 * landing + lines - if in_well { 12.0 } else { 0.0 }
    }
}

#[derive(Debug, Default)]
struct Features {
    holes: i32,
    row_transitions: i32,
    col_transitions: i32,
    wells: i32,
    max_height: i32,
}

impl Features {
    /// Board features in the style of well-known placement evaluators. With `well` set, that
    /// column is treated like a wall so an open well is not counted against the board.
    fn of(board: &Board, well: Option<usize>) -> Features {
        let h = board.height() as i8;
        let filled = |x: i8, y: i8| -> bool {
            if x < 0 || x as usize >= WIDTH || well == Some(x as usize) || y >= h {
                return true;
            }
            board.get(x, y) != 0
        };
        let mut f = Features::default();
        for x in 0..WIDTH as i8 {
            if well == Some(x as usize) {
                continue;
            }
            let mut seen = false;
            for y in 0..h {
                let here = board.get(x, y) != 0;
                if here && !seen {
                    seen = true;
                    f.max_height = f.max_height.max((h - y) as i32);
                }
                if !here && seen {
                    f.holes += 1;
                }
                if here != (y + 1 >= h || board.get(x, y + 1) != 0) {
                    f.col_transitions += 1;
                }
            }
            let mut depth = 0;
            for y in 0..h {
                let open = board.get(x, y) == 0;
                if open && filled(x - 1, y) && filled(x + 1, y) {
                    depth += 1;
                    f.wells += depth;
                } else if !open {
                    break;
                } else {
                    depth = 0;
                }
            }
        }
        for y in 0..h {
            let row_used = (0..WIDTH as i8).any(|x| board.get(x, y) != 0);
            if !row_used {
                continue;
            }
            for x in -1..WIDTH as i8 {
                if filled(x, y) != filled(x + 1, y) {
                    f.row_transitions += 1;
                }
            }
        }
        f
    }

    fn score(&self, mode: Mode) -> f32 {
        let base = -3.2 * self.row_transitions as f32
            - 9.3 * self.col_transitions as f32
            - 7.9 * self.holes as f32
            - 3.4 * self.wells as f32;
        match mode {
            Mode::Survive => base,
            Mode::Build => base - 0.5 * self.max_height as f32,
        }
    }
}
