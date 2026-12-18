//! Differential tests for `engine_typed::collision::obb_tree` (4 functions).

use super::bv_harness::{setup_bv, write_pt, BvDiffExt, OOM_FLAG};
use super::words;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::typed::diff::Input;
use engine_typed::collision::obb_tree;

fn alloc_obb_node(e: &mut Engine) -> u32 {
    let n = e.mem.alloc(0x8c);
    e.mem.set_u32(n, 0x010f_1b58);
    write_pt(e, n + 0x04, [0.0, 0.0, 0.0]);
    write_pt(e, n + 0x10, [1.0, 0.0, 0.0]);
    write_pt(e, n + 0x1c, [0.0, 1.0, 0.0]);
    write_pt(e, n + 0x28, [0.0, 0.0, 1.0]);
    n
}

#[test]
fn obb_tree_root_split_subtree_and_node() {
    // 00eb5f10: obb_root_construct (depth <= 1 -> leaf, depth > 1 -> node, high-bits preserved, OOM)
    Diff::new(entry!(
        0x00eb_5f10,
        obb_tree::obb_root_construct(Ptr, u32, u32, u32, u32, u32) -> Ptr
    ))
    .bv()
    .inputs(&[Input::Of(&[1, 2, 0x1234_0002]), Input::Flag])
    .setup(|e, case| {
        setup_bv(e);
        e.mem.set_u32(OOM_FLAG, case.word(1));
        let root = e.mem.alloc(0x54);
        let tris = e.mem.alloc(12);
        for (i, v) in (0u32..).zip([0u16, 1, 2, 1, 2, 3]) {
            e.mem.set_u16(tris + 2 * i, v);
        }
        let verts = e.mem.alloc(48);
        write_pt(e, verts, [0.0, 0.0, 0.0]);
        write_pt(e, verts + 12, [1.0, 0.0, 0.0]);
        write_pt(e, verts + 24, [0.0, 1.0, 0.0]);
        write_pt(e, verts + 36, [1.0, 1.0, 1.0]);
        vec![root, case.word(0), tris, verts, verts, 1]
    })
    .run()
    .assert_same();

    // 00eb8dc0: obb_node_split_range (1st axis with >=4 unrolled & ties, 2nd axis, middle fallback)
    Diff::new(entry!(
        0x00eb_8dc0,
        obb_tree::obb_node_split_range(Ptr, Ptr, u32, u32, Ptr, Ptr, Ptr, Ptr)
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_bv(e);
        let n = alloc_obb_node(e);
        let ends = e.mem.alloc(8);
        match case.word(0) {
            0 => {
                // 6 tris -> unrolled loop + remainder + ties at x=0
                let pts = [
                    [-1.0, 7.0, 7.0],
                    [2.0, 7.0, 7.0],
                    [0.0, 7.0, 7.0],
                    [-3.0, 7.0, 7.0],
                    [5.0, 7.0, 7.0],
                    [0.0, 7.0, 7.0],
                ];
                let c = e.mem.alloc(72);
                for (i, p) in (0u32..).zip(pts) {
                    write_pt(e, c + 12 * i, p);
                }
                let idx = e.mem.alloc(24);
                words(e, idx, &[0, 1, 2, 3, 4, 5]);
                vec![n, c, 0, 5, idx, ends, ends + 4, e.mem.alloc(24)]
            }
            1 => {
                // all +X -> falls back to Y axis
                let pts = [[1.0, 1.0, 0.0], [1.0, -1.0, 0.0], [1.0, 1.0, 0.0]];
                let c = e.mem.alloc(36);
                for (i, p) in (0u32..).zip(pts) {
                    write_pt(e, c + 12 * i, p);
                }
                let idx = e.mem.alloc(12);
                words(e, idx, &[0, 1, 2]);
                vec![n, c, 0, 2, idx, ends, ends + 4, e.mem.alloc(12)]
            }
            _ => {
                // all +X/+Y/+Z -> falls back to middle copy
                let c = e.mem.alloc(48);
                for i in 0..4u32 {
                    write_pt(e, c + 12 * i, [1.0, 1.0, 1.0]);
                }
                let idx = e.mem.alloc(16);
                words(e, idx, &[0, 1, 2, 3]);
                vec![n, c, 1, 3, idx, ends, ends + 4, e.mem.alloc(16)]
            }
        }
    })
    .both_threads()
    .run()
    .assert_same();

    // 00eb8dc0: non-dyadic rounding-sensitive split near dot-product sign change
    Diff::new(entry!(
        0x00eb_8dc0,
        obb_tree::obb_node_split_range(Ptr, Ptr, u32, u32, Ptr, Ptr, Ptr, Ptr)
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let n = e.mem.alloc(0x8c);
        e.mem.set_u32(n, 0x010f_1b58);
        write_pt(e, n + 0x04, [0.3, -0.7, 0.1]);
        write_pt(e, n + 0x10, [0.6, 0.8, 0.0]);
        write_pt(e, n + 0x1c, [-0.8, 0.6, 0.0]);
        write_pt(e, n + 0x28, [0.0, 0.0, 1.0]);
        let pts = [
            [0.3 + 0.8 / 3.0, -0.7 - 0.6 / 3.0, 0.13],
            [0.3 - 0.8 / 3.0, -0.7 + 0.6 / 3.0, 0.27],
            [0.31, -0.69, -0.17],
            [0.29, -0.71, 0.43],
            [1.13, -0.17, 0.07],
        ];
        let c = e.mem.alloc(60);
        for (i, p) in (0u32..).zip(pts) {
            write_pt(e, c + 12 * i, p);
        }
        let idx = e.mem.alloc(20);
        words(e, idx, &[0, 1, 2, 3, 4]);
        let ends = e.mem.alloc(8);
        vec![n, c, 0, 4, idx, ends, ends + 4, e.mem.alloc(20)]
    })
    .rounding_by_thread()
    .run()
    .assert_same();

    // 00eb9fa0: obb_node_build_subtree (below min_split, 2-tri leaves, 5-tri asymmetric recursive + tail loop)
    Diff::new(entry!(
        0x00eb_9fa0,
        obb_tree::obb_node_build_subtree(
            Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, i32, i32, Ptr, Ptr, i32
        )
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_bv(e);
        let n = alloc_obb_node(e);
        let root = e.mem.alloc(0x54);
        let verts = e.mem.alloc(84);
        let vert_pts = [
            [-3.2, -0.4, 0.0],
            [-2.4, 0.5, 0.1],
            [-2.8, -0.9, 0.3],
            [-1.3, 0.7, -0.2],
            [-0.7, 1.4, 0.2],
            [0.9, -1.2, 0.1],
            [2.8, 0.9, -0.3],
        ];
        for (i, p) in (0u32..).zip(vert_pts) {
            write_pt(e, verts + 12 * i, p);
        }
        let tris = e.mem.alloc(30);
        for (i, v) in (0u32..).zip([0u16, 1, 2, 1, 3, 4, 2, 3, 5, 4, 5, 6, 3, 5, 6]) {
            e.mem.set_u16(tris + 2 * i, v);
        }
        let areas = e.mem.alloc(20);
        for (i, a) in (0u32..).zip([0.4f32, 0.6, 0.8, 1.1, 0.9]) {
            e.mem.set_u32(areas + 4 * i, a.to_bits());
        }
        let c = e.mem.alloc(60);
        write_pt(e, c, [-2.8, -0.27, 0.13]);
        write_pt(e, c + 12, [-1.47, 0.87, 0.03]);
        write_pt(e, c + 24, [-1.07, -0.47, 0.07]);
        write_pt(e, c + 36, [1.0, 0.37, 0.0]);
        write_pt(e, c + 48, [0.8, 0.13, -0.13]);
        let idx = e.mem.alloc(20);
        words(e, idx, &[0, 1, 2, 3, 4]);
        let scratch = e.mem.alloc(20);
        let (last, min_split) = match case.word(0) {
            0 => (4i32, 10i32), // below min_split -> clears left & right
            1 => (1i32, 1i32),  // 2 tris -> 1 left leaf, 1 right leaf
            _ => (4i32, 1i32),  // 5 tris -> asymmetric 3/2 recursive split + real 00eb94e0
        };
        vec![
            n,
            root,
            tris,
            verts,
            verts,
            areas,
            c,
            0,
            last as u32,
            idx,
            scratch,
            min_split as u32,
        ]
    })
    .run()
    .assert_same();

    // 00eba1b0: obb_node_construct (0 tris, 3 tris + ROUNDING_BY_THREAD)
    Diff::new(entry!(
        0x00eb_a1b0,
        obb_tree::obb_node_construct(Ptr, Ptr, u16, Ptr, Ptr, Ptr, i32) -> Ptr
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, case| {
        setup_bv(e);
        // With no triangles the eigensolver takes sqrt's error path and writes errno.
        const GET_LAST_ERROR: u32 = 0x00fd_f094;
        const SET_LAST_ERROR: u32 = 0x00fd_f1dc;
        const TLS_GET_VALUE: u32 = 0x00fd_f044;
        const FLS_GET_VALUE: u32 = 0x00ff_a118;
        let thread = e.mem.alloc(0x214);
        e.register(GET_LAST_ERROR, |_, _| Ret::default());
        e.register(SET_LAST_ERROR, |_, _| Ret::default());
        e.register(TLS_GET_VALUE, |_, _| FLS_GET_VALUE.into_ret());
        e.register_double(FLS_GET_VALUE, move |_, _| thread.into_ret());
        let n = e.mem.alloc(0x8c);
        let root = e.mem.alloc(0x54);
        let tris = e.mem.alloc(18);
        for (i, v) in (0u32..).zip([0u16, 1, 2, 0, 2, 3, 1, 2, 3]) {
            e.mem.set_u16(tris + 2 * i, v);
        }
        let verts = e.mem.alloc(48);
        write_pt(e, verts, [0.0, 0.0, 0.0]);
        write_pt(e, verts + 12, [1.5, 0.2, -0.1]);
        write_pt(e, verts + 24, [-0.3, 1.7, 0.4]);
        write_pt(e, verts + 36, [0.8, -0.6, 2.1]);
        vec![n, root, case.word(0), tris, verts, verts, 2]
    })
    .both_threads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00eb_a1b0,
        obb_tree::obb_node_construct(Ptr, Ptr, u16, Ptr, Ptr, Ptr, i32) -> Ptr
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let n = e.mem.alloc(0x8c);
        let root = e.mem.alloc(0x54);
        let tris = e.mem.alloc(12);
        for (i, v) in (0u32..).zip([0u16, 1, 2, 1, 2, 3]) {
            e.mem.set_u16(tris + 2 * i, v);
        }
        let verts = e.mem.alloc(48);
        write_pt(e, verts, [0.13, -0.27, 0.41]);
        write_pt(e, verts + 12, [1.53, 0.21, -0.17]);
        write_pt(e, verts + 24, [-0.31, 1.73, 0.43]);
        write_pt(e, verts + 36, [0.83, -0.61, 2.13]);
        vec![n, root, 2, tris, verts, verts, 1]
    })
    .rounding_by_thread()
    .run()
    .assert_same();
}
