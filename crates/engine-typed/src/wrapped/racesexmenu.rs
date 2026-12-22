use engine_core::prelude::*;
use engine_core::x87::{x87_quiet, x87_step};

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `RaceSexMenu` (Xbox PDB) on PC: a `Menu` (0x28 bytes) followed by the
    /// fields this unit uses, at their PC offsets. The object is 0x1A4
    /// bytes. The PDB names are used where the PC code agrees; see the
    /// notes in the module documentation.
    pub struct RaceSexMenu: 0x1a4 {
        /// `Menu::pMenu` (Xbox PDB): the menu tile.
        0x04 pMenu: u32,
        /// `pOptionListsA` (Xbox PDB): 20 `MenuOptionList *`, the first one.
        0x28 pOptionListsA: u32,
        /// `pTiles` (Xbox PDB): six tile pointers, the first one.
        0x78 pTiles: u32,
        /// `strProjectorFile` (Xbox PDB): a `BSStringT`.
        0x90 strProjectorFile: u32,
        /// `strConfirmationMsg` (Xbox PDB): a `BSStringT`.
        0x98 strConfirmationMsg: u32,
        /// `ptZoomBound` (Xbox PDB): two `NiPoint3`, the first.
        0xA0 ptZoomBound: f32,
        /// `fDragStartX` (Xbox PDB): the pointer position a drag started at.
        0xB8 fDragStartX: f32,
        /// `iDragStartSliderVal` (Xbox PDB).
        0xBC iDragStartSliderVal: i32,
        /// `pSliderElem` (Xbox PDB): the dragged tile.
        0xC0 pSliderElem: u32,
        /// `pSliderOpt` (Xbox PDB): the dragged option.
        0xC4 pSliderOpt: u32,
        /// The zoom target the wheel sets (the PDB's `fZoomVelocity` slot).
        0xC8 fZoomTarget: f32,
        /// The zoom velocity (the PDB's `fZoomPct` slot).
        0xCC fZoomVelocity: f32,
        /// The current zoom, 0 to 1 (a PC-only float in front of
        /// `spPlayerNode`).
        0xD0 fZoomPct: f32,
        /// `spPlayerNode` (Xbox PDB): `NiPointer<NiAVObject>`.
        0xD4 spPlayerNode: u32,
        /// `pPlayerBase` (Xbox PDB): the player's `TESNPC`.
        0xD8 pPlayerBase: u32,
        /// `uiFlags` (Xbox PDB).
        0xEC uiFlags: u32,
        /// `eLastList` (Xbox PDB).
        0x120 eLastList: i32,
    }
}

layout! {
    /// `BGSHeadPart` (form type 9, 0x50 bytes: `CreateFormOfType`, `00465110`, allocates 0x50),
    /// the fields the facial hair row reads. Its load (`005e7530`) reads `MODL` into the model at
    /// +0x24, whose path is a `BSStringT` at the model's +4 (the text pointer here), `DATA` into
    /// the flags at +0x44 (`005e7a60` tests bit 0, playable), and each `HNAM` into the extra-part
    /// list at +0x48 (`005e7790`, `00624700`), a `BSSimpleList` whose first node is inline:
    /// `+0` the part, `+4` the next node. `BGSHeadPart::InitItem` (`005e77b0`) turns the ids into
    /// the parts.
    pub struct HeadPart: 0x50 {
        /// The model path's text (`TESModel::cModel`, Xbox PDB, at +0x24 + 4).
        0x28 modelPath: u32,
        /// The extra-part list's first part (0 for an empty list).
        0x48 extraPart: u32,
        /// The extra-part list's next node.
        0x4C extraPartNext: u32,
    }
}

layout! {
    /// `TESRace` (form type 12, 0x524 bytes: `00465110` allocates 0x524), the two head models:
    /// head part 0 of each sex (`00613970`: `+0xb0 + 0xc0 * sex + 0x18 * part`, a `TESModel`,
    /// loaded from `INDX` 0 under `MNAM`/`FNAM` and `NAM0` by the race's load, `00610cd0`), the
    /// text of each model's path (`+4`).
    pub struct RaceHeads: 0x524 {
        /// The male head model's path text.
        0xB4 maleHeadPath: u32,
        /// The female head model's path text.
        0x174 femaleHeadPath: u32,
    }
}
/// `__ehvec_ctor`: (array, size, count, constructor, destructor).
const EH_VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
/// constructor of one face coordinate matrix (0x20 bytes).
const FACE_COORD_CONSTRUCT: u32 = 0x0044_9610;
/// destructor of one face coordinate matrix.
const FACE_COORD_DESTRUCT: u32 = 0x0044_9680;
/// shows a message box, cdecl, 11 words.
const SHOW_MESSAGE_BOX: u32 = 0x0070_3e80;
/// constructs an 8-byte `BSStringT<char>`.
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
/// destroys a `BSStringT<char>`.
const STRING_DESTROY: u32 = 0x0040_37d0;
/// `sprintf` into a `BSStringT`, cdecl (string, format, arguments...).
const STRING_FORMAT: u32 = 0x0040_6f60;
/// `RaceSexMenu::Randomize` (engine map).
const RANDOMIZE: u32 = 0x007b_51f0;
/// `RaceSexMenu::pMe` (Xbox PDB static): the menu singleton.
const RACE_SEX_MENU_ME: u32 = 0x011d_a634;
/// the player character pointer.
const PLAYER: u32 = 0x011d_ea3c;
/// a pointer to the object owning the form lists the option lists are filled from.
const MARKER_OWNER: u32 = 0x011c_3f2c;
/// a static `BSStringT`, see `CAPTION_A`.
const CAPTION_C: u32 = 0x011d_a6f4;
/// a caption setting of the confirmation popup.
const SETTING_POPUP_A: u32 = 0x011d_34f8;
/// a caption setting of the confirmation popup.
const SETTING_POPUP_B: u32 = 0x011d_3684;
/// the text setting of the randomize confirmation.
const SETTING_RANDOMIZE_TEXT: u32 = 0x011d_3288;
/// the text setting of the option with id 0x15.
const SETTING_ENTRY_15: u32 = 0x011d_37ec;
/// the text setting of the option with id 0x16.
const SETTING_ENTRY_16: u32 = 0x011d_2d3c;
/// the text setting of the option with id 0x19.
const SETTING_ENTRY_19: u32 = 0x011d_3d48;
/// the text setting of the slider with id 0x18.
const SETTING_SLIDER_18: u32 = 0x011d_3ff4;
/// the text setting of the slider with id 0x1a.
const SETTING_SLIDER_1A: u32 = 0x011d_4084;
/// the text setting of the slider with id 0x1d.
const SETTING_SLIDER_1D: u32 = 0x011d_3ff4;
/// the text setting of the slider with id 0x1e.
const SETTING_SLIDER_1E: u32 = 0x011d_2a84;
/// the text setting of the slider with id 0x1f.
const SETTING_SLIDER_1F: u32 = 0x011d_25a4;
/// the text setting of the slider with id 0x20.
const SETTING_SLIDER_20: u32 = 0x011d_2d48;
/// the float setting for the starting zoom (`fStartingZoom`, Xbox PDB static).
const SETTING_STARTING_ZOOM: u32 = 0x011d_a6cc;
/// a text setting.
const SETTING_2058: u32 = 0x011d_2058;
/// a text setting.
const SETTING_2250: u32 = 0x011d_2250;
/// a text setting.
const SETTING_22D4: u32 = 0x011d_22d4;
/// a text setting.
const SETTING_23A0: u32 = 0x011d_23a0;
/// a text setting.
const SETTING_26D0: u32 = 0x011d_26d0;
/// a text setting.
const SETTING_31C8: u32 = 0x011d_31c8;
/// a text setting.
const SETTING_3528: u32 = 0x011d_3528;
/// a text setting.
const SETTING_36E4: u32 = 0x011d_36e4;
/// a text setting.
const SETTING_4108: u32 = 0x011d_4108;
/// a text setting.
const SETTING_43D8: u32 = 0x011d_43d8;
/// a text setting.
const SETTING_454C: u32 = 0x011d_454c;
/// a text setting.
const SETTING_4A74: u32 = 0x011d_4a74;
/// a double the menu tile's stacking type is compared with.
const KIND_ONE_DOUBLE: u32 = 0x0107_04f0;
/// a double the menu tile's stacking type is compared with.
const KIND_TWO_DOUBLE: u32 = 0x0107_04e8;
/// a float: the step of the sliders.
const SLIDER_STEP_QUARTER: u32 = 0x0101_622c;
/// a float: the step of the colour sliders.
const SLIDER_STEP_EIGHTH: u32 = 0x0105_559c;
/// the string `<`.
const GLYPH_LESS: u32 = 0x0106_3ab4;
/// the string `>`.
const GLYPH_GREATER: u32 = 0x0106_92d0;
/// `%s %s?`.
const CONFIRMATION_FORMAT: u32 = 0x0107_4e34;
/// `Terminals\BarberInterface01.NIF`.
const PROJECTOR_BARBER: u32 = 0x0107_5aac;
/// `Terminals\PlasticSurgeryInterface01.NIF`.
const PROJECTOR_SURGERY: u32 = 0x0107_5a74;
/// `Terminals\NV_reflectron_UI.NIF`.
const PROJECTOR_REFLECTRON: u32 = 0x0107_5a4c;
/// a one-character string (a space).
const SPACE_STRING: u32 = 0x0102_0770;
/// `RaceSexMenu::Close`, run when the popup is confirmed.
const CLOSE_CALLBACK: u32 = 0x007a_da40;
/// the RTTI type descriptor of `TESBoundObject`.
const TYPE_BOUND_OBJECT: u32 = 0x0118_3108;
/// the RTTI type descriptor of `TESNPC`.
const TYPE_NPC: u32 = 0x0118_3a1c;
/// trait id.
const TRAIT_STACKING_TYPE: u32 = 0x0000_0fa7;
/// trait id.
const TRAIT_DEPTH: u32 = 0x0000_0fad;
/// trait id (string).
const TRAIT_STRING: u32 = 0x0000_0fc4;
/// trait id.
const TRAIT_VISIBLE: u32 = 0x0000_0fa3;
/// a double (5.55f widened, in the exe): the scale of the preset slider value.
const SHAPE_SCALE_DOUBLE: u32 = 0x0107_5ba0;
/// a double (9.45f widened, in the exe): the offset of the preset slider value.
const SHAPE_OFFSET_DOUBLE: u32 = 0x0107_5b98;
/// a double (15.0 in the exe): the lower bound of the two face values.
const LOWER_BOUND_DOUBLE: u32 = 0x0101_5a38;
/// a double (65.0 in the exe): the upper bound of the two face values.
const UPPER_BOUND_DOUBLE: u32 = 0x0107_5b90;
/// a float (15.0 in the exe): the lower bound stored.
const LOWER_BOUND: u32 = 0x0101_e580;
/// a float (65.0 in the exe): the upper bound stored.
const UPPER_BOUND: u32 = 0x0102_243c;
/// The settings whose text captions the four numbered lists in
/// `_Create` (the first four).
const NUMBERED_SETTINGS: [u32; 4] = [0x011d_1f38, 0x011d_20dc, 0x011d_2058, 0x011d_43d8];
/// `"1. %s"`, `"2. %s"`, `"3. %s"` and `"4. %s"`.
const NUMBERED_FORMATS: [u32; 4] = [0x0107_5ae4, 0x0107_5adc, 0x0107_5ad4, 0x0107_5acc];
/// The settings whose text captions the lists 4 to 19.
const LIST_CAPTION_SETTINGS: [u32; 16] = [
    0x011d_36e4,
    0x011d_22d4,
    0x011d_4a74,
    0x011d_23a0,
    0x011d_31c8,
    0x011d_26d0,
    0x011d_3eb0,
    0x011d_4480,
    0x011d_4318,
    0x011d_3084,
    0x011d_4d20,
    0x011d_4180,
    0x011d_3078,
    0x011d_50e0,
    0x011d_3618,
    0x011d_2250,
];

