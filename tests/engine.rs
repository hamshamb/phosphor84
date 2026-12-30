use phosphor84::cabinets::{CABINETS, CabinetId};
use phosphor84::engine::board::{Board, WIDTH};
use phosphor84::engine::bot::Bot;
use phosphor84::engine::game::{Event, Game, Phase, Setup};
use phosphor84::engine::input::{self, Input, InputLatch};
use phosphor84::engine::piece::{Active, BOX_TOP, Kind, PIVOT_LEFT, PIVOT_RIGHT};
use phosphor84::engine::random::{PieceSource, Randomizer};
use phosphor84::engine::replay::Replay;
use phosphor84::engine::rules::{LockInfo, Rules};
use phosphor84::engine::timing::Clock;

fn rules(id: CabinetId) -> &'static Rules {
    id.cabinet().rules
}

fn game(id: CabinetId, seed: u64) -> Game {
    let r = rules(id);
    Game::new(
        r,
        Setup {
            seed,
            preview: r.preview_default,
            ..Setup::default()
        },
    )
}

fn run_until_falling(g: &mut Game) {
    for _ in 0..500 {
        if g.phase == Phase::Falling {
            return;
        }
        g.tick(Input::default());
    }
    panic!("piece never spawned");
}

fn press(b: u8) -> Input {
    Input {
        held: b,
        pressed: b,
    }
}

fn hold(b: u8) -> Input {
    Input {
        held: b,
        pressed: 0,
    }
}

fn fill_rows(board: &mut Board, rows: std::ops::Range<usize>, hole: usize) {
    for y in rows {
        for x in 0..WIDTH {
            if x != hole {
                board.set(x, y, 8);
            }
        }
    }
}

#[test]
fn every_cabinet_spawns_inside_the_top_of_the_well() {
    for cab in &CABINETS {
        let mut g = game(cab.id, 7);
        run_until_falling(&mut g);
        let p = g.piece.expect("piece");
        let table = cab.rules.rotation;
        let cells: Vec<_> = p.cells(table).collect();
        let top = cells.iter().map(|c| c.1).min().unwrap();
        assert_eq!(
            top as usize, cab.rules.hidden_rows,
            "{} spawn row",
            cab.name
        );
        let left = cells.iter().map(|c| c.0).min().unwrap();
        let right = cells.iter().map(|c| c.0).max().unwrap();
        assert!(
            left >= 2 && right <= 7,
            "{} spawn columns {left}..{right}",
            cab.name
        );
    }
}

#[test]
fn pivot_rotation_states_match_their_documented_shapes() {
    let t = |rot| {
        let mut c = PIVOT_RIGHT.cells(Kind::T, rot).to_vec();
        c.sort();
        c
    };
    assert_eq!(t(0), vec![(-1, 0), (0, 0), (0, 1), (1, 0)]);
    assert_eq!(t(1), vec![(-1, 0), (0, -1), (0, 0), (0, 1)]);
    assert_eq!(t(2), vec![(-1, 0), (0, -1), (0, 0), (1, 0)]);
    assert_eq!(t(3), vec![(0, -1), (0, 0), (0, 1), (1, 0)]);
    assert_eq!(PIVOT_RIGHT.state_count(Kind::I), 2);
    assert_eq!(PIVOT_RIGHT.state_count(Kind::O), 1);
    assert_eq!(
        PIVOT_RIGHT.cells(Kind::Z, 1),
        &[(1, -1), (0, 0), (1, 0), (0, 1)]
    );
    assert_eq!(
        PIVOT_LEFT.cells(Kind::Z, 1),
        &[(0, -1), (-1, 0), (0, 0), (-1, 1)]
    );
    for kind in Kind::ALL {
        let n = PIVOT_RIGHT.state_count(kind);
        let mut rot = 0;
        for _ in 0..n {
            rot = PIVOT_RIGHT.turn(kind, rot, 1);
        }
        assert_eq!(rot, 0);
        assert_eq!(PIVOT_RIGHT.turn(kind, PIVOT_RIGHT.turn(kind, 0, 1), -1), 0);
    }
}

