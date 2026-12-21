use super::components::{
    component_array_is_empty, component_array_size, component_controller_state_flags,
    component_extra_data, component_list_item, component_operator_delete_block,
    component_reference_at, component_target,
};
use engine_core::x87::x87_step;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

pub(super) fn component_path_node_count(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_C: u32 = 0xc;
    let path = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_C)
    );
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_4320,
        crate::scripts::conditions_p2::fn_005a4320(e, crate::word_as(path))
    )
}

pub(super) fn component_threat_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const THREAT_INFO_LIST: u32 = 0xa0;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_8a80,
        crate::dispatch::forward::spectatorpackage_forward(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + THREAT_INFO_LIST)),
            crate::word_as(index)
        )
    )
    .addr()
}

fn component_kind_entry(e: &mut Engine, this: Ptr) -> u32 {
    const KIND_TABLE: u32 = 0x011a_4280;
    const KIND_ENTRY_SIZE: u32 = 0xc;
    let kind = crate::forms::unplaced_a_005::read_word_24(e, this);
    KIND_TABLE.wrapping_add(kind.wrapping_mul(KIND_ENTRY_SIZE))
}

fn component_copy_actor_position(e: &mut Engine, this: Ptr, out: u32) {
    const P_ACTOR: u32 = 4;
    const SLOT: u32 = 0x1f4;
    const WORD_COUNT: u32 = 3;
    let actor = e.mem.u32(this.byte_add(P_ACTOR).addr());
    let position = e.vcall(actor, SLOT, &args![]).u32();
    crate::dispatch::copy_words(e, position, out, WORD_COUNT);
}

fn component_cast(e: &mut Engine, form: u32, target: u32) -> u32 {
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TES_FORM_TYPE),
            crate::word_as(target),
            0u32
        )
    )
}

// Typed from 006f23d0
pub fn bs_simple_array_update_append(e: &mut Engine, this: Ptr, index: u32, item: u32) {
    const I_SIZE: u32 = 8;
    const SLOT: u32 = 4;
    const P_BUFFER: u32 = 4;
    const STRIDE: u32 = 4;
    const STEP: u32 = 4;
    const I_RESERVED_SIZE: u32 = 0xc;
    let array = this.addr();
    if index == e.mem.u32(this.byte_add(I_SIZE).addr()) {
        engine_core::typed_call!(
            super::FAMILY,
            0x007c_b2e0,
            super::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(array),
                crate::word_as(item)
            )
        );
        return;
    }
    if engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0043_8b90,
        crate::scene::helpers::array_is_full(e, crate::word_as(array))
    ) {
        let reserved = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x009a_3910,
            crate::scene::helpers::array_next_capacity(e, crate::word_as(array))
        );
        let buffer = e.vcall(array, SLOT, &args![reserved]).u32();
        let old = e.mem.u32(this.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb60,
            crate::extra_data::arrays::move_words(
                e,
                crate::word_as(array),
                crate::word_as(buffer),
                crate::word_as(old),
                crate::word_as(index)
            )
        );
        let slot = buffer.wrapping_add(index.wrapping_mul(STRIDE));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_6bf0,
            crate::interface::small_units::fn_00726bf0(
                e,
                crate::word_as(array),
                crate::word_as(slot),
                1u32
            )
        );
        let size = e.mem.u32(this.byte_add(I_SIZE).addr());
        let old = e.mem.u32(this.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb60,
            crate::extra_data::arrays::move_words(
                e,
                crate::word_as(array),
                crate::word_as(slot.wrapping_add(STEP)),
                crate::word_as(old.wrapping_add(index.wrapping_mul(STRIDE))),
                crate::word_as(size.wrapping_sub(index))
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_8500,
            crate::pathing::search::free_data(e, crate::word_as(array))
        );
        e.mem.set_u32(this.byte_add(P_BUFFER).addr(), buffer);
        e.mem
            .set_u32(this.byte_add(I_RESERVED_SIZE).addr(), reserved);
    } else {
        let size = e.mem.u32(this.byte_add(I_SIZE).addr());
        let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        let slot = buffer.wrapping_add(index.wrapping_mul(STRIDE));
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb60,
            crate::extra_data::arrays::move_words(
                e,
                crate::word_as(array),
                crate::word_as(slot.wrapping_add(STEP)),
                crate::word_as(slot),
                crate::word_as(size.wrapping_sub(index))
            )
        );
        let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        let slot = buffer.wrapping_add(index.wrapping_mul(STRIDE));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_6bf0,
            crate::interface::small_units::fn_00726bf0(
                e,
                crate::word_as(array),
                crate::word_as(slot),
                1u32
            )
        );
    }
    let size = e.mem.u32(this.byte_add(I_SIZE).addr());
    e.mem
        .set_u32(this.byte_add(I_SIZE).addr(), size.wrapping_add(1));
    let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
    let value = e.mem.u32(item);
    e.mem
        .set_u32(buffer.wrapping_add(index.wrapping_mul(STRIDE)), value);
}

// Typed from 00844310
pub fn ni_t_map_base_actor_int64_set_at(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    value_low: u32,
    value_high: u32,
) {
    const SLOT: u32 = 4;
    const M_PPK_HASH_TABLE: u32 = 8;
    const STRIDE: u32 = 4;
    const STEP: u32 = 4;
    const SLOT_2: u32 = 8;
    const STEP_2: u32 = 8;
    const STEP_3: u32 = 0xc;
    const SLOT_3: u32 = 0x14;
    const SLOT_4: u32 = 0xc;
    const M_UI_COUNT: u32 = 0xc;
    let me = this.addr();
    let bucket = e.vcall(me, SLOT, &args![key]).u32();
    let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
    let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(STRIDE)));
    while item != 0 {
        let item_key = e.mem.u32(item.wrapping_add(STEP));
        if e.vcall(me, SLOT_2, &args![key, item_key]).bool() {
            e.mem.set_u32(item.wrapping_add(STEP_2), value_low);
            e.mem.set_u32(item.wrapping_add(STEP_3), value_high);
            return;
        }
        item = e.mem.u32(item);
    }
    let item = e.vcall(me, SLOT_3, &args![]).u32();
    e.vcall(me, SLOT_4, &args![item, key, value_low, value_high]);
    let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
    let slot = table.wrapping_add(bucket.wrapping_mul(STRIDE));
    let head = e.mem.u32(slot);
    e.mem.set_u32(item, head);
    let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
    e.mem
        .set_u32(table.wrapping_add(bucket.wrapping_mul(STRIDE)), item);
    let count = e.mem.u32(this.byte_add(M_UI_COUNT).addr());
    e.mem
        .set_u32(this.byte_add(M_UI_COUNT).addr(), count.wrapping_add(1));
}

// Typed from 008443f0
pub fn ni_t_map_base_get_slot(e: &mut Engine, this: Ptr, key: u32, out: u32) -> bool {
    const SLOT: u32 = 4;
    const M_PPK_HASH_TABLE: u32 = 8;
    const STRIDE: u32 = 4;
    const ITEM_KEY: u32 = 4;
    const SLOT_2: u32 = 8;
    const ITEM_VALUE: u32 = 8;
    const FIELD_4: u32 = 4;
    const ITEM_NEXT: u32 = 0;
    let map = this.addr();
    let bucket = e.vcall(map, SLOT, &args![key]).u32();
    let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
    let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(STRIDE)));
    while item != 0 {
        let item_key = e.mem.u32(item + ITEM_KEY);
        if e.vcall(map, SLOT_2, &args![key, item_key]).bool() {
            let first = e.mem.u32(item + ITEM_VALUE);
            let second = e.mem.u32((item + ITEM_VALUE) + FIELD_4);
            e.mem.set_u32(out, first);
            e.mem.set_u32(out + FIELD_4, second);
            return true;
        }
        item = e.mem.u32(item + ITEM_NEXT);
    }
    false
}

// Typed from 008d53f0
pub fn register_actor_values_invoke_owner_object(
    e: &mut Engine,
    owner: u32,
    index: u32,
    _unused_2: u32,
    change: u32,
    _unused_4: u32,
) {
    const STEP: u32 = 0xa4;
    const SLOT: u32 = 0x360;
    const OBJECT: u32 = 0x011d_ea3c;
    const FIELD_8: u32 = 8;
    const EXPERIENCE_INDEX: u32 = 0x18;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const LEVEL_LIMIT_OWNER: u32 = 0x011d_0c60;
    const FIELD_1: u32 = 1;
    let actor = if owner != 0 { owner - STEP } else { 0u32 };
    if (actor == 0) || (!e.vcall(actor, SLOT, &args![]).bool()) {
        return;
    }
    let player = e.mem.u32(OBJECT);
    let holder = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_4e10,
        crate::forms::fields::tesdatahandler_member_address_at_878(e, crate::word_as(player))
    )
    .addr();
    let state = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, holder)
    );
    if (e.mem.u8(state + FIELD_8) != 0) || (index != EXPERIENCE_INDEX) {
        return;
    }
    let change_value = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(change)));
    if change_value.partial_cmp(&e.mem.f64(ZERO_DOUBLE)) != Some(std::cmp::Ordering::Greater) {
        return;
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(
            e,
            f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(change)))
        )
    ))
    .i32()
        > 0
    {
        let gain = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(
                e,
                f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(change)))
            )
        ))
        .u32();
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0077_c440,
            crate::interface::control::hudmainmenu_update_global_2(e, crate::word_as(gain))
        );
    }
    let player = e.mem.u32(OBJECT);
    let level = i32::from(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x0087_f9f0,
            super::actor_core_values::base_calculated_level(e, crate::word_as(player))
        ))
        .u16(),
    );
    let limit = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(LEVEL_LIMIT_OWNER))
    );
    if level >= e.mem.i32(limit) {
        return;
    }
    let player = e.mem.u32(OBJECT);
    let next = u32::from(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            super::FAMILY,
            0x0087_f9f0,
            super::actor_core_values::base_calculated_level(e, crate::word_as(player))
        ))
        .u16(),
    ) + FIELD_1;
    let state = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, holder)
    );
    e.inline_helper()
        .call(0x008d_55e0, &engine_core::args![state, next])
        .bool();
}

// Typed from 008d6a80
pub fn clear_gun_wobble(e: &mut Engine, index: u32, object: u32) {
    const NAMES: u32 = 0x011e_00e0;
    const STRIDE: u32 = 4;
    const LOOKUP_TABLE: u32 = 0x0126_81cc;
    const IDENTITY_MATRIX: u32 = 0x011a_9448;
    let name = e.mem.u32(NAMES.wrapping_add(index.wrapping_mul(STRIDE)));
    if name == 0 {
        return;
    }
    let found = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(object),
            crate::word_as(name)
        )
    )
    .addr();
    if found == 0 {
        return;
    }
    let key = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0068_38b0,
        crate::dispatch::scene::collision_word(e, crate::word_as(found))
    );
    let entry = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, crate::word_as(LOOKUP_TABLE), crate::word_as(key))
    );
    if entry != 0 {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x004f_0110,
            crate::animation::bip::copy_bip_matrix(
                e,
                crate::word_as(entry),
                crate::word_as(IDENTITY_MATRIX)
            )
        );
    }
}

// Typed from 008ee220
pub fn high_process_check_if_has_object(e: &mut Engine, this: Ptr, actor: Ptr, count: u32) -> bool {
    const SLOT: u32 = 0x27c;
    const PROCESS_HAS_OBJECTS_LIST: u32 = 0x108;
    const CASE: u32 = 3;
    const SLOT_2: u32 = 0x278;
    const CASE_2: u32 = 2;
    let process = this.addr();
    let package = e.vcall(process, SLOT, &args![]).u32();
    let target = if package == 0 {
        0u32
    } else {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0067_1d10,
            engine_core::typed::leaf::word_at_30(e, package)
        )
    };
    if target == 0 {
        return false;
    }
    let target_type = engine_core::typed_call!(crate::forms::FAMILY, 0x0051_9b00, crate::forms::package_target::targ_type(e, crate::word_as(target)); registers target).u32();
    let list = process + PROCESS_HAS_OBJECTS_LIST;
    match target_type {
        0 | CASE => {
            let holder = e.vcall(process, SLOT_2, &args![]).u32();
            let mut reference = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_ddc0,
                engine_core::typed::leaf::word_at_8(e, holder)
            );
            if reference == 0 {
                reference = if target_type == 0 {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0068_0020,
                        crate::forms::package_target::targ_reference(e, crate::word_as(target))
                    )
                } else {
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_9b80,
                        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(
                            e,
                            crate::word_as(actor)
                        )
                    )
                };
            }
            if reference == 0 {
                return false;
            }
            let reference_count = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, reference)
            );
            let form = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x007a_f430,
                engine_core::typed::leaf::word_at_20(e, reference)
            );
            engine_core::typed_call!(
                super::FAMILY,
                0x0089_1db0,
                super::actor_p3::actor_has_objects(
                    e,
                    crate::word_as(actor),
                    crate::word_as(form),
                    0u32,
                    1u32,
                    crate::word_as(reference_count),
                    crate::word_as(list)
                )
            )
        }
        1 => {
            let object = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0068_0050,
                crate::forms::package_target::targ_object(e, crate::word_as(target))
            );
            engine_core::typed_call!(
                super::FAMILY,
                0x0089_1db0,
                super::actor_p3::actor_has_objects(
                    e,
                    crate::word_as(actor),
                    crate::word_as(object),
                    0u32,
                    crate::word_as(count),
                    0u32,
                    crate::word_as(list)
                )
            )
        }
        CASE_2 => {
            let object_type = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0068_0080,
                crate::forms::package_target::targ_object_type(e, crate::word_as(target))
            );
            engine_core::typed_call!(
                super::FAMILY,
                0x0089_1db0,
                super::actor_p3::actor_has_objects(
                    e,
                    crate::word_as(actor),
                    0u32,
                    crate::word_as(object_type),
                    crate::word_as(count),
                    0u32,
                    crate::word_as(list)
                )
            )
        }
        _ => false,
    }
}

// Typed from 008f5410
pub fn highprocess_get_groups_to_help_list(e: &mut Engine, this: Ptr, group: u32) -> bool {
    const GROUPS_TO_HELP_LIST: u32 = 0x27c;
    const FIELD_4: u32 = 4;
    let mut found = false;
    let mut node = this.addr().wrapping_add(GROUPS_TO_HELP_LIST);
    while node != 0 {
        let entry = component_list_item(e, node);
        if (entry == 0) || found {
            break;
        }
        if e.mem.u32(entry.wrapping_add(FIELD_4)) == group {
            found = true;
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    found
}

// Typed from 008f6fc0
pub fn high_process_is_talking(e: &mut Engine, this: Ptr, actor: u32) -> bool {
    const SLOT: u32 = 0x27c;
    const LIMIT: i32 = 0x1c;
    const FIELD_94: u32 = 0x94;
    const FIELD_314: u32 = 0x314;
    const SLOT_2: u32 = 0x30c;
    if (actor != 0)
        && engine_core::typed_call!(
            super::FAMILY,
            0x0093_36c0,
            super::mobile_object::is_in_dialogue(e, crate::word_as(actor))
        )
    {
        let package = e.vcall(this.addr(), SLOT, &args![]).u32();
        let mut dialogue_package = 0u32;
        if (package != 0)
            && (engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x0041_ca90,
                crate::ai_queries::queries::package_type(e, crate::word_as(package))
            ) == LIMIT)
        {
            dialogue_package = package;
        }
        (dialogue_package != 0) && (e.mem.u32(dialogue_package + FIELD_94) == actor)
    } else {
        (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8ce0,
            crate::bs_audio::handle::is_valid(e, crate::word_as(this.addr() + FIELD_314))
        ))
        .bool())
            || e.vcall(this.addr(), SLOT_2, &args![]).bool()
    }
}

// Typed from 008ffc30
pub fn high_process_check_target_combat_detection_state(
    e: &mut Engine,
    this: Ptr,
    a: u32,
    b: u32,
) -> bool {
    const DETECTION_COUNTER_OFFSET: u32 = 0x3d8;
    const DETECTION_MODE_TABLE: u32 = 0x011a_3780;
    const STRIDE: u32 = 8;
    const CASE: u32 = 2;
    const UNKNOWN_MODE_FORMAT: u32 = 0x0108_83a8;
    let counter = e.mem.u32(this.addr() + DETECTION_COUNTER_OFFSET);
    let row = DETECTION_MODE_TABLE.wrapping_add(counter.wrapping_mul(STRIDE));
    let mode = e.mem.u32(row);
    match mode {
        0 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x008a_16b0,
                super::actor_p3::fn_008a16b0(e, crate::word_as(a))
            ) == b
        }
        1 => {
            (engine_core::typed_call!(
                super::FAMILY,
                0x008a_16b0,
                super::actor_p3::fn_008a16b0(e, crate::word_as(a))
            ) == b)
                || engine_core::typed_call!(
                    super::FAMILY,
                    0x008b_c700,
                    super::actor_p6b::in_combat_with_actor(e, crate::word_as(a), crate::word_as(b))
                )
        }
        CASE => {
            if engine_core::typed_call!(
                super::FAMILY,
                0x008a_16b0,
                super::actor_p3::fn_008a16b0(e, crate::word_as(a))
            ) == b
            {
                return true;
            }
            (!engine_core::typed_call!(
                super::FAMILY,
                0x008b_c700,
                super::actor_p6b::in_combat_with_actor(e, crate::word_as(a), crate::word_as(b))
            )) && (!engine_core::typed_call!(
                super::FAMILY,
                0x008c_1680,
                super::actor_p7::is_combat_member(e, crate::word_as(a), crate::word_as(b))
            ))
        }
        _ => {
            e.call(0x005b_5e40, &args![UNKNOWN_MODE_FORMAT, mode]);
            false
        }
    }
}

// Typed from 008ffd10
pub fn high_process_should_run_combat_detection(e: &mut Engine, this: Ptr, a: u32, b: u32) -> bool {
    const SLOT: u32 = 0x22c;
    const DETECTION_COUNTER_OFFSET: u32 = 0x3d8;
    const DETECTION_MODE_TABLE: u32 = 0x011a_3780;
    const STRIDE: u32 = 8;
    const FIELD_4: u32 = 4;
    const PLAYER: u32 = 0x011d_ea3c;
    const VIEW_CONE: u32 = 0x0101_ff38;
    if e.vcall(b, SLOT, &args![0u32]).bool()
        || engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7bd0,
            crate::cell_refs::methods::extradataobjects_test_reference_kind(e, crate::word_as(b))
        )
    {
        return false;
    }
    let counter = e.mem.u32(this.addr() + DETECTION_COUNTER_OFFSET);
    let row = DETECTION_MODE_TABLE.wrapping_add(counter.wrapping_mul(STRIDE));
    let mut check_view = e.mem.u8(row + FIELD_4);
    if b == e.mem.u32(PLAYER) {
        check_view = 0;
    }
    if !engine_core::typed_call!(
        super::FAMILY,
        0x008f_fc30,
        high_process_check_target_combat_detection_state(
            e,
            crate::word_as(this),
            crate::word_as(a),
            crate::word_as(b)
        ); inline)
    {
        return false;
    }
    if check_view != 0 {
        let position = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_6aa0,
            crate::dispatch::refs::position(e, crate::word_as(b))
        )
        .addr();
        let cone = e.mem.f32(VIEW_CONE);
        if !engine_core::typed_call!(
            super::FAMILY,
            0x0088_c570,
            super::actor_p2_sight::is_point_in_view_cone(
                e,
                crate::word_as(a),
                crate::word_as(position),
                crate::word_as(cone)
            )
        ) {
            return false;
        }
    }
    true
}

