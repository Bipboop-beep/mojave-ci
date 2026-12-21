use engine_core::{
    entry,
    typed::{
        diff::{Diff, Input},
        leaf,
    },
    Ptr, Ret,
};
use engine_typed::pathing::{message_pool as pool, PATHING};

#[test]
fn take_message_diff() {
    Diff::new(entry!(0x006e_cd60, pool::take_message(Ptr, Ptr) -> bool))
        .family(&PATHING)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0043_b460, 0x0048_3710, 0x0040_1030, 0x00ec_5fce])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let base = pool_fixture(e, c.word(0));
            let out = e.mem.alloc(4);
            e.mem.set_u32(out, 0xffff_ffff);
            if c.word(0) == 0 {
                e.mem.set_u32(base + 8, 0);
            }
            vec![base, if c.word(0) == 3 { base + 8 } else { out }]
        })
        .run()
        .assert_same();
}

#[test]
fn replace_message_diff() {
    Diff::new(entry!(0x006e_ce00, pool::replace_message(Ptr, Ptr) -> Ptr))
        .family(&PATHING)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0043_b460, 0x0048_3710, 0x0040_1030, 0x00ec_5fce])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let base = pool_fixture(e, c.word(0));
            let source = e.mem.alloc(8);
            e.mem.set_u32(source, 42);
            e.mem.set_u32(source + 4, 0xabcd);
            vec![if c.word(0) == 0 { 0 } else { base }, source]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_pool_diff() {
    Diff::new(entry!(0x006e_ce90, pool::construct_pool(Ptr) -> Ptr))
        .family(&PATHING)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0043_b460, 0x0048_3710, 0x0040_1030, 0x00ec_5fce])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let base = pool_fixture(e, c.word(0));
            vec![base]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy_list_diff() {
    Diff::new(entry!(0x006e_cf20, pool::destroy_list(Ptr)))
        .family(&PATHING)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0043_b460, 0x0048_3710, 0x0040_1030, 0x00ec_5fce])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let base = pool_fixture(e, c.word(0));
            vec![base]
        })
        .run()
        .assert_same();
}

#[test]
fn delete_list_diff() {
    Diff::new(entry!(0x006e_cf40, pool::delete_list(Ptr, u32) -> Ptr))
        .family(&PATHING)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0043_b460, 0x0048_3710, 0x0040_1030, 0x00ec_5fce])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let base = pool_fixture(e, c.word(0));
            vec![base, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn delete_pool_diff() {
    Diff::new(entry!(0x006e_cf70, pool::delete_pool(Ptr, u32) -> Ptr))
        .family(&PATHING)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0043_b460, 0x0048_3710, 0x0040_1030, 0x00ec_5fce])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let base = pool_fixture(e, c.word(0));
            vec![base, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy_pool_diff() {
    Diff::new(entry!(0x006e_cfa0, pool::destroy_pool(Ptr)))
        .family(&PATHING)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0043_b460, 0x0048_3710, 0x0040_1030, 0x00ec_5fce])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let base = pool_fixture(e, c.word(0));
            vec![base]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_list_diff() {
    Diff::new(entry!(0x006e_d010, pool::construct_list(Ptr) -> Ptr))
        .family(&PATHING)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0043_b460, 0x0048_3710, 0x0040_1030, 0x00ec_5fce])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let base = pool_fixture(e, c.word(0));
            vec![base]
        })
        .run()
        .assert_same();
}

#[test]
fn link_elements_diff() {
    Diff::new(entry!(0x006e_d040, pool::link_elements(Ptr, u32, u32)))
        .family(&PATHING)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0043_b460, 0x0048_3710, 0x0040_1030, 0x00ec_5fce])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let base = pool_fixture(e, c.word(0));
            vec![base, [1, 2, 17, 256][c.word(0) as usize], base + 12]
        })
        .run()
        .assert_same();
}

#[test]
fn initialize_message_diff() {
    Diff::new(entry!(0x006e_d0e0, pool::initialize_message(Ptr) -> Ptr))
        .family(&PATHING)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0043_b460, 0x0048_3710, 0x0040_1030, 0x00ec_5fce])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let base = pool_fixture(e, c.word(0));
            vec![base]
        })
        .run()
        .assert_same();
}

fn pool_fixture(e: &mut engine_core::Engine, mode: u32) -> u32 {
    let base = e.mem.alloc(12 + 12 * 256);
    let first = base + 12;
    e.mem.set_u32(base, 0x1234);
    e.mem.set_u32(base + 8, first);
    e.mem.set_u32(first + 8, first + 12);
    let attempts = e.mem.alloc(4);
    e.mem.set_u32(attempts, mode);
    e.register_double(0x0043_b460, move |e, a| {
        let remaining = e.mem.u32(attempts);
        if a[1] == 0 && remaining > 0 {
            e.mem.set_u32(attempts, remaining - 1);
            return Ret {
                eax: 1,
                ..Ret::default()
            };
        }
        let old = e.mem.u32(a[0]);
        if old == a[1] {
            e.mem.set_u32(a[0], a[2]);
        }
        Ret {
            eax: old,
            ..Ret::default()
        }
    });
    for address in [0x00ec_782f, 0x00ec_5fce, 0x0040_1030, 0x0048_3710] {
        e.register_double(address, |_, _| Ret::default());
    }
    base
}
