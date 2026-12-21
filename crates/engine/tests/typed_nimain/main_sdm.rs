//! Differential tests for `NiMainSDM` (`00a89cc0`, `00a8a5f0`).

use super::math_world::object_world;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{main_sdm, NIMAIN};

const INITIALIZED: u32 = 0x011f_5b80;
const CONSTRUCTED_COUNT: u32 = 0x011f_5b84;
const SHARED_POINT: u32 = 0x011f_426c;
const SET_START_HOOK: u32 = 0x00aa_2060;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_NEW: u32 = 0x00aa_13e0;
const ARRAY_SET_AT: u32 = 0x0096_ae90;

const FIXED_STRING_FROM_TEXT: u32 = 0x00a5_b690;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const CONSTRUCT_ARRAY: u32 = 0x0040_1050;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;

const EXTERNAL_STEPS: &[u32] = &[
    0x00a5_b630,
    0x00a8_13c0,
    0x00a2_9680,
    0x00a8_1520,
    0x00a6_2110,
    0x00a7_e930,
    0x00a8_fd80,
    0x00a8_fa50,
    0x00a7_4da0,
];

#[test]
fn main_sdm_init_and_construct() {
    Diff::new(entry!(0x00a8_9cc0, main_sdm::init()))
        .goes_by_address(&[0x00a8_13c0])
        .family(&NIMAIN)
        .goes_by_address(&[
            NI_ALLOC,
            0x00ec_61c0,
            0x00a6_42a0,
            NI_NEW,
            ARRAY_SET_AT,
            CONSTRUCT_ARRAY,
            FIXED_STRING_CONSTRUCT,
            0x00a2_9680,
            0x00a8_1520,
            0x00a6_2110,
            0x00a7_e930,
            0x00a8_fd80,
            0x00a8_fa50,
            0x00a7_4da0,
        ])
        .control_words(&[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            object_world(e);
            super::math_world::stream_lifecycle_doubles(e);
            e.map(0x0101_e000, 0x1000);
            e.map(0x0109_b000, 0x1000);
            e.map(0x011a_a000, 0x1000);
            e.map(0x011f_6000, 0x1000);
            let empty_handle = 0;
            e.mem.set_u32(EMPTY_FIXED_STRING, empty_handle);
            e.mem.set_u8(INITIALIZED, c.word(0) as u8);
            e.mem.set_u32(SHARED_POINT, 0x3f80_0000);
            e.mem.set_u32(SHARED_POINT + 4, 0x4000_0000);
            e.mem.set_u32(SHARED_POINT + 8, 0x4040_0000);
            e.register(0x00ec_61c0, |e, a| {
                e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
                a[0].into_ret()
            });
            e.register(0x00a6_42a0, |e, a| {
                let buckets = e.mem.u32(a[0] + 8);
                let node = e.mem.alloc(12);
                e.mem.set_u32(node, e.mem.u32(buckets));
                e.mem.set_u32(node + 4, a[1]);
                e.mem.set_u32(node + 8, a[2]);
                e.mem.set_u32(buckets, node);
                e.mem.set_u32(a[0] + 0xc, e.mem.u32(a[0] + 0xc) + 1);
                Ret::default()
            });
            e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
            e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(ARRAY_SET_AT, |e, a| {
                let arr = a[0];
                let idx = a[1];
                let val = e.mem.u32(a[2]);
                let base = e.mem.u32(arr + 4);
                if base != 0 {
                    e.mem.set_u32(base + 4 * idx, val);
                }
                let sz = e.mem.u16(arr + 0x0a);
                if idx >= u32::from(sz) {
                    e.mem.set_u16(arr + 0x0a, (idx + 1) as u16);
                }
                Ret::default()
            });
            e.register(MEMORY_MANAGER_ALLOCATE, |e, a| {
                e.mem.alloc(a[1].max(1)).into_ret()
            });
            e.register(CONSTRUCT_ARRAY, |e, a| {
                for i in 0..a[2] {
                    e.call(a[3], &args![a[0] + i * a[1]]);
                }
                Ret::default()
            });
            e.register_double(FIXED_STRING_CONSTRUCT, move |e, a| {
                e.mem.set_u32(a[0], empty_handle);
                a[0].into_ret()
            });
            e.register_double(FIXED_STRING_FROM_TEXT, move |_, _| empty_handle.into_ret());
            for &step in EXTERNAL_STEPS {
                e.register(step, |_, _| Ret::default());
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_a5f0, main_sdm::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[SET_START_HOOK])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 5])])
        .setup(|e, c| {
            e.map(0x011f_5000, 0x1000);
            e.mem.set_u32(CONSTRUCTED_COUNT, c.word(0));
            e.register(SET_START_HOOK, |_, _| 0u32.into_ret());
            vec![e.mem.alloc(4)]
        })
        .run()
        .assert_same();
}
