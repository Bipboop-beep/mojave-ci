//! Scalar deleting destructors.
use crate::draw_f::memory::{release_after_destruction, Storage};
use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 00402c60
pub fn scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2bc0,
        crate::magic::lifecycle::tes_bound_object_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004049a0
pub fn setting_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4950,
        crate::magic::effect_processing::effectitem_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004049d0
pub fn setting_t_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4a00,
        crate::magic::operations::effectitem_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00404b40
pub fn effectitem_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4b70,
        crate::magic::operations::game_setting_collection_invoke(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00404ca0
pub fn effectitem_scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4c00,
        crate::magic::operations::effectitem_destruct_2(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00404cd0
pub fn setting_collection_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4c80,
        crate::magic::lifecycle::effectitem_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00405200
pub fn effectitem_scalar_deleting_destructor_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4da0,
        crate::magic::operations::effectitem_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004053a0
pub fn ni_t_map_base_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_5370,
        crate::magic::lifecycle::effectitem_destruct_2(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004053d0
pub fn ni_t_map_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_5310,
        crate::magic::operations::effectitem_destruct_4(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00405400
pub fn ni_t_string_template_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_5250,
        crate::magic::effect_item::fn_00405250(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00407200
pub fn scalar_deleting_destructor_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_7230,
        super::methods::destroy_effect_setting(e, this)
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00409b10
pub fn scalar_deleting_destructor_4(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9b40,
        crate::magic::lifecycle::destruct_2(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0040e290
pub fn spellitem_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_e2c0,
        crate::magic::lifecycle::spell_item_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0058e890
pub fn spellitem_scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_e8c0,
        crate::forms::lifecycle::bgs_impact_data_set_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005e9830
pub fn spellitem_scalar_deleting_destructor_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005e_9860,
        crate::dispatch::forward::bgs_perk_entry_forward(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00682490
pub fn ni_task_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0xc;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_24c0,
        crate::magic::lifecycle::bstecreatetask_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 006826a0
pub fn run_scalar_deleting_destructor_8(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_26f0,
        crate::magic::operations::destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00682830
pub fn bs_temp_effect_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0x18;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_2860,
        crate::magic::lifecycle::bs_temp_effect_destructor(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 00682ad0
pub fn bs_temp_effect_debris_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x24;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_2f40,
        crate::magic::operations::bs_temp_effect_debris_destructor(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 00683710
pub fn bstempeffectdebris_scalar_deleting_destructor_1(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_3740,
        crate::magic::operations::bstempeffectdebris_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00683780
pub fn bstempeffectdebris_scalar_deleting_destructor_2(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_37f0,
        crate::magic::lifecycle::bstempeffectdebris_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 006838d0
pub fn bs_temp_effect_geometry_decal_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x64;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_8770,
        crate::magic::effect_processing::bs_temp_effect_geometry_decal_destruct(
            e,
            crate::word_as(this)
        )
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 006885a0
pub fn ni_skin_instance_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0x34;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a8_5580,
        crate::dispatch::components::ni_skin_instance_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 006885e0
pub fn bs_dismember_skin_instance_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x40;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_8610,
        crate::magic::methods::bs_dismember_skin_instance_destructor(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 00688f90
pub fn bs_temp_effect_particle_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x74;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_9720,
        crate::magic::operations::bs_temp_effect_particle_destructor(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0068abe0
pub fn scalar_deleting_destructor_64(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_ab80,
        crate::magic::lifecycle::destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0068ac10
pub fn scalar_deleting_destructor_65(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0068_ab60,
        crate::dispatch::forward::forward_12(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0068ace0
pub fn bstempeffectsimpledecal_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x144;
    engine_core::typed_call!(crate::magic::FAMILY, 0x0068b080, crate::magic::effect_updates::bstempeffectsimpledecal_destructor(e, crate::word_as(this)); registers this);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0068eb50
pub fn bstempeffectsimpledecal_scalar_deleting_destructor_1(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_eb30,
        crate::magic::lifecycle::bstempeffectsimpledecal_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0081b6d0
pub fn magic_hit_effect_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0x28;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_b7b0,
        crate::magic::operations::magic_hit_effect_destructor(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0081c600
pub fn magic_model_hit_effect_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x3c;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_c810,
        crate::magic::methods::magic_model_hit_effect_destructor(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0081f320
pub fn magic_shader_hit_effect_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x6c;
    engine_core::typed_call!(crate::magic::FAMILY, 0x0081f770, crate::magic::effect_updates::magic_shader_hit_effect_destructor(e, crate::word_as(this)); registers this);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_2c60, scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x0040_49a0, setting_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0040_49d0, setting_t_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0040_4b40, effectitem_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0040_4ca0, effectitem_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x0040_4cd0, setting_collection_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0040_5200, effectitem_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
        entry!(0x0040_53a0, ni_t_map_base_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0040_53d0, ni_t_map_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0040_5400, ni_t_string_template_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0040_7200, scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
        entry!(0x0040_9b10, scalar_deleting_destructor_4(Ptr, u32) -> Ptr),
        entry!(0x0040_e290, spellitem_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0058_e890, spellitem_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x005e_9830, spellitem_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
        entry!(0x0068_2490, ni_task_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0068_26a0, run_scalar_deleting_destructor_8(Ptr, u32) -> Ptr),
        entry!(0x0068_2830, bs_temp_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0068_2ad0, bs_temp_effect_debris_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0068_3710, bstempeffectdebris_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0068_3780, bstempeffectdebris_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x0068_38d0, bs_temp_effect_geometry_decal_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0068_85a0, ni_skin_instance_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0068_85e0, bs_dismember_skin_instance_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0068_8f90, bs_temp_effect_particle_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0068_abe0, scalar_deleting_destructor_64(Ptr, u32) -> Ptr),
        entry!(0x0068_ac10, scalar_deleting_destructor_65(Ptr, u32) -> Ptr),
        entry!(0x0068_ace0, bstempeffectsimpledecal_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0068_eb50, bstempeffectsimpledecal_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0081_b6d0, magic_hit_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0081_c600, magic_model_hit_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0081_f320, magic_shader_hit_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
