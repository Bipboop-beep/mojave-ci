use engine_core::x87::x87_step;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

use super::components::{
    component_array_count, component_array_slot, component_cast_to_use_item_data,
    component_checked_cast, component_delete, component_destroy_map_base,
    component_game_unavailable, component_model_name, component_stage_at,
};

pub(super) fn component_cast_to_dialogue_data(e: &mut Engine, data: Ptr) -> Ptr {
    const TYPE_PACKAGE_DATA: u32 = 0x0119_bdec;
    const TYPE_DIALOGUE_PACKAGE_DATA: u32 = 0x0119_be10;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(data),
            0u32,
            crate::word_as(TYPE_PACKAGE_DATA),
            crate::word_as(TYPE_DIALOGUE_PACKAGE_DATA),
            0u32
        )
    ))
    .ptr::<()>()
}

pub(super) fn component_cast_to_follow_data(e: &mut Engine, data: Ptr) -> Ptr {
    const TYPE_PACKAGE_DATA: u32 = 0x0119_bdec;
    const TYPE_FOLLOW_PACKAGE_DATA: u32 = 0x0119_be88;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(data),
            0u32,
            crate::word_as(TYPE_PACKAGE_DATA),
            crate::word_as(TYPE_FOLLOW_PACKAGE_DATA),
            0u32
        )
    ))
    .ptr::<()>()
}

pub(super) fn component_form_type_of(e: &mut Engine, form: u32) -> u32 {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32()
}

pub(super) fn component_health_percentage(e: &mut Engine, health: f32, max: u32) -> u8 {
    const HUNDRED: u32 = 0x0101_7a40;
    let hundred = e.mem.f64(HUNDRED);
    let ratio = ((x87_step(f64::from(health)) * hundred) / f64::from(max)).single();
    let rounded = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0047_6b20, crate::forms::impact_records::round_health_up(e, crate::word_as(ratio)); inline)).f32();
    engine_core::x87::fistp_chop(f64::from(rounded)).to_le_bytes()[0]
}

fn component_scope_enter(e: &mut Engine, kind: u32, line: u32) -> Ptr {
    const BLOCK_BYTES: u32 = 4;
    const SOURCE_FILE: u32 = 0x0101_86b8;
    let scope = Ptr::<()>::new(e.mem.alloc(BLOCK_BYTES));
    engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(scope), crate::word_as(kind), 1u8, crate::word_as(SOURCE_FILE), crate::word_as(line)); words scope, kind, 1u32, SOURCE_FILE, line);
    scope
}

pub(super) fn component_scope_leave(e: &mut Engine, scope: Ptr) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0040_4ee0,
        crate::scene::helpers::scope_leave(e, crate::word_as(scope))
    );
    e.mem.free(scope.addr());
}

fn component_holder(this: Ptr, e: &mut Engine) -> u32 {
    const P_DATA: u32 = 4;
    const FIELD_10: u32 = 0x10;
    ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_DATA).addr()))).addr()) + FIELD_10
}

fn component_as_biped_model_form(e: &mut Engine, form: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_BIPED_MODEL_FORM: u32 = 0x0118_3978;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_BIPED_MODEL_FORM),
            0u32
        )
    )
}

fn component_owner_sex(e: &mut Engine, reference: u32) -> u32 {
    const LIMIT: u32 = 0x2a;
    let owner = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7790,
        crate::cell_refs::refr_ownership::owner(e, crate::word_as(reference))
    );
    if (owner != 0) && (engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(owner)); registers owner).u32() == LIMIT) {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x005f_0cc0, crate::forms::actor_base::get_sex(e, crate::word_as(owner)))).u32()
    } else {
        0
    }
}

fn component_new_item_extra(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0xc;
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
            crate::forms::FAMILY,
            0x0040_e690,
            crate::forms::container_item_extra::construct(e, crate::word_as(block))
        )
    }
}

fn component_compare_floats(first: f32, second: f32) -> u32 {
    if first > second {
        1
    } else if first < second {
        u32::MAX
    } else {
        0
    }
}

fn component_copy(e: &mut Engine, constant: u32) -> u32 {
    engine_core::x87::x87_quiet_bits(e.mem.u32(constant))
}

fn component_new_form_list(e: &mut Engine) -> u32 {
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
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
        )
        .addr()
    }
}

fn component_flag_set(buffer: Ptr, e: &mut Engine, mask: u32) -> bool {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, flags_at| {
        let flags = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(flags_at)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(e, crate::word_as(flags), crate::word_as(mask))
        )
    })
}

fn component_new_package_location(e: &mut Engine) -> Ptr {
    const PACKAGE_LOCATION_SIZE: u32 = 0xc;
    let block = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(PACKAGE_LOCATION_SIZE))
    ))
    .ptr::<()>();
    if block.is_null() {
        Ptr::<()>::NULL
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f030,
            crate::forms::lifecycle::package_location_package_location(e, crate::word_as(block))
        ))
        .ptr::<()>()
    }
}

fn component_scope_enter_2(e: &mut Engine, line: u32) -> Ptr {
    const BLOCK_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x11;
    const SOURCE_FILE: u32 = 0x0108_04c8;
    let scope = Ptr::<()>::new(e.mem.alloc(BLOCK_BYTES));
    engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(scope), crate::word_as(ARGUMENT), 1u8, crate::word_as(SOURCE_FILE), crate::word_as(line)); words scope, ARGUMENT, 1u32, SOURCE_FILE, line);
    scope
}

fn component_form_key(e: &mut Engine, form: Ptr) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, form)
    )
}

fn component_array_add(e: &mut Engine, array: u32, value: u32) -> u32 {
    const BLOCK_BYTES: u32 = 4;
    let cell = e.mem.alloc(BLOCK_BYTES);
    e.mem.set_u32(cell, value);
    let result = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_3d90,
        crate::forms::lifecycle::tessaveloadgame_query_array_add_at(
            e,
            crate::word_as(array),
            crate::word_as(cell)
        )
    );
    e.mem.free(cell);
    result
}

fn component_construct_map_root(e: &mut Engine, this: Ptr, hash_size: u32, vtable: u32) -> Ptr {
    const M_UI_HASH_SIZE: u32 = 4;
    const M_UI_COUNT: u32 = 0xc;
    const SHIFT: u32 = 2;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), vtable);
    e.mem
        .set_u32(this.byte_add(M_UI_HASH_SIZE).addr(), hash_size);
    e.mem.set_u32(this.byte_add(M_UI_COUNT).addr(), 0);
    let bytes = hash_size << SHIFT;
    let table = e
        .call(0x00aa_1070, &engine_core::args![bytes])
        .ptr::<()>()
        .addr();
    e.mem.set_u32(this.byte_add(M_PPK_HASH_TABLE).addr(), table);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(table),
            crate::word_as(0u32),
            crate::word_as(bytes)
        )
    );
    this
}

// Typed from 00461330
pub fn tes_data_handler_new_cell(
    e: &mut Engine,
    _this: Ptr,
    name: u32,
    x: i32,
    y: i32,
    world: Ptr,
) -> Ptr {
    const ARGUMENT: u32 = 0x1a;
    const ARGUMENT_2: u32 = 0x7dd;
    const ARGUMENT_3: u32 = 0xe0;
    const SAVE_LOAD_GAME_SINGLETON: u32 = 0x011d_e45c;
    const SLOT: u32 = 0x128;
    const SLOT_2: u32 = 0x134;
    const ARGUMENT_4: u32 = 2;
    const SLOT_3: u32 = 0x88;
    const SLOT_4: u32 = 0x10;
    if world.is_null() {
        return Ptr::<()>::NULL;
    }
    let scope = component_scope_enter(e, ARGUMENT, ARGUMENT_2);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_3))
    )
    .addr();
    let cell = if block != 0 {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x005415b0, crate::cell_refs::cell_state::tes_object_cell_tes_object_cell(e, crate::word_as(block)); registers block).u32()
    } else {
        0u32
    };
    let world_id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, world)
    );
    let save_load_game = e.mem.u32(SAVE_LOAD_GAME_SINGLETON);
    let created_id = engine_core::typed_call!(
        super::FAMILY,
        0x0086_1640,
        super::save_records::take_exterior_id(e, Ptr::new(save_load_game), world_id, x, y)
    );
    if created_id != 0 {
        e.vcall(cell, SLOT, &args![created_id, 1u32]);
    }
    if name != 0 {
        e.vcall(cell, SLOT_2, &args![name]);
    }
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_4300, crate::cell_refs::methods::tes_object_cell_set_interior(e, crate::word_as(cell), false); words cell, 0u32);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1310, crate::forms::unplaced_members::set_byte_24(e, crate::word_as(cell), crate::word_as(ARGUMENT_4)); words cell, ARGUMENT_4);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00544630, crate::cell_refs::cell_state::tes_object_cell_create_cell_data(e, crate::word_as(cell)); registers cell);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_4c90,
        crate::cell_refs::components::tes_object_cell_set_data_coord(
            e,
            crate::word_as(cell),
            crate::word_as(x),
            crate::word_as(y)
        )
    );
    let added = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_7670,
        crate::cell_refs::world_terrain::add_cell(e, crate::word_as(world), crate::word_as(cell))
    ))
    .bool();
    let result = if added {
        e.vcall(cell, SLOT_3, &args![]);
        Ptr::<()>::new(cell)
    } else {
        if cell != 0 {
            e.vcall(cell, SLOT_4, &args![1u32]);
        }
        Ptr::<()>::NULL
    };
    component_scope_leave(e, scope);
    result
}

// Typed from 00477430
pub fn bgsdestructibleobjectform_query_get_extra_list(e: &mut Engine, reference: Ptr) -> u32 {
    const NO_HEALTH: u32 = 0x0101_a6b0;
    const C_NUM_STAGES: u32 = 4;
    if reference.is_null() {
        return u32::MAX;
    }
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    let component = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0047_5400, crate::forms::impact_records::bgs_destructible_object_form_get_destruction_form(e, crate::word_as(Ptr::<()>::new(form))); inline))
        .ptr::<()>();
    let data = if component.is_null() {
        Ptr::<()>::NULL
    } else {
        Ptr::<()>::new(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, component)
        ))
    };
    if data.is_null() {
        return u32::MAX;
    }
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    let health = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_b6b0,
        crate::extra_data::setters::object_health(e, crate::word_as(list))
    );
    let no_health = e.mem.f64(NO_HEALTH);
    if f64::from(health) == no_health {
        return u32::MAX;
    }
    let max = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0047_5ab0, crate::forms::impact_records::total_actor_health(e, crate::word_as(component), crate::word_as(reference)); inline)).u32();
    let percentage = component_health_percentage(e, health, max);
    let count = u32::from(e.mem.u8(data.byte_add(C_NUM_STAGES).addr()));
    for index in 0..count {
        let stage = component_stage_at(e, data, index);
        if e.mem.u8(stage.byte_add(1).addr()) < percentage {
            return index;
        }
    }
    count
}

