use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

use super::{
    base_form, extra_list, form_type, node_item, node_of, parent_cell, with_frame,
    GLOBAL_PORTAL_MARKER_BASE, GLOBAL_TES,
};

// Typed from 0056fcb0
pub fn fn_0056fcb0(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    if node_of(e, me) == 0 {
        return;
    }
    if base_form(e, me) != 0 {
        let base = base_form(e, me);
        if form_type(e, base) == 0x23 {
            let tes = e.global::<u32>(GLOBAL_TES);
            typed_call!(
                crate::game_update::FAMILY,
                0x0045_ce60,
                crate::game_update::tes_settings::counter_down(e, crate::word_as(tes))
            );
        }
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_5670,
        crate::cell_refs::refr_animation::map_remove(e, crate::word_as(me))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_b520,
        crate::cell_refs::scene_effects::tes_object_refr_remove_from_all_water(
            e,
            crate::word_as(me),
            crate::word_as(0u32)
        )
    );
    let extra = extra_list(e, me);
    let mut rooms = typed_call!(
        crate::extra_data::FAMILY,
        0x0042_0770,
        crate::extra_data::rooms::room_list(e, crate::word_as(extra))
    );
    while rooms != 0 && node_item(e, rooms) != 0 {
        let other = node_item(e, rooms);
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_99b0,
            crate::cell_refs::reference_streams::tes_object_refr_get_multi_bound_room(
                e,
                crate::word_as(me)
            )
        ) != 0
            && engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_99b0,
                crate::cell_refs::reference_streams::tes_object_refr_get_multi_bound_room(
                    e,
                    crate::word_as(other)
                )
            ) != 0
        {
            with_frame(e, |e, f| {
                let own_room = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_99b0,
                    crate::cell_refs::reference_streams::tes_object_refr_get_multi_bound_room(
                        e,
                        crate::word_as(me)
                    )
                );
                let data = typed_call!(
                    crate::multibound::FAMILY,
                    0x0066_29f0,
                    crate::multibound::getters::multibound_of(e, crate::word_as(own_room))
                );
                typed_call!(
                    crate::animation::FAMILY,
                    0x0063_3c90,
                    crate::animation::queued::pointer_init(
                        e,
                        crate::word_as(f.at(-0x60)),
                        crate::word_as(data)
                    )
                );
                let other_room = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_99b0,
                    crate::cell_refs::reference_streams::tes_object_refr_get_multi_bound_room(
                        e,
                        crate::word_as(other)
                    )
                );
                let list = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_c650,
                    crate::cell_refs::tes_p2::fn_0045c650(e, crate::word_as(other_room))
                )
                .addr();
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_c5d0,
                    crate::cell_refs::reference_lifecycle::tesobjectrefr_update_frame_bytes_2(
                        e,
                        crate::word_as(list),
                        crate::word_as(f.at(-0x64)),
                        crate::word_as(f.at(-0x60))
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_cec0,
                    crate::dispatch::refs::release_held(e, crate::word_as(f.at(-0x64)))
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_cec0,
                    crate::dispatch::refs::release_held(e, crate::word_as(f.at(-0x60)))
                );
            });
        }
        rooms = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, rooms));
    }
    // the portal marker
    if base_form(e, me) == e.global::<u32>(GLOBAL_PORTAL_MARKER_BASE) {
        let extra = extra_list(e, me);
        let _portal = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_0dd0,
            crate::extra_data::rooms::portal(e, crate::word_as(extra))
        );
        if base_form(e, me) == e.global::<u32>(GLOBAL_PORTAL_MARKER_BASE) {
            for side in 0..2u32 {
                let extra = extra_list(e, me);
                let room = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_0bc0,
                    crate::extra_data::rooms::portal_word(
                        e,
                        crate::word_as(extra),
                        crate::word_as(side)
                    )
                );
                if room != 0 {
                    let room_extra = extra_list(e, room);
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0042_0da0,
                        crate::extra_data::rooms::remove_portal(
                            e,
                            crate::word_as(room_extra),
                            crate::word_as(me)
                        )
                    );
                }
            }
        }
    }
    // a type 0x1e base object: the water lights
    if base_form(e, me) != 0 {
        let base = base_form(e, me);
        if form_type(e, base) == 0x1e {
            let extra = extra_list(e, me);
            let mut lit = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_f810,
                crate::extra_data::rooms::lit_water_refs(e, crate::word_as(extra))
            );
            let stored = typed_call!(
                crate::game_update::FAMILY,
                0x0057_25f0,
                crate::game_update::cell_frame::reference_light(e, crate::word_as(me))
            );
            while lit != 0 && node_item(e, lit) != 0 {
                let item = node_item(e, lit);
                let item_extra = extra_list(e, item);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_f840,
                    crate::extra_data::rooms::set_water_light_ref(
                        e,
                        crate::word_as(item_extra),
                        crate::word_as(me),
                        false
                    )
                );
                if stored != 0
                    && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, stored)) != 0
                {
                    let object = node_item(e, lit);
                    let node = node_of(e, object);
                    if node != 0 && {
                        let tes = e.global::<u32>(GLOBAL_TES);
                        typed_call!(
                            crate::multibound::FAMILY,
                            0x0070_ec90,
                            crate::multibound::getters::word_at_64(e, crate::word_as(tes))
                        ) != 0
                    } {
                        let item = node_item(e, lit);
                        let tes = e.global::<u32>(GLOBAL_TES);
                        let manager = typed_call!(
                            crate::multibound::FAMILY,
                            0x0070_ec90,
                            crate::multibound::getters::word_at_64(e, crate::word_as(tes))
                        );
                        let water_node = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x004e_8030,
                            crate::cell_refs::components::teswater_update_node_first_child(
                                e,
                                crate::word_as(manager),
                                crate::word_as(item)
                            )
                        );
                        let scheduler = typed_call!(
                            crate::magic::FAMILY,
                            0x0040_30b0,
                            crate::magic::alchemy_item::addiction_item(
                                e,
                                crate::word_as(water_node)
                            )
                        );
                        if scheduler != 0
                            && typed_call!(
                                leaf::FAMILY,
                                0x008d_8520,
                                leaf::word_at_68(e, scheduler)
                            ) == 0xd
                        {
                            let property = typed_call!(
                                crate::cell_refs::FAMILY,
                                0x00a5_9d30,
                                crate::cell_refs::scenegraph::get_property(
                                    e,
                                    crate::word_as(water_node),
                                    crate::word_as(3u32)
                                )
                            );
                            let value =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, stored));
                            with_frame(e, |e, f| {
                                e.mem.set_u32(f.at(-0x68), value);
                                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_c730, crate::cell_refs::reference_lifecycle::tesobjectrefr_update_frame_bytes_3(e, crate::word_as(property + 0x128), crate::word_as(f.at(-0x68))));
                            });
                        }
                    }
                }
                lit = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, lit));
            }
        }
    }
    // a type 0xe base object in a cell
    if base_form(e, me) != 0 {
        let base = base_form(e, me);
        if form_type(e, base) == 0xe && parent_cell(e, me) != 0 {
            let cell = parent_cell(e, me);
            let world = typed_call!(
                crate::game_update::FAMILY,
                0x0045_43c0,
                crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
            );
            let listener = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, world));
            typed_call!(
                crate::havok::FAMILY,
                0x0061_f890,
                crate::havok::acoustic_space::cancel_removal(
                    e,
                    crate::word_as(listener),
                    crate::word_as(me),
                    true
                )
            );
        }
    }
    // TESObjectREFR::pParentCell (Xbox PDB) +0x40
    let cell = e.mem.u32(me + 0x40);
    if cell == 0 {
        return;
    }
    if base_form(e, me) != 0 {
        let base = base_form(e, me);
        if form_type(e, base) == 0x23 {
            let tes = e.global::<u32>(GLOBAL_TES);
            let manager = typed_call!(
                crate::multibound::FAMILY,
                0x0070_ec90,
                crate::multibound::getters::word_at_64(e, crate::word_as(tes))
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_52f0,
                crate::cell_refs::reference_updates::teswater_update_node_world_translate(
                    e,
                    crate::word_as(manager),
                    crate::word_as(me)
                )
            );
        }
    }
    let cell = e.mem.u32(me + 0x40);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00545360, crate::cell_refs::cell_state::tes_object_cell_remove_emittance_ref(e, crate::word_as(cell), crate::word_as(me)); registers cell, me);
    let cell = e.mem.u32(me + 0x40);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_54f0,
        crate::cell_refs::reference_streams::tesobjectcell_invoke_form_type_2(
            e,
            crate::word_as(cell),
            crate::word_as(me)
        )
    );
    let cell = e.mem.u32(me + 0x40);
    let lighting = if cell != 0
        && typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        ) != 0
    {
        let cell = e.mem.u32(me + 0x40);
        let world = typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        );
        crate::forms::unplaced_a_005::read_word_24(e, world)
    } else {
        0
    };
    if lighting != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x0063_1370, crate::havok::unplaced_a_006::water_listener_prune_contacts(e, crate::word_as(lighting), crate::word_as(me), crate::word_as(0u32), crate::word_as(1u32)); registers lighting, me, 0u32, 1u32);
    }
    if base_form(e, me) != 0 {
        let base = base_form(e, me);
        if form_type(e, base) == 0x23 {
            let cell = e.mem.u32(me + 0x40);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_56e0,
                crate::cell_refs::cell_object::fn_005456e0(
                    e,
                    crate::word_as(cell),
                    crate::word_as(me)
                )
            );
            engine_core::typed_call!(crate::havok::FAMILY, 0x0063_12d0, crate::havok::unplaced_a_006::water_listener_remove_zone(e, crate::word_as(lighting), crate::word_as(me)); registers lighting, me);
        }
    }
    let cell = e.mem.u32(me + 0x40);
    let registry = typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f20,
        crate::dispatch::methods::address_of_offset(e, crate::word_as(cell))
    );
    if registry == 0 || base_form(e, me) == 0 {
        return;
    }
    let base = base_form(e, me);
    if base == e.global::<u32>(super::GLOBAL_ROOM_MARKER_BASE) {
        let extra = extra_list(e, me);
        let room = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_0ed0,
            crate::extra_data::rooms::room(e, crate::word_as(extra))
        );
        if room != 0 {
            engine_core::typed_call!(
                crate::multibound::FAMILY,
                0x00c5_b060,
                crate::multibound::portals::remove_room(
                    e,
                    crate::word_as(registry),
                    crate::word_as(room)
                )
            );
        }
    } else if base_form(e, me) == e.global::<u32>(super::GLOBAL_MULTIBOUND_BASE) {
        let extra = extra_list(e, me);
        let multibound = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2120,
            crate::extra_data::followers::occlusion_plane(e, crate::word_as(extra))
        );
        if multibound != 0 {
            let extra = extra_list(e, me);
            let linked = typed_call!(
                crate::extra_data::FAMILY,
                0x0042_1e10,
                crate::extra_data::followers::multibound_ref(e, crate::word_as(extra))
            );
            if linked != 0 {
                let extra = extra_list(e, me);
                let linked = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_1e10,
                    crate::extra_data::followers::multibound_ref(e, crate::word_as(extra))
                );
                let linked_extra = extra_list(e, linked);
                let room = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_0ed0,
                    crate::extra_data::rooms::room(e, crate::word_as(linked_extra))
                );
                if room != 0 {
                    typed_call!(
                        crate::multibound::FAMILY,
                        0x00c3_9ad0,
                        crate::multibound::room::remove_occluder(
                            e,
                            crate::word_as(room),
                            crate::word_as(multibound)
                        )
                    );
                } else {
                    engine_core::typed_call!(
                        crate::multibound::FAMILY,
                        0x00c5_aec0,
                        crate::multibound::portals::remove_occluder(
                            e,
                            crate::word_as(registry),
                            crate::word_as(multibound)
                        )
                    );
                }
            } else {
                engine_core::typed_call!(
                    crate::multibound::FAMILY,
                    0x00c5_aec0,
                    crate::multibound::portals::remove_occluder(
                        e,
                        crate::word_as(registry),
                        crate::word_as(multibound)
                    )
                );
            }
        }
    } else if base_form(e, me) == e.global::<u32>(super::GLOBAL_PORTAL_MARKER_BASE) {
        let extra = extra_list(e, me);
        let portal = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_0dd0,
            crate::extra_data::rooms::portal(e, crate::word_as(extra))
        );
        if portal != 0 {
            for side in 0..2u32 {
                let extra = extra_list(e, me);
                let joined = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_0410,
                    crate::extra_data::rooms::portal_ref_data(e, crate::word_as(extra))
                );
                let joined_item = if joined != 0 {
                    e.mem.u32(joined + 4 * side)
                } else {
                    0
                };
                if joined_item != 0 {
                    if engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_99b0,
                        crate::cell_refs::reference_streams::tes_object_refr_get_multi_bound_room(
                            e,
                            crate::word_as(joined_item)
                        )
                    ) != 0
                    {
                        let item = e.mem.u32(joined + 4 * side);
                        let room = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_99b0, crate::cell_refs::reference_streams::tes_object_refr_get_multi_bound_room(e, crate::word_as(item)));
                        let list = typed_call!(
                            crate::pathing::FAMILY,
                            0x006a_b360,
                            crate::pathing::point::member_b4(e, crate::word_as(room))
                        )
                        .addr();
                        with_frame(e, |e, f| {
                            e.mem.set_u32(f.at(-0x54), portal);
                            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_c730, crate::cell_refs::reference_lifecycle::tesobjectrefr_update_frame_bytes_3(e, crate::word_as(list), crate::word_as(f.at(-0x54))));
                        });
                        if side == 0 {
                            typed_call!(
                                crate::ai::FAMILY,
                                0x0097_07f0,
                                crate::ai::process_lists::set_word_fc(
                                    e,
                                    crate::word_as(portal),
                                    0u32
                                )
                            );
                        } else {
                            typed_call!(
                                crate::extra_data::FAMILY,
                                0x0042_0ba0,
                                crate::extra_data::rooms::portal_set_second_room(
                                    e,
                                    crate::word_as(portal),
                                    0u32
                                )
                            );
                        }
                    }
                } else {
                    engine_core::typed_call!(
                        crate::multibound::FAMILY,
                        0x00c5_b190,
                        crate::multibound::portals::remove_portal(
                            e,
                            crate::word_as(registry),
                            crate::word_as(portal)
                        )
                    );
                }
            }
        }
    }
}
