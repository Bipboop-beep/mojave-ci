use super::components::{component_attacker_of, component_controller_state};
use crate::native::Real;
use engine_core::x87::x87_step;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_scaled_group_value(e: &mut Engine, this: u32, group: u32) -> f32 {
    const SLOT: u32 = 0x358;
    const VALUES: u32 = 0xa4;
    const SLOT_2: u32 = 0xc;
    const ARGUMENT: u32 = 0x15;
    const PERCENT_DOUBLE: u32 = 0x0103_1148;
    let mut result = 0.0f32.to_bits();
    if !e.vcall(this, SLOT, &args![]).bool() {
        let value = e.vcall(this + VALUES, SLOT_2, &args![ARGUMENT]).f64();
        let scaled = (crate::native::Main24::narrow(value)
            * crate::native::Main24::narrow(e.mem.f64(PERCENT_DOUBLE)))
        .wide();
        let factor = engine_core::typed_call!(
            super::FAMILY,
            0x008d_4f70,
            query_get_anim_group(e, crate::word_as(this), crate::word_as(group)); inline
        );
        result = crate::native::to_float(
            (crate::native::Main24::narrow(factor) * crate::native::Main24::narrow(scaled)).wide(),
        )
        .to_bits();
    }
    f32::from_bits(result)
}

fn component_restart_fade_alpha(e: &mut Engine, base: u32) {
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const FADE_ALPHA: u32 = 0x3ec;
    let zero = e.mem.f64(ZERO_DOUBLE);
    if f64::from(e.mem.f32(base + FADE_ALPHA)) <= zero {
        e.mem.set_f32(base + FADE_ALPHA, 1.0f32);
    }
}

fn component_fade_and_stop(e: &mut Engine, this: Ptr, actor: u32, state: u32) {
    const FADE_STATE: u32 = 0x3e8;
    const FADE_REFERENCE: u32 = 0x3f0;
    const PLAYER: u32 = 0x011d_ea3c;
    let base = this.addr();
    e.mem.set_u32(base + FADE_STATE, state);
    e.mem.set_u32(base + FADE_REFERENCE, 0);
    component_restart_fade_alpha(e, base);
    let player = e.mem.u32(PLAYER);
    let mut view_ok = true;
    if actor == player {
        view_ok = (engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004e_af60,
            crate::game_update::readers::third_person(e, crate::word_as(player))
        ) != 0);
        if !view_ok {
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0110, crate::game_update::player_steps::set_first_person(e, crate::word_as(player), 0u8); words player, 0u32);
        }
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x008b_3ab0,
        super::actor_pathing::stop_moving(e, crate::word_as(actor))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0089_5110,
        super::actor_p3::actor_pick_animations(e, crate::word_as(actor), 1.0f32, 1.0f32)
    );
    if !view_ok {
        let player = e.mem.u32(PLAYER);
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0110, crate::game_update::player_steps::set_first_person(e, crate::word_as(player), 1u8); words player, 1u32);
    }
}

fn component_cast_to_actor(e: &mut Engine, object: u32) -> u32 {
    const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
    const TYPE_ACTOR: u32 = 0x0118_46d4;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(TYPE_TES_OBJECT_REFR),
            crate::word_as(TYPE_ACTOR),
            0u32
        )
    )
}

fn component_owner_actor_value_or_zero(e: &mut Engine, this: Ptr, actor_value: u32) -> f32 {
    const ACTOR_VALUE_OWNER_BASE: u32 = 0xa4;
    const SLOT: u32 = 0xc;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0066_ee10,
        crate::forms::actorvalue::fn_0066ee10(e, crate::word_as(actor_value))
    ) {
        e.vcall(
            this.addr() + ACTOR_VALUE_OWNER_BASE,
            SLOT,
            &args![actor_value],
        )
        .f32()
    } else {
        0.0f32
    }
}

fn component_report_change_from(
    e: &mut Engine,
    this: Ptr,
    actor_value: u32,
    old: f32,
    delta: f32,
    source: Ptr,
) {
    const ACTOR_VALUE_OWNER_BASE: u32 = 0xa4;
    let source_owner = if source.is_null() {
        0u32
    } else {
        source.addr().wrapping_add(ACTOR_VALUE_OWNER_BASE)
    };
    let owner = if this.is_null() {
        0u32
    } else {
        this.addr().wrapping_add(ACTOR_VALUE_OWNER_BASE)
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0066_ee50,
        crate::forms::actorvalue::fn_0066ee50(
            e,
            crate::word_as(owner),
            crate::word_as(actor_value),
            crate::word_as(old),
            crate::word_as(delta),
            crate::word_as(source_owner)
        )
    );
}

fn component_apply_actor_value_change(
    e: &mut Engine,
    this: Ptr,
    actor_value: u32,
    delta: f32,
    lost: bool,
    kind: u32,
    source: Ptr,
) {
    const ARGUMENT: u32 = 2;
    const LIMIT: u32 = 0x10;
    const SLOT: u32 = 0x4b8;
    let old = component_owner_actor_value_or_zero(e, this, actor_value);
    engine_core::typed_call!(
        super::FAMILY,
        0x0094_c4f0,
        playercharacter_update_clamp_add(
            e,
            crate::word_as(this),
            crate::word_as(kind),
            crate::word_as(actor_value),
            crate::word_as(delta),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_4e10,
        crate::interface::interface_cpp::interface_update_actor_value(
            e,
            crate::word_as(actor_value)
        )
    );
    if (actor_value == LIMIT) && lost {
        e.vcall(this.addr(), SLOT, &args![source, delta]);
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0088_08f0,
        super::actor_core_values::is_skill(
            e,
            crate::word_as(this),
            crate::word_as(actor_value),
            0u32
        )
    );
    component_report_change_from(e, this, actor_value, old, delta, source);
}

fn component_background_count(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x8c;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this.addr().wrapping_add(STEP))
    )
}

fn component_background_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STEP: u32 = 0x8c;
    let slot = e
        .call(0x006a_7ad0, &args![this.addr().wrapping_add(STEP), index])
        .u32();
    e.mem.u32(slot)
}

pub(crate) fn component_save_bytes(e: &mut Engine, buffer: Ptr, address: u32, size: u32) {
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(address),
            crate::word_as(size),
            0u32
        )
    );
}

// Typed from 005f73f0
pub fn playercharacter_get_permanent_actor_value(
    e: &mut Engine,
    this: Ptr,
    actor_value: u32,
) -> i32 {
    const SLOT: u32 = 0x20;
    let value = e.vcall(this.addr(), SLOT, &args![actor_value]).f32();
    let converted = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6ce0, crate::crt::game_wrappers::floor_float(e, crate::word_as(value)); registers value).f64();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, converted)
    ))
    .i32()
}

// Typed from 0087d6c0
pub fn fld1_get(_e: &mut Engine, _this: Ptr) -> f64 {
    1.0f64
}

// Typed from 008c8130
pub fn mobile_object_tasklet_data_process(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_1C: u32 = 0x1c;
    const SLOT: u32 = 0x10;
    const E_TYPE: u32 = 0x34;
    e.with_stack(FRAME_BYTES, |e, buffer| {
        let msg = buffer;
        engine_core::typed_call!(
            super::FAMILY,
            0x008c_8190,
            super::lifecycle::aitaskmanager_initialize(e, crate::word_as(msg))
        );
        loop {
            if !(e.vcall(this.addr() + FIELD_1C, SLOT, &args![msg]).bool()) {
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x006e_a330,
                    crate::pathing::task_messages::task_data_set_cancelled(e, crate::word_as(this))
                );
                return;
            }
            let end_arg = e.mem.u32(this.byte_add(E_TYPE).addr());
            if !engine_core::typed_call!(
                super::FAMILY,
                0x008c_81c0,
                aitaskmanager_get_ui_count(
                    e,
                    crate::word_as(this),
                    crate::word_as(msg),
                    crate::word_as(end_arg)
                ); inline)
            {
                return;
            }
        }
    });
}

// Typed from 008c81c0
pub fn aitaskmanager_get_ui_count(e: &mut Engine, this: Ptr, msg: Ptr, end_arg: u32) -> bool {
    const UI_COUNT: u32 = 4;
    const UI_HIGH_ACTOR_COUNT: u32 = 0x30;
    const SLOT: u32 = 0x10;
    const P_MOB: u32 = 8;
    const SLOT_2: u32 = 0x14;
    const CASE: u32 = 2;
    const SLOT_3: u32 = 0x18;
    match e.mem.u32(msg.addr()) {
        0 => {
            let count = e.mem.u32(msg.byte_add(UI_COUNT).addr());
            e.mem
                .set_u32(this.byte_add(UI_HIGH_ACTOR_COUNT).addr(), count);
            e.vcall(this.addr(), SLOT, &args![count]);
            true
        }
        1 => {
            let mob = Ptr::<()>::new(e.mem.u32(msg.byte_add(P_MOB).addr()));
            e.vcall(this.addr(), SLOT_2, &args![mob]);
            true
        }
        CASE => {
            e.vcall(this.addr(), SLOT_3, &args![end_arg]);
            false
        }
        _ => true,
    }
}

// Typed from 008c8240
pub fn mobile_object_tasklet_data_run_to_completion(e: &mut Engine, this: Ptr, end_arg: u32) {
    const E_TYPE: u32 = 0x34;
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_1C: u32 = 0x1c;
    const SLOT: u32 = 0xc;
    e.mem.set_u32(this.byte_add(E_TYPE).addr(), end_arg);
    e.with_stack(FRAME_BYTES, |e, buffer| {
        let msg = buffer;
        engine_core::typed_call!(
            super::FAMILY,
            0x008c_8190,
            super::lifecycle::aitaskmanager_initialize(e, crate::word_as(msg))
        );
        loop {
            if !(e.vcall(this.addr() + FIELD_1C, SLOT, &args![msg]).bool()) {
                return;
            }
            if !engine_core::typed_call!(
                super::FAMILY,
                0x008c_81c0,
                aitaskmanager_get_ui_count(
                    e,
                    crate::word_as(this),
                    crate::word_as(msg),
                    crate::word_as(end_arg)
                ); inline)
            {
                return;
            }
        }
    });
}

// Typed from 008ca010
pub fn ai_task_queue_push(e: &mut Engine, this: Ptr, item: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const SLOT: u32 = 4;
    e.vcall(this.addr() + FIELD_1C, SLOT, &args![item]);
}

// Typed from 008ca040
pub fn ai_task_queue_push_end(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_1C: u32 = 0x1c;
    const SLOT: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, msg| {
        engine_core::typed_call!(
            super::FAMILY,
            0x008c_8190,
            super::lifecycle::aitaskmanager_initialize(e, crate::word_as(msg))
        );
        e.vcall(this.addr() + FIELD_1C, SLOT, &args![msg]);
    });
}

// Typed from 008d45f0
pub fn creature_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0108_70ac;
    const FIELD_18: u32 = 0x18;
    const VTABLE_2: u32 = 0x0108_70a0;
    const FIELD_88: u32 = 0x88;
    const VTABLE_3: u32 = 0x0108_704c;
    const FIELD_94: u32 = 0x94;
    const VTABLE_4: u32 = 0x0108_7014;
    const FIELD_A4: u32 = 0xa4;
    const VTABLE_5: u32 = 0x0108_6fe4;
    const FIELD_A8: u32 = 0xa8;
    const VTABLE_6: u32 = 0x0108_6f9c;
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_18, VTABLE_2),
        (FIELD_88, VTABLE_3),
        (FIELD_94, VTABLE_4),
        (FIELD_A4, VTABLE_5),
        (FIELD_A8, VTABLE_6),
    ] {
        e.mem.set_u32(this.addr() + offset, vtable);
    }
    if !engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(this))
    ) {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x008d_47d0, crate::dispatch::forward::creature_forward_refr_set_3d(e, crate::word_as(this), 0u32, crate::word_as(0u8)); words this, 0u32, 0u8);
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0087_dcb0,
        super::actor_core::destroy(e, crate::word_as(this))
    );
}

// Typed from 008d46a0
pub fn creature_query_get_base_object(e: &mut Engine, this: Ptr) -> i32 {
    let base = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let word = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_fef0,
        crate::forms::methods::tesattackdamageform_query_cast(e, crate::word_as(base))
    ))
    .u16();
    let fatigue = engine_core::typed_call!(super::FAMILY, 0x0089_3530, super::actor_p3::actor_get_fatigue_percentage(e, crate::word_as(this)); registers this).f64();
    let fatigue = engine_core::x87::x87_quiet_bits(crate::native::to_float(fatigue).to_bits());
    let value = e
        .call(0x0064_6250, &engine_core::args![fatigue, u32::from(word)])
        .f64();
    let value = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        crate::native::to_float(value).to_bits(),
    )));
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ))
    .i32()
}

// Typed from 008d4eb0
pub fn query_argument(e: &mut Engine, this: u32) -> f32 {
    const ARGUMENT: u32 = 3;
    component_scaled_group_value(e, this, ARGUMENT)
}

// Typed from 008d4f10
pub fn query_argument_2(e: &mut Engine, this: u32) -> f32 {
    const ARGUMENT: u32 = 7;
    component_scaled_group_value(e, this, ARGUMENT)
}

// Typed from 008d4f70
pub fn query_get_anim_group(e: &mut Engine, this: u32, group: u32) -> f64 {
    const SLOT: u32 = 0x1e4;
    const DEFAULT_FLOAT: u32 = 0x0101_e340;
    const FIELD_68: u32 = 0x68;
    const SLOT_2: u32 = 0x148;
    if e.vcall(this, SLOT, &args![]).u32() == 0 {
        return f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            e.mem.u32(DEFAULT_FLOAT),
        )));
    }
    let inner = e.mem.u32(this + FIELD_68);
    let kind = e.vcall(inner, SLOT_2, &args![]).u32();
    let anim_group = e
        .call(0x0089_7910, &args![this, group, kind, 1u32, 0u32])
        .u16();
    let animation = e.vcall(this, SLOT, &args![]).u32();
    let value = i16::from_ne_bytes(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::animation::FAMILY, 0x0049_4300, crate::animation::anim_object::group_speed_as_int(e, crate::word_as(animation), crate::word_as(u32::from(anim_group))); registers animation, u32::from(anim_group)))
            .u16()
            .to_ne_bytes(),
    );
    f64::from(value)
}

