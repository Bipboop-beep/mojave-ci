use engine_core::{args, entry, AbiFn, Engine, Ptr};

use super::components::{
    component_array_is_empty, component_array_size, component_extra_data, component_reference_at,
    component_setting_float, component_target,
};

pub(super) fn component_set_flag(e: &mut Engine, this: Ptr, mask: u32, value: u32) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0040_7e00, crate::magic::effect_setting::set_flags(e, crate::word_as(this), crate::word_as(mask), crate::word_as(value)); words this, mask, value);
}

// Typed from 009859c0
pub fn combat_member_save_game(e: &mut Engine, this: Ptr, buffer: Ptr, group: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const ARGUMENT: u32 = 4;
    const P_CLUSTER: u32 = 0x10;
    const FRAME_BYTES: u32 = 4;
    let actor = Ptr::<()>::new(e.mem.u32(this.addr()));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(actor), 0u32)
    );
    for offset in [FIELD_4, FIELD_8, FIELD_C] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(this.byte_add(offset)),
                crate::word_as(ARGUMENT),
                0u32
            )
        );
    }
    let mut cluster_index = u8::MAX;
    let cluster = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CLUSTER).addr()));
    if !cluster.is_null() {
        cluster_index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_de30,
            crate::ai::combat_roster::find_cluster(
                e,
                crate::word_as(group),
                crate::word_as(cluster)
            )
        ))
        .u8();
    }
    e.with_stack(FRAME_BYTES, |e, byte| {
        e.mem.set_u8(byte.addr(), cluster_index);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(byte),
                1u32,
                0u32
            )
        );
    });
}

// Typed from 009862e0
pub fn combatgroup_update_game_time_now(e: &mut Engine, this: Ptr, strategy: Ptr) {
    const P_GROUP_STRATEGY: u32 = 0x28;
    const B_STRATEGY_FORCED: u32 = 0x2c;
    const FRAME_BYTES: u32 = 0x40;
    const SLOT: u32 = 4;
    const I_LAST_GROUP_STRATEGY_CHOSEN_INDEX: u32 = 0x40;
    const FRAME_BYTES_2: u32 = 4;
    const F_LAST_GROUP_STRATEGY_CHOSEN_TIME_STAMP: u32 = 0x44;
    e.mem
        .set_u32(this.byte_add(P_GROUP_STRATEGY).addr(), strategy.addr());
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_GROUP_STRATEGY).addr()))).is_null() {
        e.mem
            .set_u8(this.byte_add(B_STRATEGY_FORCED).addr(), u8::from(false));
        return;
    }
    e.with_stack(FRAME_BYTES, |e, temporary| {
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_0320,
            combatgroupstrategy_construct(e, crate::word_as(temporary), crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_a3c0,
            crate::ai::combat_roster::reset_member_strategies(e, crate::word_as(this))
        );
        let strategy = Ptr::<()>::new(e.mem.u32(this.byte_add(P_GROUP_STRATEGY).addr()));
        e.vcall(strategy.addr(), SLOT, &args![this, temporary]);
        let index = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, strategy)
        );
        e.mem.set_u32(
            this.byte_add(I_LAST_GROUP_STRATEGY_CHOSEN_INDEX).addr(),
            index,
        );
        let now = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5dd0,
            crate::cell_refs::fields::extradataobjects_read_hit_clock(e)
        );
        let stored = e.with_stack(FRAME_BYTES_2, |e, local| {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_5de0,
                crate::cell_refs::methods::extradataobjects_construct(
                    e,
                    crate::word_as(local),
                    crate::word_as(now)
                )
            );
            e.mem.f32(local.addr())
        });
        e.mem.set_f32(
            this.byte_add(F_LAST_GROUP_STRATEGY_CHOSEN_TIME_STAMP)
                .addr(),
            stored,
        );
        e.mem
            .set_u8(this.byte_add(B_STRATEGY_FORCED).addr(), u8::from(true));
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_63b0,
            super::lifecycle::combatgroup_destruct(e, crate::word_as(temporary))
        );
    });
}

// Typed from 009866d0
pub fn combat_group_can_add_target(e: &mut Engine, this: Ptr, target: Ptr) -> bool {
    const FIELD_1: u32 = 1;
    let members = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    );
    let mut index = 0u32;
    while index < members {
        let member = engine_core::typed_call!(
            super::FAMILY,
            0x0090_3600,
            super::methods::highprocess_query_offset(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        );
        if (member != 0)
            && (!engine_core::typed_call!(
                super::FAMILY,
                0x008b_0670,
                super::actor_reactions::should_attack_engaged(
                    e,
                    crate::word_as(member),
                    crate::word_as(target)
                )
            ))
        {
            return false;
        }
        index += FIELD_1;
    }
    true
}

// Typed from 00986aa0
pub fn combat_group_can_add_member(e: &mut Engine, this: Ptr, member: Ptr) -> bool {
    const FIELD_1: u32 = 1;
    let targets = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_4320,
        crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(this))
    );
    let mut index = 0u32;
    while index < targets {
        let target = engine_core::typed_call!(
            super::FAMILY,
            0x0096_8630,
            super::playercharacter_p4::fn_00968630(e, crate::word_as(this), crate::word_as(index))
        );
        if !engine_core::typed_call!(
            super::FAMILY,
            0x008b_0670,
            super::actor_reactions::should_attack_engaged(
                e,
                crate::word_as(member),
                crate::word_as(target)
            )
        ) {
            return false;
        }
        index += FIELD_1;
    }
    true
}

// Typed from 00986b70
pub fn combatgroup_invoke_member_count(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x3fc;
    let members = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    );
    for index in 0..members {
        let actor = engine_core::typed_call!(
            super::FAMILY,
            0x0090_3600,
            super::methods::highprocess_query_offset(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        );
        e.vcall(actor, SLOT, &args![0u32]);
    }
}

// Typed from 00989010
pub fn bgs_world_location_set_location(e: &mut Engine, this: Ptr, point: Ptr, space: u32) {
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    const FIELD_C: u32 = 0xc;
    for word in 0..COUNT {
        let value = e.mem.u32(point.addr() + VALUE * word);
        e.mem.set_u32(this.addr() + VALUE * word, value);
    }
    e.mem.set_u32(this.addr() + FIELD_C, space);
}

// Typed from 00989040
pub fn combatgroup_update_time_stamp_zero(e: &mut Engine, this: Ptr, target: Ptr) -> i32 {
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_9: u32 = 9;
    const VALUE: i32 = -100;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let level = frame;
        let stamp = frame.byte_add(FIELD_4);
        let first_flag = frame.byte_add(FIELD_8);
        let second_flag = frame.byte_add(FIELD_9);
        e.mem.set_i32(level.addr(), VALUE);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0043_00a0,
            crate::forms::lifecycle::initialize(e, crate::word_as(stamp))
        );
        e.mem.set_u8(first_flag.addr(), 0);
        e.mem.set_u8(second_flag.addr(), 0);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_87b0,
            crate::ai::run_00988750::fn_009887b0(
                e,
                crate::word_as(this),
                crate::word_as(0u32),
                crate::word_as(target),
                crate::word_as(level),
                crate::word_as(stamp),
                crate::word_as(first_flag),
                crate::word_as(second_flag)
            )
        );
        e.mem.i32(level.addr())
    })
}

// Typed from 00989880
pub fn combatgroup_query_get_world_location(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    radius: f32,
) -> Ptr {
    const FRAME_BYTES: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, location| {
        let location = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5650,
            crate::cell_refs::operations::tes_object_refr_get_world_location(
                e,
                crate::word_as(actor),
                crate::word_as(location)
            )
        ))
        .ptr::<()>();
        e.inline_helper()
            .call(0x0098_97f0, &args![this, location, radius, actor])
            .ptr::<()>()
    })
}

// Typed from 00989970
pub fn combatgroup_query_get_world_location_2(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    radius: f32,
) -> Ptr {
    const FRAME_BYTES: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, location| {
        let location = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5650,
            crate::cell_refs::operations::tes_object_refr_get_world_location(
                e,
                crate::word_as(actor),
                crate::word_as(location)
            )
        ))
        .ptr::<()>();
        e.inline_helper()
            .call(0x0098_98b0, &args![this, location, actor, radius])
            .ptr::<()>()
    })
}

// Typed from 0098a410
pub fn combat_group_find_member_with_strategy_assignment(
    e: &mut Engine,
    this: Ptr,
    assignment: u32,
) -> Ptr {
    let count = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    );
    for index in 0..count {
        if e.inline_helper()
            .call(0x0098_a340, &args![this, index])
            .u32()
            == assignment
        {
            return engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                super::FAMILY,
                0x0090_3600,
                super::methods::highprocess_query_offset(
                    e,
                    crate::word_as(this),
                    crate::word_as(index)
                )
            ))
            .ptr::<()>();
        }
    }
    Ptr::<()>::NULL
}

// Typed from 0098ce80
pub fn combat_group_update_counts(e: &mut Engine, this: Ptr) {
    const I_INITIALIZED_MEMBER_COUNT: u32 = 0x148;
    const I_FLEEING_MEMBER_COUNT: u32 = 0x14c;
    const I_NON_FLEEING_MEMBER_COUNT: u32 = 0x150;
    const SLOT: u32 = 0x428;
    const FIELD_1: u32 = 1;
    e.mem
        .set_u32(this.byte_add(I_INITIALIZED_MEMBER_COUNT).addr(), 0);
    e.mem
        .set_u32(this.byte_add(I_FLEEING_MEMBER_COUNT).addr(), 0);
    e.mem
        .set_u32(this.byte_add(I_NON_FLEEING_MEMBER_COUNT).addr(), 0);
    let members = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    );
    for index in 0..members {
        let actor = engine_core::typed_call!(
            super::FAMILY,
            0x0090_3600,
            super::methods::highprocess_query_offset(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        );
        let process = e.vcall(actor, SLOT, &args![]).u32();
        if process == 0 {
            continue;
        }
        if engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_13e0,
            crate::dispatch::form_words::flag_8(e, crate::word_as(process))
        ) {
            let count = e.mem.u32(this.byte_add(I_INITIALIZED_MEMBER_COUNT).addr());
            e.mem.set_u32(
                this.byte_add(I_INITIALIZED_MEMBER_COUNT).addr(),
                count + FIELD_1,
            );
        }
        if engine_core::typed_call!(
            super::FAMILY,
            0x0098_1990,
            super::methods::combat_controller_is_fleeing(e, crate::word_as(process))
        ) {
            let count = e.mem.u32(this.byte_add(I_FLEEING_MEMBER_COUNT).addr());
            e.mem.set_u32(
                this.byte_add(I_FLEEING_MEMBER_COUNT).addr(),
                count + FIELD_1,
            );
        } else {
            let count = e.mem.u32(this.byte_add(I_NON_FLEEING_MEMBER_COUNT).addr());
            e.mem.set_u32(
                this.byte_add(I_NON_FLEEING_MEMBER_COUNT).addr(),
                count + FIELD_1,
            );
        }
    }
}

// Typed from 0098cf70
pub fn combatgroup_update_target_count(e: &mut Engine, this: Ptr) {
    const PLAYER: u32 = 0x011d_ea3c;
    const S_ATTACKER_COUNT: u32 = 0x4a;
    const SLOT: u32 = 0x42c;
    let targets = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_4320,
        crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(this))
    );
    let members = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    );
    let player = e.mem.u32(PLAYER);
    for index in 0..targets {
        let target = e
            .inline_helper()
            .call(0x0098_71c0, &args![this, index])
            .ptr::<()>();
        e.mem.set_u16(target.byte_add(S_ATTACKER_COUNT).addr(), 0);
        for member_index in 0..members {
            let actor = engine_core::typed_call!(
                super::FAMILY,
                0x0090_3600,
                super::methods::highprocess_query_offset(
                    e,
                    crate::word_as(this),
                    crate::word_as(member_index)
                )
            );
            if actor == player {
                continue;
            }
            let aimed_at = e.vcall(actor, SLOT, &args![]).u32();
            if aimed_at == ((Ptr::<()>::new(e.mem.u32(target.addr()))).addr()) {
                let count = e.mem.u16(target.byte_add(S_ATTACKER_COUNT).addr());
                e.mem.set_u16(
                    target.byte_add(S_ATTACKER_COUNT).addr(),
                    count.wrapping_add(1),
                );
            }
        }
    }
}

// Typed from 0098eb30
pub fn combatgroup_invoke_member_count_2(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x428;
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_cf70,
        combatgroup_update_target_count(e, crate::word_as(this)); inline);
    let mut index = 0u32;
    while index
        < engine_core::typed_call!(
            super::FAMILY,
            0x0099_0890,
            super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
        )
    {
        let actor = engine_core::typed_call!(
            super::FAMILY,
            0x0090_3600,
            super::methods::highprocess_query_offset(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        );
        if actor != e.mem.u32(PLAYER) {
            let process = e.vcall(actor, SLOT, &args![]).u32();
            if (process == 0)
                || engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_b070,
                    crate::forms::bgs_explosion::word_at_80(e, crate::word_as(process))
                ) != this.addr()
            {
                e.inline_helper()
                    .call(0x0098_69a0, &args![this, Ptr::<()>::new(actor)]);
                index = index.wrapping_sub(1);
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 0098f5f0
pub fn combatgroup_construct(e: &mut Engine, this: Ptr, first: u32, second: u32, heap: u32) -> Ptr {
    const SCRAP_ARRAY_VTABLE: u32 = 0x0106_d864;
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006c_f180,
        crate::pathing::pathbuilder::location_array_new(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    let heap = if heap == 0 {
        let manager = engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1020,
            crate::draw_f::memory::memory_manager(e)
        )
        .addr();
        e.call(0x00aa_42e0, &args![manager]).u32()
    } else {
        heap
    };
    e.mem.set_u32(this.addr() + FIELD_10, heap);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_0140,
        crate::pathing::arrays::init_d0140(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    this
}

// Typed from 0098f840
pub fn invoke_placement_new(e: &mut Engine, _this: Ptr, entries: u32, count: u32) {
    const ENTRY_SIZE: u32 = 0x68;
    const FIELD_1: u32 = 1;
    let mut index = 0u32;
    while index < count {
        let at = index.wrapping_mul(ENTRY_SIZE).wrapping_add(entries);
        let block = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_6da0,
            crate::pathing::placement_new::placement_new(
                e,
                crate::word_as(ENTRY_SIZE),
                crate::word_as(at)
            )
        );
        if block != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x0098_f8e0,
                construct_2(e, crate::word_as(Ptr::<()>::new(block))); inline);
        }
        index += FIELD_1;
    }
}

// Typed from 0098f8e0
pub fn construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_8: u32 = 8;
    const FIELD_18: u32 = 0x18;
    const FIELD_28: u32 = 0x28;
    const FIELD_38: u32 = 0x38;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const FIELD_58: u32 = 0x58;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_60: u32 = 0x60;
    let at = this.addr();
    for offset in [FIELD_8, FIELD_18, FIELD_28, FIELD_38] {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0097_ede0,
            crate::forms::actor_forms::bgsworldlocation_initialize_count(
                e,
                crate::word_as(at + offset)
            )
        ))
        .ptr::<()>();
    }
    for offset in [FIELD_4C, FIELD_50, FIELD_54, FIELD_58, FIELD_5C, FIELD_60] {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0043_00a0,
            crate::forms::lifecycle::initialize(e, crate::word_as(at + offset))
        );
    }
    this
}

// Typed from 0098fb40
pub fn construct_3(e: &mut Engine, _this: Ptr, entries: u32, count: u32) {
    const STRIDE: u32 = 0x14;
    const ARGUMENT: u32 = 0x14;
    const FIELD_1: u32 = 1;
    let mut index = 0u32;
    while index < count {
        let at = index.wrapping_mul(STRIDE).wrapping_add(entries);
        let block = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_6da0,
            crate::pathing::placement_new::placement_new(
                e,
                crate::word_as(ARGUMENT),
                crate::word_as(at)
            )
        );
        if block != 0 {
            engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, block)
            );
        }
        index += FIELD_1;
    }
}

