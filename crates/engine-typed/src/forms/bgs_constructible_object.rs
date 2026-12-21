//! `BGSConstructibleObject`'s functions (the Xbox PDB's `bgsconstructibleobject` source unit),
//! each as the exe does it.
//!
//! The form id resolution and the record's chunk handling go through `TESForm`'s typed calls
//! and the leaves family's; the other record classes' loaders, the cast, the allocator-backed
//! stack buffers and the logger are calls by address.
//!
//! No floats.

use super::{tesform, FAMILY};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

/// `__RTDynamicCast` (`00ec43fb`, five words).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// Type descriptors `.?AVTESForm@@`, `.?AVBGSListForm@@`, `.?AVTESBoundObject@@`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_BGS_LIST_FORM: u32 = 0x0118_63d4;
const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
/// The form's name virtual slot.
const NAME_SLOT: u32 = 0x130;
/// `005b5e40` (cdecl, variable): prints a warning.
const PRINT: u32 = 0x005b_5e40;
/// "MASTERFILE: Could not find item list (%08X) on constructible object '%s' (%08X)."
const MISSING_ITEM_LIST_FORMAT: u32 = 0x0102_4780;
/// "MASTERFILE: Could not find created item (%08X) on constructible object '%s' (%08X)."
const MISSING_CREATED_ITEM_FORMAT: u32 = 0x0102_4728;

/// Chunk signatures, as the little-endian words of their four letters.
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_MODD: u32 = 0x4444_4f4d;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_MOSD: u32 = 0x4453_4f4d;
const CHUNK_DSTD: u32 = 0x4454_5344;
const CHUNK_SCRI: u32 = 0x4952_4353;
const CHUNK_MODL: u32 = 0x4c44_4f4d;
const CHUNK_FULL: u32 = 0x4c4c_5546;
const CHUNK_CNAM: u32 = 0x4d41_4e43;
const CHUNK_RNAM: u32 = 0x4d41_4e52;
const CHUNK_ICON: u32 = 0x4e4f_4349;
const CHUNK_MICO: u32 = 0x4f43_494d;
const CHUNK_MODS: u32 = 0x5344_4f4d;
const CHUNK_MODT: u32 = 0x5444_4f4d;
const CHUNK_DEST: u32 = 0x5453_4544;

/// The most an `EDID` chunk is read with.
const EDITOR_ID_MAXIMUM: u32 = 0x200;
/// The object's virtual slots called with the file for `OBND` and with the text of an `EDID`
/// chunk.
const SLOT_LOAD_BOUNDS: u32 = 0xe0;
const SLOT_SET_EDITOR_ID: u32 = 0x134;

/// Component offsets inside the object (PC).
const FULL_NAME_OFFSET: u32 = 0x30;
const MODEL_OFFSET: u32 = 0x3c;
const TEXTURE_OFFSET: u32 = 0x5c;
const SCRIPTABLE_OFFSET: u32 = 0x68;
const DESTRUCTIBLE_OFFSET: u32 = 0x84;
const MESSAGE_ICON_OFFSET: u32 = 0x8c;
/// The item list and the created item (form ids until `InitItem`), saved as `RNAM` and `CNAM`.
const ITEM_LIST_OFFSET: u32 = 0xac;
const CREATED_ITEM_OFFSET: u32 = 0xb0;

/// Resolves the form id stored at `this + offset` (when non-zero): adjusted to the form's file,
/// looked up, cast from `TESForm` to `target_type`, and stored back; a warning with `format`
/// when nothing is found.
fn resolve_form_id(e: &mut Engine, this: Ptr, offset: u32, target_type: u32, format: u32) {
    let slot = this.addr() + offset;
    let loaded = e.mem.u32(slot);
    if loaded == 0 {
        return;
    }
    let adjusted = e.with_stack(4, |e, id| {
        e.mem.set_u32(id.addr(), loaded);
        let file = typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, this.addr(), -1));
        typed_call!(
            FAMILY,
            0x0048_5d50,
            tesform::add_compile_index(e, id.addr(), file)
        );
        e.mem.u32(id.addr())
    });
    let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, adjusted));
    let cast = e
        .call(
            DYNAMIC_CAST,
            &args![form, 0u32, TYPE_TES_FORM, target_type, 0u32],
        )
        .u32();
    e.mem.set_u32(slot, cast);
    if e.mem.u32(slot) == 0 {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this.addr()));
        let name = e.vcall(this.addr(), NAME_SLOT, &args![]).u32();
        e.call(PRINT, &args![format, adjusted, name, id]);
    }
}