// Typed from 008d5100
pub fn character_progression_reward_experience(e: &mut Engine, _unused_0: Ptr, experience: i32) {
    const PLAYER_POINTER: u32 = 0x011d_ea3c;
    const MAX_LEVEL_SETTING: u32 = 0x011d_0c60;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 9;
    const LEVEL_UP_SOUND: u32 = 0x0106_f354;
    const ARGUMENT_2: u32 = 0x121;
    const STEP: u32 = 0xa4;
    const SLOT: u32 = 8;
    const ARGUMENT_3: u32 = 0x18;
    const SLOT_2: u32 = 0x3a8;
    let player = e.mem.u32(PLAYER_POINTER);
    let level = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0087_f9f0,
        super::actor_core_values::base_calculated_level(e, crate::word_as(player))
    ))
    .u16();
    let cap_address = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(MAX_LEVEL_SETTING))
    );
    if i32::from(level) >= e.mem.i32(cap_address) {
        return;
    }
    let amount_bits = crate::native::to_float(f64::from(experience)).to_bits();
    let amount_bits = e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), amount_bits);
        let player = e.mem.u32(PLAYER_POINTER);
        e.call(0x005e_58f0, &args![ARGUMENT, player, slot]);
        e.mem.u32(slot.addr())
    });
    let audio = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x00ad_7fa0,
        crate::audio::bsaudio::bs_audio_precache(
            e,
            crate::word_as(audio),
            crate::word_as(LEVEL_UP_SOUND),
            crate::word_as(ARGUMENT_2)
        )
    );
    let adjusted = e
        .call(
            0x004e_4430,
            &args![engine_core::x87::x87_quiet_bits(amount_bits)],
        )
        .f64();
    let mut reward = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, adjusted)
    ))
    .i32();
    let player = e.mem.u32(PLAYER_POINTER);
    let current = e
        .vcall(player.wrapping_add(STEP), SLOT, &args![ARGUMENT_3])
        .i32();
    let total = current.wrapping_add(reward);
    let cap_address = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(MAX_LEVEL_SETTING))
    );
    let cap = e.mem.u32(cap_address);
    let required = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_8b50,
        crate::forms::actor_forms::game_play_formulas_get_required_experience_points(
            e,
            crate::word_as(cap)
        )
    );
    if total > required {
        reward = reward.wrapping_sub(total.wrapping_sub(required));
    }
    let player = e.mem.u32(PLAYER_POINTER);
    e.vcall(player, SLOT_2, &args![ARGUMENT_3, reward, 0u32]);
}

// Typed from 008d55e0
pub fn test_get_level(e: &mut Engine, this: u32, level: u32) -> bool {
    const OBJECT: u32 = 0x011d_ea3c;
    const LEVEL_LIMIT_OWNER: u32 = 0x011d_0c60;
    const FIELD_A4: u32 = 0xa4;
    const SLOT: u32 = 8;
    const EXPERIENCE_INDEX: u32 = 0x18;
    let object = e.mem.u32(OBJECT);
    let current = i32::from(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x0087_f9f0,
            super::actor_core_values::base_calculated_level(e, crate::word_as(object))
        ))
        .u16(),
    );
    let limit = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(LEVEL_LIMIT_OWNER))
    );
    if current >= e.mem.i32(limit) {
        return false;
    }
    let required = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_8b50,
        crate::forms::actor_forms::game_play_formulas_get_required_experience_points(
            e,
            crate::word_as(level)
        )
    );
    let object = e.mem.u32(OBJECT);
    let experience = e
        .vcall(object + FIELD_A4, SLOT, &args![EXPERIENCE_INDEX])
        .i32();
    if experience < required {
        return false;
    }
    e.mem.set_u8(this, 1);
    true
}

// Typed from 008d5750
pub fn followerbarks_get_i32(_e: &mut Engine, kind: u32) -> i32 {
    const VALUE: i32 = 0x50;
    const CASE: u32 = 2;
    const VALUE_2: i32 = 0x28;
    const CASE_2: u32 = 3;
    const VALUE_3: i32 = 0x64;
    const CASE_3: u32 = 4;
    const VALUE_4: i32 = 0x32;
    const CASE_4: u32 = 5;
    const VALUE_5: i32 = 0x3c;
    const CASE_5: u32 = 6;
    const VALUE_6: i32 = 0xa;
    const CASE_6: u32 = 7;
    const VALUE_7: i32 = 0x46;
    const CASE_7: u32 = 8;
    const CASE_8: u32 = 9;
    const VALUE_8: i32 = 0x1e;
    const CASE_9: u32 = 0xa;
    const VALUE_9: i32 = 0x14;
    const CASE_10: u32 = 0xb;
    const VALUE_10: i32 = 0x5a;
    const CASE_11: u32 = 0xc;
    const VALUE_11: i32 = 0xf;
    const CASE_12: u32 = 0xd;
    const VALUE_12: i32 = 5;
    match kind {
        0 => VALUE,
        1 => VALUE,
        CASE => VALUE_2,
        CASE_2 => VALUE_3,
        CASE_3 => VALUE_4,
        CASE_4 => VALUE_5,
        CASE_5 => VALUE_6,
        CASE_6 => VALUE_7,
        CASE_7 => VALUE_7,
        CASE_8 => VALUE_8,
        CASE_9 => VALUE_9,
        CASE_10 => VALUE_10,
        CASE_11 => VALUE_11,
        CASE_12 => VALUE_12,
        _ => 0,
    }
}

// Typed from 008d5830
pub fn get_u32(_e: &mut Engine, kind: u32) -> u32 {
    const VALUE: u32 = 0x5dc;
    const CASE: u32 = 2;
    const CASE_2: u32 = 3;
    const CASE_3: u32 = 0xb;
    const VALUE_2: u32 = 0x1f4;
    const CASE_4: u32 = 4;
    const CASE_5: u32 = 6;
    const VALUE_3: u32 = 0x0002_bf20;
    const CASE_6: u32 = 5;
    const VALUE_4: u32 = 0x0001_d4c0;
    const CASE_7: u32 = 7;
    const CASE_8: u32 = 8;
    const CASE_9: u32 = 0xa;
    const VALUE_5: u32 = 0x3e8;
    const CASE_10: u32 = 9;
    const VALUE_6: u32 = 0xea60;
    const CASE_11: u32 = 0xc;
    const VALUE_7: u32 = 0x4e20;
    const CASE_12: u32 = 0xd;
    const VALUE_8: u32 = 0xbb8;
    match kind {
        0 | 1 => VALUE,
        CASE | CASE_2 | CASE_3 => VALUE_2,
        CASE_4 | CASE_5 => VALUE_3,
        CASE_6 => VALUE_4,
        CASE_7 | CASE_8 | CASE_9 => VALUE_5,
        CASE_10 => VALUE_6,
        CASE_11 => VALUE_7,
        CASE_12 => VALUE_8,
        _ => VALUE_2,
    }
}

// Typed from 008d5910
pub fn follower_barks_get_bark_topic_by_type(e: &mut Engine, kind: u32) -> u32 {
    const RECORD: u32 = 0x0108_7688;
    const RECORD_2: u32 = 0x0108_767c;
    const CASE: u32 = 2;
    const RECORD_3: u32 = 0x0106_4cdc;
    const CASE_2: u32 = 4;
    const RECORD_4: u32 = 0x0108_764c;
    const CASE_3: u32 = 5;
    const RECORD_5: u32 = 0x0108_7658;
    const CASE_4: u32 = 6;
    const CASE_5: u32 = 7;
    const RECORD_6: u32 = 0x0108_7674;
    const CASE_6: u32 = 8;
    const RECORD_7: u32 = 0x0108_7668;
    const CASE_7: u32 = 9;
    const RECORD_8: u32 = 0x0108_7638;
    const CASE_8: u32 = 0xa;
    const RECORD_9: u32 = 0x0108_7628;
    const CASE_9: u32 = 0xb;
    const RECORD_10: u32 = 0x0106_37c0;
    const CASE_10: u32 = 0xc;
    const RECORD_11: u32 = 0x0108_7614;
    const CASE_11: u32 = 0xd;
    const RECORD_12: u32 = 0x0108_7604;
    const TOPIC_SOURCE_TYPE: u32 = 0x0118_3028;
    const TOPIC_TARGET_TYPE: u32 = 0x0118_4720;
    let editor_id = match kind {
        0 => RECORD,
        1 => RECORD_2,
        CASE => RECORD_3,
        CASE_2 => RECORD_4,
        CASE_3 => RECORD_5,
        CASE_4 => RECORD_3,
        CASE_5 => RECORD_6,
        CASE_6 => RECORD_7,
        CASE_7 => RECORD_8,
        CASE_8 => RECORD_9,
        CASE_9 => RECORD_10,
        CASE_10 => RECORD_11,
        CASE_11 => RECORD_12,
        _ => {
            return 0;
        }
    };
    let form = e.call(0x0048_3a00, &args![editor_id]).u32();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TOPIC_SOURCE_TYPE),
            crate::word_as(TOPIC_TARGET_TYPE),
            0u32
        )
    )
}

// Typed from 008d6fc0
pub fn highprocess_update_time_stamp_value(e: &mut Engine, this: Ptr, source: Ptr) {
    const E_DETECTION_LEVEL: u32 = 4;
    const B_LINEOF_SIGHT: u32 = 0x1e;
    const I_LEVEL: u32 = 8;
    const B360VIEW: u32 = 0x1c;
    const BCOMBAT: u32 = 0x1d;
    const I_DETECTED_EVENT_LEVEL: u32 = 0x20;
    const B_EVALUATED: u32 = 0x1f;
    const FIELD_18: u32 = 0x18;
    const MAX_FLOAT: u32 = 0x0108_7820;
    const COUNT: u32 = 3;
    const VALUE: u32 = 0xc;
    const VALUE_2: u32 = 4;
    const F_LAST_TIME_DETECTED: u32 = 0x18;
    let v = Ptr::<()>::new(e.mem.u32(source.addr()));
    e.mem.set_u32(this.addr(), v.addr());
    let v = e.mem.i32(source.byte_add(E_DETECTION_LEVEL).addr());
    e.mem.set_i32(this.byte_add(E_DETECTION_LEVEL).addr(), v);
    let v = e.mem.u8(source.byte_add(B_LINEOF_SIGHT).addr());
    e.mem.set_u8(this.byte_add(B_LINEOF_SIGHT).addr(), v);
    let v = e.mem.i32(source.byte_add(I_LEVEL).addr());
    e.mem.set_i32(this.byte_add(I_LEVEL).addr(), v);
    let v = e.mem.u8(source.byte_add(B360VIEW).addr());
    e.mem.set_u8(this.byte_add(B360VIEW).addr(), v);
    let v = e.mem.u8(source.byte_add(BCOMBAT).addr());
    e.mem.set_u8(this.byte_add(BCOMBAT).addr(), v);
    let v = e.mem.u32(source.byte_add(I_DETECTED_EVENT_LEVEL).addr());
    e.mem
        .set_u32(this.byte_add(I_DETECTED_EVENT_LEVEL).addr(), v);
    let v = e.mem.u8(source.byte_add(B_EVALUATED).addr());
    e.mem.set_u8(this.byte_add(B_EVALUATED).addr(), v);
    let stamp = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7f50,
        crate::pathing::search::first_float(e, crate::word_as(source.addr() + FIELD_18))
    );
    let limit = -f64::from(e.mem.f32(MAX_FLOAT));
    if limit < stamp {
        for word in 0..COUNT {
            let offset = VALUE + VALUE_2 * word;
            let v = e.mem.u32(source.addr() + offset);
            e.mem.set_u32(this.addr() + offset, v);
        }
        let v = e.mem.u32(source.byte_add(F_LAST_TIME_DETECTED).addr());
        e.mem.set_u32(this.byte_add(F_LAST_TIME_DETECTED).addr(), v);
    }
}

// Typed from 008d7f80
pub fn highprocess_test_clock(e: &mut Engine, this: Ptr) -> bool {
    const F_DELAY: u32 = 4;
    let now = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_5dd0, crate::cell_refs::fields::extradataobjects_read_hit_clock(e); registers ).f64();
    let elapsed = (x87_step(now) - f64::from(e.mem.f32(this.addr()))).value();
    f64::from(e.mem.f32(this.byte_add(F_DELAY).addr())) < elapsed
}

// Typed from 008d8350
pub fn middle_high_process_add_gun_drift(e: &mut Engine, this: Ptr, amount: f32) {
    const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
    const FIELD_1D0: u32 = 0x1d0;
    let factor = e.mem.f64(DEGREES_TO_RADIANS);
    let current = f64::from(e.mem.f32(this.addr() + FIELD_1D0));
    let result = (x87_step(current) - (x87_step(f64::from(amount)) * factor)).value();
    e.mem
        .set_f32(this.addr() + FIELD_1D0, crate::native::to_float(result));
}

// Typed from 008d8960
pub fn middle_high_process_add_radiation_magic_delta(e: &mut Engine, this: Ptr, delta: f32) {
    const FIELD_238: u32 = 0x238;
    let current = f64::from(e.mem.f32(this.addr() + FIELD_238));
    e.mem.set_f32(
        this.addr() + FIELD_238,
        crate::native::to_float(current + f64::from(delta)),
    );
}

// Typed from 008d8990
pub fn middle_high_process_remove_radiation_magic_delta(e: &mut Engine, this: Ptr, delta: f32) {
    const FIELD_238: u32 = 0x238;
    let current = f64::from(e.mem.f32(this.addr() + FIELD_238));
    e.mem.set_f32(
        this.addr() + FIELD_238,
        crate::native::to_float(current - f64::from(delta)),
    );
}

// Typed from 008d90b0
pub fn high_process_mod_aware_player_timer(e: &mut Engine, this: Ptr, delta: f32) {
    const FIELD_34C: u32 = 0x34c;
    let timer = e.mem.f32(this.addr() + FIELD_34C);
    e.mem.set_f32(
        this.addr() + FIELD_34C,
        crate::native::to_float(f64::from(timer) + f64::from(delta)),
    );
}

// Typed from 008d97a0
pub fn high_process_get_radiation_delta(e: &mut Engine, this: Ptr) -> f32 {
    const F_HIGHEST_RADIATION: u32 = 0x440;
    const FIELD_234: u32 = 0x234;
    let highest = e.mem.f32(this.byte_add(F_HIGHEST_RADIATION).addr());
    let delta = e.mem.f32(this.addr() + FIELD_234);
    if highest > delta {
        highest
    } else {
        delta
    }
}

// Typed from 008db4c0
pub fn highprocess_set_offset(e: &mut Engine, this: Ptr, amount: f32) {
    const FIELD_80: u32 = 0x80;
    let current = e.mem.f32(this.addr() + FIELD_80);
    e.mem.set_f32(
        this.addr() + FIELD_80,
        crate::native::to_float(f64::from(current) + f64::from(amount)),
    );
}

// Typed from 008dd980
pub fn high_process_process_searchfor_target(e: &mut Engine, this: Ptr, actor: Ptr) {
    const SLOT: u32 = 0x27c;
    const LIMIT: i32 = 0x1e;
    const LOW_TARGET: u32 = 0x40;
    const SLOT_2: u32 = 0x8c;
    const FRAME_TIMER: u32 = 0x011f_6394;
    const FIELD_2E0: u32 = 0x2e0;
    const SLOT_3: u32 = 0x350;
    const ARGUMENT: u32 = 0x201;
    const SLOT_4: u32 = 0x118;
    const FRAME_BYTES: u32 = 0xc;
    const COUNT: u32 = 3;
    const STEP: u32 = 4;
    const FIELD_FC: u32 = 0xfc;
    let process = this.addr();
    let mut search = 0u32;
    let package = e.vcall(process, SLOT, &args![]).u32();
    if (package != 0)
        && (engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        ) == LIMIT)
    {
        search = e.vcall(process, SLOT, &args![]).u32();
    } else {
        if package == 0 {
            return;
        }
    }
    if e.mem.u32(process + LOW_TARGET) == 0 {
        e.vcall(process, SLOT_2, &args![actor]);
    }
    engine_core::typed_call!(super::FAMILY, 0x008a_5e40, super::actor_alert::set_alert(e, crate::word_as(actor), 1u8); words actor, 1u32);
    let frame = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(FRAME_TIMER))
    );
    let timer = (x87_step(frame) + f64::from(e.mem.f32(process + FIELD_2E0))).single();
    e.mem.set_f32(process + FIELD_2E0, timer);
    e.vcall(process, SLOT_3, &args![actor, ARGUMENT, 1u32]);
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x008b_3bb0,
        super::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
    ))
    .bool()
    {
        return;
    }
    e.vcall(process, SLOT_4, &args![1u32]);
    e.with_stack(FRAME_BYTES, |e, location| {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009f_6900,
            crate::ai::searchpackage::search_package_calculate_location_to_examine(
                e,
                crate::word_as(search),
                crate::word_as(location),
                crate::word_as(actor)
            )
        );
        let target = e.mem.u32(process + LOW_TARGET);
        let world_space = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(target)
            )
        );
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(target))
        );
        let set = e
            .call(
                0x008b_3690,
                &args![actor, location, cell, world_space, 0.0f32, 0u32],
            )
            .bool();
        if set {
            for word in 0..COUNT {
                let value = e.mem.u32(location.addr() + word * STEP);
                e.mem.set_u32((process + FIELD_FC) + word * STEP, value);
            }
        }
    });
}

