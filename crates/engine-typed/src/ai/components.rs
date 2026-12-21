//! Object fields and shared component operations.

use engine_core::{args, entry, AbiFn, Engine, Ptr};
fn component_destroy_map_base(e: &mut Engine, this: Ptr, vtable: u32) {
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), vtable);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(table))
    );
}

pub(super) fn component_is_actor(e: &mut Engine, mob: Ptr) -> bool {
    const SLOT: u32 = 0x100;
    e.vcall(mob.addr(), SLOT, &args![]).bool()
}

fn component_form_cast(e: &mut Engine, form_id: u32, target: u32) -> Ptr {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    let form = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
    ))
    .ptr::<()>();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            crate::word_as(0i32),
            crate::word_as(Ptr::<()>::new(TYPE_TES_FORM)),
            crate::word_as(Ptr::<()>::new(target)),
            crate::word_as(0i32)
        )
    ))
    .ptr::<()>()
}

fn component_resolve_targeted_reference(e: &mut Engine, slot: u32) {
    const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
    let form_id = e.mem.u32(slot);
    let reference = if form_id == 0 {
        Ptr::<()>::NULL
    } else {
        component_form_cast(e, form_id, TYPE_TES_OBJECT_REFR)
    };
    e.mem.set_u32(slot, reference.addr());
    if !reference.is_null() {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(reference), 1u8); words reference, 1u32);
    }
}

fn component_actor_state(e: &mut Engine, actor: u32) -> u32 {
    const SLOT: u32 = 0x214;
    e.vcall(actor, SLOT, &args![]).u32()
}

fn component_actor_state_is_0_4_or_9(e: &mut Engine, actor: u32) -> bool {
    const LIMIT: u32 = 4;
    const LIMIT_2: u32 = 9;
    ((component_actor_state(e, actor) == 0) || (component_actor_state(e, actor) == LIMIT))
        || (component_actor_state(e, actor) == LIMIT_2)
}

fn component_dialogue_second_search(
    e: &mut Engine,
    package: u32,
    target: u32,
    actor: u32,
    flag: u32,
) -> bool {
    const NO_LIMIT_FLOAT: u32 = 0x0101_2054;
    const SLOT: u32 = 0x140;
    let limit = e.mem.f32(NO_LIMIT_FLOAT);
    e.vcall(package, SLOT, &args![target, actor, 0u32, limit, flag])
        .bool()
}

fn component_travel_end_move_message(e: &mut Engine, process: u32, actor: u32) {
    const SLOT: u32 = 0x294;
    e.vcall(process, SLOT, &args![actor]);
}

fn component_dialogue_first_search(e: &mut Engine, package: u32, actor: u32) -> bool {
    const NO_LIMIT_FLOAT: u32 = 0x0101_2054;
    const SLOT: u32 = 0x13c;
    let limit = e.mem.f32(NO_LIMIT_FLOAT);
    e.vcall(package, SLOT, &args![actor, 0u32, limit, 0u32])
        .bool()
}

pub(super) fn component_detection_state(e: &mut Engine, this: Ptr, actor: u32, which: u32) -> u32 {
    const SLOT: u32 = 0x504;
    e.vcall(this.addr(), SLOT, &args![actor, which]).u32()
}

pub(super) fn component_ensure_value_cache(e: &mut Engine, base: u32) -> u32 {
    const FIELD_428: u32 = 0x428;
    const VALUE_CACHE_SIZE: u32 = 0x268;
    if e.mem.u32(base + FIELD_428) == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(VALUE_CACHE_SIZE))
        )
        .addr();
        let cache = if block == 0 {
            0u32
        } else {
            engine_core::typed_call!(
                super::FAMILY,
                0x008c_6e90,
                super::run_008c6e90::construct(e, crate::word_as(block))
            )
            .addr()
        };
        e.mem.set_u32(base + FIELD_428, cache);
    }
    e.mem.u32(base + FIELD_428)
}

fn component_run_package_script(e: &mut Engine, script: u32, actor: Ptr) {
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    let locals = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8830,
        crate::extra_data::access::script_locals(e, crate::word_as(list))
    );
    e.call(0x005a_c1e0, &args![script, actor, locals, 0u32, 1u32]);
}

pub(super) fn component_operator_delete_block(e: &mut Engine, block: u32) {
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(block))
    );
}

pub(super) fn component_set_targeted(e: &mut Engine, reference: u32) {
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(reference), 1u8); words reference, 1u32);
}

pub(super) fn component_controller_state_flags(e: &mut Engine, controller: u32, mask: u32) -> u32 {
    const FIELD_410: u32 = 0x410;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_1270,
        crate::havok::bodies::flags_masked(
            e,
            crate::word_as(controller + FIELD_410),
            crate::word_as(mask)
        )
    )
}

fn component_notify_actor_value_changed(e: &mut Engine, this: Ptr, actor_value: u32) {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_4e10,
        crate::interface::interface_cpp::interface_update_actor_value(
            e,
            crate::word_as(actor_value)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0088_08f0,
        super::actor_core_values::is_skill(
            e,
            crate::word_as(this),
            crate::word_as(actor_value),
            1u32
        )
    );
}

fn component_setting_text(e: &mut Engine, setting: u32) -> u32 {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    )
}

fn component_clear_mover_unless_pathing_complete(e: &mut Engine) {
    const PLAYER_POINTER: u32 = 0x011d_ea3c;
    const FIELD_190: u32 = 0x190;
    let player = e.mem.u32(PLAYER_POINTER);
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x008b_3bb0,
        super::actor_pathing::is_pathing_complete(e, crate::word_as(player))
    ))
    .bool()
    {
        let mover = e.mem.u32(player + FIELD_190);
        engine_core::typed_call!(
            super::FAMILY,
            0x009d_af80,
            super::actor_mover::clear_current_data(e, crate::word_as(mover))
        );
    }
}

fn component_finish_beam(e: &mut Engine, this: Ptr) -> Ptr {
    const BEAM_VTABLE: u32 = 0x0108_c3c4;
    const FIELD_18: u32 = 0x18;
    const BEAM_VTABLE_2: u32 = 0x0108_c3b8;
    const BEAM_POINTER: u32 = 0x150;
    const ARGUMENT: u32 = 0x3f;
    let at = this.addr();
    e.mem.set_u32(at, BEAM_VTABLE);
    e.mem.set_u32(at + FIELD_18, BEAM_VTABLE_2);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(at + BEAM_POINTER),
            engine_core::Ptr::new(0)
        )
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT]);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(at + BEAM_POINTER),
            engine_core::Ptr::new(0)
        )
    );
    this
}

pub(super) fn component_controller_state(e: &mut Engine, controller: u32) -> u32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(controller))
    )
    .addr()
}

pub(super) fn component_attacker_of(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_ae90,
        super::fields::combatactions_read_u32_at_bc(e, crate::word_as(this))
    )
}

pub(super) fn component_attacker(e: &mut Engine, this: Ptr) -> u32 {
    const P_COMBAT_CONTROLLER: u32 = 0x1c4;
    let controller = e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr());
    engine_core::typed_call!(
        super::FAMILY,
        0x0097_ae90,
        super::fields::combatactions_read_u32_at_bc(e, crate::word_as(controller))
    )
}

pub(super) fn component_target(e: &mut Engine, this: Ptr) -> u32 {
    const P_COMBAT_CONTROLLER: u32 = 0x1c4;
    let controller = e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr());
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_30b0,
        crate::magic::alchemy_item::addiction_item(e, crate::word_as(controller))
    )
}

pub(super) fn component_timer_expired(e: &mut Engine, timer: u32) -> bool {
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_7f80,
        crate::ai::process_actions::highprocess_test_clock(e, crate::word_as(timer))
    )
}

pub(super) fn component_setting_value_address(e: &mut Engine, setting: u32) -> u32 {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
}

pub(super) fn component_setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let value = component_setting_value_address(e, setting);
    engine_core::x87::x87_quiet_bits(e.mem.u32(value))
}

pub(super) fn component_timer_start(e: &mut Engine, timer: u32, delay_bits: u32) {
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_7f40,
        super::methods::highprocess_update_clock(
            e,
            crate::word_as(timer),
            crate::word_as(delay_bits)
        )
    );
}

fn component_update_strength_and_threat_ratio(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0x204;
    const RECORD: u32 = 0x011c_f198;
    const ARGUMENT_2: u32 = 0x20c;
    const RECORD_2: u32 = 0x011c_f804;
    let strength_timer = this.addr().wrapping_add(ARGUMENT);
    if component_timer_expired(e, strength_timer) {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_1010,
            crate::ai::combat_procedures::combatstate_update_f_damage_per_second(
                e,
                crate::word_as(this)
            )
        );
        let delay = component_setting_bits(e, RECORD);
        component_timer_start(e, strength_timer, delay);
    }
    let ratio_timer = this.addr().wrapping_add(ARGUMENT_2);
    if component_timer_expired(e, ratio_timer) {
        engine_core::typed_call!(crate::ai::FAMILY, 0x009a_1060, crate::ai::combat_coordination::combat_state_update_threat_ratio(e, crate::word_as(this)); registers this);
        let delay = component_setting_bits(e, RECORD_2);
        component_timer_start(e, ratio_timer, delay);
    }
}

fn component_cover_map(e: &mut Engine) -> Ptr {
    const COVER_MAP_OWNER: u32 = 0x011f_1958;
    let owner = e.mem.u32(COVER_MAP_OWNER);
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0096_11e0,
        super::actor_frame::word_at_18(e, crate::word_as(owner))
    ))
    .ptr::<()>()
}

pub(super) fn component_resolve_loaded_form(e: &mut Engine, word: u32, target_type: u32) -> u32 {
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(word))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TES_FORM_TYPE),
            crate::word_as(target_type),
            0u32
        )
    )
}

pub(super) fn component_resolve_reference_at(e: &mut Engine, slot: u32) {
    const TES_OBJECT_REFR_TYPE: u32 = 0x0118_41cc;
    let word = e.mem.u32(slot);
    let resolved = if word != 0 {
        component_resolve_loaded_form(e, word, TES_OBJECT_REFR_TYPE)
    } else {
        0u32
    };
    e.mem.set_u32(slot, resolved);
}

fn component_finish_construct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0108_ea64;
    const FIELD_18: u32 = 0x18;
    const SECOND_VTABLE: u32 = 0x0108_ea58;
    const FIELD_150: u32 = 0x150;
    const ARGUMENT: u32 = 0x69;
    let p = this.addr();
    e.mem.set_u32(p, VTABLE);
    e.mem.set_u32(p + FIELD_18, SECOND_VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(p + FIELD_150),
            engine_core::Ptr::new(0)
        )
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT]);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(p + FIELD_150),
            engine_core::Ptr::new(0)
        )
    );
}

pub(super) fn component_reduce_damage(e: &mut Engine, hit: Ptr, ignore_block: u32) {
    e.call(0x009b_5a30, &args![hit, ignore_block]);
}

pub(super) fn component_list_is_empty(e: &mut Engine, node: u32) -> bool {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0082_56d0,
        engine_core::typed::leaf::both_words_zero(e, node)
    )
}

pub(super) fn component_list_item(e: &mut Engine, node: u32) -> u32 {
    let slot = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, node)
    );
    e.mem.u32(slot)
}

pub(super) fn component_setting_float(e: &mut Engine, setting: u32) -> u32 {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    engine_core::x87::x87_quiet_bits(e.mem.u32(value))
}

pub(super) fn component_array_size(e: &mut Engine, this: Ptr) -> u32 {
    const REFERENCES: u32 = 0x1c;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this.addr().wrapping_add(REFERENCES))
    )
}

pub(super) fn component_reference_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const REFERENCES: u32 = 0x1c;
    let slot = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0087_7a30,
        engine_core::typed::leaf::array_element(e, this.addr().wrapping_add(REFERENCES), index)
    );
    e.mem.u32(slot)
}

pub(super) fn component_extra_data(e: &mut Engine, reference: u32) -> u32 {
    if reference != 0 {
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        )
    } else {
        0
    }
}

pub(super) fn component_array_is_empty(e: &mut Engine, this: Ptr) -> bool {
    const REFERENCES: u32 = 0x1c;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0076_b610,
        crate::scene::helpers::word_8_is_zero(
            e,
            crate::word_as(this.addr().wrapping_add(REFERENCES))
        )
    )
}

fn component_now(e: &mut Engine) -> u32 {
    const TIMER: u32 = 0x011f_6394;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(TIMER))
    )
}

