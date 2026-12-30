use super::board::{Board, WIDTH};
use super::game::{Game, Phase};
use super::input::{self, Input};
use super::piece::Active;
use super::random::Rng;
use super::rules::RotateDirs;

/// A simple placement bot that drives the attract-mode previews through ordinary inputs.
pub struct Bot {
    rng: Rng,
    target: Option<Target>,
    tick: u32,
}

#[derive(Clone, Copy)]
struct Target {
    turns: u8,
    x: i8,
    spawn_count: u32,
}

impl Bot {
    pub fn new(seed: u64) -> Self {
        Bot {
            rng: Rng::new(seed),
            target: None,
            tick: 0,
        }
    }

    pub fn input(&mut self, game: &Game) -> Input {
        self.tick = self.tick.wrapping_add(1);
        let Some(piece) = game.piece.filter(|_| game.phase == Phase::Falling) else {
            return Input::default();
        };
        let spawned: u32 = game.stats.pieces.iter().sum();
        if self.target.is_none_or(|t| t.spawn_count != spawned) {
            self.target = Some(self.plan(game, piece, spawned));
        }
        let target = self.target.as_mut().expect("planned");
        let dir_button = if game.rules.rotate_dirs == RotateDirs::CcwOnly {
            input::CCW
        } else {
            input::CW
        };
        let tap = self.tick.is_multiple_of(4);
        if target.turns > 0 {
            if tap {
                target.turns -= 1;
                return Input {
                    held: dir_button,
                    pressed: dir_button,
                };
            }
            return Input::default();
        }
        if piece.x != target.x {
            let b = if piece.x > target.x {
                input::LEFT
            } else {
                input::RIGHT
            };
            return if tap {
                Input {
                    held: b,
                    pressed: b,
                }
            } else {
                Input::default()
            };
        }
        if game.rules.hard_drop && tap {
            Input {
                held: input::DROP,
                pressed: input::DROP | input::DOWN,
            }
        } else if game.rules.soft_drop.is_some() {
            Input {
                held: input::DOWN,
                pressed: if tap { input::DOWN } else { 0 },
            }
        } else {
            Input::default()
        }
    }

    fn plan(&mut self, game: &Game, piece: Active, spawn_count: u32) -> Target {
        let table = game.rules.rotation;
        let dir = if game.rules.rotate_dirs == RotateDirs::CcwOnly {
            -1
        } else {
            1
        };
        let mut best = Target {
            turns: 0,
            x: piece.x,
            spawn_count,
        };
        let mut best_score = f32::MIN;
        let mut rot = piece.rot;
        for turns in 0..table.state_count(piece.kind) {
            for x in -3..WIDTH as i8 + 3 {
                let mut cand = Active { rot, x, ..piece };
                if !game.board.fits(&cand, table) {
                    continue;
                }
                while game.board.fits(
                    &Active {
                        y: cand.y + 1,
                        ..cand
                    },
                    table,
                ) {
                    cand.y += 1;
                }
                let mut board = game.board.clone();
                board.place(&cand, table);
                let full = board.full_rows();
                board.collapse(&full);
                let noise = self.rng.below(100) as f32 / 400.0;
                let score = evaluate(&board) + full.len() as f32 * 0.8 + noise;
                if score > best_score {
                    best_score = score;
                    best = Target {
                        turns,
                        x,
                        spawn_count,
                    };
                }
            }
            rot = table.turn(piece.kind, rot, dir);
        }
        best
    }
}

fn evaluate(board: &Board) -> f32 {
    let h = board.height() as i8;
    let mut heights = [0i32; WIDTH];
    let mut holes = 0;
    for (x, height) in heights.iter_mut().enumerate() {
        let mut seen = false;
        for y in 0..h {
            let filled = board.get(x as i8, y) != 0;
            if filled && !seen {
                seen = true;
                *height = (h - y) as i32;
            } else if !filled && seen {
                holes += 1;
            }
        }
    }
    let total: i32 = heights.iter().sum();
    let bumps: i32 = heights.windows(2).map(|w| (w[0] - w[1]).abs()).sum();
    let peak = *heights.iter().max().unwrap_or(&0);
    -0.51 * total as f32 - 0.36 * holes as f32 * 2.0 - 0.18 * bumps as f32 - 0.3 * peak as f32
}
