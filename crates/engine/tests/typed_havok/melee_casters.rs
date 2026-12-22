use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::{melee_casters, HAVOK};
#[test]
fn reset_layer() {
    Diff::new(entry!(0x0062_6da0, melee_casters::reset_layer(Ptr)))
        .family(&HAVOK)
        .setup(|e, _| {
            e.map(0x0126_7000, 8192);
            e.register(0x00ec_7810, |_, a| (1u64 << a[2]).into_ret());
            vec![e.mem.alloc(4)]
        })
        .goes_by_address(&[0x00ec_7810])
        .run()
        .assert_same();
}
#[test]
fn lookup() {
    Diff::new(entry!(0x0062_6dd0,melee_casters::lookup(u32,u8)->u32))
        .family(&HAVOK)
        .goes_by_address(&[0x0055_3300, 0x005d_be10, 0x0040_3e20])
        .phantom_calls()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.map(0x011c_c000, 4096);
            if c.word(2) == 1 {
                e.mem.set_u32(0x011c_c2f8, 0x1000);
                e.mem.set_u32(0x011c_c2fc, 0x2000);
            }
            e.mem.set_f32(0x011c_c30c, 2.5);
            e.mem.set_u32(0x011c_c320, 0x7f80_0001);
            let block = if c.word(2) == 2 {
                0
            } else {
                e.mem.alloc(0x3b0)
            };
            e.register_double(0x0055_3300, move |_, _| block.into_ret());
            e.register(0x005d_be10, |_, _| 0x4123u32.into_ret());
            e.register(0x0040_3e20, |_, a| a[0].into_ret());
            phantom_setup(e, 0);
            vec![c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}
fn release_setup(e: &mut Engine) {
    super::hit_storage::allocator_fixture(e);
    for addr in [0x0066_b0d0, 0x0045_cec0] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(0x0087_e9b0, |_, _| Ret::default());
}
#[test]
fn clear() {
    Diff::new(entry!(0x0062_6f10, melee_casters::clear()))
        .family(&HAVOK)
        .goes_by_address(RELEASE)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            release_setup(e);
            e.map(0x011c_c000, 4096);
            let first = e.mem.alloc(0x3b0);
            let second = e.mem.alloc(0x3b0);
            e.mem.set_u32(0x011c_c2f8, c.word(0) * first);
            e.mem.set_u32(0x011c_c2fc, c.word(1) * second);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn delete() {
    Diff::new(entry!(0x0062_6fa0,melee_casters::delete(Ptr,u32)->Ptr))
        .family(&HAVOK)
        .goes_by_address(RELEASE)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            release_setup(e);
            vec![e.mem.alloc(0x3b0), c.word(0)]
        })
        .run()
        .assert_same();
}

const RELEASE: &[u32] = &[
    0x0087_e9b0,
    0x0066_b0d0,
    0x0045_cec0,
    0x0048_3710,
    0x004a_4840,
];
trait PhantomCalls {
    fn phantom_calls(self) -> Self;
}
impl PhantomCalls for Diff {
    fn phantom_calls(self) -> Self {
        self.family(&engine_core::typed::leaf::LEAVES)
            .family(&engine_typed::env::ENV)
            .goes_by_address(&[0x004a_4960])
            .goes_by_address(&[
                0x0040_1050,
                0x0063_3c90,
                0x00aa_13e0,
                0x0056_e950,
                0x0056_e090,
                0x008c_71b0,
                0x004a_39f0,
                0x0059_ce80,
                0x004a_e750,
                0x0056_e120,
                0x0056_e2d0,
                0x0066_b0d0,
                0x0056_ea90,
            ])
    }
}
fn phantom_setup(e: &mut Engine, fail_size: u32) {
    e.map(0x0104_d000, 4096);
    e.mem.set_u32(0x0104_da48, 0x7f7f_ffee);
    for addr in [
        0x0040_1050,
        0x0063_3c90,
        0x0056_e090,
        0x008c_71b0,
        0x004a_39f0,
        0x0056_e120,
        0x0056_ea90,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register_double(0x00aa_13e0, move |e, a| {
        if a[0] == fail_size {
            Ret::default()
        } else {
            e.mem.alloc(a[0]).into_ret()
        }
    });
    for addr in [0x0056_e950, 0x004a_e750, 0x0056_e2d0] {
        e.register(addr, |_, a| a[0].into_ret());
    }
    for addr in [0x0059_ce80, 0x0066_b0d0] {
        e.register(addr, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
    }
}
#[test]
fn construct() {
    Diff::new(entry!(0x0062_68b0,melee_casters::construct(Ptr,f32,u32)->Ptr))
        .family(&HAVOK)
        .phantom_calls()
        .inputs(&[Input::F32])
        .setup(|e, c| {
            phantom_setup(e, 0);
            vec![e.mem.alloc(0x3b0), c.f32(0).to_bits(), 0x5712]
        })
        .run()
        .assert_same();
}
#[test]
fn create_phantom() {
    Diff::new(entry!(
        0x0062_69a0,
        melee_casters::create_phantom(Ptr, f32, u32)
    ))
    .family(&HAVOK)
    .phantom_calls()
    .inputs(&[
        Input::Of(&[0, 0x14, 0x18]),
        Input::Of(&[0x7f80_0001, 0x3f80_0000]),
    ])
    .setup(|e, c| {
        phantom_setup(e, c.word(0));
        vec![e.mem.alloc(0x3b0), c.word(1), 0x13]
    })
    .run()
    .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x0062_6930, melee_casters::destroy(Ptr)))
        .family(&HAVOK)
        .goes_by_address(RELEASE)
        .setup(|e, _| {
            release_setup(e);
            vec![e.mem.alloc(0x3b0)]
        })
        .run()
        .assert_same();
}

