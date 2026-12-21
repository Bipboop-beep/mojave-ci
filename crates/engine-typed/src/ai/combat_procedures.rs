use super::components::{
    component_attacker, component_reduce_damage, component_setting_bits,
    component_setting_value_address, component_target, component_timer_expired,
    component_timer_start,
};
use crate::native::Real;
use engine_core::x87::x87_step;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

pub(super) fn controller(e: &Engine, procedure: Ptr) -> Ptr {
    Ptr::new(e.mem.u32(procedure.addr() + 4))
}

pub(super) fn position(e: &mut Engine, actor: Ptr) -> Ptr {
    Ptr::new(e.vcall(actor.addr(), 0x1f4, &[]).u32())
}

pub(super) fn combat_state(e: &mut Engine, p: Ptr) -> Ptr {
    let owner = controller(e, p);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, owner)
    )
}

pub(super) fn fail(e: &mut Engine, p: Ptr, reason: u32) {
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_aac0,
        super::lifecycle::combatprocedureactivateobject_initialize_field_c(e, p, reason)
    );
}

pub(super) fn move_mode(e: &mut Engine, p: Ptr, mode: u32) {
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_6e20,
        super::operations::combat_procedure_set_move_mode(e, p, mode)
    );
}

pub(super) fn timer_start_time(e: &mut Engine, at: Ptr) -> f64 {
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7f50,
        crate::pathing::search::first_float(e, at.cast())
    )
}
pub(super) fn timer_duration(e: &mut Engine, at: Ptr) -> f64 {
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_9130,
        crate::pathing::search::second_float(e, at.cast())
    )
}

pub(super) fn component_time_stamp_age(e: &mut Engine, stamp: Ptr) -> f32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5e00,
        crate::cell_refs::reference_updates::extradataobjects_query(e, crate::word_as(stamp))
    )
}

pub(crate) fn component_time_stamp(e: &mut Engine, stamp: Ptr) -> f32 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7f50,
        crate::pathing::search::first_float(e, crate::word_as(stamp))
    ))
    .f32()
}

fn component_step(e: &Engine, this: Ptr, index: u32) -> u32 {
    const STRIDE: u32 = 4;
    let steps = e.mem.u32(this.addr());
    e.mem.u32(steps.wrapping_add(index.wrapping_mul(STRIDE)))
}

fn component_setting_value(e: &mut Engine, setting: u32) -> f32 {
    let value = component_setting_value_address(e, setting);
    e.mem.f32(value)
}

fn component_is_finite_time(e: &mut Engine, bits: u32) -> bool {
    const FLT_MAX_CONSTANT: u32 = 0x0108_e360;
    let max = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(FLT_MAX_CONSTANT),
    )));
    let value = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(bits)));
    (max > value) && (value > (-max))
}

fn component_style_of(e: &mut Engine, this: Ptr) -> u32 {
    let controller = super::combat_behavior::component_controller_of(e, this);
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_0070,
        super::fields::combatcontroller_read_u32_at_f4(e, crate::word_as(controller))
    )
}

fn component_style_random(e: &mut Engine, style: u32, low: u32) -> f64 {
    const FIELD_4: u32 = 4;
    let high = engine_core::x87::x87_quiet_bits(e.mem.u32((style + low) + FIELD_4));
    let low = engine_core::x87::x87_quiet_bits(e.mem.u32(style + low));
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_6b70, crate::forms::operations::random_float(e, crate::word_as(low), crate::word_as(high)); registers low, high).f64()
}

fn component_calendar_stamp(e: &mut Engine) -> u32 {
    const CALENDAR: u32 = 0x011d_e7b8;
    const SHIFT: u32 = 9;
    const SHIFT_2: u32 = 0xd;
    let month = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_7d20,
        crate::save::calendar::calendar_get_month(e, crate::word_as(CALENDAR))
    ))
    .u32()
        << SHIFT;
    let day = u32::from_ne_bytes(
        i32::from(i8::from_ne_bytes(
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                super::FAMILY,
                0x0086_7d60,
                super::middle_low_process::calendar_day(e, crate::word_as(CALENDAR))
            ))
            .u8()
            .to_ne_bytes(),
        ))
        .to_ne_bytes(),
    );
    let year = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_7c60,
        crate::save::calendar::fn_00867c60(e, crate::word_as(CALENDAR))
    ))
    .u32()
        << SHIFT_2;
    (month | day) | year
}

fn component_resolve(e: &mut Engine, field: u32, target: u32) {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    let id = e.mem.u32(field);
    let resolved = if id != 0 {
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
                crate::word_as(TYPE_TES_FORM),
                crate::word_as(target),
                0u32
            )
        )
    } else {
        0u32
    };
    e.mem.set_u32(field, resolved);
}

fn component_ftol_byte(e: &mut Engine, value: f64) -> i8 {
    i8::from_ne_bytes(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, value)
        ))
        .u8()
        .to_ne_bytes(),
    )
}

// Typed from 00985800
pub fn combat_target_load_game(e: &mut Engine, this: Ptr, buffer: Ptr, _unused_2: u32) {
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
    const SLOT: u32 = 0;
    const LIMIT: u8 = 0xe;
    const FIELD_38: u32 = 0x38;
    const STAMP: u32 = 0x50;
    const STAMP_2: u32 = 0x54;
    const STAMP_3: u32 = 0x58;
    const STAMP_4: u32 = 0x4c;
    const STAMP_5: u32 = 0x5c;
    const LIMIT_2: u8 = 0xd;
    const FIELD_60: u32 = 0x60;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this)
        )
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
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.byte_add(offset)),
                crate::word_as(size)
            )
        );
    }
    for location in [LOCATION, LOCATION_2, LOCATION_3] {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_7ba0,
            crate::forms::operations::bgs_world_location_load_game(
                e,
                crate::word_as(this.byte_add(location)),
                crate::word_as(buffer)
            )
        );
    }
    if e.vcall(buffer.addr(), SLOT, &args![]).u8() >= LIMIT {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_7ba0,
            crate::forms::operations::bgs_world_location_load_game(
                e,
                crate::word_as(this.byte_add(FIELD_38)),
                crate::word_as(buffer)
            )
        );
    }
    for stamp in [STAMP, STAMP_2, STAMP_3, STAMP_4, STAMP_5] {
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_5ff0,
            combat_time_stamp_load_game(
                e,
                crate::word_as(this.byte_add(stamp)),
                crate::word_as(buffer)
            )
        );
    }
    if e.vcall(buffer.addr(), SLOT, &args![]).u8() >= LIMIT_2 {
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_5ff0,
            combat_time_stamp_load_game(
                e,
                crate::word_as(this.byte_add(FIELD_60)),
                crate::word_as(buffer)
            )
        );
    }
}

// Typed from 00985b40
pub fn combatgroup_query_distance_squared(e: &mut Engine, this: Ptr, location: Ptr) -> f32 {
    const GLOBAL: u32 = 0x0108_d5a0;
    const GLOBAL_2: u32 = 0x0108_d598;
    const I_TARGET_ID: u32 = 0x14;
    const GLOBAL_3: u32 = 0x0102_0758;
    let remaining = engine_core::typed_call!(
        super::FAMILY,
        0x0098_5bb0,
        combatgroup_query_time_stamp_age(e, crate::word_as(this)); inline);
    let distance = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x00527a40,
        crate::forms::forms_016::bgs_world_location_get_distance_squared(
            e,
            crate::word_as(location),
            crate::word_as(this)
        )
    );
    let cap = e.mem.f32(GLOBAL);
    let distance = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, crate::word_as(distance), crate::word_as(cap))
    );
    let divisor = e.mem.f64(GLOBAL_2);
    let mut score =
        (x87_step(f64::from(remaining)) - (x87_step(f64::from(distance)) / divisor)).single();
    if e.mem.u32(this.byte_add(I_TARGET_ID).addr()) != 0 {
        let bonus = e.mem.f64(GLOBAL_3);
        score = (x87_step(f64::from(score)) + bonus).single();
    }
    score
}

// Typed from 00985bb0
pub fn combatgroup_query_time_stamp_age(e: &mut Engine, this: Ptr) -> f32 {
    const F_TIME_STAMP: u32 = 0x10;
    const F_SCORE: u32 = 0x18;
    let age = e
        .call(
            0x0043_5e00,
            &engine_core::args![this.byte_add(F_TIME_STAMP)],
        )
        .f32();
    crate::native::to_float(f64::from(e.mem.f32(this.byte_add(F_SCORE).addr())) - f64::from(age))
}

// Typed from 009871e0
pub fn combatgroup_get_f_detection_event_time_stamp(e: &mut Engine, this: Ptr) -> bool {
    const F_DETECTION_EVENT_TIME_STAMP: u32 = 0x5c;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    let stamp = e
        .mem
        .f32(this.byte_add(F_DETECTION_EVENT_TIME_STAMP).addr());
    let zero = e.mem.f64(ZERO_DOUBLE);
    f64::from(stamp) == zero
}

// Typed from 009897a0
pub fn combatgroup_test_f_last_detected_time_stamp(e: &mut Engine, this: Ptr) -> bool {
    const F_LAST_DETECTED_TIME_STAMP: u32 = 0x50;
    const RECORD: u32 = 0x011c_e9b4;
    let age = component_time_stamp_age(e, this.byte_add(F_LAST_DETECTED_TIME_STAMP));
    super::process_tasks::component_setting_float(e, RECORD) > age
}

// Typed from 0098a470
pub fn combat_group_check_group_strategy_chosen_time_stamp(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    limit: f32,
) -> bool {
    const F_LAST_GROUP_STRATEGY_CHOSEN_TIME_STAMP: u32 = 0x44;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const I_LAST_GROUP_STRATEGY_CHOSEN_INDEX: u32 = 0x40;
    let stamp = this.byte_add(F_LAST_GROUP_STRATEGY_CHOSEN_TIME_STAMP);
    let value = component_time_stamp(e, stamp);
    let zero = e.mem.f64(ZERO_DOUBLE);
    if f64::from(value) == zero {
        return true;
    }
    if e.mem
        .u32(this.byte_add(I_LAST_GROUP_STRATEGY_CHOSEN_INDEX).addr())
        != index
    {
        return true;
    }
    let age = component_time_stamp_age(e, stamp);
    limit < age
}

// Typed from 0098a4d0
pub fn combatgroup_query_member_count(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_A4: u32 = 0xa4;
    const SLOT: u32 = 0xc;
    const ARGUMENT: u32 = 0x10;
    const SLOT_2: u32 = 0;
    let mut sum = 0.0f32;
    let count = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    );
    for index in 0..count {
        let actor = engine_core::typed_call!(
            super::FAMILY,
            0x0090_3600,
            super::methods::highprocess_query_offset(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        );
        let owner = actor + FIELD_A4;
        let value = e.vcall(owner, SLOT, &args![ARGUMENT]).f32();
        let divisor = e.vcall(owner, SLOT_2, &args![ARGUMENT]).i32();
        sum = crate::native::to_float(f64::from(value) / f64::from(divisor) + f64::from(sum));
    }
    crate::native::to_float(f64::from(sum) / f64::from(count))
}

// Typed from 0098c060
pub fn combatgroup_update_time_stamp_age(
    e: &mut Engine,
    _this: Ptr,
    target: Ptr,
    out_detected: Ptr,
    out_noticed: Ptr,
    out_attacked: Ptr,
) {
    const SEVENTY_DOUBLE: u32 = 0x0107_3568;
    const THIRTY_DOUBLE: u32 = 0x0101_db88;
    const F_LAST_DETECTED_TIME_STAMP: u32 = 0x50;
    const RECORD: u32 = 0x011c_e528;
    const F_LAST_NOTICED_TIME_STAMP: u32 = 0x58;
    const F_LAST_ATTACKED_MEMBER_TIME_STAMP: u32 = 0x60;
    let seventy = e.mem.f64(SEVENTY_DOUBLE);
    let thirty = e.mem.f64(THIRTY_DOUBLE);
    let age = e
        .call(
            0x0043_5e00,
            &engine_core::args![target.byte_add(F_LAST_DETECTED_TIME_STAMP)],
        )
        .f64();
    let remaining = seventy - age;
    let setting = super::process_tasks::component_setting_float(e, RECORD);
    e.mem.set_f32(
        out_detected.addr(),
        crate::native::to_float(f64::from(setting) + remaining),
    );
    let age = e
        .call(
            0x0043_5e00,
            &engine_core::args![target.byte_add(F_LAST_NOTICED_TIME_STAMP)],
        )
        .f64();
    e.mem
        .set_f32(out_noticed.addr(), crate::native::to_float(thirty - age));
    let age = e
        .call(
            0x0043_5e00,
            &engine_core::args![target.byte_add(F_LAST_ATTACKED_MEMBER_TIME_STAMP)],
        )
        .f64();
    e.mem
        .set_f32(out_attacked.addr(), crate::native::to_float(seventy - age));
}

// Typed from 0098cb30
pub fn combatgroup_query_member_count_2(e: &mut Engine, this: Ptr, actor: Ptr) -> f32 {
    const F_MEMBER_COMBAT_STRENGTH: u32 = 0xc0;
    const SLOT: u32 = 0x428;
    const F_COMBAT_STRENGTH: u32 = 0xc;
    if actor.is_null() {
        return e.mem.f32(this.byte_add(F_MEMBER_COMBAT_STRENGTH).addr());
    }
    let mut sum = 0.0f32;
    let members = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    );
    for index in 0..members {
        let member = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_8790,
            crate::ai::run_00988750::fn_00988790(e, crate::word_as(this), crate::word_as(index))
        ))
        .ptr::<()>();
        let member_actor = Ptr::<()>::new(e.mem.u32(member.addr()));
        let process = e.vcall(member_actor.addr(), SLOT, &args![]).u32();
        if (actor == member_actor) && (process != 0) {
            let state = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_6150,
                crate::cell_refs::records::get_tes_world_space_p_music_type(
                    e,
                    crate::word_as(process)
                )
            )
            .addr();
            let strength = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_3700,
                crate::cell_refs::tes::fn_00453700(e, crate::word_as(state))
            );
            if strength > 0.0f32 {
                sum = crate::native::to_float(f64::from(sum) + f64::from(strength));
            }
        } else {
            if (process == 0)
                || (!engine_core::typed_call!(
                    super::FAMILY,
                    0x0098_1990,
                    super::methods::combat_controller_is_fleeing(e, crate::word_as(process))
                ))
            {
                let strength = e.mem.f32(member.byte_add(F_COMBAT_STRENGTH).addr());
                if strength > 0.0f32 {
                    sum = crate::native::to_float(f64::from(sum) + f64::from(strength));
                }
            }
        }
    }
    sum
}

// Typed from 0098cc20
pub fn combatgroup_query_member_count_3(e: &mut Engine, this: Ptr, actor: Ptr) -> f32 {
    const F_AVERAGE_MEMBER_DAMAGE_PER_SECOND: u32 = 0xc4;
    const SLOT: u32 = 0x428;
    const FIELD_1: u32 = 1;
    const F_COMBAT_STRENGTH: u32 = 0xc;
    const F_DAMAGE_PER_SECOND: u32 = 8;
    if actor.is_null() {
        return e
            .mem
            .f32(this.byte_add(F_AVERAGE_MEMBER_DAMAGE_PER_SECOND).addr());
    }
    let mut sum = 0.0f32;
    let members = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    );
    let mut counted = 0u32;
    for index in 0..members {
        let member = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_8790,
            crate::ai::run_00988750::fn_00988790(e, crate::word_as(this), crate::word_as(index))
        ))
        .ptr::<()>();
        let member_actor = Ptr::<()>::new(e.mem.u32(member.addr()));
        let process = e.vcall(member_actor.addr(), SLOT, &args![]).u32();
        if (actor == member_actor) && (process != 0) {
            let state = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_6150,
                crate::cell_refs::records::get_tes_world_space_p_music_type(
                    e,
                    crate::word_as(process)
                )
            )
            .addr();
            let damage = engine_core::typed_call!(
                super::FAMILY,
                0x0097_9260,
                super::fields::read_f32_at_d4(e, crate::word_as(state))
            );
            if damage > 0.0f32 {
                sum = crate::native::to_float(f64::from(sum) + f64::from(damage));
                counted += FIELD_1;
            }
        } else {
            let usable = (process == 0)
                || (!engine_core::typed_call!(
                    super::FAMILY,
                    0x0098_1990,
                    super::methods::combat_controller_is_fleeing(e, crate::word_as(process))
                ));
            if usable && (e.mem.f32(member.byte_add(F_COMBAT_STRENGTH).addr()) >= 0.0f32) {
                let damage = e.mem.f32(member.byte_add(F_DAMAGE_PER_SECOND).addr());
                sum = crate::native::to_float(f64::from(sum) + f64::from(damage));
                counted += FIELD_1;
            }
        }
    }
    if counted != 0 {
        sum = crate::native::to_float(f64::from(sum) / f64::from(counted));
    }
    sum
}

// Typed from 00990480
pub fn combatgroupstrategy_construct(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_58: u32 = 0x58;
    const FIELD_5C: u32 = 0x5c;
    let first = e.mem.f32(this.addr() + FIELD_58);
    let second = e.mem.f32(this.addr() + FIELD_5C);
    second < first
}

// Typed from 00990500
pub fn combatgroup_compute_member_health_percentage(e: &mut Engine, this: Ptr) -> f32 {
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const F_MEMBER_HEALTH_PERCENTAGE: u32 = 0x14;
    let zero = e.mem.f64(ZERO_DOUBLE);
    if f64::from(e.mem.f32(this.byte_add(F_MEMBER_HEALTH_PERCENTAGE).addr())) == zero {
        let group = Ptr::<()>::new(e.mem.u32(this.addr()));
        let value = engine_core::typed_call!(
            super::FAMILY,
            0x0098_a4d0,
            combatgroup_query_member_count(e, crate::word_as(group)); inline);
        e.mem
            .set_f32(this.byte_add(F_MEMBER_HEALTH_PERCENTAGE).addr(), value);
    }
    e.mem.f32(this.byte_add(F_MEMBER_HEALTH_PERCENTAGE).addr())
}

