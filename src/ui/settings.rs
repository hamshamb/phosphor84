use super::{
    AMBER, DIM, GREEN, LINE, Mouse, TEXT, background, confirm_box, footer, header, on_off, panel,
    scroll_to, slider,
};
use crate::app::{App, ScreenId};
use crate::audio::Sfx;
use crate::input::Nav;
use crate::render::font::{ARROW_LEFT, ARROW_RIGHT};
use crate::render::theme::{LcdTint, Theme};
use crate::render::{Painter, hex};
use crate::storage::settings::{CrtPreset, GameSize, Settings, TouchMode};
use macroquad::prelude::{request_new_screen_size, screen_dpi_scale, set_fullscreen};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Item {
    Fullscreen,
    Window,
    IntegerScale,
    PictureSize,
    PixelPerfect,
    Vsync,
    FpsLimit,
    Perf,
    Theme,
    Preset,
    Crt,
    Scanlines,
    ScanStrength,
    Glow,
    GlowStrength,
    Curvature,
    CurveAmount,
    Mask,
    Vignette,
    Bleed,
    Persistence,
    Noise,
    NoiseAmount,
    Imperfections,
    Brightness,
    Contrast,
    Saturation,
    Lcd,
    LcdGrid,
    LcdGhost,
    LcdTint,
    LcdBacklight,
    Master,
    Music,
    Effects,
    MusicOn,
    EffectsOn,
    Mute,
    TerminalBeeps,
    MenuMusic,
    AudioDevice,
    PauseOnFocus,
    PadSwap,
    PadDeadzone,
    TouchShow,
    TouchSize,
    TouchOpacity,
    TouchSwap,
    EditKeys,
    ScoresOn,
    Portable,
    Export,
    ResetScores,
    ResetSettings,
    DataFolder,
    ReducedMotion,
    HighContrast,
    NoFlash,
    LargeText,
    Patterns,
    NoFlicker,
    Captions,
}

use Item::*;

const TABS: [(&str, &[Item]); 6] = [
    (
        "DISPLAY",
        &[
            Fullscreen,
            Window,
            IntegerScale,
            PictureSize,
            PixelPerfect,
            Vsync,
            FpsLimit,
            Perf,
            Theme,
        ],
    ),
    (
        "EFFECTS",
        &[
            Preset,
            Crt,
            Scanlines,
            ScanStrength,
            Glow,
            GlowStrength,
            Curvature,
            CurveAmount,
            Mask,
            Vignette,
            Bleed,
            Persistence,
            Noise,
            NoiseAmount,
            Imperfections,
            Brightness,
            Contrast,
            Saturation,
            Lcd,
            LcdGrid,
            LcdGhost,
            LcdTint,
            LcdBacklight,
        ],
    ),
    (
        "AUDIO",
        &[
            Master,
            Music,
            Effects,
            MusicOn,
            EffectsOn,
            Mute,
            TerminalBeeps,
            MenuMusic,
            AudioDevice,
        ],
    ),
    (
        "CONTROLS",
        &[
            PauseOnFocus,
            PadSwap,
            PadDeadzone,
            TouchShow,
            TouchSize,
            TouchOpacity,
            TouchSwap,
            EditKeys,
        ],
    ),
    (
        "STORAGE",
        &[
            ScoresOn,
            Portable,
            Export,
            ResetScores,
            ResetSettings,
            DataFolder,
        ],
    ),
    (
        "ACCESS",
        &[
            ReducedMotion,
            HighContrast,
            NoFlash,
            LargeText,
            Patterns,
            NoFlicker,
            Captions,
        ],
    ),
];

const WINDOWS: [(u32, u32); 6] = [
    (960, 540),
    (1280, 720),
    (1600, 900),
    (1920, 1080),
    (2560, 1440),
    (3840, 2160),
];
const FPS: [u32; 8] = [0, 30, 60, 75, 120, 144, 165, 240];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Confirm {
    Scores,
    Settings,
}

#[derive(Default)]
pub struct SettingsView {
    pub tab: usize,
    pub sel: usize,
    pub scroll: usize,
    pub confirm: Option<Confirm>,
}

