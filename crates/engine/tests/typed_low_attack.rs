use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::low_attack;

#[test]
fn update_low_attack() {
    Diff::new(entry!(0x009c_bb70, low_attack::update_low_attack(Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::ai_queries::AI_QUERIES)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::game_update::GAME_UPDATE)
        .family(&engine_typed::magic::MAGIC)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_typed::forms::FORMS)
        .control_words(&[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Of(&[0, 0x7f80_1234, 0x3f00_0000]),
        ])
        .setup(|e, c| {
            let case = c.word(0);
            for page in [0x0101_a000, 0x011c_4000, 0x011c_e000, 0x011c_f000] {
                e.map(page, 0x1000);
            }
            e.mem.set_f64(0x0101_a6b8, 4294967296.);
            e.mem.set_u32(0x011c_4b4c, 1);
            e.mem.set_u32(0x011c_fbb8, c.word(1));
            let p = e.mem.alloc(32);
            let owner = e.mem.alloc(0x200);
            let actor = e.mem.alloc(0x200);
            let enemy = e.mem.alloc(0x200);
            let cell = e.mem.alloc(0x200);
            let other = e.mem.alloc(0x200);
            let state = e.mem.alloc(0x200);
            let weapon = e.mem.alloc(0x400);
            e.mem.set_u32(p + 4, owner);
            e.mem.set_u32(owner + 0xbc, actor);
            e.mem.set_u32(owner + 0x9c, state);
            if case != 0 {
                e.mem.set_u32(owner + 0xc0, enemy);
            }
            e.mem.set_u32(actor + 0x40, cell);
            e.mem
                .set_u32(enemy + 0x40, if case == 1 { other } else { cell });
            e.mem.set_f32(state + 0x54, 3.5);
            if case >= 3 {
                e.mem.set_u32(p + 16, 1);
            }
            if case >= 4 {
                e.mem.set_u32(p + 28, weapon);
            }
            if case >= 5 {
                e.mem.set_u32(state + 0x14, weapon);
            }
            e.register_double(0x00aa_5230, |_, _| 0xc000_0000u32.into_ret());
            e.register_double(0x0052_5980, move |_, _| {
                if case == 6 { 123u32 } else { 0 }.into_ret()
            });
            e.register_double(0x008a_8dd0, |_, _| false.into_ret());
            vec![p]
        })
        .goes_by_address(&[0x00aa_5230])
        .run()
        .assert_same();
}
