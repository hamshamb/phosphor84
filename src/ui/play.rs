use super::Mouse;
use crate::app::{App, ScreenId, track_fx};
use crate::audio::Sfx;
use crate::cabinets::CabinetId;
use crate::engine::game::{Event, Game, Phase, Setup};
use crate::engine::input::InputLatch;
use crate::engine::replay::Replay;
use crate::engine::rules::{Lock, Ranking, RotateDirs};
use crate::engine::timing::Clock;
use crate::input::{Action, Nav};
use crate::render::skins::{self, PanelStyle, SkinFx, View};
use crate::render::{Painter, time_text};
use crate::storage::scores::{Record, category, today};
use crate::storage::settings::clean_initials;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PlayState {
    Running,
    Paused {
        sel: usize,
    },
    Help,
    ConfirmRestart {
        paused: bool,
    },
    /// Short pause on the final board before the results.
    Ending {
        timer: f32,
    },
    NameEntry {
        chars: [u8; 3],
        pos: usize,
        rank: usize,
    },
    Results {
        sel: usize,
        rank: Option<usize>,
    },
}

pub struct Session {
    pub cab: CabinetId,
    pub game: Game,
    pub fx: SkinFx,
    pub state: PlayState,
    pub replay: Replay,
    pub key: String,
    clock: Clock,
    latch: InputLatch,
    best_before: Option<u64>,
    best_announced: bool,
}

impl Session {
    pub fn entering_name(&self) -> bool {
        matches!(self.state, PlayState::NameEntry { .. })
    }

    pub fn music_allowed(&self) -> bool {
        matches!(
            self.state,
            PlayState::Running | PlayState::ConfirmRestart { paused: false }
        )
    }

    pub fn focus_lost(&mut self, pause: bool) {
        self.latch.release_all();
        if pause && self.state == PlayState::Running {
            self.state = PlayState::Paused { sel: 0 };
        }
    }
}

const PAUSE_ITEMS: [&str; 5] = ["RESUME", "RESTART", "HOW TO PLAY", "LIBRARY", "MAIN MENU"];
const RESULT_ITEMS: [&str; 4] = ["PLAY AGAIN", "CHANGE SETUP", "LIBRARY", "MAIN MENU"];

fn seed_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64)
}

impl App {
    pub fn start_game(&mut self, cab: CabinetId) {
        let prefs = self.settings.setups[cab.index()];
        let choice = crate::mods::choice(cab, prefs.mode);
        let rules = choice.rules;
        let mode = choice.index;
        let start = rules.start_levels[prefs.start.min(rules.start_levels.len() - 1)];
        let setup = Setup {
            mode,
            start_level: start,
            height: prefs.height,
            preview: prefs.preview.unwrap_or(rules.preview_default),
            heart: prefs.heart && rules.heart_option,
            seed: seed_now(),
        };
        let game = Game::new(rules, setup);
        let key = category(cab.cabinet(), &game.mode, start);
        let best_before = self.scores.best(&key).map(|r| r.score);
        self.session = Some(Session {
            cab,
            replay: Replay::new(&setup),
            fx: SkinFx {
                best: best_before.unwrap_or(0),
                ..SkinFx::default()
            },
            game,
            state: PlayState::Running,
            key,
            clock: Clock::new(rules.tick_uhz),
            latch: InputLatch::default(),
            best_before,
            best_announced: false,
        });
        if self.settings.last_cabinet != cab {
            self.settings.last_cabinet = cab;
            self.mark_dirty();
        }
        self.controls.release_all();
        self.go(ScreenId::Play);
    }

    fn restart(&mut self) {
        if let Some(cab) = self.session.as_ref().map(|s| s.cab) {
            self.start_game(cab);
        }
    }

    pub fn update_play(&mut self, nav: Nav, mouse: Mouse, dt: f32) {
        let Some(state) = self.session.as_ref().map(|s| s.state) else {
            self.go(ScreenId::Menu);
            return;
        };
        match state {
            PlayState::Running => self.run_game(dt),
            PlayState::Paused { sel } => self.pause_menu(nav, mouse, sel),
            PlayState::Help => {
                if nav.back || nav.confirm || self.controls.pause_pressed() || mouse.clicked {
                    self.set_state(PlayState::Paused { sel: 2 });
                }
            }
            PlayState::ConfirmRestart { paused } => {
                if nav.confirm || macroquad::input::is_key_pressed(macroquad::input::KeyCode::Y) {
                    self.sfx(Sfx::MenuOk);
                    self.restart();
                } else if nav.back || macroquad::input::is_key_pressed(macroquad::input::KeyCode::N)
                {
                    self.set_state(if paused {
                        PlayState::Paused { sel: 1 }
                    } else {
                        PlayState::Running
                    });
                }
            }
            PlayState::Ending { timer } => {
                let t = timer - dt;
                if t <= 0.0 || nav.confirm {
                    self.finish_game();
                } else {
                    self.set_state(PlayState::Ending { timer: t });
                }
            }
            PlayState::NameEntry { chars, pos, rank } => self.name_entry(nav, chars, pos, rank),
            PlayState::Results { sel, rank } => self.results_menu(nav, mouse, sel, rank),
        }
    }