fn component_save_version(e: &mut Engine) -> u8 {
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        super::FAMILY,
        0x008d_f040,
        super::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load_game))
    )
}

// Typed from 007cb2e0
pub fn hitdata_update_array_reserve_slot(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    const P_BUFFER: u32 = 4;
    const STRIDE: u32 = 4;
    let index = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0076_1540,
        crate::scene::helpers::array_add_slot(e, crate::word_as(this))
    );
    let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
    let slot = buffer.wrapping_add(index.wrapping_mul(STRIDE));
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6bf0,
        crate::interface::small_units::fn_00726bf0(
            e,
            crate::word_as(this),
            crate::word_as(slot),
            1u32
        )
    );
    let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
    let value = e.mem.u32(item.addr());
    e.mem
        .set_u32(buffer.wrapping_add(index.wrapping_mul(STRIDE)), value);
    index
}

// Typed from 008444d0
pub fn destruct(e: &mut Engine, this: Ptr) {
    const FORM_DATA_MAP_BASE_VTABLE: u32 = 0x0107_ec68;
    component_destroy_map_base(e, this, FORM_DATA_MAP_BASE_VTABLE);
}

// Typed from 00844660
pub fn destruct_2(e: &mut Engine, this: Ptr) {
    const FORMS_MAP_MAP_BASE_VTABLE: u32 = 0x0107_ec88;
    component_destroy_map_base(e, this, FORMS_MAP_MAP_BASE_VTABLE);
}

// Typed from 008c8a70
pub fn actor_update_task_data_handle_mob_message(e: &mut Engine, this: Ptr, mob: Ptr) {
    const ACTOR_PROCESS_ME: u32 = 0xbc;
    const SLOT: u32 = 0x2f8;
    const I_UPDATED: u32 = 0x38;
    if mob.is_null() || (!component_is_actor(e, mob)) {
        return;
    }
    if (e.mem.u8(mob.addr() + ACTOR_PROCESS_ME)) != 0 {
        e.vcall(mob.addr(), SLOT, &args![0.0f32]);
    }
    let updated = e.mem.i32(this.byte_add(I_UPDATED).addr());
    e.mem
        .set_i32(this.byte_add(I_UPDATED).addr(), updated.wrapping_add(1));
}

// Typed from 008c9110
pub fn actors_script_task_data_handle_mob_message(e: &mut Engine, this: Ptr, mob: Ptr) {
    const I_SCRIPTS_RUN: u32 = 0x3c;
    if mob.is_null() || (!component_is_actor(e, mob)) {
        return;
    }
    if (engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_c740,
        crate::scripts::tesscript::script_get_process_scripts(e)
    ) != 0)
    {
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0056_5870,
            crate::game_update::scripts::reference_run_script(e, crate::word_as(mob))
        );
        let n = e.mem.i32(this.byte_add(I_SCRIPTS_RUN).addr());
        e.mem
            .set_i32(this.byte_add(I_SCRIPTS_RUN).addr(), n.wrapping_add(1));
    }
}

// Typed from 008d7220
pub fn actor_update_type_actor(e: &mut Engine, this: Ptr) {
    const TYPE_ACTOR: u32 = 0x0118_46d4;
    let form_id = e.mem.u32(this.addr());
    let actor = if form_id == 0 {
        Ptr::<()>::NULL
    } else {
        component_form_cast(e, form_id, TYPE_ACTOR)
    };
    e.mem.set_u32(this.addr(), actor.addr());
}

// Typed from 008d7340
pub fn tes_object_refr_update_offset(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    component_resolve_targeted_reference(e, this.addr() + FIELD_18);
}

// Typed from 008d7420
pub fn highprocess_update_base_load(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FIELD_24: u32 = 0x24;
    const ARGUMENT: u32 = 4;
    const FIELD_2C: u32 = 0x2c;
    const TYPE_TES_OBJECT_STAT: u32 = 0x0118_6568;
    const FIELD_28: u32 = 0x28;
    const FIELD_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_c910,
        crate::pathing::path_messages::load_path_record(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_24),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_2C),
            crate::word_as(ARGUMENT)
        )
    );
    let form_id = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    );
    let form = component_form_cast(e, form_id, TYPE_TES_OBJECT_STAT);
    e.mem.set_u32(this.addr() + FIELD_28, form.addr());
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_30)
        )
    );
}

// Typed from 008d74a0
pub fn highprocess_update_offset(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    component_resolve_targeted_reference(e, this.addr() + FIELD_30);
}

// Typed from 008daf20
pub fn high_process_post_anim_free_up_special_idle(e: &mut Engine, _this: Ptr, actor: Ptr) {
    const SLOT: u32 = 0x1e4;
    const GLOBAL: u32 = 0x0101_6264;
    const SLOT_2: u32 = 0xbc;
    let a = actor.addr();
    if !component_actor_state_is_0_4_or_9(e, a) {
        return;
    }
    let animation = e.vcall(a, SLOT, &args![]).u32();
    if animation != 0 {
        engine_core::typed_call!(crate::animation::FAMILY, 0x0049_8910, crate::animation::special::special_idle_free(e, crate::word_as(animation), 1u8, 0u8); words animation, 1u32, 0u32);
    }
    let face = engine_core::typed_call!(
        super::FAMILY,
        0x008a_dcb0,
        super::actor_life_state::face_animation_data(e, crate::word_as(actor))
    );
    if face != 0 {
        let blend = e.mem.f32(GLOBAL);
        e.vcall(face, SLOT_2, &args![blend, 1u32, 1u32, 1u32, 1u32]);
    }
}

// Typed from 008ee370
pub fn high_process_is_actor_inside_ambush_area(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    location: Ptr,
) -> bool {
    const SLOT: u32 = 0x27c;
    let package = e.vcall(this.addr(), SLOT, &args![]).u32();
    (package != 0) && component_dialogue_second_search(e, package, location.addr(), actor.addr(), 0)
}

// Typed from 008f3550
pub fn highprocess_get_slot(e: &mut Engine, this: Ptr, actor: Ptr, _delta: f32) -> bool {
    const SLOT: u32 = 0x27c;
    const SLOT_2: u32 = 0x214;
    const LIMIT: i32 = 9;
    const SLOT_3: u32 = 0x284;
    const SLOT_4: u32 = 0x118;
    let process = this.addr();
    let a = actor.addr();
    let package = e.vcall(process, SLOT, &args![]).u32();
    if package == 0 {
        return false;
    }
    component_travel_end_move_message(e, process, a);
    if (!component_dialogue_first_search(e, package, a))
        && (e.vcall(a, SLOT_2, &args![]).i32() != LIMIT)
    {
        e.vcall(process, SLOT_3, &args![0u32]);
    } else {
        e.vcall(process, SLOT_4, &args![1u32]);
    }
    false
}

// Typed from 008f3600
pub fn highprocess_get_slot_2(e: &mut Engine, this: Ptr, actor: Ptr, _delta: f32) -> bool {
    const SLOT: u32 = 0x27c;
    const SLOT_2: u32 = 0x214;
    const LIMIT: i32 = 4;
    const SLOT_3: u32 = 0x284;
    const SLOT_4: u32 = 0x118;
    let process = this.addr();
    let a = actor.addr();
    let package = e.vcall(process, SLOT, &args![]).u32();
    if package == 0 {
        return false;
    }
    component_travel_end_move_message(e, process, a);
    if (!component_dialogue_first_search(e, package, a))
        && (e.vcall(a, SLOT_2, &args![]).i32() != LIMIT)
    {
        e.vcall(process, SLOT_3, &args![0u32]);
        true
    } else {
        e.vcall(process, SLOT_4, &args![1u32]);
        false
    }
}

// Typed from 008f68a0
pub fn high_process_get_last_time_detected(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    which: u32,
) -> f32 {
    const MAX_FLOAT: u32 = 0x0108_7820;
    const FIELD_18: u32 = 0x18;
    let mut result = -e.mem.f32(MAX_FLOAT);
    let state = component_detection_state(e, this, actor, which);
    if state != 0 {
        result = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_7f50,
            crate::pathing::search::first_float(e, crate::word_as(state + FIELD_18))
        ))
        .f32();
    }
    result
}

// Typed from 008f68f0
pub fn high_process_get_360_line_sighton_actor(
    e: &mut Engine,
    this: Ptr,
    _unused_0: u32,
    actor: u32,
    which: u32,
) -> u8 {
    const FIELD_1C: u32 = 0x1c;
    let state = component_detection_state(e, this, actor, which);
    if state == 0 {
        0
    } else {
        e.mem.u8(state + FIELD_1C)
    }
}

// Typed from 008f6990
pub fn high_process_get_detection_actor(e: &mut Engine, this: Ptr, actor: u32, which: u32) -> i32 {
    const RECORD: i32 = 0x7fff_ffff;
    const FIELD_8: u32 = 8;
    let state = component_detection_state(e, this, actor, which);
    if state == 0 {
        RECORD
    } else {
        e.mem.i32(state + FIELD_8)
    }
}

// Typed from 008f6ef0
pub fn high_process_get_emotions_dispostion(
    e: &mut Engine,
    this: Ptr,
    subject: u32,
    other: u32,
) -> u32 {
    const VALUE: u32 = 0x32;
    const SLOT: u32 = 0x218;
    const TARGET: u32 = 0x40;
    const SLOT_2: u32 = 0x100;
    const SLOT_3: u32 = 0x344;
    let mut result = VALUE;
    if e.vcall(subject, SLOT, &args![]).bool() && (other == 0) {
        let target = e.mem.u32(this.addr() + TARGET);
        if ((target != 0) && e.vcall(target, SLOT_2, &args![]).bool())
            && (!(engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_0da0,
                engine_core::typed::leaf::form_flag_800(e, target)
            )))
        {
            return e.vcall(subject, SLOT_3, &args![target, 0u32]).u32();
        }
    }
    if (other != 0) && e.vcall(other, SLOT_2, &args![]).bool() {
        result = e.vcall(subject, SLOT_3, &args![other, 0u32]).u32();
    }
    result
}

// Typed from 008f9180
pub fn high_process_clean_up_after_process_use_weapon(e: &mut Engine, this: Ptr, actor: Ptr) {
    const SLOT: u32 = 0x27c;
    const FIELD_2C4: u32 = 0x2c4;
    const SLOT_2: u32 = 0x148;
    const LIMIT: i32 = 0x28;
    const SLOT_3: u32 = 0x394;
    const SLOT_4: u32 = 0x654;
    const SLOT_5: u32 = 0x294;
    let package = e.vcall(this.addr(), SLOT, &args![]).u32();
    let data = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_58f0,
        crate::forms::package::use_weapon_data_held(e, crate::word_as(package))
    );
    let mut finished = false;
    if !(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0082_4060,
        crate::dispatch::lifecycle::get_field_11(e, crate::word_as(data))
    ) != 0)
    {
        let bursts = i32::from(e.mem.i16(this.addr() + FIELD_2C4));
        let needed = engine_core::typed_call!(
            super::FAMILY,
            0x008f_21d0,
            super::fields::highprocess_read_u16_at_12(e, crate::word_as(data))
        );
        if bursts >= i32::from(needed) {
            finished = true;
        }
    }
    if finished && (e.vcall(this.addr(), SLOT_2, &args![]).u32() != 0) {
        let mut weapon_form = 0u32;
        let current = e.vcall(this.addr(), SLOT_2, &args![]).u32();
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, current)
        );
        if (item != 0) && (engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(item)); registers item).i32() == LIMIT) {
            let current = e.vcall(this.addr(), SLOT_2, &args![]).u32();
            weapon_form = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_ddc0,
                engine_core::typed::leaf::word_at_8(e, current)
            );
        }
        if (weapon_form != 0)
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004c_0bf0,
                crate::forms::operations::inventorychanges_test_in_order(
                    e,
                    crate::word_as(weapon_form)
                )
            )
        {
            engine_core::typed_call!(super::FAMILY, 0x008a_6840, super::actor_packages::set_weapon_out(e, crate::word_as(actor), 0u8); words actor, 0u32);
            engine_core::typed_call!(super::FAMILY, 0x0088_c790, super::actor_p2_equip::queue_un_equip_object(e, crate::word_as(actor), crate::word_as(item), crate::word_as(1u32), engine_core::Ptr::new(0), 0u8, 0u8, 1u8); words actor, item, 1u32, 0u32, 0u32, 0u32, 1u32);
        }
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x008b_3d30,
        super::actor_pathing::clear_look_at_target(e, crate::word_as(actor))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0093_1d90,
        super::movement::set_looking(e, crate::word_as(actor), 0.0f32)
    );
    engine_core::typed_call!(super::FAMILY, 0x008b_b650, super::actor_p6::set_iron_sights(e, crate::word_as(actor), 0u8, 0u8, 0u8); words actor, 0u32, 0u32, 0u32);
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_e9d0, crate::scripts::fields::tesscriptfunctions_write_u8_at_125_2(e, crate::word_as(actor), 0u8); words actor, 0u32);
    e.vcall(this.addr(), SLOT_3, &args![actor]);
    engine_core::typed_call!(
        super::FAMILY,
        0x0092_bf20,
        super::actor_update::clear_shooting_action(e, crate::word_as(this), crate::word_as(actor))
    );
    e.vcall(this.addr(), SLOT_4, &args![1u32]);
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x008b_3bb0,
        super::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
    ))
    .bool()
    {
        e.vcall(this.addr(), SLOT_5, &args![actor]);
    }
}

