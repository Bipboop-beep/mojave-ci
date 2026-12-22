//! Differential tests for `engine_typed::animation::uv_data` (`NiUVData`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::uv_data::{self, NiUVData};
use engine_typed::animation::ANIMATION;
use engine_typed::crt::CRT;
use engine_typed::process::PROCESS;
use engine_typed::scene::SCENE;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_UINT: u32 = 0x00a7_d510;
const STRINGS_GROW: u32 = 0x0096_ad30;
const FLOAT_KEY_DELETE: u32 = 0x011f_38a0;
const FLOAT_KEY_EQUAL: u32 = 0x011f_3ae0;
const FLOAT_KEY_CREATE: u32 = 0x011f_3db0;
const FLOAT_KEY_FILL: u32 = 0x011f_3780;
const FLOAT_KEY_SAVE: u32 = 0x011f_3a50;
const FLOAT_KEY_SIZE: u32 = 0x011f_3758;
const KEY_DELETE_CB: u32 = 0x00ff_d100;
const KEY_EQUAL_CB: u32 = 0x00ff_d104;
const KEY_CREATE_CB: u32 = 0x00ff_d108;
const KEY_FILL_CB: u32 = 0x00ff_d10c;
const KEY_SAVE_CB: u32 = 0x00ff_d110;
const STREAM_READ_CB: u32 = 0x00ff_d114;
const STREAM_WRITE_CB: u32 = 0x00ff_d118;

fn map_key_tables(e: &mut Engine) {
    e.map(0x011f_3700, 0x900);
    for (table, cb) in [
        (FLOAT_KEY_DELETE, KEY_DELETE_CB),
        (FLOAT_KEY_EQUAL, KEY_EQUAL_CB),
        (FLOAT_KEY_CREATE, KEY_CREATE_CB),
        (FLOAT_KEY_FILL, KEY_FILL_CB),
        (FLOAT_KEY_SAVE, KEY_SAVE_CB),
    ] {
        e.mem.set_u32(table + 0xc, cb);
        e.register(cb, |_, _| Ret::default());
    }
    e.mem.set_u8(FLOAT_KEY_SIZE + 3, 0x10);
}

fn populated_uv_data(e: &mut Engine) -> Ptr<NiUVData> {
    let this = e.new_object::<NiUVData>();
    for ch in 0..4u32 {
        let base = this.addr() + 8 + 0xc * ch;
        e.mem.set_u32(base, 1 + ch);
        e.mem.set_u32(base + 4, 0x7000 + 0x100 * ch);
        e.mem.set_u32(base + 8, 3);
        e.mem.set_u8(this.addr() + 0x48 + ch, 0x10);
    }
    this
}

