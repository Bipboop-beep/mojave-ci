use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{distant_tree_property, SHADER};

fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
}
use distant_tree_property::BSDistantTreeShaderProperty;

#[test]
fn construct() {
    for count in [0x40u32, 0x0800_0001] {
        Diff::new(entry!(
            0x00bb_7170,
            distant_tree_property::construct(
                Ptr<BSDistantTreeShaderProperty>,
            ) -> Ptr<BSDistantTreeShaderProperty>
        ))
        .with(check)
        .setup(move |e, _| {
            e.register(0x00ba_8e50, |_, _| Ret::default());
            e.register_double(0x00bb_6030, move |_, _| count.into_ret());
            e.register(0x00aa_3e40, |_, _| 0x0e00_4000u32.into_ret());
            vec![e.mem.alloc(0x68)]
        })
        .run()
        .assert_same();
    }
}
