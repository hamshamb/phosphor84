use super::{
    PanelStyle, RawImage, SkinCache, SkinInfo, View, active_cells, clearing, draw_preview,
    each_cell, hash, kind_of, next_piece, tile, tile_strip,
};
use crate::cabinets::CabinetId;
use crate::render::display::Screen;
use crate::render::{Painter, Rgb, hex};

const WELL: Rgb = hex(0x182040);
const INK: Rgb = hex(0x202038);
const WHITE: Rgb = hex(0xf8f8f8);
const CREAM: Rgb = hex(0xfff4d8);

pub const INFO: SkinInfo = SkinInfo {
    size: (160, 144),
    screen: Screen::Lcd,
    panel: PanelStyle {
        bg: CREAM,
        border: INK,
        text: INK,
        accent: hex(0xe04878),
        dim: hex(0x6878a8),
        text_scale_y: 1.0,
    },
};

const BX: f32 = 8.0;

const COLORS: [Rgb; 8] = [
    hex(0x48c8f8),
    hex(0xf8e048),
    hex(0xc068f0),
    hex(0x58d858),
    hex(0xf05050),
    hex(0x5070f0),
    hex(0xf8a040),
    hex(0xa0a0b0),
];

const HEADERS: [Rgb; 4] = [hex(0xe04878), hex(0x40a8e0), hex(0x48b858), hex(0xf09830)];

pub fn mini_color(cell: u8) -> Rgb {
    COLORS[if cell == 8 { 7 } else { kind_of(cell) }]
}

fn blocks() -> RawImage {
    tile_strip(9, 8, |i, img, x0| {
        if i == 8 {
            for y in 0..8 {
                for x in 0..8 {
                    let c = if (x / 2 + y / 2) % 2 == 0 {
                        hex(0x8890d8)
                    } else {
                        hex(0xd8a0e0)
                    };
                    img.set(x0 + x, y, c);
                }
            }
            return;
        }
        let base = COLORS[i];
        let light = base.mix(WHITE, 0.5);
        let dark = base.scale(0.55);
        img.rect(x0, 0, 8, 8, base);
        img.rect(x0, 0, 7, 1, light);
        img.rect(x0, 0, 1, 7, light);
        img.rect(x0 + 1, 7, 7, 1, dark);
        img.rect(x0 + 7, 1, 1, 7, dark);
        let accent = base.mix(WHITE, 0.25);
        match i {
            0 => img.rect(x0 + 2, 3, 4, 2, accent),
            1 => img.rect(x0 + 2, 2, 4, 4, accent),
            2 => {
                img.rect(x0 + 3, 2, 2, 4, accent);
                img.rect(x0 + 2, 3, 4, 2, accent);
            }
            3 | 4 => {
                for d in 2..6 {
                    let x = if i == 3 { 7 - d } else { d };
                    img.set(x0 + x, d, accent);
                }
            }
            _ => img.rect(x0 + 3, 3, 2, 2, accent),
        }
        img.set(x0 + 1, 1, WHITE);
    })
}

fn boxed(p: &Painter, x: f32, y: f32, w: f32, h: f32, title: &str, header: Rgb) {
    p.rect(x + 1.0, y, w - 2.0, h, INK);
    p.rect(x, y + 1.0, w, h - 2.0, INK);
    p.rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0, CREAM);
    p.rect(x + 1.0, y + 1.0, w - 2.0, 9.0, header);
    p.text(x + 3.0, y + 2.0, title, WHITE);
}

/// The scrolling side panel: 4-pixel bands that repeat every 12 rows, so one tall strip
/// drawn at a vertical offset covers every frame of the animation.
fn stripes() -> RawImage {
    let mut img = RawImage::new(72, 156, None);
    for y in 0..156 {
        for x in 0..72 {
            let band = 88 + x / 4 * 4;
            let pink = ((band + y) / 6) % 2 == 0;
            img.set(x, y, if pink { hex(0xf8d8e8) } else { hex(0xd8e8f8) });
        }
    }
    img
}