// Typed from 009002f0
pub fn high_process_get_actor_float_value(
    e: &mut Engine,
    this: Ptr,
    a: u32,
    b: u32,
    c: u32,
) -> f32 {
    let cache = component_ensure_value_cache(e, this.addr());
    if engine_core::typed_call!(
        super::FAMILY,
        0x0090_0400,
        highprocess_get_stride_2(e, crate::word_as(Ptr::<()>::new(cache)), crate::word_as(b))
    ) != 0
    {
        let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x0092_ce00,
            super::middle_low_process::get_actor_float_value(
                e,
                crate::word_as(this),
                crate::word_as(a),
                crate::word_as(b),
                crate::word_as(c)
            )
        ))
        .f32();
        engine_core::typed_call!(
            super::FAMILY,
            0x008c_6f00,
            super::run_008c6e90::set_entry(
                e,
                crate::word_as(cache),
                crate::word_as(b),
                crate::word_as(value)
            )
        );
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0090_03e0,
        highprocess_get_stride(e, crate::word_as(Ptr::<()>::new(cache)), crate::word_as(b))
    )
}

// Typed from 009003e0
pub fn highprocess_get_stride(e: &mut Engine, this: Ptr, index: u32) -> f32 {
    const STRIDE: u32 = 8;
    const FIELD_4: u32 = 4;
    e.mem
        .f32(this.addr().wrapping_add(index.wrapping_mul(STRIDE)) + FIELD_4)
}

// Typed from 00900400
pub fn highprocess_get_stride_2(e: &mut Engine, this: Ptr, index: u32) -> u8 {
    const STRIDE: u32 = 8;
    e.mem
        .u8(this.addr().wrapping_add(index.wrapping_mul(STRIDE)))
}

// Typed from 00900780
pub fn high_process_set_cached_actor_value_out_of_date(e: &mut Engine, this: Ptr, index: u32) {
    let cache = component_ensure_value_cache(e, this.addr());
    if cache != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008c_6f40,
            crate::ai::combat_behavior::actor_value_cache_set_cached_actor_value_out_of_date(
                e,
                crate::word_as(cache),
                crate::word_as(index)
            )
        );
    }
}

// Typed from 00903a80
pub fn high_process_start_new_package(e: &mut Engine, this: Ptr, actor: Ptr, package: Ptr) {
    const SLOT: u32 = 0x44;
    const ARGUMENT: u32 = 2;
    const SLOT_2: u32 = 0x588;
    const PROCESS_PICK_PACK_IDLE: u32 = 0x110;
    const SLOT_3: u32 = 0x1e4;
    const SLOT_4: u32 = 0x2a4;
    let process = this.addr();
    if !package.is_null() {
        let script = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x0090_3bd0,
            super::methods::highprocess_get_package_on_begin_2(e, crate::word_as(package))
        ))
        .ptr::<()>();
        if !script.is_null() {
            component_run_package_script(e, script.addr(), actor);
        }
        let idle = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6930,
            crate::cell_refs::operations::tesobjectcell_address_of_offset(
                e,
                crate::word_as(package)
            )
        )
        .addr();
        if idle != 0 {
            e.vcall(
                process,
                SLOT,
                &args![actor, idle, ARGUMENT, 1u32, 0u32, 1u32],
            );
            e.vcall(process, SLOT_2, &args![1u32]);
        } else {
            e.mem.set_u8(process + PROCESS_PICK_PACK_IDLE, 1);
            if e.vcall(actor.addr(), SLOT_3, &args![]).u32() != 0 {
                let special = e.vcall(actor.addr(), SLOT_3, &args![]).u32();
                if !engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0049_85f0,
                    crate::animation::special::special_idle_done_playing(
                        e,
                        crate::word_as(special)
                    )
                ) {
                    e.vcall(
                        process,
                        SLOT,
                        &args![actor, 0u32, ARGUMENT, 0u32, 1u32, 1u32],
                    );
                }
            }
        }
        let topic = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x0090_3bb0,
            super::methods::highprocess_get_package_on_begin(e, crate::word_as(package))
        ))
        .ptr::<()>();
        if !topic.is_null() {
            e.vcall(
                process,
                SLOT_4,
                &args![actor, topic, 0u32, 0u32, 1u32, 1u32],
            );
        }
    }
    if !actor.is_null() {
        engine_core::typed_call!(
            super::FAMILY,
            0x0088_4f80,
            super::actor_p2_speed::clear_cached_speeds(e, crate::word_as(actor))
        );
    }
}

// Typed from 00903bf0
pub fn high_process_change_package(e: &mut Engine, this: Ptr, actor: Ptr, package: Ptr) -> u32 {
    const SLOT: u32 = 0x44;
    const ARGUMENT: u32 = 2;
    const SLOT_2: u32 = 0x2a4;
    const SLOT_3: u32 = 0x22c;
    let process = this.addr();
    if !package.is_null() {
        let script = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x0090_3cf0,
            super::methods::highprocess_get_package_on_change_2(e, crate::word_as(package))
        ))
        .ptr::<()>();
        if !script.is_null() {
            let first = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0067_1d10,
                engine_core::typed::leaf::word_at_30(e, script)
            );
            if (first != 0)
                || (engine_core::typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0055_b980,
                    crate::ai_queries::queries::word_at_2c(e, crate::word_as(script))
                ) != 0)
            {
                component_run_package_script(e, script.addr(), actor);
            }
        }
        let idle = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_98d0,
            crate::scene::tree_geometry::shader_declaration(e, crate::word_as(package))
        );
        if idle != 0 {
            e.vcall(
                process,
                SLOT,
                &args![actor, idle, ARGUMENT, 1u32, 0u32, 1u32],
            );
        }
        let topic = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x0090_3cd0,
            super::methods::highprocess_get_package_on_change(e, crate::word_as(package))
        ))
        .ptr::<()>();
        if !topic.is_null() {
            e.vcall(
                process,
                SLOT_2,
                &args![actor, topic, 0u32, 0u32, 1u32, 1u32],
            );
        }
    }
    e.vcall(process, SLOT_3, &args![]).u32()
}

// Typed from 00903d10
pub fn high_process_package_done(e: &mut Engine, this: Ptr, actor: Ptr, package: Ptr) {
    const SLOT: u32 = 0x44;
    const ARGUMENT: u32 = 2;
    const SLOT_2: u32 = 0x590;
    const SLOT_3: u32 = 0x2a4;
    let process = this.addr();
    if package.is_null() {
        return;
    }
    let script = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0090_3e20,
        super::methods::highprocess_get_package_on_end_3(e, crate::word_as(package))
    ))
    .ptr::<()>();
    if !script.is_null() {
        component_run_package_script(e, script.addr(), actor);
    }
    let idle = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0090_3de0,
        super::methods::highprocess_get_package_on_end(e, crate::word_as(package))
    ))
    .ptr::<()>();
    if !idle.is_null() {
        e.vcall(
            process,
            SLOT,
            &args![actor, idle, ARGUMENT, 1u32, 0u32, 1u32],
        );
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_efd0,
            crate::forms::package_list::is_missable(e, crate::word_as(package))
        ) {
            e.vcall(process, SLOT_2, &args![1u32]);
        }
    }
    let topic = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0090_3e00,
        super::methods::highprocess_get_package_on_end_2(e, crate::word_as(package))
    ))
    .ptr::<()>();
    if !topic.is_null() {
        e.vcall(
            process,
            SLOT_3,
            &args![actor, topic, 0u32, 0u32, 1u32, 1u32],
        );
    }
}

// Typed from 00903f50
pub fn high_process_remove_detection_event(e: &mut Engine, this: Ptr) {
    const P_ACTORS_GENERATED_DETECTION_EVENT: u32 = 0x3dc;
    let event = Ptr::<()>::new(
        e.mem
            .u32(this.byte_add(P_ACTORS_GENERATED_DETECTION_EVENT).addr()),
    );
    if !event.is_null() {
        component_operator_delete_block(e, event.addr());
    }
    e.mem.set_u32(
        this.byte_add(P_ACTORS_GENERATED_DETECTION_EVENT).addr(),
        (Ptr::<()>::NULL).addr(),
    );
}

// Typed from 00905250
pub fn high_process_set_path_look_at_target(e: &mut Engine, this: Ptr, target: Ptr) {
    const P_PATH_LOOK_AT_TARGET: u32 = 0x2ac;
    e.mem
        .set_u32(this.byte_add(P_PATH_LOOK_AT_TARGET).addr(), target.addr());
    if !target.is_null() {
        component_set_targeted(e, target.addr());
    }
}

// Typed from 00920fd0
pub fn middle_high_process_should_disable_char_controller(
    e: &mut Engine,
    _this: Ptr,
    reference: u32,
    form: u32,
) -> bool {
    const SLOT: u32 = 0x1d0;
    let mut disable = false;
    let mut sit = false;
    if reference != 0 {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, reference)
        );
        sit = (u32::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_9510,
            crate::forms::component_queries::tes_furniture_is_sit_marker(e, crate::word_as(form))
        ))
        .to_le_bytes()[0])
            != 0;
    }
    let mut sleep = false;
    if reference != 0 {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, reference)
        );
        sleep = (engine_core::typed_call!(crate::forms::FAMILY, 0x0050_94f0, crate::forms::methods::tes_furniture_is_sleep_marker(e, crate::word_as(form)); registers form).u32().to_le_bytes()[0]) != 0;
    }
    if sit || sleep {
        let node = e.vcall(reference, SLOT, &args![]).u32();
        let count = engine_core::typed_call!(crate::forms::FAMILY, 0x004b_66d0, crate::forms::file_records::get_collision_object_count_in_scene_graph(e, crate::word_as(node), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(0u32)); words node, 0u32, 0u32, 0u32)
            as i32;
        disable = count > 0;
    }
    disable
}

// Typed from 009269f0
pub fn middlehighprocess_test_argument(e: &mut Engine, this: u32) -> bool {
    const ARGUMENT: u32 = 0x200;
    component_controller_state_flags(e, this, ARGUMENT) != 0
}

// Typed from 0092b9c0
pub fn middle_high_process_get_damage_node(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x1dc;
    let p = this.addr();
    e.mem.u32(
        p.wrapping_add(index.wrapping_mul(STRIDE))
            .wrapping_add(STEP),
    )
}

// Typed from 0093ae40
pub fn playercharacter_invoke_in_order(e: &mut Engine, this: Ptr, actor_value: u32, value: f32) {
    engine_core::typed_call!(
        super::FAMILY,
        0x0088_0700,
        super::actor_core_values::change_value_490(
            e,
            crate::word_as(this),
            crate::word_as(actor_value),
            crate::word_as(value)
        )
    );
    component_notify_actor_value_changed(e, this, actor_value);
}

