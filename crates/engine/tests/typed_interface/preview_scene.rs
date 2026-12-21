use engine_core::{
    entry,
    typed::{
        diff::{Diff, Input},
        leaf,
    },
    Ptr, Ret,
};
use engine_typed::{extra_data, game_update, interface::preview_scene, multibound, scripts};
#[test]
fn opening_preview_preserves_pose_and_builds_a_private_scene_only_when_shown() {
    const CALLS: &[u32] = &[
        0x0087_1dc0,
        0x0097_4d90,
        0x0055_85e0,
        0x00a5_9c60,
        0x0096_11e0,
        0x00a0_3c90,
        0x0068_38b0,
        0x0045_0f90,
        0x007f_b040,
        0x007f_df30,
        0x0088_4f80,
        0x008b_3a80,
        0x0049_6080,
        0x008e_eaa0,
        0x0049_4740,
        0x0095_0bb0,
        0x0043_c490,
        0x006a_9540,
        0x0043_8170,
        0x0043_81b0,
        0x0045_6610,
        0x00aa_13e0,
        0x00a5_ecb0,
        0x0044_7080,
        0x00b5_ca70,
        0x0064_04b0,
        0x0043_fa80,
        0x007f_df10,
        0x00a7_12f0,
        0x0071_2e60,
        0x0073_3fd0,
        0x00a7_01b0,
        0x00a7_1b70,
        0x00a6_faf0,
        0x007b_1970,
        0x007b_1b60,
        0x007d_cc00,
        0x007f_e950,
        0x0066_b0d0,
        0x0057_dd70,
        0x0095_0a60,
    ];
    Diff::new(entry!(0x007f_d6c0, preview_scene::on_open(Ptr)))
        .family(&leaf::LEAVES)
        .family_with_doubles(&game_update::GAME_UPDATE)
        .family(&extra_data::EXTRA_DATA)
        .family(&multibound::MULTIBOUND)
        .family(&scripts::SCRIPTS)
        .goes_by_address(CALLS)
        .goes_by_address(&[0x0045_c670])
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Of(&[0x3f80_0000, 0x7f80_1234]),
        ])
        .setup(|e, c| {
            // The translated world getter dispatches a leaf that the native getter inlines.
            e.register_double(0x0045_c670, |e, _| Ret {
                eax: e.mem.u32(0x011d_eb7c),
                ..Default::default()
            });
            for page in [
                0x011d_e000,
                0x011a_d000,
                0x011f_9000,
                0x011c_3000,
                0x0102_1000,
                0x0102_b000,
                0x0102_c000,
                0x0107_8000,
                0x0120_3000,
                0x0102_3000,
                0x011d_b000,
            ] {
                e.map(page, 4096);
            }
            let menu = e.mem.alloc(0x160);
            let table = e.mem.alloc(0x460);
            let player = e.mem.alloc(0x100);
            let manager = e.mem.alloc(0x100);
            let process = e.mem.alloc(4);
            let root = e.mem.alloc(0x100);
            let bone = e.mem.alloc(0x100);
            let lights = e.mem.alloc(4);
            let bound = e.mem.alloc(0x10);
            for obj in [manager, player, process, root, bone, lights] {
                e.mem.set_u32(obj, table);
            }
            for slot in [0xc, 0xdc, 0x458, 0x2f8, 0x9c, 0x100] {
                let address = 0x4567_0000 + slot;
                e.mem.set_u32(table + slot, address);
                e.register_double(address, move |_, _| Ret {
                    eax: match slot {
                        0xc => lights,
                        0x9c => bone,
                        _ => 0,
                    },
                    st0: 500.0,
                    ..Default::default()
                });
            }
            for offset in (0x34..0x64).step_by(4) {
                e.mem.set_u32(player + offset, 0x1000 + offset);
                e.mem.set_u32(bone + offset, 0x2000 + offset);
            }
            e.mem.set_u32(0x011d_ea3c, manager);
            e.mem.set_u32(manager + 0x68, process);
            e.mem.set_u32(0x011d_eb7c, root);
            e.mem.set_u32(0x011f_91cc, root);
            e.mem.set_u32(0x011f_91d4, root);
            e.mem.set_u32(player + 0x20, bound);
            e.mem.set_f32(bound + 0xc, 2.0);
            e.mem.set_f64(0x0102_1928, 3.0);
            e.mem.set_f64(0x0102_3128, std::f64::consts::PI / 180.0);
            e.mem.set_u32(0x0120_3148, c.word(2));
            e.mem.set_f32(0x0120_3154, 90.0);
            e.mem.set_f32(0x011d_b5f0, 0.5);
            e.mem.set_u8(0x011a_d884, 1);
            let shown = c.word(0);
            let lit = c.word(1);
            for &address in CALLS.iter().chain(&[0x00a2_53d0, 0x004b_c1f0, 0x0050_7700]) {
                e.register_double(address, move |e, a| {
                    let eax = match address {
                        0x0097_4d90 => shown,
                        0x0055_85e0 => root,
                        0x00a0_3c90 => 0x9000,
                        0x0068_38b0 => lit * 0x1234,
                        0x0095_0bb0 => player,
                        0x0043_c490 => a[0] + 0x58,
                        0x006a_9540 => a[0] + 0x34,
                        0x0096_11e0 => 0x4321,
                        0x0045_6610 => 0x1234_0080 | lit,
                        0x00aa_13e0 => e.mem.alloc(a[0]),
                        0x00a5_ecb0 | 0x00a7_12f0 => {
                            e.mem.set_u32(a[0], table);
                            a[0]
                        }
                        0x0044_7080 => lights,
                        0x0066_b0d0 => {
                            e.mem.set_u32(a[0], a[1]);
                            a[0]
                        }
                        0x007d_cc00 => u32::MAX,
                        _ => 0,
                    };
                    Ret {
                        eax,
                        st0: if address == 0x0057_dd70 { 1.25 } else { 0.0 },
                        ..Default::default()
                    }
                });
            }
            vec![menu]
        })
        .goes_by_address(&[0x00a2_53d0])
        .run()
        .assert_same();
}

