//! The repair services menu (engine-fallout-interface's `repairservicesmenu`) native: the menu's constructor, class, destructor, creation, close,
//! the list's filter, init, compare and repair-all callbacks, the click, enter and leave handlers,
//! the item repair and the per-frame update.
//!
//! **Floats.** The menu runs on the main thread ([`Threads::Main`]). The exe's x87 steps are kept
//! as the helpers below do them: the translations and these natives must round at the same points,
//! so each `FLD`/`FSTP`/`FMUL`/`FDIV` is the same helper call with the same words.

use super::interface_cpp_p2::tile_set_int;
use super::interface_ranges::in_place;

/// The addresses this module does in place (their calls are left out of the differential tests).
pub const IN_PLACE: &[u32] = &[
    0x0040_1170, // a form's type
    0x0040_3df0, // a setting's text
    0x0040_3e20, // a setting's value address
    0x0040_fbe0, // the release build's empty error report
    0x0044_ddc0, // the word at +8
    0x0045_3a70, // the audio instance
    0x0048_3710, // an empty destructor
    0x004b_7210, // the manager singleton
    0x004b_e180, // an armor's damage threshold
    0x0055_9450, // the word at +0
    0x0058_6150, // the menus root tile
    0x0063_17a0, // a list node's item address
    0x0068_15c0, // a word's own address
    0x0072_6070, // the word at +4
    0x00a0_9030, // the menu by class
    0x00a1_c4a0, // the Menu base constructor
];
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::Ptr;

/// `RepairServicesMenu::pMe` and `pRepairVendor` (Xbox PDB statics): the open menu and the vendor
/// who repairs.
const SERVICES_MENU: u32 = 0x011d_a7f0;
const REPAIR_VENDOR: u32 = 0x011d_a7f4;
/// The trait ids the constructor looks up with `"_Title"`, `"_Value"`, `"_RepairCost"` and
/// `"_CanRepair"`.
const TITLE_TRAIT: u32 = 0x011d_a7e0;
const VALUE_TRAIT: u32 = 0x011d_a7e8;
const REPAIR_COST_TRAIT: u32 = 0x011d_a7e4;
const CAN_REPAIR_TRAIT: u32 = 0x011d_a7dc;
/// The menu's vtable and class number.
const SERVICES_MENU_VTABLE: u32 = 0x0107_5db4;
const SERVICES_MENU_CLASS: u32 = 0x422;
/// `RepairServicesMenu` fields (Xbox PDB names, the PC code's offsets): `lbRepairList` (+0x68),
/// `iRepairAllCost` (+0x98), `iVendorRepairSkill` (+0x9c).
const REPAIR_LIST: u32 = 0x68;
const REPAIR_ALL_COST: u32 = 0x98;
const VENDOR_REPAIR_SKILL: u32 = 0x9c;
/// The player.
const PLAYER: u32 = 0x011d_ea3c;

const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// The list box (`ListBox<ItemChange *>`) helpers: the current item (`007a1910`), the walk
/// (`007314c0`, `RET 0xc`), the fill from an inventory (`00719ef0`, `RET 0x18`).
const LIST_BOX_CURRENT_ITEM: u32 = 0x007a_1910;
const HAS_MOD_EFFECT_ACTIVE: u32 = 0x004b_da70;
const EXTRA_COMPARE_FOR_CONTAINER: u32 = 0x0041_26c0;
const GET_CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef20;
const WEAPON_GET_FORM_HEALTH: u32 = 0x004b_cf00;
const CALC_ARMOR_RATING: u32 = 0x0064_6360;
const CALC_WEAPON_DAMAGE_FOR_DISPLAY: u32 = 0x0064_50f0;
const ROUND_FLOAT: u32 = 0x004b_d510;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const GET_OBJECT_IN_LIST: u32 = 0x004b_fba0;
/// `BSAudio::QInstance`, `BSAudio::GetSoundHandleByName` (`RET 0xc`),
/// `BSSoundHandle::Play` (`RET 4`), the sound handle's destructor.
const AUDIO_GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
/// The game settings' string (`00403df0`) and value address (`00403e20`); the string
/// functions (`cdecl`): format (`00406d00`), copy (`00406d30`), append (`00406d50`),
/// `00408b20` (two strings compared).
const FORMAT: u32 = 0x0040_6d00;

/// `"_Title"`, `"_Value"`, `"_RepairCost"`, `"_CanRepair"`, the menu file, the null vendor
/// error, the creation failure message, the list template, two child names,
/// `"UIRepairWeapon"`, the failure sound `01073a94`, `"%"`, the percent format
/// `010734b0`, `"ENGLISH"`, `"--"`, the gold formats `01075f34` and `01070854`.
const TITLE_TEXT: u32 = 0x0106_ed20;
const VALUE_TEXT: u32 = 0x0106_ed18;
const REPAIR_COST_TEXT: u32 = 0x0107_5da0;
const CAN_REPAIR_TEXT: u32 = 0x0107_5d94;
const MENU_FILE_TEXT: u32 = 0x0107_5e9c;
const CREATION_FAILED_TEXT: u32 = 0x0107_5e40;
const LIST_TEMPLATE_TEXT: u32 = 0x0107_5e28;
const CHILD_TILE_A: u32 = 0x0107_5e14;
const CHILD_TILE_B: u32 = 0x0107_5dfc;
const REPAIR_SOUND_TEXT: u32 = 0x0107_5d38;
const FAIL_SOUND: u32 = 0x0107_3a94;
const PERCENT_TEXT: u32 = 0x0101_2320;
const PERCENT_FORMAT: u32 = 0x0107_34b0;
const ENGLISH_TEXT: u32 = 0x0101_8348;
const DASHES_TEXT: u32 = 0x0104_7008;
const GOLD_CAP_FORMAT: u32 = 0x0107_5f34;
const GOLD_FORMAT: u32 = 0x0107_0854;
/// The RTTI descriptors of the weapon cast (`01183108` to `01183998`).
const RTTI_SOURCE: u32 = 0x0118_3108;
const RTTI_WEAPON: u32 = 0x0118_3998;
/// `double`s: `0.0`, `0.5`, `0.6`, `10.0`, `100.0`, `255.0`; `float`s: `128.0`, `255.0`, the
/// rounding step `01017d00`.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const HALF_DOUBLE: u32 = 0x0101_1588;
const SIX_TENTHS_DOUBLE: u32 = 0x0102_90b8;
const TEN_DOUBLE: u32 = 0x0102_0758;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const TWO_FIFTY_FIVE_DOUBLE: u32 = 0x0101_e568;
const STACKING_TYPE_ONE: u32 = 0x0107_04f0;
const STACKING_TYPE_TWO: u32 = 0x0107_04e8;
const HALF_ALPHA_FLOAT: u32 = 0x0101_e704;
const FULL_ALPHA_FLOAT: u32 = 0x0102_3cd8;
const ROUND_STEP: u32 = 0x0101_7d00;
/// The game settings the menu shows or reads.
const LANGUAGE_SETTING: u32 = 0x011c_3cb4;
const TITLE_SETTING_A: u32 = 0x011d_32b8;
const TITLE_SETTING_B: u32 = 0x011d_37d4;
const CONDITION_TITLE_SETTING: u32 = 0x011d_4da4;
const TILE_5C_TITLE_SETTING: u32 = 0x011d_1f2c;
const TILE_64_TITLE_SETTING: u32 = 0x011d_35c4;
const WEAPON_TITLE_SETTING: u32 = 0x011d_2c7c;
const DAMAGED_ARMOR_TITLE_SETTING: u32 = 0x011d_396c;
const ARMOR_TITLE_SETTING: u32 = 0x011d_20c4;
const VENDOR_SKILL_LOW_SETTING: u32 = 0x011d_0ff0;
const VENDOR_SKILL_HIGH_SETTING: u32 = 0x011d_018c;
const VENDOR_LIMIT_FORMAT_SETTING: u32 = 0x011d_4ee8;
const COST_FORMAT_SETTING: u32 = 0x011d_3cf4;
const GOLD_CAP_SETTING: u32 = 0x011d_3a08;
const CAPS_LABEL_SETTING: u32 = 0x011d_25b0;
const SKILL_LABEL_SETTING: u32 = 0x011d_4030;
const TOTAL_FORMAT_SETTING: u32 = 0x011d_4780;

