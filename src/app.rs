use crate::audio::{Audio, Profile, Sfx};
use crate::cabinets::{CABINETS, CabinetId};
use crate::engine::bot::Bot;
use crate::engine::game::{Event, Game, Setup};
use crate::engine::timing::Clock;
use crate::input::{Controls, Nav};
use crate::platform::{self, TouchEvent};
use crate::render::display::{Display, Fx, Screen, camera_for, physical_screen};
use crate::render::skins::{self, SkinCache, SkinFx, View};
use crate::render::theme::{Grade, LcdTint, Theme};
use crate::render::{ColorPipe, Painter, font, hex};
use crate::storage::Storage;
use crate::storage::scores::ScoreBook;
use crate::storage::settings::{GameSize, Settings, TouchMode};
use crate::touch::{self, Layout, Touch, Visible};
use crate::ui::controls::ControlsView;
use crate::ui::library::LibraryView;
use crate::ui::menu::MenuView;
use crate::ui::play::PlayState;
use crate::ui::play::Session;
use crate::ui::scores::ScoresView;
use crate::ui::settings::SettingsView;
use crate::ui::setup::SetupView;
use crate::ui::{self, Mouse};
use macroquad::miniquad;
use macroquad::prelude::*;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScreenId {
    Menu,
    Library,
    Setup,
    Play,
    Scores,
    Settings,
    Controls,
    Mods,
    Watch,
}

/// An attract-mode game driven by the bot, used for previews.
pub struct Demo {
    pub game: Game,
    pub fx: SkinFx,
    bot: Bot,
    clock: Clock,
    rest: f32,
    seed: u64,
}

impl Demo {
    fn new(id: CabinetId, seed: u64) -> Demo {
        let rules = id.cabinet().rules;
        let start = rules
            .start_levels
            .get(rules.start_levels.len() / 3)
            .copied()
            .unwrap_or(0);
        let setup = Setup {
            seed,
            start_level: start,
            preview: true,
            ..Setup::default()
        };
        Demo {
            game: Game::new(rules, setup),
            fx: SkinFx::default(),
            bot: Bot::new(seed),
            clock: Clock::new(rules.tick_uhz),
            rest: 0.0,
            seed,
        }
    }

    fn update(&mut self, id: CabinetId, dt: f32) {
        if self.game.is_finished() || self.game.stats.pieces.iter().sum::<u32>() > 160 {
            self.rest += dt;
            if self.rest > 2.0 {
                *self = Demo::new(
                    id,
                    self.seed
                        .wrapping_mul(6_364_136_223_846_793_005)
                        .wrapping_add(1),
                );
            }
            return;
        }
        for _ in 0..self.clock.advance((dt * 1e9) as u64) {
            let input = self.bot.input(&self.game);
            self.game.tick(input);
            track_fx(&mut self.fx, &self.game);
        }
    }
}

/// Feeds presentation pop-ups from the events of the last tick.
pub fn track_fx(fx: &mut SkinFx, g: &Game) {
    for e in &g.events {
        match e {
            Event::LevelUp => fx.level_up_tick = Some(g.ticks),
            Event::Clear(n) => {
                fx.clear_tick = Some(g.ticks);
                fx.clear_lines = *n;
                fx.last_points = g.last_points;
            }
            _ => {}
        }
    }
}

#[derive(Default)]
struct FocusEvents {
    lost: bool,
    gained: bool,
}

impl miniquad::EventHandler for FocusEvents {
    fn update(&mut self) {}
    fn draw(&mut self) {}
    fn window_minimized_event(&mut self) {
        self.lost = true;
    }
    fn window_restored_event(&mut self) {
        self.gained = true;
    }
}

