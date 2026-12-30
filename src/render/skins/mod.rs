//! One presentation per cabinet. Skins only read game state; they never change it.

mod cartridge;
mod coinop;
mod micro;
mod phosphor;
mod pixel;
mod pocket;
mod pocket_color;
mod super94;

use super::display::Screen;
use super::{ColorPipe, Painter, Rgb};
use crate::cabinets::CabinetId;
use crate::engine::board::FullRows;
use crate::engine::game::{Game, Phase};
use crate::engine::piece::Kind;
use macroquad::prelude::*;
use std::collections::HashMap;

/// Short-lived presentation state fed from game events (pop-ups, banners).
#[derive(Clone, Copy, Debug, Default)]
pub struct SkinFx {
    pub level_up_tick: Option<u64>,
    pub clear_tick: Option<u64>,
    pub clear_lines: u8,
    pub last_points: u64,
    pub best: u64,
}

impl SkinFx {
    /// Ticks since a level-up, if recent.
    pub fn level_up_age(&self, g: &Game, within: u64) -> Option<u64> {
        self.level_up_tick
            .map(|t| g.ticks.saturating_sub(t))
            .filter(|&a| a < within)
    }

    pub fn clear_age(&self, g: &Game, within: u64) -> Option<u64> {
        self.clear_tick
            .map(|t| g.ticks.saturating_sub(t))
            .filter(|&a| a < within)
    }
}

pub struct View<'a> {
    pub game: &'a Game,
    pub fx: &'a SkinFx,
    /// Attract mode: hide prompts that only make sense while playing.
    pub demo: bool,
}

/// Colours for menus drawn on top of a cabinet (pause, results, name entry).
#[derive(Clone, Copy)]
pub struct PanelStyle {
    pub bg: Rgb,
    pub border: Rgb,
    pub text: Rgb,
    pub accent: Rgb,
    pub dim: Rgb,
    /// Vertical stretch for text (the terminal uses tall characters).
    pub text_scale_y: f32,
}

pub struct SkinInfo {
    pub size: (u32, u32),
    pub screen: Screen,
    pub panel: PanelStyle,
}

pub fn info(id: CabinetId) -> SkinInfo {
    match id {
        CabinetId::Phosphor => phosphor::INFO,
        CabinetId::Micro => micro::INFO,
        CabinetId::Pixel => pixel::INFO,
        CabinetId::CoinOp => coinop::INFO,
        CabinetId::Cartridge => cartridge::INFO,
        CabinetId::Pocket => pocket::INFO,
        CabinetId::Super => super94::INFO,
        CabinetId::PocketColor => pocket_color::INFO,
    }
}

pub fn draw(id: CabinetId, p: &Painter, v: &View, cache: &mut SkinCache) {
    match id {
        CabinetId::Phosphor => phosphor::draw(p, v),
        CabinetId::Micro => micro::draw(p, v, cache),
        CabinetId::Pixel => pixel::draw(p, v, cache),
        CabinetId::CoinOp => coinop::draw(p, v, cache),
        CabinetId::Cartridge => cartridge::draw(p, v, cache),
        CabinetId::Pocket => pocket::draw(p, v, cache),
        CabinetId::Super => super94::draw(p, v, cache),
        CabinetId::PocketColor => pocket_color::draw(p, v, cache),
    }
}

/// A representative colour for a board cell, used by the library's miniature boards.
pub fn mini_color(id: CabinetId, cell: u8, level: u32) -> Rgb {
    match id {
        CabinetId::Phosphor => phosphor::mini_color(cell),
        CabinetId::Micro => micro::mini_color(cell),
        CabinetId::Pixel => pixel::mini_color(cell),
        CabinetId::CoinOp => coinop::mini_color(cell),
        CabinetId::Cartridge => cartridge::mini_color(cell, level),
        CabinetId::Pocket => pocket::mini_color(cell),
        CabinetId::Super => super94::mini_color(cell),
        CabinetId::PocketColor => pocket_color::mini_color(cell),
    }
}

/// Generated backdrops, rebuilt whenever the colour pipeline changes.
#[derive(Default)]
pub struct SkinCache {
    pipe: Option<ColorPipe>,
    textures: HashMap<(CabinetId, u32), Texture2D>,
}

impl SkinCache {
    pub fn sync(&mut self, pipe: ColorPipe) {
        if self.pipe != Some(pipe) {
            self.pipe = Some(pipe);
            self.textures.clear();
        }
    }

    /// Returns the cached texture, generating it from raw colours on first use.
    pub fn get(
        &mut self,
        id: CabinetId,
        variant: u32,
        build: impl FnOnce() -> RawImage,
    ) -> Texture2D {
        let pipe = self.pipe.expect("cache synced before use");
        self.textures
            .entry((id, variant))
            .or_insert_with(|| {
                let raw = build();
                let mut img = Image::gen_image_color(raw.w as u16, raw.h as u16, BLANK);
                for (i, px) in raw.px.iter().enumerate() {
                    let (x, y) = ((i % raw.w) as u32, (i / raw.w) as u32);
                    if let Some(c) = px {
                        img.set_pixel(x, y, pipe.color(*c, 1.0));
                    }
                }
                let tex = Texture2D::from_image(&img);
                tex.set_filter(FilterMode::Nearest);
                tex
            })
            .clone()
    }
}

