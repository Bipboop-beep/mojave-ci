//! `NiParticles`'s natives against their translations: RTTI, consistency, clone and viewer
//! strings.

use super::math_world::{all_viewer_doubles, make_pointer_map, object_world};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{particles, NIMAIN};

const ALLOCATE: u32 = 0x00aa_13e0;
const AV_OBJECT_CONSTRUCT: u32 = 0x00a5_aa20;
const PROPERTY_STATE_CONSTRUCT: u32 = 0x00a8_9ab0;
const CLONE_MAP_SET_AT: u32 = 0x00b5_7ea0;
const FAKE_SET_MODEL: u32 = 0x00ff_2c00;
const RTTI: u32 = 0x011f_5f64;
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;

#[test]
fn particles_get_rtti() {
    Diff::new(entry!(0x00a9_b1b0, particles::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();
}

#[test]
fn particles_calculate_consistency() {
    Diff::new(entry!(
        0x00a9_b230,
        particles::calculate_consistency(Ptr, u32) -> u32
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Word])
    .setup(|e, c| {
        let this = e.mem.alloc(0xc4);
        let data = e.mem.alloc(0x40);
        e.mem.set_u16(data + 0x0e, 0xf123);
        e.mem.set_u32(this + 0xb8, data);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn particles_create_clone() {
    Diff::new(entry!(0x00a9_b250, particles::create_clone(Ptr, Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[
            ALLOCATE,
            AV_OBJECT_CONSTRUCT,
            PROPERTY_STATE_CONSTRUCT,
            CLONE_MAP_SET_AT,
        ])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .expect_stops(|c| c.word(0) == 0)
        .setup(|e, c| {
            object_world(e);
            if c.word(0) == 1 {
                e.register(ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
            } else {
                e.register(ALLOCATE, |_, _| 0u32.into_ret());
            }
            e.register(AV_OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(PROPERTY_STATE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(CLONE_MAP_SET_AT, |_, _| Ret::default());
            e.register(FAKE_SET_MODEL, |_, _| Ret::default());
            let mut slots = vec![0u32; 0x40];
            slots[0xe4 / 4] = FAKE_SET_MODEL;
            e.put_vtable(0x010a_11d4, &slots);
            let this = e.mem.alloc(0xc4);
            let cloning = e.mem.alloc(0x10);
            let map = make_pointer_map(e, &[]);
            e.mem.set_u32(cloning, map);
            vec![this, cloning]
        })
        .run()
        .assert_same();
}

#[test]
fn particles_get_viewer_strings() {
    Diff::new(entry!(0x00a9_b2e0, particles::get_viewer_strings(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[0x0096_ae90, 0x00aa_1070])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            object_world(e);
            all_viewer_doubles(e);
            e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
            e.register(0x00a3_05b0, |_, _| Ret::default());
            e.register(0x00a7_fb20, |_, _| 0x7777_0002u32.into_ret());
            e.mem.set_u32(RTTI, 0x5151_0001);
            e.register(GET_VIEWER_STRING, |_, _| 0x7777_0001u32.into_ret());
            e.register(ARRAY_SET_SIZE, |_, _| Ret::default());
            e.register(ARRAY_SET_AT, |_, _| Ret::default());
            let this = e.mem.alloc(0xc4);
            let strings = e.mem.alloc(0x10);
            let (capacity, size) = match c.word(0) {
                0 => (4u16, 2u16),
                1 => (3, 3),
                2 => (0, 0),
                _ => (1, 0),
            };
            e.mem.set_u16(strings + 8, capacity);
            e.mem.set_u16(strings + 0xa, size);
            e.mem.set_u16(strings + 0xe, 5);
            vec![this, strings]
        })
        .run()
        .assert_same();
}