pub struct App {
    pub settings: Settings,
    pub scores: ScoreBook,
    pub storage: Storage,
    pub audio: Audio,
    pub controls: Controls,
    pub display: Display,
    pub font: Texture2D,
    pub cache: SkinCache,
    pub screen: ScreenId,
    pub return_to: ScreenId,
    pub menu: MenuView,
    pub library: LibraryView,
    pub setup: SetupView,
    pub session: Option<Session>,
    pub scores_view: ScoresView,
    pub settings_view: SettingsView,
    pub controls_view: ControlsView,
    pub mods_view: crate::ui::modlist::ModsView,
    pub watch: Option<crate::ui::watch::Watch>,
    pub demos: Vec<Demo>,
    previews: Vec<Option<RenderTarget>>,
    pub time: f64,
    pub focused: bool,
    /// Minimized: keep the game and audio running but draw nothing.
    pub hidden: bool,
    pub quit: bool,
    pub touch: Touch,
    touch_events: Vec<TouchEvent>,
    /// The screen was touched more recently than a key, mouse or gamepad was used.
    touch_recent: bool,
    touch_hooked: bool,
    touch_vis: Visible,
    touch_layout: Layout,
    settings_dirty: bool,
    last_save: f64,
    toast: Option<(String, f64)>,
    captions: Vec<(&'static str, f64)>,
    input_sub: usize,
    fps: f32,
    frame_ms: f32,
    ticks_per_sec: f32,
    sim_ticks: u32,
    sim_window: f32,
}

impl App {
    pub fn new(mut storage: Storage, settings: Settings) -> App {
        let scores = storage.load_scores();
        let mut audio = Audio::start();
        audio.set_volumes(0.0, 0.0, 0.0);
        let controls = Controls::new(&settings);
        let demos = CabinetId::ALL
            .iter()
            .enumerate()
            .map(|(i, &id)| Demo::new(id, 1000 + i as u64))
            .collect();
        let notice = storage.notice.take().or_else(|| {
            audio
                .error
                .as_ref()
                .map(|_| "NO AUDIO DEVICE: RUNNING SILENT".to_string())
        });
        let mut app = App {
            settings,
            scores,
            storage,
            audio,
            controls,
            display: Display::new(),
            font: font::build_atlas(),
            cache: SkinCache::default(),
            screen: ScreenId::Menu,
            return_to: ScreenId::Menu,
            menu: MenuView::default(),
            library: LibraryView::default(),
            setup: SetupView::default(),
            session: None,
            scores_view: ScoresView::default(),
            settings_view: SettingsView::default(),
            controls_view: ControlsView::default(),
            mods_view: Default::default(),
            watch: None,
            demos,
            previews: vec![None; 8],
            time: 0.0,
            focused: true,
            hidden: false,
            quit: false,
            touch: Touch::default(),
            touch_events: Vec::with_capacity(32),
            touch_recent: false,
            touch_hooked: false,
            touch_vis: Visible::default(),
            touch_layout: Layout::new(1.0, 1.0, 1.0, false),
            settings_dirty: false,
            last_save: 0.0,
            toast: None,
            captions: Vec::new(),
            input_sub: macroquad::input::utils::register_input_subscriber(),
            fps: 0.0,
            frame_ms: 0.0,
            ticks_per_sec: 0.0,
            sim_ticks: 0,
            sim_window: 0.0,
        };
        app.library.sel = app.settings.last_cabinet.index();
        if let Some(msg) = notice {
            app.toast(&msg);
        }
        app
    }

    pub fn toast(&mut self, msg: &str) {
        self.toast = Some((msg.to_string(), self.time));
    }

    pub fn mark_dirty(&mut self) {
        self.settings_dirty = true;
    }

    pub fn save_settings_now(&mut self) {
        if self.settings_dirty {
            self.settings_dirty = false;
            self.last_save = self.time;
            if let Err(e) = self.storage.save_settings(&self.settings) {
                self.toast(&e);
            }
        }
    }

    pub fn save_scores(&mut self) {
        if let Err(e) = self.storage.save_scores(&self.scores) {
            self.toast(&e);
        }
    }

    pub fn sfx(&mut self, s: Sfx) {
        self.audio.sfx(s);
        if self.settings.captions && !s.caption().is_empty() {
            self.captions.retain(|c| self.time - c.1 < 2.0);
            if self.captions.len() >= 3 {
                self.captions.remove(0);
            }
            self.captions.push((s.caption(), self.time));
        }
    }

