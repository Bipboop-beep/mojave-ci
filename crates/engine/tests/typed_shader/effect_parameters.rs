use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{effect_parameters, SHADER};

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const CLEAN_UP_00B8A7E0: u32 = 0x00b8_a7e0;

const NI_ALLOCATE: u32 = 0x00aa_13e0;

const CONSTANT_MAP_CONSTRUCT: u32 = 0x00b7_e330;

const RENDERER_011F9508: u32 = 0x011f_9508;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const MAP_VTABLE: u32 = 0x0f01_0000;

const ADD_GROUP: u32 = 0x0f00_0000;

const DELETE: u32 = 0x0f00_0010;

const RENDERER: u32 = 0x0f02_0000;

fn engine(e: &mut Engine) {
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
    e.register(CLEAN_UP_00B8A7E0, |_, _| Ret::default());
    e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(CONSTANT_MAP_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], MAP_VTABLE);
        a[0].into_ret()
    });
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
    e.register(ADD_GROUP, |_, _| Ret::default());
    e.register(DELETE, |_, _| Ret::default());
    e.put_vtable(MAP_VTABLE, &[0, DELETE, ADD_GROUP]);
    e.map(0x011f_9000, 0x1000);
    e.set_global::<u32>(RENDERER_011F9508, RENDERER);
}

const clean_up_DELETE: u32 = 0x0f10_0004;

const VTABLE: u32 = 0x0f11_0000;

const MEMSET: u32 = 0x00ec_61c0;

const TWO_TO_32_FLOAT: u32 = 0x0109_9378;

const HALF_DOUBLE: u32 = 0x0101_1588;

const FLAG_011F9440: u32 = 0x011f_9440;

const MEMCPY: u32 = 0x00ec_44d0;

const MAP_SET_AT: u32 = 0x0084_4700;

const EFFECT_PARAM_CONSTRUCT: u32 = 0x004e_ba20;

const EFFECT_PARAM_DESTRUCT: u32 = 0x004e_ba90;

const MAP_DESTRUCT_006E2150: u32 = 0x006e_2150;

const NI_MALLOC: u32 = 0x00aa_1070;

const NI_FREE: u32 = 0x00aa_10f0;

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

fn shader_param_engine(e: &mut Engine) {
    e.map(0x0109_9000, 0x1000);
    e.map(0x0101_1000, 0x1000);
    e.map(0x011f_9000, 0x1000);
    e.set_global(TWO_TO_32_FLOAT, 4_294_967_296.0f32);
    e.set_global(HALF_DOUBLE, 0.5f64);
}

