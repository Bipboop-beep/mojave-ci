//! Differential tests for `NiD3DShaderConstantMap` and `NiShaderConstantMapEntry`
//! (`gamebryo-050`, 43 functions).

use super::ROUNDING_BY_THREAD;
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{constant_map, SHADER};

const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const REF_OBJECT_COUNT: u32 = 0x011f_4400;

const ENTRY_KEY_SHIFT: u32 = 0x0110_1294;
const OBJECT_FLAGS_TABLE: u32 = 0x011f_5f7c;
const OBJECT_KIND_TABLE: u32 = 0x011f_5f90;
const PREDEFINED_TYPE_TABLE: u32 = 0x011f_5fb4;
const CONSTANT_TYPE_TABLE: u32 = 0x011f_5fc4;
const AMBIENT_VECTOR: u32 = 0x011f_4998;
const ORIGIN_POINT: u32 = 0x011f_426c;
const WORLD_ORIGIN: u32 = 0x011f_474c;
const TWO_TO_32: u32 = 0x0109_9378;
const FAR_SCALE_DOUBLE: u32 = 0x010e_f4e0;
const PI_DOUBLE: u32 = 0x0101_ff40;
const HALF_TURN_DOUBLE: u32 = 0x0104_ed58;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const TWO_FLOAT: u32 = 0x0101_62c0;
const THREE_FLOAT: u32 = 0x0101_7718;

const FIRST_MATRIX_SCRATCH: u32 = 0x0126_f820;
const SECOND_MATRIX_SCRATCH: u32 = 0x0126_f860;
const FIRST_VECTOR_SCRATCH: u32 = 0x0126_f8a0;
const SECOND_VECTOR_SCRATCH: u32 = 0x0126_f8b0;
const NULL_ELEMENT_GUARD: u32 = 0x0126_f914;

const FS_CONSTRUCT: u32 = 0x0043_8170;
const FS_DESTRUCT: u32 = 0x0043_81b0;
const POINT_SCALE: u32 = 0x0043_9180;
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
const IS_KIND_OF: u32 = 0x0043_b300;
const MATRIX_MUL_NI: u32 = 0x0043_f8d0;
const IS_EXACTLY: u32 = 0x0045_bad0;
const MATRIX_TRANSPOSE_NI: u32 = 0x0047_68c0;
const NORMALIZE: u32 = 0x004a_0c10;
const ROTATE: u32 = 0x004b_4500;
const INVERT_NON_UNIFORM: u32 = 0x004b_4880;
const POINT3_DOT: u32 = 0x004b_6190;
const TRANSFORM_POINT: u32 = 0x0052_4c40;
const COMPOSE: u32 = 0x0062_c250;
const SCALE_POINT: u32 = 0x0063_3b40;
const SCENE_CAST: u32 = 0x0065_3290;
const SHADER_MAP_AT: u32 = 0x00a4_63e0;
const MAKE_FIXED_STRING: u32 = 0x00a5_b690;
const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
const BSPLINE_NAME: u32 = 0x00a6_2660;
const LOOKUP_PREDEF_TYPE: u32 = 0x00a9_bbf0;
const LOOKUP_OBJ_TYPE: u32 = 0x00a9_bcd0;
const LOOKUP_PREDEF: u32 = 0x00a9_bfd0;
const LOOKUP_PREDEF_BY_KEY: u32 = 0x00a9_c0a0;
const LOOKUP_OBJ: u32 = 0x00a9_c0e0;
const GET_DYNAMIC_EFFECT: u32 = 0x00a9_c130;
const REPORT_ERROR: u32 = 0x00aa_0020;
const REGISTER_GLOBAL: u32 = 0x00aa_0400;
const RELEASE_GLOBAL: u32 = 0x00aa_04e0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_STRICMP: u32 = 0x00aa_1360;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const UPDATE_MATRIX: u32 = 0x00bc_5c20;
const MEMCPY: u32 = 0x00ec_44d0;
const MEMSET: u32 = 0x00ec_61c0;
const CI_COS: u32 = 0x00ec_9f70;
const CI_SIN: u32 = 0x00ec_a0a0;
const CI_TAN: u32 = 0x00ec_a5d0;
const MATRIX_TRANSPOSE: u32 = 0x00ee_6dd4;
const MATRIX_INVERSE: u32 = 0x00ee_6dda;
const MATRIX_MULTIPLY: u32 = 0x00ee_6de0;
const VEC4_TRANSFORM: u32 = 0x00ee_6e34;

const VTABLE: u32 = 0x00fd_b000;
const ENTRY_VTABLE: u32 = 0x010e_f4d8;

fn slot_addr(offset: u32) -> u32 {
    0x00ff_7000 + offset
}