/// `InitFunc`'s, `FilterFunc`'s, the compare function's and `RepairAllFunc`'s addresses,
/// as the code passes them.
const INIT_FUNC: u32 = 0x007b_7920;
const FILTER_FUNC: u32 = 0x007b_7b40;
const REPAIR_COMPARE: u32 = 0x007b_7c40;
const REPAIR_ALL_FUNC: u32 = 0x007b_82c0;

/// The open menu.
fn services_me(e: &Engine) -> u32 {
    e.mem.u32(SERVICES_MENU)
}

/// The tile word at `offset` of the open menu.
fn services_tile(e: &Engine, offset: u32) -> u32 {
    e.mem.u32(services_me(e).wrapping_add(offset))
}

/// The item word of a list node, reached through `006815c0`.
fn services_node_item(e: &mut Engine, node: u32) -> u32 {
    let slot = node;
    e.mem.u32(slot)
}

/// Plays the named sound (`BSAudio::GetSoundHandleByName(QInstance, handle, name, 0x121)`,
/// `Play(0)`, the handle destroyed).
fn services_play_sound(e: &mut Engine, name: u32) {
    e.with_stack(0xc, |e, handle| {
        // `00453a70`: the audio instance, the word at `011f6d98`.
        let audio = e.mem.u32(in_place::AUDIO_INSTANCE);
        let found = e
            .call(
                AUDIO_GET_SOUND_HANDLE_BY_NAME,
                &args![audio, handle, name, 0x121u32],
            )
            .u32();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(found), crate::word_as(0u32))
        );
        // `00483710`, the handle's destructor, does nothing.
    });
}

/// The setting's string as trait `trait_id` of `tile`.
fn services_setting_text(e: &mut Engine, tile: u32, trait_id: u32, setting: u32) {
    let text = in_place::setting_text(e, setting);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(text),
            1u8
        )
    );
}

/// `FCOMP double 0.0; TEST AH,0x41; JNZ`: on only when strictly above (ordered).
fn services_above(value: f64, other: f64) -> bool {
    value.partial_cmp(&other) == Some(std::cmp::Ordering::Greater)
}

// Typed from 00754c00
pub fn repair_services_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    if (0..0x10).contains(&id) {
        e.mem
            .set_u32(this.addr().wrapping_add(0x28 + 4 * id as u32), tile);
    }
}

// Typed from 007b7400
/// `RepairServicesMenu::RepairServicesMenu` (Xbox PDB): the `Menu` base, the vtable `01075db4`,
/// the repair list (+0x68), the trait ids of `"_Title"`, `"_Value"`, `"_RepairCost"` and
/// `"_CanRepair"`, `iRepairAllCost` cleared. Returns `this`. The exception frame is not
/// translated.
pub fn repair_services_menu_repair_services_menu(e: &mut Engine, this: Ptr) -> Ptr {
    in_place::menu_base(e, this.addr());
    e.mem.set_u32(this.addr(), SERVICES_MENU_VTABLE);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_0810,
        crate::interface::barter_menu::list_box_item_change_list_box(
            e,
            crate::word_as(this.addr().wrapping_add(REPAIR_LIST))
        )
    );
    for (name, slot) in [
        (TITLE_TEXT, TITLE_TRAIT),
        (VALUE_TEXT, VALUE_TRAIT),
        (REPAIR_COST_TEXT, REPAIR_COST_TRAIT),
        (CAN_REPAIR_TEXT, CAN_REPAIR_TRAIT),
    ] {
        let id = u32::from_ne_bytes(
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1860,
                crate::dispatch::text_traits::lookup(e, crate::word_as(name))
            )
            .to_ne_bytes(),
        );
        e.set_global(slot, id);
    }
    e.mem.set_u32(this.addr().wrapping_add(REPAIR_ALL_COST), 0);
    this
}

// Typed from 007b74c0
/// `RepairServicesMenu::GetClass` (Xbox PDB): the class number `0x422`.
pub fn repair_services_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    SERVICES_MENU_CLASS
}

// Typed from 007b74d0
pub fn repair_services_menu_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(super::FAMILY, 0x007b_7500, fn_007b7500(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 007b7500
/// The `RepairServicesMenu` destructor (unnamed in the engine map): the vtable, `pMe` cleared,
/// the repair list destroyed and the `Menu` destructor. The exception frame is not translated.
pub fn fn_007b7500(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SERVICES_MENU_VTABLE);
    e.set_global(SERVICES_MENU, 0u32);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_08e0,
        crate::interface::barter_menu::fn_007308e0(
            e,
            crate::word_as(this.addr().wrapping_add(REPAIR_LIST))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
}

// Typed from 007b7570
pub fn repair_services_menu_create(e: &mut Engine, vendor: u32) -> u32 {
    if vendor == 0 {
        // The release build's error report (`0040fbe0`) does nothing, so it is done in place.
        return 0;
    }
    let interface = in_place::manager(e);
    let class = typed_call!(super::FAMILY, 0x007b_7890, fn_007b7890(e));
    let old = in_place::menu_by_class(e, class as i32);
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    let reader = in_place::menus_root(e, interface);
    let root = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(reader),
            crate::word_as(MENU_FILE_TEXT)
        )
    )
    .addr();
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(root))
    )
    .addr();
    e.set_global(SERVICES_MENU, menu);
    if services_me(e) != 0 {
        let class = e.vcall(services_me(e), 0x34, &args![]).u32();
        if class == typed_call!(super::FAMILY, 0x007b_7890, fn_007b7890(e)) {
            return finish_services_create(e, root, vendor);
        }
    }
    if services_me(e) != 0 && e.mem.u32(services_me(e).wrapping_add(4)) != 0 && services_me(e) != 0
    {
        let menu = services_me(e);
        e.vcall(menu, 0, &args![1u32]);
    }
    0
}

