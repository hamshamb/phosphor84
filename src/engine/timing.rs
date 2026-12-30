/// Converts real elapsed time into a whole number of simulation ticks without drift.
/// Time is accumulated in nanosecond * micro-hertz units, so no floating point is involved.
#[derive(Clone, Debug)]
pub struct Clock {
    rate_uhz: u64,
    acc: u128,
}

const UNIT: u128 = 1_000_000_000 * 1_000_000;
/// Longer gaps (window drag, sleep, breakpoints) are treated as this much time.
pub const MAX_FRAME_NS: u64 = 100_000_000;

impl Clock {
    pub fn new(rate_uhz: u64) -> Self {
        Clock { rate_uhz, acc: 0 }
    }

    pub fn advance(&mut self, elapsed_ns: u64) -> u32 {
        self.acc += elapsed_ns.min(MAX_FRAME_NS) as u128 * self.rate_uhz as u128;
        let ticks = self.acc / UNIT;
        self.acc -= ticks * UNIT;
        ticks as u32
    }

    pub fn reset(&mut self) {
        self.acc = 0;
    }
}
