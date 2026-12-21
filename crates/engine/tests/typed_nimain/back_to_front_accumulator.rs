//! Differential tests for `NiBackToFrontAccumulator` (`00aa0a20`..`00aa0fc0`), including
//! `ROUNDING_BY_THREAD` and 24-bit vs 53-bit rounding distinction on `Sort`.

use super::math_world::{
    build_pointer_list, object_world, pool_world, with_cw, ROUNDING_BY_THREAD, WORKER_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::layout::NiBackToFrontAccumulator;
use engine_typed::nimain::{back_to_front_accumulator, NIMAIN};

const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const POOL_LOCK_FN: u32 = 0x0040_fbf0;
const LIST_REMOVE_ALL: u32 = 0x00b7_1300;
const ACCUM_FINISH: u32 = 0x00aa_0fe0;
const BASE_IS_EQUAL: u32 = 0x00ba_87d0;
const COPY_MEMBERS: u32 = 0x00aa_1000;
const DEFAULT_BOUND: u32 = 0x011f_4288;
const RENDERER_GLOBAL: u32 = 0x011f_4748;
const FAKE_SORT: u32 = 0x00ff_2260;
const FAKE_RENDER: u32 = 0x00ff_2264;

#[test]
fn back_to_front_accumulator_lifecycle_and_registration() {
    Diff::new(entry!(0x00aa_0e50, back_to_front_accumulator::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|_, _| vec![])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00aa_0fc0,
        back_to_front_accumulator::accumulator_construct(Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        vec![e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_0f00,
        back_to_front_accumulator::construct(
            Ptr<NiBackToFrontAccumulator>,
        ) -> Ptr<NiBackToFrontAccumulator>
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0x2c, 0x1234_5678);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_0dc0,
        back_to_front_accumulator::destruct(Ptr<NiBackToFrontAccumulator>)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, POOL_LOCK_FN, LIST_REMOVE_ALL])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        object_world(e);
        pool_world(e, 0);
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(LIST_REMOVE_ALL, |_, _| Ret::default());
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0x24, 0x7000);
        e.mem.set_u32(this + 0x28, 0x8000);
        let elems: Vec<u32> = (0..c.word(0)).map(|i| 0x4000 + i * 0x10).collect();
        build_pointer_list(e, this + 0x0c, &elems);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_0f30,
        back_to_front_accumulator::scalar_deleting_destructor(Ptr, u32) -> Ptr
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
        vec![e.mem.alloc(0x30), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_0ae0,
        back_to_front_accumulator::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_IS_EQUAL])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let eq = c.word(0);
        e.register_double(BASE_IS_EQUAL, move |_, _| eq.into_ret());
        vec![e.mem.alloc(0x30), e.mem.alloc(0x30)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_0f50,
        back_to_front_accumulator::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, COPY_MEMBERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0) != 0;
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        e.register(COPY_MEMBERS, |_, _| Ret::default());
        vec![e.mem.alloc(0x30), e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_0e60,
        back_to_front_accumulator::register_object_array(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[POOL_LOCK_FN, 0x0043_a080])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        pool_world(e, 1);
        let this = e.mem.alloc(0x30);
        let count = c.word(0);
        let buf = e.mem.alloc((count.max(1)) * 4);
        for i in 0..count {
            e.mem.set_u32(buf + 4 * i, 0x5000 + i * 0x10);
        }
        let array = e.mem.alloc(8);
        e.mem.set_u32(array, buf);
        e.mem.set_u32(array + 4, count);
        vec![this, array]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_0d00,
        back_to_front_accumulator::finish_accumulating(Ptr<NiBackToFrontAccumulator>)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[POOL_LOCK_FN, ACCUM_FINISH])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        pool_world(e, 0);
        e.register(FAKE_SORT, |_, _| Ret::default());
        e.register(FAKE_RENDER, |_, _| Ret::default());
        e.register(ACCUM_FINISH, |_, _| Ret::default());
        e.mem
            .set_u32(RENDERER_GLOBAL, if c.word(0) == 0 { 0 } else { 0x9900 });
        let acc_vt = e.mem.alloc(0xb0);
        e.mem.set_u32(acc_vt + 0xa4, FAKE_SORT);
        let geom_vt = e.mem.alloc(0xe0);
        e.mem.set_u32(geom_vt + 0xdc, FAKE_RENDER);
        let g1 = e.mem.alloc(0x10);
        let g2 = e.mem.alloc(0x10);
        e.mem.set_u32(g1, geom_vt);
        e.mem.set_u32(g2, geom_vt);
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this, acc_vt);
        let items = e.mem.alloc(12);
        e.mem.set_u32(items, g1);
        e.mem
            .set_u32(items + 4, if c.word(0) == 2 { 0 } else { g2 });
        e.mem.set_u32(items + 8, g2);
        e.mem.set_u32(this + 0x1c, 3);
        e.mem.set_u32(this + 0x24, items);
        build_pointer_list(e, this + 0x0c, &[g1, g2]);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn back_to_front_accumulator_pivot_quicksort_and_sort() {
    Diff::new(entry!(
        0x00aa_0a20,
        back_to_front_accumulator::choose_pivot(Ptr<NiBackToFrontAccumulator>, i32, i32) -> f64
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        let triples: [[f32; 3]; 7] = [
            [1.0, 2.0, 3.0],
            [1.0, 3.0, 2.0],
            [2.0, 3.0, 1.0],
            [2.0, 1.0, 3.0],
            [3.0, 1.0, 2.0],
            [3.0, 2.0, 1.0],
            [f32::NAN, 2.5, -1.5],
        ];
        let vals = triples[c.word(0) as usize];
        let depths = e.mem.alloc(12);
        for (i, &v) in vals.iter().enumerate() {
            e.mem.set_f32(depths + 4 * i as u32, v);
        }
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0x28, depths);
        vec![this, 0, 2]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_0b40,
        back_to_front_accumulator::sort_objects_by_depth(Ptr<NiBackToFrontAccumulator>, i32, i32)
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let cases: &[&[f32]] = &[
            &[4.0],
            &[5.5, -1.25, 3.0, 3.0, 0.0, 9.75, -8.5],
            &[1.0, 2.0, 3.0, 4.0, 5.0],
            &[9.0, 7.0, 5.0, 3.0, 1.0],
        ];
        let vals = cases[c.word(0) as usize];
        let items = e.mem.alloc(vals.len() as u32 * 4);
        let depths = e.mem.alloc(vals.len() as u32 * 4);
        for (i, &v) in vals.iter().enumerate() {
            e.mem
                .set_u32(items + 4 * i as u32, 0x3000 + i as u32 * 0x10);
            e.mem.set_f32(depths + 4 * i as u32, v);
        }
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0x24, items);
        e.mem.set_u32(this + 0x28, depths);
        let last = vals.len() as i32 - 1;
        vec![this, 0, last as u32]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00aa_0c00,
        back_to_front_accumulator::sort(Ptr<NiBackToFrontAccumulator>)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_FREE])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        e.mem.set_f32(DEFAULT_BOUND, 0.25);
        e.mem.set_f32(DEFAULT_BOUND + 4, -0.5);
        e.mem.set_f32(DEFAULT_BOUND + 8, 0.75);
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(NI_FREE, |_, _| Ret::default());
        let camera = e.mem.alloc(0x90);
        e.mem.set_f32(camera + 0x68, 0.57735026);
        e.mem.set_f32(camera + 0x74, -0.57735026);
        e.mem.set_f32(camera + 0x80, 0.57735026);
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 8, camera);
        if c.word(0) == 0 {
            return vec![this];
        }
        let mut objs = Vec::new();
        for (i, pos) in [
            Some([1.3333334f32, -2.7182817, std::f32::consts::PI]),
            None,
            Some([-10.12345, 4.56789, 0.9876543]),
            Some([0.0001234, 1.0, 0.0001234]),
        ]
        .iter()
        .enumerate()
        {
            let obj = e.mem.alloc(0x30);
            if let Some(p) = pos {
                let b = e.mem.alloc(0x10);
                e.mem.set_f32(b, p[0]);
                e.mem.set_f32(b + 4, p[1]);
                e.mem.set_f32(b + 8, p[2]);
                e.mem.set_u32(obj + 0x20, b);
            }
            if c.word(0) == 2 && i == 0 {
                let items = e.mem.alloc(16);
                let depths = e.mem.alloc(16);
                e.mem.set_u32(this + 0x20, 4);
                e.mem.set_u32(this + 0x24, items);
                e.mem.set_u32(this + 0x28, depths);
            }
            objs.push(obj);
        }
        let list_addr = if c.word(0) == 2 {
            let ext = e.mem.alloc(0xc);
            e.mem.set_u32(this + 0x18, ext);
            ext
        } else {
            this + 0x0c
        };
        build_pointer_list(e, list_addr, &objs);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn back_to_front_accumulator_sort_distinguishes_24_bit_and_53_bit_rounding() {
    let run_mode = |cw: u16| -> u32 {
        let mut e = Engine::new();
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(NI_FREE, |_, _| Ret::default());
        let camera = e.mem.alloc(0x90);
        e.mem.set_f32(camera + 0x68, 1.0);
        e.mem.set_f32(camera + 0x74, 1.0);
        e.mem.set_f32(camera + 0x80, 1.0);
        let obj = e.mem.alloc(0x30);
        let bound = e.mem.alloc(0x10);
        let two_m24 = f32::from_bits(0x3380_0000);
        e.mem.set_f32(bound, two_m24);
        e.mem.set_f32(bound + 4, 1.0);
        e.mem.set_f32(bound + 8, two_m24);
        e.mem.set_u32(obj + 0x20, bound);
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 8, camera);
        build_pointer_list(&mut e, this + 0x0c, &[obj]);
        with_cw(cw, || {
            back_to_front_accumulator::sort(&mut e, Ptr::new(this));
        });
        let depths = e.mem.u32(this + 0x28);
        e.mem.u32(depths)
    };
    assert_ne!(run_mode(MAIN_THREAD), run_mode(WORKER_THREAD));
}

