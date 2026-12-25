use super::*;

#[test]
fn hud_camera_uses_override_transform_and_renderer_aspect() {
    let mut e = Engine::new();
    e.map(0x011f_9000, 0x1000);
    e.map(0x011a_d000, 0x1000);
    e.map(0x0101_6000, 0x1000);
    e.map(0x0102_3000, 0x1000);
    e.map(0x0107_0000, 0x1000);
    e.mem.set_u8(0x011f_9426, 1);
    e.mem.set_i32(0x011f_9434, 1920);
    for (offset, value) in [(0, 1_u32), (4, 2), (8, 3), (12, 4)] {
        e.mem.set_u32(0x011a_d840 + offset, value);
    }
    e.mem.set_f32(0x0101_6264, 0.75);
    e.mem.set_f64(0x0102_3128, 0.017_453_292);
    e.mem.set_f64(0x0107_0c80, 0.15);
    let ratio_setting = e.mem.alloc(4);
    let angle_setting = e.mem.alloc(4);
    e.mem.set_f32(ratio_setting, 2.0);
    e.mem.set_f32(angle_setting, 1.0);
    let view = e.mem.alloc(4);
    let mut slots = [0_u32; 0x41];
    slots[0x100 / 4] = 0x0300_6100;
    e.put_vtable(0x0300_6000, &slots);
    e.mem.set_u32(view, 0x0300_6000);
    e.register_double(0x00aa_13e0, |_, words| {
        assert_eq!(words, &[0x114]);
        Ret {
            eax: 0x5000,
            ..Ret::default()
        }
    });
    e.register_double(0x00a7_12f0, |_, words| {
        assert_eq!(words, &[0x5000]);
        Ret {
            eax: 0x6000,
            ..Ret::default()
        }
    });
    e.register_double(0x0041_4430, |_, words| {
        assert_eq!(words[1..], [0, 1.0_f32.to_bits(), 1.0_f32.to_bits(), 0]);
        Ret {
            eax: words[0],
            ..Ret::default()
        }
    });
    e.register_double(0x0071_2e60, |e, words| {
        assert_eq!(words[0], 0x6000);
        assert_eq!(
            (0..4)
                .map(|i| e.mem.u32(words[1] + i * 4))
                .collect::<Vec<_>>(),
            [1, 2, 3, 4]
        );
        Ret::default()
    });
    e.register_double(0x00a7_1b70, |_, words| {
        assert_eq!(words[1], 0);
        Ret::default()
    });
    e.register_double(0x0045_c670, move |_, words| {
        assert!(words.is_empty());
        Ret {
            eax: view,
            ..Ret::default()
        }
    });
    e.register_double(0x0300_6100, move |_, words| {
        assert_eq!(words, &[view]);
        Ret {
            st0: 1.0,
            ..Ret::default()
        }
    });
    e.register_double(0x0040_3e20, move |_, words| Ret {
        eax: match words {
            [0x0120_3144] => ratio_setting,
            [0x0120_3150] => angle_setting,
            _ => panic!("unexpected HUD camera setting"),
        },
        ..Ret::default()
    });
    e.register_double(0x0050_7700, |_, words| {
        assert_eq!(words, &[0x6000, 0.5_f32.to_bits()]);
        Ret::default()
    });
    e.register_double(0x004d_c1f0, |_, words| {
        assert!(words.is_empty());
        Ret {
            eax: 1080,
            ..Ret::default()
        }
    });
    e.register_double(0x0057_dd70, |_, words| {
        assert_eq!(words.len(), 1);
        Ret {
            st0: 0.5,
            ..Ret::default()
        }
    });
    e.register_double(0x00a6_faf0, |e, words| {
        assert_eq!(words[0], 0x6000);
        let frustum = words[1];
        assert_eq!(e.mem.f32(frustum), -0.375);
        assert_eq!(e.mem.f32(frustum + 4), 0.375);
        assert!((e.mem.f32(frustum + 8) - 0.666_666_7).abs() < 0.000_001);
        assert!((e.mem.f32(frustum + 12) + 0.666_666_7).abs() < 0.000_001);
        assert_eq!(e.mem.f32(frustum + 0x10), 2.0);
        assert_eq!(e.mem.f32(frustum + 0x14), 1.0);
        assert_eq!(e.mem.u8(frustum + 0x18), 0);
        Ret::default()
    });
    e.register_double(0x0041_6870, |_, words| Ret {
        eax: words[0],
        ..Ret::default()
    });
    e.register_double(0x00a7_01b0, |_, words| {
        assert_eq!(words[0], 0x6000);
        assert_eq!(words.len(), 3);
        Ret::default()
    });
    e.register_double(0x0073_3fd0, |_, words| {
        assert_eq!(words, &[0x6000, 1.0_f32.to_bits()]);
        Ret::default()
    });
    e.register_double(0x0043_d410, |_, words| {
        assert_eq!(words[1..], [0, 0, 0]);
        Ret::default()
    });
    e.register_double(0x00a5_9c60, |_, words| {
        assert_eq!(words[0], 0x6000);
        assert_eq!(words.len(), 2);
        Ret::default()
    });
    assert_eq!(
        hud_main_menu_create_3d_camera(&mut e, Ptr::NULL).addr(),
        0x6000
    );
}

