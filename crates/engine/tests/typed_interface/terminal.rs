use engine_core::{
    entry,
    extend::{Hook, Owner, SiteSlot},
    typed::{
        diff::{Diff, Input},
        leaf,
    },
    Engine, Ptr, Ret,
};
use engine_typed::{extra_data, game_update, interface::terminal, magic, multibound, scripts, sky};

fn model_override(e: &mut Engine, words: &[u32]) -> Option<u32> {
    assert!(words.is_empty());
    // The replacement can clear the cached model or supply one before returning.
    let model = e.mem.u32(0x011a_0bb4);
    e.mem.set_u32(0x011d_b63c, model);
    Some(model)
}

#[test]
fn initialize_loads_or_reuses_models_and_honors_set_terminal_model() {
    const CALLS: &[u32] = &[
        0x0044_7080,
        0x004b_7660,
        0x0043_8170,
        0x0043_81b0,
        0x0043_b4a0,
        0x00a5_9c60,
        0x0043_fa80,
        0x0043_f850,
        0x0043_f8d0,
        0x00a7_1b70,
        0x004d_c200,
        0x004d_c1f0,
        0x0057_dd70,
        0x00a6_faf0,
        0x00aa_13e0,
        0x00a7_12f0,
        0x0071_2e60,
        0x0071_33b0,
        0x0073_3fd0,
        0x007f_c2d0,
        0x007f_9010,
        0x004d_c540,
        0x00a5_b230,
        0x0043_91c0,
        0x0043_9410,
        0x007f_d620,
        0x0043_c490,
        0x00b5_ca70,
        0x007f_f960,
        0x007f_ae70,
        0x00b4_dec0,
        0x0071_8b60,
        0x0071_9060,
        0x007f_7fb0,
        0x007f_9050,
        0x0066_b0d0,
        0x007f_c150,
    ];
    Diff::new(entry!(0x007f_eeb0, terminal::initialize(Ptr)))
        .family(&leaf::LEAVES)
        .family_with_doubles(&game_update::GAME_UPDATE)
        .family(&extra_data::EXTRA_DATA)
        .family(&magic::MAGIC)
        .family(&multibound::MULTIBOUND)
        .family(&scripts::SCRIPTS)
        .family(&sky::SKY)
        .goes_by_address(CALLS)
        .goes_by_address(&[0x0070_7b50])
        .goes_by_address(&[0x0045_c670])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Flag,
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, c| {
            // The translated world getter dispatches a leaf that the native getter inlines.
            e.register_double(0x0045_c670, |e, _| Ret {
                eax: e.mem.u32(0x011d_eb7c),
                ..Default::default()
            });
            for page in [
                0x011d_b000,
                0x011d_e000,
                0x011a_0000,
                0x011c_3000,
                0x011f_9000,
                0x0120_3000,
                0x0101_6000,
                0x0101_d000,
                0x0102_1000,
                0x0102_3000,
                0x0105_5000,
                0x0107_8000,
            ] {
                e.map(page, 4096);
            }
            for (address, value) in [
                (0x011d_b674, 2.0),
                (0x011d_b65c, 8.0),
                (0x011d_b614, 3.0),
                (0x011d_b62c, 4.0),
                (0x0120_3144, 5.0),
                (0x0120_3150, 90.0),
                (0x011d_b5ec, 0.5),
            ] {
                e.mem.set_f32(address + 4, value);
            }
            e.mem.set_f32(0x0105_59cc, 1.57);
            e.mem.set_f64(0x0101_de30, 0.75);
            e.mem.set_f32(0x0101_6264, 0.75);
            e.mem.set_f64(0x0102_3128, std::f64::consts::PI / 180.0);
            e.mem.set_f64(0x0102_1928, 3.0);
            e.mem.set_f32(0x0107_8bb0, 30490.0);
            let menu = e.mem.alloc(0xf0);
            let model = e.mem.alloc(0x100);
            let root = e.mem.alloc(0x80);
            let table = e.mem.alloc(0x104);
            let named = e.mem.alloc(4);
            let child = e.mem.alloc(4);
            let bound = e.mem.alloc(0x10);
            let world = e.mem.alloc(4);
            for node in [model, world, named, child] {
                e.mem.set_u32(node, table);
            }
            e.mem.set_u32(model + 0x20, bound);
            e.mem.set_f32(bound + 0xc, 10.0);
            e.mem.set_u32(menu + 0x14, root);
            e.mem.set_f32(root + 0x58, 7.0);
            e.mem.set_u32(0x011d_eb7c, world);
            let mode = c.word(0);
            let nested = c.word(1) != 0;
            let wide = c.word(2);
            let lights = c.word(3);
            e.mem.set_u8(0x011f_9426, wide as u8);
            e.mem.set_u32(0x011f_9434, 1920);
            e.mem.set_u32(0x011a_0bb0, 0x1000);
            if mode == 1 || mode == 2 {
                e.mem.set_u32(0x011d_b63c, model);
            }
            if mode == 3 {
                e.mem.set_u32(0x011a_0bb4, model);
            }
            if mode != 1 {
                e.on_site(SiteSlot::new(Owner::Jip, 0x007f_ef0b), model_override);
            }
            if mode != 0 {
                e.add_hook_user(Hook::SetTerminalModel, true);
            }
            for offset in [0xc, 0x18, 0x9c, 0x100] {
                let address = 0x4567_0000 + offset;
                e.mem.set_u32(table + offset, address);
                e.register_double(address, move |_, a| Ret {
                    eax: match offset {
                        0xc => a[0],
                        0x18 if nested && a[0] == named => 0,
                        0x18 => 0x6600,
                        0x9c => named,
                        _ => 0,
                    },
                    st0: 1000.0,
                    ..Default::default()
                });
            }
            for &address in
                CALLS
                    .iter()
                    .chain(&[0x004a_0c90, 0x0070_7b50, 0x004b_c1f0, 0x0050_7700])
            {
                e.register_double(address, move |e, a| {
                    let eax = match address {
                        0x0044_7080 => model,
                        0x0043_8170 => {
                            e.mem.set_u32(a[0], a[1]);
                            a[0]
                        }
                        0x0043_b4a0 => child,
                        0x0043_f8d0 => a[1],
                        0x004d_c200 => 1600,
                        0x004d_c1f0 => 800,
                        0x00aa_13e0 => e.mem.alloc(a[0]),
                        0x00a7_12f0 | 0x0043_91c0 => a[0],
                        0x0066_b0d0 => {
                            e.mem.set_u32(a[0], a[1]);
                            a[0]
                        }
                        0x0043_c490 => a[0] + 0x58,
                        0x00b5_ca70 => lights,
                        0x0071_9060 => wide,
                        _ => 0,
                    };
                    Ret {
                        eax,
                        st0: if address == 0x0057_dd70 { 1.375 } else { 0.0 },
                        ..Default::default()
                    }
                });
            }
            vec![menu]
        })
        .run()
        .assert_same();
}
