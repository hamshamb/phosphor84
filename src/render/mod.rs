pub mod display;
pub mod font;
pub mod skins;
pub mod theme;

use macroquad::prelude::*;
use theme::{Grade, LcdTint, Theme};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Rgb(pub u8, pub u8, pub u8);

pub const fn hex(v: u32) -> Rgb {
    Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

impl Rgb {
    pub fn scale(self, k: f32) -> Rgb {
        let s = |v: u8| (v as f32 * k).clamp(0.0, 255.0) as u8;
        Rgb(s(self.0), s(self.1), s(self.2))
    }

    pub fn mix(self, other: Rgb, t: f32) -> Rgb {
        theme::mix(self, other, t)
    }
}

/// Every colour a scene draws passes through here: theme first, then the display grade.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorPipe {
    pub theme: Theme,
    pub tint: LcdTint,
    pub grade: Grade,
}

impl ColorPipe {
    pub fn rgb(&self, c: Rgb) -> Rgb {
        self.grade.apply(self.tint.apply(self.theme.apply(c)))
    }

    pub fn color(&self, c: Rgb, alpha: f32) -> Color {
        let c = self.rgb(c);
        Color::new(
            c.0 as f32 / 255.0,
            c.1 as f32 / 255.0,
            c.2 as f32 / 255.0,
            alpha,
        )
    }
}

/// Draws at logical pixel coordinates into whatever target is active.
pub struct Painter<'a> {
    pub pipe: ColorPipe,
    font: &'a Texture2D,
    pub time: f64,
    pub motion: bool,
    pub flashes: bool,
    pub patterns: bool,
}

impl<'a> Painter<'a> {
    pub fn new(pipe: ColorPipe, font: &'a Texture2D, time: f64) -> Self {
        Painter {
            pipe,
            font,
            time,
            motion: true,
            flashes: true,
            patterns: false,
        }
    }

    /// Animation clock that stands still with reduced motion.
    pub fn anim(&self) -> f64 {
        if self.motion { self.time } else { 0.0 }
    }

    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: Rgb) {
        draw_rectangle(x, y, w, h, self.pipe.color(c, 1.0));
    }

    pub fn rect_a(&self, x: f32, y: f32, w: f32, h: f32, c: Rgb, alpha: f32) {
        draw_rectangle(x, y, w, h, self.pipe.color(c, alpha));
    }

    pub fn px(&self, x: f32, y: f32, c: Rgb) {
        self.rect(x, y, 1.0, 1.0, c);
    }

    pub fn frame(&self, x: f32, y: f32, w: f32, h: f32, c: Rgb) {
        self.rect(x, y, w, 1.0, c);
        self.rect(x, y + h - 1.0, w, 1.0, c);
        self.rect(x, y + 1.0, 1.0, h - 2.0, c);
        self.rect(x + w - 1.0, y + 1.0, 1.0, h - 2.0, c);
    }

    /// A raised or sunken bevel: light on the top and left, dark on the bottom and right.
    pub fn bevel(&self, x: f32, y: f32, w: f32, h: f32, light: Rgb, dark: Rgb) {
        self.rect(x, y, w, 1.0, light);
        self.rect(x, y, 1.0, h, light);
        self.rect(x, y + h - 1.0, w, 1.0, dark);
        self.rect(x + w - 1.0, y, 1.0, h, dark);
    }

    pub fn texture(&self, tex: &Texture2D, x: f32, y: f32) {
        draw_texture(tex, x, y, WHITE);
    }

    pub fn text_width(s: &str) -> f32 {
        s.chars().count() as f32 * 8.0
    }

    #[allow(clippy::too_many_arguments)]
    pub fn glyphs(&self, x: f32, y: f32, s: &str, c: Rgb, alpha: f32, sx: f32, sy: f32) -> f32 {
        let color = self.pipe.color(c, alpha);
        let mut cx = x;
        for ch in s.chars() {
            if ch != ' ' {
                draw_texture_ex(
                    self.font,
                    cx,
                    y,
                    color,
                    DrawTextureParams {
                        source: Some(font::glyph_rect(ch)),
                        dest_size: Some(vec2(8.0 * sx, 8.0 * sy)),
                        ..Default::default()
                    },
                );
            }
            cx += 8.0 * sx;
        }
        cx - x
    }

    pub fn text(&self, x: f32, y: f32, s: &str, c: Rgb) -> f32 {
        self.glyphs(x, y, s, c, 1.0, 1.0, 1.0)
    }

    pub fn text_center(&self, cx: f32, y: f32, s: &str, c: Rgb) {
        self.text((cx - Self::text_width(s) / 2.0).round(), y, s, c);
    }

    pub fn text_right(&self, rx: f32, y: f32, s: &str, c: Rgb) {
        self.text(rx - Self::text_width(s), y, s, c);
    }

    pub fn text_shadow(&self, x: f32, y: f32, s: &str, c: Rgb, shadow: Rgb) {
        self.text(x + 1.0, y + 1.0, s, shadow);
        self.text(x, y, s, c);
    }

    pub fn big_text(&self, x: f32, y: f32, s: &str, c: Rgb, k: f32) -> f32 {
        self.glyphs(x, y, s, c, 1.0, k, k)
    }

    pub fn big_text_center(&self, cx: f32, y: f32, s: &str, c: Rgb, k: f32) {
        let w = Self::text_width(s) * k;
        self.big_text((cx - w / 2.0).round(), y, s, c, k);
    }

    /// Small marks that tell pieces apart without colour (accessibility option).
    pub fn piece_mark(&self, x: f32, y: f32, size: f32, kind: usize, c: Rgb) {
        if !self.patterns || size < 4.0 {
            return;
        }
        let u = (size / 8.0).max(1.0).floor();
        let cx = x + (size / 2.0).floor() - u;
        let cy = y + (size / 2.0).floor() - u;
        match kind {
            0 => self.rect(cx - u, cy, u * 4.0, u, c),
            1 => self.frame(cx - u, cy - u, u * 4.0, u * 4.0, c),
            2 => {
                self.rect(cx, cy - u, u * 2.0, u * 4.0, c);
                self.rect(cx - u, cy, u * 4.0, u * 2.0, c);
            }
            3 => {
                self.rect(cx + u, cy - u, u * 2.0, u * 2.0, c);
                self.rect(cx - u, cy + u, u * 2.0, u * 2.0, c);
            }
            4 => {
                self.rect(cx - u, cy - u, u * 2.0, u * 2.0, c);
                self.rect(cx + u, cy + u, u * 2.0, u * 2.0, c);
            }
            5 => self.rect(cx - u, cy - u, u * 2.0, u * 4.0, c),
            6 => self.rect(cx + u, cy - u, u * 2.0, u * 4.0, c),
            _ => self.rect(cx, cy, u * 2.0, u * 2.0, c),
        }
    }
}

/// Formats a number with leading zeros to a fixed width.
pub fn zeros(v: u64, width: usize) -> String {
    format!("{v:0width$}")
}

pub fn time_text(seconds: f64) -> String {
    let total = seconds.max(0.0);
    let m = (total / 60.0) as u32;
    let s = total - m as f64 * 60.0;
    format!("{m:02}:{s:05.2}")
}
