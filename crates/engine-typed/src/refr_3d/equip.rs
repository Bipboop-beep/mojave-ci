use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

use super::queries::{fn_00572160, fn_00572220};
use super::set_3d::tes_object_refr_get_model;
use super::{
    extra_list, get_3d, is_actor, model_loader, node_of, FAMILY, GLOBAL_DATA_HANDLER,
    GLOBAL_LOADING_OBJECT, GLOBAL_PLAYER, GLOBAL_SAVE_LOAD,
};

/// Index into the table of weapon-animation group numbers at `0118a838`
/// for the item `item`.
fn animation_type_entry(e: &mut Engine, item: u32) -> u32 {
    let index = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6390,
        crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(item))
    ))
    .u32() as i32;
    e.mem
        .u32(0x0118_a838u32.wrapping_add((index as u32).wrapping_mul(4)))
}

// Typed from 00571760
pub fn fn_00571760(e: &mut Engine, this: Ptr, item: u32) {
    let me = this.addr();
    if get_3d(e, me) == 0 {
        return;
    }
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(me))
    );
    if (engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_7750,
        crate::crt::unplaced_b_g5::strstr(e, crate::word_as(name), crate::word_as(0x0102_fdc8u32))
    ))
    .addr()
        != 0
    {
        e.call(0x005b_5e40, &args![0x0103_0e38u32]);
    }
    let mut has_effect = false;
    let mut slots = 0u32;
    let mut actor = 0u32;
    if is_actor(e, me) {
        actor = me;
    }
    let loading = e.global::<u32>(GLOBAL_LOADING_OBJECT);
    if !typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(loading))
    ) {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        if e.vcall(process, 0x454, &args![]).bool() {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(process, 0x458, &args![actor, 0u32]);
        }
    }
    let player = e.global::<u32>(GLOBAL_PLAYER);
    let mut biped = if me == player {
        typed_call!(crate::ai::FAMILY, 0x0095_0b00, crate::ai::methods::player_character_get_biped(e, crate::word_as(player), 1u8); words player, 1u32)
    } else {
        e.vcall(me, 0x1e8, &args![]).u32()
    };
    if me == e.global::<u32>(GLOBAL_PLAYER) {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
        let worn = e.vcall(process, 0x148, &args![]).u32();
        if worn != 0 {
            slots = u32::from(e.call(0x004b_d820, &args![worn]).u8());
            // the float the effect check fills (ebp-0x10), starting at 0.0
            has_effect = e.with_stack(4, |e, value| {
                { let word_0 = worn; let word_1 = 0xeu32; let word_2 = value; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_d8d0, crate::forms::component_queries::item_change_has_mod_effect_active(e, crate::word_as(word_0), crate::word_as(word_1), crate::word_as(word_2)); words word_0, word_1, word_2) }
            });
        }
        if biped != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_b750,
                crate::cell_refs::biped_anim::fn_004ab750(
                    e,
                    crate::word_as(biped),
                    crate::word_as(item),
                    crate::word_as(slots)
                )
            );
        }
        biped = typed_call!(crate::ai::FAMILY, 0x0095_0b00, crate::ai::methods::player_character_get_biped(e, crate::word_as(player), 0u8); words player, 0u32);
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_d010,
            crate::cell_refs::fields::bipedanim_test_bit_2_at_100(e, crate::word_as(item))
        ) && me == e.global::<u32>(GLOBAL_PLAYER)
            && (!typed_call!(
                crate::game_update::FAMILY,
                0x004a_d030,
                crate::game_update::readers::biped_flag_2000(e, crate::word_as(item))
            ) || has_effect)
        {
            let hook = typed_call!(
                crate::forms::FAMILY,
                0x0050_4e60,
                crate::forms::fields::member_address_at_1e8(e, crate::word_as(item))
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0070_9c20,
                crate::interface::interface_cpp_p3::fn_00709c20(e, crate::word_as(hook))
            );
        }
    } else {
        let animation = e.vcall(me, 0x1e4, &args![]).u32();
        if animation != 0 {
            let animation = e.vcall(me, 0x1e4, &args![]).u32();
            if typed_call!(
                crate::animation::FAMILY,
                0x0049_6940,
                crate::animation::helpers::manager_of(e, crate::word_as(animation))
            ) != 0
            {
                let entry = animation_type_entry(e, item);
                let group = e
                    .call(0x005f_2370, &args![0u32, entry, 0x18u32, 0u32])
                    .u16();
                let animation = e.vcall(me, 0x1e4, &args![]).u32();
                if !e
                    .call(0x0049_4710, &args![animation, u32::from(group)])
                    .bool()
                    && !e.vcall(me, 0x22c, &args![1u32]).bool()
                {
                    let entry = animation_type_entry(e, item);
                    let path = typed_call!(FAMILY, 0x0057_15d0, tes_object_refr_get_model(e, this));
                    let loader = model_loader(e);
                    let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_7330,
                        crate::cell_refs::model_requests::model_loader_build_kf_file_list(
                            e,
                            crate::word_as(loader),
                            crate::word_as(path),
                            crate::word_as(1u32),
                            crate::word_as(0u32),
                            crate::word_as(entry)
                        )
                    ; words loader, path, 1u32, 0u32, entry))
                    .u32();
                    let animation = e.vcall(me, 0x1e4, &args![]).u32();
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0049_0400,
                        crate::animation::anim_object::add_animations_from_list(
                            e,
                            crate::word_as(animation),
                            crate::word_as(list)
                        )
                    );
                }
            }
        }
    }
    // JIP LN's G93 (a fix row): the handler gives the biped the item with
    // the mod flags of the weapon an NPC holds, or answers the model part to attach.
    let jip_part = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x0057_19ed, &[me, actor, item, biped, slots])
    } else {
        None
    };
    let part = match jip_part {
        Some(part) => part,
        None if biped != 0 => {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_b750,
                crate::cell_refs::biped_anim::fn_004ab750(
                    e,
                    crate::word_as(biped),
                    crate::word_as(item),
                    crate::word_as(slots)
                )
            );
            0
        }
        // the biped part of the item is embedded at +0x3c
        None if item != 0 => item + 0x3c,
        None => 0,
    };
    if part != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_eed0,
            crate::cell_refs::biped_anim::biped_anim_load_and_attach_add_on(
                e,
                crate::word_as(item),
                crate::word_as(part),
                crate::word_as(5u32),
                crate::word_as(me),
                crate::word_as(0u32)
            )
        );
        let loading = e.global::<u32>(GLOBAL_LOADING_OBJECT);
        if !typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(loading))
        ) {
            let mut drawn = typed_call!(
                crate::ai::FAMILY,
                0x008a_16d0,
                crate::ai::actor_p3::actor_is_weapon_drawn(e, crate::word_as(actor))
            );
            if drawn == 0
                && typed_call!(
                    crate::forms::FAMILY,
                    0x0046_e8c0,
                    crate::forms::fields::tesdatahandler_test_bit_5_at_100(e, crate::word_as(item))
                )
            {
                drawn = 1;
            }
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            let animation = e.vcall(actor, 0x1e4, &args![]).u32();
            e.vcall(
                process,
                0x1cc,
                &args![u32::from(drawn), biped, animation, actor],
            );
        }
    }
    if actor != 0 {
        if biped == 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x008b_0b00,
                crate::ai::actor_reactions::reload_targets(e, crate::word_as(actor), 1u8)
            );
        }
        let node = get_3d(e, me);
        typed_call!(
            crate::ai::FAMILY,
            0x008b_0bd0,
            crate::ai::actor_reactions::init_lighting_property(
                e,
                crate::word_as(actor),
                crate::word_as(node)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x008c_4640,
            crate::ai::actor_magic::update_alpha(e, crate::word_as(actor))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0089_1190,
            crate::ai::actor_p2_items::update_weapon_condition_effects(
                e,
                crate::word_as(actor),
                1u8
            )
        );
        let list = typed_call!(
            crate::forms::FAMILY,
            0x0047_5020,
            crate::forms::bgsbipedmodellist::bgs_biped_model_list_get_form_as_biped_model_list(
                e,
                crate::word_as(item)
            )
        )
        .addr();
        if list != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            e.vcall(process, 0x468, &args![1u32]);
        }
    }
}

