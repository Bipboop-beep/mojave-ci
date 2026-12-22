//! Creature activation, companion-wheel replacements and dialogue state.
use super::actor_inventory::process_of;
use super::{package, record_values, FAMILY};
use crate::crt::low_byte;
use crate::{
    ai, ai_queries, audio, cell_refs, crt, dispatch, extra_data, game_update, interface, magic,
    scripts,
};
use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;

struct Encounter {
    actor: u32,
    who: u32,
    target: u32,
    activator: u32,
    process: u32,
    package: u32,
    other_package: u32,
}

fn player(e: &Engine) -> u32 {
    e.global::<u32>(0x011d_ea3c)
}

fn actor_cast(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, reference, 0u32, 0x0118_41ccu32, 0x0118_46d4u32, 0u32)
    )
}

fn show_message(e: &mut Engine, actor: u32, setting: u32, icon: u32) {
    let text = typed_call!(
        game_update::FAMILY,
        0x0040_3df0,
        game_update::readers::setting_string(e, setting)
    );
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
    );
    e.with_stack(0x134, |e, line| {
        e.call(0x00ec_623a, &args![line, 0x0101_2058u32, name, text]);
        let time = x87_quiet_bits(e.global::<u32>(0x0101_62c0));
        e.call(0x0070_52f0, &args![line, 0u32, icon, 0u32, time, 0u32]);
    });
}

fn menu(e: &mut Engine, kind: u32, owner: u32, argument: u32, mode: u32) {
    typed_call!(interface::FAMILY,0x0070_9470,interface::interface_cpp_p2::interface_queue_menu_create(e,kind,owner,argument,0u32,mode); words kind,owner,argument,0u32,mode; unused 0u32);
}

fn extra_list(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        scripts::FAMILY,
        0x005d_43c0,
        scripts::fields::tesscriptfunctions_member_address_at_44(e, actor)
    )
}

fn package_kind(e: &mut Engine, package: u32) -> i32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0041_ca90,
        ai_queries::queries::package_type(e, package)
    )
}

fn current_package(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x0093_44a0,
        ai_queries::queries::current_package(e, actor)
    )
}

fn hand_off_package(e: &mut Engine, who: u32, actor: u32) {
    let list = extra_list(e, who);
    let extra = typed_call!(
        extra_data::FAMILY,
        0x0041_cb10,
        extra_data::packages::package(e, list)
    );
    if extra == 0 || package_kind(e, extra) != 15 {
        return;
    }
    let own = extra_list(e, actor);
    let target = typed_call!(
        dispatch::FAMILY,
        0x0041_cb70,
        dispatch::extra::package_target(e, Ptr::new(own))
    );
    let list = extra_list(e, who);
    typed_call!(
        extra_data::FAMILY,
        0x0041_c930,
        extra_data::packages::set_package(e, list, extra, 4i32, target, 0u8, 0u8, 0u8)
    );
    let process = process_of(e, actor);
    e.vcall(process, 0x5a0, &args![who, extra]);
    if typed_call!(FAMILY, 0x0067_0f90, package::once_per_day(e, extra)) {
        let day = low_byte(typed_call!(
            ai::FAMILY,
            0x0086_7d60,
            ai::middle_low_process::calendar_day(e, Ptr::new(0x011d_e7b8))
        ));
        e.vcall(who, 0x28c, &args![extra, day]);
    }
    e.vcall(actor, 0x48, &args![0x8000_0000u32]);
}

fn teammate(e: &mut Engine, actor: u32) -> bool {
    typed_call!(
        ai::FAMILY,
        0x0056_6950,
        ai::movement::is_player_teammate(e, Ptr::new(actor))
    ) != 0
}

fn state_104(e: &mut Engine, actor: u32) -> bool {
    typed_call!(
        ai_queries::FAMILY,
        0x0049_3bb0,
        ai_queries::queries::byte_at_104(e, actor)
    ) != 0
}

