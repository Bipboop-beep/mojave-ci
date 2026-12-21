//! `TESWaterForm`'s unit (its Xbox PDB source unit), each function as the exe does it: the
//! shader data's constructor, the form's constructor, start values and destructors, its record
//! load (`Load`), `InitItem`, save, copy and compare, its getters and setters (the shader data's
//! address, the spell, the material text, the dangerous flag, the noise texture's name, the
//! `NiPointer` at +0x17C, the alpha as a fraction), the shader data's byte swap, the placeable
//! waters made on first use (`GetPlaceableLODWater`, `GetPlaceableAutoWater`) and the placeable
//! water's flag setters of this unit.
//!
//! `TESWaterForm` (form type 0x4E, 0x194 bytes on the PC): the `TESFullName` base at +0x18, the
//! `TESAttackDamageForm` base at +0x24, the noise `TESTexture` at +0x64, alpha and flags bytes at
//! +0x70 and +0x71, the material `BSStringT` at +0x74, the sound at +0x7C, the `WaterShaderData`
//! (0xC4 bytes) at +0x84, the three weather-control water forms at +0x148, the spell at +0x178, an
//! `NiPointer` at +0x17C, the automatic and LOD placeable waters at +0x180 and +0x184, and the
//! radiation damage and health restoration at +0x188 and +0x18C (Xbox PDB names, PC offsets).
//!
//! **Native.** `TESForm`'s functions, this unit's own and the leaves are typed calls, and so are
//! the natives of other families this unit reaches (the animation family's `NiPointer` start, the
//! extra data family's colour, the scene family's `NiPointer` assignment and frame word,
//! dispatch's release, the AI family's `NiPointer` copy, the C runtime's allocator, RTTI cast,
//! `memcpy` and `memcmp`, the draw family's free). The one-line bodies `TESForm`'s functions do in
//! place are done in place here too: a file's chunk size (`00401660`, +0x25C) and byte-swap byte
//! (`00401680`, +0x299), the record writer's big-endian byte (`00401500`, `011c54ba`). What stays
//! a call by address, as the translation makes it: the files' chunk reads, the word swap
//! (`00401080`), form flag 0x8's test (`004013e0`), the components' constructors, destructors,
//! loads and saves, the attack damage's setter (`0047ff50`), the strings, the placeable water's
//! functions, the effect item's getters, the log (which YUP and xNVSE may replace) and the
//! one-byte component setter (`004f15a0`, which JIP LN may replace). Every virtual call is made
//! through its slot.
//!
//! Floats: the constructor's and `Load`'s defaults are moved as the exe moves them, through
//! `FLD`/`FSTP`, which quiets a signalling NaN (`Load`'s 1.0 is an `FLD1`); the alpha
//! fraction is the exe's x87 division under the running thread's control word, stored as the
//! `f32` the exe returns.

use super::{tesform, FAMILY};
use crate::{crt, scene};
use engine_core::typed::leaf;
use engine_core::x87::{x87_div, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine, Ptr};

/// The casts' type descriptors: `TESForm`, `TESSound`, `SpellItem`, `TESWaterForm`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_SOUND: u32 = 0x0118_32fc;
const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
const TYPE_TES_WATER_FORM: u32 = 0x0118_4118;

// The form's members.
const FULL_NAME: u32 = 0x18;
const ATTACK_DAMAGE: u32 = 0x24;
const NOISE_TEXTURE: u32 = 0x64;
const ALPHA: u32 = 0x70;
const FLAGS: u32 = 0x71;
const MATERIAL: u32 = 0x74;
const SOUND: u32 = 0x7c;
const SHADER_DATA: u32 = 0x84;
/// `Data.fHeightUVScale0` .. `Data.fAmplitude2` (Xbox PDB): six floats in the shader data.
const HEIGHT_UV_SCALE: u32 = 0x130;
const WEATHER_CONTROL: u32 = 0x148;
const SPELL: u32 = 0x178;
const PLACEABLE_AUTO: u32 = 0x180;
const PLACEABLE_LOD: u32 = 0x184;
const RADIATION_DAMAGE: u32 = 0x188;
const HEALTH_RESTORATION: u32 = 0x18c;
/// The shader data's size.
const SHADER_DATA_SIZE: u32 = 0xc4;
const SHADER_DATA_DEFAULTS: u32 = 0x0057_e9c0;

/// The exe's float constants the defaults are moved from: 0.5, 2.0, 100.0 and 0.25 (the
/// constructor's at `01016248` and `010162c0`; `Load`'s at `01016410`, `01016248` and
/// `0101622c`); the alpha's divisor, a double (`01017a40`, 100.0).
const FLOAT_HALF: u32 = 0x0101_6248;
const FLOAT_HUNDRED: u32 = 0x0101_6410;
const FLOAT_QUARTER: u32 = 0x0101_622c;
const ALPHA_DIVISOR: u32 = 0x0101_7a40;

