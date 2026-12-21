use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch::{xui, DISPATCH};

const XUI_GLOBAL_011DAAC0: u32 = 0x011d_aac0;
const QUERY_004A4080: u32 = 0x004a_4080;

fn check(diff: Diff) -> Diff {
    diff.family_with_doubles(&DISPATCH)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
}

#[test]
fn xui_up() {
    Diff::new(entry!(0x0070_edf0, xui::xui_up() -> bool))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 0x100, 0x101]), Input::Flag])
        .setup(|e, c| {
            e.map(XUI_GLOBAL_011DAAC0, 4);
            e.mem.set_u32(XUI_GLOBAL_011DAAC0, c.word(1) * 0x5200);
            let result = c.word(0);
            e.register_double(QUERY_004A4080, move |_, _| result.into_ret());
            vec![]
        })
        .run()
        .assert_same();
}
