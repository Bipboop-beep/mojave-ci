//! Tests of [`super`] against Windows' bytes, measured on scratch files (2026-11-16,
//! `build43-scratch/measure/jip-cmds/files-measure`, `ini3-`, `ini4-` and `ini5-2026-11-16.txt`):
//! every case of those runs, as `(file before, call, file after)`.

use super::*;

/// The cases REVIEW-642 found unmeasured, measured with the A calls on scratch files
/// (`files-measure/ini6-2026-11-16.txt`): section and key arguments with spaces around them find
/// their section and key (`... spaced ...`); a line of only a backspace is blank and a form feed is
/// skipped at a line's start (`trailing backspace line`, `form feed ...`, measured with the
/// section reads: here a removal finds the same lines); names above 0x7F keep their case
/// (`ansi ...`).
#[test]
fn spaced_arguments_backspace_and_form_feed_lines() {
    let text = b"[A]\r\nx=1\r\ny=2\r\n[B]\r\nz=3\r\n";
    assert_eq!(
        removed_key(text, b"A", b" x ").unwrap(),
        b"[A]\r\ny=2\r\n[B]\r\nz=3\r\n"
    );
    assert_eq!(
        removed_key(text, b" A ", b"x").unwrap(),
        b"[A]\r\ny=2\r\n[B]\r\nz=3\r\n"
    );
    assert_eq!(removed_section(text, b" A ").unwrap(), b"[B]\r\nz=3\r\n");
    // The backspace line is no entry, so it stays after the section, as a blank line does.
    assert_eq!(
        removed_section(b"[A]\r\nx=1\r\n\x08\r\n[B]\r\n", b"A").unwrap(),
        b"\x08\r\n[B]\r\n"
    );
    for form_feed in [&b"\x0c[A]\r\nx=1\r\n"[..], b"[A]\r\n\x0cx=1\r\n"] {
        assert!(removed_section(form_feed, b"A").is_some());
        assert_eq!(kind(form_feed, lines(form_feed)[0]), Kind::Heading);
        assert_eq!(kind(form_feed, lines(form_feed)[1]), Kind::Entry);
    }
    let high = b"[\xc4rger]\r\n\xd6l=1\r\nx=2\r\n[\xe9t\xe9]\r\ny=3\r\n";
    assert!(removed_section(high, b"\xc4rger").is_some());
    assert_eq!(removed_key(high, b"\xe4RGER", b"\xf6L"), None);
    assert_eq!(removed_section(high, b"\xe4rger"), None);
}

