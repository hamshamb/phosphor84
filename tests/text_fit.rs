use phosphor84::cabinets::CABINETS;
use phosphor84::ui::library::BLURB_CHARS;
use phosphor84::ui::wrap;

#[test]
fn wrap_breaks_at_spaces_within_the_limit() {
    assert_eq!(wrap("ONE TWO THREE FOUR", 9), ["ONE TWO", "THREE", "FOUR"]);
    assert_eq!(wrap("  SHORT  ", 32), ["SHORT"]);
    assert!(wrap("", 10).is_empty());
    assert_eq!(wrap("ABCDEFGHIJKL", 5), ["ABCDE", "FGHIJ", "KL"]);
}

#[test]
fn cabinet_blurbs_fit_the_library_panel() {
    for cab in &CABINETS {
        let lines = wrap(cab.blurb, BLURB_CHARS);
        assert!(lines.len() <= 3, "{} needs {} lines", cab.name, lines.len());
        assert!(lines.iter().all(|l| l.len() <= BLURB_CHARS));
    }
}

#[test]
fn mode_text_fits_one_setup_line() {
    for cab in &CABINETS {
        for mode in cab.rules.modes {
            assert!(
                mode.blurb.len() <= BLURB_CHARS,
                "{}: {}",
                cab.name,
                mode.blurb
            );
            assert!(mode.name.len() <= 16, "{}: {}", cab.name, mode.name);
        }
    }
}
