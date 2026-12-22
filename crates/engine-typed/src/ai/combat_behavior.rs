// NaN-aware as the exe: a negated comparison takes its branch when the operands are unordered too.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use crate::native::Real;
use engine_core::x87::x87_step;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_try_locked_vcall(e: &mut Engine, this: Ptr, _slot: u32, message: Ptr) -> bool {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x14;
    let lock = this.addr() + FIELD_4;
    let previous = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b460,
        crate::dispatch::refs::compare_exchange(
            e,
            crate::word_as(lock),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    ))
    .u32();
    if previous != 0 {
        return false;
    }
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0040_fbe0,
        engine_core::typed::leaf::nothing(e)
    );
    let result = e.vcall(this.addr(), SLOT, &args![message]).bool();
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0040_fbe0,
        engine_core::typed::leaf::nothing(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b460,
        crate::dispatch::refs::compare_exchange(
            e,
            crate::word_as(lock),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
    result
}

fn component_try_locked_vcall_2(e: &mut Engine, this: Ptr, _slot: u32, message: Ptr) -> bool {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x18;
    let lock = this.addr() + FIELD_4;
    let previous = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b460,
        crate::dispatch::refs::compare_exchange(
            e,
            crate::word_as(lock),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    ))
    .u32();
    if previous != 0 {
        return false;
    }
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0040_fbe0,
        engine_core::typed::leaf::nothing(e)
    );
    let result = e.vcall(this.addr(), SLOT, &args![message]).bool();
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0040_fbe0,
        engine_core::typed::leaf::nothing(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b460,
        crate::dispatch::refs::compare_exchange(
            e,
            crate::word_as(lock),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
    result
}

fn component_flags_word(e: &mut Engine) -> u32 {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, slot| {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, crate::word_as(slot), 1u32)
        );
        e.mem.u32(slot.addr())
    })
}

fn component_pool_lock(e: &mut Engine, pool: Ptr) {
    const FIELD_4: u32 = 4;
    let lock = pool.addr() + FIELD_4;
    while engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b460,
        crate::dispatch::refs::compare_exchange(
            e,
            crate::word_as(lock),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    ))
    .u32()
        != 0
    {}
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0040_fbe0,
        engine_core::typed::leaf::nothing(e)
    );
}

fn component_pool_unlock(e: &mut Engine, pool: Ptr) {
    const FIELD_4: u32 = 4;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0040_fbe0,
        engine_core::typed::leaf::nothing(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b460,
        crate::dispatch::refs::compare_exchange(
            e,
            crate::word_as(pool.addr() + FIELD_4),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
}

fn component_health_ratio(e: &mut Engine, speaker: u32) -> f32 {
    const VALUES_OFFSET: u32 = 0xa4;
    const SLOT: u32 = 0xc;
    const HEALTH_VALUE: u32 = 0x10;
    const SLOT_2: u32 = 4;
    const ZERO: u32 = 0x0101_2060;
    let values = speaker.wrapping_add(VALUES_OFFSET);
    let current = e.vcall(values, SLOT, &args![HEALTH_VALUE]).f32();
    let base = e.vcall(values, SLOT_2, &args![HEALTH_VALUE]).f32();
    let zero = e.mem.f64(ZERO);
    if f64::from(base) == zero {
        1.0f32
    } else {
        crate::native::to_float(f64::from(current) / f64::from(base))
    }
}

fn component_copy_list_items(e: &mut Engine, source_list: u32, target_list: u32) {
    let mut node = source_list;
    while node != 0 {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::highprocess_update_operator_new(
                e,
                crate::word_as(target_list),
                crate::word_as(slot)
            )
        );
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

fn component_invalidate_cached_value(e: &mut Engine, base: u32, index: u32) {
    const ACTOR_VALUE_INDEX_LIMIT: u32 = 0x100;
    if engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_6d70,
        crate::magic::effect_item_list::value_has_flag(
            e,
            crate::word_as(index),
            crate::word_as(ACTOR_VALUE_INDEX_LIMIT)
        )
    ) {
        return;
    }
    let cache = super::components::component_ensure_value_cache(e, base);
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_6f40,
        actor_value_cache_set_cached_actor_value_out_of_date(
            e,
            crate::word_as(cache),
            crate::word_as(index)
        )
    );
}

fn component_new_simple_list(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 8;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    if block == 0 {
        0
    } else {
        engine_core::typed_call!(
            super::FAMILY,
            0x0096_a2d0,
            super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
        )
        .addr()
    }
}

fn component_list_append(e: &mut Engine, list: u32, item: u32) {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        crate::forms::unplaced_a_005::prepend(e, list, slot);
    });
}

fn component_locked_vcall_spinning(e: &mut Engine, this: Ptr, _slot: u32, message: Ptr) -> bool {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x14;
    let lock = this.addr() + FIELD_4;
    loop {
        let previous = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b460,
            crate::dispatch::refs::compare_exchange(
                e,
                crate::word_as(lock),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        ))
        .u32();
        if previous == 0 {
            break;
        }
    }
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0040_fbe0,
        engine_core::typed::leaf::nothing(e)
    );
    let result = e.vcall(this.addr(), SLOT, &args![message]).bool();
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0040_fbe0,
        engine_core::typed::leaf::nothing(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b460,
        crate::dispatch::refs::compare_exchange(
            e,
            crate::word_as(lock),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
    result
}

fn component_locked_vcall_spinning_2(e: &mut Engine, this: Ptr, _slot: u32, message: Ptr) -> bool {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x18;
    let lock = this.addr() + FIELD_4;
    loop {
        let previous = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b460,
            crate::dispatch::refs::compare_exchange(
                e,
                crate::word_as(lock),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        ))
        .u32();
        if previous == 0 {
            break;
        }
    }
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0040_fbe0,
        engine_core::typed::leaf::nothing(e)
    );
    let result = e.vcall(this.addr(), SLOT, &args![message]).bool();
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0040_fbe0,
        engine_core::typed::leaf::nothing(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b460,
        crate::dispatch::refs::compare_exchange(
            e,
            crate::word_as(lock),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
    result
}

fn component_store_last_seen(e: &mut Engine, p: u32, reference: u32) {
    const SLOT: u32 = 0x1f4;
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_FC: u32 = 0xfc;
    let at = e.vcall(reference, SLOT, &args![]).u32();
    for offset in [FIELD_0, FIELD_4, FIELD_8] {
        let value = e.mem.u32(at.wrapping_add(offset));
        e.mem.set_u32((p + FIELD_FC) + offset, value);
    }
}

fn component_first_extra_list(e: &mut Engine, change: u32) -> u32 {
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, change)
    )) == 0
    {
        return 0;
    }
    let lists = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, change)
    );
    super::components::component_list_item(e, lists)
}

fn component_actor_fatigue(e: &mut Engine, actor: u32) -> f64 {
    engine_core::typed_call!(
        super::FAMILY,
        0x0089_3500,
        super::actor_update::fatigue(e, crate::word_as(actor))
    )
}

fn component_clear_face_animation(e: &mut Engine, actor: u32, first: u32) {
    const SLOT: u32 = 0xd8;
    let face = engine_core::typed_call!(
        super::FAMILY,
        0x008a_dcb0,
        super::actor_life_state::face_animation_data(e, crate::word_as(actor))
    );
    if face != 0 {
        e.vcall(face, SLOT, &args![first, 0u32]);
    }
}

fn component_release_weapon_nodes(e: &mut Engine, p: u32, actor: u32) {
    const ARGUMENT: u32 = 0x114;
    const ARGUMENT_2: u32 = 0x12c;
    const FIELD_124: u32 = 0x124;
    const FIELD_126: u32 = 0x126;
    const PLAYER: u32 = 0x011d_ea3c;
    const PLAYER_WEAPON_BONE_POINTER: u32 = 0x011e_0410;
    if (e.mem.u32(p.wrapping_add(ARGUMENT)) == 0) || (e.mem.u32(p.wrapping_add(ARGUMENT_2)) == 0) {
        return;
    }
    if (e.mem.u8(p + FIELD_124) == 0) && (e.mem.u8(p + FIELD_126) == 0) {
        return;
    }
    let node = e.mem.u32(p.wrapping_add(ARGUMENT_2));
    if engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_bc00,
        crate::multibound::getters::node_child(e, crate::word_as(node), 0u32)
    ) == 0
    {
        return;
    }
    let node = e.mem.u32(p.wrapping_add(ARGUMENT_2));
    let released = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4a0,
        crate::dispatch::scene::child(e, crate::word_as(node), 0u32)
    )
    .addr();
    engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(released), 0u8); words released, 0u32);
    if actor != e.mem.u32(PLAYER) {
        return;
    }
    let global = e.mem.u32(PLAYER_WEAPON_BONE_POINTER);
    if global == 0 {
        return;
    }
    if engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_bc00,
        crate::multibound::getters::node_child(e, crate::word_as(global), 0u32)
    ) == 0
    {
        return;
    }
    let global = e.mem.u32(PLAYER_WEAPON_BONE_POINTER);
    let released = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4a0,
        crate::dispatch::scene::child(e, crate::word_as(global), 0u32)
    )
    .addr();
    engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(released), 0u8); words released, 0u32);
}

fn component_make_hit_data(e: &mut Engine, process: u32, offset: u32) -> bool {
    const ARGUMENT: u32 = 0x64;
    if e.mem.u32(process + offset) != 0 {
        return false;
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let hit = if block != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x009b_4d90,
            super::operations::hit_data_constructor(e, crate::word_as(block))
        )
        .addr()
    } else {
        0u32
    };
    e.mem.set_u32(process + offset, hit);
    true
}

fn component_slot_at(index_at: u32, this: Ptr, e: &mut Engine) -> u32 {
    const STRIDE: u32 = 4;
    let index = e.mem.u32(index_at);
    e.mem
        .u32(this.addr())
        .wrapping_add(index.wrapping_mul(STRIDE))
}

fn component_append_path(e: &mut Engine, buffer: u32, position: u32, destination: u32, text: u32) {
    const VALUE: u32 = 0x104;
    let size = VALUE
        .wrapping_sub(position.wrapping_sub(buffer))
        .wrapping_sub(1);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(destination),
            crate::word_as(size),
            crate::word_as(text)
        )
    );
}

fn component_add_root_idle_array(e: &mut Engine, buffer: u32) {
    const IDLE_MANAGER_POINTER: u32 = 0x011c_b6a0;
    let manager = e.mem.u32(IDLE_MANAGER_POINTER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_0170,
        crate::forms::idle_manager::add_root_idle_array(
            e,
            crate::word_as(manager),
            crate::word_as(buffer),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
}

fn component_melee_style(e: &mut Engine, controller: u32) -> bool {
    const MELEE_STYLE_TEXT: u32 = 0x0108_cb64;
    const ONE: u32 = 0x0101_2070;
    let controller = Ptr::<()>::new(controller);
    if engine_core::typed_call!(
        super::FAMILY,
        0x0097_ae90,
        super::fields::combatactions_read_u32_at_bc(e, crate::word_as(controller))
    ) == 0
    {
        return false;
    }
    let object = engine_core::typed_call!(
        super::FAMILY,
        0x0097_ae90,
        super::fields::combatactions_read_u32_at_bc(e, crate::word_as(controller))
    );
    if !(engine_core::typed_call!(
        super::FAMILY,
        0x0056_6950,
        super::movement::force_next_update(e, crate::word_as(object))
    ) != 0)
    {
        return false;
    }
    let object = engine_core::typed_call!(
        super::FAMILY,
        0x0097_ae90,
        super::fields::combatactions_read_u32_at_bc(e, crate::word_as(controller))
    );
    let value = engine_core::typed_call!(
        super::FAMILY,
        0x008c_1740,
        super::actor_p7::script_variable(
            e,
            crate::word_as(object),
            crate::word_as(MELEE_STYLE_TEXT)
        )
    );
    value == e.mem.f64(ONE)
}

pub(super) fn component_base_cost(e: &mut Engine, this: Ptr, controller: u32, word: u32) -> f64 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9e40,
        crate::ai::actor_state::combat_action_get_cost(
            e,
            crate::word_as(this),
            crate::word_as(controller),
            crate::word_as(word)
        )
    ))
    .f64()
}

fn component_attack_cost(e: &mut Engine, controller: u32, index: u32) -> f64 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_ac30,
        crate::ai::process_actions::combat_action_get_attack_cost(
            e,
            crate::word_as(controller),
            crate::word_as(index)
        )
    ))
    .f64()
}

pub(super) fn component_cost_with_attack(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    word: u32,
    index: u32,
) -> f32 {
    let cost = component_base_cost(e, this, controller, word);
    let attack = component_attack_cost(e, controller, index);
    f32::from_bits(
        crate::native::to_float(
            (crate::native::Main24::narrow(attack) + crate::native::Main24::narrow(cost)).wide(),
        )
        .to_bits(),
    )
}

fn component_new_procedure(e: &mut Engine, size: u32, _construct: u32) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_0890,
        super::run_009d0890::construct(e, crate::word_as(block))
    )
    .addr()
}

fn component_new_procedure_2(e: &mut Engine, size: u32, _construct: u32) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_3a00,
        construct(e, crate::word_as(block))
    )
    .addr()
}

fn component_new_procedure_3(e: &mut Engine, size: u32, _construct: u32) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_c0c0,
        super::run_009cc0c0::construct(e, crate::word_as(block))
    )
    .addr()
}

fn component_new_procedure_4(e: &mut Engine, size: u32, _construct: u32) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_adf0,
        combat_procedure_attack_grenade_construct(e, crate::word_as(block))
    )
    .addr()
}

fn component_new_procedure_5(e: &mut Engine, size: u32, _construct: u32, word_1: u32) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_a720,
        super::lifecycle::combat_procedure_switch_weapon_construct(
            e,
            crate::word_as(block),
            crate::word_as(word_1)
        )
    )
    .addr()
}

fn component_cost_unless_no_attack(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    word: u32,
    index: u32,
) -> f32 {
    const NO_COST: u32 = 0x0108_cb10;
    let attack = component_attack_cost(e, controller, index);
    let limit = engine_core::x87::x87_quiet(e.mem.f32(NO_COST));
    if f64::from(limit) <= attack {
        return limit;
    }
    crate::native::to_float(component_base_cost(e, this, controller, word))
}

fn component_new_procedure_6(e: &mut Engine, size: u32, _construct: u32) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_8b60,
        super::lifecycle::combat_procedure_search_construct(e, crate::word_as(block))
    )
    .addr()
}

fn component_new_procedure_7(e: &mut Engine, size: u32, _construct: u32, word_1: u32) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_aa10,
        super::lifecycle::combat_procedure_use_combat_item_construct(
            e,
            crate::word_as(block),
            crate::word_as(word_1)
        )
    )
    .addr()
}

fn component_location_for(e: &mut Engine, this: Ptr, second: u32) -> u32 {
    const FRAME_BYTES: u32 = 4;
    const FIELD_68: u32 = 0x68;
    const ARGUMENT: u32 = 0x1c;
    e.with_stack(FRAME_BYTES, |e, out| {
let key = e.mem.u32(second + FIELD_68);
if !(engine_core::typed_call!(crate::dispatch::FAMILY, 0x0085_3130, crate::dispatch::refs::map_lookup(e, crate::word_as(this), crate::word_as(key), crate::word_as(out))) != 0) {
let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))).addr();
let location = if block != 0 { engine_core::typed_call!(super::FAMILY, 0x0098_3380, super::operations::combatcovermap_construct(e, crate::word_as(Ptr::<()>::new(block)))).addr() } else { 0u32 };
e.mem.set_u32(out.addr(), location);
let flag = engine_core::typed_call!(crate::forms::FAMILY, 0x0067_8ce0, crate::forms::schedule::date(e, crate::word_as(second)));
engine_core::typed_call!(super::FAMILY, 0x0098_3400, super::fields::combatcovermap_write_u8_at_16(e, crate::word_as(Ptr::<()>::new(location)), crate::word_as(flag)); words Ptr::<()>::new(location), flag);
let key = e.mem.u32(second + FIELD_68);
engine_core::typed_call!(crate::save::FAMILY, 0x0084_4700, crate::save::refs::set_at(e, crate::word_as(this), crate::word_as(key), crate::word_as(location)));
}
e.mem.u32(out.addr())
})
}

fn component_copy_point(e: &mut Engine, to: Ptr, from: u32) {
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    for word in 0..COUNT {
        let value = e.mem.u32(from + VALUE * word);
        e.mem.set_u32(to.addr() + VALUE * word, value);
    }
}

fn component_group_count(e: &mut Engine, manager: u32) -> u32 {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(manager)); registers manager).u32()
}

fn component_group_at(e: &mut Engine, manager: u32, index: u32) -> u32 {
    let slot = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0087_7a30,
        engine_core::typed::leaf::array_element(e, manager, index)
    );
    e.mem.u32(slot)
}

fn component_clear_debug_geometry(e: &mut Engine, manager: u32) {
    const STEP: u32 = 0x38;
    const SLOT: u32 = 0xe8;
    let pointer = manager.wrapping_add(STEP);
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, pointer)
    )) != 0
    {
        let node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, pointer)
        );
        if engine_core::typed_call!(
            super::FAMILY,
            0x0096_11e0,
            super::actor_frame::word_at_18(e, crate::word_as(node))
        ) != 0
        {
            let node = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, pointer)
            );
            let parent = engine_core::typed_call!(
                super::FAMILY,
                0x0096_11e0,
                super::actor_frame::word_at_18(e, crate::word_as(node))
            );
            let child = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, pointer)
            );
            e.vcall(parent, SLOT, &args![child]);
        }
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(pointer), engine_core::Ptr::new(0))
    );
}

fn component_member_count(e: &mut Engine, group: u32) -> u32 {
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(group))
    )
}

fn component_actor_name(e: &mut Engine, actor: u32) -> u32 {
    const SLOT: u32 = 0x130;
    if e.call(0x0047_4cb0, &args![actor]).u32() != 0 {
        e.vcall(actor, SLOT, &args![]).u32()
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(actor))
        )
    }
}

fn component_group_at_2(e: &mut Engine, this: Ptr, i: u32) -> u32 {
    let slot = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0087_7a30,
        engine_core::typed::leaf::array_element(e, this, i)
    );
    e.mem.u32(slot)
}

fn component_step(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STRIDE: u32 = 4;
    let steps = e.mem.u32(this.addr());
    e.mem.u32(steps.wrapping_add(index.wrapping_mul(STRIDE)))
}

fn component_copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    const VALUE: u32 = 4;
    for i in 0..count {
        let word = e.mem.u32(from + VALUE * i);
        e.mem.set_u32(to + VALUE * i, word);
    }
}

fn component_combat_location_copy_ref_location(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 0x10;
    const P_REF: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, location| {
        let reference = e.mem.u32(this.byte_add(P_REF).addr());
        let result = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5650,
            crate::cell_refs::operations::tes_object_refr_get_world_location(
                e,
                crate::word_as(reference),
                crate::word_as(location)
            )
        )
        .addr();
        component_copy_words(e, this.addr(), result, ARGUMENT);
    });
}

fn component_time_stamp_word(e: &mut Engine, bits: u32) -> u32 {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, stamp| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(stamp),
                crate::word_as(bits)
            )
        );
        e.mem.u32(stamp.addr())
    })
}

pub(crate) fn component_game_time_bits(e: &mut Engine) -> u32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5dd0,
        crate::cell_refs::fields::extradataobjects_read_hit_clock(e)
    )
    .to_bits()
}

fn component_time_stamp(e: &mut Engine, delay: f32) -> u32 {
    const FRAME_BYTES: u32 = 4;
    let now = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_5dd0, crate::cell_refs::fields::extradataobjects_read_hit_clock(e); registers ).f64();
    let sum = crate::native::to_float(
        (crate::native::Main24::narrow(now)
            + crate::native::Main24::narrow(engine_core::x87::x87_m32(delay.to_bits())))
        .wide(),
    )
    .to_bits();
    e.with_stack(FRAME_BYTES, |e, local| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(local),
                crate::word_as(engine_core::x87::x87_quiet_bits(sum))
            )
        );
        e.mem.u32(local.addr())
    })
}

fn component_copy_point_2(e: &mut Engine, to: u32, from: u32) {
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    for k in 0..COUNT {
        let word = e.mem.u32(from.wrapping_add(VALUE * k));
        e.mem.set_u32(to.wrapping_add(VALUE * k), word);
    }
}

fn component_grenade_fields(e: &mut Engine, this: Ptr, at_point: bool, point: u32, high_arc: u8) {
    const GRENADE_VTABLE: u32 = 0x0109_09bc;
    const STEP: u32 = 0x10;
    const STEP_2: u32 = 0x14;
    const STEP_3: u32 = 0x18;
    const STEP_4: u32 = 0x24;
    const ZERO_POINT: u32 = 0x011f_426c;
    const STEP_5: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    let me = this.addr();
    e.mem.set_u32(me, GRENADE_VTABLE);
    e.mem.set_u32(me.wrapping_add(STEP), 0);
    e.mem.set_u8(me.wrapping_add(STEP_2), u8::from(at_point));
    component_copy_point_2(e, me.wrapping_add(STEP_3), point);
    component_copy_point_2(e, me.wrapping_add(STEP_4), ZERO_POINT);
    e.mem.set_u8(me.wrapping_add(STEP_5), high_arc);
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_6f60,
        super::lifecycle::construct_2(e, crate::word_as(this.byte_add(FIELD_34)))
    );
}

pub(crate) fn component_setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    e.mem.u32(value)
}

pub(super) fn component_controller_of(e: &mut Engine, this: Ptr) -> u32 {
    const P_COMBAT_CONTROLLER: u32 = 4;
    (Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr()))).addr()
}

pub(super) fn component_goal_within_reach(
    e: &mut Engine,
    this: Ptr,
    attacker: u32,
    target: u32,
    reach: f32,
    goal: u32,
    difference: u32,
) -> bool {
    const SLOT: u32 = 0x1f4;
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x008b_3840,
        super::actor_pathing::current_pathfinding_goal(
            e,
            crate::word_as(attacker),
            crate::word_as(goal)
        )
    ))
    .bool()
    {
        return false;
    }
    let extent = crate::native::to_float(engine_core::typed_call!(super::FAMILY, 0x009a_6770, super::combat_utilities::facing::get_attacker_target_extent_sum(e, crate::word_as(attacker), crate::word_as(target)); registers attacker, target).f64()).to_bits();
    let position = e.vcall(target, SLOT, &args![]).u32();
    let difference = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(goal),
            crate::word_as(difference),
            crate::word_as(position)
        )
    )
    .addr();
    let length = engine_core::typed_call!(crate::pathing::FAMILY, 0x0058_9850, crate::pathing::point::length_2d(e, crate::word_as(difference)); registers difference).f64();
    let distance = crate::native::to_float(
        (crate::native::Main24::narrow(length)
            - crate::native::Main24::narrow(engine_core::x87::x87_m32(extent)))
        .wide(),
    )
    .to_bits();
    e.inline_helper()
        .call(
            0x009c_efd0,
            &args![this, f32::from_bits(distance), reach, 0u32],
        )
        .bool()
}

fn component_copy_point_3(e: &mut Engine, from: u32, to: u32) {
    const COUNT: u32 = 3;
    const STEP: u32 = 4;
    for i in 0..COUNT {
        let word = e.mem.u32(from + i * STEP);
        e.mem.set_u32(to + i * STEP, word);
    }
}

fn component_print(text: u32, first: u32, second: u32, e: &mut Engine, line: u32) {
    const SLOT: u32 = 0x14;
    e.vcall(text, SLOT, &args![first, second, line]);
}

fn component_print_timer(
    t: u32,
    text: u32,
    first: u32,
    second: u32,
    e: &mut Engine,
    format: u32,
    timer: u32,
) {
    const SLOT: u32 = 0x14;
    let duration = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_9130,
        crate::pathing::search::second_float(e, crate::word_as(t + timer))
    );
    let elapsed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5e00,
        crate::cell_refs::reference_updates::extradataobjects_query(e, crate::word_as(t + timer))
    ))
    .f64();
    e.vcall(text, SLOT, &args![first, second, format, elapsed, duration]);
}

fn component_copy_words_2(e: &mut Engine, from: u32, to: u32, words: u32) {
    const STEP: u32 = 4;
    for i in 0..words {
        let word = e.mem.u32(from + i * STEP);
        e.mem.set_u32(to + i * STEP, word);
    }
}

fn component_edge_end_is_door(e: &mut Engine, filter: Ptr, navmesh: u32, triangle: u16) -> bool {
    const ARGUMENT: u32 = 0x1000;
    const FIELD_4: u32 = 4;
    let found = engine_core::typed_call!(crate::pathing::FAMILY, 0x0055_82f0, crate::pathing::navmesh::triangle(e, crate::word_as(navmesh), crate::word_as(u32::from(triangle))); words navmesh, u32::from(triangle)).addr();
    if !engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_1140,
        crate::pathing::navmesh::has_flags(e, crate::word_as(found), crate::word_as(ARGUMENT))
    ) {
        return false;
    }
    let info = engine_core::typed_call!(crate::pathing::FAMILY, 0x0069_9af0, crate::pathing::navmesh_util_doors::nav_mesh_get_closed_door_info_for_triangle(e, crate::word_as(navmesh), crate::word_as(u32::from(triangle))); words navmesh, u32::from(triangle)).addr();
    if info == 0 {
        return false;
    }
    let door = e.mem.u32(filter.addr() + FIELD_4);
    (e.mem.u32(info) == door) || (door == 0)
}

fn component_setting_float_2(e: &mut Engine, setting: u32) -> f32 {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    engine_core::x87::x87_quiet(e.mem.f32(value))
}

fn component_copy_point_4(e: &mut Engine, to: u32, from: u32) -> Ptr {
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    for i in 0..COUNT {
        let word = e.mem.u32(from + VALUE * i);
        e.mem.set_u32(to + VALUE * i, word);
    }
    Ptr::<()>::new(to)
}

fn component_resolve_actor(e: &mut Engine, id: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_ACTOR: u32 = 0x0118_46d4;
    if id == 0 {
        return 0;
    }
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
            crate::word_as(TYPE_ACTOR),
            0u32
        )
    )
}

// Typed from 006ec0d0
pub fn bst_common_message_queue_actor_pathing_message_try_push(
    e: &mut Engine,
    this: Ptr,
    message: Ptr,
) -> bool {
    const ARGUMENT: u32 = 0x14;
    component_try_locked_vcall(e, this, ARGUMENT, message)
}

// Typed from 006ec390
pub fn bst_common_message_queue_actor_pathing_message_try_pop(
    e: &mut Engine,
    this: Ptr,
    message: Ptr,
) -> bool {
    const ARGUMENT: u32 = 0x18;
    component_try_locked_vcall_2(e, this, ARGUMENT, message)
}

// Typed from 008c6f40
pub fn actor_value_cache_set_cached_actor_value_out_of_date(
    e: &mut Engine,
    this: Ptr,
    actor_value: i32,
) {
    const ACTOR_VALUE_COUNT: i32 = 0x4d;
    const STRIDE: u32 = 8;
    if (0..ACTOR_VALUE_COUNT).contains(&actor_value) {
        let entry = this
            .addr()
            .wrapping_add((u32::from_ne_bytes(actor_value.to_ne_bytes())).wrapping_mul(STRIDE));
        e.mem.set_u8(entry, 1);
        engine_core::typed_call!(
            crate::ai::FAMILY, 0x008c_6f70,
            crate::ai::package_data::invalidate_dependents(
                e, crate::word_as(this), u32::from_ne_bytes(actor_value.to_ne_bytes())
            ); inline
        );
    }
}

// Typed from 008c6ff0
pub fn ai_linear_task_thread_on_startup(e: &mut Engine, this: Ptr) {
    const HAVOK_THREAD: u32 = 0x50;
    const SLOT: u32 = 0xc;
    const THREAD_NAME: u32 = 0x0108_55c4;
    const SLOT_2: u32 = 4;
    const STACK_SIZE: u32 = 0x0003_2000;
    const STACK_BLOCK: u32 = 0x74;
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    let this = this.addr();
    let record = this.wrapping_add(HAVOK_THREAD);
    let memory = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_bfc0,
        crate::havok::fields::hk_memory_system_get_instance(e)
    );
    let flags = component_flags_word(e);
    e.vcall(memory, SLOT, &args![record, THREAD_NAME, flags]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_b930,
        crate::havok::lifecycle::hk_base_system_init_thread(e, crate::word_as(record))
    );
    let router = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(record))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0041_fd00,
        crate::magic::fields::non_actor_magic_caster_set_current_spell(
            e,
            crate::word_as(record),
            crate::word_as(router)
        )
    );
    let router = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(record))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4f60,
        super::fields::write_u32_at_18(e, crate::word_as(record), crate::word_as(router))
    );
    let router = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(record))
    );
    let block = e.vcall(router, SLOT_2, &args![STACK_SIZE]).u32();
    e.mem.set_u32(this.wrapping_add(STACK_BLOCK), block);
    let block = e.mem.u32(this.wrapping_add(STACK_BLOCK));
    let range = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, record)
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_70c0,
        super::lifecycle::ailineartaskthread_invoke_store_word(
            e,
            crate::word_as(Ptr::<()>::new(range)),
            crate::word_as(block),
            crate::word_as(STACK_SIZE)
        )
    );
    let data_handler = e.mem.u32(DATA_HANDLER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_2ee0,
        crate::forms::record_values::tes_data_handler_create_thread_safe_files(
            e,
            crate::word_as(data_handler)
        )
    );
}

// Typed from 008c7110
pub fn ai_linear_task_thread_on_shutdown(e: &mut Engine, this: Ptr) {
    const HAVOK_THREAD: u32 = 0x50;
    const STACK_BLOCK: u32 = 0x74;
    const SLOT: u32 = 8;
    const STACK_SIZE: u32 = 0x0003_2000;
    const SLOT_2: u32 = 0x10;
    let this = this.addr();
    let record = this.wrapping_add(HAVOK_THREAD);
    let router = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(record))
    );
    let block = e.mem.u32(this.wrapping_add(STACK_BLOCK));
    e.vcall(router, SLOT, &args![block, STACK_SIZE]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_b990,
        crate::havok::methods::hk_base_system_quit_thread(e)
    );
    let memory = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_bfc0,
        crate::havok::fields::hk_memory_system_get_instance(e)
    );
    let flags = component_flags_word(e);
    e.vcall(memory, SLOT_2, &args![record, flags]);
    let range = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, record)
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008c_70c0,
        super::lifecycle::ailineartaskthread_invoke_store_word(
            e,
            crate::word_as(Ptr::<()>::new(range)),
            0u32,
            0u32
        )
    );
}

// Typed from 008c7190
pub fn ai_linear_task_thread_run_linear_tasks(e: &mut Engine, this: Ptr) {
    const TASK_CALLBACK: u32 = 0x4c;
    let callback = e.mem.u32(this.addr().wrapping_add(TASK_CALLBACK));
    if callback != 0 {
        e.call(callback, &args![this]);
    }
}