// The record reader's file calls.
const FILE_GET_FORM_TYPE: u32 = 0x0047_2660;
const FILE_GET_CHUNK: u32 = 0x0047_26b0;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
const FILE_GET_CHUNK_DATA: u32 = 0x0047_27f0;
const FILE_GET_CHUNK_DATA_SIZED: u32 = 0x0047_2890;
/// A file's current chunk size (`00401660`) and whether it swaps what it reads (`00401680`).
const FILE_CHUNK_SIZE_AT: u32 = 0x25c;
const FILE_SWAPPED_AT: u32 = 0x299;
const FULL_NAME_LOAD: u32 = 0x0048_7050;
const TEXTURE_LOAD_CHUNK: u32 = 0x0048_e3d0;
/// `004037f0` (`ECX` a `BSStringT`, the text, a word): sets the string.
const STRING_SET: u32 = 0x0040_37f0;
/// `004febd0` (`ECX` the form, a word): the `SNAM` word's store; `00407840` its getter.
const SNAM_STORE: u32 = 0x004f_ebd0;
const SNAM_GET: u32 = 0x0040_7840;
const RECORD_WATR: u32 = 0x4e;
const SIG_EDID: u32 = 0x4449_4445;
const SIG_OBND: u32 = 0x444e_424f;
const SIG_FULL: u32 = 0x4c4c_5546;
const SIG_DATA: u32 = 0x4154_4144;
const SIG_DNAM: u32 = 0x4d41_4e44;
const SIG_ANAM: u32 = 0x4d41_4e41;
const SIG_FNAM: u32 = 0x4d41_4e46;
const SIG_GNAM: u32 = 0x4d41_4e47;
const SIG_MNAM: u32 = 0x4d41_4e4d;
const SIG_NNAM: u32 = 0x4d41_4e4e;
const SIG_SNAM: u32 = 0x4d41_4e53;
const SIG_XNAM: u32 = 0x4d41_4e58;
/// The form's slots: the bound's load, the name, the editor id's set.
const SLOT_LOAD_BOUND: u32 = 0xe0;
const SLOT_NAME: u32 = 0x130;
const SLOT_SET_EDITOR_ID: u32 = 0x134;

// `InitItem`'s calls.
const FLAG_8_SET: u32 = 0x0040_13e0;
/// `005b5e40` (cdecl, format, ...): the log, which YUP and xNVSE may replace.
const PRINT: u32 = 0x005b_5e40;
const MISSING_SOUND: u32 = 0x0103_15d8;
const MISSING_SPELL: u32 = 0x0103_1590;
const MISSING_WATER_FORM: u32 = 0x0103_1548;
/// An effect item's effect code (`00403ea0`), its setting's flag test (`00403e60`) and its
/// magnitude (`EffectItem::GetMagnitude`, `00404390`).
const EFFECT_CODE: u32 = 0x0040_3ea0;
const SETTING_FLAG: u32 = 0x0040_3e60;
const EFFECT_MAGNITUDE: u32 = 0x0040_4390;

// The save's calls.
const FULL_NAME_SAVE: u32 = 0x0048_7010;
/// The noise texture's name length (`0048cee0`) and text, `""` when it has none (`00408da0`).
const TEXTURE_NAME_LENGTH: u32 = 0x0048_cee0;
const STRING_TEXT_OR_EMPTY: u32 = 0x0040_8da0;
/// `004048e0` (`ECX` a `BSStringT`): its length.
const STRING_LENGTH: u32 = 0x0040_48e0;
/// Whether the record writer swaps what it saves (`00401500`'s byte).
const BIG_ENDIAN: u32 = 0x011c_54ba;
/// The word swap (`00401080`, cdecl: the word's address, a byte the body never reads).
const SWAP_WORD: u32 = 0x0040_1080;
/// The attack damage's setter (`0047ff50`, `ECX` the component, a `u16`).
const ATTACK_DAMAGE_SET: u32 = 0x0047_ff50;

// The placeable waters' calls.
const PLACEABLE_SIZE: u32 = 0x50;
const PLACEABLE_CONSTRUCT: u32 = 0x004f_c1b0;
const PLACEABLE_SET_C360: u32 = 0x004f_c360;
const PLACEABLE_SET_C380: u32 = 0x004f_c380;
const PLACEABLE_SET_C3A0: u32 = 0x004f_c3a0;
const PLACEABLE_SET_C3C0: u32 = 0x004f_c3c0;
const PLACEABLE_SET_C3E0: u32 = 0x004f_c3e0;
const PLACEABLE_SET_C450: u32 = 0x004f_c450;
const PLACEABLE_SET_WATER: u32 = 0x0058_9f50;
/// `strcpy_s` (cdecl: destination, size, source).
const STRING_COPY: u32 = 0x0040_6d00;
const PLACEABLE_LOD_NAME: u32 = 0x0103_1630;
const PLACEABLE_AUTO_NAME: u32 = 0x0103_161c;
const NAME_SIZE: u32 = 0x104;

fn at(this: u32, offset: u32) -> u32 {
    this.wrapping_add(offset)
}

/// The word swap (`00401080` with 0) on the word at `at`.
fn swap_word(e: &mut Engine, at: u32) {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(at), crate::word_as(0u32))
    );
}