fn label(item: Item) -> &'static str {
    match item {
        Fullscreen => "FULLSCREEN",
        Window => "WINDOW SIZE",
        IntegerScale => "INTEGER SCALING",
        PictureSize => "GAME SIZE",
        PixelPerfect => "PIXEL PERFECT",
        Vsync => "VSYNC",
        FpsLimit => "FRAME LIMIT",
        Perf => "PERFORMANCE OVERLAY",
        Theme => "THEME",
        Preset => "CRT PRESET",
        Crt => "CRT EFFECTS",
        Scanlines => "SCANLINES",
        ScanStrength => "SCANLINE STRENGTH",
        Glow => "PHOSPHOR GLOW",
        GlowStrength => "GLOW STRENGTH",
        Curvature => "SCREEN CURVATURE",
        CurveAmount => "CURVATURE AMOUNT",
        Mask => "PHOSPHOR MASK",
        Vignette => "VIGNETTE",
        Bleed => "COLOUR BLEED",
        Persistence => "PERSISTENCE",
        Noise => "NOISE",
        NoiseAmount => "NOISE AMOUNT",
        Imperfections => "SIGNAL WOBBLE",
        Brightness => "BRIGHTNESS",
        Contrast => "CONTRAST",
        Saturation => "SATURATION",
        Lcd => "LCD EFFECTS",
        LcdGrid => "LCD PIXEL GRID",
        LcdGhost => "LCD GHOSTING",
        LcdTint => "LCD TINT",
        LcdBacklight => "LCD BACKLIGHT",
        Master => "MASTER VOLUME",
        Music => "MUSIC VOLUME",
        Effects => "EFFECTS VOLUME",
        MusicOn => "MUSIC",
        EffectsOn => "SOUND EFFECTS",
        Mute => "MUTE ALL",
        TerminalBeeps => "TERMINAL BEEPS",
        MenuMusic => "MENU MUSIC",
        AudioDevice => "AUDIO DEVICE",
        PauseOnFocus => "PAUSE ON FOCUS LOSS",
        PadSwap => "SWAP PAD A AND B",
        PadDeadzone => "STICK DEADZONE",
        TouchShow => "TOUCH GAMEPAD",
        TouchSize => "TOUCH BUTTON SIZE",
        TouchOpacity => "TOUCH OPACITY",
        TouchSwap => "D-PAD ON RIGHT",
        EditKeys => "EDIT KEY BINDINGS",
        ScoresOn => "SAVE HIGH SCORES",
        Portable => "PORTABLE MODE",
        Export => "EXPORT SCORES AS JSON",
        ResetScores => "RESET ALL SCORES",
        ResetSettings => "RESET ALL SETTINGS",
        DataFolder => "DATA FOLDER",
        ReducedMotion => "REDUCED MOTION",
        HighContrast => "HIGH CONTRAST",
        NoFlash => "NO FLASHING",
        LargeText => "LARGE MENU TEXT",
        Patterns => "PIECE PATTERNS",
        NoFlicker => "NO CRT FLICKER",
        Captions => "SOUND CAPTIONS",
    }
}

fn help(item: Item) -> &'static str {
    match item {
        IntegerScale => "WHOLE-NUMBER SCALING KEEPS EVERY PIXEL THE SAME SIZE.",
        PictureSize => "HOW MUCH OF THE WINDOW THE GAME USES. F9 CYCLES IT IN PLAY.",
        PixelPerfect => "OFF SMOOTHS THE PICTURE INSTEAD OF SHARP PIXELS.",
        Vsync => "TAKES EFFECT THE NEXT TIME THE GAME STARTS.",
        FpsLimit => "CAPS RENDERING. GAME SPEED NEVER CHANGES.",
        Perf => "F3 ALSO TOGGLES IT.",
        Theme => "RECOLOURS CABINETS. RULES AND TIMING DO NOT CHANGE.",
        Preset => "PICKS A SET OF CRT EFFECTS. F5 TOGGLES THEM.",
        Persistence => "AFTERGLOW OF THE TUBE PHOSPHOR.",
        Imperfections => "A RARE SHIMMER BAND, LIKE A WORN SIGNAL.",
        Lcd => "APPLIES TO THE TWO HANDHELD CABINETS.",
        LcdGhost => "SLOW PIXEL RESPONSE OF AN EARLY LCD.",
        TerminalBeeps => "THE TERMINAL CABINET IS SILENT UNLESS THIS IS ON.",
        AudioDevice => "SHOWN AS SILENT WHEN NO OUTPUT DEVICE WAS FOUND.",
        PauseOnFocus => "PAUSES WHEN THE WINDOW LOSES FOCUS.",
        TouchShow => "AUTO SHOWS IT AFTER YOU TOUCH THE SCREEN.",
        TouchSize => "SIZE OF THE ON-SCREEN D-PAD AND BUTTONS.",
        TouchSwap => "FOR LEFT-HANDED PLAY: BUTTONS LEFT, D-PAD RIGHT.",
        Portable => "STORES DATA IN A FOLDER NEXT TO THE GAME.",
        Export => "WRITES A COPY INTO THE DATA FOLDER.",
        HighContrast => "OVERRIDES THE THEME WITH STARK COLOURS.",
        NoFlash => "REMOVES LINE AND LEVEL FLASHES.",
        Patterns => "MARKS EACH PIECE TYPE WITH ITS OWN SYMBOL.",
        NoFlicker => "TURNS OFF NOISE AND SIGNAL WOBBLE.",
        Captions => "SHOWS IMPORTANT SOUNDS AS TEXT.",
        _ => "",
    }
}

