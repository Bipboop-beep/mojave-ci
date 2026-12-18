//! Differential tests for `NiShaderConstantMap` (`gamebryo-033`, 15 functions).

use super::math_world::object_world;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{shader_constant_map, NIMAIN};

const FIRST_TABLE: u32 = 0x011f_6024;
const FIRST_TABLE_COUNT: u32 = 0x011f_6028;
const SECOND_TABLE: u32 = 0x011f_602c;
const SECOND_TABLE_COUNT: u32 = 0x011f_6030;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;

const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const CONSTRUCT_ARRAY: u32 = 0x0040_1050;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const GET_FIXED_STRING: u32 = 0x00a5_b690;
const STRCPY_S: u32 = 0x00ec_65a6;
const STRCHR: u32 = 0x00ec_7690;
const ISDIGIT: u32 = 0x00ec_8860;
const STRTOK_S: u32 = 0x00ec_c5f8;
const ATOL: u32 = 0x00ec_a6d3;
const BOUNDED_COPY: u32 = 0x0040_4d80;
const NI_STRICMP: u32 = 0x00aa_1360;

fn setup_map_world(e: &mut Engine) -> (u32, u32) {
    object_world(e);
    e.map(0x0109_b000, 0x1000);
    e.map(0x011f_6000, 0x1000);
    let empty = e.mem.alloc(16) + 8;
    let named = e.mem.alloc(16) + 8;
    e.mem.set_u32(named - 8, 10);
    e.mem.set_u32(EMPTY_FIXED_STRING, empty);
    e.register(MEMORY_MANAGER_ALLOCATE, |e, a| {
        e.mem.alloc(a[1].max(1)).into_ret()
    });
    e.register(CONSTRUCT_ARRAY, |e, a| {
        for i in 0..a[2] {
            e.call(a[3], &args![a[0] + i * a[1]]);
        }
        Ret::default()
    });
    e.register_double(FIXED_STRING_CONSTRUCT, move |e, a| {
        e.mem.set_u32(a[0], named);
        a[0].into_ret()
    });
    e.register_double(GET_FIXED_STRING, move |_, a| {
        if a[0] == 0 { empty } else { named }.into_ret()
    });
    (empty, named)
}

fn register_key_parse_doubles(e: &mut Engine) {
    e.register(STRCPY_S, |e, a| {
        let s = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &s);
        0u32.into_ret()
    });
    e.register(STRCHR, |e, a| {
        let s = e.mem.cstr(a[0]);
        let needle = a[1].to_le_bytes()[0];
        match s.iter().position(|&b| b == needle) {
            Some(pos) => a[0].wrapping_add(pos as u32).into_ret(),
            None => 0u32.into_ret(),
        }
    });
    e.register(ISDIGIT, |_, a| {
        let b = a[0].to_le_bytes()[0];
        u32::from(b.is_ascii_digit()).into_ret()
    });
    e.register(STRTOK_S, |e, a| {
        let ctx = a[2];
        let start = if a[0] != 0 { a[0] } else { e.mem.u32(ctx) };
        if start == 0 {
            return 0u32.into_ret();
        }
        let s = e.mem.cstr(start);
        if s.is_empty() {
            e.mem.set_u32(ctx, 0);
            return 0u32.into_ret();
        }
        if let Some(pos) = s.iter().position(|&b| b == b'_') {
            e.mem.set_u8(start + pos as u32, 0);
            e.mem.set_u32(ctx, start + pos as u32 + 1);
        } else {
            e.mem.set_u32(ctx, 0);
        }
        start.into_ret()
    });
    e.register(ATOL, |e, a| {
        let s = String::from_utf8_lossy(&e.mem.cstr(a[0])).into_owned();
        s.parse::<i32>().unwrap_or(0).into_ret()
    });
    e.register(BOUNDED_COPY, |e, a| {
        let s = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &s);
        a[0].into_ret()
    });
    e.register(NI_STRICMP, |e, a| {
        let lhs = String::from_utf8_lossy(&e.mem.cstr(a[0])).to_ascii_lowercase();
        let rhs = String::from_utf8_lossy(&e.mem.cstr(a[1])).to_ascii_lowercase();
        let cmp: i32 = match lhs.cmp(&rhs) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        };
        cmp.into_ret()
    });
}

