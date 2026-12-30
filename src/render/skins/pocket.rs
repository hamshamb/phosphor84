use super::{
    PanelStyle, RawImage, SkinCache, SkinInfo, View, active_cells, clearing, draw_preview,
    each_cell, kind_of, next_piece, tile, tile_strip,
};
use crate::cabinets::CabinetId;
use crate::render::display::Screen;
use crate::render::font::HEART;
use crate::render::{Painter, Rgb, hex};

pub const SHADES: [Rgb; 4] = [hex(0xc9d68a), hex(0x8fa25a), hex(0x4c6332), hex(0x1f2d1a)];
const L0: Rgb = SHADES[0];
const L1: Rgb = SHADES[1];
const L2: Rgb = SHADES[2];
const L3: Rgb = SHADES[3];

pub const INFO: SkinInfo = SkinInfo {
    size: (160, 144),
    screen: Screen::Lcd,
    panel: PanelStyle {
        bg: L0,
        border: L3,
        text: L3,
        accent: L2,
        dim: L1,
        text_scale_y: 1.0,
    },
};

const BX: f32 = 72.0;

pub fn mini_color(cell: u8) -> Rgb {
    [L1, L3, L2, L2, L1, L3, L2, L2][if cell == 8 { 7 } else { kind_of(cell) }]
}

/// Four shades only, so every piece has its own tile pattern.
fn blocks() -> RawImage {
    tile_strip(10, 8, |i, img, x0| {
        let border = |img: &mut RawImage| {
            img.rect(x0, 0, 8, 1, L3);
            img.rect(x0, 7, 8, 1, L3);
            img.rect(x0, 0, 1, 8, L3);
            img.rect(x0 + 7, 0, 1, 8, L3);
        };
        match i {
            0 => {
                img.rect(x0, 0, 8, 8, L1);
                border(img);
                img.rect(x0 + 1, 3, 6, 2, L2);
            }
            1 => {
                img.rect(x0, 0, 8, 8, L0);
                border(img);
                img.rect(x0 + 2, 2, 4, 4, L2);
                img.rect(x0 + 3, 3, 2, 2, L3);
            }
            2 => {
                img.rect(x0, 0, 8, 8, L3);
                img.rect(x0 + 2, 2, 4, 4, L1);
            }
            3 => {
                img.rect(x0, 0, 8, 8, L2);
                border(img);
                for y in 1..7 {
                    for x in 1..7 {
                        if (x + y) % 2 == 0 {
                            img.set(x0 + x, y, L1);
                        }
                    }
                }
            }
            4 => {
                img.rect(x0, 0, 8, 8, L1);
                border(img);
                for d in 1..7 {
                    img.set(x0 + d, d, L3);
                    img.set(x0 + d, 7 - d, L2);
                }
            }
            5 => {
                img.rect(x0, 0, 8, 8, L3);
                img.rect(x0 + 1, 1, 6, 1, L0);
                img.rect(x0 + 1, 1, 1, 6, L0);
                img.rect(x0 + 1, 6, 6, 1, L1);
                img.rect(x0 + 6, 1, 1, 6, L1);
            }
            6 => {
                img.rect(x0, 0, 8, 8, L2);
                border(img);
                img.rect(x0 + 1, 1, 3, 1, L0);
                img.rect(x0 + 1, 1, 1, 3, L0);
            }
            7 => {
                img.rect(x0, 0, 8, 8, L2);
                for y in 0..8 {
                    for x in 0..8 {
                        if (x + y) % 2 == 1 {
                            img.set(x0 + x, y, L3);
                        }
                    }
                }
            }
            8 => {
                img.rect(x0, 0, 8, 8, L2);
                img.rect(x0, 3, 8, 1, L3);
                img.rect(x0, 7, 8, 1, L3);
                img.rect(x0 + 3, 0, 1, 3, L3);
                img.rect(x0 + 7, 4, 1, 3, L3);
                img.rect(x0, 0, 3, 1, L1);
                img.rect(x0 + 4, 4, 3, 1, L1);
            }
            _ => {
                img.rect(x0, 0, 8, 8, L1);
                for y in (0..8).step_by(4) {
                    for x in (0..8).step_by(4) {
                        img.set(x0 + x + (y / 4) * 2, y + 1, L2);
                    }
                }
            }
        }
    })
}

fn boxed(p: &Painter, x: f32, y: f32, w: f32, h: f32) {
    p.rect(x + 1.0, y, w - 2.0, h, L3);
    p.rect(x, y + 1.0, w, h - 2.0, L3);
    p.rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0, L0);
}

pub fn draw(p: &Painter, v: &View, cache: &mut SkinCache) {
    let g = v.game;
    let tex = cache.get(CabinetId::Pocket, 0, blocks);
    for y in 0..18 {
        for x in 0..8 {
            tile(&tex, 9, 8.0, x as f32 * 8.0, y as f32 * 8.0);
        }
        tile(&tex, 8, 8.0, BX - 8.0, y as f32 * 8.0);
        tile(&tex, 8, 8.0, BX + 80.0, y as f32 * 8.0);
    }
    p.rect(BX, 0.0, 80.0, 144.0, L0);

    boxed(p, 2.0, 3.0, 60.0, 26.0);
    p.text(6.0, 6.0, "SCORE", L3);
    p.text_right(59.0, 18.0, &format!("{:6}", g.score), L3);
    boxed(p, 2.0, 32.0, 60.0, 24.0);
    p.text(6.0, 35.0, "LEVEL", L3);
    p.text_right(59.0, 45.0, &g.level.to_string(), L3);
    if g.setup.heart {
        p.text(6.0, 45.0, &HEART.to_string(), L2);
    }
    boxed(p, 2.0, 59.0, 60.0, 24.0);
    let (label, value) = match g.lines_left() {
        Some(left) => ("LEFT", left),
        None => ("LINES", g.lines),
    };
    p.text(6.0, 62.0, label, L3);
    p.text_right(59.0, 72.0, &value.to_string(), L3);
    boxed(p, 2.0, 88.0, 60.0, 52.0);
    p.text_center(32.0, 91.0, "NEXT", L2);
    if let Some(kind) = next_piece(g) {
        draw_preview(g, kind, 32.0, 118.0, 8.0, |x, y| {
            tile(&tex, kind.index(), 8.0, x, y)
        });
    }

    let clear = clearing(g);
    let hidden = g.rules.hidden_rows;
    each_cell(g, |x, y, c| {
        if let Some((progress, full)) = clear {
            let hide =
                !p.flashes && progress > 0.5 || p.flashes && ((progress * 6.0) as i32) % 2 == 1;
            if full.contains(y + hidden) && hide {
                return;
            }
        }
        let k = if c == 8 { 7 } else { kind_of(c) };
        tile(&tex, k, 8.0, BX + x as f32 * 8.0, y as f32 * 8.0);
    });
    for (x, y, k) in active_cells(g) {
        tile(&tex, k.index(), 8.0, BX + x as f32 * 8.0, y as f32 * 8.0);
    }
}