fn extended_light(_: &mut engine_core::Engine, words: &[u32]) -> Option<u32> {
    assert!(words.is_empty());
    Some(0x110)
}
#[test]
fn initialize_finds_buttons_and_creates_only_missing_lights_with_jip_size() {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    use engine_typed::magic;
    const CALLS: &[u32] = &[
        0x0082_5c00,
        0x00ec_adb8,
        0x0071_8b60,
        0x0071_9060,
        0x007f_7fb0,
        0x0096_11e0,
        0x00a0_3c90,
        0x007f_d640,
        0x0044_7080,
        0x0066_b0d0,
        0x004b_7660,
        0x0044_0490,
        0x004d_c540,
        0x0043_8170,
        0x0043_81b0,
        0x007f_ae70,
        0x008d_7f00,
        0x0043_f850,
        0x0043_f8d0,
        0x0043_fa80,
        0x009b_6600,
        0x0070_7b50,
        0x00a5_9c60,
        0x00aa_13e0,
        0x00a7_12f0,
        0x0071_2e60,
        0x0071_33b0,
        0x0073_3fd0,
        0x00a7_1b70,
        0x004d_c200,
        0x004d_c1f0,
        0x0057_dd70,
        0x00a6_faf0,
        0x0070_9d50,
        0x007f_d620,
        0x0043_b4a0,
        0x007f_9010,
        0x007f_a950,
        0x00a5_b230,
        0x0043_91c0,
        0x0043_9410,
        0x00b5_ca70,
        0x00a7_d670,
        0x0044_0460,
        0x0050_dd50,
        0x0050_dd20,
        0x00b5_c940,
        0x007f_e560,
        0x007f_c150,
    ];
    Diff::new(entry!(0x007f_c970, preview_scene::initialize(Ptr)))
        .family(&leaf::LEAVES)
        .family_with_doubles(&game_update::GAME_UPDATE)
        .family(&extra_data::EXTRA_DATA)
        .family(&multibound::MULTIBOUND)
        .family(&scripts::SCRIPTS)
        .family(&magic::MAGIC)
        .goes_by_address(CALLS)
        .goes_by_address(&[0x0045_c670])
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, jip_patches::FIXES, jip_patches::INSTALLED]),
            Input::Flag,
        ])
        .setup(|e, c| {
            for page in [
                0x011d_b000,
                0x011d_e000,
                0x011c_3000,
                0x011f_9000,
                0x0120_3000,
                0x0101_3000,
                0x0101_6000,
                0x0101_d000,
                0x0101_e000,
                0x0102_1000,
                0x0102_3000,
                0x0104_f000,
                0x0105_5000,
            ] {
                e.map(page, 4096);
            }
            e.set_jip_patches(c.word(3));
            if c.word(4) != 0 {
                e.on_site(SiteSlot::new(Owner::Jip, 0x007f_d49f), extended_light);
            }
            let context = c.word(0);
            let cached = c.word(1);
            let lit = c.word(2);
            let menu = e.mem.alloc(0x180);
            let node = e.mem.alloc(0x100);
            let body = e.mem.alloc(4);
            let child = e.mem.alloc(4);
            let world = e.mem.alloc(4);
            let bound = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x104);
            for object in [node, body, child, world] {
                e.mem.set_u32(object, table);
            }
            for slot in [0x9c, 0x18, 0xc, 0xdc, 0x100] {
                let address = 0x4567_0000 + slot;
                e.mem.set_u32(table + slot, address);
                e.register_double(address, move |e, a| {
                    let eax = match slot {
                        0x9c => {
                            let key = e.mem.u32(a[1]);
                            if key == 0x0107_8a54 {
                                body
                            } else {
                                key
                            }
                        }
                        0x18 if a[0] == child || context == 0 => 0x700,
                        0xc if context == 1 => body,
                        _ => 0,
                    };
                    Ret {
                        eax,
                        st0: 1000.0,
                        ..Default::default()
                    }
                });
            }
            e.mem.set_u32(0x011d_eb7c, world);
            e.mem.set_u32(0x011d_b4fc, 101);
            e.mem.set_u32(node + 0x20, bound);
            e.mem.set_f32(bound + 0xc, 2.0);
            if cached != 0 {
                e.mem.set_u32(menu + 0xf8, node);
            }
            e.mem.set_u8(0x011f_9426, cached as u8);
            e.mem.set_u32(0x011f_9434, 1920);
            for (addr, val) in [
                (0x011d_b4d4, 0.25),
                (0x011d_b548, 1.0),
                (0x011d_b574, 2.0),
                (0x011d_b5d0, 3.0),
                (0x011d_b598, 4.0),
                (0x0101_e33c, 5.0),
                (0x0105_59cc, 1.57),
                (0x0120_3148, 0.5),
                (0x0120_3154, 90.0),
                (0x011d_b5f0, 0.5),
                (0x0101_6264, 0.75),
                (0x0104_f7c4, 0.8),
                (0x0101_3974, 0.25),
            ] {
                e.mem.set_f32(addr, val);
            }
            e.mem.set_f64(0x0101_de30, 0.75);
            e.mem.set_f64(0x0102_1928, 3.0);
            e.mem.set_f64(0x0102_3128, std::f64::consts::PI / 180.0);
            e.register_double(0x0045_c670, |e, _| Ret {
                eax: e.mem.u32(0x011d_eb7c),
                ..Default::default()
            });
            for &address in CALLS.iter().chain(&[0x004a_0c90, 0x004b_c1f0, 0x0050_7700]) {
                e.register_double(address, move |e, a| {
                    let eax = match address {
                        0x0082_5c00 => 1234,
                        0x00ec_adb8 => 441,
                        0x0071_9060 => cached,
                        0x0044_7080 => node,
                        0x0066_b0d0 | 0x0043_8170 => {
                            e.mem.set_u32(a[0], a[1]);
                            a[0]
                        }
                        0x0043_f8d0 => a[1],
                        0x009b_6600 => context,
                        0x00aa_13e0 => e.mem.alloc(a[0]),
                        0x00a7_12f0 | 0x0043_91c0 | 0x00a7_d670 => a[0],
                        0x004d_c200 => 1600,
                        0x004d_c1f0 => 800,
                        0x0043_b4a0 => child,
                        0x007f_a950 => 0x700,
                        0x00b5_ca70 => lit,
                        _ => 0,
                    };
                    Ret {
                        eax,
                        st0: if address == 0x0057_dd70 { 1.25 } else { 0.0 },
                        ..Default::default()
                    }
                });
            }
            vec![menu]
        })
        .run()
        .assert_same();
}
