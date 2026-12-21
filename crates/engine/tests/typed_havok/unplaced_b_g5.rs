//! Differential tests for the 18 Havok functions in `engine_typed::havok::unplaced_b_g5`.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::{self, unplaced_b_g5 as u};
use engine_typed::{crt, dispatch};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn map_page(e: &mut Engine, addr: u32) {
    let p = addr & !0xfff;
    if !e.mem.is_mapped(p) {
        e.map(p, 0x1000);
    }
}

fn make_obj_vt(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vt = e.mem.alloc(0x100);
    for &(off, addr) in slots {
        e.mem.set_u32(vt + off, addr);
    }
    let obj = e.mem.alloc(0x40);
    e.mem.set_u32(obj, vt);
    obj
}

fn write_vec4(e: &mut Engine, addr: u32, v: [f32; 4]) {
    for (i, x) in v.into_iter().enumerate() {
        e.mem.set_u32(addr + 4 * i as u32, x.to_bits());
    }
}

fn seed_havok_rdata(e: &mut Engine) {
    for page in [
        0x0101_1000u32,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0101_8000,
        0x0101_d000,
        0x0101_e000,
        0x0102_2000,
        0x0102_3000,
        0x0104_d000,
        0x0106_b000,
        0x010e_b000,
        0x010e_d000,
        0x0126_8000,
    ] {
        map_page(e, page);
    }
    e.mem.set_u32(0x0101_1d78, 0.0f32.to_bits());
    e.mem.set_u64(0x0101_2060, 0.0f64.to_bits());
    e.mem.set_u32(0x0101_6248, 0.5f32.to_bits());
    e.mem.set_u32(0x0101_7718, 3.0f32.to_bits());
    e.mem.set_u32(0x0101_df44, 0x3e4c_cccd);
    e.mem.set_u32(0x0101_81bc, 0x3d4c_cccd);
    e.mem.set_u32(0x0101_7870, 0x3e99_999a);
    e.mem.set_u32(0x0102_31a8, 0x3ecc_cccd);
    e.mem.set_u32(0x0101_e2bc, 0x3dcc_cccd);
    e.mem.set_u32(0x0104_da48, 0x7f7f_ffee);
    e.mem.set_u32(0x0104_da4c, 0x3400_0000);
    e.mem.set_u64(0x010e_b190, 0xbddb_7cdf_c28a_e400);
    e.mem.set_u64(0x0106_b9e8, 0x3fec_cccc_c000_0000);
    e.mem.set_u32(0x0102_295c, 0xbf00_0000);
    // Tetrahedron half-edge layout table (vertex offset, twin face offset, twin edge offset).
    const TETRA_TABLE: [(u32, u32, u32); 12] = [
        (0x00, 0xa0, 0x20),
        (0x80, 0xf0, 0x00),
        (0x40, 0x50, 0x00),
        (0x00, 0x00, 0x20),
        (0x40, 0xf0, 0x20),
        (0xc0, 0xa0, 0x00),
        (0x00, 0x50, 0x20),
        (0xc0, 0xf0, 0x10),
        (0x80, 0x00, 0x00),
        (0x40, 0x00, 0x10),
        (0x80, 0xa0, 0x10),
        (0xc0, 0x50, 0x10),
    ];
    for (i, &(v, f, ed)) in TETRA_TABLE.iter().enumerate() {
        let base = 0x010e_d0f0 + 12 * i as u32;
        e.mem.set_u32(base, v);
        e.mem.set_u32(base + 4, f);
        e.mem.set_u32(base + 8, ed);
    }
}

