/// Gameplay buttons as bits, so one tick of input fits in a byte pair.
pub const LEFT: u8 = 1;
pub const RIGHT: u8 = 2;
pub const DOWN: u8 = 4;
pub const CW: u8 = 8;
pub const CCW: u8 = 16;
pub const DROP: u8 = 32;

/// Input for one simulation tick. `pressed` holds buttons that went down since the
/// previous tick, so a tap shorter than a tick is never lost.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Input {
    pub held: u8,
    pub pressed: u8,
}

impl Input {
    pub fn held(&self, b: u8) -> bool {
        self.held & b != 0
    }

    pub fn pressed(&self, b: u8) -> bool {
        self.pressed & b != 0
    }

    pub fn pack(self) -> u16 {
        self.held as u16 | (self.pressed as u16) << 8
    }

    pub fn unpack(v: u16) -> Input {
        Input {
            held: v as u8,
            pressed: (v >> 8) as u8,
        }
    }
}

/// Collects button transitions between ticks.
#[derive(Default, Debug)]
pub struct InputLatch {
    held: u8,
    pending: u8,
}

impl InputLatch {
    /// Feed the current button state once per rendered frame.
    pub fn sample(&mut self, held: u8) {
        self.pending |= held & !self.held;
        self.held = held;
    }

    /// Input for the next tick. Presses are reported once.
    pub fn take(&mut self) -> Input {
        let input = Input {
            held: self.held | self.pending,
            pressed: self.pending,
        };
        self.pending = 0;
        input
    }

    pub fn release_all(&mut self) {
        self.held = 0;
        self.pending = 0;
    }
}