/// The float at `address`, copied through the x87 stack.
fn x87_copy_f32(e: &Engine, address: u32) -> f32 {
    x87_quiet(f32::from_bits(e.global::<u32>(address)))
}

/// The word at `+4` of `object` (`00726070`: the id of an option, the next
/// node of a list node).
fn word_at_four(e: &mut Engine, object: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, object))
}

/// `pOptionListsA[index]` of the menu at `base` (the index comes from the
/// game, so the address arithmetic wraps).
fn option_list(e: &Engine, base: u32, index: u32) -> u32 {
    e.mem
        .u32(base.wrapping_add(0x28).wrapping_add(index.wrapping_mul(4)))
}

/// Adds the list at `sub_slot` as a sub list of the list at `list_slot`
/// (offsets in the menu), captioned by the text of `setting`.
fn add_sub_list(e: &mut Engine, base: u32, list_slot: u32, setting: u32, sub_slot: u32) {
    let sub_list = e.mem.u32(base + sub_slot);
    let text = typed_call!(
        crate::dispatch::FAMILY,
        0x004c_69f0,
        crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
            e,
            crate::word_as(setting)
        )
    )
    .into_ret()
    .u32();
    let list = e.mem.u32(base + list_slot);
    typed_call!(
        crate::interface::FAMILY,
        0x007b_3bb0,
        crate::interface::option_list::add_submenu(
            e,
            crate::word_as(list),
            crate::word_as(text),
            crate::word_as(sub_list)
        )
    );
}

/// Sets the six floats of the zoom bounds (`+0xA0` to `+0xB4`) from the
/// float constants at `addresses`, copying each through the x87 stack.
fn set_zoom_bounds(e: &mut Engine, base: u32, addresses: [u32; 6]) {
    for (index, address) in addresses.iter().enumerate() {
        let value = x87_copy_f32(e, *address);
        e.mem
            .set_f32(base + 0xa0 + 4 * crate::crt::small(index), value);
    }
}

