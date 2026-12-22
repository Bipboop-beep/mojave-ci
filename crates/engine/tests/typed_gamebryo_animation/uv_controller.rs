//! Differential tests for `engine_typed::animation::uv_controller` (`NiUVController`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::anim_keys::ANIM_KEYS;
use engine_typed::animation::uv_controller::{self, NiUVController};
use engine_typed::animation::uv_data::NiUVData;
use engine_typed::animation::ANIMATION;
use engine_typed::crt::CRT;
use engine_typed::geometry::GEOMETRY;
use engine_typed::particles::PARTICLES;
use engine_typed::process::PROCESS;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const TIME_CONTROLLER_CONSTRUCT: u32 = 0x00a6_d220;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const TIME_CONTROLLER_LINK_OBJECT: u32 = 0x00a6_d500;
const TIME_CONTROLLER_REGISTER_STREAMABLES: u32 = 0x00a6_d0f0;
const TIME_CONTROLLER_IS_EQUAL: u32 = 0x00a6_cc80;
const TIME_CONTROLLER_SET_TARGET: u32 = 0x00a6_d450;
const TIME_CONTROLLER_LOAD_BINARY: u32 = 0x00a6_d5e0;
const TIME_CONTROLLER_SAVE_BINARY: u32 = 0x00a6_d730;
const TIME_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a6_d830;
const TIME_CONTROLLER_COPY_MEMBERS: u32 = 0x00a6_cfe0;
const STREAM_GET_OBJECT_FROM_LINK: u32 = 0x00a6_3430;
const STREAM_READ_LINK: u32 = 0x00a6_45b0;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const INTERLOCKED_INC: u32 = 0x00fd_f1c0;
const INTERLOCKED_DEC: u32 = 0x00fd_f1c4;
const DELETE_CB: u32 = 0x00ff_d200;
const REG_CB: u32 = 0x00ff_d204;
const EQUAL_CB: u32 = 0x00ff_d208;
const SAVE_LINK_CB: u32 = 0x00ff_d20c;
const READ_CB: u32 = 0x00ff_d210;
const WRITE_CB: u32 = 0x00ff_d214;

fn register_refcounting(e: &mut Engine) {
    e.register(INTERLOCKED_INC, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(INTERLOCKED_DEC, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(DELETE_CB, |_, _| Ret::default());
}

fn counted_uv_data(e: &mut Engine, count: u32, eq: bool) -> u32 {
    let vtable = e.mem.alloc(0x80);
    e.mem.set_u32(vtable + 4, DELETE_CB);
    e.mem.set_u32(vtable + 0x54, REG_CB);
    e.mem.set_u32(vtable + 0x5c, EQUAL_CB);
    e.register(REG_CB, |_, _| 1u32.into_ret());
    e.register_double(EQUAL_CB, move |_, _| eq.into_ret());
    let data = e.new_object::<NiUVData>();
    e.mem.set_u32(data.addr(), vtable);
    e.mem.set_u32(data.addr() + 4, count);
    data.addr()
}

fn map_uv_constants(e: &mut Engine) {
    e.map(0x0101_1000, 0x1000);
    e.map(0x0101_5000, 0x2000);
    e.map(0x0102_3000, 0x2000);
    e.set_global(0x0101_1588, 0.5f64);
    e.set_global(0x0101_6970, f32::MAX);
    e.set_global(0x0101_5f5c, -f32::MAX);
    e.set_global(0x0102_31b0, f64::from(f32::MAX));
    e.set_global(0x0102_41b0, f64::from(-f32::MAX));
}

#[test]
fn uv_controller_rtti_factory_destruct_and_delete() {
    Diff::new(entry!(0x00a4_5b30, uv_controller::get_rtti() -> Ptr))
        .family(&ANIMATION)
        .setup(|_, _| vec![])
        .run()
        .assert_same();

    Diff::new(entry!(0x00a4_5f50, uv_controller::create_object() -> u32))
        .family(&ANIMATION)
        .goes_by_address(&[OPERATOR_NEW])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let ok = case.word(0) == 1;
            e.register_double(OPERATOR_NEW, move |e, a| {
                if ok {
                    e.mem.alloc(a[0]).into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register(TIME_CONTROLLER_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0], 0x1111);
                a[0].into_ret()
            });
            vec![]
        })
        .goes_by_address(&[TIME_CONTROLLER_CONSTRUCT])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a4_5b60,
        uv_controller::destruct(Ptr<NiUVController>)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        register_refcounting(e);
        e.register(TIME_CONTROLLER_DESTRUCT, |_, _| Ret::default());
        let this = e.new_object::<NiUVController>();
        if case.word(0) > 0 {
            let data = counted_uv_data(e, case.word(0), true);
            e.set(this, NiUVController::m_spUVData, data);
        }
        vec![this.addr()]
    })
    .goes_by_address(&[TIME_CONTROLLER_DESTRUCT])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_6000,
        uv_controller::scalar_deleting_destructor(Ptr<NiUVController>, u32) -> Ptr<NiUVController>
    ))
    .family(&ANIMATION)
    .family(&CRT)
    .inputs(&[Input::Of(&[0, 1, 0xfffe])])
    .setup(|e, case| {
        super::gamebryo_heap(e);
        register_refcounting(e);
        e.register(TIME_CONTROLLER_DESTRUCT, |_, _| Ret::default());
        let this = e.new_object::<NiUVController>();
        let data = counted_uv_data(e, 1, true);
        e.set(this, NiUVController::m_spUVData, data);
        vec![this.addr(), case.word(0)]
    })
    .goes_by_address(&[TIME_CONTROLLER_DESTRUCT])
    .run()
    .assert_same();
}

