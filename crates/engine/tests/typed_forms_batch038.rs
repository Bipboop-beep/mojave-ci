use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::forms::creature;

const LEVEL: Input = Input::Of(&[0, 1, 3, 0x7fff, 0x8000, 0xffff, 0x10002]);
const FACTOR: Input = Input::Of(&[0x3fc0_0000, 0xbfe0_0000, 0x7f80_1234, 0x7f80_0000]);
const LEVEL_CALLS: &[u32] = &[0x0046_1560, 0x0047_ded0];

fn creature_data(e: &mut Engine, level: u32, factor: u32) -> u32 {
    let base = e.mem.alloc(0x180);
    e.mem.set_u8(base + 0x12d, 254);
    e.mem.set_u32(base + 0xb4, 0x8001_ffff);
    let setting = e.mem.alloc(4);
    e.mem.set_u32(setting, factor);
    e.register_double(0x0046_1560, move |_, _| (level != 0).into_ret());
    e.register_double(0x0047_ded0, move |_, _| level.into_ret());
    e.register_double(0x0040_3e20, move |_, _| setting.into_ret());
    base
}

#[test]
fn creature_health_and_fatigue_wrap_at_sixteen_bits() {
    Diff::new(entry!(0x005f_8e90,creature::health(Ptr)->u32))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(LEVEL_CALLS)
        .inputs(&[LEVEL])
        .setup(|e, c| vec![creature_data(e, c.word(0), 0) + 0xb0])
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_8f10,creature::fatigue(Ptr)->u16))
        .goes_by_address(LEVEL_CALLS)
        .goes_by_address(&[0x004a_8ae0])
        .inputs(&[LEVEL])
        .setup(|e, c| {
            e.register_double(0x004a_8ae0, |_, _| 0x1234_abceu32.into_ret());
            vec![creature_data(e, c.word(0), 0) + 0x30]
        })
        .run()
        .assert_same();
}

#[test]
fn creature_skill_chops_and_wraps_the_level_bonus() {
    Diff::new(entry!(0x005f_8f70,creature::combat_skill(Ptr)->u8))
        .goes_by_address(LEVEL_CALLS)
        .goes_by_address(&[0x0040_3e20])
        .inputs(&[LEVEL, FACTOR])
        .setup(|e, c| vec![creature_data(e, c.word(0), c.word(1))])
        .run()
        .assert_same();
}

#[test]
fn creature_damage_uses_cached_hand_to_hand_state_or_queries_model() {
    Diff::new(entry!(0x005f_8d70,creature::attack_damage(Ptr)->u16))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(LEVEL_CALLS)
        .goes_by_address(&[
            0x0040_3e20,
            0x0084_3150,
            0x0045_16b0,
            0x0047_ff30,
            0x00ec_62c0,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Of(&[0, 3, 0xffff]),
            FACTOR,
        ])
        .setup(|e, c| {
            let mode = c.word(0);
            let base = creature_data(e, c.word(1), c.word(2));
            let part = base + 0x10c;
            e.mem.set_u8(
                part + 0x50,
                match mode {
                    0 => 0,
                    1 => 1,
                    _ => 255,
                },
            );
            let table = e.mem.alloc(0x18);
            e.mem.set_u32(part - 0x30, table);
            e.mem.set_u32(table + 0x14, 0x00ab_3200);
            for address in [0x011c_b6a0, 0x011c_3f2c] {
                e.map(address, 4);
                e.set_global::<u32>(address, base);
            }
            let list = e.mem.alloc(8);
            if mode == 6 {
                e.mem.set_u32(list, 1);
            }
            e.register_double(0x0084_3150, move |_, _| (mode != 2).into_ret());
            e.register_double(0x0045_16b0, move |_, _| (mode == 3).into_ret());
            e.register_double(0x00ab_3200, |_, _| 0x5000u32.into_ret());
            e.register_double(0x0060_0700, move |_, _| {
                if mode == 4 { 0 } else { list }.into_ret()
            });
            e.register_double(0x0047_ff30, |_, _| 0x1234_fffeu32.into_ret());
            e.register_double(0x00ec_62c0, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
                (engine_core::x87::fistp_chop64(value) as u64).into_ret()
            });
            vec![part]
        })
        .run()
        .assert_same();
}

