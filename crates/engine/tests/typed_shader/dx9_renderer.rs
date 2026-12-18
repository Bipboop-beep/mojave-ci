//! Differential tests for `engine_typed::shader::dx9_renderer` (gamebryo-056, 57 functions)
//! against the translations in `engine-gamebryo`.

use super::{gamebryo_heap, obj, ret, set, slot_answer, vtable, Common, RETS, VT_FN};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::{cell_refs, crt, dispatch, draw, geometry, nimain, shader};
use shader::dx9_renderer as dx9;

pub(super) const ROUNDING_BY_THREAD: [u16; 5] = [0x007f, 0x047f, 0x087f, 0x0c7f, 0x027f];

macro_rules! dx9_slots {
    ($e:expr; $($s:literal),* $(,)?) => {
        $($e.register(VT_FN + $s, slot_answer::<$s>);)*
    };
}

/// Minimal test environment for `NiDX9Renderer` tests: maps `RETS` and static pages, and
/// registers vtable slot stand-ins without colliding with any typed family.
pub(super) fn init_dx9_env(e: &mut Engine) {
    super::crt_thread::install(e);
    if !e.mem.is_mapped(RETS) {
        e.map(RETS, 0x1000);
    }
    map_dx9_pages(e);
    dx9_slots!(
        e;
        0x00, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38, 0x40, 0x48,
        0x4c, 0x50, 0x54, 0x58, 0x5c, 0x60, 0x64, 0x68, 0x6c, 0x70, 0x74, 0x78, 0x7c, 0x80,
        0x84, 0x88, 0x8c, 0x90, 0x94, 0x98, 0x9c, 0xa0, 0xa4, 0xa8, 0xac, 0xb0, 0xb4, 0xb8,
        0xbc, 0xc4, 0xc8, 0xcc, 0xd4, 0xd8, 0xdc, 0xf8, 0x100, 0x108, 0x140, 0x144, 0x148,
        0x14c, 0x158, 0x188, 0x18c, 0x190, 0x194, 0x1a0
    );
}

const HEAP_ALLOC_OK: u32 = 0x00ff_e200;
const HEAP_ALLOC_NULL: u32 = 0x00ff_e204;
const HEAP_FREE: u32 = 0x00ff_e208;
const MAP_HASH_FN: u32 = 0x00ff_e210;
const MAP_EQ_FN: u32 = 0x00ff_e214;
const MAP_SET_FN: u32 = 0x00ff_e218;
const MAP_CLEAR_FN: u32 = 0x00ff_e21c;
const MAP_NEW_FN: u32 = 0x00ff_e220;
const MAP_DEL_FN: u32 = 0x00ff_e224;
const D3D_CREATE9_FN: u32 = 0x00ff_e230;
const D3D_CREATE9_EX_FN: u32 = 0x00ff_e234;
const LOCK_RECT_FN: u32 = 0x00ff_e238;
const UNLOCK_RECT_FN: u32 = 0x00ff_e23c;
const GET_CAPS_FN: u32 = 0x00ff_e240;
const CHECK_MS_FN: u32 = 0x00ff_e244;
const GET_ADAPTER_ID_FN: u32 = 0x00ff_e248;

pub(super) trait Dx9Diff {
    fn dx9_common(self) -> Diff;
}

impl Dx9Diff for Diff {
    fn dx9_common(self) -> Diff {
        self.common()
            .family(&crt::CRT)
            .family(&dispatch::DISPATCH)
            .family(&cell_refs::CELL_REFS)
            .family(&geometry::GEOMETRY)
            .family(&nimain::NIMAIN)
            .family(&draw::DRAW)
    }
}

/// Maps all static pages read or written by the `NiDX9Renderer` family tests.
pub(super) fn map_dx9_pages(e: &mut Engine) {
    for page in [
        0x0101_0000u32,
        0x0102_0000,
        0x0109_0000,
        0x010a_0000,
        0x010e_0000,
        0x011a_9000,
        0x011b_f000,
        0x011a_b000,
        0x011a_a000,
        0x011c_5000,
        0x011f_4000,
        0x011f_5000,
        0x011f_6000,
        0x011f_9000,
        0x0126_e000,
        0x0126_f000,
    ] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
    for offset in [0x1000u32, 0x2000, 0x6000, 0xa000, 0xe000] {
        if !e.mem.is_mapped(0x0101_0000 + offset) {
            e.map(0x0101_0000 + offset, 0x1000);
        }
    }
    for addr in [
        0x0102_2000u32,
        0x0109_b000,
        0x0109_9000,
        0x010e_d000,
        0x010e_e000,
    ] {
        if !e.mem.is_mapped(addr) {
            e.map(addr, 0x1000);
        }
    }
}

/// Installs the Gamebryo allocator behind `00aa13e0`, `00aa1460`, `00aa1110`.
pub(super) fn install_heap(e: &mut Engine, succeed: bool) {
    fn alloc_ok(e: &mut Engine, a: &[u32]) -> Ret {
        let size = e.mem.u32(a[1]).max(4);
        ret(e.mem.alloc(size))
    }
    fn alloc_null(_e: &mut Engine, _a: &[u32]) -> Ret {
        ret(0)
    }
    fn free_block(e: &mut Engine, a: &[u32]) -> Ret {
        let count = e.mem.u32(RETS + 0x700).wrapping_add(1);
        e.mem.set_u32(RETS + 0x700, count);
        e.mem.set_u32(RETS + 0x704, a[1]);
        ret(0)
    }
    let _ = (HEAP_ALLOC_OK, HEAP_ALLOC_NULL, HEAP_FREE);
    gamebryo_heap(e, if succeed { alloc_ok } else { alloc_null }, free_block);
}

/// Installs refcount interlocked increment/decrement and critical section stand-ins.
pub(super) fn install_sync(e: &mut Engine) {
    for slot in [0x00fd_f054, 0x00fd_f058] {
        e.register(slot, |_, _| ret(0));
    }
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f05c, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(0)
    });
    e.register(0x00fd_f100, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(0)
    });
    e.register(0x00fd_f1d0, |_, _| ret(1));
    e.register(0x00fd_f1bc, |e, a| {
        let cur = e.mem.u32(a[0]);
        if cur == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        ret(cur)
    });
}