    fn set_state(&mut self, state: PlayState) {
        if let Some(s) = self.session.as_mut() {
            s.state = state;
        }
    }

    fn run_game(&mut self, dt: f32) {
        if self.controls.pause_pressed() {
            self.sfx(Sfx::Pause);
            self.set_state(PlayState::Paused { sel: 0 });
            return;
        }
        if self.controls.restart_pressed() {
            self.set_state(PlayState::ConfirmRestart { paused: false });
            return;
        }
        let buttons = self.controls.game_buttons();
        let mut sounds: Vec<Sfx> = Vec::new();
        let mut ticks = 0;
        let Some(ses) = self.session.as_mut() else {
            return;
        };
        ses.latch.sample(buttons);
        let elapsed = (dt as f64 * 1e9) as u64;
        for _ in 0..ses.clock.advance(elapsed) {
            let input = ses.latch.take();
            ses.replay.record(input);
            ses.game.tick(input);
            ticks += 1;
            track_fx(&mut ses.fx, &ses.game);
            for e in &ses.game.events {
                let s = match e {
                    Event::Shift => Some(Sfx::Move),
                    Event::Rotate => Some(Sfx::Rotate),
                    Event::HardDrop => Some(Sfx::HardDrop),
                    Event::Lock
                        if !ses
                            .game
                            .events
                            .iter()
                            .any(|e| matches!(e, Event::Clear(_) | Event::HardDrop)) =>
                    {
                        Some(Sfx::Lock)
                    }
                    Event::Clear(n) => Some(Sfx::Clear(*n)),
                    Event::LevelUp => Some(Sfx::LevelUp),
                    Event::GameOver => Some(Sfx::GameOver),
                    Event::Complete => Some(Sfx::Complete),
                    _ => None,
                };
                if let Some(s) = s
                    && !sounds.contains(&s)
                {
                    sounds.push(s);
                }
            }
            if ses.game.is_finished() {
                break;
            }
        }
        let new_best = !ses.best_announced
            && ses.best_before.is_some_and(|b| ses.game.score > b && b > 0)
            && ses.game.mode.ranking == Ranking::Score;
        if new_best {
            ses.best_announced = true;
            sounds.push(Sfx::Best);
        }
        if ses.game.score > ses.fx.best {
            ses.fx.best = ses.game.score;
        }
        let finished = ses.game.is_finished();
        self.count_ticks(ticks);
        for s in sounds {
            self.sfx(s);
        }
        if new_best {
            self.toast("NEW PERSONAL BEST");
        }
        if finished {
            self.set_state(PlayState::Ending { timer: 1.6 });
        }
    }

    fn pause_menu(&mut self, nav: Nav, mouse: Mouse, sel: usize) {
        let n = PAUSE_ITEMS.len();
        let mut sel = sel;
        if nav.up {
            sel = (sel + n - 1) % n;
            self.sfx(Sfx::MenuMove);
        }
        if nav.down || nav.tab {
            sel = (sel + 1) % n;
            self.sfx(Sfx::MenuMove);
        }
        if self.controls.pause_pressed() || nav.back {
            self.sfx(Sfx::Pause);
            self.set_state(PlayState::Running);
            return;
        }
        let cab = self
            .session
            .as_ref()
            .map_or(CabinetId::Cartridge, |s| s.cab);
        let hit = menu_hit(cab, n, 0, &mouse);
        if let Some(i) = hit.filter(|_| mouse.moved || mouse.clicked) {
            sel = i;
        }
        let confirm = nav.confirm || mouse.clicked && hit.is_some();
        self.set_state(PlayState::Paused { sel });
        if !confirm {
            return;
        }
        self.sfx(Sfx::MenuOk);
        match sel {
            0 => self.set_state(PlayState::Running),
            1 => self.set_state(PlayState::ConfirmRestart { paused: true }),
            2 => self.set_state(PlayState::Help),
            3 => {
                self.session = None;
                self.go(ScreenId::Library);
            }
            _ => {
                self.session = None;
                self.go(ScreenId::Menu);
            }
        }
    }