    pub fn go(&mut self, screen: ScreenId) {
        if matches!(self.screen, ScreenId::Settings | ScreenId::Controls) {
            self.save_settings_now();
        }
        self.screen = screen;
        self.display.reset_persistence();
    }

    pub fn pipe(&self, cab: Option<CabinetId>) -> ColorPipe {
        let s = &self.settings;
        let theme = if s.high_contrast {
            Theme::HighContrast
        } else if cab.is_some() {
            s.theme
        } else {
            Theme::Original
        };
        let handheld = matches!(cab, Some(CabinetId::Pocket | CabinetId::PocketColor));
        let tint = if handheld && s.lcd.enabled {
            s.lcd.tint
        } else {
            LcdTint::Original
        };
        let grade = Grade {
            brightness: s.crt.brightness,
            contrast: s.crt.contrast,
            saturation: s.crt.saturation,
        };
        ColorPipe { theme, tint, grade }
    }

    pub fn painter(&self, pipe: ColorPipe) -> Painter<'_> {
        let mut p = Painter::new(pipe, &self.font, self.time);
        p.motion = !self.settings.reduced_motion;
        p.flashes = !self.settings.no_flash;
        p.patterns = self.settings.piece_patterns;
        p
    }

    fn fx(&self) -> Fx {
        let s = &self.settings;
        let c = &s.crt;
        Fx {
            integer_scale: s.integer_scale,
            zoom: if matches!(self.screen, ScreenId::Play | ScreenId::Watch) {
                s.game_size.level()
            } else {
                0
            },
            smooth: !s.pixel_perfect,
            crt: c.enabled,
            scanlines: c.scanlines,
            scanline_strength: c.scanline_strength,
            glow: c.glow,
            glow_strength: c.glow_strength,
            curvature: c.curvature,
            curvature_amount: c.curvature_amount,
            mask: c.mask,
            vignette: c.vignette,
            bleed: c.bleed,
            persistence: c.persistence,
            noise: c.noise,
            noise_amount: c.noise_amount,
            imperfections: c.imperfections,
            lcd: s.lcd.enabled,
            lcd_grid: s.lcd.grid,
            lcd_ghosting: s.lcd.ghosting,
            lcd_backlight: s.lcd.backlight,
            flicker: !s.no_flicker,
        }
    }

    fn hotkeys(&mut self) {
        let s = &mut self.settings;
        let mut msg: Option<String> = None;
        if is_key_pressed(KeyCode::F11) {
            s.fullscreen = !s.fullscreen;
            set_fullscreen(s.fullscreen);
            if !s.fullscreen {
                request_new_screen_size(
                    s.window.0 as f32 / screen_dpi_scale(),
                    s.window.1 as f32 / screen_dpi_scale(),
                );
            }
            msg = Some(format!("FULLSCREEN {}", ui::on_off(s.fullscreen)));
        }
        if is_key_pressed(KeyCode::F5) {
            s.crt.enabled = !s.crt.enabled;
            msg = Some(format!("CRT {}", ui::on_off(s.crt.enabled)));
        }
        if is_key_pressed(KeyCode::F6) {
            s.crt.scanlines = !s.crt.scanlines;
            if s.crt.scanlines {
                s.crt.enabled = true;
            }
            msg = Some(format!("SCANLINES {}", ui::on_off(s.crt.scanlines)));
        }
        if is_key_pressed(KeyCode::F7) {
            s.music_on = !s.music_on;
            msg = Some(format!("MUSIC {}", ui::on_off(s.music_on)));
        }
        if is_key_pressed(KeyCode::F8) {
            s.sfx_on = !s.sfx_on;
            msg = Some(format!("SOUND EFFECTS {}", ui::on_off(s.sfx_on)));
        }
        if is_key_pressed(KeyCode::F3) {
            s.perf_overlay = !s.perf_overlay;
        }
        if is_key_pressed(KeyCode::F9) {
            let all = GameSize::ALL;
            let i = all.iter().position(|&g| g == s.game_size).unwrap_or(0);
            s.game_size = all[(i + 1) % all.len()];
            msg = Some(format!("GAME SIZE {}", s.game_size.name()));
        }
        let typing = self.screen == ScreenId::Controls && self.controls_view.waiting
            || self.session.as_ref().is_some_and(|ses| ses.entering_name());
        if is_key_pressed(KeyCode::M) && !typing {
            s.mute = !s.mute;
            msg = Some(if s.mute {
                "ALL SOUND MUTED".into()
            } else {
                "SOUND ON".into()
            });
        }
        if let Some(m) = msg {
            self.mark_dirty();
            self.toast(&m);
        }
    }