#[test]
fn top_aligned_box_rotation_keeps_the_top_row() {
    for kind in Kind::ALL {
        for rot in 0..4 {
            let top = BOX_TOP.cells(kind, rot).iter().map(|c| c.1).min().unwrap();
            assert_eq!(top, 0, "{kind:?} state {rot}");
        }
    }
    let mut vertical: Vec<_> = BOX_TOP.cells(Kind::I, 1).iter().map(|c| c.1).collect();
    vertical.sort();
    assert_eq!(vertical, vec![0, 1, 2, 3]);
}

#[test]
fn walls_and_floor_block_movement() {
    let mut g = game(CabinetId::Cartridge, 3);
    run_until_falling(&mut g);
    for _ in 0..40 {
        g.tick(press(input::LEFT));
        g.tick(Input::default());
    }
    let p = g.piece.unwrap();
    let left = p.cells(g.rules.rotation).map(|c| c.0).min().unwrap();
    assert_eq!(left, 0);
    let board = Board::new(22);
    let floor = Active {
        kind: Kind::O,
        rot: 0,
        x: 5,
        y: 20,
    };
    assert!(board.fits(&floor, &PIVOT_RIGHT));
    assert!(!board.fits(&Active { y: 21, ..floor }, &PIVOT_RIGHT));
}

#[test]
fn pieces_collide_with_the_stack() {
    let mut board = Board::new(22);
    board.set(5, 10, 1);
    let p = Active {
        kind: Kind::O,
        rot: 0,
        x: 5,
        y: 9,
    };
    assert!(!board.fits(&p, &PIVOT_RIGHT));
    assert!(board.fits(&Active { y: 8, ..p }, &PIVOT_RIGHT));
}

#[test]
fn hidden_rows_are_open_but_locking_there_tops_out() {
    let board = Board::new(22);
    let above = Active {
        kind: Kind::I,
        rot: 1,
        x: 4,
        y: 0,
    };
    assert!(board.fits(&above, &PIVOT_RIGHT));
    let mut b2 = Board::new(22);
    assert!(!b2.place(&above, &PIVOT_RIGHT));
}

fn clear_with_i(lines: usize) -> Game {
    let mut g = game(CabinetId::Cartridge, 11);
    run_until_falling(&mut g);
    let h = g.board.height();
    fill_rows(&mut g.board, h - lines..h, 9);
    g.piece = Some(Active {
        kind: Kind::I,
        rot: 1,
        x: 9,
        y: 5,
    });
    for _ in 0..2000 {
        g.tick(Input::default());
        if g.events.iter().any(|e| matches!(e, Event::Lock)) {
            break;
        }
    }
    g
}

#[test]
fn line_clears_score_by_the_console_table() {
    for (lines, expected) in [(1, 40), (2, 100), (3, 300), (4, 1200)] {
        let mut g = clear_with_i(lines);
        assert_eq!(g.lines, lines as u32);
        assert_eq!(g.score, expected, "{lines} lines");
        assert_eq!(g.stats.clears[lines - 1], 1);
        for _ in 0..30 {
            g.tick(Input::default());
        }
        let h = g.board.height();
        let remaining = (0..WIDTH)
            .filter(|&x| g.board.get(x as i8, (h - 1) as i8) != 0)
            .count();
        assert!(remaining <= 1, "rows collapsed after {lines} line clear");
    }
}

#[test]
fn collapse_keeps_rows_above_in_order() {
    let mut board = Board::new(22);
    board.set(0, 18, 3);
    fill_rows(&mut board, 19..20, 10);
    board.set(1, 20, 4);
    fill_rows(&mut board, 21..22, 10);
    let full = board.full_rows();
    assert_eq!(full.as_slice(), &[19, 21]);
    board.collapse(&full);
    assert_eq!(board.get(0, 20), 3);
    assert_eq!(board.get(1, 21), 4);
    assert_eq!(board.stack_height(), 2);
}

