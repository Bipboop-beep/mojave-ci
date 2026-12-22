//! Attached lists and both process ranges, including adjusted RTTI pointers.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::{
    diff::{Diff, Input},
    leaf,
};
use engine_typed::ai::attached_arrows;

fn arrow(e: &mut Engine, vt: u32, owner: u32, flags: u32) -> u32 {
    let at = e.mem.alloc(0x90);
    let collision = e.mem.alloc(0x30);
    e.mem.set_u32(at, vt);
    e.mem.set_u32(at + 8, flags);
    e.mem.set_u32(at + 0x88, collision);
    e.mem.set_u32(collision + 0x28, owner);
    at
}

#[test]
fn delete_attached() {
    Diff::new(entry!(
        0x008c_ddd0,
        attached_arrows::delete_attached(Ptr, bool)
    ))
    .family(&leaf::LEAVES)
    .family_with_doubles(&engine_typed::ai::AI)
    .family(&engine_typed::process::PROCESS)
    .family(&engine_typed::forms::FORMS)
    .family(&engine_typed::dispatch::DISPATCH)
    .family(&engine_typed::scene::SCENE)
    .goes_by_address(&[0x00ec_43fb])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, c| {
        let mode = c.word(0);
        let target = e.mem.alloc(0x70);
        let vt = e.mem.alloc(0x228);
        e.mem.set_u32(target, vt);
        e.mem.set_u32(vt + 0x224, 0x00ff_1300);
        e.mem.set_u32(vt + 0x100, 0x00ff_1304);
        e.register_double(0x00ff_1300, move |_, _| (mode == 1).into_ret());
        e.register_double(0x00ff_1304, move |_, _| (mode >= 3).into_ret());
        let arrow_vt = e.mem.alloc(0x228);
        e.mem.set_u32(arrow_vt + 0x224, 0x00ff_1308);
        e.mem.set_u32(arrow_vt + 0xc4, 0x00ff_130c);
        e.mem.set_u32(arrow_vt + 0x1cc, 0x00ff_1310);
        e.register(0x00ff_1308, |e, a| (e.mem.u32(a[0] + 4) != 0).into_ret());
        e.register(0x00ff_130c, |e, a| {
            e.mem.set_u32(a[0] + 0x8c, a[1]);
            Ret::default()
        });
        e.register(0x00ff_1310, |e, a| {
            e.mem.set_u32(a[0] + 0x80, a[2]);
            Ret::default()
        });
        if mode >= 4 {
            let process = e.mem.alloc(0x30);
            let table = e.mem.alloc(0x6b4);
            let head = e.mem.alloc(8);
            let attached = arrow(e, arrow_vt, target, 0);
            e.mem.set_u32(head, attached);
            e.mem.set_u32(target + 0x68, process);
            e.mem.set_u32(process, table);
            e.mem.set_u32(process + 0x28, mode - 4);
            e.mem.set_u32(table + 0x6b0, 0x00ff_1314);
            e.register_double(0x00ff_1314, move |_, _| head.into_ret());
        }
        let array = e.mem.alloc(0x30);
        let items = e.mem.alloc(12);
        e.mem.set_u32(array + 4, items);
        e.mem.set_u32(array + 0x14, 2);
        e.mem.set_u32(array + 0x20, 2);
        e.mem.set_u32(array + 0x24, 3);
        e.register_double(0x0071_7e50, move |_, _| array.into_ret());
        for i in 0..3 {
            let reference = e.mem.alloc(16);
            let owner = if c.word(2) == 0 { target } else { 0 };
            let projected = arrow(e, arrow_vt, owner, c.word(4) * 0x20);
            e.mem.set_u32(items + i * 4, reference);
            e.mem.set_u32(reference, arrow_vt);
            e.mem.set_u32(reference + 4, u32::from(i != 1));
            e.mem.set_u32(reference + 8, c.word(3) * 0x20);
            e.mem.set_u32(reference + 12, projected);
        }
        e.register_double(0x00ec_43fb, |e, a| e.mem.u32(a[0] + 12).into_ret());
        vec![if mode == 0 { 0 } else { target }, c.word(1)]
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}