fn essential(e: &mut Engine, actor: u32) -> bool {
    typed_call!(
        ai::FAMILY,
        0x0087_f3d0,
        ai::actor_core_values::get_essential(e, Ptr::new(actor))
    )
}

fn open_wheel(e: &mut Engine, pair: &Encounter, answer: Option<u32>) -> bool {
    // JIP G54 replaces only the teammate test at each call site.
    let companion = match answer {
        Some(answer) => low_byte(answer) != 0,
        None => teammate(e, pair.actor),
    };
    if !companion || pair.activator != player(e) {
        return false;
    }
    if typed_call!(
        interface::FAMILY,
        0x0075_4d90,
        interface::companion_wheel_menu::companion_wheel_menu_get_should_companion_wheel_open(
            e, pair.actor
        )
    ) {
        menu(e, 8, pair.target, 0, 0);
    }
    true
}

fn fights_player(e: &mut Engine, actor: u32) -> bool {
    let combat = e.vcall(actor, 0x428, &[]).u32();
    if combat == 0 {
        return false;
    }
    let target = player(e);
    if !typed_call!(
        ai::FAMILY,
        0x0097_fa10,
        ai::methods::combat_controller_is_actora_combat_target(
            e,
            Ptr::new(combat),
            Ptr::new(target)
        )
    ) {
        return false;
    }
    let target = player(e);
    !typed_call!(
        ai::FAMILY,
        0x0089_4d60,
        ai::actor_steps::is_blocking(e, Ptr::new(target))
    )
}

fn take_item(e: &mut Engine, pair: &Encounter, item: u32, count: u32) {
    if pair.who == player(e) {
        menu(e, 1, pair.target, 0, 1);
    } else if item != 0
        && typed_call!(
            crt::FAMILY,
            0x00ec_43fb,
            crt::rtti::rt_dyn_cast(e, item, 0u32, 0x0118_3108u32, 0x0118_3a1cu32, 0u32)
        ) == 0
    {
        e.vcall(
            pair.target,
            0x17c,
            &args![item, 0u32, count, 0u32, 0u32, pair.who, 0u32, 0u32, 1u32, 0u32],
        );
    }
}

fn start_combat(e: &mut Engine, who: u32, actor: u32) -> bool {
    let attacks = e.with_stack(4, |e, local| {
        typed_call!(
            ai::FAMILY,
            0x008b_06d0,
            ai::actor_reactions::should_attack_actor(
                e,
                Ptr::new(who),
                Ptr::new(actor),
                false,
                local,
                false
            )
        )
    });
    if attacks {
        let process = process_of(e, who);
        e.vcall(
            process,
            0x33c,
            &args![who, actor, 0u32, 1u32, 0u32, 0u32, 0u32, 1u32, 0u32, 0u32, 0u32, 1u32, 0u32],
        );
    }
    attacks
}

fn companion_inventory(e: &mut Engine, pair: &Encounter) -> Option<bool> {
    let actor = pair.actor;
    let base = typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, actor)
    )
    .wrapping_add(0x30);
    if !e.vcall(base, 0x1c, &[]).bool() || state_104(e, actor) || pair.who != player(e) {
        return None;
    }
    let dead = e.vcall(actor, 0x230, &[]).bool() && !essential(e, actor);
    if !dead {
        let target = player(e);
        if !typed_call!(
            game_update::FAMILY,
            0x0049_97b0,
            game_update::readers::is_walking(e, target)
        ) || teammate(e, actor)
        {
            return None;
        }
    }
    if typed_call!(
        ai::FAMILY,
        0x008a_ce90,
        ai::actor_life_state::is_ghost(e, Ptr::new(actor))
    ) != 0
    {
        return None;
    }
    if !e.vcall(actor, 0x230, &[]).bool() {
        let process = process_of(e, actor);
        if e.vcall(process, 0x110, &[]).bool() {
            show_message(e, actor, 0x011d_2394, 0x0102_08a0);
            return Some(false);
        }
    }
    menu(e, 1, pair.target, 0, 2);
    Some(true)
}

