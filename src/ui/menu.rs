use super::{AMBER, DIM, GREEN, H, Mouse, TEXT, W, background, footer, logo, panel, picture};
use crate::app::{App, ScreenId, cabinet_name};
use crate::audio::Sfx;
use crate::input::Nav;
use crate::render::font::ARROW_RIGHT;
use crate::render::{Painter, hex};

#[derive(Default)]
pub struct MenuView {
    pub sel: usize,
}

const ITEMS: [&str; 8] = [
    "PLAY",
    "WATCH",
    "GAME LIBRARY",
    "HIGH SCORES",
    "SETTINGS",
    "CONTROLS",
    "MODS",
    "EXIT",
];
const MX: f32 = 56.0;
const MY: f32 = 122.0;
const ROW: f32 = 23.0;

impl App {
    pub fn update_menu(&mut self, nav: Nav, mouse: Mouse) {
        let n = ITEMS.len();
        let before = self.menu.sel;
        if nav.up {
            self.menu.sel = (self.menu.sel + n - 1) % n;
        }
        if nav.down || nav.tab {
            self.menu.sel = (self.menu.sel + 1) % n;
        }
        let mut confirm = nav.confirm;
        for i in 0..n {
            if mouse.over(MX - 8.0, MY + i as f32 * ROW - 6.0, 240.0, ROW) {
                if mouse.moved {
                    self.menu.sel = i;
                }
                if mouse.clicked {
                    self.menu.sel = i;
                    confirm = true;
                }
            }
        }
        if self.menu.sel != before {
            self.sfx(Sfx::MenuMove);
        }
        if nav.back {
            self.menu.sel = n - 1;
        }
        if !confirm {
            return;
        }
        self.sfx(Sfx::MenuOk);
        match self.menu.sel {
            0 => {
                let cab = self.settings.last_cabinet;
                self.start_game(cab);
            }
            1 => {
                let cab = self.settings.watch_cabinet;
                self.open_watch(cab);
            }
            2 => self.go(ScreenId::Library),
            3 => {
                self.scores_view.cab = self.settings.last_cabinet.index();
                self.scores_view.cat = 0;
                self.go(ScreenId::Scores);
            }
            4 => {
                self.return_to = ScreenId::Menu;
                self.go(ScreenId::Settings);
            }
            5 => {
                self.return_to = ScreenId::Menu;
                self.go(ScreenId::Controls);
            }
            6 => {
                self.mods_view = Default::default();
                self.go(ScreenId::Mods);
            }
            _ => self.quit = true,
        }
    }

    pub fn draw_menu(&mut self) {
        let p = self.painter(self.pipe(None));
        background(&p);
        logo(&p, W / 2.0, 36.0, 4.0);
        p.text_center(W / 2.0, 84.0, "EIGHT FALLING-BLOCK CABINETS", DIM);

        for (i, item) in ITEMS.iter().enumerate() {
            let y = MY + i as f32 * ROW;
            let sel = i == self.menu.sel;
            if sel {
                p.rect(MX - 8.0, y - 6.0, 240.0, 22.0, hex(0x1a2030));
                p.rect(MX - 8.0, y - 6.0, 3.0, 22.0, AMBER);
                p.big_text(MX, y + 1.0, &ARROW_RIGHT.to_string(), AMBER, 1.0);
            }
            p.big_text(MX + 16.0, y, item, if sel { TEXT } else { DIM }, 2.0);
            let note = match i {
                0 => Some(cabinet_name(self.settings.last_cabinet)),
                1 => Some(cabinet_name(self.settings.watch_cabinet)),
                _ => None,
            };
            if let Some(note) = note {
                let x = MX + 16.0 + Painter::text_width(item) * 2.0 + 16.0;
                p.text(x, y + 4.0, note, if sel { GREEN } else { hex(0x3c6a4c) });
            }
        }

        let (px, py, pw, ph) = (324.0, 112.0, 296.0, 206.0);
        panel(&p, px, py, pw, ph);
        p.text(px + 8.0, py + 6.0, "NOW SHOWING", DIM);
        p.text_right(
            px + pw - 8.0,
            py + 6.0,
            cabinet_name(self.settings.last_cabinet),
            GREEN,
        );
        if let Some(tex) = self.preview_texture(self.settings.last_cabinet) {
            picture(&tex, px + 6.0, py + 18.0, pw - 12.0, ph - 24.0);
        }
        let p = self.painter(self.pipe(None));
        let version = concat!("V", env!("CARGO_PKG_VERSION"), "  BY HAMSHAMB");
        p.text_right(W - 14.0, H - 32.0, version, hex(0x4a5266));
        footer(
            &p,
            "ARROWS SELECT   ENTER CONFIRM   F11 FULLSCREEN   F5 CRT   M MUTE",
        );
    }
}