// Typed from 00990b70
pub fn combat_group_strategy_fall_back_can_execute(
    e: &mut Engine,
    _this: Ptr,
    group: Ptr,
    data: Ptr,
) -> bool {
    const LIMIT: i32 = 2;
    const TIME_FLANK_FALL_BACK: u32 = 0x0101_8f5c;
    const FALL_BACK_HEALTH: u32 = 0x0102_6998;
    if i32::from_ne_bytes(
        (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, data)
        ))
        .to_ne_bytes(),
    ) < LIMIT
    {
        return false;
    }
    let time = engine_core::x87::x87_quiet_bits(e.mem.u32(TIME_FLANK_FALL_BACK));
    if !engine_core::typed_call!(
        super::FAMILY,
        0x0098_a470,
        combat_group_check_group_strategy_chosen_time_stamp(
            e,
            crate::word_as(group),
            0u32,
            crate::word_as(time)
        )
    ) {
        return false;
    }
    let health = engine_core::typed_call!(super::FAMILY, 0x0099_0500, combatgroup_compute_member_health_percentage(e, crate::word_as(data)); registers data).f64();
    let limit = e.mem.f64(FALL_BACK_HEALTH);
    (health <= limit) || health.is_nan()
}

// Typed from 00990d60
pub fn combat_group_strategy_advance_can_execute(
    e: &mut Engine,
    _this: Ptr,
    group: Ptr,
    data: Ptr,
) -> bool {
    const LIMIT: i32 = 2;
    const TIME_AMBUSH_ADVANCE: u32 = 0x0103_4294;
    const SLOT: u32 = 0x428;
    const SLOT_2: u32 = 0x1f4;
    const FRAME_BYTES: u32 = 0xc;
    const ADVANCE_DISTANCE: u32 = 0x0101_ece0;
    if (i32::from_ne_bytes(
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_0890,
            super::methods::bs_simple_array_get_offset(e, crate::word_as(data))
        )
        .to_ne_bytes(),
    )) < LIMIT
    {
        return false;
    }
    let time = engine_core::x87::x87_quiet_bits(e.mem.u32(TIME_AMBUSH_ADVANCE));
    if !engine_core::typed_call!(
        super::FAMILY,
        0x0098_a470,
        combat_group_check_group_strategy_chosen_time_stamp(
            e,
            crate::word_as(group),
            1u32,
            crate::word_as(time)
        )
    ) {
        return false;
    }
    if engine_core::typed_call!(
        super::FAMILY,
        0x0099_0540,
        super::operations::combatgroupstrategy_query_data_min_detection(e, crate::word_as(data))
    ) <= 0
    {
        return false;
    }
    let count = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(data))
    );
    for index in 0..count {
        let entry = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0099_0aa0,
            crate::dispatch::forward::combatgroupstrategy_forward_to_member_array_element_2(
                e,
                crate::word_as(data),
                crate::word_as(index)
            )
        )
        .addr();
        let actor = e.mem.u32(entry);
        let combat = e.vcall(actor, SLOT, &args![]).u32();
        let target = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_30b0,
            crate::magic::alchemy_item::addiction_item(e, crate::word_as(combat))
        );
        if target == 0 {
            continue;
        }
        let target_position = e.vcall(target, SLOT_2, &args![]).u32();
        let actor = e.mem.u32(entry);
        let actor_position = e.vcall(actor, SLOT_2, &args![]).u32();
        let distance = e.with_stack(FRAME_BYTES, |e, difference| {
            engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(actor_position), crate::word_as(difference), crate::word_as(target_position)));
            engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(difference)); registers difference).f64()
        });
        let limit = e.mem.f64(ADVANCE_DISTANCE);
        if distance < limit {
            return false;
        }
    }
    true
}

// Typed from 009915e0
pub fn set_accumulated_value(e: &mut Engine, amount: f32) {
    const ACCUMULATED_VALUE: u32 = 0x011f_1bf0;
    let total = e.mem.f32(ACCUMULATED_VALUE);
    e.mem.set_f32(
        ACCUMULATED_VALUE,
        crate::native::to_float(f64::from(total) + f64::from(amount)),
    );
}

// Typed from 00994050
pub fn test_plan_is_done(e: &mut Engine, this: Ptr, controller: u32) -> bool {
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 2;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 4;
    const SLOT_2: u32 = 8;
    let p = this.addr();
    loop {
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0097_e490,
            crate::dispatch::methods::get_offset_2(e, crate::word_as(this))
        ))
        .u8()
            != 0
        {
            break;
        }
        let current = e.mem.u32(p + FIELD_8);
        let action = e.mem.u32(component_step(e, this, current));
        if !e
            .call(0x0099_4250, &args![Ptr::<()>::new(action), ARGUMENT])
            .bool()
        {
            break;
        }
        let current = e.mem.u32(p + FIELD_8);
        let value = e.mem.u32(component_step(e, this, current) + FIELD_C);
        let action = e.mem.u32(component_step(e, this, current));
        e.vcall(action, SLOT, &args![controller, value]);
        let current = e.mem.u32(p + FIELD_8);
        e.mem.set_u32(p + FIELD_8, current.wrapping_add(1));
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_e490,
        crate::dispatch::methods::get_offset_2(e, crate::word_as(this))
    ))
    .u8()
        == 0
    {
        let mut start = true;
        let current = e.mem.u32(p + FIELD_8);
        let current_step = component_step(e, this, current);
        let running_action = engine_core::typed_call!(
            super::FAMILY,
            0x008c_dd90,
            super::run_008caa70::word_at_a8(e, crate::word_as(controller))
        );
        if e.mem.u32(current_step) == running_action {
            let current = e.mem.u32(p + FIELD_8);
            let current_step = component_step(e, this, current);
            let running_value = engine_core::typed_call!(
                super::FAMILY,
                0x009e_e040,
                super::operations::dialogue_package_get_actor_started_conversation(
                    e,
                    crate::word_as(controller)
                )
            )
            .addr();
            if e.mem.u32(current_step + FIELD_C) == running_value {
                let current = e.mem.u32(p + FIELD_8);
                let value = e.mem.u32(component_step(e, this, current) + FIELD_C);
                let action = e.mem.u32(component_step(e, this, current));
                if ((e.vcall(action, SLOT_2, &args![controller, value]).u8() != 0)
                    && (engine_core::typed_call!(super::FAMILY, 0x0098_0470, super::operations::combatcontroller_test_p_action_procedure(e, crate::word_as(controller)); registers controller).u8() == 0))
                    && (engine_core::typed_call!(super::FAMILY, 0x0098_04d0, super::methods::combatcontroller_test_p_action_procedure(e, crate::word_as(controller)); registers controller).u8() == 0)
                {
                    start = false;
                }
            }
        }
        if start {
            engine_core::typed_call!(
                super::FAMILY,
                0x0098_0250,
                super::operations::combatcontroller_invoke_in_order(e, crate::word_as(controller))
            );
            let current = e.mem.u32(p + FIELD_8);
            let value = e.mem.u32(component_step(e, this, current) + FIELD_C);
            let action = e.mem.u32(component_step(e, this, current));
            e.vcall(action, SLOT, &args![controller, value]);
            let current = e.mem.u32(p + FIELD_8);
            let action = e.mem.u32(component_step(e, this, current));
            engine_core::typed_call!(
                super::FAMILY,
                0x009d_b930,
                super::actor_mover::set_retry_count(
                    e,
                    crate::word_as(controller),
                    crate::word_as(action)
                )
            );
            let current = e.mem.u32(p + FIELD_8);
            let value = e.mem.u32(component_step(e, this, current) + FIELD_C);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_68d0,
                crate::cell_refs::fields::tesobjectcell_write_u32_at_b0(
                    e,
                    crate::word_as(controller),
                    crate::word_as(value)
                )
            );
        }
        let current = e.mem.u32(p + FIELD_8);
        e.mem.set_u32(p + FIELD_8, current.wrapping_add(1));
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_e490,
        crate::dispatch::methods::get_offset_2(e, crate::word_as(this))
    ))
    .u8()
        != 0
}

// Typed from 00996ce0
pub fn combatplanner_get_count(e: &mut Engine, this: Ptr) -> u32 {
    const COUNT: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const VALUE: u32 = 4;
    const FIELD_18: u32 = 0x18;
    const FIELD_14: u32 = 0x14;
    for index in 0..COUNT {
        let bucket = (this.addr() + FIELD_4) + VALUE * index;
        let entry = e.mem.u32(bucket);
        if entry == 0 {
            continue;
        }
        let next = e.mem.u32(entry + FIELD_18);
        if next == 0 {
            e.mem.set_u32(bucket, 0);
        } else {
            e.mem.set_u32(next + FIELD_14, bucket);
            let next = e.mem.u32(e.mem.u32(bucket) + FIELD_18);
            e.mem.set_u32(bucket, next);
        }
        e.mem.set_u32(entry + FIELD_14, 0);
        e.mem.set_u32(entry + FIELD_18, 0);
        return entry;
    }
    0
}

// Typed from 00997c30
pub fn combatstate_update_b_has_hand_to_hand_equip(e: &mut Engine, this: Ptr) {
    const B_HAS_HAND_TO_HAND_EQUIP: u32 = 0x75;
    const STEP: u32 = 0xa4;
    const SLOT: u32 = 8;
    const C_STARTING_CONFIDENCE: u32 = 0xc8;
    const C_CURRENT_CONFIDENCE: u32 = 0xc9;
    const B_INITIALIZING: u32 = 0x1c8;
    let attacker = component_attacker(e, this);
    let equipped = e
        .call(0x0097_f310, &engine_core::args![attacker, 0u32])
        .u8();
    e.mem
        .set_u8(this.byte_add(B_HAS_HAND_TO_HAND_EQUIP).addr(), equipped);
    e.inline_helper().call(0x0099_93c0, &args![this]);
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_7cb0,
        super::components::combatstate_invoke_in_order(e, crate::word_as(this))
    );
    let confidence = e
        .vcall(attacker.wrapping_add(STEP), SLOT, &args![1u32])
        .u8();
    e.mem
        .set_u8(this.byte_add(C_STARTING_CONFIDENCE).addr(), confidence);
    let starting = e.mem.u8(this.byte_add(C_STARTING_CONFIDENCE).addr());
    e.mem
        .set_u8(this.byte_add(C_CURRENT_CONFIDENCE).addr(), starting);
    e.mem.set_u8(this.byte_add(B_INITIALIZING).addr(), 0);
}

// Typed from 00998980
pub fn combatstate_test_time_stamp_elapsed(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x98;
    const RECORD: u32 = 0x011c_ea98;
    let elapsed = e
        .call(
            0x0043_5e00,
            &engine_core::args![this.addr().wrapping_add(ARGUMENT)],
        )
        .f64();
    let limit = component_setting_value(e, RECORD);
    f64::from(limit) > elapsed
}

// Typed from 009990c0
pub fn combatstate_address_of_zero_double(e: &mut Engine, this: Ptr) -> bool {
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const F_DELAY: u32 = 4;
    let zero = e.mem.f64(ZERO_DOUBLE);
    (f64::from(e.mem.f32(this.byte_add(F_DELAY).addr()))) < zero
}

// Typed from 00999120
pub fn combatstate_test_step(e: &mut Engine, this: u32) -> bool {
    const STEP: u32 = 0xb4;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    let value = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_9130,
        crate::pathing::search::second_float(e, crate::word_as(this.wrapping_add(STEP)))
    );
    let zero = e.mem.f64(ZERO_DOUBLE);
    value == zero
}

// Typed from 00999260
pub fn combatstate_update_argument(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0x1e4;
    const I_COMBAT_PERMISSIONS: u32 = 0x90;
    const MASK: u32 = 0xffff_00ff;
    const RECORD: u32 = 0x011c_e954;
    const MASK_2: u32 = 0x100;
    const FIVE: u32 = 0x0101_712c;
    const ARGUMENT_2: u32 = 0x1ec;
    const MASK_3: u32 = 0xffff_ff00;
    const P_COMBAT_CONTROLLER: u32 = 0x1c4;
    const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const MASK_4: u32 = 2;
    const TEN: u32 = 0x0101_7b78;
    component_attacker(e, this);
    let short_timer = this.addr().wrapping_add(ARGUMENT);
    if component_timer_expired(e, short_timer) {
        let permissions = e.mem.u32(this.byte_add(I_COMBAT_PERMISSIONS).addr()) & MASK;
        e.mem
            .set_u32(this.byte_add(I_COMBAT_PERMISSIONS).addr(), permissions);
        let chance = component_setting_bits(e, RECORD);
        if engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004d_ff00,
            crate::scene::unplaced_a_004::random_chance(e, crate::word_as(chance))
        ) {
            let permissions = e.mem.u32(this.byte_add(I_COMBAT_PERMISSIONS).addr()) | MASK_2;
            e.mem
                .set_u32(this.byte_add(I_COMBAT_PERMISSIONS).addr(), permissions);
        }
        let delay = engine_core::x87::x87_quiet_bits(e.mem.u32(FIVE));
        component_timer_start(e, short_timer, delay);
    }
    let long_timer = this.addr().wrapping_add(ARGUMENT_2);
    if component_timer_expired(e, long_timer) {
        let permissions = e.mem.u32(this.byte_add(I_COMBAT_PERMISSIONS).addr()) & MASK_3;
        e.mem
            .set_u32(this.byte_add(I_COMBAT_PERMISSIONS).addr(), permissions);
        let controller = e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr());
        let plan = engine_core::typed_call!(
            super::FAMILY,
            0x0098_0070,
            super::fields::combatcontroller_read_u32_at_f4(e, crate::word_as(controller))
        );
        let value = engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_5460,
            crate::animation::transform::scale_of(e, crate::word_as(plan))
        );
        let hundred = e.mem.f64(HUNDRED_DOUBLE);
        let chance = crate::native::to_float(f64::from(value) / hundred);
        if engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004d_ff00,
            crate::scene::unplaced_a_004::random_chance(
                e,
                crate::word_as(engine_core::x87::x87_quiet_bits(chance.to_bits()))
            )
        ) {
            let permissions = e.mem.u32(this.byte_add(I_COMBAT_PERMISSIONS).addr()) | 1;
            e.mem
                .set_u32(this.byte_add(I_COMBAT_PERMISSIONS).addr(), permissions);
        }
        let zero = e.mem.f64(ZERO_DOUBLE);
        if f64::from(value) > zero {
            let permissions = e.mem.u32(this.byte_add(I_COMBAT_PERMISSIONS).addr()) | MASK_4;
            e.mem
                .set_u32(this.byte_add(I_COMBAT_PERMISSIONS).addr(), permissions);
        }
        let delay = engine_core::x87::x87_quiet_bits(e.mem.u32(TEN));
        component_timer_start(e, long_timer, delay);
    }
}

// Typed from 0099a2d0
pub fn combatstate_query_count(e: &mut Engine, this: u32) -> u32 {
    const COUNT: u32 = 7;
    const LIMIT: u32 = 6;
    let mut best = 0.0f32;
    let mut result = 0u32;
    for index in 0..COUNT {
        let value = engine_core::typed_call!(
            super::FAMILY,
            0x0097_ac90,
            super::components::combataction_get_stride(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        );
        if best < value {
            best = engine_core::x87::x87_quiet(value);
            result = if index == LIMIT {
                0
            } else {
                engine_core::typed_call!(
                    super::FAMILY,
                    0x0097_c150,
                    super::components::combatactions_get_stride_2(
                        e,
                        crate::word_as(this),
                        crate::word_as(index)
                    )
                )
            };
        }
    }
    result
}

// Typed from 0099a720
pub fn combatstate_update_f_disarmed_dps(e: &mut Engine, this: Ptr) {
    const F_DISARMED_DPS: u32 = 0x64;
    const F_MAX_COMBAT_WEAPON_DPS: u32 = 0x58;
    const RECORD: u32 = 0x011c_e058;
    const ARGUMENT: u32 = 0x1d4;
    let disarmed = e.mem.f32(this.byte_add(F_DISARMED_DPS).addr());
    let best = e.mem.f32(this.byte_add(F_MAX_COMBAT_WEAPON_DPS).addr());
    if best > disarmed {
        let best =
            engine_core::x87::x87_quiet(e.mem.f32(this.byte_add(F_MAX_COMBAT_WEAPON_DPS).addr()));
        e.mem.set_f32(this.byte_add(F_DISARMED_DPS).addr(), best);
        let delay = component_setting_bits(e, RECORD);
        component_timer_start(e, this.addr().wrapping_add(ARGUMENT), delay);
    }
    e.inline_helper().call(0x0099_93c0, &args![this]);
}

// Typed from 0099abc0
pub fn combat_state_get_last_seen_target_firing_location(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) -> bool {
    const ARGUMENT: u32 = 2;
    const Z: u32 = 8;
    if !e
        .inline_helper()
        .call(0x0099_ab50, &engine_core::args![this, out])
        .bool()
    {
        return false;
    }
    let target = component_target(e, this);
    let offset = engine_core::typed_call!(super::FAMILY, 0x009a_8460, super::combat_utilities::projection::get_target_firing_z_offset(e, crate::word_as(target), crate::word_as(ARGUMENT), true); registers target, ARGUMENT, 1u32).f64();
    let z = e.mem.f32(out.byte_add(Z).addr());
    e.mem.set_f32(
        out.byte_add(Z).addr(),
        crate::native::to_float(offset + f64::from(z)),
    );
    true
}

// Typed from 0099cc60
pub fn combatstate_test_frame_bytes(
    e: &mut Engine,
    location: u32,
    point: u32,
    skip_range: u8,
) -> bool {
    const FRAME_BYTES: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const RANGE_SQUARED_DOUBLE: u32 = 0x0108_d658;
    if skip_range == 0 {
        let far = e.with_stack(FRAME_BYTES, |e, frame| {
            let own = frame.addr();
            let difference = frame.addr() + FIELD_C;
            let from = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_3420, crate::scripts::quest_commands::copy_position_words(e, crate::word_as(location), crate::word_as(own)))).ptr::<()>().addr();
            engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(point), crate::word_as(difference), crate::word_as(from)));
            let squared = engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(difference)); registers difference).f64();
            let limit = e.mem.f64(RANGE_SQUARED_DOUBLE);
            squared > limit
        });
        if far {
            return false;
        }
    }
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_7490,
        crate::pathing::pathfind_misc::check_line_of_sight(
            e,
            crate::word_as(location),
            crate::word_as(point),
            engine_core::Ptr::new(0),
            engine_core::Ptr::new(0)
        )
    )
}