// Typed from 0098fc70
pub fn invoke_stride(e: &mut Engine, _this: Ptr, entries: u32, count: u32) {
    const STRIDE: u32 = 0x1c;
    const ARGUMENT: u32 = 0x1c;
    const FIELD_1: u32 = 1;
    let mut index = 0u32;
    while index < count {
        let at = index.wrapping_mul(STRIDE).wrapping_add(entries);
        let block = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_6da0,
            crate::pathing::placement_new::placement_new(
                e,
                crate::word_as(ARGUMENT),
                crate::word_as(at)
            )
        );
        if block != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x0098_fda0,
                super::lifecycle::construct_5(e, crate::word_as(block))
            );
        }
        index += FIELD_1;
    }
}

// Typed from 00990070
pub fn combatgroupstrategy_initialize_globals(e: &mut Engine) {
    const COUNT: u32 = 4;
    const STRATEGIES: u32 = 0x011f_18b4;
    const STRIDE: u32 = 4;
    for index in 0..COUNT {
        let strategy = e
            .inline_helper()
            .call(0x0098_fdf0, &args![index])
            .ptr::<()>();
        e.mem.set_u32(STRATEGIES + index * STRIDE, strategy.addr());
    }
}

// Typed from 009900b0
pub fn combatgroupstrategy_read_global(e: &mut Engine) {
    const COUNT: u32 = 4;
    const STRATEGIES: u32 = 0x011f_18b4;
    const STRIDE: u32 = 4;
    for index in 0..COUNT {
        let strategy = e.mem.u32(STRATEGIES + index * STRIDE);
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(strategy))
        );
    }
}

// Typed from 00990320
pub fn combatgroupstrategy_construct(e: &mut Engine, this: Ptr, group: Ptr) -> Ptr {
    const DATA_MEMBER_COUNT: u32 = 4;
    const DATA_TARGETS_INTERSECTING: u32 = 8;
    const DATA_MIN_DETECTION: u32 = 0xc;
    const DATA_MAX_DETECTION: u32 = 0x10;
    const F_MEMBER_HEALTH_PERCENTAGE: u32 = 0x14;
    const DATA_RANGED_MEMBERS: u32 = 0x18;
    const DATA_MELEE_MEMBERS: u32 = 0x28;
    const SLOT: u32 = 0x428;
    const FRAME_BYTES: u32 = 8;
    let base = this.addr();
    e.mem.set_u32(this.addr(), group.addr());
    e.mem.set_u32(base + DATA_MEMBER_COUNT, 0);
    e.mem.set_u32(base + DATA_TARGETS_INTERSECTING, u32::MAX);
    e.mem.set_u32(
        base + DATA_MIN_DETECTION,
        u32::from_ne_bytes(i32::MAX.to_ne_bytes()),
    );
    e.mem.set_u32(
        base + DATA_MAX_DETECTION,
        u32::from_ne_bytes(i32::MIN.to_ne_bytes()),
    );
    e.mem
        .set_f32(this.byte_add(F_MEMBER_HEALTH_PERCENTAGE).addr(), 0.0f32);
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_0ef0,
        super::lifecycle::combatgroupstrategy_construct_2(
            e,
            crate::word_as(this.byte_add(DATA_RANGED_MEMBERS))
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_0ef0,
        super::lifecycle::combatgroupstrategy_construct_2(
            e,
            crate::word_as(this.byte_add(DATA_MELEE_MEMBERS))
        )
    );
    let count = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(group))
    );
    for index in 0..count {
        let actor = engine_core::typed_call!(
            super::FAMILY,
            0x0090_3600,
            super::methods::highprocess_query_offset(
                e,
                crate::word_as(group),
                crate::word_as(index)
            )
        );
        let combat = e.vcall(actor, SLOT, &args![]).u32();
        let object = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(combat))
        )
        .addr();
        if (engine_core::typed_call!(
            super::FAMILY,
            0x009b_73b0,
            super::fields::hitdata_read_u8_at_1c8(e, crate::word_as(object))
        ) != 0)
        {
            continue;
        }
        let members = e.mem.u32(base + DATA_MEMBER_COUNT);
        e.mem
            .set_u32(base + DATA_MEMBER_COUNT, members.wrapping_add(1));
        let array = if e
            .inline_helper()
            .call(0x0099_0480, &engine_core::args![Ptr::<()>::new(object)])
            .bool()
        {
            DATA_MELEE_MEMBERS
        } else {
            DATA_RANGED_MEMBERS
        };
        e.with_stack(FRAME_BYTES, |e, temporary| {
            let entry = engine_core::typed_call!(
                crate::animation::FAMILY,
                0x004b_0680,
                crate::animation::anim_note_receiver::construct_type(
                    e,
                    crate::word_as(temporary),
                    crate::word_as(actor),
                    crate::word_as(index)
                )
            )
            .addr();
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006d_b840,
                crate::pathing::path_arrays::append_8(
                    e,
                    crate::word_as(base + array),
                    crate::word_as(entry)
                )
            );
        });
    }
    this
}

// Typed from 009905a0
pub fn combatgroupstrategy_update_group_member_actor(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x428;
    const DATA_MIN_DETECTION: u32 = 0xc;
    const DATA_MAX_DETECTION: u32 = 0x10;
    let base = this.addr();
    let group = Ptr::<()>::new(e.mem.u32(this.addr()));
    let count = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(group))
    );
    for index in 0..count {
        let actor = engine_core::typed_call!(
            super::FAMILY,
            0x0090_3600,
            super::methods::highprocess_query_offset(
                e,
                crate::word_as(group),
                crate::word_as(index)
            )
        );
        let combat = e.vcall(actor, SLOT, &args![]).u32();
        if combat == 0 {
            continue;
        }
        let object = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(combat))
        )
        .addr();
        let detection = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_3fa0,
            crate::forms::run_005e::explosion_id(e, crate::word_as(object))
        ))
        .i32();
        if detection < i32::from_ne_bytes(e.mem.u32(base + DATA_MIN_DETECTION).to_ne_bytes()) {
            e.mem.set_u32(
                base + DATA_MIN_DETECTION,
                u32::from_ne_bytes(detection.to_ne_bytes()),
            );
        }
        if detection < i32::from_ne_bytes(e.mem.u32(base + DATA_MAX_DETECTION).to_ne_bytes()) {
            e.mem.set_u32(
                base + DATA_MAX_DETECTION,
                u32::from_ne_bytes(detection.to_ne_bytes()),
            );
        }
    }
}

// Typed from 00990ac0
pub fn combat_group_strategy_flank_update(e: &mut Engine, _this: Ptr, group: Ptr) -> bool {
    const FLANK_UPDATE_DISTANCE: u32 = 0x0105_0b98;
    const FRAME_BYTES: u32 = 0x10;
    let mut still_flanking = false;
    let count = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(group))
    );
    for index in 0..count {
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_a340,
            crate::ai::combat_roster::member_strategy(
                e,
                crate::word_as(group),
                crate::word_as(index)
            )
        ) != 1
        {
            continue;
        }
        let actor = engine_core::typed_call!(
            super::FAMILY,
            0x0090_3600,
            super::methods::highprocess_query_offset(
                e,
                crate::word_as(group),
                crate::word_as(index)
            )
        );
        let distance = engine_core::x87::x87_quiet_bits(e.mem.u32(FLANK_UPDATE_DISTANCE));
        let passed = e.with_stack(FRAME_BYTES, |e, point| {
            let position = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5650,
                crate::cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    crate::word_as(actor),
                    crate::word_as(point)
                )
            )
            .addr();
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x0098_9700, crate::ai::combat_behavior::combat_group_find_target_near_location(e, crate::word_as(group), crate::word_as(position), crate::word_as(distance), crate::word_as(0u32)); words group, position, distance, 0u32))
                .u32()
        });
        if passed != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_a390,
                crate::ai::combat_roster::set_member_strategy(
                    e,
                    crate::word_as(group),
                    crate::word_as(index),
                    crate::word_as(0u32)
                )
            );
        } else {
            still_flanking = true;
        }
    }
    still_flanking
}

// Typed from 00990bd0
pub fn combat_group_strategy_fall_back_execute(e: &mut Engine, _this: Ptr, group: Ptr, _data: Ptr) {
    const ARGUMENT: u32 = 2;
    const FIELD_1: u32 = 1;
    let mut index = 0u32;
    while index
        < engine_core::typed_call!(
            super::FAMILY,
            0x0099_0890,
            super::methods::bs_simple_array_get_offset(e, crate::word_as(group))
        )
    {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_a390,
            crate::ai::combat_roster::set_member_strategy(
                e,
                crate::word_as(group),
                crate::word_as(index),
                crate::word_as(ARGUMENT)
            )
        );
        index += FIELD_1;
    }
}

// Typed from 00990cb0
pub fn combat_group_strategy_ambush_execute(e: &mut Engine, _this: Ptr, group: Ptr, _data: Ptr) {
    const ARGUMENT: u32 = 2;
    const ARGUMENT_2: u32 = 3;
    const FIELD_1: u32 = 1;
    let half = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(group))
    ) >> 1;
    for index in 0..half {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_a390,
            crate::ai::combat_roster::set_member_strategy(
                e,
                crate::word_as(group),
                crate::word_as(index),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let mut index = half;
    while index
        < engine_core::typed_call!(
            super::FAMILY,
            0x0099_0890,
            super::methods::bs_simple_array_get_offset(e, crate::word_as(group))
        )
    {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_a390,
            crate::ai::combat_roster::set_member_strategy(
                e,
                crate::word_as(group),
                crate::word_as(index),
                crate::word_as(ARGUMENT_2)
            )
        );
        index += FIELD_1;
    }
}

// Typed from 00990e70
pub fn combat_group_strategy_advance_execute(e: &mut Engine, _this: Ptr, group: Ptr, data: Ptr) {
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 4;
    const FIELD_1: i32 = 1;
    let mut index = 0i32;
    while index
        < i32::from_ne_bytes(
            engine_core::typed_call!(
                super::FAMILY,
                0x0099_0890,
                super::methods::bs_simple_array_get_offset(e, crate::word_as(data))
            )
            .to_ne_bytes(),
        )
    {
        let entry = e
            .call(
                0x0099_0aa0,
                &args![data, u32::from_ne_bytes(index.to_ne_bytes())],
            )
            .u32();
        let member = e.mem.u32(entry + FIELD_4);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_a390,
            crate::ai::combat_roster::set_member_strategy(
                e,
                crate::word_as(group),
                crate::word_as(member),
                crate::word_as(ARGUMENT)
            )
        );
        index += FIELD_1;
    }
}

// Typed from 00992530
pub fn combat_manager_get_want_to_help_group(
    e: &mut Engine,
    _this: Ptr,
    helper: Ptr,
    other: Ptr,
) -> bool {
    const SLOT: u32 = 0x3f8;
    const FRAME_BYTES: u32 = 4;
    if !engine_core::typed_call!(
        super::FAMILY,
        0x008b_0970,
        super::actor_reactions::should_help(e, crate::word_as(helper), crate::word_as(other))
    ) {
        return false;
    }
    if helper.is_null() || other.is_null() {
        return true;
    }
    let group = e.vcall(other.addr(), SLOT, &args![]).u32();
    if group == 0 {
        return true;
    }
    let targets = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_4320,
        crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(group))
    );
    let mut i = 0u32;
    while i < targets {
        let target = engine_core::typed_call!(
            super::FAMILY,
            0x0096_8630,
            super::playercharacter_p4::fn_00968630(e, crate::word_as(group), crate::word_as(i))
        );
        if engine_core::typed_call!(
            super::FAMILY,
            0x008b_0970,
            super::actor_reactions::should_help(e, crate::word_as(helper), crate::word_as(target))
        ) {
            return false;
        }
        i = i.wrapping_add(1);
    }
    let members = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(group))
    );
    let mut i = 0u32;
    while i < members {
        let member = engine_core::typed_call!(
            super::FAMILY,
            0x0090_3600,
            super::methods::highprocess_query_offset(e, crate::word_as(group), crate::word_as(i))
        );
        let attacks = e.with_stack(FRAME_BYTES, |e, word| {
            engine_core::typed_call!(super::FAMILY, 0x008b_06d0, super::actor_reactions::should_attack_actor(e, crate::word_as(helper), crate::word_as(member), false, crate::word_as(word), false); words helper, member, 0u32, word, 0u32)
        });
        if attacks {
            return false;
        }
        i = i.wrapping_add(1);
    }
    true
}

// Typed from 00992640
pub fn combatmanager_test_group_target_count(
    e: &mut Engine,
    this: Ptr,
    helper: Ptr,
    actor: Ptr,
) -> bool {
    const SLOT: u32 = 0x3f8;
    let group = e.vcall(actor.addr(), SLOT, &args![]).u32();
    if group == 0 {
        return false;
    }
    let targets = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_4320,
        crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(group))
    );
    let mut i = 0u32;
    while i < targets {
        let target = engine_core::typed_call!(
            super::FAMILY,
            0x0096_8630,
            super::playercharacter_p4::fn_00968630(e, crate::word_as(group), crate::word_as(i))
        );
        if engine_core::typed_call!(
            super::FAMILY,
            0x0099_2530,
            combat_manager_get_want_to_help_group(
                e,
                crate::word_as(this),
                crate::word_as(helper),
                crate::word_as(Ptr::<()>::new(target))
            ); inline)
        {
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}

// Typed from 009929e0
pub fn combatmanager_invoke_frame_bytes(e: &mut Engine, this: Ptr, actor: Ptr) {
    const FRAME_BYTES: u32 = 8;
    const STEP: u32 = 0x10;
    let me = this.addr();
    let found = e.with_stack(FRAME_BYTES, |e, value| {
        let map = Ptr::<()>::new(e.mem.u32(me.wrapping_add(STEP)));
        e.inline_helper()
            .call(0x0099_3a00, &engine_core::args![map, actor.addr(), value])
            .bool()
    });
    if !found {
        let map = Ptr::<()>::new(e.mem.u32(me.wrapping_add(STEP)));
        e.inline_helper().call(
            0x0084_4310,
            &engine_core::args![map, actor.addr(), 0u32, 0u32],
        );
    }
}

// Typed from 00995830
pub fn combatplanner_invoke_object_pointer(e: &mut Engine, _this: Ptr) {
    const OBJECT_POINTER: u32 = 0x011f_1958;
    loop {
        let owner = e.mem.u32(OBJECT_POINTER);
        let object = engine_core::typed_call!(
            super::FAMILY,
            0x0096_11e0,
            super::actor_frame::word_at_18(e, crate::word_as(owner))
        );
        if !engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0099_5870,
            crate::dispatch::forward::combatplanner_forward_to_member(
                e,
                crate::word_as(Ptr::<()>::new(object))
            )
        ) {
            break;
        }
        let owner = e.mem.u32(OBJECT_POINTER);
        let object = engine_core::typed_call!(
            super::FAMILY,
            0x0096_11e0,
            super::actor_frame::word_at_18(e, crate::word_as(owner))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0099_5890,
            crate::dispatch::forward::combatplanner_forward_to_member_2(
                e,
                crate::word_as(Ptr::<()>::new(object))
            )
        );
    }
}

// Typed from 009958b0
pub fn combatplanner_clear(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_8: u32 = 8;
    const FIELD_60: u32 = 0x60;
    const FIELD_B8: u32 = 0xb8;
    const ARGUMENT: u32 = 0x58;
    let me = this.addr();
    e.mem.set_u32(me, 0);
    for offset in [FIELD_8, FIELD_60, FIELD_B8] {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(me.wrapping_add(offset)),
                crate::word_as(0u32),
                crate::word_as(ARGUMENT)
            )
        );
    }
    this
}