#[test]
fn uv_data_construct_initializes_defaults_and_vtable() {
    Diff::new(entry!(
        0x00a4_4f90,
        uv_data::construct(Ptr<NiUVData>) -> Ptr<NiUVData>
    ))
    .goes_by_address(&[0x00a5_d3a0])
    .family(&ANIMATION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(OBJECT_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 4, 0);
            a[0].into_ret()
        });
        let this = e.new_object::<NiUVData>();
        let fill = if case.word(0) == 1 { 0xaa } else { 0x55 };
        e.mem.write(this.addr(), &[fill; 0x4c]);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn uv_data_create_object_allocates_or_returns_null() {
    Diff::new(entry!(
        0x00a4_4ff0,
        uv_data::create_object() -> Ptr<NiUVData>
    ))
    .family(&ANIMATION)
    .goes_by_address(&[OPERATOR_NEW, 0x00a5_d3a0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let succeeds = case.word(0) == 1;
        e.register_double(OPERATOR_NEW, move |e, a| {
            if succeeds {
                let block = e.mem.alloc(a[0]);
                e.mem.write(block, &vec![0xcc; a[0] as usize]);
                block.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(OBJECT_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 4, 0);
            a[0].into_ret()
        });
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn uv_data_rtti_destruct_and_scalar_delete() {
    Diff::new(entry!(0x00a4_5010, uv_data::get_rtti() -> Ptr))
        .goes_by_address(&[0x00a5_d3d0])
        .family(&ANIMATION)
        .setup(|_, _| vec![])
        .run()
        .assert_same();

    Diff::new(entry!(0x00a4_5020, uv_data::destruct(Ptr<NiUVData>)))
        .goes_by_address(&[0x00a5_d3d0])
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_key_tables(e);
            e.register(OBJECT_DESTRUCT, |_, _| Ret::default());
            let this = populated_uv_data(e);
            if case.word(0) == 1 {
                e.set(this, NiUVData::m_pkVOffsetKeys, 0);
            } else if case.word(0) == 2 {
                e.set(this, NiUVData::m_pkUOffsetKeys, 0);
                e.set(this, NiUVData::m_pkVOffsetKeys, 0);
                e.set(this, NiUVData::m_pkUTilingKeys, 0);
                e.set(this, NiUVData::m_pkVTilingKeys, 0);
            }
            vec![this.addr()]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a4_5200,
        uv_data::scalar_deleting_destructor(Ptr<NiUVData>, u32) -> Ptr<NiUVData>
    ))
    .goes_by_address(&[0x00a5_d3d0])
    .family(&ANIMATION)
    .family(&CRT)
    .inputs(&[Input::Of(&[0, 1, 0xfffe])])
    .setup(|e, case| {
        super::gamebryo_heap(e);
        map_key_tables(e);
        e.register(OBJECT_DESTRUCT, |_, _| Ret::default());
        let this = populated_uv_data(e);
        vec![this.addr(), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn uv_data_is_equal_covers_all_mismatch_and_match_paths() {
    Diff::new(entry!(
        0x00a4_5090,
        uv_data::is_equal(Ptr<NiUVData>, Ptr<NiUVData>) -> bool
    ))
    .goes_by_address(&[0x00a5_d470])
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        map_key_tables(e);
        let mode = case.word(0);
        e.register_double(OBJECT_IS_EQUAL, move |_, _| (mode != 0).into_ret());
        e.register_double(KEY_EQUAL_CB, move |_, a| {
            (mode != 4 || a[1] != 0x7310).into_ret()
        });
        let a = populated_uv_data(e);
        let b = populated_uv_data(e);
        match mode {
            1 => e.set(b, NiUVData::m_uiNumUTilingKeys, 99),
            2 => e.set(b, NiUVData::m_ucVTilingSize, 8),
            3 => {
                e.set(a, NiUVData::m_uiNumUOffsetKeys, 0);
                e.set(b, NiUVData::m_uiNumUOffsetKeys, 0);
            }
            _ => {}
        }
        vec![a.addr(), b.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn uv_data_replace_channel_keys_set_and_clear() {
    let setup = |e: &mut Engine, case: &engine_core::typed::diff::Case| {
        map_key_tables(e);
        let this = if case.word(2) == 1 {
            populated_uv_data(e)
        } else {
            e.new_object::<NiUVData>()
        };
        vec![this.addr(), case.word(0), case.word(1), 3]
    };
    Diff::new(entry!(
        0x00a4_5220,
        uv_data::set_u_offset_keys(Ptr<NiUVData>, u32, u32, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 0x9000]), Input::Of(&[0, 5]), Input::Flag])
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a4_5280,
        uv_data::set_v_offset_keys(Ptr<NiUVData>, u32, u32, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 0x9000]), Input::Of(&[0, 5]), Input::Flag])
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a4_52e0,
        uv_data::set_u_tiling_keys(Ptr<NiUVData>, u32, u32, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 0x9000]), Input::Of(&[0, 5]), Input::Flag])
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a4_5340,
        uv_data::set_v_tiling_keys(Ptr<NiUVData>, u32, u32, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 0x9000]), Input::Of(&[0, 5]), Input::Flag])
    .setup(setup)
    .run()
    .assert_same();
}

