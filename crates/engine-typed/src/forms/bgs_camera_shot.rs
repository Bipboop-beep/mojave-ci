//! `BGSCameraShot`'s functions (the Xbox PDB's `bgscamerashot` source unit), each as the exe does
//! it.
//!
//! The shot is 0x78 bytes: the form, the model at +0x18, the image space modifiable form at
//! +0x30, the 0x28-byte `CAMERA_SHOT_DATA` at +0x38 and four `NiPointer`s at +0x60 to +0x70.
//! `TESForm`'s functions are typed calls, the `NiPointer` reads and the list nodes are the leaves
//! family's; the `NiPointer` assignments, the file readers, the settings' getters, the sound
//! calls and the node operations are calls by address, and every virtual call stays through its
//! slot.
//!
//! Floats follow the family's rule: the exe's x87 steps are written with the `x87_*` helpers,
//! so each result is the 24-bit value the exe stores.

use super::{tesform, FAMILY};
use crate::crt;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine, Ptr};

/// The shot's layout.
const MODEL: u32 = 0x18;
const IMAGE_SPACE_FORM: u32 = 0x30;
const DATA: u32 = 0x38;
const DATA_SIZE: u32 = 0x28;
const CAMERA_ACTION: u32 = 0x38;
const LOCATION: u32 = 0x3c;
const TARGET: u32 = 0x40;
const FLAGS: u32 = 0x44;
const PLAYER_TIME_MULT: u32 = 0x48;
const TARGET_TIME_MULT: u32 = 0x4c;
const GLOBAL_TIME_MULT: u32 = 0x50;
const MAX_TIME: u32 = 0x54;
const MIN_TIME: u32 = 0x58;
const TARGET_PERCENT: u32 = 0x5c;
const LOCATION_NODE: u32 = 0x60;
const TARGET_NODE: u32 = 0x64;
const TARGET_REF: u32 = 0x68;
const CAMERA_NODE: u32 = 0x6c;
const IMAGESPACE_TARGET: u32 = 0x70;
const TOO_CLOSE: u32 = 0x75;
/// The byte the camera code reads and settles beside it (+0x74).
const TOO_CLOSE_TEST: u32 = 0x74;

/// The warning printer.
const WARNING: u32 = 0x005b_5e40;
/// `"Bad VATS CameraShot Data: '%s' has a Global Time Multiplier that is too small."`
const SMALL_TIME_MULTIPLIER_FORMAT: u32 = 0x0103_2930;
/// The smallest global time multiplier (`double`) and the `float` put in its place.
const MIN_GLOBAL_TIME_MULT: u32 = 0x0103_2980;
const DEFAULT_GLOBAL_TIME_MULT: u32 = 0x0101_e2bc;
/// `"UIVATSCameraOut"`.
const CAMERA_OUT_SOUND: u32 = 0x0103_2988;
/// The byte that says the VATS camera sound is due and the list whose count must be 0.
const CAMERA_OUT_PENDING: u32 = 0x011c_a729;
const CAMERA_OUT_LIST: u32 = 0x011f_2250;
const LIST_COUNT: u32 = 0x005a_e380;
/// `"UIVATSCameraIn"`.
const CAMERA_IN_SOUND: u32 = 0x0103_2998;
/// `__RTDynamicCast` and the type descriptors of `TESForm` and `BGSCameraShot`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TES_FORM_DESCRIPTOR: u32 = 0x0118_3028;
const CAMERA_SHOT_DESCRIPTOR: u32 = 0x0118_6334;

const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_MODL: u32 = 0x4c44_4f4d;
const CHUNK_MODT: u32 = 0x5444_4f4d;
const CHUNK_MNAM: u32 = 0x4d41_4e4d;
const CHUNK_DATA: u32 = 0x4154_4144;

// Typed from 0058be90
/// `BGSCameraShot::~BGSCameraShot`, the body: puts back the three vtables, frees the camera,
/// destroys the `NiPointer` members at +0x70, +0x6C, +0x64 and +0x60, the model and the
/// `TESForm` base.
///
/// The exe's exception-unwinding frame is not part of the body.
pub fn destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x0103_27f4);
    e.mem.set_u32(base + 0x18, 0x0103_27cc);
    e.mem.set_u32(base + 0x30, 0x0103_27b8);
    typed_call!(FAMILY, 0x0058_ce50, free_camera(e, this));
    for member in [IMAGESPACE_TARGET, CAMERA_NODE, TARGET_NODE, LOCATION_NODE] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(base + member))
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_9070,
        crate::forms::operations::tes_model_destruct(e, crate::word_as(base + MODEL))
    );
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, base));
}

// Typed from 0058bf50
/// The camera shot's data defaults: action and location 2, target 0, flags 3, global time
/// multiplier 1.0, the other multipliers, times and percentage 0.0.
pub fn data_defaults(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr() + CAMERA_ACTION, 2);
    e.mem.set_u32(this.addr() + LOCATION, 2);
    e.mem.set_u32(this.addr() + TARGET, 0);
    e.mem.set_f32(this.addr() + GLOBAL_TIME_MULT, 1.0);
    e.mem.set_f32(this.addr() + PLAYER_TIME_MULT, 0.0);
    e.mem.set_f32(this.addr() + TARGET_TIME_MULT, 0.0);
    e.mem.set_u32(this.addr() + FLAGS, 3);
    e.mem.set_f32(this.addr() + MAX_TIME, 0.0);
    e.mem.set_f32(this.addr() + MIN_TIME, 0.0);
    e.mem.set_f32(this.addr() + TARGET_PERCENT, 0.0);
}