// Typed from 008c7290
pub fn ai_linear_task_thread_manager_create_threads(e: &mut Engine, this: Ptr) {
    const STAGE_EVENTS: u32 = 0xc;
    const FIELD_3C: u32 = 0x3c;
    const VALUE: u32 = 4;
    const OTHER_EVENTS: u32 = 8;
    const FIELD_6C: u32 = 0x6c;
    const THREAD_COUNT_SETTING: u32 = 0x011c_3ea4;
    const LIMIT: i32 = 2;
    const FIRST_THREAD_PROCESSOR_SETTING: u32 = 0x011d_fb34;
    const FIRST_THREAD_TASK: u32 = 0x008c_7da0;
    const FIRST_THREAD_NAME: u32 = 0x0108_564c;
    const THREAD_STACK_SIZE: u32 = 0x0001_0000;
    const SECOND_THREAD_PROCESSOR_SETTING: u32 = 0x011d_fb18;
    const SECOND_THREAD_TASK: u32 = 0x008c_7f50;
    const SECOND_THREAD_NAME: u32 = 0x0108_5634;
    const SINGLE_THREAD_TASK: u32 = 0x008c_7bd0;
    const SINGLE_THREAD_NAME: u32 = 0x0108_561c;
    const FIRST_THREAD_ID: u32 = 0x011d_fa10;
    for i in 0..STAGE_EVENTS {
        let event = e.call(0x00fd_f0cc, &args![0u32, 1u32, 0u32, 0u32]).u32();
        e.mem.set_u32((this.addr() + FIELD_3C) + VALUE * i, event);
    }
    for i in 0..OTHER_EVENTS {
        let event = e.call(0x00fd_f0cc, &args![0u32, 1u32, 0u32, 0u32]).u32();
        e.mem.set_u32((this.addr() + FIELD_6C) + VALUE * i, event);
    }
    let count = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(THREAD_COUNT_SETTING))
    );
    if e.mem.i32(count) > LIMIT {
        let processor = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(
                e,
                crate::word_as(FIRST_THREAD_PROCESSOR_SETTING)
            )
        );
        let processor = e.mem.u32(processor);
        e.inline_helper().call(
            0x008c_74d0,
            &args![
                this,
                0i32,
                processor,
                FIRST_THREAD_TASK,
                Ptr::<()>::new(FIRST_THREAD_NAME),
                THREAD_STACK_SIZE
            ],
        );
        let processor = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(
                e,
                crate::word_as(SECOND_THREAD_PROCESSOR_SETTING)
            )
        );
        let processor = e.mem.u32(processor);
        e.inline_helper().call(
            0x008c_74d0,
            &args![
                this,
                1i32,
                processor,
                SECOND_THREAD_TASK,
                Ptr::<()>::new(SECOND_THREAD_NAME),
                THREAD_STACK_SIZE
            ],
        );
    } else {
        let processor = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(
                e,
                crate::word_as(FIRST_THREAD_PROCESSOR_SETTING)
            )
        );
        let processor = e.mem.u32(processor);
        e.inline_helper().call(
            0x008c_74d0,
            &args![
                this,
                0i32,
                processor,
                SINGLE_THREAD_TASK,
                Ptr::<()>::new(SINGLE_THREAD_NAME),
                THREAD_STACK_SIZE
            ],
        );
    }
    let first = e.mem.u32(this.addr());
    let id = crate::forms::unplaced_a_005::read_word_24(e, first);
    e.mem.set_u32(FIRST_THREAD_ID, id);
}

// Typed from 008c9ae0
pub fn ai_task_thread_manager_add_thread(e: &mut Engine, this: Ptr, processor: u32) {
    const FIELD_C: u32 = 0xc;
    const LIMIT: i32 = 3;
    const ARGUMENT: u32 = 0x78;
    const STEP: u32 = 4;
    const ARGUMENT_2: u32 = 0x0001_0000;
    const RECORD: u32 = 0x0108_5804;
    let count = e.mem.i32(this.addr() + FIELD_C);
    if count >= LIMIT {
        return;
    }
    let thread_addr = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let thread = Ptr::<()>::new(thread_addr);
    let constructed = if thread.is_null() {
        Ptr::<()>::NULL
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x008c_9bd0,
            super::lifecycle::ai_task_thread_constructor(
                e,
                crate::word_as(thread),
                crate::word_as(processor)
            )
        ))
        .ptr::<()>()
    };
    e.mem.set_u32(
        this.addr() + (u32::from_ne_bytes(count.to_ne_bytes()) * STEP),
        constructed.addr(),
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6430,
        crate::bs_core::bsthread_xenon::bs_thread_initialize(
            e,
            crate::word_as(constructed),
            crate::word_as(ARGUMENT_2),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6550,
        crate::bs_core::bsthread_xenon::bs_thread_set_thread_processor(
            e,
            crate::word_as(constructed),
            crate::word_as(processor)
        )
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6540,
        crate::bs_core::bsthread_xenon::bs_thread_set_name(
            e,
            crate::word_as(constructed),
            crate::word_as(RECORD)
        )
    );
    e.mem.set_i32(this.addr() + FIELD_C, count.wrapping_add(1));
}

// Typed from 008c9cf0
pub fn ai_task_queue_dequeue(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_40: u32 = 0x40;
    const FIELD_44: u32 = 0x44;
    const FIELD_18: u32 = 0x18;
    const STEP: u32 = 4;
    const LIMIT: i32 = 0xa;
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(e, crate::word_as(this), 0u32)
    );
    let mut value = 0u32;
    let count = e.mem.i32(this.addr() + FIELD_40);
    if count > 0 {
        let head = e.mem.i32(this.addr() + FIELD_44);
        value = e
            .mem
            .u32((this.addr() + FIELD_18) + (u32::from_ne_bytes(head.to_ne_bytes()) * STEP));
        e.mem.set_i32(this.addr() + FIELD_40, count.wrapping_sub(1));
        let mut next = head.wrapping_add(1);
        if next >= LIMIT {
            next = 0;
        }
        e.mem.set_i32(this.addr() + FIELD_44, next);
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(this))
    );
    value
}

// Typed from 008ca8d0
pub fn message_pool_push_free_node(e: &mut Engine, this: Ptr, node_slot: Ptr) {
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    component_pool_lock(e, this);
    let node = e.mem.u32(node_slot.addr());
    let head = e.mem.u32(this.addr() + FIELD_8);
    e.mem.set_u32(node + FIELD_C, head);
    e.mem.set_u32(this.addr() + FIELD_8, node);
    e.mem.set_u32(node_slot.addr(), 0);
    component_pool_unlock(e, this);
}

// Typed from 008ca940
pub fn message_pool_pop_free_node(e: &mut Engine, this: Ptr, out: Ptr) -> bool {
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    component_pool_lock(e, this);
    let head = e.mem.u32(this.addr() + FIELD_8);
    let found = head != 0;
    if found {
        e.mem.set_u32(out.addr(), head);
        let next = e.mem.u32(head + FIELD_C);
        e.mem.set_u32(this.addr() + FIELD_8, next);
        e.mem.set_u32(head + FIELD_C, 0);
    } else {
        e.mem.set_u32(out.addr(), 0);
    }
    component_pool_unlock(e, this);
    found
}

// Typed from 008d1670
pub fn bs_player_distance_check_controller_update(e: &mut Engine, this: Ptr, _unused_1: f32) {
    const ZERO: u32 = 0x0101_2060;
    const DISTANCE_REFERENCE: u32 = 0x011d_ea3c;
    const M_PK_TARGET: u32 = 0x2c;
    const TARGET_TYPE: u32 = 0x011f_4280;
    const FRAME_BYTES: u32 = 0xc;
    const SLOT: u32 = 0x1f4;
    const PFN_CALLBACK: u32 = 0x38;
    let check_distance = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_8120,
        crate::forms::fields::read_f32_at_34(e, crate::word_as(this))
    ));
    let zero = e.mem.f64(ZERO);
    if check_distance < zero {
        return;
    }
    if engine_core::typed_call!(
        super::FAMILY,
        0x009e_32d0,
        super::fields::detailedactorpathhandler_read_u32_at_38(e, crate::word_as(this))
    ) == 0
    {
        return;
    }
    let reference = e.mem.u32(DISTANCE_REFERENCE);
    if reference == 0 {
        return;
    }
    let target = Ptr::<()>::new(e.mem.u32(this.byte_add(M_PK_TARGET).addr()));
    let target = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, crate::word_as(TARGET_TYPE), crate::word_as(target))
    );
    if target == 0 {
        return;
    }
    let target_position = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(target))
    );
    let distance = e.with_stack(FRAME_BYTES, |e, offset| {
        let reference_position = e.vcall(reference, SLOT, &args![]).u32();
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(reference_position),
                crate::word_as(offset),
                crate::word_as(target_position)
            )
        );
        f64::from(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(offset))
        ))
    });
    let check_distance = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_8120,
        crate::forms::fields::read_f32_at_34(e, crate::word_as(this))
    ));
    if check_distance > distance {
        let callback = e.mem.u32(this.byte_add(PFN_CALLBACK).addr());
        e.call(callback, &args![target]);
    }
}

// Typed from 008d47f0
pub fn creature_query_get_base_object(e: &mut Engine, this: Ptr) -> f32 {
    const DOUBLE_ZERO: u32 = 0x0101_2060;
    const FALLBACK_SETTING: u32 = 0x011c_fabc;
    let mut value = crate::native::to_float(0.0f64).to_bits();
    let base = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if base != 0 {
        let result = engine_core::typed_call!(crate::magic::FAMILY, 0x0082_1640, crate::magic::fields::magicshaderhiteffect_read_f32_at_134(e, crate::word_as(base)); registers base).f64();
        value = crate::native::to_float(result).to_bits();
    }
    let zero = e.mem.f64(DOUBLE_ZERO);
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(value))) == zero {
        let setting = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(FALLBACK_SETTING))
        );
        value = engine_core::x87::x87_quiet_bits(e.mem.u32(setting));
    }
    f32::from_bits(engine_core::x87::x87_quiet_bits(value))
}

// Typed from 008d5e30
pub fn followerbarks_get_m_e_bark_type(e: &mut Engine, entry: Ptr) -> bool {
    const M_E_BARK_TYPE: u32 = 4;
    const CASE: u32 = 4;
    const QUARTER: u32 = 0x0102_90b0;
    const HALF: u32 = 0x0101_1588;
    const CASE_2: u32 = 5;
    const CASE_3: u32 = 6;
    const VALUES_OFFSET: u32 = 0xa4;
    const FIRST: u32 = 0x19;
    const COUNT: u32 = 0x1f;
    const SLOT: u32 = 0xc;
    const ZERO: u32 = 0x0101_2060;
    let speaker = (Ptr::<()>::new(e.mem.u32(entry.addr()))).addr();
    if speaker == 0 {
        return false;
    }
    match e.mem.u32(entry.byte_add(M_E_BARK_TYPE).addr()) {
        CASE => {
            let ratio = f64::from(component_health_ratio(e, speaker));
            let quarter = e.mem.f64(QUARTER);
            let half = e.mem.f64(HALF);
            (ratio > quarter) && (ratio <= half)
        }
        CASE_2 => {
            let ratio = f64::from(component_health_ratio(e, speaker));
            let quarter = e.mem.f64(QUARTER);
            ratio <= quarter
        }
        CASE_3 => {
            let values = speaker.wrapping_add(VALUES_OFFSET);
            for value in FIRST..COUNT {
                let current = f64::from(e.vcall(values, SLOT, &args![value]).f32());
                let zero = e.mem.f64(ZERO);
                if current == zero {
                    return true;
                }
            }
            false
        }
        _ => false,
    }
}

// Typed from 008d9fa0
pub fn high_process_high_copy(e: &mut Engine, this: Ptr, other: Ptr) {
    const F_PACKAGE_EVAL_TIMER: u32 = 0x2b4;
    const F_USE_ITEM_TIMER: u32 = 0x2b8;
    const F_HOLD_ATTACK_TIMER: u32 = 0x2bc;
    const B_ACTIVATE_ANIM: u32 = 0x375;
    const SLOT: u32 = 0x78;
    const B_IS_DOING_SAY_TO: u32 = 0x459;
    const FIELD_25C: u32 = 0x25c;
    const FIELD_260: u32 = 0x260;
    const P_BONE_LOD: u32 = 0x2e4;
    const I_LAST_BONE_LOD: u32 = 0x2e8;
    const I_HAS_HEALING_SPELL: u32 = 0x3ac;
    const I_HAS_HEALING_POTION: u32 = 0x3b0;
    const B_CURRENTLY_REANIMATING: u32 = 0x3b9;
    const P_LIP_SYNIC_ANIM: u32 = 0x3cc;
    const B_WAITING_FOR_LIP_FILE: u32 = 0x3d0;
    const P_DIALOG_TARGET: u32 = 0x370;
    const B_LIP_QUEQUED: u32 = 0x348;
    const B_PROCESS_GREET_SAY_TO: u32 = 0x29d;
    const B_EVALUATE_DETECTION: u32 = 0x270;
    const F_LIGHT_LEVEL: u32 = 0x3c4;
    const P_PATH_LOOK_AT_TARGET: u32 = 0x2ac;
    let t = this.addr();
    let o = other.addr();
    let eval_timer = engine_core::typed_call!(
        super::FAMILY,
        0x008d_a180,
        super::records::get_high_process_f_package_eval_timer(e, crate::word_as(other))
    );
    // The timer comes back on the x87 stack (`fld` at 008da18a) and is stored from it (`fstp` at
    // 008d9fb4): a signalling NaN lands quieted.
    e.mem.set_u32(
        t + F_PACKAGE_EVAL_TIMER,
        engine_core::x87::x87_quiet_bits(eval_timer.to_bits()),
    );
    let use_item = e.mem.f32(other.byte_add(F_USE_ITEM_TIMER).addr());
    e.mem
        .set_f32(this.byte_add(F_USE_ITEM_TIMER).addr(), use_item);
    let hold_attack = e.mem.f32(other.byte_add(F_HOLD_ATTACK_TIMER).addr());
    e.mem
        .set_f32(this.byte_add(F_HOLD_ATTACK_TIMER).addr(), hold_attack);
    let activate = e.mem.u8(other.byte_add(B_ACTIVATE_ANIM).addr());
    e.mem
        .set_u8(this.byte_add(B_ACTIVATE_ANIM).addr(), activate);
    let say_to = e.vcall(o, SLOT, &args![]).u8();
    e.mem
        .set_u8(this.byte_add(B_IS_DOING_SAY_TO).addr(), say_to);
    let source = e.mem.u32(o + FIELD_25C);
    let target = e.mem.u32(t + FIELD_25C);
    component_copy_list_items(e, source, target);
    let source = e.mem.u32(o + FIELD_260);
    let target = e.mem.u32(t + FIELD_260);
    component_copy_list_items(e, source, target);
    let v = Ptr::<()>::new(e.mem.u32(other.byte_add(P_BONE_LOD).addr()));
    e.mem.set_u32(this.byte_add(P_BONE_LOD).addr(), v.addr());
    let v = e.mem.u32(other.byte_add(I_LAST_BONE_LOD).addr());
    e.mem.set_u32(this.byte_add(I_LAST_BONE_LOD).addr(), v);
    let v = e.mem.u32(other.byte_add(I_HAS_HEALING_SPELL).addr());
    e.mem.set_u32(this.byte_add(I_HAS_HEALING_SPELL).addr(), v);
    let v = e.mem.u32(other.byte_add(I_HAS_HEALING_POTION).addr());
    e.mem.set_u32(this.byte_add(I_HAS_HEALING_POTION).addr(), v);
    let v = e.mem.u8(other.byte_add(B_CURRENTLY_REANIMATING).addr());
    e.mem
        .set_u8(this.byte_add(B_CURRENTLY_REANIMATING).addr(), v);
    let v = Ptr::<()>::new(e.mem.u32(other.byte_add(P_LIP_SYNIC_ANIM).addr()));
    e.mem
        .set_u32(this.byte_add(P_LIP_SYNIC_ANIM).addr(), v.addr());
    let v = e.mem.u8(other.byte_add(B_WAITING_FOR_LIP_FILE).addr());
    e.mem
        .set_u8(this.byte_add(B_WAITING_FOR_LIP_FILE).addr(), v);
    let v = Ptr::<()>::new(e.mem.u32(other.byte_add(P_DIALOG_TARGET).addr()));
    e.mem
        .set_u32(this.byte_add(P_DIALOG_TARGET).addr(), v.addr());
    let v = e.mem.u8(other.byte_add(B_LIP_QUEQUED).addr());
    e.mem.set_u8(this.byte_add(B_LIP_QUEQUED).addr(), v);
    let v = e.mem.u8(other.byte_add(B_PROCESS_GREET_SAY_TO).addr());
    e.mem
        .set_u8(this.byte_add(B_PROCESS_GREET_SAY_TO).addr(), v);
    let v = e.mem.u8(other.byte_add(B_EVALUATE_DETECTION).addr());
    e.mem.set_u8(this.byte_add(B_EVALUATE_DETECTION).addr(), v);
    let v = e.mem.f32(other.byte_add(F_LIGHT_LEVEL).addr());
    e.mem.set_f32(this.byte_add(F_LIGHT_LEVEL).addr(), v);
    let v = Ptr::<()>::new(e.mem.u32(other.byte_add(P_PATH_LOOK_AT_TARGET).addr()));
    e.mem
        .set_u32(this.byte_add(P_PATH_LOOK_AT_TARGET).addr(), v.addr());
}

// Typed from 008e3f00
pub fn high_process_guard_call_for_help(e: &mut Engine, _this: Ptr, actor: Ptr, argument: u32) {
    const GUARD_CALL_FOR_HELP_RADIUS_SETTING: u32 = 0x011c_dbec;
    const SLOT: u32 = 0x1f4;
    const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
    const ARGUMENT: u32 = 0x008e_3ea0;
    const PROCESS_LISTS_INSTANCE: u32 = 0x011e_0e80;
    const REFERENCE_LIST: u32 = 0x011e_025c;
    const SLOT_2: u32 = 0x100;
    const CALENDAR_INSTANCE: u32 = 0x011d_e7b8;
    const ONE_HOUR_BACK: u32 = 0x0101_2070;
    let a = actor.addr();
    let radius = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(
            e,
            crate::word_as(GUARD_CALL_FOR_HELP_RADIUS_SETTING)
        )
    );
    let first_radius = crate::native::to_float(f64::from(e.mem.i32(radius)));
    let first_position = e.vcall(a, SLOT, &args![]).u32();
    let radius = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(
            e,
            crate::word_as(GUARD_CALL_FOR_HELP_RADIUS_SETTING)
        )
    );
    let second_radius = crate::native::to_float(f64::from(e.mem.i32(radius)));
    let second_position = e.vcall(a, SLOT, &args![]).u32();
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
    );
    let handler = e.mem.u32(DATA_HANDLER_POINTER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_f280,
        crate::forms::components::tes_data_handler_enum_references_close_to_point(
            e,
            crate::word_as(handler),
            crate::word_as(cell),
            crate::word_as(second_position),
            crate::word_as(second_radius),
            crate::word_as(first_position),
            crate::word_as(first_radius),
            crate::word_as(ARGUMENT),
            crate::word_as(actor)
        )
    );
    let found = engine_core::typed_call!(
        super::FAMILY,
        0x0097_15c0,
        super::process_lists::send_actors_alarm(
            e,
            crate::word_as(PROCESS_LISTS_INSTANCE),
            crate::word_as(argument),
            crate::word_as(REFERENCE_LIST)
        )
    );
    let mut node = found;
    loop {
        if node == 0 {
            break;
        }
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(slot) == 0 {
            break;
        }
        let mut live_actor = 0u32;
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let reference = e.mem.u32(slot);
        if e.vcall(reference, SLOT_2, &args![]).bool() {
            let slot = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            live_actor = e.mem.u32(slot);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
        if (live_actor != 0)
            && (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                super::FAMILY,
                0x0093_1850,
                super::mobile_object::current_process_type(e, crate::word_as(live_actor))
            ))
            .u32()
                != 0)
        {
            let hour = engine_core::typed_call!(crate::save::FAMILY, 0x0086_7da0, crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR_INSTANCE)); registers CALENDAR_INSTANCE).f64();
            let earlier = (x87_step(hour) - e.mem.f64(ONE_HOUR_BACK)).single();
            let process = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x008d_8520,
                engine_core::typed::leaf::word_at_68(e, live_actor)
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0069_3d50,
                crate::dispatch::refs::set_hour(
                    e,
                    crate::word_as(process),
                    crate::word_as(earlier)
                )
            );
            let process_type = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                super::FAMILY,
                0x0093_1850,
                super::mobile_object::current_process_type(e, crate::word_as(live_actor))
            ))
            .u32();
            engine_core::typed_call!(
                super::FAMILY,
                0x0096_d470,
                super::process_lists::remove_reference(
                    e,
                    crate::word_as(PROCESS_LISTS_INSTANCE),
                    crate::word_as(live_actor),
                    crate::word_as(process_type)
                )
            );
            let process_type = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                super::FAMILY,
                0x0093_1850,
                super::mobile_object::current_process_type(e, crate::word_as(live_actor))
            ))
            .u32();
            engine_core::typed_call!(
                super::FAMILY,
                0x0096_d450,
                super::process_lists::add_reference(
                    e,
                    crate::word_as(PROCESS_LISTS_INSTANCE),
                    crate::word_as(live_actor),
                    crate::word_as(process_type),
                    0u32,
                    0u32,
                    0u32
                )
            );
        }
    }
    if found != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(found))
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(found), 1u32)
        );
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(REFERENCE_LIST))
    );
}

// Typed from 008f7350
pub fn high_process_finish_dying(e: &mut Engine, this: Ptr, actor: Ptr) {
    const CALENDAR: u32 = 0x011d_e7b8;
    const GLOBAL: u32 = 0x0103_5838;
    const GLOBAL_2: u32 = 0x0107_6f68;
    const SLOT: u32 = 0x1b8;
    const LIMIT: i32 = 0xe0;
    const GLOBAL_3: u32 = 0x0101_2054;
    const SLOT_2: u32 = 0x1c0;
    const SLOT_3: u32 = 0xd4;
    let node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
    )
    .addr();
    let mut dead = engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_a440, crate::havok::display_streams::query_request_state(e, crate::word_as(node), crate::word_as(1u32), crate::word_as(0u32)); words node, 1u32, 0u32);
    if dead {
        let last_hour = engine_core::typed_call!(
            crate::process::FAMILY,
            0x007d_f1f0,
            crate::process::levels::hour_last_processed(e, crate::word_as(this))
        );
        let hour = engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_7da0,
            crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR))
        );
        let diff = if last_hour <= hour {
            crate::native::to_float(f64::from(hour) - f64::from(last_hour))
        } else {
            ((x87_step(f64::from(last_hour)) + e.mem.f64(GLOBAL)) - f64::from(hour)).single()
        };
        let scale = f64::from(engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_7950,
            crate::save::calendar::calendar_get_time_scale(e, crate::word_as(CALENDAR))
        ));
        let limit = (x87_step(scale) * e.mem.f64(GLOBAL_2)).value();
        dead = f64::from(diff) < limit;
    }
    if e.vcall(this.addr(), SLOT, &args![]).u32() != 0 {
        let animation = e.vcall(this.addr(), SLOT, &args![]).u32();
        let sequence = engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(animation),
                1u32
            )
        )
        .addr();
        if sequence != 0 {
            let holder = engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0048_f7f0,
                crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
            )
            .addr();
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::animation::FAMILY,
                0x005f_2420,
                crate::animation::anim_group::kind(e, crate::word_as(holder))
            ))
            .i32()
                == LIMIT
            {
                let blend = e.mem.f32(GLOBAL_3);
                let length = engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0049_1090,
                    crate::animation::anim_object::sequence_length(e, crate::word_as(sequence))
                );
                engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0049_1180,
                    crate::animation::anim_object::update(
                        e,
                        crate::word_as(animation),
                        crate::word_as(actor),
                        crate::word_as(length),
                        crate::word_as(blend)
                    )
                );
            }
        }
    }
    if !dead {
        engine_core::typed_call!(
            super::FAMILY,
            0x008b_01c0,
            super::actor_reactions::do_death_stuff(e, crate::word_as(actor))
        );
        e.vcall(actor.addr(), SLOT_2, &args![]);
        e.vcall(actor.addr(), SLOT_3, &args![1u32]);
        let list = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(actor)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_d490,
            crate::extra_data::packages::set_rag_doll_data(
                e,
                crate::word_as(list),
                crate::word_as(actor)
            )
        );
    }
}

// Typed from 008ff0b0
pub fn high_process_find_special_idleto_play(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    idle: u32,
    reference: u32,
) -> u8 {
    const SLOT: u32 = 0x1f4;
    const FIELD_8: u32 = 8;
    const SLOT_2: u32 = 0x380;
    const SLOT_3: u32 = 0x218;
    const SLOT_4: u32 = 0x44;
    const ARGUMENT: u32 = 2;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_0900,
        crate::forms::fields::tes_idle_manager_set_used_item(e, crate::word_as(idle))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0940, crate::forms::fields::tes_idle_manager_set_used_item_activate(e, 1u8); words 1u32);
    let mut level = 0u32;
    if reference != 0 {
        let eye = engine_core::typed_call!(super::FAMILY, 0x008b_e940, super::actor_p6b::eye_level(e, crate::word_as(actor)); registers actor).f64();
        let location = e.vcall(actor, SLOT, &args![]).u32();
        let height = (x87_step(f64::from(e.mem.f32(location + FIELD_8))) + eye).value();
        let lowered = e.vcall(actor, SLOT_2, &args![]).f64();
        let limit = (x87_step(height) - lowered).single();
        let target_location = e.vcall(reference, SLOT, &args![]).u32();
        let target_height = e.mem.f32(target_location + FIELD_8);
        if (limit < target_height) || e.vcall(reference, SLOT_3, &args![]).bool() {
            level = 1;
        }
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_0920,
        crate::forms::fields::tes_idle_manager_set_used_item_level(e, crate::word_as(level))
    );
    let played = e
        .vcall(
            this.addr(),
            SLOT_4,
            &args![actor, 0u32, ARGUMENT, 1u32, 0u32, 1u32],
        )
        .u8();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_0900,
        crate::forms::fields::tes_idle_manager_set_used_item(e, 0u32)
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0940, crate::forms::fields::tes_idle_manager_set_used_item_activate(e, 0u8); words 0u32);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_0920,
        crate::forms::fields::tes_idle_manager_set_used_item_level(e, crate::word_as(u32::MAX))
    );
    played
}

// Typed from 00900420
pub fn high_process_temp_mod_actor_value(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32) {
    engine_core::typed_call!(
        super::FAMILY,
        0x0092_ce70,
        super::middle_low_process::temp_mod_actor_value(
            e,
            crate::word_as(this),
            crate::word_as(a),
            crate::word_as(b),
            crate::word_as(c)
        )
    );
    component_invalidate_cached_value(e, this.addr(), b);
}

// Typed from 009004f0
pub fn high_process_temp_mod_actor_value_ov2(e: &mut Engine, this: Ptr, a: u32, b: u32, c: f32) {
    engine_core::typed_call!(
        super::FAMILY,
        0x0092_cec0,
        super::middle_low_process::temp_mod_actor_value_float(
            e,
            crate::word_as(this),
            crate::word_as(a),
            crate::word_as(b),
            crate::word_as(c)
        )
    );
    component_invalidate_cached_value(e, this.addr(), b);
}

// Typed from 009005d0
pub fn high_process_damage_mod_actor_value(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32) {
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_7430,
        super::middle_low_process::damage_mod_actor_value(
            e,
            crate::word_as(this),
            crate::word_as(a),
            crate::word_as(b),
            crate::word_as(c)
        )
    );
    component_invalidate_cached_value(e, this.addr(), b);
}

// Typed from 009006a0
pub fn high_process_damage_mod_actor_value_ov2(e: &mut Engine, this: Ptr, a: u32, b: u32, c: f32) {
    engine_core::typed_call!(
        super::FAMILY,
        0x0092_cf30,
        super::middle_low_process::damage_mod_actor_value_ov2(
            e,
            crate::word_as(this),
            crate::word_as(a),
            crate::word_as(b),
            crate::word_as(c)
        )
    );
    component_invalidate_cached_value(e, this.addr(), b);
}

// Typed from 00900c20
pub fn high_process_get_leveled_spells(e: &mut Engine, this: Ptr, actor: u32, flag: u8) -> Ptr {
    const FIELD_3B4: u32 = 0x3b4;
    const FIELD_7C: u32 = 0x7c;
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0x18;
    const LIMIT: u32 = 4;
    let base = this.addr();
    if (actor == 0)
        || (engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(actor))
        ) == 0)
    {
        return Ptr::<()>::new(0);
    }
    if e.mem.u32(base + FIELD_3B4) != 0 {
        return Ptr::<()>::new(e.mem.u32(base + FIELD_3B4));
    }
    let form = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(actor))
    );
    let mut outer = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_d150,
        crate::animation::transform::rotate_of(e, crate::word_as(form + FIELD_7C))
    )
    .addr();
    while (outer != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, outer)
        )))
    {
        let entry = super::components::component_list_item(e, outer);
        if entry != 0 {
            let expanded = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_c1d0,
                crate::forms::leveled_picks::fn_0050c1d0(
                    e,
                    crate::word_as(entry),
                    crate::word_as(actor)
                )
            );
            let mut inner = expanded;
            while (inner != 0)
                && (!(engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0082_56d0,
                    engine_core::typed::leaf::both_words_zero(e, inner)
                )))
            {
                let spell = super::components::component_list_item(e, inner);
                if spell != 0 {
                    let kind = e.vcall(spell + FIELD_18, SLOT, &args![]).u32();
                    if kind != LIMIT {
                        let mut accept = true;
                        if e.vcall(spell + FIELD_18, SLOT, &args![]).u32() == 1 {
                            accept = flag != 0;
                        }
                        if accept {
                            if e.mem.u32(base + FIELD_3B4) == 0 {
                                let list = component_new_simple_list(e);
                                e.mem.set_u32(base + FIELD_3B4, list);
                            }
                            let list = e.mem.u32(base + FIELD_3B4);
                            component_list_append(e, list, spell);
                        }
                    }
                }
                inner = crate::scripts::run::list_next(e, inner);
            }
            if expanded != 0 {
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0047_0470,
                    crate::scene::containers::list_clear(e, crate::word_as(expanded))
                );
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0047_02f0,
                    crate::scene::containers::list_delete(e, crate::word_as(expanded), 1u32)
                );
            }
        }
        outer = crate::scripts::run::list_next(e, outer);
    }
    Ptr::<()>::new(e.mem.u32(base + FIELD_3B4))
}

// Typed from 00905330
pub fn remove_list_item_by_pointer(e: &mut Engine, this: Ptr, item_slot: Ptr) {
    const NEXT: u32 = 4;
    let head = this.addr();
    let item = e.mem.u32(item_slot.addr());
    if (item == 0) || super::components::component_list_is_empty(e, head) {
        return;
    }
    let mut node = head;
    let mut previous = head;
    while (node != 0) && (e.mem.u32(node) != item) {
        previous = node;
        node = e.mem.u32(node + NEXT);
    }
    if node == 0 {
        return;
    }
    if node == head {
        let second = e.mem.u32(head + NEXT);
        if second != 0 {
            let after = e.mem.u32(second + NEXT);
            e.mem.set_u32(head + NEXT, after);
            let moved = e.mem.u32(second);
            e.mem.set_u32(head, moved);
            e.mem.set_u32(second + NEXT, 0);
            super::process_lists::list_delete(e, second);
        } else {
            e.mem.set_u32(head, 0);
        }
    } else {
        let after = e.mem.u32(node + NEXT);
        e.mem.set_u32(previous + NEXT, after);
        e.mem.set_u32(node + NEXT, 0);
        super::process_lists::list_delete(e, node);
    }
}

// Typed from 009054a0
pub fn bst_common_message_queue_actor_pathing_message_push(
    e: &mut Engine,
    this: Ptr,
    message: Ptr,
) -> bool {
    const ARGUMENT: u32 = 0x14;
    component_locked_vcall_spinning(e, this, ARGUMENT, message)
}

// Typed from 00905510
pub fn bst_common_message_queue_actor_pathing_message_pop(
    e: &mut Engine,
    this: Ptr,
    message: Ptr,
) -> bool {
    const ARGUMENT: u32 = 0x18;
    component_locked_vcall_spinning_2(e, this, ARGUMENT, message)
}

