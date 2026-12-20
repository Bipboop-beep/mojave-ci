use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{shader_flags, SHADER};

fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
}
#[test]
fn pack() {
    Diff::new(entry!(0x00b5_aa00, shader_flags::pack(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let plane = e.mem.alloc(0xf0);
            for offset in 0xe6..0xea {
                e.mem.set_u8(plane + offset, 1);
            }
            args![plane].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_aa00, shader_flags::pack(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let plane = e.mem.alloc(0xf0);
            for offset in 0xe6..0xea {
                e.mem.set_u8(plane + offset, 1);
            }
            e.mem.set_u8(plane + 0xe6, 0);
            args![plane].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_aa00, shader_flags::pack(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let plane = e.mem.alloc(0xf0);
            for offset in 0xe6..0xea {
                e.mem.set_u8(plane + offset, 1);
            }
            e.mem.set_u8(plane + 0xe6, 0);
            e.mem.set_u8(plane + 0xe9, 0);
            args![plane].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_aa00, shader_flags::pack(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            let plane = e.mem.alloc(0xf0);
            for offset in 0xe6..0xea {
                e.mem.set_u8(plane + offset, 1);
            }
            e.mem.set_u8(plane + 0xe6, 0);
            e.mem.set_u8(plane + 0xe9, 0);
            e.mem.set_u8(plane + 0xe7, 0);
            e.mem.set_u8(plane + 0xe8, 0);
            args![plane].to_vec()
        })
        .run()
        .assert_same();
}