fn destructor_engine(e: &mut Engine) {
    shader_param_engine(e);
    for addr in [
        MAP_DESTRUCT_006E2150,
        NI_FREE,
        VECTOR_DESTRUCT,
        MEMORY_DEALLOCATE,
        EFFECT_PARAM_DESTRUCT,
        0x0000_7004,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        Ret {
            eax: value,
            ..Ret::default()
        }
    });
    e.put_vtable(0x0f00_0000, &[0, 0x0000_7004]);
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::pathing::PATHING)
        .family_with_doubles(&engine_typed::save::SAVE)
}
#[test]
fn init_map() {
    Diff::new(entry!(
        0x00b8_ab10,
        effect_parameters::init_map(Ptr, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = e.mem.alloc(0x54);
        e.mem.set_u32(this + 0x3c, 0x1234);
        args![this, 5u32, 2u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b8_ab10,
        effect_parameters::init_map(Ptr, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        let this = e.mem.alloc(0x54);
        args![this, (-3i32) as u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b8_ab10,
        effect_parameters::init_map(Ptr, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        engine(e);
        e.register(NI_ALLOCATE, |_, _| 0u32.into_ret());
        let this = e.mem.alloc(0x54);
        args![this, (-3i32) as u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00b8_a7e0, effect_parameters::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
                let count = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], count);
                count.into_ret()
            });
            e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
            e.register(clean_up_DELETE, |_, _| Ret::default());
            e.put_vtable(VTABLE, &[0, clean_up_DELETE]);
            let this = e.mem.alloc(0x54);
            let kept = e.mem.alloc(8);
            e.mem.set_u32(kept, VTABLE);
            e.mem.set_u32(kept + 4, 2);
            let dropped = e.mem.alloc(8);
            e.mem.set_u32(dropped, VTABLE);
            e.mem.set_u32(dropped + 4, 1);
            e.mem.set_u32(this + 0x4c, kept);
            e.mem.set_u32(this + 0x50, dropped);
            e.mem.set_u32(this + 0x3c, 0x0e00_1000);
            e.mem.set_u32(this + 0x44, 0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn texel_offset() {
    Diff::new(entry!(
        0x00b8_a6e0,
        effect_parameters::texel_offset(Ptr, i32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        shader_param_engine(e);
        let this = e.mem.alloc(0x90);
        let buffer = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0x3c, buffer);
        for offset in (0..0x30).step_by(4) {
            e.mem.set_f32(buffer + offset, 9.0);
        }
        args![this, 0u32, 4u32, 0xffff_ffffu32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b8_a6e0,
        effect_parameters::texel_offset(Ptr, i32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        shader_param_engine(e);
        let this = e.mem.alloc(0x90);
        let buffer = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0x3c, buffer);
        for offset in (0..0x30).step_by(4) {
            e.mem.set_f32(buffer + offset, 9.0);
        }
        let _expected_y = (0.5f64 / 4_294_967_295.0) as f32;
        args![this, 1u32, 8u32, 2u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b8_a6e0,
        effect_parameters::texel_offset(Ptr, i32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        shader_param_engine(e);
        let this = e.mem.alloc(0x90);
        let buffer = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0x3c, buffer);
        for offset in (0..0x30).step_by(4) {
            e.mem.set_f32(buffer + offset, 9.0);
        }
        let _expected_y = (0.5f64 / 4_294_967_295.0) as f32;
        e.mem.set_u8(this + 0x55, 1);
        args![this, 1u32, 8u32, 2u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b8_a6e0,
        effect_parameters::texel_offset(Ptr, i32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        shader_param_engine(e);
        let this = e.mem.alloc(0x90);
        let buffer = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0x3c, buffer);
        for offset in (0..0x30).step_by(4) {
            e.mem.set_f32(buffer + offset, 9.0);
        }
        let _expected_y = (0.5f64 / 4_294_967_295.0) as f32;
        e.mem.set_u8(this + 0x55, 1);
        args![this, 3u32, 8u32, 2u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn set_pixel() {
    Diff::new(entry!(
        0x00b8_a790,
        effect_parameters::set_pixel(Ptr, u32, f32, f32, f32, f32)
    ))
    .with(check)
    .setup(|e, _| {
        shader_param_engine(e);
        let this = e.mem.alloc(0x90);
        let buffer = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0x44, buffer);
        args![this, 2u32, 1.0f32, 2.0f32, 3.0f32, -4.0f32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn select_map() {
    Diff::new(entry!(0x00b8_a7c0, effect_parameters::select_map(Ptr)))
        .with(check)
        .setup(|e, _| {
            shader_param_engine(e);
            let this = e.mem.alloc(0x90);
            e.mem.set_u32(this + 0x28, 3);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_a7c0, effect_parameters::select_map(Ptr)))
        .with(check)
        .setup(|e, _| {
            shader_param_engine(e);
            let this = e.mem.alloc(0x90);
            e.mem.set_u32(this + 0x28, 3);
            e.set_global(FLAG_011F9440, 1u8);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn copy_range() {
    Diff::new(entry!(
        0x00b8_a8b0,
        effect_parameters::copy_range(Ptr, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        shader_param_engine(e);
        e.register(MEMCPY, |_, _| Ret::default());
        let this = e.mem.alloc(0x90);
        e.mem.set_u32(this + 0x44, 0x5000);
        args![this, 3u32, 0x6000u32, 0x20u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn set_entry() {
    Diff::new(entry!(
        0x00b8_a8d0,
        effect_parameters::set_entry(Ptr, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        shader_param_engine(e);
        e.register(MAP_SET_AT, |_, _| Ret::default());
        let this = e.mem.alloc(0x90);
        args![this, 5u32, 6u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn delete() {
    Diff::new(entry!(0x00b8_a8e0, effect_parameters::delete(Ptr)))
        .with(check)
        .setup(|e, _| {
            destructor_engine(e);
            let this = e.mem.alloc(0x90);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct() {
    Diff::new(entry!(0x00b8_a9e0, effect_parameters::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            shader_param_engine(e);
            e.register(EFFECT_PARAM_CONSTRUCT, |_, _| Ret::default());
            e.register(NI_MALLOC, |_, _| Ret {
                eax: 0x8800,
                ..Ret::default()
            });
            e.register(MEMSET, |_, _| Ret::default());
            let this = e.mem.alloc(0x90);
            for offset in (0..0x88).step_by(4) {
                e.mem.set_u32(this + offset, 0xffff_ffff);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_vertex() {
    Diff::new(entry!(
        0x00b8_a760,
        effect_parameters::set_vertex(Ptr, u32, f32, f32, f32, f32)
    ))
    .with(check)
    .setup(|e, _| {
        let this = e.mem.alloc(0x80);
        let buffer = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x3c, buffer);
        args![
            this,
            1u32,
            1.5f32,
            -2.0f32,
            f32::from_bits(0x7f80_0001),
            4.0f32
        ]
        .to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn copy_pixel() {
    Diff::new(entry!(
        0x00b8_a860,
        effect_parameters::copy_pixel(Ptr, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let this = e.mem.alloc(0x80);
        let buffer = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x44, buffer);
        let source = e.mem.alloc(0x10);
        for (i, v) in [0.25f32, 0.5, 0.75, 1.0].iter().enumerate() {
            e.mem.set_f32(source + 4 * i as u32, *v);
        }
        e.mem.set_u32(source + 4, 0xff80_0002);
        args![this, 2u32, source].to_vec()
    })
    .run()
    .assert_same();
}
