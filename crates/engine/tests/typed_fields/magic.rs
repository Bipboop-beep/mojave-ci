use super::{check_global, check_object, check_values};
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::magic::{fields, MAGIC};

#[test]
fn values_from_0040ca30() {
    check_values(
        Diff::new(entry!(0x0040_ca30, fields::constant_0040ca30(u32) -> i32)).family(&MAGIC),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0040_df90, fields::constant_0040df90() -> u32)).family(&MAGIC),
        0,
        false,
    );
    check_values(
        Diff::new(entry!(0x0068_2480, fields::constant_00682480(Ptr) -> u32)).family(&MAGIC),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0068_2800, fields::constant_00682800(Ptr) -> u32)).family(&MAGIC),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0068_2ac0, fields::constant_00682ac0(Ptr) -> u32)).family(&MAGIC),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0068_38a0, fields::constant_006838a0(Ptr) -> u32)).family(&MAGIC),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0068_8590, fields::constant_00688590(Ptr) -> u32)).family(&MAGIC),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0068_85d0, fields::constant_006885d0(Ptr) -> u32)).family(&MAGIC),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0068_8f80, fields::constant_00688f80(Ptr) -> u32)).family(&MAGIC),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0081_b6b0, fields::constant_0081b6b0(Ptr) -> u32)).family(&MAGIC),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0081_c5f0, fields::constant_0081c5f0(Ptr) -> u32)).family(&MAGIC),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0081_f310, fields::constant_0081f310(Ptr) -> u32)).family(&MAGIC),
        1,
        false,
    );
    check_values(
        Diff::new(entry!(0x0082_0b50, fields::member_address_00820b50(Ptr) -> u32)).family(&MAGIC),
        1,
        false,
    );
}

#[test]
fn object_from_0040e500() {
    check_object(
        Diff::new(entry!(0x0040_e500, fields::write_u32_0040e500(Ptr, u32))).family(&MAGIC),
        2,
        0,
        0x38,
        false,
    );
    check_object(
        Diff::new(entry!(
            0x0041_fd00,
            fields::non_actor_magic_caster_set_current_spell(Ptr, u32)
        ))
        .family(&MAGIC),
        2,
        0,
        0xc,
        false,
    );
    check_object(
        Diff::new(
            entry!(0x0061_9b40, fields::bs_temp_effect_debris_get_is_foreground_effect(Ptr) -> u8),
        )
        .family(&MAGIC),
        1,
        0,
        0x22,
        false,
    );
    check_object(
        Diff::new(entry!(0x0068_3850, fields::write_u32_00683850(Ptr))).family(&MAGIC),
        1,
        0,
        0,
        false,
    );
    check_object(
        Diff::new(entry!(0x0068_a810, fields::read_u32_0068a810(Ptr) -> u32)).family(&MAGIC),
        1,
        0,
        0x4c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0068_a830, fields::read_u32_0068a830(Ptr) -> u32)).family(&MAGIC),
        1,
        0,
        0x50,
        false,
    );
    check_object(
        Diff::new(entry!(0x0068_c8b0, fields::write_f32_0068c8b0(Ptr, f32))).family(&MAGIC),
        2,
        0,
        0xe8,
        true,
    );
    check_object(
        Diff::new(entry!(0x0082_0b90, fields::write_u32_00820b90(Ptr))).family(&MAGIC),
        1,
        0,
        0x64,
        false,
    );
    check_object(
        Diff::new(entry!(0x0082_0bb0, fields::write_u32_00820bb0(Ptr))).family(&MAGIC),
        1,
        0,
        0x64,
        false,
    );
    check_object(
        Diff::new(entry!(0x0082_0bd0, fields::write_u8_00820bd0(Ptr, u8))).family(&MAGIC),
        2,
        0,
        0x6c,
        false,
    );
    check_object(
        Diff::new(entry!(0x0082_0bf0, fields::read_u32_00820bf0(Ptr) -> u32)).family(&MAGIC),
        1,
        0,
        0x6a4,
        false,
    );
    check_object(
        Diff::new(entry!(0x0082_1640, fields::read_f32_00821640(Ptr) -> f32)).family(&MAGIC),
        1,
        0,
        0x134,
        true,
    );
    check_object(
        Diff::new(entry!(0x0082_1660, fields::read_f32_00821660(Ptr) -> f32)).family(&MAGIC),
        1,
        0,
        0x138,
        true,
    );
    check_object(
        Diff::new(entry!(0x0082_1680, fields::read_f32_00821680(Ptr) -> f32)).family(&MAGIC),
        1,
        0,
        0x140,
        true,
    );
    check_object(
        Diff::new(entry!(0x0082_16a0, fields::read_f32_008216a0(Ptr) -> f32)).family(&MAGIC),
        1,
        0,
        0x148,
        true,
    );
}

#[test]
fn global_from_00683a60() {
    check_global(
        Diff::new(entry!(0x0068_3a60, fields::read_u32_00683a60() -> u32)).family(&MAGIC),
        0,
        0x011f_5b04,
        false,
    );
    check_global(
        Diff::new(entry!(0x0068_8460, fields::read_u32_00688460() -> u32)).family(&MAGIC),
        0,
        0x011c_6228,
        false,
    );
    check_global(
        Diff::new(entry!(0x0068_c8d0, fields::read_u32_0068c8d0() -> u32)).family(&MAGIC),
        0,
        0x011c_622c,
        false,
    );
}