// Typed from 00477780
pub fn bgs_destructible_object_form_preload_replacement_models(
    e: &mut Engine,
    this: Ptr,
    queue_arg: u32,
) {
    const P_DATA: u32 = 4;
    const ARGUMENT: u32 = 0x28;
    const ARGUMENT_2: u32 = 5;
    const ARGUMENT_3: u32 = 5;
    const FIELD_C: u32 = 0xc;
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_DATA).addr()))).is_null() {
        return;
    }
    let current = component_holder(this, e);
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, current)
    )) == 0
    {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
        )
        .addr();
        let file = if block != 0 {
            engine_core::typed_call!(
                crate::lockfree::FAMILY,
                0x00c3_c590,
                crate::lockfree::queued_files::construct(e, crate::word_as(block), ARGUMENT_2)
            )
        } else {
            0u32
        };
        let current = component_holder(this, e);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x006f_74f0,
            crate::cell_refs::queue::task_pointer_assign(
                e,
                crate::word_as(current),
                crate::word_as(file)
            )
        );
        let current = component_holder(this, e);
        let held = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, current)
        );
        e.inline_helper()
            .call(0x0047_7640, &args![this, queue_arg, ARGUMENT_3, held]);
        let current = component_holder(this, e);
        let held = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, current)
        );
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6990,
            crate::cell_refs::methods::modelloader_get_p_children(e, crate::word_as(held))
        ) == 0
        {
            let current = component_holder(this, e);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x006f_74f0,
                crate::cell_refs::queue::task_pointer_assign(e, crate::word_as(current), 0u32)
            );
        }
    }
    let current = component_holder(this, e);
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, current)
    )) != 0
    {
        let count = ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_DATA).addr()))).addr()) + FIELD_C;
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_b460,
            crate::dispatch::refs::increment(e, crate::word_as(count))
        );
    }
}

// Typed from 00480e60
pub fn tes_biped_model_form_get_icon(e: &mut Engine, form: u32, reference: u32) -> u32 {
    const FIELD_4C: u32 = 0x4c;
    const SLOT: u32 = 0x14;
    let biped = component_as_biped_model_form(e, form);
    if biped == 0 {
        return 0;
    }
    if reference == 0 {
        return e.vcall(biped + FIELD_4C, SLOT, &args![]).u32();
    }
    let sex = component_owner_sex(e, reference);
    e.inline_helper()
        .call(0x0048_1190, &args![Ptr::<()>::new(biped), sex])
        .u32()
}

// Typed from 00480ef0
pub fn tesbipedmodelform_query_offset(e: &mut Engine, form: u32, reference: u32) -> u32 {
    const FIELD_8C: u32 = 0x8c;
    let biped = component_as_biped_model_form(e, form);
    if biped == 0 {
        return 0;
    }
    if reference == 0 {
        return engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(
                e,
                crate::word_as(biped + FIELD_8C)
            )
        );
    }
    let sex = component_owner_sex(e, reference);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_1230,
        crate::forms::component_members::icon_text(e, crate::word_as(biped), crate::word_as(sex))
    )
}

// Typed from 00480f80
pub fn tesbipedmodelform_query_offset_2(e: &mut Engine, form: u32, reference: u32) -> u32 {
    const FIELD_A4: u32 = 0xa4;
    let biped = component_as_biped_model_form(e, form);
    if biped == 0 {
        return 0;
    }
    if reference == 0 {
        return engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0047_a300,
            crate::dispatch::forward::bgsmessageicon_forward_to_member(
                e,
                crate::word_as(biped + FIELD_A4)
            )
        );
    }
    let sex = component_owner_sex(e, reference);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_1280,
        crate::forms::component_members::message_icon_text(
            e,
            crate::word_as(biped),
            crate::word_as(sex)
        )
    )
}

// Typed from 00481090
pub fn tes_biped_model_form_get_biped_tes_model(e: &mut Engine, form: u32, reference: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    let biped = component_as_biped_model_form(e, form);
    if biped == 0 {
        return 0;
    }
    if reference == 0 {
        return biped + FIELD_C;
    }
    let sex = component_owner_sex(e, reference);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_1150,
        crate::forms::components::tes_biped_model_form_get_biped_tes_model_ov2(
            e,
            crate::word_as(Ptr::<()>::new(biped)),
            crate::word_as(sex)
        )
    )
}

// Typed from 00481540
pub fn tescontainer_update_extra_is_default(e: &mut Engine, this: Ptr, source: Ptr) {
    const P_OBJ: u32 = 4;
    const P_ITEM_EXTRA: u32 = 8;
    if source.is_null() {
        return;
    }
    let object = e.mem.u32(source.byte_add(P_OBJ).addr());
    e.mem.set_u32(this.byte_add(P_OBJ).addr(), object);
    let count = e.mem.i32(source.addr());
    e.mem.set_i32(this.addr(), count);
    let extra = e.mem.u32(source.byte_add(P_ITEM_EXTRA).addr());
    if (extra != 0)
        && (!engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_e9c0,
            crate::forms::inventory_updates::get_offset_2(e, crate::word_as(extra))
        ))
    {
        let copy = component_new_item_extra(e);
        e.mem.set_u32(this.byte_add(P_ITEM_EXTRA).addr(), copy);
        let source_extra = e.mem.u32(source.byte_add(P_ITEM_EXTRA).addr());
        let copy = e.mem.u32(this.byte_add(P_ITEM_EXTRA).addr());
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_e980,
            crate::forms::methods::initialize_offset(
                e,
                crate::word_as(copy),
                crate::word_as(source_extra)
            )
        );
    }
}

// Typed from 00483210
pub fn tesenchantableform_init_item(e: &mut Engine, this: Ptr, owner: Ptr) {
    const FIELD_4: u32 = 4;
    const BLOCK_BYTES: u32 = 4;
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_3594;
    const RECORD_3: u32 = 0x0101_c1c4;
    const SLOT: u32 = 0x130;
    const RECORD_4: u32 = 0x0101_c250;
    const RECORD_5: u32 = 0x0101_c208;
    const RECORD_6: u32 = 0x0101_af00;
    let base = this.addr();
    if e.mem.u32(base + FIELD_4) == 0 {
        return;
    }
    let slot = e.mem.alloc(BLOCK_BYTES);
    let id_in = e.mem.u32(base + FIELD_4);
    e.mem.set_u32(slot, id_in);
    if owner.addr() != 0 {
        let file = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(e, crate::word_as(owner), crate::word_as(u32::MAX))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(slot), crate::word_as(file))
        );
    }
    let id = e.mem.u32(slot);
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let found = engine_core::typed_call!(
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
    );
    e.mem.set_u32(base + FIELD_4, found);
    if found == 0 {
        if owner.addr() == 0 {
            e.call(0x005b_5e40, &args![RECORD_3, id]);
        } else {
            if e.call(0x0047_4cb0, &args![owner]).u32() != 0 {
                let name = e.vcall(owner.addr(), SLOT, &args![]).u32();
                e.call(0x005b_5e40, &args![RECORD_4, id, name]);
            } else {
                let owner_id = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0084_e3a0,
                    engine_core::typed::leaf::word_at_c(e, owner)
                );
                e.call(0x005b_5e40, &args![RECORD_5, id, owner_id]);
            }
        }
    }
    let enchantment = e.mem.u32(base + FIELD_4);
    if ((enchantment != 0) && (owner.addr() != 0))
        && (!engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_94f0,
            crate::magic::enchantment_item::suits_form(
                e,
                crate::word_as(enchantment),
                crate::word_as(owner)
            )
        ))
    {
        let owner_name = e.vcall(owner.addr(), SLOT, &args![]).u32();
        let owner_id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, owner)
        );
        let enchantment = e.mem.u32(base + FIELD_4);
        let enchantment_name = e.vcall(enchantment, SLOT, &args![]).u32();
        let enchantment = e.mem.u32(base + FIELD_4);
        let enchantment_id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, enchantment)
        );
        e.call(
            0x005b_5e40,
            &args![
                RECORD_6,
                enchantment_id,
                enchantment_name,
                owner_id,
                owner_name
            ],
        );
        e.mem.set_u32(base + FIELD_4, 0);
    }
    e.mem.free(slot);
}

// Typed from 00489120
pub fn tes_model_get_distant_model_name(e: &mut Engine, this: Ptr, buffer: u32) {
    const ARGUMENT: u32 = 0x104;
    const VALUE: u8 = 0x2e;
    const VALUE_2: u32 = 0x104;
    const FAR_SUFFIX: u32 = 0x0101_cf64;
    let name = component_model_name(e, this.addr());
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(buffer),
            crate::word_as(ARGUMENT),
            crate::word_as(name)
        )
    );
    let dot = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_ab30,
        crate::dispatch::forward::magicitem_forward_crt_strrchr(
            e,
            crate::word_as(buffer),
            u32::from(VALUE)
        )
    )
    .addr();
    if dot != 0 {
        let room = VALUE_2.wrapping_sub(dot.wrapping_sub(buffer));
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(dot),
                crate::word_as(room),
                crate::word_as(FAR_SUFFIX)
            )
        );
    }
}

// Typed from 0049c7b0
pub fn object_get(e: &mut Engine, first: Ptr, second: Ptr) -> u32 {
    component_compare_floats(e.mem.f32(first.addr()), e.mem.f32(second.addr()))
}

// Typed from 0049c800
pub fn get_offset(e: &mut Engine, first: Ptr, second: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    component_compare_floats(
        e.mem.f32(first.addr() + FIELD_4),
        e.mem.f32(second.addr() + FIELD_4),
    )
}

// Typed from 004bc8f0
pub fn item_change_get_extra_total_count(e: &mut Engine, this: Ptr, include_worn: bool) -> i32 {
    let mut cursor = (Ptr::<()>::new(e.mem.u32(this.addr()))).addr();
    let mut total = 0i32;
    while cursor != 0 {
        let extra = crate::forms::tesform::list_item(e, cursor);
        if extra == 0 {
            break;
        }
        let is_default = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_d120, crate::extra_data::packages::is_default_for_container(e, crate::word_as(extra), 0u8); words extra, 0u32);
        if (!is_default)
            && (include_worn
                || (!engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8ab0, crate::extra_data::access::worn(e, crate::word_as(extra), false); words extra, 0u32)))
        {
            let count = i16::from_ne_bytes(
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8770,
                    crate::extra_data::access::count(e, crate::word_as(extra))
                )
                .to_ne_bytes(),
            );
            total += i32::from(count);
        }
        cursor = crate::forms::tesform::list_next(e, cursor);
    }
    total
}

// Typed from 004bcb70
pub fn inventorychanges_test_extra_has_leveled_item(e: &mut Engine, this: Ptr) -> bool {
    let mut cursor = (Ptr::<()>::new(e.mem.u32(this.addr()))).addr();
    while cursor != 0 {
        let extra = crate::forms::tesform::list_item(e, cursor);
        if extra == 0 {
            break;
        }
        if engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8750,
            crate::extra_data::access::has_leveled_item(e, crate::word_as(extra))
        ) {
            return true;
        }
        cursor = crate::forms::tesform::list_next(e, cursor);
    }
    false
}