// Typed from 00907ab0
pub fn low_process_should_update_combat_controller_or_end_combat(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    out: u32,
) -> bool {
    const SLOT: u32 = 0x328;
    const ARGUMENT: u32 = 0x400;
    const SLOT_2: u32 = 0x5a0;
    const SLOT_3: u32 = 0x5a8;
    const SLOT_4: u32 = 0x4ec;
    const SLOT_5: u32 = 0x118;
    const SLOT_6: u32 = 0x810;
    const SLOT_7: u32 = 0x814;
    const SLOT_8: u32 = 0x5a4;
    const SLOT_9: u32 = 0x4e8;
    const SLOT_10: u32 = 0x11c;
    const SLOT_11: u32 = 0x598;
    const SLOT_12: u32 = 0x48;
    const RECORD: u32 = 0x8000_0000;
    let base = this.addr();
    let extra = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    let package = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_cb10,
        crate::extra_data::packages::package(e, crate::word_as(extra))
    );
    if package == 0 {
        e.mem.set_u32(out, 0);
        return false;
    }
    let extra = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_cb40,
        crate::extra_data::packages::package_index(e, crate::word_as(extra))
    ))
    .u32();
    if engine_core::typed_call!(
        super::FAMILY,
        0x0090_7960,
        super::low_process::should_stop_combat_controller_to_finish_package(
            e,
            crate::word_as(this),
            crate::word_as(package),
            crate::word_as(index)
        )
    ) {
        e.vcall(base, SLOT, &args![1u32]);
        e.mem.set_u32(out, 0);
        return true;
    }
    if engine_core::typed_call!(
        super::FAMILY,
        0x0090_79f0,
        super::low_process::update_package_target_for_combat(
            e,
            crate::word_as(this),
            crate::word_as(actor),
            crate::word_as(package)
        )
    ) {
        e.mem.set_u32(out, package);
        return false;
    }
    let kind = engine_core::typed_call!(
        super::FAMILY,
        0x0096_11e0,
        super::actor_frame::word_at_18(e, crate::word_as(package))
    );
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0096_a820,
        procedure_get_procedure_count(e, crate::word_as(kind))
    ))
    .u32();
    let extra = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_cae0,
        crate::extra_data::packages::set_package_index(
            e,
            crate::word_as(extra),
            crate::word_as(count.wrapping_sub(1))
        )
    );
    let extra = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    e.call(0x005a_c750, &args![package, extra, ARGUMENT]);
    e.vcall(base, SLOT_2, &args![actor, package]);
    e.vcall(base, SLOT_3, &args![1u32]);
    e.vcall(base, SLOT_4, &args![1u32]);
    e.vcall(base, SLOT_5, &args![1u32]);
    let extra = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_cbd0, crate::extra_data::packages::set_package_action_complete(e, crate::word_as(extra), 1u8); words extra, 1u32);
    let next = engine_core::typed_call!(
        super::FAMILY,
        0x0088_1450,
        super::actor_core_packages::package(e, crate::word_as(actor))
    );
    if ((next == 0) || (next == package))
        || (!engine_core::typed_call!(super::FAMILY, 0x0090_78d0, super::low_process::should_use_combat_controller_for_package(e, crate::word_as(this), crate::word_as(next), 1u8); words this, next, 1u32))
    {
        e.mem.set_u32(out, 0);
        return false;
    }
    let mut target = e.vcall(base, SLOT_6, &args![actor, next]).u32();
    if target == 0 {
        target = e.vcall(base, SLOT_7, &args![actor, next, 0u32]).u32();
    }
    e.vcall(base, SLOT_3, &args![0u32]);
    e.vcall(base, SLOT_4, &args![0u32]);
    e.vcall(base, SLOT_5, &args![0u32]);
    let extra = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    let done_once = u32::from(e.vcall(base, SLOT_8, &args![]).u8());
    let target_activated = u32::from(e.vcall(base, SLOT_9, &args![]).u8());
    let action_complete = u32::from(e.vcall(base, SLOT_10, &args![]).u8());
    engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_c930, crate::extra_data::packages::set_package(e, crate::word_as(extra), crate::word_as(next), crate::word_as(0u32), crate::word_as(target), crate::word_as(action_complete), crate::word_as(target_activated), crate::word_as(done_once)); words extra, next, 0u32, target, action_complete, target_activated, done_once);
    let kind = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(next))
    ))
    .u32();
    let data = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_6ca0,
        crate::ai::package_data::create_package_data(e, crate::word_as(kind))
    )
    .addr();
    if data != 0 {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_11d0,
            crate::extra_data::rooms::set_actor_package_data(
                e,
                crate::word_as(extra),
                crate::word_as(data)
            )
        );
    }
    e.vcall(base, SLOT_11, &args![actor, next]);
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_79f0,
        super::low_process::update_package_target_for_combat(
            e,
            crate::word_as(this),
            crate::word_as(actor),
            crate::word_as(next)
        )
    );
    e.vcall(actor, SLOT_12, &args![RECORD]);
    e.mem.set_u32(out, next);
    false
}

// Typed from 0091aca0
pub fn middle_high_process_set_target_for_package(e: &mut Engine, this: Ptr, actor: u32) -> bool {
    const SLOT: u32 = 0x12c;
    const SLOT_2: u32 = 0x27c;
    const LIMIT: u32 = 0xc;
    const LIMIT_2: u32 = 0xd;
    const SLOT_3: u32 = 0x810;
    const ARGUMENT: u32 = 0x40;
    let p = this.addr();
    e.vcall(p, SLOT, &args![0u32]);
    let running = e.vcall(p, SLOT_2, &args![]).u32();
    if running == 0 {
        return false;
    }
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0067_1d10,
        engine_core::typed::leaf::word_at_30(e, running)
    )) == 0
    {
        let kind = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(running))
        ))
        .u32();
        if (kind != LIMIT)
            && (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(running))
            ))
            .u32()
                != LIMIT_2)
        {
            return false;
        }
    }
    let target = e.vcall(p, SLOT_3, &args![actor, running]).u32();
    e.vcall(p, SLOT, &args![target]);
    if e.mem.u32(p.wrapping_add(ARGUMENT)) == 0 {
        return false;
    }
    let target = e.mem.u32(p.wrapping_add(ARGUMENT));
    if engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0057_6d30,
        engine_core::typed::leaf::form_flag_200000(e, target)
    ) {
        e.vcall(p, SLOT, &args![0u32]);
        return false;
    }
    let target = e.mem.u32(p.wrapping_add(ARGUMENT));
    if engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_0d80,
        engine_core::typed::leaf::form_flag_20(e, target)
    ) {
        let list = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(target)
            )
        );
        if engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_c8d0,
            crate::extra_data::cell_data::reference_pointer(e, crate::word_as(list))
        ) != 0
        {
            let target = e.mem.u32(p.wrapping_add(ARGUMENT));
            let list = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(target)
                )
            );
            let pointer = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_c8d0,
                crate::extra_data::cell_data::reference_pointer(e, crate::word_as(list))
            );
            e.vcall(p, SLOT, &args![pointer]);
        }
    }
    let target = e.mem.u32(p.wrapping_add(ARGUMENT));
    component_store_last_seen(e, p, target);
    let target = e.mem.u32(p.wrapping_add(ARGUMENT));
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(target), 1u8); words target, 1u32);
    true
}

// Typed from 0091d790
pub fn middle_high_process_process_eat_one_hour(e: &mut Engine, this: Ptr, actor: u32) -> bool {
    const SLOT: u32 = 0x288;
    let food = engine_core::typed_call!(
        super::FAMILY,
        0x0089_1d30,
        super::actor_p2_items::best_food_item(e, crate::word_as(actor))
    );
    if food != 0 {
        let extra = component_first_extra_list(e, food);
        let form = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, food)
        );
        engine_core::typed_call!(super::FAMILY, 0x008c_1de0, super::actor_magic::eat(e, crate::word_as(actor), crate::word_as(form), crate::word_as(extra), true); words actor, form, extra, 1u32);
        e.vcall(this.addr(), SLOT, &args![actor, 1u32]);
    }
    false
}

// Typed from 00920b80
pub fn middle_high_process_clear_knock_state(e: &mut Engine, this: Ptr, actor: u32) {
    const FIELD_13C: u32 = 0x13c;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const SLOT: u32 = 0x234;
    const SLOT_2: u32 = 0x4c;
    const ARGUMENT: u32 = 4;
    let p = this.addr();
    if i8::from_ne_bytes(e.mem.u8(p + FIELD_13C).to_ne_bytes()) == 0 {
        return;
    }
    if component_actor_fatigue(e, actor) < e.mem.f64(ZERO_DOUBLE) {
        return;
    }
    if e.vcall(actor, SLOT, &args![]).bool() {
        return;
    }
    let holder = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
    )
    .addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_f210,
        crate::havok::ragdoll_motion::set_fixed(
            e,
            crate::word_as(holder),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    ; words holder, 0u32, 1u32);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_bdf0,
        crate::havok::blend_controller::fn_00c9bdf0(
            e,
            crate::word_as(holder),
            crate::word_as(1.0f32.to_bits())
        )
    );
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_d490,
        crate::extra_data::packages::set_rag_doll_data(e, crate::word_as(list), 0u32)
    );
    e.vcall(actor, SLOT_2, &args![ARGUMENT]);
    component_clear_face_animation(e, actor, 0);
    e.mem.set_u8(p + FIELD_13C, 0);
    component_release_weapon_nodes(e, p, actor);
}

// Typed from 00928510
pub fn middle_high_process_load_sit_sleep_idle(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    animation: u32,
) {
    const FIELD_140: u32 = 0x140;
    const SLOT: u32 = 0x1d0;
    const FIELD_144: u32 = 0x144;
    const SLOT_2: u32 = 0x84;
    const FIELD_13D: u32 = 0x13d;
    const CASE: u8 = 4;
    const CASE_2: u8 = 6;
    const CASE_3: u8 = 9;
    const VALUE: u8 = 6;
    const PLAYER: u32 = 0x011d_ea3c;
    const IDLE_MANAGER: u32 = 0x011c_b6a0;
    const FIELD_148: u32 = 0x148;
    const SLOT_3: u32 = 0x2b4;
    const SLOT_4: u32 = 0x28c;
    const IDLE_BLEND_RATE: u32 = 0x0101_e2bc;
    const SLOT_5: u32 = 0x2e0;
    const FIELD_410: u32 = 0x410;
    const RECORD: u32 = 0x0800_0000;
    let p = this.addr();
    let reference = e.mem.u32(p + FIELD_140);
    if reference == 0 {
        return;
    }
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    let model = e.vcall(reference, SLOT, &args![]).u32();
    let markers = engine_core::typed_call!(crate::scene::FAMILY, 0x00c5_4400, crate::scene::bsfurnituremarker::bs_furniture_marker_find(e,crate::word_as(model)); registers model).u32();
    if (markers == 0) || (u32::from(e.mem.u8(p + FIELD_144)) >= engine_core::typed_call!(crate::forms::FAMILY, 0x0050_9490, crate::forms::lifecycle::tesfurniture_query_forward(e, crate::word_as(markers)); registers markers).u32()) {
e.vcall(p, SLOT_2, &args![actor]);
return;
}
    let saved_state = e.mem.u8(p + FIELD_13D);
    match saved_state {
        1..=CASE => e.mem.set_u8(p + FIELD_13D, 1),
        CASE_2..=CASE_3 => e.mem.set_u8(p + FIELD_13D, VALUE),
        _ => {}
    };
    let state = e.mem.u8(p + FIELD_13D);
    engine_core::typed_call!(
        super::FAMILY,
        0x0092_0fb0,
        super::fields::middlehighprocess_write_u32_at_1ac(
            e,
            crate::word_as(actor),
            u32::from(state)
        )
    );
    if e.mem.u8(p + FIELD_13D) != 0 {
        let index = u32::from(e.mem.u8(p + FIELD_144));
        let reference = e.mem.u32(p + FIELD_140);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8020,
            crate::cell_refs::object_refr_p2::tes_object_refr_set_marker_used(
                e,
                crate::word_as(reference),
                crate::word_as(index),
                crate::word_as(1u32)
            )
        );
        let mut lighting = 0u8;
        let player = e.mem.u32(PLAYER);
        if actor == player {
            lighting = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x004e_af60,
                crate::game_update::readers::third_person(e, crate::word_as(player))
            );
            let flag = u32::from(lighting == 0);
            let current = engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), crate::word_as(flag)); words player, flag);
            if animation != current {
                engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_4210, crate::scripts::lifecycle::tesscriptfunctions_initialize_field_64c(e, crate::word_as(player), crate::word_as(flag)); words player, flag);
            }
        }
        let manager = e.mem.u32(IDLE_MANAGER);
        let reference = e.mem.u32(p + FIELD_140);
        let idle = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_0950,
            crate::forms::idle_manager::idle_to_play(
                e,
                crate::word_as(manager),
                crate::word_as(actor),
                crate::word_as(reference)
            )
        );
        if idle != 0 {
            let section = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_f160,
                crate::forms::methods::tes_idle_form_get_idle_anim_group_section(
                    e,
                    crate::word_as(idle)
                )
            );
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_8030,
                crate::animation::special::special_idle_replace(
                    e,
                    crate::word_as(animation),
                    crate::word_as(idle),
                    crate::word_as(actor),
                    crate::word_as(section)
                )
            );
        }
        if actor == player {
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_4210, crate::scripts::lifecycle::tesscriptfunctions_initialize_field_64c(e, crate::word_as(player), crate::word_as(u32::from(lighting))); words player, u32::from(lighting));
        }
    }
    e.mem.set_u8(p + FIELD_13D, saved_state);
    let marker_byte = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_94b0, crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(p + FIELD_148)); registers p + FIELD_148).u32();
    let reference = e.mem.u32(p + FIELD_140);
    let reserved = e.vcall(p, SLOT_3, &args![reference, marker_byte]).u8();
    let controller = e.vcall(p, SLOT_4, &args![]).u32();
    if (reserved != 0) && (e.mem.u8(p + FIELD_13D) != 0) {
        let blend = engine_core::x87::x87_quiet_bits(e.mem.u32(IDLE_BLEND_RATE));
        e.vcall(actor, SLOT_5, &args![blend]);
        engine_core::typed_call!(super::FAMILY, 0x0093_1fb0, super::mobile_object::set_chase_bip(e, crate::word_as(actor), 1u8); words actor, 1u32);
        if controller != 0 {
            engine_core::typed_call!(crate::env::FAMILY, 0x0062_9670, crate::env::loadedareabound::fn_00629670(e, crate::word_as(controller + FIELD_410), crate::word_as(RECORD), true); words controller + FIELD_410, RECORD, 1u32);
        }
    } else {
        e.vcall(actor, SLOT_5, &args![0u32]);
        engine_core::typed_call!(super::FAMILY, 0x0093_1fb0, super::mobile_object::set_chase_bip(e, crate::word_as(actor), 0u8); words actor, 0u32);
        if controller != 0 {
            engine_core::typed_call!(crate::env::FAMILY, 0x0062_9670, crate::env::loadedareabound::fn_00629670(e, crate::word_as(controller + FIELD_410), crate::word_as(RECORD), false); words controller + FIELD_410, RECORD, 0u32);
        }
    }
    let state = e.mem.u8(p + FIELD_13D);
    engine_core::typed_call!(
        super::FAMILY,
        0x0092_0fb0,
        super::fields::middlehighprocess_write_u32_at_1ac(
            e,
            crate::word_as(actor),
            u32::from(state)
        )
    );
}

// Typed from 00929570
pub fn middle_high_process_set_aim_sequence(e: &mut Engine, this: Ptr, index: u32, sequence: u32) {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x1c4;
    let p = this.addr();
    e.mem.set_u32(
        p.wrapping_add(index.wrapping_mul(STRIDE))
            .wrapping_add(STEP),
        sequence,
    );
    if sequence != 0 {
        let value = if index == 0 { 1.0f32 } else { 0.0f32 };
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_5480,
            crate::animation::anim_object::set_sequence_weight(
                e,
                crate::word_as(sequence),
                crate::word_as(value.to_bits())
            )
        );
    }
}

// Typed from 0092a980
pub fn middlehighprocess_get_first(_e: &mut Engine, kind: u32) -> bool {
    const FIRST: i32 = 2;
    const LIMIT: i32 = 3;
    !((FIRST..=LIMIT).contains(&(i32::from_ne_bytes(kind.to_ne_bytes()))))
}

// Typed from 0092b970
pub fn middle_high_process_store_dismembered_limb_node(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    node: u32,
) {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x1dc;
    const FIELD_218: u32 = 0x218;
    const FIELD_21C: u32 = 0x21c;
    let p = this.addr();
    e.mem.set_u32(
        p.wrapping_add(index.wrapping_mul(STRIDE))
            .wrapping_add(STEP),
        node,
    );
    if index == 1 {
        e.mem.set_u32(p + FIELD_218, 0);
    }
    if index == 0 {
        e.mem.set_u32(p + FIELD_21C, 0);
    }
}

// Typed from 0092c400
pub fn middle_high_process_set_last_hit_data(e: &mut Engine, this: Ptr, hit: u32) {
    const ARGUMENT: u32 = 0x240;
    const FIELD_240: u32 = 0x240;
    let p = this.addr();
    component_make_hit_data(e, p, ARGUMENT);
    let data = e.mem.u32(p + FIELD_240);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009b_4ec0,
        crate::ai::combat_procedures::hit_data_copy(e, crate::word_as(data), crate::word_as(hit))
    );
}

// Typed from 0092c540
pub fn middle_high_process_set_last_attack_hit_data(e: &mut Engine, this: Ptr, hit: u32) {
    const ARGUMENT: u32 = 0x254;
    const FIELD_254: u32 = 0x254;
    let p = this.addr();
    component_make_hit_data(e, p, ARGUMENT);
    let data = e.mem.u32(p + FIELD_254);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009b_4ec0,
        crate::ai::combat_procedures::hit_data_copy(e, crate::word_as(data), crate::word_as(hit))
    );
}

// Typed from 00937810
pub fn modifierlist_get(_e: &mut Engine, value: f32, delta: f32, mode: u32) -> f64 {
    let mut sum = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(value.to_bits()),
        ))) + crate::native::Main24::narrow(engine_core::x87::x87_m32(delta.to_bits())))
        .wide(),
    )
    .to_bits();
    match mode {
        0 => {
            if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(sum))) > 0.0f64 {
                sum = crate::native::to_float(0.0f64).to_bits();
            }
        }
        1 if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(sum))) < 0.0f64 => {
            sum = crate::native::to_float(0.0f64).to_bits();
        }
        _ => {}
    };
    f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(sum)))
}

// Typed from 00937f40
pub fn modifierlist_update_free(e: &mut Engine, this: Ptr) {
    const FAST_SLOT_COUNT: u32 = 0x011e_0750;
    const STRIDE: u32 = 4;
    const FIELD_1: i32 = 1;
    if (e.mem.u32(FAST_SLOT_COUNT) == 0) || (e.mem.u32(this.addr()) == 0) {
        return;
    }
    let mut i = 0i32;
    while i < i32::from_ne_bytes(e.mem.u32(FAST_SLOT_COUNT).to_ne_bytes()) {
        let at = e
            .mem
            .u32(this.addr())
            .wrapping_add((u32::from_ne_bytes(i.to_ne_bytes())).wrapping_mul(STRIDE));
        let modifier = e.mem.u32(at);
        if modifier != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(modifier))
            );
        }
        i += FIELD_1;
    }
    let array = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(array))
    );
    e.mem.set_u32(this.addr(), 0);
}

// Typed from 00938060
pub fn modifierlist_clear(e: &mut Engine, this: Ptr, kind: i32) {
    const ACTOR_VALUE_COUNT: i32 = 0x4d;
    const FAST_SLOT_INDEX: u32 = 0x011e_0618;
    const STRIDE: u32 = 4;
    if !((0..ACTOR_VALUE_COUNT).contains(&kind)) {
        return;
    }
    if e.mem.u32(this.addr()) == 0 {
        return;
    }
    let index_at =
        FAST_SLOT_INDEX.wrapping_add((u32::from_ne_bytes(kind.to_ne_bytes())).wrapping_mul(STRIDE));
    if e.mem.i32(index_at) >= ACTOR_VALUE_COUNT {
        return;
    }
    let slot = component_slot_at(index_at, this, e);
    if e.mem.u32(slot) == 0 {
        return;
    }
    let slot = component_slot_at(index_at, this, e);
    let modifier = e.mem.u32(slot);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(modifier))
    );
    let slot = component_slot_at(index_at, this, e);
    e.mem.set_u32(slot, 0);
}

// Typed from 0094df80
pub fn playercharacter_update_setting_float_pointer(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 4;
    const MAGIC_CASTER: u32 = 0x88;
    const CALENDAR: u32 = 0x011d_e7b8;
    const SECONDS_PER_HOUR: u32 = 0x0101_2640;
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const WAIT_STEP_ACTIVE: u32 = 0x011a_3b30;
    const PROCESS_LOCK_ENABLED: u32 = 0x011f_1220;
    const PROCESS_LOCK: u32 = 0x011f_11a0;
    const WAIT_UPDATE_TIME: u32 = 0x0108_4838;
    const MAGIC_TARGET: u32 = 0x94;
    const PLAYER_POINTER: u32 = 0x011d_ea3c;
    const ACTOR_VALUE_OWNER: u32 = 0xa4;
    const SLOT: u32 = 0xc;
    const ARGUMENT_2: u32 = 0x4b;
    const ACTOR_VALUE_4B_LIMIT_SETTING: u32 = 0x011d_0c24;
    const SLOT_2: u32 = 0x3a4;
    const TIMER_SOURCE: u32 = 0x011f_6394;
    const SKY_HOLDER_POINTER: u32 = 0x011d_ea10;
    const I_SLEEP_TIME: u32 = 0x654;
    const B_IS_SLEEPING: u32 = 0x658;
    let player = this.addr();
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
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_5b00,
        crate::magic::magic_caster::magic_caster_interrupt_cast(
            e,
            crate::word_as(player + MAGIC_CASTER)
        )
    );
    let time_scale = engine_core::typed_call!(crate::save::FAMILY, 0x0086_7950, crate::save::calendar::calendar_get_time_scale(e, crate::word_as(CALENDAR)); registers CALENDAR).f64();
    let seconds_per_hour = e.mem.f64(SECONDS_PER_HOUR);
    let step = (x87_step(seconds_per_hour) / time_scale).single();
    let clock = engine_core::typed_call!(crate::process::FAMILY, 0x0096_d490, crate::process::update::system_time_clock(e, crate::word_as(PROCESS_LISTS)); registers PROCESS_LISTS).f64();
    let new_clock = (x87_step(clock) + f64::from(step)).single();
    engine_core::typed_call!(
        crate::process::FAMILY,
        0x0096_d4b0,
        crate::process::update::set_system_time_clock(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(new_clock)
        )
    );
    e.call(0x0086_7a40, &args![CALENDAR, step]);
    if e.mem.u8(WAIT_STEP_ACTIVE) != 0 {
        if !(engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005c_7870,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_75c(e, crate::word_as(player))
        ) != 0)
        {
            if e.mem.u8(PROCESS_LOCK_ENABLED) != 0 {
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_fbf0,
                    crate::dispatch::refs::lock(e, crate::word_as(PROCESS_LOCK), 0u32)
                );
                let time = e.mem.f32(WAIT_UPDATE_TIME);
                {
                    engine_core::typed_call!(
                        super::FAMILY,
                        0x0096_bcd0,
                        super::process_lists::update_high(
                            e,
                            crate::word_as(PROCESS_LISTS),
                            crate::word_as(time),
                            1u32
                        )
                    );
                    engine_core::typed_call!(
                        crate::process::FAMILY,
                        0x0096_b810,
                        crate::process::levels::update_middle_high(
                            e,
                            crate::word_as(PROCESS_LISTS),
                            crate::word_as(time),
                            1u32
                        )
                    );
                    engine_core::typed_call!(
                        crate::process::FAMILY,
                        0x0096_b470,
                        crate::process::levels::update_middle_low(
                            e,
                            crate::word_as(PROCESS_LISTS),
                            crate::word_as(time),
                            1u32
                        )
                    );
                    engine_core::typed_call!(
                        crate::process::FAMILY,
                        0x0096_b050,
                        crate::process::levels::update_low(
                            e,
                            crate::word_as(PROCESS_LISTS),
                            crate::word_as(time),
                            1u32
                        )
                    );
                };
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_fba0,
                    crate::dispatch::refs::unlock(e, crate::word_as(PROCESS_LOCK))
                );
            }
        } else {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0082_3c40,
                crate::magic::magic_target::update_target(
                    e,
                    crate::word_as(player + MAGIC_TARGET),
                    crate::word_as(step)
                )
            );
        }
        {
            let global_player = e.mem.u32(PLAYER_POINTER);
            engine_core::typed_call!(
                super::FAMILY,
                0x0088_b510,
                super::actor_update::restore_health(
                    e,
                    crate::word_as(global_player),
                    crate::word_as(step)
                )
            );
        };
        if engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004d_1360,
            crate::game_update::readers::weight_mode_one(e, crate::word_as(player))
        ) {
            let global_player = e.mem.u32(PLAYER_POINTER);
            if (engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x005a_1e50,
                crate::game_update::readers::byte_658(e, crate::word_as(global_player))
            ) != 0)
            {
                let value = e
                    .vcall(player + ACTOR_VALUE_OWNER, SLOT, &args![ARGUMENT_2])
                    .f32();
                let at = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(
                        e,
                        crate::word_as(ACTOR_VALUE_4B_LIMIT_SETTING)
                    )
                );
                let limit = e.mem.f32(at);
                let change = if value < limit { value } else { limit };
                e.vcall(player, SLOT_2, &args![ARGUMENT_2, -change, 0u32]);
            }
        }
    }
    let source = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(TIMER_SOURCE))
    ))
    .f32();
    let holder = e.mem.u32(SKY_HOLDER_POINTER);
    let sky = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, holder)
    );
    engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_ac70,
        crate::sky::frame::update(e, sky, source)
    );
    engine_core::typed_call!(
        crate::process::FAMILY,
        0x0097_23f0,
        crate::process::update::update_crimes(e, crate::word_as(PROCESS_LISTS))
    );
    engine_core::typed_call!(super::FAMILY, 0x008c_3c40, super::actor_update::update_magic(e, crate::word_as(player), true, false); words player, 1u32, 0u32);
    let remaining = e
        .mem
        .i32(this.byte_add(I_SLEEP_TIME).addr())
        .wrapping_sub(1);
    e.mem.set_i32(this.byte_add(I_SLEEP_TIME).addr(), remaining);
    if remaining <= 0 {
        e.mem.set_u8(WAIT_STEP_ACTIVE, 1u8);
        if (e.mem.u8(this.byte_add(B_IS_SLEEPING).addr()) != 0)
            && (!engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x004d_1360,
                crate::game_update::readers::weight_mode_one(e, crate::word_as(player))
            ))
        {
            engine_core::typed_call!(
                super::FAMILY,
                0x008a_0960,
                super::actor_p3::actor_restore_full_health_and_conditions(
                    e,
                    crate::word_as(player)
                )
            );
        }
        e.mem
            .set_u8(this.byte_add(B_IS_SLEEPING).addr(), u8::from(false));
    }
}

// Typed from 0095c730
pub fn playercharacter_update_frame_bytes(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 0x10;
    const FIELD_64A: u32 = 0x64a;
    const FIELD_64C: u32 = 0x64c;
    const FIELD_64D: u32 = 0x64d;
    const INVENTORY_ALPHA: u32 = 0x011a_3b38;
    const GAME_STATE_POINTER: u32 = 0x011d_ea0c;
    const FIELD_638: u32 = 0x638;
    const FIELD_63C: u32 = 0x63c;
    const LIMIT: u32 = 3;
    const FIELD_644: u32 = 0x644;
    const ARGUMENT_2: u32 = 2;
    const FIELD_65C: u32 = 0x65c;
    const FIELD_210: u32 = 0x210;
    const FIELD_6B8: u32 = 0x6b8;
    const FIELD_6C4: u32 = 0x6c4;
    const FIELD_6BC: u32 = 0x6bc;
    const SLOT: u32 = 0x400;
    const FIELD_18: u32 = 0x18;
    const MAGIC_TARGET: u32 = 0x94;
    const SLOT_2: u32 = 0x3f4;
    let player = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_34d0,
        super::character::forward_8abfe0(e, crate::word_as(this), crate::word_as(buffer))
    );
    let wanted = e.with_stack(FRAME_BYTES, |e, frame| {
        let flags = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(frame.addr() + FIELD_10)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(e, crate::word_as(flags), crate::word_as(ARGUMENT))
        )
    });
    if wanted {
        let field_of_view = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_8040,
            crate::forms::media::level_float(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7490,
            crate::cell_refs::refr_models::fn_00567490(
                e,
                crate::word_as(this),
                crate::word_as(field_of_view)
            )
        );
    }
    let third_person = e.mem.u8(player + FIELD_64A);
    e.mem.set_u8(player + FIELD_64C, third_person);
    if engine_core::typed_call!(super::FAMILY, 0x0095_0bb0, super::actor_update::player_3d(e, crate::word_as(this), 1u8); words this, 1u32)
        != 0
    {
        if e.mem.u8(player + FIELD_64D) != 0 {
            e.inline_helper().call(0x0095_0340, &args![this, 1u8]);
        }
        let hide = u8::from(e.mem.u8(player + FIELD_64A) == 0);
        e.inline_helper().call(0x0095_1a10, &args![this, hide]);
    }
    if e.mem.f32(INVENTORY_ALPHA) < 1.0f32 {
        e.mem.set_f32(INVENTORY_ALPHA, 1.0f32);
        engine_core::typed_call!(
            super::FAMILY,
            0x008c_4640,
            super::actor_magic::update_alpha(e, crate::word_as(this))
        );
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0095_2290,
        crate::ai::player_character_p2::fn_00952290(e, crate::word_as(this))
    );
    let animation = engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(this), 1u8); words this, 1u32);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_3bd0,
        crate::animation::queued::update_scene_graph_no_controller(e, crate::word_as(animation))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0094_ae40,
        crate::ai::player_character::player_character_update_camera(
            e,
            crate::word_as(this),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
    let game_state = e.mem.u32(GAME_STATE_POINTER);
    if (engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005b_b4d0,
        crate::scripts::fields::tesscriptfunctions_read_u8_at_6(e, crate::word_as(game_state))
    ) != 0)
    {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0094_66d0,
            crate::ai::player_character::fn_009466d0(
                e,
                crate::word_as(this),
                crate::word_as(0.0f32),
                crate::word_as(1u32)
            )
        );
    }
    if (e.mem.u32(player + FIELD_638) != 0) && (e.mem.u32(player + FIELD_63C) != LIMIT) {
        let body = e.mem.u32(player + FIELD_638);
        let mode = e.mem.u32(player + FIELD_63C);
        let strength = e.mem.f32(player + FIELD_644);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0095_f930,
            crate::ai::player_character_p3::player_character_create_mouse_spring(
                e,
                crate::word_as(this),
                crate::word_as(body),
                crate::word_as(mode),
                crate::word_as(strength)
            )
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5ad0,
            crate::interface::interface_cpp_p2::fn_00705ad0(e, crate::word_as(ARGUMENT_2))
        );
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0094_7c90,
        crate::game_update::player_steps::set_last_good_position(e, crate::word_as(this))
    );
    let fov = e.mem.f32(player + FIELD_65C);
    engine_core::typed_call!(
        super::FAMILY,
        0x0095_0610,
        super::lifecycle::playercharacter_update_f_fov(
            e,
            crate::word_as(this),
            crate::word_as(fov)
        )
    );
    let progress = e.mem.u32(player + FIELD_210);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_6b50,
        crate::magic::active_effect::active_effect_finish_load_active_effect_list(
            e,
            crate::word_as(buffer),
            crate::word_as(progress)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0094_7d80,
        crate::ai::player_character::fn_00947d80(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0094_80c0,
        crate::ai::player_character::player_character_reset_map_marker_struct_list(
            e,
            crate::word_as(this)
        )
    );
    let quest = e.mem.u32(player + FIELD_6B8);
    if quest != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_f110,
            crate::forms::quest_log::set_quest_targets(
                e,
                Ptr::new(quest),
                player + FIELD_6C4,
                player + FIELD_6BC
            )
        );
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_59d0,
        crate::interface::interface_cpp::fn_007059d0(e)
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0094_44d0,
        crate::game_update::player_steps::update_player_combat(e, crate::word_as(this), 0.0f32)
    );
    if (engine_core::typed_call!(
        super::FAMILY,
        0x008b_bc10,
        super::actor_p6::iron_sights(e, crate::word_as(this))
    ) != 0)
    {
        let holder = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, this)
        );
        e.vcall(holder, SLOT, &args![0u32]);
        engine_core::typed_call!(super::FAMILY, 0x008b_b650, super::actor_p6::set_iron_sights(e, crate::word_as(this), 1u8, 0u8, 0u8); words this, 1u32, 0u32, 0u32);
    }
    let spell = engine_core::typed_call!(
        super::FAMILY,
        0x0093_ccd0,
        super::fields::playercharacter_read_global_u32_1(e)
    );
    let spell_target = if spell == 0 { 0u32 } else { spell + FIELD_18 };
    if engine_core::typed_call!(crate::magic::FAMILY, 0x0082_2b90, crate::magic::magic_target::is_spell_target(e, crate::word_as(player + MAGIC_TARGET), crate::word_as(spell_target), true); words player + MAGIC_TARGET, spell_target, 1u32)
    {
        let pipboy = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5990,
            crate::interface::interface_cpp::interface_get_pipboy(e)
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007f_a310,
            crate::interface::pipboy::show_light(e, crate::word_as(pipboy), 1u8, 1u8, 1u8)
        );
        let pipboy = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5990,
            crate::interface::interface_cpp::interface_get_pipboy(e)
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007f_a310,
            crate::interface::pipboy::show_light(e, crate::word_as(pipboy), 0u8, 1u8, 1u8)
        );
    }
    e.vcall(player, SLOT_2, &args![]);
}