#[test]
fn console_table_multiplies_by_level() {
    let info = |lines, level| LockInfo {
        lines,
        level_before: level,
        level_after: level,
        ..Default::default()
    };
    let score = rules(CabinetId::Cartridge).score;
    assert_eq!(score(&info(1, 0)), 40);
    assert_eq!(score(&info(2, 5)), 600);
    assert_eq!(score(&info(3, 9)), 3000);
    assert_eq!(score(&info(4, 18)), 22_800);
    assert_eq!(
        score(&LockInfo {
            soft_rows: 12,
            ..info(0, 3)
        }),
        12
    );
}

#[test]
fn placement_cabinets_pay_for_height_not_lines() {
    let micro = rules(CabinetId::Micro).score;
    let info = LockInfo {
        fall_rows: 0,
        lines: 4,
        ..Default::default()
    };
    assert_eq!(micro(&info), 24);
    assert_eq!(
        micro(&LockInfo {
            fall_rows: 10,
            ..info
        }),
        14
    );
    assert_eq!(
        micro(&LockInfo {
            preview_on: true,
            ..info
        }),
        18
    );
    let pixel = rules(CabinetId::Pixel).score;
    assert_eq!(
        pixel(&LockInfo {
            level_before: 2,
            height_option: 3,
            ..Default::default()
        }),
        33
    );
    let phosphor = rules(CabinetId::Phosphor).score;
    assert_eq!(
        phosphor(&LockInfo {
            level_before: 1,
            hard_rows: 10,
            ..Default::default()
        }),
        12
    );
    assert_eq!(
        phosphor(&LockInfo {
            level_before: 1,
            hard_rows: 10,
            preview_on: true,
            ..Default::default()
        }),
        6
    );
}

#[test]
fn arcade_bonuses_reward_low_stacks_and_empty_wells() {
    let score = rules(CabinetId::CoinOp).score;
    let base = LockInfo {
        lines: 2,
        level_before: 1,
        level_after: 1,
        ..Default::default()
    };
    assert_eq!(score(&base), 600);
    assert_eq!(
        score(&LockInfo {
            level_after: 2,
            free_rows: 15,
            ..base
        }),
        600 + 50 * 2 * 15
    );
    assert_eq!(
        score(&LockInfo {
            board_empty: true,
            ..base
        }),
        600 + 4000
    );
}

#[test]
fn handheld_color_multiplier_stops_at_level_twenty() {
    let score = rules(CabinetId::PocketColor).score;
    let at = |level| {
        score(&LockInfo {
            lines: 4,
            level_before: level,
            ..Default::default()
        })
    };
    assert_eq!(at(20), 1200 * 21);
    assert_eq!(at(25), 1200 * 21);
    assert_eq!(
        score(&LockInfo {
            soft_rows: 3,
            hard_rows: 10,
            ..Default::default()
        }),
        13
    );
}

#[test]
fn score_is_capped_per_cabinet() {
    let mut g = clear_with_i(4);
    g.score = 999_000;
    let h = g.board.height();
    for _ in 0..40 {
        g.tick(Input::default());
    }
    run_until_falling(&mut g);
    for y in 0..h {
        for x in 0..WIDTH {
            g.board.set(x, y, 0);
        }
    }
    fill_rows(&mut g.board, h - 4..h, 9);
    g.level = 9;
    g.piece = Some(Active {
        kind: Kind::I,
        rot: 1,
        x: 9,
        y: 5,
    });
    for _ in 0..500 {
        g.tick(Input::default());
    }
    assert_eq!(g.score, 999_999);
}

#[test]
fn soft_drop_scores_only_the_final_push() {
    let mut g = game(CabinetId::Cartridge, 5);
    run_until_falling(&mut g);
    g.piece = Some(Active {
        kind: Kind::O,
        rot: 0,
        x: 5,
        y: 2,
    });
    g.tick(press(input::DOWN));
    for _ in 0..5 {
        g.tick(hold(input::DOWN));
    }
    g.tick(Input::default());
    g.tick(press(input::DOWN));
    let mut locked = false;
    for _ in 0..200 {
        g.tick(hold(input::DOWN));
        if g.events.contains(&Event::Lock) {
            locked = true;
            break;
        }
    }
    assert!(locked);
    let y_after_first = 2 + 3;
    let rows = 20 - y_after_first;
    assert!(
        g.score >= rows as u64 - 2 && g.score <= rows as u64,
        "score {}",
        g.score
    );
}

