//! Differential tests for `NiAlphaAccumulator` (`00a9b4f0`..`00a9b850`), including
//! `ROUNDING_BY_THREAD` and 24-bit vs 53-bit rounding distinction on `Sort`.

use super::math_world::{
    build_pointer_list, object_world, pool_world, with_cw, ROUNDING_BY_THREAD, WORKER_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{alpha_accumulator, NIMAIN};

const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const POOL_LOCK_FN: u32 = 0x0040_fbf0;
const LIST_REMOVE_ALL: u32 = 0x00b7_1300;
const ALLOCATE_NODE: u32 = 0x0043_a010;
const LIST_ADD_TAIL: u32 = 0x00b5_8570;
const LOAD_BINARY_FWD: u32 = 0x00aa_0ac0;
const REG_STREAMABLES_FWD: u32 = 0x00aa_0ad0;
const COPY_MEMBERS_FWD: u32 = 0x00aa_0ab0;
const BASE_IS_EQUAL: u32 = 0x00ba_87d0;
const DEFAULT_BOUND: u32 = 0x011f_4288;
const RENDERER_GLOBAL: u32 = 0x011f_4748;
const FAKE_RENDER: u32 = 0x00ff_2280;

fn make_geometry(e: &mut Engine, vt: u32, prop_flags: u16, geom_flags: u32) -> u32 {
    let g = e.mem.alloc(0xa4);
    let prop = e.mem.alloc(0x20);
    e.mem.set_u16(prop + 0x18, prop_flags);
    e.mem.set_u32(g, vt);
    e.mem.set_u32(g + 0x30, geom_flags);
    e.mem.set_u32(g + 0x9c, prop);
    g
}

#[test]
fn alpha_accumulator_rtti_thunks_destructor_and_clone() {
    Diff::new(entry!(0x00a9_b530, alpha_accumulator::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|_, _| vec![])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_b4f0,
        alpha_accumulator::load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LOAD_BINARY_FWD])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        e.register(LOAD_BINARY_FWD, |_, _| Ret::default());
        vec![e.mem.alloc(0x34), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_b500,
        alpha_accumulator::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[REG_STREAMABLES_FWD])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let ok = c.word(0);
        e.register_double(REG_STREAMABLES_FWD, move |_, _| ok.into_ret());
        vec![e.mem.alloc(0x34), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_b510,
        alpha_accumulator::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_IS_EQUAL])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let ok = c.word(0);
        e.register_double(BASE_IS_EQUAL, move |_, _| ok.into_ret());
        vec![e.mem.alloc(0x34), e.mem.alloc(0x34)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_b540,
        alpha_accumulator::scalar_deleting_destructor(Ptr, u8) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, POOL_LOCK_FN, LIST_REMOVE_ALL, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        pool_world(e, 0);
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(LIST_REMOVE_ALL, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![e.mem.alloc(0x34), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_b730,
        alpha_accumulator::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, COPY_MEMBERS_FWD])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .expect_stops(|c| c.word(0) == 0)
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0) != 0;
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        e.register(COPY_MEMBERS_FWD, |_, _| Ret::default());
        let this = e.mem.alloc(0x34);
        e.mem.set_u8(this + 0x30, 0);
        e.mem.set_u8(this + 0x31, 1);
        vec![this, e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();
}

