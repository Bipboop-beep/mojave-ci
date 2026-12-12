//! Access to named record fields.

use engine_core::{entry, AbiFn, Engine, Ptr};

engine_core::layout! {
    struct BackgroundCloneThread: 0x3c {
        0x30 bExit: u8,
    }
    struct ExtraSayToTopicInfo: 0x1c {
        0x10 pTopic: Ptr,
    }
    struct TESObjectCELL: 0xe0 {
        0x8 iFormFlags: u32,
        0x24 cCellFlags: u8,
        0xa0 iCriticalQueuedRefCount: i32,
        0xa4 iQueuedRefCount: i32,
        0xd8 pLightingTemplate: Ptr,
        0xdc iLightingTemplateInheritanceFlags: u32,
    }
    struct TESWaterForm: 0x194 {
        0x9c fFresnelAmount: f32,
        0xe8 fNoiseWindDirection0: f32,
        0xf0 fNoiseWindDirection2: f32,
        0xf8 fNoiseWindSpeed1: f32,
        0x108 fFogAmount: f32,
        0x114 fUnderwaterFogDistNear: f32,
        0x128 fLightRadius: f32,
        0x12c fLightBrightness: f32,
        0x130 fHeightUVScale0: f32,
        0x190 bResetNoiseTexture: u8,
    }
    struct TESWorldSpace: 0xec {
        0x4c cFlags: u8,
        0x70 pParentWorld: Ptr,
        0x7c fLODWaterHeight: f32,
        0x9c pMusicType: Ptr,
        0xc8 fDefaultLandHeight: f32,
        0xcc fDefaultWaterHeight: f32,
        0xd0 pEncounterZone: Ptr,
    }
}

// Typed from 00437730
pub fn set_extra_say_to_topic_info_p_topic(e: &mut Engine, this: Ptr, topic: u32) {
    e.set(this.cast(), ExtraSayToTopicInfo::pTopic, Ptr::new(topic));
}

// Typed from 00442630
pub fn set_background_clone_thread_b_exit(e: &mut Engine, this: Ptr) {
    e.set(this.cast(), BackgroundCloneThread::bExit, 1);
}

// Typed from 004e3cc0
pub fn get_tes_water_form_f_fresnel_amount(e: &mut Engine, form: Ptr) -> f32 {
    e.get(form.cast(), TESWaterForm::fFresnelAmount)
}

// Typed from 004e3ce0
pub fn get_tes_water_form_f_fog_amount(e: &mut Engine, form: Ptr) -> f32 {
    e.get(form.cast(), TESWaterForm::fFogAmount)
}

// Typed from 004e3d00
pub fn get_tes_water_form_f_underwater_fog_dist_near(e: &mut Engine, form: Ptr) -> f32 {
    e.get(form.cast(), TESWaterForm::fUnderwaterFogDistNear)
}

// Typed from 004e3d20
pub fn get_tes_water_form_f_light_radius(e: &mut Engine, form: Ptr) -> f32 {
    e.get(form.cast(), TESWaterForm::fLightRadius)
}

// Typed from 004e3d40
pub fn get_tes_water_form_f_light_brightness(e: &mut Engine, form: Ptr) -> f32 {
    e.get(form.cast(), TESWaterForm::fLightBrightness)
}

// Typed from 004e45c0
pub fn get_tes_water_form_f_height_uv_scale0(e: &mut Engine, form: Ptr) -> f32 {
    e.get(form.cast(), TESWaterForm::fHeightUVScale0)
}

// Typed from 004e45e0
pub fn get_tes_water_form_f_noise_wind_direction0(e: &mut Engine, form: Ptr) -> f32 {
    e.get(form.cast(), TESWaterForm::fNoiseWindDirection0)
}

// Typed from 004e4600
pub fn get_tes_water_form_f_noise_wind_direction2(e: &mut Engine, form: Ptr) -> f32 {
    e.get(form.cast(), TESWaterForm::fNoiseWindDirection2)
}

// Typed from 004e4620
pub fn get_tes_water_form_f_noise_wind_speed1(e: &mut Engine, form: Ptr) -> f32 {
    e.get(form.cast(), TESWaterForm::fNoiseWindSpeed1)
}

// Typed from 004e4640
pub fn get_tes_water_form_b_reset_noise_texture(e: &mut Engine, form: Ptr) -> u8 {
    e.get(form.cast(), TESWaterForm::bResetNoiseTexture)
}

