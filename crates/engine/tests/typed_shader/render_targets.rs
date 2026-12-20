use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{render_targets, SHADER};

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const REFERENCE_DELETE: u32 = 0x0e70_0000;

const REFERENCE_VTABLE: u32 = 0x0e71_0000;

fn rig(e: &mut Engine) {
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(VECTOR_CONSTRUCT, |e, a| {
        for index in 0..a[2] {
            e.mem.set_u32(a[0] + a[1] * index, 0);
        }
        Ret::default()
    });
    e.register(BS_SHADER_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(PASS_DELETE_00E80190, |_, _| Ret::default());
    e.register(STAGE_DELETE_00E7ECD0, |_, _| Ret::default());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(REFERENCE_DELETE, |_, _| Ret::default());
    e.put_vtable(REFERENCE_VTABLE, &[0, REFERENCE_DELETE]);
}

fn object(e: &mut Engine, count: u32) -> u32 {
    let object = e.mem.alloc(0x70);
    e.mem.set_u32(object, REFERENCE_VTABLE);
    e.mem.set_u32(object + 4, count);
    object
}

const NI_OBJECT_CONSTRUCT_00A5D3A0: u32 = 0x00a5_d3a0;

const VALUE_00B6B180: u32 = 0x00b6_b180;

const RENDER_TARGET_00EE8760: u32 = 0x00ee_8760;

const GLOBAL_011F4748: u32 = 0x011f_4748;

const RENDERED_CUBE_MAP_RTTI_012708E4: u32 = 0x0127_08e4;

const TEXTURE_VTABLE: u32 = 0x0e80_0000;

const GET_RTTI: u32 = 0x0e81_0000;

const BUFFER_OF: u32 = 0x0e81_0010;

fn engine(e: &mut Engine, base_rtti: u32) -> (u32,) {
    rig(e);
    e.map(0x011f_4000, 0x1000);
    e.set_global(GLOBAL_011F4748, 0x0e90_0000u32);
    let mut slots = vec![0u32; 0x2a];
    slots[1] = REFERENCE_DELETE;
    slots[2] = GET_RTTI;
    slots[0x29] = BUFFER_OF;
    e.put_vtable(TEXTURE_VTABLE, &slots);
    let rtti = e.mem.alloc(8);
    e.mem.set_u32(rtti + 4, base_rtti);
    e.register_double(GET_RTTI, move |_, _| rtti.into_ret());
    e.register(BUFFER_OF, |_, _| 0x0e91_0000u32.into_ret());
    e.register(NI_OBJECT_CONSTRUCT_00A5D3A0, |_, a| a[0].into_ret());
    e.register(VALUE_00B6B180, |_, _| 0x55u32.into_ret());
    e.register(RENDER_TARGET_00EE8760, |e, _| object(e, 0).into_ret());
    let texture = e.mem.alloc(0x70);
    e.mem.set_u32(texture, TEXTURE_VTABLE);
    for index in 0..6 {
        e.mem
            .set_u32(texture + 0x4c + 4 * index, 0x0e92_0000 + index);
    }
    (texture,)
}

const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

const D3D_RENDERER_011F9508: u32 = 0x011f_9508;

const MAKE_RENDERED_TEXTURE_00A7FC00: u32 = 0x00a7_fc00;

const OPERATOR_NEW_00AA13E0: u32 = 0x00aa_13e0;

const TARGET_COUNT_011FA020: u32 = 0x011f_a020;

const TARGETS_011FA024: u32 = 0x011f_a024;

const BEGIN_USING_TARGET_00B6B2A0: u32 = 0x00b6_b2a0;

const KEEP_TARGET_00B6B050: u32 = 0x00b6_b050;

const RENDERER_SLOTS: u32 = 0x0e7a_0000;

fn renderer_rig(e: &mut Engine, mode: u32, held: u8, answers: [u32; 5]) -> (u32,) {
    rig(e);
    e.map(0x011f_4000, 0x1000);
    e.map(0x011f_a000, 0x1000);
    let mut slots = vec![0u32; 0x67];
    for (offset, answer) in [0xc8u32, 0x17c, 0x180, 0x184, 0x198].iter().zip(answers) {
        let target = RENDERER_SLOTS + 0x1000 + offset;
        slots[(offset / 4) as usize] = target;
        e.register_double(target, move |_, _| answer.into_ret());
    }
    e.put_vtable(RENDERER_SLOTS, &slots);
    for callee in [
        IMPORT_LEAVE_CRITICAL_SECTION,
        BEGIN_USING_TARGET_00B6B2A0,
        KEEP_TARGET_00B6B050,
    ] {
        e.register(callee, |_, _| Ret::default());
    }
    let renderer = e.mem.alloc(0x210);
    e.mem.set_u32(renderer, RENDERER_SLOTS);
    e.mem.set_u32(renderer + 0x200, mode);
    e.mem.set_u8(renderer + 0x208, held);
    e.set_global(GLOBAL_011F4748, renderer);
    (renderer,)
}

const FN_00B6B0B0: u32 = 0x00b6_b0b0;

const HELD_GROUP_00B6B100: u32 = 0x00b6_b100;

const GROUP_SLOT: u32 = 0x0e40_0000;

fn n070_rig(e: &mut Engine, count: u32, held: u32) -> (u32,) {
    e.map(0x011f_4000, 0x1000);
    e.map(0x011f_a000, 0x1000);
    e.set_global(TARGET_COUNT_011FA020, count);
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(vtable + 0xc8, GROUP_SLOT);
    let renderer = e.mem.alloc(0x210);
    e.mem.set_u32(renderer, vtable);
    e.set_global(GLOBAL_011F4748, renderer);
    e.register(GROUP_SLOT, |_, _| 0x4444u32.into_ret());
    e.register(FN_00B6B0B0, |_, _| Ret::default());
    e.register_double(HELD_GROUP_00B6B100, move |_, _| held.into_ret());
    e.register(BEGIN_USING_TARGET_00B6B2A0, |_, _| Ret::default());
    (renderer,)
}
fn check(entry: (u32, AbiFn)) -> Diff {
    Diff::new(entry)
        .control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
}
#[test]
fn construct() {
    check(entry!(0x00b6_b380, render_targets::construct(Ptr, Ptr, u8, u32) -> Ptr))
        .setup(|e, _| {
            let (texture,) = engine(e, RENDERED_CUBE_MAP_RTTI_012708E4);
            let this = e.mem.alloc(0x40);
            args![this, texture, 1u32, 9u32].to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_b380, render_targets::construct(Ptr, Ptr, u8, u32) -> Ptr))
        .setup(|e, _| {
            let (texture,) = engine(e, 0);
            let this = e.mem.alloc(0x40);
            args![this, texture, 0u32, 9u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn leave_section() {
    check(entry!(0x00b6_b330, render_targets::leave_section(Ptr) -> bool))
        .setup(|e, _| {
            let (renderer,) = renderer_rig(e, 2, 1, [0, 0, 0, 0, 1]);
            args![renderer].to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_b330, render_targets::leave_section(Ptr) -> bool))
        .setup(|e, _| {
            let (renderer,) = renderer_rig(e, 0, 1, [0, 0, 0, 0, 1]);
            args![renderer].to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_b330, render_targets::leave_section(Ptr) -> bool))
        .setup(|e, _| {
            let (renderer,) = renderer_rig(e, 1, 1, [0, 0, 0, 0, 0]);
            args![renderer].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn create() {
    check(entry!(0x00b6_b610, render_targets::create(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr)).setup(|e,_|{rig(e,);
e.map(0x011f_9000, 0x1000);
e.set_global(D3D_RENDERER_011F9508, 0x0e7b_0000u32);
e.register(MAKE_RENDERED_TEXTURE_00A7FC00, |_, _| Ret::default());
e.register(OPERATOR_NEW_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
let words = args![1u32, 2u32, 3u32, 4u32, 5u32, 6u32, 7u32, 8u32, 9u32];
words.to_vec()}).run().assert_same();
    check(entry!(0x00b6_b610, render_targets::create(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr)).setup(|e,_|{rig(e,);
e.map(0x011f_9000, 0x1000);
e.set_global(D3D_RENDERER_011F9508, 0x0e7b_0000u32);
let words = args![1u32, 2u32, 3u32, 4u32, 5u32, 6u32, 7u32, 8u32, 9u32];
e.register(MAKE_RENDERED_TEXTURE_00A7FC00, |_, _| {
            0x0e7c_0000u32.into_ret()
        });
e.register(OPERATOR_NEW_00AA13E0, |_, _| Ret::default());
words.to_vec()}).run().assert_same();
    check(entry!(0x00b6_b610, render_targets::create(u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr)).setup(|e,_|{rig(e,);
e.map(0x011f_9000, 0x1000);
e.map(0x011f_4000, 0x1000);
e.set_global(GLOBAL_011F4748, 0x0e7f_0000u32);
let mut slots = vec![0u32; 0x2a];
slots[1] = REFERENCE_DELETE;
slots[2] = 0x0e80_0008;
slots[0x29] = 0x0e80_00a4;
e.put_vtable(0x0e81_0000, &slots);
e.register(0x0e80_0008, |_, _| Ret::default());
e.register(0x0e80_00a4, |_, _| 0x0e82_0000u32.into_ret());
let texture = e.mem.alloc(0x70);
e.mem.set_u32(texture, 0x0e81_0000);
e.register_double(MAKE_RENDERED_TEXTURE_00A7FC00, move |_, _| {
            texture.into_ret()
        });
e.register(OPERATOR_NEW_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
e.register(NI_OBJECT_CONSTRUCT_00A5D3A0, |_, a| a[0].into_ret());
e.register(VALUE_00B6B180, |_, _| 0x66u32.into_ret());
e.register(RENDER_TARGET_00EE8760, |e, _| object(e, 0).into_ret());
let words = args![1u32, 2u32, 3u32, 4u32, 5u32, 0x101u32, 7u32, 8u32, 9u32];
words.to_vec()}).run().assert_same();
}
#[test]
fn release_all() {
    check(entry!(0x00b6_b6c0, render_targets::release_all()))
        .setup(|e, _| {
            let (_renderer,) = renderer_rig(e, 1, 1, [0, 0, 0, 0, 1]);
            let first = object(e, 1);
            let second = object(e, 2);
            e.set_global(TARGET_COUNT_011FA020, 3u32);
            e.set_global(TARGETS_011FA024, first);
            e.set_global(TARGETS_011FA024 + 8, second);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn switch_mode() {
    check(entry!(0x00b6_b730, render_targets::switch_mode()))
        .setup(|e, _| {
            let (_renderer,) = renderer_rig(e, 1, 0, [0, 0, 1, 1, 0]);
            vec![]
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_b730, render_targets::switch_mode()))
        .setup(|e, _| {
            let (_renderer,) = renderer_rig(e, 1, 0, [0, 0, 1, 0, 0]);
            vec![]
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_b730, render_targets::switch_mode()))
        .setup(|e, _| {
            let (_renderer,) = renderer_rig(e, 2, 0, [0, 0, 1, 1, 0]);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn leave_mode() {
    check(entry!(0x00b6_b790, render_targets::leave_mode()))
        .setup(|e, _| {
            let (_renderer,) = renderer_rig(e, 2, 0, [0, 0, 1, 0, 0]);
            vec![]
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_b790, render_targets::leave_mode()))
        .setup(|e, _| {
            let (_renderer,) = renderer_rig(e, 2, 0, [0, 0, 0, 0, 0]);
            vec![]
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_b790, render_targets::leave_mode()))
        .setup(|e, _| {
            let (_renderer,) = renderer_rig(e, 1, 0, [0, 0, 1, 0, 0]);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn begin() {
    check(entry!(0x00b6_b7d0, render_targets::begin(u32, u32)))
        .setup(|e, _| {
            let (_renderer,) = renderer_rig(e, 0, 0, [0x0e7d_0000, 0, 0, 0, 0]);
            args![0x0e7e_0000u32, 5u32].to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_b7d0, render_targets::begin(u32, u32)))
        .setup(|e, _| {
            let (_renderer,) = renderer_rig(e, 0, 0, [0x0e7d_0000, 0, 0, 0, 0]);
            args![0u32, 6u32].to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_b7d0, render_targets::begin(u32, u32)))
        .setup(|e, _| {
            let (_,) = renderer_rig(e, 0, 0, [0, 0, 0, 0, 0]);
            args![0u32, 6u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn begin_group() {
    check(entry!(0x00b6_b890, render_targets::begin_group(u32, u32)))
        .setup(|e, _| {
            let (_renderer,) = renderer_rig(e, 0, 0, [0, 1, 0, 0, 0]);
            args![7u32, 0x0e7e_0000u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn begin_default() {
    check(entry!(0x00b6_b8d0, render_targets::begin_default(u32, u32)))
        .setup(|e, _| {
            let (_renderer,) = renderer_rig(e, 0, 0, [0, 1, 0, 0, 0]);
            args![7u32, 0x0e7e_0000u32].to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_b8d0, render_targets::begin_default(u32, u32)))
        .setup(|e, _| {
            let (_renderer,) = renderer_rig(e, 3, 0, [0, 1, 0, 0, 0]);
            args![7u32, 0x0e7e_0000u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn begin_held() {
    check(entry!(0x00b6_b840, render_targets::begin_held()))
        .setup(|e, _| {
            let (_renderer,) = n070_rig(e, 1, 0x5555);
            vec![]
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_b840, render_targets::begin_held()))
        .setup(|e, _| {
            let (_renderer,) = n070_rig(e, 2, 0);
            vec![]
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_b840, render_targets::begin_held()))
        .setup(|e, _| {
            let (_,) = n070_rig(e, 0, 0x5555);
            vec![]
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_b840, render_targets::begin_held()))
        .setup(|e, _| {
            let (_,) = n070_rig(e, 1, 0x5555);
            vec![]
        })
        .run()
        .assert_same();
}
