//! Differential tests for `engine_typed::collision::intersector_ctors` (8 functions).

use super::bv_harness::{
    alloc_box_bv, alloc_capsule_bv, alloc_pt, alloc_sphere_bv, setup_bv, BvDiffExt,
};
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::typed::diff::Input;
use engine_typed::collision::intersector_ctors;

const ID_AXES: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

#[test]
fn intersector_ctors_and_dtors() {
    // 00eae6d0: intersector_destruct & 00eaee30: scalar_deleting_destructor
    Diff::new(entry!(
        0x00ea_e6d0,
        intersector_ctors::intersector_destruct(Ptr)
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        let obj = e.mem.alloc(0x40);
        e.mem.set_u32(obj, 0x1234);
        vec![obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ea_ee30,
        intersector_ctors::intersector_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .bv()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_bv(e);
        vec![e.mem.alloc(0x40), case.word(0)]
    })
    .run()
    .assert_same();

    // 00eae9e0: capsule_sphere_construct
    Diff::new(entry!(
        0x00ea_e9e0,
        intersector_ctors::capsule_sphere_construct(Ptr, Ptr, Ptr, f32, f32, f32, i32) -> Ptr
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![
            e.mem.alloc(0x48),
            alloc_capsule_bv(e, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 0.37),
            alloc_sphere_bv(e, [1.0, 0.0, 0.0], 0.71),
            1.0f32.to_bits(),
            0.001f32.to_bits(),
            0.0001f32.to_bits(),
            32,
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();

    // 00eaedc0: capsule_capsule_construct
    Diff::new(entry!(
        0x00ea_edc0,
        intersector_ctors::capsule_capsule_construct(Ptr, Ptr, Ptr, f32, f32, f32, i32) -> Ptr
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![
            e.mem.alloc(0x4c),
            alloc_capsule_bv(e, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 0.37),
            alloc_capsule_bv(e, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0, 0.71),
            1.0f32.to_bits(),
            0.001f32.to_bits(),
            0.0001f32.to_bits(),
            32,
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();

    // 00eb3890: box_capsule_construct & 00eb3c40: box_sphere_construct
    Diff::new(entry!(
        0x00eb_3890,
        intersector_ctors::box_capsule_construct(Ptr, Ptr, Ptr, f32, f32, f32, i32) -> Ptr
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![
            e.mem.alloc(0x50),
            alloc_box_bv(e, [0.0, 0.0, 0.0], ID_AXES, [1.0, 1.0, 1.0]),
            alloc_capsule_bv(e, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0, 0.37),
            1.0f32.to_bits(),
            0.001f32.to_bits(),
            0.0001f32.to_bits(),
            32,
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_3c40,
        intersector_ctors::box_sphere_construct(Ptr, Ptr, Ptr, f32, f32, f32, i32) -> Ptr
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![
            e.mem.alloc(0x50),
            alloc_box_bv(e, [0.0, 0.0, 0.0], ID_AXES, [1.0, 1.0, 1.0]),
            alloc_sphere_bv(e, [1.0, 0.0, 0.0], 0.37),
            1.0f32.to_bits(),
            0.001f32.to_bits(),
            0.0001f32.to_bits(),
            32,
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();

    // 00eb3750: capsule_tri_construct & 00eb5e30: sphere_tri_construct
    Diff::new(entry!(
        0x00eb_3750,
        intersector_ctors::capsule_tri_construct(
            Ptr, Ptr, Ptr, Ptr, Ptr, f32, f32, f32, i32
        ) -> Ptr
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![
            e.mem.alloc(0x70),
            alloc_capsule_bv(e, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 1.0, 0.37),
            alloc_pt(e, [0.1, -0.2, 0.3]),
            alloc_pt(e, [1.7, 0.4, -0.5]),
            alloc_pt(e, [-0.6, 1.3, 0.9]),
            1.0f32.to_bits(),
            0.001f32.to_bits(),
            0.0001f32.to_bits(),
            32,
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00eb_5e30,
        intersector_ctors::sphere_tri_construct(
            Ptr, Ptr, Ptr, Ptr, Ptr, f32, f32, f32, i32
        ) -> Ptr
    ))
    .bv()
    .setup(|e, _| {
        setup_bv(e);
        vec![
            e.mem.alloc(0x70),
            alloc_sphere_bv(e, [0.0, 0.0, 0.0], 0.37),
            alloc_pt(e, [0.1, -0.2, 0.3]),
            alloc_pt(e, [1.7, 0.4, -0.5]),
            alloc_pt(e, [-0.6, 1.3, 0.9]),
            1.0f32.to_bits(),
            0.001f32.to_bits(),
            0.0001f32.to_bits(),
            32,
        ]
    })
    .rounding_by_thread()
    .run()
    .assert_same();
}
