use super::game::{Game, Setup};
use super::input::Input;
use super::rules::Rules;
use serde::{Deserialize, Serialize};

/// A recorded game: the setup plus one packed input per tick. Replaying it reproduces the
/// game exactly, which is what the regression tests rely on.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Replay {
    pub seed: u64,
    pub mode: usize,
    pub start_level: u32,
    pub height: u32,
    pub preview: bool,
    pub heart: bool,
    pub inputs: Vec<u16>,
}

impl Replay {
    pub fn new(setup: &Setup) -> Self {
        Replay {
            seed: setup.seed,
            mode: setup.mode,
            start_level: setup.start_level,
            height: setup.height,
            preview: setup.preview,
            heart: setup.heart,
            inputs: Vec::new(),
        }
    }

    pub fn setup(&self) -> Setup {
        Setup {
            mode: self.mode,
            start_level: self.start_level,
            height: self.height,
            preview: self.preview,
            heart: self.heart,
            seed: self.seed,
        }
    }

    pub fn record(&mut self, input: Input) {
        self.inputs.push(input.pack());
    }

    pub fn play(&self, rules: &'static Rules) -> Game {
        let mut game = Game::new(rules, self.setup());
        for &packed in &self.inputs {
            game.tick(Input::unpack(packed));
        }
        game
    }
}