// Typed from 007acb60
/// `RaceSexMenu::_Create`: fills the menu for a new character, the barber or the surgeon.
pub fn race_sex_menu_create_contents(e: &mut Engine, this: Ptr<RaceSexMenu>, mode: i32) {
    let base = this.addr();
    let tile = e.mem.u32(base + 4);
    let kind = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(
            e,
            crate::word_as(tile),
            crate::word_as(TRAIT_STACKING_TYPE)
        )
    )
    .into_ret()
    .f64();
    let kind_matches = kind == e.global::<f64>(KIND_ONE_DOUBLE) || {
        let tile = e.mem.u32(base + 4);
        let again = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(tile),
                crate::word_as(TRAIT_STACKING_TYPE)
            )
        )
        .into_ret()
        .f64();
        again == e.global::<f64>(KIND_TWO_DOUBLE)
    };
    if kind_matches {
        let depth = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        )
        .into_ret()
        .f32();
        let tile = e.mem.u32(base + 4);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(tile),
                crate::word_as(TRAIT_DEPTH),
                crate::word_as(depth),
                crate::word_as(1u32)
            )
        );
    }
    let class = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007a_c9c0,
        crate::interface::fields::get_class_return_constant(e)
    );
    let interface = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::interface::FAMILY,
        0x0071_8630,
        crate::interface::menu_navigation::tutorial_manager_show_message(
            e,
            crate::word_as(interface + 0x4d4),
            crate::word_as(0xfu32),
            crate::word_as(class),
            crate::word_as(0x200u32)
        )
    );
    for (trait_id, glyph) in [(0x1005u32, GLYPH_LESS), (0x1006, GLYPH_GREATER)] {
        let tile = word_at_four(e, base);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(trait_id),
                crate::word_as(glyph),
                crate::word_as(1u32)
            )
        );
    }
    let player: u32 = e.global(PLAYER);
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player));
    let player_base = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            crate::word_as(0u32),
            crate::word_as(TYPE_BOUND_OBJECT),
            crate::word_as(TYPE_NPC),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    e.mem.set_u32(base + 0xd8, player_base);
    let back = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, CAPTION_C));
    let title_tile = e.mem.u32(base + 0x88);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(title_tile),
            crate::word_as(TRAIT_STRING),
            crate::word_as(back),
            crate::word_as(1u32)
        )
    );

    e.with_stack(0xbc, |e, frame| {
        let numbered = frame.addr() + 0x40;
        e.call(
            EH_VECTOR_CONSTRUCTOR_ITERATOR,
            &args![numbered, 8u32, 4u32, STRING_CONSTRUCT, STRING_DESTROY],
        );
        if (2..=3).contains(&mode) {
            for (index, setting) in NUMBERED_SETTINGS.iter().enumerate() {
                let text = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(e, crate::word_as(*setting))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37f0,
                    crate::magic::effect_processing::bs_string_set(
                        e,
                        crate::word_as(numbered + 8 * crate::crt::small(index)),
                        crate::word_as(text),
                        crate::word_as(0u32)
                    )
                );
            }
        } else {
            for (index, setting) in NUMBERED_SETTINGS.iter().enumerate() {
                let text = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(e, crate::word_as(*setting))
                )
                .into_ret()
                .u32();
                e.call(
                    STRING_FORMAT,
                    &args![
                        numbered + 8 * crate::crt::small(index),
                        NUMBERED_FORMATS[index],
                        text
                    ],
                );
            }
        }
        // The captions of the 20 lists: the four numbered strings, then the
        // values of 16 settings.
        let mut captions = [0u32; 0x14];
        for (index, caption) in captions.iter_mut().take(4).enumerate() {
            *caption = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, numbered + 8 * crate::crt::small(index))
            );
        }
        for (index, setting) in LIST_CAPTION_SETTINGS.iter().enumerate() {
            captions[4 + index] = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(*setting))
            )
            .into_ret()
            .u32();
        }
        for index in 0..0x14u32 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(0x24u32))
            )
            .into_ret()
            .u32();
            let list = if block != 0 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x007b_39e0,
                    crate::interface::methods::menu_option_list_menu_option_list(
                        e,
                        crate::word_as(Ptr::<()>::new(block)),
                        crate::word_as(index),
                        crate::word_as(captions[index as usize])
                    )
                )
                .into_ret()
                .ptr::<()>()
                .addr()
            } else {
                0
            };
            e.mem.set_u32(base + 0x28 + 4 * index, list);
        }
        for (slot, callback) in [
            (0x28u32, 0x007a_d940u32),
            (0x2c, 0x007a_d7f0),
            (0x3c, 0x007a_d860),
            (0x48, 0x007a_d8d0),
            (0x44, 0x007a_d9c0),
        ] {
            let list = e.mem.u32(base + slot);
            typed_call!(
                crate::forms::FAMILY,
                0x0050_f9a0,
                crate::forms::object::set_previous(
                    e,
                    crate::word_as(list),
                    crate::word_as(callback)
                )
            );
        }
        // Two entries of the first list (ids 0x15 and 0x16).
        for (setting, id) in [(SETTING_ENTRY_15, 0x15u32), (SETTING_ENTRY_16, 0x16)] {
            let text = typed_call!(
                crate::dispatch::FAMILY,
                0x004c_69f0,
                crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                    e,
                    crate::word_as(setting)
                )
            )
            .into_ret()
            .u32();
            let list = e.mem.u32(base + 0x28);
            typed_call!(
                crate::interface::FAMILY,
                0x007b_3b80,
                crate::interface::operations::racesexmenu_query_list_item_template(
                    e,
                    crate::word_as(list),
                    crate::word_as(text),
                    crate::word_as(id)
                )
            );
        }

        // Entries for the marker list (id 0x17, list at +0x2c): every node of
        // the first form list whose item passes the check at `0059f610`.
        let owner: u32 = e.global(MARKER_OWNER);
        let mut node = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_a950,
            crate::cell_refs::fields::sky_member_address_at_60(e, crate::word_as(owner))
        )
        .into_ret()
        .u32();
        while node != 0 {
            let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(item_slot) == 0 {
                break;
            }
            let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let item = e.mem.u32(item_slot);
            if typed_call!(
                crate::scripts::FAMILY,
                0x0059_f610,
                crate::scripts::conditions::fn_0059f610(e, crate::word_as(item))
            )
            .into_ret()
            .u8()
                != 0
            {
                let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let item = e.mem.u32(item_slot);
                let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let named = e.mem.u32(item_slot);
                let name = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(
                        e,
                        crate::word_as(named + 0x18)
                    )
                )
                .into_ret()
                .u32();
                let list = e.mem.u32(base + 0x2c);
                let option = typed_call!(
                    crate::interface::FAMILY,
                    0x007b_3b80,
                    crate::interface::operations::racesexmenu_query_list_item_template(
                        e,
                        crate::word_as(list),
                        crate::word_as(name),
                        crate::word_as(0x17u32)
                    )
                )
                .addr();
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_3550,
                    crate::cell_refs::extra_list::set_next(
                        e,
                        crate::word_as(option),
                        crate::word_as(item)
                    )
                );
            }
            node = word_at_four(e, node);
        }

        let step = x87_copy_f32(e, SLIDER_STEP_QUARTER);
        let value = typed_call!(
            crate::dispatch::FAMILY,
            0x004c_69f0,
            crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                e,
                crate::word_as(SETTING_SLIDER_18)
            )
        )
        .into_ret()
        .u32();
        let list = e.mem.u32(base + 0x30);
        typed_call!(
            crate::interface::FAMILY,
            0x007b_3ca0,
            crate::interface::control::menu_option_list_add_slider_option(
                e,
                crate::word_as(list),
                crate::word_as(value),
                crate::word_as(0x18u32),
                crate::word_as(1u32),
                crate::word_as(0x14u32),
                crate::word_as(0x8000_0001u32),
                crate::word_as(step)
            )
        );
        add_sub_list(e, base, 0x30, SETTING_36E4, 0x38);
        let text = typed_call!(
            crate::dispatch::FAMILY,
            0x004c_69f0,
            crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                e,
                crate::word_as(SETTING_ENTRY_19)
            )
        )
        .into_ret()
        .u32();
        let list = e.mem.u32(base + 0x30);
        typed_call!(
            crate::interface::FAMILY,
            0x007b_3b80,
            crate::interface::operations::racesexmenu_query_list_item_template(
                e,
                crate::word_as(list),
                crate::word_as(text),
                crate::word_as(0x19u32)
            )
        );
        let step = x87_copy_f32(e, SLIDER_STEP_QUARTER);
        let value = typed_call!(
            crate::dispatch::FAMILY,
            0x004c_69f0,
            crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                e,
                crate::word_as(SETTING_SLIDER_1A)
            )
        )
        .into_ret()
        .u32();
        let list = e.mem.u32(base + 0x30);
        let option = typed_call!(
            crate::interface::FAMILY,
            0x007b_3ca0,
            crate::interface::control::menu_option_list_add_slider_option(
                e,
                crate::word_as(list),
                crate::word_as(value),
                crate::word_as(0x1au32),
                crate::word_as(1u32),
                crate::word_as(0xau32),
                crate::word_as(0x8000_0001u32),
                crate::word_as(step)
            )
        )
        .addr();
        typed_call!(
            crate::interface::FAMILY,
            0x007b_3810,
            crate::interface::methods::racesexmenu_invoke_set_string_trait(
                e,
                crate::word_as(Ptr::<()>::new(option)),
                crate::word_as(SPACE_STRING)
            )
        );
        add_sub_list(e, base, 0x34, SETTING_22D4, 0x3c);
        add_sub_list(e, base, 0x34, SETTING_4A74, 0x40);
        let player_base = e.mem.u32(base + 0xd8);
        if typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(player_base))
        )
        .into_ret()
        .u32()
            == 0
        {
            add_sub_list(e, base, 0x34, SETTING_23A0, 0x44);
        } else {
            let list = e.mem.u32(base + 0x44);
            typed_call!(
                crate::magic::FAMILY,
                0x0041_fd00,
                crate::magic::fields::non_actor_magic_caster_set_current_spell(
                    e,
                    crate::word_as(list),
                    crate::word_as(3u32)
                )
            );
        }
        add_sub_list(e, base, 0x38, SETTING_26D0, 0x4c);
        add_sub_list(e, base, 0x38, SETTING_2250, 0x74);
        add_sub_list(e, base, 0x38, SETTING_31C8, 0x48);

        // The hair colour sliders (ids 0x1d to 0x20, list at +0x40).
        let player_base = e.mem.u32(base + 0xd8);
        let color = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_69d0,
            crate::extra_data::records::word_1d8(e, crate::word_as(player_base))
        )
        .into_ret()
        .u32();
        let text = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_3528))
        )
        .into_ret()
        .u32();
        let step = x87_copy_f32(e, SLIDER_STEP_QUARTER);
        let value = typed_call!(
            crate::dispatch::FAMILY,
            0x004c_69f0,
            crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                e,
                crate::word_as(SETTING_SLIDER_1D)
            )
        )
        .into_ret()
        .u32();
        let list = e.mem.u32(base + 0x40);
        let option = typed_call!(
            crate::interface::FAMILY,
            0x007b_3ca0,
            crate::interface::control::menu_option_list_add_slider_option(
                e,
                crate::word_as(list),
                crate::word_as(value),
                crate::word_as(0x1du32),
                crate::word_as(0u32),
                crate::word_as(0xfu32),
                crate::word_as(0x8000_0001u32),
                crate::word_as(step)
            )
        )
        .addr();
        typed_call!(
            crate::interface::FAMILY,
            0x007b_3810,
            crate::interface::methods::racesexmenu_invoke_set_string_trait(
                e,
                crate::word_as(Ptr::<()>::new(option)),
                crate::word_as(text)
            )
        );
        for (setting, id, channel) in [
            (SETTING_SLIDER_1E, 0x1eu32, color & 0xff),
            (SETTING_SLIDER_1F, 0x1f, (color & 0xffff) >> 8),
            (SETTING_SLIDER_20, 0x20, (color >> 16) & 0xff),
        ] {
            let step = x87_copy_f32(e, SLIDER_STEP_EIGHTH);
            let value = typed_call!(
                crate::dispatch::FAMILY,
                0x004c_69f0,
                crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                    e,
                    crate::word_as(setting)
                )
            )
            .into_ret()
            .u32();
            let list = e.mem.u32(base + 0x40);
            typed_call!(
                crate::interface::FAMILY,
                0x007b_3ca0,
                crate::interface::control::menu_option_list_add_slider_option(
                    e,
                    crate::word_as(list),
                    crate::word_as(value),
                    crate::word_as(id),
                    crate::word_as(0u32),
                    crate::word_as(0xffu32),
                    crate::word_as(channel),
                    crate::word_as(step)
                )
            );
        }

        // Entries for the second marker list (id 0x1c, list at +0x44): the facial hair.
        add_facial_hair_options(e, base);

        // The sub-lists 10 to 18 hang below the list at +0x4c, captioned like
        // the lists themselves.
        for index in 10..0x13u32 {
            let sub_list = e.mem.u32(base + 0x28 + 4 * index);
            let list = e.mem.u32(base + 0x4c);
            typed_call!(
                crate::interface::FAMILY,
                0x007b_3bb0,
                crate::interface::option_list::add_submenu(
                    e,
                    crate::word_as(list),
                    crate::word_as(captions[index as usize]),
                    crate::word_as(sub_list)
                )
            );
        }
        typed_call!(
            crate::interface::FAMILY,
            0x007a_faf0,
            crate::interface::character_menus::race_sex_menu_add_face_sliders(
                e,
                crate::word_as(this)
            )
        );

        let projector = frame.addr() + 0x2c;
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(projector))
        );
        let active_list: i32 = match mode {
            2 => {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37f0,
                    crate::magic::effect_processing::bs_string_set(
                        e,
                        crate::word_as(base + 0x90),
                        crate::word_as(PROJECTOR_BARBER),
                        crate::word_as(0u32)
                    )
                );
                let text = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(e, crate::word_as(SETTING_43D8))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37f0,
                    crate::magic::effect_processing::bs_string_set(
                        e,
                        crate::word_as(projector),
                        crate::word_as(text),
                        crate::word_as(0u32)
                    )
                );
                e.mem.set_u32(base + 0x120, 3);
                set_zoom_bounds(
                    e,
                    base,
                    [
                        0x0107_5aa8,
                        0x0101_e33c,
                        0x0107_5aa4,
                        0x0107_5aa0,
                        0x0105_10fc,
                        0x0107_5a9c,
                    ],
                );
                3
            }
            3 => {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37f0,
                    crate::magic::effect_processing::bs_string_set(
                        e,
                        crate::word_as(base + 0x90),
                        crate::word_as(PROJECTOR_SURGERY),
                        crate::word_as(0u32)
                    )
                );
                let text = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(e, crate::word_as(SETTING_2058))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37f0,
                    crate::magic::effect_processing::bs_string_set(
                        e,
                        crate::word_as(projector),
                        crate::word_as(text),
                        crate::word_as(0u32)
                    )
                );
                e.mem.set_u32(base + 0x120, 2);
                set_zoom_bounds(
                    e,
                    base,
                    [
                        0x0107_5a70,
                        0x0102_edc0,
                        0x0107_5aa4,
                        0x0107_5aa0,
                        0x0105_10fc,
                        0x0107_5a6c,
                    ],
                );
                typed_call!(
                    crate::interface::FAMILY,
                    0x007a_f610,
                    crate::interface::operations::race_sex_menu_make_preset_head_list(
                        e,
                        crate::word_as(this)
                    )
                );
                2
            }
            _ => {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37f0,
                    crate::magic::effect_processing::bs_string_set(
                        e,
                        crate::word_as(base + 0x90),
                        crate::word_as(PROJECTOR_REFLECTRON),
                        crate::word_as(0u32)
                    )
                );
                let text = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(e, crate::word_as(SETTING_454C))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37f0,
                    crate::magic::effect_processing::bs_string_set(
                        e,
                        crate::word_as(projector),
                        crate::word_as(text),
                        crate::word_as(0u32)
                    )
                );
                for (target, source) in [(0x28u32, 0x2cu32), (0x2c, 0x30), (0x30, 0x34)] {
                    let target_list = e.mem.u32(base + target);
                    let source_list = e.mem.u32(base + source);
                    typed_call!(
                        crate::interface::FAMILY,
                        0x007b_4050,
                        crate::interface::option_list::connect_lists(
                            e,
                            crate::word_as(target_list),
                            crate::word_as(source_list)
                        )
                    );
                }
                e.mem.set_u32(base + 0x120, 3);
                set_zoom_bounds(
                    e,
                    base,
                    [
                        0x0107_5a48,
                        0x0102_edc0,
                        0x0107_5aa4,
                        0x0107_5a44,
                        0x0105_10fc,
                        0x0107_5a9c,
                    ],
                );
                typed_call!(
                    crate::interface::FAMILY,
                    0x007a_f610,
                    crate::interface::operations::race_sex_menu_make_preset_head_list(
                        e,
                        crate::word_as(this)
                    )
                );
                0
            }
        };
        if typed_call!(
            crate::dispatch::FAMILY,
            0x004b_7220,
            crate::dispatch::forward::get_current_tex_language(e)
        )
        .into_ret()
        .i32()
            != 1
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_fad0,
                crate::cell_refs::operations::bipedanim_invoke_step(e, crate::word_as(projector))
            );
        }
        let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, projector));
        let label = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_4108))
        )
        .into_ret()
        .u32();
        e.call(
            STRING_FORMAT,
            &args![base + 0x98, CONFIRMATION_FORMAT, label, name],
        );
        let pointer = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_STARTING_ZOOM))
        )
        .into_ret()
        .u32();
        let starting_zoom = x87_copy_f32(e, pointer);
        let limited = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(
                e,
                crate::word_as(1.0f32),
                crate::word_as(starting_zoom)
            )
        )
        .into_ret()
        .f32();
        let clamped = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, crate::word_as(0.0f32), crate::word_as(limited))
        )
        .into_ret()
        .f32();
        e.mem.set_f32(base + 0xd0, clamped);
        let copied = x87_quiet(e.mem.f32(base + 0xd0));
        e.mem.set_f32(base + 0xc8, copied);
        for slot in [0x28u32, 0x2c, 0x44] {
            let list = e.mem.u32(base + slot);
            typed_call!(
                crate::interface::FAMILY,
                0x007b_40d0,
                crate::interface::option_list::refresh_selection(e, crate::word_as(list))
            );
        }
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(base + 0xf0), crate::word_as(0u32))
        );
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(base + 0xfc), crate::word_as(0u32))
        );
        typed_call!(
            crate::interface::FAMILY,
            0x007a_f180,
            crate::interface::character_menus::race_sex_menu_set_active_list(
                e,
                crate::word_as(this),
                crate::word_as(active_list)
            )
        )
        .into_ret()
        .u8();
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_dc20,
            crate::dispatch::menu_archive::prepare_visibility(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(projector))
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(numbered),
                crate::word_as(8u32),
                crate::word_as(4u32),
                crate::word_as(STRING_DESTROY)
            )
        );
    });
}
/// The text of a confirmation popup: the value of a setting, or the C string
/// of a `BSStringT` (resolved after the two caption settings, as the code
/// does).
#[derive(Clone, Copy)]
enum PopupText {
    Setting(u32),
    String(u32),
}