// Typed from 0058c090
/// The camera shot's record reader (`RET 4`: the file): false unless the form type is 0x5B;
/// otherwise the form header and each chunk: `EDID` (slot 0x134), `OBND` (slot 0xE0),
/// `MODL`/`MODT` (the model loader), `MNAM` (the image space modifier's form id) and `DATA`:
/// a 0x20-byte older record spread into the data without the target time multiplier and the
/// percentage (swapped by `0058c2e0`), or the 0x28-byte data read in place (swapped by
/// `0058c3c0`). Answers true.
///
/// The exe's stack cookie is not part of the body.
pub fn load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    ) != 0x5b
    {
        return false;
    }
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, base, file.addr())
    );
    loop {
        let chunk = typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        );
        if chunk == 0 {
            break;
        }
        match chunk {
            CHUNK_MODL | CHUNK_MODT => {
                let model = if this.is_null() { 0 } else { base + MODEL };
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_92d0,
                    crate::forms::models::load_model(
                        e,
                        crate::word_as(model),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_DATA => {
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                ) == 0x20
                {
                    let old = e.with_stack(0x20, |e, data| {
                        typed_call!(
                            crate::crt::FAMILY,
                            0x0040_3d30,
                            crt::mem::memset_wrapper(e, data, 0, 0x20)
                        );
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0048_61f0,
                            crate::forms::tesform::load_data(
                                e,
                                crate::word_as(this),
                                crate::word_as(file),
                                crate::word_as(data),
                                crate::word_as(0x20u32)
                            )
                        );
                        if (typed_call!(
                            crate::forms::FAMILY,
                            0x0040_1680,
                            crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                                e,
                                crate::word_as(file)
                            )
                        ) != 0)
                        {
                            typed_call!(FAMILY, 0x0058_c2e0, swap_old_data(e, data));
                        }
                        let mut words = [0u32; 8];
                        let mut offset = 0u32;
                        for word in words.iter_mut() {
                            *word = e.mem.u32(data.addr() + offset);
                            offset += 4;
                        }
                        words
                    });
                    e.mem.set_u32(base + CAMERA_ACTION, old[0]);
                    e.mem.set_u32(base + LOCATION, old[1]);
                    e.mem.set_u32(base + TARGET, old[2]);
                    e.mem.set_u32(base + FLAGS, old[3]);
                    // FLD/FSTP through the x87 stack.
                    for (field, word) in [PLAYER_TIME_MULT, GLOBAL_TIME_MULT, MAX_TIME, MIN_TIME]
                        .into_iter()
                        .zip(&old[4..])
                    {
                        e.mem
                            .set_f32(base + field, f32::from_bits(x87_quiet_bits(*word)));
                    }
                } else {
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_3d30,
                        crt::mem::memset_wrapper(e, Ptr::new(base + DATA), 0, DATA_SIZE)
                    );
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(base + DATA), crate::word_as(DATA_SIZE)); registers file, base + DATA, DATA_SIZE);
                    if (typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1680,
                        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                            e,
                            crate::word_as(file)
                        )
                    ) != 0)
                    {
                        typed_call!(FAMILY, 0x0058_c3c0, swap_data(e, Ptr::new(base + DATA)));
                    }
                }
            }
            CHUNK_EDID => {
                let size = typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                );
                e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(text), crate::word_as(0x200u32)); registers file, text, 0x200u32);
                    e.vcall(base, 0x134, &args![text]);
                });
            }
            CHUNK_OBND => {
                e.vcall(base, 0xe0, &args![file]);
            }
            CHUNK_MNAM => {
                let id = e.with_stack(4, |e, slot| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_27f0,
                        crate::forms::operations::tes_file_get_chunk_data(
                            e,
                            crate::word_as(file),
                            crate::word_as(slot)
                        )
                    );
                    e.mem.u32(slot.addr())
                });
                typed_call!(
                    crate::ai::FAMILY,
                    0x006e_cd40,
                    crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                        e,
                        crate::word_as(base + IMAGE_SPACE_FORM),
                        crate::word_as(id)
                    )
                );
            }
            _ => {}
        }
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        ) {
            break;
        }
    }
    true
}

// Typed from 0058c550
/// `BGSCameraShot::InitItem`: unless `004013e0` answers true,
/// `TESImageSpaceModifiableForm::InitItem`, then a global time multiplier below the minimum
/// (`double` at `01032980`; a NaN passes) is replaced by the `float` at `0101e2bc` after a
/// warning with the shot's name (slot 0x130), and `00484ab0(1)`.
pub fn init_item(e: &mut Engine, this: Ptr) {
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7490,
        crate::forms::file_records::tes_image_space_modifiable_form_init_item(
            e,
            crate::word_as(this.addr() + IMAGE_SPACE_FORM),
            crate::word_as(this)
        )
    );
    let multiplier = e.mem.f32(this.addr() + GLOBAL_TIME_MULT);
    let minimum = e.global::<f64>(MIN_GLOBAL_TIME_MULT);
    // FCOMP; FNSTSW; TEST AH,5; JP: the warning runs only when below.
    if f64::from(multiplier) < minimum {
        let name = e.vcall(this.addr(), 0x130, &args![]).u32();
        e.call(WARNING, &args![SMALL_TIME_MULTIPLIER_FORMAT, name]);
        let default = e.global::<f32>(DEFAULT_GLOBAL_TIME_MULT);
        e.mem
            .set_f32(this.addr() + GLOBAL_TIME_MULT, x87_quiet(default));
    }
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, this.addr(), true)
    );
}

