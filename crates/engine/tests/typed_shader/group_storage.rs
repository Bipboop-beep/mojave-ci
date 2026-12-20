use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{group_storage, SHADER};

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const REF_OBJECT_COUNT: u32 = 0x011f_4400;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
}
#[test]
fn construct() {
    Diff::new(entry!(0x00b6_68b0, group_storage::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let v = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], v);
                v.into_ret()
            });
            e.map(0x011f_4000, 0x1000);
            e.set_global(REF_OBJECT_COUNT, 3u32);
            let this = e.mem.alloc(0x74);
            for offset in (0..0x74).step_by(4) {
                e.mem.set_u32(this + offset, 0xdead_beef);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
