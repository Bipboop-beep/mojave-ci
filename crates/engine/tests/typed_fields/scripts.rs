use super::{check_global, check_object, check_values};
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::scripts::{fields, SCRIPTS};

#[test]
fn values_from_005b5e40() {
    check_values(
        Diff::new(entry!(0x005b_5e40, fields::constant_005b5e40() -> u32)).family(&SCRIPTS),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x005d_43c0, fields::member_address_005d43c0(u32) -> u32))
            .family(&SCRIPTS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x005d_9660, fields::constant_005d9660() -> u32)).family(&SCRIPTS),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x005d_f5b0, fields::member_address_005df5b0(Ptr) -> Ptr))
            .family(&SCRIPTS),
        1,
        false,
    );
}

#[test]
fn object_from_005b6cb0() {
    check_object(
        Diff::new(entry!(0x005b_6cb0, fields::write_u8_005b6cb0(Ptr))).family(&SCRIPTS),
        1,
        0,
        1,
        false,
    );
    check_object(
        Diff::new(entry!(0x005b_92e0, fields::read_u32_005b92e0(Ptr) -> u32)).family(&SCRIPTS),
        1,
        0,
        0x59c,
        false,
    );
    check_object(
        Diff::new(entry!(0x005b_a180, fields::read_u8_005ba180(Ptr) -> u8)).family(&SCRIPTS),
        1,
        0,
        0x220,
        false,
    );
    check_object(
        Diff::new(entry!(0x005b_a360, fields::read_u8_005ba360(Ptr) -> u8)).family(&SCRIPTS),
        1,
        0,
        0x21d,
        false,
    );
    check_object(
        Diff::new(entry!(0x005b_a540, fields::read_u8_005ba540(Ptr) -> u8)).family(&SCRIPTS),
        1,
        0,
        0xb1,
        false,
    );
    check_object(
        Diff::new(entry!(0x005b_b4d0, fields::read_u8_005bb4d0(Ptr) -> u8)).family(&SCRIPTS),
        1,
        0,
        6,
        false,
    );
    check_object(
        Diff::new(entry!(0x005b_e4d0, fields::read_u32_005be4d0(Ptr) -> u32)).family(&SCRIPTS),
        1,
        0,
        0x7b8,
        false,
    );
    check_object(
        Diff::new(entry!(0x005b_f800, fields::write_u8_005bf800(Ptr, u8))).family(&SCRIPTS),
        2,
        0,
        0x124,
        false,
    );
    check_object(
        Diff::new(entry!(0x005b_f9c0, fields::write_u8_005bf9c0(Ptr, u8))).family(&SCRIPTS),
        2,
        0,
        0x18,
        false,
    );
    check_object(
        Diff::new(entry!(0x005b_fbb0, fields::write_f32_005bfbb0(Ptr, f32))).family(&SCRIPTS),
        2,
        0,
        0x58,
        true,
    );
    check_object(
        Diff::new(entry!(0x005b_fbd0, fields::write_f32_005bfbd0(Ptr, f32))).family(&SCRIPTS),
        2,
        0,
        0x60,
        true,
    );
    check_object(
        Diff::new(entry!(0x005c_1a30, fields::write_u8_005c1a30(Ptr, u8))).family(&SCRIPTS),
        2,
        0,
        0x7c4,
        false,
    );
    check_object(
        Diff::new(entry!(0x005c_1ae0, fields::write_u8_005c1ae0(Ptr))).family(&SCRIPTS),
        1,
        0,
        0x125,
        false,
    );
    check_object(
        Diff::new(entry!(0x005c_59c0, fields::write_f32_005c59c0(Ptr, f32))).family(&SCRIPTS),
        2,
        0,
        0x670,
        true,
    );
    check_object(
        Diff::new(entry!(0x005c_59e0, fields::write_f32_005c59e0(Ptr, f32))).family(&SCRIPTS),
        2,
        0,
        0x674,
        true,
    );
    check_object(
        Diff::new(entry!(0x005c_6b40, fields::write_u8_005c6b40(Ptr, u8))).family(&SCRIPTS),
        2,
        0,
        0x240,
        false,
    );
    check_object(
        Diff::new(entry!(0x005c_7870, fields::read_u8_005c7870(Ptr) -> u8)).family(&SCRIPTS),
        1,
        0,
        0x75c,
        false,
    );
    check_object(
        Diff::new(entry!(0x005c_de20, fields::read_i32_005cde20(Ptr) -> i32)).family(&SCRIPTS),
        1,
        0,
        0x654,
        false,
    );
    check_object(
        Diff::new(entry!(0x005c_e9d0, fields::write_u8_005ce9d0(Ptr, u8))).family(&SCRIPTS),
        2,
        0,
        0x125,
        false,
    );
    check_object(
        Diff::new(entry!(0x005d_0b80, fields::write_u8_005d0b80(Ptr, u8))).family(&SCRIPTS),
        2,
        0,
        0x80,
        false,
    );
    check_object(
        Diff::new(entry!(0x005d_10f0, fields::read_f32_005d10f0(Ptr) -> f32)).family(&SCRIPTS),
        1,
        0,
        0x544,
        true,
    );
    check_object(
        Diff::new(entry!(0x005d_1590, fields::write_u8_005d1590(Ptr, u8))).family(&SCRIPTS),
        2,
        0,
        0x66e,
        false,
    );
    check_object(
        Diff::new(entry!(0x005d_4ee0, fields::read_u8_005d4ee0(u32) -> u8)).family(&SCRIPTS),
        1,
        0,
        0x3a,
        false,
    );
    check_object(
        Diff::new(entry!(0x005d_5610, fields::write_u8_005d5610(u32, u8))).family(&SCRIPTS),
        2,
        0,
        0x184,
        false,
    );
}