/// Whether `file` must swap what it reads (`00401680`).
fn file_swaps(e: &mut Engine, file: u32) -> bool {
    e.mem.u8(at(file, FILE_SWAPPED_AT)) != 0
}

/// The file's current chunk size (`00401660`).
fn chunk_size(e: &mut Engine, file: u32) -> u32 {
    e.mem.u32(at(file, FILE_CHUNK_SIZE_AT))
}

/// `FLD dword [src]; FSTP dword [dst]`: a signalling NaN comes back quiet.
fn copy_float(e: &mut Engine, src: u32, dst: u32) {
    let bits = e.mem.u32(src);
    e.mem.set_u32(dst, x87_quiet_bits(bits));
}

/// `other` cast from `TESForm` to `target`, or 0.
fn cast(e: &mut Engine, other: u32, target: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, other, 0u32, TYPE_TES_FORM, target, 0u32)
    )
}

// Typed from 0057ef10
/// The form's start values: alpha 0x4B, flags 0, no sound, an empty material string (`004037f0`
/// with 0, 0), the shader data's defaults (`0057e9c0` on `0057eef0`'s address) and no weather
/// forms.
pub fn init_values(e: &mut Engine, this: u32) {
    e.mem.set_u8(at(this, ALPHA), 0x4b);
    e.mem.set_u8(at(this, FLAGS), 0);
    e.mem.set_u32(at(this, SOUND), 0);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(at(this, MATERIAL)),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let data = typed_call!(
        crate::forms::FAMILY,
        0x0057_eef0,
        crate::forms::fields::teswaterform_member_address_at_84(e, Ptr::new(this))
    )
    .addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0057_e9c0,
        crate::forms::fallout_shared::water_shader_defaults(e, crate::word_as(data))
    );
    for i in 0..3 {
        e.mem.set_u32(at(this, WEATHER_CONTROL + 4 * i), 0);
    }
}

/// The shader data's byte swap when `file` must swap (`0057f3a0`).
fn swap_shader_data_for(e: &mut Engine, this: u32, file: u32) {
    if file_swaps(e, file) {
        typed_call!(
            FAMILY,
            0x0057_f3a0,
            shader_data_swap(e, at(this, SHADER_DATA))
        );
    }
}

/// A chunk read into a stack buffer of the current chunk's size, read with `limit` (0 for the
/// whole chunk), then `f` on the buffer.
fn with_chunk_buffer(e: &mut Engine, file: u32, limit: u32, f: impl FnOnce(&mut Engine, u32)) {
    let size = chunk_size(e, file);
    e.with_stack(size, |e, buffer| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_2890,
            crate::forms::plugin_loading::read_sized_chunk(
                e,
                crate::word_as(file),
                crate::word_as(buffer),
                crate::word_as(limit)
            )
        );
        f(e, buffer.addr());
    });
}

/// A word read with `TESFile::GetChunkData` into a stack word.
fn chunk_word(e: &mut Engine, file: u32) -> u32 {
    e.with_stack(4, |e, word| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_27f0,
            crate::forms::operations::tes_file_get_chunk_data(
                e,
                crate::word_as(file),
                crate::word_as(word)
            )
        );
        e.mem.u32(word.addr())
    })
}