// Typed from 0093cce0
#[allow(clippy::too_many_arguments)]
pub fn player_character_position_player_exterior(
    e: &mut Engine,
    this: Ptr,
    position_x: f32,
    position_y: f32,
    position_z: f32,
    rotation_x: f32,
    rotation_y: f32,
    rotation_z: f32,
    world_space: Ptr,
    reset_weather: bool,
) {
    const EXTERIOR_CELL_LOADER: u32 = 0x011c_9618;
    const SHIFT: i32 = 0xc;
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
    let mut cell = 0u32;
    if !world_space.is_null() {
        let loader = e.mem.u32(EXTERIOR_CELL_LOADER);
        if loader != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0052_8540,
                crate::cell_refs::operations::exterior_cell_loader_cancel_all_cell_loads(
                    e,
                    crate::word_as(loader)
                )
            );
        }
        let cell_x = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(position_x))
        ) >> SHIFT;
        let cell_y = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d90,
            crate::crt::game_wrappers::round_to_int(e, crate::word_as(position_y))
        ) >> SHIFT;
        cell = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_75a0,
            crate::cell_refs::world_terrain::get_cell_from_cell_coord(
                e,
                crate::word_as(world_space),
                crate::word_as(cell_x),
                crate::word_as(cell_y)
            )
        ))
        .u32();
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_d500,
            crate::ai::player_character::player_character_clear_cells_if_target_not_loaded(
                e,
                crate::word_as(this),
                crate::word_as(Ptr::<()>::new(cell)),
                crate::word_as(world_space)
            )
        );
        if cell == 0 {
            cell = e
                .call(0x0058_5b30, &args![world_space, cell_x, cell_y])
                .u32();
        }
        if cell == 0 {
            let handler = e.mem.u32(DATA_HANDLER);
            cell = e
                .call(
                    0x0046_1330,
                    &args![handler, 0u32, cell_x, cell_y, world_space],
                )
                .u32();
        }
    }
    if cell != 0 {
        let player = e.mem.u32(PLAYER_SINGLETON);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_c200,
            crate::ai::player_character::player_character_position_player(
                e,
                crate::word_as(Ptr::<()>::new(player)),
                crate::word_as(position_x),
                crate::word_as(position_y),
                crate::word_as(position_z),
                crate::word_as(rotation_x),
                crate::word_as(rotation_y),
                crate::word_as(rotation_z),
                crate::word_as(Ptr::<()>::new(cell)),
                crate::word_as(reset_weather)
            )
        );
    }
}

// Typed from 0094eb40
pub fn playercharacter_set3_d(e: &mut Engine, this: Ptr, node: Ptr, flag: u8) {
    const GAME_STATE_POINTER: u32 = 0x011d_ea0c;
    const FORMAT_SET3D_MESSAGE: u32 = 0x0108_b130;
    const P1ST_PERSON_BIPED_ANIM: u32 = 0x68c;
    const P1ST_PERSON_ANIMATION: u32 = 0x690;
    const FIELD_694: u32 = 0x694;
    const NODE_CAMERA_1ST_SLOT: u32 = 0x011e_07d0;
    const NODE_CAMERA_3RD_SLOT: u32 = 0x011e_07d4;
    const NODE_BIP_SLOT: u32 = 0x011e_07d8;
    const FIELD_D74: u32 = 0xd74;
    const ARGUMENT: u32 = 0x60;
    const MODEL_PATH_SETTING: u32 = 0x011c_dd78;
    const MODEL_LOADER_POINTER: u32 = 0x011c_3b3c;
    let player = this.addr();
    let state = e.mem.u32(GAME_STATE_POINTER);
    if (((state != 0)
        && (!(engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_c960,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_1(e, crate::word_as(state))
        ) != 0)))
        && (!(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_8ce0,
            crate::forms::schedule::date(e, crate::word_as(state))
        ) != 0)))
        && node.is_null()
    {
        e.call(0x005b_5e40, &args![FORMAT_SET3D_MESSAGE]);
        return;
    }
    e.call(0x0057_02e0, &args![player, node, flag]);
    if !node.is_null() {
        return;
    }
    let biped = Ptr::<()>::new(e.mem.u32(this.byte_add(P1ST_PERSON_BIPED_ANIM).addr()));
    if !biped.is_null() {
        engine_core::typed_call!(
            crate::garbage::FAMILY,
            0x0041_8e00,
            crate::garbage::collector::fn_00418e00(e, crate::word_as(biped), 1u32)
        );
    }
    e.mem.set_u32(
        this.byte_add(P1ST_PERSON_BIPED_ANIM).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    let animation = Ptr::<()>::new(e.mem.u32(this.byte_add(P1ST_PERSON_ANIMATION).addr()));
    if !animation.is_null() {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8d20,
            crate::extra_data::access::anim_delete(e, crate::word_as(animation), 1u32)
        );
    }
    e.mem.set_u32(
        this.byte_add(P1ST_PERSON_ANIMATION).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(player + FIELD_694),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(NODE_CAMERA_1ST_SLOT, 0u32);
    e.mem.set_u32(NODE_CAMERA_3RD_SLOT, 0u32);
    e.mem.set_u32(NODE_BIP_SLOT, 0u32);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(player + FIELD_D74),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT)
        )
    );
    let path = component_setting_text(e, MODEL_PATH_SETTING);
    let path = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(path)); words path; unused 0u32);
    let loader = e.mem.u32(MODEL_LOADER_POINTER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_a5e0,
        crate::cell_refs::tes_p2::fn_0045a5e0(e, crate::word_as(loader), crate::word_as(path))
    );
}

// Typed from 00953d80
pub fn player_character_initiate_sit_sleep_package(e: &mut Engine, this: Ptr, reference: u32) {
    const P_CURRENT_PROCESS: u32 = 0x68;
    const SLOT: u32 = 0x3e4;
    const LIMIT: i32 = 7;
    const ARGUMENT: u32 = 6;
    const ARGUMENT_2: u32 = 0xc;
    const SLOT_2: u32 = 0x2f4;
    let player = this.addr();
    component_clear_mover_unless_pathing_complete(e);
    engine_core::typed_call!(super::FAMILY, 0x0093_a5f0, super::operations::playercharacter_update_b_ai_controlled_to_pos(e, crate::word_as(this), 1u8); words this, 1u32);
    let process = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CURRENT_PROCESS).addr()))).addr();
    if e.vcall(process, SLOT, &args![]).i32() == LIMIT {
        engine_core::typed_call!(super::FAMILY, 0x0089_4cc0, super::actor_steps::set_block(e, crate::word_as(this), 0u8); words this, 0u32);
    }
    let package = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_0b90,
        crate::forms::package::create_package(e, crate::word_as(ARGUMENT))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_0fc0,
        crate::forms::package::set_pack_type(e, crate::word_as(package), crate::word_as(ARGUMENT))
    );
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082_6b40, crate::magic::components::reanimateeffect_set(e, crate::word_as(package), false); words package, 0u32);
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082_6b90, crate::magic::components::reanimateeffect_set_2(e, crate::word_as(package), true); words package, 1u32);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_2))
    )
    .addr();
    let location = if block == 0 {
        0u32
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f030,
            crate::forms::lifecycle::package_location_package_location(e, crate::word_as(block))
        )
        .addr()
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_f3c0,
        crate::forms::lifecycle::package_location_set_loc_reference(
            e,
            crate::word_as(location),
            crate::word_as(reference)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_1d30,
        crate::forms::package::set_location(e, crate::word_as(package), crate::word_as(location))
    );
    if location != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_0b30,
            crate::forms::destroy::package_location_destructor(e, crate::word_as(location), 1u32)
        );
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4f60,
        super::fields::write_u32_at_18(e, crate::word_as(package), 0u32)
    );
    e.vcall(player, SLOT_2, &args![package, 0u32, 1u32]);
}

// Typed from 00953ee0
pub fn player_character_initiate_get_up_package(e: &mut Engine, this: Ptr) {
    component_clear_mover_unless_pathing_complete(e);
    engine_core::typed_call!(super::FAMILY, 0x0093_a6f0, super::operations::playercharacter_update_b_ai_controlled_from_pos(e, crate::word_as(this), 1u8); words this, 1u32);
    engine_core::typed_call!(
        super::FAMILY,
        0x008a_75a0,
        super::actor_packages::start_package_at_self(e, crate::word_as(this))
    );
}

// Typed from 009624d0
pub fn playercharacter_invoke_add_44_to_address(e: &mut Engine, this: Ptr) {
    const FIELD_864: u32 = 0x864;
    const FIELD_868: u32 = 0x868;
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    let extra = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8250,
        crate::extra_data::access::light(e, crate::word_as(list))
    );
    if extra == 0 {
        return;
    }
    let first = this.addr() + FIELD_864;
    let third = this.addr() + FIELD_868;
    let mut swapped = false;
    if engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_0460,
        crate::scene::containers::pointer_equals(e, crate::word_as(extra), crate::word_as(first))
    ) {
        let root = engine_core::typed_call!(super::FAMILY, 0x0095_0bb0, super::actor_update::player_3d(e, crate::word_as(this), 1u8); words this, 1u32);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0045_6610,
            crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(root))
        ) {
            engine_core::typed_call!(
                super::FAMILY,
                0x006e_5cc0,
                super::movement::ni_pointer_assign(e, crate::word_as(extra), crate::word_as(third))
            );
            swapped = true;
        }
    }
    if (!swapped)
        && engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_0460,
            crate::scene::containers::pointer_equals(
                e,
                crate::word_as(extra),
                crate::word_as(third)
            )
        )
    {
        let root = engine_core::typed_call!(super::FAMILY, 0x0095_0bb0, super::actor_update::player_3d(e, crate::word_as(this), 0u8); words this, 0u32);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0045_6610,
            crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(root))
        ) {
            engine_core::typed_call!(
                super::FAMILY,
                0x006e_5cc0,
                super::movement::ni_pointer_assign(e, crate::word_as(extra), crate::word_as(first))
            );
        }
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0088_b4e0,
        super::actor_p2_frame::process_after_light(e, crate::word_as(this))
    );
}

// Typed from 00978fd0
pub fn beam_projectile_construct(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    const MASK: u32 = 0xff;
    engine_core::typed_call!(
        super::FAMILY,
        0x009b_bc70,
        super::projectile::projectile_ctor(e, crate::word_as(this), crate::word_as(flag & MASK))
    );
    component_finish_beam(e, this)
}

// Typed from 00979070
#[allow(clippy::too_many_arguments)]
pub fn beam_projectile_construct_2(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    point_x: u32,
    point_y: u32,
    point_z: u32,
    value_1: f32,
    value_2: f32,
) -> Ptr {
    let value_1 = engine_core::x87::x87_quiet_bits(value_1.to_bits());
    let value_2 = engine_core::x87::x87_quiet_bits(value_2.to_bits());
    engine_core::typed_call!(
        super::FAMILY,
        0x009b_bef0,
        super::projectile::fn_009bbef0(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(third),
            crate::word_as(point_x),
            crate::word_as(point_y),
            crate::word_as(point_z),
            crate::word_as(value_1),
            crate::word_as(value_2)
        )
    );
    component_finish_beam(e, this)
}

// Typed from 0097ac90
pub fn combataction_get_stride(e: &mut Engine, this: Ptr, index: u32) -> f32 {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x3c;
    let address = this
        .addr()
        .wrapping_add(index.wrapping_mul(STRIDE))
        .wrapping_add(STEP);
    engine_core::x87::x87_quiet(e.mem.f32(address))
}

// Typed from 0097b840
pub fn combat_action_attack_grenade_flush_target_can_execute(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    world_state: u32,
    default_value: u32,
) -> bool {
    const ARGUMENT: u32 = 0xb;
    if !e
        .call(
            0x0097_9e90,
            &args![this, controller, world_state, default_value],
        )
        .bool()
    {
        return false;
    }
    let state = component_controller_state(e, controller);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_ac20,
        crate::ai::combatstate::combat_state_find_combat_location(
            e,
            crate::word_as(state),
            crate::word_as(ARGUMENT)
        )
    )
}

// Typed from 0097bd00
pub fn combatactions_get_stride(e: &mut Engine, this: Ptr, index: u32) -> f32 {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0xb8;
    let address = this
        .addr()
        .wrapping_add(index.wrapping_mul(STRIDE))
        .wrapping_add(STEP);
    engine_core::x87::x87_quiet(e.mem.f32(address))
}

// Typed from 0097beb0
pub fn combatactions_test_find_combat_location(
    e: &mut Engine,
    controller: u32,
    _unused_1: u32,
    word: u32,
) -> bool {
    let state = component_controller_state(e, controller);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_ac20,
        crate::ai::combatstate::combat_state_find_combat_location(
            e,
            crate::word_as(state),
            crate::word_as(word)
        )
    )
}

// Typed from 0097c150
pub fn combatactions_get_stride_2(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0xc;
    let address = this
        .addr()
        .wrapping_add(index.wrapping_mul(STRIDE))
        .wrapping_add(STEP);
    e.mem.u32(address)
}

// Typed from 0097ccf0
pub fn combat_action_ignore_blocked_target_execute(
    e: &mut Engine,
    _this: Ptr,
    controller: u32,
    _unused_2: u32,
) {
    let state = component_controller_state(e, controller);
    engine_core::typed_call!(super::FAMILY, 0x0097_cd10, super::fields::combatactions_write_u8_at_72(e, crate::word_as(Ptr::<()>::new(state)), crate::word_as(0u8)); words Ptr::<()>::new(state), 0u8);
}