// Typed from 0058ce50
/// `BGSCameraShot::FreeCamera`: clears the location and target nodes, the target reference, the
/// image space target and the too-close flag; a camera node is cleared and the model's slot
/// 0x14 result given to `0045a5e0` on the object at `011c3b3c`. When the camera-out sound is due
/// and the list at `011f2250` is empty, it is played (`"UIVATSCameraOut"` with flags 0x121) and
/// no longer due.
///
/// The exe's exception-unwinding frame is not part of the body.
pub fn free_camera(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + LOCATION_NODE),
            engine_core::Ptr::new(0)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + TARGET_NODE),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(base + TARGET_REF, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + IMAGESPACE_TARGET),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u8(base + TOO_CLOSE, 0);
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base + CAMERA_NODE)
    ) != 0
    {
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + CAMERA_NODE),
                engine_core::Ptr::new(0)
            )
        );
        let value = e.vcall(base + MODEL, 0x14, &args![]).u32();
        let target = e.global::<u32>(0x011c_3b3c);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_a5e0,
            crate::cell_refs::tes_p2::fn_0045a5e0(e, crate::word_as(target), crate::word_as(value))
        );
    }
    if e.global::<u8>(CAMERA_OUT_PENDING) != 0
        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(CAMERA_OUT_LIST))
        ))
        .u32()
            == 0
    {
        e.set_global(CAMERA_OUT_PENDING, 0u8);
        play_camera_sound(e, CAMERA_OUT_SOUND);
    }
}

/// Plays the sound named by `name` (flags 0x121) into a stack handle.
fn play_camera_sound(e: &mut Engine, name: u32) {
    e.with_stack(0xc, |e, handle| {
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        typed_call!(
            crate::audio::FAMILY,
            0x00ad_7550,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_name(
                e,
                crate::word_as(audio),
                crate::word_as(handle),
                crate::word_as(name),
                0x121u32
            )
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

// Typed from 0058d630
/// `BGSCameraShot::IsInitialized`: false for camera action 3; true when the shot has no model
/// file name; otherwise whether the camera node is set.
pub fn is_initialized(e: &mut Engine, this: Ptr) -> bool {
    if e.mem.u32(this.addr() + CAMERA_ACTION) == 3 {
        return false;
    }
    let base = this.addr();
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(base + MODEL))
    ) == 0
    {
        return true;
    }
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base + CAMERA_NODE)
    ) != 0
}

// Typed from 0058bfc0
/// The camera shot's copy (`RET 4`: the source form): when the source casts to a
/// `BGSCameraShot`, copies its components and the 0x28 data bytes at +0x38.
pub fn copy(e: &mut Engine, this: Ptr, source: u32) {
    let shot = e
        .call(
            DYNAMIC_CAST,
            &args![
                source,
                0u32,
                TES_FORM_DESCRIPTOR,
                CAMERA_SHOT_DESCRIPTOR,
                0u32
            ],
        )
        .u32();
    if shot == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, this.addr(), shot)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(
            e,
            Ptr::new(this.addr() + DATA),
            Ptr::new(shot + DATA),
            DATA_SIZE
        )
    );
}

// Typed from 0058c020
/// The camera shot's compare (`RET 4`: the other form): true (different) unless the other form
/// casts to a `BGSCameraShot`, the components compare alike and the 0x28 data bytes match.
pub fn compare(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let shot = e
        .call(
            DYNAMIC_CAST,
            &args![
                other,
                0u32,
                TES_FORM_DESCRIPTOR,
                CAMERA_SHOT_DESCRIPTOR,
                0u32
            ],
        )
        .u32();
    if shot == 0 {
        return true;
    }
    if typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, this.addr(), shot)
    ) != 0
    {
        return true;
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crt::mem::memcmp(e, this.addr() + DATA, shot + DATA, DATA_SIZE)
    ) != 0
}

// Typed from 0058c2e0
/// Byte-swaps the older 0x20-byte camera shot data, word by word in the order +0x10, +0x14,
/// +0x00, +0x04, +0x08, +0x0C, +0x18, +0x1C.
pub fn swap_old_data(e: &mut Engine, data: Ptr) {
    for offset in [0x10u32, 0x14, 0, 4, 8, 0xc, 0x18, 0x1c] {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(
                e,
                crate::word_as(data.addr() + offset),
                0u32
            )
        );
    }
}

// Typed from 0058c3c0
/// Byte-swaps the 0x28-byte camera shot data, word by word in the order +0x10, +0x14, +0x18,
/// +0x00, +0x04, +0x08, +0x0C, +0x1C, +0x20, +0x24.
pub fn swap_data(e: &mut Engine, data: Ptr) {
    for offset in [0x10u32, 0x14, 0x18, 0, 4, 8, 0xc, 0x1c, 0x20, 0x24] {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(
                e,
                crate::word_as(data.addr() + offset),
                0u32
            )
        );
    }
}