/// Whether the node list `list` holds an entry whose name equals the string
/// at `01030e44`.
fn list_has_named_entry(e: &mut Engine, list: u32) -> bool {
    let mut index = 0u32;
    while index
        < u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b480,
            crate::dispatch::scene::child_count(e, crate::word_as(list))
        ))
    {
        let item = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(list), crate::word_as(index))
        )
        .addr();
        if item != 0 {
            let text = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_3f40,
                crate::extra_data::records::plane_center(e, crate::word_as(item))
            );
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b1b0,
                crate::dispatch::forward::modelloader_forward(e, crate::word_as(text))
            ) != 0
            {
                let text = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_3f40,
                    crate::extra_data::records::plane_center(e, crate::word_as(item))
                );
                let text = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b1b0,
                    crate::dispatch::forward::modelloader_forward(e, crate::word_as(text))
                );
                if engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_8b20,
                    crate::dispatch::forward::forward_strcmp(
                        e,
                        crate::word_as(text),
                        0x0103_0e44u32
                    )
                ))
                .u32()
                    == 0
                {
                    return true;
                }
            }
        }
        index += 1;
    }
    false
}

/// Takes `object` out of the shadow scene node and clears its attached effects.
fn remove_from_scene(e: &mut Engine, object: u32) {
    let scene = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_b1c0,
        crate::scene_node::lists::remove_object(e, crate::word_as(scene), crate::word_as(object))
    );
    typed_call!(FAMILY, 0x0057_2160, fn_00572160(e, Ptr::new(object)));
}

