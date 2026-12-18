//! Differential tests for `engine_typed::animation::pixel_format` (`00a62150`..`00a62330`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{pixel_format, ANIMATION};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const REPLACEMENT_DATA: u32 = 0x011f_4514;
const COMPONENT_SCALE: u32 = 0x0101_e568;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const DELETE_DOUBLE: u32 = 0x00ff_6200;

fn make_format(e: &mut Engine, little_endian: bool, bpp: u8, components: &[(u32, u8)]) -> u32 {
    let f = e.mem.alloc(0x44);
    e.mem.set_u8(f, u8::from(little_endian));
    e.mem.set_u8(f + 1, bpp);
    for (i, &(kind, bits)) in components.iter().enumerate() {
        let entry = f + 0x14 + 0xc * i as u32;
        e.mem.set_u32(entry, kind);
        e.mem.set_u8(entry + 8, bits);
    }
    for i in components.len()..4 {
        e.mem.set_u32(f + 0x14 + 0xc * i as u32, 0x10);
    }
    f
}

#[test]
fn swap_words_reverses_each_word_in_place() {
    Diff::new(entry!(0x00a6_2150, pixel_format::swap_words(Ptr, u32)))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            let words = e.mem.alloc(16);
            e.mem.set_u32(words, 0x1122_3344);
            e.mem.set_u32(words + 4, 0xaabb_ccdd);
            e.mem.set_u32(words + 8, 0x5566_7788);
            e.mem.set_u32(words + 12, 0xdead_beef);
            vec![words, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn get_mask_and_get_shift_handle_le_be_missing_and_zero_bits() {
    Diff::new(entry!(
        0x00a6_2190,
        pixel_format::get_mask(Ptr, u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 9])])
    .setup(|e, case| {
        let f = if case.word(0) == 1 {
            make_format(e, true, 32, &[(0, 8), (1, 8), (2, 8), (3, 8)])
        } else {
            make_format(e, false, 16, &[(0, 5), (1, 6), (2, 5), (3, 0)])
        };
        vec![f, case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_2230,
        pixel_format::get_shift(Ptr, u32) -> u8
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 9])])
    .setup(|e, case| {
        let f = if case.word(0) == 1 {
            make_format(e, true, 32, &[(0, 8), (1, 8), (2, 8), (3, 8)])
        } else {
            make_format(e, false, 16, &[(0, 5), (1, 6), (2, 5), (3, 0)])
        };
        vec![f, case.word(1)]
    })
    .run()
    .assert_same();
}

fn setup_replacement_slots(e: &mut Engine, populate: bool) {
    e.map(0x011f_4000, 0x1000);
    e.register(DELETE_DOUBLE, |_, _| Ret::default());
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    if populate {
        let vtable = e.mem.alloc(8);
        e.mem.set_u32(vtable + 4, DELETE_DOUBLE);
        let obj = e.mem.alloc(8);
        e.mem.set_u32(obj, vtable);
        e.mem.set_u32(obj + 4, 2);
        e.mem.set_u32(REPLACEMENT_DATA + 8, obj);
        e.mem.set_u32(REPLACEMENT_DATA + 0x24, obj);
    }
}

#[test]
fn replacement_data_release_and_format_set() {
    Diff::new(entry!(
        0x00a6_2280,
        pixel_format::release_replacement_data()
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_replacement_slots(e, case.word(0) == 1);
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_22d0,
        pixel_format::set_replacement_format(Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_replacement_slots(e, case.word(0) == 1);
        let format = e.mem.alloc(0x44);
        for i in 0..0x11u32 {
            e.mem.set_u32(format + 4 * i, 0x900 + i);
        }
        vec![format]
    })
    .run()
    .assert_same();
}

#[test]
fn create_checkerboard_packs_colours_and_fills_faces() {
    const CHANNELS: &[u32] = &[
        0.5f32.to_bits(),
        (1.0f32 / 3.0).to_bits(),
        (-0.25f32).to_bits(),
    ];
    Diff::new(entry!(
        0x00a6_2330,
        pixel_format::create_checkerboard(Ptr, Ptr, Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .family(&engine_typed::crt::CRT)
    .family(&engine_typed::dispatch::DISPATCH)
    .family(&engine_typed::nimain::NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Of(CHANNELS),
    ])
    // Allocation failure with faces > 0 dereferences null pixel data in the exe.
    .expect_stops(|case| case.word(0) == 0 && case.word(2) > 0)
    .setup(|e, case| {
        e.map(0x0101_e000, 0x1000);
        e.mem.set_u64(COMPONENT_SCALE, 255.0f64.to_bits());
        super::gamebryo_heap(e);
        let alloc_ok = case.word(0) == 1;
        e.register_double(0x00ff_e100, move |e, a| {
            if alloc_ok {
                e.mem.alloc(e.mem.u32(a[1]).max(1)).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.map(0x011f_4000, 0x1000);
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let count = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], count);
            count.into_ret()
        });
        let f = if case.word(1) == 1 {
            make_format(e, true, 32, &[(0, 8), (1, 8), (2, 8), (3, 8)])
        } else {
            make_format(e, false, 16, &[(0, 5), (1, 6), (2, 5), (3, 0)])
        };
        let faces = case.word(2);
        let first = e.mem.alloc(16);
        let second = e.mem.alloc(16);
        let sample = f32::from_bits(case.word(3));
        for (i, v) in [1.0f32, sample, 0.25, 0.75].iter().enumerate() {
            e.mem.set_u32(first + 4 * i as u32, v.to_bits());
        }
        for (i, v) in [0.0f32, 0.99999994, sample, 1.0].iter().enumerate() {
            e.mem.set_u32(second + 4 * i as u32, v.to_bits());
        }
        vec![first, second, f, faces]
    })
    .run()
    .assert_same();
}
