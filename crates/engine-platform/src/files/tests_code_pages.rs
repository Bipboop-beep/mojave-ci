use super::code_page::StandIn;
use super::*;

/// A stand-in code page on this thread while it lives.
pub(crate) struct Page;

impl Page {
    pub(crate) fn new(page: &'static StandIn) -> Page {
        code_page::stand_in(Some(page));
        Page
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        code_page::stand_in(None);
    }
}

fn one(_: &[u8]) -> usize {
    1
}

// 1252: bytes A0..FF are U+00A0..U+00FF; best fit for the measured `ł`; `?` otherwise.
fn cp1252_to_wide(b: &[u8]) -> Vec<u16> {
    b.iter()
        .map(|&c| {
            if (0x80..0xa0).contains(&c) {
                0xfffd
            } else {
                u16::from(c)
            }
        })
        .collect()
}
// Unit by unit, as Windows turns a single-byte page: a surrogate pair is two `?`.
fn cp1252_to_ansi(u: &[u16]) -> Vec<u8> {
    u.iter()
        .map(|&c| match c {
            c if c < 0x80 || (0xa0..=0xff).contains(&c) => c as u8,
            0x142 => b'l',
            0x141 => b'L',
            _ => b'?',
        })
        .collect()
}
pub(crate) static CP1252: StandIn = StandIn {
    to_wide: cp1252_to_wide,
    to_ansi: cp1252_to_ansi,
    char_len: one,
};

// 932 (Shift-JIS): a few double-byte characters, among them two whose second byte is `\`
// (ソ 83 5C, 表 95 5C) and one whose second byte is `A` (ア 83 41); half-width katakana single.
const SJIS: [(u16, [u8; 2]); 5] = [
    (0x30bd, [0x83, 0x5c]),
    (0x8868, [0x95, 0x5c]),
    (0x65e5, [0x93, 0xfa]),
    (0x672c, [0x96, 0x7b]),
    (0x30a2, [0x83, 0x41]),
];
fn sjis_lead(b: u8) -> bool {
    matches!(b, 0x81..=0x9f | 0xe0..=0xfc)
}
fn cp932_char_len(b: &[u8]) -> usize {
    if sjis_lead(b[0]) && b.len() > 1 {
        2
    } else {
        1
    }
}
fn cp932_to_wide(b: &[u8]) -> Vec<u16> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < b.len() {
        if cp932_char_len(&b[at..]) == 2 {
            let pair = [b[at], b[at + 1]];
            out.push(SJIS.iter().find(|s| s.1 == pair).map_or(0xfffd, |s| s.0));
            at += 2;
        } else {
            out.push(match b[at] {
                c @ 0..=0x7f => u16::from(c),
                c @ 0xa1..=0xdf => 0xff61 + u16::from(c - 0xa1),
                _ => 0xfffd,
            });
            at += 1;
        }
    }
    out
}
fn cp932_to_ansi(u: &[u16]) -> Vec<u8> {
    let mut out = Vec::new();
    for &c in u {
        match c {
            0..=0x7f => out.push(c as u8),
            0xff61..=0xff9f => out.push((c - 0xff61) as u8 + 0xa1),
            _ => match SJIS.iter().find(|s| s.0 == c) {
                Some(s) => out.extend_from_slice(&s.1),
                None => out.push(b'?'),
            },
        }
    }
    out
}
pub(crate) static CP932: StandIn = StandIn {
    to_wide: cp932_to_wide,
    to_ansi: cp932_to_ansi,
    char_len: cp932_char_len,
};

// 65001: UTF-8.
fn utf8_to_wide(b: &[u8]) -> Vec<u16> {
    String::from_utf8_lossy(b).encode_utf16().collect()
}
fn utf8_to_ansi(u: &[u16]) -> Vec<u8> {
    String::from_utf16_lossy(u).into_bytes()
}
fn utf8_char_len(b: &[u8]) -> usize {
    code_page::utf8_len(b[0])
}
pub(super) static CP65001: StandIn = StandIn {
    to_wide: utf8_to_wide,
    to_ansi: utf8_to_ansi,
    char_len: utf8_char_len,
};

/// The bytes the current page gives a Unicode name.
fn ansi(name: &str) -> Vec<u8> {
    code_page::to_ansi(&name.encode_utf16().collect::<Vec<u16>>())
}

