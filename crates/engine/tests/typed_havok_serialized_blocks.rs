//! Differential tests for Havok serialization, class upgrades and block arithmetic.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::{serialized_blocks, HAVOK};

fn heap(e: &mut Engine) {
    let router = e.mem.alloc(32);
    let heap = e.mem.alloc(8);
    e.mem.set_u32(router + 16, heap);
    e.map(0x0126_8108, 4);
    e.register_double(0x00fd_f044, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    e.put_vtable(
        0x0300_0000,
        &[0, 0, 0x0300_0100, 0, 0x0300_0110, 0x0300_0120],
    );
    e.mem.set_u32(heap, 0x0300_0000);
    for addr in [
        0x0300_0100,
        0x0300_0110,
        0x00cb_1fe0,
        0x00e0_4d30,
        0x00cb_1a90,
        0x00a2_9680,
        0x00c9_05b0,
        0x00e0_9bd0,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(0x0300_0120, |_, a| Ret {
        eax: a[1],
        ..Ret::default()
    });
}
fn table(e: &mut Engine, offset: u32, mode: u32) -> Vec<u32> {
    heap(e);
    let this = e.mem.alloc(64);
    let data = e.mem.alloc(32);
    let out = e.mem.alloc(12);
    let slots = e.mem.alloc(32);
    e.mem.set_u32(out, slots);
    e.mem.set_u32(out + 8, if mode == 2 { 0 } else { 3 });
    e.mem.set_u32(data, if mode == 1 { u32::MAX } else { 47 });
    e.mem.set_u32(data + 4, 0x0063_6261);
    e.mem.set_u32(data + 8, 0x52);
    e.mem.set_u32(data + 12, 0x78);
    e.mem.set_u32(this + offset, data - 16);
    e.mem
        .set_u32(this + offset + 4, if mode == 0 { data - 16 } else { data });
    vec![this, 16, out]
}
fn tree(e: &mut Engine, table: bool, mode: u32) -> Vec<u32> {
    heap(e);
    let obj = e.mem.alloc(0x140);
    let root = if table { obj + 0x114 } else { obj };
    if table && mode != 0 {
        e.mem.set_u32(obj + 8, 0x1122);
        e.mem.set_u32(obj + 12, 0x3344);
    }
    for off in [0, 12] {
        let list = e.mem.alloc(8);
        let child = e.mem.alloc(0x200);
        e.mem.set_u32(list + 4, child);
        e.mem.set_u32(root + off, list);
        e.mem.set_u32(root + off + 4, if mode == 0 { 0 } else { 2 });
        e.mem
            .set_u32(root + off + 8, if mode == 2 { 0x8000_0002 } else { 2 });
    }
    vec![obj]
}
fn matrix(e: &mut Engine, mode: u32, arity: usize) -> Vec<u32> {
    let a = e.mem.alloc(192);
    let b = e.mem.alloc(192);
    let out = e.mem.alloc(192);
    for i in 0..48u32 {
        let diagonal = matches!(i, 0 | 5 | 10 | 36 | 41 | 46);
        let x = match mode {
            0 => {
                if diagonal {
                    1.0f32.to_bits()
                } else {
                    0
                }
            }
            1 => {
                if diagonal {
                    4.0f32.to_bits()
                } else {
                    0x3eaa_aaab
                }
            }
            2 => [0x7f80_0001, 0x7fc0_9876, 0xff80_0000, 0][(i % 4) as usize],
            _ => 0x3f00_0000 + i * 0x1234,
        };
        e.mem.set_u32(a + i * 4, x);
        e.mem.set_u32(b + i * 4, 0x3e80_0000 + i * 0x4321);
        e.mem.set_u32(out + i * 4, 0xa5a5_a5a5);
    }

    vec![if mode == 3 { a } else { out }, a, b][..arity].to_vec()
}

#[test]
fn read_padded_string() {
    Diff::new(entry!(0x00e0_2f30, serialized_blocks::read_padded_string(u32, Ptr) -> u32))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let mode = c.word(0);
            let data = e.mem.alloc(32);
            let cursor = e.mem.alloc(4);
            e.mem.set_u32(cursor, 4);
            for i in 0..mode {
                e.mem.set_u8(data + 4 + i, 65);
            }
            vec![data, cursor]
        })
        .run()
        .assert_same();
}