#[test]
fn hud_scene_render_restores_dialogue_and_destroys_token() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x011a_0000, 0x1000);
    e.mem.set_f32(0x011a_0140, 0.75);
    e.register_double(0x0055_9450, |_, words| Ret {
        eax: match words {
            [0x011d_9770] => 0x7000,
            [0x011d_975c] => 0xe000,
            [_] => 0xf000,
            _ => panic!("unexpected 3D scene getter"),
        },
        ..Ret::default()
    });
    e.register_double(0x0045_0b80, |_, words| {
        assert_eq!(words, &[1]);
        Ret {
            eax: 0x8000,
            ..Ret::default()
        }
    });
    e.register_double(0x0045_3470, |_, words| {
        assert_eq!(words, &[0x8000]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x0043_c4b0, |_, words| {
        assert!(words.is_empty());
        Ret {
            eax: 0x8100,
            ..Ret::default()
        }
    });
    e.register_double(0x0071_48c0, |_, words| {
        assert_eq!(words, &[0x8100, 0, 4]);
        Ret::default()
    });
    e.register_double(0x0045_c670, |_, words| {
        assert!(words.is_empty());
        Ret {
            eax: 0xa000,
            ..Ret::default()
        }
    });
    e.register_double(0x008d_80e0, |_, words| {
        assert_eq!(words, &[0xa000]);
        Ret {
            eax: 0xb000,
            ..Ret::default()
        }
    });
    e.register_double(0x00c4_f270, |_, words| {
        assert_eq!(words, &[0xb000, 1]);
        Ret::default()
    });
    e.register_double(0x0070_9d50, |_, words| {
        assert_eq!(words, &[0xe000, 0.75_f32.to_bits()]);
        Ret::default()
    });
    e.register_double(0x004b_7210, |_, words| {
        assert!(words.is_empty());
        Ret {
            eax: 0xc000,
            ..Ret::default()
        }
    });
    e.register_double(0x007f_d640, |_, words| {
        assert_eq!(words, &[0xc000]);
        Ret {
            eax: 0xd000,
            ..Ret::default()
        }
    });
    e.register_double(0x0063_3c90, |_, words| {
        assert_eq!(words[1], 0xd000);
        Ret::default()
    });
    e.register_double(0x004a_0fd0, |_, words| {
        assert_eq!(words[0], 0xb000);
        assert!(words[1] == 0xf000 || words[1] == 0);
        Ret::default()
    });
    e.register_double(0x00b6_bee0, |_, words| {
        assert_eq!(words, &[0xe000, 0x8000, 0xb000]);
        Ret::default()
    });
    // Port-added: the scene records the frame's pass it runs in.
    let pass = std::rc::Rc::new(std::cell::Cell::new(None));
    let seen = pass.clone();
    e.register_double(0x00b6_c0d0, move |_, words| {
        assert_eq!(words, &[0xe000, 0xf000, 0]);
        seen.set(engine_core::native_draw::pass_now());
        Ret::default()
    });
    e.register_double(0x0066_b0d0, |_, words| {
        assert_eq!(words[1], 0);
        Ret::default()
    });
    e.register_double(0x00c4_f2d0, |_, words| {
        assert_eq!(words, &[0xb000]);
        Ret::default()
    });
    e.register_double(0x0045_cec0, |_, words| {
        assert_eq!(words.len(), 1);
        Ret::default()
    });
    e.call_log = Some(vec![]);
    fn_0077f0d0(&mut e);
    let calls = e.call_log.as_ref().unwrap();
    assert_eq!(calls.last().unwrap().0, 0x0045_cec0);
    // Port-added: it ran as a 3D menu's pass (`engine_core::native_draw::pass`, a native
    // section with `NV_NATIVE_DRAW`), which ended with the call.
    assert_eq!(pass.get(), Some(engine_core::native_draw::Pass::Menu));
    assert_eq!(engine_core::native_draw::pass_now(), None);
}

#[test]
fn hud_camera_detach_uses_sequence_then_clears_visibility() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    let hud = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, hud.addr());
    e.mem.set_u8(hud.addr() + 0x1fc, 1);
    let camera = e.mem.alloc(4);
    let mut slots = [0_u32; 0x3b];
    slots[0xe8 / 4] = 0x0300_70e8;
    e.put_vtable(0x0300_7000, &slots);
    e.mem.set_u32(camera, 0x0300_7000);
    e.register_double(0x0055_9450, move |_, words| {
        assert_eq!(words, &[0x011d_9770]);
        Ret {
            eax: camera,
            ..Ret::default()
        }
    });
    e.register_double(0x0045_bc00, move |_, words| {
        assert_eq!(words, &[camera, 0]);
        Ret {
            eax: 0x8000,
            ..Ret::default()
        }
    });
    e.register_double(0x0043_b4a0, move |_, words| {
        assert_eq!(words, &[camera, 0]);
        Ret {
            eax: 0x9000,
            ..Ret::default()
        }
    });
    e.register_double(0x0300_70e8, move |_, words| {
        assert_eq!(words, &[camera, 0x9000]);
        Ret::default()
    });
    fn_0077f270(&mut e);
    assert_eq!(e.mem.u8(hud.addr() + 0x1fc), 0);
}

