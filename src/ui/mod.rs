//! The collection shell: menus, library, scores, settings. Drawn at 640x360, which scales by
//! a whole number to 720p, 1080p, 1440p and 4K.

pub mod controls;
pub mod library;
pub mod menu;
pub mod modlist;
pub mod play;
pub mod scores;
pub mod settings;
pub mod setup;
pub mod watch;

use crate::engine::piece::Kind;
use crate::render::{Painter, Rgb, hex};
use macroquad::prelude::*;

pub const W: f32 = 640.0;
pub const H: f32 = 360.0;

pub const BG: Rgb = hex(0x0a0c12);
pub const PANEL: Rgb = hex(0x131824);
pub const LINE: Rgb = hex(0x2a3346);
pub const TEXT: Rgb = hex(0xe8e0c8);
pub const DIM: Rgb = hex(0x7c8496);
pub const GREEN: Rgb = hex(0x39ff7a);
pub const AMBER: Rgb = hex(0xffb000);
pub const RED: Rgb = hex(0xff5a4a);

/// Pointer state in shell coordinates.
#[derive(Clone, Copy, Default)]
pub struct Mouse {
    pub pos: Option<Vec2>,
    pub moved: bool,
    pub clicked: bool,
    pub right_clicked: bool,
    pub wheel: f32,
}

impl Mouse {
    pub fn over(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        self.pos
            .is_some_and(|p| p.x >= x && p.x < x + w && p.y >= y && p.y < y + h)
    }
}

/// Dark backdrop with slowly falling piece outlines.
pub fn background(p: &Painter) {
    p.rect(0.0, 0.0, W, H, BG);
    for y in (6..360).step_by(12) {
        for x in (6..640).step_by(12) {
            p.px(x as f32, y as f32, hex(0x161b28));
        }
    }
    let t = p.anim() as f32;
    for i in 0..9 {
        let kind = Kind::from_index(i);
        let speed = 6.0 + (i * 7 % 5) as f32 * 3.0;
        let x = 20.0 + (i as f32 * 71.0) % 600.0;
        let y = (t * speed + i as f32 * 97.0) % (H + 80.0) - 60.0;
        let cells = crate::engine::piece::BOX_CENTRE.cells(kind, (i % 4) as u8);
        for &(cx, cy) in cells {
            p.frame(
                x + cx as f32 * 12.0,
                y + cy as f32 * 12.0,
                12.0,
                12.0,
                hex(0x1a2234),
            );
        }
    }
}

pub fn logo(p: &Painter, cx: f32, y: f32, k: f32) {
    let title = "PHOSPHOR '84";
    let w = Painter::text_width(title) * k;
    let x = (cx - w / 2.0).round();
    p.glyphs(x + k, y + k, title, hex(0x0c3a1c), 1.0, k, k);
    p.glyphs(x - 1.0, y, title, hex(0x1d8a43), 0.5, k, k);
    p.glyphs(x, y, title, GREEN, 1.0, k, k);
    let mut row = y + 1.0;
    while row < y + 8.0 * k {
        p.rect_a(x - 2.0, row, w + 4.0, 1.0, BG, 0.35);
        row += 3.0;
    }
    p.rect(x, y + 8.0 * k + 3.0, w, 2.0, AMBER);
}

pub fn header(p: &Painter, title: &str, right: &str) {
    p.rect(0.0, 0.0, W, 26.0, PANEL);
    p.rect(0.0, 26.0, W, 1.0, LINE);
    p.text(14.0, 6.0, "PHOSPHOR '84", GREEN);
    p.rect(118.0, 6.0, 1.0, 14.0, LINE);
    p.big_text(128.0, 5.0, title, TEXT, 2.0);
    p.text_right(W - 14.0, 10.0, right, DIM);
}

pub fn footer(p: &Painter, hints: &str) {
    p.rect(0.0, H - 18.0, W, 18.0, PANEL);
    p.rect(0.0, H - 18.0, W, 1.0, LINE);
    p.text(14.0, H - 13.0, hints, DIM);
}

pub fn panel(p: &Painter, x: f32, y: f32, w: f32, h: f32) {
    p.rect(x, y, w, h, PANEL);
    p.frame(x, y, w, h, LINE);
}

pub fn panel_focus(p: &Painter, x: f32, y: f32, w: f32, h: f32) {
    p.rect(x, y, w, h, PANEL);
    p.frame(x, y, w, h, AMBER);
    p.frame(x - 1.0, y - 1.0, w + 2.0, h + 2.0, hex(0x5a4000));
}