// Typed from 004f95a0
/// `BGSConstructibleObject::InitItem`: unless `004013e0` answers true, runs
/// `TESObjectMISC::InitItem`, resolves the item list id (+0xAC, a `BGSListForm`) and the created
/// item id (+0xB0, a `TESBoundObject`), each adjusted to the form's file, looked up and cast,
/// with a `MASTERFILE` warning naming the object when one is not found, and sets form flag 0x8.
pub fn init_item(e: &mut Engine, this: Ptr) {
    if u8::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    )) != 0
    {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_a9a0,
        crate::forms::file_records::tes_object_misc_init_item(e, crate::word_as(this))
    );
    resolve_form_id(
        e,
        this,
        ITEM_LIST_OFFSET,
        TYPE_BGS_LIST_FORM,
        MISSING_ITEM_LIST_FORMAT,
    );
    resolve_form_id(
        e,
        this,
        CREATED_ITEM_OFFSET,
        TYPE_TES_BOUND_OBJECT,
        MISSING_CREATED_ITEM_FORMAT,
    );
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, this.addr(), true)
    );
}

/// Reads one word chunk (cleared first) through `004727f0`.
pub(super) fn read_chunk_word(e: &mut Engine, file: Ptr) -> u32 {
    e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), 0);
        typed_call!(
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

// Typed from 004f96f0
/// The constructible object's record load (`RET 4`, `file`; unnamed in the engine map), answers
/// true. Reads the form header, clears form flag 0x8, then every chunk of the record: `EDID`
/// into a stack buffer for virtual slot `0x134`; `DATA` through `TESForm::LoadData`; `OBND` to
/// slot `0xe0`; `FULL`, the model chunks, `ICON`, `MICO` and `DEST`/`DSTD` to their components;
/// `MODS` unpacked as a texture swap on +0x3C; `SCRI` into the scriptable form; `RNAM`/`CNAM`
/// into the item list and created item words.
///
/// The components are null for a null `this`, as the code tests. The exe's stack cookie is not
/// part of the body.
pub fn load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let object = this.addr();
    let component = |offset: u32| if object == 0 { 0 } else { object + offset };
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, object, file.addr())
    );
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, object, false));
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
            CHUNK_EDID => {
                let size = typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                );
                // `_alloca_probe_16`: the buffer is the size rounded up to 16 bytes.
                let reserved = size.wrapping_add(15) & !15;
                e.with_stack(reserved, |e, buffer| {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(buffer), crate::word_as(EDITOR_ID_MAXIMUM)); registers file, buffer, EDITOR_ID_MAXIMUM);
                    e.vcall(object, SLOT_SET_EDITOR_ID, &args![buffer]);
                });
            }
            CHUNK_DATA => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_61f0,
                    crate::forms::tesform::load_data(
                        e,
                        crate::word_as(this),
                        crate::word_as(file),
                        0u32,
                        crate::word_as(0u32)
                    )
                );
            }
            CHUNK_OBND => {
                e.vcall(object, SLOT_LOAD_BOUNDS, &args![file]);
            }
            CHUNK_FULL => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_7050,
                    crate::forms::form_components::load_full_name(
                        e,
                        crate::word_as(component(FULL_NAME_OFFSET)),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_MODL | CHUNK_MODD | CHUNK_MOSD | CHUNK_MODT => {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_92d0,
                    crate::forms::models::load_model(
                        e,
                        crate::word_as(component(MODEL_OFFSET)),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_MODS => {
                let size = typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                );
                let reserved = size.wrapping_add(15) & !15;
                e.with_stack(reserved, |e, buffer| {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(buffer), crate::word_as(size)); registers file, buffer, size);
                    let word = typed_call!(
                        crate::magic::FAMILY,
                        0x0040_3570,
                        crate::magic::alchemy_item::form_version(e, crate::word_as(file))
                    );
                    engine_core::typed_call!(crate::forms::FAMILY,0x0048_a7b0,crate::forms::texture_swaps::unpack(e,crate::word_as(object.wrapping_add(MODEL_OFFSET)),crate::word_as(buffer),crate::word_as(size),crate::word_as(u32::from(word))));
                });
            }
            CHUNK_ICON => {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_e3d0,
                    crate::forms::record_loaders::load_texture(
                        e,
                        crate::word_as(component(TEXTURE_OFFSET)),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_MICO => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_a290,
                    crate::forms::lifecycle::bgsmessageicon_load_texture_chunk(
                        e,
                        crate::word_as(component(MESSAGE_ICON_OFFSET)),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_SCRI => {
                let script = read_chunk_word(e, file);
                let scriptable = object.wrapping_add(SCRIPTABLE_OFFSET);
                typed_call!(
                    crate::ai::FAMILY,
                    0x006e_cd40,
                    crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                        e,
                        crate::word_as(scriptable),
                        crate::word_as(script)
                    )
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_cd90,
                    crate::forms::inventory_updates::tes_scriptable_form_init_item(
                        e,
                        crate::word_as(scriptable),
                        crate::word_as(this)
                    )
                );
            }
            CHUNK_DEST | CHUNK_DSTD => {
                {
                    let arg0 = component(DESTRUCTIBLE_OFFSET);
                    let arg1 = file;
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_81e0, crate::forms::impact_records::bgs_destructible_object_form_load_chunk(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
                };
            }
            CHUNK_RNAM => {
                let id = read_chunk_word(e, file);
                e.mem.set_u32(object.wrapping_add(ITEM_LIST_OFFSET), id);
            }
            CHUNK_CNAM => {
                let id = read_chunk_word(e, file);
                e.mem.set_u32(object.wrapping_add(CREATED_ITEM_OFFSET), id);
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

/// Saves the form id of the form at `this + offset` (when set) as a `chunk` word.
fn save_form_id(e: &mut Engine, this: Ptr, offset: u32, chunk: u32) {
    let form = e.mem.u32(this.addr() + offset);
    if form != 0 {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        typed_call!(FAMILY, 0x0048_5910, tesform::add_chunk_word(e, chunk, id));
    }
}

// Typed from 004f9a90
/// `BGSConstructibleObject::Save`: starts the form record, saves the full name (+0x30), the
/// model (+0x3C: `MODL`, `MODT`, `MODS`), the icon texture (+0x5C, `ICON`), the message icon
/// (+0x8C, `MICO`), the script (+0x68), the destruction data (+0x84) and the form data, then
/// the item list (`RNAM`) and created item (`CNAM`) form ids when set, and closes the record.
pub fn save(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, object));
    typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(object + FULL_NAME_OFFSET))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a520,
        crate::forms::file_records::tes_model_texture_swap_save(
            e,
            crate::word_as(object + MODEL_OFFSET),
            crate::word_as(CHUNK_MODL),
            crate::word_as(CHUNK_MODT),
            crate::word_as(CHUNK_MODS)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_e370,
        crate::forms::methods::tes_texture_save(
            e,
            crate::word_as(object + TEXTURE_OFFSET),
            crate::word_as(CHUNK_ICON)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_a240,
        crate::forms::methods::bgs_message_icon_save(
            e,
            crate::word_as(object + MESSAGE_ICON_OFFSET),
            crate::word_as(CHUNK_MICO)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cca0,
        crate::forms::record_loaders::save_script(e, crate::word_as(object + SCRIPTABLE_OFFSET))
    );
    {
        let arg0 = object + DESTRUCTIBLE_OFFSET;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_7f20, crate::forms::impact_records::bgs_destructible_object_form_save(e, crate::word_as(arg0)); registers arg0)
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5e00,
        crate::forms::tesform::save_data(e, crate::word_as(this))
    );
    save_form_id(e, this, ITEM_LIST_OFFSET, CHUNK_RNAM);
    save_form_id(e, this, CREATED_ITEM_OFFSET, CHUNK_CNAM);
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, object));
}