// Typed from 0058c4d0
/// The camera shot's save: `TESForm::StartForm`, `TESModel::Save` (`MODL`, `MODT`), the 0x28 data
/// bytes (`TESForm::__SaveData`) with the data swapped before and after when saving swaps bytes,
/// the image space modifier and `TESForm::CloseForm`.
pub fn save(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, base));
    typed_call!(
        crate::forms::FAMILY,
        0x0048_91d0,
        crate::forms::components::tes_model_save(
            e,
            crate::word_as(base + MODEL),
            crate::word_as(CHUNK_MODL),
            crate::word_as(CHUNK_MODT)
        )
    );
    if (typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        typed_call!(FAMILY, 0x0058_c3c0, swap_data(e, Ptr::new(base + DATA)));
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5e20,
        crate::forms::tesform::save_data_chunk(
            e,
            crate::word_as(this),
            crate::word_as(base + DATA),
            crate::word_as(DATA_SIZE)
        )
    );
    if (typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        typed_call!(FAMILY, 0x0058_c3c0, swap_data(e, Ptr::new(base + DATA)));
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_7450,
        crate::forms::form_components::save_image_space_form(
            e,
            crate::word_as(base + IMAGE_SPACE_FORM)
        )
    );
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, base));
}

// Typed from 0058cac0
/// Whether the shot's flags have bit 0x20.
pub fn flag_20(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + FLAGS) & 0x20 != 0
}

// Typed from 0058cae0
/// `0047b4d0(0x20)` on the object; its answer.
pub fn flag_test_20(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(crate::forms::FAMILY, 0x0047_b4d0, crate::forms::methods::get_step(e, crate::word_as(this), crate::word_as(0x20u32)); registers this, 0x20u32).u32()
}

// Typed from 0058d4f0
/// Whether the shot's flags lack bit 4.
pub fn flag_4_clear(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + FLAGS) & 4 == 0
}

/// The `NiPoint3`-sized globals the shot point reads and writes.
const ZERO_POINT: u32 = 0x011f_426c;
const EULER_ANGLES: u32 = 0x011c_a738;
/// `0.0` (`double`).
const ZERO_DOUBLE: u32 = 0x0101_2060;
const VATS_POINT: u32 = 0x009c_9fe0;

// Typed from 0058d510
/// The shot's point (`RET 4`: the `NiPoint3` it fills and returns): the zero point, or with a
/// positive `00639b20` the VATS point at that distance (`009c9fe0` on `011f2250`), or else the
/// target node's world translation when there is one. With the "too close" byte at 1 and a
/// camera node, the Euler angles of the camera node's rotation go to `011ca738`; otherwise
/// those three are zeroed.
pub fn shot_point(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let base = this.addr();
    let mut point = [0u32; 3];
    let mut offset = 0u32;
    for word in point.iter_mut() {
        *word = e.mem.u32(ZERO_POINT + offset);
        offset += 4;
    }
    let distance = f64::from(typed_call!(
        crate::sky::FAMILY,
        0x0063_9b20,
        crate::sky::precipitation::float_at_5c(e, crate::word_as(this))
    ));
    // FCOMP; FNSTSW; TEST AH,0x41; JNZ: the VATS point only above 0.
    if distance > e.global::<f64>(ZERO_DOUBLE) {
        let distance = f64::from(typed_call!(
            crate::sky::FAMILY,
            0x0063_9b20,
            crate::sky::precipitation::float_at_5c(e, crate::word_as(this))
        ));
        point = e.with_stack(0xc, |e, local| {
            let at = e
                .call(
                    VATS_POINT,
                    &args![CAMERA_OUT_LIST, local, x87_store32(distance)],
                )
                .u32();
            [e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8)]
        });
    } else if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base + TARGET_NODE)
    ) != 0
    {
        let node = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base + TARGET_NODE)
        );
        let at = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(node))
        );
        point = [e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8)];
    }
    let angles = e.mem.u8(base + TOO_CLOSE_TEST) == 1
        && typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base + CAMERA_NODE)
        ) != 0;
    if angles {
        let node = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base + CAMERA_NODE)
        );
        let rotation = typed_call!(
            crate::pathing::FAMILY,
            0x006a_9540,
            crate::pathing::search::at_34(e, crate::word_as(node))
        );
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_92c0, crate::nimain::matrix3::to_euler_angles_xyz(e, crate::word_as(rotation), crate::word_as(EULER_ANGLES), crate::word_as(EULER_ANGLES + 4), crate::word_as(EULER_ANGLES + 8)); registers rotation, EULER_ANGLES, EULER_ANGLES + 4, EULER_ANGLES + 8);
    } else {
        let mut offset = 0u32;
        for _ in 0..3 {
            e.set_global(EULER_ANGLES + offset, 0.0f32);
            offset += 4;
        }
    }
    let mut offset = 0u32;
    for word in point {
        e.mem.set_u32(out.addr() + offset, word);
        offset += 4;
    }
    out
}