// Typed from 008ffdc0
pub fn high_process_should_run_combat_detection_event_check(
    e: &mut Engine,
    this: Ptr,
    a: u32,
    b: u32,
) -> bool {
    const DETECTION_COUNTER_OFFSET: u32 = 0x3d8;
    const DETECTION_MODE_TABLE: u32 = 0x011a_3780;
    const STRIDE: u32 = 8;
    const FIELD_5: u32 = 5;
    let counter = e.mem.u32(this.addr() + DETECTION_COUNTER_OFFSET);
    let row = DETECTION_MODE_TABLE.wrapping_add(counter.wrapping_mul(STRIDE));
    if e.mem.u8(row + FIELD_5) == 0 {
        return false;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x008f_fc30,
        high_process_check_target_combat_detection_state(
            e,
            crate::word_as(this),
            crate::word_as(a),
            crate::word_as(b)
        ); inline)
}

// Typed from 008ffe10
pub fn high_process_should_run_player_detection(e: &mut Engine, this: Ptr, actor: u32) -> bool {
    const DETECTION_COUNTER_OFFSET: u32 = 0x3d8;
    const DETECTION_MODE_TABLE: u32 = 0x011a_3780;
    const STRIDE: u32 = 8;
    const FIELD_6: u32 = 6;
    if !(engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
    ) != 0)
    {
        return true;
    }
    let counter = e.mem.u32(this.addr() + DETECTION_COUNTER_OFFSET);
    let row = DETECTION_MODE_TABLE.wrapping_add(counter.wrapping_mul(STRIDE));
    e.mem.u8(row + FIELD_6) != 0
}

// Typed from 00900020
pub fn high_process_process_summon_creature_defend(e: &mut Engine, this: Ptr, actor: u32) {
    const FIELD_158: u32 = 0x158;
    const SLOT: u32 = 0x288;
    const PLAYER: u32 = 0x011d_ea3c;
    const FRAME_BYTES: u32 = 0x18;
    const FIELD_17: u32 = 0x17;
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const ARGUMENT: u32 = 0x12;
    const SLOT_2: u32 = 0x100;
    const SLOT_3: u32 = 0x33c;
    const SLOT_4: u32 = 0x7cc;
    const SLOT_5: u32 = 0x298;
    const ARGUMENT_2: u32 = 0x101;
    let base = this.addr();
    let commander = e.mem.u32(base + FIELD_158);
    if commander == 0 {
        e.vcall(base, SLOT, &args![actor, 1u32]);
        return;
    }
    let player = e.mem.u32(PLAYER);
    let in_summon_fight = e.with_stack(FRAME_BYTES, |e, frame| {
        let flag_cell = frame.addr() + FIELD_17;
        e.mem.set_u8(flag_cell, 0);
        (engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0049_3bb0,
            crate::ai_queries::queries::byte_at_104(e, crate::word_as(commander))
        ) != 0)
            || ((commander == player)
                && (engine_core::typed_call!(
                    super::FAMILY,
                    0x0095_3c50,
                    super::actor_steps::player_in_combat(
                        e,
                        crate::word_as(player),
                        crate::word_as(flag_cell)
                    )
                ) != 0))
    });
    if in_summon_fight {
        if commander != player {
            return;
        }
        let mut node = e
            .call(0x0097_1c30, &args![PROCESS_LISTS, player, ARGUMENT, 1u32])
            .u32();
        while (node != 0) && (component_list_item(e, node) != 0) {
            let candidate = component_list_item(e, node);
            if e.vcall(candidate, SLOT_2, &args![]).bool() {
                e.vcall(
                    base,
                    SLOT_3,
                    &args![
                        actor, candidate, 0u32, 1u32, 0u32, 0u32, 0u32, 1u32, 0u32, 0u32, 0u32,
                        1u32, 0u32
                    ],
                );
            }
            node = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, node)
            );
        }
    } else {
        if commander != player {
            e.vcall(base, SLOT_4, &args![actor]);
        } else {
            e.vcall(base, SLOT_5, &args![actor, 0u32, ARGUMENT_2, 0u32]);
        }
    }
}

// Typed from 009040f0
pub fn high_process_is_avoid_area_in_avoid_pathing_list(
    e: &mut Engine,
    this: Ptr,
    reference: Ptr,
) -> bool {
    const P_LIST_OF_AVOID_AREAS: u32 = 0x44c;
    const P_REF_OBJ: u32 = 0x30;
    let mut node = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_LIST_OF_AVOID_AREAS).addr()))).addr();
    let mut found = false;
    while ((node != 0) && (component_list_item(e, node) != 0)) && (!found) {
        let area = Ptr::<()>::new(component_list_item(e, node));
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
        if (Ptr::<()>::new(e.mem.u32(area.byte_add(P_REF_OBJ).addr()))) == reference {
            found = true;
        }
    }
    found
}

// Typed from 00904220
pub fn high_process_remove_avoid_pathing_node(e: &mut Engine, this: Ptr, reference: Ptr) {
    const P_LIST_OF_AVOID_AREAS: u32 = 0x44c;
    const FIELD_30: u32 = 0x30;
    const FRAME_BYTES: u32 = 4;
    let mut node = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_LIST_OF_AVOID_AREAS).addr()))).addr();
    while (node != 0) && (component_list_item(e, node) != 0) {
        let area = component_list_item(e, node);
        if e.mem.u32(area + FIELD_30) == reference.addr() {
            let list = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LIST_OF_AVOID_AREAS).addr()));
            let freed = e.with_stack(FRAME_BYTES, |e, slot| {
                e.mem.set_u32(slot.addr(), area);
                e.inline_helper().call(0x0090_5330, &args![list, slot]);
                e.mem.u32(slot.addr())
            });
            component_operator_delete_block(e, freed);
            return;
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 00904da0
pub fn high_process_process_cannibal(e: &mut Engine, this: Ptr, actor: Ptr) {
    const SLOT: u32 = 0x27c;
    const PROCESS_TARGET: u32 = 0x40;
    const SLOT_2: u32 = 0x8c;
    const SLOT_3: u32 = 0x454;
    const SLOT_4: u32 = 0x450;
    const SLOT_5: u32 = 0x100;
    const SLOT_6: u32 = 0x1e4;
    const SLOT_7: u32 = 0x11c;
    const SLOT_8: u32 = 0x44;
    const ARGUMENT: u32 = 2;
    const SLOT_9: u32 = 0x118;
    const SLOT_10: u32 = 0x288;
    const SLOT_11: u32 = 0x210;
    const PLAYER_POINTER: u32 = 0x011d_ea3c;
    let process = this.addr();
    e.vcall(process, SLOT, &args![]);
    if e.mem.u32(process + PROCESS_TARGET) == 0 {
        e.vcall(process, SLOT_2, &args![actor]);
    }
    if e.vcall(process, SLOT_3, &args![]).bool() {
        e.vcall(process, SLOT_4, &args![0u32]);
    }
    let mut victim = 0u32;
    let target = e.mem.u32(process + PROCESS_TARGET);
    if (target != 0) && e.vcall(target, SLOT_5, &args![]).bool() {
        victim = e.mem.u32(process + PROCESS_TARGET);
    }
    let idle = e.vcall(actor.addr(), SLOT_6, &args![]).u32();
    if !e.vcall(process, SLOT_7, &args![]).bool() {
        e.vcall(
            process,
            SLOT_8,
            &args![actor, 0u32, ARGUMENT, 1u32, 1u32, 1u32],
        );
        if victim != 0 {
            engine_core::typed_call!(super::FAMILY, 0x008a_80c0, super::actor_ammo::set_has_been_eaten(e, crate::word_as(victim), 1u8); words victim, 1u32);
        }
        e.vcall(process, SLOT_9, &args![1u32]);
    } else {
        if engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_85f0,
            crate::animation::special::special_idle_done_playing(e, crate::word_as(idle))
        ) {
            e.vcall(process, SLOT_10, &args![actor, 1u32]);
            if victim != 0 {
                let victim_process = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x008d_8520,
                    engine_core::typed::leaf::word_at_68(e, victim)
                );
                if victim_process != 0 {
                    engine_core::typed_call!(super::FAMILY, 0x008c_0460, super::actor_p7::attack_alarm(e, crate::word_as(victim), crate::word_as(actor), false, 1u32); words victim, actor, 0u32, 1u32);
                    let victim_process = engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x008d_8520,
                        engine_core::typed::leaf::word_at_68(e, victim)
                    );
                    e.vcall(victim_process, SLOT_11, &args![0u32, victim]);
                }
            }
            let actor_process = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x008d_8520,
                engine_core::typed::leaf::word_at_68(e, actor)
            );
            let player_reference = e.mem.u32(PLAYER_POINTER);
            e.vcall(actor_process, SLOT_11, &args![0u32, player_reference]);
            engine_core::typed_call!(crate::scripts::FAMILY, 0x005c_c7a0, crate::scripts::commands::c::fn_005cc7a0(e, crate::word_as(player_reference), 0u8); words player_reference, 0u32);
        }
    }
}

// Typed from 00905820
pub fn highprocess_update_operator_new(e: &mut Engine, this: Ptr, item: Ptr) {
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 8;
    if e.mem.u32(item.addr()) == 0 {
        return;
    }
    let mut node = this.addr();
    loop {
        let next = e.mem.u32(node + FIELD_4);
        if next == 0 {
            break;
        }
        node = next;
    }
    if e.mem.u32(node) != 0 {
        let memory = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
        )
        .addr();
        let created = if memory != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0047_0440,
                crate::scene::containers::node_new(e, crate::word_as(memory), crate::word_as(item))
            )
            .addr()
        } else {
            0u32
        };
        e.mem.set_u32(node + FIELD_4, created);
    } else {
        let value = e.mem.u32(item.addr());
        e.mem.set_u32(node, value);
    }
}

// Typed from 0091ecf0
pub fn middle_high_process_add_to_procedure_index_running(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    amount: u32,
) {
    const SLOT: u32 = 0x27c;
    const SLOT_2: u32 = 0x828;
    const SLOT_3: u32 = 0x20c;
    const SLOT_4: u32 = 0x220;
    const SLOT_5: u32 = 0x240;
    const SLOT_6: u32 = 0x280;
    const SLOT_7: u32 = 0x284;
    const PROCEDURE_TABLES: u32 = 0x011a_3ff0;
    const STRIDE: u32 = 4;
    const LIMIT: u32 = 0x36;
    const SLOT_8: u32 = 0x5a4;
    const ARGUMENT: u32 = 0x400;
    const SLOT_9: u32 = 0x5a0;
    const SLOT_10: u32 = 0x5a8;
    let p = this.addr();
    let package = e.vcall(p, SLOT, &args![]).u32();
    e.vcall(p, SLOT_2, &args![0u32]);
    if e.vcall(p, SLOT_3, &args![]).u32() != 0 {
        e.vcall(p, SLOT_4, &args![amount]);
    } else {
        e.vcall(p, SLOT_5, &args![amount]);
    }
    if (i32::from_ne_bytes(e.vcall(p, SLOT_6, &args![]).u32().to_ne_bytes())) < 0 {
        e.vcall(p, SLOT_7, &args![0u32]);
    }
    if (package == 0)
        || (engine_core::typed_call!(
            super::FAMILY,
            0x0096_11e0,
            super::actor_frame::word_at_18(e, crate::word_as(package))
        ) == u32::MAX)
    {
        return;
    }
    let kind = engine_core::typed_call!(
        super::FAMILY,
        0x0096_11e0,
        super::actor_frame::word_at_18(e, crate::word_as(package))
    );
    let count = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a820,
        crate::ai::combat_behavior::procedure_get_procedure_count(e, crate::word_as(kind))
    );
    if (i32::from_ne_bytes(e.vcall(p, SLOT_6, &args![]).u32().to_ne_bytes())) >= count {
        e.vcall(
            p,
            SLOT_7,
            &args![u32::from_ne_bytes(count.wrapping_sub(1).to_ne_bytes())],
        );
    }
    let kind = engine_core::typed_call!(
        super::FAMILY,
        0x0096_11e0,
        super::actor_frame::word_at_18(e, crate::word_as(package))
    );
    let index = e.vcall(p, SLOT_6, &args![]).u32();
    let table = e
        .mem
        .u32(PROCEDURE_TABLES.wrapping_add(kind.wrapping_mul(STRIDE)));
    if (e.mem.u32(table.wrapping_add(index.wrapping_mul(STRIDE))) == LIMIT)
        && (!e.vcall(p, SLOT_8, &args![]).bool())
    {
        let list = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(actor)
            )
        );
        e.call(0x005a_c750, &args![package, list, ARGUMENT]);
        e.vcall(p, SLOT_9, &args![actor, package]);
        e.vcall(p, SLOT_10, &args![1u32]);
    }
}

// Typed from 0091fd90
pub fn middle_high_process_process_dialogue(e: &mut Engine, this: Ptr, actor: u32) {
    const SLOT: u32 = 0x27c;
    const FIELD_90: u32 = 0x90;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const GLOBAL_TIME_DATA: u32 = 0x011f_6394;
    const SLOT_2: u32 = 0x11c;
    const SLOT_3: u32 = 0x288;
    const SLOT_4: u32 = 0x118;
    let p = this.addr();
    let package = e.vcall(p, SLOT, &args![]).u32();
    let target = engine_core::typed_call!(
        super::FAMILY,
        0x008d_80e0,
        super::operations::dialogue_package_get_target_of_conversation(e, crate::word_as(package))
    )
    .addr();
    let mut other = engine_core::typed_call!(
        super::FAMILY,
        0x009e_e040,
        super::operations::dialogue_package_get_actor_started_conversation(
            e,
            crate::word_as(package)
        )
    )
    .addr();
    if actor == other {
        other = target;
    }
    let timer = e.mem.f32(package + FIELD_90);
    if f64::from(timer) > e.mem.f64(ZERO_DOUBLE) {
        let elapsed = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(GLOBAL_TIME_DATA))
        );
        let timer = e.mem.f32(package + FIELD_90);
        e.mem.set_f32(
            package + FIELD_90,
            (x87_step(f64::from(timer)) - elapsed).single(),
        );
        return;
    }
    if e.vcall(p, SLOT_2, &args![]).bool() {
        e.vcall(actor, SLOT_3, &args![]);
        let other_package = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(other))
        );
        let actor_package = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(actor))
        );
        if other_package == actor_package {
            e.vcall(other, SLOT_3, &args![]);
        }
        e.vcall(p, SLOT_4, &args![0u32]);
    } else {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009e_e0a0,
            crate::ai::dialoguepackage::dialogue_package_speak(
                e,
                crate::word_as(package),
                crate::word_as(0u32)
            )
        );
    }
}

// Typed from 009292e0
pub fn middle_high_process_should_check_flare(
    e: &mut Engine,
    this: Ptr,
    list: u32,
    mask: u32,
) -> bool {
    const FIELD_180: u32 = 0x180;
    const FIELD_184: u32 = 0x184;
    let p = this.addr();
    if e.mem.u8(p + FIELD_180) != 0 {
        e.mem.set_u32(p + FIELD_184, 0);
        let mut node = list;
        while (node != 0)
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
            let item = e.mem.u32(slot);
            let value = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007d_f1d0,
                crate::interface::stats_menu::fn_007df1d0(e, crate::word_as(item))
            );
            let bits = engine_core::typed_call!(crate::magic::FAMILY, 0x0040_df90, crate::magic::fields::return_zero_1(e); words value);
            let combined = e.mem.u32(p + FIELD_184) | bits;
            e.mem.set_u32(p + FIELD_184, combined);
            node = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, node)
            );
        }
        e.mem.set_u8(p + FIELD_180, 0);
    }
    let combined = e.mem.u32(p + FIELD_184);
    engine_core::typed_call!(
        super::FAMILY,
        0x0092_9390,
        super::methods::middlehighprocess_get(e, crate::word_as(mask), crate::word_as(combined))
    )
}

// Typed from 0093dee0
pub fn player_character_is_target_perceived_and_hostile(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
) -> u8 {
    const P_LISTOF_PERCIEVED_ACTORS: u32 = 0xd48;
    const FIELD_4: u32 = 4;
    let mut node =
        (Ptr::<()>::new(e.mem.u32(this.byte_add(P_LISTOF_PERCIEVED_ACTORS).addr()))).addr();
    while node != 0 {
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(item);
        if e.mem.u32(entry) == actor {
            return e.mem.u8(entry + FIELD_4);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    0
}

// Typed from 0094ca50
pub fn playercharacter_query_reference_get_scale(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x88;
    const SLOT: u32 = 0x380;
    const PLAYER_POINTER: u32 = 0x011d_ea3c;
    const SLOT_2: u32 = 0x19c;
    let player = this.addr().wrapping_sub(STEP);
    let slot_value = e.vcall(player, SLOT, &args![]).f64();
    let scale = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_7400, crate::cell_refs::refr_ownership::scale(e, crate::word_as(player)); registers player).f64();
    let size = (x87_step(scale) * slot_value).single();
    let global_player = e.mem.u32(PLAYER_POINTER);
    let mut found = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_60e0,
        crate::ai::run_009a6050::fn_009a60e0(
            e,
            crate::word_as(global_player),
            crate::word_as(size)
        )
    );
    if found == 0 {
        found = engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_3350,
            crate::interface::interface_cpp::fn_00703350(e)
        );
    }
    if found != 0 {
        e.vcall(found, SLOT_2, &args![]).u32()
    } else {
        0
    }
}

