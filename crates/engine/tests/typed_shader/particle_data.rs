use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::layout::BSShaderProperty;
use engine_typed::shader::{particle_data, SHADER};
use particle_data::ParticleShaderProperty as Particles;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMSET: u32 = 0x00ec_61c0;

const PARTICLE_PROPERTY_RTTI: u32 = 0x0120_0434;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const PARTICLE_COUNT_00BA52D0: u32 = 0x00ba_52d0;

const RAND: u32 = 0x00ec_adb8;

const FTOL: u32 = 0x00ec_62c0;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const ALLOCATE_00AA13E0: u32 = 0x00aa_13e0;

const FREE_SIZED_00AA1460: u32 = 0x00aa_1460;

const SHADER_PROPERTY_CONSTRUCT: u32 = 0x00ba_8e50;

const SHADER_PROPERTY_DESTROY: u32 = 0x00ba_a0e0;

const SHADER_PROPERTY_COPY_MEMBERS: u32 = 0x00ba_8b10;

const CHECK_CREATE_RENDER_PASS_ARRAY: u32 = 0x00ba_95e0;

const RENDER_PASS_ARRAY_ADD: u32 = 0x00ba_9ee0;

const SHADER_PROPERTY_GET_VIEWER_STRINGS: u32 = 0x00ba_9890;

const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

const ARRAY_SET_SIZE_0096AD30: u32 = 0x0096_ad30;

const ARRAY_SET_AT_0096AE90: u32 = 0x0096_ae90;

const TARGET_ARRAY_REMOVE_ALL: u32 = 0x004d_ffa0;

const TARGET_ARRAY_COMPACT: u32 = 0x004a_fc80;

const TARGET_ARRAY_ADD: u32 = 0x00a5_eb20;

const POINTER_ARRAY_ALLOCATE: u32 = 0x005e_0ba0;

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

const GET_PROPERTY: u32 = 0x00a5_9d30;

const STRNCMP: u32 = 0x00ec_8a19;

const BIP01_NAME_0101E460: u32 = 0x0101_e460;

const TRI_BASED_GEOM_RTTI: u32 = 0x011f_5b70;

const LIGHTING_PROPERTY_RTTI: u32 = 0x011f_a560;

const INSTANCE_INDEX_01200420: u32 = 0x0120_0420;

const BS_RANDOM_CONSTRUCT: u32 = 0x00aa_5140;

const BS_RANDOM_UNSIGNED_INT: u32 = 0x00aa_5230;

const FLOAT_MAX_01016970: u32 = 0x0101_6970;

const UNUSED_BIRTH_0107CC20: u32 = 0x0107_cc20;

const TWO_TO_32_01099378: u32 = 0x0109_9378;

const TWO_TO_MINUS_32_010229C0: u32 = 0x0102_29c0;

const DEGREES_TO_RADIANS_01023128: u32 = 0x0102_3128;

const HUNDRED_01017A40: u32 = 0x0101_7a40;

const RAND_MAX_01029790: u32 = 0x0102_9790;

const ONE_01012070: u32 = 0x0101_2070;

const DOUBLE_MAX_010231B0: u32 = 0x0102_31b0;

const ZERO_POINT_011F426C: u32 = 0x011f_426c;

const POINT_UNITIZE_004A0C10: u32 = 0x004a_0c10;

const POINT_ROTATE_004B4500: u32 = 0x004b_4500;

const POINT_TRANSFORM_00524C40: u32 = 0x0052_4c40;

const GEOMETRY_DATA_LOCK: u32 = 0x00a6_7360;

const GEOMETRY_DATA_POSITIONS: u32 = 0x00a6_7410;

const GEOMETRY_DATA_NORMALS: u32 = 0x00a6_75b0;

const GEOMETRY_DATA_UNLOCK: u32 = 0x00a6_73d0;

const STUB: AbiFn = |_, _| Ret::default();

const VTABLE: u32 = 0x0f00_1000;

const DELETE: u32 = 0x0f00_0004;

const GET_RTTI: u32 = 0x0f00_0008;

const IS_NODE: u32 = 0x0f00_000c;