/// `WritePrivateProfileStringA(section, key, NULL)`: `None` is a file Windows left as it was.
#[test]
fn a_key_is_removed_as_windows_removes_it() {
    let two: &[u8] = b"[A]\r\nx=1\r\ny=2\r\n[B]\r\nx=3\r\n";
    let cases: &[(&[u8], &str, &str, Option<&[u8]>)] = &[
        (two, "A", "x", Some(b"[A]\r\ny=2\r\n[B]\r\nx=3\r\n")),
        (two, "A", "y", Some(b"[A]\r\nx=1\r\n[B]\r\nx=3\r\n")),
        (two, "a", "Y", Some(b"[A]\r\nx=1\r\n[B]\r\nx=3\r\n")),
        (two, "A", "q", None),
        (two, "C", "x", None),
        (
            b"[A]\r\nx=1\r\n[B]\r\ny=2\r\n",
            "A",
            "x",
            Some(b"[A]\r\n[B]\r\ny=2\r\n"),
        ),
        (b"[A]\r\nx=1\r\nx=2\r\n", "A", "x", Some(b"[A]\r\nx=2\r\n")),
        (
            b"[A]\r\n  x  = 1\r\ny=2\r\n",
            "A",
            "x",
            Some(b"[A]\r\n  y=2\r\n"),
        ),
        (b"[A]\nx=1\ny=2\n", "A", "x", Some(b"[A]\ny=2\n")),
        (b"[A]\r\nx=1\r\ny=2", "A", "y", Some(b"[A]\r\nx=1\r\n")),
        (b"[A]\r\n;x=1\r\nx=2\r\n", "A", ";x", None),
        (b"[A]\r\ny=0\r\n[B]\r\n[A]\r\nx=1\r\n", "A", "x", None),
        (b"[A]\r\nx=1\r\n\x08", "A", "q", None),
        (b"[A]\r\nx=1\r\n\x08", "A", "x", Some(b"[A]\r\n")),
        (b"[A]\r\nx=1", "A", "q", Some(b"[A]\r\nx=1\r\n")),
        (b"[A]\rx=1\ry=2\r", "A", "x", Some(b"[A]\ry=2\r\r\n")),
        (
            b"[A]\r\n\tx=1\r\ny=2\r\n",
            "A",
            "x",
            Some(b"[A]\r\n\ty=2\r\n"),
        ),
        (
            b"[A]\r\njunk\r\nx=1\r\n",
            "A",
            "x",
            Some(b"[A]\r\njunk\r\n"),
        ),
        (b"[A]\r\njunk\r\nx=1\r\n", "A", "junk", None),
        (b"[A]\r\nx=1\r\n ", "A", "q", None),
        (b"[A]\r\nx=1\r\n\t", "A", "q", None),
        (b"[A]\r\nx=1\r\n\x08\x08", "A", "q", None),
        (b"[A]\r\nx=1", "B", "q", Some(b"[A]\r\nx=1\r\n")),
        (
            b"[A]\r\nx=1 ;c\r\ny=2\r\n",
            "A",
            "x",
            Some(b"[A]\r\ny=2\r\n"),
        ),
        (b"[A]\r\n  x=1", "A", "x", Some(b"[A]\r\n  ")),
        (
            b"[A]\r\nx=1   \r\ny=2\r\n",
            "A",
            "x",
            Some(b"[A]\r\ny=2\r\n"),
        ),
        (b"[A]\r\n=1\r\nx=2\r\n", "A", "", None),
        (b"[A]\r\nx=\r\ny=2\r\n", "A", "x", Some(b"[A]\r\ny=2\r\n")),
        (b"[A]\r\nx=1  ", "A", "q", Some(b"[A]\r\nx=1\r\n")),
        (b"[A]\r\nx=1 \x08", "A", "q", Some(b"[A]\r\nx=1\r\n")),
        (b"[A]\r\nx=1\r\ny=2  ", "A", "x", Some(b"[A]\r\ny=2\r\n")),
        (b"[A]\r\nx=1\r\n\r\n", "A", "x", Some(b"[A]\r\n\r\n")),
        (
            b"[A]\r\nx=1\r\r\ny=2\r\n",
            "A",
            "x",
            Some(b"[A]\r\n\r\ny=2\r\n"),
        ),
        (b"[A]\nx=1\n\ry=2\n", "A", "x", Some(b"[A]\n\ry=2\n")),
    ];
    for (old, section, key, want) in cases {
        assert_eq!(
            removed_key(old, section.as_bytes(), key.as_bytes()).as_deref(),
            *want,
            "{:?} [{section}] {key}",
            String::from_utf8_lossy(old)
        );
    }
}

