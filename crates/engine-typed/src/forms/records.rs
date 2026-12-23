//! Access to named record fields.

use engine_core::{entry, AbiFn, Engine, Ptr};

engine_core::layout! {
    struct BGSAcousticSpace: 0x54 {
        0x4c eEnvType: u32,
    }
    struct BGSTerminal: 0xa8 {
        0xa0 pPassword: u32,
        0xa5 cFlags: u8,
    }
    struct DestructibleObjectStage: 0x18 {
        0x2 cFlags: u8,
    }
    struct PackageLocation: 0xc {
        0x0 eLocType: i8,
    }
    struct TESClass: 0x60 {
        0x54 cClassFlags: u8,
    }
    struct TESCreature: 0x160 {
        0x144 pBodyPartData: u32,
    }
    struct TESDataHandler: 0x63c {
        0x630 pSpotterShader: Ptr,
        0x634 pItemDetectedShader: Ptr,
        0x638 pCateyeMobileShader: Ptr,
    }
    struct TESFile: 0x42c {
        0x25c m_actualChunkSize: u32,
        0x3fc iMasterCount: u32,
        0x40c cCompileIndex: u8,
    }
    struct TESFurniture: 0x94 {
        0x90 iFurnFlags: u32,
    }
    struct TESModel: 0x18 {
        0x14 cFlags: u8,
    }
    struct TESNPC: 0x20c {
        0x1b8 pHair: Ptr,
        0x1bc fHairLength: f32,
        0x1c0 pEyeColor: Ptr,
        0x1d4 pCombatStyle: Ptr,
        0x1f8 fWeight: f32,
    }
    struct TESSaveLoadGame: 0x1c8 {
        0x88 m_pCurrentlySavingFormHeader: Ptr,
    }
    struct TESWaterForm: 0x194 {
        0x71 cFlags: u8,
        0x178 pSpellItem: u32,
    }
    struct TesIdleForm: 0x54 {
        0x38 cAnimData: u8,
    }
    struct TesResponse: 0x2c {
        0xc ucResponseID: u8,
        0x28 pNext: u32,
    }
}

// Typed from 00401660
pub fn get_tes_file_m_actual_chunk_size(e: &mut Engine, file: Ptr) -> u32 {
    e.get(file.cast(), TESFile::m_actualChunkSize)
}

// Typed from 00464d50
pub fn set_tes_data_handler_p_spotter_shader(e: &mut Engine, this: Ptr, shader: Ptr) {
    e.set(this.cast(), TESDataHandler::pSpotterShader, shader);
}

// Typed from 00464d70
pub fn set_tes_data_handler_p_item_detected_shader(e: &mut Engine, this: Ptr, shader: Ptr) {
    e.set(this.cast(), TESDataHandler::pItemDetectedShader, shader);
}

// Typed from 00464d90
pub fn set_tes_data_handler_p_cateye_mobile_shader(e: &mut Engine, this: Ptr, shader: Ptr) {
    e.set(this.cast(), TESDataHandler::pCateyeMobileShader, shader);
}

// Typed from 00471850
pub fn get_tes_file_i_master_count(e: &mut Engine, this: Ptr) -> u32 {
    e.get(this.cast(), TESFile::iMasterCount)
}

// Typed from 00473250
pub fn get_tes_file_c_compile_index(e: &mut Engine, this: Ptr) -> u8 {
    e.get(this.cast(), TESFile::cCompileIndex)
}

// Typed from 00475a90
pub fn stage_disable_object_set(e: &mut Engine, stage: Ptr) -> bool {
    const STAGE_FLAG_DISABLE_OBJECT: u8 = 2;
    e.get(stage.cast(), DestructibleObjectStage::cFlags) & STAGE_FLAG_DISABLE_OBJECT != 0
}

// Typed from 00476a00
pub fn stage_cap_damage_set(e: &mut Engine, stage: Ptr) -> bool {
    const STAGE_FLAG_CAP_DAMAGE: u8 = 1;
    e.get(stage.cast(), DestructibleObjectStage::cFlags) & STAGE_FLAG_CAP_DAMAGE != 0
}

// Typed from 00476a20
pub fn stage_destroy_object_set(e: &mut Engine, stage: Ptr) -> bool {
    const STAGE_FLAG_DESTROY_OBJECT: u8 = 4;
    e.get(stage.cast(), DestructibleObjectStage::cFlags) & STAGE_FLAG_DESTROY_OBJECT != 0
}