fn set_talk_state(e: &mut Engine, known: Option<u32>, package: u32, actor: u32, other: u32) {
    let schedule = |e: &mut Engine| {
        typed_call!(
            extra_data::FAMILY,
            0x0041_d8a0,
            extra_data::packages::package_time_stamp(e, package)
        )
    };
    let scheduled = schedule(e) != 0 && {
        let time = schedule(e);
        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, time)) == 0
    };
    let (owner, state) = if scheduled {
        (actor, 2u32)
    } else {
        (other, 1u32)
    };
    let process = known.unwrap_or_else(|| process_of(e, actor));
    e.vcall(process, 0x288, &args![owner, state]);
}

fn stop_attacks(e: &mut Engine, pair: &Encounter) {
    for actor in [pair.who, pair.actor] {
        typed_call!(
            ai::FAMILY,
            0x008a_8e50,
            ai::actor_ammo::stop_attack(e, Ptr::new(actor))
        );
    }
}

fn interrupt_cast(e: &mut Engine, pair: &Encounter) {
    typed_call!(
        magic::FAMILY,
        0x0081_5b00,
        magic::magic_caster::magic_caster_interrupt_cast(e, Ptr::new(pair.actor + 0x88))
    );
    for actor in [pair.actor, pair.who] {
        typed_call!(
            ai::FAMILY,
            0x008a_7a90,
            ai::actor_ammo::reset_animation_groups(e, Ptr::new(actor))
        );
    }
}

fn stop_audio(e: &mut Engine) {
    let audio = typed_call!(
        game_update::FAMILY,
        0x0045_3a70,
        game_update::readers::audio(e)
    );
    typed_call!(
        audio::FAMILY,
        0x00ad_8780,
        audio::bsaudio::bs_audio_end_all_sounds_of_type(e, Ptr::new(audio), 4u32)
    );
}

fn quit_playback(e: &mut Engine) {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009c_8950,
        crate::ai::vats::vats_quit_vats_playback(
            e,
            crate::word_as(0x011f_2250u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
}

fn conversation_menu(e: &mut Engine, pair: &Encounter, argument: u32) {
    quit_playback(e);
    let speaker = if pair.who == player(e) {
        pair.actor
    } else {
        pair.who
    };
    menu(e, 4, speaker, argument, 1);
}

fn speak(e: &mut Engine, actor: u32, target: u32) -> bool {
    e.vcall(
        actor,
        0x280,
        &args![target, 0u32, 0u32, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32],
    )
    .bool()
}

fn player_talk(e: &mut Engine, pair: &Encounter) {
    let actor = pair.actor;
    if low_byte(typed_call!(
        ai::FAMILY,
        0x008b_3bb0,
        ai::actor_pathing::is_pathing_complete(e, Ptr::new(actor))
    )) == 0
    {
        let process = process_of(e, actor);
        e.vcall(process, 0x294, &args![actor]);
    }
    stop_attacks(e, pair);
    if e.vcall(actor, 0x2c8, &[]).u32() == player(e)
        && pair.package != 0
        && package_kind(e, pair.package) == 0
    {
        set_talk_state(e, Some(pair.process), pair.package, pair.who, actor);
    }
    stop_audio(e);
    interrupt_cast(e, pair);
    if e.vcall(pair.process, 0x4bc, &[]).u32() != 9 {
        conversation_menu(e, pair, 0);
    } else {
        let target = player(e);
        speak(e, actor, target);
    }
}

fn received_talk(e: &mut Engine, pair: &Encounter) -> bool {
    let process = process_of(e, pair.actor);
    if !e.vcall(process, 0x3fc, &args![pair.who]).bool() {
        return false;
    }
    stop_audio(e);
    stop_attacks(e, pair);
    let package = current_package(e, pair.who);
    let dialogue = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, package, 0u32, 0x0118_46a0u32, 0x0119_9c3cu32, 0u32)
    );
    let argument = if dialogue == 0 {
        0
    } else {
        e.mem.u32(dialogue + 0x8c)
    };
    set_talk_state(e, None, pair.other_package, pair.who, pair.who);
    interrupt_cast(e, pair);
    conversation_menu(e, pair, argument);
    true
}

