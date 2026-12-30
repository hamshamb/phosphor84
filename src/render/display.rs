//! Scene render target plus the optional CRT and LCD presentation. Everything here works on
//! the finished picture, so no effect can reach the simulation.

use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fx {
    pub integer_scale: bool,
    /// Picture size: 0 fills the window, each level up is smaller.
    pub zoom: usize,
    pub smooth: bool,
    pub crt: bool,
    pub scanlines: bool,
    pub scanline_strength: f32,
    pub glow: bool,
    pub glow_strength: f32,
    pub curvature: bool,
    pub curvature_amount: f32,
    pub mask: bool,
    pub vignette: bool,
    pub bleed: bool,
    pub persistence: f32,
    pub noise: bool,
    pub noise_amount: f32,
    pub imperfections: bool,
    pub lcd: bool,
    pub lcd_grid: bool,
    pub lcd_ghosting: f32,
    pub lcd_backlight: bool,
    /// False when flicker-prone effects (noise, imperfections) are disabled for accessibility.
    pub flicker: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Crt,
    Lcd,
}

pub fn camera_for(w: f32, h: f32, target: Option<&RenderTarget>) -> Camera2D {
    Camera2D {
        target: vec2(w / 2.0, h / 2.0),
        zoom: vec2(2.0 / w, 2.0 / h),
        render_target: target.cloned(),
        ..Default::default()
    }
}

fn new_target(w: u32, h: u32) -> RenderTarget {
    let rt = render_target(w, h);
    rt.texture.set_filter(FilterMode::Nearest);
    rt
}

pub struct Display {
    size: (u32, u32),
    scene: RenderTarget,
    persist: RenderTarget,
    persist_fresh: bool,
    glow: RenderTarget,
    scan: Option<(Texture2D, u32, u32, u32)>,
    mask: Option<(Texture2D, u32)>,
    vignette: Texture2D,
    noise: Texture2D,
    dest: Rect,
    seed: u32,
    mesh: Mesh,
    /// Blends colour like the default but keeps the target opaque, for the ghosting buffer.
    opaque_blend: Option<Material>,
}

impl Default for Display {
    fn default() -> Self {
        Self::new()
    }
}

impl Display {
    pub fn new() -> Self {
        let (w, h) = (640, 360);
        Display {
            size: (w, h),
            scene: new_target(w, h),
            persist: new_target(w, h),
            persist_fresh: true,
            glow: new_glow(w, h),
            scan: None,
            mask: None,
            vignette: vignette_texture(),
            noise: noise_texture(),
            dest: Rect::new(0.0, 0.0, w as f32, h as f32),
            seed: 1,
            mesh: warp_mesh(),
            opaque_blend: opaque_blend(),
        }
    }

    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// Starts drawing a scene of the given logical size.
    pub fn begin(&mut self, w: u32, h: u32) {
        if self.size != (w, h) {
            self.size = (w, h);
            self.scene = new_target(w, h);
            self.persist = new_target(w, h);
            self.glow = new_glow(w, h);
            self.persist_fresh = true;
            self.scan = None;
        }
        set_camera(&camera_for(w as f32, h as f32, Some(&self.scene)));
        clear_background(BLACK);
    }

    /// Forget the previous frame so ghosting does not bleed across a scene change.
    pub fn reset_persistence(&mut self) {
        self.persist_fresh = true;
    }

    /// The picture's rectangle on screen, in physical pixels.
    pub fn dest(&self) -> Rect {
        self.dest
    }

    /// Maps a physical screen position to logical scene coordinates.
    pub fn to_logical(&self, x: f32, y: f32) -> Option<Vec2> {
        let d = self.dest;
        let lx = (x - d.x) / d.w * self.size.0 as f32;
        let ly = (y - d.y) / d.h * self.size.1 as f32;
        (lx >= 0.0 && ly >= 0.0 && lx < self.size.0 as f32 && ly < self.size.1 as f32)
            .then(|| vec2(lx, ly))
    }

    fn layout(&mut self, fx: &Fx, pw: f32, ph: f32) {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let fit = (pw / w).min(ph / h);
        let scale = if fx.integer_scale && fit >= 1.0 {
            whole_scale(fit, fx.zoom)
        } else {
            fit * ZOOM[fx.zoom.min(ZOOM.len() - 1)]
        };
        let (dw, dh) = ((w * scale).round(), (h * scale).round());
        self.dest = Rect::new(((pw - dw) / 2.0).floor(), ((ph - dh) / 2.0).floor(), dw, dh);
    }