// Typed from 0097cfc0
pub fn combatactions_get_stride_3(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x190;
    let address = this
        .addr()
        .wrapping_add(index.wrapping_mul(STRIDE))
        .wrapping_add(STEP);
    e.mem.u32(address)
}

// Typed from 0097d110
pub fn combatactions_get_stride_4(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x1a4;
    let address = this
        .addr()
        .wrapping_add(index.wrapping_mul(STRIDE))
        .wrapping_add(STEP);
    e.mem.u32(address)
}

// Typed from 009800e0
pub fn combatcontroller_test_in_order(e: &mut Engine, this: Ptr, action: u32, out: Ptr) -> bool {
    let attacker = component_attacker_of(e, this);
    engine_core::typed_call!(crate::ai::FAMILY, 0x0097_fd80, crate::ai::combat_coordination::scale_attack_movement(e, crate::word_as(Ptr::<()>::new(attacker)), crate::word_as(action), crate::word_as(out)); registers Ptr::<()>::new(attacker), action, out)
        .bool()
}

// Typed from 009805b0
pub fn combatcontroller_invoke_p_combat_plan(e: &mut Engine, this: Ptr) {
    const P_COMBAT_PLAN: u32 = 0xa0;
    const P_COMBAT_PLANNER_DATA: u32 = 0xa4;
    const P_COMBAT_STATE: u32 = 0x9c;
    const STEP: u32 = 4;
    let index = if !((Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_PLAN).addr()))).is_null()) {
        let plan = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_PLAN).addr()));
        engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(plan))
        )
    } else {
        u32::MAX
    };
    let mut keep_first = false;
    let mut keep_second = false;
    if index != u32::MAX {
        let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_PLANNER_DATA).addr()));
        let first = e
            .call(
                0x0098_0700,
                &args![data, i32::from_ne_bytes(index.to_ne_bytes())],
            )
            .u32();
        if first != 0 {
            keep_first = true;
            let state = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_STATE).addr()));
            engine_core::typed_call!(
                super::FAMILY,
                0x009a_0650,
                super::operations::combatstate_update_p_combat_location(
                    e,
                    crate::word_as(state),
                    crate::word_as(first)
                )
            );
            let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_PLANNER_DATA).addr()));
            let second = e
                .call(
                    0x0098_0720,
                    &args![data, i32::from_ne_bytes(index.to_ne_bytes())],
                )
                .u32();
            if second != 0 {
                keep_second = true;
                let state = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_STATE).addr()));
                engine_core::typed_call!(
                    super::FAMILY,
                    0x009a_0370,
                    super::operations::combatstate_clear(
                        e,
                        crate::word_as(state),
                        crate::word_as(second)
                    )
                );
            }
            let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_PLANNER_DATA).addr()));
            engine_core::typed_call!(
                super::FAMILY,
                0x0098_0740,
                combatcontroller_clear_stride(
                    e,
                    crate::word_as(data),
                    crate::word_as(i32::from_ne_bytes(index.to_ne_bytes()))
                )
            );
        } else {
            let state = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_STATE).addr()));
            let current = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0077_8970,
                crate::interface::fields::hudmainmenu_read_u32_at_18c(e, crate::word_as(state))
            );
            if (current != 0)
                && (engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0082_5c00,
                    crate::scene::frame::word_at_14(e, crate::word_as(current))
                ) == index)
            {
                keep_first = true;
            }
            let state = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_STATE).addr()));
            let cover = engine_core::typed_call!(
                super::FAMILY,
                0x0097_b050,
                super::fields::combatactions_read_u32_at_e4(e, crate::word_as(state))
            );
            if (cover != 0) && (e.mem.u32(cover.wrapping_add(STEP)) == index) {
                keep_second = true;
            }
        }
    }
    if !keep_first {
        let state = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_STATE).addr()));
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_0680,
            super::lifecycle::combatstate_update_operator_delete(e, crate::word_as(state))
        );
    }
    let state = Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_STATE).addr()));
    if keep_second {
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_0770,
            super::lifecycle::combatcontroller_reserve_cover_location(e, crate::word_as(state))
        );
    } else {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_03d0,
            crate::ai::combat_decisions::combat_state_clear_cover_location(
                e,
                crate::word_as(state),
                crate::word_as(0u32)
            )
        );
    }
}

// Typed from 00980700
pub fn combatcontroller_get_stride(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const STRIDE: u32 = 4;
    const STEP: u32 = 8;
    let offset =
        ((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)).wrapping_add(STEP);
    e.mem.u32(this.addr().wrapping_add(offset))
}

// Typed from 00980720
pub fn combatcontroller_get_stride_2(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x60;
    let offset =
        ((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)).wrapping_add(STEP);
    e.mem.u32(this.addr().wrapping_add(offset))
}

// Typed from 00980740
pub fn combatcontroller_clear_stride(e: &mut Engine, this: Ptr, index: i32) {
    const STRIDE: u32 = 4;
    const STEP: u32 = 8;
    const STEP_2: u32 = 0x60;
    let scaled = (u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE);
    e.mem
        .set_u32(this.addr().wrapping_add(scaled.wrapping_add(STEP)), 0);
    e.mem
        .set_u32(this.addr().wrapping_add(scaled.wrapping_add(STEP_2)), 0);
}

// Typed from 00981340
pub fn combatcontroller_update_operator_delete(e: &mut Engine, this: Ptr, index: u32) {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x190;
    let slot = this
        .addr()
        .wrapping_add(index.wrapping_mul(STRIDE))
        .wrapping_add(STEP);
    let block = e.mem.u32(slot);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(block))
    );
    e.mem.set_u32(slot, 0);
}

// Typed from 00981720
pub fn combat_controller_clear_look_at_target(e: &mut Engine, this: Ptr, index: u8) {
    const STEP: u32 = 0x140;
    e.mem.set_u8(
        this.addr()
            .wrapping_add(u32::from(index))
            .wrapping_add(STEP),
        0,
    );
}

// Typed from 0098f690
pub fn bs_simple_array_combat_target_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_ed60,
            super::lifecycle::combatgroup_destruct_2(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 0098f6c0
pub fn bs_simple_array_combat_member_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_f020,
            super::lifecycle::combatgroup_destruct_3(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 0098f6f0
pub fn bs_simple_array_combat_search_location_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_f2d0,
            super::lifecycle::combatgroup_destruct_4(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 0098f720
pub fn bs_simple_array_combat_search_door_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_f4f0,
            super::lifecycle::combatgroup_destruct_5(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 0098f750
pub fn bs_simple_array_combat_group_cluster_pointer_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_f540,
            super::lifecycle::combatgroup_destruct_6(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 0098f780
pub fn bs_simple_array_group_member_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x0098_f560,
            super::lifecycle::combatgroup_destruct_7(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 00992480
pub fn combatmanager_invoke_slot(e: &mut Engine, this: Ptr, actor: Ptr, other: Ptr) {
    const SLOT: u32 = 0x22c;
    const LIMIT: u32 = 0x18;
    const SLOT_2: u32 = 0x40c;
    if actor == other {
        return;
    }
    let process = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, actor)
    );
    let mut object = e.vcall(process, SLOT, &args![]).u32();
    if (object == 0)
        || (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(object))
        ))
        .u32()
            != LIMIT)
    {
        e.vcall(actor.addr(), SLOT_2, &args![]);
        object = e.vcall(process, SLOT, &args![]).u32();
    }
    if (object != 0)
        && (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(object))
        ))
        .u32()
            == LIMIT)
    {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009f_8330,
            crate::ai::combat_procedures::spectatorpackage_invoke_threat_info_list(
                e,
                crate::word_as(object),
                crate::word_as(other)
            )
        );
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0099_29e0,
        super::combat_groups::combatmanager_invoke_frame_bytes(
            e,
            crate::word_as(this),
            crate::word_as(actor)
        )
    );
}

// Typed from 009947f0
pub fn query_resolve_value(e: &mut Engine, this: Ptr, value: i32, fallback: i32) -> i32 {
    let mut value = value;
    if value == (-1) {
        value = fallback;
    }
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0099_4830,
        crate::ai::run_009942d0::fn_00994830(e, crate::word_as(value))
    ) {
        value = engine_core::typed_call!(
            super::FAMILY,
            0x0098_4470,
            super::factories::indexed_state(e, this, value as u32)
        ) as i32;
    }
    value
}

// Typed from 009948b0
pub fn combatplanner_get_stride(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STRIDE: u32 = 4;
    let base = e.mem.u32(this.addr());
    let element = e.mem.u32(base.wrapping_add(index.wrapping_mul(STRIDE)));
    e.mem.u32(element)
}

// Typed from 009948d0
pub fn combatplanner_get_stride_2(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0xc;
    let base = e.mem.u32(this.addr());
    let element = e.mem.u32(base.wrapping_add(index.wrapping_mul(STRIDE)));
    e.mem.u32(element.wrapping_add(STEP))
}

// Typed from 00994ea0
pub fn initialize_offset(e: &mut Engine, this: Ptr, state: u32, parent: u32) {
    const FIELD_DC: u32 = 0xdc;
    const STRIDE: u32 = 8;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_60: u32 = 0x60;
    let p = this.addr();
    let count = e.mem.u32(p + FIELD_DC);
    e.mem
        .set_u32(p.wrapping_add(count.wrapping_mul(STRIDE)) + FIELD_5C, state);
    let count = e.mem.u32(p + FIELD_DC);
    e.mem.set_u32(
        p.wrapping_add(count.wrapping_mul(STRIDE)) + FIELD_60,
        parent,
    );
    let count = e.mem.u32(p + FIELD_DC);
    e.mem.set_u32(p + FIELD_DC, count.wrapping_add(1));
}

// Typed from 00995980
pub fn combatplanner_update_stride(e: &mut Engine, this: Ptr, index: u32, word: u32, value: f32) {
    const STRIDE: u32 = 4;
    const STEP: u32 = 8;
    const STEP_2: u32 = 0xb8;
    const STEP_3: u32 = 4;
    let me = this.addr();
    let offset = index.wrapping_mul(STRIDE);
    e.mem
        .set_u32(me.wrapping_add(offset).wrapping_add(STEP), word);
    e.mem.set_u32(
        me.wrapping_add(offset).wrapping_add(STEP_2),
        engine_core::x87::x87_quiet_bits(value.to_bits()),
    );
    let object = e.mem.u32(me.wrapping_add(STEP_3));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0053_7e90,
        crate::save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
            e,
            crate::word_as(object),
            crate::word_as(index)
        )
    );
}

// Typed from 009959c0
pub fn combatplanner_update_stride_2(e: &mut Engine, this: Ptr, index: u32, word: u32) {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x60;
    const STEP_2: u32 = 4;
    let me = this.addr();
    e.mem.set_u32(
        me.wrapping_add(index.wrapping_mul(STRIDE))
            .wrapping_add(STEP),
        word,
    );
    let object = e.mem.u32(me.wrapping_add(STEP_2));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0053_7e90,
        crate::save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
            e,
            crate::word_as(object),
            crate::word_as(index)
        )
    );
}

// Typed from 009964c0
pub fn combatplanner_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const SCRAP_ARRAY_VTABLE: u32 = 0x0108_dc6c;
    const STEP: u32 = 0x10;
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_6ba0,
            super::lifecycle::combatplanner_construct_3(e, crate::word_as(this))
        );
        e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
        let manager = engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1020,
            crate::draw_f::memory::memory_manager(e)
        )
        .addr();
        let heap = e.call(0x00aa_42e0, &args![manager]).u32();
        e.mem.set_u32(this.addr().wrapping_add(STEP), heap);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_3eb0,
            crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
        );
        this
    }
}

// Typed from 00996560
pub fn bs_simple_array_destruct(e: &mut Engine, this: Ptr) {
    const SCRAP_ARRAY_VTABLE: u32 = 0x0108_dc6c;
    {
        e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_6540,
            super::lifecycle::bs_simple_array_destruct_5(e, crate::word_as(this))
        );
    };
}

// Typed from 009965c0
pub fn combatplanner_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const SCRAP_ARRAY_VTABLE: u32 = 0x0108_dc94;
    const STEP: u32 = 0x10;
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_6bd0,
            super::lifecycle::combatplanner_construct_4(e, crate::word_as(this))
        );
        e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
        let manager = engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1020,
            crate::draw_f::memory::memory_manager(e)
        )
        .addr();
        let heap = e.call(0x00aa_42e0, &args![manager]).u32();
        e.mem.set_u32(this.addr().wrapping_add(STEP), heap);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_3eb0,
            crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
        );
        this
    }
}