#[test]
fn creature_sound_can_be_local_absent_or_inherited() {
    Diff::new(entry!(0x005f_92d0,creature::pick_sound(Ptr,u32)->u32))
        .family(&engine_typed::forms::FORMS)
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[0x0047_6be0])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[2, 22, u32::MAX])])
        .setup(|e, c| {
            let base = e.mem.alloc(0x160);
            let parent = e.mem.alloc(0x160);
            let sounds = e.mem.alloc(0x58);
            let node = e.mem.alloc(8);
            let item = e.mem.alloc(8);
            e.mem.set_u32(item, 0x1234);
            e.mem.set_u8(item + 4, 100);
            e.mem.set_u32(node, item);
            e.mem.set_u32(sounds + 8, node);
            let owner = if c.word(0) == 3 {
                e.mem.set_u32(base + 0x128, parent);
                parent
            } else {
                base
            };
            if c.word(0) != 0 {
                e.mem.set_u32(owner + 0x34, 0x100);
            }
            if c.word(0) >= 2 {
                e.mem.set_u32(owner + 0x128, sounds);
            }
            e.map(0x011c_4b4c, 4);
            e.mem.set_u32(0x011c_4b4c, 1);
            e.register_double(0x0047_6be0, |_, _| 30u32.into_ret());
            vec![base, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn creature_humanoid_kind_uses_low_byte() {
    Diff::new(entry!(0x005f_bf20,creature::is_humanoid(Ptr)->bool))
        .goes_by_address(&[0x0059_f3a0])
        .inputs(&[Input::Of(&[0, 2, 3, 4, 5, 6, 7, 8, 255, 0x103])])
        .setup(|e, c| {
            let kind = c.word(0);
            e.register_double(0x0059_f3a0, move |_, _| kind.into_ret());
            vec![e.mem.alloc(0x160)]
        })
        .run()
        .assert_same();
}

#[test]
fn creature_save_orders_references_and_quiets_only_float_fields() {
    const CALLS: &[u32] = &[
        0x0048_55a0,
        0x0048_7010,
        0x0048_91d0,
        0x0048_d330,
        0x0047_bd70,
        0x0047_cac0,
        0x0047_7f20,
        0x0048_3710,
        0x0048_5e20,
        0x0048_58f0,
        0x0048_5910,
        0x005f_03a0,
        0x0048_5680,
    ];
    Diff::new(entry!(0x005f_7c20, creature::save(Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(CALLS)
        .goes_by_address(&[0x0040_1500, 0x0046_1580, 0x005f_9100, 0x005f_91d0])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            let base = e.mem.alloc(0x160);
            let table = e.mem.alloc(0x18c);
            e.mem.set_u32(base, table);
            let target = if c.word(0) & 1 != 0 { base } else { 0 };
            e.mem.set_u32(base + 0xc, 0x1234);
            for offset in [0x14c, 0x158] {
                e.mem.set_u32(base + offset, target);
            }
            for offset in [0x134, 0x13c, 0x138, 0x148, 0x154] {
                e.mem.set_u32(base + offset, 0x7f80_1234);
            }
            for (slot, at) in [(0x188, 0x00ab_3300), (0x180, 0x00ab_3400)] {
                e.mem.set_u32(table + slot, at);
                e.register_double(at, move |_, _| target.into_ret());
            }
            for &at in CALLS {
                e.register_double(at, |_, _| Ret::default());
            }
            e.register_double(0x0048_9ba0, |_, _| Ret::default());
            let swap = c.word(1);
            let local = c.word(0) & 2;
            e.register_double(0x0040_1500, move |_, _| swap.into_ret());
            e.register_double(0x0046_1580, move |_, _| local.into_ret());
            for at in [0x005f_9100, 0x005f_91d0] {
                e.register_double(at, move |_, _| target.into_ret());
            }
            vec![base]
        })
        .run()
        .assert_same();
}
