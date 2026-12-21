//! Differential fixtures for Havok convex hull setup.
use engine as _;
mod hkgpconvexhull_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::convex_hull_setup::hkgpconvexhull_group;
    use engine_typed::havok::convex_hull_setup::HkgpConvexHull;
    use engine_typed::havok::HAVOK;
    const ABS_MASK: u32 = 0x0101_7d10;

    const ONES_VECTOR: u32 = 0x010c_7170;

    const ZERO_VECTOR: u32 = 0x010c_7160;

    fn hull_with_impl(e: &mut Engine) -> (u32, u32) {
        let implementation = e.mem.alloc(0x1c0);
        let hull = e.mem.alloc(0x14);
        e.mem.set_u32(hull + 8, implementation);
        (hull, implementation)
    }

    fn put_vec(e: &mut Engine, at: u32, v: [f32; 4]) {
        store_vec(e, at, v);
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    #[test]
    fn picks_the_row_of_the_largest_reciprocal() {
        Diff::new(entry!(
            0x00d7_56a0,
            hkgpconvexhull_group::picks_the_row_of_the_largest_reciprocal(Ptr<HkgpConvexHull>, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (hull, imp) = hull_with_impl(e);
            e.mem.set_u8(imp + 0x1b4, 1);
            put_vec(e, ONES_VECTOR, [1.0; 4]);
            e.mem.set_u32(ZERO_VECTOR, 0);
            for lane in 0..3u32 {
                e.mem.set_u32(ABS_MASK + 4 * lane, 0x7fff_ffff);
            }
            for row in 0..3u32 {
                put_vec(
                    e,
                    imp + 0x120 + 0x10 * row,
                    [row as f32 + 1.0, 0.5, 0.25, 9.0],
                );
            }
            put_vec(e, imp + 0x150, [1.0, 2.0, 3.0, 4.0]);
            let out = e.mem.alloc(0x10);

            let (vector, _row) = [
                ([1.0, 4.0, 2.0, 0.0], 0u32),
                ([4.0, 1.0, 2.0, 0.0], 1),
                ([2.0, 4.0, 1.0, 0.0], 2),
            ][case.word(0) as usize];
            put_vec(e, imp + 0x160, vector);
            args![hull, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