// Typed from 004e4660
pub fn set_tes_water_form_b_reset_noise_texture(e: &mut Engine, form: Ptr, value: u8) {
    e.set(form.cast(), TESWaterForm::bResetNoiseTexture, value);
}

// Typed from 004fd380
pub fn tes_world_space_get_parent_world_simple(e: &mut Engine, this: Ptr) -> Ptr {
    e.get(this.cast(), TESWorldSpace::pParentWorld)
}

// Typed from 00543c30
pub fn get_tes_object_cell_c_cell_flags(e: &mut Engine, this: Ptr) -> u8 {
    e.get(this.cast(), TESObjectCELL::cCellFlags)
}

// Typed from 00544420
pub fn tes_object_cell_c_cell_flags_bit_6_set(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u8 = 0x40;
    e.get(this.cast(), TESObjectCELL::cCellFlags) & MASK != 0
}

// Typed from 00546a00
pub fn set_tes_object_cell_i_queued_ref_count(e: &mut Engine, this: Ptr) {
    e.set(this.cast(), TESObjectCELL::iQueuedRefCount, 0);
}

// Typed from 00546a20
pub fn set_tes_object_cell_i_critical_queued_ref_count(e: &mut Engine, this: Ptr) {
    e.set(this.cast(), TESObjectCELL::iCriticalQueuedRefCount, 0);
}

// Typed from 00548700
pub fn tes_object_cell_i_form_flags_bit_28_set(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u32 = 0x1000_0000;
    e.get(this.cast(), TESObjectCELL::iFormFlags) & MASK != 0
}

// Typed from 00558b40
pub fn get_tes_object_cell_p_lighting_template(e: &mut Engine, this: Ptr) -> u32 {
    e.get(this.cast(), TESObjectCELL::pLightingTemplate).addr()
}

// Typed from 00558b60
pub fn set_tes_object_cell_p_lighting_template(e: &mut Engine, this: Ptr, value: Ptr) {
    e.set(this.cast(), TESObjectCELL::pLightingTemplate, value);
}

// Typed from 00558b80
pub fn get_tes_object_cell_i_lighting_template_inheritance_flags(
    e: &mut Engine,
    this: Ptr,
    mask: u32,
) -> bool {
    e.get(
        this.cast(),
        TESObjectCELL::iLightingTemplateInheritanceFlags,
    ) & mask
        != 0
}

// Typed from 00584150
pub fn set_tes_world_space_f_lod_water_height(e: &mut Engine, this: Ptr, height: f32) {
    e.set(
        this.cast(),
        TESWorldSpace::fLODWaterHeight,
        engine_core::x87::x87_quiet(height),
    );
}

// Typed from 00584bc0
pub fn set_tes_world_space_p_encounter_zone(e: &mut Engine, this: Ptr, zone: Ptr) {
    e.set(this.cast(), TESWorldSpace::pEncounterZone, zone);
}

// Typed from 00586110
pub fn set_tes_world_space_f_default_land_height(e: &mut Engine, this: Ptr, height: f32) {
    e.set(
        this.cast(),
        TESWorldSpace::fDefaultLandHeight,
        engine_core::x87::x87_quiet(height),
    );
}

// Typed from 00586130
pub fn set_tes_world_space_f_default_water_height(e: &mut Engine, this: Ptr, height: f32) {
    e.set(
        this.cast(),
        TESWorldSpace::fDefaultWaterHeight,
        engine_core::x87::x87_quiet(height),
    );
}

// Typed from 00586150
pub fn get_tes_world_space_p_music_type(e: &mut Engine, this: Ptr) -> Ptr {
    e.get(this.cast(), TESWorldSpace::pMusicType)
}

// Typed from 005861b0
pub fn tes_world_space_c_flags_bit_0_set(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u8 = 1;
    e.get(this.cast(), TESWorldSpace::cFlags) & MASK != 0
}

// Typed from 00586210
pub fn tes_world_space_c_flags_bit_1_set(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u8 = 2;
    e.get(this.cast(), TESWorldSpace::cFlags) & MASK != 0
}

// Typed from 00586260
pub fn tes_world_space_get_has_border_region(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u8 = 8;
    e.get(this.cast(), TESWorldSpace::cFlags) & MASK != 0
}

// Typed from 005862c0
pub fn tes_world_space_c_flags_bit_4_set(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u8 = 0x10;
    e.get(this.cast(), TESWorldSpace::cFlags) & MASK != 0
}

