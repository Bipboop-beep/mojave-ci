use engine_core::{
    entry,
    typed::diff::{Diff, Input},
    Ptr, Ret,
};
use engine_typed::interface::rendered::{self, RenderedMenu};

#[test]
fn idle_observes_last_open_frame_and_callbacks_before_distortion() {
    Diff::new(entry!(
        0x007f_af10,
        rendered::on_idle(Ptr<RenderedMenu>) -> bool
    ))
    .family(&engine_typed::scene::SCENE)
    .family(&engine_typed::game_update::GAME_UPDATE)
    .family_with_doubles(&engine_typed::interface::INTERFACE)
    .goes_by_address(&[0x0070_79f0])
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 0x102]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x42c8_0000, 0x7f80_1234]),
    ])
    .setup(|e, c| {
        e.map(0x011f_6000, 0x1000);
        e.map(0x011d_8000, 0x1000);
        e.mem.set_u32(0x011f_63a8, 100);
        let menu = e.mem.alloc(0xd8);
        let table = e.mem.alloc(0x50);
        e.mem.set_u32(menu, table);
        e.mem.set_u8(menu + 0xb8, c.word(0) as u8);
        e.mem.set_u32(menu + 0xa4, c.word(3));
        let open = c.word(1);
        let mode = c.word(2);
        e.register_double(0x0070_79f0, move |_, _| Ret {
            eax: open,
            ..Default::default()
        });
        for slot in [0x38, 0x3c, 0x40, 0x44, 0x48, 0x4c] {
            let address = 0x4567_0000 + slot;
            e.mem.set_u32(table + slot, address);
            e.register_double(address, move |e, _| {
                match slot {
                    0x48 if mode != 0 => e.mem.set_u8(menu + 0x4d, 1),
                    0x38 => e.mem.set_u8(menu + 0x60, 1),
                    0x3c => e.mem.set_u8(menu + 0x74, 1),
                    0x44 if mode == 2 => e.mem.set_u8(menu + 0x95, 1),
                    _ => {}
                }
                Default::default()
            });
        }
        vec![menu]
    })
    .run()
    .assert_same();
}

#[test]
fn distortion_reschedules_only_above_the_limit() {
    Diff::new(entry!(
        0x007f_b310,
        rendered::update_distortion(Ptr<RenderedMenu>, f32)
    ))
    .family(&engine_typed::game_update::GAME_UPDATE)
    .family(&engine_typed::multibound::MULTIBOUND)
    .goes_by_address(&[0x00ec_adb8])
    .inputs(&[
        Input::Of(&[0, 0x3f80_0000, 0x4080_0000, 0x40a0_0000, 0x7f80_0001]),
        Input::Of(&[0, 0x4000_0000]),
        Input::Of(&[23, u32::MAX]),
    ])
    .setup(|e, c| {
        e.map(0x0101_2000, 0x1000);
        e.map(0x011d_b000, 0x1000);
        e.set_global(0x0101_2070, 1.0f64);
        e.mem.set_f32(0x011d_b524, 0.5);
        e.mem.set_u32(0x011d_b4fc, 7);
        let menu = e.mem.alloc(0xd8);
        e.mem.set_u8(menu + 0x95, 1);
        e.mem.set_f32(menu + 0x98, 1.0);
        e.mem.set_u32(menu + 0xa0, c.word(1));
        let random = c.word(2);
        e.register_double(0x00ec_adb8, move |_, _| Ret {
            eax: random,
            ..Default::default()
        });
        vec![menu, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn color_addition_reads_both_sources_before_writing() {
    Diff::new(entry!(0x007f_b730,rendered::add_color(Ptr,Ptr,Ptr)->Ptr))
        .inputs(&[
            Input::Of(&[0, 4, 16, 20, 32]),
            Input::Of(&[1, 0x3f80_0001, 0x7f80_0000, 0x7f80_1234]),
        ])
        .setup(|e, c| {
            let base = e.mem.alloc(44);
            e.mem.set_u32(base, c.word(1));
            e.mem.set_f32(base + 4, 1.0);
            e.mem.set_f32(base + 8, -2.5);
            e.mem.set_f32(base + 16, 0.5);
            e.mem.set_u32(base + 20, 0x3380_0000);
            e.mem.set_f32(base + 24, 2.5);
            vec![base, base + c.word(0), base + 16]
        })
        .run()
        .assert_same();
}

#[test]
fn player_scale_uses_world_bound_radius_and_menu_parent() {
    Diff::new(entry!(0x007f_d660, rendered::scale_player(Ptr, f32)))
        .inputs(&[
            Input::Of(&[0, 0x3f80_0000, 0xbf00_0000]),
            Input::Of(&[0x4020_0000, 0x7f80_1234, 0x3f80_0001]),
        ])
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::scripts::SCRIPTS)
        .family(&engine_typed::multibound::MULTIBOUND)
        .goes_by_address(&[0x00b5_ca70])
        .setup(|e, c| {
            e.map(0x0102_1000, 0x1000);
            e.map(0x011f_9000, 0x1000);
            e.set_global(0x0102_1928, 1.00000006f64);
            e.mem.set_u32(0x011f_91d4, 0x3456);
            let menu = e.mem.alloc(0x104);
            let player = e.mem.alloc(0x24);
            let bound = e.mem.alloc(0x10);
            e.mem.set_u32(menu + 0xfc, player);
            e.mem.set_u32(menu + 0x100, 0x7890);
            e.mem.set_u32(player + 0x20, bound);
            e.mem.set_u32(bound + 0xc, c.word(1));
            e.register_double(0x00b5_ca70, |_, _| Default::default());
            vec![menu, c.word(0)]
        })
        .run()
        .assert_same();
}
