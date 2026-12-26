use super::*;

#[test]
fn ammo_regen_includes_mod_effect_only_when_requested() {
    let mut e = Engine::new();
    let weapon: Ptr = Ptr::new(e.mem.alloc(0x200));
    e.mem.set_f32(weapon.addr() + 0x1a4, 2.5);
    e.register_double(0x004b_cf60, |_, words| {
        assert_eq!(words[1..], [6, 0]);
        Ret {
            st0: 1.25,
            ..Ret::default()
        }
    });
    e.call_log = Some(vec![]);
    assert_eq!(
        tes_object_weap_get_ammo_regen_rate(&mut e, weapon, false),
        2.5
    );
    assert!(e.call_log.as_ref().unwrap().is_empty());
    assert_eq!(
        tes_object_weap_get_ammo_regen_rate(&mut e, weapon, true),
        3.75
    );
}

#[test]
fn hud_class_matches_xml_menu_id() {
    let mut e = Engine::new();
    let menu = e.new_object::<HUDMainMenu>();
    assert_eq!(hud_main_menu_get_class(&mut e, menu), 0x3ec);
}

#[test]
fn attach_tile_accepts_only_ids_one_through_eighty_six() {
    let mut e = Engine::new();
    let menu = e.new_object::<HUDMainMenu>();
    for id in [0, 87, -1] {
        hud_main_menu_attach_tile_by_id(&mut e, menu, id, Ptr::new(0x9999));
    }
    assert_eq!(e.mem.u32(menu.addr() + 0x28), 0);
    hud_main_menu_attach_tile_by_id(&mut e, menu, 1, Ptr::new(0x1111));
    hud_main_menu_attach_tile_by_id(&mut e, menu, 86, Ptr::new(0x8686));
    assert_eq!(e.mem.u32(tile(menu, 1)), 0x1111);
    assert_eq!(e.mem.u32(tile(menu, 86)), 0x8686);
}

#[test]
fn validate_hud_requires_every_tile_slot_one_through_eighty_five() {
    let mut e = Engine::new();
    let menu = e.new_object::<HUDMainMenu>();
    for id in 1..0x56 {
        e.mem.set_u32(tile(menu, id), 1);
    }
    assert!(fn_00770070(&mut e, menu));
    e.mem.set_u32(tile(menu, 0x55), 0);
    assert!(!fn_00770070(&mut e, menu));
}

#[test]
fn replace_compass_pointer_passes_embedded_slot_to_reference_setter() {
    let mut e = Engine::new();
    let menu = e.new_object::<HUDMainMenu>();
    e.register_double(0x0066_b0d0, move |_, words| {
        assert_eq!(words, &[menu.addr() + 0x64, 0x3333]);
        Ret::default()
    });
    fn_007700b0(&mut e, menu, Ptr::new(0x3333));
}

#[test]
fn compass_visibility_writes_one_byte_at_menu_offset_ninety_one() {
    let mut e = Engine::new();
    let menu = e.new_object::<HUDMainMenu>();
    fn_007700d0(&mut e, menu, 0x7f);
    assert_eq!(e.mem.u8(menu.addr() + 0x91), 0x7f);
}

#[test]
fn controller_attachment_converts_before_assigning() {
    let mut e = Engine::new();
    e.register_double(0x0045_7fe0, |_, words| {
        assert!(words.is_empty());
        Ret {
            eax: 0x4004,
            ..Ret::default()
        }
    });
    e.register_double(0x00aa_4ee0, |_, words| {
        assert_eq!(words, &[0x4000, 0x4004]);
        Ret::default()
    });
    fn_00771520(&mut e, Ptr::new(0x4000));
}

#[test]
fn embedded_object_getter_reads_pc_e34_offset() {
    let mut e = Engine::new();
    let object: Ptr = Ptr::new(e.mem.alloc(0xe40));
    e.mem.set_u32(object.addr() + 0xe34, 0x5555);
    assert_eq!(fn_007721a0(&mut e, object).addr(), 0x5555);
}

#[test]
fn inline_pointer_getter_uses_cc_offset() {
    let mut e = Engine::new();
    e.register_double(0x0055_9450, |_, words| {
        assert_eq!(words, &[0x40cc]);
        Ret {
            eax: 0x5000,
            ..Ret::default()
        }
    });
    assert_eq!(fn_00772820(&mut e, Ptr::new(0x4000)).addr(), 0x5000);
}

#[test]
fn current_enemy_getter_handles_missing_hud() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    assert_eq!(fn_007732b0(&mut e).addr(), 0);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.mem.set_u32(menu.addr() + 0x21c, 0x7777);
    assert_eq!(fn_007732b0(&mut e).addr(), 0x7777);
}

#[test]
fn player_state_getter_reads_byte_at_five_f8() {
    let mut e = Engine::new();
    let player: Ptr = Ptr::new(e.mem.alloc(0x600));
    e.mem.set_u8(player.addr() + 0x5f8, 0x7d);
    assert_eq!(fn_007735b0(&mut e, player), 0x7d);
}

#[test]
fn quest_name_visibility_stops_when_cached_flag_is_clear() {
    let mut e = Engine::new();
    let menu = e.new_object::<HUDMainMenu>();
    assert!(!hud_main_menu_is_quest_name_showing(&mut e, menu));
}

