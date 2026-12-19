use engine_core::typed::{
    diff::{Diff, Input},
    leaf::LEAVES,
};
use engine_core::{entry, Engine, Ptr, Ret};
use engine_typed::havok::{zone_target as zone, HAVOK};

fn chain(e: &mut Engine) -> u32 {
    let first = e.mem.alloc(32);
    let second = e.mem.alloc(32);
    e.mem.set_u32(first + 8, second + 4);
    e.mem.set_u32(first + 12, 10);
    e.mem.set_u32(second + 12, 20);
    first
}

#[test]
fn find_link() {
    Diff::new(entry!(0x0062_0810,zone::find_link(Ptr,u32)->u32))
        .family(&HAVOK)
        .family(&LEAVES)
        .inputs(&[Input::Of(&[0, 10, 20, 30])])
        .setup(|e, c| vec![if c.word(0) == 0 { 0 } else { chain(e) + 4 }, c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn find_target_entry() {
    Diff::new(entry!(0x0062_0300,zone::find_target_entry(Ptr,u32)->u32))
        .family(&HAVOK)
        .family(&LEAVES)
        .inputs(&[Input::Of(&[10, 20, 30])])
        .setup(|e, c| vec![chain(e), c.word(0)])
        .run()
        .assert_same();
}

#[test]
fn ensure_target_entry() {
    Diff::new(entry!(0x0062_0260,zone::ensure_target_entry(Ptr,u32,u32)->u32))
        .family(&HAVOK)
        .family(&LEAVES)
        .family(&engine_typed::ai::AI)
        .inputs(&[Input::Of(&[0, 10, 20, 30, 40])])
        .setup(|e, c| {
            let key = c.word(0);
            let owner = e.mem.alloc(8);
            let table = e.mem.alloc(8);
            e.mem.set_u32(owner, table);
            e.mem.set_u32(table + 4, 0x0130_0040);
            if key != 0 {
                let head = chain(e);
                e.mem.set_u32(owner + 4, head);
            }
            e.register_double(0x0130_0040, move |e, a| {
                if key == 40 {
                    e.mem.set_u32(a[0] + 4, 0);
                }
                let item = e.mem.alloc(32);
                e.mem.set_u32(item + 12, a[2]);
                Ret {
                    eax: item,
                    ..Ret::default()
                }
            });
            vec![owner, 77, key]
        })
        .run()
        .assert_same();
}

#[test]
fn assign_target_member() {
    Diff::new(entry!(0x0062_05c0, zone::assign_target_member(Ptr, u32)))
        .family(&HAVOK)
        .inputs(&[Input::Of(&[0, 17, u32::MAX])])
        .setup(|e, c| {
            e.register(0x004a_3f10, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            vec![e.mem.alloc(36), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn initialize_link() {
    Diff::new(entry!(0x0062_0720,zone::initialize_link(Ptr,u32,u32)->Ptr))
        .family(&HAVOK)
        .inputs(&[Input::Word, Input::Word])
        .max_cases(40)
        .setup(|e, c| {
            let link = e.mem.alloc(16);
            for offset in [0, 4, 8, 12] {
                e.mem.set_u32(link + offset, u32::MAX);
            }
            vec![link, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}