// Typed from 009520f0
pub fn playercharacter_invoke_mask(e: &mut Engine, this: Ptr, group: u16, argument: u32) {
    const MASK: u16 = 0x8000;
    const MASK_2: u16 = 0x7fff;
    const LIMIT: u32 = 0xff;
    const STRIDE: u32 = 0x24;
    const GROUP_TYPE_TABLE_FLAG: u32 = 0x0119_77dc;
    const GROUP_TYPE_TABLE_WORD: u32 = 0x0119_77e0;
    const STEP: u32 = 3;
    let player = this.addr();
    let group = if (group & MASK) != 0 {
        group & MASK_2
    } else {
        group
    };
    let group_type = engine_core::typed_call!(crate::animation::FAMILY, 0x005f_2440, crate::animation::anim_group::type_of(e, crate::word_as(u32::from(group))); words u32::from(group));
    if group_type == LIMIT {
        return;
    }
    let animation = engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(this), 1u8); words this, 1u32);
    let entry = group_type.wrapping_mul(STRIDE);
    let mut synchronised = false;
    if e.mem.u8(GROUP_TYPE_TABLE_FLAG.wrapping_add(entry)) != 0 {
        let own = engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(this), 0u8); words this, 0u32);
        let word = e.mem.u32(GROUP_TYPE_TABLE_WORD.wrapping_add(entry));
        let sequence = engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_1040,
            crate::animation::anim_object::current_sequence_of_group(
                e,
                crate::word_as(own),
                crate::word_as(word)
            )
        )
        .addr();
        synchronised = e
            .call(0x0049_5da0, &args![animation, sequence, u32::from(group)])
            .u32()
            != 0;
    }
    if synchronised {
        return;
    }
    if engine_core::typed_call!(crate::animation::FAMILY, 0x0049_4710, crate::animation::anim_object::group_loaded(e, crate::word_as(animation), crate::word_as(u32::from(group))); words animation, u32::from(group))
    {
        engine_core::typed_call!(crate::animation::FAMILY, 0x0049_4740, crate::animation::anim_object::play_group(e, crate::word_as(animation), crate::word_as(u32::from(group)), crate::word_as(argument), crate::word_as(u32::MAX), crate::word_as(u32::MAX)); words animation, u32::from(group), argument, u32::MAX, u32::MAX);
        return;
    }
    let lower = u32::from(group).wrapping_sub(STEP);
    if engine_core::typed_call!(crate::animation::FAMILY, 0x005f_2720, crate::animation::anim_group::is_iron_sights(e, crate::word_as(u32::from(group))); words u32::from(group))
        && engine_core::typed_call!(crate::animation::FAMILY, 0x0049_4710, crate::animation::anim_object::group_loaded(e, crate::word_as(animation), crate::word_as(lower)); words animation, lower)
    {
        engine_core::typed_call!(crate::animation::FAMILY, 0x0049_4740, crate::animation::anim_object::play_group(e, crate::word_as(animation), crate::word_as(lower), crate::word_as(argument), crate::word_as(u32::MAX), crate::word_as(u32::MAX)); words animation, lower, argument, u32::MAX, u32::MAX);
        return;
    }
    let weapon = engine_core::typed_call!(
        super::FAMILY,
        0x008a_1710,
        super::actor_update::current_weapon(e, crate::word_as(player))
    );
    let chosen = e
        .call(
            0x0089_7910,
            &args![player, group_type, 0u32, u32::from(weapon == 0), animation],
        )
        .u16();
    let chosen_type = engine_core::typed_call!(crate::animation::FAMILY, 0x005f_2440, crate::animation::anim_group::type_of(e, crate::word_as(u32::from(chosen))); words u32::from(chosen));
    let plays = (chosen_type == group_type)
        || (engine_core::typed_call!(
            crate::animation::FAMILY,
            0x005f_2750,
            crate::animation::anim_group::is_iron_sights_type(e, crate::word_as(group_type))
        ) && (engine_core::typed_call!(crate::animation::FAMILY, 0x005f_2440, crate::animation::anim_group::type_of(e, crate::word_as(u32::from(chosen))); words u32::from(chosen))
            == group_type.wrapping_sub(STEP)));
    if plays {
        engine_core::typed_call!(crate::animation::FAMILY, 0x0049_4740, crate::animation::anim_object::play_group(e, crate::word_as(animation), crate::word_as(u32::from(chosen)), crate::word_as(argument), crate::word_as(u32::MAX), crate::word_as(u32::MAX)); words animation, u32::from(chosen), argument, u32::MAX, u32::MAX);
    }
}

// Typed from 00952830
pub fn playercharacter_test_frame_bytes(
    e: &mut Engine,
    this: Ptr,
    item: u32,
    refresh: u8,
    _unused_3: u32,
) -> bool {
    const FRAME_BYTES: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const TOPIC_LIST: u32 = 0x6a8;
    if item == 0 {
        return false;
    }
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_4e30,
        crate::forms::fields::tesdatahandler_member_address_at_6a8(e, crate::word_as(this))
    )
    .addr();
    while node != 0 {
        let item_slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(item_slot) == 0 {
            break;
        }
        let item_slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(item_slot) == item {
            return false;
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
        let word = frame.addr() + FIELD_10;
        e.mem.set_u32(word, item);
        crate::forms::unplaced_a_005::prepend(e, this.addr() + TOPIC_LIST, word);
    });
    if refresh != 0 {
        let head = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_4e30,
            crate::forms::fields::tesdatahandler_member_address_at_6a8(e, crate::word_as(this))
        )
        .addr();
        e.call(0x0061_a5a0, &args![1u32, head]);
    }
    true
}

// Typed from 009528c0
pub fn player_character_add_quest_stage_item(e: &mut Engine, this: Ptr, item: u32) -> bool {
    const FRAME_BYTES: u32 = 0x20;
    const FIELD_1C: u32 = 0x1c;
    const QUEST_LOG_LIST: u32 = 0x6b0;
    const ARGUMENT: u32 = 9;
    const PLAYER_POINTER: u32 = 0x011d_ea3c;
    if item == 0 {
        return false;
    }
    let player = this.addr();
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_da90,
        crate::forms::fields::member_address_at_6b0(e, crate::word_as(player))
    )
    .addr();
    let mut _same_quest = false;
    while node != 0 {
        let item_slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(item_slot) == 0 {
            break;
        }
        let item_slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(item_slot);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
        if entry == item {
            let quest = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_3fa0,
                crate::forms::run_005e::explosion_id(e, crate::word_as(entry))
            );
            if !engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x0060_d5e0,
                crate::scripts::quest_state::quest_data_bit_3(e, crate::word_as(quest))
            ) {
                return false;
            }
        }
        let entry_quest = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_3fa0,
            crate::forms::run_005e::explosion_id(e, crate::word_as(entry))
        );
        let item_quest = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_3fa0,
            crate::forms::run_005e::explosion_id(e, crate::word_as(item))
        );
        if entry_quest == item_quest {
            _same_quest = true;
        }
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
        let word = frame.addr() + FIELD_1C;
        e.mem.set_u32(word, item);
        crate::forms::unplaced_a_005::prepend(e, player + QUEST_LOG_LIST, word);
    });
    if !(engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_c740,
        crate::scripts::tesscript::script_get_process_scripts(e)
    ) != 0)
    {
        return true;
    }
    if engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0060_fd70,
        crate::scripts::quest_stages::stage_item_completes(e, crate::word_as(item))
    ) {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_6f30,
            crate::interface::interface_cpp_p2::interface_play_menu_sound(
                e,
                crate::word_as(ARGUMENT)
            )
        );
        let quest = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_3fa0,
            crate::forms::run_005e::explosion_id(e, crate::word_as(item))
        );
        let own = e.mem.u32(PLAYER_POINTER);
        let own_quest = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005c_bb50,
            crate::scripts::commands::c::fn_005cbb50(e, crate::word_as(own))
        );
        if (quest == own_quest)
            && (engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004f_d380,
                crate::cell_refs::records::tes_world_space_get_parent_world_simple(
                    e,
                    crate::word_as(item)
                )
            )
            .addr()
                != 0)
        {
            let parent = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004f_d380,
                crate::cell_refs::records::tes_world_space_get_parent_world_simple(
                    e,
                    crate::word_as(item)
                )
            )
            .addr();
            engine_core::typed_call!(crate::scripts::FAMILY, 0x0060_c9c0, crate::scripts::quest::fn_0060c9c0(e, crate::word_as(parent), 1u8); words parent, 1u32);
        }
    }
    true
}

// Typed from 00952a20
pub fn playercharacter_update_frame_bytes(e: &mut Engine, this: Ptr, target: u32) {
    const FRAME_BYTES: u32 = 0x24;
    const FIELD_20: u32 = 0x20;
    const P_ACTIVE_QUEST: u32 = 0x6b8;
    const QUEST_TARGET_LIST: u32 = 0x6c4;
    let player = this.addr();
    let mut node = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0079_bc30,
        crate::interface::map_menu_p2::fn_0079bc30(e, crate::word_as(player))
    );
    let index = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(target))
    );
    let mut _seen_index = false;
    let mut present = false;
    while node != 0 {
        let item_slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(item_slot) == 0 {
            break;
        }
        let item_slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(item_slot);
        if target == entry {
            present = true;
            break;
        }
        if (!_seen_index)
            && (engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0044_edb0,
                crate::facegen::keyframe::word_at_10(e, crate::word_as(entry))
            ) == index)
        {
            _seen_index = true;
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    let owner = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(target))
    );
    let mut worth_adding = false;
    if engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43e0,
        crate::scripts::commands::fn_005d43e0(e, crate::word_as(owner))
    ) != 0
    {
        let owner = engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(target))
        );
        let list = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43e0,
            crate::scripts::commands::fn_005d43e0(e, crate::word_as(owner))
        );
        worth_adding = !(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, list)
        ));
    }
    if worth_adding && (!present) {
        e.with_stack(FRAME_BYTES, |e, frame| {
            let word = frame.addr() + FIELD_20;
            e.mem.set_u32(word, target);
            let list = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0079_bc30,
                crate::interface::map_menu_p2::fn_0079bc30(e, crate::word_as(player))
            );
            crate::forms::unplaced_a_005::prepend(e, list, word);
        });
    }
    let owner = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(target))
    );
    if owner == ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_ACTIVE_QUEST).addr()))).addr()) {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_c500,
            crate::forms::record_values::tes_condition_update_frame_bytes(
                e,
                crate::word_as(target),
                crate::word_as(player + QUEST_TARGET_LIST)
            )
        );
    }
}

// Typed from 0095e5f0
pub fn playercharacter_invoke_add_4_to_address(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x37c;
    const FIELD_2C: u32 = 0x2c;
    const SLOT_2: u32 = 0x3e4;
    let owner = e.vcall(this.addr(), SLOT, &args![]).u32();
    if owner == 0 {
        return;
    }
    let owner = e.vcall(this.addr(), SLOT, &args![]).u32();
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(owner + FIELD_2C))
    );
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
        let item = e.mem.u32(slot);
        e.vcall(this.addr(), SLOT_2, &args![item]);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 00962190
pub fn playercharacter_clear(e: &mut Engine, _this: Ptr) {
    const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const ARGUMENT: u32 = 0x12;
    const B_BEING_CHASED: u32 = 0x7c4;
    const SLOT: u32 = 0x100;
    const SLOT_2: u32 = 0x304;
    let player = Ptr::<()>::new(e.mem.u32(PLAYER_CHARACTER));
    let list = e
        .call(0x0097_1c30, &args![PROCESS_LISTS, player, ARGUMENT, 0u32])
        .u32();
    e.mem.set_u8(player.byte_add(B_BEING_CHASED).addr(), 0);
    let mut node = list;
    while node != 0 {
        let mut candidate = 0u32;
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let item = e.mem.u32(slot);
        if (item != 0) && e.vcall(item, SLOT, &args![]).bool() {
            let slot = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            candidate = e.mem.u32(slot);
        }
        if (candidate != 0) && e.vcall(candidate, SLOT_2, &args![]).bool() {
            e.mem.set_u8(player.byte_add(B_BEING_CHASED).addr(), 1);
            break;
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    if list != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
        );
    }
}

// Typed from 00979bd0
pub fn combat_action_construct(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const COMBAT_ACTION_VTABLE: u32 = 0x0108_cab8;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_24: u32 = 0x24;
    const STRIDE: u32 = 0xc;
    const KIND_TABLE: u32 = 0x011a_4288;
    const FIELD_28: u32 = 0x28;
    let base = this.addr();
    e.mem.set_u32(base, COMBAT_ACTION_VTABLE);
    for offset in [FIELD_4, FIELD_C, FIELD_14, FIELD_1C] {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0068_0890,
            crate::forms::conditions::construct(e, crate::word_as(base + offset))
        );
    }
    e.mem.set_u32(base + FIELD_24, kind);
    let index = e.mem.u32(base + FIELD_24);
    let word = e
        .mem
        .u32(index.wrapping_mul(STRIDE).wrapping_add(KIND_TABLE));
    e.mem.set_u32(base + FIELD_28, word);
    this
}

// Typed from 00979e20
pub fn combat_action_get_name(e: &mut Engine, this: Ptr) -> u32 {
    let entry = component_kind_entry(e, this);
    e.mem.u32(entry)
}

// Typed from 00979e40
pub fn combat_action_get_cost(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) -> f32 {
    const FIELD_4: u32 = 4;
    let entry = component_kind_entry(e, this);
    engine_core::x87::x87_quiet(e.mem.f32(entry + FIELD_4))
}

// Typed from 00979e90
pub fn combat_action_can_execute(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    world_state: u32,
    default_value: u32,
) -> bool {
    const FRAME_BYTES: u32 = 4;
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(this))
    );
    while node != 0 {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(slot);
        if entry != 0 {
            let value = if i32::from_ne_bytes(
                (engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0072_6070,
                    engine_core::typed::leaf::word_at_4(e, entry)
                ))
                .to_ne_bytes(),
            ) == (-1)
            {
                default_value
            } else {
                engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0072_6070,
                    engine_core::typed::leaf::word_at_4(e, entry)
                )
            };
            let key = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, entry)
            );
            if !engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009a_adc0,
                crate::ai::combatworldstate::combat_world_state_array_is_true(
                    e,
                    crate::word_as(world_state),
                    crate::word_as(key),
                    crate::word_as(value)
                )
            ) {
                return false;
            }
        }
        node = engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_d990,
            crate::env::trap::next_trigger(e, crate::word_as(node))
        );
    }
    e.with_stack(FRAME_BYTES, |e, out| {
        e.mem.set_u32(out.addr(), u32::MAX);
        if engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0097_9f50,
            crate::dispatch::forward::combataction_forward_to_member_list_find(
                e,
                crate::word_as(this),
                1u32,
                out.addr()
            )
        ) {
            let value = e.mem.u32(out.addr());
            let planner = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005e_3fc0,
                crate::forms::run_005e::impact_set_id(e, crate::word_as(controller))
            );
            engine_core::typed_call!(
                super::FAMILY,
                0x0097_9f70,
                super::lifecycle::combataction_invoke_store_word(
                    e,
                    crate::word_as(Ptr::<()>::new(planner)),
                    crate::word_as(value)
                )
            );
        }
    });
    true
}

// Typed from 0097ab30
pub fn combataction_update_operator_new(e: &mut Engine, index: u32, action: u32) {
    const ACTION_LISTS: u32 = 0x011f_13d0;
    const STRIDE: u32 = 4;
    const ARGUMENT: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    let entry = ACTION_LISTS.wrapping_add(index.wrapping_mul(STRIDE));
    if e.mem.u32(entry) == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
        )
        .addr();
        let list = if block != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x0096_a2d0,
                super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
            )
            .addr()
        } else {
            0u32
        };
        e.mem.set_u32(entry, list);
    }
    let list = e.mem.u32(entry);
    e.with_stack(FRAME_BYTES, |e, argument| {
        e.mem.set_u32(argument.addr(), action);
        engine_core::typed_call!(
            super::FAMILY,
            0x0090_5820,
            highprocess_update_operator_new(e, crate::word_as(list), crate::word_as(argument))
        );
    });
}

// Typed from 0097c520
pub fn combat_action_move_get_debug_text(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
    word: u32,
) {
    const MOVE_TEXTS: u32 = 0x011a_5700;
    const MASK: u32 = 0xffff;
    const STEP: u32 = 4;
    const NAME_AND_TEXT: u32 = 0x0101_2600;
    let text = e.mem.u32(MOVE_TEXTS + ((word & MASK) * STEP));
    let name = engine_core::typed_call!(
        super::FAMILY,
        0x0097_9e20,
        combat_action_get_name(e, crate::word_as(this))
    );
    e.call(0x0040_6d00, &args![buffer, size, NAME_AND_TEXT, name, text]);
}

// Typed from 0097c990
pub fn combat_action_draw_weapon_get_debug_text(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
    index: u32,
) {
    const WEAPON_TEXTS: u32 = 0x0118_a8a8;
    const STRIDE: u32 = 4;
    const NAME_AND_TEXT: u32 = 0x0101_2600;
    let text = e
        .mem
        .u32(WEAPON_TEXTS.wrapping_add(index.wrapping_mul(STRIDE)));
    let name = engine_core::typed_call!(
        super::FAMILY,
        0x0097_9e20,
        combat_action_get_name(e, crate::word_as(this))
    );
    e.call(0x0040_6d00, &args![buffer, size, NAME_AND_TEXT, name, text]);
}

// Typed from 00982070
pub fn combatcontroller_get_action_table(e: &mut Engine, index: i32) -> u32 {
    const ACTION_TABLE: u32 = 0x011f_1420;
    const STRIDE: u32 = 4;
    e.mem.u32(
        ACTION_TABLE.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)),
    )
}

// Typed from 009843b0
pub fn combat_goal_is_active(e: &mut Engine, this: Ptr, state: Ptr) -> bool {
    const LIMIT: u32 = 0x15;
    const LIMIT_2: u32 = 0x16;
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(this))
    );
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
        let item = e.mem.u32(slot);
        let kind = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, item)
        );
        let value = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, item)
        );
        if kind == LIMIT {
            if engine_core::typed_call!(super::FAMILY,0x0098_4470,super::factories::indexed_state(e,state,value); inline)
                != 0
            {
                return false;
            }
        } else {
            if kind == LIMIT_2 {
                if engine_core::typed_call!(super::FAMILY,0x0098_4470,super::factories::indexed_state(e,state,value); inline)
                    == 0
                {
                    return false;
                }
            } else {
                if !engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x009a_adc0,
                    crate::ai::combatworldstate::combat_world_state_array_is_true(
                        e,
                        crate::word_as(state),
                        crate::word_as(kind),
                        crate::word_as(value)
                    )
                ) {
                    return false;
                }
            }
        }
        node = engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_d990,
            crate::env::trap::next_trigger(e, crate::word_as(node))
        );
    }
    true
}

// Typed from 0098e980
pub fn combatgroup_get_strategy_table(e: &mut Engine, index: i32) -> u32 {
    const STRATEGY_TABLE: u32 = 0x011f_18b4;
    const STRIDE: u32 = 4;
    e.mem.u32(
        STRATEGY_TABLE.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)),
    )
}

// Typed from 0098fdd0
pub fn get_stride(e: &mut Engine, this: Ptr) -> u32 {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x011a_4ed0;
    let index = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    );
    e.mem.u32(index.wrapping_mul(STRIDE).wrapping_add(STEP))
}

