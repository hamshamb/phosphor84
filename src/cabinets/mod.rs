//! Gameplay rules for each cabinet. Presentation lives in `render::skins`.

mod cartridge;
mod coinop;
mod micro;
mod phosphor;
mod pixel;
mod pocket;
mod pocket_color;
mod super94;

use crate::engine::rules::{Goal, Mode, Ranking, Rules};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize, Default)]
pub enum CabinetId {
    #[default]
    Phosphor,
    Micro,
    Pixel,
    CoinOp,
    Cartridge,
    Pocket,
    Super,
    PocketColor,
}

impl CabinetId {
    pub const ALL: [CabinetId; 8] = [
        CabinetId::Phosphor,
        CabinetId::Micro,
        CabinetId::Pixel,
        CabinetId::CoinOp,
        CabinetId::Cartridge,
        CabinetId::Pocket,
        CabinetId::Super,
        CabinetId::PocketColor,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn cabinet(self) -> &'static Cabinet {
        &CABINETS[self.index()]
    }

    pub fn key(self) -> &'static str {
        self.cabinet().key
    }
}

pub struct Cabinet {
    pub id: CabinetId,
    pub key: &'static str,
    pub name: &'static str,
    pub year: u32,
    pub platform: &'static str,
    pub blurb: &'static str,
    pub rules: &'static Rules,
}

pub static CABINETS: [Cabinet; 8] = [
    Cabinet {
        id: CabinetId::Phosphor,
        key: "phosphor84",
        name: "PHOSPHOR '84",
        year: 1984,
        platform: "MONOCHROME TERMINAL",
        blurb: "Green text on a black tube. Bracket pieces turn one way and drop on command. No music.",
        rules: &phosphor::RULES,
    },
    Cabinet {
        id: CabinetId::Micro,
        key: "micro86",
        name: "MICRO '86",
        year: 1986,
        platform: "EARLY DOS COMPUTER",
        blurb: "Four colours and a speaker beep on the 18 Hz system timer. Drop early: pieces pay by height.",
        rules: &micro::RULES,
    },
    Cabinet {
        id: CabinetId::Pixel,
        key: "pixel88",
        name: "PIXEL '88",
        year: 1988,
        platform: "16-COLOUR PC",
        blurb: "Painted backdrops in sixteen colours. Placement scoring rewards a cluttered start.",
        rules: &pixel::RULES,
    },
    Cabinet {
        id: CabinetId::CoinOp,
        key: "coinop89",
        name: "COIN-OP '89",
        year: 1989,
        platform: "ARCADE CABINET",
        blurb: "Bevelled blocks, wall kicks and a short lock delay. Low stacks earn big round bonuses.",
        rules: &coinop::RULES,
    },
    Cabinet {
        id: CabinetId::Cartridge,
        key: "cartridge89",
        name: "CARTRIDGE '89",
        year: 1989,
        platform: "8-BIT CONSOLE",
        blurb: "Strict console rules: no kicks, no lock delay, wall-charged shift and a brutal speed curve.",
        rules: &cartridge::RULES,
    },
    Cabinet {
        id: CabinetId::Pocket,
        key: "pocket89",
        name: "POCKET '89",
        year: 1989,
        platform: "MONOCHROME HANDHELD",
        blurb: "Four shades of green on a tiny LCD. An 18-row well, long line clears and a heart boost.",
        rules: &pocket::RULES,
    },
    Cabinet {
        id: CabinetId::Super,
        key: "super94",
        name: "SUPER '94",
        year: 1994,
        platform: "16-BIT CONSOLE",
        blurb: "Rich colour and animated skies over the console rules, a seven digit counter and steady levels.",
        rules: &super94::RULES,
    },
    Cabinet {
        id: CabinetId::PocketColor,
        key: "pocketcolor98",
        name: "POCKET COLOR '98",
        year: 1998,
        platform: "COLOUR HANDHELD",
        blurb: "Late handheld rules: wall kicks, lock delay and hard drop, plus marathon, rush and sprint modes.",
        rules: &pocket_color::RULES,
    },
];

pub(crate) const ENDLESS: Mode = Mode {
    key: "endless",
    name: "ENDLESS",
    blurb: "Play until the well fills.",
    goal: Goal::Endless,
    ranking: Ranking::Score,
    garbage: false,
    fixed_level: false,
};

pub(crate) const ENDLESS_HEIGHT: Mode = Mode {
    blurb: "Endless, with optional clutter.",
    garbage: true,
    ..ENDLESS
};

pub(crate) const CLEAR_25: Mode = Mode {
    key: "clear25",
    name: "CLEAR 25",
    blurb: "Clear 25 lines at a fixed level.",
    goal: Goal::Lines(25),
    ranking: Ranking::Score,
    garbage: true,
    fixed_level: true,
};

/// Frames per row for the 8-bit console speed curve (60.1 Hz).
pub(crate) fn console_gravity(level: u32) -> u16 {
    const TABLE: [u16; 19] = [
        48, 43, 38, 33, 28, 23, 18, 13, 8, 6, 5, 5, 5, 4, 4, 4, 3, 3, 3,
    ];
    match level {
        0..=18 => TABLE[level as usize],
        19..=28 => 2,
        _ => 1,
    }
}

pub(crate) const LEVELS_0_9: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
pub(crate) const LEVELS_0_19: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
];
