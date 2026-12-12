use super::{check_global, check_object, check_values};
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::cell_refs::{fields, CELL_REFS};

#[test]
fn global_from_00435dd0() {
    check_global(
        Diff::new(entry!(0x0043_5dd0, fields::read_f32_00435dd0() -> f32)).family(&CELL_REFS),
        0,
        0x011f_1bf0,
        true,
    );
    check_global(
        Diff::new(entry!(0x0043_bce0, fields::read_u32_0043bce0() -> bool)).family(&CELL_REFS),
        0,
        0x011f_6388,
        false,
    );
    check_global(
        Diff::new(entry!(0x0043_bd00, fields::read_u32_0043bd00() -> u32)).family(&CELL_REFS),
        0,
        0x011f_6388,
        false,
    );
    check_global(
        Diff::new(entry!(0x0043_c4b0, fields::read_u32_0043c4b0() -> u32)).family(&CELL_REFS),
        0,
        0x011f_4748,
        false,
    );
    check_global(
        Diff::new(entry!(0x0044_8a80, fields::read_u32_00448a80() -> u32)).family(&CELL_REFS),
        0,
        0x0120_2ddc,
        false,
    );
    check_global(
        Diff::new(entry!(0x0044_ada0, fields::write_u8_0044ada0(u8))).family(&CELL_REFS),
        1,
        0x0120_2df0,
        false,
    );
    check_global(
        Diff::new(entry!(0x0045_0430, fields::write_u32_00450430(u32))).family(&CELL_REFS),
        1,
        0x011f_4300,
        false,
    );
    check_global(
        Diff::new(entry!(0x0045_0440, fields::write_u8_00450440(u8))).family(&CELL_REFS),
        1,
        0x0120_2d62,
        false,
    );
    check_global(
        Diff::new(entry!(0x0045_0450, fields::write_u32_00450450(u32))).family(&CELL_REFS),
        1,
        0x0126_77b8,
        false,
    );
    check_global(
        Diff::new(entry!(0x0045_0460, fields::write_f32_00450460(f32))).family(&CELL_REFS),
        1,
        0x011a_fe70,
        true,
    );
    check_global(
        Diff::new(entry!(0x0045_0490, fields::write_u8_00450490(u8))).family(&CELL_REFS),
        1,
        0x011a_fe59,
        false,
    );
    check_global(
        Diff::new(entry!(0x0045_04a0, fields::write_f32_004504a0(f32))).family(&CELL_REFS),
        1,
        0x0126_77c0,
        true,
    );
    check_global(
        Diff::new(entry!(0x0045_04b0, fields::write_f32_004504b0(f32))).family(&CELL_REFS),
        1,
        0x0126_77bc,
        true,
    );
    check_global(
        Diff::new(entry!(0x0045_04c0, fields::write_f32_004504c0(f32))).family(&CELL_REFS),
        1,
        0x011a_fe74,
        true,
    );
    check_global(
        Diff::new(entry!(0x0045_04d0, fields::write_f32_004504d0(f32))).family(&CELL_REFS),
        1,
        0x011a_fe78,
        true,
    );
    check_global(
        Diff::new(entry!(0x0045_04e0, fields::write_u32_004504e0(u32))).family(&CELL_REFS),
        1,
        0x011a_fe7c,
        false,
    );
    check_global(
        Diff::new(entry!(0x0045_0510, fields::write_f32_00450510(f32))).family(&CELL_REFS),
        1,
        0x011a_d7e4,
        true,
    );
    check_global(
        Diff::new(entry!(0x0045_0520, fields::write_f32_00450520(f32))).family(&CELL_REFS),
        1,
        0x011a_d7e8,
        true,
    );
    check_global(
        Diff::new(entry!(0x0045_0530, fields::write_f32_00450530(f32))).family(&CELL_REFS),
        1,
        0x011a_d7ec,
        true,
    );
    check_global(
        Diff::new(entry!(0x0045_0540, fields::write_f32_00450540(f32))).family(&CELL_REFS),
        1,
        0x011a_d7f0,
        true,
    );
    check_global(
        Diff::new(entry!(0x0045_0550, fields::write_f32_00450550(f32))).family(&CELL_REFS),
        1,
        0x011a_d7f4,
        true,
    );
    check_global(
        Diff::new(entry!(0x0045_0560, fields::write_u8_00450560(u8))).family(&CELL_REFS),
        1,
        0x011f_4460,
        false,
    );
    check_global(
        Diff::new(entry!(0x0045_05d0, fields::write_u32_004505d0(u32))).family(&CELL_REFS),
        1,
        0x0126_7b68,
        false,
    );
    check_global(
        Diff::new(entry!(0x0045_05e0, fields::write_u32_004505e0(u32))).family(&CELL_REFS),
        1,
        0x0126_7b64,
        false,
    );
}

