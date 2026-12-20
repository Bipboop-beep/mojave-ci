const RECTANGLE_WIDTH_010162C0: u32 = 0x0101_62c0;

const RECTANGLE_HEIGHT_0104A494: u32 = 0x0104_a494;

const SHADER_PARAM_00B8A7E0: u32 = 0x00b8_a7e0;

const RETURN_RENDERED_TEXTURE_00B6DA10: u32 = 0x00b6_da10;

const NI_FREE_00AA10F0: u32 = 0x00aa_10f0;

const DELETE: u32 = 0x0ef0_0000;

const NAME: u32 = 0x0ef2_0008;

const DATA_OF_ELEMENTS: u32 = 0x0ef3_0000;
use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{image_manager, SHADER};

use std::cell::RefCell;
use std::rc::Rc;
const TLS_CONTEXT: u32 = 0x2b4;

const CONTEXT_IMAGE_SPACE: u32 = 0x27;

const INITIALIZED: u32 = 0x1e4;

const SET_UP_00B94520: u32 = 0x00b9_4520;

const INIT_GEOMETRY: u32 = 0x00b8_c170;

const SETUP_EFFECTS: u32 = 0x00b8_b360;

const SET_UP_00B8AD70: u32 = 0x00b8_ad70;

const INIT_CONSTANT_MAP: u32 = 0x00b8_ab10;

const VALUE_01017870: u32 = 0x0101_7870;

const MAKE_00B6E110: u32 = 0x00b6_e110;

const OBJECT_011F91A8: u32 = 0x011f_91a8;

const OBJECT_011F4748: u32 = 0x011f_4748;

fn rig(e: &mut Engine) {
    e.map(0x011f_4000, 0x6000);
    e.map(0x0101_7000, 0x1000);
    e.set_global(OBJECT_011F91A8, 0x0f00_1000u32);
    e.set_global(OBJECT_011F4748, 0x0f00_2000u32);

    e.set_global(VALUE_01017870, 0x7f80_0001u32);
    for addr in [
        SET_UP_00B94520,
        INIT_GEOMETRY,
        SETUP_EFFECTS,
        INIT_CONSTANT_MAP,
        SET_UP_00B8AD70,
    ] {
        e.register(addr, |e, _| {
            let tls = e.tls();
            assert_eq!(e.mem.u32(tls + TLS_CONTEXT), CONTEXT_IMAGE_SPACE);
            Ret::default()
        });
    }
    e.register(MAKE_00B6E110, |_, _| 0x0f00_3000u32.into_ret());
}

const HALF_01016248: u32 = 0x0101_6248;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const NI_ALLOCATE: u32 = 0x00aa_13e0;

const ARRAY_SET_00BA3AA0: u32 = 0x00ba_3aa0;

const CONSTRUCT_00BA4640: u32 = 0x00ba_4640;

const SET_UP_MANAGED: [(u32, u32, u32); 20] = [
    (0x68, 0x00c0_5680, 0xd),
    (0x68, 0x00bd_93d0, 0x2),
    (0x7c, 0x00c0_3810, 0x8),
    (0x70, 0x00ba_d500, 0x1),
    (0x7c, 0x00c0_5420, 0x0),
    (0xc8, 0x00c0_4d20, 0x3),
    (0x58, 0x00bb_8900, 0xa),
    (0x58, 0x00bc_0600, 0xb),
    (0xbc, 0x00bd_7120, 0x4),
    (0x78, 0x00c0_49c0, 0xc),
    (0x88, 0x00ba_4880, 0x7),
    (0xd4, 0x00b5_a590, 0x5),
    (0x74, 0x00b5_a410, 0x6),
    (0x58, 0x00ba_a160, 0xe),
    (0x64, 0x00c0_4600, 0xf),
    (0xbc, 0x00ba_15e0, 0x1f),
    (0x74, 0x00ba_02f0, 0x20),
    (0x2bc, 0x00b9_b830, 0x21),
    (0x68, 0x00c0_33c0, 0x9),
    (0x58, 0x00bb_9180, 0x1e),
];

