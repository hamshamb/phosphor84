use super::Rgb;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Visual themes recolour whatever a cabinet draws. They never touch gameplay.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Theme {
    #[default]
    Original,
    Console8,
    HandheldGreen,
    HandheldGray,
    HandheldColor,
    Ega16,
    ArcadeNeon,
    Retro16,
    Amber,
    GreenPhosphor,
    HighContrast,
    Monochrome,
    Midnight,
    /// A theme from a mod, by its index in the loaded mod themes.
    Custom(u16),
}

impl Theme {
    pub const BUILT_IN: [Theme; 13] = [
        Theme::Original,
        Theme::Console8,
        Theme::HandheldGreen,
        Theme::HandheldGray,
        Theme::HandheldColor,
        Theme::Ega16,
        Theme::ArcadeNeon,
        Theme::Retro16,
        Theme::Amber,
        Theme::GreenPhosphor,
        Theme::HighContrast,
        Theme::Monochrome,
        Theme::Midnight,
    ];

    /// Built-in themes followed by any from mods.
    pub fn all() -> Vec<Theme> {
        let custom = crate::mods::get().themes.len().min(u16::MAX as usize);
        Self::BUILT_IN
            .into_iter()
            .chain((0..custom).map(|i| Theme::Custom(i as u16)))
            .collect()
    }

    /// The name stored in the settings file. Mod themes are saved by name so that adding
    /// or removing other mods does not change which one is picked.
    fn key(self) -> String {
        match self {
            Theme::Custom(i) => format!("mod:{}", self.name_of_custom(i)),
            other => format!("{other:?}"),
        }
    }

    fn from_key(key: &str) -> Theme {
        if let Some(name) = key.strip_prefix("mod:") {
            let themes = &crate::mods::get().themes;
            return themes
                .iter()
                .position(|t| t.name == name)
                .map_or(Theme::Original, |i| Theme::Custom(i as u16));
        }
        Self::BUILT_IN
            .into_iter()
            .find(|t| format!("{t:?}") == key)
            .unwrap_or_default()
    }

    fn name_of_custom(self, i: u16) -> &'static str {
        crate::mods::get()
            .themes
            .get(i as usize)
            .map_or("MISSING MOD THEME", |t| t.name.as_str())
    }

    pub fn name(self) -> &'static str {
        match self {
            Theme::Custom(i) => self.name_of_custom(i),
            Theme::Original => "ORIGINAL CABINET",
            Theme::Console8 => "8-BIT CONSOLE",
            Theme::HandheldGreen => "HANDHELD GREEN",
            Theme::HandheldGray => "HANDHELD GREY",
            Theme::HandheldColor => "HANDHELD COLOUR",
            Theme::Ega16 => "16-COLOUR PC",
            Theme::ArcadeNeon => "ARCADE NEON",
            Theme::Retro16 => "16-BIT RETRO",
            Theme::Amber => "AMBER TERMINAL",
            Theme::GreenPhosphor => "GREEN PHOSPHOR",
            Theme::HighContrast => "HIGH CONTRAST",
            Theme::Monochrome => "MONOCHROME",
            Theme::Midnight => "MIDNIGHT",
        }
    }

    pub fn apply(self, c: Rgb) -> Rgb {
        match self {
            Theme::Custom(i) => match crate::mods::get().themes.get(i as usize) {
                Some(t) => gradient(c, &t.stops, t.smooth, t.strength),
                None => c,
            },
            Theme::Original => c,
            Theme::Console8 => quantize(saturate(c, 1.1), 4),
            Theme::HandheldGreen => ramp4(c, &GREEN_LCD),
            Theme::HandheldGray => ramp4(c, &GREY_LCD),
            Theme::HandheldColor => {
                let s = saturate(c, 1.15);
                let lifted = Rgb(lift(s.0), lift(s.1), lift(s.2));
                quantize(lifted, 32)
            }
            Theme::Ega16 => nearest(c, &EGA),
            Theme::ArcadeNeon => {
                let s = saturate(c, 1.6);
                let l = luma(c);
                if l < 0.18 { scale(s, 0.35) } else { s }
            }
            Theme::Retro16 => quantize(saturate(c, 1.2), 32),
            Theme::Amber => smooth_ramp(
                c,
                Rgb(0x14, 0x08, 0x00),
                Rgb(0xff, 0xb0, 0x00),
                Rgb(0xff, 0xe8, 0xb8),
            ),
            Theme::GreenPhosphor => smooth_ramp(
                c,
                Rgb(0x02, 0x10, 0x06),
                Rgb(0x33, 0xff, 0x66),
                Rgb(0xd0, 0xff, 0xdc),
            ),
            Theme::HighContrast => high_contrast(c),
            Theme::Monochrome => {
                let v = (luma(c) * 255.0) as u8;
                Rgb(v, v, v)
            }
            Theme::Midnight => {
                let l = luma(c);
                let tint = saturate(c, 0.5);
                mix(
                    Rgb((40.0 * l) as u8, (30.0 * l) as u8, (90.0 * l + 10.0) as u8),
                    tint,
                    l * 0.8,
                )
            }
        }
    }
}

