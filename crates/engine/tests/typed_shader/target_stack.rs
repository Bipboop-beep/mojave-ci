use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{target_stack, SHADER};

const RENDERED_CUBE_MAP_RTTI_012708E4: u32 = 0x0127_08e4;

const RENDERER_011F9508: u32 = 0x011f_9508;

const RENDER_TARGET_00A9FF00: u32 = 0x00a9_ff00;

const TEXTURE_VTABLE: u32 = 0x0e00_0000;

const GET_RTTI: u32 = 0x0e01_0008;

const WIDTH: u32 = 0x0e01_0094;

const HEIGHT: u32 = 0x0e01_0098;

const BUFFER_OF: u32 = 0x0e01_00a4;

fn engine(e: &mut Engine, base: u32) -> (u32, u32) {
    e.map(0x011f_9000, 0x1000);
    e.set_global(RENDERER_011F9508, 0x0e10_0000u32);
    let mut slots = vec![0u32; 0x2a];
    slots[2] = GET_RTTI;
    slots[0x25] = WIDTH;
    slots[0x26] = HEIGHT;
    slots[0x29] = BUFFER_OF;
    e.put_vtable(TEXTURE_VTABLE, &slots);
    let rtti = e.mem.alloc(8);
    e.mem.set_u32(rtti + 4, base);
    e.register_double(GET_RTTI, move |_, _| rtti.into_ret());
    e.register(WIDTH, |_, _| 64u32.into_ret());
    e.register(HEIGHT, |_, _| 32u32.into_ret());
    let buffer = e.mem.alloc(0x14);
    let inner = e.mem.alloc(0x14);
    e.mem.set_u32(inner + 0x10, 5);
    e.mem.set_u32(buffer + 0x10, inner);
    e.mem.set_u32(buffer + 8, 16);
    e.mem.set_u32(buffer + 0xc, 16);
    e.register_double(BUFFER_OF, move |_, _| buffer.into_ret());
    e.register(RENDER_TARGET_00A9FF00, |_, _| 0x0e20_0000u32.into_ret());
    let texture = e.mem.alloc(0x50);
    e.mem.set_u32(texture, TEXTURE_VTABLE);
    e.mem.set_u32(texture + 0x4c, buffer);
    (texture, buffer)
}

fn target(e: &mut Engine, width: u32, height: u32, word: u32) -> u32 {
    let target = e.mem.alloc(0x14);
    let inner = e.mem.alloc(0x14);
    e.mem.set_u32(inner + 0x10, word);
    e.mem.set_u32(target + 0x10, inner);
    e.mem.set_u32(target + 8, width);
    e.mem.set_u32(target + 0xc, height);
    target
}

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const DESTRUCTOR_00B6A520: u32 = 0x00b6_a520;

const FREE_00AA1460: u32 = 0x00aa_1460;

const VECTOR_DESTRUCTOR_00EC5FCE: u32 = 0x00ec_5fce;

const NI_OBJECT_DOWN_00A5D3D0: u32 = 0x00a5_d3d0;

const POINTER_STACK_COUNT_011FA020: u32 = 0x011f_a020;

const POINTER_STACK_011FA024: u32 = 0x011f_a024;

const OBJECT_VTABLE: u32 = 0x6000;

const DELETE: u32 = 0x7004;

fn b051_engine(e: &mut Engine) {
    e.map(0x011f_a000, 0x1000);
    for no_op in [
        DESTRUCTOR_00B6A520,
        FREE_00AA1460,
        VECTOR_DESTRUCTOR_00EC5FCE,
        NI_OBJECT_DOWN_00A5D3D0,
        DELETE,
    ] {
        e.register(no_op, |_, _| Ret::default());
    }

    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.put_vtable(OBJECT_VTABLE, &[0, DELETE]);
}

fn object(e: &mut Engine, count: u32) -> u32 {
    let object = e.mem.alloc(8);
    e.mem.set_u32(object, OBJECT_VTABLE);
    e.mem.set_u32(object + 4, count);
    object
}

const ALLOCATE_00AA13E0: u32 = 0x00aa_13e0;

const WATER_SHADER_PROPERTY_CONSTRUCT: u32 = 0x00b6_abb0;