// Typed from 00996660
pub fn bs_simple_array_destruct_2(e: &mut Engine, this: Ptr) {
    const SCRAP_ARRAY_VTABLE: u32 = 0x0108_dc94;
    {
        e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_6640,
            super::lifecycle::bs_simple_array_destruct_6(e, crate::word_as(this))
        );
    };
}

// Typed from 00996710
pub fn bs_simple_array_combat_plan_node_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_6540,
            super::lifecycle::bs_simple_array_destruct_5(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 00996740
pub fn bs_scrap_array_combat_plan_node_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_6560,
            bs_simple_array_destruct(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 00996770
pub fn bs_simple_array_combat_plan_link_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_6640,
            super::lifecycle::bs_simple_array_destruct_6(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 009967a0
pub fn bs_scrap_array_combat_plan_link_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_6660,
            bs_simple_array_destruct_2(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 009967d0
pub fn bs_simple_array_a_star_node_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_66f0,
            super::lifecycle::bs_simple_array_destruct_7(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 00996c00
pub fn combatplanner_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const SCRAP_ARRAY_VTABLE: u32 = 0x0108_dcd0;
    const STEP: u32 = 0x10;
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_6db0,
            super::lifecycle::combatplanner_construct_5(e, crate::word_as(this))
        );
        e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
        let manager = engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1020,
            crate::draw_f::memory::memory_manager(e)
        )
        .addr();
        let heap = e.call(0x00aa_42e0, &args![manager]).u32();
        e.mem.set_u32(this.addr().wrapping_add(STEP), heap);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006b_3eb0,
            crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
        );
        this
    }
}

// Typed from 00996c80
pub fn bs_simple_array_destruct_3(e: &mut Engine, this: Ptr) {
    const SCRAP_ARRAY_VTABLE: u32 = 0x0108_dcd0;
    {
        e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_66f0,
            super::lifecycle::bs_simple_array_destruct_7(e, crate::word_as(this))
        );
    };
}

// Typed from 00996d80
pub fn bs_scrap_array_a_star_node_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_6c80,
            bs_simple_array_destruct_3(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 00997cb0
pub fn combatstate_invoke_in_order(e: &mut Engine, this: Ptr) {
    let attacker = component_attacker(e, this);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        super::FAMILY,
        0x0093_1850,
        super::mobile_object::current_process_type(e, crate::word_as(attacker))
    ))
    .u32()
        == 0
    {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0099_7cf0,
            crate::ai::combatstate::fn_00997cf0(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0099_8a50,
            crate::ai::combatstate::fn_00998a50(e, crate::word_as(this))
        );
    } else {
        engine_core::typed_call!(
            super::FAMILY,
            0x0099_9160,
            combatstate_invoke_controller_group(e, crate::word_as(this))
        );
    }
}

// Typed from 00999160
pub fn combatstate_invoke_controller_group(e: &mut Engine, this: Ptr) {
    const P_COMBAT_CONTROLLER: u32 = 0x1c4;
    const ARGUMENT: u32 = 0x6c;
    const ARGUMENT_2: u32 = 0x94;
    const ARGUMENT_3: u32 = 0x70;
    const ARGUMENT_4: u32 = 0x71;
    const B_INVENTORY_DIRTY: u32 = 0x77;
    let attacker = component_attacker(e, this);
    let target = component_target(e, this);
    if target != 0 {
        let controller = e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr());
        let group = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_b070,
            crate::forms::bgs_explosion::word_at_80(e, crate::word_as(controller))
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0098_87b0,
            crate::ai::run_00988750::fn_009887b0(
                e,
                crate::word_as(group),
                crate::word_as(attacker),
                crate::word_as(target),
                crate::word_as(this.addr().wrapping_add(ARGUMENT)),
                crate::word_as(this.addr().wrapping_add(ARGUMENT_2)),
                crate::word_as(this.addr().wrapping_add(ARGUMENT_3)),
                crate::word_as(this.addr().wrapping_add(ARGUMENT_4))
            )
        );
    }
    if e.mem.u8(this.byte_add(B_INVENTORY_DIRTY).addr()) != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0099_93c0,
            crate::ai::combatstate::fn_009993c0(e, crate::word_as(this))
        );
    }
    component_update_strength_and_threat_ratio(e, this);
}

// Typed from 0099a360
pub fn combatstate_test_p_last_target(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    reference: u32,
) -> bool {
    const P_LAST_TARGET: u32 = 0x1c0;
    const I_TARGET_DETECTION_LEVEL: u32 = 0x6c;
    const P_COMBAT_CONTROLLER: u32 = 0x1c4;
    const SLOT: u32 = 0x34;
    const LIMIT: u32 = 7;
    if reference != e.mem.u32(this.byte_add(P_LAST_TARGET).addr()) {
        return true;
    }
    let mut result = true;
    if e.mem.i32(this.byte_add(I_TARGET_DETECTION_LEVEL).addr()) > 0 {
        let controller = e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr());
        let space = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(controller))
        );
        if ((space != 0) && (e.vcall(space, SLOT, &args![]).u32() == LIMIT))
            && engine_core::typed_call!(
                super::FAMILY,
                0x0099_a3e0,
                super::methods::combatstate_get_step(e, crate::word_as(space))
            )
        {
            result = false;
        }
    }
    result
}

// Typed from 009a0510
pub fn combat_cover_map_reserve_cover_location(e: &mut Engine, this: Ptr, second: u32) {
    const FIELD_1C4: u32 = 0x1c4;
    if (second == 0)
        || (engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_c960,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_1(e, crate::word_as(second))
        ) != 0)
    {
        return;
    }
    let owner = e.mem.u32(this.addr() + FIELD_1C4);
    let map = component_cover_map(e);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_3280,
        crate::ai::combat_behavior::combatcovermap_update_lock_for_write(
            e,
            crate::word_as(map),
            crate::word_as(owner),
            crate::word_as(second)
        )
    );
}

// Typed from 009a0560
pub fn combatcovermap_test_reserve_test(e: &mut Engine, this: Ptr, second: u32) -> bool {
    const FIELD_1C4: u32 = 0x1c4;
    if (second == 0)
        || (engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_c960,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_1(e, crate::word_as(second))
        ) != 0)
    {
        return true;
    }
    let owner = e.mem.u32(this.addr() + FIELD_1C4);
    let map = component_cover_map(e);
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0098_3420,
        crate::ai::combat_behavior::combatcovermap_test_lock_for_write(
            e,
            crate::word_as(map),
            crate::word_as(owner),
            crate::word_as(second)
        )
    ))
    .bool()
}

// Typed from 009a05b0
pub fn combat_cover_map_unreserve_cover_location(e: &mut Engine, this: Ptr, second: u32) {
    const FIELD_1C4: u32 = 0x1c4;
    if (second == 0)
        || (!(engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_c960,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_1(e, crate::word_as(second))
        ) != 0))
    {
        return;
    }
    let owner = e.mem.u32(this.addr() + FIELD_1C4);
    let map = component_cover_map(e);
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_3520,
        super::cover::release_slots(e, map, owner, second)
    );
}

// Typed from 009a0a80
pub fn combatstate_test_p_combat_controller(e: &mut Engine, this: Ptr) -> bool {
    const P_COMBAT_CONTROLLER: u32 = 0x1c4;
    const P_LOCATION_TARGET: u32 = 0xc4;
    const LIMIT: u8 = 2;
    let target = component_target(e, this);
    if target != 0 {
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0097_ee90,
            crate::ai::run_0097ee60::fn_0097ee90(e, crate::word_as(this))
        ) {
            return true;
        }
        let controller = e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr());
        if engine_core::typed_call!(
            super::FAMILY,
            0x0098_1420,
            super::methods::combatcontroller_test_p_combat_group(e, crate::word_as(controller))
        ) {
            return true;
        }
    }
    ((target == 0) && (e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr()) != 0))
        && (e
            .mem
            .u8((Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOCATION_TARGET).addr()))).addr())
            == LIMIT)
}

// Typed from 009a2cc0
pub fn combatstate_update_offset(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const FIELD_10: u32 = 0x10;
    component_resolve_reference_at(e, this.addr() + FIELD_10);
}

// Typed from 009a3220
pub fn combatstate_update_offset_2(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const FIELD_4: u32 = 4;
    component_resolve_reference_at(e, this.addr() + FIELD_4);
}

// Typed from 009a3850
pub fn bs_simple_array_tes_object_weap_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_3410,
            super::lifecycle::bs_simple_array_destruct_8(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 009a3880
pub fn bs_simple_array_unreachable_cover_location_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_3460,
            super::lifecycle::bs_simple_array_destruct_9(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 009a38b0
pub fn bs_simple_array_unreachable_location_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_35f0,
            super::lifecycle::bs_simple_array_destruct_10(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 009a38e0
pub fn bs_simple_array_weapon_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_3810,
            super::lifecycle::bs_simple_array_destruct_11(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 009a39f0
pub fn combatstate_update_argument(e: &mut Engine, this: Ptr, reserve: u32, size: u32) {
    const P_BUFFER: u32 = 4;
    const I_SIZE: u32 = 8;
    const I_RESERVED_SIZE: u32 = 0xc;
    const SLOT: u32 = 4;
    {
        let simple_array_initialize_reserve = reserve;
        e.mem.set_u32(this.byte_add(P_BUFFER).addr(), 0);
        e.mem.set_u32(this.byte_add(I_SIZE).addr(), 0);
        e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), 0);
        let reserve = if size > simple_array_initialize_reserve {
            size
        } else {
            simple_array_initialize_reserve
        };
        if reserve != 0 {
            let buffer = e.vcall(this.addr(), SLOT, &args![reserve]).u32();
            e.mem.set_u32(this.byte_add(P_BUFFER).addr(), buffer);
            e.mem
                .set_u32(this.byte_add(I_RESERVED_SIZE).addr(), reserve);
        }
        if size != 0 {
            let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
            engine_core::typed_call!(
                super::FAMILY,
                0x009a_3950,
                super::combat_groups::invoke_place_block(
                    e,
                    crate::word_as(this),
                    crate::word_as(buffer),
                    crate::word_as(size)
                )
            );
            e.mem.set_u32(this.byte_add(I_SIZE).addr(), size);
        }
    };
}

// Typed from 009a3bc0
pub fn combatstate_update_argument_2(e: &mut Engine, this: Ptr, reserve: u32, size: u32) {
    const P_BUFFER: u32 = 4;
    const I_SIZE: u32 = 8;
    const I_RESERVED_SIZE: u32 = 0xc;
    const SLOT: u32 = 4;
    {
        let simple_array_initialize_reserve = reserve;
        e.mem.set_u32(this.byte_add(P_BUFFER).addr(), 0);
        e.mem.set_u32(this.byte_add(I_SIZE).addr(), 0);
        e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), 0);
        let reserve = if size > simple_array_initialize_reserve {
            size
        } else {
            simple_array_initialize_reserve
        };
        if reserve != 0 {
            let buffer = e.vcall(this.addr(), SLOT, &args![reserve]).u32();
            e.mem.set_u32(this.byte_add(P_BUFFER).addr(), buffer);
            e.mem
                .set_u32(this.byte_add(I_RESERVED_SIZE).addr(), reserve);
        }
        if size != 0 {
            let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
            engine_core::typed_call!(
                super::FAMILY,
                0x009a_3a80,
                super::combat_groups::invoke_place_block_2(
                    e,
                    crate::word_as(this),
                    crate::word_as(buffer),
                    crate::word_as(size)
                )
            );
            e.mem.set_u32(this.byte_add(I_SIZE).addr(), size);
        }
    };
}

// Typed from 009aa150
pub fn invoke_format_into(e: &mut Engine, this: Ptr, buffer: u32, size: u32, value: u32) {
    const FIELD_4: u32 = 4;
    const NAME_VALUE_FORMAT: u32 = 0x0101_2600;
    let mut value = value;
    if value == u32::MAX {
        value = e.mem.u32(this.addr() + FIELD_4);
    }
    let kind = e.mem.u32(this.addr());
    let value_name = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_a1b0,
        crate::ai::run_009aa120::fn_009aa1b0(e, crate::word_as(kind), crate::word_as(value))
    );
    let state_name = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_a120,
        crate::ai::actor_state::get_stride_3(e, crate::word_as(this))
    );
    e.call(
        0x0040_6d00,
        &args![buffer, size, NAME_VALUE_FORMAT, state_name, value_name],
    );
}

