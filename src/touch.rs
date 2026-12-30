//! On-screen gamepad and touch taps for menus.
//!
//! Every contact belongs to the control it first landed on for as long as the finger stays
//! down, so a thumb that drifts off the D-pad keeps steering and a roll from B to A works.
//! Buttons act the moment a finger lands, and a tap that starts and ends between two frames
//! still counts as a press.

use crate::platform::{Phase, TouchEvent};
use macroquad::math::Rect;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TouchPad {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub a: bool,
    pub b: bool,
    pub drop: bool,
    pub pause: bool,
    pub back: bool,
}

impl TouchPad {
    fn or(&mut self, o: TouchPad) {
        self.left |= o.left;
        self.right |= o.right;
        self.up |= o.up;
        self.down |= o.down;
        self.a |= o.a;
        self.b |= o.b;
        self.drop |= o.drop;
        self.pause |= o.pause;
        self.back |= o.back;
    }
}

/// Touches outside the controls, reported like a mouse in window pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pointer {
    pub pos: Option<(f32, f32)>,
    pub moved: bool,
    pub clicked: bool,
    pub right_clicked: bool,
    pub wheel: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circle {
    pub x: f32,
    pub y: f32,
    pub r: f32,
}

impl Circle {
    fn dist(&self, x: f32, y: f32) -> f32 {
        (x - self.x).hypot(y - self.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    None,
    Left,
    Right,
    Up,
    Down,
}

/// Button order in `Layout::buttons`.
pub const A: usize = 0;
pub const B: usize = 1;
pub const DROP: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub dpad: Circle,
    pub buttons: [Circle; 3],
    pub pause: Rect,
    pub back: Rect,
    /// Shorter side of the window, the yardstick for distances.
    pub base: f32,
}

/// Contacts within this many radii of a control's centre belong to it.
const DPAD_REACH: f32 = 1.3;
const BUTTON_REACH: f32 = 1.45;
/// Inner part of the D-pad that gives no direction.
const DEAD: f32 = 0.2;
/// Degrees the current direction's sector grows by, so a thumb on a boundary does not flicker.
const HYSTERESIS: f32 = 10.0;
/// Seconds a still finger is held for a right click.
pub const LONG_PRESS: f64 = 0.5;

impl Layout {
    /// `size` scales the controls; `swap` puts the D-pad on the right.
    pub fn new(w: f32, h: f32, size: f32, swap: bool) -> Layout {
        let base = w.min(h).max(1.0);
        let m = base * 0.04;
        let r = base * 0.16 * size;
        let cy = h - m - r;
        let (dx, bx, s) = if swap {
            (w - m - r, m + r, -1.0)
        } else {
            (m + r, w - m - r, 1.0)
        };
        let rb = r * 0.4;
        let corner = base * 0.075 * size.sqrt();
        Layout {
            dpad: Circle { x: dx, y: cy, r },
            buttons: [
                Circle {
                    x: bx + s * 0.48 * r,
                    y: cy - 0.3 * r,
                    r: rb,
                },
                Circle {
                    x: bx - s * 0.48 * r,
                    y: cy + 0.38 * r,
                    r: rb,
                },
                Circle {
                    x: bx - s * 0.42 * r,
                    y: cy - 0.8 * r,
                    r: rb * 0.82,
                },
            ],
            pause: Rect::new(w - m * 0.5 - corner, m * 0.5, corner, corner),
            back: Rect::new(m * 0.5, m * 0.5, corner * 1.6, corner),
            base,
        }
    }
}

fn grow(r: Rect, by: f32) -> Rect {
    Rect::new(r.x - by, r.y - by, r.w + 2.0 * by, r.h + 2.0 * by)
}

fn in_sector(dir: Dir, a: f32, pad: f32) -> bool {
    match dir {
        Dir::Right => (-55.0 - pad..=45.0 + pad).contains(&a),
        Dir::Down => (45.0 - pad..=135.0 + pad).contains(&a),
        Dir::Left => a >= 135.0 - pad || a <= -125.0 + pad,
        Dir::Up => (-125.0 - pad..=-55.0 + pad).contains(&a),
        Dir::None => false,
    }
}

/// Four-way direction for a thumb at (`dx`, `dy`) from the D-pad centre. Sideways sectors
/// are wider than down so moving a piece rarely soft drops it by accident.
pub fn direction(dx: f32, dy: f32, r: f32, prev: Dir) -> Dir {
    if dx.hypot(dy) < r * DEAD {
        return Dir::None;
    }
    let a = dy.atan2(dx).to_degrees();
    if in_sector(prev, a, HYSTERESIS) {
        return prev;
    }
    [Dir::Right, Dir::Down, Dir::Left, Dir::Up]
        .into_iter()
        .find(|&d| in_sector(d, a, 0.0))
        .unwrap_or(Dir::None)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Role {
    Dpad(Dir),
    Button(usize),
    Pause,
    Back,
    Pointer,
}

#[derive(Clone, Copy, Debug)]
struct Contact {
    id: u32,
    role: Role,
    x: f32,
    y: f32,
    sx: f32,
    sy: f32,
    since: f64,
    far: bool,
    long: bool,
    wheel_y: f32,
}

/// What is on screen this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Visible {
    pub pad: bool,
    pub drop: bool,
    pub back: bool,
}

#[derive(Default)]
pub struct Touch {
    contacts: Vec<Contact>,
    /// Buttons held now, plus any pressed and released since the last frame.
    pub pad: TouchPad,
    /// Buttons held now, for drawing.
    pub held: TouchPad,
    pub pointer: Pointer,
    /// A finger touched the screen during the last update.
    pub touched: bool,
}

impl Touch {
    pub fn update(&mut self, events: &[TouchEvent], layout: &Layout, vis: Visible, now: f64) {
        let mut tapped = TouchPad::default();
        self.pointer = Pointer::default();
        self.touched = false;
        for e in events {
            match e.phase {
                Phase::Down => {
                    self.touched = true;
                    self.contacts.retain(|c| c.id != e.id);
                    if self.contacts.len() >= 10 {
                        continue;
                    }
                    let role = claim(layout, vis, e.x, e.y);
                    let c = Contact {
                        id: e.id,
                        role,
                        x: e.x,
                        y: e.y,
                        sx: e.x,
                        sy: e.y,
                        since: now,
                        far: false,
                        long: false,
                        wheel_y: e.y,
                    };
                    tapped.or(bits(c.role));
                    if role == Role::Pointer {
                        self.pointer.pos = Some((e.x, e.y));
                        self.pointer.moved = true;
                    }
                    self.contacts.push(c);
                }
                Phase::Move => {
                    let Some(c) = self.contacts.iter_mut().find(|c| c.id == e.id) else {
                        continue;
                    };
                    c.x = e.x;
                    c.y = e.y;
                    c.role = steer(layout, vis, c.role, e.x, e.y);
                    tapped.or(bits(c.role));
                    if c.role == Role::Pointer {
                        let slop = layout.base * 0.03;
                        c.far |= (c.x - c.sx).hypot(c.y - c.sy) > slop;
                        if c.far {
                            let step = layout.base * 0.06;
                            while c.y - c.wheel_y >= step {
                                self.pointer.wheel += 1.0;
                                c.wheel_y += step;
                            }
                            while c.y - c.wheel_y <= -step {
                                self.pointer.wheel -= 1.0;
                                c.wheel_y -= step;
                            }
                        }
                        self.pointer.pos = Some((c.x, c.y));
                        self.pointer.moved = true;
                    }
                }
                Phase::Up => {
                    let Some(i) = self.contacts.iter().position(|c| c.id == e.id) else {
                        continue;
                    };
                    let c = self.contacts.remove(i);
                    if c.role == Role::Pointer && !c.far && !c.long {
                        // A cancelled contact has no position; use the last one.
                        let (x, y) = if e.x.is_finite() {
                            (e.x, e.y)
                        } else {
                            (c.x, c.y)
                        };
                        self.pointer.pos = Some((x, y));
                        self.pointer.moved = true;
                        self.pointer.clicked = true;
                    }
                }
            }
        }
        for c in &mut self.contacts {
            if c.role == Role::Pointer && !c.far && !c.long && now - c.since >= LONG_PRESS {
                c.long = true;
                self.pointer.pos = Some((c.x, c.y));
                self.pointer.right_clicked = true;
            }
        }
        self.held = TouchPad::default();
        for c in &self.contacts {
            self.held.or(bits(c.role));
        }
        self.pad = self.held;
        self.pad.or(tapped);
    }

