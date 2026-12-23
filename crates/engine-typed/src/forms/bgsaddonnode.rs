//! The addon node unit of `fallout shared` (batch forms-002): `BGSAddonNode`'s `InitItem`, its
//! record reader and its save, each as the exe does it.
//!
//! `BGSAddonNode` is 0x60 bytes on the PC: the index at +0x50, the sound at +0x54 (a form id
//! until `InitItem`), the four `ADDON_DATA` bytes at +0x58 and the master particle system index at
//! +0x5C; the `TESModelTextureSwap` base is at +0x30.
//!
//! **Native.** The field reads and writes are done in place, and the calls this batch holds are
//! `typed_call!`s. The addresses outside it stay calls by address, exactly as the translation
//! makes them: the form flag test and setter (`004013e0`, `00484ab0`), the model functions
//! (`0048aa80`, `004892d0`, `0048a7b0`, `0048a520`), `TESForm::LoadForm`, the file's chunk
//! readers, the form lookup and cast (`004839c0`, `00ec43fb`), the warning printer and the form's
//! record writer.
//!
//! Threads: [`Threads::Both`](engine_core::typed::Threads): the loading threads run these too;
//! no float is computed here.

use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `__RTDynamicCast` (`00ec43fb`, cdecl, five words).
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// RTTI type descriptor `.?AVTESForm@@`, the cast's source type.
const TYPE_TES_FORM: u32 = 0x0118_3028;
/// RTTI type descriptor `.?AVTESSound@@`, the cast's target type.
const TYPE_SOUND: u32 = 0x0118_32fc;
/// The warning printer (`005b5e40`, cdecl, variable arguments).
const WARNING: u32 = 0x005b_5e40;
/// `"MASTERFILE: Unable to find sound (%08X) on addon node '%s'."`.
const MISSING_SOUND_FORMAT: u32 = 0x0102_4394;
/// `BGSAddonNode::iMasterParticleSystemCount` (Xbox PDB): the next master particle system index
/// the record reader hands out.
const MASTER_PARTICLE_SYSTEM_COUNT: u32 = 0x011c_8054;

/// The chunk types the record reader handles (four characters, little-endian).
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_MODL: u32 = 0x4c44_4f4d;
const CHUNK_MODT: u32 = 0x5444_4f4d;
const CHUNK_MODS: u32 = 0x5344_4f4d;
const CHUNK_MODD: u32 = 0x4444_4f4d;
const CHUNK_MOSD: u32 = 0x4453_4f4d;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_DNAM: u32 = 0x4d41_4e44;
const CHUNK_SNAM: u32 = 0x4d41_4e53;

/// The `TESModelTextureSwap` base inside the node (Xbox PDB +0x40, PC +0x30).
const MODEL_TEXTURE_SWAP: u32 = 0x30;
/// `iIndex` (+0x50), `pSound` (+0x54), `Data` (+0x58) and `iMasterParticleSystemIndex` (+0x5C).
const INDEX: u32 = 0x50;
const SOUND: u32 = 0x54;
const DATA: u32 = 0x58;
const MASTER_INDEX: u32 = 0x5c;

/// The size of the `ADDON_DATA` bytes saved in the `DNAM` chunk.
const ADDON_DATA_SIZE: u32 = 4;

// Typed from 004f8c90
pub fn bgs_addon_node_init_item(e: &mut Engine, this: Ptr) {
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_aa80,
        crate::forms::texture_swaps::resolve(
            e,
            crate::word_as(this.addr() + MODEL_TEXTURE_SWAP),
            crate::word_as(this)
        )
    );
    let sound = e.mem.u32(this.addr() + SOUND);
    if sound != 0 {
        let id = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), sound);
            let file = typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(
                    e,
                    crate::word_as(this),
                    crate::word_as(0xffff_ffffu32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(slot),
                    crate::word_as(file)
                )
            );
            e.mem.u32(slot.addr())
        });
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let cast = e
            .call(
                DYNAMIC_CAST,
                &args![form, 0u32, TYPE_TES_FORM, TYPE_SOUND, 0u32],
            )
            .u32();
        e.mem.set_u32(this.addr() + SOUND, cast);
        if e.mem.u32(this.addr() + SOUND) == 0 {
            let name = e.vcall(this.addr(), 0x130, &args![]).u32();
            e.call(WARNING, &args![MISSING_SOUND_FORMAT, id, name]);
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), true)
    );
}