#[test]
fn global_from_00450670() {
    check_global(
        Diff::new(entry!(0x0045_0670, fields::write_f32_00450670(f32))).family(&CELL_REFS),
        1,
        0x011b_0128,
        true,
    );
    check_global(
        Diff::new(entry!(0x0045_0680, fields::write_f32_00450680(f32))).family(&CELL_REFS),
        1,
        0x011b_0150,
        true,
    );
    check_global(
        Diff::new(entry!(0x0045_0690, fields::write_f32_00450690(f32))).family(&CELL_REFS),
        1,
        0x0126_7bc0,
        true,
    );
    check_global(
        Diff::new(entry!(0x0045_06a0, fields::write_u32_004506a0(u32))).family(&CELL_REFS),
        1,
        0x0120_2e08,
        false,
    );
    check_global(
        Diff::new(entry!(0x0045_1520, fields::write_u8_00451520(u8))).family(&CELL_REFS),
        1,
        0x0118_9184,
        false,
    );
    check_global(
        Diff::new(entry!(0x0045_1590, fields::write_u8_00451590(u8))).family(&CELL_REFS),
        1,
        0x011a_d86c,
        false,
    );
    check_global(
        Diff::new(entry!(0x004a_0ea0, fields::read_u32_004a0ea0() -> u32)).family(&CELL_REFS),
        0,
        0x011f_91a8,
        false,
    );
    check_global(
        Diff::new(entry!(0x004a_2c60, fields::read_u32_004a2c60() -> u32)).family(&CELL_REFS),
        0,
        0x011c_61d0,
        false,
    );
    check_global(
        Diff::new(entry!(0x004a_b220, fields::read_u32_004ab220() -> Ptr)).family(&CELL_REFS),
        0,
        0x011c_61e4,
        false,
    );
    check_global(
        Diff::new(entry!(0x004a_d1b0, fields::read_u32_004ad1b0() -> u32)).family(&CELL_REFS),
        0,
        0x011f_4300,
        false,
    );
    check_global(
        Diff::new(entry!(0x004a_d1c0, fields::read_u8_004ad1c0() -> u8)).family(&CELL_REFS),
        0,
        0x011a_94a8,
        false,
    );
    check_global(
        Diff::new(entry!(0x004a_e780, fields::read_u32_004ae780() -> Ptr)).family(&CELL_REFS),
        0,
        0x011c_61e8,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c010, fields::write_u8_004dc010(u8))).family(&CELL_REFS),
        1,
        0x011f_4508,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c040, fields::read_u32_004dc040() -> u32)).family(&CELL_REFS),
        0,
        0x0126_f0d8,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c050, fields::write_u8_004dc050(u8))).family(&CELL_REFS),
        1,
        0x011a_9594,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c090, fields::write_u8_004dc090(u8))).family(&CELL_REFS),
        1,
        0x011f_9180,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c0a0, fields::read_u8_004dc0a0() -> u8)).family(&CELL_REFS),
        0,
        0x011f_9180,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c0b0, fields::read_i32_004dc0b0() -> i32)).family(&CELL_REFS),
        0,
        0x011f_94b8,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c100, fields::write_u32_004dc100(u32))).family(&CELL_REFS),
        1,
        0x011f_916c,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c1e0, fields::read_u32_004dc1e0() -> u32)).family(&CELL_REFS),
        0,
        0x011c_6fbc,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c1f0, fields::read_i32_004dc1f0() -> i32)).family(&CELL_REFS),
        0,
        0x0118_947c,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c200, fields::read_i32_004dc200() -> i32)).family(&CELL_REFS),
        0,
        0x0118_9480,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c220, fields::read_u32_004dc220() -> u32)).family(&CELL_REFS),
        0,
        0x0118_9478,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c230, fields::read_u32_004dc230() -> u32)).family(&CELL_REFS),
        0,
        0x011c_70d4,
        false,
    );
}