// Typed from 0057ef80
/// `TESWaterForm::Load` (Xbox PDB): false unless the record is a `WATR`. Otherwise
/// `TESForm::LoadForm`, form flag 0x8 cleared, and every chunk read until the file has none left:
/// `EDID` (into a stack buffer of the chunk's size, at most 0x200 bytes, given to slot 0x134),
/// `OBND` (slot 0xE0), `FULL` (the `TESFullName`, null for a null form), `DATA` (with the size the
/// components take, `LoadData` with no destination; otherwise the shader data's 0xC4 bytes, the six
/// height and amplitude floats at their defaults and the attack damage 0; the shader data swapped
/// when the file swaps), `DNAM` (the shader data, swapped likewise), `ANAM` and `FNAM` (the alpha
/// and flags bytes), `GNAM` (the three weather forms, each word swapped when the file swaps),
/// `MNAM` (the material string, read whole into a stack buffer), `NNAM` (the noise texture),
/// `SNAM` (`004febd0`'s word) and `XNAM` (the spell). Returns true.
pub fn load(e: &mut Engine, this: u32, file: u32) -> bool {
    let record = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    ))
    .u8();
    if u32::from(record) != RECORD_WATR {
        return false;
    }
    typed_call!(FAMILY, 0x0048_5110, tesform::load_form(e, this, file));
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, this, false));
    loop {
        let chunk = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        );
        if chunk == 0 {
            break;
        }
        match chunk {
            SIG_EDID => with_chunk_buffer(e, file, 0x200, |e, buffer| {
                e.vcall(this, SLOT_SET_EDITOR_ID, &args![buffer]);
            }),
            SIG_OBND => {
                e.vcall(this, SLOT_LOAD_BOUND, &args![file]);
            }
            SIG_FULL => {
                let full_name = if this == 0 { 0 } else { at(this, FULL_NAME) };
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_7050,
                    crate::forms::form_components::load_full_name(
                        e,
                        crate::word_as(full_name),
                        crate::word_as(file)
                    )
                );
            }
            SIG_DATA => {
                let size = chunk_size(e, file);
                let expected =
                    typed_call!(FAMILY, 0x0048_6620, tesform::components_data_size(e, this));
                if size == expected {
                    typed_call!(FAMILY, 0x0048_61f0, tesform::load_data(e, this, file, 0, 0));
                    swap_shader_data_for(e, this, file);
                } else {
                    typed_call!(
                        FAMILY,
                        0x0048_61f0,
                        tesform::load_data(e, this, file, at(this, SHADER_DATA), 0xc4)
                    );
                    swap_shader_data_for(e, this, file);
                    let scale = at(this, HEIGHT_UV_SCALE);
                    copy_float(e, FLOAT_HUNDRED, scale);
                    copy_float(e, FLOAT_HUNDRED, at(scale, 4));
                    copy_float(e, FLOAT_HUNDRED, at(scale, 8));
                    e.mem.set_u32(at(scale, 0xc), 1.0f32.to_bits());
                    copy_float(e, FLOAT_HALF, at(scale, 0x10));
                    copy_float(e, FLOAT_QUARTER, at(scale, 0x14));
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_ff50,
                        crate::forms::component_members::set_attack_damage(
                            e,
                            crate::word_as(at(this, ATTACK_DAMAGE)),
                            crate::word_as(0u32)
                        )
                    );
                }
            }
            SIG_DNAM => {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(at(this, SHADER_DATA)),
                        crate::word_as(SHADER_DATA_SIZE)
                    )
                );
                swap_shader_data_for(e, this, file);
            }
            SIG_ANAM => {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(at(this, ALPHA)),
                        crate::word_as(1u32)
                    )
                );
            }
            SIG_FNAM => {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(at(this, FLAGS)),
                        crate::word_as(1u32)
                    )
                );
            }
            SIG_GNAM => {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(at(this, WEATHER_CONTROL)),
                        crate::word_as(0xcu32)
                    )
                );
                if file_swaps(e, file) {
                    for i in 0..3 {
                        swap_word(e, at(this, WEATHER_CONTROL + 4 * i));
                    }
                }
            }
            SIG_MNAM => with_chunk_buffer(e, file, 0, |e, buffer| {
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37f0,
                    crate::magic::effect_processing::bs_string_set(
                        e,
                        crate::word_as(at(this, MATERIAL)),
                        crate::word_as(buffer),
                        crate::word_as(0u32)
                    )
                );
            }),
            SIG_NNAM => {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_e3d0,
                    crate::forms::record_loaders::load_texture(
                        e,
                        crate::word_as(at(this, NOISE_TEXTURE)),
                        crate::word_as(file)
                    )
                );
            }
            SIG_SNAM => {
                let word = chunk_word(e, file);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_ebd0,
                    crate::forms::fields::bgstalkingactivator_write_u32_at_7c(
                        e,
                        crate::word_as(this),
                        crate::word_as(word)
                    )
                );
            }
            SIG_XNAM => {
                let word = chunk_word(e, file);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0057_f890,
                    crate::forms::records::set_tes_water_form_p_spell_item(e, Ptr::new(this), word)
                );
            }
            _ => {}
        }
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        ) {
            break;
        }
    }
    true
}

// Typed from 0057f3a0
/// The `WaterShaderData` byte swap: each word from +0x00 to +0xC0 but +0x34 swapped (`00401080`),
/// in address order.
pub fn shader_data_swap(e: &mut Engine, data: u32) {
    for offset in (0..=0xc0).step_by(4) {
        if offset != 0x34 {
            swap_word(e, at(data, offset));
        }
    }
}

/// One form id of `InitItem` at `field`: the compile index of the form's last file applied to a
/// stack copy of it, the form with that id looked up and cast to `target`, the cast stored back
/// at `field`, and `message` logged (with that id, the form's name and its own id) when it is 0.
fn resolve_form(e: &mut Engine, this: u32, field: u32, target: u32, message: u32) {
    e.with_stack(4, |e, id_at| {
        let id_at = id_at.addr();
        let id = e.mem.u32(field);
        e.mem.set_u32(id_at, id);
        let file = typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, this, -1));
        typed_call!(
            FAMILY,
            0x0048_5d50,
            tesform::add_compile_index(e, id_at, file)
        );
        let id = e.mem.u32(id_at);
        let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
        let found = cast(e, form, target);
        e.mem.set_u32(field, found);
        if e.mem.u32(field) == 0 {
            let own_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
            let name = e.vcall(this, SLOT_NAME, &[]).u32();
            let id = e.mem.u32(id_at);
            e.call(PRINT, &args![message, id, name, own_id]);
        }
    });
}

