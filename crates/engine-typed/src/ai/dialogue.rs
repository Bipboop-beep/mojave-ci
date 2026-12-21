//! Combat speech eligibility, speaker selection and playback.
use super::{actor_steps::process, fields, methods, FAMILY};
use crate::{ai_queries, cell_refs, dispatch, forms, game_update, interface, magic, scripts};
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed::leaf, typed_call, AbiFn, Engine, Ptr};

const PLAYER: u32 = 0x011d_ea3c;

fn group_of(e: &mut Engine, controller: Ptr) -> Ptr {
    Ptr::new(typed_call!(
        forms::FAMILY,
        0x004f_b070,
        forms::bgs_explosion::word_at_80(e, controller)
    ))
}

fn cooldown(e: &mut Engine, controller: Ptr, kind: u32, sub: u32) -> Ptr {
    if controller.is_null() {
        return Ptr::NULL;
    }
    let state = typed_call!(
        cell_refs::FAMILY,
        0x0058_6150,
        cell_refs::records::get_tes_world_space_p_music_type(e, controller)
    );
    let group = group_of(e, controller);
    match (kind, sub) {
        (2, 0 | 1) => typed_call!(
            forms::FAMILY,
            0x0050_3650,
            forms::fields::tesammo_member_address_at_a8(e, state)
        ),
        (2, 3) => typed_call!(
            FAMILY,
            0x0098_4250,
            fields::run_member_address_at_b8(e, state)
        ),
        (2, 4) => typed_call!(
            FAMILY,
            0x0098_4230,
            fields::run_member_address_at_b0(e, state)
        ),
        (2, 5) => Ptr::new(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_4700,
            crate::havok::unplaced_a_006::island_entities_array(e, crate::word_as(group))
        )),
        (2, _) => Ptr::NULL,
        (4, _) => Ptr::new(typed_call!(
            FAMILY,
            0x0098_4210,
            methods::combatdialoguemanager_get_stride(e, group, sub)
        )),
        _ => {
            e.call(0x005b_5e40, &args![0x0108_d250u32, kind]);
            Ptr::NULL
        }
    }
}

fn delay_bound(e: &mut Engine, setting: u32) -> f32 {
    let at = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    f32::from_bits(x87_quiet_bits(e.mem.u32(at)))
}

fn reset_cooldown(e: &mut Engine, timer: Ptr, kind: u32, sub: u32) {
    if timer.is_null() {
        return;
    }
    let (lo, hi) = match (kind, sub) {
        (2, 0 | 1) => (0x011c_e4c8, 0x011c_fb20),
        (2, 3) => (0x011c_e248, 0x011c_eba4),
        (2, 4) => (0x011c_fcbc, 0x011c_ed40),
        (2, 5) => (0x011c_f898, 0x011c_f858),
        (4, 0 | 1) => (0x011c_e35c, 0x011c_f24c),
        (4, _) => (0x011c_fa4c, 0x011c_f0b0),
        _ => return,
    };
    let low = delay_bound(e, lo);
    let high = delay_bound(e, hi);
    let delay = typed_call!(
        forms::FAMILY,
        0x0047_6b70,
        forms::operations::random_float(e, high, low)
    );
    typed_call!(
        FAMILY,
        0x008d_7f40,
        methods::highprocess_update_clock(e, timer, engine_core::x87::x87_quiet(delay))
    );
}