    pub fn present(&mut self, fx: &Fx, screen: Screen, dt: f32, time: f64) {
        let (pw, ph) = physical_screen();
        self.layout(fx, pw, ph);
        let crt = screen == Screen::Crt && fx.crt;
        let lcd = screen == Screen::Lcd && fx.lcd;
        let ghost = if crt {
            fx.persistence
        } else if lcd {
            fx.lcd_ghosting
        } else {
            0.0
        };
        let source = if ghost > 0.01 {
            self.accumulate(ghost, dt)
        } else {
            self.scene.texture.clone()
        };
        self.persist_fresh |= ghost <= 0.01;
        let glow = (crt && fx.glow) || (lcd && fx.lcd_backlight);
        if glow {
            self.blur(&source);
        }

        set_camera(&camera_for(pw, ph, None));
        clear_background(Color::from_rgba(0, 0, 0, 255));
        let filter = if fx.smooth {
            FilterMode::Linear
        } else {
            FilterMode::Nearest
        };
        source.set_filter(filter);
        let curve = if crt && fx.curvature {
            fx.curvature_amount.clamp(0.0, 1.0) * 0.12
        } else {
            0.0
        };
        let d = self.dest;
        let warp = Warp { dest: d, curve };

        warp.draw(&mut self.mesh, &source, WHITE);
        if crt && fx.bleed {
            let shift = (d.w / self.size.0 as f32 * 0.5).max(1.0);
            Warp {
                dest: Rect::new(d.x + shift, d.y, d.w, d.h),
                curve,
            }
            .draw(&mut self.mesh, &source, Color::new(1.0, 0.55, 0.5, 0.22));
        }
        if crt && fx.imperfections && fx.flicker {
            self.signal_band(&source, time);
        }
        if glow {
            self.glow.texture.set_filter(FilterMode::Linear);
            let strength = if crt { fx.glow_strength } else { 0.35 };
            warp.draw(
                &mut self.mesh,
                &self.glow.texture,
                Color::new(1.0, 1.0, 1.0, 0.45 * strength.clamp(0.0, 1.0)),
            );
        }
        if crt && fx.scanlines {
            let tex = self.scanlines(d.h as u32, fx.scanline_strength);
            warp.draw(&mut self.mesh, &tex, WHITE);
        }
        if crt && fx.mask {
            let tex = self.mask_texture(d.w as u32);
            draw_texture_ex(
                &tex,
                d.x,
                d.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(d.w, d.h)),
                    ..Default::default()
                },
            );
        }
        if crt && fx.noise && fx.flicker {
            self.draw_noise(d, fx.noise_amount);
        }
        if crt && (fx.vignette || curve > 0.0) {
            self.vignette.set_filter(FilterMode::Linear);
            let a = if fx.vignette { 0.85 } else { 0.4 };
            warp.draw(&mut self.mesh, &self.vignette, Color::new(1.0, 1.0, 1.0, a));
        }
        if lcd {
            self.lcd_overlay(fx, d);
        }
    }

    fn accumulate(&mut self, ghost: f32, dt: f32) -> Texture2D {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        set_camera(&camera_for(w, h, Some(&self.persist)));
        let keep = ghost.clamp(0.0, 0.95).powf(dt.max(0.0) * 60.0);
        let alpha = if self.persist_fresh { 1.0 } else { 1.0 - keep };
        self.persist_fresh = false;
        self.scene.texture.set_filter(FilterMode::Nearest);
        // With the default blend the buffer's alpha would settle at `alpha`, the picture
        // would then be drawn part transparent over black, and the higher the frame rate the
        // darker it would get.
        if let Some(m) = &self.opaque_blend {
            gl_use_material(m);
        }
        draw_texture(
            &self.scene.texture,
            0.0,
            0.0,
            Color::new(1.0, 1.0, 1.0, alpha),
        );
        gl_use_default_material();
        self.persist.texture.clone()
    }

    fn blur(&mut self, source: &Texture2D) {
        let (gw, gh) = (self.glow.texture.width(), self.glow.texture.height());
        set_camera(&camera_for(gw, gh, Some(&self.glow)));
        clear_background(BLACK);
        source.set_filter(FilterMode::Linear);
        let taps = [
            (0.0, 0.0),
            (-1.5, 0.0),
            (1.5, 0.0),
            (0.0, -1.5),
            (0.0, 1.5),
            (-1.0, -1.0),
            (1.0, 1.0),
        ];
        for (i, (ox, oy)) in taps.iter().enumerate() {
            let a = 1.0 / (i as f32 + 1.0);
            draw_texture_ex(
                source,
                *ox,
                *oy,
                Color::new(1.0, 1.0, 1.0, a),
                DrawTextureParams {
                    dest_size: Some(vec2(gw, gh)),
                    ..Default::default()
                },
            );
        }
    }

    fn signal_band(&mut self, source: &Texture2D, time: f64) {
        let cycle = (time * 0.37).fract();
        if cycle > 0.06 {
            return;
        }
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let row = ((time * 13.0).fract() as f32 * h).floor();
        let band = (h / 40.0).max(2.0);
        let d = self.dest;
        let k = d.h / h;
        draw_texture_ex(
            source,
            d.x + k * 0.75,
            d.y + row * k,
            Color::new(1.0, 1.0, 1.0, 0.6),
            DrawTextureParams {
                source: Some(Rect::new(0.0, row, w, band)),
                dest_size: Some(vec2(d.w, band * k)),
                ..Default::default()
            },
        );
    }

    fn scanlines(&mut self, height: u32, strength: f32) -> Texture2D {
        let rows = self.size.1;
        let level = (strength.clamp(0.0, 1.0) * 100.0) as u32;
        if let Some((tex, h, r, l)) = &self.scan
            && *h == height
            && *r == rows
            && *l == level
        {
            return tex.clone();
        }
        let mut img =
            Image::gen_image_color(1, height.max(1) as u16, Color::new(0.0, 0.0, 0.0, 0.0));
        let per_row = height as f32 / rows as f32;
        for y in 0..height {
            let phase = (y as f32 % per_row) / per_row;
            let dark = if per_row < 2.0 {
                if y % 2 == 1 { 0.5 } else { 0.0 }
            } else {
                ((phase - 0.45).max(0.0) / 0.55).powf(1.2)
            };
            img.set_pixel(
                0,
                y,
                Color::new(0.0, 0.0, 0.0, dark * strength.clamp(0.0, 1.0) * 0.85),
            );
        }
        let tex = Texture2D::from_image(&img);
        tex.set_filter(FilterMode::Nearest);
        self.scan = Some((tex.clone(), height, rows, level));
        tex
    }

    fn mask_texture(&mut self, width: u32) -> Texture2D {
        if let Some((tex, w)) = &self.mask
            && *w == width
        {
            return tex.clone();
        }
        let mut img =
            Image::gen_image_color(width.max(1) as u16, 1, Color::new(0.0, 0.0, 0.0, 0.0));
        for x in 0..width {
            let c = match x % 3 {
                0 => Color::new(1.0, 0.25, 0.25, 0.07),
                1 => Color::new(0.25, 1.0, 0.25, 0.05),
                _ => Color::new(0.0, 0.0, 0.0, 0.16),
            };
            img.set_pixel(x, 0, c);
        }
        let tex = Texture2D::from_image(&img);
        tex.set_filter(FilterMode::Nearest);
        self.mask = Some((tex.clone(), width));
        tex
    }

    fn draw_noise(&mut self, d: Rect, amount: f32) {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        let ox = (self.seed >> 8) % 128;
        let oy = (self.seed >> 16) % 128;
        let cell = (d.h / self.size.1 as f32).max(1.0);
        let (tw, th) = (d.w / cell, d.h / cell);
        self.noise.set_filter(FilterMode::Nearest);
        draw_texture_ex(
            &self.noise,
            d.x,
            d.y,
            Color::new(1.0, 1.0, 1.0, amount.clamp(0.0, 1.0) * 0.18),
            DrawTextureParams {
                source: Some(Rect::new(
                    ox as f32,
                    oy as f32,
                    tw.min(256.0),
                    th.min(256.0),
                )),
                dest_size: Some(vec2(d.w, d.h)),
                ..Default::default()
            },
        );
    }

    fn lcd_overlay(&self, fx: &Fx, d: Rect) {
        let k = d.w / self.size.0 as f32;
        if !fx.lcd_backlight {
            draw_rectangle(d.x, d.y, d.w, d.h, Color::new(0.55, 0.6, 0.45, 0.06));
        }
        if fx.lcd_grid && k >= 3.0 {
            let line = (k / 6.0).floor().max(1.0);
            let c = Color::new(0.0, 0.0, 0.0, if fx.lcd_backlight { 0.12 } else { 0.18 });
            for x in 1..self.size.0 {
                draw_rectangle((d.x + x as f32 * k).floor(), d.y, line, d.h, c);
            }
            for y in 1..self.size.1 {
                draw_rectangle(d.x, (d.y + y as f32 * k).floor(), d.w, line, c);
            }
        }
    }
}