// Typed from 0099d310
pub fn combat_state_build_covered_move_request(e: &mut Engine, this: Ptr, request: u32) {
    const P_COMBAT_CONTROLLER: u32 = 0x1c4;
    const STEP: u32 = 0xa4;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x10;
    const B_TARGET_SPACE_DIFFERENT: u32 = 0x74;
    const SLOT_2: u32 = 0x1f4;
    const P_COVER_LOCATION: u32 = 0xe4;
    const STEP_2: u32 = 0x68;
    let attacker = component_attacker(e, this);
    let target = component_target(e, this);
    let radius = crate::native::to_float(engine_core::typed_call!(super::FAMILY, 0x008b_e1b0, super::actor_p6b::radius(e, crate::word_as(attacker)); registers attacker).f64()).to_bits();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_7610,
        crate::forms::unplaced_a_004::set_float_b0(
            e,
            crate::word_as(request),
            crate::word_as(radius)
        )
    );
    let speed = crate::native::to_float(engine_core::typed_call!(super::FAMILY, 0x008a_0b10, super::actor_p3::actor_get_current_speed(e, crate::word_as(attacker)); registers attacker).f64()).to_bits();
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_5ee0,
        crate::pathing::requests::opt_set_max(e, crate::word_as(request), crate::word_as(speed))
    );
    let controller = e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr());
    let stand = crate::native::to_float(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_36e0, crate::cell_refs::tes::fn_004536e0(e, crate::word_as(controller)); registers controller).f64()).to_bits();
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_4ef0,
        crate::pathing::covered_move::set_height_4ef0(
            e,
            crate::word_as(request),
            crate::word_as(stand)
        )
    );
    let controller = e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr());
    if engine_core::typed_call!(
        super::FAMILY,
        0x0099_8a30,
        super::fields::combatstate_read_u8_at_d4(e, crate::word_as(controller))
    ) != 0
    {
        let controller = e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr());
        let crouch =
            crate::native::to_float(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_3700, crate::cell_refs::tes::fn_00453700(e, crate::word_as(controller)); registers controller).f64()).to_bits();
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_4320,
            crate::pathing::cover_request::set_max_cover_distance(
                e,
                crate::word_as(request),
                crate::word_as(crouch)
            )
        );
    }
    let value = e
        .vcall(attacker.wrapping_add(STEP), SLOT, &args![ARGUMENT])
        .u32();
    let value =
        crate::native::to_float(f64::from(i32::from_ne_bytes(value.to_ne_bytes()))).to_bits();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_76c0,
        crate::forms::unplaced_a_004::set_float_c0(
            e,
            crate::word_as(request),
            crate::word_as(value)
        )
    );
    if target != 0 {
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0097_ee90,
            crate::ai::run_0097ee60::fn_0097ee90(e, crate::word_as(this))
        ) && (e.mem.u8(this.byte_add(B_TARGET_SPACE_DIFFERENT).addr()) == 0)
        {
            let position = e.vcall(target, SLOT_2, &args![]).u32();
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006e_4f10,
                crate::pathing::covered_move::set_target_4f10(
                    e,
                    crate::word_as(request),
                    crate::word_as(position)
                )
            );
        }
        let points = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_4fb0,
            crate::pathing::covered_move::target_array_4fb0(e, crate::word_as(request))
        )
        .addr();
        engine_core::typed_call!(crate::ai::FAMILY, 0x0099_cb70, crate::ai::combat_decisions::sum_member_positions(e, crate::word_as(this), crate::word_as(points)); inline);
    }
    let unreachable = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_4f90,
        crate::pathing::covered_move::unreachable_array_4f90(e, crate::word_as(request))
    )
    .addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_0e10,
        combat_state_build_unreachable_cover_locations_array(
            e,
            crate::word_as(this),
            crate::word_as(unreachable)
        ); inline);
    let cover = e.mem.u32(this.byte_add(P_COVER_LOCATION).addr());
    if (cover != 0) && (e.mem.u8(cover.wrapping_add(1)) != 0) {
        let key = e
            .mem
            .u32(this.byte_add(P_COVER_LOCATION).addr())
            .wrapping_add(STEP_2);
        let array = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_4f90,
            crate::pathing::covered_move::unreachable_array_4f90(e, crate::word_as(request))
        )
        .addr();
        engine_core::typed_call!(
            super::FAMILY,
            0x007c_b2e0,
            super::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(array),
                crate::word_as(key)
            )
        );
    }
}

// Typed from 009a0b70
pub fn combatstate_query_p_location_target(e: &mut Engine, this: Ptr) -> f32 {
    const P_LOCATION_TARGET: u32 = 0xc4;
    const LOCATION_TARGET_BONUS_SETTING: u32 = 0x011c_e7f0;
    const F_MAX_DISTANCE: u32 = 0x1c;
    const F_MIN_DISTANCE: u32 = 0x18;
    const THREE_QUARTERS_DOUBLE: u32 = 0x0101_de30;
    if e.mem.u8(
        ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr()))).byte_add(1)).addr(),
    ) != 0
    {
        let target = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr()));
        let bonus = component_setting_value_address(e, LOCATION_TARGET_BONUS_SETTING);
        let maximum = e.mem.f32(target.byte_add(F_MAX_DISTANCE).addr()).to_bits();
        let sum =
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(maximum),
            ))) + crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(bonus))))
            .wide();
        return f32::from_bits(crate::native::to_float(sum).to_bits());
    }
    let target = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr()));
    let maximum = e.mem.f32(target.byte_add(F_MAX_DISTANCE).addr()).to_bits();
    let minimum = e.mem.f32(target.byte_add(F_MIN_DISTANCE).addr()).to_bits();
    let factor = e.mem.f64(THREE_QUARTERS_DOUBLE);
    let span = (crate::native::Main24::narrow(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(maximum),
        ))) - crate::native::Main24::narrow(engine_core::x87::x87_m32(minimum)))
        .wide(),
    ) * crate::native::Main24::narrow(factor))
    .wide();
    let minimum = e
        .mem
        .f32(
            ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr())))
                .byte_add(F_MIN_DISTANCE))
            .addr(),
        )
        .to_bits();
    f32::from_bits(
        crate::native::to_float(
            (crate::native::Main24::narrow(span)
                + crate::native::Main24::narrow(engine_core::x87::x87_m32(minimum)))
            .wide(),
        )
        .to_bits(),
    )
}

// Typed from 009a0be0
pub fn combatstate_query_p_combat_controller(e: &mut Engine, this: Ptr) -> f32 {
    const P_COMBAT_CONTROLLER: u32 = 0x1c4;
    const LIMIT: u32 = 0xf;
    const LIMIT_2: u32 = 6;
    const P_LOCATION_TARGET: u32 = 0xc4;
    const LOCATION_TARGET_BONUS_SETTING: u32 = 0x011c_e7f0;
    const F_MAX_DISTANCE: u32 = 0x1c;
    let controller = e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr());
    let group = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004f_9bf0,
        crate::scene::helpers::word_at_ac(e, crate::word_as(controller))
    );
    if group != 0 {
        let kind = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(group))
        );
        if ((kind != LIMIT) && (kind != LIMIT_2)) && (kind != 0) {
            let target = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr()));
            let bonus = component_setting_value_address(e, LOCATION_TARGET_BONUS_SETTING);
            let maximum = e.mem.f32(target.byte_add(F_MAX_DISTANCE).addr()).to_bits();
            let sum =
                (crate::native::Main24::narrow(f64::from(f32::from_bits(
                    engine_core::x87::x87_quiet_bits(maximum),
                ))) + crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(bonus))))
                .wide();
            return f32::from_bits(crate::native::to_float(sum).to_bits());
        }
    }
    engine_core::x87::x87_quiet(
        e.mem.f32(
            ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr())))
                .byte_add(F_MAX_DISTANCE))
            .addr(),
        ),
    )
}

// Typed from 009a0d70
pub fn combatstate_test_time_stamp_elapsed_2(e: &mut Engine, this: Ptr, key: u32) -> bool {
    const ARGUMENT: u32 = 0x164;
    const FIELD_4: u32 = 4;
    const TEN_DOUBLE: u32 = 0x0102_0758;
    let array = this.addr().wrapping_add(ARGUMENT);
    let mut index = 0u32;
    while index
        < (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, array)
        ))
    {
        let entry = engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_4160,
            crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_query_array_element(
                e,
                crate::word_as(array),
                crate::word_as(index)
            )
        );
        let age = e
            .call(0x0043_5e00, &engine_core::args![entry + FIELD_4])
            .f64();
        let limit = e.mem.f64(TEN_DOUBLE);
        if age > limit {
            engine_core::typed_call!(
                super::FAMILY,
                0x0098_3720,
                super::methods::combatcovermap_update_offset(
                    e,
                    crate::word_as(array),
                    crate::word_as(index),
                    1u32
                )
            );
            index = index.wrapping_sub(1);
        } else {
            if e.mem.u32(entry) == key {
                return true;
            }
        }
        index = index.wrapping_add(1);
    }
    false
}

// Typed from 009a0e10
pub fn combat_state_build_unreachable_cover_locations_array(e: &mut Engine, this: Ptr, out: u32) {
    const ARGUMENT: u32 = 0x164;
    const FIELD_4: u32 = 4;
    const TEN_DOUBLE: u32 = 0x0102_0758;
    let array = this.addr().wrapping_add(ARGUMENT);
    let count = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, array)
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0084_b5c0,
        crate::ai::process_tasks::bs_simple_array_set_reserved_size(
            e,
            crate::word_as(out),
            crate::word_as(count)
        )
    );
    let mut index = 0u32;
    while index
        < (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, array)
        ))
    {
        let entry = engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_4160,
            crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_query_array_element(
                e,
                crate::word_as(array),
                crate::word_as(index)
            )
        );
        let age = e
            .call(0x0043_5e00, &engine_core::args![entry + FIELD_4])
            .f64();
        let limit = e.mem.f64(TEN_DOUBLE);
        if age > limit {
            engine_core::typed_call!(
                super::FAMILY,
                0x0098_3720,
                super::methods::combatcovermap_update_offset(
                    e,
                    crate::word_as(array),
                    crate::word_as(index),
                    1u32
                )
            );
            index = index.wrapping_sub(1);
        } else {
            engine_core::typed_call!(
                super::FAMILY,
                0x007c_b2e0,
                super::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(out),
                    crate::word_as(entry)
                )
            );
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 009a1010
pub fn combatstate_update_f_damage_per_second(e: &mut Engine, this: Ptr) {
    const F_DAMAGE_PER_SECOND: u32 = 0xd4;
    const F_COMBAT_STRENGTH: u32 = 0xd0;
    let attacker = component_attacker(e, this);
    let damage = crate::native::to_float(engine_core::typed_call!(super::FAMILY, 0x008b_e600, super::actor_p6b::weapon_dps(e, crate::word_as(attacker)); registers attacker).f64()).to_bits();
    e.mem.set_f32(
        this.byte_add(F_DAMAGE_PER_SECOND).addr(),
        f32::from_bits(damage),
    );
    let damage = engine_core::x87::x87_quiet_bits(
        e.mem
            .f32(this.byte_add(F_DAMAGE_PER_SECOND).addr())
            .to_bits(),
    );
    let strength =
        crate::native::to_float(engine_core::typed_call!(super::FAMILY, 0x008a_cbe0, super::actor_life_state::combat_strength(e, crate::word_as(attacker), crate::word_as(damage)); registers attacker, damage).f64()).to_bits();
    e.mem.set_f32(
        this.byte_add(F_COMBAT_STRENGTH).addr(),
        f32::from_bits(strength),
    );
}

// Typed from 009a1280
pub fn combat_state_boost_confidence(e: &mut Engine, this: Ptr, reset_flee: u8) {
    const C_CURRENT_CONFIDENCE: u32 = 0xc9;
    const LIMIT: u8 = 4;
    const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
    const P_COMBAT_CONTROLLER: u32 = 0x1c4;
    const P_LOCATION_TARGET: u32 = 0xc4;
    const FRAME_BYTES: u32 = 0x10;
    const STEP: u32 = 0xbc;
    const FIELD_8: u32 = 8;
    const FOUR_THOUSAND_NINETY_SIX_DOUBLE: u32 = 0x0101_7a10;
    const C_FLEE_STATE: u32 = 0xd8;
    const P_COVER_LOCATION: u32 = 0xe4;
    const FIELD_4: u32 = 4;
    const LIMIT_2: u32 = 0xc;
    if e.mem.u8(this.byte_add(C_CURRENT_CONFIDENCE).addr()) >= LIMIT {
        return;
    }
    let confidence = u32::from(e.mem.u8(this.byte_add(C_CURRENT_CONFIDENCE).addr()));
    let value = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_eeb0, crate::forms::ai_form::copied_setting(e, crate::word_as(confidence)); registers confidence).f64();
    let hundred = e.mem.f64(HUNDRED_DOUBLE);
    if value < hundred {
        let raised = e
            .mem
            .u8(this.byte_add(C_CURRENT_CONFIDENCE).addr())
            .wrapping_add(1);
        e.mem
            .set_u8(this.byte_add(C_CURRENT_CONFIDENCE).addr(), raised);
    }
    let controller = e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr());
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_f200,
        super::operations::call_member_offset(e, crate::word_as(controller))
    );
    let mut reset = reset_flee;
    if ((reset != 0) && (e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr()) != 0))
        && (e
            .mem
            .u8((Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr()))).addr())
            == 1)
    {
        let squared = e.with_stack(FRAME_BYTES, |e, world| {
            let controller = e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr());
            let attacker = e.mem.u32(controller.wrapping_add(STEP));
            let location = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5650,
                crate::cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    crate::word_as(attacker),
                    crate::word_as(world)
                )
            )
            .addr();
            let target_location =
                ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr()))).addr())
                    + FIELD_8;
            f64::from(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x00527a40,
                crate::forms::forms_016::bgs_world_location_get_distance_squared(
                    e,
                    crate::word_as(target_location),
                    crate::word_as(location)
                )
            ))
        });
        let limit = e.mem.f64(FOUR_THOUSAND_NINETY_SIX_DOUBLE);
        if squared < limit {
            reset = 0;
        }
    }
    if reset != 0 {
        e.mem.set_u8(this.byte_add(C_FLEE_STATE).addr(), 0);
    }
    let cover = e.mem.u32(this.byte_add(P_COVER_LOCATION).addr());
    if (cover != 0) && (e.mem.u32(cover + FIELD_4) == LIMIT_2) {
        engine_core::typed_call!(crate::ai::FAMILY, 0x009a_03d0, crate::ai::combat_decisions::combat_state_clear_cover_location(e, crate::word_as(this), crate::word_as(0u8)); inline);
    }
}

// Typed from 009a2de0
pub fn pathing_cover_location_invoke_save_data(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_1: u32 = 1;
    const FIELD_2: u32 = 2;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 4;
    const FIELD_8: u32 = 8;
    const ARGUMENT_2: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0;
    const FIELD_68: u32 = 0x68;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_70: u32 = 0x70;
    let me = this.addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_1),
            1u32,
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me),
            1u32,
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_2),
            1u32,
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_4),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_8),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    e.vcall(me + FIELD_14, SLOT, &args![buffer]);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_68),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_6C),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_2c20,
        crate::ai::process_tasks::invoke_buffer_write(
            e,
            crate::word_as(me + FIELD_70),
            crate::word_as(buffer)
        )
    );
}

// Typed from 009a2ea0
pub fn combatstate_invoke_load_data(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_1: u32 = 1;
    const FIELD_2: u32 = 2;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 4;
    const FIELD_8: u32 = 8;
    const ARGUMENT_2: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 4;
    const FIELD_68: u32 = 0x68;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_70: u32 = 0x70;
    let me = this.addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_1),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_2),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_4),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_8),
            crate::word_as(ARGUMENT_2)
        )
    );
    e.vcall(me + FIELD_14, SLOT, &args![buffer]);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_68),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_6C),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_2ca0,
        crate::ai::process_tasks::invoke_buffer_read(
            e,
            crate::word_as(me + FIELD_70),
            crate::word_as(buffer)
        )
    );
}

// Typed from 009a4960
pub fn test_read_float(e: &mut Engine, this: Ptr, value: f32) -> bool {
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let low = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7f50,
        crate::pathing::search::first_float(e, crate::word_as(this.addr() + FIELD_8))
    );
    let value = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        value.to_bits(),
    )));
    if !matches!(
        value.partial_cmp(&low),
        Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
    ) {
        return false;
    }
    let high = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7f50,
        crate::pathing::search::first_float(e, crate::word_as(this.addr() + FIELD_C))
    );
    value <= high
}

// Typed from 009a5eb0
pub fn combat_timer_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const TIMER_TIME_BASE: u32 = 0x011f_1bf0;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 4;
    const FIELD_4: u32 = 4;
    let bits = e.mem.u32(this.addr());
    let mut local = engine_core::x87::x87_quiet_bits(bits);
    if component_is_finite_time(e, bits) {
        let base = e.mem.u32(TIMER_TIME_BASE);
        local = crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(local),
            ))) - crate::native::Main24::narrow(engine_core::x87::x87_m32(base)))
            .wide(),
        )
        .to_bits();
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), local);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(slot),
                crate::word_as(ARGUMENT),
                0u32
            )
        );
    });
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_4),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
}

