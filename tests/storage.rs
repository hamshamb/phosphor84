use phosphor84::cabinets::{CABINETS, CabinetId};
use phosphor84::engine::rules::Ranking;
use phosphor84::render::theme::Theme;
use phosphor84::storage::Storage;
use phosphor84::storage::scores::{MAX_RECORDS, Record, ScoreBook, category, civil_date};
use phosphor84::storage::settings::Settings;
use std::fs;
use std::path::PathBuf;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("phosphor84-test-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn record(score: u64, seconds: f64) -> Record {
    Record {
        initials: "AAA".into(),
        score,
        lines: 10,
        start_level: 0,
        end_level: 1,
        seconds,
        clears: [1, 2, 0, 1],
        date: "2026-01-01".into(),
        ruleset: "test/1".into(),
    }
}

#[test]
fn settings_round_trip() {
    let dir = temp_dir("settings");
    let mut store = Storage::at(dir.clone());
    let mut s = Settings {
        theme: Theme::Amber,
        master: 0.35,
        last_cabinet: CabinetId::Super,
        ..Settings::default()
    };
    s.keys[0] = ["A".into(), String::new()];
    store.save_settings(&s).unwrap();
    let loaded = Storage::at(dir.clone()).load_settings();
    assert_eq!(loaded.theme, Theme::Amber);
    assert_eq!(loaded.master, 0.35);
    assert_eq!(loaded.last_cabinet, CabinetId::Super);
    assert_eq!(loaded.keys[0][0], "A");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn missing_files_give_defaults() {
    let dir = temp_dir("missing");
    let mut store = Storage::at(dir.clone());
    assert_eq!(store.load_settings().theme, Settings::default().theme);
    assert!(store.load_scores().boards.is_empty());
    assert!(store.notice.is_none());
}

#[test]
fn corrupt_files_are_set_aside() {
    let dir = temp_dir("corrupt");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("settings.json"), "{ not json").unwrap();
    fs::write(dir.join("scores.json"), [0xff, 0xfe, 0x00]).unwrap();
    let mut store = Storage::at(dir.clone());
    let s = store.load_settings();
    assert_eq!(s.theme, Settings::default().theme);
    assert!(store.notice.is_some());
    let _ = store.load_scores();
    let names: Vec<String> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into())
        .collect();
    assert!(
        names
            .iter()
            .any(|n| n.starts_with("settings.json.corrupt-"))
    );
    assert!(!names.iter().any(|n| n == "settings.json"));
    store.save_settings(&s).unwrap();
    assert!(dir.join("settings.json").exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn partial_settings_fill_in_defaults_and_sanitize() {
    let dir = temp_dir("partial");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("settings.json"),
        r#"{ "master": 7.5, "initials": "ab!cdef", "fps_limit": 3 }"#,
    )
    .unwrap();
    let s = Storage::at(dir.clone()).load_settings();
    assert!(s.master <= 1.0);
    assert_eq!(s.initials.len(), 3);
    assert!(
        s.initials
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == ' ')
    );
    assert_eq!(s.keys, Settings::default().keys);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn atomic_write_leaves_no_temp_file() {
    let dir = temp_dir("atomic");
    let path = dir.join("nested").join("file.json");
    phosphor84::storage::write_atomic(&path, b"one").unwrap();
    phosphor84::storage::write_atomic(&path, b"two").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "two");
    assert!(!path.with_extension("tmp").exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn score_ranking_and_limit() {
    let mut book = ScoreBook::new();
    for s in 1..=30 {
        book.insert("k", Ranking::Score, record(s * 100, 0.0));
    }
    let board = book.board("k");
    assert_eq!(board.len(), MAX_RECORDS);
    assert_eq!(board[0].score, 3000);
    assert!(board.windows(2).all(|w| w[0].score >= w[1].score));
    assert_eq!(book.rank_for("k", Ranking::Score, &record(50, 0.0)), None);
    assert_eq!(
        book.rank_for("k", Ranking::Score, &record(2950, 0.0)),
        Some(1)
    );
}

#[test]
fn time_ranking_prefers_faster() {
    let mut book = ScoreBook::new();
    book.insert("t", Ranking::Time, record(0, 90.0));
    book.insert("t", Ranking::Time, record(0, 60.0));
    book.insert("t", Ranking::Time, record(0, 120.0));
    let secs: Vec<f64> = book.board("t").iter().map(|r| r.seconds).collect();
    assert_eq!(secs, [60.0, 90.0, 120.0]);
}

#[test]
fn scores_round_trip_and_clear() {
    let dir = temp_dir("scores");
    let mut store = Storage::at(dir.clone());
    let mut book = ScoreBook::new();
    book.insert("cartridge/endless", Ranking::Score, record(1200, 0.0));
    book.insert("coinop/endless", Ranking::Score, record(900, 0.0));
    store.save_scores(&book).unwrap();
    let mut loaded = Storage::at(dir.clone()).load_scores();
    assert_eq!(
        loaded.board("cartridge/endless"),
        book.board("cartridge/endless")
    );
    loaded.clear_cabinet("cartridge");
    assert!(loaded.board("cartridge/endless").is_empty());
    assert_eq!(loaded.board("coinop/endless").len(), 1);
    loaded.clear_all();
    assert!(loaded.boards.is_empty());
    let exported = store.export_scores(&book).unwrap();
    assert!(
        fs::read_to_string(exported)
            .unwrap()
            .contains("cartridge/endless")
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn categories_keep_scoring_systems_apart() {
    let cart = &CABINETS[CabinetId::Cartridge.index()];
    let endless = &cart.rules.modes[0];
    assert_eq!(category(cart, endless, 0), category(cart, endless, 9));
    assert_ne!(category(cart, endless, 9), category(cart, endless, 10));
    let keys: std::collections::HashSet<String> = CABINETS
        .iter()
        .flat_map(|c| c.rules.modes.iter().map(move |m| category(c, m, 0)))
        .collect();
    let total: usize = CABINETS.iter().map(|c| c.rules.modes.len()).sum();
    assert_eq!(keys.len(), total);
}

#[test]
fn civil_dates() {
    assert_eq!(civil_date(0), "1970-01-01");
    assert_eq!(civil_date(19723), "2024-01-01");
    assert_eq!(civil_date(20513), "2026-03-01");
}

#[test]
fn game_sizes_shrink_in_whole_steps_and_never_vanish() {
    use phosphor84::render::display::whole_scale;
    // Pocket (160x144) and cartridge (256x224) in 720p and 1080p windows.
    assert_eq!(
        [0, 1, 2, 3].map(|l| whole_scale(1080.0 / 144.0, l)),
        [7.0, 6.0, 5.0, 4.0]
    );
    assert_eq!(
        [0, 1, 2, 3].map(|l| whole_scale(1080.0 / 224.0, l)),
        [4.0, 3.0, 2.0, 1.0]
    );
    assert_eq!(
        [0, 1, 2, 3].map(|l| whole_scale(720.0 / 224.0, l)),
        [3.0, 2.0, 1.0, 1.0]
    );
    assert_eq!(whole_scale(1.2, 3), 1.0);
    assert_eq!(whole_scale(10.0, 99), whole_scale(10.0, 3));
}
