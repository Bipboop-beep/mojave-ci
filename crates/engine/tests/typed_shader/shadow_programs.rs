use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{shadow_programs, SHADER};

const VERTEX_ENTRIES_011FEBD8: u32 = 0x011f_ebd8;

const PIXEL_ENTRIES_011FEC30: u32 = 0x011f_ec30;

const MEMORY_FREE: u32 = 0x00aa_4060;

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

pub(super) fn constant_entry(e: &mut Engine, enabled: bool) -> u32 {
    let entry = e.mem.alloc(0x38);
    e.mem.set_u8(entry + 8, u8::from(enabled));
    entry
}

pub(super) fn rig(e: &mut Engine, doubles: &[u32]) {
    for target in doubles {
        e.register(*target, |_, _| Ret::default());
    }
    for page in [
        0x0040_4000u32,
        0x0101_2000,
        0x0101_5000,
        0x0101_7000,
        0x0101_a000,
        0x0101_e000,
        0x0102_0000,
        0x0104_e000,
        0x010a_d000,
        0x010a_f000,
        0x011a_9000,
        0x011a_d000,
        0x011f_4000,
        0x011f_9000,
        0x011f_a000,
        0x011f_c000,
        0x011f_d000,
        0x011f_e000,
        0x011f_f000,
        0x0126_f000,
    ] {
        e.map(page, 0x1000);
    }
    for index in 0..22 {
        let entry = constant_entry(e, true);
        e.set_global(VERTEX_ENTRIES_011FEBD8 + 4 * index, entry);
        let entry = constant_entry(e, true);
        e.set_global(PIXEL_ENTRIES_011FEC30 + 4 * index, entry);
    }
}

const ONE_01012070: u32 = 0x0101_2070;

const RENDERING_PASS_011F91E0: u32 = 0x011f_91e0;

const VEC3_TRANSFORM_COORD: u32 = 0x00ee_6df8;

const CAMERA_OBJECT_011F91C8: u32 = 0x011f_91c8;

const NINE_01050C98: u32 = 0x0105_0c98;

const NINETY_NINE_010AF450: u32 = 0x010a_f450;

const THIRTY_01018F5C: u32 = 0x0101_8f5c;

fn rendering_with_lights(e: &mut Engine, count: u8) -> Vec<u32> {
    let camera = e.mem.alloc(0x1f0);
    set_floats(e, camera + 0x1e4, &[1.0, 1.0, 1.0]);
    e.set_global(CAMERA_OBJECT_011F91C8, camera);
    let lights: Vec<u32> = (0..u32::from(count))
        .map(|index| {
            let values = e.mem.alloc(0xe4);
            set_floats(e, values + 0x8c, &[index as f32, 0.0, 0.0]);
            e.mem
                .set_f32(values + 0xc4, if index == 1 { 0.73 } else { 1.21 });
            set_floats(e, values + 0xd4, &[1.03, 2.17, 4.23]);
            e.mem.set_f32(values + 0xe0, 8.0);
            let light = e.mem.alloc(0x100);
            e.mem.set_u32(light + 0xf8, values);
            e.mem.set_f32(light + 0xd0, 2.17);
            light
        })
        .collect();
    let block = e.mem.alloc(4 * u32::from(count).max(1));
    for (index, light) in lights.iter().enumerate() {
        e.mem.set_u32(block + 4 * index as u32, *light);
    }
    let rendering = e.mem.alloc(0x10);
    e.mem.set_u8(rendering + 9, count);
    e.mem.set_u32(rendering + 0xc, block);
    e.set_global(RENDERING_PASS_011F91E0, rendering);
    lights
}