// Typed from 00993a00
pub fn combatmanager_get_slot(e: &mut Engine, this: Ptr, key: u32, value: Ptr) -> bool {
    const SLOT: u32 = 4;
    const M_PPK_HASH_TABLE: u32 = 8;
    const STRIDE: u32 = 4;
    const STEP: u32 = 4;
    const SLOT_2: u32 = 8;
    const STEP_2: u32 = 8;
    const STEP_3: u32 = 0xc;
    let me = this.addr();
    let bucket = e.vcall(me, SLOT, &args![key]).u32();
    let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
    let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(STRIDE)));
    while item != 0 {
        let item_key = e.mem.u32(item.wrapping_add(STEP));
        if e.vcall(me, SLOT_2, &args![key, item_key]).bool() {
            let low = e.mem.u32(item.wrapping_add(STEP_2));
            e.mem.set_u32(value.addr(), low);
            let high = e.mem.u32(item.wrapping_add(STEP_3));
            e.mem.set_u32(value.addr().wrapping_add(STEP), high);
            return true;
        }
        item = e.mem.u32(item);
    }
    false
}

// Typed from 00994a80
pub fn get_stride_2(e: &mut Engine, index: u32) -> u32 {
    const STRIDE: u32 = 4;
    const GOALS: u32 = 0x011f_17a0;
    e.mem.u32(index.wrapping_mul(STRIDE).wrapping_add(GOALS))
}

// Typed from 009957f0
pub fn combatplanner_get_step_lists(e: &mut Engine, kind: u32) -> u32 {
    const STEP_LISTS: u32 = 0x011f_13d0;
    const STRIDE: u32 = 4;
    e.mem
        .u32(STEP_LISTS.wrapping_add(kind.wrapping_mul(STRIDE)))
}

// Typed from 009973a0
pub fn combat_location_initialize_word_count(e: &mut Engine, this: Ptr, other: Ptr) {
    const WORD_COUNT: u32 = 4;
    const P_REF: u32 = 0x10;
    const I_LOCATION: u32 = 0x14;
    const F_RADIUS: u32 = 0x18;
    const I_FLAGS: u32 = 0x1c;
    crate::dispatch::copy_words(e, other.addr(), this.addr(), WORD_COUNT);
    let reference = e.mem.u32(other.byte_add(P_REF).addr());
    e.mem.set_u32(this.byte_add(P_REF).addr(), reference);
    let location = e.mem.i32(other.byte_add(I_LOCATION).addr());
    e.mem.set_i32(this.byte_add(I_LOCATION).addr(), location);
    let radius = e.mem.f32(other.byte_add(F_RADIUS).addr());
    e.mem.set_f32(
        this.byte_add(F_RADIUS).addr(),
        engine_core::x87::x87_quiet(radius),
    );
    let flags = e.mem.u32(other.byte_add(I_FLAGS).addr());
    e.mem.set_u32(this.byte_add(I_FLAGS).addr(), flags);
}

// Typed from 00997480
pub fn combat_cover_location_update_count(e: &mut Engine, this: Ptr, other: Ptr) {
    const COUNT: u32 = 3;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const WORD_COUNT: u32 = 3;
    const FIELD_14: u32 = 0x14;
    const FIELD_68: u32 = 0x68;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_70: u32 = 0x70;
    const FIELD_74: u32 = 0x74;
    let (to, from) = (this.addr(), other.addr());
    for off in 0..COUNT {
        let byte = e.mem.u8(from + off);
        e.mem.set_u8(to + off, byte);
    }
    crate::dispatch::copy_words(e, from + FIELD_4, to + FIELD_4, 1);
    crate::dispatch::copy_words(e, from + FIELD_8, to + FIELD_8, WORD_COUNT);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_4430,
        crate::pathing::cover_request::cover_location_assign(
            e,
            crate::word_as(to + FIELD_14),
            crate::word_as(from + FIELD_14)
        )
    );
    crate::dispatch::copy_words(e, from + FIELD_68, to + FIELD_68, 1);
    crate::dispatch::copy_words(e, from + FIELD_6C, to + FIELD_6C, 1);
    crate::dispatch::copy_words(e, from + FIELD_70, to + FIELD_70, 1);
    let half = e.mem.u16(from + FIELD_74);
    e.mem.set_u16(to + FIELD_74, half);
}

// Typed from 00997520
pub fn combat_cover_search_info_update_word_count(e: &mut Engine, this: Ptr, other: Ptr) {
    const WORD_COUNT: u32 = 3;
    const FIELD_C: u32 = 0xc;
    const F_RADIUS: u32 = 0x18;
    const F_TIME_STAMP: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const I_PREVIOUS_COVER_LOCATION_KEY: u32 = 0x30;
    const E_PREVIOUS_COVER_STATE: u32 = 0x34;
    const B_USED_LAST_SEEN_LOCATION: u32 = 0x38;
    if other.is_null() {
        e.inline_helper().call(0x0099_75c0, &args![this]);
        return;
    }
    crate::dispatch::copy_words(e, other.addr(), this.addr(), WORD_COUNT);
    crate::dispatch::copy_words(e, other.addr() + FIELD_C, this.addr() + FIELD_C, WORD_COUNT);
    let radius = e.mem.f32(other.byte_add(F_RADIUS).addr());
    e.mem.set_f32(
        this.byte_add(F_RADIUS).addr(),
        engine_core::x87::x87_quiet(radius),
    );
    let stamp = e.mem.u32(other.byte_add(F_TIME_STAMP).addr());
    e.mem.set_u32(this.byte_add(F_TIME_STAMP).addr(), stamp);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_3780,
        crate::ai::combat_groups::pathing_cover_location_invoke_element_target(
            e,
            crate::word_as(other.addr() + FIELD_20),
            crate::word_as(this.addr() + FIELD_20)
        )
    );
    let key = e
        .mem
        .u32(other.byte_add(I_PREVIOUS_COVER_LOCATION_KEY).addr());
    e.mem
        .set_u32(this.byte_add(I_PREVIOUS_COVER_LOCATION_KEY).addr(), key);
    let state = e.mem.u32(other.byte_add(E_PREVIOUS_COVER_STATE).addr());
    e.mem
        .set_u32(this.byte_add(E_PREVIOUS_COVER_STATE).addr(), state);
    let used_at = B_USED_LAST_SEEN_LOCATION;
    let used = e.mem.u8(other.addr() + used_at);
    e.mem.set_u8(this.addr() + used_at, used);
}

// Typed from 0099aa80
pub fn pathing_cover_location_pathing_cover_location(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    const RECORD: u32 = 0x0106_cbc0;
    const FIELD_28: u32 = 0x28;
    const WORD_COUNT: u32 = 3;
    const FIELD_34: u32 = 0x34;
    const FIELD_40: u32 = 0x40;
    const FIRST: u32 = 0x4c;
    const COUNT: u32 = 0x53;
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006d_cc40,
        crate::pathing::location::copy(e, crate::word_as(this), crate::word_as(other))
    );
    let (to, from) = (this.addr(), other.addr());
    e.mem.set_u32(to, RECORD);
    crate::dispatch::copy_words(e, from + FIELD_28, to + FIELD_28, WORD_COUNT);
    crate::dispatch::copy_words(e, from + FIELD_34, to + FIELD_34, WORD_COUNT);
    crate::dispatch::copy_words(e, from + FIELD_40, to + FIELD_40, WORD_COUNT);
    for off in FIRST..COUNT {
        let byte = e.mem.u8(from + off);
        e.mem.set_u8(to + off, byte);
    }
    this
}

// Typed from 0099ab50
pub fn combatstate_test_time_stamp_elapsed(e: &mut Engine, this: Ptr, out: Ptr) -> bool {
    const ARGUMENT: u32 = 0x98;
    const HUNDRED_TWENTY_DOUBLE: u32 = 0x0107_18b8;
    const ARGUMENT_2: u32 = 0x84;
    const WORD_COUNT: u32 = 3;
    if component_target(e, this) == 0 {
        return false;
    }
    let elapsed = e
        .call(0x0043_5e00, &args![this.addr().wrapping_add(ARGUMENT)])
        .f64();
    let limit = e.mem.f64(HUNDRED_TWENTY_DOUBLE);
    if elapsed > limit {
        return false;
    }
    crate::dispatch::copy_words(
        e,
        this.addr().wrapping_add(ARGUMENT_2),
        out.addr(),
        WORD_COUNT,
    );
    true
}

// Typed from 0099cb00
pub fn combatstate_test_frame_bytes(e: &mut Engine, location: u32, points: u32) -> bool {
    const FRAME_BYTES: u32 = 0xc;
    const WORD_COUNT: u32 = 3;
    const FIELD_1: u32 = 1;
    e.with_stack(FRAME_BYTES, |e, point| {
        let mut index = 0u32;
        while index
            < (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_ddc0,
                engine_core::typed::leaf::word_at_8(e, points)
            ))
        {
            let source = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_7af0,
                crate::pathing::navmesh::entry_12_of(
                    e,
                    crate::word_as(points),
                    crate::word_as(index)
                )
            );
            crate::dispatch::copy_words(e, source, point.addr(), WORD_COUNT);
            if engine_core::typed_call!(crate::ai::FAMILY, 0x0099_cc60, crate::ai::combat_procedures::combatstate_test_frame_bytes(e, crate::word_as(location), crate::word_as(point), crate::word_as(0u32)); words location, point, 0u32)
            {
                return true;
            }
            index += FIELD_1;
        }
        false
    })
}

// Typed from 0099e010
pub fn combatstate_initialize_step(e: &mut Engine, this: Ptr, point: Ptr) {
    const STEP: u32 = 0xe0;
    const WORD_COUNT: u32 = 3;
    crate::dispatch::copy_words(e, point.addr(), this.addr().wrapping_add(STEP), WORD_COUNT);
}

// Typed from 0099e060
pub fn pathing_cover_location_test_operator_new(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    point: u32,
    kind: u32,
    radius: f32,
    flags: u32,
) -> bool {
    const ARGUMENT: u32 = 0x78;
    const P_SECONDARY_COVER_LOCATION: u32 = 0xe8;
    const FRAME_BYTES: u32 = 0x20;
    const ARGUMENT_2: u32 = 0x128;
    const FIELD_14: u32 = 0x14;
    const FIELD_68: u32 = 0x68;
    const FIELD_6C: u32 = 0x6c;
    engine_core::typed_call!(crate::ai::FAMILY, 0x009a_0470, crate::ai::combat_decisions::combat_state_clear_secondary_cover_location(e, crate::word_as(this), crate::word_as(0u8)); inline);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let cover = if block != 0 {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006d_3150,
            crate::pathing::pathfind_cover::combat_cover_location_new(e, crate::word_as(block))
        )
        .addr()
    } else {
        0u32
    };
    e.mem
        .set_u32(this.byte_add(P_SECONDARY_COVER_LOCATION).addr(), cover);
    e.with_stack(FRAME_BYTES, |e, location| {
        engine_core::typed_call!(
            super::FAMILY,
            0x0097_ee20,
            super::methods::bgs_world_location_initialize(e, crate::word_as(location))
        );
        let cover = e.mem.u32(this.byte_add(P_SECONDARY_COVER_LOCATION).addr());
        let found = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::ai::FAMILY, 0x0099_d030, crate::ai::combat_decisions::find_available_cover(e, crate::word_as(this), crate::word_as(this.addr().wrapping_add(ARGUMENT_2)), crate::word_as(cover), crate::word_as(location.addr()), crate::word_as(kind), crate::word_as(point), crate::word_as(engine_core::x87::x87_quiet(radius)), crate::word_as(flags)); inline)).bool();
        if !found {
            engine_core::typed_call!(crate::ai::FAMILY, 0x009a_0470, crate::ai::combat_decisions::combat_state_clear_secondary_cover_location(e, crate::word_as(this), crate::word_as(0u8)); inline);
            return false;
        }
        let cover = e.mem.u32(this.byte_add(P_SECONDARY_COVER_LOCATION).addr());
        let key = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_4570,
            crate::pathing::cover_request::cover_location_key(e, crate::word_as(cover + FIELD_14))
        );
        let cover = e.mem.u32(this.byte_add(P_SECONDARY_COVER_LOCATION).addr());
        e.mem.set_u32(cover + FIELD_68, key);
        let cover = e.mem.u32(this.byte_add(P_SECONDARY_COVER_LOCATION).addr());
        let reservation = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_4740,
            crate::pathing::cover_request::cover_owner_word(e, crate::word_as(cover + FIELD_14))
        );
        let cover = e.mem.u32(this.byte_add(P_SECONDARY_COVER_LOCATION).addr());
        e.mem.set_u32(cover + FIELD_6C, reservation);
        let cover = e.mem.u32(this.byte_add(P_SECONDARY_COVER_LOCATION).addr());
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_4430,
            crate::pathing::cover_request::cover_location_assign(
                e,
                crate::word_as(out),
                crate::word_as(cover + FIELD_14)
            )
        );
        true
    })
}

// Typed from 009aa120
pub fn get_stride_3(e: &mut Engine, this: Ptr) -> u32 {
    const STRIDE: u32 = 8;
    const STATE_NAMES: u32 = 0x011a_55b0;
    let kind = e.mem.u32(this.addr());
    e.mem
        .u32(kind.wrapping_mul(STRIDE).wrapping_add(STATE_NAMES))
}

// Typed from 009aa140
pub fn get_stride_4(e: &mut Engine, kind: u32) -> u32 {
    const STRIDE: u32 = 8;
    const STATE_NAMES: u32 = 0x011a_55b0;
    e.mem
        .u32(kind.wrapping_mul(STRIDE).wrapping_add(STATE_NAMES))
}

// Typed from 009aa340
pub fn update_list_remove(e: &mut Engine, this: Ptr, value: u32) {
    const FRAME_BYTES: u32 = 4;
    let mut node = this.addr();
    while node != 0 {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(slot);
        if (entry != 0)
            && ((engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, entry)
            )) == value)
        {
            let entry = e.with_stack(FRAME_BYTES, |e, local| {
                e.mem.set_u32(local.addr(), entry);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(node),
                        crate::word_as(local)
                    )
                );
                e.mem.u32(local.addr())
            });
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(entry))
            );
            return;
        }
        node = engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_d990,
            crate::env::trap::next_trigger(e, crate::word_as(node))
        );
    }
}

// Typed from 009aa3b0
pub fn test_node_next(e: &mut Engine, this: Ptr, kind: u32, value: u32) -> bool {
    let mut node = this.addr();
    while node != 0 {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(slot);
        if (entry != 0)
            && engine_core::typed_call!(
                super::FAMILY,
                0x009a_a250,
                super::operations::state_matches_kind_and_value(
                    e,
                    crate::word_as(Ptr::<()>::new(entry)),
                    crate::word_as(kind),
                    crate::word_as(value)
                )
            )
        {
            return true;
        }
        node = engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_d990,
            crate::env::trap::next_trigger(e, crate::word_as(node))
        );
    }
    false
}

// Typed from 009aa410
pub fn test_node_next_2(e: &mut Engine, this: Ptr, kind: u32, out: u32) -> bool {
    let mut node = this.addr();
    while node != 0 {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(slot);
        if (entry != 0)
            && ((engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, entry)
            )) == kind)
        {
            let value = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, entry)
            );
            e.mem.set_u32(out, value);
            return true;
        }
        node = engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_d990,
            crate::env::trap::next_trigger(e, crate::word_as(node))
        );
    }
    false
}

// Typed from 009aae10
pub fn invoke_state_value(e: &mut Engine, this: Ptr, kind: u32, value: u32) {
    const STRIDE: u32 = 8;
    const STATE_IS_BITS: u32 = 0x011a_55b4;
    if e.mem
        .u8(kind.wrapping_mul(STRIDE).wrapping_add(STATE_IS_BITS))
        != 0
    {
        let current = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005b_d5c0,
            crate::scripts::components::tesscriptfunctions_get_stride(
                e,
                crate::word_as(this),
                crate::word_as(kind)
            )
        );
        let bits = 1u32.wrapping_shl(value) | current;
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_ad00,
            super::components::combatworldstate_set_stride(
                e,
                crate::word_as(this),
                crate::word_as(kind),
                crate::word_as(bits)
            )
        );
    } else {
        engine_core::typed_call!(
            super::FAMILY,
            0x009a_ad00,
            super::components::combatworldstate_set_stride(
                e,
                crate::word_as(this),
                crate::word_as(kind),
                crate::word_as(value)
            )
        );
    }
}

// Typed from 009b0d70
pub fn explosion_invoke_record(e: &mut Engine, this: Ptr, target: Ptr, magnitude: f32) {
    const RECORD: u32 = 0x011d_1188;
    const SLOT: u32 = 0x1f4;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const SLOT_2: u32 = 0x418;
    if target.is_null()
        || ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, target)
        )) == 0)
    {
        return;
    }
    let setting = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(RECORD))
    );
    if e.mem.f32(setting) < magnitude {
        let process = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, target)
        );
        let position = e.vcall(this.addr(), SLOT, &args![]).u32();
        let words = [
            e.mem.u32(position),
            e.mem.u32(position + FIELD_4),
            e.mem.u32(position + FIELD_8),
        ];
        e.vcall(
            process,
            SLOT_2,
            &args![target, words[0], words[1], words[2], 0.0f32],
        );
    }
}

// Typed from 009d33e0
pub fn fired_projectile(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const E_STATE: u32 = 0x10;
    const P_COMBAT_CONTROLLER: u32 = 4;
    const WAIT_BEHIND_COVER_TIMER: u32 = 0x3c;
    const CASE: u32 = 2;
    const VALUE: u32 = 4;
    const FIRING_OUT_OF_COVER_TIMER: u32 = 0x4c;
    let t = this.addr();
    match e.mem.u32(this.byte_add(E_STATE).addr()) {
        1 => {
            let wait = {
                let controller =
                    (Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr()))).addr();
                let style = engine_core::typed_call!(
                    super::FAMILY,
                    0x0098_0070,
                    super::fields::combatcontroller_read_u32_at_f4(e, crate::word_as(controller))
                );
                crate::native::to_float(
                    e.inline_helper()
                        .call(0x009d_32e0, &engine_core::args![style])
                        .f64(),
                )
                .to_bits()
            };
            engine_core::typed_call!(
                super::FAMILY,
                0x008d_7f40,
                super::methods::highprocess_update_clock(
                    e,
                    crate::word_as(t + WAIT_BEHIND_COVER_TIMER),
                    crate::word_as(wait)
                )
            );
        }
        CASE => {
            let attacker = engine_core::typed_call!(
                super::FAMILY,
                0x0099_6de0,
                super::operations::combat_procedure_get_attacker(e, crate::word_as(t))
            );
            engine_core::typed_call!(
                super::FAMILY,
                0x008b_3ab0,
                super::actor_pathing::stop_moving(e, crate::word_as(attacker))
            );
            engine_core::typed_call!(
                super::FAMILY,
                0x0099_6ea0,
                super::operations::combat_procedure_clear_look_at_target(e, crate::word_as(t))
            );
            e.mem.set_u32(this.byte_add(E_STATE).addr(), VALUE);
            let fire = {
                let controller =
                    (Ptr::<()>::new(e.mem.u32(this.byte_add(P_COMBAT_CONTROLLER).addr()))).addr();
                let style = engine_core::typed_call!(
                    super::FAMILY,
                    0x0098_0070,
                    super::fields::combatcontroller_read_u32_at_f4(e, crate::word_as(controller))
                );
                crate::native::to_float(
                    e.inline_helper()
                        .call(0x009d_3340, &engine_core::args![style])
                        .f64(),
                )
                .to_bits()
            };
            engine_core::typed_call!(
                super::FAMILY,
                0x008d_7f40,
                super::methods::highprocess_update_clock(
                    e,
                    crate::word_as(t + FIRING_OUT_OF_COVER_TIMER),
                    crate::word_as(fire)
                )
            );
        }
        _ => {}
    };
}

