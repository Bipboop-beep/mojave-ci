//! Differential tests for `forms::unplaced_a_005::lighting_zone` (14 functions: `00526410`..`00526a50`).

use super::{alloc_filled, ROUNDING_BY_THREAD};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::forms::unplaced_a_005::lighting_zone;
use engine_typed::forms::FORMS;
use engine_typed::{crt, dispatch, draw_f, extra_data, save};

#[test]
fn encounter_zone_save_load() {
    Diff::new(entry!(
        0x0052_6410,
        lighting_zone::encounter_zone_save_game(Ptr, Ptr)
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .family_with_doubles(&save::SAVE)
    .inputs(&[
        Input::Of(&[0, 2, 0x8000_0000, 0x8000_0002]),
        Input::Of(&[0xfe, 0xff]),
    ])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x40);
        let buf = alloc_filled(e, 0x40);
        let flags_mask = case.word(0);
        e.mem.set_u8(this + 0x1e, case.word(1) as u8);
        e.register_double(0x0048_4d60, |_, _| Ret::default());
        e.register_double(0x0042_8110, move |e, a| {
            e.mem.set_u32(a[1], flags_mask);
            a[1].into_ret()
        });
        e.register_double(0x0042_80f0, |e, a| {
            u32::from(e.mem.u32(a[0]) & a[1] != 0).into_ret()
        });
        e.register_double(0x0086_5e50, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0] + a[2], &bytes);
            Ret::default()
        });
        vec![this, buf]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0052_64a0,
        lighting_zone::encounter_zone_load_game(Ptr, Ptr)
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .family_with_doubles(&save::SAVE)
    .inputs(&[
        Input::Of(&[0, 2, 0x8000_0000, 0x8000_0002]),
        Input::Of(&[7, 8, 9]),
    ])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x40);
        let buf = alloc_filled(e, 0x40);
        let vt = e.mem.alloc(0x10);
        e.mem.set_u32(buf, vt);
        e.mem.set_u32(vt, 0x0077_1000);
        let version = case.word(1);
        e.register_double(0x0077_1000, move |_, _| version.into_ret());
        let flags_mask = case.word(0);
        e.register_double(0x0048_4da0, |_, _| Ret::default());
        e.register_double(0x0042_8110, move |e, a| {
            e.mem.set_u32(a[1], flags_mask);
            a[1].into_ret()
        });
        e.register_double(0x0042_80f0, |e, a| {
            u32::from(e.mem.u32(a[0]) & a[1] != 0).into_ret()
        });
        e.register_double(0x0086_4980, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[1] + i, (0x30 + i) as u8);
            }
            Ret::default()
        });
        vec![this, buf]
    })
    .run()
    .assert_same();
}

#[test]
fn encounter_zone_revert() {
    Diff::new(entry!(
        0x0052_6570,
        lighting_zone::encounter_zone_revert(Ptr, Ptr)
    ))
    .family(&FORMS)
    .family(&dispatch::DISPATCH)
    .family_with_doubles(&extra_data::EXTRA_DATA)
    .family(&crt::CRT)
    .inputs(&[Input::Of(&[0, 0x8000_0000])])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x40);
        let buf = alloc_filled(e, 0x40);
        let flags_mask = case.word(0);
        e.register_double(0x0042_ce30, move |e, a| {
            e.mem.set_u32(a[1], flags_mask);
            a[1].into_ret()
        });
        e.register_double(0x0042_80f0, |e, a| {
            u32::from(e.mem.u32(a[0]) & a[1] != 0).into_ret()
        });
        vec![this, buf]
    })
    .run()
    .assert_same();
}

#[test]
fn lighting_data_init_and_clear() {
    Diff::new(entry!(
        0x0052_6640,
        lighting_zone::lighting_data_init(Ptr) -> Ptr
    ))
    .family(&FORMS)
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| vec![alloc_filled(e, 0x30)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0052_6710,
        lighting_zone::lighting_template_clear_data(Ptr)
    ))
    .family(&FORMS)
    .family(&crt::CRT)
    .setup(|e, _| vec![alloc_filled(e, 0x50)])
    .run()
    .assert_same();
}