/// Installs a deterministic memory router (`00c85750`) with a stack area (`+0`), heap (`+0xc`),
/// and array allocator (`+0x10`).
fn install_memory_router(e: &mut Engine) -> (u32, u32) {
    if !e.mem.is_mapped(0x0126_8000) {
        e.map(0x0126_8000, 0x1000);
    }
    e.register(0x00ff_6000, |e, a| ret(e.mem.alloc(a[1].max(0x10)))); // heap/alloc blockAlloc (+4)
    e.register(0x00ff_6004, |_, _| ret(0)); // heap/alloc blockFree (+8)
    e.register(0x00ff_6008, |e, a| {
        // allocator bufAlloc (+0xc): takes ptr to byte count
        let n = e.mem.u32(a[1]).max(0x10);
        let p = e.mem.alloc(n);
        e.mem.set_u32(a[1], n);
        ret(p)
    });
    e.register(0x00ff_600c, |_, _| ret(0)); // allocator bufFree (+0x10)
                                            // Owned arrays grow through bufRealloc, preserving their old elements.
    e.register(0x00ff_6010, |e, a| {
        let bytes = e.mem.u32(a[3]);
        let mut old = vec![0; a[2].min(bytes) as usize];
        e.mem.read(a[1], &mut old);
        let block = e.mem.alloc(bytes);
        e.mem.write(block, &old);
        ret(block)
    });
    let heap = make_obj_vt(e, &[(4, 0x00ff_6000), (8, 0x00ff_6004)]);
    let alloc = make_obj_vt(
        e,
        &[
            (4, 0x00ff_6000),
            (8, 0x00ff_6004),
            (0xc, 0x00ff_6008),
            (0x10, 0x00ff_600c),
            (0x14, 0x00ff_6010),
        ],
    );
    let stack = e.mem.alloc(0x1000);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router, stack);
    e.mem.set_u32(router + 0xc, heap);
    e.mem.set_u32(router + 0x10, alloc);
    e.mem.set_u32(0x0126_8108, 7);
    e.register_double(0x00fd_f044, move |_, _| ret(router));
    (router, alloc)
}

fn seed_convex_shape_vertices(e: &mut Engine, shape: u32) {
    let verts = [
        [0.125f32, -0.375, 0.25],
        [1.75, 0.333_333_34, -0.125],
        [-0.625, 2.125, 0.875],
        [0.125, -0.375, 0.25], // degenerate duplicate
    ];
    let rotated = e.mem.alloc(0x30);
    for (lane, v) in verts.iter().enumerate() {
        for axis in 0..3u32 {
            e.mem
                .set_f32(rotated + 0x10 * axis + 4 * lane as u32, v[axis as usize]);
        }
    }
    e.mem.set_u32(shape + 0x40, rotated);
    e.mem.set_i32(shape + 0x44, 1);
    e.mem.set_i32(shape + 0x48, 1);
    e.mem.set_u32(shape + 0x4c, 4);
}

#[test]
fn unplaced_b_g5_mopp_compiler_and_settings() {
    // 00d54de0: init_mopp_settings & 00d54e40: copy_vector16
    Diff::new(entry!(0x00d5_4de0, u::init_mopp_settings(Ptr) -> Ptr))
        .family(&havok::HAVOK)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            seed_havok_rdata(e);
            if case.word(0) != 0 {
                // Vector lanes copy raw bits, while the scalar settings pass through x87.
                e.mem.set_u32(0x0101_81bc, 0x7f80_1234);
                e.mem.set_u32(0x0101_7870, 0xff80_4567);
            }
            let s = e.mem.alloc(0x30);
            e.mem.write(s, &[0x6b; 0x30]);
            vec![s]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00d5_4e40, u::copy_vector16(Ptr, Ptr)))
        .family(&havok::HAVOK)
        .control_words(ROUNDING_BY_THREAD)
        .setup(|e, _| {
            let dst = e.mem.alloc(0x20);
            e.mem.write(dst, &[0x6b; 0x20]);
            let src = e.mem.alloc(0x10);
            write_vec4(e, src, [1.375, -2.625, 0.333_333_34, 7.125]);
            vec![dst, src]
        })
        .run()
        .assert_same();
}