// Typed from 009e55e0
pub fn detailedactorpathhandler_query_dword_at_18(e: &mut Engine, actor: Ptr) -> u32 {
    const SLOT: u32 = 0x27c;
    const SLOT_2: u32 = 0x280;
    const ACQUIRE_TABLE: u32 = 0x011a_3ff0;
    const STRIDE: u32 = 4;
    const LIMIT: u32 = 6;
    const SLOT_3: u32 = 0x128;
    const SLOT_4: u32 = 0x100;
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, actor)
    );
    if object == 0 {
        return 0;
    }
    let first = e.vcall(object, SLOT, &args![]).u32();
    if first == 0 {
        return 0;
    }
    let row = engine_core::typed_call!(
        super::FAMILY,
        0x0096_11e0,
        super::actor_frame::word_at_18(e, crate::word_as(first))
    );
    let column = e.vcall(object, SLOT_2, &args![]).u32();
    let table = e
        .mem
        .u32(ACQUIRE_TABLE.wrapping_add(row.wrapping_mul(STRIDE)));
    if e.mem.u32(table.wrapping_add(column.wrapping_mul(STRIDE))) != LIMIT {
        return 0;
    }
    let reference = e.vcall(object, SLOT_3, &args![]).u32();
    if (reference != 0) && e.vcall(reference, SLOT_4, &args![]).bool() {
        reference
    } else {
        0
    }
}

// Typed from 009e6870
pub fn detailedactorpathhandler_initialize_word_count(
    e: &mut Engine,
    this: Ptr,
    point: Ptr,
    radius: f32,
    weight: f32,
    node_type: u32,
) -> Ptr {
    const WORD_COUNT: u32 = 3;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    crate::dispatch::copy_words(e, point.addr(), this.addr(), WORD_COUNT);
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.addr() + FIELD_C)
    );
    e.mem
        .set_f32(this.addr() + FIELD_18, engine_core::x87::x87_quiet(radius));
    e.mem
        .set_f32(this.addr() + FIELD_1C, engine_core::x87::x87_quiet(weight));
    e.mem.set_u32(this.addr() + FIELD_20, node_type);
    this
}

// Typed from 009ea6a0
pub fn player_mover_revert(e: &mut Engine, this: Ptr, buffer: u32) {
    const UNSET_POINT: u32 = 0x011f_426c;
    const SIDE_VEC: u32 = 0x88;
    const WORD_COUNT: u32 = 3;
    const MOVE_MODE: u32 = 0x94;
    const MINUS_ONE: u32 = 0x0101_2054;
    const F_MIN_TURN_TIME: u32 = 0x9c;
    const LAST_TURN_DIR: u32 = 0x98;
    engine_core::typed_call!(
        super::FAMILY,
        0x009d_fb80,
        super::actor_mover::revert(e, crate::word_as(this), crate::word_as(buffer))
    );
    crate::dispatch::copy_words(e, UNSET_POINT, this.byte_add(SIDE_VEC).addr(), WORD_COUNT);
    e.mem.set_u32(this.byte_add(MOVE_MODE).addr(), 0);
    let minus_one = engine_core::x87::x87_quiet(e.mem.f32(MINUS_ONE));
    e.mem
        .set_f32(this.byte_add(F_MIN_TURN_TIME).addr(), minus_one);
    e.mem.set_u32(this.byte_add(LAST_TURN_DIR).addr(), 0);
}

// Typed from 009eb120
pub fn virtual_actor_path_handler_compute_approximate_location(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    _unused_2: u32,
) -> u32 {
    component_copy_actor_position(e, this, out);
    out
}

// Typed from 009eb160
pub fn virtual_actor_path_handler_get_next_node_location(
    e: &mut Engine,
    this: Ptr,
    out: u32,
) -> u32 {
    const FIELD_C: u32 = 0xc;
    const I_CURRENT_NODE_INDEX: u32 = 0x14;
    let path = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_C)
    );
    if engine_core::typed_call!(
        super::FAMILY,
        0x008b_6800,
        super::actor_steps::count_at_20(e, crate::word_as(path))
    ) == 0
    {
        component_copy_actor_position(e, this, out);
        return out;
    }
    let next = e
        .mem
        .u32(this.byte_add(I_CURRENT_NODE_INDEX).addr())
        .wrapping_add(1);
    let node = if next < component_path_node_count(e, this) {
        let next = e
            .mem
            .u32(this.byte_add(I_CURRENT_NODE_INDEX).addr())
            .wrapping_add(1);
        let path = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_C)
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_78b0,
            crate::pathing::search::solution_node(e, crate::word_as(path), crate::word_as(next))
        )
    } else {
        let path = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_C)
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x009d_db30,
            super::actor_mover::last_node(e, crate::word_as(path))
        )
    };
    let part = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(node))
    );
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005c_3420,
        crate::scripts::quest_commands::copy_position_words(
            e,
            crate::word_as(part),
            crate::word_as(out)
        )
    ))
    .ptr::<()>();
    out
}

// Typed from 009eb230
pub fn virtual_actor_path_handler_get_node_location(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    out: u32,
) -> bool {
    const FIELD_C: u32 = 0xc;
    const FRAME_BYTES: u32 = 0xc;
    const WORD_COUNT: u32 = 3;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_C)
    )) == 0
    {
        return false;
    }
    if index >= component_path_node_count(e, this) {
        return false;
    }
    e.with_stack(FRAME_BYTES, |e, local| {
        let path = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_C)
        );
        let node = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_78b0,
            crate::pathing::search::solution_node(e, crate::word_as(path), crate::word_as(index))
        );
        let part = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(node))
        );
        let point = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005c_3420,
            crate::scripts::quest_commands::copy_position_words(
                e,
                crate::word_as(part),
                crate::word_as(local)
            )
        ))
        .ptr::<()>()
        .addr();
        crate::dispatch::copy_words(e, point, out, WORD_COUNT);
    });
    true
}

// Typed from 009ec780
pub fn alarmpackage_invoke_package_copy(e: &mut Engine, this: Ptr, form: u32) {
    const CRIMES: u32 = 0x80;
    const ALARM_PACKAGE_TYPE: u32 = 0x011a_39c8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_3290,
        crate::forms::package::copy(e, crate::word_as(this), crate::word_as(form))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(this.addr() + CRIMES))
    );
    let source = component_cast(e, form, ALARM_PACKAGE_TYPE);
    if source == 0 {
        return;
    }
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_30e0,
        crate::forms::fields::tesrace_member_address_at_80(e, crate::word_as(source))
    )
    .addr();
    while node != 0 {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(slot) == 0 {
            break;
        }
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        crate::forms::unplaced_a_005::prepend(e, this.addr() + CRIMES, item);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 009ecec0
pub fn alarm_package_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const CRIMES: u32 = 0x80;
    const FRAME_BYTES: u32 = 4;
    const FIELD_1: u32 = 1;
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const FIELD_2: u32 = 2;
    const ARGUMENT: u32 = 2;
    let mut count = 0u32;
    let mark = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    let mut node = this.addr().wrapping_add(CRIMES);
    e.with_stack(FRAME_BYTES, |e, entry| {
        let entry = entry.addr();
        while node != 0 {
            let slot = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            let crime = e.mem.u32(slot);
            if crime != 0 {
                let crime_type = (engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0072_6070,
                    engine_core::typed::leaf::word_at_4(e, crime)
                ))
                .to_le_bytes()[0];
                e.mem.set_u8(entry + FIELD_1, crime_type);
                let index = e
                    .call(
                        0x0097_2740,
                        &args![
                            PROCESS_LISTS,
                            i32::from(i8::from_ne_bytes(crime_type.to_ne_bytes())),
                            crime
                        ],
                    )
                    .u16();
                e.mem.set_u16(entry + FIELD_2, index);
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0086_5e50,
                    crate::save::savegame_buffer::save_bytes(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(entry + FIELD_1),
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
                        crate::word_as(entry + FIELD_2),
                        crate::word_as(ARGUMENT),
                        0u32
                    )
                );
                count = count.wrapping_add(1);
            }
            node = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, node)
            );
        }
    });
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(mark)
        )
    );
}

// Typed from 009f3610
pub fn patrol_actor_package_data_init_load_game(e: &mut Engine, this: Ptr, source: u32) {
    const REFERENCES: u32 = 0x1c;
    const FORM_TYPE: u32 = 0x0118_3028;
    const REFERENCE_TYPE: u32 = 0x0118_41cc;
    const I_CURRENT_REFERENCE: u32 = 0x34;
    const SLOT: u32 = 0xc;
    const P_ACTOR: u32 = 0x10;
    const P_PACKAGE: u32 = 0x14;
    const P_PACKAGE_DATA: u32 = 0x18;
    const SLOT_2: u32 = 0x1f4;
    const B_CIRCULAR_ARRAY: u32 = 0x2c;
    let mut size = component_array_size(e, this);
    let mut index = 0u32;
    while index < size {
        let slot = e
            .call(
                0x006a_7ad0,
                &args![this.addr().wrapping_add(REFERENCES), index],
            )
            .u32();
        let id = e.mem.u32(slot);
        let reference = if id != 0 {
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
                    crate::word_as(FORM_TYPE),
                    crate::word_as(REFERENCE_TYPE),
                    0u32
                )
            )
        } else {
            0u32
        };
        e.mem.set_u32(slot, reference);
        let reference = e.mem.u32(slot);
        if reference != 0 {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_4db0, crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(reference), 1u8); words reference, 1u32);
        } else {
            let current = e.mem.u32(this.byte_add(I_CURRENT_REFERENCE).addr());
            let current = if current != 0 { current - 1 } else { 0u32 };
            e.mem
                .set_u32(this.byte_add(I_CURRENT_REFERENCE).addr(), current);
            engine_core::typed_call!(
                super::FAMILY,
                0x009a_4320,
                super::methods::bs_simple_array_body_part_move_items(
                    e,
                    crate::word_as(this.addr().wrapping_add(REFERENCES)),
                    crate::word_as(index),
                    1u32
                )
            );
            index = index.wrapping_sub(1);
            size = size.wrapping_sub(1);
        }
        index = index.wrapping_add(1);
    }
    let actor = e.vcall(source, SLOT, &args![]).u32();
    e.mem.set_u32(this.byte_add(P_ACTOR).addr(), actor);
    let package = e.mem.u32(this.byte_add(P_PACKAGE).addr());
    if package == 0 {
        return;
    }
    if e.mem.u32(this.byte_add(P_PACKAGE_DATA).addr()) == 0 {
        let package = e.mem.u32(this.byte_add(P_PACKAGE).addr());
        let data = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_5920,
            crate::forms::package::patrol_data(e, crate::word_as(package))
        );
        e.mem.set_u32(this.byte_add(P_PACKAGE_DATA).addr(), data);
    }
    let current = e.mem.u32(this.byte_add(I_CURRENT_REFERENCE).addr());
    if e.inline_helper()
        .call(0x009f_30d0, &engine_core::args![this, current])
        .u8()
        == 0
    {
        let actor = e.mem.u32(this.byte_add(P_ACTOR).addr());
        let position = e.vcall(actor, SLOT_2, &args![]).u32();
        e.inline_helper().call(0x009f_31c0, &args![this, position]);
    }
    if component_array_is_empty(e, this) || (e.mem.u8(this.byte_add(B_CIRCULAR_ARRAY).addr()) == 0)
    {
        return;
    }
    let current = e.mem.u32(this.byte_add(I_CURRENT_REFERENCE).addr());
    let reference = component_reference_at(e, this, current);
    let extra = component_extra_data(e, reference);
    if extra != 0 {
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
    }
}

// Typed from 009f4640
pub fn sandboxpackage_get_procedure_types(e: &mut Engine, this: Ptr) -> u32 {
    const PROCEDURE_TYPES: u32 = 0x0109_35dc;
    const STRIDE: u32 = 4;
    let procedure = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    );
    if procedure == u32::MAX {
        return u32::MAX;
    }
    let procedure = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    );
    e.mem
        .u32(PROCEDURE_TYPES.wrapping_add(procedure.wrapping_mul(STRIDE)))
}

// Typed from 009f72f0
pub fn spectator_package_spectator_package(e: &mut Engine, this: Ptr) -> Ptr {
    const SPECTATOR_PACKAGE_VTABLE: u32 = 0x0109_381c;
    const EVENT_CENTER: u32 = 0x94;
    const POINT: u32 = 0x011f_426c;
    const WORD_COUNT: u32 = 3;
    const THREAT_INFO_LIST: u32 = 0xa0;
    const ARGUMENT: u32 = 0x20;
    const DEBUG_GEOMETRY: u32 = 0xb0;
    const ARGUMENT_2: u32 = 0x18;
    const LAST_PATH_REQUEST_TIME: u32 = 0x80;
    const CONVERSATION_TIMER: u32 = 0x88;
    const EVENT_RADIUS: u32 = 0x8c;
    const FLAG_COMPLETED: u32 = 0x90;
    const ARGUMENT_3: u32 = 0xf;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_07c0,
        crate::forms::package::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, SPECTATOR_PACKAGE_VTABLE);
    crate::dispatch::copy_words(e, POINT, base + EVENT_CENTER, WORD_COUNT);
    engine_core::typed_call!(
        super::FAMILY,
        0x009f_8ae0,
        super::operations::spectatorpackage_construct(
            e,
            crate::word_as(Ptr::<()>::new(base + THREAT_INFO_LIST)),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + DEBUG_GEOMETRY),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_0fc0,
        crate::forms::package::set_pack_type(e, crate::word_as(this), crate::word_as(ARGUMENT_2))
    );
    e.mem.set_u32(base + LAST_PATH_REQUEST_TIME, 0);
    e.mem.set_u32(
        base + CONVERSATION_TIMER,
        crate::native::to_float(0.0f64).to_bits(),
    );
    e.mem.set_u32(
        base + EVENT_RADIUS,
        crate::native::to_float(0.0f64).to_bits(),
    );
    e.mem.set_u8(base + FLAG_COMPLETED, 0);
    engine_core::typed_call!(
        super::FAMILY,
        0x0098_4f60,
        super::fields::write_u32_at_18(e, crate::word_as(this), crate::word_as(ARGUMENT_3))
    );
    this
}

// Typed from 009f7500
pub fn tes_package_update_package_copy(e: &mut Engine, this: Ptr, other: Ptr) {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_SPECTATOR_PACKAGE: u32 = 0x011a_5fd8;
    const LAST_PATH_REQUEST_TIME: u32 = 0x80;
    const TIMER: u32 = 0x84;
    const CONVERSATION_TIMER: u32 = 0x88;
    const EVENT_RADIUS: u32 = 0x8c;
    const EVENT_CENTER: u32 = 0x94;
    const WORD_COUNT: u32 = 3;
    const FLAG_COMPLETED: u32 = 0x90;
    const THREAT_INFO_LIST: u32 = 0xa0;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_3290,
        crate::forms::package::copy(e, crate::word_as(this), crate::word_as(other))
    );
    let source = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_SPECTATOR_PACKAGE),
            0u32
        )
    );
    if source == 0 {
        return;
    }
    let time = e.mem.u32(source + LAST_PATH_REQUEST_TIME);
    e.mem.set_u32(base + LAST_PATH_REQUEST_TIME, time);
    for offset in [TIMER, CONVERSATION_TIMER, EVENT_RADIUS] {
        let value = {
            let address = source + offset;
            engine_core::x87::x87_quiet_bits(e.mem.u32(address))
        };
        e.mem.set_u32(base + offset, value);
    }
    crate::dispatch::copy_words(e, source + EVENT_CENTER, base + EVENT_CENTER, WORD_COUNT);
    let completed = e.mem.u8(source + FLAG_COMPLETED);
    e.mem.set_u8(base + FLAG_COMPLETED, completed);
    let count = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, source + THREAT_INFO_LIST)
    );
    engine_core::typed_call!(super::FAMILY, 0x009f_8b30, super::actor_state::spectatorpackage_update_threats_construct(e, crate::word_as(Ptr::<()>::new(base + THREAT_INFO_LIST)), crate::word_as(count), crate::word_as(1u8)); inline);
    let mut index: i32 = 0;
    while index < i32::from_ne_bytes(count.to_ne_bytes()) {
        let from = component_threat_at(
            e,
            Ptr::<()>::new(source),
            u32::from_ne_bytes(index.to_ne_bytes()),
        );
        let to = component_threat_at(e, this, u32::from_ne_bytes(index.to_ne_bytes()));
        engine_core::typed_call!(
            super::FAMILY,
            0x009f_7630,
            spectatorpackage_initialize(
                e,
                crate::word_as(Ptr::<()>::new(to)),
                crate::word_as(Ptr::<()>::new(from))
            ); inline);
        index = index.wrapping_add(1);
    }
}

// Typed from 009f7630
pub fn spectatorpackage_initialize(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    const WORD_COUNT: u32 = 4;
    const THREAT_RADIUS: u32 = 0x10;
    const THREAT_SOURCE_POSITION: u32 = 0x14;
    const WORD_COUNT_2: u32 = 3;
    const THREAT_TARGET_POSITION: u32 = 0x20;
    const THREAT_HAS_SOURCE: u32 = 0x2c;
    const THREAT_HAS_TARGET: u32 = 0x2d;
    const THREAT_DEBUG_GEOMETRY: u32 = 0x30;
    let (to, from) = (this.addr(), other.addr());
    crate::dispatch::copy_words(e, from, to, WORD_COUNT);
    let radius = {
        let address = from + THREAT_RADIUS;
        engine_core::x87::x87_quiet_bits(e.mem.u32(address))
    };
    e.mem.set_u32(to + THREAT_RADIUS, radius);
    crate::dispatch::copy_words(
        e,
        from + THREAT_SOURCE_POSITION,
        to + THREAT_SOURCE_POSITION,
        WORD_COUNT_2,
    );
    crate::dispatch::copy_words(
        e,
        from + THREAT_TARGET_POSITION,
        to + THREAT_TARGET_POSITION,
        WORD_COUNT_2,
    );
    let has_source = e.mem.u8(from + THREAT_HAS_SOURCE);
    e.mem.set_u8(to + THREAT_HAS_SOURCE, has_source);
    let has_target = e.mem.u8(from + THREAT_HAS_TARGET);
    e.mem.set_u8(to + THREAT_HAS_TARGET, has_target);
    engine_core::typed_call!(
        super::FAMILY,
        0x006e_5cc0,
        super::movement::ni_pointer_assign(
            e,
            crate::word_as(to + THREAT_DEBUG_GEOMETRY),
            crate::word_as(from + THREAT_DEBUG_GEOMETRY)
        )
    );
    this
}