// Typed from 0095ee80
pub fn player_character_preload_1st_person_anims_file_list(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 8;
    const ARGUMENT: u32 = 0x34;
    const SCOPE_GUARD_FILE: u32 = 0x0108_a8e0;
    const ARGUMENT_2: u32 = 0x41c5;
    const FRAME_BYTES_2: u32 = 0x104;
    const SETTING: u32 = 0x011c_dd78;
    const ARGUMENT_3: u32 = 0x104;
    const ARGUMENT_4: u32 = 0x5c;
    const FIELD_1: u32 = 1;
    const SUFFIX: u32 = 0x0101_70ec;
    const SUFFIX_2: u32 = 0x0108_b3d8;
    const SUFFIX_3: u32 = 0x0108_b3bc;
    const SUFFIX_4: u32 = 0x0101_6f1c;
    const SUFFIX_5: u32 = 0x0101_6f38;
    const SUFFIX_6: u32 = 0x0108_b0d8;
    const SUFFIX_7: u32 = 0x0101_6f58;
    e.with_stack(FRAME_BYTES, |e, guard| {
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(ARGUMENT), 1u8, crate::word_as(SCOPE_GUARD_FILE), crate::word_as(ARGUMENT_2)); words guard, ARGUMENT, 1u32, SCOPE_GUARD_FILE, ARGUMENT_2);
e.with_stack(FRAME_BYTES_2, |e, buffer| {
let buffer = buffer.addr();
let folder = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(SETTING)));
engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(buffer), crate::word_as(ARGUMENT_3), crate::word_as(folder)));
let mut position = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_ab30, crate::dispatch::forward::magicitem_forward_crt_strrchr(e, crate::word_as(buffer), crate::word_as(ARGUMENT_4))).addr();
if position != 0 {
component_append_path(e, buffer, position, position + FIELD_1, SUFFIX);
}
component_add_root_idle_array(e, buffer);
for suffix in [SUFFIX_2, SUFFIX_3, SUFFIX_4, SUFFIX_5, SUFFIX_6] {
component_append_path(e, buffer, position, position, suffix);
component_add_root_idle_array(e, buffer);
};
let model = engine_core::typed_call!(crate::refr_3d::FAMILY, 0x0057_15d0, crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(this)));
engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(buffer), crate::word_as(ARGUMENT_3), crate::word_as(model)));
position = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_ab30, crate::dispatch::forward::magicitem_forward_crt_strrchr(e, crate::word_as(buffer), crate::word_as(ARGUMENT_4))).addr();
for suffix in [SUFFIX_2, SUFFIX_3, SUFFIX_4, SUFFIX_5, SUFFIX_7] {
component_append_path(e, buffer, position, position, suffix);
component_add_root_idle_array(e, buffer);
};
});
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
});
}

// Typed from 0095f210
pub fn playercharacter_invoke_scope_guard_new(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const MODEL_LOADER_POINTER: u32 = 0x011c_3b3c;
    const IDLE_MANAGER_POINTER: u32 = 0x011c_b6a0;
    const FRAME_BYTES: u32 = 8;
    const ARGUMENT: u32 = 0x34;
    const SCOPE_GUARD_FILE: u32 = 0x0108_a8e0;
    const ARGUMENT_2: u32 = 0x41ff;
    const SETTING: u32 = 0x011d_2718;
    const SETTING_2: u32 = 0x011d_3e44;
    const FIELD_DC: u32 = 0xdc;
    const SLOT: u32 = 0x18;
    const SETTING_3: u32 = 0x011c_dd78;
    const ARGUMENT_3: u32 = 0xc;
    const FRAME_BYTES_2: u32 = 0x104;
    const ARGUMENT_4: u32 = 0x104;
    const ARGUMENT_5: u32 = 0x5c;
    const SUFFIX: u32 = 0x0108_b0d8;
    const SUFFIX_2: u32 = 0x0101_6f38;
    const SUFFIX_3: u32 = 0x0101_6f1c;
    let loader = e.mem.u32(MODEL_LOADER_POINTER);
    let manager = e.mem.u32(IDLE_MANAGER_POINTER);
    e.with_stack(FRAME_BYTES, |e, guard| {
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(ARGUMENT), 1u8, crate::word_as(SCOPE_GUARD_FILE), crate::word_as(ARGUMENT_2)); words guard, ARGUMENT, 1u32, SCOPE_GUARD_FILE, ARGUMENT_2);
let base = engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x007a_f430, engine_core::typed::leaf::word_at_20(e, this));
let sex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x005f_0cc0, crate::forms::actor_base::get_sex(e, crate::word_as(base)))).u32();
let setting = if sex == 1 { SETTING } else { SETTING_2 };
let text = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(setting)));
e.vcall(base + FIELD_DC, SLOT, &args![text]);
let folder = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(SETTING_3)));
let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_7330, crate::cell_refs::model_requests::model_loader_build_kf_file_list(e, crate::word_as(loader), crate::word_as(folder), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(ARGUMENT_3)); words loader, folder, 1u32, 0u32, ARGUMENT_3)).u32();
e.with_stack(FRAME_BYTES_2, |e, buffer| {
let buffer = buffer.addr();
let folder = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(SETTING_3)));
let path = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(folder)); words folder; unused 0u32);
engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(buffer), crate::word_as(ARGUMENT_4), crate::word_as(path)));
let position = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_ab30, crate::dispatch::forward::magicitem_forward_crt_strrchr(e, crate::word_as(buffer), crate::word_as(ARGUMENT_5))).addr();
if (engine_core::typed_call!(crate::main_unit::FAMILY, 0x0083_97d0, crate::main_unit::fields::impactmixer_read_u8_at_7c6(e, crate::word_as(this))) != 0) {
component_append_path(e, buffer, position, position, SUFFIX);
let names = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0700, crate::forms::idle_manager::root_filename_list(e, crate::word_as(manager), crate::word_as(buffer), crate::word_as(0u32)));
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_7850, crate::cell_refs::reference_streams::model_loader_copy_filename_list(e, crate::word_as(loader), crate::word_as(names), crate::word_as(list)));
}
let suffix = if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(super::FAMILY, 0x0087_f4c0, super::actor_core_values::base_sex(e, crate::word_as(this)))).u32() == 1 { SUFFIX_2 } else { SUFFIX_3 };
component_append_path(e, buffer, position, position, suffix);
let names = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0700, crate::forms::idle_manager::root_filename_list(e, crate::word_as(manager), crate::word_as(buffer), crate::word_as(0u32)));
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_7850, crate::cell_refs::reference_streams::model_loader_copy_filename_list(e, crate::word_as(loader), crate::word_as(names), crate::word_as(list)));
});
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_6500, crate::cell_refs::model_requests::drain_file_list(e, crate::word_as(loader), crate::word_as(list), crate::word_as(first), crate::word_as(second), crate::word_as(0u32)));
if list != 0 {
engine_core::typed_call!(crate::scene::FAMILY, 0x0047_02f0, crate::scene::containers::list_delete(e, crate::word_as(list), 1u32));
}
let folder = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(SETTING_3)));
let path = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(folder)); words folder; unused 0u32);
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_4040, crate::cell_refs::reference_queries::model_loader_queue_model_by_name(e, crate::word_as(loader), crate::word_as(path), crate::word_as(first), crate::word_as(second), crate::word_as(0u32), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(0u32)); words loader, path, first, second, 0u32, 1u32, 0u32, 0u32);
let model = engine_core::typed_call!(crate::refr_3d::FAMILY, 0x0057_15d0, crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(this)));
let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_7330, crate::cell_refs::model_requests::model_loader_build_kf_file_list(e, crate::word_as(loader), crate::word_as(model), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(ARGUMENT_3)); words loader, model, 1u32, 0u32, ARGUMENT_3)).u32();
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_6500, crate::cell_refs::model_requests::drain_file_list(e, crate::word_as(loader), crate::word_as(list), crate::word_as(first), crate::word_as(second), crate::word_as(0u32)));
if list != 0 {
engine_core::typed_call!(crate::scene::FAMILY, 0x0047_02f0, crate::scene::containers::list_delete(e, crate::word_as(list), 1u32));
}
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
});
}

// Typed from 0096a820
pub fn procedure_get_procedure_count(e: &mut Engine, kind: i32) -> i32 {
    const LIMIT: i32 = 0x31;
    const PROCEDURE_COUNTS: u32 = 0x011a_3fbc;
    if !((0..LIMIT).contains(&kind)) {
        return -1;
    }
    i32::from(
        e.mem
            .i8(PROCEDURE_COUNTS.wrapping_add(u32::from_ne_bytes(kind.to_ne_bytes()))),
    )
}

// Typed from 00979330
pub fn beam_projectile_update_projectile(e: &mut Engine, this: Ptr, seconds: f32) {
    const ZERO: u32 = 0x0101_2060;
    const SLOT: u32 = 0x20c;
    const SLOT_2: u32 = 0x1d0;
    const PLAYER: u32 = 0x011d_ea3c;
    const FRAME_BYTES: u32 = 0x24;
    const FIELD_94: u32 = 0x94;
    const FIELD_150: u32 = 0x150;
    const FIVE: u32 = 0x0102_0998;
    const FIELD_90: u32 = 0x90;
    if engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_0d80,
        engine_core::typed::leaf::form_flag_20(e, this)
    ) {
        return;
    }
    let zero = e.mem.f64(ZERO);
    if engine_core::typed_call!(super::FAMILY, 0x0088_5bd0, super::actor_p2_speed::float_d8(e, crate::word_as(this)); registers this).f64() == zero {
engine_core::typed_call!(super::FAMILY, 0x009c_3190, super::projectile::projectile_check_explosion(e, crate::word_as(this), crate::word_as(engine_core::x87::x87_quiet(seconds))));
}
    let source_node = if engine_core::typed_call!(
        crate::setup::FAMILY,
        0x0087_4480,
        crate::setup::pass::word_fc(e, crate::word_as(this))
    ) != 0
    {
        let source = engine_core::typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        );
        e.vcall(source, SLOT, &args![]).u32()
    } else {
        0u32
    };
    let node = e.vcall(this.addr(), SLOT_2, &args![]).u32();
    if (source_node != 0) && (node != 0) {
        let player = e.mem.u32(PLAYER);
        if engine_core::typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        ) == player
        {
            let rotation = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_1130,
                crate::forms::unplaced_members::member_68(e, crate::word_as(source_node))
            );
            let product = e.with_stack(FRAME_BYTES, |e, result| {
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_f8d0,
                    crate::dispatch::math::multiply(
                        e,
                        crate::word_as(this.addr() + FIELD_94),
                        crate::word_as(result),
                        crate::word_as(rotation)
                    )
                )
                .addr()
            });
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(node),
                    crate::word_as(product)
                )
            );
            let rotation = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_1130,
                crate::forms::unplaced_members::member_68(e, crate::word_as(source_node))
            );
            let product = e.with_stack(FRAME_BYTES, |e, result| {
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_f8d0,
                    crate::dispatch::math::multiply(
                        e,
                        crate::word_as(this.addr() + FIELD_94),
                        crate::word_as(result),
                        crate::word_as(rotation)
                    )
                )
                .addr()
            });
            engine_core::typed_call!(
                super::FAMILY,
                0x009c_6330,
                super::projectile::projectile_set_projectile_orientation(
                    e,
                    crate::word_as(this),
                    crate::word_as(product)
                )
            );
        }
        let position = engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(source_node))
        );
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(node),
                crate::word_as(position)
            )
        );
        let position = engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(source_node))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5830,
            crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                e,
                crate::word_as(this),
                crate::word_as(position)
            )
        );
    }
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_150)
    )) != 0
    {
        let value = crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x0064_4660, crate::forms::fields::combatformulas_read_f32_at_e0(e, crate::word_as(this)); registers this).f64()).to_bits();
        let object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_150)
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_b840,
            crate::forms::fallout_shared::set_float_6c(
                e,
                crate::word_as(object),
                crate::word_as(value)
            )
        );
    }
    let five = e.mem.f64(FIVE);
    if engine_core::typed_call!(super::FAMILY, 0x0088_5bd0, super::actor_p2_speed::float_d8(e, crate::word_as(this)); registers this).f64() > five {
engine_core::typed_call!(super::FAMILY, 0x009b_c8f0, super::projectile::fn_009bc8f0(e, crate::word_as(this)));
}
    if (e.mem.u8(this.addr() + FIELD_90)) != 0 {
        let age = engine_core::typed_call!(super::FAMILY, 0x0088_5bd0, super::actor_p2_speed::float_d8(e, crate::word_as(this)); registers this).f64();
        let owner = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        let limit = engine_core::typed_call!(crate::pathing::FAMILY, 0x006c_a4e0, crate::pathing::builder_accessors::initial_heading(e, crate::word_as(owner)); registers owner).f64();
        if limit <= age {
            if e.vcall(this.addr(), SLOT_2, &args![]).u32() != 0 {
                let node = e.vcall(this.addr(), SLOT_2, &args![]).u32();
                engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(node), 1u8); words node, 1u32);
            }
            engine_core::typed_call!(
                super::FAMILY,
                0x009b_c8f0,
                super::projectile::fn_009bc8f0(e, crate::word_as(this))
            );
        }
    }
}

// Typed from 0097abd0
pub fn combataction_test_compare_text(e: &mut Engine, name: u32, cost: f32) -> bool {
    const ACTION_KINDS: u32 = 0x1b;
    const KIND_TABLE: u32 = 0x011a_4280;
    const KIND_ENTRY_SIZE: u32 = 0xc;
    const FIELD_4: u32 = 4;
    for kind in 0..ACTION_KINDS {
        let entry = KIND_TABLE + kind * KIND_ENTRY_SIZE;
        let entry_name = e.mem.u32(entry);
        if e.call(0x0040_4dc0, &args![entry_name, name]).u32() == 0 {
            e.mem
                .set_f32(entry + FIELD_4, engine_core::x87::x87_quiet(cost));
            return true;
        }
    }
    false
}

// Typed from 0097ae00
pub fn combat_action_attack_ranged_get_cost(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    word: u32,
) -> f32 {
    const NO_COST: u32 = 0x0108_cb10;
    if component_melee_style(e, controller) {
        return engine_core::x87::x87_quiet(e.mem.f32(NO_COST));
    }
    component_cost_with_attack(e, this, controller, word, 1)
}

// Typed from 0097af70
pub fn combatactions_invoke_set_action_procedure(
    e: &mut Engine,
    _this: Ptr,
    controller: u32,
    _unused_2: u32,
) {
    const ARGUMENT: u32 = 0x48;
    const PROCEDURE: u32 = 0x009d_0890;
    const ARGUMENT_2: u32 = 0x6c;
    let procedure = component_new_procedure(e, ARGUMENT, PROCEDURE);
    e.call(0x0098_0110, &args![controller, procedure]);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_2))
    )
    .addr();
    let movement = if block != 0 {
        let state = super::components::component_controller_state(e, controller);
        let cover = engine_core::typed_call!(
            super::FAMILY,
            0x0097_b050,
            super::fields::combatactions_read_u32_at_e4(e, crate::word_as(Ptr::<()>::new(state)))
        );
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009d_2440,
            crate::ai::combat_groups::construct_4(e, crate::word_as(block), crate::word_as(cover))
        ))
        .u32()
    } else {
        0u32
    };
    e.call(0x0098_01b0, &args![controller, movement]);
}

// Typed from 0097b170
pub fn combatactions_invoke_set_action_procedure_2(
    e: &mut Engine,
    _this: Ptr,
    controller: u32,
    _unused_2: u32,
) {
    const ARGUMENT: u32 = 0x48;
    const PROCEDURE: u32 = 0x009d_0890;
    const ARGUMENT_2: u32 = 0x64;
    const ENGAGE_TARGET: u32 = 0x009d_3a00;
    let procedure = component_new_procedure(e, ARGUMENT, PROCEDURE);
    e.call(0x0098_0110, &args![controller, procedure]);
    let movement = component_new_procedure_2(e, ARGUMENT_2, ENGAGE_TARGET);
    e.call(0x0098_01b0, &args![controller, movement]);
}

// Typed from 0097b410
pub fn combatactions_invoke_set_action_procedure_3(
    e: &mut Engine,
    _this: Ptr,
    controller: u32,
    _unused_2: u32,
) {
    const ARGUMENT: u32 = 0x88;
    const PROCEDURE: u32 = 0x009c_c0c0;
    let procedure = component_new_procedure_3(e, ARGUMENT, PROCEDURE);
    e.call(0x0098_0110, &args![controller, procedure]);
}

// Typed from 0097b6d0
pub fn combat_action_attack_grenade_execute(
    e: &mut Engine,
    _this: Ptr,
    controller: u32,
    _unused_2: u32,
) {
    const ARGUMENT: u32 = 0x3c;
    const ATTACK_GRENADE: u32 = 0x009c_adf0;
    const ARGUMENT_2: u32 = 0x64;
    const ENGAGE_TARGET: u32 = 0x009d_3a00;
    let procedure = component_new_procedure_4(e, ARGUMENT, ATTACK_GRENADE);
    e.call(0x0098_0110, &args![controller, procedure]);
    let movement = component_new_procedure_2(e, ARGUMENT_2, ENGAGE_TARGET);
    e.call(0x0098_01b0, &args![controller, movement]);
}

// Typed from 0097b980
pub fn combat_action_attack_grenade_flush_target_get_cost(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    word: u32,
) -> f32 {
    const ARGUMENT: u32 = 3;
    const NO_COST: u32 = 0x0108_cb10;
    let attack = crate::native::to_float(component_attack_cost(e, controller, ARGUMENT)).to_bits();
    let limit = engine_core::x87::x87_quiet(e.mem.f32(NO_COST));
    if f64::from(limit) <= f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(attack))) {
        return engine_core::x87::x87_quiet(e.mem.f32(NO_COST));
    }
    let cost = component_base_cost(e, this, controller, word);
    f32::from_bits(
        crate::native::to_float(
            (crate::native::Main24::narrow(cost)
                + crate::native::Main24::narrow(engine_core::x87::x87_m32(attack)))
            .wide(),
        )
        .to_bits(),
    )
}

// Typed from 0097bab0
pub fn combat_action_attack_grenade_from_cover_execute(
    e: &mut Engine,
    _this: Ptr,
    controller: u32,
    _unused_2: u32,
) {
    const ARGUMENT: u32 = 0x3c;
    const ATTACK_GRENADE: u32 = 0x009c_adf0;
    const ARGUMENT_2: u32 = 0x6c;
    let procedure = component_new_procedure_4(e, ARGUMENT, ATTACK_GRENADE);
    e.call(0x0098_0110, &args![controller, procedure]);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_2))
    )
    .addr();
    let movement = if block != 0 {
        let state = super::components::component_controller_state(e, controller);
        let cover = engine_core::typed_call!(
            super::FAMILY,
            0x0097_b050,
            super::fields::combatactions_read_u32_at_e4(e, crate::word_as(Ptr::<()>::new(state)))
        );
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009d_2440,
            crate::ai::combat_groups::construct_4(e, crate::word_as(block), crate::word_as(cover))
        ))
        .u32()
    } else {
        0u32
    };
    e.call(0x0098_01b0, &args![controller, movement]);
}

// Typed from 0097c090
pub fn combat_action_move_and_switch_to_melee_execute(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    word: u32,
) {
    const ARGUMENT: u32 = 2;
    const ARGUMENT_2: u32 = 0x18;
    const SWITCH_WEAPON: u32 = 0x009d_a720;
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_bca0,
        super::operations::combat_action_move_execute(
            e,
            crate::word_as(this),
            crate::word_as(controller),
            crate::word_as(word)
        )
    );
    let state = super::components::component_controller_state(e, controller);
    let weapon = engine_core::typed_call!(
        super::FAMILY,
        0x0097_c150,
        super::components::combatactions_get_stride_2(
            e,
            crate::word_as(Ptr::<()>::new(state)),
            crate::word_as(ARGUMENT)
        )
    );
    let procedure = component_new_procedure_5(e, ARGUMENT_2, SWITCH_WEAPON, weapon);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_0270,
        crate::ai::combat_decisions::combat_controller_add_background_procedure(
            e,
            crate::word_as(controller),
            crate::word_as(procedure)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_4d70,
        crate::interface::records::set_interface_manager_p_pick_ref(
            e,
            crate::word_as(controller),
            crate::word_as(weapon)
        )
    );
}

// Typed from 0097c280
pub fn combatactions_invoke_set_action_procedure_4(
    e: &mut Engine,
    _this: Ptr,
    controller: u32,
    word: u32,
) {
    const ARGUMENT: u32 = 0x48;
    const PROCEDURE: u32 = 0x009d_0890;
    let procedure = component_new_procedure(e, ARGUMENT, PROCEDURE);
    e.call(0x0098_0110, &args![controller, procedure]);
    e.inline_helper()
        .call(0x0097_bed0, &args![controller, word]);
}

// Typed from 0097c310
pub fn combat_action_move_and_attack_ranged_get_cost(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    word: u32,
) -> f32 {
    const NO_COST: u32 = 0x0108_cb10;
    let attack = component_attack_cost(e, controller, 1);
    if f64::from(engine_core::x87::x87_quiet(e.mem.f32(NO_COST))) <= attack {
        return engine_core::x87::x87_quiet(e.mem.f32(NO_COST));
    }
    if component_melee_style(e, controller) {
        return engine_core::x87::x87_quiet(e.mem.f32(NO_COST));
    }
    crate::native::to_float(component_base_cost(e, this, controller, word))
}

// Typed from 0097c4d0
pub fn combat_action_move_and_attack_ranged_explosive_get_cost(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    word: u32,
) -> f32 {
    component_cost_unless_no_attack(e, this, controller, word, 0)
}

// Typed from 0097c620
pub fn combat_action_move_and_attack_grenade_execute(
    e: &mut Engine,
    _this: Ptr,
    controller: u32,
    word: u32,
) {
    const ARGUMENT: u32 = 0x3c;
    const ATTACK_GRENADE: u32 = 0x009c_adf0;
    let procedure = component_new_procedure_4(e, ARGUMENT, ATTACK_GRENADE);
    e.call(0x0098_0110, &args![controller, procedure]);
    e.inline_helper()
        .call(0x0097_bed0, &args![controller, word]);
}

// Typed from 0097c6b0
pub fn combat_action_move_and_attack_grenade_get_cost(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    word: u32,
) -> f32 {
    const ARGUMENT: u32 = 3;
    component_cost_unless_no_attack(e, this, controller, word, ARGUMENT)
}

// Typed from 0097c790
pub fn combatactions_invoke_add_background_procedure(
    e: &mut Engine,
    _this: Ptr,
    controller: u32,
    index: u32,
) {
    const LIMIT: u32 = 6;
    const ARGUMENT: u32 = 0x18;
    const SWITCH_WEAPON: u32 = 0x009d_a720;
    let weapon = if index != LIMIT {
        let state = super::components::component_controller_state(e, controller);
        engine_core::typed_call!(
            super::FAMILY,
            0x0097_c150,
            super::components::combatactions_get_stride_2(
                e,
                crate::word_as(Ptr::<()>::new(state)),
                crate::word_as(index)
            )
        )
    } else {
        0u32
    };
    let procedure = component_new_procedure_5(e, ARGUMENT, SWITCH_WEAPON, weapon);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_0270,
        crate::ai::combat_decisions::combat_controller_add_background_procedure(
            e,
            crate::word_as(controller),
            crate::word_as(procedure)
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_4d70,
        crate::interface::records::set_interface_manager_p_pick_ref(
            e,
            crate::word_as(controller),
            crate::word_as(weapon)
        )
    );
}

// Typed from 0097c8e0
pub fn combat_action_switch_weapon_get_cost(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    index: u32,
) -> f32 {
    const LIMIT: u32 = 6;
    const NO_COST: u32 = 0x0108_cb10;
    if component_melee_style(e, controller) {
        let weapon = if index != LIMIT {
            let state = super::components::component_controller_state(e, controller);
            engine_core::typed_call!(
                super::FAMILY,
                0x0097_c150,
                super::components::combatactions_get_stride_2(
                    e,
                    crate::word_as(Ptr::<()>::new(state)),
                    crate::word_as(index)
                )
            )
        } else {
            0u32
        };
        if (weapon != 0)
            && (!engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0064_50c0,
                crate::game_update::readers::is_melee(e, crate::word_as(weapon))
            ))
        {
            return engine_core::x87::x87_quiet(e.mem.f32(NO_COST));
        }
    }
    crate::native::to_float(component_base_cost(e, this, controller, index))
}

// Typed from 0097caf0
pub fn combat_action_search_execute(e: &mut Engine, _this: Ptr, controller: u32, _unused_2: u32) {
    const ARGUMENT: u32 = 0x40;
    const SEARCH: u32 = 0x009d_8b60;
    let procedure = component_new_procedure_6(e, ARGUMENT, SEARCH);
    e.call(0x0098_01b0, &args![controller, procedure]);
}

// Typed from 0097d060
pub fn combat_action_use_combat_item_execute(
    e: &mut Engine,
    _this: Ptr,
    controller: u32,
    kind: u32,
) {
    const STEP: u32 = 0x11;
    const ARGUMENT: u32 = 0x18;
    const USE_COMBAT_ITEM: u32 = 0x009d_aa10;
    let state = super::components::component_controller_state(e, controller);
    let item = engine_core::typed_call!(
        super::FAMILY,
        0x0097_d110,
        super::components::combatactions_get_stride_4(
            e,
            crate::word_as(Ptr::<()>::new(state)),
            crate::word_as(kind.wrapping_sub(STEP))
        )
    );
    if item == 0 {
        return;
    }
    let procedure = component_new_procedure_7(e, ARGUMENT, USE_COMBAT_ITEM, item);
    e.call(0x0098_0110, &args![controller, procedure]);
}

// Typed from 0097d770
pub fn combat_state_destruct(e: &mut Engine, this: Ptr) {
    const COMBAT_CONTROLLER_VTABLE: u32 = 0x0108_ce74;
    const B_DESTRUCTING: u32 = 0xf8;
    const SAVE_LOAD_GAME: u32 = 0x011d_df38;
    const P_COMBAT_GROUP: u32 = 0x80;
    const OBJECT: u32 = 0x011c_3f2c;
    const P_ATTACKER: u32 = 0xbc;
    const P_COMBAT_STATE: u32 = 0x9c;
    const OBJECT_2: u32 = 0x011d_e45c;
    const CONTROLLER_COUNT: u32 = 0x011f_1590;
    const FIELD_EC: u32 = 0xec;
    const FIELD_E8: u32 = 0xe8;
    const STEP: u32 = 0x8c;
    e.mem.set_u32(this.addr(), COMBAT_CONTROLLER_VTABLE);
    e.mem
        .set_u8(this.byte_add(B_DESTRUCTING).addr(), u8::from(true));
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(save_load))
    ) {
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        if !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_4d20,
            crate::cell_refs::fields::modelloader_test_bit_3_at_244(e, crate::word_as(save_load))
        ) {
            e.mem.set_u32(
                this.byte_add(P_COMBAT_GROUP).addr(),
                (Ptr::<()>::NULL).addr(),
            );
        }
    }
    let object = e.mem.u32(OBJECT);
    if !(engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(object))
    ) != 0)
    {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_0830,
            crate::ai::combat_decisions::set_combat_target(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
        e.inline_helper()
            .call(0x0098_01b0, &args![this, Ptr::<()>::NULL]);
        let attacker = super::components::component_attacker_of(e, this);
        engine_core::typed_call!(
            super::FAMILY,
            0x008b_3d30,
            super::actor_pathing::clear_look_at_target(e, crate::word_as(attacker))
        );
        let attacker = super::components::component_attacker_of(e, this);
        engine_core::typed_call!(super::FAMILY, 0x008b_b650, super::actor_p6::set_iron_sights(e, crate::word_as(attacker), 0u8, 0u8, 0u8); words attacker, 0u32, 0u32, 0u32);
        e.inline_helper()
            .call(0x0098_0110, &args![this, Ptr::<()>::NULL]);
    }
    engine_core::typed_call!(crate::ai::FAMILY, 0x0098_0360, crate::ai::combat_decisions::replace_background_procedures(e, crate::word_as(this)); inline);
    engine_core::typed_call!(crate::ai::FAMILY, 0x0098_0550, crate::ai::combat_decisions::release_combat_plan(e, crate::word_as(this)); inline);
    if !((Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_GROUP).addr()))).is_null()) {
        let group = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_GROUP).addr()));
        let attacker = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ATTACKER).addr()));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_69a0,
            crate::ai::combat_roster::remove_member(
                e,
                crate::word_as(group),
                crate::word_as(attacker)
            )
        );
    }
    let state = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_STATE).addr()));
    if !state.is_null() {
        engine_core::typed_call!(
            super::FAMILY,
            0x0097_d960,
            super::destroy::combatcontroller_scalar_deleting_destructor_2(
                e,
                crate::word_as(state),
                1u32
            )
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), 1u32)
    );
    let object = e.mem.u32(OBJECT_2);
    if (!engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(object))
    )) && (super::components::component_attacker_of(e, this) != 0)
    {
        let attacker = super::components::component_attacker_of(e, this);
        if engine_core::typed_call!(
            super::FAMILY,
            0x0089_4d60,
            super::actor_steps::is_blocking(e, crate::word_as(attacker))
        ) {
            let attacker = super::components::component_attacker_of(e, this);
            engine_core::typed_call!(super::FAMILY, 0x0089_4cc0, super::actor_steps::set_block(e, crate::word_as(attacker), 0u8); words attacker, 0u32);
        }
    }
    let count = e.mem.i32(CONTROLLER_COUNT).wrapping_sub(1);
    e.mem.set_i32(CONTROLLER_COUNT, count);
    if count < 0 {
        e.mem.set_i32(CONTROLLER_COUNT, 0i32);
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.byte_add(FIELD_EC)))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.byte_add(FIELD_E8)))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_2460,
        super::lifecycle::combatcontroller_destruct(
            e,
            crate::word_as(this.addr().wrapping_add(STEP))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_08b0,
        crate::forms::methods::tes_package_destruct(e, crate::word_as(this))
    );
}