#[test]
fn object_from_005d9f70() {
    check_object(
        Diff::new(entry!(0x005d_9f70, fields::write_u32_005d9f70(Ptr, u32))).family(&SCRIPTS),
        2,
        0,
        0x1b4,
        false,
    );
    check_object(
        Diff::new(entry!(0x005d_9f90, fields::read_u32_005d9f90(Ptr) -> u32)).family(&SCRIPTS),
        1,
        0,
        0x1b4,
        false,
    );
    check_object(
        Diff::new(entry!(0x005d_a7d0, fields::read_u32_005da7d0(Ptr) -> u32)).family(&SCRIPTS),
        1,
        0,
        0x508,
        false,
    );
    check_object(
        Diff::new(entry!(0x005d_a7f0, fields::read_u32_005da7f0(Ptr) -> u32)).family(&SCRIPTS),
        1,
        0,
        0x504,
        false,
    );
    check_object(
        Diff::new(entry!(0x005d_add0, fields::write_u8_005dadd0(Ptr, u8))).family(&SCRIPTS),
        2,
        0,
        0xdf2,
        false,
    );
    check_object(
        Diff::new(entry!(0x005d_b4c0, fields::write_u8_005db4c0(Ptr, u8))).family(&SCRIPTS),
        2,
        0,
        0x16c,
        false,
    );
    check_object(
        Diff::new(entry!(0x005d_c710, fields::write_u8_005dc710(Ptr, u8))).family(&SCRIPTS),
        2,
        0,
        0x7c7,
        false,
    );
    check_object(
        Diff::new(entry!(0x005d_c960, fields::read_u8_005dc960(Ptr) -> u8)).family(&SCRIPTS),
        1,
        0,
        1,
        false,
    );
    check_object(
        Diff::new(entry!(0x005d_c980, fields::read_u8_005dc980(Ptr) -> u8)).family(&SCRIPTS),
        1,
        0,
        0x64,
        false,
    );
    check_object(
        Diff::new(entry!(0x005d_d520, fields::write_u8_005dd520(Ptr, u8))).family(&SCRIPTS),
        2,
        0,
        0xd4,
        false,
    );
    check_object(
        Diff::new(entry!(0x005d_d540, fields::write_u8_005dd540(Ptr, u8))).family(&SCRIPTS),
        2,
        0,
        0xe3,
        false,
    );
    check_object(
        Diff::new(entry!(0x005d_e9b0, fields::write_u8_005de9b0(Ptr))).family(&SCRIPTS),
        1,
        0,
        0xe38,
        false,
    );
    check_object(
        Diff::new(entry!(0x005d_ef70, fields::read_u32_005def70(Ptr) -> u32)).family(&SCRIPTS),
        1,
        0,
        0x70,
        false,
    );
}