// Typed from 00571b50
pub fn tes_object_refr_remove_weapon(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    if get_3d(e, me) == 0 {
        return;
    }
    let mut worn_form = 0u32;
    let extra = extra_list(e, me);
    let changes = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8520,
        crate::extra_data::access::container_changes(e, crate::word_as(extra))
    );
    if changes != 0 {
        let entry = engine_core::typed_call!(crate::forms::FAMILY, 0x004c_8c10, crate::forms::inventory_stacks::worn_item_at_slot(e, crate::word_as(changes), crate::word_as(5u32), 0u8); words changes, 5u32, 0u32);
        if entry != 0 {
            worn_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_59e0,
                crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                    e,
                    crate::word_as(entry),
                    1u32
                )
            );
        }
    }
    let player = e.global::<u32>(GLOBAL_PLAYER);
    let mut biped;
    if me == player {
        if (typed_call!(
            crate::ai::FAMILY,
            0x008b_bc10,
            crate::ai::actor_p6::iron_sights(e, crate::word_as(player))
        ) != 0)
            && typed_call!(
                crate::game_update::FAMILY,
                0x0057_21e0,
                crate::game_update::readers::temporary_view(e, player)
            )
        {
            typed_call!(
                crate::ai::FAMILY,
                0x008b_b650,
                crate::ai::actor_p6::set_iron_sights(e, crate::word_as(player), 0u8, 0u8, 0u8)
            );
        }
        biped = typed_call!(crate::ai::FAMILY, 0x0095_0b00, crate::ai::methods::player_character_get_biped(e, crate::word_as(player), 1u8); words player, 1u32);
    } else {
        biped = e.vcall(me, 0x1e8, &args![]).u32();
    }
    let mut actor = 0u32;
    if is_actor(e, me) {
        actor = me;
    }
    if me == e.global::<u32>(GLOBAL_PLAYER) {
        biped = typed_call!(crate::ai::FAMILY, 0x0095_0b00, crate::ai::methods::player_character_get_biped(e, crate::word_as(player), 1u8); words player, 1u32);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009c_8950,
            crate::ai::vats::vats_quit_vats_playback(
                e,
                crate::word_as(0x011f_2250u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
        if biped != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_b5b0,
                crate::cell_refs::reference_queries::biped_anim_remove_biped_weapon(
                    e,
                    crate::word_as(biped)
                )
            );
        }
        biped = typed_call!(crate::ai::FAMILY, 0x0095_0b00, crate::ai::methods::player_character_get_biped(e, crate::word_as(player), 0u8); words player, 0u32);
        if (typed_call!(
            crate::ai::FAMILY,
            0x008b_bc10,
            crate::ai::actor_p6::iron_sights(e, crate::word_as(player))
        ) != 0)
        {
            typed_call!(
                crate::interface::FAMILY,
                0x0070_9c40,
                crate::interface::interface_cpp_p3::interface_set_gun_scope_visible(e, 0u8)
            );
        }
        typed_call!(
            crate::interface::FAMILY,
            0x0070_9ca0,
            crate::interface::interface_cpp_p3::fn_00709ca0(e)
        );
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    if biped != 0 {
        typed_call!(FAMILY, 0x0057_2220, fn_00572220(e, 1));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_b5b0,
            crate::cell_refs::reference_queries::biped_anim_remove_biped_weapon(
                e,
                crate::word_as(biped)
            )
        );
        typed_call!(FAMILY, 0x0057_2220, fn_00572220(e, 0));
    } else {
        let mut weapon_found = false;
        let node = node_of(e, me);
        let backpack = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(node),
                engine_core::Ptr::new(0x0101_f5cc)
            )
        )
        .addr();
        if backpack != 0 {
            let parent = e.call(super::NODE_PARENT, &args![backpack]).u32();
            e.vcall(parent, 0xe8, &args![backpack]);
        }
        if process != 0 {
            let held = e.vcall(process, 0x1a0, &args![0u32]).u32();
            weapon_found = held != 0
                && typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_3470,
                    crate::dispatch::scene::esize_of_children(e, crate::word_as(held))
                ) != 0;
            if !weapon_found {
                let list = e.vcall(process, 0x1a4, &args![0u32]).u32();
                let mut found = false;
                if list != 0 {
                    found = list_has_named_entry(e, list);
                }
                if found {
                    weapon_found = list != 0
                        && typed_call!(
                            crate::dispatch::FAMILY,
                            0x0045_3470,
                            crate::dispatch::scene::esize_of_children(e, crate::word_as(list))
                        ) != 0;
                }
                if !weapon_found {
                    let node = node_of(e, me);
                    if node != 0 {
                        let weapon = typed_call!(
                            crate::dispatch::FAMILY,
                            0x004a_ae30,
                            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                                e,
                                crate::word_as(node),
                                engine_core::Ptr::new(0x0101_3be8)
                            )
                        )
                        .addr();
                        if weapon != 0 {
                            weapon_found = true;
                        }
                    }
                }
            }
        }
        if worn_form != 0 {
            // the TESModel part of the worn form is embedded at +0x3c
            let model = worn_form + 0x3c;
            if weapon_found {
                let path = e.vcall(model, 0x14, &args![]).u32();
                let loader = model_loader(e);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_a5e0,
                    crate::cell_refs::tes_p2::fn_0045a5e0(
                        e,
                        crate::word_as(loader),
                        crate::word_as(path)
                    )
                );
            }
        }
    }
    if process != 0 {
        let held = e.vcall(process, 0x1a0, &args![0u32]).u32();
        if held != 0 {
            let scene = typed_call!(
                crate::multibound::FAMILY,
                0x0045_0b80,
                crate::multibound::getters::shadow_scene_node(e, 0u32)
            );
            typed_call!(
                crate::scene_node::FAMILY,
                0x00b5_b1c0,
                crate::scene_node::lists::remove_object(
                    e,
                    crate::word_as(scene),
                    crate::word_as(held)
                )
            );
            let skip = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
                e.site(0x0057_1f65, &[held]).is_some()
            } else {
                false
            };
            if !skip {
                typed_call!(FAMILY, 0x0057_2160, fn_00572160(e, Ptr::new(held)));
            }
        }
        if e.vcall(me, 0x21c, &args![]).bool() {
            let node = node_of(e, me);
            if node != 0 {
                let weapon = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_ae30,
                    crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                        e,
                        crate::word_as(node),
                        engine_core::Ptr::new(0x0101_3be8)
                    )
                )
                .addr();
                if weapon != 0 {
                    let scene = typed_call!(
                        crate::multibound::FAMILY,
                        0x0045_0b80,
                        crate::multibound::getters::shadow_scene_node(e, 0u32)
                    );
                    typed_call!(
                        crate::scene_node::FAMILY,
                        0x00b5_b1c0,
                        crate::scene_node::lists::remove_object(
                            e,
                            crate::word_as(scene),
                            crate::word_as(weapon)
                        )
                    );
                    let skip = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
                        e.site(0x0057_1fdf, &[weapon]).is_some()
                    } else {
                        false
                    };
                    if !skip {
                        typed_call!(FAMILY, 0x0057_2160, fn_00572160(e, Ptr::new(weapon)));
                    }
                }
            }
        }
        let list = e.vcall(process, 0x1a4, &args![0u32]).u32();
        if list != 0 && list_has_named_entry(e, list) {
            remove_from_scene(e, list);
        }
    }
    if actor != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let data_handler = e.global::<u32>(GLOBAL_DATA_HANDLER);
        let save_load = e.global::<u32>(GLOBAL_SAVE_LOAD);
        if biped == 0
            && process != 0
            && !(typed_call!(
                crate::extra_data::FAMILY,
                0x0042_26e0,
                crate::extra_data::followers::clearing_data(e, crate::word_as(data_handler))
            ) != 0)
            && !typed_call!(
                crate::draw::FAMILY,
                0x0047_c850,
                crate::draw::shapes::answers_false(e, crate::word_as(save_load))
            )
        {
            typed_call!(
                crate::ai::FAMILY,
                0x008b_0b00,
                crate::ai::actor_reactions::reload_targets(e, crate::word_as(actor), 0u8)
            );
        }
        let node = get_3d(e, me);
        typed_call!(
            crate::ai::FAMILY,
            0x008b_0bd0,
            crate::ai::actor_reactions::init_lighting_property(
                e,
                crate::word_as(actor),
                crate::word_as(node)
            )
        );
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
            let list = typed_call!(
                crate::forms::FAMILY,
                0x0047_5020,
                crate::forms::bgsbipedmodellist::bgs_biped_model_list_get_form_as_biped_model_list(
                    e,
                    crate::word_as(worn_form)
                )
            )
            .addr();
            if list != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list)) != 0 {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                e.vcall(process, 0x468, &args![1u32]);
            }
        }
    }
}
