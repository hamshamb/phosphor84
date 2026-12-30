use super::library::rule_facts;
use super::{
    AMBER, DIM, GREEN, LINE, Mouse, TEXT, background, footer, header, menu_row, on_off, panel,
    picture,
};
use crate::app::{App, ScreenId};
use crate::audio::{Sfx, track_name, tracks_for};
use crate::cabinets::CabinetId;
use crate::engine::rules::Ranking;
use crate::input::Nav;
use crate::mods;
use crate::render::theme::Theme;
use crate::render::time_text;
use crate::storage::scores::category;

#[derive(Default)]
pub struct SetupView {
    pub cab: CabinetId,
    pub sel: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Opt {
    Mode,
    Start,
    Height,
    Preview,
    Heart,
    Music,
    Theme,
    Go,
}

const OX: f32 = 350.0;
const OY: f32 = 52.0;
const ROW: f32 = 17.0;

fn options(cab: CabinetId, mode: usize) -> Vec<Opt> {
    let choice = mods::choice(cab, mode);
    let r = choice.rules;
    let m = choice.mode();
    let mut v = vec![Opt::Mode, Opt::Start];
    if m.garbage {
        v.push(Opt::Height);
    }
    if r.preview_toggle {
        v.push(Opt::Preview);
    }
    if r.heart_option {
        v.push(Opt::Heart);
    }
    v.push(Opt::Music);
    v.push(Opt::Theme);
    v.push(Opt::Go);
    v
}

impl App {
    pub fn open_setup(&mut self, cab: CabinetId) {
        self.setup.cab = cab;
        self.setup.sel = options(cab, self.settings.setups[cab.index()].mode).len() - 1;
        self.go(ScreenId::Setup);
    }

    fn adjust(&mut self, opt: Opt, dir: i32) {
        let cab = self.setup.cab;
        let modes = mods::choices(cab).len();
        let r = mods::choice(cab, self.settings.setups[cab.index()].mode).rules;
        let tracks = tracks_for(cab).len();
        let prefs = &mut self.settings.setups[cab.index()];
        let wrap = |v: usize, n: usize| ((v as i32 + dir).rem_euclid(n.max(1) as i32)) as usize;
        match opt {
            Opt::Mode => {
                prefs.mode = wrap(prefs.mode.min(modes - 1), modes);
                let r = mods::choice(cab, prefs.mode).rules;
                prefs.start = prefs.start.min(r.start_levels.len() - 1);
            }
            Opt::Start => prefs.start = wrap(prefs.start, r.start_levels.len()),
            Opt::Height => prefs.height = wrap(prefs.height as usize, 6) as u32,
            Opt::Preview => prefs.preview = Some(!prefs.preview.unwrap_or(r.preview_default)),
            Opt::Heart => prefs.heart = !prefs.heart,
            Opt::Music => {
                let cur = prefs.track.unwrap_or(tracks);
                let next = wrap(cur, tracks + 1);
                prefs.track = (next < tracks).then_some(next);
                if cab == CabinetId::Phosphor {
                    self.settings.terminal_audio = !self.settings.terminal_audio;
                }
            }
            Opt::Theme => {
                let all = Theme::all();
                let i = all
                    .iter()
                    .position(|t| *t == self.settings.theme)
                    .unwrap_or(0);
                self.settings.theme = all[wrap(i, all.len())];
            }
            Opt::Go => return,
        }
        self.mark_dirty();
        self.sfx(Sfx::MenuMove);
    }

    pub fn update_setup(&mut self, nav: Nav, mouse: Mouse) {
        let cab = self.setup.cab;
        let opts = options(cab, self.settings.setups[cab.index()].mode);
        let n = opts.len();
        self.setup.sel = self.setup.sel.min(n - 1);
        if nav.up {
            self.setup.sel = (self.setup.sel + n - 1) % n;
            self.sfx(Sfx::MenuMove);
        }
        if nav.down || nav.tab {
            self.setup.sel = (self.setup.sel + 1) % n;
            self.sfx(Sfx::MenuMove);
        }
        let mut start = nav.confirm;
        for (i, opt) in opts.iter().enumerate() {
            if mouse.over(OX, OY + i as f32 * ROW - 4.0, 276.0, ROW) {
                if mouse.moved {
                    self.setup.sel = i;
                }
                if mouse.clicked {
                    self.setup.sel = i;
                    if *opt == Opt::Go {
                        start = true
                    } else {
                        self.adjust(*opt, 1)
                    }
                }
                if mouse.right_clicked {
                    self.adjust(*opt, -1);
                }
            }
        }
        let opt = opts[self.setup.sel];
        if nav.left {
            self.adjust(opt, -1);
        }
        if nav.right {
            self.adjust(opt, 1);
        }
        if nav.back {
            self.sfx(Sfx::MenuBack);
            self.go(ScreenId::Library);
        } else if start {
            self.sfx(Sfx::MenuOk);
            self.start_game(cab);
        }
    }

