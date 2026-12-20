use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{screen_quad, SHADER};

const EFFECT_CONSTRUCT_00BA4080: u32 = 0x00ba_4080;

const BS_SHADER_CONSTRUCT_00BE2200: u32 = 0x00be_2200;

const SET_UP_00BE0870: u32 = 0x00be_0870;

const SET_UP_00C04030: u32 = 0x00c0_4030;

const RIG_CONSTRUCTOR: u32 = 0x0f9f_0000;

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const NEW_PASS_00E804D0: u32 = 0x00e8_04d0;

const CREATE_NEW_STAGE: u32 = 0x00e7_edf0;

const SETUP_DEFAULT_STAGE: u32 = 0x00be_0cf0;

const SET_FILTER_MODE: u32 = 0x00e7_def0;

const PASS_SET_STAGE: u32 = 0x00e8_02b0;

const NEW_RENDER_STATES_00E7F5D0: u32 = 0x00e7_f5d0;

const SET_RENDER_STATE_00E7F430: u32 = 0x00e7_f430;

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

fn calls(e: &Engine, addr: u32) -> Vec<Vec<u32>> {
    let log = e.call_log.as_ref().unwrap();
    log.iter()
        .filter(|c| c.0 == addr)
        .map(|c| c.1.clone())
        .collect()
}

fn stages(e: &Engine, pass: u32) -> Vec<(u32, [u32; 3], u32)> {
    let set: Vec<u32> = calls(e, PASS_SET_STAGE)
        .iter()
        .filter(|a| a[0] == pass)
        .map(|a| a[2])
        .collect();
    let setups = calls(e, SETUP_DEFAULT_STAGE);
    let filters = calls(e, SET_FILTER_MODE);
    set.iter()
        .map(|stage| {
            let setup = setups.iter().find(|a| a[0] == *stage).unwrap();
            let filter = filters.iter().find(|a| a[0] == *stage).unwrap();
            (setup[1], [setup[2], setup[3], setup[4]], filter[1])
        })
        .collect()
}

const CURRENT_PASS_0126F74C: u32 = 0x0126_f74c;

const TEXTURE_TO_STAGE_00BA38F0: u32 = 0x00ba_38f0;

const STAGE_UPDATE_00E7EB00: u32 = 0x00e7_eb00;

const CURRENT_GEOMETRY_011F91E0: u32 = 0x011f_91e0;

const DEFAULT_011F4288: u32 = 0x011f_4288;

const PASS_DEVICE_00E7F7C0: u32 = 0x00e7_f7c0;

const TEXTURE_DESTRUCT_00BA3A00: u32 = 0x00ba_3a00;

const MEMORY_DEALLOCATE_00AA4060: u32 = 0x00aa_4060;

const ARRAY_SET_AT_00BA3AA0: u32 = 0x00ba_3aa0;

const EFFECT_DESTRUCT_00BA3D30: u32 = 0x00ba_3d30;

fn with_slots(e: &mut Engine, vtable: u32, base: u32, offsets: &[u32]) -> u32 {
    let top = offsets.iter().max().copied().unwrap_or(0);
    let mut slots = vec![0u32; (top / 4 + 1) as usize];
    for offset in offsets {
        slots[(offset / 4) as usize] = base + offset;
        e.register(base + offset, |_, _| Ret::default());
    }
    e.put_vtable(vtable, &slots);
    let object = e.mem.alloc(0x100);
    e.mem.set_u32(object, vtable);
    object
}

const SHADER_SLOTS: u32 = 0x0e20_0000;

fn stage_rig(e: &mut Engine, count: u16, stages: &[u32]) -> (u32,) {
    rig(e);
    e.map(0x0126_f000, 0x1000);
    let this = e.mem.alloc(0xd0);
    let textures = e.mem.alloc(4 * u32::from(count));
    e.mem.set_u32(textures + 4, 0x4000);
    e.mem.set_u32(this + 0x98, textures);
    e.mem.set_u16(this + 0x9e, count);
    let pass = e.mem.alloc(0x70);
    let array = e.mem.alloc(4 * (stages.len() as u32).max(1));
    for (index, stage) in stages.iter().enumerate() {
        e.mem.set_u32(array + 4 * index as u32, *stage);
    }
    e.mem.set_u32(pass + 0x24, array);
    e.set_global(CURRENT_PASS_0126F74C, pass);
    for callee in [TEXTURE_TO_STAGE_00BA38F0, STAGE_UPDATE_00E7EB00] {
        e.register(callee, |_, _| Ret::default());
    }
    (this,)
}

