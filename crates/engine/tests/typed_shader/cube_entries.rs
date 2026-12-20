const SLOT_COUNT: u32 = 0x011b_f558;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const ALLOCATE: u32 = 0x00aa_13e0;

const ATTACH_PROPERTY: u32 = 0x0043_9410;

const MEMBER_CONSTRUCTOR_00B600E0: u32 = 0x00b6_00e0;

const GEOMETRY_CONSTRUCTOR_00C1A480: u32 = 0x00c1_a480;

const GEOMETRY_CONSTRUCTOR_00C1A660: u32 = 0x00c1_a660;

const PROPERTY_CONSTRUCTOR_00B60CB0: u32 = 0x00b6_0cb0;

const ADDITIONAL_DATA_CONSTRUCTOR: u32 = 0x00ba_63e0;

const SET_DATA_BLOCK_COUNT: u32 = 0x00a7_2ca0;

const SET_DATA_BLOCK: u32 = 0x00a7_2bb0;

const SET_DATA_STREAM: u32 = 0x00a7_26a0;

const SET_ADDITIONAL_DATA_00A67260: u32 = 0x00a6_7260;

const PREPARE_OBJECT: u32 = 0x00b5_7e30;

const MULTI_BOUND_NODE_CONSTRUCTOR: u32 = 0x00c4_6970;

const MULTI_BOUND_CONSTRUCTOR: u32 = 0x00c3_5e00;

const MULTI_BOUND_AABB_CONSTRUCTOR: u32 = 0x00c3_7ec0;

const RENDERER_LEVEL_011F91C0: u32 = 0x011f_91c0;

const RENDERER_FLAG_011F941E: u32 = 0x011f_941e;

const CUBE_MAP_CAMERA_00BD77C0: u32 = 0x00bd_77c0;

const CUBE_MAP_CAMERA_00BD7BB0: u32 = 0x00bd_7bb0;
use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{cube_entries, SHADER};

const MEMSET: u32 = 0x00ec_61c0;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const MEMCPY: u32 = 0x00ec_44d0;

const SQRT: u32 = 0x00ec_6040;

const ENTRIES_IN_USE: u32 = 0x011f_9ef8;

const EMPTY_ENTRY_Z: u32 = 0x0104_eb20;

const BOUND_START: u32 = 0x010b_c3ec;

const HALF: u32 = 0x0101_1588;

const GEOMETRY_RTTI_012024C0: u32 = 0x0120_24c0;

const LOOKUP_00653290: u32 = 0x0065_3290;

const Z: f32 = -10.0;

fn engine(e: &mut Engine) {
    for page in [0x0101_1000, 0x0104_e000, 0x010b_c000, 0x011f_9000] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(EMPTY_ENTRY_Z, Z);
    e.mem.set_f32(BOUND_START, 5.0e9);
    e.mem.set_f64(HALF, 0.5);
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        Ret::default()
    });
    e.register(MEMCPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
    e.register(SQRT, |_, a| f64::take(a, &mut 0).sqrt().into_ret());
    e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
}

fn object(e: &mut Engine, capacity: u16) -> u32 {
    let this = e.mem.alloc(0x48);
    e.mem.set_u16(this + 0x10, capacity);
    let entries = e.mem.alloc(u32::from(capacity) * 16 + 16);
    let words = e.mem.alloc(u32::from(capacity) * 4 + 4);
    e.mem.set_u32(this + 0x14, entries);
    e.mem.set_u32(this + 0x18, words);
    this
}

struct Bound {
    e: Engine,
    this: u32,
    object: u32,
    target: u32,
}

const BOUND_SLOT: u32 = 0x0000_60fc;

const COUNT_SLOT: u32 = 0x0000_6100;

const RTTI_SLOT: u32 = 0x0000_6008;

const CENTER_SLOT: u32 = 0x0000_60b8;

