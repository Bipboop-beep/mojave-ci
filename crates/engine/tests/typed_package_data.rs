//! Package construction, dependent cache entries, and sparse or changing thread slots.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::package_data;

#[test]
fn create_package_data() {
    Diff::new(entry!(0x008c_6ca0, package_data::create_package_data(u32) -> Ptr))
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::forms::FORMS)
        .family(&engine_typed::crt::CRT)
        .family(&engine_typed::scripts::SCRIPTS)
        .family(&engine_typed::pathing::PATHING)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 11, 12, 13, 14, 15, 16, 17, u32::MAX]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let fail = c.word(1) != 0;
            e.register_double(0x00aa_3e40, move |e, a| {
                let block = if fail { 0 } else { e.mem.alloc(a[1]) };
                block.into_ret()
            });
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn invalidate_dependents() {
    Diff::new(entry!(
        0x008c_6f70,
        package_data::invalidate_dependents(Ptr, u32)
    ))
    .family(&engine_typed::forms::FORMS)
    .inputs(&[
        Input::Of(&[0, 76, 77, u32::MAX]),
        Input::Of(&[0, 1, 6, u32::MAX]),
        Input::Flag,
    ])
    .setup(|e, c| {
        let cache = e.mem.alloc(77 * 8);
        let table = 0x011d_61c8;
        e.map(table, 77 * 4);
        if c.word(0) < 77 && c.word(2) != 0 {
            let info = e.mem.alloc(0x80);
            e.mem.set_u32(table + c.word(0) * 4, info);
            e.mem.set_u32(info + 0x58, c.word(1));
            for (off, v) in [(0, 0), (4, 76), (8, 77), (12, u32::MAX), (16, 2), (20, 2)] {
                e.mem.set_u32(info + 0x5c + off, v);
            }
        }
        vec![cache, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn release_task_threads() {
    Diff::new(entry!(0x008c_73a0, package_data::release_task_threads(Ptr)))
        .family(&engine_typed::ai::AI)
        .family(&engine_typed::dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag, Input::Flag])
        .setup(|e, c| {
            let manager = e.mem.alloc(0x8c);
            for i in 0..20 {
                e.mem.set_u32(manager + 0x3c + i * 4, 100 + i);
            }
            let table = e.mem.alloc(4);
            e.mem.set_u32(table, 0x00ff_12c0);
            for i in 0..2 {
                if c.word(0) & (1 << i) == 0 {
                    continue;
                }
                let slot = manager + i * 4;
                let worker = e.mem.alloc(0x78);
                let replacement = e.mem.alloc(0x78);
                e.mem.set_u32(slot, worker);
                for thread in [worker, replacement] {
                    e.mem.set_u32(thread, table);
                    e.mem.set_u32(thread + 4, slot);
                    e.mem.set_u32(thread + 8, replacement);
                }
            }
            let replace = c.word(1) != 0;
            let clear = c.word(2) != 0;
            e.register_double(0x0044_2550, move |e, a| {
                if replace {
                    let worker = a[0] - 0x30;
                    let slot = e.mem.u32(worker + 4);
                    e.mem.set_u32(slot, e.mem.u32(worker + 8));
                }
                Ret::default()
            });
            e.register_double(0x0044_24e0, move |e, a| {
                if clear {
                    let slot = e.mem.u32(a[0] - 0x3c + 4);
                    e.mem.set_u32(slot, 0);
                }
                Ret::default()
            });
            e.register(0x00ff_12c0, |e, a| {
                e.mem.set_u32(a[0] + 12, a[1]);
                Ret::default()
            });
            e.register(0x00fd_f07c, |_, _| 1u32.into_ret());
            vec![manager]
        })
        .run()
        .assert_same();
}
