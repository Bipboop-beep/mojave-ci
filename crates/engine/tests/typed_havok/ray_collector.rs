use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::{ray_collector, HAVOK};

trait CollectorCases {
    fn collector_cases(self, deleting: bool) -> Self;
}
impl CollectorCases for Diff {
    fn collector_cases(self, deleting: bool) -> Self {
        self.family_with_doubles(&HAVOK)
            .goes_by_address(&[
                0x004a_3b30,
                0x004a_3d00,
                0x004a_3b50,
                0x004a_3d60,
                0x004a_3d80,
                0x0059_cee0,
                0x0055_45d0,
                0x0040_1030,
            ])
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(move |e, c| {
                let object = e.mem.alloc(0x80);
                for offset in (0..0x80).step_by(4) {
                    e.mem.set_u32(object + offset, 0xdead_beef);
                }
                for address in [
                    0x004a_3b30,
                    0x004a_3d00,
                    0x004a_3b50,
                    0x004a_3d60,
                    0x004a_3d80,
                    0x0059_cee0,
                    0x0055_45d0,
                    0x0040_1030,
                    0x0061_f4d0,
                ] {
                    e.register(address, |_, _| Ret::default());
                }
                if deleting {
                    vec![object, c.word(0)]
                } else {
                    vec![object]
                }
            })
    }
}
#[test]
fn reset_collector() {
    Diff::new(entry!(0x0062_a290, ray_collector::reset_collector(Ptr)))
        .collector_cases(false)
        .run()
        .assert_same();
}
#[test]
fn reset_pick() {
    Diff::new(entry!(0x0062_a2b0, ray_collector::reset_pick(Ptr)))
        .collector_cases(false)
        .run()
        .assert_same();
}
#[test]
fn reset_hit() {
    Diff::new(entry!(0x0062_a2d0, ray_collector::reset_hit(Ptr)))
        .collector_cases(false)
        .run()
        .assert_same();
}
#[test]
fn delete_collector() {
    Diff::new(entry!(0x0062_a2f0, ray_collector::delete_collector(Ptr,u32)->Ptr))
        .collector_cases(true)
        .run()
        .assert_same();
}
#[test]
fn configure_layer() {
    Diff::new(entry!(
        0x0062_a3b0,
        ray_collector::configure_layer(Ptr, i32, Ptr)
    ))
    .family_with_doubles(&HAVOK)
    .inputs(&[
        Input::Of(&[u32::MAX, 0x22, 0x23, 0x27]),
        Input::Of(&[0, 31, 32, 63, 64, 0x183]),
    ])
    .setup(|e, c| {
        e.map(0x0126_8000, 4096);
        let object = e.mem.alloc(0x80);
        e.mem.set_u32(object + 0x74, 0xdead_beef);
        let source = e.mem.alloc(4);
        e.mem.set_u32(source, c.word(1));
        e.register(0x00ec_7810, |_, a| {
            let bits = u64::from(a[0]) | (u64::from(a[1]) << 32);
            bits.checked_shl(a[2]).unwrap_or(0).into_ret()
        });
        vec![object, c.word(0), source]
    })
    .goes_by_address(&[0x00ec_7810])
    .run()
    .assert_same();
}
#[test]
fn store_layer_mask() {
    Diff::new(entry!(
        0x0062_a430,
        ray_collector::store_layer_mask(i32, u32, u32)
    ))
    .family_with_doubles(&HAVOK)
    .inputs(&[Input::Of(&[u32::MAX, 0, 0x22, 0x23, 0x27])])
    .setup(|e, c| {
        e.map(0x0126_7000, 8192);
        vec![c.word(0), 0x1234_5678, 0xdead_beef]
    })
    .run()
    .assert_same();
}
#[test]
fn construct_listener() {
    Diff::new(entry!(0x0062_a460, ray_collector::construct_listener(Ptr)->Ptr))
        .collector_cases(false)
        .run()
        .assert_same();
}
#[test]
fn construct_base() {
    Diff::new(entry!(0x0062_a480, ray_collector::construct_base(Ptr)->Ptr))
        .collector_cases(false)
        .run()
        .assert_same();
}
#[test]
fn delete_listener() {
    Diff::new(entry!(0x0062_a4b0, ray_collector::delete_listener(Ptr,u32)->Ptr))
        .collector_cases(true)
        .run()
        .assert_same();
}
#[test]
fn construct_collector() {
    Diff::new(entry!(0x0062_a220, ray_collector::construct_collector(Ptr)->Ptr))
        .collector_cases(false)
        .run()
        .assert_same();
}

#[test]
fn construct_query() {
    Diff::new(entry!(0x0062_a190,ray_collector::construct_query(Ptr,u32,u32)->Ptr))
        .family_with_doubles(&HAVOK)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .goes_by_address(&[0x008c_71b0, 0x0093_1ed0])
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 39])])
        .setup(|e, c| {
            e.map(0x0126_8000, 4096);
            let object = e.mem.alloc(128);
            e.register(0x008c_71b0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });
            e.register(0x0093_1ed0, |e, a| {
                e.mem.set_u32(a[1], a[0]);
                a[1].into_ret()
            });
            e.register(0x00ec_7810, |_, a| (1u64 << a[2]).into_ret());
            vec![object, 0x25, c.word(0)]
        })
        .goes_by_address(&[0x00ec_7810])
        .run()
        .assert_same();
}
