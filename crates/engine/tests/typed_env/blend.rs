use super::*;
use env::blend;

fn setup_collection(e: &mut Engine, path: u32) -> u32 {
    e.map(0x011c_c000, 4096);
    let owner = e.mem.alloc(0x114);
    for offset in (0..0x114).step_by(4) {
        e.mem.set_u32(owner + offset, 0xabad_0000 + offset);
    }
    e.mem
        .set_u32(0x011c_c694, if path == 0 { owner } else { 0 });
    e.register_double(0x0040_1000, move |_, a| {
        assert_ne!(path, 0);
        assert_eq!(a, [0x114]);
        Ret {
            eax: if path == 1 { 0 } else { owner },
            ..Ret::default()
        }
    });
    owner
}

trait BlendCases {
    fn with_collection(self) -> Diff;
}
impl BlendCases for Diff {
    fn with_collection(self) -> Diff {
        self.family(&env::ENV)
            .family(&engine_typed::cell_refs::CELL_REFS)
            .family(&engine_typed::magic::MAGIC)
            .family(&engine_typed::ai::AI)
            .goes_by_address(&[0x0040_1000])
    }
}

#[test]
fn construct_collection() {
    Diff::new(entry!(0x0063_2ec0,blend::construct_collection(Ptr)->Ptr))
        .with_collection()
        .setup(|e, _| vec![setup_collection(e, 2)])
        .run()
        .assert_same();
}

#[test]
fn ensure_collection() {
    Diff::new(entry!(0x0063_2e30, blend::ensure_collection()))
        .with_collection()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_collection(e, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn collection() {
    Diff::new(entry!(0x0063_2e20,blend::collection()->u32))
        .with_collection()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_collection(e, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_setting() {
    Diff::new(entry!(0x0063_2ee0,blend::construct_setting(Ptr,u32,f32)->Ptr))
        .with_collection()
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 0x8000_0000, 0x3f80_0001, 0x7f80_0021]),
        ])
        .expect_stops(|c| c.word(0) == 1)
        .setup(|e, c| {
            let owner = setup_collection(e, c.word(0));
            let setting = e.mem.alloc(12);
            let name = e.mem.alloc(4);
            e.map(0x0104_e000, 4096);
            e.mem.set_u32(owner, 0x0104_e6ac);
            e.mem.set_u32(0x0104_e6b0, 0x0f01_4000);
            e.register_double(0x0f01_4000, move |e, a| {
                assert_eq!(a, [owner, setting]);
                assert_eq!(e.mem.u32(setting), 0x0104_e6e8);
                assert_eq!(e.mem.u32(setting + 8), name);
                e.mem.set_u32(owner + 0x10c, setting);
                Ret::default()
            });
            vec![setting, name, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn delete_setting() {
    Diff::new(entry!(0x0063_2f60,blend::delete_setting(Ptr,u32)->Ptr))
        .goes_by_address(&[0x0063_2f90, 0x0040_1030])
        .inputs(&[Input::Of(&[0, 1, 2, 3, u32::MAX])])
        .setup(|e, c| {
            let setting = e.mem.alloc(12);
            e.mem.set_u32(setting, 0x0104_e6e8);
            e.register_double(0x0063_2f90, move |e, a| {
                assert_eq!(a, [setting]);
                e.mem.set_u32(setting, 0x0101_2120);
                Ret::default()
            });
            e.register_double(0x0040_1030, move |e, a| {
                assert_eq!(a, [setting]);
                assert_eq!(e.mem.u32(setting), 0x0101_2120);
                e.mem.set_u32(setting, 0xdddd_dddd);
                Ret::default()
            });
            vec![setting, c.word(0)]
        })
        .run()
        .assert_same();
}