fn setup_world(e: &mut Engine) -> u32 {
    for (base, len) in [
        (0x0101_2000u32, 0x6000u32),
        (0x0101_f000, 0x1000),
        (0x0104_e000, 0x1000),
        (0x0109_9000, 0x3000),
        (0x010e_f000, 0x1000),
        (0x0110_1000, 0x1000),
        (0x011b_f000, 0x1000),
        (0x011f_4000, 0x3000),
        (0x0126_f000, 0x1000),
    ] {
        e.map(base, len);
    }

    let empty = e.mem.alloc(0x10) + 8;
    e.mem.set_u32(EMPTY_FIXED_STRING, empty);
    e.mem.set_u32(REF_OBJECT_COUNT, 10);
    e.mem.set_u32(NULL_ELEMENT_GUARD, 1);
    e.mem.set_u32(ENTRY_KEY_SHIFT, 16);
    e.mem.set_f32(TWO_TO_32, 4_294_967_296.0);
    e.mem.set_u64(FAR_SCALE_DOUBLE, (-1_048_576.0f64).to_bits());
    e.mem.set_u64(PI_DOUBLE, 0x4009_21fb_6000_0000);
    e.mem.set_u64(HALF_TURN_DOUBLE, 180.0f64.to_bits());
    e.mem.set_f32(MINUS_ONE_FLOAT, -1.0);
    e.mem.set_f32(TWO_FLOAT, 2.0);
    e.mem.set_f32(THREE_FLOAT, 3.0);
    for i in 0..3u32 {
        e.mem.set_f32(
            AMBIENT_VECTOR + i * 4,
            0.25 + f32::from(u8::try_from(i).unwrap()),
        );
        e.mem.set_f32(ORIGIN_POINT + i * 4, 0.5);
        e.mem.set_f32(WORLD_ORIGIN + i * 4, 0.25);
    }
    for i in 0..16u32 {
        e.mem.set_u32(CONSTANT_TYPE_TABLE + i * 4, i);
        e.mem
            .set_u8(PREDEFINED_TYPE_TABLE + i, u8::try_from(i).unwrap());
        e.mem.set_u32(OBJECT_KIND_TABLE + i * 4, i + 1);
        e.mem
            .set_u16(OBJECT_FLAGS_TABLE + i * 2, u16::try_from(i << 8).unwrap());
    }

    let slots: Vec<u32> = (0..0x30).map(|i| slot_addr(i * 4)).collect();
    e.put_vtable(VTABLE, &slots);
    e.put_vtable(ENTRY_VTABLE, &slots);
    for i in 0..0x30u32 {
        e.register(slot_addr(i * 4), |_, _| 0u32.into_ret());
    }
    e.register(slot_addr(0x74), |_, _| 1u32.into_ret());

    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        n.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        n.into_ret()
    });
    e.register(MAKE_FIXED_STRING, |e, a| {
        let block = e.mem.alloc(0x18);
        e.mem.set_u32(block, 1);
        e.mem.set_u32(block + 8, a[0]);
        (block + 8).into_ret()
    });
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1].max(4)).into_ret());
    e.register(VECTOR_CONSTRUCT, |_, _| Ret::default());
    e.register(0x00ec_5fce, |_, _| Ret::default());
    e.register(0x00aa_4060, |_, _| Ret::default());
    e.register(MEMCPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        a[0].into_ret()
    });
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1].to_le_bytes()[0]);
        }
        a[0].into_ret()
    });
    e.register(NI_STRICMP, |e, a| {
        u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])).into_ret()
    });
    e.register(REGISTER_GLOBAL, |_, _| 1u32.into_ret());
    e.register(RELEASE_GLOBAL, |_, _| 1u32.into_ret());
    e.register(REPORT_ERROR, |_, _| 0u32.into_ret());

    for addr in [
        MATRIX_INVERSE,
        MATRIX_TRANSPOSE,
        MATRIX_MULTIPLY,
        VEC4_TRANSFORM,
    ] {
        e.register(addr, |_, a| a[0].into_ret());
    }
    e.register(CI_SIN, |_, _| Ret {
        st0: 0.5,
        ..Ret::default()
    });
    e.register(CI_COS, |_, _| Ret {
        st0: 0.75,
        ..Ret::default()
    });
    e.register(CI_TAN, |_, _| Ret {
        st0: -0.25,
        ..Ret::default()
    });
    empty
}

fn make_handle(e: &mut Engine, tag: u32, count: u32) -> u32 {
    let block = e.mem.alloc(0x10);
    e.mem.set_u32(block, count);
    e.mem.set_u32(block + 8, tag);
    block + 8
}

fn make_entry(e: &mut Engine, empty: u32, flags: u32, extra: u32) -> u32 {
    let ent = e.mem.alloc(0x38);
    e.mem.set_u32(ent, VTABLE);
    e.mem.set_u32(ent + 4, 2);
    e.mem.set_u8(ent + 8, 1);
    e.mem.set_u32(ent + 0x0c, empty);
    e.mem.set_u32(ent + 0x14, flags);
    e.mem.set_u32(ent + 0x18, extra);
    e.mem.set_u32(ent + 0x24, empty);
    ent
}

fn fill_array(e: &mut Engine, at: u32, items: &[u32], max: u16) {
    let header = e.mem.alloc(4 + u32::from(max).max(1) * 4);
    e.mem.set_u32(header, u32::from(max));
    let buf = header + 4;
    for (i, item) in (0u32..).zip(items.iter().copied()) {
        e.mem.set_u32(buf + i * 4, item);
    }
    e.mem.set_u32(at + 4, buf);
    e.mem.set_u16(at + 8, max);
    e.mem
        .set_u16(at + 0x0a, u16::try_from(items.len()).unwrap());
    let used = u16::try_from(items.iter().filter(|x| **x != 0).count()).unwrap();
    e.mem.set_u16(at + 0x0c, used);
    e.mem.set_u16(at + 0x0e, 2);
}

fn make_map(e: &mut Engine, entries: &[u32], defined: &[u32]) -> u32 {
    let map = e.mem.alloc(0x44);
    e.mem.set_u32(map, VTABLE);
    fill_array(e, map + 0x0c, entries, 8);
    fill_array(e, map + 0x1c, defined, 8);
    map
}

