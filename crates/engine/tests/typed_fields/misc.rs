use super::{check_global, check_object, check_values};
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::main_unit::{fields, MAIN};

#[test]
fn object_from_0082ea80() {
    check_object(
        Diff::new(entry!(0x0082_ea80, fields::write_u32_0082ea80(Ptr))).family(&MAIN),
        1,
        0,
        0x7dc,
        false,
    );
    check_object(
        Diff::new(entry!(0x0082_eac0, fields::read_u8_0082eac0(Ptr) -> u8)).family(&MAIN),
        1,
        0,
        0x5f9,
        false,
    );
    check_object(
        Diff::new(entry!(0x0082_f140, fields::write_u32_0082f140(Ptr))).family(&MAIN),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0082_f240, fields::write_u32_0082f240(Ptr) -> Ptr)).family(&MAIN),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0083_97d0, fields::read_u8_008397d0(Ptr) -> u8)).family(&MAIN),
        1,
        0,
        0x7c6,
        false,
    );
    check_object(
        Diff::new(entry!(0x0084_3150, fields::read_u8_00843150(Ptr) -> u8)).family(&MAIN),
        1,
        0,
        0x14,
        false,
    );
}

#[test]
fn values_from_00831f70() {
    check_values(
        Diff::new(entry!(0x0083_1f70, fields::constant_00831f70(Ptr) -> u32)).family(&MAIN),
        1,
        false,
    );
    check_values(Diff::new(entry!(0x00c9_8250, fields::bs_send_debug_page_get_responce_buffer(Ptr, u32, u32, u32) -> u32)).family(&MAIN), 4, false);
}

#[test]
fn global_from_00839da0() {
    check_global(
        Diff::new(entry!(0x0083_9da0, fields::read_u32_00839da0() -> bool)).family(&MAIN),
        0,
        0x011d_d878,
        false,
    );
}