// Typed from 009aad00
pub fn combatworldstate_set_stride(e: &mut Engine, this: Ptr, state: u32, value: u32) {
    const STRIDE: u32 = 4;
    let address = this.addr().wrapping_add(state.wrapping_mul(STRIDE));
    e.mem.set_u32(address, value);
}

// Typed from 009aaff0
pub fn continuous_beam_projectile_construct(e: &mut Engine, this: Ptr, flag: u8) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009b_bc70,
        super::projectile::projectile_ctor(e, crate::word_as(this), u32::from(flag))
    );
    component_finish_construct(e, this);
    this
}

// Typed from 009ab090
#[allow(clippy::too_many_arguments)]
pub fn projectile_construct(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    point_x: u32,
    point_y: u32,
    point_z: u32,
    float_a: f32,
    float_b: f32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x009b_bef0,
        super::projectile::fn_009bbef0(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(third),
            crate::word_as(point_x),
            crate::word_as(point_y),
            crate::word_as(point_z),
            crate::word_as(engine_core::x87::x87_quiet_bits(float_a.to_bits())),
            crate::word_as(engine_core::x87::x87_quiet_bits(float_b.to_bits()))
        )
    );
    component_finish_construct(e, this);
    this
}

// Typed from 009b5720
pub fn hit_data_initialize_hit_data_ov5(
    e: &mut Engine,
    hit: Ptr,
    aggressor: u32,
    target: u32,
    damage: f32,
) {
    const P_TARGET: u32 = 4;
    const P_SOURCE_REF: u32 = 8;
    const F_HEALTH_DAMAGE: u32 = 0x14;
    const F_TOTAL_DAMAGE: u32 = 0x18;
    if hit.is_null() {
        return;
    }
    e.mem.set_u32(hit.addr(), aggressor);
    e.mem.set_u32(hit.byte_add(P_TARGET).addr(), target);
    e.mem.set_u32(hit.byte_add(P_SOURCE_REF).addr(), aggressor);
    let damage = engine_core::x87::x87_quiet_bits(damage.to_bits());
    e.mem.set_u32(hit.byte_add(F_HEALTH_DAMAGE).addr(), damage);
    e.mem.set_u32(hit.byte_add(F_TOTAL_DAMAGE).addr(), damage);
    component_reduce_damage(e, hit, 0);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009b_73d0,
        crate::ai::hitdata::hit_data_determine_outcome(e, crate::word_as(hit))
    );
}

// Typed from 009bb6d0
pub fn muzzleflash_invoke_process_lists_muzzle_flash(e: &mut Engine, reference: Ptr, source: Ptr) {
    const SLOT: u32 = 0x100;
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const SLOT_2: u32 = 0x6b8;
    const SLOT_3: u32 = 0x6c4;
    const SLOT_4: u32 = 0x6b4;
    if reference.is_null() || source.is_null() {
        return;
    }
    if !e.vcall(reference.addr(), SLOT, &args![]).bool() {
        engine_core::typed_call!(
            super::FAMILY,
            0x0097_8740,
            super::process_lists::fn_00978740(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(source),
                crate::word_as(reference)
            )
        );
        return;
    }
    let process = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, reference)
    );
    if process == 0 {
        return;
    }
    let mut matches = false;
    if e.vcall(process, SLOT_2, &args![]).u32() != 0 {
        let flash = e.vcall(process, SLOT_2, &args![]).u32();
        let flash_word = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(flash))
        );
        if flash_word
            == engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(source))
            )
        {
            let flash = e.vcall(process, SLOT_2, &args![]).u32();
            let flash_word = engine_core::typed_call!(
                super::FAMILY,
                0x0096_11e0,
                super::actor_frame::word_at_18(e, crate::word_as(flash))
            );
            matches = flash_word
                == engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0047_6c90,
                    crate::scene::frame::word_at_f8(e, crate::word_as(source))
                );
        }
    }
    if !matches {
        e.vcall(process, SLOT_3, &args![]);
        e.vcall(process, SLOT_4, &args![source, reference]);
    }
    if e.vcall(process, SLOT_2, &args![]).u32() != 0 {
        let flash = e.vcall(process, SLOT_2, &args![]).u32();
        engine_core::typed_call!(
            super::FAMILY,
            0x009b_b690,
            super::actor_step::flash_fire(e, crate::word_as(flash))
        );
    }
}

// Typed from 009c71c0
pub fn vats_get_current_action(e: &mut Engine, this: Ptr) -> u32 {
    if component_list_is_empty(e, this.addr()) {
        0
    } else {
        component_list_item(e, this.addr())
    }
}

// Typed from 009cb830
pub fn combat_procedure_attack_grenade_fired_projectile(
    e: &mut Engine,
    this: Ptr,
    projectile: Ptr,
) {
    const STEP: u32 = 0x30;
    const SETTING: u32 = 0x011c_fb78;
    const STEP_2: u32 = 0x14;
    const STEP_3: u32 = 4;
    let me = this.addr();
    if e.mem.u8(me.wrapping_add(STEP)) != 0 {
        let value = component_setting_float(e, SETTING);
        engine_core::typed_call!(
            super::FAMILY,
            0x0096_6a00,
            super::playercharacter_p3::fn_00966a00(
                e,
                crate::word_as(projectile),
                crate::word_as(value)
            )
        );
    }
    e.mem.set_u8(me.wrapping_add(STEP), 0);
    if e.mem.u8(me.wrapping_add(STEP_2)) != 0 {
        let controller = e.mem.u32(me.wrapping_add(STEP_3));
        let state = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(
                e,
                crate::word_as(controller)
            )
        )
        .addr();
        engine_core::typed_call!(super::FAMILY, 0x009c_b440, super::fields::combatprocedureattackgrenade_write_u8_at_73(e, crate::word_as(Ptr::<()>::new(state)), crate::word_as(1u8)); words Ptr::<()>::new(state), 1u8);
        engine_core::typed_call!(
            super::FAMILY,
            0x009c_aae0,
            super::fields::combatprocedureactivateobject_write_u32_at_8(e, crate::word_as(this))
        );
    }
}

// Typed from 009cef70
pub fn combatprocedureattackmelee_get_stride(e: &mut Engine, this: u32, index: u32) -> f32 {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0xfc;
    let at = this
        .wrapping_add(index.wrapping_mul(STRIDE))
        .wrapping_add(STEP);
    f32::from_bits(engine_core::x87::x87_quiet_bits(e.mem.u32(at)))
}

// Typed from 009cef90
pub fn combatprocedureattackmelee_get_stride_2(e: &mut Engine, this: u32, index: u32) -> f32 {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x110;
    let at = this
        .wrapping_add(index.wrapping_mul(STRIDE))
        .wrapping_add(STEP);
    f32::from_bits(engine_core::x87::x87_quiet_bits(e.mem.u32(at)))
}

// Typed from 009e98d0
pub fn detailedactorpathhandler_get_m_us_size(e: &mut Engine, array: Ptr, index: u32) -> u32 {
    const M_US_SIZE: u32 = 0xa;
    const M_P_BASE: u32 = 4;
    const STRIDE: u32 = 4;
    const M_US_E_SIZE: u32 = 0xc;
    if index >= u32::from(e.mem.u16(array.byte_add(M_US_SIZE).addr())) {
        return 0;
    }
    let slot = e
        .mem
        .u32(array.byte_add(M_P_BASE).addr())
        .wrapping_add(index.wrapping_mul(STRIDE));
    let element = e.mem.u32(slot);
    e.mem.set_u32(slot, 0);
    if element != 0 {
        let used = e.mem.u16(array.byte_add(M_US_E_SIZE).addr());
        e.mem
            .set_u16(array.byte_add(M_US_E_SIZE).addr(), used.wrapping_sub(1));
    }
    let size = e.mem.u16(array.byte_add(M_US_SIZE).addr());
    if index == u32::from(size.wrapping_sub(1)) {
        e.mem
            .set_u16(array.byte_add(M_US_SIZE).addr(), size.wrapping_sub(1));
    }
    element
}

// Typed from 009f2b30
pub fn patrolpackage_release(e: &mut Engine, this: Ptr) {
    const I_CURRENT_REFERENCE: u32 = 0x34;
    let size = component_array_size(e, this);
    let current = e.mem.u32(this.byte_add(I_CURRENT_REFERENCE).addr());
    if current >= size {
        return;
    }
    let reference = component_reference_at(e, this, current);
    let extra = component_extra_data(e, reference);
    if extra != 0 {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f300,
            crate::extra_data::more_setters::set_patrol_ref_in_use(e, crate::word_as(extra), 0u32)
        );
    }
}

// Typed from 009f2d40
pub fn patrol_actor_package_data_get_initial_reference_for_setup(
    e: &mut Engine,
    actor: u32,
    package: u32,
) -> u32 {
    let mut result = 0u32;
    let location = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0055_b980,
        crate::ai_queries::queries::word_at_2c(e, crate::word_as(package))
    );
    if location != 0 {
        let reference = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0067_f390,
            crate::ai_queries::queries::location_reference(e, crate::word_as(location))
        );
        if reference != 0 {
            result = reference;
        }
    }
    if result == 0 {
        let reference = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9b80,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(
                e,
                crate::word_as(actor)
            )
        );
        if reference != 0 {
            result = reference;
        }
    }
    result
}

// Typed from 009f3390
pub fn patrol_actor_package_data_get_current_reference(e: &mut Engine, this: Ptr) -> u32 {
    const I_CURRENT_REFERENCE: u32 = 0x34;
    if component_array_is_empty(e, this) {
        return 0;
    }
    let current = e.mem.u32(this.byte_add(I_CURRENT_REFERENCE).addr());
    component_reference_at(e, this, current)
}

// Typed from 009f3c10
pub fn sand_box_actor_package_data_move_to_next_location(e: &mut Engine, this: Ptr) -> bool {
    const LOCATION: u32 = 0x10;
    const NEXT_TIME_TO_CHANGE_LOCATIONS: u32 = 0x1c;
    let base = this.addr();
    if e.mem.u32(base + LOCATION) == 0 {
        return false;
    }
    if e.mem.u32(base + NEXT_TIME_TO_CHANGE_LOCATIONS) == u32::MAX {
        return false;
    }
    let time = component_now(e);
    if time <= e.mem.u32(base + NEXT_TIME_TO_CHANGE_LOCATIONS) {
        return false;
    }
    let reference = e.mem.u32(base + LOCATION);
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    let next = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_e410,
        crate::extra_data::links::linked_ref(e, crate::word_as(list))
    );
    if (next == 0) || (next == e.mem.u32(base + LOCATION)) {
        return false;
    }
    e.mem.set_u32(base + LOCATION, next);
    e.mem
        .set_u32(base + NEXT_TIME_TO_CHANGE_LOCATIONS, u32::MAX);
    true
}

// Typed from 009f65f0
pub fn sandboxpackage_update_choice_array_construct_items(
    e: &mut Engine,
    this: Ptr,
    alloc_size: u32,
    size: u32,
) {
    const ARRAY_BUFFER: u32 = 4;
    const ARRAY_SIZE: u32 = 8;
    const ARRAY_ALLOC_SIZE: u32 = 0xc;
    const SLOT: u32 = 4;
    let base = this.addr();
    e.mem.set_u32(base + ARRAY_BUFFER, 0);
    e.mem.set_u32(base + ARRAY_SIZE, 0);
    e.mem.set_u32(base + ARRAY_ALLOC_SIZE, 0);
    let mut alloc_size = alloc_size;
    if size > alloc_size {
        alloc_size = size;
    }
    if alloc_size > 0 {
        let buffer = e.vcall(base, SLOT, &args![alloc_size]).u32();
        e.mem.set_u32(base + ARRAY_BUFFER, buffer);
        e.mem.set_u32(base + ARRAY_ALLOC_SIZE, alloc_size);
    }
    if size > 0 {
        let buffer = e.mem.u32(base + ARRAY_BUFFER);
        engine_core::typed_call!(
            super::FAMILY,
            0x009f_6460,
            super::combat_groups::construct_5(
                e,
                crate::word_as(this),
                crate::word_as(buffer),
                crate::word_as(size)
            )
        );
        e.mem.set_u32(base + ARRAY_SIZE, size);
    }
}

