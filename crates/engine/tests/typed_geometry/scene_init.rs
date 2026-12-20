use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::geometry::{scene_init, GEOMETRY};

fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&GEOMETRY)
        .family_with_doubles(&engine_typed::ai::AI)
        .family_with_doubles(&engine_typed::forms::FORMS)
        .family_with_doubles(&engine_typed::magic::MAGIC)
        .family_with_doubles(&engine_typed::particles::PARTICLES)
        .family_with_doubles(&engine_typed::scene::SCENE)
}

fn base(e: &mut Engine, mode: u32) -> Vec<u32> {
    e.map(ZERO_POINT, 12);
    e.map(FIXED_STRING_EMPTY, 4);
    for i in 0..3 {
        e.mem.set_u32(ZERO_POINT + 4 * i, 0x8000_0000 + i);
    }
    e.register_double(FIXED_STRING_FROM_TEXT, move |_, _| {
        if mode == 1 {
            0x828u32.into_ret()
        } else {
            Ret::default()
        }
    });
    e.register(INTERLOCKED_DECREMENT, |_, _| Ret::default());
    e.register(MODIFIER_CONSTRUCTOR, |e, a| {
        let handle = e.mem.u32(a[1]);
        e.mem.set_u32(a[0] + 4, handle);
        e.mem.set_u32(a[0] + 8, a[2]);
        Ret::default()
    });
    vec![e.mem.alloc(0x60), mode * 0x104]
}

#[test]
fn modifiers() {
    Diff::new(entry!(0x00c5_fc70, scene_init::strip_update(Ptr, u32, f32) -> Ptr))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let mut args = base(e, c.word(0));
            args.push(0x7f80_0001);
            args
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00c6_0100,
        scene_init::simple_color(Ptr, u32, Ptr, Ptr, Ptr, f32, f32, f32, f32, f32, f32) -> Ptr
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let mut args = base(e, c.word(0));
        for i in 0..3 {
            let color = e.mem.alloc(16);
            for j in 0..4 {
                e.mem.set_u32(color + 4 * j, i * 16 + j);
            }
            args.push(color);
        }
        args.extend([1, 0x7f80_0001, 0x8000_0000, 3, 5, 7]);
        args
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00c6_33b0, scene_init::parent_velocity(Ptr, u32) -> Ptr))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| base(e, c.word(0)))
        .with(check)
        .run()
        .assert_same();
}

#[test]
fn storage() {
    Diff::new(entry!(0x00c5_a9d0, scene_init::portal_graph(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.map(NI_REF_OBJECT_COUNT, 4);
            for addr in [
                INTERLOCKED_INCREMENT,
                ARRAY_CONSTRUCT,
                SIMPLE_ARRAY_INIT,
                NI_POINTER_ASSIGN,
            ] {
                e.register(addr, |_, _| Ret::default());
            }
            let graph = e.mem.alloc(0x78);
            for off in (0..0x78).step_by(4) {
                e.mem.set_u32(graph + off, 0xabab_abab);
            }
            vec![graph]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_edc0, scene_init::append(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            e.register(ARRAY_APPEND, |e, a| {
                let value = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], value);
                Ret::default()
            });
            vec![e.mem.alloc(16), 0xcafe]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00c5_bb10, scene_init::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            e.register(DESTRUCTOR_BODY, |_, _| Ret::default());
            vec![e.mem.alloc(16)]
        })
        .run()
        .assert_same();
}

const ARRAY_APPEND: u32 = 0x007c_b2e0;
const ARRAY_CONSTRUCT: u32 = 0x004b_0260;
const DESTRUCTOR_BODY: u32 = 0x004a_4650;
const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
const FIXED_STRING_FROM_TEXT: u32 = 0x00a5_b690;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const MODIFIER_CONSTRUCTOR: u32 = 0x00c3_16a0;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NI_REF_OBJECT_COUNT: u32 = 0x011f_4400;
const SIMPLE_ARRAY_INIT: u32 = 0x0082_2860;
const ZERO_POINT: u32 = 0x011f_426c;
