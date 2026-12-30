use super::{AMBER, DIM, GREEN, LINE, Mouse, TEXT, background, footer, header, panel};
use crate::app::App;
use crate::audio::Sfx;
use crate::input::{Action, Nav, RESERVED, key_name};
use crate::render::hex;
use crate::storage::settings::default_keys;
use macroquad::prelude::{KeyCode, get_last_key_pressed};

#[derive(Default)]
pub struct ControlsView {
    pub sel: usize,
    pub slot: usize,
    pub waiting: bool,
}

const ROWS: usize = 9;

impl App {
    pub fn update_controls(&mut self, nav: Nav, mouse: Mouse) {
        if self.controls_view.waiting {
            if let Some(key) = get_last_key_pressed() {
                let (sel, slot) = (self.controls_view.sel, self.controls_view.slot);
                self.controls_view.waiting = false;
                if key == KeyCode::Escape {
                    return;
                }
                if key == KeyCode::Backspace {
                    self.settings.keys[sel][slot].clear();
                } else if RESERVED.contains(&key) {
                    self.toast("THAT KEY IS RESERVED");
                    return;
                } else if let Some(name) = key_name(key) {
                    for k in self.settings.keys.iter_mut() {
                        for s in k.iter_mut() {
                            if s == name {
                                s.clear();
                            }
                        }
                    }
                    self.settings.keys[sel][slot] = name.to_string();
                }
                self.controls.load_bindings(&self.settings);
                self.mark_dirty();
                self.sfx(Sfx::MenuOk);
            }
            return;
        }
        let v = &mut self.controls_view;
        if nav.up {
            v.sel = (v.sel + ROWS - 1) % ROWS;
        }
        if nav.down {
            v.sel = (v.sel + 1) % ROWS;
        }
        if nav.left || nav.right || nav.tab {
            v.slot = 1 - v.slot;
        }
        let mut confirm = nav.confirm;
        for i in 0..ROWS {
            for slot in 0..2 {
                if mouse.clicked
                    && mouse.over(
                        260.0 + slot as f32 * 130.0,
                        66.0 + i as f32 * 22.0,
                        120.0,
                        18.0,
                    )
                {
                    v.sel = i;
                    v.slot = slot;
                    confirm = true;
                }
            }
        }
        if nav.back {
            self.sfx(Sfx::MenuBack);
            let back = self.return_to;
            self.go(back);
            return;
        }
        if confirm {
            if self.controls_view.sel == ROWS - 1 {
                self.settings.keys = default_keys();
                self.controls.load_bindings(&self.settings);
                self.mark_dirty();
                self.toast("CONTROLS RESET");
            } else {
                self.controls_view.waiting = true;
            }
            self.sfx(Sfx::MenuOk);
        }
    }

    pub fn draw_controls(&mut self) {
        let p = self.painter(self.pipe(None));
        background(&p);
        header(
            &p,
            "CONTROLS",
            if self.controls.gamepad_available() {
                "GAMEPAD CONNECTED"
            } else {
                "NO GAMEPAD"
            },
        );
        panel(&p, 14.0, 34.0, 612.0, 270.0);
        p.text(30.0, 46.0, "ACTION", DIM);
        p.text(268.0, 46.0, "KEY 1", DIM);
        p.text(398.0, 46.0, "KEY 2", DIM);
        p.rect(30.0, 56.0, 580.0, 1.0, LINE);
        let v = &self.controls_view;
        for (i, action) in Action::ALL.iter().enumerate() {
            let y = 66.0 + i as f32 * 22.0;
            let sel = i == v.sel;
            p.text(30.0, y + 5.0, action.name(), if sel { TEXT } else { DIM });
            for slot in 0..2 {
                let x = 260.0 + slot as f32 * 130.0;
                let focus = sel && slot == v.slot;
                p.rect(
                    x,
                    y,
                    120.0,
                    18.0,
                    if focus { hex(0x2a2410) } else { hex(0x0e121b) },
                );
                p.frame(x, y, 120.0, 18.0, if focus { AMBER } else { LINE });
                let name = &self.settings.keys[i][slot];
                let shown = if focus && v.waiting {
                    "PRESS A KEY"
                } else if name.is_empty() {
                    "---"
                } else {
                    name
                };
                p.text_center(x + 60.0, y + 5.0, shown, if focus { AMBER } else { TEXT });
            }
        }
        let y = 66.0 + 8.0 * 22.0;
        let sel = v.sel == ROWS - 1;
        p.text(
            30.0,
            y + 5.0,
            "RESET TO DEFAULTS",
            if sel { AMBER } else { DIM },
        );
        p.text(
            30.0,
            272.0,
            "GAMEPAD  D-PAD OR STICK MOVE   A TURN   B/X TURN BACK   Y HARD DROP",
            GREEN,
        );
        p.text(
            30.0,
            284.0,
            "         START PAUSE   SELECT RESTART   SWAP A/B IN SETTINGS",
            GREEN,
        );
        footer(&p, "ENTER REBIND   BKSP CLEAR   LEFT RIGHT SLOT   ESC BACK");
    }
}
