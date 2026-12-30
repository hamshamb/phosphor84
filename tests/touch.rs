use phosphor84::platform::{Phase, TouchEvent};
use phosphor84::touch::{A, B, DROP, Dir, LONG_PRESS, Layout, Touch, TouchPad, Visible, direction};

const PLAY: Visible = Visible {
    pad: true,
    drop: true,
    back: false,
};
const MENU: Visible = Visible {
    pad: false,
    drop: false,
    back: true,
};

fn ev(id: u32, phase: Phase, x: f32, y: f32) -> TouchEvent {
    TouchEvent { id, phase, x, y }
}

fn layout() -> Layout {
    Layout::new(1920.0, 1080.0, 1.0, false)
}

#[test]
fn dpad_sectors_favour_sideways_and_hold_steady_on_a_boundary() {
    let r = 100.0;
    assert_eq!(direction(5.0, 5.0, r, Dir::None), Dir::None, "dead centre");
    assert_eq!(direction(-60.0, 0.0, r, Dir::None), Dir::Left);
    assert_eq!(direction(60.0, 0.0, r, Dir::None), Dir::Right);
    assert_eq!(direction(0.0, 60.0, r, Dir::None), Dir::Down);
    assert_eq!(direction(0.0, -60.0, r, Dir::None), Dir::Up);
    // 40 degrees below horizontal is still sideways, so moving rarely soft drops by accident.
    let (x, y) = (
        60.0 * 40f32.to_radians().cos(),
        60.0 * 40f32.to_radians().sin(),
    );
    assert_eq!(direction(x, y, r, Dir::None), Dir::Right);
    // Just past the boundary: a fresh touch reads down, a thumb already on right stays right.
    let (x, y) = (
        60.0 * 50f32.to_radians().cos(),
        60.0 * 50f32.to_radians().sin(),
    );
    assert_eq!(direction(x, y, r, Dir::None), Dir::Down);
    assert_eq!(direction(x, y, r, Dir::Right), Dir::Right);
}

#[test]
fn controls_fit_the_window_without_overlapping() {
    for (w, h) in [
        (1920.0, 1080.0),
        (1366.0, 768.0),
        (1280.0, 800.0),
        (800.0, 1280.0),
        (640.0, 360.0),
    ] {
        for size in [0.7, 1.0, 1.5] {
            for swap in [false, true] {
                let l = Layout::new(w, h, size, swap);
                let all = std::iter::once(l.dpad).chain(l.buttons);
                for c in all.clone() {
                    assert!(
                        c.x - c.r >= 0.0 && c.x + c.r <= w && c.y - c.r >= 0.0 && c.y + c.r <= h,
                        "{w}x{h} {size} {swap}"
                    );
                }
                for (i, a) in all.clone().enumerate() {
                    for b in all.clone().skip(i + 1) {
                        assert!(
                            (a.x - b.x).hypot(a.y - b.y) > a.r + b.r,
                            "{w}x{h} {size} {swap}"
                        );
                    }
                }
                assert!(
                    (l.dpad.x < w / 2.0) != swap,
                    "D-pad side follows the swap setting"
                );
            }
        }
    }
}

#[test]
fn buttons_press_the_moment_a_finger_lands() {
    let l = layout();
    let mut t = Touch::default();
    let a = l.buttons[A];
    t.update(&[ev(1, Phase::Down, a.x, a.y)], &l, PLAY, 0.0);
    assert_eq!(
        t.pad,
        TouchPad {
            a: true,
            ..TouchPad::default()
        }
    );
    t.update(&[], &l, PLAY, 0.016);
    assert!(t.pad.a, "held while the finger stays");
    t.update(&[ev(1, Phase::Up, a.x, a.y)], &l, PLAY, 0.032);
    assert_eq!(t.pad, TouchPad::default());
}

#[test]
fn a_tap_shorter_than_a_frame_still_counts_once() {
    let l = layout();
    let mut t = Touch::default();
    let d = l.buttons[DROP];
    t.update(
        &[ev(4, Phase::Down, d.x, d.y), ev(4, Phase::Up, d.x, d.y)],
        &l,
        PLAY,
        0.0,
    );
    assert!(t.pad.drop, "reported for the frame it happened in");
    assert!(!t.held.drop);
    t.update(&[], &l, PLAY, 0.016);
    assert!(!t.pad.drop, "and only that frame");
}