#[test]
fn uv_controller_link_register_equal_and_target() {
    Diff::new(entry!(
        0x00a4_5910,
        uv_controller::link_object(Ptr<NiUVController>, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        register_refcounting(e);
        e.register(TIME_CONTROLLER_LINK_OBJECT, |_, _| Ret::default());
        let old = counted_uv_data(e, 1, true);
        let new_obj = match case.word(0) {
            0 => 0,
            1 => old,
            _ => counted_uv_data(e, 1, true),
        };
        e.register_double(STREAM_GET_OBJECT_FROM_LINK, move |_, _| new_obj.into_ret());
        let this = e.new_object::<NiUVController>();
        e.set(this, NiUVController::m_spUVData, old);
        vec![this.addr(), 0x6000]
    })
    .goes_by_address(&[TIME_CONTROLLER_LINK_OBJECT])
    .goes_by_address(&[0x00a6_3430])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_5970,
        uv_controller::register_streamables(Ptr<NiUVController>, u32) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        let base_ok = case.word(0) == 1;
        e.register_double(TIME_CONTROLLER_REGISTER_STREAMABLES, move |_, _| {
            base_ok.into_ret()
        });
        let this = e.new_object::<NiUVController>();
        if case.word(1) == 1 {
            let data = counted_uv_data(e, 1, true);
            e.set(this, NiUVController::m_spUVData, data);
        }
        vec![this.addr(), 0x6000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_59a0,
        uv_controller::is_equal(Ptr<NiUVController>, Ptr<NiUVController>) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        let mode = case.word(0);
        e.register_double(TIME_CONTROLLER_IS_EQUAL, move |_, _| (mode != 0).into_ret());
        let a = e.new_object::<NiUVController>();
        let b = e.new_object::<NiUVController>();
        e.set(a, NiUVController::m_usTextureSet, 1);
        e.set(
            b,
            NiUVController::m_usTextureSet,
            if mode == 1 { 2 } else { 1 },
        );
        let d1 = counted_uv_data(e, 1, mode != 6);
        let d2 = counted_uv_data(e, 1, true);
        match mode {
            2 => e.set(a, NiUVController::m_spUVData, d1),
            3 => e.set(b, NiUVController::m_spUVData, d2),
            4 => {}
            _ => {
                e.set(a, NiUVController::m_spUVData, d1);
                e.set(b, NiUVController::m_spUVData, d2);
            }
        }
        vec![a.addr(), b.addr()]
    })
    .goes_by_address(&[TIME_CONTROLLER_IS_EQUAL])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_5b40,
        uv_controller::set_target(Ptr<NiUVController>, u32)
    ))
    .family(&ANIMATION)
    .setup(|e, _| {
        e.register(TIME_CONTROLLER_SET_TARGET, |_, _| Ret::default());
        let this = e.new_object::<NiUVController>();
        let data = e.new_object::<NiUVData>();
        e.set(data, NiUVData::m_fLastUOffset, 3.0);
        e.set(data, NiUVData::m_fLastVOffset, 4.0);
        e.set(data, NiUVData::m_fLastUTiling, 5.0);
        e.set(data, NiUVData::m_fLastVTiling, 6.0);
        e.set(this, NiUVController::m_spUVData, data.addr());
        vec![this.addr(), 0x7000]
    })
    .goes_by_address(&[TIME_CONTROLLER_SET_TARGET])
    .run()
    .assert_same();
}

