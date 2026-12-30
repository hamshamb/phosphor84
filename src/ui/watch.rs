//! Watch mode: the bot plays endless games while you watch. Nothing is scored or saved
//! except the cabinet, speed and cycle choices.

use super::Mouse;
use super::play::{event_sounds, seed_now};
use crate::app::{App, ScreenId, track_fx};
use crate::audio::Sfx;
use crate::cabinets::{CABINETS, CabinetId};
use crate::engine::bot::Bot;
use crate::engine::game::{Game, Setup};
use crate::engine::rules::Goal;
use crate::engine::timing::Clock;
use crate::input::Nav;
use crate::render::Painter;
use crate::render::skins::{self, SkinFx, View};
use crate::storage::settings::WatchSpeed;
use macroquad::prelude::{KeyCode, is_key_pressed};

/// Seconds the finished board stays up before the next game.
const REST: f32 = 3.0;
/// Seconds the controls line stays on screen after the last input.
const HUD_SECONDS: f64 = 4.0;

pub struct Watch {
    pub cab: CabinetId,
    pub game: Game,
    pub fx: SkinFx,
    bot: Bot,
    clock: Clock,
    seed: u64,
    rest: f32,
    /// Games started in this visit.
    pub games: u32,
    /// Show the controls line until this time.
    pub hud_until: f64,
}

impl Watch {
    fn new(cab: CabinetId, seed: u64, speed: WatchSpeed, best: u64) -> Watch {
        let rules = cab.cabinet().rules;
        let mode = rules
            .modes
            .iter()
            .position(|m| m.goal == Goal::Endless)
            .unwrap_or(0);
        let setup = Setup {
            mode,
            seed,
            preview: true,
            ..Setup::default()
        };
        Watch {
            cab,
            game: Game::new(rules, setup),
            fx: SkinFx {
                best,
                ..SkinFx::default()
            },
            bot: Bot::paced(seed, speed.pace()),
            clock: Clock::new(rules.tick_uhz),
            seed,
            rest: 0.0,
            games: 1,
            hud_until: 0.0,
        }
    }

    /// Starts the next game on `cab`, keeping the visit's count and the best score shown.
    fn restart(&mut self, cab: CabinetId, speed: WatchSpeed) {
        let seed = self
            .seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let best = if cab == self.cab { self.fx.best } else { 0 };
        let (games, hud) = (self.games + 1, self.hud_until);
        *self = Watch::new(cab, seed, speed, best);
        self.games = games;
        self.hud_until = hud;
    }
}

fn step(cab: CabinetId, dir: i32) -> CabinetId {
    let n = CABINETS.len() as i32;
    CABINETS[(cab.index() as i32 + dir).rem_euclid(n) as usize].id
}

impl App {
    pub fn open_watch(&mut self, cab: CabinetId) {
        self.settings.watch_cabinet = cab;
        let mut w = Watch::new(cab, seed_now(), self.settings.watch_speed, 0);
        w.hud_until = self.time + HUD_SECONDS;
        self.watch = Some(w);
        self.go(ScreenId::Watch);
    }

    pub fn update_watch(&mut self, nav: Nav, mouse: Mouse, dt: f32) {
        let Some(cab) = self.watch.as_ref().map(|w| w.cab) else {
            self.go(ScreenId::Menu);
            return;
        };
        if nav.back {
            self.sfx(Sfx::MenuBack);
            self.watch = None;
            self.mark_dirty();
            self.go(ScreenId::Menu);
            return;
        }
        let info = skins::info(cab);
        let tap_side = mouse.pos.filter(|_| mouse.clicked).map(|p| {
            if p.x < info.size.0 as f32 / 2.0 {
                -1
            } else {
                1
            }
        });
        let turn = if nav.left {
            Some(-1)
        } else if nav.right {
            Some(1)
        } else {
            tap_side
        };
        let faster = nav.up || mouse.wheel > 0.0;
        let slower = nav.down || mouse.wheel < 0.0;
        let cycle = is_key_pressed(KeyCode::C);
        let touched = turn.is_some() || faster || slower || cycle || nav.confirm || mouse.moved;
        let speeds = WatchSpeed::ALL;
        let at = speeds
            .iter()
            .position(|&s| s == self.settings.watch_speed)
            .unwrap_or(1);
        let speed = if faster {
            speeds[(at + 1).min(speeds.len() - 1)]
        } else if slower {
            speeds[at.saturating_sub(1)]
        } else {
            self.settings.watch_speed
        };
        if speed != self.settings.watch_speed {
            self.settings.watch_speed = speed;
            self.mark_dirty();
            self.sfx(Sfx::MenuMove);
        }
        if cycle {
            self.settings.watch_cycle = !self.settings.watch_cycle;
            self.mark_dirty();
            let state = super::on_off(self.settings.watch_cycle);
            self.toast(&format!("CYCLE CABINETS {state}"));
        }
        let time = self.time;
        let w = self.watch.as_mut().expect("watching");
        if touched {
            w.hud_until = time + HUD_SECONDS;
        }
        w.bot.set_pace(speed.pace());
        if let Some(dir) = turn {
            let next = step(cab, dir);
            self.settings.watch_cabinet = next;
            w.restart(next, speed);
            self.display.reset_persistence();
            self.mark_dirty();
            self.sfx(Sfx::MenuMove);
            return;
        }
        let w = self.watch.as_mut().expect("watching");
        if w.game.is_finished() {
            w.rest += dt;
            if w.rest >= REST {
                let next = if self.settings.watch_cycle {
                    step(cab, 1)
                } else {
                    cab
                };
                self.settings.watch_cabinet = next;
                w.restart(next, speed);
                self.display.reset_persistence();
            }
            return;
        }
        let mut sounds = Vec::new();
        let mut ticks = 0;
        for _ in 0..w.clock.advance((dt as f64 * 1e9) as u64) {
            let input = w.bot.input(&w.game);
            w.game.tick(input);
            ticks += 1;
            track_fx(&mut w.fx, &w.game);
            event_sounds(&w.game.events, &mut sounds);
            if w.game.is_finished() {
                break;
            }
        }
        w.fx.best = w.fx.best.max(w.game.score);
        self.count_ticks(ticks);
        for s in sounds {
            self.sfx(s);
        }
    }

    pub fn draw_watch(&mut self) {
        let Some(cab) = self.watch.as_ref().map(|w| w.cab) else {
            return;
        };
        let pipe = self.pipe(Some(cab));
        self.cache.sync(pipe);
        let mut p = Painter::new(pipe, &self.font, self.time);
        p.motion = !self.settings.reduced_motion;
        p.flashes = !self.settings.no_flash;
        p.patterns = self.settings.piece_patterns;
        let w = self.watch.as_ref().expect("watching");
        skins::draw(
            cab,
            &p,
            &View {
                game: &w.game,
                fx: &w.fx,
                demo: true,
            },
            &mut self.cache,
        );
    }
}
