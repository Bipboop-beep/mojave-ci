use engine_core::{
    entry,
    typed::{
        diff::{Diff, Input},
        leaf,
    },
    Ptr, Ret,
};
use engine_typed::{cell_refs, dispatch, interface, scene};

#[test]
fn dump_promotes_float_fields_and_observes_count_changes() {
    Diff::new(entry!(0x0070_0350, interface::packing::dump_info(Ptr)))
        .family(&leaf::LEAVES)
        .family(&dispatch::DISPATCH)
        .family(&scene::SCENE)
        .family(&cell_refs::CELL_REFS)
        .goes_by_address(&[0x0070_0300, 0x0070_3c00])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, c| {
            let packer = e.mem.alloc(16);
            e.register_double(0x0070_0300, |e, a| Ret {
                eax: e.mem.u32(a[0] + 0x20),
                ..Ret::default()
            });
            let slots = e.mem.alloc(8);
            e.mem.set_u32(packer + 4, slots);
            e.mem.set_u16(packer + 10, c.word(0) as u16);
            for i in 0..2 {
                let entry = e.mem.alloc(28);
                let tile = e.mem.alloc(48);
                let parent = e.mem.alloc(36);
                let node = e.mem.alloc(100);
                e.mem.set_u32(slots + 4 * i, entry);
                e.mem.set_u32(entry + 24, tile);
                e.mem.set_u32(tile + 40, parent);
                e.mem.set_u32(tile + 44, node);
                e.mem.set_u32(tile + 32, 0x5100 + i);
                e.mem.set_u32(parent + 32, 0x6200 + i);
                e.mem.set_u32(node + 88, 0x8000_0000);
                e.mem.set_u32(node + 96, 0x7f80_0042);
                for j in 0..6 {
                    e.mem
                        .set_u32(entry + 4 * j, (i as f32 - 2.25 * j as f32).to_bits());
                }
            }
            let shorten = c.word(1) != 0;
            e.register_double(0x0070_3c00, move |e, args| {
                if shorten && args[0] == 0x0106_e820 {
                    e.mem.set_u16(packer + 10, 1);
                }
                Ret::default()
            });
            vec![packer]
        })
        .run()
        .assert_same();
}

#[test]
fn hud_constructor_reloads_the_shader_after_initializing_the_map() {
    use interface::packing::{construct_hud, HudEffects};
    Diff::new(entry!(
        0x007f_7610,
        construct_hud(Ptr<HudEffects>) -> Ptr<HudEffects>
    ))
    .family(&leaf::LEAVES)
    .family(&interface::INTERFACE)
    .family(&engine_typed::game_update::GAME_UPDATE)
    .goes_by_address(&[
        0x0063_3c90,
        0x0040_1000,
        0x00b8_a9e0,
        0x00b8_ab10,
        0x0066_b0d0,
    ])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.map(0x011f_4000, 4096);
        e.map(0x011d_b000, 4096);
        e.set_global(0x011f_4980, 0x7f80_1234u32);
        e.set_global(0x011f_4984, 0x8000_0000u32);
        e.set_global(0x011d_b260, 0x7f80_1234u32);
        e.set_global(0x011d_b23c, 0x8000_0000u32);
        e.set_global(0x011d_b204, 0xbf00_0000u32);
        let hud = e.mem.alloc(0x64);
        let params = e.mem.alloc(0x88);
        let other = e.mem.alloc(0x88);
        for ptr in [params, other] {
            e.mem.set_u32(ptr + 0x54, u32::MAX);
        }
        let block = if c.word(0) != 0 { params } else { 0 };
        let replace = block == 0 || c.word(1) != 0;
        e.register_double(0x0040_1000, move |_, _| Ret {
            eax: block,
            ..Ret::default()
        });
        e.register_double(0x00b8_a9e0, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register_double(0x00b8_ab10, move |e, _| {
            if replace {
                e.mem.set_u32(hud + 0x50, other);
            }
            Ret::default()
        });
        for address in [0x0063_3c90, 0x0066_b0d0] {
            e.register_double(address, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
        }
        vec![hud]
    })
    .run()
    .assert_same();
}