#[test]
fn global_from_005b6f60() {
    check_global(
        Diff::new(entry!(0x005b_6f60, fields::write_u8_005b6f60(u8))).family(&SCRIPTS),
        1,
        0x011f_158c,
        false,
    );
    check_global(
        Diff::new(entry!(0x005b_6f70, fields::read_u8_005b6f70() -> u8)).family(&SCRIPTS),
        0,
        0x011f_158c,
        false,
    );
    check_global(
        Diff::new(entry!(0x005b_7470, fields::read_u8_005b7470() -> u8)).family(&SCRIPTS),
        0,
        0x0119_b4e0,
        false,
    );
    check_global(
        Diff::new(entry!(0x005b_7480, fields::write_u8_005b7480(u8))).family(&SCRIPTS),
        1,
        0x0119_b4e0,
        false,
    );
    check_global(
        Diff::new(entry!(0x005b_9150, fields::write_u8_005b9150(u8))).family(&SCRIPTS),
        1,
        0x011c_beac,
        false,
    );
    check_global(
        Diff::new(entry!(0x005b_9160, fields::read_u8_005b9160() -> u8)).family(&SCRIPTS),
        0,
        0x011c_beac,
        false,
    );
    check_global(
        Diff::new(entry!(0x005b_9200, fields::write_u8_005b9200(u8))).family(&SCRIPTS),
        1,
        0x011c_3534,
        false,
    );
    check_global(
        Diff::new(entry!(0x005b_9210, fields::read_u8_005b9210() -> u8)).family(&SCRIPTS),
        0,
        0x011c_3534,
        false,
    );
    check_global(
        Diff::new(entry!(0x005b_a740, fields::read_u8_005ba740() -> u8)).family(&SCRIPTS),
        0,
        0x011f_91a7,
        false,
    );
    check_global(
        Diff::new(entry!(0x005b_a750, fields::write_u8_005ba750(u8))).family(&SCRIPTS),
        1,
        0x011f_91a7,
        false,
    );
    check_global(
        Diff::new(entry!(0x005b_ac80, fields::write_u32_005bac80(u32))).family(&SCRIPTS),
        1,
        0x011c_6f18,
        false,
    );
    check_global(
        Diff::new(entry!(0x005b_d5b0, fields::read_u32_005bd5b0() -> u32)).family(&SCRIPTS),
        0,
        0x011f_33f8,
        false,
    );
    check_global(
        Diff::new(entry!(0x005b_f7f0, fields::write_u32_005bf7f0(u32))).family(&SCRIPTS),
        1,
        0x011f_91b4,
        false,
    );
    check_global(
        Diff::new(entry!(0x005b_f8b0, fields::read_u8_005bf8b0() -> u8)).family(&SCRIPTS),
        0,
        0x011f_91dc,
        false,
    );
    check_global(
        Diff::new(entry!(0x005b_f8c0, fields::write_u8_005bf8c0(u8))).family(&SCRIPTS),
        1,
        0x011f_91dc,
        false,
    );
    check_global(
        Diff::new(entry!(0x005c_02f0, fields::read_u32_005c02f0() -> u32)).family(&SCRIPTS),
        0,
        0x011c_a830,
        false,
    );
    check_global(
        Diff::new(entry!(0x005c_1490, fields::read_u32_005c1490() -> u32)).family(&SCRIPTS),
        0,
        0x011c_61c4,
        false,
    );
    check_global(
        Diff::new(entry!(0x005c_25e0, fields::write_u8_005c25e0(u8))).family(&SCRIPTS),
        1,
        0x011c_abb8,
        false,
    );
    check_global(
        Diff::new(entry!(0x005c_42d0, fields::read_u8_005c42d0() -> u8)).family(&SCRIPTS),
        0,
        0x011d_ea2d,
        false,
    );
    check_global(
        Diff::new(entry!(0x005c_5a50, fields::read_u32_005c5a50() -> u32)).family(&SCRIPTS),
        0,
        0x011f_91f4,
        false,
    );
    check_global(
        Diff::new(entry!(0x005c_5a60, fields::write_u32_005c5a60(u32))).family(&SCRIPTS),
        1,
        0x011f_91f4,
        false,
    );
    check_global(
        Diff::new(entry!(0x005d_7930, fields::write_u8_005d7930(u8))).family(&SCRIPTS),
        1,
        0x0118_abb0,
        false,
    );
    check_global(
        Diff::new(entry!(0x005d_b260, fields::write_u32_005db260(u32))).family(&SCRIPTS),
        1,
        0x011d_cfa8,
        false,
    );
    check_global(
        Diff::new(entry!(0x005d_b280, fields::write_u32_005db280())).family(&SCRIPTS),
        0,
        0x011d_cfa8,
        false,
    );
}

#[test]
fn global_from_005db6e0() {
    check_global(
        Diff::new(entry!(0x005d_b6e0, fields::write_u8_005db6e0(u8))).family(&SCRIPTS),
        1,
        0x011f_5af1,
        false,
    );
    check_global(
        Diff::new(entry!(0x005d_d860, fields::write_u8_005dd860(u8))).family(&SCRIPTS),
        1,
        0x011d_59e0,
        false,
    );
    check_global(
        Diff::new(entry!(0x005d_e240, fields::write_u16_005de240(u16))).family(&SCRIPTS),
        1,
        0x011a_e75c,
        false,
    );
    check_global(
        Diff::new(entry!(0x005d_e2c0, fields::write_u16_005de2c0(u16))).family(&SCRIPTS),
        1,
        0x011a_fa9c,
        false,
    );
    check_global(
        Diff::new(entry!(0x005d_e410, fields::write_u32_005de410(u32))).family(&SCRIPTS),
        1,
        0x011a_f708,
        false,
    );
    check_global(
        Diff::new(entry!(0x005d_e490, fields::write_u32_005de490(u32))).family(&SCRIPTS),
        1,
        0x011a_f710,
        false,
    );
    check_global(
        Diff::new(entry!(0x005e_0080, fields::write_u8_005e0080(u8))).family(&SCRIPTS),
        1,
        0x011d_d437,
        false,
    );
}