#[test]
fn global_from_004dc240() {
    check_global(
        Diff::new(entry!(0x004d_c240, fields::read_u32_004dc240() -> u32)).family(&CELL_REFS),
        0,
        0x011c_70d8,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c250, fields::read_u32_004dc250() -> u32)).family(&CELL_REFS),
        0,
        0x0118_9464,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c260, fields::read_u32_004dc260() -> u32)).family(&CELL_REFS),
        0,
        0x011c_70d0,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c270, fields::read_u32_004dc270() -> u32)).family(&CELL_REFS),
        0,
        0x0118_9470,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c280, fields::read_u32_004dc280() -> u32)).family(&CELL_REFS),
        0,
        0x0118_9474,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c290, fields::read_u32_004dc290() -> u32)).family(&CELL_REFS),
        0,
        0x011c_70cc,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_c2a0, fields::read_u32_004dc2a0() -> u32)).family(&CELL_REFS),
        0,
        0x011c_6fb0,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_cd80, fields::read_u32_004dcd80() -> u32)).family(&CELL_REFS),
        0,
        0x0118_9468,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_cd90, fields::read_u32_004dcd90() -> u32)).family(&CELL_REFS),
        0,
        0x0118_946c,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_e070, fields::read_u8_004de070() -> u8)).family(&CELL_REFS),
        0,
        0x011c_70ed,
        false,
    );
    check_global(
        Diff::new(entry!(0x004d_e0e0, fields::read_f32_004de0e0() -> f32)).family(&CELL_REFS),
        0,
        0x0118_9494,
        true,
    );
    check_global(
        Diff::new(entry!(0x004e_3c40, fields::read_u8_004e3c40() -> u8)).family(&CELL_REFS),
        0,
        0x011c_7a58,
        false,
    );
    check_global(
        Diff::new(entry!(0x004e_4680, fields::read_u32_004e4680() -> u32)).family(&CELL_REFS),
        0,
        0x011f_fe44,
        false,
    );
    check_global(
        Diff::new(entry!(0x004e_69d0, fields::read_u32_004e69d0() -> u32)).family(&CELL_REFS),
        0,
        0x011f_f370,
        false,
    );
    check_global(
        Diff::new(entry!(0x004e_6a60, fields::read_u32_004e6a60() -> u32)).family(&CELL_REFS),
        0,
        0x011f_fff8,
        false,
    );
    check_global(
        Diff::new(entry!(0x004e_6a70, fields::read_u32_004e6a70() -> u32)).family(&CELL_REFS),
        0,
        0x0120_006c,
        false,
    );
    check_global(
        Diff::new(entry!(0x0053_9f40, fields::read_u32_00539f40() -> u32)).family(&CELL_REFS),
        0,
        0x011f_94bc,
        false,
    );
    check_global(
        Diff::new(entry!(0x0054_6a90, fields::read_u32_00546a90() -> u32)).family(&CELL_REFS),
        0,
        0x011c_9520,
        false,
    );
    check_global(
        Diff::new(entry!(0x0055_2ba0, fields::read_u32_00552ba0() -> u32)).family(&CELL_REFS),
        0,
        0x011d_6e2c,
        false,
    );
    check_global(
        Diff::new(entry!(0x0055_ac70, fields::read_u32_0055ac70() -> u32)).family(&CELL_REFS),
        0,
        0x011d_ea24,
        false,
    );
    check_global(
        Diff::new(entry!(0x0057_43f0, fields::write_u8_005743f0())).family(&CELL_REFS),
        0,
        0x011d_d435,
        false,
    );
    check_global(
        Diff::new(entry!(0x0057_5c90, fields::write_u8_00575c90(u8))).family(&CELL_REFS),
        1,
        0x011c_7a58,
        false,
    );
}