pub fn draw(p: &Painter, v: &View, cache: &mut SkinCache) {
    let g = v.game;
    let tex = cache.get(CabinetId::PocketColor, 0, blocks);
    let stripes = cache.get(CabinetId::PocketColor, 1, stripes);
    let shift = (p.anim() * 6.0) as i32;
    macroquad::texture::draw_texture_ex(
        &stripes,
        88.0,
        0.0,
        macroquad::color::WHITE,
        macroquad::texture::DrawTextureParams {
            source: Some(macroquad::math::Rect::new(
                0.0,
                shift.rem_euclid(12) as f32,
                72.0,
                144.0,
            )),
            ..Default::default()
        },
    );
    for y in 0..18 {
        let c = HEADERS[(y as usize / 2) % 4];
        p.rect(0.0, y as f32 * 8.0, 8.0, 8.0, c);
        p.rect(1.0, y as f32 * 8.0 + 1.0, 6.0, 6.0, c.mix(WHITE, 0.35));
        p.rect(88.0, y as f32 * 8.0, 8.0, 8.0, c);
        p.rect(89.0, y as f32 * 8.0 + 1.0, 6.0, 6.0, c.mix(WHITE, 0.35));
    }
    p.rect(BX, 0.0, 80.0, 144.0, WELL);
    for y in 0..18 {
        for x in 0..10 {
            if (x + y) % 2 == 0 {
                p.rect(
                    BX + x as f32 * 8.0,
                    y as f32 * 8.0,
                    8.0,
                    8.0,
                    WELL.mix(WHITE, 0.04),
                );
            }
        }
    }

    boxed(p, 98.0, 2.0, 60.0, 26.0, "SCORE", HEADERS[0]);
    p.text_right(156.0, 16.0, &g.score.to_string(), INK);
    boxed(p, 98.0, 31.0, 60.0, 24.0, "LEVEL", HEADERS[1]);
    p.text_right(156.0, 44.0, &g.level.to_string(), INK);
    let (label, value) = if let Some(s) = g.seconds_left() {
        let s = s.ceil() as u32;
        ("TIME", format!("{}:{:02}", s / 60, s % 60))
    } else if let Some(left) = g.lines_left() {
        ("LEFT", left.to_string())
    } else {
        ("LINES", g.lines.to_string())
    };
    boxed(p, 98.0, 58.0, 60.0, 24.0, label, HEADERS[2]);
    p.text_right(156.0, 71.0, &value, INK);
    boxed(p, 98.0, 85.0, 60.0, 55.0, "NEXT", HEADERS[3]);
    if let Some(kind) = next_piece(g) {
        draw_preview(g, kind, 128.0, 117.0, 8.0, |x, y| {
            tile(&tex, kind.index(), 8.0, x, y)
        });
    }

    let clear = clearing(g);
    each_cell(g, |x, y, c| {
        let k = if c == 8 { 8 } else { kind_of(c) };
        tile(&tex, k, 8.0, BX + x as f32 * 8.0, y as f32 * 8.0);
        p.piece_mark(BX + x as f32 * 8.0, y as f32 * 8.0, 8.0, k.min(7), INK);
    });
    if let Some((progress, full)) = clear {
        for &row in full.as_slice() {
            let vy = (row as f32 - g.rules.hidden_rows as f32) * 8.0;
            let c = if p.flashes && ((progress * 8.0) as i32) % 2 == 0 {
                WHITE
            } else {
                HEADERS[(progress * 4.0) as usize % 4]
            };
            p.rect_a(BX, vy, 80.0, 8.0, c, 0.85);
            for i in 0..12 {
                let h = hash(i, row as i32, (progress * 10.0) as u32);
                p.px(BX + (h % 80) as f32, vy + ((h >> 8) % 8) as f32, WHITE);
            }
        }
    }
    for (x, y, k) in active_cells(g) {
        tile(&tex, k.index(), 8.0, BX + x as f32 * 8.0, y as f32 * 8.0);
        p.piece_mark(BX + x as f32 * 8.0, y as f32 * 8.0, 8.0, k.index(), INK);
    }
    if let Some(age) = v.fx.level_up_age(g, 90)
        && (!p.flashes || age % 10 < 6)
    {
        p.rect(BX + 8.0, 60.0, 64.0, 14.0, INK);
        p.text_center(BX + 40.0, 63.0, "LEVEL UP", hex(0xf8e048));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The strip must reproduce the per-rectangle drawing it replaced, pixel for pixel.
    #[test]
    fn stripe_strip_matches_the_rectangle_pattern() {
        let img = stripes();
        for shift in 0..36 {
            for y in 0..144usize {
                for x in 88..160usize {
                    let band = 88 + (x - 88) / 4 * 4;
                    let pink = ((band + y + shift) / 6) % 2 == 0;
                    let want = if pink { hex(0xf8d8e8) } else { hex(0xd8e8f8) };
                    let row = y + shift % 12;
                    assert_eq!(
                        img.px[row * img.w + x - 88],
                        Some(want),
                        "x {x} y {y} shift {shift}"
                    );
                }
            }
        }
    }
}