// Typed from 009f8300
pub fn spectatorpackage_initialize_event_center(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const EVENT_CENTER: u32 = 0x94;
    const WORD_COUNT: u32 = 3;
    crate::dispatch::copy_words(e, this.addr() + EVENT_CENTER, out.addr(), WORD_COUNT);
    out
}

// Typed from 009f8570
pub fn spectatorpackage_query_allocate(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT: u32 = 0x18;
    const THREAT_INFO_LIST: u32 = 0xa0;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let array = if block != 0 {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_3850,
            crate::pathing::requests::avoid_array_derived_new(e, crate::word_as(block))
        )
        .addr()
    } else {
        0u32
    };
    let count = i32::from_ne_bytes(
        (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, this.addr() + THREAT_INFO_LIST)
        ))
        .to_ne_bytes(),
    );
    let mut index: i32 = 0;
    while index < count {
        let threat = component_threat_at(e, this, u32::from_ne_bytes(index.to_ne_bytes()));
        let size = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, array)
        );
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_3ad0, crate::pathing::requests::avoid_array_set_size(e, crate::word_as(array), crate::word_as(size.wrapping_add(1)), 1u8); words array, size.wrapping_add(1), 1u32);
        let element = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_1400,
            crate::pathing::pov_search::element_24_forward(
                e,
                crate::word_as(array),
                crate::word_as(size)
            )
        );
        engine_core::typed_call!(
            super::FAMILY,
            0x009f_6f30,
            super::actor_state::spectatorpackage_update_threat_target_position(
                e,
                crate::word_as(Ptr::<()>::new(threat)),
                crate::word_as(Ptr::<()>::new(element))
            ); inline);
        index = index.wrapping_add(1);
    }
    Ptr::<()>::new(array)
}

fn component_current_version(e: &mut Engine) -> u32 {
    const TES_SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    let save = e.mem.u32(TES_SAVE_LOAD_GAME);
    u32::from(engine_core::typed_call!(
        super::FAMILY,
        0x008d_f040,
        super::fields::highprocess_read_u8_at_80(e, crate::word_as(save))
    ))
}

fn component_new_modifier(e: &mut Engine, kind: u8, value_bits: u32) -> u32 {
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
        e.inline_helper()
            .call(
                0x0093_75b0,
                &engine_core::args![Ptr::<()>::new(block), kind, f32::from_bits(value_bits)],
            )
            .ptr::<()>()
            .addr()
    }
}

fn component_slot(index: u32, buffer: u32) -> u32 {
    const STRIDE: u32 = 4;
    buffer.wrapping_add(index.wrapping_mul(STRIDE))
}

fn component_x87_compare(st0: f64, operand: f64) -> u8 {
    const VALUE: u8 = 0x45;
    const VALUE_2: u8 = 0x40;
    if st0.is_nan() || operand.is_nan() {
        VALUE
    } else if st0 > operand {
        0
    } else if st0 < operand {
        1
    } else {
        VALUE_2
    }
}

fn component_setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    f32::from_bits(engine_core::x87::x87_quiet_bits(e.mem.u32(value)))
}

fn component_element(array: Ptr, index: u32, e: &mut Engine) -> u32 {
    const P_BUFFER: u32 = 4;
    const STRIDE: u32 = 8;
    e.mem
        .u32(array.byte_add(P_BUFFER).addr())
        .wrapping_add(index.wrapping_mul(STRIDE))
}

fn component_item(base: u32, e: &mut Engine, index: u32) -> u32 {
    const SHIFT: u32 = 4;
    const ARRAY_BUFFER: u32 = 4;
    (index << SHIFT).wrapping_add(e.mem.u32(base + ARRAY_BUFFER))
}

fn component_at(frame: Ptr, offset: u32) -> u32 {
    const FIELD_A0: u32 = 0xa0;
    (frame.addr() + FIELD_A0) - offset
}

fn component_watchable_target(e: &mut Engine, this: Ptr) -> u32 {
    const THREAT_INFO_LIST: u32 = 0xa0;
    const SLOT: u32 = 0x100;
    let first = e
        .call(
            0x009f_8aa0,
            &args![Ptr::<()>::new(this.addr() + THREAT_INFO_LIST)],
        )
        .ptr::<()>();
    let target = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, first)
    );
    if (target != 0) && (e.vcall(target, SLOT, &args![]).u8() != 0) {
        target
    } else {
        0
    }
}

fn component_item_2(base: u32, e: &mut Engine, index: u32) -> u32 {
    const THREAT_SIZE: u32 = 0x34;
    const ARRAY_BUFFER: u32 = 4;
    index
        .wrapping_mul(THREAT_SIZE)
        .wrapping_add(e.mem.u32(base + ARRAY_BUFFER))
}

// Typed from 00926350
pub fn middle_high_process_get_char_controller_save_size(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
) -> u16 {
    const SLOT: u32 = 0x28c;
    const SLOT_2: u32 = 0x22c;
    const STEP: u16 = 4;
    const MASK: u32 = 0x800;
    const STEP_2: u16 = 0xc;
    const STEP_3: u16 = 0x10;
    const SLOT_3: u32 = 0x100;
    const LIMIT: u32 = 0x77;
    let mut size: u16 = 0;
    let controller = e.vcall(this.addr(), SLOT, &args![]).u32();
    if (controller != 0) && (!e.vcall(actor, SLOT_2, &args![0u32]).bool()) {
        size = size.wrapping_add(STEP).wrapping_add(STEP);
        let flags = component_controller_state_flags(e, controller, u32::MAX);
        size = size.wrapping_add(STEP);
        if (flags & MASK) != 0 {
            size = size.wrapping_add(STEP_2);
        }
        size = size
            .wrapping_add(STEP_3)
            .wrapping_add(STEP_3)
            .wrapping_add(STEP_2);
        if e.vcall(actor, SLOT_3, &args![]).bool() {
            size = size
                .wrapping_add(STEP)
                .wrapping_add(STEP)
                .wrapping_add(STEP);
        } else {
            size = size.wrapping_add(STEP).wrapping_add(STEP);
        }
        if component_current_version(e) >= LIMIT {
            size = size.wrapping_add(STEP).wrapping_add(STEP);
        }
    }
    size
}

// Typed from 00926490
pub fn middle_high_process_save_char_controller(e: &mut Engine, this: Ptr, actor: u32) {
    const SLOT: u32 = 0x28c;
    const SLOT_2: u32 = 0x22c;
    const TES_SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const FRAME_BYTES: u32 = 0x24;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const FIELD_3E0: u32 = 0x3e0;
    const ARGUMENT: u32 = 4;
    const FIELD_520: u32 = 0x520;
    const MASK: u32 = 0x800;
    const ARGUMENT_2: u32 = 0xc;
    const FIELD_4F0: u32 = 0x4f0;
    const ARGUMENT_3: u32 = 0x10;
    const FIELD_500: u32 = 0x500;
    const SLOT_3: u32 = 0x100;
    const FIELD_540: u32 = 0x540;
    const FIELD_544: u32 = 0x544;
    const FIELD_548: u32 = 0x548;
    const FIELD_54C: u32 = 0x54c;
    const LIMIT: u32 = 0x77;
    const FIELD_550: u32 = 0x550;
    const FIELD_558: u32 = 0x558;
    let controller = e.vcall(this.addr(), SLOT, &args![]).u32();
    if (controller == 0) || e.vcall(actor, SLOT_2, &args![0u32]).bool() {
        return;
    }
    let save = e.mem.u32(TES_SAVE_LOAD_GAME);
    e.with_stack(FRAME_BYTES, |e, locals| {
        let word = locals.addr();
        let flags_cell = word + FIELD_4;
        let position = word + FIELD_8;
        let velocity = word + FIELD_14;
        let value = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ca_9600,
            crate::dispatch::lifecycle::get_field_10(e, crate::word_as(controller + FIELD_3E0))
        );
        e.mem.set_u32(word, value);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save),
                crate::word_as(word),
                crate::word_as(ARGUMENT)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save),
                crate::word_as(controller + FIELD_520),
                crate::word_as(ARGUMENT)
            )
        );
        let flags = component_controller_state_flags(e, controller, u32::MAX);
        e.mem.set_u32(flags_cell, flags);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save),
                crate::word_as(flags_cell),
                crate::word_as(ARGUMENT)
            )
        );
        if (flags & MASK) != 0 {
            engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, position)
            );
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0081_2b00,
                crate::magic::magic_bolt_projectile::bhk_character_controller_get_position(
                    e,
                    crate::word_as(controller),
                    crate::word_as(position)
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(save),
                    crate::word_as(position),
                    crate::word_as(ARGUMENT_2)
                )
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save),
                crate::word_as(controller + FIELD_4F0),
                crate::word_as(ARGUMENT_3)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save),
                crate::word_as(controller + FIELD_500),
                crate::word_as(ARGUMENT_3)
            )
        );
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, velocity)
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_ca00,
            crate::scene::tree_contacts::character_velocity(
                e,
                crate::word_as(controller),
                crate::word_as(velocity)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save),
                crate::word_as(velocity),
                crate::word_as(ARGUMENT_2)
            )
        );
        if e.vcall(actor, SLOT_3, &args![]).bool() {
            for offset in [FIELD_540, FIELD_544, FIELD_548] {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0085_79b0,
                    crate::forms::operations::tessaveloadgame_invoke_memcpy(
                        e,
                        crate::word_as(save),
                        crate::word_as(controller + offset),
                        crate::word_as(ARGUMENT)
                    )
                );
            }
        } else {
            for offset in [FIELD_54C, FIELD_548] {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0085_79b0,
                    crate::forms::operations::tessaveloadgame_invoke_memcpy(
                        e,
                        crate::word_as(save),
                        crate::word_as(controller + offset),
                        crate::word_as(ARGUMENT)
                    )
                );
            }
        }
        if component_current_version(e) >= LIMIT {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(save),
                    crate::word_as(controller + FIELD_550),
                    crate::word_as(ARGUMENT)
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(save),
                    crate::word_as(controller + FIELD_558),
                    crate::word_as(ARGUMENT)
                )
            );
        }
    });
}

// Typed from 009287e0
pub fn middle_high_process_clear_furniture(e: &mut Engine, this: Ptr, actor: u32) {
    const FIELD_140: u32 = 0x140;
    const FIELD_144: u32 = 0x144;
    const SLOT: u32 = 0x1e4;
    const SLOT_2: u32 = 0x4c0;
    const ARGUMENT: u32 = 0x7f;
    const PLAYER: u32 = 0x011d_ea3c;
    let p = this.addr();
    let reference = e.mem.u32(p + FIELD_140);
    if reference != 0 {
        let index = u32::from(e.mem.u8(p + FIELD_144));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8020,
            crate::cell_refs::object_refr_p2::tes_object_refr_set_marker_used(
                e,
                crate::word_as(reference),
                crate::word_as(index),
                crate::word_as(0u32)
            )
        );
        if e.vcall(actor, SLOT, &args![]).u32() != 0 {
            let animation = e.vcall(actor, SLOT, &args![]).u32();
            engine_core::typed_call!(crate::animation::FAMILY, 0x0049_8910, crate::animation::special::special_idle_free(e, crate::word_as(animation), 1u8, 0u8); words animation, 1u32, 0u32);
        }
    }
    e.vcall(p, SLOT_2, &args![actor, 0u32, 0u32, ARGUMENT]);
    let player = e.mem.u32(PLAYER);
    if actor == player {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_98c0,
            crate::forms::lifecycle::tesfurniture_set_field_6e4(e, crate::word_as(player))
        );
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0092_c680,
        crate::ai::middle_high_process_p2::middle_high_process_clear_furniture_marker(
            e,
            crate::word_as(p)
        )
    );
}

// Typed from 009293b0
pub fn middle_high_process_add_attached_arrow(e: &mut Engine, this: Ptr, arrow: u32) {
    const FIELD_1AC: u32 = 0x1ac;
    const ARGUMENT: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    let p = this.addr();
    if arrow == 0 {
        return;
    }
    if e.mem.u32(p + FIELD_1AC) == 0 {
        let memory = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
        )
        .addr();
        let list = if memory != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x0096_a2d0,
                super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(memory))
            )
            .addr()
        } else {
            0u32
        };
        e.mem.set_u32(p + FIELD_1AC, list);
    }
    e.with_stack(FRAME_BYTES, |e, cell| {
        e.mem.set_u32(cell.addr(), arrow);
        let list = e.mem.u32(p + FIELD_1AC);
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::get_offset(e, crate::word_as(list), crate::word_as(cell))
        ) {
            crate::forms::unplaced_a_005::prepend(e, list, cell);
        }
    });
}

// Typed from 00929470
pub fn middle_high_process_remove_attached_arrow(e: &mut Engine, this: Ptr, arrow: u32) {
    const FIELD_1AC: u32 = 0x1ac;
    const FRAME_BYTES: u32 = 4;
    let p = this.addr();
    if (arrow == 0) || (e.mem.u32(p + FIELD_1AC) == 0) {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, cell| {
        e.mem.set_u32(cell.addr(), arrow);
        let list = e.mem.u32(p + FIELD_1AC);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(list),
                crate::word_as(cell)
            )
        );
    });
}

// Typed from 0092acd0
pub fn middle_high_process_process_patrol(e: &mut Engine, this: Ptr, actor: u32) {
    const SLOT: u32 = 0x284;
    const SLOT_2: u32 = 0x214;
    const FIELD_140: u32 = 0x140;
    const SLOT_3: u32 = 0x418;
    const FIELD_4: u32 = 4;
    const SLOT_4: u32 = 0x854;
    const SLOT_5: u32 = 0x85c;
    const CASE: u32 = 2;
    const SLOT_6: u32 = 0x864;
    let p = this.addr();
    let data = engine_core::typed_call!(
        super::FAMILY,
        0x008d_0430,
        super::base_process::running_package_word(e, crate::word_as(p))
    );
    if data == 0 {
        e.vcall(p, SLOT, &args![u32::MAX]);
        return;
    }
    if (e.vcall(actor, SLOT_2, &args![]).u32() != 0)
        && engine_core::typed_call!(
            super::FAMILY,
            0x009f_3390,
            super::components::patrol_actor_package_data_get_current_reference(
                e,
                crate::word_as(data)
            )
        ) != e.mem.u32(p + FIELD_140)
    {
        e.vcall(actor, SLOT_3, &args![]);
        return;
    }
    match e.mem.u32(data + FIELD_4) {
        0 => {
            e.vcall(p, SLOT_4, &args![actor, data]);
        }
        1 => {
            e.vcall(p, SLOT_5, &args![actor, data]);
        }
        CASE => {
            e.vcall(p, SLOT_6, &args![actor, data]);
        }
        _ => {}
    };
}

// Typed from 0092ae20
pub fn middle_high_process_process_patrol_start_travel_to_next_ref(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    data: u32,
) {
    const SLOT: u32 = 0x284;
    const SLOT_2: u32 = 0x12c;
    const SLOT_3: u32 = 0x27c;
    const LIMIT: u32 = 0x30;
    const PATROL_START_SPEED: u32 = 0x0101_7b78;
    const FRAME_BYTES: u32 = 0xc0;
    const SLOT_4: u32 = 0x1f4;
    const ACTIVATE_FORM_A: u32 = 0x011c_a248;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT_5: u32 = 0x860;
    let p = this.addr();
    let reference = engine_core::typed_call!(
        super::FAMILY,
        0x009f_3390,
        super::components::patrol_actor_package_data_get_current_reference(e, crate::word_as(data))
    );
    if reference == 0 {
        e.vcall(p, SLOT, &args![u32::MAX]);
        return;
    }
    e.vcall(p, SLOT_2, &args![reference]);
    let mut speed = crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_25d0, crate::pathing::requests::default_target_radius(e); registers ).f64());
    let package = e.vcall(p, SLOT_3, &args![]).u32();
    if package != 0 {
        let integer = crate::native::to_float(f64::from(
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_6280,
                crate::forms::package_place::location_radius_for(
                    e,
                    crate::word_as(package),
                    crate::word_as(actor)
                )
            ))
            .u32(),
        ));
        speed = crate::native::to_float(
            engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(speed.to_bits()), crate::word_as(integer.to_bits())); registers speed.to_bits(), integer.to_bits())
                .f64(),
        );
    }
    let base = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    let is_type_30 = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32() == LIMIT;
    if is_type_30 {
        speed = engine_core::x87::x87_quiet(e.mem.f32(PATROL_START_SPEED));
    }
    e.with_stack(FRAME_BYTES, |e, request| {
        let request = request.addr();
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_2420, crate::pathing::requests::request_construct(e, crate::word_as(request)));
        let worldspace = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5d70, crate::cell_refs::reference_streams::tes_object_refr_get_world_space(e, crate::word_as(reference)));
        let cell = engine_core::typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(reference)));
        let position = e.vcall(reference, SLOT_4, &args![]).u32();
        engine_core::typed_call!(super::FAMILY, 0x008b_3880, super::actor_pathing::build_request(e, crate::word_as(actor), crate::word_as(request), crate::word_as(position), crate::word_as(cell), crate::word_as(worldspace), crate::word_as(engine_core::x87::x87_quiet_bits(speed.to_bits())), 0u32));
        engine_core::typed_call!(super::FAMILY, 0x008e_7c50, super::fields::pathing_request_write_u8_at_9c(e, crate::word_as(request), 0u8); words request, 0u32);
        if is_type_30 || (base == e.mem.u32(ACTIVATE_FORM_A)) {
            let plus_24 = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0043_0830, crate::extra_data::objects::angles_of(e, crate::word_as(reference)));
            let value = engine_core::x87::x87_quiet_bits(e.mem.u32(plus_24 + FIELD_8));
            engine_core::typed_call!(super::FAMILY, 0x008e_7c20, super::methods::pathing_request_initialize_offset(e, crate::word_as(request), crate::word_as(value)));
        }
        engine_core::typed_call!(super::FAMILY, 0x008b_3630, super::actor_pathing::set_pathfinding_goal(e, crate::word_as(actor), crate::word_as(request)));
        e.mem.set_u32(data + FIELD_4, 1);
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(super::FAMILY, 0x008b_3bb0, super::actor_pathing::is_pathing_complete(e, crate::word_as(actor)))).bool() {
            e.vcall(p, SLOT_5, &args![actor, data]);
        }
        engine_core::typed_call!(crate::pathing::FAMILY, 0x006e_2620, crate::pathing::requests::request_dtor(e, crate::word_as(request)));
    });
}