// Typed from 004bcbd0
pub fn item_change_remove_original_changes(e: &mut Engine, this: Ptr) {
    let mut cursor = (Ptr::<()>::new(e.mem.u32(this.addr()))).addr();
    while cursor != 0 {
        let extra = crate::forms::tesform::list_item(e, cursor);
        if extra == 0 {
            break;
        }
        if engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8630,
            crate::extra_data::access::original_reference(e, crate::word_as(extra))
        ) != 0
        {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8600,
                crate::extra_data::access::remove_original_reference(e, crate::word_as(extra))
            );
        }
        cursor = crate::forms::tesform::list_next(e, cursor);
    }
}

// Typed from 004bcc30
pub fn item_change_number_leveled_extra(e: &mut Engine, this: Ptr) -> i32 {
    let mut cursor = (Ptr::<()>::new(e.mem.u32(this.addr()))).addr();
    let mut total = 0i32;
    while cursor != 0 {
        let extra = crate::forms::tesform::list_item(e, cursor);
        if extra == 0 {
            break;
        }
        if engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8750,
            crate::extra_data::access::has_leveled_item(e, crate::word_as(extra))
        ) {
            let count = i16::from_ne_bytes(
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8770,
                    crate::extra_data::access::count(e, crate::word_as(extra))
                )
                .to_ne_bytes(),
            );
            total += i32::from(count);
        }
        cursor = crate::forms::tesform::list_next(e, cursor);
    }
    total
}

// Typed from 004bccb0
pub fn inventorychanges_test_extra_test_d030(e: &mut Engine, this: Ptr) -> bool {
    let mut cursor = (Ptr::<()>::new(e.mem.u32(this.addr()))).addr();
    while cursor != 0 {
        let extra = crate::forms::tesform::list_item(e, cursor);
        if extra == 0 {
            break;
        }
        if engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_d030,
            crate::extra_data::packages::only_owner_defaults(e, crate::word_as(extra))
        ) {
            return true;
        }
        cursor = crate::forms::tesform::list_next(e, cursor);
    }
    false
}

// Typed from 004bddd0
pub fn item_change_get_worn(e: &mut Engine, this: Ptr, flag: u8) -> bool {
    let mut cursor = (Ptr::<()>::new(e.mem.u32(this.addr()))).addr();
    while cursor != 0 {
        let extra = crate::forms::tesform::list_item(e, cursor);
        if extra == 0 {
            break;
        }
        if engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8ab0, crate::extra_data::access::worn(e, crate::word_as(extra), crate::word_as(u32::from(flag))); words extra, u32::from(flag))
        {
            return true;
        }
        cursor = crate::forms::tesform::list_next(e, cursor);
    }
    false
}

// Typed from 004bde40
pub fn item_change_get_script(e: &mut Engine, this: Ptr) -> u32 {
    let mut cursor = (Ptr::<()>::new(e.mem.u32(this.addr()))).addr();
    while cursor != 0 {
        let extra = crate::forms::tesform::list_item(e, cursor);
        if extra == 0 {
            break;
        }
        if engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8800,
            crate::extra_data::access::script(e, crate::word_as(extra))
        ) != 0
        {
            return engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8800,
                crate::extra_data::access::script(e, crate::word_as(extra))
            );
        }
        cursor = crate::forms::tesform::list_next(e, cursor);
    }
    0
}

// Typed from 004bdea0
pub fn item_change_get_script_locals(e: &mut Engine, this: Ptr) -> u32 {
    let mut cursor = (Ptr::<()>::new(e.mem.u32(this.addr()))).addr();
    while cursor != 0 {
        let extra = crate::forms::tesform::list_item(e, cursor);
        if extra == 0 {
            break;
        }
        if engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8830,
            crate::extra_data::access::script_locals(e, crate::word_as(extra))
        ) != 0
        {
            return engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8830,
                crate::extra_data::access::script_locals(e, crate::word_as(extra))
            );
        }
        cursor = crate::forms::tesform::list_next(e, cursor);
    }
    0
}

// Typed from 004bed00
pub fn inventorychanges_invoke_extra_after_load_game(e: &mut Engine, this: Ptr) {
    const P_CONTAINER_OBJ: u32 = 8;
    let mut cursor = (Ptr::<()>::new(e.mem.u32(this.addr()))).addr();
    while cursor != 0 {
        if engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, cursor)
        ) {
            break;
        }
        let extra = crate::forms::tesform::list_item(e, cursor);
        if extra != 0 {
            let form = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_OBJ).addr()))).addr();
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_6020,
                crate::extra_data::save_game::init_loaded(
                    e,
                    crate::word_as(extra),
                    0u32,
                    0u32,
                    0u32,
                    crate::word_as(form)
                )
            );
        }
        cursor = crate::forms::tesform::list_next(e, cursor);
    }
}

// Typed from 004bed60
pub fn item_change_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const P_CONTAINER_OBJ: u32 = 8;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 4;
    const FIELD_1: u32 = 1;
    let form = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_OBJ).addr()))).addr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(form), 0u32)
    );
    let number = this.addr() + FIELD_4;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(number),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    let mut written = 0u32;
    let start = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    let mut cursor = (Ptr::<()>::new(e.mem.u32(this.addr()))).addr();
    while cursor != 0 {
        let extra = crate::forms::tesform::list_item(e, cursor);
        if extra != 0 {
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_6a30,
                crate::extra_data::buffered::save_game_buffered(
                    e,
                    crate::word_as(extra),
                    crate::word_as(buffer)
                )
            );
            written += FIELD_1;
        }
        cursor = crate::forms::tesform::list_next(e, cursor);
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(written),
            crate::word_as(start)
        )
    );
}

// Typed from 004bef60
pub fn inventorychanges_invoke_extra_after_load_game_buffer(
    e: &mut Engine,
    this: Ptr,
    argument: u32,
) {
    const P_CONTAINER_OBJ: u32 = 8;
    let mut cursor = (Ptr::<()>::new(e.mem.u32(this.addr()))).addr();
    while cursor != 0 {
        let extra = crate::forms::tesform::list_item(e, cursor);
        if extra != 0 {
            let form = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_OBJ).addr()))).addr();
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_ceb0,
                crate::extra_data::buffered::fix_up_loaded(
                    e,
                    crate::word_as(extra),
                    crate::word_as(argument),
                    crate::word_as(form)
                )
            );
        }
        cursor = crate::forms::tesform::list_next(e, cursor);
    }
}

// Typed from 004bfc80
pub fn inventorychanges_test_extra_get_worn(e: &mut Engine, this: Ptr) -> bool {
    const P_CONTAINER_OBJ: u32 = 8;
    const LIMIT: u32 = 0x18;
    let mut found = false;
    let mut cursor = (Ptr::<()>::new(e.mem.u32(this.addr()))).addr();
    while cursor != 0 {
        let entry = crate::forms::tesform::list_item(e, cursor);
        if entry == 0 {
            break;
        }
        let form = {
            let container_object_this = Ptr::<()>::new(entry);
            (Ptr::<()>::new(
                e.mem
                    .u32(container_object_this.byte_add(P_CONTAINER_OBJ).addr()),
            ))
            .addr()
        };
        if (component_form_type_of(e, form) == LIMIT) && (!found) {
            let armor = {
                let container_object_this = Ptr::<()>::new(entry);
                (Ptr::<()>::new(
                    e.mem
                        .u32(container_object_this.byte_add(P_CONTAINER_OBJ).addr()),
                ))
                .addr()
            };
            let mut inner = e.mem.u32(entry);
            while inner != 0 {
                let extra = crate::forms::tesform::list_item(e, inner);
                if (extra == 0) || found {
                    break;
                }
                if engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8ab0, crate::extra_data::access::worn(e, crate::word_as(extra), false); words extra, 0u32)
                    && engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004b_fd80,
                        crate::forms::fields::inventorychanges_test_bit_0_at_180(
                            e,
                            crate::word_as(Ptr::<()>::new(armor))
                        )
                    )
                {
                    found = true;
                }
                inner = crate::forms::tesform::list_next(e, inner);
            }
        }
        cursor = crate::forms::tesform::list_next(e, cursor);
    }
    found
}

// Typed from 004d4030
pub fn inventorychanges_invoke_in_order(e: &mut Engine, this: Ptr) {
    let mut cursor = e.mem.u32(this.addr());
    while cursor != 0 {
        if engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, cursor)
        ) {
            break;
        }
        let entry = crate::forms::tesform::list_item(e, cursor);
        if entry != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_ed00,
                crate::forms::record_streams::inventorychanges_invoke_extra_after_load_game(
                    e,
                    crate::word_as(Ptr::<()>::new(entry))
                ); inline);
        }
        cursor = crate::forms::tesform::list_next(e, cursor);
    }
}

// Typed from 004d43c0
pub fn inventorychanges_get_offset(e: &mut Engine, this: Ptr, form: u32, extra: u32) -> i32 {
    const FIELD_1: i32 = 1;
    if (form == 0) || (extra == 0) {
        return -1;
    }
    let mut cursor = e.mem.u32(this.addr());
    while cursor != 0 {
        let entry = crate::forms::tesform::list_item(e, cursor);
        cursor = crate::forms::tesform::list_next(e, cursor);
        if (entry != 0)
            && ((engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_ddc0,
                engine_core::typed::leaf::word_at_8(e, entry)
            )) == form)
        {
            let mut index = 0i32;
            let mut lists = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, entry)
            );
            while lists != 0 {
                let item = crate::forms::tesform::list_item(e, lists);
                if (item != 0) && (item == extra) {
                    return index;
                }
                index += FIELD_1;
                lists = crate::forms::tesform::list_next(e, lists);
            }
            return -1;
        }
    }
    -1
}

// Typed from 004d4480
pub fn inventorychanges_get_offset_2(e: &mut Engine, this: Ptr, form: u32, index: i32) -> u32 {
    const FIELD_1: i32 = 1;
    if (form == 0) || (index == (-1)) {
        return 0;
    }
    let mut cursor = e.mem.u32(this.addr());
    while cursor != 0 {
        let entry = crate::forms::tesform::list_item(e, cursor);
        cursor = crate::forms::tesform::list_next(e, cursor);
        if (entry != 0)
            && ((engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_ddc0,
                engine_core::typed::leaf::word_at_8(e, entry)
            )) == form)
        {
            let mut position = 0i32;
            let mut lists = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, entry)
            );
            while lists != 0 {
                let item = crate::forms::tesform::list_item(e, lists);
                if position == index {
                    return item;
                }
                position += FIELD_1;
                lists = crate::forms::tesform::list_next(e, lists);
            }
            return 0;
        }
    }
    0
}