// Typed from 009f90f0
pub fn spectatorpackage_update_threats_construct(
    e: &mut Engine,
    this: Ptr,
    alloc_size: u32,
    size: u32,
) {
    const ARRAY_BUFFER: u32 = 4;
    const ARRAY_SIZE: u32 = 8;
    const ARRAY_ALLOC_SIZE: u32 = 0xc;
    const SLOT: u32 = 4;
    let base = this.addr();
    e.mem.set_u32(base + ARRAY_BUFFER, 0);
    e.mem.set_u32(base + ARRAY_SIZE, 0);
    e.mem.set_u32(base + ARRAY_ALLOC_SIZE, 0);
    let mut alloc_size = alloc_size;
    if size > alloc_size {
        alloc_size = size;
    }
    if alloc_size > 0 {
        let buffer = e.vcall(base, SLOT, &args![alloc_size]).u32();
        e.mem.set_u32(base + ARRAY_BUFFER, buffer);
        e.mem.set_u32(base + ARRAY_ALLOC_SIZE, alloc_size);
    }
    if size > 0 {
        let buffer = e.mem.u32(base + ARRAY_BUFFER);
        engine_core::typed_call!(
            super::FAMILY,
            0x009f_8de0,
            super::combat_groups::invoke_placement_new_3(
                e,
                crate::word_as(this),
                crate::word_as(buffer),
                crate::word_as(size)
            )
        );
        e.mem.set_u32(base + ARRAY_SIZE, size);
    }
}

// Typed from 009f9500
pub fn trespasspackage_query_tes_package_save_size(e: &mut Engine, this: Ptr) -> u16 {
    const STEP: u16 = 0xc;
    const LIMIT: u8 = 0x6c;
    const STEP_2: u16 = 4;
    const STEP_3: u16 = 8;
    let base = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_8fd0,
        crate::forms::package_save::save_size(e, crate::word_as(this))
    );
    let mut size = base.wrapping_add(STEP);
    if component_save_version(e) >= LIMIT {
        size = size.wrapping_add(STEP_2).wrapping_add(STEP_2);
    }
    size.wrapping_add(STEP_3)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007c_b2e0, hitdata_update_array_reserve_slot(Ptr, Ptr) -> u32),
        entry!(0x0084_44d0, destruct(Ptr)),
        entry!(0x0084_4660, destruct_2(Ptr)),
        entry!(
            0x008c_8a70,
            actor_update_task_data_handle_mob_message(Ptr, Ptr)
        ),
        entry!(
            0x008c_9110,
            actors_script_task_data_handle_mob_message(Ptr, Ptr)
        ),
        entry!(0x008d_7220, actor_update_type_actor(Ptr)),
        entry!(0x008d_7340, tes_object_refr_update_offset(Ptr)),
        entry!(0x008d_7420, highprocess_update_base_load(Ptr, Ptr)),
        entry!(0x008d_74a0, highprocess_update_offset(Ptr)),
        entry!(
            0x008d_af20,
            high_process_post_anim_free_up_special_idle(Ptr, Ptr)
        ),
        entry!(0x008e_e370, high_process_is_actor_inside_ambush_area(Ptr, Ptr, Ptr) -> bool),
        entry!(0x008f_3550, highprocess_get_slot(Ptr, Ptr, f32) -> bool),
        entry!(0x008f_3600, highprocess_get_slot_2(Ptr, Ptr, f32) -> bool),
        entry!(0x008f_68a0, high_process_get_last_time_detected(Ptr, u32, u32) -> f32),
        entry!(0x008f_68f0, high_process_get_360_line_sighton_actor(Ptr, u32, u32, u32) -> u8),
        entry!(0x008f_6990, high_process_get_detection_actor(Ptr, u32, u32) -> i32),
        entry!(0x008f_6ef0, high_process_get_emotions_dispostion(Ptr, u32, u32) -> u32),
        entry!(
            0x008f_9180,
            high_process_clean_up_after_process_use_weapon(Ptr, Ptr)
        ),
        entry!(0x0090_02f0, high_process_get_actor_float_value(Ptr, u32, u32, u32) -> f32),
        entry!(0x0090_03e0, highprocess_get_stride(Ptr, u32) -> f32),
        entry!(0x0090_0400, highprocess_get_stride_2(Ptr, u32) -> u8),
        entry!(
            0x0090_0780,
            high_process_set_cached_actor_value_out_of_date(Ptr, u32)
        ),
        entry!(0x0090_3a80, high_process_start_new_package(Ptr, Ptr, Ptr)),
        entry!(0x0090_3bf0, high_process_change_package(Ptr, Ptr, Ptr) -> u32),
        entry!(0x0090_3d10, high_process_package_done(Ptr, Ptr, Ptr)),
        entry!(0x0090_3f50, high_process_remove_detection_event(Ptr)),
        entry!(0x0090_5250, high_process_set_path_look_at_target(Ptr, Ptr)),
        entry!(0x0092_0fd0, middle_high_process_should_disable_char_controller(Ptr, u32, u32) -> bool),
        entry!(0x0092_69f0, middlehighprocess_test_argument(u32) -> bool),
        entry!(0x0092_b9c0, middle_high_process_get_damage_node(Ptr, u32) -> u32),
        entry!(0x0093_ae40, playercharacter_invoke_in_order(Ptr, u32, f32)),
        entry!(
            0x0093_cce0,
            player_character_position_player_exterior(Ptr, f32, f32, f32, f32, f32, f32, Ptr, bool)
        ),
        entry!(0x0094_eb40, playercharacter_set3_d(Ptr, Ptr, u8)),
        entry!(
            0x0095_3d80,
            player_character_initiate_sit_sleep_package(Ptr, u32)
        ),
        entry!(0x0095_3ee0, player_character_initiate_get_up_package(Ptr)),
        entry!(0x0096_24d0, playercharacter_invoke_add_44_to_address(Ptr)),
        entry!(0x0097_8fd0, beam_projectile_construct(Ptr, u32) -> Ptr),
        entry!(0x0097_9070, beam_projectile_construct_2(Ptr, u32, u32, u32, u32, u32, u32, f32, f32) -> Ptr),
        entry!(0x0097_ac90, combataction_get_stride(Ptr, u32) -> f32),
        entry!(0x0097_b840, combat_action_attack_grenade_flush_target_can_execute(Ptr, u32, u32, u32) -> bool),
        entry!(0x0097_bd00, combatactions_get_stride(Ptr, u32) -> f32),
        entry!(0x0097_beb0, combatactions_test_find_combat_location(u32, u32, u32) -> bool),
        entry!(0x0097_c150, combatactions_get_stride_2(Ptr, u32) -> u32),
        entry!(
            0x0097_ccf0,
            combat_action_ignore_blocked_target_execute(Ptr, u32, u32)
        ),
        entry!(0x0097_cfc0, combatactions_get_stride_3(Ptr, u32) -> u32),
        entry!(0x0097_d110, combatactions_get_stride_4(Ptr, u32) -> u32),
        entry!(0x0098_00e0, combatcontroller_test_in_order(Ptr, u32, Ptr) -> bool),
        entry!(0x0098_05b0, combatcontroller_invoke_p_combat_plan(Ptr)),
        entry!(0x0098_0700, combatcontroller_get_stride(Ptr, i32) -> u32),
        entry!(0x0098_0720, combatcontroller_get_stride_2(Ptr, i32) -> u32),
        entry!(0x0098_0740, combatcontroller_clear_stride(Ptr, i32)),
        entry!(
            0x0098_1340,
            combatcontroller_update_operator_delete(Ptr, u32)
        ),
        entry!(0x0098_1720, combat_controller_clear_look_at_target(Ptr, u8)),
        entry!(0x0098_f690, bs_simple_array_combat_target_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_f6c0, bs_simple_array_combat_member_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_f6f0, bs_simple_array_combat_search_location_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_f720, bs_simple_array_combat_search_door_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_f750, bs_simple_array_combat_group_cluster_pointer_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0098_f780, bs_simple_array_group_member_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0099_2480, combatmanager_invoke_slot(Ptr, Ptr, Ptr)),
        entry!(0x0099_47f0, query_resolve_value(Ptr, i32, i32) -> i32),
        entry!(0x0099_48b0, combatplanner_get_stride(Ptr, u32) -> u32),
        entry!(0x0099_48d0, combatplanner_get_stride_2(Ptr, u32) -> u32),
        entry!(0x0099_4ea0, initialize_offset(Ptr, u32, u32)),
        entry!(0x0099_5980, combatplanner_update_stride(Ptr, u32, u32, f32)),
        entry!(0x0099_59c0, combatplanner_update_stride_2(Ptr, u32, u32)),
        entry!(0x0099_64c0, combatplanner_construct(Ptr) -> Ptr),
        entry!(0x0099_6560, bs_simple_array_destruct(Ptr)),
        entry!(0x0099_65c0, combatplanner_construct_2(Ptr) -> Ptr),
        entry!(0x0099_6660, bs_simple_array_destruct_2(Ptr)),
        entry!(0x0099_6710, bs_simple_array_combat_plan_node_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0099_6740, bs_scrap_array_combat_plan_node_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0099_6770, bs_simple_array_combat_plan_link_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0099_67a0, bs_scrap_array_combat_plan_link_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0099_67d0, bs_simple_array_a_star_node_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0099_6c00, combatplanner_construct_3(Ptr) -> Ptr),
        entry!(0x0099_6c80, bs_simple_array_destruct_3(Ptr)),
        entry!(0x0099_6d80, bs_scrap_array_a_star_node_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0099_7cb0, combatstate_invoke_in_order(Ptr)),
        entry!(0x0099_9160, combatstate_invoke_controller_group(Ptr)),
        entry!(0x0099_a360, combatstate_test_p_last_target(Ptr, u32, u32) -> bool),
        entry!(
            0x009a_0510,
            combat_cover_map_reserve_cover_location(Ptr, u32)
        ),
        entry!(0x009a_0560, combatcovermap_test_reserve_test(Ptr, u32) -> bool),
        entry!(
            0x009a_05b0,
            combat_cover_map_unreserve_cover_location(Ptr, u32)
        ),
        entry!(0x009a_0a80, combatstate_test_p_combat_controller(Ptr) -> bool),
        entry!(0x009a_2cc0, combatstate_update_offset(Ptr, u32)),
        entry!(0x009a_3220, combatstate_update_offset_2(Ptr, u32)),
        entry!(0x009a_3850, bs_simple_array_tes_object_weap_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009a_3880, bs_simple_array_unreachable_cover_location_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009a_38b0, bs_simple_array_unreachable_location_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009a_38e0, bs_simple_array_weapon_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x009a_39f0, combatstate_update_argument(Ptr, u32, u32)),
        entry!(0x009a_3bc0, combatstate_update_argument_2(Ptr, u32, u32)),
        entry!(0x009a_a150, invoke_format_into(Ptr, u32, u32, u32)),
        entry!(0x009a_ad00, combatworldstate_set_stride(Ptr, u32, u32)),
        entry!(0x009a_aff0, continuous_beam_projectile_construct(Ptr, u8) -> Ptr),
        entry!(0x009a_b090, projectile_construct(Ptr, u32, u32, u32, u32, u32, u32, f32, f32) -> Ptr),
        entry!(
            0x009b_5720,
            hit_data_initialize_hit_data_ov5(Ptr, u32, u32, f32)
        ),
        entry!(
            0x009b_b6d0,
            muzzleflash_invoke_process_lists_muzzle_flash(Ptr, Ptr)
        ),
        entry!(0x009c_71c0, vats_get_current_action(Ptr) -> u32),
        entry!(
            0x009c_b830,
            combat_procedure_attack_grenade_fired_projectile(Ptr, Ptr)
        ),
        entry!(0x009c_ef70, combatprocedureattackmelee_get_stride(u32, u32) -> f32),
        entry!(0x009c_ef90, combatprocedureattackmelee_get_stride_2(u32, u32) -> f32),
        entry!(0x009e_98d0, detailedactorpathhandler_get_m_us_size(Ptr, u32) -> u32),
        entry!(0x009f_2b30, patrolpackage_release(Ptr)),
        entry!(0x009f_2d40, patrol_actor_package_data_get_initial_reference_for_setup(u32, u32) -> u32),
        entry!(0x009f_3390, patrol_actor_package_data_get_current_reference(Ptr) -> u32),
        entry!(0x009f_3c10, sand_box_actor_package_data_move_to_next_location(Ptr) -> bool),
        entry!(
            0x009f_65f0,
            sandboxpackage_update_choice_array_construct_items(Ptr, u32, u32)
        ),
        entry!(
            0x009f_90f0,
            spectatorpackage_update_threats_construct(Ptr, u32, u32)
        ),
        entry!(0x009f_9500, trespasspackage_query_tes_package_save_size(Ptr) -> u16),
    ]
}