#[test]
fn uv_controller_channel_getters() {
    let setup = |e: &mut Engine, case: &engine_core::typed::diff::Case| {
        let this = e.new_object::<NiUVController>();
        if case.word(0) == 1 {
            let data = e.new_object::<NiUVData>();
            for ch in 0..4u32 {
                let base = data.addr() + 8 + 0xc * ch;
                e.mem.set_u32(base, 2 + ch);
                e.mem.set_u32(base + 4, 0x8000 + 0x40 * ch);
                e.mem.set_u32(base + 8, 1 + ch);
                e.mem.set_u8(data.addr() + 0x48 + ch, (8 + 4 * ch) as u8);
            }
            e.set(this, NiUVController::m_spUVData, data.addr());
        }
        let count = e.mem.alloc(4);
        let kind = e.mem.alloc(4);
        let size = e.mem.alloc(4);
        vec![this.addr(), count, kind, size]
    };
    Diff::new(entry!(
        0x00a4_59f0,
        uv_controller::u_offset_keys(Ptr<NiUVController>, Ptr, Ptr, Ptr) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a4_5a40,
        uv_controller::v_offset_keys(Ptr<NiUVController>, Ptr, Ptr, Ptr) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a4_5a90,
        uv_controller::u_tiling_keys(Ptr<NiUVController>, Ptr, Ptr, Ptr) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00a4_5ae0,
        uv_controller::v_tiling_keys(Ptr<NiUVController>, Ptr, Ptr, Ptr) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(setup)
    .run()
    .assert_same();
}

#[test]
fn uv_controller_reset_extrema_set_data_and_update() {
    Diff::new(entry!(
        0x00a4_5bc0,
        uv_controller::reset_time_extrema(Ptr<NiUVController>)
    ))
    .family(&ANIMATION)
    // 0: null data; 1: U-offset only; 2: U-tiling only; 3: narrower/equal subsequent channels;
    // 4: lo-only, hi-only, and both expansions across all 4 channels; 5: NaN on U-offset;
    // 6: NaN endpoints on V-offset, U-tiling, V-tiling; 7: non-null data with all channels empty.
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        map_uv_constants(e);
        let this = e.new_object::<NiUVController>();
        let mode = case.word(0);
        let pair = |e: &mut Engine, lo: f32, hi: f32| {
            let k = e.mem.alloc(0x20);
            e.mem.set_f32(k, lo);
            e.mem.set_f32(k + 8, hi);
            k
        };
        let set_ch = |e: &mut Engine, data: Ptr<NiUVData>, ch: u32, keys: u32| {
            let base = data.addr() + 8 + 0xc * ch;
            e.mem.set_u32(base, 2);
            e.mem.set_u32(base + 4, keys);
            e.mem.set_u8(data.addr() + 0x48 + ch, 8);
        };
        if mode > 0 {
            let data = e.new_object::<NiUVData>();
            match mode {
                1 => {
                    let k0 = pair(e, 2.0, 5.0);
                    set_ch(e, data, 0, k0);
                }
                2 => {
                    let k2 = pair(e, 1.5, 4.5);
                    set_ch(e, data, 2, k2);
                }
                3 => {
                    let k0 = pair(e, 1.0, 8.0);
                    let k1 = pair(e, 2.0, 6.0);
                    let k2 = pair(e, 1.0, 8.0);
                    let k3 = pair(e, 3.0, 4.0);
                    set_ch(e, data, 0, k0);
                    set_ch(e, data, 1, k1);
                    set_ch(e, data, 2, k2);
                    set_ch(e, data, 3, k3);
                }
                4 => {
                    let k0 = pair(e, 2.0, 5.0);
                    let k1 = pair(e, 0.5, 4.0);
                    let k2 = pair(e, 3.0, 7.0);
                    let k3 = pair(e, -1.0, 9.0);
                    set_ch(e, data, 0, k0);
                    set_ch(e, data, 1, k1);
                    set_ch(e, data, 2, k2);
                    set_ch(e, data, 3, k3);
                }
                5 => {
                    let k0 = pair(e, f32::NAN, f32::NAN);
                    let k1 = pair(e, 1.0, 2.0);
                    set_ch(e, data, 0, k0);
                    set_ch(e, data, 1, k1);
                }
                6 => {
                    let k0 = pair(e, 2.0, 5.0);
                    let k1 = pair(e, f32::NAN, f32::NAN);
                    let k2 = pair(e, f32::NAN, 6.0);
                    let k3 = pair(e, 1.0, f32::NAN);
                    set_ch(e, data, 0, k0);
                    set_ch(e, data, 1, k1);
                    set_ch(e, data, 2, k2);
                    set_ch(e, data, 3, k3);
                }
                _ => {}
            }
            e.set(this, NiUVController::m_spUVData, data.addr());
        }
        vec![this.addr()]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_5fa0,
        uv_controller::set_uv_data(Ptr<NiUVController>, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        map_uv_constants(e);
        register_refcounting(e);
        let this = e.new_object::<NiUVController>();
        e.set(this, NiUVController::m_uiLastUOffsetIdx, 3);
        e.set(this, NiUVController::m_uiLastVOffsetIdx, 4);
        e.set(this, NiUVController::m_uiLastUTilingIdx, 5);
        e.set(this, NiUVController::m_uiLastVTilingIdx, 6);
        let old = counted_uv_data(e, 1, true);
        e.set(this, NiUVController::m_spUVData, old);
        let new_data = if case.word(0) == 1 {
            counted_uv_data(e, 1, true)
        } else {
            0
        };
        vec![this.addr(), new_data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_5cf0,
        uv_controller::update(Ptr<NiUVController>, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = e.new_object::<NiUVController>();
        // NiTimeController flags (+8): bit 3 = active; +0x2c target non-null; +0x24 last time.
        let vtable = e.mem.alloc(0x90);
        // ComputeScaledTime slot (+0x80) not needed when flags bit 3 clear (skip), or provide it.
        const COMPUTE_TIME: u32 = 0x00ff_d220;
        e.register(COMPUTE_TIME, |_, _| Ret::default());
        e.mem.set_u32(vtable + 0x80, COMPUTE_TIME);
        e.mem.set_u32(this.addr(), vtable);
        e.mem
            .set_u16(this.addr() + 8, if case.word(0) == 1 { 0x08 } else { 0x00 });
        e.mem.set_u32(this.addr() + 0x2c, 0x5000);
        e.mem.set_f32(this.addr() + 0x24, 0.0);
        let time = e.mem.alloc(4);
        e.mem.set_f32(time, 1.5);
        vec![this.addr(), time]
    })
    .run()
    .assert_same();
}

#[test]
fn uv_controller_on_pre_display_all_rounding_modes() {
    Diff::new(entry!(
        0x00a4_5d10,
        uv_controller::on_pre_display(Ptr<NiUVController>)
    ))
    .family(&ANIMATION)
    .family(&ANIM_KEYS)
    .family(&GEOMETRY)
    .family(&PARTICLES)
    .ignore_calls(&[0x00a2_a560])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        map_uv_constants(e);
        // Map float key interpolation table (linear = 00a2a560) and LOWEST_TIME (-FLT_MAX at 01095a00).
        e.map(0x011f_3c00, 0x200);
        e.mem.set_u32(0x011f_3c90 + 4, 0x00a2_a560);
        e.map(0x0109_5a00, 0x10);
        e.mem.set_f32(0x0109_5a00, -f32::MAX);

        let mode = case.word(0);
        let this = e.new_object::<NiUVController>();
        let data = e.new_object::<NiUVData>();
        e.set(data, NiUVData::m_fLastUOffset, 0.125);
        e.set(data, NiUVData::m_fLastVOffset, -0.25);
        e.set(data, NiUVData::m_fLastUTiling, 1.5);
        e.set(data, NiUVData::m_fLastVTiling, 0.75);

        if mode >= 3 {
            // Mode 3: all 4 channels populated; mode 4: mixed populated (U-offset, V-tiling) and
            // default (V-offset, U-tiling) channels.
            for (ch, vals) in [
                (0u32, [0.1f32, 0.43333334]),
                (1, [-0.3, 0.2]),
                (2, [1.2, 2.7]),
                (3, [0.8, 1.9]),
            ] {
                if mode == 4 && (ch == 1 || ch == 2) {
                    continue;
                }
                let keys = e.mem.alloc(16);
                e.mem.set_f32(keys, 0.0);
                e.mem.set_f32(keys + 4, vals[0]);
                e.mem.set_f32(keys + 8, 2.0);
                e.mem.set_f32(keys + 12, vals[1]);
                let base = data.addr() + 8 + 0xc * ch;
                e.mem.set_u32(base, 2);
                e.mem.set_u32(base + 4, keys);
                e.mem.set_u32(base + 8, 1);
                e.mem.set_u8(data.addr() + 0x48 + ch, 8);
            }
        }

        e.set(this, NiUVController::m_spUVData, data.addr());
        e.set(this, NiUVController::m_bNeedPreDisplay, u8::from(mode != 0));
        e.set(
            this,
            NiUVController::m_usTextureSet,
            if mode == 1 { 1 } else { 0 },
        );
        e.mem.set_f32(this.addr() + 0x28, 0.73);

        // Target NiGeometry (+0xb8 -> NiGeometryData).
        let target = e.mem.alloc(0xc0);
        let geom = e.mem.alloc(0x40);
        let uvs = e.mem.alloc(0x40);
        for (i, (u, v)) in [(0.25f32, 0.75f32), (-0.33333334, 1.2), (0.875, 0.1)]
            .iter()
            .enumerate()
        {
            e.mem.set_f32(uvs + 8 * i as u32, *u);
            e.mem.set_f32(uvs + 8 * i as u32 + 4, *v);
        }
        let verts = if mode == 2 { 0u16 } else { 3u16 };
        e.mem.set_u16(geom + 8, verts);
        e.mem.set_u16(geom + 0xc, 1); // 1 texture set
        e.mem.set_u32(geom + 0x2c, uvs); // NiGeometryData::m_pkTexture
        e.mem.set_u32(target + 0xb8, geom);
        e.mem.set_u32(this.addr() + 0x2c, target);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn uv_controller_streams_clone_and_viewer_strings() {
    Diff::new(entry!(
        0x00a4_6020,
        uv_controller::load_binary(Ptr<NiUVController>, Ptr)
    ))
    .family(&ANIMATION)
    .setup(|e, _| {
        e.register(TIME_CONTROLLER_LOAD_BINARY, |_, _| Ret::default());
        e.register(STREAM_READ_LINK, |_, _| Ret::default());
        let stream = e.mem.alloc(0x260);
        let input = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 0x24c, input);
        e.mem.set_u32(input + 8, READ_CB);
        e.register(READ_CB, |e, a| {
            e.mem.set_u16(a[1], 3);
            2u32.into_ret()
        });
        let this = e.new_object::<NiUVController>();
        vec![this.addr(), stream]
    })
    .goes_by_address(&[TIME_CONTROLLER_LOAD_BINARY])
    .goes_by_address(&[0x00a6_45b0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_6070,
        uv_controller::save_binary(Ptr<NiUVController>, Ptr)
    ))
    .family(&ANIMATION)
    .setup(|e, _| {
        e.register(TIME_CONTROLLER_SAVE_BINARY, |_, _| Ret::default());
        let stream_vt = e.mem.alloc(0x40);
        e.mem.set_u32(stream_vt + 0x30, SAVE_LINK_CB);
        e.register(SAVE_LINK_CB, |_, _| Ret::default());
        let stream = e.mem.alloc(0x260);
        e.mem.set_u32(stream, stream_vt);
        let output = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 0x250, output);
        e.mem.set_u32(output + 0xc, WRITE_CB);
        e.register(WRITE_CB, |_, _| 2u32.into_ret());
        let this = e.new_object::<NiUVController>();
        e.set(this, NiUVController::m_usTextureSet, 2);
        e.set(this, NiUVController::m_spUVData, 0x9999);
        vec![this.addr(), stream]
    })
    .goes_by_address(&[TIME_CONTROLLER_SAVE_BINARY])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_60c0,
        uv_controller::create_clone(Ptr<NiUVController>, u32) -> u32
    ))
    .family(&ANIMATION)
    .goes_by_address(&[OPERATOR_NEW])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        map_uv_constants(e);
        register_refcounting(e);
        let alloc_ok = case.word(0) == 1;
        e.register_double(OPERATOR_NEW, move |e, a| {
            if alloc_ok {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(TIME_CONTROLLER_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(TIME_CONTROLLER_COPY_MEMBERS, |_, _| Ret::default());
        let this = e.new_object::<NiUVController>();
        e.set(this, NiUVController::m_uiLastUOffsetIdx, 1);
        e.set(this, NiUVController::m_uiLastVOffsetIdx, 2);
        e.set(this, NiUVController::m_uiLastUTilingIdx, 3);
        e.set(this, NiUVController::m_uiLastVTilingIdx, 4);
        e.set(this, NiUVController::m_usTextureSet, 5);
        if case.word(1) == 1 && alloc_ok {
            let data = counted_uv_data(e, 1, true);
            e.set(this, NiUVController::m_spUVData, data);
        }
        // Only run alloc_fail when no data (null deref otherwise on m_spUVData copy).
        if !alloc_ok {
            e.map(0, 0x60);
        }
        vec![this.addr(), 0x7777]
    })
    .goes_by_address(&[TIME_CONTROLLER_CONSTRUCT, TIME_CONTROLLER_COPY_MEMBERS])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a4_6150,
        uv_controller::get_viewer_strings(Ptr<NiUVController>, u32)
    ))
    .family(&ANIMATION)
    .family(&PROCESS)
    .inputs(&[Input::Of(&[0, 4])])
    .setup(|e, case| {
        e.map(0x011f_3f00, 0x100);
        e.mem.set_u32(0x011f_3f18, 0x0108_5555);
        e.register(TIME_CONTROLLER_GET_VIEWER_STRINGS, |_, _| Ret::default());
        e.register(NI_GET_VIEWER_STRING, |_, a| a[0].into_ret());
        e.register(STRINGS_GROW, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        let this = e.new_object::<NiUVController>();
        let strings = e.mem.alloc(0x14);
        let buf = e.mem.alloc(0x40);
        e.mem.set_u32(strings + 4, buf);
        e.mem.set_u16(strings + 8, case.word(0) as u16);
        e.mem.set_u16(strings + 0xa, 0);
        e.mem.set_u16(strings + 0xe, 4);
        vec![this.addr(), strings]
    })
    .goes_by_address(&[TIME_CONTROLLER_GET_VIEWER_STRINGS])
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