/// The part of [`repair_services_menu_create`] after the menu of the class was read.
fn finish_services_create(e: &mut Engine, root: u32, vendor: u32) -> u32 {
    let menu = services_me(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc70,
        crate::dispatch::menu_archive::set_tile(
            e,
            crate::word_as(menu),
            crate::word_as(root),
            crate::word_as(0u32)
        );
        words menu, root, 0u32
    );
    if !typed_call!(
        super::FAMILY,
        0x007b_78a0,
        fn_007b78a0(e, Ptr::new(services_me(e)))
    ) {
        e.call(PRINT_MESSAGE, &args![CREATION_FAILED_TEXT]);
        return 0;
    }
    // `FCOMP double; TEST AH,0x44`: equal (and ordered) to either stacking type.
    let kind = f64::from(typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(root), crate::word_as(0xfa7u32))
    ));
    let matches = kind == e.global::<f64>(STACKING_TYPE_ONE) || {
        let again = f64::from(typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(root), crate::word_as(0xfa7u32))
        ));
        again == e.global::<f64>(STACKING_TYPE_TWO)
    };
    if matches {
        let depth = f64::from(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        ));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(root),
                crate::word_as(0xfadu32),
                crate::word_as(x87_store32(depth)),
                1u8
            )
        );
    }
    for offset in [0x40u32, 0x54] {
        let value_trait = e.mem.u32(VALUE_TRAIT);
        let tile = services_tile(e, offset);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1290,
            crate::dispatch::tile::poke(
                e,
                crate::word_as(tile),
                crate::word_as(value_trait),
                crate::word_as(1.0f32.to_bits())
            )
        );
    }
    e.set_global(REPAIR_VENDOR, vendor);
    let skill = e
        .call(GET_CLAMPED_ACTOR_VALUE, &args![vendor + 0xa4, 0x27u32])
        .u32();
    let menu = services_me(e);
    e.mem.set_u32(menu.wrapping_add(VENDOR_REPAIR_SKILL), skill);
    let container = services_tile(e, 0x30);
    let list = services_me(e).wrapping_add(REPAIR_LIST);
    typed_call!(
        crate::interface::FAMILY,
        0x0075_a0d0,
        crate::interface::methods::list_box_unsigned_int_initialize(
            e,
            crate::word_as(list),
            crate::word_as(container),
            crate::word_as(LIST_TEMPLATE_TEXT)
        )
    );
    let menu = services_me(e);
    typed_call!(
        super::FAMILY,
        0x007b_8b30,
        repair_services_menu_update(e, Ptr::new(menu))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0076_3ff0,
        crate::interface::operations::dialog_menu_service_start(e)
    );
    let language = in_place::setting_text(e, LANGUAGE_SETTING);
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_8b20,
        crate::dispatch::forward::forward_strcmp(
            e,
            crate::word_as(language),
            crate::word_as(ENGLISH_TEXT)
        )
    ))
    .u32()
        != 0
    {
        for (child, setting) in [
            (CHILD_TILE_A, TITLE_SETTING_A),
            (CHILD_TILE_B, TITLE_SETTING_B),
        ] {
            let text = in_place::setting_text(e, setting);
            let title = e.mem.u32(TITLE_TRAIT);
            let tile = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3da0,
                crate::dispatch::tile::child_by_name(
                    e,
                    crate::word_as(root),
                    crate::word_as(child)
                )
            )
            .addr();
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(tile),
                    crate::word_as(title),
                    crate::word_as(text),
                    1u8
                )
            );
        }
        for offset in [0x3cu32, 0x50] {
            let text = in_place::setting_text(e, CONDITION_TITLE_SETTING);
            let title = e.mem.u32(TITLE_TRAIT);
            let tile = services_tile(e, offset);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(tile),
                    crate::word_as(title),
                    crate::word_as(text),
                    1u8
                )
            );
        }
        for (offset, setting) in [
            (0x5cu32, TILE_5C_TITLE_SETTING),
            (0x64, TILE_64_TITLE_SETTING),
        ] {
            let text = in_place::setting_text(e, setting);
            let tile = services_tile(e, offset);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfc4u32),
                    crate::word_as(text),
                    1u8
                )
            );
        }
    }
    let menu = services_me(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc20,
        crate::dispatch::menu_archive::prepare_visibility(
            e,
            crate::word_as(menu),
            crate::word_as(0u32)
        );
        words menu, 0u32
    );
    root
}

// Typed from 007b7890
/// The menu class number `0x422`, without an object (no `this`).
pub fn fn_007b7890(_e: &mut Engine) -> u32 {
    SERVICES_MENU_CLASS
}

// Typed from 007b78a0
/// Whether all sixteen tiles of `pTiles` are set.
pub fn fn_007b78a0(e: &mut Engine, this: Ptr) -> bool {
    (0..0x10).all(|i| e.mem.u32(this.addr().wrapping_add(0x28 + 4 * i)) != 0)
}

// Typed from 007b78e0
pub fn repair_services_menu_close(e: &mut Engine) {
    let topic = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_a2d0,
        crate::forms::record_values::tes_topic_get_topic(
            e,
            crate::word_as(5u32),
            crate::word_as(5u32)
        )
    ))
    .u32();
    typed_call!(
        crate::interface::FAMILY,
        0x0076_40a0,
        crate::interface::framed::dialog_menu_service_end(e, crate::word_as(topic))
    );
    let tile = services_tile(e, 4);
    tile_set_int(e, tile, 0x1772, 1);
    let menu = services_me(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_d910,
        crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(menu))
    );
}

/// The tile of a tile list's element: `*006317a0(list, index)`.
fn list_element_tile(e: &mut Engine, _list: u32, index: u32) -> u32 {
    let slot = in_place::node_item_slot(e, index);
    e.mem.u32(slot)
}