#[test]
fn back_to_front_accumulator_sort_nan_pivot_order() {
    // Expected item orders derived from FalloutNV.exe `00aa0a20` (`ChoosePivot`) and `00aa0b40`
    // (`00aa0b84` high scan, `00aa0b97` low scan), where both scans stop on unordered (NaN on
    // either side).
    const A: u32 = 0x3000;
    const B: u32 = 0x3010;
    const C: u32 = 0x3020;
    const D: u32 = 0x3030;
    const CASES: &[(&[f32], &[u32], &[u32])] = &[
        (&[3.0, f32::NAN, 1.0], &[A, B, C], &[B, C, A]),
        (&[f32::NAN, 3.0, 1.0], &[A, B, C], &[C, B, A]),
        (&[2.0, 1.0, f32::NAN], &[A, B, C], &[B, C, A]),
        (&[4.0, f32::NAN, 2.0, 1.0], &[A, B, C, D], &[D, C, A, B]),
    ];

    fn init_sort_arrays(e: &mut Engine, vals: &[f32], initial_items: &[u32]) -> (u32, u32) {
        let items = e.mem.alloc(vals.len() as u32 * 4);
        let depths = e.mem.alloc(vals.len() as u32 * 4);
        for (i, (&v, &item)) in vals.iter().zip(initial_items.iter()).enumerate() {
            e.mem.set_u32(items + 4 * i as u32, item);
            e.mem.set_f32(depths + 4 * i as u32, v);
        }
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0x24, items);
        e.mem.set_u32(this + 0x28, depths);
        (this, items)
    }

    Diff::new(entry!(
        0x00aa_0b40,
        back_to_front_accumulator::sort_objects_by_depth(Ptr<NiBackToFrontAccumulator>, i32, i32)
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let (vals, initial_items, _) = CASES[c.word(0) as usize];
        let (this, _) = init_sort_arrays(e, vals, initial_items);
        let last = vals.len() as i32 - 1;
        vec![this, 0, last as u32]
    })
    .run()
    .assert_same();

    for &(vals, initial_items, expected_items) in CASES {
        let mut e = Engine::new();
        let (this, items) = init_sort_arrays(&mut e, vals, initial_items);
        back_to_front_accumulator::sort_objects_by_depth(
            &mut e,
            Ptr::new(this),
            0,
            vals.len() as i32 - 1,
        );
        let actual: Vec<u32> = (0..vals.len() as u32)
            .map(|i| e.mem.u32(items + 4 * i))
            .collect();
        assert_eq!(actual, expected_items, "order mismatch for depths {vals:?}");
    }
}