fn light_rig(e: &mut Engine) {
    rig(e, &[]);
    e.register(VEC3_TRANSFORM_COORD, |e, a| {
        let bytes = e.mem.bytes(a[1], 0xc);
        e.mem.write(a[0], &bytes);
        a[0].into_ret()
    });
    e.map(0x0105_0000, 0x1000);
    e.map(0x0101_8000, 0x1000);
    e.set_global(ONE_01012070, 1.0f64);
    e.set_global(NINE_01050C98, 9.0f32);
    e.set_global(NINETY_NINE_010AF450, 99.0f32);
    e.set_global(THIRTY_01018F5C, 30.0f32);

    let device = pass_with_device(e);
    let uploads = e.mem.alloc(4);
    e.mem.set_u32(device, 0x0e95_0000);
    e.put_vtable(0x0e95_0000, &[0; 0x5f]);
    e.mem.set_u32(0x0e95_0000 + 0x178, 0x0e96_0178);
    e.register_double(0x0e96_0178, move |e, a| {
        let used = e.mem.u32(uploads);
        e.mem.set_u32(0x0e90_0000 + 8 * used, a[1]);
        let word = e.mem.u32(a[2] + 0xc);
        e.mem.set_u32(0x0e90_0004 + 8 * used, word);
        e.mem.set_u32(uploads, used + 1);
        Ret::default()
    });
}

fn answering_holder(e: &mut Engine) {
    let rendering = e.global::<u32>(RENDERING_PASS_011F91E0);
    let holder = e.mem.alloc(0xac);
    let source = e.mem.alloc(4);
    e.put_vtable(0x0e97_0000, &[0; 0x44]);
    e.mem.set_u32(0x0e97_0000 + 0x10c, 0x0e98_010c);
    e.mem.set_u32(source, 0x0e97_0000);
    e.register(0x0e98_010c, |_, _| 0.25f64.into_ret());
    e.mem.set_u32(holder + 0xa8, source);
    e.mem.set_u32(rendering, holder);
}

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMSET: u32 = 0x00ec_61c0;

const MAKE_PATH: u32 = 0x00be_0c00;

const FORMAT_00406D00: u32 = 0x0040_6d00;

const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

const NI_ALLOCATE_00AA13E0: u32 = 0x00aa_13e0;

const REFERENCE_DELETE: u32 = 0x0e70_0000;

const REFERENCE_VTABLE: u32 = 0x0e71_0000;