// Typed from 007b7920
pub fn repair_services_menu_init_func(e: &mut Engine, tile: u32, item: u32) {
    if tile == 0 || item == 0 {
        return;
    }
    let form = e.mem.u32(item.wrapping_add(8));
    let price = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e8a0,
        crate::forms::inventory_updates::tes_value_form_get_form_value(e, crate::word_as(form))
    );
    let price = x87_store32(f64::from(price));
    let health = x87_store32(f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(item),
            crate::word_as(1u32)
        )
    )));
    let skill = services_tile(e, VENDOR_REPAIR_SKILL);
    let cost = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x00648230,
        crate::forms::forms_016::game_play_formulas_get_repair_cost(
            e,
            crate::word_as(skill),
            crate::word_as(health),
            crate::word_as(price)
        )
    );
    let player = e.mem.u32(PLAYER);
    let affordable = cost > 0
        && cost
            <= engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai::FAMILY,
                0x0089_1d70,
                crate::ai::actor_p3::actor_get_gold_amount(e, crate::word_as(player))
            ))
            .i32();
    let alpha = x87_quiet_bits(e.mem.u32(if affordable {
        FULL_ALPHA_FLOAT
    } else {
        HALF_ALPHA_FLOAT
    }));
    tile_set_int(e, tile, 0xfaa, 0x11);
    let cost_trait = e.mem.u32(REPAIR_COST_TRAIT);
    tile_set_int(e, tile, cost_trait, super::bits(cost));
    let menu = services_me(e);
    let total = e
        .mem
        .u32(menu.wrapping_add(REPAIR_ALL_COST))
        .wrapping_add(super::bits(cost));
    let menu = services_me(e);
    e.mem.set_u32(menu.wrapping_add(REPAIR_ALL_COST), total);
    let index = e.mem.u32(tile.wrapping_add(4).wrapping_add(4));
    let target = list_element_tile(e, tile.wrapping_add(4), index);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(target),
            crate::word_as(0xfa9u32),
            crate::word_as(alpha),
            1u8
        )
    );
    let child = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3eb0,
        crate::dispatch::tile_graph::get_child_by_id(
            e,
            crate::word_as(tile),
            crate::word_as(0x12u32)
        )
    )
    .addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(child),
            crate::word_as(0xfa9u32),
            crate::word_as(alpha),
            1u8
        )
    );
    let index = e.mem.u32(tile.wrapping_add(4));
    let target = list_element_tile(e, tile.wrapping_add(4), index);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(target),
            crate::word_as(0xfa9u32),
            crate::word_as(alpha),
            1u8
        )
    );
    let position = f64::from(typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(0xfacu32))
    ));
    let zero: f64 = e.global(ZERO_DOUBLE);
    // `FCOMP double 0.0; TEST AH,1; JNZ`: hidden when below `0.0` or NaN.
    let shown = !matches!(
        position.partial_cmp(&zero),
        Some(std::cmp::Ordering::Less) | None
    );
    tile_set_int(e, tile, 0xfa3, u32::from(shown));
    let health = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(item),
            crate::word_as(1u32)
        )
    ));
    let factor: f64 = e.global(SIX_TENTHS_DOUBLE);
    let bar = x87_store32(x87_mul(health, factor));
    let child = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3eb0,
        crate::dispatch::tile_graph::get_child_by_id(
            e,
            crate::word_as(tile),
            crate::word_as(0x12u32)
        )
    )
    .addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(child),
            crate::word_as(0xfb1u32),
            crate::word_as(x87_quiet_bits(bar)),
            1u8
        )
    );
    // `FCOMP double 255.0; TEST AH,0x44; JP`: equal (and ordered).
    let full = x87_load32(alpha) == e.global::<f64>(TWO_FIFTY_FIVE_DOUBLE);
    let can_repair = e.mem.u32(CAN_REPAIR_TRAIT);
    tile_set_int(e, tile, can_repair, u32::from(full));
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_ddd0,
        crate::forms::record_streams::item_change_get_worn(
            e,
            crate::word_as(item),
            crate::word_as(0u32)
        )
    ) {
        let index = e.mem.u32(tile.wrapping_add(4));
        let target = list_element_tile(e, tile.wrapping_add(4), index);
        tile_set_int(e, target, 0xfa3, 1);
    }
}

// Typed from 007b7b40
pub fn repair_services_menu_filter_func(e: &mut Engine, item: u32) -> bool {
    let form = e.mem.u32(item.wrapping_add(8));
    let biped = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_0db0,
        crate::forms::biped::model_of(e, crate::word_as(form))
    )
    .addr();
    if form == 0 {
        return true;
    }
    if biped != 0
        && !typed_call!(
            crate::forms::FAMILY,
            0x0048_0d90,
            crate::forms::fields::tes_biped_model_form_get_playable(e, crate::word_as(biped))
        )
    {
        return true;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_1f10,
        crate::forms::methods::tes_container_is_gold(e, crate::word_as(form))
    ) {
        return true;
    }
    if e.vcall(form, 0x94, &args![]).bool() {
        return true;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_72e0,
        crate::forms::record_loaders::health_component(e, crate::word_as(form))
    ) == 0
    {
        return true;
    }
    let health = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(item),
            crate::word_as(1u32)
        )
    ));
    let value = in_place::setting_value_address(e, VENDOR_SKILL_HIGH_SETTING);
    let ten: f64 = e.global(TEN_DOUBLE);
    let limit = x87_mul(x87_m32(e.mem.u32(value)), ten);
    // `FCOMP double; TEST AH,0x41; JNP`: left out when the limit is at or below the health
    // (ordered).
    if limit <= health {
        return true;
    }
    if in_place::form_type(e, form) != 0x18 {
        return false;
    }
    let zero: f64 = e.global(ZERO_DOUBLE);
    let base = typed_call!(crate::forms::FAMILY, 0x004b_e060, crate::forms::operations::inventorychanges_query(e, crate::word_as(form)); registers form).f64();
    if !matches!(
        base.partial_cmp(&zero),
        Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
    ) {
        return false;
    }
    let damaged = in_place::armor_damage_threshold(e, form);
    damaged <= zero
}

// Typed from 007b7c40
#[allow(clippy::if_same_then_else)]
pub fn fn_007b7c40(e: &mut Engine, first: u32, second: u32) -> i32 {
    let trait_id = e.mem.u32(CAN_REPAIR_TRAIT);
    let tile = e.mem.u32(first);
    let first_blocked = !typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(trait_id))
    );
    let trait_id = e.mem.u32(CAN_REPAIR_TRAIT);
    let tile = e.mem.u32(second);
    let second_blocked = !typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(trait_id))
    );
    let mut order = 0i32;
    if first_blocked && !second_blocked {
        order = 1;
    } else if !first_blocked && second_blocked {
        order = -1;
    } else {
        let first_item = e.mem.u32(first.wrapping_add(4));
        let second_item = e.mem.u32(second.wrapping_add(4));
        let a = f64::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_cdb0,
            crate::forms::component_queries::item_change_get_item_health(
                e,
                crate::word_as(first_item),
                crate::word_as(0u32)
            )
        ));
        let b = f64::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_cdb0,
            crate::forms::component_queries::item_change_get_item_health(
                e,
                crate::word_as(second_item),
                crate::word_as(0u32)
            )
        ));
        if b > a {
            order = 1;
        } else {
            let a = f64::from(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_cdb0,
                crate::forms::component_queries::item_change_get_item_health(
                    e,
                    crate::word_as(first_item),
                    crate::word_as(0u32)
                )
            ));
            let b = f64::from(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_cdb0,
                crate::forms::component_queries::item_change_get_item_health(
                    e,
                    crate::word_as(second_item),
                    crate::word_as(0u32)
                )
            ));
            if b < a {
                order = -1;
            } else if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_ddd0,
                crate::forms::record_streams::item_change_get_worn(
                    e,
                    crate::word_as(first_item),
                    crate::word_as(0u32)
                )
            ) {
                order = -1;
            } else if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_ddd0,
                crate::forms::record_streams::item_change_get_worn(
                    e,
                    crate::word_as(second_item),
                    crate::word_as(0u32)
                )
            ) {
                order = 1;
            }
        }
    }
    if first_blocked && second_blocked {
        order = order.wrapping_neg();
    }
    order
}

