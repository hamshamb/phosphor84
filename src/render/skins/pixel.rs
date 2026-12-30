use super::{
    PanelStyle, RawImage, SkinCache, SkinInfo, View, active_cells, clearing, draw_preview,
    each_cell, hash, kind_of, next_piece, preview_cells, tile, tile_strip,
};
use crate::cabinets::CabinetId;
use crate::engine::piece::Kind;
use crate::render::display::Screen;
use crate::render::theme::EGA;
use crate::render::{Painter, Rgb};

const fn ega(i: usize) -> Rgb {
    EGA[i]
}

const BLACK: Rgb = ega(0);
const STONE: Rgb = ega(7);
const SHADOW: Rgb = ega(8);
const WHITE: Rgb = ega(15);
const YELLOW: Rgb = ega(14);

pub const INFO: SkinInfo = SkinInfo {
    size: (320, 200),
    screen: Screen::Crt,
    panel: PanelStyle {
        bg: ega(1),
        border: STONE,
        text: WHITE,
        accent: YELLOW,
        dim: ega(11),
        text_scale_y: 1.0,
    },
};

const BX: f32 = 120.0;
const BY: f32 = 20.0;

const PIECES: [(usize, usize, usize); 8] = [
    (3, 11, 1),
    (14, 15, 6),
    (5, 13, 1),
    (2, 10, 8),
    (4, 12, 6),
    (1, 9, 8),
    (6, 14, 4),
    (7, 15, 8),
];

pub fn mini_color(cell: u8) -> Rgb {
    let k = if cell == 8 { 7 } else { kind_of(cell) };
    ega(PIECES[k].0)
}

fn blocks() -> RawImage {
    tile_strip(8, 8, |i, img, x0| {
        let (base, light, dark) = PIECES[i];
        img.rect(x0, 0, 8, 8, ega(base));
        img.rect(x0, 0, 8, 1, ega(light));
        img.rect(x0, 0, 1, 8, ega(light));
        img.rect(x0, 7, 8, 1, ega(dark));
        img.rect(x0 + 7, 0, 1, 8, ega(dark));
        img.rect(x0 + 2, 2, 2, 1, ega(light));
        img.set(x0 + 2, 3, ega(light));
    })
}

/// Ordered 2x2 dither between two palette entries.
fn dither(x: i32, y: i32, t: f32, a: Rgb, b: Rgb) -> Rgb {
    const M: [[f32; 2]; 2] = [[0.125, 0.625], [0.875, 0.375]];
    if t > M[(y & 1) as usize][(x & 1) as usize] {
        b
    } else {
        a
    }
}

fn ridge(x: i32, seed: u32, base: f32, amp: f32) -> i32 {
    let xf = x as f32;
    let s = seed as f32;
    let v = (xf * 0.021 + s).sin() * 0.5
        + (xf * 0.057 + s * 2.3).sin() * 0.3
        + (xf * 0.13 + s * 0.7).sin() * 0.2;
    (base - v * amp) as i32
}

/// Four painted backdrops, one per level cycle: a citadel at night, a harbour at dusk,
/// snowy peaks and an autumn valley.
fn backdrop(scene: u32) -> RawImage {
    let mut img = RawImage::new(320, 200, Some(BLACK));
    let sky: [(usize, usize); 4] = match scene {
        0 => [(0, 0), (0, 1), (1, 1), (1, 5)],
        1 => [(1, 5), (5, 4), (4, 12), (12, 14)],
        2 => [(1, 9), (9, 9), (9, 11), (11, 15)],
        _ => [(3, 3), (3, 11), (11, 11), (11, 15)],
    };
    for y in 0..200 {
        let t = y as f32 / 140.0 * 4.0;
        let band = (t as usize).min(3);
        let (a, b) = sky[band];
        for x in 0..320 {
            img.set(x, y, dither(x, y, t.fract(), ega(a), ega(b)));
        }
    }
    if scene == 0 {
        for i in 0..90 {
            let h = hash(i, 7, 1);
            img.set(
                (h % 320) as i32,
                ((h >> 9) % 110) as i32,
                if h & 4 == 0 { WHITE } else { STONE },
            );
        }
        circle(&mut img, 262, 34, 12, ega(15));
        circle(&mut img, 267, 30, 10, ega(1));
    }
    if scene == 1 {
        circle(&mut img, 160, 132, 26, YELLOW);
    }
    let (far, near) = match scene {
        0 => (ega(1), ega(8)),
        1 => (ega(5), ega(0)),
        2 => (ega(7), ega(15)),
        _ => (ega(2), ega(10)),
    };
    for x in 0..320 {
        let top = ridge(x, 3 + scene, 118.0, 30.0);
        for y in top..200 {
            img.set(x, y, far);
        }
        let top2 = ridge(x, 11 + scene, 150.0, 18.0);
        for y in top2..200 {
            let shade = if scene == 2 && (y - top2) > 3 {
                dither(x, y, 0.5, ega(7), ega(15))
            } else {
                near
            };
            img.set(x, y, shade);
        }
    }
    match scene {
        0 => citadel(&mut img),
        1 => harbour(&mut img),
        2 => pines(&mut img, ega(2), ega(0)),
        _ => {
            pines(&mut img, ega(6), ega(4));
            for x in 0..320 {
                for y in 186..200 {
                    img.set(x, y, dither(x, y, 0.5, ega(2), ega(6)));
                }
            }
        }
    }
    img
}

