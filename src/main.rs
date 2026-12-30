#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use macroquad::miniquad::conf::{Icon, Platform};
use macroquad::prelude::Conf;
use phosphor84::storage::Storage;

include!("icon_art.rs");

fn icon() -> Icon {
    let mut icon = Icon {
        small: [0; 16 * 16 * 4],
        medium: [0; 32 * 32 * 4],
        big: [0; 64 * 64 * 4],
    };
    icon.small.copy_from_slice(&icon_rgba(16));
    icon.medium.copy_from_slice(&icon_rgba(32));
    icon.big.copy_from_slice(&icon_rgba(64));
    icon
}

fn window_conf() -> Conf {
    let settings = Storage::locate().load_settings();
    Conf {
        window_title: "PHOSPHOR '84".to_string(),
        window_width: settings.window.0 as i32,
        window_height: settings.window.1 as i32,
        high_dpi: true,
        fullscreen: settings.fullscreen,
        window_resizable: true,
        icon: Some(icon()),
        platform: Platform {
            swap_interval: Some(if settings.vsync { 1 } else { 0 }),
            ..Default::default()
        },
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut storage = Storage::locate();
    phosphor84::mods::init(storage.mod_folders());
    let settings = storage.load_settings();
    phosphor84::app::run(storage, settings).await;
}
