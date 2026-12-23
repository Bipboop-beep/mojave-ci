use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{water_delete, SHADER};

const MEMORY_FREE: u32 = 0x00aa_4060;

const ARRAY_VTABLE_010B7F00: u32 = 0x010b_7f00;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
}
#[test]
fn delete() {
    Diff::new(entry!(0x00ba_11e0, water_delete::delete(Ptr, u8) -> Ptr))
        .with(check)
        .setup(|e, _| {
            const DEALLOCATE: u32 = 0x0e00_9000;

            e.put_vtable(ARRAY_VTABLE_010B7F00, &[0, 0, DEALLOCATE]);
            e.register(DEALLOCATE, |_, _| Ret::default());
            e.register(MEMORY_FREE, |_, _| Ret::default());
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 4, 0x7000);
            e.mem.set_u32(this + 8, 3);
            e.mem.set_u32(this + 0xc, 4);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_11e0, water_delete::delete(Ptr, u8) -> Ptr))
        .with(check)
        .setup(|e, _| {
            const DEALLOCATE: u32 = 0x0e00_9000;

            e.put_vtable(ARRAY_VTABLE_010B7F00, &[0, 0, DEALLOCATE]);
            e.register(DEALLOCATE, |_, _| Ret::default());
            e.register(MEMORY_FREE, |_, _| Ret::default());
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 4, 0x7000);
            e.mem.set_u32(this + 8, 3);
            e.mem.set_u32(this + 0xc, 4);
            args![this, 1u32].to_vec()
        })
        .run()
        .assert_same();
}