fn batch5_rig(e: &mut Engine) {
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

fn loader_rig(e: &mut Engine) {
    batch5_rig(e);
    e.register(MEMSET, |e, a| {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        a[0].into_ret()
    });
    e.register(MAKE_PATH, |e, a| {
        e.mem.set_u32(a[1], a[0]);
        Ret::default()
    });
    e.register(FORMAT_00406D00, |e, a| {
        assert_eq!(a[1], 0x104);
        e.mem.set_u32(a[0], a[2]);
        Ret::default()
    });
    fn compile(e: &mut Engine, a: &[u32], pixel: bool) -> Ret {
        let shader = object(e, 0);
        let file = e.mem.u32(a[1]);
        e.mem.set_u32(shader + 8, file);
        let output = e.mem.u32(a[4]);
        e.mem.set_u32(shader + 0xc, output);
        e.mem.set_u32(shader + 0x10, a[3]);
        e.mem.set_u32(shader + 0x14, u32::from(pixel));
        for index in 0..8 {
            let word = e.mem.u32(a[2] + 4 * index);
            e.mem.set_u32(shader + 0x18 + 4 * index, word);
        }
        shader.into_ret()
    }
    e.register(COMPILE_VERTEX_SHADER, |e, a| compile(e, a, false));
    e.register(COMPILE_PIXEL_SHADER, |e, a| compile(e, a, true));
}

const MAP_CONSTRUCT_00B7E330: u32 = 0x00b7_e330;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

const GCVT: u32 = 0x00ec_dd16;

const SPRINTF: u32 = 0x00ec_623a;

const PIXEL_VALUE_011ADBCC: u32 = 0x011a_dbcc;

const SETTING_011F91BC: u32 = 0x011f_91bc;

const NUMBER_011F91B0: u32 = 0x011f_91b0;

fn map_rig(e: &mut Engine) {
    rig(e, &[0x0ef1_0008, 0x0ef1_0068]);
    e.register(IMPORT_INTERLOCKED_INCREMENT_TEST, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT_TEST, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    let slots: Vec<u32> = (0..0x20).map(|slot| 0x0ef1_0000 + 4 * slot).collect();
    e.put_vtable(0x0ef0_0000, &slots);
    e.register(0x0ef1_0070, |e, a| {
        let entry = e.mem.alloc(0xc);
        e.mem.set_u32(entry + 8, a[1]);
        entry.into_ret()
    });
    e.register(NI_ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(MAP_CONSTRUCT_00B7E330, |e, a| {
        e.mem.set_u32(a[0], 0x0ef0_0000);
        e.mem.set_u32(a[0] + 8, a[2]);
        a[0].into_ret()
    });
}

const IMPORT_INTERLOCKED_INCREMENT_TEST: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT_TEST: u32 = 0x00fd_f1c4;

const GET_FOG_PROPERTY: u32 = 0x00b5_5520;

const CURRENT_PASS_0126F74C: u32 = 0x0126_f74c;

const STAGE_MODE_00E7DE90: u32 = 0x00e7_de90;

const TEXTURE_00C03230: u32 = 0x00c0_3230;

const DEFAULT_TEXTURE_011F952C: u32 = 0x011f_952c;

const PASS_CREATORS_ALWAYS: [u32; 10] = [
    0x00be_b070,
    0x00be_22b0,
    0x00be_39e0,
    0x00be_7420,
    0x00be_78e0,
    0x00be_7f40,
    0x00be_8960,
    0x00be_8fb0,
    0x00be_9920,
    0x00be_ac70,
];

const PASS_CREATOR_LOW_MODEL_00BEA040: u32 = 0x00be_a040;

const PASS_TABLE_011FDFF8: u32 = 0x011f_dff8;

const PASS_TABLE_END_011FEBD4: u32 = 0x011f_ebd4;

const DIVISOR_012023E0: u32 = 0x0120_23e0;

const ZERO_011FD958: u32 = 0x011f_d958;

const RENDER_STATE_00B97ED0: u32 = 0x00b9_7ed0;

const RENDER_STATE_00B97F20: u32 = 0x00b9_7f20;

const PASS_OBJECT_00E7F7C0: u32 = 0x00e7_f7c0;

fn rendering_with_pass(e: &mut Engine, kind: u16) -> (u32, Vec<u32>) {
    let previous = e.global::<u32>(CURRENT_PASS_0126F74C);
    let stages = pass_with_stages(e, 2);
    let pass = e.global::<u32>(CURRENT_PASS_0126F74C);
    e.set_global(CURRENT_PASS_0126F74C, previous);
    e.set_global(PASS_TABLE_011FDFF8 + 4 * u32::from(kind), pass);
    let rendering = e.mem.alloc(0x10);
    e.mem.set_u16(rendering + 4, kind);
    (rendering, stages)
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::draw::DRAW)
}
#[test]
fn delete_pointers() {
    Diff::new(entry!(0x00b7_ce30, shadow_programs::delete_pointers(u32)))
        .with(check)
        .setup(|e, _| {
            rig(e, &[VECTOR_DESTRUCT, MEMORY_FREE]);
            args![0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_ce30, shadow_programs::delete_pointers(u32)))
        .with(check)
        .setup(|e, _| {
            rig(e, &[VECTOR_DESTRUCT, MEMORY_FREE]);
            let block = e.mem.alloc(0xc);
            e.mem.set_u32(block, 2);
            args![block + 4].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn light_colour_stores_strength_before_scaling() {
    use engine_core::x87::{control_word, set_control_word};
    let saved = control_word();
    // Red is (1.03 * 0.73) * 2.17. Holding the first product in double precision gives 0x3fd0d906.
    for (word, expected) in [
        (0x007f, 0x3fd0_d907),
        (0x027f, 0x3fd0_d907),
        (0x047f, 0x3fd0_d905),
        (0x087f, 0x3fd0_d907),
        (0x0c7f, 0x3fd0_d905),
    ] {
        let mut e = Engine::new();
        light_rig(&mut e);
        rendering_with_lights(&mut e, 2);
        set_control_word(word);
        shadow_programs::set_constants(&mut e, 0x0e70_0000, 2.07f32.to_bits());
        set_control_word(saved);
        assert_eq!(e.mem.u32(0x011f_a0d0), expected, "control word {word:04x}");
    }
}

#[test]
fn set_constants() {
    Diff::new(entry!(
        0x00b7_c850,
        shadow_programs::set_constants(u32, u32)
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        light_rig(e);
        rendering_with_lights(e, c.word(0) as u8);
        let entry = e.mem.u32(PIXEL_ENTRIES_011FEC30 + 4 * 7);
        e.mem.set_u8(entry + 8, c.word(1) as u8);
        args![0x0e70_0000u32, 2.07f32.to_bits()].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn set_light_constants() {
    Diff::new(entry!(
        0x00b7_cb00,
        shadow_programs::set_light_constants(u32, u32, u32)
    ))
    .with(check)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        light_rig(e);
        let lights = rendering_with_lights(e, 3);
        e.mem.set_u8(0x011f_941e, c.word(0) as u8);
        let values = e.mem.u32(lights[2] + 0xf8);
        e.mem
            .set_f32(values + 0xc4, [1.21, 1.0, f32::NAN][c.word(1) as usize]);
        answering_holder(e);
        let object = e.mem.alloc(0x3c);
        e.mem.set_f32(object + 0x38, 5.0);
        args![0x0e70_0000u32, 2.07f32.to_bits(), object].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b7_cb00,
        shadow_programs::set_light_constants(u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        light_rig(e);
        rendering_with_lights(e, 2);
        answering_holder(e);
        args![0x0e70_0000u32, 2.07f32.to_bits(), 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn create_maps() {
    Diff::new(entry!(0x00b7_e430, shadow_programs::create_maps(Ptr)))
        .with(check)
        .inputs(&[Input::Of(&[0, 5, 10, 15])])
        .setup(|e, c| {
            map_rig(e);
            let this = e.mem.alloc(0x8c);
            e.mem.set_u32(this + 0x18, 0x0ef2_0000);
            for (bit, slot) in [0x34, 0x30, 0x80, 0x7c].into_iter().enumerate() {
                if c.word(0) & (1 << bit) != 0 {
                    let map = object(e, 1);
                    e.mem.set_u32(this + slot, map);
                }
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn load_vertex() {
    Diff::new(entry!(0x00b7_1bf0, shadow_programs::load_vertex(Ptr)))
        .with(check)
        .setup(|e, _| {
            loader_rig(e);
            for page in [0x011f_9000u32, 0x011f_d000, 0x011f_e000] {
                e.map(page, 0x1000);
            }
            e.set_global(SHADER_MODEL_011F91C0, 1i32);
            let this = e.mem.alloc(0x8c);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_1bf0, shadow_programs::load_vertex(Ptr)))
        .with(check)
        .setup(|e, _| {
            loader_rig(e);
            for page in [0x011f_9000u32, 0x011f_d000, 0x011f_e000] {
                e.map(page, 0x1000);
            }
            let this = e.mem.alloc(0x8c);
            let held = e.mem.alloc(8);
            e.mem.set_u32(held, 0x0ef3_0000);
            e.mem.set_u32(held + 4, 1);
            e.put_vtable(0x0ef3_0000, &[0, 0x0ef4_0004]);
            e.register(0x0ef4_0004, |_, _| Ret::default());
            e.set_global(0x011f_de5c + 4 * 0x39, held);
            e.set_global(SHADER_MODEL_011F91C0, 2i32);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn load_pixel() {
    Diff::new(entry!(0x00b7_4210, shadow_programs::load_pixel(Ptr)))
        .with(check)
        .setup(|e, _| {
            loader_rig(e);
            for page in [
                0x011a_d000u32,
                0x011f_9000,
                0x011f_d000,
                0x010a_e000,
                0x0102_0000,
            ] {
                e.map(page, 0x1000);
            }
            e.register(GCVT, |e, a| {
                e.mem.set_u32(a[3], 0x0047_4347);
                Ret::default()
            });
            e.register(SPRINTF, |e, a| {
                e.mem.set_u32(a[0], 0x0000_0033);
                Ret::default()
            });
            e.set_global(PIXEL_VALUE_011ADBCC, 1.5f32);
            e.set_global(SHADER_MODEL_011F91C0, 1i32);
            let this = e.mem.alloc(0x8c);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_4210, shadow_programs::load_pixel(Ptr)))
        .with(check)
        .setup(|e, _| {
            loader_rig(e);
            for page in [
                0x011a_d000u32,
                0x011f_9000,
                0x011f_d000,
                0x010a_e000,
                0x0102_0000,
            ] {
                e.map(page, 0x1000);
            }
            e.register(GCVT, |e, a| {
                e.mem.set_u32(a[3], 0x0047_4347);
                Ret::default()
            });
            e.register(SPRINTF, |e, a| {
                e.mem.set_u32(a[0], 0x0000_0033);
                Ret::default()
            });
            e.set_global(PIXEL_VALUE_011ADBCC, 1.5f32);
            let this = e.mem.alloc(0x8c);
            e.set_global(SHADER_MODEL_011F91C0, 5i32);
            e.set_global(SETTING_011F91BC, 4u32);
            e.set_global(NUMBER_011F91B0, 3u32);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_4210, shadow_programs::load_pixel(Ptr)))
        .with(check)
        .setup(|e, _| {
            loader_rig(e);
            for page in [
                0x011a_d000u32,
                0x011f_9000,
                0x011f_d000,
                0x010a_e000,
                0x0102_0000,
            ] {
                e.map(page, 0x1000);
            }
            e.register(GCVT, |e, a| {
                e.mem.set_u32(a[3], 0x0047_4347);
                Ret::default()
            });
            e.register(SPRINTF, |e, a| {
                e.mem.set_u32(a[0], 0x0000_0033);
                Ret::default()
            });
            e.set_global(PIXEL_VALUE_011ADBCC, 1.5f32);
            let this = e.mem.alloc(0x8c);
            e.set_global(SETTING_011F91BC, 4u32);
            e.set_global(NUMBER_011F91B0, 3u32);
            e.set_global(SHADER_MODEL_011F91C0, 4i32);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn load() {
    Diff::new(entry!(0x00b7_8980, shadow_programs::load(Ptr)))
        .with(check)
        .setup(|e, _| {
            let mut doubles = PASS_CREATORS_ALWAYS.to_vec();
            doubles.extend(PASS_CREATORS_MODEL_2);
            doubles.push(PASS_CREATOR_LOW_MODEL_00BEA040);
            rig(e, &doubles);
            let shader = vobject(e, 0x10, &[]);
            e.set_global(SHADER_MODEL_011F91C0, 1i32);
            args![shader].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b7_8980, shadow_programs::load(Ptr)))
        .with(check)
        .setup(|e, _| {
            let mut doubles = PASS_CREATORS_ALWAYS.to_vec();
            doubles.extend(PASS_CREATORS_MODEL_2);
            doubles.push(PASS_CREATOR_LOW_MODEL_00BEA040);
            rig(e, &doubles);
            let shader = vobject(e, 0x10, &[]);
            e.set_global(SHADER_MODEL_011F91C0, 2i32);
            args![shader].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn reload() {
    Diff::new(entry!(0x00b7_8a40, shadow_programs::reload(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e, &[]);
            let shader = vobject(e, 0x10, &[]);
            e.set_global(PASS_TABLE_011FDFF8, 0x11u32);
            e.set_global(PASS_TABLE_END_011FEBD4 - 4, 0x22u32);
            args![shader].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn reset() {
    Diff::new(entry!(0x00b7_8a70, shadow_programs::reset()))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            rig(e, &[]);
            e.map(0x0120_2000, 0x1000);
            e.set_global(
                DIVISOR_012023E0,
                [3.7f32, 0.0, -2.0, f32::NAN][c.word(0) as usize],
            );
            e.set_global(ZERO_011FD958, 7.0f32);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn setup_geometry() {
    Diff::new(entry!(
        0x00b7_ad00,
        shadow_programs::setup_geometry(Ptr, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(
            e,
            &[
                STAGE_MODE_00E7DE90,
                RENDER_STATE_00B97ED0,
                RENDER_STATE_00B97F20,
            ],
        );
        let shader = vobject(e, 0x10, &[]);
        let property = vobject(e, 0xe0, &[(0xe0, 9)]);
        let (rendering, _stages) = rendering_with_pass(e, 4);
        args![shader, 0u32, property, rendering].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b7_ad00,
        shadow_programs::setup_geometry(Ptr, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(
            e,
            &[
                STAGE_MODE_00E7DE90,
                RENDER_STATE_00B97ED0,
                RENDER_STATE_00B97F20,
            ],
        );
        let shader = vobject(e, 0x10, &[]);
        let property = vobject(e, 0xe0, &[(0xe0, 9)]);
        let (_rendering, _stages) = rendering_with_pass(e, 4);
        args![shader, 0u32, property, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b7_ad00,
        shadow_programs::setup_geometry(Ptr, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(
            e,
            &[
                STAGE_MODE_00E7DE90,
                RENDER_STATE_00B97ED0,
                RENDER_STATE_00B97F20,
            ],
        );
        let shader = vobject(e, 0x10, &[]);
        let property = vobject(e, 0xe0, &[(0xe0, 9)]);
        let (rendering, _stages) = rendering_with_pass(e, 4);
        let block = e.mem.alloc(0x80);
        e.mem.set_u32(property + 0xdc, block);
        e.mem.set_u32(block + 0x70, 0x77);
        e.set_global(DEFAULT_TEXTURE_011F952C, 0x952cu32);
        args![shader, 0u32, property, rendering].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b7_ad00,
        shadow_programs::setup_geometry(Ptr, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(
            e,
            &[
                STAGE_MODE_00E7DE90,
                RENDER_STATE_00B97ED0,
                RENDER_STATE_00B97F20,
            ],
        );
        let shader = vobject(e, 0x10, &[]);
        let property = vobject(e, 0xe0, &[(0xe0, 9)]);
        let (rendering, _stages) = rendering_with_pass(e, 4);
        let block = e.mem.alloc(0x80);
        e.mem.set_u32(property + 0xdc, block);
        e.mem.set_u32(block + 0x70, 0x77);
        e.set_global(DEFAULT_TEXTURE_011F952C, 0x952cu32);
        e.mem.set_u32(block + 0x6c, 0x6c6c);
        args![shader, 0u32, property, rendering].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn bind() {
    Diff::new(entry!(
        0x00b7_ce90,
        shadow_programs::bind(Ptr, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, &[STAGE_MODE_00E7DE90, GET_FOG_PROPERTY]);
        let shader = vobject(e, 0x10, &[]);
        let property = vobject(e, 0xe0, &[(0xe0, 9)]);
        let device = vobject(e, 0x10, &[]);
        e.register_double(PASS_OBJECT_00E7F7C0, move |_, _| device.into_ret());
        e.register(TEXTURE_00C03230, |_, _| 0x3230u32.into_ret());
        let (rendering, _stages) = rendering_with_pass(e, 0x250);
        args![shader, 1u32, property, rendering].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b7_ce90,
        shadow_programs::bind(Ptr, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, &[STAGE_MODE_00E7DE90, GET_FOG_PROPERTY]);
        let shader = vobject(e, 0x10, &[]);
        let property = vobject(e, 0xe0, &[(0xe0, 9)]);
        let device = vobject(e, 0x10, &[]);
        e.register_double(PASS_OBJECT_00E7F7C0, move |_, _| device.into_ret());
        e.register(TEXTURE_00C03230, |_, _| 0x3230u32.into_ret());
        let (rendering, _stages) = rendering_with_pass(e, 0x250);
        let block = e.mem.alloc(0x80);
        for offset in [0x5cu32, 0x60, 0x64, 0x68] {
            e.mem.set_u32(block + offset, offset);
        }
        e.mem.set_u32(property + 0xdc, block);
        e.set_global(DEFAULT_TEXTURE_011F952C, 0x952cu32);
        e.set_global(CURRENT_PASS_0126F74C, 0x0bad_0000u32);
        args![shader, 0u32, property, rendering].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b7_ce90,
        shadow_programs::bind(Ptr, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, &[STAGE_MODE_00E7DE90, GET_FOG_PROPERTY]);
        let shader = vobject(e, 0x10, &[]);
        let property = vobject(e, 0xe0, &[(0xe0, 9)]);
        let device = vobject(e, 0x10, &[]);
        e.register_double(PASS_OBJECT_00E7F7C0, move |_, _| device.into_ret());
        e.register(TEXTURE_00C03230, |_, _| 0x3230u32.into_ret());
        let (rendering, _stages) = rendering_with_pass(e, 0x250);
        let block = e.mem.alloc(0x80);
        for offset in [0x5cu32, 0x60, 0x64, 0x68] {
            e.mem.set_u32(block + offset, offset);
        }
        e.mem.set_u32(property + 0xdc, block);
        e.set_global(DEFAULT_TEXTURE_011F952C, 0x952cu32);
        e.set_global(CURRENT_PASS_0126F74C, 0x0bad_0000u32);
        e.mem.set_u32(block + 8, 0x88);
        args![shader, 0u32, property, rendering].to_vec()
    })
    .run()
    .assert_same();
}

use super::branch::vobject;
fn set_floats(e: &mut Engine, addr: u32, values: &[f32]) {
    for (index, value) in values.iter().enumerate() {
        e.mem.set_f32(addr + 4 * index as u32, *value);
    }
}
fn pass_with_device(e: &mut Engine) -> u32 {
    let device = e.mem.alloc(4);
    e.put_vtable(0x0e91_0000, &[0; 0x5f]);
    e.mem.set_u32(0x0e91_0000 + 0x178, 0x0e92_0178);
    e.mem.set_u32(device, 0x0e91_0000);
    e.map(0x0e90_0000, 0x100);
    e.register(0x0e92_0178, |e, a| {
        e.mem.set_u32(0x0e90_0000, a[1]);
        e.mem.set_u32(0x0e90_0004, a[3]);
        for index in 0..4 * a[3] {
            let word = e.mem.u32(a[2] + 4 * index);
            e.mem.set_u32(0x0e90_0008 + 4 * index, word);
        }
        Ret::default()
    });
    let shader = e.mem.alloc(0x24);
    e.mem.set_u32(shader + 0x20, device);
    let pass = e.global::<u32>(CURRENT_PASS_0126F74C);
    let pass = if pass == 0 { e.mem.alloc(0x60) } else { pass };
    e.mem.set_u32(pass + 0x5c, shader);
    e.set_global(CURRENT_PASS_0126F74C, pass);
    device
}
fn pass_with_stages(e: &mut Engine, count: u32) -> Vec<u32> {
    let stages: Vec<u32> = (0..count).map(|_| e.mem.alloc(0x10)).collect();
    let block = e.mem.alloc(4 * count);
    for (index, stage) in stages.iter().enumerate() {
        e.mem.set_u32(block + 4 * index as u32, *stage);
    }
    let pass = e.mem.alloc(0x60);
    e.mem.set_u32(pass + 0x24, block);
    e.set_global(CURRENT_PASS_0126F74C, pass);
    stages
}
const PASS_CREATORS_MODEL_2: [u32; 13] = [
    0x00bf_66c0,
    0x00be_bd20,
    0x00bf_0720,
    0x00bf_8f70,
    0x00bf_96b0,
    0x00bf_bf60,
    0x00bf_c860,
    0x00c0_1020,
    0x00c0_17c0,
    0x00c0_1c20,
    0x00c0_1f60,
    0x00c0_0be0,
    0x00c0_2340,
];
