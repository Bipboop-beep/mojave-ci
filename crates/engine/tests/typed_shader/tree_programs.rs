use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{tree_programs, SHADER};

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const NI_ALLOCATE_00AA13E0: u32 = 0x00aa_13e0;

const CONSTANT_MAP_CONSTRUCT_00B7E330: u32 = 0x00b7_e330;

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

const INSTANCE_COUNT_012007B8: u32 = 0x0120_07b8;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

const BS_SHADER_DESTRUCT: u32 = 0x00be_0f10;

fn noop(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register(*addr, |_, _| Ret::default());
    }
}

const MEMSET: u32 = 0x00ec_61c0;

const MAKE_PATH: u32 = 0x00be_0c00;

const FORMAT_00406D00: u32 = 0x0040_6d00;

const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

const NEW_PASS_00E804D0: u32 = 0x00e8_04d0;

const CREATE_NEW_STAGE: u32 = 0x00e7_edf0;

const SETUP_DEFAULT_STAGE: u32 = 0x00be_0cf0;

const SET_FILTER_MODE: u32 = 0x00e7_def0;

const PASS_SET_STAGE: u32 = 0x00e8_02b0;

const NEW_RENDER_STATES_00E7F5D0: u32 = 0x00e7_f5d0;

const SET_RENDER_STATE_00E7F430: u32 = 0x00e7_f430;

fn n070_rig(e: &mut Engine) {
    for page in [
        0x0120_0000u32,
        0x011f_9000,
        0x0126_f000,
        0x010a_d000,
        0x010b_9000,
        0x011a_9000,
    ] {
        e.map(page, 0x1000);
    }
    for offset in (0..0x140u32).step_by(4) {
        e.register(SLOTS + offset, |_, _| Ret::default());
    }
}

fn n070_object(e: &mut Engine, size: u32) -> u32 {
    let vtable = e.mem.alloc(0x140);
    for offset in (0..0x140u32).step_by(4) {
        e.mem.set_u32(vtable + offset, SLOTS + offset);
    }
    let n070_object = e.mem.alloc(size);
    e.mem.set_u32(n070_object, vtable);
    n070_object
}

