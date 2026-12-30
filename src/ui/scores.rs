use super::{
    AMBER, DIM, GREEN, LINE, Mouse, TEXT, background, confirm_box, fit_text_center, footer, header,
    panel,
};
use crate::app::{App, ScreenId};
use crate::audio::Sfx;
use crate::cabinets::{CABINETS, Cabinet};
use crate::engine::rules::{Goal, Ranking};
use crate::input::Nav;
use crate::render::{hex, time_text};
use crate::storage::scores::{category, category_label};
use macroquad::prelude::{KeyCode, is_key_pressed};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Reset {
    Cabinet,
    All,
}

#[derive(Default)]
pub struct ScoresView {
    pub cab: usize,
    pub cat: usize,
    pub confirm: Option<Reset>,
}

/// Leaderboards for a cabinet: one per mode, plus a high-start board for endless modes
/// that allow starting at level ten or above.
fn categories(cab: &Cabinet) -> Vec<(String, String, Ranking)> {
    let mut v = Vec::new();
    for choice in crate::mods::choices(cab.id) {
        let mode = choice.mode();
        v.push((mode.name.to_string(), category(cab, mode, 0), mode.ranking));
        if mode.goal == Goal::Endless && choice.rules.start_levels.iter().any(|&l| l >= 10) {
            let key = category(cab, mode, 10);
            v.push((
                format!("{} {}", mode.name, category_label(&key)),
                key,
                mode.ranking,
            ));
        }
    }
    v
}

impl App {
    pub fn update_scores(&mut self, nav: Nav, mouse: Mouse) {
        if let Some(reset) = self.scores_view.confirm {
            if nav.confirm {
                match reset {
                    Reset::Cabinet => self
                        .scores
                        .clear_cabinet(CABINETS[self.scores_view.cab].key),
                    Reset::All => self.scores.clear_all(),
                }
                self.save_scores();
                self.toast(if reset == Reset::All {
                    "ALL SCORES RESET"
                } else {
                    "CABINET SCORES RESET"
                });
                self.scores_view.confirm = None;
            } else if nav.back {
                self.scores_view.confirm = None;
            }
            return;
        }
        let v = &mut self.scores_view;
        let before = (v.cab, v.cat);
        if nav.left {
            v.cab = (v.cab + 7) % 8;
            v.cat = 0;
        }
        if nav.right {
            v.cab = (v.cab + 1) % 8;
            v.cat = 0;
        }
        let n = categories(&CABINETS[v.cab]).len();
        if nav.up {
            v.cat = (v.cat + n - 1) % n;
        }
        if nav.down || nav.tab {
            v.cat = (v.cat + 1) % n;
        }
        if mouse.clicked {
            for i in 0..8 {
                if mouse.over(14.0 + i as f32 * 77.0, 32.0, 75.0, 16.0) {
                    v.cab = i;
                    v.cat = 0;
                }
            }
        }
        if (v.cab, v.cat) != before {
            self.sfx(Sfx::MenuMove);
        }
        if is_key_pressed(KeyCode::E) {
            match self.storage.export_scores(&self.scores) {
                Ok(path) => {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_uppercase())
                        .unwrap_or_default();
                    self.toast(&format!("SAVED {name}"));
                }
                Err(e) => self.toast(&e),
            }
        }
        if is_key_pressed(KeyCode::X) || is_key_pressed(KeyCode::Delete) {
            self.scores_view.confirm = Some(if nav.shift {
                Reset::All
            } else {
                Reset::Cabinet
            });
        }
        if nav.back {
            self.sfx(Sfx::MenuBack);
            self.go(ScreenId::Menu);
        }
    }

    pub fn draw_scores(&mut self) {
        let p = self.painter(self.pipe(None));
        background(&p);
        let v = &self.scores_view;
        let cab = &CABINETS[v.cab];
        header(
            &p,
            "HIGH SCORES",
            if self.settings.scores_enabled {
                "SAVING ON"
            } else {
                "SAVING OFF"
            },
        );
        for (i, short) in super::library::SHORT.iter().enumerate() {
            let x = 14.0 + i as f32 * 77.0;
            let sel = i == v.cab;
            p.rect(
                x,
                32.0,
                75.0,
                16.0,
                if sel { hex(0x2a2410) } else { hex(0x131824) },
            );
            p.frame(x, 32.0, 75.0, 16.0, if sel { AMBER } else { LINE });
            fit_text_center(
                &p,
                x + 38.0,
                36.0,
                short,
                66.0,
                if sel { AMBER } else { DIM },
            );
        }
        let cats = categories(cab);
        let cat = v.cat.min(cats.len() - 1);
        let (label, key, ranking) = &cats[cat];
        panel(&p, 14.0, 54.0, 612.0, 270.0);
        p.big_text(24.0, 62.0, cab.name, GREEN, 2.0);
        p.text_right(
            616.0,
            66.0,
            &format!(
                "{} {}  ({}/{})",
                crate::render::font::ARROW_UP,
                label,
                cat + 1,
                cats.len()
            ),
            AMBER,
        );
        let cols = [24.0, 64.0, 120.0, 250.0, 320.0, 400.0, 500.0];
        let heads = [
            "#",
            "NAME",
            if *ranking == Ranking::Time {
                "TIME"
            } else {
                "SCORE"
            },
            "LINES",
            "LEVEL",
            "DURATION",
            "DATE",
        ];
        for (x, h) in cols.iter().zip(heads) {
            p.text(*x, 86.0, h, DIM);
        }
        p.rect(24.0, 96.0, 592.0, 1.0, LINE);
        let board = self.scores.board(key);
        if board.is_empty() {
            p.text_center(320.0, 190.0, "NO RECORDS YET", DIM);
        }
        for (i, r) in board.iter().enumerate() {
            let y = 101.0 + i as f32 * 11.0;
            let c = if i == 0 { AMBER } else { TEXT };
            let main = if *ranking == Ranking::Time {
                time_text(r.seconds)
            } else {
                r.score.to_string()
            };
            let cells = [
                format!("{:2}", i + 1),
                r.initials.clone(),
                main,
                r.lines.to_string(),
                format!("{}-{}", r.start_level, r.end_level),
                time_text(r.seconds),
                r.date.clone(),
            ];
            for (x, s) in cols.iter().zip(cells.iter()) {
                p.text(*x, y, s, c);
            }
        }
        footer(
            &p,
            "LEFT RIGHT CABINET  UP DOWN BOARD  E EXPORT  X RESET  SHIFT X ALL",
        );
        if let Some(reset) = v.confirm {
            confirm_box(
                &p,
                if reset == Reset::All {
                    "ERASE EVERY HIGH SCORE?"
                } else {
                    "ERASE THIS CABINET'S SCORES?"
                },
            );
        }
    }
}