#[test]
fn objective_visibility_stops_when_cached_flag_is_clear() {
    let mut e = Engine::new();
    let menu = e.new_object::<HUDMainMenu>();
    assert!(!hud_main_menu_are_objectives_showing(&mut e, menu));
}

#[test]
fn object_flag_predicate_uses_requested_mask() {
    let mut e = Engine::new();
    let object: Ptr = Ptr::new(e.mem.alloc(0x24));
    e.mem.set_u32(object.addr() + 0x20, 0b1010);
    assert!(fn_007737a0(&mut e, object, 0b1000));
    assert!(!fn_007737a0(&mut e, object, 0b0100));
}

#[test]
fn brightness_role_four_writes_both_values_in_native_order() {
    let mut e = Engine::new();
    e.register_double(0x0070_0320, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    hud_main_menu_set_brightness(&mut e, Ptr::new(0x4000), 4);
    let writes: Vec<_> = e
        .call_log
        .as_ref()
        .unwrap()
        .iter()
        .map(|(_, words)| words.clone())
        .collect();
    assert_eq!(
        writes,
        vec![
            args![0x4000_u32, 0xff5_u32, 0x2c_u32].to_vec(),
            args![0x4000_u32, 0xff5_u32, 100_u32].to_vec()
        ]
    );
}

#[test]
fn actor_value_ignores_unrecognized_ids_before_virtual_calls() {
    let mut e = Engine::new();
    e.map(0x011d_e000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_ea3c, 0x1234);
    e.call_log = Some(vec![]);
    hud_main_menu_update_actor_value(&mut e, menu, 0xff);
    assert!(e.call_log.as_ref().unwrap().is_empty());
}

#[test]
fn hotkey_update_exits_when_player_or_process_is_missing() {
    let mut e = Engine::new();
    e.map(0x011d_e000, 0x1000);
    let menu = e.new_object::<HUDMainMenu>();
    fn_007721c0(&mut e, menu);
    e.mem.set_u32(0x011d_ea3c, 0x1234);
    e.register_double(0x008d_8520, |_, words| {
        assert_eq!(words, &[0x1234]);
        Ret::default()
    });
    e.call_log = Some(vec![]);
    fn_007721c0(&mut e, menu);
    assert_eq!(e.call_log.as_ref().unwrap().len(), 1);
}

#[test]
fn region_text_ignores_updates_before_hud_creation() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    let region: Ptr = Ptr::new(e.mem.alloc(0x110));
    e.mem.set_u8(region.addr() + 0x108, 1);
    e.call_log = Some(vec![]);
    hud_main_menu_set_region_text(&mut e, region);
    assert!(e.call_log.as_ref().unwrap().is_empty());
}

#[test]
fn map_marker_update_ignores_updates_before_hud_creation() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    let state: Ptr = Ptr::new(e.mem.alloc(8));
    e.mem.set_u8(state.addr() + 4, 1);
    e.call_log = Some(vec![]);
    fn_00772aa0(&mut e, state);
    assert!(e.call_log.as_ref().unwrap().is_empty());
}

#[test]
fn worldspace_text_initializes_hold_trait_once_for_null_text() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    e.register_double(0x00a0_1860, |_, words| {
        assert_eq!(words, &[0x0107_3474]);
        Ret {
            eax: 0xfeed,
            ..Ret::default()
        }
    });
    hud_main_menu_set_worldspace_text(&mut e, Ptr::NULL);
    assert_eq!(e.mem.u32(0x011d_9af4), 0xfeed);
    assert_eq!(e.mem.u32(0x011d_9af8) & 1, 1);
    e.call_log = Some(vec![]);
    hud_main_menu_set_worldspace_text(&mut e, Ptr::NULL);
    assert!(e.call_log.as_ref().unwrap().is_empty());
}

#[test]
fn clear_hud_state_exits_when_menu_class_has_no_tile() {
    let mut e = Engine::new();
    e.register_double(0x0070_6f20, |_, _| Ret {
        eax: 0x3ec,
        ..Ret::default()
    });
    e.register_double(0x00a0_9030, |_, words| {
        assert_eq!(words, &[0x3ec]);
        Ret::default()
    });
    e.call_log = Some(vec![]);
    fn_00773050(&mut e);
    assert_eq!(e.call_log.as_ref().unwrap().len(), 2);
}

#[test]
fn set_enemy_actor_honors_global_block_before_touching_enemy() {
    let mut e = Engine::new();
    let blocked = e.mem.alloc(1);
    e.mem.set_u8(blocked, 1);
    e.register_double(0x0040_8d60, move |_, words| {
        assert_eq!(words, &[0x011e_0988]);
        Ret {
            eax: blocked,
            ..Ret::default()
        }
    });
    e.call_log = Some(vec![]);
    hud_main_menu_set_enemy_actor(&mut e, Ptr::new(0xdead));
    assert_eq!(e.call_log.as_ref().unwrap().len(), 1);
}

#[test]
fn quest_reminder_ignores_missing_hud_or_quest() {
    let mut e = Engine::new();
    e.map(0x011d_9000, 0x1000);
    hud_main_menu_display_quest_reminder(&mut e, Ptr::new(0x4040));
    let menu = e.new_object::<HUDMainMenu>();
    e.mem.set_u32(0x011d_96c0, menu.addr());
    e.call_log = Some(vec![]);
    hud_main_menu_display_quest_reminder(&mut e, Ptr::NULL);
    assert!(e.call_log.as_ref().unwrap().is_empty());
}