#[test]
fn object_from_00437b90() {
    check_object(
        Diff::new(entry!(0x0043_7b90, fields::read_u32_00437b90(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0043_b1d0, fields::read_u32_0043b1d0(Ptr) -> u32)).family(&CELL_REFS),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0043_c030, fields::read_u32_0043c030(Ptr) -> u32)).family(&CELL_REFS),
        1,
        0,
        0x1c8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0043_c3b0, fields::read_u32_0043c3b0(Ptr) -> u32)).family(&CELL_REFS),
        1,
        0,
        0xc,
        false,
    );
    check_object(
        Diff::new(entry!(0x0043_c470, fields::read_u8_0043c470(Ptr) -> u8)).family(&CELL_REFS),
        1,
        0,
        3,
        false,
    );
    check_object(
        Diff::new(entry!(0x0043_f010, fields::read_u32_0043f010(Ptr) -> Ptr)).family(&CELL_REFS),
        1,
        0,
        0x2b0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0044_1b00, fields::read_u32_00441b00(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        0x1c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0044_2a80, fields::write_u32_00442a80(Ptr, u32))).family(&CELL_REFS),
        2,
        0,
        0x78,
        false,
    );
    check_object(
        Diff::new(entry!(0x0044_4d20, fields::read_u32_00444d20(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        0x244,
        false,
    );
    check_object(
        Diff::new(entry!(0x0044_8a20, fields::read_u32_00448a20(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0044_b4b0, fields::write_u32_0044b4b0(Ptr))).family(&CELL_REFS),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0044_d7f0, fields::write_u32_0044d7f0(Ptr) -> Ptr)).family(&CELL_REFS),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0045_0b40, fields::write_u8_00450b40(Ptr, u8))).family(&CELL_REFS),
        2,
        0,
        0x61d,
        false,
    );
    check_object(
        Diff::new(entry!(0x0045_0fd0, fields::read_u8_00450fd0(Ptr) -> u8)).family(&CELL_REFS),
        1,
        0,
        0x26,
        false,
    );
    check_object(
        Diff::new(entry!(0x0045_12a0, fields::write_u8_004512a0(Ptr, u8))).family(&CELL_REFS),
        2,
        0,
        0x26,
        false,
    );
    check_object(
        Diff::new(entry!(0x0045_16b0, fields::read_u8_004516b0(Ptr) -> u8)).family(&CELL_REFS),
        1,
        0,
        0x61a,
        false,
    );
    check_object(
        Diff::new(entry!(0x0045_1cd0, fields::read_u8_00451cd0(Ptr) -> u8)).family(&CELL_REFS),
        1,
        0,
        0x54,
        false,
    );
    check_object(
        Diff::new(entry!(0x0045_2370, fields::read_u32_00452370(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x004a_0350, fields::read_u8_004a0350(Ptr) -> u8)).family(&CELL_REFS),
        1,
        0,
        0x2d,
        false,
    );
    check_object(
        Diff::new(entry!(0x004a_0d90, fields::read_f32_004a0d90(Ptr) -> f32)).family(&CELL_REFS),
        1,
        0,
        0x11c,
        true,
    );
    check_object(
        Diff::new(entry!(0x004a_0db0, fields::read_f32_004a0db0(Ptr) -> f32)).family(&CELL_REFS),
        1,
        0,
        0x120,
        true,
    );
    check_object(
        Diff::new(entry!(0x004a_1020, fields::write_u32_004a1020(Ptr, u32))).family(&CELL_REFS),
        2,
        0,
        0x194,
        false,
    );
    check_object(
        Diff::new(entry!(0x004a_1040, fields::write_u32_004a1040(Ptr, u32))).family(&CELL_REFS),
        2,
        0,
        0x19c,
        false,
    );
    check_object(
        Diff::new(entry!(0x004a_3ae0, fields::write_u32_004a3ae0(Ptr))).family(&CELL_REFS),
        1,
        0,
        0,
        false,
    );
}