#[test]
fn alpha_accumulator_registration_and_sort() {
    Diff::new(entry!(
        0x00a9_b790,
        alpha_accumulator::register_object_array(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ALLOCATE_NODE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        e.mem.set_u32(RENDERER_GLOBAL, 0x9900);
        e.register(FAKE_RENDER, |_, _| Ret::default());
        e.register(ALLOCATE_NODE, |e, _| e.mem.alloc(0xc).into_ret());
        let vt = e.mem.alloc(0xe0);
        e.mem.set_u32(vt + 0xdc, FAKE_RENDER);
        let g_no_alpha = make_geometry(e, vt, 0x0000, 0);
        let g_no_sort = make_geometry(e, vt, 0x2001, 0);
        let g_bit6 = make_geometry(e, vt, 0x0001, 0x40);
        let g_sort1 = make_geometry(e, vt, 0x0001, 0);
        let g_sort2 = make_geometry(e, vt, 0x0001, 0);
        let elems = [g_no_alpha, g_no_sort, g_bit6, g_sort1, g_sort2];
        let buf = e.mem.alloc(elems.len() as u32 * 4);
        for (i, &g) in elems.iter().enumerate() {
            e.mem.set_u32(buf + 4 * i as u32, g);
        }
        let array = e.mem.alloc(8);
        e.mem.set_u32(array, buf);
        e.mem.set_u32(array + 4, elems.len() as u32);
        let this = e.mem.alloc(0x34);
        e.mem.set_u8(this + 0x30, c.word(0) as u8);
        vec![this, array]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_b850,
        alpha_accumulator::register_object(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LIST_ADD_TAIL])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        object_world(e);
        e.mem.set_u32(RENDERER_GLOBAL, 0x9900);
        e.register(FAKE_RENDER, |_, _| Ret::default());
        e.register(LIST_ADD_TAIL, |_, _| Ret::default());
        let vt = e.mem.alloc(0xe0);
        e.mem.set_u32(vt + 0xdc, FAKE_RENDER);
        let (pflags, gflags) = match c.word(0) {
            0 => (0x0000, 0),
            1 => (0x2001, 0),
            2 => (0x0001, 0x40),
            _ => (0x0001, 0),
        };
        let geom = make_geometry(e, vt, pflags, gflags);
        let this = e.mem.alloc(0x34);
        e.mem.set_u8(this + 0x30, 1);
        vec![this, geom]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_b570, alpha_accumulator::sort(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NI_ALLOC, NI_FREE])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            object_world(e);
            e.mem.set_f32(DEFAULT_BOUND, 0.25);
            e.mem.set_f32(DEFAULT_BOUND + 4, -0.5);
            e.mem.set_f32(DEFAULT_BOUND + 8, 0.75);
            e.mem.set_f32(DEFAULT_BOUND + 0xc, 0.125);
            e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
            e.register(NI_FREE, |_, _| Ret::default());
            let camera = e.mem.alloc(0x90);
            e.mem.set_f32(camera + 0x68, 0.57735026);
            e.mem.set_f32(camera + 0x74, -0.57735026);
            e.mem.set_f32(camera + 0x80, 0.57735026);
            let this = e.mem.alloc(0x34);
            e.mem.set_u32(this + 8, camera);
            if c.word(0) == 0 {
                return vec![this];
            }
            e.mem.set_u8(this + 0x31, u8::from(c.word(0) == 2));
            e.mem.set_u8(this + 0x32, u8::from(c.word(0) == 3));
            let mut objs = Vec::new();
            for (pos, iface_depth) in [
                (
                    Some([1.3333334f32, -2.7182817, std::f32::consts::PI, 0.5]),
                    4.25f32,
                ),
                (None, -1.5),
                (Some([-10.12345, 4.56789, 0.9876543, 1.25]), 0.75),
            ] {
                let obj = e.mem.alloc(0xa4);
                e.mem.set_f32(obj + 0x90, iface_depth);
                if let Some(p) = pos {
                    let b = e.mem.alloc(0x10);
                    e.mem.set_f32(b, p[0]);
                    e.mem.set_f32(b + 4, p[1]);
                    e.mem.set_f32(b + 8, p[2]);
                    e.mem.set_f32(b + 0xc, p[3]);
                    e.mem.set_u32(obj + 0x20, b);
                }
                objs.push(obj);
            }
            build_pointer_list(e, this + 0x0c, &objs);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn alpha_accumulator_sort_distinguishes_24_bit_and_53_bit_rounding() {
    let run_mode = |cw: u16| -> u32 {
        let mut e = Engine::new();
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(NI_FREE, |_, _| Ret::default());
        let camera = e.mem.alloc(0x90);
        e.mem.set_f32(camera + 0x68, 1.0);
        e.mem.set_f32(camera + 0x74, 1.0);
        e.mem.set_f32(camera + 0x80, 1.0);
        let obj = e.mem.alloc(0xa4);
        let bound = e.mem.alloc(0x10);
        let two_m24 = f32::from_bits(0x3380_0000);
        e.mem.set_f32(bound, two_m24);
        e.mem.set_f32(bound + 4, 1.0);
        e.mem.set_f32(bound + 8, two_m24);
        e.mem.set_f32(bound + 0xc, 0.25);
        e.mem.set_u32(obj + 0x20, bound);
        let this = e.mem.alloc(0x34);
        e.mem.set_u32(this + 8, camera);
        e.mem.set_u8(this + 0x31, 1);
        build_pointer_list(&mut e, this + 0x0c, &[obj]);
        with_cw(cw, || {
            alpha_accumulator::sort(&mut e, Ptr::new(this));
        });
        let depths = e.mem.u32(this + 0x28);
        e.mem.u32(depths)
    };
    assert_ne!(run_mode(MAIN_THREAD), run_mode(WORKER_THREAD));
}
