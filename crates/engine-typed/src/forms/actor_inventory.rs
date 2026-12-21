//! Container entries, worn items and NPC data.

use super::actor_base_data::{node_item as list_item, node_next as list_next};
use super::actor_base_data::{node_item, node_next};
use super::record_streams::component_form_type_of as form_type_of;
use super::tesform::list_node_empty as node_is_empty;
use crate::forms::inventory_stacks::attach_script_events;
use crate::forms::inventory_stacks::delete_item_change;
use crate::forms::inventory_stacks::delete_object;
use crate::forms::inventory_stacks::ensure_extra_list;
use crate::forms::inventory_stacks::float_to_int;
use crate::forms::inventory_stacks::list_call_with_item;
use crate::forms::inventory_stacks::list_pop_head;
use crate::forms::inventory_stacks::new_default_item_change;
use crate::forms::inventory_stacks::new_empty_item_change;
use crate::forms::inventory_stacks::new_extra_list;
use crate::forms::inventory_stacks::new_item_change;
use crate::forms::inventory_stacks::new_list_node;
use crate::forms::inventory_stacks::new_temporary_reference;
use crate::forms::inventory_stacks::reference_extra_list;
use crate::forms::inventory_stacks::with_scope_guard;
use crate::native::to_float;
use engine_core::args;
use engine_core::prelude::*;
use engine_core::types::{BSSimpleList, NiTArray};
use engine_core::x87::fistp_chop as truncate_to_i32;
use engine_core::x87::x87_step;
layout! {


    pub struct ItemChange: 0x0C {

        0x00 pExtraObjectList: Ptr,

        0x04 iNumber: i32,

        0x08 pContainerObj: Ptr,
    }
}
layout! {


    pub struct InventoryChanges: 0x14 {

        0x00 pListofChanges: Ptr,

        0x04 pRef: Ptr,

        0x08 fcontainerweight: f32,

        0x0C fpreviousContainerWeight: f32,

        0x10 bcountdirty: bool,
    }
}
layout! {


    pub struct TESNPC: 0x20c {

        0x04 cFormType: u8,

        0x08 iFormFlags: u32,

        0x0C iFormID: u32,


        0x34 iActorBaseFlags: u32,

        0xB4 iHealth: u32,

        0x110 pFormRace: Ptr,


        0x114 data: Inline<NpcData>,


        0x130 pCl: Ptr,

        0x134 RaceFaceOffsetCoord: Inline<FaceGenCoord>,

        0x1B4 pAlternateFaceOffsetCoord: Ptr,

        0x1B8 pHair: Ptr,

        0x1BC fHairLength: f32,

        0x1C0 pEyeColor: Ptr,

        0x1C4 spHeadBiped: Ptr,

        0x1C8 spHeadSkinned: Ptr,

        0x1CC spBodyModTexture: Ptr,

        0x1D0 sLastRaceFaceNum: u16,


        0x1D4 pCombatStyle: Ptr,

        0x1D8 iHairColor: u32,

        0x1DC listHeadParts: Inline<BSSimpleList>,

        0x1E4 eBloodImpactMaterial: u32,

        0x1E8 iFileOffset: u32,

        0x1EC pOriginalRace: Ptr,

        0x1F0 pFaceNPC: Ptr,

        0x1F4 fHeight: f32,

        0x1F8 fWeight: f32,

        0x1FC FaceGenUndoStates: Inline<NiTArray>,
    }


    pub struct NpcData: 0x1c {

        0x00 cSkill: u8,

        0x0E cOffset: u8,
    }


    pub struct FaceGenCoord: 0x80 {
        0x00 matrices: u8,
    }
}
layout! {




    pub struct Fr2Matrix: 0x20 {

        0x0C first: u32,

        0x10 last: u32,

        0x14 end_of_storage: u32,

        0x18 nrows: u32,

        0x1C ncols: u32,
    }
}
layout! {

    pub struct ContainerObject: 0x0C {

        0x00 i_count: i32,


        0x04 pObj: u32,

        0x08 pItemExtra: u32,
    }



    pub struct TESContainer: 0x0C {

        0x04 objectList: Inline<BSSimpleList>,
    }
}
const ACTOR_ADD_ITEM_SLOT: u32 = 0x190;
const ACTOR_CURRENT_PROCESS: u32 = 0x68;
const ACTOR_UNEQUIP_OBJECT: u32 = 0x0088_d7d0;
const ADDING_DAMAGED_THROWING_WEAPON: u32 = 0x0102_0810;
const ADDING_FULL_HEALTH_ARMOR: u32 = 0x0102_07d0;
const ADDING_FULL_HEALTH_WEAPON: u32 = 0x0102_0860;
const ADDRESS_OF_4: u32 = 0x0071_7e50;
const ARMOR_BIPED_MODEL: u32 = 0x70;
const ARMOR_BIPED_MODEL_FORM: u32 = 0x70;
const ATTRIBUTES_GET_SEVENTH: u32 = 0x005f_1230;
const CALC_ARMOR_RATING: u32 = 0x0064_6360;
const CALENDAR: u32 = 0x011d_e7b8;
const CAST_TO_SHADER_PROPERTY: u32 = 0x0065_3270;
const CHANGE_FLAG_INVENTORY: u32 = 0x0800_0000;
const CHARGEN_PRESET_FACE_LIST: u32 = 0x011c_b764;
const COMPONENT_ACTOR_BASE_DATA: u32 = 0x30;
const COMPONENT_AI_FORM: u32 = 0x90;
const COMPONENT_ANIMATION: u32 = 0xc4;
const COMPONENT_ATTRIBUTES: u32 = 0xb8;
const COMPONENT_CONTAINER: u32 = 0x64;
const COMPONENT_DESTRUCTIBLE: u32 = 0x104;
const COMPONENT_FULL_NAME: u32 = 0xd0;
const COMPONENT_HEALTH: u32 = 0xb0;
const COMPONENT_RACE: u32 = 0x10c;
const COMPONENT_SCRIPTABLE: u32 = 0xf4;
const COMPONENT_SPELL_LIST: u32 = 0x7c;
const COMPONENT_TOUCH_SPELL: u32 = 0x70;
const CONTAINER_COUNT: u32 = 0x0048_2a90;
const CONTAINER_FORMAT_COUNT_NAME: u32 = 0x0101_c178;
const CONTAINER_FORMAT_NAME: u32 = 0x0101_2058;
const CONTAINER_MESSAGE_TIME: u32 = 0x0101_62c0;
const CONTAINER_OBJECT_LIST: u32 = 0x0071_7e50;
const CONTAINER_PLAYER: u32 = 0x011d_ea3c;
const CONTAINER_SCRIPT_RUN: u32 = 0x005a_c1e0;
const CONTAINER_SHOW_MESSAGE: u32 = 0x0070_52f0;
const CONTAINER_TYPE_ACTOR: u32 = 0x0118_46d4;
const CONTAINER_TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const CONTAINER_TYPE_TES_OBJECT_ARMO: u32 = 0x0118_3a34;
const CONTAINER_TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const CONTAINER_TYPE_TES_OBJECT_WEAP: u32 = 0x0118_3998;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const DELETING_DESTRUCTOR_SLOT: u32 = 0x10;
const EXTRA_GET_CAN_NOT_WEAR: u32 = 0x0041_8b10;
const EXTRA_TYPE_0X2F: u32 = 0x2f;
const FACE_PARAMS_SIZE: u32 = 0xf0;
const FORMAT_TWO_STRINGS: u32 = 0x0101_2058;
const FORM_EXCLUDED_SLOT: u32 = 0x94;
const FORM_NAME_SLOT: u32 = 0x130;
const GET_LEVEL: u32 = 0x0047_ded0;
const GIFT_ICON: u32 = 0x0101_c140;
const HALF: u32 = 0x0101_6248;
const ICON_SAD: u32 = 0x0102_08a0;
const ICON_SURPRISED: u32 = 0x0104_a958;
const KARMA_REWARD_OWNER: u32 = 0x011c_de20;
const LAST_MERGED_EXTRA_LIST: u32 = 0x011c_6448;
const LIST_ADD: u32 = 0x005a_e3d0;
const LIST_ADD_TAIL: u32 = 0x0090_5820;
const LIST_COUNT_NONNULL: u32 = 0x005a_e380;
const LIST_REMOVE: u32 = 0x0090_5330;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
const MATRIX_ITERATOR_AT: u32 = 0x0060_b370;
const MESSAGE_DURATION: u32 = 0x0101_62c0;
const MESSAGE_ICON: u32 = 0x0102_08a0;
const MESSAGE_TIME: u32 = 0x0101_62c0;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const MOD_EFFECT_HEALTH: u32 = 10;
const NEAR_FULL_HEALTH: u32 = 0x0102_0858;
const NEGATIVE_FLOAT_MAX: u32 = 0x0101_5f5c;
const NO_UNEQUIP_MESSAGE_OBJECT: u32 = 0x011d_31f8;
const NPC_ONE_DOUBLE: u32 = 0x0101_2070;
const NPC_TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const NPC_TYPE_TES_FORM: u32 = 0x0118_3028;
const NPC_TYPE_TES_NPC: u32 = 0x0118_3a1c;
const NPC_ZERO_DOUBLE: u32 = 0x0101_2060;
const PLAYER_BASE_FORM_ID: u32 = 7;
const PLAYER_GLOBAL: u32 = 0x011d_ea3c;
const PLAYER_REWARD_KARMA: u32 = 0x0094_fd30;
const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
const REFERENCE_SET_SCALE: u32 = 0x0056_7490;
const SAVE_LOAD_GAME_GLOBAL: u32 = 0x011d_e45c;
const SAVE_LOAD_LOG: u32 = 0x005b_5e40;
const SCRIPT_RUN: u32 = 0x005a_c1e0;
const SETTING_ADD_ITEM_TO_INVENTORY: u32 = 0x011d_4e7c;
const SETTING_PLURAL: u32 = 0x011d_3114;
const SET_ACTION_FLAG: u32 = 0x005a_c750;
const SHADER_PROPERTY_TYPE: u32 = 0x011f_4a5c;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const SAVE_LOAD_STATE: u32 = 0x011d_df38;
const MAIN_OBJECT: u32 = 0x011d_ea0c;
const SKIN_PARENT_NODE_NAME: u32 = 0x0101_f5f8;
const SKIN_PROPERTY_PREFIX: u32 = 0x0104_a7bc;
const SOURCE_FILE_NAME: u32 = 0x0102_0778;
const SPRINTF: u32 = 0x00ec_623a;
const TES_SINGLETON: u32 = 0x011d_ea10;
const TYPE_ACTOR: u32 = 0x0118_46d4;
const TYPE_BGS_HEAD_PART: u32 = 0x0118_63b8;
const TYPE_DIALOGUE_PACKAGE: u32 = 0x0119_9c3c;
const TYPE_TES_AMMO: u32 = 0x0118_40c4;
const TYPE_TES_BIPED_MODEL_FORM: u32 = 0x0118_3978;
const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_TES_CLASS: u32 = 0x0118_6424;
const TYPE_TES_COMBAT_STYLE: u32 = 0x0118_627c;
const TYPE_TES_EYES: u32 = 0x0118_6388;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_HAIR: u32 = 0x0118_63a0;
const TYPE_TES_HEALTH_FORM: u32 = 0x0118_6c3c;
const TYPE_TES_LEV_ITEM: u32 = 0x0118_6f7c;
const TYPE_TES_OBJECT_ARMO: u32 = 0x0118_3a34;
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const TYPE_TES_PACKAGE: u32 = 0x0118_46a0;
const TYPE_TES_RACE: u32 = 0x0118_6370;
const UNSIGNED_MINIMUM: u32 = 0x0042_f5a0;
const VATS_OBJECT: u32 = 0x011f_2250;
const VATS_QUIT_PLAYBACK: u32 = 0x009c_8950;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const VSLOT_GET_BLOOD_IMPACT_MATERIAL: u32 = 0x58;
const VSLOT_GET_COMBAT_STYLE: u32 = 0x188;
const VSLOT_GET_FORM_NAME: u32 = 0x130;
const VSLOT_IS_AUTO_CALC: u32 = 0x144;
const VSLOT_SET_BLOOD_IMPACT_MATERIAL: u32 = 0x5c;
const VSLOT_SET_COMBAT_STYLE: u32 = 0x18c;
const WEAPON_GET_CURRENT_AMMO: u32 = 0x0052_5980;

fn add_counted_list(e: &mut Engine, item: u32, owner: u32, count: u32) {
    let extra = new_extra_list(e);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8550,
        crate::extra_data::access::set_original_reference(
            e,
            crate::word_as(extra),
            crate::word_as(owner)
        )
    );
    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(extra), crate::word_as(count)); words extra, count);
    let head = e.mem.u32(item);
    list_call_with_item(e, LIST_ADD, head, extra);
}

fn add_to_list(e: &mut Engine, container: u32, item: u32) -> u32 {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        let head = container_list_head(e, container);
        crate::forms::unplaced_a_005::prepend(e, head, slot);
        e.mem.u32(slot.addr())
    })
}

fn after_drop_checks(e: &mut Engine, actor: u32, dropped: u32) {
    let mut handed_over = false;
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
    );
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7770,
        crate::cell_refs::refr_ownership::own_owner(e, crate::word_as(dropped))
    ) == 0
        && cell != 0
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6a40,
            crate::cell_refs::components::tes_object_cell_get_owner(e, crate::word_as(cell))
        ) != 0
        && !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6ca0,
            crate::cell_refs::components::tesobjectcell_test_actor_base_get_faction_rank(
                e,
                crate::word_as(cell),
                crate::word_as(actor)
            )
        )
    {
        handed_over = true;
    }
    if !handed_over {
        let base = reference_base_form(e, actor);
        if form_type_of(e, base) == 0x2a {
            let base = reference_base_form(e, actor);
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_0cc0,
                crate::forms::actor_base::get_sex(e, crate::word_as(base))
            ))
            .u32()
                == 1
            {
                let dropped_base = reference_base_form(e, dropped);
                let biped = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_43fb,
                    crate::crt::rtti::rt_dyn_cast(
                        e,
                        crate::word_as(dropped_base),
                        0u32,
                        crate::word_as(TYPE_TES_BOUND_OBJECT),
                        crate::word_as(TYPE_TES_BIPED_MODEL_FORM),
                        0u32
                    )
                );
                if biped != 0 {
                    let first = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_1110,
                        crate::forms::components::tes_biped_model_form_get_world_tes_model_ov2(
                            e,
                            crate::word_as(biped),
                            1u32
                        )
                    );
                    let second = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_1110,
                        crate::forms::components::tes_biped_model_form_get_world_tes_model_ov2(
                            e,
                            crate::word_as(biped),
                            0u32
                        )
                    );
                    if first != second {
                        handed_over = true;
                    }
                }
            }
        }
    }
    if handed_over {
        let base = reference_base_form(e, actor);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7ad0,
            crate::cell_refs::refr_ownership::set_owner(
                e,
                crate::word_as(dropped),
                crate::word_as(base)
            )
        );
    }
}

fn announce_equip(e: &mut Engine, form: u32, count: i32, actor: u32, worn_list: u32) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_0db0,
        crate::forms::biped::model_of(e, crate::word_as(form))
    );
    let kind = form_type_of(e, form);
    match kind {
        0x18 => {
            let biped = form + ARMOR_BIPED_MODEL;
            let power_armor = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_0d10,
                crate::forms::fields::tes_biped_model_form_is_power_armor(e, crate::word_as(biped))
            ) || engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004c_0bd0,
                crate::forms::fields::inventorychanges_test_bit_7_at_8(
                    e,
                    crate::word_as(Ptr::<()>::new(biped))
                )
            ) || engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_0d30,
                crate::forms::fields::tesbipedmodelform_test_bit_2_at_8(e, crate::word_as(biped))
            );
            if power_armor
                && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0
            {
                let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                e.vcall(acquire, 0x6e4, &args![actor]);
            }
            let process = e.mem.u32(actor + ACTOR_CURRENT_PROCESS);
            e.vcall(process, 0x468, &args![1u32]);
        }
        0x1a => {
            let process = e.mem.u32(actor + ACTOR_CURRENT_PROCESS);
            e.vcall(process, 0x468, &args![1u32]);
        }
        0x28 => {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            let mut kept = e.vcall(acquire, 0x148, &args![]).u32();
            if kept != 0 {
                let list = e.mem.u32(kept);
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0047_0470,
                    crate::scene::containers::list_clear(e, crate::word_as(list))
                );
                let list = e.mem.u32(kept);
                list_call_with_item(e, LIST_ADD, list, worn_list);
                e.mem.set_u32(kept + 8, form);
                engine_core::typed_call!(crate::ai::FAMILY, 0x008b_0b00, crate::ai::actor_reactions::reload_targets(e, crate::word_as(actor), 0u8); words actor, 0u32);
            } else {
                kept = new_item_change(e, form, count as u32);
                let list = e.mem.u32(kept);
                list_call_with_item(e, LIST_ADD, list, worn_list);
                let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));

                let hand = e.vcall(actor, 0x1d0, &args![]).u32();
                if !e.vcall(acquire, 0x160, &args![kept, hand, 0u32]).bool() {
                    delete_item_change(e, kept);
                    kept = 0;
                } else {
                    let animation = engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x008b_70d0,
                        crate::ai::actor_frame::actor_animation(e, crate::word_as(actor))
                    );
                    let item_form = e.mem.u32(kept + 8);
                    let value = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004e_4620,
                        crate::cell_refs::records::get_tes_water_form_f_noise_wind_speed1(
                            e,
                            crate::word_as(item_form)
                        )
                    );
                    e.with_stack(4, |e, slot| {
                        e.mem.set_f32(slot.addr(), value);
                        let item_form = e.mem.u32(kept + 8);
                        typed_call!(crate::forms::FAMILY,0x005e_58f0,crate::forms::bgs_entry_point::handle_entry_point_words(e,&args![0x2bu32, actor, item_form, slot]); words 0x2bu32, actor, item_form, slot);
                        let value = e.mem.f32(slot.addr());
                        if animation != 0 {
                            engine_core::typed_call!(crate::forms::FAMILY, 0x004c_0c90, crate::forms::inventory_updates::inventorychanges_set_animation_minimum_double(e, crate::word_as(animation), crate::word_as(value)));
                        }
                    });
                }
            }
            let player = e.global::<u32>(PLAYER_GLOBAL);
            let process = e.mem.u32(actor + ACTOR_CURRENT_PROCESS);
            let announced = actor != player && e.vcall(process, 0x474, &args![1u32]).bool();
            if !announced && kept != 0 {
                let item_form = e.mem.u32(kept + 8);
                if actor == player {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004c_0cd0,
                        crate::forms::fields::inventorychanges_write_u32_at_1f0(
                            e,
                            crate::word_as(player),
                            crate::word_as(item_form)
                        )
                    );
                } else if engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008c_7aa0,
                    crate::ai::actor_update::thread_is_special(e)
                ) && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_b200,
                    crate::forms::inventory_updates::bgsopencloseform_get_tls_index_word_offset(e)
                ))
                .u32()
                    != actor
                {
                    let queue = engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0045_37b0,
                        crate::ai::actor_update::current_object(e)
                    );
                    engine_core::typed_call!(
                        crate::task_queue::FAMILY,
                        0x0087_b360,
                        crate::task_queue::interface::task_queue_interface_queue_attach_weapon(
                            e,
                            crate::word_as(queue),
                            crate::word_as(actor),
                            crate::word_as(item_form)
                        )
                    );
                } else {
                    engine_core::typed_call!(
                        crate::refr_3d::FAMILY,
                        0x0057_1760,
                        crate::refr_3d::equip::fn_00571760(
                            e,
                            crate::word_as(actor),
                            crate::word_as(item_form)
                        )
                    );
                }
            }
        }
        0x29 => {
            let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            let mut kept = e.vcall(acquire, 0x14c, &args![]).u32();
            if kept != 0 {
                let list = e.mem.u32(kept);
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0047_0470,
                    crate::scene::containers::list_clear(e, crate::word_as(list))
                );
                let list = e.mem.u32(kept);
                list_call_with_item(e, LIST_ADD, list, worn_list);
                e.mem.set_u32(kept + 8, form);
            } else {
                kept = new_item_change(e, form, 0);
                let list = e.mem.u32(kept);
                list_call_with_item(e, LIST_ADD, list, worn_list);
                let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                if !e.vcall(acquire, 0x168, &args![kept]).bool() {
                    delete_item_change(e, kept);
                    kept = 0;
                }
            }
            let process = e.mem.u32(actor + ACTOR_CURRENT_PROCESS);
            if !e.vcall(process, 0x474, &args![1u32]).bool() && kept != 0 {
                let item_form = e.mem.u32(kept + 8);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_34f0,
                    crate::dispatch::refs::nothing_2(
                        e,
                        crate::word_as(actor),
                        crate::word_as(item_form)
                    )
                );
            }
        }
        _ => {}
    }
    let lighting = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
    )
    .addr();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008b_0bd0,
        crate::ai::actor_reactions::init_lighting_property(
            e,
            crate::word_as(actor),
            crate::word_as(lighting)
        )
    );
}

fn append_word(e: &mut Engine, array: u32, value: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a610,
            crate::ai::playercharacter_p4::fn_0096a610(
                e,
                crate::word_as(array),
                crate::word_as(slot)
            )
        );
    });
}

fn armor_list_health(e: &mut Engine, armor: u32, extra: u32) -> f32 {
    weapon_list_health(e, armor, extra)
}

fn ask_actor_value(e: &mut Engine, actor: u32, weapon: u32) {
    let value_id = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_85e0,
        crate::ai::actor_steps::word_15c(e, crate::word_as(weapon))
    );
    e.vcall(actor + 0x100, 0xc, &args![value_id]);
}

fn attach_skin_child(e: &mut Engine, container: u32, body_node: u32, head: u32) {
    let count = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_3470,
        crate::dispatch::scene::esize_of_children(e, crate::word_as(container))
    );
    for index in 0..count {
        let child = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(container), crate::word_as(index))
        )
        .addr();
        let object = if child != 0 {
            e.vcall(child, 0x1c, &args![]).u32()
        } else {
            0
        };
        if object == 0 {
            continue;
        }
        let property = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_9d30,
            crate::cell_refs::scenegraph::get_property(
                e,
                crate::word_as(object),
                crate::word_as(2u32)
            )
        );
        let shader = e
            .call(
                CAST_TO_SHADER_PROPERTY,
                &args![SHADER_PROPERTY_TYPE, property],
            )
            .u32();
        if shader == 0 {
            continue;
        }
        let name = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3f40,
            crate::extra_data::records::plane_center(e, crate::word_as(shader))
        );
        let name = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b1b0,
            crate::dispatch::forward::modelloader_forward(e, crate::word_as(name))
        );
        if engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7ec0,
            crate::crt::string::strnicmp(
                e,
                crate::word_as(name),
                crate::word_as(SKIN_PROPERTY_PREFIX),
                4u32
            )
        ) != 0
        {
            continue;
        }
        let half: f32 = e.global(HALF);
        if engine_core::typed_call!(crate::forms::FAMILY, 0x004b_3e60, crate::forms::impact_records::snap_nodes(e, crate::word_as(object), crate::word_as(body_node), crate::word_as(half), crate::word_as(1u32), crate::word_as(0u32)); registers object, body_node, half, 1u32, 0u32)
            .bool()
        {
            e.vcall(head, 0x124, &args![1u32]);
            return;
        }
    }
}

fn base_health_form(e: &mut Engine, base: u32) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(base),
            0u32,
            crate::word_as(TYPE_TES_BOUND_OBJECT),
            crate::word_as(TYPE_TES_HEALTH_FORM),
            0u32
        )
    )
}

fn change_flag_set(e: &mut Engine, getter: u32, buffer: Ptr, mask: u32) -> bool {
    e.with_stack(4, |e, scratch| {
        let flags = e.call(getter, &args![buffer, scratch]).u32();
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(e, crate::word_as(flags), crate::word_as(mask))
        )
    })
}

fn clone_head_node(e: &mut Engine, slot: u32) -> u32 {
    e.with_stack(0x1c, |e, process| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_d050,
            crate::cell_refs::operations::bipedanim_query_argument(
                e,
                crate::word_as(process),
                1.0f32
            )
        );
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        let clone = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d2c0, crate::nimain::object::clone_with_process(e, crate::word_as(node), crate::word_as(process)); registers node, process).u32();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_d270,
            crate::cell_refs::operations::ni_cloning_process_destructor(e, crate::word_as(process))
        );
        clone
    })
}

pub(crate) fn component_of(source: u32, offset: u32) -> u32 {
    if source != 0 {
        source + offset
    } else {
        0
    }
}

pub(crate) fn container_list_head(e: &mut Engine, container: u32) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
    )
}

fn copy_child_data(e: &mut Engine, child: u32, copy: u32, pointer: u32) {
    let source = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(child))
    )
    .addr();
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d510, crate::nimain::object::create_deep_copy(e, crate::word_as(source), crate::word_as(copy)); registers source, copy);
    let value = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, copy));
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(pointer), crate::word_as(value))
    );
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer)) != 0 {
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        e.vcall(child, 0xe4, &args![held]);
    }
}

fn copy_extra_onto_dropped(e: &mut Engine, dropped: u32, split: u32) {
    let scale = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8860,
        crate::extra_data::access::scale(e, crate::word_as(split))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7490,
        crate::cell_refs::refr_models::fn_00567490(
            e,
            crate::word_as(dropped),
            crate::word_as(scale)
        )
    );
    let list = reference_extra_list(e, dropped);
    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_2490, crate::extra_data::copy::copy_list_for_reference(e, crate::word_as(list), crate::word_as(split), true); words list, split, 1u32);
    let list = reference_extra_list(e, dropped);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_afd0,
        crate::extra_data::setters::remove_scale(e, crate::word_as(list))
    );
}

fn delete_all_lists_of(e: &mut Engine, entry: u32) {
    let head = e.mem.u32(entry);
    while head != 0 && list_item(e, head) != 0 {
        let list = list_item(e, head);
        list_pop_head(e, head);
        delete_object(e, list);
    }
}

fn dismemberment_allows_slot_update(e: &mut Engine, actor: u32) -> bool {
    let mut allowed = true;
    let extra_list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    let data = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_e8c0,
        crate::extra_data::more_setters::dismemberment(e, crate::word_as(extra_list))
    );
    if data != 0
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, data + 0x20)) != 0
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_1420,
            crate::cell_refs::methods::modelloader_query_array_element_address(
                e,
                crate::word_as(data),
                0u32
            )
        ) != 0
    {
        let mut index = 0u32;
        while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, data + 0x20)) {
            let entry = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_1420,
                crate::cell_refs::methods::modelloader_query_array_element_address(
                    e,
                    crate::word_as(data),
                    crate::word_as(index)
                )
            );
            if e.mem.u8(entry) == 0 && e.mem.u8(entry + 1) != 0 {
                allowed = false;
            }
            index += 1;
        }
    }
    allowed
}

#[allow(clippy::too_many_arguments)]
fn drop_referenced_item(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    actor: u32,
    entry: u32,
    count: i32,
    split: &mut u32,
    other: u32,
    position: u32,
    rotation: u32,
    temp: &mut u32,
    result: &mut u32,
    keep_placed: bool,
) {
    if *split != 0 {
        *result = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_c8d0,
            crate::extra_data::cell_data::reference_pointer(e, crate::word_as(*split))
        );
    } else if other != 0 {
        *result = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_c8d0,
            crate::extra_data::cell_data::reference_pointer(e, crate::word_as(other))
        );
    }
    if *result == 0 {
        return;
    }
    e.vcall(*result, 0xc4, &args![0u32]);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_c900,
        crate::extra_data::cell_data::remove_reference_pointer(e, crate::word_as(*split))
    );
    let other_is_null = other == 0;
    let scale = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8860,
        crate::extra_data::access::scale(e, crate::word_as(*split))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7490,
        crate::cell_refs::refr_models::fn_00567490(
            e,
            crate::word_as(*result),
            crate::word_as(scale)
        )
    );
    let list = reference_extra_list(e, *result);
    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_2490, crate::extra_data::copy::copy_list_for_reference(e, crate::word_as(list), crate::word_as(*split), crate::word_as(other_is_null as u32)); words list, *split, other_is_null as u32);
    let list = reference_extra_list(e, *result);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_afd0,
        crate::extra_data::setters::remove_scale(e, crate::word_as(list))
    );
    let list = reference_extra_list(e, *result);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_c900,
        crate::extra_data::cell_data::remove_reference_pointer(e, crate::word_as(list))
    );
    let list = reference_extra_list(e, *result);
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_b320,
        crate::extra_data::setters::starting_world_or_cell(e, crate::word_as(list))
    ) == 0
    {
        let list = reference_extra_list(e, *result);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_b2a0,
            crate::extra_data::setters::set_starting_world_or_cell_for_ref(
                e,
                crate::word_as(list),
                crate::word_as(*result)
            )
        );
        e.vcall(*result, 0x48, &args![0x400u32]);
    }
    let entry_form = e.mem.u32(entry + 8);
    let placed = e
        .inline_helper()
        .call(
            0x004c_6dd0,
            &args![this, actor, entry_form, count, *result, position, rotation],
        )
        .u32();
    if keep_placed {
        *result = placed;
    }
    delete_item_change(e, *temp);
    *temp = 0;
    delete_object(e, *split);
    *split = 0;
    after_drop_checks(e, actor, *result);
}

fn drop_worn_item(e: &mut Engine, item: u32) {
    let head = e.mem.u32(item);
    let first = list_item(e, head);
    if first != 0 {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8600,
            crate::extra_data::access::remove_original_reference(e, crate::word_as(first))
        );
    }
    delete_item_change(e, item);
}

fn entry_counts_as_one(e: &mut Engine, entry: u32) -> bool {
    let mut counts_as_one = false;
    let mut weapon = 0u32;
    let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
    if form_type_of(e, entry_form) == 0x28 {
        weapon = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
    }
    if e.inline_helper()
        .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
        .i32()
        == 0
        && e.inline_helper()
            .call(0x004b_ddd0, &args![Ptr::<()>::new(entry), 0])
            .bool()
    {
        counts_as_one = true;
        if entry_number(e, entry) > 0 {
            let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            let kind = form_type_of(e, entry_form);
            if kind != 0x29
                && (weapon == 0
                    || (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_6390,
                        crate::cell_refs::methods::modelloader_get_current_weapon(
                            e,
                            crate::word_as(weapon)
                        )
                    ))
                    .u32() as i32
                        != 10
                        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0044_6390,
                            crate::cell_refs::methods::modelloader_get_current_weapon(
                                e,
                                crate::word_as(weapon)
                            )
                        ))
                        .u32() as i32
                            != 0xb
                        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0044_6390,
                            crate::cell_refs::methods::modelloader_get_current_weapon(
                                e,
                                crate::word_as(weapon)
                            )
                        ))
                        .u32() as i32
                            != 0xd))
            {
                counts_as_one = false;
            }
        }
    }
    counts_as_one
}

pub(crate) fn entry_number(e: &mut Engine, entry: u32) -> i32 {
    e.get(Ptr::<ItemChange>::new(entry), ItemChange::iNumber)
}

fn face_actor_towards(e: &mut Engine, actor: u32, target: u32) {
    let position = e.vcall(actor, 0x1f4, &args![]).u32();
    let (x, y, z) = (
        e.mem.u32(position),
        e.mem.u32(position + 4),
        e.mem.u32(position + 8),
    );
    engine_core::typed_call!(crate::ai::FAMILY, 0x008b_b520, crate::ai::actor_p6::rotate_towards(e, crate::word_as(target), crate::word_as(x), crate::word_as(y), crate::word_as(z), 0u8); words target, x, y, z, 0u32);
}

fn fill_item_from_entry(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    result: u32,
    entry: u32,
    count: i32,
    object: u32,
) {
    if entry != 0 {
        if count < 0 {
            let number = count.wrapping_add(entry_number(e, entry));
            set_entry_number(e, result, number);
        } else {
            let listed = e
                .inline_helper()
                .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
                .i32();
            let number = count.wrapping_add(entry_number(e, entry)) - listed;
            set_entry_number(e, result, number);
        }
    } else if count < 0 {
        set_entry_number(e, result, count.wrapping_mul(-1));
    } else {
        set_entry_number(e, result, count);
    }
    let form = e.mem.u32(object + 4);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_3550,
        crate::cell_refs::extra_list::set_next(e, crate::word_as(result), crate::word_as(form))
    );
    if entry != 0 {
        let copy_lists = !(e
            .inline_helper()
            .call(0x004b_de40, &args![Ptr::<()>::new(entry)])
            .u32()
            == 0
            && e.inline_helper()
                .call(0x004b_d7a0, &args![Ptr::<()>::new(entry)])
                .i32()
                < 0
            && e.inline_helper()
                .call(0x004b_d740, &args![Ptr::<()>::new(entry)])
                .u32()
                == e.get(this, InventoryChanges::pRef).addr());
        if copy_lists && e.mem.u32(entry) != 0 && {
            let head = e.mem.u32(entry);
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x005a_e380,
                crate::ai::vats::vats_get_count(e, crate::word_as(head))
            ))
            .u32()
                != 0
        } {
            if e.mem.u32(result) == 0 {
                let node = new_list_node(e);
                e.mem.set_u32(result, node);
            }
            let mut copy = e.mem.u32(entry);
            while copy != 0 && list_item(e, copy) != 0 {
                let head = e.mem.u32(result);
                crate::forms::unplaced_a_005::prepend(e, head, copy);
                copy = list_next(e, copy);
            }
        }
    }
}

fn fix_default_health(e: &mut Engine, entry: u32) {
    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
    let health_form = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_BOUND_OBJECT),
            crate::word_as(TYPE_TES_HEALTH_FORM),
            0u32
        )
    );
    if health_form == 0 || e.mem.u32(entry) == 0 {
        return;
    }
    let mut node = e.mem.u32(entry);
    loop {
        if node == 0 || list_item(e, node) == 0 {
            break;
        }
        let list = list_item(e, node);
        let health = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_86f0,
            crate::extra_data::access::health(e, crate::word_as(list))
        ) as f64;
        if health > e.global::<f64>(MINUS_ONE_DOUBLE) {
            let health = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_86f0,
                crate::extra_data::access::health(e, crate::word_as(list))
            ) as f64;
            let base_health = e.vcall(health_form, 0x10, &args![]).u32();
            if health == base_health as f64 {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_aef0,
                    crate::extra_data::setters::remove_health(e, crate::word_as(list))
                );
                let count = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8770,
                    crate::extra_data::access::count(e, crate::word_as(list))
                ) as i16 as i32;
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_af10,
                    crate::extra_data::setters::remove_count(e, crate::word_as(list))
                );
                if engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_ca60,
                    crate::forms::fields::inventorychanges_read_u32_at_4(
                        e,
                        crate::word_as(Ptr::<()>::new(list))
                    )
                ) {
                    list_call_with_item(e, LIST_REMOVE, node, list);
                    delete_object(e, list);
                    node = e.mem.u32(entry);
                } else {
                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(list), crate::word_as(crate::word_as::<u16>(count) as u32)); words list, crate::word_as::<u16>(count) as u32);
                    node = list_next(e, node);
                }
                continue;
            }
        }
        node = list_next(e, node);
    }
}

fn float_setting(e: &mut Engine, setting: u32) -> f32 {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    e.mem.f32(value)
}

fn give_scripted_copy(
    e: &mut Engine,
    target: Ptr,
    actor: u32,
    item: Ptr<ContainerObject>,
    script: u32,
) {
    let list = new_extra_data_list(e);
    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(list), crate::word_as(1u32)); words list, 1u32);
    if list != 0
        && engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8800,
            crate::extra_data::access::script(e, crate::word_as(list))
        ) == 0
    {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_9ed0,
            crate::extra_data::access::set_script(e, crate::word_as(list), crate::word_as(script))
        );
        let locals = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005a_bf60,
            crate::scripts::tesscript::fn_005abf60(e, crate::word_as(script))
        )
        .addr();
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_9f80,
            crate::extra_data::access::set_script_locals(
                e,
                crate::word_as(list),
                crate::word_as(locals)
            )
        );
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x68u32)
        )
        .addr();
        let reference = if block == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_a2f0,
                crate::cell_refs::operations::tes_object_refr_tes_object_refr(
                    e,
                    crate::word_as(block)
                )
            )
            .addr()
        };
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4490,
            crate::forms::tesform::set_temporary(e, crate::word_as(reference))
        );
        let locals = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8830,
            crate::extra_data::access::script_locals(e, crate::word_as(list))
        );
        e.call(
            CONTAINER_SCRIPT_RUN,
            &args![script, reference, locals, 0u32, 0u32],
        );
        if reference != 0 {
            e.vcall(reference, DELETING_DESTRUCTOR_SLOT, &args![1u32]);
        }
        if e.get(item, ContainerObject::pItemExtra) != 0 {
            let container_object = e.get(item, ContainerObject::pObj);
            let health = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_72e0,
                crate::forms::record_loaders::health_component(e, crate::word_as(container_object))
            );
            let extra = e.get(item, ContainerObject::pItemExtra);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0040_ea20,
                crate::forms::shared_queries::apply_item_extra(e, extra, list, health)
            );
        }
    }
    let container_object = e.get(item, ContainerObject::pObj);
    if actor != 0 {
        e.vcall(
            actor,
            ACTOR_ADD_ITEM_SLOT,
            &args![container_object, list, 1u32],
        );
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0057_4fa0,
            crate::forms::unplaced_a_005::inventory::ref_add_item(
                e,
                crate::word_as(target),
                crate::word_as(container_object),
                crate::word_as(list),
                crate::word_as(1u32)
            )
        );
    }
}

fn head_load_body(e: &mut Engine, this: Ptr<TESNPC>, actor: Ptr, biped: Ptr, copy: u32) {
    let base = this.addr();
    let pointer_a = copy + 4;
    let pointer_b = copy + 8;
    if engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_1b30,
        crate::facegen::manager::get_instance(e)
    ) == 0
    {
        return;
    }
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, biped)) == 0 {
        return;
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_faf0,
        crate::cell_refs::methods::modelloader_query_setting_byte_pointer(e)
    ) == 0
    {
        return;
    }
    let player = e.global::<u32>(PLAYER_SINGLETON);
    if actor.addr() == player
        && engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_0b30,
            crate::ai::methods::player_character_is_1st_person_biped(
                e,
                crate::word_as(player),
                crate::word_as(biped)
            )
        )
    {
        return;
    }
    let node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
    )
    .addr();
    let mut root = 0;
    if node != 0 {
        root = e.vcall(node, 0xc, &args![]).u32();
    }
    let attach = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_b230, crate::cell_refs::reference_lifecycle::bipedanim_address_of_bones_offset(e, crate::word_as(biped), crate::word_as(0u32)); registers biped, 0u32).u32();
    e.with_stack(0x24, |e, scratch| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, scratch));
    });
    let mut palette = 0;
    if e.vcall(actor.addr(), 0x1e4, &args![]).u32() != 0 {
        let a = e.vcall(actor.addr(), 0x1e4, &args![]).u32();
        if engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_6940,
            crate::animation::helpers::manager_of(e, crate::word_as(a))
        ) != 0
        {
            let a = e.vcall(actor.addr(), 0x1e4, &args![]).u32();
            let b = engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_6940,
                crate::animation::helpers::manager_of(e, crate::word_as(a))
            );
            palette = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_7bd0,
                crate::cell_refs::tesland::fn_00537bd0(e, crate::word_as(b))
            );
        }
    }
    if attach == 0 || root == 0 {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        e.call(LOG_MESSAGE, &args![0x0104_a860u32, id]);
        return;
    }
    let attached = e.vcall(actor.addr(), 0x1ac, &args![attach]).u32() != 0
        || e.vcall(actor.addr(), 0x1b0, &args![attach]).u32() != 0;
    if !attached {
        let mut head_a = 0u32;
        let mut head_b = 0u32;
        let mut selected = 0u32;
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(pointer_a),
                engine_core::Ptr::new(0)
            )
        );
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(pointer_b),
                engine_core::Ptr::new(0)
            )
        );
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x1c4)) != 0 {
            let skinned = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x1c8));
            let mut reuse = false;
            if skinned != 0 {
                let skinned =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x1c8));
                reuse = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, skinned)) <= 1;
            }
            if reuse {
                head_a = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x1c4));
            } else {
                head_a = clone_head_node(e, base + 0x1c4);
            }
            let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(head_a)); registers head_a).u32();
            for index in 0..count {
                let child = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4a0,
                    crate::dispatch::scene::child(e, crate::word_as(head_a), crate::word_as(index))
                )
                .addr();
                let cast = if child != 0 {
                    e.vcall(child, 0x1c, &args![]).u32()
                } else {
                    0
                };
                if cast != 0
                    && engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0052_aa80,
                        crate::forms::fallout_shared::word_differs(
                            e,
                            crate::word_as(base + 0x1c4),
                            crate::word_as(head_a)
                        )
                    )
                {
                    copy_child_data(e, cast, copy, pointer_a);
                }
            }
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_aa80,
                crate::forms::fallout_shared::word_differs(
                    e,
                    crate::word_as(base + 0x1c4),
                    crate::word_as(head_a)
                )
            ) {
                let property = e.vcall(head_a, 0x100, &args![]).u32();
                selected = engine_core::typed_call!(
                    crate::facegen::FAMILY,
                    0x0064_c5a0,
                    crate::facegen::animation::copy(e, crate::word_as(property))
                )
                .addr();
                if selected != 0 {
                    e.vcall(head_a, 0x104, &args![selected]);
                }
            }
        }
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x1c8)) != 0 {
            let skinned = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x1c8));
            if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, skinned)) <= 1 {
                head_b = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x1c8));
            } else {
                head_b = clone_head_node(e, base + 0x1c8);
            }
            let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(head_b)); registers head_b).u32();
            for index in 0..count {
                let child = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4a0,
                    crate::dispatch::scene::child(e, crate::word_as(head_b), crate::word_as(index))
                )
                .addr();
                let cast = if child != 0 {
                    e.vcall(child, 0x1c, &args![]).u32()
                } else {
                    0
                };
                if cast == 0 {
                    continue;
                }
                if engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0052_aa80,
                    crate::forms::fallout_shared::word_differs(
                        e,
                        crate::word_as(base + 0x1c8),
                        crate::word_as(head_b)
                    )
                ) {
                    copy_child_data(e, cast, copy, pointer_a);
                }
                if engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_fad0,
                    crate::cell_refs::operations::ni_pointer_address_of_offset(
                        e,
                        crate::word_as(cast)
                    )
                )
                .addr()
                    != 0
                {
                    let skin = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_fad0,
                        crate::cell_refs::operations::ni_pointer_address_of_offset(
                            e,
                            crate::word_as(cast)
                        )
                    )
                    .addr();
                    if engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b230,
                        crate::dispatch::scene::first_controller(e, crate::word_as(skin))
                    )
                    .addr()
                        != 0
                    {
                        let remapper = engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0060_7310,
                            crate::forms::methods::tesnpc_get_extra_data(e, crate::word_as(cast))
                        );
                        let mut remappable = false;
                        if remapper != 0 && e.vcall(remapper, 0x94, &args![]).u32() != 0 {
                            let table = e.vcall(remapper, 0x94, &args![]).u32();
                            remappable = e
                                .call(0x0060_72c0, &engine_core::args![Ptr::<()>::new(table)])
                                .u32()
                                != 0;
                        }
                        if remappable {
                            let table = e.vcall(remapper, 0x94, &args![]).u32();
                            let entries = e
                                .call(0x0060_72c0, &engine_core::args![Ptr::<()>::new(table)])
                                .u32();
                            let skin = engine_core::typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0043_fad0,
                                crate::cell_refs::operations::ni_pointer_address_of_offset(
                                    e,
                                    crate::word_as(cast)
                                )
                            )
                            .addr();
                            let values = engine_core::typed_call!(
                                crate::scene::FAMILY,
                                0x0082_5c00,
                                crate::scene::frame::word_at_14(e, crate::word_as(entries))
                            );
                            let list = engine_core::typed_call!(
                                crate::scene::FAMILY,
                                0x0055_85e0,
                                crate::scene::frame::held_at_8(e, crate::word_as(entries))
                            );
                            let total = engine_core::typed_call!(
                                crate::ai::FAMILY,
                                0x0080_41a0,
                                crate::ai::actor_frame::generic_location(e, crate::word_as(list))
                            );
                            for position in 0..total {
                                let value = e.mem.u32(values + position * 4);
                                engine_core::typed_call!(
                                    crate::cell_refs::FAMILY,
                                    0x004a_dda0,
                                    crate::cell_refs::components::bipedanim_set_step(
                                        e,
                                        crate::word_as(skin),
                                        crate::word_as(position),
                                        crate::word_as(value)
                                    )
                                );
                            }
                        } else {
                            let id =
                                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                            let name = e.vcall(this.addr(), VSLOT_GET_FORM_NAME, &args![]).u32();
                            e.call(LOG_MESSAGE, &args![0x0104_a908u32, name, id]);
                        }
                        let skin = engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0043_fad0,
                            crate::cell_refs::operations::ni_pointer_address_of_offset(
                                e,
                                crate::word_as(cast)
                            )
                        )
                        .addr();
                        let shape = engine_core::typed_call!(
                            crate::dispatch::FAMILY,
                            0x0043_b230,
                            crate::dispatch::scene::first_controller(e, crate::word_as(skin))
                        )
                        .addr();
                        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d510, crate::nimain::object::create_deep_copy(e, crate::word_as(shape), crate::word_as(copy)); registers shape, copy);
                        let value =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, copy));
                        engine_core::typed_call!(
                            crate::scene::FAMILY,
                            0x0066_b0d0,
                            crate::scene::helpers::pointer_assign(
                                e,
                                crate::word_as(pointer_b),
                                crate::word_as(value)
                            )
                        );
                        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer_b))
                            != 0
                        {
                            let held = typed_call!(
                                leaf::FAMILY,
                                0x0055_9450,
                                leaf::word_at_0(e, pointer_b)
                            );
                            let skin = engine_core::typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0043_fad0,
                                crate::cell_refs::operations::ni_pointer_address_of_offset(
                                    e,
                                    crate::word_as(cast)
                                )
                            )
                            .addr();
                            engine_core::typed_call!(
                                crate::cell_refs::FAMILY,
                                0x004a_ddc0,
                                crate::cell_refs::components::ni_pointer_call_member_offset(
                                    e,
                                    crate::word_as(skin),
                                    crate::word_as(held)
                                )
                            );
                        }
                    }
                }
            }
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_aa80,
                crate::forms::fallout_shared::word_differs(
                    e,
                    crate::word_as(base + 0x1c8),
                    crate::word_as(head_b)
                )
            ) {
                if selected == 0 {
                    let property = e.vcall(head_b, 0x100, &args![]).u32();
                    selected = engine_core::typed_call!(
                        crate::facegen::FAMILY,
                        0x0064_c5a0,
                        crate::facegen::animation::copy(e, crate::word_as(property))
                    )
                    .addr();
                    if selected != 0 {
                        e.vcall(head_b, 0x104, &args![selected]);
                    }
                } else {
                    e.vcall(head_b, 0x104, &args![selected]);
                }
            }
        }
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x1c4)) == 0
            && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x1c8)) == 0
            && typed_call!(
                leaf::FAMILY,
                0x0072_6070,
                leaf::word_at_4(e, base + COMPONENT_RACE)
            ) != 0
        {
            let cell_a = copy + 0xc;
            let cell_b = copy + 0x10;
            e.mem.set_u32(cell_a, head_a);
            e.mem.set_u32(cell_b, head_b);
            let race = typed_call!(
                leaf::FAMILY,
                0x0072_6070,
                leaf::word_at_4(e, base + COMPONENT_RACE)
            );
            engine_core::typed_call!(crate::forms::FAMILY, 0x0061_3c50, crate::forms::impact_records::build_face_nodes(e, crate::word_as(race), crate::word_as(cell_a), crate::word_as(cell_b), crate::word_as(this), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)); registers race, cell_a, cell_b, this, 0u32, 0u32, 0u32);
            head_a = e.mem.u32(cell_a);
            head_b = e.mem.u32(cell_b);
            let race = typed_call!(
                leaf::FAMILY,
                0x0072_6070,
                leaf::word_at_4(e, base + COMPONENT_RACE)
            );
            let face_number = e
                .call(0x0060_7350, &engine_core::args![Ptr::<()>::new(race)])
                .u16();
            e.set(this, TESNPC::sLastRaceFaceNum, face_number);
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(base + 0x1c4),
                    crate::word_as(head_a)
                )
            );
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(base + 0x1c8),
                    crate::word_as(head_b)
                )
            );
        }
        if head_a == 0 && head_b == 0 {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
            e.call(LOG_MESSAGE, &args![0x0104_a8b8u32, id]);
        }
        if head_a != 0 {
            if e.vcall(head_a, 0x100, &args![]).u32() != 0 {
                let scale = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_8ad0,
                    crate::cell_refs::reference_streams::tesobjectrefr_query_actor_field_108(
                        e,
                        crate::word_as(actor)
                    )
                ))
                .f32();
                if f64::from(scale) <= e.global::<f64>(NPC_ZERO_DOUBLE) {
                    let property = e.vcall(head_a, 0x100, &args![]).u32();
                    e.vcall(property, 0xd8, &args![1u32, 1u32]);
                    let property = e.vcall(head_a, 0x100, &args![]).u32();
                    e.vcall(property, 0xd0, &args![1u32]);
                }
            }
            e.vcall(head_a, 0x114, &args![1u32]);
            e.vcall(head_a, 0x11c, &args![1u32]);
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(head_a),
                    engine_core::Ptr::new(0x011f_426c)
                )
            );
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(head_a), crate::word_as(0x011a_9448u32)); registers head_a, 0x011a_9448u32);
            e.vcall(attach, 0xdc, &args![head_a, 1u32]);
            e.mem.set_u32(head_a + 0xe8, actor.addr());
            {
                let arg0 = head_a;
                let arg1 = palette;
                engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_e870, crate::nimain::default_av_object_palette::recurse_and_add_objects(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
            };
        }
        if head_b != 0 {
            let no_a = head_a == 0;
            e.vcall(head_b, 0x114, &args![no_a]);
            e.vcall(head_b, 0x11c, &args![no_a]);
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(head_b),
                    engine_core::Ptr::new(0x011f_426c)
                )
            );
            e.vcall(root, 0xdc, &args![head_b, 1u32]);
            e.mem.set_u32(head_b + 0xe8, actor.addr());
            {
                let arg0 = head_b;
                let arg1 = palette;
                engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_e870, crate::nimain::default_av_object_palette::recurse_and_add_objects(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
            };
            e.vcall(head_b, 0x128, &args![root, 1u32]);
        }
        let mut target = if head_a != 0 {
            e.vcall(head_a, 0x100, &args![]).u32()
        } else {
            0
        };
        if target == 0 {
            target = if head_b != 0 {
                e.vcall(head_b, 0x100, &args![]).u32()
            } else {
                0
            };
        }
        if target != 0 {
            e.vcall(target, 0xb4, &args![0.0f32, 1u32, 1u32, 1u32, 1u32, 0u32]);
        }
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(pointer_b))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(pointer_a))
        );
    }
    update_node(e, root);
}

fn is_special_weapon(e: &mut Engine, form: u32) -> bool {
    form_type_of(e, form) == 0x28
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004c_0bf0,
            crate::forms::operations::inventorychanges_test_in_order(
                e,
                crate::word_as(Ptr::<()>::new(form))
            )
        )
}

fn list_head(e: &mut Engine, this: Ptr<ItemChange>) -> u32 {
    e.get(this, ItemChange::pExtraObjectList).addr()
}

fn load_face(e: &mut Engine, this: Ptr<TESNPC>, buffer: Ptr, changed: &mut u8) {
    let base = this.addr();
    let uses_alternate = e.with_stack(4, |e, flag| {
        e.mem.set_u8(flag.addr(), 0);
        engine_core::typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(flag), crate::word_as(1u32)); registers buffer, flag, 1u32);
        e.mem.u8(flag.addr()) != 0
    });
    let mut coordinate = base + 0x134;
    if uses_alternate {
        if e.get(this, TESNPC::pAlternateFaceOffsetCoord).is_null() {
            let memory = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0x84u32)
            )
            .addr();
            let array = if memory != 0 {
                e.mem.set_u32(memory, 4);
                e.call(
                    VECTOR_CONSTRUCTOR_ITERATOR,
                    &args![memory + 4, 0x20u32, 4u32, 0x0044_9610u32, 0x0044_9680u32],
                );
                memory + 4
            } else {
                0
            };
            e.set(this, TESNPC::pAlternateFaceOffsetCoord, Ptr::new(array));
            let alternate = e.get(this, TESNPC::pAlternateFaceOffsetCoord);
            engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0065_21f0,
                crate::facegen::coords::init_coordinates(e, crate::word_as(alternate))
            );
        }
        coordinate = e.get(this, TESNPC::pAlternateFaceOffsetCoord).addr();
    }
    e.with_stack(0x10, |e, locals| {
        let value = locals.addr();
        let iterator = locals.addr() + 4;
        for row in 0..2u32 {
            for column in 0..2u32 {
                let matrix = coordinate + row * 0x40 + column * 0x20;
                let width = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(matrix))
                );
                let height = engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x0044_1110,
                    crate::pathing::location::world_space(e, crate::word_as(matrix))
                );
                for x in 0..width {
                    for y in 0..height {
                        e.mem.set_f32(value, 0.0);
                        engine_core::typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(value), crate::word_as(4u32)); registers buffer, value, 4u32);
                        let at = e
                            .call(MATRIX_ITERATOR_AT, &args![matrix, iterator, x])
                            .u32();
                        let element = engine_core::typed_call!(
                            crate::env::FAMILY,
                            0x0062_9ab0,
                            crate::env::loadedareabound::fn_00629ab0(
                                e,
                                crate::word_as(at),
                                crate::word_as(y)
                            )
                        )
                        .addr();
                        let read = e.mem.f32(value);
                        if e.mem.f32(element) != read {
                            let at = e
                                .call(MATRIX_ITERATOR_AT, &args![matrix, iterator, x])
                                .u32();
                            let element = engine_core::typed_call!(
                                crate::env::FAMILY,
                                0x0062_9ab0,
                                crate::env::loadedareabound::fn_00629ab0(
                                    e,
                                    crate::word_as(at),
                                    crate::word_as(y)
                                )
                            )
                            .addr();
                            e.mem.set_f32(element, read);
                            *changed |= 8;
                        }
                    }
                }
            }
        }
    });
    let old_hair = e.get(this, TESNPC::pHair);
    let old_eyes = e.get(this, TESNPC::pEyeColor);
    let old_length = e.get(this, TESNPC::fHairLength);
    let old_color = e.get(this, TESNPC::iHairColor);

    let old_color_float = to_float(old_color as f64);
    let hair = load_form_cast(e, buffer, TYPE_TES_HAIR);
    e.set(this, TESNPC::pHair, Ptr::new(hair));
    let eyes = load_form_cast(e, buffer, TYPE_TES_EYES);
    e.set(this, TESNPC::pEyeColor, Ptr::new(eyes));
    engine_core::typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(base + 0x1bc), crate::word_as(4u32)); registers buffer, base + 0x1bc, 4u32);
    engine_core::typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(base + 0x1d8), crate::word_as(4u32)); registers buffer, base + 0x1d8, 4u32);
    let mut parts_differ = false;
    let version = e.vcall(buffer.addr(), 0, &args![]).u8();
    if version >= 0xe {
        e.with_stack(0x18, |e, locals| {
            let array = locals.addr();
            let cell = locals.addr() + 0x14;
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_ba40,
                crate::forms::operations::bs_simple_array_construct(e, crate::word_as(array))
            );
            let mut node = base + 0x1dc;
            while node != 0 {
                let item_cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let part = e.mem.u32(item_cell);
                e.mem.set_u32(cell, part);
                if part != 0 {
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x007c_b2e0,
                        crate::ai::components::hitdata_update_array_reserve_slot(
                            e,
                            crate::word_as(array),
                            crate::word_as(cell)
                        )
                    );
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(base + 0x1dc))
            );
            let count = engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_4a60,
                crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
            );
            for _ in 0..count {
                let part = load_form_cast(e, buffer, TYPE_BGS_HEAD_PART);
                e.mem.set_u32(cell, part);
                if part != 0 {
                    crate::forms::unplaced_a_005::prepend(e, base + 0x1dc, cell);
                }
            }
            let mut node = base + 0x1dc;
            while node != 0 {
                let item_cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let part = e.mem.u32(item_cell);
                e.mem.set_u32(cell, part);
                if part != 0 {
                    let index = e
                        .call(0x0071_9b20, &args![array, cell, 0u32, 0x009a_3830u32])
                        .i32();
                    if index == -1 {
                        parts_differ = true;
                        break;
                    }
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x009a_4320,
                        crate::ai::methods::bs_simple_array_body_part_move_items(
                            e,
                            crate::word_as(array),
                            crate::word_as(index),
                            1u32
                        )
                    );
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array)) != 0 {
                parts_differ = true;
            }
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_bae0,
                crate::forms::operations::bs_simple_array_destruct(e, crate::word_as(array))
            );
        });
    }
    let new_color = e.get(this, TESNPC::iHairColor);
    if parts_differ
        || old_hair != e.get(this, TESNPC::pHair)
        || old_eyes != e.get(this, TESNPC::pEyeColor)
        || old_length != e.get(this, TESNPC::fHairLength)
        || f64::from(new_color) != f64::from(old_color_float)
    {
        *changed |= 8;
    }
}

fn load_form_cast(e: &mut Engine, buffer: Ptr, target: u32) -> u32 {
    let id = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    );
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(NPC_TYPE_TES_FORM),
            crate::word_as(target),
            0u32
        )
    )
}

fn log_adding_reference(e: &mut Engine, this: Ptr<InventoryChanges>, format: u32, reference: u32) {
    let owner = e.get(this, InventoryChanges::pRef).addr();
    let owner_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
    let owner_name = e.vcall(owner, FORM_NAME_SLOT, &args![]).u32();
    let reference_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
    let reference_name = e.vcall(reference, FORM_NAME_SLOT, &args![]).u32();
    e.call(
        SAVE_LOAD_LOG,
        &args![format, reference_name, reference_id, owner_name, owner_id],
    );
}

fn most_desirable(
    e: &mut Engine,
    this: Ptr<TESContainer>,
    actor: Ptr,
    target_type: u32,
    accept: impl Fn(&mut Engine, u32) -> bool,
) -> u32 {
    let mut node = container_list_head(e, this.addr());
    let mut best_value = x87_quiet(f32::from_bits(e.global::<u32>(LOWEST_FLOAT)));
    let mut best = 0u32;
    while node != 0 {
        let item = node_item(e, node);
        if item != 0 {
            let container_object = e.mem.u32(item + 4);
            let cast = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(container_object),
                    0u32,
                    crate::word_as(CONTAINER_TYPE_TES_BOUND_OBJECT),
                    crate::word_as(target_type),
                    0u32
                )
            );
            if cast != 0 && accept(e, cast) {
                let value = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005f_0d60,
                    crate::forms::actor_base::get_desirability(
                        e,
                        crate::word_as(actor),
                        crate::word_as(cast)
                    )
                );
                if best_value < value {
                    best_value = x87_quiet(value);
                    best = cast;
                }
            }
        }
        node = node_next(e, node);
    }
    best
}

fn new_container_object(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x0cu32)
    )
    .addr();
    if block == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_18b0,
            crate::forms::lifecycle::tescontainer_construct(
                e,
                crate::word_as(Ptr::<()>::new(block))
            )
        )
        .addr()
    }
}

fn new_extra_data_list(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x20u32)
    )
    .addr();
    if block == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0041_0360,
            crate::cell_refs::extra_list::data_list_new(e, crate::word_as(block))
        )
    }
}

fn new_item_extra(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x0cu32)
    )
    .addr();
    if block == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_e690,
            crate::forms::container_item_extra::construct(e, crate::word_as(block))
        )
    }
}

fn no_unequip_message(e: &mut Engine, _actor: u32) {
    let text = e
        .call(
            0x004c_69f0,
            &engine_core::args![Ptr::<()>::new(NO_UNEQUIP_MESSAGE_OBJECT)],
        )
        .u32();
    let duration = e.global::<f32>(MESSAGE_DURATION);
    e.call(
        SHOW_MESSAGE,
        &args![text, 0u32, MESSAGE_ICON, 0u32, duration, 0u32],
    );
}

pub(crate) fn process_of(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

fn rate_armor(e: &mut Engine, armor: u32, health: f32) -> f32 {
    let rating = e
        .call(0x004b_e060, &engine_core::args![Ptr::<()>::new(armor)])
        .f32();
    let whole = crate::word_as::<u16>(truncate_to_i32(rating as f64));
    let calculated = e
        .call(CALC_ARMOR_RATING, &args![u32::from(whole), health])
        .f32();
    let threshold = e
        .call(0x004b_e180, &engine_core::args![Ptr::<()>::new(armor)])
        .f32();
    to_float(threshold as f64 + calculated as f64)
}

fn rate_weapon(
    e: &mut Engine,
    actor: u32,
    weapon: u32,
    fraction: f32,
    entry: u32,
    ammunition: u32,
) -> f32 {
    engine_core::typed_call!(crate::forms::FAMILY, 0x0064_6060, crate::forms::impact_records::combat_rating(e, crate::word_as(actor), crate::word_as(weapon), crate::word_as(fraction), crate::word_as(0u32), crate::word_as(entry), crate::word_as(ammunition)); registers actor, weapon, fraction, 0u32, entry, ammunition)
    .f32()
}

fn ref_persists(e: &mut Engine, site: u32, reference: u32) -> bool {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        if let Some(persists) = e.site(site, &[reference]) {
            return persists != 0;
        }
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_53d0,
        crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(reference))
    )
}

pub(crate) fn reference_base_form(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
}

fn reference_health_is_unset(e: &mut Engine, reference: u32) -> bool {
    let list = reference_extra_list(e, reference);
    let health = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_86f0,
        crate::extra_data::access::health(e, crate::word_as(list))
    );
    health as f64 == e.global::<f64>(MINUS_ONE_DOUBLE)
}

fn refresh_node(e: &mut Engine, node: u32) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(node))
    );
    e.vcall(node, 0xbc, &args![]);
    update_node(e, node);
}

fn removal_owner(e: &mut Engine, actor: u32) -> u32 {
    if e.vcall(actor, 0x100, &args![]).bool() {
        let list = reference_extra_list(e, actor);
        let mut owner = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_16f0,
            crate::extra_data::followers::lev_crea_original_base(e, crate::word_as(list))
        );
        if owner == 0 {
            owner = reference_base_form(e, actor);
        }
        owner
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(actor))
        )
    }
}

fn remove_item_hotkey(e: &mut Engine, drop_flag: u8, extra: u32, target: u32, count: i32) {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(0x004c_3976, &[u32::from(drop_flag), extra, target])
            .is_some()
    {
        return;
    }
    if (drop_flag != 0 || target != 0)
        && extra != 0
        && engine_core::typed_call!(crate::dispatch::FAMILY, 0x0041_0220, crate::dispatch::extra::get_extra_data(e, crate::word_as(extra), crate::word_as(0x4au32)); words extra, 0x4au32).addr() != 0
        && engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8770, crate::extra_data::access::count(e, crate::word_as(extra))) as i16 as i32 == count
    {
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_dec0, crate::extra_data::more_setters::remove_hot_key(e, crate::word_as(extra)));
    }
}

fn remove_ownership_from_lists(e: &mut Engine, entry: u32) {
    let mut node = e.mem.u32(entry);
    while node != 0 && list_item(e, node) != 0 {
        let list = list_item(e, node);
        node = list_next(e, node);
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_aed0,
            crate::extra_data::setters::remove_ownership(e, crate::word_as(list))
        );
    }
}

fn replace_best_weapon(e: &mut Engine, best: &mut u32, weapon: u32, extra: Option<u32>) {
    delete_item_change(e, *best);
    *best = new_default_item_change(e);
    e.mem.set_u32(*best + 8, weapon);
    if let Some(extra) = extra {
        let node = new_list_node(e);
        e.mem.set_u32(*best, node);
        list_call_with_item(e, LIST_ADD, node, extra);
    }
}

fn rerun_duplicate_scripts(e: &mut Engine, entry: u32) {
    let mut outer = e.mem.u32(entry);
    while outer != 0 && list_item(e, outer) != 0 {
        let list = list_item(e, outer);
        if list != 0
            && engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8800,
                crate::extra_data::access::script(e, crate::word_as(list))
            ) != 0
        {
            let mut inner = list_next(e, outer);
            while inner != 0 && list_item(e, inner) != 0 {
                let other = list_item(e, inner);
                if list == other {
                    list_pop_head(e, inner);
                    let created = new_extra_list(e);
                    let script = engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8800,
                        crate::extra_data::access::script(e, crate::word_as(list))
                    );
                    engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_9ed0,
                        crate::extra_data::access::set_script(
                            e,
                            crate::word_as(created),
                            crate::word_as(script)
                        )
                    );
                    attach_script_events(e, created);
                    let reference = new_temporary_reference(e);
                    let locals = engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8830,
                        crate::extra_data::access::script_locals(e, crate::word_as(created))
                    );
                    let script = engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8800,
                        crate::extra_data::access::script(e, crate::word_as(list))
                    );
                    e.call(SCRIPT_RUN, &args![script, reference, locals, 0u32, 0u32]);
                    list_call_with_item(e, LIST_ADD_TAIL, inner, created);
                    inner = list_next(e, outer);
                } else {
                    inner = list_next(e, inner);
                }
            }
        }
        outer = list_next(e, outer);
    }
}

fn resolve_form_id(e: &mut Engine, this: Ptr<TESNPC>, form_id: u32, target: u32) -> (Ptr, u32) {
    let file = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4e60,
        crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(0xffff_ffffu32))
    );
    let (form, resolved) = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), form_id);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(slot), crate::word_as(file))
        );
        let resolved = e.mem.u32(slot.addr());
        (
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(resolved))
            ),
            resolved,
        )
    });
    let cast = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(NPC_TYPE_TES_FORM),
            crate::word_as(target),
            0u32
        )
    ))
    .ptr();
    (cast, resolved)
}

fn run_form_scripts(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    entry: u32,
    form_script: u32,
    delete_reference: bool,
) {
    let head = e.mem.u32(entry);
    if head == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, head)) {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_1960,
            crate::forms::inventory_stacks::collect_scripted_stacks(e, crate::word_as(this))
        );
        return;
    }
    let listed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(head))
    ))
    .u32() as i32;
    let missing = entry_number(e, entry) - listed;
    let mut cursor = head;
    while cursor != 0 && list_item(e, cursor) != 0 {
        let list = list_item(e, cursor);
        if list != 0
            && engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8800,
                crate::extra_data::access::script(e, crate::word_as(list))
            ) == 0
        {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_9ed0,
                crate::extra_data::access::set_script(
                    e,
                    crate::word_as(list),
                    crate::word_as(form_script)
                )
            );
            attach_script_events(e, list);
            let reference = new_temporary_reference(e);
            let locals = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8830,
                crate::extra_data::access::script_locals(e, crate::word_as(list))
            );
            let entry_script = e
                .inline_helper()
                .call(0x004b_de40, &args![Ptr::<()>::new(entry)])
                .u32();
            e.call(
                SCRIPT_RUN,
                &args![entry_script, reference, locals, 0u32, 0u32],
            );
            if delete_reference && reference != 0 {
                e.vcall(reference, 0x10, &args![1u32]);
            }
        }
        cursor = list_next(e, cursor);
    }
    let list_head = e.mem.u32(entry);
    for _ in 0..missing.max(0) {
        let created = new_extra_list(e);
        let entry_script = e
            .inline_helper()
            .call(0x004b_de40, &args![Ptr::<()>::new(entry)])
            .u32();
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_9ed0,
            crate::extra_data::access::set_script(
                e,
                crate::word_as(created),
                crate::word_as(entry_script)
            )
        );
        attach_script_events(e, created);
        let reference = new_temporary_reference(e);
        let locals = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8830,
            crate::extra_data::access::script_locals(e, crate::word_as(created))
        );
        e.call(
            SCRIPT_RUN,
            &args![form_script, reference, locals, 0u32, 0u32],
        );
        if reference != 0 {
            e.vcall(reference, 0x10, &args![1u32]);
        }
        list_call_with_item(e, LIST_ADD, list_head, created);
    }
}

fn save_load_game(e: &mut Engine) -> u32 {
    e.global::<u32>(SAVE_LOAD_GAME_GLOBAL)
}

fn set_entry_number(e: &mut Engine, entry: u32, value: i32) {
    e.set(Ptr::<ItemChange>::new(entry), ItemChange::iNumber, value);
}

fn set_reference_health(e: &mut Engine, reference: u32, health: u32) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8bd0,
        crate::cell_refs::reference_streams::set_reference_health(
            e,
            crate::word_as(reference),
            crate::word_as(to_float(health as u64 as f64))
        )
    );
}

fn shape_size_in_range(e: &mut Engine, data: u32) -> bool {
    if data == 0 {
        return false;
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(data))
    ))
    .i32()
        >= 8
        && {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0044_1110,
                crate::pathing::location::world_space(e, crate::word_as(data))
            ))
            .i32()
                <= 0xc
        }
}

fn split_extra_list(e: &mut Engine, source: u32) -> u32 {
    let created = new_extra_list(e);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_1ec0,
        crate::extra_data::copy::copy_list(e, crate::word_as(created), crate::word_as(source))
    );
    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(created), crate::word_as(1u32)); words created, 1u32);
    let count = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8770,
        crate::extra_data::access::count(e, crate::word_as(source))
    ) as i16 as i32;
    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(source), crate::word_as(count - 1)); words source, count - 1);
    let key = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_de90,
        crate::extra_data::more_setters::hot_key(e, crate::word_as(source))
    ) as i8;
    if key >= 0 {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_dec0,
            crate::extra_data::more_setters::remove_hot_key(e, crate::word_as(source))
        );
    }
    created
}

fn trim_extra_lists(e: &mut Engine, entry: u32, total: u32) {
    let mut list = e.mem.u32(entry);
    if list == 0 {
        return;
    }
    while total
        < engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(list))
        ))
        .u32()
    {
        let popped = list_item(e, list);
        list_pop_head(e, list);
        if popped != 0 {
            let destination = list_item(e, list);
            if destination != 0 {
                let mut data = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, popped));
                while data != 0 {
                    let kind = engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x004f_1540,
                        crate::dispatch::refs::extra_kind(e, crate::word_as(data))
                    ) as u32;
                    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0041_0220, crate::dispatch::extra::get_extra_data(e, crate::word_as(destination), crate::word_as(kind)); words destination, kind).addr() != 0 {
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0041_0020, crate::cell_refs::extra_list::remove_extra(e, crate::word_as(popped), crate::word_as(data), true); words popped, data, 1u32);
                    } else {
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0041_0020, crate::cell_refs::extra_list::remove_extra(e, crate::word_as(popped), crate::word_as(data), false); words popped, data, 0u32);
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_ff60, crate::cell_refs::extra_list::add_extra(e, crate::word_as(destination), crate::word_as(data)));
                    }
                    data = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, popped));
                }
            }
            delete_object(e, popped);
        }
    }
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let head = e.mem.u32(entry);
        if head != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, crate::word_as(head), 1u32)
            );
        }
        e.mem.set_u32(entry, 0);
    } else {
        list = e.mem.u32(entry);
    }
    while list != 0 && list_item(e, list) != 0 {
        let item = list_item(e, list);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_fe20,
            crate::cell_refs::extra_list::items_in_list(e, crate::word_as(item))
        ))
        .u32()
            < 1
        {
            list_pop_head(e, list);
            let head = e.mem.u32(entry);
            if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, head)) {
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0047_0470,
                    crate::scene::containers::list_clear(e, crate::word_as(list))
                );
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0047_02f0,
                    crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
                );
                list = 0;
                e.mem.set_u32(entry, 0);
            } else {
                list = e.mem.u32(entry);
            }
        } else {
            list = list_next(e, list);
        }
    }
}

fn truncate_to_low_word(value: f64) -> u32 {
    let bytes = engine_core::x87::fistp_chop64(value).to_le_bytes();
    u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn unequip_refreshes_worn(e: &mut Engine, biped: u32) -> bool {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_0d10,
        crate::forms::fields::tes_biped_model_form_is_power_armor(e, crate::word_as(biped))
    ) || engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004c_0bd0,
        crate::forms::fields::inventorychanges_test_bit_7_at_8(
            e,
            crate::word_as(Ptr::<()>::new(biped))
        )
    )
}

fn update_node(e: &mut Engine, node: u32) {
    e.with_stack(0x10, |e, data| {
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(data), 0.0f32, 0u8, 0u8); words data, 0.0f32, 0u32, 0u32);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(node), crate::word_as(data)));
    });
}

fn weapon_list_health(e: &mut Engine, weapon: u32, extra: u32) -> f32 {
    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0041_0220, crate::dispatch::extra::get_extra_data(e, crate::word_as(extra), crate::word_as(0x25u32)); words extra, 0x25u32).addr() != 0 {
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_86f0, crate::extra_data::access::health(e, crate::word_as(extra)))
    } else {
        to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x0048_73d0, crate::forms::methods::tes_health_form_get_form_health(e, crate::word_as(weapon))) as u64 as f64)
    }
}

pub(crate) fn with_item_slot<R>(
    e: &mut Engine,
    item: u32,
    body: impl FnOnce(&mut Engine, u32) -> R,
) -> R {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        body(e, slot.addr())
    })
}

// Typed from 00481700
pub fn tes_container_free_object_list(e: &mut Engine, this: Ptr<TESContainer>) {
    let head = container_list_head(e, this.addr());
    loop {
        let item = node_item(e, head);
        if item == 0 {
            break;
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_1760,
            crate::forms::methods::tescontainer_destruct(
                e,
                crate::word_as(Ptr::<()>::new(item)),
                1u32
            )
        );
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(head))
        );
    }
}

// Typed from 00481790
pub fn remove_item(e: &mut Engine, this: Ptr<TESContainer>, item: Ptr<ContainerObject>) {
    if item.is_null() {
        return;
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item.addr());
        let head = container_list_head(e, this.addr());
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(head),
                crate::word_as(slot)
            )
        );
        let item = e.mem.u32(slot.addr());
        if item != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_1760,
                crate::forms::methods::tescontainer_destruct(
                    e,
                    crate::word_as(Ptr::<()>::new(item)),
                    1u32
                )
            );
        }
    });
}

// Typed from 004817f0
pub fn add_record_item(
    e: &mut Engine,
    this: Ptr<TESContainer>,
    record: Ptr,
) -> Ptr<ContainerObject> {
    if record.is_null() {
        return Ptr::NULL;
    }

    container_list_head(e, this.addr());
    let item: Ptr<ContainerObject> = Ptr::new(new_container_object(e));
    let container_object = e.mem.u32(record.addr());
    e.set(item, ContainerObject::pObj, container_object);
    let count = e.mem.i32(record.addr() + 4);
    e.set(item, ContainerObject::i_count, count);
    Ptr::new(add_to_list(e, this.addr(), item.addr()))
}

// Typed from 004818e0
pub fn merge_container_item(
    e: &mut Engine,
    this: Ptr<TESContainer>,
    container_object: u32,
    count: i32,
    extra: u32,
) -> Ptr<ContainerObject> {
    if container_object == 0 || count == 0 {
        return Ptr::NULL;
    }
    let mut found = 0u32;
    let mut node = container_list_head(e, this.addr());
    while node != 0 && !node_is_empty(e, node) {
        found = node_item(e, node);
        if e.mem.u32(found + 4) == container_object {
            let theirs = e.mem.u32(found + 8);
            if theirs != 0 {
                if extra != 0
                    && !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0040_e920,
                        crate::forms::inventory_updates::get_offset(
                            e,
                            crate::word_as(theirs),
                            crate::word_as(extra)
                        )
                    ))
                    .bool()
                {
                    break;
                }
            } else if extra == 0 {
                break;
            }
        }
        found = 0;
        node = node_next(e, node);
    }
    if found != 0 {
        let total = e.mem.i32(found).wrapping_add(count);
        e.mem.set_i32(found, total);
        return Ptr::new(found);
    }
    let item: Ptr<ContainerObject> = Ptr::new(new_container_object(e));
    e.set(item, ContainerObject::i_count, count);
    e.set(item, ContainerObject::pObj, container_object);
    if extra != 0 {
        let copy = new_item_extra(e);
        e.set(item, ContainerObject::pItemExtra, copy);
        let copy = e.get(item, ContainerObject::pItemExtra);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_e980,
            crate::forms::methods::initialize_offset(
                e,
                crate::word_as(copy),
                crate::word_as(extra)
            )
        );
    }
    Ptr::new(add_to_list(e, this.addr(), item.addr()))
}

// Typed from 00481bb0
pub fn tes_container_init_item(e: &mut Engine, this: Ptr<TESContainer>, owner: Ptr) {
    e.with_stack(4, |e, slot| {
        let mut node = container_list_head(e, this.addr());
        let mut previous = 0u32;
        while node != 0 && !node_is_empty(e, node) {
            let item = node_item(e, node);
            e.mem.set_u32(slot.addr(), item);
            {
                let parameters = args![Ptr::<()>::new(item), owner];
                e.inline_helper().call(0x0048_1390, &parameters);
            };
            let item = e.mem.u32(slot.addr());
            if e.mem.u32(item + 4) == 0 {
                if previous != 0 {
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5330,
                        crate::ai::combat_behavior::remove_list_item_by_pointer(
                            e,
                            crate::word_as(previous),
                            crate::word_as(slot)
                        )
                    );
                    node = node_next(e, previous);
                } else {
                    engine_core::typed_call!(
                        crate::sky::FAMILY,
                        0x0063_f7b0,
                        crate::sky::runs::pop_first_node(e, crate::word_as(node))
                    );
                }
                let item = e.mem.u32(slot.addr());
                if item != 0 {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_1760,
                        crate::forms::methods::tescontainer_destruct(
                            e,
                            crate::word_as(Ptr::<()>::new(item)),
                            1u32
                        )
                    );
                }
                e.mem.set_u32(slot.addr(), 0);
            } else {
                previous = node;
                node = node_next(e, node);
            }
        }
    });
}

// Typed from 00481f30
pub fn can_hold_type(_e: &mut Engine, form_type: u8) -> bool {
    matches!(
        form_type,
        0x18 | 0x19
            | 0x1a
            | 0x1d
            | 0x1e
            | 0x1f
            | 0x28
            | 0x29
            | 0x2e
            | 0x2f
            | 0x31
            | 0x32
            | 0x34
            | 0x67
            | 0x6c
            | 0x73
            | 0x74
    )
}

// Typed from 004821a0
pub fn give_items(e: &mut Engine, this: Ptr<TESContainer>, target: Ptr, quiet: u8) {
    if target.is_null() {
        return;
    }
    let actor = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(target),
            0u32,
            crate::word_as(CONTAINER_TYPE_TES_OBJECT_REFR),
            crate::word_as(CONTAINER_TYPE_ACTOR),
            0u32
        )
    );
    let mut last: Ptr<ContainerObject> = Ptr::NULL;
    let mut node = container_list_head(e, this.addr());
    while node != 0 {
        let item: Ptr<ContainerObject> = Ptr::new(node_item(e, node));
        if !item.is_null() {
            let container_object = e.get(item, ContainerObject::pObj);
            let script = Ptr::<()>::new(typed_call!(crate::cell_refs::FAMILY,0x0048_26d0,crate::cell_refs::script::form_script(e,container_object); inline)).addr();
            let count = e.get(item, ContainerObject::i_count);
            last = item;
            if script != 0 {
                let mut copy = 0i32;
                while copy < count {
                    give_scripted_copy(e, target, actor, item, script);
                    copy += 1;
                }
            } else {
                let mut list = 0u32;
                if e.get(item, ContainerObject::pItemExtra) != 0 {
                    list = new_extra_data_list(e);
                    let count = crate::word_as::<u16>(e.get(item, ContainerObject::i_count));
                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(list), crate::word_as(count as u32)); words list, count as u32);
                    let container_object = e.get(item, ContainerObject::pObj);
                    let health = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_72e0,
                        crate::forms::record_loaders::health_component(
                            e,
                            crate::word_as(container_object)
                        )
                    );
                    let extra = e.get(item, ContainerObject::pItemExtra);
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0040_ea20,
                        crate::forms::shared_queries::apply_item_extra(e, extra, list, health)
                    );
                }
                let container_object = e.get(item, ContainerObject::pObj);
                let count = e.get(item, ContainerObject::i_count);
                if actor != 0 {
                    e.vcall(
                        actor,
                        ACTOR_ADD_ITEM_SLOT,
                        &args![container_object, list, count],
                    );
                } else {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0057_4fa0,
                        crate::forms::unplaced_a_005::inventory::ref_add_item(
                            e,
                            crate::word_as(target),
                            crate::word_as(container_object),
                            crate::word_as(list),
                            crate::word_as(count)
                        )
                    );
                }
            }
        }
        node = node_next(e, node);
    }

    if actor != e.global::<u32>(CONTAINER_PLAYER) || last.is_null() || quiet != 0 {
        return;
    }
    e.with_stack(8, |e, text| {
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37b0, crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text)));
        if e.get(last, ContainerObject::i_count) > 1 {
            let added = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(SETTING_ADD_ITEM_TO_INVENTORY)));
            let plural = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(SETTING_PLURAL)));
            let container_object = e.get(last, ContainerObject::pObj);
            let name = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_2720, crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(Ptr::<()>::new(container_object)))).addr();
            let count = e.get(last, ContainerObject::i_count);
            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, CONTAINER_FORMAT_COUNT_NAME, count, name, plural, added]); words text, CONTAINER_FORMAT_COUNT_NAME, count, name, plural, added);
        } else {
            let added = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(SETTING_ADD_ITEM_TO_INVENTORY)));
            let container_object = e.get(last, ContainerObject::pObj);
            let name = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_2720, crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(Ptr::<()>::new(container_object)))).addr();
            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, CONTAINER_FORMAT_NAME, name, added]); words text, CONTAINER_FORMAT_NAME, name, added);
        }
        let container_object = e.get(last, ContainerObject::pObj);
        let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(container_object)); registers container_object).u32();


        if matches!(
            form_type,
            0x18 | 0x19
                | 0x1e
                | 0x1f
                | 0x28
                | 0x29
                | 0x2e
                | 0x2f
                | 0x32
                | 0x67
                | 0x6c
                | 0x73
                | 0x74
        ) {
            let sound = if quiet != 0 {
                0
            } else {
                let player = e.global::<u32>(CONTAINER_PLAYER);
                let container_object = e.get(last, ContainerObject::pObj);
                engine_core::typed_call!(crate::ai::FAMILY, 0x008a_dcf0, crate::ai::actor_life_state::pick_up_sound_name(e, crate::word_as(player), crate::word_as(container_object), 1u8, 0u8); words player, container_object, 1u32, 0u32)
            };
            let message = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
            let time = x87_quiet_bits(e.global::<u32>(CONTAINER_MESSAGE_TIME));
            e.call(
                CONTAINER_SHOW_MESSAGE,
                &args![message, 0u32, GIFT_ICON, sound, time, 0u32],
            );
        }
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(text)));
    });
}

// Typed from 00482770
pub fn add_to_changes(e: &mut Engine, this: Ptr<TESContainer>, source: u32, changes: Ptr) {
    if changes.is_null() {
        return;
    }
    let mut added = false;
    let mut node = container_list_head(e, this.addr());
    while node != 0 && !node_is_empty(e, node) {
        let item: Ptr<ContainerObject> = Ptr::new(node_item(e, node));
        if !item.is_null() {
            added = true;
            let list = new_extra_data_list(e);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_d280,
                crate::extra_data::packages::set_leveled_item_index(
                    e,
                    crate::word_as(list),
                    crate::word_as(source)
                )
            );
            let count = crate::word_as::<u16>(e.get(item, ContainerObject::i_count));
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(list), crate::word_as(count as u32)); words list, count as u32);
            if e.get(item, ContainerObject::pItemExtra) != 0 {
                let container_object = e.get(item, ContainerObject::pObj);
                let health = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_72e0,
                    crate::forms::record_loaders::health_component(
                        e,
                        crate::word_as(container_object)
                    )
                );
                let extra = e.get(item, ContainerObject::pItemExtra);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0040_ea20,
                    crate::forms::shared_queries::apply_item_extra(e, extra, list, health)
                );
            }
            let count = e.get(item, ContainerObject::i_count);
            let container_object = e.get(item, ContainerObject::pObj);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004c_29a0,
                crate::forms::actor_inventory::add_object(
                    e,
                    crate::word_as(changes),
                    crate::word_as(container_object),
                    crate::word_as(list),
                    crate::word_as(count)
                )
            );
        }
        node = node_next(e, node);
    }
    if !added || typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, changes)) == 0 {
        return;
    }
    let first = e.global::<u32>(MAIN_OBJECT);
    if !(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004f_1540,
        crate::dispatch::refs::extra_kind(e, crate::word_as(first))
    ) != 0)
    {
        return;
    }
    let second = e.global::<u32>(SAVE_LOAD_STATE);
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(second))
    ) {
        let second = e.global::<u32>(SAVE_LOAD_STATE);
        if !engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_2e90,
            crate::game_update::tes_cells::keeps_current_grid(e, crate::word_as(second))
        ) {
            return;
        }
    }
    let form = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, changes));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4b90,
        crate::forms::tesform::force_change(
            e,
            crate::word_as(form),
            crate::word_as(CHANGE_FLAG_INVENTORY)
        )
    );
}

// Typed from 00482910
pub fn best_container_weapon(e: &mut Engine, this: Ptr<TESContainer>, actor: Ptr) -> u32 {
    most_desirable(e, this, actor, CONTAINER_TYPE_TES_OBJECT_WEAP, |_, _| true)
}

// Typed from 004829c0
pub fn best_container_armor(e: &mut Engine, this: Ptr<TESContainer>, actor: Ptr, slot: i32) -> u32 {
    most_desirable(
        e,
        this,
        actor,
        CONTAINER_TYPE_TES_OBJECT_ARMO,
        |e, armor| {
            slot != -1
                && engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_0af0,
                    crate::forms::biped::fills_slot(
                        e,
                        crate::word_as(armor + ARMOR_BIPED_MODEL_FORM),
                        crate::word_as(slot),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                )
        },
    )
}

// Typed from 004be930
pub fn item_change_load_game(e: &mut Engine, this: Ptr<ItemChange>) {
    let save = save_load_game(e);
    let mut length = 0u16;
    let mut block = 0u32;

    e.with_stack(0x10, |e, locals| {
        let (tag, form_id_slot, length_slot, count_slot) = (
            locals.addr(),
            locals.addr() + 4,
            locals.addr() + 8,
            locals.addr() + 12,
        );
        if engine_core::typed_call!(crate::forms::FAMILY, 0x0086_2110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(save)); registers save).bool() {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0085_79e0, crate::forms::operations::tessaveloadgame_invoke_memcpy_2(e, crate::word_as(save), crate::word_as(tag), crate::word_as(4u32)); registers save, tag, 4u32);
            if e.mem.u32(tag) != 0x424c_4f4b {
                let current = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_d3c0,
                    crate::forms::fields::read_u32_at_84(e, crate::word_as(save))
                );
                if current != 0 {
                    let form_id = e.mem.u32(current);
                    let form = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_39c0,
                        crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
                    );
                    let name = e.vcall(form, FORM_NAME_SLOT, &args![]).u32();
                    let version = e.mem.u8(current + 9) as u32;
                    let flags = e.mem.u32(current + 5);
                    e.call(
                        SAVE_LOAD_LOG,
                        &args![
                            0x0101_5718u32,
                            SOURCE_FILE_NAME,
                            0x647u32,
                            form_id,
                            name,
                            version,
                            flags
                        ],
                    );
                } else {
                    let version = engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x008d_f040,
                        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save))
                    ) as u32;
                    e.call(
                        SAVE_LOAD_LOG,
                        &args![0x0101_56a8u32, SOURCE_FILE_NAME, 0x647u32, version],
                    );
                }
            }
            block = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(save))
            );
            engine_core::typed_call!(crate::forms::FAMILY, 0x0085_79e0, crate::forms::operations::tessaveloadgame_invoke_memcpy_2(e, crate::word_as(save), crate::word_as(length_slot), crate::word_as(2u32)); registers save, length_slot, 2u32);
            length = e.mem.u16(length_slot);
        }
        engine_core::typed_call!(crate::forms::FAMILY, 0x0085_7aa0, crate::forms::actor_forms::tes_save_load_game_load_numeric_id(e, crate::word_as(save), crate::word_as(form_id_slot), crate::word_as(4u32)));
        let number = this.addr() + 4;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0085_79e0, crate::forms::operations::tessaveloadgame_invoke_memcpy_2(e, crate::word_as(save), crate::word_as(number), crate::word_as(4u32)); registers save, number, 4u32);
        let form_id = e.mem.u32(form_id_slot);
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
        );
        let cast = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(TYPE_TES_FORM),
                crate::word_as(TYPE_TES_BOUND_OBJECT),
                0u32
            )
        );
        e.set(this, ItemChange::pContainerObj, Ptr::new(cast));
        e.set(this, ItemChange::pExtraObjectList, Ptr::NULL);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0085_79e0, crate::forms::operations::tessaveloadgame_invoke_memcpy_2(e, crate::word_as(save), crate::word_as(count_slot), crate::word_as(4u32)); registers save, count_slot, 4u32);
        let lists = e.mem.i32(count_slot);
        if lists != 0 {
            let node = new_list_node(e);
            e.set(this, ItemChange::pExtraObjectList, Ptr::new(node));
            let mut index = 0;
            while index < lists {
                let extra = new_extra_list(e);
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_4960,
                    crate::extra_data::save_game::load_game(
                        e,
                        crate::word_as(extra),
                        0u32,
                        0u32,
                        0u32
                    )
                );
                let list = list_head(e, this);
                list_call_with_item(e, LIST_ADD_TAIL, list, extra);
                index += 1;
            }
        }
    });
    if engine_core::typed_call!(crate::forms::FAMILY, 0x0086_2110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(save)); registers save).bool() {
        let position = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(save))
        );
        let current = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_d3c0,
            crate::forms::fields::read_u32_at_84(e, crate::word_as(save))
        );
        let expected = (length as u32).wrapping_add(block);

        let (overrun, underrun) = if current != 0 {
            (0x0101_5588u32, 0x0101_5500u32)
        } else {
            (0x0101_54a0u32, 0x0101_5440u32)
        };
        let difference = if position > expected {
            Some((overrun, position - expected))
        } else if position < expected {
            Some((underrun, expected - position))
        } else {
            None
        };
        if current != 0 {
            let form_id = e.mem.u32(current);
            let form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
            );
            if let Some((format, bytes)) = difference {
                let name = e.vcall(form, FORM_NAME_SLOT, &args![]).u32();
                let version = e.mem.u8(current + 9) as u32;
                let flags = e.mem.u32(current + 5);
                e.call(
                    SAVE_LOAD_LOG,
                    &args![
                        format,
                        bytes,
                        SOURCE_FILE_NAME,
                        0x66bu32,
                        form_id,
                        name,
                        version,
                        flags
                    ],
                );
            }
        } else if let Some((format, bytes)) = difference {
            let version = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008d_f040,
                crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save))
            ) as u32;
            e.call(
                SAVE_LOAD_LOG,
                &args![format, bytes, SOURCE_FILE_NAME, 0x66bu32, version],
            );
        }
    }
}

// Typed from 004bffe0
#[allow(clippy::too_many_arguments)]
pub fn equip_item(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    form: u32,
    count: i32,
    actor: u32,
    mut extra: u32,
    worn_flag: u8,
    cannot_wear: u8,
) {
    with_scope_guard(e, 0x960, |e| {
        e.site(0x004c_0032, &[actor, form]);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f0e0,
            crate::forms::methods::inventorychanges_initialize_fcontainerweight(
                e,
                crate::word_as(this)
            )
        );
        let owner = e.get(this, InventoryChanges::pRef).addr();
        if owner != 0 {
            e.vcall(owner, 0x48, &args![0x20u32]);
            let kind = form_type_of(e, form);
            if kind == 0x1a || kind == 0x18 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_0db0,
                    crate::forms::biped::model_of(e, crate::word_as(form))
                );
            }
        }
        let mut entry = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),form,1u32,0u32); inline);
        let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
        let in_container = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_2a90, crate::forms::record_values::tes_container_get_object_count(e, crate::word_as(container), crate::word_as(form)); registers container, form).i32();
        let mut total = in_container;
        if entry != 0 {
            total += e.get(Ptr::<ItemChange>::new(entry), ItemChange::iNumber);
        }
        let mut in_lists = 0i32;
        if entry != 0 && e.mem.u32(entry) != 0 {
            let counted = e
                .inline_helper()
                .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
                .i32();
            in_lists = counted
                + e.inline_helper()
                    .call(0x004b_c980, &args![Ptr::<()>::new(entry)])
                    .i32();
        }
        let mut free = total - in_lists;
        if entry != 0 && e.mem.u32(entry) != 0 {
            let head = e.mem.u32(entry);
            if list_item(e, head) != 0 {
                let first = list_item(e, head);
                if engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8750,
                    crate::extra_data::access::has_leveled_item(e, crate::word_as(first))
                ) {
                    free = in_container - in_lists;
                }
            }
            let mut matched = false;
            if extra != 0 {
                let head = e.mem.u32(entry);
                let held = with_item_slot(e, extra, |e, slot| {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x005f_65d0, crate::forms::record_values::get_offset(e, crate::word_as(head), crate::word_as(slot)); registers head, slot).bool()
                });
                if !held {
                    let mut cursor = e.mem.u32(entry);
                    while cursor != 0 {
                        let candidate = list_item(e, cursor);
                        if candidate == 0 {
                            break;
                        }
                        if !engine_core::typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_27e0,
                            crate::extra_data::copy::compare_list(
                                e,
                                crate::word_as(candidate),
                                crate::word_as(extra)
                            )
                        ) {
                            extra = candidate;
                            matched = true;
                            break;
                        }
                        cursor = list_next(e, cursor);
                    }
                    if !matched {
                        extra = 0;
                    }
                }
            }
        }
        let mut needs_new = true;
        let mut used = 0u32;
        if (extra == 0 && free > 0) || entry == 0 {
            if entry == 0 {
                entry = new_item_change(e, form, 0);
                let list = e.get(this, InventoryChanges::pListofChanges).addr();
                list_call_with_item(e, LIST_ADD_TAIL, list, entry);
                extra = 0;
            }
        } else {
            if e.inline_helper()
                .call(0x004b_ddd0, &args![Ptr::<()>::new(entry), 0])
                .bool()
            {
                return;
            }
            let mut cursor = e.mem.u32(entry);
            while cursor != 0 && needs_new {
                used = list_item(e, cursor);
                if extra != 0 && extra == used {
                    let special = is_special_weapon(e, form);
                    let count_here = engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8770,
                        crate::extra_data::access::count(e, crate::word_as(used))
                    ) as i16;
                    if count_here > 1 && form_type_of(e, form) != 0x29 && !special {
                        extra = split_extra_list(e, used);
                    } else {
                        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_aa20, crate::extra_data::setters::set_worn(e, crate::word_as(used), true, crate::word_as(worn_flag as u32)); words used, 1u32, worn_flag as u32);
                        let number = e.get(Ptr::<ItemChange>::new(entry), ItemChange::iNumber);
                        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(used), crate::word_as(number)); words used, number);
                    }
                    needs_new = false;
                } else if used != 0 && extra == 0 {
                    if engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8770,
                        crate::extra_data::access::count(e, crate::word_as(used))
                    ) as i16
                        == 1
                    {
                        extra = used;
                    } else {
                        let special = is_special_weapon(e, form);
                        let count_here = engine_core::typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_8770,
                            crate::extra_data::access::count(e, crate::word_as(used))
                        ) as i16;
                        if count_here > 1 && form_type_of(e, form) != 0x29 && !special {
                            extra = split_extra_list(e, used);
                        } else {
                            extra = used;
                        }
                    }
                    needs_new = false;
                } else {
                    cursor = list_next(e, cursor);
                }
            }
        }
        if extra != 0 && !e.call(EXTRA_GET_CAN_NOT_WEAR, &args![extra]).bool() {
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_aa20, crate::extra_data::setters::set_worn(e, crate::word_as(extra), true, crate::word_as(worn_flag as u32)); words extra, 1u32, worn_flag as u32);
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(extra), crate::word_as(crate::word_as::<u16>(count) as u32)); words extra, crate::word_as::<u16>(count) as u32);
            needs_new = false;
            ensure_extra_list(e, entry);
            let head = e.mem.u32(entry);
            let held = with_item_slot(e, extra, |e, slot| {
                engine_core::typed_call!(crate::forms::FAMILY, 0x005f_65d0, crate::forms::record_values::get_offset(e, crate::word_as(head), crate::word_as(slot)); registers head, slot).bool()
            });
            if !held {
                list_call_with_item(e, LIST_ADD, head, extra);
            }
            used = extra;
        }
        if needs_new {
            used = new_extra_list(e);
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_aa20, crate::extra_data::setters::set_worn(e, crate::word_as(used), true, crate::word_as(worn_flag as u32)); words used, 1u32, worn_flag as u32);
            if count > 1 {
                engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(used), crate::word_as(crate::word_as::<u16>(count) as u32)); words used, crate::word_as::<u16>(count) as u32);
            }
            ensure_extra_list(e, entry);
            let head = e.mem.u32(entry);
            let held = with_item_slot(e, used, |e, slot| {
                engine_core::typed_call!(crate::forms::FAMILY, 0x005f_65d0, crate::forms::record_values::get_offset(e, crate::word_as(head), crate::word_as(slot)); registers head, slot).bool()
            });
            if !held {
                list_call_with_item(e, LIST_ADD, head, used);
            }
        }
        if used != 0 {
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_ab70, crate::extra_data::setters::set_can_not_wear(e, crate::word_as(used), crate::word_as(cannot_wear as u32)); words used, cannot_wear as u32);
        }
        if e.mem.u32(actor + ACTOR_CURRENT_PROCESS) != 0 {
            announce_equip(e, form, count, actor, used);
        }
    });
}

// Typed from 004c0cf0
#[allow(clippy::too_many_arguments)]
pub fn unequip_item(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    removed: u32,
    form: u32,
    count: i32,
    actor: u32,
    extra: u32,
    worn_flag: u8,
    _unused_1: u32,
    entry: u32,
    matched: u32,
) -> bool {
    e.mem.set_u32(LAST_MERGED_EXTRA_LIST, 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f0e0,
        crate::forms::methods::inventorychanges_initialize_fcontainerweight(
            e,
            crate::word_as(this)
        )
    );
    let mut entry = entry;
    if entry == 0 {
        entry = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),form,1u32,0u32); inline);
    }
    if entry == 0 {
        return true;
    }
    e.mem.set_u8(removed, 1);
    let mut result = true;
    let mut power_armor = false;
    let mut special_weapon = false;
    let mut node = e.mem.u32(entry);
    while node != 0 {
        let worn_extra = list_item(e, node);
        if worn_extra == 0 {
            break;
        }
        if !engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8ab0, crate::extra_data::access::worn(e, crate::word_as(worn_extra), crate::word_as(worn_flag as u32)); words worn_extra, worn_flag as u32)
            || (extra != 0 && extra != worn_extra)
        {
            node = list_next(e, node);
            continue;
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_0db0,
            crate::forms::biped::model_of(e, crate::word_as(form))
        );
        if e.call(EXTRA_GET_CAN_NOT_WEAR, &args![worn_extra]).bool()
            && !e.vcall(actor, 0x22c, &args![0u32]).bool()
        {
            e.mem.set_u8(removed, 0);
            return result;
        }
        if actor != 0 && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
            match form_type_of(e, form) {
                0x18 => {
                    let biped = form + ARMOR_BIPED_MODEL;
                    if unequip_refreshes_worn(e, biped) {
                        power_armor = true;
                    }
                    if dismemberment_allows_slot_update(e, actor) {
                        let process = e.mem.u32(actor + ACTOR_CURRENT_PROCESS);
                        e.vcall(process, 0x468, &args![1u32]);
                    }
                }
                0x1a => {
                    if dismemberment_allows_slot_update(e, actor) {
                        let process = e.mem.u32(actor + ACTOR_CURRENT_PROCESS);
                        e.vcall(process, 0x468, &args![1u32]);
                    }
                }
                0x28 => {
                    let acquire =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    let kept = e.vcall(acquire, 0x148, &args![]).u32();
                    if kept != 0 {
                        let head = e.mem.u32(kept);
                        if list_item(e, head) == worn_extra || extra == 0 {
                            if actor == e.global::<u32>(PLAYER_GLOBAL) {
                                engine_core::typed_call!(
                                    crate::forms::FAMILY,
                                    0x004c_0cd0,
                                    crate::forms::fields::inventorychanges_write_u32_at_1f0(
                                        e,
                                        crate::word_as(Ptr::<()>::new(actor)),
                                        0u32
                                    )
                                );
                            }
                            if engine_core::typed_call!(
                                crate::forms::FAMILY,
                                0x004c_0bf0,
                                crate::forms::operations::inventorychanges_test_in_order(
                                    e,
                                    crate::word_as(Ptr::<()>::new(form))
                                )
                            ) {
                                special_weapon = true;
                            }
                            if engine_core::typed_call!(
                                crate::ai::FAMILY,
                                0x008c_7aa0,
                                crate::ai::actor_update::thread_is_special(e)
                            ) {
                                let kept_form = typed_call!(
                                    leaf::FAMILY,
                                    0x0044_ddc0,
                                    leaf::word_at_8(e, kept)
                                );
                                let queue = engine_core::typed_call!(
                                    crate::ai::FAMILY,
                                    0x0045_37b0,
                                    crate::ai::actor_update::current_object(e)
                                );
                                engine_core::typed_call!(
                                    crate::task_queue::FAMILY,
                                    0x0087_b3b0,
                                    crate::task_queue::interface::fn_0087b3b0(
                                        e,
                                        crate::word_as(queue),
                                        crate::word_as(actor),
                                        crate::word_as(kept_form)
                                    )
                                );
                            } else {
                                engine_core::typed_call!(
                                    crate::refr_3d::FAMILY,
                                    0x0057_1b50,
                                    crate::refr_3d::equip::tes_object_refr_remove_weapon(
                                        e,
                                        crate::word_as(actor)
                                    )
                                );
                                let acquire = typed_call!(
                                    leaf::FAMILY,
                                    0x008d_8520,
                                    leaf::word_at_68(e, actor)
                                );
                                e.vcall(acquire, 0x160, &args![0u32, 0u32, 0u32]);
                                let acquire = typed_call!(
                                    leaf::FAMILY,
                                    0x008d_8520,
                                    leaf::word_at_68(e, actor)
                                );
                                e.vcall(acquire, 0x168, &args![0u32]);
                            }
                        }
                    }
                }
                0x29 => {
                    let acquire =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    let kept = e.vcall(acquire, 0x14c, &args![]).u32();
                    if kept != 0 {
                        let head = e.mem.u32(kept);
                        if list_item(e, head) == worn_extra {
                            engine_core::typed_call!(
                                crate::dispatch::FAMILY,
                                0x0048_3710,
                                crate::dispatch::refs::nothing_1(e, crate::word_as(actor))
                            );
                            let acquire =
                                typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                            e.vcall(acquire, 0x168, &args![0u32]);
                        }
                    }
                }
                _ => {}
            }
        }
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_aa20, crate::extra_data::setters::set_worn(e, crate::word_as(worn_extra), false, crate::word_as(worn_flag as u32)); words worn_extra, 0u32, worn_flag as u32);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_fe20,
            crate::cell_refs::extra_list::items_in_list(e, crate::word_as(worn_extra))
        ))
        .u32()
            < 2
        {
            if (engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_de90,
                crate::extra_data::more_setters::hot_key(e, crate::word_as(worn_extra))
            ) as i8)
                < 0
            {
                engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(worn_extra), crate::word_as(0u32)); words worn_extra, 0u32);
            } else {
                let number = e.get(Ptr::<ItemChange>::new(entry), ItemChange::iNumber);
                let listed = e
                    .inline_helper()
                    .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
                    .i32();
                engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(worn_extra), crate::word_as(number - listed)); words worn_extra, number - listed);
            }
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_ca60,
            crate::forms::fields::inventorychanges_read_u32_at_4(
                e,
                crate::word_as(Ptr::<()>::new(worn_extra))
            )
        ) {
            let list = e.mem.u32(entry);
            list_call_with_item(e, LIST_REMOVE, list, worn_extra);
            delete_object(e, worn_extra);
            if worn_extra == extra && matched != 0 {
                e.mem.set_u8(matched, 1);
            }
            result = false;
            break;
        }
        let mut other_node = e.mem.u32(entry);
        while other_node != 0 && list_item(e, other_node) != 0 && result {
            let other = list_item(e, other_node);
            let flag = special_weapon as u32;
            let equal = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_26c0, crate::extra_data::copy::compare_list_for_container(e, crate::word_as(worn_extra), crate::word_as(other), false, crate::word_as(flag)); words worn_extra, other, 0u32, flag)
                || engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_26c0, crate::extra_data::copy::compare_list_for_container(e, crate::word_as(other), crate::word_as(worn_extra), false, crate::word_as(flag)); words other, worn_extra, 0u32, flag);
            if equal || worn_extra == other {
                other_node = list_next(e, other_node);
                continue;
            }
            let held = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8770,
                crate::extra_data::access::count(e, crate::word_as(other))
            ) as i16 as i32;
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(other), crate::word_as(held + count)); words other, held + count);
            e.mem.set_u32(LAST_MERGED_EXTRA_LIST, other);
            if (engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_de90,
                crate::extra_data::more_setters::hot_key(e, crate::word_as(worn_extra))
            ) as i8)
                >= 0
            {
                let key = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_de90,
                    crate::extra_data::more_setters::hot_key(e, crate::word_as(worn_extra))
                ) as u32;
                engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_dde0, crate::extra_data::more_setters::set_hot_key(e, crate::word_as(other), crate::word_as(key)); words other, key);
            }
            let list = e.mem.u32(entry);
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_ca60,
                crate::forms::fields::inventorychanges_read_u32_at_4(
                    e,
                    crate::word_as(Ptr::<()>::new(other))
                )
            ) {
                list_call_with_item(e, LIST_REMOVE, list, other);
                delete_object(e, other);
            } else {
                list_call_with_item(e, LIST_REMOVE, list, worn_extra);
            }
            delete_object(e, worn_extra);
            result = false;
        }
        break;
    }
    if power_armor
        && actor != 0
        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0
    {
        let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(acquire, 0x6e4, &args![actor]);
    }
    let owner = e.get(this, InventoryChanges::pRef).addr();
    if owner != 0 {
        e.vcall(owner, 0x48, &args![0x20u32]);
    }
    let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
    let in_container = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_2a90, crate::forms::record_values::tes_container_get_object_count(e, crate::word_as(container), crate::word_as(form)); registers container, form).i32();
    let head = e.mem.u32(entry);
    let number = e.get(Ptr::<ItemChange>::new(entry), ItemChange::iNumber);
    if head != 0
        && typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, head))
        && (number == 0 || in_container == number)
    {
        let list = e.get(this, InventoryChanges::pListofChanges).addr();
        list_call_with_item(e, LIST_REMOVE, list, entry);
        delete_item_change(e, entry);
        return false;
    }
    if number < 0 && head != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(head))
        );
    }
    if actor != 0 {
        let lighting = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
        )
        .addr();
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008b_0bd0,
            crate::ai::actor_reactions::init_lighting_property(
                e,
                crate::word_as(actor),
                crate::word_as(lighting)
            )
        );
    }
    result
}

// Typed from 004c1520
pub fn add_counted_item(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    form: u32,
    count: i32,
    _unused_1: u32,
    extra: u32,
    extra_out: u32,
) {
    let mut extra = extra;
    with_scope_guard(e, 0xb83, |e| {
        let owner = e.get(this, InventoryChanges::pRef).addr();
        if owner != 0 {
            e.vcall(owner, 0x48, &args![0x20u32]);
        }
        let mut entry = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),form,1u32,0u32); inline);
        let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
        let in_container = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_2a90, crate::forms::record_values::tes_container_get_object_count(e, crate::word_as(container), crate::word_as(form)); registers container, form).i32();
        let mut total = in_container;
        if entry != 0 {
            total += e.get(Ptr::<ItemChange>::new(entry), ItemChange::iNumber);
        }
        let mut in_lists = 0i32;
        if entry != 0 && e.mem.u32(entry) != 0 {
            let counted = e
                .inline_helper()
                .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
                .i32();
            in_lists = counted
                + e.inline_helper()
                    .call(0x004b_c980, &args![Ptr::<()>::new(entry)])
                    .i32();
        }
        let mut free = total - in_lists;
        if entry != 0 && e.mem.u32(entry) != 0 {
            let head = e.mem.u32(entry);
            if list_item(e, head) != 0 {
                let first = list_item(e, head);
                if engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8750,
                    crate::extra_data::access::has_leveled_item(e, crate::word_as(first))
                ) {
                    free = in_container - in_lists;
                }
            }
            let mut matched = false;
            if extra != 0 {
                let head = e.mem.u32(entry);
                let held = with_item_slot(e, extra, |e, slot| {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x005f_65d0, crate::forms::record_values::get_offset(e, crate::word_as(head), crate::word_as(slot)); registers head, slot).bool()
                });
                if !held {
                    let mut cursor = e.mem.u32(entry);
                    while cursor != 0 && list_item(e, cursor) != 0 {
                        let candidate = list_item(e, cursor);
                        if candidate != 0
                            && !engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_27e0,
                                crate::extra_data::copy::compare_list(
                                    e,
                                    crate::word_as(candidate),
                                    crate::word_as(extra)
                                )
                            )
                        {
                            extra = candidate;
                            matched = true;
                            break;
                        }
                        cursor = list_next(e, cursor);
                    }
                    if !matched {
                        extra = 0;
                    }
                }
            }
        }
        let mut needs_new = true;
        if (extra == 0 && free > 0) || entry == 0 {
            if entry == 0 {
                entry = new_item_change(e, form, 0);
                let list = e.get(this, InventoryChanges::pListofChanges).addr();
                list_call_with_item(e, LIST_ADD_TAIL, list, entry);
                extra = 0;
            }
        } else {
            if e.inline_helper()
                .call(0x004b_ddd0, &args![Ptr::<()>::new(entry), 0])
                .bool()
            {
                return;
            }
            let mut cursor = e.mem.u32(entry);
            while cursor != 0 && needs_new {
                let used = list_item(e, cursor);
                if extra != 0 && extra == used {
                    let special = is_special_weapon(e, form);
                    let count_here = engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8770,
                        crate::extra_data::access::count(e, crate::word_as(used))
                    ) as i16;
                    if count_here < 2 || form_type_of(e, form) == 0x29 || special {
                        let number = e.get(Ptr::<ItemChange>::new(entry), ItemChange::iNumber);
                        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(used), crate::word_as(number)); words used, number);
                    } else {
                        extra = split_extra_list(e, used);
                    }
                    needs_new = false;
                } else if used != 0 && extra == 0 {
                    if engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8770,
                        crate::extra_data::access::count(e, crate::word_as(used))
                    ) as i16
                        == 1
                    {
                        extra = used;
                    } else {
                        let special = is_special_weapon(e, form);
                        let count_here = engine_core::typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_8770,
                            crate::extra_data::access::count(e, crate::word_as(used))
                        ) as i16;
                        if count_here < 2 || form_type_of(e, form) == 0x29 || special {
                            extra = used;
                        } else {
                            extra = split_extra_list(e, used);
                        }
                    }
                    needs_new = false;
                } else {
                    cursor = list_next(e, cursor);
                }
            }
        }
        if extra != 0 {
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(extra), crate::word_as(crate::word_as::<u16>(count) as u32)); words extra, crate::word_as::<u16>(count) as u32);
            needs_new = false;
            ensure_extra_list(e, entry);
            let head = e.mem.u32(entry);
            let held = with_item_slot(e, extra, |e, slot| {
                engine_core::typed_call!(crate::forms::FAMILY, 0x005f_65d0, crate::forms::record_values::get_offset(e, crate::word_as(head), crate::word_as(slot)); registers head, slot).bool()
            });
            if !held {
                list_call_with_item(e, LIST_ADD, head, extra);
            }
            if extra_out != 0 {
                let out_head = e.mem.u32(extra_out);
                let held = with_item_slot(e, extra, |e, slot| {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x005f_65d0, crate::forms::record_values::get_offset(e, crate::word_as(out_head), crate::word_as(slot)); registers out_head, slot).bool()
                });
                if !held {
                    list_call_with_item(e, LIST_ADD, out_head, extra);
                }
            }
        }
        if needs_new {
            let created = new_extra_list(e);
            if count > 1 {
                engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(created), crate::word_as(crate::word_as::<u16>(count) as u32)); words created, crate::word_as::<u16>(count) as u32);
            }
            ensure_extra_list(e, entry);
            let head = e.mem.u32(entry);
            let held = with_item_slot(e, created, |e, slot| {
                engine_core::typed_call!(crate::forms::FAMILY, 0x005f_65d0, crate::forms::record_values::get_offset(e, crate::word_as(head), crate::word_as(slot)); registers head, slot).bool()
            });
            if !held {
                list_call_with_item(e, LIST_ADD, head, created);
            }
            if extra_out != 0 {
                ensure_extra_list(e, extra_out);
                let out_head = e.mem.u32(extra_out);
                let held = with_item_slot(e, created, |e, slot| {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x005f_65d0, crate::forms::record_values::get_offset(e, crate::word_as(out_head), crate::word_as(slot)); registers out_head, slot).bool()
                });
                if !held {
                    list_call_with_item(e, LIST_ADD, out_head, created);
                }
            }
        }
    });
}

// Typed from 004c1c90
pub fn add_reference(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    reference: u32,
    count: i32,
    _unused_1: u32,
    worn: u8,
) {
    with_scope_guard(e, 0xc3b, |e| {
        e.set(this, InventoryChanges::bcountdirty, true);
        let previous = e.get(this, InventoryChanges::fcontainerweight);
        e.set(this, InventoryChanges::fpreviousContainerWeight, previous);
        let none = e.global::<f32>(MINUS_ONE_FLOAT);
        e.set(this, InventoryChanges::fcontainerweight, none);
        let base = reference_base_form(e, reference);
        if form_type_of(e, base) == 0x28 {
            let base = reference_base_form(e, reference);
            let has_health = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_73d0,
                crate::forms::methods::tes_health_form_get_form_health(e, crate::word_as(base))
            ) != 0;
            if has_health && reference_health_is_unset(e, reference) {
                let base = reference_base_form(e, reference);
                if (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_6390,
                    crate::cell_refs::methods::modelloader_get_current_weapon(
                        e,
                        crate::word_as(base)
                    )
                ))
                .u32() as i32)
                    < 10
                {
                    log_adding_reference(e, this, ADDING_FULL_HEALTH_WEAPON, reference);
                    let base = reference_base_form(e, reference);
                    let health_form = base_health_form(e, base);
                    let mut health = e.vcall(health_form, 0x10, &args![]).u32();
                    let list = reference_extra_list(e, reference);
                    if engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8ba0,
                        crate::extra_data::access::has_weapon_mods(e, crate::word_as(list))
                    ) {
                        let base = reference_base_form(e, reference);
                        let bonus = {
                            let parameters = args![Ptr::<()>::new(base), MOD_EFFECT_HEALTH, 0];
                            e.inline_helper().call(0x004b_cf60, &parameters).f32()
                        };
                        health = truncate_to_low_word(health as f64 + bonus as f64);
                    }
                    let scaled =
                        truncate_to_low_word(health as f64 * e.global::<f64>(NEAR_FULL_HEALTH));
                    health = e
                        .call(UNSIGNED_MINIMUM, &args![scaled, health.wrapping_sub(1)])
                        .u32();
                    set_reference_health(e, reference, health);
                }
            } else {
                let base = reference_base_form(e, reference);
                if engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004c_0bf0,
                    crate::forms::operations::inventorychanges_test_in_order(
                        e,
                        crate::word_as(Ptr::<()>::new(base))
                    )
                ) && !reference_health_is_unset(e, reference)
                {
                    log_adding_reference(e, this, ADDING_DAMAGED_THROWING_WEAPON, reference);
                    let base = reference_base_form(e, reference);
                    let health_form = base_health_form(e, base);
                    let health = e.vcall(health_form, 0x10, &args![]).u32();
                    set_reference_health(e, reference, health);
                }
            }
        }
        let base = reference_base_form(e, reference);
        let mut armor = form_type_of(e, base) == 0x18;
        if !armor {
            let base = reference_base_form(e, reference);
            armor = form_type_of(e, base) == 0x1a;
        }
        if armor {
            let base = reference_base_form(e, reference);
            let has_health = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_73d0,
                crate::forms::methods::tes_health_form_get_form_health(e, crate::word_as(base))
            ) != 0;
            if has_health && reference_health_is_unset(e, reference) {
                log_adding_reference(e, this, ADDING_FULL_HEALTH_ARMOR, reference);
                let base = reference_base_form(e, reference);
                let health_form = base_health_form(e, base);
                let health = e.vcall(health_form, 0x10, &args![]).u32();
                let scaled =
                    truncate_to_low_word(health as f64 / e.global::<f64>(NEAR_FULL_HEALTH));
                let health = e
                    .call(UNSIGNED_MINIMUM, &args![scaled, health.wrapping_sub(1)])
                    .u32();
                set_reference_health(e, reference, health);
            }
        }
        let mut ammunition = 0i32;
        let list = reference_extra_list(e, reference);
        let ammo_extra = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_eb40,
            crate::extra_data::more_setters::ammo(e, crate::word_as(list))
        );
        if ammo_extra != 0 {
            ammunition = e.mem.u32(ammo_extra + 0x10) as i32;
            let list = reference_extra_list(e, reference);
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_eb60,
                crate::extra_data::more_setters::set_ammo(e, crate::word_as(list), 0u32, 0u32)
            );
            e.vcall(reference, 0x48, &args![0x800u32]);
        }
        ammunition = ammunition.wrapping_mul(count);
        let owner = e.get(this, InventoryChanges::pRef).addr();
        if owner != 0 {
            e.vcall(owner, 0x48, &args![0x20u32]);
        }
        let base = reference_base_form(e, reference);
        let entry = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),base,1u32,0u32); inline);
        let list = reference_extra_list(e, reference);

        let picked = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
            e.site(0x004c_21eb, &[list, count as u32])
        } else {
            None
        };
        let count = match picked {
            Some(picked) => picked as i32,
            None => {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_af10,
                    crate::extra_data::setters::remove_count(e, crate::word_as(list))
                );
                count
            }
        };
        let mut created = new_extra_list(e);
        let mut special_weapon = false;
        let list = reference_extra_list(e, reference);
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_ca60,
            crate::forms::fields::inventorychanges_read_u32_at_4(
                e,
                crate::word_as(Ptr::<()>::new(list))
            )
        ) {
            let mut weapon = 0u32;
            let base = reference_base_form(e, reference);
            if form_type_of(e, base) == 0x28 {
                weapon = reference_base_form(e, reference);
                special_weapon = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004c_0bf0,
                    crate::forms::operations::inventorychanges_test_in_order(
                        e,
                        crate::word_as(Ptr::<()>::new(weapon))
                    )
                );
            }
            let list = reference_extra_list(e, reference);

            if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
                e.site(0x004c_2291, &[created, count as u32]);
            }
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_21e0, crate::extra_data::copy::copy_list_for_container(e, crate::word_as(created), crate::word_as(list), false); words created, list, 0u32);
            let base = reference_base_form(e, reference);
            if form_type_of(e, base) != 0x29
                && (weapon == 0
                    || !engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004c_0bf0,
                        crate::forms::operations::inventorychanges_test_in_order(
                            e,
                            crate::word_as(Ptr::<()>::new(weapon))
                        )
                    ))
            {
                let scale = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0059_8040,
                    crate::forms::media::level_float(e, crate::word_as(reference))
                );
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_9fb0,
                    crate::extra_data::access::set_scale(
                        e,
                        crate::word_as(created),
                        crate::word_as(scale)
                    )
                );
            }
            let player = e.global::<u32>(PLAYER_GLOBAL);
            if engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8660,
                crate::extra_data::access::ownership(e, crate::word_as(created))
            ) == player
                && e.get(this, InventoryChanges::pRef).addr() == player
            {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_aed0,
                    crate::extra_data::setters::remove_ownership(e, crate::word_as(created))
                );
            }
        }
        if worn != 0 {
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_aa20, crate::extra_data::setters::set_worn(e, crate::word_as(created), true, false); words created, 1u32, 0u32);
        }
        if entry != 0 {
            let number = e.get(Ptr::<ItemChange>::new(entry), ItemChange::iNumber);
            e.set(
                Ptr::<ItemChange>::new(entry),
                ItemChange::iNumber,
                number + count,
            );
            if ref_persists(e, 0x004c_232c, reference) {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_c7f0,
                    crate::extra_data::cell_data::set_reference_pointer(
                        e,
                        crate::word_as(created),
                        crate::word_as(reference)
                    )
                );
                if count > 1 {
                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(created), crate::word_as(crate::word_as::<u16>(count) as u32)); words created, crate::word_as::<u16>(count) as u32);
                }
                ensure_extra_list(e, entry);
                let head = e.mem.u32(entry);
                list_call_with_item(e, LIST_ADD, head, created);
            } else {
                let mut cursor = e.mem.u32(entry);
                let mut searching = true;
                while cursor != 0 && list_item(e, cursor) != 0 && searching {
                    let other = list_item(e, cursor);
                    let flag = special_weapon as u32;
                    let mut equal = true;
                    if created != 0 {
                        equal = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_26c0, crate::extra_data::copy::compare_list_for_container(e, crate::word_as(created), crate::word_as(other), false, crate::word_as(flag)); words created, other, 0u32, flag)
                            || engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_26c0, crate::extra_data::copy::compare_list_for_container(e, crate::word_as(other), crate::word_as(created), false, crate::word_as(flag)); words other, created, 0u32, flag);
                    }
                    if equal {
                        cursor = list_next(e, cursor);
                        continue;
                    }
                    let held = engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8770,
                        crate::extra_data::access::count(e, crate::word_as(other))
                    ) as i16 as i32;
                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(other), crate::word_as(held + count)); words other, held + count);
                    if engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004b_ca60,
                        crate::forms::fields::inventorychanges_read_u32_at_4(
                            e,
                            crate::word_as(Ptr::<()>::new(other))
                        )
                    ) {
                        let head = e.mem.u32(entry);
                        list_call_with_item(e, LIST_REMOVE, head, other);
                        delete_object(e, other);
                    }
                    searching = false;
                }
                if (!searching)
                    || (created != 0
                        && engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x004b_ca60,
                            crate::forms::fields::inventorychanges_read_u32_at_4(
                                e,
                                crate::word_as(Ptr::<()>::new(created))
                            )
                        ))
                {
                    delete_object(e, created);
                    created = 0;
                } else {
                    ensure_extra_list(e, entry);
                    let head = e.mem.u32(entry);
                    list_call_with_item(e, LIST_ADD, head, created);
                }
            }
            let head = e.mem.u32(entry);
            if head != 0
                && typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, head))
                && e.get(Ptr::<ItemChange>::new(entry), ItemChange::iNumber) == 0
            {
                let list = e.get(this, InventoryChanges::pListofChanges).addr();
                list_call_with_item(e, LIST_REMOVE, list, entry);
                delete_object(e, created);
                created = 0;
                delete_item_change(e, entry);
            }
        } else {
            let base = reference_base_form(e, reference);
            let added = new_item_change(e, base, count as u32);
            if count > 1 {
                engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(created), crate::word_as(crate::word_as::<u16>(count) as u32)); words created, crate::word_as::<u16>(count) as u32);
            }
            if ref_persists(e, 0x004c_273a, reference) {
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_c7f0,
                    crate::extra_data::cell_data::set_reference_pointer(
                        e,
                        crate::word_as(created),
                        crate::word_as(reference)
                    )
                );
                ensure_extra_list(e, added);
                let head = e.mem.u32(added);
                list_call_with_item(e, LIST_ADD, head, created);
            } else if created != 0 {
                if engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_ca60,
                    crate::forms::fields::inventorychanges_read_u32_at_4(
                        e,
                        crate::word_as(Ptr::<()>::new(created))
                    )
                ) {
                    delete_object(e, created);
                    created = 0;
                } else {
                    ensure_extra_list(e, added);
                    let head = e.mem.u32(added);
                    list_call_with_item(e, LIST_ADD, head, created);
                }
            }
            let list = e.get(this, InventoryChanges::pListofChanges).addr();
            list_call_with_item(e, LIST_ADD_TAIL, list, added);
        }
        if created != 0
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_ca60,
                crate::forms::fields::inventorychanges_read_u32_at_4(
                    e,
                    crate::word_as(Ptr::<()>::new(created))
                )
            )
        {
            delete_object(e, created);
        }
        if ammunition > 0 {
            let base = reference_base_form(e, reference);
            let owner = e.get(this, InventoryChanges::pRef).addr();

            e.vcall(owner, 0x100, &args![]);
            let ammo = e.call(WEAPON_GET_CURRENT_AMMO, &args![base, 0u32]).u32();
            if ammo != 0 {
                typed_call!(crate::forms::FAMILY, 0x004c_29a0, crate::forms::actor_inventory::add_object(e, this, ammo, 0, ammunition); inline);
            }
        }
    });
}

// Typed from 004c29a0
pub fn add_object(e: &mut Engine, this: Ptr<InventoryChanges>, form: u32, extra: u32, count: i32) {
    let mut extra = extra;
    let mut count = count;
    with_scope_guard(e, 0xd28, |e| {
        e.set(this, InventoryChanges::bcountdirty, true);
        let previous = e.get(this, InventoryChanges::fcontainerweight);
        e.set(this, InventoryChanges::fpreviousContainerWeight, previous);
        let none = e.global::<f32>(MINUS_ONE_FLOAT);
        e.set(this, InventoryChanges::fcontainerweight, none);
        let mut ammunition = 0i32;
        if extra == 0 {
            extra = new_extra_list(e);
        }
        if extra != 0 {
            let ammo_extra = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_eb40,
                crate::extra_data::more_setters::ammo(e, crate::word_as(extra))
            );
            if ammo_extra != 0 {
                ammunition = e.mem.u32(ammo_extra + 0x10) as i32;
            }
        }
        ammunition = ammunition.wrapping_mul(count);
        if count == 0 {
            count = 1;
        }
        let entry = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),form,1u32,0u32); inline);
        let mut special_weapon = false;
        let player = e.global::<u32>(PLAYER_GLOBAL);
        if extra != 0
            && engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8660,
                crate::extra_data::access::ownership(e, crate::word_as(extra))
            ) == player
            && e.get(this, InventoryChanges::pRef).addr() == player
        {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_aed0,
                crate::extra_data::setters::remove_ownership(e, crate::word_as(extra))
            );
        }
        let mut actor = 0u32;
        let owner = e.get(this, InventoryChanges::pRef).addr();
        if owner != 0 && e.vcall(owner, 0x100, &args![]).bool() {
            actor = e.get(this, InventoryChanges::pRef).addr();
        }
        if form_type_of(e, form) == 0x28
            && actor != 0
            && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0
        {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004c_0bf0,
                crate::forms::operations::inventorychanges_test_in_order(
                    e,
                    crate::word_as(Ptr::<()>::new(form))
                )
            ) && e.vcall(process, 0x14c, &args![]).u32() != 0
            {
                let kept = e.vcall(process, 0x14c, &args![]).u32();
                if form == typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, kept)) {
                    special_weapon = true;
                    if e.vcall(process, 0x148, &args![]).u32() != 0 {
                        let kept = e.vcall(process, 0x148, &args![]).u32();
                        let number =
                            e.get(Ptr::<ItemChange>::new(kept), ItemChange::iNumber) + count;
                        let kept = e.vcall(process, 0x148, &args![]).u32();
                        engine_core::typed_call!(
                            crate::ai::FAMILY,
                            0x006e_cd40,
                            crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                                e,
                                crate::word_as(kept),
                                crate::word_as(number)
                            )
                        );
                    }
                    if e.vcall(process, 0x14c, &args![]).u32() != 0 {
                        let kept = e.vcall(process, 0x14c, &args![]).u32();
                        let number =
                            e.get(Ptr::<ItemChange>::new(kept), ItemChange::iNumber) + count;
                        let kept = e.vcall(process, 0x14c, &args![]).u32();
                        engine_core::typed_call!(
                            crate::ai::FAMILY,
                            0x006e_cd40,
                            crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                                e,
                                crate::word_as(kept),
                                crate::word_as(number)
                            )
                        );
                    }
                    if entry == 0
                        || !e
                            .inline_helper()
                            .call(0x004b_ddd0, &args![Ptr::<()>::new(entry), 0])
                            .bool()
                    {
                        if extra == 0 {
                            extra = new_extra_list(e);
                        }
                        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_aa20, crate::extra_data::setters::set_worn(e, crate::word_as(extra), true, false); words extra, 1u32, 0u32);
                    }
                }
            }
        }
        if extra != 0
            && engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_c8d0,
                crate::extra_data::cell_data::reference_pointer(e, crate::word_as(extra))
            ) != 0
        {
            let held = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_c8d0,
                crate::extra_data::cell_data::reference_pointer(e, crate::word_as(extra))
            );
            if held != 0 {
                let owner = e.get(this, InventoryChanges::pRef).addr();
                let held_list = reference_extra_list(e, held);
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_c7f0,
                    crate::extra_data::cell_data::set_reference_pointer(
                        e,
                        crate::word_as(held_list),
                        crate::word_as(owner)
                    )
                );
            }
        }
        if entry == 0 {
            if extra != 0
                && engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_ca60,
                    crate::forms::fields::inventorychanges_read_u32_at_4(
                        e,
                        crate::word_as(Ptr::<()>::new(extra))
                    )
                )
            {
                delete_object(e, extra);
                extra = 0;
            }
            let added = new_item_change(e, form, count as u32);
            ensure_extra_list(e, added);
            let head = e.mem.u32(added);
            list_call_with_item(e, LIST_ADD, head, extra);
            typed_call!(crate::forms::FAMILY, 0x004c_3380, crate::forms::actor_inventory::merge_changes(e, this, added, 1); inline);
        } else {
            let number = e.get(Ptr::<ItemChange>::new(entry), ItemChange::iNumber);
            if number <= 0
                && extra != 0
                && engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8660,
                    crate::extra_data::access::ownership(e, crate::word_as(extra))
                ) == 0
                && engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8800,
                    crate::extra_data::access::script(e, crate::word_as(extra))
                ) == 0
                && e.mem.u32(entry) != 0
            {
                let head = e.mem.u32(entry);
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x005a_e380,
                    crate::ai::vats::vats_get_count(e, crate::word_as(head))
                ))
                .u32()
                    != 0
                {
                    let first = list_item(e, head);
                    if engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8750,
                        crate::extra_data::access::has_leveled_item(e, crate::word_as(first))
                    ) {
                        let first = list_item(e, head);
                        let held = engine_core::typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_8770,
                            crate::extra_data::access::count(e, crate::word_as(first))
                        ) as i16 as i32;
                        let first = list_item(e, head);
                        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(first), crate::word_as(held + count)); words first, held + count);
                        delete_object(e, extra);
                        extra = 0;
                    }
                }
            }
            if extra != 0 && e.mem.u32(entry) != 0 {
                let mut cursor = e.mem.u32(entry);
                let mut searching = true;
                while cursor != 0 && list_item(e, cursor) != 0 && searching {
                    let other = list_item(e, cursor);
                    let flag = special_weapon as u32;
                    let equal = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_26c0, crate::extra_data::copy::compare_list_for_container(e, crate::word_as(extra), crate::word_as(other), false, crate::word_as(flag)); words extra, other, 0u32, flag)
                        || engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_26c0, crate::extra_data::copy::compare_list_for_container(e, crate::word_as(other), crate::word_as(extra), false, crate::word_as(flag)); words other, extra, 0u32, flag);
                    if equal {
                        cursor = list_next(e, cursor);
                        continue;
                    }
                    let held = engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8770,
                        crate::extra_data::access::count(e, crate::word_as(other))
                    ) as i16 as i32;
                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(other), crate::word_as(held + count)); words other, held + count);
                    if engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004b_ca60,
                        crate::forms::fields::inventorychanges_read_u32_at_4(
                            e,
                            crate::word_as(Ptr::<()>::new(other))
                        )
                    ) {
                        let head = e.mem.u32(entry);
                        list_call_with_item(e, LIST_REMOVE, head, other);
                        delete_object(e, other);
                    }
                    searching = false;
                }
                if !searching {
                    if !engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0070_5020,
                        crate::interface::interface_cpp::fn_00705020(e)
                    ) && !engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0070_5000,
                        crate::interface::interface_cpp::fn_00705000(e)
                    ) {
                        delete_object(e, extra);
                        extra = 0;
                    }
                } else if extra != 0
                    && engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004b_ca60,
                        crate::forms::fields::inventorychanges_read_u32_at_4(
                            e,
                            crate::word_as(Ptr::<()>::new(extra))
                        )
                    )
                {
                    delete_object(e, extra);
                    extra = 0;
                } else {
                    ensure_extra_list(e, entry);
                    let head = e.mem.u32(entry);
                    list_call_with_item(e, LIST_ADD, head, extra);
                }
            } else if extra != 0
                && !engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_ca60,
                    crate::forms::fields::inventorychanges_read_u32_at_4(
                        e,
                        crate::word_as(Ptr::<()>::new(extra))
                    )
                )
            {
                ensure_extra_list(e, entry);
                let head = e.mem.u32(entry);
                list_call_with_item(e, LIST_ADD, head, extra);
            }
            let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
            let in_container = if container != 0 {
                engine_core::typed_call!(crate::forms::FAMILY, 0x0048_2a90, crate::forms::record_values::tes_container_get_object_count(e, crate::word_as(container), crate::word_as(form)); registers container, form).i32()
            } else {
                0
            };
            let number = e.get(Ptr::<ItemChange>::new(entry), ItemChange::iNumber);
            if number < 0 && in_container <= 0 {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x006e_cd40,
                    crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                        e,
                        crate::word_as(entry),
                        crate::word_as(count)
                    )
                );
            } else {
                let number = e.get(Ptr::<ItemChange>::new(entry), ItemChange::iNumber);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x006e_cd40,
                    crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                        e,
                        crate::word_as(entry),
                        crate::word_as(number + count)
                    )
                );
            }
            let head = e.mem.u32(entry);
            if head != 0
                && typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, head))
                && e.get(Ptr::<ItemChange>::new(entry), ItemChange::iNumber) == 0
            {
                let list = e.get(this, InventoryChanges::pListofChanges).addr();
                list_call_with_item(e, LIST_REMOVE, list, entry);
                delete_item_change(e, entry);
            }
        }
        if ammunition > 0 {
            let owner = e.get(this, InventoryChanges::pRef).addr();
            let actor = if e.vcall(owner, 0x100, &args![]).bool() {
                e.get(this, InventoryChanges::pRef).addr()
            } else {
                0
            };
            let ammo = e.call(WEAPON_GET_CURRENT_AMMO, &args![form, actor]).u32();
            if ammo != 0 {
                typed_call!(crate::forms::FAMILY, 0x004c_29a0, crate::forms::actor_inventory::add_object(e, this, ammo, 0, ammunition); inline);
            }
        }
    });
}

// Typed from 004c3380
pub fn merge_changes(e: &mut Engine, this: Ptr<InventoryChanges>, source: u32, delete_source: u8) {
    let mut source = source;
    with_scope_guard(e, 0xe03, |e| {
        let previous = e.get(this, InventoryChanges::fcontainerweight);
        e.set(this, InventoryChanges::fpreviousContainerWeight, previous);
        let none = e.global::<f32>(MINUS_ONE_FLOAT);
        e.set(this, InventoryChanges::fcontainerweight, none);
        if source == 0 {
            return;
        }
        let owner = e.get(this, InventoryChanges::pRef).addr();
        if owner != 0 {
            e.vcall(owner, 0x48, &args![0x20u32]);
        }
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, source));
        let mut destination = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),form,1u32,0u32); inline);
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, source));
        let mut special_weapon = false;
        if form_type_of(e, form) == 0x28 {
            special_weapon = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004c_0bf0,
                crate::forms::operations::inventorychanges_test_in_order(
                    e,
                    crate::word_as(Ptr::<()>::new(form))
                )
            );
        }
        let source_list = e.mem.u32(source);
        if source_list != 0
            && typed_call!(
                leaf::FAMILY,
                0x0082_56d0,
                leaf::both_words_zero(e, source_list)
            )
        {
            if source_list != 0 {
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0047_02f0,
                    crate::scene::containers::list_delete(e, crate::word_as(source_list), 1u32)
                );
            }
            e.mem.set_u32(source, 0);
        }
        if destination == 0 {
            let list = e.get(this, InventoryChanges::pListofChanges).addr();
            list_call_with_item(e, LIST_ADD_TAIL, list, source);
            return;
        }
        let total = e.get(Ptr::<ItemChange>::new(destination), ItemChange::iNumber)
            + e.get(Ptr::<ItemChange>::new(source), ItemChange::iNumber);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006e_cd40,
            crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                e,
                crate::word_as(destination),
                crate::word_as(total)
            )
        );
        let source_list = e.mem.u32(source);
        if source_list == 0
            || !typed_call!(
                leaf::FAMILY,
                0x0082_56d0,
                leaf::both_words_zero(e, source_list)
            )
        {
            let mut destination_node = e.mem.u32(destination);
            let mut source_node = e.mem.u32(source);
            while source_node != 0 && list_item(e, source_node) != 0 {
                let moved = list_item(e, source_node);
                let mut is_new = true;
                if engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_c8d0,
                    crate::extra_data::cell_data::reference_pointer(e, crate::word_as(moved))
                ) != 0
                {
                    let owner = e.get(this, InventoryChanges::pRef).addr();
                    engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_c7f0,
                        crate::extra_data::cell_data::set_reference_pointer(
                            e,
                            crate::word_as(moved),
                            crate::word_as(owner)
                        )
                    );
                }
                while destination_node != 0 && list_item(e, destination_node) != 0 && is_new {
                    let held = list_item(e, destination_node);
                    let flag = special_weapon as u32;
                    let mut equal = true;
                    if moved != 0 {
                        equal = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_26c0, crate::extra_data::copy::compare_list_for_container(e, crate::word_as(moved), crate::word_as(held), false, crate::word_as(flag)); words moved, held, 0u32, flag)
                            || engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_26c0, crate::extra_data::copy::compare_list_for_container(e, crate::word_as(held), crate::word_as(moved), false, crate::word_as(flag)); words held, moved, 0u32, flag);
                    }
                    if equal {
                        destination_node = list_next(e, destination_node);
                        continue;
                    }
                    let count = engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8770,
                        crate::extra_data::access::count(e, crate::word_as(held))
                    ) as i16 as i32
                        + engine_core::typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_8770,
                            crate::extra_data::access::count(e, crate::word_as(moved))
                        ) as i16 as i32;
                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(held), crate::word_as(count)); words held, count);
                    if moved != 0 {
                        let list = e.mem.u32(source);
                        list_call_with_item(e, LIST_REMOVE, list, moved);
                        delete_object(e, moved);
                    }
                    is_new = false;
                }
                if is_new {
                    ensure_extra_list(e, destination);
                    let head = e.mem.u32(destination);
                    list_call_with_item(e, LIST_ADD, head, moved);
                }
                source_node = list_next(e, source_node);
            }
            if delete_source != 0 {
                delete_item_change(e, source);
                source = 0;
            }
        }
        destination = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),form,1u32,0u32); inline);
        if destination != 0 {
            let head = e.mem.u32(destination);
            if (head == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, head)))
                && e.get(Ptr::<ItemChange>::new(destination), ItemChange::iNumber) == 0
            {
                let list = e.get(this, InventoryChanges::pListofChanges).addr();
                list_call_with_item(e, LIST_REMOVE, list, destination);
                delete_item_change(e, destination);
                delete_item_change(e, source);
            }
        }
    });
}

// Typed from 004c37d0
#[allow(clippy::too_many_arguments)]
pub fn remove_items(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    actor: u32,
    form: u32,
    set_owner: u8,
    count: i32,
    extra: u32,
    drop_flag: u8,
    target: u32,
    position: u32,
    rotation: u32,
    delete_extras: u8,
    repeat: u8,
    entry_in: u32,
) -> u32 {
    with_scope_guard(e, 0xe74, |e| {
        let mut count = count;
        let mut extra = extra;
        e.set(this, InventoryChanges::bcountdirty, true);
        let previous = e.get(this, InventoryChanges::fcontainerweight);
        e.set(this, InventoryChanges::fpreviousContainerWeight, previous);
        let none = e.global::<f32>(MINUS_ONE_FLOAT);
        e.set(this, InventoryChanges::fcontainerweight, none);
        let mut result = 0u32;
        let owner = e.get(this, InventoryChanges::pRef).addr();
        if owner != 0 {
            e.vcall(owner, 0x48, &args![0x20u32]);
        }
        if target != 0 {
            e.vcall(target, 0x48, &args![0x20u32]);
        }
        let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
        let mut entry = if entry_in == 0 {
            typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),form,1u32,0u32); inline)
        } else {
            entry_in
        };
        let mut temp = 0u32;
        let mut kept_weapon = false;
        let mut player_actor = 0u32;
        let player = e.global::<u32>(PLAYER_GLOBAL);
        if e.vcall(actor, 0x100, &args![]).bool() && actor == player {
            player_actor = actor;
        }
        if player_actor != 0 && (drop_flag != 0 || target != 0) {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player_actor));
            if e.vcall(process, 0x14c, &args![]).u32() != 0 {
                let process =
                    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player_actor));
                let kept = e.vcall(process, 0x14c, &args![]).u32();
                if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, kept)) == form {
                    kept_weapon = true;
                }
            }
        }
        remove_item_hotkey(e, drop_flag, extra, target, count);
        if extra != 0
            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_fe20,
                crate::cell_refs::extra_list::items_in_list(e, crate::word_as(extra))
            ))
            .u32()
                == 0
        {
            if entry != 0 && e.mem.u32(entry) != 0 {
                let list = e.mem.u32(entry);
                list_call_with_item(e, LIST_REMOVE, list, extra);
            }
            delete_object(e, extra);
            extra = 0;
        }
        let mut leveled = 0u32;
        let mut in_container = 0i32;
        if actor != 0 {
            if container != 0 {
                in_container = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_2a90, crate::forms::record_values::tes_container_get_object_count(e, crate::word_as(container), crate::word_as(form)); registers container, form).i32();
            }
            if entry != 0
                && !e
                    .inline_helper()
                    .call(0x004b_ddd0, &args![Ptr::<()>::new(entry), 0])
                    .bool()
            {
                let total = in_container.wrapping_add(entry_number(e, entry));
                let defaults = e
                    .inline_helper()
                    .call(0x004b_c980, &args![Ptr::<()>::new(entry)])
                    .i32();
                let listed = e
                    .inline_helper()
                    .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
                    .i32();
                if total > defaults + listed
                    && e.inline_helper()
                        .call(0x004b_de40, &args![Ptr::<()>::new(entry)])
                        .u32()
                        != 0
                {
                    in_container = 0;
                }
            }
        }
        let mut negative_container = 0i32;
        if in_container < 0 {
            negative_container = in_container;
            in_container = in_container.wrapping_mul(-1);
        }
        if in_container < 0 && target != player {
            return 0;
        }
        if (entry != 0
            && entry_number(e, entry) != 0
            && entry_number(e, entry).wrapping_add(in_container) == 0)
            || (entry == 0 && in_container == 0)
        {
            return result;
        }
        let mut kept_going = false;
        while entry != 0 && count > 0 && entry_number(e, entry).wrapping_add(in_container) > 0 {
            delete_item_change(e, temp);
            temp = new_default_item_change(e);
            let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            e.mem.set_u32(temp + 8, entry_form);
            let mut node = e.mem.u32(entry);
            let mut searching = true;
            let wants_extras = (extra != 0
                && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_fe20,
                    crate::cell_refs::extra_list::items_in_list(e, crate::word_as(extra))
                ))
                .u32()
                    != 0)
                || repeat != 0;
            if wants_extras && node != 0 && list_item(e, node) != 0 {
                loop {
                    if node == 0 || list_item(e, node) == 0 || !searching {
                        break;
                    }
                    let mut extra_item = list_item(e, node);
                    let mut split: u32;
                    let matched = extra == extra_item
                        || (extra == 0
                            && repeat != 0
                            && engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_8660,
                                crate::extra_data::access::ownership(e, crate::word_as(extra_item))
                            ) != 0);
                    if !matched {
                        node = list_next(e, node);
                    } else {
                        extra = 0;
                        searching = false;
                        let mut item_count = engine_core::typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_8770,
                            crate::extra_data::access::count(e, crate::word_as(extra_item))
                        ) as i16 as i32;
                        if engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8ab0, crate::extra_data::access::worn(e, crate::word_as(extra_item), false); words extra_item, 0u32)
                            && engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_8770,
                                crate::extra_data::access::count(e, crate::word_as(extra_item))
                            ) as i16 as i32
                                <= count
                        {
                            let mut merge_flag = false;
                            let items =
                                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                    crate::cell_refs::FAMILY,
                                    0x0040_fe20,
                                    crate::cell_refs::extra_list::items_in_list(
                                        e,
                                        crate::word_as(extra_item)
                                    )
                                ))
                                .u32();
                            if (items <= 1)
                                || (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                    crate::cell_refs::FAMILY,
                                    0x0040_fe20,
                                    crate::cell_refs::extra_list::items_in_list(
                                        e,
                                        crate::word_as(extra_item)
                                    )
                                ))
                                .u32()
                                    == 2
                                    && engine_core::typed_call!(
                                        crate::extra_data::FAMILY,
                                        0x0041_8770,
                                        crate::extra_data::access::count(
                                            e,
                                            crate::word_as(extra_item)
                                        )
                                    ) as i16 as i32
                                        > 1)
                                || (engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_8750,
                                    crate::extra_data::access::has_leveled_item(
                                        e,
                                        crate::word_as(extra_item)
                                    )
                                ) && engine_core::abi::RetVal::into_ret(
                                    engine_core::typed_call!(
                                        crate::cell_refs::FAMILY,
                                        0x0040_fe20,
                                        crate::cell_refs::extra_list::items_in_list(
                                            e,
                                            crate::word_as(extra_item)
                                        )
                                    ),
                                )
                                .u32()
                                    == 2)
                            {
                                merge_flag = true;
                            }
                            let mut unequipped = false;
                            if e.vcall(actor, 0x100, &args![]).bool()
                                && !typed_call!(
                                    leaf::FAMILY,
                                    0x0044_0da0,
                                    leaf::form_flag_800(e, actor)
                                )
                            {
                                if typed_call!(
                                    leaf::FAMILY,
                                    0x008d_8520,
                                    leaf::word_at_68(e, actor)
                                ) != 0
                                {
                                    let held = engine_core::typed_call!(
                                        crate::extra_data::FAMILY,
                                        0x0041_8770,
                                        crate::extra_data::access::count(
                                            e,
                                            crate::word_as(extra_item)
                                        )
                                    ) as i16 as i32;
                                    let entry_form = typed_call!(
                                        leaf::FAMILY,
                                        0x0044_ddc0,
                                        leaf::word_at_8(e, entry)
                                    );
                                    unequipped = e
                                        .call(
                                            ACTOR_UNEQUIP_OBJECT,
                                            &args![
                                                actor, entry_form, held, extra_item, 0u32, 0u32,
                                                1u32
                                            ],
                                        )
                                        .bool();
                                }
                            } else {
                                let held = engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_8770,
                                    crate::extra_data::access::count(e, crate::word_as(extra_item))
                                ) as i16 as i32;
                                let entry_form = typed_call!(
                                    leaf::FAMILY,
                                    0x0044_ddc0,
                                    leaf::word_at_8(e, entry)
                                );
                                unequipped = e
                                    .vcall(actor, 0x188, &args![entry_form, held, extra_item])
                                    .bool();
                            }
                            if !unequipped || merge_flag {
                                extra_item = 0;
                            }
                            entry = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),form,1u32,0u32); inline);
                            if entry == 0
                                || !e
                                    .inline_helper()
                                    .call(0x004b_ddd0, &args![Ptr::<()>::new(entry), 0])
                                    .bool()
                            {
                                result = typed_call!(crate::forms::FAMILY, 0x004c_37d0, crate::forms::actor_inventory::remove_items(e, this, actor, form, set_owner, count, extra_item, drop_flag,
                                    target, position, rotation, 1, 0, 0); inline);
                            }
                            if entry != 0 && item_count > 1 && item_count - count > 0 && {
                                let owner = e.get(this, InventoryChanges::pRef).addr();
                                e.vcall(owner, 0x100, &args![]).bool()
                            } {
                                let owner = e.get(this, InventoryChanges::pRef).addr();
                                let entry_form = typed_call!(
                                    leaf::FAMILY,
                                    0x0044_ddc0,
                                    leaf::word_at_8(e, entry)
                                );
                                engine_core::typed_call!(crate::ai::FAMILY, 0x0088_c830, crate::ai::actor_p2_equip::equip_object(e, crate::word_as(owner), crate::word_as(entry_form), crate::word_as(item_count - count), crate::word_as(extra_item), 1u8, 0u8, 0u8); words owner, entry_form, item_count - count, extra_item, 1u32, 0u32, 0u32);
                            }
                            delete_item_change(e, temp);
                            return result;
                        }
                        let leveled_now = engine_core::typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_8720,
                            crate::extra_data::access::leveled_item(e, crate::word_as(extra_item))
                        );
                        if item_count > count || leveled_now != 0 {
                            leveled = engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_8720,
                                crate::extra_data::access::leveled_item(
                                    e,
                                    crate::word_as(extra_item)
                                )
                            );
                            let entry_form =
                                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                            let kind = form_type_of(e, entry_form);
                            if engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_8720,
                                crate::extra_data::access::leveled_item(
                                    e,
                                    crate::word_as(extra_item)
                                )
                            ) == 0
                                || engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_8800,
                                    crate::extra_data::access::script(
                                        e,
                                        crate::word_as(extra_item)
                                    )
                                ) == 0
                                || kind == 0x18
                                || kind == 0x1a
                            {
                                if engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_8750,
                                    crate::extra_data::access::has_leveled_item(
                                        e,
                                        crate::word_as(extra_item)
                                    )
                                ) {
                                    if count == item_count {
                                        let number = entry_number(e, entry) - item_count;
                                        set_entry_number(e, entry, number);
                                        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(extra_item), crate::word_as(item_count.wrapping_mul(-1))); words extra_item, item_count.wrapping_mul(-1));
                                    } else {
                                        let number = entry_number(e, entry) - count;
                                        set_entry_number(e, entry, number);
                                        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(extra_item), crate::word_as(item_count - count)); words extra_item, item_count - count);
                                    }
                                } else {
                                    let number = entry_number(e, entry) - count;
                                    set_entry_number(e, entry, number);
                                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(extra_item), crate::word_as(item_count - count)); words extra_item, item_count - count);
                                }
                                split = new_extra_list(e);
                                engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_2490, crate::extra_data::copy::copy_list_for_reference(e, crate::word_as(split), crate::word_as(extra_item), false); words split, extra_item, 0u32);
                                engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_d000,
                                    crate::extra_data::packages::remove_leveled_item(
                                        e,
                                        crate::word_as(split)
                                    )
                                );
                                engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(split), crate::word_as(crate::word_as::<u16>(count) as u32)); words split, crate::word_as::<u16>(count) as u32);
                                let items =
                                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                        crate::cell_refs::FAMILY,
                                        0x0040_fe20,
                                        crate::cell_refs::extra_list::items_in_list(
                                            e,
                                            crate::word_as(split)
                                        )
                                    ))
                                    .u32();
                                let drop_split = if items == 1
                                    && engine_core::typed_call!(
                                        crate::extra_data::FAMILY,
                                        0x0041_8770,
                                        crate::extra_data::access::count(e, crate::word_as(split))
                                    ) as i16 as i32
                                        > 1
                                {
                                    true
                                } else {
                                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                        crate::cell_refs::FAMILY,
                                        0x0040_fe20,
                                        crate::cell_refs::extra_list::items_in_list(
                                            e,
                                            crate::word_as(split)
                                        )
                                    ))
                                    .u32()
                                        == 0
                                };
                                if drop_split {
                                    delete_object(e, split);
                                    split = 0;
                                }
                            } else {
                                if kind == 0x73 || kind == 0x18 || kind == 0x1a {
                                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(extra_item), crate::word_as(1u32)); words extra_item, 1u32);
                                }
                                split = extra_item;
                                let list = e.mem.u32(entry);
                                list_call_with_item(e, LIST_REMOVE, list, extra_item);
                                let replacement = new_extra_list(e);
                                let leveled_base = engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_8720,
                                    crate::extra_data::access::leveled_item(
                                        e,
                                        crate::word_as(extra_item)
                                    )
                                );
                                let leveled_value = e.mem.u32(leveled_base + 0xc);
                                engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_d280,
                                    crate::extra_data::packages::set_leveled_item_index(
                                        e,
                                        crate::word_as(replacement),
                                        crate::word_as(leveled_value)
                                    )
                                );
                                let list = e.mem.u32(entry);
                                list_call_with_item(e, LIST_ADD, list, replacement);
                                engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_d000,
                                    crate::extra_data::packages::remove_leveled_item(
                                        e,
                                        crate::word_as(split)
                                    )
                                );
                                let held = engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_8770,
                                    crate::extra_data::access::count(e, crate::word_as(extra_item))
                                ) as i16 as i32;
                                set_entry_number(e, entry, held.wrapping_mul(-1));
                            }
                            {
                                let _caller = e.mark_caller_word(
                                    engine_core::extend::Hook::MarkScriptEvent,
                                    actor,
                                );
                                e.call(SET_ACTION_FLAG, &args![actor, split, 4u32]);
                            }
                            item_count = count;
                            count -= count;
                        } else {
                            let number = entry_number(e, entry) - item_count;
                            set_entry_number(e, entry, number);
                            let temp_number =
                                e.get(Ptr::<ItemChange>::new(temp), ItemChange::iNumber);
                            engine_core::typed_call!(
                                crate::ai::FAMILY,
                                0x006e_cd40,
                                crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                                    e,
                                    crate::word_as(temp),
                                    crate::word_as(temp_number + item_count)
                                )
                            );
                            split = extra_item;
                            count -= item_count;
                            let list = e.mem.u32(entry);
                            list_call_with_item(e, LIST_REMOVE, list, extra_item);
                            if extra_item != 0
                                && (engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0042_de90,
                                    crate::extra_data::more_setters::hot_key(
                                        e,
                                        crate::word_as(extra_item)
                                    )
                                ) as i8)
                                    >= 0
                                && entry_number(e, entry) > 0
                            {
                                let head_item = if e.mem.u32(entry) != 0 {
                                    let head = e.mem.u32(entry);
                                    list_item(e, head)
                                } else {
                                    0
                                };
                                let key = engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0042_de90,
                                    crate::extra_data::more_setters::hot_key(
                                        e,
                                        crate::word_as(extra_item)
                                    )
                                ) as i8 as i32;
                                {
                                    let parameters =
                                        args![this, Ptr::<()>::new(entry), head_item, key];
                                    e.inline_helper().call(0x004b_f800, &parameters);
                                };
                            }
                            extra_item = 0;
                            {
                                let _caller = e.mark_caller_word(
                                    engine_core::extend::Hook::MarkScriptEvent,
                                    actor,
                                );
                                e.call(SET_ACTION_FLAG, &args![actor, split, 4u32]);
                            }
                            if engine_core::typed_call!(
                                crate::forms::FAMILY,
                                0x004b_ca60,
                                crate::forms::fields::inventorychanges_read_u32_at_4(
                                    e,
                                    crate::word_as(Ptr::<()>::new(split))
                                )
                            ) {
                                delete_object(e, split);
                                split = 0;
                            }
                        }
                        if split != 0
                            && engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8ab0, crate::extra_data::access::worn(e, crate::word_as(split), false); words split, 0u32)
                        {
                            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_b010, crate::extra_data::setters::remove_worn(e, crate::word_as(split), false); words split, 0u32);
                            if engine_core::typed_call!(
                                crate::forms::FAMILY,
                                0x004b_ca60,
                                crate::forms::fields::inventorychanges_read_u32_at_4(
                                    e,
                                    crate::word_as(Ptr::<()>::new(split))
                                )
                            ) {
                                delete_object(e, split);
                                split = 0;
                            }
                        }
                        if split != 0
                            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0040_fe20,
                                crate::cell_refs::extra_list::items_in_list(
                                    e,
                                    crate::word_as(split)
                                )
                            ))
                            .u32()
                                != 0
                        {
                            ensure_extra_list(e, temp);
                            let head = e.mem.u32(temp);
                            list_call_with_item(e, LIST_ADD, head, split);
                        }
                        if drop_flag != 0 {
                            if split == 0
                                || engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_c8d0,
                                    crate::extra_data::cell_data::reference_pointer(
                                        e,
                                        crate::word_as(split)
                                    )
                                ) == 0
                            {
                                let entry_form = e.mem.u32(entry + 8);
                                result = {
                                    let parameters = args![
                                        this, actor, entry_form, item_count, 0, position, rotation
                                    ];
                                    e.inline_helper().call(0x004c_6dd0, &parameters).u32()
                                };
                                e.vcall(result, 0x48, &args![0x400u32]);
                                if split != 0
                                    && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                        crate::cell_refs::FAMILY,
                                        0x0040_fe20,
                                        crate::cell_refs::extra_list::items_in_list(
                                            e,
                                            crate::word_as(split)
                                        )
                                    ))
                                    .u32()
                                        != 0
                                {
                                    copy_extra_onto_dropped(e, result, split);
                                }
                                after_drop_checks(e, actor, result);
                                delete_item_change(e, temp);
                                temp = 0;
                                delete_object(e, split);
                            } else {
                                drop_referenced_item(
                                    e,
                                    this,
                                    actor,
                                    entry,
                                    item_count,
                                    &mut split,
                                    extra_item,
                                    position,
                                    rotation,
                                    &mut temp,
                                    &mut result,
                                    false,
                                );
                            }
                        } else if target != 0 {
                            let temp_head = e.mem.u32(temp);
                            if temp_head != 0 {
                                let mut node_t = temp_head;
                                while node_t != 0 && list_item(e, node_t) != 0 {
                                    let given = list_item(e, node_t);
                                    if engine_core::typed_call!(
                                        crate::extra_data::FAMILY,
                                        0x0041_8660,
                                        crate::extra_data::access::ownership(
                                            e,
                                            crate::word_as(given)
                                        )
                                    ) == 0
                                    {
                                        let item_owner = removal_owner(e, actor);
                                        if set_owner != 0 {
                                            let temp_form = typed_call!(
                                                leaf::FAMILY,
                                                0x0044_ddc0,
                                                leaf::word_at_8(e, temp)
                                            );
                                            if !engine_core::typed_call!(
                                                crate::forms::FAMILY,
                                                0x0048_1f10,
                                                crate::forms::methods::tes_container_is_gold(
                                                    e,
                                                    crate::word_as(temp_form)
                                                )
                                            ) {
                                                engine_core::typed_call!(
                                                    crate::extra_data::FAMILY,
                                                    0x0041_9700,
                                                    crate::extra_data::access::set_ownership(
                                                        e,
                                                        crate::word_as(given),
                                                        crate::word_as(item_owner)
                                                    )
                                                );
                                            }
                                        }
                                    }
                                    let temp_form = typed_call!(
                                        leaf::FAMILY,
                                        0x0044_ddc0,
                                        leaf::word_at_8(e, temp)
                                    );
                                    e.vcall(target, 0x190, &args![temp_form, given, item_count]);
                                    node_t = list_next(e, node_t);
                                }
                                delete_item_change(e, temp);
                                temp = 0;
                            } else {
                                let mut given = 0u32;
                                let item_owner = removal_owner(e, actor);
                                if set_owner != 0 {
                                    let temp_form = typed_call!(
                                        leaf::FAMILY,
                                        0x0044_ddc0,
                                        leaf::word_at_8(e, temp)
                                    );
                                    if !engine_core::typed_call!(
                                        crate::forms::FAMILY,
                                        0x0048_1f10,
                                        crate::forms::methods::tes_container_is_gold(
                                            e,
                                            crate::word_as(temp_form)
                                        )
                                    ) {
                                        given = new_extra_list(e);
                                        engine_core::typed_call!(
                                            crate::extra_data::FAMILY,
                                            0x0041_9700,
                                            crate::extra_data::access::set_ownership(
                                                e,
                                                crate::word_as(given),
                                                crate::word_as(item_owner)
                                            )
                                        );
                                        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(given), crate::word_as(crate::word_as::<u16>(count) as u32)); words given, crate::word_as::<u16>(count) as u32);
                                    }
                                }
                                let temp_form = typed_call!(
                                    leaf::FAMILY,
                                    0x0044_ddc0,
                                    leaf::word_at_8(e, temp)
                                );
                                e.vcall(target, 0x190, &args![temp_form, given, item_count]);
                                delete_item_change(e, temp);
                                temp = 0;
                            }
                            searching = false;
                        } else {
                            if !engine_core::typed_call!(
                                crate::interface::FAMILY,
                                0x0070_5020,
                                crate::interface::interface_cpp::fn_00705020(e)
                            ) && !engine_core::typed_call!(
                                crate::interface::FAMILY,
                                0x0070_5000,
                                crate::interface::interface_cpp::fn_00705000(e)
                            ) && !(engine_core::typed_call!(
                                crate::interface::FAMILY,
                                0x0070_2680,
                                crate::interface::interface_cpp::interface_is_menu_id_visible(
                                    e,
                                    crate::word_as(0x40bu32),
                                    0u32
                                )
                            ) != 0)
                                && !(engine_core::typed_call!(
                                    crate::interface::FAMILY,
                                    0x0070_2680,
                                    crate::interface::interface_cpp::interface_is_menu_id_visible(
                                        e,
                                        crate::word_as(0x422u32),
                                        0u32
                                    )
                                ) != 0)
                            {
                                {
                                    let parameters = args![Ptr::<()>::new(temp)];
                                    e.inline_helper().call(0x004b_c780, &parameters);
                                };
                            }
                            delete_item_change(e, temp);
                            temp = 0;
                        }
                    }
                    if count > 0 {
                        if repeat != 0 {
                            return typed_call!(crate::forms::FAMILY, 0x004c_37d0, crate::forms::actor_inventory::remove_items(e, this, actor, form, set_owner, count, 0, drop_flag, target,
                                position, rotation, 1, 0, 0); inline);
                        }
                        if result != 0 {
                            return result;
                        }
                        if node == 0 {
                            extra = 0;
                            break;
                        }
                    }
                }
            } else {
                let available = if in_container < 0 {
                    in_container
                        .wrapping_mul(-1)
                        .wrapping_add(entry_number(e, entry))
                } else {
                    in_container.wrapping_add(entry_number(e, entry))
                };
                if available < 0 && in_container >= 0 {
                    return result;
                }
                let mut in_lists = 0i32;
                if e.mem.u32(entry) != 0 {
                    let listed = e
                        .inline_helper()
                        .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
                        .i32();
                    let worn = e
                        .inline_helper()
                        .call(0x004b_ddd0, &args![Ptr::<()>::new(entry), 0])
                        .bool();
                    in_lists = listed + worn as i32;
                }
                let mut free = available - in_lists;
                if free < 0 {
                    free = 0;
                }
                let mut taken_extra = 0u32;
                let mut dropped_extra = 0u32;
                let mut cursor = e.mem.u32(entry);
                let mut taken = 0i32;
                if free > 0 {
                    if e.inline_helper()
                        .call(0x004b_ddd0, &args![Ptr::<()>::new(entry), 0])
                        .bool()
                    {
                        let mut walk = e.mem.u32(entry);
                        while walk != 0 && list_item(e, walk) != 0 {
                            let list = list_item(e, walk);
                            let held = engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_8770,
                                crate::extra_data::access::count(e, crate::word_as(list))
                            ) as i16 as i32;
                            if engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8ab0, crate::extra_data::access::worn(e, crate::word_as(list), false); words list, 0u32)
                                && held > 1
                            {
                                engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(list), crate::word_as(held - count)); words list, held - count);
                            }
                            walk = list_next(e, walk);
                        }
                    } else if e
                        .inline_helper()
                        .call(0x004b_cb70, &args![Ptr::<()>::new(entry)])
                        .bool()
                    {
                        let mut walk = e.mem.u32(entry);
                        while walk != 0 && list_item(e, walk) != 0 {
                            let list = list_item(e, walk);
                            let held = engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_8770,
                                crate::extra_data::access::count(e, crate::word_as(list))
                            ) as i16 as i32;
                            if engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_8750,
                                crate::extra_data::access::has_leveled_item(
                                    e,
                                    crate::word_as(list)
                                )
                            ) && held > 1
                            {
                                engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(list), crate::word_as(held - count)); words list, held - count);
                            }
                            walk = list_next(e, walk);
                        }
                    }
                    if free >= count {
                        if negative_container == 0 {
                            let number = entry_number(e, entry) - count;
                            set_entry_number(e, entry, number);
                        }
                        taken = count;
                        count = 0;
                    } else {
                        if container != 0
                            && engine_core::typed_call!(crate::forms::FAMILY, 0x0048_2a90, crate::forms::record_values::tes_container_get_object_count(e, crate::word_as(container), crate::word_as(form)); registers container, form).i32() > 0
                        {
                            let number = entry_number(e, entry) - free;
                            set_entry_number(e, entry, number);
                        }
                        taken = free;
                        count -= free;
                        if entry_number(e, entry).wrapping_add(in_container) < 0 {
                            if in_container != 0 {
                                set_entry_number(e, entry, in_container.wrapping_mul(-1));
                            } else {
                                set_entry_number(e, entry, 0);
                            }
                        } else {
                            let number = entry_number(e, entry) - taken;
                            set_entry_number(e, entry, number);
                        }
                    }
                    if drop_flag != 0 {
                        result = e
                            .inline_helper()
                            .call(
                                0x004c_6dd0,
                                &args![this, actor, form, taken, 0, position, rotation],
                            )
                            .u32();
                        after_drop_checks(e, actor, result);
                        delete_item_change(e, temp);
                        temp = 0;
                        if dropped_extra != 0 {
                            delete_object(e, dropped_extra);
                        }
                        dropped_extra = 0;
                    } else if target != 0 {
                        let item_owner = removal_owner(e, actor);
                        if set_owner != 0
                            && !engine_core::typed_call!(
                                crate::forms::FAMILY,
                                0x0048_1f10,
                                crate::forms::methods::tes_container_is_gold(
                                    e,
                                    crate::word_as(form)
                                )
                            )
                            && (form_type_of(e, form) != 0x29 || target != player)
                        {
                            if extra == 0 {
                                extra = new_extra_list(e);
                            }
                            engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_9700,
                                crate::extra_data::access::set_ownership(
                                    e,
                                    crate::word_as(extra),
                                    crate::word_as(item_owner)
                                )
                            );
                            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(extra), crate::word_as(crate::word_as::<u16>(taken) as u32)); words extra, crate::word_as::<u16>(taken) as u32);
                        }
                        if extra != 0 && target == player && form_type_of(e, form) == 0x29 {
                            engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_aed0,
                                crate::extra_data::setters::remove_ownership(
                                    e,
                                    crate::word_as(extra)
                                )
                            );
                        }
                        e.vcall(target, 0x190, &args![form, extra, taken]);
                        delete_item_change(e, temp);
                        temp = 0;
                    }
                    delete_item_change(e, temp);
                    temp = 0;
                }

                let listed_head = e.mem.u32(entry);
                if count > 0
                    && listed_head != 0
                    && !typed_call!(
                        leaf::FAMILY,
                        0x0082_56d0,
                        leaf::both_words_zero(e, listed_head)
                    )
                {
                    cursor = e.mem.u32(entry);
                    while cursor != 0 && list_item(e, cursor) != 0 && count > 0 {
                        let mut usable = true;
                        taken_extra = list_item(e, cursor);
                        delete_item_change(e, temp);
                        temp = new_default_item_change(e);
                        if entry != 0 {
                            let entry_form =
                                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                            e.mem.set_u32(temp + 8, entry_form);
                        }
                        if (engine_core::typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_8770,
                            crate::extra_data::access::count(e, crate::word_as(taken_extra))
                        ) as i16)
                            < 0
                        {
                            usable = false;
                            cursor = list_next(e, cursor);
                        } else {
                            if engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8ab0, crate::extra_data::access::worn(e, crate::word_as(taken_extra), false); words taken_extra, 0u32)
                                && engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_8770,
                                    crate::extra_data::access::count(
                                        e,
                                        crate::word_as(taken_extra)
                                    )
                                ) as i16 as i32
                                    <= 1
                            {
                                let mut clear_extra = false;
                                let items =
                                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                        crate::cell_refs::FAMILY,
                                        0x0040_fe20,
                                        crate::cell_refs::extra_list::items_in_list(
                                            e,
                                            crate::word_as(taken_extra)
                                        )
                                    ))
                                    .u32();
                                if (items <= 1)
                                    || (engine_core::abi::RetVal::into_ret(
                                        engine_core::typed_call!(
                                            crate::cell_refs::FAMILY,
                                            0x0040_fe20,
                                            crate::cell_refs::extra_list::items_in_list(
                                                e,
                                                crate::word_as(taken_extra)
                                            )
                                        ),
                                    )
                                    .u32()
                                        == 2
                                        && engine_core::typed_call!(
                                            crate::extra_data::FAMILY,
                                            0x0041_8770,
                                            crate::extra_data::access::count(
                                                e,
                                                crate::word_as(taken_extra)
                                            )
                                        ) as i16 as i32
                                            > 1)
                                {
                                    clear_extra = true;
                                }
                                if clear_extra {
                                    extra = 0;
                                }
                                let held = engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_8770,
                                    crate::extra_data::access::count(
                                        e,
                                        crate::word_as(taken_extra)
                                    )
                                ) as i16 as i32;
                                let entry_form = typed_call!(
                                    leaf::FAMILY,
                                    0x0044_ddc0,
                                    leaf::word_at_8(e, entry)
                                );
                                let unequipped = e
                                    .vcall(actor, 0x188, &args![entry_form, held, taken_extra])
                                    .bool();
                                if unequipped {
                                    result = typed_call!(crate::forms::FAMILY, 0x004c_37d0, crate::forms::actor_inventory::remove_items(e, this, actor, form, set_owner, count, extra, drop_flag,
                                        target, position, rotation, 1, 0, 0); inline);
                                } else {
                                    no_unequip_message(e, actor);
                                }
                                delete_item_change(e, temp);
                                return result;
                            }
                            let held = engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_8770,
                                crate::extra_data::access::count(e, crate::word_as(taken_extra))
                            ) as i16 as i32;
                            taken = held;
                            if taken > count
                                || engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_8720,
                                    crate::extra_data::access::leveled_item(
                                        e,
                                        crate::word_as(taken_extra)
                                    )
                                ) != 0
                            {
                                leveled = engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_8720,
                                    crate::extra_data::access::leveled_item(
                                        e,
                                        crate::word_as(taken_extra)
                                    )
                                );
                                if leveled != 0 {
                                    if count >= taken {
                                        let number =
                                            entry_number(e, entry) + taken.wrapping_mul(-1);
                                        set_entry_number(e, entry, number);
                                        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(taken_extra), crate::word_as(taken.wrapping_mul(-1))); words taken_extra, taken.wrapping_mul(-1));
                                    } else {
                                        let number =
                                            entry_number(e, entry) + count.wrapping_mul(-1);
                                        set_entry_number(e, entry, number);
                                        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(taken_extra), crate::word_as(taken - count)); words taken_extra, taken - count);
                                    }
                                } else {
                                    let number = entry_number(e, entry) - count;
                                    set_entry_number(e, entry, number);
                                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(taken_extra), crate::word_as(taken - count)); words taken_extra, taken - count);
                                }
                                dropped_extra = new_extra_list(e);
                                engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_2490, crate::extra_data::copy::copy_list_for_reference(e, crate::word_as(dropped_extra), crate::word_as(taken_extra), false); words dropped_extra, taken_extra, 0u32);
                                engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_d000,
                                    crate::extra_data::packages::remove_leveled_item(
                                        e,
                                        crate::word_as(dropped_extra)
                                    )
                                );
                                if taken < count {
                                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(dropped_extra), crate::word_as(crate::word_as::<u16>(taken) as u32)); words dropped_extra, crate::word_as::<u16>(taken) as u32);
                                } else {
                                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(dropped_extra), crate::word_as(crate::word_as::<u16>(count) as u32)); words dropped_extra, crate::word_as::<u16>(count) as u32);
                                }
                                if count < taken {
                                    taken = count;
                                }
                                count -= taken;
                                if engine_core::typed_call!(
                                    crate::forms::FAMILY,
                                    0x004b_ca60,
                                    crate::forms::fields::inventorychanges_read_u32_at_4(
                                        e,
                                        crate::word_as(Ptr::<()>::new(dropped_extra))
                                    )
                                ) {
                                    delete_object(e, dropped_extra);
                                    dropped_extra = 0;
                                } else {
                                    ensure_extra_list(e, temp);
                                    let head = e.mem.u32(temp);
                                    list_call_with_item(e, LIST_ADD, head, dropped_extra);
                                }
                            } else {
                                let number = entry_number(e, entry) - taken;
                                set_entry_number(e, entry, number);
                                let temp_number =
                                    e.get(Ptr::<ItemChange>::new(temp), ItemChange::iNumber);
                                engine_core::typed_call!(
                                    crate::ai::FAMILY,
                                    0x006e_cd40,
                                    crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                                        e,
                                        crate::word_as(temp),
                                        crate::word_as(temp_number + taken)
                                    )
                                );
                                dropped_extra = taken_extra;
                                count -= taken;
                                let list = e.mem.u32(entry);
                                list_call_with_item(e, LIST_REMOVE, list, dropped_extra);
                                taken_extra = 0;
                                if engine_core::typed_call!(
                                    crate::forms::FAMILY,
                                    0x004b_ca60,
                                    crate::forms::fields::inventorychanges_read_u32_at_4(
                                        e,
                                        crate::word_as(Ptr::<()>::new(dropped_extra))
                                    )
                                ) {
                                    delete_object(e, dropped_extra);
                                    dropped_extra = 0;
                                } else {
                                    ensure_extra_list(e, temp);
                                    let head = e.mem.u32(temp);
                                    list_call_with_item(e, LIST_ADD, head, dropped_extra);
                                }
                            }
                        }
                        if entry != 0 && usable {
                            if drop_flag != 0 {
                                if dropped_extra == 0
                                    || engine_core::typed_call!(
                                        crate::extra_data::FAMILY,
                                        0x0041_c8d0,
                                        crate::extra_data::cell_data::reference_pointer(
                                            e,
                                            crate::word_as(dropped_extra)
                                        )
                                    ) == 0
                                {
                                    let entry_form = e.mem.u32(entry + 8);
                                    result = {
                                        let parameters = args![
                                            this, actor, entry_form, taken, 0, position, rotation
                                        ];
                                        e.inline_helper().call(0x004c_6dd0, &parameters).u32()
                                    };
                                    after_drop_checks(e, actor, result);
                                    if dropped_extra != 0
                                        && engine_core::abi::RetVal::into_ret(
                                            engine_core::typed_call!(
                                                crate::cell_refs::FAMILY,
                                                0x0040_fe20,
                                                crate::cell_refs::extra_list::items_in_list(
                                                    e,
                                                    crate::word_as(dropped_extra)
                                                )
                                            ),
                                        )
                                        .u32()
                                            != 0
                                    {
                                        copy_extra_onto_dropped(e, result, dropped_extra);
                                    }
                                    delete_item_change(e, temp);
                                    temp = 0;
                                    delete_object(e, dropped_extra);
                                    dropped_extra = 0;
                                } else {
                                    drop_referenced_item(
                                        e,
                                        this,
                                        actor,
                                        entry,
                                        taken,
                                        &mut dropped_extra,
                                        taken_extra,
                                        position,
                                        rotation,
                                        &mut temp,
                                        &mut result,
                                        true,
                                    );
                                }
                                delete_item_change(e, temp);
                                temp = 0;
                            } else if target != 0 {
                                let given;
                                let temp_head = e.mem.u32(temp);
                                if temp_head != 0 {
                                    given = list_item(e, temp_head);
                                } else {
                                    given = new_extra_list(e);
                                    let node_slot = new_list_node(e);
                                    e.mem.set_u32(temp, node_slot);
                                    list_call_with_item(e, LIST_ADD, node_slot, given);
                                }
                                let item_owner = removal_owner(e, actor);
                                let temp_form = typed_call!(
                                    leaf::FAMILY,
                                    0x0044_ddc0,
                                    leaf::word_at_8(e, temp)
                                );
                                if set_owner != 0
                                    && !engine_core::typed_call!(
                                        crate::forms::FAMILY,
                                        0x0048_1f10,
                                        crate::forms::methods::tes_container_is_gold(
                                            e,
                                            crate::word_as(temp_form)
                                        )
                                    )
                                {
                                    engine_core::typed_call!(
                                        crate::extra_data::FAMILY,
                                        0x0041_9700,
                                        crate::extra_data::access::set_ownership(
                                            e,
                                            crate::word_as(given),
                                            crate::word_as(item_owner)
                                        )
                                    );
                                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(given), crate::word_as(crate::word_as::<u16>(taken) as u32)); words given, crate::word_as::<u16>(taken) as u32);
                                } else {
                                    engine_core::typed_call!(
                                        crate::extra_data::FAMILY,
                                        0x0041_aed0,
                                        crate::extra_data::setters::remove_ownership(
                                            e,
                                            crate::word_as(given)
                                        )
                                    );
                                }
                                let temp_form = typed_call!(
                                    leaf::FAMILY,
                                    0x0044_ddc0,
                                    leaf::word_at_8(e, temp)
                                );
                                e.vcall(target, 0x190, &args![temp_form, given, taken]);
                                delete_item_change(e, temp);
                                temp = 0;
                            } else {
                                if delete_extras != 0 {
                                    {
                                        let parameters = args![Ptr::<()>::new(temp)];
                                        e.inline_helper().call(0x004b_c780, &parameters);
                                    };
                                }
                                delete_item_change(e, temp);
                                temp = 0;
                            }
                            if taken_extra != 0 {
                                cursor = list_next(e, cursor);
                            }
                            if count != 0 {
                                kept_going = true;
                            }
                        } else {
                            delete_item_change(e, temp);
                            temp = 0;
                            delete_object(e, dropped_extra);
                            dropped_extra = 0;
                        }
                    }
                }
                let _ = (taken_extra, dropped_extra, cursor);
            }
            entry = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),form,1u32,0u32); inline);
        }
        if repeat != 0 && count > 0 {
            return typed_call!(crate::forms::FAMILY, 0x004c_37d0, crate::forms::actor_inventory::remove_items(e, this, actor, form, set_owner, count, extra, drop_flag, target, position,
                rotation, 1, 0, 0); inline);
        }
        if (entry == 0 || kept_going) && in_container != 0 {
            if entry != 0 {
                in_container = in_container.wrapping_add(entry_number(e, entry));
            }
            if in_container == 0 {
                let list = e.mem.u32(entry);
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0047_0470,
                    crate::scene::containers::list_clear(e, crate::word_as(list))
                );
                return result;
            }
            if drop_flag != 0 {
                result = e
                    .inline_helper()
                    .call(
                        0x004c_6dd0,
                        &args![this, actor, form, count, 0, position, rotation],
                    )
                    .u32();
                after_drop_checks(e, actor, result);
            } else if target != 0 {
                let item_owner = removal_owner(e, actor);
                if set_owner != 0
                    && !engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_1f10,
                        crate::forms::methods::tes_container_is_gold(e, crate::word_as(form))
                    )
                {
                    if extra == 0 {
                        extra = new_extra_list(e);
                    }
                    engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_9700,
                        crate::extra_data::access::set_ownership(
                            e,
                            crate::word_as(extra),
                            crate::word_as(item_owner)
                        )
                    );
                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(extra), crate::word_as(crate::word_as::<u16>(count) as u32)); words extra, crate::word_as::<u16>(count) as u32);
                } else if extra != 0 {
                    engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_aed0,
                        crate::extra_data::setters::remove_ownership(e, crate::word_as(extra))
                    );
                }
                if count > 0 {
                    if form_type_of(e, form) == 0x31 && target == player {
                        let mut bad_karma = false;
                        if set_owner != 0 && item_owner != 0 {
                            if form_type_of(e, item_owner) == 8 {
                                bad_karma = !engine_core::typed_call!(
                                    crate::forms::FAMILY,
                                    0x0047_d7c0,
                                    crate::forms::actor_base_data::faction_flag_2(
                                        e,
                                        crate::word_as(item_owner)
                                    )
                                );
                            } else {
                                let karma = e.vcall(item_owner + 0x100, 0xc, &args![0x17u32]).f32();
                                let alignment =
                                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                        crate::forms::FAMILY,
                                        0x0047_e040,
                                        crate::forms::actor_base_data::alignment_for_karma(
                                            e,
                                            crate::word_as(karma)
                                        )
                                    ))
                                    .u32();
                                if alignment != 2 && alignment != 4 {
                                    bad_karma = true;
                                }
                            }
                        }
                        if bad_karma {
                            let reward = engine_core::typed_call!(
                                crate::game_update::FAMILY,
                                0x0040_3e20,
                                crate::game_update::readers::setting_float(
                                    e,
                                    crate::word_as(KARMA_REWARD_OWNER)
                                )
                            );
                            let value = e.mem.f32(reward);
                            let amount = float_to_int(e, value as f64);
                            engine_core::typed_call!(
                                crate::ai::FAMILY,
                                0x0094_fd30,
                                crate::ai::player_character_p2::player_character_reward_karma(
                                    e,
                                    crate::word_as(player),
                                    crate::word_as(amount)
                                )
                            );
                        }
                        engine_core::typed_call!(crate::ai::FAMILY, 0x0096_6a70, crate::ai::playercharacter_p3::player_character_add_note(e, crate::word_as(player), crate::word_as(form), 1u8); words player, form, 1u32);
                    } else {
                        e.vcall(target, 0x190, &args![form, extra, count]);
                    }
                }
            }
            delete_item_change(e, temp);
            if entry == 0 {
                entry = new_item_change(e, form, count.wrapping_mul(-1) as u32);
                let list = e.get(this, InventoryChanges::pListofChanges).addr();
                list_call_with_item(e, LIST_ADD_TAIL, list, entry);
            } else {
                let number = entry_number(e, entry) - count;
                set_entry_number(e, entry, number);
            }
        }
        entry = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),form,1u32,0u32); inline);
        if entry != 0 {
            let mut remove_entry = false;
            if leveled == 0 || e.vcall(actor, 0x100, &args![]).bool() {
                let number = entry_number(e, entry);
                remove_entry = if number != 0 || in_container != 0 {
                    let head = e.mem.u32(entry);
                    head != 0
                        && typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, head))
                        && number == 0
                } else {
                    true
                };
            }
            if remove_entry {
                if !engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0070_5020,
                    crate::interface::interface_cpp::fn_00705020(e)
                ) && !engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0070_5000,
                    crate::interface::interface_cpp::fn_00705000(e)
                ) && !(engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0070_2680,
                    crate::interface::interface_cpp::interface_is_menu_id_visible(
                        e,
                        crate::word_as(0x40bu32),
                        0u32
                    )
                ) != 0)
                    && !(engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x0070_2680,
                        crate::interface::interface_cpp::interface_is_menu_id_visible(
                            e,
                            crate::word_as(0x40bu32),
                            0u32
                        )
                    ) != 0)
                {
                    {
                        let parameters = args![Ptr::<()>::new(entry)];
                        e.inline_helper().call(0x004b_c780, &parameters);
                    };
                }
                let list = e.get(this, InventoryChanges::pListofChanges).addr();
                list_call_with_item(e, LIST_REMOVE, list, entry);
                delete_item_change(e, entry);
            } else if entry_number(e, entry).wrapping_add(in_container) < 0
                && !e
                    .inline_helper()
                    .call(0x004b_ddd0, &args![Ptr::<()>::new(entry), 0])
                    .bool()
                && e.mem.u32(entry) != 0
                && leveled == 0
            {
                let list = e.mem.u32(entry);
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0047_0470,
                    crate::scene::containers::list_clear(e, crate::word_as(list))
                );
            }
        }
        if kept_weapon
            && engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008a_1710,
                crate::ai::actor_update::current_weapon(e, crate::word_as(player_actor))
            ) != 0
        {
            let weapon = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008a_1710,
                crate::ai::actor_update::current_weapon(e, crate::word_as(player_actor))
            );
            e.vcall(player_actor, 0x3ec, &args![weapon, 0u32, 0u32, 0u32]);
        }
        result
    })
}

// Typed from 004c6f60
pub fn best_ammunition(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    reference: u32,
    _unused_1: u32,
) -> u32 {
    with_scope_guard(e, 0x13b5, |e| {
        let mut best = e.global::<f32>(NEGATIVE_FLOAT_MAX);
        let mut best_container_form = 0u32;
        let mut best_changes_form = 0u32;
        let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
        let mut node = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
        );
        while node != 0 {
            let object = list_item(e, node);
            let mut ammo = 0u32;
            if object != 0 {
                let form = e.mem.u32(object + 4);
                ammo = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_43fb,
                    crate::crt::rtti::rt_dyn_cast(
                        e,
                        crate::word_as(form),
                        0u32,
                        crate::word_as(TYPE_TES_BOUND_OBJECT),
                        crate::word_as(TYPE_TES_AMMO),
                        0u32
                    )
                );
            }
            if ammo != 0 {
                let entry = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),ammo,1u32,0u32); inline);
                let object = list_item(e, node);
                let count = e.mem.u32(object) as i32;
                let counts = entry == 0 || entry_number(e, entry).wrapping_add(count) > 0 || {
                    let object = list_item(e, node);
                    (e.mem.u32(object) as i32) < 0
                };
                if counts {
                    let desirability = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x005f_0d60,
                        crate::forms::actor_base::get_desirability(
                            e,
                            crate::word_as(reference),
                            crate::word_as(ammo)
                        )
                    );
                    if best < desirability {
                        best = desirability;
                        best_container_form = ammo;
                    }
                }
            }
            node = list_next(e, node);
        }
        let mut node = e.get(this, InventoryChanges::pListofChanges).addr();
        while node != 0 {
            let item = list_item(e, node);
            let mut ammo = 0u32;
            if item != 0 {
                let form = e.mem.u32(item + 8);
                ammo = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_43fb,
                    crate::crt::rtti::rt_dyn_cast(
                        e,
                        crate::word_as(form),
                        0u32,
                        crate::word_as(TYPE_TES_BOUND_OBJECT),
                        crate::word_as(TYPE_TES_AMMO),
                        0u32
                    )
                );
            }
            if ammo != 0
                && (!e
                    .inline_helper()
                    .call(0x004b_cb70, &args![Ptr::<()>::new(item)])
                    .bool()
                    || entry_number(e, item) >= 0)
                && entry_number(e, item) != 0
            {
                let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
                if !engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1eb0, crate::forms::record_values::tescontainer_test_offset(e, crate::word_as(container), crate::word_as(ammo)); registers container, ammo).bool() {
                    let desirability = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x005f_0d60,
                        crate::forms::actor_base::get_desirability(
                            e,
                            crate::word_as(reference),
                            crate::word_as(ammo)
                        )
                    );
                    if best < desirability {
                        best = desirability;
                        best_changes_form = ammo;
                    }
                }
            }
            node = list_next(e, node);
        }
        if best_changes_form != 0 && best_changes_form != best_container_form {
            let changes_value = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_0d60,
                crate::forms::actor_base::get_desirability(
                    e,
                    crate::word_as(reference),
                    crate::word_as(best_changes_form)
                )
            );
            let container_value = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_0d60,
                crate::forms::actor_base::get_desirability(
                    e,
                    crate::word_as(reference),
                    crate::word_as(best_container_form)
                )
            );
            if container_value < changes_value {
                best_container_form = best_changes_form;
            }
        }
        let entry = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),best_container_form,1u32,0u32); inline);
        let mut result = 0u32;
        if best_container_form != 0 {
            result = new_default_item_change(e);
        }
        if entry != 0 {
            let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            e.mem.set_u32(result + 8, entry_form);
            let entry_list = e.mem.u32(entry);
            if entry_list != 0 && e.mem.u32(entry_list) != 0 {
                let node = new_list_node(e);
                e.mem.set_u32(result, node);
                crate::forms::unplaced_a_005::prepend(e, node, entry_list);
                let number = entry_number(e, entry);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x006e_cd40,
                    crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                        e,
                        crate::word_as(result),
                        crate::word_as(number)
                    )
                );
            }
        } else if best_container_form != 0 {
            e.mem.set_u32(result + 8, best_container_form);
            let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
            let mut count = e
                .call(CONTAINER_COUNT, &args![container, best_container_form])
                .i32();
            if count < 0 {
                count = count.wrapping_mul(-1);
            }
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x006e_cd40,
                crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                    e,
                    crate::word_as(result),
                    crate::word_as(count)
                )
            );
        }
        result
    })
}

// Typed from 004c7400
pub fn best_weapon(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    actor: u32,
    out: u32,
    weapon_type: i32,
    use_worn: u8,
) -> u32 {
    with_scope_guard(e, 0x1444, |e| {
        let mut best = 0.0f32;
        let mut result = 0u32;
        let mut rating_actor = actor;
        let mut owner_actor = 0u32;
        let owner = e.get(this, InventoryChanges::pRef).addr();
        if owner != 0 && e.vcall(owner, 0x100, &args![]).bool() {
            owner_actor = owner;
            rating_actor = owner;
            if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, owner_actor)) != 0 {
                let process =
                    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, owner_actor));
                if e.vcall(process, 0x388, &args![]).bool() {
                    return result;
                }
            }
        }
        if use_worn != 0 {
            let worn = e
                .inline_helper()
                .call(0x004c_8c10, &args![this, 5, 0])
                .u32();
            if worn != 0 {
                let list = e.mem.u32(worn);
                let first = e.mem.u32(list);
                if e.call(EXTRA_GET_CAN_NOT_WEAR, &args![first]).bool() {
                    return worn;
                }
            }
            delete_item_change(e, worn);
        }
        let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
        let mut node = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0066_ef50,
            crate::forms::actorvalue::actor_value_owner_get_clamped_actor_float_value(
                e,
                crate::word_as(actor + 0x100),
                0xbu32
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0066_ef20,
            crate::forms::actorvalue::actor_value_owner_get_clamped_actor_value(
                e,
                crate::word_as(actor + 0x100),
                5u32
            )
        );
        if owner_actor != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0089_3530,
                crate::ai::actor_p3::actor_get_fatigue_percentage(e, crate::word_as(owner_actor))
            );
        }
        let mut fraction = 1.0f32;

        while node != 0 {
            let object = list_item(e, node);
            let mut weapon = 0u32;
            if object != 0 {
                let form = e.mem.u32(object + 4);
                if form_type_of(e, form) == 0x28 {
                    weapon = e.mem.u32(object + 4);
                }
            }
            if weapon != 0 {
                let entry = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),weapon,1u32,0u32); inline);
                let counts = entry == 0
                    || {
                        let object = list_item(e, node);
                        entry_number(e, entry).wrapping_add(e.mem.u32(object) as i32) > 0
                    }
                    || {
                        let object = list_item(e, node);
                        (e.mem.u32(object) as i32) < 0
                    };
                if counts
                    && (weapon_type == 6
                        || weapon_type == engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0052_2c80, crate::forms::component_queries::tes_object_weap_get_combat_weapon_type(e, crate::word_as(weapon)))).i32())
                {
                    let mut usable = true;
                    let owner = e.get(this, InventoryChanges::pRef).addr();
                    e.vcall(owner, 0x100, &args![]);
                    let (ammo, ammo_asked) = e.with_stack(4, |e, flag| {
                        e.mem.set_u8(flag.addr(), 0);
                        let ammo = e
                            .inline_helper()
                            .call(0x004c_7300, &args![this, weapon, flag.addr()])
                            .u32();
                        (ammo, e.mem.u8(flag.addr()))
                    });
                    if ammo_asked != 0 && ammo == 0 {
                        usable = false;
                    }
                    if owner_actor == 0
                        || (engine_core::typed_call!(crate::ai::FAMILY, 0x008b_c9d0, crate::ai::actor_p6b::can_be_commanded(e, crate::word_as(owner_actor), crate::word_as(weapon), 1u8); words owner_actor, weapon, 1u32)
                            && usable)
                    {
                        e.vcall(weapon + 0x9c, 0x10, &args![]);

                        let ammo_slot = weapon + 0x74;
                        let mut limit_slot = if ammo_slot != 0 {
                            typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, ammo_slot))
                        } else {
                            0
                        };
                        ask_actor_value(e, actor, weapon);
                        let has_extras = entry != 0 && e.mem.u32(entry) != 0 && {
                            let head = e.mem.u32(entry);
                            list_item(e, head) != 0
                        };
                        if has_extras {
                            if limit_slot != 0 {
                                let health = {
                                    let parameters = args![Ptr::<()>::new(entry)];
                                    e.inline_helper().call(0x004b_d350, &parameters).f32()
                                };
                                let limit = e.vcall(limit_slot + 0x24, 0x8, &args![0u32]).f32();
                                if health < limit {
                                    limit_slot = 0;
                                }
                            }
                            let _ = limit_slot;
                            let mut cursor = e.mem.u32(entry);
                            while cursor != 0 {
                                let list = list_item(e, cursor);
                                if list != 0 {
                                    let health = weapon_list_health(e, weapon, list);
                                    if health > 0.0 {
                                        let form_health = engine_core::typed_call!(
                                            crate::forms::FAMILY,
                                            0x0048_73d0,
                                            crate::forms::methods::tes_health_form_get_form_health(
                                                e,
                                                crate::word_as(weapon)
                                            )
                                        );
                                        fraction =
                                            to_float(health as f64 / (form_health as u64 as f64));
                                        let rating = rate_weapon(
                                            e,
                                            rating_actor,
                                            weapon,
                                            fraction,
                                            entry,
                                            ammo,
                                        );
                                        if best < rating {
                                            best = rating;
                                            replace_best_weapon(e, &mut result, weapon, Some(list));
                                        }
                                    }
                                }
                                cursor = list_next(e, cursor);
                            }
                        } else {
                            let rating =
                                rate_weapon(e, rating_actor, weapon, fraction, entry, ammo);
                            if best < rating {
                                best = rating;
                                replace_best_weapon(e, &mut result, weapon, None);
                            }
                        }
                    }
                }
            }
            node = list_next(e, node);
        }

        let mut node = e.get(this, InventoryChanges::pListofChanges).addr();
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let item = list_item(e, node);
            let mut weapon = 0u32;
            let item_form = e.mem.u32(item + 8);
            if form_type_of(e, item_form) == 0x28 {
                weapon = e.mem.u32(item + 8);
            }
            if weapon != 0 {
                let mut usable = true;
                let owner = e.get(this, InventoryChanges::pRef).addr();
                e.vcall(owner, 0x100, &args![]);
                let (ammo, ammo_asked) = e.with_stack(4, |e, flag| {
                    e.mem.set_u8(flag.addr(), 0);
                    let ammo = e
                        .inline_helper()
                        .call(0x004c_7300, &args![this, weapon, flag.addr()])
                        .u32();
                    (ammo, e.mem.u8(flag.addr()))
                });
                if ammo_asked != 0 && ammo == 0 {
                    usable = false;
                }
                if (weapon_type == 6
                    || weapon_type
                        == engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0052_2c80,
                            crate::forms::component_queries::tes_object_weap_get_combat_weapon_type(
                                e,
                                crate::word_as(weapon)
                            )
                        ))
                        .i32())
                    && entry_number(e, item) != 0
                {
                    let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
                    if !engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1eb0, crate::forms::record_values::tescontainer_test_offset(e, crate::word_as(container), crate::word_as(weapon)); registers container, weapon).bool()
                        && engine_core::typed_call!(crate::ai::FAMILY, 0x008b_c9d0, crate::ai::actor_p6b::can_be_commanded(e, crate::word_as(owner_actor), crate::word_as(weapon), 1u8); words owner_actor, weapon, 1u32)
                        && (!e.inline_helper().call(0x004b_cb70, &args![Ptr::<()>::new(item)]).bool() || entry_number(e, item) >= 0)
                        && usable
                        && (e.global::<f32>(MINUS_ONE_FLOAT) as f64).partial_cmp(&e.global::<f64>(MINUS_ONE_DOUBLE)) != Some(std::cmp::Ordering::Less)
                    {
                        ask_actor_value(e, actor, weapon);
                        e.vcall(weapon + 0x9c, 0x10, &args![]);
                        let has_extras = item != 0 && e.mem.u32(item) != 0 && {
                            let head = e.mem.u32(item);
                            list_item(e, head) != 0
                        };
                        if has_extras {
                            let mut cursor = e.mem.u32(item);
                            while cursor != 0 && list_item(e, cursor) != 0 {
                                let list = list_item(e, cursor);
                                let health = weapon_list_health(e, weapon, list);
                                if health > 0.0 {
                                    let ammo_slot = weapon + 0x74;
                                    typed_call!(
                                        leaf::FAMILY,
                                        0x0072_6070,
                                        leaf::word_at_4(e, ammo_slot)
                                    );
                                    let form_health = engine_core::typed_call!(
                                        crate::forms::FAMILY,
                                        0x0048_73d0,
                                        crate::forms::methods::tes_health_form_get_form_health(
                                            e,
                                            crate::word_as(weapon)
                                        )
                                    );
                                    fraction = to_float(health as f64 / (form_health as u64 as f64));
                                    let rating =
                                        rate_weapon(e, rating_actor, weapon, fraction, item, ammo);
                                    if best < rating {
                                        best = rating;
                                        replace_best_weapon(e, &mut result, weapon, Some(list));
                                    }
                                }
                                cursor = list_next(e, cursor);
                            }
                        } else {
                            let rating = rate_weapon(e, rating_actor, weapon, fraction, item, ammo);
                            if best < rating {
                                best = rating;
                                replace_best_weapon(e, &mut result, weapon, None);
                            }
                        }
                    }
                }
            }
            node = list_next(e, node);
        }
        let score = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_4540,
            crate::forms::entry_conditions::combatformulas_query_setting_ai_melee_hand_mult(
                e,
                crate::word_as(best),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        ; words best, 0u32, 0u32))
        .f32();
        e.mem.set_f32(out, score);
        if result != 0 {
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, result));
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6390,
                crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(form))
            ))
            .u32() as i32
                == 10
                || engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_6390,
                    crate::cell_refs::methods::modelloader_get_current_weapon(
                        e,
                        crate::word_as(form)
                    )
                ))
                .u32() as i32
                    == 0xb
                || engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_6390,
                    crate::cell_refs::methods::modelloader_get_current_weapon(
                        e,
                        crate::word_as(form)
                    )
                ))
                .u32() as i32
                    == 0xd
            {
                let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, result));
                let count = typed_call!(crate::dispatch::FAMILY,0x004c_8f30,crate::dispatch::refs::item_count(e,this.cast(),form); inline);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x006e_cd40,
                    crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                        e,
                        crate::word_as(result),
                        crate::word_as(count)
                    )
                );
            }
        }
        result
    })
}

// Typed from 004c8220
pub fn best_slot_armor(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    _unused_1: u32,
    slot: i32,
    use_worn: u8,
) -> u32 {
    with_scope_guard(e, 0x163e, |e| {
        let mut best = e.global::<f32>(NEGATIVE_FLOAT_MAX);
        let mut result = 0u32;
        if use_worn != 0 {
            let worn = e
                .inline_helper()
                .call(0x004c_8c10, &args![this, slot, 0])
                .u32();
            if worn != 0 {
                let list = e.mem.u32(worn);
                let first = e.mem.u32(list);
                if e.call(EXTRA_GET_CAN_NOT_WEAR, &args![first]).bool() {
                    return worn;
                }
            }
            delete_item_change(e, worn);
        }
        let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
        let mut node = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
        );

        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let object = list_item(e, node);
            let form = e.mem.u32(object + 4);
            let armor = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    0u32,
                    crate::word_as(TYPE_TES_BOUND_OBJECT),
                    crate::word_as(TYPE_TES_OBJECT_ARMO),
                    0u32
                )
            );
            let entry = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),armor,1u32,0u32); inline);
            let counts = entry == 0
                || {
                    let object = list_item(e, node);
                    entry_number(e, entry).wrapping_add(e.mem.u32(object) as i32) > 0
                }
                || {
                    let object = list_item(e, node);
                    (e.mem.u32(object) as i32) < 0
                };
            if counts
                && armor != 0
                && slot != -1
                && engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_0af0,
                    crate::forms::biped::fills_slot(
                        e,
                        crate::word_as(armor + ARMOR_BIPED_MODEL),
                        crate::word_as(slot),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                )
            {
                let has_extras = entry != 0 && e.mem.u32(entry) != 0 && {
                    let head = e.mem.u32(entry);
                    list_item(e, head) != 0
                };
                if !has_extras {
                    let health = to_float(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_73d0,
                        crate::forms::methods::tes_health_form_get_form_health(
                            e,
                            crate::word_as(armor)
                        )
                    ) as u64 as f64);
                    let total = rate_armor(e, armor, health);
                    if best < total {
                        best = total;
                        replace_best_weapon(e, &mut result, armor, None);
                    }
                } else {
                    let mut cursor = e.mem.u32(entry);
                    while cursor != 0 && list_item(e, cursor) != 0 {
                        let list = list_item(e, cursor);
                        let health = armor_list_health(e, armor, list);
                        if health > 0.0 {
                            let total = rate_armor(e, armor, health);
                            if best < total {
                                best = total;
                                replace_best_weapon(e, &mut result, armor, Some(list));
                            }
                        }
                        cursor = list_next(e, cursor);
                    }
                }
            }
            node = list_next(e, node);
        }

        let mut node = e.get(this, InventoryChanges::pListofChanges).addr();
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let item_slot = list_item(e, node);
            let form = e.mem.u32(item_slot + 8);
            let armor = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    0u32,
                    crate::word_as(TYPE_TES_BOUND_OBJECT),
                    crate::word_as(TYPE_TES_OBJECT_ARMO),
                    0u32
                )
            );
            let item = list_item(e, node);
            if armor != 0 && entry_number(e, item) != 0 {
                let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
                if !engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1eb0, crate::forms::record_values::tescontainer_test_offset(e, crate::word_as(container), crate::word_as(armor)); registers container, armor).bool()
                    && slot != -1
                    && engine_core::typed_call!(crate::forms::FAMILY,0x0048_0af0,crate::forms::biped::fills_slot(e,crate::word_as(armor + ARMOR_BIPED_MODEL),crate::word_as(slot),crate::word_as(0u32),crate::word_as(0u32)))
                    && entry_number(e, item) >= 0
                {
                    let has_extras = item != 0 && e.mem.u32(item) != 0 && {
                        let head = e.mem.u32(item);
                        list_item(e, head) != 0
                    };
                    if !has_extras {
                        let health = to_float(engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0048_73d0,
                            crate::forms::methods::tes_health_form_get_form_health(
                                e,
                                crate::word_as(armor)
                            )
                        ) as u64 as f64);
                        let total = rate_armor(e, armor, health);
                        if best < total {
                            best = total;
                            replace_best_weapon(e, &mut result, armor, None);
                        }
                    } else {
                        let mut cursor = e.mem.u32(item);
                        while cursor != 0 && list_item(e, cursor) != 0 {
                            let list = list_item(e, cursor);
                            let health = armor_list_health(e, armor, list);
                            if health > 0.0 {
                                let total = rate_armor(e, armor, health);
                                if best < total {
                                    best = total;
                                    replace_best_weapon(e, &mut result, armor, Some(list));
                                }
                            }
                            cursor = list_next(e, cursor);
                        }
                    }
                }
            }
            node = list_next(e, node);
        }
        result
    })
}

// Typed from 004c8fd0
pub fn visible_stack_count(e: &mut Engine, this: Ptr<InventoryChanges>, include_all: u8) -> i32 {
    let mut count = 0i32;
    let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
    if container != 0 {
        let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
        let mut node = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
        );
        while node != 0 && list_item(e, node) != 0 {
            let mut object = list_item(e, node);
            let form = e.mem.u32(object + 4);
            let leveled_item = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    0u32,
                    crate::word_as(TYPE_TES_BOUND_OBJECT),
                    crate::word_as(TYPE_TES_LEV_ITEM),
                    0u32
                )
            );
            let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
            let in_container = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_2a90, crate::forms::record_values::tes_container_get_object_count(e, crate::word_as(container), crate::word_as(form)); registers container, form).i32();
            if include_all == 0 {
                let kind = form_type_of(e, form);
                if kind == 0x28 {
                    if !engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_bcf0,
                        crate::forms::fields::test_bit_7_at_100(e, crate::word_as(form))
                    ) {
                        object = 0;
                    }
                } else if kind == 0x29 {
                    if !e
                        .call(0x004c_94d0, &engine_core::args![Ptr::<()>::new(form)])
                        .bool()
                    {
                        object = 0;
                    }
                } else {
                    let biped = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_0db0,
                        crate::forms::biped::model_of(e, crate::word_as(form))
                    )
                    .addr();
                    if biped != 0
                        && !engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0048_0d90,
                            crate::forms::fields::tes_biped_model_form_get_playable(
                                e,
                                crate::word_as(biped)
                            )
                        )
                    {
                        object = 0;
                    }
                }
            }
            if object != 0 && leveled_item == 0 {
                let form = e.mem.u32(object + 4);
                let entry = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),form,1u32,0u32); inline);
                let magnitude = in_container.wrapping_abs();
                let kept = entry != 0
                    && entry_number(e, entry).wrapping_add(magnitude) > 0
                    && !(in_container < 0 && entry_number(e, entry) <= in_container);
                if !kept {
                    if entry == 0 {
                        count += 1;
                    }
                } else if e.mem.u32(entry) == 0 || {
                    let head = e.mem.u32(entry);
                    list_item(e, head) == 0
                } {
                    count += 1;
                } else {
                    count += e
                        .inline_helper()
                        .call(0x004b_ca80, &args![Ptr::<()>::new(entry)])
                        .i32();
                    if e.inline_helper()
                        .call(0x004b_ccb0, &args![Ptr::<()>::new(entry)])
                        .bool()
                    {
                        count += 1;
                    }
                    let listed = e
                        .inline_helper()
                        .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
                        .i32();
                    if listed < in_container.wrapping_add(entry_number(e, entry))
                        && {
                            let head = e.mem.u32(entry);
                            list_item(e, head) != 0
                        }
                        && !e
                            .inline_helper()
                            .call(0x004b_ddd0, &args![Ptr::<()>::new(entry), 0])
                            .bool()
                    {
                        let head = e.mem.u32(entry);
                        let first = list_item(e, head);
                        if !engine_core::typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_8750,
                            crate::extra_data::access::has_leveled_item(e, crate::word_as(first))
                        ) {
                            count += 1;
                        }
                    }
                }
            }
            node = list_next(e, node);
        }
    }
    let first_pass_count = count;
    let mut node = e.get(this, InventoryChanges::pListofChanges).addr();
    loop {
        if node == 0 || list_item(e, node) == 0 {
            return count + 1;
        }
        let entry = list_item(e, node);
        let mut advance = true;
        let mut listed_here = true;
        if entry != 0 {
            let list = e.mem.u32(entry);
            let leveled_head = list != 0 && {
                let first = list_item(e, list);
                first != 0
                    && engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8750,
                        crate::extra_data::access::has_leveled_item(e, crate::word_as(first))
                    )
            };
            if leveled_head {
                listed_here = true;
            } else {
                let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
                if container != 0 {
                    let form = e.mem.u32(entry + 8);
                    let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
                    if engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1eb0, crate::forms::record_values::tescontainer_test_offset(e, crate::word_as(container), crate::word_as(form)); registers container, form).bool() {
                        listed_here = false;
                    }
                }
            }
            if include_all == 0 {
                let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                let kind = form_type_of(e, form);
                if kind == 0x28 {
                    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                    if !engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_bcf0,
                        crate::forms::fields::test_bit_7_at_100(e, crate::word_as(form))
                    ) {
                        listed_here = false;
                    }
                } else if kind == 0x29 {
                    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                    if !e
                        .call(0x004c_94d0, &engine_core::args![Ptr::<()>::new(form)])
                        .bool()
                    {
                        listed_here = false;
                    }
                } else {
                    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                    let biped = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_0db0,
                        crate::forms::biped::model_of(e, crate::word_as(form))
                    )
                    .addr();
                    if biped != 0 {
                        listed_here = engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0048_0d90,
                            crate::forms::fields::tes_biped_model_form_get_playable(
                                e,
                                crate::word_as(biped)
                            )
                        );
                    }
                }
            }
        }
        if entry != 0 && entry_number(e, entry) > 0 && listed_here {
            count += e
                .inline_helper()
                .call(0x004b_ca80, &args![Ptr::<()>::new(entry)])
                .i32();
            if e.inline_helper()
                .call(0x004b_ccb0, &args![Ptr::<()>::new(entry)])
                .bool()
            {
                count += 1;
            }
            if e.inline_helper()
                .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
                .i32()
                < entry_number(e, entry)
            {
                count += 1;
            }
            if entry_number(e, entry) < 0 {
                let list = e.mem.u32(entry);
                let leveled = list != 0 && {
                    let first = list_item(e, list);
                    first != 0
                        && engine_core::typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_8750,
                            crate::extra_data::access::has_leveled_item(e, crate::word_as(first))
                        )
                };
                if !leveled {
                    let changes = e.get(this, InventoryChanges::pListofChanges).addr();
                    list_call_with_item(e, LIST_REMOVE, changes, entry);
                    {
                        let parameters = args![Ptr::<()>::new(entry)];
                        e.inline_helper().call(0x004b_c780, &parameters);
                    };
                    delete_item_change(e, entry);
                    count = first_pass_count;
                    node = e.get(this, InventoryChanges::pListofChanges).addr();
                    advance = false;
                }
            }
        }
        if advance {
            node = list_next(e, node);
        }
    }
}

// Typed from 004c94f0
pub fn stack_by_index(e: &mut Engine, this: Ptr<InventoryChanges>, index: i32) -> u32 {
    with_scope_guard(e, 0x187f, |e| {
        let mut running = 0i32;
        let mut result = 0u32;
        let mut object_list = 0u32;
        if typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline)
            != 0
        {
            let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
            object_list = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_2b00,
                crate::forms::component_members::unique_items(e, crate::word_as(container))
            );
        }
        let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
        let mut node = object_list;
        while node != 0 && list_item(e, node) != 0 && result == 0 {
            let object = list_item(e, node);
            let mut note = 0u32;
            let form = e.mem.u32(object + 4);
            if form_type_of(e, form) == 0x34 {
                note = e.mem.u32(object + 4);
            }
            if object != 0 && note == 0 {
                let form = e.mem.u32(object + 4);
                let entry = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),form,1u32,0u32); inline);
                let count = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_2a90, crate::forms::record_values::tes_container_get_object_count(e, crate::word_as(container), crate::word_as(form)); registers container, form).i32();
                if (object != 0 && entry != 0 && count <= 0)
                    || ((count < 0 && entry != 0)
                        || (entry != 0 && entry_number(e, entry).wrapping_add(count) <= 0))
                    || (entry != 0
                        && e.mem.u32(entry) != 0
                        && {
                            let head = e.mem.u32(entry);
                            list_item(e, head) != 0
                        }
                        && {
                            let head = e.mem.u32(entry);
                            let first = list_item(e, head);
                            engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_8750,
                                crate::extra_data::access::has_leveled_item(
                                    e,
                                    crate::word_as(first)
                                )
                            )
                        })
                {
                    result = 0;
                } else if object != 0
                    && running == index
                    && (entry == 0
                        || e.inline_helper()
                            .call(0x004b_ca80, &args![Ptr::<()>::new(entry)])
                            .i32()
                            == 0)
                {
                    result = new_default_item_change(e);
                    if entry != 0 {
                        if count < 0 {
                            let number = count.wrapping_add(entry_number(e, entry));
                            set_entry_number(e, result, number);
                        } else {
                            let listed = e
                                .inline_helper()
                                .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
                                .i32();
                            let number = count.wrapping_add(entry_number(e, entry)) - listed;
                            set_entry_number(e, result, number);
                        }
                    } else if count < 0 {
                        set_entry_number(e, result, count.wrapping_mul(-1));
                    } else {
                        set_entry_number(e, result, count);
                    }
                    let form = e.mem.u32(object + 4);
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0040_3550,
                        crate::cell_refs::extra_list::set_next(
                            e,
                            crate::word_as(result),
                            crate::word_as(form)
                        )
                    );
                    if entry != 0 {
                        let copy_lists = !(e
                            .inline_helper()
                            .call(0x004b_de40, &args![Ptr::<()>::new(entry)])
                            .u32()
                            == 0
                            && e.inline_helper()
                                .call(0x004b_d7a0, &args![Ptr::<()>::new(entry)])
                                .i32()
                                < 0
                            && e.inline_helper()
                                .call(0x004b_d740, &args![Ptr::<()>::new(entry)])
                                .u32()
                                == e.get(this, InventoryChanges::pRef).addr());
                        if copy_lists && e.mem.u32(entry) != 0 && {
                            let head = e.mem.u32(entry);
                            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                crate::ai::FAMILY,
                                0x005a_e380,
                                crate::ai::vats::vats_get_count(e, crate::word_as(head))
                            ))
                            .u32()
                                != 0
                        } {
                            if e.mem.u32(result) == 0 {
                                let node = new_list_node(e);
                                e.mem.set_u32(result, node);
                            }
                            let mut copy = e.mem.u32(entry);
                            while copy != 0 && list_item(e, copy) != 0 {
                                let head = e.mem.u32(result);
                                crate::forms::unplaced_a_005::prepend(e, head, copy);
                                copy = list_next(e, copy);
                            }
                        }
                    }
                } else if entry == 0 {
                    running += 1;
                } else {
                    let mut non_default = 0i32;
                    if e.mem.u32(entry) != 0 {
                        non_default = e
                            .inline_helper()
                            .call(0x004b_ca80, &args![Ptr::<()>::new(entry)])
                            .i32();
                    }
                    if index < non_default + running {
                        let mut cursor = e.mem.u32(entry);
                        while cursor != 0 && list_item(e, cursor) != 0 && result == 0 {
                            let list = list_item(e, cursor);
                            if !engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_d120, crate::extra_data::packages::is_default_for_container(e, crate::word_as(list), 0u8); words list, 0u32)
                            {
                                if running == index {
                                    let mut held = engine_core::typed_call!(
                                        crate::extra_data::FAMILY,
                                        0x0041_8770,
                                        crate::extra_data::access::count(e, crate::word_as(list))
                                    ) as i16
                                        as i32;
                                    let remaining = entry_number(e, entry).wrapping_add(count);
                                    if held > remaining {
                                        held = remaining;
                                    }
                                    let entry_form = e.mem.u32(entry + 8);
                                    result = new_item_change(e, entry_form, held as u32);
                                    let head = e.mem.u32(result);
                                    list_call_with_item(e, LIST_ADD, head, list);
                                }
                                running += 1;
                            }
                            cursor = list_next(e, cursor);
                        }
                    } else {
                        running += e
                            .inline_helper()
                            .call(0x004b_ca80, &args![Ptr::<()>::new(entry)])
                            .i32();
                        let counts_as_one = entry_counts_as_one(e, entry);
                        if !counts_as_one
                            && e.inline_helper()
                                .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), true])
                                .i32()
                                < count.wrapping_add(entry_number(e, entry))
                            && (!e
                                .inline_helper()
                                .call(0x004b_cb70, &args![Ptr::<()>::new(entry)])
                                .bool()
                                || entry_number(e, entry) <= count)
                        {
                            if running == index {
                                result = new_default_item_change(e);
                                let listed = e
                                    .inline_helper()
                                    .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
                                    .i32();
                                let number = count.wrapping_add(entry_number(e, entry)) - listed;
                                set_entry_number(e, result, number);
                                let form = e.mem.u32(object + 4);
                                engine_core::typed_call!(
                                    crate::cell_refs::FAMILY,
                                    0x0040_3550,
                                    crate::cell_refs::extra_list::set_next(
                                        e,
                                        crate::word_as(result),
                                        crate::word_as(form)
                                    )
                                );
                                if e.inline_helper()
                                    .call(0x004b_de40, &args![Ptr::<()>::new(entry)])
                                    .u32()
                                    != 0
                                    && e.mem.u32(entry) != 0
                                    && {
                                        let head = e.mem.u32(entry);
                                        engine_core::abi::RetVal::into_ret(
                                            engine_core::typed_call!(
                                                crate::ai::FAMILY,
                                                0x005a_e380,
                                                crate::ai::vats::vats_get_count(
                                                    e,
                                                    crate::word_as(head)
                                                )
                                            ),
                                        )
                                        .u32()
                                            != 0
                                    }
                                {
                                    if e.mem.u32(result) == 0 {
                                        let node = new_list_node(e);
                                        e.mem.set_u32(result, node);
                                    }
                                    let mut copy = e.mem.u32(entry);
                                    while copy != 0 && list_item(e, copy) != 0 {
                                        let head = e.mem.u32(result);
                                        crate::forms::unplaced_a_005::prepend(e, head, copy);
                                        copy = list_next(e, copy);
                                    }
                                }
                            } else {
                                running += 1;
                            }
                        }
                    }
                }
            }
            node = list_next(e, node);
        }
        if object_list != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(object_list))
            );
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, crate::word_as(object_list), 1u32)
            );
        }
        if result == 0 {
            let mut node = e.mem.u32(this.addr());
            while node != 0 && list_item(e, node) != 0 && result == 0 {
                let item = list_item(e, node);
                let mut in_container = 0i32;
                if typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline)
                    != 0
                    && item != 0
                {
                    let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
                    let form = e.mem.u32(item + 8);
                    in_container = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_2a90, crate::forms::record_values::tes_container_get_object_count(e, crate::word_as(container), crate::word_as(form)); registers container, form).i32();
                }
                if in_container < 0
                    && e.inline_helper()
                        .call(0x004b_ddd0, &args![Ptr::<()>::new(item), 0])
                        .bool()
                {
                    let head = e.mem.u32(item);
                    let list = list_item(e, head);
                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(list), crate::word_as(in_container.wrapping_mul(-1))); words list, in_container.wrapping_mul(-1));
                }
                if item != 0 && (entry_number(e, item) > 0 || in_container < 0) {
                    let head = e.mem.u32(item);
                    let leveled = head != 0 && list_item(e, head) != 0 && {
                        let first = list_item(e, head);
                        engine_core::typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_8750,
                            crate::extra_data::access::has_leveled_item(e, crate::word_as(first))
                        )
                    };
                    let held_by_container = !leveled
                        && in_container >= 0
                        && {
                            let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
                            container != 0
                                && {
                                    let form = e.mem.u32(item + 8);
                                    let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
                                    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1eb0, crate::forms::record_values::tescontainer_test_offset(e, crate::word_as(container), crate::word_as(form)); registers container, form).bool()
                                }
                        };
                    if !held_by_container {
                        let mut in_lists = 0i32;
                        let mut cursor = e.mem.u32(item);
                        while cursor != 0 && list_item(e, cursor) != 0 {
                            let list = list_item(e, cursor);
                            if !engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_d120, crate::extra_data::packages::is_default_for_container(e, crate::word_as(list), 0u8); words list, 0u32)
                            {
                                let held = engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_8770,
                                    crate::extra_data::access::count(e, crate::word_as(list))
                                ) as i16 as i32;
                                if held > 0 {
                                    in_lists += held;
                                }
                            }
                            cursor = list_next(e, cursor);
                        }
                        let head = e.mem.u32(item);
                        if head != 0
                            && list_item(e, head) != 0
                            && e.inline_helper()
                                .call(0x004b_ca80, &args![Ptr::<()>::new(item)])
                                .i32()
                                + running
                                > index
                        {
                            let mut cursor = e.mem.u32(item);
                            while cursor != 0 && list_item(e, cursor) != 0 && result == 0 {
                                let list = list_item(e, cursor);
                                if running == index {
                                    if !engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_d120, crate::extra_data::packages::is_default_for_container(e, crate::word_as(list), 0u8); words list, 0u32)
                                    {
                                        let held = engine_core::typed_call!(
                                            crate::extra_data::FAMILY,
                                            0x0041_8770,
                                            crate::extra_data::access::count(
                                                e,
                                                crate::word_as(list)
                                            )
                                        ) as i16
                                            as i32;
                                        if held > 0 {
                                            let item_form = e.mem.u32(item + 8);
                                            result = new_item_change(e, item_form, held as u32);
                                            let head = e.mem.u32(result);
                                            list_call_with_item(e, LIST_ADD, head, list);
                                        }
                                    }
                                } else if !engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_d120, crate::extra_data::packages::is_default_for_container(e, crate::word_as(list), 0u8); words list, 0u32)
                                    && engine_core::typed_call!(
                                        crate::extra_data::FAMILY,
                                        0x0041_8770,
                                        crate::extra_data::access::count(e, crate::word_as(list))
                                    ) as i16
                                        > 0
                                {
                                    running += 1;
                                }
                                cursor = list_next(e, cursor);
                            }
                        } else if entry_number(e, item) == in_lists {
                            running += e
                                .inline_helper()
                                .call(0x004b_ca80, &args![Ptr::<()>::new(item)])
                                .i32();
                        } else {
                            if entry_number(e, item) > in_lists {
                                let non_default = e
                                    .inline_helper()
                                    .call(0x004b_ca80, &args![Ptr::<()>::new(item)])
                                    .i32();
                                if non_default > 0 {
                                    running += non_default;
                                }
                            }
                            if running == index
                                && result == 0
                                && entry_number(e, item) - in_lists > 0
                            {
                                let item_form = e.mem.u32(item + 8);
                                result = new_item_change(e, item_form, 0);
                                let number = entry_number(e, item) - in_lists;
                                set_entry_number(e, result, number);
                                if e.mem.u32(item) != 0 {
                                    let mut cursor = e.mem.u32(item);
                                    while cursor != 0 && list_item(e, cursor) != 0 {
                                        let list = list_item(e, cursor);
                                        if !engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8ab0, crate::extra_data::access::worn(e, crate::word_as(list), false); words list, 0u32)
                                            && engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_d120, crate::extra_data::packages::is_default_for_container(e, crate::word_as(list), 1u8); words list, 1u32)
                                        {
                                            let head = e.mem.u32(result);
                                            list_call_with_item(e, LIST_ADD_TAIL, head, list);
                                        }
                                        cursor = list_next(e, cursor);
                                    }
                                }
                            } else {
                                running += 1;
                            }
                        }
                    }
                }
                node = list_next(e, node);
            }
        }
        result
    })
}

// Typed from 004ca330
pub fn inventory_changes_get_next_oei_fast_inventory_item(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    iterator: u32,
) -> u32 {
    with_scope_guard(e, 0x19c9, |e| {
        e.mem.set_u32(iterator + 0xc, 0);
        if e.mem.u32(iterator + 0x18) == 0 {
            loop {
                let node = e.mem.u32(iterator + 4);
                if node == 0 || list_item(e, node) == 0 || e.mem.u32(iterator + 0xc) != 0 {
                    break;
                }
                let object = list_item(e, node);
                let mut advance = true;
                let mut note = 0u32;
                let form = e.mem.u32(object + 4);
                if form_type_of(e, form) == 0x34 {
                    note = e.mem.u32(object + 4);
                }
                if object != 0 && note == 0 {
                    let form = e.mem.u32(object + 4);
                    let entry = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),form,1u32,0u32); inline);
                    let container = e.mem.u32(iterator + 0x10);
                    let count = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_2a90, crate::forms::record_values::tes_container_get_object_count(e, crate::word_as(container), crate::word_as(form)); registers container, form).i32();
                    if (object != 0 && entry != 0 && count <= 0)
                        || ((count < 0 && entry != 0)
                            || (entry != 0 && entry_number(e, entry).wrapping_add(count) <= 0))
                        || (entry != 0
                            && e.mem.u32(entry) != 0
                            && {
                                let head = e.mem.u32(entry);
                                list_item(e, head) != 0
                            }
                            && {
                                let head = e.mem.u32(entry);
                                let first = list_item(e, head);
                                engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_8750,
                                    crate::extra_data::access::has_leveled_item(
                                        e,
                                        crate::word_as(first)
                                    )
                                )
                            })
                    {
                        e.mem.set_u32(iterator + 0xc, 0);
                    } else if object != 0
                        && (entry == 0
                            || e.inline_helper()
                                .call(0x004b_ca80, &args![Ptr::<()>::new(entry)])
                                .i32()
                                == 0)
                    {
                        let created = new_default_item_change(e);
                        e.mem.set_u32(iterator + 0xc, created);
                        fill_item_from_entry(e, this, created, entry, count, object);
                    } else if entry != 0 {
                        if e.mem.u32(entry) != 0 {
                            e.inline_helper()
                                .call(0x004b_ca80, &args![Ptr::<()>::new(entry)])
                                .i32();
                        }
                        if e.mem.u32(iterator + 0x1c) == 0 {
                            let head = e.mem.u32(entry);
                            e.mem.set_u32(iterator + 0x1c, head);
                        }
                        loop {
                            let cursor = e.mem.u32(iterator + 0x1c);
                            if cursor == 0
                                || list_item(e, cursor) == 0
                                || e.mem.u32(iterator + 0xc) != 0
                            {
                                break;
                            }
                            let list = list_item(e, cursor);
                            if !engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_d120, crate::extra_data::packages::is_default_for_container(e, crate::word_as(list), 0u8); words list, 0u32)
                            {
                                let mut held = engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_8770,
                                    crate::extra_data::access::count(e, crate::word_as(list))
                                ) as i16 as i32;
                                let remaining = entry_number(e, entry).wrapping_add(count);
                                if remaining < held {
                                    held = remaining;
                                }
                                let entry_form = e.mem.u32(entry + 8);
                                let created = new_item_change(e, entry_form, held as u32);
                                e.mem.set_u32(iterator + 0xc, created);
                                let head = e.mem.u32(created);
                                list_call_with_item(e, LIST_ADD, head, list);
                            }
                            let next = list_next(e, cursor);
                            e.mem.set_u32(iterator + 0x1c, next);
                        }
                        let cursor = e.mem.u32(iterator + 0x1c);
                        advance = cursor == 0 || list_item(e, cursor) == 0;
                    } else {
                        e.inline_helper()
                            .call(0x004b_ca80, &args![Ptr::<()>::new(entry)])
                            .i32();
                        let counts_as_one = entry_counts_as_one(e, entry);
                        if !counts_as_one
                            && e.inline_helper()
                                .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), true])
                                .i32()
                                < count.wrapping_add(entry_number(e, entry))
                            && (!e
                                .inline_helper()
                                .call(0x004b_cb70, &args![Ptr::<()>::new(entry)])
                                .bool()
                                || entry_number(e, entry) <= count)
                        {
                            let created = new_default_item_change(e);
                            e.mem.set_u32(iterator + 0xc, created);
                            let listed = e
                                .inline_helper()
                                .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
                                .i32();
                            let number = count.wrapping_add(entry_number(e, entry)) - listed;
                            set_entry_number(e, created, number);
                            let form = e.mem.u32(object + 4);
                            engine_core::typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0040_3550,
                                crate::cell_refs::extra_list::set_next(
                                    e,
                                    crate::word_as(created),
                                    crate::word_as(form)
                                )
                            );
                            if e.inline_helper()
                                .call(0x004b_de40, &args![Ptr::<()>::new(entry)])
                                .u32()
                                != 0
                                && e.mem.u32(entry) != 0
                                && {
                                    let head = e.mem.u32(entry);
                                    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                        crate::ai::FAMILY,
                                        0x005a_e380,
                                        crate::ai::vats::vats_get_count(e, crate::word_as(head))
                                    ))
                                    .u32()
                                        != 0
                                }
                            {
                                if e.mem.u32(created) == 0 {
                                    let node = new_list_node(e);
                                    e.mem.set_u32(created, node);
                                }
                                let mut copy = e.mem.u32(entry);
                                while copy != 0 && list_item(e, copy) != 0 {
                                    let head = e.mem.u32(created);
                                    crate::forms::unplaced_a_005::prepend(e, head, copy);
                                    copy = list_next(e, copy);
                                }
                            }
                        }
                    }
                }
                if advance {
                    let node = e.mem.u32(iterator + 4);
                    let next = list_next(e, node);
                    e.mem.set_u32(iterator + 4, next);
                }
            }
            if e.mem.u32(iterator + 0xc) == 0 {
                e.mem.set_u32(iterator + 0x18, 1);
                let changes = e.get(this, InventoryChanges::pListofChanges).addr();
                e.mem.set_u32(iterator + 0x14, changes);
            }
        }
        if e.mem.u32(iterator + 0x18) == 1 && e.mem.u32(iterator + 0xc) == 0 {
            loop {
                let node = e.mem.u32(iterator + 0x14);
                if node == 0 || list_item(e, node) == 0 || e.mem.u32(iterator + 0xc) != 0 {
                    break;
                }
                let mut advance = true;
                let item = list_item(e, node);
                let mut in_container = 0i32;
                if typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline)
                    != 0
                    && item != 0
                {
                    let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
                    let form = e.mem.u32(item + 8);
                    in_container = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_2a90, crate::forms::record_values::tes_container_get_object_count(e, crate::word_as(container), crate::word_as(form)); registers container, form).i32();
                }
                if in_container < 0
                    && e.inline_helper()
                        .call(0x004b_ddd0, &args![Ptr::<()>::new(item), 0])
                        .bool()
                {
                    let head = e.mem.u32(item);
                    let list = list_item(e, head);
                    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(list), crate::word_as(in_container.wrapping_mul(-1))); words list, in_container.wrapping_mul(-1));
                }
                if item != 0 && (entry_number(e, item) > 0 || in_container < 0) {
                    let head = e.mem.u32(item);
                    let leveled = head != 0 && list_item(e, head) != 0 && {
                        let first = list_item(e, head);
                        engine_core::typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_8750,
                            crate::extra_data::access::has_leveled_item(e, crate::word_as(first))
                        )
                    };
                    let held_by_container = !leveled
                        && in_container >= 0
                        && {
                            let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
                            container != 0
                                && {
                                    let form = e.mem.u32(item + 8);
                                    let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
                                    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1eb0, crate::forms::record_values::tescontainer_test_offset(e, crate::word_as(container), crate::word_as(form)); registers container, form).bool()
                                }
                        };
                    if !held_by_container {
                        let mut in_lists = 0i32;
                        if e.mem.u32(iterator + 0x20) == 0 {
                            let head = e.mem.u32(item);
                            e.mem.set_u32(iterator + 0x20, head);
                        }
                        loop {
                            let cursor = e.mem.u32(iterator + 0x20);
                            if cursor == 0 || list_item(e, cursor) == 0 {
                                break;
                            }
                            let list = list_item(e, cursor);
                            if !engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_d120, crate::extra_data::packages::is_default_for_container(e, crate::word_as(list), 0u8); words list, 0u32)
                            {
                                let held = engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_8770,
                                    crate::extra_data::access::count(e, crate::word_as(list))
                                ) as i16 as i32;
                                if held > 0 {
                                    in_lists += held;
                                }
                            }
                            let next = list_next(e, cursor);
                            e.mem.set_u32(iterator + 0x20, next);
                        }
                        e.mem.set_u32(iterator + 0x20, 0);
                        let head = e.mem.u32(item);
                        if head != 0 && list_item(e, head) != 0 {
                            e.inline_helper()
                                .call(0x004b_ca80, &args![Ptr::<()>::new(item)])
                                .i32();
                            if e.mem.u32(iterator + 0x24) == 0 {
                                let head = e.mem.u32(item);
                                e.mem.set_u32(iterator + 0x24, head);
                            }
                            loop {
                                let cursor = e.mem.u32(iterator + 0x24);
                                if cursor == 0
                                    || list_item(e, cursor) == 0
                                    || e.mem.u32(iterator + 0xc) != 0
                                {
                                    break;
                                }
                                let list = list_item(e, cursor);
                                if !engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_d120, crate::extra_data::packages::is_default_for_container(e, crate::word_as(list), 0u8); words list, 0u32)
                                {
                                    let held = engine_core::typed_call!(
                                        crate::extra_data::FAMILY,
                                        0x0041_8770,
                                        crate::extra_data::access::count(e, crate::word_as(list))
                                    ) as i16 as i32;
                                    if held > 0 {
                                        let item_form = e.mem.u32(item + 8);
                                        let created = new_item_change(e, item_form, held as u32);
                                        e.mem.set_u32(iterator + 0xc, created);
                                        let head = e.mem.u32(created);
                                        list_call_with_item(e, LIST_ADD, head, list);
                                    }
                                }
                                let next = list_next(e, cursor);
                                e.mem.set_u32(iterator + 0x24, next);
                            }
                            let cursor = e.mem.u32(iterator + 0x24);
                            advance = cursor == 0 || list_item(e, cursor) == 0;
                        } else if entry_number(e, item) == in_lists {
                            e.inline_helper()
                                .call(0x004b_ca80, &args![Ptr::<()>::new(item)])
                                .i32();
                        }
                        if e.mem.u32(iterator + 0xc) == 0 {
                            if entry_number(e, item) > in_lists {
                                e.inline_helper()
                                    .call(0x004b_ca80, &args![Ptr::<()>::new(item)])
                                    .i32();
                            }
                            if e.mem.u32(iterator + 0xc) == 0
                                && entry_number(e, item) - in_lists > 0
                            {
                                let item_form = e.mem.u32(item + 8);
                                let created = new_item_change(e, item_form, 0);
                                e.mem.set_u32(iterator + 0xc, created);
                                let number = entry_number(e, item) - in_lists;
                                set_entry_number(e, created, number);
                                if e.mem.u32(item) != 0 {
                                    let mut cursor = e.mem.u32(item);
                                    while cursor != 0 && list_item(e, cursor) != 0 {
                                        let list = list_item(e, cursor);
                                        if !engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8ab0, crate::extra_data::access::worn(e, crate::word_as(list), false); words list, 0u32)
                                            && engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_d120, crate::extra_data::packages::is_default_for_container(e, crate::word_as(list), 1u8); words list, 1u32)
                                        {
                                            let head = e.mem.u32(created);
                                            list_call_with_item(e, LIST_ADD_TAIL, head, list);
                                        }
                                        cursor = list_next(e, cursor);
                                    }
                                }
                            }
                        }
                    }
                }
                if advance {
                    let node = e.mem.u32(iterator + 0x14);
                    let next = list_next(e, node);
                    e.mem.set_u32(iterator + 0x14, next);
                }
            }
        }

        if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
            if let Some(item) = e.site(0x004c_afa3, &[iterator]) {
                return item;
            }
        }
        e.mem.u32(iterator + 0xc)
    })
}

// Typed from 004cbbc0
pub fn trim_loaded_stacks(e: &mut Engine, this: Ptr<InventoryChanges>) {
    let player = e.global::<u32>(PLAYER_GLOBAL);
    let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
    );

    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let object = list_item(e, node);
        let form = e.mem.u32(object + 4);
        let object = list_item(e, node);
        let object_form = e.mem.u32(object + 4);
        let leveled_item = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(object_form),
                0u32,
                crate::word_as(TYPE_TES_BOUND_OBJECT),
                crate::word_as(TYPE_TES_LEV_ITEM),
                0u32
            )
        );
        let biped = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_0db0,
            crate::forms::biped::model_of(e, crate::word_as(form))
        )
        .addr();
        if form != 0
            && leveled_item == 0
            && (biped == 0
                || engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_0d90,
                    crate::forms::fields::tes_biped_model_form_get_playable(
                        e,
                        crate::word_as(biped)
                    )
                ))
        {
            let entry = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),form,1u32,0u32); inline);
            if entry != 0 {
                fix_default_health(e, entry);
            }
            if entry != 0
                && engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_1f10,
                    crate::forms::methods::tes_container_is_gold(e, crate::word_as(form))
                )
                && e.get(this, InventoryChanges::pRef).addr() == player
                && e.mem.u32(entry) != 0
            {
                delete_all_lists_of(e, entry);
            }
            if entry != 0
                && e.inline_helper()
                    .call(0x004b_de40, &args![Ptr::<()>::new(entry)])
                    .u32()
                    != 0
            {
                rerun_duplicate_scripts(e, entry);
            }
            let form_script = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0048_26d0,
                crate::cell_refs::script::form_script(e, crate::word_as(form))
            );
            if entry == 0 && form_script != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004d_1960,
                    crate::forms::inventory_stacks::collect_scripted_stacks(
                        e,
                        crate::word_as(this)
                    )
                );
            } else if entry != 0 && entry_number(e, entry) >= 0 && form_script != 0 {
                run_form_scripts(e, this, entry, form_script, true);
            }
            if entry != 0 && form_type_of(e, form) == 0x29 {
                let mut worn_list = 0u32;
                if e.get(this, InventoryChanges::pRef).addr() == player {
                    let mut cursor = e.mem.u32(entry);
                    while cursor != 0 && list_item(e, cursor) != 0 {
                        worn_list = list_item(e, cursor);
                        cursor = list_next(e, cursor);
                        engine_core::typed_call!(
                            crate::extra_data::FAMILY,
                            0x0041_aed0,
                            crate::extra_data::setters::remove_ownership(
                                e,
                                crate::word_as(worn_list)
                            )
                        );
                    }
                }
                let worn = e
                    .inline_helper()
                    .call(0x004b_ddd0, &args![Ptr::<()>::new(entry), 0])
                    .bool();
                let leveled = worn
                    && e.inline_helper()
                        .call(0x004b_cb70, &args![Ptr::<()>::new(entry)])
                        .bool();
                if worn && !leveled {
                    if entry_number(e, entry) > 0 {
                        let object = list_item(e, node);
                        let count = e.mem.u32(object) as i32;
                        if entry_number(e, entry) >= count {
                            set_entry_number(e, entry, 0);
                        }
                    }
                } else if worn && leveled {
                    if entry_number(e, entry) < 0 {
                        {
                            let parameters = args![Ptr::<()>::new(entry), 0, 0, 1];
                            e.inline_helper().call(0x004b_e3d0, &parameters);
                        };
                    }
                    let other_lists = e
                        .inline_helper()
                        .call(0x004b_ca80, &args![Ptr::<()>::new(entry)])
                        .i32();
                    if other_lists > 1 {
                        let mut cursor = e.mem.u32(entry);
                        while cursor != 0 && list_item(e, cursor) != 0 {
                            let list = list_item(e, cursor);
                            cursor = list_next(e, cursor);
                            if list != 0
                                && engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8ab0, crate::extra_data::access::worn(e, crate::word_as(list), false); words list, 0u32)
                                && worn_list == 0
                            {
                                worn_list = list;
                            } else if worn_list != 0 {
                                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_fae0, crate::cell_refs::extra_list::remove_all(e, crate::word_as(worn_list), true); words worn_list, 1u32);
                                engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_2380,
                                    crate::extra_data::copy::duplicate_for_container(
                                        e,
                                        crate::word_as(worn_list),
                                        crate::word_as(list)
                                    )
                                );
                                engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_aa20, crate::extra_data::setters::set_worn(e, crate::word_as(worn_list), true, false); words worn_list, 1u32, 0u32);
                                let head = e.mem.u32(entry);
                                engine_core::typed_call!(
                                    crate::scene::FAMILY,
                                    0x0047_0470,
                                    crate::scene::containers::list_clear(e, crate::word_as(head))
                                );
                                let head = e.mem.u32(entry);
                                list_call_with_item(e, LIST_ADD, head, worn_list);
                            }
                        }
                    }
                    let listed = e
                        .inline_helper()
                        .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
                        .i32();
                    if entry_number(e, entry) < listed {
                        set_entry_number(e, entry, listed);
                    }
                }
            }
            let object = list_item(e, node);
            let mut count = e.mem.u32(object) as i32;
            if count < 0 {
                count = count.wrapping_mul(-1);
            }
            let total = if entry == 0 {
                count
            } else {
                entry_number(e, entry).wrapping_add(count)
            };
            if total > 0 && entry != 0 && e.mem.u32(entry) != 0 && {
                let head = e.mem.u32(entry);
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x005a_e380,
                    crate::ai::vats::vats_get_count(e, crate::word_as(head))
                ))
                .u32()
                    != 0
            } {
                trim_extra_lists(e, entry, total as u32);
            }
        }
        node = list_next(e, node);
    }

    let mut node = e.get(this, InventoryChanges::pListofChanges).addr();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let entry = list_item(e, node);
        let mut in_container = 0i32;
        if typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline)
            != 0
            && entry != 0
        {
            let form = e.mem.u32(entry + 8);
            let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
            in_container = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_2a90, crate::forms::record_values::tes_container_get_object_count(e, crate::word_as(container), crate::word_as(form)); registers container, form).i32();
        }
        let total = entry_number(e, entry).wrapping_add(in_container);
        if entry != 0 {
            fix_default_health(e, entry);
        }
        let listed = e
            .inline_helper()
            .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
            .i32();
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        if entry != 0
            && e.inline_helper()
                .call(0x004b_de40, &args![Ptr::<()>::new(entry)])
                .u32()
                != 0
        {
            rerun_duplicate_scripts(e, entry);
        }
        if entry != 0 && entry_number(e, entry) >= 0 {
            let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            let form_script = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0048_26d0,
                crate::cell_refs::script::form_script(e, crate::word_as(entry_form))
            );
            if form_script != 0 {
                run_form_scripts(e, this, entry, form_script, false);
            }
        }
        if entry != 0 && form_type_of(e, form) == 0x29 {
            let mut kept_container_count = 0i32;
            if typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline)
                != 0
                && entry != 0
            {
                let entry_form = e.mem.u32(entry + 8);
                let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
                kept_container_count = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_2a90, crate::forms::record_values::tes_container_get_object_count(e, crate::word_as(container), crate::word_as(entry_form)); registers container, entry_form).i32();
            }
            if e.get(this, InventoryChanges::pRef).addr() == player {
                remove_ownership_from_lists(e, entry);
            }
            if e.inline_helper()
                .call(0x004b_ddd0, &args![Ptr::<()>::new(entry), 0])
                .bool()
            {
                let mut in_lists = 0i32;
                let mut cursor = e.mem.u32(entry);
                while cursor != 0 && list_item(e, cursor) != 0 {
                    let list = list_item(e, cursor);
                    in_lists += engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8770,
                        crate::extra_data::access::count(e, crate::word_as(list))
                    ) as i16 as i32;
                    cursor = list_next(e, cursor);
                }
                let number = entry_number(e, entry).wrapping_add(kept_container_count);
                if number < in_lists {
                    set_entry_number(e, entry, in_lists - number);
                } else if number > in_lists {
                    let mut cursor = e.mem.u32(entry);
                    while cursor != 0 && list_item(e, cursor) != 0 {
                        let list = list_item(e, cursor);
                        cursor = list_next(e, cursor);
                        if list != 0
                            && engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8ab0, crate::extra_data::access::worn(e, crate::word_as(list), false); words list, 0u32)
                        {
                            let number = entry_number(e, entry);
                            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9ad0, crate::extra_data::access::set_count(e, crate::word_as(list), crate::word_as(crate::word_as::<u16>(number) as u32)); words list, crate::word_as::<u16>(number) as u32);
                        }
                    }
                }
            }
        }
        if entry != 0 && e.mem.u32(entry) != 0 {
            let mut cursor = e.mem.u32(entry);
            while cursor != 0 && list_item(e, cursor) != 0 {
                let list = list_item(e, cursor);
                if list != 0
                    && engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8800,
                        crate::extra_data::access::script(e, crate::word_as(list))
                    ) != 0
                {
                    engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_af10,
                        crate::extra_data::setters::remove_count(e, crate::word_as(list))
                    );
                }
                cursor = list_next(e, cursor);
            }
        }
        if entry != 0
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_1f10,
                crate::forms::methods::tes_container_is_gold(e, crate::word_as(form))
            )
            && e.get(this, InventoryChanges::pRef).addr() == player
            && e.mem.u32(entry) != 0
        {
            delete_all_lists_of(e, entry);
        }
        if entry != 0 && total < listed && e.mem.u32(entry) != 0 {
            let mut in_lists = 0i32;
            let mut cursor = e.mem.u32(entry);
            while cursor != 0 && list_item(e, cursor) != 0 {
                let list = list_item(e, cursor);
                in_lists += engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8770,
                    crate::extra_data::access::count(e, crate::word_as(list))
                ) as i16 as i32;
                cursor = list_next(e, cursor);
            }
            set_entry_number(e, entry, in_lists);
        }
        if entry != 0 && total > 0 {
            let head = e.mem.u32(entry);
            let list = head;
            if list != 0 && list_item(e, list) != 0 {
                trim_extra_lists(e, entry, total as u32);
            }
        }
        node = list_next(e, node);
    }
}

// Typed from 004d26d0
pub fn copy_container_objects(
    e: &mut Engine,
    this: Ptr<InventoryChanges>,
    target: Ptr<InventoryChanges>,
    owner: u32,
    skip_excluded: u8,
) {
    with_scope_guard(e, 0x26b7, |e| {
        let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
        let mut node = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
        );
        while node != 0 && list_item(e, node) != 0 {
            let object = list_item(e, node);
            let object_form = e.mem.u32(object + 4);
            let leveled = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(object_form),
                    0u32,
                    crate::word_as(TYPE_TES_BOUND_OBJECT),
                    crate::word_as(TYPE_TES_LEV_ITEM),
                    0u32
                )
            );
            let item = new_empty_item_change(e);
            let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
            let count = e
                .call(CONTAINER_COUNT, &args![container, object_form])
                .i32();
            ensure_extra_list(e, item);
            if object == 0 || leveled != 0 {
                delete_item_change(e, item);
            } else {
                let entry = typed_call!(crate::dispatch::FAMILY,0x004b_fba0,crate::dispatch::refs::entry_for(e,this.cast(),object_form,1u32,0u32); inline);
                if entry != 0 {
                    {
                        let parameters = args![Ptr::<()>::new(entry)];
                        e.inline_helper().call(0x004b_cbd0, &parameters);
                    };
                }
                let mut proceed = true;
                if entry != 0 {
                    let keep = (e
                        .inline_helper()
                        .call(0x004b_cb70, &args![Ptr::<()>::new(entry)])
                        .bool()
                        && e.inline_helper()
                            .call(0x004b_cc30, &args![Ptr::<()>::new(entry)])
                            .i32()
                            >= 1)
                        || entry_number(e, entry).wrapping_add(count) != 0;
                    if keep {
                        let entry_form =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                        let excluded = e.vcall(entry_form, FORM_EXCLUDED_SLOT, &args![]).bool();
                        if (excluded && skip_excluded != 0)
                            || e.inline_helper()
                                .call(0x004b_ddd0, &args![Ptr::<()>::new(entry), 0])
                                .bool()
                        {
                            proceed = false;
                        }
                    } else {
                        proceed = false;
                    }
                    if !proceed {
                        delete_item_change(e, item);
                    }
                }
                if proceed {
                    let has_extras = entry != 0
                        && e.inline_helper()
                            .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
                            .i32()
                            != 0;
                    if !has_extras {
                        let magnitude = count.wrapping_abs();
                        if entry != 0 {
                            let held = e
                                .inline_helper()
                                .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
                                .i32();
                            let number = magnitude
                                .wrapping_add(entry_number(e, entry))
                                .wrapping_sub(held);
                            set_entry_number(e, item, number);
                        } else {
                            set_entry_number(e, item, magnitude);
                        }
                        engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0040_3550,
                            crate::cell_refs::extra_list::set_next(
                                e,
                                crate::word_as(item),
                                crate::word_as(object_form)
                            )
                        );
                        if entry != 0
                            && e.inline_helper()
                                .call(0x004b_de40, &args![Ptr::<()>::new(entry)])
                                .u32()
                                != 0
                        {
                            let mut cursor =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
                            while cursor != 0 && list_item(e, cursor) != 0 {
                                let extra = list_item(e, cursor);
                                engine_core::typed_call!(
                                    crate::extra_data::FAMILY,
                                    0x0041_8550,
                                    crate::extra_data::access::set_original_reference(
                                        e,
                                        crate::word_as(extra),
                                        crate::word_as(owner)
                                    )
                                );
                                let head = e.mem.u32(item);
                                list_call_with_item(e, LIST_ADD_TAIL, head, extra);
                                cursor = list_next(e, cursor);
                            }
                            typed_call!(crate::forms::FAMILY, 0x004c_3380, crate::forms::actor_inventory::merge_changes(e, target, item, 1); inline);
                        } else if !e
                            .inline_helper()
                            .call(0x004b_ddd0, &args![Ptr::<()>::new(item), 0])
                            .bool()
                        {
                            let number =
                                typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
                            add_counted_list(e, item, owner, number);
                            typed_call!(crate::forms::FAMILY, 0x004c_3380, crate::forms::actor_inventory::merge_changes(e, target, item, 1); inline);
                        } else {
                            delete_item_change(e, item);
                        }
                    } else {
                        if e.mem.u32(entry) != 0 {
                            e.inline_helper()
                                .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
                                .i32();
                        }
                        let mut cursor = e.mem.u32(entry);

                        while cursor != 0 && list_item(e, cursor) != 0 && item == 0 {
                            let extra = list_item(e, cursor);
                            let entry_form = e.mem.u32(entry + 8);
                            engine_core::typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0040_3550,
                                crate::cell_refs::extra_list::set_next(
                                    e,
                                    crate::word_as(item),
                                    crate::word_as(entry_form)
                                )
                            );
                            let held = engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_8770,
                                crate::extra_data::access::count(e, crate::word_as(extra))
                            ) as i16 as i32;
                            engine_core::typed_call!(
                                crate::ai::FAMILY,
                                0x006e_cd40,
                                crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                                    e,
                                    crate::word_as(item),
                                    crate::word_as(held)
                                )
                            );
                            ensure_extra_list(e, item);
                            engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_8550,
                                crate::extra_data::access::set_original_reference(
                                    e,
                                    crate::word_as(extra),
                                    crate::word_as(owner)
                                )
                            );
                            let head = e.mem.u32(item);
                            list_call_with_item(e, LIST_ADD, head, extra);
                            if !e
                                .inline_helper()
                                .call(0x004b_ddd0, &args![Ptr::<()>::new(item), 0])
                                .bool()
                            {
                                typed_call!(crate::forms::FAMILY, 0x004c_3380, crate::forms::actor_inventory::merge_changes(e, target, item, 1); inline);
                            }
                            cursor = list_next(e, cursor);
                        }
                        let held = e
                            .inline_helper()
                            .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
                            .i32();
                        let wanted = count.wrapping_add(entry_number(e, entry));
                        if held < wanted {
                            ensure_extra_list(e, item);
                            if entry != 0 {
                                let held = e
                                    .inline_helper()
                                    .call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false])
                                    .i32();
                                let number = count
                                    .wrapping_add(entry_number(e, entry))
                                    .wrapping_sub(held);
                                set_entry_number(e, item, number);
                            } else {
                                set_entry_number(e, item, count);
                            }
                            engine_core::typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0040_3550,
                                crate::cell_refs::extra_list::set_next(
                                    e,
                                    crate::word_as(item),
                                    crate::word_as(object_form)
                                )
                            );
                            if !e
                                .inline_helper()
                                .call(0x004b_ddd0, &args![Ptr::<()>::new(item), 0])
                                .bool()
                            {
                                let number = typed_call!(
                                    leaf::FAMILY,
                                    0x0072_6070,
                                    leaf::word_at_4(e, item)
                                );
                                add_counted_list(e, item, owner, number);
                                typed_call!(crate::forms::FAMILY, 0x004c_3380, crate::forms::actor_inventory::merge_changes(e, target, item, 1); inline);
                            } else {
                                delete_item_change(e, item);
                            }
                        }
                    }
                }
            }
            node = list_next(e, node);
        }
        let mut node = e.mem.u32(this.addr());
        while node != 0 && list_item(e, node) != 0 {
            let item = new_empty_item_change(e);
            ensure_extra_list(e, item);
            let entry = list_item(e, node);
            if entry == 0
                || typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
                    .into_ret()
                    .i32()
                    < 1
            {
                delete_item_change(e, item);
            } else {
                let container = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
                let entry_form = e.mem.u32(entry + 8);
                let container_again = typed_call!(crate::dispatch::FAMILY,0x004b_ffb0,crate::dispatch::refs::container_of(e,this.cast()); inline);
                if container != 0
                    && engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1eb0, crate::forms::record_values::tescontainer_test_offset(e, crate::word_as(container_again), crate::word_as(entry_form)); registers container_again, entry_form)
                        .bool()
                {
                    delete_item_change(e, item);
                } else if e.inline_helper().call(0x004b_c8f0, &args![Ptr::<()>::new(entry), false]).i32() == 0
                    && e.inline_helper().call(0x004b_de40, &args![Ptr::<()>::new(entry)]).u32() == 0
                {
                    let mut found = 0u32;
                    if e.mem.u32(entry) != 0 {
                        let mut cursor = e.mem.u32(entry);
                        let mut sum = 0i32;
                        while cursor != 0 && list_item(e, cursor) != 0 && found == 0 {
                            found = list_item(e, cursor);
                            sum = sum.wrapping_add(engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_8770,
                                crate::extra_data::access::count(e, crate::word_as(found))
                            ) as i16 as i32);
                            if engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_d120, crate::extra_data::packages::is_default_for_container(e, crate::word_as(found), 0u8); words found, 0u32)
                            {
                                found = 0;
                            }
                            cursor = list_next(e, cursor);
                        }
                        if found != 0 {
                            ensure_extra_list(e, item);
                            engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_8550,
                                crate::extra_data::access::set_original_reference(
                                    e,
                                    crate::word_as(found),
                                    crate::word_as(owner)
                                )
                            );
                            let head = e.mem.u32(item);
                            list_call_with_item(e, LIST_ADD, head, found);
                            let number =
                                typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
                                    .into_ret()
                                    .i32();
                            if !e.inline_helper().call(0x004b_ddd0, &args![Ptr::<()>::new(item), 0]).bool() && sum < number
                            {
                                add_counted_list(e, item, owner, number.wrapping_sub(sum) as u32);
                            }
                        } else {
                            let number =
                                typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry));
                            add_counted_list(e, item, owner, number);
                        }
                        engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0040_3550,
                            crate::cell_refs::extra_list::set_next(
                                e,
                                crate::word_as(item),
                                crate::word_as(entry_form)
                            )
                        );
                        let number =
                            typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry));
                        engine_core::typed_call!(
                            crate::ai::FAMILY,
                            0x006e_cd40,
                            crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                                e,
                                crate::word_as(item),
                                crate::word_as(number)
                            )
                        );
                        if !e.inline_helper().call(0x004b_ddd0, &args![Ptr::<()>::new(item), 0]).bool() {
                            let number =
                                typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry));
                            engine_core::typed_call!(
                                crate::ai::FAMILY,
                                0x006e_cd40,
                                crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                                    e,
                                    crate::word_as(item),
                                    crate::word_as(number)
                                )
                            );
                            typed_call!(crate::forms::FAMILY, 0x004c_3380, crate::forms::actor_inventory::merge_changes(e, target, item, 1); inline);
                        } else {
                            drop_worn_item(e, item);
                        }
                    } else {
                        let form =
                            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
                        engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0040_3550,
                            crate::cell_refs::extra_list::set_next(
                                e,
                                crate::word_as(item),
                                crate::word_as(form)
                            )
                        );
                        let number =
                            typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry));
                        engine_core::typed_call!(
                            crate::ai::FAMILY,
                            0x006e_cd40,
                            crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                                e,
                                crate::word_as(item),
                                crate::word_as(number)
                            )
                        );
                        let number =
                            typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
                        add_counted_list(e, item, owner, number);
                        typed_call!(crate::forms::FAMILY, 0x004c_3380, crate::forms::actor_inventory::merge_changes(e, target, item, 1); inline);
                    }
                } else {
                    let mut moved = 0i32;
                    let mut has_type_0x2f = false;
                    let mut cursor = e.mem.u32(entry);
                    while cursor != 0 && list_item(e, cursor) != 0 {
                        let extra = list_item(e, cursor);
                        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0041_0220, crate::dispatch::extra::get_extra_data(e, crate::word_as(extra), crate::word_as(EXTRA_TYPE_0X2F)); words extra, EXTRA_TYPE_0X2F).addr()
                            != 0
                        {
                            has_type_0x2f = true;
                        }
                        cursor = list_next(e, cursor);
                    }
                    cursor = e.mem.u32(entry);
                    if !(has_type_0x2f && e.inline_helper().call(0x004b_e1a0, &args![Ptr::<()>::new(entry)]).u32() == 4)
                    {
                        while cursor != 0 && list_item(e, cursor) != 0 {
                            let extra = list_item(e, cursor);
                            engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_8550,
                                crate::extra_data::access::set_original_reference(
                                    e,
                                    crate::word_as(extra),
                                    crate::word_as(owner)
                                )
                            );
                            let head = e.mem.u32(item);
                            list_call_with_item(e, LIST_ADD, head, extra);
                            cursor = list_next(e, cursor);
                            moved = moved.wrapping_add(engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_8770,
                                crate::extra_data::access::count(e, crate::word_as(extra))
                            ) as i16 as i32);
                        }
                    } else {
                        if e.inline_helper().call(0x004b_e1a0, &args![Ptr::<()>::new(entry)]).u32() == 4
                            && e.inline_helper().call(0x004b_de40, &args![Ptr::<()>::new(entry)]).u32() != 0
                        {
                            engine_core::typed_call!(
                                crate::ai::FAMILY,
                                0x006e_cd40,
                                crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                                    e,
                                    crate::word_as(entry),
                                    1u32
                                )
                            );
                        }
                        while cursor != 0 && list_item(e, cursor) != 0 {
                            let extra = list_item(e, cursor);
                            engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_af10,
                                crate::extra_data::setters::remove_count(e, crate::word_as(extra))
                            );
                            engine_core::typed_call!(
                                crate::extra_data::FAMILY,
                                0x0041_8550,
                                crate::extra_data::access::set_original_reference(
                                    e,
                                    crate::word_as(extra),
                                    crate::word_as(owner)
                                )
                            );
                            let head = e.mem.u32(item);
                            list_call_with_item(e, LIST_ADD, head, extra);
                            cursor = list_next(e, cursor);
                            moved = 1;
                        }
                    }
                    let entry_form = e.mem.u32(entry + 8);
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0040_3550,
                        crate::cell_refs::extra_list::set_next(
                            e,
                            crate::word_as(item),
                            crate::word_as(entry_form)
                        )
                    );
                    let number = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry));
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x006e_cd40,
                        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                            e,
                            crate::word_as(item),
                            crate::word_as(number)
                        )
                    );
                    let number = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry))
                        .into_ret()
                        .i32();
                    if !e.inline_helper().call(0x004b_ddd0, &args![Ptr::<()>::new(item), 0]).bool() && moved < number
                    {
                        add_counted_list(e, item, owner, number.wrapping_sub(moved) as u32);
                    }
                    if !e.inline_helper().call(0x004b_ddd0, &args![Ptr::<()>::new(item), 0]).bool() {
                        typed_call!(crate::forms::FAMILY, 0x004c_3380, crate::forms::actor_inventory::merge_changes(e, target, item, 1); inline);
                    } else {
                        drop_worn_item(e, item);
                    }
                }
            }
            node = list_next(e, node);
        }
    });
}

// Typed from 004d3cc0
pub fn inventory_changes_load_game(e: &mut Engine, this: Ptr<InventoryChanges>) {
    let save = save_load_game(e);
    let mut length = 0u16;
    let mut block = 0u32;
    let mut entries = 0u16;
    e.with_stack(0xc, |e, locals| {
        let (tag, length_slot, count_slot) = (locals.addr(), locals.addr() + 4, locals.addr() + 8);
        if engine_core::typed_call!(crate::forms::FAMILY, 0x0086_2110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(save)); registers save).bool() {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0085_79e0, crate::forms::operations::tessaveloadgame_invoke_memcpy_2(e, crate::word_as(save), crate::word_as(tag), crate::word_as(4u32)); registers save, tag, 4u32);
            if e.mem.u32(tag) != 0x424c_4f4b {
                let current = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_d3c0,
                    crate::forms::fields::read_u32_at_84(e, crate::word_as(save))
                );
                if current != 0 {
                    let form_id = e.mem.u32(current);
                    let form = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_39c0,
                        crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
                    );
                    let version = e.mem.u8(current + 9) as u32;
                    let flags = e.mem.u32(current + 5);
                    let name = e.vcall(form, FORM_NAME_SLOT, &args![]).u32();
                    e.call(
                        SAVE_LOAD_LOG,
                        &args![
                            0x0101_5718u32,
                            SOURCE_FILE_NAME,
                            0x2871u32,
                            form_id,
                            name,
                            version,
                            flags
                        ],
                    );
                } else {
                    let version = engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x008d_f040,
                        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save))
                    ) as u32;
                    e.call(
                        SAVE_LOAD_LOG,
                        &args![0x0101_56a8u32, SOURCE_FILE_NAME, 0x2871u32, version],
                    );
                }
            }
            block = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(save))
            );
            engine_core::typed_call!(crate::forms::FAMILY, 0x0085_79e0, crate::forms::operations::tessaveloadgame_invoke_memcpy_2(e, crate::word_as(save), crate::word_as(length_slot), crate::word_as(2u32)); registers save, length_slot, 2u32);
            length = e.mem.u16(length_slot);
        }
        engine_core::typed_call!(crate::forms::FAMILY, 0x0085_79e0, crate::forms::operations::tessaveloadgame_invoke_memcpy_2(e, crate::word_as(save), crate::word_as(count_slot), crate::word_as(2u32)); registers save, count_slot, 2u32);
        entries = e.mem.u16(count_slot);
    });
    for _ in 0..entries {
        let item = new_empty_item_change(e);
        typed_call!(crate::forms::FAMILY, 0x004b_e930, crate::forms::actor_inventory::item_change_load_game(e, Ptr::new(item)); inline);
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item)) != 0 {
            let list = e.mem.u32(this.addr());
            list_call_with_item(e, LIST_ADD, list, item);
        } else {
            {
                let parameters = args![Ptr::<()>::new(item)];
                e.inline_helper().call(0x004b_c780, &parameters);
            };
            delete_item_change(e, item);
        }
    }
    typed_call!(crate::forms::FAMILY, 0x004c_bbc0, crate::forms::actor_inventory::trim_loaded_stacks(e, this); inline);
    if engine_core::typed_call!(crate::forms::FAMILY, 0x0086_2110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(save)); registers save).bool() {
        let position = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(save))
        );
        let current = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_d3c0,
            crate::forms::fields::read_u32_at_84(e, crate::word_as(save))
        );
        let expected = (length as u32).wrapping_add(block);

        let (overrun, underrun) = if current != 0 {
            (0x0101_5588u32, 0x0101_5500u32)
        } else {
            (0x0101_54a0u32, 0x0101_5440u32)
        };
        let difference = if position > expected {
            Some((overrun, position - expected))
        } else if position < expected {
            Some((underrun, expected - position))
        } else {
            None
        };
        if current != 0 {
            let form_id = e.mem.u32(current);
            let form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
            );
            if let Some((format, bytes)) = difference {
                let version = e.mem.u8(current + 9) as u32;
                let flags = e.mem.u32(current + 5);
                let name = e.vcall(form, FORM_NAME_SLOT, &args![]).u32();
                e.call(
                    SAVE_LOAD_LOG,
                    &args![
                        format,
                        bytes,
                        SOURCE_FILE_NAME,
                        0x2884u32,
                        form_id,
                        name,
                        version,
                        flags
                    ],
                );
            }
        } else if let Some((format, bytes)) = difference {
            let version = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008d_f040,
                crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save))
            ) as u32;
            e.call(
                SAVE_LOAD_LOG,
                &args![format, bytes, SOURCE_FILE_NAME, 0x2884u32, version],
            );
        }
    }
}

// Typed from 00603370
pub fn tesnpc_init_item(e: &mut Engine, this: Ptr<TESNPC>) {
    let base = this.addr();
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1580,
        crate::forms::methods::tesdatahandler_get_offset(
            e,
            crate::word_as(base + COMPONENT_ACTOR_BASE_DATA),
            4u32
        )
    ) {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), base);
            crate::forms::unplaced_a_005::prepend(e, CHARGEN_PRESET_FACE_LIST, slot);
        });
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cd90,
        crate::forms::inventory_updates::tes_scriptable_form_init_item(
            e,
            crate::word_as(base + COMPONENT_SCRIPTABLE),
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_1bb0,
        crate::forms::actor_inventory::tes_container_init_item(
            e,
            crate::word_as(base + COMPONENT_CONTAINER),
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_f4c0,
        crate::forms::ai_form::init_item(
            e,
            crate::word_as(base + COMPONENT_AI_FORM),
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_b920, crate::forms::file_records::tes_race_form_init_item(e, crate::word_as(base + COMPONENT_RACE), crate::word_as(this)); registers base + COMPONENT_RACE, this);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_d8b0,
        crate::forms::actor_base_data::init_item(
            e,
            crate::word_as(base + COMPONENT_ACTOR_BASE_DATA),
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_d400,
        crate::forms::spell_lists::resolve(
            e,
            crate::word_as(base + COMPONENT_SPELL_LIST),
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047beb0,
        crate::forms::forms_016::bgs_touch_spell_form_init_item(
            e,
            crate::word_as(base + COMPONENT_TOUCH_SPELL),
            crate::word_as(this)
        )
    );
    let arg0 = base + COMPONENT_DESTRUCTIBLE;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_8be0, crate::forms::impact_records::bgs_destructible_object_form_init_item(e, crate::word_as(arg0), crate::word_as(this)); registers arg0, this);

    if e.get(this, TESNPC::pCl) != Ptr::NULL {
        let class_id = e.get(this, TESNPC::pCl).addr();
        let (class, _) = resolve_form_id(e, this, class_id, TYPE_TES_CLASS);
        e.set(this, TESNPC::pCl, class);
    }

    if e.vcall(base, VSLOT_IS_AUTO_CALC, &args![]).bool() {
        typed_call!(crate::forms::FAMILY, 0x0060_3be0, crate::forms::actor_inventory::tesnpc_init_values(e, this, false); inline);
    }

    if e.get(this, TESNPC::pCombatStyle) != Ptr::NULL {
        let style_id = e.vcall(base, VSLOT_GET_COMBAT_STYLE, &args![]).u32();
        if style_id != 0 {
            let (style, resolved_id) = resolve_form_id(e, this, style_id, TYPE_TES_COMBAT_STYLE);
            e.set(this, TESNPC::pCombatStyle, style);
            if style.is_null() {
                let name = e.vcall(base, VSLOT_GET_FORM_NAME, &args![]).u32();
                let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                e.call(
                    0x005b_5e40,
                    &args![0x0104_a600u32, resolved_id, form_id, name],
                );
            }
        }
    }

    if e.vcall(base, VSLOT_GET_COMBAT_STYLE, &args![]).u32() == 0 {
        let default_style = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0050_5000,
            crate::dispatch::forward::tes_combat_style_forward_lookup_form(e)
        );
        e.vcall(base, VSLOT_SET_COMBAT_STYLE, &args![default_style]);
    }

    let health = typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, base + COMPONENT_HEALTH)
    );
    if health == 0 {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0056_5210, crate::forms::actor_base::set_starts_dead(e, crate::word_as(this), 1u8); words this, 1u32);
    }

    let height = e.get(this, TESNPC::fHeight) as f64;
    let zero: f64 = e.global(NPC_ZERO_DOUBLE);
    if height == zero {
        let race_height = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_41d0,
            crate::forms::operations::tesnpc_get_race_height(e, crate::word_as(this))
        );
        e.set(this, TESNPC::fHeight, race_height);
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 00603be0
pub fn tesnpc_init_values(e: &mut Engine, this: Ptr<TESNPC>, extra_divisor: bool) {
    let base = this.addr();
    let mut value: f32 = 0.0;
    if typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, base + COMPONENT_RACE)
    ) == 0
        || e.get(this, TESNPC::pCl) == Ptr::NULL
    {
        return;
    }
    let mut is_player_base = false;
    if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this)) == PLAYER_BASE_FORM_ID {
        is_player_base = true;
    }
    let mut use_class = true;
    if is_player_base {
        let setting = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, engine_core::Ptr::new(0x011d_0e7c))
        );
        let class = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0050_2430,
            crate::ai::actor_step::fire_node(e, crate::word_as(this))
        );
        let class_form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, class));
        if e.mem.u32(setting) == class_form_id {
            use_class = false;
        }
    }
    if !e.vcall(base, VSLOT_IS_AUTO_CALC, &args![]).bool() {
        return;
    }

    let ten_double: f64 = e.global(0x0102_0758);
    for i in 0..7u32 {
        let actor_value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0066_ec10, crate::forms::actorvalue::actor_value_to_actor_value(e, 0u32, crate::word_as(i)); words 0u32, i)).u32();
        if use_class {
            let class = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0050_2430,
                crate::ai::actor_step::fire_node(e, crate::word_as(this))
            );
            let attribute = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_0160,
                crate::forms::attributes::attribute(
                    e,
                    crate::word_as(class + 0x38),
                    crate::word_as(i + 5)
                )
            ))
            .u8();
            value = attribute as f32;
        }
        if value as f64 > ten_double {
            value = e.global(0x0101_7b78);
        }
        let rounded = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(value))
        ))
        .u32();
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_0180, crate::forms::attributes::set_attribute_value(e, crate::word_as(base + COMPONENT_ATTRIBUTES), crate::word_as(actor_value), crate::word_as(rounded), 0u8); words base + COMPONENT_ATTRIBUTES, actor_value, rounded, 0u32);
    }

    let luck_like = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_0160,
        crate::forms::attributes::attribute(e, crate::word_as(base + COMPONENT_ATTRIBUTES), 0xbu32)
    ))
    .u8();
    let attribute_9 = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_0160,
        crate::forms::attributes::attribute(e, crate::word_as(base + COMPONENT_ATTRIBUTES), 9u32)
    ))
    .u8();
    let per_level = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x00648c10,
        crate::forms::forms_016::fn_00648c10(
            e,
            crate::word_as(attribute_9 as u32),
            crate::word_as(1u32)
        )
    );
    let level = e
        .call(GET_LEVEL, &args![base + COMPONENT_ACTOR_BASE_DATA])
        .u16() as i32;
    let budget = (level - 1).wrapping_mul(per_level);
    let mut divisor = extra_divisor as i32 + 3;
    let share = to_float(budget as f64 / divisor as f64);
    let share = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4040,
        crate::draw_f::helpers::float_floor(e, crate::word_as(share))
    ))
    .f32();
    let points_setting = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, engine_core::Ptr::new(0x011c_d6c0))
    );
    let points = e.mem.i32(points_setting);
    let class_share = to_float(points as f64 * share as f64);
    let mut carry: f32 = 0.0;
    divisor -= 1;

    let hundred_double: f64 = e.global(0x0101_7a40);
    for j in 0..14u32 {
        let actor_value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0066_ec10, crate::forms::actorvalue::actor_value_to_actor_value(e, 2u32, crate::word_as(j)); words 2u32, j)).u32();
        if engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_6d70,
            crate::magic::effect_item_list::value_has_flag(
                e,
                crate::word_as(actor_value),
                0x2000u32
            )
        ) {
            continue;
        }
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_f060,
            crate::forms::ai_form::is_skill(e, crate::word_as(actor_value))
        ) {
            continue;
        }
        let (index, from_table) = e.with_stack(8, |e, slot| {
            e.mem.set_i32(slot.addr(), -1);
            e.mem.set_f32(slot.addr() + 4, 0.0);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0064_3bf0,
                crate::forms::unplaced_a_009::read_setting_table_row(
                    e,
                    crate::word_as(actor_value),
                    slot,
                    crate::word_as(slot.addr() + 4)
                )
            );
            (e.mem.i32(slot.addr()), e.mem.f32(slot.addr() + 4))
        });
        value = from_table;
        let stat = e.mem.u8(base.wrapping_add(index as u32).wrapping_add(0xb7));
        value = e
            .call(0x0064_3c20, &args![value, stat as f32, luck_like as f32])
            .f32();
        let class = e.get(this, TESNPC::pCl);
        if use_class
            && class != Ptr::NULL
            && engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_5f40,
                crate::scripts::conditions_p2b::fn_005a5f40(
                    e,
                    crate::word_as(class),
                    crate::word_as(actor_value)
                )
            )
        {
            let spent = (x87_step(class_share as f64) + carry as f64).value();
            let bonus_setting = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, 0x011c_cf5cu32)
            );
            let bonus = e.mem.f32(bonus_setting) as f64;
            value = (x87_step(bonus) + spent + value as f64).single();
            carry = 0.0;
            if value as f64 > hundred_double {
                carry = (x87_step(value as f64) - hundred_double).single();
                if divisor != 0 {
                    carry = to_float(carry as f64 / divisor as f64);
                }
            }
            divisor -= 1;
        }
        if value as f64 > hundred_double {
            value = e.global(0x0101_6410);
        }
        let skill = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(value))
        ))
        .u8();
        e.mem.set_u8(base + 0x114 + j, skill);
    }

    let class = e.get(this, TESNPC::pCl);
    if class != Ptr::NULL {
        if e.vcall(base + COMPONENT_ACTOR_BASE_DATA, 0x30, &args![])
            .bool()
        {
            let word = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0062_86d0,
                crate::ai::methods::low_process_get_number_of_items_activated(
                    e,
                    crate::word_as(class)
                )
            ))
            .u32();
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_efb0, crate::forms::ai_form::set_service_flags(e, crate::word_as(base + COMPONENT_AI_FORM), crate::word_as(word), 0u8); words base + COMPONENT_AI_FORM, word, 0u32);
        }
    } else {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_efb0, crate::forms::ai_form::set_service_flags(e, crate::word_as(base + COMPONENT_AI_FORM), 0u32, 0u8); words base + COMPONENT_AI_FORM, 0u32, 0u32);
    }
    e.vcall(base, 0x48, &args![0x20cu32]);
}

// Typed from 00603fc0
pub fn calculate_health(e: &mut Engine, this: Ptr<TESNPC>, use_base: bool) -> i32 {
    let base = this.addr();
    let mut level = e
        .call(GET_LEVEL, &args![base + COMPONENT_ACTOR_BASE_DATA])
        .u16() as i32;
    if level < 1 {
        level = 1;
    }
    let health = typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, base + COMPONENT_HEALTH)
    );
    let result = if health != 0 {
        let start = if use_base { health } else { 0 };
        let start = start as f64;
        let attribute = e
            .call(ATTRIBUTES_GET_SEVENTH, &args![base + COMPONENT_ATTRIBUTES])
            .u8() as f64;
        let first = float_setting(e, 0x011c_d27c) as f64 + attribute;
        let second = float_setting(e, 0x011c_d544) as f64;
        let sum = second * first + start;
        let per_level = float_setting(e, 0x011c_d908) as f64;
        let total = per_level * (level - 1) as f64 + sum;
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, total)
        ))
        .i32()
    } else {
        0
    };
    result.max(0)
}

// Typed from 006040d0
pub fn calculate_fatigue(e: &mut Engine, this: Ptr<TESNPC>, use_fatigue: bool) -> i32 {
    let base = this.addr();
    let mut level = e
        .call(GET_LEVEL, &args![base + COMPONENT_ACTOR_BASE_DATA])
        .u16() as i32;
    if level < 1 {
        level = 1;
    }
    let fatigue = e
        .vcall(base + COMPONENT_ACTOR_BASE_DATA, 0x60, &args![])
        .u16();
    let result = if fatigue != 0 {
        let start: f32 = if use_fatigue {
            let again = e
                .vcall(base + COMPONENT_ACTOR_BASE_DATA, 0x60, &args![])
                .u16();
            again as f32
        } else {
            float_setting(e, 0x011c_d974)
        };
        let attribute = e
            .call(ATTRIBUTES_GET_SEVENTH, &args![base + COMPONENT_ATTRIBUTES])
            .u8() as f64;
        let per_attribute = float_setting(e, 0x011c_e018) as f64;
        let sum = per_attribute * attribute + start as f64;
        let per_level = float_setting(e, 0x011c_db54) as f64;
        let total = per_level * level as f64 + sum;
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, total)
        ))
        .i32()
    } else {
        0
    };
    result.max(0)
}

// Typed from 00604210
pub fn race_height(e: &mut Engine, race: Ptr, sex: i32) -> f32 {
    if (0..2).contains(&sex) {
        e.mem.f32(race.addr() + 0x60 + 4 * sex as u32)
    } else {
        0.0
    }
}

// Typed from 006042d0
pub fn race_weight(e: &mut Engine, race: Ptr, sex: i32) -> f32 {
    if (0..2).contains(&sex) {
        e.mem.f32(race.addr() + 0x68 + 4 * sex as u32)
    } else {
        0.0
    }
}

// Typed from 006046a0
pub fn tesnpc_get_voice_type(e: &mut Engine, this: Ptr) -> Ptr {
    let npc = Ptr::<TESNPC>::new(this.addr().wrapping_sub(COMPONENT_ACTOR_BASE_DATA));
    let player = e.global::<u32>(PLAYER_SINGLETON);
    if npc.addr() == typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player)) {
        let alternate = e
            .call(0x0060_47a0, &engine_core::args![Ptr::<()>::new(player)])
            .u8()
            != 0;
        let male = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(npc))
        ) == 0;
        let default_object = match (male, alternate) {
            (true, false) => 0xe_u32,
            (true, true) => 0xf,
            (false, false) => 0x10,
            (false, true) => 0x11,
        };
        let voice = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_db10,
            crate::forms::bgs_default_object_manager::get_default_object(
                e,
                crate::word_as(default_object)
            )
        );
        e.mem.set_u32(this.addr() + 0x20, voice);
    }
    let voice = e.mem.u32(this.addr() + 0x20);
    if voice != 0 {
        return Ptr::new(voice);
    }
    let race = typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, this.addr() + 0xdc)
    );
    if race == 0 {
        return Ptr::NULL;
    }
    let sex = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_0cc0,
        crate::forms::actor_base::get_sex(e, crate::word_as(npc))
    );
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_4780,
        crate::forms::components::tesnpc_get_step(
            e,
            crate::word_as(Ptr::<()>::new(race)),
            crate::word_as(sex)
        )
    ))
    .ptr()
}

// Typed from 00604ba0
pub fn copy_template(e: &mut Engine, this: Ptr, template: Ptr) {
    let component = this.addr();
    let npc = Ptr::<TESNPC>::new(component.wrapping_sub(COMPONENT_ACTOR_BASE_DATA));
    let npc_addr = npc.addr();
    if crate::forms::unplaced_a_005::read_word_24(e, this) == 0 && template.is_null() {
        return;
    }
    e.with_stack(TESNPC::SIZE, |e, default_npc| {
        {let parameters=args![default_npc.cast::<()>()]; e.inline_helper().call(0x0060_1170,&parameters).ptr::<TESNPC>()};
        let mut source: u32 = 0;
        if !engine_core::typed_call!(crate::forms::FAMILY, 0x0047_cdd0, crate::forms::actor_base_data::has_actor_template(e, crate::word_as(this))) {
            source = crate::forms::unplaced_a_005::read_word_24(e, this);
        }
        if !template.is_null() && engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(template)); registers template).u32() == 0x2a {
            source = template.addr();
        }
        if source == 0 {
            source = default_npc.addr();
            let handler = e.global::<u32>(DATA_HANDLER);
            let first = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_a950, crate::cell_refs::fields::sky_member_address_at_60(e, crate::word_as(handler)));
            let first = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first));
            let race = e.mem.u32(first);
            engine_core::typed_call!(crate::ai::FAMILY, 0x006e_cd40, crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(e, crate::word_as(source + COMPONENT_RACE), crate::word_as(race)));
            let second = engine_core::typed_call!(crate::forms::FAMILY, 0x0061_30e0, crate::forms::fields::tesrace_member_address_at_80(e, crate::word_as(handler))).addr();
            let second = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second));
            let class = e.mem.u32(second);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0060_1c70, crate::forms::methods::add_change_set_p_cl(e, crate::word_as(source), crate::word_as(class)));
        } else if crate::forms::unplaced_a_005::read_word_24(e, source + COMPONENT_ACTOR_BASE_DATA)
            != 0
            && !e
                .call(0x0047_cca0, &args![source + COMPONENT_ACTOR_BASE_DATA])
                .bool()
        {
            e.vcall(source + COMPONENT_ACTOR_BASE_DATA, 0x10, &args![0u32]);
        }
        let uses = |e: &mut Engine, bit: u32| engine_core::typed_call!(crate::forms::FAMILY, 0x0047_cd40, crate::forms::actor_base_data::template_use_flag(e, crate::word_as(this), crate::word_as(bit)));
        let base_data = source + COMPONENT_ACTOR_BASE_DATA;

        if uses(e, 9) {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_cce0, crate::forms::methods::tesscriptableform_invoke_rt_cast(e, crate::word_as(component + 0xc4), crate::word_as(component_of(source, COMPONENT_SCRIPTABLE))));
        }
        if uses(e, 8) {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_1c80, crate::forms::record_values::tes_container_copy_component(e, crate::word_as(component + 0x34), crate::word_as(component_of(source, COMPONENT_CONTAINER))); registers component + 0x34, component_of(source, COMPONENT_CONTAINER));
        }
        if uses(e, 7) {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_70f0, crate::forms::form_components::copy_full_name(e, crate::word_as(component + 0xa0), crate::word_as(component_of(source, COMPONENT_FULL_NAME))));
            let own_flags = engine_core::typed_call!(engine_core::typed::shared::FAMILY, 0x0071_7e50, engine_core::typed::shared::address_plus_4(e, crate::word_as(this)));
            let own = e.mem.u32(own_flags) & 0xef9f_5df5;
            let their_flags = engine_core::typed_call!(engine_core::typed::shared::FAMILY, 0x0071_7e50, engine_core::typed::shared::address_plus_4(e, crate::word_as(base_data)));
            let theirs = e.mem.u32(their_flags) & 0x1060_a20a;
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_dd30, crate::forms::actor_base_data::set_base_flags(e, crate::word_as(this), crate::word_as(own | theirs)));
        }
        if uses(e, 6) {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_fb50, crate::forms::animation::copy_component(e, crate::word_as(component + 0x94), crate::word_as(component_of(source, COMPONENT_ANIMATION))));
            engine_core::typed_call!(crate::forms::FAMILY, 0x0050_eaa0, crate::forms::object::copy_bound(e, crate::word_as(npc), crate::word_as(source)));
            let blood = e
                .vcall(base_data, VSLOT_GET_BLOOD_IMPACT_MATERIAL, &args![])
                .u32();
            e.vcall(component, VSLOT_SET_BLOOD_IMPACT_MATERIAL, &args![blood]);
            {let parameters=args![npc, Ptr::<()>::new(source)]; e.inline_helper().call(0x0060_3790,&parameters);};
            let arg0 = component + 0xd4;
            let arg1 = component_of(source, COMPONENT_DESTRUCTIBLE);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_86e0, crate::forms::impact_records::copy_destructible_data(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1);
        }
        if uses(e, 0) {
            let value = engine_core::typed_call!(crate::pathing::FAMILY, 0x0044_1110, crate::pathing::location::world_space(e, crate::word_as(base_data)));


            engine_core::typed_call!(crate::forms::FAMILY, 0x0050_f9a0, crate::forms::object::set_previous(e, crate::word_as(this), crate::word_as(value)));
            let voice = e.vcall(base_data, 0x68, &args![]).u32();
            engine_core::typed_call!(crate::forms::FAMILY, 0x0050_f9c0, crate::forms::object::set_word_20(e, crate::word_as(this), crate::word_as(voice)));
            let flag = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1580, crate::forms::methods::tesdatahandler_get_offset(e, crate::word_as(base_data), 1u32); registers base_data, 1u32).u8();
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_dd50, crate::forms::actor_base_data::set_flag_bit(e, crate::word_as(this), 1u32, crate::word_as(flag as u32), 1u8); words this, 1u32, flag as u32, 1u32);
            let race = typed_call!(
                leaf::FAMILY,
                0x0072_6070,
                leaf::word_at_4(e, source + COMPONENT_RACE)
            );
            engine_core::typed_call!(crate::ai::FAMILY, 0x006e_cd40, crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(e, crate::word_as(component + 0xdc), crate::word_as(race)));
            let height = engine_core::typed_call!(crate::ai::FAMILY, 0x0094_4300, crate::ai::records::get_player_character_f_time_since_last_ammo_regen_tick(e, crate::word_as(source)));
            engine_core::typed_call!(crate::ai::FAMILY, 0x0094_42e0, crate::ai::methods::playercharacter_set_f_time_since_last_ammo_regen_tick(e, crate::word_as(npc), crate::word_as(height)));
            let weight = {let parameters=args![Ptr::<()>::new(source)]; e.inline_helper().call(0x0060_4250,&parameters).f32()};
            engine_core::typed_call!(crate::forms::FAMILY, 0x0060_53f0, crate::forms::records::set_tesnpc_f_weight(e, crate::word_as(npc), crate::word_as(weight)));
            let class = engine_core::typed_call!(crate::ai::FAMILY, 0x0050_2430, crate::ai::actor_step::fire_node(e, crate::word_as(source)));
            engine_core::typed_call!(crate::forms::FAMILY, 0x0060_1c70, crate::forms::methods::add_change_set_p_cl(e, crate::word_as(npc), crate::word_as(class)));
            let karma = e.vcall(base_data, 0x64, &args![]).f32();
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_e1c0, crate::forms::actor_base_data::set_karma(e, crate::word_as(this), crate::word_as(karma)));
            let value = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_d3d0, crate::forms::actor_base_data::base_disposition(e, crate::word_as(this)));
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_dea0, crate::forms::actor_base_data::set_base_disposition(e, crate::word_as(this), crate::word_as(value as u32)); words this, value as u32);
            let style = e.vcall(source, VSLOT_GET_COMBAT_STYLE, &args![]).u32();
            e.vcall(npc_addr, VSLOT_SET_COMBAT_STYLE, &args![style]);
        }
        if uses(e, 1) {
            let level = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_d370, crate::forms::actor_base_data::level(e, crate::word_as(base_data)));
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_dfe0, crate::forms::actor_base_data::set_level(e, crate::word_as(this), crate::word_as(level as u32)); words this, level as u32);
            let flag = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1560, crate::forms::operations::tesdatahandler_test_argument(e, crate::word_as(base_data)); registers base_data).u8();
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x005d_1070, crate::dispatch::forward::tesscriptfunctions_forward_actor_base_data_set_flag_bit(e, crate::word_as(this), crate::word_as(flag as u32)); words this, flag as u32);
            let min = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_d390, crate::forms::actor_base_data::calc_level_min(e, crate::word_as(base_data)));
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_de40, crate::forms::actor_base_data::set_calc_level_min(e, crate::word_as(this), crate::word_as(min as u32)); words this, min as u32);
            let max = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_d3b0, crate::forms::actor_base_data::calc_level_max(e, crate::word_as(base_data)));
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_de70, crate::forms::actor_base_data::set_calc_level_max(e, crate::word_as(this), crate::word_as(max as u32)); words this, max as u32);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_0000, crate::forms::attributes::copy_component(e, crate::word_as(component + 0x88), crate::word_as(component_of(source, COMPONENT_ATTRIBUTES))));
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_7240, crate::forms::methods::tes_health_form_copy_component(e, crate::word_as(component + 0x80), crate::word_as(component_of(source, COMPONENT_HEALTH))));
            let speed = engine_core::typed_call!(crate::ai::FAMILY, 0x008f_21d0, crate::ai::fields::highprocess_read_u16_at_12(e, crate::word_as(base_data)));
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_e270, crate::forms::actor_base_data::set_speed_mult(e, crate::word_as(this), crate::word_as(speed as u32)); words this, speed as u32);
            let fatigue = e.vcall(base_data, 0x60, &args![]).u16();
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_e010, crate::forms::actor_base_data::set_fatigue(e, crate::word_as(this), crate::word_as(fatigue as u32)); words this, fatigue as u32);
            engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1460, crate::crt::mem::memcpy_wrapper(e, crate::word_as(component + 0xe4), crate::word_as(source + 0x114), 0xeu32));
            engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1460, crate::crt::mem::memcpy_wrapper(e, crate::word_as(component + 0xf2), crate::word_as(source + 0x122), 0xeu32));
            if engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1560, crate::forms::operations::tesdatahandler_test_argument(e, crate::word_as(this))) {
                e.vcall(npc_addr, 0x148, &args![1u32]);
            } else {
                let auto_calc = e.vcall(source, VSLOT_IS_AUTO_CALC, &args![]).u8();
                e.vcall(npc_addr, 0x148, &args![auto_calc as u32]);
            }
        }
        if uses(e, 2) {
            let from = component_of(source, COMPONENT_ACTOR_BASE_DATA);
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_ca20, crate::forms::actor_base_data::copy_faction_list(e, crate::word_as(this), crate::word_as(from)));
        }
        if uses(e, 3) {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_d630, crate::forms::component_queries::tes_spell_list_copy_component(e, crate::word_as(component + 0x4c), crate::word_as(component_of(source, COMPONENT_SPELL_LIST))));
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_bdd0, crate::forms::methods::bgs_touch_spell_form_invoke_rt_cast(e, crate::word_as(component + 0x40), crate::word_as(component_of(source, COMPONENT_TOUCH_SPELL))));
        }
        if uses(e, 4) {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_f1e0, crate::forms::ai_form::copy_ai_data(e, crate::word_as(component + 0x60), crate::word_as(component_of(source, COMPONENT_AI_FORM))));
        }
        if uses(e, 5) {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_f2d0, crate::forms::ai_form::copy_packages(e, crate::word_as(component + 0x60), crate::word_as(component_of(source, COMPONENT_AI_FORM))));
        }
        if e.vcall(npc_addr, VSLOT_IS_AUTO_CALC, &args![]).bool() {
            typed_call!(crate::forms::FAMILY, 0x0060_3be0, crate::forms::actor_inventory::tesnpc_init_values(e, npc, false); inline);
        }
        let (rewritten, flags) = e.with_stack(4, |e, flags| {
            e.mem.set_u16(flags.addr(), 0);
            let template_form = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_d1a0, crate::forms::actor_base_data::template_chain_mask(e, crate::word_as(npc), crate::word_as(flags)));
            (template_form, e.mem.u16(flags.addr()))
        });
        if rewritten != 0 {
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0070_37c0, crate::dispatch::refs::set_date(e, crate::word_as(this), crate::word_as(rewritten)));
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_cd90, crate::forms::actor_base_data::set_template_use_flags(e, crate::word_as(this), crate::word_as(flags as u32)); words this, flags as u32);
        }
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_ccc0, crate::forms::actor_base_data::set_template_use_flag_15(e, crate::word_as(this), 1u8); words this, 1u32);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0060_13c0, crate::forms::unplaced_a_006::tesnpc_destruct_body(e, crate::word_as(default_npc)); registers default_npc);
    });
}

// Typed from 006056f0
pub fn rebuild_head(e: &mut Engine, this: Ptr<TESNPC>, actor: Ptr) {
    if actor.is_null()
        || engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_5d20,
            crate::forms::methods::tesnpc_query_get_bool_setting_value(e)
        ) == 0
    {
        return;
    }
    let base = this.addr();
    let root = e.vcall(actor.addr(), 0x1d0, &args![]).u32();
    let head_node = e.vcall(actor.addr(), 0x1b4, &args![0u32]).u32();
    let head_pointer = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + 0x1c8),
            crate::word_as(head_node)
        )
    )
    .addr();
    let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, head_pointer));
    let body_name = e.inline_helper().call(0x0060_5d40, &args![0]).u32();
    let body = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(root),
            crate::word_as(body_name)
        )
    )
    .addr();
    let body_node = if body != 0 {
        e.vcall(body, 0x1c, &args![]).u32()
    } else {
        0
    };
    if body_node == 0 || head == 0 {
        return;
    }

    if !e.vcall(head, 0x120, &args![]).bool() {
        let parent = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(root),
                crate::word_as(SKIN_PARENT_NODE_NAME)
            )
        )
        .addr();
        if parent != 0 {
            let parent_node = e.vcall(parent, 0xc, &args![]).u32();
            if parent_node != 0 {
                let first = engine_core::typed_call!(
                    crate::multibound::FAMILY,
                    0x0045_bc00,
                    crate::multibound::getters::node_child(e, crate::word_as(parent_node), 0u32)
                );
                if first != 0 {
                    let first_node = e.vcall(first, 0xc, &args![]).u32();
                    if first_node != 0 {
                        attach_skin_child(e, first_node, body_node, head);
                    }
                } else {
                    attach_skin_child(e, parent_node, body_node, head);
                }
            }
        }
    }

    let race = typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, base + COMPONENT_RACE)
    );
    if race == 0 {
        return;
    }
    e.with_stack(FACE_PARAMS_SIZE, |e, params| {
        let block = params.addr();
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_d590,
            crate::scripts::lifecycle::tesscriptfunctions_construct_2(e, crate::word_as(params))
        );
        let hair: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_3b50,
            crate::forms::components::tesnpc_query_get_sex(e, crate::word_as(this))
        ))
        .ptr();
        e.mem.set_u32(block + 0x80, hair.addr());
        let hair_length = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_2130,
            crate::forms::records::get_tesnpc_f_hair_length(e, crate::word_as(this))
        );
        e.mem.set_f32(block + 0x88, hair_length);
        let mut eyes = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0060_2150,
            crate::ai::actor_frame::process_animation(e, crate::word_as(this))
        );
        e.mem.set_u32(block + 0x8c, eyes);
        let sex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(this))
        ))
        .u32();
        e.mem.set_u32(block + 0x90, sex);
        let hair_color = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_69d0,
            crate::extra_data::records::word_1d8(e, crate::word_as(this))
        );
        e.mem.set_u32(block + 0x84, hair_color);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_3ad0,
            crate::forms::methods::tesnpc_get_face_coord(
                e,
                crate::word_as(this),
                crate::word_as(params)
            )
        );
        if eyes == 0 {
            let eye_list = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_3650,
                crate::forms::fields::tesammo_member_address_at_a8(e, crate::word_as(race))
            )
            .addr();
            if eye_list != 0
                && !typed_call!(
                    leaf::FAMILY,
                    0x0082_56d0,
                    leaf::both_words_zero(e, eye_list)
                )
            {
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, eye_list));
                eyes = e.mem.u32(item);
                e.mem.set_u32(block + 0x8c, eyes);
            }
        }
        for slot in 0..8u32 {
            let sex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_0cc0,
                crate::forms::actor_base::get_sex(e, crate::word_as(this))
            ))
            .u32();
            let hair_entry = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0061_3970,
                crate::forms::component_queries::tesrace_get_ptr(
                    e,
                    crate::word_as(race),
                    crate::word_as(sex),
                    crate::word_as(slot)
                )
            ))
            .u32();
            append_word(e, block + 0x94, hair_entry);
            let part_entry = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0061_3b20,
                crate::forms::component_queries::tesrace_get_ptr_3(
                    e,
                    crate::word_as(race),
                    crate::word_as(sex),
                    crate::word_as(slot)
                )
            ))
            .u32();
            append_word(e, block + 0xa4, part_entry);
            let slot_name = e.inline_helper().call(0x0060_5d40, &args![slot]).u32();
            append_word(e, block + 0xb4, slot_name);
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_5d50,
                crate::forms::methods::tesnpc_query_get_bool_setting_value_2(e)
            ) != 0
            {
                e.with_stack(4, |e, texture| {
                    engine_core::typed_call!(
                        crate::animation::FAMILY,
                        0x0063_3c90,
                        crate::animation::queued::pointer_init(
                            e,
                            crate::word_as(texture),
                            engine_core::Ptr::new(0)
                        )
                    );
                    {
                        let parameters = args![this, slot as i32, texture];
                        e.inline_helper().call(0x0060_44e0, &parameters);
                    };
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0060_ba10,
                        crate::forms::operations::tesnpc_query_m_us_size(
                            e,
                            crate::word_as(block + 0xc4),
                            crate::word_as(texture)
                        )
                    );
                    engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0045_cec0,
                        crate::dispatch::refs::release_held(e, crate::word_as(texture))
                    );
                });
            }
        }
        let texture_flag = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_5d50,
            crate::forms::methods::tesnpc_query_get_bool_setting_value_2(e)
        );
        e.mem.set_u8(block + 0xd4, texture_flag);
        let biped = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x1c4));
        engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0065_5fa0,
            crate::facegen::unplaced_a_009::update_head_geometry(
                e,
                crate::word_as(biped),
                crate::word_as(params)
            )
        );
        let skinned = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x1c8));
        engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0065_5fa0,
            crate::facegen::unplaced_a_009::update_head_geometry(
                e,
                crate::word_as(skinned),
                crate::word_as(params)
            )
        );
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_d6f0,
            crate::scripts::operations::tesscriptfunctions_destruct(e, crate::word_as(params))
        );
    });
}

// Typed from 00605d70
pub fn tesnpc_replace_ref_model(e: &mut Engine, this: Ptr<TESNPC>, actor: Ptr) {
    let mut biped = e.vcall(actor.addr(), 0x1e8, &args![]).u32();
    let mut node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
    )
    .addr();
    let mut passes = 1u32;
    if actor.addr() == e.global::<u32>(PLAYER_SINGLETON) {
        passes = 2;
    }
    while passes != 0 {
        let player = e.global::<u32>(PLAYER_SINGLETON);
        if actor.addr() == player && passes == 1 {
            let first_person = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x004e_af60,
                crate::game_update::readers::third_person(e, crate::word_as(player))
            ) as u32;
            biped = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0b00, crate::ai::methods::player_character_get_biped(e, crate::word_as(player), crate::word_as(first_person)); words player, first_person);
            node = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 1u8); words player, 1u32);
        }
        {
            let parameters = args![this, actor, Ptr::<()>::new(biped), 0];
            e.inline_helper().call(0x0060_6540, &parameters);
        };
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_c1e0,
            crate::cell_refs::biped_anim::biped_anim_load_biped_parts(
                e,
                crate::word_as(biped),
                crate::word_as(0u32)
            )
        );
        if node != 0 {
            refresh_node(e, node);
        }
        passes -= 1;
    }
}

// Typed from 00605e70
pub fn apply_worn_items(e: &mut Engine, this: Ptr<TESNPC>, actor: Ptr, biped: Ptr, worn: Ptr) {
    let female = e.get(this, TESNPC::iActorBaseFlags) & 1 != 0;
    let race = typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, this.addr() + COMPONENT_RACE)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_b250,
        crate::cell_refs::biped_anim::fn_004ab250(
            e,
            crate::word_as(biped),
            crate::word_as(race),
            crate::word_as(female)
        )
    );
    if !actor.is_null() && process_of(e, actor.addr()) != 0 {
        let process = process_of(e, actor.addr());
        e.vcall(process, 0x468, &args![1u32]);
    }
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, worn)) {
        let slot = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(worn), crate::word_as(index))
        );
        let item = e.mem.u32(slot);
        typed_call!(crate::forms::FAMILY, 0x0060_61b0, crate::forms::actor_inventory::tesnpc_init_worn_object(e, this, actor, biped, Ptr::new(item)); inline);
        index += 1;
    }
    typed_call!(crate::forms::FAMILY, 0x0060_62e0, crate::forms::actor_inventory::update_face_visibility(e, this, actor, Ptr::NULL); inline);
    if !actor.is_null() && process_of(e, actor.addr()) != 0 {
        let process = process_of(e, actor.addr());
        e.vcall(process, 0x470, &args![]);
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_c1e0,
        crate::cell_refs::biped_anim::biped_anim_load_biped_parts(
            e,
            crate::word_as(biped),
            crate::word_as(1u32)
        )
    );
    let node = e.vcall(actor.addr(), 0x1d0, &args![]).u32();
    if node != 0 {
        refresh_node(e, node);
    }
}

// Typed from 00605fc0
pub fn tesnpc_build_object_array(
    e: &mut Engine,
    _this: Ptr<TESNPC>,
    _unused_1: u32,
    slots: Ptr,
    array: Ptr,
) {
    for index in 0..0x14u32 {
        let slot = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_f220, crate::cell_refs::model_requests::biped_slot(e, crate::word_as(slots), crate::word_as(index)); registers slots, index).u32();
        if e.mem.u32(slot) == 0 {
            continue;
        }
        let part = e.mem.u32(slot);
        if !e.vcall(part, 0xe4, &args![]).bool() {
            continue;
        }
        let part = e.mem.u32(slot);
        e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), part);
            if !engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_62f0,
                crate::ai::methods::combatplanner_test_find_index(
                    e,
                    crate::word_as(array),
                    crate::word_as(cell)
                )
            ) {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x007c_b2e0,
                    crate::ai::components::hitdata_update_array_reserve_slot(
                        e,
                        crate::word_as(array),
                        crate::word_as(cell)
                    )
                );
            }
        });
    }
}

// Typed from 00606050
pub fn tesnpc_init_worn(e: &mut Engine, this: Ptr<TESNPC>, actor: Ptr, biped: Ptr) {
    let changes = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(actor)
        )
    ))
    .u32();

    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(actor),
            0u32,
            crate::word_as(TYPE_TES_OBJECT_REFR),
            crate::word_as(TYPE_ACTOR),
            0u32
        )
    );
    if actor.is_null() || biped.is_null() {
        return;
    }
    let mut slot: i32 = 0;
    while slot <= 0x15 {
        if slot == 3 || slot == 5 {
            slot += 1;
        } else if slot == 0x14 {
            slot = 3;
        } else if slot == 0x15 {
            slot = 5;
        }
        let entry = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004c_8c10,
            crate::forms::inventory_stacks::worn_item_at_slot(
                e,
                crate::word_as(changes),
                crate::word_as(slot),
                crate::word_as(0u32)
            )
        ; words changes, slot, 0u32))
        .u32();
        if entry != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            if entry != 0 {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_59e0,
                    crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                        e,
                        crate::word_as(entry),
                        1u32
                    )
                );
            }
            if item != 0
                && !typed_call!(crate::forms::FAMILY, 0x0060_61b0, crate::forms::actor_inventory::tesnpc_init_worn_object(e, this, actor, biped, Ptr::new(item)); inline)
            {
                let name = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_2720,
                    crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(item))
                )
                .addr();
                let slot_name = e.global::<u32>(0x0118_8b98 + (slot as u32).wrapping_mul(4));
                e.call(LOG_MESSAGE, &args![0x0104_a7c8u32, slot_name, name]);
            }
        }
        if slot == 3 {
            slot = 0x14;
        } else if slot == 5 {
            slot = 0x15;
        }
        slot += 1;
    }
}

// Typed from 006061b0
pub fn tesnpc_init_worn_object(
    e: &mut Engine,
    this: Ptr<TESNPC>,
    actor: Ptr,
    biped: Ptr,
    item: Ptr,
) -> bool {
    let female = e.get(this, TESNPC::iActorBaseFlags) & 1 != 0;
    let model = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_0db0,
        crate::forms::biped::model_of(e, crate::word_as(item))
    )
    .addr();
    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(item)); registers item).u32() == 0x28 {




        let flags = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
            e.site(0x0060_61d9, &[actor.addr(), biped.addr(), item.addr()])
                .unwrap_or(0)
        } else {
            0
        };
        e.call(0x004a_b400, &args![biped, item, flags]);
    } else if model != 0 {
        engine_core::typed_call!(crate::forms::FAMILY,0x0048_0bd0,crate::forms::biped::attach_model(e,crate::word_as(model),crate::word_as(biped),crate::word_as(female),crate::word_as(u32::MAX)));
    } else {
        let name = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_2720, crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(item))).addr();
        e.call(LOG_MESSAGE, &args![0x0104_a828u32, name]);
    }
    let list = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5020,
        crate::forms::bgsbipedmodellist::bgs_biped_model_list_get_form_as_biped_model_list(
            e,
            crate::word_as(item)
        )
    )
    .addr();
    if list != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list)) != 0 {
        let first = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
        let mut node = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(first))
        );
        while node != 0 {
            if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
                return true;
            }
            let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let form = e.mem.u32(cell);
            let model = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_0db0,
                crate::forms::biped::model_of(e, crate::word_as(form))
            )
            .addr();
            if model != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_0bd0,
                    crate::forms::biped::attach_model(
                        e,
                        crate::word_as(model),
                        crate::word_as(biped),
                        crate::word_as(female),
                        crate::word_as(u32::MAX)
                    )
                );
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    true
}

// Typed from 006062e0
pub fn update_face_visibility(e: &mut Engine, _this: Ptr<TESNPC>, actor: Ptr, node: Ptr) {
    let mut node = node.addr();
    if node == 0 {
        node = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
        )
        .addr();
    }
    if node == 0 {
        return;
    }
    let biped_node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(node),
            engine_core::Ptr::new(0x0102_0408)
        )
    )
    .addr();
    let skinned_node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(node),
            engine_core::Ptr::new(0x0102_03f0)
        )
    )
    .addr();
    if biped_node == 0 || skinned_node == 0 {
        return;
    }
    let changes = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(actor)
        )
    ))
    .u32();
    let worn = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004c_8c10,
        crate::forms::inventory_stacks::worn_item_at_slot(
            e,
            crate::word_as(changes),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    ; words changes, 0u32, 0u32))
    .u32();
    if worn != 0 {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(biped_node), 1u8); words biped_node, 1u32);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(skinned_node), 1u8); words skinned_node, 1u32);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(worn),
                1u32
            )
        );
        return;
    }
    engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(biped_node), 0u8); words biped_node, 0u32);
    engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(skinned_node), 0u8); words skinned_node, 0u32);
    let head_name = e.inline_helper().call(0x0060_5d40, &args![1]).u32();
    let head_node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(node),
            crate::word_as(head_name)
        )
    )
    .addr();
    let mut part_nodes = [0u32; 2];
    e.with_stack(0x20, |e, buffer| {
        for (index, part) in part_nodes.iter_mut().enumerate() {
            let name = engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0065_7820,
                crate::facegen::model_files::hair_name(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(u32::try_from(index).unwrap())
                )
            );
            *part = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004a_ae30,
                crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                    e,
                    crate::word_as(node),
                    crate::word_as(name)
                )
            )
            .addr();
        }
    });
    let mut hide_head = false;
    let mut hide_second = true;
    let slot_one = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004c_8c10,
        crate::forms::inventory_stacks::worn_item_at_slot(
            e,
            crate::word_as(changes),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    ; words changes, 1u32, 0u32))
    .u32();
    if slot_one != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(slot_one),
                1u32
            )
        );
        hide_head = true;
    }
    if part_nodes[1] != 0 {
        let slot_ten = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004c_8c10,
            crate::forms::inventory_stacks::worn_item_at_slot(
                e,
                crate::word_as(changes),
                crate::word_as(10u32),
                crate::word_as(0u32)
            )
        ; words changes, 10u32, 0u32))
        .u32();
        if slot_ten != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_59e0,
                crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    crate::word_as(slot_ten),
                    1u32
                )
            );
            hide_second = false;
            hide_head = true;
        }
    }
    if head_node != 0 {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(head_node), crate::word_as(hide_head)); words head_node, hide_head);
    }
    for (index, part) in part_nodes.iter().enumerate() {
        if *part != 0 {
            if index == 0 {
                engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(*part), crate::word_as(hide_head)); words *part, hide_head);
            } else {
                engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(*part), crate::word_as(hide_second)); words *part, hide_second);
            }
        }
    }
}

// Typed from 00606820
pub fn tesnpc_linear_face_gen_head_load(e: &mut Engine, this: Ptr<TESNPC>, actor: Ptr, biped: Ptr) {
    e.with_stack(0x14, |e, pointers| {
        let copy = pointers.addr();
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(copy),
                engine_core::Ptr::new(0)
            )
        );
        head_load_body(e, this, actor, biped, copy);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(copy))
        );
    });
}

// Typed from 00607990
pub fn tesnpc_activate(
    e: &mut Engine,
    this: Ptr<TESNPC>,
    target_ref: Ptr,
    activator_ref: Ptr,
    _unused_1: u32,
    item: Ptr,
    count: u32,
) -> bool {
    e.with_stack(0x138, |e, frame| {
        let activator = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(activator_ref),
                0u32,
                crate::word_as(TYPE_TES_OBJECT_REFR),
                crate::word_as(TYPE_ACTOR),
                0u32
            )
        );
        let target = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(target_ref),
                0u32,
                crate::word_as(TYPE_TES_OBJECT_REFR),
                crate::word_as(TYPE_ACTOR),
                0u32
            )
        );
        if target == 0 || e.vcall(target, 0x2e8, &args![]).bool() {
            return false;
        }
        let target_process = process_of(e, target);
        if target_process == 0 {
            return false;
        }
        if e.vcall(target_process, 0x52c, &args![]).u32() != 0
            && !e.vcall(target, 0x22c, &args![0u32]).bool()
        {
            return false;
        }
        if e.vcall(target_process, 0x610, &args![]).u32() != 0 {
            return false;
        }
        let activator_process = process_of(e, activator);
        let activator_state = e.vcall(activator_process, 0x27c, &args![]).u32();
        let target_state = e.vcall(target_process, 0x27c, &args![]).u32();
        let activation = Activation {
            this,
            target_ref: target_ref.addr(),
            activator_ref: activator_ref.addr(),
            item: item.addr(),
            count,
            activator,
            target,
            target_process,
            activator_state,
            target_state,
            buffer: frame.addr(),
            flag: frame.addr() + 0x130,
        };
        activation.start(e)
    })
}

// Typed from 00608f00
pub fn save_npc(e: &mut Engine, this: Ptr<TESNPC>, buffer: Ptr) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_1f30,
        crate::forms::actor_base::save_to_buffer(e, crate::word_as(this), crate::word_as(buffer))
    );
    if change_flag_set(e, 0x0042_8110, buffer, 0x200) {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + 0x114),
                0x1cu32,
                0u32
            )
        );
    }
    if change_flag_set(e, 0x0042_8110, buffer, 0x400) {
        let class = e.get(this, TESNPC::pCl);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(class), 0u32)
        );
    }
    if change_flag_set(e, 0x0042_8110, buffer, 0x200_0000) {
        let race = typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, base + COMPONENT_RACE)
        );
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(race), 0u32)
        );
        let original = e.get(this, TESNPC::pOriginalRace);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(
                e,
                crate::word_as(buffer),
                crate::word_as(original),
                0u32
            )
        );
    }
    if change_flag_set(e, 0x0042_8110, buffer, 0x800) {
        e.with_stack(0x14, |e, locals| {
            let flag = locals.addr();
            let iterator = locals.addr() + 4;
            let value = locals.addr() + 0xc;
            let mut coordinate = base + 0x134;
            e.mem.set_u8(flag, 0);
            let alternate = e.get(this, TESNPC::pAlternateFaceOffsetCoord);
            if !alternate.is_null() {
                coordinate = alternate.addr();
                e.mem.set_u8(flag, 1);
            }
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(flag),
                    1u32,
                    0u32
                )
            );
            for row in 0..2u32 {
                for column in 0..2u32 {
                    let matrix = coordinate + row * 0x40 + column * 0x20;
                    let width = engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0096_11e0,
                        crate::ai::actor_frame::word_at_18(e, crate::word_as(matrix))
                    );
                    let height = engine_core::typed_call!(
                        crate::pathing::FAMILY,
                        0x0044_1110,
                        crate::pathing::location::world_space(e, crate::word_as(matrix))
                    );
                    for x in 0..width {
                        for y in 0..height {
                            let at = e
                                .call(MATRIX_ITERATOR_AT, &args![matrix, iterator, x])
                                .u32();
                            let element = engine_core::typed_call!(
                                crate::env::FAMILY,
                                0x0062_9ab0,
                                crate::env::loadedareabound::fn_00629ab0(
                                    e,
                                    crate::word_as(at),
                                    crate::word_as(y)
                                )
                            )
                            .addr();
                            let word = e.mem.u32(element);
                            e.mem.set_u32(value, word);
                            engine_core::typed_call!(
                                crate::save::FAMILY,
                                0x0086_5e50,
                                crate::save::savegame_buffer::save_bytes(
                                    e,
                                    crate::word_as(buffer),
                                    crate::word_as(value),
                                    4u32,
                                    0u32
                                )
                            );
                        }
                    }
                }
            }
        });
        let hair = e.get(this, TESNPC::pHair);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(hair), 0u32)
        );
        let eyes = e.get(this, TESNPC::pEyeColor);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(eyes), 0u32)
        );
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + 0x1bc),
                4u32,
                0u32
            )
        );
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + 0x1d8),
                4u32,
                0u32
            )
        );
        let mut count = 0u32;
        let token = engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5f20,
            crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
        );
        let mut node = base + 0x1dc;
        while node != 0 {
            let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let part = e.mem.u32(cell);
            if part != 0 {
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0086_5df0,
                    crate::save::refs::save_form_id(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(part),
                        0u32
                    )
                );
                count += 1;
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5ff0,
            crate::save::savegame_buffer::finish_variable_value(
                e,
                crate::word_as(buffer),
                crate::word_as(count),
                crate::word_as(token)
            )
        );
    }
    if change_flag_set(e, 0x0042_8110, buffer, 0x100_0000) {
        e.with_stack(4, |e, flag| {
            let bit=typed_call!(crate::forms::FAMILY,0x0046_1580,crate::forms::methods::tesdatahandler_get_offset(e,Ptr::new(base + COMPONENT_ACTOR_BASE_DATA),1u32); registers base + COMPONENT_ACTOR_BASE_DATA, 1u32);
            e.mem.set_u8(flag.addr(), bit.u8());
            engine_core::typed_call!(crate::save::FAMILY, 0x0086_5e50, crate::save::savegame_buffer::save_bytes(e, crate::word_as(buffer), crate::word_as(flag), 1u32, 0u32));
        });
    }
}

// Typed from 00609220
pub fn load_npc(e: &mut Engine, this: Ptr<TESNPC>, buffer: Ptr) {
    let base = this.addr();
    let mut changed: u8 = 0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_1fd0,
        crate::forms::actor_base::load_from_buffer(e, crate::word_as(this), crate::word_as(buffer))
    );
    if change_flag_set(e, 0x0042_8110, buffer, 0x200) {
        engine_core::typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(base + 0x114), crate::word_as(0x1cu32)); registers buffer, base + 0x114, 0x1cu32);
    }
    if change_flag_set(e, 0x0042_8110, buffer, 0x400) {
        let class = load_form_cast(e, buffer, TYPE_TES_CLASS);
        e.set(this, TESNPC::pCl, Ptr::new(class));
    }
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce90,
        crate::extra_data::classes::flag_8_of_28(e, crate::word_as(buffer))
    ) {
        changed |= 0x1b;
    }
    let mut follows_race = false;
    let race_height = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_41d0,
        crate::forms::operations::tesnpc_get_race_height(e, crate::word_as(this))
    );
    if e.get(this, TESNPC::fHeight) == race_height {
        follows_race = true;
    }
    if change_flag_set(e, 0x0042_8110, buffer, 0x200_0000) {
        let id = engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_48a0,
            crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
        );
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let race = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(NPC_TYPE_TES_FORM),
                crate::word_as(TYPE_TES_RACE),
                0u32
            )
        );
        if race
            != typed_call!(
                leaf::FAMILY,
                0x0072_6070,
                leaf::word_at_4(e, base + COMPONENT_RACE)
            )
        {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x006e_cd40,
                crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                    e,
                    crate::word_as(base + COMPONENT_RACE),
                    crate::word_as(race)
                )
            );
            changed |= 0x1b;
        }
        let original = load_form_cast(e, buffer, TYPE_TES_RACE);
        e.set(this, TESNPC::pOriginalRace, Ptr::new(original));
    }
    if follows_race {
        let height = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_41d0,
            crate::forms::operations::tesnpc_get_race_height(e, crate::word_as(this))
        );
        e.set(this, TESNPC::fHeight, height);
    }
    if change_flag_set(e, 0x0042_8110, buffer, 0x800) {
        load_face(e, this, buffer, &mut changed);
    }
    if change_flag_set(e, 0x0042_8110, buffer, 0x100_0000) {
        let stored = e.with_stack(4, |e, flag| {
            e.mem.set_u8(flag.addr(), 0);
            engine_core::typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(flag), crate::word_as(1u32)); registers buffer, flag, 1u32);
            e.mem.u8(flag.addr())
        });
        let current = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1580, crate::forms::methods::tesdatahandler_get_offset(e, crate::word_as(base + COMPONENT_ACTOR_BASE_DATA), 1u32); registers base + COMPONENT_ACTOR_BASE_DATA, 1u32)
            .u8();
        if current != stored {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_dd50, crate::forms::actor_base_data::set_flag_bit(e, crate::word_as(base + COMPONENT_ACTOR_BASE_DATA), 1u32, crate::word_as(stored as u32), 1u8); words base + COMPONENT_ACTOR_BASE_DATA, 1u32, stored as u32, 1u32);
            changed |= 0x1b;
        }
    }
    if changed & 8 != 0 {
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_d560,
            crate::scripts::lifecycle::tes_npc_clear_head(e, crate::word_as(this))
        );
    }
    if changed != 0 {
        engine_core::typed_call!(crate::forms::FAMILY, 0x005f_20a0, crate::forms::actor_base::reset_3d(e, crate::word_as(this), crate::word_as(changed as u32)); words this, changed as u32);
    }
}

// Typed from 006099f0
pub fn revert_npc(e: &mut Engine, this: Ptr<TESNPC>, buffer: Ptr) {
    let base = this.addr();
    let mut changed: u8 = 0;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009d_ace0,
        crate::ai::lifecycle::combat_procedure_use_combat_item_init_load_game(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    let mut follows_race = false;
    let race_height = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_41d0,
        crate::forms::operations::tesnpc_get_race_height(e, crate::word_as(this))
    );
    if e.get(this, TESNPC::fHeight) == race_height {
        follows_race = true;
    }
    if change_flag_set(e, 0x0042_ce30, buffer, 0x200_0000)
        && !change_flag_set(e, 0x0042_8110, buffer, 0x200_0000)
        && !e.get(this, TESNPC::pOriginalRace).is_null()
    {
        let original = e.get(this, TESNPC::pOriginalRace);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006e_cd40,
            crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                e,
                crate::word_as(base + COMPONENT_RACE),
                crate::word_as(original)
            )
        );
        e.set(this, TESNPC::pOriginalRace, Ptr::NULL);
        changed |= 0x1b;
    }
    if follows_race {
        let height = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_41d0,
            crate::forms::operations::tesnpc_get_race_height(e, crate::word_as(this))
        );
        e.set(this, TESNPC::fHeight, height);
    }
    if change_flag_set(e, 0x0042_ce30, buffer, 0x800)
        && !change_flag_set(e, 0x0042_8110, buffer, 0x800)
    {
        let alternate = e.get(this, TESNPC::pAlternateFaceOffsetCoord);
        if !alternate.is_null() {
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_9ff0,
                crate::scripts::control::delete_coordinate_blocks(
                    e,
                    crate::word_as(alternate),
                    3u32
                )
            );
        }
        e.set(this, TESNPC::pAlternateFaceOffsetCoord, Ptr::NULL);
        changed |= 8;
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(base + 0x1dc))
        );
    }
    if change_flag_set(e, 0x0042_ce30, buffer, 0x100_0000)
        && !change_flag_set(e, 0x0042_8110, buffer, 0x100_0000)
    {
        let bit = typed_call!(crate::forms::FAMILY,0x0046_1580,crate::forms::methods::tesdatahandler_get_offset(e,Ptr::new(base + COMPONENT_ACTOR_BASE_DATA),1u32); registers base + COMPONENT_ACTOR_BASE_DATA, 1u32);
        let cleared = bit.u8() == 0;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_dd50, crate::forms::actor_base_data::set_flag_bit(e, crate::word_as(base + COMPONENT_ACTOR_BASE_DATA), 1u32, crate::word_as(cleared), 1u8); words base + COMPONENT_ACTOR_BASE_DATA, 1u32, cleared, 1u32);
        changed |= 0x1b;
    }
    if changed & 8 != 0 {
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_d560,
            crate::scripts::lifecycle::tes_npc_clear_head(e, crate::word_as(this))
        );
    }
    if changed != 0 {
        engine_core::typed_call!(crate::forms::FAMILY, 0x005f_20a0, crate::forms::actor_base::reset_3d(e, crate::word_as(this), crate::word_as(changed as u32)); words this, changed as u32);
    }
}

// Typed from 00609c70
pub fn legacy_face_data_size(e: &mut Engine, this: Ptr<TESNPC>, _unused_1: u32) -> u16 {
    let base = this.addr();
    let mut size: u16 = 0;
    for row in 0..2u32 {
        for column in 0..2u32 {
            let matrix = base + 0x134 + row * 0x40 + column * 0x20;
            let width = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(matrix))
            );
            let height = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0044_1110,
                crate::pathing::location::world_space(e, crate::word_as(matrix))
            );
            size = crate::word_as::<u16>(
                (size as u32).wrapping_add(width.wrapping_mul(height).wrapping_mul(4)),
            );
        }
    }
    for _ in 0..5 {
        size = size.wrapping_add(4);
    }
    size.wrapping_add(1)
}

// Typed from 00609d60
pub fn save_legacy_face_data(e: &mut Engine, this: Ptr<TESNPC>, _unused_1: u32) {
    let base = this.addr();
    e.with_stack(0x14, |e, locals| {
        let iterator = locals.addr();
        let cell = locals.addr() + 8;
        for row in 0..2u32 {
            for column in 0..2u32 {
                let matrix = base + 0x134 + row * 0x40 + column * 0x20;
                let width = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(matrix))
                );
                let height = engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x0044_1110,
                    crate::pathing::location::world_space(e, crate::word_as(matrix))
                );
                for x in 0..width {
                    for y in 0..height {
                        let at = e
                            .call(MATRIX_ITERATOR_AT, &args![matrix, iterator, x])
                            .u32();
                        let element = engine_core::typed_call!(
                            crate::env::FAMILY,
                            0x0062_9ab0,
                            crate::env::loadedareabound::fn_00629ab0(
                                e,
                                crate::word_as(at),
                                crate::word_as(y)
                            )
                        )
                        .addr();
                        let word = e.mem.u32(element);
                        e.mem.set_u32(cell, word);
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0048_4ce0,
                            crate::forms::tesform::save_game_data_old(
                                e,
                                crate::word_as(this),
                                crate::word_as(cell),
                                4u32
                            )
                        );
                    }
                }
            }
        }
        let mut id = 0u32;
        if typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, base + COMPONENT_RACE)
        ) != 0
        {
            let race = typed_call!(
                leaf::FAMILY,
                0x0072_6070,
                leaf::word_at_4(e, base + COMPONENT_RACE)
            );
            id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, race));
        }
        e.mem.set_u32(cell, id);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d20,
            crate::forms::tesform::save_numeric_id(
                e,
                crate::word_as(this),
                crate::word_as(cell),
                4u32
            )
        );
        let mut id = 0u32;
        let hair = e.get(this, TESNPC::pHair);
        if !hair.is_null() {
            id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, hair));
        }
        e.mem.set_u32(cell, id);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d20,
            crate::forms::tesform::save_numeric_id(
                e,
                crate::word_as(this),
                crate::word_as(cell),
                4u32
            )
        );
        let mut id = 0u32;
        let eyes = e.get(this, TESNPC::pEyeColor);
        if !eyes.is_null() {
            id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, eyes));
        }
        e.mem.set_u32(cell, id);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d20,
            crate::forms::tesform::save_numeric_id(
                e,
                crate::word_as(this),
                crate::word_as(cell),
                4u32
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4ce0,
            crate::forms::tesform::save_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(base + 0x1bc),
                4u32
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4ce0,
            crate::forms::tesform::save_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(base + 0x1d8),
                4u32
            )
        );
        let female = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(this))
        ) == 1;
        e.mem.set_u8(cell, female as u8);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4ce0,
            crate::forms::tesform::save_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(cell),
                1u32
            )
        );
    });
}

// Typed from 00609f60
pub fn load_legacy_face_data(e: &mut Engine, this: Ptr<TESNPC>, actor: Ptr) {
    let base = this.addr();
    let mut changed = false;
    e.with_stack(0x10, |e, locals| {
        let value = locals.addr();
        let iterator = locals.addr() + 4;
        for row in 0..2u32 {
            for column in 0..2u32 {
                let matrix = base + 0x134 + row * 0x40 + column * 0x20;
                let width = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(matrix))
                );
                let height = engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x0044_1110,
                    crate::pathing::location::world_space(e, crate::word_as(matrix))
                );
                for x in 0..width {
                    for y in 0..height {
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0048_4d00,
                            crate::forms::tesform::load_game_data_old(
                                e,
                                crate::word_as(this),
                                crate::word_as(value),
                                4u32
                            )
                        );
                        let at = e
                            .call(MATRIX_ITERATOR_AT, &args![matrix, iterator, x])
                            .u32();
                        let element = engine_core::typed_call!(
                            crate::env::FAMILY,
                            0x0062_9ab0,
                            crate::env::loadedareabound::fn_00629ab0(
                                e,
                                crate::word_as(at),
                                crate::word_as(y)
                            )
                        )
                        .addr();
                        let read = e.mem.f32(value);
                        if e.mem.f32(element) != read {
                            let at = e
                                .call(MATRIX_ITERATOR_AT, &args![matrix, iterator, x])
                                .u32();
                            let element = engine_core::typed_call!(
                                crate::env::FAMILY,
                                0x0062_9ab0,
                                crate::env::loadedareabound::fn_00629ab0(
                                    e,
                                    crate::word_as(at),
                                    crate::word_as(y)
                                )
                            )
                            .addr();
                            e.mem.set_f32(element, read);
                            changed = true;
                        }
                    }
                }
            }
        }
    });
    let name_component = base + COMPONENT_FULL_NAME;
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_c110,
        crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(this))
    ) == 0
    {
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(name_component))
        );
        e.call(LOG_MESSAGE, &args![0x0104_aa48u32, name]);
    }
    let race = e.with_stack(4, |e, id_cell| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d40,
            crate::forms::tesform::load_numeric_id(
                e,
                crate::word_as(this),
                crate::word_as(id_cell),
                4u32
            )
        );
        let id = e.mem.u32(id_cell.addr());
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let race = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(NPC_TYPE_TES_FORM),
                crate::word_as(TYPE_TES_RACE),
                0u32
            )
        );
        if id != 0 && race == 0 {
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(name_component)
                )
            );
            e.call(LOG_MESSAGE, &args![0x0104_aa20u32, name, id]);
        }
        race
    });
    if typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, base + COMPONENT_RACE)
    ) != race
    {
        changed = true;
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
            e,
            crate::word_as(base + COMPONENT_RACE),
            crate::word_as(race)
        )
    );
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_c110,
        crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(this))
    ) == 0
    {
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(name_component))
        );
        e.call(LOG_MESSAGE, &args![0x0104_a9ecu32, name]);
    }
    let hair = e.with_stack(4, |e, id_cell| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d40,
            crate::forms::tesform::load_numeric_id(
                e,
                crate::word_as(this),
                crate::word_as(id_cell),
                4u32
            )
        );
        let id = e.mem.u32(id_cell.addr());
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let hair = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(NPC_TYPE_TES_FORM),
                crate::word_as(TYPE_TES_HAIR),
                0u32
            )
        );
        if id != 0 && hair == 0 {
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(name_component)
                )
            );
            e.call(LOG_MESSAGE, &args![0x0104_a9c4u32, name, id]);
        }
        hair
    });
    if e.get(this, TESNPC::pHair).addr() != hair {
        changed = true;
    }
    e.set(this, TESNPC::pHair, Ptr::new(hair));
    let eyes = e.with_stack(4, |e, id_cell| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d40,
            crate::forms::tesform::load_numeric_id(
                e,
                crate::word_as(this),
                crate::word_as(id_cell),
                4u32
            )
        );
        let id = e.mem.u32(id_cell.addr());
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let eyes = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(NPC_TYPE_TES_FORM),
                crate::word_as(TYPE_TES_EYES),
                0u32
            )
        );
        if id != 0 && eyes == 0 {
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(name_component)
                )
            );
            e.call(LOG_MESSAGE, &args![0x0104_a99cu32, name, id]);
        }
        eyes
    });
    if e.get(this, TESNPC::pEyeColor).addr() != eyes {
        changed = true;
    }
    e.set(this, TESNPC::pEyeColor, Ptr::new(eyes));
    let (length, color, sex_bit) = e.with_stack(0xc, |e, cells| {
        let (length, color, bit) = (cells.addr(), cells.addr() + 4, cells.addr() + 8);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d00,
            crate::forms::tesform::load_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(length),
                4u32
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d00,
            crate::forms::tesform::load_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(color),
                4u32
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d00,
            crate::forms::tesform::load_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(bit),
                1u32
            )
        );
        (e.mem.f32(length), e.mem.u32(color), e.mem.u8(bit))
    });
    if e.get(this, TESNPC::fHairLength) != length || e.get(this, TESNPC::iHairColor) != color {
        changed = true;
    }
    e.set(this, TESNPC::fHairLength, length);
    e.set(this, TESNPC::iHairColor, color);
    let current_bit = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1580, crate::forms::methods::tesdatahandler_get_offset(e, crate::word_as(base + COMPONENT_ACTOR_BASE_DATA), 1u32); registers base + COMPONENT_ACTOR_BASE_DATA, 1u32)
        .u8();
    if current_bit != sex_bit {
        changed = true;
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_dd50, crate::forms::actor_base_data::set_flag_bit(e, crate::word_as(base + COMPONENT_ACTOR_BASE_DATA), 1u32, crate::word_as(sex_bit as u32), 1u8); words base + COMPONENT_ACTOR_BASE_DATA, 1u32, sex_bit as u32, 1u32);
    if !changed {
        return;
    }
    let node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
    )
    .addr();
    let mut root = 0;
    if node != 0 {
        root = e.vcall(node, 0xc, &args![]).u32();
    }

    if root != 0 {
        let mut palette = 0;
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008b_70d0,
            crate::ai::actor_frame::actor_animation(e, crate::word_as(actor))
        ) != 0
        {
            let a = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008b_70d0,
                crate::ai::actor_frame::actor_animation(e, crate::word_as(actor))
            );
            if engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_6940,
                crate::animation::helpers::manager_of(e, crate::word_as(a))
            ) != 0
            {
                let a = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008b_70d0,
                    crate::ai::actor_frame::actor_animation(e, crate::word_as(actor))
                );
                let b = engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0049_6940,
                    crate::animation::helpers::manager_of(e, crate::word_as(a))
                );
                palette = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0053_7bd0,
                    crate::cell_refs::tesland::fn_00537bd0(e, crate::word_as(b))
                );
            }
        }
        for slot in [0x1b0u32, 0x1ac] {
            let head = e.vcall(actor.addr(), slot, &args![0u32]).u32();
            if head != 0
                && engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(head))
                ) != 0
            {
                {
                    let arg0 = head;
                    let arg1 = palette;
                    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_e8e0, crate::nimain::default_av_object_palette::recurse_and_remove_objects(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
                };
                let parent = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(head))
                );
                e.vcall(parent, 0xe8, &args![head]);
            }
        }
    }
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_d560,
        crate::scripts::lifecycle::tes_npc_clear_head(e, crate::word_as(this))
    );
    let biped = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_9f90,
        crate::scripts::fields::tesscriptfunctions_read_u32_at_1b4(e, crate::word_as(actor))
    );
    if biped != 0 {
        let biped = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_9f90,
            crate::scripts::fields::tesscriptfunctions_read_u32_at_1b4(e, crate::word_as(actor))
        );
        typed_call!(crate::forms::FAMILY, 0x0060_6820, crate::forms::actor_inventory::tesnpc_linear_face_gen_head_load(e, this, actor, Ptr::new(biped)); inline);
    }
    if e.vcall(actor.addr(), 0x1ac, &args![0u32]).u32() != 0
        && e.vcall(actor.addr(), 0x1b0, &args![0u32]).u32() != 0
    {
        e.with_stack(FACE_PARAMS_SIZE, |e, params| {
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_d590,
                crate::scripts::lifecycle::tesscriptfunctions_construct_2(
                    e,
                    crate::word_as(params)
                )
            );
            let race = typed_call!(
                leaf::FAMILY,
                0x0072_6070,
                leaf::word_at_4(e, base + COMPONENT_RACE)
            );
            engine_core::typed_call!(crate::forms::FAMILY, 0x0061_41f0, crate::forms::impact_records::tes_race_get_face_gen_data(e, crate::word_as(race), crate::word_as(this), crate::word_as(params), crate::word_as(0u32), crate::word_as(0u32)); registers race, this, params, 0u32, 0u32);
            let first = e.vcall(actor.addr(), 0x1ac, &args![0u32]).u32();
            engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0065_5fa0,
                crate::facegen::unplaced_a_009::update_head_geometry(
                    e,
                    crate::word_as(first),
                    crate::word_as(params)
                )
            );
            let second = e.vcall(actor.addr(), 0x1b0, &args![0u32]).u32();
            engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0065_5fa0,
                crate::facegen::unplaced_a_009::update_head_geometry(
                    e,
                    crate::word_as(second),
                    crate::word_as(params)
                )
            );
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_d6f0,
                crate::scripts::operations::tesscriptfunctions_destruct(e, crate::word_as(params))
            );
        });
    }
}

// Typed from 0060a890
pub fn refresh_first_person_model(e: &mut Engine, _this: Ptr<TESNPC>, actor: Ptr) {
    e.mem.set_u8(0x011c_5cb4, 1);
    let process = process_of(e, actor.addr());
    e.vcall(process, 0x464, &args![actor]);
    e.mem.set_u8(0x011c_5cb4, 0);
    let player = e.global::<u32>(PLAYER_SINGLETON);
    if actor.addr() == player {
        let biped = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), 1u8); words player, 1u32);
        let node = if biped != 0 {
            engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x0045_bc00,
                crate::multibound::getters::node_child(e, crate::word_as(biped), 0u32)
            )
        } else {
            0
        };

        if node != 0 {
            e.with_stack(0x48, |e, frame| {
                let copy = frame.addr() + 0x24;
                let words = e.mem.bytes(0x011a_9448, 0x24);
                e.mem.write(copy, &words);
                let matrix = engine_core::typed_call!(
                    crate::refr_3d::FAMILY,
                    0x0056_fac0,
                    crate::refr_3d::collision::tes_object_refr_multiple_matrix_by_race(
                        e,
                        crate::word_as(player),
                        crate::word_as(frame),
                        crate::word_as(copy)
                    )
                )
                .addr();
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(node), crate::word_as(matrix)); registers node, matrix);
            });
        }
    }
}

// Typed from 0060a950
pub fn swap_eyes(e: &mut Engine, this: Ptr<TESNPC>, eyes: Ptr) {
    let base = this.addr();

    e.with_stack(0x24, |e, frame| {
        let left = frame.addr();
        let right = frame.addr() + 4;
        let path = frame.addr() + 8;
        let texture = frame.addr() + 0x10;
        let name_left = frame.addr() + 0x14;
        let name_right = frame.addr() + 0x18;
        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(left), engine_core::Ptr::new(0)));
        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(right), engine_core::Ptr::new(0)));
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x1c4)) != 0 {
            let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x1c4));
            let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(head)); registers head).u32();
            for index in 0..count {
                let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x1c4));
                let child = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(head), crate::word_as(index))).addr();
                for (eye_name, pointer) in [(0x0104_aac0u32, left), (0x0104_aab0u32, right)] {
                    let name = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_3f40, crate::extra_data::records::plane_center(e, crate::word_as(child)));
                    let text = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b1b0, crate::dispatch::forward::modelloader_forward(e, crate::word_as(name)));
                    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_8b20, crate::dispatch::forward::forward_strcmp(e, crate::word_as(text), crate::word_as(eye_name))) == 0 {
                        let found = e.vcall(child, 0x1c, &args![]).u32();
                        engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(pointer), crate::word_as(found)));
                    }
                }
            }
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, left)) != 0
                && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, right)) != 0
            {
                engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37b0, crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(path)));
                if !eyes.is_null() {
                    let texture_name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0040_8da0, crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(eyes.addr() + 0x24)));
                    engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![path, 0x0104_a64cu32, texture_name]); words path, 0x0104_a64cu32, texture_name);
                } else {
                    engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![path, 0x0104_aa80u32]); words path, 0x0104_aa80u32);
                }
                engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(texture), engine_core::Ptr::new(0)));
                let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, path));
                let tes = e.global::<u32>(TES_SINGLETON);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_68c0, crate::cell_refs::tes::tes_create_texture_image(e, crate::word_as(tes), crate::word_as(text), crate::word_as(texture), 0u8, 0u8); words tes, text, texture, 0u32, 0u32);
                if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture)) != 0 {
                    let left_shape =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, left));
                    let left_shape = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_d100, crate::forms::fields::teslight_member_address_at_9c(e, crate::word_as(left_shape)));
                    let right_shape =
                        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, right));
                    let right_shape = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_d100, crate::forms::fields::teslight_member_address_at_9c(e, crate::word_as(right_shape)));
                    if left_shape != 0 && right_shape != 0 {
                        let left_data = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b230, crate::dispatch::scene::first_controller(e, crate::word_as(left_shape))).addr();


                        let _first = shape_size_in_range(e, left_data);
                        let left_usable = if shape_size_in_range(e, left_data) {
                            left_data
                        } else {
                            0
                        };
                        let right_data = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b230, crate::dispatch::scene::first_controller(e, crate::word_as(right_shape))).addr();
                        let right_usable = if shape_size_in_range(e, right_data) {
                            right_data
                        } else {
                            0
                        };
                        if left_usable != 0 && right_usable != 0 {
                            let held =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture));
                            e.vcall(left_usable, 0xfc, &args![0u32, held]);
                            let held =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture));
                            e.vcall(right_usable, 0xfc, &args![0u32, held]);
                            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(texture)));
                            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(path)));
                            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(right)));
                            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(left)));
                            return;
                        }
                    }
                    let memory = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0x30u32));
                    let property = if memory != 0 {
                        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_aa40, crate::nimain::texturing_property::construct(e, crate::word_as(memory)); registers memory).u32()
                    } else {
                        0
                    };
                    let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, texture));
                    engine_core::typed_call!(crate::scripts::FAMILY, 0x005b_8fc0, crate::scripts::streams::set_base_map_texture(e, crate::word_as(property), crate::word_as(held)));
                    engine_core::typed_call!(crate::forms::FAMILY, 0x004f_3200, crate::forms::region::set_base_clamp_mode(e, crate::word_as(property), 3u32));
                    {let parameters=args![Ptr::<()>::new(property), 2]; e.inline_helper().call(0x0060_aeb0,&parameters);};
                    for pointer in [left, right] {
                        let node =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
                        if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00a5_9d30, crate::cell_refs::scenegraph::get_property(e, crate::word_as(node), crate::word_as(5u32))) != 0 {
                            let node =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
                            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b230, crate::nimain::av_object::remove_property_discard(e, crate::word_as(node), crate::word_as(5u32)); registers node, 5u32);
                        }
                        let node =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_9410, crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(e, crate::word_as(node), crate::word_as(property)); registers node, property);
                    }
                }
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(texture)));
                engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(path)));
            }
            let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x1c4));
            for (eye_name, fixed) in [(0x0104_aac0u32, name_left), (0x0104_aab0u32, name_right)] {
                let head = if eye_name == 0x0104_aac0 {
                    head
                } else {
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x1c4))
                };
                let name = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_8170, crate::cell_refs::methods::fixed_string_construct(e, crate::word_as(fixed), crate::word_as(eye_name))).addr();
                let node = e.vcall(head, 0x9c, &args![name]).u32();
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_81b0, crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(fixed)));
                if node != 0 {
                    engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(node), crate::word_as(0u32), crate::word_as(0u32)); words node, 0u32, 0u32);
                }
            }
        }
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(right)));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(left)));
    });
}

// Typed from 0060af90
pub fn tesnpc_build_default_model_list(
    e: &mut Engine,
    this: Ptr<TESNPC>,
    biped_models: u8,
    extra_model: u8,
) -> Ptr {
    let base = this.addr();
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 8u32)
    )
    .addr();
    let list = if memory != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(memory))
        )
        .addr()
    } else {
        0
    };
    if biped_models != 0 {
        let mut slot_two = 0u32;
        let sex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(this))
        ))
        .u32();
        e.with_stack(0x58, |e, frame| {
            let models = frame.addr();
            let cell = frame.addr() + 0x50;
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(models),
                    crate::word_as(0u32),
                    0x50u32
                )
            );
            for slot in 0..0x14i32 {
                let item = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_29c0,
                    crate::forms::actor_inventory::best_container_armor(
                        e,
                        crate::word_as(base + COMPONENT_CONTAINER),
                        crate::word_as(this),
                        crate::word_as(slot)
                    )
                ))
                .u32();
                if item == 0 {
                    continue;
                }
                if slot_two != 0
                    && engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_0af0,
                        crate::forms::biped::fills_slot(
                            e,
                            crate::word_as(slot_two),
                            crate::word_as(slot),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    )
                {
                    continue;
                }
                let entry = models + slot as u32 * 4;
                if e.mem.u32(entry) != 0 {
                    continue;
                }
                e.mem
                    .set_u32(entry, if item != 0 { item + 0x70 } else { 0 });
                if e.mem.u32(entry) != 0 {
                    let model = e.mem.u32(entry);
                    let found = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_11e0,
                        crate::forms::component_queries::tes_biped_model_form_get_biped_model(
                            e,
                            crate::word_as(model),
                            crate::word_as(sex)
                        )
                    ))
                    .u32();
                    e.mem.set_u32(cell, found);
                    if found != 0 {
                        crate::forms::unplaced_a_005::prepend(e, list, cell);
                    }
                }
                if slot == 2 {
                    slot_two = e.mem.u32(entry);
                }
            }
        });
    }
    if extra_model != 0 {
        let source = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_2910,
            crate::forms::actor_inventory::best_container_weapon(
                e,
                crate::word_as(base + COMPONENT_CONTAINER),
                crate::word_as(this)
            )
        ))
        .u32();
        if source != 0 {
            let object = if source != 0 { source + 0x3c } else { 0 };
            if object != 0 {
                let model = e.vcall(object, 0x14, &args![]).u32();
                if model != 0 {
                    e.with_stack(4, |e, cell| {
                        e.mem.set_u32(cell.addr(), model);
                        crate::forms::unplaced_a_005::prepend(e, list, cell);
                    });
                }
            }
        }
    }
    Ptr::new(list)
}
enum Speaker {
    Target,

    Npc,
}
struct Activation {
    this: Ptr<TESNPC>,

    target_ref: u32,
    activator_ref: u32,
    item: u32,
    count: u32,

    activator: u32,
    target: u32,

    target_process: u32,
    activator_state: u32,
    target_state: u32,

    buffer: u32,
    flag: u32,
}
impl Activation {
    fn player(e: &Engine) -> u32 {
        e.global::<u32>(PLAYER_SINGLETON)
    }

    fn package(e: &mut Engine, actor: u32) -> u32 {
        engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(actor))
        )
    }

    fn message(&self, e: &mut Engine, setting: u32, speaker: Speaker, icon: u32) {
        let text = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        );
        let name = match speaker {
            Speaker::Target => engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(self.target))
            ),
            Speaker::Npc => engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(self.this.addr() + COMPONENT_FULL_NAME)
                )
            ),
        };
        e.call(SPRINTF, &args![self.buffer, FORMAT_TWO_STRINGS, name, text]);
        let time = e.mem.u32(MESSAGE_TIME);
        e.call(
            0x0070_52f0,
            &args![self.buffer, 0u32, icon, 0u32, time, 0u32],
        );
    }

    fn queue_menu(&self, e: &mut Engine, menu: u32, reference: u32, a: u32, b: u32, c: u32) {
        engine_core::typed_call!(crate::interface::FAMILY, 0x0070_9470, crate::interface::interface_cpp_p2::interface_queue_menu_create(e, crate::word_as(menu), crate::word_as(reference), crate::word_as(a), crate::word_as(b), crate::word_as(c)); words menu, reference, a, b, c; unused 0u32);
    }

    fn start(&self, e: &mut Engine) -> bool {
        let player = Self::player(e);
        let t = self.target;
        if t == player && e.mem.u8(player + 0x20c) != 0 {
            if e.vcall(t, 0x304, &args![]).bool()
                && engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008a_61b0,
                    crate::ai::actor_alert::is_alarmed(e, crate::word_as(t))
                )
            {
                let hour = engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0086_7da0,
                    crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR))
                );
                let one = e.global::<f64>(NPC_ONE_DOUBLE);
                let earlier = to_float(f64::from(hour) - one);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0069_3d50,
                    crate::dispatch::refs::set_hour(
                        e,
                        crate::word_as(self.target_process),
                        crate::word_as(earlier)
                    )
                );
            }
            return false;
        }
        if e.vcall(t, 0x22c, &args![0u32]).bool()
            && engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004f_8960,
                crate::dispatch::refs::word_108(e, crate::word_as(t))
            ) != 6
        {
            return self.companion_menu(e);
        }
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7bd0,
            crate::cell_refs::methods::extradataobjects_test_reference_kind(e, crate::word_as(t))
        ) || e.vcall(t, 0x230, &args![]).bool()
            || engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004f_8960,
                crate::dispatch::refs::word_108(e, crate::word_as(t))
            ) == 6
        {
            self.message(e, 0x011d_210c, Speaker::Target, ICON_SURPRISED);
            return false;
        }
        if !engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008a_6650, crate::ai_queries::queries::is_fleeing(e, crate::word_as(t), 0u8); words t, 0u32)
        {
            return self.companion_menu(e);
        }
        let combat_target = e.vcall(t, 0x428, &args![]).u32();
        if combat_target != 0
            && engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_fa10,
                crate::ai::methods::combat_controller_is_actora_combat_target(
                    e,
                    crate::word_as(combat_target),
                    crate::word_as(player)
                )
            )
            && !engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0089_4d60,
                crate::ai::actor_steps::is_blocking(e, crate::word_as(player))
            )
        {
            return self.companion_menu(e);
        }
        self.message(e, 0x011d_2538, Speaker::Target, ICON_SAD);
        false
    }

    fn companion_menu(&self, e: &mut Engine) -> bool {
        let player = Self::player(e);
        let (a, t) = (self.activator, self.target);

        let teammate = match e.site(0x0060_7c8e, &[t]) {
            Some(answer) => answer & 0xff != 0,
            None => {
                (engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0056_6950,
                    crate::ai::movement::force_next_update(e, crate::word_as(t))
                ) != 0)
            }
        };
        if teammate && self.activator_ref == player {
            if engine_core::typed_call!(crate::interface::FAMILY, 0x0075_4d90, crate::interface::companion_wheel_menu::companion_wheel_menu_get_should_companion_wheel_open(e, crate::word_as(t))) {
                self.queue_menu(e, 8, self.target_ref, 0, 0, 0);
            }
            return false;
        }
        if a == 0 {
            return false;
        }
        let owner = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(a))
        );
        let package_extra = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_cb10,
            crate::extra_data::packages::package(e, crate::word_as(owner))
        );
        if a != player
            && package_extra != 0
            && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package_extra))
            ))
            .u32()
                == 0xf
        {
            let target_extras = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(t)
                )
            );
            let package_target = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0041_cb70,
                crate::dispatch::extra::package_target(e, crate::word_as(target_extras))
            );
            let extras = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(a)
                )
            );
            engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_c930, crate::extra_data::packages::set_package(e, crate::word_as(extras), crate::word_as(package_extra), crate::word_as(4u32), crate::word_as(package_target), 1u8, 1u8, 0u8); words extras, package_extra, 4u32, package_target, 1u32, 1u32, 0u32);
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_0f90,
                crate::forms::package::once_per_day(e, crate::word_as(package_extra))
            ) {
                let day = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0086_7d60,
                    crate::ai::middle_low_process::calendar_day(e, crate::word_as(CALENDAR))
                ))
                .u8();
                e.vcall(a, 0x28c, &args![package_extra, day as u32]);
            }
            let process = process_of(e, t);
            e.vcall(process, 0x5a0, &args![a, package_extra]);
            e.vcall(t, 0x48, &args![0x8000_0000u32]);
        }
        if a != player && process_of(e, a) != 0 {
            let process = process_of(e, a);
            e.vcall(process, 0x4ec, &args![1u32]);
        }
        if (engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0049_3bb0,
            crate::ai_queries::queries::byte_at_104(e, crate::word_as(t))
        ) != 0)
            && a == player
            && (engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0056_6950,
                crate::ai::movement::force_next_update(e, crate::word_as(t))
            ) != 0)
        {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009c_8950,
                crate::ai::vats::vats_quit_vats_playback(
                    e,
                    crate::word_as(VATS_OBJECT),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            self.queue_menu(e, 4, t, 0, 0, 1);
            return true;
        }
        if (engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0049_3bb0,
            crate::ai_queries::queries::byte_at_104(e, crate::word_as(t))
        ) != 0)
            && !e.vcall(t, 0x230, &args![]).bool()
        {
            return self.check_combat_target(e);
        }
        if a == player
            && e.vcall(t, 0x214, &args![]).u32() != 0
            && e.vcall(t, 0x214, &args![]).u32() != 9
            && e.vcall(t, 0x214, &args![]).u32() != 4
        {
            let process = process_of(e, t);
            let record = e.vcall(process, 0x4d4, &args![]).u32();
            if record == 0 {
                return self.check_combat_target(e);
            }
            let process = process_of(e, t);
            let record = e.vcall(process, 0x4d4, &args![]).u32();
            if e.mem.u8(record + 0xe) <= 0x13 {
                return self.check_combat_target(e);
            }
        }
        self.defenceless_target(e)
    }

    fn defenceless_target(&self, e: &mut Engine) -> bool {
        let player = Self::player(e);
        let (a, t) = (self.activator, self.target);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_8d80,
            crate::forms::methods::tesnpc_test_limit(e, crate::word_as(Ptr::<()>::new(t)))
        ) {
            return false;
        }
        if e.vcall(t, 0x22c, &args![0u32]).bool() {
            return self.handle_owned_item(e);
        }
        e.mem.set_u32(self.flag, 0);
        let skip = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7bf0,
            crate::cell_refs::methods::extradataobjects_test_reference_kind_2(e, crate::word_as(t))
        ) || e.vcall(t, 0x234, &args![]).bool();
        if !skip {
            if a != player
                && engine_core::typed_call!(crate::ai::FAMILY, 0x008b_06d0, crate::ai::actor_reactions::should_attack_actor(e, crate::word_as(a), crate::word_as(t), false, crate::word_as(self.flag), false); words a, t, 0u32, self.flag, 0u32)
            {
                let process = process_of(e, a);
                if e.vcall(
                    process,
                    0x33c,
                    &args![a, t, 0u32, 1u32, 0u32, 0u32, 0u32, 1u32, 0u32, 0u32, 0u32, 1u32, 0u32],
                )
                .bool()
                {
                    return true;
                }
                return self.check_essential_target(e);
            }
            if !e.vcall(t, 0x304, &args![]).bool()
                && engine_core::typed_call!(crate::ai::FAMILY, 0x008b_06d0, crate::ai::actor_reactions::should_attack_actor(e, crate::word_as(t), crate::word_as(a), false, crate::word_as(self.flag), false); words t, a, 0u32, self.flag, 0u32)
                && !engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0049_97b0,
                    crate::game_update::readers::is_walking(e, crate::word_as(a))
                )
            {
                let process = process_of(e, t);
                if e.vcall(
                    process,
                    0x33c,
                    &args![t, a, 1u32, 1u32, 0u32, 0u32, 0u32, 1u32, 0u32, 0u32, 0u32, 1u32, 0u32],
                )
                .bool()
                {
                    return true;
                }
            }
        }
        self.check_essential_target(e)
    }

    fn check_essential_target(&self, e: &mut Engine) -> bool {
        let player = Self::player(e);
        let (a, t) = (self.activator, self.target);
        if a == player
            && e.vcall(t, 0x230, &args![]).bool()
            && engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0087_f3d0,
                crate::ai::actor_core_values::get_essential(e, crate::word_as(t))
            )
        {
            return false;
        }
        if a != player {
            if t != player {
                return self.hand_over_item(e);
            }
            let package = Self::package(e, a);
            if !engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_8610,
                crate::forms::package::is_interrupt_package(e, crate::word_as(package))
            ) {
                let package = Self::package(e, a);
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0041_ca90,
                    crate::ai_queries::queries::package_type(e, crate::word_as(package))
                ))
                .u32()
                    != 0
                {
                    let package = Self::package(e, a);
                    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::ai_queries::FAMILY,
                        0x0041_ca90,
                        crate::ai_queries::queries::package_type(e, crate::word_as(package))
                    ))
                    .u32()
                        != 9
                    {
                        return self.hand_over_item(e);
                    }
                }
            }
        }
        self.check_dialogue_refusals(e)
    }

    fn check_dialogue_refusals(&self, e: &mut Engine) -> bool {
        let player = Self::player(e);
        let (a, t) = (self.activator, self.target);
        if a != player {
            return self.find_topic(e);
        }
        if !e.vcall(t, 0x230, &args![]).bool() {
            if !engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0049_97b0,
                crate::game_update::readers::is_walking(e, crate::word_as(player))
            ) {
                return self.find_topic(e);
            }
            if (engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0056_6950,
                crate::ai::movement::force_next_update(e, crate::word_as(t))
            ) != 0)
            {
                return self.find_topic(e);
            }
        }
        if (engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008a_ce90,
            crate::ai::actor_life_state::is_ghost(e, crate::word_as(t))
        ) != 0)
        {
            return self.find_topic(e);
        }
        if !e.vcall(t, 0x230, &args![]).bool() {
            let process = process_of(e, t);
            if e.vcall(process, 0x110, &args![]).bool() {
                self.message(e, 0x011d_2394, Speaker::Target, ICON_SAD);
                return false;
            }
        }
        self.queue_menu(e, 1, self.target_ref, 0, 0, 2);
        true
    }

    fn find_topic(&self, e: &mut Engine) -> bool {
        let player = Self::player(e);
        let (a, t) = (self.activator, self.target);
        let mut topic = 0;
        let mut wants_topic = a == player;
        if !wants_topic {
            let process = process_of(e, a);
            wants_topic = e.vcall(process, 0x604, &args![]).bool();
        }
        if wants_topic {
            topic = engine_core::typed_call!(crate::forms::FAMILY, 0x0061_a2d0, crate::forms::record_values::tes_topic_get_topic(e, crate::word_as(0u32), crate::word_as(0u32)); registers 0u32, 0u32).u32();
        }
        let mut dialogue = 0;
        if topic != 0 {
            if a == player {
                dialogue = e
                    .call(0x0061_b320, &args![topic, t, player, 0u32, 0u32, 0u32])
                    .u32();
            } else {
                let process = process_of(e, a);
                if e.vcall(process, 0x604, &args![]).bool() {
                    dialogue = e
                        .call(0x0061_b320, &args![topic, a, player, 0u32, 0u32, 0u32])
                        .u32();
                }
            }
        }
        if dialogue != 0 {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, dialogue));
            if engine_core::typed_call!(crate::forms::FAMILY, 0x0061_9df0, crate::forms::unplaced_a_006::topic_flag_bit_0(e, crate::word_as(id)); registers id).bool()
                && engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0083_c7b0,
                    crate::interface::dialogue_item::dialogue_item_first_response(
                        e,
                        crate::word_as(dialogue)
                    )
                )
                && !engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x0083_c7e0,
                    crate::interface::dialogue_item::dialogue_item_next_response(
                        e,
                        crate::word_as(dialogue)
                    )
                )
            {
                if e.vcall(t, 0x214, &args![]).u32() == 9 {
                    let process = process_of(e, t);
                    e.vcall(process, 0x600, &args![1u32]);
                    e.vcall(t, 0x418, &args![]);
                    return true;
                }

                if t == player {
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_b7c0, crate::cell_refs::scene_effects::actor_process_check(e, crate::word_as(a), crate::word_as(topic), crate::word_as(0u32), crate::word_as(0u32)); registers a, topic, 0u32, 0u32);
                } else {
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_b7c0, crate::cell_refs::scene_effects::actor_process_check(e, crate::word_as(t), crate::word_as(topic), crate::word_as(0u32), crate::word_as(0u32)); registers t, topic, 0u32, 0u32);
                }
                return self.finish_dialogue(e, dialogue);
            }
        }
        self.start_conversation(e, dialogue)
    }

    fn finish_dialogue(&self, e: &mut Engine, dialogue: u32) -> bool {
        if dialogue != 0 {
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005c_90d0,
                crate::scripts::dialogue::dialogue_item_scalar_deleting_destructor(
                    e,
                    crate::word_as(dialogue),
                    1u32
                )
            );
        }
        true
    }

    fn start_conversation(&self, e: &mut Engine, dialogue: u32) -> bool {
        let player = Self::player(e);
        let (a, t, tp) = (self.activator, self.target, self.target_process);
        let process = process_of(e, t);
        if e.vcall(process, 0x4d4, &args![]).u32() != 0 {
            let process = process_of(e, t);
            let record = e.vcall(process, 0x4d4, &args![]).u32();
            if e.mem.u8(record + 0xe) > 0x13 {
                let process = process_of(e, t);
                e.vcall(process, 0x614, &args![0x200u32]);
            }
        }
        if e.vcall(t, 0x214, &args![]).u32() == 0 {
            face_actor_towards(e, a, t);
        }
        let mut menu_data = 0u32;
        if a == player {
            if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008b_3bb0,
                crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(t))
            ))
            .bool()
                && !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008b_3c30,
                    crate::ai::actor_pathing::is_rotating(e, crate::word_as(t))
                ))
                .bool()
            {
                let process = process_of(e, t);
                e.vcall(process, 0x294, &args![t]);
            }
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008a_8e50,
                crate::ai::actor_ammo::stop_attack(e, crate::word_as(a))
            );
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008a_8e50,
                crate::ai::actor_ammo::stop_attack(e, crate::word_as(t))
            );
            let package = Self::package(e, a);
            let cast = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(package),
                    0u32,
                    crate::word_as(TYPE_TES_PACKAGE),
                    crate::word_as(TYPE_DIALOGUE_PACKAGE),
                    0u32
                )
            );
            if cast != 0 {
                menu_data = e.mem.u32(cast + 0x8c);
            }
            if e.vcall(t, 0x2c8, &args![]).u32() == player
                && self.target_state != 0
                && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0041_ca90,
                    crate::ai_queries::queries::package_type(e, crate::word_as(self.target_state))
                ))
                .u32()
                    == 0
            {
                let mut reached = false;
                if engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_d8a0,
                    crate::extra_data::packages::package_time_stamp(
                        e,
                        crate::word_as(self.target_state)
                    )
                ) != 0
                {
                    let list = engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_d8a0,
                        crate::extra_data::packages::package_time_stamp(
                            e,
                            crate::word_as(self.target_state)
                        )
                    );
                    if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list)) == 0 {
                        e.vcall(tp, 0x288, &args![a, 2u32]);
                        reached = true;
                    }
                }
                if !reached {
                    e.vcall(tp, 0x288, &args![t, 1u32]);
                }
            }
            let audio = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            );
            engine_core::typed_call!(
                crate::audio::FAMILY,
                0x00ad_8780,
                crate::audio::bsaudio::bs_audio_end_all_sounds_of_type(
                    e,
                    crate::word_as(audio),
                    4u32
                )
            );
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0081_5b00,
                crate::magic::magic_caster::magic_caster_interrupt_cast(
                    e,
                    crate::word_as(t + 0x88)
                )
            );
            if e.vcall(t, 0x214, &args![]).u32() != 9 {
                let mut subject = a;
                if subject == player {
                    subject = t;
                }
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x009c_8950,
                    crate::ai::vats::vats_quit_vats_playback(
                        e,
                        crate::word_as(VATS_OBJECT),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
                self.queue_menu(e, 4, subject, menu_data, 0, 1);
            } else {
                let process = process_of(e, t);
                e.vcall(process, 0x600, &args![1u32]);
                e.vcall(t, 0x418, &args![]);
            }
        } else if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_2640,
            crate::interface::interface_cpp::interface_get_menu_mode_type(e)
        ) != 0x3f1
        {
            let player_process = process_of(e, player);
            if !e.vcall(player_process, 0x3fc, &args![a]).bool() {
                return false;
            }
            let audio = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            );
            engine_core::typed_call!(
                crate::audio::FAMILY,
                0x00ad_8780,
                crate::audio::bsaudio::bs_audio_end_all_sounds_of_type(
                    e,
                    crate::word_as(audio),
                    4u32
                )
            );
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008a_8e50,
                crate::ai::actor_ammo::stop_attack(e, crate::word_as(a))
            );
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008a_8e50,
                crate::ai::actor_ammo::stop_attack(e, crate::word_as(t))
            );
            if !(engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0049_3bb0,
                crate::ai_queries::queries::byte_at_104(e, crate::word_as(a))
            ) != 0)
            {
                let package = Self::package(e, a);
                let cast = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_43fb,
                    crate::crt::rtti::rt_dyn_cast(
                        e,
                        crate::word_as(package),
                        0u32,
                        crate::word_as(TYPE_TES_PACKAGE),
                        crate::word_as(TYPE_DIALOGUE_PACKAGE),
                        0u32
                    )
                );
                if cast != 0 {
                    menu_data = e.mem.u32(cast + 0x8c);
                }
            }
            let mut set_one = true;
            if engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_d8a0,
                crate::extra_data::packages::package_time_stamp(
                    e,
                    crate::word_as(self.activator_state)
                )
            ) != 0
            {
                let list = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_d8a0,
                    crate::extra_data::packages::package_time_stamp(
                        e,
                        crate::word_as(self.activator_state)
                    )
                );
                if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list)) == 0 {
                    let process = process_of(e, a);
                    e.vcall(process, 0x288, &args![a, 2u32]);
                    set_one = false;
                }
            }
            if set_one {
                let process = process_of(e, a);
                e.vcall(process, 0x288, &args![a, 1u32]);
            }
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0081_5b00,
                crate::magic::magic_caster::magic_caster_interrupt_cast(
                    e,
                    crate::word_as(t + 0x88)
                )
            );
            if t == player {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008a_7a90,
                    crate::ai::actor_ammo::reset_animation_groups(e, crate::word_as(t))
                );
            } else {
                let process = process_of(e, t);
                e.vcall(process, 0x614, &args![0x400u32]);
            }
            if a == player {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008a_7a90,
                    crate::ai::actor_ammo::reset_animation_groups(e, crate::word_as(a))
                );
            } else {
                let process = process_of(e, a);
                e.vcall(process, 0x614, &args![0x400u32]);
            }
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009c_8950,
                crate::ai::vats::vats_quit_vats_playback(
                    e,
                    crate::word_as(VATS_OBJECT),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            let mut subject = a;
            if subject == player {
                subject = t;
            }
            self.queue_menu(e, 4, subject, menu_data, 0, 1);
        }
        self.finish_dialogue(e, dialogue)
    }

    fn hand_over_item(&self, e: &mut Engine) -> bool {
        let player = Self::player(e);
        let (a, t, tp) = (self.activator, self.target, self.target_process);
        if self.item != 0 {
            let npc_item = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(self.item),
                    0u32,
                    crate::word_as(NPC_TYPE_TES_BOUND_OBJECT),
                    crate::word_as(NPC_TYPE_TES_NPC),
                    0u32
                )
            );
            if npc_item == 0 {
                e.vcall(
                    t,
                    0x17c,
                    &args![self.item, 0u32, self.count, 1u32, 0u32, a, 0u32, 0u32, 1u32, 0u32],
                );
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008c_00e0,
                    crate::ai::actor_p7::alarm_crime_1(
                        e,
                        crate::word_as(a),
                        crate::word_as(t),
                        crate::word_as(self.item),
                        crate::word_as(self.count)
                    )
                );
                return true;
            }
        }
        let package = Self::package(e, a);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        ))
        .u32()
            == 2
        {
            let process = process_of(e, a);
            e.vcall(process, 0x288, &args![a, 2u32]);
            return true;
        }
        let package = Self::package(e, a);
        if package != 0 {
            let package = Self::package(e, a);
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            ))
            .u32()
                != 1
            {
                let process = process_of(e, a);
                e.vcall(process, 0x288, &args![a, 1u32]);
            }
        }
        if t == player {
            return true;
        }
        if t != a {
            let package = Self::package(e, t);
            if package != 0 {
                let package = Self::package(e, t);
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0041_ca90,
                    crate::ai_queries::queries::package_type(e, crate::word_as(package))
                ))
                .u32()
                    != 1
                {
                    let package = Self::package(e, t);
                    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::ai_queries::FAMILY,
                        0x0041_ca90,
                        crate::ai_queries::queries::package_type(e, crate::word_as(package))
                    ))
                    .u32()
                        != 2
                    {
                        e.vcall(tp, 0x288, &args![t, 1u32]);
                    }
                }
            }
        }
        if t != a && e.vcall(t, 0x214, &args![]).u32() == 0 {
            if engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0093_36c0,
                crate::ai::mobile_object::is_in_dialogue(e, crate::word_as(a))
            ) {
                let package = Self::package(e, a);
                if !(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0067_2800,
                    crate::forms::package::dialogue_no_headtrack(e, crate::word_as(package))
                ) != 0)
                    && !(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0067_27b0,
                        crate::forms::package::dialogue_do_not_control_target(
                            e,
                            crate::word_as(package)
                        )
                    ) != 0)
                {
                    face_actor_towards(e, a, t);
                }
            } else {
                face_actor_towards(e, a, t);
            }
        }
        if !engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_36c0,
            crate::ai::mobile_object::is_in_dialogue(e, crate::word_as(a))
        ) && e.vcall(a, 0x218, &args![]).bool()
            && e.vcall(t, 0x218, &args![]).bool()
        {
            let process = process_of(e, a);
            e.vcall(process, 0x288, &args![a, 1u32]);
            if e.vcall(
                a,
                0x280,
                &args![t, 0u32, 0u32, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32],
            )
            .bool()
            {
                let process = process_of(e, a);
                e.vcall(process, 0x288, &args![a, 2u32]);
                e.vcall(tp, 0x288, &args![t, 2u32]);
            }
        }
        true
    }

    fn handle_owned_item(&self, e: &mut Engine) -> bool {
        let player = Self::player(e);
        let a = self.activator;
        if a == player {
            self.queue_menu(e, 1, self.target_ref, 0, 0, 1);
            return true;
        }
        if self.item != 0 {
            let npc_item = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(self.item),
                    0u32,
                    crate::word_as(NPC_TYPE_TES_BOUND_OBJECT),
                    crate::word_as(NPC_TYPE_TES_NPC),
                    0u32
                )
            );
            if npc_item == 0 {
                e.vcall(
                    self.target_ref,
                    0x17c,
                    &args![self.item, 0u32, self.count, 0u32, 0u32, a, 0u32, 0u32, 1u32, 0u32],
                );
            }
        }
        true
    }

    fn check_combat_target(&self, e: &mut Engine) -> bool {
        let player = Self::player(e);
        let (a, t) = (self.activator, self.target);
        if t != 0 && e.vcall(t, 0x428, &args![]).u32() != 0 && a == player {
            let combat_target = e.vcall(t, 0x428, &args![]).u32();
            if engine_core::typed_call!(
                crate::draw::FAMILY,
                0x0047_c850,
                crate::draw::shapes::answers_false(e, crate::word_as(combat_target))
            ) {
                self.message(e, 0x011c_f594, Speaker::Npc, 0);
                return false;
            }
        }
        true
    }
}

// Typed from 00601750
pub fn clear_npc_face(e: &mut Engine, npc: Ptr<TESNPC>) {
    let save_load: u32 = e.global(0x011d_e45c);
    if !typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, save_load)
    ) {
        let head = typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                Ptr::new(npc.addr() + TESNPC::spHeadBiped.off),
                Ptr::NULL
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x006e_5cc0,
            crate::ai::movement::ni_pointer_assign(
                e,
                Ptr::new(npc.addr() + TESNPC::spHeadSkinned.off),
                head
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                Ptr::new(npc.addr() + TESNPC::spBodyModTexture.off),
                Ptr::NULL
            )
        );
    }
    e.set(npc, TESNPC::sLastRaceFaceNum, 0xff);
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, Ptr::new(npc.addr() + TESNPC::listHeadParts.off))
    );
    let alternate = e.get(npc, TESNPC::pAlternateFaceOffsetCoord);
    if !alternate.is_null() {
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_9ff0,
            crate::scripts::control::delete_coordinate_blocks(e, alternate, 3u32)
        );
    }
    e.set(npc, TESNPC::pAlternateFaceOffsetCoord, Ptr::NULL);
}

fn race_controls(e: &mut Engine, npc: Ptr<TESNPC>) -> u32 {
    let sex = typed_call!(
        super::FAMILY,
        0x005f_0cc0,
        super::actor_base::get_sex(e, npc.addr())
    );
    let race = typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, npc.addr() + COMPONENT_RACE)
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_9fb0,
        crate::scripts::methods::tesscriptfunctions_get_offset_4(
            e,
            Ptr::new(race),
            u32::from_ne_bytes(sex.to_ne_bytes())
        )
    )
}
fn random_fraction(e: &mut Engine) -> f64 {
    typed_call!(crate::scripts::FAMILY,0x005c_5420,crate::scripts::lifecycle::tesscriptfunctions_query_random_object(e); registers ).f64()
}
fn face_limits(e: &mut Engine, value: f32, low: f32, high: f32) -> f32 {
    let bounded = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, value, low)
    );
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, bounded, high)
    )
}
fn randomize_controls(e: &mut Engine, controls: u32, row: u32, keep: bool) {
    use crate::{facegen, native::to_float};
    let read = |e: &mut Engine, column: u32| {
        to_float(typed_call!(
            facegen::FAMILY,
            0x0065_2440,
            facegen::coords::control_value(e, controls, row, column)
        ))
    };
    let first = read(e, 0);
    let second = read(e, 1);
    let new_first = if keep {
        first
    } else {
        let fraction = random_fraction(e);
        if row == 0 {
            (x87_step(fraction) * e.global::<f64>(0x0101_e2c0) + e.global::<f64>(0x0101_5a38))
                .single()
        } else {
            (x87_step(fraction) * e.global::<f64>(0x0101_db80) - e.global::<f64>(0x0101_1590))
                .single()
        }
    };
    // Row zero recomputes the difference even with its keep flag set.
    let new_second = if row == 1 && keep {
        second
    } else {
        (x87_step(f64::from(second)) - (x87_step(f64::from(first)) - f64::from(new_first))).single()
    };
    let (low, high) = if row == 0 {
        (0x0101_e580, 0x0102_243c)
    } else {
        (0x0104_a494, 0x0101_62c0)
    };
    let low = e.global::<f32>(low);
    let high = e.global::<f32>(high);
    let a = face_limits(e, new_first, low, high);
    let b = face_limits(e, new_second, low, high);
    for (column, value) in [(0u32, a), (1, b)] {
        typed_call!(
            facegen::FAMILY,
            0x0065_2470,
            facegen::coords::set_control(e, controls, row, column, value)
        );
    }
}
fn current_controls(e: &mut Engine, npc: Ptr<TESNPC>) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0060_1800,
        super::methods::race_face_offset_coord_get_p_alternate_face_offset_coord(e, npc.cast())
    )
    .addr()
}

// Typed from 00601830
pub fn randomize_npc_face(
    e: &mut Engine,
    npc: Ptr<TESNPC>,
    keep_first: u8,
    keep_second: u8,
    keep_hair: u8,
) {
    use crate::{crt, facegen};
    const NEW_MATRIX: u32 = 0x0044_9610;
    const DROP_MATRIX: u32 = 0x0044_9680;
    e.with_stack(0x80, |e, random| {
        e.with_stack(0x80, |e, blend| {
            for coord in [random, blend] {
                e.call(
                    VECTOR_CONSTRUCTOR_ITERATOR,
                    &args![coord, 0x20u32, 4u32, NEW_MATRIX, DROP_MATRIX],
                );
            }
            typed_call!(
                facegen::FAMILY,
                0x0065_21f0,
                facegen::coords::init_coordinates(e, blend.addr())
            );
            let race = race_controls(e, npc);
            let setting = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, 0x011c_b7a0u32)
            );
            let scale = e.mem.f32(setting);
            typed_call!(
                facegen::FAMILY,
                0x0065_2fc0,
                facegen::coords::controls_step(e, scale, race, random.addr())
            );
            randomize_controls(e, random.addr(), 0, keep_first != 0);
            randomize_controls(e, random.addr(), 1, keep_second != 0);
            if keep_hair == 0 {
                let length = crate::native::to_float(random_fraction(e));
                typed_call!(
                    super::FAMILY,
                    0x0060_1c10,
                    super::records::set_tesnpc_f_hair_length(e, npc.cast(), length)
                );
            }
            let race = race_controls(e, npc);
            typed_call!(
                facegen::FAMILY,
                0x0065_2e00,
                facegen::coords::difference(e, race, random.addr(), blend.addr(), 0u8)
            );
            let current = current_controls(e, npc);
            if typed_call!(
                facegen::FAMILY,
                0x0065_2900,
                facegen::coords::coordinates_differ(e, blend.addr(), current)
            ) {
                let current = current_controls(e, npc);
                typed_call!(
                    facegen::FAMILY,
                    0x0065_29a0,
                    facegen::coords::copy_coordinates(e, blend.addr(), current, 0u8, 0u8)
                );
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        Ptr::new(npc.addr() + TESNPC::spBodyModTexture.off),
                        Ptr::NULL
                    )
                );
            }
            for coord in [blend, random] {
                typed_call!(
                    crt::FAMILY,
                    0x00ec_5fce,
                    crt::runtime::eh_vector_destructor_iterator(
                        e,
                        coord,
                        0x20u32,
                        4i32,
                        DROP_MATRIX
                    )
                );
            }
        })
    });
}

fn save_face_matrix(e: &mut Engine, matrix: Ptr, tag: u32) {
    use crate::{ai, crt, env};
    let count = typed_call!(
        ai::FAMILY,
        0x0096_11e0,
        ai::actor_frame::word_at_18(e, matrix)
    );
    if count == 0 {
        return;
    }
    let bytes = count << 2;
    let buffer = super::models::allocate(e, bytes);
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, Ptr::new(buffer), 0i32, bytes)
    );
    e.with_stack(8, |e, iter| {
        for index in 0..count {
            let at = typed_call!(
                super::FAMILY,
                0x0060_b370,
                super::methods::tesnpc_construct(e, matrix, iter, index)
            );
            let element = typed_call!(
                env::FAMILY,
                0x0062_9ab0,
                env::loadedareabound::fn_00629ab0(e, at, 0i32)
            );
            e.mem.set_f32(buffer + index * 4, e.mem.f32(element.addr()));
        }
    });
    typed_call!(
        super::FAMILY,
        0x0048_5710,
        super::tesform::add_chunk_array_words(e, tag, buffer, count)
    );
    super::models::free(e, buffer);
}
fn npc_word(e: &mut Engine, tag: &[u8; 4], value: u32) {
    typed_call!(
        super::FAMILY,
        0x0048_5910,
        super::tesform::add_chunk_word(e, u32::from_le_bytes(*tag), value)
    );
}
fn npc_reference(e: &mut Engine, tag: &[u8; 4], form: u32) {
    let id = super::record_loaders::location_id(e, form);
    npc_word(e, tag, id);
}
fn swap_npc_data(e: &mut Engine, data: u32) {
    if typed_call!(
        super::FAMILY,
        0x0040_1500,
        super::fields::read_byte_order_flag(e)
    ) != 0
    {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, data)
        );
    }
}
fn save_appearance(e: &mut Engine, npc: Ptr<TESNPC>) {
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_2170,
        crate::forms::unplaced_a_006::member_at_1dc(e, crate::word_as(npc))
    );
    while node != 0 && !node_is_empty(e, node) {
        let part = node_item(e, node);
        npc_reference(e, b"PNAM", part);
        node = node_next(e, node);
    }
    let hair = |e: &mut Engine| {
        typed_call!(
            super::FAMILY,
            0x0060_3b50,
            super::components::tesnpc_query_get_sex(e, npc.cast())
        )
        .addr()
    };
    if hair(e) != 0 {
        let form = hair(e);
        npc_reference(e, b"HNAM", form);
        let length = typed_call!(
            super::FAMILY,
            0x0060_2130,
            super::records::get_tesnpc_f_hair_length(e, npc.cast())
        );
        npc_word(e, b"LNAM", length.to_bits());
    }
    let eyes = |e: &mut Engine| {
        typed_call!(
            crate::ai::FAMILY,
            0x0060_2150,
            crate::ai::actor_frame::process_animation(e, npc.cast())
        )
    };
    if eyes(e) != 0 {
        let form = eyes(e);
        npc_reference(e, b"ENAM", form);
    }
    let value = e.get(npc, TESNPC::iHairColor);
    npc_word(e, b"HCLR", value);
}

// Typed from 00601ca0
pub fn save_npc_record(e: &mut Engine, npc: Ptr<TESNPC>) {
    use super::{tesform, FAMILY};
    let base = npc.addr();
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, base));
    typed_call!(
        FAMILY,
        0x0048_7010,
        super::methods::tes_full_name_save(e, npc.byte_add(0xd0))
    );
    typed_call!(
        FAMILY,
        0x0048_91d0,
        super::components::tes_model_save(e, npc.byte_add(0xdc), 0x4c44_4f4du32, 0x5444_4f4du32)
    );
    typed_call!(
        FAMILY,
        0x0047_cac0,
        super::actor_base_data::save(e, base + 0x30)
    );
    typed_call!(
        FAMILY,
        0x0048_b830,
        super::component_parts::race_form_save(e, base + COMPONENT_RACE)
    );
    typed_call!(
        FAMILY,
        0x0048_d330,
        super::component_queries::tes_spell_list_save(e, npc.byte_add(0x7c))
    );
    typed_call!(
        FAMILY,
        0x0047_bd70,
        super::methods::tes_enchantable_form_save(e, npc.byte_add(0x70))
    );
    typed_call!(
        FAMILY,
        0x0047_7f20,
        super::impact_records::bgs_destructible_object_form_save(e, Ptr::new(base + 0x104))
    );
    let class = e.get(npc, TESNPC::pCl);
    if !class.is_null() {
        npc_reference(e, b"CNAM", class.addr());
    }
    typed_call!(FAMILY, 0x0048_5e00, tesform::save_data(e, base));
    let data = base + 0x114;
    swap_npc_data(e, data);
    typed_call!(
        FAMILY,
        0x0048_5990,
        tesform::add_chunk_data(e, 0x4d41_4e44u32, data, 0x1cu32)
    );
    swap_npc_data(e, data);
    save_appearance(e, npc);
    if e.vcall(base, 0x188, &[]).u32() != 0 {
        let style = e.vcall(base, 0x188, &[]).u32();
        npc_reference(e, b"ZNAM", style);
    }
    let value = e.get(npc, TESNPC::eBloodImpactMaterial);
    npc_word(e, b"NAM4", value);
    for (offset, tag) in [(0x134, b"FGGS"), (0x154, b"FGGA"), (0x174, b"FGTS")] {
        save_face_matrix(e, npc.byte_add(offset), u32::from_le_bytes(*tag));
    }
    let last = u32::from(e.get(npc, TESNPC::sLastRaceFaceNum));
    typed_call!(
        FAMILY,
        0x0048_5950,
        tesform::add_chunk_half(e, 0x354d_414eu32, last)
    );
    let value = e.get(npc, TESNPC::fHeight).to_bits();
    npc_word(e, b"NAM6", value);
    let value = e.get(npc, TESNPC::fWeight).to_bits();
    npc_word(e, b"NAM7", value);
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, base));
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0060_1830, randomize_npc_face(Ptr<TESNPC>, u8, u8, u8)),
        entry!(0x0060_1ca0, save_npc_record(Ptr<TESNPC>)),
        entry!(0x0060_1750, clear_npc_face(Ptr<TESNPC>)),
        entry!(
            0x0048_1700,
            tes_container_free_object_list(Ptr<TESContainer>)
        ),
        entry!(
            0x0048_1790,
            remove_item(Ptr<TESContainer>, Ptr<ContainerObject>)
        ),
        entry!(
            0x0048_17f0,
            add_record_item(Ptr<TESContainer>, Ptr) -> Ptr<ContainerObject>
        ),
        entry!(
            0x0048_18e0,
            merge_container_item(Ptr<TESContainer>, u32, i32, u32) -> Ptr<ContainerObject>
        ),
        entry!(0x0048_1bb0, tes_container_init_item(Ptr<TESContainer>, Ptr)),
        entry!(0x0048_1f30, can_hold_type(u8) -> bool),
        entry!(0x0048_21a0, give_items(Ptr<TESContainer>, Ptr, u8)),
        entry!(0x0048_2770, add_to_changes(Ptr<TESContainer>, u32, Ptr)),
        entry!(
            0x0048_2910,
            best_container_weapon(Ptr<TESContainer>, Ptr) -> u32
        ),
        entry!(
            0x0048_29c0,
            best_container_armor(Ptr<TESContainer>, Ptr, i32) -> u32
        ),
        entry!(0x004b_e930, item_change_load_game(Ptr<ItemChange>)),
        entry!(
            0x004b_ffe0,
            equip_item(Ptr<InventoryChanges>, u32, i32, u32, u32, u8, u8)
        ),
        entry!(
            0x004c_0cf0,
            unequip_item(Ptr<InventoryChanges>, u32, u32, i32, u32, u32, u8, u32, u32, u32) -> bool
        ),
        entry!(
            0x004c_1520,
            add_counted_item(Ptr<InventoryChanges>, u32, i32, u32, u32, u32)
        ),
        entry!(
            0x004c_1c90,
            add_reference(Ptr<InventoryChanges>, u32, i32, u32, u8)
        ),
        entry!(
            0x004c_29a0,
            add_object(Ptr<InventoryChanges>, u32, u32, i32)
        ),
        entry!(0x004c_3380, merge_changes(Ptr<InventoryChanges>, u32, u8)),
        entry!(
            0x004c_37d0,
            remove_items(
                Ptr<InventoryChanges>,
                u32,
                u32,
                u8,
                i32,
                u32,
                u8,
                u32,
                u32,
                u32,
                u8,
                u8,
                u32,
            ) -> u32
        ),
        entry!(
            0x004c_6f60,
            best_ammunition(Ptr<InventoryChanges>, u32, u32) -> u32
        ),
        entry!(
            0x004c_7400,
            best_weapon(Ptr<InventoryChanges>, u32, u32, i32, u8) -> u32
        ),
        entry!(
            0x004c_8220,
            best_slot_armor(Ptr<InventoryChanges>, u32, i32, u8) -> u32
        ),
        entry!(
            0x004c_8fd0,
            visible_stack_count(Ptr<InventoryChanges>, u8) -> i32
        ),
        entry!(
            0x004c_94f0,
            stack_by_index(Ptr<InventoryChanges>, i32) -> u32
        ),
        entry!(
            0x004c_a330,
            inventory_changes_get_next_oei_fast_inventory_item(Ptr<InventoryChanges>, u32) -> u32
        ),
        entry!(0x004c_bbc0, trim_loaded_stacks(Ptr<InventoryChanges>)),
        entry!(
            0x004d_26d0,
            copy_container_objects(Ptr<InventoryChanges>, Ptr<InventoryChanges>, u32, u8)
        ),
        entry!(
            0x004d_3cc0,
            inventory_changes_load_game(Ptr<InventoryChanges>)
        ),
        entry!(0x0060_3370, tesnpc_init_item(Ptr<TESNPC>)),
        entry!(0x0060_3be0, tesnpc_init_values(Ptr<TESNPC>, bool)),
        entry!(0x0060_3fc0, calculate_health(Ptr<TESNPC>, bool) -> i32),
        entry!(0x0060_40d0, calculate_fatigue(Ptr<TESNPC>, bool) -> i32),
        entry!(0x0060_4210, race_height(Ptr, i32) -> f32),
        entry!(0x0060_42d0, race_weight(Ptr, i32) -> f32),
        entry!(0x0060_46a0, tesnpc_get_voice_type(Ptr) -> Ptr),
        entry!(0x0060_4ba0, copy_template(Ptr, Ptr)),
        entry!(0x0060_56f0, rebuild_head(Ptr<TESNPC>, Ptr)),
        entry!(0x0060_5d70, tesnpc_replace_ref_model(Ptr<TESNPC>, Ptr)),
        entry!(0x0060_5e70, apply_worn_items(Ptr<TESNPC>, Ptr, Ptr, Ptr)),
        entry!(
            0x0060_5fc0,
            tesnpc_build_object_array(Ptr<TESNPC>, u32, Ptr, Ptr)
        ),
        entry!(0x0060_6050, tesnpc_init_worn(Ptr<TESNPC>, Ptr, Ptr)),
        entry!(
            0x0060_61b0,
            tesnpc_init_worn_object(Ptr<TESNPC>, Ptr, Ptr, Ptr) -> bool
        ),
        entry!(0x0060_62e0, update_face_visibility(Ptr<TESNPC>, Ptr, Ptr)),
        entry!(
            0x0060_6820,
            tesnpc_linear_face_gen_head_load(Ptr<TESNPC>, Ptr, Ptr)
        ),
        entry!(
            0x0060_7990,
            tesnpc_activate(Ptr<TESNPC>, Ptr, Ptr, u32, Ptr, u32) -> bool
        ),
        entry!(0x0060_8f00, save_npc(Ptr<TESNPC>, Ptr)),
        entry!(0x0060_9220, load_npc(Ptr<TESNPC>, Ptr)),
        entry!(0x0060_99f0, revert_npc(Ptr<TESNPC>, Ptr)),
        entry!(0x0060_9c70, legacy_face_data_size(Ptr<TESNPC>, u32) -> u16),
        entry!(0x0060_9d60, save_legacy_face_data(Ptr<TESNPC>, u32)),
        entry!(0x0060_9f60, load_legacy_face_data(Ptr<TESNPC>, Ptr)),
        entry!(0x0060_a890, refresh_first_person_model(Ptr<TESNPC>, Ptr)),
        entry!(0x0060_a950, swap_eyes(Ptr<TESNPC>, Ptr)),
        entry!(
            0x0060_af90,
            tesnpc_build_default_model_list(Ptr<TESNPC>, u8, u8) -> Ptr
        ),
    ]
}