fn bound(e: &mut Engine, rtti_chain: &[u32]) -> u32 {
    engine(e);
    let this = object(e, 4);
    let entries = e.mem.u32(this + 0x14);
    let points = [[1.0f32, -2.0, 3.0], [5.0, 2.0, -1.0]];
    for (i, p) in points.iter().enumerate() {
        for (j, v) in p.iter().enumerate() {
            e.mem.set_f32(entries + 16 * i as u32 + 4 * j as u32, *v);
        }
    }
    e.mem.set_u16(this + 0x12, 2);
    let source = e.mem.alloc(0x40);
    e.mem.set_f32(source + 0x28, 0.5);
    e.mem.set_u32(this + 8, source);
    let vtable = e.mem.alloc(0x104);
    e.mem.set_u32(vtable + 8, RTTI_SLOT);
    e.mem.set_u32(vtable + 0xfc, BOUND_SLOT);
    e.mem.set_u32(vtable + 0x100, COUNT_SLOT);
    e.mem.set_u32(vtable + 0xb8, CENTER_SLOT);
    let geometry = e.mem.alloc(8);
    e.mem.set_u32(geometry, vtable);
    e.mem.set_u32(this, geometry);

    let mut next = 0u32;
    for &name in rtti_chain.iter().rev() {
        let record = if name == GEOMETRY_RTTI_012024C0 {
            e.map(0x0120_2000, 0x1000);
            name
        } else {
            e.mem.alloc(8)
        };
        e.mem.set_u32(record + 4, next);
        next = record;
    }
    let first = next;
    e.register_double(RTTI_SLOT, move |_, _| first.into_ret());
    e.register(BOUND_SLOT, |_, _| Ret::default());
    e.register(COUNT_SLOT, |_, _| Ret::default());
    e.register(CENTER_SLOT, |e, a| {
        let x = e.mem.f32(a[1]);
        e.mem.set_f32(a[1], x + 1.0);
        Ret::default()
    });
    let node = e.mem.alloc(0xb0);
    let multi_bound = e.mem.alloc(0x10);
    let object = e.mem.alloc(0x24);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(multi_bound + 0xc, object);
    e.mem.set_u32(node + 0xac, multi_bound);
    e.mem.set_u32(this + 4, node);

    this
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::multibound::MULTIBOUND)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
}
#[test]
fn append() {
    Diff::new(entry!(0x00bd_8550, cube_entries::append(Ptr, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = object(e, 2);
            let source = e.mem.alloc(16);
            for (i, v) in [1u32, 2, 3, 4].iter().enumerate() {
                e.mem.set_u32(source + 4 * i as u32, *v);
            }
            [this, source, 0x77].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_8550, cube_entries::append(Ptr, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = object(e, 2);
            let source = e.mem.alloc(16);
            for (i, v) in [1u32, 2, 3, 4].iter().enumerate() {
                e.mem.set_u32(source + 4 * i as u32, *v);
            }
            [this, source, 0x88].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_8550, cube_entries::append(Ptr, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = object(e, 2);
            let source = e.mem.alloc(16);
            for (i, v) in [1u32, 2, 3, 4].iter().enumerate() {
                e.mem.set_u32(source + 4 * i as u32, *v);
            }

            e.mem.set_u16(this + 0x10, 0x0102);
            e.mem.set_u16(this + 0x12, 0x0102);
            [this, source, 0x99].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_8550, cube_entries::append(Ptr, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = object(e, 2);
            let source = e.mem.alloc(16);
            for (i, v) in [1u32, 2, 3, 4].iter().enumerate() {
                e.mem.set_u32(source + 4 * i as u32, *v);
            }

            e.mem.set_u16(this + 0x10, 0x0102);
            e.mem.set_u16(this + 0x12, 0);
            [this, 0, 0x99].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn remove() {
    Diff::new(entry!(0x00bd_85b0, cube_entries::remove(Ptr, u32) -> u16))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = object(e, 4);
            let entries = e.mem.u32(this + 0x14);
            let words = e.mem.u32(this + 0x18);
            for i in 0..3u32 {
                for j in 0..4u32 {
                    e.mem.set_u32(entries + i * 16 + j * 4, 0x100 * (i + 1) + j);
                }
                e.mem.set_u32(words + i * 4, 0x10 + i);
            }
            e.mem.set_u16(this + 0x12, 3);
            e.mem.set_u32(ENTRIES_IN_USE, 9);
            [this, 0x0001_0000].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_85b0, cube_entries::remove(Ptr, u32) -> u16))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = object(e, 4);
            let entries = e.mem.u32(this + 0x14);
            let words = e.mem.u32(this + 0x18);
            for i in 0..3u32 {
                for j in 0..4u32 {
                    e.mem.set_u32(entries + i * 16 + j * 4, 0x100 * (i + 1) + j);
                }
                e.mem.set_u32(words + i * 4, 0x10 + i);
            }
            e.mem.set_u16(this + 0x12, 3);
            e.mem.set_u32(ENTRIES_IN_USE, 9);
            [this, 1].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn remove_word() {
    Diff::new(entry!(0x00bd_8670, cube_entries::remove_word(Ptr, u32) -> u16))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = object(e, 4);
            let words = e.mem.u32(this + 0x18);
            for (i, w) in [5u32, 6, 5, 5].iter().enumerate() {
                e.mem.set_u32(words + 4 * i as u32, *w);
            }
            e.mem.set_u16(this + 0x12, 4);
            e.mem.set_u32(ENTRIES_IN_USE, 4);
            [this, 5].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_8670, cube_entries::remove_word(Ptr, u32) -> u16))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = object(e, 4);
            let words = e.mem.u32(this + 0x18);
            for (i, w) in [5u32, 6, 5, 5].iter().enumerate() {
                e.mem.set_u32(words + 4 * i as u32, *w);
            }
            e.mem.set_u16(this + 0x12, 4);
            e.mem.set_u32(ENTRIES_IN_USE, 4);
            let this = object(e, 4);
            [this, 5].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_settings() {
    Diff::new(entry!(0x00bd_86a0, cube_entries::set_settings(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = object(e, 1);
            let property = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0xc, property);
            e.mem.set_u32(property + 0x24, 0x800 | 0x1000);
            e.mem.set_u32(property + 0x38, 7);
            let settings = e.mem.alloc(0x20);
            e.mem.set_u8(settings + 0x1c, 1);
            e.mem.set_u8(settings + 0x1d, 1);
            e.mem.set_u8(settings + 0x1e, 0);
            e.mem.set_u32(settings, 0xabcd);
            [this, settings].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_86a0, cube_entries::set_settings(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = object(e, 1);
            let property = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0xc, property);
            e.mem.set_u32(property + 0x24, 0x800 | 0x1000);
            let settings = e.mem.alloc(0x20);
            e.mem.set_u8(settings + 0x1c, 1);
            e.mem.set_u8(settings + 0x1d, 1);
            e.mem.set_u8(settings + 0x1e, 0);
            e.mem.set_u32(settings, 0xabcd);
            e.mem.set_u32(property + 0x38, 9);
            [this, 0].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update_bound() {
    for count in [0u16, 2, 0x8000, 0xffff] {
        Diff::new(entry!(0x00bd_8750, cube_entries::update_bound(Ptr)))
            .with(check)
            .setup(move |e, _| {
                let this = bound(e, &[0x1]);
                e.mem.set_u16(this + 0x12, count);
                e.register(LOOKUP_00653290, |_, a| a[0].into_ret());
                e.register_double(COUNT_SLOT, move |_, a| {
                    assert_eq!(a[1], u32::from(count));
                    Ret::default()
                });
                [this].to_vec()
            })
            .run()
            .assert_same();
    }
    Diff::new(entry!(0x00bd_8750, cube_entries::update_bound(Ptr)))
        .with(check)
        .setup(|e, _| {
            let this = bound(e, &[0x1, GEOMETRY_RTTI_012024C0]);
            [this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_8750, cube_entries::update_bound(Ptr)))
        .with(check)
        .setup(|e, _| {
            let this = bound(e, &[0x1]);
            e.register(LOOKUP_00653290, |_, _| 0u32.into_ret());
            [this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_8750, cube_entries::update_bound(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = object(e, 2);
            let entries = e.mem.u32(this + 0x14);
            e.mem.set_u32(entries, 0x7fc0_0000);
            e.mem.set_u16(this + 0x12, 1);
            [this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn clear() {
    Diff::new(entry!(0x00bd_8a70, cube_entries::clear(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = object(e, 3);
            let entries = e.mem.u32(this + 0x14);
            e.mem.set_u32(entries + 4, 0x55);
            let words = e.mem.u32(this + 0x18);
            e.mem.set_u32(words + 8, 0x66);
            e.mem.set_u16(this + 0x12, 2);
            e.mem.set_u32(ENTRIES_IN_USE, 5);
            [this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00bd_8f90, cube_entries::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = object(e, 1);

            let detach = 0x0000_70e8u32;
            let delete = 0x0000_7004u32;
            e.register(detach, |_, _| Ret::default());
            e.register(delete, |_, _| Ret::default());
            let vtable = e.mem.alloc(0xec);
            e.mem.set_u32(vtable + 0xe8, detach);
            e.mem.set_u32(vtable + 4, delete);
            let mut objects = vec![];
            for offset in [0u32, 4, 8, 0xc] {
                let object = e.mem.alloc(0x20);
                e.mem.set_u32(object, vtable);
                e.mem.set_u32(object + 4, 1);
                e.mem.set_u32(this + offset, object);
                objects.push(object);
            }
            let parent = e.mem.alloc(8);
            e.mem.set_u32(parent, vtable);
            e.mem.set_u32(objects[1] + 0x18, parent);
            [this].to_vec()
        })
        .run()
        .assert_same();
}

fn constructor_engine(e: &mut Engine) {
    engine(e);
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1].max(4)).into_ret());
    e.register(ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    for address in [
        GEOMETRY_CONSTRUCTOR_00C1A480,
        GEOMETRY_CONSTRUCTOR_00C1A660,
        PROPERTY_CONSTRUCTOR_00B60CB0,
        ADDITIONAL_DATA_CONSTRUCTOR,
        MULTI_BOUND_NODE_CONSTRUCTOR,
        MULTI_BOUND_CONSTRUCTOR,
        MULTI_BOUND_AABB_CONSTRUCTOR,
    ] {
        e.register(address, |_, a| a[0].into_ret());
    }
    for address in [
        MEMBER_CONSTRUCTOR_00B600E0,
        ATTACH_PROPERTY,
        SET_DATA_BLOCK_COUNT,
        SET_DATA_BLOCK,
        SET_DATA_STREAM,
        SET_ADDITIONAL_DATA_00A67260,
        PREPARE_OBJECT,
        0x0000_70dc,
    ] {
        e.register(address, |_, _| Ret::default());
    }
}

#[test]
fn construct() {
    for (byte30, level, flag, fail_aabb) in
        [(1u8, 2i32, 1u8, false), (0, 1, 0, false), (0, 2, 0, true)]
    {
        Diff::new(entry!(0x00bd_8ae0, cube_entries::construct(Ptr,u32,u32,u32,u8) ->Ptr))
            .with(check)
            .setup(move |e, _| {
                constructor_engine(e);
                e.mem.set_i32(RENDERER_LEVEL_011F91C0, level);
                e.mem.set_u8(RENDERER_FLAG_011F941E, 1);
                let source = e.mem.alloc(0x34);
                e.mem.set_u16(source + 0x2c, 3);
                e.mem.set_u32(source + 8, 0x808);
                e.mem.set_u32(source + 0xc, 0xc0c);
                e.mem.set_u32(source + 0x10, 2);
                e.mem.set_u32(source + 0x18, 0x1818);
                e.mem.set_u32(source + 0x1c, 0x1c1c);
                e.mem.set_u8(source + 0x30, byte30);
                e.mem.set_u8(source + 0x31, 1);
                let texture = e.mem.alloc(8);
                e.mem.set_u32(source + 0x14, texture);
                let this = e.mem.alloc(0x48);

                e.register_double(ALLOCATE, move |e, a| {
                    if fail_aabb && a[0] == 0x24 {
                        return 0u32.into_ret();
                    }
                    let block = e.mem.alloc(a[0]);
                    if a[0] == 0xb4 {
                        let vtable = e.mem.alloc(0xe0);
                        e.mem.set_u32(vtable + 0xdc, 0x0000_70dc);
                        e.mem.set_u32(block, vtable);
                    }
                    block.into_ret()
                });
                vec![this, source, 0x3c3c, 0x4040, u32::from(flag)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn click() {
    for kind in [0u32, 3, 1, 7] {
        Diff::new(entry!(0x00bd_84b0, cube_entries::click(Ptr, u32)))
            .with(check)
            .setup(move |e, _| {
                const DELETE: u32 = 0x03f3_0000;

                for address in [CUBE_MAP_CAMERA_00BD77C0, CUBE_MAP_CAMERA_00BD7BB0, DELETE] {
                    e.register(address, |_, _| Ret::default());
                }
                e.register(INTERLOCKED_DECREMENT, |e, a| {
                    let count = e.mem.u32(a[0]) - 1;
                    e.mem.set_u32(a[0], count);
                    count.into_ret()
                });
                let vtable = e.mem.alloc(8);
                e.mem.set_u32(vtable + 4, DELETE);
                let this = e.mem.alloc(0x170);

                for offset in [0x130u32, 0x118, 0x120, 0x12c] {
                    let texture = e.mem.alloc(8);
                    e.mem.set_u32(texture, vtable);

                    e.mem
                        .set_u32(texture + 4, if offset == 0x130 { 2 } else { 1 });
                    e.mem.set_u32(this + offset, texture);
                }
                e.mem.set_u32(this + 0x114, kind);
                vec![this, 0x55]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn construct_word() {
    for count in [5u32, 0x4000_0001] {
        Diff::new(entry!(0x00bd_9120, cube_entries::construct_word(Ptr) ->Ptr))
            .with(check)
            .setup(move |e, _| {
                e.map(0x011b_f000, 0x1000);
                e.mem.set_u32(SLOT_COUNT, count);
                e.register(MEMORY_ALLOCATE, |_, a| {
                    0x0070_0000u32.wrapping_add(a[1]).into_ret()
                });
                vec![e.mem.alloc(4)]
            })
            .run()
            .assert_same();
    }
}