#[test]
fn collect_first_table() {
    Diff::new(entry!(
        0x00e0_2f60,
        serialized_blocks::collect_first_table(Ptr, u32, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        table(e, 0x24, mode)
    })
    .goes_by_address(&[0x00e0_30c0, 0x00e0_2f30, 0x00c8_5750, 0x00c9_0940])
    .run()
    .assert_same();
}

#[test]
fn collect_second_table() {
    Diff::new(entry!(
        0x00e0_3010,
        serialized_blocks::collect_second_table(Ptr, u32, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        table(e, 0x28, mode)
    })
    .goes_by_address(&[0x00e0_30c0, 0x00e0_2f30, 0x00c8_5750, 0x00c9_0940])
    .run()
    .assert_same();
}

#[test]
fn upgrade_member_flags() {
    Diff::new(entry!(
        0x00e0_4a80,
        serialized_blocks::upgrade_member_flags(Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        let p = e.mem.alloc(32);
        e.mem
            .set_u8(p + 12, [0x13, 0x14, 0x18, 0x1f][mode as usize]);
        e.mem.set_u8(p + 13, if mode == 1 { 2 } else { 0x18 });
        e.mem.set_u16(p + 16, 0x8138);
        vec![p]
    })
    .run()
    .assert_same();
}

#[test]
fn update_class_list() {
    Diff::new(entry!(
        0x00e0_4d90,
        serialized_blocks::update_class_list(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        heap(e);
        let list = e.mem.alloc(16);
        for i in 0..mode {
            e.mem.set_u32(list + 4 * i, i + 1);
        }
        vec![list, 17]
    })
    .goes_by_address(&[0x00c8_5750, 0x00e0_4d30, 0x00cb_1a90, 0x00a2_9680])
    .goes_by_address(&[0x00cb_1fe0])
    .run()
    .assert_same();
}

#[test]
fn release_tree() {
    Diff::new(entry!(0x00e0_5c20, serialized_blocks::release_tree(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let mode = c.word(0);
            tree(e, false, mode)
        })
        .goes_by_address(&[0x00c8_5750, 0x00e0_5c20])
        .run()
        .assert_same();
}

#[test]
fn sort_records() {
    Diff::new(entry!(
        0x00e0_ab60,
        serialized_blocks::sort_records(u32, i32, i32, u32)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        let p = e.mem.alloc(120);
        for i in 0..6 {
            e.mem.set_u32(p + i * 20, i);
            e.mem.set_u32(
                p + i * 20 + 8,
                [
                    0x4040_0000,
                    0,
                    0x3f80_0000,
                    0xc000_0000,
                    0x3f80_0000,
                    0x7fc0_1234,
                ][i as usize],
            );
        }
        vec![p, 0, [0, 2, 4, 5][mode as usize], 11]
    })
    .run()
    .assert_same();
}

#[test]
fn add_blocks() {
    Diff::new(entry!(0x00e2_9290, serialized_blocks::add_blocks(Ptr, Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let mode = c.word(0);
            matrix(e, mode, 2)
        })
        .run()
        .assert_same();
}

#[test]
fn subtract_blocks() {
    Diff::new(entry!(
        0x00e2_9380,
        serialized_blocks::subtract_blocks(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        matrix(e, mode, 2)
    })
    .run()
    .assert_same();
}

#[test]
fn multiply_blocks() {
    Diff::new(entry!(
        0x00e2_9470,
        serialized_blocks::multiply_blocks(Ptr, Ptr, Ptr)
    ))
    .family(&HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        matrix(e, mode, 3)
    })
    .run()
    .assert_same();
}

#[test]
fn transform_pair() {
    Diff::new(entry!(
        0x00e2_9510,
        serialized_blocks::transform_pair(Ptr, Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        matrix(e, mode, 3)
    })
    .run()
    .assert_same();
}

#[test]
fn invert_blocks() {
    Diff::new(entry!(
        0x00e2_9620,
        serialized_blocks::invert_blocks(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        matrix(e, mode, 2)
    })
    .run()
    .assert_same();
}

#[test]
fn current_time() {
    Diff::new(entry!(0x00e2_9910, serialized_blocks::current_time() -> u64))
        .family(&HAVOK)
        .family(&engine_typed::crt::CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            const EPOCH: u64 = 116_444_736_000_000_000;
            let ticks = match c.word(0) {
                0 => EPOCH - 1,
                1 => EPOCH,
                2 => EPOCH + 19_999_999,
                _ => EPOCH + (1u64 << 32) * 10_000_000,
            };
            e.map(0x00fd_f000, 0x1000);
            e.mem.set_u32(0x00fd_f184, 0x0300_0140);
            e.register_double(0x0300_0140, move |e, a| {
                e.mem.set_u64(a[0], ticks);
                Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
}