// Typed from 008df060
pub fn high_process_process_surface(e: &mut Engine, this: Ptr, actor: Ptr) {
    const SLOT: u32 = 0x214;
    const SURFACE_HEIGHT_OFFSET: u32 = 0x0101_81e8;
    const SLOT_2: u32 = 0x1f4;
    const FRAME_BYTES: u32 = 0xc;
    const COUNT: u32 = 3;
    const STEP: u32 = 4;
    const FIELD_8: u32 = 8;
    const FRAME_BYTES_2: u32 = 0xb4;
    let process = this.addr();
    if actor.is_null() {
        return;
    }
    let a = actor.addr();
    if engine_core::typed_call!(
        super::FAMILY,
        0x0087_f660,
        super::actor_core_values::check_breath_timer(e, crate::word_as(actor))
    ) {
        e.vcall(process, SLOT, &args![]);
        engine_core::typed_call!(
            super::FAMILY,
            0x008b_3ab0,
            super::actor_pathing::stop_moving(e, crate::word_as(actor))
        );
        return;
    }
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x008b_3bb0,
        super::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
    ))
    .bool()
    {
        return;
    }
    let rise = e.mem.f32(SURFACE_HEIGHT_OFFSET);
    let position_slot = e.vcall(a, SLOT_2, &args![]).u32();
    e.with_stack(FRAME_BYTES, |e, position| {
        for word in 0..COUNT {
            let value = e.mem.u32(position_slot + word * STEP);
            e.mem.set_u32(position.addr() + word * STEP, value);
        }
        let water = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_b0a0, crate::cell_refs::reference_streams::tes_object_refr_get_relevant_water_height(e, crate::word_as(actor)))).f64();
        let height = (x87_step(water) + f64::from(rise)).single();
        e.mem.set_f32(position.addr() + FIELD_8, height);
        e.with_stack(FRAME_BYTES_2, |e, request| {
            engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_2420, crate::pathing::requests::request_construct(e, crate::word_as(request)));
            let world_space = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(actor)));
            let cell = engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(actor)));
            engine_core::typed_call!(super::FAMILY, 0x008b_3880, super::actor_pathing::build_request(e, crate::word_as(actor), crate::word_as(request), crate::word_as(position), crate::word_as(cell), crate::word_as(world_space), crate::word_as(rise), 0u32));
            engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_2960, crate::pathing::requests::set_goal_z_delta(e, crate::word_as(request), crate::word_as(rise)));
            engine_core::typed_call!(super::FAMILY, 0x008d_f1c0, super::fields::highprocess_write_u8_at_a1(e, crate::word_as(request), crate::word_as(1u8)); words request, 1u8);
            engine_core::typed_call!(super::FAMILY, 0x008b_3630, super::actor_pathing::set_pathfinding_goal(e, crate::word_as(actor), crate::word_as(request)));
            engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_2620, crate::pathing::requests::request_dtor(e, crate::word_as(request)));
        });
    });
}

// Typed from 008e26a0
pub fn get_offset(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_E0: u32 = 0xe0;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    let bits = e.mem.u32(this.addr() + FIELD_E0);
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(bits))) < e.mem.f64(ZERO_DOUBLE) {
        0.0f32
    } else {
        f32::from_bits(engine_core::x87::x87_quiet_bits(bits))
    }
}

// Typed from 008e40a0
pub fn high_process_reduce_detection_timer(e: &mut Engine, this: Ptr) {
    const FRAME_TIMER: u32 = 0x011f_6394;
    const FIELD_2F8: u32 = 0x2f8;
    let frame = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(FRAME_TIMER))
    );
    let timer = e.mem.f32(this.addr() + FIELD_2F8);
    e.mem.set_f32(
        this.addr() + FIELD_2F8,
        (x87_step(f64::from(timer)) - frame).single(),
    );
}

// Typed from 008eedc0
pub fn high_process_mod_detection_modifier_timer(e: &mut Engine, this: Ptr) {
    const FRAME_TIMER: u32 = 0x011f_6394;
    const F_DETECTION_MODIFIER_TIMER: u32 = 0x3c0;
    let frame = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(FRAME_TIMER))
    );
    let timer = e.mem.f32(this.byte_add(F_DETECTION_MODIFIER_TIMER).addr());
    e.mem.set_f32(
        this.byte_add(F_DETECTION_MODIFIER_TIMER).addr(),
        (x87_step(f64::from(timer)) - frame).single(),
    );
}

// Typed from 008fe8f0
pub fn high_process_fade_in(e: &mut Engine, this: Ptr, _unused_0: u32, flag: u8) {
    const FADE_STATE: u32 = 0x3e8;
    const LIMIT: u32 = 6;
    const LIMIT_2: u32 = 5;
    const VALUE: u32 = 3;
    const FADE_REFERENCE: u32 = 0x3f0;
    const ONE_DOUBLE: u32 = 0x0101_2070;
    const FADE_ALPHA: u32 = 0x3ec;
    let base = this.addr();
    let state = e.mem.u32(base + FADE_STATE);
    if (state == LIMIT) || (state == LIMIT_2) {
        return;
    }
    e.mem
        .set_u32(base + FADE_STATE, if flag != 0 { VALUE } else { 1 });
    e.mem.set_u32(base + FADE_REFERENCE, 0);
    let one = e.mem.f64(ONE_DOUBLE);
    if f64::from(e.mem.f32(base + FADE_ALPHA)) >= one {
        e.mem.set_f32(base + FADE_ALPHA, 0.0f32);
    }
}

// Typed from 008fe960
pub fn high_process_fade_out(e: &mut Engine, this: Ptr, _unused_0: u32, reference: u32, flag: u8) {
    const FADE_STATE: u32 = 0x3e8;
    const LIMIT: u32 = 6;
    const LIMIT_2: u32 = 5;
    const VALUE: u32 = 4;
    const VALUE_2: u32 = 2;
    const FADE_REFERENCE: u32 = 0x3f0;
    let base = this.addr();
    let state = e.mem.u32(base + FADE_STATE);
    if (state == LIMIT) || (state == LIMIT_2) {
        return;
    }
    e.mem
        .set_u32(base + FADE_STATE, if flag != 0 { VALUE } else { VALUE_2 });
    if reference != 0 {
        e.mem.set_u32(base + FADE_REFERENCE, reference);
    }
    component_restart_fade_alpha(e, base);
}

// Typed from 008fe9e0
pub fn high_process_fade_out_and_move(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    cell: u32,
    x: f32,
    y: f32,
    z: f32,
) {
    const FADE_STATE: u32 = 0x3e8;
    const LIMIT: u32 = 6;
    const LIMIT_2: u32 = 5;
    const VALUE: u32 = 7;
    const ARGUMENT: u32 = 0x10;
    const FADE_MOVE: u32 = 0x3f4;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    let state = e.mem.u32(base + FADE_STATE);
    if (state == LIMIT) || (state == LIMIT_2) {
        return;
    }
    e.mem.set_u32(base + FADE_STATE, VALUE);
    engine_core::typed_call!(
        super::FAMILY,
        0x008b_3ab0,
        super::actor_pathing::stop_moving(e, crate::word_as(actor))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0089_5110,
        super::actor_p3::actor_pick_animations(e, crate::word_as(actor), 1.0f32, 1.0f32)
    );
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    e.mem.set_u32(base + FADE_MOVE, block);
    e.mem.set_u32(block, cell);
    e.mem.set_f32(block + FIELD_4, x);
    e.mem.set_f32(block + FIELD_8, y);
    e.mem.set_f32(block + FIELD_C, z);
    component_restart_fade_alpha(e, base);
}

// Typed from 008feab0
pub fn high_process_fade_and_delete(e: &mut Engine, this: Ptr, actor: u32) {
    const ARGUMENT: u32 = 6;
    component_fade_and_stop(e, this, actor, ARGUMENT);
}

// Typed from 008feb60
pub fn high_process_fade_and_disable(e: &mut Engine, this: Ptr, actor: u32) {
    const ARGUMENT: u32 = 5;
    component_fade_and_stop(e, this, actor, ARGUMENT);
}

// Typed from 00901400
pub fn high_process_can_set_default_head_track_target(e: &mut Engine, this: Ptr) -> bool {
    const LIMIT: u32 = 6;
    const HEAD_TRACKING_TARGET_FLAGS: u32 = 0x410;
    const SLOT: u32 = 0x264;
    const GLOBAL: u32 = 0x0101_2060;
    let base = this.addr();
    for index in (1..LIMIT).rev() {
        if (e.mem.u8((base + HEAD_TRACKING_TARGET_FLAGS) + index)) != 0 {
            return false;
        }
    }
    let value = e.vcall(base, SLOT, &args![]).f64();
    value < e.mem.f64(GLOBAL)
}

// Typed from 009014d0
pub fn high_process_on_new_head_track_target(e: &mut Engine, this: Ptr) {
    const LIMIT: u32 = 6;
    const HEAD_TRACKING_TARGET_FLAGS: u32 = 0x410;
    const HEAD_TRACKING_TARGETS: u32 = 0x3f8;
    const VALUE: u32 = 4;
    const FIELD_41C: u32 = 0x41c;
    const FIELD_420: u32 = 0x420;
    let base = this.addr();
    let mut current = 0u32;
    for index in (0..LIMIT).rev() {
        if (e.mem.u8((base + HEAD_TRACKING_TARGET_FLAGS) + index)) != 0 {
            current = e.mem.u32((base + HEAD_TRACKING_TARGETS) + VALUE * index);
            break;
        }
    }
    if e.mem.u32(base + FIELD_41C) != current {
        e.mem.set_u8(base + FIELD_420, 0);
        e.mem.set_u32(base + FIELD_41C, current);
    }
}

// Typed from 00901550
pub fn high_process_update_head_track_targets(e: &mut Engine, this: Ptr) {
    const LIMIT: u32 = 6;
    const HEAD_TRACKING_TARGET_FLAGS: u32 = 0x410;
    const HEAD_TRACKING_TARGETS: u32 = 0x3f8;
    const VALUE: u32 = 4;
    let base = this.addr();
    let mut changed = false;
    for index in (0..LIMIT).rev() {
        if (e.mem.u8((base + HEAD_TRACKING_TARGET_FLAGS) + index)) == 0 {
            continue;
        }
        let target = e.mem.u32((base + HEAD_TRACKING_TARGETS) + VALUE * index);
        if (target == 0)
            || (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_0d80,
                engine_core::typed::leaf::form_flag_20(e, target)
            ))
        {
            e.mem.set_u8((base + HEAD_TRACKING_TARGET_FLAGS) + index, 0);
            e.mem
                .set_u32((base + HEAD_TRACKING_TARGETS) + VALUE * index, 0);
            changed = true;
        }
    }
    if changed {
        engine_core::typed_call!(
            super::FAMILY,
            0x0090_14d0,
            high_process_on_new_head_track_target(e, crate::word_as(this)); inline);
    }
}

// Typed from 009015f0
pub fn high_process_get_current_head_track_target(e: &mut Engine, this: Ptr) -> u32 {
    const LIMIT: u32 = 6;
    const HEAD_TRACKING_TARGET_FLAGS: u32 = 0x410;
    const HEAD_TRACKING_TARGETS: u32 = 0x3f8;
    const VALUE: u32 = 4;
    let base = this.addr();
    for index in (0..LIMIT).rev() {
        if (e.mem.u8((base + HEAD_TRACKING_TARGET_FLAGS) + index)) != 0 {
            return e.mem.u32((base + HEAD_TRACKING_TARGETS) + VALUE * index);
        }
    }
    0
}

// Typed from 00901660
pub fn high_process_get_current_head_track_type(e: &mut Engine, this: Ptr) -> u32 {
    const LIMIT: u32 = 6;
    const HEAD_TRACKING_TARGET_FLAGS: u32 = 0x410;
    let base = this.addr();
    for index in (0..LIMIT).rev() {
        if (e.mem.u8((base + HEAD_TRACKING_TARGET_FLAGS) + index)) != 0 {
            return index;
        }
    }
    0
}

// Typed from 009016a0
pub fn high_process_get_current_head_track_type_string(e: &mut Engine, this: Ptr) -> u32 {
    const SLOT: u32 = 0x67c;
    const RECORD: u32 = 0x0104_e6a0;
    const RECORD_2: u32 = 0x0108_83ec;
    const CASE: u32 = 2;
    const RECORD_3: u32 = 0x0108_83e4;
    const CASE_2: u32 = 3;
    const RECORD_4: u32 = 0x0108_83dc;
    const CASE_3: u32 = 4;
    const RECORD_5: u32 = 0x0108_83d4;
    const RECORD_6: u32 = 0x0101_a6c0;
    match e.vcall(this.addr(), SLOT, &args![]).u32() {
        0 => RECORD,
        1 => RECORD_2,
        CASE => RECORD_3,
        CASE_2 => RECORD_4,
        CASE_3 => RECORD_5,
        _ => RECORD_6,
    }
}

// Typed from 00903160
pub fn highprocess_set_offset_2(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD_10: u32 = 0x10;
    let sum = (x87_step(f64::from(e.mem.f32(this.addr() + FIELD_10))) + f64::from(value)).value();
    e.mem
        .set_f32(this.addr() + FIELD_10, crate::native::to_float(sum));
}

// Typed from 0091ab30
pub fn middle_high_process_get_target_for_package(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    package: u32,
) -> u32 {
    const SLOT: u32 = 0x22c;
    const CASE: u32 = 2;
    const CASE_2: u32 = 7;
    const CASE_3: u32 = 0xd;
    const ARGUMENT: u32 = 0x40;
    const CASE_4: u32 = 0xf;
    const CASE_5: u32 = 0x1c;
    let p = this.addr();
    let mut result = 0u32;
    let current = e.vcall(p, SLOT, &args![]).u32() == package;
    let kind = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(package))
    ))
    .u32();
    match kind {
        1 | CASE | CASE_2 => {
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_8ec0,
                crate::forms::package_place::target_is_actor(
                    e,
                    crate::word_as(package),
                    crate::word_as(actor)
                )
            ) {
                result = engine_core::typed_call!(crate::forms::FAMILY, 0x0067_80e0, crate::forms::package_place::follow_target(e, crate::word_as(package), crate::word_as(actor), 0u8); words package, actor, 0u32);
            }
        }
        CASE_3 => {
            if current {
                let data = engine_core::typed_call!(
                    super::FAMILY,
                    0x008d_0430,
                    super::base_process::running_package_word(e, crate::word_as(p))
                );
                if data != 0 {
                    result = engine_core::typed_call!(
                        super::FAMILY,
                        0x009f_3390,
                        super::components::patrol_actor_package_data_get_current_reference(
                            e,
                            crate::word_as(data)
                        )
                    );
                }
            }
            if e.mem.u32(p.wrapping_add(ARGUMENT)) == 0 {
                result = engine_core::typed_call!(
                    super::FAMILY,
                    0x009f_2d40,
                    super::components::patrol_actor_package_data_get_initial_reference_for_setup(
                        e,
                        crate::word_as(actor),
                        crate::word_as(package)
                    )
                );
            }
        }
        CASE_4 => {
            let data = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0067_1d10,
                engine_core::typed::leaf::word_at_30(e, package)
            );
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0068_0020,
                crate::forms::package_target::targ_reference(e, crate::word_as(data))
            ) == actor
            {
                result = actor;
            } else {
                let data = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0067_1d10,
                    engine_core::typed::leaf::word_at_30(e, package)
                );
                result = e
                    .inline_helper()
                    .call(0x0091_ae00, &args![this, actor, package, data])
                    .u32();
            }
        }
        CASE_5 => {
            result = engine_core::typed_call!(
                super::FAMILY,
                0x008d_80e0,
                super::operations::dialogue_package_get_target_of_conversation(
                    e,
                    crate::word_as(package)
                )
            )
            .addr();
        }
        _ => {
            let data = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0067_1d10,
                engine_core::typed::leaf::word_at_30(e, package)
            );
            result = e
                .inline_helper()
                .call(0x0091_ae00, &args![this, actor, package, data])
                .u32();
        }
    };
    result
}