fn is_action(item: Item) -> bool {
    matches!(item, EditKeys | Export | ResetScores | ResetSettings)
}

fn value(app: &App, item: Item) -> String {
    let s = &app.settings;
    let c = &s.crt;
    let b = |v: bool| on_off(v).to_string();
    let signed = |v: f32| format!("{:+.0}%", v * 100.0);
    match item {
        Fullscreen => b(s.fullscreen),
        Window => format!("{}X{}", s.window.0, s.window.1),
        IntegerScale => b(s.integer_scale),
        PictureSize => s.game_size.name().into(),
        PixelPerfect => b(s.pixel_perfect),
        Vsync => b(s.vsync),
        FpsLimit => {
            if s.fps_limit == 0 {
                "OFF".into()
            } else {
                s.fps_limit.to_string()
            }
        }
        Perf => b(s.perf_overlay),
        Theme => s.theme.name().into(),
        Preset => s.crt_preset.name().into(),
        Crt => b(c.enabled),
        Scanlines => b(c.scanlines),
        ScanStrength => slider(c.scanline_strength),
        Glow => b(c.glow),
        GlowStrength => slider(c.glow_strength),
        Curvature => b(c.curvature),
        CurveAmount => slider(c.curvature_amount),
        Mask => b(c.mask),
        Vignette => b(c.vignette),
        Bleed => b(c.bleed),
        Persistence => slider(c.persistence),
        Noise => b(c.noise),
        NoiseAmount => slider(c.noise_amount),
        Imperfections => b(c.imperfections),
        Brightness => signed(c.brightness),
        Contrast => format!("{:.0}%", c.contrast * 100.0),
        Saturation => format!("{:.0}%", c.saturation * 100.0),
        Lcd => b(s.lcd.enabled),
        LcdGrid => b(s.lcd.grid),
        LcdGhost => slider(s.lcd.ghosting),
        LcdTint => s.lcd.tint.name().into(),
        LcdBacklight => b(s.lcd.backlight),
        Master => slider(s.master),
        Music => slider(s.music),
        Effects => slider(s.sfx),
        MusicOn => b(s.music_on),
        EffectsOn => b(s.sfx_on),
        Mute => b(s.mute),
        TerminalBeeps => b(s.terminal_audio),
        MenuMusic => b(s.menu_music),
        AudioDevice => {
            if app.audio.available() {
                "OK".into()
            } else {
                "SILENT".into()
            }
        }
        PauseOnFocus => b(s.pause_on_focus_loss),
        PadSwap => b(s.pad_swap),
        PadDeadzone => slider(s.pad_deadzone),
        TouchShow => s.touch.name().into(),
        TouchSize => format!("{:.0}%", s.touch_size * 100.0),
        TouchOpacity => slider(s.touch_opacity),
        TouchSwap => b(s.touch_swap),
        ScoresOn => b(s.scores_enabled),
        Portable => b(app.storage.portable),
        DataFolder => {
            let d = app.storage.dir.display().to_string().to_uppercase();
            if d.len() > 34 {
                format!("...{}", &d[d.len() - 31..])
            } else {
                d
            }
        }
        ReducedMotion => b(s.reduced_motion),
        HighContrast => b(s.high_contrast),
        NoFlash => b(s.no_flash),
        LargeText => {
            if s.large_text {
                "LARGE".into()
            } else {
                "NORMAL".into()
            }
        }
        Patterns => b(s.piece_patterns),
        NoFlicker => b(s.no_flicker),
        Captions => b(s.captions),
        EditKeys | Export | ResetScores | ResetSettings => String::new(),
    }
}