    fn sync_audio(&mut self) {
        let s = &self.settings;
        let (profile, track) = match (&self.session, self.screen) {
            (Some(ses), ScreenId::Play) => {
                let profile = Profile::for_cabinet(ses.cab);
                let prefs = s.setups[ses.cab.index()];
                let track = prefs
                    .track
                    .and_then(|i| crate::audio::tracks_for(ses.cab).get(i).copied());
                (profile, track.filter(|_| ses.music_allowed()))
            }
            (_, ScreenId::Watch) if self.watch.is_some() => {
                let cab = self.watch.as_ref().map_or(CabinetId::Super, |w| w.cab);
                let prefs = s.setups[cab.index()];
                let track = prefs
                    .track
                    .and_then(|i| crate::audio::tracks_for(cab).get(i).copied());
                (Profile::for_cabinet(cab), track)
            }
            _ => (Profile::Shell, s.menu_music.then_some(0)),
        };
        let silent_terminal = profile == Profile::Terminal && !s.terminal_audio;
        let master = if s.mute { 0.0 } else { s.master };
        let music = if s.music_on { s.music } else { 0.0 };
        let sfx = if s.sfx_on && !silent_terminal {
            s.sfx
        } else {
            0.0
        };
        self.audio.set_profile(profile);
        self.audio.set_volumes(master, music, sfx);
        self.audio
            .play_music(if s.music_on && !s.mute { track } else { None });
    }

    fn update_demos(&mut self, dt: f32) {
        let visible: &[usize] = match self.screen {
            ScreenId::Menu => &[],
            ScreenId::Library | ScreenId::Setup => &[0, 1, 2, 3, 4, 5, 6, 7],
            _ => return,
        };
        for &i in visible {
            self.demos[i].update(CabinetId::ALL[i], dt);
        }
        if self.screen == ScreenId::Menu {
            let i = self.settings.last_cabinet.index();
            self.demos[i].update(CabinetId::ALL[i], dt);
        }
    }

    /// Renders a cabinet's attract-mode game into its own target for previews.
    pub fn render_demo(&mut self, id: CabinetId, target: &RenderTarget) {
        let info = skins::info(id);
        let (w, h) = (info.size.0 as f32, info.size.1 as f32);
        set_camera(&camera_for(w, h, Some(target)));
        clear_background(BLACK);
        let pipe = self.pipe(Some(id));
        self.cache.sync(pipe);
        let demo = &self.demos[id.index()];
        let mut p = Painter::new(pipe, &self.font, self.time);
        p.motion = !self.settings.reduced_motion;
        p.flashes = !self.settings.no_flash;
        p.patterns = self.settings.piece_patterns;
        skins::draw(
            id,
            &p,
            &View {
                game: &demo.game,
                fx: &demo.fx,
                demo: true,
            },
            &mut self.cache,
        );
    }

    fn prepare_previews(&mut self) {
        let id = match self.screen {
            ScreenId::Menu => self.settings.last_cabinet,
            ScreenId::Library => CabinetId::ALL[self.library.sel],
            ScreenId::Setup => self.setup.cab,
            _ => return,
        };
        let (w, h) = skins::info(id).size;
        let rt = self.previews[id.index()]
            .get_or_insert_with(|| {
                let rt = render_target(w, h);
                rt.texture.set_filter(FilterMode::Nearest);
                rt
            })
            .clone();
        self.render_demo(id, &rt);
    }