// Typed from 0092b460
pub fn middle_high_process_process_patrol_start_at_ref_behavior(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    data: u32,
) {
    const LIMIT: u32 = 0x30;
    const FIELD_198: u32 = 0x198;
    const SLOT: u32 = 0x30c;
    const SLOT_2: u32 = 0x2a4;
    let p = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x0091_2960,
        super::low_process::process_patrol_start_at_ref_behavior(
            e,
            crate::word_as(p),
            crate::word_as(actor),
            crate::word_as(data)
        )
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x008b_3d30,
        super::actor_pathing::clear_look_at_target(e, crate::word_as(actor))
    );
    let reference = engine_core::typed_call!(
        super::FAMILY,
        0x009f_3390,
        super::components::patrol_actor_package_data_get_current_reference(e, crate::word_as(data))
    );
    let mut type_30 = false;
    if reference != 0 {
        let base = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, reference)
        );
        type_30 = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32() == LIMIT;
    }
    if !type_30 {
        e.mem.set_f32(p + FIELD_198, 0.0f32);
    }
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    let extra = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_fe90,
        crate::extra_data::rooms::patrol_ref_data(e, crate::word_as(list))
    );
    if extra != 0 {
        let point = engine_core::typed_call!(
            super::FAMILY,
            0x0092_b550,
            super::methods::middlehighprocess_get_offset_2(e, crate::word_as(extra))
        );
        if point != 0 {
            let acquired = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x008d_8520,
                engine_core::typed::leaf::word_at_68(e, actor)
            );
            if !e.vcall(acquired, SLOT, &args![]).bool() {
                e.vcall(p, SLOT_2, &args![actor, point, 0u32, 0u32, 1u32, 0u32]);
            }
        }
        let patrol_data = engine_core::typed_call!(
            super::FAMILY,
            0x008d_0430,
            super::base_process::running_package_word(e, crate::word_as(extra))
        );
        if patrol_data != 0 {
            e.call(0x005a_c1e0, &args![patrol_data, actor, 0u32, 0u32, 0u32]);
        }
    }
}

// Typed from 0092b7f0
pub fn middlehighprocess_clear(e: &mut Engine, this: Ptr) {
    const FIELD_1DC: u32 = 0x1dc;
    const ARGUMENT: u32 = 0x3c;
    const FIELD_218: u32 = 0x218;
    const FIELD_21C: u32 = 0x21c;
    let p = this.addr();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(p + FIELD_1DC),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT)
        )
    );
    e.mem.set_u32(p + FIELD_218, 0);
    e.mem.set_u32(p + FIELD_21C, 0);
}

// Typed from 0092b9e0
pub fn middle_high_process_get_weapon_condition(e: &mut Engine, this: Ptr, object: u32) -> u32 {
    const FIELD_114: u32 = 0x114;
    const SLOT: u32 = 0x39c;
    const CONDITION_SCALE: u32 = 0x0101_ffa0;
    let p = this.addr();
    if e.mem.u32(p + FIELD_114) == 0 {
        return 0;
    }
    let item = e.mem.u32(p + FIELD_114);
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, item)
    );
    let item = e.mem.u32(p + FIELD_114);
    let mut health = crate::native::to_float(engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_cdb0, crate::forms::component_queries::item_change_get_item_health(e, crate::word_as(item), crate::word_as(1u32)); words item, 1u32)).f64());
    if (form != 0)
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_e8c0,
            crate::forms::fields::tesdatahandler_test_bit_5_at_100(e, crate::word_as(form))
        )
    {
        let attribute = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_2c30,
            crate::forms::unplaced_a_005::weapons::weapon_reload_anim_index(
                e,
                crate::word_as(form)
            )
        );
        let base = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(object))
        );
        health = crate::native::to_float(e.vcall(p, SLOT, &args![base, attribute, object]).f64());
    }
    let scale = e.mem.f64(CONDITION_SCALE);
    let scaled = crate::native::to_float(f64::from(health) * scale);
    let rounded = e
        .call(
            0x004e_4430,
            &args![engine_core::x87::x87_quiet_bits(scaled.to_bits())],
        )
        .f64();
    let mut condition = i32::from_ne_bytes(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, rounded)
        ))
        .u32()
        .to_ne_bytes(),
    );
    if condition > 1 {
        condition -= 1;
    }
    u32::from_ne_bytes(condition.to_ne_bytes())
}

// Typed from 0092bf60
pub fn middle_high_process_set_lighting_shader_property(e: &mut Engine, this: Ptr, property: u32) {
    const FIELD_220: u32 = 0x220;
    let p = this.addr();
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(p + FIELD_220),
            crate::word_as(property)
        )
    );
}

// Typed from 0092bf80
pub fn middle_high_process_is_package_done(e: &mut Engine, this: Ptr, _unused_1: u32) -> bool {
    const SLOT: u32 = 0x27c;
    const SLOT_2: u32 = 0x280;
    const PROCEDURE_TABLES: u32 = 0x011a_3ff0;
    const STRIDE: u32 = 4;
    const LIMIT: u32 = 0x36;
    let p = this.addr();
    let package = e.vcall(p, SLOT, &args![]).u32();
    if package == 0 {
        return true;
    }
    let kind = engine_core::typed_call!(
        super::FAMILY,
        0x0096_11e0,
        super::actor_frame::word_at_18(e, crate::word_as(package))
    );
    if kind != u32::MAX {
        let kind = engine_core::typed_call!(
            super::FAMILY,
            0x0096_11e0,
            super::actor_frame::word_at_18(e, crate::word_as(package))
        );
        let index = e.vcall(p, SLOT_2, &args![]).u32();
        let table = e
            .mem
            .u32(PROCEDURE_TABLES.wrapping_add(kind.wrapping_mul(STRIDE)));
        if e.mem.u32(table.wrapping_add(index.wrapping_mul(STRIDE))) == LIMIT {
            return true;
        }
    }
    false
}

// Typed from 0092c0c0
pub fn middlehighprocess_construct(e: &mut Engine, this: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this + FIELD_8),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this + FIELD_C),
            engine_core::Ptr::new(0)
        )
    );
    this
}

// Typed from 0092c2e0
pub fn middle_high_process_set_creature_lip_synch_anim(e: &mut Engine, this: Ptr, anim: u32) {
    const FIELD_1A0: u32 = 0x1a0;
    let p = this.addr();
    let current = e.mem.u32(p + FIELD_1A0);
    if current != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_5850,
            crate::cell_refs::destroy::lip_synch_anim_scalar_deleting_destructor(
                e,
                crate::word_as(current),
                1u32
            )
        );
    }
    e.mem.set_u32(p + FIELD_1A0, anim);
}

// Typed from 00937480
pub fn modifier_list_adjust_modifier(e: &mut Engine, this: Ptr, kind: u8, delta: f32, mode: u32) {
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const B_ZERO_VALUES_ALLOWED: u32 = 8;
    let delta_bits = crate::native::to_float(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(delta.to_bits()),
    )))
    .to_bits();
    let zero = e.mem.f64(ZERO_DOUBLE);
    let modifier = engine_core::typed_call!(super::FAMILY, 0x0093_7760, super::movement::modifier_of(e, crate::word_as(this), crate::word_as(u32::from(kind))); words this, u32::from(kind));
    if modifier == 0 {
        if (f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            delta.to_bits(),
        ))) != zero)
            || (e.mem.u8(this.byte_add(B_ZERO_VALUES_ALLOWED).addr()) != 0)
        {
            let made = component_new_modifier(e, kind, delta_bits);
            e.inline_helper()
                .call(0x0093_7380, &engine_core::args![this, made]);
        }
        return;
    }
    let value = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_9130,
        crate::pathing::search::second_float(e, crate::word_as(modifier))
    );
    let adjusted = e
        .inline_helper()
        .call(
            0x0093_7810,
            &args![
                f32::from_bits(crate::native::to_float(value).to_bits()),
                f32::from_bits(delta_bits),
                mode
            ],
        )
        .f64();
    let stored = crate::native::to_float(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(crate::native::to_float(adjusted).to_bits()),
    )))
    .to_bits();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_5d90,
        crate::forms::region::set_second_float(e, crate::word_as(modifier), crate::word_as(stored))
    );
    let value = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_9130,
        crate::pathing::search::second_float(e, crate::word_as(modifier))
    );
    if (value == zero) && (e.mem.u8(this.byte_add(B_ZERO_VALUES_ALLOWED).addr()) == 0) {
        e.inline_helper()
            .call(0x0093_7400, &engine_core::args![this, modifier]);
    }
}

// Typed from 009375e0
pub fn modifierlist_invoke_modifier_set_value(e: &mut Engine, this: Ptr, kind: u8, value: f32) {
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const B_ZERO_VALUES_ALLOWED: u32 = 8;
    let value_bits = crate::native::to_float(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(value.to_bits()),
    )))
    .to_bits();
    let zero = e.mem.f64(ZERO_DOUBLE);
    let is_zero = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        value.to_bits(),
    ))) == zero;
    let modifier = engine_core::typed_call!(super::FAMILY, 0x0093_7760, super::movement::modifier_of(e, crate::word_as(this), crate::word_as(u32::from(kind))); words this, u32::from(kind));
    if modifier == 0 {
        if (!is_zero) || (e.mem.u8(this.byte_add(B_ZERO_VALUES_ALLOWED).addr()) != 0) {
            let made = component_new_modifier(e, kind, value_bits);
            e.inline_helper()
                .call(0x0093_7380, &engine_core::args![this, made]);
        }
    } else {
        if is_zero && (e.mem.u8(this.byte_add(B_ZERO_VALUES_ALLOWED).addr()) == 0) {
            e.inline_helper()
                .call(0x0093_7400, &engine_core::args![this, modifier]);
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004f_5d90,
                crate::forms::region::set_second_float(
                    e,
                    crate::word_as(modifier),
                    crate::word_as(value_bits)
                )
            );
        }
    }
}

// Typed from 0098ebe0
pub fn combatgroup_update_array_clear(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    count: u32,
    shrink: u8,
) {
    const I_SIZE: u32 = 8;
    const SLOT: u32 = 4;
    const P_BUFFER: u32 = 4;
    const STRIDE: u32 = 4;
    const I_RESERVED_SIZE: u32 = 0xc;
    let size = e.mem.u32(this.byte_add(I_SIZE).addr());
    if count >= size {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), crate::word_as(u32::from(shrink))); words this, u32::from(shrink));
        return;
    }
    if (shrink != 0)
        && engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006f_3170,
            crate::pathing::search::smoother_array_should_shrink(e, crate::word_as(this))
        )
    {
        let new_reserved = engine_core::typed_call!(
            crate::misc_arrays::FAMILY,
            0x0086_9600,
            crate::misc_arrays::arrays::fn_00869600(e, crate::word_as(this))
        );
        let new_buffer = e.vcall(this.addr(), SLOT, &args![new_reserved]).u32();
        let old_buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb60,
            crate::extra_data::arrays::move_words(
                e,
                crate::word_as(this),
                crate::word_as(new_buffer),
                crate::word_as(old_buffer),
                crate::word_as(index)
            )
        );
        let old_buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_ba80,
            crate::interface::fields::recipemenu_empty_callback(
                e,
                crate::word_as(this),
                crate::word_as(component_slot(index, old_buffer)),
                crate::word_as(count)
            )
        );
        let size = e.mem.u32(this.byte_add(I_SIZE).addr());
        let old_buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb60,
            crate::extra_data::arrays::move_words(
                e,
                crate::word_as(this),
                crate::word_as(component_slot(index, new_buffer)),
                crate::word_as(
                    component_slot(index, old_buffer).wrapping_add(count.wrapping_mul(STRIDE))
                ),
                crate::word_as(size.wrapping_sub(count))
            )
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_8500,
            crate::pathing::search::free_data(e, crate::word_as(this))
        );
        e.mem.set_u32(this.byte_add(P_BUFFER).addr(), new_buffer);
        e.mem
            .set_u32(this.byte_add(I_RESERVED_SIZE).addr(), new_reserved);
    } else {
        let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_ba80,
            crate::interface::fields::recipemenu_empty_callback(
                e,
                crate::word_as(this),
                crate::word_as(component_slot(index, buffer)),
                crate::word_as(count)
            )
        );
        let size = e.mem.u32(this.byte_add(I_SIZE).addr());
        let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb60,
            crate::extra_data::arrays::move_words(
                e,
                crate::word_as(this),
                crate::word_as(component_slot(index, buffer)),
                crate::word_as(
                    component_slot(index, buffer).wrapping_add(count.wrapping_mul(STRIDE))
                ),
                crate::word_as(size.wrapping_sub(index).wrapping_sub(count))
            )
        );
    }
    let size = e.mem.u32(this.byte_add(I_SIZE).addr());
    e.mem
        .set_u32(this.byte_add(I_SIZE).addr(), size.wrapping_sub(count));
}

// Typed from 009c8cc0
pub fn vats_get_player_update_mult(e: &mut Engine, this: Ptr) -> f32 {
    const PLAYER_MULT_SETTING: u32 = 0x011c_f374;
    const E_MODE: u32 = 8;
    const LIMIT: i32 = 4;
    const P_CAMERA: u32 = 0x10;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const MASK: u8 = 0x41;
    {
        let mut factor = 1.0f32;
        if e.mem.i32(this.byte_add(E_MODE).addr()) == LIMIT {
            let camera = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CAMERA).addr()));
            if (!camera.is_null())
                && (!engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0058_d630,
                    crate::forms::bgs_camera_shot::is_initialized(e, crate::word_as(camera))
                ))
            {
                factor = 1.0f32;
            } else {
                let mut from_camera = false;
                if !camera.is_null() {
                    let value = engine_core::typed_call!(crate::sky::FAMILY, 0x0063_9aa0, crate::sky::precipitation::float_at_48(e, crate::word_as(camera)); registers camera).f64();
                    if (component_x87_compare(value, e.mem.f64(ZERO_DOUBLE)) & MASK) == 0 {
                        factor = engine_core::typed_call!(
                            crate::sky::FAMILY,
                            0x0063_9aa0,
                            crate::sky::precipitation::float_at_48(e, crate::word_as(camera))
                        );
                        from_camera = true;
                    }
                }
                if !from_camera {
                    factor = component_setting_float(e, PLAYER_MULT_SETTING);
                }
            }
        }
        let dividend = engine_core::typed_call!(super::FAMILY, 0x0094_43f0, super::fields::playercharacter_read_global_f32(e); registers ).f64();
        let divisor = engine_core::typed_call!(crate::interface::FAMILY, 0x0071_6440, crate::interface::fields::interfacemanager_read_timer_rate(e); registers ).f64();
        crate::native::to_float((dividend / divisor) * f64::from(factor))
    }
}

// Typed from 009c8d60
pub fn vats_get_target_update_mult(e: &mut Engine, this: Ptr) -> f32 {
    const TARGET_MULT_SETTING: u32 = 0x011c_fcec;
    const E_MODE: u32 = 8;
    const LIMIT: i32 = 4;
    const P_CAMERA: u32 = 0x10;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const MASK: u8 = 0x41;
    {
        let mut factor = 1.0f32;
        if e.mem.i32(this.byte_add(E_MODE).addr()) == LIMIT {
            let camera = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CAMERA).addr()));
            if (!camera.is_null())
                && (!engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0058_d630,
                    crate::forms::bgs_camera_shot::is_initialized(e, crate::word_as(camera))
                ))
            {
                factor = 1.0f32;
            } else {
                let mut from_camera = false;
                if !camera.is_null() {
                    let value = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_7b00, crate::forms::fields::teseffectshader_read_f32_at_4c(e, crate::word_as(camera)); registers camera).f64();
                    if (component_x87_compare(value, e.mem.f64(ZERO_DOUBLE)) & MASK) == 0 {
                        factor = engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0050_7b00,
                            crate::forms::fields::teseffectshader_read_f32_at_4c(
                                e,
                                crate::word_as(camera)
                            )
                        );
                        from_camera = true;
                    }
                }
                if !from_camera {
                    factor = component_setting_float(e, TARGET_MULT_SETTING);
                }
            }
        }
        let dividend = engine_core::typed_call!(super::FAMILY, 0x0094_43f0, super::fields::playercharacter_read_global_f32(e); registers ).f64();
        let divisor = engine_core::typed_call!(crate::interface::FAMILY, 0x0071_6440, crate::interface::fields::interfacemanager_read_timer_rate(e); registers ).f64();
        crate::native::to_float((dividend / divisor) * f64::from(factor))
    }
}

// Typed from 009c8ea0
pub fn vats_read_global(e: &mut Engine) -> bool {
    const PICK_TIME_LIMIT: u32 = 0x0126_77c4;
    const MASK: u8 = 0x41;
    if (engine_core::typed_call!(
        super::FAMILY,
        0x0088_8960,
        super::actor_p2_frame::pick_count_override(e)
    ) != 0)
    {
        return false;
    }
    let value = e.inline_helper().call(0x009c_8ef0, &[]).f32();
    let limit = e.mem.f32(PICK_TIME_LIMIT);
    (component_x87_compare(f64::from(limit), f64::from(value)) & MASK) == 0
}

// Typed from 009e99a0
pub fn detailedactorpathhandler_query_simple_array_grow(
    e: &mut Engine,
    array: Ptr,
    data: Ptr,
) -> u32 {
    let index = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_5460,
        crate::save::run_00845230::fn_00845460(e, crate::word_as(array))
    );
    let at = component_element(array, index, e);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009e_9a50,
        crate::ai::combat_groups::invoke_placement_new_2(
            e,
            crate::word_as(array),
            crate::word_as(at),
            crate::word_as(1u32)
        )
    );
    let at = component_element(array, index, e);
    engine_core::typed_call!(
        super::FAMILY,
        0x009e_99f0,
        super::methods::detailedactorpathhandler_actor_avoidance_data(
            e,
            crate::word_as(Ptr::<()>::new(at)),
            crate::word_as(data)
        )
    );
    index
}

