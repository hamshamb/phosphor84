use super::{
    PanelStyle, RawImage, SkinCache, SkinInfo, View, active_cells, clearing, draw_preview,
    each_cell, hash, kind_of, next_piece, tile, tile_strip,
};
use crate::cabinets::CabinetId;
use crate::render::display::Screen;
use crate::render::{Painter, Rgb, hex};
use macroquad::prelude::*;

const NAVY: Rgb = hex(0x0c1438);
const WHITE: Rgb = hex(0xf8f8f8);
const SHADOW: Rgb = hex(0x080818);
const GOLD: Rgb = hex(0xf8d050);

pub const INFO: SkinInfo = SkinInfo {
    size: (256, 224),
    screen: Screen::Crt,
    panel: PanelStyle {
        bg: hex(0x182c78),
        border: WHITE,
        text: WHITE,
        accent: GOLD,
        dim: hex(0x90a8f0),
        text_scale_y: 1.0,
    },
};

const BX: f32 = 88.0;
const BY: f32 = 32.0;

const COLORS: [Rgb; 8] = [
    hex(0x38d8f8),
    hex(0xf8d838),
    hex(0xb058f8),
    hex(0x58e070),
    hex(0xf85858),
    hex(0x4878f8),
    hex(0xf89838),
    hex(0x8890a8),
];

pub fn mini_color(cell: u8) -> Rgb {
    COLORS[if cell == 8 { 7 } else { kind_of(cell) }]
}

fn blocks() -> RawImage {
    tile_strip(8, 8, |i, img, x0| {
        let base = COLORS[i];
        for y in 0..8 {
            let shade = base
                .mix(WHITE, 0.3 - y as f32 * 0.06)
                .scale(1.0 - y as f32 * 0.03);
            img.rect(x0, y, 8, 1, shade);
        }
        img.rect(x0, 0, 8, 1, base.mix(WHITE, 0.6));
        img.rect(x0, 0, 1, 7, base.mix(WHITE, 0.35));
        img.rect(x0, 7, 8, 1, base.scale(0.5));
        img.rect(x0 + 7, 1, 1, 7, base.scale(0.6));
        img.rect(x0 + 1, 1, 2, 1, WHITE);
        img.set(x0 + 1, 2, base.mix(WHITE, 0.7));
    })
}

/// Sky colours (top, bottom), cloud colour and hill colours for each level cycle.
const SCENES: [(Rgb, Rgb, Rgb, Rgb, Rgb); 4] = [
    (
        hex(0x2858d8),
        hex(0x98d0f8),
        hex(0xf8f8f8),
        hex(0x50a850),
        hex(0x287838),
    ),
    (
        hex(0x482878),
        hex(0xf89858),
        hex(0xf8b8c8),
        hex(0x683850),
        hex(0x381830),
    ),
    (
        hex(0x040820),
        hex(0x182868),
        hex(0x485898),
        hex(0x101838),
        hex(0x080c20),
    ),
    (
        hex(0x041828),
        hex(0x103848),
        hex(0x58f8a8),
        hex(0x183040),
        hex(0x081820),
    ),
];

fn sky(scene: u32) -> RawImage {
    let (top, bottom, ..) = SCENES[scene as usize];
    let mut img = RawImage::new(256, 224, None);
    for y in 0..224 {
        img.rect(0, y, 256, 1, top.mix(bottom, y as f32 / 200.0));
    }
    if scene == 2 {
        for i in 0..80 {
            let h = hash(i, 4, 21);
            img.set(
                (h % 256) as i32,
                ((h >> 9) % 150) as i32,
                if h & 8 == 0 { WHITE } else { hex(0x8898d8) },
            );
        }
        for y in -9i32..=9 {
            for x in -9i32..=9 {
                if x * x + y * y <= 81 && (x - 4) * (x - 4) + (y + 2) * (y + 2) > 64 {
                    img.set(214 + x, 30 + y, hex(0xf8f0c0));
                }
            }
        }
    }
    img
}