#[test]
fn mapping_types_and_add_entry_stubs() {
    Diff::new(entry!(
        0x00a9_bbf0,
        shader_constant_map::look_up_predefined_mapping_type(u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .inputs(&[
        Input::Of(&[0, 1, 25, 33, 70, 104, 105, 115, 200]),
        Input::Of(&[0, 3]),
    ])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_bcd0,
        shader_constant_map::look_up_object_mapping_type(u32, Ptr, Ptr) -> u32
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 12, 16, 22, 24, 30])])
    .setup(|e, c| {
        let count = e.mem.alloc(4);
        let size = e.mem.alloc(4);
        vec![c.word(0), count, size]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_bd60,
        shader_constant_map::add_predefined_entry(Ptr, u32, u32, u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .setup(|_, _| vec![0, 1, 2, 3, 4])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_bd70,
        shader_constant_map::add_entry(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32)
            -> u32
    ))
    .family(&NIMAIN)
    .setup(|_, _| vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_bd80,
        shader_constant_map::add_operator_entry(Ptr, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .setup(|_, _| vec![0, 1, 2, 3, 4, 5, 6])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_bd90,
        shader_constant_map::add_object_entry(Ptr, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .setup(|_, _| vec![0, 1, 2, 3, 4, 5])
    .run()
    .assert_same();
}

#[test]
fn entry_helpers_and_sdm_init() {
    Diff::new(entry!(
        0x00a9_bda0,
        shader_constant_map::entry_construct_from_name(Ptr, u32, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let (empty, named) = setup_map_world(e);
        let this = e.mem.alloc(8);
        let slot = e.mem.alloc(4);
        e.mem
            .set_u32(slot, if c.word(0) != 0 { named } else { empty });
        vec![this, 42, slot]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_bdf0,
        shader_constant_map::entry_construct_default(Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .setup(|e, _| {
        setup_map_world(e);
        vec![e.mem.alloc(8)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_be30,
        shader_constant_map::entry_assign(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let (empty, named) = setup_map_world(e);
        let this = e.mem.alloc(8);
        e.mem.set_u32(this + 4, empty);
        let other = e.mem.alloc(8);
        e.mem.set_u32(other, 99);
        e.mem
            .set_u32(other + 4, if c.word(0) != 0 { named } else { empty });
        vec![this, other]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_c2a0, shader_constant_map::sdm_init()))
        .family(&NIMAIN)
        .goes_by_address(&[CONSTRUCT_ARRAY, FIXED_STRING_CONSTRUCT])
        .setup(|e, _| {
            setup_map_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn parse_key_lookups_and_dynamic_effects() {
    Diff::new(entry!(
        0x00a9_bee0,
        shader_constant_map::parse_key_name(u32, u32, u32, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRCPY_S, STRCHR, ISDIGIT, STRTOK_S, ATOL, BOUNDED_COPY])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        register_key_parse_doubles(e);
        let text: &[u8] = match c.word(0) {
            0 => b"World\0",
            1 => b"World_3\0",
            2 => b"World_a\0",
            3 => b"World_12\0",
            _ => b"World_3\0",
        };
        let key = e.mem.alloc(32);
        e.mem.write(key, text);
        let buf = e.mem.alloc(0x110);
        let idx = e.mem.alloc(4);
        let size = if c.word(0) == 4 { 0x10u32 } else { 0x104u32 };
        vec![key, buf, size, idx]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_bfd0,
        shader_constant_map::look_up_predefined_mapping(u32, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        STRCPY_S,
        STRCHR,
        ISDIGIT,
        STRTOK_S,
        ATOL,
        BOUNDED_COPY,
        NI_STRICMP,
    ])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_map_world(e);
        register_key_parse_doubles(e);
        let n0 = e.mem.alloc(16);
        e.mem.write(n0, b"World\0");
        let n1 = e.mem.alloc(16);
        e.mem.write(n1, b"View\0");
        let table = e.mem.alloc(16);
        e.mem.set_u32(table, 1);
        e.mem.set_u32(table + 4, n0);
        e.mem.set_u32(table + 8, 2);
        e.mem.set_u32(table + 12, n1);
        e.mem.set_u32(FIRST_TABLE, table);
        e.mem.set_u32(FIRST_TABLE_COUNT, 2);
        let key = e.mem.alloc(32);
        e.mem.write(
            key,
            if c.word(0) != 0 {
                b"view_3\0"
            } else {
                b"none\0"
            },
        );
        vec![key, e.mem.alloc(4), e.mem.alloc(4)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_c0a0,
        shader_constant_map::look_up_predefined_mapping_type_by_key(u32) -> u32
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        STRCPY_S,
        STRCHR,
        ISDIGIT,
        STRTOK_S,
        ATOL,
        BOUNDED_COPY,
        NI_STRICMP,
    ])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_map_world(e);
        register_key_parse_doubles(e);
        let n0 = e.mem.alloc(16);
        e.mem.write(n0, b"Invalid\0");
        let n1 = e.mem.alloc(16);
        e.mem.write(n1, b"World\0");
        let table = e.mem.alloc(16);
        e.mem.set_u32(table, 0);
        e.mem.set_u32(table + 4, n0);
        e.mem.set_u32(table + 8, 1);
        e.mem.set_u32(table + 12, n1);
        e.mem.set_u32(FIRST_TABLE, table);
        e.mem.set_u32(FIRST_TABLE_COUNT, 2);
        let key = e.mem.alloc(32);
        let bytes: &[u8] = match c.word(0) {
            0 => b"missing\0",
            1 => b"Invalid\0",
            _ => b"World_3\0",
        };
        e.mem.write(key, bytes);
        vec![key]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_c0e0,
        shader_constant_map::look_up_object_mapping(u32, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_STRICMP])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_map_world(e);
        register_key_parse_doubles(e);
        let n0 = e.mem.alloc(16);
        e.mem.write(n0, b"Dimmer\0");
        let table = e.mem.alloc(8);
        e.mem.set_u32(table, 4);
        e.mem.set_u32(table + 4, n0);
        e.mem.set_u32(SECOND_TABLE, table);
        e.mem.set_u32(SECOND_TABLE_COUNT, 1);
        let query = e.mem.alloc(16);
        e.mem.write(
            query,
            if c.word(0) != 0 {
                b"dimmer\0"
            } else {
                b"other\0"
            },
        );
        vec![query, e.mem.alloc(4)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_c130,
        shader_constant_map::get_dynamic_effect_for_object(Ptr, u32, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 5, 6, 7, 8, 9]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        if c.word(0) == 0 {
            return vec![0, 1, 0];
        }
        let mk_eff = |e: &mut Engine, on: u8, kind: u8| {
            let eff = e.mem.alloc(0xa4);
            e.mem.set_u8(eff + 0x9c, on);
            e.mem.set_u8(eff + 0x9d, kind);
            eff
        };
        let e1 = mk_eff(e, 1, 2);
        let e2 = mk_eff(e, 0, 2);
        let e3 = mk_eff(e, 1, 3);
        let n3 = e.mem.alloc(8);
        e.mem.set_u32(n3 + 4, e3);
        let n2 = e.mem.alloc(8);
        e.mem.set_u32(n2, n3);
        e.mem.set_u32(n2 + 4, e2);
        let n1 = e.mem.alloc(8);
        e.mem.set_u32(n1, n2);
        e.mem.set_u32(n1 + 4, e1);
        let state = e.mem.alloc(0x20);
        e.mem.set_u32(state + 0x0c, n1);
        e.mem.set_u32(state + 0x10, n1);
        e.mem.set_u32(state + 0x14, n1);
        e.mem
            .set_u32(state + 0x18, if c.word(1) == 0 { e1 } else { e2 });
        e.mem
            .set_u32(state + 0x1c, if c.word(1) == 0 { e3 } else { 0 });
        vec![state, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}
