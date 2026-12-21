use engine_core::{
    entry,
    typed::diff::{Case, Diff, Input},
    Engine, Ptr, Ret,
};
use engine_typed::{
    ai, dispatch, forms, game_update,
    interface::{self, menu_lighting},
    multibound, pathing,
};
fn light_setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    for page in [0x011f_9000, 0x011d_b000, 0x0101_7000] {
        e.map(page, 4096);
    }
    e.mem.set_u32(0x011f_91cc, 0x1220);
    e.mem.set_u32(0x0101_7b78, c.word(1));
    for (addr, val) in [
        (0x011d_b644, c.word(1)),
        (0x011d_b608, 0x3f00_0000),
        (0x011d_b668, 0x3e80_0000),
        (0x011d_b5f8, 0x7f80_1234),
        (0x011d_b650, 0x3e00_0000),
    ] {
        e.mem.set_u32(addr + 4, val);
    }
    let menu = e.mem.alloc(0x170);
    let light = e.mem.alloc(0x180);
    let mode = c.word(0);
    e.register_double(0x007f_c400, move |e, a| {
        if mode == 2 {
            e.mem.set_u32(a[0] + 0x1c, light);
        }
        Ret {
            eax: u32::from(mode != 0),
            ..Default::default()
        }
    });
    e.register_double(0x005b_5e40, |_, _| Ret::default());
    e.register_double(0x00a5_9c60, |_, _| Ret::default());
    vec![menu]
}
#[test]
fn preview_light_handles_missing_node_null_light_and_live_light() {
    Diff::new(entry!(0x007f_e560, menu_lighting::preview_light(Ptr)))
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0x4080_0000, 0x7f80_1234]),
        ])
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&dispatch::DISPATCH)
        .family(&game_update::GAME_UPDATE)
        .family(&forms::FORMS)
        .family(&pathing::PATHING)
        .family(&ai::AI)
        .family(&multibound::MULTIBOUND)
        .family_with_doubles(&interface::INTERFACE)
        .goes_by_address(&[0x007f_c400, 0x00a5_9c60])
        .setup(light_setup)
        .run()
        .assert_same();
}
#[test]
fn terminal_light_handles_missing_node_null_light_and_live_light() {
    Diff::new(entry!(0x007f_f960, menu_lighting::terminal_light(Ptr)))
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0x4080_0000, 0x7f80_1234]),
        ])
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&dispatch::DISPATCH)
        .family(&game_update::GAME_UPDATE)
        .family(&forms::FORMS)
        .family(&pathing::PATHING)
        .family(&ai::AI)
        .family(&multibound::MULTIBOUND)
        .family_with_doubles(&interface::INTERFACE)
        .goes_by_address(&[0x007f_c400, 0x00a5_9c60])
        .setup(light_setup)
        .run()
        .assert_same();
}