// Typed from 0097fa90
pub fn combatcontroller_query_elapsed_limit(e: &mut Engine, this: Ptr) -> f32 {
    const ELAPSED_LIMIT: u32 = 0x0101_7b70;
    let now = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_5dd0, crate::cell_refs::fields::extradataobjects_read_hit_clock(e); registers ).f64();
    let elapsed = (x87_step(now) - f64::from(e.mem.f32(this.addr()))).value();
    let limit = e.mem.f64(ELAPSED_LIMIT);
    if elapsed > limit {
        crate::native::to_float(limit)
    } else {
        let now = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_5dd0, crate::cell_refs::fields::extradataobjects_read_hit_clock(e); registers ).f64();
        (x87_step(now) - f64::from(e.mem.f32(this.addr()))).single()
    }
}

// Typed from 0097ff60
pub fn combat_controller_determine_power_attack_deltas(e: &mut Engine, this: Ptr) {
    const ZERO: u32 = 0x0101_2060;
    const B_HAS_FORWARD_ATTACKS: u32 = 0x124;
    const COUNT: u32 = 5;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_FC: u32 = 0xfc;
    const VALUE: u32 = 4;
    const FIELD_110: u32 = 0x110;
    const B_DETERMINED_POWER_ATTACK_DELTAS: u32 = 0xf9;
    let style = engine_core::typed_call!(
        super::FAMILY,
        0x0098_0070,
        super::fields::combatcontroller_read_u32_at_f4(e, crate::word_as(this))
    );
    let allowed = i8::from_ne_bytes(
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_24b0,
            crate::cell_refs::fields::tesobjectcell_read_u8_at_8c(e, crate::word_as(style))
        )
        .to_ne_bytes(),
    );
    let zero = e.mem.f64(ZERO);
    let forward_allowed = f64::from(allowed) > zero;
    e.mem
        .set_u8(this.byte_add(B_HAS_FORWARD_ATTACKS).addr(), u8::from(false));
    for index in 0..COUNT {
        let action = index + FIELD_5C;
        let distance = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x0098_0090, crate::ai::combat_coordination::forward_attack_distance(e, crate::word_as(this), crate::word_as(action)); inline)).f32();
        let range_slot = (this.addr() + FIELD_FC) + VALUE * index;
        if forward_allowed && (f64::from(distance) > zero) {
            let attacker = super::components::component_attacker_of(e, this);
            let scale = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_7400, crate::cell_refs::refr_ownership::scale(e, crate::word_as(attacker)); registers attacker).f64();
            e.mem
                .set_f32(range_slot, (x87_step(scale) * f64::from(distance)).single());
            e.mem
                .set_u8(this.byte_add(B_HAS_FORWARD_ATTACKS).addr(), u8::from(true));
        } else {
            e.mem.set_f32(range_slot, 0.0f32);
        }
        let attacker = super::components::component_attacker_of(e, this);
        let hit_time = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x0097_feb0, crate::ai::combat_coordination::attack_hit_time(e, crate::word_as(Ptr::<()>::new(attacker)), crate::word_as(action)); inline)).f32();
        e.mem
            .set_f32((this.addr() + FIELD_110) + VALUE * index, hit_time);
    }
    e.mem.set_u8(
        this.byte_add(B_DETERMINED_POWER_ATTACK_DELTAS).addr(),
        u8::from(true),
    );
}

// Typed from 00982750
pub fn query_double_1_5(e: &mut Engine, this: Ptr, value: f32) -> u8 {
    const DOUBLE_1_5: u32 = 0x0101_6ff0;
    let scaled = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(value.to_bits()),
        ))) * crate::native::Main24::narrow(e.mem.f64(DOUBLE_1_5)))
        .wide(),
    )
    .to_bits();
    let count = f64::from(e.mem.u8(this.addr()));
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(scaled))) < count {
        return 1;
    }
    let count = f64::from(e.mem.u8(this.addr()));
    let ratio = crate::native::to_float(
        (crate::native::Main24::narrow(engine_core::x87::x87_m32(scaled))
            / crate::native::Main24::narrow(count))
        .wide(),
    )
    .to_bits();
    let result = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6b20,
        crate::forms::impact_records::round_health_up(
            e,
            crate::word_as(engine_core::x87::x87_quiet_bits(ratio))
        )
    ))
    .f64();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, result)
    ))
    .u8()
}

// Typed from 00983280
pub fn combatcovermap_update_lock_for_write(e: &mut Engine, this: Ptr, owner: u32, second: u32) {
    const FIELD_14: u32 = 0x14;
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6060,
        crate::bs_core::bsreadwritelock::bs_read_write_lock_lock_for_write(
            e,
            crate::word_as(this.addr() + FIELD_14)
        )
    );
    let location = component_location_for(e, this, second);
    engine_core::typed_call!(super::FAMILY,0x0098_2e70,super::cover::reserve_slots(e,Ptr::new(location),owner,second); inline);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0067_fdb0, crate::forms::schedule::set_day_of_week(e, crate::word_as(second), 1u8); words second, 1u32);
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_62e0,
        crate::bs_core::lock_ops::fn_00aa62e0(e, crate::word_as(this.addr() + FIELD_14))
    );
}

// Typed from 00983420
pub fn combatcovermap_test_lock_for_write(
    e: &mut Engine,
    this: Ptr,
    owner: u32,
    second: u32,
) -> bool {
    const FIELD_14: u32 = 0x14;
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6060,
        crate::bs_core::bsreadwritelock::bs_read_write_lock_lock_for_write(
            e,
            crate::word_as(this.addr() + FIELD_14)
        )
    );
    let location = component_location_for(e, this, second);
    let added = engine_core::typed_call!(super::FAMILY,0x0098_2f40,super::cover::try_reserve_slots(e,Ptr::new(location),owner,second); inline);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0067_fdb0, crate::forms::schedule::set_day_of_week(e, crate::word_as(second), crate::word_as(u32::from(added))); words second, u32::from(added));
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_62e0,
        crate::bs_core::lock_ops::fn_00aa62e0(e, crate::word_as(this.addr() + FIELD_14))
    );
    added
}

// Typed from 00989700
pub fn combat_group_find_target_near_location(
    e: &mut Engine,
    this: Ptr,
    location: Ptr,
    radius: f32,
    only_recent: bool,
) -> Ptr {
    const FRAME_BYTES: u32 = 0x10;
    let limit = crate::native::to_float(f64::from(radius) * f64::from(radius));
    let count = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_4320,
        crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(this))
    );
    for index in 0..count {
        let target = e
            .inline_helper()
            .call(0x0098_71c0, &args![this, index])
            .ptr::<()>();
        if only_recent && (!e.inline_helper().call(0x0098_97a0, &args![target]).bool()) {
            continue;
        }
        let actor = Ptr::<()>::new(e.mem.u32(target.addr()));
        let distance = e.with_stack(FRAME_BYTES, |e, found| {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5650,
                crate::cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    crate::word_as(actor),
                    crate::word_as(found)
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x00527a40,
                crate::forms::forms_016::bgs_world_location_get_distance_squared(
                    e,
                    crate::word_as(location),
                    crate::word_as(found)
                )
            )
        });
        if limit > distance {
            return Ptr::new(e.mem.u32(target.addr()));
        }
    }
    Ptr::<()>::NULL
}

// Typed from 009897f0
pub fn combatgroup_query_member_count(
    e: &mut Engine,
    this: Ptr,
    location: Ptr,
    radius: f32,
    exclude: Ptr,
) -> Ptr {
    const FRAME_BYTES: u32 = 0x10;
    let limit = crate::native::to_float(f64::from(radius) * f64::from(radius));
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
        if actor == exclude.addr() {
            continue;
        }
        let distance = e.with_stack(FRAME_BYTES, |e, found| {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5650,
                crate::cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    crate::word_as(actor),
                    crate::word_as(found)
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x00527a40,
                crate::forms::forms_016::bgs_world_location_get_distance_squared(
                    e,
                    crate::word_as(location),
                    crate::word_as(found)
                )
            )
        });
        if limit > distance {
            return Ptr::<()>::new(actor);
        }
    }
    Ptr::<()>::NULL
}

// Typed from 009898b0
pub fn combatgroup_query_member_count_2(
    e: &mut Engine,
    this: Ptr,
    location: Ptr,
    exclude: Ptr,
    max_distance: f32,
) -> Ptr {
    const MAX_FLOAT: u32 = 0x0108_d540;
    const FRAME_BYTES: u32 = 0x10;
    let maximum = e.mem.f32(MAX_FLOAT);
    let mut best = if max_distance == maximum {
        maximum
    } else {
        crate::native::to_float(f64::from(max_distance) * f64::from(max_distance))
    };
    let mut nearest = Ptr::<()>::NULL;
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
        if actor == exclude.addr() {
            continue;
        }
        let distance = e.with_stack(FRAME_BYTES, |e, found| {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5650,
                crate::cell_refs::operations::tes_object_refr_get_world_location(
                    e,
                    crate::word_as(actor),
                    crate::word_as(found)
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x00527a40,
                crate::forms::forms_016::bgs_world_location_get_distance_squared(
                    e,
                    crate::word_as(location),
                    crate::word_as(found)
                )
            )
        });
        if best > distance {
            best = distance;
            nearest = Ptr::<()>::new(actor);
        }
    }
    nearest
}

// Typed from 0098b070
pub fn combatgroup_update_form_type_byte(
    e: &mut Engine,
    this: Ptr,
    location: Ptr,
    out_first: Ptr,
    out_second: Ptr,
) {
    const LIMIT: u32 = 0x39;
    const I_SEARCH_COUNT: u32 = 0xd0;
    const LIMIT_2: u32 = 2;
    const SEARCH_RADIUS_TABLE: u32 = 0x011a_4d38;
    const STEP: u32 = 0xc;
    const STEP_2: u32 = 4;
    const FIELD_4: u32 = 4;
    let mut row = 1u32;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, location)
    )) != 0
    {
        let space = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, location)
        );
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(space)); registers space).u32() == LIMIT {
row = 0;
}
    }
    let column = u32::from(e.mem.u32(this.byte_add(I_SEARCH_COUNT).addr()) >= LIMIT_2);
    let base = (SEARCH_RADIUS_TABLE + (row * STEP)) + (column * STEP_2);
    let setting = e.mem.u32(base);
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    let first = e.mem.f32(value);
    e.mem.set_f32(out_first.addr(), first);
    let setting = e.mem.u32(base + FIELD_4);
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    let second = e.mem.f32(value);
    e.mem.set_f32(out_second.addr(), second);
}

// Typed from 0098bbc0
pub fn combatgroup_construct(e: &mut Engine, this: Ptr) {
    const ZERO_POINT: u32 = 0x011f_426c;
    const FIELD_C: u32 = 0xc;
    component_copy_point(e, this, ZERO_POINT);
    e.mem.set_u32(this.addr() + FIELD_C, 0);
}

// Typed from 0098c870
pub fn combat_group_update_combat_strength(e: &mut Engine, this: Ptr) {
    const F_MEMBER_COMBAT_STRENGTH: u32 = 0xc0;
    const F_AVERAGE_MEMBER_DAMAGE_PER_SECOND: u32 = 0xc4;
    const PLAYER: u32 = 0x011d_ea3c;
    const F_DAMAGE_PER_SECOND: u32 = 8;
    const F_COMBAT_STRENGTH: u32 = 0xc;
    const SLOT: u32 = 0x428;
    const FIELD_1: u32 = 1;
    const F_TARGET_COMBAT_STRENGTH: u32 = 0xc8;
    const F_AVERAGE_TARGET_COMBAT_STRENGTH: u32 = 0xcc;
    const MINUS_ONE: u32 = 0x0101_2054;
    e.mem
        .set_f32(this.byte_add(F_MEMBER_COMBAT_STRENGTH).addr(), 0.0f32);
    e.mem.set_f32(
        this.byte_add(F_AVERAGE_MEMBER_DAMAGE_PER_SECOND).addr(),
        0.0f32,
    );
    let members = engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(this))
    );
    let mut counted = 0u32;
    let player = e.mem.u32(PLAYER);
    for index in 0..members {
        let mut fleeing = false;
        let member = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_8790,
            crate::ai::run_00988750::fn_00988790(e, crate::word_as(this), crate::word_as(index))
        ))
        .ptr::<()>();
        let actor = Ptr::<()>::new(e.mem.u32(member.addr()));
        if actor.addr() == player {
            let damage = engine_core::typed_call!(
                super::FAMILY,
                0x008b_e600,
                super::actor_p6b::weapon_dps(e, crate::word_as(player))
            );
            e.mem
                .set_f32(member.byte_add(F_DAMAGE_PER_SECOND).addr(), damage);
            let damage = e.mem.f32(member.byte_add(F_DAMAGE_PER_SECOND).addr());
            let strength = engine_core::typed_call!(
                super::FAMILY,
                0x008a_cbe0,
                super::actor_life_state::combat_strength(
                    e,
                    crate::word_as(player),
                    crate::word_as(damage)
                )
            );
            e.mem
                .set_f32(member.byte_add(F_COMBAT_STRENGTH).addr(), strength);
        } else {
            let process = e.vcall(actor.addr(), SLOT, &args![]).u32();
            if process != 0 {
                fleeing = engine_core::typed_call!(
                    super::FAMILY,
                    0x0098_1990,
                    super::methods::combat_controller_is_fleeing(e, crate::word_as(process))
                );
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
                e.mem
                    .set_f32(member.byte_add(F_DAMAGE_PER_SECOND).addr(), damage);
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
                e.mem
                    .set_f32(member.byte_add(F_COMBAT_STRENGTH).addr(), strength);
            }
        }
        let strength = e.mem.f32(member.byte_add(F_COMBAT_STRENGTH).addr());
        let damage = e.mem.f32(member.byte_add(F_DAMAGE_PER_SECOND).addr());
        if ((!fleeing) && (strength >= 0.0f32)) && (damage >= 0.0f32) {
            let total = e.mem.f32(this.byte_add(F_MEMBER_COMBAT_STRENGTH).addr());
            e.mem.set_f32(
                this.byte_add(F_MEMBER_COMBAT_STRENGTH).addr(),
                crate::native::to_float(f64::from(total) + f64::from(strength)),
            );
            let total = e
                .mem
                .f32(this.byte_add(F_AVERAGE_MEMBER_DAMAGE_PER_SECOND).addr());
            e.mem.set_f32(
                this.byte_add(F_AVERAGE_MEMBER_DAMAGE_PER_SECOND).addr(),
                crate::native::to_float(f64::from(total) + f64::from(damage)),
            );
            counted += FIELD_1;
        }
    }
    if counted != 0 {
        let total = e
            .mem
            .f32(this.byte_add(F_AVERAGE_MEMBER_DAMAGE_PER_SECOND).addr());
        e.mem.set_f32(
            this.byte_add(F_AVERAGE_MEMBER_DAMAGE_PER_SECOND).addr(),
            crate::native::to_float(f64::from(total) / f64::from(counted)),
        );
    }
    e.mem
        .set_f32(this.byte_add(F_TARGET_COMBAT_STRENGTH).addr(), 0.0f32);
    e.mem.set_f32(
        this.byte_add(F_AVERAGE_TARGET_COMBAT_STRENGTH).addr(),
        0.0f32,
    );
    let targets = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_4320,
        crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(this))
    );
    let mut counted = 0u32;
    for index in 0..targets {
        let minus_one = e.mem.f32(MINUS_ONE);
        let mut strength = minus_one;
        let actor = engine_core::typed_call!(
            super::FAMILY,
            0x0096_8630,
            super::playercharacter_p4::fn_00968630(e, crate::word_as(this), crate::word_as(index))
        );
        if actor == player {
            strength = engine_core::typed_call!(
                super::FAMILY,
                0x008a_cbe0,
                super::actor_life_state::combat_strength(
                    e,
                    crate::word_as(player),
                    crate::word_as(minus_one)
                )
            );
        } else {
            if !engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008a_6650, crate::ai_queries::queries::is_fleeing(e, crate::word_as(actor), 0u8); words actor, 0u32)
            {
                let process = e.vcall(actor, SLOT, &args![]).u32();
                if process != 0 {
                    let state = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0058_6150,
                        crate::cell_refs::records::get_tes_world_space_p_music_type(
                            e,
                            crate::word_as(process)
                        )
                    )
                    .addr();
                    strength = engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_3700,
                        crate::cell_refs::tes::fn_00453700(e, crate::word_as(state))
                    );
                } else {
                    strength = engine_core::typed_call!(
                        super::FAMILY,
                        0x008a_cbe0,
                        super::actor_life_state::combat_strength(
                            e,
                            crate::word_as(actor),
                            crate::word_as(minus_one)
                        )
                    );
                }
            }
        }
        if strength >= 0.0f32 {
            let total = e.mem.f32(this.byte_add(F_TARGET_COMBAT_STRENGTH).addr());
            e.mem.set_f32(
                this.byte_add(F_TARGET_COMBAT_STRENGTH).addr(),
                crate::native::to_float(f64::from(total) + f64::from(strength)),
            );
            counted += FIELD_1;
        }
    }
    if counted != 0 {
        let total = e.mem.f32(this.byte_add(F_TARGET_COMBAT_STRENGTH).addr());
        e.mem.set_f32(
            this.byte_add(F_AVERAGE_TARGET_COMBAT_STRENGTH).addr(),
            crate::native::to_float(f64::from(total) / f64::from(counted)),
        );
    }
}

// Typed from 0098ddd0
pub fn combatgroup_initialize(e: &mut Engine, this: Ptr, point: Ptr) {
    component_copy_point(e, this, point.addr());
}

// Typed from 00991310
pub fn destruct(e: &mut Engine, this: Ptr, per_group_call: u8) {
    const FIELD_1: u32 = 1;
    const FIELD_18: u32 = 0x18;
    const FIELD_14: u32 = 0x14;
    const FIELD_1C: u32 = 0x1c;
    const SLOT: u32 = 0;
    const P_LOCAL_ACTOR_TARGETING_MAP: u32 = 0x10;
    let manager = this.addr();
    let mut index = 0u32;
    while index < component_group_count(e, manager) {
        let group = component_group_at(e, manager, index);
        if group != 0 {
            if per_group_call != 0 {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0098_6b70,
                    crate::ai::combat_groups::combatgroup_invoke_member_count(
                        e,
                        crate::word_as(group)
                    )
                );
            }
            engine_core::typed_call!(
                super::FAMILY,
                0x0099_14d0,
                super::destroy::scalar_deleting_destructor_77(
                    e,
                    crate::word_as(Ptr::<()>::new(group)),
                    1u32
                )
            );
        }
        index += FIELD_1;
    }
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_03d0,
        crate::scripts::reputation_commands::clear_pointer_array(e, crate::word_as(manager))
    );
    for offset in [FIELD_18, FIELD_14, FIELD_1C] {
        let sub_object = e.mem.u32(manager + offset);
        if sub_object != 0 {
            e.vcall(sub_object, SLOT, &args![1u32]);
        }
    }
    let targeting_map =
        Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOCAL_ACTOR_TARGETING_MAP).addr()));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(targeting_map))
    );
    if targeting_map.addr() != 0 {
        e.vcall(targeting_map.addr(), SLOT, &args![1u32]);
    }
    component_clear_debug_geometry(e, manager);
}

// Typed from 00991500
pub fn invoke_scope_guard_construct(e: &mut Engine, this: Ptr, skip_update: u8) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x2b;
    const SOURCE_FILE: u32 = 0x0108_d9f0;
    const ARGUMENT_2: u32 = 0x8b;
    const STEP_SOURCE: u32 = 0x011f_6394;
    const FIELD_1: u32 = 1;
    const P_THREAT_MAP: u32 = 0x14;
    e.with_stack(FRAME_BYTES, |e, guard| {
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(ARGUMENT), 1u8, crate::word_as(SOURCE_FILE), crate::word_as(ARGUMENT_2)); words guard, ARGUMENT, 1u32, SOURCE_FILE, ARGUMENT_2);
if skip_update == 0 {
let step = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::scripts::FAMILY, 0x0084_d030, crate::scripts::run::float_at_c(e, crate::word_as(STEP_SOURCE)))).f32();
e.inline_helper().call(0x0099_15e0, &args![step]);
let manager = this.addr();
let mut index = 0u32;
while index < component_group_count(e, manager) {
let group = component_group_at(e, manager, index);
if (group != 0) && (!engine_core::typed_call!(crate::ai::FAMILY, 0x0098_6c40, crate::ai::combat_roster::members_empty(e, crate::word_as(group)))) {
engine_core::typed_call!(super::FAMILY, 0x0098_6150, super::group::update(e, Ptr::new(group)));
}
index += FIELD_1;
};
let threat_map = Ptr::<()>::new(e.mem.u32(this.byte_add(P_THREAT_MAP).addr()));
engine_core::typed_call!(super::FAMILY, 0x009a_50b0, super::combat_threat_map::remove_expired(e, crate::word_as(threat_map)));
}
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
});
}

// Typed from 00991d60
pub fn query_offset(e: &mut Engine, this: Ptr, id: u32) -> Ptr {
    const FIELD_1: u32 = 1;
    let manager = this.addr();
    let mut index = 0u32;
    while index < component_group_count(e, manager) {
        let group = component_group_at(e, manager, index);
        if (group != 0)
            && ((engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, group)
            )) == id)
        {
            return Ptr::<()>::new(group);
        }
        index += FIELD_1;
    }
    Ptr::<()>::new(0)
}

// Typed from 00991dc0
pub fn invoke_member_at(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x430;
    const FIELD_1: u32 = 1;
    let manager = this.addr();
    let mut index = 0u32;
    while index < component_group_count(e, manager) {
        let group = component_group_at(e, manager, index);
        if group != 0 {
            let mut members = component_member_count(e, group);
            let mut member_index = 0u32;
            while member_index < members {
                let member = engine_core::typed_call!(
                    super::FAMILY,
                    0x0090_3600,
                    super::methods::highprocess_query_offset(
                        e,
                        crate::word_as(group),
                        crate::word_as(member_index)
                    )
                );
                e.vcall(member, SLOT, &args![]);
                let now = component_member_count(e, group);
                if now != members {
                    members = now;
                    member_index = member_index.wrapping_sub(1);
                }
                member_index = member_index.wrapping_add(1);
            }
        }
        index += FIELD_1;
    }
}

// Typed from 00991e80
pub fn combat_manager_create_combat_group(e: &mut Engine, this: Ptr) -> u32 {
    const FRAME_BYTES: u32 = 4;
    const MEMORY_CONTEXT: u32 = 0x2b;
    const SOURCE: u32 = 0x0108_d9f0;
    const SOURCE_LINE: u32 = 0x161;
    const GROUP_SIZE: u32 = 0x15c;
    const NEXT_GROUP: u32 = 0x34;
    const LIMIT: u32 = 0x40;
    const TOO_MANY_GROUPS_FORMAT: u32 = 0x0108_da40;
    let me = this.addr();
    e.with_stack(FRAME_BYTES, |e, guard_cell| {
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard_cell), crate::word_as(MEMORY_CONTEXT), 1u8, crate::word_as(SOURCE), crate::word_as(SOURCE_LINE)); words guard_cell, MEMORY_CONTEXT, 1u32, SOURCE, SOURCE_LINE);
let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(GROUP_SIZE))).addr();
let group = if block != 0 { let number = e.mem.u32(me.wrapping_add(NEXT_GROUP)); // 00991ee2 saves the constructor argument before 00991eeb reloads the counter.
let next = e.mem.u32(me.wrapping_add(NEXT_GROUP)).wrapping_add(1);
e.mem.set_u32(me.wrapping_add(NEXT_GROUP), next); engine_core::typed_call!(super::FAMILY, 0x0098_5d10, super::group::construct(e, Ptr::new(block), number)).addr() } else { 0u32 };
let guard_output = e.with_stack(FRAME_BYTES, |e, slot| {
e.mem.set_u32(slot.addr(), group);
let index = engine_core::typed_call!(super::FAMILY, 0x0099_38d0, combatmanager_update_array_set_at_grow(e, crate::word_as(Ptr::<()>::new(me)), crate::word_as(slot)); inline);
if index > LIMIT {
e.call(0x005b_5e40, &args![TOO_MANY_GROUPS_FORMAT, LIMIT, index]);
}
let group = e.mem.u32(slot.addr());
engine_core::typed_call!(crate::save::FAMILY, 0x0053_7e90, crate::save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(e, crate::word_as(group), crate::word_as(index)));
e.mem.u32(slot.addr())
});
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard_cell)));
guard_output
})
}

// Typed from 00991f80
pub fn combat_manager_split_player_combat_group(e: &mut Engine, this: Ptr, target: Ptr) -> u32 {
    const PLAYER_POINTER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x3f8;
    const SLOT_2: u32 = 0x3fc;
    const TEAMMATE_NOT_MOVED_FORMAT: u32 = 0x0108_dab0;
    let player = e.mem.u32(PLAYER_POINTER);
    let mut group = e.vcall(player, SLOT, &args![]).u32();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_69a0,
        crate::ai::combat_roster::remove_member(e, crate::word_as(group), crate::word_as(target))
    );
    if engine_core::typed_call!(
        super::FAMILY,
        0x0099_0890,
        super::methods::bs_simple_array_get_offset(e, crate::word_as(group))
    ) > 1
    {
        let old = group;
        let player = e.mem.u32(PLAYER_POINTER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_69a0,
            crate::ai::combat_roster::remove_member(e, crate::word_as(old), crate::word_as(player))
        );
        group = engine_core::typed_call!(super::FAMILY, 0x0099_1e80, combat_manager_create_combat_group(e, crate::word_as(this)); inline);
        let player = e.mem.u32(PLAYER_POINTER);
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_67d0,
            super::group::add_member(e, crate::word_as(group), crate::word_as(player))
        );
        let player = e.mem.u32(PLAYER_POINTER);
        e.vcall(player, SLOT_2, &args![group]);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_6740,
            crate::ai::combat_roster::copy_group_targets(
                e,
                crate::word_as(group),
                crate::word_as(old)
            )
        );
        let mut i = 0u32;
        while i < engine_core::typed_call!(
            super::FAMILY,
            0x0099_0890,
            super::methods::bs_simple_array_get_offset(e, crate::word_as(old))
        ) {
            let member = engine_core::typed_call!(
                super::FAMILY,
                0x0090_3600,
                super::methods::highprocess_query_offset(e, crate::word_as(old), crate::word_as(i))
            );
            if (engine_core::typed_call!(
                super::FAMILY,
                0x0056_6950,
                super::movement::force_next_update(e, crate::word_as(member))
            ) != 0)
            {
                if engine_core::typed_call!(
                    super::FAMILY,
                    0x0098_67d0,
                    super::group::add_member(e, crate::word_as(group), crate::word_as(member))
                ) {
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0098_69a0,
                        crate::ai::combat_roster::remove_member(
                            e,
                            crate::word_as(old),
                            crate::word_as(member)
                        )
                    );
                    e.vcall(member, SLOT_2, &args![group]);
                    i = i.wrapping_sub(1);
                } else {
                    let name = component_actor_name(e, member);
                    let id = engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0084_e3a0,
                        engine_core::typed::leaf::word_at_c(e, member)
                    );
                    e.call(0x005b_5e40, &args![TEAMMATE_NOT_MOVED_FORMAT, name, id]);
                }
            }
            i = i.wrapping_add(1);
        }
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_6410,
        crate::ai::combat_roster::add_target(e, crate::word_as(group), crate::word_as(target))
    );
    let new_group = engine_core::typed_call!(super::FAMILY, 0x0099_1e80, combat_manager_create_combat_group(e, crate::word_as(this)); inline);
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_67d0,
        super::group::add_member(e, crate::word_as(new_group), crate::word_as(target))
    );
    new_group
}

// Typed from 00992920
pub fn combatmanager_invoke_object_test(e: &mut Engine, this: Ptr, actor: Ptr) {
    const OBJECT_POINTER: u32 = 0x011d_df38;
    const SLOT: u32 = 0x100;
    const STEP: u32 = 0x1c;
    const STEP_2: u32 = 0x14;
    let me = this.addr();
    let object = e.mem.u32(OBJECT_POINTER);
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(object))
    ) {
        return;
    }
    let mut chosen = 0u32;
    if e.vcall(actor.addr(), SLOT, &args![]).bool() {
        chosen = actor.addr();
    }
    let mut i = 0u32;
    while i < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(this)); registers this).u32() {
let group = component_group_at_2(e, this, i);
if group != 0 {
engine_core::typed_call!(crate::dispatch::FAMILY, 0x0098_7820, crate::dispatch::runtime_objects::invoke_member_count(e, crate::word_as(group), crate::word_as(actor)));
}
i = i.wrapping_add(1);
};
    if chosen != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_2a30,
            super::lifecycle::combatmanager_invoke_field_10(
                e,
                crate::word_as(this),
                crate::word_as(chosen)
            )
        );
        let target_map = e.mem.u32(me.wrapping_add(STEP));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_41e0,
            crate::ai::combattargetmap::fn_009a41e0(
                e,
                crate::word_as(target_map),
                crate::word_as(chosen)
            )
        );
    }
    let threat_map = e.mem.u32(me.wrapping_add(STEP_2));
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_51e0,
        super::combat_threat_map::remove_threat(
            e,
            crate::word_as(threat_map),
            crate::word_as(actor)
        )
    );
}

// Typed from 00993440
pub fn combat_manager_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const STEP: u32 = 0x34;
    const ARGUMENT: u32 = 4;
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const ARGUMENT_2: u32 = 0x15c;
    const FIELD_8: u32 = 8;
    const STEP_2: u32 = 0x14;
    const FRAME_BYTES_2: u32 = 4;
    const STEP_3: u32 = 0x10;
    const STEP_4: u32 = 0x20;
    const STEP_5: u32 = 0x24;
    const STEP_6: u32 = 0x2c;
    let me = this.addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(me.wrapping_add(STEP)),
            crate::word_as(ARGUMENT)
        )
    );
    let groups = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    e.with_stack(FRAME_BYTES, |e, frame| {
let f = frame.addr();
let mut i = 0u32;
while i < groups {
e.mem.set_u32(f, 0);
engine_core::typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(f), crate::word_as(ARGUMENT)));
e.mem.set_u32(f + FIELD_4, 0);
engine_core::typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(f + FIELD_4), crate::word_as(ARGUMENT)));
let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_2))).addr();
let group = if block != 0 { engine_core::typed_call!(super::FAMILY, 0x0098_5d10, super::group::construct(e, Ptr::new(block), 0u32)).addr() } else { 0u32 };
e.mem.set_u32(f + FIELD_8, group);
let index = e.mem.u32(f);
engine_core::typed_call!(crate::save::FAMILY, 0x0053_7e90, crate::save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(e, crate::word_as(group), crate::word_as(index)));
let second = e.mem.u32(f + FIELD_4);
engine_core::typed_call!(super::FAMILY, 0x006e_cd40, super::fields::combatprocedureattackmelee_write_u32_at_4(e, crate::word_as(group), crate::word_as(second)));
engine_core::typed_call!(super::FAMILY, 0x0098_e3d0, super::group::load(e, Ptr::new(group), buffer));
let index = e.mem.u32(f);
engine_core::typed_call!(crate::dispatch::FAMILY, 0x0047_0000, crate::dispatch::misc_018::ni_t_array_set_at_grow(e, crate::word_as(this), crate::word_as(index), crate::word_as(f + FIELD_8)));
i = i.wrapping_add(1);
};
});
    let threat_map = e.mem.u32(me.wrapping_add(STEP_2));
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_5a70,
        super::combat_threat_map::load_game(e, crate::word_as(threat_map), crate::word_as(buffer))
    );
    let actors = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    let mut i = 0u32;
    while i < actors {
        let id = e.with_stack(FRAME_BYTES_2, |e, word| {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_48e0,
                crate::save::load_game_buffer::load_form_id_into(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(word)
                )
            );
            e.mem.u32(word.addr())
        });
        let map = Ptr::<()>::new(e.mem.u32(me.wrapping_add(STEP_3)));
        e.inline_helper()
            .call(0x0084_4310, &args![map, id, 0u32, 0u32]);
        i = i.wrapping_add(1);
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5ff0,
        crate::ai::combat_procedures::combat_time_stamp_load_game(
            e,
            crate::word_as(me.wrapping_add(STEP_4)),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f20,
        crate::ai::combat_procedures::combat_timer_load_game(
            e,
            crate::word_as(me.wrapping_add(STEP_5)),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_5f20,
        crate::ai::combat_procedures::combat_timer_load_game(
            e,
            crate::word_as(me.wrapping_add(STEP_6)),
            crate::word_as(buffer)
        )
    );
}