// Typed from 0091dd30
pub fn middle_high_process_process_combat_one_hour(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    _unused_2: u32,
) -> bool {
    const COMBAT_ROUNDS_SETTING: u32 = 0x011c_d6cc;
    const COMBAT_ONE_HOUR_FACTOR: u32 = 0x0101_db80;
    const ARGUMENT: u32 = 0x40;
    const SLOT: u32 = 0x8c;
    const SLOT_2: u32 = 0x434;
    const COMBAT_ONE_HOUR_DISTANCE: u32 = 0x0104_84f0;
    const SLOT_3: u32 = 0x22c;
    const SLOT_4: u32 = 0x438;
    const ACCOMPANY_SECONDS: u32 = 0x0108_4838;
    const SLOT_5: u32 = 0x28;
    let p = this.addr();
    let setting = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(COMBAT_ROUNDS_SETTING))
    );
    let scaled =
        (x87_step(f64::from(e.mem.f32(setting))) * e.mem.f64(COMBAT_ONE_HOUR_FACTOR)).value();
    let mut rounds = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, scaled)
    ))
    .u32();
    if e.mem.u32(p.wrapping_add(ARGUMENT)) == 0 {
        e.vcall(p, SLOT, &args![actor]);
    }
    let target = component_cast_to_actor(e, e.mem.u32(p.wrapping_add(ARGUMENT)));
    let no_target = (e.mem.u32(p.wrapping_add(ARGUMENT)) == 0)
        || ({
            let form = e.mem.u32(p.wrapping_add(ARGUMENT));
            engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_0da0,
                engine_core::typed::leaf::form_flag_800(e, form)
            )
        });
    if no_target {
        e.vcall(actor, SLOT_2, &args![target]);
        engine_core::typed_call!(super::FAMILY, 0x0088_1680, super::actor_core_packages::end_interrupt_package(e, crate::word_as(actor), false); words actor, 0u32);
        return false;
    }
    let close = (target != 0)
        && ({
            let distance = engine_core::typed_call!(crate::refr_3d::FAMILY, 0x0057_23b0, crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(e, crate::word_as(actor), crate::word_as(target), 0u8, 0u8); registers actor, target, 0u32, 0u32).f64();
            distance < e.mem.f64(COMBAT_ONE_HOUR_DISTANCE)
        });
    if close
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, target)
        )) != 0)
    {
        while (rounds != 0) && (!e.vcall(actor, SLOT_3, &args![0u32]).bool()) {
            e.vcall(actor, SLOT_4, &args![]);
            if !e.vcall(target, SLOT_3, &args![0u32]).bool() {
                e.vcall(target, SLOT_4, &args![]);
            }
            rounds = rounds.wrapping_sub(1);
        }
    } else {
        let seconds = engine_core::x87::x87_quiet(e.mem.f32(ACCOMPANY_SECONDS));
        e.inline_helper()
            .call(0x0091_d3c0, &args![this, actor, seconds.to_bits(), 0u8]);
    }
    if (target != 0) && (!e.vcall(target, SLOT_3, &args![0u32]).bool()) {
        let target_process = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, target)
        );
        e.vcall(target_process, SLOT_5, &args![]);
    }
    false
}

// Typed from 0091e780
pub fn middle_high_process_set_weapon_flags(e: &mut Engine, this: Ptr) {
    const FIELD_124: u32 = 0x124;
    const FIELD_125: u32 = 0x125;
    const FIELD_126: u32 = 0x126;
    const ARGUMENT: u32 = 0x114;
    const CASE: u32 = 0xa;
    const CASE_2: u32 = 0xb;
    const CASE_3: u32 = 0xc;
    const CASE_4: u32 = 0xd;
    let p = this.addr();
    e.mem.set_u8(p + FIELD_124, 0);
    e.mem.set_u8(p + FIELD_125, 0);
    e.mem.set_u8(p + FIELD_126, 0);
    if e.mem.u32(p.wrapping_add(ARGUMENT)) != 0 {
        let weapon = e.mem.u32(p.wrapping_add(ARGUMENT));
        let form = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, weapon)
        );
        if form != 0 {
            match engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6390,
                crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(form))
            ))
            .u32()
            {
                CASE => e.mem.set_u8(p + FIELD_124, 1),
                CASE_2 | CASE_3 => e.mem.set_u8(p + FIELD_125, 1),
                CASE_4 => e.mem.set_u8(p + FIELD_126, 1),
                _ => {}
            };
        }
    }
}

// Typed from 00921350
pub fn middle_high_process_align_to_furniture_and_add_post_anim_sit_sleep(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
) {
    const FIELD_148: u32 = 0x148;
    const SLOT: u32 = 0x2c4;
    const SLOT_2: u32 = 0x614;
    const ARGUMENT: u32 = 4;
    let p = this.addr();
    let more = if (engine_core::typed_call!(super::FAMILY, 0x0088_43a0, super::actor_core_packages::can_move(e, crate::word_as(actor)); registers actor).u32().to_le_bytes()[0]) != 0 {
        let heading = crate::native::to_float(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_8650, crate::cell_refs::reference_updates::tesobjectrefr_get_offset(e, crate::word_as(p + FIELD_148)))).f64());
        let done = e
            .call(
                0x008b_b5c0,
                &args![actor, engine_core::x87::x87_quiet(heading).to_bits(), 0u32],
            )
            .u32()
            .to_le_bytes()[0];
        done == 0
    } else {
        let heading = crate::native::to_float(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_8650, crate::cell_refs::reference_updates::tesobjectrefr_get_offset(e, crate::word_as(p + FIELD_148)))).f64());
        e.vcall(
            actor,
            SLOT,
            &args![engine_core::x87::x87_quiet(heading).to_bits()],
        );
        true
    };
    if more {
        e.vcall(p, SLOT_2, &args![ARGUMENT]);
    }
}

// Typed from 009375b0
pub fn modifierlist_construct(e: &mut Engine, this: Ptr, kind: u8, value: f32) -> Ptr {
    e.mem.set_u8(this.addr(), kind);
    let bits = crate::native::to_float(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(value.to_bits()),
    )))
    .to_bits();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_5d90,
        crate::forms::region::set_second_float(e, crate::word_as(this), crate::word_as(bits))
    );
    this
}

// Typed from 00937730
pub fn modifier_list_get_modifier(e: &mut Engine, this: Ptr, kind: u8) -> f64 {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, found| {
        e.mem.set_u8(found.addr(), 0);
        engine_core::typed_call!(super::FAMILY, 0x0093_76e0, super::movement::modifier_value(e, crate::word_as(this), crate::word_as(u32::from(kind)), crate::word_as(found)); words this, u32::from(kind), found)
    })
}

// Typed from 00937870
pub fn modifierlist_test_modifier_value(e: &mut Engine, _unused_0: Ptr, modifier: u32) -> bool {
    const FRAME_BYTES: u32 = 8;
    const FIELD_3: u32 = 3;
    const FIELD_4: u32 = 4;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const ARGUMENT: u32 = 4;
    if modifier == 0 {
        return false;
    }
    e.with_stack(FRAME_BYTES, |e, local| {
        let kind_at = local.addr() + FIELD_3;
        let value_at = local.addr() + FIELD_4;
        let kind = engine_core::typed_call!(
            super::FAMILY,
            0x0093_73f0,
            super::movement::byte_at_0(e, crate::word_as(modifier))
        );
        e.mem.set_u8(kind_at, kind);
        let value = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_9130,
            crate::pathing::search::second_float(e, crate::word_as(modifier))
        );
        e.mem
            .set_u32(value_at, crate::native::to_float(value).to_bits());
        let save = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save),
                crate::word_as(kind_at),
                1u32
            )
        );
        let save = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save),
                crate::word_as(value_at),
                crate::word_as(ARGUMENT)
            )
        );
    });
    true
}

// Typed from 00937d30
pub fn modifierlist_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    e.mem.set_u8(this.addr(), 0);
    e.mem.set_u32(
        this.addr() + FIELD_4,
        crate::native::to_float(0.0f64).to_bits(),
    );
    this
}

// Typed from 0093ab80
pub fn playercharacter_invoke_global_object(e: &mut Engine, this: Ptr, amount: f32) {
    const GLOBAL_OBJECT: u32 = 0x011d_df38;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const SLOT: u32 = 0x3ac;
    const ARGUMENT: u32 = 0xc;
    if (engine_core::typed_call!(super::FAMILY, 0x0095_26b0, super::methods::player_character_is_god_mode(e); words this)
        != 0)
    {
        return;
    }
    let object = e.mem.u32(GLOBAL_OBJECT);
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(object))
    ) {
        return;
    }
    let zero = e.mem.f64(ZERO_DOUBLE);
    if f64::from(amount) > zero {
        e.vcall(this.addr(), SLOT, &args![ARGUMENT, -amount, 0u32]);
    }
}

// Typed from 0093abe0
pub fn actor_value_owner_update_actor_value_owner_base(
    e: &mut Engine,
    this: Ptr,
    out_first: Ptr,
    out_second: Ptr,
) {
    const ACTOR_VALUE_OWNER_BASE: u32 = 0xa4;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x2e;
    let second = engine_core::typed_call!(
        super::FAMILY,
        0x008a_0c20,
        super::actor_p3::fn_008a0c20(e, crate::word_as(this))
    );
    e.mem.set_f32(out_second.addr(), second);
    let first = e
        .vcall(this.addr() + ACTOR_VALUE_OWNER_BASE, SLOT, &args![ARGUMENT])
        .i32();
    e.mem
        .set_f32(out_first.addr(), crate::native::to_float(f64::from(first)));
}

// Typed from 0093ad30
pub fn playercharacter_query_ftol(e: &mut Engine, this: Ptr, actor_value: u32) -> i32 {
    const SLOT: u32 = 0x20;
    let value = e.vcall(this.addr(), SLOT, &args![actor_value]).f32();
    let converted = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6ce0, crate::crt::game_wrappers::floor_float(e, crate::word_as(value)); registers value).f64();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, converted)
    ))
    .i32()
}

// Typed from 0093ad60
pub fn player_character_get_permanent_actor_float_value(
    e: &mut Engine,
    this: Ptr,
    actor_value: u32,
) -> f32 {
    const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
    const ACTOR_VALUE_OWNER_BASE: u32 = 0xa4;
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0x48c;
    const SLOT_2: u32 = 0x18;
    const SLOT_3: u32 = 4;
    let value = if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_f060,
        crate::forms::ai_form::is_skill(e, crate::word_as(actor_value))
    ) {
        let singleton = e.mem.u32(PLAYER_SINGLETON);
        let derive_this = if singleton == 0 {
            0u32
        } else {
            singleton.wrapping_add(ACTOR_VALUE_OWNER_BASE)
        };
        let skill = e
            .call(0x0064_3c90, &args![derive_this, actor_value, 1u32])
            .f64();
        let player = this.addr().wrapping_sub(ACTOR_VALUE_OWNER_BASE);
        let modifier = e.with_stack(FRAME_BYTES, |e, flag| {
            e.vcall(player, SLOT, &args![actor_value, flag]).f64()
        });
        let sum = (x87_step(modifier) + skill).value();
        let base = e.vcall(this.addr(), SLOT_2, &args![actor_value]).f64();
        (x87_step(base) + sum).single()
    } else {
        let first = e.vcall(this.addr(), SLOT_3, &args![actor_value]).f64();
        let base = e.vcall(this.addr(), SLOT_2, &args![actor_value]).f64();
        (x87_step(base) + first).single()
    };
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0066_f190,
        crate::forms::actorvalue::actor_value_clamp_actor_value(
            e,
            crate::word_as(actor_value),
            crate::word_as(value)
        )
    ))
    .f32()
}

// Typed from 0093ae80
pub fn playercharacter_invoke_argument(
    e: &mut Engine,
    this: Ptr,
    actor_value: u32,
    amount: i32,
    source: Ptr,
) {
    const ARGUMENT: u32 = 0x100;
    if engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_6d70,
        crate::magic::effect_item_list::value_has_flag(
            e,
            crate::word_as(actor_value),
            crate::word_as(ARGUMENT)
        )
    ) {
        return;
    }
    let delta = e
        .call(0x0088_0850, &args![this, actor_value, amount, source])
        .i32();
    component_apply_actor_value_change(
        e,
        this,
        actor_value,
        crate::native::to_float(f64::from(delta)),
        delta < 0,
        0,
        source,
    );
}

// Typed from 0093afb0
pub fn playercharacter_invoke_argument_2(
    e: &mut Engine,
    this: Ptr,
    actor_value: u32,
    amount: f32,
    source: Ptr,
) {
    const ARGUMENT: u32 = 0x100;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    if engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_6d70,
        crate::magic::effect_item_list::value_has_flag(
            e,
            crate::word_as(actor_value),
            crate::word_as(ARGUMENT)
        )
    ) {
        return;
    }
    let delta = e
        .call(0x0088_0890, &args![this, actor_value, amount, source])
        .f32();
    let zero = e.mem.f64(ZERO_DOUBLE);
    component_apply_actor_value_change(
        e,
        this,
        actor_value,
        delta,
        (f64::from(delta)) < zero,
        0,
        source,
    );
}

// Typed from 0093b0f0
pub fn playercharacter_invoke_argument_3(
    e: &mut Engine,
    this: Ptr,
    actor_value: u32,
    amount: i32,
    source: Ptr,
) {
    const ARGUMENT: u32 = 0x100;
    if !e
        .call(
            0x0095_2730,
            &args![
                this,
                actor_value,
                crate::native::to_float(f64::from(amount))
            ],
        )
        .bool()
    {
        return;
    }
    if engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_6d70,
        crate::magic::effect_item_list::value_has_flag(
            e,
            crate::word_as(actor_value),
            crate::word_as(ARGUMENT)
        )
    ) {
        return;
    }
    let delta = e
        .call(0x0088_0850, &args![this, actor_value, amount, source])
        .i32();
    component_apply_actor_value_change(
        e,
        this,
        actor_value,
        crate::native::to_float(f64::from(delta)),
        delta < 0,
        1,
        source,
    );
}