/// A 512 pixel wide strip so it can scroll and wrap.
fn clouds(scene: u32) -> RawImage {
    let (_, _, cloud, ..) = SCENES[scene as usize];
    let mut img = RawImage::new(512, 224, None);
    if scene == 3 {
        for x in 0..512 {
            let base = 50.0 + (x as f32 * 0.03).sin() * 18.0 + (x as f32 * 0.011).cos() * 10.0;
            for d in 0..34 {
                let a = 1.0 - d as f32 / 34.0;
                if hash(x, d, 3) % 100 < (a * 70.0) as u32 {
                    img.set(x, base as i32 + d, cloud.mix(hex(0x2888a8), 1.0 - a));
                }
            }
        }
        return img;
    }
    for i in 0..9 {
        let h = hash(i, 9, scene);
        let cx = (i * 57 + (h % 30) as i32) % 512;
        let cy = 30 + (h >> 8) as i32 % 70;
        for b in 0..5 {
            let r = 7 + (hash(i, b, 5) % 7) as i32;
            let bx = cx + b * 9 - 18;
            let by = cy - (hash(b, i, 6) % 6) as i32;
            for y in -r..=r {
                for x in -r..=r {
                    if x * x + y * y <= r * r {
                        let shade = if y > r / 3 { cloud.scale(0.85) } else { cloud };
                        img.set((bx + x).rem_euclid(512), by + y, shade);
                    }
                }
            }
        }
    }
    img
}

fn hills(scene: u32) -> RawImage {
    let (.., far, near) = SCENES[scene as usize];
    let mut img = RawImage::new(512, 224, None);
    for x in 0..512 {
        let t = x as f32 / 512.0 * std::f32::consts::TAU;
        let h1 = 160.0 - (t * 3.0).sin() * 14.0 - (t * 5.0).cos() * 8.0;
        let h2 = 186.0 - (t * 4.0 + 1.0).sin() * 10.0 - (t * 9.0).sin() * 4.0;
        for y in h1 as i32..224 {
            img.set(x, y, far);
        }
        for y in h2 as i32..224 {
            img.set(x, y, near);
        }
        if scene == 2 && hash(x, 1, 8).is_multiple_of(23) {
            img.rect(x, h2 as i32 + 6 + (hash(x, 2, 8) % 20) as i32, 1, 1, GOLD);
        }
    }
    img
}

fn scroll_layer(tex: &Texture2D, offset: f32) {
    let ox = offset.rem_euclid(512.0).floor();
    for k in 0..2 {
        draw_texture(tex, -ox + k as f32 * 512.0, 0.0, macroquad::color::WHITE);
    }
}

fn window(p: &Painter, x: f32, y: f32, w: f32, h: f32) {
    p.rect(x + 1.0, y + 1.0, w, h, SHADOW);
    for row in 0..h as i32 {
        let c = hex(0x2848b8).mix(hex(0x101c58), row as f32 / h);
        p.rect(x, y + row as f32, w, 1.0, c);
    }
    p.rect(x + 1.0, y, w - 2.0, 1.0, WHITE);
    p.rect(x + 1.0, y + h - 1.0, w - 2.0, 1.0, hex(0x8098e0));
    p.rect(x, y + 1.0, 1.0, h - 2.0, WHITE);
    p.rect(x + w - 1.0, y + 1.0, 1.0, h - 2.0, hex(0x8098e0));
}

fn label(p: &Painter, x: f32, y: f32, s: &str, c: Rgb) {
    p.text_shadow(x, y, s, c, SHADOW);
}