// Typed from 005862e0
pub fn tes_world_space_c_flags_bit_5_set(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u8 = 0x20;
    e.get(this.cast(), TESWorldSpace::cFlags) & MASK != 0
}

// Typed from 00586300
pub fn tes_world_space_c_flags_bit_7_set(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u8 = 0x80;
    e.get(this.cast(), TESWorldSpace::cFlags) & MASK != 0
}

// Typed from 00586320
pub fn tes_world_space_c_flags_bit_6_clear(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u8 = 0x40;
    e.get(this.cast(), TESWorldSpace::cFlags) & MASK == 0
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0043_7730, set_extra_say_to_topic_info_p_topic(Ptr, u32)),
        entry!(0x0044_2630, set_background_clone_thread_b_exit(Ptr)),
        entry!(0x004e_3cc0, get_tes_water_form_f_fresnel_amount(Ptr) -> f32),
        entry!(0x004e_3ce0, get_tes_water_form_f_fog_amount(Ptr) -> f32),
        entry!(0x004e_3d00, get_tes_water_form_f_underwater_fog_dist_near(Ptr) -> f32),
        entry!(0x004e_3d20, get_tes_water_form_f_light_radius(Ptr) -> f32),
        entry!(0x004e_3d40, get_tes_water_form_f_light_brightness(Ptr) -> f32),
        entry!(0x004e_45c0, get_tes_water_form_f_height_uv_scale0(Ptr) -> f32),
        entry!(0x004e_45e0, get_tes_water_form_f_noise_wind_direction0(Ptr) -> f32),
        entry!(0x004e_4600, get_tes_water_form_f_noise_wind_direction2(Ptr) -> f32),
        entry!(0x004e_4620, get_tes_water_form_f_noise_wind_speed1(Ptr) -> f32),
        entry!(0x004e_4640, get_tes_water_form_b_reset_noise_texture(Ptr) -> u8),
        entry!(
            0x004e_4660,
            set_tes_water_form_b_reset_noise_texture(Ptr, u8)
        ),
        entry!(0x004f_d380, tes_world_space_get_parent_world_simple(Ptr) -> Ptr),
        entry!(0x0054_3c30, get_tes_object_cell_c_cell_flags(Ptr) -> u8),
        entry!(0x0054_4420, tes_object_cell_c_cell_flags_bit_6_set(Ptr) -> bool),
        entry!(0x0054_6a00, set_tes_object_cell_i_queued_ref_count(Ptr)),
        entry!(
            0x0054_6a20,
            set_tes_object_cell_i_critical_queued_ref_count(Ptr)
        ),
        entry!(0x0054_8700, tes_object_cell_i_form_flags_bit_28_set(Ptr) -> bool),
        entry!(0x0055_8b40, get_tes_object_cell_p_lighting_template(Ptr) -> u32),
        entry!(
            0x0055_8b60,
            set_tes_object_cell_p_lighting_template(Ptr, Ptr)
        ),
        entry!(0x0055_8b80, get_tes_object_cell_i_lighting_template_inheritance_flags(Ptr, u32) -> bool),
        entry!(
            0x0058_4150,
            set_tes_world_space_f_lod_water_height(Ptr, f32)
        ),
        entry!(0x0058_4bc0, set_tes_world_space_p_encounter_zone(Ptr, Ptr)),
        entry!(
            0x0058_6110,
            set_tes_world_space_f_default_land_height(Ptr, f32)
        ),
        entry!(
            0x0058_6130,
            set_tes_world_space_f_default_water_height(Ptr, f32)
        ),
        entry!(0x0058_6150, get_tes_world_space_p_music_type(Ptr) -> Ptr),
        entry!(0x0058_61b0, tes_world_space_c_flags_bit_0_set(Ptr) -> bool),
        entry!(0x0058_6210, tes_world_space_c_flags_bit_1_set(Ptr) -> bool),
        entry!(0x0058_6260, tes_world_space_get_has_border_region(Ptr) -> bool),
        entry!(0x0058_62c0, tes_world_space_c_flags_bit_4_set(Ptr) -> bool),
        entry!(0x0058_62e0, tes_world_space_c_flags_bit_5_set(Ptr) -> bool),
        entry!(0x0058_6300, tes_world_space_c_flags_bit_7_set(Ptr) -> bool),
        entry!(0x0058_6320, tes_world_space_c_flags_bit_6_clear(Ptr) -> bool),
    ]
}