/// `ModelLoader::LoadFile` on the loader at `011c3b3c`.
const MODEL_LOADER: u32 = 0x011c_3b3c;
const CAMERA_RTTI: u32 = 0x011f_4a18;
/// `"DEFAULT: VATS Camera '%s' doesn't have an NiCamera as the first child. ..."`.
const NO_CAMERA_FORMAT: u32 = 0x0103_2a48;
/// `"DEFAULT: VATS Camera '%s' doesn't have any position data."`.
const NO_POSITION_FORMAT: u32 = 0x0103_2a08;
/// `"DEFAULT: VATS Camera '%s' has a bad FOV that was not created for a 4x3 aspect ratio."`.
const BAD_FOV_FORMAT: u32 = 0x0103_29a8;
/// The smallest frustum ratio (`double`, 0.74).
const MIN_FRUSTUM_RATIO: u32 = 0x0103_2a00;
/// The blend globals: active, start, fraction and length.
const BLEND_ACTIVE: u32 = 0x011c_a728;
const BLEND_START: u32 = 0x011c_a72c;
const BLEND_FRACTION: u32 = 0x011c_a730;
const BLEND_LENGTH: u32 = 0x011c_a734;
/// The blend points: from, offset, the camera position and world position.
const BLEND_FROM: u32 = 0x011c_a75c;
const BLEND_OFFSET: u32 = 0x011c_a7a8;
const CAMERA_POSITION: u32 = 0x011c_a77c;
const CAMERA_WORLD: u32 = 0x011e_0808;
/// The player character.
const PLAYER: u32 = 0x011d_ea3c;
/// `1.0` (`double`).
const ONE_DOUBLE: u32 = 0x0101_2070;
/// Whether a point equals the one at its argument.
const POINT_EQUALS: u32 = 0x0043_90c0;
/// `NiMatrix3::TransformVertices` (cdecl, five words) and `TESObjectREFR::GetOrientation`.
const POINT_SCALE: u32 = 0x0045_bb20;
const POINT_ADD: u32 = 0x0043_9e90;

/// The three words of a `NiPoint3` at `from`, written to `to`.
fn copy_point(e: &mut Engine, to: u32, from: u32) {
    let mut offset = 0u32;
    for _ in 0..3 {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
        offset += 4;
    }
}