// Typed from 007b7d80
/// `RepairServicesMenu::DoClick` (Xbox PDB; `RET 8`: id, tile; without a tile an id below 16
/// takes `pTiles[id]`). Id 0x11: when the tile can be repaired, repairs the list's current item,
/// pays its cost to the vendor, plays `"UIRepairWeapon"` and updates; else plays the failure
/// sound. Id 0xe repairs every item (`RepairAllFunc` over the list), pays `iRepairAllCost`, plays
/// `"UIRepairWeapon"` and updates. Id 0xf closes the menu. The exception frame is not
/// translated.
pub fn repair_services_menu_do_click(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    let tile = if tile == 0 && (0..0x10).contains(&id) {
        e.mem.u32(this.addr().wrapping_add(0x28 + 4 * id as u32))
    } else {
        tile
    };
    let base = this.addr();
    match id {
        0x11 => {
            let trait_id = e.mem.u32(CAN_REPAIR_TRAIT);
            if typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1230,
                crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(trait_id))
            ) {
                let item = e
                    .call(
                        LIST_BOX_CURRENT_ITEM,
                        &args![base.wrapping_add(REPAIR_LIST)],
                    )
                    .u32();
                typed_call!(
                    super::FAMILY,
                    0x007b_7f70,
                    repair_services_menu_repair_item(e, this, item)
                );
                let cost_trait = e.mem.u32(REPAIR_COST_TRAIT);
                let cost = f64::from(typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(tile),
                        crate::word_as(cost_trait)
                    )
                ));
                let cost = engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_62c0,
                    crate::crt::math::ftol2_sse(e, cost)
                ))
                .u32();
                let player = e.mem.u32(PLAYER);
                let vendor = e.mem.u32(REPAIR_VENDOR);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0089_24e0,
                    crate::ai::actor_p3::actor_pay_gold_to_actor(
                        e,
                        crate::word_as(player),
                        crate::word_as(vendor),
                        crate::word_as(cost)
                    )
                );
                services_play_sound(e, REPAIR_SOUND_TEXT);
                update_keeping_scroll(e, this);
            } else {
                services_play_sound(e, FAIL_SOUND);
            }
        }
        0xe => {
            typed_call!(
                crate::interface::FAMILY,
                0x0073_14c0,
                crate::interface::barter_menu::fn_007314c0(
                    e,
                    crate::word_as(base.wrapping_add(REPAIR_LIST)),
                    crate::word_as(REPAIR_ALL_FUNC),
                    crate::word_as(0u32),
                    crate::word_as(0x7fff_ffffu32)
                )
            );
            let cost = e.mem.u32(base.wrapping_add(REPAIR_ALL_COST));
            let player = e.mem.u32(PLAYER);
            let vendor = e.mem.u32(REPAIR_VENDOR);
            typed_call!(
                crate::ai::FAMILY,
                0x0089_24e0,
                crate::ai::actor_p3::actor_pay_gold_to_actor(
                    e,
                    crate::word_as(player),
                    crate::word_as(vendor),
                    crate::word_as(cost)
                )
            );
            services_play_sound(e, REPAIR_SOUND_TEXT);
            update_keeping_scroll(e, this);
        }
        0xf => typed_call!(super::FAMILY, 0x007b_78e0, repair_services_menu_close(e)),
        _ => {}
    }
}

/// `DoClick`'s `RepairServicesMenu::Update` after Repair (`0x7B7E86`) and Repair All
/// (`0x7B7F4E`).
fn update_keeping_scroll(e: &mut Engine, this: Ptr) {
    typed_call!(
        super::FAMILY,
        0x007b_8b30,
        repair_services_menu_update(e, this)
    );
}

/// The repaired condition the vendor reaches: `0040ebd0((setting 011d0ff0 + (setting 011d018c -
/// setting 011d0ff0) * iVendorRepairSkill / 100) / 10, 1.0)`, as a `float`.
fn vendor_fraction(e: &mut Engine, this: Ptr) -> u32 {
    let low = in_place::setting_value_address(e, VENDOR_SKILL_LOW_SETTING);
    let high = in_place::setting_value_address(e, VENDOR_SKILL_HIGH_SETTING);
    let again = in_place::setting_value_address(e, VENDOR_SKILL_LOW_SETTING);
    let range = x87_sub(x87_m32(e.mem.u32(high)), x87_m32(e.mem.u32(again)));
    let skill = e.mem.u32(this.addr().wrapping_add(VENDOR_REPAIR_SKILL)) as i32;
    let hundred: f64 = e.global(HUNDRED_DOUBLE);
    let share = x87_div(f64::from(skill), hundred);
    let level = x87_store32(x87_add(x87_mul(range, share), x87_m32(e.mem.u32(low))));
    let ten: f64 = e.global(TEN_DOUBLE);
    let scaled = x87_store32(x87_div(x87_load32(level), ten));
    // `0040ebd0`, the smaller of two floats: `b` unless it is above `a` (so `b` for a NaN).
    let a = f32::from_bits(x87_quiet_bits(scaled));
    let b = 1.0f32;
    let limited = if b > a { a } else { b };
    x87_store32(f64::from(limited))
}

