//! Differential tests for DX9 buffer data and texture stage helpers (`gamebryo-059`, 35 functions).

use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::render::{dx9_buffer_data, RENDER};

const INTERLOCKED_INC: u32 = 0x00fd_f1c0;
const INTERLOCKED_DEC: u32 = 0x00fd_f1c4;
const ENTER_CS: u32 = 0x00fd_f05c;
const LEAVE_CS: u32 = 0x00fd_f100;

const ALLOCATE_NODE: u32 = 0x0043_a010;
const REPORT_MSG: u32 = 0x00a2_9680;
const NI_OBJECT_NEW: u32 = 0x00a5_d3a0;
const POINTER_ASSIGN: u32 = 0x00a5_f860;
const FORMAT_GET_BITS: u32 = 0x00a7_7980;
const STORE_BUFFER_PAIR: u32 = 0x00a8_f080;
const CREATE_DEPTH_BUFFER: u32 = 0x00a9_ff60;
const RELEASE_GLOBAL_CONST: u32 = 0x00aa_04e0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const MEM_ALLOC: u32 = 0x00aa_3e40;
const MEM_FREE: u32 = 0x00aa_4060;
const FORMAT_NAME: u32 = 0x00e7_a9a0;
const D3D_FORMAT_OF_PIXEL: u32 = 0x00e7_bd20;
const CONVERT_FORMAT: u32 = 0x00e7_c500;
const REMOVE_ELEMENT: u32 = 0x00e7_db70;
const CACHED_STAGE_STATE: u32 = 0x00e8_9060;
const POOL_ALLOC_STAGE: u32 = 0x00e8_9630;
const POOL_RELEASE_STAGE: u32 = 0x00e8_9670;
const XENON_ERROR_STRING: u32 = 0x00e8_9d50;
const MEMCPY: u32 = 0x00ec_44d0;

const VTABLE_TEXTURE_BUFFER: u32 = 0x010e_efbc;
const VTABLE_IMPLICIT_BUFFER: u32 = 0x010e_f06c;
const VTABLE_IMPLICIT_DEPTH: u32 = 0x010e_f114;
const VTABLE_ADDITIONAL_DEPTH: u32 = 0x010e_f184;

const RENDERER_GLOBAL: u32 = 0x011f_4748;
const REF_OBJECT_COUNT: u32 = 0x011f_4400;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const DISCARD_GLOBAL: u32 = 0x011b_f400;
const STAGE_LIMIT_FIXED: u32 = 0x011b_f558;
const STAGE_LIMIT_ALL: u32 = 0x011b_f560;
const DIRECT3D_GLOBAL: u32 = 0x0126_f0d8;
const RENDER_TARGETS_CACHE: u32 = 0x0126_f580;
const DEPTH_SURFACE_CACHE: u32 = 0x0126_f590;
const MAX_RENDER_TARGETS: u32 = 0x0126_f594;
const DEPTH_LIST_HEAD: u32 = 0x0126_f5cc;
const DEPTH_LIST_TAIL: u32 = 0x0126_f5d0;
const DEPTH_LIST_COUNT: u32 = 0x0126_f5d4;
const STAGE_STATE_TARGET: u32 = 0x0126_f6c8;

const COM_DELETE_DTOR: u32 = 0x0360_1000;
const COM_ADD_REF: u32 = 0x0360_1010;
const COM_RELEASE: u32 = 0x0360_1020;
const DEV_SET_RT: u32 = 0x0360_1030;
const DEV_GET_RT: u32 = 0x0360_1040;
const DEV_SET_DS: u32 = 0x0360_1050;
const DEV_GET_DS: u32 = 0x0360_1060;
const DEV_CREATE_DS: u32 = 0x0360_1070;
const SURF_GET_DESC: u32 = 0x0360_1080;
const TEX_GET_LEVEL: u32 = 0x0360_1090;
const D3D_CHECK_FMT: u32 = 0x0360_10a0;
const OBJ_RELEASE_SURF: u32 = 0x0360_10b0;
const OBJ_RECREATE: u32 = 0x0360_10c0;
const REND_ENSURE_D3D: u32 = 0x0360_10d0;
const REND_MAX_TARGETS: u32 = 0x0360_10e0;
const REND_INDEP_DEPTH: u32 = 0x0360_10f0;
const STAGE_SET_TEX: u32 = 0x0360_1100;
const STAGE_SET_STATE: u32 = 0x0360_1110;