// Typed from 00997aa0
pub fn combat_state_destruct(e: &mut Engine, this: Ptr) {
    const COUNT: u32 = 5;
    const ARGUMENT: u32 = 0x224;
    const ARGUMENT_2: u32 = 0x174;
    const ARGUMENT_3: u32 = 0x164;
    const ARGUMENT_4: u32 = 0x128;
    const ARGUMENT_5: u32 = 0xec;
    const ARGUMENT_6: u32 = 0x24;
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_a2a0,
        super::operations::combatstate_call_member_fill_bytes(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_03d0,
        crate::ai::combat_decisions::combat_state_clear_cover_location(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    ; words this, 0u32);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_0470,
        crate::ai::combat_decisions::combat_state_clear_secondary_cover_location(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    ; words this, 0u32);
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_0680,
        super::lifecycle::combatstate_update_operator_delete(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_0a40,
        super::lifecycle::combatstate_update_operator_delete_2(e, crate::word_as(this))
    );
    for index in 0..COUNT {
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_1340,
            super::components::combatcontroller_update_operator_delete(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        );
    }
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_bf90,
        crate::pathing::path_holders::holder_drop(
            e,
            crate::word_as(this.addr().wrapping_add(ARGUMENT))
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_35f0,
        super::lifecycle::bs_simple_array_destruct_10(
            e,
            crate::word_as(this.addr().wrapping_add(ARGUMENT_2))
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_3460,
        super::lifecycle::bs_simple_array_destruct_9(
            e,
            crate::word_as(this.addr().wrapping_add(ARGUMENT_3))
        )
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_4d00,
        crate::pathing::covered_move::search_info_dtor(
            e,
            crate::word_as(this.addr().wrapping_add(ARGUMENT_4))
        )
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_4d00,
        crate::pathing::covered_move::search_info_dtor(
            e,
            crate::word_as(this.addr().wrapping_add(ARGUMENT_5))
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_3410,
        super::lifecycle::bs_simple_array_destruct_8(
            e,
            crate::word_as(this.addr().wrapping_add(ARGUMENT_6))
        )
    );
}

// Typed from 0099a8d0
pub fn combatstate_invoke_p_cover_location(e: &mut Engine, this: Ptr) {
    const P_COVER_LOCATION: u32 = 0xe4;
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const P_COMBAT_LOCATION: u32 = 0x18c;
    let target = component_target(e, this);
    if (e.mem.u32(this.byte_add(P_COVER_LOCATION).addr()) != 0) && (target != 0) {
        let safe = e.with_stack(FRAME_BYTES, |e, scratch| {
            let cover = e.mem.u32(this.byte_add(P_COVER_LOCATION).addr());
            let point = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005c_3420,
                crate::scripts::quest_commands::copy_position_words(
                    e,
                    crate::word_as(cover + FIELD_14),
                    crate::word_as(scratch)
                )
            ))
            .ptr::<()>()
            .addr();
            let cover = e.mem.u32(this.byte_add(P_COVER_LOCATION).addr());
            engine_core::typed_call!(
                super::FAMILY,
                0x0099_ccd0,
                super::combat_decisions::cover_safe(
                    e,
                    crate::word_as(this),
                    crate::word_as(cover + FIELD_14),
                    crate::word_as(point),
                    crate::word_as(target),
                    0
                )
            )
        });
        if !(safe
            && (engine_core::typed_call!(
                super::FAMILY,
                0x0097_fb20,
                super::fields::combatcontroller_read_u8_at_71(e, crate::word_as(this))
            ) != 0))
        {
            let cover = e.mem.u32(this.byte_add(P_COVER_LOCATION).addr());
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_07b0, crate::cell_refs::fields::tesland_write_u8(e, crate::word_as(cover), 1u8); words cover, 1u32);
        }
    }
    if e.mem.u32(this.byte_add(P_COMBAT_LOCATION).addr()) != 0 {
        let location = e.mem.u32(this.byte_add(P_COMBAT_LOCATION).addr());
        let kind = e.mem.u32(location + FIELD_14);
        if (kind == 0) || (e.mem.u32(location + FIELD_14) == 1) {
            engine_core::typed_call!(
                super::FAMILY,
                0x009a_0680,
                super::lifecycle::combatstate_update_operator_delete(e, crate::word_as(this))
            );
        }
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0099_9100,
        crate::dispatch::forward::combatstate_forward_2(e, crate::word_as(this))
    );
    e.inline_helper().call(0x0099_93c0, &args![this]);
}

// Typed from 009a2bf0
pub fn combatstate_invoke_world_location_save(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 4;
    const P_REF: u32 = 0x10;
    let me = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7b70,
        crate::forms::lifecycle::bgs_world_location_save_game(
            e,
            crate::word_as(me),
            crate::word_as(buffer)
        )
    );
    for off in [FIELD_14, FIELD_18, FIELD_1C] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(me + off),
                crate::word_as(ARGUMENT),
                0u32
            )
        );
    }
    let reference = e.mem.u32(this.byte_add(P_REF).addr());
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(reference), 0u32)
    );
}

// Typed from 009a2c60
pub fn combatstate_invoke_world_location_load(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 4;
    const FIELD_10: u32 = 0x10;
    let me = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7ba0,
        crate::forms::operations::bgs_world_location_load_game(
            e,
            crate::word_as(me),
            crate::word_as(buffer)
        )
    );
    for off in [FIELD_14, FIELD_18, FIELD_1C] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(me + off),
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
            crate::word_as(me + FIELD_10)
        )
    );
}

// Typed from 009a2f50
pub fn combat_cover_search_info_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const ARGUMENT: u32 = 0xc;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const ARGUMENT_2: u32 = 4;
    const FIELD_38: u32 = 0x38;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_1C: u32 = 0x1c;
    const STEP: u32 = 0x20;
    const SLOT: u32 = 0;
    let me = this.addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me),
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
            crate::word_as(me.wrapping_add(FIELD_C)),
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
            crate::word_as(me.wrapping_add(FIELD_18)),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me.wrapping_add(FIELD_38)),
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
            crate::word_as(me.wrapping_add(FIELD_30)),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(me.wrapping_add(FIELD_34)),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f90,
        crate::ai::combat_procedures::combat_time_stamp_save_game(
            e,
            crate::word_as(me.wrapping_add(FIELD_1C)),
            crate::word_as(buffer)
        )
    );
    let array = me.wrapping_add(STEP);
    let count = if array == 0 {
        0u32
    } else {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, array)
        )
    };
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5f60,
        crate::save::savegame_buffer::save_variable_sized_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count)
        )
    );
    for index in 0..count {
        let location = e
            .call(0x009a_3280, &args![Ptr::<()>::new(array), index])
            .u32();
        e.vcall(location, SLOT, &args![buffer]);
    }
}

// Typed from 009a3050
pub fn combat_cover_search_info_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const ARGUMENT: u32 = 0xc;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const ARGUMENT_2: u32 = 4;
    const FIELD_38: u32 = 0x38;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const SLOT: u32 = 4;
    let me = this.addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_C),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_18),
            crate::word_as(ARGUMENT_2)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_38),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_30),
            crate::word_as(ARGUMENT_2)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me + FIELD_34),
            crate::word_as(ARGUMENT_2)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5ff0,
        crate::ai::combat_procedures::combat_time_stamp_load_game(
            e,
            crate::word_as(me + FIELD_1C),
            crate::word_as(buffer)
        )
    );
    let count = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    e.inline_helper().call(
        0x009a_32a0,
        &args![Ptr::<()>::new(me + FIELD_20), count, 1u8],
    );
    for index in 0..count {
        let location = e
            .call(0x009a_3280, &args![Ptr::<()>::new(me + FIELD_20), index])
            .u32();
        e.vcall(location, SLOT, &args![buffer]);
    }
}

// Typed from 009a3780
pub fn pathing_cover_location_invoke_element_target(e: &mut Engine, this: Ptr, other: Ptr) {
    const I_SIZE: u32 = 8;
    const STRIDE: u32 = 0x54;
    const P_BUFFER: u32 = 4;
    const FIELD_1: u32 = 1;
    let count = e.mem.u32(this.byte_add(I_SIZE).addr());
    e.inline_helper()
        .call(0x009a_32a0, &args![other, count, 1u8]);
    let mut index = 0u32;
    while index < e.mem.u32(this.byte_add(I_SIZE).addr()) {
        let source = index
            .wrapping_mul(STRIDE)
            .wrapping_add(e.mem.u32(this.byte_add(P_BUFFER).addr()));
        let element = engine_core::typed_call!(
            super::FAMILY,
            0x0090_52c0,
            super::methods::highprocess_get_offset(e, crate::word_as(other), crate::word_as(index))
        )
        .addr();
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_4430,
            crate::pathing::cover_request::cover_location_assign(
                e,
                crate::word_as(element),
                crate::word_as(source)
            )
        );
        index += FIELD_1;
    }
}

// Typed from 009a3950
pub fn invoke_place_block(e: &mut Engine, _this: Ptr, buffer: u32, count: u32) {
    const STRIDE: u32 = 8;
    const ARGUMENT: u32 = 8;
    let mut index = 0u32;
    while index < count {
        let item = buffer.wrapping_add(index.wrapping_mul(STRIDE));
        let placed = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_6da0,
            crate::pathing::placement_new::placement_new(
                e,
                crate::word_as(ARGUMENT),
                crate::word_as(item)
            )
        );
        if placed != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x009a_3d90,
                super::lifecycle::query_clear_float(e, crate::word_as(placed))
            );
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 009a3a80
pub fn invoke_place_block_2(e: &mut Engine, _this: Ptr, buffer: u32, count: u32) {
    const STRIDE: u32 = 0x14;
    const ARGUMENT: u32 = 0x14;
    let mut index = 0u32;
    while index < count {
        let item = index.wrapping_mul(STRIDE).wrapping_add(buffer);
        let placed = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_6da0,
            crate::pathing::placement_new::placement_new(
                e,
                crate::word_as(ARGUMENT),
                crate::word_as(item)
            )
        );
        if placed != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x0098_fda0,
                super::lifecycle::construct_5(e, crate::word_as(placed))
            );
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 009a3c50
pub fn update_move_items(e: &mut Engine, this: Ptr, capacity: u32, count: u32) {
    const P_BUFFER: u32 = 4;
    const SLOT: u32 = 4;
    const I_RESERVED_SIZE: u32 = 0xc;
    const SLOT_2: u32 = 0xc;
    let this_word = this.addr();
    if e.mem.u32(this.byte_add(P_BUFFER).addr()) == 0 {
        let buffer = e.vcall(this_word, SLOT, &args![capacity]).u32();
        e.mem.set_u32(this.byte_add(P_BUFFER).addr(), buffer);
        e.mem
            .set_u32(this.byte_add(I_RESERVED_SIZE).addr(), capacity);
    } else {
        if count == e.mem.u32(this.byte_add(I_RESERVED_SIZE).addr()) {
            let old = e.mem.u32(this.byte_add(P_BUFFER).addr());
            let buffer = e.vcall(this_word, SLOT_2, &args![old, capacity]).u32();
            e.mem.set_u32(this.byte_add(P_BUFFER).addr(), buffer);
        } else {
            let buffer = e.vcall(this_word, SLOT, &args![capacity]).u32();
            let old = e.mem.u32(this.byte_add(P_BUFFER).addr());
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009a_3b20,
                crate::ai::run_009a3a80::fn_009a3b20(
                    e,
                    crate::word_as(this),
                    crate::word_as(buffer),
                    crate::word_as(old),
                    crate::word_as(count)
                )
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_8500,
                crate::pathing::search::free_data(e, crate::word_as(this))
            );
            e.mem.set_u32(this.byte_add(P_BUFFER).addr(), buffer);
        }
    }
}

// Typed from 009a3fe0
pub fn combat_target_map_add_target_attacker(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    attacker: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 0x2b;
    const TARGET_MAP_SOURCE_FILE: u32 = 0x0108_e208;
    const ARGUMENT_2: u32 = 0x7c;
    const ARGUMENT_3: u32 = 0x14;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let guard = frame.addr();
        let found = frame.addr() + FIELD_4;
        let attacker_slot = frame.addr() + FIELD_8;
        e.mem.set_u32(attacker_slot, attacker);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(ARGUMENT), 1u8, crate::word_as(TARGET_MAP_SOURCE_FILE), crate::word_as(ARGUMENT_2)); words guard, ARGUMENT, 1u32, TARGET_MAP_SOURCE_FILE, ARGUMENT_2);
        e.mem.set_u32(found, 0);
        if !(engine_core::typed_call!(crate::dispatch::FAMILY, 0x0085_3130, crate::dispatch::refs::map_lookup(e, crate::word_as(this), crate::word_as(target), crate::word_as(found))) != 0) {
            let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_3))).addr();
            let data = if block != 0 {
                engine_core::typed_call!(super::FAMILY, 0x009a_40c0, super::operations::combat_target_data_construct(e, crate::word_as(Ptr::<()>::new(block)))).addr()
            } else {
                0u32
            };
            e.mem.set_u32(found, data);
            engine_core::typed_call!(crate::save::FAMILY, 0x0084_4700, crate::save::refs::set_at(e, crate::word_as(this), crate::word_as(target), crate::word_as(data)));
        }
        let data = e.mem.u32(found);
        engine_core::typed_call!(super::FAMILY, 0x007c_b2e0, super::components::hitdata_update_array_reserve_slot(e, crate::word_as(data), crate::word_as(attacker_slot)));
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
}

// Typed from 009aa2b0
pub fn update_operator_new(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    const ARGUMENT: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let entry = if block != 0 {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x004b_0680,
            crate::animation::anim_note_receiver::construct_type(
                e,
                crate::word_as(block),
                crate::word_as(a),
                crate::word_as(b)
            )
        )
        .addr()
    } else {
        0u32
    };
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), entry);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::highprocess_update_operator_new(
                e,
                crate::word_as(this),
                crate::word_as(slot)
            )
        );
    });
}

// Typed from 009ab970
pub fn continuousbeamprojectile_initialize_count(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const COUNT: u32 = 3;
    const VALUE: u32 = 0xd30;
    const VALUE_2: u32 = 4;
    for word in 0..COUNT {
        let value = e.mem.u32(this.addr().wrapping_add(VALUE + VALUE_2 * word));
        e.mem
            .set_u32(out.addr().wrapping_add(VALUE_2 * word), value);
    }
    out
}

// Typed from 009abf30
pub fn explosion_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x0108_ee04;
    const FIELD_18: u32 = 0x18;
    const RECORD_2: u32 = 0x0108_edf8;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_A4: u32 = 0xa4;
    const FIELD_AC: u32 = 0xac;
    const FIELD_B8: u32 = 0xb8;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_D0: u32 = 0xd0;
    const FIELD_E8: u32 = 0xe8;
    const FIELD_F4: u32 = 0xf4;
    const FIELD_68: u32 = 0x68;
    const FIELD_E4: u32 = 0xe4;
    const FIELD_88: u32 = 0x88;
    const FIELD_8C: u32 = 0x8c;
    const FIELD_90: u32 = 0x90;
    const FIELD_94: u32 = 0x94;
    const FIELD_98: u32 = 0x98;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_C8: u32 = 0xc8;
    const FIELD_CC: u32 = 0xcc;
    const FIELD_E0: u32 = 0xe0;
    const FIRST: u32 = 0xd4;
    const COUNT: u32 = 0xd9;
    const FIELD_DC: u32 = 0xdc;
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const RECORD_3: u32 = 0x011f_426c;
    const GLOBAL: u32 = 0x0101_2054;
    const FIELD_100: u32 = 0x100;
    engine_core::typed_call!(
        super::FAMILY,
        0x0092_eb50,
        super::mobile_object::constructor(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), RECORD);
    e.mem.set_u32(this.addr() + FIELD_18, RECORD_2);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + FIELD_A0),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_a2d0,
        super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.addr() + FIELD_A4))
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(this.addr() + FIELD_AC))
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(this.addr() + FIELD_B8))
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + FIELD_C4),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f730,
        crate::extra_data::arrays::actor_cause_handle_new(
            e,
            crate::word_as(this.addr() + FIELD_D0),
            0u32
        )
    );
    for offset in [FIELD_E8, FIELD_F4] {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, this.addr() + offset)
        );
    }
    for offset in [
        FIELD_68, FIELD_E4, FIELD_88, FIELD_8C, FIELD_90, FIELD_94, FIELD_98,
    ] {
        e.mem.set_u32(this.addr() + offset, 0);
    }
    e.mem.set_f32(this.addr() + FIELD_9C, 1.0f32);
    for offset in [FIELD_A0, FIELD_C4] {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(this.addr() + offset),
                engine_core::Ptr::new(0)
            )
        );
    }
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f780,
        crate::extra_data::arrays::actor_cause_assign(
            e,
            crate::word_as(this.addr() + FIELD_D0),
            0u32
        )
    );
    for offset in [FIELD_C8, FIELD_CC, FIELD_E0] {
        e.mem.set_u32(this.addr() + offset, 0);
    }
    for offset in FIRST..=COUNT {
        e.mem.set_u8(this.addr() + offset, 0);
    }
    e.mem.set_u32(this.addr() + FIELD_DC, 0);
    for offset in [FIELD_E8, FIELD_F4] {
        for component in [FIELD_0, FIELD_4, FIELD_8] {
            let bits = e.mem.u32(RECORD_3 + component);
            e.mem.set_u32((this.addr() + offset) + component, bits);
        }
    }
    let damage = e.mem.f32(GLOBAL);
    e.mem.set_f32(this.addr() + FIELD_100, damage);
    this
}