const SET_UP_NI: [(u32, u32, u32); 78] = [
    (0xd0, 0x00b8_efa0, 0x22),
    (0xd0, 0x00b8_f010, 0x23),
    (0xd0, 0x00b8_f660, 0x24),
    (0xd0, 0x00b8_f520, 0x25),
    (0xd0, 0x00b8_efa0, 0x26),
    (0xd0, 0x00b8_f1b0, 0x27),
    (0xd0, 0x00b8_f360, 0x28),
    (0xd0, 0x00b9_2180, 0x29),
    (0xd0, 0x00b8_d330, 0x2a),
    (0xd0, 0x00b8_d850, 0x2b),
    (0xd0, 0x00b8_fea0, 0x2c),
    (0xd0, 0x00b8_d5b0, 0x2d),
    (0xd0, 0x00b8_d700, 0x2e),
    (0xd4, 0x00b9_22d0, 0x2f),
    (0xd0, 0x00b8_ee20, 0x32),
    (0xd0, 0x00b8_f7e0, 0x33),
    (0xd0, 0x00b8_fd40, 0x34),
    (0xd0, 0x00b9_17c0, 0x30),
    (0xd0, 0x00b9_1900, 0x31),
    (0xd0, 0x00b9_1b80, 0x35),
    (0xd0, 0x00b8_f930, 0x36),
    (0xd0, 0x00b8_fa80, 0x37),
    (0xd0, 0x00b8_fbe0, 0x38),
    (0xd0, 0x00b8_bea0, 0x39),
    (0xd0, 0x00b8_fff0, 0x3a),
    (0xd0, 0x00b9_0190, 0x3b),
    (0xd0, 0x00b9_0330, 0x3c),
    (0xd0, 0x00b9_0520, 0x3d),
    (0xd0, 0x00b9_06b0, 0x3e),
    (0xd0, 0x00b9_0830, 0x3f),
    (0xd0, 0x00b9_09c0, 0x40),
    (0xd0, 0x00b9_0b50, 0x41),
    (0xd0, 0x00b9_1000, 0x43),
    (0xd0, 0x00b9_11a0, 0x42),
    (0xd0, 0x00b9_1340, 0x45),
    (0xd0, 0x00b9_14e0, 0x44),
    (0xd0, 0x00b9_0ce0, 0x46),
    (0xd0, 0x00b9_0e70, 0x47),
    (0xd0, 0x00b9_1680, 0x48),
    (0xd0, 0x00b8_bce0, 0x49),
    (0xd0, 0x00b9_2500, 0x4b),
    (0xd0, 0x00b9_1a40, 0x4c),
    (0xd0, 0x00b8_d990, 0x4e),
    (0xd0, 0x00b8_dae0, 0x4f),
    (0xd0, 0x00b8_dc30, 0x50),
    (0xd0, 0x00b8_dd80, 0x51),
    (0xd0, 0x00b8_ded0, 0x52),
    (0xd0, 0x00b8_e020, 0x53),
    (0xd0, 0x00b8_e170, 0x54),
    (0xd0, 0x00b8_e2c0, 0x55),
    (0xd0, 0x00b8_e460, 0x56),
    (0xd0, 0x00b8_e600, 0x57),
    (0xd0, 0x00b8_e7a0, 0x58),
    (0xd0, 0x00b8_e940, 0x59),
    (0xd0, 0x00b8_eae0, 0x5a),
    (0xd0, 0x00b8_ec80, 0x5b),
    (0xd0, 0x00b9_32d0, 0x5d),
    (0xd0, 0x00b9_3600, 0x5e),
    (0xd0, 0x00b9_3950, 0x5f),
    (0xd0, 0x00b9_3aa0, 0x60),
    (0xd0, 0x00b9_3bf0, 0x61),
    (0xd0, 0x00b9_3d40, 0x62),
    (0xd0, 0x00b9_3e90, 0x63),
    (0xd0, 0x00b9_3fe0, 0x64),
    (0xd0, 0x00b9_4130, 0x65),
    (0xd0, 0x00b9_4280, 0x66),
    (0xd0, 0x00b9_32d0, 0x67),
    (0xd0, 0x00b9_43d0, 0x68),
    (0xd0, 0x00b9_2690, 0x69),
    (0xd0, 0x00b9_27e0, 0x6a),
    (0xd0, 0x00b9_2930, 0x6b),
    (0xd0, 0x00b9_2a80, 0x6c),
    (0xd0, 0x00b9_2bd0, 0x6d),
    (0xd0, 0x00b9_2d90, 0x6e),
    (0xd0, 0x00b9_2ee0, 0x6f),
    (0xd0, 0x00b9_3030, 0x70),
    (0xd0, 0x00b9_3180, 0x71),
    (0xd0, 0x00b9_1cf0, 0x72),
];