fn step(v: &mut f32, dir: i32, lo: f32, hi: f32, by: f32) {
    *v = ((*v + dir as f32 * by) * 100.0).round() / 100.0;
    *v = v.clamp(lo, hi);
}

fn cycle<T: PartialEq + Copy>(list: &[T], cur: T, dir: i32) -> T {
    let i = list.iter().position(|x| *x == cur).unwrap_or(0) as i32;
    list[(i + dir).rem_euclid(list.len() as i32) as usize]
}

impl App {
    fn adjust_setting(&mut self, item: Item, dir: i32) {
        let s = &mut self.settings;
        let c = &mut s.crt;
        let flip = |v: &mut bool| *v = !*v;
        let mut custom = false;
        match item {
            Fullscreen => {
                flip(&mut s.fullscreen);
                set_fullscreen(s.fullscreen);
            }
            Window => {
                s.window = cycle(&WINDOWS, s.window, dir);
                if !s.fullscreen {
                    let k = screen_dpi_scale();
                    request_new_screen_size(s.window.0 as f32 / k, s.window.1 as f32 / k);
                }
            }
            IntegerScale => flip(&mut s.integer_scale),
            PictureSize => s.game_size = cycle(&GameSize::ALL, s.game_size, dir),
            PixelPerfect => flip(&mut s.pixel_perfect),
            Vsync => flip(&mut s.vsync),
            FpsLimit => s.fps_limit = cycle(&FPS, s.fps_limit, dir),
            Perf => flip(&mut s.perf_overlay),
            Theme => s.theme = cycle(&Theme::all(), s.theme, dir),
            Preset => {
                s.crt_preset = cycle(&CrtPreset::ALL, s.crt_preset, dir);
                s.crt = s.crt_preset.apply(s.crt);
                if s.crt_preset == CrtPreset::GreenTerminal {
                    s.theme = Theme::GreenPhosphor;
                }
            }
            Crt => flip(&mut c.enabled),
            Scanlines => {
                flip(&mut c.scanlines);
                custom = true;
            }
            ScanStrength => step(&mut c.scanline_strength, dir, 0.0, 1.0, 0.05),
            Glow => {
                flip(&mut c.glow);
                custom = true;
            }
            GlowStrength => step(&mut c.glow_strength, dir, 0.0, 1.0, 0.05),
            Curvature => {
                flip(&mut c.curvature);
                custom = true;
            }
            CurveAmount => step(&mut c.curvature_amount, dir, 0.0, 1.0, 0.05),
            Mask => {
                flip(&mut c.mask);
                custom = true;
            }
            Vignette => {
                flip(&mut c.vignette);
                custom = true;
            }
            Bleed => {
                flip(&mut c.bleed);
                custom = true;
            }
            Persistence => step(&mut c.persistence, dir, 0.0, 0.9, 0.05),
            Noise => {
                flip(&mut c.noise);
                custom = true;
            }
            NoiseAmount => step(&mut c.noise_amount, dir, 0.0, 1.0, 0.05),
            Imperfections => {
                flip(&mut c.imperfections);
                custom = true;
            }
            Brightness => step(&mut c.brightness, dir, -0.3, 0.3, 0.02),
            Contrast => step(&mut c.contrast, dir, 0.6, 1.5, 0.05),
            Saturation => step(&mut c.saturation, dir, 0.0, 2.0, 0.1),
            Lcd => flip(&mut s.lcd.enabled),
            LcdGrid => flip(&mut s.lcd.grid),
            LcdGhost => step(&mut s.lcd.ghosting, dir, 0.0, 0.9, 0.05),
            LcdTint => s.lcd.tint = cycle(&LcdTint::ALL, s.lcd.tint, dir),
            LcdBacklight => flip(&mut s.lcd.backlight),
            Master => step(&mut s.master, dir, 0.0, 1.0, 0.05),
            Music => step(&mut s.music, dir, 0.0, 1.0, 0.05),
            Effects => step(&mut s.sfx, dir, 0.0, 1.0, 0.05),
            MusicOn => flip(&mut s.music_on),
            EffectsOn => flip(&mut s.sfx_on),
            Mute => flip(&mut s.mute),
            TerminalBeeps => flip(&mut s.terminal_audio),
            MenuMusic => flip(&mut s.menu_music),
            PauseOnFocus => flip(&mut s.pause_on_focus_loss),
            PadSwap => flip(&mut s.pad_swap),
            PadDeadzone => step(&mut s.pad_deadzone, dir, 0.2, 0.9, 0.05),
            TouchShow => s.touch = cycle(&TouchMode::ALL, s.touch, dir),
            TouchSize => step(&mut s.touch_size, dir, 0.7, 1.5, 0.1),
            TouchOpacity => step(&mut s.touch_opacity, dir, 0.2, 1.0, 0.1),
            TouchSwap => flip(&mut s.touch_swap),
            ScoresOn => flip(&mut s.scores_enabled),
            ReducedMotion => flip(&mut s.reduced_motion),
            HighContrast => flip(&mut s.high_contrast),
            NoFlash => flip(&mut s.no_flash),
            LargeText => flip(&mut s.large_text),
            Patterns => flip(&mut s.piece_patterns),
            NoFlicker => flip(&mut s.no_flicker),
            Captions => flip(&mut s.captions),
            Portable => {
                let on = !self.storage.portable;
                let result = self.storage.set_portable(on, &self.settings, &self.scores);
                match result {
                    Ok(()) => self.toast(if on {
                        "DATA NOW STORED NEXT TO THE GAME"
                    } else {
                        "DATA NOW STORED IN YOUR PROFILE"
                    }),
                    Err(e) => self.toast(&e),
                }
                return;
            }
            AudioDevice | DataFolder | EditKeys | Export | ResetScores | ResetSettings => return,
        }
        if custom && s.crt_preset != CrtPreset::Off {
            s.crt.enabled = true;
        }
        self.mark_dirty();
        self.sfx(Sfx::MenuMove);
    }