fn package(e: &mut Engine, actor: u32, slot: u32) -> u32 {
    let p = process(e, actor);
    e.vcall(p, slot, &[]).u32()
}
fn kind_of(e: &mut Engine, object: u32) -> i32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0041_ca90,
        ai_queries::queries::package_type(e, object)
    )
}
fn occupied(e: &mut Engine, actor: u32, initiator: bool) -> bool {
    let p = process(e, actor);
    if e.vcall(p, 0x30c, &[]).bool() || (initiator && package(e, actor, 0x20c) != 0) {
        return true;
    }
    let current = package(e, actor, 0x22c);
    if current != 0 && kind_of(e, current) == 0x1c {
        return true;
    }
    let pending = package(e, actor, 0x20c);
    pending != 0 && (kind_of(e, pending) == 0x1c || (initiator && kind_of(e, pending) == 0x1a))
}
fn nearest_member(e: &mut Engine, actor: u32, controller: Ptr) -> u32 {
    let group = group_of(e, controller);
    let mut best = x87_quiet_bits(e.mem.u32(0x0108_d24c));
    let count = typed_call!(
        FAMILY,
        0x0099_0890,
        methods::bs_simple_array_get_offset(e, group)
    );
    let mut speaker = 0;
    e.with_stack(0x20, |e, here| {
        let there = here.byte_add(0x10);
        typed_call!(
            cell_refs::FAMILY,
            0x0057_5650,
            cell_refs::operations::tes_object_refr_get_world_location(e, Ptr::new(actor), here)
        );
        for i in 0..count {
            let candidate = typed_call!(
                FAMILY,
                0x0090_3600,
                methods::highprocess_query_offset(e, group, i)
            );
            if candidate == actor || candidate == e.mem.u32(PLAYER) || occupied(e, candidate, false)
            {
                continue;
            }
            typed_call!(
                cell_refs::FAMILY,
                0x0057_5650,
                cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    Ptr::new(candidate),
                    there
                )
            );
            let distance = x87_store32(f64::from(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x00527a40,
                crate::forms::forms_016::bgs_world_location_get_distance_squared(
                    e,
                    crate::word_as(there),
                    crate::word_as(here)
                )
            )));
            if x87_load32(best) > x87_load32(distance) {
                best = x87_quiet_bits(distance);
                speaker = candidate;
            }
        }
    });
    if speaker == 0 {
        actor
    } else {
        speaker
    }
}

fn play_response(e: &mut Engine, actor: u32, item: Ptr, response: u32) {
    let player = e.mem.u32(PLAYER);
    typed_call!(
        FAMILY,
        0x0096_7ac0,
        super::playercharacter_p4::fn_00967ac0(e, Ptr::new(player), 1u8); words
        player,
        1u32
    );
    let p = process(e, actor);
    e.with_stack(12, |e, handle| {
        e.vcall(p, 0x48c, &args![handle, 0u32]);
        let entry = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
        let text = typed_call!(
            magic::FAMILY,
            0x0040_48e0,
            magic::methods::effectitem_query_offset(e, Ptr::new(entry))
        );
        let a = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, response));
        let b = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, response));
        let holder = typed_call!(
            dispatch::FAMILY,
            0x0046_0140,
            dispatch::refs::at_10(e, Ptr::new(response))
        );
        let sound = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder.addr()));
        e.vcall(
            actor,
            0x284,
            &args![sound, handle, b, a, text, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32],
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8e60,
            crate::bs_audio::handle::set_completion_callback(
                e,
                crate::word_as(handle),
                crate::word_as(0x0096_7aa0u32),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            interface::FAMILY,
            0x0083_c850,
            interface::dialogue_item::dialogue_item_run_result(e, item.cast(), 0u32)
        );
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, handle.addr())
        );
    });
}

fn player_line(e: &mut Engine, topic: Ptr, actor: u32, target: u32) {
    let id = typed_call!(
        forms::FAMILY,
        0x0061_b320,
        forms::record_values::tes_topic_create_dialogue_item(
            e,
            topic,
            actor,
            target,
            topic.addr(),
            0u32,
            1u8
        ); words
        topic,
        actor,
        target,
        topic.addr(),
        0u32,
        1u32
    );
    if id == 0 {
        return;
    }
    let item = Ptr::new(id);
    if typed_call!(
        interface::FAMILY,
        0x0083_c7b0,
        interface::dialogue_item::dialogue_item_first_response(e, item.cast())
    ) {
        let response = typed_call!(
            interface::FAMILY,
            0x0083_c820,
            interface::dialogue_item::dialogue_item_get_current_response(e, item.cast())
        );
        if response != 0 {
            play_response(e, actor, item, response);
        }
    }
    typed_call!(
        scripts::FAMILY,
        0x005c_90d0,
        scripts::dialogue::dialogue_item_scalar_deleting_destructor(e, item, 1u32)
    );
}