impl Serialize for Theme {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.key())
    }
}

impl<'de> Deserialize<'de> for Theme {
    /// Anything unrecognised becomes the original theme instead of failing the whole file.
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            Name(String),
            Other(serde::de::IgnoredAny),
        }
        Ok(match Raw::deserialize(d)? {
            Raw::Name(key) => Theme::from_key(&key),
            Raw::Other(_) => Theme::Original,
        })
    }
}

/// Maps brightness onto `stops`, darkest first: in steps, or blended between stops when
/// `smooth`. `strength` mixes the result back towards the original colour.
pub fn gradient(c: Rgb, stops: &[Rgb], smooth: bool, strength: f32) -> Rgb {
    let n = stops.len();
    if n == 0 {
        return c;
    }
    let l = luma(c).clamp(0.0, 1.0);
    let mapped = if smooth && n > 1 {
        let x = l * (n - 1) as f32;
        let i = (x.floor() as usize).min(n - 2);
        mix(stops[i], stops[i + 1], x - i as f32)
    } else {
        stops[((l * n as f32) as usize).min(n - 1)]
    };
    mix(c, mapped, strength)
}

const GREEN_LCD: [Rgb; 4] = [
    Rgb(0x1c, 0x2b, 0x12),
    Rgb(0x3f, 0x5a, 0x24),
    Rgb(0x7d, 0x9a, 0x3a),
    Rgb(0xb5, 0xc7, 0x6a),
];
const GREY_LCD: [Rgb; 4] = [
    Rgb(0x22, 0x22, 0x20),
    Rgb(0x5a, 0x5a, 0x52),
    Rgb(0x9a, 0x9a, 0x8e),
    Rgb(0xd2, 0xd2, 0xc4),
];

pub const EGA: [Rgb; 16] = [
    Rgb(0x00, 0x00, 0x00),
    Rgb(0x00, 0x00, 0xaa),
    Rgb(0x00, 0xaa, 0x00),
    Rgb(0x00, 0xaa, 0xaa),
    Rgb(0xaa, 0x00, 0x00),
    Rgb(0xaa, 0x00, 0xaa),
    Rgb(0xaa, 0x55, 0x00),
    Rgb(0xaa, 0xaa, 0xaa),
    Rgb(0x55, 0x55, 0x55),
    Rgb(0x55, 0x55, 0xff),
    Rgb(0x55, 0xff, 0x55),
    Rgb(0x55, 0xff, 0xff),
    Rgb(0xff, 0x55, 0x55),
    Rgb(0xff, 0x55, 0xff),
    Rgb(0xff, 0xff, 0x55),
    Rgb(0xff, 0xff, 0xff),
];

pub fn luma(c: Rgb) -> f32 {
    (0.299 * c.0 as f32 + 0.587 * c.1 as f32 + 0.114 * c.2 as f32) / 255.0
}

fn quantize(c: Rgb, levels: u32) -> Rgb {
    let q = |v: u8| {
        let step = 255.0 / (levels - 1) as f32;
        ((v as f32 / step).round() * step) as u8
    };
    Rgb(q(c.0), q(c.1), q(c.2))
}

pub fn saturate(c: Rgb, amount: f32) -> Rgb {
    let l = luma(c) * 255.0;
    let s = |v: u8| (l + (v as f32 - l) * amount).clamp(0.0, 255.0) as u8;
    Rgb(s(c.0), s(c.1), s(c.2))
}

fn scale(c: Rgb, k: f32) -> Rgb {
    Rgb(
        (c.0 as f32 * k) as u8,
        (c.1 as f32 * k) as u8,
        (c.2 as f32 * k) as u8,
    )
}

