use super::{
    PanelStyle, RawImage, SkinCache, SkinInfo, View, active_cells, clearing, draw_preview,
    each_cell, kind_of, next_piece, tile, tile_strip,
};
use crate::cabinets::CabinetId;
use crate::render::display::Screen;
use crate::render::{Painter, Rgb, hex};

const BLACK: Rgb = hex(0x000000);
const CYAN: Rgb = hex(0x55ffff);
const MAGENTA: Rgb = hex(0xff55ff);
const WHITE: Rgb = hex(0xffffff);

pub const INFO: SkinInfo = SkinInfo {
    size: (320, 200),
    screen: Screen::Crt,
    panel: PanelStyle {
        bg: BLACK,
        border: CYAN,
        text: WHITE,
        accent: MAGENTA,
        dim: CYAN,
        text_scale_y: 1.0,
    },
};

const BX: f32 = 120.0;
const BY: f32 = 24.0;

pub fn mini_color(cell: u8) -> Rgb {
    match kind_of(cell) {
        0 | 3 | 5 => CYAN,
        1 | 4 | 6 => MAGENTA,
        _ => WHITE,
    }
}

/// Four colours only, so pieces are told apart by fill pattern as much as by colour.
fn blocks() -> RawImage {
    tile_strip(8, 8, |i, img, x0| {
        let (base, pattern) = match i {
            0 => (CYAN, 0),
            1 => (MAGENTA, 0),
            2 => (WHITE, 0),
            3 => (CYAN, 1),
            4 => (MAGENTA, 1),
            5 => (CYAN, 2),
            6 => (MAGENTA, 2),
            _ => (WHITE, 1),
        };
        for y in 0..7 {
            for x in 0..7 {
                let c = match pattern {
                    1 if (x + y) % 2 == 1 => BLACK,
                    2 if (2..5).contains(&x) && (2..5).contains(&y) => WHITE,
                    _ => base,
                };
                img.set(x0 + x, y, c);
            }
        }
        img.rect(x0 + 7, 0, 1, 8, BLACK);
        img.rect(x0, 7, 8, 1, BLACK);
    })
}

fn boxed(p: &Painter, x: f32, y: f32, w: f32, h: f32, title: &str) {
    p.frame(x, y, w, h, CYAN);
    p.frame(x + 2.0, y + 2.0, w - 4.0, h - 4.0, CYAN);
    let tw = Painter::text_width(title) + 8.0;
    p.rect(x + 8.0, y - 3.0, tw, 8.0, BLACK);
    p.text(x + 12.0, y - 3.0, title, WHITE);
}

pub fn draw(p: &Painter, v: &View, cache: &mut SkinCache) {
    let g = v.game;
    let tex = cache.get(CabinetId::Micro, 0, blocks);
    p.rect(0.0, 0.0, 320.0, 200.0, BLACK);

    p.rect(0.0, 0.0, 320.0, 12.0, MAGENTA);
    p.text(6.0, 2.0, "MICRO '86", BLACK);
    p.text_right(314.0, 2.0, &format!("SCORE {:06}", g.score), BLACK);
    for x in (0..320).step_by(2) {
        p.px(x as f32, 196.0, CYAN);
        p.px(x as f32 + 1.0, 197.0, MAGENTA);
    }

    boxed(p, 8.0, 26.0, 100.0, 46.0, "STATUS");
    p.text(16.0, 38.0, "LEVEL", CYAN);
    p.text_right(100.0, 38.0, &g.level.to_string(), WHITE);
    p.text(16.0, 52.0, "LINES", CYAN);
    p.text_right(100.0, 52.0, &g.lines.to_string(), WHITE);

    boxed(p, 8.0, 84.0, 100.0, 50.0, "NEXT");
    match next_piece(g) {
        Some(kind) => draw_preview(g, kind, 58.0, 110.0, 8.0, |x, y| {
            tile(&tex, kind.index(), 8.0, x, y)
        }),
        None => {
            p.text_center(58.0, 102.0, "HIDDEN", CYAN);
            p.text_center(58.0, 114.0, "FULL PTS", MAGENTA);
        }
    }

    boxed(p, 8.0, 146.0, 100.0, 40.0, "PIECE");
    p.text(16.0, 158.0, "LAST", CYAN);
    p.text_right(100.0, 158.0, &format!("+{}", g.last_points), WHITE);
    p.text(16.0, 170.0, "BEST", CYAN);
    p.text_right(100.0, 170.0, &v.fx.best.max(g.score).to_string(), WHITE);

    boxed(p, 212.0, 26.0, 100.0, 90.0, "KEYS");
    let keys = [
        ("\u{3}\u{2}", "MOVE"),
        ("UP", "TURN"),
        ("SPC", "DROP"),
        ("P", "PAUSE"),
        ("ESC", "QUIT"),
    ];
    for (i, (k, a)) in keys.iter().enumerate() {
        let y = 38.0 + i as f32 * 14.0;
        p.text(220.0, y, k, MAGENTA);
        p.text(260.0, y, a, WHITE);
    }
    boxed(p, 212.0, 128.0, 100.0, 58.0, "TIP");
    for (i, line) in [
        "DROP EARLY",
        "EACH ROW A",
        "PIECE HAS",
        "FALLEN",
        "COSTS ONE.",
    ]
    .iter()
    .enumerate()
    {
        p.text(218.0, 136.0 + i as f32 * 9.0, line, CYAN);
    }

    let rows = g.rules.visible_rows as f32;
    p.rect(BX - 4.0, BY - 4.0, 88.0, rows * 8.0 + 8.0, WHITE);
    p.rect(BX - 2.0, BY - 2.0, 84.0, rows * 8.0 + 4.0, MAGENTA);
    p.rect(BX, BY, 80.0, rows * 8.0, BLACK);
    each_cell(g, |x, y, c| {
        let k = if c == 8 { 7 } else { kind_of(c) };
        tile(&tex, k, 8.0, BX + x as f32 * 8.0, BY + y as f32 * 8.0);
        p.piece_mark(BX + x as f32 * 8.0, BY + y as f32 * 8.0, 7.0, k, BLACK);
    });
    if let Some((progress, full)) = clearing(g) {
        let on = !p.flashes || ((progress * 3.0) as i32) % 2 == 0;
        for &row in full.as_slice() {
            let vy = row as f32 - g.rules.hidden_rows as f32;
            p.rect(BX, BY + vy * 8.0, 80.0, 8.0, if on { WHITE } else { BLACK });
        }
    }
    for (x, y, k) in active_cells(g) {
        tile(
            &tex,
            k.index(),
            8.0,
            BX + x as f32 * 8.0,
            BY + y as f32 * 8.0,
        );
        p.piece_mark(
            BX + x as f32 * 8.0,
            BY + y as f32 * 8.0,
            7.0,
            k.index(),
            BLACK,
        );
    }
}
