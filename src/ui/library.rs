use super::{
    AMBER, DIM, GREEN, LINE, Mouse, TEXT, background, fit_text_center, footer, header, panel,
    panel_focus, picture, wrap,
};
use crate::app::{App, ScreenId};
use crate::audio::Sfx;
use crate::cabinets::{CABINETS, CabinetId};
use crate::engine::rules::{Lock, Ranking, RotateDirs, Rules};
use crate::input::Nav;
use crate::render::skins;
use crate::render::{hex, time_text};
use crate::storage::scores::category;

#[derive(Default)]
pub struct LibraryView {
    pub sel: usize,
}

pub const SHORT: [&str; 8] = [
    "PHOSPHOR",
    "MICRO",
    "PIXEL",
    "COIN-OP",
    "CARTRIDGE",
    "POCKET",
    "SUPER",
    "PKT COLOR",
];
/// Characters that fit across the description panel.
pub const BLURB_CHARS: usize = 32;
const CARD_Y: f32 = 270.0;
const CARD_W: f32 = 72.0;
const CARD_H: f32 = 68.0;

fn card_x(i: usize) -> f32 {
    16.0 + i as f32 * 76.0
}

/// One-line facts about a ruleset for the library and setup screens.
pub fn rule_facts(r: &Rules) -> [String; 4] {
    let turn = match (r.rotate_dirs, r.kicks.len() > 1) {
        (RotateDirs::CcwOnly, false) => "ONE WAY, NO KICKS",
        (RotateDirs::CcwOnly, true) => "ONE WAY, WALL KICKS",
        (RotateDirs::Both, false) => "BOTH WAYS, NO KICKS",
        (RotateDirs::Both, true) => "BOTH WAYS, WALL KICKS",
    };
    let drop = match (r.soft_drop.is_some(), r.hard_drop) {
        (true, true) => "SOFT AND HARD",
        (true, false) => "SOFT ONLY",
        (false, true) => "INSTANT DROP",
        (false, false) => "NONE",
    };
    let lock = match r.lock {
        Lock::OnContact => "ON CONTACT".to_string(),
        Lock::Delay { frames, .. } => format!("{} FRAME DELAY", frames),
    };
    [
        format!("TURN   {turn}"),
        format!("DROP   {drop}"),
        format!("LOCK   {lock}"),
        format!("CLOCK  {:.2} HZ", r.tick_hz()),
    ]
}

impl App {
    pub fn update_library(&mut self, nav: Nav, mouse: Mouse) {
        let before = self.library.sel;
        if nav.left || nav.up {
            self.library.sel = (self.library.sel + 7) % 8;
        }
        if nav.right || nav.down || nav.tab {
            self.library.sel = (self.library.sel + 1) % 8;
        }
        if mouse.wheel != 0.0 {
            self.library.sel = (self.library.sel + if mouse.wheel > 0.0 { 7 } else { 1 }) % 8;
        }
        let mut confirm = nav.confirm;
        for i in 0..8 {
            if mouse.clicked && mouse.over(card_x(i), CARD_Y, CARD_W, CARD_H) {
                if self.library.sel == i {
                    confirm = true;
                }
                self.library.sel = i;
            }
        }
        if mouse.clicked && mouse.over(16.0, 36.0, 320.0, 224.0) {
            confirm = true;
        }
        if self.library.sel != before {
            self.sfx(Sfx::MenuMove);
        }
        if nav.back {
            self.sfx(Sfx::MenuBack);
            self.go(ScreenId::Menu);
        } else if macroquad::input::is_key_pressed(macroquad::input::KeyCode::W) {
            self.sfx(Sfx::MenuOk);
            self.open_watch(CabinetId::ALL[self.library.sel]);
        } else if confirm {
            self.sfx(Sfx::MenuOk);
            self.open_setup(CabinetId::ALL[self.library.sel]);
        }
    }