/// Shows the confirmation popup (`00703e80`, cdecl, 11 words): the text,
/// `callback` (run when the popup is confirmed) and the two captions from
/// the settings at `011d34f8` and `011d3684`.
fn show_confirmation(e: &mut Engine, text: PopupText, callback: u32, flag: u32) {
    let first = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SETTING_POPUP_A))
    )
    .into_ret()
    .u32();
    let second = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SETTING_POPUP_B))
    )
    .into_ret()
    .u32();
    let text = match text {
        PopupText::Setting(setting) => typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        )
        .into_ret()
        .u32(),
        PopupText::String(string) => {
            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string))
        }
    };
    e.call(
        SHOW_MESSAGE_BOX,
        &args![text, 0u32, 0u32, callback, flag, 0x12u32, 0.0f32, 0.0f32, second, first, 0u32],
    );
}

// Typed from 007adce0
/// `RaceSexMenu::DoClick`: what each button and list entry does.
pub fn race_sex_menu_do_click(e: &mut Engine, this: Ptr<RaceSexMenu>, button: i32, tile: u32) {
    let base = this.addr();
    let mut tile = tile;
    if tile == 0 && button < 6 {
        tile = e.mem.u32(
            base.wrapping_add(0x78)
                .wrapping_add((button as u32).wrapping_mul(4)),
        );
    }
    let list_index = typed_call!(
        crate::interface::FAMILY,
        0x007d_cc00,
        crate::interface::stats_menu::fn_007dcc00(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let list = option_list(e, base, list_index);
    let mut option = typed_call!(
        crate::interface::FAMILY,
        0x007b_41c0,
        crate::interface::control::racesexmenu_update_list_advance(
            e,
            crate::word_as(list),
            crate::word_as(tile)
        )
    )
    .into_ret()
    .u32();
    if option != 0 {
        let mut changed = false;
        let mut sex_changed = false;
        let id = word_at_four(e, option);
        let case = id.wrapping_sub(0x15);
        // Cases 0x15, 0x16 and 0x17 share the selection body; 0x16 first
        // clears the head part list of the player's base form.
        let selection = case == 0 || case == 1 || case == 2;
        if case == 1 {
            let player_base = e.mem.u32(base + 0xd8);
            let parts = typed_call!(
                crate::forms::FAMILY,
                0x0060_2170,
                crate::forms::unplaced_a_006::member_at_1dc(e, crate::word_as(player_base))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(parts))
            );
        }
        if selection {
            if !typed_call!(crate::interface::FAMILY, 0x007a_e160, crate::interface::control::menu_option_is_selected(e, crate::word_as(Ptr::<()>::new(option))); inline).into_ret().bool()
            {
                if word_at_four(e, option) == 0x17 {
                    let player_base = e.mem.u32(base + 0xd8);
                    let race = typed_call!(crate::cell_refs::FAMILY, 0x004a_c110, crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(player_base))).into_ret().u32();
                    typed_call!(crate::forms::FAMILY, 0x0061_3fd0, crate::forms::impact_records::tes_race_kill_egt_data(e, crate::word_as(race)));
                    let player: u32 = e.global(PLAYER);
                    typed_call!(crate::ai::FAMILY, 0x0095_e5f0, crate::ai::actor_state::playercharacter_invoke_add_4_to_address(e, crate::word_as(player)));
                    let player: u32 = e.global(PLAYER);
                    typed_call!(crate::magic::FAMILY, 0x0082_49d0, crate::magic::magic_target::dispel_listed_types(e, crate::word_as(player + 0x94), crate::word_as(0u32)));
                    let player: u32 = e.global(PLAYER);
                    typed_call!(crate::ai::FAMILY, 0x008c_2b60, crate::ai::actor_magic::dispel_permanent_magic(e, crate::word_as(player)));
                    let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, option));
                    let player_base = e.mem.u32(base + 0xd8);
                    typed_call!(crate::forms::FAMILY, 0x0060_b240, crate::forms::entry_conditions::tes_race_form_update_set_word_at_4(e, crate::word_as(player_base), crate::word_as(object), crate::word_as(0u32)));
                } else {
                    let player_base = e.mem.u32(base + 0xd8);
                    let race = typed_call!(crate::cell_refs::FAMILY, 0x004a_c110, crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(player_base))).into_ret().u32();
                    typed_call!(crate::forms::FAMILY, 0x0061_3fd0, crate::forms::impact_records::tes_race_kill_egt_data(e, crate::word_as(race)));
                    let is_female = word_at_four(e, option) == 0x16;
                    let player_base = e.mem.u32(base + 0xd8);
                    typed_call!(crate::forms::FAMILY, 0x0047_dd50, crate::forms::actor_base_data::set_flag_bit(e, crate::word_as(player_base + 0x30), crate::word_as(1u32), crate::word_as(is_female), crate::word_as(1u32)));
                    sex_changed = true;
                }
                typed_call!(crate::interface::FAMILY, 0x007b_5180, crate::interface::framed::race_sex_menu_choose_default_preset(e, crate::word_as(this)));
                typed_call!(crate::interface::FAMILY, 0x007b_25a0, crate::interface::lanes::racesexmenu_clear(e, crate::word_as(this)); inline);
                typed_call!(crate::interface::FAMILY, 0x007b_1ca0, crate::interface::menu_navigation::racesexmenu_invoke_base_value_603_b50(e, crate::word_as(this)); inline);
                changed = true;
                if sex_changed {
                    let player: u32 = e.global(PLAYER);
                    typed_call!(crate::ai::FAMILY, 0x008b_78c0, crate::ai::actor_locomotion::refresh_locomotion(e, crate::word_as(player), crate::word_as(1u32)));
                }
            }
        } else {
            match id {
                0x19 => {
                    if typed_call!(crate::interface::FAMILY, 0x007a_dc30, crate::interface::methods::race_sex_menu_get_flag(e, crate::word_as(this), crate::word_as(7u32))).into_ret().bool() {
                        engine_core::typed_call!(crate::interface::FAMILY, 0x007b_51f0, crate::interface::components::race_sex_menu_randomize(e); words this);
                    } else {
                        show_confirmation(
                            e,
                            PopupText::Setting(SETTING_RANDOMIZE_TEXT),
                            RANDOMIZE,
                            0,
                        );
                    }
                }
                0x1b => {
                    if !typed_call!(crate::interface::FAMILY, 0x007a_e160, crate::interface::control::menu_option_is_selected(e, crate::word_as(Ptr::<()>::new(option))); inline).into_ret().bool()
                    {
                        let object =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, option));
                        let player_base = e.mem.u32(base + 0xd8);
                        typed_call!(crate::forms::FAMILY, 0x0060_31e0, crate::forms::records::set_tesnpc_p_hair(e, crate::word_as(player_base), crate::word_as(object)));
                        typed_call!(crate::interface::FAMILY, 0x007b_2b50, crate::interface::character_menus::recolor_hair(e, crate::word_as(this), crate::word_as(true))).into_ret().bool();
                        changed = true;
                    }
                }
                0x1c => {
                    let player_base = e.mem.u32(base + 0xd8);
                    let parts = typed_call!(crate::forms::FAMILY, 0x0060_2170, crate::forms::unplaced_a_006::member_at_1dc(e, crate::word_as(player_base))).into_ret().u32();
                    typed_call!(crate::scene::FAMILY, 0x0047_0470, crate::scene::containers::list_clear(e, crate::word_as(parts)));
                    if !typed_call!(crate::interface::FAMILY, 0x007a_e160, crate::interface::control::menu_option_is_selected(e, crate::word_as(Ptr::<()>::new(option))); inline).into_ret().bool()
                    {
                        let object =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, option));
                        e.with_stack(4, |e, slot| {
                            e.mem.set_u32(slot.addr(), object);
                            let player_base = e.mem.u32(base + 0xd8);
                            let parts = typed_call!(crate::forms::FAMILY, 0x0060_2170, crate::forms::unplaced_a_006::member_at_1dc(e, crate::word_as(player_base))).into_ret().u32();
                            typed_call!(crate::forms::FAMILY, 0x005a_e3d0, crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(e, crate::word_as(parts), crate::word_as(slot)));
                        });
                    }
                    typed_call!(crate::interface::FAMILY, 0x007b_1e70, crate::interface::character_menus::update_head(e, crate::word_as(this), crate::word_as(true), crate::word_as(true), crate::word_as(false)));
                    changed = true;
                }
                0x21 => {
                    if !typed_call!(crate::interface::FAMILY, 0x007a_e160, crate::interface::control::menu_option_is_selected(e, crate::word_as(Ptr::<()>::new(option))); inline).into_ret().bool()
                    {
                        let object =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, option));
                        let player_base = e.mem.u32(base + 0xd8);
                        typed_call!(crate::forms::FAMILY, 0x0060_3200, crate::forms::records::set_tesnpc_p_eye_color(e, crate::word_as(player_base), crate::word_as(object)));
                        typed_call!(crate::interface::FAMILY, 0x007b_27c0, crate::interface::character_menus::update_eyes(e, crate::word_as(this))).into_ret().bool();
                        changed = true;
                    }
                }
                _ => {
                    let id = word_at_four(e, option);
                    if id < 0x14 {
                        let id = word_at_four(e, option);
                        typed_call!(crate::interface::FAMILY, 0x007a_f180, crate::interface::character_menus::race_sex_menu_set_active_list(e, crate::word_as(this), crate::word_as(id as i32))).into_ret().u8();
                    }
                }
            }
        }
        if changed {
            let list = option_list(e, base, list_index);
            typed_call!(
                crate::interface::FAMILY,
                0x007b_40d0,
                crate::interface::option_list::refresh_selection(e, crate::word_as(list))
            );
            typed_call!(
                crate::interface::FAMILY,
                0x007a_dc60,
                crate::interface::methods::race_sex_menu_set_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(7u32),
                    crate::word_as(false)
                )
            );
        }
        return;
    }
    if button == 4 {
        let list = option_list(e, base, list_index);
        let target = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, list));
        typed_call!(
            crate::interface::FAMILY,
            0x007a_f180,
            crate::interface::character_menus::race_sex_menu_set_active_list(
                e,
                crate::word_as(this),
                crate::word_as(target as i32)
            )
        )
        .into_ret()
        .u8();
    } else if button == 5 {
        if list_index == e.mem.u32(base + 0x120) {
            show_confirmation(e, PopupText::String(base + 0x98), CLOSE_CALLBACK, 1);
        } else {
            let list = option_list(e, base, list_index);
            let target = typed_call!(
                crate::facegen::FAMILY,
                0x0044_edb0,
                crate::facegen::keyframe::word_at_10(e, crate::word_as(list))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::interface::FAMILY,
                0x007a_f180,
                crate::interface::character_menus::race_sex_menu_set_active_list(
                    e,
                    crate::word_as(this),
                    crate::word_as(target as i32)
                )
            )
            .into_ret()
            .u8();
        }
    } else {
        let tile_word = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tile));
        let list = option_list(e, base, list_index);
        option = typed_call!(
            crate::interface::FAMILY,
            0x007b_41c0,
            crate::interface::control::racesexmenu_update_list_advance(
                e,
                crate::word_as(list),
                crate::word_as(tile_word)
            )
        )
        .into_ret()
        .u32();
        if option != 0 {
            e.mem.set_u32(base + 0xc0, tile);
            e.mem.set_u32(base + 0xc4, option);
            typed_call!(
                crate::interface::FAMILY,
                0x007b_4930,
                crate::interface::control::racesexmenu_update_get_float_trait_2(
                    e,
                    crate::word_as(this)
                )
            );
        } else if button == 2
            && typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(
                    e,
                    crate::word_as(tile),
                    crate::word_as(TRAIT_VISIBLE)
                )
            )
            .into_ret()
            .u8()
                != 0
        {
            let list = option_list(e, base, list_index);
            typed_call!(
                crate::interface::FAMILY,
                0x007b_4530,
                crate::interface::option_list::scroll_options(
                    e,
                    crate::word_as(list),
                    crate::word_as(1u32)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x007a_f6b0,
                crate::interface::character_menus::race_sex_menu_update_scroll_arrows(
                    e,
                    crate::word_as(this)
                )
            );
        } else if button == 3
            && typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(
                    e,
                    crate::word_as(tile),
                    crate::word_as(TRAIT_VISIBLE)
                )
            )
            .into_ret()
            .u8()
                != 0
        {
            let list = option_list(e, base, list_index);
            typed_call!(
                crate::interface::FAMILY,
                0x007b_4530,
                crate::interface::option_list::scroll_options(
                    e,
                    crate::word_as(list),
                    crate::word_as(u32::MAX)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x007a_f6b0,
                crate::interface::character_menus::race_sex_menu_update_scroll_arrows(
                    e,
                    crate::word_as(this)
                )
            );
        }
    }
}