// Typed from 009a5f20
pub fn combat_timer_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const ARGUMENT: u32 = 4;
    const FIELD_4: u32 = 4;
    const TIMER_TIME_BASE: u32 = 0x011f_1bf0;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_4),
            crate::word_as(ARGUMENT)
        )
    );
    let bits = e.mem.u32(this.addr());
    if component_is_finite_time(e, bits) {
        let base = e.mem.u32(TIMER_TIME_BASE);
        let value = crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(bits),
            ))) + crate::native::Main24::narrow(engine_core::x87::x87_m32(base)))
            .wide(),
        )
        .to_bits();
        e.mem.set_u32(this.addr(), value);
    }
}

// Typed from 009a5f90
pub fn combat_time_stamp_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 4;
    let bits = e.mem.u32(this.addr());
    let mut local = engine_core::x87::x87_quiet_bits(bits);
    if component_is_finite_time(e, bits) {
        let time = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_5dd0, crate::cell_refs::fields::extradataobjects_read_hit_clock(e); registers ).f64();
        local = crate::native::to_float(
            (crate::native::Main24::narrow(engine_core::x87::x87_m32(local))
                - crate::native::Main24::narrow(time))
            .wide(),
        )
        .to_bits();
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), local);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(slot),
                crate::word_as(ARGUMENT),
                0u32
            )
        );
    });
}

// Typed from 009a5ff0
pub fn combat_time_stamp_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const ARGUMENT: u32 = 4;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    );
    let bits = e.mem.u32(this.addr());
    if component_is_finite_time(e, bits) {
        let time = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_5dd0, crate::cell_refs::fields::extradataobjects_read_hit_clock(e); registers ).f64();
        let bits = e.mem.u32(this.addr());
        let value = crate::native::to_float(
            (crate::native::Main24::narrow(time)
                + crate::native::Main24::narrow(engine_core::x87::x87_m32(bits)))
            .wide(),
        )
        .to_bits();
        e.mem.set_u32(this.addr(), value);
    }
}

// Typed from 009a6050
pub fn initialize_globals(e: &mut Engine) {
    const ARGUMENT: u32 = 2;
    const RESULT_FLOAT: u32 = 0x011f_1c00;
    let object = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_1010,
        crate::cell_refs::methods::tes_read_global_exterior_world(e)
    );
    let base = engine_core::typed_call!(
        super::FAMILY,
        0x009a_6080,
        super::methods::query_called_around(e, crate::word_as(object))
    );
    let address = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0056_0d30,
        crate::dispatch::math::lane(e, crate::word_as(base), crate::word_as(ARGUMENT))
    )
    .addr();
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(address));
    let scaled = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_87d0, crate::cell_refs::tes_p2::fn_004587d0(e, crate::word_as(value)); registers value).f64();
    e.mem
        .set_u32(RESULT_FLOAT, crate::native::to_float(-scaled).to_bits());
}

// Typed from 009ab280
pub fn continuous_beam_projectile_initialize(e: &mut Engine, this: Ptr) {
    const MASK: u32 = 0x10;
    const MASK_2: u32 = 2;
    const MASK_3: u32 = 8;
    const MASK_4: u32 = 0x20;
    const MASK_5: u32 = 0x100;
    const MASK_6: u32 = 0x80;
    const MASK_7: u32 = 0x2000;
    const FIELD_154: u32 = 0x154;
    const FIELD_150: u32 = 0x150;
    const STEP: u32 = 0x1a0;
    const NO_SHOOTER_MESSAGE: u32 = 0x0108_ed94;
    let base = this.addr();
    for (mask, on) in [
        (MASK, 0),
        (1, 1),
        (MASK_2, 0),
        (MASK_3, 1),
        (MASK_4, 0),
        (MASK_5, 1),
        (MASK_6, 1),
        (MASK_7, 1),
    ] {
        engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_e0a0, crate::scripts::methods::tesscriptfunctions_clear_offset_2(e, crate::word_as(this), crate::word_as(mask), crate::word_as(on)); words this, mask, on);
    }
    e.mem.set_u32(base + FIELD_154, 0);
    engine_core::typed_call!(
        super::FAMILY,
        0x009b_da10,
        super::projectile::fn_009bda10(e, crate::word_as(this))
    );
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_150)
    )) != 0
    {
        let value = crate::native::to_float(engine_core::typed_call!(super::FAMILY, 0x0097_9260, super::fields::read_f32_at_d4(e, crate::word_as(this)); registers this).f64()).to_bits();
        let object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_150)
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
    let shooter = engine_core::typed_call!(
        crate::setup::FAMILY,
        0x0087_4480,
        crate::setup::pass::word_fc(e, crate::word_as(this))
    );
    if shooter != 0 {
        let previous = e.mem.u32(shooter.wrapping_add(STEP));
        if previous != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x009b_c8f0,
                super::projectile::fn_009bc8f0(e, crate::word_as(previous))
            );
        }
        e.mem.set_u32(shooter.wrapping_add(STEP), base);
    } else {
        e.call(0x005b_5e40, &args![NO_SHOOTER_MESSAGE]);
        engine_core::typed_call!(
            super::FAMILY,
            0x009b_c8f0,
            super::projectile::fn_009bc8f0(e, crate::word_as(this))
        );
    }
}

// Typed from 009ac550
pub fn explosion_get_image_space_radius_bs_units(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_8C: u32 = 0x8c;
    const RECORD: u32 = 0x011d_1218;
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_7950,
        crate::forms::bgs_explosion::get_data(e, crate::word_as(this), 1u32)
    ))
    .bool()
    {
        return e.mem.f32(this.addr() + FIELD_8C);
    }
    let setting = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(RECORD))
    ))
    .ptr::<()>();
    crate::native::to_float(
        (f64::from(e.mem.f32(this.addr() + FIELD_8C))) * (f64::from(e.mem.f32(setting.addr()))),
    )
}

// Typed from 009ad5a0
pub fn explosion_get_radiation_radius_bs_units(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_A0: u32 = 0xa0;
    const RECORD: u32 = 0x011d_1218;
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_7950,
        crate::forms::bgs_explosion::get_data(e, crate::word_as(this), 1u32)
    ))
    .bool()
    {
        return e.mem.f32(this.addr() + FIELD_A0);
    }
    let setting = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(RECORD))
    ))
    .ptr::<()>();
    crate::native::to_float(
        (f64::from(e.mem.f32(this.addr() + FIELD_A0))) * (f64::from(e.mem.f32(setting.addr()))),
    )
}

// Typed from 009ae0f0
pub fn explosion_update_offset(e: &mut Engine, this: Ptr) {
    const FIELD_8: u32 = 8;
    const ADDRESS: u32 = 0x0103_0020;
    const FIELD_C: u32 = 0xc;
    const ADDRESS_2: u32 = 0x0101_e580;
    const FIELD_10: u32 = 0x10;
    const ADDRESS_3: u32 = 0x0101_e6ec;
    const FIELD_14: u32 = 0x14;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_7bb0,
        crate::cell_refs::tesland::fn_00537bb0(e, crate::word_as(this))
    );
    for (offset, address) in [
        (FIELD_8, ADDRESS),
        (FIELD_C, ADDRESS_2),
        (FIELD_10, ADDRESS_3),
        (FIELD_14, ADDRESS_2),
    ] {
        let value = e.mem.f32(address);
        e.mem.set_f32(this.addr() + offset, value);
    }
}

// Typed from 009ae580
pub fn explosion_update_record(e: &mut Engine, this: Ptr, _unused_1: f32) {
    const RECORD: u32 = 0x011f_6394;
    const SLOT: u32 = 0x2f8;
    const FIELD_88: u32 = 0x88;
    let delta = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(RECORD))
    ))
    .f32();
    e.vcall(this.addr(), SLOT, &args![delta]);
    let old = e.mem.f32(this.addr() + FIELD_88);
    e.mem.set_f32(
        this.addr() + FIELD_88,
        crate::native::to_float(f64::from(old) + f64::from(delta)),
    );
}

// Typed from 009b4dc0
pub fn hit_data_clear_data(e: &mut Engine, this: Ptr) {
    const P_TARGET: u32 = 4;
    const P_SOURCE_REF: u32 = 8;
    const E_ATTACK_SKILL: u32 = 0xc;
    const VALUE: u32 = 0x4d;
    const E_DAMAGE_LIMB: u32 = 0x10;
    const LIMIT: u32 = 0x14;
    const LIMIT_2: u32 = 0x2c;
    const STRIDE: u32 = 4;
    const HIT_LOCATION: u32 = 0x38;
    const HIT_DIRECTION: u32 = 0x44;
    const COUNT: u32 = 3;
    const RECORD: u32 = 0x011f_426c;
    const VALUE_2: u32 = 4;
    const P_WEAPON: u32 = 0x30;
    const F_WEAPON_HEALTH: u32 = 0x34;
    const P_CRITICAL_EFFECT: u32 = 0x50;
    const P_VATS_COMMAND: u32 = 0x54;
    const UI_FLAGS: u32 = 0x58;
    const I_REF_COUNT: u32 = 0x60;
    const F_BONUS_MULT: u32 = 0x5c;
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.byte_add(P_TARGET).addr(), 0);
    e.mem.set_u32(this.byte_add(P_SOURCE_REF).addr(), 0);
    e.mem.set_u32(this.byte_add(E_ATTACK_SKILL).addr(), VALUE);
    e.mem.set_u32(this.byte_add(E_DAMAGE_LIMB).addr(), u32::MAX);
    for offset in (LIMIT..=LIMIT_2).step_by(STRIDE as usize) {
        e.mem.set_u32(this.addr().wrapping_add(offset), 0);
    }
    for point in [HIT_LOCATION, HIT_DIRECTION] {
        for word in 0..COUNT {
            let value = e.mem.u32(RECORD + VALUE_2 * word);
            {
                let offset = point + VALUE_2 * word;
                e.mem.set_u32(this.addr().wrapping_add(offset), value)
            };
        }
    }
    e.mem.set_u32(this.byte_add(P_WEAPON).addr(), 0);
    e.mem.set_u32(this.byte_add(F_WEAPON_HEALTH).addr(), 0);
    e.mem.set_u32(this.byte_add(P_CRITICAL_EFFECT).addr(), 0);
    e.mem.set_u32(this.byte_add(P_VATS_COMMAND).addr(), 0);
    e.mem.set_u32(this.byte_add(UI_FLAGS).addr(), 0);
    e.mem.set_u32(this.byte_add(I_REF_COUNT).addr(), 0);
    e.mem.set_u32(this.byte_add(F_BONUS_MULT).addr(), 0);
}

// Typed from 009b4ec0
pub fn hit_data_copy(e: &mut Engine, this: Ptr, other: Ptr) {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const LIMIT: u32 = 0x14;
    const LIMIT_2: u32 = 0x2c;
    const STRIDE: u32 = 4;
    const HIT_LOCATION: u32 = 0x38;
    const FIELD_18: u32 = 0x18;
    const ARGUMENT: u32 = 0x30;
    const ARGUMENT_2: u32 = 0x34;
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const FIELD_58: u32 = 0x58;
    const ARGUMENT_3: u32 = 0x5c;
    for offset in [FIELD_0, FIELD_4, FIELD_8, FIELD_C, FIELD_10] {
        let value = e.mem.u32(other.addr().wrapping_add(offset));
        e.mem.set_u32(this.addr().wrapping_add(offset), value);
    }
    for offset in (LIMIT..=LIMIT_2).step_by(STRIDE as usize) {
        let value = engine_core::x87::x87_quiet_bits(e.mem.u32(other.addr().wrapping_add(offset)));
        e.mem.set_u32(this.addr().wrapping_add(offset), value);
    }
    for offset in (HIT_LOCATION..HIT_LOCATION + FIELD_18).step_by(STRIDE as usize) {
        let value = e.mem.u32(other.addr().wrapping_add(offset));
        e.mem.set_u32(this.addr().wrapping_add(offset), value);
    }
    let weapon = e.mem.u32(other.addr().wrapping_add(ARGUMENT));
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT), weapon);
    let health = engine_core::x87::x87_quiet_bits(e.mem.u32(other.addr().wrapping_add(ARGUMENT_2)));
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_2), health);
    for offset in [FIELD_50, FIELD_54, FIELD_58] {
        let value = e.mem.u32(other.addr().wrapping_add(offset));
        e.mem.set_u32(this.addr().wrapping_add(offset), value);
    }
    let bonus = engine_core::x87::x87_quiet_bits(e.mem.u32(other.addr().wrapping_add(ARGUMENT_3)));
    e.mem.set_u32(this.addr().wrapping_add(ARGUMENT_3), bonus);
}

// Typed from 009b5770
pub fn hit_data_initialize_explosion_data(
    e: &mut Engine,
    hit: Ptr,
    aggressor: u32,
    target: u32,
    explosion: u32,
    damage: f32,
) {
    const P_TARGET: u32 = 4;
    const ARGUMENT: u32 = 0x2000;
    const SLOT: u32 = 0x220;
    const P_WEAPON: u32 = 0x30;
    const F_WEAPON_HEALTH: u32 = 0x34;
    const SLOT_2: u32 = 0x100;
    const SLOT_3: u32 = 0x148;
    const P_SOURCE_REF: u32 = 8;
    const F_HEALTH_DAMAGE: u32 = 0x14;
    const F_TOTAL_DAMAGE: u32 = 0x18;
    if hit.is_null() {
        return;
    }
    e.mem.set_u32(hit.addr(), aggressor);
    e.mem.set_u32(hit.byte_add(P_TARGET).addr(), target);
    super::combat_groups::component_set_flag(e, hit, ARGUMENT, 1);
    if (explosion != 0) && e.vcall(explosion, SLOT, &args![]).bool() {
        let weapon = engine_core::typed_call!(
            super::FAMILY,
            0x009b_0900,
            super::fields::explosion_read_u32_at_e0(e, crate::word_as(explosion))
        )
        .addr();
        e.mem.set_u32(hit.byte_add(P_WEAPON).addr(), weapon);
        e.mem
            .set_u32(hit.byte_add(F_WEAPON_HEALTH).addr(), 1.0f32.to_bits());
        if engine_core::typed_call!(
            super::FAMILY,
            0x009a_cce0,
            super::fields::explosion_read_u32_at_c8(e, crate::word_as(explosion))
        )
        .addr()
            != 0
        {
            let owner = engine_core::typed_call!(
                super::FAMILY,
                0x009a_cce0,
                super::fields::explosion_read_u32_at_c8(e, crate::word_as(explosion))
            )
            .addr();
            if e.vcall(owner, SLOT_2, &args![]).bool() {
                let actor = engine_core::typed_call!(
                    super::FAMILY,
                    0x009a_cce0,
                    super::fields::explosion_read_u32_at_c8(e, crate::word_as(explosion))
                )
                .addr();
                if engine_core::typed_call!(
                    super::FAMILY,
                    0x008a_1710,
                    super::actor_update::current_weapon(e, crate::word_as(actor))
                ) == e.mem.u32(hit.byte_add(P_WEAPON).addr())
                {
                    let item = if (engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x008d_8520,
                        engine_core::typed::leaf::word_at_68(e, actor)
                    )) != 0
                    {
                        let process = engine_core::typed_call!(
                            engine_core::typed::leaf::FAMILY,
                            0x008d_8520,
                            engine_core::typed::leaf::word_at_68(e, actor)
                        );
                        e.vcall(process, SLOT_3, &args![]).u32()
                    } else {
                        0u32
                    };
                    let health = if item != 0 {
                        crate::native::to_float(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_cdb0, crate::forms::component_queries::item_change_get_item_health(e, crate::word_as(item), crate::word_as(1u32)); words item, 1u32)).f64())
                            .to_bits()
                    } else {
                        1.0f32.to_bits()
                    };
                    e.mem.set_u32(
                        hit.byte_add(F_WEAPON_HEALTH).addr(),
                        engine_core::x87::x87_quiet_bits(health),
                    );
                }
            }
        }
    }
    e.mem.set_u32(hit.byte_add(P_SOURCE_REF).addr(), explosion);
    e.mem.set_u32(
        hit.byte_add(F_HEALTH_DAMAGE).addr(),
        engine_core::x87::x87_quiet_bits(damage.to_bits()),
    );
    let health_damage = e.mem.u32(hit.byte_add(F_HEALTH_DAMAGE).addr());
    e.mem.set_u32(
        hit.byte_add(F_TOTAL_DAMAGE).addr(),
        engine_core::x87::x87_quiet_bits(health_damage),
    );
    component_reduce_damage(e, hit, 1);
    e.inline_helper().call(0x009b_7060, &args![hit]);
    e.inline_helper().call(0x009b_73d0, &args![hit]);
}

// Typed from 009b7840
pub fn hitdata_set_f_bonus_mult(e: &mut Engine, this: Ptr, value: f32) {
    const F_BONUS_MULT: u32 = 0x5c;
    let bonus = e.mem.u32(this.byte_add(F_BONUS_MULT).addr());
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(bonus)))
        < f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            value.to_bits(),
        )))
    {
        e.mem.set_u32(
            this.byte_add(F_BONUS_MULT).addr(),
            engine_core::x87::x87_quiet_bits(value.to_bits()),
        );
    }
}