fn setup_dx9_world(e: &mut Engine, hr_main: i32, hr_desc: i32) {
    for page in [
        0x0109_b000,
        0x010e_e000,
        0x010e_f000,
        0x011b_f000,
        0x011f_4000,
        0x0126_f000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(REF_OBJECT_COUNT, 10);
    e.mem.set_u32(EMPTY_FIXED_STRING, 0x5555_0000);
    e.mem.set_u32(DISCARD_GLOBAL, 1);
    e.mem.set_u32(MAX_RENDER_TARGETS, 4);
    for vt in [
        VTABLE_TEXTURE_BUFFER,
        VTABLE_IMPLICIT_BUFFER,
        VTABLE_IMPLICIT_DEPTH,
        VTABLE_ADDITIONAL_DEPTH,
    ] {
        e.mem.set_u32(vt, COM_DELETE_DTOR);
        e.mem.set_u32(vt + 4, COM_RELEASE);
        e.mem.set_u32(vt + 0x54, OBJ_RELEASE_SURF);
        e.mem.set_u32(vt + 0x58, OBJ_RECREATE);
    }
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
    e.register(ENTER_CS, |_, _| Ret::default());
    e.register(LEAVE_CS, |_, _| Ret::default());
    e.register(REPORT_MSG, |_, _| Ret::default());
    e.register(NI_OBJECT_NEW, |_, a| a[0].into_ret());
    e.register(POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(MEM_ALLOC, |e, a| e.mem.alloc(a[1].max(4)).into_ret());
    e.register(MEM_FREE, |_, _| Ret::default());
    e.register(ALLOCATE_NODE, |e, _| e.mem.alloc(12).into_ret());
    e.register(REMOVE_ELEMENT, |_, _| 0u32.into_ret());
    e.register(STORE_BUFFER_PAIR, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1]);
        e.mem.set_u32(a[0] + 0x0c, a[2]);
        Ret::default()
    });
    e.register(CREATE_DEPTH_BUFFER, |e, a| {
        let buf = e.mem.alloc(0x14);
        e.mem.set_u32(buf + 8, a[0]);
        e.mem.set_u32(buf + 0x0c, a[1]);
        e.mem.set_u32(buf + 0x10, a[2]);
        buf.into_ret()
    });
    e.register(RELEASE_GLOBAL_CONST, |_, _| 1u32.into_ret());
    e.register(FORMAT_NAME, |_, _| 0x010e_f100u32.into_ret());
    e.register(D3D_FORMAT_OF_PIXEL, |_, a| a[0].into_ret());
    e.register(CONVERT_FORMAT, |e, _| e.mem.alloc(0x10).into_ret());
    e.register(XENON_ERROR_STRING, |_, _| 0x010e_f120u32.into_ret());
    e.register(POOL_ALLOC_STAGE, |e, _| e.mem.alloc(0x20).into_ret());
    e.register(POOL_RELEASE_STAGE, |_, _| Ret::default());
    e.register(MEMCPY, |e, a| {
        if a[2] != 0 {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
        }
        a[0].into_ret()
    });
    e.register(COM_DELETE_DTOR, |_, _| Ret::default());
    e.register(COM_ADD_REF, |_, _| 2u32.into_ret());
    e.register(COM_RELEASE, |_, _| 0u32.into_ret());
    e.register(OBJ_RELEASE_SURF, |_, _| Ret::default());
    e.register(OBJ_RECREATE, |_, _| 1u32.into_ret());
    e.register(REND_ENSURE_D3D, |_, _| Ret::default());
    e.register(REND_MAX_TARGETS, |_, _| 4u32.into_ret());
    e.register(REND_INDEP_DEPTH, |_, _| 1u32.into_ret());
    e.register(STAGE_SET_TEX, |_, _| Ret::default());
    e.register(STAGE_SET_STATE, |_, _| Ret::default());

    let surf_vt = e.mem.alloc(0x40);
    e.mem.set_u32(surf_vt + 4, COM_ADD_REF);
    e.mem.set_u32(surf_vt + 8, COM_RELEASE);
    e.mem.set_u32(surf_vt + 0x30, SURF_GET_DESC);
    let surf = e.mem.alloc(8);
    e.mem.set_u32(surf, surf_vt);

    e.register_double(DEV_SET_RT, move |_, _| hr_main.into_ret());
    e.register_double(DEV_SET_DS, move |_, _| hr_main.into_ret());
    e.register_double(DEV_GET_RT, move |e, a| {
        if hr_main >= 0 {
            e.mem.set_u32(a[2], surf);
        }
        hr_main.into_ret()
    });
    e.register_double(DEV_GET_DS, move |e, a| {
        if hr_main >= 0 {
            e.mem.set_u32(a[1], surf);
        }
        hr_main.into_ret()
    });
    e.register_double(DEV_CREATE_DS, move |e, a| {
        if hr_main >= 0 {
            e.mem.set_u32(a[7], surf);
        }
        hr_main.into_ret()
    });
    e.register_double(TEX_GET_LEVEL, move |e, a| {
        let out_idx = if a.len() >= 4 { 3 } else { 2 };
        if hr_main >= 0 {
            e.mem.set_u32(a[out_idx], surf);
        }
        hr_main.into_ret()
    });
    e.register_double(SURF_GET_DESC, move |e, a| {
        if hr_desc >= 0 {
            e.mem.set_u32(a[1], 21);
            e.mem.set_u32(a[1] + 0x18, 640);
            e.mem.set_u32(a[1] + 0x1c, 480);
        }
        hr_desc.into_ret()
    });
    e.register_double(D3D_CHECK_FMT, move |_, _| hr_main.into_ret());

    let rend_vt = e.mem.alloc(0x100);
    e.mem.set_u32(rend_vt + 0xc8, REND_ENSURE_D3D);
    e.mem.set_u32(rend_vt + 0xd8, REND_MAX_TARGETS);
    e.mem.set_u32(rend_vt + 0xdc, REND_INDEP_DEPTH);
    let rend = e.mem.alloc(0x600);
    e.mem.set_u32(rend, rend_vt);
    e.mem.set_u32(rend + 0x5c4, 0);
    e.mem.set_u32(rend + 0x5c8, 1);
    e.mem.set_u32(rend + 0x5d0, 22);
    e.mem.set_u32(RENDERER_GLOBAL, rend);

    let d3d_vt = e.mem.alloc(0x40);
    e.mem.set_u32(d3d_vt + 0x28, D3D_CHECK_FMT);
    let d3d = e.mem.alloc(8);
    e.mem.set_u32(d3d, d3d_vt);
    e.mem.set_u32(DIRECT3D_GLOBAL, d3d);
}