fn alloc_floats(e: &mut Engine, values: &[f32]) -> u32 {
    let ptr = e.mem.alloc(u32::try_from(values.len()).unwrap() * 4);
    for (i, v) in (0u32..).zip(values.iter().copied()) {
        e.mem.set_f32(ptr + i * 4, v);
    }
    ptr
}

#[test]
fn entry_lifecycle_setters_and_renderer() {
    Diff::new(entry!(
        0x00a9_beb0,
        constant_map::base_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_SIZED_DELETE])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        vec![e.mem.alloc(0x0c), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_1b00,
        constant_map::copy_matrix_floats(Ptr, Ptr)
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_world(e);
        let src = e.mem.alloc(0x40);
        for i in 0..16u32 {
            let bits = if i == 3 { 0x7f80_0001 } else { 0x3f80_0000 + i };
            e.mem.set_u32(src + i * 4, bits);
        }
        let dst = e.mem.alloc(0x40);
        vec![dst, src]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_1b60,
        constant_map::scm_extra_data_get_next_entry(Ptr, u32, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let scm = e.mem.alloc(0x30);
        let pairs = e.mem.alloc(0x10);
        e.mem.set_u32(pairs, (2 << 16) | 5);
        e.mem.set_u32(pairs + 4, 0xaa55);
        e.mem.set_u32(scm + 0x24 + 4, pairs);
        let reg = if c.word(0) != 0 { 5 } else { 6 };
        vec![scm, reg, 2, 1, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_1ba0,
        constant_map::entry_construct(Ptr) -> Ptr
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_world(e);
        let ent = e.mem.alloc(0x38);
        e.mem.write(ent, &[0xaa; 0x38]);
        vec![ent]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e8_1c00, constant_map::entry_destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[NI_FREE])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let empty = setup_world(e);
            let ent = make_entry(e, empty, 0, 0);
            let var = make_handle(e, 1, 2);
            e.mem.set_u32(ent + 0x24, var);
            e.mem.set_u32(ent + 0x30, 0x00f1_0000);
            e.mem.set_u8(ent + 0x34, c.word(0).to_le_bytes()[0]);
            vec![ent]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_3630,
        constant_map::entry_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_FREE, NI_SIZED_DELETE])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let empty = setup_world(e);
        vec![make_entry(e, empty, 0, 0), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_1c60,
        constant_map::entry_set_variable_name(Ptr, Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let empty = setup_world(e);
        let ent = make_entry(e, empty, 0, 0);
        let name_slot = e.mem.alloc(4);
        let h = if c.word(0) != 0 {
            make_handle(e, 7, 2)
        } else {
            empty
        };
        e.mem.set_u32(name_slot, h);
        vec![ent, name_slot]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_1ca0,
        constant_map::entry_set_data(Ptr, u32, u32, u32, u8)
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_FREE, NI_ALLOC, MEMCPY])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let empty = setup_world(e);
        let ent = make_entry(e, empty, 0, 0);
        let src = alloc_floats(e, &[1.0, 2.0]);
        vec![ent, 8, 4, src, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e8_1d00, constant_map::set_renderer(Ptr, Ptr)))
        .family(&SHADER)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_world(e);
            let map = make_map(e, &[], &[]);
            let old_dev = e.mem.alloc(8);
            e.mem.set_u32(old_dev, VTABLE);
            e.mem.set_u32(map + 0x38, old_dev);
            let renderer = if c.word(0) != 0 {
                let r = e.mem.alloc(0x8c0);
                let dev = e.mem.alloc(8);
                e.mem.set_u32(dev, VTABLE);
                e.mem.set_u32(r + 0x288, dev);
                e.mem.set_u32(r + 0x8b8, 0x00f2_0000);
                r
            } else {
                0
            };
            vec![map, renderer]
        })
        .run()
        .assert_same();
}