// Typed from 004fcc20
pub fn initialize(e: &mut Engine, this: Ptr) {
    const VALUE: u32 = 0x0001_0000;
    const STEP: u32 = 4;
    const CONSTANT_AT_08: u32 = 0x0101_3974;
    const STEP_2: u32 = 8;
    const CONSTANT_AT_0C: u32 = 0x0102_2958;
    const STEP_3: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const STEP_4: u32 = 0x2c;
    const CONSTANT_AT_30: u32 = 0x0101_6248;
    const STEP_5: u32 = 0x30;
    const STEP_6: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_40: u32 = 0x40;
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    const FIELD_4C: u32 = 0x4c;
    const STEP_7: u32 = 0x50;
    let base = this.addr();
    let zero = crate::native::to_float(0.0f64).to_bits();
    e.mem.set_u32(base, VALUE);
    e.mem.set_u32(base.wrapping_add(STEP), zero);
    let value = component_copy(e, CONSTANT_AT_08);
    e.mem.set_u32(base.wrapping_add(STEP_2), value);
    let value = component_copy(e, CONSTANT_AT_0C);
    e.mem.set_u32(base.wrapping_add(STEP_3), value);
    for offset in [FIELD_18, FIELD_1C, FIELD_20] {
        e.mem.set_u32(base.wrapping_add(offset), zero);
    }
    for offset in [FIELD_10, FIELD_14, FIELD_24, FIELD_28] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.mem.set_u32(base.wrapping_add(STEP_4), zero);
    let value = component_copy(e, CONSTANT_AT_30);
    e.mem.set_u32(base.wrapping_add(STEP_5), value);
    e.mem.set_u32(base.wrapping_add(STEP_6), zero);
    for offset in [FIELD_38, FIELD_3C, FIELD_40] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    for offset in [FIELD_44, FIELD_48, FIELD_4C] {
        e.mem.set_u32(base.wrapping_add(offset), zero);
    }
    e.mem.set_u32(
        base.wrapping_add(STEP_7),
        crate::native::to_float(1.0f64).to_bits(),
    );
}

// Typed from 0050c000
pub fn update_list_head(e: &mut Engine, this: Ptr, owner: u32, level: u16) -> u32 {
    const FIELD_30: u32 = 0x30;
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_3060;
    const RECORD_3: u32 = 0x0118_7818;
    let list = this.addr() + FIELD_30;
    let mut result = 0u32;
    e.with_stack(FRAME_BYTES, |e, locals| {
        let added = locals.addr();
        let single = added + FIELD_4;
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_78a0,
            crate::forms::leveled_list::use_all(e, crate::word_as(list))
        ) {
            let mut node = engine_core::typed_call!(
                engine_core::typed::shared::FAMILY,
                0x0071_7e50,
                engine_core::typed::shared::address_plus_4(e, list)
            );
            while node != 0 {
                let item = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0068_15c0,
                    engine_core::typed::leaf::same_word(e, node)
                );
                let entry = e.mem.u32(item);
                if entry != 0 {
                    if result == 0 {
                        result = component_new_form_list(e);
                    }
                    let entry_form = e.mem.u32(entry);
                    let form = engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_43fb,
                        crate::crt::rtti::rt_dyn_cast(
                            e,
                            crate::word_as(entry_form),
                            0u32,
                            crate::word_as(RECORD),
                            crate::word_as(RECORD_2),
                            0u32
                        )
                    );
                    e.mem.set_u32(added, form);
                    if form != 0 {
                        crate::forms::unplaced_a_005::prepend(e, result, added);
                    } else {
                        let entry_form = e.mem.u32(entry);
                        let nested = engine_core::typed_call!(
                            crate::crt::FAMILY,
                            0x00ec_43fb,
                            crate::crt::rtti::rt_dyn_cast(
                                e,
                                crate::word_as(entry_form),
                                0u32,
                                crate::word_as(RECORD),
                                crate::word_as(RECORD_3),
                                0u32
                            )
                        );
                        if nested != 0 {
                            let picked = e
                                .inline_helper()
                                .call(0x0050_bf90, &args![Ptr::<()>::new(nested), owner, level])
                                .u32();
                            e.mem.set_u32(added, picked);
                            if picked != 0 {
                                crate::forms::unplaced_a_005::prepend(e, result, added);
                            }
                        }
                    }
                }
                node = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0072_6070,
                    engine_core::typed::leaf::word_at_4(e, node)
                );
            }
        } else {
            let picked = e
                .inline_helper()
                .call(0x0050_bf90, &args![this, owner, level])
                .u32();
            e.mem.set_u32(single, picked);
            if picked != 0 {
                result = component_new_form_list(e);
                crate::forms::unplaced_a_005::prepend(e, result, single);
            }
        }
    });
    result
}

// Typed from 005fa200
pub fn tescreature_invoke_index_in_group(e: &mut Engine, this: Ptr, index: u32, value: u32) {
    const ARGUMENT: u32 = 0x400;
    const MASK: u32 = 0xff;
    const SLOT: u32 = 0x48;
    const ARGUMENT_2: u32 = 0x200;
    const LIMIT: u32 = 0x38;
    const LIMIT_2: i32 = 0xffff;
    const VALUE: u32 = 0xffff;
    const MASK_2: u32 = 0xffff;
    const FIELD_10C: u32 = 0x10c;
    if engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6d70, crate::magic::effect_item_list::value_has_flag(e, crate::word_as(index), crate::word_as(ARGUMENT)); registers index, ARGUMENT).u8() != 0 {
        engine_core::typed_call!(crate::forms::FAMILY, 0x005f_a2c0, crate::forms::fields::tescreature_write_u8_at_12d(e, crate::word_as(this), crate::word_as(value & MASK)); words this, value & MASK);
        e.vcall(this.addr(), SLOT, &args![ARGUMENT_2]);
    } else {
        if index == LIMIT {
            let signed = i32::from_ne_bytes(value.to_ne_bytes());
            let stored = if signed < 0 {
                0u32
            } else if signed > LIMIT_2 {
                VALUE
            } else {
                value & MASK_2
            };
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_ff50, crate::forms::component_members::set_attack_damage(e, crate::word_as(this.addr() + FIELD_10C), crate::word_as(stored)); words this.addr() + FIELD_10C, stored);
        } else {
            engine_core::typed_call!(crate::forms::FAMILY, 0x005f_12d0, crate::forms::actor_base::set_actor_value(e, crate::word_as(this), crate::word_as(index), crate::word_as(value)));
        }
    }
}

// Typed from 005fd690
pub fn tesfaction_invoke_offset(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FIELD_24: u32 = 0x24;
    const ARGUMENT: u32 = 2;
    const FIELD_34: u32 = 0x34;
    const ARGUMENT_2: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_c9d0,
        crate::forms::record_values::tesreactionform_invoke_frame_bytes(
            e,
            crate::word_as(base + FIELD_24),
            crate::word_as(buffer)
        )
    );
    if component_flag_set(buffer, e, ARGUMENT) {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + FIELD_34),
                crate::word_as(ARGUMENT_2),
                0u32
            )
        );
    }
    if component_flag_set(buffer, e, RECORD) {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + FIELD_44),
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
                crate::word_as(base + FIELD_48),
                crate::word_as(ARGUMENT_2),
                0u32
            )
        );
    }
}

// Typed from 0067b310
pub fn tes_dialogue_package_data_copy(e: &mut Engine, this: Ptr, source: Ptr) {
    const F_FOV: u32 = 4;
    const F_DISTANCE_START_TALKING: u32 = 0x14;
    const B_NO_HEADTRACKING: u32 = 0x10;
    const P_TARGET_LOCATION: u32 = 0xc;
    const PTOPIC: u32 = 8;
    const B_DO_NOT_CONTROL_TARGET: u32 = 0x11;
    const B_SAY_TO: u32 = 0x18;
    const E_TRIGGER_TYPE: u32 = 0x1c;
    let other = component_cast_to_dialogue_data(e, source);
    if other.is_null() {
        return;
    }
    let fov = e.mem.f32(other.byte_add(F_FOV).addr());
    e.mem.set_f32(this.byte_add(F_FOV).addr(), fov);
    let distance = e.mem.f32(other.byte_add(F_DISTANCE_START_TALKING).addr());
    e.mem
        .set_f32(this.byte_add(F_DISTANCE_START_TALKING).addr(), distance);
    let no_headtracking = e.mem.u8(other.byte_add(B_NO_HEADTRACKING).addr());
    e.mem
        .set_u8(this.byte_add(B_NO_HEADTRACKING).addr(), no_headtracking);
    let old_location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_TARGET_LOCATION).addr()));
    if !old_location.is_null() {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_0b30,
            crate::forms::destroy::package_location_destructor(
                e,
                crate::word_as(old_location),
                1u32
            )
        );
        e.mem.set_u32(
            this.byte_add(P_TARGET_LOCATION).addr(),
            (Ptr::<()>::NULL).addr(),
        );
    }
    let source_location = Ptr::<()>::new(e.mem.u32(other.byte_add(P_TARGET_LOCATION).addr()));
    if !source_location.is_null() {
        let location = component_new_package_location(e);
        e.mem
            .set_u32(this.byte_add(P_TARGET_LOCATION).addr(), location.addr());
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f4d0,
            crate::forms::package_location::copy_location(
                e,
                crate::word_as(location),
                crate::word_as(source_location),
                false
            )
        );
    }
    let topic = Ptr::<()>::new(e.mem.u32(other.byte_add(PTOPIC).addr()));
    e.mem.set_u32(this.byte_add(PTOPIC).addr(), topic.addr());
    let do_not_control = e.mem.u8(other.byte_add(B_DO_NOT_CONTROL_TARGET).addr());
    e.mem.set_u8(
        this.byte_add(B_DO_NOT_CONTROL_TARGET).addr(),
        do_not_control,
    );
    let say_to = e.mem.u8(other.byte_add(B_SAY_TO).addr());
    e.mem.set_u8(this.byte_add(B_SAY_TO).addr(), say_to);
    let trigger = e.mem.u32(other.byte_add(E_TRIGGER_TYPE).addr());
    e.mem.set_u32(this.byte_add(E_TRIGGER_TYPE).addr(), trigger);
}

// Typed from 0067c110
pub fn tes_follow_package_data_copy(e: &mut Engine, this: Ptr, source: Ptr) {
    const F_TRIGGER_RADIUS: u32 = 8;
    const P_START_LOCATION: u32 = 4;
    let other = component_cast_to_follow_data(e, source);
    if other.is_null() {
        return;
    }
    let radius = e.mem.f32(other.byte_add(F_TRIGGER_RADIUS).addr());
    e.mem.set_f32(
        this.byte_add(F_TRIGGER_RADIUS).addr(),
        engine_core::x87::x87_quiet(radius),
    );
    let old_location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_START_LOCATION).addr()));
    if !old_location.is_null() {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_0b30,
            crate::forms::destroy::package_location_destructor(
                e,
                crate::word_as(old_location),
                1u32
            )
        );
        e.mem.set_u32(
            this.byte_add(P_START_LOCATION).addr(),
            (Ptr::<()>::NULL).addr(),
        );
    }
    let source_location = Ptr::<()>::new(e.mem.u32(other.byte_add(P_START_LOCATION).addr()));
    if !source_location.is_null() {
        let location = component_new_package_location(e);
        e.mem
            .set_u32(this.byte_add(P_START_LOCATION).addr(), location.addr());
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f4d0,
            crate::forms::package_location::copy_location(
                e,
                crate::word_as(location),
                crate::word_as(source_location),
                false
            )
        );
    }
}