fn set_text(e: &mut Engine, at: u32, text: &[u8]) {
    for (i, b) in (0u32..).zip(text) {
        e.mem.set_u8(at + i, *b);
    }
}

fn rig(e: &mut Engine, count: u32, rands: Vec<i32>) {
    for page in [
        0x0101_1000u32,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0102_2000,
        0x0102_3000,
        0x0102_9000,
        0x0107_c000,
        0x0109_9000,
        0x011c_4000,
        0x011f_4000,
        0x0120_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(FLOAT_MAX_01016970, f32::MAX);
    e.mem.set_f32(UNUSED_BIRTH_0107CC20, -10000.0);
    e.mem.set_f32(TWO_TO_32_01099378, 4_294_967_296.0);
    e.mem.set_f64(TWO_TO_MINUS_32_010229C0, 2f64.powi(-32));
    e.mem.set_f64(DEGREES_TO_RADIANS_01023128, 0.5);
    e.mem.set_f64(HUNDRED_01017A40, 100.0);
    e.mem.set_f64(RAND_MAX_01029790, 32767.0);
    e.mem.set_f64(ONE_01012070, 1.0);
    e.mem.set_f64(DOUBLE_MAX_010231B0, f64::from(f32::MAX));
    e.register_double(PARTICLE_COUNT_00BA52D0, move |_, _| count.into_ret());
    let mut queue = rands.into_iter();
    e.register_double(RAND, move |_, _| queue.next().unwrap_or(0).into_ret());
    e.register(FTOL, |_, a| {
        let value = f64::take(a, &mut 0);
        (value as i32).into_ret()
    });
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
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
    for quiet in [
        MEMORY_DEALLOCATE,
        FREE_SIZED_00AA1460,
        MEMSET,
        SHADER_PROPERTY_CONSTRUCT,
        SHADER_PROPERTY_DESTROY,
        SHADER_PROPERTY_COPY_MEMBERS,
        CHECK_CREATE_RENDER_PASS_ARRAY,
        TARGET_ARRAY_REMOVE_ALL,
        TARGET_ARRAY_COMPACT,
        VECTOR_DESTRUCT,
        POINT_UNITIZE_004A0C10,
        DELETE,
    ] {
        e.register(quiet, STUB);
    }
    e.register(TARGET_ARRAY_ADD, |e, a| {
        let object = e.mem.u32(a[1]);
        let size = e.mem.u16(a[0] + 0xa);
        let base = e.mem.u32(a[0] + 4);
        e.mem.set_u32(base + 4 * u32::from(size), object);
        e.mem.set_u16(a[0] + 0xa, size + 1);
        Ret::default()
    });

    for helper in [POINT_ROTATE_004B4500, POINT_TRANSFORM_00524C40] {
        e.register(helper, |e, a| {
            for i in 0..3 {
                let v = e.mem.f32(a[2] + 4 * i) + (i + 1) as f32;
                e.mem.set_f32(a[1] + 4 * i, v);
            }
            a[1].into_ret()
        });
    }
    e.put_vtable(VTABLE, &[0, DELETE, GET_RTTI, IS_NODE]);
    e.register(GET_RTTI, |e, a| e.mem.u32(a[0] + 0x40).into_ret());
    e.register(IS_NODE, |e, a| e.mem.u32(a[0] + 0x44).into_ret());
}

fn object(e: &mut Engine) -> u32 {
    let o = e.mem.alloc(0xc0);
    e.mem.set_u32(o, VTABLE);
    e.mem.set_u32(o + 4, 1);
    o
}

fn property(e: &mut Engine, count: u32, targets: &[u32]) -> Ptr<Particles> {
    let this = e.new_object::<Particles>();
    let data = e.mem.alloc(count.max(1) * 0x30);
    e.set(this, Particles::pInstanceData, data);
    let array = e.mem.alloc(4 * targets.len().max(1) as u32);
    for (i, t) in targets.iter().enumerate() {
        e.mem.set_u32(array + 4 * i as u32, *t);
    }
    e.mem.set_u32(this.addr() + 0x120, array);
    e.mem.set_u16(this.addr() + 0x126, targets.len() as u16);
    this
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::garbage::GARBAGE)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::process::PROCESS)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn random_lifetime_rounds_before_scaling() {
    use engine_core::x87::{control_word, set_control_word};
    let saved = control_word();
    // The single precision addition of 2^32 rounds the signed draw to 0x80000100.
    // At double precision all bits of the draw survive until the lifetime store.
    for (word, expected) in [(0x007f, 0x3f80_0001), (0x027f, 0x3f80_0000)] {
        let mut e = Engine::new();
        rig(&mut e, 1, vec![]);
        e.register(BS_RANDOM_CONSTRUCT, STUB);
        e.register(BS_RANDOM_UNSIGNED_INT, |_, a| {
            if a[1] == u32::MAX {
                0x8000_0081u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        let this = property(&mut e, 1, &[]);
        for field in [
            Particles::fLifetime,
            Particles::fNormalSpeed,
            Particles::fTextureCountX,
            Particles::fTextureCountY,
        ] {
            e.set(this, field, 1.0f32.to_bits());
        }
        e.set(this, Particles::fLifeVar, 0.45f32.to_bits());
        e.mem.set_u32(0x0120_03ec, 1);
        set_control_word(word);
        particle_data::init(&mut e, this, 0.0);
        set_control_word(saved);
        let data = e.get(this, Particles::pInstanceData);
        assert_eq!(e.mem.u32(data + 0x1c), expected, "control word {word:04x}");
    }
}

#[test]
fn init() {
    Diff::new(entry!(
        0x00ba_6e00,
        particle_data::init(Ptr<Particles>, f32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 2, vec![]);
        e.register(BS_RANDOM_CONSTRUCT, STUB);
        e.register(BS_RANDOM_UNSIGNED_INT, |_, a| {
            if a[1] == u32::MAX {
                0x8000_0000u32.into_ret()
            } else {
                (a[1] - 1).into_ret()
            }
        });
        let this = property(e, 2, &[]);
        for (field, value) in [
            (Particles::fLifetime, 4.0f32),
            (Particles::fLifeVar, 1.0),
            (Particles::fNormalSpeed, 2.0),
            (Particles::fNormalSpeedVar, 1.0),
            (Particles::fRotate, 10.0),
            (Particles::fRotateVar, 2.0),
            (Particles::fRotateSpeed, 4.0),
            (Particles::fRotateSpeedVar, 4.0),
            (Particles::fTextureCountX, 4.0),
            (Particles::fTextureCountY, 2.0),
        ] {
            e.set(this, field, value.to_bits());
        }
        e.set(this, Particles::iParticleCount, 9);
        args![this, 7.5f32].to_vec()
    })
    .goes_by_address(&[0x00aa_5140, 0x00aa_5230])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_6e00,
        particle_data::init(Ptr<Particles>, f32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 0, vec![]);
        let this = property(e, 1, &[]);
        e.set(this, Particles::iParticleCount, 3);
        args![this, 1.0f32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn emit_second() {
    Diff::new(entry!(
        0x00ba_71d0,
        particle_data::emit_second(Ptr<Particles>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 2, vec![32767, 32767, 0]);
        let target = object(e);
        let this = property(e, 2, &[target]);
        e.set(this, Particles::fRayLength, 8.0f32.to_bits());
        e.set(this, Particles::fTimer, 3.0f32.to_bits());
        args![this, 1u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_71d0,
        particle_data::emit_second(Ptr<Particles>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 1, vec![0, 32767, 0]);
        let target = object(e);
        let this = property(e, 1, &[target]);
        e.set(this, Particles::bWorldspace, 1);
        args![this, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_71d0,
        particle_data::emit_second(Ptr<Particles>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 1, vec![]);
        let this = property(e, 1, &[]);
        e.mem.set_f32(ZERO_POINT_011F426C, 5.0);
        args![this, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn instance_index() {
    Diff::new(entry!(0x00ba_73a0, particle_data::instance_index() -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e, 3, vec![]);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_73a0, particle_data::instance_index() -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e, 3, vec![]);
            let block = e.mem.alloc(0x30);
            e.mem.write(block, &[0x55; 0x30]);
            e.mem.set_u32(0x0120_0420, block);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn update_geometry() {
    Diff::new(entry!(
        0x00ba_7420,
        particle_data::update_geometry(Ptr<BSShaderProperty>, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 1, vec![]);
        let this = e.new_object::<BSShaderProperty>();
        let list = e.mem.alloc(0x14);
        let passes = e.mem.alloc(8);
        e.mem.set_u32(list + 4, passes);
        e.mem.set_u32(this.addr() + 0x3c, list);
        let pass_objects = [e.mem.alloc(8), e.mem.alloc(8)];
        e.register_double(RENDER_PASS_ARRAY_ADD, move |e, a| {
            let size = e.mem.u32(a[0] + 0x10);
            let array = e.mem.u32(a[0] + 4);
            e.mem.set_u32(array + 4 * size, pass_objects[size as usize]);
            e.mem.set_u32(a[0] + 0x10, size + 1);
            Ret::default()
        });
        args![this, 0x900u32, 0u32, 0u32, 0u32, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn copy_streams() {
    Diff::new(entry!(
        0x00ba_74a0,
        particle_data::copy_streams(Ptr<Particles>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 2, vec![0, 1, 3]);
        let skipped = object(e);
        let target = object(e);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(target + 0xb8, data);
        e.mem.set_u16(data + 8, 2);
        let positions = e.mem.alloc(0x18);
        let normals = e.mem.alloc(0x18);
        for i in 0..6 {
            e.mem.set_f32(positions + 4 * i, i as f32);
            e.mem.set_f32(normals + 4 * i, 10.0 + i as f32);
        }
        e.mem.set_u32(data + 0x20, positions);
        e.mem.set_u32(data + 0x24, normals);
        let this = property(e, 2, &[skipped, target]);
        args![this, 1u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_74a0,
        particle_data::copy_streams(Ptr<Particles>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 1, vec![1, 0]);
        let target = object(e);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(target + 0xb8, data);
        e.mem.set_u16(data + 8, 1);
        let this = property(e, 1, &[target]);
        e.set(this, Particles::bWorldspace, 1);
        args![this, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_74a0,
        particle_data::copy_streams(Ptr<Particles>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        const STREAMS_READY: u32 = 0x0f00_008c;
        rig(e, 1, vec![0, 0]);
        let target = object(e);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(target + 0xb8, data);
        e.mem.set_u16(data + 8, 1);
        let streams = e.mem.alloc(8);
        let mut slots = vec![0u32; 0x24];
        slots[0x23] = STREAMS_READY;
        e.put_vtable(0x0f00_2000, &slots);
        e.register(STREAMS_READY, |_, _| true.into_ret());
        e.mem.set_u32(streams, 0x0f00_2000);
        e.mem.set_u32(data + 0x30, streams);
        let block = e.mem.alloc(0x20);
        for i in 0..6 {
            e.mem.set_f32(block + 4 * i, 20.0 + i as f32);
        }
        e.register(GEOMETRY_DATA_LOCK, |_, _| true.into_ret());
        e.register_double(GEOMETRY_DATA_POSITIONS, move |e, a| {
            e.mem.set_u32(a[1], block);
            e.mem.set_u32(a[1] + 4, 0xc);
            Ret::default()
        });
        e.register_double(GEOMETRY_DATA_NORMALS, move |e, a| {
            e.mem.set_u32(a[1], block + 0xc);
            e.mem.set_u32(a[1] + 4, 0xc);
            Ret::default()
        });
        e.register(GEOMETRY_DATA_UNLOCK, STUB);
        let this = property(e, 1, &[target]);
        args![this, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_74a0,
        particle_data::copy_streams(Ptr<Particles>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 1, vec![0, 0, 0, 32767, 0]);
        let target = object(e);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(target + 0xb8, data);
        let skin = e.mem.alloc(0x20);
        let skin_data = e.mem.alloc(0x50);
        e.mem.set_u32(skin_data + 0x44, 1);
        e.mem.set_u32(skin + 8, skin_data);
        let bone = e.mem.alloc(0xa0);
        let parent = e.mem.alloc(0xa0);
        e.mem.set_u32(bone + 0x18, parent);
        e.mem.set_f32(bone + 0x8c, 2.0);
        e.mem.set_f32(parent + 0x8c, 4.0);
        let bones = e.mem.alloc(4);
        e.mem.set_u32(bones, bone);
        e.mem.set_u32(skin + 0x14, bones);
        e.mem.set_u32(target + 0xbc, skin);
        let this = property(e, 1, &[target]);
        args![this, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn emit_first() {
    Diff::new(entry!(
        0x00ba_7860,
        particle_data::emit_first(Ptr<Particles>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 1, vec![0, 32767, 32767, 0]);
        let target = object(e);
        let parent = object(e);
        e.mem.set_u16(target + 0xa8, 1);
        e.mem.set_u32(target + 0x18, parent);
        e.mem.set_f32(target + 0x8c, 6.0);
        e.mem.set_f32(parent + 0x90, 2.0);
        let this = property(e, 1, &[target]);
        args![this, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_7860,
        particle_data::emit_first(Ptr<Particles>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 2, vec![0, 0, 32767, 0]);
        let target = object(e);
        e.mem.set_f32(target + 0x94, 9.0);
        let this = property(e, 2, &[target]);
        args![this, 1u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn update() {
    Diff::new(entry!(
        0x00ba_7b60,
        particle_data::update(Ptr<Particles>, f32, u8, u8)
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        rig(e, 4, vec![0, 32767, 0, 32767]);
        let target = object(e);
        let mesh = e.mem.alloc(0x40);
        e.mem.set_u32(target + 0xb8, mesh);
        e.mem.set_u16(mesh + 8, 1);
        e.mem.set_f32(target + 0x8c, 7.0);
        let this = property(e, 4, &[target]);
        e.set(this, Particles::fLifetime, 4.0f32.to_bits());
        e.set(this, Particles::fMaxParticleRatio, 1.0f32.to_bits());
        e.set(this, Particles::fTimer, 9.0f32.to_bits());
        e.set(this, Particles::eEmitterType, c.word(0));
        e.set(this, Particles::iParticleCount, 3);
        let data = e.get(this, Particles::pInstanceData);
        for (i, birth) in [f32::NAN, 5.0, 12.0, 9.0].into_iter().enumerate() {
            let at = data + 0x30 * i as u32;
            e.mem.set_f32(at + 0xc, birth);
            e.mem.set_f32(at + 0x1c, 1.0);
        }
        e.mem.set_f32(data + 2 * 0x30, f32::MAX);
        args![this, 10.0f32, 0u32, 1u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_7b60,
        particle_data::update(Ptr<Particles>, f32, u8, u8)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 3, vec![]);
        let this = property(e, 3, &[]);
        e.set(this, Particles::fLifetime, 2.0f32.to_bits());
        e.set(this, Particles::fMaxParticleRatio, 1.0f32.to_bits());
        e.set(this, Particles::fTimer, 9.0f32.to_bits());
        e.set(this, Particles::eEmitterType, 2);
        e.set(this, Particles::iParticleCount, 2);
        let data = e.get(this, Particles::pInstanceData);
        for (i, birth) in [9.0f32, 5.0, 11.0].iter().enumerate() {
            let at = data + 0x30 * i as u32;
            e.mem.set_f32(at + 0xc, *birth);
            e.mem.set_f32(at + 0x1c, 1.0);
        }
        args![this, 10.0f32, 0u32, 1u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_7b60,
        particle_data::update(Ptr<Particles>, f32, u8, u8)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 1, vec![]);
        let this = property(e, 1, &[]);
        e.set(this, Particles::fLifetime, 1.0f32.to_bits());
        e.set(this, Particles::fMaxParticleRatio, 1.0f32.to_bits());
        e.set(this, Particles::eEmitterType, 2);
        e.map(0x0101_e000, 0x1000);
        set_text(e, BIP01_NAME_0101E460, b"Bip01\0");
        let name = e.mem.alloc(8);
        set_text(e, name, b"Bip01\0");
        let other = e.mem.alloc(8);
        set_text(e, other, b"Bip02\0");
        let geometry = e.mem.alloc(0xa0);
        let first = e.mem.alloc(0xa0);
        let bip = e.mem.alloc(0xa0);
        let root = e.mem.alloc(0xa0);
        e.mem.set_u32(geometry + 0x18, first);
        e.mem.set_u32(first + 8, other);
        e.mem.set_u32(first + 0x18, bip);
        e.mem.set_u32(bip + 8, name);
        e.mem.set_u32(bip + 0x18, root);
        e.mem.set_f32(bip + 0x8c, 5.0);
        e.mem.set_f32(root + 0x8c, 1.0);
        e.set(this, Particles::pMyGeometry, geometry);
        let data = e.get(this, Particles::pInstanceData);
        e.mem.set_f32(data + 0xc, 5.0);
        args![this, 2.0f32, 1u32, 1u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn construct() {
    Diff::new(entry!(
        0x00ba_7f70,
        particle_data::construct(Ptr<Particles>) -> Ptr<Particles>
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 2, vec![]);
        e.register(POINTER_ARRAY_ALLOCATE, |e, a| {
            let block = e.mem.alloc(4 * a[0] + 4);
            (block + 4).into_ret()
        });
        let this = e.new_object::<Particles>();
        args![this].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_7f70,
        particle_data::construct(Ptr<Particles>) -> Ptr<Particles>
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 1, vec![]);
        e.register(POINTER_ARRAY_ALLOCATE, |e, a| {
            e.mem.alloc(4 * a[0]).into_ret()
        });
        let this = e.new_object::<Particles>();
        args![this].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00ba_7df0, particle_data::destroy(Ptr<Particles>)))
        .with(check)
        .setup(|e, _| {
            rig(e, 2, vec![]);
            e.register(POINTER_ARRAY_ALLOCATE, |e, a| {
                let block = e.mem.alloc(4 * a[0] + 4);
                (block + 4).into_ret()
            });
            let this = e.new_object::<Particles>();
            let data = e.mem.alloc(0x60);
            e.set(this, Particles::pInstanceData, data);
            let block = e.mem.alloc(0x20);
            e.mem.set_u32(INSTANCE_INDEX_01200420, block);
            let texture = object(e);
            e.set(this, Particles::spBaseTexture, texture);
            let elements = e.mem.alloc(44) + 4;
            e.mem.set_u32(this.addr() + 0x120, elements);
            e.mem.set_u32(elements - 4, 10);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn delete() {
    Diff::new(entry!(
        0x00ba_8270,
        particle_data::delete(Ptr<Particles>, u8) -> Ptr<Particles>
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 1, vec![]);
        e.register(POINTER_ARRAY_ALLOCATE, |e, a| {
            e.mem.alloc(4 * a[0]).into_ret()
        });
        let this = e.new_object::<Particles>();
        args![this, 1u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn clone_property() {
    Diff::new(entry!(
        0x00ba_82a0,
        particle_data::clone_property(Ptr<Particles>, u32) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 1, vec![]);
        e.register(POINTER_ARRAY_ALLOCATE, |e, a| {
            e.mem.alloc(4 * a[0]).into_ret()
        });
        let this = e.new_object::<Particles>();
        args![this, 0x55u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn viewer_strings() {
    Diff::new(entry!(
        0x00ba_7f20,
        particle_data::viewer_strings(Ptr<Particles>, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e, 1, vec![]);
        e.register(POINTER_ARRAY_ALLOCATE, |e, a| {
            e.mem.alloc(4 * a[0]).into_ret()
        });
        let this = e.new_object::<Particles>();
        e.register(SHADER_PROPERTY_GET_VIEWER_STRINGS, STUB);
        e.register(NI_GET_VIEWER_STRING, |_, a| a[0].into_ret());
        e.register(ARRAY_SET_SIZE_0096AD30, STUB);
        e.register(ARRAY_SET_AT_0096AE90, STUB);
        e.mem.set_u32(PARTICLE_PROPERTY_RTTI, 0x0102_0000);
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, 1);
        e.mem.set_u16(strings + 0xa, 1);
        e.mem.set_u16(strings + 0xe, 2);
        args![this, strings].to_vec()
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
#[test]
fn collect_targets() {
    for kind in 0..4u32 {
        Diff::new(entry!(
            0x00ba_8560,
            particle_data::collect_targets(Ptr<Particles>, u32)
        ))
        .with(check)
        .setup(move |e, _| {
            let (this, node, unlit) = targets(e);
            e.set(this, Particles::eEmitterType, kind);
            vec![this.addr(), if kind < 2 { node } else { unlit }]
        })
        .run()
        .assert_same();
    }
}
fn targets(e: &mut Engine) -> (Ptr<Particles>, u32, u32) {
    rig(e, 1, vec![]);
    e.register(GET_PROPERTY, |e, a| e.mem.u32(a[0] + 0x48).into_ret());
    e.register(STRNCMP, |e, a| {
        let bip =
            e.mem.u8(a[0]) == b'B' && e.mem.u8(a[0] + 1) == b'i' && e.mem.u8(a[0] + 2) == b'p';
        u32::from(!bip).into_ret()
    });
    e.map(0x0109_b000, 0x1000);
    let this = e.new_object::<Particles>();
    let elements = e.mem.alloc(0x40);
    e.mem.set_u32(this.addr() + 0x120, elements);
    let node = object(e);
    e.mem.set_u32(node + 0x44, node);
    let geometry = object(e);
    let tri_rtti = e.mem.alloc(8);
    e.mem.set_u32(tri_rtti + 4, TRI_BASED_GEOM_RTTI);
    e.mem.set_u32(geometry + 0x40, tri_rtti);
    let lit = object(e);
    e.mem.set_u32(lit + 0x40, LIGHTING_PROPERTY_RTTI);
    e.mem.set_u32(geometry + 0x48, lit);
    let unlit = object(e);
    e.mem.set_u32(unlit + 0x40, TRI_BASED_GEOM_RTTI);
    let bip = object(e);
    e.mem.set_u32(bip + 0x44, bip);
    let bip_name = e.mem.alloc(8);
    set_text(e, bip_name, b"Bip01\0");
    e.mem.set_u32(bip + 8, bip_name);
    let hidden = object(e);
    e.mem.set_u32(hidden + 0x40, TRI_BASED_GEOM_RTTI);
    e.mem.set_u32(hidden + 0x48, lit);
    let bip_children = e.mem.alloc(4);
    e.mem.set_u32(bip_children, hidden);
    e.mem.set_u32(bip + 0xa0, bip_children);
    e.mem.set_u16(bip + 0xa6, 1);
    let name = e.mem.alloc(8);
    set_text(e, name, b"Scene\0");
    e.mem.set_u32(node + 8, name);
    let children = e.mem.alloc(12);
    for (i, c) in [geometry, bip, unlit].iter().enumerate() {
        e.mem.set_u32(children + 4 * i as u32, *c);
    }
    e.mem.set_u32(node + 0xa0, children);
    e.mem.set_u16(node + 0xa6, 3);
    e.mem.set_u32(node + 0x1c, 1);
    e.mem.set_u32(bip + 0x1c, 1);
    (this, node, unlit)
}
#[test]
fn collect_geometry() {
    Diff::new(entry!(
        0x00ba_8320,
        particle_data::collect_geometry(Ptr<Particles>, u32)
    ))
    .with(check)
    .setup(move |e, _| {
        let (this, node, _) = targets(e);
        vec![this.addr(), node]
    })
    .run()
    .assert_same();
}

#[test]
fn collect_target() {
    Diff::new(entry!(
        0x00ba_8480,
        particle_data::collect_target(Ptr<Particles>, u32)
    ))
    .with(check)
    .setup(move |e, _| {
        let (this, node, _) = targets(e);
        vec![this.addr(), node]
    })
    .run()
    .assert_same();
}