    pub fn preview_texture(&self, id: CabinetId) -> Option<Texture2D> {
        self.previews[id.index()]
            .as_ref()
            .map(|rt| rt.texture.clone())
    }

    fn mouse(&self) -> Mouse {
        let t = self.touch.pointer;
        if let Some((x, y)) = t.pos {
            return Mouse {
                pos: self.display.to_logical(x, y),
                moved: t.moved,
                clicked: t.clicked,
                right_clicked: t.right_clicked,
                wheel: t.wheel,
            };
        }
        let k = screen_dpi_scale();
        let (mx, my) = mouse_position();
        let pos = self.display.to_logical(mx * k, my * k);
        let (_, wheel) = mouse_wheel();
        Mouse {
            pos,
            moved: mouse_delta_position() != Vec2::ZERO,
            clicked: is_mouse_button_pressed(MouseButton::Left),
            right_clicked: is_mouse_button_pressed(MouseButton::Right),
            wheel,
        }
    }

    pub fn frame(&mut self, dt: f32) {
        self.time += dt as f64;
        let mut focus = FocusEvents::default();
        macroquad::input::utils::repeat_all_miniquad_input(&mut focus, self.input_sub);
        if focus.lost {
            self.focused = false;
            self.controls.release_all();
            if let Some(ses) = self.session.as_mut() {
                ses.focus_lost(self.settings.pause_on_focus_loss);
            }
        }
        if focus.gained {
            self.focused = true;
        }

        self.update_touch(focus.lost);
        self.controls.poll(&self.settings);
        let other_input = get_last_key_pressed().is_some()
            || mouse_delta_position() != Vec2::ZERO
            || is_mouse_button_pressed(MouseButton::Left)
            || self.controls.pad_active();
        if self.touch.touched {
            self.touch_recent = true;
        } else if other_input {
            self.touch_recent = false;
        }
        self.controls.add_touch(&self.touch.pad);
        self.hotkeys();
        let nav = self.controls.nav(dt);
        let mouse = self.mouse();
        self.update_demos(dt);
        self.update_screen(nav, mouse, dt);
        self.sync_audio();
        if self.settings_dirty
            && self.time - self.last_save > 2.0
            && !matches!(self.screen, ScreenId::Settings | ScreenId::Controls)
        {
            self.save_settings_now();
        }
        if !self.hidden {
            self.draw(dt);
        }
        self.track_perf(dt);
    }

    /// Which touch controls are on screen, given whether the screen is being touched now.
    fn touch_visible(&self, touching: bool) -> Visible {
        let on = match self.settings.touch {
            TouchMode::Off => false,
            TouchMode::Always => true,
            TouchMode::Auto => self.touch_recent || touching,
        };
        let play = self.screen == ScreenId::Play;
        let running = self
            .session
            .as_ref()
            .filter(|_| play)
            .map(|s| (s.state == PlayState::Running, s.game.rules.hard_drop));
        Visible {
            pad: on && running.is_some(),
            drop: on && running == Some((true, true)),
            back: on && !play && self.screen != ScreenId::Menu,
        }
    }

    fn update_touch(&mut self, focus_lost: bool) {
        if !self.touch_hooked {
            self.touch_hooked = platform::install_touch();
        }
        self.touch_events.clear();
        platform::drain_touches(&mut self.touch_events);
        let touching = self
            .touch_events
            .iter()
            .any(|e| e.phase == platform::Phase::Down);
        let (pw, ph) = physical_screen();
        let s = &self.settings;
        self.touch_layout = Layout::new(pw, ph, s.touch_size, s.touch_swap);
        if !matches!(self.screen, ScreenId::Play | ScreenId::Watch) {
            // Menus keep their header strip free: the button covers the logo text there.
            let d = self.display.dest();
            let k = d.h / ui::H;
            self.touch_layout.back = Rect::new(d.x + 4.0 * k, d.y + 3.0 * k, 92.0 * k, 22.0 * k);
        }
        self.touch_vis = self.touch_visible(touching);
        self.touch.update(
            &self.touch_events,
            &self.touch_layout,
            self.touch_vis,
            self.time,
        );
        if focus_lost {
            self.touch.reset();
        }
    }