// Typed from 0093b240
pub fn playercharacter_invoke_argument_4(
    e: &mut Engine,
    this: Ptr,
    actor_value: u32,
    amount: f32,
    source: Ptr,
) {
    const ARGUMENT: u32 = 0x100;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    if !e
        .call(0x0095_2730, &args![this, actor_value, amount])
        .bool()
    {
        return;
    }
    if engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_6d70,
        crate::magic::effect_item_list::value_has_flag(
            e,
            crate::word_as(actor_value),
            crate::word_as(ARGUMENT)
        )
    ) {
        return;
    }
    let delta = e
        .call(0x0088_0890, &args![this, actor_value, amount, source])
        .f32();
    let zero = e.mem.f64(ZERO_DOUBLE);
    component_apply_actor_value_change(
        e,
        this,
        actor_value,
        delta,
        (f64::from(delta)) < zero,
        1,
        source,
    );
}

// Typed from 0093e530
pub fn player_character_set_slow_mo_camera(
    e: &mut Engine,
    this: Ptr,
    mode: u32,
    time: f32,
    queued: bool,
    extra: u32,
) {
    const E_KILL_CAMERA_SETTING: u32 = 0x7c0;
    const LIMIT: u32 = 0x0016_1e98;
    const FRAME_BYTES: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const RECORD: u32 = 0x0106_f370;
    const ARGUMENT: u32 = 0x121;
    const VATS_OBJECT: u32 = 0x011f_2250;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const F_KILL_CAM_COOLDOWN: u32 = 0xe1c;
    const RECORD_2: u32 = 0x011d_0a54;
    const F_TIME_IN_SLOW_MO_CAM: u32 = 0xe18;
    const LIMIT_2: u32 = 2;
    const B3RD_PERSON_SAVED: u32 = 0x649;
    const BSAVE3RD_PERSON: u32 = 0x648;
    const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
    const GLOBAL: u32 = 0x011f_21d1;
    const GLOBAL_2: u32 = 0x0102_90c0;
    const ACTOR_VALUE_OWNER_BASE: u32 = 0xa4;
    const SLOT: u32 = 8;
    const ARGUMENT_2: u32 = 0x33;
    if e.mem.u32(this.byte_add(E_KILL_CAMERA_SETTING).addr()) == 0 {
        return;
    }
    if engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    ) != 0
    {
        let parent = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        );
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, parent)
        )) == LIMIT
        {
            return;
        }
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
        let handle = frame.addr();
        let temporary = handle + FIELD_C;
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_a250, crate::extra_data::access::sound_handle_init(e, crate::word_as(handle)));
        let audio = engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_3a70, crate::game_update::readers::audio(e));
        let found = e
            .call(0x00ad_7550, &args![audio, temporary, RECORD, ARGUMENT])
            .u32();
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8900, crate::extra_data::access::sound_handle_copy(e, crate::word_as(handle), crate::word_as(found)));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(temporary)));
        engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8830, crate::bs_audio::handle::play(e,crate::word_as(handle),crate::word_as(0u32)));
        if (mode == 0)
            || ((engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_ddc0,
                engine_core::typed::leaf::word_at_8(e, VATS_OBJECT)
            )) != 0)
        {
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(handle)));
            return;
        }
        let zero = e.mem.f64(ZERO_DOUBLE);
        let cooldown = e.mem.f32(this.byte_add(F_KILL_CAM_COOLDOWN).addr());
        if queued && ((f64::from(cooldown)) <= zero) {
            let setting = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e, crate::word_as(RECORD_2)));
            let value = e.mem.f32(setting);
            e.mem
                .set_f32(this.byte_add(F_KILL_CAM_COOLDOWN).addr(), value);
        } else {
            if queued {
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(handle)));
                return;
            }
        }
        e.mem
            .set_f32(this.byte_add(F_TIME_IN_SLOW_MO_CAM).addr(), time);
        if e.mem.u32(this.byte_add(E_KILL_CAMERA_SETTING).addr()) == LIMIT_2 {
            let flag = if e.mem.u8(this.byte_add(B3RD_PERSON_SAVED).addr()) != 0 {
                !(e.mem.u8(this.byte_add(BSAVE3RD_PERSON).addr()) != 0)
            } else {
                let player = e.mem.u32(PLAYER_SINGLETON);
                !(engine_core::typed_call!(crate::game_update::FAMILY, 0x004e_af60, crate::game_update::readers::third_person(e, crate::word_as(player))) != 0)
            };
            e.mem.set_u8(GLOBAL, u8::from(flag));
            engine_core::typed_call!(crate::ai::FAMILY, 0x009c_a2c0, crate::ai::vats::fn_009ca2c0(e, crate::word_as(VATS_OBJECT), crate::word_as(mode), crate::word_as(extra)));
            if (engine_core::typed_call!(super::FAMILY, 0x008b_bc10, super::actor_p6::iron_sights(e, crate::word_as(this))) != 0) {
                engine_core::typed_call!(crate::interface::FAMILY, 0x0070_9c40, crate::interface::interface_cpp_p3::interface_set_gun_scope_visible(e, 0u8); words 0u32);
            }
        } else {
            let scale = e.mem.f64(GLOBAL_2);
            let current = e.mem.f32(this.byte_add(F_TIME_IN_SLOW_MO_CAM).addr());
            e.mem.set_f32(
                this.byte_add(F_TIME_IN_SLOW_MO_CAM).addr(),
                (x87_step(f64::from(current)) * scale).single(),
            );
        }
        let player = e.mem.u32(PLAYER_SINGLETON);
        if e.vcall(player + ACTOR_VALUE_OWNER_BASE, SLOT, &args![ARGUMENT_2])
            .i32()
            == 0
        {
            engine_core::typed_call!(super::FAMILY, 0x0093_e750, super::methods::playercharacter_initialize_globals(e));
        }
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(handle)));
    });
}

// Typed from 00946140
pub fn timed_curve_advance(e: &mut Engine, this: Ptr, time_step: f32) -> bool {
    const REMAINING: u32 = 0x198;
    let remaining = e.mem.f32(this.byte_add(REMAINING).addr());
    let remaining = crate::native::to_float(f64::from(remaining) - f64::from(time_step));
    e.mem.set_f32(this.byte_add(REMAINING).addr(), remaining);
    remaining <= 0.0f32
}

// Typed from 00946190
pub fn timed_curve_value(e: &mut Engine, this: Ptr) -> f32 {
    const REMAINING: u32 = 0x198;
    const DURATION: u32 = 0x19c;
    const GLOBAL: u32 = 0x0107_5d30;
    const LIMIT: i32 = 0x63;
    const END_VALUE: u32 = 0x18c;
    const STRIDE: u32 = 4;
    let remaining = e.mem.f32(this.byte_add(REMAINING).addr());
    let left = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(remaining), 0.0f32)
    );
    let duration = e.mem.f32(this.byte_add(DURATION).addr());
    let scale = e.mem.f64(GLOBAL);
    let position = (((x87_step(f64::from(duration)) - f64::from(left)) / f64::from(duration))
        * scale)
        .single();
    let rounded = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6cc0, crate::crt::game_wrappers::floor_float_copy(e, crate::word_as(position)); registers position).f64();
    let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, rounded)
    ))
    .i32();
    if index >= LIMIT {
        return e.mem.f32(this.byte_add(END_VALUE).addr());
    }
    let remaining = e.mem.f32(this.byte_add(REMAINING).addr());
    if remaining <= 0.0f32 {
        return e.mem.f32(this.byte_add(END_VALUE).addr());
    }
    let duration = e.mem.f32(this.byte_add(DURATION).addr());
    let elapsed = crate::native::to_float(f64::from(duration) - f64::from(remaining));
    let low = e.mem.f32({
        let curve_sample_index = u32::from_ne_bytes(index.to_ne_bytes());
        this.addr()
            .wrapping_add(curve_sample_index.wrapping_mul(STRIDE))
    });
    let high = e.mem.f32({
        let curve_sample_index = (u32::from_ne_bytes(index.to_ne_bytes())).wrapping_add(1);
        this.addr()
            .wrapping_add(curve_sample_index.wrapping_mul(STRIDE))
    });
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_3ab0,
        crate::scene::maths::lerp(
            e,
            crate::word_as(low),
            crate::word_as(high),
            0.0f32,
            crate::word_as(duration),
            crate::word_as(elapsed)
        )
    )
}

// Typed from 00946280
pub fn timed_curve_is_over(e: &mut Engine, this: Ptr) -> bool {
    const REMAINING: u32 = 0x198;
    e.mem.f32(this.byte_add(REMAINING).addr()) <= 0.0f32
}

// Typed from 0094a070
pub fn playercharacter_get_f32(e: &mut Engine, this: Ptr) -> f32 {
    const ARGUMENT: u32 = 0x30;
    const ARGUMENT_2: u32 = 0x2c;
    const ARGUMENT_3: u32 = 0x28;
    let high = f64::from(e.mem.f32(this.addr().wrapping_add(ARGUMENT)));
    let low = f64::from(e.mem.f32(this.addr().wrapping_add(ARGUMENT_2)));
    let span = f64::from(e.mem.f32(this.addr().wrapping_add(ARGUMENT_3)));
    ((x87_step(high) - low) / span).single()
}

// Typed from 0094c3a0
pub fn playercharacter_update_setting_float_getter(e: &mut Engine, scale: f32) {
    const GLOBAL: u32 = 0x011d_96c0;
    const RECORD: u32 = 0x011d_9748;
    const FIELD_274: u32 = 0x274;
    let object = e.mem.u32(GLOBAL);
    if object != 0 {
        let setting = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(RECORD))
        );
        let value = e.mem.f32(setting);
        e.mem.set_f32(
            object + FIELD_274,
            crate::native::to_float(f64::from(scale) * f64::from(value)),
        );
    }
}

// Typed from 0094c4f0
pub fn playercharacter_update_clamp_add(
    e: &mut Engine,
    this: Ptr,
    mode: i32,
    actor_value: i32,
    delta: f32,
    clamp: u32,
) {
    const STRIDE: u32 = 4;
    const TEMPORARY_MODIFIERS: u32 = 0x244;
    const SCRIPT_MODIFIERS: u32 = 0x378;
    const CASE: i32 = 2;
    const ACTOR_VALUE_OWNER: u32 = 0xa4;
    const HEALTH_ACTOR_VALUE: i32 = 0x10;
    const F_HEALTH_MODIFIER: u32 = 0x4ac;
    const DAMAGE_MODIFIERS: u32 = 0x4b0;
    let base = this.addr();
    let index_bytes = (u32::from_ne_bytes(actor_value.to_ne_bytes())).wrapping_mul(STRIDE);
    match mode {
        0 | 1 => {
            if actor_value != (-1) {
                let array = if mode == 0 {
                    TEMPORARY_MODIFIERS
                } else {
                    SCRIPT_MODIFIERS
                };
                let at = base.wrapping_add(array).wrapping_add(index_bytes);
                let current = e.mem.f32(at);
                let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0093_7810,
                    crate::ai::combat_behavior::modifierlist_get(
                        e,
                        crate::word_as(current),
                        crate::word_as(delta),
                        crate::word_as(clamp)
                    )
                ))
                .f32();
                e.mem.set_f32(at, value);
            }
        }
        CASE => {
            let owner = if this.is_null() {
                0u32
            } else {
                base.wrapping_add(ACTOR_VALUE_OWNER)
            };
            let checked = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0066_eea0,
                crate::forms::actorvalue::actor_value_check_clamp_damage_modifier(
                    e,
                    crate::word_as(owner),
                    crate::word_as(actor_value),
                    crate::word_as(delta)
                )
            );
            if actor_value == HEALTH_ACTOR_VALUE {
                let current = e.mem.f32(this.byte_add(F_HEALTH_MODIFIER).addr());
                let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0093_7810,
                    crate::ai::combat_behavior::modifierlist_get(
                        e,
                        crate::word_as(current),
                        crate::word_as(checked),
                        crate::word_as(clamp)
                    )
                ))
                .f32();
                e.mem
                    .set_f32(this.byte_add(F_HEALTH_MODIFIER).addr(), value);
            } else {
                if actor_value != (-1) {
                    let at = base
                        .wrapping_add(DAMAGE_MODIFIERS)
                        .wrapping_add(index_bytes);
                    let current = e.mem.f32(at);
                    let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0093_7810,
                        crate::ai::combat_behavior::modifierlist_get(
                            e,
                            crate::word_as(current),
                            crate::word_as(checked),
                            crate::word_as(clamp)
                        )
                    ))
                    .f32();
                    e.mem.set_f32(at, value);
                }
            }
        }
        _ => {}
    };
}

// Typed from 00950290
pub fn player_character_update_first_person_zoom(e: &mut Engine, this: Ptr) {
    const B_WANT3RD_PERSON: u32 = 0x64c;
    const FIELD_64A: u32 = 0x64a;
    const VANITY_VALUE_07DC: u32 = 0x011e_07dc;
    const FIRST_PERSON_ZOOM_LIMIT: u32 = 0x0101_db88;
    const VANITY_ACTIVE: u32 = 0x011e_07b8;
    const FIELD_694: u32 = 0x694;
    let player = this.addr();
    let wanted = e.mem.u8(this.byte_add(B_WANT3RD_PERSON).addr());
    if wanted == e.mem.u8(player + FIELD_64A) {
        return;
    }
    let zoom = f64::from(e.mem.f32(VANITY_VALUE_07DC));
    let limit = e.mem.f64(FIRST_PERSON_ZOOM_LIMIT);
    if zoom > limit {
        return;
    }
    e.mem.set_u8(player + FIELD_64A, wanted);
    if ((e.mem.u8(VANITY_ACTIVE) == 0)
        && (({
            let slot = player + FIELD_694;
            engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, slot)
            )
        }) != 0))
        && (e.mem.u8(player + FIELD_64A) == 0)
    {
        e.inline_helper().call(0x0095_1a10, &args![this, 1u8]);
    }
}

// Typed from 00950340
pub fn player_character_force_temp_3rd_person(
    e: &mut Engine,
    this: Ptr,
    raise_restored_value: u8,
) -> bool {
    const B_TEMP3RD_PERSON: u32 = 0x64d;
    const RESTORED_VALUE_SETTING: u32 = 0x011c_d498;
    const VANITY_RESTORED_VALUE: u32 = 0x011e_0b5c;
    const FIELD_64A: u32 = 0x64a;
    const B_TEMP3RD_PERSON_SWITCH_BACK: u32 = 0x64e;
    let player = this.addr();
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0057_21e0,
        crate::game_update::readers::temporary_view(e, crate::word_as(player))
    ) {
        return false;
    }
    e.mem.set_u8(this.byte_add(B_TEMP3RD_PERSON).addr(), 1);
    if raise_restored_value != 0 {
        let at = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(RESTORED_VALUE_SETTING))
        );
        let setting = e.mem.f32(at);
        let current = e.mem.f32(VANITY_RESTORED_VALUE);
        if setting > current {
            let at = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(
                    e,
                    crate::word_as(RESTORED_VALUE_SETTING)
                )
            );
            let value = e.mem.f32(at);
            e.mem.set_f32(VANITY_RESTORED_VALUE, value);
        }
    }
    if e.mem.u8(player + FIELD_64A) != 0 {
        return false;
    }
    e.mem
        .set_u8(this.byte_add(B_TEMP3RD_PERSON_SWITCH_BACK).addr(), 1);
    engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0110, crate::game_update::player_steps::set_first_person(e, crate::word_as(this), 0u8); words this, 0u32)
}

