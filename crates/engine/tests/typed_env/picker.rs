use super::*;
use env::picker;

// Exercise the real inline contact copy, ray predicates and result selection.
// Supply deterministic physics hits through the world and shape callbacks.
#[test]
fn pick() {
    Diff::new(entry!(0x0063_1d60,picker::pick(Ptr,Ptr,Ptr,f32,Ptr,Ptr)->u32))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0040_1170,
            0x0040_4eb0,
            0x0040_4ee0,
            0x0040_8d60,
            0x0043_9e90,
            0x0043_b230,
            0x0043_b4d0,
            0x0043_b4f0,
            0x0043_b540,
            0x0043_d4d0,
            0x0044_edb0,
            0x0045_6610,
            0x0045_86d0,
            0x0045_87d0,
            0x0045_8a10,
            0x0045_8b30,
            0x0045_8b50,
            0x0045_bb20,
            0x0046_0140,
            0x0046_f070,
            0x0047_c860,
            0x004a_3a70,
            0x004a_3bc0,
            0x004a_3d20,
            0x004a_3e00,
            0x004a_3f40,
            0x004a_3f70,
            0x004a_3fb0,
            0x004a_46b0,
            0x004b_2780,
            0x004b_5820,
            0x004b_59f0,
            0x004b_5a80,
            0x004f_1540,
            0x0050_0940,
            0x0056_09f0,
            0x0056_d340,
            0x0056_f930,
            0x0062_0ff0,
            0x0062_11b0,
            0x0062_1210,
            0x0062_1290,
            0x0062_1440,
            0x0062_7920,
            0x0062_a2d0,
            0x0062_aea0,
            0x0062_b0a0,
            0x0063_0b40,
            0x0063_2b40,
            0x0063_2c30,
            0x0063_2c60,
            0x0063_2ca0,
            0x0063_2ce0,
            0x0063_2d00,
            0x0063_2d20,
            0x0063_2d40,
            0x0063_2df0,
            0x0080_7770,
            0x008c_71b0,
            0x0093_06d0,
            0x0096_11e0,
            0x0096_8670,
            0x00c7_f690,
            0x00c9_eba0,
            0x00ca_bad0,
            0x00e9_8f20,
            0x00e9_8fa0,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
            Input::Of(&[0x3e80_0000, 0x3f80_0000, 0x7f80_0123]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, c| {
            let mode = c.word(0);
            let fraction = c.word(1);
            let has_pick = c.word(2);
            let limit = c.word(3);
            let caster = e.mem.alloc(12);
            let phantom = e.mem.alloc(32);
            let start = e.mem.alloc(16);
            let direction = e.mem.alloc(16);
            let distance = e.mem.alloc(8);
            let world = e.mem.alloc(4);
            let shape = e.mem.alloc(4);
            let table = e.mem.alloc(0x200);
            let reference = e.mem.alloc(0x80);
            let alternative = e.mem.alloc(0x80);
            let node = e.mem.alloc(0x80);
            let collidable = e.mem.alloc(0x40);
            let group = e.mem.alloc(64);
            let hits = e.mem.alloc(0xe0);
            let result = e.mem.alloc(32);
            let enabled = e.mem.alloc(4);
            let transform = e.mem.alloc(64);
            for page in [
                0x0101_2000,
                0x0101_3000,
                0x0101_6000,
                0x011c_a000,
                0x011c_c000,
                0x011d_8000,
                0x011d_e000,
            ] {
                e.map(page, 4096);
            }
            e.set_global(0x0101_2070, 1.0f64);
            e.mem.set_f32(0x0101_6970, f32::MAX);
            e.mem.set_f32(0x0101_3ea4, 0.01);
            e.mem.set_u32(distance, 0xdead_beef);
            e.mem.set_u8(distance + 4, 0xff);
            e.mem.set_f32(direction, 1.0);
            e.mem.set_u32(0x011c_a240, 0x7700);
            e.mem
                .set_u32(0x011d_ea3c, if mode == 4 { reference } else { 0 });
            for setting in [0x011c_c61c, 0x011c_c644, 0x011c_c668] {
                e.mem.set_u32(setting, limit);
            }
            e.mem.set_u8(enabled, u8::from(mode >= 7));
            if mode != 1 {
                e.mem.set_u32(caster, phantom);
            }
            for obj in [reference, alternative, shape, world] {
                e.mem.set_u32(obj, table);
            }
            e.mem.set_u32(table + 0x1d0, 0x0f01_9910);
            e.mem.set_u32(table + 0x100, 0x0f01_9920);
            e.mem.set_u32(table + 0x20, 0x0f01_9930);
            e.mem.set_u32(table + 0xc8, 0x0f01_9940);
            e.mem.set_u32(collidable, shape);
            e.mem.set_u32(hits + 0x48, collidable);
            e.mem.set_u32(hits + 0xb8, collidable);
            e.register_double(0x0f01_9910, move |_, _| node.into_ret());
            e.register_double(0x0f01_9920, |_, _| 0u32.into_ret());
            e.register_double(0x0f01_9930, move |e, a| {
                e.mem.set_u32(a[3] + 16, fraction);
                Ret::default()
            });
            e.register_double(0x0f01_9940, move |e, a| {
                e.mem.set_u8(a[1] + 0xac, u8::from(mode == 9));
                Ret::default()
            });
            for address in [
                0x0040_4eb0,
                0x0040_4ee0,
                0x00e9_8f20,
                0x00e9_8fa0,
                0x0062_11b0,
                0x0062_1290,
                0x004a_3f10,
                0x00c9_eba0,
                0x00ca_bad0,
                0x004b_2780,
                0x00c7_f690,
                0x004a_3d20,
                0x0062_a2d0,
                0x0045_8a10,
                0x0062_aea0,
                0x0062_7920,
                0x0062_b0a0,
                0x0063_0b40,
                0x004a_3f70,
                0x0056_d340,
                0x004a_3f40,
                0x004a_3fb0,
                0x004a_3bc0,
                0x00c8_2870,
                0x0056_df00,
                0x004a_3c20,
                0x004a_3e00,
                0x0045_bb20,
                0x0043_9e90,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            e.register_double(0x004f_1540, move |_, _| u32::from(mode != 0).into_ret());
            e.register_double(0x0062_1440, move |_, _| {
                if mode == 2 { 0 } else { world }.into_ret()
            });
            let count = if mode < 4 {
                0
            } else if mode == 8 {
                2
            } else {
                1
            };
            e.register_double(0x0062_0ff0, move |e, a| {
                e.mem.set_u32(a[0] + 0x14, count);
                a[0].into_ret()
            });
            e.register_double(0x0062_1210, move |e, a| {
                e.mem.set_u8(a[1], u8::from(count > 0));
                a[1].into_ret()
            });
            e.register_double(0x0056_09f0, |e, a| u32::from(e.mem.u8(a[0])).into_ret());
            e.register_double(0x0040_8d60, move |_, _| enabled.into_ret());
            e.register_double(0x0043_d4d0, |_, a| a[0].into_ret());
            e.register_double(0x0080_7770, move |_, a| (hits + a[1] * 0x70).into_ret());
            e.register_double(0x004b_5820, move |_, _| node.into_ret());
            e.register_double(0x0056_f930, move |_, a| {
                if a[0] == node { reference } else { alternative }.into_ret()
            });
            e.register_double(0x004b_59f0, move |_, _| {
                if mode == 5 { 0 } else { group }.into_ret()
            });
            e.register_double(0x0043_b4d0, move |_, _| {
                if mode == 6 { 4u32 } else { 2u32 }.into_ret()
            });
            e.register_double(0x004b_4f00, move |_, _| transform.into_ret());
            e.register_double(0x0043_b4f0, |e, a| {
                e.mem.set_u32(a[1], 0x70001);
                a[1].into_ret()
            });
            e.register_double(0x0050_0940, move |_, _| result.into_ret());
            e.register_double(0x0044_edb0, move |_, _| has_pick.into_ret());
            e.register_double(0x0096_8670, move |_, _| result.into_ret());
            e.register_double(0x0045_8b50, move |_, _| result.into_ret());
            e.register_double(0x0047_c860, |_, _| 3.5f32.into_ret());
            e.register_double(0x0045_86d0, |_, _| 4.0f32.into_ret());
            e.register_double(0x0045_87d0, |_, a| f32::from_bits(a[0]).sqrt().into_ret());
            e.register_double(0x004a_3a70, |e, a| {
                e.mem.set_u32(a[0] + 20, 0);
                a[0].into_ret()
            });
            e.register_double(0x004b_5a80, |_, _| 0x2345u32.into_ret());
            vec![
                caster,
                start,
                direction,
                10f32.to_bits(),
                distance,
                distance + 4,
            ]
        })
        .goes_by_address(&[0x004a_3c20, 0x004a_3f10, 0x004b_4f00])
        .run()
        .assert_same();
}
