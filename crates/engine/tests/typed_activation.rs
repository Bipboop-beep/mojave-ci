use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::activation;

#[test]
fn show_activation() {
    Diff::new(entry!(
        0x009c_ab30,
        activation::show_activation(Ptr, Ptr, u32, u32)
    ))
    .family(&engine_core::typed::leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 255]), Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let p = e.mem.alloc(32);
        let printer = e.mem.alloc(4);
        let object = e.mem.alloc(64);
        let vt = e.mem.alloc(0x200);
        e.mem.set_u32(printer, vt);
        e.mem.set_u32(object, vt);
        for offset in [0x14, 0x130, 0x1f4] {
            e.mem.set_u32(vt + offset, 0x1000 + offset);
        }
        e.mem.set_u8(p + 0x18, c.word(0).to_le_bytes()[0]);
        if c.word(1) != 0 {
            e.mem.set_u32(p + 16, object);
        }
        e.mem.set_u32(object + 12, 0x1234);
        e.mem.set_f32(object + 48, -2.5);
        e.mem.set_f32(object + 52, 3.75);
        e.mem.set_u32(object + 56, 0x7f80_1234);
        let named = c.word(1) == 2;
        e.register_double(0x0047_4cb0, move |_, _| u32::from(named).into_ret());
        e.register_double(0x0055_d520, |_, _| 42u32.into_ret());
        e.register_double(0x1130, |_, _| 43u32.into_ret());
        e.register_double(0x11f4, |_, a| (a[0] + 48).into_ret());
        e.register_double(0x1014, |_, _| ().into_ret());
        vec![p, printer, 12, 34]
    })
    .run()
    .assert_same();
}

#[test]
fn update_activation() {
    Diff::new(entry!(0x009c_a760, activation::update_activation(Ptr)))
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::ai_queries::AI_QUERIES)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .family(&engine_typed::animation::ANIMATION)
        .family(&engine_typed::crt::CRT)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 255]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let p = e.mem.alloc(32);
            let controller = e.mem.alloc(256);
            let actor = e.mem.alloc(0x200);
            let vt = e.mem.alloc(0x200);
            let process = e.mem.alloc(0x100);
            let anim = e.mem.alloc(0x200);
            let state = e.mem.alloc(0x200);
            let object = e.mem.alloc(0x80);
            let scenario = c.word(1);
            e.mem.set_u32(p + 4, controller);
            e.mem.set_u8(p + 24, c.word(0).to_le_bytes()[0]);
            if scenario != 0 {
                e.mem.set_u32(p + 16, object);
            }
            if scenario == 2 {
                e.mem.set_u32(p + 20, 7);
            }
            e.mem.set_u32(controller + 0xbc, actor);
            e.mem.set_u32(controller + 0x9c, state);
            e.mem.set_u32(actor, vt);
            e.mem.set_u32(actor + 0x68, process);
            e.mem.set_u8(actor + 0x104, c.word(2).to_le_bytes()[0]);
            e.mem.set_u32(vt + 0x1e4, 0x11e4);
            if scenario == 3 {
                e.mem.set_u32(process + 0x28, 1);
            }
            if scenario == 4 {
                e.mem.set_u32(anim + 0x128, object);
            }
            let animation = if scenario < 3 || scenario == 5 && c.word(0) == 0 {
                0
            } else {
                anim
            };
            e.register_double(0x11e4, move |_, _| animation.into_ret());
            e.register_double(0x0099_a420, |_, _| ().into_ret());
            e.register_double(0x0057_3170, |_, _| ().into_ret());
            e.register_double(0x0099_93c0, |_, _| ().into_ret());
            vec![p]
        })
        .run()
        .assert_same();
}