// Typed from 0057f8b0
/// `TESWaterForm::InitItem` (Xbox PDB): unless form flag 0x8 is set, the form ids `Load` left
/// resolved (the sound to a `TESSound`, the spell to a `SpellItem`, each weather form to a
/// `TESWaterForm`, each only when set). With a spell whose effect list is not empty, its effects
/// walked until both values are set: each effect of code 0x36 whose setting has flag 4 stores its
/// magnitude as the radiation damage (later ones overwrite), and each of code 0x10 without it the
/// health restoration. Then form flag 0x8 set.
pub fn init_item(e: &mut Engine, this: u32) {
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    if e.mem.u32(at(this, SOUND)) != 0 {
        resolve_form(e, this, at(this, SOUND), TYPE_TES_SOUND, MISSING_SOUND);
    }
    if e.mem.u32(at(this, SPELL)) != 0 {
        resolve_form(e, this, at(this, SPELL), TYPE_SPELL_ITEM, MISSING_SPELL);
        let spell = e.mem.u32(at(this, SPELL));
        if spell != 0
            && !typed_call!(
                leaf::FAMILY,
                0x0082_56d0,
                leaf::both_words_zero(e, spell.wrapping_add(0x28))
            )
        {
            walk_effects(e, this, spell);
        }
    }
    for i in 0..3 {
        let field = at(this, WEATHER_CONTROL + 4 * i);
        if e.mem.u32(field) != 0 {
            resolve_form(e, this, field, TYPE_TES_WATER_FORM, MISSING_WATER_FORM);
        }
    }
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, this, true));
}

/// `InitItem`'s walk of the spell's effect list: from the spell + 0x24, the item of a node the
/// word at `006815c0(node + 4)`, the next node `00726070(node + 4) - 4` (none for 0).
fn walk_effects(e: &mut Engine, this: u32, spell: u32) {
    let mut node = spell.wrapping_add(0x24);
    let mut radiation = 0u32;
    let mut health = 0u32;
    while node != 0 && (radiation == 0 || health == 0) {
        let item_at = typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, node.wrapping_add(4))
        );
        let effect = e.mem.u32(item_at);
        let mut matched = false;
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_3ea0,
            crate::magic::operations::effectitem_query_i_actor_value(e, crate::word_as(effect))
        ))
        .u32()
            == 0x36
        {
            let setting = typed_call!(
                scene::FAMILY,
                0x0082_5c00,
                scene::frame::word_at_14(e, Ptr::new(effect))
            );
            if engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_3e60,
                crate::dispatch::forward::effectitem_forward(
                    e,
                    crate::word_as(setting),
                    crate::word_as(4u32)
                )
            ) {
                radiation = effect;
                let magnitude = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_4390,
                    crate::magic::operations::effect_item_get_magnitude(
                        e,
                        crate::word_as(radiation)
                    )
                ))
                .u32();
                e.mem.set_u32(at(this, RADIATION_DAMAGE), magnitude);
                matched = true;
            }
        }
        if !matched
            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_3ea0,
                crate::magic::operations::effectitem_query_i_actor_value(e, crate::word_as(effect))
            ))
            .u32()
                == 0x10
        {
            let setting = typed_call!(
                scene::FAMILY,
                0x0082_5c00,
                scene::frame::word_at_14(e, Ptr::new(effect))
            );
            if !engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_3e60,
                crate::dispatch::forward::effectitem_forward(
                    e,
                    crate::word_as(setting),
                    crate::word_as(4u32)
                )
            ) {
                health = effect;
                let magnitude = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_4390,
                    crate::magic::operations::effect_item_get_magnitude(e, crate::word_as(health))
                ))
                .u32();
                e.mem.set_u32(at(this, HEALTH_RESTORATION), magnitude);
            }
        }
        let next = typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, node.wrapping_add(4))
        );
        node = if next != 0 { next.wrapping_sub(4) } else { 0 };
    }
}

/// Whether the record writer swaps what it saves (`00401500`).
fn saves_big_endian(e: &mut Engine) -> bool {
    e.mem.u8(BIG_ENDIAN) != 0
}