    pub fn draw_library(&mut self) {
        let id = CabinetId::ALL[self.library.sel];
        let cab = id.cabinet();
        let p = self.painter(self.pipe(None));
        background(&p);
        header(
            &p,
            "GAME LIBRARY",
            &format!("{} OF 8", self.library.sel + 1),
        );
        panel(&p, 14.0, 34.0, 324.0, 228.0);
        if let Some(tex) = self.preview_texture(id) {
            picture(&tex, 16.0, 36.0, 320.0, 224.0);
        }
        let p = self.painter(self.pipe(None));
        let (dx, dy) = (350.0, 34.0);
        panel(&p, dx, dy, 276.0, 228.0);
        p.big_text(dx + 10.0, dy + 10.0, cab.name, GREEN, 2.0);
        p.text(
            dx + 10.0,
            dy + 32.0,
            &format!("{}  {}", cab.year, cab.platform),
            AMBER,
        );
        for (i, line) in wrap(cab.blurb, BLURB_CHARS).iter().enumerate() {
            p.text(dx + 10.0, dy + 50.0 + i as f32 * 11.0, line, TEXT);
        }
        p.rect(dx + 10.0, dy + 88.0, 256.0, 1.0, LINE);
        for (i, fact) in rule_facts(cab.rules).iter().enumerate() {
            p.text(dx + 10.0, dy + 96.0 + i as f32 * 11.0, fact, DIM);
        }
        p.rect(dx + 10.0, dy + 142.0, 256.0, 1.0, LINE);
        p.text(dx + 10.0, dy + 150.0, "MODES AND PERSONAL BESTS", AMBER);
        let choices = crate::mods::choices(id);
        let shown = if choices.len() > 3 { 2 } else { choices.len() };
        for (i, choice) in choices.iter().take(shown).enumerate() {
            let mode = choice.mode();
            let y = dy + 164.0 + i as f32 * 12.0;
            p.text(
                dx + 10.0,
                y,
                mode.name,
                if choice.is_mod() { AMBER } else { TEXT },
            );
            let key = category(cab, mode, 0);
            let best = match (self.scores.best(&key), mode.ranking) {
                (Some(r), Ranking::Score) => format!("{} {}", r.initials, r.score),
                (Some(r), Ranking::Time) => format!("{} {}", r.initials, time_text(r.seconds)),
                (None, _) => "---".to_string(),
            };
            p.text_right(dx + 266.0, y, &best, GREEN);
        }
        if shown < choices.len() {
            let more = format!("+{} MORE IN SETUP", choices.len() - shown);
            p.text(dx + 10.0, dy + 164.0 + 2.0 * 12.0, &more, DIM);
        }
        p.text(dx + 10.0, dy + 210.0, "ENTER  CHOOSE MODE", DIM);

        for (i, c) in CABINETS.iter().enumerate() {
            let x = card_x(i);
            if i == self.library.sel {
                panel_focus(&p, x, CARD_Y, CARD_W, CARD_H);
            } else {
                panel(&p, x, CARD_Y, CARD_W, CARD_H);
            }
            let demo = &self.demos[i];
            let g = &demo.game;
            p.rect(x + 4.0, CARD_Y + 4.0, 22.0, 42.0, hex(0x05070b));
            let rows = g.rules.visible_rows;
            let cell = 40.0 / rows as f32;
            skins::each_cell(g, |cx, cy, v| {
                let col = skins::mini_color(c.id, v, g.level);
                p.rect(
                    x + 5.0 + cx as f32 * 2.0,
                    CARD_Y + 5.0 + cy as f32 * cell,
                    2.0,
                    cell.ceil(),
                    col,
                );
            });
            for (cx, cy, k) in skins::active_cells(g) {
                let col = skins::mini_color(c.id, k.index() as u8 + 1, g.level);
                p.rect(
                    x + 5.0 + cx as f32 * 2.0,
                    CARD_Y + 5.0 + cy as f32 * cell,
                    2.0,
                    cell.ceil(),
                    col,
                );
            }
            let year = format!("{:02}", c.year % 100);
            let sel = i == self.library.sel;
            p.big_text(
                x + 34.0,
                CARD_Y + 8.0,
                &year,
                if sel { AMBER } else { DIM },
                2.0,
            );
            p.text(x + 32.0, CARD_Y + 30.0, &format!("'{year}"), hex(0x4a5266));
            fit_text_center(
                &p,
                x + CARD_W / 2.0,
                CARD_Y + 54.0,
                SHORT[i],
                CARD_W - 8.0,
                if sel { TEXT } else { DIM },
            );
        }
        footer(
            &p,
            "LEFT RIGHT  BROWSE    ENTER  SELECT    W  WATCH    ESC  BACK",
        );
    }
}
