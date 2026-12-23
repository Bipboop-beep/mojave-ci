use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{bounded_effect, SHADER};

const BASE_CONSTRUCT_00BD6EC0: u32 = 0x00bd_6ec0;

const ARRAY_SET_SIZE_00A90180: u32 = 0x00a9_0180;

const SET_UP_00BD6AE0: u32 = 0x00bd_6ae0;

const CALL_00B8BC20: u32 = 0x00b8_bc20;

const VECTOR_CONSTRUCT_00EC782F: u32 = 0x00ec_782f;

const NI_ALLOCATE_00AA1070: u32 = 0x00aa_1070;

const NI_FREE_00AA10F0: u32 = 0x00aa_10f0;

const EFFECT_CONSTRUCT_00BA4080: u32 = 0x00ba_4080;

fn engine(e: &mut Engine) {
    e.register(NI_ALLOCATE_00AA1070, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(NI_FREE_00AA10F0, |_, _| Ret::default());
    e.register(EFFECT_CONSTRUCT_00BA4080, |_, a| a[0].into_ret());
}

fn array(e: &mut Engine) -> (u32, u32) {
    let this = e.mem.alloc(0x10);
    let old = e.mem.alloc(4);
    e.mem.write(old, &[1, 0, 2, 3]);
    e.mem.set_u32(this + 4, old);
    e.mem.set_u16(this + 8, 4);
    e.mem.set_u16(this + 0xa, 4);
    e.mem.set_u16(this + 0xc, 3);
    (this, old)
}

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const TEXTURE_DESTRUCT_00BA3A00: u32 = 0x00ba_3a00;

const ARRAY_SET_00BA3AA0: u32 = 0x00ba_3aa0;

const BORROW_RENDERED_TEXTURE: u32 = 0x00ba_3840;

const RETURN_RENDERED_TEXTURE: u32 = 0x00ba_39a0;

const TEXTURE_SET_00BA37F0: u32 = 0x00ba_37f0;

const SHADER_MANAGER_CALL_00B54090: u32 = 0x00b5_4090;

const ENABLED_012023D4: u32 = 0x0120_23d4;

const SHADER_PARAM_SET_PIXEL_CONSTANT: u32 = 0x00b8_a790;

const SCENE_011F917C: u32 = 0x011f_917c;

const CONSTANT_012023E0: u32 = 0x0120_23e0;

const CONSTANT_01070218: u32 = 0x0107_0218;

const VECTOR_012004F0: u32 = 0x0120_04f0;

const DIVISOR_011F9410: u32 = 0x011f_9410;

const THIRTY_0101DB88: u32 = 0x0101_db88;

const THREE_01017718: u32 = 0x0101_7718;

const EFFECT_SET_UP_00BA3F90: u32 = 0x00ba_3f90;

const RENDERER_011F9508: u32 = 0x011f_9508;

const SHADER_PARAM_CONSTRUCT: u32 = 0x00b8_a9e0;

const SHADER_PARAM_INIT_CONSTANT_MAP: u32 = 0x00b8_ab10;

const SHADER_PARAM_CALL_00B8A8B0: u32 = 0x00b8_a8b0;

const EFFECT_CALL_00BA3B10: u32 = 0x00ba_3b10;

const EFFECT_CALL_00BA3B50: u32 = 0x00ba_3b50;

const EFFECT_CALL_00BA3BA0: u32 = 0x00ba_3ba0;

const EFFECT_CALL_00BA3C00: u32 = 0x00ba_3c00;

const EFFECT_CALL_00BA3C70: u32 = 0x00ba_3c70;

const TWO_TO_32_01099378: u32 = 0x0109_9378;

const CONSTANT_01013974: u32 = 0x0101_3974;

const CONSTANT_01013D84: u32 = 0x0101_3d84;

const EFFECT_DESTRUCT_00BA3D30: u32 = 0x00ba_3d30;

const VECTOR_DESTRUCT_00EC5FCE: u32 = 0x00ec_5fce;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

fn b056_engine(e: &mut Engine) {
    for target in [
        BORROW_RENDERED_TEXTURE,
        RETURN_RENDERED_TEXTURE,
        TEXTURE_SET_00BA37F0,
        SHADER_PARAM_SET_PIXEL_CONSTANT,
        EFFECT_SET_UP_00BA3F90,
        SHADER_PARAM_INIT_CONSTANT_MAP,
        SHADER_PARAM_CALL_00B8A8B0,
        EFFECT_CALL_00BA3B10,
        EFFECT_CALL_00BA3B50,
        EFFECT_CALL_00BA3BA0,
        EFFECT_CALL_00BA3C00,
        EFFECT_CALL_00BA3C70,
        EFFECT_DESTRUCT_00BA3D30,
        NI_FREE_00AA10F0,
        VECTOR_DESTRUCT_00EC5FCE,
        TEXTURE_DESTRUCT_00BA3A00,
        MEMORY_DEALLOCATE,
    ] {
        e.register(target, |_, _| Ret::default());
    }
    e.register(SHADER_MANAGER_CALL_00B54090, |_, _| {
        0x0e66_0000u32.into_ret()
    });
    e.register(ARRAY_SET_00BA3AA0, |e, a| {
        let word = e.mem.u32(a[2]);
        let elements = e.mem.u32(a[0] + 4);
        e.mem.set_u32(elements + 4 * a[1], word);
        Ret::default()
    });
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(SHADER_PARAM_CONSTRUCT, |_, a| a[0].into_ret());
    for page in [
        0x0120_0000u32,
        0x0120_2000,
        0x011f_9000,
        0x0107_0000,
        0x0101_d000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(0x0101_7000, 0x1000);
    e.map(0x0101_3000, 0x1000);
    e.map(0x0109_9000, 0x1000);
    e.map(0x011a_d000, 0x1000);
}

fn effect(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0xbc);
    let first = e.mem.alloc(0x18);
    let second = e.mem.alloc(0x18);
    e.mem.set_u32(this + 0x1c, first);
    e.mem.set_u32(this + 0x2c, second);
    this
}

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const NI_ALLOCATE_00AA13E0: u32 = 0x00aa_13e0;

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

const START_010BC3EC: u32 = 0x010b_c3ec;

const LOWEST_01094CF4: u32 = 0x0109_4cf4;

const HALF_01011588: u32 = 0x0101_1588;

const RTTI_012024C0: u32 = 0x0120_24c0;

const FIND_00653290: u32 = 0x0065_3290;

const CRT_SQRT_00EC6040: u32 = 0x00ec_6040;

const MEMBER_CONSTRUCT_00B57E70: u32 = 0x00b5_7e70;

const GEOMETRY_CONSTRUCT_00C1A660: u32 = 0x00c1_a660;

const ATTACH_PROPERTY: u32 = 0x0043_9410;

const PROPERTY_CONSTRUCT_00B57F90: u32 = 0x00b5_7f90;

const PREPARE_OBJECT: u32 = 0x00b5_7e30;

const ADDITIONAL_DATA_CONSTRUCT: u32 = 0x00ba_63e0;

const ADDITIONAL_DATA_SET_BLOCK_COUNT: u32 = 0x00a7_2ca0;

const ADDITIONAL_DATA_SET_BLOCK: u32 = 0x00a7_2bb0;

const ADDITIONAL_DATA_SET_STREAM: u32 = 0x00a7_26a0;

const GEOMETRY_DATA_00A67260: u32 = 0x00a6_7260;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

fn holder(e: &mut Engine, capacity: u16) -> u32 {
    let this = e.mem.alloc(0x28);
    let entries = e.mem.alloc(16 * u32::from(capacity) + 16);
    let words = e.mem.alloc(4 * u32::from(capacity) + 4);
    e.mem.set_u16(this + 0xc, capacity);
    e.mem.set_u32(this + 0x10, entries);
    e.mem.set_u32(this + 0x14, words);
    this
}

fn bound_rig(e: &mut Engine, found: bool) -> (u32, u32) {
    rig(e);
    for page in [0x0101_1000u32, 0x0109_4000, 0x010b_c000, 0x0120_2000] {
        e.map(page, 0x1000);
    }
    e.set_global(START_010BC3EC, 5.0e9f32);
    e.set_global(LOWEST_01094CF4, -2.0e9f32);
    e.set_global(HALF_01011588, 0.5f64);
    e.register(CRT_SQRT_00EC6040, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
        ..Ret::default()
    });
    let this = holder(e, 4);
    let entries = e.mem.u32(this + 0x10);
    for (i, point) in [[0.0f32, 0.0, 0.0], [6.0, 8.0, 0.0], [100.0, 100.0, -3.0e9]]
        .iter()
        .enumerate()
    {
        for (axis, value) in point.iter().enumerate() {
            e.mem
                .set_f32(entries + 16 * i as u32 + 4 * axis as u32, *value);
        }
    }
    e.mem.set_u16(this + 0xe, 3);
    let extra = e.mem.alloc(0x30);
    e.mem.set_f32(extra + 0x28, 1.0);
    e.mem.set_u32(this + 4, extra);
    let base_record = e.mem.alloc(8);
    let record = e.mem.alloc(8);
    e.mem.set_u32(record + 4, base_record);
    if found {
        e.mem.set_u32(base_record + 4, RTTI_012024C0);
    }
    let target = vobject(e, 8, &[(8, record)]);
    e.mem.set_u32(this, target);
    (this, target)
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::game_update::GAME_UPDATE)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn construct() {
    Diff::new(entry!(0x00bd_7120, bounded_effect::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            for target in [
                BASE_CONSTRUCT_00BD6EC0,
                ARRAY_SET_SIZE_00A90180,
                SET_UP_00BD6AE0,
                CALL_00B8BC20,
                VECTOR_CONSTRUCT_00EC782F,
            ] {
                e.register(target, |_, a| a[0].into_ret());
            }
            let this = e.mem.alloc(0xbc);
            e.mem.write(this, &[0xcc; 0xbc]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn resize() {
    Diff::new(entry!(0x00bd_6ae0, bounded_effect::resize(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let (this, _old) = array(e);
            args![this, 2u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_6ae0, bounded_effect::resize(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let (this, _old) = array(e);
            let block = e.mem.u32(this + 4);
            e.mem.write(block, &[7, 8]);
            args![this, 5u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_6ae0, bounded_effect::resize(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let (this, _old) = array(e);
            let block = e.mem.u32(this + 4);
            e.mem.write(block, &[7, 8]);
            args![this, 5u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_6ae0, bounded_effect::resize(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let (this, _old) = array(e);
            let block = e.mem.u32(this + 4);
            e.mem.write(block, &[7, 8]);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct_base() {
    Diff::new(entry!(0x00bd_6ec0, bounded_effect::construct_base(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = e.mem.alloc(0x68);
            e.mem.write(this, &[0xcc; 0x68]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn borrow() {
    Diff::new(entry!(0x00bd_6980, bounded_effect::borrow(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            let this = effect(e);
            let flags = e.mem.alloc(4);
            e.mem.set_u32(this + 0x5c, flags);
            e.mem.set_u8(flags + 3, 1);
            args![this, 0xdeadu32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_6980, bounded_effect::borrow(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            let this = effect(e);
            let flags = e.mem.alloc(4);
            e.mem.set_u32(this + 0x5c, flags);
            e.mem.set_u8(flags + 3, 0);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn release() {
    Diff::new(entry!(0x00bd_6a30, bounded_effect::release(Ptr)))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            let this = effect(e);
            let elements = e.mem.u32(this + 0x2c);
            for index in 2..6u32 {
                e.mem.set_u32(elements + 4 * index, 0x0e70_0000 + index);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn active() {
    Diff::new(entry!(0x00bd_6ab0, bounded_effect::active(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            let this = effect(e);
            e.mem.set_f32(this + 0x70, 0.5);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_6ab0, bounded_effect::active(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            let this = effect(e);
            e.mem.set_f32(this + 0x70, 0.5);
            e.set_global::<u8>(ENABLED_012023D4, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_6ab0, bounded_effect::active(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            let this = effect(e);
            e.set_global::<u8>(ENABLED_012023D4, 1);
            e.mem.set_f32(this + 0x70, 2.0);
            e.register(SHADER_MANAGER_CALL_00B54090, |_, _| Ret::default());
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update() {
    Diff::new(entry!(0x00bd_66c0, bounded_effect::update(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            let this = effect(e);
            let scene = e.mem.alloc(0x100);
            e.set_global::<u32>(SCENE_011F917C, scene);
            e.mem.set_f32(scene + 0xec, 2.0);
            e.mem.set_f32(scene + 0xf0, 5.0);
            for (offset, value) in [
                (0x6cu32, 1.0f32),
                (0x78, 2.0),
                (0x84, 3.0),
                (0x70, 4.0),
                (0x7c, 5.0),
                (0x88, 6.0),
            ] {
                e.mem.set_f32(scene + offset, value);
            }
            for (index, value) in [1.0f32, 0.5, 0.25].iter().enumerate() {
                e.set_global::<f32>(VECTOR_012004F0 + 4 * index as u32, *value);
            }
            e.set_global::<f32>(CONSTANT_012023E0, 7.0);
            e.set_global::<f32>(CONSTANT_01070218, -1.0e8);
            e.set_global::<f32>(THREE_01017718, 3.0);
            e.set_global::<f64>(THIRTY_0101DB88, 30.0);
            e.set_global::<f32>(DIVISOR_011F9410, 2.0);
            e.mem.set_f32(this + 0x68, 3.0);
            e.mem.set_f32(this + 0x6c, 1.0);
            e.mem.set_f32(this + 0x70, 9.0);
            e.mem.set_u32(this + 0x74, 2);
            e.mem.set_f32(this + 0x78, 120.0);
            let elements = e.mem.u32(this + 0x1c);
            e.mem.set_u32(elements + 8, 0x0e80_0000);
            e.mem.set_u32(elements + 0xc, 0x0e81_0000);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_66c0, bounded_effect::update(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            let this = effect(e);
            let scene = e.mem.alloc(0x100);
            e.set_global::<u32>(SCENE_011F917C, scene);
            e.mem.set_f32(scene + 0xec, 2.0);
            e.mem.set_f32(scene + 0xf0, 5.0);
            for (offset, value) in [
                (0x6cu32, 1.0f32),
                (0x78, 2.0),
                (0x84, 3.0),
                (0x70, 4.0),
                (0x7c, 5.0),
                (0x88, 6.0),
            ] {
                e.mem.set_f32(scene + offset, value);
            }
            for (index, value) in [1.0f32, 0.5, 0.25].iter().enumerate() {
                e.set_global::<f32>(VECTOR_012004F0 + 4 * index as u32, *value);
            }
            e.set_global::<f32>(CONSTANT_012023E0, 7.0);
            e.set_global::<f32>(CONSTANT_01070218, -1.0e8);
            e.set_global::<f32>(THREE_01017718, 3.0);
            e.set_global::<f64>(THIRTY_0101DB88, 30.0);
            e.set_global::<f32>(DIVISOR_011F9410, 2.0);
            e.mem.set_f32(this + 0x68, 3.0);
            e.mem.set_f32(this + 0x6c, 1.0);
            e.mem.set_f32(this + 0x70, 9.0);
            e.mem.set_f32(this + 0x78, 120.0);
            let elements = e.mem.u32(this + 0x1c);
            e.mem.set_u32(elements + 8, 0x0e80_0000);
            e.mem.set_u32(elements + 0xc, 0x0e81_0000);
            e.mem.set_u32(this + 0x74, 0);
            e.set_global::<f32>(DIVISOR_011F9410, 0.0);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_66c0, bounded_effect::update(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            let this = effect(e);
            let scene = e.mem.alloc(0x100);
            e.set_global::<u32>(SCENE_011F917C, scene);
            e.mem.set_f32(scene + 0xec, 2.0);
            e.mem.set_f32(scene + 0xf0, 5.0);
            for (offset, value) in [
                (0x6cu32, 1.0f32),
                (0x78, 2.0),
                (0x84, 3.0),
                (0x70, 4.0),
                (0x7c, 5.0),
                (0x88, 6.0),
            ] {
                e.mem.set_f32(scene + offset, value);
            }
            for (index, value) in [1.0f32, 0.5, 0.25].iter().enumerate() {
                e.set_global::<f32>(VECTOR_012004F0 + 4 * index as u32, *value);
            }
            e.set_global::<f32>(CONSTANT_012023E0, 7.0);
            e.set_global::<f32>(CONSTANT_01070218, -1.0e8);
            e.set_global::<f32>(THREE_01017718, 3.0);
            e.set_global::<f64>(THIRTY_0101DB88, 30.0);
            e.set_global::<f32>(DIVISOR_011F9410, 2.0);
            e.mem.set_f32(this + 0x68, 3.0);
            e.mem.set_f32(this + 0x6c, 1.0);
            e.mem.set_f32(this + 0x70, 9.0);
            e.mem.set_f32(this + 0x78, 120.0);
            let elements = e.mem.u32(this + 0x1c);
            e.mem.set_u32(elements + 8, 0x0e80_0000);
            e.mem.set_u32(elements + 0xc, 0x0e81_0000);
            e.set_global::<f32>(DIVISOR_011F9410, 0.0);
            e.mem.set_u32(this + 0x74, 1);
            e.set_global::<f32>(DIVISOR_011F9410, f32::NAN);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup() {
    Diff::new(entry!(0x00bd_6bb0, bounded_effect::setup(Ptr, Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            let slots: Vec<u32> = (0..0x40u32).map(|i| 0x0e91_0000 + 4 * i).collect();
            e.put_vtable(0x0e90_0000, &slots);
            let renderer = e.mem.alloc(4);
            e.mem.set_u32(renderer, 0x0e90_0000);
            e.set_global::<u32>(RENDERER_011F9508, renderer);
            e.register_double(0x0e91_0000 + 0xc8, move |_, _| renderer.into_ret());
            e.register(0x0e91_0000 + 0x8c, |_, _| 0x400u32.into_ret());
            e.register(0x0e91_0000 + 0x90, |_, _| 0x8000_0000u32.into_ret());
            e.set_global::<f32>(TWO_TO_32_01099378, 4_294_967_296.0);
            e.set_global::<f32>(CONSTANT_01013974, 1000.0);
            e.set_global::<f32>(CONSTANT_01013D84, 500.0);
            e.set_global::<f32>(CONSTANT_012023E0, 7.0);
            let this = effect(e);
            let owner = e.mem.alloc(0xc);
            let textures = e.mem.alloc(0x108);
            e.mem.set_u32(owner + 8, textures);
            for offset in [0x48u32, 0xcc, 0xd0, 0x104] {
                e.mem.set_u32(textures + offset, 0x0ea0_0000 + offset);
            }
            args![this, owner, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn append() {
    Diff::new(entry!(0x00bd_5d70, bounded_effect::append(Ptr, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = holder(e, 1);
            let entry = e.mem.alloc(16);
            for i in 0..4 {
                e.mem.set_u32(entry + 4 * i, 0x10 + i);
            }
            args![this, 0u32, 5u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_5d70, bounded_effect::append(Ptr, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = holder(e, 1);
            let entry = e.mem.alloc(16);
            for i in 0..4 {
                e.mem.set_u32(entry + 4 * i, 0x10 + i);
            }
            args![this, entry, 5u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_5d70, bounded_effect::append(Ptr, u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = holder(e, 1);
            let entry = e.mem.alloc(16);
            for i in 0..4 {
                e.mem.set_u32(entry + 4 * i, 0x10 + i);
            }
            e.mem.set_u16(this + 0xc, 0x101);
            e.mem.set_u16(this + 0xe, 0x101);
            args![this, entry, 5u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_center() {
    Diff::new(entry!(0x00bd_5dd0, bounded_effect::set_center(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = e.mem.alloc(0x28);
            let object = e.mem.alloc(0x40);
            e.mem.set_u32(this + 8, object);
            e.mem.set_u32(object + 0x24, 0x1c00 | 0x1);
            e.mem.set_u32(object + 0x38, 9);
            let words = e.mem.alloc(12);
            e.mem.set_u32(words + 8, 0x88);
            args![this, words].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_5dd0, bounded_effect::set_center(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let this = e.mem.alloc(0x28);
            let object = e.mem.alloc(0x40);
            e.mem.set_u32(this + 8, object);
            e.mem.set_u32(object + 0x24, 0x1c00 | 0x1);
            let words = e.mem.alloc(12);
            e.mem.set_u32(words + 8, 0x88);
            e.mem.set_u32(object + 0x38, 9);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update_bound() {
    Diff::new(entry!(0x00bd_5e40, bounded_effect::update_bound(Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this, _target) = bound_rig(e, true);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_5e40, bounded_effect::update_bound(Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this, _target) = bound_rig(e, false);
            let other = vobject(e, 8, &[]);
            e.register_double(FIND_00653290, move |_, _| other.into_ret());
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_5e40, bounded_effect::update_bound(Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this, _target) = bound_rig(e, false);
            e.register(FIND_00653290, |_, _| 0u32.into_ret());
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_5e40, bounded_effect::update_bound(Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this, _target) = bound_rig(e, false);
            e.register(FIND_00653290, |_, _| 0u32.into_ret());
            e.mem.set_u32(this + 4, 0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn clear() {
    Diff::new(entry!(0x00bd_6150, bounded_effect::clear(Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this, _target) = bound_rig(e, true);
            let entries = e.mem.u32(this + 0x10);
            e.mem.set_f32(entries + 0x18, 7.0);
            e.mem.set_u32(e.mem.u32(this + 0x14) + 4, 9);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct_entries() {
    for (kind, model, flag) in [(0u8, 2i32, 0u32), (1, 1, 1)] {
        Diff::new(
            entry!(0x00bd_6190, bounded_effect::construct_entries(Ptr, u32, u32, u32) -> Ptr),
        )
        .with(check)
        .setup(move |e, _| {
            rig(e);
            for page in [
                0x0101_1000u32,
                0x0109_4000,
                0x010b_c000,
                0x011f_9000,
                0x0120_2000,
            ] {
                e.map(page, 0x1000);
            }
            e.set_global(SHADER_MODEL_011F91C0, model);
            for target in [
                MEMBER_CONSTRUCT_00B57E70,
                ATTACH_PROPERTY,
                PREPARE_OBJECT,
                ADDITIONAL_DATA_SET_BLOCK_COUNT,
                ADDITIONAL_DATA_SET_BLOCK,
                ADDITIONAL_DATA_SET_STREAM,
                GEOMETRY_DATA_00A67260,
            ] {
                e.register(target, |_, _| Ret::default());
            }
            e.register(NI_ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
            let constructor = if kind == 1 {
                0x00c1_a480
            } else {
                GEOMETRY_CONSTRUCT_00C1A660
            };
            e.register(constructor, |e, a| {
                e.mem.set_u32(a[0], REFERENCE_VTABLE);
                let data = e.mem.alloc(0x40);
                e.mem.set_u32(a[0] + 0xb8, data);
                a[0].into_ret()
            });
            e.register_double(PROPERTY_CONSTRUCT_00B57F90, move |e, a| {
                e.mem.set_u32(a[0], REFERENCE_VTABLE);
                e.mem.set_u32(a[0] + 0x20, if flag == 0 { 4 } else { 0 });
                e.mem.set_u32(a[0] + 0x38, 0x3838);
                a[0].into_ret()
            });
            e.register(ADDITIONAL_DATA_CONSTRUCT, |_, a| a[0].into_ret());
            let source = object(e, 0);
            e.mem.set_u32(source + 8, 0x88);
            e.mem.set_u8(source + 0xc, kind);
            e.mem.set_u32(source + 0x10, 0x1010);
            e.mem.set_u32(source + 0x14, 3);
            let texture = object(e, 0);
            e.mem.set_u32(source + 0x18, texture);
            e.mem.set_u32(source + 0x1c, 0x1c1c);
            e.mem.set_u32(source + 0x20, 0x2020);
            e.mem.set_u32(source + 0x24, 0x2424);
            e.mem.set_u16(source + 0x2c, 2);
            e.mem.set_u8(source + 0x30, 1 - kind);
            let this = e.mem.alloc(0x28);
            args![this, source, 7u32, flag].to_vec()
        })
        .run()
        .assert_same();
    }
}
#[test]
fn destroy_entries() {
    Diff::new(entry!(0x00bd_6570, bounded_effect::destroy_entries(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
            let this = e.mem.alloc(0x28);
            let owner = vobject(e, 8, &[]);
            let geometry = object(e, 1);
            e.mem.set_u32(geometry + 0x18, owner);
            let held: Vec<u32> = (0..2).map(|_| object(e, 1)).collect();
            e.mem.set_u32(this, geometry);
            e.mem.set_u32(this + 4, held[0]);
            e.mem.set_u32(this + 8, held[1]);
            e.mem.set_u32(this + 0x14, 0x1414);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}

use super::branch::vobject;

#[test]
fn destroy_base() {
    Diff::new(entry!(0x00bd_6f30, bounded_effect::destroy_base(Ptr)))
        .with(check)
        .setup(move |e, _| {
            b056_engine(e);
            let this = effect(e);
            let block = e.mem.alloc(8);
            e.mem.set_u32(this + 0x5c, block);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy() {
    Diff::new(entry!(0x00bd_6fc0, bounded_effect::destroy(Ptr)))
        .with(check)
        .setup(move |e, _| {
            b056_engine(e);
            let this = effect(e);
            let slots = e.mem.u32(this + 0x1c);
            for i in [0, 2, 3] {
                let item = vobject(e, 8, &[]);
                e.mem.set_u32(slots + 4 * i, item);
            }
            vec![this]
        })
        .run()
        .assert_same();
}