// Typed from 009cb890
pub fn combat_procedure_attack_grenade_display_debug_text(
    e: &mut Engine,
    this: Ptr,
    printer: Ptr,
    first: u32,
    second: u32,
) {
    const STEP: u32 = 0x10;
    const SLOT: u32 = 0x14;
    const IDLE_TEXT: u32 = 0x0101_c42c;
    const ATTACKING_TEXT: u32 = 0x0109_0a98;
    const STEP_2: u32 = 0x24;
    const STEP_3: u32 = 0x28;
    const STEP_4: u32 = 0x2c;
    const POINT_FORMAT: u32 = 0x0109_0a74;
    const STEP_5: u32 = 0x30;
    const HIGH_ARC_TEXT: u32 = 0x0109_0a68;
    const STEP_6: u32 = 0x34;
    const BLOCKED_TIMER_FORMAT: u32 = 0x0109_0a38;
    let me = this.addr();
    let p = printer.addr();
    match e.mem.u32(me.wrapping_add(STEP)) {
        0 => {
            e.vcall(p, SLOT, &args![first, second, IDLE_TEXT]);
        }
        1 => {
            e.vcall(p, SLOT, &args![first, second, ATTACKING_TEXT]);
        }
        _ => {}
    };
    let x = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(me.wrapping_add(STEP_2)),
    )));
    let y = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(me.wrapping_add(STEP_3)),
    )));
    let z = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(me.wrapping_add(STEP_4)),
    )));
    e.vcall(p, SLOT, &args![first, second, POINT_FORMAT, x, y, z]);
    if e.mem.u8(me.wrapping_add(STEP_5)) != 0 {
        e.vcall(p, SLOT, &args![first, second, HIGH_ARC_TEXT]);
    }
    let timer = me.wrapping_add(STEP_6);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_fa50,
        crate::ai::process_actions::combatcontroller_get_step(e, crate::word_as(timer))
    ) {
        let total = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_9130,
            crate::pathing::search::second_float(e, crate::word_as(timer))
        );
        let elapsed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5e00,
            crate::cell_refs::reference_updates::extradataobjects_query(e, crate::word_as(timer))
        ))
        .f64();
        e.vcall(
            p,
            SLOT,
            &args![first, second, BLOCKED_TIMER_FORMAT, elapsed, total],
        );
    }
}

// Typed from 009cb9c0
pub fn combat_procedure_attack_grenade_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FIELD_10: u32 = 0x10;
    const SIZE: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const SIZE_2: u32 = 0xc;
    const FIELD_24: u32 = 0x24;
    const FIELD_30: u32 = 0x30;
    const STEP: u32 = 0x34;
    let me = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_6ed0,
        crate::dispatch::forward::combat_procedure_save_game(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    for (offset, size) in [
        (FIELD_10, SIZE),
        (FIELD_14, 1),
        (FIELD_18, SIZE_2),
        (FIELD_24, SIZE_2),
        (FIELD_30, 1),
    ] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(me.wrapping_add(offset)),
                crate::word_as(size),
                0u32
            )
        );
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_5eb0,
        combat_timer_save_game(
            e,
            crate::word_as(me.wrapping_add(STEP)),
            crate::word_as(buffer)
        )
    );
}

// Typed from 009cba50
pub fn combat_procedure_attack_grenade_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FIELD_10: u32 = 0x10;
    const SIZE: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const SIZE_2: u32 = 0xc;
    const FIELD_24: u32 = 0x24;
    const FIELD_30: u32 = 0x30;
    const STEP: u32 = 0x34;
    let me = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_6ef0,
        crate::dispatch::forward::combat_procedure_load_game(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    for (offset, size) in [
        (FIELD_10, SIZE),
        (FIELD_14, 1),
        (FIELD_18, SIZE_2),
        (FIELD_24, SIZE_2),
        (FIELD_30, 1),
    ] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(me.wrapping_add(offset)),
                crate::word_as(size)
            )
        );
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_5f20,
        combat_timer_load_game(
            e,
            crate::word_as(me.wrapping_add(STEP)),
            crate::word_as(buffer)
        )
    );
}

// Typed from 009cbf10
pub fn display_debug_text(e: &mut Engine, this: Ptr, text: u32, first: u32, second: u32) {
    const E_STATE: u32 = 0x10;
    const SLOT: u32 = 0x14;
    const TEXT_INITIALIZING: u32 = 0x0109_0b68;
    const TEXT_ATTACKING: u32 = 0x0109_0a98;
    const P_WEAPON: u32 = 0x1c;
    const TEXT_UNARMED: u32 = 0x0106_76a0;
    const FIELD_30: u32 = 0x30;
    const FIELD_14: u32 = 0x14;
    const TEXT_WEAPON_DPS: u32 = 0x0109_0b50;
    match e.mem.u32(this.byte_add(E_STATE).addr()) {
        0 => {
            e.vcall(text, SLOT, &args![first, second, TEXT_INITIALIZING]);
        }
        1 => {
            e.vcall(text, SLOT, &args![first, second, TEXT_ATTACKING]);
            let weapon = Ptr::<()>::new(e.mem.u32(this.byte_add(P_WEAPON).addr()));
            let name = if weapon.is_null() {
                TEXT_UNARMED
            } else {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(
                        e,
                        crate::word_as(weapon.addr() + FIELD_30)
                    )
                )
            };
            let dps = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
                e.mem.u32(this.addr() + FIELD_14),
            )));
            e.vcall(
                text,
                SLOT,
                &args![first, second, TEXT_WEAPON_DPS, name, dps],
            );
        }
        _ => {}
    };
}

// Typed from 009cde10
pub fn combatprocedureattackmelee_invoke_word_at_10(e: &mut Engine, this: Ptr) {
    const MANEUVER_TIMER: u32 = 0x28;
    const HALF_DOUBLE: u32 = 0x0101_1588;
    const B_RANGED_ALLY_WANTS_TO_SHOOT: u32 = 0x50;
    const LIMIT: u32 = 2;
    const ARGUMENT: u32 = 3;
    let t = this.addr();
    if engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(t))
    ) != 1
    {
        return;
    }
    let target = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6e00,
        super::operations::combat_procedure_get_target(e, crate::word_as(t))
    );
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_7f80,
        crate::ai::process_actions::highprocess_test_clock(e, crate::word_as(t + MANEUVER_TIMER))
    ) {
        engine_core::typed_call!(
            super::FAMILY,
            0x009c_d410,
            super::operations::combatprocedureattackmelee_invoke(e, crate::word_as(this))
        );
        return;
    }
    let elapsed = e
        .call(0x0043_5e00, &engine_core::args![t + MANEUVER_TIMER])
        .f64();
    if elapsed > e.mem.f64(HALF_DOUBLE) {
        let facing = engine_core::typed_call!(
            super::FAMILY,
            0x009c_fd20,
            get_facing_target_distance(e, crate::word_as(this)); inline);
        let reach = engine_core::typed_call!(
            super::FAMILY,
            0x009c_e560,
            get_current_attack_reach(e, crate::word_as(this)); inline);
        if engine_core::typed_call!(
            super::FAMILY,
            0x009c_f030,
            outside_attack_range(
                e,
                crate::word_as(this),
                crate::word_as(facing),
                crate::word_as(reach),
                0u32
            ); inline)
        {
            engine_core::typed_call!(
                super::FAMILY,
                0x009c_d410,
                super::operations::combatprocedureattackmelee_invoke(e, crate::word_as(this))
            );
            return;
        }
    }
    let react = ((target != 0)
        && engine_core::typed_call!(
            super::FAMILY,
            0x0089_4900,
            super::actor_steps::is_attacking(e, crate::word_as(target))
        ))
        || (e.mem.u8(this.byte_add(B_RANGED_ALLY_WANTS_TO_SHOOT).addr()) != 0);
    if react {
        if engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(t))
        ) == LIMIT
        {
            engine_core::typed_call!(
                super::FAMILY,
                0x009c_f6d0,
                super::lifecycle::combatprocedureattackmelee_initialize_e_combat_state(
                    e,
                    crate::word_as(this),
                    crate::word_as(ARGUMENT)
                )
            );
            engine_core::typed_call!(
                super::FAMILY,
                0x009c_f570,
                combatprocedureattackmelee_invoke_get_target(e, crate::word_as(this)); inline);
        }
        engine_core::typed_call!(super::FAMILY,0x009c_d5e0,super::melee::choose_maneuver(e,this); inline);
    }
}

// Typed from 009ce560
pub fn get_current_attack_reach(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_58: u32 = 0x58;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    let t = this.addr();
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        super::operations::combat_procedure_get_attacker(e, crate::word_as(t))
    );
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(t + FIELD_58),
    ))) < e.mem.f64(ZERO_DOUBLE)
    {
        let controller = super::combat_behavior::component_controller_of(e, this);
        let weapon = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_31c0,
            crate::interface::interface_cpp::fn_007031c0(e, crate::word_as(controller))
        );
        let reach = engine_core::typed_call!(super::FAMILY, 0x009a_69c0, super::combat_utilities::facing::get_weapon_reach(e, crate::word_as(attacker), crate::word_as(weapon)); registers attacker, weapon).f64();
        e.mem
            .set_u32(t + FIELD_58, crate::native::to_float(reach).to_bits());
    }
    f32::from_bits(engine_core::x87::x87_quiet_bits(e.mem.u32(t + FIELD_58)))
}

// Typed from 009cefd0
pub fn combatprocedureattackmelee_test_get_attacker(
    e: &mut Engine,
    this: Ptr,
    distance: f32,
    reach: f32,
    _unused_3: u32,
) -> bool {
    const LIMIT: i8 = 0x64;
    let _attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        super::operations::combat_procedure_get_attacker(e, crate::word_as(this))
    );
    let style = component_style_of(e, this);
    let _skilled = i8::from_ne_bytes(
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_24b0,
            crate::cell_refs::fields::tesobjectcell_read_u8_at_8c(e, crate::word_as(style))
        )
        .to_ne_bytes(),
    ) >= LIMIT;
    let limit = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(reach.to_bits()),
    ))) + crate::native::Main24::narrow(engine_core::x87::x87_m32(0.0f32.to_bits())))
    .wide();
    f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        distance.to_bits(),
    ))) <= limit
}

// Typed from 009cf030
pub fn outside_attack_range(
    e: &mut Engine,
    this: Ptr,
    distance: f32,
    reach: f32,
    _unused_3: u32,
) -> bool {
    const LIMIT: i8 = 0x64;
    let _attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        super::operations::combat_procedure_get_attacker(e, crate::word_as(this))
    );
    let style = component_style_of(e, this);
    let _skilled = i8::from_ne_bytes(
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_24b0,
            crate::cell_refs::fields::tesobjectcell_read_u8_at_8c(e, crate::word_as(style))
        )
        .to_ne_bytes(),
    ) >= LIMIT;
    let limit = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(reach.to_bits()),
    ))) + crate::native::Main24::narrow(engine_core::x87::x87_m32(0.0f32.to_bits())))
    .wide();
    f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        distance.to_bits(),
    ))) >= limit
}

// Typed from 009cf570
pub fn combatprocedureattackmelee_invoke_get_target(e: &mut Engine, this: Ptr) {
    const CASE: u32 = 2;
    const CASE_2: u32 = 3;
    const SLOT: u32 = 0x610;
    const SLOT_2: u32 = 0x22c;
    let t = this.addr();
    let target = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6e00,
        super::operations::combat_procedure_get_target(e, crate::word_as(t))
    );
    match engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(t))
    ) {
        0 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x009c_ced0,
                super::operations::handle_attack(e, crate::word_as(this))
            );
        }
        1 => {
            engine_core::typed_call!(super::FAMILY, 0x009c_cfb0, super::melee::update_block(e, this); inline);
        }
        CASE => {
            engine_core::typed_call!(
                super::FAMILY,
                0x009c_d3d0,
                super::operations::combatprocedureattackmelee_invoke_word_at_14(
                    e,
                    crate::word_as(this)
                )
            );
        }
        CASE_2 => {
            let item = if (target != 0)
                && ((engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x008d_8520,
                    engine_core::typed::leaf::word_at_68(e, target)
                )) != 0)
            {
                let object = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x008d_8520,
                    engine_core::typed::leaf::word_at_68(e, target)
                );
                e.vcall(object, SLOT, &args![]).u32()
            } else {
                0u32
            };
            let controller = super::combat_behavior::component_controller_of(e, this);
            if engine_core::typed_call!(
                super::FAMILY,
                0x0098_18b0,
                super::methods::combatcontroller_test_p_combat_state(e, crate::word_as(controller))
            ) || (item != 0)
            {
                return;
            }
            if (target != 0) && e.vcall(target, SLOT_2, &args![0u32]).bool() {
                return;
            }
            engine_core::typed_call!(super::FAMILY,0x009c_c510,super::melee::decide_combat(e,this); inline);
        }
        _ => {}
    };
}

// Typed from 009cfd20
pub fn get_facing_target_distance(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_5C: u32 = 0x5c;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    let t = this.addr();
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(t + FIELD_5C),
    ))) < e.mem.f64(ZERO_DOUBLE)
    {
        let target = engine_core::typed_call!(
            super::FAMILY,
            0x0099_6e00,
            super::operations::combat_procedure_get_target(e, crate::word_as(t))
        );
        let attacker = engine_core::typed_call!(
            super::FAMILY,
            0x0099_6de0,
            super::operations::combat_procedure_get_attacker(e, crate::word_as(t))
        );
        let distance = engine_core::typed_call!(super::FAMILY, 0x009a_64d0, super::combat_utilities::facing::get_distance_between_facing_actors(e, crate::word_as(attacker), crate::word_as(target), false); registers attacker, target, 0u32).f64();
        e.mem
            .set_u32(t + FIELD_5C, crate::native::to_float(distance).to_bits());
    }
    f32::from_bits(engine_core::x87::x87_quiet_bits(e.mem.u32(t + FIELD_5C)))
}

// Typed from 009cfd70
pub fn is_target_moving_away(e: &mut Engine, this: Ptr) -> bool {
    const FRAME_BYTES: u32 = 0x30;
    const FIELD_C: u32 = 0xc;
    const COUNT: u32 = 3;
    const DEFAULT_POINT: u32 = 0x011f_426c;
    const STEP: u32 = 4;
    const SLOT: u32 = 0x2ac;
    const FIELD_8: u32 = 8;
    const SLOT_2: u32 = 0x1f4;
    let t = this.addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let unused_point = frame.addr();
        let velocity = unused_point + FIELD_C;
        let heading = velocity + FIELD_C;
        let difference = heading + FIELD_C;
        for i in 0..COUNT {
            let word = e.mem.u32(DEFAULT_POINT + i * STEP);
            e.mem.set_u32(unused_point + i * STEP, word);
        }
        for i in 0..COUNT {
            let word = e.mem.u32(DEFAULT_POINT + i * STEP);
            e.mem.set_u32(velocity + i * STEP, word);
        }
        let target = engine_core::typed_call!(super::FAMILY, 0x0099_6e00, super::operations::combat_procedure_get_target(e, crate::word_as(t)));
        if target == 0 {
            return false;
        }
        let target = engine_core::typed_call!(super::FAMILY, 0x0099_6e00, super::operations::combat_procedure_get_target(e, crate::word_as(t)));
        if !engine_core::typed_call!(crate::game_update::FAMILY, 0x0049_38e0, crate::game_update::readers::is_moving(e, crate::word_as(target))) {
            return false;
        }
        let target = engine_core::typed_call!(super::FAMILY, 0x0099_6e00, super::operations::combat_procedure_get_target(e, crate::word_as(t)));
        e.vcall(target, SLOT, &args![velocity]);
        e.mem.set_u32(velocity + FIELD_8, 0.0f32.to_bits());
        let target = engine_core::typed_call!(super::FAMILY, 0x0099_6e00, super::operations::combat_procedure_get_target(e, crate::word_as(t)));
        let position = e.vcall(target, SLOT_2, &args![]).u32();
        engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9e90, crate::pathing::point::add(e, crate::word_as(position), crate::word_as(heading), crate::word_as(velocity)));
        let facing = engine_core::typed_call!(super::FAMILY, 0x009c_fd20, get_facing_target_distance(e, crate::word_as(this)); inline).to_bits();
        let attacker = engine_core::typed_call!(super::FAMILY, 0x0099_6de0, super::operations::combat_procedure_get_attacker(e, crate::word_as(t)));
        let position = e.vcall(attacker, SLOT_2, &args![]).u32();
        engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(position), crate::word_as(difference), crate::word_as(heading)));
        let squared =
            crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(difference)); registers difference).f64()).to_bits();
        let limit = (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(facing),
        ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(facing)))
        .wide();
        f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(squared))) >= limit
    })
}

// Typed from 009cfe90
pub fn get_moving_target_velocity(e: &mut Engine, this: Ptr) -> f64 {
    const FRAME_BYTES: u32 = 0xc;
    const COUNT: u32 = 3;
    const DEFAULT_POINT: u32 = 0x011f_426c;
    const STEP: u32 = 4;
    const SLOT: u32 = 0x2ac;
    let t = this.addr();
    let target = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6e00,
        super::operations::combat_procedure_get_target(e, crate::word_as(t))
    );
    if target == 0 {
        return 0.0f64;
    }
    let target = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6e00,
        super::operations::combat_procedure_get_target(e, crate::word_as(t))
    );
    if !engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0049_38e0,
        crate::game_update::readers::is_moving(e, crate::word_as(target))
    ) {
        return 0.0f64;
    }
    e.with_stack(FRAME_BYTES, |e, velocity| {
        for i in 0..COUNT {
            let word = e.mem.u32(DEFAULT_POINT + i * STEP);
            e.mem.set_u32(velocity.addr() + i * STEP, word);
        }
        let target = engine_core::typed_call!(super::FAMILY, 0x0099_6e00, super::operations::combat_procedure_get_target(e, crate::word_as(t)));
        e.vcall(target, SLOT, &args![velocity]);
        engine_core::typed_call!(crate::pathing::FAMILY, 0x0058_9850, crate::pathing::point::length_2d(e, crate::word_as(velocity)); registers velocity).f64()
    })
}