    fn finish_game(&mut self) {
        let Some(ses) = self.session.as_ref() else {
            return;
        };
        let g = &ses.game;
        let completed = g.phase == Phase::Complete;
        let eligible = self.settings.scores_enabled
            && (g.mode.ranking == Ranking::Score && g.score > 0 || completed);
        let rec = Record::from_game(ses.cab.cabinet(), g, &self.settings.initials, today());
        let rank = eligible
            .then(|| self.scores.rank_for(&ses.key, g.mode.ranking, &rec))
            .flatten();
        match rank {
            Some(rank) => {
                let mut chars = [b'A'; 3];
                for (c, b) in chars.iter_mut().zip(self.settings.initials.bytes()) {
                    *c = b;
                }
                self.set_state(PlayState::NameEntry {
                    chars,
                    pos: 0,
                    rank,
                });
            }
            None => self.set_state(PlayState::Results { sel: 0, rank: None }),
        }
    }

    fn name_entry(&mut self, nav: Nav, mut chars: [u8; 3], mut pos: usize, rank: usize) {
        const SET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
        let idx = SET.iter().position(|&c| c == chars[pos]).unwrap_or(0);
        if nav.up {
            chars[pos] = SET[(idx + 1) % SET.len()];
            self.sfx(Sfx::MenuMove);
        }
        if nav.down {
            chars[pos] = SET[(idx + SET.len() - 1) % SET.len()];
            self.sfx(Sfx::MenuMove);
        }
        if let Some(c) = macroquad::input::get_char_pressed() {
            let c = c.to_ascii_uppercase() as u8;
            if SET.contains(&c) {
                chars[pos] = c;
                pos = (pos + 1).min(2);
            }
        }
        if nav.right {
            pos = (pos + 1).min(2);
        }
        if nav.left || macroquad::input::is_key_pressed(macroquad::input::KeyCode::Backspace) {
            pos = pos.saturating_sub(1);
        }
        if nav.confirm {
            let initials = clean_initials(std::str::from_utf8(&chars).unwrap_or("AAA"));
            self.settings.initials = initials.clone();
            self.mark_dirty();
            if let Some(ses) = self.session.as_ref() {
                let rec = Record::from_game(ses.cab.cabinet(), &ses.game, &initials, today());
                let ranking = ses.game.mode.ranking;
                let key = ses.key.clone();
                let placed = self.scores.insert(&key, ranking, rec);
                self.save_scores();
                if placed == Some(0) {
                    self.sfx(Sfx::Best);
                }
            }
            self.set_state(PlayState::Results {
                sel: 0,
                rank: Some(rank),
            });
            return;
        }
        if nav.back {
            self.set_state(PlayState::Results { sel: 0, rank: None });
            return;
        }
        self.set_state(PlayState::NameEntry { chars, pos, rank });
    }

    fn results_menu(&mut self, nav: Nav, mouse: Mouse, sel: usize, rank: Option<usize>) {
        let n = RESULT_ITEMS.len();
        let mut sel = sel;
        if nav.up {
            sel = (sel + n - 1) % n;
            self.sfx(Sfx::MenuMove);
        }
        if nav.down || nav.tab {
            sel = (sel + 1) % n;
            self.sfx(Sfx::MenuMove);
        }
        let hit = self.session.as_ref().and_then(|ses| {
            let info = result_lines(&ses.game, rank).len();
            menu_hit(ses.cab, n, info, &mouse)
        });
        if let Some(i) = hit.filter(|_| mouse.moved || mouse.clicked) {
            sel = i;
        }
        self.set_state(PlayState::Results { sel, rank });
        if self.controls.restart_pressed() {
            self.restart();
            return;
        }
        if nav.back {
            let cab = self
                .session
                .as_ref()
                .map_or(CabinetId::Cartridge, |s| s.cab);
            self.session = None;
            self.open_setup(cab);
            return;
        }
        if !(nav.confirm || mouse.clicked && hit.is_some()) {
            return;
        }
        self.sfx(Sfx::MenuOk);
        let cab = self
            .session
            .as_ref()
            .map_or(CabinetId::Cartridge, |s| s.cab);
        match sel {
            0 => self.restart(),
            1 => {
                self.session = None;
                self.open_setup(cab);
            }
            2 => {
                self.session = None;
                self.library.sel = cab.index();
                self.go(ScreenId::Library);
            }
            _ => {
                self.session = None;
                self.go(ScreenId::Menu);
            }
        }
    }