#[test]
fn object_from_004a4120() {
    check_object(
        Diff::new(entry!(0x004a_4120, fields::read_u8_004a4120(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        0x1d,
        false,
    );
    check_object(
        Diff::new(entry!(0x004a_4160, fields::read_u8_004a4160(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        0x1d,
        false,
    );
    check_object(
        Diff::new(entry!(0x004a_41a0, fields::read_u8_004a41a0(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        0x1d,
        false,
    );
    check_object(
        Diff::new(entry!(0x004a_b730, fields::read_u8_004ab730(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        0x100,
        false,
    );
    check_object(
        Diff::new(entry!(0x004a_d010, fields::read_u8_004ad010(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        0x100,
        false,
    );
    check_object(
        Diff::new(entry!(0x004a_e8f0, fields::read_u8_004ae8f0(Ptr) -> u8)).family(&CELL_REFS),
        1,
        0,
        0x14,
        false,
    );
    check_object(
        Diff::new(entry!(0x004d_c020, fields::read_u32_004dc020(Ptr) -> Ptr)).family(&CELL_REFS),
        1,
        0,
        0x288,
        false,
    );
    check_object(
        Diff::new(entry!(0x004d_c1c0, fields::read_u32_004dc1c0(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        4,
        false,
    );
    check_object(
        Diff::new(entry!(0x004d_cd60, fields::read_u8_004dcd60(Ptr) -> u8)).family(&CELL_REFS),
        1,
        0,
        0x140,
        false,
    );
    check_object(
        Diff::new(entry!(0x004d_d220, fields::read_u32_004dd220(Ptr) -> u32)).family(&CELL_REFS),
        1,
        0,
        0x5c8,
        false,
    );
    check_object(
        Diff::new(entry!(0x004e_3c20, fields::write_u32_004e3c20(Ptr))).family(&CELL_REFS),
        1,
        0,
        0x10,
        false,
    );
    check_object(
        Diff::new(entry!(0x004e_4690, fields::read_u8_004e4690(u32) -> u8)).family(&CELL_REFS),
        1,
        0,
        0x2b8,
        false,
    );
    check_object(
        Diff::new(entry!(0x004e_6560, fields::read_u16_004e6560(u32) -> u16)).family(&CELL_REFS),
        1,
        0,
        0x110,
        false,
    );
    check_object(
        Diff::new(entry!(0x004e_9530, fields::read_u32_004e9530(u32) -> u32)).family(&CELL_REFS),
        1,
        0,
        0x200,
        false,
    );
    check_object(
        Diff::new(entry!(0x004e_a860, fields::write_u8_004ea860(u32, u8))).family(&CELL_REFS),
        2,
        0,
        0x164,
        false,
    );
    check_object(
        Diff::new(entry!(0x004e_c7c0, fields::write_u8_004ec7c0(u32, u8))).family(&CELL_REFS),
        2,
        0,
        0x165,
        false,
    );
    check_object(
        Diff::new(entry!(0x004e_caf0, fields::read_u32_004ecaf0(u32) -> u32)).family(&CELL_REFS),
        1,
        0,
        0x8b8,
        false,
    );
    check_object(
        Diff::new(entry!(0x004e_d270, fields::read_u8_004ed270(u32) -> bool)).family(&CELL_REFS),
        1,
        0,
        0xeb,
        false,
    );
    check_object(
        Diff::new(entry!(0x0052_8790, fields::read_u8_00528790(Ptr) -> u8)).family(&CELL_REFS),
        1,
        0,
        0x60,
        false,
    );
    check_object(
        Diff::new(entry!(0x0052_8800, fields::write_u32_00528800(Ptr))).family(&CELL_REFS),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0052_9ea0, fields::read_u8_00529ea0(Ptr) -> u8)).family(&CELL_REFS),
        1,
        0,
        0x20,
        false,
    );
    check_object(
        Diff::new(entry!(0x0054_07b0, fields::write_u8_005407b0(Ptr, u8))).family(&CELL_REFS),
        2,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0054_2d20, fields::read_u8_00542d20(Ptr) -> u8)).family(&CELL_REFS),
        1,
        0,
        0x619,
        false,
    );
    check_object(
        Diff::new(entry!(0x0054_54d0, fields::read_u32_005454d0(Ptr) -> Ptr)).family(&CELL_REFS),
        1,
        0,
        0x760,
        false,
    );
}

#[test]
fn object_from_005468d0() {
    check_object(
        Diff::new(entry!(0x0054_68d0, fields::write_u32_005468d0(Ptr, u32))).family(&CELL_REFS),
        2,
        0,
        0xb0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0054_6950, fields::read_u32_00546950(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        0x244,
        false,
    );
    check_object(
        Diff::new(entry!(0x0054_9580, fields::read_u32_00549580(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0055_2490, fields::read_u8_00552490(Ptr) -> u8)).family(&CELL_REFS),
        1,
        0,
        0x41,
        false,
    );
    check_object(
        Diff::new(entry!(0x0055_24b0, fields::read_u8_005524b0(Ptr) -> u8)).family(&CELL_REFS),
        1,
        0,
        0x8c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0055_2bb0, fields::read_u8_00552bb0(Ptr) -> u8)).family(&CELL_REFS),
        1,
        0,
        0x210,
        false,
    );
    check_object(
        Diff::new(entry!(0x0055_2da0, fields::read_u8_00552da0(Ptr) -> u8)).family(&CELL_REFS),
        1,
        0,
        0x26,
        false,
    );
    check_object(
        Diff::new(entry!(0x0055_4650, fields::write_u32_00554650(Ptr))).family(&CELL_REFS),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0055_70b0, fields::read_u32_005570b0(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        0,
        false,
    );
    check_object(Diff::new(entry!(0x0055_7d30, fields::tes_object_cell_all3d_with_visible_distant_fading_in(Ptr) -> u8)).family(&CELL_REFS), 1, 0,0xd0, false);
    check_object(
        Diff::new(entry!(0x0055_abe0, fields::read_u32_0055abe0(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        8,
        false,
    );
    check_object(
        Diff::new(entry!(0x0055_ac20, fields::write_u32_0055ac20(Ptr))).family(&CELL_REFS),
        1,
        0,
        0x638,
        false,
    );
    check_object(
        Diff::new(entry!(0x0055_b9a0, fields::read_u8_0055b9a0(Ptr) -> u8)).family(&CELL_REFS),
        1,
        0,
        0x2a,
        false,
    );
    check_object(
        Diff::new(entry!(0x0055_f5b0, fields::read_u32_0055f5b0(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        0x48,
        false,
    );
    check_object(
        Diff::new(entry!(0x0056_09f0, fields::read_i8_005609f0(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0056_0cf0, fields::write_f32_00560cf0(Ptr, f32))).family(&CELL_REFS),
        2,
        0,
        8,
        true,
    );
    check_object(
        Diff::new(entry!(0x0056_21d0, fields::read_u32_005621d0(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        0x244,
        false,
    );
    check_object(
        Diff::new(entry!(0x0056_2d00, fields::read_u32_00562d00(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        0x28,
        false,
    );
    check_object(
        Diff::new(entry!(0x0056_8ab0, fields::write_u8_00568ab0(Ptr, u8))).family(&CELL_REFS),
        2,
        0,
        0xe,
        false,
    );
    check_object(
        Diff::new(entry!(0x0056_e350, fields::write_u8_0056e350(Ptr))).family(&CELL_REFS),
        1,
        0,
        0x14,
        false,
    );
    check_object(
        Diff::new(entry!(0x0057_2fa0, fields::read_u8_00572fa0(Ptr) -> u8)).family(&CELL_REFS),
        1,
        0,
        0x61f,
        false,
    );
    check_object(
        Diff::new(entry!(0x0057_37e0, fields::read_u8_005737e0(Ptr) -> u8)).family(&CELL_REFS),
        1,
        0,
        0x64c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0057_3f20, fields::write_f32_00573f20(Ptr, f32))).family(&CELL_REFS),
        2,
        0,
        0x544,
        true,
    );
    check_object(
        Diff::new(entry!(0x0057_60e0, fields::read_u32_005760e0(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        8,
        false,
    );
}

#[test]
fn object_from_00577310() {
    check_object(
        Diff::new(entry!(0x0057_7310, fields::read_f32_00577310(Ptr) -> f32)).family(&CELL_REFS),
        1,
        0,
        0xe04,
        true,
    );
    check_object(
        Diff::new(entry!(0x0057_8770, fields::read_u32_00578770(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        0x34,
        false,
    );
    check_object(
        Diff::new(entry!(0x0057_9200, fields::read_u8_00579200(Ptr) -> bool)).family(&CELL_REFS),
        1,
        0,
        0x25,
        false,
    );
    check_object(
        Diff::new(entry!(0x0057_a9d0, fields::write_u32_0057a9d0(Ptr) -> Ptr)).family(&CELL_REFS),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0057_bd60, fields::write_u32_0057bd60(Ptr, u32))).family(&CELL_REFS),
        2,
        0,
        0x70,
        false,
    );
    check_object(
        Diff::new(entry!(0x0071_2380, fields::queued_file_load_get_file_index(Ptr) -> u8))
            .family(&CELL_REFS),
        1,
        0,
        0x34,
        false,
    );
}

#[test]
fn values_from_00438220() {
    check_values(
        Diff::new(entry!(0x0043_8220, fields::constant_00438220() -> u32)).family(&CELL_REFS),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0043_b290, fields::constant_0043b290() -> u32)).family(&CELL_REFS),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0043_c490, fields::member_address_0043c490(Ptr) -> Ptr))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0044_6ef0, fields::constant_00446ef0() -> u32)).family(&CELL_REFS),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x004a_0f50, fields::bs_culling_process_get_rtti(Ptr) -> u32))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004a_60e0, fields::bs_occlusion_plane_get_rtti(Ptr) -> u32))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(
            entry!(0x004a_6100, fields::bs_occlusion_plane_q_debug_geom_shape_size(Ptr) -> u32),
        )
        .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004a_62c0, fields::bs_portal_get_rtti(Ptr) -> u32)).family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004a_7020, fields::bs_multi_bound_aabb_get_rtti(Ptr) -> u32))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(
            entry!(0x004a_7030, fields::bs_multi_bound_aabb_q_debug_geom_shape_size(Ptr) -> u32),
        )
        .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004a_70f0, fields::bs_multi_bound_obb_get_rtti(Ptr) -> u32))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004a_7b90, fields::bs_multi_bound_sphere_get_rtti(Ptr) -> u32))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004a_f340, fields::constant_004af340() -> u32)).family(&CELL_REFS),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x004a_f350, fields::constant_004af350() -> u32)).family(&CELL_REFS),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x004a_f860, fields::constant_004af860(Ptr) -> bool)).family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004d_a650, fields::member_address_004da650(Ptr) -> Ptr))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004d_c110, fields::constant_004dc110() -> u32)).family(&CELL_REFS),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x004d_c2c0, fields::constant_004dc2c0() -> u32)).family(&CELL_REFS),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x004d_ead0, fields::constant_004dead0(Ptr) -> u32)).family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004e_0530, fields::bs_splatter_extra_data_get_rtti(Ptr) -> u32))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004e_3260, fields::constant_004e3260() -> u32)).family(&CELL_REFS),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x004e_a950, fields::member_address_004ea950(u32) -> u32))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004e_a970, fields::constant_004ea970() -> u32)).family(&CELL_REFS),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x004e_c7b0, fields::constant_004ec7b0() -> u32)).family(&CELL_REFS),
        0,
        false,
    );
}

