//! Keyboard and gamepad state. Repeat for menus is generated here, never by the OS, and
//! gameplay repeat (auto shift) belongs to each cabinet's rules.

use crate::engine::input as bits;
use crate::storage::settings::{ACTIONS, Settings};
use crate::touch::TouchPad;
use gilrs::{Axis, Button, Gilrs};
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Left,
    Right,
    Down,
    RotateCw,
    RotateCcw,
    Drop,
    Pause,
    Restart,
}

impl Action {
    pub const ALL: [Action; ACTIONS] = [
        Action::Left,
        Action::Right,
        Action::Down,
        Action::RotateCw,
        Action::RotateCcw,
        Action::Drop,
        Action::Pause,
        Action::Restart,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Action::Left => "MOVE LEFT",
            Action::Right => "MOVE RIGHT",
            Action::Down => "SOFT DROP",
            Action::RotateCw => "TURN CLOCKWISE",
            Action::RotateCcw => "TURN COUNTER",
            Action::Drop => "HARD DROP",
            Action::Pause => "PAUSE",
            Action::Restart => "RESTART",
        }
    }
}

/// Keys that cannot be bound because they control the application.
pub const RESERVED: [KeyCode; 7] = [
    KeyCode::F5,
    KeyCode::F6,
    KeyCode::F7,
    KeyCode::F8,
    KeyCode::F11,
    KeyCode::M,
    KeyCode::Tab,
];

const KEY_NAMES: &[(KeyCode, &str)] = &[
    (KeyCode::Left, "LEFT"),
    (KeyCode::Right, "RIGHT"),
    (KeyCode::Up, "UP"),
    (KeyCode::Down, "DOWN"),
    (KeyCode::Space, "SPACE"),
    (KeyCode::Enter, "ENTER"),
    (KeyCode::Escape, "ESCAPE"),
    (KeyCode::Backspace, "BACKSPACE"),
    (KeyCode::LeftShift, "LSHIFT"),
    (KeyCode::RightShift, "RSHIFT"),
    (KeyCode::LeftControl, "LCTRL"),
    (KeyCode::RightControl, "RCTRL"),
    (KeyCode::LeftAlt, "LALT"),
    (KeyCode::RightAlt, "RALT"),
    (KeyCode::Insert, "INSERT"),
    (KeyCode::Delete, "DELETE"),
    (KeyCode::Home, "HOME"),
    (KeyCode::End, "END"),
    (KeyCode::PageUp, "PGUP"),
    (KeyCode::PageDown, "PGDN"),
    (KeyCode::Comma, ","),
    (KeyCode::Period, "."),
    (KeyCode::Slash, "/"),
    (KeyCode::Semicolon, ";"),
    (KeyCode::Apostrophe, "'"),
    (KeyCode::LeftBracket, "["),
    (KeyCode::RightBracket, "]"),
    (KeyCode::Minus, "-"),
    (KeyCode::Equal, "="),
    (KeyCode::Backslash, "\\"),
    (KeyCode::A, "A"),
    (KeyCode::B, "B"),
    (KeyCode::C, "C"),
    (KeyCode::D, "D"),
    (KeyCode::E, "E"),
    (KeyCode::F, "F"),
    (KeyCode::G, "G"),
    (KeyCode::H, "H"),
    (KeyCode::I, "I"),
    (KeyCode::J, "J"),
    (KeyCode::K, "K"),
    (KeyCode::L, "L"),
    (KeyCode::N, "N"),
    (KeyCode::O, "O"),
    (KeyCode::P, "P"),
    (KeyCode::Q, "Q"),
    (KeyCode::R, "R"),
    (KeyCode::S, "S"),
    (KeyCode::T, "T"),
    (KeyCode::U, "U"),
    (KeyCode::V, "V"),
    (KeyCode::W, "W"),
    (KeyCode::X, "X"),
    (KeyCode::Y, "Y"),
    (KeyCode::Z, "Z"),
    (KeyCode::Key0, "0"),
    (KeyCode::Key1, "1"),
    (KeyCode::Key2, "2"),
    (KeyCode::Key3, "3"),
    (KeyCode::Key4, "4"),
    (KeyCode::Key5, "5"),
    (KeyCode::Key6, "6"),
    (KeyCode::Key7, "7"),
    (KeyCode::Key8, "8"),
    (KeyCode::Key9, "9"),
    (KeyCode::Kp0, "NUM0"),
    (KeyCode::Kp1, "NUM1"),
    (KeyCode::Kp2, "NUM2"),
    (KeyCode::Kp3, "NUM3"),
    (KeyCode::Kp4, "NUM4"),
    (KeyCode::Kp5, "NUM5"),
    (KeyCode::Kp6, "NUM6"),
    (KeyCode::Kp7, "NUM7"),
    (KeyCode::Kp8, "NUM8"),
    (KeyCode::Kp9, "NUM9"),
    (KeyCode::KpEnter, "NUMENTER"),
    (KeyCode::F1, "F1"),
    (KeyCode::F2, "F2"),
    (KeyCode::F3, "F3"),
    (KeyCode::F4, "F4"),
    (KeyCode::F9, "F9"),
    (KeyCode::F10, "F10"),
    (KeyCode::F12, "F12"),
];