fn lift(v: u8) -> u8 {
    (((v as f32 / 255.0).powf(0.85)) * 235.0 + 12.0) as u8
}

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Rgb(m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

fn ramp4(c: Rgb, ramp: &[Rgb; 4]) -> Rgb {
    let i = ((luma(c) * 4.0) as usize).min(3);
    ramp[i]
}

fn smooth_ramp(c: Rgb, dark: Rgb, mid: Rgb, bright: Rgb) -> Rgb {
    let l = luma(c);
    if l < 0.6 {
        mix(dark, mid, l / 0.6)
    } else {
        mix(mid, bright, (l - 0.6) / 0.4)
    }
}

fn nearest(c: Rgb, palette: &[Rgb]) -> Rgb {
    let dist = |p: &Rgb| {
        let d = |a: u8, b: u8| (a as i32 - b as i32).pow(2);
        2 * d(c.0, p.0) + 4 * d(c.1, p.1) + 3 * d(c.2, p.2)
    };
    *palette.iter().min_by_key(|p| dist(p)).unwrap_or(&c)
}

fn high_contrast(c: Rgb) -> Rgb {
    let max = c.0.max(c.1).max(c.2) as f32;
    let min = c.0.min(c.1).min(c.2) as f32;
    let l = luma(c);
    if max - min < 40.0 {
        return if l < 0.45 {
            Rgb(0, 0, 0)
        } else {
            Rgb(255, 255, 255)
        };
    }
    let k = 255.0 / max.max(1.0);
    let s = |v: u8| {
        if (v as f32) < min + (max - min) * 0.5 {
            0
        } else {
            (v as f32 * k) as u8
        }
    };
    Rgb(s(c.0), s(c.1), s(c.2))
}

/// Brightness, contrast and saturation applied after the theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grade {
    pub brightness: f32,
    pub contrast: f32,
    pub saturation: f32,
}

impl Default for Grade {
    fn default() -> Self {
        Grade {
            brightness: 0.0,
            contrast: 1.0,
            saturation: 1.0,
        }
    }
}

impl Grade {
    pub fn is_neutral(&self) -> bool {
        *self == Grade::default()
    }

    pub fn apply(&self, c: Rgb) -> Rgb {
        if self.is_neutral() {
            return c;
        }
        let c = saturate(c, self.saturation);
        let f = |v: u8| {
            let x = v as f32 / 255.0;
            (((x - 0.5) * self.contrast + 0.5 + self.brightness).clamp(0.0, 1.0) * 255.0) as u8
        };
        Rgb(f(c.0), f(c.1), f(c.2))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_is_identity_and_handheld_uses_four_shades() {
        let c = Rgb(12, 200, 99);
        assert_eq!(Theme::Original.apply(c), c);
        let mut shades = std::collections::HashSet::new();
        for v in (0..=255).step_by(5) {
            shades.insert(Theme::HandheldGreen.apply(Rgb(v, v, v)));
        }
        assert_eq!(shades.len(), 4);
        assert!(EGA.contains(&Theme::Ega16.apply(Rgb(250, 10, 10))));
    }
}

/// Screen tint for the handheld LCD cabinets, applied after the theme.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum LcdTint {
    #[default]
    Original,
    PocketGrey,
    Light,
    Colour,
}

const TEAL_LCD: [Rgb; 4] = [
    Rgb(0x0e, 0x2a, 0x30),
    Rgb(0x2a, 0x6a, 0x70),
    Rgb(0x68, 0xb8, 0xb0),
    Rgb(0xbc, 0xf0, 0xe0),
];

impl LcdTint {
    pub const ALL: [LcdTint; 4] = [
        LcdTint::Original,
        LcdTint::PocketGrey,
        LcdTint::Light,
        LcdTint::Colour,
    ];

    pub fn name(self) -> &'static str {
        match self {
            LcdTint::Original => "ORIGINAL",
            LcdTint::PocketGrey => "POCKET GREY",
            LcdTint::Light => "BACKLIT TEAL",
            LcdTint::Colour => "WARM COLOUR",
        }
    }

    pub fn apply(self, c: Rgb) -> Rgb {
        match self {
            LcdTint::Original => c,
            LcdTint::PocketGrey => ramp4(c, &GREY_LCD),
            LcdTint::Light => ramp4(c, &TEAL_LCD),
            LcdTint::Colour => {
                let s = saturate(c, 0.85);
                mix(s, Rgb(0xff, 0xe8, 0xc0), 0.12)
            }
        }
    }
}
