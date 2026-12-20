use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{rendered_group, SHADER};

const PRINT_ERROR_00A29680: u32 = 0x00a2_9680;

const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

fn renderer(e: &mut Engine, answer: u32) -> u32 {
    let this = e.mem.alloc(0x210);
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(vtable + 0x194, 0x0f00_0010);
    e.mem.set_u32(this, vtable);
    e.mem.set_u32(this + 4, answer);
    e.register(0x0f00_0010, |e, a| e.mem.u32(a[0] + 4).into_ret());
    for addr in [
        PRINT_ERROR_00A29680,
        ENTER_CRITICAL_SECTION,
        LEAVE_CRITICAL_SECTION,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    this
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
}
#[test]
fn begin() {
    Diff::new(entry!(0x00b6_b2a0, rendered_group::begin(Ptr, u32, u32) -> u8))
        .with(check)
        .setup(|e, _| {
            let this = renderer(e, 1);
            args![this, 5u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_b2a0, rendered_group::begin(Ptr, u32, u32) -> u8))
        .with(check)
        .setup(|e, _| {
            let this = renderer(e, 1);
            e.mem.set_u32(this + 0x200, 2);
            e.mem.set_u8(this + 0x208, 1);
            args![this, 5u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_b2a0, rendered_group::begin(Ptr, u32, u32) -> u8))
        .with(check)
        .setup(|e, _| {
            let this = renderer(e, 1);
            e.mem.set_u32(this + 0x200, 2);
            e.mem.set_u8(this + 0x208, 0);
            args![this, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_b2a0, rendered_group::begin(Ptr, u32, u32) -> u8))
        .with(check)
        .setup(|e, _| {
            let this = renderer(e, 0x301);
            e.mem.set_u32(this + 0x200, 1);
            args![this, 5u32, 7u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_b2a0, rendered_group::begin(Ptr, u32, u32) -> u8))
        .with(check)
        .setup(|e, _| {
            let this = renderer(e, 0x300);
            e.mem.set_u32(this + 0x200, 2);
            args![this, 5u32, 7u32].to_vec()
        })
        .run()
        .assert_same();
}
