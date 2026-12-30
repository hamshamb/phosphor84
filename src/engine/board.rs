use super::piece::{Active, Kind, RotationTable};

pub const WIDTH: usize = 10;
pub const MAX_ROWS: usize = 24;
/// Cell value used for rows added at the start of a game.
pub const GARBAGE: u8 = 8;

/// The well. Row 0 is the top of the hidden area. Cells hold 0 when empty, otherwise
/// 1 + piece index, or [`GARBAGE`].
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Board {
    rows: [[u8; WIDTH]; MAX_ROWS],
    height: usize,
}

impl Board {
    pub fn new(height: usize) -> Self {
        assert!(height <= MAX_ROWS);
        Board {
            rows: [[0; WIDTH]; MAX_ROWS],
            height,
        }
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn get(&self, x: i8, y: i8) -> u8 {
        if x < 0 || y < 0 || x as usize >= WIDTH || y as usize >= self.height {
            return 0;
        }
        self.rows[y as usize][x as usize]
    }

    pub fn set(&mut self, x: usize, y: usize, v: u8) {
        self.rows[y][x] = v;
    }

    pub fn row(&self, y: usize) -> &[u8; WIDTH] {
        &self.rows[y]
    }

    /// Cells above the top edge are open; walls and floor are solid.
    pub fn blocked(&self, x: i8, y: i8) -> bool {
        if x < 0 || x as usize >= WIDTH || y as usize >= self.height && y >= 0 {
            return true;
        }
        y >= 0 && self.rows[y as usize][x as usize] != 0
    }

    pub fn fits(&self, piece: &Active, table: &RotationTable) -> bool {
        piece.cells(table).all(|(x, y)| !self.blocked(x, y))
    }

    /// Writes the piece into the board. Returns false if any block landed above the well.
    pub fn place(&mut self, piece: &Active, table: &RotationTable) -> bool {
        let mut inside = true;
        let value = 1 + piece.kind.index() as u8;
        for (x, y) in piece.cells(table) {
            if y < 0 {
                inside = false;
            } else {
                self.rows[y as usize][x as usize] = value;
            }
        }
        inside
    }

    pub fn full_rows(&self) -> FullRows {
        let mut out = FullRows::default();
        for y in 0..self.height {
            if self.rows[y].iter().all(|&c| c != 0) && out.count < 4 {
                out.rows[out.count] = y as u8;
                out.count += 1;
            }
        }
        out
    }

    /// Removes the given rows (sorted top to bottom) and drops everything above them.
    pub fn collapse(&mut self, full: &FullRows) {
        for &row in full.as_slice() {
            let row = row as usize;
            for y in (1..=row).rev() {
                self.rows[y] = self.rows[y - 1];
            }
            self.rows[0] = [0; WIDTH];
        }
    }

    pub fn is_empty(&self) -> bool {
        self.rows[..self.height]
            .iter()
            .all(|r| r.iter().all(|&c| c == 0))
    }

    /// Height of the stack measured in rows from the floor.
    pub fn stack_height(&self) -> usize {
        (0..self.height)
            .find(|&y| self.rows[y].iter().any(|&c| c != 0))
            .map_or(0, |y| self.height - y)
    }

    pub fn kind_at(&self, x: i8, y: i8) -> Option<Kind> {
        match self.get(x, y) {
            v @ 1..=7 => Some(Kind::from_index(v as usize - 1)),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct FullRows {
    rows: [u8; 4],
    count: usize,
}

impl FullRows {
    pub fn as_slice(&self) -> &[u8] {
        &self.rows[..self.count]
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn contains(&self, y: usize) -> bool {
        self.as_slice().iter().any(|&r| r as usize == y)
    }
}