// Typed from 0058c5d0
/// `BGSCameraShot::InitCamera` (`RET 8`: the target reference and the blend mode). With a model
/// file name the camera node (+0x6C) is loaded. Its first child must be an `NiCamera` (else a
/// warning, the node cleared and the model given to `0045a5e0`). With a node: one update at the
/// time at `011f21d4` (and, with flag 0x20, `004b70f0` with the negated time first), the ±1
/// "too close" byte settled from the node's controller, warnings for no position data and for a
/// frustum ratio below 0.74. Then the target is stored, `011e07c3` set, the blend mode picks the
/// blend, the blend start and fraction cleared, the blend points reset, the VATS camera sounds
/// played as needed and the player's third person camera caster set up.
///
/// The exe's exception-unwinding frame is not part of the body.
pub fn init_camera(e: &mut Engine, this: Ptr, target: u32, blend_mode: u32) {
    let base = this.addr();
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(base + MODEL))
    ) != 0
    {
        let name = e.vcall(base + MODEL, 0x14, &args![]).u32();
        let loader = e.global::<u32>(MODEL_LOADER);
        let node = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_7080,
            crate::cell_refs::model_requests::model_loader_load_file(
                e,
                crate::word_as(loader),
                crate::word_as(name),
                crate::word_as(0u32),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        ; words loader, name, 0u32, 1u32, 1u32, 0u32, 0u32))
        .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + CAMERA_NODE),
                crate::word_as(node)
            )
        );
    }
    let camera = if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base + CAMERA_NODE)
    ) == 0
    {
        0
    } else {
        let node = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base + CAMERA_NODE)
        );
        let child = typed_call!(
            crate::multibound::FAMILY,
            0x0045_bc00,
            crate::multibound::getters::node_child(e, crate::word_as(node), 0u32)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(e, crate::word_as(CAMERA_RTTI), crate::word_as(child))
        )
    };
    if camera == 0 {
        let name = e.vcall(base + MODEL, 0x14, &args![]).u32();
        e.call(WARNING, &args![NO_CAMERA_FORMAT, name]);
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + CAMERA_NODE),
                engine_core::Ptr::new(0)
            )
        );
        let name = e.vcall(base + MODEL, 0x14, &args![]).u32();
        let loader = e.global::<u32>(MODEL_LOADER);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_a5e0,
            crate::cell_refs::tes_p2::fn_0045a5e0(e, crate::word_as(loader), crate::word_as(name))
        );
    }
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base + CAMERA_NODE)
    ) != 0
    {
        let time = e.global::<u32>(0x011f_21d4);
        e.with_stack(0xc, |e, update| {
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(update),
                    crate::word_as(x87_quiet_bits(time)),
                    1u8,
                    0u8
                )
            );
            if typed_call!(FAMILY, 0x0058_cac0, flag_20(e, this)) {
                // FLD; FCHS; FSTP: the time negated.
                let negated = x87_quiet_bits(time) ^ 0x8000_0000;
                let node = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, base + CAMERA_NODE)
                );
                { let arg0 = node; let arg1 = negated; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_70f0, crate::forms::impact_records::set_item_values(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1) };
            }
            let node = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, base + CAMERA_NODE)
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update))
            );
        });
        if e.mem.u8(base + TOO_CLOSE_TEST) == 0xff && e.mem.u8(base + 0x76) == 0 {
            let node = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, base + CAMERA_NODE)
            );
            let controller = typed_call!(
                crate::scene::FAMILY,
                0x00a5_c570,
                crate::scene::passes::get_controller(
                    e,
                    crate::word_as(node),
                    engine_core::Ptr::new(0x011f_3714)
                )
            )
            .addr();
            if controller != 0 {
                let interpolator = e.vcall(controller, 0xc4, &args![0u32]).u32();
                let first = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0065_3270,
                    crate::dispatch::scene::cast_if(
                        e,
                        0x011f_3e50u32,
                        crate::word_as(interpolator)
                    )
                );
                let mut second = 0;
                if first == 0 {
                    second = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0065_3270,
                        crate::dispatch::scene::cast_if(
                            e,
                            0x011f_3e48u32,
                            crate::word_as(interpolator)
                        )
                    );
                } else {
                    let found = e.with_stack(0xc, |e, out| {
                        let word = out.addr();
                        typed_call!(
                            crate::animation::FAMILY,
                            0x0058_cb00,
                            crate::animation::interp::rotate_keys(
                                e,
                                crate::word_as(first),
                                crate::word_as(word),
                                crate::word_as(word + 4),
                                crate::word_as(word + 0xb)
                            )
                        );
                        e.mem.u32(word)
                    });
                    if found != 0 {
                        e.mem.set_u8(base + TOO_CLOSE_TEST, 1);
                    }
                }
                if second != 0
                    && typed_call!(FAMILY, 0x0058_cae0, flag_test_20(e, Ptr::new(second))) & 0xff
                        != 0
                {
                    e.mem.set_u8(base + TOO_CLOSE_TEST, 1);
                }
                if e.mem.u8(base + TOO_CLOSE_TEST) == 0xff {
                    e.mem.set_u8(base + TOO_CLOSE_TEST, 0);
                }
            }
        }
        let node = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base + CAMERA_NODE)
        );
        let position = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(node))
        )
        .addr();
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_90c0,
            crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
                e,
                crate::word_as(position),
                crate::word_as(ZERO_POINT)
            )
        ) {
            let name = e.vcall(base + MODEL, 0x14, &args![]).u32();
            e.call(WARNING, &args![NO_POSITION_FORMAT, name]);
        }
        let frustum = typed_call!(
            crate::draw::FAMILY,
            0x0045_bbe0,
            crate::draw::packet::camera_port(e, crate::word_as(camera))
        );
        let right = e.mem.u32(frustum + 4);
        let top = e.mem.u32(frustum + 8);
        let ratio = x87_div(x87_load32(top), x87_m32(right));
        // FCOMP; FNSTSW; TEST AH,5; JP: the warning runs only when below.
        if ratio < e.global::<f64>(MIN_FRUSTUM_RATIO) {
            let name = e.vcall(base + MODEL, 0x14, &args![]).u32();
            e.call(WARNING, &args![BAD_FOV_FORMAT, name]);
        }
    }
    e.mem.set_u32(base + TARGET_REF, target);
    e.set_global(0x011e_07c3u32, 1u8);
    match blend_mode {
        0 => {
            e.set_global(BLEND_ACTIVE, 1u8);
            let length = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, 0x011c_a79cu32)
            );
            let value = e.mem.u32(length);
            e.set_global(BLEND_LENGTH, x87_quiet_bits(value));
        }
        1 => e.set_global(BLEND_ACTIVE, 0u8),
        2 if e.mem.u32(base + CAMERA_ACTION) == 3 => {
            e.set_global(BLEND_ACTIVE, 1u8);
            let min_time = e.mem.u32(base + MIN_TIME);
            // FCOMP; FNSTSW; TEST AH,0x41; JNZ: the setting when not above 0 (NaN included).
            if x87_load32(min_time) > e.global::<f64>(ZERO_DOUBLE) {
                e.set_global(BLEND_LENGTH, x87_quiet_bits(min_time));
            } else {
                let length = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(e, 0x011c_a79cu32)
                );
                let value = e.mem.u32(length);
                e.set_global(BLEND_LENGTH, x87_quiet_bits(value));
            }
        }
        _ => {}
    }
    e.set_global::<f32>(BLEND_START, 0.0);
    e.set_global::<f32>(BLEND_FRACTION, 0.0);
    copy_point(e, BLEND_OFFSET, ZERO_POINT);
    copy_point(e, BLEND_FROM, ZERO_POINT);
    let action = typed_call!(
        crate::ai::FAMILY,
        0x009c_71c0,
        crate::ai::components::vats_get_current_action(e, crate::word_as(CAMERA_OUT_LIST))
    );
    let wants_in = action != 0 && e.global::<u8>(CAMERA_OUT_PENDING) == 0 && {
        let kind = e.mem.u32(action + 0x14);
        typed_call!(
            crate::forms::FAMILY,
            0x0058_cba0,
            crate::forms::methods::hit_me_get_offset(e, crate::word_as(kind), 4u32)
        ) || typed_call!(
            crate::forms::FAMILY,
            0x0058_cba0,
            crate::forms::methods::hit_me_get_offset(e, crate::word_as(kind), 8u32)
        ) || typed_call!(
            crate::forms::FAMILY,
            0x0058_cba0,
            crate::forms::methods::hit_me_get_offset(e, crate::word_as(kind), 0x10u32)
        )
    };
    if wants_in {
        if e.mem.u32(base + CAMERA_ACTION) == 2 {
            e.set_global(CAMERA_OUT_PENDING, 1u8);
            play_camera_sound(e, CAMERA_IN_SOUND);
        }
    } else if e.global::<u8>(CAMERA_OUT_PENDING) != 0 && e.mem.u32(base + CAMERA_ACTION) != 2 {
        e.set_global(CAMERA_OUT_PENDING, 0u8);
        play_camera_sound(e, CAMERA_OUT_SOUND);
    }
    let player = e.global::<u32>(PLAYER);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_edf0,
        crate::ai::methods::player_character_setup_3rd_person_camera_caster(
            e,
            crate::word_as(player)
        )
    );
}