// Typed from 0067c860
pub fn tes_use_item_package_data_copy(e: &mut Engine, this: Ptr, source: Ptr) {
    const P_SEARCH_LOCATION: u32 = 4;
    let other = component_cast_to_use_item_data(e, source);
    if other.is_null() {
        return;
    }
    let old_location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_SEARCH_LOCATION).addr()));
    if !old_location.is_null() {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_0b30,
            crate::forms::destroy::package_location_destructor(
                e,
                crate::word_as(old_location),
                1u32
            )
        );
        e.mem.set_u32(
            this.byte_add(P_SEARCH_LOCATION).addr(),
            (Ptr::<()>::NULL).addr(),
        );
    }
    let source_location = Ptr::<()>::new(e.mem.u32(other.byte_add(P_SEARCH_LOCATION).addr()));
    if !source_location.is_null() {
        let location = component_new_package_location(e);
        e.mem
            .set_u32(this.byte_add(P_SEARCH_LOCATION).addr(), location.addr());
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f4d0,
            crate::forms::package_location::copy_location(
                e,
                crate::word_as(location),
                crate::word_as(source_location),
                false
            )
        );
    }
}

// Typed from 00855010
pub fn change_data_initialize(e: &mut Engine, this: Ptr, form: Ptr, flags: u32) -> Ptr {
    const BLOCK_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x104;
    const ARGUMENT_2: u32 = 8;
    let key = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, form)
    );
    let cell = e.mem.alloc(BLOCK_BYTES);
    let found = (engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0085_3130,
        crate::dispatch::refs::map_lookup(
            e,
            crate::word_as(this),
            crate::word_as(key),
            crate::word_as(cell)
        )
    ) != 0);
    if !found {
        let scope = component_scope_enter_2(e, ARGUMENT);
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_2))
        )
        .addr();
        let change_data = if block != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_a2d0,
                crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
            )
            .addr()
        } else {
            0u32
        };
        e.mem.set_u32(cell, change_data);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_4700,
            crate::save::refs::set_at(
                e,
                crate::word_as(this),
                crate::word_as(key),
                crate::word_as(change_data)
            )
        );
        component_scope_leave(e, scope);
    }
    let change_data = Ptr::<()>::new(e.mem.u32(cell));
    e.mem.free(cell);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_4e40,
        crate::forms::methods::tessaveloadgame_add_flags(
            e,
            crate::word_as(change_data),
            crate::word_as(flags)
        )
    );
    change_data
}

// Typed from 00855100
pub fn change_data_query_map_get_at(e: &mut Engine, this: Ptr, key: u32) -> Ptr {
    const BLOCK_BYTES: u32 = 4;
    let cell = e.mem.alloc(BLOCK_BYTES);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0085_3130,
        crate::dispatch::refs::map_lookup(
            e,
            crate::word_as(this),
            crate::word_as(key),
            crate::word_as(cell)
        )
    );
    let found = e.mem.u32(cell);
    e.mem.free(cell);
    Ptr::<()>::new(found)
}

// Typed from 008558a0
pub fn save_stats_add_extra_stat(e: &mut Engine, this: Ptr, size: u32, description: Ptr) {
    const ARGUMENT: u32 = 0x267;
    const ARGUMENT_2: u32 = 8;
    const P_DESCRIPTION: u32 = 4;
    const BLOCK_BYTES: u32 = 4;
    const P_EXTRA_STATS: u32 = 4;
    let scope = component_scope_enter_2(e, ARGUMENT);
    let stat = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_2))
    ))
    .ptr::<()>();
    e.mem.set_u32(stat.addr(), size);
    let length = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(description))
    )
    .wrapping_add(1);
    let copy = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(length))
    ))
    .ptr::<()>();
    e.mem
        .set_u32(stat.byte_add(P_DESCRIPTION).addr(), copy.addr());
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(copy),
            crate::word_as(length),
            crate::word_as(description)
        )
    );
    let cell = e.mem.alloc(BLOCK_BYTES);
    e.mem.set_u32(cell, stat.addr());
    let extra_stats = Ptr::<()>::new(e.mem.u32(this.byte_add(P_EXTRA_STATS).addr()));
    crate::forms::unplaced_a_005::prepend(e, extra_stats, cell);
    e.mem.free(cell);
    component_scope_leave(e, scope);
}

// Typed from 00856300
pub fn tessaveloadgame_do_write(e: &mut Engine, _this: Ptr, file: Ptr, text: Ptr) -> bool {
    const BLOCK_BYTES: u32 = 0x10;
    let length = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(text))
    );
    let scratch = e.mem.alloc(BLOCK_BYTES);
    let error = e
        .call(0x0085_6350, &args![file, text, length, 0u32, scratch])
        .u32();
    e.mem.free(scratch);
    error == 0
}

// Typed from 008578b0
pub fn tessaveloadgame_destruct(e: &mut Engine, this: Ptr, file: Ptr, mode: u32) {
    const CASE: u32 = 3;
    const M_P_SAVE_GAME_LIST: u32 = 0x70;
    const BLOCK_BYTES: u32 = 4;
    const SLOT: u32 = 0;
    const CASE_2: u32 = 2;
    if file.is_null() {
        return;
    }
    match mode {
        0 | 1 | CASE => {
            let list = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_SAVE_GAME_LIST).addr()));
            if !list.is_null() {
                let cell = e.mem.alloc(BLOCK_BYTES);
                e.mem.set_u32(cell, file.addr());
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(list),
                        crate::word_as(cell)
                    )
                );
                e.mem.free(cell);
            }
            e.vcall(file.addr(), SLOT, &args![1u32]);
        }
        CASE_2 => {
            engine_core::typed_call!(
                crate::archives::FAMILY,
                0x00af_fd10,
                crate::archives::files::close(e, crate::word_as(file))
            );
        }
        _ => {}
    };
}

// Typed from 00857a10
pub fn tes_save_load_game_save_numeric_id(e: &mut Engine, this: Ptr, ids: Ptr, size: u32) {
    const SHIFT: u32 = 2;
    const BLOCK_BYTES: u32 = 4;
    const STEP: u32 = 4;
    const M_P_BUFFER: u32 = 0x14;
    const ARGUMENT: u32 = 4;
    let count = size >> SHIFT;
    let cell = e.mem.alloc(BLOCK_BYTES);
    for index in 0..count {
        let id = e.mem.u32(ids.addr() + index * STEP);
        let value = if crate::forms::unplaced_a_005::read_byte_81(e, this) != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0086_1b70,
                crate::forms::record_streams::tes_save_load_game_add_numeric_id_to_array(
                    e,
                    crate::word_as(this),
                    crate::word_as(id)
                )
            )
        } else {
            id
        };
        e.mem.set_u32(cell, value);
        let buffer = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_BUFFER).addr()));
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(buffer),
                crate::word_as(cell),
                crate::word_as(ARGUMENT)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_7bd0,
            crate::forms::methods::tessaveloadgame_set_m_p_buffer(
                e,
                crate::word_as(this),
                crate::word_as(ARGUMENT)
            )
        );
    }
    e.mem.free(cell);
}

// Typed from 0085a3d0
pub fn tes_save_load_game_add_form_to_deferred_deletions_list(
    e: &mut Engine,
    this: Ptr,
    form: Ptr,
) {
    const BLOCK_BYTES: u32 = 4;
    const FIELD_34: u32 = 0x34;
    let slot = e.mem.alloc(BLOCK_BYTES);
    e.mem.set_u32(slot, form.addr());
    let list = this.addr() + FIELD_34;
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_65d0,
        crate::forms::record_values::list_contains(e, crate::word_as(list), crate::word_as(slot))
    ) {
        crate::forms::unplaced_a_005::prepend(e, list, slot);
    }
    e.mem.free(slot);
}

// Typed from 0085a410
pub fn tessaveloadgame_update_list_contains(e: &mut Engine, this: Ptr, form: Ptr) {
    const BLOCK_BYTES: u32 = 4;
    const FIELD_34: u32 = 0x34;
    let slot = e.mem.alloc(BLOCK_BYTES);
    e.mem.set_u32(slot, form.addr());
    let list = this.addr() + FIELD_34;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_65d0,
        crate::forms::record_values::list_contains(e, crate::word_as(list), crate::word_as(slot))
    ) {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        );
    }
    e.mem.free(slot);
}

// Typed from 0085ef80
pub fn tessaveloadgame_initialize(e: &mut Engine, _this: Ptr, size: u16) -> Ptr {
    const FIELD_2: u32 = 2;
    const BLOCK_BYTES: u32 = 2;
    const ARGUMENT: u32 = 2;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, u32::from(size) + FIELD_2)
    )
    .addr();
    let header = e.mem.alloc(BLOCK_BYTES);
    e.mem.set_u16(header, size);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(block),
            crate::word_as(header),
            crate::word_as(ARGUMENT)
        )
    );
    e.mem.free(header);
    Ptr::<()>::new(block)
}

// Typed from 0085f010
pub fn tessaveloadgame_invoke_map_get_at(e: &mut Engine, this: Ptr, form: Ptr, size: u16) {
    const BLOCK_BYTES: u32 = 4;
    const M_P_ANIMATION_MAP: u32 = 0x58;
    let mut key = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, form)
    );
    let out = e.mem.alloc(BLOCK_BYTES);
    let map = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_ANIMATION_MAP).addr()));
    if (engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0085_3130,
        crate::dispatch::refs::map_lookup(
            e,
            crate::word_as(map),
            crate::word_as(key),
            crate::word_as(out)
        )
    ) != 0)
    {
        key = 0;
    }
    e.mem.free(out);
    let map = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_ANIMATION_MAP).addr()));
    engine_core::typed_call!(super::FAMILY,0x0085_efc0,super::save_blocks::read_block(e,this,map,key,size);inline);
}

