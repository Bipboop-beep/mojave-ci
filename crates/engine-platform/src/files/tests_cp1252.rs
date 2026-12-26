use super::code_page::cp1252::{to_ansi, to_wide};

#[test]
fn code_page_1252_converts_as_windows_does() {
    assert_eq!(
        to_wide(b"Caf\xe9 \x80\x81\x9f"),
        [0x43, 0x61, 0x66, 0xe9, 0x20, 0x20ac, 0x81, 0x178]
    );
    // Every byte comes back as itself.
    let all: Vec<u8> = (0..=0xffu8).collect();
    assert_eq!(to_ansi(&to_wide(&all)), all);
    // Best fit where the page has a near character, `?` where it has none (measured:
    // `łodz.txt` is `lodz.txt`, `Жuk.txt` `?uk.txt`, `日本.txt` `??.txt`).
    let units = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
    assert_eq!(to_ansi(&units("\u{142}odz.txt")), b"lodz.txt");
    assert_eq!(to_ansi(&units("\u{416}uk.txt")), b"?uk.txt");
    assert_eq!(to_ansi(&units("\u{65e5}\u{672c}.txt")), b"??.txt");
    assert_eq!(to_ansi(&units("Caf\u{e9}.esp")), b"Caf\xe9.esp");
    // A character outside the first 65,536 (two units) is two `?`, as Windows gives it
    // (`code_page::tests::the_tables_are_windows_own`); a lone half one.
    assert_eq!(to_ansi(&units("\u{1f600}x")), b"??x");
    assert_eq!(to_ansi(&[0xd800, 0x78]), b"?x");
}

/// The table is Windows' own: every byte as `MultiByteToWideChar(1252)` turns it, and every
/// unit of the first 65,536 as `WideCharToMultiByte(1252)` turns it.
#[cfg(windows)]
#[test]
fn the_measured_1252_table_is_windows_own() {
    extern "system" {
        fn MultiByteToWideChar(
            page: u32,
            flags: u32,
            text: *const u8,
            len: i32,
            out: *mut u16,
            cap: i32,
        ) -> i32;
        fn WideCharToMultiByte(
            page: u32,
            flags: u32,
            text: *const u16,
            len: i32,
            out: *mut u8,
            cap: i32,
            default: *const u8,
            used: *mut i32,
        ) -> i32;
    }
    for b in 0x80..=0xffu8 {
        let mut out = [0u16; 2];
        // SAFETY: one byte in, room for two units out.
        let n = unsafe { MultiByteToWideChar(1252, 0, &b, 1, out.as_mut_ptr(), 2) };
        assert_eq!(to_wide(&[b]), out[..n as usize], "{b:#x}");
    }
    for u in (0x80..=0xffffu16).filter(|u| !(0xd800..=0xdfff).contains(u)) {
        let mut out = [0u8; 4];
        // SAFETY: one unit in, room for four bytes out; no default character.
        let n = unsafe {
            WideCharToMultiByte(
                1252,
                0,
                &u,
                1,
                out.as_mut_ptr(),
                4,
                std::ptr::null(),
                std::ptr::null_mut(),
            )
        };
        assert_eq!(to_ansi(&[u]), out[..n as usize], "{u:#x}");
    }
}
