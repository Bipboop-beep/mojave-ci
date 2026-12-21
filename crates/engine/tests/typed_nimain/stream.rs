//! `NiStream`'s natives against their translations: the error code, the loads and saves through
//! a memory or binary stream, the texture palette calls, the link ids, the fixed strings table,
//! the groups, the loader map and the post process array, the version string, the file path,
//! the fixed strings array and the pointer maps' hash.
//!
//! The world: the empty fixed string's handle, the loader map and post process globals, the
//! default path flag, the dot `GetVersionFromString` splits at, the interlocked imports (which
//! count in guest memory) and doubles of the C runtime and the memory streams. A stream is a
//! 0x5c4-byte object whose vtable holds the slots a case calls.

use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::types::{NiTArray, NiTPointerMap};
use engine_typed::nimain::{stream, NIMAIN};

// Exercise NiStream and its NiMain array operations together. Other families supply
// the file, allocation and container callbacks controlled by each fixture.
fn stream_diff(diff: Diff) -> Diff {
    diff.family(&NIMAIN).goes_by_address(&[
        SIZES_ARRAY_SET_SIZE,
        FIXED_STRINGS_FREE_STORAGE,
        0x0040_1050,
        0x0040_4d80,
        0x0040_fbf0,
        0x0043_a010,
        0x00a2_6df0,
        0x00a3_11e0,
        0x00a4_71d0,
        0x00a4_7600,
        0x00a5_3c30,
        0x00a6_1b90,
        0x00a6_1c50,
        0x00a6_42a0,
        0x00a6_4330,
        0x00a6_43b0,
        0x00a8_a620,
        0x00aa_1070,
        0x00aa_10f0,
        0x00aa_13e0,
        0x00aa_1a20,
        0x00aa_1d40,
        0x00aa_1f10,
        0x00aa_1fd0,
        0x00aa_2a00,
        0x00aa_2d30,
        0x00aa_2d60,
        0x00aa_2fb0,
        0x00aa_2ff0,
        0x00aa_3040,
        0x00b5_7ea0,
        0x00b6_01a0,
        0x00ba_3aa0,
        0x00c1_d790,
        0x00c7_4990,
        0x00e9_1fd0,
        0x00ec_61c0,
        0x00ec_65a6,
        0x00ec_6bd2,
        STRSTR,
        0x00ec_8d5f,
        0x00ec_a6d3,
        0x00ec_c5f8,
    ])
}

// Check the exe result on each path even when both implementations could agree on a mistake.
fn check_stream(check: impl Fn(&mut Engine)) {
    for spec in ["off", "nimain"] {
        let mut e = Engine::new_untyped_for_test();
        e.typed_apply_for_test(&[&NIMAIN], spec);
        world2(&mut e);
        check(&mut e);
    }
}

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const LOADERS: u32 = 0x011f_4784;
const POST_PROCESS_FUNCTIONS: u32 = 0x011f_4788;
const USE_DEFAULT_PATH: u32 = 0x011f_4780;
const TEXT_DOT: u32 = 0x0104_4c28;
const STRCPY_S: u32 = 0x00ec_65a6;
const STRNCPY_S: u32 = 0x00ec_8d5f;
const STRTOK_S: u32 = 0x00ec_c5f8;
const ATOL: u32 = 0x00ec_a6d3;
const NI_PATH_STANDARDIZE: u32 = 0x00aa_2a00;
const NI_MEM_STREAM_CONSTRUCT: u32 = 0x00aa_2fb0;
const NI_MEM_STREAM_CONSTRUCT_EMPTY: u32 = 0x00aa_2ff0;
const NI_MEM_STREAM_DESTRUCT: u32 = 0x00aa_2d30;
const NI_MEM_STREAM_TAKE_BUFFER: u32 = 0x00aa_2d60;
const MAP_GET_AT: u32 = 0x00a5_3c30;
const LOADER_MAP_REMOVE_AT: u32 = 0x00e9_1fd0;
const TEXTURE_PALETTE_SET_TEXTURE: u32 = 0x00a6_1c50;
const TEXTURE_PALETTE_GET_TEXTURE: u32 = 0x00a6_1b90;

/// The handle the empty fixed string has in these tests, and two counted strings (each with its
/// reference count 8 bytes in front).
const EMPTY: u32 = 0x0109_b400;
const STRING_A: u32 = 0x0109_b410;
const STRING_B: u32 = 0x0109_b420;

// Offsets in `NiStream`.
const GROUPS: u32 = 0x0c8;
const OBJECTS: u32 = 0x1ec;
const TOP_OBJECTS: u32 = 0x21c;
const FIXED_STRINGS: u32 = 0x234;
const ISTR: u32 = 0x24c;
const OSTR: u32 = 0x250;
const LINK_IDS: u32 = 0x254;
const LINK_INDEX: u32 = 0x260;
const LINK_BLOCKS: u32 = 0x264;
const LINK_BLOCK_INDEX: u32 = 0x270;
const LAST_ERROR: u32 = 0x3b8;
const FILE_PATH: u32 = 0x4c0;

// Addresses of the doubles a case puts in a vtable.
const SLOT_TARGET: u32 = 0x0340_0100;
const SLOT_TARGET_2: u32 = 0x0340_0200;
const CREATOR: u32 = 0x0340_0300;