// Typed from 0057fbf0
/// `TESWaterForm`'s record save: `TESForm::StartForm`, the full name, `NNAM` (the noise texture's
/// name and its terminator), `ANAM` and `FNAM` (the alpha and flags bytes), `MNAM` (the material
/// text and its terminator), `SNAM` and `XNAM` (the sound's and the spell's ids, when set),
/// `TESForm::SaveData`, `DNAM` (the shader data, swapped before and after when the writer is
/// big-endian), `GNAM` (the three weather forms' ids from a stack array, 0 for none) and
/// `TESForm::CloseForm`.
pub fn save(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, this));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(at(this, FULL_NAME)))
    );
    let length = e
        .call(TEXTURE_NAME_LENGTH, &args![at(this, NOISE_TEXTURE)])
        .u32()
        .wrapping_add(1);
    let text = e
        .call(STRING_TEXT_OR_EMPTY, &args![at(this, NOISE_TEXTURE)])
        .u32();
    typed_call!(
        FAMILY,
        0x0048_56f0,
        tesform::add_chunk_array(e, SIG_NNAM, text, length)
    );
    let alpha = u32::from(e.mem.u8(at(this, ALPHA)));
    typed_call!(
        FAMILY,
        0x0048_58f0,
        tesform::add_chunk_byte(e, SIG_ANAM, alpha)
    );
    let flags = u32::from(e.mem.u8(at(this, FLAGS)));
    typed_call!(
        FAMILY,
        0x0048_58f0,
        tesform::add_chunk_byte(e, SIG_FNAM, flags)
    );
    let length = e
        .call(STRING_LENGTH, &args![at(this, MATERIAL)])
        .u32()
        .wrapping_add(1);
    let text = typed_call!(
        crate::forms::FAMILY,
        0x0057_fda0,
        crate::forms::methods::bs_string_t_get_water_material_id(e, Ptr::new(this))
    );
    typed_call!(
        FAMILY,
        0x0048_56f0,
        tesform::add_chunk_array(e, SIG_MNAM, text, length)
    );
    for (field, tag) in [(SOUND, SIG_SNAM), (SPELL, SIG_XNAM)] {
        let form = e.mem.u32(at(this, field));
        if form != 0 {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            typed_call!(FAMILY, 0x0048_5910, tesform::add_chunk_word(e, tag, id));
        }
    }
    typed_call!(FAMILY, 0x0048_5e00, tesform::save_data(e, this));
    let data = at(this, SHADER_DATA);
    if saves_big_endian(e) {
        typed_call!(FAMILY, 0x0057_f3a0, shader_data_swap(e, data));
    }
    typed_call!(
        FAMILY,
        0x0048_5990,
        tesform::add_chunk_data(e, SIG_DNAM, data, SHADER_DATA_SIZE)
    );
    if saves_big_endian(e) {
        typed_call!(FAMILY, 0x0057_f3a0, shader_data_swap(e, data));
    }
    e.with_stack(0xc, |e, ids| {
        let ids = ids.addr();
        for i in 0..3 {
            let form = e.mem.u32(at(this, WEATHER_CONTROL + 4 * i));
            let id = if form == 0 {
                0
            } else {
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
            };
            e.mem.set_u32(at(ids, 4 * i), id);
        }
        typed_call!(
            FAMILY,
            0x0048_5710,
            tesform::add_chunk_array_words(e, SIG_GNAM, ids, 3)
        );
    });
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, this));
}

/// `memcpy(to, from, n)`, the game's wrapper (`00401460`).
fn copy_memory(e: &mut Engine, to: u32, from: u32, n: u32) {
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(e, Ptr::new(to), Ptr::new(from), n)
    );
}

/// `_memcmp(a, b, n)` (`00ec4835`): whether the bytes differ.
fn bytes_differ(e: &mut Engine, a: u32, b: u32, n: u32) -> bool {
    typed_call!(crt::FAMILY, 0x00ec_4835, crt::mem::memcmp(e, a, b, n)) != 0
}

// Typed from 0057fde0
/// `TESWaterForm`'s copy from `source`: when it casts to a `TESWaterForm`, the components
/// (`TESForm::CopyAllComponents`), the flags and alpha bytes, the shader data, the `SNAM` word,
/// the spell, the three weather forms, the noise texture (its slot 2 with the source's) and the
/// material text.
pub fn copy(e: &mut Engine, this: u32, source: u32) {
    let other = cast(e, source, TYPE_TES_WATER_FORM);
    if other == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, this, other)
    );
    let flags = e.mem.u8(at(other, FLAGS));
    e.mem.set_u8(at(this, FLAGS), flags);
    let alpha = e.mem.u8(at(other, ALPHA));
    e.mem.set_u8(at(this, ALPHA), alpha);
    let from = typed_call!(
        crate::forms::FAMILY,
        0x0057_eef0,
        crate::forms::fields::teswaterform_member_address_at_84(e, Ptr::new(other))
    )
    .addr();
    let to = typed_call!(
        crate::forms::FAMILY,
        0x0057_eef0,
        crate::forms::fields::teswaterform_member_address_at_84(e, Ptr::new(this))
    )
    .addr();
    copy_memory(e, to, from, SHADER_DATA_SIZE);
    let word = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_7840,
        crate::magic::effect_setting::enchant_effect(e, crate::word_as(other))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_ebd0,
        crate::forms::fields::bgstalkingactivator_write_u32_at_7c(
            e,
            crate::word_as(this),
            crate::word_as(word)
        )
    );
    let spell = typed_call!(
        crate::forms::FAMILY,
        0x0057_fed0,
        crate::forms::records::get_tes_water_form_p_spell_item(e, Ptr::new(other))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0057_f890,
        crate::forms::records::set_tes_water_form_p_spell_item(e, Ptr::new(this), spell)
    );
    copy_memory(
        e,
        at(this, WEATHER_CONTROL),
        at(other, WEATHER_CONTROL),
        0xc,
    );
    e.vcall(at(this, NOISE_TEXTURE), 8, &args![at(other, NOISE_TEXTURE)]);
    let text = typed_call!(
        crate::forms::FAMILY,
        0x0057_fda0,
        crate::forms::methods::bs_string_t_get_water_material_id(e, Ptr::new(other))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0057_fef0,
        crate::dispatch::forward::bs_string_t_forward_to_member_string_set(e, Ptr::new(this), text)
    );
}