#[test]
fn gravity_follows_the_level_table() {
    for (level, frames) in [(0, 48), (5, 23), (9, 6), (18, 3), (19, 2), (29, 1)] {
        let r = rules(CabinetId::Cartridge);
        assert_eq!((r.gravity)(level, false), frames);
        let mut g = Game::new(
            r,
            Setup {
                start_level: level.min(19),
                ..Setup::default()
            },
        );
        if level > 19 {
            g.level = level;
        }
        run_until_falling(&mut g);
        let y0 = g.piece.unwrap().y;
        for _ in 0..frames - 1 {
            g.tick(Input::default());
        }
        assert_eq!(g.piece.unwrap().y, y0, "level {level} too early");
        g.tick(Input::default());
        assert_eq!(g.piece.unwrap().y, y0 + 1, "level {level} on time");
    }
    assert_eq!(
        (rules(CabinetId::Pocket).gravity)(0, true),
        (rules(CabinetId::Pocket).gravity)(10, false)
    );
}

#[test]
fn console_level_transitions_depend_on_the_start() {
    let level_for = rules(CabinetId::Cartridge).level_for;
    assert_eq!(level_for(0, 9), 0);
    assert_eq!(level_for(0, 10), 1);
    assert_eq!(level_for(5, 59), 5);
    assert_eq!(level_for(5, 60), 6);
    assert_eq!(level_for(9, 99), 9);
    assert_eq!(level_for(9, 100), 10);
    assert_eq!(level_for(15, 100), 16);
    assert_eq!(level_for(16, 109), 16);
    assert_eq!(level_for(16, 110), 17);
    assert_eq!(level_for(19, 140), 20);
    assert_eq!(level_for(0, 135), 13);
    let simple = rules(CabinetId::Super).level_for;
    assert_eq!(simple(15, 20), 15);
    assert_eq!(simple(5, 60), 6);
}

#[test]
fn line_goal_modes_keep_their_level_and_finish() {
    let r = rules(CabinetId::Cartridge);
    let mut g = Game::new(
        r,
        Setup {
            mode: 1,
            start_level: 4,
            height: 0,
            ..Setup::default()
        },
    );
    assert_eq!(g.lines_left(), Some(25));
    g.lines = 24;
    run_until_falling(&mut g);
    let h = g.board.height();
    fill_rows(&mut g.board, h - 1..h, 9);
    g.piece = Some(Active {
        kind: Kind::I,
        rot: 1,
        x: 9,
        y: 5,
    });
    for _ in 0..800 {
        g.tick(Input::default());
    }
    assert_eq!(g.phase, Phase::Complete);
    assert_eq!(g.level, 4);
}

#[test]
fn garbage_height_fills_the_bottom_rows() {
    let r = rules(CabinetId::Pocket);
    let g = Game::new(
        r,
        Setup {
            mode: 1,
            height: 5,
            ..Setup::default()
        },
    );
    assert_eq!(g.board.stack_height(), 12);
    for y in g.board.height() - 12..g.board.height() {
        assert!(g.board.row(y).contains(&0), "row {y} has a hole");
    }
}

#[test]
fn timed_mode_ends_after_three_minutes() {
    let r = rules(CabinetId::PocketColor);
    let mut g = Game::new(
        r,
        Setup {
            mode: 1,
            ..Setup::default()
        },
    );
    let mut bot = Bot::new(1);
    let ticks = (180.0 * r.tick_hz()).ceil() as u64;
    for _ in 0..ticks + 2 {
        let i = bot.input(&g);
        g.tick(i);
        if g.phase == Phase::Over {
            break;
        }
    }
    assert!(matches!(g.phase, Phase::Complete | Phase::Over));
    assert!(g.ticks <= ticks + 1);
}

