//! Differential tests for the 10 remaining `gamebryo-016` animation functions:
//! `00a35860`, `00a36070`, `00a36890`, `00a38de0`, `00a3c340`, `00a3c570`,
//! `00a40980`, `00a409b0`, `00a409d0`, `00a40a00`.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{
    blend_interp, blend_transform, float_interpolator, forwarding, multi_target, ANIMATION,
};
use engine_typed::crt::CRT;
use engine_typed::dispatch::DISPATCH;
use engine_typed::particles::PARTICLES;

const OPERATOR_NEW: u32 = 0x00aa_13e0;
const TIME_CONTROLLER_CONSTRUCT: u32 = 0x00a6_d220;
const TIME_CONTROLLER_REGISTER_STREAMABLES: u32 = 0x00a6_d0f0;
const BASE_REG_STREAMABLES: u32 = 0x00a8_1fe0;
const INTERLOCKED_INC: u32 = 0x00fd_f1c0;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

#[test]
fn forwarding_and_multi_target_ctor() {
    Diff::new(entry!(
        0x00a3_5860,
        forwarding::bs_multi_target_tread_transf_controller_register_streamables(Ptr, Ptr) -> bool
    ))
    .goes_by_address(&[0x00a5_d3a0])
    .family(&ANIMATION)
    .family(&PARTICLES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let ok = case.word(0) == 1;
        e.register_double(TIME_CONTROLLER_REGISTER_STREAMABLES, move |_, _| {
            ok.into_ret()
        });
        vec![0x5000, 0x6000]
    })
    .goes_by_address(&[TIME_CONTROLLER_REGISTER_STREAMABLES])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a3_8de0,
        forwarding::return_zero(Ptr, u32) -> u32
    ))
    .goes_by_address(&[0x00a5_d3a0])
    .family(&ANIMATION)
    .inputs(&[Input::Word])
    .setup(|_, case| vec![0x5000, case.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a3_6070,
        multi_target::construct_with_counts(Ptr, u32, u32) -> Ptr
    ))
    .goes_by_address(&[0x00a5_d3a0])
    .family(&ANIMATION)
    .family(&DISPATCH)
    .family(&CRT)
    .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 3])])
    .setup(|e, case| {
        super::gamebryo_heap(e);
        super::interp_ctor_env(e);
        e.register(TIME_CONTROLLER_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(INTERLOCKED_INC, |e, a| {
            let v = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], v);
            v.into_ret()
        });
        let this = e.mem.alloc(0x44);
        vec![this, case.word(0), case.word(1)]
    })
    .goes_by_address(&[TIME_CONTROLLER_CONSTRUCT])
    .run()
    .assert_same();
}

#[test]
fn blend_interp_and_float_interpolator_ctors() {
    Diff::new(entry!(
        0x00a3_6890,
        blend_interp::construct_default(Ptr) -> Ptr
    ))
    .goes_by_address(&[0x00a5_d3a0])
    .family(&ANIMATION)
    .setup(|e, _| {
        super::interp_ctor_env(e);
        let this = e.mem.alloc(0x34);
        e.mem.write(this, &[0xee; 0x34]);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a3_c340,
        float_interpolator::construct_with_data(Ptr, Ptr) -> Ptr
    ))
    .goes_by_address(&[0x00a5_d3a0])
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        super::interp_ctor_env(e);
        e.register(INTERLOCKED_INC, |e, a| {
            let v = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], v);
            v.into_ret()
        });
        let this = e.mem.alloc(0x18);
        let data = if case.word(0) == 1 {
            let d = e.mem.alloc(0x18);
            e.mem.set_u32(d + 4, 2);
            d
        } else {
            0
        };
        vec![this, data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a3_c570,
        float_interpolator::create_object() -> Ptr
    ))
    .family(&ANIMATION)
    .goes_by_address(&[OPERATOR_NEW, 0x00a5_d3a0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        super::interp_ctor_env(e);
        let ok = case.word(0) == 1;
        e.register_double(OPERATOR_NEW, move |e, a| {
            if ok {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn blend_transform_ctors_factory_and_register() {
    Diff::new(entry!(
        0x00a4_0980,
        blend_transform::construct(Ptr, u32, f32, u32) -> Ptr
    ))
    .goes_by_address(&[0x00a5_d3a0])
    .family(&ANIMATION)
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 2])])
    .setup(|e, case| {
        super::interp_ctor_env(e);
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        let this = e.mem.alloc(0x30);
        vec![this, case.word(0), 0.25f32.to_bits(), case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_09b0,
        blend_transform::construct_default(Ptr) -> Ptr
    ))
    .goes_by_address(&[0x00a5_d3a0])
    .family(&ANIMATION)
    .setup(|e, _| {
        super::interp_ctor_env(e);
        let this = e.mem.alloc(0x30);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_09d0,
        blend_transform::create_object() -> Ptr
    ))
    .family(&ANIMATION)
    .goes_by_address(&[OPERATOR_NEW, 0x00a5_d3a0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        super::interp_ctor_env(e);
        let ok = case.word(0) == 1;
        e.register_double(OPERATOR_NEW, move |e, a| {
            if ok {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_0a00,
        blend_transform::register_streamables(Ptr, Ptr) -> bool
    ))
    .goes_by_address(&[0x00a5_d3a0])
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let ok = case.word(0) == 1;
        e.register_double(BASE_REG_STREAMABLES, move |_, _| ok.into_ret());
        let this = e.mem.alloc(0x30);
        e.mem.set_u8(this + 0xc, 1); // manager controlled -> no item loop
        vec![this, 0x6000]
    })
    .goes_by_address(&[BASE_REG_STREAMABLES])
    .run()
    .assert_same();
}