fn make_device(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0xc0);
    e.mem.set_u32(vt + 4, COM_ADD_REF);
    e.mem.set_u32(vt + 8, COM_RELEASE);
    e.mem.set_u32(vt + 0x48, TEX_GET_LEVEL);
    e.mem.set_u32(vt + 0x74, DEV_CREATE_DS);
    e.mem.set_u32(vt + 0x94, DEV_SET_RT);
    e.mem.set_u32(vt + 0x98, DEV_GET_RT);
    e.mem.set_u32(vt + 0x9c, DEV_SET_DS);
    e.mem.set_u32(vt + 0xa0, DEV_GET_DS);
    let obj = e.mem.alloc(8);
    e.mem.set_u32(obj, vt);
    obj
}

#[test]
fn dx9_targets_bits_and_list_walks() {
    Diff::new(entry!(
        0x00e7_cd50,
        dx9_buffer_data::set_render_target(Ptr, u32, u32) -> bool
    ))
    .family(&RENDER)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 5])])
    .setup(|e, c| {
        let hr = if c.word(0) == 4 { -1 } else { 0 };
        setup_dx9_world(e, hr, 0);
        let dev = make_device(e);
        let this = e.mem.alloc(0x20);
        match c.word(0) {
            0 => {}
            1 => {
                e.mem.set_u32(this + 0x14, 0x4000);
                e.mem
                    .set_u32(RENDER_TARGETS_CACHE + 4 * c.word(1).min(3), 0x4000);
            }
            2 => {
                e.mem.set_u32(this + 0x14, 0x4000);
                e.mem.set_u32(this + 0x18, 0x5000);
            }
            _ => {
                e.mem.set_u32(this + 0x14, 0x4000);
            }
        }
        vec![this, dev, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_cdb0,
        dx9_buffer_data::set_depth_stencil_target(Ptr, u32) -> bool
    ))
    .family(&RENDER)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let hr = if c.word(0) == 3 { -1 } else { 0 };
        setup_dx9_world(e, hr, 0);
        let dev = make_device(e);
        let this = e.mem.alloc(0x20);
        if c.word(0) != 0 {
            e.mem.set_u32(this + 0x14, 0x7000);
        }
        if c.word(0) == 1 {
            e.mem.set_u32(DEPTH_SURFACE_CACHE, 0x7000);
        }
        vec![this, dev]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&RENDER)
            .goes_by_address(&[FORMAT_GET_BITS])
            .control_words(&[MAIN_THREAD])
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                setup_dx9_world(e, 0, 0);
                let bits = if c.word(0) == 3 { 24u32 } else { 0 };
                e.register_double(FORMAT_GET_BITS, move |_, _| bits.into_ret());
                let this = e.mem.alloc(0x20);
                if c.word(0) >= 1 {
                    e.mem.set_u32(this + 0x0c, 0x2000);
                }
                if c.word(0) >= 2 {
                    e.mem.set_u32(this + 0x14, 0x3000);
                }
                vec![this]
            })
    };
    Diff::new(entry!(0x00e7_cdf0, dx9_buffer_data::has_depth_bits(Ptr) -> bool))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_ce10, dx9_buffer_data::has_stencil_bits(Ptr) -> bool))
        .with(configure)
        .run()
        .assert_same();

    let configure = |diff: Diff, with_arg: bool| {
        diff.family(&RENDER)
            .control_words(&[MAIN_THREAD])
            .inputs(&[Input::Of(&[0, 2])])
            .setup(move |e, c| {
                setup_dx9_world(e, 0, 0);
                let n = c.word(0);
                if n != 0 {
                    let e1 = e.mem.alloc(0x28);
                    let e2 = e.mem.alloc(0x28);
                    e.mem.set_u32(e1, VTABLE_ADDITIONAL_DEPTH);
                    e.mem.set_u32(e2, VTABLE_ADDITIONAL_DEPTH);
                    let n1 = e.mem.alloc(12);
                    let n2 = e.mem.alloc(12);
                    e.mem.set_u32(n1, n2);
                    e.mem.set_u32(n1 + 8, e1);
                    e.mem.set_u32(n2 + 4, n1);
                    e.mem.set_u32(n2 + 8, e2);
                    e.mem.set_u32(DEPTH_LIST_HEAD, n1);
                    e.mem.set_u32(DEPTH_LIST_TAIL, n2);
                    e.mem.set_u32(DEPTH_LIST_COUNT, 2);
                }
                if with_arg {
                    vec![0x8888]
                } else {
                    vec![]
                }
            })
    };
    Diff::new(entry!(
        0x00e7_cec0,
        dx9_buffer_data::release_all_additional_depth_buffers()
    ))
    .with(|d| configure(d, false))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e7_cf00,
        dx9_buffer_data::recreate_all_additional_depth_buffers(u32)
    ))
    .with(|d| configure(d, true))
    .run()
    .assert_same();
}