// Typed from 009ae140
pub fn bhk_liquid_action_ctor(e: &mut Engine, this: Ptr, info: Ptr) -> Ptr {
    const RECORD: u32 = 0x0108_f1bc;
    const FIELD_24: u32 = 0x24;
    const FIELD_30: u32 = 0x30;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const RECORD_2: u32 = 0x011f_426c;
    const FIELD_3C: u32 = 0x3c;
    const GLOBAL: u32 = 0x0126_841c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_50c0,
        crate::forms::operations::globalfunc_destruct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), RECORD);
    for offset in [FIELD_24, FIELD_30] {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, this.addr() + offset)
        );
    }
    for offset in [FIELD_10, FIELD_14, FIELD_18, FIELD_1C, FIELD_20] {
        e.mem.set_u32(this.addr() + offset, 0);
    }
    for offset in [FIELD_24, FIELD_30] {
        for component in [FIELD_0, FIELD_4, FIELD_8] {
            let bits = e.mem.u32(RECORD_2 + component);
            e.mem.set_u32((this.addr() + offset) + component, bits);
        }
    }
    e.mem.set_u8(this.addr() + FIELD_3C, 1);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_d520,
        crate::havok::world_shapes::bhk_liquid_action_init(
            e,
            crate::word_as(this),
            crate::word_as(info)
        )
    );
    let count = e.mem.u32(GLOBAL).wrapping_add(1);
    e.mem.set_u32(GLOBAL, count);
    this
}

// Typed from 009ae4d0
pub fn explosion_query_frame_bytes(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const FRAME_BYTES: u32 = 0xc;
    const COUNT: u32 = 3;
    const STRIDE: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, row| {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, row)
        );
        for index in 0..COUNT {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_9f50,
                crate::cell_refs::reference_updates::multibound_matrix_get_axis(
                    e,
                    crate::word_as(source),
                    crate::word_as(index),
                    crate::word_as(row)
                )
            );
            engine_core::typed_call!(
                super::FAMILY,
                0x009a_e540,
                explosion_initialize_offset(
                    e,
                    crate::word_as(Ptr::<()>::new(this.addr() + index * STRIDE)),
                    crate::word_as(row)
                ); inline);
        }
    });
    this
}

// Typed from 009ae540
pub fn explosion_initialize_offset(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x7f80_0000;
    const LIMIT: u32 = 0x7f80_0000;
    const MASK_2: u32 = 0x007f_ffff;
    const MASK_3: u32 = 0x0040_0000;
    const FIELD_C: u32 = 0xc;
    for offset in [FIELD_0, FIELD_4, FIELD_8] {
        let bits = e.mem.u32(source.addr() + offset);
        let bits = if ((bits & MASK) == LIMIT) && ((bits & MASK_2) != 0) {
            bits | MASK_3
        } else {
            bits
        };
        e.mem.set_u32(this.addr() + offset, bits);
    }
    e.mem.set_f32(this.addr() + FIELD_C, 0.0f32);
    this
}

// Typed from 009b0bf0
pub fn explosion_invoke_frame_bytes(e: &mut Engine, this: Ptr, vector: Ptr) {
    const FRAME_BYTES: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, converted| {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, converted)
        );
        let result = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(
                e,
                crate::word_as(converted),
                crate::word_as(vector)
            )
        ))
        .ptr::<()>();
        engine_core::typed_call!(
            super::FAMILY,
            0x009b_0c50,
            super::methods::explosion_invoke_in_order(
                e,
                crate::word_as(this),
                crate::word_as(result)
            )
        );
    });
}

// Typed from 009b0c90
pub fn explosion_invoke_frame_bytes_2(e: &mut Engine, this: Ptr, vector: Ptr) {
    const FRAME_BYTES: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, converted| {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, converted)
        );
        let result = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(
                e,
                crate::word_as(converted),
                crate::word_as(vector)
            )
        ))
        .ptr::<()>();
        engine_core::typed_call!(
            super::FAMILY,
            0x009b_0cf0,
            super::operations::explosion_invoke_in_order(
                e,
                crate::word_as(this),
                crate::word_as(result)
            )
        );
    });
}

// Typed from 009b0f40
pub fn explosion_initialize(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_8: u32 = 8;
    const FIRST: u32 = 4;
    const COUNT: u32 = 6;
    engine_core::typed_call!(
        super::FAMILY,
        0x0096_a2d0,
        super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.addr() + FIELD_8))
    );
    e.mem.set_u32(this.addr(), 0);
    for offset in FIRST..=COUNT {
        e.mem.set_u8(this.addr() + offset, 0);
    }
    this
}

// Typed from 009b11c0
pub fn explosion_stop_sounds(e: &mut Engine, this: Ptr) {
    const FIELD_AC: u32 = 0xac;
    const FIELD_B8: u32 = 0xb8;
    for offset in [FIELD_AC, FIELD_B8] {
        let handle = this.addr() + offset;
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8ce0,
            crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
        ))
        .bool()
        {
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_88f0,
                crate::bs_audio::handle::stop(e, crate::word_as(handle))
            );
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8ce0,
                crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
            ))
            .bool()
            {
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8d10,
                    crate::bs_audio::handle::release(e, crate::word_as(handle))
                );
            }
        }
    }
}

// Typed from 009b25b0
pub fn explosion_update_offset(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FIELD_C8: u32 = 0xc8;
    const FIELD_CC: u32 = 0xcc;
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_41cc;
    const FIELD_DC: u32 = 0xdc;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const SLOT: u32 = 0x304;
    e.call(0x0093_2b70, &args![this, buffer]);
    for offset in [FIELD_C8, FIELD_CC] {
        let unresolved = e.mem.u32(this.addr() + offset);
        let resolved = if unresolved == 0 {
            0u32
        } else {
            let form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(unresolved))
            );
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    0u32,
                    crate::word_as(RECORD),
                    crate::word_as(RECORD_2),
                    0u32
                )
            )
        };
        e.mem.set_u32(this.addr() + offset, resolved);
    }
    let actor_cause = e.mem.u32(this.addr() + FIELD_DC);
    if actor_cause != 0 {
        let magic_item = e.mem.u32(actor_cause + FIELD_18);
        let magic_item = if magic_item == 0 {
            0u32
        } else {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_a250,
                crate::magic::effect_processing::magic_item_get_magic_item_by_numeric_id(
                    e,
                    crate::word_as(magic_item)
                )
            )
        };
        e.mem.set_u32(actor_cause + FIELD_18, magic_item);
        let magic_target = e.mem.u32(actor_cause + FIELD_1C);
        let magic_target = if magic_target == 0 {
            0u32
        } else {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0082_5550,
                crate::magic::magic_target::target_by_form_id(e, crate::word_as(magic_target))
            )
        };
        e.mem.set_u32(actor_cause + FIELD_1C, magic_target);
        let form = e.mem.u32(actor_cause + FIELD_20);
        let form = if form == 0 {
            0u32
        } else {
            let form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(form))
            );
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    0u32,
                    crate::word_as(RECORD),
                    crate::word_as(RECORD_2),
                    0u32
                )
            )
        };
        e.mem.set_u32(actor_cause + FIELD_20, form);
    }
    if engine_core::typed_call!(
        super::FAMILY,
        0x009a_d5f0,
        super::actor_step::without_cell(e, crate::word_as(this))
    ) {
        e.vcall(this.addr(), SLOT, &args![]);
    }
}

// Typed from 009b2d30
pub fn explosion_release(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    e.with_stack(1, |e, result| {
        let flag = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x009b_2dd0,
            super::methods::explosion_query_offset_2(
                e,
                crate::word_as(this),
                crate::word_as(result)
            )
        ))
        .ptr::<()>();
        if !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_09f0,
            crate::cell_refs::fields::tesobjectrefr_read_i8(e, crate::word_as(flag))
        ) {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0062_6870,
                crate::havok::bodies::clear_count(e, crate::word_as(this))
            );
        }
    });
    let allocation = e.mem.u32(this.addr() + FIELD_C);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_0b60,
        crate::forms::run_005e::hand_block_to_router(e, crate::word_as(allocation))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_1b60,
        crate::havok::camera_caster::destroy_hit_container(e, this)
    );
}

// Typed from 009b2e90
pub fn explosion_invoke(e: &mut Engine, records: Ptr, count: i32, state: u8) {
    if count > 1 {
        e.inline_helper()
            .call(0x009b_2ed0, &args![records, 0i32, count - 1, state]);
    }
}

// Typed from 009b3080
pub fn explosion_test_in_order(e: &mut Engine, _this: Ptr, left: Ptr, right: Ptr) -> bool {
    e.with_stack(1, |e, flag| {
        let result = engine_core::typed_call!(
            super::FAMILY,
            0x009b_30b0,
            super::run_009b30b0::compare_slot_3(
                e,
                crate::word_as(left),
                crate::word_as(flag),
                crate::word_as(right)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_09f0,
            crate::cell_refs::fields::tesobjectrefr_read_i8(e, crate::word_as(result))
        )
    })
}

// Typed from 009b4fe0
pub fn hitdata_update_frame_bytes(e: &mut Engine, command: Ptr) -> f32 {
    const FRAME_BYTES: u32 = 0x70;
    const ARGUMENT: u32 = 0x800;
    const ARGUMENT_2: u32 = 0x1000;
    const FIELD_4: u32 = 4;
    const F_HEALTH_DAMAGE: u32 = 0x14;
    if command.is_null() {
        return 0.0f32;
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
        let hit = Ptr::<()>::new(frame.addr());
        engine_core::typed_call!(
            super::FAMILY,
            0x009b_4d90,
            super::operations::hit_data_constructor(e, crate::word_as(hit))
        );
        component_set_flag(e, hit, ARGUMENT, 1);
        component_set_flag(e, hit, ARGUMENT_2, 1);
        let saved = e.mem.u8(command.addr() + FIELD_4);
        e.mem.set_u8(command.addr() + FIELD_4, 1);
        engine_core::typed_call!(
            super::FAMILY,
            0x009b_5050,
            super::operations::hit_data_initialize_hit_data(
                e,
                crate::word_as(hit),
                crate::word_as(command)
            )
        );
        e.mem.set_u8(command.addr() + FIELD_4, saved);
        f32::from_bits(engine_core::x87::x87_quiet_bits(
            e.mem.u32(hit.byte_add(F_HEALTH_DAMAGE).addr()),
        ))
    })
}

// Typed from 009b7010
pub fn hitdata_initialize_count(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    const COUNT: u32 = 3;
    const VALUE: u32 = 0x104;
    const VALUE_2: u32 = 4;
    for word in 0..COUNT {
        let value = e.mem.u32(this.addr().wrapping_add(VALUE + VALUE_2 * word));
        e.mem
            .set_u32(result.addr().wrapping_add(VALUE_2 * word), value);
    }
    result
}

// Typed from 009b7990
pub fn hitdata_update_offset(e: &mut Engine, this: Ptr, result: u32, weight: u32) {
    const FIELD_20: u32 = 0x20;
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    let total = (e.mem.u32(this.addr() + FIELD_20)).wrapping_add(weight);
    e.mem.set_u32(this.addr() + FIELD_20, total);
    e.with_stack(FRAME_BYTES, |e, arguments| {
        e.mem.set_u32(arguments.addr(), result);
        e.mem.set_u32(arguments.addr() + FIELD_4, weight);
        engine_core::typed_call!(
            super::FAMILY,
            0x007c_b2e0,
            super::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(Ptr::<()>::new(this.addr() + FIELD_10)),
                crate::word_as(Ptr::<()>::new(arguments.addr() + FIELD_4))
            )
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x007c_b2e0,
            super::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(Ptr::<()>::new(this.addr())),
                crate::word_as(arguments)
            )
        );
    });
}

// Typed from 009b79d0
pub fn hitdata_test_frame_bytes(e: &mut Engine, this: Ptr, result: u32) -> bool {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, argument| {
        e.mem.set_u32(argument.addr(), result);
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_62f0,
            super::methods::combatplanner_test_find_index(
                e,
                crate::word_as(this),
                crate::word_as(argument)
            )
        )
    })
}

// Typed from 009c71a0
pub fn vats_update_list_append(e: &mut Engine, this: Ptr, command: u32) {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), command);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::highprocess_update_operator_new(
                e,
                crate::word_as(this),
                crate::word_as(slot)
            )
        );
    });
}

// Typed from 009c8e00
pub fn vats_evaluate_command(e: &mut Engine, _unused_0: Ptr, command: Ptr) {
    const B_SUCCESS: u32 = 4;
    const P_TARGET: u32 = 0xc;
    const CURRENT_ACTOR: u32 = 0x011f_21f0;
    const P_HIT_DATA: u32 = 0x14;
    if command.is_null() {
        return;
    }
    let action = e.mem.u32(command.addr());
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0066_dde0,
        crate::forms::actionpoints::action_points_is_attack_action(e, crate::word_as(action))
    ) {
        return;
    }
    if ((e.mem.u8(command.byte_add(B_SUCCESS).addr()) != 0)
        && (!((Ptr::<()>::new(e.mem.u32(command.byte_add(P_TARGET).addr()))).is_null())))
        && (!e.inline_helper().call(0x009c_8ea0, &[]).bool())
    {
        let actor = e.mem.u32(CURRENT_ACTOR);
        let target = Ptr::<()>::new(e.mem.u32(command.byte_add(P_TARGET).addr()));
        let visible = e
            .call(0x0088_b880, &args![actor, 1u32, target, 1u32, 0u32, 0u32])
            .bool();
        if !visible {
            e.mem
                .set_u8(command.byte_add(B_SUCCESS).addr(), u8::from(false));
        }
    }
    let hit_data = Ptr::<()>::new(e.mem.u32(command.byte_add(P_HIT_DATA).addr()));
    if !hit_data.is_null() {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009b_4dc0,
            crate::ai::combat_procedures::hit_data_clear_data(e, crate::word_as(hit_data))
        );
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x009b_5050,
        super::operations::hit_data_initialize_hit_data(
            e,
            crate::word_as(hit_data),
            crate::word_as(command)
        )
    );
}

// Typed from 009cad70
pub fn combat_procedure_activate_object_init_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const STEP: u32 = 0x10;
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_41cc;
    let me = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(buffer))
    );
    let id = e.mem.u32(me.wrapping_add(STEP));
    let reference = if id != 0 {
        let object = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(object),
                0u32,
                crate::word_as(RECORD),
                crate::word_as(RECORD_2),
                0u32
            )
        )
    } else {
        0u32
    };
    e.mem.set_u32(me.wrapping_add(STEP), reference);
    let reference = e.mem.u32(me.wrapping_add(STEP));
    if reference != 0 {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(reference), 1u8); words reference, 1u32);
    }
}