fn npc_talk(e: &mut Engine, pair: &Encounter) {
    let actor = pair.actor;
    let who = pair.who;
    if actor != who && current_package(e, actor) != 0 {
        let first = current_package(e, actor);
        if package_kind(e, first) != 1 {
            let second = current_package(e, actor);
            if package_kind(e, second) != 2 {
                e.vcall(pair.process, 0x288, &args![actor, 1u32]);
            }
        }
    }
    if actor != who && e.vcall(actor, 0x214, &[]).u32() == 0 {
        let position = e.vcall(who, 0x1f4, &[]).u32();
        let x = e.mem.u32(position);
        let y = e.mem.u32(position + 4);
        let z = e.mem.u32(position + 8);
        typed_call!(ai::FAMILY,0x008b_b520,ai::actor_p6::rotate_towards(e,crate::word_as(actor),crate::word_as(x),crate::word_as(y),crate::word_as(z),0u8); words actor,x,y,z,0u8);
    }
    if typed_call!(
        ai::FAMILY,
        0x0093_36c0,
        ai::mobile_object::is_in_dialogue(e, Ptr::new(who))
    ) {
        let process = process_of(e, who);
        e.vcall(process, 0x288, &args![who, 1u32]);
    } else {
        set_talk_state(e, None, pair.other_package, who, who);
        if speak(e, who, actor) {
            let process = process_of(e, who);
            e.vcall(process, 0x288, &args![who, 2u32]);
            e.vcall(pair.process, 0x288, &args![actor, 2u32]);
        }
    }
}

fn dialogue_allowed(e: &mut Engine, pair: &Encounter) -> bool {
    let actor = pair.actor;
    if state_104(e, actor) && !e.vcall(actor, 0x230, &[]).bool() {
        return false;
    }
    if pair.who == player(e)
        && e.vcall(actor, 0x214, &[]).u32() != 0
        && e.vcall(actor, 0x214, &[]).u32() != 9
        && e.vcall(actor, 0x214, &[]).u32() != 4
    {
        let process = process_of(e, actor);
        if e.vcall(process, 0x4d4, &[]).u32() == 0 {
            return false;
        }
        let process = process_of(e, actor);
        let data = e.vcall(process, 0x4d4, &[]).u32();
        if e.mem.u8(data + 0xe) <= 0x13 {
            return false;
        }
    }
    true
}

fn run_dialogue(e: &mut Engine, pair: &Encounter, topic: u32, dialogue: u32) -> bool {
    let actor = pair.actor;
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, dialogue));
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_9df0,
        crate::forms::unplaced_a_006::topic_flag_bit_0(e, crate::word_as(id))
    ) && typed_call!(
        interface::FAMILY,
        0x0083_c7b0,
        interface::dialogue_item::dialogue_item_first_response(e, Ptr::new(dialogue))
    ) && !typed_call!(
        interface::FAMILY,
        0x0083_c7e0,
        interface::dialogue_item::dialogue_item_next_response(e, Ptr::new(dialogue))
    ) {
        typed_call!(
            cell_refs::FAMILY,
            0x0057_b7c0,
            cell_refs::scene_effects::actor_process_check(e, Ptr::new(actor), topic, 0u8, 0u32)
        );
        return true;
    }
    if state_104(e, actor) && pair.who == player(e) && teammate(e, actor) {
        quit_playback(e);
        menu(e, 4, actor, 0, 1);
        return true;
    }
    if !dialogue_allowed(e, pair) {
        return true;
    }
    if pair.who == player(e) {
        player_talk(e, pair);
    } else if typed_call!(
        interface::FAMILY,
        0x0070_2640,
        interface::interface_cpp::interface_get_menu_mode_type(e)
    ) != 0x3f1
        && actor == player(e)
    {
        return received_talk(e, pair);
    } else {
        npc_talk(e, pair);
    }
    true
}

