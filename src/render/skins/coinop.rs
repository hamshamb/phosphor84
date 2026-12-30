use super::{
    PanelStyle, RawImage, SkinCache, SkinInfo, View, active_cells, blink, clearing, draw_preview,
    each_cell, hash, kind_of, next_piece, tile, tile_strip,
};
use crate::cabinets::CabinetId;
use crate::render::display::Screen;
use crate::render::{Painter, Rgb, hex};

const INK: Rgb = hex(0x08061a);
const WHITE: Rgb = hex(0xffffff);
const YELLOW: Rgb = hex(0xffe040);
const RED: Rgb = hex(0xff3048);
const CYAN: Rgb = hex(0x40e8ff);
const GOLD: [Rgb; 3] = [hex(0xfff0a0), hex(0xe0a030), hex(0x704010)];

pub const INFO: SkinInfo = SkinInfo {
    size: (320, 240),
    screen: Screen::Crt,
    panel: PanelStyle {
        bg: hex(0x140c30),
        border: GOLD[1],
        text: WHITE,
        accent: YELLOW,
        dim: CYAN,
        text_scale_y: 1.0,
    },
};

const CELL: f32 = 10.0;
const BX: f32 = 110.0;
const BY: f32 = 30.0;

const COLORS: [Rgb; 8] = [
    hex(0x20d0ff),
    hex(0xffd020),
    hex(0xc040ff),
    hex(0x40e040),
    hex(0xff3040),
    hex(0x3060ff),
    hex(0xff8020),
    hex(0x9090a0),
];

pub fn mini_color(cell: u8) -> Rgb {
    COLORS[if cell == 8 { 7 } else { kind_of(cell) }]
}

fn blocks() -> RawImage {
    tile_strip(8, 10, |i, img, x0| {
        let base = COLORS[i];
        let light = base.mix(WHITE, 0.55);
        let dark = base.scale(0.45);
        img.rect(x0, 0, 10, 10, base);
        img.rect(x0, 0, 10, 2, light);
        img.rect(x0, 0, 2, 10, light);
        img.rect(x0, 8, 10, 2, dark);
        img.rect(x0 + 8, 0, 2, 10, dark);
        img.set(x0 + 8, 0, base);
        img.set(x0, 8, base);
        img.rect(x0 + 3, 3, 2, 2, WHITE);
        img.rect(x0 + 5, 5, 2, 2, base.mix(WHITE, 0.25));
    })
}

fn backdrop() -> RawImage {
    let mut img = RawImage::new(320, 240, None);
    for y in 0..240 {
        let t = y as f32 / 240.0;
        let c = hex(0x0a0828).mix(hex(0x3a1050), t);
        img.rect(0, y, 320, 1, c);
    }
    for i in 0..120 {
        let h = hash(i, 1, 77);
        let c = if h & 3 == 0 { CYAN } else { hex(0x8080c0) };
        img.set((h % 320) as i32, ((h >> 10) % 170) as i32, c);
    }
    let mut x = 0;
    let mut i = 0;
    while x < 320 {
        let h = hash(i, 2, 13);
        let w = 14 + (h % 18) as i32;
        let top = 160 + (h >> 6) as i32 % 50;
        img.rect(x, top, w - 2, 240 - top, hex(0x120a24));
        for wy in (top + 4..236).step_by(6) {
            for wx in (x + 2..x + w - 4).step_by(4) {
                if hash(wx, wy, 3).is_multiple_of(5) {
                    img.rect(wx, wy, 2, 2, hex(0xffc850));
                }
            }
        }
        x += w;
        i += 1;
    }
    img
}

fn bevel_box(p: &Painter, x: f32, y: f32, w: f32, h: f32) {
    p.rect(x - 4.0, y - 4.0, w + 8.0, h + 8.0, GOLD[1]);
    p.rect(x - 4.0, y - 4.0, w + 8.0, 2.0, GOLD[0]);
    p.rect(x - 4.0, y - 4.0, 2.0, h + 8.0, GOLD[0]);
    p.rect(x - 4.0, y + h + 2.0, w + 8.0, 2.0, GOLD[2]);
    p.rect(x + w + 2.0, y - 4.0, 2.0, h + 8.0, GOLD[2]);
    p.rect(x - 1.0, y - 1.0, w + 2.0, h + 2.0, GOLD[2]);
    p.rect_a(x, y, w, h, INK, 0.92);
}

/// Seven-segment style digits, the way score lamps looked on cabinets of the era.
fn seg_digits(p: &Painter, x: f32, y: f32, value: u64, digits: usize, on: Rgb) {
    const SEGS: [u8; 10] = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f];
    let text = format!("{value:0digits$}");
    let off = on.scale(0.18);
    for (i, ch) in text.chars().enumerate() {
        let bits = SEGS[ch.to_digit(10).unwrap_or(0) as usize];
        let ox = x + i as f32 * 9.0;
        let seg = |n: u8, sx: f32, sy: f32, w: f32, h: f32| {
            p.rect(
                ox + sx,
                y + sy,
                w,
                h,
                if bits & (1 << n) != 0 { on } else { off },
            );
        };
        seg(0, 1.0, 0.0, 5.0, 1.0);
        seg(1, 6.0, 1.0, 1.0, 5.0);
        seg(2, 6.0, 7.0, 1.0, 5.0);
        seg(3, 1.0, 12.0, 5.0, 1.0);
        seg(4, 0.0, 7.0, 1.0, 5.0);
        seg(5, 0.0, 1.0, 1.0, 5.0);
        seg(6, 1.0, 6.0, 5.0, 1.0);
    }
}