/// A face value `x` (compared as a double; `copy` is its float) limited
/// the way `SliderRelease` limits both: the float at `0101e580` unless `x`
/// is above the double at `01015a38` (NaN takes the float), then the float
/// at `0102243c` unless that result is below the double at `01075b90`
/// (when it is, the first step is repeated).
fn limit_face_value(e: &Engine, x: f64, copy: f32) -> f32 {
    let lower_or = |e: &Engine| {
        let low: f64 = e.global(LOWER_BOUND_DOUBLE);
        if x > low {
            x87_quiet(copy)
        } else {
            x87_copy_f32(e, LOWER_BOUND)
        }
    };
    let first = lower_or(e);
    let high: f64 = e.global(UPPER_BOUND_DOUBLE);
    if f64::from(first) < high {
        x87_quiet(lower_or(e))
    } else {
        x87_copy_f32(e, UPPER_BOUND)
    }
}

/// The face refresh `Randomize` and `SliderRelease` run on the open menu:
/// `007b18f0` with 0x22 and 0x23, then `007b1e70(1, 1, 0)`.
fn refresh_face_of_open_menu(e: &mut Engine) {
    let me: Ptr<RaceSexMenu> = Ptr::new(e.global::<u32>(RACE_SEX_MENU_ME));
    typed_call!(
        crate::interface::FAMILY,
        0x007b_18f0,
        crate::interface::character_menus::refresh_face_sliders(
            e,
            crate::word_as(me),
            crate::word_as(0x22u32)
        )
    );
    let me: Ptr<RaceSexMenu> = Ptr::new(e.global::<u32>(RACE_SEX_MENU_ME));
    typed_call!(
        crate::interface::FAMILY,
        0x007b_18f0,
        crate::interface::character_menus::refresh_face_sliders(
            e,
            crate::word_as(me),
            crate::word_as(0x23u32)
        )
    );
    let me: Ptr<RaceSexMenu> = Ptr::new(e.global::<u32>(RACE_SEX_MENU_ME));
    typed_call!(
        crate::interface::FAMILY,
        0x007b_1e70,
        crate::interface::character_menus::update_head(
            e,
            crate::word_as(me),
            crate::word_as(true),
            crate::word_as(true),
            crate::word_as(false)
        )
    );
}