// Typed from 004893c0
pub fn set_tes_model_c_flags(e: &mut Engine, this: Ptr, flags: u8) {
    e.set(this.cast(), TESModel::cFlags, flags);
}

// Typed from 00500a20
pub fn set_bgs_terminal_p_password(e: &mut Engine, this: Ptr, value: u32) {
    e.set(this.cast(), BGSTerminal::pPassword, value);
}

// Typed from 00501250
pub fn bgs_terminal_c_flags_bit_0_set(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u8 = 1;
    e.get(this.cast(), BGSTerminal::cFlags) & MASK != 0
}

// Typed from 005015d0
pub fn bgs_terminal_c_flags_bit_1_set(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u8 = 2;
    e.get(this.cast(), BGSTerminal::cFlags) & MASK != 0
}

// Typed from 005093f0
pub fn tes_furniture_can_sit_on(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u32 = 0x4000_0000;
    e.get(this.cast(), TESFurniture::iFurnFlags) & MASK != 0
}

// Typed from 00509420
pub fn tes_furniture_can_sleep_on(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u32 = 0x8000_0000;
    e.get(this.cast(), TESFurniture::iFurnFlags) & MASK != 0
}

// Typed from 0057f890
pub fn set_tes_water_form_p_spell_item(e: &mut Engine, this: Ptr, spell: u32) {
    e.set(this.cast(), TESWaterForm::pSpellItem, spell);
}

// Typed from 0057fed0
pub fn get_tes_water_form_p_spell_item(e: &mut Engine, this: Ptr) -> u32 {
    e.get(this.cast(), TESWaterForm::pSpellItem)
}

// Typed from 00580060
pub fn teswaterform_get_dangerous(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u8 = 1;
    e.get(this.cast(), TESWaterForm::cFlags) & MASK != 0
}

// Typed from 00589f50
pub fn set_bgs_acoustic_space_e_env_type(e: &mut Engine, this: Ptr, value: u32) {
    e.set(this.cast(), BGSAcousticSpace::eEnvType, value);
}

// Typed from 005f6e60
pub fn tes_class_is_guard(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u8 = 2;
    e.get(this.cast(), TESClass::cClassFlags) & MASK != 0
}

// Typed from 005fa310
pub fn set_tes_creature_p_body_part_data(e: &mut Engine, this: Ptr, value: u32) {
    e.set(this.cast(), TESCreature::pBodyPartData, value);
}

// Typed from 005ff1d0
pub fn tes_idle_form_c_anim_data_bit_7_set(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u8 = 0x80;
    e.get(this.cast(), TesIdleForm::cAnimData) & MASK != 0
}

// Typed from 005ff200
pub fn tes_idle_form_c_anim_data_bit_6_set(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u8 = 0x40;
    e.get(this.cast(), TesIdleForm::cAnimData) & MASK != 0
}

// Typed from 00601c10
pub fn set_tesnpc_f_hair_length(e: &mut Engine, this: Ptr, length: f32) {
    e.set(
        this.cast(),
        TESNPC::fHairLength,
        engine_core::x87::x87_quiet(length),
    );
}

// Typed from 00602130
pub fn get_tesnpc_f_hair_length(e: &mut Engine, this: Ptr) -> f32 {
    e.get(this.cast(), TESNPC::fHairLength)
}

// Typed from 006031e0
pub fn set_tesnpc_p_hair(e: &mut Engine, this: Ptr, hair: Ptr) {
    e.set(this.cast(), TESNPC::pHair, hair);
}

// Typed from 00603200
pub fn set_tesnpc_p_eye_color(e: &mut Engine, this: Ptr, eyes: Ptr) {
    e.set(this.cast(), TESNPC::pEyeColor, eyes);
}

// Typed from 006053f0
pub fn set_tesnpc_f_weight(e: &mut Engine, this: Ptr, weight: f32) {
    e.set(
        this.cast(),
        TESNPC::fWeight,
        engine_core::x87::x87_quiet(weight),
    );
}

// Typed from 00607950
pub fn get_tesnpc_p_combat_style(e: &mut Engine, this: Ptr) -> Ptr {
    e.get(this.cast(), TESNPC::pCombatStyle)
}

// Typed from 00607970
pub fn set_tesnpc_p_combat_style(e: &mut Engine, this: Ptr, combat_style: Ptr) {
    e.set(this.cast(), TESNPC::pCombatStyle, combat_style);
}