// Typed from 0058cf60
/// The camera shot's per-frame update (`RET 4`: the time, a `float`). Without a camera node
/// nothing. Otherwise the node is updated at that time and its translation kept. When the shot
/// is past its first frame (+0x75) and the player's vtable +0x22C answers false, the player goes
/// first person. Otherwise the point is moved into the world, the timed blend runs or ends and
/// the camera's frustum is scaled to the screen's aspect ratio over 4/3. Last, the shot counts
/// as past its first frame once the camera is no farther than the setting at `011ca7d0` from
/// the shot's point.
pub fn update(e: &mut Engine, this: Ptr, time: u32) {
    let base = this.addr();
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base + CAMERA_NODE)
    ) == 0
    {
        return;
    }
    e.with_stack(0xc, |e, update| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(update),
                crate::word_as(x87_quiet_bits(time)),
                1u8,
                0u8
            )
        );
        let node = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base + CAMERA_NODE)
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update))
        );
    });
    let node = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base + CAMERA_NODE)
    );
    let translate = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c490,
        crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(node))
    )
    .addr();
    copy_point(e, CAMERA_POSITION, translate);
    e.with_stack(0xc, |e, point| {
        let point = point.addr();
        copy_point(e, point, CAMERA_POSITION);
        let player = e.global::<u32>(PLAYER);
        if e.mem.u8(base + TOO_CLOSE) != 0 && !e.vcall(player, 0x22c, &args![0u32]).bool() {
            typed_call!(
                crate::game_update::FAMILY,
                0x0095_0110,
                crate::game_update::player_steps::set_first_person(e, crate::word_as(player), 1u8)
            );
        } else {
            update_world(e, this, point, time);
        }
        let reached = e.with_stack(0x18, |e, scratch| {
            let shot_at = scratch.addr();
            let difference = scratch.addr() + 0xc;
            let at =
                typed_call!(FAMILY, 0x0058_d510, shot_point(e, this, Ptr::new(shot_at))).addr();
            let offset = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(at),
                    crate::word_as(difference),
                    crate::word_as(point)
                )
            )
            .addr();
            let distance = f64::from(typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(offset))
            ));
            let limit = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, 0x011c_a7d0u32)
            );
            let limit = e.mem.u32(limit);
            // FCOMP; FNSTSW; TEST AH,1; JNZ: reached unless the setting is below the distance
            // or that is NaN.
            x87_load32(limit) >= distance
        });
        if reached {
            e.mem.set_u8(base + TOO_CLOSE, 1);
        }
    });
}

