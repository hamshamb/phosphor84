//! Frame cost of every screen and cabinet with vsync off.
//! `cargo run --release --example bench`

use macroquad::miniquad::conf::Platform;
use macroquad::prelude::*;
use phosphor84::app::{App, ScreenId};
use phosphor84::cabinets::CabinetId;
use phosphor84::storage::Storage;
use phosphor84::storage::settings::{CrtPreset, Settings};
use std::time::Instant;

fn conf() -> Conf {
    Conf {
        window_title: "bench".into(),
        window_width: 1920,
        window_height: 1080,
        high_dpi: false,
        platform: Platform {
            swap_interval: Some(0),
            ..Default::default()
        },
        ..Default::default()
    }
}

struct Case {
    name: String,
    screen: ScreenId,
    cab: Option<CabinetId>,
    crt: CrtPreset,
}

#[macroquad::main(conf)]
async fn main() {
    let dir = std::env::temp_dir().join("phosphor84-bench");
    let _ = std::fs::remove_dir_all(&dir);
    let mut app = App::new(Storage::at(dir.clone()), Settings::default());
    app.settings.music_on = false;
    app.settings.sfx_on = false;

    let mut cases = vec![
        Case {
            name: "menu".into(),
            screen: ScreenId::Menu,
            cab: None,
            crt: CrtPreset::Off,
        },
        Case {
            name: "library".into(),
            screen: ScreenId::Library,
            cab: None,
            crt: CrtPreset::Off,
        },
        Case {
            name: "settings".into(),
            screen: ScreenId::Settings,
            cab: None,
            crt: CrtPreset::Off,
        },
    ];
    for id in CabinetId::ALL {
        cases.push(Case {
            name: format!("play {:?}", id),
            screen: ScreenId::Play,
            cab: Some(id),
            crt: CrtPreset::Off,
        });
    }
    for (preset, id) in [
        (CrtPreset::VintageTv, CabinetId::Cartridge),
        (CrtPreset::VintageTv, CabinetId::Super),
        (CrtPreset::VintageTv, CabinetId::PocketColor),
    ] {
        cases.push(Case {
            name: format!("{:?} {:?}", preset, id),
            screen: ScreenId::Play,
            cab: Some(id),
            crt: preset,
        });
    }
    cases.push(Case {
        name: "VintageTv library".into(),
        screen: ScreenId::Library,
        cab: None,
        crt: CrtPreset::VintageTv,
    });

    // Let the demos fill their wells.
    app.go(ScreenId::Library);
    for _ in 0..600 {
        app.frame(1.0 / 60.0);
        next_frame().await;
    }

    phases(&mut app).await;
    println!(
        "{:<28} {:>9} {:>9} {:>9} {:>8}",
        "case", "cpu ms", "cpu p95", "frame ms", "fps"
    );
    for case in &cases {
        app.settings.crt_preset = case.crt;
        app.settings.crt = case.crt.apply(app.settings.crt);
        app.settings.crt.enabled = case.crt != CrtPreset::Off;
        app.session = None;
        if let Some(id) = case.cab {
            app.start_game(id);
            if let Some(s) = app.session.as_mut() {
                s.game = app.demos[id.index()].game.clone();
            }
        }
        app.go(case.screen);
        let mut cpu = Vec::with_capacity(600);
        for _ in 0..60 {
            app.frame(1.0 / 60.0);
            next_frame().await;
        }
        let begin = Instant::now();
        let mut last = Instant::now();
        for _ in 0..600 {
            let t = Instant::now();
            let dt = t.duration_since(last).as_secs_f32();
            last = t;
            app.frame(dt.clamp(0.0001, 0.25));
            cpu.push(t.elapsed().as_secs_f64() * 1000.0);
            next_frame().await;
        }
        let wall = begin.elapsed().as_secs_f64() * 1000.0 / 600.0;
        cpu.sort_by(f64::total_cmp);
        let mean = cpu.iter().sum::<f64>() / cpu.len() as f64;
        println!(
            "{:<28} {:>9.3} {:>9.3} {:>9.3} {:>8.0}",
            case.name,
            mean,
            cpu[cpu.len() * 95 / 100],
            wall,
            1000.0 / wall
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

async fn phases(app: &mut App) {
    let n = 600;
    let begin = Instant::now();
    for _ in 0..n {
        clear_background(BLACK);
        next_frame().await;
    }
    println!(
        "empty frame (clear + swap): {:.3} ms",
        begin.elapsed().as_secs_f64() * 1000.0 / n as f64
    );
    println!("{:<14} {:>12} {:>12}", "skin", "draw cpu ms", "with gpu ms");
    for id in CabinetId::ALL {
        let (w, h) = phosphor84::render::skins::info(id).size;
        let rt = render_target(w, h);
        let mut cpu = 0.0;
        let begin = Instant::now();
        for _ in 0..n {
            let t = Instant::now();
            app.render_demo(id, &rt);
            cpu += t.elapsed().as_secs_f64();
            set_default_camera();
            next_frame().await;
        }
        println!(
            "{:<14} {:>12.3} {:>12.3}",
            format!("{id:?}"),
            cpu * 1000.0 / n as f64,
            begin.elapsed().as_secs_f64() * 1000.0 / n as f64
        );
    }
}