// Typed from 009cb380
pub fn combat_procedure_attack_grenade_check_explosion(
    e: &mut Engine,
    this: Ptr,
    explosion: Ptr,
    point: Ptr,
    time: f32,
) -> bool {
    const STEP: u32 = 4;
    const COMBAT_MANAGER_POINTER: u32 = 0x011f_1958;
    const STEP_2: u32 = 0x34;
    const SETTING: u32 = 0x011c_f8ec;
    const STEP_3: u32 = 0x14;
    let me = this.addr();
    let controller = e.mem.u32(me.wrapping_add(STEP));
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0097_ae90,
        super::fields::combatactions_read_u32_at_bc(e, crate::word_as(controller))
    );
    let controller = e.mem.u32(me.wrapping_add(STEP));
    let state = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(controller))
    )
    .addr();
    let manager = e.mem.u32(COMBAT_MANAGER_POINTER);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_2720,
        crate::ai::combat_decisions::check_explosion(
            e,
            crate::word_as(manager),
            crate::word_as(attacker),
            crate::word_as(explosion),
            crate::word_as(point),
            crate::word_as(engine_core::x87::x87_quiet_bits(time.to_bits()))
        )
    ))
    .bool()
    {
        return true;
    }
    let timer = me.wrapping_add(STEP_2);
    if !engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_fa50,
        crate::ai::process_actions::combatcontroller_get_step(e, crate::word_as(timer))
    ) {
        let delay = component_setting_float(e, SETTING);
        engine_core::typed_call!(
            super::FAMILY,
            0x008d_7f40,
            super::methods::highprocess_update_clock(
                e,
                crate::word_as(timer),
                crate::word_as(delay)
            )
        );
    } else {
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_7f80,
            crate::ai::process_actions::highprocess_test_clock(e, crate::word_as(timer))
        ) {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_2a80,
                crate::cell_refs::fields::modelloader_write_u32_at_78(
                    e,
                    crate::word_as(state),
                    crate::word_as(explosion)
                )
            );
        }
    }
    if e.mem.u8(me.wrapping_add(STEP_3)) != 0 {
        engine_core::typed_call!(super::FAMILY, 0x009c_b440, super::fields::combatprocedureattackgrenade_write_u8_at_73(e, crate::word_as(Ptr::<()>::new(state)), crate::word_as(1u8)); words Ptr::<()>::new(state), 1u8);
        engine_core::typed_call!(
            super::FAMILY,
            0x009c_aae0,
            super::fields::combatprocedureactivateobject_write_u32_at_8(e, crate::word_as(this))
        );
    }
    false
}

// Typed from 009cdf00
pub fn combatprocedureattackmelee_invoke_get_attacker(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 3;
    const FRAME_BYTES: u32 = 0xc;
    const SLOT: u32 = 0x1f4;
    let t = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_f660,
        super::operations::combatprocedureattackmelee_update_empty_hook(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    );
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        super::operations::combat_procedure_get_attacker(e, crate::word_as(t))
    );
    let target = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6e00,
        super::operations::combat_procedure_get_target(e, crate::word_as(t))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_6e20,
        super::operations::combat_procedure_set_move_mode(e, crate::word_as(t), 1u32)
    );
    e.with_stack(FRAME_BYTES, |e, location| {
        let reach = e
            .inline_helper()
            .call(0x009c_e560, &engine_core::args![this])
            .f32();
        let position = e.vcall(target, SLOT, &args![]).u32();
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_68b0,
            super::combat_utilities::facing::compute_face_target_location(
                e,
                crate::word_as(location),
                crate::word_as(attacker),
                crate::word_as(target),
                crate::word_as(position),
                crate::word_as(reach)
            )
        );
        engine_core::typed_call!(super::FAMILY,0x009c_e5b0,super::melee::path_to_melee_point(e,this,location.addr()); inline);
    });
    e.inline_helper().call(0x009c_df80, &args![this]);
}

// Typed from 009cff10
pub fn combatprocedureattackmelee_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const C_CURRENT_UPDATE: u32 = 4;
    const S_RESTRICTED_MOVES: u32 = 8;
    const B_HAS_MOVE_LEFT_ANIM: u32 = 0xa;
    const B_HAS_MOVE_RIGHT_ANIM: u32 = 0xb;
    const B_HAS_MOVE_FORWARD_ANIM: u32 = 0xc;
    const B_HAS_MOVE_BACKWARD_ANIM: u32 = 0xd;
    const COUNT: u32 = 3;
    const DEFAULT_POINT: u32 = 0x011f_426c;
    const STRIDE: u32 = 4;
    const RESTRICTIONS_LOCATION: u32 = 0x10;
    const RESTRICTIONS_UPDATE_TIMER: u32 = 0x1c;
    e.mem.set_u8(this.addr(), u8::from(false));
    e.mem.set_u8(this.byte_add(1).addr(), u8::from(false));
    e.mem.set_u32(this.byte_add(C_CURRENT_UPDATE).addr(), 0);
    e.mem.set_u16(this.byte_add(S_RESTRICTED_MOVES).addr(), 0);
    e.mem
        .set_u8(this.byte_add(B_HAS_MOVE_LEFT_ANIM).addr(), u8::from(false));
    e.mem
        .set_u8(this.byte_add(B_HAS_MOVE_RIGHT_ANIM).addr(), u8::from(false));
    e.mem.set_u8(
        this.byte_add(B_HAS_MOVE_FORWARD_ANIM).addr(),
        u8::from(false),
    );
    e.mem.set_u8(
        this.byte_add(B_HAS_MOVE_BACKWARD_ANIM).addr(),
        u8::from(false),
    );
    for i in 0..COUNT {
        let word = e.mem.u32(DEFAULT_POINT + i * STRIDE);
        e.mem
            .set_u32((this.addr() + RESTRICTIONS_LOCATION) + i * STRIDE, word);
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_6f60,
        super::lifecycle::construct_2(e, crate::word_as(this.addr() + RESTRICTIONS_UPDATE_TIMER))
    );
    this
}

// Typed from 009d0590
pub fn combatprocedureattackmelee_test_pathing_location_from_actor(
    e: &mut Engine,
    _this: Ptr,
    actor: u32,
    point: u32,
) -> bool {
    const FRAME_BYTES: u32 = 0x28;
    e.with_stack(FRAME_BYTES, |e, location| {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_cd70,
            crate::pathing::location::new_from_reference(
                e,
                crate::word_as(location),
                crate::word_as(actor)
            )
        );
        let clear = e
            .call(0x006d_7490, &args![location, point, 0u32, 0u32])
            .bool();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(location))
        );
        clear
    })
}

// Typed from 009d0610
pub fn combat_movement_restrictions_update_timer_expired(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
) {
    const RESTRICTIONS_UPDATE_TIMER: u32 = 0x1c;
    const C_CURRENT_UPDATE: u32 = 4;
    const LIMIT: u32 = 4;
    const SETTING_MELEE_MOVEMENT_RESTRICTIONS_UPDATE_TIME: u32 = 0x011c_ee60;
    let r = this.addr();
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_7f80,
        crate::ai::process_actions::highprocess_test_clock(
            e,
            crate::word_as(r + RESTRICTIONS_UPDATE_TIMER)
        )
    ) || (e.mem.u32(this.byte_add(C_CURRENT_UPDATE).addr()) > 0)
    {
        let direction = e.mem.u32(this.byte_add(C_CURRENT_UPDATE).addr());
        let actor = engine_core::typed_call!(
            super::FAMILY,
            0x0097_ae90,
            super::fields::combatactions_read_u32_at_bc(e, crate::word_as(controller))
        );
        let step = engine_core::typed_call!(super::FAMILY, 0x009c_ff90, super::melee::probe_movement(e, this, actor, direction); inline);
        let current = e.mem.u32(this.byte_add(C_CURRENT_UPDATE).addr());
        e.mem.set_u32(
            this.byte_add(C_CURRENT_UPDATE).addr(),
            step.wrapping_add(current),
        );
    }
    if e.mem.u32(this.byte_add(C_CURRENT_UPDATE).addr()) >= LIMIT {
        e.mem.set_u8(this.addr(), u8::from(false));
        e.mem.set_u32(this.byte_add(C_CURRENT_UPDATE).addr(), 0);
        let time = super::combat_behavior::component_setting_bits(
            e,
            SETTING_MELEE_MOVEMENT_RESTRICTIONS_UPDATE_TIME,
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x008d_7f40,
            super::methods::highprocess_update_clock(
                e,
                crate::word_as(r + RESTRICTIONS_UPDATE_TIMER),
                crate::word_as(engine_core::x87::x87_quiet_bits(time))
            )
        );
    }
}

// Typed from 009d2310
pub fn save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const TARGETED_POINT: u32 = 0x14;
    const ARGUMENT_2: u32 = 0xc;
    const EXPLOSIVE_PROJECTILE_BLOCKED_TIMER: u32 = 0x20;
    const COOLDOWN_TIMER: u32 = 0x30;
    const SUPPRESSIVE_FIRE_TIMER: u32 = 0x40;
    const FIRING_TIMER: u32 = 0x28;
    const FIRE_DELAY_TIMER: u32 = 0x38;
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
            crate::word_as(t + TARGETED_POINT),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    for timer in [
        EXPLOSIVE_PROJECTILE_BLOCKED_TIMER,
        COOLDOWN_TIMER,
        SUPPRESSIVE_FIRE_TIMER,
        FIRING_TIMER,
        FIRE_DELAY_TIMER,
    ] {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_5eb0,
            crate::ai::combat_procedures::combat_timer_save_game(
                e,
                crate::word_as(t + timer),
                crate::word_as(buffer)
            )
        );
    }
}

// Typed from 009d23a0
pub fn load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const TARGETED_POINT: u32 = 0x14;
    const ARGUMENT_2: u32 = 0xc;
    const EXPLOSIVE_PROJECTILE_BLOCKED_TIMER: u32 = 0x20;
    const COOLDOWN_TIMER: u32 = 0x30;
    const SUPPRESSIVE_FIRE_TIMER: u32 = 0x40;
    const FIRING_TIMER: u32 = 0x28;
    const SLOT: u32 = 0;
    const LIMIT: u8 = 0xa;
    const FIRE_DELAY_TIMER: u32 = 0x38;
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
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(t + FIELD_10),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(t + TARGETED_POINT),
            crate::word_as(ARGUMENT_2)
        )
    );
    for timer in [
        EXPLOSIVE_PROJECTILE_BLOCKED_TIMER,
        COOLDOWN_TIMER,
        SUPPRESSIVE_FIRE_TIMER,
        FIRING_TIMER,
    ] {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_5f20,
            crate::ai::combat_procedures::combat_timer_load_game(
                e,
                crate::word_as(t + timer),
                crate::word_as(buffer)
            )
        );
    }
    if e.vcall(buffer, SLOT, &args![]).u8() >= LIMIT {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_5f20,
            crate::ai::combat_procedures::combat_timer_load_game(
                e,
                crate::word_as(t + FIRE_DELAY_TIMER),
                crate::word_as(buffer)
            )
        );
    }
}

// Typed from 009d2440
pub fn construct_4(e: &mut Engine, this: Ptr, cover_location: u32) -> Ptr {
    const VTABLE: u32 = 0x0109_10f4;
    const E_STATE: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const COVER_POSITION: u32 = 0x18;
    const FIRE_POSITION: u32 = 0x24;
    const LOOK_AT_POSITION: u32 = 0x30;
    const WAIT_BEHIND_COVER_TIMER: u32 = 0x3c;
    const WAITING_OUT_OF_COVER_TIMER: u32 = 0x44;
    const FIRING_OUT_OF_COVER_TIMER: u32 = 0x4c;
    const REEVALUATE_COVER_TIMER: u32 = 0x54;
    const HOLDING_GROUND_TIMER: u32 = 0x5c;
    const TARGET_BLOCKED_TIMER: u32 = 0x64;
    let t = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a680,
        super::lifecycle::combat_procedure_construct(e, crate::word_as(t))
    );
    e.mem.set_u32(t, VTABLE);
    e.mem.set_u32(this.byte_add(E_STATE).addr(), 0);
    e.mem.set_u32(t + FIELD_14, cover_location);
    for point in [COVER_POSITION, FIRE_POSITION, LOOK_AT_POSITION] {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, t + point)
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
            0x0090_6f60,
            super::lifecycle::construct_2(e, crate::word_as(t + timer))
        );
    }
    this
}

// Typed from 009d5880
pub fn save_game_2(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 4;
    const HOLDING_TIMER: u32 = 0x20;
    const DODGE_LOS_TIMER: u32 = 0x28;
    const FIELD_30: u32 = 0x30;
    const FIELD_31: u32 = 0x31;
    const FIELD_32: u32 = 0x32;
    const DODGE_START_LOCATION: u32 = 0x34;
    const ARGUMENT_2: u32 = 0xc;
    const DESTINATION: u32 = 0x40;
    const TARGET_OPTIMAL_WORLD_LOCATION: u32 = 0x50;
    const FIELD_33: u32 = 0x33;
    const PATHING_FAILED_TIMESTAMP: u32 = 0x60;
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
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5eb0,
        crate::ai::combat_procedures::combat_timer_save_game(
            e,
            crate::word_as(t + HOLDING_TIMER),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5eb0,
        crate::ai::combat_procedures::combat_timer_save_game(
            e,
            crate::word_as(t + DODGE_LOS_TIMER),
            crate::word_as(buffer)
        )
    );
    for offset in [FIELD_30, FIELD_31, FIELD_32] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(t + offset),
                1u32,
                0u32
            )
        );
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(t + DODGE_START_LOCATION),
            crate::word_as(ARGUMENT_2),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7b70,
        crate::forms::lifecycle::bgs_world_location_save_game(
            e,
            crate::word_as(t + DESTINATION),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7b70,
        crate::forms::lifecycle::bgs_world_location_save_game(
            e,
            crate::word_as(t + TARGET_OPTIMAL_WORLD_LOCATION),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(t + FIELD_33),
            1u32,
            0u32
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f90,
        crate::ai::combat_procedures::combat_time_stamp_save_game(
            e,
            crate::word_as(t + PATHING_FAILED_TIMESTAMP),
            crate::word_as(buffer)
        )
    );
}

// Typed from 009d5990
pub fn load_game_2(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const ARGUMENT: u32 = 4;
    const SLOT: u32 = 0;
    const LIMIT: u8 = 0xe;
    const FIELD_1C: u32 = 0x1c;
    const TEN_THOUSAND_FLOAT: u32 = 0x0102_2958;
    const HOLDING_TIMER: u32 = 0x20;
    const DODGE_LOS_TIMER: u32 = 0x28;
    const FIELD_30: u32 = 0x30;
    const FIELD_31: u32 = 0x31;
    const FIELD_32: u32 = 0x32;
    const DODGE_START_LOCATION: u32 = 0x34;
    const ARGUMENT_2: u32 = 0xc;
    const DESTINATION: u32 = 0x40;
    const TARGET_OPTIMAL_WORLD_LOCATION: u32 = 0x50;
    const LIMIT_2: u8 = 0xa;
    const FIELD_33: u32 = 0x33;
    const PATHING_FAILED_TIMESTAMP: u32 = 0x60;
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
    for offset in [FIELD_10, FIELD_14, FIELD_18] {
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
    if e.vcall(buffer, SLOT, &args![]).u8() >= LIMIT {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(t + FIELD_1C),
                crate::word_as(ARGUMENT)
            )
        );
    } else {
        let absolute = engine_core::x87::x87_quiet_bits(e.mem.u32(TEN_THOUSAND_FLOAT));
        e.mem.set_u32(t + FIELD_1C, absolute);
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f20,
        crate::ai::combat_procedures::combat_timer_load_game(
            e,
            crate::word_as(t + HOLDING_TIMER),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f20,
        crate::ai::combat_procedures::combat_timer_load_game(
            e,
            crate::word_as(t + DODGE_LOS_TIMER),
            crate::word_as(buffer)
        )
    );
    for offset in [FIELD_30, FIELD_31, FIELD_32] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(t + offset),
                1u32
            )
        );
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(t + DODGE_START_LOCATION),
            crate::word_as(ARGUMENT_2)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7ba0,
        crate::forms::operations::bgs_world_location_load_game(
            e,
            crate::word_as(t + DESTINATION),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7ba0,
        crate::forms::operations::bgs_world_location_load_game(
            e,
            crate::word_as(t + TARGET_OPTIMAL_WORLD_LOCATION),
            crate::word_as(buffer)
        )
    );
    if e.vcall(buffer, SLOT, &args![]).u8() >= LIMIT_2 {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(t + FIELD_33),
                1u32
            )
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_5ff0,
            crate::ai::combat_procedures::combat_time_stamp_load_game(
                e,
                crate::word_as(t + PATHING_FAILED_TIMESTAMP),
                crate::word_as(buffer)
            )
        );
    }
}

