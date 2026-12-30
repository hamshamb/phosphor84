use super::piece::Kind;

/// Small deterministic generator (xorshift64*). Same seed, same game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        Rng((z ^ (z >> 31)).max(1))
    }

    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32) as u32
    }

    pub fn below(&mut self, n: u32) -> u32 {
        ((self.next_u32() as u64 * n as u64) >> 32) as u32
    }
}

/// How each cabinet chooses the next piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Randomizer {
    /// Every piece equally likely, no memory.
    Uniform,
    /// Roll one of eight; an eighth result or a repeat of the last piece triggers one reroll.
    Reroll8,
    /// Up to three tries to avoid a piece whose bits are already covered by the last two
    /// (an early handheld quirk that makes repeats rarer but not impossible).
    BitwiseThreeTries,
    /// Never deal the same piece three times in a row.
    NoTriple,
    /// Reroll up to `tries` times while the roll is among the last `depth` pieces.
    History { depth: u8, tries: u8 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PieceSource {
    kind: Randomizer,
    rng: Rng,
    history: [u8; 4],
}

impl PieceSource {
    pub fn new(kind: Randomizer, seed: u64) -> Self {
        PieceSource {
            kind,
            rng: Rng::new(seed),
            history: [7, 7, 7, 7],
        }
    }

    pub fn rng(&mut self) -> &mut Rng {
        &mut self.rng
    }

    pub fn deal(&mut self) -> Kind {
        let prev = self.history[0];
        let prev2 = self.history[1];
        let roll = match self.kind {
            Randomizer::Uniform => self.rng.below(7) as u8,
            Randomizer::Reroll8 => {
                let r = self.rng.below(8) as u8;
                if r == 7 || r == prev {
                    self.rng.below(7) as u8
                } else {
                    r
                }
            }
            Randomizer::BitwiseThreeTries => {
                let mut r = self.rng.below(7) as u8;
                for _ in 0..2 {
                    if prev == 7 || (r | prev | prev2) != prev | prev2 {
                        break;
                    }
                    r = self.rng.below(7) as u8;
                }
                r
            }
            Randomizer::NoTriple => {
                let r = self.rng.below(7) as u8;
                if r == prev && r == prev2 {
                    (r + 1 + self.rng.below(6) as u8) % 7
                } else {
                    r
                }
            }
            Randomizer::History { depth, tries } => {
                let recent = &self.history[..depth as usize];
                let mut r = self.rng.below(7) as u8;
                for _ in 1..tries {
                    if !recent.contains(&r) {
                        break;
                    }
                    r = self.rng.below(7) as u8;
                }
                r
            }
        };
        self.history.rotate_right(1);
        self.history[0] = roll;
        Kind::from_index(roll as usize)
    }
}