#[test]
fn randomizers_are_reproducible_and_complete() {
    let kinds = [
        Randomizer::Uniform,
        Randomizer::Reroll8,
        Randomizer::BitwiseThreeTries,
        Randomizer::NoTriple,
        Randomizer::History { depth: 1, tries: 2 },
    ];
    for kind in kinds {
        let mut a = PieceSource::new(kind, 42);
        let mut b = PieceSource::new(kind, 42);
        let mut seen = [0u32; 7];
        let mut repeats = 0;
        let mut prev = None;
        let mut run = 0;
        for _ in 0..7000 {
            let k = a.deal();
            assert_eq!(k, b.deal());
            seen[k.index()] += 1;
            if Some(k) == prev {
                repeats += 1;
                run += 1;
            } else {
                run = 0;
            }
            if kind == Randomizer::NoTriple {
                assert!(run < 2, "three in a row");
            }
            prev = Some(k);
        }
        assert!(
            seen.iter().all(|&n| n > 500),
            "{kind:?} distribution {seen:?}"
        );
        if kind != Randomizer::Uniform {
            assert!(repeats < 1000, "{kind:?} repeats {repeats}");
        }
    }
    let mut c = PieceSource::new(Randomizer::Uniform, 43);
    let mut d = PieceSource::new(Randomizer::Uniform, 42);
    let differs = (0..20).any(|_| c.deal() != d.deal());
    assert!(differs);
}

fn bot_game(id: CabinetId, seed: u64, ticks: usize) -> (Game, Replay) {
    let r = rules(id);
    let setup = Setup {
        seed,
        preview: r.preview_default,
        ..Setup::default()
    };
    let mut g = Game::new(r, setup);
    let mut replay = Replay::new(&setup);
    let mut bot = Bot::new(seed);
    for _ in 0..ticks {
        let i = bot.input(&g);
        replay.record(i);
        g.tick(i);
    }
    (g, replay)
}

#[test]
fn seeded_games_replay_identically_on_every_cabinet() {
    for cab in &CABINETS {
        let (g, replay) = bot_game(cab.id, 99, 6000);
        let again = replay.play(cab.rules);
        assert_eq!(g.board, again.board, "{}", cab.name);
        assert_eq!(g.score, again.score);
        assert_eq!(g.lines, again.lines);
        assert_eq!(g.phase, again.phase);
        assert!(
            g.stats.pieces.iter().sum::<u32>() > 20,
            "{} placed pieces",
            cab.name
        );
        let json = serde_json::to_string(&replay).unwrap();
        let back: Replay = serde_json::from_str(&json).unwrap();
        assert_eq!(back.play(cab.rules).score, g.score);
    }
}

#[test]
fn bot_clears_lines_on_every_cabinet() {
    for cab in &CABINETS {
        let (g, _) = bot_game(cab.id, 5, 20_000);
        assert!(g.lines > 0, "{} cleared no lines", cab.name);
    }
}

#[test]
fn console_entry_delay_depends_on_lock_height() {
    let are = |rows| (rules(CabinetId::Cartridge).entry_delay)(rows);
    assert_eq!(are(0), 10);
    assert_eq!(are(1), 10);
    assert_eq!(are(2), 12);
    assert_eq!(are(6), 14);
    assert_eq!(are(19), 18);
    let mut g = game(CabinetId::Cartridge, 8);
    run_until_falling(&mut g);
    g.piece = Some(Active {
        kind: Kind::O,
        rot: 0,
        x: 5,
        y: 20,
    });
    g.tick(Input::default());
    while !g.events.contains(&Event::Lock) {
        g.tick(Input::default());
    }
    let mut waited = 0;
    while g.phase != Phase::Falling {
        g.tick(Input::default());
        waited += 1;
    }
    assert_eq!(waited, 10);
}

#[test]
fn line_clear_delay_holds_the_next_piece() {
    let mut g = clear_with_i(1);
    let mut waited = 0;
    while g.phase != Phase::Falling {
        g.tick(Input::default());
        waited += 1;
    }
    assert_eq!(waited, 18 + 10);
}