// Typed from 009f6200
pub fn sandboxpackage_update_array_release(e: &mut Engine, this: Ptr, size: u32, shrink: u8) {
    const ARRAY_ALLOC_SIZE: u32 = 0xc;
    const SLOT: u32 = 4;
    const ARRAY_BUFFER: u32 = 4;
    const ARRAY_SIZE: u32 = 8;
    const SHIFT: u32 = 2;
    let base = this.addr();
    if size == 0 {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), crate::word_as(u32::from(shrink))); words this, u32::from(shrink));
        return;
    }
    if size > e.mem.u32(base + ARRAY_ALLOC_SIZE) {
        if e.mem.u32(base + ARRAY_ALLOC_SIZE) == 0 {
            let buffer = e.vcall(base, SLOT, &args![size]).u32();
            e.mem.set_u32(base + ARRAY_BUFFER, buffer);
            e.mem.set_u32(base + ARRAY_ALLOC_SIZE, size);
        } else {
            let old = e.mem.u32(base + ARRAY_SIZE);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009f_6540,
                crate::ai::combat_groups::update_move_elements(
                    e,
                    crate::word_as(this),
                    crate::word_as(size),
                    crate::word_as(old)
                )
            );
            e.mem.set_u32(base + ARRAY_ALLOC_SIZE, size);
        }
        let old = e.mem.u32(base + ARRAY_SIZE);
        let first = component_item(base, e, old);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009f_6460,
            crate::ai::combat_groups::construct_5(
                e,
                crate::word_as(this),
                crate::word_as(first),
                crate::word_as(size.wrapping_sub(old))
            )
        );
        e.mem.set_u32(base + ARRAY_SIZE, size);
    } else {
        if size < e.mem.u32(base + ARRAY_SIZE) {
            let old = e.mem.u32(base + ARRAY_SIZE);
            let first = component_item(base, e, size);
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0072_ba80,
                crate::interface::fields::recipemenu_empty_callback(
                    e,
                    crate::word_as(this),
                    crate::word_as(first),
                    crate::word_as(old.wrapping_sub(size))
                )
            );
            e.mem.set_u32(base + ARRAY_SIZE, size);
            if (shrink != 0) && (size <= (e.mem.u32(base + ARRAY_ALLOC_SIZE) >> SHIFT)) {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x009f_6540,
                    crate::ai::combat_groups::update_move_elements(
                        e,
                        crate::word_as(this),
                        crate::word_as(size),
                        crate::word_as(size)
                    )
                );
                e.mem.set_u32(base + ARRAY_ALLOC_SIZE, size);
            }
        } else {
            let old = e.mem.u32(base + ARRAY_SIZE);
            let first = component_item(base, e, old);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009f_6460,
                crate::ai::combat_groups::construct_5(
                    e,
                    crate::word_as(this),
                    crate::word_as(first),
                    crate::word_as(size.wrapping_sub(old))
                )
            );
            e.mem.set_u32(base + ARRAY_SIZE, size);
        }
    }
}

// Typed from 009f6f30
pub fn spectatorpackage_update_threat_target_position(e: &mut Engine, this: Ptr, out: Ptr) {
    const THREAT_HAS_SOURCE: u32 = 0x2c;
    const THREAT_HAS_TARGET: u32 = 0x2d;
    const FRAME_BYTES: u32 = 0xa0;
    const HUNDRED: u32 = 0x0101_6410;
    const THREAT_RADIUS: u32 = 0x10;
    const ARGUMENT: u32 = 0x30;
    const ARGUMENT_2: u32 = 0x3c;
    const ARGUMENT_3: u32 = 0x24;
    const ARGUMENT_4: u32 = 0x6c;
    const ARGUMENT_5: u32 = 0x60;
    const ARGUMENT_6: u32 = 0x9c;
    const ARGUMENT_7: u32 = 0x90;
    const WORD_COUNT: u32 = 9;
    let base = this.addr();
    let has_source = e.mem.u8(base + THREAT_HAS_SOURCE) != 0;
    let has_target = e.mem.u8(base + THREAT_HAS_TARGET) != 0;
    if (!has_source) && (!has_target) {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
        let hundred = engine_core::x87::x87_quiet_bits(e.mem.u32(HUNDRED));
        let radius = {
            let address = base + THREAT_RADIUS;
            engine_core::x87::x87_quiet_bits(e.mem.u32(address))
        };
        let shape = if has_source && has_target {
            let target = e
                .call(0x009f_7080, &args![this, component_at(frame, ARGUMENT)])
                .u32();
            let source = e
                .call(0x009f_7050, &args![this, component_at(frame, ARGUMENT_2)])
                .u32();
            engine_core::typed_call!(
                super::FAMILY,
                0x009a_4e30,
                super::combat_threat_map::avoid_node_segment_new(
                    e,
                    crate::word_as(component_at(frame, ARGUMENT_3)),
                    crate::word_as(source),
                    crate::word_as(target),
                    crate::word_as(radius),
                    crate::word_as(hundred)
                )
            )
            .addr()
        } else if has_source {
            let source = e
                .call(0x009f_7050, &args![this, component_at(frame, ARGUMENT_4)])
                .u32();
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0069_15d0,
                crate::pathing::navmesh::avoid_node_base_new(
                    e,
                    crate::word_as(component_at(frame, ARGUMENT_5)),
                    crate::word_as(source),
                    crate::word_as(radius),
                    crate::word_as(hundred)
                )
            )
            .addr()
        } else {
            let target = e
                .call(0x009f_7080, &args![this, component_at(frame, ARGUMENT_6)])
                .u32();
            engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x0069_15d0,
                crate::pathing::navmesh::avoid_node_base_new(
                    e,
                    crate::word_as(component_at(frame, ARGUMENT_7)),
                    crate::word_as(target),
                    crate::word_as(radius),
                    crate::word_as(hundred)
                )
            )
            .addr()
        };
        crate::dispatch::copy_words(e, shape, out.addr(), WORD_COUNT);
    });
}

// Typed from 009f7f20
pub fn spectatorpackage_invoke_threat_info_list(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    watching: u8,
) {
    const THREAT_INFO_LIST: u32 = 0xa0;
    const SLOT: u32 = 0x628;
    const SLOT_2: u32 = 0x644;
    let actor = actor.addr();
    if (watching != 0)
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, this.addr() + THREAT_INFO_LIST)
        )) != 0)
    {
        let target = component_watchable_target(e, this);
        if target != 0 {
            let process = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x008d_8520,
                engine_core::typed::leaf::word_at_68(e, actor)
            );
            e.vcall(process, SLOT, &args![target]);
            return;
        }
    }
    let process = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, actor)
    );
    e.vcall(process, SLOT_2, &args![1u32]);
}

// Typed from 009f8b30
pub fn spectatorpackage_update_threats_construct(e: &mut Engine, this: Ptr, size: u32, shrink: u8) {
    const ARRAY_ALLOC_SIZE: u32 = 0xc;
    const SLOT: u32 = 4;
    const ARRAY_BUFFER: u32 = 4;
    const ARRAY_SIZE: u32 = 8;
    const SHIFT: u32 = 2;
    let base = this.addr();
    if size == 0 {
        engine_core::typed_call!(super::FAMILY, 0x009f_8d00, super::operations::spectatorpackage_update_array_free_buffer(e, crate::word_as(this), crate::word_as(shrink)); words this, shrink);
        return;
    }
    if size > e.mem.u32(base + ARRAY_ALLOC_SIZE) {
        if e.mem.u32(base + ARRAY_ALLOC_SIZE) == 0 {
            let buffer = e.vcall(base, SLOT, &args![size]).u32();
            e.mem.set_u32(base + ARRAY_BUFFER, buffer);
            e.mem.set_u32(base + ARRAY_ALLOC_SIZE, size);
        } else {
            let old = e.mem.u32(base + ARRAY_SIZE);
            engine_core::typed_call!(
                super::FAMILY,
                0x009f_9040,
                super::methods::spectatorpackage_update_threats_move(
                    e,
                    crate::word_as(this),
                    crate::word_as(size),
                    crate::word_as(old)
                )
            );
            e.mem.set_u32(base + ARRAY_ALLOC_SIZE, size);
        }
        let old = e.mem.u32(base + ARRAY_SIZE);
        let first = component_item_2(base, e, old);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009f_8de0,
            crate::ai::combat_groups::invoke_placement_new_3(
                e,
                crate::word_as(this),
                crate::word_as(first),
                crate::word_as(size.wrapping_sub(old))
            )
        );
        e.mem.set_u32(base + ARRAY_SIZE, size);
    } else {
        if size < e.mem.u32(base + ARRAY_SIZE) {
            let old = e.mem.u32(base + ARRAY_SIZE);
            let first = component_item_2(base, e, size);
            e.inline_helper().call(
                0x009f_8f60,
                &engine_core::args![this, Ptr::<()>::new(first), old.wrapping_sub(size)],
            );
            e.mem.set_u32(base + ARRAY_SIZE, size);
            if (shrink != 0) && (size <= (e.mem.u32(base + ARRAY_ALLOC_SIZE) >> SHIFT)) {
                engine_core::typed_call!(
                    super::FAMILY,
                    0x009f_9040,
                    super::methods::spectatorpackage_update_threats_move(
                        e,
                        crate::word_as(this),
                        crate::word_as(size),
                        crate::word_as(size)
                    )
                );
                e.mem.set_u32(base + ARRAY_ALLOC_SIZE, size);
            }
        } else {
            let old = e.mem.u32(base + ARRAY_SIZE);
            let first = component_item_2(base, e, old);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009f_8de0,
                crate::ai::combat_groups::invoke_placement_new_3(
                    e,
                    crate::word_as(this),
                    crate::word_as(first),
                    crate::word_as(size.wrapping_sub(old))
                )
            );
            e.mem.set_u32(base + ARRAY_SIZE, size);
        }
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006f_23d0, bs_simple_array_update_append(Ptr, u32, u32)),
        entry!(
            0x0084_4310,
            ni_t_map_base_actor_int64_set_at(Ptr, u32, u32, u32)
        ),
        entry!(0x0084_43f0, ni_t_map_base_get_slot(Ptr, u32, u32) -> bool),
        entry!(
            0x008d_53f0,
            register_actor_values_invoke_owner_object(u32, u32, u32, u32, u32)
        ),
        entry!(0x008d_6a80, clear_gun_wobble(u32, u32)),
        entry!(0x008e_e220, high_process_check_if_has_object(Ptr, Ptr, u32) -> bool),
        entry!(0x008f_5410, highprocess_get_groups_to_help_list(Ptr, u32) -> bool),
        entry!(0x008f_6fc0, high_process_is_talking(Ptr, u32) -> bool),
        entry!(0x008f_fc30, high_process_check_target_combat_detection_state(Ptr, u32, u32) -> bool),
        entry!(0x008f_fd10, high_process_should_run_combat_detection(Ptr, u32, u32) -> bool),
        entry!(0x008f_fdc0, high_process_should_run_combat_detection_event_check(Ptr, u32, u32) -> bool),
        entry!(0x008f_fe10, high_process_should_run_player_detection(Ptr, u32) -> bool),
        entry!(
            0x0090_0020,
            high_process_process_summon_creature_defend(Ptr, u32)
        ),
        entry!(0x0090_40f0, high_process_is_avoid_area_in_avoid_pathing_list(Ptr, Ptr) -> bool),
        entry!(
            0x0090_4220,
            high_process_remove_avoid_pathing_node(Ptr, Ptr)
        ),
        entry!(0x0090_4da0, high_process_process_cannibal(Ptr, Ptr)),
        entry!(0x0090_5820, highprocess_update_operator_new(Ptr, Ptr)),
        entry!(
            0x0091_ecf0,
            middle_high_process_add_to_procedure_index_running(Ptr, u32, u32)
        ),
        entry!(0x0091_fd90, middle_high_process_process_dialogue(Ptr, u32)),
        entry!(0x0092_92e0, middle_high_process_should_check_flare(Ptr, u32, u32) -> bool),
        entry!(0x0093_dee0, player_character_is_target_perceived_and_hostile(Ptr, u32) -> u8),
        entry!(0x0094_ca50, playercharacter_query_reference_get_scale(Ptr) -> u32),
        entry!(0x0095_20f0, playercharacter_invoke_mask(Ptr, u16, u32)),
        entry!(0x0095_2830, playercharacter_test_frame_bytes(Ptr, u32, u8, u32) -> bool),
        entry!(0x0095_28c0, player_character_add_quest_stage_item(Ptr, u32) -> bool),
        entry!(0x0095_2a20, playercharacter_update_frame_bytes(Ptr, u32)),
        entry!(0x0095_e5f0, playercharacter_invoke_add_4_to_address(Ptr)),
        entry!(0x0096_2190, playercharacter_clear(Ptr)),
        entry!(0x0097_9bd0, combat_action_construct(Ptr, u32) -> Ptr),
        entry!(0x0097_9e20, combat_action_get_name(Ptr) -> u32),
        entry!(0x0097_9e40, combat_action_get_cost(Ptr, u32, u32) -> f32),
        entry!(0x0097_9e90, combat_action_can_execute(Ptr, u32, u32, u32) -> bool),
        entry!(0x0097_ab30, combataction_update_operator_new(u32, u32)),
        entry!(
            0x0097_c520,
            combat_action_move_get_debug_text(Ptr, u32, u32, u32)
        ),
        entry!(
            0x0097_c990,
            combat_action_draw_weapon_get_debug_text(Ptr, u32, u32, u32)
        ),
        entry!(0x0098_2070, combatcontroller_get_action_table(i32) -> u32),
        entry!(0x0098_43b0, combat_goal_is_active(Ptr, Ptr) -> bool),
        entry!(0x0098_e980, combatgroup_get_strategy_table(i32) -> u32),
        entry!(0x0098_fdd0, get_stride(Ptr) -> u32),
        entry!(0x0099_3a00, combatmanager_get_slot(Ptr, u32, Ptr) -> bool),
        entry!(0x0099_4a80, get_stride_2(u32) -> u32),
        entry!(0x0099_57f0, combatplanner_get_step_lists(u32) -> u32),
        entry!(0x0099_73a0, combat_location_initialize_word_count(Ptr, Ptr)),
        entry!(0x0099_7480, combat_cover_location_update_count(Ptr, Ptr)),
        entry!(
            0x0099_7520,
            combat_cover_search_info_update_word_count(Ptr, Ptr)
        ),
        entry!(0x0099_aa80, pathing_cover_location_pathing_cover_location(Ptr, Ptr) -> Ptr),
        entry!(0x0099_ab50, combatstate_test_time_stamp_elapsed(Ptr, Ptr) -> bool),
        entry!(0x0099_cb00, combatstate_test_frame_bytes(u32, u32) -> bool),
        entry!(0x0099_e010, combatstate_initialize_step(Ptr, Ptr)),
        entry!(0x0099_e060, pathing_cover_location_test_operator_new(Ptr, u32, u32, u32, f32, u32) -> bool),
        entry!(0x009a_a120, get_stride_3(Ptr) -> u32),
        entry!(0x009a_a140, get_stride_4(u32) -> u32),
        entry!(0x009a_a340, update_list_remove(Ptr, u32)),
        entry!(0x009a_a3b0, test_node_next(Ptr, u32, u32) -> bool),
        entry!(0x009a_a410, test_node_next_2(Ptr, u32, u32) -> bool),
        entry!(0x009a_ae10, invoke_state_value(Ptr, u32, u32)),
        entry!(0x009b_0d70, explosion_invoke_record(Ptr, Ptr, f32)),
        entry!(0x009d_33e0, fired_projectile(Ptr, u32)),
        entry!(0x009e_55e0, detailedactorpathhandler_query_dword_at_18(Ptr) -> u32),
        entry!(0x009e_6870, detailedactorpathhandler_initialize_word_count(Ptr, Ptr, f32, f32, u32) -> Ptr),
        entry!(0x009e_a6a0, player_mover_revert(Ptr, u32)),
        entry!(0x009e_b120, virtual_actor_path_handler_compute_approximate_location(Ptr, u32, u32) -> u32),
        entry!(0x009e_b160, virtual_actor_path_handler_get_next_node_location(Ptr, u32) -> u32),
        entry!(0x009e_b230, virtual_actor_path_handler_get_node_location(Ptr, u32, u32) -> bool),
        entry!(0x009e_c780, alarmpackage_invoke_package_copy(Ptr, u32)),
        entry!(0x009e_cec0, alarm_package_save_game(Ptr, u32)),
        entry!(
            0x009f_3610,
            patrol_actor_package_data_init_load_game(Ptr, u32)
        ),
        entry!(0x009f_4640, sandboxpackage_get_procedure_types(Ptr) -> u32),
        entry!(0x009f_72f0, spectator_package_spectator_package(Ptr) -> Ptr),
        entry!(0x009f_7500, tes_package_update_package_copy(Ptr, Ptr)),
        entry!(0x009f_7630, spectatorpackage_initialize(Ptr, Ptr) -> Ptr),
        entry!(0x009f_8300, spectatorpackage_initialize_event_center(Ptr, Ptr) -> Ptr),
        entry!(0x009f_8570, spectatorpackage_query_allocate(Ptr) -> Ptr),
        entry!(0x0092_6350, middle_high_process_get_char_controller_save_size(Ptr, u32) -> u16),
        entry!(
            0x0092_6490,
            middle_high_process_save_char_controller(Ptr, u32)
        ),
        entry!(0x0092_87e0, middle_high_process_clear_furniture(Ptr, u32)),
        entry!(
            0x0092_93b0,
            middle_high_process_add_attached_arrow(Ptr, u32)
        ),
        entry!(
            0x0092_9470,
            middle_high_process_remove_attached_arrow(Ptr, u32)
        ),
        entry!(0x0092_acd0, middle_high_process_process_patrol(Ptr, u32)),
        entry!(
            0x0092_ae20,
            middle_high_process_process_patrol_start_travel_to_next_ref(Ptr, u32, u32)
        ),
        entry!(
            0x0092_b460,
            middle_high_process_process_patrol_start_at_ref_behavior(Ptr, u32, u32)
        ),
        entry!(0x0092_b7f0, middlehighprocess_clear(Ptr)),
        entry!(0x0092_b9e0, middle_high_process_get_weapon_condition(Ptr, u32) -> u32),
        entry!(
            0x0092_bf60,
            middle_high_process_set_lighting_shader_property(Ptr, u32)
        ),
        entry!(0x0092_bf80, middle_high_process_is_package_done(Ptr, u32) -> bool),
        entry!(0x0092_c0c0, middlehighprocess_construct(u32) -> u32),
        entry!(
            0x0092_c2e0,
            middle_high_process_set_creature_lip_synch_anim(Ptr, u32)
        ),
        entry!(
            0x0093_7480,
            modifier_list_adjust_modifier(Ptr, u8, f32, u32)
        ),
        entry!(
            0x0093_75e0,
            modifierlist_invoke_modifier_set_value(Ptr, u8, f32)
        ),
        entry!(
            0x0098_ebe0,
            combatgroup_update_array_clear(Ptr, u32, u32, u8)
        ),
        entry!(0x009c_8cc0, vats_get_player_update_mult(Ptr) -> f32),
        entry!(0x009c_8d60, vats_get_target_update_mult(Ptr) -> f32),
        entry!(0x009c_8ea0, vats_read_global() -> bool),
        entry!(0x009e_99a0, detailedactorpathhandler_query_simple_array_grow(Ptr, Ptr) -> u32),
        entry!(
            0x009f_6200,
            sandboxpackage_update_array_release(Ptr, u32, u8)
        ),
        entry!(
            0x009f_6f30,
            spectatorpackage_update_threat_target_position(Ptr, Ptr)
        ),
        entry!(
            0x009f_7f20,
            spectatorpackage_invoke_threat_info_list(Ptr, Ptr, u8)
        ),
        entry!(
            0x009f_8b30,
            spectatorpackage_update_threats_construct(Ptr, u32, u8)
        ),
    ]
}