#[test]
fn dx9_recreate_paths() {
    Diff::new(entry!(
        0x00e7_ce30,
        dx9_buffer_data::recreate_implicit_depth_stencil(Ptr, u32) -> bool
    ))
    .family(&RENDER)
    .goes_by_address(&[STORE_BUFFER_PAIR, CONVERT_FORMAT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        let (hr1, hr2) = match c.word(0) {
            0 => (-1, 0),
            1 => (0, -1),
            _ => (0, 0),
        };
        setup_dx9_world(e, hr1, hr2);
        let dev = make_device(e);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, VTABLE_IMPLICIT_DEPTH);
        let group = e.mem.alloc(0x14);
        e.mem.set_u32(this + 8, group);
        if c.word(1) != 0 {
            e.mem.set_u32(this + 0x14, dev);
        }
        vec![this, dev]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_cf50,
        dx9_buffer_data::recreate_additional_depth_stencil(Ptr, u32) -> bool
    ))
    .family(&RENDER)
    .goes_by_address(&[REPORT_MSG, XENON_ERROR_STRING, CONVERT_FORMAT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let (hr1, hr2) = match c.word(0) {
            0 | 1 => (-1, 0),
            2 => (0, -1),
            _ => (0, 0),
        };
        setup_dx9_world(e, hr1, hr2);
        let dev = make_device(e);
        let this = e.mem.alloc(0x28);
        e.mem.set_u32(this, VTABLE_ADDITIONAL_DEPTH);
        let group = e.mem.alloc(0x14);
        e.mem.set_u32(group + 8, 512);
        e.mem.set_u32(group + 0x0c, 512);
        e.mem.set_u32(this + 8, group);
        e.mem.set_u32(this + 0x10, c.word(0));
        if c.word(0) != 0 {
            e.mem.set_u32(this + 0x20, 75);
        }
        if c.word(1) != 0 {
            e.mem.set_u32(this + 0x14, dev);
        }
        vec![this, dev]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_cf72,
        dx9_buffer_data::recreate_additional_depth_stencil_body(Ptr, u32) -> bool
    ))
    .family(&RENDER)
    .goes_by_address(&[REPORT_MSG, XENON_ERROR_STRING, CONVERT_FORMAT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let (hr1, hr2) = match c.word(0) {
            0 => (-1, 0),
            1 => (0, -1),
            _ => (0, 0),
        };
        setup_dx9_world(e, hr1, hr2);
        let dev = make_device(e);
        let this = e.mem.alloc(0x28);
        let group = e.mem.alloc(0x14);
        e.mem.set_u32(group + 8, 256);
        e.mem.set_u32(group + 0x0c, 256);
        e.mem.set_u32(this + 8, group);
        e.mem.set_u32(this + 0x10, c.word(0));
        e.mem.set_u32(this + 0x20, 75);
        vec![this, dev]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_d0a0,
        dx9_buffer_data::recreate_implicit_back_buffer(Ptr, u32) -> bool
    ))
    .family(&RENDER)
    .goes_by_address(&[
        FORMAT_NAME,
        STORE_BUFFER_PAIR,
        REPORT_MSG,
        XENON_ERROR_STRING,
        CONVERT_FORMAT,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        let (hr1, hr2) = match c.word(0) {
            0 => (-1, 0),
            1 => (0, -1),
            _ => (0, 0),
        };
        setup_dx9_world(e, hr1, hr2);
        let dev = make_device(e);
        let this = e.mem.alloc(0x5c);
        e.mem.set_u32(this, VTABLE_IMPLICIT_BUFFER);
        let group = e.mem.alloc(0x14);
        e.mem.set_u32(this + 8, group);
        if c.word(1) != 0 {
            e.mem.set_u32(this + 0x14, dev);
            e.mem.set_u32(this + 0x58, dev);
        }
        vec![this, dev]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_destructors_rttis_and_shutdowns() {
    let configure = |diff: Diff| {
        diff.family(&RENDER)
            .control_words(&[MAIN_THREAD])
            .setup(|_, _| vec![0x1000])
    };
    Diff::new(entry!(0x00e7_d220, dx9_buffer_data::texture_buffer_data_get_rtti(Ptr) -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_d550, dx9_buffer_data::implicit_buffer_data_get_rtti(Ptr) -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_d680, dx9_buffer_data::implicit_depth_stencil_get_rtti(Ptr) -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_d9c0, dx9_buffer_data::additional_depth_stencil_get_rtti(Ptr) -> u32))
        .with(configure)
        .run()
        .assert_same();

    let configure = |diff: Diff| {
        diff.family(&RENDER)
            .control_words(&[MAIN_THREAD])
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                setup_dx9_world(e, 0, 0);
                let com = make_device(e);
                let this = e.mem.alloc(0x60);
                if c.word(0) != 0 {
                    e.mem.set_u32(this + 0x0c, 0x3000);
                    e.mem.set_u32(this + 0x14, com);
                    e.mem.set_u32(this + 0x20, com);
                    e.mem.set_u32(this + 0x58, com);
                }
                vec![this]
            })
    };
    Diff::new(entry!(
        0x00e7_d180,
        dx9_buffer_data::release_buffer_surface(Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e7_d1b0,
        dx9_buffer_data::texture_buffer_data_destruct(Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e7_d490,
        dx9_buffer_data::texture_buffer_data_shutdown(Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e7_d4e0,
        dx9_buffer_data::implicit_buffer_data_destruct(Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e7_d560,
        dx9_buffer_data::implicit_buffer_data_shutdown(Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&RENDER)
            .goes_by_address(&[NI_SIZED_DELETE])
            .control_words(&[MAIN_THREAD])
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                setup_dx9_world(e, 0, 0);
                let com = make_device(e);
                let this = e.mem.alloc(0x60);
                e.mem.set_u32(this + 0x14, com);
                vec![this, c.word(0)]
            })
    };
    Diff::new(entry!(0x00e7_d230, dx9_buffer_data::texture_buffer_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with(configure).run().assert_same();
    Diff::new(entry!(0x00e7_d620, dx9_buffer_data::buffer_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with(configure).run().assert_same();
    Diff::new(entry!(0x00e7_d690, dx9_buffer_data::implicit_buffer_data_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with(configure).run().assert_same();

    Diff::new(entry!(
        0x00e7_d940,
        dx9_buffer_data::additional_depth_stencil_construct(Ptr) -> Ptr
    ))
    .family(&RENDER)
    .goes_by_address(&[ALLOCATE_NODE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_dx9_world(e, 0, 0);
        if c.word(0) != 0 {
            let old = e.mem.alloc(12);
            e.mem.set_u32(DEPTH_LIST_HEAD, old);
            e.mem.set_u32(DEPTH_LIST_TAIL, old);
            e.mem.set_u32(DEPTH_LIST_COUNT, 1);
        }
        vec![e.mem.alloc(0x28)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_dbc0,
        dx9_buffer_data::additional_depth_stencil_destruct(Ptr)
    ))
    .family(&RENDER)
    .goes_by_address(&[REMOVE_ELEMENT])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        setup_dx9_world(e, 0, 0);
        let com = make_device(e);
        let this = e.mem.alloc(0x28);
        e.mem.set_u32(this + 0x14, com);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_dc40,
        dx9_buffer_data::additional_depth_stencil_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&RENDER)
    .goes_by_address(&[REMOVE_ELEMENT, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_dx9_world(e, 0, 0);
        vec![e.mem.alloc(0x28), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_creators_and_stage_helpers() {
    Diff::new(entry!(
        0x00e7_d250,
        dx9_buffer_data::texture_buffer_data_create(u32, Ptr, u32, u32) -> u32
    ))
    .family(&RENDER)
    .goes_by_address(&[
        NI_NEW,
        NI_OBJECT_NEW,
        POINTER_ASSIGN,
        REPORT_MSG,
        XENON_ERROR_STRING,
        CONVERT_FORMAT,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let (hr1, hr2) = match c.word(0) {
            0 => (-1, 0),
            1 => (0, -1),
            _ => (0, 0),
        };
        setup_dx9_world(e, hr1, hr2);
        let tex = make_device(e);
        let group_out = e.mem.alloc(4);
        if c.word(1) != 0 {
            let existing = e.mem.alloc(0x14);
            e.mem.set_u32(group_out, existing);
        }
        vec![tex, group_out, c.word(0), 0x42]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_d390,
        dx9_buffer_data::texture_buffer_data_create_cube_face(u32, u32, u32, u32, Ptr) -> u32
    ))
    .family(&RENDER)
    .goes_by_address(&[
        NI_NEW,
        NI_OBJECT_NEW,
        POINTER_ASSIGN,
        REPORT_MSG,
        XENON_ERROR_STRING,
        CONVERT_FORMAT,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        let (hr1, hr2) = match c.word(0) {
            0 => (-1, 0),
            1 => (0, -1),
            _ => (0, 0),
        };
        setup_dx9_world(e, hr1, hr2);
        let tex = make_device(e);
        let group_out = e.mem.alloc(4);
        if c.word(1) != 0 {
            let existing = e.mem.alloc(0x14);
            e.mem.set_u32(group_out, existing);
        }
        vec![tex, 2, 0, 0, group_out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_d6b0,
        dx9_buffer_data::implicit_buffer_data_create(u32, Ptr, Ptr) -> u32
    ))
    .family(&RENDER)
    .goes_by_address(&[
        FORMAT_NAME,
        NI_NEW,
        NI_OBJECT_NEW,
        POINTER_ASSIGN,
        MEMCPY,
        REPORT_MSG,
        XENON_ERROR_STRING,
        CONVERT_FORMAT,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Flag])
    .setup(|e, c| {
        let (hr1, hr2) = match c.word(0) {
            0 => (-1, 0),
            1 => (0, -1),
            _ => (0, 0),
        };
        setup_dx9_world(e, hr1, hr2);
        if c.word(2) != 0 {
            e.mem.set_u32(MAX_RENDER_TARGETS, 0);
        }
        let dev = make_device(e);
        let present = e.mem.alloc(0x38);
        e.mem.set_u32(present, 1280);
        e.mem.set_u32(present + 4, 720);
        let group_out = e.mem.alloc(4);
        if c.word(1) != 0 {
            let existing = e.mem.alloc(0x14);
            e.mem.set_u32(group_out, existing);
        }
        vec![dev, present, group_out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_d850,
        dx9_buffer_data::implicit_depth_stencil_create(u32, Ptr) -> u32
    ))
    .family(&RENDER)
    .goes_by_address(&[NI_NEW, CREATE_DEPTH_BUFFER, CONVERT_FORMAT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        let (hr1, hr2) = match c.word(0) {
            0 => (-1, 0),
            1 => (0, -1),
            _ => (0, 0),
        };
        setup_dx9_world(e, hr1, hr2);
        let dev = make_device(e);
        let group_out = e.mem.alloc(4);
        if c.word(1) != 0 {
            let existing = e.mem.alloc(0x14);
            e.mem.set_u32(group_out, existing);
        }
        vec![dev, group_out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_d9d0,
        dx9_buffer_data::additional_depth_stencil_create(u32, Ptr, u32, u32) -> u32
    ))
    .family(&RENDER)
    .goes_by_address(&[
        NI_NEW,
        ALLOCATE_NODE,
        REPORT_MSG,
        XENON_ERROR_STRING,
        D3D_FORMAT_OF_PIXEL,
        CONVERT_FORMAT,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let (hr1, hr2) = match c.word(0) {
            2 => (-1, 0),
            3 => (0, -1),
            _ => (0, 0),
        };
        setup_dx9_world(e, hr1, hr2);
        let dev = make_device(e);
        let group_out = e.mem.alloc(4);
        let group = e.mem.alloc(0x14);
        e.mem.set_u32(group + 8, 512);
        e.mem.set_u32(group + 0x0c, 512);
        e.mem.set_u32(group_out, group);
        let pfmt = match c.word(0) {
            0 => 0,
            1 => {
                e.register(D3D_FORMAT_OF_PIXEL, |_, _| 0u32.into_ret());
                0x2222
            }
            _ => 75,
        };
        vec![dev, group_out, pfmt, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_dc60,
        dx9_buffer_data::texture_stage_construct(Ptr) -> Ptr
    ))
    .family(&RENDER)
    .goes_by_address(&[POOL_ALLOC_STAGE])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        setup_dx9_world(e, 0, 0);
        let this = e.mem.alloc(0x68);
        e.mem.write(this, &[0xaa; 0x68]);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_dd50,
        dx9_buffer_data::disable_unused_stages(u32)
    ))
    .family(&RENDER)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 2, 4, 6])])
    .setup(|e, c| {
        setup_dx9_world(e, 0, 0);
        let vt = e.mem.alloc(0x100);
        e.mem.set_u32(vt + 0xc0, STAGE_SET_STATE);
        e.mem.set_u32(vt + 0xdc, STAGE_SET_TEX);
        let target = e.mem.alloc(8);
        e.mem.set_u32(target, vt);
        e.mem.set_u32(STAGE_STATE_TARGET, target);
        e.mem.set_u32(STAGE_LIMIT_FIXED, 3);
        e.mem.set_u32(STAGE_LIMIT_ALL, 5);
        vec![c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_ddf0,
        dx9_buffer_data::texture_stage_coord_index(Ptr) -> u32
    ))
    .family(&RENDER)
    .goes_by_address(&[CACHED_STAGE_STATE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_dx9_world(e, 0, 0);
        let hit = c.word(0) != 0;
        e.register_double(CACHED_STAGE_STATE, move |e, a| {
            if hit {
                e.mem.set_u32(a[2], 7);
                1u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 4, 3);
        e.mem.set_u32(this + 0x10, 0x9000);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_de30,
        dx9_buffer_data::texture_stage_destruct(Ptr)
    ))
    .family(&RENDER)
    .goes_by_address(&[RELEASE_GLOBAL_CONST, POOL_RELEASE_STAGE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_dx9_world(e, 0, 0);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x10, 0x7777);
        if c.word(0) != 0 {
            let entry_obj = e.mem.alloc(0x10);
            let text = if c.word(0) == 1 {
                e.mem.u32(EMPTY_FIXED_STRING)
            } else {
                let block = e.mem.alloc(0x20);
                e.mem.set_u32(block, 2);
                block + 8
            };
            e.mem.set_u32(entry_obj + 8, text);
            e.mem.set_u32(this + 0x18, entry_obj);
        }
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_ec90,
        dx9_buffer_data::init_texture_stage_pool()
    ))
    .family(&RENDER)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_dx9_world(e, 0, 0);
        let ok = c.word(0) != 0;
        e.register_double(MEM_ALLOC, move |e, a| {
            if ok {
                e.mem.alloc(a[1]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        vec![]
    })
    .run()
    .assert_same();
}