fn stage(e: &mut Engine, count: u32) -> u32 {
    let stage = e.mem.alloc(0x70);
    e.mem.set_u32(stage + 8, 0x77);
    e.mem.set_u32(stage + 0x60, count);
    stage
}

const MAP_SLOTS: u32 = 0x0e23_0000;

const DEVICE_SLOTS: u32 = 0x0e25_0000;

const PARAM_SET_PIXEL_CONSTANT_00B8A790: u32 = 0x00b8_a790;
fn check(entry: (u32, AbiFn)) -> Diff {
    Diff::new(entry)
        .control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::render::RENDER)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn construct_effect() {
    check(entry!(0x00c0_4600, screen_quad::construct_effect(Ptr) -> Ptr))
        .setup(|e, _| {
            e.register(EFFECT_CONSTRUCT_00BA4080, |_, a| a[0].into_ret());
            let this = e.mem.alloc(0x5c);
            e.mem.write(this, &[0xcc; 0x5c]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct() {
    check(entry!(0x00c0_4570, screen_quad::construct(Ptr) -> Ptr))
        .setup(|e, _| {
            for target in [
                BS_SHADER_CONSTRUCT_00BE2200,
                EFFECT_CONSTRUCT_00BA4080,
                SET_UP_00BE0870,
                SET_UP_00C04030,
            ] {
                e.register(target, |_, a| a[0].into_ret());
            }
            let this = e.mem.alloc(0xcc);
            e.mem.write(this, &[0xcc; 0xcc]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn create_declaration() {
    check(entry!(0x00c0_4030, screen_quad::create_declaration(Ptr)))
        .setup(|e, _| {
            rig(e, RIG_CONSTRUCTOR, &[]);
            e.call(RIG_CONSTRUCTOR, &args![SHADER]);
            args![SHADER].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn assign_parameters() {
    check(entry!(
        0x00c0_4090,
        screen_quad::assign_parameters(Ptr, u32)
    ))
    .setup(|e, _| {
        rig(e);
        let this = e.mem.alloc(0xd0);
        let param = e.mem.alloc(0x90);
        let vertex_map = object(e, 0);
        let old = object(e, 1);
        e.mem.set_u32(param + 0x4c, vertex_map);
        e.mem.set_u32(this + 0x30, old);
        args![this, param].to_vec()
    })
    .run()
    .assert_same();
    check(entry!(
        0x00c0_4090,
        screen_quad::assign_parameters(Ptr, u32)
    ))
    .setup(|e, _| {
        rig(e);
        let this = e.mem.alloc(0xd0);
        let param = e.mem.alloc(0x90);
        let vertex_map = object(e, 0);
        let old = object(e, 1);
        e.mem.set_u32(param + 0x4c, vertex_map);
        e.mem.set_u32(this + 0x30, old);
        e.mem.set_u32(this + 0xcc, 0);
        args![this, param].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn create_pass() {
    check(entry!(0x00c0_4120, screen_quad::create_pass(Ptr) -> bool))
        .setup(|e, _| {
            rig(e);
            e.map(0x0126_f000, 0x1000);
            let this = with_slots(e, 0x0e21_0000, SHADER_SLOTS, &[0x150]);
            let vertex = object(e, 0);
            let pixel = object(e, 0);
            let old_vertex = object(e, 1);
            e.mem.set_u32(this + 0xc4, vertex);
            e.mem.set_u32(this + 0xc8, pixel);
            e.mem.set_u16(this + 0x9c, 2);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x14, 5);
            e.mem.set_u32(pass + 0x5c, old_vertex);
            e.register_double(NEW_PASS_00E804D0, move |e, a| {
                e.mem.set_u32(a[0], pass);
                Ret::default()
            });
            let stage = e.mem.alloc(0x70);
            e.mem.set_u32(stage + 0x60, 1);
            e.register_double(CREATE_NEW_STAGE, move |e, a| {
                e.mem.set_u32(a[0], stage);
                Ret::default()
            });
            for callee in [
                SETUP_DEFAULT_STAGE,
                PASS_SET_STAGE,
                SET_RENDER_STATE_00E7F430,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            e.register(NEW_RENDER_STATES_00E7F5D0, |_, _| 0x0e22_0000u32.into_ret());
            args![this].to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00c0_4120, screen_quad::create_pass(Ptr) -> bool))
        .setup(|e, _| {
            rig(e);
            e.map(0x0126_f000, 0x1000);
            let this = with_slots(e, 0x0e21_0000, SHADER_SLOTS, &[0x150]);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x30, 0x0e22_0000);
            e.register_double(NEW_PASS_00E804D0, move |e, a| {
                e.mem.set_u32(a[0], pass);
                Ret::default()
            });
            e.register(SET_RENDER_STATE_00E7F430, |_, _| Ret::default());
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn bind_stages() {
    check(entry!(0x00c0_4310, screen_quad::bind_stages(Ptr, u32)))
        .setup(|e, _| {
            let (this,) = stage_rig(e, 4, &[0, 0, 0]);
            let first = stage(e, 1);
            let array = e.mem.u32(e.global::<u32>(CURRENT_PASS_0126F74C) + 0x24);
            e.mem.set_u32(array, first);
            e.mem.set_u32(array + 4, first);
            e.mem.set_u32(array + 8, 0);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00c0_4310, screen_quad::bind_stages(Ptr, u32)))
        .setup(|e, _| {
            let (this,) = stage_rig(e, 2, &[0]);
            let only = stage(e, 0);
            let array = e.mem.u32(e.global::<u32>(CURRENT_PASS_0126F74C) + 0x24);
            e.mem.set_u32(array, only);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00c0_4310, screen_quad::bind_stages(Ptr, u32)))
        .setup(|e, _| {
            let (this,) = stage_rig(e, 1, &[]);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn configure_stage() {
    check(entry!(0x00c0_43f0, screen_quad::configure_stage(Ptr, u32)))
        .setup(|e, _| {
            rig(e);
            e.map(0x0126_f000, 0x1000);
            e.map(0x011f_9000, 0x1000);
            let geometry = e.mem.alloc(0xc0);
            let holder = e.mem.alloc(4);
            e.mem.set_u32(holder, geometry);
            e.set_global(CURRENT_GEOMETRY_011F91E0, holder);
            let inner = e.mem.alloc(0x40);
            e.mem.set_u32(inner + 0x34, 0x3434);
            e.mem.set_u32(geometry + 0xb8, inner);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x44, 0x4444);
            e.mem.set_u32(pass + 0x5c, 0x5c5c);
            e.set_global(CURRENT_PASS_0126F74C, pass);
            let pixel_map = with_slots(e, 0x0e24_0000, MAP_SLOTS, &[0x78]);
            let vertex_map = e.mem.alloc(8);
            e.mem.set_u32(vertex_map, e.mem.u32(pixel_map));
            let this = e.mem.alloc(0xd0);
            e.mem.set_u32(this + 0x30, pixel_map);
            e.mem.set_u32(this + 0x34, vertex_map);
            args![this, 9u32].to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00c0_43f0, screen_quad::configure_stage(Ptr, u32)))
        .setup(|e, _| {
            rig(e);
            e.map(0x0126_f000, 0x1000);
            e.map(0x011f_9000, 0x1000);
            let geometry = e.mem.alloc(0xc0);
            let holder = e.mem.alloc(4);
            e.mem.set_u32(holder, geometry);
            e.set_global(CURRENT_GEOMETRY_011F91E0, holder);
            let inner = e.mem.alloc(0x40);
            e.mem.set_u32(inner + 0x34, 0x3434);
            e.mem.set_u32(geometry + 0xb8, inner);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x44, 0x4444);
            e.set_global(CURRENT_PASS_0126F74C, pass);
            let pixel_map = with_slots(e, 0x0e24_0000, MAP_SLOTS, &[0x78]);
            let vertex_map = e.mem.alloc(8);
            e.mem.set_u32(vertex_map, e.mem.u32(pixel_map));
            let this = e.mem.alloc(0xd0);
            e.mem.set_u32(this + 0x34, vertex_map);
            let _word = DEFAULT_011F4288;
            e.mem.set_u32(pass + 0x5c, 0);
            e.mem.set_u32(geometry + 0x20, 0x2020);
            e.mem.set_u32(this + 0x30, 0);
            args![this, 9u32].to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00c0_43f0, screen_quad::configure_stage(Ptr, u32)))
        .setup(|e, _| {
            rig(e);
            e.map(0x0126_f000, 0x1000);
            e.map(0x011f_9000, 0x1000);
            let geometry = e.mem.alloc(0xc0);
            let holder = e.mem.alloc(4);
            e.mem.set_u32(holder, geometry);
            e.set_global(CURRENT_GEOMETRY_011F91E0, holder);
            let inner = e.mem.alloc(0x40);
            e.mem.set_u32(inner + 0x34, 0x3434);
            e.mem.set_u32(geometry + 0xb8, inner);
            let pass = e.mem.alloc(0x70);
            e.mem.set_u32(pass + 0x44, 0x4444);
            e.set_global(CURRENT_PASS_0126F74C, pass);
            let pixel_map = with_slots(e, 0x0e24_0000, MAP_SLOTS, &[0x78]);
            let vertex_map = e.mem.alloc(8);
            e.mem.set_u32(vertex_map, e.mem.u32(pixel_map));
            let this = e.mem.alloc(0xd0);
            e.mem.set_u32(this + 0x34, vertex_map);
            let _word = DEFAULT_011F4288;
            e.mem.set_u32(pass + 0x5c, 0);
            e.mem.set_u32(geometry + 0x20, 0x2020);
            e.mem.set_u32(this + 0x30, pixel_map);
            args![this, 9u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn clear_stages() {
    check(entry!(0x00c0_4490, screen_quad::clear_stages(Ptr, u32)))
        .setup(|e, _| {
            let (this,) = stage_rig(e, 3, &[0, 0]);
            let first = stage(e, 1);
            let second = stage(e, 1);
            let pass = e.global::<u32>(CURRENT_PASS_0126F74C);
            let array = e.mem.u32(pass + 0x24);
            e.mem.set_u32(array, first);
            e.mem.set_u32(array + 4, second);
            let device = with_slots(e, 0x0e26_0000, DEVICE_SLOTS, &[0xdc]);
            e.register_double(PASS_DEVICE_00E7F7C0, move |_, _| device.into_ret());
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy_effect() {
    check(entry!(0x00c0_4620, screen_quad::destroy_effect(Ptr)))
        .setup(|e, _| {
            rig(e);
            for callee in [
                TEXTURE_DESTRUCT_00BA3A00,
                MEMORY_DEALLOCATE_00AA4060,
                ARRAY_SET_AT_00BA3AA0,
                EFFECT_DESTRUCT_00BA3D30,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x5c);
            let texture = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x58, texture);
            let parameter = with_slots(e, 0x0e27_0000, 0x0e28_0000, &[0]);
            let parameters = e.mem.alloc(4);
            e.mem.set_u32(parameters, parameter);
            e.mem.set_u32(this + 0x1c, parameters);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update() {
    check(entry!(0x00c0_46e0, screen_quad::update(Ptr, u32) -> bool))
        .setup(|e, _| {
            engine(e, &[PARAM_SET_PIXEL_CONSTANT_00B8A790]);
            let this = e.mem.alloc(0x60);
            let parameters = e.mem.alloc(8);
            e.mem.set_u32(parameters, 0x88);
            e.mem.set_u32(this + 0x1c, parameters);
            e.mem.set_u32(this + 0x5c, 0x7f80_0001);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