// The compiler (00dd4cb0) has a Diff of its own (typed_havok_mopp_compilation), so here a stand-in fills
// the memory it would. Everything else these two reach runs.
#[test]
fn unplaced_b_g5_mopp_builders_around_the_compiler() {
    // 00d54a40: compile_mopp_with_mediator (all settings flag combos + copy_to non-null/null)
    Diff::new(entry!(
        0x00d5_4a40,
        u::compile_mopp_with_mediator(Ptr, u32, Ptr, Ptr) -> u32
    ))
    .family_with_doubles(&havok::HAVOK)
    .family(&crt::CRT)
    .family(&dispatch::DISPATCH)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        seed_havok_rdata(e);
        install_memory_router(e);
        let mode = case.word(0);
        let svc = make_obj_vt(e, &[(0x10, 0x00ff_6020), (0x14, 0x00ff_6024)]);
        e.mem.set_u32(0x0126_8360, svc);
        e.register(0x00ff_6020, |_, _| ret(0));
        e.register(0x00ff_6024, |e, a| {
            e.mem.set_u32(a[1], 0x55aa_1234);
            ret(0)
        });
        // The mediator's primitive count, which the compiler's size comes from.
        e.register(0x00ff_6028, |_, _| ret(3));
        e.register_double(0x00dd_4cb0, |e, a| {
            let out_chunks = e.mem.u32(a[0] + 4);
            if out_chunks != 0 {
                let items = e.mem.alloc(16);
                e.mem.set_u32(items, 0x1111_2222);
                e.mem.set_u32(items + 4, 0x3333_4444);
                e.mem.set_u32(out_chunks + 4, items);
                e.mem.set_u32(out_chunks + 8, 1);
                e.mem.set_u32(out_chunks + 0xc, 0x8000_0001);
            }
            let code = e.mem.alloc(0x40);
            e.mem.write(code, &[0x6b; 0x40]);
            ret(code)
        });

        let settings = e.mem.alloc(0x30);
        write_vec4(e, settings, [0.125, 0.25, 0.375, 0.0]);
        e.mem.set_f32(settings + 0x10, 0.45);
        e.mem.set_f32(settings + 0x14, 0.15);
        e.mem.set_f32(settings + 0x18, 0.35);
        e.mem.set_u8(settings + 0x1c, u8::from(mode & 1 != 0));
        e.mem.set_u8(settings + 0x1d, u8::from(mode & 2 != 0));
        e.mem.set_u8(settings + 0x1e, u8::from(mode == 2));
        e.mem.set_u8(settings + 0x1f, u8::from(mode != 0));
        let med = make_obj_vt(e, &[(0x10, 0x00ff_6028)]);
        let copy_to = if mode >= 2 {
            let arr = e.mem.alloc(0x10);
            e.mem.set_u32(arr, 0);
            e.mem.set_u32(arr + 4, 0);
            e.mem.set_u32(arr + 8, 0x8000_0000);
            arr
        } else {
            0
        };
        vec![med, 0x1234, settings, copy_to]
    })
    .run()
    .assert_same();

    // 00d54cd0: build_mopp_code (cached=0/1 x settings+0x1e=0/1)
    Diff::new(entry!(
        0x00d5_4cd0,
        u::build_mopp_code(Ptr, Ptr, Ptr) -> u32
    ))
    .family_with_doubles(&havok::HAVOK)
    .family(&crt::CRT)
    .family(&dispatch::DISPATCH)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        seed_havok_rdata(e);
        install_memory_router(e);
        let svc = make_obj_vt(e, &[(0x10, 0x00ff_6020), (0x14, 0x00ff_6024)]);
        e.mem.set_u32(0x0126_8360, svc);
        e.register(0x00ff_6020, |_, _| ret(0));
        e.register(0x00ff_6024, |e, a| {
            e.mem.set_u32(a[1], 0x55aa_1234);
            ret(0)
        });
        // The shape's count, and the primitive count of each mediator (plain and cached), which the
        // compiler's size comes from.
        e.register(0x00ff_6028, |_, _| ret(3));
        e.register(0x00ff_602c, |_, _| ret(5));
        e.register(0x00ff_6030, |_, _| ret(7));
        map_page(e, 0x010d_7000);
        e.mem.set_u32(0x010d_7bb8 + 0x10, 0x00ff_602c);
        e.mem.set_u32(0x010d_7be4 + 0x10, 0x00ff_6030);
        e.register_double(0x00dd_4cb0, |e, _| {
            let code = e.mem.alloc(0x40);
            e.mem.write(code, &[0x6b; 0x40]);
            ret(code)
        });
        let shape = make_obj_vt(e, &[(4, 0x00ff_6028)]);
        let settings = e.mem.alloc(0x30);
        write_vec4(e, settings, [0.125, 0.25, 0.375, 0.0]);
        e.mem.set_f32(settings + 0x10, 0.45);
        e.mem.set_f32(settings + 0x14, 0.15);
        e.mem.set_f32(settings + 0x18, 0.35);
        e.mem.set_u8(settings + 0x1e, case.word(1) as u8);
        e.mem.set_u8(settings + 0x20, case.word(0) as u8);
        vec![shape, settings, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn unplaced_b_g5_convex_vertices_threads_and_forwarder() {
    // 00d59f40: reorder_convex_vertices (non-zero & zero normal faces, 3+ candidates, remaining append, all 5 x87 control words)
    Diff::new(entry!(0x00d5_9f40, u::reorder_convex_vertices(Ptr)))
        .family(&havok::HAVOK)
        .family(&crt::CRT)
        .family(&dispatch::DISPATCH)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            seed_havok_rdata(e);
            install_memory_router(e);
            let shape = e.mem.alloc(0x80);
            seed_convex_shape_vertices(e, shape);
            let verts = e.mem.alloc(0x60);
            write_vec4(e, verts, [0.371, -0.719, 0.588, 1.0]);
            write_vec4(e, verts + 0x10, [-0.812, 0.431, 0.394, 1.0]);
            write_vec4(e, verts + 0x20, [0.223, 0.911, -0.347, 1.0]);
            write_vec4(e, verts + 0x30, [0.517, -0.193, -0.834, 1.0]);
            e.mem.set_u32(shape + 0x54, verts);
            e.mem.set_i32(
                shape + 0x58,
                match case.word(0) {
                    2 => 0,
                    3 => 1,
                    _ => 4,
                },
            );
            e.mem.set_i32(shape + 0x5c, 6);

            let geom = e.mem.alloc(0x30);
            let sizes = e.mem.alloc(4);
            e.mem.set_u8(sizes, 3); // normal face
            e.mem.set_u8(sizes + 1, 2); // skipped (< 3)
            e.mem.set_u8(sizes + 2, 3); // second face (degenerate on case 1)
            let indices = e.mem.alloc(16);
            e.mem.set_u16(indices, 0);
            e.mem.set_u16(indices + 2, 1);
            e.mem.set_u16(indices + 4, 2);
            if case.word(0) == 0 {
                e.mem.set_u16(indices + 6, 2);
                e.mem.set_u16(indices + 8, 1);
                e.mem.set_u16(indices + 10, 0);
            } else {
                e.mem.set_u16(indices + 6, 0);
                e.mem.set_u16(indices + 8, 3);
                e.mem.set_u16(indices + 10, 0); // zero normal length2
            }
            e.mem.set_u32(geom + 8, indices);
            e.mem.set_u32(geom + 0x14, sizes);
            e.mem
                .set_i32(geom + 0x18, if case.word(0) == 4 { 0 } else { 3 });
            e.mem.set_u32(shape + 0x60, geom);
            vec![shape]
        })
        // The finite CI sqrt path computes the exponent check and root in place.
        .ignore_calls(&[0x00ed_2808, 0x00ec_605d])
        .run()
        .assert_same();

    // 00d5a360: assign_convex_vertices (fits capacity vs grow & free old, with & without geometry)
    Diff::new(entry!(0x00d5_a360, u::assign_convex_vertices(Ptr, Ptr)))
        .family(&havok::HAVOK)
        .family(&crt::CRT)
        .family(&dispatch::DISPATCH)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            seed_havok_rdata(e);
            install_memory_router(e);
            let shape = e.mem.alloc(0x80);
            seed_convex_shape_vertices(e, shape);
            let old = e.mem.alloc(0x40);
            e.mem.set_u32(shape + 0x54, old);
            e.mem.set_i32(shape + 0x58, 1);
            e.mem.set_i32(
                shape + 0x5c,
                match case.word(0) {
                    0 => 4,
                    3 => i32::MIN,
                    _ => 1,
                },
            );
            if case.word(0) == 2 {
                let geom = e.mem.alloc(0x30);
                let sizes = e.mem.alloc(4);
                e.mem.set_u8(sizes, 3);
                let indices = e.mem.alloc(8);
                e.mem.set_u16(indices, 0);
                e.mem.set_u16(indices + 2, 1);
                e.mem.set_u16(indices + 4, 2);
                e.mem.set_u32(geom + 8, indices);
                e.mem.set_u32(geom + 0x14, sizes);
                e.mem.set_i32(geom + 0x18, 1);
                e.mem.set_u32(shape + 0x60, geom);
            } else {
                e.mem.set_u32(shape + 0x60, 0);
            }

            let src_data = e.mem.alloc(0x30);
            write_vec4(e, src_data, [1.25, -2.5, 3.75, 0.5]);
            write_vec4(e, src_data + 0x10, [-0.5, 4.125, 0.875, 1.0]);
            write_vec4(e, src_data + 0x20, [9.5, 0.25, -1.75, 2.0]);
            let src = e.mem.alloc(0x10);
            e.mem.set_u32(src, src_data);
            e.mem
                .set_i32(src + 4, if case.word(0) == 4 { 0 } else { 3 });
            vec![shape, src]
        })
        // Rebuilding the planes uses the same in-place finite square root.
        .ignore_calls(&[0x00ed_2808, 0x00ec_605d])
        .run()
        .assert_same();

    // 00d5a410: splice_vector_array (fits vs triggers reserve growth)
    Diff::new(entry!(
        0x00d5_a410,
        u::splice_vector_array(Ptr, Ptr, u32, u32, Ptr, u32)
    ))
    .control_words(ROUNDING_BY_THREAD)
    .family(&havok::HAVOK)
    .family(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let (_, alloc) = install_memory_router(e);
        let arr = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x60);
        for i in 0..3u32 {
            write_vec4(e, data + 0x10 * i, [i as f32 + 0.5, 1.0, 2.0, 3.0]);
        }
        e.mem.set_u32(arr, data);
        e.mem.set_u32(arr + 4, 3);
        e.mem
            .set_u32(arr + 8, if case.word(0) == 0 { 6 } else { 3 });
        let src = e.mem.alloc(0x20);
        write_vec4(e, src, [10.5, 11.5, 12.5, 13.5]);
        write_vec4(e, src + 0x10, [20.5, 21.5, 22.5, 23.5]);
        match case.word(0) {
            2 => vec![arr, alloc, 1, 1, src, 0],
            3 => vec![arr, alloc, 1, 2, data, 1],
            4 => vec![arr, alloc, 1, 1, src, 1],
            _ => vec![arr, alloc, 1, 1, src, 2],
        }
    })
    .goes_by_address(&[0x00d2_caa0])
    .run()
    .assert_same();

    // 00d87940: start_worker_thread (CreateThread fails -> 1; succeeds -> sets fields + RaiseException -> 0)
    Diff::new(entry!(
        0x00d8_7940,
        u::start_worker_thread(Ptr, u32, u32, Ptr, u32) -> u32
    ))
    .family(&havok::HAVOK)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let ok = case.word(0) != 0;
        e.register_double(0x00fd_f124, move |e, a| {
            if !ok {
                return ret(0);
            }
            e.mem.set_u32(a[5], 0x4321);
            ret(0x9999)
        });
        e.register(0x00fd_f154, |_, _| ret(0));
        let obj = e.mem.alloc(0x10);
        e.mem.write(obj, &[0x6b; 0x10]);
        let name = e.mem.alloc(16);
        e.mem.write(name, b"HavokWorker\0");
        vec![obj, 0x00d2_d110, 0x7777, name, 0x10000]
    })
    .run()
    .assert_same();

    // 00d87a40: current_thread_id_u64
    Diff::new(entry!(0x00d8_7a40, u::current_thread_id_u64() -> u64))
        .family(&havok::HAVOK)
        .setup(|e, _| {
            e.register(0x00fd_f1d0, |_, _| ret(0x1234_5678));
            vec![]
        })
        .run()
        .assert_same();

    // 00dcb0b0: forward_vslot_18 (raw variadic tail forwarder)
    Diff::new((0x00dc_b0b0, u::forward_vslot_18 as AbiFn))
        .family(&havok::HAVOK)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let inner = make_obj_vt(e, &[(0x18, 0x00ff_6050)]);
            let outer = e.mem.alloc(0x10);
            e.mem.set_u32(outer + 0xc, inner);
            let mut words = vec![outer];
            if case.word(0) != 0 {
                words.extend([0x1111_2222, 0x3333_4444, 0x5555_6666]);
            }
            let expected = words[1..].to_vec();
            e.register_double(0x00ff_6050, move |_, a| {
                assert_eq!(a[0], inner);
                assert_eq!(&a[1..], expected.as_slice());
                Ret {
                    eax: 0x4321_9876,
                    edx: 0xfedc_ba98,
                    ..Ret::default()
                }
            });
            words
        })
        .run()
        .assert_same();
}

