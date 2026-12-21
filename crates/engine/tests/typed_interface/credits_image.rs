use engine_core::{
    abi::RetVal,
    entry,
    typed::{
        diff::{Diff, Input},
        leaf,
    },
    Ptr, Ret,
};
use engine_typed::interface::credits_image;

#[test]
fn image_builds_quad_and_attaches_material_with_each_justification() {
    Diff::new(entry!(0x0076_0cf0,credits_image::create_image(Ptr,u32,i32,i32,f32)->u32))
        .family(&leaf::LEAVES)
        .goes_by_address(&[
            0x0040_1000,
            0x0040_1050,
            0x00aa_1070,
            0x0045_2dc0,
            0x00aa_13e0,
            0x00a5_ecb0,
            0x0043_91c0,
            0x0049_ed90,
            0x0043_9410,
            0x00a7_4410,
            0x0076_13f0,
            0x0043_8170,
            0x00a5_b950,
            0x0043_81b0,
            0x00a5_fd70,
            0x00bb_7c30,
            0x00bb_7a10,
            0x0082_1600,
            0x00a7_5650,
            0x0045_34f0,
            0x0053_7b10,
            0x00a7_ee30,
            0x00b5_7e30,
        ])
        .inputs(&[
            Input::Of(&[0, 2, 4]),
            Input::Of(&[51, 0xffff_ffcd, 0x8000_0000]),
            Input::Of(&[0, 0x3f00_0000, 0x7f80_1234]),
            Input::Flag,
        ])
        .setup(|e, c| {
            e.map(0x0101_3000, 4096);
            e.set_global(0x0101_3ea4, 0.01f32);
            let menu = e.mem.alloc(0x80);
            let name = e.mem.alloc(4);
            e.mem.set_u32(name, 0x7777);
            e.mem.set_u32(menu + 0x44, c.word(0));
            e.mem.set_u32(menu + 0x48, 100);
            e.mem.set_u32(menu + 0x4c, (-40i32).cast_unsigned());
            quad_fixture(e, c.word(3) != 0);
            e.register_double(0x0076_13f0, |_, a| a[0].into_ret());
            vec![menu, name, c.word(1), 20, c.word(2)]
        })
        .run()
        .assert_same();
}

fn quad_fixture(e: &mut engine_core::Engine, fail: bool) -> u32 {
    let table = e.mem.alloc(0xec);
    e.mem.set_u32(table + 0xdc, 0x00ff_b000);
    let vertices = e.mem.alloc(48);
    let uv = e.mem.alloc(32);
    let indices = e.mem.alloc(12);
    e.register_double(0x0040_1000, move |_, a| {
        if a[0] == 48 {
            vertices.into_ret()
        } else {
            uv.into_ret()
        }
    });
    e.register_double(0x00aa_1070, move |_, _| indices.into_ret());
    e.register_double(0x0045_2dc0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        a[0].into_ret()
    });

    e.register_double(0x00aa_13e0, move |e, a| {
        if fail && a[0] != 0xac {
            return Ret::default();
        }
        let block = e.mem.alloc(a[0]);
        e.mem.set_u32(block, table);
        block.into_ret()
    });
    for address in [
        0x00a5_ecb0,
        0x0043_91c0,
        0x00a7_4410,
        0x00bb_7c30,
        0x00a7_5650,
        0x0043_8170,
    ] {
        e.register_double(address, |_, a| a[0].into_ret());
    }
    for address in [
        0x0040_1050,
        0x004b_c1f0,
        0x0049_ed90,
        0x0043_9410,
        0x00ff_b000,
        0x0040_6d00,
        0x00a5_b950,
        0x0043_81b0,
        0x00bb_7a10,
        0x0082_1600,
        0x004b_c450,
        0x0045_34f0,
        0x00a7_ee30,
        0x00b5_7e30,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.register_double(0x00a5_fd70, |_, _| 0x5500u32.into_ret());
    e.register_double(0x0053_7b10, |_, _| 0x5600u32.into_ret());
    table
}

#[test]
fn fader_creation_handles_existing_nodes_both_roots_and_zero_duration() {
    use engine_typed::interface::faders;
    Diff::new(entry!(0x0070_0960, faders::create(Ptr, i32, f32, bool)))
        .family(&leaf::LEAVES)
        .family(&engine_typed::interface::INTERFACE)
        .goes_by_address(&[
            0x0040_4eb0,
            0x0040_4ee0,
            0x0096_11e0,
            0x0066_b0d0,
            0x0045_7d70,
            0x0040_1000,
            0x0040_1050,
            0x00aa_1070,
            0x004d_c1f0,
            0x004d_c200,
            0x0045_2dc0,
            0x00aa_13e0,
            0x00a5_ecb0,
            0x0043_8170,
            0x00a5_b950,
            0x0043_81b0,
            0x0043_91c0,
            0x0049_ed90,
            0x0043_9410,
            0x00a7_4410,
            0x0040_37b0,
            0x0040_6f60,
            0x00a5_fd70,
            0x0063_3c90,
            0x00bb_7c30,
            0x00bb_7a10,
            0x008c_c6d0,
            0x0082_1600,
            0x00b5_7e30,
            0x0053_7b10,
            0x00a7_ee30,
            0x00a5_a040,
            0x0043_d410,
            0x00a5_9c60,
            0x0045_cec0,
            0x0040_37d0,
        ])
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 0x3f00_0000, 0x7f80_1234]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, c| {
            for page in [0x011d_8000, 0x011d_e000, 0x0101_1000, 0x0101_2000] {
                e.map(page, 4096);
            }
            e.set_global(0x0101_1588, 0.5f64);
            e.set_global(0x0101_2060, 0.0f64);
            e.set_global(0x011d_ea10, 0xaa00u32);
            let manager = e.mem.alloc(8);
            let below = e.mem.alloc(4);
            let above = e.mem.alloc(4);
            let table = quad_fixture(e, false);
            e.mem.set_u32(table + 0xe8, 0x00ff_b010);
            e.mem.set_u32(manager, below);
            e.mem.set_u32(manager + 4, above);
            e.mem.set_u32(below, table);
            e.mem.set_u32(above, table);
            let slot = 0x011d_8844;
            e.mem.set_u8(slot, c.word(3) as u8);
            e.mem.set_u32(slot + 4, 0x8200);
            e.mem.set_u8(slot + 8, u8::from(c.word(0) == 1));
            e.mem
                .set_u32(slot + 16, if c.word(0) == 0 { 0 } else { 0x8877 });
            for (addr, eax) in [
                (0x004d_c1f0, 1921u32),
                (0x004d_c200, 1081),
                (0x0096_11e0, above),
            ] {
                e.register_double(addr, move |_, _| eax.into_ret());
            }
            for addr in [
                0x0040_4eb0,
                0x0040_4ee0,
                0x00ff_b010,
                0x0045_7d70,
                0x0040_37b0,
                0x008c_c6d0,
                0x00a5_a040,
                0x0043_d410,
                0x00a5_9c60,
                0x0045_cec0,
                0x0040_37d0,
            ] {
                e.register_double(addr, |_, _| Ret::default());
            }
            for addr in [0x0063_3c90, 0x0066_b0d0] {
                e.register_double(addr, |e, a| {
                    e.mem.set_u32(a[0], a[1]);
                    a[0].into_ret()
                });
            }
            e.register_double(0x0040_6f60, |e, a| {
                e.mem.set_u32(a[0], 0x7110);
                Ret::default()
            });
            vec![manager, 1, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}