const WATER_COPY_MEMBERS_00B6A6C0: u32 = 0x00b6_a6c0;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
}
#[test]
fn select_target() {
    Diff::new(entry!(0x00b6_b180, target_stack::select_target(Ptr, Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let (texture, _buffer) = engine(e, RENDERED_CUBE_MAP_RTTI_012708E4);
            let kept = target(e, 16, 16, 0);
            args![texture, kept].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_b180, target_stack::select_target(Ptr, Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let (texture, _buffer) = engine(e, RENDERED_CUBE_MAP_RTTI_012708E4);
            let _kept = target(e, 16, 16, 0);
            let small = target(e, 16, 8, 0);
            args![texture, small].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_b180, target_stack::select_target(Ptr, Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let (texture, _buffer) = engine(e, RENDERED_CUBE_MAP_RTTI_012708E4);
            let _kept = target(e, 16, 16, 0);
            let _small = target(e, 16, 8, 0);
            args![texture, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_b180, target_stack::select_target(Ptr, Ptr) -> u32))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let (texture, buffer) = engine(e, 0);
            let candidate = match c.word(0) {
                0 => target(e, 64, 32, 5),
                1 => target(e, 63, 32, 5),
                2 => target(e, 64, 31, 5),
                3 => {
                    let replacement = target(e, 64, 32, 7);
                    let mut next = buffer;
                    e.register_double(BUFFER_OF, move |_, _| {
                        std::mem::replace(&mut next, replacement).into_ret()
                    });
                    e.register_double(RENDER_TARGET_00A9FF00, move |_, a| {
                        assert_eq!(a[0], replacement);
                        0x0e20_0000u32.into_ret()
                    });
                    target(e, 64, 32, 6)
                }
                _ => 0,
            };
            args![texture, candidate].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn hold() {
    Diff::new(entry!(0x00b6_aed0, target_stack::hold(Ptr, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(IMPORT_INTERLOCKED_INCREMENT, |_, _| Ret::default());
            let slot = e.mem.alloc(4);
            args![slot, 0x500u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_aed0, target_stack::hold(Ptr, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(IMPORT_INTERLOCKED_INCREMENT, |_, _| Ret::default());
            let slot = e.mem.alloc(4);
            args![slot, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00b6_aef0, target_stack::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            b051_engine(e);
            let this = e.mem.alloc(0x40);
            let last = object(e, 1);
            let shared = object(e, 5);
            e.mem.set_u32(this + 8, last);
            e.mem.set_u32(this + 0x34, shared);
            e.mem.set_u32(this + 0x20, shared);
            e.mem.set_u32(this + 0x28, shared);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn push() {
    Diff::new(entry!(0x00b6_b050, target_stack::push(u32)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            b051_engine(e);
            let old = object(e, 1);
            let new = match c.word(0) {
                0 => object(e, 0),
                1 => old,
                _ => 0,
            };
            e.mem.set_u32(POINTER_STACK_011FA024 + 8, old);
            e.mem.set_u32(POINTER_STACK_COUNT_011FA020, 2);
            args![new].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_b050, target_stack::push(u32)))
        .with(check)
        .setup(|e, _| {
            b051_engine(e);
            let old = object(e, 1);
            let new = object(e, 0);
            e.mem.set_u32(POINTER_STACK_011FA024 + 8, old);
            e.mem.set_u32(POINTER_STACK_COUNT_011FA020, 10);
            args![new].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn top() {
    Diff::new(entry!(0x00b6_b100, target_stack::top() -> u32))
        .with(check)
        .setup(|e, _| {
            b051_engine(e);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_b100, target_stack::top() -> u32))
        .with(check)
        .setup(|e, _| {
            b051_engine(e);
            e.mem.set_u32(POINTER_STACK_COUNT_011FA020, 2);
            e.mem.set_u32(POINTER_STACK_011FA024 + 4, 0x55);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn clone_water() {
    Diff::new(entry!(0x00b6_ade0, target_stack::clone_water(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            e.register(ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(WATER_SHADER_PROPERTY_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(WATER_COPY_MEMBERS_00B6A6C0, |_, _| Ret::default());
            args![0x400u32, 0x77u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_ade0, target_stack::clone_water(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            e.register(WATER_SHADER_PROPERTY_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(WATER_COPY_MEMBERS_00B6A6C0, |_, _| Ret::default());
            e.register(ALLOCATE_00AA13E0, |_, _| 0u32.into_ret());
            args![0x400u32, 0x77u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn create_water() {
    Diff::new(entry!(0x00b6_ae60, target_stack::create_water() -> u32))
        .with(check)
        .setup(|e, _| {
            e.register(ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(WATER_SHADER_PROPERTY_CONSTRUCT, |_, a| {
                (a[0] + 1).into_ret()
            });
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_ae60, target_stack::create_water() -> u32))
        .with(check)
        .setup(|e, _| {
            e.register(WATER_SHADER_PROPERTY_CONSTRUCT, |_, a| {
                (a[0] + 1).into_ret()
            });
            e.register(ALLOCATE_00AA13E0, |_, _| 0u32.into_ret());
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn pop() {
    Diff::new(entry!(0x00b6_b0b0, target_stack::pop()))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_a000, 0x1000);
            e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
                let v = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], v);
                v.into_ret()
            });
            e.put_vtable(0x0f00_1000, &[0, 0x0f00_0004]);
            e.register(0x0f00_0004, |_, _| Ret::default());
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, 0x0f00_1000);
            e.mem.set_u32(object + 4, 1);
            e.set_global(POINTER_STACK_COUNT_011FA020, 2u32);
            e.set_global(POINTER_STACK_011FA024 + 4, object);
            vec![]
        })
        .run()
        .assert_same();
}