// Typed from 0085f150
pub fn tessaveloadgame_update_player_get_animation(
    e: &mut Engine,
    this: Ptr,
    reference: Ptr,
    key: u32,
    buffer: Ptr,
) {
    const PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x1e4;
    const RTTI_REFERENCE: u32 = 0x0118_41cc;
    const RTTI_MOBILE_OBJECT: u32 = 0x0118_4920;
    const RTTI_BASE_PROCESS: u32 = 0x0118_a6b8;
    const RTTI_HIGH_PROCESS: u32 = 0x0118_a6d4;
    const SLOT_2: u32 = 0x3e4;
    const SLOT_3: u32 = 0x3e8;
    const M_P_BUFFER: u32 = 0x14;
    const BLOCK_BYTES: u32 = 4;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const ARGUMENT: u32 = 2;
    const STEP: u32 = 8;
    const SLOT_4: u32 = 0x3ec;
    let player = e.mem.u32(PLAYER);
    let animation = if reference.addr() == player {
        let first_person = if key == 0 { 1u32 } else { 0u32 };
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), crate::word_as(first_person)); words player, first_person)
    } else {
        e.vcall(reference.addr(), SLOT, &args![]).u32()
    };
    let mobile = component_checked_cast(e, reference.addr(), RTTI_REFERENCE, RTTI_MOBILE_OBJECT);
    let mut process_object = 0u32;
    let mut first = u32::MAX;
    let mut second = 0u32;
    if (mobile != 0) && (key != 0) {
        let process = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, mobile)
        );
        process_object = component_checked_cast(e, process, RTTI_BASE_PROCESS, RTTI_HIGH_PROCESS);
        if process_object != 0 {
            first = e.vcall(process_object, SLOT_2, &args![]).u32();
            second = e.vcall(process_object, SLOT_3, &args![]).u32();
        }
    }
    let saved = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_BUFFER).addr()));
    e.mem
        .set_u32(this.byte_add(M_P_BUFFER).addr(), buffer.addr());
    let skipped = e.mem.alloc(BLOCK_BYTES);
    let singleton = Ptr::<()>::new(e.mem.u32(SAVE_LOAD_GAME));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(singleton),
            crate::word_as(Ptr::<()>::new(skipped)),
            crate::word_as(ARGUMENT)
        )
    );
    e.mem.free(skipped);
    if animation != 0 {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_a1c0,
            crate::animation::save_game::fn_0049a1c0(
                e,
                crate::word_as(animation),
                crate::word_as(reference)
            )
        );
    }
    e.mem
        .set_u32(this.byte_add(M_P_BUFFER).addr(), saved.addr());
    if process_object != 0 {
        if second != 0 {
            second = e
                .call(0x0049_1040, &args![animation, second.wrapping_sub(STEP)])
                .u32();
        }
        e.vcall(process_object, SLOT_4, &args![first, second]);
    }
}

// Typed from 0085f3d0
pub fn tessaveloadgame_update_set_loading_state(
    e: &mut Engine,
    this: Ptr,
    reference: Ptr,
    buffer: Ptr,
) {
    const M_P_BUFFER: u32 = 0x14;
    const BLOCK_BYTES: u32 = 4;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const ARGUMENT: u32 = 2;
    let saved = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_BUFFER).addr()));
    e.mem
        .set_u32(this.byte_add(M_P_BUFFER).addr(), buffer.addr());
    let skipped = e.mem.alloc(BLOCK_BYTES);
    let singleton = Ptr::<()>::new(e.mem.u32(SAVE_LOAD_GAME));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(singleton),
            crate::word_as(Ptr::<()>::new(skipped)),
            crate::word_as(ARGUMENT)
        )
    );
    e.mem.free(skipped);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(reference), 0u32)
    );
    e.mem
        .set_u32(this.byte_add(M_P_BUFFER).addr(), saved.addr());
}

// Typed from 0085f6c0
pub fn tessaveloadgame_update_reference_apply_havok_block(
    e: &mut Engine,
    this: Ptr,
    reference: Ptr,
    buffer: Ptr,
) {
    const M_P_BUFFER: u32 = 0x14;
    const BLOCK_BYTES: u32 = 4;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const ARGUMENT: u32 = 2;
    let saved = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_BUFFER).addr()));
    e.mem
        .set_u32(this.byte_add(M_P_BUFFER).addr(), buffer.addr());
    let value = e.mem.alloc(BLOCK_BYTES);
    let singleton = Ptr::<()>::new(e.mem.u32(SAVE_LOAD_GAME));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(singleton),
            crate::word_as(Ptr::<()>::new(value)),
            crate::word_as(ARGUMENT)
        )
    );
    let value_read = u32::from(e.mem.u16(value));
    e.mem.free(value);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_0530,
        crate::cell_refs::object_refr::fn_00560530(
            e,
            crate::word_as(reference),
            crate::word_as(value_read)
        )
    );
    e.mem
        .set_u32(this.byte_add(M_P_BUFFER).addr(), saved.addr());
}

// Typed from 0085f710
pub fn tessaveloadgame_update_list_contains_2(e: &mut Engine, this: Ptr, form: Ptr) {
    const BLOCK_BYTES: u32 = 4;
    const FIELD_68: u32 = 0x68;
    let slot = e.mem.alloc(BLOCK_BYTES);
    e.mem.set_u32(slot, form.addr());
    let list = this.addr() + FIELD_68;
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_65d0,
        crate::forms::record_values::list_contains(e, crate::word_as(list), crate::word_as(slot))
    ) {
        crate::forms::unplaced_a_005::prepend(e, list, slot);
    }
    e.mem.free(slot);
}

// Typed from 0085f750
pub fn tessaveloadgame_invoke_ref_get_node(e: &mut Engine, this: Ptr) {
    const FIELD_68: u32 = 0x68;
    const RTTI_FORM: u32 = 0x0118_3028;
    const RTTI_ARROW_PROJECTILE: u32 = 0x011a_28e0;
    const BLOCK_BYTES: u32 = 0xc;
    let list = this.addr().wrapping_add(FIELD_68);
    let mut node = list;
    while node != 0 {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let item = e.mem.u32(slot);
        if item != 0 {
            let arrow = component_checked_cast(e, item, RTTI_FORM, RTTI_ARROW_PROJECTILE);
            if arrow != 0 {
                let target = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0085_f810,
                    crate::forms::methods::tessaveloadgame_get_offset(
                        e,
                        crate::word_as(Ptr::<()>::new(arrow))
                    )
                );
                if target != 0 {
                    let scene_node = engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_fcd0,
                        crate::dispatch::scene::reference_3d(e, crate::word_as(target))
                    )
                    .addr();
                    if scene_node != 0 {
                        let object = e.mem.alloc(BLOCK_BYTES);
                        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(object), 0.0f32, 0u8, 0u8); words object, 0.0f32, 0u32, 0u32);
                        engine_core::typed_call!(
                            crate::scene::FAMILY,
                            0x00a5_9c60,
                            crate::scene::walk::update(
                                e,
                                crate::word_as(scene_node),
                                crate::word_as(object)
                            )
                        );
                        e.mem.free(object);
                    }
                }
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008c_d210,
                    crate::ai::run_008caa70::apply_collision(e, crate::word_as(arrow))
                );
            }
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
}

// Typed from 008616f0
pub fn tes_save_load_game_get_saving_allowed(e: &mut Engine, _this: Ptr) -> bool {
    const PLAYER: u32 = 0x011d_ea3c;
    const LIMIT: i32 = 2;
    const LIMIT_2: i32 = 3;
    let player = e.mem.u32(PLAYER);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004f_8960,
        crate::dispatch::refs::word_108(e, crate::word_as(player))
    ))
    .i32()
        == LIMIT
    {
        return false;
    }
    let player = e.mem.u32(PLAYER);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004f_8960,
        crate::dispatch::refs::word_108(e, crate::word_as(player))
    ))
    .i32()
        == 1
    {
        return false;
    }
    let player = e.mem.u32(PLAYER);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_a740,
        crate::ai::process_tasks::playercharacter_address_of_b_ai_controlled_from_pos(
            e,
            crate::word_as(player)
        )
    ) {
        return false;
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4040,
        crate::cell_refs::operations::interface_manager_read_global(e)
    ) {
        return true;
    }
    let top_menu = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_23c0,
        crate::interface::interface_cpp::interface_get_top_menu_id(e)
    ))
    .i32();
    if (top_menu != 0) && (top_menu != LIMIT_2) {
        return false;
    }
    let menu_mode = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2640,
        crate::interface::interface_cpp::interface_get_menu_mode_type(e)
    ))
    .i32();
    (menu_mode == 0) || (menu_mode == LIMIT_2)
}

// Typed from 00861780
pub fn tes_save_load_game_add_created_base_object(e: &mut Engine, this: Ptr, form: Ptr) {
    const MSG_NULL_CREATED_BASE_OBJECT: u32 = 0x0108_1c18;
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const MSG_NON_CREATED_BASE_OBJECT: u32 = 0x0108_1bc8;
    const CREATED_BASE_OBJECTS_LIST: u32 = 0x2c;
    const BLOCK_BYTES: u32 = 4;
    if form.is_null() {
        e.call(0x005b_5e40, &args![MSG_NULL_CREATED_BASE_OBJECT]);
        return;
    }
    let form_id = component_form_key(e, form);
    let handler = e.mem.u32(DATA_HANDLER);
    if !engine_core::typed_call!(
        crate::save::FAMILY,
        0x0046_9860,
        crate::save::refs::is_created_id(e, crate::word_as(handler), crate::word_as(form_id))
    ) {
        let form_id = component_form_key(e, form);
        e.call(0x005b_5e40, &args![MSG_NON_CREATED_BASE_OBJECT, form_id]);
        return;
    }
    let list = this.addr() + CREATED_BASE_OBJECTS_LIST;
    let cell = e.mem.alloc(BLOCK_BYTES);
    let form_id = component_form_key(e, form);
    e.mem.set_u32(cell, form_id);
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_65d0,
        crate::forms::record_values::list_contains(e, crate::word_as(list), crate::word_as(cell))
    ) {
        let form_id = component_form_key(e, form);
        e.mem.set_u32(cell, form_id);
        crate::forms::unplaced_a_005::prepend(e, list, cell);
    }
    e.mem.free(cell);
}

// Typed from 00861b70
pub fn tes_save_load_game_add_numeric_id_to_array(e: &mut Engine, this: Ptr, id: u32) -> u32 {
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const NUMERIC_ID_ARRAY: u32 = 0x78;
    let handler = e.mem.u32(DATA_HANDLER);
    if engine_core::typed_call!(
        crate::save::FAMILY,
        0x0046_9860,
        crate::save::refs::is_created_id(e, crate::word_as(handler), crate::word_as(id))
    ) {
        return id;
    }
    let array = e.mem.u32(this.addr() + NUMERIC_ID_ARRAY);
    let count = component_array_count(e, array);
    for index in 0..count {
        let array = e.mem.u32(this.addr() + NUMERIC_ID_ARRAY);
        let slot = component_array_slot(e, array, index);
        if e.mem.u32(slot) == id {
            return index;
        }
    }
    let array = e.mem.u32(this.addr() + NUMERIC_ID_ARRAY);
    component_array_add(e, array, id)
}