/// A scratch folder of the test's own under the system's temporary folder.
fn scratch(test: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("nv-rs-cp-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The folder as the game names it: off Windows on drive Z: (`super::super::host_paths`),
/// so it is a full path to the game's file calls whatever their current folder.
fn folder_bytes(dir: &std::path::Path) -> Vec<u8> {
    #[cfg(windows)]
    let named = dir.to_string_lossy().into_owned();
    #[cfg(not(windows))]
    let named = engine_core::exe::game_view(&dir.to_string_lossy());
    named.into_bytes()
}

/// A `WIN32_FIND_DATAA` in guest memory with 0xAA after it, filled with 0xAA.
fn find_data(e: &mut Engine) -> u32 {
    let at = e.mem.alloc(0x200);
    e.mem.write(at, &[0xaa; 0x200]);
    at
}

fn listed() -> Listed {
    Listed {
        attributes: FILE_ATTRIBUTE_ARCHIVE,
        size: 1,
        created: 2,
        accessed: 3,
        written: 4,
        tag: 0,
    }
}

/// A name whose ANSI form does not fit `cFileName` is cut to whole characters within 259
/// bytes and a zero, `cAlternateFileName` and everything after the structure are left as
/// they were, and the answer is `ERROR_MORE_DATA` (measured with the UTF-8 code page: the
/// 260-byte name gave 259 bytes, the 264- and 304-byte names 258). One that fits with its
/// zero is written whole.
#[test]
fn a_name_too_long_for_cfilename_is_never_written_past_it() {
    let mut e = Engine::new();
    let check = |e: &mut Engine, name: &[u8], want: Result<(), u32>, kept: usize| {
        let d = find_data(e);
        let got = write_listed(e, Ptr::new(d), &listed(), &ansi_text(name), "SHORT~1.TXT");
        assert_eq!(got, want);
        assert_eq!(
            e.mem.u32(d),
            FILE_ATTRIBUTE_ARCHIVE,
            "the fields before are written"
        );
        assert_eq!(e.mem.cstr(d + 0x2c), name[..kept].to_vec());
        assert!(kept < NAME_FIELD);
        let after = e.mem.bytes(d + 0x140, 0xc0);
        assert!(
            after.iter().all(|&b| b == 0xaa),
            "nothing past the structure"
        );
        let alternate = e.mem.bytes(d + 0x130, 14);
        if want.is_ok() {
            assert_eq!(e.mem.cstr(d + 0x130), b"SHORT~1.TXT");
        } else {
            assert!(
                alternate.iter().all(|&b| b == 0xaa),
                "cAlternateFileName kept"
            );
        }
    };
    {
        let _page = Page::new(&CP65001);
        let zh = "\u{416}";
        let fits = ansi(&format!("{}a", zh.repeat(129)));
        assert_eq!(fits.len(), 259);
        check(&mut e, &fits, Ok(()), 259);
        let exact = ansi(&format!("{}ab", zh.repeat(129)));
        check(&mut e, &exact, Err(ERROR_MORE_DATA), 259);
        let over = ansi(&format!("{}.txt", zh.repeat(130)));
        check(&mut e, &over, Err(ERROR_MORE_DATA), 258);
        let cjk = ansi(&format!("{}.txt", "\u{65e5}".repeat(100)));
        assert_eq!(cjk.len(), 304);
        check(&mut e, &cjk, Err(ERROR_MORE_DATA), 258);
    }
    {
        // 932: a pair is never split, its second byte `\` or not.
        let _page = Page::new(&CP932);
        let so = "\u{30bd}";
        let fits = ansi(&format!("\u{ff71}{}", so.repeat(129)));
        assert_eq!(fits.len(), 259);
        check(&mut e, &fits, Ok(()), 259);
        let over = ansi(&format!("\u{ff71}\u{ff71}{}", so.repeat(129)));
        assert_eq!(over.len(), 260);
        check(&mut e, &over, Err(ERROR_MORE_DATA), 258);
        assert_eq!(over[257], 0x5c, "the last pair kept whole ends in 0x5C");
    }
    // The other two writers cut the same way.
    let _page = Page::new(&CP65001);
    let over = ansi(&format!("{}.txt", "\u{416}".repeat(130)));
    let d = find_data(&mut e);
    let entry = Entry {
        name: ansi_text(&over),
        short: Some(String::new()),
        attributes: FILE_ATTRIBUTE_ARCHIVE,
        size: 0,
        created: 0,
        accessed: 0,
        written: 0,
    };
    assert_eq!(
        write_entry(&mut e, Ptr::new(d), &entry, "x"),
        Err(ERROR_MORE_DATA)
    );
    assert_eq!(e.mem.cstr(d + 0x2c).len(), 258);
    assert!(e.mem.bytes(d + 0x130, 0xd0).iter().all(|&b| b == 0xaa));
    // An 8.3 name too long for its field (not seen on Windows) fails after the name.
    let d = find_data(&mut e);
    assert_eq!(
        write_names(&mut e, d, b"a.txt", b"0123456789ABCD"),
        Err(ERROR_MORE_DATA)
    );
    assert!(e.mem.bytes(d + 0x130, 0xd0).iter().all(|&b| b == 0xaa));
}

/// Files the game made in this run whose names do not fit `cFileName`, found by a wildcard
/// search on every platform: `FindNextFileA` answers FALSE with `ERROR_MORE_DATA` and the next
/// call goes on with the entry after it; a search whose first entry does not fit answers
/// `INVALID_HANDLE_VALUE` with `ERROR_MORE_DATA` and no handle (measured).
#[test]
fn a_search_passes_a_name_too_long_with_more_data() {
    let _page = Page::new(&CP65001);
    let dir = scratch("long-run");
    let mut e = Engine::new();
    let folder = folder_bytes(&dir);
    let run = |e: &mut Engine, name: &str| {
        let mut full = folder.clone();
        full.push(b'\\');
        full.extend_from_slice(&ansi(name));
        let k = key(&full);
        state!(e).disk.files.insert(k.clone(), vec![1]);
        state!(e).disk.entries.insert(
            k,
            Entry {
                name: ansi_text(&ansi(name)),
                short: Some(String::new()),
                attributes: FILE_ATTRIBUTE_ARCHIVE,
                size: 1,
                created: 0,
                accessed: 0,
                written: 0,
            },
        );
    };
    let day = "\u{65e5}";
    run(&mut e, &format!("{day}.txt"));
    run(&mut e, &format!("{day}{day}.txt"));
    run(&mut e, &format!("{}.txt", day.repeat(100)));
    run(&mut e, &format!("{}\u{672c}.txt", day.repeat(2)));
    let mut pattern = folder.clone();
    pattern.push(b'\\');
    pattern.extend_from_slice(&ansi(&format!("{day}*")));
    let name = e.mem.alloc(0x400);
    e.mem.set_cstr(name, &pattern);
    let d = find_data(&mut e);
    let h = find_first_file_a(&mut e, Ptr::new(name), Ptr::new(d));
    assert_ne!(h, INVALID_HANDLE_VALUE);
    assert_eq!(e.mem.cstr(d + 0x2c), ansi(&format!("{day}.txt")));
    let mut answers = Vec::new();
    loop {
        let ok = find_next_file_a(&mut e, h, Ptr::new(d));
        let err = e.kernel.last_error;
        answers.push((
            ok,
            if ok == 0 { err } else { 0 },
            e.mem.cstr(d + 0x2c).len(),
        ));
        if ok == 0 && err == ERROR_NO_MORE_FILES {
            break;
        }
    }
    // 日日.txt (10 bytes), then the 100-character name (passed: 234), then 日日本.txt.
    assert_eq!(
        answers,
        [
            (1, 0, 10),
            (0, ERROR_MORE_DATA, 258),
            (1, 0, 13),
            (0, ERROR_NO_MORE_FILES, 13)
        ]
    );
    find_close(&mut e, h);
    // Only the long name found: no handle.
    let mut only = folder.clone();
    only.push(b'\\');
    only.extend_from_slice(&ansi(&format!("{}*", day.repeat(50))));
    e.mem.set_cstr(name, &only);
    e.kernel.last_error = 0;
    let h = find_first_file_a(&mut e, Ptr::new(name), Ptr::new(d));
    assert_eq!(h, INVALID_HANDLE_VALUE);
    assert_eq!(e.kernel.last_error, ERROR_MORE_DATA);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The merge of the run's files into the player's entries: for ASCII names exactly the order
/// every search answered before (all entries by upper-case bytes, `.` and `..` first), and
/// names outside ASCII by NTFS's upper-cased UTF-16 key (`é` after `Z`, `ł` after `é`).
#[test]
fn the_run_s_files_merge_into_the_player_s_order() {
    let _page = Page::new(&CP1252);
    let disk = |name: &str| Found::Disk {
        path: std::path::PathBuf::from("C:\\d").join(name),
        name: wide_to_ansi(&name.encode_utf16().collect::<Vec<u16>>()),
        short: String::new(),
        directory: false,
        listed: None,
    };
    let run = |name: &str| {
        Found::Run(Entry {
            name: ansi_text(&ansi(name)),
            short: Some(String::new()),
            attributes: 0,
            size: 0,
            created: 0,
            accessed: 0,
            written: 0,
        })
    };
    // ASCII: every split of a mixed set between player and run gives the old order.
    let names = [
        ".",
        "..",
        "a.esm",
        "A_B.esp",
        "aB.esp",
        "Data",
        "fallout - meshes.bsa",
        "FalloutNV.esm",
        "nvse",
        "Save 1.fos",
        "save 10.fos",
        "SAVE 2.fos",
        "z~1.txt",
        "_x",
        "1.txt",
        "~tmp",
        "[a]",
        "a.b.c",
    ];
    let mut old: Vec<&str> = names.to_vec();
    old.sort_by_key(|n| {
        let rank = match *n {
            "." => 0,
            ".." => 1,
            _ => 2,
        };
        (rank, n.to_ascii_uppercase())
    });
    for mask in [
        0u32,
        0b10_1010_1010_1010_1010,
        0x3_ffff,
        0b01_0101_0101_0101_0101,
        0x2_4924,
    ] {
        let mut players: Vec<&str> = Vec::new();
        let mut runs: Vec<&str> = Vec::new();
        for (i, n) in old.iter().enumerate() {
            if *n == "." || *n == ".." || mask & (1 << i) == 0 {
                players.push(n);
            } else {
                runs.push(n);
            }
        }
        runs.reverse();
        let got: Vec<String> = in_order(
            players.iter().map(|n| disk(n)).collect(),
            runs.iter().map(|n| run(n)).collect(),
        )
        .iter()
        .map(|f| f.name().to_string())
        .collect();
        assert_eq!(got, old, "mask {mask:#x}");
    }
    // Outside ASCII: the run's été and Zeta merge between the player's entries by NTFS's key.
    let got: Vec<Vec<u8>> = in_order(
        vec![
            disk("."),
            disk(".."),
            disk("plain.txt"),
            disk("\u{c9}u.txt"),
            disk("\u{142}odz.txt"),
            disk("\u{416}uk.txt"),
        ],
        vec![run("\u{ff}.txt"), run("\u{e9}t\u{e9}.txt"), run("Zeta")],
    )
    .iter()
    .map(|f| ansi_bytes(f.name()))
    .collect();
    // été (upper-cased ÉTÉ) comes before the player's Éu: NTFS folds é to É. ÿ (Ÿ, U+0178)
    // goes between łodz and Жuk by their host names, not their ANSI forms (`lodz`, `?uk`).
    let want: [&[u8]; 9] = [
        b".",
        b"..",
        b"plain.txt",
        b"Zeta",
        b"\xe9t\xe9.txt",
        b"\xc9u.txt",
        b"lodz.txt",
        b"\xff.txt",
        b"?uk.txt",
    ];
    assert_eq!(got, want);
}

/// The measured folder (`findfile-ansi-2026-11-14.txt`, without its junction and the link
/// whose target is gone): listed in Windows' order with its names in the code page
/// (`é` as E9, `ł` best fit to `l`, `Ж` and `日本` as `?`). On Windows also through
/// `FindFirstFileA`/`FindNextFileA`; elsewhere through the listing (file times are only
/// provided on Windows), and with the system's page there (1252 off Windows) the same.
#[test]
fn the_measured_folder_lists_in_windows_order() {
    let dir = scratch("order");
    for name in [
        "plain.txt",
        "\u{e9}t\u{e9}.txt",
        "\u{142}odz.txt",
        "\u{416}uk.txt",
        "\u{65e5}\u{672c}.txt",
    ] {
        std::fs::write(dir.join(name), b"a").unwrap();
    }
    std::fs::create_dir(dir.join("target")).unwrap();
    let want: [&[u8]; 8] = [
        b".",
        b"..",
        b"plain.txt",
        b"target",
        b"\xe9t\xe9.txt",
        b"lodz.txt",
        b"?uk.txt",
        b"??.txt",
    ];
    {
        let _page = Page::new(&CP1252);
        let names: Vec<Vec<u8>> = listing(&dir, b"*", "test")
            .unwrap()
            .iter()
            .map(|f| ansi_bytes(f.name()))
            .collect();
        assert_eq!(names, want);
        #[cfg(windows)]
        {
            let mut e = Engine::new();
            let mut all = folder_bytes(&dir);
            all.extend_from_slice(b"\\*");
            let name = e.mem.alloc(0x400);
            e.mem.set_cstr(name, &all);
            let d = find_data(&mut e);
            let h = find_first_file_a(&mut e, Ptr::new(name), Ptr::new(d));
            let mut got = vec![e.mem.cstr(d + 0x2c)];
            while find_next_file_a(&mut e, h, Ptr::new(d)) != 0 {
                got.push(e.mem.cstr(d + 0x2c));
            }
            assert_eq!(got, want);
        }
    }
    // Off Windows the system's page is 1252 itself (measured from Windows, best fit too).
    #[cfg(not(windows))]
    {
        let names: Vec<Vec<u8>> = listing(&dir, b"*", "test")
            .unwrap()
            .iter()
            .map(|f| ansi_bytes(f.name()))
            .collect();
        assert_eq!(names, want);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Two host names with one ANSI name (`lodz.txt`, and `łodz.txt` best fit to it): both are
/// listed, the real one first (NTFS's order), and the name opens the real file; the `?` form
/// of a name opens nothing, with `ERROR_INVALID_NAME` (measured).
#[test]
fn two_host_names_with_one_ansi_name() {
    let _page = Page::new(&CP1252);
    let dir = scratch("alias");
    std::fs::write(dir.join("lodz.txt"), b"real").unwrap();
    std::fs::write(dir.join("\u{142}odz.txt"), b"other").unwrap();
    std::fs::write(dir.join("\u{416}uk.txt"), b"q").unwrap();
    let names: Vec<String> = listing(&dir, b"*.txt", "test")
        .unwrap()
        .iter()
        .map(|f| f.name().to_string())
        .collect();
    assert_eq!(names, ["lodz.txt", "lodz.txt", "?uk.txt"]);
    let mut e = Engine::new();
    assert_eq!(read_named(&mut e, &dir, b"lodz.txt"), Ok(b"real".to_vec()));
    assert_eq!(
        read_named(&mut e, &dir, b"?uk.txt"),
        Err(ERROR_INVALID_NAME)
    );
    for bad in [&b"a*b"[..], b"a<b", b"a>b", b"a|b", b"a\"b"] {
        assert_eq!(read_named(&mut e, &dir, bad), Err(ERROR_INVALID_NAME));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// `CreateFileA` of `dir\name` for reading and one `ReadFile` of up to 64 bytes: the bytes, or
/// the last error of the call that failed.
fn read_named(e: &mut Engine, dir: &std::path::Path, name: &[u8]) -> Result<Vec<u8>, u32> {
    let mut full = folder_bytes(dir);
    full.push(b'\\');
    full.extend_from_slice(name);
    let at = e.mem.alloc(0x400);
    e.mem.set_cstr(at, &full);
    let h = create_file_a(e, Ptr::new(at), GENERIC_READ, 3, 0, OPEN_EXISTING, 0x80, 0);
    if h == INVALID_HANDLE_VALUE {
        return Err(e.kernel.last_error);
    }
    let buf = e.mem.alloc(64);
    let got = e.mem.alloc(4);
    let ok = read_file(e, h, Ptr::new(buf), 64, Ptr::new(got), 0);
    let out = if ok == 0 {
        Err(e.kernel.last_error)
    } else {
        Ok(e.mem.bytes(buf, e.mem.u32(got)))
    };
    super::super::close_handle(e, h);
    out
}

/// Double-byte names whose second byte is `\` (ソ 83 5C) or an ASCII capital (ア 83 41) under
/// code page 932: the separators, the last part, the key, the host path, the matcher, the name
/// check and `GetFullPathNameA` read them character by character; such a file opens and reads.
#[test]
fn double_byte_names_keep_their_second_byte() {
    let _page = Page::new(&CP932);
    let so = b"\x83\x5c.txt";
    assert_eq!(last_part(b"C:\\d\\\x83\x5c.txt"), ansi_text(so));
    assert_eq!(separators(b"C:\\d\\\x83\x5c\\x"), [2, 4, 7]);
    assert_eq!(
        key(b"C:\\D\\\x83\x41B/\x83\x5c"),
        b"c:\\d\\\x83\x41b\\\x83\x5c"
    );
    // Off Windows this system's folders are drive Z: (`super::host_paths`).
    #[cfg(windows)]
    let in_d = b"C:\\d\\\x83\x5c.txt";
    #[cfg(not(windows))]
    let in_d = b"Z:\\d\\\x83\x5c.txt";
    assert_eq!(real_path(in_d).file_name().unwrap(), "\u{30bd}.txt");
    assert!(wild_match(b"?.TXT", so));
    assert!(!wild_match(b"\x83\x41.txt", so));
    assert!(wild_match(b"\x83\x5c*", so));
    assert!(
        !invalid_last_part(b"C:\\d\\\x83\x7c"),
        "a second byte `|` is no `|`"
    );
    assert!(invalid_last_part(b"C:\\d\\a|b"));
    assert!(in_folder(b"c:\\d\\\x83\x5c", b"c:\\d"));
    // GetFullPathNameA: the name ends in ソ, not in a separator; its file part is the name.
    let mut e = Engine::new();
    e.kernel.current_directory = b"C:\\cur".to_vec();
    let name = e.mem.alloc(0x40);
    e.mem.set_cstr(name, b"\x95\x5c");
    let buffer = e.mem.alloc(0x100);
    let part = e.mem.alloc(4);
    let n = get_full_path_name_a(
        &mut e,
        Ptr::new(name),
        0x100,
        Ptr::new(buffer),
        Ptr::new(part),
    );
    assert_eq!(e.mem.cstr(buffer), b"C:\\cur\\\x95\x5c");
    assert_eq!(n, 9);
    assert_eq!(e.mem.u32(part), buffer + 7);
    // A real file named ソ.txt opens by its 932 bytes and reads.
    let dir = scratch("dbcs");
    std::fs::write(dir.join("\u{30bd}.txt"), b"so").unwrap();
    assert_eq!(read_named(&mut e, &dir, so), Ok(b"so".to_vec()));
    let names: Vec<Vec<u8>> = listing(&dir, b"*.txt", "test")
        .unwrap()
        .iter()
        .map(|f| ansi_bytes(f.name()))
        .collect();
    assert_eq!(names, [so.to_vec()]);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A link whose target is gone is listed by the search on Windows (and found by name); off
/// Windows it is left out, as Wine leaves it out (`followed`); where no link can be made the
/// test says so (not a pass).
#[test]
fn a_link_whose_target_is_gone_is_listed_on_windows_only() {
    let dir = scratch("dangling");
    std::fs::write(dir.join("gone.txt"), b"a").unwrap();
    #[cfg(windows)]
    let linked =
        std::os::windows::fs::symlink_file(dir.join("gone.txt"), dir.join("dangling.txt")).is_ok();
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(dir.join("gone.txt"), dir.join("dangling.txt")).is_ok();
    #[cfg(not(any(windows, unix)))]
    let linked = false;
    std::fs::remove_file(dir.join("gone.txt")).unwrap();
    if !linked {
        eprintln!("SKIPPED (not a pass): no symbolic link could be made on this host");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    }
    let names: Vec<String> = listing(&dir, b"*", "test")
        .unwrap()
        .iter()
        .map(|f| f.name().to_string())
        .collect();
    #[cfg(windows)]
    assert_eq!(names, [".", "..", "dangling.txt"]);
    #[cfg(not(windows))]
    assert_eq!(names, [".", ".."]);
    #[cfg(windows)]
    {
        let mut e = Engine::new();
        let mut one = folder_bytes(&dir);
        one.extend_from_slice(b"\\dangling.txt");
        let name = e.mem.alloc(0x400);
        e.mem.set_cstr(name, &one);
        let d = find_data(&mut e);
        let h = find_first_file_a(&mut e, Ptr::new(name), Ptr::new(d));
        assert_ne!(h, INVALID_HANDLE_VALUE);
        assert_ne!(e.mem.u32(d) & FILE_ATTRIBUTE_REPARSE_POINT, 0);
        assert_eq!(e.mem.u32(d + 0x24), 0xa000_000c);
        // Opening it follows the link: nothing there.
        assert_eq!(
            read_named(&mut e, &dir, b"dangling.txt"),
            Err(ERROR_FILE_NOT_FOUND)
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// An entry that goes away after the search listed it is still answered by `FindNextFileA`
/// as the listing saw it (Windows' search keeps what it listed; off Windows the listing keeps
/// it too), so the game's loop over a folder goes on to its end.
#[test]
fn an_entry_gone_after_the_listing_is_still_answered() {
    let dir = scratch("gone-mid-listing");
    std::fs::write(dir.join("a.txt"), b"a").unwrap();
    std::fs::write(dir.join("b.txt"), b"bb").unwrap();
    let mut e = Engine::new();
    let mut query = folder_bytes(&dir);
    query.extend_from_slice(b"\\*.txt");
    let name = e.mem.alloc(0x400);
    e.mem.set_cstr(name, &query);
    let d = find_data(&mut e);
    let h = find_first_file_a(&mut e, Ptr::new(name), Ptr::new(d));
    assert_ne!(h, INVALID_HANDLE_VALUE);
    assert_eq!(e.mem.cstr(d + 0x2c), b"a.txt");
    std::fs::remove_file(dir.join("b.txt")).unwrap();
    assert_ne!(
        find_next_file_a(&mut e, h, Ptr::new(d)),
        0,
        "{}",
        e.kernel.last_error
    );
    assert_eq!(e.mem.cstr(d + 0x2c), b"b.txt");
    assert_eq!(e.mem.u32(d + 0x20), 2, "the size the listing saw");
    assert_eq!(find_next_file_a(&mut e, h, Ptr::new(d)), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A name a listing gave in the code page whose bytes also read as UTF-8 opens: `CafÃ©.esp`
/// is listed as `43 61 66 C3 A9 2E 65 73 70` (1252), which as UTF-8 reads `Café.esp`; the
/// code page's reading is there, so the bytes are read as the code page's.
#[test]
fn a_listed_name_whose_bytes_also_read_as_utf8_opens() {
    let _page = Page::new(&CP1252);
    let dir = scratch("utf8-looking");
    std::fs::write(dir.join("Caf\u{c3}\u{a9}.esp"), b"plugin").unwrap();
    let mut e = Engine::new();
    let mut query = folder_bytes(&dir);
    query.extend_from_slice(b"\\*.esp");
    let name = e.mem.alloc(0x400);
    e.mem.set_cstr(name, &query);
    let d = find_data(&mut e);
    let h = find_first_file_a(&mut e, Ptr::new(name), Ptr::new(d));
    assert_ne!(h, INVALID_HANDLE_VALUE);
    let listed = e.mem.cstr(d + 0x2c);
    assert_eq!(listed, b"Caf\xc3\xa9.esp");
    assert_eq!(read_named(&mut e, &dir, &listed), Ok(b"plugin".to_vec()));
    let _ = std::fs::remove_dir_all(&dir);
}

/// The listings' list of names in a folder whose own name the game was given in the code page
/// and whose bytes also read as UTF-8 (`CafÃ©`, listed as `43 61 66 C3 A9`): the folder is
/// found as the open finds a file (review of #697, point 1).
#[test]
fn a_folder_listed_by_bytes_that_also_read_as_utf8_is_listed() {
    let _page = Page::new(&CP1252);
    let dir = scratch("utf8-looking-folder");
    std::fs::create_dir_all(dir.join("Caf\u{c3}\u{a9}")).unwrap();
    std::fs::write(dir.join("Caf\u{c3}\u{a9}").join("x.esp"), b"x").unwrap();
    let mut e = Engine::new();
    let mut query = folder_bytes(&dir);
    query.extend_from_slice(b"\\Caf\xc3\xa9\\*.esp");
    let name = e.mem.alloc(0x400);
    e.mem.set_cstr(name, &query);
    let d = find_data(&mut e);
    let h = find_first_file_a(&mut e, Ptr::new(name), Ptr::new(d));
    assert_ne!(h, INVALID_HANDLE_VALUE, "{}", e.kernel.last_error);
    assert_eq!(e.mem.cstr(d + 0x2c), b"x.esp");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The code page's reading is tried part by part: in a folder whose own name is outside ASCII
/// (UTF-8 on the disk, as an install folder's), a listed name whose bytes also read as UTF-8
/// opens; the folder's part stays UTF-8 (review of #697, point 2).
#[test]
fn a_listed_name_opens_inside_a_folder_named_outside_ascii() {
    let _page = Page::new(&CP1252);
    let dir = scratch("dossier-\u{e9}t\u{e9}");
    std::fs::write(dir.join("Caf\u{c3}\u{a9}.esp"), b"plugin").unwrap();
    let mut e = Engine::new();
    assert_eq!(
        read_named(&mut e, &dir, b"Caf\xc3\xa9.esp"),
        Ok(b"plugin".to_vec())
    );
    // And a name that is UTF-8 on the disk opens by its UTF-8 bytes there too.
    std::fs::write(dir.join("\u{e9}t\u{e9}.esp"), b"summer").unwrap();
    assert_eq!(
        read_named(&mut e, &dir, "\u{e9}t\u{e9}.esp".as_bytes()),
        Ok(b"summer".to_vec())
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// macOS: a name stored decomposed (NFD: `e` and a combining accent, as files from macOS
/// archives often are) is listed composed, in the code page's one byte, and opens by it
/// (review of #697, point 4).
#[cfg(target_vendor = "apple")]
#[test]
fn a_decomposed_name_is_listed_composed_and_opens() {
    let _page = Page::new(&CP1252);
    let dir = scratch("nfd-name");
    std::fs::write(dir.join("Cafe\u{301}.esp"), b"nfd").unwrap();
    let mut e = Engine::new();
    let mut query = folder_bytes(&dir);
    query.extend_from_slice(b"\\*.esp");
    let name = e.mem.alloc(0x400);
    e.mem.set_cstr(name, &query);
    let d = find_data(&mut e);
    let h = find_first_file_a(&mut e, Ptr::new(name), Ptr::new(d));
    assert_ne!(h, INVALID_HANDLE_VALUE);
    let listed = e.mem.cstr(d + 0x2c);
    assert_eq!(listed, b"Caf\xe9.esp");
    assert_eq!(read_named(&mut e, &dir, &listed), Ok(b"nfd".to_vec()));
    let _ = std::fs::remove_dir_all(&dir);
}

/// The composition itself (macOS): decomposed letters become the composed ones, anything
/// else is unchanged.
#[cfg(target_vendor = "apple")]
#[test]
fn decomposed_letters_are_composed() {
    let units = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
    assert_eq!(super::composed(&units("Cafe\u{301}")), units("Caf\u{e9}"));
    assert_eq!(
        super::composed(&units("A\u{30a}n\u{303}")),
        units("\u{c5}\u{f1}")
    );
    assert_eq!(super::composed(&units("plain.esp")), units("plain.esp"));
    assert_eq!(super::composed(&units("\u{e9}")), units("\u{e9}"));
}

/// A player's file another program holds without sharing, or that the player may not read,
/// fails its open with Windows' answer (32, 5; measured) for reading and for a write open that
/// reads it into the run, instead of stopping the run at the first read.
#[test]
fn a_file_that_cannot_be_read_answers_windows_errors() {
    let dir = scratch("unreadable");
    std::fs::write(dir.join("held.txt"), b"held").unwrap();
    let mut e = Engine::new();
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        let holder = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(dir.join("held.txt"))
            .unwrap();
        assert_eq!(
            read_named(&mut e, &dir, b"held.txt"),
            Err(ERROR_SHARING_VIOLATION)
        );
        let mut full = folder_bytes(&dir);
        full.extend_from_slice(b"\\held.txt");
        let at = e.mem.alloc(0x400);
        e.mem.set_cstr(at, &full);
        let h = create_file_a(
            &mut e,
            Ptr::new(at),
            GENERIC_WRITE,
            0,
            0,
            OPEN_EXISTING,
            0x80,
            0,
        );
        assert_eq!(h, INVALID_HANDLE_VALUE);
        assert_eq!(e.kernel.last_error, ERROR_SHARING_VIOLATION);
        assert!(
            state!(e).disk.files.is_empty(),
            "not taken into the run empty"
        );
        // CopyFileA and MoveFileA of it answer the same (Windows' own fail with 32 too: the
        // source cannot be opened, or renamed while held).
        let mut to = folder_bytes(&dir);
        to.extend_from_slice(b"\\moved.txt");
        let target = e.mem.alloc(0x400);
        e.mem.set_cstr(target, &to);
        assert_eq!(copy_file_a(&mut e, Ptr::new(at), Ptr::new(target), 0), 0);
        assert_eq!(e.kernel.last_error, ERROR_SHARING_VIOLATION);
        assert_eq!(move_file_a(&mut e, Ptr::new(at), Ptr::new(target)), 0);
        assert_eq!(e.kernel.last_error, ERROR_SHARING_VIOLATION);
        assert!(state!(e).disk.files.is_empty() && state!(e).disk.deleted.is_empty());
        drop(holder);
        assert_eq!(read_named(&mut e, &dir, b"held.txt"), Ok(b"held".to_vec()));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join("held.txt");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
        if std::fs::File::open(&path).is_ok() {
            eprintln!("SKIPPED (not a pass): this user reads a file of mode 000 (root)");
        } else {
            assert_eq!(
                read_named(&mut e, &dir, b"held.txt"),
                Err(ERROR_ACCESS_DENIED)
            );
        }
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    }
    let _ = std::fs::remove_dir_all(&dir);
}
