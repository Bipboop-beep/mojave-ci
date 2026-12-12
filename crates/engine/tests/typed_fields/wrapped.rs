use super::FieldDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::wrapped::{self, WRAPPED};

#[test]
fn file_entry_offset() {
    Diff::new(entry!(0x0043_c3b0, wrapped::file_entry_offset(Ptr) -> u32))
        .family(&WRAPPED)
        .with_object(1, 0, 0xc, false)
        .run()
        .assert_same();
}

#[test]
fn set_cell_state() {
    Diff::new(entry!(0x0045_12a0, wrapped::set_cell_state(Ptr, u8)))
        .family(&WRAPPED)
        .with_object(2, 0, 0x26, false)
        .run()
        .assert_same();
}

#[test]
fn debug_print() {
    Diff::new(entry!(0x005b_5e40, wrapped::debug_print() -> u32))
        .family(&WRAPPED)
        .with_values(0, false)
        .run()
        .assert_same();
}

#[test]
fn high_process_get_current_muzzle_flash() {
    Diff::new(entry!(0x008d_9300, wrapped::high_process_get_current_muzzle_flash(Ptr) -> Ptr))
        .family(&WRAPPED)
        .with_object(1, 0, 0x3d4, false)
        .run()
        .assert_same();
}