// Typed from 00993790
pub fn combatmanager_invoke_group_count(e: &mut Engine, this: Ptr, word: u32) {
    const STEP: u32 = 0x14;
    let mut i = 0u32;
    while i < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(this)); registers this).u32() {
let group = component_group_at_2(e, this, i);
if group != 0 {
engine_core::typed_call!(crate::ai::FAMILY, 0x0098_eb30, crate::ai::combat_groups::combatgroup_invoke_member_count_2(e, crate::word_as(group), crate::word_as(word)));
}
i = i.wrapping_add(1);
};
    let threat_map = e.mem.u32(this.addr().wrapping_add(STEP));
    engine_core::typed_call!(
        super::FAMILY,
        0x009a_5cd0,
        super::combat_threat_map::set_all_debug(
            e,
            crate::word_as(threat_map),
            crate::word_as(word)
        )
    );
}

// Typed from 009938d0
pub fn combatmanager_update_array_set_at_grow(e: &mut Engine, this: Ptr, element: Ptr) -> u32 {
    const M_US_SIZE: u32 = 0xa;
    const M_P_BASE: u32 = 4;
    const STEP: u32 = 4;
    const M_US_E_SIZE: u32 = 0xc;
    if e.mem.u32(element.addr()) == 0 {
        return u32::MAX;
    }
    let mut index = 0u16;
    while index < e.mem.u16(this.byte_add(M_US_SIZE).addr()) {
        let base = e.mem.u32(this.byte_add(M_P_BASE).addr());
        let slot = base.wrapping_add(u32::from(index) * STEP);
        if e.mem.u32(slot) == 0 {
            let value = e.mem.u32(element.addr());
            e.mem.set_u32(slot, value);
            let count = e.mem.u16(this.byte_add(M_US_E_SIZE).addr());
            e.mem
                .set_u16(this.byte_add(M_US_E_SIZE).addr(), count.wrapping_add(1));
            return u32::from(index);
        }
        index = index.wrapping_add(1);
    }
    let size = e.mem.u16(this.byte_add(M_US_SIZE).addr());
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0047_0000,
        crate::dispatch::misc_018::ni_t_array_set_at_grow(
            e,
            crate::word_as(this),
            u32::from(size),
            crate::word_as(element)
        )
    )
}

// Typed from 00993a80
pub fn ni_t_map_base_actor_int64_get_next(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    key: Ptr,
    value: Ptr,
) {
    const STEP: u32 = 4;
    const STEP_2: u32 = 8;
    const STEP_3: u32 = 0xc;
    const SLOT: u32 = 4;
    const M_UI_HASH_SIZE: u32 = 4;
    const M_PPK_HASH_TABLE: u32 = 8;
    const STRIDE: u32 = 4;
    let item = e.mem.u32(position.addr());
    let item_key = e.mem.u32(item.wrapping_add(STEP));
    e.mem.set_u32(key.addr(), item_key);
    let low = e.mem.u32(item.wrapping_add(STEP_2));
    e.mem.set_u32(value.addr(), low);
    let high = e.mem.u32(item.wrapping_add(STEP_3));
    e.mem.set_u32(value.addr().wrapping_add(STEP), high);
    let next = e.mem.u32(item);
    if next != 0 {
        e.mem.set_u32(position.addr(), next);
        return;
    }
    let item_key = e.mem.u32(item.wrapping_add(STEP));
    let mut bucket = e.vcall(this.addr(), SLOT, &args![item_key]).u32();
    bucket = bucket.wrapping_add(1);
    while bucket < e.mem.u32(this.byte_add(M_UI_HASH_SIZE).addr()) {
        let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
        let head = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(STRIDE)));
        if head != 0 {
            e.mem.set_u32(position.addr(), head);
            return;
        }
        bucket = bucket.wrapping_add(1);
    }
    e.mem.set_u32(position.addr(), 0);
}

// Typed from 00993f70
pub fn invoke_operator_delete(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    let mut index = 0u32;
    while index < (e.mem.u32(this.addr() + FIELD_4)) {
        let block = component_step(e, this, index);
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(block))
        );
        index = index.wrapping_add(1);
    }
    let steps = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(steps))
    );
}

// Typed from 00994270
pub fn combat_plan_get_index_for_step(e: &mut Engine, this: Ptr, step: u32) -> u32 {
    const STEP: u32 = 4;
    const STRIDE: u32 = 4;
    const STEP_NOT_FOUND_FORMAT: u32 = 0x0108_dba8;
    let me = this.addr();
    let mut i = 0u32;
    while i < e.mem.u32(me.wrapping_add(STEP)) {
        let steps = e.mem.u32(me);
        if e.mem.u32(steps.wrapping_add(i.wrapping_mul(STRIDE))) == step {
            return i;
        }
        i = i.wrapping_add(1);
    }
    e.call(0x005b_5e40, &args![STEP_NOT_FOUND_FORMAT, step]);
    0
}

// Typed from 009942d0
pub fn invoke_offset(e: &mut Engine, this: Ptr, context: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    let mut index = 0u32;
    while index < (e.mem.u32(this.addr() + FIELD_4)) {
        let current = component_step(e, this, index);
        let action = e.mem.u32(current);
        let step = component_step(e, this, index);
        let value = e.mem.u32(step + FIELD_C);
        if !e
            .inline_helper()
            .call(0x0099_4350, &args![this, index, action, value, context])
            .bool()
        {
            index = index.wrapping_sub(1);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00994860
pub fn combatplan_test_step_action(e: &mut Engine, this: Ptr, action: u32) -> bool {
    const STEP: u32 = 4;
    const STRIDE: u32 = 4;
    let me = this.addr();
    let mut i = 0u32;
    while i < e.mem.u32(me.wrapping_add(STEP)) {
        let steps = e.mem.u32(me);
        let step = e.mem.u32(steps.wrapping_add(i.wrapping_mul(STRIDE)));
        let first = e.mem.u32(step);
        if crate::forms::unplaced_a_005::read_word_24(e, first) == action {
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}

// Typed from 009948f0
pub fn update_save_data(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    let p = this.addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(p + FIELD_4),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    let mut index = 0u32;
    while index < e.mem.u32(p + FIELD_4) {
        let steps = e.mem.u32(p);
        let current = e.mem.u32(steps.wrapping_add(index.wrapping_mul(STRIDE)));
        let action = e.mem.u32(current);
        let id = crate::word_as::<u8>(crate::forms::unplaced_a_005::read_word_24(e, action));
        e.with_stack(1, |e, byte| {
            e.mem.set_u8(byte.addr(), id);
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
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(current + FIELD_C),
                crate::word_as(ARGUMENT),
                0u32
            )
        );
        index = index.wrapping_add(1);
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(p + FIELD_8),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    let goal = e.mem.u32(p + FIELD_C);
    let id = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(goal))
    ))
    .u8();
    e.with_stack(1, |e, byte| {
        e.mem.set_u8(byte.addr(), id);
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

// Typed from 009949a0
pub fn update_load_data(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    let p = this.addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(p + FIELD_4),
            crate::word_as(ARGUMENT)
        )
    );
    let length = e.mem.u32(p + FIELD_4);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_3fd0,
        crate::ai::run_00993d60::fn_00993fd0(e, crate::word_as(this), crate::word_as(length))
    );
    let mut index = 0u32;
    while index < e.mem.u32(p + FIELD_4) {
        let steps = e.mem.u32(p);
        let current = e.mem.u32(steps.wrapping_add(index.wrapping_mul(STRIDE)));
        let id = e.with_stack(1, |e, byte| {
            e.mem.set_u8(byte.addr(), 0);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(byte),
                    1u32
                )
            );
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(current + FIELD_C),
                    crate::word_as(ARGUMENT)
                )
            );
            e.mem.u8(byte.addr())
        });
        let action = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_2070,
            crate::ai::actor_state::combatcontroller_get_action_table(
                e,
                crate::word_as(u32::from(id))
            )
        );
        e.mem.set_u32(current, action);
        e.mem.set_u32(current + FIELD_4, 0);
        e.mem.set_u32(current + FIELD_8, 0);
        index = index.wrapping_add(1);
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(p + FIELD_8),
            crate::word_as(ARGUMENT)
        )
    );
    let id = e.with_stack(1, |e, byte| {
        e.mem.set_u8(byte.addr(), 0);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(byte),
                1u32
            )
        );
        e.mem.u8(byte.addr())
    });
    let goal = e
        .inline_helper()
        .call(0x0099_4a80, &args![u32::from(id)])
        .u32();
    e.mem.set_u32(p + FIELD_C, goal);
}

// Typed from 00995910
pub fn combatplanner_invoke_free(e: &mut Engine, this: Ptr) {
    const COUNT: u32 = 0x16;
    const VALUE: u32 = 8;
    const VALUE_2: u32 = 4;
    const VALUE_3: u32 = 0x60;
    let me = this.addr();
    for i in 0..COUNT {
        let block = e.mem.u32(me.wrapping_add(VALUE + VALUE_2 * i));
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(block))
        );
        let object = e.mem.u32(me.wrapping_add(VALUE_3 + VALUE_2 * i));
        if object != 0 {
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006d_3370,
                crate::pathing::pathfind_cover_objects::combat_cover_location_scalar_deleting_dtor(
                    e,
                    crate::word_as(object),
                    1u32
                )
            );
        }
    }
}

// Typed from 00996370
pub fn combatplanner_test_step(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    key: Ptr,
    entry: Ptr,
) -> bool {
    const STEP: u32 = 0x1c;
    const STEP_2: u32 = 0x20;
    const LIMIT: u32 = 0x7f7;
    const STRIDE: u32 = 4;
    let current = e.mem.u32(position.addr());
    if current == 0 {
        return false;
    }
    let entry_key = e.mem.u32(current.wrapping_add(STEP));
    e.mem.set_u32(key.addr(), entry_key);
    e.mem.set_u32(entry.addr(), current);
    let next = e.mem.u32(current.wrapping_add(STEP_2));
    if next != 0 {
        e.mem.set_u32(position.addr(), next);
        return true;
    }
    let entry_key = e.mem.u32(current.wrapping_add(STEP));
    let bucket = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x0099_6840, crate::ai::combat_coordination::clear_plan_hash(e, crate::word_as(this), crate::word_as(entry_key)); inline)).u32();
    let mut i = bucket.wrapping_add(1);
    while i < LIMIT {
        let head = e.mem.u32(this.addr().wrapping_add(i.wrapping_mul(STRIDE)));
        if head != 0 {
            e.mem.set_u32(position.addr(), head);
            return true;
        }
        i = i.wrapping_add(1);
    }
    e.mem.set_u32(position.addr(), 0);
    false
}

// Typed from 00997400
pub fn combat_location_set_ref(e: &mut Engine, this: Ptr, reference: u32) {
    const P_REF: u32 = 0x10;
    e.mem.set_u32(this.byte_add(P_REF).addr(), reference);
    component_combat_location_copy_ref_location(e, this);
}

// Typed from 00997440
pub fn combat_location_update_ref_location(e: &mut Engine, this: Ptr) {
    const P_REF: u32 = 0x10;
    if e.mem.u32(this.byte_add(P_REF).addr()) != 0 {
        component_combat_location_copy_ref_location(e, this);
    }
}

// Typed from 009975c0
pub fn combatstate_update_f_radius(e: &mut Engine, this: Ptr) {
    const F_RADIUS: u32 = 0x18;
    const MAX_FLOAT: u32 = 0x0108_df70;
    const MASK: u32 = 0x8000_0000;
    const F_TIME_STAMP: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    e.mem.set_f32(this.byte_add(F_RADIUS).addr(), 0.0f32);
    let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(MAX_FLOAT)) ^ MASK;
    let stamp = component_time_stamp_word(e, bits);
    e.mem.set_u32(this.byte_add(F_TIME_STAMP).addr(), stamp);
    engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_bde0, crate::pathing::arrays::clear_54(e, crate::word_as(this.addr() + FIELD_20), 1u8); words this.addr() + FIELD_20, 1u32);
}

// Typed from 0099a5e0
pub fn combatstate_update_f_last_attack_time_stamp(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const F_LAST_ATTACK_TIME_STAMP: u32 = 0x9c;
    const ARGUMENT: u32 = 0xa4;
    const MAX_FLOAT: u32 = 0x0108_df70;
    const MASK: u32 = 0x8000_0000;
    const F_FIRING_STARTED_TIME_STAMP: u32 = 0xa4;
    let now = component_game_time_bits(e);
    let stamp = component_time_stamp_word(e, now);
    e.mem
        .set_u32(this.byte_add(F_LAST_ATTACK_TIME_STAMP).addr(), stamp);
    let firing = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7f50,
        crate::pathing::search::first_float(e, crate::word_as(this.addr().wrapping_add(ARGUMENT)))
    );
    let lowest = f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(MAX_FLOAT)) ^ MASK,
    ));
    if lowest == firing {
        let now = component_game_time_bits(e);
        let stamp = component_time_stamp_word(e, now);
        e.mem
            .set_u32(this.byte_add(F_FIRING_STARTED_TIME_STAMP).addr(), stamp);
    }
}

// Typed from 0099a680
pub fn combatstate_update_f_last_attack_time_stamp_2(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const F_LAST_ATTACK_TIME_STAMP: u32 = 0x9c;
    let now = component_game_time_bits(e);
    let stamp = component_time_stamp_word(e, now);
    e.mem
        .set_u32(this.byte_add(F_LAST_ATTACK_TIME_STAMP).addr(), stamp);
}

// Typed from 0099a6b0
pub fn combatstate_update_time_stamp_elapsed(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
    const ARGUMENT: u32 = 0xa0;
    const ONE_DOUBLE: u32 = 0x0101_2070;
    const F_LAST_DAMAGED_BY_ATTACKER_TIME_STAMP: u32 = 0xa0;
    const C_FLEE_STATE: u32 = 0xd8;
    const LIMIT: u8 = 2;
    let elapsed = e
        .call(0x0043_5e00, &args![this.addr().wrapping_add(ARGUMENT)])
        .f64();
    let one = e.mem.f64(ONE_DOUBLE);
    if elapsed > one {
        engine_core::typed_call!(super::FAMILY, 0x009a_0c50, combatstate_invoke_get_world_location(e, crate::word_as(this), 1u8); words this, 1u32);
    }
    let now = component_game_time_bits(e);
    let stamp = component_time_stamp_word(e, now);
    e.mem.set_u32(
        this.byte_add(F_LAST_DAMAGED_BY_ATTACKER_TIME_STAMP).addr(),
        stamp,
    );
    if e.mem.u8(this.byte_add(C_FLEE_STATE).addr()) == LIMIT {
        engine_core::typed_call!(crate::ai::FAMILY, 0x009a_1280, crate::ai::combat_procedures::combat_state_boost_confidence(e, crate::word_as(this), crate::word_as(1u32)); words this, 1u32);
    }
}

// Typed from 0099a7d0
pub fn combatstate_is_fleeing(
    e: &mut Engine,
    this: Ptr,
    activated: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
    const P_COMBAT_CONTROLLER: u32 = 0x1c4;
    const LIMIT: u32 = 0x1c;
    const I_LAST_FLEE_DOOR: u32 = 0xdc;
    const F_LAST_FLEE_DOOR_TIME_STAMP: u32 = 0xe0;
    let controller = e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr());
    if !engine_core::typed_call!(
        super::FAMILY,
        0x0098_1990,
        super::methods::combat_controller_is_fleeing(e, crate::word_as(controller))
    ) {
        return;
    }
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, activated)
    );
    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() != LIMIT {
return;
}
    let door = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, activated)
    );
    e.mem.set_u32(this.byte_add(I_LAST_FLEE_DOOR).addr(), door);
    let now = component_game_time_bits(e);
    let stamp = component_time_stamp_word(e, now);
    e.mem
        .set_u32(this.byte_add(F_LAST_FLEE_DOOR_TIME_STAMP).addr(), stamp);
}

// Typed from 009a02a0
pub fn combat_state_check_movement(
    e: &mut Engine,
    this: Ptr,
    location: u32,
    check_unreachable: u8,
    skip_type_three: u8,
) -> bool {
    const P_LOCATION_TARGET: u32 = 0xc4;
    const ARGUMENT: u32 = 0x100;
    const LIMIT: u8 = 2;
    const LIMIT_2: u8 = 3;
    const FIELD_8: u32 = 8;
    const MINUS_ONE: u32 = 0x0101_2054;
    if e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr()) != 0 {
        let mut check = false;
        if (e
            .mem
            .u8((Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr()))).addr())
            == 1)
            && (!engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_1580,
                crate::forms::methods::tesdatahandler_get_offset(
                    e,
                    crate::word_as(this),
                    crate::word_as(ARGUMENT)
                )
            ))
        {
            check = true;
        }
        if !check {
            let kind = e
                .mem
                .u8((Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr()))).addr());
            if (kind == LIMIT) || ((kind == LIMIT_2) && (skip_type_three == 0)) {
                check = true;
            }
        }
        if check {
            let reach = e
                .inline_helper()
                .call(0x009a_0be0, &args![this])
                .f32()
                .to_bits();
            let target_location =
                ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr()))).addr())
                    + FIELD_8;
            let squared = f64::from(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x00527a40,
                crate::forms::forms_016::bgs_world_location_get_distance_squared(
                    e,
                    crate::word_as(location),
                    crate::word_as(target_location)
                )
            ));
            if ((crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(reach),
            ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(reach)))
            .wide())
                < squared
            {
                return false;
            }
        }
    }
    if check_unreachable != 0 {
        let radius = f32::from_bits(engine_core::x87::x87_quiet_bits(e.mem.u32(MINUS_ONE)));
        if engine_core::typed_call!(super::FAMILY, 0x009a_0f40, combat_state_is_location_unreachable(e, crate::word_as(this), crate::word_as(location), crate::word_as(radius)); inline)
        {
            return false;
        }
    }
    true
}

// Typed from 009a0c50
pub fn combatstate_invoke_get_world_location(e: &mut Engine, this: Ptr, replace: u8) {
    const P_LOCATION_TARGET: u32 = 0xc4;
    const LIMIT: u8 = 3;
    const P_COMBAT_CONTROLLER: u32 = 0x1c4;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const RECORD: u32 = 0x011c_fb2c;
    const FRAME_BYTES: u32 = 0x10;
    const ARGUMENT_3: u8 = 3;
    if (e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr()) != 0)
        && (!((e
            .mem
            .u8((Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr()))).addr())
            == LIMIT)
            && (replace != 0)))
    {
        return;
    }
    let controller = e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr());
    let source = engine_core::typed_call!(
        super::FAMILY,
        0x0098_0070,
        super::fields::combatcontroller_read_u32_at_f4(e, crate::word_as(controller))
    );
    let range = crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x0050_7b00, crate::forms::fields::teseffectshader_read_f32_at_4c(e, crate::word_as(source)); registers source).f64()).to_bits();
    let zero = e.mem.f64(ZERO_DOUBLE);
    if !(f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(range))) > zero) {
        return;
    }
    let attacker = super::components::component_attacker(e, this);
    let factor = super::components::component_setting_value_address(e, RECORD);
    let minimum = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(range),
        ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(factor))))
        .wide(),
    )
    .to_bits();
    e.with_stack(FRAME_BYTES, |e, world| {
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
        engine_core::typed_call!(crate::ai::FAMILY, 0x009a_0910, crate::ai::combat_coordination::set_location_target(e, crate::word_as(this), crate::word_as(location), crate::word_as(ARGUMENT_3), crate::word_as(f32::from_bits(engine_core::x87::x87_quiet_bits(minimum))), crate::word_as(f32::from_bits(engine_core::x87::x87_quiet_bits(range)))); inline);
    });
}

// Typed from 009a0d00
pub fn combat_state_add_unreachable_cover_location(e: &mut Engine, this: Ptr, key: u32) {
    const ARGUMENT: u32 = 0x164;
    const FIELD_4: u32 = 4;
    if key == 0 {
        return;
    }
    let array = this.addr().wrapping_add(ARGUMENT);
    let index = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_5460,
        crate::save::run_00845230::fn_00845460(e, crate::word_as(array))
    );
    let entry = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_50d0,
        crate::pathing::search::entry_8(e, crate::word_as(array), crate::word_as(index))
    );
    e.mem.set_u32(entry, key);
    let now = component_game_time_bits(e);
    let stamp = component_time_stamp_word(e, now);
    let entry = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_50d0,
        crate::pathing::search::entry_8(e, crate::word_as(array), crate::word_as(index))
    );
    e.mem.set_u32(entry + FIELD_4, stamp);
}

// Typed from 009a0ec0
pub fn combat_state_add_unreachable_location(e: &mut Engine, this: Ptr, world_location: u32) {
    const ARGUMENT: u32 = 0x174;
    const ARGUMENT_2: u32 = 4;
    const FIELD_10: u32 = 0x10;
    let array = this.addr().wrapping_add(ARGUMENT);
    let index = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_81d0,
        crate::interface::methods::levelupmenu_update_array_is_full(e, crate::word_as(array))
    );
    let entry = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3160,
        crate::pathing::search::entry_14(e, crate::word_as(array), crate::word_as(index))
    );
    component_copy_words(e, entry, world_location, ARGUMENT_2);
    let now = component_game_time_bits(e);
    let stamp = component_time_stamp_word(e, now);
    let entry = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3160,
        crate::pathing::search::entry_14(e, crate::word_as(array), crate::word_as(index))
    );
    e.mem.set_u32(entry + FIELD_10, stamp);
}

// Typed from 009a0f40
pub fn combat_state_is_location_unreachable(
    e: &mut Engine,
    this: Ptr,
    location: u32,
    radius: f32,
) -> bool {
    const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
    const SIXTEEN_THOUSAND_THREE_HUNDRED_EIGHTY_FOUR: u32 = 0x0106_6510;
    const ARGUMENT: u32 = 0x174;
    const FIELD_10: u32 = 0x10;
    const TEN_DOUBLE: u32 = 0x0102_0758;
    let minus_one = e.mem.f64(MINUS_ONE_DOUBLE);
    let bits = radius.to_bits();
    let radius_squared =
        if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(bits))) == minus_one {
            engine_core::x87::x87_quiet_bits(e.mem.u32(SIXTEEN_THOUSAND_THREE_HUNDRED_EIGHTY_FOUR))
        } else {
            crate::native::to_float(
                (crate::native::Main24::narrow(f64::from(f32::from_bits(
                    engine_core::x87::x87_quiet_bits(bits),
                ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(bits)))
                .wide(),
            )
            .to_bits()
        };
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
            crate::pathing::FAMILY,
            0x006d_ad90,
            crate::pathing::search::entry_14_of(e, crate::word_as(array), crate::word_as(index))
        );
        let age = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5e00,
            crate::cell_refs::reference_updates::extradataobjects_query(
                e,
                crate::word_as(entry + FIELD_10)
            )
        ))
        .f64();
        let limit = e.mem.f64(TEN_DOUBLE);
        if age > limit {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0098_f1f0,
                crate::ai::combat_roster::remove_members(
                    e,
                    crate::word_as(array),
                    crate::word_as(index),
                    crate::word_as(1u32)
                )
            );
            index = index.wrapping_sub(1);
        } else {
            let squared = f64::from(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x00527a40,
                crate::forms::forms_016::bgs_world_location_get_distance_squared(
                    e,
                    crate::word_as(entry),
                    crate::word_as(location)
                )
            ));
            if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
                radius_squared,
            ))) > squared
            {
                return true;
            }
        }
        index = index.wrapping_add(1);
    }
    false
}

// Typed from 009a1380
pub fn combatstate_test_c_current_confidence(e: &mut Engine, this: Ptr) -> bool {
    const C_CURRENT_CONFIDENCE: u32 = 0xc9;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const F_CONFIDENCE_MODIFIER: u32 = 0xcc;
    const F_THREAT_RATIO: u32 = 8;
    if super::components::component_target(e, this) == 0 {
        return false;
    }
    let confidence = u32::from(e.mem.u8(this.byte_add(C_CURRENT_CONFIDENCE).addr()));
    let mut value = crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x0047_eeb0, crate::forms::ai_form::copied_setting(e, crate::word_as(confidence)); registers confidence).f64()).to_bits();
    let zero = e.mem.f64(ZERO_DOUBLE);
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(value))) > zero {
        let modifier = e
            .mem
            .f32(this.byte_add(F_CONFIDENCE_MODIFIER).addr())
            .to_bits();
        value = crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(value),
            ))) - crate::native::Main24::narrow(engine_core::x87::x87_m32(modifier)))
            .wide(),
        )
        .to_bits();
    }
    let ratio = e.mem.f32(this.byte_add(F_THREAT_RATIO).addr()).to_bits();
    f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(value)))
        > f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(ratio)))
}

// Typed from 009a2a30
pub fn combat_state_init_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const P_LOCATION_TARGET: u32 = 0xc4;
    const COUNT: u32 = 5;
    const VALUE: u32 = 0x190;
    const VALUE_2: u32 = 4;
    const P_COMBAT_LOCATION: u32 = 0x18c;
    const P_LAST_TARGET: u32 = 0x1c0;
    const ACTOR_TYPE: u32 = 0x0118_46d4;
    const I_QUEUED_PATH_CHECK: u32 = 0x228;
    const COUNT_2: u32 = 7;
    const VALUE_3: u32 = 0x3c;
    const F_MAX_MODIFIED_COMBAT_WEAPON_DPS: u32 = 0x60;
    let target = e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr());
    if target != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_3220,
            super::components::combatstate_update_offset_2(
                e,
                crate::word_as(Ptr::<()>::new(target)),
                crate::word_as(buffer)
            )
        );
    }
    for index in 0..COUNT {
        let slot = {
            let off = VALUE + VALUE_2 * index;
            this.addr().wrapping_add(off)
        };
        if e.mem.u32(slot) == 0 {
            continue;
        }
        let item = e.mem.u32(slot);
        super::components::component_resolve_reference_at(e, item);
        let item = e.mem.u32(slot);
        let reference = e.mem.u32(item);
        if reference != 0 {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(reference), 1u8); words reference, 1u32);
        }
    }
    let location = e.mem.u32(this.byte_add(P_COMBAT_LOCATION).addr());
    if location != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_2cc0,
            super::components::combatstate_update_offset(
                e,
                crate::word_as(Ptr::<()>::new(location)),
                crate::word_as(buffer)
            )
        );
    }
    let last = e.mem.u32(this.byte_add(P_LAST_TARGET).addr());
    let resolved = if last != 0 {
        super::components::component_resolve_loaded_form(e, last, ACTOR_TYPE)
    } else {
        0u32
    };
    e.mem.set_u32(this.byte_add(P_LAST_TARGET).addr(), resolved);
    let queued = e.mem.i32(this.byte_add(I_QUEUED_PATH_CHECK).addr());
    if queued != (-1) {
        engine_core::typed_call!(crate::ai::FAMILY, 0x009a_1400, crate::ai::combat_coordination::queue_path_checks(e, crate::word_as(this), crate::word_as(u32::from_ne_bytes(queued.to_ne_bytes()))); inline);
    }
    for index in 0..COUNT_2 {
        let dps = engine_core::x87::x87_quiet_bits(e.mem.u32({
            let off = VALUE_3 + VALUE_2 * index;
            this.addr().wrapping_add(off)
        }));
        let best = engine_core::x87::x87_quiet_bits(
            e.mem
                .f32(this.byte_add(F_MAX_MODIFIED_COMBAT_WEAPON_DPS).addr())
                .to_bits(),
        );
        let value = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(best), crate::word_as(dps)); registers best, dps).f64();
        e.mem.set_f32(
            this.byte_add(F_MAX_MODIFIED_COMBAT_WEAPON_DPS).addr(),
            f32::from_bits(crate::native::to_float(value).to_bits()),
        );
    }
}

// Typed from 009a4690
#[allow(clippy::too_many_arguments)]
pub fn update_offset(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: f32,
    start_delay: f32,
    end_delay: f32,
    last: f32,
    keep_start: u8,
) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    let p = this.addr();
    e.mem.set_u32(p, first);
    e.mem.set_u32(
        p + FIELD_4,
        engine_core::x87::x87_quiet_bits(second.to_bits()),
    );
    if keep_start == 0 {
        let stamp = component_time_stamp(e, start_delay);
        e.mem.set_u32(p + FIELD_8, stamp);
    }
    let stamp = component_time_stamp(e, end_delay);
    e.mem.set_u32(p + FIELD_C, stamp);
    e.mem.set_u32(
        p + FIELD_10,
        engine_core::x87::x87_quiet_bits(last.to_bits()),
    );
}

// Typed from 009ae280
pub fn explosion_update_offset(e: &mut Engine, this: Ptr) {
    const FIELD_A0: u32 = 0xa0;
    const FRAME_BYTES: u32 = 0xb0;
    const FIELD_30: u32 = 0x30;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const ARGUMENT_2: u32 = 0x29;
    const SLOT: u32 = 0x1d0;
    const FIELD_20: u32 = 0x20;
    const ARGUMENT_3: u32 = 0x18;
    const SLOT_2: u32 = 0x9c;
    if !(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_2510,
        crate::scene::frame::word_equals(e, crate::word_as(this.addr() + FIELD_A0), 0u32)
    ))
    .bool())
    {
        return;
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    ))
    .ptr::<()>()
    .is_null()
    {
        return;
    }
    let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    ))
    .ptr::<()>();
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(parent))
    ))
    .ptr::<()>()
    .is_null()
    {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
let cinfo = Ptr::<()>::new(frame.addr() + FIELD_30);
let text_object = Ptr::<()>::new(frame.addr() + FIELD_1C);
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_e090, crate::cell_refs::lifecycle::tesobjectrefr_query_2(e, crate::word_as(cinfo)));
let sphere = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT)))).ptr::<()>();
let sphere_shape = if sphere.is_null() { Ptr::<()>::NULL } else { let radius = engine_core::typed_call!(crate::forms::FAMILY, 0x0064_4930, crate::forms::fields::combatformulas_read_f32_at_94(e, crate::word_as(this))); engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_e950, crate::cell_refs::components::bhk_sphere_shape_bhk_sphere_shape(e, crate::word_as(sphere), crate::word_as(radius), 1u8); registers sphere, radius, 1u32)).ptr::<()>() };
let shape = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::dispatch::FAMILY, 0x004a_e750, crate::dispatch::scene::character_proxy(e, crate::word_as(sphere_shape)))).ptr::<()>();
e.mem.set_u32(cinfo.addr() + FIELD_4, shape.addr());
let text_seed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_be10, crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e))).ptr::<()>();
let text = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x0062_2290, crate::havok::cell_mopp::pack3(e, crate::word_as(text_object), crate::word_as(ARGUMENT_2), crate::word_as(text_seed), 0u32))).ptr::<()>();
let text = Ptr::<()>::new(engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0055_9450, engine_core::typed::leaf::word_at_0(e, text)));
e.mem.set_u32(cinfo.addr(), text.addr());
if !e.vcall(this.addr(), SLOT, &args![]).ptr::<()>().is_null() {
let node = e.vcall(this.addr(), SLOT, &args![]).ptr::<()>();
let rotation = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1130, crate::forms::unplaced_members::member_68(e, crate::word_as(node)))).ptr::<()>();
engine_core::typed_call!(super::FAMILY, 0x009a_e4a0, super::operations::explosion_query_offset(e, crate::word_as(Ptr::<()>::new(cinfo.addr() + FIELD_20)), crate::word_as(rotation)));
} else {
engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_e120, crate::cell_refs::operations::tesobjectrefr_invoke_offset_2(e, crate::word_as(cinfo.addr() + FIELD_20)));
}
let allocation = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT_3)))).ptr::<()>();
let phantom = if allocation.is_null() { Ptr::<()>::NULL } else { engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_e2d0, crate::cell_refs::components::bhk_simple_shape_phantom_bhk_simple_shape_phantom(e, crate::word_as(allocation), crate::word_as(cinfo)))).ptr::<()>() };
engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(this.addr() + FIELD_A0), crate::word_as(phantom)));
let phantom = Ptr::<()>::new(engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0055_9450, engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_A0)));
let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(this)))).ptr::<()>();
let world = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_43c0, crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(parent)))).ptr::<()>();
e.vcall(phantom.addr(), SLOT_2, &args![world]);
engine_core::typed_call!(crate::refr_3d::FAMILY, 0x0056_ea90, crate::refr_3d::collision::fn_0056ea90(e, crate::word_as(cinfo)));
});
}