/// `WritePrivateProfileStructA(section, NULL, NULL, 0)` (the same bytes as
/// `WritePrivateProfileStringA(section, NULL, NULL)`, measured side by side).
#[test]
fn a_section_is_removed_as_windows_removes_it() {
    let three: &[u8] = b"[A]\r\nx=1\r\n;c\r\n\r\n[B]\r\ny=2\r\n\r\n[C]\r\nz=3\r\n";
    let cases: &[(&[u8], &str, Option<&[u8]>)] = &[
        (
            three,
            "A",
            Some(b";c\r\n\r\n[B]\r\ny=2\r\n\r\n[C]\r\nz=3\r\n"),
        ),
        (
            three,
            "b",
            Some(b"[A]\r\nx=1\r\n;c\r\n\r\n\r\n[C]\r\nz=3\r\n"),
        ),
        (
            three,
            "C",
            Some(b"[A]\r\nx=1\r\n;c\r\n\r\n[B]\r\ny=2\r\n\r\n"),
        ),
        (three, "D", None),
        (
            b"[A]\r\nx=1\r\n[B]\r\n[A]\r\ny=2\r\n",
            "A",
            Some(b"[B]\r\n[A]\r\ny=2\r\n"),
        ),
        (b"[A]\nx=1\n[B]\ny=2\n", "A", Some(b"[B]\ny=2\n")),
        (
            b"top=1\r\n[A]\r\nx=1\r\n[B]\r\n",
            "A",
            Some(b"top=1\r\n[B]\r\n"),
        ),
        (b"[A]\r\nx=1\r\n[B]\r\ny=2", "B", Some(b"[A]\r\nx=1\r\n")),
        (b"[A]\r\nx=1\r\n\x08", "A", Some(b"")),
        (b"[ a ]\r\nx=1\r\n[B]\r\n", "A", Some(b"[B]\r\n")),
        (
            b"[A]\r\nx=1\r\n;c\r\ny=2\r\n\r\n[B]\r\n",
            "A",
            Some(b"\r\n[B]\r\n"),
        ),
        (
            b"[A]\r\nx=1\r\njunk\r\n\r\n[B]\r\n",
            "A",
            Some(b"\r\n[B]\r\n"),
        ),
        (
            b"[A]\r\nx=1\r\njunk\r\ny=2\r\n[B]\r\n",
            "A",
            Some(b"[B]\r\n"),
        ),
        (
            b"[A]\r\nx=1\r\n# h\r\n\r\n[B]\r\n",
            "A",
            Some(b"\r\n[B]\r\n"),
        ),
        (b"[A]\r\n;c\r\n\r\n[B]\r\n", "A", Some(b";c\r\n\r\n[B]\r\n")),
        (b"  [A]  \r\nx=1\r\n[B]\r\n", "A", Some(b"  [B]\r\n")),
        (
            b"[A]\r\n  x=1  \r\n  ;c\r\n[B]\r\n",
            "A",
            Some(b"  ;c\r\n[B]\r\n"),
        ),
        (b"[A]\r\nx=1\r\n\r\n\r\n", "A", Some(b"")),
        (b"[A]\r\njunk\r\n[B]\r\n", "A", Some(b"[B]\r\n")),
        (b"[A]\r\nx=1", "B", Some(b"[A]\r\nx=1\r\n")),
        (b"[A]\r\nx=1\r\n\x08", "B", None),
        (b"[A]\rx=1\r[B]\ry=2\r", "A", Some(b"[B]\ry=2\r\r\n")),
        (b"[A]\r\n=1\r\n;c\r\n[B]\r\n", "A", Some(b";c\r\n[B]\r\n")),
        (b"[A]\r\nx=1\r\n;c\r\n", "A", Some(b";c\r\n")),
        (b"[A]\r\nx=1\r\n;c\r\n\r\n", "A", Some(b"")),
        (b"[A]\r\nx=1\r\n\r\n;c\r\n", "A", Some(b"\r\n;c\r\n")),
        (b"[A]\r\n\r\n", "A", Some(b"")),
        (b"[A]\r\n;c\r\n", "A", Some(b";c\r\n")),
        (b"[A]\r\nx=1\r\n  \r\n\t\r\n", "A", Some(b"")),
        (
            b"[Z]\r\nq=1\r\n[A]\r\nx=1\r\n\r\n",
            "A",
            Some(b"[Z]\r\nq=1\r\n"),
        ),
    ];
    for (old, section, want) in cases {
        assert_eq!(
            removed_section(old, section.as_bytes()).as_deref(),
            *want,
            "{:?} [{section}]",
            String::from_utf8_lossy(old)
        );
    }
}