    pub fn draw_play(&mut self) {
        let Some(ses) = self.session.as_ref() else {
            return;
        };
        let cab = ses.cab;
        let pipe = self.pipe(Some(cab));
        self.cache.sync(pipe);
        let info = skins::info(cab);
        let mut p = Painter::new(pipe, &self.font, self.time);
        p.motion = !self.settings.reduced_motion;
        p.flashes = !self.settings.no_flash;
        p.patterns = self.settings.piece_patterns;
        let ses = self.session.as_ref().expect("session");
        skins::draw(
            cab,
            &p,
            &View {
                game: &ses.game,
                fx: &ses.fx,
                demo: false,
            },
            &mut self.cache,
        );
        let (w, h) = (info.size.0 as f32, info.size.1 as f32);
        let o = Overlay {
            p: &p,
            style: info.panel,
            w,
            h,
        };
        match ses.state {
            PlayState::Running => {}
            PlayState::Paused { sel } => o.menu("PAUSED", &PAUSE_ITEMS, sel, &[]),
            PlayState::Help => o.lines("HOW TO PLAY", &self.help_lines(cab)),
            PlayState::ConfirmRestart { .. } => {
                o.lines("RESTART?", &["ENTER  YES".into(), "ESC    NO".into()])
            }
            PlayState::Ending { timer } => o.curtain(&ses.game, 1.0 - timer / 1.6),
            PlayState::NameEntry { chars, pos, rank } => o.name_entry(chars, pos, rank),
            PlayState::Results { sel, rank } => {
                let lines = result_lines(&ses.game, rank);
                o.menu(
                    if ses.game.phase == Phase::Complete {
                        "COMPLETE"
                    } else {
                        "GAME OVER"
                    },
                    &RESULT_ITEMS,
                    sel,
                    &lines,
                )
            }
        }
    }

    fn help_lines(&self, cab: CabinetId) -> Vec<String> {
        let r = cab.cabinet().rules;
        let key = |a: Action| {
            let k = &self.settings.keys[a as usize];
            if k[1].is_empty() {
                k[0].clone()
            } else {
                format!("{} {}", k[0], k[1])
            }
        };
        let mut v = vec![format!(
            "MOVE  {} {}",
            key(Action::Left),
            key(Action::Right)
        )];
        if r.rotate_dirs == RotateDirs::CcwOnly {
            v.push(format!(
                "TURN  {} {}",
                key(Action::RotateCw),
                key(Action::RotateCcw)
            ));
            v.push("ONE TURN DIRECTION".into());
        } else {
            v.push(format!("CW    {}", key(Action::RotateCw)));
            v.push(format!("CCW   {}", key(Action::RotateCcw)));
        }
        match (r.soft_drop.is_some(), r.hard_drop) {
            (true, true) => {
                v.push(format!("SOFT  {}", key(Action::Down)));
                v.push(format!("HARD  {}", key(Action::Drop)));
            }
            (true, false) => v.push(format!("SOFT  {}", key(Action::Down))),
            (false, _) => v.push(format!("DROP  {} {}", key(Action::Down), key(Action::Drop))),
        }
        v.push(format!("PAUSE {}", key(Action::Pause)));
        v.push(match r.lock {
            Lock::OnContact => "LOCKS ON CONTACT".into(),
            Lock::Delay { .. } => "SHORT LOCK DELAY".into(),
        });
        if r.kicks.len() > 1 {
            v.push("WALL KICKS ON".into());
        }
        v
    }
}

fn result_lines(g: &Game, rank: Option<usize>) -> Vec<String> {
    let mut v = vec![
        format!("SCORE {}", g.score),
        format!("LINES {}", g.lines),
        format!("LEVEL {}-{}", g.setup.start_level, g.level),
        format!("TIME  {}", time_text(g.seconds())),
        format!(
            "1X{} 2X{} 3X{} 4X{}",
            g.stats.clears[0], g.stats.clears[1], g.stats.clears[2], g.stats.clears[3]
        ),
    ];
    match rank {
        Some(0) => v.push("NEW PERSONAL BEST!".into()),
        Some(r) => v.push(format!("RANKED #{}", r + 1)),
        None => {}
    }
    v
}

/// Menus drawn inside the cabinet's own picture, in its colours and font proportions.
/// The box of an overlay with `rows` lines of text: x, y, width, height.
fn frame_box(w: f32, h: f32, lh: f32, rows: usize) -> (f32, f32, f32, f32) {
    let bw = (w - 16.0).min(200.0);
    let bh = rows as f32 * lh + 14.0;
    (
        (((w - bw) / 2.0).round()),
        ((h - bh) / 2.0).round().max(2.0),
        bw,
        bh,
    )
}