#[test]
fn cast() {
    Diff::new(entry!(0x0062_6b30,melee_casters::cast(Ptr,u32,u32,f32)->bool))
        .family(&HAVOK)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[0x0045_bb20, 0x0043_9e90, 0x004a_3e00, 0x0056_09f0])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0x3f80_0000, 0x7f80_0001]),
        ])
        .setup(|e, c| {
            e.map(0x0101_3000, 4096);
            e.map(0x0104_d000, 4096);
            e.map(0x0126_7000, 8192);
            e.mem.set_f32(0x0101_3ea4, 0.01);
            let caster = e.mem.alloc(0x3b0);
            let table = e.mem.alloc(12);
            e.mem.set_u32(table + 8, 0x0700_0008);
            e.mem.set_u32(caster, table);
            let phantom = e.mem.alloc(12);
            e.mem.set_u32(phantom + 8, 0);
            e.mem
                .set_u32(caster + 0x3a0, if c.word(0) == 0 { 0 } else { phantom });
            e.mem.set_u32(caster + 0x14, c.word(0).saturating_sub(1));
            e.register(0x00ec_7810, |_, a| (1u64 << a[2]).into_ret());
            e.register(0x0045_bb20, |_, a| a[1].into_ret());
            for addr in [0x0043_9e90, 0x004a_3e00, 0x0700_0008, 0x009b_2ed0] {
                e.register(addr, |_, _| Ret::default());
            }
            e.register(0x0056_09f0, |e, a| u32::from(e.mem.u8(a[0])).into_ret());
            vec![caster, e.mem.alloc(12), e.mem.alloc(12), c.word(1)]
        })
        .goes_by_address(&[0x009b_2ed0, 0x00ec_7810])
        .run()
        .assert_same();
}

fn filter_object(e: &mut Engine, present: bool) -> u32 {
    let object = e.mem.alloc(16);
    let table = e.mem.alloc(0xc8);
    e.mem.set_u32(object, table);
    e.mem.set_u32(table + 0xc4, 0x0700_00c4);
    e.register(0x0700_00c4, |_, _| Ret::default());
    let proxy = if present { e.mem.alloc(32) } else { 0 };
    e.register_double(0x004a_e700, move |_, _| proxy.into_ret());
    e.register(0x0040_3550, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1]);
        Ret::default()
    });
    object
}
#[test]
fn update_filter() {
    Diff::new(entry!(0x0062_6c50, melee_casters::update_filter(Ptr, u32)))
        .family(&HAVOK)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[0x0043_b4f0, 0x0059_ce80, 0x004a_e700, 0x0040_3550])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let caster = e.mem.alloc(0x3b0);
            let body = filter_object(e, c.word(0) != 0);
            e.mem.set_u32(caster + 0x3a0, body);
            e.register(0x0043_b4f0, |e, a| {
                e.mem.set_u32(a[1], 0x25);
                a[1].into_ret()
            });
            e.register(0x0059_ce80, |e, a| {
                e.mem.set_u32(a[0], a[1] << 16 | 0x25);
                Ret::default()
            });
            vec![caster, 0x7ab]
        })
        .run()
        .assert_same();
}
#[test]
fn apply_filter() {
    Diff::new(entry!(0x0062_6cb0, melee_casters::apply_filter(Ptr, u32)))
        .family(&HAVOK)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[0x004a_e700, 0x0040_3550])
        .inputs(&[Input::Flag])
        .setup(|e, c| vec![filter_object(e, c.word(0) != 0), 0x8000_0042])
        .run()
        .assert_same();
}
#[test]
fn write_proxy_filter() {
    Diff::new(entry!(
        0x0062_6d00,
        melee_casters::write_proxy_filter(Ptr, u32)
    ))
    .family(&HAVOK)
    .goes_by_address(&[0x0040_3550])
    .inputs(&[Input::Word])
    .setup(|e, c| {
        filter_object(e, true);
        vec![e.mem.alloc(32), c.word(0)]
    })
    .run()
    .assert_same();
}
