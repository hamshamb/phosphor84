use super::{
    PanelStyle, RawImage, SkinCache, SkinInfo, View, active_cells, clearing, draw_preview,
    each_cell, kind_of, next_piece, preview_cells, tile, tile_strip,
};
use crate::cabinets::CabinetId;
use crate::engine::piece::Kind;
use crate::render::display::Screen;
use crate::render::{Painter, Rgb, hex};

const BLACK: Rgb = hex(0x000000);
const WHITE: Rgb = hex(0xfcfcfc);
const GREY: Rgb = hex(0x7c7c7c);

pub const INFO: SkinInfo = SkinInfo {
    size: (256, 224),
    screen: Screen::Crt,
    panel: PanelStyle {
        bg: BLACK,
        border: WHITE,
        text: WHITE,
        accent: hex(0xfca044),
        dim: GREY,
        text_scale_y: 1.0,
    },
};

/// Two colours per level, cycling every ten levels, as an 8-bit palette budget allows.
const PALETTES: [(Rgb, Rgb); 10] = [
    (hex(0x3c7cfc), hex(0x5cd4fc)),
    (hex(0x00a800), hex(0xb8f818)),
    (hex(0xd800cc), hex(0xf878f8)),
    (hex(0x0058f8), hex(0x58d854)),
    (hex(0xe40058), hex(0x58f898)),
    (hex(0x58f898), hex(0x6888fc)),
    (hex(0xf83800), hex(0x9c9c9c)),
    (hex(0x6844fc), hex(0xa80020)),
    (hex(0x0058f8), hex(0xf83800)),
    (hex(0xf83800), hex(0xfca044)),
];

const BX: f32 = 24.0;
const BY: f32 = 36.0;

fn palette(level: u32) -> (Rgb, Rgb) {
    PALETTES[(level % 10) as usize]
}

/// Tile style per piece: 0 = framed white, 1 = first colour, 2 = second colour.
fn style(cell_kind: usize) -> usize {
    match cell_kind {
        0..=2 => 0,
        3 | 5 => 1,
        _ => 2,
    }
}

pub fn mini_color(cell: u8, level: u32) -> Rgb {
    let (a, b) = palette(level);
    match style(kind_of(cell)) {
        0 => a.mix(WHITE, 0.5),
        1 => a,
        _ => b,
    }
}

fn blocks(level: u32) -> RawImage {
    let (a, b) = palette(level);
    tile_strip(4, 8, |i, img, x0| {
        img.rect(x0, 0, 8, 8, BLACK);
        match i {
            0 => {
                img.rect(x0, 0, 7, 7, a);
                img.rect(x0 + 1, 1, 5, 5, WHITE);
                img.set(x0, 0, WHITE);
            }
            3 => {
                img.rect(x0, 0, 7, 7, b.scale(0.6));
                for y in 0..7 {
                    for x in 0..7 {
                        if (x + y) % 3 == 0 {
                            img.set(x0 + x, y, b);
                        }
                    }
                }
            }
            _ => {
                let c = if i == 1 { a } else { b };
                img.rect(x0, 0, 7, 7, c);
                img.set(x0, 0, WHITE);
                img.rect(x0 + 1, 1, 2, 1, WHITE);
                img.set(x0 + 1, 2, WHITE);
            }
        }
    })
}

fn backdrop(level: u32) -> RawImage {
    let (a, _) = palette(level);
    let dark = a.scale(0.22);
    let mid = a.scale(0.38);
    let mut img = RawImage::new(256, 224, Some(dark));
    for y in 0..224i32 {
        for x in 0..256i32 {
            let (tx, ty) = (x % 16, y % 16);
            let d = (tx - 8).abs() + (ty - 8).abs();
            if d == 7 || d == 3 {
                img.set(x, y, mid);
            } else if d == 0 {
                img.set(x, y, a.scale(0.55));
            }
        }
    }
    img
}

fn window(p: &Painter, x: f32, y: f32, w: f32, h: f32) {
    p.rect(x - 3.0, y - 3.0, w + 6.0, h + 6.0, GREY);
    p.rect(x - 2.0, y - 2.0, w + 4.0, h + 4.0, WHITE);
    p.rect(x, y, w, h, BLACK);
    for (cx, cy) in [
        (x - 3.0, y - 3.0),
        (x + w + 2.0, y - 3.0),
        (x - 3.0, y + h + 2.0),
        (x + w + 2.0, y + h + 2.0),
    ] {
        p.px(cx, cy, BLACK);
    }
}