const SET_UP_NI_ARRAY: [(u32, u32); 2] = [(0x00b9_1e40, 0x73), (0x00b8_c070, 0x4d)];

const EFFECTS: u32 = 0x8;

const EFFECTS_SIZE: u32 = 0xe;

const EFFECTS_COUNT: u32 = 0x10;

const VTABLE: u32 = 0x0e50_0000;

const SLOT_20: u32 = 0x0e51_0020;

const SLOT_24: u32 = 0x0e51_0024;

const SLOT_120: u32 = 0x0e51_0120;

fn set_up_00b94520_rig(e: &mut Engine, ni_objects: bool) -> (u32,) {
    let mut slots = vec![0u32; 0x49];
    slots[0x20 / 4] = SLOT_20;
    slots[0x24 / 4] = SLOT_24;
    slots[0x120 / 4] = SLOT_120;
    e.put_vtable(VTABLE, &slots);
    for addr in [SLOT_20, SLOT_24, SLOT_120] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    if ni_objects {
        e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    } else {
        e.register(NI_ALLOCATE, |_, _| Ret::default());
    }
    let constructors = SET_UP_MANAGED
        .iter()
        .map(|c| c.1)
        .chain(SET_UP_NI.iter().map(|c| c.1))
        .chain(SET_UP_NI_ARRAY.iter().map(|c| c.0))
        .chain([CONSTRUCT_00BA4640]);
    for addr in constructors {
        e.register(addr, |e, a| {
            e.mem.set_u32(a[0], VTABLE);
            a[0].into_ret()
        });
    }

    e.register(ARRAY_SET_00BA3AA0, |e, a| {
        let block = e.mem.u32(a[0] + 4);
        let word = e.mem.u32(a[2]);
        e.mem.set_u32(block + 4 * a[1], word);
        Ret::default()
    });
    let this = e.mem.alloc(0x20);
    let block = e.mem.alloc(4 * 0x80);
    e.mem.set_u32(this + EFFECTS, block);
    (this,)
}

const IMAGE_SPACE_TEXTURE_DESTRUCT_00BA3A00: u32 = 0x00ba_3a00;

const TEXTURE_SET_00BA37A0: u32 = 0x00ba_37a0;

const EFFECT_SET_TEXTURE_00BA3CB0: u32 = 0x00ba_3cb0;

fn manager(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x320);
    for offset in (0..0x320).step_by(4) {
        e.mem.set_u32(this + offset, 0xdead_beef);
    }
    this
}

fn with_effects(e: &mut Engine, size: u16) -> (u32, u32) {
    let this = manager(e);
    let block = e.mem.alloc(4 * 0x74);
    e.mem.set_u32(this + EFFECTS, block);
    e.mem.set_u16(this + EFFECTS_SIZE, size);
    e.mem.set_u16(this + EFFECTS_COUNT, 2);
    (this, block)
}

fn effect(e: &mut Engine) -> u32 {
    let vtable = e.mem.alloc(0x40);
    for slot in (0..0x40).step_by(4) {
        e.mem.set_u32(vtable + slot, 0x0f00_1000 + slot);
        e.register(0x0f00_1000 + slot, |_, _| Ret::default());
    }
    let object = e.mem.alloc(0xa0);
    e.mem.set_u32(object, vtable);
    object
}

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const SCREEN_ELEMENTS_DATA_CONSTRUCT: u32 = 0x00a8_81e0;