#[test]
fn lock_delay_waits_while_resting() {
    let mut g = game(CabinetId::CoinOp, 4);
    run_until_falling(&mut g);
    let h = g.board.height() as i8;
    g.piece = Some(Active {
        kind: Kind::O,
        rot: 0,
        x: 3,
        y: h - 2,
    });
    let mut ticks = 0;
    while !g.events.contains(&Event::Lock) {
        g.tick(Input::default());
        ticks += 1;
        assert!(ticks < 100);
    }
    assert_eq!(ticks, 30);

    let mut g = game(CabinetId::PocketColor, 4);
    run_until_falling(&mut g);
    let h = g.board.height() as i8;
    g.piece = Some(Active {
        kind: Kind::O,
        rot: 0,
        x: 4,
        y: h - 2,
    });
    let mut ticks = 0;
    while !g.events.contains(&Event::Lock) {
        let i = if ticks % 10 == 5 {
            press(if ticks % 20 == 5 {
                input::LEFT
            } else {
                input::RIGHT
            })
        } else {
            Input::default()
        };
        g.tick(i);
        ticks += 1;
        assert!(ticks < 1000);
    }
    assert!(ticks > 30 && ticks < 30 * 10, "lock after {ticks}");
}

#[test]
fn contact_lock_is_immediate_on_classic_cabinets() {
    let mut g = game(CabinetId::Cartridge, 4);
    run_until_falling(&mut g);
    let h = g.board.height() as i8;
    g.piece = Some(Active {
        kind: Kind::O,
        rot: 0,
        x: 5,
        y: h - 2,
    });
    let mut ticks = 0;
    while !g.events.contains(&Event::Lock) {
        g.tick(Input::default());
        ticks += 1;
    }
    assert_eq!(ticks, 48);
}

#[test]
fn auto_shift_uses_delay_and_repeat() {
    let mut g = game(CabinetId::Cartridge, 2);
    run_until_falling(&mut g);
    g.piece = Some(Active {
        kind: Kind::O,
        rot: 0,
        x: 1,
        y: 4,
    });
    let mut moves = vec![];
    for t in 0..40 {
        g.tick(if t == 0 {
            press(input::RIGHT)
        } else {
            hold(input::RIGHT)
        });
        if g.events.contains(&Event::Shift) {
            moves.push(t);
        }
    }
    assert_eq!(&moves[..4], &[0, 16, 22, 28]);

    let mut g = game(CabinetId::Cartridge, 2);
    run_until_falling(&mut g);
    g.piece = Some(Active {
        kind: Kind::O,
        rot: 0,
        x: 9,
        y: 4,
    });
    g.tick(press(input::RIGHT));
    assert!(!g.events.contains(&Event::Shift));
    g.piece = Some(Active {
        kind: Kind::O,
        rot: 0,
        x: 5,
        y: 4,
    });
    g.tick(hold(input::RIGHT));
    assert!(
        g.events.contains(&Event::Shift),
        "wall charge moves on the next frame"
    );
}

#[test]
fn rotation_obeys_direction_and_kicks() {
    let mut g = game(CabinetId::Phosphor, 2);
    run_until_falling(&mut g);
    g.piece = Some(Active {
        kind: Kind::T,
        rot: 0,
        x: 3,
        y: 5,
    });
    g.tick(press(input::CW));
    assert_eq!(
        g.piece.unwrap().rot,
        3,
        "terminal only turns counter-clockwise"
    );

    let mut g = game(CabinetId::PocketColor, 2);
    run_until_falling(&mut g);
    g.piece = Some(Active {
        kind: Kind::T,
        rot: 1,
        x: 0,
        y: 6,
    });
    g.tick(press(input::CW));
    let p = g.piece.unwrap();
    assert_eq!((p.rot, p.x), (2, 1), "kicked off the wall");

    let mut g = game(CabinetId::Cartridge, 2);
    run_until_falling(&mut g);
    g.piece = Some(Active {
        kind: Kind::T,
        rot: 1,
        x: 0,
        y: 6,
    });
    g.tick(press(input::CW));
    assert_eq!(g.piece.unwrap().rot, 1, "no kicks on the console");
}

