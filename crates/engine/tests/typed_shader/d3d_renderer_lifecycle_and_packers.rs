//! Differential tests for `NiDX9Renderer` lifecycle/draw/declaration helpers
//! (`d3d_renderer_lifecycle`, 20) and vertex stream packers (`d3d_vertex_packers`, 13)
//! (`gamebryo-061`, 33 functions).

use super::d3d_shaders_core::{setup_base, OBJ_SLOT_BASE, OBJ_VT};
use super::dx9_renderer_ops::{setup_initialize, Dx9OpsDiff};
use super::ROUNDING_BY_THREAD;
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, AbiFn, Engine};
use engine_typed::shader::{d3d_renderer_lifecycle as life, d3d_vertex_packers as pack, SHADER};

const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_DELETE: u32 = 0x00aa_1460;
const MEM_FREE: u32 = 0x00aa_4060;
const REPORT_EMPTY: u32 = 0x00a2_9680;
const MEMCPY: u32 = 0x00ec_44d0;
const MEMSET: u32 = 0x00ec_61c0;
const STRNCPY_S: u32 = 0x00ec_8d5f;
const MAP_SET: u32 = 0x00b5_7ea0;
const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
const MAP_GET_NEXT: u32 = 0x00b5_7f20;
const DRAW_LIST_REMOVE: u32 = 0x00b7_1300;
const SCENE_LIST_REMOVE: u32 = 0x00e7_4d40;
const RENDERER_BASE_CONSTRUCT: u32 = 0x00a6_2af0;
const RENDERER_BASE_DESTRUCT: u32 = 0x00a6_2b60;
const UNLOAD_MATERIALS: u32 = 0x00a8_f870;
const REGISTER_PST_LOADER: u32 = 0x00a9_8460;
const RELEASE_DEPTH_BUFFERS: u32 = 0x00e7_cec0;
const ARRAY_SET_AT: u32 = 0x00ba_3aa0;
const UNREGISTER_ALL_SHADERS: u32 = 0x00aa_0000;
const RELEASE_INIT_RENDERER: u32 = 0x00e7_e8d0;

const LIST_REMOVE_ALL: u32 = 0x004e_d900;
const FREE_LIBRARY: u32 = 0x00fd_f0a8;
const STREAM_UNREG: u32 = 0x00a6_3520;
const STREAM_REG: u32 = 0x00a6_4900;
const PACKER_OUTER_TABLE: u32 = 0x0126_f550;

fn setup_lifecycle(e: &mut Engine) {
    setup_base(e);
    super::dx9_renderer::map_dx9_pages(e);
    e.map(0x011b_e000, 0x2000);
    e.map(0x011f_4000, 0x1000);
    e.map(0x0126_f000, 0x1000);
    for addr in [
        NI_FREE,
        NI_DELETE,
        MEM_FREE,
        REPORT_EMPTY,
        STRNCPY_S,
        MAP_SET,
        MAP_REMOVE_ALL,
        DRAW_LIST_REMOVE,
        SCENE_LIST_REMOVE,
        RENDERER_BASE_DESTRUCT,
        UNLOAD_MATERIALS,
        REGISTER_PST_LOADER,
        RELEASE_DEPTH_BUFFERS,
        ARRAY_SET_AT,
        UNREGISTER_ALL_SHADERS,
        RELEASE_INIT_RENDERER,
        LIST_REMOVE_ALL,
        FREE_LIBRARY,
        STREAM_UNREG,
        STREAM_REG,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(RENDERER_BASE_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1].to_le_bytes()[0]);
        }
        a[0].into_ret()
    });
    e.register(MEMCPY, |e, a| {
        for i in 0..a[2] {
            let b = e.mem.u8(a[1] + i);
            e.mem.set_u8(a[0] + i, b);
        }
        a[0].into_ret()
    });
    e.register(MAP_GET_NEXT, |e, a| {
        let pos = e.mem.u32(a[1]);
        if pos != 0 {
            let k = e.mem.u32(pos + 4);
            let v = e.mem.u32(pos + 8);
            e.mem.set_u32(a[2], k);
            e.mem.set_u32(a[3], v);
            e.mem.set_u32(a[1], e.mem.u32(pos));
        }
        Ret::default()
    });
}

