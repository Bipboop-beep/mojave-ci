//! Scalar deleting destructors.
use crate::draw_f::memory::{release_after_destruction, Storage};
use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 00802b50
pub fn ni_t_map_debug_text_page_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0080_2bf0;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_7180,
        crate::main_unit::lifecycle::bgsmovieplayer_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00802c80
pub fn ni_t_map_base_debug_text_page_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0080_2c50;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_7180,
        crate::main_unit::lifecycle::bgsmovieplayer_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0082eeb0
pub fn falloutaudio_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0082_ef50;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_7180,
        crate::main_unit::lifecycle::bgsmovieplayer_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0082efe0
pub fn falloutaudio_scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0082_efb0;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_7180,
        crate::main_unit::lifecycle::bgsmovieplayer_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0082f210
pub fn scalar_deleting_destructor_68(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0082_f260;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_7180,
        crate::main_unit::lifecycle::bgsmovieplayer_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00831f80
pub fn scalar_deleting_destructor_69(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0083_1fb0;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_7180,
        crate::main_unit::lifecycle::bgsmovieplayer_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00837480
pub fn scalar_deleting_destructor_70(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0083_73f0;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_7180,
        crate::main_unit::lifecycle::bgsmovieplayer_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0083b610
pub fn ni_t_pointer_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0083_b6b0;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_7180,
        crate::main_unit::lifecycle::bgsmovieplayer_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0083b740
pub fn ni_t_map_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0083_b710;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_7180,
        crate::main_unit::lifecycle::bgsmovieplayer_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00843440
pub fn bgs_reconstruct_forms_in_all_files_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0084_34d0;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_7180,
        crate::main_unit::lifecycle::bgsmovieplayer_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00867150
pub fn bgs_movie_player_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0086_7180;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_7180,
        crate::main_unit::lifecycle::bgsmovieplayer_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_2b50, ni_t_map_debug_text_page_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0080_2c80, ni_t_map_base_debug_text_page_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0082_eeb0, falloutaudio_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0082_efe0, falloutaudio_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x0082_f210, scalar_deleting_destructor_68(Ptr, u32) -> Ptr),
        entry!(0x0083_1f80, scalar_deleting_destructor_69(Ptr, u32) -> Ptr),
        entry!(0x0083_7480, scalar_deleting_destructor_70(Ptr, u32) -> Ptr),
        entry!(0x0083_b610, ni_t_pointer_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0083_b740, ni_t_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0084_3440, bgs_reconstruct_forms_in_all_files_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0086_7150, bgs_movie_player_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