#[test]
fn uv_data_load_save_and_viewer_strings() {
    Diff::new(entry!(
        0x00a4_53a0,
        uv_data::load_binary(Ptr<NiUVData>, Ptr)
    ))
    .goes_by_address(&[0x00a5_d610, 0x00a5_d6e0])
    .family(&ANIMATION)
    // 0: all empty; 1: all 4 populated with distinct key types/sizes/callbacks;
    // 2: V-offset only; 3: U-offset and V-tiling populated, V-offset and U-tiling empty.
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        map_key_tables(e);
        for (kind, size, create_cb, fill_cb) in [
            (1u32, 8u8, 0x00ff_d120u32, 0x00ff_d140u32),
            (2, 16, 0x00ff_d124, 0x00ff_d144),
            (3, 28, 0x00ff_d128, 0x00ff_d148),
            (5, 12, 0x00ff_d12c, 0x00ff_d14c),
        ] {
            e.mem.set_u8(FLOAT_KEY_SIZE + kind, size);
            e.mem.set_u32(FLOAT_KEY_CREATE + 4 * kind, create_cb);
            e.mem.set_u32(FLOAT_KEY_FILL + 4 * kind, fill_cb);
            e.register_double(create_cb, move |_, a| {
                (0x8000 + kind * 0x100 + a[1] * 0x10).into_ret()
            });
            e.register(fill_cb, |_, _| Ret::default());
        }
        e.register(OBJECT_LOAD_BINARY, |_, _| Ret::default());
        let stream = e.mem.alloc(0x260);
        let input = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 0x24c, input);
        e.mem.set_u32(input + 8, STREAM_READ_CB);
        let script: Vec<u32> = match case.word(0) {
            0 => vec![0, 0, 0, 0],
            1 => vec![2, 1, 3, 2, 4, 3, 1, 5],
            2 => vec![0, 3, 2, 0, 0],
            _ => vec![2, 3, 0, 0, 1, 1],
        };
        let mut iter = script.into_iter();
        e.register_double(STREAM_READ_CB, move |e, a| {
            e.mem.set_u32(a[1], iter.next().unwrap_or(0));
            4u32.into_ret()
        });
        let this = populated_uv_data(e);
        vec![this.addr(), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_5610,
        uv_data::save_binary(Ptr<NiUVData>, Ptr)
    ))
    .goes_by_address(&[0x00a5_d610, 0x00a5_d6e0])
    .family(&ANIMATION)
    .family(&SCENE)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        map_key_tables(e);
        let stream = e.mem.alloc(0x260);
        let output = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 0x250, output);
        e.mem.set_u32(output + 0xc, STREAM_WRITE_CB);
        e.register(STREAM_WRITE_CB, |_, _| 4u32.into_ret());
        let this = populated_uv_data(e);
        if case.word(0) == 1 {
            e.set(this, NiUVData::m_uiNumVOffsetKeys, 0);
        }
        vec![this.addr(), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_57d0,
        uv_data::get_viewer_strings(Ptr<NiUVData>, u32)
    ))
    .goes_by_address(&[0x00a5_d610, 0x00a5_d6e0])
    .family(&ANIMATION)
    .family(&PROCESS)
    .inputs(&[Input::Of(&[2, 10])])
    .setup(|e, case| {
        e.map(0x011f_3f00, 0x100);
        e.mem.set_u32(0x011f_3f10, 0x0108_1234);
        e.register(OBJECT_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(NI_GET_VIEWER_STRING, |_, a| a[0].into_ret());
        e.register(NI_GET_VIEWER_STRING_UINT, |_, a| (a[0] + a[1]).into_ret());
        e.register(STRINGS_GROW, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        let this = populated_uv_data(e);
        let strings = e.mem.alloc(0x14);
        let buf = e.mem.alloc(0x80);
        e.mem.set_u32(strings + 4, buf);
        e.mem.set_u16(strings + 8, case.word(0) as u16);
        e.mem.set_u16(strings + 0xa, 0);
        e.mem.set_u16(strings + 0xe, 4);
        vec![this.addr(), strings]
    })
    .goes_by_address(&[NI_GET_VIEWER_STRING, NI_GET_VIEWER_STRING_UINT])
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