// Typed from 009d6c00
pub fn shutdown(e: &mut Engine, this: Ptr) {
    const P_COMBAT_CONTROLLER: u32 = 4;
    const E_STATE: u32 = 0x10;
    const LIMIT: u32 = 2;
    const LIMIT_2: u32 = 3;
    const B_RESERVED_SECONDARY_LOCATION: u32 = 0x54;
    let controller = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr()));
    let actor = engine_core::typed_call!(
        super::FAMILY,
        0x0097_ae90,
        super::fields::combatactions_read_u32_at_bc(e, crate::word_as(controller.addr()))
    );
    let state = e.mem.u32(this.byte_add(E_STATE).addr());
    if (state == 1) || (state == LIMIT) {
        if !engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_6f00,
            crate::scene::tree_model::is_instance(e, crate::word_as(this.addr()))
        ) {
            engine_core::typed_call!(
                super::FAMILY,
                0x008b_3ab0,
                super::actor_pathing::stop_moving(e, crate::word_as(actor))
            );
        }
    } else {
        if state == LIMIT_2 {
            engine_core::typed_call!(
                super::FAMILY,
                0x0099_6ea0,
                super::operations::combat_procedure_clear_look_at_target(
                    e,
                    crate::word_as(this.addr())
                )
            );
        }
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_6e40,
        super::operations::combat_procedure_clear_move_mode(e, crate::word_as(this.addr()))
    );
    if e.mem
        .u8(this.byte_add(B_RESERVED_SECONDARY_LOCATION).addr())
        != 0
    {
        let combat_state = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(
                e,
                crate::word_as(controller.addr())
            )
        )
        .addr();
        engine_core::typed_call!(
            super::FAMILY,
            0x009d_6c80,
            super::lifecycle::combat_state_unreserve_cover_location(
                e,
                crate::word_as(combat_state)
            )
        );
    }
}

// Typed from 009d7c80
pub fn create_path(e: &mut Engine, this: Ptr) -> bool {
    const FRAME_BYTES: u32 = 8;
    e.with_stack(FRAME_BYTES, |e, avoid| {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_37b0,
            crate::pathing::smoother_pov::holder_new(e, crate::word_as(avoid.addr()), 0u32)
        );
        engine_core::typed_call!(super::FAMILY,0x009d_82e0,super::move_ai::build_avoidance(e,this,avoid); inline);
        let result=engine_core::typed_call!(super::FAMILY,0x009d_7d00,super::move_ai::request_path(e,this,avoid); inline);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_37e0,
            crate::pathing::smoother_pov::holder_drop(e, crate::word_as(avoid.addr()))
        );
        result
    })
}

// Typed from 009d8410
pub fn combatproceduremove_update_time_stamp_set(e: &mut Engine, this: u32, value: f32) {
    const FRAME_BYTES: u32 = 4;
    const FIELD_C0: u32 = 0xc0;
    e.with_stack(FRAME_BYTES, |e, stamp| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(stamp.addr()),
                crate::word_as(value)
            )
        );
        let word = e.mem.u32(stamp.addr());
        e.mem.set_u32(this + FIELD_C0, word);
    });
}

// Typed from 009d84b0
pub fn started_planning(e: &mut Engine, this: Ptr) {
    const B_RESERVED_SECONDARY_LOCATION: u32 = 0x54;
    const P_COMBAT_CONTROLLER: u32 = 4;
    if e.mem
        .u8(this.byte_add(B_RESERVED_SECONDARY_LOCATION).addr())
        != 0
    {
        let controller = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr()));
        let combat_state = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(
                e,
                crate::word_as(controller.addr())
            )
        )
        .addr();
        engine_core::typed_call!(
            super::FAMILY,
            0x009d_6c80,
            super::lifecycle::combat_state_unreserve_cover_location(
                e,
                crate::word_as(combat_state)
            )
        );
        e.mem.set_u8(
            this.byte_add(B_RESERVED_SECONDARY_LOCATION).addr(),
            u8::from(false),
        );
    }
}

// Typed from 009d84e0
pub fn finished_planning(e: &mut Engine, this: Ptr) {
    const E_STATE: u32 = 0x10;
    const LIMIT: u32 = 2;
    const LIMIT_2: u32 = 3;
    const P_COMBAT_CONTROLLER: u32 = 4;
    const B_RESERVED_SECONDARY_LOCATION: u32 = 0x54;
    let state = e.mem.u32(this.byte_add(E_STATE).addr());
    if (state == LIMIT) || (state == LIMIT_2) {
        let controller = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr()));
        let combat_state = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(
                e,
                crate::word_as(controller.addr())
            )
        )
        .addr();
        engine_core::typed_call!(
            super::FAMILY,
            0x009d_7c20,
            super::lifecycle::combat_state_reserve_cover_location(e, crate::word_as(combat_state))
        );
        e.mem.set_u8(
            this.byte_add(B_RESERVED_SECONDARY_LOCATION).addr(),
            u8::from(true),
        );
    }
}

// Typed from 009d8880
pub fn save_game_3(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const DESTINATION: u32 = 0x14;
    const CURRENT_DESTINATION: u32 = 0x24;
    const FIELD_34: u32 = 0x34;
    const P_TARGET_REF: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_60: u32 = 0x60;
    const COVERED_MOVE_SEARCH_TIMER: u32 = 0x64;
    const HIDING_TIMER: u32 = 0x40;
    const CHECK_COVER_TIMER: u32 = 0x6c;
    const CHECK_DESTINATION_TIMER: u32 = 0x74;
    const LOOK_AT_POSITION: u32 = 0x48;
    const ARGUMENT_2: u32 = 0xc;
    const FIELD_54: u32 = 0x54;
    const SP_QUEUED_PATHING_REQUEST: u32 = 0x58;
    const B_HAS_QUEUED_PATHING_REQUEST: u32 = 0x5c;
    const FIELD_5C: u32 = 0x5c;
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
        crate::forms::FAMILY,
        0x0052_7b70,
        crate::forms::lifecycle::bgs_world_location_save_game(
            e,
            crate::word_as(t + DESTINATION),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_7b70,
        crate::forms::lifecycle::bgs_world_location_save_game(
            e,
            crate::word_as(t + CURRENT_DESTINATION),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(t + FIELD_34),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    let target = Ptr::<()>::new(e.mem.u32(this.byte_add(P_TARGET_REF).addr()));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(
            e,
            crate::word_as(buffer),
            crate::word_as(target.addr()),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(t + FIELD_3C),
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
            crate::word_as(t + FIELD_60),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5eb0,
        crate::ai::combat_procedures::combat_timer_save_game(
            e,
            crate::word_as(t + COVERED_MOVE_SEARCH_TIMER),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5eb0,
        crate::ai::combat_procedures::combat_timer_save_game(
            e,
            crate::word_as(t + HIDING_TIMER),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5eb0,
        crate::ai::combat_procedures::combat_timer_save_game(
            e,
            crate::word_as(t + CHECK_COVER_TIMER),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5eb0,
        crate::ai::combat_procedures::combat_timer_save_game(
            e,
            crate::word_as(t + CHECK_DESTINATION_TIMER),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(t + LOOK_AT_POSITION),
            crate::word_as(ARGUMENT_2),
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
            1u32,
            0u32
        )
    );
    let queued = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, t + SP_QUEUED_PATHING_REQUEST)
    );
    e.mem.set_u8(
        this.byte_add(B_HAS_QUEUED_PATHING_REQUEST).addr(),
        u8::from(queued != 0),
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(t + FIELD_5C),
            1u32,
            0u32
        )
    );
}

// Typed from 009d8ad0
pub fn init_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    const P_TARGET_REF: u32 = 0x38;
    const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
    const CAST_TARGET_TYPE: u32 = 0x0118_41cc;
    const B_HAS_QUEUED_PATHING_REQUEST: u32 = 0x5c;
    const SP_QUEUED_PATHING_REQUEST: u32 = 0x58;
    let t = this.addr();
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        super::operations::combat_procedure_get_attacker(e, crate::word_as(t))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(t), crate::word_as(argument))
    );
    let form_id = Ptr::<()>::new(e.mem.u32(this.byte_add(P_TARGET_REF).addr()));
    let reference = if form_id.is_null() {
        Ptr::<()>::NULL
    } else {
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, form_id.addr())
        );
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(CAST_SOURCE_TYPE),
                crate::word_as(CAST_TARGET_TYPE),
                0u32
            )
        ))
        .ptr::<()>()
    };
    e.mem
        .set_u32(this.byte_add(P_TARGET_REF).addr(), reference.addr());
    if e.mem.u8(this.byte_add(B_HAS_QUEUED_PATHING_REQUEST).addr()) != 0 {
        let request = engine_core::typed_call!(
            super::FAMILY,
            0x008b_3820,
            super::actor_pathing::current_pathing_request(e, crate::word_as(attacker))
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(t + SP_QUEUED_PATHING_REQUEST),
                crate::word_as(request)
            )
        );
    }
}

// Typed from 009d9f60
pub fn combatproceduresearch_initialize_offset(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const FIELD_F0: u32 = 0xf0;
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    let from = this.addr() + FIELD_F0;
    for k in 0..COUNT {
        let word = e.mem.u32(from + VALUE * k);
        e.mem.set_u32(out.addr() + VALUE * k, word);
    }
    out
}

// Typed from 009da6c0
pub fn combat_procedure_search_init_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const SEARCH_DOOR: u32 = 0x3c;
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const TES_OBJECT_REFR_TYPE: u32 = 0x0118_41cc;
    let me = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(buffer))
    );
    let door = e.mem.u32(me + SEARCH_DOOR);
    let resolved = if door != 0 {
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(door))
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(TES_FORM_TYPE),
                crate::word_as(TES_OBJECT_REFR_TYPE),
                0u32
            )
        )
    } else {
        0u32
    };
    e.mem.set_u32(me + SEARCH_DOOR, resolved);
}

// Typed from 009dabd0
pub fn combat_procedure_use_combat_item_display_debug_text(
    e: &mut Engine,
    this: Ptr,
    printer: Ptr,
    first: u32,
    second: u32,
) {
    const USE_ANIMATING: u32 = 0x14;
    const SLOT: u32 = 0x14;
    const ANIMATING_TEXT: u32 = 0x0102_0fc8;
    const USE_ITEM: u32 = 0x10;
    const SLOT_2: u32 = 0x130;
    const ITEM_FORMAT: u32 = 0x0109_21dc;
    let me = this.addr();
    let p = printer.addr();
    if e.mem.u8(me + USE_ANIMATING) != 0 {
        e.vcall(p, SLOT, &args![first, second, ANIMATING_TEXT]);
    }
    let item = e.mem.u32(me + USE_ITEM);
    if item == 0 {
        return;
    }
    let name = if e.call(0x0047_4cb0, &args![item]).u32() != 0 {
        let item = e.mem.u32(me + USE_ITEM);
        e.vcall(item, SLOT_2, &args![]).u32()
    } else {
        let item = e.mem.u32(me + USE_ITEM);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_2720,
            crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(item))
        )
        .addr()
    };
    let item = e.mem.u32(me + USE_ITEM);
    let id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, item)
    );
    e.vcall(p, SLOT, &args![first, second, ITEM_FORMAT, name, id]);
}

// Typed from 009e1640
pub fn detailedactorpathhandler_update_sin_cos(e: &mut Engine, matrix: Ptr, angle: f32) {
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    let m = matrix.addr();
    e.with_stack(FRAME_BYTES, |e, out| {
        let sine = out;
        let cosine = out.byte_add(FIELD_4);
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_9730,
            crate::sky::precipitation::angle_tables(
                e,
                crate::word_as(engine_core::x87::x87_quiet(angle)),
                crate::word_as(sine),
                crate::word_as(cosine)
            )
        );
        let s = {
            let addr = sine.addr();
            engine_core::x87::x87_quiet(e.mem.f32(addr))
        };
        let c = {
            let addr = cosine.addr();
            engine_core::x87::x87_quiet(e.mem.f32(addr))
        };
        e.mem.set_f32(m, c);
        e.mem.set_f32(m + FIELD_4, s);
        e.mem.set_f32(m + FIELD_8, 0.0f32);
        e.mem.set_f32(m + FIELD_C, -s);
        e.mem.set_f32(m + FIELD_10, c);
        e.mem.set_f32(m + FIELD_14, 0.0f32);
        e.mem.set_f32(m + FIELD_18, 0.0f32);
        e.mem.set_f32(m + FIELD_1C, 0.0f32);
        e.mem.set_f32(m + FIELD_20, 1.0f32);
    });
}

// Typed from 009e2660
pub fn detailedactorpathhandler_test_array_find(e: &mut Engine, path: Ptr, door_id: u32) -> bool {
    const FRAME_BYTES: u32 = 4;
    const FIELD_30: u32 = 0x30;
    const ARRAY_COMPARE: u32 = 0x009a_3830;
    e.with_stack(FRAME_BYTES, |e, key| {
        e.mem.set_u32(key.addr(), door_id);
        let index = e
            .call(
                0x0071_9b20,
                &args![path.addr() + FIELD_30, key, 0u32, ARRAY_COMPARE],
            )
            .u32();
        index != u32::MAX
    })
}

// Typed from 009e9a50
pub fn invoke_placement_new_2(e: &mut Engine, _this: Ptr, elements: u32, count: u32) {
    const ARGUMENT: u32 = 8;
    const STRIDE: u32 = 8;
    let mut index = 0u32;
    while index < count {
        let element = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_6da0,
            crate::pathing::placement_new::placement_new(
                e,
                crate::word_as(ARGUMENT),
                crate::word_as(elements.wrapping_add(index.wrapping_mul(STRIDE)))
            )
        );
        if element != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x009e_9af0,
                super::methods::construct_5(e, crate::word_as(Ptr::<()>::new(element)))
            );
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 009e9d00
pub fn actor_mover_construct(e: &mut Engine, this: Ptr, base_argument: u32) -> Ptr {
    const VTABLE: u32 = 0x0109_297c;
    const STEP: u32 = 0x88;
    const COUNT: u32 = 3;
    const POINT_SOURCE: u32 = 0x011f_426c;
    const VALUE: u32 = 4;
    const STEP_2: u32 = 0x94;
    const FLOAT_AT_9C: u32 = 0x0101_2054;
    const STEP_3: u32 = 0x9c;
    const STEP_4: u32 = 0x98;
    let base = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_ad00,
        super::actor_mover::new(e, crate::word_as(this), crate::word_as(base_argument))
    );
    e.mem.set_u32(base, VTABLE);
    let member = base.wrapping_add(STEP);
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, member)
    );
    for word in 0..COUNT {
        let value = e.mem.u32(POINT_SOURCE + VALUE * word);
        e.mem.set_u32(member.wrapping_add(VALUE * word), value);
    }
    e.mem.set_u32(base.wrapping_add(STEP_2), 0);
    let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(FLOAT_AT_9C));
    e.mem.set_u32(base.wrapping_add(STEP_3), bits);
    e.mem.set_u32(base.wrapping_add(STEP_4), 0);
    this
}

// Typed from 009ea710
pub fn virtual_actor_path_handler_get_move_delta(
    e: &mut Engine,
    _unused_0: Ptr,
    delta: u32,
) -> bool {
    const COUNT: u32 = 3;
    const ZERO_POINT: u32 = 0x011f_426c;
    const VALUE: u32 = 4;
    for i in 0..COUNT {
        let word = e.mem.u32(ZERO_POINT + VALUE * i);
        e.mem.set_u32(delta + VALUE * i, word);
    }
    false
}

// Typed from 009eb390
pub fn virtual_actor_path_handler_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 4;
    for offset in [FIELD_14, FIELD_18, FIELD_1C] {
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
}

// Typed from 009eb3e0
pub fn virtual_actor_path_handler_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 4;
    for offset in [FIELD_14, FIELD_18, FIELD_1C] {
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
}

// Typed from 009eb9c0
pub fn alarmpackage_update_list_contains(e: &mut Engine, this: Ptr, actor: u32) {
    const KNOWN_ACTORS: u32 = 0x1c;
    const FRAME_BYTES: u32 = 4;
    let list = this.addr() + KNOWN_ACTORS;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), actor);
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::get_offset(e, crate::word_as(list), crate::word_as(slot))
        ) {
            crate::forms::unplaced_a_005::prepend(e, list, slot);
            let count = e.mem.u32(this.addr()).wrapping_add(1);
            e.mem.set_u32(this.addr(), count);
        }
    });
}