#[test]
fn hud_camera_model_replacement_preserves_loader_argument_order() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.map(0x011c_3000, 0x1000);
    let hud = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, hud.addr());
    e.mem.set_u32(0x011c_3b3c, 0x8000);
    let camera = e.mem.alloc(4);
    let mut camera_slots = [0_u32; 0x3a];
    camera_slots[0xdc / 4] = 0x0300_70dc;
    e.put_vtable(0x0300_7000, &camera_slots);
    e.mem.set_u32(camera, 0x0300_7000);
    let resource = e.mem.alloc(4);
    let mut resource_slots = [0_u32; 6];
    resource_slots[0x14 / 4] = 0x0300_8014;
    e.put_vtable(0x0300_8000, &resource_slots);
    e.mem.set_u32(resource, 0x0300_8000);
    e.register_double(0x0055_9450, move |_, words| {
        assert_eq!(words, &[0x011d_9770]);
        Ret {
            eax: camera,
            ..Ret::default()
        }
    });
    e.register_double(0x0045_bc00, move |_, words| {
        assert_eq!(words, &[camera, 0]);
        Ret::default()
    });
    e.register_double(0x0048_cee0, move |_, words| {
        assert_eq!(words, &[resource]);
        Ret {
            eax: 1,
            ..Ret::default()
        }
    });
    e.register_double(0x0300_8014, move |_, words| {
        assert_eq!(words, &[resource]);
        Ret {
            eax: 0x9000,
            ..Ret::default()
        }
    });
    e.register_double(0x0044_7080, |_, words| {
        assert_eq!(words, &[0x8000, 0x9000, 0, 1, 0, 0, 0]);
        Ret {
            eax: 0xa000,
            ..Ret::default()
        }
    });
    e.register_double(0x0300_70dc, move |_, words| {
        assert_eq!(words, &[camera, 0xa000, 1]);
        Ret::default()
    });
    e.register_double(0x0045_0f90, move |_, words| {
        assert_eq!(words, &[camera, 1]);
        Ret::default()
    });
    e.register_double(0x0043_d410, |_, words| {
        assert_eq!(words[1..], [0, 0, 0]);
        Ret::default()
    });
    e.register_double(0x00a5_9c60, move |_, words| {
        assert_eq!(words[0], camera);
        assert_eq!(words.len(), 2);
        Ret::default()
    });
    fn_0077f2f0(&mut e, Ptr::new(resource));
}

#[test]
fn gun_scope_visibility_inverts_camera_fade_flag() {
    for (visible, expected_fade) in [(0_u8, 1_u32), (1, 0)] {
        let mut e = Engine::new();
        e.map(0x011d_9000, 0x1000);
        let hud = e.new_object::<HUDMainMenu>();
        e.mem.set_u32(0x011d_96c0, hud.addr());
        e.register_double(0x0055_9450, |_, words| {
            assert_eq!(words, &[0x011d_9770]);
            Ret {
                eax: 0x7000,
                ..Ret::default()
            }
        });
        e.register_double(0x0045_bc00, |_, words| {
            assert_eq!(words, &[0x7000, 0]);
            Ret {
                eax: 1,
                ..Ret::default()
            }
        });
        e.register_double(0x0045_0f90, move |_, words| {
            assert_eq!(words, &[0x7000, expected_fade]);
            Ret::default()
        });
        hud_main_menu_set_gun_scope_visible(&mut e, visible);
        assert_eq!(e.mem.u8(hud.addr() + 0x1fc), visible);
    }
}
