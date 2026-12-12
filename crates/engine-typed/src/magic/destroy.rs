//! Scalar deleting destructors.
use crate::draw_f::memory::{release_after_destruction, Storage};
use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 00402c60
pub fn destroy_00402c60(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0040_2bc0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004049a0
pub fn setting_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0040_4950;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004049d0
pub fn setting_t_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0040_4a00;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00404b40
pub fn destroy_00404b40(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0040_4b70;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00404ca0
pub fn destroy_00404ca0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0040_4c00;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00404cd0
pub fn setting_collection_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0040_4c80;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00405200
pub fn destroy_00405200(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0040_4da0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004053a0
pub fn destroy_004053a0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0040_5370;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004053d0
pub fn destroy_004053d0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0040_5310;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00405400
pub fn destroy_00405400(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0040_5250;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00407200
pub fn destroy_00407200(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0040_7230;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00409b10
pub fn destroy_00409b10(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0040_9b40;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0040e290
pub fn destroy_0040e290(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0040_e2c0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0058e890
pub fn destroy_0058e890(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_e8c0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005e9830
pub fn destroy_005e9830(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_9860;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00682490
pub fn ni_task_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0xc;
    const DESTRUCTOR: u32 = 0x0068_24c0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 006826a0
pub fn destroy_006826a0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0068_26f0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00682830
pub fn bs_temp_effect_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0x18;
    const DESTRUCTOR: u32 = 0x0068_2860;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 00682ad0
pub fn bs_temp_effect_debris_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x24;
    const DESTRUCTOR: u32 = 0x0068_2f40;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 00683710
pub fn destroy_00683710(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0068_3740;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00683780
pub fn destroy_00683780(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0068_37f0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 006838d0
pub fn bs_temp_effect_geometry_decal_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x64;
    const DESTRUCTOR: u32 = 0x0068_8770;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 006885a0
pub fn ni_skin_instance_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0x34;
    const DESTRUCTOR: u32 = 0x00a8_5580;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 006885e0
pub fn bs_dismember_skin_instance_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x40;
    const DESTRUCTOR: u32 = 0x0068_8610;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 00688f90
pub fn bs_temp_effect_particle_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x74;
    const DESTRUCTOR: u32 = 0x0068_9720;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0068abe0
pub fn destroy_0068abe0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0068_ab80;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0068ac10
pub fn destroy_0068ac10(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0068_ab60;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0068ace0
pub fn bstempeffectsimpledecal_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x144;
    const DESTRUCTOR: u32 = 0x0068_b080;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0068eb50
pub fn destroy_0068eb50(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0068_eb30;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0081b6d0
pub fn magic_hit_effect_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0x28;
    const DESTRUCTOR: u32 = 0x0081_b7b0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0081c600
pub fn magic_model_hit_effect_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x3c;
    const DESTRUCTOR: u32 = 0x0081_c810;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0081f320
pub fn magic_shader_hit_effect_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x6c;
    const DESTRUCTOR: u32 = 0x0081_f770;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_2c60, destroy_00402c60(Ptr, u32) -> Ptr),
        entry!(0x0040_49a0, setting_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0040_49d0, setting_t_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0040_4b40, destroy_00404b40(Ptr, u32) -> Ptr),
        entry!(0x0040_4ca0, destroy_00404ca0(Ptr, u32) -> Ptr),
        entry!(0x0040_4cd0, setting_collection_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0040_5200, destroy_00405200(Ptr, u32) -> Ptr),
        entry!(0x0040_53a0, destroy_004053a0(Ptr, u32) -> Ptr),
        entry!(0x0040_53d0, destroy_004053d0(Ptr, u32) -> Ptr),
        entry!(0x0040_5400, destroy_00405400(Ptr, u32) -> Ptr),
        entry!(0x0040_7200, destroy_00407200(Ptr, u32) -> Ptr),
        entry!(0x0040_9b10, destroy_00409b10(Ptr, u32) -> Ptr),
        entry!(0x0040_e290, destroy_0040e290(Ptr, u32) -> Ptr),
        entry!(0x0058_e890, destroy_0058e890(Ptr, u32) -> Ptr),
        entry!(0x005e_9830, destroy_005e9830(Ptr, u32) -> Ptr),
        entry!(0x0068_2490, ni_task_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0068_26a0, destroy_006826a0(Ptr, u32) -> Ptr),
        entry!(0x0068_2830, bs_temp_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0068_2ad0, bs_temp_effect_debris_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0068_3710, destroy_00683710(Ptr, u32) -> Ptr),
        entry!(0x0068_3780, destroy_00683780(Ptr, u32) -> Ptr),
        entry!(0x0068_38d0, bs_temp_effect_geometry_decal_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0068_85a0, ni_skin_instance_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0068_85e0, bs_dismember_skin_instance_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0068_8f90, bs_temp_effect_particle_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0068_abe0, destroy_0068abe0(Ptr, u32) -> Ptr),
        entry!(0x0068_ac10, destroy_0068ac10(Ptr, u32) -> Ptr),
        entry!(0x0068_ace0, bstempeffectsimpledecal_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0068_eb50, destroy_0068eb50(Ptr, u32) -> Ptr),
        entry!(0x0081_b6d0, magic_hit_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0081_c600, magic_model_hit_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0081_f320, magic_shader_hit_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