pub fn draw(p: &Painter, v: &View, cache: &mut SkinCache) {
    let g = v.game;
    let bg = cache.get(CabinetId::CoinOp, 1, backdrop);
    let tex = cache.get(CabinetId::CoinOp, 0, blocks);
    p.texture(&bg, 0.0, 0.0);

    if blink(p, 2.0) || v.demo {
        p.text(10.0, 3.0, "1UP", RED);
    }
    seg_digits(p, 10.0, 12.0, g.score, 7, WHITE);
    p.text_center(160.0, 3.0, "HIGH SCORE", YELLOW);
    seg_digits(p, 129.0, 12.0, v.fx.best.max(g.score), 7, YELLOW);
    p.text_right(310.0, 3.0, "ROUND", CYAN);
    seg_digits(p, 292.0, 12.0, g.level as u64 + 1, 2, CYAN);

    let logo = "COIN-OP";
    for (i, ch) in logo.chars().enumerate() {
        let c = COLORS[i % 7];
        let x = 14.0 + i as f32 * 12.0;
        let bob = if p.motion {
            ((p.time * 3.0 + i as f64 * 0.6).sin() * 1.5) as f32
        } else {
            0.0
        };
        p.glyphs(
            x + 1.0,
            42.0 + bob + 1.0,
            &ch.to_string(),
            INK,
            1.0,
            1.5,
            2.0,
        );
        p.glyphs(x, 42.0 + bob, &ch.to_string(), c, 1.0, 1.5, 2.0);
    }
    p.big_text_center(52.0, 64.0, "'89", YELLOW, 2.0);

    bevel_box(p, 12.0, 96.0, 84.0, 70.0);
    p.text(16.0, 100.0, "BONUS", YELLOW);
    for (i, line) in [
        "EMPTY ROWS",
        "X 50 X RND",
        "AT ROUND",
        "END. CLEAR",
        "IT ALL FOR",
        "2000 X RND",
    ]
    .iter()
    .enumerate()
    {
        p.text(16.0, 112.0 + i as f32 * 9.0, line, CYAN);
    }
    if blink(p, 1.0) {
        p.text_center(52.0, 182.0, "FREE PLAY", WHITE);
    }
    p.text_center(52.0, 196.0, "CREDIT 99", hex(0x8080c0));

    bevel_box(p, 228.0, 40.0, 76.0, 52.0);
    p.text(234.0, 44.0, "NEXT", YELLOW);
    if let Some(kind) = next_piece(g) {
        draw_preview(g, kind, 266.0, 72.0, CELL, |x, y| {
            tile(&tex, kind.index(), CELL, x, y)
        });
    }
    bevel_box(p, 228.0, 104.0, 76.0, 44.0);
    p.text(234.0, 108.0, "LINES", YELLOW);
    p.text_right(300.0, 120.0, &g.lines.to_string(), WHITE);
    let into_round = g.lines % 10;
    p.rect(234.0, 134.0, 64.0, 6.0, INK.mix(WHITE, 0.15));
    for i in 0..into_round {
        p.rect(
            235.0 + i as f32 * 6.4,
            135.0,
            5.0,
            4.0,
            COLORS[(i % 7) as usize],
        );
    }
    bevel_box(p, 228.0, 160.0, 76.0, 30.0);
    p.text(234.0, 164.0, "SPEED", YELLOW);
    p.text_right(300.0, 176.0, &format!("{:02}", g.level), WHITE);

    let rows = g.rules.visible_rows as f32;
    bevel_box(p, BX, BY, 100.0, rows * CELL);
    for x in 1..10 {
        p.rect_a(
            BX + x as f32 * CELL,
            BY,
            1.0,
            rows * CELL,
            hex(0x302860),
            0.5,
        );
    }
    each_cell(g, |x, y, c| {
        let k = if c == 8 { 7 } else { kind_of(c) };
        tile(&tex, k, CELL, BX + x as f32 * CELL, BY + y as f32 * CELL);
        p.piece_mark(BX + x as f32 * CELL, BY + y as f32 * CELL, CELL, k, INK);
    });
    if let Some((progress, full)) = clearing(g) {
        let step = (progress * 12.0) as usize;
        for &row in full.as_slice() {
            let vy = row as f32 - g.rules.hidden_rows as f32;
            let c = if p.flashes {
                COLORS[step % 7].mix(WHITE, 0.4)
            } else {
                WHITE
            };
            let shrink = (progress * 50.0).min(50.0);
            p.rect(BX + shrink, BY + vy * CELL, 100.0 - shrink * 2.0, CELL, c);
        }
    }
    for (x, y, k) in active_cells(g) {
        tile(
            &tex,
            k.index(),
            CELL,
            BX + x as f32 * CELL,
            BY + y as f32 * CELL,
        );
        p.piece_mark(
            BX + x as f32 * CELL,
            BY + y as f32 * CELL,
            CELL,
            k.index(),
            INK,
        );
    }

    if let Some(age) = v.fx.clear_age(g, 50)
        && v.fx.last_points > 0
    {
        let y = BY + 60.0 - age as f32 * 0.6;
        p.text_center(BX + 51.0, y + 1.0, &format!("+{}", v.fx.last_points), INK);
        p.text_center(BX + 50.0, y, &format!("+{}", v.fx.last_points), YELLOW);
    }
    if let Some(age) = v.fx.level_up_age(g, 150) {
        let y = BY + 80.0;
        p.rect_a(BX - 4.0, y - 6.0, 108.0, 32.0, INK, 0.85);
        let c = if p.flashes {
            COLORS[(age / 6) as usize % 7]
        } else {
            YELLOW
        };
        p.text_center(BX + 50.0, y, &format!("ROUND {}", g.level), c);
        p.text_center(BX + 50.0, y + 12.0, "CLEAR!", WHITE);
    }
}