// Typed from 004f8d50
/// The node's record reader (`RET 4`: the `TESFile`): false unless the record's form type byte is
/// `'X'`; otherwise `TESForm::LoadForm` (`00485110`) and each chunk in turn: `EDID` (vtable +0x134
/// with the text), `OBND` (vtable +0xE0 with the file), `MODL`/`MODT`/`MODD`/`MOSD`
/// (`TESModel::LoadModelChunk`, `004892d0`), `MODS` (the texture swaps, `0048a7b0`), `DATA`
/// (`iIndex`), `SNAM` (the sound's form id) and `DNAM` (`Data`, word-swapped by `00512810` when
/// the file asks; then, if `00448bf0` answers true, the next master particle system index).
/// Returns true.
///
/// The `/GS` stack cookie check (`00ec408c`) is not translated.
pub fn fn_004f8d50(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let form_type = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    ))
    .u8();
    if form_type != 0x58 {
        return false;
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5110,
        crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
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
            CHUNK_MODL | CHUNK_MODT | CHUNK_MODD | CHUNK_MOSD => {
                let model = if this.is_null() {
                    0
                } else {
                    this.addr() + MODEL_TEXTURE_SWAP
                };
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
            CHUNK_EDID => {
                let size = typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                );
                // `__alloca_probe_16` (`00ec5ec0`): the buffer on the stack.
                e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(text), crate::word_as(0x200u32)); registers file, text, 0x200u32);
                    e.vcall(this.addr(), 0x134, &args![text]);
                });
            }
            CHUNK_DATA => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_27f0,
                    crate::forms::operations::tes_file_get_chunk_data(
                        e,
                        crate::word_as(file),
                        crate::word_as(this.addr() + INDEX)
                    )
                );
            }
            CHUNK_OBND => {
                e.vcall(this.addr(), 0xe0, &args![file]);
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
                // `__alloca_probe_16` (`00ec5ec0`): the buffer on the stack.
                e.with_stack((size.wrapping_add(15) & !15).max(16), |e, data| {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(data), crate::word_as(size)); registers file, data, size);
                    let word = typed_call!(
                        crate::magic::FAMILY,
                        0x0040_3570,
                        crate::magic::alchemy_item::form_version(e, crate::word_as(file))
                    );
                    engine_core::typed_call!(crate::forms::FAMILY,0x0048_a7b0,crate::forms::texture_swaps::unpack(e,crate::word_as(this.addr() + MODEL_TEXTURE_SWAP),crate::word_as(data),crate::word_as(size),crate::word_as(u32::from(word))));
                });
            }
            CHUNK_DNAM => {
                engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(this.addr() + DATA), crate::word_as(4u32)); registers file, this.addr() + DATA, 4u32);
                if (typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1680,
                    crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                        e,
                        crate::word_as(file)
                    )
                ) != 0)
                {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0051_2810,
                        crate::dispatch::forward::tesobjectarma_forward_swap_word16(
                            e,
                            crate::word_as(this.addr() + DATA)
                        )
                    );
                }
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_8bf0,
                    crate::cell_refs::loader_members::addon_flag_0(e, crate::word_as(this))
                ) {
                    let index = e.global::<u32>(MASTER_PARTICLE_SYSTEM_COUNT);
                    e.mem.set_u32(this.addr() + MASTER_INDEX, index);
                    let count = e.global::<u32>(MASTER_PARTICLE_SYSTEM_COUNT);
                    e.set_global(MASTER_PARTICLE_SYSTEM_COUNT, count.wrapping_add(1));
                }
            }
            CHUNK_SNAM => {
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
                e.mem.set_u32(this.addr() + SOUND, id);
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

// Typed from 004f8fe0
pub fn bgs_addon_node_save(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a520,
        crate::forms::file_records::tes_model_texture_swap_save(
            e,
            crate::word_as(this.addr() + MODEL_TEXTURE_SWAP),
            crate::word_as(CHUNK_MODL),
            crate::word_as(CHUNK_MODT),
            crate::word_as(CHUNK_MODS)
        )
    );
    let index = e.mem.u32(this.addr() + INDEX);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(e, crate::word_as(CHUNK_DATA), crate::word_as(index))
    );
    let sound = e.mem.u32(this.addr() + SOUND);
    if sound != 0 {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(
                e,
                crate::word_as(CHUNK_SNAM),
                crate::word_as(id)
            )
        );
    }
    let data = this.addr() + DATA;
    if typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0051_2810,
            crate::dispatch::forward::tesobjectarma_forward_swap_word16(e, crate::word_as(data))
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5990,
        crate::forms::tesform::add_chunk_data(
            e,
            crate::word_as(CHUNK_DNAM),
            crate::word_as(data),
            crate::word_as(ADDON_DATA_SIZE)
        )
    );
    if typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0051_2810,
            crate::dispatch::forward::tesobjectarma_forward_swap_word16(e, crate::word_as(data))
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004f_8c90, bgs_addon_node_init_item(Ptr)),
        entry!(0x004f_8d50, fn_004f8d50(Ptr, Ptr) -> bool),
        entry!(0x004f_8fe0, bgs_addon_node_save(Ptr)),
    ]
}