// Typed from 007b7f70
/// `RepairServicesMenu::RepairItem` (Xbox PDB; `RET 4`: the `ItemChange`): the vendor's
/// repaired condition fraction times the item's full health (a weapon's `GetFormHealth` with
/// its mod effect 10, else `TESHealthForm::GetFormHealth`); a new extra data list (a copy of
/// the item's first, count 1, that health), the old list's count lowered. A matching stack in
/// the player's inventory entry gets one more (the walk stops at a scripted armour); otherwise
/// the new list goes into the entry's lists, or (a single item) the old list takes the new
/// health. The new list is deleted when a stack took it or for a single item; a single item's
/// old list is removed from the entry when a stack took it. The exception frame is not
/// translated.
pub fn repair_services_menu_repair_item(e: &mut Engine, this: Ptr, item: u32) {
    let mut fraction = vendor_fraction(e, this);
    // The seam at this read (`0x007B800E`, ADR-0016): the script extender's OnRepair, the item
    // a vendor repairs.
    e.site(0x007b_800e, &[item]);
    let form = e.mem.u32(item.wrapping_add(8));
    let weapon = e
        .call(
            RT_DYNAMIC_CAST,
            &args![form, 0u32, RTTI_SOURCE, RTTI_WEAPON, 0u32],
        )
        .u32();
    if weapon != 0 {
        let effect = e.call(HAS_MOD_EFFECT_ACTIVE, &args![item, 0xau32]).u8();
        let health = e
            .call(WEAPON_GET_FORM_HEALTH, &args![weapon, u32::from(effect)])
            .i32();
        fraction = x87_store32(x87_mul(f64::from(health), x87_m32(fraction)));
    } else {
        let form = e.mem.u32(item.wrapping_add(8));
        let health = typed_call!(
            crate::forms::FAMILY,
            0x0048_73d0,
            crate::forms::methods::tes_health_form_get_form_health(e, crate::word_as(form))
        );
        fraction = x87_store32(x87_mul(f64::from(health), x87_m32(fraction)));
    }
    let form = e.mem.u32(item.wrapping_add(8));
    let player = e.mem.u32(PLAYER);
    let changes = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(player)
        )
    );
    let entry = e
        .call(GET_OBJECT_IN_LIST, &args![changes, form, 1u32, 0u32])
        .u32();
    let old = if e.mem.u32(item) != 0 {
        let lists = e.mem.u32(item);
        services_node_item(e, lists)
    } else {
        0
    };
    e.with_stack(8, |e, locals| {
        let new_slot = locals.addr();
        let old_slot = locals.addr().wrapping_add(4);
        e.mem.set_u32(old_slot, old);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x20u32)
        )
        .addr();
        let list = if block != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0041_0360,
                crate::cell_refs::extra_list::data_list_new(e, crate::word_as(block))
            )
        } else {
            0
        };
        e.mem.set_u32(new_slot, list);
        let count = super::stack_count(e, old);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_2380,
            crate::extra_data::copy::duplicate_for_container(
                e,
                crate::word_as(list),
                crate::word_as(old)
            )
        );
        super::set_stack_count(e, list, 1);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_9970,
            crate::extra_data::access::set_health(
                e,
                crate::word_as(list),
                crate::word_as(x87_quiet_bits(fraction))
            )
        );
        if count > 1 {
            super::set_stack_count(e, old, count - 1);
        }
        let mut stacked = false;
        let mut node = e.mem.u32(entry);
        while node != 0 && services_node_item(e, node) != 0 {
            let form = e.mem.u32(item.wrapping_add(8));
            if in_place::form_type(e, form) == 0x18
                && engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_de40,
                    crate::forms::record_streams::item_change_get_script(e, crate::word_as(item))
                ) != 0
            {
                break;
            }
            let other = services_node_item(e, node);
            if !e
                .call(EXTRA_COMPARE_FOR_CONTAINER, &args![other, list, 1u32, 0u32])
                .bool()
            {
                let other = services_node_item(e, node);
                if !e
                    .call(EXTRA_COMPARE_FOR_CONTAINER, &args![list, other, 1u32, 0u32])
                    .bool()
                {
                    let other = services_node_item(e, node);
                    let other_count = super::stack_count(e, other);
                    let other = services_node_item(e, node);
                    super::set_stack_count(e, other, other_count + 1);
                    stacked = true;
                }
            }
            node = e.mem.u32(node.wrapping_add(4));
        }
        if !stacked {
            if count > 1 {
                let lists = e.mem.u32(entry);
                crate::forms::unplaced_a_005::prepend(e, lists, new_slot);
            } else {
                let old = e.mem.u32(old_slot);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_9970,
                    crate::extra_data::access::set_health(
                        e,
                        crate::word_as(old),
                        crate::word_as(x87_quiet_bits(fraction))
                    )
                );
            }
        } else if count == 1 {
            let lists = e.mem.u32(entry);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(lists),
                    crate::word_as(old_slot)
                )
            );
        }
        if stacked || count == 1 {
            let list = e.mem.u32(new_slot);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_9f80,
                crate::extra_data::access::set_script_locals(e, crate::word_as(list), 0u32)
            );
            let list = e.mem.u32(new_slot);
            if list != 0 {
                e.vcall(list, 0, &args![1u32]);
            }
        }
    });
}

// Typed from 007b82c0
pub fn repair_services_menu_repair_all_func(e: &mut Engine, tile: u32, item: u32) {
    let trait_id = e.mem.u32(CAN_REPAIR_TRAIT);
    if typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(trait_id))
    ) {
        let menu = services_me(e);
        typed_call!(
            super::FAMILY,
            0x007b_7f70,
            repair_services_menu_repair_item(e, Ptr::new(menu), item)
        );
    }
}

/// `DoEnter`'s weapon or armour line for the condition `fraction` in the tile at `offset`
/// (of `this` for a weapon, of `pMe` for armour; `buffer` takes `"--"`).
fn show_item_line(e: &mut Engine, this: Ptr, item: u32, fraction: u32, offset: u32, buffer: Ptr) {
    let form = e.mem.u32(item.wrapping_add(8));
    if in_place::form_type(e, form) == 0x28 {
        let title = e.mem.u32(TITLE_TRAIT);
        let tile = e.mem.u32(this.addr().wrapping_add(offset));
        services_setting_text(e, tile, title, WEAPON_TITLE_SETTING);
        let form = e.mem.u32(item.wrapping_add(8));
        let damage = e
            .call(
                CALC_WEAPON_DAMAGE_FOR_DISPLAY,
                &args![form, x87_quiet_bits(fraction), item, 0u32],
            )
            .f64();
        let rounded = e
            .call(ROUND_FLOAT, &args![x87_store32(damage), 1.0f32.to_bits()])
            .f64();
        let whole = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, rounded)
        ))
        .u32();
        let value_trait = e.mem.u32(VALUE_TRAIT);
        let tile = e.mem.u32(this.addr().wrapping_add(offset));
        tile_set_int(e, tile, value_trait, whole);
        return;
    }
    let form = e.mem.u32(item.wrapping_add(8));
    if in_place::form_type(e, form) != 0x18 {
        return;
    }
    let form = e.mem.u32(item.wrapping_add(8));
    let base = typed_call!(crate::forms::FAMILY, 0x004b_e060, crate::forms::operations::inventorychanges_query(e, crate::word_as(form)); registers form).f64();
    let base = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, base)
    ))
    .u32();
    let base = x87_store32(
        e.call(CALC_ARMOR_RATING, &args![base, x87_quiet_bits(fraction)])
            .f64(),
    );
    let form = e.mem.u32(item.wrapping_add(8));
    let damaged = in_place::armor_damage_threshold(e, form);
    let damaged = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, damaged)
    ))
    .u32();
    let damaged = x87_store32(
        e.call(CALC_ARMOR_RATING, &args![damaged, x87_quiet_bits(fraction)])
            .f64(),
    );
    let zero: f64 = e.global(ZERO_DOUBLE);
    let chosen = if services_above(x87_load32(damaged), zero) {
        Some((DAMAGED_ARMOR_TITLE_SETTING, damaged))
    } else if services_above(x87_load32(base), zero) {
        Some((ARMOR_TITLE_SETTING, base))
    } else {
        None
    };
    match chosen {
        Some((setting, bits)) => {
            let title = e.mem.u32(TITLE_TRAIT);
            let tile = services_tile(e, offset);
            services_setting_text(e, tile, title, setting);
            let whole = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, x87_load32(bits))
            ))
            .u32();
            let value_trait = e.mem.u32(VALUE_TRAIT);
            let tile = services_tile(e, offset);
            tile_set_int(e, tile, value_trait, whole);
        }
        None => {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(buffer),
                    0x80u32,
                    crate::word_as(DASHES_TEXT)
                )
            );
            let title = e.mem.u32(TITLE_TRAIT);
            let tile = services_tile(e, offset);
            services_setting_text(e, tile, title, ARMOR_TITLE_SETTING);
            let value_trait = e.mem.u32(VALUE_TRAIT);
            let tile = services_tile(e, offset);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(tile),
                    crate::word_as(value_trait),
                    crate::word_as(buffer),
                    1u8
                )
            );
        }
    }
}

