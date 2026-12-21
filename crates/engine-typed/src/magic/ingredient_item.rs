//! `IngredientItem` (Xbox PDB unit `fallout shared/magic/ingredientitem`, translated in
//! `ingredientitem.rs`): its `InitItem`, its save of its components and the save of its 8-byte
//! data as a chunk.
//!
//! An `IngredientItem` is `MagicItemObject` (the form at +0, the `MagicItem` subobject at +0x30)
//! plus its components; the save functions are `MagicItem` virtual functions and get the
//! subobject as `this`.
//!
//! **Native.** The form's `SaveData` and `__AddChunkData` are typed calls of the forms family;
//! the components' functions, `MagicItemObject::InitItem`, the byte-order helpers and the chunk
//! tag's virtual slot stay by address. No floats.

use crate::forms;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// Where the `MagicItem` subobject sits in the object.
const MAGIC_ITEM: u32 = 0x30;
/// The components' saves (thiscall on the component): `TESModelTextureSwap::Save` (three tags,
/// `RET 0xc`), `TESTexture::Save` (a tag), `TESScriptableForm::Save`,
/// `BGSDestructibleObjectForm::Save`, `BGSEquipType::Save`.
/// The chunk tags `MODL`, `MODT`, `MODS` and `ICON`.
const TAG_MODL: u32 = 0x4c44_4f4d;
const TAG_MODT: u32 = 0x5444_4f4d;
const TAG_MODS: u32 = 0x5344_4f4d;
const TAG_ICON: u32 = 0x4e4f_4349;
/// The `MagicItem` slot of the chunk tag (`GetChunkID`).
const SLOT_CHUNK_ID: u32 = 0x24;
/// The data in the subobject (object + 0x9c) and its size.
const DATA_IN_MAGIC_ITEM: u32 = 0x6c;
const DATA_SIZE: u32 = 8;

// Typed from 00409c70
/// `IngredientItem::SaveMagicItemComponents` (the `MagicItem` slot 0x38, `this` the subobject):
/// the model texture swap (+0x1c, tags `MODL`, `MODT`, `MODS`), the icon (+0x3c, `ICON`), the
/// script (+0x48), the destructible data (+0x64), the equip type (+0x5c), then the form's
/// `SaveData` on the object.
pub fn save_components(e: &mut Engine, this: u32) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a520,
        crate::forms::file_records::tes_model_texture_swap_save(
            e,
            crate::word_as(this.wrapping_add(0x1c)),
            crate::word_as(TAG_MODL),
            crate::word_as(TAG_MODT),
            crate::word_as(TAG_MODS)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_e370,
        crate::forms::methods::tes_texture_save(
            e,
            crate::word_as(this.wrapping_add(0x3c)),
            crate::word_as(TAG_ICON)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cca0,
        crate::forms::record_loaders::save_script(e, crate::word_as(this.wrapping_add(0x48)))
    );
    {
        let arg0 = this.wrapping_add(0x64);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_7f20, crate::forms::impact_records::bgs_destructible_object_form_save(e, crate::word_as(arg0)); registers arg0)
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0047_9350,
        crate::forms::bgs_equip_type::save(e, crate::word_as(this.wrapping_add(0x5c)))
    );
    typed_call!(
        forms::FAMILY,
        0x0048_5e00,
        forms::tesform::save_data(e, this.wrapping_sub(MAGIC_ITEM))
    );
}

// Typed from 00409ce0
/// The `MagicItem` slot 0x3c (`SaveMagicItemData`, `this` the subobject): the 8 bytes at +0x6c as
/// a chunk tagged with the subobject's slot 0x24; when saved data is byte-swapped (`00401500`,
/// asked before and after) the first word is swapped (`00503210`) before the write and back after.
pub fn save_data(e: &mut Engine, this: u32) {
    let data = this.wrapping_add(DATA_IN_MAGIC_ITEM);
    if (typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_3210,
            crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(data))
        );
    }
    let tag = e.vcall(this, SLOT_CHUNK_ID, &[]).u32();
    typed_call!(
        forms::FAMILY,
        0x0048_5990,
        forms::tesform::add_chunk_data(e, tag, data, DATA_SIZE)
    );
    if (typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_3210,
            crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(data))
        );
    }
}

// Typed from 00409d40
/// `IngredientItem::InitItem` (Xbox PDB): nothing when the form's flag 8 is set (`004013e0`);
/// otherwise the script's (+0x78), the destructible data's (+0x94) and the model texture swap's
/// (+0x4c) `InitItem`, each given the form, then `MagicItemObject::InitItem`.
pub fn init_item(e: &mut Engine, this: u32) {
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, engine_core::Ptr::new(this))
    ) {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cd90,
        crate::forms::inventory_updates::tes_scriptable_form_init_item(
            e,
            crate::word_as(this.wrapping_add(0x78)),
            crate::word_as(this)
        )
    );
    {
        let arg0 = this.wrapping_add(0x94);
        let arg1 = this;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_8be0, crate::forms::impact_records::bgs_destructible_object_form_init_item(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_aa80,
        crate::forms::texture_swaps::resolve(
            e,
            crate::word_as(this.wrapping_add(0x4c)),
            crate::word_as(this)
        )
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_c9d0,
        crate::magic::methods::magic_item_object_init_item(e, crate::word_as(this))
    );
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_9c70, save_components(u32)),
        entry!(0x0040_9ce0, save_data(u32)),
        entry!(0x0040_9d40, init_item(u32)),
    ]
}