pub fn key_name(k: KeyCode) -> Option<&'static str> {
    KEY_NAMES.iter().find(|(c, _)| *c == k).map(|(_, n)| *n)
}

pub fn key_from_name(name: &str) -> Option<KeyCode> {
    KEY_NAMES.iter().find(|(_, n)| *n == name).map(|(c, _)| *c)
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Nav {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub confirm: bool,
    pub back: bool,
    pub tab: bool,
    pub shift: bool,
}

impl Nav {
    pub fn any(&self) -> bool {
        self.up || self.down || self.left || self.right || self.confirm || self.back || self.tab
    }
}

#[derive(Clone, Copy, Default)]
struct PadState {
    left: bool,
    right: bool,
    up: bool,
    down: bool,
    south: bool,
    east: bool,
    west: bool,
    north: bool,
    start: bool,
    select: bool,
    back: bool,
}

pub struct Controls {
    gilrs: Option<Gilrs>,
    pad: PadState,
    prev_pad: PadState,
    keys: [[Option<KeyCode>; 2]; ACTIONS],
    repeat: [f32; 4],
    nav_prev: [bool; 4],
}

impl Controls {
    pub fn new(settings: &Settings) -> Self {
        let mut c = Controls {
            gilrs: Gilrs::new().ok(),
            pad: PadState::default(),
            prev_pad: PadState::default(),
            keys: [[None; 2]; ACTIONS],
            repeat: [0.0; 4],
            nav_prev: [false; 4],
        };
        c.load_bindings(settings);
        c
    }

    pub fn gamepad_available(&self) -> bool {
        self.gilrs
            .as_ref()
            .is_some_and(|g| g.gamepads().next().is_some())
    }

    pub fn load_bindings(&mut self, settings: &Settings) {
        for (slot, names) in self.keys.iter_mut().zip(&settings.keys) {
            *slot = [key_from_name(&names[0]), key_from_name(&names[1])];
        }
    }

    /// Call once per frame before reading input.
    pub fn poll(&mut self, settings: &Settings) {
        self.prev_pad = self.pad;
        self.pad = PadState::default();
        let Some(gilrs) = self.gilrs.as_mut() else {
            return;
        };
        while gilrs.next_event().is_some() {}
        let dead = settings.pad_deadzone.clamp(0.2, 0.9);
        let mut s = PadState::default();
        for (_, pad) in gilrs.gamepads() {
            let x = pad.value(Axis::LeftStickX);
            let y = pad.value(Axis::LeftStickY);
            s.left |= pad.is_pressed(Button::DPadLeft) || x < -dead;
            s.right |= pad.is_pressed(Button::DPadRight) || x > dead;
            s.up |= pad.is_pressed(Button::DPadUp) || y > dead;
            s.down |= pad.is_pressed(Button::DPadDown) || y < -dead;
            s.south |= pad.is_pressed(Button::South);
            s.east |= pad.is_pressed(Button::East);
            s.west |= pad.is_pressed(Button::West);
            s.north |= pad.is_pressed(Button::North);
            s.start |= pad.is_pressed(Button::Start);
            s.select |= pad.is_pressed(Button::Select);
        }
        if settings.pad_swap {
            std::mem::swap(&mut s.south, &mut s.east);
        }
        self.pad = s;
    }

    /// A physical gamepad button or stick is in use.
    pub fn pad_active(&self) -> bool {
        let p = self.pad;
        p.left
            || p.right
            || p.up
            || p.down
            || p.south
            || p.east
            || p.west
            || p.north
            || p.start
            || p.select
    }

    /// Adds the on-screen gamepad to this frame's state. Call after `poll`.
    pub fn add_touch(&mut self, t: &TouchPad) {
        let p = &mut self.pad;
        p.left |= t.left;
        p.right |= t.right;
        p.up |= t.up;
        p.down |= t.down;
        p.south |= t.a;
        p.east |= t.b;
        p.north |= t.drop;
        p.start |= t.pause;
        p.back |= t.back;
    }

    pub fn release_all(&mut self) {
        self.pad = PadState::default();
        self.prev_pad = PadState::default();
        self.repeat = [0.0; 4];
        self.nav_prev = [false; 4];
    }

    fn key_down(&self, a: Action) -> bool {
        self.keys[a as usize]
            .iter()
            .flatten()
            .any(|k| is_key_down(*k))
    }

    pub fn key_pressed(&self, a: Action) -> bool {
        self.keys[a as usize]
            .iter()
            .flatten()
            .any(|k| is_key_pressed(*k))
    }

    /// Engine button bits for this frame.
    pub fn game_buttons(&self) -> u8 {
        let p = &self.pad;
        let mut b = 0;
        let pairs = [
            (Action::Left, p.left, bits::LEFT),
            (Action::Right, p.right, bits::RIGHT),
            (Action::Down, p.down, bits::DOWN),
            (Action::RotateCw, p.south, bits::CW),
            (Action::RotateCcw, p.east || p.west, bits::CCW),
            (Action::Drop, p.north, bits::DROP),
        ];
        for (action, pad, bit) in pairs {
            if pad || self.key_down(action) {
                b |= bit;
            }
        }
        b
    }

    pub fn pause_pressed(&self) -> bool {
        self.key_pressed(Action::Pause) || (self.pad.start && !self.prev_pad.start)
    }

    pub fn restart_pressed(&self) -> bool {
        self.key_pressed(Action::Restart) || (self.pad.select && !self.prev_pad.select)
    }

    /// Menu navigation with its own repeat timing.
    pub fn nav(&mut self, dt: f32) -> Nav {
        let p = self.pad;
        let held = [
            is_key_down(KeyCode::Up) || p.up,
            is_key_down(KeyCode::Down) || p.down,
            is_key_down(KeyCode::Left) || p.left,
            is_key_down(KeyCode::Right) || p.right,
        ];
        let tapped =
            [KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right].map(is_key_pressed);
        let mut fire = [false; 4];
        for i in 0..4 {
            if tapped[i] || held[i] && !self.nav_prev[i] {
                fire[i] = true;
                self.repeat[i] = 0.32;
            } else if held[i] {
                self.repeat[i] -= dt;
                if self.repeat[i] <= 0.0 {
                    fire[i] = true;
                    self.repeat[i] = 0.075;
                }
            }
        }
        self.nav_prev = held;
        let edge = |now: bool, before: bool| now && !before;
        Nav {
            up: fire[0],
            down: fire[1],
            left: fire[2],
            right: fire[3],
            confirm: is_key_pressed(KeyCode::Enter)
                || is_key_pressed(KeyCode::KpEnter)
                || is_key_pressed(KeyCode::Space)
                || edge(p.south, self.prev_pad.south)
                || edge(p.start, self.prev_pad.start),
            back: is_key_pressed(KeyCode::Escape)
                || is_key_pressed(KeyCode::Backspace)
                || edge(p.east, self.prev_pad.east)
                || edge(p.select, self.prev_pad.select)
                || edge(p.back, self.prev_pad.back),
            tab: is_key_pressed(KeyCode::Tab),
            shift: is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift),
        }
    }
}