    /// Forget every finger, for example when the window loses focus.
    pub fn reset(&mut self) {
        self.contacts.clear();
        self.pad = TouchPad::default();
        self.held = TouchPad::default();
        self.pointer = Pointer::default();
    }

    /// Where the thumb on the D-pad is, for drawing.
    pub fn dpad_thumb(&self) -> Option<(f32, f32)> {
        self.contacts
            .iter()
            .find(|c| matches!(c.role, Role::Dpad(_)))
            .map(|c| (c.x, c.y))
    }
}

fn claim(l: &Layout, vis: Visible, x: f32, y: f32) -> Role {
    let slack = l.base * 0.015;
    if vis.pad && grow(l.pause, slack).contains((x, y).into()) {
        return Role::Pause;
    }
    if vis.back && grow(l.back, slack).contains((x, y).into()) {
        return Role::Back;
    }
    if !vis.pad {
        return Role::Pointer;
    }
    if l.dpad.dist(x, y) <= l.dpad.r * DPAD_REACH {
        let d = direction(x - l.dpad.x, y - l.dpad.y, l.dpad.r, Dir::None);
        return Role::Dpad(d);
    }
    match nearest(l, vis, x, y) {
        Some((i, n)) if n <= BUTTON_REACH => Role::Button(i),
        _ => Role::Pointer,
    }
}

fn steer(l: &Layout, vis: Visible, role: Role, x: f32, y: f32) -> Role {
    match role {
        Role::Dpad(prev) => Role::Dpad(direction(x - l.dpad.x, y - l.dpad.y, l.dpad.r, prev)),
        Role::Button(cur) => {
            let here = l.buttons[cur].dist(x, y) / l.buttons[cur].r;
            match nearest(l, vis, x, y) {
                Some((i, n)) if i != cur && n <= BUTTON_REACH && n < here - 0.15 => Role::Button(i),
                _ => role,
            }
        }
        other => other,
    }
}

/// The closest button and its distance in radii.
fn nearest(l: &Layout, vis: Visible, x: f32, y: f32) -> Option<(usize, f32)> {
    let count = if vis.drop { 3 } else { 2 };
    l.buttons[..count]
        .iter()
        .enumerate()
        .map(|(i, b)| (i, b.dist(x, y) / b.r))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

fn bits(role: Role) -> TouchPad {
    let mut p = TouchPad::default();
    match role {
        Role::Dpad(Dir::Left) => p.left = true,
        Role::Dpad(Dir::Right) => p.right = true,
        Role::Dpad(Dir::Up) => p.up = true,
        Role::Dpad(Dir::Down) => p.down = true,
        Role::Button(A) => p.a = true,
        Role::Button(B) => p.b = true,
        Role::Button(_) => p.drop = true,
        Role::Pause => p.pause = true,
        Role::Back => p.back = true,
        Role::Dpad(Dir::None) | Role::Pointer => {}
    }
    p
}

mod draw {
    use super::{A, B, DROP, Dir, Layout, Touch, Visible, direction};
    use crate::render::{Painter, Rgb, hex};
    use macroquad::math::{Rect, vec2};
    use macroquad::shapes::{draw_circle, draw_circle_lines, draw_rectangle, draw_triangle};

    const INK: Rgb = hex(0xe8ecf4);
    const BASE: Rgb = hex(0x0a0c12);
    const LIT: Rgb = hex(0xffb347);

    fn label(p: &Painter, cx: f32, cy: f32, w: f32, h: f32, text: &str, alpha: f32) {
        let len = text.chars().count().max(1) as f32;
        let sc = (h / 8.0).min(w / (8.0 * len)).floor().max(1.0);
        let x = (cx - Painter::text_width(text) * sc / 2.0).round();
        p.glyphs(x, (cy - 4.0 * sc).round(), text, INK, alpha, sc, sc);
    }

    fn panel(p: &Painter, r: Rect, lit: bool, op: f32) {
        let fill = if lit {
            p.pipe.color(LIT, 0.85 * op)
        } else {
            p.pipe.color(BASE, 0.45 * op)
        };
        draw_rectangle(r.x, r.y, r.w, r.h, fill);
        let t = (r.h * 0.05).max(2.0);
        let edge = p.pipe.color(INK, 0.55 * op);
        draw_rectangle(r.x, r.y, r.w, t, edge);
        draw_rectangle(r.x, r.y + r.h - t, r.w, t, edge);
        draw_rectangle(r.x, r.y, t, r.h, edge);
        draw_rectangle(r.x + r.w - t, r.y, t, r.h, edge);
    }

    /// Draws the controls in window pixels. `running` dims the arrow that does nothing in play.
    pub fn draw(p: &Painter, l: &Layout, t: &Touch, vis: Visible, op: f32, running: bool) {
        let held = t.held;
        if vis.back {
            panel(p, l.back, held.back, op);
            let r = l.back;
            label(
                p,
                r.x + r.w / 2.0,
                r.y + r.h / 2.0,
                r.w * 0.8,
                r.h * 0.45,
                "BACK",
                op,
            );
        }
        if !vis.pad {
            return;
        }
        let r = l.pause;
        panel(p, r, held.pause, op);
        let bar = p.pipe.color(INK, 0.9 * op);
        let (bw, bh) = (r.w * 0.14, r.h * 0.46);
        draw_rectangle(r.x + r.w * 0.3, r.y + r.h * 0.27, bw, bh, bar);
        draw_rectangle(r.x + r.w * 0.56, r.y + r.h * 0.27, bw, bh, bar);

        let d = l.dpad;
        let line = (d.r * 0.03).max(2.0);
        draw_circle(d.x, d.y, d.r, p.pipe.color(BASE, 0.35 * op));
        draw_circle_lines(d.x, d.y, d.r, line, p.pipe.color(INK, 0.4 * op));
        let arm = d.r * 0.26;
        let len = d.r * 0.78;
        let grey = p.pipe.color(INK, 0.16 * op);
        draw_rectangle(d.x - len, d.y - arm, len * 2.0, arm * 2.0, grey);
        draw_rectangle(d.x - arm, d.y - len, arm * 2.0, len * 2.0, grey);
        let arms = [
            (Dir::Up, held.up, 0.0, -1.0),
            (Dir::Down, held.down, 0.0, 1.0),
            (Dir::Left, held.left, -1.0, 0.0),
            (Dir::Right, held.right, 1.0, 0.0),
        ];
        for (dir, on, ux, uy) in arms {
            if on {
                let (x0, y0) = (
                    d.x + ux * arm.max(len * 0.25),
                    d.y + uy * arm.max(len * 0.25),
                );
                let (x1, y1) = (d.x + ux * len, d.y + uy * len);
                let (rx, ry) = (x0.min(x1) - arm * uy.abs(), y0.min(y1) - arm * ux.abs());
                let (rw, rh) = (
                    (x1 - x0).abs() + 2.0 * arm * uy.abs(),
                    (y1 - y0).abs() + 2.0 * arm * ux.abs(),
                );
                draw_rectangle(rx, ry, rw, rh, p.pipe.color(LIT, 0.8 * op));
            }
            let dim = if running && dir == Dir::Up { 0.3 } else { 1.0 };
            let c = p.pipe.color(INK, 0.85 * op * dim);
            let (cx, cy) = (d.x + ux * d.r * 0.55, d.y + uy * d.r * 0.55);
            let s = d.r * 0.13;
            let tip = vec2(cx + ux * s, cy + uy * s);
            let a = vec2(cx - ux * s * 0.6 - uy * s, cy - uy * s * 0.6 - ux * s);
            let b = vec2(cx - ux * s * 0.6 + uy * s, cy - uy * s * 0.6 + ux * s);
            draw_triangle(tip, a, b, c);
        }
        if let Some((x, y)) = t.dpad_thumb() {
            let (dx, dy) = (x - d.x, y - d.y);
            let k = (d.r / dx.hypot(dy).max(1.0)).min(1.0);
            let lit = direction(dx, dy, d.r, Dir::None) != Dir::None;
            let c = p.pipe.color(if lit { LIT } else { INK }, 0.35 * op);
            draw_circle(d.x + dx * k, d.y + dy * k, d.r * 0.2, c);
        }

        let count = if vis.drop { 3 } else { 2 };
        for (i, b) in l.buttons[..count].iter().enumerate() {
            let on = match i {
                A => held.a,
                B => held.b,
                _ => held.drop,
            };
            let fill = if on {
                p.pipe.color(LIT, 0.85 * op)
            } else {
                p.pipe.color(BASE, 0.45 * op)
            };
            draw_circle(b.x, b.y, b.r, fill);
            draw_circle_lines(
                b.x,
                b.y,
                b.r,
                (b.r * 0.06).max(2.0),
                p.pipe.color(INK, 0.6 * op),
            );
            let text = match i {
                A => "A",
                B => "B",
                DROP => "DROP",
                _ => "",
            };
            label(p, b.x, b.y, b.r * 1.5, b.r * 0.7, text, op);
        }
    }
}

pub use draw::draw;
