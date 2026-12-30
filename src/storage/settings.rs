use crate::cabinets::CabinetId;
pub use crate::render::theme::LcdTint;
use crate::render::theme::Theme;
use serde::{Deserialize, Serialize};

pub const SETTINGS_VERSION: u32 = 1;

/// How fast the bot plays in watch mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum WatchSpeed {
    Slow,
    #[default]
    Normal,
    Fast,
    Max,
}

impl WatchSpeed {
    pub const ALL: [WatchSpeed; 4] = [
        WatchSpeed::Slow,
        WatchSpeed::Normal,
        WatchSpeed::Fast,
        WatchSpeed::Max,
    ];

    pub fn name(self) -> &'static str {
        match self {
            WatchSpeed::Slow => "SLOW",
            WatchSpeed::Normal => "NORMAL",
            WatchSpeed::Fast => "FAST",
            WatchSpeed::Max => "MAX",
        }
    }

    pub fn pace(self) -> crate::engine::bot::Pace {
        use crate::engine::bot::Pace;
        match self {
            WatchSpeed::Slow => Pace { tap: 12, think: 30 },
            WatchSpeed::Normal => Pace { tap: 6, think: 12 },
            WatchSpeed::Fast => Pace { tap: 3, think: 2 },
            WatchSpeed::Max => Pace { tap: 1, think: 0 },
        }
    }
}

/// How much of the window the game picture may use. It always stays centred.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum GameSize {
    Fill,
    #[default]
    Large,
    Medium,
    Small,
}

impl GameSize {
    pub const ALL: [GameSize; 4] = [
        GameSize::Fill,
        GameSize::Large,
        GameSize::Medium,
        GameSize::Small,
    ];

    pub fn name(self) -> &'static str {
        match self {
            GameSize::Fill => "FILL",
            GameSize::Large => "LARGE",
            GameSize::Medium => "MEDIUM",
            GameSize::Small => "SMALL",
        }
    }

    /// 0 for fill, counting up as the picture gets smaller.
    pub fn level(self) -> usize {
        self as usize
    }
}

/// When the on-screen gamepad shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum TouchMode {
    /// After the screen is touched, until a key, mouse or gamepad is used.
    #[default]
    Auto,
    Always,
    Off,
}

impl TouchMode {
    pub const ALL: [TouchMode; 3] = [TouchMode::Auto, TouchMode::Always, TouchMode::Off];