    pub fn draw_setup(&mut self) {
        let id = self.setup.cab;
        let cab = id.cabinet();
        let prefs = self.settings.setups[id.index()];
        let choice = mods::choice(id, prefs.mode);
        let r = choice.rules;
        let mode = *choice.mode();
        let p = self.painter(self.pipe(None));
        background(&p);
        header(&p, cab.name, &format!("{}  {}", cab.year, cab.platform));
        panel(&p, 14.0, 34.0, 324.0, 228.0);
        if let Some(tex) = self.preview_texture(id) {
            picture(&tex, 16.0, 36.0, 320.0, 224.0);
        }
        let p = self.painter(self.pipe(None));
        panel(&p, OX - 2.0, 34.0, 278.0, 228.0);
        p.text(OX + 8.0, 40.0, "GAME SETUP", AMBER);
        let start_idx = prefs.start.min(r.start_levels.len() - 1);
        let start_label = r.start_labels.get(start_idx).map_or_else(
            || format!("{:02}", r.start_levels[start_idx]),
            |s| s.to_string(),
        );
        let tracks = tracks_for(id);
        for (i, opt) in options(id, prefs.mode).iter().enumerate() {
            let (label, value) = match opt {
                Opt::Mode if choice.is_mod() => ("MODE", format!("{} (MOD)", mode.name)),
                Opt::Mode => ("MODE", mode.name.to_string()),
                Opt::Start => ("START LEVEL", start_label.clone()),
                Opt::Height => ("GARBAGE HEIGHT", prefs.height.to_string()),
                Opt::Preview => (
                    "NEXT PREVIEW",
                    on_off(prefs.preview.unwrap_or(r.preview_default)).to_string(),
                ),
                Opt::Heart => ("HEART SPEED", on_off(prefs.heart).to_string()),
                Opt::Music if tracks.is_empty() => (
                    "TERMINAL BEEPS",
                    on_off(self.settings.terminal_audio).to_string(),
                ),
                Opt::Music => (
                    "MUSIC",
                    prefs
                        .track
                        .and_then(|t| tracks.get(t))
                        .map_or("OFF", |&t| track_name(t))
                        .to_string(),
                ),
                Opt::Theme => ("THEME", self.settings.theme.name().to_string()),
                Opt::Go => ("START GAME", String::new()),
            };
            menu_row(
                &p,
                OX,
                OY + 6.0 + i as f32 * ROW,
                274.0,
                label,
                &value,
                i == self.setup.sel,
                true,
            );
        }
        p.text(OX + 8.0, 196.0, mode.blurb, DIM);
        p.rect(OX + 8.0, 208.0, 256.0, 1.0, LINE);
        let start = r.start_levels[start_idx];
        let key = category(cab, &mode, start);
        p.text(OX + 8.0, 214.0, "TOP SCORES", AMBER);
        let board = self.scores.board(&key);
        if board.is_empty() {
            p.text(OX + 8.0, 228.0, "NO RECORDS YET", DIM);
        }
        for (i, rec) in board.iter().take(3).enumerate() {
            let y = 226.0 + i as f32 * 10.0;
            let value = match mode.ranking {
                Ranking::Score => rec.score.to_string(),
                Ranking::Time => time_text(rec.seconds),
            };
            p.text(OX + 8.0, y, &format!("{}. {}", i + 1, rec.initials), TEXT);
            p.text_right(OX + 266.0, y, &value, GREEN);
        }
        for (i, fact) in rule_facts(r).iter().enumerate() {
            p.text(16.0, 270.0 + i as f32 * 11.0, fact, DIM);
        }
        p.text(350.0, 274.0, "THEMES ONLY CHANGE COLOURS. RULES,", DIM);
        p.text(350.0, 285.0, "TIMING AND SCORING STAY THE SAME.", DIM);
        footer(
            &p,
            "UP DOWN  SELECT   LEFT RIGHT  CHANGE   ENTER  START   ESC  BACK",
        );
    }
}
