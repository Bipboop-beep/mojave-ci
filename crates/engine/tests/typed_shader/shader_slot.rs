use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{shader_slot, SHADER};

fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
}
#[test]
fn apply() {
    Diff::new(entry!(0x00b8_1730, shader_slot::apply(Ptr)))
        .with(check)
        .setup(|e, _| {
            let mut slots = vec![0u32; 0x4b];
            slots[0x4a] = 0x0f00_0128;
            e.put_vtable(0x0f00_1000, &slots);
            e.register(0x0f00_0128, |_, _| Ret::default());
            let this = e.mem.alloc(0x6c + 0x4a * 4);
            e.mem.set_u32(this, 0x0f00_1000);
            for i in 0..0x4a {
                e.mem.set_u32(this + 0x6c + 4 * i, 0x100 + i);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
