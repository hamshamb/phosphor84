use super::{
    PanelStyle, SkinInfo, View, active_cells, blink, clearing, each_cell, next_piece, preview_cells,
};
use crate::render::display::Screen;
use crate::render::{Painter, Rgb, hex};

const BG: Rgb = hex(0x010a03);
const DIM: Rgb = hex(0x14602c);
const MID: Rgb = hex(0x2fd85c);
const BRIGHT: Rgb = hex(0xb6ffc8);

pub const INFO: SkinInfo = SkinInfo {
    size: (640, 400),
    screen: Screen::Crt,
    panel: PanelStyle {
        bg: BG,
        border: MID,
        text: MID,
        accent: BRIGHT,
        dim: DIM,
        text_scale_y: 2.0,
    },
};

const WELL_COL: i32 = 30;
const WELL_ROW: i32 = 2;

fn t(p: &Painter, col: i32, row: i32, s: &str, c: Rgb) {
    p.glyphs(col as f32 * 8.0, row as f32 * 16.0, s, c, 1.0, 1.0, 2.0);
}

fn tr(p: &Painter, right_col: i32, row: i32, s: &str, c: Rgb) {
    t(p, right_col - s.chars().count() as i32, row, s, c);
}

pub fn mini_color(_cell: u8) -> Rgb {
    MID
}

pub fn draw(p: &Painter, v: &View) {
    let g = v.game;
    p.rect(0.0, 0.0, 640.0, 400.0, BG);
    let rows = g.rules.visible_rows as i32;

    t(p, 3, 1, "PHOSPHOR '84", BRIGHT);
    t(p, 3, 2, "------------", DIM);
    let stats = [
        ("LEVEL", g.level as u64),
        ("LINES", g.lines as u64),
        ("SCORE", g.score),
    ];
    for (i, (label, value)) in stats.iter().enumerate() {
        let row = 4 + i as i32 * 2;
        t(p, 3, row, label, MID);
        tr(p, 25, row, &value.to_string(), BRIGHT);
    }
    t(p, 3, 11, "NEXT", MID);
    match next_piece(g) {
        Some(kind) => {
            let (cells, w, _) = preview_cells(g, kind);
            let ox = 14 - w as i32;
            for (x, y) in cells {
                t(p, ox + x as i32 * 2, 13 + y as i32, "[]", BRIGHT);
            }
        }
        None => t(p, 9, 13, "(HIDDEN)", DIM),
    }
    let pieces: u32 = g.stats.pieces.iter().sum();
    t(p, 3, 17, "PIECES", MID);
    tr(p, 25, 17, &pieces.to_string(), BRIGHT);
    t(p, 3, 18, "BEST", MID);
    tr(p, 25, 18, &v.fx.best.max(g.score).to_string(), BRIGHT);

    let help = [
        ("CONTROLS", ""),
        ("", ""),
        ("LEFT RIGHT", "MOVE"),
        ("UP  Z  X", "TURN"),
        ("DOWN SPACE", "DROP"),
        ("P", "PAUSE"),
        ("ESC", "MENU"),
    ];
    for (i, (key, action)) in help.iter().enumerate() {
        let row = 1 + i as i32 + if i > 0 { 1 } else { 0 };
        t(p, 55, row, key, if i == 0 { BRIGHT } else { MID });
        t(p, 69, row, action, DIM);
    }
    t(p, 55, 2, "--------", DIM);
    t(p, 55, 12, "ONE POINT PER ROW", DIM);
    t(p, 55, 13, "DROPPED, PLUS THE", DIM);
    t(p, 55, 14, "LEVEL. THE PREVIEW", DIM);
    t(p, 55, 15, "HALVES EACH PIECE.", DIM);

    for r in 0..rows {
        t(p, WELL_COL - 1, WELL_ROW + r, "|", MID);
        t(p, WELL_COL + 20, WELL_ROW + r, "|", MID);
        for x in 0..10 {
            t(p, WELL_COL + x * 2, WELL_ROW + r, " .", DIM);
        }
    }
    t(
        p,
        WELL_COL - 1,
        WELL_ROW + rows,
        "+====================+",
        MID,
    );

    let clear = clearing(g);
    each_cell(g, |x, y, _| {
        t(p, WELL_COL + x as i32 * 2, WELL_ROW + y as i32, "[]", MID);
    });
    if let Some((progress, full)) = clear {
        let hidden = g.rules.hidden_rows;
        for &row in full.as_slice() {
            let vy = row as i32 - hidden as i32;
            let on = !p.flashes || ((progress * 6.0) as i32) % 2 == 0;
            for x in 0..10 {
                t(
                    p,
                    WELL_COL + x * 2,
                    WELL_ROW + vy,
                    if on { "==" } else { "  " },
                    BRIGHT,
                );
            }
        }
    }
    for (x, y, _) in active_cells(g) {
        t(
            p,
            WELL_COL + x as i32 * 2,
            WELL_ROW + y as i32,
            "[]",
            BRIGHT,
        );
    }

    if !v.demo {
        let cursor = if blink(p, 1.6) { "_" } else { " " };
        t(p, 3, 23, &format!("> RUN{cursor}"), MID);
    } else {
        t(p, 3, 23, "> DEMO", DIM);
    }
}