#[test]
fn a_thumb_keeps_its_control_while_it_drifts() {
    let l = layout();
    let d = l.dpad;
    let mut t = Touch::default();
    t.update(&[ev(1, Phase::Down, d.x - d.r * 0.6, d.y)], &l, PLAY, 0.0);
    assert!(t.pad.left);
    // Far outside the pad, over the board: still steering left.
    t.update(
        &[ev(1, Phase::Move, d.x - d.r * 2.5, d.y + d.r * 0.1)],
        &l,
        PLAY,
        0.1,
    );
    t.update(
        &[ev(1, Phase::Move, d.x + d.r * 2.5, d.y - d.r * 0.3)],
        &l,
        PLAY,
        0.2,
    );
    assert!(
        t.pad.right && !t.pad.left,
        "direction follows the thumb from the pad centre"
    );
    // Rolling from B onto A hands over without lifting.
    let (a, b) = (l.buttons[A], l.buttons[B]);
    t.update(&[ev(2, Phase::Down, b.x, b.y)], &l, PLAY, 0.3);
    assert!(t.pad.b);
    t.update(&[ev(2, Phase::Move, a.x, a.y)], &l, PLAY, 0.4);
    assert!(t.pad.a && !t.pad.b);
    // Sliding off every button keeps the last one.
    t.update(&[ev(2, Phase::Move, a.x, a.y - 400.0)], &l, PLAY, 0.5);
    assert!(t.pad.a);
}

#[test]
fn several_fingers_combine() {
    let l = layout();
    let d = l.dpad;
    let a = l.buttons[A];
    let mut t = Touch::default();
    t.update(
        &[
            ev(1, Phase::Down, d.x, d.y + d.r * 0.7),
            ev(2, Phase::Down, a.x, a.y),
        ],
        &l,
        PLAY,
        0.0,
    );
    assert!(t.pad.down && t.pad.a);
    t.update(&[ev(2, Phase::Up, a.x, a.y)], &l, PLAY, 0.016);
    assert!(t.pad.down && !t.pad.a);
    t.reset();
    assert_eq!(t.pad, TouchPad::default());
}

#[test]
fn the_drop_button_is_only_hit_when_shown() {
    let l = layout();
    let d = l.buttons[DROP];
    let mut t = Touch::default();
    let no_drop = Visible {
        drop: false,
        ..PLAY
    };
    t.update(&[ev(1, Phase::Down, d.x, d.y)], &l, no_drop, 0.0);
    assert!(!t.pad.drop);
}

#[test]
fn menu_taps_click_drags_scroll_and_holds_right_click() {
    let l = layout();
    let mut t = Touch::default();
    t.update(&[ev(1, Phase::Down, 900.0, 500.0)], &l, MENU, 0.0);
    assert_eq!(t.pointer.pos, Some((900.0, 500.0)));
    assert!(
        t.pointer.moved && !t.pointer.clicked,
        "landing highlights, lifting clicks"
    );
    t.update(&[ev(1, Phase::Up, 902.0, 501.0)], &l, MENU, 0.1);
    assert!(t.pointer.clicked);

    t.update(&[ev(2, Phase::Down, 900.0, 500.0)], &l, MENU, 1.0);
    t.update(&[ev(2, Phase::Move, 900.0, 700.0)], &l, MENU, 1.1);
    assert!(t.pointer.wheel >= 3.0, "dragging down scrolls up the list");
    t.update(&[ev(2, Phase::Up, 900.0, 700.0)], &l, MENU, 1.2);
    assert!(!t.pointer.clicked, "a drag is not a tap");

    t.update(&[ev(3, Phase::Down, 900.0, 500.0)], &l, MENU, 2.0);
    t.update(&[], &l, MENU, 2.0 + LONG_PRESS);
    assert!(t.pointer.right_clicked);
    t.update(&[ev(3, Phase::Up, 900.0, 500.0)], &l, MENU, 3.0);
    assert!(!t.pointer.clicked, "a long press does not also click");

    let back = l.back;
    t.update(
        &[ev(4, Phase::Down, back.x + 2.0, back.y + 2.0)],
        &l,
        MENU,
        4.0,
    );
    assert!(t.pad.back && t.pointer.pos.is_none());
}

#[test]
fn a_cancelled_touch_has_no_position_but_still_lifts() {
    let l = layout();
    let a = l.buttons[A];
    let mut t = Touch::default();
    t.update(&[ev(1, Phase::Down, a.x, a.y)], &l, PLAY, 0.0);
    t.update(&[ev(1, Phase::Up, f32::NAN, f32::NAN)], &l, PLAY, 0.1);
    assert!(!t.held.a);
    t.update(
        &[
            ev(2, Phase::Down, 900.0, 500.0),
            ev(2, Phase::Up, f32::NAN, f32::NAN),
        ],
        &l,
        MENU,
        0.2,
    );
    assert_eq!(t.pointer.pos, Some((900.0, 500.0)));
}