// Typed from 009839b0
#[allow(clippy::too_many_arguments)]
pub fn start_line(
    e: &mut Engine,
    _manager: Ptr,
    actor: u32,
    target: u32,
    kind: u32,
    sub: u32,
    flag: u8,
    controller: u32,
) -> bool {
    let off = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, 0x011f_1764u32)
    );
    if e.mem.u8(off) != 0 || !e.vcall(actor, 0x100, &[]).bool() {
        return false;
    }
    let now = typed_call!(
        game_update::FAMILY,
        0x0045_7fe0,
        game_update::readers::ticks(e)
    );
    if now.wrapping_sub(e.mem.u32(0x011f_170c)) < 1500 {
        return false;
    }
    // Even an unsuccessful attempt consumes the global delay.
    e.mem.set_u32(0x011f_170c, now);
    let controller = if controller == 0 {
        e.vcall(actor, 0x428, &[]).u32()
    } else {
        controller
    };
    let timer = cooldown(e, Ptr::new(controller), kind, sub);
    if !timer.is_null()
        && !typed_call!(
            FAMILY,
            0x008d_7f80,
            super::process_actions::highprocess_test_clock(e, timer)
        )
    {
        return false;
    }
    let who = Ptr::new(actor);
    if typed_call!(
        cell_refs::FAMILY,
        0x0043_7bd0,
        cell_refs::methods::extradataobjects_test_reference_kind(e, who)
    ) || typed_call!(
        FAMILY,
        0x0093_1850,
        super::mobile_object::current_process_type(e, who)
    ) != 0
    {
        return false;
    }
    let player = e.mem.u32(PLAYER);
    let direct = if flag == 0 {
        if occupied(e, actor, true) {
            return false;
        }
        if actor == player {
            let player = Ptr::new(e.mem.u32(PLAYER));
            if typed_call!(
                FAMILY,
                0x0098_4270,
                fields::combatdialoguemanager_read_u8_at_608(e, player)
            ) != 0
            {
                return false;
            }
        }
        false
    } else if e.vcall(actor, 0x214, &[]).u32() != 0 {
        true
    } else {
        let object = package(e, actor, 0x20c);
        object != 0 && kind_of(e, object) == 0x1a
    };
    reset_cooldown(e, timer, kind, sub);
    let speaker = if !direct && controller != 0 {
        nearest_member(e, actor, Ptr::new(controller))
    } else {
        actor
    };
    let topic = typed_call!(
        forms::FAMILY,
        0x0061_a2d0,
        forms::record_values::tes_topic_get_topic(e, kind, sub as i32)
    );
    if topic.is_null() {
        return false;
    }
    if actor == e.mem.u32(PLAYER) {
        player_line(e, topic, actor, target);
        return false;
    }
    if direct {
        let p = process(e, actor);
        e.vcall(p, 0x2a4, &args![actor, topic, 0u32, 0u32, 0u32, 0u32]);
        return true;
    }
    // JIP can redirect a death response to an ally and clear all three flags.
    let ally = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(
            0x0098_4156,
            &[actor, controller, kind, sub, u32::from(flag)],
        )
        .unwrap_or(0)
    } else {
        0
    };
    let (speaker, said) = if ally == 0 {
        (speaker, 1u32)
    } else {
        (ally, 0u32)
    };
    e.vcall(
        actor,
        0x280,
        &args![speaker, 0u32, 0u32, 0u32, said, said, topic, said, 0u32],
    )
    .bool()
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0098_39b0,start_line(Ptr,u32,u32,u32,u32,u8,u32)->bool)]
}
