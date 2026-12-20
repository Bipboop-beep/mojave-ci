use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{water_init, SHADER};

const SHADER_PROPERTY_CONSTRUCT: u32 = 0x00ba_8e50;

const VALUE_FOR_124: u32 = 0x010a_e4fc;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
}
#[test]
fn construct() {
    Diff::new(entry!(0x00b6_abb0, water_init::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.map(0x010a_e000, 0x1000);
            e.set_global(VALUE_FOR_124, 0x7f80_0001u32);
            e.register(SHADER_PROPERTY_CONSTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0x158);
            for word in 0..0x56 {
                e.mem.set_u32(this + 4 * word, 0xdddd_dddd);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