/// The `0x1a` case of `SliderRelease` (see there), with the two face
/// coordinate arrays on the game's stack (`initial` at the lower address).
fn slider_release_face_value(e: &mut Engine, base: u32, shape: i32) {
    e.with_stack(0x100, |e, arrays| {
        let initial = arrays.addr();
        let current = initial + 0x80;
        for array in [current, initial] {
            e.call(
                EH_VECTOR_CONSTRUCTOR_ITERATOR,
                &args![
                    array,
                    0x20u32,
                    4u32,
                    FACE_COORD_CONSTRUCT,
                    FACE_COORD_DESTRUCT
                ],
            );
        }
        typed_call!(
            crate::facegen::FAMILY,
            0x0065_21f0,
            crate::facegen::coords::init_coordinates(e, crate::word_as(initial))
        );
        let player_base = e.mem.u32(base + 0xd8);
        typed_call!(
            crate::forms::FAMILY,
            0x0060_3ad0,
            crate::forms::methods::tesnpc_get_face_coord(
                e,
                crate::word_as(player_base),
                crate::word_as(current)
            )
        );
        let player_base = e.mem.u32(base + 0xd8);
        typed_call!(
            crate::forms::FAMILY,
            0x0060_3ad0,
            crate::forms::methods::tesnpc_get_face_coord(
                e,
                crate::word_as(player_base),
                crate::word_as(base + 0x124)
            )
        );
        let first = typed_call!(
            crate::facegen::FAMILY,
            0x0065_2440,
            crate::facegen::coords::control_value(
                e,
                crate::word_as(current),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .f32();
        let second = typed_call!(
            crate::facegen::FAMILY,
            0x0065_2440,
            crate::facegen::coords::control_value(
                e,
                crate::word_as(current),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .f32();
        let shaped = f64::from(shape);
        let inner = x87_step(f64::from(first)) - shaped;
        let other = (x87_step(f64::from(second)) - inner).single();
        let limited = limit_face_value(e, shaped, x87_step(shaped).single());
        let shape = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, f64::from(limited))
        )
        .into_ret()
        .i32();
        let other = limit_face_value(e, f64::from(other), other);
        typed_call!(
            crate::facegen::FAMILY,
            0x0065_2470,
            crate::facegen::coords::set_control(
                e,
                crate::word_as(current),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(x87_step(f64::from(shape)).single())
            )
        );
        typed_call!(
            crate::facegen::FAMILY,
            0x0065_2470,
            crate::facegen::coords::set_control(
                e,
                crate::word_as(current),
                crate::word_as(0u32),
                crate::word_as(1u32),
                crate::word_as(other)
            )
        );
        let player_base = e.mem.u32(base + 0xd8);
        let sex = typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(player_base))
        )
        .into_ret()
        .u32();
        let player_base = e.mem.u32(base + 0xd8);
        let race_word = word_at_four(e, player_base + 0x10c);
        let race = typed_call!(
            crate::scripts::FAMILY,
            0x005d_9fb0,
            crate::scripts::methods::tesscriptfunctions_get_offset_4(
                e,
                crate::word_as(race_word),
                crate::word_as(sex)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::facegen::FAMILY,
            0x0065_2e00,
            crate::facegen::coords::difference(
                e,
                crate::word_as(race),
                crate::word_as(current),
                crate::word_as(initial),
                crate::word_as(0u32)
            )
        );
        let player_base = e.mem.u32(base + 0xd8);
        let face = typed_call!(
            crate::forms::FAMILY,
            0x0060_1800,
            crate::forms::methods::race_face_offset_coord_get_p_alternate_face_offset_coord(
                e,
                crate::word_as(player_base)
            )
        )
        .addr();
        if typed_call!(
            crate::facegen::FAMILY,
            0x0065_2900,
            crate::facegen::coords::coordinates_differ(
                e,
                crate::word_as(initial),
                crate::word_as(face)
            )
        )
        .into_ret()
        .u8()
            != 0
        {
            let player_base = e.mem.u32(base + 0xd8);
            let face = typed_call!(
                crate::forms::FAMILY,
                0x0060_1800,
                crate::forms::methods::race_face_offset_coord_get_p_alternate_face_offset_coord(
                    e,
                    crate::word_as(player_base)
                )
            )
            .addr();
            typed_call!(
                crate::facegen::FAMILY,
                0x0065_29a0,
                crate::facegen::coords::copy_coordinates(
                    e,
                    crate::word_as(initial),
                    crate::word_as(face),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
        }
        let me: Ptr<RaceSexMenu> = Ptr::new(e.global::<u32>(RACE_SEX_MENU_ME));
        typed_call!(
            crate::interface::FAMILY,
            0x007a_dc60,
            crate::interface::methods::race_sex_menu_set_flag(
                e,
                crate::word_as(me),
                crate::word_as(7u32),
                crate::word_as(true)
            )
        );
        refresh_face_of_open_menu(e);
        let me: Ptr<RaceSexMenu> = Ptr::new(e.global::<u32>(RACE_SEX_MENU_ME));
        typed_call!(
            crate::interface::FAMILY,
            0x007a_dc60,
            crate::interface::methods::race_sex_menu_set_flag(
                e,
                crate::word_as(me),
                crate::word_as(8u32),
                crate::word_as(false)
            )
        );
        let me: Ptr<RaceSexMenu> = Ptr::new(e.global::<u32>(RACE_SEX_MENU_ME));
        typed_call!(
            crate::interface::FAMILY,
            0x007a_dc60,
            crate::interface::methods::race_sex_menu_set_flag(
                e,
                crate::word_as(me),
                crate::word_as(9u32),
                crate::word_as(true)
            )
        );
        for array in [initial, current] {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_5fce,
                crate::crt::runtime::eh_vector_destructor_iterator(
                    e,
                    crate::word_as(array),
                    crate::word_as(0x20u32),
                    crate::word_as(4u32),
                    crate::word_as(FACE_COORD_DESTRUCT)
                )
            );
        }
    });
}

// Typed from 007b4b50
/// `RaceSexMenu::SliderRelease`: applies the slider that was dragged to the face.
pub fn race_sex_menu_slider_release(e: &mut Engine, this: Ptr<RaceSexMenu>) {
    let base = this.addr();
    // The menu's dragged option, read again for each use.
    let dragged = |e: &Engine| e.mem.u32(base + 0xc4);
    let dragged_id = |e: &mut Engine| {
        let option = dragged(e);
        word_at_four(e, option)
    };
    if typed_call!(
        crate::interface::FAMILY,
        0x007d_cc00,
        crate::interface::stats_menu::fn_007dcc00(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        == 6
    {
        let option = dragged(e);
        typed_call!(
            crate::interface::FAMILY,
            0x007a_f900,
            crate::interface::character_menus::race_sex_menu_on_hair_color_slider_change(
                e,
                crate::word_as(this),
                crate::word_as(option)
            )
        );
    } else if dragged_id(e) == 0x22 || dragged_id(e) == 0x23 {
        let option = dragged(e);
        typed_call!(crate::interface::FAMILY, 0x007a_f770, crate::interface::control::race_sex_menu_on_face_slider_change(e, crate::word_as(this), crate::word_as(option)); inline);
        let id = dragged_id(e);
        typed_call!(
            crate::interface::FAMILY,
            0x007b_18f0,
            crate::interface::character_menus::refresh_face_sliders(
                e,
                crate::word_as(this),
                crate::word_as(id)
            )
        );
        if typed_call!(
            crate::interface::FAMILY,
            0x007a_dc30,
            crate::interface::methods::race_sex_menu_get_flag(
                e,
                crate::word_as(this),
                crate::word_as(8u32)
            )
        )
        .into_ret()
        .bool()
        {
            if dragged_id(e) == 0x22 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x007b_1e70,
                    crate::interface::character_menus::update_head(
                        e,
                        crate::word_as(this),
                        crate::word_as(false),
                        crate::word_as(true),
                        crate::word_as(false)
                    )
                );
            } else {
                typed_call!(
                    crate::interface::FAMILY,
                    0x007b_1e70,
                    crate::interface::character_menus::update_head(
                        e,
                        crate::word_as(this),
                        crate::word_as(false),
                        crate::word_as(false),
                        crate::word_as(true)
                    )
                );
            }
            typed_call!(
                crate::interface::FAMILY,
                0x007a_dc60,
                crate::interface::methods::race_sex_menu_set_flag(
                    e,
                    crate::word_as(this),
                    crate::word_as(8u32),
                    crate::word_as(false)
                )
            );
        }
    } else if dragged_id(e) == 0x18 {
        let option = dragged(e);
        let value = typed_call!(crate::interface::FAMILY, 0x007b_3740, crate::interface::control::menu_option_get_value(e, crate::word_as(Ptr::<()>::new(option))); inline).into_ret().i32();
        let entry = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, base + 0xdc, value.wrapping_sub(1))
        );
        let preset = e.mem.u32(entry);
        let player_base = e.mem.u32(base + 0xd8);
        typed_call!(
            crate::forms::FAMILY,
            0x0060_3790,
            crate::forms::record_values::tesnpc_update_npc_get_head_parts(
                e,
                crate::word_as(player_base),
                crate::word_as(preset)
            )
        );
        for index in 0..0x14u32 {
            let list = e.mem.u32(base + 0x28 + 4 * index);
            typed_call!(
                crate::interface::FAMILY,
                0x007b_40d0,
                crate::interface::option_list::refresh_selection(e, crate::word_as(list))
            );
        }
        typed_call!(
            crate::interface::FAMILY,
            0x007b_18f0,
            crate::interface::character_menus::refresh_face_sliders(
                e,
                crate::word_as(this),
                crate::word_as(0x22)
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x007b_18f0,
            crate::interface::character_menus::refresh_face_sliders(
                e,
                crate::word_as(this),
                crate::word_as(0x23)
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x007b_1e70,
            crate::interface::character_menus::update_head(
                e,
                crate::word_as(this),
                crate::word_as(true),
                crate::word_as(true),
                crate::word_as(false)
            )
        );
        typed_call!(crate::interface::FAMILY, 0x007b_25a0, crate::interface::lanes::racesexmenu_clear(e, crate::word_as(this)); inline);
        typed_call!(
            crate::interface::FAMILY,
            0x007b_2b50,
            crate::interface::character_menus::recolor_hair(
                e,
                crate::word_as(this),
                crate::word_as(true)
            )
        )
        .into_ret()
        .bool();
        typed_call!(
            crate::interface::FAMILY,
            0x007b_27c0,
            crate::interface::character_menus::update_eyes(e, crate::word_as(this))
        )
        .into_ret()
        .bool();
        typed_call!(
            crate::interface::FAMILY,
            0x007a_dc60,
            crate::interface::methods::race_sex_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(8u32),
                crate::word_as(false)
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x007a_dc60,
            crate::interface::methods::race_sex_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(9u32),
                crate::word_as(false)
            )
        );
        let player_base = e.mem.u32(base + 0xd8);
        let color = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_69d0,
            crate::extra_data::records::word_1d8(e, crate::word_as(player_base))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::interface::FAMILY,
            0x007a_fa40,
            crate::interface::character_menus::race_sex_menu_set_hair_color_sliders(
                e,
                crate::word_as(this),
                crate::word_as(color)
            )
        );
        let list = e.mem.u32(base + 0x40);
        let colour = typed_call!(crate::interface::FAMILY, 0x007b_4210, crate::interface::control::racesexmenu_update_list_advance_2(e, crate::word_as(Ptr::<()>::new(list)), crate::word_as(0x1du32)); inline).into_ret().u32();
        if colour != 0 {
            let text = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(SETTING_3528))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::interface::FAMILY,
                0x007b_3810,
                crate::interface::methods::racesexmenu_invoke_set_string_trait(
                    e,
                    crate::word_as(Ptr::<()>::new(colour)),
                    crate::word_as(text)
                )
            );
            let min = e.with_stack(8, |e, range| {
                typed_call!(crate::interface::FAMILY, 0x007b_3840, crate::interface::control::racesexmenu_update_get_float_trait(e, crate::word_as(Ptr::<()>::new(colour)), crate::word_as(range.addr()), crate::word_as(range.addr() + 4)); inline);
                e.mem.i32(range.addr())
            });
            typed_call!(
                crate::interface::FAMILY,
                0x007b_3760,
                crate::interface::character_menus::menu_option_set_value(
                    e,
                    crate::word_as(Ptr::<()>::new(colour)),
                    crate::word_as(min)
                )
            )
            .into_ret()
            .bool();
        }
        typed_call!(
            crate::interface::FAMILY,
            0x007a_dc60,
            crate::interface::methods::race_sex_menu_set_flag(
                e,
                crate::word_as(this),
                crate::word_as(0u32),
                crate::word_as(true)
            )
        );
    } else if dragged_id(e) == 0x1a {
        let option = dragged(e);
        let value = typed_call!(crate::interface::FAMILY, 0x007b_3740, crate::interface::control::menu_option_get_value(e, crate::word_as(Ptr::<()>::new(option))); inline).into_ret().i32();
        let scale: f64 = e.global(SHAPE_SCALE_DOUBLE);
        let offset: f64 = e.global(SHAPE_OFFSET_DOUBLE);
        let shaped = (x87_step(f64::from(value)) * scale + offset).value();
        let shape = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, shaped)
        )
        .into_ret()
        .i32();
        slider_release_face_value(e, base, shape);
    } else {
        return;
    }
    typed_call!(
        crate::interface::FAMILY,
        0x007a_dc60,
        crate::interface::methods::race_sex_menu_set_flag(
            e,
            crate::word_as(this),
            crate::word_as(7u32),
            crate::word_as(false)
        )
    );
}