#[test]
fn values_from_004ed180() {
    check_values(
        Diff::new(entry!(0x004e_d180, fields::constant_004ed180() -> u32)).family(&CELL_REFS),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x004e_d1f0, fields::member_address_004ed1f0(u32) -> u32))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x004e_d210, fields::member_address_004ed210(u32) -> u32))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0052_9530, fields::ni_object_get_rtti(Ptr) -> u32)).family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0055_78e0, fields::constant_005578e0(Ptr, u32, u32, u32) -> u32))
            .family(&CELL_REFS),
        4,
        false,
    );
    check_values(
        Diff::new(entry!(0x0055_ac00, fields::member_address_0055ac00(Ptr) -> Ptr))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0056_9910, fields::constant_00569910() -> u32)).family(&CELL_REFS),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0056_e410, fields::bhk_phantom_get_rtti(Ptr) -> u32)).family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0056_e450, fields::bhk_shape_phantom_get_rtti(Ptr) -> u32))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0056_e490, fields::bhk_simple_shape_phantom_get_rtti(Ptr) -> u32))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0056_e4a0, fields::constant_0056e4a0(Ptr) -> u32)).family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0056_e5d0, fields::bhk_aabb_phantom_get_rtti(Ptr) -> u32))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0056_e730, fields::bhk_shape_get_rtti(Ptr) -> u32)).family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0056_e770, fields::bhk_sphere_rep_shape_get_rtti(Ptr) -> u32))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0056_e7b0, fields::bhk_convex_shape_get_rtti(Ptr) -> u32))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0056_e7f0, fields::bhk_box_shape_get_rtti(Ptr) -> u32))
            .family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0056_e800, fields::constant_0056e800(Ptr) -> u32)).family(&CELL_REFS),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0056_e9f0, fields::bhk_sphere_shape_get_rtti(Ptr) -> u32))
            .family(&CELL_REFS),
        1,
        false,
    );
}