/// CPU-side picture in raw (pre-theme) colours. `None` is transparent.
pub struct RawImage {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Option<Rgb>>,
}

impl RawImage {
    pub fn new(w: usize, h: usize, fill: Option<Rgb>) -> Self {
        RawImage {
            w,
            h,
            px: vec![fill; w * h],
        }
    }

    pub fn set(&mut self, x: i32, y: i32, c: Rgb) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.px[y as usize * self.w + x as usize] = Some(c);
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set(xx, yy, c);
            }
        }
    }
}

/// Deterministic hash noise for procedural art.
pub fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374_761_393)
        ^ (y as u32).wrapping_mul(668_265_263)
        ^ seed.wrapping_mul(2_654_435_761);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

/// Progress of the line-clear animation (0 to 1) and the rows being cleared.
pub fn clearing(g: &Game) -> Option<(f32, FullRows)> {
    match g.phase {
        Phase::Clearing { timer, rows } => {
            let total = g.rules.line_clear_frames.max(1) as f32;
            Some((1.0 - (timer as f32 - 1.0) / total, rows))
        }
        _ => None,
    }
}

/// Calls `f(x, visible_row, cell)` for every filled cell in the visible part of the well.
pub fn each_cell(g: &Game, mut f: impl FnMut(usize, usize, u8)) {
    let hidden = g.rules.hidden_rows;
    for vy in 0..g.rules.visible_rows {
        let row = g.board.row(vy + hidden);
        for (x, &c) in row.iter().enumerate() {
            if c != 0 {
                f(x, vy, c);
            }
        }
    }
}

/// Visible cells of the falling piece as (x, visible_row).
pub fn active_cells(g: &Game) -> impl Iterator<Item = (usize, usize, Kind)> + '_ {
    let hidden = g.rules.hidden_rows as i8;
    g.piece.into_iter().flat_map(move |p| {
        p.cells(g.rules.rotation).filter_map(move |(x, y)| {
            (y >= hidden).then_some((x as usize, (y - hidden) as usize, p.kind))
        })
    })
}

/// Preview offsets for a piece in its spawn state, with the bounding box size in cells.
pub fn preview_cells(g: &Game, kind: Kind) -> ([(i8, i8); 4], i8, i8) {
    let cells = *g.rules.rotation.cells(kind, 0);
    let min_x = cells.iter().map(|c| c.0).min().unwrap_or(0);
    let min_y = cells.iter().map(|c| c.1).min().unwrap_or(0);
    let mut out = cells;
    for c in &mut out {
        c.0 -= min_x;
        c.1 -= min_y;
    }
    let w = out.iter().map(|c| c.0).max().unwrap_or(0) + 1;
    let h = out.iter().map(|c| c.1).max().unwrap_or(0) + 1;
    (out, w, h)
}

/// Draws a piece centred in a box using a skin-specific cell painter.
pub fn draw_preview(
    g: &Game,
    kind: Kind,
    cx: f32,
    cy: f32,
    cell: f32,
    mut paint: impl FnMut(f32, f32),
) {
    let (cells, w, h) = preview_cells(g, kind);
    let ox = (cx - w as f32 * cell / 2.0).floor();
    let oy = (cy - h as f32 * cell / 2.0).floor();
    for (x, y) in cells {
        paint(ox + x as f32 * cell, oy + y as f32 * cell);
    }
}

pub fn next_piece(g: &Game) -> Option<Kind> {
    g.preview_visible().then_some(g.queue[0])
}

/// Blink helper that stays solid when flashing is disabled.
pub fn blink(p: &Painter, rate: f64) -> bool {
    !p.flashes || (p.time * rate).fract() < 0.5
}

/// Mode-dependent headline counter: lines left, time left, or lines.
pub fn goal_text(g: &Game) -> (&'static str, String) {
    if let Some(left) = g.lines_left() {
        ("LEFT", format!("{left:02}"))
    } else if let Some(s) = g.seconds_left() {
        ("TIME", super::time_text(s))
    } else {
        ("LINES", format!("{:03}", g.lines))
    }
}

pub fn kind_of(cell: u8) -> usize {
    (cell.saturating_sub(1)) as usize
}

/// Draws cell `index` of a horizontal strip of square tiles.
pub fn tile(tex: &Texture2D, index: usize, size: f32, x: f32, y: f32) {
    draw_texture_ex(
        tex,
        x,
        y,
        WHITE,
        DrawTextureParams {
            source: Some(Rect::new(index as f32 * size, 0.0, size, size)),
            ..Default::default()
        },
    );
}

/// Builds a strip of `count` square tiles of `size` pixels with `paint(index, image, x0)`.
pub fn tile_strip(
    count: usize,
    size: usize,
    mut paint: impl FnMut(usize, &mut RawImage, i32),
) -> RawImage {
    let mut img = RawImage::new(count * size, size, None);
    for i in 0..count {
        paint(i, &mut img, (i * size) as i32);
    }
    img
}