const SCREEN_ELEMENTS_CONSTRUCT: u32 = 0x00a8_7810;

const SCREEN_ELEMENTS_DATA_INSERT: u32 = 0x00a8_7ae0;

const SCREEN_ELEMENTS_DATA_SET_RECTANGLE: u32 = 0x00a8_8020;

const SCREEN_ELEMENTS_DATA_SET_TEXTURES: u32 = 0x00a8_8130;

const SCREEN_ELEMENTS_DATA_UPDATE_BOUND: u32 = 0x00a8_7900;

const SET_NAME_00A5B950: u32 = 0x00a5_b950;

const UPDATE_PROPERTIES: u32 = 0x00a5_a040;

const UPDATE_00A59C60: u32 = 0x00a5_9c60;

const MAKE_FIXED_STRING_00A5B690: u32 = 0x00a5_b690;

const NULL_NAME_0109B220: u32 = 0x0109_b220;

const RECTANGLE_X_01012054: u32 = 0x0101_2054;

const CAMERA_011F917C: u32 = 0x011f_917c;

const PROJECT_00B59D30: u32 = 0x00b5_9d30;

const CRT_SQRT: u32 = 0x00ec_6040;

const REQUEST_00B8B000: u32 = 0x00b8_b000;

const REQUEST_00B8B0D0: u32 = 0x00b8_b0d0;

const SET_FLAG_00B8B270: u32 = 0x00b8_b270;

const IMAGE_SPACE_TEXTURE_SET_00BA37F0: u32 = 0x00ba_37f0;

const IMAGE_SPACE_TEXTURE_SET_00BA37A0: u32 = 0x00ba_37a0;

const IMAGE_SPACE_TEXTURE_DESTRUCTOR: u32 = 0x00ba_3a00;

const EFFECT_SET_TEXTURE: u32 = 0x00ba_3cb0;

const MINUS_TWO_0106D4C8: u32 = 0x0106_d4c8;