    pub fn name(self) -> &'static str {
        match self {
            TouchMode::Auto => "AUTO",
            TouchMode::Always => "ALWAYS",
            TouchMode::Off => "OFF",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Crt {
    pub enabled: bool,
    pub scanlines: bool,
    pub scanline_strength: f32,
    pub glow: bool,
    pub glow_strength: f32,
    pub curvature: bool,
    pub curvature_amount: f32,
    pub mask: bool,
    pub vignette: bool,
    pub bleed: bool,
    pub persistence: f32,
    pub noise: bool,
    pub noise_amount: f32,
    pub imperfections: bool,
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
}

impl Default for Crt {
    fn default() -> Self {
        CrtPreset::Professional.apply(Crt::off())
    }
}

impl Crt {
    fn off() -> Crt {
        Crt {
            enabled: false,
            scanlines: false,
            scanline_strength: 0.5,
            glow: false,
            glow_strength: 0.5,
            curvature: false,
            curvature_amount: 0.4,
            mask: false,
            vignette: false,
            bleed: false,
            persistence: 0.0,
            noise: false,
            noise_amount: 0.3,
            imperfections: false,
            brightness: 0.0,
            contrast: 1.0,
            saturation: 1.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum CrtPreset {
    Off,
    Clean,
    Professional,
    VintageTv,
    Arcade,
    DosMonitor,
    GreenTerminal,
}

impl CrtPreset {
    pub const ALL: [CrtPreset; 7] = [
        CrtPreset::Off,
        CrtPreset::Clean,
        CrtPreset::Professional,
        CrtPreset::VintageTv,
        CrtPreset::Arcade,
        CrtPreset::DosMonitor,
        CrtPreset::GreenTerminal,
    ];

    pub fn name(self) -> &'static str {
        match self {
            CrtPreset::Off => "OFF",
            CrtPreset::Clean => "CLEAN CRT",
            CrtPreset::Professional => "PRO MONITOR",
            CrtPreset::VintageTv => "VINTAGE TV",
            CrtPreset::Arcade => "ARCADE CABINET",
            CrtPreset::DosMonitor => "DOS MONITOR",
            CrtPreset::GreenTerminal => "GREEN TERMINAL",
        }
    }

    pub fn apply(self, base: Crt) -> Crt {
        let mut c = Crt {
            brightness: base.brightness,
            contrast: base.contrast,
            saturation: base.saturation,
            ..Crt::off()
        };
        match self {
            CrtPreset::Off => {}
            CrtPreset::Clean => {
                c.enabled = true;
                c.scanlines = true;
                c.scanline_strength = 0.3;
            }
            CrtPreset::Professional => {
                c.enabled = true;
                c.scanlines = true;
                c.scanline_strength = 0.45;
                c.glow = true;
                c.glow_strength = 0.4;
                c.vignette = true;
            }
            CrtPreset::VintageTv => {
                c.enabled = true;
                c.scanlines = true;
                c.scanline_strength = 0.6;
                c.glow = true;
                c.glow_strength = 0.6;
                c.curvature = true;
                c.curvature_amount = 0.6;
                c.mask = true;
                c.vignette = true;
                c.bleed = true;
                c.persistence = 0.25;
                c.noise = true;
                c.noise_amount = 0.35;
                c.imperfections = true;
            }
            CrtPreset::Arcade => {
                c.enabled = true;
                c.scanlines = true;
                c.scanline_strength = 0.55;
                c.glow = true;
                c.glow_strength = 0.7;
                c.curvature = true;
                c.curvature_amount = 0.35;
                c.mask = true;
                c.vignette = true;
            }
            CrtPreset::DosMonitor => {
                c.enabled = true;
                c.scanlines = true;
                c.scanline_strength = 0.4;
                c.glow = true;
                c.glow_strength = 0.3;
                c.curvature = true;
                c.curvature_amount = 0.2;
                c.vignette = true;
            }
            CrtPreset::GreenTerminal => {
                c.enabled = true;
                c.scanlines = true;
                c.scanline_strength = 0.5;
                c.glow = true;
                c.glow_strength = 0.8;
                c.curvature = true;
                c.curvature_amount = 0.3;
                c.vignette = true;
                c.persistence = 0.45;
            }
        }
        c
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Lcd {
    pub enabled: bool,
    pub grid: bool,
    pub ghosting: f32,
    pub tint: LcdTint,
    pub backlight: bool,
}

impl Default for Lcd {
    fn default() -> Self {
        Lcd {
            enabled: true,
            grid: true,
            ghosting: 0.35,
            tint: LcdTint::Original,
            backlight: false,
        }
    }
}

/// Last choices on each cabinet's setup screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SetupPrefs {
    pub mode: usize,
    pub start: usize,
    pub height: u32,
    pub preview: Option<bool>,
    pub heart: bool,
    /// Index into the cabinet's track list; `None` is silence.
    pub track: Option<usize>,
}

impl Default for SetupPrefs {
    fn default() -> Self {
        Self {
            mode: 0,
            start: 0,
            height: 0,
            preview: None,
            heart: false,
            track: Some(0),
        }
    }
}

pub const ACTIONS: usize = 8;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub version: u32,
    pub fullscreen: bool,
    pub window: (u32, u32),
    pub integer_scale: bool,
    pub game_size: GameSize,
    pub pixel_perfect: bool,
    pub vsync: bool,
    pub fps_limit: u32,
    pub perf_overlay: bool,
    pub theme: Theme,
    pub crt_preset: CrtPreset,
    pub crt: Crt,
    pub lcd: Lcd,
    pub master: f32,
    pub music: f32,
    pub sfx: f32,
    pub music_on: bool,
    pub sfx_on: bool,
    pub mute: bool,
    pub terminal_audio: bool,
    pub menu_music: bool,
    pub keys: [[String; 2]; ACTIONS],
    pub pad_swap: bool,
    pub pad_deadzone: f32,
    pub touch: TouchMode,
    pub touch_size: f32,
    pub touch_opacity: f32,
    pub touch_swap: bool,
    pub pause_on_focus_loss: bool,
    pub scores_enabled: bool,
    pub reduced_motion: bool,
    pub high_contrast: bool,
    pub no_flash: bool,
    pub large_text: bool,
    pub piece_patterns: bool,
    pub no_flicker: bool,
    pub captions: bool,
    pub last_cabinet: CabinetId,
    pub watch_cabinet: CabinetId,
    pub watch_speed: WatchSpeed,
    /// Move to the next cabinet after each watched game.
    pub watch_cycle: bool,
    pub setups: [SetupPrefs; 8],
    pub initials: String,
}

pub fn default_keys() -> [[String; 2]; ACTIONS] {
    let k = |a: &str, b: &str| [a.to_string(), b.to_string()];
    [
        k("LEFT", ""),
        k("RIGHT", ""),
        k("DOWN", ""),
        k("UP", "X"),
        k("Z", ""),
        k("SPACE", ""),
        k("P", "ESCAPE"),
        k("R", ""),
    ]
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            version: SETTINGS_VERSION,
            fullscreen: false,
            window: (1280, 720),
            integer_scale: true,
            game_size: GameSize::Large,
            pixel_perfect: true,
            vsync: true,
            fps_limit: 0,
            perf_overlay: false,
            theme: Theme::Original,
            crt_preset: CrtPreset::Professional,
            crt: Crt::default(),
            lcd: Lcd::default(),
            master: 0.8,
            music: 0.7,
            sfx: 0.8,
            music_on: true,
            sfx_on: true,
            mute: false,
            terminal_audio: false,
            menu_music: true,
            keys: default_keys(),
            pad_swap: false,
            pad_deadzone: 0.5,
            touch: TouchMode::Auto,
            touch_size: 1.0,
            touch_opacity: 0.6,
            touch_swap: false,
            pause_on_focus_loss: true,
            scores_enabled: true,
            reduced_motion: false,
            high_contrast: false,
            no_flash: false,
            large_text: false,
            piece_patterns: false,
            no_flicker: false,
            captions: false,
            last_cabinet: CabinetId::Cartridge,
            watch_cabinet: CabinetId::Super,
            watch_speed: WatchSpeed::Normal,
            watch_cycle: false,
            setups: [SetupPrefs::default(); 8],
            initials: "AAA".to_string(),
        }
    }
}

impl Settings {
    /// Repairs values a hand-edited or older file might carry.
    pub fn sanitize(&mut self) {
        let clamp01 = |v: &mut f32| {
            *v = if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                0.5
            }
        };
        for v in [
            &mut self.master,
            &mut self.music,
            &mut self.sfx,
            &mut self.pad_deadzone,
            &mut self.lcd.ghosting,
        ] {
            clamp01(v);
        }
        let c = &mut self.crt;
        for v in [
            &mut c.scanline_strength,
            &mut c.glow_strength,
            &mut c.curvature_amount,
            &mut c.persistence,
            &mut c.noise_amount,
        ] {
            clamp01(v);
        }
        c.brightness = if c.brightness.is_finite() {
            c.brightness.clamp(-0.3, 0.3)
        } else {
            0.0
        };
        c.contrast = if c.contrast.is_finite() {
            c.contrast.clamp(0.6, 1.5)
        } else {
            1.0
        };
        c.saturation = if c.saturation.is_finite() {
            c.saturation.clamp(0.0, 2.0)
        } else {
            1.0
        };
        let fit =
            |v: f32, lo: f32, hi: f32, def: f32| if v.is_finite() { v.clamp(lo, hi) } else { def };
        self.touch_size = fit(self.touch_size, 0.7, 1.5, 1.0);
        self.touch_opacity = fit(self.touch_opacity, 0.2, 1.0, 0.6);
        self.window = (
            self.window.0.clamp(640, 7680),
            self.window.1.clamp(360, 4320),
        );
        self.initials = clean_initials(&self.initials);
        self.version = SETTINGS_VERSION;
    }
}

pub fn clean_initials(s: &str) -> String {
    let mut out: String = s
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .take(3)
        .collect();
    while out.len() < 3 {
        out.push('A');
    }
    out
}
