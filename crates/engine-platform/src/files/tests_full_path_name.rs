use super::*;

/// `GetFullPathNameA` of `name` with a `size`-byte buffer: the answer, the text (empty when
/// the buffer was left untouched), the file part's offset in the buffer (0 for null,
/// `0xcccccccc` untouched) and the last error.
fn full(e: &mut Engine, name: &str, size: u32) -> (u32, String, u32, u32) {
    let at = e.mem.alloc(0x400);
    e.mem.set_cstr(at, name.as_bytes());
    let buffer = at + 0x100;
    let part = at + 0x300;
    e.mem.write(buffer, &[0xcc; 5]);
    e.mem.set_u32(part, 0xcccc_cccc);
    e.kernel.last_error = 0x1234;
    let n = get_full_path_name_a(e, Ptr::new(at), size, Ptr::new(buffer), Ptr::new(part));
    let text = if e.mem.u8(buffer) == 0xcc {
        String::new()
    } else {
        String::from_utf8(e.mem.cstr(buffer).to_vec()).unwrap_or_default()
    };
    let p = e.mem.u32(part);
    let offset = if p == 0 || p == 0xcccc_cccc {
        p
    } else {
        p - buffer
    };
    (n, text, offset, e.kernel.last_error)
}

/// Every row of the measurement (2026-10-27), with the current directory `C:\G\F` in place
/// of the scratch folder's: the text, the length, the file part and the last error.
#[test]
fn full_path_names_follow_the_measured_rows() {
    let mut e = Engine::new();
    e.kernel.current_directory = br"C:\G\F".to_vec();
    let rows: &[(&str, &str, u32)] = &[
        (
            r"Data\Video\FNVIntro.bik",
            r"C:\G\F\Data\Video\FNVIntro.bik",
            18,
        ),
        ("Data/Video/a.bik", r"C:\G\F\Data\Video\a.bik", 18),
        (r".\Data\x", r"C:\G\F\Data\x", 12),
        (r"..\x\y", r"C:\G\x\y", 7),
        (r"Data\..\y", r"C:\G\F\y", 7),
        (r"\root\x", r"C:\root\x", 8),
        ("C:x", r"C:\G\F\x", 7),
        (r"C:\a\b", r"C:\a\b", 5),
        (r"a\\b", r"C:\G\F\a\b", 9),
        ("x.", r"C:\G\F\x", 7),
        ("x ", r"C:\G\F\x", 7),
        (r"Data\Video\", r"C:\G\F\Data\Video\", 0),
        ("a/./b/../c", r"C:\G\F\a\c", 9),
        (r"C:\a\..\..\..\b", r"C:\b", 3),
    ];
    for &(name, text, part) in rows {
        assert_eq!(
            full(&mut e, name, 260),
            (text.len() as u32, text.into(), part, 0x1234),
            "{name:?}"
        );
        // Four bytes: the length with its terminator, the buffer untouched (the file part
        // was not measured here).
        let (n, short, _, error) = full(&mut e, name, 4);
        assert_eq!(
            (n, short, error),
            (text.len() as u32 + 1, String::new(), 0x1234),
            "{name:?} with four bytes"
        );
    }
    for size in [260, 4] {
        let (n, text, _, error) = full(&mut e, "", size);
        assert_eq!((n, text, error), (0, String::new(), 123), "empty, {size}");
    }
}
