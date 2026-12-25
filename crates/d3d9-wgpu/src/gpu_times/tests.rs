//! Tests for `gpu_times`.

use super::*;

/// The line's words, in the order players read them.
/// A driver whose timestamps read zero (fake answers here) is said once in plain words, and no
/// numbers are shown after it; a good answer gives each kind's time a frame.
#[test]
fn a_driver_whose_times_read_zero_is_said_once_with_no_numbers() {
    let mut t = Totals::default();
    tally(
        &mut t,
        1.0,
        &[1_000_000, 3_000_000, 5, 6],
        &[Kind::World, Kind::Count],
    );
    assert_eq!((t.pairs, t.zeros), (2, 0));
    let mut told = false;
    let line = report(&mut told, t, Totals::default(), 2.0, true).expect("a line");
    assert!(line.contains("world 1.00, occlusion count 0.00"), "{line}");
    tally(
        &mut t,
        1.0,
        &[0, 0, 7, 9, 4, 2],
        &[Kind::World, Kind::Copies, Kind::Hdr],
    );
    assert_eq!((t.zeros, t.pairs, t.left_out), (1, 3, 1));
    let line = report(&mut told, t, Totals::default(), 2.0, true).expect("said");
    assert!(line.contains("does not report GPU times"), "{line}");
    assert!(!line.contains("world"), "no numbers: {line}");
    assert_eq!(report(&mut told, t, t, 2.0, true), None, "said once");
    // A zero at either end alone is a driver zero too, and adds no time.
    for pair in [[0, 5_000_000], [5_000_000, 0]] {
        let mut t = Totals::default();
        tally(&mut t, 1.0, &pair, &[Kind::World]);
        assert_eq!((t.zeros, t.pairs, t.left_out), (1, 0, 0), "{pair:?}");
        assert_eq!(t.ns, [0; KINDS.len()], "{pair:?}");
        let mut told = false;
        let line = report(&mut told, t, Totals::default(), 1.0, true).expect("said");
        assert!(
            line.contains("does not report GPU times"),
            "{pair:?}: {line}"
        );
    }
}

/// A driver that times passes only says which kinds it leaves out, in plain words.
#[test]
fn a_driver_that_times_passes_only_says_what_is_not_timed() {
    let mut t = Totals::default();
    tally(&mut t, 1.0, &[1_000_000, 2_000_000], &[Kind::World]);
    let mut told = false;
    let line = report(&mut told, t, Totals::default(), 1.0, false).expect("a line");
    assert!(line.contains("world 1.00"), "{line}");
    assert!(
        line.contains("copy commands, the HDR watch, the sun shadow maps and other not timed"),
        "{line}"
    );
    let line = report(&mut told, t, Totals::default(), 1.0, true).expect("a line");
    assert!(!line.contains("not timed"), "{line}");
}

#[test]
fn the_kinds_have_plain_words() {
    let words: Vec<&str> = KINDS.iter().map(|(_, w)| *w).collect();
    assert_eq!(
        words,
        [
            "world",
            "occlusion count",
            "resolves",
            "clears",
            "copies",
            "HDR",
            "sun shadow maps",
            "other"
        ]
    );
    assert_eq!(slot(Kind::Hdr), 5);
    assert_eq!(slot(Kind::SunShadows), 6);
}