pub fn draw(p: &Painter, v: &View, cache: &mut SkinCache) {
    let g = v.game;
    let (a, b) = palette(g.level);
    let variant = g.level % 10;
    let bg = cache.get(CabinetId::Cartridge, 20 + variant, || backdrop(variant));
    let tex = cache.get(CabinetId::Cartridge, variant, || blocks(variant));
    p.texture(&bg, 0.0, 0.0);
    let tile_of = |c: u8| if c == 8 { 3 } else { style(kind_of(c)) };

    window(p, BX, 16.0, 80.0, 10.0);
    p.text_center(BX + 40.0, 17.0, g.mode.name, WHITE);

    let rows = g.rules.visible_rows as f32;
    window(p, BX, BY, 80.0, rows * 8.0);
    let four = clearing(g).filter(|(_, rows)| rows.len() == 4);
    if let Some((progress, _)) = four
        && p.flashes
        && ((progress * 8.0) as i32) % 2 == 0
    {
        p.rect(BX, BY, 80.0, rows * 8.0, WHITE);
    }
    let clear = clearing(g);
    let hidden = g.rules.hidden_rows;
    each_cell(g, |x, y, c| {
        if let Some((progress, full)) = clear {
            let swept = (progress * 11.0) as usize;
            if full.contains(y + hidden) && x < swept {
                return;
            }
        }
        let k = tile_of(c);
        tile(&tex, k, 8.0, BX + x as f32 * 8.0, BY + y as f32 * 8.0);
        p.piece_mark(
            BX + x as f32 * 8.0,
            BY + y as f32 * 8.0,
            7.0,
            kind_of(c),
            BLACK,
        );
    });
    for (x, y, k) in active_cells(g) {
        tile(
            &tex,
            style(k.index()),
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

    let rx = 128.0;
    window(p, rx, 16.0, 104.0, 40.0);
    p.text(rx + 6.0, 20.0, "SCORE", b);
    p.text_right(rx + 100.0, 30.0, &format!("{:06}", g.score), WHITE);
    p.text(rx + 6.0, 44.0, "HI", GREY);
    p.text_right(
        rx + 100.0,
        44.0,
        &format!("{:06}", v.fx.best.max(g.score)),
        WHITE,
    );

    window(p, rx, 66.0, 104.0, 10.0);
    let (label, value) = super::goal_text(g);
    p.text(rx + 6.0, 67.0, label, b);
    p.text_right(rx + 100.0, 67.0, &value, WHITE);

    window(p, rx, 88.0, 48.0, 44.0);
    p.text(rx + 8.0, 91.0, "NEXT", b);
    if let Some(kind) = next_piece(g) {
        draw_preview(g, kind, rx + 24.0, 117.0, 8.0, |x, y| {
            tile(&tex, style(kind.index()), 8.0, x, y)
        });
    }
    window(p, rx + 60.0, 88.0, 44.0, 44.0);
    p.text_center(rx + 82.0, 92.0, "LEVEL", b);
    p.big_text_center(rx + 82.0, 108.0, &format!("{:02}", g.level), WHITE, 2.0);

    window(p, rx, 144.0, 104.0, 60.0);
    p.text_center(rx + 52.0, 147.0, "PIECES", b);
    for (i, kind) in Kind::ALL.iter().enumerate() {
        let col = if i < 4 { 0.0 } else { 52.0 };
        let row = (i % 4) as f32;
        let x = rx + 4.0 + col;
        let y = 160.0 + row * 11.0;
        let (cells, w, h) = preview_cells(g, *kind);
        let s = 3.0;
        let ox = x + (14.0 - w as f32 * s) / 2.0;
        let oy = y + (8.0 - h as f32 * s) / 2.0;
        let c = match style(i) {
            0 => a.mix(WHITE, 0.55),
            1 => a,
            _ => b,
        };
        for (cx, cy) in cells {
            p.rect(ox + cx as f32 * s, oy + cy as f32 * s, s - 1.0, s - 1.0, c);
        }
        p.text(
            x + 18.0,
            y,
            &format!("{:03}", g.stats.pieces[i].min(999)),
            WHITE,
        );
    }

    if let Some(age) = v.fx.level_up_age(g, 60)
        && p.flashes
        && age % 8 < 4
    {
        p.frame(BX - 2.0, BY - 2.0, 84.0, rows * 8.0 + 4.0, a);
    }
}