/// `_Create`'s facial hair entries (id `0x1c`, the list at `+0x44`): an option, named by
/// `00408da0` of the part's name (+0x18), for every node of the data handler's head part list
/// (`00624700`) whose part is playable (`005e7a60`).
fn add_facial_hair_options(e: &mut Engine, base: u32) {
    let owner: u32 = e.global(MARKER_OWNER);
    let mut node = typed_call!(
        crate::havok::FAMILY,
        0x0062_4700,
        crate::havok::unplaced_a_006::island_entities_array(e, crate::word_as(owner))
    )
    .into_ret()
    .u32();
    while node != 0 {
        let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(item_slot) == 0 {
            break;
        }
        let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(item_slot);
        if typed_call!(
            crate::forms::FAMILY,
            0x005e_7a60,
            crate::forms::run_005e::part_flag_set(e, crate::word_as(item))
        )
        .into_ret()
        .u8()
            != 0
        {
            let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let item = e.mem.u32(item_slot);
            let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let named = e.mem.u32(item_slot);
            let name = typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(named + 0x18)
                )
            )
            .into_ret()
            .u32();
            let list = e.mem.u32(base + 0x44);
            let option = typed_call!(
                crate::interface::FAMILY,
                0x007b_3b80,
                crate::interface::operations::racesexmenu_query_list_item_template(
                    e,
                    crate::word_as(list),
                    crate::word_as(name),
                    crate::word_as(0x1cu32)
                )
            )
            .addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_3550,
                crate::cell_refs::extra_list::set_next(
                    e,
                    crate::word_as(option),
                    crate::word_as(item)
                )
            );
        }
        node = word_at_four(e, node);
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x007a_cb60,
            race_sex_menu_create_contents(Ptr<RaceSexMenu>, i32)
        ),
        entry!(
            0x007a_dce0,
            race_sex_menu_do_click(Ptr<RaceSexMenu>, i32, u32)
        ),
        entry!(0x007b_4b50, race_sex_menu_slider_release(Ptr<RaceSexMenu>)),
    ]
}