fn n012_rig(e: &mut Engine) {
    e.map(0x011f_9000, 0x1000);
    e.map(0x0120_2000, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.map(0x0106_d000, 0x1000);
    e.map(0x0109_b000, 0x1000);
}

fn camera_and_point(e: &mut Engine) -> u32 {
    let camera = e.mem.alloc(0x100);
    for (k, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
        e.mem.set_f32(camera + 0x8c + 4 * k as u32, *v);
    }
    e.mem.set_u32(CAMERA_011F917C, camera);
    e.register(CRT_SQRT, |_, a| {
        let v = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        v.sqrt().into_ret()
    });
    let point = e.mem.alloc(0xc);
    for (k, v) in [4.0f32, 6.0, 15.0].iter().enumerate() {
        e.mem.set_f32(point + 4 * k as u32, *v);
    }
    point
}

fn render_rig(e: &mut Engine) -> (u32, u32) {
    for addr in [
        IMAGE_SPACE_TEXTURE_SET_00BA37F0,
        IMAGE_SPACE_TEXTURE_SET_00BA37A0,
        IMAGE_SPACE_TEXTURE_DESTRUCTOR,
        EFFECT_SET_TEXTURE,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(0x0f00_0004, |e, _| {
        let tls = e.tls();
        assert_eq!(e.mem.u32(tls + TLS_CONTEXT), CONTEXT_IMAGE_SPACE);
        Ret::default()
    });
    e.put_vtable(0x0f00_2000, &[0, 0x0f00_0004]);
    let effect = e.mem.alloc(0x60);
    e.mem.set_u32(effect, 0x0f00_2000);
    let this = e.mem.alloc(0x200);
    let table = e.mem.alloc(0x10);
    e.mem.set_u32(table + 4, effect);
    e.mem.set_u32(this + 8, table);
    e.mem.set_u32(this + 0x1f0, 0x1f0);
    e.mem.set_u32(this + 0x1f8, 0x1f8);
    let tls = e.tls();
    e.mem.set_u32(tls + TLS_CONTEXT, 3);
    (this, effect)
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::game_update::GAME_UPDATE)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn initialize() {
    Diff::new(entry!(0x00b9_77d0, image_manager::initialize(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let tls = e.tls();
            e.mem.set_u32(tls + TLS_CONTEXT, 9);
            let this = e.mem.alloc(0x320);
            for offset in (0..0x320).step_by(4) {
                e.mem.set_u32(this + offset, 0xdead_beef);
            }
            e.mem.set_u8(this + INITIALIZED, 0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_77d0, image_manager::initialize(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let tls = e.tls();
            e.mem.set_u32(tls + TLS_CONTEXT, 9);
            let this = e.mem.alloc(0x320);
            for offset in (0..0x320).step_by(4) {
                e.mem.set_u32(this + offset, 0xdead_beef);
            }
            e.mem.set_u8(this + INITIALIZED, 0);
            e.mem.set_u8(this + INITIALIZED, 1);
            e.mem.set_u32(this + 0x318, 0x55);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn reset() {
    Diff::new(entry!(0x00b8_ad70, image_manager::reset()))
        .with(check)
        .setup(|e, _| {
            e.map(0x0101_6000, 0x18000);
            e.map(0x011f_f000, 0x1000);
            e.mem.write(0x011f_f940, &[0xee; 0x94]);
            e.set_global::<u32>(HALF_01016248, 0x7f80_0005);
            let sources = [
                0x0101_8f98u32,
                0x0102_2154,
                0x0102_212c,
                0x0101_6088,
                0x0102_1c9c,
                0x0101_df44,
                0x0101_8238,
                0x0102_d934,
                0x0101_84f4,
                0x0102_d930,
                0x0102_d92c,
            ];
            for (index, source) in sources.iter().enumerate() {
                e.set_global::<f32>(*source, 10.0 + index as f32);
            }
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn build_effects() {
    Diff::new(entry!(0x00b9_4520, image_manager::build_effects(Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this,) = set_up_00b94520_rig(e, true);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_4520, image_manager::build_effects(Ptr)))
        .with(check)
        .setup(|e, _| {
            let (this,) = set_up_00b94520_rig(e, false);
            let block = e.mem.u32(this + EFFECTS);
            let object = e.mem.alloc(0x100);
            e.mem.set_u32(object, VTABLE);
            for index in 0..0x80u32 {
                e.mem.set_u32(block + 4 * index, object + 0x6c);
            }
            e.mem.set_u16(this + EFFECTS_SIZE, 0x80);
            e.mem.set_u16(this + EFFECTS_COUNT, 0x80);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn render_second() {
    for present in [false, true] {
        Diff::new(entry!(
            0x00b8_c830,
            image_manager::render_second(Ptr, u32, u32, u32, u32, u32, u32)
        ))
        .with(check)
        .setup(move |e, _| {
            let object = if present { effect(e) } else { 0 };
            let this = manager(e);
            for addr in [
                TEXTURE_SET_00BA37A0,
                EFFECT_SET_TEXTURE_00BA3CB0,
                0x0f00_1004,
                IMAGE_SPACE_TEXTURE_DESTRUCT_00BA3A00,
            ] {
                e.register(addr, |_, _| {
                    assert_eq!(
                        engine_core::native_draw::pass_now(),
                        Some(engine_core::native_draw::Pass::ImageSpace)
                    );
                    Ret::default()
                });
            }
            args![this, object, 0xeu32, 0x33u32, 0x44u32, 0x55u32, 0x66u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
#[test]
fn render_indexed() {
    Diff::new(entry!(
        0x00b9_7550,
        image_manager::render_indexed(Ptr, u32, u32, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let tls = e.tls();
        e.mem.set_u32(tls + TLS_CONTEXT, 9);
        e.register(TEXTURE_SET_00BA37A0, |_, _| Ret::default());
        e.register(EFFECT_SET_TEXTURE_00BA3CB0, |_, _| Ret::default());
        e.register(IMAGE_SPACE_TEXTURE_DESTRUCT_00BA3A00, |_, _| Ret::default());
        let (this, block) = with_effects(e, 0x74);
        let object = effect(e);
        e.mem.set_u32(block + 4 * 7, object);
        e.mem.set_u8(this + 0x1fc, 0);
        e.mem.set_u32(this + 0x1f0, 0x1f0);
        args![this, 7u32, 0x22u32, 0x33u32, 0x44u32, 0x55u32, 0x66u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_7550,
        image_manager::render_indexed(Ptr, u32, u32, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let seen = e.mem.alloc(4);
        let mark = move |e: &mut Engine, _: &[u32]| {
            let pass = engine_core::native_draw::pass_now().map_or(0, |p| p.index() as u32 + 1);
            let sum = e.mem.u32(seen) * 8 + pass;
            e.mem.set_u32(seen, sum);
            Ret::default()
        };
        e.register_double(TEXTURE_SET_00BA37A0, mark);
        e.register(EFFECT_SET_TEXTURE_00BA3CB0, |_, _| Ret::default());
        e.register(IMAGE_SPACE_TEXTURE_DESTRUCT_00BA3A00, |_, _| Ret::default());
        let (this, block) = with_effects(e, 0x74);
        let object = effect(e);
        e.register_double(0x0f00_1004, mark);
        e.mem.set_u32(block + 4 * 7, object);
        e.mem.set_u8(this + 0x1fc, 0);
        e.mem.set_u32(this + 0x1f0, 0x1f0);
        args![this, 7u32, 0x22u32, 0x33u32, 0x44u32, 0x55u32, 0x66u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn endian() {
    Diff::new(entry!(0x00b8_ad00, image_manager::endian(Ptr)))
        .with(check)
        .setup(|e, _| {
            n012_rig(e);
            let this = e.mem.alloc(0x98);
            for k in 0..0x26u32 {
                e.mem.set_u32(this + 4 * k, 0x0102_0300 + k);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn project() {
    Diff::new(entry!(0x00b8_b1c0, image_manager::project(u32, u32, u32)))
        .with(check)
        .setup(|e, _| {
            n012_rig(e);
            e.register(PROJECT_00B59D30, |e, a| {
                assert_eq!(e.mem.u32(a[2]), a[1]);
                Ret::default()
            });
            args![0u32, 0x100u32, 0x200u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_parameters() {
    Diff::new(entry!(
        0x00b8_b8d0,
        image_manager::set_parameters(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n012_rig(e);
        let point = camera_and_point(e);
        e.register(REQUEST_00B8B0D0, |_, _| Ret::default());
        let this = e.mem.alloc(0x2f0);
        args![this, 0.5f32, 3u32, 2.0f32, point].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn set_distance() {
    Diff::new(entry!(
        0x00b8_bb70,
        image_manager::set_distance(u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n012_rig(e);
        let point = camera_and_point(e);
        e.register(REQUEST_00B8B0D0, |_, _| Ret::default());
        let _this = e.mem.alloc(0x2f0);
        let out = e.mem.alloc(8);
        args![0u32, point, out].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn depth_blur() {
    Diff::new(entry!(
        0x00b8_b7d0,
        image_manager::depth_blur(Ptr, u32, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n012_rig(e);
        let point = camera_and_point(e);
        e.register(REQUEST_00B8B0D0, |_, _| Ret::default());
        let this = e.mem.alloc(0x2f0);
        let _out = e.mem.alloc(8);
        e.register(PROJECT_00B59D30, |e, a| {
            e.mem.set_f32(a[1], 0.25);
            e.mem.set_f32(a[1] + 4, 0.75);
            e.mem.set_f32(a[2], 100.0);
            Ret::default()
        });
        args![this, 1.0f32, 9u32, 5.0f32, 20.0f32, point].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn radial_blur() {
    Diff::new(entry!(
        0x00b8_b760,
        image_manager::radial_blur(Ptr, u32, u32, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n012_rig(e);
        let point = camera_and_point(e);
        e.register(REQUEST_00B8B0D0, |_, _| Ret::default());
        let this = e.mem.alloc(0x2f0);
        let _out = e.mem.alloc(8);
        e.register(PROJECT_00B59D30, |e, a| {
            e.mem.set_f32(a[1], 0.25);
            e.mem.set_f32(a[1] + 4, 0.75);
            e.mem.set_f32(a[2], 100.0);
            Ret::default()
        });
        e.register(REQUEST_00B8B000, |_, _| Ret::default());
        args![this, 1.0f32, 2.0f32, 3.0f32, 4.0f32, 5.0f32, point].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn set_flags() {
    Diff::new(entry!(0x00b8_bc80, image_manager::set_flags(Ptr)))
        .with(check)
        .setup(|e, _| {
            n012_rig(e);
            e.register_double(SET_FLAG_00B8B270, |e, a| {
                let v = e.mem.u8(a[2]);
                Ret {
                    eax: u32::from(v),
                    ..Ret::default()
                }
            });
            let this = e.mem.alloc(0x200);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn render_effect() {
    Diff::new(entry!(
        0x00b8_c730,
        image_manager::render_effect(Ptr, u32, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n012_rig(e);
        let (this, _effect) = render_rig(e);
        args![this, 1u32, 0xaau32, 0x7e7eu32, 0xbbu32, 0xccu32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b8_c730,
        image_manager::render_effect(Ptr, u32, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n012_rig(e);
        let (this, _effect) = render_rig(e);
        args![this, 0u32, 0xaau32, 0x7e7eu32, 0xbbu32, 0xccu32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn render_indexed_pair() {
    for index in [0u32, 1] {
        Diff::new(entry!(
            0x00b9_75f0,
            image_manager::render_indexed_pair(Ptr, u32, u32, u32, u32, u32, u32)
        ))
        .with(check)
        .setup(move |e, _| {
            n012_rig(e);
            let (this, _effect) = render_rig(e);
            e.mem.set_u8(this + 0x1fc, 1);
            args![this, index, 0xaau32, 0x11u32, 0x22u32, 0xbbu32, 0xccu32].to_vec()
        })
        .run()
        .assert_same();
    }
}
#[test]
fn partial_screen() {
    Diff::new(entry!(
        0x00b8_c3b0,
        image_manager::partial_screen(Ptr, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        n012_rig(e);
        e.mem.set_f32(RECTANGLE_X_01012054, -1.0);
        e.mem.set_f64(MINUS_TWO_0106D4C8, -2.0);
        e.mem.set_u32(NULL_NAME_0109B220, 0x0e0e);
        e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
            let v = e.mem.u32(a[0]) + 1;
            e.mem.set_u32(a[0], v);
            v.into_ret()
        });
        e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
            let v = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], v);
            v.into_ret()
        });
        e.register(SCREEN_ELEMENTS_DATA_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 4, 1);
            a[0].into_ret()
        });
        e.register(SCREEN_ELEMENTS_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 0xb8, a[1]);
            a[0].into_ret()
        });
        for addr in [
            SCREEN_ELEMENTS_DATA_INSERT,
            SCREEN_ELEMENTS_DATA_SET_RECTANGLE,
            SCREEN_ELEMENTS_DATA_SET_TEXTURES,
            SCREEN_ELEMENTS_DATA_UPDATE_BOUND,
            SET_NAME_00A5B950,
            UPDATE_PROPERTIES,
            UPDATE_00A59C60,
        ] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register(MAKE_FIXED_STRING_00A5B690, |_, _| 0x0e0eu32.into_ret());
        let this = e.mem.alloc(0x200);
        let result = e.mem.alloc(4);
        args![this, 0.5f32, 0.25f32, result].to_vec()
    })
    .run()
    .assert_same();
}

fn geometry_rig(e: &mut Engine, allocate: bool) {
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
    e.register(DELETE, |_, _| Ret::default());
    e.put_vtable(VTABLE, &[0, DELETE]);
    e.register_double(NI_ALLOCATE, move |e, a| {
        if allocate {
            let block = e.mem.alloc(a[0]);
            e.mem.set_u32(block, VTABLE);
            block.into_ret()
        } else {
            0u32.into_ret()
        }
    });
    e.register(SCREEN_ELEMENTS_DATA_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(SCREEN_ELEMENTS_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0] + 0xb8, DATA_OF_ELEMENTS);
        a[0].into_ret()
    });
    for addr in [
        SCREEN_ELEMENTS_DATA_INSERT,
        SCREEN_ELEMENTS_DATA_SET_RECTANGLE,
        SCREEN_ELEMENTS_DATA_SET_TEXTURES,
        SCREEN_ELEMENTS_DATA_UPDATE_BOUND,
        SET_NAME_00A5B950,
        UPDATE_PROPERTIES,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(UPDATE_00A59C60, |e, a| {
        assert_eq!(e.mem.u32(a[1]), 0);
        assert_eq!(e.mem.bytes(a[1] + 4, 5), vec![0; 5]);
        Ret::default()
    });
    e.register(MAKE_FIXED_STRING_00A5B690, |_, _| NAME.into_ret());
    e.map(0x0101_2000, 0x5000);
    e.map(0x0104_a000, 0x1000);
    e.map(0x0109_b000, 0x1000);
    e.map(NAME - 8, 0x10);
    e.set_global::<f32>(RECTANGLE_X_01012054, -1.0);
    e.set_global::<f32>(RECTANGLE_WIDTH_010162C0, 2.0);
    e.set_global::<f32>(RECTANGLE_HEIGHT_0104A494, -2.0);
}
fn reference_doubles(e: &mut Engine) {
    e.register(0x0f00_2004, |_, _| Ret::default());
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let left = e.mem.u32(a[0]) - 1;
        e.mem.set_u32(a[0], left);
        left.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]) + 1;
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
}
fn counted(e: &mut Engine, count: u32) -> u32 {
    let vtable = e.mem.alloc(8);
    e.mem.set_u32(vtable + 4, 0x0f00_2004);
    let object = e.mem.alloc(8);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(object + 4, count);
    object
}
#[test]
fn init_geometry() {
    for allocate in [true, false] {
        Diff::new(entry!(0x00b8_c170, image_manager::init_geometry(Ptr)))
            .with(check)
            .setup(move |e, _| {
                geometry_rig(e, allocate);
                if !allocate {
                    e.map(0, 0x1000);
                }
                vec![e.mem.alloc(0x200)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn render_pair() {
    for (partial, present) in [(0, true), (1, true), (0, false)] {
        Diff::new(entry!(
            0x00b8_c980,
            image_manager::render_pair(Ptr, u32, u32, u32, u32, u32, u32)
        ))
        .with(check)
        .setup(move |e, _| {
            n012_rig(e);
            let (this, effect) = render_rig(e);
            e.mem.set_u8(this + 0x1fc, partial);
            let effect = if present { effect } else { 0 };
            vec![this, effect, 0xaa, 0x11, 0x22, 0xbb, 0xcc]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn destroy() {
    for initialized in [0, 1] {
        Diff::new(entry!(0x00b9_7690, image_manager::destroy(Ptr)))
            .with(check)
            .setup(move |e, _| {
                e.map(0x011f_9000, 0x1000);
                reference_doubles(e);
                e.set_global(OBJECT_011F91A8, 0x4100u32);
                for addr in [
                    ARRAY_SET_00BA3AA0,
                    SHADER_PARAM_00B8A7E0,
                    RETURN_RENDERED_TEXTURE_00B6DA10,
                    IMAGE_SPACE_TEXTURE_DESTRUCT_00BA3A00,
                    NI_FREE_00AA10F0,
                ] {
                    e.register(addr, |_, _| Ret::default());
                }
                let (this, _) = with_effects(e, 0);
                e.mem.set_u8(this + INITIALIZED, initialized);
                e.mem.set_u32(this + 0x318, 0x318);
                let held = counted(e, 1);
                for offset in [0x1f0u32, 0x1f4, 0x1f8, 0x200] {
                    e.mem.set_u32(this + offset, 0);
                }
                e.mem.set_u32(this + 0x1f4, held);
                vec![this]
            })
            .run()
            .assert_same();
    }
}
