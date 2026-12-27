use super::guest_writes::{answer, compare};
use super::{arena, CALLEES};
use engine_core::{Engine, Ret};
use engine_typed::interface::INTERFACE;

fn fade(e: &mut engine_core::Engine, increasing: bool) -> (Vec<u32>, u32, u32) {
    for page in [0x011d_8000, 0x0101_2000, 0x011f_6000, 0x011a_c000] {
        e.map(page, 4096);
    }
    e.set_global(0x0101_2070, 1.0f64);
    e.set_global(0x011f_63a0, 1.0f32);
    e.set_global(0x011a_c3a0, 2.0f32);
    let slot = 0x011d_8828 + 28;
    e.set_global(slot + 12, 1.0f32);
    e.mem.set_u32(slot + 16, 0x4561);
    e.mem.set_u8(slot + 8, u8::from(increasing));
    e.set_global(slot + 20, if increasing { 0.875f32 } else { 0.125f32 });
    answer(e, 0x0040_4eb0, 0);
    answer(e, 0x0040_4ee0, 0);
    (vec![0, 0], slot + 20, 4)
}

#[test]
fn update_stores_opacity_before_clamping() {
    for increasing in [false, true] {
        // Check the instruction sequence independently of agreement between the two entries.
        let mut e = engine_core::Engine::new_untyped_for_test();
        let (args, opacity, size) = fade(&mut e, increasing);
        e.mem.watch(opacity, size, false);
        e.call(0x0070_11d0, &args);
        let writes = e.mem.take_watch_hits();
        let expected = if increasing {
            [1.375f32, 1.0]
        } else {
            [-0.375, 0.0]
        };
        assert_eq!(
            writes.iter().map(|hit| hit.new).collect::<Vec<_>>(),
            expected.map(|value| u64::from(value.to_bits()))
        );
        compare(&INTERFACE, 0x0070_11d0, |e| fade(e, increasing));
    }
}

fn manager(e: &mut Engine) -> u32 {
    e.map(0x011d_8000, 0x2000);
    let manager = e.mem.alloc(0x500);
    let root = e.mem.alloc(0x40);
    e.mem.set_u32(0x011d_8a80, manager);
    e.mem.set_u8(manager, 1);
    e.mem.set_u32(manager + 0x9c, root);
    root
}

#[test]
fn interface_show_subtitle_copies_sound_handle() {
    compare(&INTERFACE, 0x0070_5210, |e| {
        manager(e);
        e.mem.set_u32(0x011d_96c0, 0x1234);
        let handle = e.next_stack_local(12);
        e.register_double(0x0040_4eb0, move |e, _| {
            assert_eq!(e.mem.u32(handle + 4), 0x1234_5601);
            engine_core::Ret::default()
        });
        for at in [0x0040_4ee0, 0x0077_4fd0] {
            answer(e, at, 0);
        }
        (
            vec![0, 1, 0x1234_5601, 2, 0, 0, 0, 0, 0],
            e.next_stack_local(4) - 240,
            256,
        )
    });
}

fn menu_node(e: &mut Engine) -> u32 {
    let root = manager(e);
    let node = e.mem.alloc(12);
    e.mem.set_u32(root + 4, node);
    node
}

#[test]
fn interface_isolate_menu_elements_initializes_cursor() {
    compare(&INTERFACE, 0x0070_2c80, |e| {
        menu_node(e);
        answer(e, 0x0047_0470, 0);
        let cursor = e.next_stack_local(4);
        (vec![1, 0], cursor, 4)
    });
}

#[test]
fn interface_populate_item_stats_display_advances_cursor() {
    compare(&INTERFACE, 0x0070_7e30, |e| {
        arena::world(e, 1, CALLEES, &[]);
        let item = e.mem.alloc(16);
        let form = e.mem.alloc(0x100);
        e.mem.set_u32(item + 8, form);
        let display = e.mem.alloc(64);
        let mut link = display + 8;
        for _ in 0..14 {
            let node = e.mem.alloc(12);
            let tile = e.mem.alloc(64);
            e.mem.set_u32(link, node);
            e.mem.set_u32(node + 8, tile);
            link = node + 4;
        }
        answer(e, 0x004b_d820, 0);
        (vec![item, display], e.next_stack_local(0x400), 4)
    });
}