// Typed from 0057ff10
/// `TESWaterForm`'s compare with `other`: true (they differ) unless it casts to a `TESWaterForm`
/// and `TESForm::CompareAllComponents` finds nothing, and the flags and alpha bytes, the shader
/// data, the noise texture (its slot 3), the `SNAM` words, the material texts (as pointers), the
/// spells and the three weather forms all match, compared in that order.
pub fn compare(e: &mut Engine, this: u32, other: u32) -> bool {
    let other = cast(e, other, TYPE_TES_WATER_FORM);
    if other == 0 {
        return true;
    }
    if typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, this, other)
    ) != 0
    {
        return true;
    }
    if e.mem.u8(at(this, FLAGS)) != e.mem.u8(at(other, FLAGS)) {
        return true;
    }
    if e.mem.u8(at(this, ALPHA)) != e.mem.u8(at(other, ALPHA)) {
        return true;
    }
    let theirs = typed_call!(
        crate::forms::FAMILY,
        0x0057_eef0,
        crate::forms::fields::teswaterform_member_address_at_84(e, Ptr::new(other))
    )
    .addr();
    let own = typed_call!(
        crate::forms::FAMILY,
        0x0057_eef0,
        crate::forms::fields::teswaterform_member_address_at_84(e, Ptr::new(this))
    )
    .addr();
    if bytes_differ(e, own, theirs, SHADER_DATA_SIZE) {
        return true;
    }
    if e.vcall(
        at(this, NOISE_TEXTURE),
        0xc,
        &args![at(other, NOISE_TEXTURE)],
    )
    .bool()
    {
        return true;
    }
    let own = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_7840,
        crate::magic::effect_setting::enchant_effect(e, crate::word_as(this))
    );
    if own
        != engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_7840,
            crate::magic::effect_setting::enchant_effect(e, crate::word_as(other))
        )
    {
        return true;
    }
    let own = typed_call!(
        crate::forms::FAMILY,
        0x0057_fda0,
        crate::forms::methods::bs_string_t_get_water_material_id(e, Ptr::new(this))
    );
    if own
        != typed_call!(
            crate::forms::FAMILY,
            0x0057_fda0,
            crate::forms::methods::bs_string_t_get_water_material_id(e, Ptr::new(other))
        )
    {
        return true;
    }
    let own = typed_call!(
        crate::forms::FAMILY,
        0x0057_fed0,
        crate::forms::records::get_tes_water_form_p_spell_item(e, Ptr::new(this))
    );
    if own
        != typed_call!(
            crate::forms::FAMILY,
            0x0057_fed0,
            crate::forms::records::get_tes_water_form_p_spell_item(e, Ptr::new(other))
        )
    {
        return true;
    }
    bytes_differ(
        e,
        at(this, WEATHER_CONTROL),
        at(other, WEATHER_CONTROL),
        0xc,
    )
}

// Typed from 00580100
/// The alpha as a fraction: the alpha byte divided by the double at `01017a40` (x87, under the
/// running thread's control word), rounded to the `f32` returned.
pub fn alpha_fraction(e: &mut Engine, this: u32) -> f32 {
    let alpha = f64::from(e.mem.u8(at(this, ALPHA)));
    let divisor = e.mem.f64(ALPHA_DIVISOR);
    f32::from_bits(x87_store32(x87_div(alpha, divisor)))
}

/// A new `BGSPlaceableWater`: a block of 0x50 bytes constructed (`004fc1b0`), or 0 when the
/// allocation fails.
fn new_placeable(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, PLACEABLE_SIZE)
    )
    .addr();
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_c1b0,
        crate::forms::lifecycle::bgsplaceablewater_bgsplaceablewater(e, crate::word_as(block))
    )
    .addr()
}

/// The placeable water's name: `text` copied into a stack buffer of `size` bytes (0x104 of them
/// passed on), given to its slot 0x134. The placeable is read again from `slot` for the call.
fn name_placeable(e: &mut Engine, slot: u32, size: u32, text: u32) {
    e.with_stack(size, |e, name| {
        e.call(STRING_COPY, &args![name, NAME_SIZE, text]);
        let placeable = e.mem.u32(slot);
        e.vcall(placeable, SLOT_SET_EDITOR_ID, &args![name]);
    });
}