// Typed from 006174b0
pub fn get_tes_response_uc_response_id(e: &mut Engine, this: Ptr) -> u8 {
    e.get(this.cast(), TesResponse::ucResponseID)
}

// Typed from 0061cc40
pub fn set_tes_response_p_next(e: &mut Engine, this: Ptr, next: u32) {
    e.set(this.cast(), TesResponse::pNext, next);
}

// Typed from 00678ca0
pub fn package_location_get_loc_type(e: &mut Engine, this: Ptr) -> i32 {
    e.get(this.cast(), PackageLocation::eLocType) as i32
}

// Typed from 00857230
pub fn set_tes_save_load_game_m_p_currently_saving_form_header(
    e: &mut Engine,
    this: Ptr,
    header: Ptr,
) {
    e.set(
        this.cast(),
        TESSaveLoadGame::m_pCurrentlySavingFormHeader,
        header,
    );
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_1660, get_tes_file_m_actual_chunk_size(Ptr) -> u32),
        entry!(0x0046_4d50, set_tes_data_handler_p_spotter_shader(Ptr, Ptr)),
        entry!(
            0x0046_4d70,
            set_tes_data_handler_p_item_detected_shader(Ptr, Ptr)
        ),
        entry!(
            0x0046_4d90,
            set_tes_data_handler_p_cateye_mobile_shader(Ptr, Ptr)
        ),
        entry!(0x0047_1850, get_tes_file_i_master_count(Ptr) -> u32),
        entry!(0x0047_3250, get_tes_file_c_compile_index(Ptr) -> u8),
        entry!(0x0047_5a90, stage_disable_object_set(Ptr) -> bool),
        entry!(0x0047_6a00, stage_cap_damage_set(Ptr) -> bool),
        entry!(0x0047_6a20, stage_destroy_object_set(Ptr) -> bool),
        entry!(0x0048_93c0, set_tes_model_c_flags(Ptr, u8)),
        entry!(0x0050_0a20, set_bgs_terminal_p_password(Ptr, u32)),
        entry!(0x0050_1250, bgs_terminal_c_flags_bit_0_set(Ptr) -> bool),
        entry!(0x0050_15d0, bgs_terminal_c_flags_bit_1_set(Ptr) -> bool),
        entry!(0x0050_93f0, tes_furniture_can_sit_on(Ptr) -> bool),
        entry!(0x0050_9420, tes_furniture_can_sleep_on(Ptr) -> bool),
        entry!(0x0057_f890, set_tes_water_form_p_spell_item(Ptr, u32)),
        entry!(0x0057_fed0, get_tes_water_form_p_spell_item(Ptr) -> u32),
        entry!(0x0058_0060, teswaterform_get_dangerous(Ptr) -> bool),
        entry!(0x0058_9f50, set_bgs_acoustic_space_e_env_type(Ptr, u32)),
        entry!(0x005f_6e60, tes_class_is_guard(Ptr) -> bool),
        entry!(0x005f_a310, set_tes_creature_p_body_part_data(Ptr, u32)),
        entry!(0x005f_f1d0, tes_idle_form_c_anim_data_bit_7_set(Ptr) -> bool),
        entry!(0x005f_f200, tes_idle_form_c_anim_data_bit_6_set(Ptr) -> bool),
        entry!(0x0060_1c10, set_tesnpc_f_hair_length(Ptr, f32)),
        entry!(0x0060_2130, get_tesnpc_f_hair_length(Ptr) -> f32),
        entry!(0x0060_31e0, set_tesnpc_p_hair(Ptr, Ptr)),
        entry!(0x0060_3200, set_tesnpc_p_eye_color(Ptr, Ptr)),
        entry!(0x0060_53f0, set_tesnpc_f_weight(Ptr, f32)),
        entry!(0x0060_7950, get_tesnpc_p_combat_style(Ptr) -> Ptr),
        entry!(0x0060_7970, set_tesnpc_p_combat_style(Ptr, Ptr)),
        entry!(0x0061_74b0, get_tes_response_uc_response_id(Ptr) -> u8),
        entry!(0x0061_cc40, set_tes_response_p_next(Ptr, u32)),
        entry!(0x0067_8ca0, package_location_get_loc_type(Ptr) -> i32),
        entry!(
            0x0085_7230,
            set_tes_save_load_game_m_p_currently_saving_form_header(Ptr, Ptr)
        ),
    ]
}
