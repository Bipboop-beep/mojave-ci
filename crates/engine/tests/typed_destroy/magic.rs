use super::DestroyDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::magic::{destroy, MAGIC};

#[test]
fn destroy_from_00402c60() {
    Diff::new(entry!(0x0040_2c60, destroy::scalar_deleting_destructor_2(Ptr, u32) -> Ptr))
        .family(&MAGIC)
        .with_destroy(0x0040_2bc0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_49a0, destroy::setting_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&MAGIC)
        .with_destroy(0x0040_4950)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_49d0, destroy::setting_t_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&MAGIC)
        .with_destroy(0x0040_4a00)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0040_4b40, destroy::effectitem_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
    )
    .family(&MAGIC)
    .with_destroy(0x0040_4b70)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0040_4ca0, destroy::effectitem_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
    )
    .family(&MAGIC)
    .with_destroy(0x0040_4c00)
    .run()
    .assert_same();
    Diff::new(entry!(0x0040_4cd0, destroy::setting_collection_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC).with_destroy(0x0040_4c80).run().assert_same();
    Diff::new(
        entry!(0x0040_5200, destroy::effectitem_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
    )
    .family(&MAGIC)
    .with_destroy(0x0040_4da0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0040_53a0, destroy::ni_t_map_base_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
    )
    .family(&MAGIC)
    .with_destroy(0x0040_5370)
    .run()
    .assert_same();
    Diff::new(entry!(0x0040_53d0, destroy::ni_t_map_scalar_deleting_destructor_1(Ptr, u32) -> Ptr))
        .family(&MAGIC)
        .with_destroy(0x0040_5310)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_5400, destroy::ni_t_string_template_map_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC).with_destroy(0x0040_5250).run().assert_same();
    Diff::new(entry!(0x0040_7200, destroy::scalar_deleting_destructor_3(Ptr, u32) -> Ptr))
        .family(&MAGIC)
        .with_destroy(0x0040_7230)
        .run()
        .assert_same();
    Diff::new(entry!(0x0040_9b10, destroy::scalar_deleting_destructor_4(Ptr, u32) -> Ptr))
        .family(&MAGIC)
        .with_destroy(0x0040_9b40)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0040_e290, destroy::spellitem_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
    )
    .family(&MAGIC)
    .with_destroy(0x0040_e2c0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0058_e890, destroy::spellitem_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
    )
    .family(&MAGIC)
    .with_destroy(0x0058_e8c0)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005e_9830, destroy::spellitem_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
    )
    .family(&MAGIC)
    .with_destroy(0x005e_9860)
    .run()
    .assert_same();
    Diff::new(entry!(0x0068_2490, destroy::ni_task_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&MAGIC)
        .with_destroy(0x0068_24c0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_26a0, destroy::run_scalar_deleting_destructor_8(Ptr, u32) -> Ptr))
        .family(&MAGIC)
        .with_destroy(0x0068_26f0)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x0068_2830, destroy::bs_temp_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&MAGIC)
    .with_destroy(0x0068_2860)
    .run()
    .assert_same();
    Diff::new(entry!(0x0068_2ad0, destroy::bs_temp_effect_debris_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC).with_destroy(0x0068_2f40).run().assert_same();
    Diff::new(entry!(0x0068_3710, destroy::bstempeffectdebris_scalar_deleting_destructor_1(Ptr, u32) -> Ptr)).family(&MAGIC).with_destroy(0x0068_3740).run().assert_same();
    Diff::new(entry!(0x0068_3780, destroy::bstempeffectdebris_scalar_deleting_destructor_2(Ptr, u32) -> Ptr)).family(&MAGIC).with_destroy(0x0068_37f0).run().assert_same();
    Diff::new(entry!(0x0068_38d0, destroy::bs_temp_effect_geometry_decal_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC).with_destroy(0x0068_8770).run().assert_same();
    Diff::new(
        entry!(0x0068_85a0, destroy::ni_skin_instance_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&MAGIC)
    .with_destroy(0x00a8_5580)
    .run()
    .assert_same();
    Diff::new(entry!(0x0068_85e0, destroy::bs_dismember_skin_instance_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC).with_destroy(0x0068_8610).run().assert_same();
}

#[test]
fn destroy_from_00688f90() {
    Diff::new(entry!(0x0068_8f90, destroy::bs_temp_effect_particle_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC).with_destroy(0x0068_9720).run().assert_same();
    Diff::new(entry!(0x0068_abe0, destroy::scalar_deleting_destructor_64(Ptr, u32) -> Ptr))
        .family(&MAGIC)
        .with_destroy(0x0068_ab80)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_ac10, destroy::scalar_deleting_destructor_65(Ptr, u32) -> Ptr))
        .family(&MAGIC)
        .with_destroy(0x0068_ab60)
        .run()
        .assert_same();
    Diff::new(entry!(0x0068_ace0, destroy::bstempeffectsimpledecal_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC).with_destroy(0x0068_b080).run().assert_same();
    Diff::new(entry!(0x0068_eb50, destroy::bstempeffectsimpledecal_scalar_deleting_destructor_1(Ptr, u32) -> Ptr)).family(&MAGIC).with_destroy(0x0068_eb30).run().assert_same();
    Diff::new(
        entry!(0x0081_b6d0, destroy::magic_hit_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .family(&MAGIC)
    .with_destroy(0x0081_b7b0)
    .run()
    .assert_same();
    Diff::new(entry!(0x0081_c600, destroy::magic_model_hit_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC).with_destroy(0x0081_c810).run().assert_same();
    Diff::new(entry!(0x0081_f320, destroy::magic_shader_hit_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC).with_destroy(0x0081_f770).run().assert_same();
}