fn world(e: &mut Engine) {
    e.map(0x0109_b000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    e.map(0x0104_4000, 0x1000);
    e.mem.set_u32(EMPTY_FIXED_STRING, EMPTY);
    e.mem.write(TEXT_DOT, b".\0");
    e.mem.set_u32(STRING_A - 8, 3);
    e.mem.set_u32(STRING_B - 8, 5);
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
}

/// A C string in fresh memory.
fn text(e: &mut Engine, s: &str) -> u32 {
    let at = e.mem.alloc(s.len() as u32 + 1);
    e.mem.write(at, s.as_bytes());
    e.mem.set_u8(at + s.len() as u32, 0);
    at
}

fn c_string(e: &Engine, at: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = at;
    loop {
        let b = e.mem.u8(i);
        if b == 0 {
            return out;
        }
        out.push(b);
        i += 1;
    }
}

/// A stream whose vtable has `slots` (offset, target) filled.
fn ni_stream(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let s = e.mem.alloc(0x5c4);
    let vtable = e.mem.alloc(0x80);
    for &(slot, target) in slots {
        e.mem.set_u32(vtable + slot, target);
    }
    e.mem.set_u32(s, vtable);
    s
}

/// A block of words.
fn words(e: &mut Engine, values: &[u32]) -> u32 {
    let block = e.mem.alloc(4 * values.len() as u32 + 4);
    for (i, v) in values.iter().enumerate() {
        e.mem.set_u32(block + 4 * i as u32, *v);
    }
    block
}

/// Fills an `NiTLargeArray` at `at` with `values` (size and count as given).
fn large_array(e: &mut Engine, at: u32, values: &[u32], size: u32, count: u32) {
    let base = words(e, &[values, &[0; 4]].concat());
    e.mem.set_u32(at + 4, base);
    e.mem.set_u32(at + 8, values.len() as u32 + 4);
    e.mem.set_u32(at + 0xc, size);
    e.mem.set_u32(at + 0x10, count);
    e.mem.set_u32(at + 0x14, 4);
}

#[test]
fn stream_set_last_error() {
    Diff::new(entry!(
        0x00a6_32e0,
        stream::set_last_error(Ptr<stream::NiStream>, u32)
    ))
    .with(stream_diff)
    .inputs(&[Input::Word])
    .setup(|e, c| vec![ni_stream(e, &[]), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn stream_load_from_buffer() {
    Diff::new(entry!(
        0x00a6_32f0,
        stream::load_from_buffer(Ptr<stream::NiStream>, u32, u32) -> u8
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 0x1_01]), Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        e.register(NI_MEM_STREAM_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], 0x0109_bf00);
            e.mem.set_u32(a[0] + 0x18, a[2]);
            a[0].into_ret()
        });
        e.register(NI_MEM_STREAM_DESTRUCT, |_, _| Ret::default());
        let result = c.word(0);
        e.register_double(SLOT_TARGET, move |_, _| result.into_ret());
        vec![ni_stream(e, &[(4, SLOT_TARGET)]), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_load_from_stream() {
    Diff::new(entry!(
        0x00a6_3330,
        stream::load_from_stream(Ptr<stream::NiStream>, Ptr) -> u8
    ))
    .with(stream_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 0x2_00])])
    .setup(|e, c| {
        let usable = c.word(0);
        let result = c.word(1);
        e.register_double(SLOT_TARGET, move |_, _| usable.into_ret());
        e.register_double(SLOT_TARGET_2, move |e, a| {
            // What the load sees as its input stream.
            let input = e.mem.u32(a[0] + ISTR);
            e.mem.set_u32(a[0] + LAST_ERROR, input);
            result.into_ret()
        });
        let this = ni_stream(e, &[(0x3c, SLOT_TARGET_2)]);
        e.mem.set_u32(this + ISTR, 0x1234);
        let binary = ni_stream(e, &[(4, SLOT_TARGET)]);
        vec![this, binary]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_save_to_stream() {
    Diff::new(entry!(
        0x00a6_3380,
        stream::save_to_stream(Ptr<stream::NiStream>, Ptr) -> u8
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 0x3_01])])
    .setup(|e, c| {
        let result = c.word(0);
        e.register_double(SLOT_TARGET, move |e, a| {
            let output = e.mem.u32(a[0] + OSTR);
            e.mem.set_u32(a[0] + LAST_ERROR, output);
            result.into_ret()
        });
        let this = ni_stream(e, &[(0x40, SLOT_TARGET)]);
        let binary = e.mem.alloc(0x10);
        vec![this, binary]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_set_texture() {
    Diff::new(entry!(
        0x00a6_33b0,
        stream::set_texture(Ptr<stream::NiStream>, u32)
    ))
    .with(stream_diff)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.register(TEXTURE_PALETTE_SET_TEXTURE, |_, _| Ret::default());
        vec![ni_stream(e, &[]), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_get_texture() {
    Diff::new(entry!(
        0x00a6_33d0,
        stream::get_texture(Ptr<stream::NiStream>, u32, Ptr) -> u8
    ))
    .with(stream_diff)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 0x1_00])])
    .setup(|e, c| {
        let result = c.word(1);
        e.register_double(TEXTURE_PALETTE_GET_TEXTURE, move |e, a| {
            e.mem.set_u32(a[1], a[0] ^ 0x5a5a);
            result.into_ret()
        });
        let out = e.mem.alloc(4);
        vec![ni_stream(e, &[]), c.word(0), out]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_fixed_string_index() {
    Diff::new(entry!(
        0x00a6_33f0,
        stream::fixed_string_index(Ptr<stream::NiStream>, Ptr) -> u32
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world(e);
        let this = ni_stream(e, &[]);
        let table = [STRING_B, EMPTY, STRING_A];
        let size = c.word(1);
        large_array(e, this + FIXED_STRINGS, &table, size, size);
        let handle = match c.word(0) {
            0 => EMPTY,
            1 => STRING_A,
            2 => STRING_B,
            _ => 0x0109_b430,
        };
        vec![this, words(e, &[handle])]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_get_object_from_link_id() {
    Diff::new(entry!(
        0x00a6_3430,
        stream::get_object_from_link_id(Ptr<stream::NiStream>) -> u32
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let this = ni_stream(e, &[]);
        let ids = words(e, &[2, u32::MAX, 0]);
        e.mem.set_u32(this + LINK_IDS, ids);
        e.mem.set_u32(this + LINK_INDEX, c.word(0));
        let objects = words(e, &[0x5000, 0x6000, 0x7000]);
        e.mem.set_u32(this + OBJECTS + 4, objects);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_get_number_of_link_ids() {
    Diff::new(entry!(
        0x00a6_3460,
        stream::get_number_of_link_ids(Ptr<stream::NiStream>) -> u32
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let this = ni_stream(e, &[]);
        let blocks = words(e, &[7, 0, u32::MAX]);
        e.mem.set_u32(this + LINK_BLOCKS, blocks);
        e.mem.set_u32(this + LINK_BLOCK_INDEX, c.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_get_link_id_from_object() {
    Diff::new(entry!(
        0x00a6_3480,
        stream::get_link_id_from_object(Ptr<stream::NiStream>, u32) -> u32
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 0x5000]), Input::Flag])
    .setup(|e, c| {
        let found = c.word(1);
        e.register_double(MAP_GET_AT, move |e, a| {
            if found != 0 {
                e.mem.set_u32(a[2], a[1] >> 4);
            }
            found.into_ret()
        });
        vec![ni_stream(e, &[]), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_create_object() {
    Diff::new(entry!(0x00a6_34b0, stream::create_object(u32) -> u32))
        .with(stream_diff)
        .inputs(&[Input::Flag, Input::Of(&[0, 0x8000])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(LOADERS, 0x011f_4900);
            let found = c.word(0);
            e.register_double(MAP_GET_AT, move |e, a| {
                if found != 0 {
                    e.mem.set_u32(a[2], CREATOR);
                }
                found.into_ret()
            });
            let made = c.word(1);
            e.register_double(CREATOR, move |_, _| made.into_ret());
            vec![text(e, "NiNode")]
        })
        .run()
        .assert_same();
}

#[test]
fn stream_get_group_from_id() {
    Diff::new(entry!(
        0x00a6_34e0,
        stream::get_group_from_id(Ptr<stream::NiStream>, u32) -> u32
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let this = ni_stream(e, &[]);
        let groups = words(e, &[0x100, 0x200, 0x300]);
        e.mem.set_u32(this + GROUPS + 4, groups);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_group_index() {
    Diff::new(entry!(
        0x00a6_34f0,
        stream::group_index(Ptr<stream::NiStream>, u32) -> u32
    ))
    .with(stream_diff)
    .inputs(&[
        Input::Of(&[0x100, 0x200, 0x300, 0x400]),
        Input::Of(&[0, 2, 3]),
    ])
    .setup(|e, c| {
        let this = ni_stream(e, &[]);
        let groups = words(e, &[0x100, 0x200, 0x300]);
        e.mem.set_u32(this + GROUPS + 4, groups);
        e.mem.set_u16(this + GROUPS + 0xa, c.word(1) as u16);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_unregister_loader() {
    Diff::new(entry!(0x00a6_3520, stream::unregister_loader(u32) -> u32))
        .with(stream_diff)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(LOADERS, 0x011f_4900);
            let result = c.word(0);
            e.register_double(LOADER_MAP_REMOVE_AT, move |_, _| result.into_ret());
            vec![text(e, "NiNode")]
        })
        .run()
        .assert_same();
}

#[test]
fn stream_unregister_post_process_function() {
    Diff::new(entry!(
        0x00a6_3540,
        stream::unregister_post_process_function(u32)
    ))
    .with(stream_diff)
    .inputs(&[
        Input::Of(&[0, 0x10, 0x20, 0x30, 0x40]),
        Input::Of(&[0, 2, 3]),
    ])
    .setup(|e, c| {
        world(e);
        let array = e.mem.alloc(0x10);
        let base = words(e, &[0x10, 0x20, 0, 0x30]);
        e.mem.set_u32(array + 4, base);
        let size = c.word(1) as u16;
        e.mem.set_u16(array + 0xa, size);
        e.mem.set_u16(array + 0xc, size.saturating_sub(1));
        e.mem.set_u32(POST_PROCESS_FUNCTIONS, array);
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_register_objects() {
    Diff::new(entry!(
        0x00a6_35b0,
        stream::register_objects(Ptr<stream::NiStream>)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, c| {
        let this = ni_stream(e, &[]);
        let vtable = e.mem.alloc(0x80);
        e.mem.set_u32(vtable + 0x54, SLOT_TARGET);
        let shrinks = c.word(1);
        // Each call notes itself; with the flag the first one drops the last object.
        e.register_double(SLOT_TARGET, move |e, a| {
            let seen = e.mem.u32(a[0] + 8);
            e.mem.set_u32(a[0] + 8, seen + 1);
            let size = e.mem.u32(a[1] + TOP_OBJECTS + 0xc);
            if shrinks != 0 && size > 1 {
                e.mem.set_u32(a[1] + TOP_OBJECTS + 0xc, size - 1);
            }
            Ret::default()
        });
        let objects: Vec<u32> = (0..3)
            .map(|_| {
                let o = e.mem.alloc(0x10);
                e.mem.set_u32(o, vtable);
                o
            })
            .collect();
        let size = c.word(0);
        large_array(e, this + TOP_OBJECTS, &objects, size, size);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_save_to_buffer() {
    Diff::new(entry!(
        0x00a6_35e0,
        stream::save_to_buffer(Ptr<stream::NiStream>, Ptr, Ptr) -> u8
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 0x1_00]), Input::Word])
    .setup(|e, c| {
        let end = c.word(1);
        e.register(NI_MEM_STREAM_CONSTRUCT_EMPTY, |e, a| {
            e.mem.set_u32(a[0], 0x0109_bf00);
            a[0].into_ret()
        });
        e.register(NI_MEM_STREAM_TAKE_BUFFER, |e, a| {
            (e.mem.u32(a[0] + 0x18) ^ 0x8000_0000).into_ret()
        });
        e.register(NI_MEM_STREAM_DESTRUCT, |_, _| Ret::default());
        let result = c.word(0);
        e.register_double(SLOT_TARGET, move |e, a| {
            e.mem.set_u32(a[1] + 0x18, end);
            result.into_ret()
        });
        let this = ni_stream(e, &[(0x10, SLOT_TARGET)]);
        let buffer = e.mem.alloc(4);
        let size = e.mem.alloc(4);
        vec![this, buffer, size]
    })
    .run()
    .assert_same();
}

/// `strtok_s` over guest memory, as the C runtime does it: skips leading delimiters, ends the
/// token with a 0 and keeps the rest in `*context`.
fn strtok_s(e: &mut Engine, a: &[u32]) -> Ret {
    let delimiters = c_string(e, a[1]);
    let mut at = if a[0] != 0 { a[0] } else { e.mem.u32(a[2]) };
    while at != 0 && e.mem.u8(at) != 0 && delimiters.contains(&e.mem.u8(at)) {
        at += 1;
    }
    if at == 0 || e.mem.u8(at) == 0 {
        e.mem.set_u32(a[2], at);
        return 0u32.into_ret();
    }
    let token = at;
    while e.mem.u8(at) != 0 && !delimiters.contains(&e.mem.u8(at)) {
        at += 1;
    }
    if e.mem.u8(at) != 0 {
        e.mem.set_u8(at, 0);
        at += 1;
    }
    e.mem.set_u32(a[2], at);
    token.into_ret()
}

#[test]
fn stream_get_version_from_string() {
    Diff::new(entry!(
        0x00a6_3630,
        stream::get_version_from_string(Ptr) -> u32
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        world(e);
        e.register(STRCPY_S, |e, a| {
            let mut s = c_string(e, a[2]);
            s.truncate(a[1] as usize - 1);
            e.mem.write(a[0], &s);
            e.mem.set_u8(a[0] + s.len() as u32, 0);
            0u32.into_ret()
        });
        e.register(STRTOK_S, strtok_s);
        e.register(ATOL, |e, a| {
            let digits = c_string(e, a[0]);
            let n = digits
                .iter()
                .take_while(|b| b.is_ascii_digit())
                .fold(0u32, |n, b| {
                    n.wrapping_mul(10).wrapping_add(u32::from(b - b'0'))
                });
            n.into_ret()
        });
        let version = match c.word(0) {
            0 => "20.2.0.7",
            1 => "1.2.3.4.5",
            2 => "",
            3 => "..4..",
            _ => "300.0",
        };
        vec![text(e, version)]
    })
    .run()
    .assert_same();
}

/// `strncpy_s(destination, size, source, count)` over guest memory.
fn strncpy_s(e: &mut Engine, a: &[u32]) -> Ret {
    let mut s = c_string(e, a[2]);
    s.truncate(a[3].min(a[1] - 1) as usize);
    e.mem.write(a[0], &s);
    e.mem.set_u8(a[0] + s.len() as u32, 0);
    0u32.into_ret()
}

#[test]
fn stream_take_default_path() {
    Diff::new(entry!(
        0x00a6_36b0,
        stream::take_default_path(Ptr<stream::NiStream>, Ptr, u32) -> bool
    ))
    .with(stream_diff)
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(USE_DEFAULT_PATH, c.word(0) as u8);
        e.register(STRNCPY_S, strncpy_s);
        let this = ni_stream(e, &[]);
        e.mem.write(this + FILE_PATH, b"meshes\\clutter\\\0");
        let buffer = e.mem.alloc(0x104);
        vec![this, buffer, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_set_file_path() {
    Diff::new(entry!(
        0x00a6_36f0,
        stream::set_file_path(Ptr<stream::NiStream>, Ptr)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        e.register(STRNCPY_S, strncpy_s);
        e.register(NI_PATH_STANDARDIZE, |e, a| {
            let first = e.mem.u8(a[0]);
            e.mem.set_u8(a[0], first.to_ascii_lowercase());
            Ret::default()
        });
        let this = ni_stream(e, &[]);
        e.mem.write(this + FILE_PATH, b"Old\\Path\0");
        let path = match c.word(0) {
            0 => 0,
            1 => text(e, ""),
            _ => text(e, "Meshes/Armor/"),
        };
        vec![this, path]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_fixed_strings_set_at() {
    Diff::new(entry!(
        0x00a6_3730,
        stream::fixed_strings_set_at(Ptr<stream::NiTLargeArray>, u32, Ptr)
    ))
    .with(stream_diff)
    .inputs(&[
        Input::Of(&[0, 1, 2, 5]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[2, 3]),
    ])
    .setup(|e, c| {
        world(e);
        let array = e.mem.alloc(0x18);
        let used = c.word(2);
        // Every slot holds a handle: the ones past the used size are empty strings.
        large_array(
            e,
            array,
            &[STRING_A, EMPTY, STRING_B, EMPTY, EMPTY, EMPTY],
            used,
            used - 1,
        );
        let handle = match c.word(1) {
            0 => EMPTY,
            1 => STRING_A,
            _ => STRING_B,
        };
        vec![array, c.word(0), words(e, &[handle])]
    })
    .run()
    .assert_same();

    check_stream(|e| {
        let array = e.mem.alloc(0x18);
        // The size store turns the source into the empty handle before the occupancy test.
        e.mem.set_u32(EMPTY_FIXED_STRING, 2);
        large_array(e, array, &[2, 2], 1, 0);
        e.call(0x00a6_3730, &[array, 1, array + 0xc]);
        assert_eq!(e.mem.u32(array + 0x10), 0);
        assert_eq!(e.mem.u32(e.mem.u32(array + 4) + 4), 2);

        // Growing the occupancy changes the source again before the reference is taken.
        e.mem.set_u32(EMPTY_FIXED_STRING, EMPTY);
        large_array(e, array, &[EMPTY], 1, STRING_A - 1);
        e.call(0x00a6_3730, &[array, 0, array + 0x10]);
        assert_eq!(e.mem.u32(e.mem.u32(array + 4)), STRING_A);
        assert_eq!(e.mem.u32(STRING_A - 8), 4);
    });
}

#[test]
fn stream_fixed_strings_remove_all() {
    Diff::new(entry!(
        0x00a6_37d0,
        stream::fixed_strings_remove_all(Ptr<stream::NiTLargeArray>)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 3, 4])])
    .setup(|e, c| {
        world(e);
        let array = e.mem.alloc(0x18);
        let size = c.word(0);
        large_array(e, array, &[STRING_A, EMPTY, STRING_B, STRING_A], size, size);
        vec![array]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_pointer_map_hash() {
    Diff::new(entry!(
        0x00a6_3840,
        stream::pointer_map_hash(Ptr<NiTPointerMap>, u32) -> u32
    ))
    .with(stream_diff)
    .inputs(&[Input::Word, Input::Of(&[1, 37, 0x1_0000])])
    .setup(|e, c| {
        let map = e.mem.alloc(0x10);
        e.mem.set_u32(map + 4, c.word(1));
        vec![map, c.word(0)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// Part 2: the maps' destructors and nodes, the loads and saves through a file, the save tables,
// the object arrays and the link ids.

const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const POOL_LOCK: u32 = 0x011c_5f80;
const POOL_LOCK_COUNT: u32 = 0x011c_5f84;
const POOL_FREE_LIST: u32 = 0x011c_5f58;
const POOL_LOCK_FUNCTION: u32 = 0x0040_fbf0;
const POOL_ALLOCATE_NODE: u32 = 0x0043_a010;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
const ALLOCATE: u32 = 0x00aa_1070;
const FREE: u32 = 0x00aa_10f0;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
const NI_FILE_GET_FILE: u32 = 0x00aa_1a20;
const SET_REALLOC: u32 = 0x00a3_11e0;
const SIZES_ARRAY_SET_SIZE: u32 = 0x0086_4280;
const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
const NODE_CLASS_RECORD: u32 = 0x011f_4280;
const NO_STRING_INDEX: u32 = 0x0109_bc30;

// More offsets in `NiStream`.
const FILE_VERSION: u32 = 0x0d8;
const OBJECT_SIZES: u32 = 0x204;
const LOAD_INDEX: u32 = 0x294;

// Where the test binary streams keep their data: the bytes to read and how far they were read,
// and the bytes written and how many.
const DATA: u32 = 0x10;
const READ_AT: u32 = 0x14;
const WRITTEN: u32 = 0x18;
const WRITTEN_LENGTH: u32 = 0x1c;
const READ_FUNCTION: u32 = 0x0340_0400;
const WRITE_FUNCTION: u32 = 0x0340_0500;

/// The doubles the second part's functions call: the allocators (fresh blocks), the frees, the
/// critical sections, the pool lock, `RemoveAll` and the vector constructor iterator (which
/// writes the empty handle in each element).
fn world2(e: &mut Engine) {
    world(e);
    e.map(0x011c_5000, 0x1000);
    for addr in [
        FREE,
        MEMORY_MANAGER_DEALLOCATE,
        ENTER_CRITICAL_SECTION,
        LEAVE_CRITICAL_SECTION,
        POOL_LOCK_FUNCTION,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(MAP_REMOVE_ALL, |e, a| {
        e.mem.set_u32(a[0] + 0xc, 0);
        Ret::default()
    });
    e.register(MEMORY_MANAGER_ALLOCATE, |e, a| {
        if a[1] >= 0x1000_0000 {
            return 0u32.into_ret();
        }
        e.mem.alloc(a[1]).into_ret()
    });
    e.register(ALLOCATE, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(VECTOR_CONSTRUCTOR_ITERATOR, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u32(a[0] + i * a[1], EMPTY);
        }
        Ret::default()
    });
    e.register(STRCPY_S, |e, a| {
        let s = c_string(e, a[2]);
        e.mem.write(a[0], &s);
        e.mem.set_u8(a[0] + s.len() as u32, 0);
        0u32.into_ret()
    });
    e.register(READ_FUNCTION, binary_read);
    e.register(WRITE_FUNCTION, binary_write);
}

fn binary_read(e: &mut Engine, a: &[u32]) -> Ret {
    let at = e.mem.u32(a[0] + READ_AT);
    let data = e.mem.u32(a[0] + DATA);
    let bytes = e.mem.bytes(data + at, a[2]);
    e.mem.write(a[1], &bytes);
    e.mem.set_u32(a[0] + READ_AT, at + a[2]);
    a[2].into_ret()
}

fn binary_write(e: &mut Engine, a: &[u32]) -> Ret {
    let length = e.mem.u32(a[0] + WRITTEN_LENGTH);
    let out = e.mem.u32(a[0] + WRITTEN);
    let bytes = e.mem.bytes(a[1], a[2]);
    e.mem.write(out + length, &bytes);
    e.mem.set_u32(a[0] + WRITTEN_LENGTH, length + a[2]);
    a[2].into_ret()
}

/// A binary stream over `data` (to read) with room for 0x200 written bytes, its vtable holding
/// `slots`.
fn binary_stream(e: &mut Engine, data: &[u8], slots: &[(u32, u32)]) -> u32 {
    let s = ni_stream(e, slots);
    e.mem.set_u32(s + 8, READ_FUNCTION);
    e.mem.set_u32(s + 0xc, WRITE_FUNCTION);
    let at = e.mem.alloc(data.len() as u32 + 4);
    e.mem.write(at, data);
    e.mem.set_u32(s + DATA, at);
    let out = e.mem.alloc(0x200);
    e.mem.set_u32(s + WRITTEN, out);
    s
}

/// The little-endian bytes of some words.
fn le(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// A pointer map of `buckets` buckets whose nodes (next, key, value) hold `keys`, one per bucket
/// in turn; `copy` is its `bCopyKeys` byte.
fn pointer_map(e: &mut Engine, buckets: u32, keys: &[u32], copy: u8) -> u32 {
    let map = e.mem.alloc(0x14);
    e.mem.set_u32(map, 0x0109_bf00);
    e.mem.set_u32(map + 4, buckets);
    let table = e.mem.alloc(4 * buckets.max(1));
    e.mem.set_u32(map + 8, table);
    for (i, key) in keys.iter().enumerate() {
        let bucket = table + 4 * (i as u32 % buckets.max(1));
        let node = e.mem.alloc(0xc);
        e.mem.set_u32(node, e.mem.u32(bucket));
        e.mem.set_u32(node + 4, *key);
        e.mem.set_u16(node + 8, i as u16 + 1);
        e.mem.set_u32(bucket, node);
    }
    e.mem.set_u32(map + 0xc, keys.len() as u32);
    e.mem.set_u8(map + 0x10, copy);
    map
}

fn check_shrinking_map(destruct: u32) {
    check_stream(|e| {
        let first = text(e, "first");
        let second = text(e, "second");
        let map = pointer_map(e, 2, &[first, second], 1);
        let table = e.mem.u32(map + 8);
        e.register_double(FREE, move |e, a| {
            assert_ne!(a[0], second);
            if a[0] == first {
                e.mem.set_u32(map + 4, 1);
            } else {
                assert_eq!(a[0], table);
                assert_eq!(e.mem.u32(map + 4), 1);
            }
            Ret::default()
        });
        e.call(destruct, &[map]);
        assert_eq!(e.mem.u32(map + 4), 1);
    });
}

fn map_destructor_inputs() -> Vec<Input> {
    vec![Input::Flag, Input::Of(&[0, 1, 3])]
}

fn map_destructor_setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    world2(e);
    let keys: Vec<u32> = [0x10u32, 0x20, 0x30]
        .iter()
        .take(c.word(1) as usize)
        .map(|_| e.mem.alloc(4))
        .collect();
    vec![pointer_map(e, 2, &keys, c.word(0) as u8)]
}

#[test]
fn stream_loader_map_destruct() {
    Diff::new(entry!(
        0x00a6_3850,
        stream::loader_map_destruct(Ptr<NiTPointerMap>)
    ))
    .with(stream_diff)
    .inputs(&map_destructor_inputs())
    .setup(map_destructor_setup)
    .run()
    .assert_same();
    check_shrinking_map(0x00a6_3850);
}

#[test]
fn stream_name_map_destruct() {
    Diff::new(entry!(
        0x00a6_3910,
        stream::name_map_destruct(Ptr<NiTPointerMap>)
    ))
    .with(stream_diff)
    .inputs(&map_destructor_inputs())
    .setup(map_destructor_setup)
    .run()
    .assert_same();
    check_shrinking_map(0x00a6_3910);
}

#[test]
fn stream_name_map_delete_item() {
    Diff::new(entry!(
        0x00a6_38c0,
        stream::name_map_delete_item(Ptr<NiTPointerMap>, Ptr)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[1, 2])])
    .setup(|e, c| {
        world2(e);
        e.mem.set_u32(POOL_LOCK, 0x77);
        e.mem.set_u32(POOL_LOCK_COUNT, c.word(0));
        e.mem.set_u32(POOL_FREE_LIST, 0x0109_b500);
        let item = words(e, &[0x1234, 0x5678, 0x9abc]);
        vec![0x0109_bf00, item]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_name_map_set_value() {
    Diff::new(entry!(
        0x00a6_3980,
        stream::name_map_set_value(Ptr<NiTPointerMap>, Ptr, u32, u16)
    ))
    .with(stream_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 1]), Input::Of(&[7, 0x1_0005])])
    .setup(|e, c| {
        world2(e);
        let map = pointer_map(e, 1, &[], c.word(0) as u8);
        let item = words(e, &[0, 0, 0]);
        let key = if c.word(1) == 0 {
            text(e, "")
        } else {
            text(e, "NiTriShape")
        };
        vec![map, item, key, c.word(2)]
    })
    .run()
    .assert_same();
}

fn scalar_deleting_destructor_inputs() -> Vec<Input> {
    vec![Input::Of(&[0, 1, 2, 3])]
}

fn scalar_deleting_destructor_setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    world2(e);
    let keys = [e.mem.alloc(4)];
    vec![pointer_map(e, 2, &keys, 1), c.word(0)]
}

#[test]
fn stream_loader_map_root_delete() {
    Diff::new(entry!(
        0x00a6_39e0,
        stream::loader_map_root_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
    ))
    .with(stream_diff)
    .inputs(&scalar_deleting_destructor_inputs())
    .setup(scalar_deleting_destructor_setup)
    .run()
    .assert_same();
}

#[test]
fn stream_loader_map_middle_delete() {
    Diff::new(entry!(
        0x00a6_3a20,
        stream::loader_map_middle_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
    ))
    .with(stream_diff)
    .inputs(&scalar_deleting_destructor_inputs())
    .setup(scalar_deleting_destructor_setup)
    .run()
    .assert_same();
}

#[test]
fn stream_name_map_root_delete() {
    Diff::new(entry!(
        0x00a6_3a60,
        stream::name_map_root_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
    ))
    .with(stream_diff)
    .inputs(&scalar_deleting_destructor_inputs())
    .setup(scalar_deleting_destructor_setup)
    .run()
    .assert_same();
}

#[test]
fn stream_name_map_middle_delete() {
    Diff::new(entry!(
        0x00a6_3aa0,
        stream::name_map_middle_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
    ))
    .with(stream_diff)
    .inputs(&scalar_deleting_destructor_inputs())
    .setup(scalar_deleting_destructor_setup)
    .run()
    .assert_same();
}

#[test]
fn stream_register_map_base_delete() {
    Diff::new(entry!(
        0x00a6_3b60,
        stream::register_map_base_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
    ))
    .with(stream_diff)
    .inputs(&scalar_deleting_destructor_inputs())
    .setup(scalar_deleting_destructor_setup)
    .run()
    .assert_same();
}

#[test]
fn stream_register_map_delete() {
    Diff::new(entry!(
        0x00a6_3ba0,
        stream::register_map_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
    ))
    .with(stream_diff)
    .inputs(&scalar_deleting_destructor_inputs())
    .setup(scalar_deleting_destructor_setup)
    .run()
    .assert_same();
}

#[test]
fn stream_new_fixed_strings() {
    Diff::new(entry!(0x00a6_3ae0, stream::new_fixed_strings(u32) -> u32))
        .with(stream_diff)
        .inputs(&[Input::Of(&[0, 1, 3, 0x4000_0000, 0x0800_0000])])
        .setup(|e, c| {
            world2(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn stream_groups_array_delete() {
    Diff::new(entry!(
        0x00a6_3b30,
        stream::groups_array_delete(Ptr<NiTArray>, u32) -> Ptr<NiTArray>
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world2(e);
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array, 0x0109_bd90);
        let base = words(e, &[1, 2]);
        e.mem.set_u32(array + 4, base);
        vec![array, c.word(0)]
    })
    .run()
    .assert_same();
}

/// A file object for the loads and saves by path: slot 0 deletes it, slot 4 says whether it is
/// usable.
const FILE_DELETE: u32 = 0x0340_0600;
const FILE_IS_VALID: u32 = 0x0340_0700;

fn file_inputs() -> Vec<Input> {
    vec![
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 0x1_00]),
        Input::Of(&[0, 1]),
    ]
}

fn file_setup(e: &mut Engine, c: &Case, slot: u32) -> Vec<u32> {
    world2(e);
    file_args(e, slot, c.word(0), c.word(1), c.word(2) == 0)
}

fn file_args(e: &mut Engine, slot: u32, state: u32, result: u32, empty_path: bool) -> Vec<u32> {
    e.mem.write(0x0109_bd70, b"Cannot open file.\0");
    e.register(STRNCPY_S, strncpy_s);
    e.register(NI_PATH_STANDARDIZE, |_, _| Ret::default());
    e.register(FILE_DELETE, |e, a| {
        e.mem.set_u32(a[0] + 0xc, a[1] + 0x40);
        Ret::default()
    });
    let usable = state == 2;
    e.register_double(FILE_IS_VALID, move |_, _| usable.into_ret());
    let file = if state == 0 {
        0
    } else {
        ni_stream(e, &[(0, FILE_DELETE), (4, FILE_IS_VALID)])
    };
    e.register_double(NI_FILE_GET_FILE, move |_, _| file.into_ret());
    e.register_double(SLOT_TARGET, move |e, a| {
        e.mem.set_u32(a[0] + LAST_ERROR, a[1]);
        result.into_ret()
    });
    let this = ni_stream(e, &[(slot, SLOT_TARGET)]);
    let path = if empty_path {
        text(e, "")
    } else {
        text(e, "Meshes\\Clutter\\Bucket.nif")
    };
    vec![this, path]
}

#[test]
fn stream_load_from_file() {
    Diff::new(entry!(
        0x00a6_3be0,
        stream::load_from_file(Ptr<stream::NiStream>, Ptr) -> u8
    ))
    .with(stream_diff)
    .inputs(&file_inputs())
    .setup(move |e, c| file_setup(e, c, 4))
    .run()
    .assert_same();

    for state in [0, 1] {
        check_stream(|e| {
            let args = file_args(e, 4, state, 1, false);
            assert_eq!(e.call(0x00a6_3be0, &args).u8(), 0);
            assert_eq!(e.mem.u32(args[0] + LAST_ERROR), 1);
            assert_eq!(c_string(e, args[0] + LAST_ERROR + 4), b"Cannot open file.");
        });
    }
}

#[test]
fn stream_save_to_file() {
    Diff::new(entry!(
        0x00a6_40b0,
        stream::save_to_file(Ptr<stream::NiStream>, Ptr) -> u8
    ))
    .with(stream_diff)
    .inputs(&file_inputs())
    .setup(move |e, c| file_setup(e, c, 0x10))
    .run()
    .assert_same();
}

const AS_NODE: u32 = 0x0340_0800;
const GET_RTTI: u32 = 0x0340_0900;

/// An object with the flags word at `+0x30`, answering `AsNode` with itself when it has
/// children (the count at `+0xa6`, the array at `+0xa0`) and `GetRTTI` with `class`.
fn scene_object(e: &mut Engine, children: Option<&[u32]>, class: u32) -> u32 {
    let o = e.mem.alloc(0xb0);
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 8, GET_RTTI);
    e.mem.set_u32(vtable + 0xc, AS_NODE);
    e.mem.set_u32(o, vtable);
    e.mem.set_u32(o + 0x30, 0xffff_0011);
    e.mem.set_u32(o + 0x40, class);
    if let Some(list) = children {
        e.mem.set_u32(o + 0x44, 1);
        let array = words(e, list);
        e.mem.set_u32(o + 0xa0, array);
        e.mem.set_u16(o + 0xa6, list.len() as u16);
    }
    o
}

fn scene_doubles(e: &mut Engine) {
    e.register(AS_NODE, |e, a| {
        (if e.mem.u32(a[0] + 0x44) != 0 { a[0] } else { 0 }).into_ret()
    });
    e.register(GET_RTTI, |e, a| e.mem.u32(a[0] + 0x40).into_ret());
}

#[test]
fn stream_mark_subtree() {
    Diff::new(entry!(
        0x00a6_3cb0,
        stream::mark_subtree(Ptr<stream::NiStream>, Ptr)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        scene_doubles(e);
        let leaf = scene_object(e, None, 0);
        let empty_node = scene_object(e, Some(&[]), 0);
        let inner = scene_object(e, Some(&[leaf]), 0);
        let root = scene_object(e, Some(&[inner, 0, empty_node]), 0);
        let object = match c.word(0) {
            0 => leaf,
            1 => empty_node,
            _ => root,
        };
        vec![ni_stream(e, &[]), object]
    })
    .run()
    .assert_same();

    check_stream(|e| {
        let first = scene_object(e, None, 0);
        let stale = scene_object(e, None, 0);
        let added = scene_object(e, None, 0);
        let root = scene_object(e, Some(&[first, stale, stale]), 0);
        let children = words(e, &[first, added, stale]);
        e.register_double(AS_NODE, move |e, a| {
            if a[0] == first {
                e.mem.set_u32(root + 0xa0, children);
                e.mem.set_u16(root + 0xa6, 2);
            }
            (if a[0] == root { root } else { 0 }).into_ret()
        });
        let this = ni_stream(e, &[]);
        e.call(0x00a6_3cb0, &[this, root]);
        assert_eq!(e.mem.u32(added + 0x30), 0xffff_000f);
        assert_eq!(e.mem.u32(stale + 0x30), 0xffff_0011);
    });
}

#[test]
fn stream_fix_old_node_flags() {
    Diff::new(entry!(
        0x00a6_3d10,
        stream::fix_old_node_flags(Ptr<stream::NiStream>)
    ))
    .with(stream_diff)
    .inputs(&[
        Input::Of(&[0x0401_000b, 0x0401_000c]),
        Input::Of(&[0, 1, 5]),
    ])
    .setup(|e, c| {
        world2(e);
        scene_doubles(e);
        // Class records: a chain that reaches NiNode's through a base, and one that doesn't.
        let derived = words(e, &[0, NODE_CLASS_RECORD]);
        let other = words(e, &[0, 0]);
        let node = scene_object(e, Some(&[]), derived);
        let parented = scene_object(e, Some(&[]), NODE_CLASS_RECORD);
        e.mem.set_u32(parented + 0x18, 0x0109_b600);
        let plain = scene_object(e, None, other);
        let direct = scene_object(e, None, NODE_CLASS_RECORD);
        let this = ni_stream(e, &[]);
        e.mem.set_u32(this + FILE_VERSION, c.word(0));
        let size = c.word(1);
        large_array(
            e,
            this + OBJECTS,
            &[node, 0, parented, plain, direct],
            size,
            size,
        );
        vec![this]
    })
    .run()
    .assert_same();
}

/// A stream saving into a binary stream whose vtable has `slots`.
fn saving_stream(e: &mut Engine, slots: &[(u32, u32)], this_slots: &[(u32, u32)]) -> u32 {
    let output = binary_stream(e, &[], slots);
    let this = ni_stream(e, this_slots);
    e.mem.set_u32(this + OSTR, output);
    this
}

#[test]
fn stream_save_top_level_objects() {
    Diff::new(entry!(
        0x00a6_3d80,
        stream::save_top_level_objects(Ptr<stream::NiStream>)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world2(e);
        e.register(SLOT_TARGET, |e, a| {
            let output = e.mem.u32(a[0] + OSTR);
            let out = e.mem.u32(output + WRITTEN);
            let length = e.mem.u32(output + WRITTEN_LENGTH);
            e.mem.set_u32(out + length, a[1] ^ 0xffff);
            e.mem.set_u32(output + WRITTEN_LENGTH, length + 4);
            Ret::default()
        });
        let this = saving_stream(e, &[], &[(0x30, SLOT_TARGET)]);
        let size = c.word(0);
        large_array(e, this + TOP_OBJECTS, &[0x5000, 0, 0x7000], size, size);
        vec![this]
    })
    .run()
    .assert_same();

    for change_in_writer in [true, false] {
        check_stream(|e| {
            let this = saving_stream(e, &[], &[(0x30, SLOT_TARGET)]);
            large_array(e, this + TOP_OBJECTS, &[1, 2, 3], 3, 3);
            e.register_double(WRITE_FUNCTION, move |e, a| {
                assert_eq!(e.mem.u32(a[1]), 3);
                e.mem.set_u32(CONFIG, a[1]);
                if change_in_writer {
                    e.mem.set_u32(a[1], 1);
                }
                binary_write(e, a)
            });
            e.register_double(SLOT_TARGET, move |e, a| {
                assert_eq!(a[1], 1);
                if !change_in_writer {
                    e.mem.set_u32(e.mem.u32(CONFIG), 1);
                }
                e.mem.set_u32(CONFIG + 4, e.mem.u32(CONFIG + 4) + 1);
                Ret::default()
            });
            e.call(0x00a6_3d80, &[this]);
            assert_eq!(e.mem.u32(CONFIG + 4), 1);
        });
    }
}

const GET_POSITION: u32 = 0x0340_0a00;
const SEEK: u32 = 0x0340_0b00;

fn position_doubles(e: &mut Engine) {
    e.register(GET_POSITION, |e, a| {
        e.mem.u32(a[0] + 4).wrapping_add(0x100).into_ret()
    });
    e.register(SEEK, |e, a| {
        let at = e.mem.u32(a[0] + WRITTEN_LENGTH);
        e.mem
            .set_u32(a[0] + WRITTEN_LENGTH, at.wrapping_add(a[1]) & 0x1ff);
        Ret::default()
    });
}

#[test]
fn stream_pre_save_object_size_table() {
    Diff::new(entry!(
        0x00a6_3df0,
        stream::pre_save_object_size_table(Ptr<stream::NiStream>) -> u32
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world2(e);
        position_doubles(e);
        let this = saving_stream(e, &[(0xc, GET_POSITION)], &[]);
        let size = c.word(0);
        large_array(e, this + OBJECTS, &[1, 2, 3], size, size);
        vec![this]
    })
    .run()
    .assert_same();

    for shrink in [true, false] {
        check_stream(|e| {
            position_doubles(e);
            let this = saving_stream(e, &[(0xc, GET_POSITION)], &[]);
            large_array(e, this + OBJECTS, &[1, 2, 3], 3, 3);
            e.register_double(WRITE_FUNCTION, move |e, a| {
                let ret = binary_write(e, a);
                if shrink {
                    e.mem.set_u32(this + OBJECTS + 0xc, 1);
                }
                e.mem.set_u32(a[1], 42);
                ret
            });
            assert_eq!(e.call(0x00a6_3df0, &[this]).u32(), 0x100);
            let output = e.mem.u32(this + OSTR);
            let expected = if shrink { le(&[0]) } else { le(&[0, 42, 42]) };
            let length = e.mem.u32(output + WRITTEN_LENGTH);
            assert_eq!(e.mem.bytes(e.mem.u32(output + WRITTEN), length), expected);
        });
    }
}

#[test]
fn stream_save_object_size_table() {
    Diff::new(entry!(
        0x00a6_3e60,
        stream::save_object_size_table(Ptr<stream::NiStream>, u32) -> bool
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0x100, 0x104])])
    .setup(|e, c| {
        world2(e);
        position_doubles(e);
        let this = saving_stream(e, &[(8, SEEK), (0xc, GET_POSITION)], &[]);
        let output = e.mem.u32(this + OSTR);
        e.mem.set_u32(output + 4, 0x10);
        e.mem.set_u32(output + WRITTEN_LENGTH, 0x10);
        let size = c.word(0);
        large_array(e, this + OBJECT_SIZES, &[0x30, 0, 0x50], size, size);
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();

    check_stream(|e| {
        position_doubles(e);
        let this = saving_stream(e, &[(8, SEEK), (0xc, GET_POSITION)], &[]);
        large_array(e, this + OBJECT_SIZES, &[0x30, 0, 0x50], 3, 2);
        e.register_double(WRITE_FUNCTION, move |e, a| {
            e.mem.set_u32(this + OBJECT_SIZES + 0xc, 1);
            binary_write(e, a)
        });
        assert!(e.call(0x00a6_3e60, &[this, 0x100]).bool());
        let output = e.mem.u32(this + OSTR);
        assert_eq!(e.mem.u32(output + WRITTEN_LENGTH), 4);
        assert_eq!(e.mem.u32(e.mem.u32(output + WRITTEN)), 0x30);
    });
}

/// Pooled strings with their length in the word in front of the characters.
fn pooled(e: &mut Engine, s: &str) -> u32 {
    let at = e.mem.alloc(s.len() as u32 + 0x10) + 8;
    e.mem.set_u32(at - 4, s.len() as u32);
    e.mem.write(at, s.as_bytes());
    at
}

#[test]
fn stream_save_fixed_strings() {
    Diff::new(entry!(
        0x00a6_3ee0,
        stream::save_fixed_strings(Ptr<stream::NiStream>)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world2(e);
        let this = saving_stream(e, &[], &[]);
        let a = pooled(e, "Scene Root");
        let b = pooled(e, "Bip01");
        let size = c.word(0);
        large_array(e, this + FIXED_STRINGS, &[b, EMPTY, a], size, size);
        vec![this]
    })
    .run()
    .assert_same();

    check_stream(|e| {
        let this = saving_stream(e, &[], &[]);
        let handle = pooled(e, "Bip01");
        large_array(e, this + FIXED_STRINGS, &[handle], 1, 1);
        e.register(WRITE_FUNCTION, |e, a| {
            if e.mem.u32(a[0] + WRITTEN_LENGTH) == 8 {
                assert_eq!(e.mem.u32(a[1]), 5);
                e.mem.set_u32(a[1], 2);
            }
            binary_write(e, a)
        });
        e.call(0x00a6_3ee0, &[this]);
        let output = e.mem.u32(this + OSTR);
        assert_eq!(e.mem.u32(output + WRITTEN_LENGTH), 14);
        assert_eq!(e.mem.bytes(e.mem.u32(output + WRITTEN) + 12, 2), b"Bi");
    });
}

#[test]
fn stream_save_groups() {
    Diff::new(entry!(
        0x00a6_4010,
        stream::save_groups(Ptr<stream::NiStream>)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world2(e);
        let this = saving_stream(e, &[], &[]);
        let g1 = words(e, &[0x40]);
        let g2 = words(e, &[0x80]);
        let groups = words(e, &[0, g1, g2]);
        e.mem.set_u32(this + GROUPS + 4, groups);
        e.mem.set_u16(this + GROUPS + 0xa, c.word(0) as u16);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_save_c_string() {
    Diff::new(entry!(
        0x00a6_4160,
        stream::save_c_string(Ptr<stream::NiStream>, u32)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world2(e);
        let this = saving_stream(e, &[], &[]);
        let string = match c.word(0) {
            0 => 0,
            1 => text(e, ""),
            _ => text(e, "Armor01"),
        };
        vec![this, string]
    })
    .run()
    .assert_same();

    for length in [2, 0] {
        check_stream(|e| {
            let this = saving_stream(e, &[], &[]);
            let string = text(e, "Armor01");
            e.register_double(WRITE_FUNCTION, move |e, a| {
                if e.mem.u32(a[0] + WRITTEN_LENGTH) == 0 {
                    assert_eq!(e.mem.u32(a[1]), 7);
                    e.mem.set_u32(a[1], length);
                } else {
                    assert_ne!(length, 0);
                    assert_eq!((a[1], a[2]), (string, length));
                }
                binary_write(e, a)
            });
            e.call(0x00a6_4160, &[this, string]);
            let output = e.mem.u32(this + OSTR);
            assert_eq!(e.mem.u32(output + WRITTEN_LENGTH), 4 + length);
        });
    }
}

#[test]
fn stream_save_fixed_string() {
    Diff::new(entry!(
        0x00a6_41f0,
        stream::save_fixed_string(Ptr<stream::NiStream>, Ptr)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world2(e);
        e.mem.write(NO_STRING_INDEX, &[0xff; 4]);
        let this = saving_stream(e, &[], &[]);
        large_array(e, this + FIXED_STRINGS, &[STRING_B, STRING_A], 2, 2);
        let handle = match c.word(0) {
            0 => EMPTY,
            1 => STRING_A,
            _ => 0x0109_b430,
        };
        vec![this, words(e, &[handle])]
    })
    .run()
    .assert_same();
}

const DELETE_THIS: u32 = 0x0340_0c00;

/// A counted object whose `DeleteThis` (slot 4) marks it.
fn counted(e: &mut Engine, count: u32) -> u32 {
    let o = e.mem.alloc(0x10);
    let vtable = e.mem.alloc(0x10);
    e.mem.set_u32(vtable + 4, DELETE_THIS);
    e.mem.set_u32(o, vtable);
    e.mem.set_u32(o + 4, count);
    o
}

fn counted_doubles(e: &mut Engine) {
    e.register(DELETE_THIS, |e, a| {
        e.mem.set_u32(a[0] + 8, 0xdead);
        Ret::default()
    });
}

#[test]
fn stream_object_array_remove_all() {
    Diff::new(entry!(
        0x00a6_4250,
        stream::object_array_remove_all(Ptr<stream::NiTLargeArray>)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world2(e);
        counted_doubles(e);
        let a = counted(e, 1);
        let b = counted(e, 2);
        let array = e.mem.alloc(0x18);
        let size = c.word(0);
        large_array(e, array, &[a, 0, b], size, size);
        vec![array]
    })
    .run()
    .assert_same();
}

const HASH: u32 = 0x0340_0d00;
const KEYS_EQUAL: u32 = 0x0340_0e00;
const SET_VALUE: u32 = 0x0340_0f00;

#[test]
fn stream_name_map_set_at() {
    Diff::new(entry!(
        0x00a6_43e0,
        stream::name_map_set_at(Ptr<NiTPointerMap>, u32, u32)
    ))
    .with(stream_diff)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0x10, 0x30, 0x50]),
        Input::Of(&[3, 0x1_0004]),
    ])
    .setup(|e, c| {
        world2(e);
        e.register(HASH, |e, a| (a[1] % e.mem.u32(a[0] + 4)).into_ret());
        e.register(KEYS_EQUAL, |_, a| (a[1] == a[2]).into_ret());
        e.register(SET_VALUE, |e, a| {
            e.mem.set_u32(a[1] + 4, a[2]);
            e.mem.set_u16(a[1] + 8, a[3] as u16);
            Ret::default()
        });
        e.register(POOL_ALLOCATE_NODE, |e, _| e.mem.alloc(0xc).into_ret());
        let map = pointer_map(e, 2, &[0x10, 0x31, 0x30], c.word(0) as u8);
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, HASH);
        e.mem.set_u32(vtable + 8, KEYS_EQUAL);
        e.mem.set_u32(vtable + 0xc, SET_VALUE);
        e.mem.set_u32(map, vtable);
        vec![map, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();

    for copy in [0, 1] {
        check_stream(|e| {
            name_map_doubles(e);
            let old = text(e, "NiNode");
            let new = text(e, "NiNode");
            assert_ne!(old, new);
            let map = pointer_map(e, 1, &[old], copy);
            e.mem.set_u32(map, NAME_MAP_VTABLE);
            e.register(KEYS_EQUAL, |e, a| {
                (c_string(e, a[1]) == c_string(e, a[2])).into_ret()
            });
            let node = e.mem.u32(e.mem.u32(map + 8));
            e.call(0x00a6_43e0, &[map, new, 7]);
            assert_eq!(e.mem.u32(map + 0xc), 1);
            assert_eq!(e.mem.u32(node + 4), if copy == 0 { new } else { old });
            assert_eq!(e.mem.u16(node + 8), 7);
        });
    }
}

#[test]
fn stream_remove_all_objects() {
    Diff::new(entry!(
        0x00a6_44f0,
        stream::remove_all_objects(Ptr<stream::NiStream>)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, c| {
        world2(e);
        counted_doubles(e);
        let this = ni_stream(e, &[]);
        let size = c.word(0);
        let a = counted(e, 1);
        let b = counted(e, 3);
        large_array(e, this + TOP_OBJECTS, &[a, b], size, size);
        large_array(e, this + FIXED_STRINGS, &[STRING_A, EMPTY], size, size / 2);
        large_array(e, this + OBJECT_SIZES, &[0x40, 0x80], size, size);
        vec![this]
    })
    .run()
    .assert_same();

    check_stream(|e| {
        let this = ni_stream(e, &[]);
        let sizes = this + OBJECT_SIZES;
        // The first zero clears the loop bound. The third word must survive.
        e.mem.set_u32(sizes + 4, sizes + 0xc);
        e.mem.set_u32(sizes + 0xc, 3);
        e.mem.set_u32(sizes + 0x14, 8);
        e.call(0x00a6_44f0, &[this]);
        assert_eq!(e.mem.u32(sizes + 0xc), 0);
        assert_eq!(e.mem.u32(sizes + 0x14), 8);
    });
}

#[test]
fn stream_change_object() {
    Diff::new(entry!(
        0x00a6_4550,
        stream::change_object(Ptr<stream::NiStream>, u32)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world2(e);
        counted_doubles(e);
        let this = ni_stream(e, &[]);
        large_array(e, this + OBJECTS, &[0, 0, 0], 3, 0);
        e.mem.set_u32(this + LOAD_INDEX, 1);
        let object = match c.word(0) {
            0 => 0,
            1 => counted(e, 0),
            _ => counted(e, 4),
        };
        vec![this, object]
    })
    .run()
    .assert_same();
}

/// A stream loading from a binary stream over `data`.
fn loading_stream(e: &mut Engine, data: &[u8]) -> u32 {
    let input = binary_stream(e, data, &[]);
    let this = ni_stream(e, &[]);
    e.mem.set_u32(this + ISTR, input);
    this
}

fn set_doubles(e: &mut Engine) {
    e.register(SET_REALLOC, resize_set);
}

fn resize_set(e: &mut Engine, a: &[u32]) -> Ret {
    let used = e.mem.u32(a[0] + 8);
    let old = e.mem.u32(a[0]);
    let block = e.mem.alloc(4 * a[1]);
    for i in 0..used {
        e.mem.set_u32(block + 4 * i, e.mem.u32(old + 4 * i));
    }
    e.mem.set_u32(a[0], block);
    e.mem.set_u32(a[0] + 4, a[1]);
    Ret::default()
}

/// Fills a `NiTPrimitiveSet` at `at` with `values` and room for `capacity`.
fn primitive_set(e: &mut Engine, at: u32, values: &[u32], capacity: u32) {
    let block = e.mem.alloc(4 * capacity.max(1));
    for (i, v) in values.iter().enumerate() {
        e.mem.set_u32(block + 4 * i as u32, *v);
    }
    e.mem.set_u32(at, if capacity == 0 { 0 } else { block });
    e.mem.set_u32(at + 4, capacity);
    e.mem.set_u32(at + 8, values.len() as u32);
}

#[test]
fn stream_read_link_id() {
    Diff::new(entry!(
        0x00a6_45b0,
        stream::read_link_id(Ptr<stream::NiStream>)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
    .setup(|e, c| {
        world2(e);
        set_doubles(e);
        let this = loading_stream(e, &le(&[c.word(1)]));
        match c.word(0) {
            0 => primitive_set(e, this + LINK_IDS, &[], 0),
            1 => primitive_set(e, this + LINK_IDS, &[5], 1),
            _ => primitive_set(e, this + LINK_IDS, &[5], 4),
        }
        vec![this]
    })
    .run()
    .assert_same();

    check_stream(|e| {
        let this = loading_stream(e, &le(&[7, 9]));
        let set = this + LINK_IDS;
        primitive_set(e, set, &[], 0);
        e.register(READ_FUNCTION, |e, a| {
            e.mem.set_u32(CONFIG, a[1]);
            binary_read(e, a)
        });
        e.register(SET_REALLOC, |e, a| {
            e.mem.set_u32(e.mem.u32(CONFIG), 42);
            resize_set(e, a)
        });
        e.call(0x00a6_45b0, &[this]);
        assert_eq!(e.mem.u32(e.mem.u32(set)), 42);
        assert_eq!(e.mem.u32(set + 8), 1);

        // The destination aliases the used count, so the increment follows the store.
        e.mem.set_u32(set, set + 8);
        e.mem.set_u32(set + 8, 0);
        e.call(0x00a6_45b0, &[this]);
        assert_eq!(e.mem.u32(set + 8), 10);
    });
}

#[test]
fn stream_resolve_link_id() {
    Diff::new(entry!(
        0x00a6_4620,
        stream::resolve_link_id(Ptr<stream::NiStream>) -> u32
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 2, u32::MAX])])
    .setup(|e, c| {
        world2(e);
        let this = loading_stream(e, &le(&[c.word(0)]));
        large_array(e, this + OBJECTS, &[0x5000, 0x6000, 0x7000], 3, 3);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_read_multiple_link_ids() {
    Diff::new(entry!(
        0x00a6_4670,
        stream::read_multiple_link_ids(Ptr<stream::NiStream>) -> u32
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world2(e);
        set_doubles(e);
        let this = loading_stream(e, &le(&[c.word(0), 7, u32::MAX, 9]));
        primitive_set(e, this + LINK_IDS, &[1], 2);
        primitive_set(e, this + LINK_BLOCKS, &[], 0);
        vec![this]
    })
    .run()
    .assert_same();

    check_stream(|e| {
        let this = loading_stream(e, &le(&[3, 7, 8, 9]));
        primitive_set(e, this + LINK_IDS, &[], 3);
        primitive_set(e, this + LINK_BLOCKS, &[], 0);
        e.register(READ_FUNCTION, |e, a| {
            if e.mem.u32(a[0] + READ_AT) == 0 {
                e.mem.set_u32(CONFIG, a[1]);
            } else {
                e.mem.set_u32(e.mem.u32(CONFIG), 1);
            }
            binary_read(e, a)
        });
        e.register(SET_REALLOC, |e, a| {
            e.mem.set_u32(e.mem.u32(CONFIG), 2);
            resize_set(e, a)
        });
        assert_eq!(e.call(0x00a6_4670, &[this]).u32(), 1);
        assert_eq!(e.mem.u32(e.mem.u32(this + LINK_BLOCKS)), 2);
        assert_eq!(e.mem.u32(this + LINK_IDS + 8), 1);
        assert_eq!(e.mem.u32(e.mem.u32(this + LINK_IDS)), 7);
    });
}

#[test]
fn stream_set_number_of_link_ids() {
    Diff::new(entry!(
        0x00a6_4700,
        stream::set_number_of_link_ids(Ptr<stream::NiStream>, u32)
    ))
    .with(stream_diff)
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, c| {
        world2(e);
        set_doubles(e);
        let this = ni_stream(e, &[]);
        let capacity = if c.word(0) == 0 { 1 } else { 3 };
        primitive_set(e, this + LINK_BLOCKS, &[4], capacity);
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();
}

// 00864280 retains the used prefix, dropping nonzero entries past the new capacity.
fn resize_sizes(e: &mut Engine, a: &[u32]) -> Ret {
    let array = a[0];
    let capacity = a[1];
    if capacity == e.mem.u32(array + 8) {
        return Ret::default();
    }
    let old = e.mem.u32(array + 4);
    let used = e.mem.u32(array + 0xc);
    let retained = used.min(capacity);
    for i in retained..used {
        if e.mem.u32(old + 4 * i) != 0 {
            e.mem.set_u32(array + 0x10, e.mem.u32(array + 0x10) - 1);
        }
    }
    let block = if capacity == 0 {
        0
    } else {
        e.mem.alloc(4 * capacity)
    };
    for i in 0..retained {
        e.mem.set_u32(block + 4 * i, e.mem.u32(old + 4 * i));
    }
    e.mem.set_u32(array + 4, block);
    e.mem.set_u32(array + 8, capacity);
    e.mem.set_u32(array + 0xc, retained);
    Ret::default()
}

#[test]
fn stream_load_object_size_table() {
    Diff::new(entry!(
        0x00a6_4740,
        stream::load_object_size_table(Ptr<stream::NiStream>) -> bool
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, c| {
        world2(e);
        e.register(SIZES_ARRAY_SET_SIZE, resize_sizes);
        let this = loading_stream(e, &le(&[0x30, 0, 0x50]));
        let size = c.word(0);
        large_array(e, this + OBJECTS, &[1, 2, 3], size, size);
        // With the flag, the sizes already hold values (two of them non-zero) where the table goes.
        if c.word(1) != 0 {
            large_array(e, this + OBJECT_SIZES, &[9, 9, 0], 3, 2);
        }
        vec![this]
    })
    .run()
    .assert_same();

    for (values, count) in [
        (&[0x30, 0, 0x50][..], 2),
        (&[0, 0, 0x50][..], 1),
        (&[0x30][..], 1),
    ] {
        check_stream(|e| {
            e.register(SIZES_ARRAY_SET_SIZE, resize_sizes);
            let this = loading_stream(e, &le(values));
            let size = values.len() as u32;
            large_array(e, this + OBJECTS, &[1, 2, 3], size, size);
            let sizes = this + OBJECT_SIZES;
            large_array(e, sizes, &[9, 9, 0], 3, 2);
            assert!(e.call(0x00a6_4740, &[this]).bool());
            assert_eq!(e.mem.u32(sizes + 0x10), count);
            assert_eq!(e.mem.u32(sizes + 0xc), size);
            assert_eq!(e.mem.bytes(e.mem.u32(sizes + 4), size * 4), le(values));
        });
    }
}

// ---------------------------------------------------------------------------
// Part 3: the groups, the header, the loads of strings and objects, the stream's construction,
// destruction and its load and save drivers.

const GROUPS_SET_AT: u32 = 0x00ba_3aa0;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const OBJECT_GROUP_CONSTRUCT: u32 = 0x00a8_a620;
const LOADER_MAP_SET_AT: u32 = 0x00a6_42a0;
const POST_PROCESS_ADD: u32 = 0x00a6_4330;
const WRITE_STRING: u32 = 0x00aa_1fd0;
const NIF_MIN_VERSION: u32 = 0x011a_9b08;
const NIF_MAX_VERSION: u32 = 0x011a_9b0c;
const NIF_MAX_USER_VERSION: u32 = 0x011a_9b10;
const NIF_MIN_USER_VERSION: u32 = 0x011f_478c;
const FIXED_STRING_FROM_CSTRING: u32 = 0x00a5_b690;
const OBJECT_ARRAY_FREE_STORAGE: u32 = 0x00a4_7600;
const FIXED_STRINGS_FREE_STORAGE: u32 = 0x00a6_44a0;
const READ_LINE: u32 = 0x00aa_1f10;
const STRSTR: u32 = 0x00ec_7750;
const LOAD_BINARY_U32: u32 = 0x00a2_6df0;
const LOAD_BINARY_U8: u32 = 0x00a6_43b0;
const LOAD_BINARY_BYTES: u32 = 0x00a4_71d0;
const ENDIAN_FLAG_FUNCTION: u32 = 0x00aa_1d40;
const STRCPY_S_FORWARD: u32 = 0x0040_4d80;
const STRCAT_S: u32 = 0x00ec_6bd2;
const MEMSET: u32 = 0x00ec_61c0;
const THREAD_SUSPEND: u32 = 0x00aa_3040;
const SAVE_MAP_GET_AT: u32 = 0x00c7_4990;
const REGISTER_MAP_SET_AT: u32 = 0x00b5_7ea0;
const TEXT_HEADER_LINE: u32 = 0x0109_bd9c;
const TEXT_FILE_FORMAT: u32 = 0x0109_bee8;
const NAME_MAP_VTABLE: u32 = 0x0109_bf7c;

// More offsets in `NiStream`.
const BS_VERSION: u32 = 0x004;
const AUTHOR: u32 = 0x008;
const EXPORT_SCRIPT: u32 = 0x088;
const SAVE_LITTLE_ENDIAN: u32 = 0x1e4;
const REGISTER_MAP: u32 = 0x274;
const LOAD_STATUS: u32 = 0x28c;
const THREAD: u32 = 0x2a0;
const BACKGROUND_PROCEDURE: u32 = 0x2a4;

/// Where the cases of the drivers keep what their doubles read: whether the header loads, the
/// version it sets, what `LoadObject` answers.
const CONFIG: u32 = 0x011c_5100;

// The game object's doubles, one per virtual slot the stream calls.
const OBJECT_DELETE: u32 = 0x0341_0000;
const OBJECT_GET_RTTI: u32 = 0x0341_0100;
const OBJECT_LOAD_BINARY: u32 = 0x0341_0200;
const OBJECT_LINK: u32 = 0x0341_0300;
const OBJECT_SAVE_BINARY: u32 = 0x0341_0400;
const OBJECT_POST_LINK: u32 = 0x0341_0500;
const OBJECT_IS_PLACEHOLDER: u32 = 0x0341_0600;
const OBJECT_RTTI_NAME: u32 = 0x0341_0700;
const OBJECT_BLOCK_SIZE: u32 = 0x0341_0800;
const OBJECT_GROUP: u32 = 0x0341_0900;
const CREATE_GAME_OBJECT: u32 = 0x0341_0a00;
const POST_PROCESS: u32 = 0x0341_0b00;

/// A counted game object: `+4` its count, `+8` set when deleted, `+0xc` the word with its class
/// name, `+0x10` its group, `+0x14` whether it is a placeholder, `+0x18` loads, `+0x1c` the link
/// passes it went through.
fn game_object(e: &mut Engine, name: u32, group: u32) -> u32 {
    let o = e.mem.alloc(0x20);
    let vtable = e.mem.alloc(0x90);
    for (slot, target) in [
        (0x04, OBJECT_DELETE),
        (0x08, OBJECT_GET_RTTI),
        (0x4c, OBJECT_LOAD_BINARY),
        (0x50, OBJECT_LINK),
        (0x58, OBJECT_SAVE_BINARY),
        (0x6c, OBJECT_POST_LINK),
        (0x70, OBJECT_IS_PLACEHOLDER),
        (0x74, OBJECT_RTTI_NAME),
        (0x7c, OBJECT_BLOCK_SIZE),
        (0x80, OBJECT_GROUP),
    ] {
        e.mem.set_u32(vtable + slot, target);
    }
    e.mem.set_u32(o, vtable);
    e.mem.set_u32(o + 4, 1);
    e.mem.set_u32(o + 0xc, name);
    e.mem.set_u32(o + 0x10, group);
    o
}

fn save_binary(e: &mut Engine, a: &[u32]) -> Ret {
    let output = e.mem.u32(a[1] + OSTR);
    let out = e.mem.u32(output + WRITTEN);
    let length = e.mem.u32(output + WRITTEN_LENGTH);
    e.mem.set_u32(out + length, a[0]);
    e.mem.set_u32(output + WRITTEN_LENGTH, length + 4);
    let position = e.mem.u32(output + 4);
    e.mem.set_u32(output + 4, position + 4);
    Ret::default()
}

fn game_object_doubles(e: &mut Engine) {
    e.register(OBJECT_DELETE, |e, a| {
        e.mem.set_u32(a[0] + 8, 0xdead);
        Ret::default()
    });
    e.register(OBJECT_GET_RTTI, |_, _| 0u32.into_ret());
    e.register(OBJECT_LOAD_BINARY, |e, a| {
        let n = e.mem.u32(a[0] + 0x18);
        e.mem.set_u32(a[0] + 0x18, n + 1);
        Ret::default()
    });
    e.register(OBJECT_LINK, |e, a| {
        let n = e.mem.u32(a[0] + 0x1c);
        e.mem.set_u32(a[0] + 0x1c, n | 1);
        Ret::default()
    });
    e.register(OBJECT_POST_LINK, |e, a| {
        let n = e.mem.u32(a[0] + 0x1c);
        e.mem.set_u32(a[0] + 0x1c, n | 2);
        Ret::default()
    });
    e.register(OBJECT_SAVE_BINARY, save_binary);
    e.register(OBJECT_IS_PLACEHOLDER, |e, a| {
        (e.mem.u32(a[0] + 0x14) != 0).into_ret()
    });
    e.register(OBJECT_RTTI_NAME, |_, a| (a[0] + 0xc).into_ret());
    e.register(OBJECT_BLOCK_SIZE, |_, _| 0x40u32.into_ret());
    e.register(OBJECT_GROUP, |e, a| e.mem.u32(a[0] + 0x10).into_ret());
    e.register(CREATE_GAME_OBJECT, |e, _| {
        let o = game_object(e, 0, 0);
        e.mem.set_u32(o + 4, 0);
        o.into_ret()
    });
    e.register(POST_PROCESS, |e, a| {
        let n = e.mem.u32(a[1] + 0x1c);
        e.mem.set_u32(a[1] + 0x1c, n | 4);
        Ret::default()
    });
}

/// The groups array's `SetSize` and `SetAt`, and the object array's.
fn array_doubles(e: &mut Engine) {
    e.register(GROUPS_SET_AT, |e, a| {
        let base = e.mem.u32(a[0] + 4);
        e.mem.set_u32(base + 4 * a[1], e.mem.u32(a[2]));
        if a[1] >= u32::from(e.mem.u16(a[0] + 0xa)) {
            e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
        }
        Ret::default()
    });
    e.register(0x00c1_d790, |e, a| {
        let block = e.mem.alloc(4 + 4 * a[0]);
        e.mem.set_u32(block, a[0]);
        (block + 4).into_ret()
    });
    e.register(OBJECT_ARRAY_FREE_STORAGE, |_, _| Ret::default());
    e.register(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(OBJECT_GROUP_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
}

/// A `NiTArray` of groups at `at` holding `values` (size as many).
fn groups_array(e: &mut Engine, at: u32, values: &[u32]) {
    let base = words(e, &[values, &[0; 4]].concat());
    e.mem.set_u32(at + 4, base);
    e.mem.set_u16(at + 8, values.len() as u16 + 4);
    e.mem.set_u16(at + 0xa, values.len() as u16);
    e.mem
        .set_u16(at + 0xc, values.iter().filter(|v| **v != 0).count() as u16);
    e.mem.set_u16(at + 0xe, 2);
}

#[test]
fn stream_load_groups() {
    Diff::new(entry!(
        0x00a6_47f0,
        stream::load_groups(Ptr<stream::NiStream>)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag, Input::Flag])
    .setup(|e, c| {
        world2(e);
        array_doubles(e);
        if c.word(1) != 0 {
            e.register(OPERATOR_NEW, |_, _| 0u32.into_ret());
        }
        let this = loading_stream(e, &le(&[c.word(0), 0x10, 0x20, 0x30]));
        if c.word(2) != 0 {
            let old = words(e, &[7]);
            groups_array(e, this + GROUPS, &[0, old, 0]);
        } else {
            groups_array(e, this + GROUPS, &[]);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_register_loader() {
    Diff::new(entry!(0x00a6_4900, stream::register_loader(u32, u32) -> u32))
        .with(stream_diff)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world2(e);
            e.register(LOADER_MAP_SET_AT, |e, a| {
                e.mem.set_u32(a[0] + 4, a[1]);
                e.mem.set_u32(a[0] + 8, a[2]);
                Ret::default()
            });
            let map = words(e, &[0, 0, 0]);
            e.mem.set_u32(LOADERS, map);
            vec![text(e, "NiNode"), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn stream_register_post_process_function() {
    Diff::new(entry!(
        0x00a6_4920,
        stream::register_post_process_function(u32) -> u32
    ))
    .with(stream_diff)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world2(e);
        e.register(POST_PROCESS_ADD, |e, a| {
            let count = e.mem.u32(a[0] + 4);
            e.mem.set_u32(a[0] + 8 + 4 * count, e.mem.u32(a[1]));
            e.mem.set_u32(a[0] + 4, count + 1);
            count.into_ret()
        });
        let array = words(e, &[0, 2, 0, 0, 0, 0]);
        e.mem.set_u32(POST_PROCESS_FUNCTIONS, array);
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

const SET_ENDIAN_SWAP: u32 = 0x0340_1000;

#[test]
fn stream_save_header() {
    Diff::new(entry!(
        0x00a6_4940,
        stream::save_header(Ptr<stream::NiStream>)
    ))
    .with(stream_diff)
    .inputs(&[Input::Flag, Input::Of(&[0, 0x22])])
    .setup(|e, c| {
        world2(e);
        e.map(0x011a_9000, 0x1000);
        e.mem.write(
            TEXT_HEADER_LINE,
            b"Gamebryo File Format, Version 20.2.0.7\n\0",
        );
        e.mem.set_u32(NIF_MAX_VERSION, 0x1402_0007);
        e.mem.set_u32(NIF_MAX_USER_VERSION, c.word(1));
        e.register(SET_ENDIAN_SWAP, |e, a| {
            e.mem.set_u32(a[0] + 0x24, a[1] + 0x100);
            Ret::default()
        });
        e.register(WRITE_STRING, |e, a| {
            let s = c_string(e, a[1]);
            let out = e.mem.u32(a[0] + WRITTEN);
            let length = e.mem.u32(a[0] + WRITTEN_LENGTH);
            e.mem.write(out + length, &s);
            e.mem
                .set_u32(a[0] + WRITTEN_LENGTH, length + s.len() as u32);
            Ret::default()
        });
        let this = saving_stream(e, &[(0x10, SET_ENDIAN_SWAP)], &[]);
        e.mem.set_u8(this + SAVE_LITTLE_ENDIAN, c.word(0) as u8);
        e.mem.set_u32(this + BS_VERSION, 0x22);
        e.mem.write(this + AUTHOR, b"Lau\0");
        e.mem.write(this + EXPORT_SCRIPT, b"Export\0");
        large_array(e, this + OBJECTS, &[1, 2], 2, 2);
        vec![this]
    })
    .run()
    .assert_same();

    check_stream(|e| {
        e.map(0x011a_9000, 0x1000);
        e.mem.set_u32(NIF_MAX_USER_VERSION, 11);
        e.register(SET_ENDIAN_SWAP, |_, _| Ret::default());
        e.register(WRITE_STRING, |_, _| Ret::default());
        let this = saving_stream(e, &[(0x10, SET_ENDIAN_SWAP)], &[]);
        for field in [AUTHOR, 0x48, EXPORT_SCRIPT] {
            e.mem.write(this + field, b"Test\0");
        }
        let mut call = 0;
        e.register_double(WRITE_FUNCTION, move |e, a| {
            // Five binary header fields precede the three prefix and payload pairs.
            if matches!(call, 5 | 7 | 9) {
                assert_eq!(e.mem.u8(a[1]), 5);
                e.mem.set_u8(a[1], 2);
            }
            call += 1;
            binary_write(e, a)
        });
        e.call(0x00a6_4940, &[this]);
        let output = e.mem.u32(this + OSTR);
        assert_eq!(e.mem.u32(output + WRITTEN_LENGTH), 26);
        assert_eq!(
            e.mem.bytes(e.mem.u32(output + WRITTEN) + 17, 9),
            b"\x02Te\x02Te\x02Te"
        );
    });
}

#[test]
fn stream_prepare_groups() {
    Diff::new(entry!(
        0x00a6_4b80,
        stream::prepare_groups(Ptr<stream::NiStream>)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 4, 5])])
    .setup(|e, c| {
        world2(e);
        game_object_doubles(e);
        array_doubles(e);
        let this = ni_stream(e, &[]);
        groups_array(e, this + GROUPS, &[]);
        let shared = words(e, &[9]);
        let other = words(e, &[9]);
        let a = game_object(e, 0, shared);
        let b = game_object(e, 0, other);
        let d = game_object(e, 0, shared);
        let none = game_object(e, 0, 0);
        let size = c.word(0);
        large_array(e, this + OBJECTS, &[a, 0, b, d, none], size, size);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn stream_free_load_data() {
    Diff::new(entry!(
        0x00a6_4ca0,
        stream::free_load_data(Ptr<stream::NiStream>)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, c| {
        world2(e);
        game_object_doubles(e);
        let this = ni_stream(e, &[]);
        let a = game_object(e, 0, 0);
        let b = game_object(e, 0, 0);
        e.mem.set_u32(b + 4, 2);
        let size = c.word(0);
        large_array(e, this + OBJECTS, &[a, b], size, size);
        primitive_set(e, this + LINK_IDS, &[1, 2], 2);
        primitive_set(e, this + LINK_BLOCKS, &[2], 2);
        e.mem.set_u32(this + LINK_INDEX, 1);
        e.mem.set_u32(this + LINK_BLOCK_INDEX, 1);
        vec![this]
    })
    .run()
    .assert_same();
}

/// The bytes of a length-prefixed string.
fn prefixed(length: u32, s: &str) -> Vec<u8> {
    [le(&[length]), s.as_bytes().to_vec(), vec![0; 4]].concat()
}

#[test]
fn stream_load_c_string() {
    Diff::new(entry!(
        0x00a6_4ce0,
        stream::load_c_string(Ptr<stream::NiStream>, Ptr)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 5, 0x8000_0000])])
    .setup(|e, c| {
        world2(e);
        let this = loading_stream(e, &prefixed(c.word(0), "Bip01"));
        vec![this, words(e, &[0x1234])]
    })
    .run()
    .assert_same();

    check_stream(|e| {
        let this = loading_stream(e, &prefixed(5, "Bip01"));
        let out = words(e, &[0]);
        let redirected = words(e, &[u32::MAX, u32::MAX]);
        e.register_double(READ_FUNCTION, move |e, a| {
            if e.mem.u32(a[0] + READ_AT) == 0 {
                e.mem.set_u32(CONFIG, a[1]);
            } else {
                assert_eq!(a[2], 3);
                assert_eq!(a[1], e.mem.u32(out));
                e.mem.set_u32(e.mem.u32(CONFIG), 2);
                e.mem.set_u32(out, redirected);
            }
            binary_read(e, a)
        });
        e.register(ALLOCATE, |e, a| {
            assert_eq!(a[0], 6);
            e.mem.set_u32(e.mem.u32(CONFIG), 3);
            e.mem.alloc(a[0]).into_ret()
        });
        e.call(0x00a6_4ce0, &[this, out]);
        assert_eq!(e.mem.u32(out), redirected);
        assert_eq!(e.mem.bytes(redirected, 6), [255, 255, 0, 255, 255, 255]);
    });
}

#[test]
fn stream_load_c_string_into() {
    Diff::new(entry!(
        0x00a6_4d80,
        stream::load_c_string_into(Ptr<stream::NiStream>, u32)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 3, 5])])
    .setup(|e, c| {
        world2(e);
        let this = loading_stream(e, &prefixed(c.word(0), "NiNode"));
        let destination = words(e, &[u32::MAX, u32::MAX]);
        vec![this, destination]
    })
    .run()
    .assert_same();

    check_stream(|e| {
        let this = loading_stream(e, &prefixed(5, "NiNode"));
        let destination = words(e, &[u32::MAX, u32::MAX]);
        e.register(READ_FUNCTION, |e, a| {
            if e.mem.u32(a[0] + READ_AT) == 0 {
                e.mem.set_u32(CONFIG, a[1]);
            } else {
                e.mem.set_u32(e.mem.u32(CONFIG), 2);
            }
            binary_read(e, a)
        });
        e.call(0x00a6_4d80, &[this, destination]);
        assert_eq!(e.mem.bytes(destination, 6), b"Ni\0od\xff");
    });
}

/// `FIXED_STRING_FROM_CSTRING` for the tests: the empty handle for null or an empty string,
/// otherwise `STRING_B` with a reference added.
fn fixed_string_doubles(e: &mut Engine) {
    e.register(FIXED_STRING_FROM_CSTRING, |e, a| {
        if a[0] == 0 || e.mem.u8(a[0]) == 0 {
            return EMPTY.into_ret();
        }
        let count = e.mem.u32(STRING_B - 8);
        e.mem.set_u32(STRING_B - 8, count + 1);
        STRING_B.into_ret()
    });
}

#[test]
fn stream_load_fixed_string() {
    Diff::new(entry!(
        0x00a6_4df0,
        stream::load_fixed_string(Ptr<stream::NiStream>, Ptr)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[u32::MAX, 0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world2(e);
        fixed_string_doubles(e);
        let this = loading_stream(e, &le(&[c.word(0)]));
        large_array(e, this + FIXED_STRINGS, &[STRING_A, STRING_B, EMPTY], 3, 2);
        let held = [EMPTY, STRING_A, STRING_B][c.word(1) as usize];
        vec![this, words(e, &[held])]
    })
    .run()
    .assert_same();

    check_stream(|e| {
        let this = loading_stream(e, &le(&[u32::MAX]));
        let out = words(e, &[0]);
        e.register(FIXED_STRING_FROM_CSTRING, |_, _| {
            panic!("pooled a null handle")
        });
        e.register(INTERLOCKED_DECREMENT, |_, _| {
            panic!("released a null handle")
        });
        e.call(0x00a6_4df0, &[this, out]);
        assert_eq!(e.mem.u32(out), 0);
    });
}

#[test]
fn stream_load_c_string_as_fixed_string() {
    Diff::new(entry!(
        0x00a6_4ea0,
        stream::load_c_string_as_fixed_string(Ptr<stream::NiStream>, Ptr)
    ))
    .with(stream_diff)
    .inputs(&[
        Input::Of(&[0, 5, 0x3ff, 0x400, u32::MAX]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, c| {
        world2(e);
        fixed_string_doubles(e);
        let long = "x".repeat(0x400);
        let this = loading_stream(e, &prefixed(c.word(0), &long));
        let held = [EMPTY, STRING_A, STRING_B][c.word(1) as usize];
        vec![this, words(e, &[held])]
    })
    .run()
    .assert_same();
}

/// A fixed strings array at `at` the way `new[]` made it: the count in front of the elements.
fn fixed_array(e: &mut Engine, at: u32, handles: &[u32], size: u32) {
    let block = e.mem.alloc(4 * handles.len() as u32 + 4);
    e.mem.set_u32(block, handles.len() as u32);
    for (i, h) in handles.iter().enumerate() {
        e.mem.set_u32(block + 4 + 4 * i as u32, *h);
    }
    e.mem.set_u32(at + 4, block + 4);
    e.mem.set_u32(at + 8, handles.len() as u32);
    e.mem.set_u32(at + 0xc, size);
    let used = handles[..size as usize]
        .iter()
        .filter(|h| **h != EMPTY)
        .count();
    e.mem.set_u32(at + 0x10, used as u32);
    e.mem.set_u32(at + 0x14, 2);
}

#[test]
fn stream_fixed_strings_set_size() {
    Diff::new(entry!(
        0x00a6_5140,
        stream::fixed_strings_set_size(Ptr<stream::NiTLargeArray>, u32)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 3, 5]), Input::Flag])
    .setup(|e, c| {
        world2(e);
        let array = e.mem.alloc(0x18);
        if c.word(1) != 0 {
            fixed_array(e, array, &[STRING_A, EMPTY, STRING_B], 3);
        } else {
            e.mem.set_u32(array + 0x14, 2);
        }
        vec![array, c.word(0)]
    })
    .run()
    .assert_same();
}

fn array_delete_inputs() -> Vec<Input> {
    vec![Input::Of(&[0, 1, 3])]
}

fn array_delete_setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    world2(e);
    e.register(OBJECT_ARRAY_FREE_STORAGE, |_, _| Ret::default());
    e.register(FIXED_STRINGS_FREE_STORAGE, |_, _| Ret::default());
    let array = e.mem.alloc(0x18);
    large_array(e, array, &[1, 2], 2, 2);
    vec![array, c.word(0)]
}

#[test]
fn stream_object_array_base_delete() {
    Diff::new(entry!(
        0x00a6_52d0,
        stream::object_array_base_delete(
            Ptr<stream::NiTLargeArray>,
            u32,
        ) -> Ptr<stream::NiTLargeArray>
    ))
    .with(stream_diff)
    .inputs(&array_delete_inputs())
    .setup(array_delete_setup)
    .run()
    .assert_same();
}

#[test]
fn stream_fixed_strings_array_base_delete() {
    Diff::new(entry!(
        0x00a6_6070,
        stream::fixed_strings_array_base_delete(
            Ptr<stream::NiTLargeArray>,
            u32,
        ) -> Ptr<stream::NiTLargeArray>
    ))
    .with(stream_diff)
    .inputs(&array_delete_inputs())
    .setup(array_delete_setup)
    .run()
    .assert_same();
}

/// A stream with all its parts filled for the destructors: input and output streams when
/// `streams`, a background procedure when `procedure` (each deleted through slot 0).
fn full_stream(e: &mut Engine, streams: bool, procedure: bool) -> u32 {
    world2(e);
    game_object_doubles(e);
    e.register(OBJECT_ARRAY_FREE_STORAGE, |_, _| Ret::default());
    e.register(FIXED_STRINGS_FREE_STORAGE, |_, _| Ret::default());
    e.register(FILE_DELETE, |e, a| {
        e.mem.set_u32(a[0] + 0xc, a[1] + 0x40);
        Ret::default()
    });
    let this = ni_stream(e, &[]);
    if streams {
        let input = ni_stream(e, &[(0, FILE_DELETE)]);
        let output = ni_stream(e, &[(0, FILE_DELETE)]);
        e.mem.set_u32(this + ISTR, input);
        e.mem.set_u32(this + OSTR, output);
    }
    if procedure {
        let p = ni_stream(e, &[(0, FILE_DELETE)]);
        e.mem.set_u32(this + BACKGROUND_PROCEDURE, p);
    }
    let a = game_object(e, 0, 0);
    large_array(e, this + TOP_OBJECTS, &[a], 1, 1);
    large_array(e, this + FIXED_STRINGS, &[STRING_A], 1, 1);
    large_array(e, this + OBJECT_SIZES, &[0x40], 1, 1);
    large_array(e, this + OBJECTS, &[a], 1, 1);
    let map = pointer_map(e, 2, &[], 0);
    e.mem.write(this + REGISTER_MAP, &e.mem.bytes(map, 0x10));
    primitive_set(e, this + LINK_IDS, &[1], 1);
    primitive_set(e, this + LINK_BLOCKS, &[1], 1);
    groups_array(e, this + GROUPS, &[0]);
    this
}

#[test]
fn stream_destruct() {
    Diff::new(entry!(0x00a6_5300, stream::destruct(Ptr<stream::NiStream>)))
        .with(stream_diff)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| vec![full_stream(e, c.word(0) != 0, c.word(1) != 0)])
        .run()
        .assert_same();
}

#[test]
fn stream_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a6_6350,
        stream::scalar_deleting_destructor(Ptr<stream::NiStream>, u32) -> Ptr<stream::NiStream>
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, c| vec![full_stream(e, c.word(1) != 0, true), c.word(0)])
    .run()
    .assert_same();
}

/// Takes `n` bytes from the input stream of the `NiStream` at `this`.
fn take(e: &mut Engine, this: u32, n: u32) -> Vec<u8> {
    let input = e.mem.u32(this + ISTR);
    let at = e.mem.u32(input + READ_AT);
    let data = e.mem.u32(input + DATA);
    e.mem.set_u32(input + READ_AT, at + n);
    e.mem.bytes(data + at, n)
}

fn header_doubles(e: &mut Engine) {
    e.map(0x011a_9000, 0x1000);
    e.mem.set_u32(NIF_MIN_VERSION, 0x0400_0000);
    e.mem.set_u32(NIF_MAX_VERSION, 0x1402_0007);
    e.mem.set_u32(NIF_MIN_USER_VERSION, 1);
    e.mem.set_u32(NIF_MAX_USER_VERSION, 0x22);
    e.mem.write(TEXT_FILE_FORMAT, b"File Format\0");
    e.register(SET_ENDIAN_SWAP, |e, a| {
        e.mem.set_u32(a[0] + 0x24, a[1] + 0x100);
        Ret::default()
    });
    e.register(READ_LINE, |e, a| {
        let line = e.mem.u32(a[0] + 0x20);
        let s = c_string(e, line);
        e.mem.write(a[1], &s);
        e.mem.set_u8(a[1] + s.len() as u32, 0);
        Ret::default()
    });
    e.register(STRSTR, |e, a| {
        let hay = c_string(e, a[0]);
        let needle = c_string(e, a[1]);
        let at = hay
            .windows(needle.len())
            .position(|w| w == needle.as_slice());
        at.map_or(0, |i| a[0] + i as u32).into_ret()
    });
    e.register(LOAD_BINARY_U8, |e, a| {
        let b = take(e, a[0], 1);
        e.mem.write(a[1], &b);
        Ret::default()
    });
    e.register(LOAD_BINARY_U32, |e, a| {
        let b = take(e, a[0], 4);
        e.mem.write(a[1], &b);
        Ret::default()
    });
    e.register(LOAD_BINARY_BYTES, |e, a| {
        let b = take(e, a[0], a[2]);
        e.mem.write(a[1], &b);
        Ret::default()
    });
    e.register(ENDIAN_FLAG_FUNCTION, |_, _| true.into_ret());
    e.register(STRCPY_S_FORWARD, |e, a| {
        let s = c_string(e, a[2]);
        e.mem.write(a[0], &s);
        e.mem.set_u8(a[0] + s.len() as u32, 0);
        0u32.into_ret()
    });
}

#[test]
fn stream_load_header() {
    let rewritten = std::rc::Rc::new(std::cell::Cell::new(false));
    let observed = rewritten.clone();
    Diff::new(entry!(
        0x00a6_5400,
        stream::load_header(Ptr<stream::NiStream>) -> bool
    ))
    .with(stream_diff)
    .inputs(&[
        Input::Of(&[
            0x0300_0000,
            0x0a00_0102,
            0x0a00_0165,
            0x1402_0007,
            0x1500_0000,
        ]),
        Input::Of(&[0, 0xb, 0x30]),
        Input::Of(&[1, 0]),
        Input::Flag,
    ])
    .setup(move |e, c| {
        world2(e);
        array_doubles(e);
        header_doubles(e);
        let version = c.word(0);
        let mut data = le(&[version]);
        if version >= 0x1400_0003 {
            data.push(c.word(2) as u8);
        }
        if version >= 0x0a00_0108 {
            data.extend(le(&[c.word(1)]));
        } else if c.word(1) == 0 {
            // Older files omit the user version. Also exercise the rejection with minimum 1.
            e.mem.set_u32(NIF_MIN_USER_VERSION, 0);
        }
        data.extend(le(&[3, 0x22]));
        data.extend_from_slice(b"\x04Lau\0\x01\0\x03Ex\0");
        let this = loading_stream(e, &data);
        let input = e.mem.u32(this + ISTR);
        let vtable = e.mem.u32(input);
        e.mem.set_u32(vtable + 0x10, SET_ENDIAN_SWAP);
        let line = if c.word(3) != 0 {
            text(e, "Gamebryo File Format, Version 20.2.0.7")
        } else {
            text(e, "Not a model")
        };
        e.mem.set_u32(input + 0x20, line);
        if version == 0x0a00_0102 && c.word(1) == 0 && c.word(3) != 0 {
            // Reading the author length immediately follows the 10.0.1.2 rewrite.
            let observed = observed.clone();
            e.register_double(LOAD_BINARY_U8, move |e, a| {
                assert_eq!(e.mem.u32(this + FILE_VERSION), 0x0a00_0101);
                observed.set(true);
                let b = take(e, a[0], 1);
                e.mem.write(a[1], &b);
                Ret::default()
            });
        }
        vec![this]
    })
    .run()
    .assert_same();

    for (version, user, endian, bs, accepted) in [
        (0x0402_00ff, 0, 1, 0, false),
        (0x0402_0100, 0, 1, 0, true),
        (0x1402_0007, 0, 1, 0, true),
        (0x1402_0007, 11, 0, 0x15, true),
        (0x1402_0007, 11, 1, 0x14, false),
        (0x1402_0007, 12, 1, 0x22, false),
        (0x1402_0008, 11, 1, 0x22, false),
    ] {
        check_stream(|e| {
            array_doubles(e);
            header_doubles(e);
            e.mem.set_u32(NIF_MIN_VERSION, 0x0402_0100);
            e.mem.set_u32(NIF_MIN_USER_VERSION, 0);
            e.mem.set_u32(NIF_MAX_USER_VERSION, 11);
            e.register(ENDIAN_FLAG_FUNCTION, |_, _| false.into_ret());
            let mut data = le(&[version]);
            if version >= 0x1400_0003 {
                data.push(endian);
                data.extend(le(&[user]));
            }
            data.extend(le(&[3, bs]));
            data.extend_from_slice(b"\x04Lau\0\x01\0\x03Ex\0");
            let this = loading_stream(e, &data);
            let input = e.mem.u32(this + ISTR);
            let line = text(e, "Gamebryo File Format, Version 20.2.0.7");
            e.mem.set_u32(input + 0x20, line);
            e.mem.set_u32(e.mem.u32(input) + 0x10, SET_ENDIAN_SWAP);
            assert_eq!(e.call(0x00a6_5400, &[this]).bool(), accepted);
            if accepted {
                assert_eq!(e.mem.u32(input + 0x24), 0x100 + u32::from(endian != 1));
                assert_eq!(e.mem.u32(this + BS_VERSION), bs);
            } else {
                let too_new = version > 0x1402_0007 || user > 11;
                assert_eq!(e.mem.u32(this + LAST_ERROR), if too_new { 4 } else { 3 });
            }
        });
    }
    assert!(
        rewritten.get(),
        "10.0.1.2 header never reached the author field"
    );
}

#[test]
fn stream_load_top_level_objects() {
    Diff::new(entry!(
        0x00a6_5720,
        stream::load_top_level_objects(Ptr<stream::NiStream>)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world2(e);
        array_doubles(e);
        game_object_doubles(e);
        let this = loading_stream(e, &le(&[c.word(0), 1, u32::MAX, 0]));
        let a = game_object(e, 0, 0);
        let b = game_object(e, 0, 0);
        large_array(e, this + OBJECTS, &[a, b], 2, 2);
        large_array(e, this + TOP_OBJECTS, &[], 0, 0);
        vec![this]
    })
    .run()
    .assert_same();
}

fn class_table_doubles(e: &mut Engine) {
    e.register(STRCAT_S, |e, a| {
        let s = c_string(e, a[0]);
        let t = c_string(e, a[2]);
        e.mem.write(a[0] + s.len() as u32, &t);
        e.mem.set_u8(a[0] + (s.len() + t.len()) as u32, 0);
        0u32.into_ret()
    });
    e.register(MAP_GET_AT, |e, a| {
        let name = c_string(e, a[1]);
        if name == b"NiNode" || name == b"bhkConvexListShape" {
            e.mem.set_u32(a[2], CREATE_GAME_OBJECT);
            true.into_ret()
        } else {
            false.into_ret()
        }
    });
}

/// The bytes of a class table: the count, then each name with its length in front.
fn class_table(names: &[&str]) -> Vec<u8> {
    let mut out = (names.len() as u16).to_le_bytes().to_vec();
    for name in names {
        out.extend(le(&[name.len() as u32]));
        out.extend(name.as_bytes());
    }
    out
}

fn class_indices(indices: &[u16]) -> Vec<u8> {
    indices.iter().flat_map(|i| i.to_le_bytes()).collect()
}

#[test]
fn stream_load_rtti() {
    Diff::new(entry!(
        0x00a6_5800,
        stream::load_rtti(Ptr<stream::NiStream>) -> bool
    ))
    .with(stream_diff)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0x1401_0000, 0x1402_0007]),
    ])
    .setup(|e, c| {
        world2(e);
        array_doubles(e);
        game_object_doubles(e);
        class_table_doubles(e);
        let (names, indices): (&[&str], &[u16]) = match c.word(0) {
            0 => (&["NiNode"], &[0, 0]),
            1 => (&["NiControllerManager"], &[0, 0]),
            2 => (
                &["NiNode", "NiMissing", "bhkConvexListShape"],
                &[0, 0x8001, 0x8002, 1],
            ),
            _ => (&["NiNode"], &[0x8000, 0]),
        };
        let data = [class_table(names), class_indices(indices), vec![0; 8]].concat();
        let this = loading_stream(e, &data);
        // Placeholders (bit 15) only mean something after 20.2.0.4; before it the index is taken
        // whole and lands past the table.
        let version = if c.word(0) >= 2 {
            0x1402_0007
        } else {
            c.word(1)
        };
        e.mem.set_u32(this + FILE_VERSION, version);
        large_array(e, this + OBJECTS, &[0; 4], 0, 0);
        e.mem.set_u32(this + OBJECTS + 8, indices.len() as u32);
        vec![this]
    })
    .run()
    .assert_same();

    check_stream(|e| {
        array_doubles(e);
        game_object_doubles(e);
        let data = [
            class_table(&["bhkConvexListShape", "NiTriShape", "NiNode"]),
            class_indices(&[0, 1, 0, 1, 0x8002]),
        ]
        .concat();
        let this = loading_stream(e, &data);
        e.mem.set_u32(this + FILE_VERSION, 0x1402_0007);
        large_array(e, this + OBJECTS, &[0; 5], 0, 0);
        e.mem.set_u32(this + OBJECTS + 8, 5);
        // Lookup can both remove and introduce the name that suppresses construction.
        e.register(MAP_GET_AT, |e, a| {
            let creator = match c_string(e, a[1]).as_slice() {
                b"bhkConvexListShape" => {
                    e.mem.write(a[1], b"NiNode\0");
                    CREATE_GAME_OBJECT
                }
                b"NiTriShape" => CREATOR,
                b"NiNode" => {
                    e.mem.write(a[1], b"bhkConvexListShape\0");
                    CREATE_GAME_OBJECT
                }
                _ => panic!("unexpected class"),
            };
            e.mem.set_u32(a[2], creator);
            true.into_ret()
        });
        e.register(CREATOR, |e, _| {
            let object = game_object(e, 0, 0);
            e.mem.set_u32(object + 4, 0);
            e.mem.set_u32(object + 0x18, 1);
            object.into_ret()
        });
        assert!(e.call(0x00a6_5800, &[this]).bool());
        let base = e.mem.u32(this + OBJECTS + 4);
        for index in 0..4 {
            let object = e.mem.u32(base + 4 * index);
            assert_ne!(object, 0);
            assert_eq!(e.mem.u32(object + 0x18), index % 2);
        }
        assert_eq!(e.mem.u32(base + 16), 0);
    });
}

#[test]
fn stream_load_fixed_strings() {
    Diff::new(entry!(
        0x00a6_5b00,
        stream::load_fixed_strings(Ptr<stream::NiStream>) -> bool
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        world2(e);
        fixed_string_doubles(e);
        let data = [le(&[c.word(0), 6]), prefixed(6, "Bip01 "), prefixed(0, "")].concat();
        let this = loading_stream(e, &data);
        if c.word(1) != 0 {
            fixed_array(e, this + FIXED_STRINGS, &[STRING_A], 1);
        } else {
            e.mem.set_u32(this + FIXED_STRINGS + 0x14, 2);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

const LOAD_HEADER: u32 = 0x0340_1100;
const LOAD_OBJECT: u32 = 0x0340_1200;
const LOAD_TOP_LEVEL_OBJECTS: u32 = 0x0340_1300;
const LOAD_SIZE_TABLE: u32 = 0x0340_1400;

#[test]
fn stream_load_stream() {
    let skipped = std::rc::Rc::new(std::cell::Cell::new(false));
    let observed = skipped.clone();
    let resumed = std::rc::Rc::new(std::cell::Cell::new(false));
    let processed = resumed.clone();
    Diff::new(entry!(
        0x00a6_5c60,
        stream::load_stream(Ptr<stream::NiStream>) -> bool
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(move |e, c| {
        world2(e);
        array_doubles(e);
        game_object_doubles(e);
        class_table_doubles(e);
        fixed_string_doubles(e);
        position_doubles(e);
        e.register(THREAD_SUSPEND, |e, a| {
            e.mem.set_u32(a[0], 0x5);
            Ret::default()
        });
        e.register(LOAD_HEADER, |e, a| {
            e.mem.set_u32(a[0] + FILE_VERSION, e.mem.u32(CONFIG + 4));
            (e.mem.u32(CONFIG) != 0).into_ret()
        });
        e.register(LOAD_OBJECT, |e, _| {
            let left = e.mem.u32(CONFIG + 8);
            e.mem.set_u32(CONFIG + 8, left.wrapping_sub(1));
            (left != 0).into_ret()
        });
        e.register(LOAD_SIZE_TABLE, |e, a| {
            large_array(e, a[0] + OBJECT_SIZES, &[4, 12], 2, 2);
            true.into_ret()
        });
        let observed = observed.clone();
        e.register_double(LOAD_TOP_LEVEL_OBJECTS, move |e, a| {
            if e.mem.u32(a[0] + FILE_VERSION) == 0x1402_0007 {
                let input = e.mem.u32(a[0] + ISTR);
                assert_eq!(e.mem.u32(input + WRITTEN_LENGTH), 12);
                observed.set(true);
            }
            let objects = e.mem.u32(a[0] + OBJECTS + 4);
            let top = e.mem.u32(a[0] + TOP_OBJECTS + 4);
            e.mem.set_u32(top, e.mem.u32(objects));
            e.mem.set_u32(a[0] + TOP_OBJECTS + 0xc, 1);
            Ret::default()
        });
        let case = c.word(0);
        let (version, data) = match case {
            5 => (
                0x0a00_0100,
                [class_table(&["NiNode"]), class_indices(&[0, 0]), le(&[0])].concat(),
            ),
            6 => (
                0x1402_0007,
                [
                    class_table(&["NiNode", "bhkConvexListShape"]),
                    class_indices(&[0x8001, 0]),
                    le(&[0, 0, 0]),
                ]
                .concat(),
            ),
            _ => (0x0400_0000, vec![0; 8]),
        };
        e.mem.set_u32(CONFIG, u32::from(case != 0));
        e.mem.set_u32(CONFIG + 4, version);
        e.mem.set_u32(CONFIG + 8, if case == 2 { 1 } else { 9 });
        let this = loading_stream(e, &[data, vec![0; 8]].concat());
        let input = e.mem.u32(this + ISTR);
        let vtable = e.mem.u32(input);
        e.mem.set_u32(vtable + 8, SEEK);
        e.mem.set_u32(vtable + 0xc, GET_POSITION);
        let vtable = e.mem.u32(this);
        for (slot, target) in [
            (0x34, LOAD_HEADER),
            (0x48, LOAD_TOP_LEVEL_OBJECTS),
            (0x50, LOAD_OBJECT),
            (0x5c, LOAD_SIZE_TABLE),
        ] {
            e.mem.set_u32(vtable + slot, target);
        }
        match case {
            3 => e.mem.set_u32(this + LOAD_STATUS, 2),
            4 => e.mem.set_u32(this + LOAD_STATUS, 3),
            _ => {}
        }
        let thread = words(e, &[0]);
        e.mem.set_u32(this + THREAD, thread);
        if matches!(case, 5 | 6) {
            large_array(e, this + OBJECTS, &[0, 0], 0, 0);
        } else {
            let a = game_object(e, 0, 0);
            let b = game_object(e, 0, 0);
            large_array(e, this + OBJECTS, &[a, b], 2, 2);
        }
        e.mem.set_u32(this + OBJECTS + 8, 2);
        if case == 7 {
            // Request suspension afresh at each pass, including after the last post-link.
            e.mem.set_u32(this + LOAD_STATUS, 3);
            e.register_double(THREAD_SUSPEND, move |e, a| {
                assert_eq!(a[0], thread);
                assert_eq!(e.mem.u32(this + LOAD_STATUS), 4);
                e.mem.set_u32(thread, e.mem.u32(thread) + 1);
                Ret::default()
            });
            for (slot, bit) in [(OBJECT_LINK, 1), (OBJECT_POST_LINK, 2)] {
                e.register_double(slot, move |e, a| {
                    e.mem.set_u32(a[0] + 0x1c, e.mem.u32(a[0] + 0x1c) | bit);
                    e.mem.set_u32(this + LOAD_STATUS, 3);
                    Ret::default()
                });
            }
            let processed = processed.clone();
            e.register_double(POST_PROCESS, move |e, a| {
                assert_eq!(e.mem.u32(thread), 5);
                processed.set(true);
                assert_eq!(e.mem.u32(this + LOAD_STATUS), 4);
                e.mem.set_u32(a[1] + 0x1c, e.mem.u32(a[1] + 0x1c) | 4);
                Ret::default()
            });
        }
        if case == 6 {
            // The first object has no loader. GetPosition advances the load index before Seek.
            e.register_double(GET_POSITION, move |e, a| {
                assert_eq!(e.mem.u32(this + LOAD_INDEX), 0);
                e.mem.set_u32(this + LOAD_INDEX, 1);
                e.mem.u32(a[0] + 4).into_ret()
            });
        }
        large_array(e, this + TOP_OBJECTS, &[], 0, 0);
        groups_array(e, this + GROUPS, &[]);
        e.mem.set_u32(this + FIXED_STRINGS + 0x14, 2);
        primitive_set(e, this + LINK_IDS, &[], 0);
        primitive_set(e, this + LINK_BLOCKS, &[], 0);
        let functions = words(e, &[0, POST_PROCESS]);
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array + 4, functions);
        e.mem.set_u16(array + 8, 2);
        e.mem.set_u16(array + 0xa, 2);
        e.mem.set_u16(array + 0xc, 1);
        e.mem.set_u32(POST_PROCESS_FUNCTIONS, array);
        vec![this]
    })
    .run()
    .assert_same();
    assert!(skipped.get(), "the placeholder was never skipped");
    assert!(resumed.get(), "suspended load never reached postprocessing");
}

#[test]
fn stream_fixed_strings_add() {
    Diff::new(entry!(
        0x00a6_5f80,
        stream::fixed_strings_add(Ptr<stream::NiTLargeArray>, Ptr) -> u32
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world2(e);
        let array = e.mem.alloc(0x18);
        match c.word(0) {
            0 => fixed_array(e, array, &[STRING_A, EMPTY], 2),
            1 => fixed_array(e, array, &[STRING_A, STRING_B], 2),
            _ => fixed_array(e, array, &[STRING_A, STRING_B, EMPTY], 2),
        }
        let handle = [EMPTY, STRING_A, STRING_B][c.word(1) as usize];
        vec![array, words(e, &[handle])]
    })
    .run()
    .assert_same();
}

fn map_delete_inputs() -> Vec<Input> {
    vec![Input::Flag, Input::Of(&[0, 1, 3])]
}

fn map_delete_setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    world2(e);
    let keys = [e.mem.alloc(4), e.mem.alloc(4)];
    vec![pointer_map(e, 2, &keys, c.word(0) as u8), c.word(1)]
}

#[test]
fn stream_loader_map_delete() {
    Diff::new(entry!(
        0x00a6_6030,
        stream::loader_map_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
    ))
    .with(stream_diff)
    .inputs(&map_delete_inputs())
    .setup(map_delete_setup)
    .run()
    .assert_same();
}

#[test]
fn stream_name_map_delete() {
    Diff::new(entry!(
        0x00a6_6050,
        stream::name_map_delete(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
    ))
    .with(stream_diff)
    .inputs(&map_delete_inputs())
    .setup(map_delete_setup)
    .run()
    .assert_same();
}

fn allocation_doubles(e: &mut Engine) {
    e.register(MEMSET, |e, a| {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        a[0].into_ret()
    });
}

#[test]
fn stream_create_registries() {
    Diff::new(entry!(0x00a6_60a0, stream::create_registries()))
        .with(stream_diff)
        .inputs(&[Input::Of(&[0, 0x14, 0x10])])
        .setup(|e, c| {
            world2(e);
            allocation_doubles(e);
            // The allocation of this size fails.
            let failing = c.word(0);
            e.register_double(MEMORY_MANAGER_ALLOCATE, move |e, a| {
                if a[1] == failing {
                    0u32.into_ret()
                } else {
                    e.mem.alloc(a[1]).into_ret()
                }
            });
            e.mem.set_u32(LOADERS, 0x77);
            e.mem.set_u32(POST_PROCESS_FUNCTIONS, 0x77);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn stream_construct() {
    Diff::new(entry!(
        0x00a6_6150,
        stream::construct(Ptr<stream::NiStream>) -> Ptr<stream::NiStream>
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 0x0b])])
    .setup(|e, c| {
        world2(e);
        allocation_doubles(e);
        e.map(0x011a_9000, 0x1000);
        e.mem.set_u32(NIF_MAX_VERSION, 0x1402_0007);
        e.mem.set_u32(NIF_MAX_USER_VERSION, c.word(0));
        let this = e.mem.alloc(0x5c4);
        e.mem.write(this, &[0xcc; 0x5c4]);
        vec![this]
    })
    .run()
    .assert_same();

    check_stream(|e| {
        allocation_doubles(e);
        e.map(0x011a_9000, 0x1000);
        let this = e.mem.alloc(0x5c4);
        e.register_double(ALLOCATE, move |e, a| {
            assert_eq!(a[0], 0x94);
            e.mem.set_u32(this + REGISTER_MAP + 4, 3);
            let block = e.mem.alloc(a[0]);
            e.mem.write(block, &[0xcc; 0x94]);
            block.into_ret()
        });
        assert_eq!(e.call(0x00a6_6150, &[this]).u32(), this);
        let buckets = e.mem.u32(this + REGISTER_MAP + 8);
        assert_eq!(e.mem.bytes(buckets, 12), [0; 12]);
        assert_eq!(e.mem.bytes(buckets + 12, 0x88), [0xcc; 0x88]);
    });
}

#[test]
fn stream_insert_object() {
    Diff::new(entry!(
        0x00a6_6370,
        stream::insert_object(Ptr<stream::NiStream>, u32)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        world2(e);
        array_doubles(e);
        game_object_doubles(e);
        let this = ni_stream(e, &[]);
        let a = game_object(e, 0, 0);
        large_array(e, this + TOP_OBJECTS, &[a], 1, 1);
        if c.word(1) != 0 {
            // Full: the next one makes the array grow.
            e.mem.set_u32(this + TOP_OBJECTS + 8, 1);
        }
        let object = match c.word(0) {
            0 => 0,
            1 => game_object(e, 0, 0),
            _ => a,
        };
        vec![this, object]
    })
    .run()
    .assert_same();
}

fn registration_doubles(e: &mut Engine) {
    e.register(MAP_GET_AT, |e, a| {
        let known = e.mem.u32(a[0] + 0x14);
        if known == a[1] {
            e.mem.set_u32(a[2], 0);
        }
        (known == a[1]).into_ret()
    });
    e.register(REGISTER_MAP_SET_AT, |e, a| {
        e.mem.set_u32(a[0] + 0x14, a[1]);
        e.mem.set_u32(a[0] + 0x10, a[2]);
        Ret::default()
    });
}

#[test]
fn stream_register_save_object() {
    Diff::new(entry!(
        0x00a6_63e0,
        stream::register_save_object(Ptr<stream::NiStream>, u32) -> bool
    ))
    .with(stream_diff)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        world2(e);
        array_doubles(e);
        game_object_doubles(e);
        registration_doubles(e);
        let this = ni_stream(e, &[]);
        let known = game_object(e, 0, 0);
        large_array(e, this + OBJECTS, &[known], 1, 1);
        e.mem.set_u32(this + REGISTER_MAP + 0x14, known);
        let object = if c.word(0) != 0 {
            known
        } else {
            game_object(e, 0, 0)
        };
        vec![this, object]
    })
    .run()
    .assert_same();

    for null in [false, true] {
        check_stream(|e| {
            array_doubles(e);
            registration_doubles(e);
            game_object_doubles(e);
            let this = ni_stream(e, &[]);
            let known = game_object(e, 0, 0);
            let object = if null { 0 } else { game_object(e, 0, 0) };
            let map = this + REGISTER_MAP;
            e.mem.set_u32(map + 0x14, known);
            let array = this + OBJECTS;
            large_array(e, array, &[known], 1, 1);
            e.mem.set_u32(array + 8, 1);
            let old = e.mem.u32(array + 4);
            // Releasing the original array balances the copy's reference on the retained object.
            e.register_double(OBJECT_ARRAY_FREE_STORAGE, move |e, a| {
                assert_eq!(a[0], old);
                assert_eq!(e.mem.u32(known + 4), 2);
                e.call(INTERLOCKED_DECREMENT, &[known + 4]);
                Ret::default()
            });
            assert!(e.call(0x00a6_63e0, &[this, object]).bool());
            assert_eq!(e.mem.u32(map + 0x14), object);
            assert_eq!(e.mem.u32(map + 0x10), 1);
            let base = e.mem.u32(array + 4);
            assert_ne!(base, old);
            assert_eq!(e.mem.u32(array + 8), 5);
            assert_eq!(e.mem.u32(array + 0xc), 2);
            assert_eq!(e.mem.u32(array + 0x10), if null { 1 } else { 2 });
            assert_eq!(e.mem.u32(base), known);
            assert_eq!(e.mem.u32(base + 4), object);
            assert_eq!(e.mem.u32(known + 4), 1);
            if !null {
                assert_eq!(e.mem.u32(object + 4), 2);
            }
        });
    }
}

#[test]
fn stream_register_fixed_string() {
    Diff::new(entry!(
        0x00a6_6480,
        stream::register_fixed_string(Ptr<stream::NiStream>, Ptr) -> bool
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world2(e);
        let this = ni_stream(e, &[]);
        fixed_array(e, this + FIXED_STRINGS, &[STRING_A, EMPTY], 1);
        let handle = [EMPTY, STRING_A, STRING_B][c.word(0) as usize];
        vec![this, words(e, &[handle])]
    })
    .run()
    .assert_same();

    for empty in [true, false] {
        check_stream(|e| {
            let this = ni_stream(e, &[]);
            let array = this + FIXED_STRINGS;
            if empty {
                fixed_array(e, array, &[EMPTY, EMPTY], 0);
            } else {
                fixed_array(e, array, &[STRING_A, STRING_B, EMPTY], 2);
            }
            let value = words(e, &[STRING_B]);
            assert!(e.call(0x00a6_6480, &[this, value]).bool());
            let size = if empty { 1 } else { 2 };
            assert_eq!(e.mem.u32(array + 0xc), size);
            assert_eq!(e.mem.u32(array + 0x10), size);
            assert_eq!(e.mem.u32(e.mem.u32(array + 4) + (size - 1) * 4), STRING_B);
            assert_eq!(e.mem.u32(STRING_B - 8), if empty { 6 } else { 5 });
        });
    }
}

#[test]
fn stream_load_object() {
    Diff::new(entry!(
        0x00a6_64e0,
        stream::load_object(Ptr<stream::NiStream>) -> bool
    ))
    .with(stream_diff)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        world2(e);
        array_doubles(e);
        game_object_doubles(e);
        class_table_doubles(e);
        let name = if c.word(0) != 0 { "NiNode" } else { "NiGone" };
        let this = loading_stream(e, &prefixed(name.len() as u32, name));
        let a = game_object(e, 0, 0);
        large_array(e, this + OBJECTS, &[a], 1, 1);
        if c.word(1) != 0 {
            e.mem.set_u32(this + OBJECTS + 8, 1);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

/// The name map the save builds on its stack: its virtual functions (hash, compare, fill) in the
/// game's table, and `GetAt` reading it.
fn name_map_doubles(e: &mut Engine) {
    e.register(HASH, |e, a| (a[1] % e.mem.u32(a[0] + 4)).into_ret());
    e.register(KEYS_EQUAL, |_, a| (a[1] == a[2]).into_ret());
    e.register(SET_VALUE, |e, a| {
        e.mem.set_u32(a[1] + 4, a[2]);
        e.mem.set_u16(a[1] + 8, a[3] as u16);
        Ret::default()
    });
    e.register(POOL_ALLOCATE_NODE, |e, _| e.mem.alloc(0xc).into_ret());
    e.mem.set_u32(NAME_MAP_VTABLE + 4, HASH);
    e.mem.set_u32(NAME_MAP_VTABLE + 8, KEYS_EQUAL);
    e.mem.set_u32(NAME_MAP_VTABLE + 0xc, SET_VALUE);
    e.register(SAVE_MAP_GET_AT, |e, a| {
        let buckets = e.mem.u32(a[0] + 4);
        let table = e.mem.u32(a[0] + 8);
        let mut node = e.mem.u32(table + 4 * (a[1] % buckets));
        while node != 0 {
            if e.mem.u32(node + 4) == a[1] {
                e.mem.set_u16(a[2], e.mem.u16(node + 8));
                return true.into_ret();
            }
            node = e.mem.u32(node);
        }
        false.into_ret()
    });
}

/// Objects of three classes (two of them sharing one), one a placeholder.
fn named_objects(e: &mut Engine) -> Vec<u32> {
    let node = text(e, "NiNode");
    let shape = text(e, "NiTriShape");
    let a = game_object(e, node, 0);
    let b = game_object(e, shape, 0);
    let d = game_object(e, node, 0);
    e.mem.set_u32(d + 0x14, 1);
    vec![a, b, d]
}

#[test]
fn stream_save_rtti() {
    Diff::new(entry!(
        0x00a6_65f0,
        stream::save_rtti(Ptr<stream::NiStream>)
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world2(e);
        game_object_doubles(e);
        name_map_doubles(e);
        let this = saving_stream(e, &[], &[]);
        let objects = named_objects(e);
        let size = c.word(0);
        large_array(e, this + OBJECTS, &objects, size, size);
        vec![this]
    })
    .run()
    .assert_same();

    check_stream(|e| {
        game_object_doubles(e);
        name_map_doubles(e);
        allocation_doubles(e);
        let this = saving_stream(e, &[], &[]);
        let objects = named_objects(e);
        large_array(e, this + OBJECTS, &objects, 2, 2);
        // On the first traversal hash, move the second class beyond the old bucket count.
        e.register(HASH, |e, a| {
            let map = a[0];
            let size = e.mem.u32(map + 4);
            if size == 37 && e.mem.u32(map + 0xc) == 2 {
                let old = e.mem.u32(map + 8);
                let table = e.mem.alloc(38 * 4);
                e.mem.set_u32(table, e.mem.u32(old));
                e.mem.set_u32(table + 37 * 4, e.mem.u32(old + 4));
                e.mem.zero(old, 37 * 4);
                e.mem.set_u32(map + 4, 38);
                e.mem.set_u32(map + 8, table);
            }
            let bucket: u32 = if c_string(e, a[1]) == b"NiNode" {
                0
            } else if size == 37 {
                1
            } else {
                37
            };
            bucket.into_ret()
        });
        e.call(0x00a6_65f0, &[this]);
        let output = e.mem.u32(this + OSTR);
        let expected = [
            class_table(&["NiNode", "NiTriShape"]),
            class_indices(&[0, 1]),
        ]
        .concat();
        let length = e.mem.u32(output + WRITTEN_LENGTH);
        assert_eq!(e.mem.bytes(e.mem.u32(output + WRITTEN), length), expected);
    });

    for change_during_name in [false, true] {
        check_stream(|e| {
            game_object_doubles(e);
            name_map_doubles(e);
            allocation_doubles(e);
            let this = saving_stream(e, &[], &[]);
            let objects = named_objects(e);
            large_array(e, this + OBJECTS, &objects, 2, 2);
            e.register_double(WRITE_FUNCTION, move |e, a| {
                match e.mem.u32(a[0] + WRITTEN_LENGTH) {
                    0 => {
                        assert_eq!(e.mem.u16(a[1]), 2);
                        e.mem.set_u32(CONFIG, a[1]);
                        if !change_during_name {
                            e.mem.set_u16(a[1], 1);
                        }
                    }
                    2 if change_during_name => e.mem.set_u16(e.mem.u32(CONFIG), 1),
                    _ => {}
                }
                binary_write(e, a)
            });
            e.call(0x00a6_65f0, &[this]);
            let output = e.mem.u32(this + OSTR);
            let mut expected = class_table(&["NiNode"]);
            if change_during_name {
                expected[0] = 2;
            }
            expected.extend(class_indices(&[0, 1]));
            let length = e.mem.u32(output + WRITTEN_LENGTH);
            assert_eq!(e.mem.bytes(e.mem.u32(output + WRITTEN), length), expected);
        });
    }
}

const REGISTER_OBJECTS: u32 = 0x0340_1500;
const SAVE_HEADER: u32 = 0x0340_1600;
const PRE_SAVE_SIZES: u32 = 0x0340_1700;
const SAVE_TOP_LEVEL_OBJECTS: u32 = 0x0340_1800;
const SAVE_SIZES: u32 = 0x0340_1900;

#[test]
fn stream_save_stream() {
    Diff::new(entry!(
        0x00a6_6850,
        stream::save_stream(Ptr<stream::NiStream>) -> bool
    ))
    .with(stream_diff)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world2(e);
        game_object_doubles(e);
        name_map_doubles(e);
        array_doubles(e);
        position_doubles(e);
        e.register(SIZES_ARRAY_SET_SIZE, resize_sizes);
        for addr in [REGISTER_OBJECTS, SAVE_HEADER, SAVE_TOP_LEVEL_OBJECTS] {
            e.register(addr, |e, a| {
                let n = e.mem.u32(CONFIG);
                e.mem.set_u32(CONFIG, n * 3 + (a[0] & 0xf) + 1);
                Ret::default()
            });
        }
        e.register(PRE_SAVE_SIZES, |_, _| 0x30u32.into_ret());
        e.register(SAVE_SIZES, |e, a| {
            e.mem.set_u32(CONFIG + 4, a[1]);
            true.into_ret()
        });
        let this = saving_stream(
            e,
            &[(0xc, GET_POSITION)],
            &[
                (0x38, SAVE_HEADER),
                (0x44, REGISTER_OBJECTS),
                (0x4c, SAVE_TOP_LEVEL_OBJECTS),
                (0x54, PRE_SAVE_SIZES),
                (0x58, SAVE_SIZES),
            ],
        );
        let objects = named_objects(e);
        let group = words(e, &[0]);
        e.mem.set_u32(objects[1] + 0x10, group);
        let size = c.word(0);
        large_array(e, this + OBJECTS, &objects, size, size);
        if size == 2 {
            let original = objects[0];
            let replacement = game_object(e, 0, 0);
            let base = e.mem.u32(this + OBJECTS + 4);
            let mut first = true;
            e.register_double(GET_POSITION, move |e, a| {
                if first {
                    e.mem.set_u32(base, replacement);
                    first = false;
                }
                e.mem.u32(a[0] + 4).wrapping_add(0x100).into_ret()
            });
            e.register_double(OBJECT_SAVE_BINARY, move |e, a| {
                assert_eq!(e.mem.u32(base), replacement);
                let index = e.mem.u32(this + OBJECT_SIZES + 0xc);
                assert_eq!(a[0], if index == 0 { original } else { objects[1] });
                save_binary(e, a)
            });
        }
        large_array(e, this + OBJECT_SIZES, &[], 0, 0);
        large_array(e, this + FIXED_STRINGS, &[STRING_A], 1, 1);
        groups_array(e, this + GROUPS, &[]);
        let map = pointer_map(e, 2, &[], 0);
        e.mem.write(this + REGISTER_MAP, &e.mem.bytes(map, 0x10));
        vec![this]
    })
    .run()
    .assert_same();
}