/// Allocates a 0xb80-byte `NiDX9Renderer` with vtable, device, render state and target group.
pub(super) fn make_renderer(e: &mut Engine, device_slots: &[(u32, u32)]) -> (u32, u32, u32) {
    init_dx9_env(e);
    install_sync(e);
    let vt = vtable(e, &[]);
    let dev_vt = vtable(e, device_slots);
    let device = obj(e, 0x20, dev_vt);
    let state = obj(e, 0x20, vt);
    let renderer = obj(e, 0xb80, vt);
    set(e, renderer + 0x288, device);
    set(e, renderer + 0x8b8, state);
    let ib_mgr = obj(e, 0x50, vt);
    set(e, renderer + 0x8c0, ib_mgr);
    let vb_mgr = obj(e, 0x100, vt);
    let tex_mgr = obj(e, 0x100, vt);
    let geom_mgr = obj(e, 0x20, vt);
    set(e, renderer + 0x8bc, vb_mgr);
    set(e, renderer + 0x8c4, tex_mgr);
    set(e, renderer + 0x8ac, geom_mgr);
    let target_group = obj(e, 0x20, vt);
    set(e, renderer + 0x884, target_group);
    set(e, renderer + 0x888, target_group);
    (renderer, device, state)
}

/// Initializes a working 4-bucket `NiTPointerMap` in place at `map_addr`.
pub(super) fn init_pointer_map(e: &mut Engine, map_addr: u32) {
    e.register(MAP_HASH_FN, |_, a| ret(a[1] & 3));
    e.register(MAP_EQ_FN, |_, a| ret(u32::from(a[1] == a[2])));
    e.register(MAP_SET_FN, |e, a| {
        e.mem.set_u32(a[1] + 4, a[2]);
        e.mem.set_u32(a[1] + 8, a[3]);
        ret(0)
    });
    e.register(MAP_CLEAR_FN, |e, a| {
        e.mem.set_u32(a[1] + 4, 0);
        e.mem.set_u32(a[1] + 8, 0);
        ret(0)
    });
    e.register(MAP_NEW_FN, |e, _| ret(e.mem.alloc(0xc)));
    e.register(MAP_DEL_FN, |e, a| {
        let freed = e.mem.u32(RETS + 0x710).wrapping_add(1);
        e.mem.set_u32(RETS + 0x710, freed);
        e.mem.set_u32(RETS + 0x714, a[1]);
        ret(0)
    });
    let vt = vtable(
        e,
        &[
            (0x04, MAP_HASH_FN),
            (0x08, MAP_EQ_FN),
            (0x0c, MAP_SET_FN),
            (0x10, MAP_CLEAR_FN),
            (0x14, MAP_NEW_FN),
            (0x18, MAP_DEL_FN),
        ],
    );
    let buckets = e.mem.alloc(0x10);
    set(e, map_addr, vt);
    set(e, map_addr + 4, 4);
    set(e, map_addr + 8, buckets);
    set(e, map_addr + 0xc, 0);
}

/// Writes a NUL-terminated ASCII string into guest memory at `addr`.
pub(super) fn write_cstr(e: &mut Engine, addr: u32, text: &[u8]) {
    e.mem.write(addr, text);
    e.mem.set_u8(addr + u32::try_from(text.len()).unwrap(), 0);
}

