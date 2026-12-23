use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 009ac5a0
/// The explosion's destructor.
pub fn fn_009ac5a0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0108_ee04);
    e.mem.set_u32(this.addr() + 0x18, 0x0108_edf8);

    let base = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(this))
    )
    .addr();
    if base != 0 {
        let base = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(this))
        )
        .addr();
        let has_object = e.vcall(base, 0xc, &args![]).u32();
        if has_object != 0 {
            let base = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_fcd0,
                crate::dispatch::scene::reference_3d(e, crate::word_as(this))
            )
            .addr();
            let object = e.vcall(base, 0xc, &args![]).u32();
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_84b0,
                crate::cell_refs::methods::tes_object_refr_has_addon_flags(
                    e,
                    crate::word_as(object)
                )
            )
            .into_ret()
            .bool()
            {
                let base = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_fcd0,
                    crate::dispatch::scene::reference_3d(e, crate::word_as(this))
                )
                .addr();
                let object = e.vcall(base, 0xc, &args![]).u32();
                typed_call!(crate::cell_refs::FAMILY, 0x0057_8170, crate::cell_refs::scene_effects::tes_object_refr_remove_master_particle_addon_nodes(e, crate::word_as(object)));
            }
        }
    }

    // The cell is read again for each use. The first world is tested, the second is not.
    let in_world = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        != 0
        && {
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::game_update::FAMILY,
                0x0045_43c0,
                crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
            )
            .into_ret()
            .u32()
                != 0
        };
    if in_world
        && typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        )
        .into_ret()
        .u32()
            != 0
    {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        );
        let base = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(this))
        )
        .addr();
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_9ee0,
            crate::havok::display_streams::bhk_world_remove_objects(
                e,
                crate::word_as(base),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
    }

    typed_call!(
        crate::ai::FAMILY,
        0x009b_12d0,
        crate::ai::methods::explosion_invoke_offset(e, crate::word_as(this))
    );
    let phantom = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr() + 0xa0)
    );
    if phantom != 0 {
        let phantom = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, this.addr() + 0xa0)
        );
        e.vcall(phantom, 0xa0, &args![]);
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + 0xa0),
            crate::word_as(0u32)
        )
    );

    let targets = this.addr() + 0xa4;
    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, targets)) {
        let value = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, targets));
        let record = e.mem.u32(value);
        if record != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x009a_c910,
                crate::ai::destroy::explosion_scalar_deleting_destructor_2(
                    e,
                    crate::word_as(Ptr::<()>::new(record)),
                    crate::word_as(1u32)
                )
            );
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(targets))
        );
    }

    if !typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(
            e,
            crate::word_as(e.global::<u32>(0x011c_3f2c))
        )
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::ai::FAMILY,
            0x0092_ed60,
            crate::ai::mobile_object::clean_up_other_mobile_objects(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
    }
    typed_call!(crate::ai::FAMILY, 0x009b_11c0, crate::ai::combat_groups::explosion_stop_sounds(e, crate::word_as(this)); inline);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f780,
        crate::extra_data::arrays::actor_cause_assign(
            e,
            crate::word_as(this.addr() + 0xd0),
            crate::word_as(0u32)
        )
    );
    let actor_cause = e.mem.u32(this.addr() + 0xdc);
    if actor_cause != 0 {
        e.vcall(actor_cause, 0, &args![1u32]);
    }

    let process_list_enabled = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(0x011c_7ae8u32))
    )
    .into_ret()
    .u32();
    if e.mem.u8(process_list_enabled) != 0 {
        let list = 0x011c_7b8c;
        let mut node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
        let mut removed = 0;
        while node != 0 && removed == 0 {
            let next = typed_call!(
                crate::multibound::FAMILY,
                0x007b_52d0,
                crate::multibound::getters::next_position(
                    e,
                    crate::word_as(list),
                    crate::word_as(node)
                )
            )
            .into_ret()
            .u32();
            let reference = typed_call!(
                crate::multibound::FAMILY,
                0x0063_17a0,
                crate::multibound::getters::item_address(
                    e,
                    crate::word_as(list),
                    crate::word_as(node)
                )
            )
            .into_ret()
            .u32();
            if e.mem.u32(reference) == this.addr() {
                removed = node;
            }
            node = next;
        }
        // Called with a null node too, when the list does not hold this explosion.
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), removed);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0049_f590,
                crate::cell_refs::methods::bgsautowater_update_step_2(
                    e,
                    crate::word_as(list),
                    crate::word_as(slot)
                )
            );
        });
    }

    let base = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(this))
    )
    .addr();
    let physics = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if physics != 0 {
        let process = typed_call!(
            crate::dispatch::FAMILY,
            0x009d_9f20,
            crate::dispatch::methods::address_of_offset(e, crate::word_as(physics))
        )
        .into_ret()
        .u32();
        if process != 0 {
            typed_call!(
                crate::multibound::FAMILY,
                0x00c5_b370,
                crate::multibound::portals::queue_detach(
                    e,
                    crate::word_as(process),
                    crate::word_as(base)
                )
            );
        }
    }

    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f760,
        crate::extra_data::arrays::actor_cause_handle_drop(e, crate::word_as(this.addr() + 0xd0))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr() + 0xc4))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this.addr() + 0xb8))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this.addr() + 0xac))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.addr() + 0xa4))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr() + 0xa0))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0092_ec40,
        crate::ai::mobile_object::destructor(e, crate::word_as(this))
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009a_c5a0, fn_009ac5a0(Ptr))]
}