// Typed from 009d0690
pub fn save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 4;
    const MELEE_TIMER: u32 = 0x20;
    const MANEUVER_TIMER: u32 = 0x28;
    const DODGE_TIMER: u32 = 0x30;
    const ADVANCE_TIMER: u32 = 0x38;
    const CLOSE_TIMER: u32 = 0x40;
    const TARGET_UNREACHABLE_TIMER: u32 = 0x48;
    const ATTACK_PICK_FAILED_TIMESTAMP: u32 = 0x60;
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    let t = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_6ed0,
        crate::dispatch::forward::combat_procedure_save_game(
            e,
            crate::word_as(t),
            crate::word_as(buffer)
        )
    );
    for offset in [FIELD_10, FIELD_14, FIELD_18, FIELD_1C] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(t + offset),
                crate::word_as(ARGUMENT),
                0u32
            )
        );
    }
    for timer in [
        MELEE_TIMER,
        MANEUVER_TIMER,
        DODGE_TIMER,
        ADVANCE_TIMER,
        CLOSE_TIMER,
        TARGET_UNREACHABLE_TIMER,
    ] {
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_5eb0,
            combat_timer_save_game(e, crate::word_as(t + timer), crate::word_as(buffer))
        );
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_5f90,
        combat_time_stamp_save_game(
            e,
            crate::word_as(t + ATTACK_PICK_FAILED_TIMESTAMP),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(t + FIELD_50),
            1u32,
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(t + FIELD_54),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
}

// Typed from 009d0790
pub fn load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 4;
    const MELEE_TIMER: u32 = 0x20;
    const MANEUVER_TIMER: u32 = 0x28;
    const DODGE_TIMER: u32 = 0x30;
    const ADVANCE_TIMER: u32 = 0x38;
    const CLOSE_TIMER: u32 = 0x40;
    const TARGET_UNREACHABLE_TIMER: u32 = 0x48;
    const SLOT: u32 = 0;
    const LIMIT: u8 = 0x12;
    const ATTACK_PICK_FAILED_TIMESTAMP: u32 = 0x60;
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    let t = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_6ef0,
        crate::dispatch::forward::combat_procedure_load_game(
            e,
            crate::word_as(t),
            crate::word_as(buffer)
        )
    );
    for offset in [FIELD_10, FIELD_14, FIELD_18, FIELD_1C] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(t + offset),
                crate::word_as(ARGUMENT)
            )
        );
    }
    for timer in [
        MELEE_TIMER,
        MANEUVER_TIMER,
        DODGE_TIMER,
        ADVANCE_TIMER,
        CLOSE_TIMER,
        TARGET_UNREACHABLE_TIMER,
    ] {
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_5f20,
            combat_timer_load_game(e, crate::word_as(t + timer), crate::word_as(buffer))
        );
    }
    if e.vcall(buffer, SLOT, &args![]).u8() >= LIMIT {
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_5ff0,
            combat_time_stamp_load_game(
                e,
                crate::word_as(t + ATTACK_PICK_FAILED_TIMESTAMP),
                crate::word_as(buffer)
            )
        );
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(t + FIELD_50),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(t + FIELD_54),
            crate::word_as(ARGUMENT)
        )
    );
}

// Typed from 009d1b90
pub fn combatprocedureattackranged_update_timestamp_set(e: &mut Engine, this: u32) {
    const LARGEST_FLOAT: u32 = 0x0109_0e90;
    const FRAME_BYTES: u32 = 4;
    const FIELD_A4: u32 = 0xa4;
    let never = crate::native::to_float(-f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(LARGEST_FLOAT)),
    )))
    .to_bits();
    e.with_stack(FRAME_BYTES, |e, stamp| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(stamp),
                crate::word_as(never)
            )
        );
        let value = e.mem.u32(stamp.addr());
        e.mem.set_u32(this + FIELD_A4, value);
    });
}

// Typed from 009d1de0
pub fn aim_at_target(e: &mut Engine, this: Ptr) -> bool {
    const TARGETED_POINT: u32 = 0x14;
    const DEFAULT_POINT: u32 = 0x011f_426c;
    const FIFTEEN_FLOAT: u32 = 0x0101_e580;
    const RADIANS_PER_DEGREE_DOUBLE: u32 = 0x0102_3128;
    let t = this.addr();
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_90c0,
        crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
            e,
            crate::word_as(t + TARGETED_POINT),
            crate::word_as(DEFAULT_POINT)
        )
    ) {
        return false;
    }
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        super::operations::combat_procedure_get_attacker(e, crate::word_as(t))
    );
    let controller = super::combat_behavior::component_controller_of(e, this);
    let weapon = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_31c0,
        crate::interface::interface_cpp::fn_007031c0(e, crate::word_as(controller))
    );
    let fifteen = engine_core::x87::x87_quiet_bits(e.mem.u32(FIFTEEN_FLOAT));
    let arc = engine_core::typed_call!(
        super::FAMILY,
        0x009d_1b10,
        super::methods::combatprocedureattackranged_get_step(e, crate::word_as(weapon))
    )
    .to_bits();
    let degrees = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(arc), crate::word_as(fifteen)); registers arc, fifteen).f64();
    let radians = crate::native::to_float(
        (crate::native::Main24::narrow(degrees)
            * crate::native::Main24::narrow(e.mem.f64(RADIANS_PER_DEGREE_DOUBLE)))
        .wide(),
    )
    .to_bits();
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_6d70,
        super::combat_utilities::facing::is_target_within_firing_arc(
            e,
            crate::word_as(attacker),
            crate::word_as(t + TARGETED_POINT),
            crate::word_as(radians),
            crate::word_as(radians)
        )
    )
}

// Typed from 009d32e0
pub fn combatprocedurebeincover_query_argument(e: &mut Engine, this: u32) -> f64 {
    const ARGUMENT: u32 = 0x20;
    component_style_random(e, this, ARGUMENT)
}

// Typed from 009d3310
pub fn combatprocedurebeincover_query_argument_2(e: &mut Engine, this: u32) -> f64 {
    const ARGUMENT: u32 = 0x28;
    component_style_random(e, this, ARGUMENT)
}

// Typed from 009d3340
pub fn combatprocedurebeincover_query_argument_3(e: &mut Engine, this: u32) -> f64 {
    const ARGUMENT: u32 = 0x30;
    component_style_random(e, this, ARGUMENT)
}

// Typed from 009d3800
pub fn save_game_2(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 4;
    const P_COMBAT_CONTROLLER: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const COVER_POSITION: u32 = 0x18;
    const FIRE_POSITION: u32 = 0x24;
    const LOOK_AT_POSITION: u32 = 0x30;
    const ARGUMENT_2: u32 = 0xc;
    const WAIT_BEHIND_COVER_TIMER: u32 = 0x3c;
    const WAITING_OUT_OF_COVER_TIMER: u32 = 0x44;
    const FIRING_OUT_OF_COVER_TIMER: u32 = 0x4c;
    const REEVALUATE_COVER_TIMER: u32 = 0x54;
    const HOLDING_GROUND_TIMER: u32 = 0x5c;
    const TARGET_BLOCKED_TIMER: u32 = 0x64;
    let t = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_6ed0,
        crate::dispatch::forward::combat_procedure_save_game(
            e,
            crate::word_as(t),
            crate::word_as(buffer)
        )
    );
    e.with_stack(FRAME_BYTES, |e, current| {
        let controller =
            (Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr()))).addr();
        let combat_state = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(
                e,
                crate::word_as(controller)
            )
        )
        .addr();
        let location = engine_core::typed_call!(
            super::FAMILY,
            0x0097_fb60,
            super::fields::combatcontroller_read_u32_at_e8(e, crate::word_as(combat_state))
        );
        let is_current = location == e.mem.u32(t + FIELD_14);
        e.mem.set_u8(current.addr(), u8::from(is_current));
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(t + FIELD_10),
                crate::word_as(ARGUMENT),
                0u32
            )
        );
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(current),
                1u32,
                0u32
            )
        );
    });
    for point in [COVER_POSITION, FIRE_POSITION, LOOK_AT_POSITION] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(t + point),
                crate::word_as(ARGUMENT_2),
                0u32
            )
        );
    }
    for timer in [
        WAIT_BEHIND_COVER_TIMER,
        WAITING_OUT_OF_COVER_TIMER,
        FIRING_OUT_OF_COVER_TIMER,
        REEVALUATE_COVER_TIMER,
        HOLDING_GROUND_TIMER,
        TARGET_BLOCKED_TIMER,
    ] {
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_5eb0,
            combat_timer_save_game(e, crate::word_as(t + timer), crate::word_as(buffer))
        );
    }
}

// Typed from 009d6750
pub fn display_debug_text_2(e: &mut Engine, this: Ptr, text: u32, first: u32, second: u32) {
    const E_STATE: u32 = 0x10;
    const SLOT: u32 = 0x14;
    const TEXT_INITIALIZING: u32 = 0x0109_0b68;
    const TEXT_MOVING_TO_COVER: u32 = 0x0109_1b54;
    const CASE: u32 = 2;
    const TEXT_HIDING: u32 = 0x0109_1b4c;
    const HIDING_TIMER: u32 = 0x18;
    const TEXT_HIDING_TIMER: u32 = 0x0109_1b30;
    let t = this.addr();
    match e.mem.u32(this.byte_add(E_STATE).addr()) {
        0 => {
            e.vcall(text, SLOT, &args![first, second, TEXT_INITIALIZING]);
        }
        1 => {
            e.vcall(text, SLOT, &args![first, second, TEXT_MOVING_TO_COVER]);
        }
        CASE => {
            e.vcall(text, SLOT, &args![first, second, TEXT_HIDING]);
            let duration = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006b_9130,
                crate::pathing::search::second_float(e, crate::word_as(t + HIDING_TIMER))
            );
            let elapsed = e
                .call(0x0043_5e00, &engine_core::args![t + HIDING_TIMER])
                .f64();
            e.vcall(
                text,
                SLOT,
                &args![first, second, TEXT_HIDING_TIMER, elapsed, duration],
            );
        }
        _ => {}
    };
}

// Typed from 009da570
pub fn combatproceduresearch_query_offset(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_D4: u32 = 0xd4;
    const GLOBAL: u32 = 0x0101_2054;
    let pointer = this.addr() + FIELD_D4;
    let bits = if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, pointer)
    )) != 0
    {
        let handler = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, pointer)
        );
        crate::native::to_float(engine_core::typed_call!(super::FAMILY, 0x004a_7bd0, super::records::virtual_actor_path_handler_get_distance_traveled(e, crate::word_as(handler)); registers handler).f64()).to_bits()
    } else {
        engine_core::x87::x87_quiet_bits(e.mem.u32(GLOBAL))
    };
    f32::from_bits(engine_core::x87::x87_quiet_bits(bits))
}

// Typed from 009ea5a0
pub fn player_mover_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_88: u32 = 0x88;
    const SIZE: u32 = 0xc;
    const FIELD_94: u32 = 0x94;
    const SIZE_2: u32 = 4;
    const FIELD_98: u32 = 0x98;
    const FIELD_9C: u32 = 0x9c;
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_f100,
        super::actor_mover::save_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    for (offset, size) in [
        (FIELD_88, SIZE),
        (FIELD_94, SIZE_2),
        (FIELD_98, SIZE_2),
        (FIELD_9C, SIZE_2),
    ] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + offset),
                crate::word_as(size),
                0u32
            )
        );
    }
}

// Typed from 009ea610
pub fn player_mover_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_88: u32 = 0x88;
    const SIZE: u32 = 0xc;
    const FIELD_94: u32 = 0x94;
    const SIZE_2: u32 = 4;
    const FIELD_98: u32 = 0x98;
    const FIELD_9C: u32 = 0x9c;
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_f3d0,
        super::actor_mover::load_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    for (offset, size) in [
        (FIELD_88, SIZE),
        (FIELD_94, SIZE_2),
        (FIELD_98, SIZE_2),
        (FIELD_9C, SIZE_2),
    ] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + offset),
                crate::word_as(size)
            )
        );
    }
}

// Typed from 009eb070
pub fn virtual_actor_path_handler_get_distance_remaining(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_18: u32 = 0x18;
    let length = e.mem.u32(this.addr() + FIELD_1C);
    let traveled = e.mem.u32(this.addr() + FIELD_18);
    let remaining = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(length),
        ))) - crate::native::Main24::narrow(engine_core::x87::x87_m32(traveled)))
        .wide(),
    )
    .to_bits();
    let larger = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(engine_core::x87::x87_quiet_bits(remaining)), crate::word_as(crate::native::to_float(0.0f64).to_bits())); registers engine_core::x87::x87_quiet_bits(remaining), crate::native::to_float(0.0f64).to_bits())
        .f64();
    engine_core::x87::x87_quiet(f32::from_bits(crate::native::to_float(larger).to_bits()))
}

// Typed from 009eb0b0
pub fn virtual_actor_path_handler_get_percent_traveled(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_C: u32 = 0xc;
    const I_CURRENT_NODE_INDEX: u32 = 0x14;
    const FIELD_1C: u32 = 0x1c;
    const ZERO: u32 = 0x0101_2060;
    const FIELD_18: u32 = 0x18;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_C)
    )) == 0
    {
        return 0.0f32;
    }
    let count = super::actor_state::component_path_node_count(e, this);
    if e.mem.u32(this.byte_add(I_CURRENT_NODE_INDEX).addr()) >= count {
        return 1.0f32;
    }
    let length = e.mem.u32(this.addr() + FIELD_1C);
    let zero = e.mem.f64(ZERO);
    let length_value = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(length)));
    let divides = (length_value > zero) || length_value.is_nan();
    if !divides {
        return 1.0f32;
    }
    let traveled = e.mem.u32(this.addr() + FIELD_18);
    let percent = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(traveled),
        ))) / crate::native::Main24::narrow(engine_core::x87::x87_m32(length)))
        .wide(),
    )
    .to_bits();
    engine_core::x87::x87_quiet(f32::from_bits(percent))
}

// Typed from 009eb2b0
pub fn virtual_actor_path_handler_print_current_status(
    e: &mut Engine,
    this: Ptr,
    printer: u32,
    first: u32,
    second: u32,
) {
    const P_ACTOR: u32 = 4;
    const SLOT: u32 = 0x1f4;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const SLOT_2: u32 = 0x14;
    const STATUS_POSITION_FORMAT: u32 = 0x0109_2b28;
    const FIELD_C: u32 = 0xc;
    const I_CURRENT_NODE_INDEX: u32 = 0x14;
    const STATUS_NODE_FORMAT: u32 = 0x0109_2b0c;
    const STATUS_NO_PATH_FORMAT: u32 = 0x0109_2b04;
    let actor = e.mem.u32(this.byte_add(P_ACTOR).addr());
    let position = e.vcall(actor, SLOT, &args![]).u32();
    let x = e.mem.u32(position);
    let y = e.mem.u32(position + FIELD_4);
    let z = e.mem.u32(position + FIELD_8);
    e.vcall(
        printer,
        SLOT_2,
        &args![
            first,
            second,
            STATUS_POSITION_FORMAT,
            f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(x))),
            f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(y))),
            f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(z)))
        ],
    );
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_C)
    )) != 0
    {
        let count = super::actor_state::component_path_node_count(e, this);
        let index = e.mem.u32(this.byte_add(I_CURRENT_NODE_INDEX).addr());
        e.vcall(
            printer,
            SLOT_2,
            &args![first, second, STATUS_NODE_FORMAT, index, count],
        );
    } else {
        e.vcall(
            printer,
            SLOT_2,
            &args![first, second, STATUS_NO_PATH_FORMAT],
        );
    }
}

// Typed from 009eb420
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_34: u32 = 0x34;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_30: u32 = 0x30;
    const FLOAT_MAX: u32 = 0x0109_2b60;
    const FRAME_BYTES: u32 = 4;
    let p = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_a2d0,
        super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(p + FIELD_1C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_00a0,
        crate::forms::lifecycle::initialize(e, crate::word_as(p + FIELD_34))
    );
    e.mem.set_u32(p, 0);
    e.mem.set_u32(p + FIELD_4, u32::MAX);
    e.mem.set_u32(p + FIELD_8, 0);
    e.mem.set_u32(p + FIELD_C, 0);
    e.mem.set_u8(p + FIELD_10, 0);
    e.mem.set_u32(p + FIELD_14, 0);
    e.mem.set_u32(p + FIELD_18, 0);
    e.mem.set_u32(p + FIELD_24, 0);
    e.mem.set_u32(p + FIELD_28, 0);
    e.mem.set_u32(p + FIELD_30, u32::MAX);
    let negated = crate::native::to_float(-f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(FLOAT_MAX)),
    )))
    .to_bits();
    let stamp = e.with_stack(FRAME_BYTES, |e, local| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(local),
                crate::word_as(negated)
            )
        );
        e.mem.u32(local.addr())
    });
    e.mem.set_u32(p + FIELD_34, stamp);
    this
}