// Typed from 00952730
pub fn magic_target_get_magic_target(
    e: &mut Engine,
    this: Ptr,
    actor_value: i32,
    delta: f32,
) -> bool {
    const MAGIC_TARGET: u32 = 0x94;
    const SLOT: u32 = 0x10;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const LIMIT: i32 = 0x10;
    const LIMIT_2: i32 = 0x18;
    const LIMIT_3: i32 = 0x1f;
    const LIMIT_4: i32 = 0x36;
    let target = this.addr() + MAGIC_TARGET;
    if !e.vcall(target, SLOT, &args![]).bool() {
        return true;
    }
    let zero = e.mem.f64(ZERO_DOUBLE);
    let delta = f64::from(delta);
    if delta < zero {
        !((actor_value == LIMIT) || ((actor_value > LIMIT_2) && (actor_value <= LIMIT_3)))
    } else {
        !((delta > zero) && (actor_value == LIMIT_4))
    }
}

// Typed from 00953f20
pub fn player_character_get_heading(e: &mut Engine, this: Ptr, _unused_1: u32) -> f32 {
    const FIELD_6E4: u32 = 0x6e4;
    let heading = engine_core::typed_call!(super::FAMILY, 0x008b_d7b0, super::movement::heading(e, crate::word_as(this), 0u8); words this, 0u32);
    let sum = crate::native::to_float(
        f64::from(heading) + (f64::from(e.mem.f32(this.addr() + FIELD_6E4))),
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_1480,
        crate::forms::inventory_updates::clamp_angle(e, crate::word_as(sum))
    )
}

// Typed from 0095ea30
pub fn playercharacter_call_member_form_get_type(e: &mut Engine, this: Ptr, form: Ptr) {
    const LIMIT: u32 = 0x18;
    const LIMIT_2: u32 = 0x1a;
    const TYPE_MAGIC_ITEM: u32 = 0x0118_39b4;
    const FIELD_18: u32 = 0x18;
    const MAGIC_CASTER_OFFSET: u32 = 0x88;
    const SLOT: u32 = 0x14;
    const MAGIC_TARGET_OFFSET: u32 = 0x94;
    let kind = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32();
    if (kind != LIMIT) && (engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() != LIMIT_2) {
        return;
    }
    let cast = super::process_tasks::component_cast_form_to(e, form.addr(), TYPE_MAGIC_ITEM);
    let field = if cast != 0 {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, cast)
        )
    } else {
        0u32
    };
    if field == 0 {
        return;
    }
    let inner = field + FIELD_18;
    e.vcall(
        this.addr() + MAGIC_CASTER_OFFSET,
        SLOT,
        &args![inner, form, 0u32],
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0082_4110,
        crate::dispatch::unplaced_b_g1::vats_camera::magic_target_update_effects_of_kind(
            e,
            this.byte_add(MAGIC_TARGET_OFFSET),
            inner
        )
    );
}

// Typed from 00961190
pub fn playercharacter_initialize_count(e: &mut Engine, this: Ptr, other: Ptr) {
    const COUNT: u32 = 4;
    const STEP: u32 = 4;
    for lane in 0..COUNT {
        let offset = lane * STEP;
        let value = (e.mem.f32(this.addr() + offset)) - (e.mem.f32(other.addr() + offset));
        e.mem.set_f32(this.addr() + offset, value);
    }
}

// Typed from 00961c40
pub fn playercharacter_invoke_player_get_root_node(
    e: &mut Engine,
    this: Ptr,
    enable: u8,
    intensity: f32,
) {
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const SLOT: u32 = 0x5b4;
    let zero = e.mem.f64(ZERO_DOUBLE);
    let mut value = intensity;
    if (enable != 0) && (f64::from(value) <= zero) {
        let process = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, this)
        );
        if process != 0 {
            let process = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x008d_8520,
                engine_core::typed::leaf::word_at_68(e, this)
            );
            value = e.vcall(process, SLOT, &args![]).f32();
        }
    }
    let mut flag = enable;
    if (flag != 0) && (f64::from(value) <= zero) {
        flag = 0;
    }
    for first_person in [1, 0] {
        let root = engine_core::typed_call!(super::FAMILY, 0x0095_0bb0, super::actor_update::player_3d(e, crate::word_as(this), crate::word_as(first_person)); words this, first_person);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_8770,
            crate::shader::lighting_textures::set_refraction(
                e,
                crate::word_as(root),
                crate::word_as(u32::from(flag)),
                crate::word_as(value),
                0,
                crate::word_as(0.0f32),
                1
            )
        );
    }
    let extra = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    if extra != 0 {
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_2750, crate::extra_data::followers::set_refraction_property(e, crate::word_as(extra), crate::word_as(u32::from(flag)), crate::word_as(intensity)); words extra, u32::from(flag), intensity);
    }
    let pipboy = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5990,
        crate::interface::interface_cpp::interface_get_pipboy(e)
    );
    if pipboy != 0 {
        engine_core::typed_call!(crate::interface::FAMILY, 0x007f_a8d0, crate::interface::operations::fo_rendered_menu_invoke_set_app_culled(e, crate::word_as(pipboy), crate::word_as(u32::from(enable))); words pipboy, u32::from(enable));
    }
}

// Typed from 00961e30
pub fn playercharacter_update_function(e: &mut Engine, this: Ptr, enable: u8) -> u8 {
    const POINTER: u32 = 0x011d_ea0c;
    const SLOT: u32 = 0x1f4;
    const FIELD_7E8: u32 = 0x7e8;
    const COUNT: u32 = 3;
    const STEP: u32 = 4;
    const F_EYE_HEIGHT: u32 = 0x698;
    const FIELD_8: u32 = 8;
    const F_UFO_CAMERA_HEADING: u32 = 0x7e0;
    const F_UFO_CAMERA_PITCH: u32 = 0x7e4;
    let main = Ptr::<()>::new(e.mem.u32(POINTER));
    let was_on = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_b4d0,
        crate::scripts::fields::tesscriptfunctions_read_u8_at_6(e, crate::word_as(main))
    );
    let on = u8::from(was_on == 0);
    engine_core::typed_call!(super::FAMILY, 0x0096_1f70, super::fields::playercharacter_write_u8_at_6(e, crate::word_as(main), crate::word_as(on)); words main, on);
    engine_core::typed_call!(super::FAMILY, 0x0096_1f50, super::fields::playercharacter_write_u8_at_7(e, crate::word_as(main), crate::word_as(u8::from((on != 0) && (enable != 0)))); words main, u8::from((on != 0) && (enable != 0)));
    let manager = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5950,
        crate::interface::interface_cpp::fn_00705950(e)
    );
    engine_core::typed_call!(super::FAMILY, 0x0096_1f30, super::fields::playercharacter_write_u8_at_54(e, crate::word_as(Ptr::<()>::new(manager)), crate::word_as(on)); words Ptr::<()>::new(manager), on);
    if on != 0 {
        let position = e.vcall(this.addr(), SLOT, &args![]).u32();
        let camera = this.addr() + FIELD_7E8;
        for word in 0..COUNT {
            let value = e.mem.u32(position + word * STEP);
            e.mem.set_u32(camera + word * STEP, value);
        }
        let scale = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_7400, crate::cell_refs::refr_ownership::scale(e, crate::word_as(this)); registers this).f64();
        let eye_height = f64::from(e.mem.f32(this.byte_add(F_EYE_HEIGHT).addr()));
        let height = f64::from(e.mem.f32(camera + FIELD_8));
        e.mem.set_f32(
            camera + FIELD_8,
            ((x87_step(scale) * eye_height) + height).single(),
        );
        let extra = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(this))
        );
        let heading = e.mem.f32(extra + FIELD_8);
        e.mem
            .set_f32(this.byte_add(F_UFO_CAMERA_HEADING).addr(), heading);
        let pitch = e.mem.f32(extra);
        e.mem
            .set_f32(this.byte_add(F_UFO_CAMERA_PITCH).addr(), pitch);
    }
    on
}

// Typed from 00979140
pub fn ni_matrix3_update_in_order(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x1d0;
    const SLOT_2: u32 = 0x20c;
    const FRAME_BYTES: u32 = 0x58;
    const FIELD_10: u32 = 0x10;
    const FIELD_34: u32 = 0x34;
    const SLOT_3: u32 = 0xb8;
    const COUNT: u32 = 9;
    const VALUE: u32 = 4;
    const FIELD_94: u32 = 0x94;
    const DOUBLE_ONE: u32 = 0x0101_2070;
    let at = this.addr();
    let node = e.vcall(at, SLOT, &args![]).u32();
    if node == 0 {
        return;
    }
    let source = if engine_core::typed_call!(
        crate::setup::FAMILY,
        0x0087_4480,
        crate::setup::pass::word_fc(e, crate::word_as(this))
    ) == 0
    {
        0u32
    } else {
        let owner = engine_core::typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        );
        e.vcall(owner, SLOT_2, &args![]).u32()
    };
    if source != 0 {
        e.with_stack(FRAME_BYTES, |e, frame| {
            let update = frame.addr();
            let inverse = frame.addr() + FIELD_10;
            let product = frame.addr() + FIELD_34;
            engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(update), 0.0f32, 0u8, 0u8); words update, 0.0f32, 0u32, 0u32);
            e.vcall(node, SLOT_3, &args![update]);
            let rotation = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1130, crate::forms::unplaced_members::member_68(e, crate::word_as(source)));
            let inverted = engine_core::typed_call!(crate::scene::FAMILY, 0x004b_45b0, crate::scene::maths::inverse(e, crate::word_as(rotation), crate::word_as(inverse))).addr();
            let own = e.vcall(at, SLOT, &args![]).u32();
            let own = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1130, crate::forms::unplaced_members::member_68(e, crate::word_as(own)));
            let result = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_f8d0, crate::dispatch::math::multiply(e, crate::word_as(own), crate::word_as(product), crate::word_as(inverted))).addr();
            for i in 0..COUNT {
                let word = e.mem.u32(result + VALUE * i);
                e.mem.set_u32((at + FIELD_94) + VALUE * i, word);
            }
        });
    }
    let mut length = engine_core::typed_call!(
        super::FAMILY,
        0x0097_9260,
        super::fields::read_f32_at_d4(e, crate::word_as(this))
    )
    .to_bits();
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(length))) < e.mem.f64(DOUBLE_ONE) {
        length = 1.0f32.to_bits();
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9a70,
        crate::ai::run_00979510::fn_00979a70(
            e,
            crate::word_as(this),
            crate::word_as(node),
            crate::word_as(length),
            crate::word_as(0.0f32)
        )
    );
}

// Typed from 00979280
pub fn invoke_flag(e: &mut Engine, this: Ptr) {
    const FLAG: u32 = 0x10;
    const FLAG_2: u32 = 2;
    const FLAG_3: u32 = 8;
    const FLAG_4: u32 = 0x20;
    const FLAG_5: u32 = 0x100;
    const FLAG_6: u32 = 0x80;
    const FLAG_7: u32 = 0x2000;
    const BEAM_POINTER: u32 = 0x150;
    let at = this.addr();
    for (flag, on) in [
        (FLAG, 0),
        (1, 1),
        (FLAG_2, 0),
        (FLAG_3, 1),
        (FLAG_4, 1),
        (FLAG_5, 1),
        (FLAG_6, 1),
        (FLAG_7, 1),
    ] {
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_e0a0, crate::scripts::methods::tesscriptfunctions_clear_offset_2(e, crate::word_as(this), crate::word_as(flag), crate::word_as(on)); words this, flag, on);
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x009b_da10,
        super::projectile::fn_009bda10(e, crate::word_as(this))
    );
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, at + BEAM_POINTER)
    )) != 0
    {
        let value = engine_core::typed_call!(
            super::FAMILY,
            0x0097_9260,
            super::fields::read_f32_at_d4(e, crate::word_as(this))
        )
        .to_bits();
        let object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, at + BEAM_POINTER)
        );
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005b_fbd0,
            crate::scripts::fields::tesscriptfunctions_write_f32_at_60(
                e,
                crate::word_as(object),
                crate::word_as(value)
            )
        );
    }
}

// Typed from 00979510
#[allow(clippy::too_many_arguments)]
pub fn projectile_test_offset(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
) -> bool {
    const FIELD_88: u32 = 0x88;
    const SLOT: u32 = 0x1f4;
    const FRAME_BYTES: u32 = 0xc;
    let at = this.addr();
    if !(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0082_56d0,
        engine_core::typed::leaf::both_words_zero(e, at + FIELD_88)
    )) {
        return false;
    }
    let extra = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if !e
        .call(0x009c_2c80, &args![first, fourth, this, extra])
        .bool()
    {
        return false;
    }
    if !e
        .call(
            0x009b_f5a0,
            &args![this, first, second, third, fourth, fifth, sixth],
        )
        .bool()
    {
        return false;
    }
    let position = e.vcall(at, SLOT, &args![]).u32();
    let length = e.with_stack(FRAME_BYTES, |e, difference| {
        let result = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(second), crate::word_as(difference), crate::word_as(position))).addr();
        engine_core::typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e, crate::word_as(result)); registers result).f64()
    });
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_95c0,
        super::methods::set_offset(
            e,
            crate::word_as(this),
            crate::word_as(f32::from_bits(crate::native::to_float(length).to_bits()))
        )
    );
    true
}

// Typed from 0097ac30
pub fn combat_action_get_attack_cost(e: &mut Engine, controller: u32, index: u32) -> f32 {
    const ZERO: u32 = 0x0101_2060;
    const NO_ATTACK_COST: u32 = 0x0108_ca80;
    let state = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(controller))
    )
    .addr();
    let value = engine_core::typed_call!(
        super::FAMILY,
        0x0097_ac90,
        super::components::combataction_get_stride(
            e,
            crate::word_as(Ptr::<()>::new(state)),
            crate::word_as(index)
        )
    )
    .to_bits();
    let zero = e.mem.f64(ZERO);
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(value))) == zero {
        return engine_core::x87::x87_quiet(e.mem.f32(NO_ATTACK_COST));
    }
    let base = crate::native::to_float(engine_core::typed_call!(super::FAMILY, 0x009c_dac0, super::fields::combatprocedureattackmelee_read_f32_at_60(e, crate::word_as(state)); registers state).f64()).to_bits();
    let cost = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(base),
    ))) - crate::native::Main24::narrow(engine_core::x87::x87_m32(value)))
    .wide();
    f32::from_bits(crate::native::to_float(cost).to_bits())
}

// Typed from 0097acb0
pub fn combat_action_get_movement_cost(e: &mut Engine, _unused_0: u32, from: u32, to: u32) -> f32 {
    const MOVEMENT_DIVISOR: u32 = 0x0108_cb08;
    const MOVEMENT_FIRST_BOUND: u32 = 0x0108_cb00;
    const MOVEMENT_SECOND_BOUND: u32 = 0x0101_3ea4;
    let distance = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x00527a40,
        crate::forms::forms_016::bgs_world_location_get_distance_squared(
            e,
            crate::word_as(from),
            crate::word_as(to)
        )
    ));
    let divisor = e.mem.f64(MOVEMENT_DIVISOR);
    let scaled = crate::native::to_float(
        (crate::native::Main24::narrow(distance) / crate::native::Main24::narrow(divisor)).wide(),
    )
    .to_bits();
    let first_bound = engine_core::x87::x87_quiet_bits(e.mem.u32(MOVEMENT_FIRST_BOUND));
    let bounded = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_ebd0, crate::draw_f::helpers::float_min(e, crate::word_as(engine_core::x87::x87_quiet_bits(scaled)), crate::word_as(first_bound)); registers engine_core::x87::x87_quiet_bits(scaled), first_bound)
        .f64();
    let bounded = crate::native::to_float(bounded).to_bits();
    let second_bound = engine_core::x87::x87_quiet_bits(e.mem.u32(MOVEMENT_SECOND_BOUND));
    let result = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(engine_core::x87::x87_quiet_bits(bounded)), crate::word_as(second_bound)); registers engine_core::x87::x87_quiet_bits(bounded), second_bound)
        .f64();
    f32::from_bits(crate::native::to_float(result).to_bits())
}