fn circle(img: &mut RawImage, cx: i32, cy: i32, r: i32, c: Rgb) {
    for y in -r..=r {
        for x in -r..=r {
            if x * x + y * y <= r * r {
                img.set(cx + x, cy + y, c);
            }
        }
    }
}

fn citadel(img: &mut RawImage) {
    let towers = [
        (12, 30, 70),
        (44, 18, 96),
        (70, 24, 82),
        (228, 22, 90),
        (256, 30, 64),
        (290, 18, 100),
    ];
    for (x, w, h) in towers {
        let top = 200 - h;
        img.rect(x, top, w, h, ega(8));
        img.rect(x, top, 1, h, ega(7));
        let r = w / 2;
        for dy in 0..r + 6 {
            let half = ((r * r - (dy - 2).pow(2).min(r * r)) as f32).sqrt() as i32;
            let half = if dy < 3 { (dy + 1).min(half) } else { half };
            img.rect(
                x + r - half,
                top - r - 6 + dy,
                half * 2,
                1,
                if dy % 3 == 0 { ega(3) } else { ega(5) },
            );
        }
        img.rect(x + r, top - r - 12, 1, 7, ega(14));
        for wy in (top + 8..200 - 8).step_by(10) {
            for wx in (x + 4..x + w - 4).step_by(7) {
                let lit = !hash(wx, wy, 5).is_multiple_of(3);
                img.rect(wx, wy, 2, 4, if lit { ega(14) } else { ega(0) });
            }
        }
    }
}

fn harbour(img: &mut RawImage) {
    for y in 160..200 {
        for x in 0..320 {
            let t =
                ((y - 160) as f32 / 40.0 + ((x + y * 3) as f32 * 0.2).sin() * 0.15).clamp(0.0, 1.0);
            img.set(x, y, dither(x, y, t, ega(5), ega(1)));
        }
    }
    for y in (162..200).step_by(4) {
        let w = 30 - (y - 160) / 2;
        img.rect(
            160 - w / 2 + (hash(y, 1, 2) % 6) as i32 - 3,
            y,
            w,
            1,
            YELLOW,
        );
    }
    for (x, s) in [(30, 1), (238, -1)] {
        img.rect(x, 168, 50, 6, ega(0));
        img.rect(x + 6, 174, 38, 3, ega(0));
        img.rect(x + 22, 120, 2, 48, ega(0));
        for i in 0..40 {
            let w = i * 2 / 3;
            let x0 = if s > 0 { x + 24 } else { x + 22 - w };
            img.rect(x0, 126 + i, w, 1, ega(7));
        }
    }
}

fn pines(img: &mut RawImage, leaf: Rgb, trunk: Rgb) {
    for i in 0..14 {
        let h = hash(i, 3, 9);
        let x = if i % 2 == 0 {
            (h % 100) as i32
        } else {
            220 + (h % 100) as i32
        };
        let size = 18 + (h >> 8) as i32 % 18;
        let base = 196 - (h >> 4) as i32 % 12;
        img.rect(x - 1, base - 6, 3, 7, trunk);
        for dy in 0..size {
            let half = dy / 2 + 1;
            img.rect(
                x - half,
                base - 6 - size + dy,
                half * 2 + 1,
                1,
                if dy % 4 == 0 { trunk } else { leaf },
            );
        }
    }
}