// Typed from 009ecf70
pub fn alarm_package_load_game_ov2(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_2: u32 = 2;
    const ARGUMENT: u32 = 2;
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const CRIMES: u32 = 0x80;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_98c0,
        crate::forms::package_save::load_game(e, crate::word_as(this), crate::word_as(buffer))
    );
    let count = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    e.with_stack(FRAME_BYTES, |e, words| {
        let entry = words.addr();
        let crime_slot = entry + FIELD_4;
        for _ in 0..count {
            e.mem.set_u8(entry, 0);
            e.mem.set_u16(entry + FIELD_2, 0);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(entry),
                    1u32
                )
            );
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(entry + FIELD_2),
                    crate::word_as(ARGUMENT)
                )
            );
            let crime_type = i32::from(i8::from_ne_bytes(e.mem.u8(entry).to_ne_bytes()));
            let index = u32::from(e.mem.u16(entry + FIELD_2));
            let crime = e
                .call(0x0097_27c0, &args![PROCESS_LISTS, crime_type, index])
                .u32();
            e.mem.set_u32(crime_slot, crime);
            if crime != 0 {
                crate::forms::unplaced_a_005::prepend(e, this.addr() + CRIMES, crime_slot);
            }
        }
    });
}

// Typed from 009f0a20
pub fn escortpackage_update_list_contains(e: &mut Engine, this: Ptr, actor: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FRAME_BYTES: u32 = 4;
    let list = this.addr() + FIELD_10;
    e.with_stack(FRAME_BYTES, |e, word| {
        e.mem.set_u32(word.addr(), actor.addr());
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::get_offset(e, crate::word_as(list), crate::word_as(word))
        ) {
            crate::forms::unplaced_a_005::prepend(e, list, word);
        }
    });
}

// Typed from 009f0a60
pub fn escortpackage_update_list_remove(e: &mut Engine, this: Ptr, actor: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FRAME_BYTES: u32 = 4;
    let list = this.addr() + FIELD_10;
    e.with_stack(FRAME_BYTES, |e, word| {
        e.mem.set_u32(word.addr(), actor.addr());
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(list),
                crate::word_as(word)
            )
        );
    });
}

// Typed from 009f0c40
pub fn escort_actor_package_data_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const TES_PACKAGE_TYPE: u32 = 0x0118_46a0;
    const P_PACKAGE: u32 = 8;
    const P_PACKAGE_DATA: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FRAME_BYTES: u32 = 4;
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
    let package = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TES_FORM_TYPE),
            crate::word_as(TES_PACKAGE_TYPE),
            0u32
        )
    );
    e.mem.set_u32(
        this.byte_add(P_PACKAGE).addr(),
        (Ptr::<()>::new(package)).addr(),
    );
    let data = if package == 0 {
        0u32
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_59b0,
            crate::forms::package::escort_data(e, crate::word_as(package))
        )
    };
    e.mem.set_u32(
        this.byte_add(P_PACKAGE_DATA).addr(),
        (Ptr::<()>::new(data)).addr(),
    );
    let count = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    let list = this.addr() + FIELD_10;
    for _ in 0..count {
        e.with_stack(FRAME_BYTES, |e, word| {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_48e0,
                crate::save::load_game_buffer::load_form_id_into(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(word)
                )
            );
            crate::forms::unplaced_a_005::prepend(e, list, word);
        });
    }
}

// Typed from 009f1310
pub fn flee_package_add_avoided_ref(e: &mut Engine, this: Ptr, reference: u32) {
    const FRAME_BYTES: u32 = 4;
    const AVOID_LIST: u32 = 0x98;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), reference);
        if !e
            .call(
                0x005f_65d0,
                &engine_core::args![this.addr().wrapping_add(AVOID_LIST), slot],
            )
            .bool()
        {
            crate::forms::unplaced_a_005::prepend(e, this.addr().wrapping_add(AVOID_LIST), slot);
        }
    });
}

// Typed from 009f1350
pub fn fleepackage_update_list_remove_value(e: &mut Engine, this: Ptr, reference: u32) {
    const FRAME_BYTES: u32 = 4;
    const AVOID_LIST: u32 = 0x98;
    const REF_FLEE_TO: u32 = 0xa4;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), reference);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(this.addr().wrapping_add(AVOID_LIST)),
                crate::word_as(slot)
            )
        );
    });
    let mut current = 0u32;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0067_1d10,
        engine_core::typed::leaf::word_at_30(e, this)
    )) != 0
    {
        let target = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0067_1d10,
            engine_core::typed::leaf::word_at_30(e, this)
        );
        current = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0068_0020,
            crate::forms::package_target::targ_reference(e, crate::word_as(target))
        );
    }
    if (current != 0) && (current == reference) {
        if !(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, this.addr().wrapping_add(AVOID_LIST))
        )) {
            let item = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, this.addr().wrapping_add(AVOID_LIST))
            );
            let next = e.mem.u32(item);
            let target = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0067_1d10,
                engine_core::typed::leaf::word_at_30(e, this)
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0068_0110,
                crate::forms::package_target::set_targ_reference(
                    e,
                    crate::word_as(target),
                    crate::word_as(next)
                )
            );
            let item = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, this.addr().wrapping_add(AVOID_LIST))
            );
            let next = e.mem.u32(item);
            let place = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0055_b980,
                crate::ai_queries::queries::word_at_2c(e, crate::word_as(this))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_f3c0,
                crate::forms::lifecycle::package_location_set_loc_reference(
                    e,
                    crate::word_as(place),
                    crate::word_as(next)
                )
            );
        } else {
            let target = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0067_1d10,
                engine_core::typed::leaf::word_at_30(e, this)
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0068_0110,
                crate::forms::package_target::set_targ_reference(e, crate::word_as(target), 0u32)
            );
            let place = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0055_b980,
                crate::ai_queries::queries::word_at_2c(e, crate::word_as(this))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_f3c0,
                crate::forms::lifecycle::package_location_set_loc_reference(
                    e,
                    crate::word_as(place),
                    engine_core::Ptr::new(0)
                )
            );
        }
    }
    if reference == e.mem.u32(this.addr().wrapping_add(REF_FLEE_TO)) {
        e.mem.set_u32(this.addr().wrapping_add(REF_FLEE_TO), 0);
    }
}

// Typed from 009f2900
pub fn guard_actor_package_data_init_load_game(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const P_GUARD_WARNED_ACTOR: u32 = 8;
    const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
    const CAST_TARGET_TYPE: u32 = 0x0118_46d4;
    let warned = Ptr::<()>::new(e.mem.u32(this.byte_add(P_GUARD_WARNED_ACTOR).addr()));
    let converted = if warned.is_null() {
        0u32
    } else {
        let source = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(warned))
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(source),
                0u32,
                crate::word_as(CAST_SOURCE_TYPE),
                crate::word_as(CAST_TARGET_TYPE),
                0u32
            )
        )
    };
    e.mem.set_u32(
        this.byte_add(P_GUARD_WARNED_ACTOR).addr(),
        (Ptr::<()>::new(converted)).addr(),
    );
    if converted != 0 {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(converted), 1u8); words converted, 1u32);
    }
}

// Typed from 009f2da0
pub fn patrol_actor_package_data_build_reference_array(e: &mut Engine, this: Ptr) -> u32 {
    const P_ACTOR: u32 = 0x10;
    const P_PACKAGE: u32 = 0x14;
    const FRAME_BYTES: u32 = 4;
    const B_CIRCULAR_ARRAY: u32 = 0x2c;
    const REFERENCES: u32 = 0x1c;
    const P_PACKAGE_DATA: u32 = 0x18;
    const ARGUMENT: u32 = 0x009a_3830;
    const I_LOOP_AROUND_INDEX: u32 = 0x30;
    let actor = e.mem.u32(this.byte_add(P_ACTOR).addr());
    let package = e.mem.u32(this.byte_add(P_PACKAGE).addr());
    let first = engine_core::typed_call!(
        super::FAMILY,
        0x009f_2d40,
        super::components::patrol_actor_package_data_get_initial_reference_for_setup(
            e,
            crate::word_as(actor),
            crate::word_as(package)
        )
    );
    e.with_stack(FRAME_BYTES, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, first);
        e.mem.set_u8(this.byte_add(B_CIRCULAR_ARRAY).addr(), 0);
        { let word_0 = this.addr().wrapping_add(REFERENCES); engine_core::typed_call!(crate::ai::FAMILY, 0x006f_2290, crate::ai::process_tasks::bs_simple_array_tes_object_weap_set_size(e, crate::word_as(word_0), crate::word_as(0u32), crate::word_as(1u32)); words word_0, 0u32, 1u32) };
        let data = e.mem.u32(this.byte_add(P_PACKAGE_DATA).addr());
        let repeats = (data != 0) && (engine_core::typed_call!(crate::dispatch::FAMILY, 0x004f_1540, crate::dispatch::refs::extra_kind(e, crate::word_as(data))) != 0);
        while e.mem.u32(slot) != 0 {
            let reference = e.mem.u32(slot);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(reference), 1u8); words reference, 1u32);
            engine_core::typed_call!(super::FAMILY, 0x007c_b2e0, super::components::hitdata_update_array_reserve_slot(e, crate::word_as(this.addr().wrapping_add(REFERENCES)), crate::word_as(slot)));
            let reference = e.mem.u32(slot);
            let next = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_9b80, crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(e, crate::word_as(reference)));
            e.mem.set_u32(slot, next);
            if next == 0 {
                break;
            }
            let found = e
                .call(
                    0x0071_9b20,
                    &args![this.addr().wrapping_add(REFERENCES), slot, 0u32, ARGUMENT],
                )
                .u32();
            if found != u32::MAX {
                if !repeats {
                    engine_core::typed_call!(super::FAMILY, 0x007c_b2e0, super::components::hitdata_update_array_reserve_slot(e, crate::word_as(this.addr().wrapping_add(REFERENCES)), crate::word_as(slot)));
                } else {
                    e.mem.set_u8(this.byte_add(B_CIRCULAR_ARRAY).addr(), 1);
                    e.mem
                        .set_u32(this.byte_add(I_LOOP_AROUND_INDEX).addr(), found);
                }
                break;
            }
        }
    });
    u32::from(!component_array_is_empty(e, this))
}

// Typed from 009f30d0
pub fn patrol_actor_package_data_set_current_reference(
    e: &mut Engine,
    this: Ptr,
    index: u32,
) -> u8 {
    const B_CIRCULAR_ARRAY: u32 = 0x2c;
    const I_CURRENT_REFERENCE: u32 = 0x34;
    const FRAME_BYTES: u32 = 4;
    const P_ACTOR: u32 = 0x10;
    if component_array_is_empty(e, this) || (e.mem.u8(this.byte_add(B_CIRCULAR_ARRAY).addr()) == 0)
    {
        e.mem
            .set_u32(this.byte_add(I_CURRENT_REFERENCE).addr(), index);
        return 1;
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, index);
        let last = component_array_size(e, this).wrapping_sub(1);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_7ba0,
            crate::forms::actor_forms::initialize_3(
                e,
                crate::word_as(slot),
                crate::word_as(0u32),
                crate::word_as(last)
            )
        );
        let mut result = 1u8;
        let clamped = e.mem.u32(slot);
        let reference = component_reference_at(e, this, clamped);
        let extra = component_extra_data(e, reference);
        if extra != 0 {
            let actor = e.mem.u32(this.byte_add(P_ACTOR).addr());
            if engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_f3d0,
                crate::extra_data::more_setters::patrol_ref_can_be_used_by(
                    e,
                    crate::word_as(extra),
                    crate::word_as(actor)
                )
            ) {
                engine_core::typed_call!(
                    super::FAMILY,
                    0x009f_2b30,
                    super::components::patrolpackage_release(e, crate::word_as(this))
                );
                let actor = e.mem.u32(this.byte_add(P_ACTOR).addr());
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_f300,
                    crate::extra_data::more_setters::set_patrol_ref_in_use(
                        e,
                        crate::word_as(extra),
                        crate::word_as(actor)
                    )
                );
                let clamped = e.mem.u32(slot);
                e.mem
                    .set_u32(this.byte_add(I_CURRENT_REFERENCE).addr(), clamped);
            } else {
                result = 0;
            }
        }
        result
    })
}

// Typed from 009f3850
pub fn sandboxpackage_invoke_save_data(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const ARGUMENT: u32 = 4;
    let base = this.addr();
    for offset in [FIELD_4, FIELD_8, FIELD_C] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + offset),
                crate::word_as(ARGUMENT),
                0u32
            )
        );
    }
    let target = e.mem.u32(base);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(target), 0u32)
    );
}

// Typed from 009f38b0
pub fn sandboxpackage_invoke_load_data(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const ARGUMENT: u32 = 4;
    let base = this.addr();
    for offset in [FIELD_4, FIELD_8, FIELD_C] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(base + offset),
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
            crate::word_as(base)
        )
    );
}

// Typed from 009f3900
pub fn sand_box_actor_package_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const SANDBOX_ACTOR_PACKAGE_DATA_VTABLE: u32 = 0x0109_35f8;
    const FIELD_20: u32 = 0x20;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_30: u32 = 0x30;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_34: u32 = 0x34;
    const FIELD_35: u32 = 0x35;
    const FIELD_36: u32 = 0x36;
    const FIELD_37: u32 = 0x37;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_44: u32 = 0x44;
    const FIELD_40: u32 = 0x40;
    const VALUE: u8 = 0x7f;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const FIELD_58: u32 = 0x58;
    const COUNT: u32 = 6;
    const FIELD_5C: u32 = 0x5c;
    const VALUE_2: u8 = 0x80;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d920,
        crate::forms::fields::actor_package_data_write_actor_package_data_vtable_1(
            e,
            crate::word_as(this)
        )
    );
    e.mem.set_u32(base, SANDBOX_ACTOR_PACKAGE_DATA_VTABLE);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009f_61b0,
        crate::ai::combat_coordination::construct_choice_array(e, crate::word_as(base + FIELD_20))
    );
    e.mem.set_u32(base + FIELD_8, u32::MAX);
    e.mem.set_f32(base + FIELD_C, 0.0f32);
    e.mem.set_f32(base + FIELD_14, 0.0f32);
    e.mem.set_f32(base + FIELD_18, 0.0f32);
    e.mem.set_u32(base + FIELD_30, 0);
    e.mem.set_u32(base + FIELD_1C, u32::MAX);
    e.mem.set_u8(base + FIELD_34, 1);
    e.mem.set_u8(base + FIELD_35, 0);
    e.mem.set_u8(base + FIELD_36, 0);
    e.mem.set_u8(base + FIELD_37, 0);
    e.mem.set_u32(base + FIELD_3C, 0);
    e.mem.set_u32(base + FIELD_44, 0);
    e.mem.set_u8(base + FIELD_40, VALUE);
    e.mem.set_u32(base + FIELD_10, 0);
    e.mem.set_u32(base + FIELD_4, 0);
    e.mem.set_u32(base + FIELD_4C, 0);
    e.mem.set_f32(base + FIELD_50, 0.0f32);
    e.mem.set_f32(base + FIELD_54, 0.0f32);
    e.mem.set_u32(base + FIELD_58, u32::MAX);
    for i in 0..COUNT {
        e.mem.set_u8((base + FIELD_5C) + i, VALUE_2);
    }
    this
}

// Typed from 009f40c0
pub fn sand_box_actor_package_data_handle_deleted_reference(
    e: &mut Engine,
    this: Ptr,
    reference: Ptr,
) {
    const LOCATION: u32 = 0x10;
    const PREV_TARGET_OBJECT: u32 = 0x44;
    const CURRENT_TARGET_OBJECT: u32 = 0x3c;
    const POTENTIAL_TARGETS: u32 = 0x20;
    const PROCEDURE: u32 = 8;
    const PROCEDURE_DURATION: u32 = 0xc;
    const CURRENT_TARGET_MARKER: u32 = 0x40;
    const VALUE: u8 = 0x7f;
    const SHOULD_PICK_NEW_PROCEDURE: u32 = 0x34;
    const NEXT_TIME_TO_SCAN_WORLD: u32 = 0x30;
    let base = this.addr();
    let reference = reference.addr();
    if reference == 0 {
        return;
    }
    let mut found = false;
    if e.mem.u32(base + LOCATION) == reference {
        e.mem.set_u32(base + LOCATION, 0);
    }
    if e.mem.u32(base + PREV_TARGET_OBJECT) == reference {
        e.mem.set_u32(base + PREV_TARGET_OBJECT, 0);
    }
    if e.mem.u32(base + CURRENT_TARGET_OBJECT) == reference {
        found = true;
    }
    let targets = Ptr::<()>::new(base + POTENTIAL_TARGETS);
    let mut count = i32::from_ne_bytes(
        (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, targets)
        ))
        .to_ne_bytes(),
    );
    let mut index = 0i32;
    while index < count {
        let choice = e
            .call(
                0x009f_6190,
                &args![targets, u32::from_ne_bytes(index.to_ne_bytes())],
            )
            .ptr::<()>();
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, choice)
        )) == reference
        {
            found = true;
            engine_core::typed_call!(
                super::FAMILY,
                0x009f_63a0,
                super::methods::sandboxpackage_update_move_count(
                    e,
                    crate::word_as(targets),
                    crate::word_as(u32::from_ne_bytes(index.to_ne_bytes())),
                    1u32
                )
            );
            count = count.wrapping_sub(1);
        } else {
            index = index.wrapping_add(1);
        }
    }
    if found {
        e.mem.set_u32(base + PROCEDURE, u32::MAX);
        e.mem.set_f32(base + PROCEDURE_DURATION, 0.0f32);
        e.mem.set_u32(base + CURRENT_TARGET_OBJECT, 0);
        e.mem.set_u32(base + PREV_TARGET_OBJECT, 0);
        e.mem.set_u8(base + CURRENT_TARGET_MARKER, VALUE);
        e.mem.set_u8(base + SHOULD_PICK_NEW_PROCEDURE, 1);
        e.mem.set_u32(base + NEXT_TIME_TO_SCAN_WORLD, 0);
    }
}