// Typed from 0097b070
pub fn combat_action_attack_ranged_from_cover_get_cost(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    word: u32,
) -> f32 {
    super::combat_behavior::component_cost_with_attack(e, this, controller, word, 1)
}

// Typed from 0097b240
pub fn combat_action_attack_ranged_explosive_get_cost(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    word: u32,
) -> f32 {
    super::combat_behavior::component_cost_with_attack(e, this, controller, word, 0)
}

// Typed from 0097b4a0
pub fn combat_action_attack_melee_get_cost(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    word: u32,
) -> f32 {
    const ARGUMENT: u32 = 2;
    super::combat_behavior::component_cost_with_attack(e, this, controller, word, ARGUMENT)
}

// Typed from 0097b5a0
pub fn combat_action_attack_hand_to_hand_get_cost(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    word: u32,
) -> f32 {
    const NO_COST: u32 = 0x0108_cb10;
    const ARGUMENT: u32 = 6;
    let owner = Ptr::<()>::new(controller);
    if engine_core::typed_call!(
        super::FAMILY,
        0x0097_ae90,
        super::fields::combatactions_read_u32_at_bc(e, crate::word_as(owner))
    ) != 0
    {
        let object = engine_core::typed_call!(
            super::FAMILY,
            0x0097_ae90,
            super::fields::combatactions_read_u32_at_bc(e, crate::word_as(owner))
        );
        if (engine_core::typed_call!(
            super::FAMILY,
            0x0056_6950,
            super::movement::is_player_teammate(e, crate::word_as(object))
        ) != 0)
        {
            let object = engine_core::typed_call!(
                super::FAMILY,
                0x0097_ae90,
                super::fields::combatactions_read_u32_at_bc(e, crate::word_as(owner))
            );
            if engine_core::typed_call!(
                super::FAMILY,
                0x008a_1710,
                super::actor_update::current_weapon(e, crate::word_as(object))
            ) != 0
            {
                return engine_core::x87::x87_quiet(e.mem.f32(NO_COST));
            }
        }
    }
    super::combat_behavior::component_cost_with_attack(e, this, controller, word, ARGUMENT)
}

// Typed from 0097bb90
pub fn combat_action_attack_grenade_get_cost(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    word: u32,
) -> f32 {
    const ARGUMENT: u32 = 3;
    super::combat_behavior::component_cost_with_attack(e, this, controller, word, ARGUMENT)
}

// Typed from 0097bcc0
pub fn combat_action_move_get_cost(e: &mut Engine, this: Ptr, controller: u32, index: u32) -> f32 {
    let cost = crate::native::to_float(super::combat_behavior::component_base_cost(
        e, this, controller, index,
    ))
    .to_bits();
    let planner = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_3fc0,
        crate::forms::run_005e::impact_set_id(e, crate::word_as(controller))
    );
    let value = e
        .call(0x0097_bd00, &args![Ptr::<()>::new(planner), index])
        .f32();
    f32::from_bits(
        crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(value))
                + crate::native::Main24::narrow(engine_core::x87::x87_m32(cost)))
            .wide(),
        )
        .to_bits(),
    )
}

// Typed from 0097d2d0
pub fn combat_action_hide_execute(e: &mut Engine, _this: Ptr, controller: u32, count: i32) {
    const ARGUMENT: u32 = 0x40;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let procedure = if block != 0 {
        let value = crate::native::to_float(f64::from(count)).to_bits();
        let state = component_controller_state(e, controller);
        let cover = engine_core::typed_call!(
            super::FAMILY,
            0x0097_b050,
            super::fields::combatactions_read_u32_at_e4(e, crate::word_as(Ptr::<()>::new(state)))
        );
        engine_core::typed_call!(super::FAMILY, 0x009d_6030, super::methods::construct_4(e, crate::word_as(block), crate::word_as(cover), crate::word_as(value), 0u8, 0u8); words block, cover, value, 0u32, 0u32).addr()
    } else {
        0u32
    };
    e.call(0x0098_01b0, &args![controller, procedure]);
}

// Typed from 0097d9d0
pub fn combat_controller_calculate_attacker_info(e: &mut Engine, this: Ptr) {
    const P_ATTACKER: u32 = 0xbc;
    const F_ATTACKER_HEIGHT: u32 = 0xcc;
    const F_ATTACKER_SNEAK_HEIGHT: u32 = 0xd0;
    const B_ATTACKER_CAN_SNEAK: u32 = 0xd4;
    const B_ATTACKER_CAN_MOVE: u32 = 0xd5;
    let attacker = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ATTACKER).addr()));
    let height = crate::native::to_float(engine_core::typed_call!(super::FAMILY, 0x0088_53a0, super::actor_update::height(e, crate::word_as(attacker)); registers attacker).f64());
    e.mem
        .set_f32(this.byte_add(F_ATTACKER_HEIGHT).addr(), height);
    let attacker = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ATTACKER).addr()));
    let sneak_height = crate::native::to_float(engine_core::typed_call!(super::FAMILY, 0x0088_54d0, super::actor_p2_speed::sneak_height(e, crate::word_as(attacker), false); registers attacker, 0u32).f64());
    e.mem
        .set_f32(this.byte_add(F_ATTACKER_SNEAK_HEIGHT).addr(), sneak_height);
    let attacker = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ATTACKER).addr()));
    let can_sneak = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x008e_ea60,
        crate::dispatch::unplaced_b_g2::vcall_slot_218(e, crate::word_as(attacker))
    )
    .u8();
    e.mem
        .set_u8(this.byte_add(B_ATTACKER_CAN_SNEAK).addr(), can_sneak);
    let attacker = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ATTACKER).addr()));
    let base = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(attacker))
    );
    let immobile = engine_core::typed_call!(crate::forms::FAMILY, 0x005f_0c80, crate::forms::actor_base::is_immobile(e, crate::word_as(base)); registers base).u8();
    e.mem.set_u8(
        this.byte_add(B_ATTACKER_CAN_MOVE).addr(),
        u8::from(immobile == 0),
    );
}

// Typed from 0097ef50
pub fn actor_is_pathing(e: &mut Engine, this: Ptr) {
    const FIELD_148: u32 = 0x148;
    const DOUBLE_ZERO: u32 = 0x0101_2060;
    const FIELD_BC: u32 = 0xbc;
    const SLOT: u32 = 0x348;
    let at = this.addr();
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(at + FIELD_148),
    )))
    .partial_cmp(&e.mem.f64(DOUBLE_ZERO))
        != Some(std::cmp::Ordering::Greater)
    {
        return;
    }
    let actor = e.mem.u32(at + FIELD_BC);
    if engine_core::typed_call!(
        super::FAMILY,
        0x008b_3bd0,
        super::actor_update::is_pathing(e, crate::word_as(actor))
    ) {
        let value = engine_core::x87::x87_quiet_bits(e.mem.u32(at + FIELD_148));
        let actor = e.mem.u32(at + FIELD_BC);
        engine_core::typed_call!(
            super::FAMILY,
            0x008b_3230,
            super::actor_update::timed_update(e, crate::word_as(actor), crate::word_as(value))
        );
        let value = engine_core::x87::x87_quiet_bits(e.mem.u32(at + FIELD_148));
        let actor = e.mem.u32(at + FIELD_BC);
        e.vcall(actor, SLOT, &args![value, 0u32]);
    }
    e.mem.set_u32(at + FIELD_148, 0.0f32.to_bits());
}

// Typed from 0097efe0
pub fn actor_update_clock_value(e: &mut Engine, this: Ptr, target: u32, state: u32) {
    const FIELD_E4: u32 = 0xe4;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_BC: u32 = 0xbc;
    const SLOT: u32 = 0x450;
    const SLOT_2: u32 = 0x1d0;
    const SLOT_3: u32 = 0x148;
    const SLOT_4: u32 = 0x458;
    const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
    const FIELD_148: u32 = 0x148;
    let at = this.addr();
    if state == 0 {
        e.mem.set_u8(at + FIELD_E4, 0);
        engine_core::typed_call!(
            super::FAMILY,
            0x0097_f200,
            super::operations::call_member_offset(e, crate::word_as(this))
        );
        let object = e.mem.u32(at + FIELD_9C);
        let held = engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0066_2a80,
            crate::facegen::ninode::get_apply_rot_to_parent(e, crate::word_as(object))
        ) != 0;
        let actor = e.mem.u32(at + FIELD_BC);
        let process = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, actor)
        );
        e.vcall(process, SLOT, &args![u32::from(!held)]);
        if held {
            let clock = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_5dd0, crate::cell_refs::fields::extradataobjects_read_hit_clock(e); registers ).f64();
            let object = Ptr::<()>::new(e.mem.u32(at + FIELD_9C));
            e.inline_helper().call(
                0x0097_f240,
                &engine_core::args![
                    object,
                    f32::from_bits(crate::native::to_float(clock).to_bits())
                ],
            );
        }
        let actor = e.mem.u32(at + FIELD_BC);
        if e.vcall(actor, SLOT_2, &args![]).u32() != 0 {
            let object = e.mem.u32(at + FIELD_9C);
            let weapon = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0099_a2d0,
                crate::ai::combat_procedures::combatstate_query_count(e, crate::word_as(object))
            );
            let actor = e.mem.u32(at + FIELD_BC);
            let process = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x008d_8520,
                engine_core::typed::leaf::word_at_68(e, actor)
            );
            let entry = e.vcall(process, SLOT_3, &args![]).u32();
            let current = if entry == 0 {
                0u32
            } else {
                engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0044_ddc0,
                    engine_core::typed::leaf::word_at_8(e, entry)
                )
            };
            if (weapon != 0) && (weapon != current) {
                let count = if engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004c_0bf0,
                    crate::forms::operations::inventorychanges_test_in_order(
                        e,
                        crate::word_as(weapon)
                    )
                ) {
                    let actor = e.mem.u32(at + FIELD_BC);
                    engine_core::typed_call!(
                        super::FAMILY,
                        0x0057_5610,
                        super::actor_core::item_count_in_container(
                            e,
                            crate::word_as(actor),
                            crate::word_as(weapon)
                        )
                    )
                } else {
                    1u32
                };
                let actor = e.mem.u32(at + FIELD_BC);
                engine_core::typed_call!(super::FAMILY, 0x0088_c830, super::actor_p2_equip::equip_object(e, crate::word_as(actor), crate::word_as(weapon), crate::word_as(count), engine_core::Ptr::new(0), 1u8, 0u8, 1u8); words actor, weapon, count, 0u32, 1u32, 0u32, 1u32);
            } else {
                if (weapon == 0) && (current != 0) {
                    let extra = engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0072_6070,
                        engine_core::typed::leaf::word_at_4(e, entry)
                    );
                    let actor = e.mem.u32(at + FIELD_BC);
                    engine_core::typed_call!(super::FAMILY, 0x0088_d7d0, super::actor_p2_equip::un_equip_object(e, crate::word_as(actor), crate::word_as(current), crate::word_as(extra), engine_core::Ptr::new(0), 0u8, 0u8, 1u8); words actor, current, extra, 0u32, 0u32, 0u32, 1u32);
                }
            }
        } else {
            let actor = e.mem.u32(at + FIELD_BC);
            let process = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x008d_8520,
                engine_core::typed::leaf::word_at_68(e, actor)
            );
            let actor = e.mem.u32(at + FIELD_BC);
            e.vcall(process, SLOT_4, &args![actor, u32::from(!held)]);
        }
    }
    let object = e.mem.u32(at + FIELD_9C);
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_7ba0,
        super::operations::combatstate_invoke_clear_cover_location(
            e,
            crate::word_as(object),
            crate::word_as(target),
            crate::word_as(state)
        )
    );
    if (target == 0) || (state == 0) {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_0550,
            crate::ai::combat_decisions::release_combat_plan(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_0250,
            super::operations::combatcontroller_invoke_in_order(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_0360,
            crate::ai::combat_decisions::replace_background_procedures(e, crate::word_as(this))
        );
        let minus_one = engine_core::x87::x87_quiet_bits(e.mem.u32(FLOAT_MINUS_ONE));
        e.mem.set_u32(at + FIELD_148, minus_one);
    }
}

// Typed from 0097f270
pub fn update_clock_value(e: &mut Engine, this: Ptr, form: u32) {
    const FIELD_14C: u32 = 0x14c;
    const FIELD_158: u32 = 0x158;
    const ARGUMENT: u32 = 0x30;
    const SLOT: u32 = 0x34;
    const FIELD_17C: u32 = 0x17c;
    const FIELD_180: u32 = 0x180;
    const FIELD_184: u32 = 0x184;
    let at = this.addr();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(at + FIELD_14C),
            crate::word_as(at + FIELD_158),
            crate::word_as(ARGUMENT)
        )
    );
    let value = e.vcall(form, SLOT, &args![]).u32();
    e.mem.set_u32(at + FIELD_17C, value);
    let id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, form)
    );
    e.mem.set_u32(at + FIELD_180, id);
    let clock = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_5dd0, crate::cell_refs::fields::extradataobjects_read_hit_clock(e); registers ).f64();
    e.mem
        .set_u32(at + FIELD_184, crate::native::to_float(clock).to_bits());
}

// Typed from 0097f580
pub fn combatcontroller_update_get_target(e: &mut Engine, this: Ptr, actor: Ptr, _unused_2: u32) {
    const B_FIRST_UPDATE: u32 = 0xe4;
    const P_COMBAT_GROUP: u32 = 0x80;
    const P_ATTACKER: u32 = 0xbc;
    const FRAME_BYTES: u32 = 4;
    const VALUE: i32 = 0x64;
    const SLOT: u32 = 0x208;
    if !(e.mem.u8(this.byte_add(B_FIRST_UPDATE).addr()) != 0) {
        engine_core::typed_call!(
            super::FAMILY,
            0x0097_d990,
            super::operations::combatcontroller_invoke_p_combat_state(e, crate::word_as(this))
        );
        e.mem
            .set_u8(this.byte_add(B_FIRST_UPDATE).addr(), u8::from(true));
    }
    if !((Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_GROUP).addr()))).is_null()) {
        let group = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_GROUP).addr()));
        let attacker = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ATTACKER).addr()));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_9230,
            crate::ai::combat_roster::record_member_attacked(
                e,
                crate::word_as(group),
                crate::word_as(attacker),
                crate::word_as(actor)
            )
        );
    }
    if actor.addr()
        == engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_30b0,
            crate::magic::alchemy_item::addiction_item(e, crate::word_as(this))
        )
    {
        return;
    }
    if actor.addr() == component_attacker_of(e, this) {
        return;
    }
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, actor)
    )) == 0
    {
        return;
    }
    let mut priority: i32 = 0;
    if engine_core::typed_call!(
        super::FAMILY,
        0x0097_fa10,
        super::methods::combat_controller_is_actora_combat_target(
            e,
            crate::word_as(this),
            crate::word_as(actor)
        )
    ) {
        return;
    }
    let should_attack = e.with_stack(FRAME_BYTES, |e, out| {
        let attacker = component_attacker_of(e, this);
        engine_core::typed_call!(super::FAMILY, 0x008b_06d0, super::actor_reactions::should_attack_actor(e, crate::word_as(attacker), crate::word_as(actor), true, crate::word_as(out), false); words attacker, actor, 1u32, out, 0u32)
    });
    if should_attack {
        priority = VALUE;
    }
    if priority > 0 {
        let process = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, actor)
        );
        let attacker = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ATTACKER).addr()));
        let value = e.vcall(process, SLOT, &args![actor, attacker]).f64();
        let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, value)
        ))
        .u32();
        engine_core::typed_call!(
            super::FAMILY,
            0x0097_f930,
            super::methods::combat_controller_add_target(
                e,
                crate::word_as(this),
                crate::word_as(actor),
                crate::word_as(value),
                0u32,
                0.0f32,
                0.0f32
            )
        );
    }
}