pub fn draw(p: &Painter, v: &View, cache: &mut SkinCache) {
    let g = v.game;
    let scene = g.level % 4;
    let sky_tex = cache.get(CabinetId::Super, 10 + scene, || sky(scene));
    let cloud_tex = cache.get(CabinetId::Super, 20 + scene, || clouds(scene));
    let hill_tex = cache.get(CabinetId::Super, 30 + scene, || hills(scene));
    let tex = cache.get(CabinetId::Super, 0, blocks);
    let t = p.anim() as f32;
    p.texture(&sky_tex, 0.0, 0.0);
    scroll_layer(&cloud_tex, t * 6.0);
    scroll_layer(&hill_tex, t * 14.0);

    let rows = g.rules.visible_rows as f32;
    p.rect(BX - 4.0, BY - 4.0, 88.0, rows * 8.0 + 8.0, NAVY);
    p.rect(BX - 3.0, BY - 3.0, 86.0, 1.0, hex(0x90b0ff));
    p.rect(BX - 3.0, BY - 3.0, 1.0, rows * 8.0 + 6.0, hex(0x90b0ff));
    p.rect(BX - 2.0, BY - 2.0, 84.0, rows * 8.0 + 4.0, hex(0x3858c8));
    p.rect_a(BX, BY, 80.0, rows * 8.0, hex(0x060a20), 0.82);
    for x in 1..10 {
        p.rect_a(
            BX + x as f32 * 8.0,
            BY,
            1.0,
            rows * 8.0,
            hex(0x2a3a80),
            0.35,
        );
    }

    let clear = clearing(g);
    each_cell(g, |x, y, c| {
        let k = if c == 8 { 7 } else { kind_of(c) };
        tile(&tex, k, 8.0, BX + x as f32 * 8.0, BY + y as f32 * 8.0);
        p.piece_mark(BX + x as f32 * 8.0, BY + y as f32 * 8.0, 8.0, k, SHADOW);
    });
    if let Some((progress, full)) = clear {
        for &row in full.as_slice() {
            let vy = BY + (row as f32 - g.rules.hidden_rows as f32) * 8.0;
            if progress < 0.5 {
                let a = if p.flashes {
                    0.5 + (progress * 40.0).sin().abs() * 0.5
                } else {
                    0.7
                };
                p.rect_a(BX, vy, 80.0, 8.0, WHITE, a);
            } else {
                let squeeze = ((progress - 0.5) * 2.0 * 4.0).min(4.0);
                p.rect_a(BX, vy, 80.0, 8.0, hex(0x060a20), 1.0);
                p.rect(BX, vy + squeeze, 80.0, 8.0 - squeeze * 2.0, WHITE);
            }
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
            8.0,
            k.index(),
            SHADOW,
        );
    }

    window(p, 8.0, 32.0, 72.0, 30.0);
    label(p, 13.0, 36.0, "SCORE", GOLD);
    label(p, 13.0, 49.0, &format!("{:7}", g.score), WHITE);
    window(p, 8.0, 70.0, 72.0, 30.0);
    let (goal_label, value) = super::goal_text(g);
    label(p, 13.0, 74.0, goal_label, GOLD);
    label(p, 13.0, 87.0, &value, WHITE);
    window(p, 8.0, 108.0, 72.0, 30.0);
    label(p, 13.0, 112.0, "LEVEL", GOLD);
    label(p, 13.0, 125.0, &format!("{:02}", g.level), WHITE);
    window(p, 8.0, 146.0, 72.0, 30.0);
    label(p, 13.0, 150.0, "TOP", GOLD);
    label(
        p,
        13.0,
        163.0,
        &format!("{:7}", v.fx.best.max(g.score)),
        WHITE,
    );

    window(p, 176.0, 32.0, 72.0, 52.0);
    label(p, 181.0, 36.0, "NEXT", GOLD);
    if let Some(kind) = next_piece(g) {
        draw_preview(g, kind, 212.0, 64.0, 8.0, |x, y| {
            tile(&tex, kind.index(), 8.0, x, y)
        });
    }
    window(p, 176.0, 92.0, 72.0, 84.0);
    label(p, 181.0, 96.0, "CLEARS", GOLD);
    for (i, name) in ["1X", "2X", "3X", "4X"].iter().enumerate() {
        let y = 110.0 + i as f32 * 15.0;
        label(p, 181.0, y, name, hex(0x90a8f0));
        let n = g.stats.clears[i];
        let bar = (n as f32 * 3.0).min(30.0);
        p.rect(200.0, y + 1.0, bar, 5.0, COLORS[i * 2 % 7]);
        label(
            p,
            236.0 - if n > 9 { 8.0 } else { 0.0 },
            y,
            &n.min(99).to_string(),
            WHITE,
        );
    }

    if let Some(age) = v.fx.clear_age(g, 60) {
        let words = ["", "SINGLE", "DOUBLE", "TRIPLE", "FOUR LINES!"];
        let word = words[v.fx.clear_lines.min(4) as usize];
        if !word.is_empty() {
            let rise = if p.motion { age as f32 * 0.3 } else { 0.0 };
            p.text_center(BX + 41.0, BY + 40.0 - rise + 1.0, word, SHADOW);
            p.text_center(BX + 40.0, BY + 40.0 - rise, word, GOLD);
        }
    }
    if let Some(age) = v.fx.level_up_age(g, 120) {
        let x = if p.motion {
            256.0 - (age as f32 * 6.0).min(256.0 - BX - 4.0)
        } else {
            BX + 4.0
        };
        p.rect_a(0.0, BY + 70.0, 256.0, 14.0, SHADOW, 0.6);
        label(p, x, BY + 73.0, "LEVEL UP!", GOLD);
    }
}