#[test]
fn interface_close_all_support_menus_keeps_tile_before_cursor() {
    compare(&INTERFACE, 0x0070_6320, |e| {
        let node = menu_node(e);
        let tile = e.mem.alloc(64);
        let menu = e.mem.alloc(64);
        let table = e.mem.alloc(64);
        e.mem.set_u32(node + 8, tile);
        e.mem.set_u32(menu, table);
        e.mem.set_u32(table + 0x34, 0x1234_5678);
        answer(e, 0x1234_5678, 0x3f1);
        answer(e, 0x00a0_3c90, menu);
        let slot = e.next_stack_local(8);
        e.register_double(0x0057_c730, move |e, args| {
            assert_eq!(args[1], slot);
            assert_eq!(e.mem.u32(slot), tile);
            engine_core::Ret::default()
        });
        (vec![0], e.next_stack_local(8), 8)
    });
}

fn insert(e: &mut Engine) -> (Vec<u32>, u32, u32) {
    let list = e.mem.alloc(64);
    let tile = e.mem.alloc(64);
    let item = e.mem.alloc(12);
    e.mem.set_u32(list + 12, tile);
    for at in [0x00a0_3c90, 0x00a1_ddb0, 0x00a0_0f30] {
        answer(e, at, tile);
    }
    for at in [0x007a_7eb0, 0x0072_42c0, 0x0072_6c40] {
        answer(e, at, 0);
    }
    let data = e.next_stack_local(4);
    e.register_double(0x0040_1000, move |e, _| {
        assert_eq!(e.mem.u32(data), 0x1234, "argument live during allocation");
        Ret {
            eax: item,
            ..Ret::default()
        }
    });
    (vec![list, 0x1234, 0, 1, 1], e.next_stack_local(4), 4)
}

#[test]
fn fn_007a1dd0_quest_data_slot() {
    compare(&INTERFACE, 0x007a_1dd0, insert);
}

#[test]
fn fn_007e0e70_perk_data_slot() {
    compare(&INTERFACE, 0x007e_0e70, insert);
}

#[test]
fn map_menu_set_root_map_space_visits_child() {
    compare(&INTERFACE, 0x007a_1880, |e| {
        e.map(0x011d_a000, 4096);
        let menu = e.mem.alloc(0x120);
        let child = e.mem.alloc(0x80);
        let parent = e.mem.alloc(0x80);
        e.mem.set_u32(0x011d_a368, menu);
        e.mem.set_u32(child + 0x70, parent);
        (vec![child], menu + 0x10c, 4)
    });
}

#[test]
fn menu_manager_is_menu_open_steps_cursor() {
    compare(&INTERFACE, 0x0072_0f90, |e| {
        menu_node(e);
        (vec![0, 0x3f1], e.next_stack_local(4), 4)
    });
}

#[test]
fn update_knobs_stores_overshoot() {
    compare(&INTERFACE, 0x007f_8320, |e| {
        e.map(0x011d_b000, 4096);
        let manager = e.mem.alloc(0x170);
        e.mem.set_u32(manager + 0x118, 1f32.to_bits());
        e.mem.set_u32(manager + 0x124, 2f32.to_bits());
        (vec![manager, 0.75f32.to_bits()], manager + 0x10c, 4)
    });
}

#[test]
fn fn_007bbcf0_takes_interlocked_reference() {
    compare(&INTERFACE, 0x007b_bcf0, |e| {
        manager(e);
        e.map(0x011f_4000, 4096);
        e.map(0x011d_a000, 4096);
        e.map(0x0103_0000, 4096);
        for at in [
            0x0043_c4b0,
            0x0071_48c0,
            0x0045_c670,
            0x008d_80e0,
            0x00c4_f270,
            0x0070_9d50,
            0x004a_0fd0,
            0x0066_29f0,
            0x0045_0b80,
            0x00b6_bee0,
            0x00b6_c0d0,
            0x0066_b0d0,
            0x00c4_f2d0,
            0x0045_cec0,
        ] {
            answer(e, at, 0);
        }
        let target = e.mem.alloc(8);
        e.mem.set_u32(target + 4, 1);
        answer(e, 0x007f_d640, target);
        let log = e.mem.alloc(4);
        e.register_double(0x00fd_f1c0, move |e, args| {
            e.mem.set_u32(log, args[0]);
            let eax = e.mem.u32(args[0]) + 1;
            e.mem.set_u32(args[0], eax);
            Ret {
                eax,
                ..Ret::default()
            }
        });
        (vec![], log, 4)
    });
}

#[test]
fn fn_007db270_clears_group_byte() {
    compare(&INTERFACE, 0x007d_b270, |e| {
        let fade = e.mem.alloc(0x50);
        e.mem.set_u32(fade + 0x34, u32::MAX);
        (vec![fade, 0, 1, 2], fade + 0x34, 4)
    });
}
