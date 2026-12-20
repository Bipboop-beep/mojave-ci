use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{tree_constants, SHADER};

fn check(entry: (u32, AbiFn)) -> Diff {
    Diff::new(entry)
        .control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
}
#[test]
fn set() {
    check(entry!(0x00bb_2f50, tree_constants::set(Ptr, u32)))
        .setup(|e, _| {
            const ADD: u32 = 0x0e00_0008;

            e.put_vtable(0x0e10_0000, &[0, 0, ADD]);
            e.register(ADD, |_, _| Ret::default());
            let map = e.mem.alloc(8);
            e.mem.set_u32(map, 0x0e10_0000);
            args![map, 0x2au32].to_vec()
        })
        .run()
        .assert_same();
}