    fn activate_setting(&mut self, item: Item) {
        match item {
            EditKeys => {
                self.return_to = ScreenId::Settings;
                self.go(ScreenId::Controls);
            }
            Export => match self.storage.export_scores(&self.scores) {
                Ok(path) => {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_uppercase())
                        .unwrap_or_default();
                    self.toast(&format!("SAVED {name}"));
                }
                Err(e) => self.toast(&e),
            },
            ResetScores => self.settings_view.confirm = Some(Confirm::Scores),
            ResetSettings => self.settings_view.confirm = Some(Confirm::Settings),
            other => self.adjust_setting(other, 1),
        }
    }

    pub fn update_settings(&mut self, nav: Nav, mouse: Mouse) {
        if let Some(confirm) = self.settings_view.confirm {
            if nav.confirm {
                match confirm {
                    Confirm::Scores => {
                        self.scores.clear_all();
                        self.save_scores();
                        self.toast("ALL SCORES RESET");
                    }
                    Confirm::Settings => {
                        let keep = (self.settings.last_cabinet, self.settings.initials.clone());
                        self.settings = Settings {
                            last_cabinet: keep.0,
                            initials: keep.1,
                            ..Settings::default()
                        };
                        self.controls.load_bindings(&self.settings);
                        set_fullscreen(false);
                        self.mark_dirty();
                        self.toast("SETTINGS RESET TO DEFAULTS");
                    }
                }
                self.settings_view.confirm = None;
            } else if nav.back {
                self.settings_view.confirm = None;
            }
            return;
        }
        let rows = self.visible_rows();
        let v = &mut self.settings_view;
        let items = TABS[v.tab].1;
        let mut moved = false;
        if nav.tab {
            v.tab = if nav.shift {
                (v.tab + TABS.len() - 1) % TABS.len()
            } else {
                (v.tab + 1) % TABS.len()
            };
            v.sel = 0;
            v.scroll = 0;
            moved = true;
        }
        let n = TABS[v.tab].1.len();
        if nav.up {
            v.sel = (v.sel + n - 1) % n;
            moved = true;
        }
        if nav.down {
            v.sel = (v.sel + 1) % n;
            moved = true;
        }
        if mouse.wheel != 0.0 {
            v.sel = if mouse.wheel > 0.0 {
                v.sel.saturating_sub(1)
            } else {
                (v.sel + 1).min(n - 1)
            };
        }
        for i in 0..TABS.len() {
            if mouse.clicked && mouse.over(14.0 + i as f32 * 102.0, 32.0, 100.0, 18.0) {
                v.tab = i;
                v.sel = 0;
                v.scroll = 0;
                moved = true;
            }
        }
        v.scroll = scroll_to(v.sel, v.scroll, rows);
        let row_h = if self.settings.large_text { 20.0 } else { 13.0 };
        let mut click = None;
        for r in 0..rows.min(n) {
            let i = v.scroll + r;
            if mouse.over(14.0, 60.0 + r as f32 * row_h, 612.0, row_h) {
                if mouse.moved {
                    v.sel = i;
                }
                if mouse.clicked {
                    v.sel = i;
                    click = Some(1);
                }
                if mouse.right_clicked {
                    v.sel = i;
                    click = Some(-1);
                }
            }
        }
        let item = TABS[self.settings_view.tab]
            .1
            .get(self.settings_view.sel)
            .copied()
            .unwrap_or(items[0]);
        if moved {
            self.sfx(Sfx::MenuMove);
        }
        if nav.left {
            self.adjust_setting(item, -1);
        }
        if nav.right {
            self.adjust_setting(item, 1);
        }
        if nav.confirm {
            self.activate_setting(item);
        }
        match click {
            Some(1) => self.activate_setting(item),
            Some(_) => self.adjust_setting(item, -1),
            None => {}
        }
        if nav.back {
            self.sfx(Sfx::MenuBack);
            let back = self.return_to;
            self.go(if back == ScreenId::Settings {
                ScreenId::Menu
            } else {
                back
            });
        }
    }

    fn visible_rows(&self) -> usize {
        if self.settings.large_text { 11 } else { 18 }
    }

    pub fn draw_settings(&mut self) {
        let p = self.painter(self.pipe(None));
        background(&p);
        header(&p, "SETTINGS", "TAB NEXT PAGE");
        let v = &self.settings_view;
        for (i, (name, _)) in TABS.iter().enumerate() {
            let x = 14.0 + i as f32 * 102.0;
            let sel = i == v.tab;
            p.rect(
                x,
                32.0,
                100.0,
                18.0,
                if sel { hex(0x2a2410) } else { hex(0x131824) },
            );
            p.frame(x, 32.0, 100.0, 18.0, if sel { AMBER } else { LINE });
            p.text_center(x + 50.0, 37.0, name, if sel { AMBER } else { DIM });
        }
        panel(&p, 14.0, 54.0, 612.0, 262.0);
        let large = self.settings.large_text;
        let (k, row_h) = if large { (2.0, 20.0) } else { (1.0, 13.0) };
        let items = TABS[v.tab].1;
        let rows = self.visible_rows();
        for (r, item) in items.iter().enumerate().skip(v.scroll).take(rows) {
            let y = 60.0 + (r - v.scroll) as f32 * row_h;
            let sel = r == v.sel;
            if sel {
                p.rect(16.0, y - 1.0, 608.0, row_h, hex(0x1d2333));
                p.rect(16.0, y - 1.0, 2.0, row_h, AMBER);
            }
            let ty = y + (row_h - 8.0 * k) / 2.0 - 1.0;
            let c = if sel { TEXT } else { DIM };
            p.glyphs(26.0, ty, label(*item), c, 1.0, k, k);
            let val = value(self, *item);
            let shown = if is_action(*item) {
                format!("{ARROW_RIGHT}")
            } else if sel && !matches!(item, AudioDevice | DataFolder) {
                format!("{ARROW_LEFT} {val} {ARROW_RIGHT}")
            } else {
                val
            };
            let w = Painter::text_width(&shown) * k;
            p.glyphs(
                616.0 - w,
                ty,
                &shown,
                if sel { AMBER } else { GREEN },
                1.0,
                k,
                k,
            );
        }
        if items.len() > rows {
            let track = 252.0;
            let bar = track * rows as f32 / items.len() as f32;
            let at = track * v.scroll as f32 / items.len() as f32;
            p.rect(622.0, 58.0 + at, 2.0, bar, LINE);
        }
        let item = items[v.sel.min(items.len() - 1)];
        p.text(22.0, 302.0, help(item), DIM);
        footer(
            &p,
            "UP DOWN SELECT   LEFT RIGHT CHANGE   ENTER TOGGLE   TAB PAGE   ESC BACK",
        );
        if let Some(c) = v.confirm {
            confirm_box(
                &p,
                if c == Confirm::Scores {
                    "ERASE EVERY HIGH SCORE?"
                } else {
                    "RESET EVERY SETTING?"
                },
            );
        }
    }
}