#[test]
fn lighting_template_construction_and_destruction() {
    Diff::new(entry!(
        0x0052_65c0,
        lighting_zone::lighting_template_construct(Ptr) -> Ptr
    ))
    .control_words(ROUNDING_BY_THREAD)
    .family_with_doubles(&FORMS)
    .family(&crt::CRT)
    .setup(|e, _| {
        let this = alloc_filled(e, 0x50);
        e.register_double(0x0048_3370, |e, a| {
            e.mem.set_u32(a[0], 0x0101_0000);
            a[0].into_ret()
        });
        e.register_double(0x004f_15a0, |e, a| {
            e.mem.set_u8(a[0] + 4, a[1] as u8);
            Ret::default()
        });
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0052_66f0,
        lighting_zone::lighting_template_destruct(Ptr)
    ))
    .family_with_doubles(&FORMS)
    .setup(|e, _| {
        let this = alloc_filled(e, 0x50);
        e.register_double(0x0048_3630, |_, _| Ret::default());
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0052_66c0,
        lighting_zone::lighting_template_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&draw_f::DRAW_F)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x50);
        e.register_double(0x0048_3630, |_, _| Ret::default());
        e.register_double(0x0040_1030, |_, _| Ret::default());
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn lighting_data_byte_swap() {
    Diff::new(entry!(
        0x0052_6790,
        lighting_zone::lighting_data_byte_swap(Ptr)
    ))
    .family(&FORMS)
    .family(&crt::CRT)
    .setup(|e, _| {
        let this = alloc_filled(e, 0x30);
        for i in 0..11u32 {
            e.mem.set_u32(this + i * 4, 0x0102_0304 + i * 0x1010_1010);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn lighting_template_save() {
    Diff::new(entry!(
        0x0052_6730,
        lighting_zone::lighting_template_save(Ptr)
    ))
    .family_with_doubles(&FORMS)
    .family(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x50);
        for i in 0..10u32 {
            e.mem.set_u32(this + 0x18 + i * 4, 0x1122_3344 + i);
        }
        let swap = case.word(0);
        e.register_double(0x0048_55a0, |_, _| Ret::default());
        e.map(0x011c_5000, 0x1000);
        e.mem.set_u8(0x011c_54ba, swap as u8);
        e.register_double(0x0048_5e20, |_, _| Ret::default());
        e.register_double(0x0048_5680, |_, _| Ret::default());
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn lighting_template_load_and_init() {
    Diff::new(entry!(
        0x0052_68a0,
        lighting_zone::lighting_template_load(Ptr, Ptr) -> bool
    ))
    .family_with_doubles(&FORMS)
    .family(&crt::CRT)
    .inputs(&[
        Input::Of(&[0x64, 0x65]),
        Input::Of(&[0, 1]),
        Input::Of(&[4, 5]),
    ])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x50);
        let file = alloc_filled(e, 0x20);
        let vt = e.mem.alloc(0x140);
        e.mem.set_u32(this, vt);
        e.mem.set_u32(vt + 0xe0, 0x0077_20e0);
        e.mem.set_u32(vt + 0x134, 0x0077_2134);
        e.register_double(0x0077_20e0, |_, _| Ret::default());
        e.register_double(0x0077_2134, |_, _| Ret::default());
        let form_type = case.word(0);
        let swap = case.word(1);
        e.register_double(0x0047_2660, move |_, _| form_type.into_ret());
        e.register_double(0x0048_5110, |_, _| Ret::default());
        let idx = std::rc::Rc::new(std::cell::Cell::new(0u32));
        let idx_c = idx.clone();
        e.register_double(0x0047_26b0, move |_, _| {
            match idx_c.get() {
                0 => 0x4154_4144u32, // DATA
                1 => 0x4449_4445u32, // EDID
                2 => 0x444e_424fu32, // OBND
                3 => 0x5858_5858u32, // unknown
                _ => 0,
            }
            .into_ret()
        });
        let idx_n = idx.clone();
        let chunk_count = case.word(2);
        e.register_double(0x0047_26f0, move |_, _| {
            let next = idx_n.get() + 1;
            idx_n.set(next);
            u32::from(next < chunk_count).into_ret()
        });
        e.register_double(0x0048_61f0, |e, a| {
            for i in 0..a[3] {
                e.mem.set_u8(a[2] + i, (0x10 + i) as u8);
            }
            Ret::default()
        });
        e.register_double(0x0040_1660, |_, _| 12u32.into_ret());
        e.register_double(0x0047_2890, |e, a| {
            e.mem.set_u32(a[1], 0x4449_4445);
            1u32.into_ret()
        });
        e.register_double(0x0040_1680, move |_, _| swap.into_ret());
        vec![this, file]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0052_69c0,
        lighting_zone::lighting_template_init_item(Ptr)
    ))
    .family_with_doubles(&FORMS)
    .family(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 8])])
    .setup(|e, case| {
        let this = alloc_filled(e, 0x30);
        e.mem.set_u32(this + 8, case.word(0));
        e.register_double(0x0048_4ab0, |_, _| Ret::default());
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn lighting_template_copy_and_compare() {
    Diff::new(entry!(
        0x0052_69f0,
        lighting_zone::lighting_template_copy(Ptr, Ptr)
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let dst = alloc_filled(e, 0x50);
        let src = alloc_filled(e, 0x50);
        for i in 0..0x2cu32 {
            e.mem.set_u8(src + 0x18 + i, (0x20 + i) as u8);
        }
        let ok = case.word(0) != 0;
        e.register_double(0x00ec_43fb, move |_, a| {
            if ok { a[0] } else { 0 }.into_ret()
        });
        e.register_double(0x0048_51b0, |_, _| Ret::default());
        vec![dst, src]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0052_6a50,
        lighting_zone::lighting_template_compare(Ptr, Ptr) -> bool
    ))
    .family_with_doubles(&FORMS)
    .family_with_doubles(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let mode = case.word(0);
        let a = alloc_filled(e, 0x50);
        let b = alloc_filled(e, 0x50);
        if mode == 2 {
            e.mem.set_u8(b + 0x20, 0x99);
        }
        e.register_double(0x00ec_43fb, move |_, args| {
            if mode == 1 { 0 } else { args[0] }.into_ret()
        });
        e.register_double(0x0048_5270, move |_, _| u32::from(mode == 3).into_ret());
        vec![a, b]
    })
    .run()
    .assert_same();
}
