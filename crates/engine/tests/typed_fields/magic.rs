use super::FieldDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::magic::{fields, MAGIC};

#[test]
fn values_from_0040ca30() {
    Diff::new(entry!(0x0040_ca30, fields::return_constant_1(u32) -> i32))
        .family(&MAGIC)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_df90, fields::return_zero_1() -> u32))
        .family(&MAGIC)
        .with_values(0, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_2480, fields::bstecreatetask_return_constant(Ptr) -> u32))
        .family(&MAGIC)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_2800, fields::bstempeffect_return_constant(Ptr) -> u32))
        .family(&MAGIC)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_2ac0, fields::bstempeffectdebris_return_constant(Ptr) -> u32))
        .family(&MAGIC)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_38a0, fields::bstempeffectgeometrydecal_return_constant_1(Ptr) -> u32))
        .family(&MAGIC)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_8590, fields::bstempeffectgeometrydecal_return_constant_2(Ptr) -> u32))
        .family(&MAGIC)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_85d0, fields::bstempeffectgeometrydecal_return_constant_3(Ptr) -> u32))
        .family(&MAGIC)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_8f80, fields::bstempeffectparticle_return_constant(Ptr) -> u32))
        .family(&MAGIC)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0081_b6b0, fields::magichiteffect_return_constant(Ptr) -> u32))
        .family(&MAGIC)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0081_c5f0, fields::magicmodelhiteffect_return_constant(Ptr) -> u32))
        .family(&MAGIC)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0081_f310, fields::magicshaderhiteffect_return_constant(Ptr) -> u32))
        .family(&MAGIC)
        .with_values(1, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_0b50, fields::magicshaderhiteffect_member_address_at_11c(Ptr) -> u32))
        .family(&MAGIC)
        .with_values(1, false)
        .run()
        .assert_same();
}

#[test]
fn object_from_0040e500() {
    Diff::new(entry!(
        0x0040_e500,
        fields::spellitem_write_u32_at_38(Ptr, u32)
    ))
    .family(&MAGIC)
    .with_object(2, 0, 0x38, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0041_fd00,
        fields::non_actor_magic_caster_set_current_spell(Ptr, u32)
    ))
    .family(&MAGIC)
    .with_object(2, 0, 0xc, false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0061_9b40, fields::bs_temp_effect_debris_get_is_foreground_effect(Ptr) -> u8),
    )
    .family(&MAGIC)
    .with_object(1, 0, 0x22, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0068_3850,
        fields::bstempeffectdebris_write_vtable_list_base(Ptr)
    ))
    .family(&MAGIC)
    .with_object(1, 0, 0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0068_a810, fields::bstempeffectparticle_read_u32_at_4c(Ptr) -> u32))
        .family(&MAGIC)
        .with_object(1, 0, 0x4c, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_a830, fields::bstempeffectparticle_read_u32_at_50(Ptr) -> u32))
        .family(&MAGIC)
        .with_object(1, 0, 0x50, false)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0068_c8b0,
        fields::bstempeffectsimpledecal_write_f32_at_e8(Ptr, f32)
    ))
    .family(&MAGIC)
    .with_object(2, 0, 0xe8, true)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_0b90,
        fields::magicshaderhiteffect_write_u32_at_64_1(Ptr)
    ))
    .family(&MAGIC)
    .with_object(1, 0, 0x64, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_0bb0,
        fields::magicshaderhiteffect_write_u32_at_64_2(Ptr)
    ))
    .family(&MAGIC)
    .with_object(1, 0, 0x64, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0082_0bd0,
        fields::magicshaderhiteffect_write_u8_at_6c(Ptr, u8)
    ))
    .family(&MAGIC)
    .with_object(2, 0, 0x6c, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0082_0bf0, fields::magicshaderhiteffect_read_u32_at_6a4(Ptr) -> u32))
        .family(&MAGIC)
        .with_object(1, 0, 0x6a4, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_1640, fields::magicshaderhiteffect_read_f32_at_134(Ptr) -> f32))
        .family(&MAGIC)
        .with_object(1, 0, 0x134, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_1660, fields::magicshaderhiteffect_read_f32_at_138(Ptr) -> f32))
        .family(&MAGIC)
        .with_object(1, 0, 0x138, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_1680, fields::magicshaderhiteffect_read_f32_at_140(Ptr) -> f32))
        .family(&MAGIC)
        .with_object(1, 0, 0x140, true)
        .run()
        .assert_same();
    Diff::new(entry!(0x0082_16a0, fields::magicshaderhiteffect_read_f32_at_148(Ptr) -> f32))
        .family(&MAGIC)
        .with_object(1, 0, 0x148, true)
        .run()
        .assert_same();
}

#[test]
fn global_from_00683a60() {
    Diff::new(entry!(0x0068_3a60, fields::bstempeffectgeometrydecal_read_global_u32() -> u32))
        .family(&MAGIC)
        .with_global(0, 0x011f_5b04, false)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0068_8460, fields::bstempeffectgeometrydecal_read_transient_name_word() -> u32),
    )
    .family(&MAGIC)
    .with_global(0, 0x011c_6228, false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0068_c8d0, fields::bstempeffectsimpledecal_read_permanent_name_word() -> u32),
    )
    .family(&MAGIC)
    .with_global(0, 0x011c_622c, false)
    .run()
    .assert_same();
}