/// Share of the window each picture size aims for.
const ZOOM: [f32; 4] = [1.0, 0.85, 0.7, 0.55];

/// Whole-number scale for a size level. Each smaller size is at least one step below the
/// one before while that stays at 1x or more, so every setting visibly changes the picture.
pub fn whole_scale(fit: f32, level: usize) -> f32 {
    let mut scale = fit.floor().max(1.0);
    for share in &ZOOM[1..=level.min(ZOOM.len() - 1)] {
        scale = (scale - 1.0).min((fit * share).round()).max(1.0);
    }
    scale
}

fn opaque_blend() -> Option<Material> {
    use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, PipelineParams};
    const VERTEX: &str = "#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    color = color0 / 255.0;
    uv = texcoord;
}";
    const FRAGMENT: &str = "#version 100
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
void main() {
    gl_FragColor = color * texture2D(Texture, uv);
}";
    let params = MaterialParams {
        pipeline_params: PipelineParams {
            color_blend: Some(BlendState::new(
                Equation::Add,
                BlendFactor::Value(BlendValue::SourceAlpha),
                BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
            )),
            alpha_blend: Some(BlendState::new(
                Equation::Add,
                BlendFactor::One,
                BlendFactor::One,
            )),
            ..Default::default()
        },
        ..Default::default()
    };
    let source = ShaderSource::Glsl {
        vertex: VERTEX,
        fragment: FRAGMENT,
    };
    load_material(source, params).ok()
}