    fn update_screen(&mut self, nav: Nav, mouse: Mouse, dt: f32) {
        match self.screen {
            ScreenId::Menu => self.update_menu(nav, mouse),
            ScreenId::Library => self.update_library(nav, mouse),
            ScreenId::Setup => self.update_setup(nav, mouse),
            ScreenId::Play => self.update_play(nav, mouse, dt),
            ScreenId::Scores => self.update_scores(nav, mouse),
            ScreenId::Settings => self.update_settings(nav, mouse),
            ScreenId::Controls => self.update_controls(nav, mouse),
            ScreenId::Mods => self.update_mods(nav, mouse),
            ScreenId::Watch => self.update_watch(nav, mouse, dt),
        }
    }

    fn draw(&mut self, dt: f32) {
        let playing = match (self.screen, &self.session, &self.watch) {
            (ScreenId::Play, Some(ses), _) => Some(ses.cab),
            (ScreenId::Watch, _, Some(w)) => Some(w.cab),
            _ => None,
        };
        let (screen_kind, size) = match playing {
            Some(cab) => {
                let info = skins::info(cab);
                (info.screen, info.size)
            }
            _ => (Screen::Crt, (ui::W as u32, ui::H as u32)),
        };
        if playing.is_none() {
            self.prepare_previews();
        }
        self.display.begin(size.0, size.1);
        match self.screen {
            ScreenId::Menu => self.draw_menu(),
            ScreenId::Library => self.draw_library(),
            ScreenId::Setup => self.draw_setup(),
            ScreenId::Play => self.draw_play(),
            ScreenId::Scores => self.draw_scores(),
            ScreenId::Settings => self.draw_settings(),
            ScreenId::Controls => self.draw_controls(),
            ScreenId::Mods => self.draw_mods(),
            ScreenId::Watch => self.draw_watch(),
        }
        let fx = self.fx();
        self.display.present(&fx, screen_kind, dt, self.time);
        self.draw_screen_overlay();
    }

