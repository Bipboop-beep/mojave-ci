use engine_core::{
    abi::RetVal,
    entry,
    typed::{
        diff::{Diff, Input},
        leaf,
    },
    Ptr, Ret,
};
use engine_typed::interface::{
    self,
    credits_root::{initialize, Credits},
};

#[test]
fn localized_files_short_reads_and_formatted_lines() {
    Diff::new(entry!(0x0075_fb90, initialize(Ptr<Credits>)))
        .family(&leaf::LEAVES)
        .family_with_doubles(&interface::INTERFACE)
        .goes_by_address(&[
            0x0087_7720,
            0x0048_39c0,
            0x00ec_43fb,
            0x00a2_4180,
            0x00ec_61c0,
            0x004b_7220,
            0x004b_7650,
            0x0040_6d50,
            0x0040_6d30,
            0x00b0_0260,
            0x00af_fc60,
            0x00af_f240,
            0x0040_1000,
            0x0046_2d80,
            0x0040_1030,
            0x00aa_13e0,
            0x00a5_ecb0,
            0x0066_b0d0,
            0x0044_0460,
            0x004b_c3f0,
            0x0056_c7f0,
            0x0043_91c0,
            0x0049_ed90,
            0x0043_9410,
            0x005b_d5b0,
            0x005b_d5c0,
            0x0040_37b0,
            0x0040_37f0,
            0x0040_37d0,
            0x00ec_a6d3,
            0x0040_6f60,
            0x0043_8170,
            0x0043_81b0,
            0x00a1_2460,
            0x00ec_62c0,
            0x00b5_7e30,
            0x00a2_9680,
            0x0043_d410,
            0x00a5_9c60,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let mode = c.word(0);
            let source = c.word(1);
            for page in [
                0x011d_e000,
                0x011c_3000,
                0x0107_2000,
                0x0101_1000,
                0x0101_e000,
            ] {
                e.map(page, 4096);
            }
            e.set_global(0x0101_1590, 2.0f64);
            e.set_global(0x0101_e568, 255.0f64);
            e.set_global(0x0107_2438, -25.5f32);
            e.set_global(0x0107_24e8, 0x6174_6144u32);
            e.set_global(0x011d_ea0c, 0x9911u32);
            e.set_global(0x011c_3f3c, 0x3300u32);
            let menu = e.mem.alloc(0x80);
            for offset in (0x30..0x80).step_by(4) {
                e.mem.set_u32(menu + offset, 0);
            }
            let player = e.mem.alloc(4);
            let parent = e.mem.alloc(4);
            let vtable = e.mem.alloc(0x4a4);
            e.mem.set_u32(player, vtable);
            e.mem.set_u32(parent, vtable);
            e.set_global(0x011d_ea3c, player);
            for (slot, target) in [
                (0x4a0, 0x00ff_a100),
                (0xdc, 0x00ff_a200),
                (0x40, 0x00ff_a300),
                (0x28, 0x00ff_a400),
            ] {
                e.mem.set_u32(vtable + slot, target);
            }
            let contents: &[u8] = match mode {
                3 => b"* comment\r\n\r\n<F 2><J C><X +12><Y -05>Text\r\n",
                4 => b"<C 100 200 050 255><B sky><I 0050 0020 127 art>\r\n",
                5 => b"<X -09><Y +01><J R><Q><X 42><Y 12>Last\r\n",
                _ => b"Line\r\n",
            };
            e.register_double(0x00a2_4180, move |_, a| {
                u32::from((mode == 2 && a[1] == 0x1d) || (mode == 3 && a[1] == 0x9d)).into_ret()
            });
            e.register_double(0x0052_6ac0, move |_, _| Ret {
                st0: if mode == 4 { 2.0 } else { f64::NAN },
                ..Ret::default()
            });
            e.register_double(0x00b0_0260, move |e, a| {
                e.mem.set_u32(a[0], vtable);
                a[0].into_ret()
            });
            let mut first = None;
            e.register_double(0x00af_fc60, move |_, a| {
                let base = *first.get_or_insert(a[0]);
                let index = (a[0] - base) / 0x158;
                u32::from(match index {
                    0 => source < 2,
                    2 => source == 1,
                    3 => source == 3,
                    _ => false,
                })
                .into_ret()
            });
            e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0] + 4).into_ret());
            e.register_double(0x0046_2d80, move |e, a| {
                for (i, &byte) in contents.iter().enumerate() {
                    e.mem.set_u8(a[1] + i as u32, byte);
                }
                (a[2] - u32::from(mode == 1)).into_ret()
            });
            e.register_double(0x0040_1030, |e, a| {
                e.mem.free(a[0]);
                Ret::default()
            });
            e.register_double(0x00aa_13e0, move |e, a| {
                let block = e.mem.alloc(a[0]);
                e.mem.set_u32(block, vtable);
                block.into_ret()
            });
            e.register_double(0x0066_b0d0, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                a[0].into_ret()
            });
            for addr in [0x00a5_ecb0, 0x0043_91c0, 0x0043_8170] {
                e.register_double(addr, |_, a| a[0].into_ret());
            }
            e.register_double(0x0075_9450, |_, _| Ret {
                st0: 13.5,
                ..Ret::default()
            });
            for (addr, eax) in [
                (0x00ff_a100, u32::from(mode == 5)),
                (0x00ff_a300, u32::from(mode != 0)),
                (0x00ff_a400, contents.len() as u32),
                (0x0056_c7f0, parent),
                (0x00ec_62c0, 13),
                (0x00ec_a6d3, 21),
                (0x0076_0cf0, 0x2222),
                (0x00a1_2460, 0x3333),
                (0x005b_d5c0, 0x4444),
                (0x004b_7650, 0x5555),
            ] {
                e.register_double(addr, move |_, _| eax.into_ret());
            }
            for addr in [
                0x0087_7720,
                0x0048_39c0,
                0x00ec_43fb,
                0x00ec_61c0,
                0x004b_7220,
                0x0040_6d50,
                0x0040_6d30,
                0x00af_f240,
                0x0044_0460,
                0x004b_c3f0,
                0x004a_0370,
                0x004a_03c0,
                0x0049_ed90,
                0x0043_9410,
                0x005b_d5b0,
                0x0040_37b0,
                0x0040_37f0,
                0x0040_37d0,
                0x0040_6f60,
                0x0043_81b0,
                0x00b5_7e30,
                0x00a2_9680,
                0x0043_d410,
                0x00a5_9c60,
                0x00ff_a200,
                0x0076_14c0,
                0x004b_c1f0,
            ] {
                e.register_double(addr, |_, _| Ret::default());
            }
            vec![menu]
        })
        .goes_by_address(&[0x0052_6ac0])
        .run()
        .assert_same();
}