// Typed from 009afca0
pub fn explosion_invoke_global(e: &mut Engine, this: Ptr, point: Ptr) {
    const GLOBAL: u32 = 0x0126_8430;
    let target = e.mem.u32(GLOBAL);
    e.call(target, &args![point, this]);
}

// Typed from 009afcc0
pub fn explosion_update_global(e: &mut Engine, this: Ptr) {
    const GLOBAL: u32 = 0x011d_ea3c;
    const FIELD_A0: u32 = 0xa0;
    const SLOT: u32 = 0x100;
    const LIMIT: u32 = 4;
    const FIELD_C8: u32 = 0xc8;
    const GLOBAL_2: u32 = 0x0101_2060;
    const SLOT_2: u32 = 0x1f4;
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_D5: u32 = 0xd5;
    let player = Ptr::<()>::new(e.mem.u32(GLOBAL));
    let player_target = e
        .inline_helper()
        .call(0x009b_0e00, &args![this, player, 0u8, 1u8])
        .ptr::<()>();
    let phantom = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_A0)
    );
    if phantom != 0 {
        let mut index = 0u32;
        loop {
            let array = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                super::FAMILY,
                0x009a_fed0,
                super::lifecycle::explosion_query_in_order(
                    e,
                    crate::word_as(Ptr::<()>::new(phantom))
                )
            ))
            .ptr::<()>();
            let count = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, array)
            );
            if index >= count {
                break;
            }
            let array = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                super::FAMILY,
                0x009a_fed0,
                super::lifecycle::explosion_query_in_order(
                    e,
                    crate::word_as(Ptr::<()>::new(phantom))
                )
            ))
            .ptr::<()>();
            let collidable_slot = engine_core::typed_call!(
                crate::env::FAMILY,
                0x0062_9ab0,
                crate::env::loadedareabound::fn_00629ab0(
                    e,
                    crate::word_as(array),
                    crate::word_as(index)
                )
            )
            .addr();
            let collidable = e.mem.u32(collidable_slot);
            let av_object = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_5820,
                crate::forms::file_records::get_av_object_for_collidable(
                    e,
                    crate::word_as(collidable)
                )
            );
            let reference = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0056_f930,
                crate::scene::helpers::reference_for_3d(e, crate::word_as(av_object))
            );
            if reference != 0 {
                let actor = e.vcall(reference, SLOT, &args![]).bool();
                if !(actor
                    && (engine_core::typed_call!(
                        super::FAMILY,
                        0x008a_ce90,
                        super::actor_life_state::is_ghost(e, crate::word_as(reference))
                    ) != 0))
                {
                    let collidable_slot = engine_core::typed_call!(
                        crate::env::FAMILY,
                        0x0062_9ab0,
                        crate::env::loadedareabound::fn_00629ab0(
                            e,
                            crate::word_as(array),
                            crate::word_as(index)
                        )
                    )
                    .addr();
                    let collidable = e.mem.u32(collidable_slot);
                    let owner = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004b_59f0,
                        crate::forms::operations::globalfunc_query_in_order(
                            e,
                            crate::word_as(collidable)
                        )
                    );
                    let flags = if owner == 0 {
                        0u32
                    } else {
                        u32::from(
                            engine_core::typed_call!(
                                crate::forms::FAMILY,
                                0x0051_7670,
                                crate::forms::operations::query_plus_e0(e, crate::word_as(owner))
                            ) < LIMIT,
                        )
                    };
                    let record = if reference == player.addr() {
                        player_target
                    } else if reference == (e.mem.u32(this.addr() + FIELD_C8)) {
                        Ptr::<()>::new(0)
                    } else {
                        e.inline_helper()
                            .call(
                                0x009b_0e00,
                                &args![
                                    this,
                                    Ptr::<()>::new(reference),
                                    0u8,
                                    flags.to_le_bytes()[0]
                                ],
                            )
                            .ptr::<()>()
                    };
                    if (!record.is_null()) && e.vcall(reference, SLOT, &args![]).bool() {
                        let damage = e.inline_helper().call(0x009b_0f80, &args![this]).f32();
                        if f64::from(damage) > e.mem.f64(GLOBAL_2) {
                            let position = e.vcall(this.addr(), SLOT_2, &args![]).u32();
                            let distance = e.with_stack(FRAME_BYTES, |e, point| {
                                let coordinate = engine_core::typed_call!(
                                    crate::draw::FAMILY,
                                    0x0045_bb80,
                                    crate::draw::packet::world_translate(
                                        e,
                                        crate::word_as(av_object)
                                    )
                                );
                                let coordinate = engine_core::typed_call!(
                                    crate::pathing::FAMILY,
                                    0x0043_9ef0,
                                    crate::pathing::point::subtract(
                                        e,
                                        crate::word_as(coordinate),
                                        crate::word_as(point),
                                        crate::word_as(position)
                                    )
                                )
                                .addr();
                                engine_core::typed_call!(
                                    crate::pathing::FAMILY,
                                    0x0045_7990,
                                    crate::pathing::point::length(e, crate::word_as(coordinate))
                                )
                            });
                            e.inline_helper().call(
                                0x009b_1510,
                                &args![this, record, Ptr::<()>::new(av_object), distance],
                            );
                        }
                    }
                }
            }
            index = index.wrapping_add(1);
        }
    }
    e.mem.set_u8(this.addr() + FIELD_D5, 1);
}

// Typed from 009b1090
pub fn explosion_start_sounds(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 0xc;
    const RECORD: u32 = 0x4000_0182;
    const FIELD_AC: u32 = 0xac;
    const FIELD_B8: u32 = 0xb8;
    e.inline_helper().call(0x009b_11c0, &args![this]);
    {
        {
            let base = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            );
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_d3c0,
                crate::forms::fields::read_u32_at_84(e, crate::word_as(base))
            ) != 0
            {
                let base = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(this))
                );
                let sound = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_d3c0,
                    crate::forms::fields::read_u32_at_84(e, crate::word_as(base))
                );
                let id = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0084_e3a0,
                    engine_core::typed::leaf::word_at_c(e, sound)
                );
                e.with_stack(FRAME_BYTES, |e, handle| {
let result = engine_core::typed_call!(super::FAMILY, 0x0093_3150, super::mobile_object::play_sound_id(e, crate::word_as(this), crate::word_as(handle), crate::word_as(id), 0u8, crate::word_as(RECORD), 1u32); words this, handle, id, 0u32, RECORD, 1u32).addr();
engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8900, crate::extra_data::access::sound_handle_copy(e, crate::word_as(this.addr() + FIELD_AC), crate::word_as(result)));
engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(handle)));
});
            }
        }
        {
            let base = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            );
            if engine_core::typed_call!(
                super::FAMILY,
                0x0091_85e0,
                super::operations::middlehighprocess_get_u32(e, crate::word_as(base))
            ) != 0
            {
                let base = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(this))
                );
                let sound = engine_core::typed_call!(
                    super::FAMILY,
                    0x0091_85e0,
                    super::operations::middlehighprocess_get_u32(e, crate::word_as(base))
                );
                let id = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0084_e3a0,
                    engine_core::typed::leaf::word_at_c(e, sound)
                );
                e.with_stack(FRAME_BYTES, |e, handle| {
let result = engine_core::typed_call!(super::FAMILY, 0x0093_3150, super::mobile_object::play_sound_id(e, crate::word_as(this), crate::word_as(handle), crate::word_as(id), 0u8, crate::word_as(RECORD), 1u32); words this, handle, id, 0u32, RECORD, 1u32).addr();
engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8900, crate::extra_data::access::sound_handle_copy(e, crate::word_as(this.addr() + FIELD_B8), crate::word_as(result)));
engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(handle)));
});
            }
        }
    };
}

// Typed from 009b1720
pub fn explosion_get_step(e: &mut Engine, this: Ptr, reference: Ptr) -> Ptr {
    const STEP: u32 = 0xa4;
    const FIELD_8: u32 = 8;
    let mut node = this.addr().wrapping_add(STEP);
    let mut found = 0u32;
    while ((found == 0) && (node != 0))
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let record = e.mem.u32(slot);
        if (record != 0) && (e.mem.u32(record) == reference.addr()) {
            found = record + FIELD_8;
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    Ptr::<()>::new(found)
}

// Typed from 009b2040
pub fn explosion_update_offset_2(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FIELD_88: u32 = 0x88;
    const SIZE: u32 = 4;
    const FIELD_8C: u32 = 0x8c;
    const FIELD_94: u32 = 0x94;
    const FIELD_98: u32 = 0x98;
    const FIELD_D4: u32 = 0xd4;
    const FIELD_E4: u32 = 0xe4;
    const FIELD_90: u32 = 0x90;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_D8: u32 = 0xd8;
    const FIELD_D9: u32 = 0xd9;
    const FIELD_E8: u32 = 0xe8;
    const SIZE_2: u32 = 0xc;
    const FIELD_F4: u32 = 0xf4;
    const FIELD_100: u32 = 0x100;
    const FIELD_C8: u32 = 0xc8;
    const FIELD_CC: u32 = 0xcc;
    const FIELD_E0: u32 = 0xe0;
    const FIELD_D0: u32 = 0xd0;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 4;
    const FIELD_DC: u32 = 0xdc;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    engine_core::typed_call!(
        super::FAMILY,
        0x0093_2880,
        super::mobile_object::save_game_ov2(e, crate::word_as(this), crate::word_as(buffer))
    );
    for (offset, size) in [
        (FIELD_88, SIZE),
        (FIELD_8C, SIZE),
        (FIELD_94, SIZE),
        (FIELD_98, SIZE),
        (FIELD_D4, 1),
        (FIELD_E4, SIZE),
        (FIELD_90, SIZE),
        (FIELD_9C, SIZE),
        (FIELD_D8, 1),
        (FIELD_D9, 1),
        (FIELD_E8, SIZE_2),
        (FIELD_F4, SIZE_2),
        (FIELD_100, SIZE),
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
    for offset in [FIELD_C8, FIELD_CC, FIELD_E0] {
        let form = e.mem.u32(this.addr() + offset);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(form), 0u32)
        );
    }
    let actor_cause = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_D0)
    );
    let actor_cause_id = if actor_cause == 0 {
        u32::MAX
    } else {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(actor_cause))
        )
    };
    e.with_stack(FRAME_BYTES, |e, saved_id| {
        e.mem.set_u32(saved_id.addr(), actor_cause_id);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(saved_id),
                crate::word_as(ARGUMENT),
                0u32
            )
        );
    });
    let has_actor_cause = u32::from((e.mem.u32(this.addr() + FIELD_DC)) != 0);
    e.with_stack(1, |e, saved_flag| {
        e.mem
            .set_u8(saved_flag.addr(), has_actor_cause.to_le_bytes()[0]);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(saved_flag),
                1u32,
                0u32
            )
        );
    });
    if has_actor_cause != 0 {
        let cause = e.mem.u32(this.addr() + FIELD_DC);
        let magic_item = e.mem.u32(cause + FIELD_18);
        let item_id = if magic_item == 0 {
            0u32
        } else {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_a1e0,
                crate::magic::effect_processing::magic_item_get_magic_item_form_id(
                    e,
                    crate::word_as(magic_item)
                )
            )
        };
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5db0,
            crate::save::refs::save_numeric_form_id(
                e,
                crate::word_as(buffer),
                crate::word_as(item_id),
                0u32
            )
        );
        let magic_target = e.mem.u32(cause + FIELD_1C);
        let target_id = if magic_target == 0 {
            0u32
        } else {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0082_54c0,
                crate::magic::magic_target::target_form_id(e, crate::word_as(magic_target))
            )
        };
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5db0,
            crate::save::refs::save_numeric_form_id(
                e,
                crate::word_as(buffer),
                crate::word_as(target_id),
                0u32
            )
        );
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(
                e,
                crate::word_as(buffer),
                crate::word_as(e.mem.u32(cause + FIELD_20)),
                0u32
            )
        );
    }
}

// Typed from 009b28a0
pub fn explosion_clear(e: &mut Engine, this: Ptr, reference: Ptr) {
    const FIELD_CC: u32 = 0xcc;
    const STEP: u32 = 0xa4;
    const FIELD_6: u32 = 6;
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x009a_cce0,
        super::fields::explosion_read_u32_at_c8(e, crate::word_as(this))
    ))
    .ptr::<()>()
        == reference
    {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_30d0,
            crate::magic::alchemy_item::set_consumption_sound(e, crate::word_as(this), 0u32)
        );
    }
    if (Ptr::<()>::new(e.mem.u32(this.addr() + FIELD_CC))) == reference {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_c7d0,
            crate::cell_refs::refr_members::set_fade_node_reference(e, crate::word_as(this), 0u32)
        );
    }
    let mut node = this.addr().wrapping_add(STEP);
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let next = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let target = e.mem.u32(slot);
        if (target != 0) && (e.mem.u32(target) == reference.addr()) {
            e.mem.set_u8(target + FIELD_6, 1);
            e.mem.set_u32(target, 0);
        }
        node = next;
    }
}

// Typed from 009c71f0
pub fn vats_get(e: &mut Engine, this: Ptr) -> u32 {
    let mut node = this.addr();
    while (node != 0) && (!super::components::component_list_is_empty(e, node)) {
        if crate::scripts::run::list_next(e, node) == 0 {
            return super::components::component_list_item(e, node);
        }
        node = crate::scripts::run::list_next(e, node);
    }
    0
}

// Typed from 009c8b90
pub fn vats_update_p_camera(e: &mut Engine, this: Ptr, reference: u32) {
    const P_CAMERA: u32 = 0x10;
    const SLOT: u32 = 0x1d0;
    const P_FIRST_PROJECTILE: u32 = 0x1c;
    let camera = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CAMERA).addr()));
    if !camera.is_null() {
        {
            {
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::sky::FAMILY,
                    0x0063_9b40,
                    crate::sky::precipitation::word_at_3c(e, crate::word_as(camera))
                ))
                .i32()
                    == 1
                {
                    let object = if reference == 0 {
                        0u32
                    } else {
                        e.vcall(reference, SLOT, &args![]).u32()
                    };
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0058_cbc0,
                        crate::forms::component_queries::update_pointer_set(
                            e,
                            crate::word_as(camera),
                            crate::word_as(object)
                        )
                    );
                }
            }
            {
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(camera))
                ))
                .i32()
                    == 1
                {
                    let object = if reference == 0 {
                        0u32
                    } else {
                        e.vcall(reference, SLOT, &args![]).u32()
                    };
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0058_ccf0,
                        crate::forms::component_queries::update_pointer_set_2(
                            e,
                            crate::word_as(camera),
                            crate::word_as(object)
                        )
                    );
                }
            }
        };
    }
    e.mem.set_u32(
        this.byte_add(P_FIRST_PROJECTILE).addr(),
        (Ptr::<()>::new(reference)).addr(),
    );
}

// Typed from 009c8ef0
pub fn vats_read_global_playing_back_flag(e: &mut Engine) -> f32 {
    const PLAYING_BACK_FLAG: u32 = 0x0126_77cc;
    const PICK_TIME_FLOAT_ON: u32 = 0x011a_fe78;
    const PICK_TIME_FLOAT_OFF: u32 = 0x011a_fe74;
    let source = if e.mem.u8(PLAYING_BACK_FLAG) != 0 {
        PICK_TIME_FLOAT_ON
    } else {
        PICK_TIME_FLOAT_OFF
    };
    f32::from_bits(engine_core::x87::x87_quiet_bits(e.mem.u32(source)))
}

// Typed from 009cadf0
pub fn combat_procedure_attack_grenade_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ZERO_POINT: u32 = 0x011f_426c;
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a680,
        super::lifecycle::combat_procedure_construct(e, crate::word_as(this))
    );
    component_grenade_fields(e, this, false, ZERO_POINT, 0);
    this
}

// Typed from 009caee0
pub fn combatprocedureattackgrenade_construct(
    e: &mut Engine,
    this: Ptr,
    point: Ptr,
    high_arc: u8,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a680,
        super::lifecycle::combat_procedure_construct(e, crate::word_as(this))
    );
    component_grenade_fields(e, this, true, point.addr(), high_arc);
    this
}

// Typed from 009cb6e0
pub fn combat_procedure_attack_grenade_calculate_targeted_point(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) -> Ptr {
    const STEP: u32 = 0x14;
    const ZERO_POINT: u32 = 0x011f_426c;
    const STEP_2: u32 = 4;
    const STEP_3: u32 = 0x30;
    const SETTING: u32 = 0x011c_fb78;
    const FRAME_BYTES: u32 = 0x24;
    const FIELD_18: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const STEP_4: u32 = 0x18;
    let me = this.addr();
    if (e.mem.u8(me.wrapping_add(STEP)) == 0)
        && (engine_core::typed_call!(
            super::FAMILY,
            0x0099_6e00,
            super::operations::combat_procedure_get_target(e, crate::word_as(this))
        ) == 0)
    {
        component_copy_point_2(e, out.addr(), ZERO_POINT);
        return out;
    }
    let controller = e.mem.u32(me.wrapping_add(STEP_2));
    let weapon = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_31c0,
        crate::interface::interface_cpp::fn_007031c0(e, crate::word_as(controller))
    );
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        super::operations::combat_procedure_get_attacker(e, crate::word_as(this))
    );
    let projectile = e.call(0x0052_5a90, &args![weapon, attacker]).u32();
    let factor = if e.mem.u8(me.wrapping_add(STEP_3)) != 0 {
        super::components::component_setting_float(e, SETTING)
    } else {
        crate::native::to_float(1.0f64).to_bits()
    };
    let speed = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_ef80,
        crate::pathing::search::request_radius(e, crate::word_as(projectile))
    );
    let speed = crate::native::to_float(
        (crate::native::Main24::narrow(speed)
            * crate::native::Main24::narrow(engine_core::x87::x87_m32(factor)))
        .wide(),
    )
    .to_bits();
    e.with_stack(FRAME_BYTES, |e, frame| {
let f = frame.addr();
let point = f + FIELD_18;
engine_core::typed_call!(engine_core::typed::leaf::FAMILY, 0x0068_15c0, engine_core::typed::leaf::same_word(e, point));
let high_arc = u32::from(e.mem.u8(me.wrapping_add(STEP_3)));
let result = if e.mem.u8(me.wrapping_add(STEP)) == 0 { let target = engine_core::typed_call!(super::FAMILY, 0x0099_6e00, super::operations::combat_procedure_get_target(e, crate::word_as(this))); let attacker = engine_core::typed_call!(super::FAMILY, 0x0099_6de0, super::operations::combat_procedure_get_attacker(e, crate::word_as(this))); engine_core::typed_call!(super::FAMILY, 0x009a_8bf0, super::combat_utilities::projection::get_projected_point_for_target(e, crate::word_as(f + FIELD_C), crate::word_as(attacker), crate::word_as(target), engine_core::Ptr::new(0), crate::word_as(projectile), crate::word_as(engine_core::x87::x87_quiet_bits(speed)), crate::word_as(high_arc)); words f + FIELD_C, attacker, target, 0u32, projectile, engine_core::x87::x87_quiet_bits(speed), high_arc).addr() } else { let attacker = engine_core::typed_call!(super::FAMILY, 0x0099_6de0, super::operations::combat_procedure_get_attacker(e, crate::word_as(this))); engine_core::typed_call!(super::FAMILY, 0x009a_8d80, super::combat_utilities::projection::get_projected_point_for_target_ov2(e, crate::word_as(f), crate::word_as(attacker), crate::word_as(me.wrapping_add(STEP_4)), engine_core::Ptr::new(0), crate::word_as(projectile), crate::word_as(engine_core::x87::x87_quiet_bits(speed)), crate::word_as(high_arc)); words f, attacker, me.wrapping_add(STEP_4), 0u32, projectile, engine_core::x87::x87_quiet_bits(speed), high_arc).addr() };
component_copy_point_2(e, point, result);
component_copy_point_2(e, out.addr(), point);
});
    out
}

// Typed from 009cdf80
pub fn combatprocedureattackmelee_invoke_word_at_10(e: &mut Engine, this: Ptr) {
    const LIMIT: u32 = 3;
    const FRAME_BYTES: u32 = 0x30;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0x1f4;
    const SETTING_COMBAT_MIN_ENGAGE_DISTANCE: u32 = 0x011c_eb98;
    const MASK: u16 = 2;
    let t = this.addr();
    if engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(t))
    ) != LIMIT
    {
        return;
    }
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
    let facing = e.inline_helper().call(0x009c_fd20, &args![this]).f32();
    let reach = e.inline_helper().call(0x009c_e560, &args![this]).f32();
    let mode = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0088_46e0,
        super::actor_frame::mover_flags(e, crate::word_as(attacker))
    ))
    .u16();
    if !engine_core::typed_call!(
        super::FAMILY,
        0x008b_3bd0,
        super::actor_update::is_pathing(e, crate::word_as(attacker))
    ) {
        engine_core::typed_call!(
            super::FAMILY,
            0x009c_d410,
            super::operations::combatprocedureattackmelee_invoke(e, crate::word_as(this))
        );
        return;
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
        let location = frame.addr();
        let goal = location + FIELD_C;
        let difference = location + FIELD_18;
        let reach2 = e.inline_helper().call(0x009c_e560, &args![this]).f32();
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
                crate::word_as(reach2)
            )
        );
        let minimum = component_setting_bits(e, SETTING_COMBAT_MIN_ENGAGE_DISTANCE);
        let twice = (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(minimum),
        ))) + crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(minimum),
        ))))
        .wide();
        if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            facing.to_bits(),
        ))) > twice
        {
            if engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(t))
            ) == 0
            {
                engine_core::typed_call!(
                    super::FAMILY,
                    0x009c_e190,
                    super::operations::combatprocedureattackmelee_invoke_set_move_mode(
                        e,
                        crate::word_as(this)
                    )
                );
            }
            return;
        }
        if e.inline_helper()
            .call(0x009c_f030, &args![this, facing, reach, 0u32])
            .bool()
            && ({
                let controller = component_controller_of(e, this);
                (engine_core::typed_call!(
                    super::FAMILY,
                    0x0097_f2d0,
                    super::lifecycle::query_field_9c(e, crate::word_as(controller))
                ) != 0)
            })
        {
            engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, goal)
            );
            let done = (engine_core::typed_call!(
                super::FAMILY,
                0x008b_3bf0,
                super::actor_pathing::is_waiting_on_path(e, crate::word_as(attacker))
            ) != 0)
                || component_goal_within_reach(e, this, attacker, target, reach, goal, difference);
            if !done {
                engine_core::typed_call!(super::FAMILY,0x009c_e5b0,super::melee::path_to_melee_point(e,this,location); inline);
            }
            return;
        }
        if e.inline_helper()
            .call(0x009c_efd0, &args![this, facing, reach, 0u32])
            .bool()
        {
            let go_on = ((mode & MASK) != 0)
                && ({
                    let minimum = component_setting_bits(e, SETTING_COMBAT_MIN_ENGAGE_DISTANCE);
                    f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(minimum)))
                        > f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
                            facing.to_bits(),
                        )))
                });
            if go_on {
                e.inline_helper().call(0x009c_f570, &args![this]);
            } else {
                engine_core::typed_call!(
                    super::FAMILY,
                    0x009c_d410,
                    super::operations::combatprocedureattackmelee_invoke(e, crate::word_as(this))
                );
            }
        }
    });
}

// Typed from 009cfc90
pub fn check_movement_restrictions_distance(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 0xc;
    const SLOT: u32 = 0x1f4;
    const MOVEMENT_RESTRICTIONS: u32 = 0x64;
    const SETTING_AI_UPDATE_MOVEMENT_RESTRICTIONS_DISTANCE: u32 = 0x011c_f968;
    if (engine_core::typed_call!(crate::forms::FAMILY, 0x0052_5420, crate::forms::fields::tesobjectweap_read_global_u8(e); words this)
        != 0)
    {
        return;
    }
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        super::operations::combat_procedure_get_attacker(e, crate::word_as(this))
    );
    let squared = e.with_stack(FRAME_BYTES, |e, difference| {
let position = e.vcall(attacker, SLOT, &args![]).u32();
let location = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0046_0140, crate::dispatch::refs::at_10(e, crate::word_as(Ptr::<()>::new(this.addr() + MOVEMENT_RESTRICTIONS)))).addr();
engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(location), crate::word_as(difference), crate::word_as(position)));
engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(difference)); registers difference).f64()
});
    let first = component_setting_bits(e, SETTING_AI_UPDATE_MOVEMENT_RESTRICTIONS_DISTANCE);
    let second = component_setting_bits(e, SETTING_AI_UPDATE_MOVEMENT_RESTRICTIONS_DISTANCE);
    let limit = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(first),
    ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(second)))
    .wide();
    if limit <= squared {
        engine_core::typed_call!(
            super::FAMILY,
            0x009c_fc00,
            super::operations::combatprocedureattackmelee_invoke_get_attacker(
                e,
                crate::word_as(this)
            )
        );
    }
}

// Typed from 009d1c90
pub fn calculate_targeted_point(e: &mut Engine, this: Ptr, out: Ptr, argument: u32) -> Ptr {
    const DEFAULT_POINT: u32 = 0x011f_426c;
    const FRAME_BYTES: u32 = 0xc;
    let t = this.addr();
    let target = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6e00,
        super::operations::combat_procedure_get_target(e, crate::word_as(t))
    );
    if target == 0 {
        component_copy_point_3(e, DEFAULT_POINT, out.addr());
        return out;
    }
    let controller = component_controller_of(e, this);
    let weapon = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_31c0,
        crate::interface::interface_cpp::fn_007031c0(e, crate::word_as(controller))
    );
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        super::operations::combat_procedure_get_attacker(e, crate::word_as(t))
    );
    let projectile = e.call(0x0052_5a90, &args![weapon, attacker]).u32();
    let attacker = engine_core::typed_call!(
        super::FAMILY,
        0x0099_6de0,
        super::operations::combat_procedure_get_attacker(e, crate::word_as(t))
    );
    e.with_stack(FRAME_BYTES, |e, point| {
engine_core::typed_call!(super::FAMILY, 0x009a_8bf0, super::combat_utilities::projection::get_projected_point_for_target(e, crate::word_as(point), crate::word_as(attacker), crate::word_as(target), crate::word_as(argument), crate::word_as(projectile), crate::word_as(0.0f32.to_bits()), false); words point, attacker, target, argument, projectile, 0.0f32.to_bits(), 0u32);
component_copy_point_3(e, point.addr(), out.addr());
});
    out
}

// Typed from 009d1d30
pub fn get_targeted_point(e: &mut Engine, this: Ptr, out: u32, argument: u32) -> bool {
    const E_STATE: u32 = 0x10;
    const LIMIT: i32 = 2;
    const FRAME_BYTES: u32 = 0xc;
    const TARGETED_POINT: u32 = 0x14;
    const LIMIT_2: i32 = 3;
    let t = this.addr();
    let state = i32::from_ne_bytes(e.mem.u32(this.byte_add(E_STATE).addr()).to_ne_bytes());
    if state <= 0 {
        return false;
    }
    if state <= LIMIT {
        e.with_stack(FRAME_BYTES, |e, point| {
let computed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(super::FAMILY, 0x009d_1c90, calculate_targeted_point(e, crate::word_as(this), crate::word_as(point), crate::word_as(argument)); inline)).ptr::<()>();
component_copy_point_3(e, computed.addr(), t + TARGETED_POINT);
});
        component_copy_point_3(e, t + TARGETED_POINT, out);
        return true;
    }
    if state == LIMIT_2 {
        component_copy_point_3(e, t + TARGETED_POINT, out);
        return true;
    }
    false
}

// Typed from 009d3470
pub fn display_debug_text(e: &mut Engine, this: Ptr, text: u32, first: u32, second: u32) {
    const E_STATE: u32 = 0x10;
    const TEXT_INITIALIZING: u32 = 0x0109_0b68;
    const TEXT_WAITING_BEHIND_COVER: u32 = 0x0109_14b0;
    const TEXT_WAIT_TIMER: u32 = 0x0109_1498;
    const WAIT_BEHIND_COVER_TIMER: u32 = 0x3c;
    const CASE: u32 = 2;
    const TEXT_MOVING_OUT: u32 = 0x0109_148c;
    const CASE_2: u32 = 3;
    const TEXT_WAITING_OUT_OF_COVER: u32 = 0x0109_1474;
    const TEXT_WAITING_TIMER: u32 = 0x0109_1458;
    const WAITING_OUT_OF_COVER_TIMER: u32 = 0x44;
    const TARGET_BLOCKED_TIMER: u32 = 0x64;
    const TEXT_TARGET_BLOCKED_TIMER: u32 = 0x0109_1434;
    const CASE_3: u32 = 4;
    const TEXT_FIRING_OUT_OF_COVER: u32 = 0x0109_1420;
    const TEXT_FIRING_TIMER: u32 = 0x0109_1084;
    const FIRING_OUT_OF_COVER_TIMER: u32 = 0x4c;
    const CASE_4: u32 = 5;
    const TEXT_MOVING_IN: u32 = 0x0109_1414;
    const CASE_5: u32 = 6;
    const TEXT_MOVING_IN_AND_ROTATE: u32 = 0x0109_13fc;
    const CASE_6: u32 = 7;
    const TEXT_HOLDING_GROUND: u32 = 0x0109_13ec;
    const TEXT_HOLDING_GROUND_TIMER: u32 = 0x0109_13c8;
    const HOLDING_GROUND_TIMER: u32 = 0x5c;
    const REEVALUATE_COVER_TIMER: u32 = 0x54;
    const TEXT_REEVALUATE_TIMER: u32 = 0x0109_13a4;
    const TEXT_COVER_LOCATION: u32 = 0x0109_1380;
    const COVER_POSITION: u32 = 0x18;
    const TEXT_FIRE_LOCATION: u32 = 0x0109_135c;
    const FIRE_POSITION: u32 = 0x24;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x14;
    let t = this.addr();
    match e.mem.u32(this.byte_add(E_STATE).addr()) {
        0 => component_print(text, first, second, e, TEXT_INITIALIZING),
        1 => {
            component_print(text, first, second, e, TEXT_WAITING_BEHIND_COVER);
            component_print_timer(
                t,
                text,
                first,
                second,
                e,
                TEXT_WAIT_TIMER,
                WAIT_BEHIND_COVER_TIMER,
            );
        }
        CASE => component_print(text, first, second, e, TEXT_MOVING_OUT),
        CASE_2 => {
            component_print(text, first, second, e, TEXT_WAITING_OUT_OF_COVER);
            component_print_timer(
                t,
                text,
                first,
                second,
                e,
                TEXT_WAITING_TIMER,
                WAITING_OUT_OF_COVER_TIMER,
            );
            if engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_fa50,
                crate::ai::process_actions::combatcontroller_get_step(
                    e,
                    crate::word_as(t + TARGET_BLOCKED_TIMER)
                )
            ) {
                component_print_timer(
                    t,
                    text,
                    first,
                    second,
                    e,
                    TEXT_TARGET_BLOCKED_TIMER,
                    TARGET_BLOCKED_TIMER,
                );
            }
        }
        CASE_3 => {
            component_print(text, first, second, e, TEXT_FIRING_OUT_OF_COVER);
            component_print_timer(
                t,
                text,
                first,
                second,
                e,
                TEXT_FIRING_TIMER,
                FIRING_OUT_OF_COVER_TIMER,
            );
        }
        CASE_4 => component_print(text, first, second, e, TEXT_MOVING_IN),
        CASE_5 => component_print(text, first, second, e, TEXT_MOVING_IN_AND_ROTATE),
        CASE_6 => {
            component_print(text, first, second, e, TEXT_HOLDING_GROUND);
            component_print_timer(
                t,
                text,
                first,
                second,
                e,
                TEXT_HOLDING_GROUND_TIMER,
                HOLDING_GROUND_TIMER,
            );
        }
        _ => {}
    };
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_fa50,
        crate::ai::process_actions::combatcontroller_get_step(
            e,
            crate::word_as(t + REEVALUATE_COVER_TIMER)
        )
    ) {
        component_print_timer(
            t,
            text,
            first,
            second,
            e,
            TEXT_REEVALUATE_TIMER,
            REEVALUATE_COVER_TIMER,
        );
    }
    for (format, point) in [
        (TEXT_COVER_LOCATION, COVER_POSITION),
        (TEXT_FIRE_LOCATION, FIRE_POSITION),
    ] {
        let z = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            e.mem.u32((t + point) + FIELD_8),
        )));
        let y = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            e.mem.u32((t + point) + FIELD_4),
        )));
        let x = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            e.mem.u32(t + point),
        )));
        e.vcall(text, SLOT, &args![first, second, format, x, y, z]);
    }
}