fn new_glow(w: u32, h: u32) -> RenderTarget {
    let rt = render_target((w / 2).max(1), (h / 2).max(1));
    rt.texture.set_filter(FilterMode::Linear);
    rt
}

pub fn physical_screen() -> (f32, f32) {
    let k = screen_dpi_scale();
    ((screen_width() * k).round(), (screen_height() * k).round())
}

fn vignette_texture() -> Texture2D {
    let n = 64u16;
    let mut img = Image::gen_image_color(n, n, Color::new(0.0, 0.0, 0.0, 0.0));
    for y in 0..n as u32 {
        for x in 0..n as u32 {
            let dx = (x as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let dy = (y as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let r = (dx * dx * 0.8 + dy * dy).sqrt();
            let a = ((r - 0.7) / 0.7).clamp(0.0, 1.0).powf(1.6) * 0.8;
            img.set_pixel(x, y, Color::new(0.0, 0.0, 0.0, a));
        }
    }
    Texture2D::from_image(&img)
}

fn noise_texture() -> Texture2D {
    let n = 384u16;
    let mut img = Image::gen_image_color(n, n, Color::new(0.0, 0.0, 0.0, 0.0));
    let mut s: u32 = 0x1234_5678;
    for y in 0..n as u32 {
        for x in 0..n as u32 {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            let v = (s & 0xff) as f32 / 255.0;
            img.set_pixel(x, y, Color::new(v, v, v, (s >> 8 & 0xff) as f32 / 255.0));
        }
    }
    Texture2D::from_image(&img)
}

/// Draws a texture onto the destination rectangle, bent like a curved tube when `curve` > 0.
struct Warp {
    dest: Rect,
    curve: f32,
}

const NX: usize = 32;
const NY: usize = 24;

fn warp_mesh() -> Mesh {
    let blank = Vertex {
        position: Vec3::ZERO,
        uv: Vec2::ZERO,
        color: [255; 4],
        normal: Vec4::ZERO,
    };
    let mut indices = Vec::with_capacity(NX * NY * 6);
    for j in 0..NY {
        for i in 0..NX {
            let a = (j * (NX + 1) + i) as u16;
            let c = a + (NX + 1) as u16;
            indices.extend_from_slice(&[a, a + 1, c, a + 1, c + 1, c]);
        }
    }
    Mesh {
        vertices: vec![blank; (NX + 1) * (NY + 1)],
        indices,
        texture: None,
    }
}

impl Warp {
    fn draw(&self, mesh: &mut Mesh, tex: &Texture2D, color: Color) {
        let d = self.dest;
        if self.curve <= 0.0 {
            draw_texture_ex(
                tex,
                d.x,
                d.y,
                color,
                DrawTextureParams {
                    dest_size: Some(vec2(d.w, d.h)),
                    ..Default::default()
                },
            );
            return;
        }
        let col: [u8; 4] = color.into();
        for j in 0..=NY {
            for i in 0..=NX {
                let (u, v) = (i as f32 / NX as f32, j as f32 / NY as f32);
                let (cx, cy) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
                let k = 1.0 - self.curve * (cx * cx + cy * cy);
                let vert = &mut mesh.vertices[j * (NX + 1) + i];
                vert.position = vec3(
                    d.x + (cx * k + 1.0) * 0.5 * d.w,
                    d.y + (cy * k + 1.0) * 0.5 * d.h,
                    0.0,
                );
                vert.uv = vec2(u, v);
                vert.color = col;
            }
        }
        mesh.texture = Some(tex.clone());
        draw_mesh(mesh);
    }
}