#[test]
fn entry_arrays_lookups_and_adders() {
    Diff::new(entry!(0x00e8_7510, constant_map::array_set_size(Ptr, u32)))
        .goes_by_address(&[0x00ec_5fce])
        .family(&SHADER)
        .inputs(&[Input::Of(&[0, 2, 4, 6])])
        .setup(|e, c| {
            let empty = setup_world(e);
            let a = make_entry(e, empty, 0, 0);
            let b = make_entry(e, empty, 0, 0);
            let c_ent = make_entry(e, empty, 0, 0);
            let arr = e.mem.alloc(0x10);
            fill_array(e, arr, &[a, b, c_ent], 4);
            vec![arr, c.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_7800,
        constant_map::array_add_first_empty(Ptr, Ptr) -> u32
    ))
    .goes_by_address(&[0x00ec_5fce])
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let empty = setup_world(e);
        let a = make_entry(e, empty, 0, 0);
        let b = make_entry(e, empty, 0, 0);
        let arr = e.mem.alloc(0x10);
        if c.word(0) == 1 {
            fill_array(e, arr, &[a, 0], 2);
        } else {
            fill_array(e, arr, &[a, a], 2);
        }
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, if c.word(0) == 0 { 0 } else { b });
        vec![arr, slot]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER).inputs(&[Input::Flag]).setup(|e, c| {
            let empty = setup_world(e);
            let map = make_map(e, &[0], &[0]);
            let ent = if c.word(0) != 0 {
                make_entry(e, empty, 0, 0)
            } else {
                0
            };
            vec![map, ent]
        })
    };
    Diff::new(entry!(0x00e8_78c0, constant_map::insert_entry(Ptr, Ptr) -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e8_7920, constant_map::insert_defined_entry(Ptr, Ptr) -> u32))
        .with(configure)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_2640,
        constant_map::get_entry(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_STRICMP])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let empty = setup_world(e);
        let k0 = make_handle(e, 10, 1);
        let k1 = make_handle(e, 20, 1);
        let k2 = make_handle(e, 30, 1);
        let e0 = make_entry(e, empty, 0, 0);
        e.mem.set_u32(e0 + 0x0c, k0);
        let e1 = make_entry(e, empty, 0, 0);
        e.mem.set_u32(e1 + 0x0c, k1);
        let map = make_map(e, &[0, e1], &[e0]);
        let query = match c.word(0) {
            0 => k0,
            1 => k1,
            _ => k2,
        };
        vec![map, query]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_26c0,
        constant_map::get_entry_at_index(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .setup(|e, _| {
        let empty = setup_world(e);
        let e0 = make_entry(e, empty, 0, 0);
        let e1 = make_entry(e, empty, 0, 0);
        let map = make_map(e, &[e0, e1], &[]);
        vec![map, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_2960,
        constant_map::get_entry_index(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_STRICMP])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let empty = setup_world(e);
        let k0 = make_handle(e, 10, 1);
        let k1 = make_handle(e, 20, 1);
        let e0 = make_entry(e, empty, 0, 0);
        e.mem.set_u32(e0 + 0x0c, k0);
        let map = make_map(e, &[0, e0], &[]);
        vec![map, if c.word(0) != 0 { k0 } else { k1 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_7010,
        constant_map::remove_entry(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[RELEASE_GLOBAL])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let empty = setup_world(e);
        let k = make_handle(e, 1, 2);
        let ent = make_entry(
            e,
            empty,
            if c.word(0) == 2 {
                0x4000_0000
            } else {
                0x1000_0000
            },
            0,
        );
        e.mem.set_u32(ent + 0x0c, k);
        let map = make_map(e, &[ent], &[]);
        let idx = if c.word(0) == 0 { 0xffff_ffffu32 } else { 0 };
        e.register_double(slot_addr(0x7c), move |_, _| idx.into_ret());
        vec![map, k]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e8_7690, constant_map::destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[RELEASE_GLOBAL, 0x00ec_5fce])
        .setup(|e, _| {
            let empty = setup_world(e);
            let k = make_handle(e, 1, 2);
            let g0 = make_entry(e, empty, 0x4000_0000, 0);
            e.mem.set_u32(g0 + 0x0c, k);
            let p0 = make_entry(e, empty, 0x1000_0000, 0);
            let g1 = make_entry(e, empty, 0x4000_0000, 0);
            let map = make_map(e, &[g0, 0, p0], &[g1]);
            let dev = e.mem.alloc(8);
            e.mem.set_u32(dev, VTABLE);
            e.mem.set_u32(map + 0x38, dev);
            vec![map]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_1d70,
        constant_map::add_entry(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        let empty = setup_world(e);
        let map = make_map(e, &[], &[]);
        let existing = make_entry(e, empty, 0, 0x13);
        let mode = c.word(0);
        e.register_double(slot_addr(0x70), move |_, _| {
            (if mode == 7 { existing } else { 0 }).into_ret()
        });
        let flags = match mode {
            0 => 0x1000_0000,
            1 => 0x2000_0000,
            2 => 0x3000_0000,
            3 => 0x4000_0000,
            4 => 0x5000_0000,
            5 => 0x6000_0300,
            6 => 0x7000_0000,
            _ => 0x1000_0000,
        };
        vec![map, 0x11, flags, 0x13, 4, 5, 6, 7, 8, 9, 10]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_1f10,
        constant_map::add_predefined_entry(Ptr, u32, u32, u32, u32, u32, u32, u32, bool) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW, NI_FREE, NI_ALLOC, MEMCPY])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let map = make_map(e, &[], &[]);
        let fail = c.word(0);
        e.register_double(slot_addr(0x88), move |_, _| {
            (if fail != 0 { 0x40u32 } else { 0 }).into_ret()
        });
        let src = alloc_floats(e, &[1.0, 2.0]);
        vec![map, 0x11, 2, 3, 0, 8, 4, src, u32::from(fail == 0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_2090,
        constant_map::add_attribute_entry(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u8
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW, NI_FREE, NI_ALLOC, MEMCPY])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let map = make_map(e, &[], &[]);
        let src = if c.word(0) != 0 {
            alloc_floats(e, &[1.0, 2.0])
        } else {
            0
        };
        vec![map, 0x11, 4, 2, 3, 1, 0, 8, 4, src, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_21e0,
        constant_map::add_global_entry(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u8
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW, NI_FREE, NI_ALLOC, MEMCPY, REGISTER_GLOBAL])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let map = make_map(e, &[], &[]);
        let err = if c.word(0) != 0 { 0x30u32 } else { 0 };
        e.register_double(slot_addr(0x80), move |_, _| err.into_ret());
        let src = alloc_floats(e, &[1.0, 2.0]);
        vec![map, 0x11, 4, 2, 3, 1, 0, 8, 4, src, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_23d0,
        constant_map::add_operator_entry(Ptr, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let map = make_map(e, &[], &[]);
        let err = if c.word(0) != 0 { 0x30u32 } else { 0 };
        e.register_double(slot_addr(0x80), move |_, _| err.into_ret());
        vec![map, 0x11, 5, 0x1000_0001, 2, 1, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_2500,
        constant_map::add_object_entry(Ptr, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let map = make_map(e, &[], &[]);
        let err = if c.word(0) != 0 { 0x40u32 } else { 0 };
        e.register_double(slot_addr(0xa0), move |_, _| err.into_ret());
        vec![map, 0x11, 2, 0, 1, 3]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_3650,
        constant_map::add_constant_entry(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, bool
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW, NI_FREE, NI_ALLOC, MEMCPY])
    .inputs(&[Input::Of(&[8, 0x0c, 0x10, 0x24, 0x40, 0x14])])
    .setup(|e, c| {
        setup_world(e);
        let map = make_map(e, &[], &[]);
        e.mem
            .set_u32(map + 8, if c.word(0) == 0x40 { 2 } else { 0 });
        let src = alloc_floats(e, &[1.0; 16]);
        vec![map, 0, 0x100, 9, 4, 2, 0, c.word(0), 4, src, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_29b0,
        constant_map::setup_predefined_entry(Ptr, Ptr) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[LOOKUP_PREDEF, LOOKUP_PREDEF_TYPE])
    .inputs(&[Input::Of(&[0xffff, 0, 0x1c, 0x21, 0x24, 0x30, 0x50, 0x51])])
    .setup(|e, c| {
        let empty = setup_world(e);
        let mapping = c.word(0);
        e.register_double(LOOKUP_PREDEF, move |e, a| {
            e.mem.set_u32(a[1], mapping);
            e.mem.set_u32(a[2], 7);
            u32::from(mapping != 0xffff).into_ret()
        });
        e.register(LOOKUP_PREDEF_TYPE, |_, _| 2u32.into_ret());
        let ent = make_entry(e, empty, 0x1234_5600, 0x0003_0000);
        vec![0, ent]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_2ac0,
        constant_map::setup_object_entry(Ptr, Ptr) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[LOOKUP_OBJ, LOOKUP_OBJ_TYPE])
    .inputs(&[Input::Of(&[0xffff, 0, 12])])
    .setup(|e, c| {
        let empty = setup_world(e);
        let mapping = c.word(0);
        e.register_double(LOOKUP_OBJ, move |e, a| {
            e.mem.set_u32(a[1], mapping);
            u32::from(mapping != 0xffff).into_ret()
        });
        e.register(LOOKUP_OBJ_TYPE, |e, a| {
            e.mem.set_u32(a[1], 3);
            4u32.into_ret()
        });
        let ent = make_entry(e, empty, 0x6000_0000, 0);
        vec![0, ent]
    })
    .run()
    .assert_same();
}

#[test]
fn constant_attribute_global_and_texture_mapping() {
    Diff::new(entry!(
        0x00e8_3550,
        constant_map::setup_texture_transform_matrix(Ptr, Ptr, u8, u8, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[MATRIX_INVERSE, MATRIX_TRANSPOSE])
    .inputs(&[Input::Of(&[0, 2, 3, 4])])
    .setup(|e, c| {
        setup_world(e);
        let out = e.mem.alloc(0x40);
        let mat = if c.word(0) == 0 {
            0
        } else {
            alloc_floats(e, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0])
        };
        vec![out, mat, 1, 1, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_3840,
        constant_map::map_attribute_value(Ptr, Ptr) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[IS_EXACTLY])
    .inputs(&[Input::Of(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .setup(|e, c| {
        let empty = setup_world(e);
        let ent = make_entry(e, empty, c.word(0), 0);
        let attr = e.mem.alloc(0x20);
        let payload = alloc_floats(e, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]);
        e.mem.set_u32(attr + 0x0c, 0x3f80_0000);
        e.mem.set_u32(attr + 0x10, payload);
        e.register(IS_EXACTLY, |_, a| u32::from(a[0] == 0x011f_5b60).into_ret());
        vec![ent, attr]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_3a90,
        constant_map::map_constant_value(Ptr) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[1, 2, 3, 4, 8, 9, 12, 16, 20, 5])])
    .setup(|e, c| {
        let empty = setup_world(e);
        let count = c.word(0);
        let ent = make_entry(e, empty, if count == 2 { 3 } else { 4 }, 0);
        let data = alloc_floats(
            e,
            &[
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
                16.0,
            ],
        );
        e.mem.set_u32(ent + 0x28, count * 4);
        e.mem.set_u32(ent + 0x2c, 4);
        e.mem.set_u32(ent + 0x30, data);
        vec![ent]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_4b60,
        constant_map::set_constant_constant(Ptr, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let empty = setup_world(e);
        let prog = e.mem.alloc(8);
        e.mem.set_u32(prog, VTABLE);
        let accept = u32::from(c.word(0) == 2);
        e.register_double(slot_addr(0x74), move |_, _| accept.into_ret());
        let ent = make_entry(e, empty, 4, 0);
        let data = alloc_floats(e, &[1.0, 2.0, 3.0, 4.0]);
        e.mem
            .set_u32(ent + 0x28, if c.word(0) == 0 { 20 } else { 16 });
        e.mem
            .set_u32(ent + 0x2c, if c.word(0) == 0 { 3 } else { 4 });
        e.mem.set_u32(ent + 0x30, data);
        vec![0, prog, ent, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_4d00,
        constant_map::set_global_constant(Ptr, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[1, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .setup(|e, c| {
        let empty = setup_world(e);
        let prog = e.mem.alloc(8);
        e.mem.set_u32(prog, VTABLE);
        let ent = make_entry(e, empty, c.word(0), 0);
        let data = alloc_floats(e, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]);
        e.mem.set_u32(ent + 0x30, data);
        vec![0, prog, ent, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_4ba0,
        constant_map::set_attribute_constant(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[BSPLINE_NAME, GET_EXTRA_DATA, IS_EXACTLY])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let empty = setup_world(e);
        let map = make_map(e, &[], &[]);
        let prog = e.mem.alloc(8);
        e.mem.set_u32(prog, VTABLE);
        let k = make_handle(e, 42, 1);
        let ent = make_entry(e, empty, 4, 0);
        e.mem.set_u32(ent + 0x0c, k);
        e.mem.set_u32(ent + 0x1c, 5);
        let fallback = alloc_floats(e, &[1.0, 2.0, 3.0, 4.0]);
        e.mem.set_u32(ent + 0x28, 16);
        e.mem.set_u32(ent + 0x2c, 4);
        e.mem.set_u32(ent + 0x30, fallback);
        let attr = e.mem.alloc(0x20);
        e.mem.set_u32(attr + 8, k);
        e.mem.set_f32(attr + 0x0c, 3.5);
        e.register(BSPLINE_NAME, |_, a| (a[0] + 8).into_ret());
        let mode = c.word(0);
        e.register_double(GET_EXTRA_DATA, move |_, _| {
            (if mode == 2 { 0 } else { attr }).into_ret()
        });
        let scm = if mode == 3 {
            let s = e.mem.alloc(0x30);
            let pairs = e.mem.alloc(0x10);
            e.mem.set_u32(pairs, (1 << 16) | 5);
            e.mem.set_u32(pairs + 4, attr);
            e.mem.set_u32(s + 0x24, pairs);
            s
        } else {
            0
        };
        let obj = if mode == 0 { 0 } else { e.mem.alloc(8) };
        vec![map, prog, ent, obj, 0, 0, 0, 0, 0, 0, 0, 1, 0, scm]
    })
    .run()
    .assert_same();
}

#[test]
fn operators_and_operand_setup_rounding() {
    Diff::new(entry!(
        0x00e8_2b40,
        constant_map::perform_operator_multiply(u32, u32, u32, u32, u8, u8) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[
        MATRIX_INVERSE,
        MATRIX_TRANSPOSE,
        MATRIX_MULTIPLY,
        VEC4_TRANSFORM,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        setup_world(e);
        let prog = e.mem.alloc(8);
        e.mem.set_u32(prog, VTABLE);
        for i in 0..16u32 {
            e.mem
                .set_f32(FIRST_MATRIX_SCRATCH + i * 4, 1.000_000_1 + 0.125 * i as f32);
            e.mem.set_f32(
                SECOND_MATRIX_SCRATCH + i * 4,
                0.333_333_34 + 0.25 * i as f32,
            );
        }
        for i in 0..4u32 {
            e.mem
                .set_f32(FIRST_VECTOR_SCRATCH + i * 4, 1.333_333_4 + 0.1 * i as f32);
            e.mem
                .set_f32(SECOND_VECTOR_SCRATCH + i * 4, 0.777_777_8 + 0.2 * i as f32);
        }
        let (first, second) = match c.word(0) {
            0 => (9, 3),
            1 => (9, 7),
            2 => (9, 9),
            3 => (7, 4),
            4 => (10, 7),
            5 => (7, 9),
            _ => (1, 1),
        };
        vec![prog, 0x10, first, second, 1, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_2e70,
        constant_map::perform_operator_divide(u32, u32, u32, u32, u8, u8) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[MATRIX_INVERSE, MATRIX_TRANSPOSE])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_world(e);
        let prog = e.mem.alloc(8);
        e.mem.set_u32(prog, VTABLE);
        for i in 0..16u32 {
            e.mem
                .set_f32(FIRST_MATRIX_SCRATCH + i * 4, 1.234_567_9 + 0.1 * i as f32);
        }
        for i in 0..4u32 {
            e.mem
                .set_f32(FIRST_VECTOR_SCRATCH + i * 4, 2.718_281_7 + 0.3 * i as f32);
            e.mem.set_f32(
                SECOND_VECTOR_SCRATCH + i * 4,
                std::f32::consts::PI + 0.7 * i as f32,
            );
        }
        let (first, second) = match c.word(0) {
            0 => (9, 3),
            1 => (7, 4),
            2 => (10, 7),
            _ => (9, 7),
        };
        vec![prog, 0x10, first, second, 1, 0]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, c| {
                setup_world(e);
                let prog = e.mem.alloc(8);
                e.mem.set_u32(prog, VTABLE);
                for i in 0..4u32 {
                    e.mem
                        .set_f32(FIRST_VECTOR_SCRATCH + i * 4, 1.111_111_2 + i as f32);
                    e.mem
                        .set_f32(SECOND_VECTOR_SCRATCH + i * 4, 0.000_123_45 + 0.3 * i as f32);
                }
                let (first, second) = match c.word(0) {
                    0 => (3, 7),
                    1 => (7, 4),
                    2 => (10, 7),
                    3 => (3, 4),
                    _ => (9, 7),
                };
                vec![prog, 0x10, first, second, 0, 0]
            })
    };
    Diff::new(entry!(0x00e8_30f0, constant_map::perform_operator_add(u32, u32, u32, u32, u32, u32) -> u32)).with(configure).run().assert_same();
    Diff::new(entry!(0x00e8_3320, constant_map::perform_operator_subtract(u32, u32, u32, u32, u32, u32) -> u32)).with(configure).run().assert_same();

    Diff::new(entry!(
        0x00e8_6a50,
        constant_map::setup_constant_constant_value(u32, Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[3, 4, 5, 6, 7, 8, 9, 10, 2])])
    .setup(|e, c| {
        let empty = setup_world(e);
        let ent = make_entry(e, empty, c.word(0), 0);
        let data = alloc_floats(e, &[1.0; 16]);
        e.mem.set_u32(ent + 0x30, data);
        vec![0, ent, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_6ca0,
        constant_map::setup_attribute_constant_value(
            Ptr, u32, Ptr, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[GET_EXTRA_DATA, IS_EXACTLY])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let empty = setup_world(e);
        let ent = make_entry(e, empty, if c.word(0) == 2 { 3 } else { 4 }, 0);
        let attr = e.mem.alloc(0x20);
        e.mem.set_u32(
            attr + 0x0c,
            if c.word(0) == 2 {
                0x8000_0001
            } else {
                2.5f32.to_bits()
            },
        );
        let mode = c.word(0);
        e.register_double(GET_EXTRA_DATA, move |_, _| {
            (if mode == 1 { 0 } else { attr }).into_ret()
        });
        let obj = if mode == 0 { 0 } else { e.mem.alloc(8) };
        vec![0, 1, ent, obj, 0, 0, 0, 0, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_7220,
        constant_map::set_operator_constant(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[
        REPORT_ERROR,
        LOOKUP_PREDEF_BY_KEY,
        GET_EXTRA_DATA,
        IS_EXACTLY,
        MATRIX_INVERSE,
        MATRIX_TRANSPOSE,
        MATRIX_MULTIPLY,
        VEC4_TRANSFORM,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let empty = setup_world(e);
        let map = make_map(e, &[], &[]);
        let prog = e.mem.alloc(8);
        e.mem.set_u32(prog, VTABLE);
        let data = alloc_floats(e, &[1.0, 2.0, 3.0, 4.0]);
        let op0 = make_entry(e, empty, 0x4000_0007, 0);
        e.mem.set_u32(op0 + 0x30, data);
        let op1 = make_entry(e, empty, 0x1000_0004, 0);
        e.mem.set_u32(op1 + 0x30, data);
        let mode = c.word(0);
        e.register_double(slot_addr(0x74), move |_, a| {
            if a[0] == prog {
                return 1u32.into_ret();
            }
            if mode == 0 {
                return 0u32.into_ret();
            }
            (if a[1] == 0 { op0 } else { op1 }).into_ret()
        });
        let desc = match mode {
            1 => 0x1000_1000,
            2 => 0x2000_1000,
            3 => 0x3000_1000,
            4 => 0x4000_1000,
            _ => 0x5000_1000,
        };
        let ent = make_entry(e, empty, 0x5000_0000, desc);
        vec![map, prog, ent, 0, 0, 0, 0, 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn setup_defined_and_dynamic_effect_data() {
    Diff::new(entry!(
        0x00e8_5d10,
        constant_map::setup_defined_constant_value(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[
        MATRIX_INVERSE,
        MATRIX_TRANSPOSE,
        MATRIX_MULTIPLY,
        UPDATE_MATRIX,
        SHADER_MAP_AT,
        FS_CONSTRUCT,
        GET_EXTRA_DATA,
        FS_DESTRUCT,
        CI_SIN,
        CI_COS,
        CI_TAN,
        SCENE_CAST,
        SCALE_POINT,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        1, 4, 5, 8, 9, 12, 14, 15, 18, 19, 22, 23, 26, 30, 33, 38, 42, 47, 52, 53, 57, 62, 66, 73,
        74, 75, 76, 77, 78, 79, 82, 83, 84, 85, 86, 87, 97, 100,
    ])])
    .setup(|e, c| {
        let empty = setup_world(e);
        let renderer = e.mem.alloc(0xa80);
        for off in [0x940u32, 0x980, 0x9c0, 0xa40] {
            for i in 0..16u32 {
                e.mem
                    .set_f32(renderer + off + i * 4, off as f32 + 0.1 * i as f32);
            }
        }
        let map = make_map(e, &[], &[]);
        e.mem.set_u32(map + 0x3c, renderer);
        let ent = make_entry(e, empty, 0x2000_0000, 0);
        e.mem.set_u32(ent + 0x10, c.word(0));

        let props = e.mem.alloc(0x20);
        let mat_prop = e.mem.alloc(0x40);
        for i in 0..16u32 {
            e.mem.set_f32(mat_prop + i * 4, 0.5 + 0.1 * i as f32);
        }
        e.mem.set_u32(mat_prop + 0x34, 0);
        e.mem.set_u32(props + 8, mat_prop);
        let tex_prop = e.mem.alloc(0x24);
        let maps = e.mem.alloc(0x40);
        let tmap = e.mem.alloc(0x14);
        let xform = alloc_floats(e, &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        e.mem.set_u32(tmap + 0x0c, xform);
        for off in [0, 8, 0x10, 0x14, 0x20] {
            e.mem.set_u32(maps + off, tmap);
        }
        e.mem.set_u32(tex_prop + 0x20, maps);
        e.mem.set_u32(props + 0x14, tex_prop);
        e.register_double(UPDATE_MATRIX, move |_, _| xform.into_ret());
        e.register_double(SHADER_MAP_AT, move |_, _| tmap.into_ret());

        let extra = e.mem.alloc(0x10);
        e.mem.set_f32(extra + 0x0c, 1.25);
        e.register(FS_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(FS_DESTRUCT, |_, _| Ret::default());
        e.register_double(GET_EXTRA_DATA, move |_, _| extra.into_ret());

        let light = e.mem.alloc(0xd8);
        e.mem.set_u8(light + 0x9c, 1);
        e.mem.set_f32(light + 0xc4, 0.333_333_34);
        let node = e.mem.alloc(8);
        e.mem.set_u32(node + 4, light);
        let effects = e.mem.alloc(0x10);
        e.mem.set_u32(effects + 0x0c, node);
        e.register(SCENE_CAST, |_, a| a[0].into_ret());
        e.register(SCALE_POINT, |e, a| {
            e.mem.set_f32(a[1], 0.111_111_12);
            e.mem.set_f32(a[1] + 4, 0.222_222_24);
            e.mem.set_f32(a[1] + 8, 0.333_333_34);
            a[1].into_ret()
        });
        vec![map, 0, ent, e.mem.alloc(8), 1, props, effects, 0, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_4ed0,
        constant_map::get_dynamic_effect_data(
            Ptr, u32, u32, Ptr, u32, u32, u32, u32, u32, u32, Ptr, Ptr, u32
        ) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[
        MEMSET,
        POINT_SCALE,
        POINT_SUBTRACT,
        IS_KIND_OF,
        MATRIX_MUL_NI,
        MATRIX_TRANSPOSE_NI,
        NORMALIZE,
        ROTATE,
        INVERT_NON_UNIFORM,
        POINT3_DOT,
        TRANSFORM_POINT,
        COMPOSE,
        CI_COS,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
            99,
        ]),
        Input::Flag,
    ])
    .setup(|e, c| {
        setup_world(e);
        let out = e.mem.alloc(0x40);
        for i in 0..16 {
            e.mem.set_u32(out + i * 4, 0x6b6b_6b6b);
        }
        let eye = e.mem.alloc(0x40);
        let other = e.mem.alloc(0x20);
        let light = if c.word(1) == 0 {
            0
        } else {
            let l = e.mem.alloc(0x160);
            let kind = match c.word(0) {
                14 => 4u8,
                10 => 2u8,
                8 | 9 | 13 => 3u8,
                _ => 1u8,
            };
            e.mem.set_u8(l + 0x9d, kind);
            e.mem.set_f32(l + 0x98, 2.0);
            e.mem.set_f32(l + 0xc4, 0.5);
            for off in [0x68u32, 0x8c, 0xc8, 0xd4, 0xe0, 0xf0, 0xfc, 0x118, 0x14c] {
                for i in 0..4u32 {
                    e.mem.set_f32(l + off + i * 4, off as f32 + 0.25 * i as f32);
                }
            }
            e.mem.set_f32(l + 0x108, 37.5);
            e.mem.set_f32(l + 0x10c, 2.5);
            e.mem.set_f32(l + 0x110, 1.5);
            e.mem.set_u32(l + 0x134, 2);
            e.mem.set_u8(l + 0x138, 1);
            l
        };
        e.register(POINT_SCALE, |e, a| {
            for i in 0..3 {
                let at = a[0] + i * 4;
                e.mem.set_f32(at, e.mem.f32(at) * f32::from_bits(a[1]));
            }
            a[0].into_ret()
        });
        e.register(POINT_SUBTRACT, |e, a| {
            for i in 0..3u32 {
                e.mem.set_f32(a[1] + i * 4, 1.0);
            }
            a[1].into_ret()
        });
        e.register(NORMALIZE, |_, _| Ret::default());
        e.register(INVERT_NON_UNIFORM, |_, _| Ret::default());
        e.register(TRANSFORM_POINT, |e, a| {
            for i in 0..3u32 {
                e.mem.set_f32(a[1] + i * 4, 0.5 + i as f32);
            }
            a[1].into_ret()
        });
        e.register(MATRIX_TRANSPOSE_NI, |_, a| a[1].into_ret());
        e.register(ROTATE, |e, a| {
            for i in 0..3u32 {
                e.mem.set_f32(a[1] + i * 4, 0.25 + i as f32);
            }
            a[1].into_ret()
        });
        e.register(MATRIX_MUL_NI, |e, a| {
            for i in 0..9u32 {
                e.mem
                    .set_f32(a[1] + i * 4, if i % 4 == 0 { 1.0 } else { 0.0 });
            }
            a[1].into_ret()
        });
        e.register(COMPOSE, |_, a| a[1].into_ret());
        e.register(IS_KIND_OF, |_, _| 1u32.into_ret());
        e.register(POINT3_DOT, |_, _| Ret {
            st0: 1.5,
            ..Ret::default()
        });
        vec![out, 0x40, c.word(0), light, 0, 0, 0, 0, 0, 0, eye, other, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_5c40,
        constant_map::set_object_constant(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[GET_DYNAMIC_EFFECT, LOOKUP_OBJ_TYPE, MEMSET])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let empty = setup_world(e);
        let prog = e.mem.alloc(8);
        e.mem.set_u32(prog, VTABLE);
        let ent = make_entry(e, empty, 0x6000_0200, 0);
        e.mem.set_u32(ent + 0x10, 1);
        let light = e.mem.alloc(0xd0);
        e.mem.set_f32(light + 0xc4, 0.75);
        let mode = c.word(0);
        e.register_double(GET_DYNAMIC_EFFECT, move |_, _| {
            (if mode == 2 { light } else { 0 }).into_ret()
        });
        e.register_double(LOOKUP_OBJ_TYPE, move |e, a| {
            e.mem.set_u32(a[1], 1);
            u32::from(mode != 0).into_ret()
        });
        vec![0, prog, ent, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    })
    .run()
    .assert_same();
}