#[test]
fn hard_drop_only_where_supported() {
    let mut g = game(CabinetId::Cartridge, 2);
    run_until_falling(&mut g);
    let y = g.piece.unwrap().y;
    g.tick(press(input::DROP));
    assert_eq!(g.piece.unwrap().y, y);

    let mut g = game(CabinetId::PocketColor, 2);
    run_until_falling(&mut g);
    g.tick(press(input::DROP));
    assert!(g.events.contains(&Event::HardDrop));
    assert!(g.piece.is_none());
    assert!(g.score >= 15);

    let mut g = game(CabinetId::Phosphor, 2);
    run_until_falling(&mut g);
    g.tick(press(input::DOWN));
    assert!(
        g.events.contains(&Event::HardDrop),
        "terminal drops on down"
    );
}

#[test]
fn blocked_spawn_ends_the_game() {
    let mut g = game(CabinetId::Super, 6);
    let h = g.board.height();
    for y in 0..h {
        for x in 0..WIDTH {
            g.board.set(x, y, 8);
        }
    }
    for _ in 0..100 {
        g.tick(Input::default());
    }
    assert_eq!(g.phase, Phase::Over);
    let score = g.score;
    g.tick(press(input::DROP));
    assert_eq!(g.score, score);
}

#[test]
fn clock_counts_ticks_without_drift_at_any_frame_rate() {
    for fps in [30u64, 60, 75, 120, 144, 165, 240, 360] {
        let mut clock = Clock::new(60_098_800);
        let frame_ns = 1_000_000_000 / fps;
        let frames = fps * 100;
        let total: u64 = (0..frames).map(|_| clock.advance(frame_ns) as u64).sum();
        let exact = 60.0988 * (frame_ns * frames) as f64 / 1e9;
        assert!(
            (total as f64 - exact).abs() <= 1.0,
            "{fps} fps: {total} vs {exact}"
        );
    }
    let mut clock = Clock::new(60_000_000);
    assert_eq!(clock.advance(10_000_000_000), 6, "long gaps are clamped");
}

#[test]
fn game_outcome_is_independent_of_frame_rate() {
    let r = rules(CabinetId::Cartridge);
    let run = |fps: u64| {
        let mut g = Game::new(
            r,
            Setup {
                seed: 77,
                ..Setup::default()
            },
        );
        let mut clock = Clock::new(r.tick_uhz);
        let mut latch = InputLatch::default();
        let frame_ns = 1_000_000_000 / fps;
        let mut elapsed = 0u64;
        while elapsed < 30_000_000_000 {
            latch.sample(0);
            for _ in 0..clock.advance(frame_ns) {
                g.tick(latch.take());
            }
            elapsed += frame_ns;
        }
        (g.board.clone(), g.ticks / 60)
    };
    let base = run(60);
    for fps in [75, 144, 240] {
        let other = run(fps);
        assert_eq!(other.0, base.0, "{fps} fps board");
        assert_eq!(other.1, base.1);
    }
}

#[test]
fn input_latch_never_loses_or_repeats_a_tap() {
    let mut latch = InputLatch::default();
    latch.sample(input::LEFT);
    latch.sample(0);
    let i = latch.take();
    assert!(i.pressed(input::LEFT));
    assert!(i.held(input::LEFT));
    let i = latch.take();
    assert_eq!(i, Input::default());
    latch.sample(input::CW);
    assert!(latch.take().pressed(input::CW));
    latch.sample(input::CW);
    let i = latch.take();
    assert!(!i.pressed(input::CW) && i.held(input::CW));
    latch.release_all();
    assert_eq!(latch.take(), Input::default());
}

#[test]
fn restarting_with_the_same_seed_repeats_the_piece_order() {
    let a = game(CabinetId::Pocket, 1234);
    let b = game(CabinetId::Pocket, 1234);
    assert_eq!(a.queue, b.queue);
}