// Typed from 00861c00
pub fn tessaveloadgame_query_data_handler_has_form(e: &mut Engine, this: Ptr, number: u32) -> u32 {
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const NUMERIC_ID_ARRAY: u32 = 0x78;
    let handler = e.mem.u32(DATA_HANDLER);
    if engine_core::typed_call!(
        crate::save::FAMILY,
        0x0046_9860,
        crate::save::refs::is_created_id(e, crate::word_as(handler), crate::word_as(number))
    ) {
        return number;
    }
    let array = e.mem.u32(this.addr() + NUMERIC_ID_ARRAY);
    let count = component_array_count(e, array);
    if number > count {
        return 0;
    }
    let array = e.mem.u32(this.addr() + NUMERIC_ID_ARRAY);
    let slot = component_array_slot(e, array, number);
    e.mem.u32(slot)
}

// Typed from 00861ea0
pub fn tes_invoke_get_tick_count_import(e: &mut Engine, _this: Ptr) {
    const LAST_POKE_TICK: u32 = 0x011d_e464;
    const POKE_INTERVAL: u32 = 0xbb8;
    const TES_OBJECT: u32 = 0x011d_ea10;
    let now = e.call(0x00fd_f060, &args![]).u32();
    let last = e.mem.u32(LAST_POKE_TICK);
    if (now > last.wrapping_add(POKE_INTERVAL))
        && (!(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5e80,
            crate::interface::interface_cpp_p2::interface_get_loading_menu_visible(e)
        ) != 0))
    {
        let tes = e.mem.u32(TES_OBJECT);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_7d70, crate::cell_refs::tes_p2::fn_00457d70(e, crate::word_as(tes), 1u8, engine_core::Ptr::new(0), 0u8); words tes, 1u32, 0u32, 0u32);
    }
}

// Typed from 00861ee0
pub fn tessaveloadgame_update_log_error(e: &mut Engine, this: Ptr, version: u8) {
    const OLDEST_COMPATIBLE_VERSION: u8 = 0x13;
    const MSG_OLD_LOAD_VERSION: u32 = 0x0108_1cf0;
    const OLDEST_COMPATIBLE_VERSION_2: u32 = 0x13;
    const M_C_CURRENT_VERSION: u32 = 0x80;
    if version < OLDEST_COMPATIBLE_VERSION {
        e.call(
            0x005b_5e40,
            &args![
                MSG_OLD_LOAD_VERSION,
                u32::from(version),
                OLDEST_COMPATIBLE_VERSION_2
            ],
        );
    }
    e.mem
        .set_u8(this.byte_add(M_C_CURRENT_VERSION).addr(), version);
}

// Typed from 00862110
pub fn tes_save_load_game_use_save_game_blocks(e: &mut Engine, _this: Ptr) -> bool {
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const LIMIT: u8 = 0x1f;
    const LIMIT_2: u8 = 0x5a;
    let game = e.mem.u32(SAVE_LOAD_GAME);
    let version = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(game))
    );
    if version < LIMIT {
        return false;
    }
    let game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(game))
    ) < LIMIT_2
}

// Typed from 008623a0
pub fn tessaveloadgame_invoke_array_remove_at(e: &mut Engine, this: Ptr, form: u32) {
    const M_P_INIT_ARRAY: u32 = 0x20;
    let array = (Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_INIT_ARRAY).addr()))).addr();
    if array == 0 {
        return;
    }
    let count = component_array_count(e, array);
    for index in 0..count {
        let array = (Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_INIT_ARRAY).addr()))).addr();
        let slot = component_array_slot(e, array, index);
        let entry = e.mem.u32(slot);
        if (entry != 0) && (e.mem.u32(entry) == form) {
            let array = (Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_INIT_ARRAY).addr()))).addr();
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0048_6b80,
                crate::scene::containers::words_remove_at(
                    e,
                    crate::word_as(array),
                    crate::word_as(index)
                )
            );
            component_delete(e, entry);
            return;
        }
    }
}

// Typed from 008632a0
pub fn tessaveloadgame_update_operator_new(e: &mut Engine, this: Ptr, form: Ptr) {
    const INIT_ITEM_ARRAY: u32 = 0xb0;
    const FORM_ARRAY_SIZE: u32 = 0x18;
    const FORM_ARRAY_GROW: u32 = 0x4e20;
    const FORM_ARRAY_INITIAL: u32 = 0x7d0;
    if !component_game_unavailable(e, this) {
        return;
    }
    if (e.mem.u32(this.addr() + INIT_ITEM_ARRAY)) == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(FORM_ARRAY_SIZE))
        )
        .addr();
        let array = if block != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_01d0,
                crate::forms::operations::construct_form_array(
                    e,
                    crate::word_as(block),
                    crate::word_as(FORM_ARRAY_GROW),
                    crate::word_as(FORM_ARRAY_INITIAL)
                )
            )
            .addr()
        } else {
            0u32
        };
        e.mem.set_u32(this.addr() + INIT_ITEM_ARRAY, array);
    }
    let array = e.mem.u32(this.addr() + INIT_ITEM_ARRAY);
    component_array_add(e, array, form.addr());
}

// Typed from 00863480
pub fn ni_t_pointer_map_unsigned_int_change_data_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_3640,
        crate::forms::record_streams::changes_map_destruct(e, crate::word_as(this)); inline);
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 008634b0
pub fn ni_t_pointer_map_unsigned_int_bs_simple_list_unsigned_int_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_3740,
        crate::forms::record_streams::tessaveloadgame_destruct_3(e, crate::word_as(this)); inline);
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 008634e0
pub fn ni_t_pointer_map_unsigned_int_bs_simple_list_exterior_cell_reference_data_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_3860,
        crate::forms::record_streams::tessaveloadgame_destruct_5(e, crate::word_as(this)); inline);
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 00863510
pub fn ni_t_pointer_map_unsigned_int_void_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_3960,
        crate::forms::record_streams::tessaveloadgame_destruct_7(e, crate::word_as(this)); inline);
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 00863540
pub fn ni_t_pointer_map_unsigned_char_bs_simple_list_load_form_header_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_3cd0,
        crate::forms::record_streams::tessaveloadgame_destruct_9(e, crate::word_as(this)); inline);
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 00863570
pub fn tessaveloadgame_destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_3ea0,
        crate::forms::record_streams::tessaveloadgame_destruct_11(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 008635d0
pub fn changes_map_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const CHANGES_MAP_ROOT_VTABLE: u32 = 0x0108_1ef8;
    component_construct_map_root(e, this, hash_size, CHANGES_MAP_ROOT_VTABLE)
}

// Typed from 00863640
pub fn changes_map_destruct(e: &mut Engine, this: Ptr) {
    const CHANGES_MAP_BASE_VTABLE: u32 = 0x0108_1e30;
    e.mem.set_u32(this.addr(), CHANGES_MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_36a0,
        crate::forms::record_streams::changes_map_destruct_2(e, crate::word_as(this)); inline);
}

// Typed from 008636a0
pub fn changes_map_destruct_2(e: &mut Engine, this: Ptr) {
    const CHANGES_MAP_ROOT_VTABLE: u32 = 0x0108_1ef8;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), CHANGES_MAP_ROOT_VTABLE);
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

// Typed from 008636d0
pub fn tessaveloadgame_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const INTERIOR_MAP_ROOT_VTABLE: u32 = 0x0108_1f18;
    component_construct_map_root(e, this, hash_size, INTERIOR_MAP_ROOT_VTABLE)
}

// Typed from 00863740
pub fn tessaveloadgame_destruct_3(e: &mut Engine, this: Ptr) {
    const INTERIOR_MAP_BASE_VTABLE: u32 = 0x0108_1e50;
    e.mem.set_u32(this.addr(), INTERIOR_MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_37a0,
        crate::forms::record_streams::tessaveloadgame_destruct_4(e, crate::word_as(this)); inline);
}

// Typed from 008637a0
pub fn tessaveloadgame_destruct_4(e: &mut Engine, this: Ptr) {
    const INTERIOR_MAP_ROOT_VTABLE: u32 = 0x0108_1f18;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), INTERIOR_MAP_ROOT_VTABLE);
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

// Typed from 008637d0
pub fn tessaveloadgame_construct_2(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const EXTERIOR_MAP_ROOT_VTABLE: u32 = 0x0108_1f38;
    component_construct_map_root(e, this, hash_size, EXTERIOR_MAP_ROOT_VTABLE)
}

// Typed from 00863860
pub fn tessaveloadgame_destruct_5(e: &mut Engine, this: Ptr) {
    const EXTERIOR_MAP_BASE_VTABLE: u32 = 0x0108_1e70;
    e.mem.set_u32(this.addr(), EXTERIOR_MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_38c0,
        crate::forms::record_streams::tessaveloadgame_destruct_6(e, crate::word_as(this)); inline);
}

// Typed from 008638c0
pub fn tessaveloadgame_destruct_6(e: &mut Engine, this: Ptr) {
    const EXTERIOR_MAP_ROOT_VTABLE: u32 = 0x0108_1f38;
    component_destroy_map_base(e, this, EXTERIOR_MAP_ROOT_VTABLE);
}

// Typed from 008638f0
pub fn tessaveloadgame_construct_3(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const NUMERIC_ID_MAP_ROOT_VTABLE: u32 = 0x0108_1f58;
    component_construct_map_root(e, this, hash_size, NUMERIC_ID_MAP_ROOT_VTABLE)
}

// Typed from 00863960
pub fn tessaveloadgame_destruct_7(e: &mut Engine, this: Ptr) {
    const NUMERIC_ID_MAP_BASE_VTABLE: u32 = 0x0108_1e90;
    e.mem.set_u32(this.addr(), NUMERIC_ID_MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_39c0,
        crate::forms::record_streams::tessaveloadgame_destruct_8(e, crate::word_as(this)); inline);
}

// Typed from 008639c0
pub fn tessaveloadgame_destruct_8(e: &mut Engine, this: Ptr) {
    const NUMERIC_ID_MAP_ROOT_VTABLE: u32 = 0x0108_1f58;
    component_destroy_map_base(e, this, NUMERIC_ID_MAP_ROOT_VTABLE);
}

// Typed from 008639f0
pub fn tessaveloadgame_construct_4(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const STATS_MAP_ROOT_VTABLE: u32 = 0x0108_1f78;
    component_construct_map_root(e, this, hash_size, STATS_MAP_ROOT_VTABLE)
}

// Typed from 00863cd0
pub fn tessaveloadgame_destruct_9(e: &mut Engine, this: Ptr) {
    const STATS_MAP_BASE_VTABLE: u32 = 0x0108_1eb0;
    e.mem.set_u32(this.addr(), STATS_MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_3d30,
        crate::forms::record_streams::tessaveloadgame_destruct_10(e, crate::word_as(this)); inline);
}

// Typed from 00863d30
pub fn tessaveloadgame_destruct_10(e: &mut Engine, this: Ptr) {
    const STATS_MAP_ROOT_VTABLE: u32 = 0x0108_1f78;
    component_destroy_map_base(e, this, STATS_MAP_ROOT_VTABLE);
}