fn loader_rig(e: &mut Engine) {
    rig(e);
    n070_rig(e);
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
        let shader = n070_object(e, 0x38);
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

fn pass_rig(e: &mut Engine) {
    loader_rig(e);
    e.register(NEW_PASS_00E804D0, |e, a| {
        let pass = e.mem.alloc(0x70);
        e.mem.set_u32(pass + 0x64, 1);
        e.mem.set_u32(a[0], pass);
        Ret::default()
    });
    e.register(CREATE_NEW_STAGE, |e, a| {
        let stage = e.mem.alloc(0x70);
        e.mem.set_u32(stage + 0x60, 1);
        e.mem.set_u32(a[0], stage);
        Ret::default()
    });
    e.register(SETUP_DEFAULT_STAGE, |_, _| Ret::default());
    e.register(SET_FILTER_MODE, |_, _| Ret::default());
    e.register(PASS_SET_STAGE, |e, a| {
        let stages = e.mem.u32(a[0] + 0x14) + 1;
        e.mem.set_u32(a[0] + 0x14, stages);
        let held = e.mem.u32(a[2] + 0x60) + 1;
        e.mem.set_u32(a[2] + 0x60, held);
        Ret::default()
    });
    e.register(NEW_RENDER_STATES_00E7F5D0, |e, _| {
        e.mem.alloc(0x10).into_ret()
    });
    e.register(SET_RENDER_STATE_00E7F430, |_, _| Ret::default());
}

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

const CURRENT_PASS_0126F74C: u32 = 0x0126_f74c;

const SET_00A5F860: u32 = 0x00a5_f860;

const LEAF_TEXTURE_012007C4: u32 = 0x0120_07c4;

const STAGE_SET_00E7DE90: u32 = 0x00e7_de90;

const STAGE_SET_00E7EB00: u32 = 0x00e7_eb00;

const GET_FOG_PROPERTY_00B55520: u32 = 0x00b5_5520;

const FOG_KIND_011F91C4: u32 = 0x011f_91c4;

const GET_ACCUMULATOR_00B4F5C0: u32 = 0x00b4_f5c0;

const OBJECT_00B4F5D0: u32 = 0x00b4_f5d0;

const MODE_011F91B8: u32 = 0x011f_91b8;

const NORMALIZE_004A0C10: u32 = 0x004a_0c10;

const FAR_010AD6E0: u32 = 0x010a_d6e0;

const WORDS_011A9BD0: u32 = 0x011a_9bd0;

const ACCUMULATOR_011F91E0: u32 = 0x011f_91e0;

const FN_00E6FBB0: u32 = 0x00e6_fbb0;

const RENDER_STATE_00B98480: u32 = 0x00b9_8480;

const MEMCPY_00EC44D0: u32 = 0x00ec_44d0;

const HIDDEN_010B9BE8: u32 = 0x010b_9be8;

const SLOTS: u32 = 0x0ec0_0000;

fn fog_rig(e: &mut Engine, start: f32, end: f32) -> (u32,) {
    n070_rig(e);
    let fog = e.mem.alloc(0x64);
    e.mem.set_f32(fog + 0x2c, start);
    e.mem.set_f32(fog + 0x30, end);
    for (index, value) in [2.0f32, 3.0, 4.0].iter().enumerate() {
        e.mem.set_f32(fog + 0x20 + 4 * index as u32, *value);
    }
    e.mem.set_f32(fog + 0x60, 0.5);
    e.set_global(0x0120_0f00, fog);
    e.register(GET_FOG_PROPERTY_00B55520, |e, _| {
        e.mem.u32(0x0120_0f00).into_ret()
    });
    e.set_global(FAR_010AD6E0, 500000.0f32);
    for index in 0..4u32 {
        e.set_global(WORDS_011A9BD0 + 4 * index, 0x11 + index);
    }
    e.set_global(MODE_011F91B8, 0xfu32);
    let n070_object = e.mem.alloc(0x164);
    for index in 0..4u32 {
        e.mem.set_u32(n070_object + 0x154 + 4 * index, 0x50 + index);
    }
    e.set_global(0x0120_0f04, n070_object);
    e.register(OBJECT_00B4F5D0, |e, _| e.mem.u32(0x0120_0f04).into_ret());
    let this = e.mem.alloc(0xdc);
    (this,)
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::draw::DRAW)
        .family_with_doubles(&engine_typed::render::RENDER)
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00bb_6300, tree_programs::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            noop(e, &[MEMORY_DEALLOCATE, VECTOR_DESTRUCT, BS_SHADER_DESTRUCT]);
            let this = e.mem.alloc(0xfc);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x64, 1);
            e.mem.set_u32(this + 0x6c, pass);
            let texture = object(e, 1);
            e.mem.set_u32(this + 0x74, texture);
            let held = object(e, 2);
            e.mem.set_u32(this + 0x80, held);
            e.mem.set_u32(this + 0xa8, 0x9000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn create_maps() {
    Diff::new(entry!(0x00bb_6f40, tree_programs::create_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            const MAP_SLOTS: u32 = 0x0e30_0000;
            const MAP_VTABLE: u32 = 0x0e31_0000;
            rig(e);
            e.map(0x0120_0000, 0x1000);
            e.set_global(INSTANCE_COUNT_012007B8, 0x20u32);
            let targets: Vec<u32> = (0..0x20u32).map(|i| MAP_SLOTS + 4 * i).collect();
            e.put_vtable(MAP_VTABLE, &targets);
            e.register(NI_ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(CONSTANT_MAP_CONSTRUCT_00B7E330, |e, a| {
                e.mem.set_u32(a[0], MAP_VTABLE);
                a[0].into_ret()
            });
            noop(e, &[MAP_SLOTS + 8]);
            let this = e.mem.alloc(0xfc);
            e.mem.set_u32(this + 0xa8, 0x9000);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_6f40, tree_programs::create_maps(Ptr)))
        .with(check)
        .setup(|e, _| {
            const MAP_SLOTS: u32 = 0x0e30_0000;
            const MAP_VTABLE: u32 = 0x0e31_0000;
            rig(e);
            e.map(0x0120_0000, 0x1000);
            e.set_global(INSTANCE_COUNT_012007B8, 0x20u32);
            let targets: Vec<u32> = (0..0x20u32).map(|i| MAP_SLOTS + 4 * i).collect();
            e.put_vtable(MAP_VTABLE, &targets);
            e.register(NI_ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(CONSTANT_MAP_CONSTRUCT_00B7E330, |e, a| {
                e.mem.set_u32(a[0], MAP_VTABLE);
                a[0].into_ret()
            });
            noop(e, &[MAP_SLOTS + 8]);
            let this = e.mem.alloc(0xfc);
            e.mem.set_u32(this + 0xa8, 0x9000);
            let _vertex = e.mem.u32(this + 0x34);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn max_instances() {
    Diff::new(entry!(0x00bb_6030, tree_programs::max_instances() -> u32))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.set_global(SHADER_MODEL_011F91C0, 1u32);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_6030, tree_programs::max_instances() -> u32))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.set_global(SHADER_MODEL_011F91C0, 3u32);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_6030, tree_programs::max_instances() -> u32))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.set_global(SHADER_MODEL_011F91C0, 3u32);
            e.set_global(INSTANCE_COUNT_012007B8, 0u32);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_6030, tree_programs::max_instances() -> u32))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.set_global(INSTANCE_COUNT_012007B8, 0u32);
            e.set_global(SHADER_MODEL_011F91C0, 0xffff_ffffu32);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn select_pass() {
    Diff::new(entry!(0x00bb_62b0, tree_programs::select_pass(Ptr, u32) -> Ret))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.register(SET_00A5F860, |_, _| Ret {
                eax: 5,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x84);
            e.mem.set_u32(this + 0x6c, 0x6c);
            e.mem.set_u32(this + 0x70, 0x70);
            e.mem.set_u32(this + 0x80, 0x8080);
            args![this, 0x236u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_62b0, tree_programs::select_pass(Ptr, u32) -> Ret))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.register(SET_00A5F860, |_, _| Ret {
                eax: 5,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x84);
            e.mem.set_u32(this + 0x6c, 0x6c);
            e.mem.set_u32(this + 0x70, 0x70);
            e.mem.set_u32(this + 0x80, 0x8080);
            args![this, 0x237u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_62b0, tree_programs::select_pass(Ptr, u32) -> Ret))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.register(SET_00A5F860, |_, _| Ret {
                eax: 5,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x84);
            e.mem.set_u32(this + 0x6c, 0x6c);
            e.mem.set_u32(this + 0x70, 0x70);
            e.mem.set_u32(this + 0x80, 0x8080);
            args![this, 0x240u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn reload() {
    Diff::new(entry!(0x00bb_66b0, tree_programs::reload(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            pass_rig(e);
            let this = e.mem.alloc(0xb0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_constants() {
    Diff::new(entry!(0x00bb_66c0, tree_programs::set_constants(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            for target in [STAGE_SET_00E7DE90, SET_FILTER_MODE, STAGE_SET_00E7EB00] {
                e.register(target, |_, _| Ret::default());
            }
            let stage = e.mem.alloc(0x10);
            let stages = e.mem.alloc(4);
            e.mem.set_u32(stages, stage);
            let pass = e.mem.alloc(0x28);
            e.mem.set_u32(pass + 0x24, stages);
            e.set_global(CURRENT_PASS_0126F74C, pass);
            args![0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_66c0, tree_programs::set_constants(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            for target in [STAGE_SET_00E7DE90, SET_FILTER_MODE, STAGE_SET_00E7EB00] {
                e.register(target, |_, _| Ret::default());
            }
            let stage = e.mem.alloc(0x10);
            let stages = e.mem.alloc(4);
            e.mem.set_u32(stages, stage);
            let pass = e.mem.alloc(0x28);
            e.mem.set_u32(pass + 0x24, stages);
            e.set_global(CURRENT_PASS_0126F74C, pass);
            e.set_global(LEAF_TEXTURE_012007C4, 0x4444u32);
            args![0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn fog_span_rounds_at_the_subtraction() {
    use engine_core::x87::{control_word, set_control_word};
    let saved = control_word();
    // The exact difference of the two stored floats is 39.97700023651123046875.
    for (word, expected) in [
        (0x007f, 0x421f_e873),
        (0x027f, 0x421f_e873),
        (0x047f, 0x421f_e872),
        (0x087f, 0x421f_e873),
        (0x0c7f, 0x421f_e872),
    ] {
        let mut e = Engine::new();
        let (this,) = fog_rig(&mut e, 10.21, 50.187);
        set_control_word(word);
        tree_programs::fade(&mut e, Ptr::new(this), 0);
        set_control_word(saved);
        assert_eq!(e.mem.u32(this + 0x88), expected, "control word {word:04x}");
    }
}

#[test]
fn fade() {
    Diff::new(entry!(0x00bb_6700, tree_programs::fade(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            let (this,) = fog_rig(e, 10.21, 50.187);
            e.set_global(FOG_KIND_011F91C4, 3u8);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_6700, tree_programs::fade(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            let (this,) = fog_rig(e, 0.0, 0.0);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_6700, tree_programs::fade(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            let (this,) = fog_rig(e, 0.0, 1.0);
            e.set_global(MODE_011F91B8, 0u32);
            let light = e.mem.alloc(0x100);
            for (index, value) in [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0].iter().enumerate() {
                e.mem.set_f32(light + 0xc8 + 4 * index as u32, *value);
            }
            for (index, value) in [3.0f32, 0.0, 4.0].iter().enumerate() {
                e.mem.set_f32(light + 0xf0 + 4 * index as u32, *value);
            }
            let inner = e.mem.alloc(0x100);
            e.mem.set_u32(inner + 0xf8, light);
            let middle = e.mem.alloc(0xe4);
            e.mem.set_u32(middle + 0xe0, inner);
            let accumulator = e.mem.alloc(0x198);
            e.mem.set_u32(accumulator + 0x194, middle);
            e.set_global(0x0120_0f08, accumulator);
            e.register(GET_ACCUMULATOR_00B4F5C0, |e, _| {
                e.mem.u32(0x0120_0f08).into_ret()
            });
            e.register(NORMALIZE_004A0C10, |e, a| {
                let v: Vec<f32> = (0..3).map(|i| e.mem.f32(a[0] + 4 * i)).collect();
                let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                for (i, value) in v.iter().enumerate() {
                    e.mem.set_f32(a[0] + 4 * i as u32, value / length);
                }
                Ret::default()
            });
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_6700, tree_programs::fade(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            let (this,) = fog_rig(e, 0.0, 1.0);
            e.set_global(MODE_011F91B8, 0u32);
            let inner = e.mem.alloc(0x100);
            let middle = e.mem.alloc(0xe4);
            e.mem.set_u32(middle + 0xe0, inner);
            let accumulator = e.mem.alloc(0x198);
            e.mem.set_u32(accumulator + 0x194, middle);
            e.set_global(0x0120_0f08, accumulator);
            e.register(GET_ACCUMULATOR_00B4F5C0, |e, _| {
                e.mem.u32(0x0120_0f08).into_ret()
            });
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup_geometry() {
    Diff::new(entry!(0x00bb_6a80, tree_programs::setup_geometry(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let accumulator = e.mem.alloc(0xc0);
            e.mem.set_u32(accumulator + 0x20, 0x2020);
            let inner = e.mem.alloc(0x40);
            e.mem.set_u32(inner + 0x34, 0x3434);
            e.mem.set_u32(accumulator + 0xb8, inner);
            e.mem.set_u32(accumulator + 0xbc, 0xbcbc);
            let holder = e.mem.alloc(4);
            e.mem.set_u32(holder, accumulator);
            e.set_global(ACCUMULATOR_011F91E0, holder);
            let pass = e.mem.alloc(0x60);
            e.mem.set_u32(pass + 0x44, 0x4444);
            e.mem.set_u32(pass + 0x5c, 0x5c5c);
            e.set_global(CURRENT_PASS_0126F74C, pass);
            e.register(FN_00E6FBB0, |_, _| Ret::default());
            let this = n070_object(e, 0x40);
            e.mem.set_u32(this + 0x18, 0x1818);
            let vertex = n070_object(e, 4);
            e.mem.set_u32(this + 0x34, vertex);
            args![this, 0x9000u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn choose_pass() {
    Diff::new(entry!(0x00bb_6b60, tree_programs::choose_pass(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.register(RENDER_STATE_00B98480, |_, _| Ret::default());
            let property = e.mem.alloc(0x28);
            let geometry = e.mem.alloc(0x10);
            e.mem.set_u32(geometry + 0xc, property);
            e.mem.set_u32(property + 0x24, 0xfffe_ffff);
            args![0u32, geometry].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_6b60, tree_programs::choose_pass(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.register(RENDER_STATE_00B98480, |_, _| Ret::default());
            let property = e.mem.alloc(0x28);
            let geometry = e.mem.alloc(0x10);
            e.mem.set_u32(geometry + 0xc, property);
            e.mem.set_u32(property + 0x24, 0x1_0000);
            args![0u32, geometry].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn copy_instances() {
    Diff::new(entry!(0x00bb_6b90, tree_programs::copy_instances(Ptr, Ptr)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.register(MEMCPY_00EC44D0, |_, _| Ret::default());
            e.set_global(HIDDEN_010B9BE8, -100000.0f32);
            e.set_global(INSTANCE_COUNT_012007B8, 3u32);
            let block = e.mem.alloc(0x60);
            e.mem.write(block, &[0xaa; 0x60]);
            let this = e.mem.alloc(0xac);
            e.mem.set_u32(this + 0xa8, block);
            let property = e.mem.alloc(0x68);
            e.mem.set_u32(property + 0x60, 1);
            e.mem.set_u32(property + 0x64, 0x6464);
            let geometry = e.mem.alloc(0x10);
            e.mem.set_u32(geometry + 0xc, property);
            args![this, geometry].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn load() {
    Diff::new(entry!(0x00bb_6060, tree_programs::load(Ptr)))
        .with(check)
        .setup(move |e, _| {
            loader_rig(e);
            vec![e.mem.alloc(0xfc)]
        })
        .run()
        .assert_same();
}

#[test]
fn load_passes() {
    Diff::new(entry!(0x00bb_64a0, tree_programs::load_passes(Ptr) -> bool))
        .with(check)
        .setup(move |e, _| {
            pass_rig(e);
            let this = e.mem.alloc(0xfc);
            for offset in [0x74, 0x78, 0x7c] {
                let shader = object(e, 1);
                e.mem.set_u32(this + offset, shader);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn construct() {
    for model in [1i32, 2] {
        Diff::new(entry!(0x00bb_6c30, tree_programs::construct(Ptr, Ptr) -> Ptr))
            .with(check)
            .setup(move |e, _| {
                rig(e);
                e.map(0x011f_9000, 0x1000);
                e.map(0x0120_0000, 0x1000);
                e.mem.set_i32(0x011f_91c0, model);
                vec![e.mem.alloc(0xfc), object(e, 0)]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn create() {
    Diff::new(entry!(0x00bb_6e30, tree_programs::create() -> Ptr))
        .with(check)
        .setup(move |e, _| {
            super::beam::creator(e, 0x00bb_6c30, &[0x00bb_6060, 0x00bb_64a0]);
            vec![]
        })
        .run()
        .assert_same();
}