    /// Text drawn on top of the finished picture, at a readable size for the window.
    fn draw_screen_overlay(&mut self) {
        let (pw, ph) = physical_screen();
        let k = (ph / 360.0).floor().max(1.0);
        set_camera(&camera_for(pw, ph, None));
        let p = Painter::new(self.pipe(None), &self.font, self.time);
        let vis = self.touch_visible(false);
        if vis.pad || vis.back {
            let running = self
                .session
                .as_ref()
                .is_some_and(|s| s.state == PlayState::Running);
            touch::draw(
                &p,
                &self.touch_layout,
                &self.touch,
                vis,
                self.settings.touch_opacity,
                running,
            );
        }
        if let Some(w) = self
            .watch
            .as_ref()
            .filter(|_| self.screen == ScreenId::Watch)
        {
            let left = w.hud_until - self.time;
            if left > 0.0 {
                let alpha = left.min(0.5) as f32 * 2.0;
                let s = &self.settings;
                let cycle = if s.watch_cycle { "   CYCLING" } else { "" };
                let lines = [
                    format!(
                        "WATCHING  {}   GAME {}   SPEED {}{cycle}",
                        cabinet_name(w.cab),
                        w.games,
                        s.watch_speed.name()
                    ),
                    "LEFT RIGHT  CABINET    UP DOWN  SPEED    C  CYCLE    ESC  EXIT".to_string(),
                ];
                let width = lines
                    .iter()
                    .map(|l| Painter::text_width(l))
                    .fold(0.0, f32::max);
                let (bw, bh) = ((width + 16.0) * k, 30.0 * k);
                let x = ((pw - bw) / 2.0).round();
                let y = (ph - bh - 8.0 * k).round();
                p.rect_a(x, y, bw, bh, hex(0x0a0c12), 0.85 * alpha);
                p.glyphs(x + 8.0 * k, y + 5.0 * k, &lines[0], ui::AMBER, alpha, k, k);
                p.glyphs(x + 8.0 * k, y + 17.0 * k, &lines[1], ui::DIM, alpha, k, k);
            }
        }
        if let Some((msg, at)) = &self.toast {
            let age = self.time - at;
            if age < 2.5 {
                let w = (Painter::text_width(msg) + 16.0) * k;
                let x = ((pw - w) / 2.0).round();
                let y = 12.0 * k;
                p.rect_a(x, y, w, 16.0 * k, hex(0x0a0c12), 0.88);
                p.frame(x, y, w, 16.0 * k, ui::AMBER);
                p.glyphs(x + 8.0 * k, y + 4.0 * k, msg, ui::AMBER, 1.0, k, k);
            } else {
                self.toast = None;
            }
        }
        if self.settings.captions {
            let mut y = ph - 24.0 * k;
            for (text, at) in self.captions.iter().rev() {
                if self.time - at < 2.0 {
                    let w = (Painter::text_width(text) + 12.0) * k;
                    p.rect_a(8.0 * k, y, w, 12.0 * k, hex(0x000000), 0.8);
                    p.glyphs(
                        14.0 * k,
                        y + 2.0 * k,
                        &format!("[{text}]"),
                        ui::TEXT,
                        1.0,
                        k,
                        k,
                    );
                    y -= 14.0 * k;
                }
            }
        }
        if self.settings.perf_overlay {
            let lines = [
                format!("FPS {:.0}", self.fps),
                format!("FRAME {:.2} MS", self.frame_ms),
                format!("SIM {:.2} HZ", self.ticks_per_sec),
                format!(
                    "SCALE {}X",
                    (self.display.dest().w / self.display.size().0 as f32).floor()
                ),
            ];
            p.rect_a(
                pw - 150.0 * k,
                4.0 * k,
                146.0 * k,
                46.0 * k,
                hex(0x000000),
                0.75,
            );
            for (i, l) in lines.iter().enumerate() {
                p.glyphs(
                    pw - 144.0 * k,
                    (8.0 + i as f32 * 10.0) * k,
                    l,
                    ui::GREEN,
                    1.0,
                    k,
                    k,
                );
            }
        }
    }

    pub fn count_ticks(&mut self, n: u32) {
        self.sim_ticks += n;
    }

    fn track_perf(&mut self, dt: f32) {
        self.sim_window += dt;
        let a = 0.05;
        self.frame_ms = self.frame_ms * (1.0 - a) + dt * 1000.0 * a;
        if self.sim_window >= 1.0 {
            self.ticks_per_sec = self.sim_ticks as f32 / self.sim_window;
            self.fps = 1000.0 / self.frame_ms.max(0.001);
            self.sim_ticks = 0;
            self.sim_window = 0.0;
        }
    }

    pub fn shutdown(&mut self) {
        self.save_settings_now();
    }
}

fn frame_budget(limit: u32, focused: bool) -> Option<Duration> {
    let fps = match (limit, focused) {
        (0, true) => return None,
        (0, false) => 30,
        (l, true) => l,
        (l, false) => l.min(30),
    };
    Some(Duration::from_secs_f64(1.0 / fps as f64))
}

pub async fn run(storage: Storage, settings: Settings) {
    prevent_quit();
    let mut app = App::new(storage, settings);
    let mut last = Instant::now();
    loop {
        let start = Instant::now();
        let dt = start.duration_since(last).as_secs_f32().min(0.25);
        last = start;
        app.hidden = !app.focused && crate::platform::minimized();
        app.frame(dt);
        if app.quit || is_quit_requested() {
            break;
        }
        let budget = if app.hidden {
            Some(Duration::from_millis(50))
        } else {
            frame_budget(app.settings.fps_limit, app.focused)
        };
        if let Some(budget) = budget {
            let spent = start.elapsed();
            if spent < budget {
                std::thread::sleep(budget - spent);
            }
        }
        next_frame().await;
    }
    app.shutdown();
}

pub fn cabinet_name(id: CabinetId) -> &'static str {
    CABINETS[id.index()].name
}