// Typed from 009d3a00
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0109_1514;
    const E_STATE: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const HOLDING_TIMER: u32 = 0x20;
    const DODGE_LOS_TIMER: u32 = 0x28;
    const B_LEFT_RIGHT_DODGE_HAD_LOS: u32 = 0x30;
    const B_LEFT_RIGHT_DODGE_CHECK_LOS: u32 = 0x31;
    const B_LEFT_RIGHT_DODGE_LOST_LOS: u32 = 0x32;
    const C_CHECKED_OPTIMAL_PATH: u32 = 0x33;
    const DEFAULT_POINT: u32 = 0x011f_426c;
    const DODGE_START_LOCATION: u32 = 0x34;
    const ARGUMENT: u32 = 3;
    const DESTINATION: u32 = 0x40;
    const TARGET_OPTIMAL_WORLD_LOCATION: u32 = 0x50;
    const LARGEST_FLOAT: u32 = 0x0109_14d0;
    const PATHING_FAILED_TIMESTAMP: u32 = 0x60;
    let t = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x009c_a680,
        super::lifecycle::combat_procedure_construct(e, crate::word_as(t))
    );
    e.mem.set_u32(t, VTABLE);
    e.mem.set_u32(this.byte_add(E_STATE).addr(), 0);
    for offset in [FIELD_14, FIELD_18, FIELD_1C] {
        e.mem.set_u32(t + offset, 0.0f32.to_bits());
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_6f60,
        super::lifecycle::construct_2(e, crate::word_as(t + HOLDING_TIMER))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_6f60,
        super::lifecycle::construct_2(e, crate::word_as(t + DODGE_LOS_TIMER))
    );
    e.mem.set_u8(
        this.byte_add(B_LEFT_RIGHT_DODGE_HAD_LOS).addr(),
        u8::from(false),
    );
    e.mem.set_u8(
        this.byte_add(B_LEFT_RIGHT_DODGE_CHECK_LOS).addr(),
        u8::from(false),
    );
    e.mem.set_u8(
        this.byte_add(B_LEFT_RIGHT_DODGE_LOST_LOS).addr(),
        u8::from(false),
    );
    e.mem
        .set_i8(this.byte_add(C_CHECKED_OPTIMAL_PATH).addr(), 1);
    component_copy_words_2(e, DEFAULT_POINT, t + DODGE_START_LOCATION, ARGUMENT);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0097_ede0,
        crate::forms::actor_forms::bgsworldlocation_initialize_count(
            e,
            crate::word_as(t + DESTINATION)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0097_ede0,
        crate::forms::actor_forms::bgsworldlocation_initialize_count(
            e,
            crate::word_as(t + TARGET_OPTIMAL_WORLD_LOCATION)
        )
    );
    let never = crate::native::to_float(-f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(LARGEST_FLOAT)),
    )))
    .to_bits();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5de0,
        crate::cell_refs::methods::extradataobjects_construct(
            e,
            crate::word_as(t + PATHING_FAILED_TIMESTAMP),
            crate::word_as(never)
        )
    );
    this
}

// Typed from 009d4f50
pub fn combatprocedureengagetarget_test_controller_byte_d4(e: &mut Engine, this: Ptr) -> bool {
    const FRAME_BYTES: u32 = 0x24;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x1f4;
    const ARGUMENT: u32 = 3;
    const NEAR_DISTANCE_SQUARED_DOUBLE: u32 = 0x0108_e058;
    let controller = component_controller_of(e, this);
    if !(engine_core::typed_call!(
        super::FAMILY,
        0x0099_8a30,
        super::fields::combatstate_read_u8_at_d4(e, crate::word_as(controller))
    ) != 0)
    {
        return false;
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
let target_position = frame.addr();
let actor_position = target_position + FIELD_C;
let difference = actor_position + FIELD_C;
let controller = component_controller_of(e, this);
let target = engine_core::typed_call!(crate::magic::FAMILY, 0x0040_30b0, crate::magic::alchemy_item::addiction_item(e, crate::word_as(controller)));
let position = e.vcall(target, SLOT, &args![]).u32();
component_copy_words_2(e, position, target_position, ARGUMENT);
let controller = component_controller_of(e, this);
let actor = engine_core::typed_call!(super::FAMILY, 0x0097_ae90, super::fields::combatactions_read_u32_at_bc(e, crate::word_as(controller)));
let position = e.vcall(actor, SLOT, &args![]).u32();
component_copy_words_2(e, position, actor_position, ARGUMENT);
engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(target_position), crate::word_as(difference), crate::word_as(actor_position)));
let squared = engine_core::typed_call!(crate::pathing::FAMILY, 0x004a_7290, crate::pathing::point::length_squared(e, crate::word_as(difference)); registers difference).f64();
!(squared < e.mem.f64(NEAR_DISTANCE_SQUARED_DOUBLE))
})
}

// Typed from 009e26d0
#[allow(clippy::too_many_arguments)]
pub fn door_in_path_filter_can_cross_edge(
    e: &mut Engine,
    this: Ptr,
    navmesh_a: u32,
    triangle_a: u16,
    _unused_3: u32,
    navmesh_b: u32,
    triangle_b: u16,
    _unused_6: u32,
) -> bool {
    const FIELD_A: u32 = 0xa;
    const FIELD_9: u32 = 9;
    const FIELD_8: u32 = 8;
    let a = component_edge_end_is_door(e, this, navmesh_a, triangle_a);
    let b = component_edge_end_is_door(e, this, navmesh_b, triangle_b);
    let f = this.addr();
    if !a {
        e.mem.set_u8(f + FIELD_A, 0);
    }
    if !b {
        e.mem.set_u8(f + FIELD_A, 0);
    }
    if a && (!b) {
        e.mem.set_u8(f + FIELD_9, 1);
    }
    if (!a) && b {
        e.mem.set_u8(f + FIELD_8, 1);
    }
    true
}

// Typed from 009e54a0
pub fn detailedactorpathhandler_initialize_globals(e: &mut Engine) -> bool {
    const FRAME_OBJECT: u32 = 0x011f_6394;
    const CANDIDATES_TIMESTAMP: u32 = 0x011f_2aa4;
    const ACTOR_LIST_OWNER: u32 = 0x011e_0e80;
    const CANDIDATES: u32 = 0x011f_2bf8;
    const CANDIDATES_MAX_SIZE: u32 = 0x011f_2a9c;
    const CANDIDATES_SIZE: u32 = 0x011f_2aa0;
    const SLOT: u32 = 0x1d0;
    const SETTING_AVOID_CONTROLLER_LIMIT: u32 = 0x011f_2bd0;
    const FRAME_BYTES: u32 = 4;
    let stamp = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(FRAME_OBJECT))
    );
    if e.mem.u32(CANDIDATES_TIMESTAMP) == stamp {
        return false;
    }
    let mut node = engine_core::typed_call!(
        super::FAMILY,
        0x0096_e290,
        super::process_lists::alive_actor_list(e, crate::word_as(ACTOR_LIST_OWNER))
    );
    e.mem.set_u32(CANDIDATES_TIMESTAMP, stamp);
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_03d0,
        crate::scripts::reputation_commands::clear_pointer_array(e, crate::word_as(CANDIDATES))
    );
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(node))
    ))
    .u32();
    e.mem.set_u32(CANDIDATES_MAX_SIZE, count);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_ad30,
        crate::ai::run_0096ad00::fn_0096ad30(e, crate::word_as(CANDIDATES), crate::word_as(count))
    );
    e.mem.set_u32(CANDIDATES_SIZE, 0u32);
    while node != 0 {
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let actor = e.mem.u32(item);
        if actor != 0 {
            let process = e.vcall(actor, SLOT, &args![]).u32();
            if (process != 0)
                && engine_core::typed_call!(
                    crate::interface::FAMILY,
                    0x007f_f8e0,
                    crate::interface::rendered::has_flag_4000(e, crate::word_as(process))
                )
            {
                let skip = ((engine_core::typed_call!(
                    super::FAMILY,
                    0x0093_06d0,
                    super::mobile_object::char_controller(e, crate::word_as(actor))
                ) != 0)
                    && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0055_2470,
                        crate::cell_refs::cell_state::has_cell_world_flag(
                            e,
                            crate::word_as(process)
                        )
                    ))
                    .bool())
                    && ({
                        let controller = engine_core::typed_call!(
                            super::FAMILY,
                            0x0093_06d0,
                            super::mobile_object::char_controller(e, crate::word_as(actor))
                        );
                        let value = engine_core::typed_call!(super::FAMILY, 0x008a_3b50, super::actor_p3::fn_008a3b50(e, crate::word_as(controller)); registers controller).f64();
                        let limit = component_setting_float_2(e, SETTING_AVOID_CONTROLLER_LIMIT);
                        (f64::from(limit)) < value
                    });
                if !skip {
                    let size = e.mem.u32(CANDIDATES_SIZE);
                    e.mem.set_u32(CANDIDATES_SIZE, size.wrapping_add(1));
                    e.with_stack(FRAME_BYTES, |e, slot| {
                        e.mem.set_u32(slot.addr(), actor);
                        engine_core::typed_call!(
                            super::FAMILY,
                            0x0096_a610,
                            super::playercharacter_p4::fn_0096a610(
                                e,
                                crate::word_as(CANDIDATES),
                                crate::word_as(slot)
                            )
                        );
                    });
                }
            }
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    true
}

// Typed from 009f31c0
pub fn patrol_actor_package_data_resume_repeatable_patrol(
    e: &mut Engine,
    this: Ptr,
    position: u32,
) {
    const P_ACTOR: u32 = 0x10;
    const B_PATROL_DIRECTION: u32 = 0xc;
    const SLOT: u32 = 0x1f4;
    const GLOBAL: u32 = 0x0101_6970;
    const FRAME_BYTES: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const I_CURRENT_REFERENCE: u32 = 0x34;
    const FIELD_1: i32 = 1;
    if e.mem.u32(this.byte_add(P_ACTOR).addr()) == 0 {
        return;
    }
    let steps = i32::from_ne_bytes(super::components::component_array_size(e, this).to_ne_bytes());
    e.inline_helper().call(0x009f_30d0, &args![this, 0u32]);
    e.mem.set_u8(this.byte_add(B_PATROL_DIRECTION).addr(), 1);
    let mut current = engine_core::typed_call!(
        super::FAMILY,
        0x009f_3390,
        super::components::patrol_actor_package_data_get_current_reference(e, crate::word_as(this))
    );
    if current == 0 {
        return;
    }
    let mut current_position = e.vcall(current, SLOT, &args![]).u32();
    let mut best = engine_core::x87::x87_quiet_bits(e.mem.u32(GLOBAL));
    let mut best_index = 0u32;
    let mut best_direction = 1u8;
    let mut found = false;
    e.with_stack(FRAME_BYTES, |e, vectors| {
let difference = vectors.addr();
let unused = difference + FIELD_C;
let mut step = 0i32;
while step < steps {
let index = e.mem.u32(this.byte_add(I_CURRENT_REFERENCE).addr());
let direction = e.mem.u8(this.byte_add(B_PATROL_DIRECTION).addr());
let previous_position = current_position;
e.inline_helper().call(0x009f_2ea0, &args![this, 0u32]);
let reached = engine_core::typed_call!(super::FAMILY, 0x009f_3390, super::components::patrol_actor_package_data_get_current_reference(e, crate::word_as(this)));
let extra = super::components::component_extra_data(e, reached);
let usable = (extra == 0) || ({ let actor = e.mem.u32(this.byte_add(P_ACTOR).addr()); engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_f3d0, crate::extra_data::more_setters::patrol_ref_can_be_used_by(e, crate::word_as(extra), crate::word_as(actor))) });
if usable {
current = engine_core::typed_call!(super::FAMILY, 0x009f_3390, super::components::patrol_actor_package_data_get_current_reference(e, crate::word_as(this)));
if current == 0 {
break;
}
current_position = e.vcall(current, SLOT, &args![]).u32();
engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(previous_position), crate::word_as(difference), crate::word_as(position)));
engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(current_position), crate::word_as(unused), crate::word_as(previous_position)));
let length = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x0059_5c80, crate::pathing::point::length_xy_squared(e, crate::word_as(difference)); registers difference).f64()).to_bits();
if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(best))) > f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(length))) {
best = length;
best_index = index;
best_direction = direction;
found = true;
}
}
step += FIELD_1;
};
});
    if found {
        e.inline_helper()
            .call(0x009f_30d0, &args![this, best_index]);
        e.mem
            .set_u8(this.byte_add(B_PATROL_DIRECTION).addr(), best_direction);
    }
    e.mem.set_u8(this.byte_add(B_PATROL_DIRECTION).addr(), 1);
}

// Typed from 009f4300
pub fn sandboxpackage_test_actor_get_anim_action(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    stop: bool,
) -> bool {
    const PROCEDURE: u32 = 8;
    const LIMIT: u32 = 4;
    const FIRST: i32 = 0xc;
    const LIMIT_2: i32 = 0xd;
    const SLOT: u32 = 0x1e4;
    const LIMIT_3: u32 = 3;
    const SLOT_2: u32 = 0x394;
    let procedure = e.mem.u32(this.addr() + PROCEDURE);
    if (procedure != 0) && (procedure != LIMIT) {
        return true;
    }
    let action = engine_core::typed_call!(
        super::FAMILY,
        0x008a_7570,
        super::actor_steps::anim_action(e, crate::word_as(actor))
    );
    if (FIRST..=LIMIT_2).contains(&action) {
        return false;
    }
    let animation = e.vcall(actor.addr(), SLOT, &args![]).u32();
    if animation == 0 {
        return true;
    }
    if !engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_85f0,
        crate::animation::special::special_idle_done_playing(e, crate::word_as(animation))
    ) {
        return false;
    }
    if !stop {
        return true;
    }
    let idle = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0049_8cf0,
        crate::animation::special::idle_sequence_of(e, crate::word_as(animation))
    )
    .addr();
    if idle == 0 {
        return true;
    }
    if engine_core::typed_call!(
        super::FAMILY,
        0x0080_41a0,
        super::actor_frame::generic_location(e, crate::word_as(idle))
    ) == LIMIT_3
    {
        return true;
    }
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, actor)
    );
    e.vcall(object, SLOT_2, &args![actor]);
    true
}

// Typed from 009f7050
pub fn spectator_threat_info_initialize_source_position(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) -> Ptr {
    const SOURCE_POSITION: u32 = 0x14;
    component_copy_point_4(e, out.addr(), this.addr() + SOURCE_POSITION)
}

// Typed from 009f7080
pub fn spectator_threat_info_initialize_target_position(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) -> Ptr {
    const TARGET_POSITION: u32 = 0x20;
    component_copy_point_4(e, out.addr(), this.addr() + TARGET_POSITION)
}

// Typed from 009f7230
pub fn spectator_threat_info_update_set_targeted(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const THREAT_SOURCE: u32 = 0;
    const THREAT_TARGET: u32 = 4;
    let base = this.addr();
    let id = e.mem.u32(base + THREAT_SOURCE);
    let source = component_resolve_actor(e, id);
    e.mem.set_u32(base + THREAT_SOURCE, source);
    let id = e.mem.u32(base + THREAT_TARGET);
    let target = component_resolve_actor(e, id);
    e.mem.set_u32(base + THREAT_TARGET, target);
    if e.mem.u32(base + THREAT_SOURCE) != 0 {
        let source = e.mem.u32(base + THREAT_SOURCE);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(source), 1u8); words source, 1u32);
    }
    if e.mem.u32(base + THREAT_TARGET) != 0 {
        let target = e.mem.u32(base + THREAT_TARGET);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(target), 1u8); words target, 1u32);
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006e_c0d0, bst_common_message_queue_actor_pathing_message_try_push(Ptr, Ptr) -> bool),
        entry!(0x006e_c390, bst_common_message_queue_actor_pathing_message_try_pop(Ptr, Ptr) -> bool),
        entry!(
            0x008c_6f40,
            actor_value_cache_set_cached_actor_value_out_of_date(Ptr, i32)
        ),
        entry!(0x008c_6ff0, ai_linear_task_thread_on_startup(Ptr)),
        entry!(0x008c_7110, ai_linear_task_thread_on_shutdown(Ptr)),
        entry!(0x008c_7190, ai_linear_task_thread_run_linear_tasks(Ptr)),
        entry!(
            0x008c_7290,
            ai_linear_task_thread_manager_create_threads(Ptr)
        ),
        entry!(0x008c_9ae0, ai_task_thread_manager_add_thread(Ptr, u32)),
        entry!(0x008c_9cf0, ai_task_queue_dequeue(Ptr) -> u32),
        entry!(0x008c_a8d0, message_pool_push_free_node(Ptr, Ptr)),
        entry!(0x008c_a940, message_pool_pop_free_node(Ptr, Ptr) -> bool),
        entry!(
            0x008d_1670,
            bs_player_distance_check_controller_update(Ptr, f32)
        ),
        entry!(0x008d_47f0, creature_query_get_base_object(Ptr) -> f32),
        entry!(0x008d_5e30, followerbarks_get_m_e_bark_type(Ptr) -> bool),
        entry!(0x008d_9fa0, high_process_high_copy(Ptr, Ptr)),
        entry!(0x008e_3f00, high_process_guard_call_for_help(Ptr, Ptr, u32)),
        entry!(0x008f_7350, high_process_finish_dying(Ptr, Ptr)),
        entry!(0x008f_f0b0, high_process_find_special_idleto_play(Ptr, u32, u32, u32) -> u8),
        entry!(
            0x0090_0420,
            high_process_temp_mod_actor_value(Ptr, u32, u32, u32)
        ),
        entry!(
            0x0090_04f0,
            high_process_temp_mod_actor_value_ov2(Ptr, u32, u32, f32)
        ),
        entry!(
            0x0090_05d0,
            high_process_damage_mod_actor_value(Ptr, u32, u32, u32)
        ),
        entry!(
            0x0090_06a0,
            high_process_damage_mod_actor_value_ov2(Ptr, u32, u32, f32)
        ),
        entry!(0x0090_0c20, high_process_get_leveled_spells(Ptr, u32, u8) -> Ptr),
        entry!(0x0090_5330, remove_list_item_by_pointer(Ptr, Ptr)),
        entry!(0x0090_54a0, bst_common_message_queue_actor_pathing_message_push(Ptr, Ptr) -> bool),
        entry!(0x0090_5510, bst_common_message_queue_actor_pathing_message_pop(Ptr, Ptr) -> bool),
        entry!(0x0090_7ab0, low_process_should_update_combat_controller_or_end_combat(Ptr, u32, u32) -> bool),
        entry!(0x0091_aca0, middle_high_process_set_target_for_package(Ptr, u32) -> bool),
        entry!(0x0091_d790, middle_high_process_process_eat_one_hour(Ptr, u32) -> bool),
        entry!(0x0092_0b80, middle_high_process_clear_knock_state(Ptr, u32)),
        entry!(
            0x0092_8510,
            middle_high_process_load_sit_sleep_idle(Ptr, u32, u32)
        ),
        entry!(
            0x0092_9570,
            middle_high_process_set_aim_sequence(Ptr, u32, u32)
        ),
        entry!(0x0092_a980, middlehighprocess_get_first(u32) -> bool),
        entry!(
            0x0092_b970,
            middle_high_process_store_dismembered_limb_node(Ptr, u32, u32)
        ),
        entry!(0x0092_c400, middle_high_process_set_last_hit_data(Ptr, u32)),
        entry!(
            0x0092_c540,
            middle_high_process_set_last_attack_hit_data(Ptr, u32)
        ),
        entry!(0x0093_7810, modifierlist_get(f32, f32, u32) -> f64),
        entry!(0x0093_7f40, modifierlist_update_free(Ptr)),
        entry!(0x0093_8060, modifierlist_clear(Ptr, i32)),
        entry!(
            0x0094_df80,
            playercharacter_update_setting_float_pointer(Ptr)
        ),
        entry!(0x0095_c730, playercharacter_update_frame_bytes(Ptr, u32)),
        entry!(
            0x0095_ee80,
            player_character_preload_1st_person_anims_file_list(Ptr)
        ),
        entry!(
            0x0095_f210,
            playercharacter_invoke_scope_guard_new(Ptr, u32, u32)
        ),
        entry!(0x0096_a820, procedure_get_procedure_count(i32) -> i32),
        entry!(0x0097_9330, beam_projectile_update_projectile(Ptr, f32)),
        entry!(0x0097_abd0, combataction_test_compare_text(u32, f32) -> bool),
        entry!(0x0097_ae00, combat_action_attack_ranged_get_cost(Ptr, u32, u32) -> f32),
        entry!(
            0x0097_af70,
            combatactions_invoke_set_action_procedure(Ptr, u32, u32)
        ),
        entry!(
            0x0097_b170,
            combatactions_invoke_set_action_procedure_2(Ptr, u32, u32)
        ),
        entry!(
            0x0097_b410,
            combatactions_invoke_set_action_procedure_3(Ptr, u32, u32)
        ),
        entry!(
            0x0097_b6d0,
            combat_action_attack_grenade_execute(Ptr, u32, u32)
        ),
        entry!(0x0097_b980, combat_action_attack_grenade_flush_target_get_cost(Ptr, u32, u32) -> f32),
        entry!(
            0x0097_bab0,
            combat_action_attack_grenade_from_cover_execute(Ptr, u32, u32)
        ),
        entry!(
            0x0097_c090,
            combat_action_move_and_switch_to_melee_execute(Ptr, u32, u32)
        ),
        entry!(
            0x0097_c280,
            combatactions_invoke_set_action_procedure_4(Ptr, u32, u32)
        ),
        entry!(0x0097_c310, combat_action_move_and_attack_ranged_get_cost(Ptr, u32, u32) -> f32),
        entry!(0x0097_c4d0, combat_action_move_and_attack_ranged_explosive_get_cost(Ptr, u32, u32) -> f32),
        entry!(
            0x0097_c620,
            combat_action_move_and_attack_grenade_execute(Ptr, u32, u32)
        ),
        entry!(0x0097_c6b0, combat_action_move_and_attack_grenade_get_cost(Ptr, u32, u32) -> f32),
        entry!(
            0x0097_c790,
            combatactions_invoke_add_background_procedure(Ptr, u32, u32)
        ),
        entry!(0x0097_c8e0, combat_action_switch_weapon_get_cost(Ptr, u32, u32) -> f32),
        entry!(0x0097_caf0, combat_action_search_execute(Ptr, u32, u32)),
        entry!(
            0x0097_d060,
            combat_action_use_combat_item_execute(Ptr, u32, u32)
        ),
        entry!(0x0097_d770, combat_state_destruct(Ptr)),
        entry!(0x0097_fa90, combatcontroller_query_elapsed_limit(Ptr) -> f32),
        entry!(
            0x0097_ff60,
            combat_controller_determine_power_attack_deltas(Ptr)
        ),
        entry!(0x0098_2750, query_double_1_5(Ptr, f32) -> u8),
        entry!(
            0x0098_3280,
            combatcovermap_update_lock_for_write(Ptr, u32, u32)
        ),
        entry!(0x0098_3420, combatcovermap_test_lock_for_write(Ptr, u32, u32) -> bool),
        entry!(0x0098_9700, combat_group_find_target_near_location(Ptr, Ptr, f32, bool) -> Ptr),
        entry!(0x0098_97f0, combatgroup_query_member_count(Ptr, Ptr, f32, Ptr) -> Ptr),
        entry!(0x0098_98b0, combatgroup_query_member_count_2(Ptr, Ptr, Ptr, f32) -> Ptr),
        entry!(
            0x0098_b070,
            combatgroup_update_form_type_byte(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x0098_bbc0, combatgroup_construct(Ptr)),
        entry!(0x0098_c870, combat_group_update_combat_strength(Ptr)),
        entry!(0x0098_ddd0, combatgroup_initialize(Ptr, Ptr)),
        entry!(0x0099_1310, destruct(Ptr, u8)),
        entry!(0x0099_1500, invoke_scope_guard_construct(Ptr, u8)),
        entry!(0x0099_1d60, query_offset(Ptr, u32) -> Ptr),
        entry!(0x0099_1dc0, invoke_member_at(Ptr)),
        entry!(0x0099_1e80, combat_manager_create_combat_group(Ptr) -> u32),
        entry!(0x0099_1f80, combat_manager_split_player_combat_group(Ptr, Ptr) -> u32),
        entry!(0x0099_2920, combatmanager_invoke_object_test(Ptr, Ptr)),
        entry!(0x0099_3440, combat_manager_load_game(Ptr, Ptr)),
        entry!(0x0099_3790, combatmanager_invoke_group_count(Ptr, u32)),
        entry!(0x0099_38d0, combatmanager_update_array_set_at_grow(Ptr, Ptr) -> u32),
        entry!(
            0x0099_3a80,
            ni_t_map_base_actor_int64_get_next(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x0099_3f70, invoke_operator_delete(Ptr)),
        entry!(0x0099_4270, combat_plan_get_index_for_step(Ptr, u32) -> u32),
        entry!(0x0099_42d0, invoke_offset(Ptr, u32)),
        entry!(0x0099_4860, combatplan_test_step_action(Ptr, u32) -> bool),
        entry!(0x0099_48f0, update_save_data(Ptr, u32)),
        entry!(0x0099_49a0, update_load_data(Ptr, u32)),
        entry!(0x0099_5910, combatplanner_invoke_free(Ptr)),
        entry!(0x0099_6370, combatplanner_test_step(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x0099_7400, combat_location_set_ref(Ptr, u32)),
        entry!(0x0099_7440, combat_location_update_ref_location(Ptr)),
        entry!(0x0099_75c0, combatstate_update_f_radius(Ptr)),
        entry!(
            0x0099_a5e0,
            combatstate_update_f_last_attack_time_stamp(Ptr, u32)
        ),
        entry!(
            0x0099_a680,
            combatstate_update_f_last_attack_time_stamp_2(Ptr, u32)
        ),
        entry!(
            0x0099_a6b0,
            combatstate_update_time_stamp_elapsed(Ptr, u32, u32)
        ),
        entry!(0x0099_a7d0, combatstate_is_fleeing(Ptr, u32, u32, u32, u32)),
        entry!(0x009a_02a0, combat_state_check_movement(Ptr, u32, u8, u8) -> bool),
        entry!(0x009a_0c50, combatstate_invoke_get_world_location(Ptr, u8)),
        entry!(
            0x009a_0d00,
            combat_state_add_unreachable_cover_location(Ptr, u32)
        ),
        entry!(0x009a_0ec0, combat_state_add_unreachable_location(Ptr, u32)),
        entry!(0x009a_0f40, combat_state_is_location_unreachable(Ptr, u32, f32) -> bool),
        entry!(0x009a_1380, combatstate_test_c_current_confidence(Ptr) -> bool),
        entry!(0x009a_2a30, combat_state_init_load_game(Ptr, u32)),
        entry!(0x009a_4690, update_offset(Ptr, u32, f32, f32, f32, f32, u8)),
        entry!(0x009a_e280, explosion_update_offset(Ptr)),
        entry!(0x009a_fca0, explosion_invoke_global(Ptr, Ptr)),
        entry!(0x009a_fcc0, explosion_update_global(Ptr)),
        entry!(0x009b_1090, explosion_start_sounds(Ptr)),
        entry!(0x009b_1720, explosion_get_step(Ptr, Ptr) -> Ptr),
        entry!(0x009b_2040, explosion_update_offset_2(Ptr, Ptr)),
        entry!(0x009b_28a0, explosion_clear(Ptr, Ptr)),
        entry!(0x009c_71f0, vats_get(Ptr) -> u32),
        entry!(0x009c_8b90, vats_update_p_camera(Ptr, u32)),
        entry!(0x009c_8ef0, vats_read_global_playing_back_flag() -> f32),
        entry!(0x009c_adf0, combat_procedure_attack_grenade_construct(Ptr) -> Ptr),
        entry!(0x009c_aee0, combatprocedureattackgrenade_construct(Ptr, Ptr, u8) -> Ptr),
        entry!(0x009c_b6e0, combat_procedure_attack_grenade_calculate_targeted_point(Ptr, Ptr) -> Ptr),
        entry!(
            0x009c_df80,
            combatprocedureattackmelee_invoke_word_at_10(Ptr)
        ),
        entry!(0x009c_fc90, check_movement_restrictions_distance(Ptr)),
        entry!(0x009d_1c90, calculate_targeted_point(Ptr, Ptr, u32) -> Ptr),
        entry!(0x009d_1d30, get_targeted_point(Ptr, u32, u32) -> bool),
        entry!(0x009d_3470, display_debug_text(Ptr, u32, u32, u32)),
        entry!(0x009d_3a00, construct(Ptr) -> Ptr),
        entry!(0x009d_4f50, combatprocedureengagetarget_test_controller_byte_d4(Ptr) -> bool),
        entry!(0x009e_26d0, door_in_path_filter_can_cross_edge(Ptr, u32, u16, u32, u32, u16, u32) -> bool),
        entry!(0x009e_54a0, detailedactorpathhandler_initialize_globals() -> bool),
        entry!(
            0x009f_31c0,
            patrol_actor_package_data_resume_repeatable_patrol(Ptr, u32)
        ),
        entry!(0x009f_4300, sandboxpackage_test_actor_get_anim_action(Ptr, Ptr, bool) -> bool),
        entry!(0x009f_7050, spectator_threat_info_initialize_source_position(Ptr, Ptr) -> Ptr),
        entry!(0x009f_7080, spectator_threat_info_initialize_target_position(Ptr, Ptr) -> Ptr),
        entry!(
            0x009f_7230,
            spectator_threat_info_update_set_targeted(Ptr, u32)
        ),
    ]
}