// Typed from 007b82f0
/// `RepairServicesMenu::DoEnter` (Xbox PDB; `RET 8`: id, tile). Only id 0x11: for the list's
/// current item, enables the repair button (`0xfaf` of +0x5c) as `"_CanRepair"` says, shows the
/// item's icon and its condition with the weapon's damage or the armour's ratings in the tiles
/// from +0x3c. When the vendor's condition (rounded with `01017d00`) is not above the item's,
/// shows the setting `011d4ee8` message with the vendor's limit and hides +0x50. Otherwise shows
/// the vendor's condition and the line at it from +0x50, the gains in percent (+0x44) and value
/// (+0x48), the cost (setting `011d3cf4`, +0x58) and its alpha. The /GS security cookie check
/// is not translated.
pub fn repair_services_menu_do_enter(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    if id != 0x11 {
        return;
    }
    let base = this.addr();
    let item = e
        .call(
            LIST_BOX_CURRENT_ITEM,
            &args![base.wrapping_add(REPAIR_LIST)],
        )
        .u32();
    let can_repair = e.mem.u32(CAN_REPAIR_TRAIT);
    let enabled = u8::from(typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(can_repair))
    ));
    let button = e.mem.u32(base.wrapping_add(0x5c));
    tile_set_int(e, button, 0xfaf, u32::from(enabled));
    let tile38 = e.mem.u32(base.wrapping_add(0x38));
    tile_set_int(e, tile38, 0xfa3, 1);
    let icon = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_e200,
        crate::forms::component_queries::item_change_get_icon_one(
            e,
            crate::word_as(item),
            crate::word_as(0u32)
        )
    );
    let tile34 = e.mem.u32(base.wrapping_add(0x34));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile34),
            crate::word_as(0xfccu32),
            crate::word_as(icon),
            1u8
        )
    );
    let tile34 = e.mem.u32(base.wrapping_add(0x34));
    tile_set_int(e, tile34, 0xfa3, 1);
    let health = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(item),
            crate::word_as(1u32)
        )
    ));
    let hundred: f64 = e.global(HUNDRED_DOUBLE);
    let condition = x87_store32(x87_div(health, hundred));
    let tile3c = e.mem.u32(base.wrapping_add(0x3c));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(tile3c),
            crate::word_as(0x1004u32),
            crate::word_as(x87_quiet_bits(condition)),
            1u8
        )
    );
    e.with_stack(0x80, |e, buffer| {
        show_item_line(e, this, item, condition, 0x40, buffer);
    });
    let fraction = vendor_fraction(e, this);
    let step = x87_quiet_bits(e.mem.u32(ROUND_STEP));
    let vendor_level = e
        .call(ROUND_FLOAT, &args![x87_quiet_bits(fraction), step])
        .f64();
    let step = x87_quiet_bits(e.mem.u32(ROUND_STEP));
    let item_level = e
        .call(ROUND_FLOAT, &args![x87_quiet_bits(condition), step])
        .f64();
    // `FCOMP double; TEST AH,1; JNZ`: repairs only when the item's rounded condition is below
    // the vendor's (or unordered).
    if !matches!(
        item_level.partial_cmp(&vendor_level),
        Some(std::cmp::Ordering::Less) | None
    ) {
        e.with_stack(0x40, |e, message| {
            let hundred: f64 = e.global(HUNDRED_DOUBLE);
            let limit = x87_mul(x87_load32(fraction), hundred).to_bits();
            let (limit_low, limit_high) = crate::crt::words(limit);
            let format = in_place::setting_text(e, VENDOR_LIMIT_FORMAT_SETTING);
            e.call(
                FORMAT,
                &args![
                    message,
                    0x40u32,
                    format,
                    limit_low,
                    limit_high,
                    PERCENT_TEXT
                ],
            );
            let tile = e.mem.u32(base.wrapping_add(0x4c));
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfc4u32),
                    crate::word_as(message),
                    1u8
                )
            );
        });
        let tile50 = e.mem.u32(base.wrapping_add(0x50));
        tile_set_int(e, tile50, 0xfa3, 0);
        return;
    }
    let tile50 = e.mem.u32(base.wrapping_add(0x50));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(tile50),
            crate::word_as(0x1004u32),
            crate::word_as(x87_quiet_bits(fraction)),
            1u8
        )
    );
    let tile50 = e.mem.u32(base.wrapping_add(0x50));
    tile_set_int(e, tile50, 0xfa3, 1);
    e.with_stack(0x80, |e, buffer| {
        show_item_line(e, this, item, fraction, 0x54, buffer);
    });
    let tile50 = e.mem.u32(base.wrapping_add(0x50));
    let after = f64::from(typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile50), crate::word_as(0x1004u32))
    ));
    let tile3c = e.mem.u32(base.wrapping_add(0x3c));
    let before = f64::from(typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile3c), crate::word_as(0x1004u32))
    ));
    let condition_gain = x87_store32(x87_mul(x87_sub(after, before), hundred));
    let value_trait = e.mem.u32(VALUE_TRAIT);
    let tile54 = e.mem.u32(base.wrapping_add(0x54));
    let after = f64::from(typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile54), crate::word_as(value_trait))
    ));
    let value_trait = e.mem.u32(VALUE_TRAIT);
    let tile40 = e.mem.u32(base.wrapping_add(0x40));
    let before = f64::from(typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile40), crate::word_as(value_trait))
    ));
    let value_gain = x87_store32(x87_sub(after, before));
    let condition_gain = x87_store32(f64::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(
            e,
            crate::word_as(0.0f32.to_bits()),
            crate::word_as(x87_quiet_bits(condition_gain))
        )
    )));
    let value_gain = x87_store32(f64::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(
            e,
            crate::word_as(0.0f32.to_bits()),
            crate::word_as(x87_quiet_bits(value_gain))
        )
    )));
    let half: f64 = e.global(HALF_DOUBLE);
    e.with_stack(0x40, |e, text| {
        let whole = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, x87_add(x87_load32(condition_gain), half))
        ))
        .u32();
        e.call(FORMAT, &args![text, 0x40u32, PERCENT_FORMAT, whole]);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(text),
                0x40u32,
                crate::word_as(PERCENT_TEXT)
            )
        );
        let tile44 = e.mem.u32(base.wrapping_add(0x44));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile44),
                crate::word_as(0xfc4u32),
                crate::word_as(text),
                1u8
            )
        );
        let whole = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, x87_add(x87_load32(value_gain), half))
        ))
        .u32();
        e.call(FORMAT, &args![text, 0x40u32, PERCENT_FORMAT, whole]);
        let tile48 = e.mem.u32(base.wrapping_add(0x48));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile48),
                crate::word_as(0xfc4u32),
                crate::word_as(text),
                1u8
            )
        );
    });
    let cost_trait = e.mem.u32(REPAIR_COST_TRAIT);
    let cost = f64::from(typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(cost_trait))
    ));
    let cost = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, cost)
    ))
    .u32();
    e.with_stack(0x40, |e, text| {
        let format = in_place::setting_text(e, COST_FORMAT_SETTING);
        e.call(FORMAT, &args![text, 0x40u32, format, cost]);
        let tile58 = e.mem.u32(base.wrapping_add(0x58));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile58),
                crate::word_as(0xfc4u32),
                crate::word_as(text),
                1u8
            )
        );
    });
    let can_repair = e.mem.u32(CAN_REPAIR_TRAIT);
    let alpha = if typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(can_repair))
    ) {
        FULL_ALPHA_FLOAT
    } else {
        HALF_ALPHA_FLOAT
    };
    let alpha = x87_quiet_bits(e.mem.u32(alpha));
    let tile58 = e.mem.u32(base.wrapping_add(0x58));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(tile58),
            crate::word_as(0xfa9u32),
            crate::word_as(alpha),
            1u8
        )
    );
}