/// Draws a scene picture into a box: whole-number scale when it fits, otherwise a smooth
/// shrink. Returns the rectangle used.
pub fn picture(tex: &Texture2D, x: f32, y: f32, w: f32, h: f32) -> Rect {
    let (tw, th) = (tex.width(), tex.height());
    let fit = (w / tw).min(h / th);
    let scale = if fit >= 1.0 { fit.floor() } else { fit };
    tex.set_filter(if scale >= 1.0 {
        FilterMode::Nearest
    } else {
        FilterMode::Linear
    });
    let (dw, dh) = ((tw * scale).round(), (th * scale).round());
    let r = Rect::new(
        (x + (w - dw) / 2.0).round(),
        (y + (h - dh) / 2.0).round(),
        dw,
        dh,
    );
    draw_texture_ex(
        tex,
        r.x,
        r.y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(r.w, r.h)),
            ..Default::default()
        },
    );
    r
}

/// One row of a vertical menu: label left, optional value right. Returns true if hovered.
#[allow(clippy::too_many_arguments)]
pub fn menu_row(
    p: &Painter,
    x: f32,
    y: f32,
    w: f32,
    label: &str,
    value: &str,
    selected: bool,
    enabled: bool,
) {
    let h = 16.0;
    if selected {
        p.rect(x, y - 4.0, w, h, hex(0x1d2333));
        p.rect(x, y - 4.0, 2.0, h, AMBER);
        p.text(
            x + 6.0,
            y,
            &crate::render::font::ARROW_RIGHT.to_string(),
            AMBER,
        );
    }
    let c = if !enabled {
        hex(0x454b5a)
    } else if selected {
        TEXT
    } else {
        DIM
    };
    p.text(x + 18.0, y, label, c);
    if !value.is_empty() {
        let vc = if !enabled {
            hex(0x454b5a)
        } else if selected {
            AMBER
        } else {
            TEXT
        };
        let shown = if selected && enabled {
            format!(
                "{} {value} {}",
                crate::render::font::ARROW_LEFT,
                crate::render::font::ARROW_RIGHT
            )
        } else {
            value.to_string()
        };
        p.text_right(x + w - 8.0, y, &shown, vc);
    }
}

pub fn slider(v: f32) -> String {
    let filled = (v.clamp(0.0, 1.0) * 10.0).round() as usize;
    format!(
        "{}{} {:3}%",
        "|".repeat(filled),
        ".".repeat(10 - filled),
        (v * 100.0).round() as i32
    )
}

pub fn on_off(v: bool) -> &'static str {
    if v { "ON" } else { "OFF" }
}

/// A yes/no confirmation box.
pub fn confirm_box(p: &Painter, question: &str) {
    let w = Painter::text_width(question).max(200.0) + 40.0;
    let x = ((W - w) / 2.0).round();
    p.rect_a(0.0, 0.0, W, H, BG, 0.7);
    panel_focus(p, x, 140.0, w, 70.0);
    p.text_center(W / 2.0, 156.0, question, TEXT);
    p.text_center(W / 2.0, 184.0, "ENTER  CONFIRM     ESC  CANCEL", AMBER);
}

/// Scroll offset that keeps `sel` visible in a window of `rows`.
pub fn scroll_to(sel: usize, scroll: usize, rows: usize) -> usize {
    if sel < scroll {
        sel
    } else if sel >= scroll + rows {
        sel + 1 - rows
    } else {
        scroll
    }
}

/// Splits `text` into lines of at most `max` characters, breaking at spaces.
pub fn wrap(text: &str, max: usize) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut rest = text.trim();
    while rest.len() > max {
        let cut = rest[..=max].rfind(' ').unwrap_or(max);
        lines.push(rest[..cut].trim_end());
        rest = rest[cut..].trim_start();
    }
    if !rest.is_empty() {
        lines.push(rest);
    }
    lines
}

/// Centred text squeezed horizontally when it would be wider than `max_w`.
pub fn fit_text_center(p: &Painter, cx: f32, y: f32, s: &str, max_w: f32, c: Rgb) {
    let w = Painter::text_width(s);
    let k = (max_w / w).min(1.0);
    p.glyphs(cx - w * k / 2.0, y, s, c, 1.0, k, 1.0);
}
