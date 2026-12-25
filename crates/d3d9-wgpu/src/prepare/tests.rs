//! Tests for `prepare`.

use super::*;

fn entry() -> Entry {
    Entry {
        vs: 0x0123_4567_89ab_cdef,
        ps: 0xfedc_ba98_7654_3210,
        decl: vec![(0, 0, 2, 0, 0), (0, 12, 4, 10, 0), (1, 0, 1, 5, 1)],
        strides: [20, 8, 0, 0, 0, 0, 0, 0],
        topology: 4,
        index32: false,
        colours: [Some(113), None, Some(21), None],
        depth: Some(75),
        states: std::array::from_fn(|i| i as u32 * 7 + u32::from(i == 21) * 0xFFFF_FF00),
        samples: 8,
        filterable: 0b1011,
        atoc: true,
        count: false,
        clip: 3,
    }
}

#[test]
fn an_entry_reads_back_as_it_was_written() {
    let e = entry();
    assert_eq!(Entry::parse(&e.line()), Some(e.clone()));
    let none = Entry {
        decl: Vec::new(),
        colours: [None; 4],
        depth: None,
        ..e
    };
    assert_eq!(Entry::parse(&none.line()), Some(none));
}

#[test]
fn damaged_or_foreign_lines_are_skipped() {
    let line = entry().line();
    for bad in [
        "",
        "p2 0 0",
        // The first version, whose hashes came from the map hasher.
        &line.replacen("p2", "p1", 1),
        &line[..line.len() - 2],
        &line.replace(" 8 ", " eight "),
        &line.replacen("p2", "p0", 1),
        "junk junk junk junk junk junk junk junk junk junk junk junk junk junk junk",
    ] {
        assert_eq!(Entry::parse(bad), None, "{bad}");
    }
    let mut l = List::default();
    let text = format!("{line}\nnot a line\n{line}\n");
    assert_eq!(l.merge(&text), (1, 1));
    assert_eq!(l.entries.len(), 1);
    assert_eq!(l.text(), format!("{line}\n"));
}

/// A caster kind's `c1` line reads back as it was written, cut-out or not; a damaged one, or a
/// pipeline line of the other list, is skipped.
#[test]
fn a_caster_kinds_line_reads_back_as_it_was_written() {
    for (n, what) in CASTER_PIPES.into_iter().enumerate() {
        for cutout in [false, true] {
            let c = Caster {
                what,
                cutout,
                draw: entry(),
            };
            let line = c.line();
            assert!(
                line.starts_with(&format!("c1 {n} {} p2 ", u8::from(cutout))),
                "{line}"
            );
            assert_eq!(Caster::parse(&line), Some(c));
        }
    }
    let line = entry().line();
    for bad in [
        line.clone(),
        format!("c1 0 2 {line}"),
        format!("c1 4 0 {line}"),
        format!("c1 0 1 {}", &line[..line.len() - 2]),
        format!("c2 0 0 {line}"),
        "c1 0 1".to_string(),
    ] {
        assert_eq!(Caster::parse(&bad), None, "{bad}");
    }
}

/// A fixed-function shader's `f1` line reads back as its tokens, once; a damaged one (not
/// hexadecimal, no version or end token) is skipped like any line the list cannot read.
#[test]
fn a_fixed_function_shaders_line_reads_back_once() {
    let tokens = vec![
        0xFFFF_0300u32,
        0x0200_001F,
        0x8000_000A,
        0x900F_0000,
        0xFFFF,
    ];
    let line = shader_line(&tokens);
    assert_eq!(line, "f1 ffff0300,200001f,8000000a,900f0000,ffff");
    assert_eq!(parse_shader_line(&line), Some(tokens.clone()));
    for bad in [
        "f1 ",
        "f1 ffff0300,zz,ffff",
        "f1 200001f,ffff",
        "f1 ffff0300,200001f",
    ] {
        assert_eq!(parse_shader_line(bad), None, "{bad}");
    }
    let mut l = List::default();
    let text = format!("{line}\n{}\n{line}\nf1 junk\n", entry().line());
    assert_eq!(l.merge(&text), (1, 1));
    assert_eq!(l.shaders, vec![tokens]);
    assert_eq!(l.text(), format!("{line}\n{}\n", entry().line()));
}

#[test]
fn the_bytecode_hash_is_the_same_each_time_and_differs_for_other_tokens() {
    let a = [
        0xFFFE_0200u32,
        0x0200_001F,
        0x8000_0000,
        0x900F_0000,
        0xFFFF,
    ];
    let mut b = a;
    b[3] ^= 1;
    assert_eq!(bytecode_hash(&a), bytecode_hash(&a));
    assert_ne!(bytecode_hash(&a), bytecode_hash(&b));
    assert_ne!(bytecode_hash(&a), bytecode_hash(&a[..4]));
    // Pinned: 64-bit FNV-1a of these five tokens' 20 little-endian bytes. A change here would make
    // the shipped list (`data/pipelines.txt`) match nothing.
    assert_eq!(bytecode_hash(&a), 0x19e4_37ae_3a91_6934);
}