// Typed from 007b8ae0
pub fn repair_services_menu_do_leave(e: &mut Engine, this: Ptr, id: i32, _tile: u32) {
    if id != 0x11 {
        return;
    }
    let base = this.addr();
    let tile = e.mem.u32(base.wrapping_add(0x5c));
    tile_set_int(e, tile, 0xfaf, 1);
    for offset in [0x34u32, 0x38] {
        let tile = e.mem.u32(base.wrapping_add(offset));
        tile_set_int(e, tile, 0xfa3, 0);
    }
}

// Typed from 007b8b30
/// `RepairServicesMenu::Update` (Xbox PDB): with an open menu, clears `iRepairAllCost`, focuses
/// tile 0x11 (vtable +0x14), fills the list from the player's inventory with `FilterFunc`
/// (`00719ef0`), runs `InitFunc` over it, sorts it with `fn_007b7c40`, shows the player's gold
/// (with the setting `011d3a08` cap when above it), the vendor's skill, the repair-all cost, and
/// enables repair-all when the cost is above 0 and affordable. The /GS security cookie check
/// is not translated.
pub fn repair_services_menu_update(e: &mut Engine, this: Ptr) {
    if services_me(e) == 0 {
        return;
    }
    let menu = services_me(e);
    e.mem.set_u32(menu.wrapping_add(REPAIR_ALL_COST), 0);
    let menu = services_me(e);
    e.vcall(menu, 0x14, &args![0x11u32, 0u32]);
    let player = e.mem.u32(PLAYER);
    let list = services_me(e).wrapping_add(REPAIR_LIST);
    typed_call!(
        crate::interface::FAMILY,
        0x0071_9ef0,
        crate::interface::item_list_box::fn_00719ef0(
            e,
            crate::word_as(list),
            crate::word_as(player),
            crate::word_as(FILTER_FUNC),
            0u32,
            0u32,
            1u8,
            0u8
        )
    );
    let list = services_me(e).wrapping_add(REPAIR_LIST);
    typed_call!(
        crate::interface::FAMILY,
        0x0073_14c0,
        crate::interface::barter_menu::fn_007314c0(
            e,
            crate::word_as(list),
            crate::word_as(INIT_FUNC),
            crate::word_as(0xffff_ffffu32),
            crate::word_as(0x7fff_ffffu32)
        )
    );
    let list = services_me(e).wrapping_add(REPAIR_LIST);
    e.vcall(list, 0x20, &args![REPAIR_COMPARE]);
    e.with_stack(0x40, |e, text| {
        let player = e.mem.u32(PLAYER);
        let gold = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x0089_1d70,
            crate::ai::actor_p3::actor_get_gold_amount(e, crate::word_as(player))
        ))
        .i32();
        // `0043d4d0` on the constant setting object is its value at +4.
        let cap = GOLD_CAP_SETTING.wrapping_add(4);
        if gold > e.mem.u32(cap) as i32 {
            let cap = GOLD_CAP_SETTING.wrapping_add(4);
            let cap = e.mem.u32(cap);
            let label = in_place::setting_text(e, CAPS_LABEL_SETTING);
            e.call(FORMAT, &args![text, 0x40u32, GOLD_CAP_FORMAT, label, cap]);
        } else {
            let player = e.mem.u32(PLAYER);
            let gold = typed_call!(
                crate::ai::FAMILY,
                0x0089_1d70,
                crate::ai::actor_p3::actor_get_gold_amount(e, crate::word_as(player))
            );
            let label = in_place::setting_text(e, CAPS_LABEL_SETTING);
            e.call(FORMAT, &args![text, 0x40u32, GOLD_FORMAT, label, gold]);
        }
        let tile = e.mem.u32(this.addr().wrapping_add(0x2c));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfc4u32),
                crate::word_as(text),
                1u8
            )
        );
        let skill = e.mem.u32(this.addr().wrapping_add(VENDOR_REPAIR_SKILL));
        let label = in_place::setting_text(e, SKILL_LABEL_SETTING);
        e.call(FORMAT, &args![text, 0x40u32, GOLD_FORMAT, label, skill]);
        let tile = e.mem.u32(this.addr().wrapping_add(0x28));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfc4u32),
                crate::word_as(text),
                1u8
            )
        );
        let total = services_tile(e, REPAIR_ALL_COST);
        let format = in_place::setting_text(e, TOTAL_FORMAT_SETTING);
        e.call(FORMAT, &args![text, 0x40u32, format, total]);
        let tile = services_tile(e, 0x60);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfc4u32),
                crate::word_as(text),
                1u8
            )
        );
    });
    let total = services_tile(e, REPAIR_ALL_COST) as i32;
    let affordable = total > 0 && {
        let player = e.mem.u32(PLAYER);
        let gold = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x0089_1d70,
            crate::ai::actor_p3::actor_get_gold_amount(e, crate::word_as(player))
        ))
        .i32();
        services_tile(e, REPAIR_ALL_COST) as i32 <= gold
    };
    let tile = services_tile(e, 0x60);
    tile_set_int(e, tile, 0xfaf, u32::from(affordable));
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0075_4c00,
            repair_services_menu_attach_tile_by_id(Ptr, i32, u32)
        ),
        entry!(0x007b_7400, repair_services_menu_repair_services_menu(Ptr) -> Ptr),
        entry!(0x007b_74c0, repair_services_menu_get_class(Ptr) -> u32),
        entry!(0x007b_74d0, repair_services_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007b_7500, fn_007b7500(Ptr)),
        entry!(0x007b_7570, repair_services_menu_create(u32) -> u32),
        entry!(0x007b_7890, fn_007b7890() -> u32),
        entry!(0x007b_78a0, fn_007b78a0(Ptr) -> bool),
        entry!(0x007b_78e0, repair_services_menu_close()),
        entry!(0x007b_7920, repair_services_menu_init_func(u32, u32)),
        entry!(0x007b_7b40, repair_services_menu_filter_func(u32) -> bool),
        entry!(0x007b_7c40, fn_007b7c40(u32, u32) -> i32),
        entry!(0x007b_7d80, repair_services_menu_do_click(Ptr, i32, u32)),
        entry!(0x007b_7f70, repair_services_menu_repair_item(Ptr, u32)),
        entry!(0x007b_82c0, repair_services_menu_repair_all_func(u32, u32)),
        entry!(0x007b_82f0, repair_services_menu_do_enter(Ptr, i32, u32)),
        entry!(0x007b_8ae0, repair_services_menu_do_leave(Ptr, i32, u32)),
        entry!(0x007b_8b30, repair_services_menu_update(Ptr)),
    ]
}
