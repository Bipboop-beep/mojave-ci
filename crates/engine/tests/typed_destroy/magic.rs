use super::check_destroy;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::magic::{destroy, MAGIC};

#[test]
fn destroy_from_00402c60() {
    check_destroy(
        Diff::new(entry!(0x0040_2c60, destroy::destroy_00402c60(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x0040_2bc0,
    );
    check_destroy(
        Diff::new(
            entry!(0x0040_49a0, destroy::setting_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&MAGIC),
        0x0040_4950,
    );
    check_destroy(
        Diff::new(
            entry!(0x0040_49d0, destroy::setting_t_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&MAGIC),
        0x0040_4a00,
    );
    check_destroy(
        Diff::new(entry!(0x0040_4b40, destroy::destroy_00404b40(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x0040_4b70,
    );
    check_destroy(
        Diff::new(entry!(0x0040_4ca0, destroy::destroy_00404ca0(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x0040_4c00,
    );
    check_destroy(Diff::new(entry!(0x0040_4cd0, destroy::setting_collection_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC), 0x0040_4c80);
    check_destroy(
        Diff::new(entry!(0x0040_5200, destroy::destroy_00405200(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x0040_4da0,
    );
    check_destroy(
        Diff::new(entry!(0x0040_53a0, destroy::destroy_004053a0(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x0040_5370,
    );
    check_destroy(
        Diff::new(entry!(0x0040_53d0, destroy::destroy_004053d0(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x0040_5310,
    );
    check_destroy(
        Diff::new(entry!(0x0040_5400, destroy::destroy_00405400(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x0040_5250,
    );
    check_destroy(
        Diff::new(entry!(0x0040_7200, destroy::destroy_00407200(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x0040_7230,
    );
    check_destroy(
        Diff::new(entry!(0x0040_9b10, destroy::destroy_00409b10(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x0040_9b40,
    );
    check_destroy(
        Diff::new(entry!(0x0040_e290, destroy::destroy_0040e290(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x0040_e2c0,
    );
    check_destroy(
        Diff::new(entry!(0x0058_e890, destroy::destroy_0058e890(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x0058_e8c0,
    );
    check_destroy(
        Diff::new(entry!(0x005e_9830, destroy::destroy_005e9830(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x005e_9860,
    );
    check_destroy(
        Diff::new(
            entry!(0x0068_2490, destroy::ni_task_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        )
        .family(&MAGIC),
        0x0068_24c0,
    );
    check_destroy(
        Diff::new(entry!(0x0068_26a0, destroy::destroy_006826a0(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x0068_26f0,
    );
    check_destroy(Diff::new(entry!(0x0068_2830, destroy::bs_temp_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC), 0x0068_2860);
    check_destroy(Diff::new(entry!(0x0068_2ad0, destroy::bs_temp_effect_debris_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC), 0x0068_2f40);
    check_destroy(
        Diff::new(entry!(0x0068_3710, destroy::destroy_00683710(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x0068_3740,
    );
    check_destroy(
        Diff::new(entry!(0x0068_3780, destroy::destroy_00683780(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x0068_37f0,
    );
    check_destroy(Diff::new(entry!(0x0068_38d0, destroy::bs_temp_effect_geometry_decal_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC), 0x0068_8770);
    check_destroy(Diff::new(entry!(0x0068_85a0, destroy::ni_skin_instance_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC), 0x00a8_5580);
    check_destroy(Diff::new(entry!(0x0068_85e0, destroy::bs_dismember_skin_instance_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC), 0x0068_8610);
}

#[test]
fn destroy_from_00688f90() {
    check_destroy(Diff::new(entry!(0x0068_8f90, destroy::bs_temp_effect_particle_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC), 0x0068_9720);
    check_destroy(
        Diff::new(entry!(0x0068_abe0, destroy::destroy_0068abe0(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x0068_ab80,
    );
    check_destroy(
        Diff::new(entry!(0x0068_ac10, destroy::destroy_0068ac10(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x0068_ab60,
    );
    check_destroy(Diff::new(entry!(0x0068_ace0, destroy::bstempeffectsimpledecal_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC), 0x0068_b080);
    check_destroy(
        Diff::new(entry!(0x0068_eb50, destroy::destroy_0068eb50(Ptr, u32) -> Ptr)).family(&MAGIC),
        0x0068_eb30,
    );
    check_destroy(Diff::new(entry!(0x0081_b6d0, destroy::magic_hit_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC), 0x0081_b7b0);
    check_destroy(Diff::new(entry!(0x0081_c600, destroy::magic_model_hit_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC), 0x0081_c810);
    check_destroy(Diff::new(entry!(0x0081_f320, destroy::magic_shader_hit_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&MAGIC), 0x0081_f770);
}
