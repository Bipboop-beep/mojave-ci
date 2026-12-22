use super::query_support::{
    alloc_floats, map_collision_globals, register_alloc_stubs, POINTS_EQUAL, ROUNDING_BY_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::collision::{intersector_base, COLLISION};

const FAKE_FIND: u32 = 0x00fa_1000;
const FAKE_PSEUDO: u32 = 0x00fa_1004;
const FAKE_CONTACT: u32 = 0x00fa_1008;

fn make_intersector(e: &mut Engine, max_time: f32, step: f32, threshold: f32, iters: i32) -> u32 {
    let vtable = e.mem.alloc(0x18);
    e.mem.set_u32(vtable + 0x08, FAKE_FIND);
    e.mem.set_u32(vtable + 0x0c, FAKE_PSEUDO);
    e.mem.set_u32(vtable + 0x10, FAKE_CONTACT);
    let this = e.mem.alloc(0x38);
    e.mem.set_u32(this, vtable);
    e.mem.set_f32(this + 0x04, max_time);
    e.mem.set_f32(this + 0x08, step);
    e.mem.set_f32(this + 0x0c, 1.0 / step);
    e.mem.set_f32(this + 0x10, threshold);
    e.mem.set_i32(this + 0x14, iters);
    e.mem.set_u32(this + 0x18, 0);
    e.mem.set_u32(this + 0x1c, 0x7f7f_ffff);
    this
}

#[test]
fn intersector_lifecycle_getters_and_test() {
    Diff::new(entry!(
        0x00ea_e720,
        intersector_base::construct(Ptr, f32, f32, f32, i32) -> Ptr
    ))
    .family(&COLLISION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        map_collision_globals(e);
        let this = e.mem.alloc(0x38);
        let (max_t, step, thresh, iters) = if c.word(0) == 0 {
            (2.5f32, 0.003f32, 0.0001f32, 16i32)
        } else {
            (f32::from_bits(0x7f80_0001), 0.1f32, 0.01f32, 0i32)
        };
        vec![
            this,
            max_t.to_bits(),
            step.to_bits(),
            thresh.to_bits(),
            iters as u32,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_e770,
        intersector_base::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&COLLISION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        register_alloc_stubs(e, true);
        let this = e.mem.alloc(0x38);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_e6f0,
        intersector_base::contact_time(Ptr) -> f64
    ))
    .family(&COLLISION)
    .inputs(&[Input::Of(&[0x3f80_0000, 0x7f7f_ffff, 0x7f80_0001])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x38);
        e.mem.set_u32(this + 0x1c, c.word(0));
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_e700,
        intersector_base::contact_point(Ptr) -> Ptr
    ))
    .family(&COLLISION)
    .setup(|e, _| vec![e.mem.alloc(0x38)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_e710,
        intersector_base::contact_normal(Ptr) -> Ptr
    ))
    .family(&COLLISION)
    .setup(|e, _| vec![e.mem.alloc(0x38)])
    .run()
    .assert_same();

    Diff::new((0x00ea_e6e0, intersector_base::test_entry as AbiFn))
        .family(&COLLISION)
        .setup(|e, _| {
            let this = make_intersector(e, 1.0, 0.01, 0.001, 4);
            e.register(FAKE_FIND, |_, _| Ret {
                eax: 0x55aa,
                st0: 2.25,
                ..Ret::default()
            });
            vec![this, 0x1111, 0x2222]
        })
        .run()
        .assert_same();
}

#[test]
fn intersector_find_all_paths() {
    Diff::new(entry!(0x00ea_e7a0, intersector_base::find(Ptr, Ptr, Ptr)))
        .family(&COLLISION)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .setup(|e, c| {
            map_collision_globals(e);
            e.register(FAKE_CONTACT, |_, _| Ret::default());
            e.register(POINTS_EQUAL, |e, a| {
                (0..3)
                    .all(|i| e.mem.u32(a[0] + 4 * i) == e.mem.u32(a[1] + 4 * i))
                    .into_ret()
            });
            let v0 = alloc_floats(e, &[0.0, 0.0, 0.0]);
            let v1 = alloc_floats(e, &[0.0, 0.0, 1.0]);
            let case = c.word(0);
            let (max_t, iters, same_vel): (f32, i32, bool) = match case {
                2 => (10.0, 8, true),
                5 => (5.0, 8, false),
                7 => (10.0, 0, false),
                8 => (10.0, 8, false),
                _ => (10.0, 8, false),
            };
            let this = make_intersector(e, max_t, 0.001, 0.0001, iters);
            e.register_double(FAKE_PSEUDO, move |_, a| {
                let t = f32::from_bits(a[3]);
                let val = match case {
                    0 => -1.0,                         // overlapping at t=0
                    1 => 0.0,                          // touching at t=0
                    2 => 4.0 - 2.0 * t,                // equal velocities
                    3 => 4.0 + 2.0 * t,                // separating at t=0
                    4 => 4.0 - 0.1 * t,                // p(max)>0, end_slope<0
                    5 => 4.0 - 0.5 * t - t * t,        // Newton overshoots max_time
                    6 => 4.0 - 2.0 * t,                // converges in 1 step
                    7 => 4.0 - 2.0 * t,                // max_iterations == 0
                    8 => 1.0 - 2.0 * t + 1.5 * t * t,  // multi-step then derivative >= 0
                    _ => (2.0 - t) * (2.0 - t) - 0.01, // multi-step Newton convergence
                };
                Ret {
                    st0: f64::from(val),
                    ..Ret::default()
                }
            });
            vec![this, v0, if same_vel { v0 } else { v1 }]
        })
        .goes_by_address(&[0x0043_90c0])
        .run()
        .assert_same();
}