// Typed from 00863e30
pub fn tessaveloadgame_construct_5(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const LOCAL_MAP_ROOT_VTABLE: u32 = 0x0108_1fa8;
    component_construct_map_root(e, this, hash_size, LOCAL_MAP_ROOT_VTABLE)
}

// Typed from 00863ea0
pub fn tessaveloadgame_destruct_11(e: &mut Engine, this: Ptr) {
    const LOCAL_MAP_VTABLE: u32 = 0x0108_1ed0;
    e.mem.set_u32(this.addr(), LOCAL_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_3f00,
        crate::forms::record_streams::tessaveloadgame_destruct_12(e, crate::word_as(this)); inline);
}

// Typed from 00863f00
pub fn tessaveloadgame_destruct_12(e: &mut Engine, this: Ptr) {
    const LOCAL_MAP_ROOT_VTABLE: u32 = 0x0108_1fa8;
    component_destroy_map_base(e, this, LOCAL_MAP_ROOT_VTABLE);
}

// Typed from 00863f30
pub fn ni_t_large_primitive_array_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0086_40e0,
        crate::dispatch::forward::ni_t_large_primitive_array_forward_array_destruct_body(
            e,
            crate::word_as(this)
        )
    );
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 00863f60
pub fn ni_t_map_base_unsigned_int_change_data_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_36a0,
        crate::forms::record_streams::changes_map_destruct_2(e, crate::word_as(this)); inline);
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 00863f90
pub fn ni_t_map_base_unsigned_int_bs_simple_list_unsigned_int_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_37a0,
        crate::forms::record_streams::tessaveloadgame_destruct_4(e, crate::word_as(this)); inline);
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 00863fc0
pub fn ni_t_map_base_unsigned_int_bs_simple_list_exterior_cell_reference_data_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_38c0,
        crate::forms::record_streams::tessaveloadgame_destruct_6(e, crate::word_as(this)); inline);
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 00863ff0
pub fn ni_t_map_base_unsigned_int_void_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_39c0,
        crate::forms::record_streams::tessaveloadgame_destruct_8(e, crate::word_as(this)); inline);
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 00864020
pub fn ni_t_map_base_unsigned_char_bs_simple_list_load_form_header_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_3d30,
        crate::forms::record_streams::tessaveloadgame_destruct_10(e, crate::word_as(this)); inline);
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0046_1330, tes_data_handler_new_cell(Ptr, u32, i32, i32, Ptr) -> Ptr),
        entry!(0x0047_7430, bgsdestructibleobjectform_query_get_extra_list(Ptr) -> u32),
        entry!(
            0x0047_7780,
            bgs_destructible_object_form_preload_replacement_models(Ptr, u32)
        ),
        entry!(0x0048_0e60, tes_biped_model_form_get_icon(u32, u32) -> u32),
        entry!(0x0048_0ef0, tesbipedmodelform_query_offset(u32, u32) -> u32),
        entry!(0x0048_0f80, tesbipedmodelform_query_offset_2(u32, u32) -> u32),
        entry!(0x0048_1090, tes_biped_model_form_get_biped_tes_model(u32, u32) -> u32),
        entry!(0x0048_1540, tescontainer_update_extra_is_default(Ptr, Ptr)),
        entry!(0x0048_3210, tesenchantableform_init_item(Ptr, Ptr)),
        entry!(0x0048_9120, tes_model_get_distant_model_name(Ptr, u32)),
        entry!(0x0049_c7b0, object_get(Ptr, Ptr) -> u32),
        entry!(0x0049_c800, get_offset(Ptr, Ptr) -> u32),
        entry!(0x004b_c8f0, item_change_get_extra_total_count(Ptr, bool) -> i32),
        entry!(0x004b_cb70, inventorychanges_test_extra_has_leveled_item(Ptr) -> bool),
        entry!(0x004b_cbd0, item_change_remove_original_changes(Ptr)),
        entry!(0x004b_cc30, item_change_number_leveled_extra(Ptr) -> i32),
        entry!(0x004b_ccb0, inventorychanges_test_extra_test_d030(Ptr) -> bool),
        entry!(0x004b_ddd0, item_change_get_worn(Ptr, u8) -> bool),
        entry!(0x004b_de40, item_change_get_script(Ptr) -> u32),
        entry!(0x004b_dea0, item_change_get_script_locals(Ptr) -> u32),
        entry!(
            0x004b_ed00,
            inventorychanges_invoke_extra_after_load_game(Ptr)
        ),
        entry!(0x004b_ed60, item_change_save_game(Ptr, u32)),
        entry!(
            0x004b_ef60,
            inventorychanges_invoke_extra_after_load_game_buffer(Ptr, u32)
        ),
        entry!(0x004b_fc80, inventorychanges_test_extra_get_worn(Ptr) -> bool),
        entry!(0x004d_4030, inventorychanges_invoke_in_order(Ptr)),
        entry!(0x004d_43c0, inventorychanges_get_offset(Ptr, u32, u32) -> i32),
        entry!(0x004d_4480, inventorychanges_get_offset_2(Ptr, u32, i32) -> u32),
        entry!(0x004f_cc20, initialize(Ptr)),
        entry!(0x0050_c000, update_list_head(Ptr, u32, u16) -> u32),
        entry!(
            0x005f_a200,
            tescreature_invoke_index_in_group(Ptr, u32, u32)
        ),
        entry!(0x005f_d690, tesfaction_invoke_offset(Ptr, Ptr)),
        entry!(0x0067_b310, tes_dialogue_package_data_copy(Ptr, Ptr)),
        entry!(0x0067_c110, tes_follow_package_data_copy(Ptr, Ptr)),
        entry!(0x0067_c860, tes_use_item_package_data_copy(Ptr, Ptr)),
        entry!(0x0085_5010, change_data_initialize(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0085_5100, change_data_query_map_get_at(Ptr, u32) -> Ptr),
        entry!(0x0085_58a0, save_stats_add_extra_stat(Ptr, u32, Ptr)),
        entry!(0x0085_6300, tessaveloadgame_do_write(Ptr, Ptr, Ptr) -> bool),
        entry!(0x0085_78b0, tessaveloadgame_destruct(Ptr, Ptr, u32)),
        entry!(
            0x0085_7a10,
            tes_save_load_game_save_numeric_id(Ptr, Ptr, u32)
        ),
        entry!(
            0x0085_a3d0,
            tes_save_load_game_add_form_to_deferred_deletions_list(Ptr, Ptr)
        ),
        entry!(0x0085_a410, tessaveloadgame_update_list_contains(Ptr, Ptr)),
        entry!(0x0085_ef80, tessaveloadgame_initialize(Ptr, u16) -> Ptr),
        entry!(
            0x0085_f010,
            tessaveloadgame_invoke_map_get_at(Ptr, Ptr, u16)
        ),
        entry!(
            0x0085_f150,
            tessaveloadgame_update_player_get_animation(Ptr, Ptr, u32, Ptr)
        ),
        entry!(
            0x0085_f3d0,
            tessaveloadgame_update_set_loading_state(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x0085_f6c0,
            tessaveloadgame_update_reference_apply_havok_block(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x0085_f710,
            tessaveloadgame_update_list_contains_2(Ptr, Ptr)
        ),
        entry!(0x0085_f750, tessaveloadgame_invoke_ref_get_node(Ptr)),
        entry!(0x0086_16f0, tes_save_load_game_get_saving_allowed(Ptr) -> bool),
        entry!(
            0x0086_1780,
            tes_save_load_game_add_created_base_object(Ptr, Ptr)
        ),
        entry!(0x0086_1b70, tes_save_load_game_add_numeric_id_to_array(Ptr, u32) -> u32),
        entry!(0x0086_1c00, tessaveloadgame_query_data_handler_has_form(Ptr, u32) -> u32),
        entry!(0x0086_1ea0, tes_invoke_get_tick_count_import(Ptr)),
        entry!(0x0086_1ee0, tessaveloadgame_update_log_error(Ptr, u8)),
        entry!(0x0086_2110, tes_save_load_game_use_save_game_blocks(Ptr) -> bool),
        entry!(
            0x0086_23a0,
            tessaveloadgame_invoke_array_remove_at(Ptr, u32)
        ),
        entry!(0x0086_32a0, tessaveloadgame_update_operator_new(Ptr, Ptr)),
        entry!(0x0086_3480, ni_t_pointer_map_unsigned_int_change_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0086_34b0, ni_t_pointer_map_unsigned_int_bs_simple_list_unsigned_int_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0086_34e0, ni_t_pointer_map_unsigned_int_bs_simple_list_exterior_cell_reference_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0086_3510, ni_t_pointer_map_unsigned_int_void_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0086_3540, ni_t_pointer_map_unsigned_char_bs_simple_list_load_form_header_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0086_3570, tessaveloadgame_destruct_2(Ptr, u32) -> Ptr),
        entry!(0x0086_35d0, changes_map_construct(Ptr, u32) -> Ptr),
        entry!(0x0086_3640, changes_map_destruct(Ptr)),
        entry!(0x0086_36a0, changes_map_destruct_2(Ptr)),
        entry!(0x0086_36d0, tessaveloadgame_construct(Ptr, u32) -> Ptr),
        entry!(0x0086_3740, tessaveloadgame_destruct_3(Ptr)),
        entry!(0x0086_37a0, tessaveloadgame_destruct_4(Ptr)),
        entry!(0x0086_37d0, tessaveloadgame_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0086_3860, tessaveloadgame_destruct_5(Ptr)),
        entry!(0x0086_38c0, tessaveloadgame_destruct_6(Ptr)),
        entry!(0x0086_38f0, tessaveloadgame_construct_3(Ptr, u32) -> Ptr),
        entry!(0x0086_3960, tessaveloadgame_destruct_7(Ptr)),
        entry!(0x0086_39c0, tessaveloadgame_destruct_8(Ptr)),
        entry!(0x0086_39f0, tessaveloadgame_construct_4(Ptr, u32) -> Ptr),
        entry!(0x0086_3cd0, tessaveloadgame_destruct_9(Ptr)),
        entry!(0x0086_3d30, tessaveloadgame_destruct_10(Ptr)),
        entry!(0x0086_3e30, tessaveloadgame_construct_5(Ptr, u32) -> Ptr),
        entry!(0x0086_3ea0, tessaveloadgame_destruct_11(Ptr)),
        entry!(0x0086_3f00, tessaveloadgame_destruct_12(Ptr)),
        entry!(0x0086_3f30, ni_t_large_primitive_array_destruct(Ptr, u32) -> Ptr),
        entry!(0x0086_3f60, ni_t_map_base_unsigned_int_change_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0086_3f90, ni_t_map_base_unsigned_int_bs_simple_list_unsigned_int_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0086_3fc0, ni_t_map_base_unsigned_int_bs_simple_list_exterior_cell_reference_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0086_3ff0, ni_t_map_base_unsigned_int_void_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0086_4020, ni_t_map_base_unsigned_char_bs_simple_list_load_form_header_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
