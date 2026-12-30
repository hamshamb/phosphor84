use phosphor84::cabinets::{CABINETS, CabinetId};
use phosphor84::engine::bot::Bot;
use phosphor84::engine::game::{Game, Setup};
use phosphor84::engine::rules::Goal;

struct Run {
    pieces: u32,
    lines: u32,
    clears: [u32; 4],
    over: bool,
}

/// Plays one endless game on `id` from level 0 until it ends or `max_pieces` are placed.
fn play(id: CabinetId, seed: u64, max_pieces: u32) -> Run {
    let rules = id.cabinet().rules;
    let mode = rules
        .modes
        .iter()
        .position(|m| m.goal == Goal::Endless)
        .unwrap_or(0);
    let setup = Setup {
        seed,
        mode,
        preview: true,
        ..Setup::default()
    };
    let mut g = Game::new(rules, setup);
    let mut bot = Bot::new(seed);
    while !g.is_finished() && g.stats.pieces.iter().sum::<u32>() < max_pieces {
        let i = bot.input(&g);
        g.tick(i);
    }
    Run {
        pieces: g.stats.pieces.iter().sum(),
        lines: g.lines,
        clears: g.stats.clears,
        over: g.is_finished(),
    }
}

#[test]
fn bot_clears_lines_and_survives_on_every_cabinet() {
    for cab in &CABINETS {
        let mut pieces = 0;
        let mut lines = 0;
        for seed in 1..=4 {
            let r = play(cab.id, seed, 300);
            pieces += r.pieces;
            lines += r.lines;
        }
        assert!(
            pieces >= 4 * 150,
            "{}: {pieces} pieces in 4 games",
            cab.name
        );
        assert!(lines >= 4 * 50, "{}: {lines} lines in 4 games", cab.name);
    }
}

#[test]
fn bot_builds_for_four_line_clears() {
    // The old bot got about 1% of its lines from four-line clears.
    let (mut lines, mut fours) = (0, 0);
    for seed in 1..=4 {
        let r = play(CabinetId::Super, seed, 300);
        lines += r.lines;
        fours += r.clears[3];
    }
    assert!(
        fours * 4 * 5 >= lines,
        "at least a fifth of lines from four-line clears: {fours} of {lines} lines"
    );
}

/// `cargo test --release --test bot report -- --ignored --nocapture`
#[test]
#[ignore]
fn report() {
    for cab in &CABINETS {
        let (mut pieces, mut lines, mut over) = (0, 0, 0);
        let mut clears = [0u32; 4];
        let games = 8;
        for seed in 1..=games {
            let r = play(cab.id, seed, 1000);
            pieces += r.pieces;
            lines += r.lines;
            over += r.over as u32;
            for (a, b) in clears.iter_mut().zip(r.clears) {
                *a += b;
            }
        }
        let tetris = clears[3] as f32 * 4.0 / lines.max(1) as f32 * 100.0;
        println!(
            "{:16} pieces/game {:6.0} lines/game {:5.0} topped out {}/{} lines from 4-clears {:3.0}% clears {:?}",
            cab.name,
            pieces as f32 / games as f32,
            lines as f32 / games as f32,
            over,
            games,
            tetris,
            clears
        );
    }
}