#[test]
fn dx9_property_rtti_and_type() {
    Diff::new(entry!(
        0x00a5_f200,
        dx9::vertex_color_property_rtti(Ptr) -> u32
    ))
    .dx9_common()
    .setup(|e, _| {
        init_dx9_env(e);
        vec![0x1000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_f4f0,
        dx9::z_buffer_property_rtti(Ptr) -> u32
    ))
    .dx9_common()
    .setup(|e, _| {
        init_dx9_env(e);
        vec![0x1000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_f500,
        dx9::z_buffer_property_type(Ptr) -> u32
    ))
    .dx9_common()
    .setup(|e, _| {
        init_dx9_env(e);
        vec![0x1000]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_pixel_format_not_equal() {
    Diff::new(entry!(
        0x00a7_65c0,
        dx9::pixel_format_not_equal(Ptr, Ptr) -> bool
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .setup(|e, c| {
        init_dx9_env(e);
        let a = e.mem.alloc(0x44);
        let b = e.mem.alloc(0x44);
        for i in 0..0x44u32 {
            let v = (i as u8).wrapping_add(0x11);
            e.mem.set_u8(a + i, v);
            e.mem.set_u8(b + i, v);
        }
        match c.word(0) {
            0 => {}
            1 => e.mem.set_u32(b + 4, 0xdead_beef),
            2 => e.mem.set_u8(b, 0xff),
            3 => e.mem.set_u32(b + 8, 0x1234_5678),
            4 => e.mem.set_u8(b + 1, 0xee),
            5 => {
                e.mem.set_u32(a + 0xc, 2);
                e.mem.set_u32(b + 0xc, 3);
            }
            6 => {
                e.mem.set_u32(a + 0xc, u32::MAX);
                e.mem.set_u32(b + 0xc, 3);
            }
            7 => {
                e.mem.set_u32(a + 0xc, 2);
                e.mem.set_u32(b + 0xc, u32::MAX);
            }
            8 => e.mem.set_u32(b + 0x14 + 0xc * 3, 0x9999),
            9 => e.mem.set_u32(b + 0x14 + 0xc * 2 + 4, 0x8888),
            10 => e.mem.set_u8(b + 0x14 + 0xc + 8, 0x77),
            _ => e.mem.set_u8(b + 0x14 + 9, 0x66),
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_vertex_color_property_delete() {
    Diff::new(entry!(
        0x00a9_50f0,
        dx9::vertex_color_property_delete(Ptr, u32) -> Ptr
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_dx9_env(e);
        install_heap(e, true);
        install_sync(e);
        let prop = e.mem.alloc(0x1c);
        vec![prop, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_get_d3d_from_ni() {
    Diff::new(entry!(0x00b7_99a0, dx9::get_d3d_from_ni(u32, Ptr)))
        .dx9_common()
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[
            0x3f80_0000,
            0x4000_0000,
            0x3f00_0000,
            0x7f80_0001,
        ])])
        .setup(|e, c| {
            init_dx9_env(e);
            map_dx9_pages(e);
            for i in 0..3u32 {
                set(
                    e,
                    0x011f_474c + 4 * i,
                    [0x3f00_0000, 0x4000_0000, 0xbf80_0000][i as usize],
                );
            }
            let dst = e.mem.alloc(0x40);
            let src = e.mem.alloc(0x34);
            for i in 0..9u32 {
                set(
                    e,
                    src + 4 * i,
                    if i % 4 == 0 { 0x3f80_0000 } else { 0x3f00_0000 },
                );
            }
            for i in 0..3u32 {
                set(e, src + 0x24 + 4 * i, 0x4080_0000);
            }
            set(e, src + 0x30, c.word(0));
            vec![dst, src]
        })
        .run()
        .assert_same();
}

#[test]
fn dx9_load_direct3d_library() {
    Diff::new(entry!(
        0x00e6_9410,
        dx9::load_direct3d_library() -> bool
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_dx9_env(e);
        map_dx9_pages(e);
        let mode = c.word(0);
        if mode == 0 {
            set(e, 0x0126_f0dc, 0x5555_0000);
        }
        e.register_double(0x00fd_f0b0, move |_, _| {
            ret(if mode == 1 { 0 } else { 0x7700_0000 })
        });
        e.register_double(0x00fd_f0ac, move |_, a| {
            if a[1] == 0x010e_d50c {
                ret(if mode == 3 { 0x7700_1111 } else { 0 })
            } else {
                ret(if mode == 2 { 0 } else { 0x7700_2222 })
            }
        });
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_create_direct3d9() {
    Diff::new(entry!(
        0x00e6_9460,
        dx9::create_direct3d9(u8) -> i32
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
    .setup(|e, c| {
        init_dx9_env(e);
        map_dx9_pages(e);
        let mode = c.word(0);
        match mode {
            0 => set(e, 0x0126_f0d8, 0x1111_0000),
            1 => {
                e.register(0x00fd_f0b0, |_, _| ret(0));
            }
            2..=5 => {
                set(e, 0x0126_f0dc, D3D_CREATE9_FN);
                if mode >= 3 {
                    set(e, 0x0126_f0e0, D3D_CREATE9_EX_FN);
                }
                e.register_double(D3D_CREATE9_EX_FN, move |e, a| {
                    e.mem.set_u32(a[1], if mode == 4 { 0x2222_0000 } else { 0 });
                    ret(0)
                });
                e.register_double(D3D_CREATE9_FN, move |_, _| {
                    ret(if mode == 5 { 0 } else { 0x3333_0000 })
                });
            }
            _ => {}
        }
        vec![c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_select_device_type_and_behavior() {
    Diff::new(entry!(
        0x00e6_9510,
        dx9::select_device_type_and_behavior(u32, Ptr, Ptr) -> u8
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 99])])
    .setup(|e, c| {
        init_dx9_env(e);
        let dev_type = e.mem.alloc(4);
        let behavior = e.mem.alloc(4);
        set(e, dev_type, 0x99);
        set(e, behavior, 0x1234_56ff);
        vec![c.word(0), dev_type, behavior]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_small_getters_and_forwarders() {
    Diff::new(entry!(
        0x00e6_95c0,
        dx9::find_closest_pixel_format(Ptr<_>, u32) -> u32
    ))
    .dx9_common()
    .setup(|e, _| {
        let (r, _, _) = make_renderer(e, &[]);
        let request = e.mem.alloc(12);
        set(e, request, 7);
        vec![r, request]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e6_95e0, dx9::max_vertex_count(Ptr<_>) -> u32))
        .dx9_common()
        .setup(|e, _| {
            let (r, _, _) = make_renderer(e, &[]);
            set(e, r + 0x8a0, 0x1234);
            vec![r]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e6_95f0, dx9::flag_8a4(Ptr<_>) -> u8))
        .dx9_common()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let (r, _, _) = make_renderer(e, &[]);
            e.mem.set_u8(r + 0x8a4, c.word(0) as u8);
            vec![r]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e6_9600,
        dx9::default_render_target_group(Ptr<_>) -> u32
    ))
    .dx9_common()
    .setup(|e, _| {
        let (r, _, _) = make_renderer(e, &[]);
        vec![r]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_9610,
        dx9::default_target_back_buffer_count(Ptr<_>) -> u32
    ))
    .dx9_common()
    .setup(|e, _| {
        let (r, _, _) = make_renderer(e, &[]);
        set(e, RETS + 0xb4, 3);
        vec![r]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_9620,
        dx9::default_target_buffer(Ptr<_>) -> u32
    ))
    .dx9_common()
    .setup(|e, _| {
        let (r, _, _) = make_renderer(e, &[]);
        set(e, RETS + 0xb0, 0x7777);
        vec![r]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_9640,
        dx9::create_texture_from_manager(Ptr<_>, u32, u32, u32) -> u32
    ))
    .dx9_common()
    .setup(|e, _| {
        let (r, _, _) = make_renderer(e, &[]);
        set(e, RETS + 0x10, 0x8888);
        vec![r, 1, 2, 3]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_9650,
        dx9::purge_texture_data(Ptr<_>, u32) -> bool
    ))
    .dx9_common()
    .setup(|e, _| {
        let (r, _, _) = make_renderer(e, &[]);
        vec![r, 0x55]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e6_9660, dx9::end_frame(Ptr<_>) -> bool))
        .dx9_common()
        .inputs(&[Input::Flag, Input::Of(&[0, 0x8000_4005])])
        .setup(|e, c| {
            let (r, _, _) = make_renderer(e, &[]);
            e.mem.set_u8(r + 0x6fc, c.word(0) as u8);
            set(e, RETS + 0xa8, c.word(1));
            vec![r]
        })
        .run()
        .assert_same();
}

#[test]
fn dx9_draw_indexed_and_batches() {
    Diff::new(entry!(
        0x00e6_98a0,
        dx9::draw_indexed_triangles(Ptr<_>, u32, u32, u32, u32) -> u32
    ))
    .dx9_common()
    .setup(|e, _| {
        let (r, _, _) = make_renderer(e, &[]);
        set(e, RETS + 0x148, 0x44);
        vec![r, 10, 20, 30, 40]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_98d0,
        dx9::draw_indexed_strips(Ptr<_>, u32, u32, u32, u32) -> u32
    ))
    .dx9_common()
    .setup(|e, _| {
        let (r, _, _) = make_renderer(e, &[]);
        set(e, RETS + 0x148, 0x55);
        vec![r, 11, 21, 31, 41]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e6_9900, dx9::set_batch_words(Ptr<_>, u32, u32)))
        .dx9_common()
        .setup(|e, _| {
            let (r, _, _) = make_renderer(e, &[]);
            vec![r, 0xaaaa, 0xbbbb]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e6_9920, dx9::release_batched_nodes(Ptr<_>)))
        .dx9_common()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            let (r, _, _) = make_renderer(e, &[]);
            let mut head = 0u32;
            let mut tail = 0u32;
            for _ in 0..c.word(0) {
                let node = e.mem.alloc(0x10);
                set(e, node + 0xc, head);
                if tail == 0 {
                    tail = node;
                }
                head = node;
            }
            set(e, r + 0x620, head);
            set(e, r + 0x624, tail);
            set(e, 0x0126_f0ec, 0x9999_0000);
            vec![r]
        })
        .run()
        .assert_same();
}

#[test]
fn dx9_render_state_and_shader_purges() {
    Diff::new(entry!(
        0x00e6_9960,
        dx9::set_render_state_mode(Ptr<_>, u32) -> u32
    ))
    .dx9_common()
    .setup(|e, _| {
        let (r, _, _) = make_renderer(e, &[]);
        set(e, RETS + 0x54, 0x77);
        vec![r, 9]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_9970,
        dx9::purge_vertex_shader(Ptr<_>, u32) -> u32
    ))
    .dx9_common()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        let vt = vtable(e, &[]);
        let shader_obj = obj(e, 0x20, vt);
        let d3d = if c.word(0) != 0 { obj(e, 0x10, vt) } else { 0 };
        set(e, RETS + 0x84, d3d);
        set(e, RETS + 0x88, 0x123);
        vec![r, shader_obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_99c0,
        dx9::purge_pixel_shader(Ptr<_>, u32) -> u32
    ))
    .dx9_common()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        let vt = vtable(e, &[]);
        let shader_obj = obj(e, 0x20, vt);
        let d3d = if c.word(0) != 0 { obj(e, 0x10, vt) } else { 0 };
        set(e, RETS + 0x7c, d3d);
        set(e, RETS + 0x80, 0x456);
        vec![r, shader_obj]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_group_device_prop_system_desc_and_strings() {
    Diff::new(entry!(
        0x00e6_9a00,
        dx9::create_geometry_group(Ptr<_>, u32) -> u32
    ))
    .dx9_common()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        install_heap(e, c.word(0) != 0);
        let entry = e.mem.alloc(0x14);
        set(e, entry + 4, 0x33);
        vec![r, entry]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_9a20,
        dx9::set_device_property(Ptr<_>, u32, u32, u32) -> bool
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 0x2000]), Input::Flag])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        let ok = c.word(1);
        e.register_double(0x00e7_d9d0, move |e, a| {
            let v = e.mem.u32(a[1]);
            e.mem
                .set_u32(RETS + 0x730, v.wrapping_add(a[2]).wrapping_add(a[3]));
            ret(ok)
        });
        vec![r, c.word(0), 2, 3]
    })
    .goes_by_address(&[0x00e7_d9d0])
    .run()
    .assert_same();

    Diff::new(entry!(0x00e6_9a60, dx9::get_system_desc() -> u32))
        .dx9_common()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            init_dx9_env(e);
            map_dx9_pages(e);
            let mode = c.word(0);
            install_heap(e, mode == 4);
            let vt = vtable(e, &[]);
            let d3d = obj(e, 0x10, vt);
            match mode {
                0 => set(e, 0x0126_f0e8, 0x6666_0000),
                1 => {
                    e.register(0x00fd_f0b0, |_, _| ret(0));
                }
                2..=4 => {
                    set(e, 0x0126_f0dc, D3D_CREATE9_FN);
                    e.register_double(D3D_CREATE9_FN, move |_, _| {
                        ret(if mode == 2 { 0 } else { d3d })
                    });
                }
                _ => {}
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e6_9ad0,
        dx9::set_last_error_string(Ptr) -> u32
    ))
    .dx9_common()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        init_dx9_env(e);
        map_dx9_pages(e);
        write_cstr(e, 0x011f_4648, b"stale");
        let text = if c.word(0) != 0 {
            let p = e.mem.alloc(0x20);
            write_cstr(e, p, b"device lost");
            p
        } else {
            0
        };
        vec![text]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_rtti_stream_chip_and_vertex_pack() {
    Diff::new(entry!(
        0x00e6_9b00,
        dx9::cast_by_rtti(Ptr, u32) -> u32
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        init_dx9_env(e);
        let root = e.mem.alloc(8);
        let mid = e.mem.alloc(8);
        let leaf = e.mem.alloc(8);
        set(e, leaf + 4, mid);
        set(e, mid + 4, root);
        set(e, root + 4, 0);
        let vt = vtable(e, &[]);
        let object = obj(e, 0x10, vt);
        set(e, RETS + 0x0c, leaf);
        let wanted = match c.word(0) {
            0 => leaf,
            1 => root,
            _ => 0x0bad_c0de,
        };
        vec![object, wanted]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_9b40,
        dx9::stream_chip_at(Ptr, u32) -> u32
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2, 5])])
    .setup(|e, c| {
        init_dx9_env(e);
        let data = e.mem.alloc(0x30);
        let arr = e.mem.alloc(8);
        set(e, arr, 0x1001);
        set(e, arr + 4, 0x2002);
        set(e, data + 0x20, 2);
        set(e, data + 0x28, arr);
        vec![data, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_9b60,
        dx9::write_packed_vertex(Ptr, Ptr, Ptr, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .dx9_common()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0x0000_0000,
        0x8000_0000,
        0x3f80_0000,
        0xbf80_0000,
        0x7f80_0001,
        0x7fc0_0000,
    ])])
    .setup(|e, c| {
        init_dx9_env(e);
        let out = e.mem.alloc(0x30);
        let pos = e.mem.alloc(0xc);
        let norm = e.mem.alloc(0xc);
        for i in 0..3u32 {
            set(
                e,
                pos + 4 * i,
                [0x3f80_0000, 0x7f80_0001, 0x4040_0000][i as usize],
            );
            set(
                e,
                norm + 4 * i,
                [0x0000_0000, 0x3f00_0000, 0xbf80_0000][i as usize],
            );
        }
        vec![
            0,
            out,
            pos,
            norm,
            0xff11_2233,
            0x7f80_0002,
            0x3e80_0000,
            c.word(0),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_behavior_and_format_tables() {
    Diff::new(entry!(
        0x00e6_9c00,
        dx9::format_behavior_flags(Ptr<_>) -> u32
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 0x10, 0xf4, 0x24])])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        write_cstr(e, 0x010e_d5e4, b" PURE");
        write_cstr(e, 0x010e_d5e0, b" MT");
        write_cstr(e, 0x010e_d5d8, b" HWVP");
        write_cstr(e, 0x010e_d5d0, b" MIXVP");
        write_cstr(e, 0x010e_d5c8, b" SWVP");
        set(e, r + 0x5cc, c.word(0));
        vec![r]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_9c90,
        dx9::framebuffer_index_to_d3d_format(u32) -> u32
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])
    .setup(|e, c| {
        init_dx9_env(e);
        vec![c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_9d00,
        dx9::d3d_format_to_framebuffer_index(u32) -> u32
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[
        0, 0x13, 0x14, 0x17, 0x1e, 0x1f, 0x24, 0x6f, 0x70, 0x71, 0x74, 0x75,
    ])])
    .setup(|e, c| {
        init_dx9_env(e);
        vec![c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_9e50,
        dx9::presentation_interval_flag(u32) -> u32
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        init_dx9_env(e);
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_make_row_major_matrix_and_init_fields() {
    Diff::new(entry!(
        0x00e6_b8f0,
        dx9::make_row_major_matrix(Ptr, Ptr, Ptr, f32)
    ))
    .dx9_common()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0x3f80_0000,
        0x3e99_999a,
        0xbf33_3333,
        0x7f80_0001,
    ])])
    .setup(|e, c| {
        init_dx9_env(e);
        map_dx9_pages(e);
        let out = e.mem.alloc(0x40);
        let rot = e.mem.alloc(0x24);
        let tr = e.mem.alloc(0xc);
        for i in 0..9u32 {
            set(
                e,
                rot + 4 * i,
                if i == 8 {
                    0x3e33_3333
                } else {
                    0x3f19_999a + i * 0x0001_0001
                },
            );
        }
        for i in 0..3u32 {
            set(e, tr + 4 * i, 0x4123_4567 + i * 0x0010_0000);
            set(e, 0x011f_474c + 4 * i, 0x4011_1111 + i * 0x0005_0000);
        }
        vec![out, rot, tr, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e6_b990, dx9::init_default_fields(Ptr<_>)))
        .dx9_common()
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let (r, _, _) = make_renderer(e, &[]);
            for i in 0..6u32 {
                set(e, 0x011a_946c + 4 * i, 0x3f00_0000 + i);
            }
            set(e, 0x0101_e2bc, 0x7f80_0001);
            set(e, 0x0101_6410, 0x447a_0000);
            let vt = vtable(e, &[]);
            if c.word(0) != 0 {
                let held0 = obj(e, 0x10, vt);
                set(e, held0 + 4, 1);
                let held2 = obj(e, 0x10, vt);
                set(e, held2 + 4, 2);
                set(e, r + 0x870, held0);
                set(e, r + 0x878, held2);
            }
            vec![r]
        })
        .run()
        .assert_same();
}

#[test]
fn dx9_create_gpu_program_caches() {
    Diff::new(entry!(
        0x00e6_bdc0,
        dx9::create_gpu_program_caches(Ptr<_>, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .dx9_common()
    .goes_by_address(&[0x00a2_e750, 0x0048_af90])
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        install_heap(e, c.word(0) != 0);
        let cwd_lock = e.mem.alloc(0x18);
        set(e, 0x011c_28a8 + 7 * 8, cwd_lock);
        e.map(0x0101_3000, 0x1000);
        e.mem.set_cstr(0x0101_3444, b"\\");
        e.map(0x010a_2000, 0x1000);
        e.mem.set_cstr(0x010a_2564, b"\\\\");
        e.register(0x00fd_f0c0, |e, a| {
            e.mem.set_cstr(a[1], b"C:\\game");
            ret(7)
        });
        e.register(0x00fd_f194, |e, a| {
            e.mem.set_cstr(a[2], b"C:\\game");
            e.mem.set_u32(a[3], a[2] + 3);
            ret(7)
        });
        e.map(0x010f_0000, 0x1000);
        e.map(0x010a_9000, 0x1000);
        e.map(0x011a_c000, 0x1000);
        set(e, 0x011a_c230, 0x00ff_6600);
        set(e, 0x011a_c224, 0x00ff_6604);
        e.register(0x00ff_6600, |_, _| ret(1));
        e.register(0x00ff_6604, |_, _| ret(0));
        for (addr, profile) in [
            (0x010a_93ec, b"vs_1_1"),
            (0x010a_93e4, b"vs_2_0"),
            (0x010f_0078, b"vs_2_a"),
            (0x010a_93dc, b"vs_3_0"),
            (0x010f_0070, b"ps_1_1"),
            (0x010f_0068, b"ps_1_2"),
            (0x010a_93d4, b"ps_1_3"),
            (0x010f_0060, b"ps_1_4"),
            (0x010a_93cc, b"ps_2_0"),
            (0x010a_93c4, b"ps_2_a"),
            (0x010a_93bc, b"ps_2_b"),
            (0x010a_93b4, b"ps_3_0"),
        ] {
            e.mem.set_cstr(addr, profile);
        }
        e.mem.set_cstr(0x010f_0080, b"%s_%s_%s.cache");
        set(e, 0x010f_0094 + 0x80, VT_FN + 0x80);
        let empty = e.mem.alloc(0x10) + 8;
        set(e, 0x0109_b220, empty);
        let str_handle = e.mem.alloc(0x10) + 8;
        set(e, str_handle - 8, 3);
        let has_profile = c.word(1) != 0;
        e.register_double(0x00fd_f3f0, move |_, _| {
            ret(if has_profile { 0x010a_93dc } else { 0 })
        });
        e.register_double(0x00fd_f3f4, move |_, _| {
            ret(if has_profile { 0x010a_93b4 } else { 0 })
        });
        e.register_double(0x00a5_b690, move |_, _| ret(str_handle));

        e.mem.set_u8(0x011f_5d30, c.word(2) as u8);
        let vt = vtable(e, &[]);
        let group = obj(e, 0x8e8, vt);
        let path = e.mem.alloc(16);
        e.mem.set_cstr(path, b"shader");
        e.mem.set_cstr(0x010f_005c, b"DX9");
        set(e, group + 8, path);
        set(e, RETS + 0x60, 0x7777);
        vec![r, group, 1, 2, 3, 4, if c.word(2) != 0 { 0 } else { path }]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_build_present_parameters() {
    Diff::new(entry!(
        0x00e6_bf50,
        dx9::build_present_parameters(
            Ptr<_>,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            Ptr,
        ) -> u8
    ))
    .dx9_common()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 4]),
    ])
    .setup(|e, c| {
        let mode = c.word(0);
        let ms_fail = mode == 6;
        let (r, _, _) = make_renderer(e, &[]);
        let d3d_vt = vtable(e, &[(0x2c, CHECK_MS_FN)]);
        let d3d = obj(e, 0x10, d3d_vt);
        set(e, 0x0126_f0d8, d3d);
        e.register_double(CHECK_MS_FN, move |e, a| {
            e.mem.set_u32(a[6], 2);
            ret(if ms_fail { 0x8876_086c } else { 0 })
        });
        for (addr, s) in [
            (0x010e_d800u32, &b"no fb"[..]),
            (0x010e_d778, &b"no depth"[..]),
            (0x010e_d69c, &b"no fs"[..]),
        ] {
            write_cstr(e, addr, s);
        }
        let dev_desc = e.mem.alloc(0x140);
        set(e, dev_desc + 0x18, 0x0000_0002);
        if mode != 1 {
            let n1 = e.mem.alloc(0x10);
            let d1 = e.mem.alloc(0x18);
            init_pointer_map(e, d1 + 8);
            set(e, d1, 0x15);
            e.mem.set_u8(d1 + 4, 1);
            e.mem.set_u8(d1 + 5, 1);
            let n2 = e.mem.alloc(0x10);
            let d2 = e.mem.alloc(0x18);
            init_pointer_map(e, d2 + 8);
            set(e, d2, 0x17);
            e.mem.set_u8(d2 + 4, 1);
            e.mem.set_u8(d2 + 5, 1);
            set(e, n1, n2);
            set(e, n1 + 8, d1);
            set(e, n2, 0);
            set(e, n2 + 8, d2);
            set(e, dev_desc + 0x134, n1);
        }
        set(e, r + 0x5dc, dev_desc);
        let adapter_desc = e.mem.alloc(0x460);
        if mode != 4 {
            let entries = e.mem.alloc(8);
            let m0 = e.mem.alloc(0x14);
            set(e, m0, 1280);
            set(e, m0 + 4, 720);
            set(e, m0 + 0xc, 0x17);
            let m1 = e.mem.alloc(0x14);
            set(e, m1, 1280);
            set(e, m1 + 4, 720);
            set(e, m1 + 0xc, 0x16);
            set(e, entries, m0);
            set(e, entries + 4, m1);
            set(e, adapter_desc + 0x454, entries);
            e.mem.set_u16(adapter_desc + 0x45a, 2);
        }
        set(e, r + 0x5d8, adapter_desc);
        set(e, r + 0x5c4, 0);
        set(e, r + 0x5c8, 1);

        e.register_double(0x00b6_c200, move |_, a| ret(if a[0] == 2 { 1 } else { 0 }));

        let present = e.mem.alloc(0x38);
        let flags = match mode {
            3..=5 => 0x0000_0014, // fullscreen + 16-bit
            7 => 0x0000_0009,     // windowed + stencil + no auto depth
            _ => 0x0000_0000,
        };
        let fb = if mode == 0 || mode == 7 { 2 } else { 0 };
        let depth = if mode == 0 || mode == 7 { 0x4b } else { 0 };
        let ms_mode = c.word(1);
        let back_bufs = c.word(2);
        let interval = if mode == 3 { 1 } else { 2 };
        vec![
            r, 0x1234, 1280, 720, flags, ms_mode, fb, depth, back_bufs, 2, 60, interval, present,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_query_device_caps() {
    Diff::new(entry!(
        0x00e6_c240,
        dx9::query_device_caps(Ptr<_>, u32) -> u8
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        let mode = c.word(0);
        let (r, _, _) = make_renderer(e, &[(0x1c, GET_CAPS_FN)]);
        write_cstr(e, 0x010e_d924, b"no caps");
        write_cstr(e, 0x010e_d898, b"no multitex");
        e.register_double(GET_CAPS_FN, move |e, a| {
            if mode == 0 {
                return ret(0x8876_086c);
            }
            let caps = a[1];
            e.mem.set_u32(caps + 0x94, if mode == 1 { 1 } else { 8 }); // +0x320 stages
            e.mem.set_u32(caps + 0x98, 8); // +0x324 textures
            e.mem.set_u32(
                caps + 0x3c,
                match mode {
                    2 => 0,           // bit 1 clear -> rend_flags = 8
                    3 => 0x0001_0502, // bit 1 set, 0x100 set, 0x400 set, bit 16 set
                    _ => 0x0000_0002,
                },
            ); // +0x2c8 texture_caps
            e.mem.set_u32(caps + 0xa8, if mode == 4 { 2 } else { 8 }); // +0x334 streams
            e.mem.set_u32(caps + 0x20, 0x000c_0000); // +0x2ac raster
            e.mem.set_u32(caps + 0x0c, 0x2000_0000); // +0x298 primitive
            e.mem.set_u32(caps + 0x40, 0x0400_0400); // +0x2cc vertex_caps bits 10 & 26
            e.mem.set_u32(caps + 0xbc, 0xfffe_0300); // +0x348 vs version
            e.mem.set_u32(caps + 0xc4, 0x100); // +0x350 pixel limit
            e.mem.set_u32(
                caps + 0xcc,
                if mode == 5 { 0xffff_0104 } else { 0xffff_0300 },
            ); // +0x358 ps version
            e.mem.set_u32(caps + 0xf0, 0x000f_ffff); // +0x37c max vertex
            ret(0)
        });
        if mode == 4 {
            e.mem.set_u8(r + 0x5d4, 1);
            e.mem.set_u8(r + 0x5d5, 0);
        }
        vec![r, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_create_default_pixel_data() {
    Diff::new(entry!(
        0x00e6_c550,
        dx9::create_default_pixel_data(Ptr<_>) -> u8
    ))
    .goes_by_address(&[0x00a6_22d0])
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        install_heap(e, true);
        e.register(0x00a6_22d0, |e, a| {
            e.mem.set_u32(a[0] + 0x10, 0x15);
            ret(0)
        });
        let fmt0 = e.mem.alloc(0x44);
        e.mem.set_u8(fmt0 + 1, 32); // 32 bpp -> 4 bytes/pixel
        let fmt2 = e.mem.alloc(0x44);
        e.mem.set_u8(fmt2 + 1, 16);
        let vt = vtable(e, &[]);
        match c.word(0) {
            0 => {}
            1 => {
                // block 0 has format at entry 5, block 2 has format at entry 0, block 0 holds old pixel data
                set(e, r + 0x700 + 4 * 5, fmt0);
                set(e, r + 0x700 + 4 * (2 * 0x16), fmt2);
                let old = obj(e, 0x10, vt);
                set(e, old + 4, 1);
                set(e, r + 0x870, old);
            }
            _ => {
                // only block 1 has a format -> block 0 missing -> returns 0
                set(e, r + 0x700 + 4 * (0x16 + 1), fmt0);
            }
        }
        vec![r]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_build_driver_description_and_global_word() {
    Diff::new(entry!(
        0x00e6_c690,
        dx9::build_driver_description(Ptr<_>) -> u32
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        let mode = c.word(0);
        let d3d_vt = vtable(e, &[(0x14, GET_ADAPTER_ID_FN)]);
        let d3d = obj(e, 0x10, d3d_vt);
        set(e, 0x0126_f0d8, d3d);
        e.register_double(GET_ADAPTER_ID_FN, move |e, a| {
            if mode == 0 {
                return ret(0x8000_4005);
            }
            write_cstr(e, a[3] + 0x200, b"GPU");
            ret(0)
        });
        write_cstr(e, 0x010e_d5d8, b" HWVP");
        set(e, r + 0x5c8, mode);
        set(e, r + 0x5cc, 0x40);
        vec![r]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_c760,
        dx9::set_global_renderer_word(Ptr<_>, u32) -> bool
    ))
    .dx9_common()
    .setup(|e, _| {
        let (r, _, _) = make_renderer(e, &[]);
        vec![r, 0xabcd_ef01]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_c770,
        dx9::global_renderer_word(Ptr<_>) -> u32
    ))
    .dx9_common()
    .setup(|e, _| {
        let (r, _, _) = make_renderer(e, &[]);
        set(e, 0x0126_efc0, 0x1357_9bdf);
        vec![r]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_set_screen_space_camera_data() {
    Diff::new(entry!(
        0x00e6_cf40,
        dx9::set_screen_space_camera_data(Ptr<_>, Ptr)
    ))
    .dx9_common()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        e.mem.set_u8(r + 0x6fc, c.word(0) as u8);
        set(e, 0x0109_9378, 0x4f80_0000); // 2^32 as f32
        set(e, 0x0101_2054, 0xbf80_0000); // -1.0
        set(e, 0x0102_295c, 0xbf00_0000); // -0.5
        set(e, 0x0101_6248, 0x3f00_0000); // 0.5
        set(e, 0x010e_d968, 0x461c_3c00); // 9999.0
        set(e, 0x0101_62c0, 0x4000_0000); // 2.0
        e.mem.set_u64(0x0101_a6b0, (-1.0f64).to_bits());
        set(e, 0x010e_d964, 0x3a83_126f);
        set(e, 0x010e_d960, 0xba83_126f);
        set(e, 0x0102_2958, 0x461c_4000);
        let high_bit = c.word(2) != 0;
        set(e, RETS + 0x8c, if high_bit { 0x8000_0500 } else { 1280 });
        set(e, RETS + 0x90, if high_bit { 0x8000_02d0 } else { 720 });
        let port = if c.word(1) != 0 {
            let p = e.mem.alloc(0x10);
            set(e, p, 0x3e00_0000); // 0.125
            set(e, p + 4, 0x3f60_0000); // 0.875
            set(e, p + 8, 0x3f40_0000); // 0.75
            set(e, p + 0xc, 0x3e40_0000); // 0.1875
            p
        } else {
            0
        };
        vec![r, port]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_purge_geometry_free_bone_and_prepare_streams() {
    Diff::new(entry!(
        0x00e6_d710,
        dx9::purge_geometry_data(Ptr<_>, u32) -> u32
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        set(e, RETS + 0x18, 0x999);
        let obj_arg = match c.word(0) {
            0 => 0,
            1 => e.mem.alloc(0x20),
            _ => {
                let p = e.mem.alloc(0x20);
                set(e, p + 0x1c, 1);
                p
            }
        };
        vec![r, obj_arg]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e6_d740, dx9::free_skin_bone_buffer(Ptr, Ptr)))
        .dx9_common()
        .setup(|e, _| {
            let (r, _, _) = make_renderer(e, &[]);
            install_heap(e, true);
            let skin = e.mem.alloc(0x30);
            set(e, skin + 0x24, 0x100);
            set(e, skin + 0x28, 0x5555_0000);
            vec![r, skin]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e6_da60,
        dx9::prepare_geometry_streams(Ptr<_>, Ptr, Ptr, u32, u32) -> bool
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        let mode = c.word(0);
        let fail_stream = c.word(1) != 0;
        install_heap(e, true);
        set(e, 0x011b_f558, 1);
        e.mem.set_u8(r + 0x5d4, 1);
        let vt = vtable(e, &[]);
        let owner = obj(e, 0x10, vt);
        let data = e.mem.alloc(0x30);
        let slots = e.mem.alloc(0x10);
        let chips = e.mem.alloc(0x10);
        set(e, data + 8, owner);
        set(e, data + 0x20, 2);
        set(e, data + 0x24, slots);
        set(e, data + 0x28, chips);
        let object = e.mem.alloc(0x30);
        e.mem.set_u16(object + 0xc, 0x2001);
        set(e, object + 0x24, 0x10);
        set(e, object + 0x28, 0x20);
        let partition = if mode == 1 {
            let p = e.mem.alloc(0x24);
            e.mem.set_u16(p + 0x20, 5); // > 4 -> fails
            p
        } else {
            0
        };
        let source = if mode == 2 || mode == 3 {
            let s_vt = vtable(e, &[(0xb0, 0x00ff_e250)]);
            let s = obj(e, 0x10, s_vt);
            let decl = obj(e, 0x10, vt);
            e.register_double(0x00ff_e250, move |e, a| {
                e.mem.set_u32(a[1], decl);
                e.mem.set_u32(a[2], 2);
                ret(u32::from(mode == 2))
            });
            set(e, RETS + 0xa0, 0x44);
            set(e, RETS + 0xa8, 7);
            s
        } else {
            0
        };
        // `remake_chip` (`00e8bfa0`, draw family) calls `owner`'s vtable +0x18 (`SLOT_CREATE_CHIP`).
        let chip_vt = vtable(e, &[(0x18, 0x00ff_e254)]);
        set(e, owner, chip_vt);
        e.register_double(0x00ff_e254, move |_, a| {
            if fail_stream && a[2] == 1 {
                ret(0)
            } else {
                ret(0x9000 + a[2])
            }
        });
        vec![r, data, object, partition, source]
    })
    .run()
    .assert_same();
}

#[test]
fn dx9_texture_data_and_dynamic_lock_unlock() {
    fn texture_world(e: &mut Engine, allocate: bool) {
        init_dx9_env(e);
        super::d3d_shaders_core::setup_base(e);
        install_heap(e, allocate);
    }

    Diff::new(entry!(
        0x00e6_dc80,
        dx9::create_rendered_texture_data(Ptr<_>, Ptr, u32) -> bool
    ))
    .dx9_common()
    .goes_by_address(&[0x00e7_d250])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .expect_stops(|c| c.word(0) == 1)
    .setup(|e, c| {
        texture_world(e, c.word(0) != 1);
        let (r, tex) = super::d3d_index_buffers_and_textures::rendered_texture_rig(e, 1);
        init_pointer_map(e, r + 0x8cc);
        let mode = c.word(0);
        if mode == 0 {
            set(e, tex + 0x24, 0x4444);
        }
        vec![r, tex, 3]
    })
    .run()
    .assert_same();

    // 00e6dcc0: verified against executable — returns early without LeaveCriticalSection when +0x24 != 0.
    Diff::new(entry!(
        0x00e6_dcc0,
        dx9::create_source_cube_map_data(Ptr<_>, Ptr) -> bool
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        let tex = e.mem.alloc(0x30);
        let mode = c.word(0);
        if mode == 0 {
            set(e, tex + 0x24, 0x4444);
        }
        vec![r, tex]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_dd00,
        dx9::create_dynamic_texture_data(Ptr<_>, u32) -> bool
    ))
    .dx9_common()
    .goes_by_address(&[0x00e7_d390])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        texture_world(e, true);
        let (r, _, tex, _, cube) = super::d3d_index_buffers_and_textures::texture_objects(e, 0, 0);
        set(e, 0x010f_049c, VT_FN);
        set(e, 0x010f_049c + 0x9c, 0x00f8_7030);
        e.register_double(0x00f8_7030, move |_, _| ret(cube));
        let fail = c.word(0) == 1;
        e.register_double(0x00e7_d390, move |_, a| {
            ret(if fail && a[1] == 2 { 0 } else { 0x6000 + a[1] })
        });
        init_pointer_map(e, r + 0x8dc);
        let mode = c.word(0);
        if mode == 0 {
            set(e, tex + 0x24, 0x4444);
        }
        vec![r, tex]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_dd40,
        dx9::create_rendered_cube_map_data(Ptr<_>, u32) -> bool
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        texture_world(e, true);
        let (r, _, tex, _, _) = super::d3d_index_buffers_and_textures::texture_objects(e, 0, 0);
        set(e, 0x011f_4748, r);
        set(e, 0x010f_05ec, VT_FN);
        e.mem.set_u8(r + 0x6f5, 1);
        e.mem.set_u8(tex + 0x38, u8::from(c.word(0) == 2));
        init_pointer_map(e, r + 0x8ec);
        let vt = vtable(e, &[]);
        let mode = c.word(0);
        if mode <= 1 {
            let existing = obj(e, 0x10, vt);
            set(e, tex + 0x24, existing);
            set(e, RETS + 0xac, u32::from(mode == 0));
        }
        vec![r, tex]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_dd90,
        dx9::lock_dynamic_texture(Ptr<_>, u32, Ptr) -> u32
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Flag])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        let mode = c.word(0);
        let dynamic = c.word(1) != 0;
        e.mem.set_u8(r + 0x6f5, u8::from(dynamic));
        let pitch = e.mem.alloc(4);
        set(e, pitch, 0xdead);
        let tex_vt = vtable(e, &[(0xac, 0x00ff_e260)]);
        let tex = obj(e, 0x10, tex_vt);
        let surf_vt = vtable(e, &[(0x4c, LOCK_RECT_FN)]);
        let surface = obj(e, 0x10, surf_vt);
        let data_vt = vtable(e, &[]);
        let data = obj(e, 0x10, data_vt);
        e.register_double(0x00ff_e260, move |_, _| {
            ret(if mode == 1 { 0 } else { data })
        });
        set(e, RETS + 0xb8, u32::from(mode == 2));
        let surf_slot = if dynamic { 0x9c } else { 0xb4 };
        set(e, RETS + surf_slot, if mode == 3 { 0 } else { surface });
        e.register_double(LOCK_RECT_FN, move |e, a| {
            if mode == 4 {
                return ret(0x8876_086c);
            }
            e.mem.set_u32(a[2], 256);
            e.mem.set_u32(a[2] + 4, 0x7777_8888);
            ret(0)
        });
        vec![r, if mode == 0 { 0 } else { tex }, pitch]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_de70,
        dx9::unlock_dynamic_texture(Ptr<_>, u32) -> bool
    ))
    .dx9_common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]), Input::Flag])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        let mode = c.word(0);
        let dynamic = c.word(1) != 0;
        e.mem.set_u8(r + 0x6f5, u8::from(dynamic));
        let tex_vt = vtable(e, &[(0xac, 0x00ff_e264)]);
        let tex = obj(e, 0x10, tex_vt);
        let surf_vt = vtable(e, &[(0x50, UNLOCK_RECT_FN)]);
        let surface = obj(e, 0x10, surf_vt);
        let plain_vt = vtable(e, &[]);
        let target = obj(e, 0x10, plain_vt);
        let data = obj(e, 0x10, plain_vt);
        e.register_double(0x00ff_e264, move |_, _| {
            ret(if mode == 1 { 0 } else { data })
        });
        set(e, RETS + 0xb8, u32::from(mode != 2));
        if dynamic {
            set(e, RETS + 0x9c, if mode == 3 { 0 } else { surface });
        } else {
            set(e, RETS + 0xb4, if mode == 3 { 0 } else { surface });
            set(e, RETS + 0x9c, if mode == 5 { 0 } else { target });
        }
        e.register_double(UNLOCK_RECT_FN, move |_, _| {
            ret(if mode == 4 { 0x8876_086c } else { 0 })
        });
        set(e, RETS + 0x7c, if mode == 6 { 0x8876_086c } else { 0 });
        vec![r, if mode == 0 { 0 } else { tex }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_df60,
        dx9::remove_dynamic_texture_data(Ptr<_>, u32) -> bool
    ))
    .dx9_common()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        init_pointer_map(e, r + 0x8dc);
        let tex = e.mem.alloc(0x30);
        set(e, tex + 0x24, 0x5555);
        if c.word(0) != 0 {
            e.call(0x00b5_7ea0, &args![r + 0x8dc, tex, 0x5555u32]);
        }
        vec![r, tex]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_df80,
        dx9::remove_rendered_texture_data(Ptr<_>, Ptr) -> bool
    ))
    .dx9_common()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        init_pointer_map(e, r + 0x8cc);
        let tex = e.mem.alloc(0x30);
        set(e, tex + 0x24, 0x6666);
        if c.word(0) != 0 {
            e.call(0x00b5_7ea0, &args![r + 0x8cc, tex, 0x6666u32]);
        }
        vec![r, tex]
    })
    .run()
    .assert_same();
}
