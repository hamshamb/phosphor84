use phosphor84::audio::music;
use phosphor84::cabinets::CabinetId;
use phosphor84::engine::bot::Bot;
use phosphor84::engine::game::{Game, Setup};
use phosphor84::engine::rules::{Goal, Lock, LockInfo, Ranking};
use phosphor84::mods::{self, MAX_FILE_BYTES};
use phosphor84::render::Rgb;
use phosphor84::render::theme::{Theme, gradient};
use phosphor84::storage::Storage;
use std::fs;
use std::path::PathBuf;

const EXAMPLE: &str = include_str!("../mods/example-pack/mod.json");

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("phosphor84-mods-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn error_of(json: &str) -> String {
    mods::validate(json)
        .expect_err("should be rejected")
        .to_lowercase()
}

#[test]
fn example_pack_is_valid() {
    assert_eq!(
        mods::validate(EXAMPLE).unwrap(),
        "2 THEMES, 1 SONG, 2 VARIANTS"
    );
}

#[test]
fn mistakes_are_reported_not_ignored() {
    assert!(error_of(r#"{ "name": "X", "colour": [] }"#).contains("unknown field"));
    assert!(error_of(r#"{ "name": "" }"#).contains("name"));
    assert!(
        error_of(
            r##"{ "name": "X", "themes": [{ "name": "T", "colors": ["#zz0000", "#000000"] }] }"##
        )
        .contains("not a colour")
    );
    assert!(
        error_of(r##"{ "name": "X", "themes": [{ "name": "T", "colors": ["#000000"] }] }"##)
            .contains("theme colours")
    );
    let song = |part: &str| {
        format!(r#"{{ "name": "X", "songs": [{{ "name": "S", "tempo": 8, "parts": [{part}] }}] }}"#)
    };
    assert!(
        error_of(&song(r#"{ "instrument": "kazoo", "score": "C4" }"#))
            .contains("unknown instrument")
    );
    assert!(
        error_of(&song(r#"{ "instrument": "bell", "score": "C4 [ D4" }"#)).contains("never closed")
    );
    assert!(error_of(&song(r#"{ "instrument": "bell", "score": "H9" }"#)).contains("unknown note"));
    let variant = |body: &str| {
        format!(
            r#"{{ "name": "X", "variants": [{{ "name": "V", "base": "cartridge", {body} }}] }}"#
        )
    };
    assert!(error_of(&variant(r#""gravity": [0]"#)).contains("gravity frames"));
    assert!(error_of(&variant(r#""ranking": "time""#)).contains("lines goal"));
    assert!(error_of(&variant(r#""turn": "sideways""#)).contains("both or one"));
    assert!(
        error_of(r#"{ "name": "X", "variants": [{ "name": "V", "base": "toaster" }] }"#)
            .contains("unknown cabinet")
    );
}

#[test]
fn music_parser_returns_errors_instead_of_panicking() {
    for bad in [
        "",
        "]x2",
        "[ C4 ]x0",
        "[ C4 ]x999",
        "C4:0",
        "C4:abc",
        "Q4",
        "[ [ [ [ [ [ [ [ [ [ C4 ]x2 ]x2 ]x2 ]x2 ]x2 ]x2 ]x2 ]x2 ]x2 ]x2",
    ] {
        assert!(music::parse(bad).is_err(), "{bad:?} should fail");
    }
    let (notes, rows) = music::parse("C4:2 . [ E4 G4 ]x2 -").unwrap();
    assert_eq!(rows, 8);
    assert_eq!(notes.len(), 5);
    assert_eq!(notes.last().unwrap().len, 2);
}

#[test]
fn variants_change_only_what_they_override() {
    let variants = mods::variants_of(EXAMPLE).unwrap();
    let turbo = &variants[0];
    let base = CabinetId::Cartridge.cabinet().rules;
    assert_eq!(turbo.cab, CabinetId::Cartridge);
    let r = turbo.rules;
    assert_eq!(r.gravity_at(0, false), 30);
    assert_eq!(r.gravity_at(50, false), 1);
    assert_eq!((r.das_delay, r.das_repeat), (12, 4));
    assert_eq!(r.tick_uhz, base.tick_uhz);
    assert_eq!(r.visible_rows, base.visible_rows);
    assert_eq!(r.kicks, base.kicks);
    assert_eq!(r.lock, base.lock);
    assert_eq!(r.entry_delay_at(0), base.entry_delay_at(0));
    let info = LockInfo {
        lines: 4,
        level_before: 2,
        soft_rows: 5,
        ..LockInfo::default()
    };
    assert_eq!(r.points(&info), 1500 * 3 + 5);
    assert_eq!(base.points(&info), 1200 * 3 + 5);

    let sprint = &variants[1];
    let r = sprint.rules;
    assert_eq!(sprint.cab, CabinetId::Super);
    assert!(r.hard_drop);
    assert_eq!(r.kicks.len(), 3);
    assert_eq!(
        r.lock,
        Lock::Delay {
            frames: 30,
            resets: 8
        }
    );
    assert_eq!(r.modes[0].goal, Goal::Lines(40));
    assert_eq!(r.modes[0].ranking, Ranking::Time);
    assert!(
        r.tune.is_none(),
        "no table overrides, so the cabinet hooks stay in charge"
    );
    assert_ne!(r.modes[0].key, "endless");
}

#[test]
fn variant_games_are_deterministic_and_playable() {
    for variant in mods::variants_of(EXAMPLE).unwrap() {
        let run = || {
            let setup = Setup {
                mode: 0,
                start_level: 0,
                height: 0,
                preview: true,
                heart: false,
                seed: 7,
            };
            let mut game = Game::new(variant.rules, setup);
            let mut bot = Bot::new(7);
            for _ in 0..20_000 {
                if game.is_finished() {
                    break;
                }
                let input = bot.input(&game);
                game.tick(input);
            }
            (game.score, game.lines, game.ticks)
        };
        let first = run();
        assert_eq!(first, run());
        assert!(
            first.1 > 0,
            "{} cleared no lines",
            variant.rules.modes[0].name
        );
    }
}

#[test]
fn gradient_maps_dark_to_first_stop_and_light_to_last() {
    let stops = [Rgb(10, 0, 0), Rgb(0, 100, 0), Rgb(0, 0, 200)];
    assert_eq!(gradient(Rgb(0, 0, 0), &stops, false, 1.0), stops[0]);
    assert_eq!(gradient(Rgb(255, 255, 255), &stops, false, 1.0), stops[2]);
    assert_eq!(gradient(Rgb(255, 255, 255), &stops, true, 1.0), stops[2]);
    assert_eq!(
        gradient(Rgb(40, 50, 60), &stops, false, 0.0),
        Rgb(40, 50, 60)
    );
}

#[test]
fn unknown_or_odd_theme_values_never_break_settings() {
    let dir = temp_dir("theme");
    for (value, expected) in [
        (r#""Amber""#, Theme::Amber),
        (r#""mod:NOT INSTALLED""#, Theme::Original),
        (r#""Nonsense""#, Theme::Original),
        ("42", Theme::Original),
    ] {
        fs::write(
            dir.join("settings.json"),
            format!(r#"{{ "theme": {value}, "master": 0.5 }}"#),
        )
        .unwrap();
        let mut store = Storage::at(dir.clone());
        let s = store.load_settings();
        assert_eq!(s.theme, expected, "{value}");
        assert_eq!(s.master, 0.5, "the rest of the file survives {value}");
        assert!(store.notice.is_none());
    }
    let json = serde_json::to_string(&Theme::GreenPhosphor).unwrap();
    assert_eq!(json, r#""GreenPhosphor""#);
}

#[test]
fn scanning_skips_broken_mods_and_keeps_good_ones() {
    let dir = temp_dir("scan");
    fs::create_dir_all(dir.join("good")).unwrap();
    fs::write(dir.join("good").join("mod.json"), EXAMPLE).unwrap();
    fs::write(dir.join("broken.json"), "{ not json").unwrap();
    fs::write(
        dir.join("huge.json"),
        " ".repeat(MAX_FILE_BYTES as usize + 1),
    )
    .unwrap();
    fs::write(dir.join("notes.txt"), "ignored").unwrap();
    fs::create_dir_all(dir.join("empty-folder")).unwrap();
    let found = mods::scan(vec![dir.clone(), dir.clone(), dir.join("missing")]);
    assert_eq!(
        found.entries.len(),
        3,
        "txt files and folders without mod.json are ignored"
    );
    let ok: Vec<&str> = found
        .entries
        .iter()
        .filter(|e| e.result.is_ok())
        .map(|e| e.name.as_str())
        .collect();
    assert_eq!(ok, ["EXAMPLE PACK"]);
    assert_eq!(found.themes.len(), 2);
    assert_eq!(found.songs.len(), 1);
    assert_eq!(found.variants.len(), 2);
    assert!(found.songs[0].cabinets[CabinetId::Cartridge.index()]);
    assert!(!found.songs[0].cabinets[CabinetId::Phosphor.index()]);
    let huge = found.entries.iter().find(|e| e.name == "HUGE").unwrap();
    assert!(huge.result.as_ref().unwrap_err().contains("KB"));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn the_same_mod_twice_is_refused_the_second_time() {
    let dir = temp_dir("twice");
    fs::write(dir.join("a.json"), EXAMPLE).unwrap();
    fs::write(dir.join("b.json"), EXAMPLE).unwrap();
    let found = mods::scan(vec![dir.clone()]);
    assert!(found.entries[0].result.is_ok());
    assert!(
        found.entries[1]
            .result
            .as_ref()
            .unwrap_err()
            .contains("already exists")
    );
    assert_eq!(found.themes.len(), 2);
    let _ = fs::remove_dir_all(dir);
}