fn converse(e: &mut Engine, pair: &Encounter) -> bool {
    if pair.who != player(e) {
        return false;
    }
    let topic = typed_call!(
        FAMILY,
        0x0061_a2d0,
        record_values::tes_topic_get_topic(e, 0u32, 0i32)
    );
    if topic.is_null() {
        return false;
    }
    let target = player(e);
    let dialogue = typed_call!(
        FAMILY,
        0x0061_b320,
        record_values::tes_topic_create_dialogue_item(
            e, topic, pair.actor, target, 0u32, 0u32, 0u8
        )
    );
    if dialogue == 0 || !run_dialogue(e, pair, topic.addr(), dialogue) {
        return false;
    }
    typed_call!(
        scripts::FAMILY,
        0x005c_90d0,
        scripts::dialogue::dialogue_item_scalar_deleting_destructor(e, Ptr::new(dialogue), 1u32)
    );
    true
}

// Typed from 005fa330
pub fn activate(
    e: &mut Engine,
    creature: Ptr,
    target: u32,
    activator: u32,
    _unused: u32,
    item: u32,
    count: u32,
) -> bool {
    let who = actor_cast(e, activator);
    let actor = actor_cast(e, target);
    if actor == 0 || who == 0 || e.vcall(actor, 0x2e8, &[]).bool() {
        return false;
    }
    let process = process_of(e, actor);
    if process == 0
        || (e.vcall(process, 0x52c, &[]).u32() != 0 && !e.vcall(actor, 0x22c, &args![0u32]).bool())
        || e.vcall(process, 0x610, &[]).u32() != 0
    {
        return false;
    }
    let other_process = process_of(e, who);
    let other_package = e.vcall(other_process, 0x27c, &[]).u32();
    let package = e.vcall(process, 0x27c, &[]).u32();
    let pair = Encounter {
        actor,
        who,
        target,
        activator,
        process,
        package,
        other_package,
    };
    if who != player(e) {
        hand_off_package(e, who, actor);
    }
    if typed_call!(
        cell_refs::FAMILY,
        0x0043_7bd0,
        cell_refs::methods::extradataobjects_test_reference_kind(e, Ptr::new(actor))
    ) || e.vcall(actor, 0x230, &[]).bool()
        || typed_call!(
            dispatch::FAMILY,
            0x004f_8960,
            dispatch::refs::word_108(e, Ptr::new(actor))
        ) == 6
    {
        if typed_call!(
            scripts::FAMILY,
            0x0059_f3a0,
            scripts::conditions::fn_0059f3a0(e, creature)
        ) != 6
        {
            show_message(e, actor, 0x011d_210c, 0x0104_9638);
        }
        return false;
    }
    if typed_call!(
        ai_queries::FAMILY,
        0x008a_6650,
        ai_queries::queries::is_fleeing(e, actor, 0u8)
    ) {
        if fights_player(e, actor) {
            return true;
        }
        show_message(e, actor, 0x011d_2538, 0x0102_08a0);
        return false;
    }
    if e.vcall(actor, 0x22c, &args![0u32]).bool() {
        take_item(e, &pair, item, count);
        return true;
    }
    if who != player(e) && start_combat(e, who, actor) {
        return true;
    }
    if who == player(e) && e.vcall(actor, 0x230, &[]).bool() && essential(e, actor) {
        return false;
    }
    if let Some(result) = companion_inventory(e, &pair) {
        return result;
    }
    if typed_call!(
        ai::FAMILY,
        0x0089_8ff0,
        ai::actor_p3::fn_00898ff0(e, Ptr::new(actor))
    ) == 0
        && who == player(e)
    {
        let answer = e.site(0x005f_b122, &[actor]);
        return !open_wheel(e, &pair, answer);
    }
    let answer = e.site(0x005f_a977, &[actor]);
    if open_wheel(e, &pair, answer) {
        return false;
    }
    converse(e, &pair)
}