// Typed from 009eb500
#[allow(clippy::too_many_arguments)]
pub fn crime_crime(
    e: &mut Engine,
    this: Ptr,
    crime_type: u32,
    target: u32,
    criminal: u32,
    stolen: u32,
    count: u32,
    ownership: u32,
) -> Ptr {
    const KNOWN_ACTORS: u32 = 0x1c;
    const FIELD_34: u32 = 0x34;
    const ECRIME: u32 = 4;
    const PCRIMETARGET: u32 = 8;
    const PCRIMINAL: u32 = 0xc;
    const BREPORTED: u32 = 0x10;
    const P_OBJECT_STOLEN: u32 = 0x14;
    const INUMBERSTOLEN: u32 = 0x18;
    const P_OWNERSHIP: u32 = 0x24;
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const I_CRIME_NUMBER: u32 = 0x28;
    const P_LISTOF_ENEMY_FACTIONS: u32 = 0x38;
    const I_CRIME_STAMP: u32 = 0x30;
    const FRAME_BYTES: u32 = 4;
    const F_CRIME_TIME_STAMP: u32 = 0x34;
    let base = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_a2d0,
        super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + KNOWN_ACTORS))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_00a0,
        crate::forms::lifecycle::initialize(e, crate::word_as(base + FIELD_34))
    );
    e.mem.set_u32(this.byte_add(ECRIME).addr(), crime_type);
    e.mem.set_u32(this.addr(), 0);
    if target != 0 {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(target), 1u8); words target, 1u32);
    }
    e.mem.set_u32(this.byte_add(PCRIMETARGET).addr(), target);
    e.mem.set_u32(this.byte_add(PCRIMINAL).addr(), criminal);
    e.mem.set_u8(this.byte_add(BREPORTED).addr(), 0);
    e.mem.set_u32(this.byte_add(P_OBJECT_STOLEN).addr(), stolen);
    e.mem.set_u32(this.byte_add(INUMBERSTOLEN).addr(), count);
    e.mem.set_u32(this.byte_add(P_OWNERSHIP).addr(), ownership);
    let number = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x009e_b620, crate::ai::combat_coordination::initialize_crime(e, crate::word_as(Ptr::<()>::new(PROCESS_LISTS))); inline)).u32();
    e.mem.set_u32(this.byte_add(I_CRIME_NUMBER).addr(), number);
    e.mem
        .set_u32(this.byte_add(P_LISTOF_ENEMY_FACTIONS).addr(), 0);
    let stamp = component_calendar_stamp(e);
    e.mem.set_u32(this.byte_add(I_CRIME_STAMP).addr(), stamp);
    let now = crate::native::to_float(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_5dd0, crate::cell_refs::fields::extradataobjects_read_hit_clock(e); registers ).f64()).to_bits();
    let stamp = e.with_stack(FRAME_BYTES, |e, local| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(local),
                crate::word_as(engine_core::x87::x87_quiet_bits(now))
            )
        );
        e.mem.u32(local.addr())
    });
    e.mem
        .set_u32(this.byte_add(F_CRIME_TIME_STAMP).addr(), stamp);
    this
}

// Typed from 009edd80
#[allow(clippy::too_many_arguments)]
pub fn dialogue_package_dialogue_package(
    e: &mut Engine,
    this: Ptr,
    conversation: Ptr,
    actor: Ptr,
    target_actor: Ptr,
    talking_activator: Ptr,
    created_pack: u8,
    use_idle_manager: u8,
) -> Ptr {
    const DIALOGUE_PACKAGE_VTABLE: u32 = 0x0109_2f6c;
    const HANDLE: u32 = 0x80;
    const CONVERSATION: u32 = 0xa4;
    const CURRENT_ITEM: u32 = 0xa8;
    const CURRENT_RESPONSE: u32 = 0xac;
    const LISTEN_TIMER: u32 = 0x90;
    const ACTOR: u32 = 0xb0;
    const TARGET_ACTOR: u32 = 0xb4;
    const SLOT: u32 = 0x200;
    const TOPIC: u32 = 0x8c;
    const TALKING_ACTOR: u32 = 0x94;
    const CREATED_PACK: u32 = 0xbd;
    const WAITING_FOR_LIP_FILE: u32 = 0x98;
    const CONTINUE_MOVING: u32 = 0xbe;
    const TARGET_CONTINUE_MOVING: u32 = 0xbf;
    const TARGET_MOVE_TOWARD_STARTER: u32 = 0xc0;
    const ACTOR_HEAD_TRACK: u32 = 0xbc;
    const DO_NOT_CONTROL_TARGET_MOVEMENT: u32 = 0xc1;
    const GENERIC_SECOND_LOCATION: u32 = 0x9c;
    const PLAYER: u32 = 0x011d_ea3c;
    const EMOTION: u32 = 0xc4;
    const EMOTION_VALUE: u32 = 0xc8;
    const VALUE: u32 = 0x32;
    const TALKING_ACTIVATOR: u32 = 0xb8;
    const USE_IDLE_MANAGER: u32 = 0xa0;
    const REACHED_AMBUSH_LOCATION: u32 = 0xc2;
    const SOUND_FILE: u32 = 0xcc;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_07c0,
        crate::forms::package::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), DIALOGUE_PACKAGE_VTABLE);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(
            e,
            crate::word_as(this.addr().wrapping_add(HANDLE))
        )
    );
    e.mem
        .set_u32(this.addr().wrapping_add(CONVERSATION), conversation.addr());
    if !conversation.is_null() {
        let conversation = e.mem.u32(this.addr().wrapping_add(CONVERSATION));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_b9a0,
            crate::interface::conversation::conversation_first_item(
                e,
                crate::word_as(conversation)
            )
        );
    }
    e.mem.set_u32(this.addr().wrapping_add(CURRENT_ITEM), 0);
    e.mem.set_u32(this.addr().wrapping_add(CURRENT_RESPONSE), 0);
    e.mem.set_u32(
        this.addr().wrapping_add(LISTEN_TIMER),
        crate::native::to_float(0.0f64).to_bits(),
    );
    e.mem.set_u32(this.addr().wrapping_add(ACTOR), actor.addr());
    e.mem
        .set_u32(this.addr().wrapping_add(TARGET_ACTOR), target_actor.addr());
    let started_by = e.mem.u32(this.addr().wrapping_add(ACTOR));
    e.vcall(started_by, SLOT, &args![0u32]);
    e.mem.set_u32(this.addr().wrapping_add(TOPIC), 0);
    e.mem.set_u32(this.addr().wrapping_add(TALKING_ACTOR), 0);
    e.mem
        .set_u8(this.addr().wrapping_add(CREATED_PACK), created_pack);
    e.mem
        .set_u8(this.addr().wrapping_add(WAITING_FOR_LIP_FILE), 0);
    e.mem.set_u8(this.addr().wrapping_add(CONTINUE_MOVING), 0);
    e.mem
        .set_u8(this.addr().wrapping_add(TARGET_CONTINUE_MOVING), 0);
    e.mem
        .set_u8(this.addr().wrapping_add(TARGET_MOVE_TOWARD_STARTER), 0);
    e.mem.set_u8(this.addr().wrapping_add(ACTOR_HEAD_TRACK), 1);
    e.mem
        .set_u8(this.addr().wrapping_add(DO_NOT_CONTROL_TARGET_MOVEMENT), 0);
    e.mem
        .set_u32(this.addr().wrapping_add(GENERIC_SECOND_LOCATION), 0);
    let player = e.mem.u32(PLAYER);
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_7730,
        super::playercharacter_p3::player_character_check_for_closes_conversation(
            e,
            crate::word_as(player),
            crate::word_as(actor),
            crate::word_as(target_actor),
            crate::word_as(this)
        )
    );
    e.mem.set_u32(this.addr().wrapping_add(EMOTION), 0);
    e.mem
        .set_u32(this.addr().wrapping_add(EMOTION_VALUE), VALUE);
    e.mem.set_u32(
        this.addr().wrapping_add(TALKING_ACTIVATOR),
        talking_activator.addr(),
    );
    e.mem
        .set_u8(this.addr().wrapping_add(USE_IDLE_MANAGER), use_idle_manager);
    e.mem
        .set_u8(this.addr().wrapping_add(REACHED_AMBUSH_LOCATION), 0);
    e.mem.set_u8(this.addr().wrapping_add(SOUND_FILE), 1);
    this
}

// Typed from 009f0740
pub fn tes_package_update_package_init_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_94: u32 = 0x94;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_B8: u32 = 0xb8;
    const TYPE_MOBILE_OBJECT: u32 = 0x0118_4920;
    const FIELD_9C: u32 = 0x9c;
    const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
    const FIELD_A4: u32 = 0xa4;
    let p = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_9a90,
        crate::forms::package_save::init_load_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    for offset in [FIELD_94, FIELD_B0, FIELD_B4, FIELD_B8] {
        component_resolve(e, p + offset, TYPE_MOBILE_OBJECT);
    }
    component_resolve(e, p + FIELD_9C, TYPE_TES_OBJECT_REFR);
    let conversation = e.mem.u32(p + FIELD_A4);
    if conversation != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0083_c420,
            crate::interface::conversation::fn_0083c420(
                e,
                crate::word_as(conversation),
                crate::word_as(buffer)
            )
        );
    }
}

// Typed from 009f1990
pub fn flee_package_should_shut_down(e: &mut Engine, this: Ptr) -> bool {
    const AVOID_LIST: u32 = 0x98;
    const FRAME_BYTES: u32 = 4;
    const PLAYER: u32 = 0x011d_ea3c;
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(this.addr().wrapping_add(AVOID_LIST)))
    ))
    .u32()
        != 1
    {
        return false;
    }
    e.with_stack(FRAME_BYTES, |e, flag| {
        e.mem.set_u8(flag.addr(), 0);
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, this.addr().wrapping_add(AVOID_LIST))
        );
        let only = e.mem.u32(item);
        let player = e.mem.u32(PLAYER);
        if only != player {
            return false;
        }
        let player = e.mem.u32(PLAYER);
        !(engine_core::typed_call!(
            super::FAMILY,
            0x0095_3c50,
            super::actor_steps::player_in_combat(e, crate::word_as(player), crate::word_as(flag))
        ) != 0)
    })
}

// Typed from 009f24d0
pub fn flee_package_load_game_ov2(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const EVALUATE_POINT: u32 = 0x80;
    const COMBAT_MODE: u32 = 0x81;
    const FLEE_POINT: u32 = 0x84;
    const SIZE: u32 = 0xc;
    const FLEE_TIMER: u32 = 0x90;
    const SIZE_2: u32 = 4;
    const FLEE_SUCCEEDED: u32 = 0x94;
    const KNOWS_TARGET: u32 = 0xa8;
    const USE_HORSE: u32 = 0xa9;
    const TELEPORT_DOOR: u32 = 0xa0;
    const REF_FLEE_TO: u32 = 0xa4;
    const FRAME_BYTES: u32 = 4;
    const AVOID_LIST: u32 = 0x98;
    const FIELD_1: u32 = 1;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_98c0,
        crate::forms::package_save::load_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    for (offset, size) in [
        (EVALUATE_POINT, 1),
        (COMBAT_MODE, 1),
        (FLEE_POINT, SIZE),
        (FLEE_TIMER, SIZE_2),
        (FLEE_SUCCEEDED, 1),
        (KNOWS_TARGET, 1),
        (USE_HORSE, 1),
    ] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr().wrapping_add(offset)),
                crate::word_as(size)
            )
        );
    }
    for offset in [TELEPORT_DOOR, REF_FLEE_TO] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_48e0,
            crate::save::load_game_buffer::load_form_id_into(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr().wrapping_add(offset))
            )
        );
    }
    let count = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    e.with_stack(FRAME_BYTES, |e, slot| {
        let mut index = 0u32;
        while index < count {
            e.mem.set_u32(slot.addr(), 0);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_48e0,
                crate::save::load_game_buffer::load_form_id_into(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(slot)
                )
            );
            crate::forms::unplaced_a_005::prepend(e, this.addr().wrapping_add(AVOID_LIST), slot);
            index += FIELD_1;
        }
    });
}

// Typed from 009f3e20
pub fn sandboxpackage_get_activity(e: &mut Engine, this: Ptr) -> u8 {
    const ACTIVITY: u32 = 0x58;
    const BED: u32 = 0x37;
    const CASE: u32 = 2;
    const CASE_2: u32 = 4;
    const FOOD: u32 = 0x35;
    let base = this.addr();
    match e.mem.u32(base + ACTIVITY).wrapping_add(1) {
        0 => 0,
        1 => e.mem.u8(base + BED),
        CASE..=CASE_2 => e.mem.u8(base + FOOD),
        _ => 1,
    }
}

// Typed from 009f41f0
pub fn sand_box_actor_package_data_get_time_difference(
    e: &mut Engine,
    _this: Ptr,
    from: f32,
    to: f32,
) -> f32 {
    const SIXTY: u32 = 0x0101_2638;
    let sixty = e.mem.f64(SIXTY);
    let from_value = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        from.to_bits(),
    )));
    let from_hour = component_ftol_byte(e, from_value);
    let from_fraction = (crate::native::Main24::narrow(engine_core::x87::x87_m32(from.to_bits()))
        - crate::native::Main24::narrow(f64::from(from_hour)))
    .wide();
    let from_minute = component_ftol_byte(
        e,
        (crate::native::Main24::narrow(from_fraction) * crate::native::Main24::narrow(sixty))
            .wide(),
    );
    let from_fraction = (crate::native::Main24::narrow(engine_core::x87::x87_m32(from.to_bits()))
        - crate::native::Main24::narrow(f64::from(from_hour)))
    .wide();
    let seconds = (crate::native::Main24::narrow(
        (crate::native::Main24::narrow(
            (crate::native::Main24::narrow(from_fraction) * crate::native::Main24::narrow(sixty))
                .wide(),
        ) - crate::native::Main24::narrow(f64::from(from_minute)))
        .wide(),
    ) * crate::native::Main24::narrow(sixty))
    .wide();
    component_ftol_byte(e, seconds);
    let to_value = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        to.to_bits(),
    )));
    let to_hour = component_ftol_byte(e, to_value);
    let to_fraction = (crate::native::Main24::narrow(engine_core::x87::x87_m32(to.to_bits()))
        - crate::native::Main24::narrow(f64::from(from_hour)))
    .wide();
    let to_minute = component_ftol_byte(
        e,
        (crate::native::Main24::narrow(to_fraction) * crate::native::Main24::narrow(sixty)).wide(),
    );
    let to_fraction = (crate::native::Main24::narrow(engine_core::x87::x87_m32(to.to_bits()))
        - crate::native::Main24::narrow(f64::from(from_hour)))
    .wide();
    let seconds = (crate::native::Main24::narrow(
        (crate::native::Main24::narrow(
            (crate::native::Main24::narrow(to_fraction) * crate::native::Main24::narrow(sixty))
                .wide(),
        ) - crate::native::Main24::narrow(f64::from(from_minute)))
        .wide(),
    ) * crate::native::Main24::narrow(sixty))
    .wide();
    component_ftol_byte(e, seconds);
    let hours = e
        .call(
            0x00ec_7d40,
            &args![i32::from(to_hour) - i32::from(from_hour)],
        )
        .i32();
    let mut result = crate::native::to_float(f64::from(hours)).to_bits();
    if to_minute > from_minute {
        let minutes = i32::from(to_minute) - i32::from(from_minute);
        result = crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(minutes))
                + crate::native::Main24::narrow(engine_core::x87::x87_m32(result)))
            .wide(),
        )
        .to_bits();
    } else {
        let minutes = i32::from(from_minute) - i32::from(to_minute);
        result = crate::native::to_float(
            (crate::native::Main24::narrow(engine_core::x87::x87_m32(result))
                - crate::native::Main24::narrow(f64::from(minutes)))
            .wide(),
        )
        .to_bits();
    }
    f32::from_bits(engine_core::x87::x87_quiet_bits(result))
}

// Typed from 009f66b0
pub fn search_package_search_package(
    e: &mut Engine,
    this: Ptr,
    x: f32,
    y: f32,
    z: f32,
    word: u32,
    _unused_5: u32,
) -> Ptr {
    const SEARCH_PACKAGE_VTABLE: u32 = 0x0109_3674;
    const SEARCH_POINT: u32 = 0x94;
    const COVER_REQUEST: u32 = 0xa8;
    const COVER_LOCATIONS: u32 = 0x194;
    const FIELD_80: u32 = 0x80;
    const FIELD_84: u32 = 0x84;
    const FIELD_88: u32 = 0x88;
    const FIELD_90: u32 = 0x90;
    const FIELD_98: u32 = 0x98;
    const FIELD_94: u32 = 0x94;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_A4: u32 = 0xa4;
    const NEXT_COVER: u32 = 0x8c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_07c0,
        crate::forms::package::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, SEARCH_PACKAGE_VTABLE);
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, base + SEARCH_POINT)
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_4080,
        crate::pathing::cover_request::cover_request_new(e, crate::word_as(base + COVER_REQUEST))
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_ae60,
        crate::pathing::pathfind_cover_arrays::cover_location_array_ctor(
            e,
            crate::word_as(base + COVER_LOCATIONS)
        )
    );
    e.mem
        .set_u32(base + FIELD_80, crate::native::to_float(0.0f64).to_bits());
    e.mem.set_u32(base + FIELD_84, 1);
    e.mem
        .set_u32(base + FIELD_88, crate::native::to_float(0.0f64).to_bits());
    e.mem
        .set_u32(base + FIELD_90, crate::native::to_float(0.0f64).to_bits());
    e.mem.set_u32(
        base + FIELD_98,
        engine_core::x87::x87_quiet_bits(y.to_bits()),
    );
    e.mem.set_u32(
        base + FIELD_94,
        engine_core::x87::x87_quiet_bits(x.to_bits()),
    );
    e.mem.set_u32(
        base + FIELD_9C,
        engine_core::x87::x87_quiet_bits(z.to_bits()),
    );
    e.mem.set_u32(base + FIELD_A0, word);
    e.mem.set_u8(base + FIELD_A4, 1);
    e.mem.set_u32(base + NEXT_COVER, 0);
    this
}

// Typed from 009f8330
pub fn spectatorpackage_invoke_threat_info_list(e: &mut Engine, this: Ptr, source: Ptr) {
    const THREAT_INFO_LIST: u32 = 0xa0;
    const SLOT: u32 = 0x42c;
    let base = this.addr();
    let list = base + THREAT_INFO_LIST;
    let target = e.vcall(source.addr(), SLOT, &args![]).u32();
    let count = i32::from_ne_bytes(
        (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, list)
        ))
        .to_ne_bytes(),
    );
    let mut found = 0u32;
    let mut index: i32 = 0;
    while index < count {
        let threat = super::actor_state::component_threat_at(
            e,
            this,
            u32::from_ne_bytes(index.to_ne_bytes()),
        );
        if ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, threat)
        )) == source.addr())
            && ((engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, threat)
            )) == target)
        {
            found = threat;
            break;
        }
        index = index.wrapping_add(1);
    }
    if found == 0 {
        let size = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, list)
        );
        e.inline_helper().call(
            0x009f_8b30,
            &engine_core::args![Ptr::<()>::new(list), size.wrapping_add(1), 1u8],
        );
        found = super::actor_state::component_threat_at(e, this, size);
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_6c20,
        super::methods::spectatorpackage_update_set_targeted(
            e,
            crate::word_as(Ptr::<()>::new(found)),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(crate::ai::FAMILY, 0x009f_76e0, crate::ai::combat_decisions::center_spectator_event(e, crate::word_as(this)); inline);
}