#[test]
fn unplaced_b_g5_hull_geometry_and_builder() {
    // 00e673f0: geometry_triangle_count (16-bit vs 32-bit, list vs non-list, negative)
    Diff::new(entry!(0x00e6_73f0, u::geometry_triangle_count(Ptr) -> i32))
        .family(&havok::HAVOK)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let g = e.mem.alloc(0x20);
            match case.word(0) {
                0 => {
                    e.mem.set_i8(g + 8, 1);
                    e.mem.set_i32(g + 0x10, 14);
                    e.mem.set_i32(g + 0x1c, 99);
                }
                1 => {
                    e.mem.set_i8(g + 8, 1);
                    e.mem.set_i32(g + 0x10, 0);
                    e.mem.set_i32(g + 0x1c, 19);
                }
                2 => {
                    e.mem.set_i8(g + 8, 2);
                    e.mem.set_i32(g + 0x10, 15);
                }
                _ => {
                    e.mem.set_i8(g + 8, 1);
                    e.mem.set_i32(g + 0x10, -7);
                }
            }
            vec![g]
        })
        .run()
        .assert_same();

    // 00e67420: geometry_triangle_indices (16-bit list/strip, 32-bit list/strip, invalid kind/counts)
    Diff::new(entry!(
        0x00e6_7420,
        u::geometry_triangle_indices(Ptr, u32, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&havok::HAVOK)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        let g = e.mem.alloc(0x24);
        let idx16 = e.mem.alloc(20);
        let idx32 = e.mem.alloc(40);
        for i in 0..10u32 {
            e.mem.set_u16(idx16 + 2 * i, (100 + i) as u16);
            e.mem.set_u32(idx32 + 4 * i, 1000 + i);
        }
        e.mem.set_u32(g + 0xc, idx16);
        e.mem.set_u32(g + 0x18, idx32);
        match case.word(0) {
            0 => {
                e.mem.set_i8(g + 8, 1);
                e.mem.set_u32(g + 0x10, 9);
            }
            1 => {
                e.mem.set_i8(g + 8, 2);
                e.mem.set_u32(g + 0x10, 9);
            }
            2 => {
                e.mem.set_i8(g + 8, 1);
                e.mem.set_u32(g + 0x10, 0);
                e.mem.set_u32(g + 0x1c, 9);
            }
            3 => {
                e.mem.set_i8(g + 8, 2);
                e.mem.set_u32(g + 0x10, 0);
                e.mem.set_u32(g + 0x1c, 9);
            }
            4 => {
                e.mem.set_i8(g + 8, 3);
                e.mem.set_u32(g + 0x10, 9);
            }
            _ => {
                e.mem.set_i8(g + 8, 1);
                e.mem.set_u32(g + 0x10, 0);
                e.mem.set_u32(g + 0x1c, 0);
            }
        }
        let outs = e.mem.alloc(12);
        e.mem.write(outs, &[0x6b; 12]);
        vec![g, 2, outs, outs + 4, outs + 8]
    })
    .run()
    .assert_same();

    // 00e67570: hull_compute_face_plane across all 5 x87 control words
    Diff::new(entry!(0x00e6_7570, u::hull_compute_face_plane(Ptr)))
        .family(&havok::HAVOK)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            seed_havok_rdata(e);
            let p0 = e.mem.alloc(0x10);
            let p1 = e.mem.alloc(0x10);
            let p2 = e.mem.alloc(0x10);
            write_vec4(e, p0, [0.371, -0.719, 1.333, 0.0]);
            if case.word(0) == 0 {
                write_vec4(e, p1, [1.618, 0.25, -0.414, 0.0]);
                write_vec4(e, p2, [-0.577, 1.732, 0.625, 0.0]);
            } else {
                // Degenerate zero-area triangle -> length2 == 0
                write_vec4(e, p1, [0.371, -0.719, 1.333, 0.0]);
                write_vec4(e, p2, [0.371, -0.719, 1.333, 0.0]);
            }
            let face = e.mem.alloc(0x50);
            e.mem.write(face, &[0x6b; 0x50]);
            e.mem.set_u32(face + 0x10, p0);
            e.mem.set_u32(face + 0x20, p1);
            e.mem.set_u32(face + 0x30, p2);
            vec![face]
        })
        .run()
        .assert_same();

    // 00e679d0: hull_init_tetrahedron (both orientations: normal & swapped, across all 5 control words)
    Diff::new(entry!(0x00e6_79d0, u::hull_init_tetrahedron(Ptr)))
        .family(&havok::HAVOK)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            seed_havok_rdata(e);
            let hull = e.mem.alloc(0x1200);
            e.mem.write(hull, &[0x6b; 0x1200]);
            let v0 = if case.word(0) == 0 {
                [0.125f32, -0.25, 0.125, 0.0]
            } else {
                [2.375f32, 1.875, 2.625, 0.0]
            };
            write_vec4(e, hull + 0x20, v0);
            write_vec4(e, hull + 0x60, [1.333, 0.125, -0.25, 0.0]);
            write_vec4(e, hull + 0xa0, [-0.125, 1.618, 0.375, 0.0]);
            write_vec4(e, hull + 0xe0, [0.25, -0.375, 1.732, 0.0]);
            vec![hull]
        })
        .run()
        .assert_same();

    // 00e67660: hull_remove_visible_faces (recursive visible mark=1, horizon mark=2, abort mark=4, full free stack)
    Diff::new(entry!(
        0x00e6_7660,
        u::hull_remove_visible_faces(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32
    ))
    .family(&havok::HAVOK)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        seed_havok_rdata(e);
        if !e.mem.is_mapped(0x0109_a000) {
            e.map(0x0109_a000, 0x1000);
        }
        e.mem.set_u64(0x0109_a3a0, 0x3e7a_d7f2_a000_0000); // PLANE_EPSILON
        let hull = e.mem.alloc(0x1200);
        e.mem
            .set_i32(hull + 0xc, if case.word(0) == 2 { 100 } else { 0 });
        write_vec4(e, hull + 0x20, [0.0, 0.0, 0.0, 0.0]);
        write_vec4(e, hull + 0x60, [1.5, 0.1, 0.0, 0.0]);
        write_vec4(e, hull + 0xa0, [0.0, 1.5, 0.1, 0.0]);
        write_vec4(e, hull + 0xe0, [0.1, 0.0, 1.5, 0.0]);
        // Build tetrahedron topology first
        e.call(0x00e6_79d0, &args![hull]);
        let f0 = hull + 0xf70;
        e.mem.set_u32(f0 + 0x44, 1); // starting face already marked visible
        let pt = e.mem.alloc(0x10);
        if case.word(0) == 1 {
            // Point barely behind one plane so native clip_against_plane triggers abort (4)
            write_vec4(e, pt, [0.5, 0.5, 0.5, 0.0]);
        } else {
            // Point far outside two faces so native clip_against_plane recurses (1) & marks horizon (2)
            write_vec4(e, pt, [2.5, 2.5, 2.5, 0.0]);
        }
        let cnt = e.mem.alloc(4);
        let ed = e.mem.alloc(4);
        e.mem.set_u32(cnt, 0);
        e.mem.set_u32(ed, 0);
        vec![hull, f0, pt, cnt, ed]
    })
    .run()
    .assert_same();

    // 00e67740: hull_build_horizon_cone (reusing free stack + allocating new face, closed ring -> 0 vs open ring -> 2, all 5 control words)
    Diff::new(entry!(
        0x00e6_7740,
        u::hull_build_horizon_cone(Ptr, i32, Ptr, Ptr) -> u32
    ))
    .family(&havok::HAVOK)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        seed_havok_rdata(e);
        let hull = e.mem.alloc(0x1400);
        e.mem.set_i32(hull + 8, 4);
        e.mem.set_i32(hull + 0xc, 1); // 1 face on free stack
        e.mem.set_i32(hull + 0x10, 4);
        let v0 = hull + 0x20;
        let v1 = hull + 0x60;
        let v2 = hull + 0xa0;
        let pt = hull + 0xe0;
        write_vec4(e, v0, [0.125, -0.375, 0.0, 0.0]);
        write_vec4(e, v1, [1.75, 0.25, 0.125, 0.0]);
        write_vec4(e, v2, [0.333, 1.618, -0.25, 0.0]);
        write_vec4(e, pt, [0.5, 0.5, 2.375, 0.0]);
        e.mem.set_u32(hull + 0xde0, hull + 0xf70); // free face 0
                                                   // Build 3 horizon edges e0 (v0->v1), e1 (v1->v2), e2 (v2->v0)
        let edges = e.mem.alloc(0x30);
        let (e0, e1, e2) = (edges, edges + 0x10, edges + 0x20);
        e.mem.set_u32(e0, v0);
        e.mem.set_u32(e0 + 4, e1);
        e.mem.set_u32(e1, v1);
        e.mem.set_u32(e1 + 4, e2);
        e.mem.set_u32(e2, v2);
        e.mem.set_u32(e2 + 4, e0);
        // Link next horizon edge via end_vertex + 0x30
        e.mem.set_u32(v1 + 0x30, e1);
        e.mem.set_u32(v2 + 0x30, e2);
        e.mem
            .set_u32(v0 + 0x30, if case.word(0) == 0 { e0 } else { 0 });
        match case.word(0) {
            2 => vec![hull, 0, e0, pt],
            3 => vec![hull, 3, 0, pt],
            4 => vec![hull, 3, e0, v0],
            5 => {
                e.mem.set_i32(hull + 0xc, 0);
                vec![hull, 3, e0, pt]
            }
            _ => vec![hull, 3, e0, pt],
        }
    })
    .run()
    .assert_same();

    // 00e67ae0: hull_walk_to_face across all 5 x87 control words
    Diff::new(entry!(0x00e6_7ae0, u::hull_walk_to_face(Ptr, Ptr) -> Ptr))
        .family(&havok::HAVOK)
        .family(&dispatch::DISPATCH)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            seed_havok_rdata(e);
            let hull = e.mem.alloc(0x1200);
            e.mem.set_i32(hull + 8, 4);
            write_vec4(e, hull + 0x20, [-1.375, -1.25, -1.125, 0.0]);
            write_vec4(e, hull + 0x60, [2.333, -0.625, -0.375, 0.0]);
            write_vec4(e, hull + 0xa0, [-0.5, 2.75, -0.25, 0.0]);
            write_vec4(e, hull + 0xe0, [0.125, 0.25, 2.625, 0.0]);
            e.call(0x00e6_79d0, &args![hull]);
            let f0 = hull + 0xf70;
            if case.word(0) == 1 {
                // Force negative start distance to trigger crossing branch
                e.mem.set_f32(f0 + 0x40, -0.375);
            }
            vec![hull, f0]
        })
        .run()
        .assert_same();

    // 00e67c50: hull_closest_plane_pair (exercises p>eps&q>eps (both q<p and q>=p), b>0, a>eps, and -c^2 fallback across all 5 control words)
    Diff::new(entry!(
        0x00e6_7c50,
        u::hull_closest_plane_pair(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&havok::HAVOK)
    .family(&crt::CRT)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, case| {
        seed_havok_rdata(e);
        let h1 = e.mem.alloc(0x1200);
        let h2 = e.mem.alloc(0x1200);
        e.mem.set_i32(h1 + 0x10, 2);
        e.mem.set_i32(h2 + 0x10, 3);
        let (na, da, nb, db) = match case.word(0) {
            0 => (
                [0.8f32, 0.6, 0.0, 0.0],
                1.375f32,
                [-0.6f32, 0.8, 0.0, 0.0],
                0.912f32,
            ), // p>eps, q>eps, q<p
            1 => (
                [0.8f32, 0.6, 0.0, 0.0],
                0.875f32,
                [-0.6f32, 0.8, 0.0, 0.0],
                1.425f32,
            ), // p>eps, q>eps, q>=p
            2 => (
                [1.0f32, 0.0, 0.0, 0.0],
                1.75f32,
                [0.8f32, 0.6, 0.0, 0.0],
                0.25f32,
            ), // p>eps, q<=eps, b>0
            3 => (
                [0.8f32, 0.6, 0.0, 0.0],
                0.25f32,
                [1.0f32, 0.0, 0.0, 0.0],
                1.75f32,
            ), // p<=eps, a>eps
            5 => ([1.0, 0.0, 0.0, 0.0], 0.375, [-1.0, 0.0, 0.0, 0.0], 0.625),
            6 => ([1.0, 0.0, 0.0, 0.0], 0.75, [0.25, 0.875, 0.0, 0.0], 0.65),
            _ => (
                [0.9f32, 0.435, 0.0, 0.0],
                -0.25f32,
                [0.9f32, 0.435, 0.0, 0.0],
                -0.375f32,
            ), // -c^2 fallback -> clamped to 0
        };
        for i in 0..2u32 {
            let f = h1 + 0xf70 + 0x50 * i;
            write_vec4(e, f, na);
            e.mem.set_f32(f + 0x40, da + 0.1 * i as f32);
        }
        for i in 0..3u32 {
            let f = h2 + 0xf70 + 0x50 * i;
            write_vec4(e, f, nb);
            e.mem.set_f32(f + 0x40, db + 0.1 * i as f32);
        }
        if case.word(0) == 7 {
            e.mem.set_i32(h1 + 0x10, 0);
        }
        if case.word(0) == 8 {
            e.mem.set_i32(h2 + 0x10, 1);
        }
        let dir = if case.word(0) == 9 {
            0x0101_2060
        } else {
            e.mem.alloc(0x10)
        };
        let fa = e.mem.alloc(4);
        let fb = e.mem.alloc(4);
        if case.word(0) != 9 {
            e.mem.write(dir, &[0x6b; 0x10]);
        }
        e.mem.set_u32(fa, h1 + 0xf70);
        e.mem.set_u32(fb, h2 + 0xf70 + 0x50);
        vec![h1, h2, dir, fa, fb]
    })
    // The finite CI sqrt path computes the exponent check and root in place.
    .ignore_calls(&[0x00ed_2808, 0x00ec_605d])
    .run()
    .assert_same();
}