// Typed from 0097fa50
pub fn combatcontroller_get_step(e: &mut Engine, this: Ptr) -> bool {
    const STEP: u32 = 4;
    const ZERO: u32 = 0x0101_2060;
    let value = e.mem.f32(this.addr().wrapping_add(STEP));
    let zero = e.mem.f64(ZERO);
    f64::from(value) != zero
}

// Typed from 0097fc70
pub fn combat_controller_creature_attack_value(e: &mut Engine, this: Ptr) -> i32 {
    const SLOT: u32 = 0x21c;
    const STEP: u32 = 0xa4;
    const ARGUMENT: u32 = 0x2d;
    const RECORD: u32 = 0x0118_46d4;
    const RECORD_2: u32 = 0x011a_106c;
    let mut value: u32 = 0;
    let attacker = component_attacker_of(e, this);
    if !e.vcall(attacker, SLOT, &args![]).bool() {
        if engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_31c0,
            crate::interface::interface_cpp::fn_007031c0(e, crate::word_as(this))
        ) != 0
        {
            let weapon = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_31c0,
                crate::interface::interface_cpp::fn_007031c0(e, crate::word_as(this))
            );
            let actor_value = engine_core::typed_call!(
                super::FAMILY,
                0x008d_85e0,
                super::actor_steps::word_15c(e, crate::word_as(weapon))
            );
            let attacker = component_attacker_of(e, this);
            value = e
                .call(
                    0x0066_ef20,
                    &args![attacker.wrapping_add(STEP), actor_value],
                )
                .u32();
        } else {
            let attacker = component_attacker_of(e, this);
            value = e
                .call(0x0066_ef20, &args![attacker.wrapping_add(STEP), ARGUMENT])
                .u32();
        }
    } else {
        let attacker = component_attacker_of(e, this);
        let creature = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(attacker),
                0u32,
                crate::word_as(RECORD),
                crate::word_as(RECORD_2),
                0u32
            )
        );
        if creature != 0 {
            let skill = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008d_46f0,
                crate::ai::creature::fn_008d46f0(e, crate::word_as(creature))
            );
            value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, skill)
            ))
            .u32();
        }
    }
    i32::from_ne_bytes(value.to_ne_bytes())
}

// Typed from 00980400
pub fn combat_controller_get_background_procedure(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const SLOT: u32 = 0x34;
    const FIELD_1: u32 = 1;
    let mut index: u32 = 0;
    while index < component_background_count(e, this) {
        let procedure = component_background_at(e, this, index);
        if e.vcall(procedure, SLOT, &args![]).u32() == kind {
            return Ptr::<()>::new(procedure);
        }
        index += FIELD_1;
    }
    Ptr::<()>::NULL
}

// Typed from 00982350
pub fn combatcontroller_update_slot(e: &mut Engine, _unused_0: Ptr, slot: Ptr, buffer: Ptr) {
    const SLOT: u32 = 0x34;
    const FRAME_BYTES: u32 = 4;
    const SLOT_2: u32 = 0x38;
    let procedure = e.mem.u32(slot.addr());
    let kind = if procedure != 0 {
        e.vcall(procedure, SLOT, &args![]).u32()
    } else {
        u32::MAX
    };
    e.with_stack(FRAME_BYTES, |e, byte| {
        e.mem.set_u8(byte.addr(), kind.to_le_bytes()[0]);
        component_save_bytes(e, buffer, byte.addr(), 1);
    });
    let procedure = e.mem.u32(slot.addr());
    if procedure != 0 {
        e.vcall(procedure, SLOT_2, &args![buffer]);
    }
}

// Typed from 009856e0
pub fn combat_target_save_game(e: &mut Engine, this: Ptr, buffer: Ptr, _unused_2: u32) {
    const FIELD_4: u32 = 4;
    const SIZE: u32 = 4;
    const FIELD_48: u32 = 0x48;
    const SIZE_2: u32 = 2;
    const FIELD_4A: u32 = 0x4a;
    const FIELD_64: u32 = 0x64;
    const FIELD_65: u32 = 0x65;
    const LOCATION: u32 = 8;
    const LOCATION_2: u32 = 0x18;
    const LOCATION_3: u32 = 0x28;
    const LOCATION_4: u32 = 0x38;
    const STAMP: u32 = 0x50;
    const STAMP_2: u32 = 0x54;
    const STAMP_3: u32 = 0x58;
    const STAMP_4: u32 = 0x4c;
    const STAMP_5: u32 = 0x5c;
    const STAMP_6: u32 = 0x60;
    let actor = Ptr::<()>::new(e.mem.u32(this.addr()));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(actor), 0u32)
    );
    for (offset, size) in [
        (FIELD_4, SIZE),
        (FIELD_48, SIZE_2),
        (FIELD_4A, SIZE_2),
        (FIELD_64, 1),
        (FIELD_65, 1),
    ] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(this.byte_add(offset)),
                crate::word_as(size),
                0u32
            )
        );
    }
    for location in [LOCATION, LOCATION_2, LOCATION_3, LOCATION_4] {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_7b70,
            crate::forms::lifecycle::bgs_world_location_save_game(
                e,
                crate::word_as(this.byte_add(location)),
                crate::word_as(buffer)
            )
        );
    }
    for stamp in [STAMP, STAMP_2, STAMP_3, STAMP_4, STAMP_5, STAMP_6] {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_5f90,
            crate::ai::combat_procedures::combat_time_stamp_save_game(
                e,
                crate::word_as(this.byte_add(stamp)),
                crate::word_as(buffer)
            )
        );
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005f_73f0, playercharacter_get_permanent_actor_value(Ptr, u32) -> i32),
        entry!(0x0087_d6c0, fld1_get(Ptr) -> f64),
        entry!(0x008c_8130, mobile_object_tasklet_data_process(Ptr)),
        entry!(0x008c_81c0, aitaskmanager_get_ui_count(Ptr, Ptr, u32) -> bool),
        entry!(
            0x008c_8240,
            mobile_object_tasklet_data_run_to_completion(Ptr, u32)
        ),
        entry!(0x008c_a010, ai_task_queue_push(Ptr, Ptr)),
        entry!(0x008c_a040, ai_task_queue_push_end(Ptr)),
        entry!(0x008d_45f0, creature_destruct(Ptr)),
        entry!(0x008d_46a0, creature_query_get_base_object(Ptr) -> i32),
        entry!(0x008d_4eb0, query_argument(u32) -> f32),
        entry!(0x008d_4f10, query_argument_2(u32) -> f32),
        entry!(0x008d_4f70, query_get_anim_group(u32, u32) -> f64),
        entry!(
            0x008d_5100,
            character_progression_reward_experience(Ptr, i32)
        ),
        entry!(0x008d_55e0, test_get_level(u32, u32) -> bool),
        entry!(0x008d_5750, followerbarks_get_i32(u32) -> i32),
        entry!(0x008d_5830, get_u32(u32) -> u32),
        entry!(0x008d_5910, follower_barks_get_bark_topic_by_type(u32) -> u32),
        entry!(0x008d_6fc0, highprocess_update_time_stamp_value(Ptr, Ptr)),
        entry!(0x008d_7f80, highprocess_test_clock(Ptr) -> bool),
        entry!(0x008d_8350, middle_high_process_add_gun_drift(Ptr, f32)),
        entry!(
            0x008d_8960,
            middle_high_process_add_radiation_magic_delta(Ptr, f32)
        ),
        entry!(
            0x008d_8990,
            middle_high_process_remove_radiation_magic_delta(Ptr, f32)
        ),
        entry!(0x008d_90b0, high_process_mod_aware_player_timer(Ptr, f32)),
        entry!(0x008d_97a0, high_process_get_radiation_delta(Ptr) -> f32),
        entry!(0x008d_b4c0, highprocess_set_offset(Ptr, f32)),
        entry!(0x008d_d980, high_process_process_searchfor_target(Ptr, Ptr)),
        entry!(0x008d_f060, high_process_process_surface(Ptr, Ptr)),
        entry!(0x008e_26a0, get_offset(Ptr) -> f32),
        entry!(0x008e_40a0, high_process_reduce_detection_timer(Ptr)),
        entry!(0x008e_edc0, high_process_mod_detection_modifier_timer(Ptr)),
        entry!(0x008f_e8f0, high_process_fade_in(Ptr, u32, u8)),
        entry!(0x008f_e960, high_process_fade_out(Ptr, u32, u32, u8)),
        entry!(
            0x008f_e9e0,
            high_process_fade_out_and_move(Ptr, u32, u32, f32, f32, f32)
        ),
        entry!(0x008f_eab0, high_process_fade_and_delete(Ptr, u32)),
        entry!(0x008f_eb60, high_process_fade_and_disable(Ptr, u32)),
        entry!(0x0090_1400, high_process_can_set_default_head_track_target(Ptr) -> bool),
        entry!(0x0090_14d0, high_process_on_new_head_track_target(Ptr)),
        entry!(0x0090_1550, high_process_update_head_track_targets(Ptr)),
        entry!(0x0090_15f0, high_process_get_current_head_track_target(Ptr) -> u32),
        entry!(0x0090_1660, high_process_get_current_head_track_type(Ptr) -> u32),
        entry!(0x0090_16a0, high_process_get_current_head_track_type_string(Ptr) -> u32),
        entry!(0x0090_3160, highprocess_set_offset_2(Ptr, f32)),
        entry!(0x0091_ab30, middle_high_process_get_target_for_package(Ptr, u32, u32) -> u32),
        entry!(0x0091_dd30, middle_high_process_process_combat_one_hour(Ptr, u32, u32) -> bool),
        entry!(0x0091_e780, middle_high_process_set_weapon_flags(Ptr)),
        entry!(
            0x0092_1350,
            middle_high_process_align_to_furniture_and_add_post_anim_sit_sleep(Ptr, u32)
        ),
        entry!(0x0093_75b0, modifierlist_construct(Ptr, u8, f32) -> Ptr),
        entry!(0x0093_7730, modifier_list_get_modifier(Ptr, u8) -> f64),
        entry!(0x0093_7870, modifierlist_test_modifier_value(Ptr, u32) -> bool),
        entry!(0x0093_7d30, modifierlist_construct_2(Ptr) -> Ptr),
        entry!(0x0093_ab80, playercharacter_invoke_global_object(Ptr, f32)),
        entry!(
            0x0093_abe0,
            actor_value_owner_update_actor_value_owner_base(Ptr, Ptr, Ptr)
        ),
        entry!(0x0093_ad30, playercharacter_query_ftol(Ptr, u32) -> i32),
        entry!(0x0093_ad60, player_character_get_permanent_actor_float_value(Ptr, u32) -> f32),
        entry!(
            0x0093_ae80,
            playercharacter_invoke_argument(Ptr, u32, i32, Ptr)
        ),
        entry!(
            0x0093_afb0,
            playercharacter_invoke_argument_2(Ptr, u32, f32, Ptr)
        ),
        entry!(
            0x0093_b0f0,
            playercharacter_invoke_argument_3(Ptr, u32, i32, Ptr)
        ),
        entry!(
            0x0093_b240,
            playercharacter_invoke_argument_4(Ptr, u32, f32, Ptr)
        ),
        entry!(
            0x0093_e530,
            player_character_set_slow_mo_camera(Ptr, u32, f32, bool, u32)
        ),
        entry!(0x0094_6140, timed_curve_advance(Ptr, f32) -> bool),
        entry!(0x0094_6190, timed_curve_value(Ptr) -> f32),
        entry!(0x0094_6280, timed_curve_is_over(Ptr) -> bool),
        entry!(0x0094_a070, playercharacter_get_f32(Ptr) -> f32),
        entry!(
            0x0094_c3a0,
            playercharacter_update_setting_float_getter(f32)
        ),
        entry!(
            0x0094_c4f0,
            playercharacter_update_clamp_add(Ptr, i32, i32, f32, u32)
        ),
        entry!(0x0095_0290, player_character_update_first_person_zoom(Ptr)),
        entry!(0x0095_0340, player_character_force_temp_3rd_person(Ptr, u8) -> bool),
        entry!(0x0095_2730, magic_target_get_magic_target(Ptr, i32, f32) -> bool),
        entry!(0x0095_3f20, player_character_get_heading(Ptr, u32) -> f32),
        entry!(
            0x0095_ea30,
            playercharacter_call_member_form_get_type(Ptr, Ptr)
        ),
        entry!(0x0096_1190, playercharacter_initialize_count(Ptr, Ptr)),
        entry!(
            0x0096_1c40,
            playercharacter_invoke_player_get_root_node(Ptr, u8, f32)
        ),
        entry!(0x0096_1e30, playercharacter_update_function(Ptr, u8) -> u8),
        entry!(0x0097_9140, ni_matrix3_update_in_order(Ptr)),
        entry!(0x0097_9280, invoke_flag(Ptr)),
        entry!(0x0097_9510, projectile_test_offset(Ptr, u32, u32, u32, u32, u32, u32) -> bool),
        entry!(0x0097_ac30, combat_action_get_attack_cost(u32, u32) -> f32),
        entry!(0x0097_acb0, combat_action_get_movement_cost(u32, u32, u32) -> f32),
        entry!(0x0097_b070, combat_action_attack_ranged_from_cover_get_cost(Ptr, u32, u32) -> f32),
        entry!(0x0097_b240, combat_action_attack_ranged_explosive_get_cost(Ptr, u32, u32) -> f32),
        entry!(0x0097_b4a0, combat_action_attack_melee_get_cost(Ptr, u32, u32) -> f32),
        entry!(0x0097_b5a0, combat_action_attack_hand_to_hand_get_cost(Ptr, u32, u32) -> f32),
        entry!(0x0097_bb90, combat_action_attack_grenade_get_cost(Ptr, u32, u32) -> f32),
        entry!(0x0097_bcc0, combat_action_move_get_cost(Ptr, u32, u32) -> f32),
        entry!(0x0097_d2d0, combat_action_hide_execute(Ptr, u32, i32)),
        entry!(0x0097_d9d0, combat_controller_calculate_attacker_info(Ptr)),
        entry!(0x0097_ef50, actor_is_pathing(Ptr)),
        entry!(0x0097_efe0, actor_update_clock_value(Ptr, u32, u32)),
        entry!(0x0097_f270, update_clock_value(Ptr, u32)),
        entry!(
            0x0097_f580,
            combatcontroller_update_get_target(Ptr, Ptr, u32)
        ),
        entry!(0x0097_fa50, combatcontroller_get_step(Ptr) -> bool),
        entry!(0x0097_fc70, combat_controller_creature_attack_value(Ptr) -> i32),
        entry!(0x0098_0400, combat_controller_get_background_procedure(Ptr, u32) -> Ptr),
        entry!(0x0098_2350, combatcontroller_update_slot(Ptr, Ptr, Ptr)),
        entry!(0x0098_56e0, combat_target_save_game(Ptr, Ptr, u32)),
    ]
}
