use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
pub enum Kind {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

impl Kind {
    pub const ALL: [Kind; 7] = [
        Kind::I,
        Kind::O,
        Kind::T,
        Kind::S,
        Kind::Z,
        Kind::J,
        Kind::L,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn from_index(i: usize) -> Kind {
        Kind::ALL[i % 7]
    }

    pub fn letter(self) -> char {
        ['I', 'O', 'T', 'S', 'Z', 'J', 'L'][self.index()]
    }
}

pub type Cells = [(i8, i8); 4];

/// Rotation states for every piece. Offsets are relative to the piece origin, y grows downward.
pub struct RotationTable {
    pub name: &'static str,
    states: [[Cells; 4]; 7],
    count: [u8; 7],
}

impl RotationTable {
    pub fn cells(&self, kind: Kind, rot: u8) -> &Cells {
        let i = kind.index();
        &self.states[i][(rot % self.count[i]) as usize]
    }

    pub fn state_count(&self, kind: Kind) -> u8 {
        self.count[kind.index()]
    }

    /// Next rotation index; `dir` is +1 for clockwise, -1 for counter-clockwise.
    pub fn turn(&self, kind: Kind, rot: u8, dir: i8) -> u8 {
        let n = self.count[kind.index()] as i8;
        ((rot as i8 % n) + n + dir).rem_euclid(n) as u8
    }
}

const fn rotate_cw_pivot(c: Cells) -> Cells {
    let mut out = c;
    let mut i = 0;
    while i < 4 {
        out[i] = (-c[i].1, c[i].0);
        i += 1;
    }
    out
}

const fn pivot_states(spawn: Cells) -> [Cells; 4] {
    let r1 = rotate_cw_pivot(spawn);
    let r2 = rotate_cw_pivot(r1);
    let r3 = rotate_cw_pivot(r2);
    [spawn, r1, r2, r3]
}

const fn two_states(a: Cells, b: Cells) -> [Cells; 4] {
    [a, b, a, b]
}

const fn one_state(a: Cells) -> [Cells; 4] {
    [a, a, a, a]
}

const fn shift_x(c: Cells, dx: i8) -> Cells {
    let mut out = c;
    let mut i = 0;
    while i < 4 {
        out[i].0 += dx;
        i += 1;
    }
    out
}

// Pivot-based states in the style of late-80s console games: T, J and L turn about
// their centre block, S, Z and I flip between two states, O never moves.
const T_DOWN: Cells = [(-1, 0), (0, 0), (1, 0), (0, 1)];
const J_DOWN: Cells = [(-1, 0), (0, 0), (1, 0), (1, 1)];
const L_DOWN: Cells = [(-1, 0), (0, 0), (1, 0), (-1, 1)];
const O_PIVOT: Cells = [(-1, 0), (0, 0), (-1, 1), (0, 1)];
const I_FLAT: Cells = [(-2, 0), (-1, 0), (0, 0), (1, 0)];
const I_TALL: Cells = [(0, -2), (0, -1), (0, 0), (0, 1)];
const Z_FLAT: Cells = [(-1, 0), (0, 0), (0, 1), (1, 1)];
const Z_TALL: Cells = [(1, -1), (0, 0), (1, 0), (0, 1)];
const S_FLAT: Cells = [(0, 0), (1, 0), (-1, 1), (0, 1)];
const S_TALL: Cells = [(0, -1), (0, 0), (1, 0), (1, 1)];

/// Right-handed pivot rotation (vertical S, Z and I sit right of centre).
pub static PIVOT_RIGHT: RotationTable = RotationTable {
    name: "Pivot, right-handed",
    states: [
        two_states(I_FLAT, I_TALL),
        one_state(O_PIVOT),
        pivot_states(T_DOWN),
        two_states(S_FLAT, S_TALL),
        two_states(Z_FLAT, Z_TALL),
        pivot_states(J_DOWN),
        pivot_states(L_DOWN),
    ],
    count: [2, 1, 4, 2, 2, 4, 4],
};

/// Left-handed pivot rotation (vertical S, Z and I sit left of centre), as on early handhelds.
pub static PIVOT_LEFT: RotationTable = RotationTable {
    name: "Pivot, left-handed",
    states: [
        two_states(I_FLAT, shift_x(I_TALL, -1)),
        one_state(O_PIVOT),
        pivot_states(T_DOWN),
        two_states(S_FLAT, shift_x(S_TALL, -1)),
        two_states(Z_FLAT, shift_x(Z_TALL, -1)),
        pivot_states(J_DOWN),
        pivot_states(L_DOWN),
    ],
    count: [2, 1, 4, 2, 2, 4, 4],
};

// Box rotation: each piece turns inside an n by n box. Used by the computer and arcade cabinets.
const BOX_I: Cells = [(0, 1), (1, 1), (2, 1), (3, 1)];
const BOX_O: Cells = [(1, 0), (2, 0), (1, 1), (2, 1)];
const BOX_T: Cells = [(1, 0), (0, 1), (1, 1), (2, 1)];
const BOX_S: Cells = [(1, 0), (2, 0), (0, 1), (1, 1)];
const BOX_Z: Cells = [(0, 0), (1, 0), (1, 1), (2, 1)];
const BOX_J: Cells = [(0, 0), (0, 1), (1, 1), (2, 1)];
const BOX_L: Cells = [(2, 0), (0, 1), (1, 1), (2, 1)];

const fn box_states(base: Cells, n: i8, top_align: bool) -> [Cells; 4] {
    let mut states = [base; 4];
    let mut r = 1;
    while r < 4 {
        let prev = states[r - 1];
        let mut next = prev;
        let mut i = 0;
        while i < 4 {
            next[i] = (n - 1 - prev[i].1, prev[i].0);
            i += 1;
        }
        states[r] = next;
        r += 1;
    }
    if top_align {
        let mut r = 0;
        while r < 4 {
            let mut min_y = 8;
            let mut i = 0;
            while i < 4 {
                if states[r][i].1 < min_y {
                    min_y = states[r][i].1;
                }
                i += 1;
            }
            let mut i = 0;
            while i < 4 {
                states[r][i].1 -= min_y;
                i += 1;
            }
            r += 1;
        }
    }
    states
}

/// Box rotation that keeps the piece pressed against the top of its box, so a turning piece
/// never reaches lower than its highest block. Typical of terminal and early PC versions.
pub static BOX_TOP: RotationTable = RotationTable {
    name: "Box, top-aligned",
    states: [
        box_states(BOX_I, 4, true),
        one_state(BOX_O),
        box_states(BOX_T, 3, true),
        box_states(BOX_S, 3, true),
        box_states(BOX_Z, 3, true),
        box_states(BOX_J, 3, true),
        box_states(BOX_L, 3, true),
    ],
    count: [4, 1, 4, 4, 4, 4, 4],
};

/// Plain box rotation about the box centre.
pub static BOX_CENTRE: RotationTable = RotationTable {
    name: "Box, centred",
    states: [
        box_states(BOX_I, 4, false),
        one_state(BOX_O),
        box_states(BOX_T, 3, false),
        box_states(BOX_S, 3, false),
        box_states(BOX_Z, 3, false),
        box_states(BOX_J, 3, false),
        box_states(BOX_L, 3, false),
    ],
    count: [4, 1, 4, 4, 4, 4, 4],
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Active {
    pub kind: Kind,
    pub rot: u8,
    pub x: i8,
    pub y: i8,
}

impl Active {
    pub fn cells<'a>(&self, table: &'a RotationTable) -> impl Iterator<Item = (i8, i8)> + use<'a> {
        let (x, y) = (self.x, self.y);
        table
            .cells(self.kind, self.rot)
            .iter()
            .map(move |&(dx, dy)| (x + dx, y + dy))
    }
}