// Typed from 009f4680
pub fn sand_box_actor_package_data_forget_target_and_pick_procedure(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    package: Ptr,
) {
    const CURRENT_TARGET_OBJECT: u32 = 0x3c;
    const POTENTIAL_TARGETS: u32 = 0x20;
    const FIELD_8: u32 = 8;
    let base = this.addr();
    if e.mem.u32(base + CURRENT_TARGET_OBJECT) != 0 {
        let targets = Ptr::<()>::new(base + POTENTIAL_TARGETS);
        let count = i32::from_ne_bytes(
            (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_ddc0,
                engine_core::typed::leaf::word_at_8(e, targets)
            ))
            .to_ne_bytes(),
        );
        let mut index: i32 = 0;
        while index < count {
            let choice = e
                .call(
                    0x009f_6190,
                    &args![targets, u32::from_ne_bytes(index.to_ne_bytes())],
                )
                .ptr::<()>();
            let target = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, choice)
            );
            if target == e.mem.u32(base + CURRENT_TARGET_OBJECT) {
                e.mem.set_u32(choice.addr() + FIELD_8, 0);
            }
            index = index.wrapping_add(1);
        }
    }
    engine_core::typed_call!(crate::ai::FAMILY, 0x009f_4700, crate::ai::combat_coordination::choose_scored_procedure(e, crate::word_as(this), crate::word_as(actor), crate::word_as(package)); inline);
}

// Typed from 009f6460
pub fn construct_5(e: &mut Engine, _unused_0: Ptr, first: u32, count: u32) {
    const ARGUMENT: u32 = 0x10;
    const SHIFT: u32 = 4;
    let mut index = 0u32;
    while index < count {
        let place = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_6da0,
            crate::pathing::placement_new::placement_new(
                e,
                crate::word_as(ARGUMENT),
                crate::word_as((index << SHIFT).wrapping_add(first))
            )
        );
        if place != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x009f_6500,
                super::lifecycle::construct_9(e, crate::word_as(Ptr::<()>::new(place)))
            );
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 009f6540
pub fn update_move_elements(e: &mut Engine, this: Ptr, capacity: u32, count: u32) {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SLOT_2: u32 = 0xc;
    let base = this.addr();
    if e.mem.u32(base + FIELD_4) == 0 {
        let buffer = e.vcall(base, SLOT, &args![capacity]).u32();
        e.mem.set_u32(base + FIELD_4, buffer);
        e.mem.set_u32(base + FIELD_C, capacity);
    } else {
        if count == e.mem.u32(base + FIELD_C) {
            let old = e.mem.u32(base + FIELD_4);
            let buffer = e.vcall(base, SLOT_2, &args![old, capacity]).u32();
            e.mem.set_u32(base + FIELD_4, buffer);
        } else {
            let buffer = e.vcall(base, SLOT, &args![capacity]).u32();
            let old = e.mem.u32(base + FIELD_4);
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006c_8bd0,
                crate::pathing::arrays::move_8bd0(
                    e,
                    crate::word_as(this),
                    crate::word_as(buffer),
                    crate::word_as(old),
                    crate::word_as(count)
                )
            );
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_8500,
                crate::pathing::search::free_data(e, crate::word_as(this))
            );
            e.mem.set_u32(base + FIELD_4, buffer);
        }
    }
}

// Typed from 009f8de0
pub fn invoke_placement_new_3(e: &mut Engine, _this: Ptr, first: Ptr, count: u32) {
    const THREAT_SIZE: u32 = 0x34;
    let mut index = 0u32;
    while index < count {
        let address = index.wrapping_mul(THREAT_SIZE).wrapping_add(first.addr());
        let block = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_6da0,
            crate::pathing::placement_new::placement_new(
                e,
                crate::word_as(THREAT_SIZE),
                crate::word_as(address)
            )
        );
        if block != 0 {
            e.inline_helper()
                .call(0x009f_8e80, &engine_core::args![Ptr::<()>::new(block)])
                .ptr::<()>();
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 009f8f60
pub fn spectatorpackage_invoke_threat_delete(e: &mut Engine, _this: Ptr, first: Ptr, count: u32) {
    const THREAT_SIZE: u32 = 0x34;
    let mut index = 0u32;
    while index < count {
        let threat = index.wrapping_mul(THREAT_SIZE).wrapping_add(first.addr());
        engine_core::typed_call!(
            super::FAMILY,
            0x009f_9180,
            super::destroy::spectator_threat_info_scalar_deleting_destructor(
                e,
                crate::word_as(threat),
                0u32
            )
        );
        index = index.wrapping_add(1);
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0098_59c0, combat_member_save_game(Ptr, Ptr, Ptr)),
        entry!(0x0098_62e0, combatgroup_update_game_time_now(Ptr, Ptr)),
        entry!(0x0098_66d0, combat_group_can_add_target(Ptr, Ptr) -> bool),
        entry!(0x0098_6aa0, combat_group_can_add_member(Ptr, Ptr) -> bool),
        entry!(0x0098_6b70, combatgroup_invoke_member_count(Ptr)),
        entry!(0x0098_9010, bgs_world_location_set_location(Ptr, Ptr, u32)),
        entry!(0x0098_9040, combatgroup_update_time_stamp_zero(Ptr, Ptr) -> i32),
        entry!(0x0098_9880, combatgroup_query_get_world_location(Ptr, Ptr, f32) -> Ptr),
        entry!(0x0098_9970, combatgroup_query_get_world_location_2(Ptr, Ptr, f32) -> Ptr),
        entry!(0x0098_a410, combat_group_find_member_with_strategy_assignment(Ptr, u32) -> Ptr),
        entry!(0x0098_ce80, combat_group_update_counts(Ptr)),
        entry!(0x0098_cf70, combatgroup_update_target_count(Ptr)),
        entry!(0x0098_eb30, combatgroup_invoke_member_count_2(Ptr, u32)),
        entry!(0x0098_f5f0, combatgroup_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0098_f840, invoke_placement_new(Ptr, u32, u32)),
        entry!(0x0098_f8e0, construct_2(Ptr) -> Ptr),
        entry!(0x0098_fb40, construct_3(Ptr, u32, u32)),
        entry!(0x0098_fc70, invoke_stride(Ptr, u32, u32)),
        entry!(0x0099_0070, combatgroupstrategy_initialize_globals()),
        entry!(0x0099_00b0, combatgroupstrategy_read_global()),
        entry!(0x0099_0320, combatgroupstrategy_construct(Ptr, Ptr) -> Ptr),
        entry!(
            0x0099_05a0,
            combatgroupstrategy_update_group_member_actor(Ptr)
        ),
        entry!(0x0099_0ac0, combat_group_strategy_flank_update(Ptr, Ptr) -> bool),
        entry!(
            0x0099_0bd0,
            combat_group_strategy_fall_back_execute(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x0099_0cb0,
            combat_group_strategy_ambush_execute(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x0099_0e70,
            combat_group_strategy_advance_execute(Ptr, Ptr, Ptr)
        ),
        entry!(0x0099_2530, combat_manager_get_want_to_help_group(Ptr, Ptr, Ptr) -> bool),
        entry!(0x0099_2640, combatmanager_test_group_target_count(Ptr, Ptr, Ptr) -> bool),
        entry!(0x0099_29e0, combatmanager_invoke_frame_bytes(Ptr, Ptr)),
        entry!(0x0099_5830, combatplanner_invoke_object_pointer(Ptr)),
        entry!(0x0099_58b0, combatplanner_clear(Ptr) -> Ptr),
        entry!(0x0099_7aa0, combat_state_destruct(Ptr)),
        entry!(0x0099_a8d0, combatstate_invoke_p_cover_location(Ptr)),
        entry!(
            0x009a_2bf0,
            combatstate_invoke_world_location_save(Ptr, u32)
        ),
        entry!(
            0x009a_2c60,
            combatstate_invoke_world_location_load(Ptr, u32)
        ),
        entry!(0x009a_2f50, combat_cover_search_info_save_game(Ptr, u32)),
        entry!(0x009a_3050, combat_cover_search_info_load_game(Ptr, u32)),
        entry!(
            0x009a_3780,
            pathing_cover_location_invoke_element_target(Ptr, Ptr)
        ),
        entry!(0x009a_3950, invoke_place_block(Ptr, u32, u32)),
        entry!(0x009a_3a80, invoke_place_block_2(Ptr, u32, u32)),
        entry!(0x009a_3c50, update_move_items(Ptr, u32, u32)),
        entry!(
            0x009a_3fe0,
            combat_target_map_add_target_attacker(Ptr, u32, u32)
        ),
        entry!(0x009a_a2b0, update_operator_new(Ptr, u32, u32)),
        entry!(0x009a_b970, continuousbeamprojectile_initialize_count(Ptr, Ptr) -> Ptr),
        entry!(0x009a_bf30, explosion_ctor(Ptr) -> Ptr),
        entry!(0x009a_e140, bhk_liquid_action_ctor(Ptr, Ptr) -> Ptr),
        entry!(0x009a_e4d0, explosion_query_frame_bytes(Ptr, Ptr) -> Ptr),
        entry!(0x009a_e540, explosion_initialize_offset(Ptr, Ptr) -> Ptr),
        entry!(0x009b_0bf0, explosion_invoke_frame_bytes(Ptr, Ptr)),
        entry!(0x009b_0c90, explosion_invoke_frame_bytes_2(Ptr, Ptr)),
        entry!(0x009b_0f40, explosion_initialize(Ptr) -> Ptr),
        entry!(0x009b_11c0, explosion_stop_sounds(Ptr)),
        entry!(0x009b_25b0, explosion_update_offset(Ptr, Ptr)),
        entry!(0x009b_2d30, explosion_release(Ptr)),
        entry!(0x009b_2e90, explosion_invoke(Ptr, i32, u8)),
        entry!(0x009b_3080, explosion_test_in_order(Ptr, Ptr, Ptr) -> bool),
        entry!(0x009b_4fe0, hitdata_update_frame_bytes(Ptr) -> f32),
        entry!(0x009b_7010, hitdata_initialize_count(Ptr, Ptr) -> Ptr),
        entry!(0x009b_7990, hitdata_update_offset(Ptr, u32, u32)),
        entry!(0x009b_79d0, hitdata_test_frame_bytes(Ptr, u32) -> bool),
        entry!(0x009c_71a0, vats_update_list_append(Ptr, u32)),
        entry!(0x009c_8e00, vats_evaluate_command(Ptr, Ptr)),
        entry!(
            0x009c_ad70,
            combat_procedure_activate_object_init_load_game(Ptr, Ptr)
        ),
        entry!(0x009c_b380, combat_procedure_attack_grenade_check_explosion(Ptr, Ptr, Ptr, f32) -> bool),
        entry!(
            0x009c_df00,
            combatprocedureattackmelee_invoke_get_attacker(Ptr)
        ),
        entry!(0x009c_ff10, combatprocedureattackmelee_construct(Ptr) -> Ptr),
        entry!(0x009d_0590, combatprocedureattackmelee_test_pathing_location_from_actor(Ptr, u32, u32) -> bool),
        entry!(
            0x009d_0610,
            combat_movement_restrictions_update_timer_expired(Ptr, u32)
        ),
        entry!(0x009d_2310, save_game(Ptr, u32)),
        entry!(0x009d_23a0, load_game(Ptr, u32)),
        entry!(0x009d_2440, construct_4(Ptr, u32) -> Ptr),
        entry!(0x009d_5880, save_game_2(Ptr, u32)),
        entry!(0x009d_5990, load_game_2(Ptr, u32)),
        entry!(0x009d_6c00, shutdown(Ptr)),
        entry!(0x009d_7c80, create_path(Ptr) -> bool),
        entry!(
            0x009d_8410,
            combatproceduremove_update_time_stamp_set(u32, f32)
        ),
        entry!(0x009d_84b0, started_planning(Ptr)),
        entry!(0x009d_84e0, finished_planning(Ptr)),
        entry!(0x009d_8880, save_game_3(Ptr, u32)),
        entry!(0x009d_8ad0, init_load_game(Ptr, u32)),
        entry!(0x009d_9f60, combatproceduresearch_initialize_offset(Ptr, Ptr) -> Ptr),
        entry!(
            0x009d_a6c0,
            combat_procedure_search_init_load_game(Ptr, u32)
        ),
        entry!(
            0x009d_abd0,
            combat_procedure_use_combat_item_display_debug_text(Ptr, Ptr, u32, u32)
        ),
        entry!(
            0x009e_1640,
            detailedactorpathhandler_update_sin_cos(Ptr, f32)
        ),
        entry!(0x009e_2660, detailedactorpathhandler_test_array_find(Ptr, u32) -> bool),
        entry!(0x009e_9a50, invoke_placement_new_2(Ptr, u32, u32)),
        entry!(0x009e_9d00, actor_mover_construct(Ptr, u32) -> Ptr),
        entry!(0x009e_a710, virtual_actor_path_handler_get_move_delta(Ptr, u32) -> bool),
        entry!(0x009e_b390, virtual_actor_path_handler_save_game(Ptr, u32)),
        entry!(0x009e_b3e0, virtual_actor_path_handler_load_game(Ptr, u32)),
        entry!(0x009e_b9c0, alarmpackage_update_list_contains(Ptr, u32)),
        entry!(0x009e_cf70, alarm_package_load_game_ov2(Ptr, u32)),
        entry!(0x009f_0a20, escortpackage_update_list_contains(Ptr, Ptr)),
        entry!(0x009f_0a60, escortpackage_update_list_remove(Ptr, Ptr)),
        entry!(0x009f_0c40, escort_actor_package_data_load_game(Ptr, Ptr)),
        entry!(0x009f_1310, flee_package_add_avoided_ref(Ptr, u32)),
        entry!(0x009f_1350, fleepackage_update_list_remove_value(Ptr, u32)),
        entry!(
            0x009f_2900,
            guard_actor_package_data_init_load_game(Ptr, u32)
        ),
        entry!(0x009f_2da0, patrol_actor_package_data_build_reference_array(Ptr) -> u32),
        entry!(0x009f_30d0, patrol_actor_package_data_set_current_reference(Ptr, u32) -> u8),
        entry!(0x009f_3850, sandboxpackage_invoke_save_data(Ptr, Ptr)),
        entry!(0x009f_38b0, sandboxpackage_invoke_load_data(Ptr, Ptr)),
        entry!(0x009f_3900, sand_box_actor_package_data_construct(Ptr) -> Ptr),
        entry!(
            0x009f_40c0,
            sand_box_actor_package_data_handle_deleted_reference(Ptr, Ptr)
        ),
        entry!(
            0x009f_4680,
            sand_box_actor_package_data_forget_target_and_pick_procedure(Ptr, Ptr, Ptr)
        ),
        entry!(0x009f_6460, construct_5(Ptr, u32, u32)),
        entry!(0x009f_6540, update_move_elements(Ptr, u32, u32)),
        entry!(0x009f_8de0, invoke_placement_new_3(Ptr, Ptr, u32)),
        entry!(
            0x009f_8f60,
            spectatorpackage_invoke_threat_delete(Ptr, Ptr, u32)
        ),
    ]
}