// Typed from 009f8420
pub fn spectatorpackage_update_threat_info_list(e: &mut Engine, this: Ptr, actor: Ptr) {
    const THREAT_INFO_LIST: u32 = 0xa0;
    const THREAT_TARGET: u32 = 4;
    const THREAT_HAS_TARGET: u32 = 0x2d;
    let list = this.addr() + THREAT_INFO_LIST;
    let mut count = i32::from_ne_bytes(
        (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, list)
        ))
        .to_ne_bytes(),
    );
    let mut index: i32 = 0;
    while index < count {
        let threat = super::actor_state::component_threat_at(
            e,
            this,
            u32::from_ne_bytes(index.to_ne_bytes()),
        );
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, threat)
        )) == actor.addr()
        {
            engine_core::typed_call!(
                super::FAMILY,
                0x009f_8c70,
                super::operations::spectatorpackage_update_move_count(
                    e,
                    crate::word_as(Ptr::<()>::new(list)),
                    crate::word_as(u32::from_ne_bytes(index.to_ne_bytes())),
                    1u32
                )
            );
            count = count.wrapping_sub(1);
            index = index.wrapping_sub(1);
        } else {
            if (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, threat)
            )) == actor.addr()
            {
                e.mem.set_u32(threat + THREAT_TARGET, 0);
                e.mem.set_u8(threat + THREAT_HAS_TARGET, 0);
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 009f84d0
pub fn spectatorpackage_invoke_threat_info_list_2(e: &mut Engine, this: Ptr, actor: Ptr) {
    const THREAT_INFO_LIST: u32 = 0xa0;
    let list = this.addr() + THREAT_INFO_LIST;
    let mut count = i32::from_ne_bytes(
        (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, list)
        ))
        .to_ne_bytes(),
    );
    let mut index: i32 = 0;
    while index < count {
        let threat = super::actor_state::component_threat_at(
            e,
            this,
            u32::from_ne_bytes(index.to_ne_bytes()),
        );
        if ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, threat)
        )) == actor.addr())
            || ((engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, threat)
            )) == actor.addr())
        {
            engine_core::typed_call!(
                super::FAMILY,
                0x009f_8c70,
                super::operations::spectatorpackage_update_move_count(
                    e,
                    crate::word_as(Ptr::<()>::new(list)),
                    crate::word_as(u32::from_ne_bytes(index.to_ne_bytes())),
                    1u32
                )
            );
            count = count.wrapping_sub(1);
            index = index.wrapping_sub(1);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 009f8660
pub fn spectator_package_create_threat_array(e: &mut Engine, this: Ptr, out: Ptr) {
    const THREAT_INFO_LIST: u32 = 0xa0;
    const FRAME_BYTES: u32 = 4;
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(out), 1u8); words out, 1u32);
    let count = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this.addr() + THREAT_INFO_LIST)
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0084_b5c0,
        crate::ai::process_tasks::bs_simple_array_set_reserved_size(
            e,
            crate::word_as(out),
            crate::word_as(count << 1)
        )
    );
    e.with_stack(FRAME_BYTES, |e, slot| {
        let mut index: i32 = 0;
        while index < i32::from_ne_bytes(count.to_ne_bytes()) {
            let threat = super::actor_state::component_threat_at(
                e,
                this,
                u32::from_ne_bytes(index.to_ne_bytes()),
            );
            let source = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, threat)
            );
            e.mem.set_u32(slot.addr(), source);
            if source != 0 {
                engine_core::typed_call!(
                    super::FAMILY,
                    0x007c_b2e0,
                    super::components::hitdata_update_array_reserve_slot(
                        e,
                        crate::word_as(out),
                        crate::word_as(slot)
                    )
                );
            }
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 009f8a10
pub fn spectatorpackage_init_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const THREAT_INFO_LIST: u32 = 0xa0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_9a90,
        crate::forms::package_save::init_load_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    let count = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this.addr() + THREAT_INFO_LIST)
    );
    let mut index = 0u32;
    while index < count {
        let threat = super::actor_state::component_threat_at(e, this, index);
        e.inline_helper()
            .call(0x009f_7230, &args![Ptr::<()>::new(threat), buffer.addr()]);
        index = index.wrapping_add(1);
    }
}

// Typed from 009f8e80
pub fn spectator_threat_info_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const POSITION: u32 = 0x14;
    const POSITION_2: u32 = 0x20;
    const COUNT: u32 = 3;
    const POINT: u32 = 0x011f_426c;
    const VALUE: u32 = 4;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_2D: u32 = 0x2d;
    const FIELD_30: u32 = 0x30;
    let base = this.addr();
    for offset in [FIELD_0, FIELD_4, FIELD_8, FIELD_C] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem
        .set_u32(base + FIELD_10, crate::native::to_float(0.0f64).to_bits());
    for position in [POSITION, POSITION_2] {
        for i in 0..COUNT {
            let word = e.mem.u32(POINT + VALUE * i);
            e.mem.set_u32((base + position) + VALUE * i, word);
        }
    }
    e.mem.set_u8(base + FIELD_2C, 0);
    e.mem.set_u8(base + FIELD_2D, 0);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_30),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + FIELD_30),
            engine_core::Ptr::new(0)
        )
    );
    this
}

// Typed from 009f91b0
pub fn trespass_package_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const TRESPASS_PACKAGE_VTABLE: u32 = 0x0109_39ec;
    const FIELD_80: u32 = 0x80;
    const IWARNING: u32 = 0x84;
    const P_OWNER: u32 = 0x88;
    const P_OBJECT_OWNED: u32 = 0x8c;
    const I_CRIME_NUMBER: u32 = 0x90;
    const IWARNINGLEVEL: u32 = 0x94;
    const VALUE: i32 = 3;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_07c0,
        crate::forms::package::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), TRESPASS_PACKAGE_VTABLE);
    e.mem.set_u32(
        this.addr() + FIELD_80,
        crate::native::to_float(0.0f64).to_bits(),
    );
    e.mem.set_i32(this.byte_add(IWARNING).addr(), 0);
    e.mem
        .set_u32(this.byte_add(P_OWNER).addr(), (Ptr::<()>::NULL).addr());
    e.mem.set_u32(
        this.byte_add(P_OBJECT_OWNED).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    e.mem.set_i32(this.byte_add(I_CRIME_NUMBER).addr(), -1);
    e.mem.set_i32(this.byte_add(IWARNINGLEVEL).addr(), VALUE);
    this
}

// Typed from 009f9790
pub fn trespass_package_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FIELD_80: u32 = 0x80;
    const FIELD_84: u32 = 0x84;
    const FIELD_90: u32 = 0x90;
    const FIELD_94: u32 = 0x94;
    const FIELD_98: u32 = 0x98;
    const ARGUMENT: u32 = 4;
    const P_OWNER: u32 = 0x88;
    const P_OBJECT_OWNED: u32 = 0x8c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_97c0,
        crate::forms::package_save::save_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    for offset in [FIELD_80, FIELD_84, FIELD_90, FIELD_94, FIELD_98] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + offset),
                crate::word_as(ARGUMENT),
                0u32
            )
        );
    }
    let owner = Ptr::<()>::new(e.mem.u32(this.byte_add(P_OWNER).addr()));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(owner), 0u32)
    );
    let object_owned = Ptr::<()>::new(e.mem.u32(this.byte_add(P_OBJECT_OWNED).addr()));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(
            e,
            crate::word_as(buffer),
            crate::word_as(object_owned),
            0u32
        )
    );
}

// Typed from 009f9840
pub fn trespass_package_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FIELD_80: u32 = 0x80;
    const FIELD_84: u32 = 0x84;
    const FIELD_90: u32 = 0x90;
    const FIELD_94: u32 = 0x94;
    const FIELD_98: u32 = 0x98;
    const ARGUMENT: u32 = 4;
    const FIELD_88: u32 = 0x88;
    const FIELD_8C: u32 = 0x8c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_98c0,
        crate::forms::package_save::load_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    for offset in [FIELD_80, FIELD_84, FIELD_90, FIELD_94, FIELD_98] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + offset),
                crate::word_as(ARGUMENT)
            )
        );
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_88)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_8C)
        )
    );
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0098_5800, combat_target_load_game(Ptr, Ptr, u32)),
        entry!(0x0098_5b40, combatgroup_query_distance_squared(Ptr, Ptr) -> f32),
        entry!(0x0098_5bb0, combatgroup_query_time_stamp_age(Ptr) -> f32),
        entry!(0x0098_71e0, combatgroup_get_f_detection_event_time_stamp(Ptr) -> bool),
        entry!(0x0098_97a0, combatgroup_test_f_last_detected_time_stamp(Ptr) -> bool),
        entry!(0x0098_a470, combat_group_check_group_strategy_chosen_time_stamp(Ptr, u32, f32) -> bool),
        entry!(0x0098_a4d0, combatgroup_query_member_count(Ptr) -> f32),
        entry!(
            0x0098_c060,
            combatgroup_update_time_stamp_age(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x0098_cb30, combatgroup_query_member_count_2(Ptr, Ptr) -> f32),
        entry!(0x0098_cc20, combatgroup_query_member_count_3(Ptr, Ptr) -> f32),
        entry!(0x0099_0480, combatgroupstrategy_construct(Ptr) -> bool),
        entry!(0x0099_0500, combatgroup_compute_member_health_percentage(Ptr) -> f32),
        entry!(0x0099_0b70, combat_group_strategy_fall_back_can_execute(Ptr, Ptr, Ptr) -> bool),
        entry!(0x0099_0d60, combat_group_strategy_advance_can_execute(Ptr, Ptr, Ptr) -> bool),
        entry!(0x0099_15e0, set_accumulated_value(f32)),
        entry!(0x0099_4050, test_plan_is_done(Ptr, u32) -> bool),
        entry!(0x0099_6ce0, combatplanner_get_count(Ptr) -> u32),
        entry!(
            0x0099_7c30,
            combatstate_update_b_has_hand_to_hand_equip(Ptr)
        ),
        entry!(0x0099_8980, combatstate_test_time_stamp_elapsed(Ptr) -> bool),
        entry!(0x0099_90c0, combatstate_address_of_zero_double(Ptr) -> bool),
        entry!(0x0099_9120, combatstate_test_step(u32) -> bool),
        entry!(0x0099_9260, combatstate_update_argument(Ptr)),
        entry!(0x0099_a2d0, combatstate_query_count(u32) -> u32),
        entry!(0x0099_a720, combatstate_update_f_disarmed_dps(Ptr)),
        entry!(0x0099_abc0, combat_state_get_last_seen_target_firing_location(Ptr, Ptr) -> bool),
        entry!(0x0099_cc60, combatstate_test_frame_bytes(u32, u32, u8) -> bool),
        entry!(
            0x0099_d310,
            combat_state_build_covered_move_request(Ptr, u32)
        ),
        entry!(0x009a_0b70, combatstate_query_p_location_target(Ptr) -> f32),
        entry!(0x009a_0be0, combatstate_query_p_combat_controller(Ptr) -> f32),
        entry!(0x009a_0d70, combatstate_test_time_stamp_elapsed_2(Ptr, u32) -> bool),
        entry!(
            0x009a_0e10,
            combat_state_build_unreachable_cover_locations_array(Ptr, u32)
        ),
        entry!(0x009a_1010, combatstate_update_f_damage_per_second(Ptr)),
        entry!(0x009a_1280, combat_state_boost_confidence(Ptr, u8)),
        entry!(
            0x009a_2de0,
            pathing_cover_location_invoke_save_data(Ptr, u32)
        ),
        entry!(0x009a_2ea0, combatstate_invoke_load_data(Ptr, u32)),
        entry!(0x009a_4960, test_read_float(Ptr, f32) -> bool),
        entry!(0x009a_5eb0, combat_timer_save_game(Ptr, Ptr)),
        entry!(0x009a_5f20, combat_timer_load_game(Ptr, Ptr)),
        entry!(0x009a_5f90, combat_time_stamp_save_game(Ptr, Ptr)),
        entry!(0x009a_5ff0, combat_time_stamp_load_game(Ptr, Ptr)),
        entry!(0x009a_6050, initialize_globals()),
        entry!(0x009a_b280, continuous_beam_projectile_initialize(Ptr)),
        entry!(0x009a_c550, explosion_get_image_space_radius_bs_units(Ptr) -> f32),
        entry!(0x009a_d5a0, explosion_get_radiation_radius_bs_units(Ptr) -> f32),
        entry!(0x009a_e0f0, explosion_update_offset(Ptr)),
        entry!(0x009a_e580, explosion_update_record(Ptr, f32)),
        entry!(0x009b_4dc0, hit_data_clear_data(Ptr)),
        entry!(0x009b_4ec0, hit_data_copy(Ptr, Ptr)),
        entry!(
            0x009b_5770,
            hit_data_initialize_explosion_data(Ptr, u32, u32, u32, f32)
        ),
        entry!(0x009b_7840, hitdata_set_f_bonus_mult(Ptr, f32)),
        entry!(
            0x009c_b890,
            combat_procedure_attack_grenade_display_debug_text(Ptr, Ptr, u32, u32)
        ),
        entry!(
            0x009c_b9c0,
            combat_procedure_attack_grenade_save_game(Ptr, Ptr)
        ),
        entry!(
            0x009c_ba50,
            combat_procedure_attack_grenade_load_game(Ptr, Ptr)
        ),
        entry!(0x009c_bf10, display_debug_text(Ptr, u32, u32, u32)),
        entry!(
            0x009c_de10,
            combatprocedureattackmelee_invoke_word_at_10(Ptr)
        ),
        entry!(0x009c_e560, get_current_attack_reach(Ptr) -> f32),
        entry!(0x009c_efd0, combatprocedureattackmelee_test_get_attacker(Ptr, f32, f32, u32) -> bool),
        entry!(0x009c_f030, outside_attack_range(Ptr, f32, f32, u32) -> bool),
        entry!(
            0x009c_f570,
            combatprocedureattackmelee_invoke_get_target(Ptr)
        ),
        entry!(0x009c_fd20, get_facing_target_distance(Ptr) -> f32),
        entry!(0x009c_fd70, is_target_moving_away(Ptr) -> bool),
        entry!(0x009c_fe90, get_moving_target_velocity(Ptr) -> f64),
        entry!(0x009d_0690, save_game(Ptr, u32)),
        entry!(0x009d_0790, load_game(Ptr, u32)),
        entry!(
            0x009d_1b90,
            combatprocedureattackranged_update_timestamp_set(u32)
        ),
        entry!(0x009d_1de0, aim_at_target(Ptr) -> bool),
        entry!(0x009d_32e0, combatprocedurebeincover_query_argument(u32) -> f64),
        entry!(0x009d_3310, combatprocedurebeincover_query_argument_2(u32) -> f64),
        entry!(0x009d_3340, combatprocedurebeincover_query_argument_3(u32) -> f64),
        entry!(0x009d_3800, save_game_2(Ptr, u32)),
        entry!(0x009d_6750, display_debug_text_2(Ptr, u32, u32, u32)),
        entry!(0x009d_a570, combatproceduresearch_query_offset(Ptr) -> f32),
        entry!(0x009e_a5a0, player_mover_save_game(Ptr, u32)),
        entry!(0x009e_a610, player_mover_load_game(Ptr, u32)),
        entry!(0x009e_b070, virtual_actor_path_handler_get_distance_remaining(Ptr) -> f32),
        entry!(0x009e_b0b0, virtual_actor_path_handler_get_percent_traveled(Ptr) -> f32),
        entry!(
            0x009e_b2b0,
            virtual_actor_path_handler_print_current_status(Ptr, u32, u32, u32)
        ),
        entry!(0x009e_b420, construct(Ptr) -> Ptr),
        entry!(0x009e_b500, crime_crime(Ptr, u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x009e_dd80, dialogue_package_dialogue_package(Ptr, Ptr, Ptr, Ptr, Ptr, u8, u8) -> Ptr),
        entry!(
            0x009f_0740,
            tes_package_update_package_init_load_game(Ptr, u32)
        ),
        entry!(0x009f_1990, flee_package_should_shut_down(Ptr) -> bool),
        entry!(0x009f_24d0, flee_package_load_game_ov2(Ptr, Ptr)),
        entry!(0x009f_3e20, sandboxpackage_get_activity(Ptr) -> u8),
        entry!(0x009f_41f0, sand_box_actor_package_data_get_time_difference(Ptr, f32, f32) -> f32),
        entry!(0x009f_66b0, search_package_search_package(Ptr, f32, f32, f32, u32, u32) -> Ptr),
        entry!(
            0x009f_8330,
            spectatorpackage_invoke_threat_info_list(Ptr, Ptr)
        ),
        entry!(
            0x009f_8420,
            spectatorpackage_update_threat_info_list(Ptr, Ptr)
        ),
        entry!(
            0x009f_84d0,
            spectatorpackage_invoke_threat_info_list_2(Ptr, Ptr)
        ),
        entry!(0x009f_8660, spectator_package_create_threat_array(Ptr, Ptr)),
        entry!(0x009f_8a10, spectatorpackage_init_load_game(Ptr, Ptr)),
        entry!(0x009f_8e80, spectator_threat_info_construct(Ptr) -> Ptr),
        entry!(0x009f_91b0, trespass_package_construct(Ptr) -> Ptr),
        entry!(0x009f_9790, trespass_package_save_game(Ptr, Ptr)),
        entry!(0x009f_9840, trespass_package_load_game(Ptr, Ptr)),
    ]
}