#[test]
fn renderer_maps_arrays_and_shutdown() {
    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .goes_by_address(&[NI_FREE, NI_DELETE, MAP_REMOVE_ALL])
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                setup_lifecycle(e);
                let map = e.mem.alloc(0x14);
                let buckets = e.mem.alloc(0x10);
                e.mem.set_u32(map + 4, 4);
                e.mem.set_u32(map + 8, buckets);
                vec![map, c.word(0)]
            })
    };
    Diff::new(entry!(0x00e6_e8f0, life::vb_block_map_base_delete(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e6_e930, life::vb_block_map_delete(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e6_e970, life::window_map_base_delete(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e6_e9b0, life::window_map_delete(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e6_e9f0, life::rendered_texture_map_base_delete(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e6_ea30, life::rendered_texture_map_delete(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e6_ea70, life::rendered_cube_map_base_delete(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e6_eab0, life::rendered_cube_map_delete(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e6_eaf0, life::dynamic_texture_map_base_delete(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e6_eb30, life::dynamic_texture_map_delete(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e6_eba0, life::pixel_format_map_base_delete(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e6_ebe0, life::pixel_format_map_delete(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e6_eb70,
        life::malloc_pointer_array_delete(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_FREE, NI_DELETE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_lifecycle(e);
        let arr = e.mem.alloc(0x10);
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(arr + 4, block);
        vec![arr, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e6_ec20, life::shutdown_direct3d_globals()))
        .family(&SHADER)
        .goes_by_address(&[NI_FREE, NI_DELETE])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            setup_lifecycle(e);
            if c.word(0) != 0 {
                let com = e.mem.alloc(8);
                e.mem.set_u32(com, OBJ_VT);
                e.mem.set_u32(0x0126_f0d8, com);
                e.mem.set_u32(0x0126_f0d4, 0x4444);
            }
            if c.word(1) != 0 {
                let desc = e.mem.alloc(0x14);
                e.mem.set_u32(0x0126_f0e8, desc);
            }
            e.mem.set_u32(0x0126_f0dc, 1);
            vec![]
        })
        .goes_by_address(&[0x004e_d900])
        .run()
        .assert_same();
}

#[test]
fn renderer_transform_draw_and_lifecycle() {
    Diff::new(entry!(
        0x00e6_fda0,
        life::set_skinned_model_transform(Ptr, Ptr, Ptr, Ptr)
    ))
    .family_with_doubles(&SHADER)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[3, 4, 5]), Input::F32])
    .float_sweep(8)
    .setup(|e, c| {
        setup_lifecycle(e);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let state = e.mem.alloc(8);
        e.mem.set_u32(state, OBJ_VT);
        let renderer = e.mem.alloc(0xa00);
        e.mem.set_u32(renderer + 0x288, dev);
        e.mem.set_u32(renderer + 0x8b8, state);
        let bones = e.mem.alloc(0x30);
        let mats = e.mem.alloc(0x200);
        e.mem.set_u32(bones + 0x28, mats);
        let part = e.mem.alloc(0x28);
        let idx = e.mem.alloc(0x10);
        for i in 0..4u32 {
            e.mem.set_u16(idx + i * 2, u16::try_from(i).unwrap_or(0));
        }
        e.mem.set_u32(part + 4, idx);
        e.mem
            .set_u16(part + 0x20, u16::try_from(c.word(0)).unwrap_or(0));
        let xf = e.mem.alloc(0x34);
        let scale = c.f32(1);
        for i in 0..12u32 {
            e.mem
                .set_f32(xf + i * 4, if i % 4 == 0 { 1.0 } else { 0.25 });
        }
        e.mem.set_u32(xf + 0x30, scale.to_bits());
        vec![renderer, bones, part, xf]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_15a0,
        life::render_geometry_passes(Ptr, Ptr, u32, u32, u32, u32, u32)
    ))
    .family_with_doubles(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        setup_lifecycle(e);
        let mode = c.word(0);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let state = e.mem.alloc(8);
        e.mem.set_u32(state, OBJ_VT);
        let renderer = e.mem.alloc(0x900);
        e.mem.set_u32(renderer + 0xc, 0x111);
        e.mem.set_u32(renderer + 0x10, 0x222);
        e.mem.set_u32(renderer + 0x288, dev);
        e.mem.set_u32(renderer + 0x8b8, state);

        let shader = e.mem.alloc(8);
        e.mem.set_u32(shader, OBJ_VT);
        let geom = e.mem.alloc(0xd0);
        e.mem.set_u32(geom, OBJ_VT);
        e.mem.set_u32(geom + 0xc0, shader);

        let data = e.mem.alloc(0x58);
        e.mem.set_u32(data + 0x18, 0x10);
        e.mem.set_u32(data + 0x38, 0);
        e.mem.set_u32(data + 0x3c, 4);
        e.mem.set_u32(data + 0x40, 6);
        e.mem.set_u32(data + 0x48, if mode == 2 { 0 } else { 2 });
        if mode >= 2 {
            e.mem.set_u32(data + 0x34, 1);
        }
        if mode == 3 {
            let lens = e.mem.alloc(8);
            e.mem.set_u16(lens, 5);
            e.mem.set_u16(lens + 2, 4);
            e.mem.set_u32(data + 0x4c, lens);
        }

        let extra_obj = e.mem.alloc(0xd0);
        e.mem.set_u32(extra_obj + 0xc4, 9);
        let parts = e.mem.alloc(0xd8);
        let sub_obj = e.mem.alloc(0x48);
        e.mem.set_u16(sub_obj + 0x40, 7);
        e.mem.set_u32(parts + 0xb8, sub_obj);
        let entries = e.mem.alloc(0x28);
        e.mem.set_u32(entries, 2);
        e.mem.set_u32(entries + 0xc, 5);
        e.mem.set_u8(entries + 0x10, 1);
        e.mem.set_u8(entries + 0x14 + 0x10, 0);
        e.mem.set_u32(parts + 0xc4, entries);
        e.mem.set_u32(parts + 0xc8, 2);
        e.mem.set_u8(parts + 0xcd, u8::from(mode == 5));

        e.register_double(OBJ_SLOT_BASE + 0x54, move |_, _| {
            u32::from(mode == 0).into_ret()
        });
        e.register(OBJ_SLOT_BASE + 0x90, |_, _| 1u32.into_ret());
        e.register(OBJ_SLOT_BASE + 0x94, |_, _| 0u32.into_ret());
        e.register_double(OBJ_SLOT_BASE + 0x6c, move |_, _| data.into_ret());
        e.register_double(OBJ_SLOT_BASE + 0x2c, move |_, _| {
            (if mode == 4 { extra_obj } else { 0 }).into_ret()
        });
        e.register_double(OBJ_SLOT_BASE + 0x28, move |_, _| {
            (if mode >= 4 { parts } else { 0 }).into_ret()
        });

        vec![renderer, geom, 0, 1, 2, 3, data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_54a0, life::renderer_construct(Ptr) -> Ptr))
        .family_with_doubles(&SHADER)
        .goes_by_address(&[RENDERER_BASE_CONSTRUCT, NI_ALLOC, MEMSET])
        .setup(|e, _| {
            setup_lifecycle(e);
            vec![e.mem.alloc(0xb80)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_5a70, life::renderer_destruct(Ptr)))
        .family_with_doubles(&SHADER)
        .goes_by_address(&[
            NI_FREE,
            NI_DELETE,
            MAP_SET,
            MAP_REMOVE_ALL,
            MAP_GET_NEXT,
            UNLOAD_MATERIALS,
            UNREGISTER_ALL_SHADERS,
            RELEASE_INIT_RENDERER,
            RELEASE_DEPTH_BUFFERS,
            REGISTER_PST_LOADER,
            DRAW_LIST_REMOVE,
            SCENE_LIST_REMOVE,
            RENDERER_BASE_DESTRUCT,
        ])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_lifecycle(e);
            e.mem.set_u32(0x011b_f558, 2);
            let renderer = e.mem.alloc(0xb80);
            for offset in [0x610, 0x890, 0xb14] {
                e.mem.set_u32(renderer + offset, OBJ_VT);
            }
            if c.word(0) != 0 {
                let dev = e.mem.alloc(8);
                e.mem.set_u32(dev, OBJ_VT);
                let state = e.mem.alloc(8);
                e.mem.set_u32(state, OBJ_VT);
                let obj = e.mem.alloc(8);
                e.mem.set_u32(obj, OBJ_VT);
                e.mem.set_u32(renderer + 0x288, dev);
                e.mem.set_u32(renderer + 0x6e8, 2);
                e.mem.set_u32(renderer + 0x8ac, obj);
                e.mem.set_u32(renderer + 0x8b8, state);
                e.mem.set_u32(renderer + 0x8bc, obj);
                e.mem.set_u32(renderer + 0x8c0, obj);
                e.mem.set_u32(renderer + 0x8c4, obj);
                let block = e.mem.alloc(0x23c);
                e.mem.set_u32(renderer + 0x8c8, block);
                let item = e.mem.alloc(0x10);
                e.mem.set_u32(renderer + 0x620, item);
                let chain1 = e.mem.alloc(0x24);
                let chain2 = e.mem.alloc(0x24);
                e.mem.set_u32(chain1 + 0x20, chain2);
                let b610 = e.mem.alloc(4);
                let n610 = e.mem.alloc(0x10);
                e.mem.set_u32(n610 + 4, 7);
                e.mem.set_u32(n610 + 8, chain1);
                e.mem.set_u32(b610, n610);
                e.mem.set_u32(renderer + 0x610 + 4, 1);
                e.mem.set_u32(renderer + 0x610 + 8, b610);
                let b890 = e.mem.alloc(4);
                let n890 = e.mem.alloc(0x10);
                let win = e.mem.alloc(0x10);
                e.mem.set_u32(win, OBJ_VT);
                e.mem.set_u32(win + 4, 1);
                e.mem.set_u32(n890 + 8, win);
                e.mem.set_u32(b890, n890);
                e.mem.set_u32(renderer + 0x890 + 4, 1);
                e.mem.set_u32(renderer + 0x890 + 8, b890);
                let part = e.mem.alloc(0x18);
                let held = e.mem.alloc(8);
                e.mem.set_u32(held, OBJ_VT);
                e.mem.set_u32(held + 4, 1);
                e.mem.set_u32(part + 0x10, held);
                e.register(OBJ_SLOT_BASE + 0xa4, |_, _| 1u32.into_ret());
                e.register_double(OBJ_SLOT_BASE + 0xb0, move |_, _| part.into_ret());
                e.register_double(OBJ_SLOT_BASE + 0xb4, move |_, _| part.into_ret());
                let bb14 = e.mem.alloc(4);
                let nb14 = e.mem.alloc(0x10);
                e.mem.set_u32(nb14 + 8, 0x9999);
                e.mem.set_u32(bb14, nb14);
                e.mem.set_u32(renderer + 0xb14 + 4, 1);
                e.mem.set_u32(renderer + 0xb14 + 8, bb14);
                let decl = e.mem.alloc(8);
                e.mem.set_u32(decl, OBJ_VT);
                e.mem.set_u32(decl + 4, 1);
                e.mem.set_u32(0x0126_f108, decl);
                let r0 = e.mem.alloc(8);
                e.mem.set_u32(r0, OBJ_VT);
                e.mem.set_u32(r0 + 4, 1);
                e.mem.set_u32(renderer + 0x870, r0);
                e.mem.set_u32(renderer + 0x8fc, r0);
                e.mem.set_u32(renderer + 0x630, r0);
            }
            vec![renderer]
        })
        .goes_by_address(&[0x00e9_1fd0])
        .goes_by_address(&[0x00a6_3520])
        .goes_by_address(&[0x004e_d900])
        .run()
        .assert_same();

    Diff::new((0x00e7_6210, life::renderer_create_entry as AbiFn))
        .dx9_ops()
        .goes_by_address(&[0x00a6_22d0])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let mode = c.word(0);
            let mut args = setup_initialize(e, if mode == 2 { 3 } else { 0 });
            let renderer = args.remove(0);
            let vt = e.mem.u32(renderer);
            let renderer_vtable = 0x010e_e4bc;
            for offset in (0..0x200).step_by(4) {
                e.mem
                    .set_u32(renderer_vtable + offset, e.mem.u32(vt + offset));
            }
            args.push(0);
            if mode == 0 {
                e.mem.set_u32(0x0126_f0d8, 0);
                e.register(0x00fd_f0b0, |_, _| 0u32.into_ret());
            }
            // The DX9 fixture enables NiMain and dispatch. Let the real loader
            // calls remove from an empty bucket and insert a node into it.
            let loaders = e.mem.alloc(0x14);
            let slots = e.mem.alloc(0x10);
            let bucket = e.mem.alloc(4);
            let free = e.mem.alloc(12);
            let hash = e.mem.alloc(4);
            let insert = e.mem.alloc(4);
            e.mem.set_u32(0x011f_4784, loaders);
            e.mem.set_u32(loaders, slots);
            e.mem.set_u32(loaders + 4, 1);
            e.mem.set_u32(loaders + 8, bucket);
            e.mem.set_u32(loaders + 12, 0);
            e.mem.set_u32(bucket, 0);
            e.mem.set_u32(0x011c_5f58, free);
            e.mem.set_u32(free, 0);
            e.mem.set_u32(slots + 4, hash);
            e.mem.set_u32(slots + 12, insert);
            e.register_double(hash, |_, _| 0u32.into_ret());
            e.register_double(insert, |e, a| {
                e.mem.set_u32(a[1] + 4, a[2]);
                e.mem.set_u32(a[1] + 8, a[3]);
                Ret::default()
            });
            args
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_6660,
        life::declaration_add_element(Ptr, Ptr, u32) -> u32
    ))
    .family_with_doubles(&SHADER)
    .inputs(&[Input::Of(&[0, 3, 0x11, 0x12])])
    .setup(|e, c| {
        setup_lifecycle(e);
        for i in 0..0x12u32 {
            e.mem.set_u32(0x011b_ee68 + i * 4, i.wrapping_add(1) & 0xff);
            e.mem.set_u32(0x0126_f508 + i * 4, (i + 1) * 4);
        }
        for i in 0..8u32 {
            e.mem.set_u32(0x011b_eeb0 + i * 4, i + 2);
            e.mem.set_u32(0x011b_eecc + i * 4, i + 3);
        }
        let this = e.mem.alloc(0x34);
        let elems = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x18, 1);
        e.mem.set_u32(this + 0x2c, elems);
        let entry = e.mem.alloc(0x20);
        e.mem.set_u16(entry + 4, 0x10);
        e.mem.set_u32(entry + 0xc, c.word(0));
        e.mem.set_u32(entry + 0x10, 2);
        e.mem.set_u32(entry + 0x14, 4);
        e.mem.set_u8(entry + 0x18, 5);
        vec![this, entry, 2]
    })
    .run()
    .assert_same();
}

#[test]
fn vertex_packers_and_handler_installer() {
    let configure = |diff: Diff, addr: u32, fmt_base: u32, src_stride: u32| {
        let is_short = addr < 0x00e7_7b50;
        let dst_stride = if is_short { 8u32 } else { 4u32 };
        diff.family(&SHADER)
            .goes_by_address(&[MEMCPY, MEMSET])
            .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 4])])
            .setup(move |e, c| {
                setup_lifecycle(e);
                let mode = c.word(0);
                let kind_delta = c.word(1);
                let desc = e.mem.alloc(0x30);
                let dst = e.mem.alloc(0x60);
                e.mem
                    .set_u32(desc, if is_short && mode == 3 { 7 } else { 6 });
                e.mem.set_u32(desc + 4, fmt_base + kind_delta);
                e.mem.set_u16(desc + 8, 3);
                if mode == 2 {
                    let idx = e.mem.alloc(8);
                    e.mem.set_u16(idx, 2);
                    e.mem.set_u16(idx + 2, 0);
                    e.mem.set_u16(idx + 4, 1);
                    e.mem.set_u32(desc + 0xc, idx);
                }
                if mode != 0 {
                    let src = e.mem.alloc(src_stride * 4);
                    for i in 0..(src_stride * 4) {
                        let byte =
                            ((i.wrapping_mul(37).wrapping_add(0x83)) & 0xff).to_le_bytes()[0];
                        e.mem.set_u8(src + i, byte);
                    }
                    e.mem.set_u32(desc + 0x10, src);
                }
                e.mem.set_u32(desc + 0x14, src_stride);
                e.mem.set_u32(desc + 0x18, src_stride);
                e.mem.set_u32(desc + 0x1c, dst_stride);
                e.mem.set_u32(desc + 0x20, dst_stride);
                e.mem.set_u32(desc + 0x2c, dst);
                vec![desc]
            })
    };
    Diff::new(entry!(0x00e7_6e30, pack::pack_i32_to_shorts(Ptr) -> u32))
        .with(|d| configure(d, 0x00e7_6e30, 0x05, 16))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_7010, pack::pack_u32_to_shorts(Ptr) -> u32))
        .with(|d| configure(d, 0x00e7_7010, 0x09, 16))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_71f0, pack::pack_i16_to_shorts(Ptr) -> u32))
        .with(|d| configure(d, 0x00e7_71f0, 0x0d, 8))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_73b0, pack::pack_u16_to_shorts(Ptr) -> u32))
        .with(|d| configure(d, 0x00e7_73b0, 0x11, 8))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_7590, pack::pack_i8_to_shorts(Ptr) -> u32))
        .with(|d| configure(d, 0x00e7_7590, 0x15, 4))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_7770, pack::pack_u8_to_shorts(Ptr) -> u32))
        .with(|d| configure(d, 0x00e7_7770, 0x19, 4))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_7b50, pack::pack_i32_to_bytes(Ptr) -> u32))
        .with(|d| configure(d, 0x00e7_7b50, 0x05, 16))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_7d00, pack::pack_u32_to_bytes(Ptr) -> u32))
        .with(|d| configure(d, 0x00e7_7d00, 0x09, 16))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_7eb0, pack::pack_i16_to_bytes(Ptr) -> u32))
        .with(|d| configure(d, 0x00e7_7eb0, 0x0d, 8))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_8060, pack::pack_u16_to_bytes(Ptr) -> u32))
        .with(|d| configure(d, 0x00e7_8060, 0x11, 8))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_8210, pack::pack_i8_to_bytes(Ptr) -> u32))
        .with(|d| configure(d, 0x00e7_8210, 0x15, 4))
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_83b0, pack::pack_u8_to_bytes(Ptr) -> u32))
        .with(|d| configure(d, 0x00e7_83b0, 0x19, 4))
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_8560, pack::set_packer_handler(u32, u32)))
        .family(&SHADER)
        .goes_by_address(&[ARRAY_SET_AT])
        .inputs(&[
            Input::Of(&[0, 1, 3, 4, 5, 6, 7, 8]),
            Input::Of(&[0, 1, 2, 4, 5, 9, 16, 20, 25, 29, 32, 33]),
        ])
        .setup(|e, c| {
            setup_lifecycle(e);
            let table = e.mem.alloc(0x10);
            let outer = e.mem.alloc(0x40);
            for i in 0..10u32 {
                let ent = e.mem.alloc(0x14);
                e.mem.set_u32(outer + i * 4, ent);
            }
            e.mem.set_u32(table + 4, outer);
            e.mem.set_u32(PACKER_OUTER_TABLE, table);
            vec![c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}