// Typed from 00580130
/// `TESWaterForm::GetPlaceableAutoWater` (Xbox PDB): the automatic `BGSPlaceableWater` (+0x180),
/// made on the first call: allocated and constructed, made temporary, its flags set (`004fc450`
/// on, 0x400 on, `004fc3a0` on, 0x10 and 0x20 on), named "PlaceableAutoWater" (a 0x10C-byte
/// buffer) and given this water form (`00589f50`). Each step reads the member again.
pub fn placeable_auto_water(e: &mut Engine, this: u32) -> u32 {
    let slot = at(this, PLACEABLE_AUTO);
    if e.mem.u32(slot) == 0 {
        let water = new_placeable(e);
        e.mem.set_u32(slot, water);
        let p = e.mem.u32(slot);
        typed_call!(FAMILY, 0x0048_4490, tesform::set_temporary(e, p));
        let p = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004f_c450,
            crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_7(
                e,
                crate::word_as(p),
                crate::word_as(1u32)
            )
        );
        let p = e.mem.u32(slot);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0058_0310,
            crate::dispatch::forward::teswaterform_forward_placeable_set_flag_3(e, Ptr::new(p), 1)
        );
        let p = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004f_c3a0,
            crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_3(
                e,
                crate::word_as(p),
                crate::word_as(1u32)
            )
        );
        let p = e.mem.u32(slot);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0058_02d0,
            crate::dispatch::forward::teswaterform_forward_placeable_set_flag(e, Ptr::new(p), 1)
        );
        let p = e.mem.u32(slot);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0058_02f0,
            crate::dispatch::forward::teswaterform_forward_placeable_set_flag_2(e, Ptr::new(p), 1)
        );
        name_placeable(e, slot, 0x10c, PLACEABLE_AUTO_NAME);
        let p = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_9f50,
            crate::forms::records::set_bgs_acoustic_space_e_env_type(
                e,
                crate::word_as(p),
                crate::word_as(this)
            )
        );
    }
    e.mem.u32(slot)
}

// Typed from 00580330
/// `TESWaterForm::GetPlaceableLODWater` (Xbox PDB): the LOD `BGSPlaceableWater` (+0x184), made on
/// the first call: allocated and constructed, made temporary, its flags set (0x8000000 on,
/// `004fc360` on, `004fc3e0` off, 0x2 off, `004fc380` off, `004fc3a0` on, 0x10 on, 0x20 off,
/// `004fc3c0` on, 0x80 off, 0x100 off), named "PlaceableLODWater" (a 0x104-byte buffer) and given
/// this water form (`00589f50`). Each step reads the member again.
pub fn placeable_lod_water(e: &mut Engine, this: u32) -> u32 {
    let slot = at(this, PLACEABLE_LOD);
    if e.mem.u32(slot) == 0 {
        let water = new_placeable(e);
        e.mem.set_u32(slot, water);
        let p = e.mem.u32(slot);
        typed_call!(FAMILY, 0x0048_4490, tesform::set_temporary(e, p));
        let p = e.mem.u32(slot);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0058_05a0,
            crate::dispatch::forward::teswaterform_forward_placeable_set_flag_7(e, Ptr::new(p), 1)
        );
        let p = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004f_c360,
            crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits(
                e,
                crate::word_as(p),
                crate::word_as(true)
            )
        );
        let p = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004f_c3e0,
            crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_5(
                e,
                crate::word_as(p),
                crate::word_as(false)
            )
        );
        let p = e.mem.u32(slot);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0058_0540,
            crate::dispatch::forward::teswaterform_forward_placeable_set_flag_4(e, Ptr::new(p), 0)
        );
        let p = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004f_c380,
            crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_2(
                e,
                crate::word_as(p),
                crate::word_as(false)
            )
        );
        let p = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004f_c3a0,
            crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_3(
                e,
                crate::word_as(p),
                crate::word_as(true)
            )
        );
        let p = e.mem.u32(slot);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0058_02d0,
            crate::dispatch::forward::teswaterform_forward_placeable_set_flag(e, Ptr::new(p), 1)
        );
        let p = e.mem.u32(slot);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0058_02f0,
            crate::dispatch::forward::teswaterform_forward_placeable_set_flag_2(e, Ptr::new(p), 0)
        );
        let p = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004f_c3c0,
            crate::dispatch::forward::bgsplaceablewater_forward_set_flag_bits_4(
                e,
                crate::word_as(p),
                crate::word_as(true)
            )
        );
        let p = e.mem.u32(slot);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0058_0560,
            crate::dispatch::forward::teswaterform_forward_placeable_set_flag_5(e, Ptr::new(p), 0)
        );
        let p = e.mem.u32(slot);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0058_0580,
            crate::dispatch::forward::teswaterform_forward_placeable_set_flag_6(e, Ptr::new(p), 0)
        );
        name_placeable(e, slot, NAME_SIZE, PLACEABLE_LOD_NAME);
        let p = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_9f50,
            crate::forms::records::set_bgs_acoustic_space_e_env_type(
                e,
                crate::word_as(p),
                crate::word_as(this)
            )
        );
    }
    e.mem.u32(slot)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(0x0057_ef10, init_values(u32)),
        entry!(0x0057_ef80, load(u32, u32) -> bool),
        entry!(0x0057_f3a0, shader_data_swap(u32)),
        entry!(0x0057_f8b0, init_item(u32)),
        entry!(0x0057_fbf0, save(u32)),
        entry!(0x0057_fde0, copy(u32, u32)),
        entry!(0x0057_ff10, compare(u32, u32) -> bool),
        entry!(0x0058_0100, alpha_fraction(u32) -> f32),
        entry!(0x0058_0130, placeable_auto_water(u32) -> u32),
        entry!(0x0058_0330, placeable_lod_water(u32) -> u32),
    ]
}