/// Which item of an overlay menu with `info` text lines is under the pointer.
fn menu_hit(cab: CabinetId, items: usize, info: usize, mouse: &Mouse) -> Option<usize> {
    let skin = skins::info(cab);
    let (w, h) = (skin.size.0 as f32, skin.size.1 as f32);
    let lh = 8.0 * skin.panel.text_scale_y + 2.0;
    let extra = if info == 0 { 0 } else { info + 1 };
    let (x, y, bw, _) = frame_box(w, h, lh, 2 + extra + items);
    let top = y + 7.0 + lh * (2 + extra) as f32;
    (0..items).find(|&i| mouse.over(x, top + i as f32 * lh - 1.0, bw, lh))
}

struct Overlay<'a> {
    p: &'a Painter<'a>,
    style: PanelStyle,
    w: f32,
    h: f32,
}

impl Overlay<'_> {
    fn line_h(&self) -> f32 {
        8.0 * self.style.text_scale_y + 2.0
    }

    fn text(&self, x: f32, y: f32, s: &str, c: crate::render::Rgb) {
        self.p.glyphs(x, y, s, c, 1.0, 1.0, self.style.text_scale_y);
    }

    fn center(&self, y: f32, s: &str, c: crate::render::Rgb) {
        let x = ((self.w - Painter::text_width(s)) / 2.0).round();
        self.text(x, y, s, c);
    }

    fn frame(&self, rows: usize) -> (f32, f32) {
        let (x, y, bw, bh) = frame_box(self.w, self.h, self.line_h(), rows);
        let s = self.style;
        self.p.rect_a(0.0, 0.0, self.w, self.h, s.bg, 0.45);
        self.p.rect(x - 2.0, y - 2.0, bw + 4.0, bh + 4.0, s.border);
        self.p.rect(x, y, bw, bh, s.bg);
        (x, y + 7.0)
    }

    fn menu(&self, title: &str, items: &[&str], sel: usize, info: &[String]) {
        let lh = self.line_h();
        let rows = 2 + info.len() + if info.is_empty() { 0 } else { 1 } + items.len();
        let (x, mut y) = self.frame(rows);
        let s = self.style;
        self.center(y, title, s.accent);
        y += lh * 2.0;
        for line in info {
            self.center(y, line, s.text);
            y += lh;
        }
        if !info.is_empty() {
            y += lh;
        }
        for (i, item) in items.iter().enumerate() {
            let selected = i == sel;
            if selected {
                self.text(
                    x + 6.0,
                    y,
                    &crate::render::font::ARROW_RIGHT.to_string(),
                    s.accent,
                );
            }
            self.text(x + 18.0, y, item, if selected { s.accent } else { s.dim });
            y += lh;
        }
    }

    fn lines(&self, title: &str, lines: &[String]) {
        let lh = self.line_h();
        let (_, mut y) = self.frame(lines.len() + 2);
        self.center(y, title, self.style.accent);
        y += lh * 2.0;
        for l in lines {
            self.center(y, l, self.style.text);
            y += lh;
        }
    }

    fn curtain(&self, g: &Game, progress: f32) {
        let rows = (progress.clamp(0.0, 1.0) * self.h / 4.0) as i32;
        for r in 0..rows {
            self.p
                .rect_a(0.0, r as f32 * 4.0, self.w, 3.0, self.style.bg, 0.55);
        }
        let label = if g.phase == Phase::Complete {
            "COMPLETE"
        } else {
            "GAME OVER"
        };
        self.center((self.h / 2.0 - 4.0).round(), label, self.style.accent);
    }

    fn name_entry(&self, chars: [u8; 3], pos: usize, rank: usize) {
        let lh = self.line_h();
        let (_, mut y) = self.frame(6);
        let s = self.style;
        self.center(
            y,
            if rank == 0 { "NEW BEST!" } else { "HIGH SCORE" },
            s.accent,
        );
        y += lh * 2.0;
        self.center(y, "ENTER YOUR NAME", s.text);
        y += lh * 1.5;
        let cx = (self.w / 2.0 - 20.0).round();
        for (i, c) in chars.iter().enumerate() {
            let x = cx + i as f32 * 14.0;
            let color = if i == pos { s.accent } else { s.text };
            self.text(x, y, &(*c as char).to_string(), color);
            if i == pos {
                self.p
                    .rect(x, y + 8.0 * s.text_scale_y + 1.0, 7.0, 1.0, s.accent);
            }
        }
        y += lh * 1.5;
        self.center(y, "UP DOWN  ENTER", s.dim);
    }
}