fn panel(p: &Painter, x: f32, y: f32, w: f32, h: f32) {
    p.rect(x - 3.0, y - 3.0, w + 6.0, h + 6.0, STONE);
    p.bevel(x - 3.0, y - 3.0, w + 6.0, h + 6.0, WHITE, SHADOW);
    p.rect(x, y, w, h, BLACK);
    p.bevel(x - 1.0, y - 1.0, w + 2.0, h + 2.0, SHADOW, WHITE);
}

pub fn draw(p: &Painter, v: &View, cache: &mut SkinCache) {
    let g = v.game;
    let scene = g.level % 4;
    let bg = cache.get(CabinetId::Pixel, 1 + scene, || backdrop(scene));
    let tex = cache.get(CabinetId::Pixel, 0, blocks);
    p.texture(&bg, 0.0, 0.0);

    panel(p, 16.0, 20.0, 88.0, 28.0);
    p.text(24.0, 24.0, "SCORE", ega(11));
    p.text_right(98.0, 36.0, &format!("{:06}", g.score), WHITE);
    panel(p, 16.0, 58.0, 88.0, 36.0);
    p.text(24.0, 62.0, "LEVEL", ega(11));
    p.text_right(98.0, 62.0, &g.level.to_string(), YELLOW);
    p.text(24.0, 76.0, "LINES", ega(11));
    p.text_right(98.0, 76.0, &g.lines.to_string(), YELLOW);
    panel(p, 16.0, 104.0, 88.0, 44.0);
    p.text(24.0, 108.0, "NEXT", ega(11));
    match next_piece(g) {
        Some(kind) => draw_preview(g, kind, 60.0, 132.0, 8.0, |x, y| {
            tile(&tex, kind.index(), 8.0, x, y)
        }),
        None => p.text_center(60.0, 128.0, "HIDDEN", SHADOW),
    }
    panel(p, 16.0, 158.0, 88.0, 22.0);
    p.text(24.0, 165.0, "HEIGHT", ega(11));
    p.text_right(98.0, 165.0, &g.setup.height.to_string(), YELLOW);

    panel(p, 216.0, 20.0, 88.0, 160.0);
    p.text_center(260.0, 25.0, "STATS", ega(11));
    for (i, kind) in Kind::ALL.iter().enumerate() {
        let y = 40.0 + i as f32 * 19.0;
        let (cells, w, _) = preview_cells(g, *kind);
        for (x, yy) in cells {
            let px = 224.0 + (16.0 - w as f32 * 4.0) / 2.0 + x as f32 * 4.0;
            p.rect(px, y + yy as f32 * 4.0, 4.0, 4.0, ega(PIECES[i].0));
            p.px(px, y + yy as f32 * 4.0, ega(PIECES[i].1));
        }
        p.text_right(298.0, y + 1.0, &format!("{:03}", g.stats.pieces[i]), WHITE);
    }

    let rows = g.rules.visible_rows as f32;
    panel(p, BX, BY, 80.0, rows * 8.0);
    each_cell(g, |x, y, c| {
        let k = if c == 8 { 7 } else { kind_of(c) };
        tile(&tex, k, 8.0, BX + x as f32 * 8.0, BY + y as f32 * 8.0);
        p.piece_mark(BX + x as f32 * 8.0, BY + y as f32 * 8.0, 8.0, k, BLACK);
    });
    if let Some((progress, full)) = clearing(g) {
        let c = if !p.flashes || ((progress * 6.0) as i32) % 2 == 0 {
            WHITE
        } else {
            YELLOW
        };
        for &row in full.as_slice() {
            let vy = row as f32 - g.rules.hidden_rows as f32;
            p.rect(BX, BY + vy * 8.0, 80.0, 8.0, c);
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
            BLACK,
        );
    }
    p.rect(0.0, 188.0, 320.0, 12.0, BLACK);
    p.text(4.0, 190.0, "PIXEL '88", YELLOW);
    p.text_right(
        316.0,
        190.0,
        &format!("BEST {:06}", v.fx.best.max(g.score)),
        STONE,
    );
}