/// `0058cf60`'s middle: the point moved into the world, the blend and the frustum.
fn update_world(e: &mut Engine, this: Ptr, point: u32, time: u32) {
    let base = this.addr();
    e.with_stack(0x24, |e, copy| {
        let copy = copy.addr();
        copy_point(e, copy, point);
        // `0058ccd0`: whether the flags have bit 1.
        if typed_call!(
            crate::forms::FAMILY,
            0x0058_ccd0,
            crate::forms::fields::test_bit_0_at_44_1(e, crate::word_as(this))
        ) {
            let by_target = typed_call!(FAMILY, 0x0058_d4f0, flag_4_clear(e, this))
                && e.mem.u32(base + TARGET_REF) != 0
                && e.mem.u32(base + LOCATION) == 2;
            let reference = if by_target {
                e.mem.u32(base + TARGET_REF)
            } else {
                e.global::<u32>(0x011f_21f0)
            };
            e.with_stack(0x24, |e, matrix| {
                let rotation = typed_call!(
                    crate::refr_3d::FAMILY,
                    0x0056_fa00,
                    crate::refr_3d::collision::tes_object_refr_get_orientation(
                        e,
                        crate::word_as(reference),
                        crate::word_as(matrix)
                    )
                )
                .addr();
                engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_82f0, crate::nimain::matrix3::transform_vertices(e, crate::word_as(rotation), crate::word_as(ZERO_POINT), crate::word_as(1u32), crate::word_as(copy), crate::word_as(point)); registers rotation, ZERO_POINT, 1u32, copy, point);
            });
        } else if typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base + LOCATION_NODE)
        ) != 0
        {
            let node = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, base + LOCATION_NODE)
            );
            let rotation = typed_call!(
                crate::pathing::FAMILY,
                0x006a_9540,
                crate::pathing::search::at_34(e, crate::word_as(node))
            );
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_82f0, crate::nimain::matrix3::transform_vertices(e, crate::word_as(rotation), crate::word_as(ZERO_POINT), crate::word_as(1u32), crate::word_as(copy), crate::word_as(point)); registers rotation, ZERO_POINT, 1u32, copy, point);
        }
    });
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base + LOCATION_NODE)
    ) == 0
    {
        return;
    }
    let mut first_frame = false;
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_90c0,
        crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
            e,
            crate::word_as(BLEND_FROM),
            crate::word_as(ZERO_POINT)
        )
    ) {
        copy_point(e, BLEND_FROM, CAMERA_WORLD);
        first_frame = true;
    }
    e.with_stack(0xc, |e, location| {
        let location = location.addr();
        let node = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base + LOCATION_NODE)
        );
        let translate = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(node))
        );
        copy_point(e, location, translate);
        typed_call!(
            crate::pathing::FAMILY,
            0x0063_c8a0,
            crate::pathing::point::add_to(e, crate::word_as(point), crate::word_as(location))
        );
        let player = e.global::<u32>(PLAYER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0094_a0c0,
            crate::ai::player_character::fn_0094a0c0(
                e,
                crate::word_as(player),
                crate::word_as(point),
                crate::word_as(location),
                crate::word_as(0u32)
            )
        );
    });
    copy_point(e, CAMERA_WORLD, point);
    if e.global::<u8>(BLEND_ACTIVE) != 0 {
        blend(e, this, first_frame, time);
    }
    let node = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base + CAMERA_NODE)
    );
    let camera = typed_call!(
        crate::multibound::FAMILY,
        0x0045_bc00,
        crate::multibound::getters::node_child(e, crate::word_as(node), 0u32)
    );
    if camera == 0 {
        return;
    }
    let mut own = [0u32; 7];
    let frustum = typed_call!(
        crate::draw::FAMILY,
        0x0045_bbe0,
        crate::draw::packet::camera_port(e, crate::word_as(camera))
    );
    let mut offset = 0u32;
    for word in own.iter_mut() {
        *word = e.mem.u32(frustum + offset);
        offset += 4;
    }
    let holder = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let target = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(holder))
    );
    let mut scaled = [0u32; 7];
    let frustum = typed_call!(
        crate::draw::FAMILY,
        0x0045_bbe0,
        crate::draw::packet::camera_port(e, crate::word_as(target))
    );
    let mut offset = 0u32;
    for word in scaled.iter_mut() {
        *word = e.mem.u32(frustum + offset);
        offset += 4;
    }
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    let width = typed_call!(
        crate::scene::FAMILY,
        0x004d_ee10,
        crate::scene::frame::renderer_width(e, crate::word_as(renderer))
    );
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    let height = typed_call!(
        crate::scene::FAMILY,
        0x004d_ee70,
        crate::scene::frame::renderer_height(e, crate::word_as(renderer))
    );
    // FILD qword (zero-extended); FDIVR; FDIV double [01021790]; FSTP.
    let aspect = x87_div(f64::from(width), f64::from(height));
    let ratio = x87_store32(x87_div(aspect, e.global::<f64>(0x0102_1790)));
    scaled[0] = x87_store32(x87_mul(x87_load32(own[0]), x87_m32(ratio)));
    scaled[1] = x87_store32(x87_mul(x87_load32(own[1]), x87_m32(ratio)));
    scaled[2] = x87_quiet_bits(own[2]);
    scaled[3] = x87_quiet_bits(own[3]);
    e.with_stack(0x1c, |e, frustum| {
        let mut offset = 0u32;
        for word in scaled {
            e.mem.set_u32(frustum.addr() + offset, word);
            offset += 4;
        }
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_faf0,
            crate::culling::camera::set_view_frustum(
                e,
                crate::word_as(target),
                crate::word_as(frustum)
            )
        );
    });
}

/// `0058cf60`'s timed blend.
fn blend(e: &mut Engine, this: Ptr, first_frame: bool, time: u32) {
    let base = this.addr();
    let end_blend = |e: &mut Engine| {
        e.set_global(BLEND_ACTIVE, 0u8);
        e.set_global::<f32>(BLEND_START, 0.0);
    };
    e.with_stack(0xc, |e, out| {
        let offset = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(CAMERA_WORLD),
                crate::word_as(out),
                crate::word_as(BLEND_FROM)
            )
        )
        .addr();
        copy_point(e, BLEND_OFFSET, offset);
    });
    let distance = f64::from(typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(BLEND_OFFSET))
    ));
    let limit = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, 0x011c_a76cu32)
    );
    let limit = e.mem.u32(limit);
    // FCOMP; FNSTSW; TEST AH,1; JNZ: the blend goes on while the setting is below the
    // distance, and on NaN.
    if x87_load32(limit) >= distance {
        end_blend(e);
        return;
    }
    if e.mem.u32(base + CAMERA_ACTION) == 0 {
        end_blend(e);
        return;
    }
    if first_frame && e.global::<u8>(CAMERA_OUT_PENDING) == 0 {
        play_camera_sound(e, CAMERA_IN_SOUND);
    }
    // FLD [734]; FLD1; FDIVRP; FLD time; FSUB [72c]; FMULP.
    let inverse = x87_div(1.0, x87_load32(e.global::<u32>(BLEND_LENGTH)));
    let elapsed = x87_sub(x87_load32(time), x87_m32(e.global::<u32>(BLEND_START)));
    let fraction = x87_store32(x87_mul(inverse, elapsed));
    e.set_global(BLEND_FRACTION, fraction);
    if x87_load32(fraction) >= e.global::<f64>(ONE_DOUBLE) {
        end_blend(e);
        return;
    }
    e.with_stack(0x18, |e, out| {
        let scaled = e
            .call(
                POINT_SCALE,
                &args![BLEND_OFFSET, out, x87_quiet_bits(fraction)],
            )
            .u32();
        let sum = e
            .call(POINT_ADD, &args![BLEND_FROM, out.addr() + 0xc, scaled])
            .u32();
        copy_point(e, CAMERA_WORLD, sum);
    });
}
