use crate::native::Real;
use engine_core::x87::x87_step;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_masters_list(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_4df0,
        crate::forms::fields::tesdatahandler_member_address_at_3ec(e, crate::word_as(this))
    )
    .addr()
}

pub(super) fn component_reaction_list(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, this)
    )
}

pub(super) fn component_node_item(e: &mut Engine, node: u32) -> u32 {
    let at = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, node)
    );
    e.mem.u32(at)
}

fn component_as_weight_form(e: &mut Engine, other: u32) -> u32 {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_WEIGHT_FORM: u32 = 0x0118_3274;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_TES_WEIGHT_FORM),
            0u32
        )
    )
}

fn component_cast_to_projectile(e: &mut Engine, other: u32) -> Ptr {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_BGS_PROJECTILE: u32 = 0x0118_6228;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_BGS_PROJECTILE),
            0u32
        )
    ))
    .ptr::<()>()
}

fn component_percent_byte(e: &mut Engine, this: Ptr, offset: u32) -> f32 {
    const PERCENT_SCALE: u32 = 0x0102_3128;
    let value = f64::from(e.mem.u8(this.addr() + offset));
    let scaled = (crate::native::Main24::narrow(value)
        * crate::native::Main24::narrow(e.mem.f64(PERCENT_SCALE)))
    .wide();
    f32::from_bits(crate::native::to_float(scaled).to_bits())
}

fn component_show_message(e: &mut Engine, text: u32, second: u32) {
    const MESSAGE_FLOAT: u32 = 0x0101_62c0;
    let float = engine_core::x87::x87_quiet_bits(e.mem.u32(MESSAGE_FLOAT));
    e.call(0x0070_52f0, &args![text, second, 0u32, 0u32, float, 0u32]);
}

fn component_queue_ammo_and_impact_files(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const AMMO_PRELOADABLE: u32 = 0x54;
    const SLOT: u32 = 0x10;
    const P_IMPACT_DATA_SET: u32 = 0x24c;
    const IMPACT_DATA_SET_PRELOADABLE: u32 = 0x18;
    if e.call(0x0052_5a90, &args![this, 0u32]).u32() != 0 {
        let preloadable = e.call(0x0052_5a90, &args![this, 0u32]).u32() + AMMO_PRELOADABLE;
        e.vcall(preloadable, SLOT, &args![first, second]);
    }
    let impact_data_set = Ptr::<()>::new(e.mem.u32(this.byte_add(P_IMPACT_DATA_SET).addr()));
    if !impact_data_set.is_null() {
        e.vcall(
            impact_data_set.addr() + IMPACT_DATA_SET_PRELOADABLE,
            SLOT,
            &args![first, second],
        );
    }
}

fn component_float_to_int_2(e: &mut Engine, at: u32) -> i32 {
    let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(at));
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(e, crate::word_as(bits))
    )
}

fn component_cast_climate(e: &mut Engine, other: Ptr) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_CLIMATE: u32 = 0x0118_4170;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_CLIMATE),
            0u32
        )
    )
}

// Typed from 0040e920
pub fn get_offset(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    if other.addr() == 0 {
        return true;
    }
    if e.mem.u32(this.addr()) != e.mem.u32(other.addr()) {
        return true;
    }
    if (e.mem.u32(this.addr() + FIELD_4)) != (e.mem.u32(other.addr() + FIELD_4)) {
        return true;
    }
    let mine = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this.addr() + FIELD_8),
    )));
    let theirs = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(other.addr() + FIELD_8),
    )));
    mine != theirs
}

// Typed from 0040e9c0
pub fn get_offset_2(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_8: u32 = 8;
    const DOUBLE_ONE: u32 = 0x0101_2070;
    if e.mem.u32(this.addr()) != 0 {
        return false;
    }
    let value = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this.addr() + FIELD_8),
    )));
    let one = e.mem.f64(DOUBLE_ONE);
    value == one
}

// Typed from 0040eb90
pub fn container_item_extra_update_float_larger(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD_8: u32 = 8;
    let smaller = {
        let a = 1.0f32;
        if (f64::from(value)) > f64::from(a) {
            engine_core::x87::x87_quiet(a)
        } else {
            engine_core::x87::x87_quiet(value)
        }
    };
    let clamped = e
        .call(0x0040_4010, &args![0.0f32.to_bits(), smaller.to_bits()])
        .f32();
    e.mem
        .set_f32(this.addr() + FIELD_8, engine_core::x87::x87_quiet(clamped));
}

// Typed from 004623f0
pub fn tesdatahandler_clear(e: &mut Engine, this: Ptr, flag: u8) -> u8 {
    const TLS_FLAG_WORD: u32 = 0x294;
    let before = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0046_2480,
        crate::game_update::changes::thread_not_loading(e, crate::word_as(this))
    );
    let word = e.tls() + TLS_FLAG_WORD;
    let value = e.mem.u32(word);
    let value = if flag == 0 { value | 1 } else { value & (!1) };
    e.mem.set_u32(word, value);
    u8::from(before)
}

// Typed from 00469570
pub fn tesdatahandler_get_tls_flag_word(e: &mut Engine) -> bool {
    const TLS_FLAG_WORD: u32 = 0x294;
    const MASK: u32 = 2;
    let tls = e.tls();
    (e.mem.u32(tls + TLS_FLAG_WORD) & MASK) != 0
}

// Typed from 0046e8a0
pub fn tesdatahandler_get_offset(e: &mut Engine) -> u32 {
    const FIELD_2B8: u32 = 0x2b8;
    let tls = e.tls();
    e.mem.u32(tls + FIELD_2B8)
}

// Typed from 0046f090
pub fn tesdatahandler_get_offset_2(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8C: u32 = 0x8c;
    const SLOT: u32 = 0x18;
    e.vcall(this.addr() + FIELD_8C, SLOT, &args![]).u32()
}

// Typed from 00470bc0
pub fn tesfile_update_list_remove_head(e: &mut Engine, this: Ptr) {
    const I_MASTER_COUNT: u32 = 0x3fc;
    loop {
        let list = component_masters_list(e, this);
        if super::components::component_list_item(e, list) == 0 {
            break;
        }
        let list = component_masters_list(e, this);
        let item = super::components::component_list_item(e, list);
        super::components::component_delete(e, item);
        let list = component_masters_list(e, this);
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
    loop {
        let list = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_0b90,
            crate::forms::lifecycle::tesfile_address_of_list_masters_data(e, crate::word_as(this))
        )
        .addr();
        if super::components::component_list_item(e, list) == 0 {
            break;
        }
        let list = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_0b90,
            crate::forms::lifecycle::tesfile_address_of_list_masters_data(e, crate::word_as(this))
        )
        .addr();
        let item = super::components::component_list_item(e, list);
        super::components::component_delete(e, item);
        let list = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_0b90,
            crate::forms::lifecycle::tesfile_address_of_list_masters_data(e, crate::word_as(this))
        )
        .addr();
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
    e.mem.set_u32(this.byte_add(I_MASTER_COUNT).addr(), 0);
}

// Typed from 00473c70
pub fn tesfile_get_p_thread_safe_parent(e: &mut Engine, this: Ptr) -> Ptr {
    const P_THREAD_SAFE_PARENT: u32 = 4;
    let mut current = Ptr::<()>::new(e.mem.u32(this.byte_add(P_THREAD_SAFE_PARENT).addr()));
    while !current.is_null() {
        let next = Ptr::<()>::new(e.mem.u32(current.byte_add(P_THREAD_SAFE_PARENT).addr()));
        if next.is_null() {
            break;
        }
        current = next;
    }
    current
}

// Typed from 00473cb0
pub fn tesfile_set_p_thread_safe_parent(e: &mut Engine, this: Ptr, other: Ptr) {
    const P_THREAD_SAFE_PARENT: u32 = 4;
    let mut root = other;
    loop {
        let next = Ptr::<()>::new(e.mem.u32(root.byte_add(P_THREAD_SAFE_PARENT).addr()));
        if next.is_null() {
            break;
        }
        root = next;
    }
    e.mem
        .set_u32(this.byte_add(P_THREAD_SAFE_PARENT).addr(), root.addr());
}

// Typed from 00475920
pub fn bgs_destructible_object_form_get_model_swap_index(
    e: &mut Engine,
    form: Ptr,
    model: u32,
) -> u32 {
    const C_NUM_STAGES: u32 = 4;
    const P_REPLACEMENT_MODEL: u32 = 0x14;
    let component = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0047_5400, crate::forms::impact_records::bgs_destructible_object_form_get_destruction_form(e, crate::word_as(form)); inline))
        .ptr::<()>();
    if component.is_null() {
        return u32::MAX;
    }
    let data = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, component)
    ));
    if data.is_null() {
        return u32::MAX;
    }
    let count = u32::from(e.mem.u8(data.byte_add(C_NUM_STAGES).addr()));
    for index in 0..count {
        let stage = super::components::component_stage_at(e, data, index);
        if ((Ptr::<()>::new(e.mem.u32(stage.byte_add(P_REPLACEMENT_MODEL).addr()))).addr()) == model
        {
            return index;
        }
    }
    u32::MAX
}

// Typed from 00476b90
pub fn bgsdestructibleobjectform_query_two_pow_32(
    e: &mut Engine,
    this: Ptr,
    min: f32,
    max: f32,
) -> f32 {
    const TWO_POW_32: u32 = 0x0101_a6b8;
    let word = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0047_6be0,
        crate::dispatch::forward::bgsdestructibleobjectform_forward_2(e, crate::word_as(this))
    );
    let divisor = e.mem.f64(TWO_POW_32);
    let span = (x87_step(f64::from(max)) - f64::from(min)).value();
    (((x87_step(span) * f64::from(word)) / divisor) + f64::from(min)).single()
}

// Typed from 00476f50
pub fn bgs_destructible_object_form_update_current_damage_stage(
    e: &mut Engine,
    this: Ptr,
    reference: Ptr,
    force: bool,
) -> bool {
    const SLOT: u32 = 0x1d0;
    const NO_HEALTH: u32 = 0x0101_a6b0;
    const P_DATA: u32 = 4;
    const C_NUM_STAGES: u32 = 4;
    const FIELD_1: u32 = 1;
    if e.vcall(reference.addr(), SLOT, &args![]).u32() == 0 {
        return false;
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
    let mut damage_stage = 0u32;
    let no_health = e.mem.f64(NO_HEALTH);
    if f64::from(health) == no_health {
        if !force {
            return false;
        }
    } else {
        let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_DATA).addr()));
        let max = e.mem.u32(data.addr());
        let percentage = super::record_streams::component_health_percentage(e, health, max);
        let mut index = 0u32;
        while index < u32::from(e.mem.u8(data.byte_add(C_NUM_STAGES).addr())) {
            let stage = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_6a40,
                crate::forms::components::bgsdestructibleobjectform_get_p_data(
                    e,
                    crate::word_as(this),
                    crate::word_as(index)
                )
            ))
            .ptr::<()>();
            if e.mem.u8(stage.byte_add(1).addr()) < percentage {
                break;
            }
            let model_stage = e.mem.u8(stage.addr());
            if model_stage != 0 {
                damage_stage = u32::from(model_stage);
            }
            index += FIELD_1;
        }
    }
    if (damage_stage == 0) && (!force) {
        return false;
    }
    let node = e.vcall(reference.addr(), SLOT, &args![]).ptr::<()>();
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_6ec0, crate::forms::impact_records::bgs_destructible_object_form_update_damage_stage_nodes(e, crate::word_as(node), crate::word_as(damage_stage.to_le_bytes()[0])); inline);
    true
}

// Typed from 00477900
pub fn bgs_explosion_get_radius_bs_units(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_7C: u32 = 0x7c;
    const RECORD: u32 = 0x011d_1218;
    let radius = e.mem.f32(this.addr() + FIELD_7C);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_7950,
        crate::forms::bgs_explosion::get_data(e, crate::word_as(this), 1u32)
    ))
    .u8()
        != 0
    {
        radius
    } else {
        let setting = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(RECORD))
        );
        let factor = e.mem.f32(setting);
        crate::native::to_float(f64::from(radius) * f64::from(factor))
    }
}

// Typed from 0047a200
pub fn bgs_message_icon_initialize_data_component(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0;
    e.vcall(this.addr() + FIELD_4, SLOT, &args![]).u32()
}

// Typed from 0047a220
pub fn bgs_message_icon_clear_data_component(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 4;
    e.vcall(this.addr() + FIELD_4, SLOT, &args![]).u32()
}

// Typed from 0047a3a0
pub fn bgs_open_close_form_get_as_open_close_form(e: &mut Engine, form: u32) -> u32 {
    const STEP: u32 = 0x15;
    const CASE: u32 = 2;
    const CASE_2: u32 = 7;
    const FIELD_70: u32 = 0x70;
    const CASE_3: u32 = 6;
    const FIELD_84: u32 = 0x84;
    if (form == 0) || (!e.inline_helper().call(0x0047_a490, &args![form]).bool()) {
        return 0;
    }
    match engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32().wrapping_sub(STEP) {
        0 | CASE | CASE_2 => form + FIELD_70,
        CASE_3 => form + FIELD_84,
        _ => 0,
    }
}

// Typed from 0047b200
pub fn bgsopencloseform_get_tls_index_word_offset(e: &mut Engine) -> u32 {
    const TLS_INDEX_WORD_OFFSET: u32 = 0x264;
    let block = e.tls();
    e.mem.u32(block + TLS_INDEX_WORD_OFFSET)
}

// Typed from 0047bac0
pub fn query_form_type(e: &mut Engine, form: u32) -> u32 {
    const CASE: u32 = 0x18;
    const STEP: u32 = 0x15c;
    const CASE_2: u32 = 0x28;
    const STEP_2: u32 = 0xbc;
    if form == 0 {
        return 0;
    }
    match engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() {
        CASE => form.wrapping_add(STEP),
        CASE_2 => form.wrapping_add(STEP_2),
        _ => 0,
    }
}

// Typed from 004804d0
pub fn tes_biped_model_form_initialize_data_component(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_8C: u32 = 0x8c;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_98: u32 = 0x98;
    const FIELD_C4: u32 = 0xc4;
    const SLOT: u32 = 0;
    e.mem.set_u32(this.addr() + FIELD_4, 0);
    e.mem.set_u8(this.addr() + FIELD_8, 0);
    for offset in [
        FIELD_C, FIELD_4C, FIELD_8C, FIELD_2C, FIELD_6C, FIELD_98, FIELD_C4,
    ] {
        e.vcall(this.addr() + offset, SLOT, &args![]);
    }
}

// Typed from 00480570
pub fn tes_biped_model_form_clear_data_component(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_8C: u32 = 0x8c;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_98: u32 = 0x98;
    const FIELD_C4: u32 = 0xc4;
    const SLOT: u32 = 4;
    for offset in [
        FIELD_C, FIELD_4C, FIELD_8C, FIELD_2C, FIELD_6C, FIELD_98, FIELD_C4,
    ] {
        e.vcall(this.addr() + offset, SLOT, &args![]);
    }
}

// Typed from 004807a0
pub fn tes_biped_model_form_copy_component(e: &mut Engine, this: Ptr, source: u32) {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_BIPED_MODEL_FORM: u32 = 0x0118_3978;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_8C: u32 = 0x8c;
    const FIELD_A4: u32 = 0xa4;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_98: u32 = 0x98;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_C4: u32 = 0xc4;
    const SLOT: u32 = 8;
    let other = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(source),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_BIPED_MODEL_FORM),
            0u32
        )
    );
    if other == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(this.addr() + FIELD_4),
            crate::word_as(other + FIELD_4),
            crate::word_as(ARGUMENT)
        )
    );
    for offset in [
        FIELD_C, FIELD_4C, FIELD_8C, FIELD_A4, FIELD_2C, FIELD_6C, FIELD_98, FIELD_B4, FIELD_C4,
    ] {
        e.vcall(this.addr() + offset, SLOT, &args![other + offset]);
    }
}

// Typed from 004808f0
pub fn tes_biped_model_form_compare_component(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_BIPED_MODEL_FORM: u32 = 0x0118_3978;
    const FIELD_4: u32 = 4;
    const ARGUMENT: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_8C: u32 = 0x8c;
    const FIELD_A4: u32 = 0xa4;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_98: u32 = 0x98;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_C4: u32 = 0xc4;
    const SLOT: u32 = 0xc;
    let form = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_BIPED_MODEL_FORM),
            0u32
        )
    );
    if form == 0 {
        return true;
    }
    if (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(this.addr() + FIELD_4),
            crate::word_as(form + FIELD_4),
            crate::word_as(ARGUMENT)
        )
    ))
    .u32())
        != 0
    {
        return true;
    }
    for offset in [
        FIELD_C, FIELD_4C, FIELD_8C, FIELD_A4, FIELD_2C, FIELD_6C, FIELD_98, FIELD_B4, FIELD_C4,
    ] {
        if e.vcall(this.addr() + offset, SLOT, &args![form + offset])
            .bool()
        {
            return true;
        }
    }
    false
}

// Typed from 00480ce0
pub fn tes_biped_model_form_constraint_template_name(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_C4: u32 = 0xc4;
    const SLOT: u32 = 0x14;
    e.vcall(this.addr() + FIELD_C4, SLOT, &args![]).u32()
}

// Typed from 0048b720
pub fn tes_produce_form_init_item(e: &mut Engine, this: Ptr, owner: u32) {
    const P_FORM_INGREDIENT: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_INGREDIENT_ITEM: u32 = 0x0118_39dc;
    const SLOT: u32 = 0x130;
    const MISSING_WITH_NAME: u32 = 0x0101_d340;
    const MISSING_WITH_ID: u32 = 0x0101_d2f8;
    const MISSING_UNKNOWN_OWNER: u32 = 0x0101_d2b4;
    if e.mem.u32(this.byte_add(P_FORM_INGREDIENT).addr()) == 0 {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, id| {
        let ingredient = e.mem.u32(this.byte_add(P_FORM_INGREDIENT).addr());
        e.mem.set_u32(id.addr(), ingredient);
        let file = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(e, crate::word_as(owner), crate::word_as(u32::MAX))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(id), crate::word_as(file))
        );
        let resolved = e.mem.u32(id.addr());
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(resolved))
        );
        let item = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(TYPE_TES_FORM),
                crate::word_as(TYPE_INGREDIENT_ITEM),
                0u32
            )
        );
        e.mem.set_u32(this.byte_add(P_FORM_INGREDIENT).addr(), item);
        if e.mem.u32(this.byte_add(P_FORM_INGREDIENT).addr()) != 0 {
            return;
        }
        let missing = e.mem.u32(id.addr());
        if owner != 0 {
            if e.call(0x0047_4cb0, &args![owner]).u32() != 0 {
                let name = e.vcall(owner, SLOT, &args![]).u32();
                e.call(0x005b_5e40, &args![MISSING_WITH_NAME, missing, name]);
            } else {
                let owner_id = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0084_e3a0,
                    engine_core::typed::leaf::word_at_c(e, owner)
                );
                e.call(0x005b_5e40, &args![MISSING_WITH_ID, missing, owner_id]);
            }
        } else {
            e.call(0x005b_5e40, &args![MISSING_UNKNOWN_OWNER, missing]);
        }
    });
}

// Typed from 0048bb10
pub fn tes_reaction_form_free_reaction_list(e: &mut Engine, this: Ptr) {
    loop {
        let list = component_reaction_list(e, this);
        if component_node_item(e, list) == 0 {
            break;
        }
        let list = component_reaction_list(e, this);
        let item = component_node_item(e, list);
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(item))
        );
        let list = component_reaction_list(e, this);
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
}

// Typed from 0048cd90
pub fn tes_scriptable_form_init_item(e: &mut Engine, this: Ptr, owner: Ptr) {
    const B_IS_INITIALIZED: u32 = 8;
    const P_FORM_SCRIPT: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_SCRIPT: u32 = 0x0118_46bc;
    const MISSING_SCRIPT_NO_OWNER: u32 = 0x0101_d528;
    const SLOT: u32 = 0x130;
    const MISSING_SCRIPT_OWNER_NAME: u32 = 0x0101_d5ac;
    const MISSING_SCRIPT_OWNER_ID: u32 = 0x0101_d568;
    if e.mem.u8(this.byte_add(B_IS_INITIALIZED).addr()) != 0 {
        return;
    }
    if e.mem.u32(this.byte_add(P_FORM_SCRIPT).addr()) != 0 {
        e.with_stack(FRAME_BYTES, |e, form_id| {
            let id = e.mem.u32(this.byte_add(P_FORM_SCRIPT).addr());
            e.mem.set_u32(form_id.addr(), id);
            let file = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(e, crate::word_as(owner), crate::word_as(-1))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(form_id),
                    crate::word_as(file)
                )
            );
            let id = e.mem.u32(form_id.addr());
            let form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            );
            let script = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    0u32,
                    crate::word_as(TYPE_TES_FORM),
                    crate::word_as(TYPE_SCRIPT),
                    0u32
                )
            );
            e.mem.set_u32(this.byte_add(P_FORM_SCRIPT).addr(), script);
            if e.mem.u32(this.byte_add(P_FORM_SCRIPT).addr()) != 0 {
                return;
            }
            if owner.addr() == 0 {
                e.call(0x005b_5e40, &args![MISSING_SCRIPT_NO_OWNER, id]);
            } else {
                if e.call(0x0047_4cb0, &args![owner]).u32() != 0 {
                    let name = e.vcall(owner.addr(), SLOT, &args![]).u32();
                    e.call(0x005b_5e40, &args![MISSING_SCRIPT_OWNER_NAME, id, name]);
                } else {
                    let owner_id = engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0084_e3a0,
                        engine_core::typed::leaf::word_at_c(e, owner)
                    );
                    e.call(0x005b_5e40, &args![MISSING_SCRIPT_OWNER_ID, id, owner_id]);
                }
            }
        });
    }
    e.mem
        .set_u8(this.byte_add(B_IS_INITIALIZED).addr(), u8::from(true));
}

// Typed from 0048d210
pub fn tes_spell_list_add_spell_ov2(e: &mut Engine, this: Ptr, spell: u32) -> bool {
    const PLAYER: u32 = 0x011d_ea3c;
    const STEP: u32 = 0x7c;
    const FRAME_BYTES: u32 = 4;
    if spell == 0 {
        return false;
    }
    let player = e.mem.u32(PLAYER);
    let base = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(player))
    );
    let players_list = if base != 0 {
        base.wrapping_add(STEP)
    } else {
        0u32
    };
    if this.addr() == players_list {
        return false;
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), spell);
        let list = engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0048_d150,
            crate::animation::transform::rotate_of(e, crate::word_as(this))
        )
        .addr();
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::list_contains(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        ) {
            return false;
        }
        let list = engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0048_d150,
            crate::animation::transform::rotate_of(e, crate::word_as(this))
        )
        .addr();
        crate::forms::unplaced_a_005::prepend(e, list, slot);
        true
    })
}

// Typed from 0048e140
pub fn tes_spell_list_load_game_ov2(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x10;
    const STEP: u32 = 4;
    const STEP_2: u32 = 0xc;
    const LIST: u32 = 4;
    const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
    const LIST_2: u32 = 0xc;
    const TYPE_TES_LEV_SPELL: u32 = 0x0118_7818;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const FIELD_1: u32 = 1;
    let loads = e.with_stack(FRAME_BYTES, |e, local| {
        let flags = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(local)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(e, crate::word_as(flags), crate::word_as(ARGUMENT))
        )
    });
    if !loads {
        return;
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(this.addr().wrapping_add(STEP)))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(this.addr().wrapping_add(STEP_2)))
    );
    for (list, target) in [(LIST, TYPE_SPELL_ITEM), (LIST_2, TYPE_TES_LEV_SPELL)] {
        let count = engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4a60,
            crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
        );
        let mut index = 0u32;
        while index < count {
            e.with_stack(FRAME_BYTES, |e, slot| {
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
                let cast = engine_core::typed_call!(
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
                );
                e.mem.set_u32(slot.addr(), cast);
                if cast != 0 {
                    crate::forms::unplaced_a_005::prepend(e, this.addr().wrapping_add(list), slot);
                }
            });
            index += FIELD_1;
        }
    }
}

// Typed from 0048e5b0
pub fn tes_texture_get_as_normal_file(e: &mut Engine, result: Ptr, path: u32) -> u32 {
    const FRAME_BYTES: u32 = 0x210;
    const FIELD_108: u32 = 0x108;
    const ARGUMENT: u32 = 0x104;
    const ARGUMENT_2: u32 = 0x2e;
    const NORMAL_FORMAT: u32 = 0x0101_d7e0;
    if path == 0 {
        return 0;
    }
    e.with_stack(FRAME_BYTES, |e, buffers| {
        let copy = buffers.addr();
        let normal = buffers.addr() + FIELD_108;
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(copy),
                crate::word_as(ARGUMENT),
                crate::word_as(path)
            )
        );
        let dot = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_ab30,
            crate::dispatch::forward::magicitem_forward_crt_strrchr(
                e,
                crate::word_as(copy),
                crate::word_as(ARGUMENT_2)
            )
        )
        .addr();
        if dot == 0 {
            return 0;
        }
        e.mem.set_u8(dot, 0);
        e.call(0x0040_6d00, &args![normal, ARGUMENT, NORMAL_FORMAT, copy]);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(result),
                crate::word_as(normal),
                crate::word_as(0u32)
            )
        );
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, result)
        )
    })
}

// Typed from 0048e8a0
pub fn tes_value_form_get_form_value(e: &mut Engine, form: Ptr) -> i32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_VALUE_FORM: u32 = 0x0118_6b6c;
    const TYPE_MAGIC_ITEM: u32 = 0x0118_3140;
    const COMPONENT: u32 = 0xc;
    const TYPE_ALCHEMY_ITEM: u32 = 0x0118_30cc;
    const COMPONENT_2: u32 = 0x3c;
    const SLOT: u32 = 8;
    let value_form = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_VALUE_FORM),
            0u32
        )
    );
    if value_form != 0 {
        return i32::from_ne_bytes(
            (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, value_form)
            ))
            .to_ne_bytes(),
        );
    }
    for (target, component) in [
        (TYPE_MAGIC_ITEM, COMPONENT),
        (TYPE_ALCHEMY_ITEM, COMPONENT_2),
    ] {
        let item = engine_core::typed_call!(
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
        );
        if item != 0 {
            let value = e.vcall(item + component, SLOT, &args![0u32]).f64();
            return engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, value)
            ))
            .i32();
        }
    }
    -1
}

// Typed from 0048eb10
pub fn tes_weight_form_copy_component(e: &mut Engine, this: Ptr, other: u32) {
    let source = component_as_weight_form(e, other);
    if source == 0 {
        return;
    }
    let weight = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_9130,
        crate::pathing::search::second_float(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_5d90,
        crate::forms::region::set_second_float(
            e,
            crate::word_as(this),
            crate::word_as(crate::native::to_float(weight).to_bits())
        )
    );
}

// Typed from 0048eb60
pub fn tes_weight_form_compare_component(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let source = component_as_weight_form(e, other);
    if source == 0 {
        return true;
    }
    let mine = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_9130,
        crate::pathing::search::second_float(e, crate::word_as(this))
    );
    let theirs = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_9130,
        crate::pathing::search::second_float(e, crate::word_as(source))
    );
    mine != theirs
}

// Typed from 00493770
pub fn query_first_value(e: &mut Engine, this: Ptr) -> f32 {
    let first = engine_core::typed_call!(crate::sky::FAMILY, 0x0063_9aa0, crate::sky::precipitation::float_at_48(e, crate::word_as(this)); registers this).f64();
    let second = engine_core::typed_call!(crate::interface::FAMILY, 0x0075_9450, crate::interface::fields::computersmenu_read_f32_at_2c(e, crate::word_as(this)); registers this).f64();
    f32::from_bits(
        crate::native::to_float(
            (crate::native::Main24::narrow(first) - crate::native::Main24::narrow(second)).wide(),
        )
        .to_bits(),
    )
}

// Typed from 0049fa20
pub fn initialize_offset(e: &mut Engine, this: Ptr, node: Ptr) {
    link_list_head(e, this, node);
}

pub(crate) fn link_list_head(e: &mut Engine, this: Ptr, node: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let (list, new) = (this.addr(), node.addr());
    e.mem.set_u32(new + FIELD_4, 0);
    let head = e.mem.u32(list);
    e.mem.set_u32(new, head);
    if e.mem.u32(list) == 0 {
        e.mem.set_u32(list + FIELD_4, new);
    } else {
        let head = e.mem.u32(list);
        e.mem.set_u32(head + FIELD_4, new);
    }
    e.mem.set_u32(list, new);
    let count = e.mem.u32(list + FIELD_8).wrapping_add(1);
    e.mem.set_u32(list + FIELD_8, count);
}

// Typed from 004b1460
pub fn globalfunc_query_crt_arc_tangent(e: &mut Engine, value: f32) -> f32 {
    crate::native::to_float(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_9010,
        crate::crt::math_a::atan(e, f64::from(value))
    ))
}

// Typed from 004b1480
pub fn clamp_angle(e: &mut Engine, angle: f32) -> f32 {
    const FULL_TURN: u32 = 0x0101_ff48;
    const FULL_TURN_FLOAT: u32 = 0x0101_ff50;
    let full_turn = e.mem.f64(FULL_TURN);
    let full_turn_float = e.mem.f32(FULL_TURN_FLOAT);
    if angle < 0.0f32 {
        let shifted = (x87_step(f64::from(angle)) + full_turn).single();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_1500,
            crate::forms::operations::globalfunc_query(
                e,
                crate::word_as(shifted),
                crate::word_as(full_turn_float)
            )
        )
    } else {
        if f64::from(angle) >= full_turn {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_1500,
                crate::forms::operations::globalfunc_query(
                    e,
                    crate::word_as(angle),
                    crate::word_as(full_turn_float)
                )
            )
        } else {
            angle
        }
    }
}

// Typed from 004b1520
pub fn globalfunc_query_crt_fmod(e: &mut Engine, a: f32, b: f32) -> f32 {
    crate::native::to_float(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_9130,
        crate::crt::crt_d::fmod(e, f64::from(a), f64::from(b))
    ))
}

// Typed from 004b2780
pub fn globalfunc_test_pick_set_root(
    e: &mut Engine,
    object: Ptr,
    origin: Ptr,
    direction: Ptr,
    distance: f32,
    node: Ptr,
    reset: bool,
) -> bool {
    const PICK_STATE: u32 = 0x011f_426c;
    if (object.is_null() || node.is_null()) || (distance == 0.0f32) {
        return false;
    }
    if reset {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5fc0,
            crate::interface::interface_ranges::fn_00705fc0(e, crate::word_as(object), 0u32)
        );
        engine_core::typed_call!(
            crate::collision::FAMILY,
            0x00e9_8e20,
            crate::collision::pick_results::pick_objects(
                e,
                crate::word_as(object),
                PICK_STATE,
                PICK_STATE,
                false,
            );
            words object, PICK_STATE, PICK_STATE, 0u32
        );
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_2800, crate::forms::impact_records::pick_children(e, crate::word_as(object), crate::word_as(origin), crate::word_as(direction), crate::word_as(distance), crate::word_as(node)); inline)).bool()
}

// Typed from 004b2960
pub fn globalfunc_test_bound_radius(e: &mut Engine, node: Ptr) -> bool {
    const M_K_WORLD_BOUND: u32 = 0x20;
    let bound = e.mem.u32(node.byte_add(M_K_WORLD_BOUND).addr());
    if bound == 0 {
        return false;
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(bound))
    ))
    .f32()
        != 0.0f32
}

// Typed from 004b54c0
pub fn ni_a_sin(e: &mut Engine, x: f32) -> f64 {
    const NEGATIVE_ONE_DOUBLE: u32 = 0x0101_a6b0;
    const ONE: u32 = 0x0101_2070;
    const ASIN_LIMIT: u32 = 0x011c_627c;
    let negative_one = e.mem.f64(NEGATIVE_ONE_DOUBLE);
    let one = e.mem.f64(ONE);
    let limit = e.mem.f32(ASIN_LIMIT);
    if f64::from(x).partial_cmp(&negative_one) != Some(std::cmp::Ordering::Greater) {
        -(f64::from(limit))
    } else {
        if (f64::from(x)) < one {
            f64::from(engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004b_5510,
                crate::scene::unplaced_a_004::asinf_outer(e, crate::word_as(x))
            ))
        } else {
            f64::from(limit)
        }
    }
}

// Typed from 004bcf00
pub fn tes_object_weap_get_form_health(e: &mut Engine, this: Ptr, with_mods: u8) -> i32 {
    const WEAPON_HEALTH_FORM: u32 = 0x94;
    const MOD_EFFECT_HEALTH: u32 = 0xa;
    let health_form = this.addr() + WEAPON_HEALTH_FORM;
    if with_mods != 0 {
        let bonus = engine_core::typed_call!(crate::forms::FAMILY, 0x004b_cf60, crate::forms::inventory_updates::tes_object_weap_get_mod_effect_value(e, crate::word_as(this), crate::word_as(MOD_EFFECT_HEALTH), crate::word_as(0u8)); inline);
        let health = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, health_form)
        );
        let total = (x87_step(f64::from(health)) + f64::from(bonus)).value();
        super::inventory_stacks::float_to_int(e, total)
    } else {
        i32::from_ne_bytes(
            (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, health_form)
            ))
            .to_ne_bytes(),
        )
    }
}

// Typed from 004bcf60
pub fn tes_object_weap_get_mod_effect_value(
    e: &mut Engine,
    this: Ptr,
    effect: u32,
    variant: u8,
) -> f32 {
    const COUNT: u32 = 3;
    const WEAPON_MOD_ACTION: u32 = 0x180;
    const VALUE: u32 = 4;
    const WEAPON_MOD_ACTION_VALUE: u32 = 0x18c;
    const WEAPON_MOD_ACTION_VALUE_TWO: u32 = 0x1ac;
    let base = this.addr();
    for slot in 0..COUNT {
        if (e.mem.u32((base + WEAPON_MOD_ACTION) + VALUE * slot)) == effect {
            return match variant {
                0 => e.mem.f32((base + WEAPON_MOD_ACTION_VALUE) + VALUE * slot),
                1 => e
                    .mem
                    .f32((base + WEAPON_MOD_ACTION_VALUE_TWO) + VALUE * slot),
                _ => 0.0f32,
            };
        }
    }
    0.0f32
}

// Typed from 004bd400
pub fn item_change_get_item_value(e: &mut Engine, this: Ptr) -> f32 {
    const P_CONTAINER_OBJ: u32 = 8;
    const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
    const TYPE_TES_OBJECT_WEAP: u32 = 0x0118_3998;
    const BIT: u32 = 2;
    const BIT_2: u32 = 4;
    const MOD_OBJECT_VALUE: u32 = 0x7c;
    const PRICE_STEP: u32 = 0x0101_e2bc;
    let health = e
        .inline_helper()
        .call(0x004b_cdb0, &args![this, true])
        .f32();
    let form = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_OBJ).addr()))).addr();
    let value = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e8a0,
        crate::forms::inventory_updates::tes_value_form_get_form_value(e, crate::word_as(form))
    );
    let mut price = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_7c00,
        crate::forms::scales::scaled_magnitude(
            e,
            crate::native::to_float(f64::from(value)),
            health
        )
    );
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    );
    let weapon = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_BOUND_OBJECT),
            crate::word_as(TYPE_TES_OBJECT_WEAP),
            0u32
        )
    );
    if weapon != 0 {
        let slots = u32::from(e.inline_helper().call(0x004b_d820, &args![this]).u8());
        if slots != 0 {
            for bit in [1, BIT, BIT_2] {
                if (slots & bit) != 0 {
                    let mod_object = e
                        .inline_helper()
                        .call(0x004b_d570, &args![Ptr::<()>::new(weapon), bit])
                        .u32();
                    let word = i32::from_ne_bytes(
                        (engine_core::typed_call!(
                            engine_core::typed::leaf::FAMILY,
                            0x0072_6070,
                            engine_core::typed::leaf::word_at_4(e, mod_object + MOD_OBJECT_VALUE)
                        ))
                        .to_ne_bytes(),
                    );
                    price = crate::native::to_float(f64::from(word) + f64::from(price));
                }
            }
        }
    }
    let step = e.mem.f32(PRICE_STEP);
    e.inline_helper()
        .call(0x004b_d510, &args![price, step])
        .f32()
}

// Typed from 004bdf00
pub fn item_change_get_modified_attack_damage(
    e: &mut Engine,
    this: Ptr,
    attacker: Ptr,
    scale: f32,
    flag: u8,
) -> f32 {
    const P_CONTAINER_OBJ: u32 = 8;
    const LIMIT: u32 = 0x28;
    let form = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_OBJ).addr()))).addr();
    let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32();
    if form_type == LIMIT {
        let health = e
            .inline_helper()
            .call(0x004b_cdb0, &args![this, false])
            .f32();
        let base = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_73d0,
            crate::forms::methods::tes_health_form_get_form_health(e, crate::word_as(form))
        );
        let ratio = crate::native::to_float(f64::from(health) / f64::from(base));
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_4ce0,
            crate::forms::impact_records::combat_formulas_calc_weapon_damage(
                e,
                crate::word_as(attacker),
                crate::word_as(form),
                crate::word_as(ratio),
                crate::word_as(scale),
                crate::word_as(0u32),
                crate::word_as(u32::from(flag)),
                crate::word_as(this),
                crate::word_as(1u32)
            )
        ; words attacker, form, ratio, scale, 0u32, u32::from(flag), this, 1u32))
        .f32()
    } else {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
        );
        0.0f32
    }
}

// Typed from 004be080
pub fn inventorychanges_get_armor_rating(e: &mut Engine, this: Ptr) -> f32 {
    const ARMOR_RATING: u32 = 0x178;
    const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
    let rating = e.mem.u16(this.addr() + ARMOR_RATING);
    let hundred = e.mem.f64(HUNDRED_DOUBLE);
    (x87_step(f64::from(rating)) / hundred).single()
}

// Typed from 004be1a0
pub fn inventorychanges_query(e: &mut Engine, this: Ptr) -> u32 {
    const P_CONTAINER_OBJ: u32 = 8;
    const CASE: u32 = 0x18;
    const CASE_2: u32 = 0x1a;
    const VALUE: u32 = 4;
    const CASE_3: u32 = 0x28;
    const VALUE_2: u32 = 3;
    const VALUE_3: u32 = 5;
    let form = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_OBJ).addr()))).addr();
    match super::record_streams::component_form_type_of(e, form) {
        CASE | CASE_2 => VALUE,
        CASE_3 => VALUE_2,
        _ => VALUE_3,
    }
}

// Typed from 004be380
pub fn tes_object_weap_get_form_weight(e: &mut Engine, this: Ptr, with_mods: u8) -> f32 {
    const WEAPON_WEIGHT_FORM: u32 = 0x8c;
    const ARGUMENT_2: u32 = 4;
    let weight = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_9130,
        crate::pathing::search::second_float(e, crate::word_as(this.addr() + WEAPON_WEIGHT_FORM))
    ))
    .f32();
    if with_mods == 0 {
        return weight;
    }
    let bonus = engine_core::typed_call!(crate::forms::FAMILY, 0x004b_cf60, crate::forms::inventory_updates::tes_object_weap_get_mod_effect_value(e, crate::word_as(this), crate::word_as(ARGUMENT_2), crate::word_as(0u8)); inline);
    crate::native::to_float(f64::from(weight) - f64::from(bonus))
}

// Typed from 004c0c90
pub fn inventorychanges_set_animation_minimum_double(e: &mut Engine, this: Ptr, value: f32) {
    const ANIMATION_MINIMUM_DOUBLE: u32 = 0x0101_ffa0;
    const PRICE_STEP: u32 = 0x0101_e2bc;
    const FIELD_110: u32 = 0x110;
    let minimum = e.mem.f64(ANIMATION_MINIMUM_DOUBLE);
    let stored = if (f64::from(value)) < minimum {
        e.mem.f32(PRICE_STEP)
    } else {
        engine_core::x87::x87_quiet(value)
    };
    e.mem.set_f32(this.addr() + FIELD_110, stored);
}

// Typed from 004d7d70
pub fn update_list_next(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const FIELD_C8: u32 = 0xc8;
    const FRAME_BYTES: u32 = 4;
    let list = this.addr() + FIELD_C8;
    if index
        >= (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, list)
        ))
    {
        return 0;
    }
    e.with_stack(FRAME_BYTES, |e, position| {
        let mut count = 0u32;
        let first = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, list)
        );
        e.mem.set_u32(position.addr(), first);
        while e.mem.u32(position.addr()) != 0 {
            let node = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(list), crate::word_as(position))
            );
            let value = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, node)
            );
            let current = count;
            count = count.wrapping_add(1);
            if current == index {
                return value;
            }
        }
        0
    })
}

// Typed from 004d8560
pub fn query_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    let inner = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if inner == 0 {
        0
    } else {
        e.vcall(inner + FIELD_10, SLOT, &args![]).u32()
    }
}

// Typed from 004faa20
pub fn clear_offset(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    let base = this.addr();
    let zero = crate::native::to_float(0.0f64).to_bits();
    for offset in [FIELD_0, FIELD_4, FIELD_8, FIELD_24, FIELD_28, FIELD_2C] {
        e.mem.set_u32(base + offset, zero);
    }
    for offset in [FIELD_C, FIELD_10, FIELD_14] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base + FIELD_18, zero);
    e.mem.set_u32(base + FIELD_1C, 0);
    e.mem.set_u32(base + FIELD_20, 0);
    e.mem.set_u32(base + FIELD_30, 1);
}

// Typed from 004fb990
pub fn invoke_handle_object(e: &mut Engine, this: Ptr, other: Ptr) {
    const EMBEDDED_OWNER: u32 = 0x011c_a284;
    const FIELD_3C: u32 = 0x3c;
    const SLOT: u32 = 0x14;
    const ANSWER_TARGET: u32 = 0x011c_3b3c;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_b970,
        crate::forms::fields::read_u8_at_d9(e, crate::word_as(other))
    ) == 0
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_fbf0,
            crate::forms::object::release_form_model(
                e,
                crate::word_as(this),
                crate::word_as(other)
            )
        );
        return;
    }
    let owner = e.mem.u32(EMBEDDED_OWNER);
    let answer = e.vcall(owner + FIELD_3C, SLOT, &args![]).u32();
    let target = e.mem.u32(ANSWER_TARGET);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_a5e0,
        crate::cell_refs::tes_p2::fn_0045a5e0(e, crate::word_as(target), crate::word_as(answer))
    );
}

// Typed from 004fc9e0
pub fn tes_idle_manager_test_slot(
    e: &mut Engine,
    this: Ptr,
    reference: u32,
    actor: u32,
    flag: u8,
    fourth: u32,
    fifth: u32,
) -> bool {
    const SLOT: u32 = 0x140;
    const SLOT_2: u32 = 0x100;
    const SLOT_3: u32 = 0x1f4;
    const FIELD_8: u32 = 8;
    const SLOT_4: u32 = 0x380;
    const SLOT_5: u32 = 0x218;
    const SLOT_6: u32 = 0x44;
    const ARGUMENT: u32 = 3;
    const GLOBAL: u32 = 0x011d_ea3c;
    const GLOBAL_2: u32 = 0x011e_0788;
    const SLOT_7: u32 = 0x124;
    let target = e.vcall(this.addr(), SLOT, &args![]).u32();
    if target == 0 {
        return false;
    }
    if (actor != 0) && e.vcall(actor, SLOT_2, &args![]).bool() {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_0900,
            crate::forms::fields::tes_idle_manager_set_used_item(e, crate::word_as(this))
        );
        engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0940, crate::forms::fields::tes_idle_manager_set_used_item_activate(e, 1u8); words 1u32);
        let eye = engine_core::typed_call!(crate::ai::FAMILY, 0x008b_e940, crate::ai::actor_p6b::eye_level(e, crate::word_as(actor)); registers actor).f64();
        let position = e.vcall(actor, SLOT_3, &args![]).u32();
        let raised = (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(e.mem.u32(position + FIELD_8)),
        ))) + crate::native::Main24::narrow(eye))
        .wide();
        let lowered = e.vcall(actor, SLOT_4, &args![]).f64();
        let height = crate::native::to_float(
            (crate::native::Main24::narrow(raised) - crate::native::Main24::narrow(lowered)).wide(),
        )
        .to_bits();
        let position = e.vcall(reference, SLOT_3, &args![]).u32();
        let other_height = engine_core::x87::x87_quiet_bits(e.mem.u32(position + FIELD_8));
        let below = u32::from(
            e.vcall(reference, SLOT_5, &args![]).bool()
                || (f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(height)))
                    < f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
                        other_height,
                    )))),
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_0920,
            crate::forms::fields::tes_idle_manager_set_used_item_level(e, crate::word_as(below))
        );
        let acquire = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, actor)
        );
        let passed = e
            .vcall(
                acquire,
                SLOT_6,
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
        if passed == 0 {
            return false;
        }
        let player = e.mem.u32(GLOBAL);
        if (actor == player) && (passed != 0) {
            e.mem.set_u32(GLOBAL_2, target);
            let player = e.mem.u32(GLOBAL);
            engine_core::typed_call!(crate::forms::FAMILY, 0x004f_cbd0, crate::forms::fields::write_u8_at_79a(e, crate::word_as(Ptr::<()>::new(player)), crate::word_as(1u8)); words Ptr::<()>::new(player), 1u8);
            for first_person in [1, 0] {
                let player = e.mem.u32(GLOBAL);
                let animation = engine_core::typed_call!(crate::game_update::FAMILY, 0x0095_0a60, crate::game_update::player_steps::animation(e, crate::word_as(player), crate::word_as(first_person)); words player, first_person);
                engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x0049_6080,
                    crate::animation::anim_object::clear_group(
                        e,
                        crate::word_as(animation),
                        crate::word_as(1u32),
                        crate::word_as(0u32)
                    )
                );
            }
        }
    }
    e.vcall(
        target,
        SLOT_7,
        &args![reference, actor, u32::from(flag), fourth, fifth],
    )
    .bool()
}

// Typed from 004fd050
pub fn bgsprojectile_update_data_pointer(e: &mut Engine, this: Ptr) {
    const MUZZLE_FLASH_MODEL: u32 = 0xb4;
    const SLOT: u32 = 0;
    const E_SOUND_LEVEL: u32 = 0xcc;
    let data = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a950,
        crate::cell_refs::fields::sky_member_address_at_60(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_cc20,
        crate::forms::record_streams::initialize(e, crate::word_as(data))
    );
    e.vcall(this.addr() + MUZZLE_FLASH_MODEL, SLOT, &args![]);
    e.mem.set_u32(this.byte_add(E_SOUND_LEVEL).addr(), 1);
}

// Typed from 004fd090
pub fn bgsprojectile_set_muzzle_flash_model(e: &mut Engine, this: Ptr) {
    const MUZZLE_FLASH_MODEL: u32 = 0xb4;
    const SLOT: u32 = 4;
    e.vcall(this.addr() + MUZZLE_FLASH_MODEL, SLOT, &args![]);
}

// Typed from 004fdcf0
pub fn bgsprojectile_update_form_copy_all_components(e: &mut Engine, this: Ptr, other: u32) {
    const MUZZLE_FLASH_MODEL: u32 = 0xb4;
    const SLOT: u32 = 8;
    const SOUND_LEVEL: u32 = 0xcc;
    const DATA_SIZE: u32 = 0x54;
    let source = component_cast_to_projectile(e, other);
    if source.is_null() {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
    e.vcall(
        this.addr() + MUZZLE_FLASH_MODEL,
        SLOT,
        &args![source.addr() + MUZZLE_FLASH_MODEL],
    );
    let level = e.mem.u32(source.addr() + SOUND_LEVEL);
    e.mem.set_u32(this.addr() + SOUND_LEVEL, level);
    let source_data = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a950,
        crate::cell_refs::fields::sky_member_address_at_60(e, crate::word_as(source))
    );
    let data = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a950,
        crate::cell_refs::fields::sky_member_address_at_60(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(data),
            crate::word_as(source_data),
            crate::word_as(DATA_SIZE)
        )
    );
}

// Typed from 004fdd80
pub fn bgsprojectile_test_form_compare_all_components(
    e: &mut Engine,
    this: Ptr,
    other: u32,
) -> bool {
    const DATA: u32 = 0x60;
    const DATA_SIZE: u32 = 0x54;
    const MUZZLE_FLASH_MODEL: u32 = 0xb4;
    const SLOT: u32 = 0xc;
    const SOUND_LEVEL: u32 = 0xcc;
    let target = component_cast_to_projectile(e, other);
    if target.is_null() {
        return true;
    }
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(target)
        )
    ) != 0)
    {
        return true;
    }
    let target_data = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a950,
        crate::cell_refs::fields::sky_member_address_at_60(e, crate::word_as(target))
    );
    if (engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(this.addr() + DATA),
            crate::word_as(target_data),
            crate::word_as(DATA_SIZE)
        )
    )) != 0
    {
        return true;
    }
    if e.vcall(
        this.addr() + MUZZLE_FLASH_MODEL,
        SLOT,
        &args![target.addr() + MUZZLE_FLASH_MODEL],
    )
    .bool()
    {
        return true;
    }
    let target_level = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009a_d610,
        crate::dispatch::refs::word_cc(e, crate::word_as(target))
    )
    .addr();
    (e.mem.u32(this.addr() + SOUND_LEVEL)) != target_level
}

// Typed from 004fdfb0
pub fn bgs_preloadable_invoke_model_path_length(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) {
    const PRELOADABLE: u32 = 0x54;
    const MODEL_QUEUE_OBJECT: u32 = 0x011c_3b3c;
    const STEP: u32 = 0x18;
    const FIELD_60: u32 = 0x60;
    const ARGUMENT: u32 = 3;
    const FIELD_64: u32 = 0x64;
    const SLOT: u32 = 0x10;
    let projectile = this.addr().wrapping_sub(PRELOADABLE);
    let queue = e.mem.u32(MODEL_QUEUE_OBJECT);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(
            e,
            crate::word_as(this.addr().wrapping_sub(STEP))
        )
    ) != 0
    {
        let model = if projectile == 0 {
            0u32
        } else {
            this.addr().wrapping_sub(STEP)
        };
        let multiplier = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_c6b0,
            crate::cell_refs::tes_p2::fn_0045c6b0(e, crate::word_as(projectile))
        );
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_3d30, crate::cell_refs::reference_queries::model_loader_queue_model(e, crate::word_as(queue), crate::word_as(model), crate::word_as(first), crate::word_as(second), crate::word_as(multiplier), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(0u32)); words queue, model, first, second, multiplier, 1u32, 0u32, 0u32);
    }
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(
            e,
            crate::word_as(this.addr() + FIELD_60)
        )
    )) != 0
    {
        {
            let word_1 = this.addr() + FIELD_60;
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_3d30, crate::cell_refs::reference_queries::model_loader_queue_model(e, crate::word_as(queue), crate::word_as(word_1), crate::word_as(first), crate::word_as(second), crate::word_as(ARGUMENT), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(0u32)); words queue, word_1, first, second, ARGUMENT, 1u32, 0u32, 0u32)
        };
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(projectile))
    ) != 0
    {
        let explosion = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_d3c0,
            crate::forms::fields::read_u32_at_84(e, crate::word_as(projectile))
        );
        let component = explosion + FIELD_64;
        e.vcall(component, SLOT, &args![first, second]);
    }
}

// Typed from 004fe1d0
pub fn query(e: &mut Engine, this: Ptr) -> u32 {
    const LIMIT: i32 = 0x0004_0000;
    const CASE: i32 = 0x0004_0000;
    const VALUE: u32 = 0x3f;
    const CASE_2: i32 = 0x0001_0000;
    const VALUE_2: u32 = 0x3d;
    const CASE_3: i32 = 0x0002_0000;
    const VALUE_3: u32 = 0x3e;
    const CASE_4: i32 = 0x0008_0000;
    const VALUE_4: u32 = 0x40;
    const CASE_5: i32 = 0x0010_0000;
    const VALUE_5: u32 = 0x69;
    let kind = i32::from_ne_bytes(
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_d4f0,
            crate::forms::fields::read_u32_at_60_1(e, crate::word_as(this))
        )
        .to_ne_bytes(),
    );
    if kind <= LIMIT {
        match kind {
            CASE => VALUE,
            CASE_2 => VALUE_2,
            CASE_3 => VALUE_3,
            _ => 0,
        }
    } else {
        match kind {
            CASE_4 => VALUE_4,
            CASE_5 => VALUE_5,
            _ => 0,
        }
    }
}

// Typed from 004fec10
pub fn bgstalkingactivator_invoke_start_form(e: &mut Engine, this: Ptr) {
    const FULL_NAME: u32 = 0x30;
    const MODEL: u32 = 0x3c;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const CHUNK_MODT: u32 = 0x5444_4f4d;
    const CHUNK_MODS: u32 = 0x5344_4f4d;
    const SCRIPTABLE: u32 = 0x5c;
    const DESTRUCTIBLE: u32 = 0x68;
    const FIELD: u32 = 0x74;
    const CHUNK_SNAM: u32 = 0x4d41_4e53;
    const FIELD_2: u32 = 0x94;
    const CHUNK_VNAM: u32 = 0x4d41_4e56;
    const FIELD_3: u32 = 0x7c;
    const CHUNK_INAM: u32 = 0x4d41_4e49;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(base + FULL_NAME))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a520,
        crate::forms::file_records::tes_model_texture_swap_save(
            e,
            crate::word_as(base + MODEL),
            crate::word_as(CHUNK_MODL),
            crate::word_as(CHUNK_MODT),
            crate::word_as(CHUNK_MODS)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cca0,
        crate::forms::record_loaders::save_script(e, crate::word_as(base + SCRIPTABLE))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_7f20,
        crate::forms::impact_records::bgs_destructible_object_form_save(
            e,
            crate::word_as(base + DESTRUCTIBLE)
        )
    );
    for (field, chunk) in [
        (FIELD, CHUNK_SNAM),
        (FIELD_2, CHUNK_VNAM),
        (FIELD_3, CHUNK_INAM),
    ] {
        let form = e.mem.u32(base + field);
        if form != 0 {
            let id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, form)
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5910,
                crate::forms::tesform::add_chunk_word(e, crate::word_as(chunk), crate::word_as(id))
            );
        }
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 00501bb0
pub fn invoke_frame_bytes(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 8;
    const RECORD: u32 = 0x8000_0000;
    const SLOT: u32 = 0;
    const LIMIT: i32 = 0xd;
    const FIELD_7: u32 = 7;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_18c0,
        crate::forms::file_records::bgs_load_game_buffer_invoke_buffer(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    e.with_stack(FRAME_BYTES, |e, frame| {
        let flags = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(frame)
            )
        );
        if !engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(e, crate::word_as(flags), crate::word_as(RECORD))
        ) {
            return;
        }
        let version = e.vcall(buffer, SLOT, &args![]).u8();
        if i32::from(version) < LIMIT {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(frame.addr() + FIELD_7),
                    1u32
                )
            );
        }
    });
}

// Typed from 00504640
pub fn tescasinochips_invoke_memset(e: &mut Engine, this: Ptr) {
    const FIELD_1E8: u32 = 0x1e8;
    const ARGUMENT: u32 = 0x38;
    const COUNT: u32 = 0xa;
    const FIELD_24: u32 = 0x24;
    const STEP: u32 = 0x20;
    const SLOT: u32 = 0;
    const COUNT_2: u32 = 0xb;
    const FIELD_164: u32 = 0x164;
    const STEP_2: u32 = 0xc;
    let base = this.addr();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + FIELD_1E8),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT)
        )
    );
    for index in 0..COUNT {
        e.vcall((base + FIELD_24) + index * STEP, SLOT, &args![]);
    }
    for index in 0..COUNT_2 {
        e.vcall((base + FIELD_164) + index * STEP_2, SLOT, &args![]);
    }
}

// Typed from 00505b80
pub fn query_step(e: &mut Engine, this: Ptr, kind: u32) -> u8 {
    const STEP: u32 = 0x5c;
    const CASE: u32 = 2;
    const CASE_2: u32 = 3;
    const CASE_3: u32 = 4;
    match kind.wrapping_sub(STEP) {
        0 => engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0073_cb80,
            crate::interface::caravan_menu::fn_0073cb80(e, crate::word_as(this))
        ),
        1 => engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_5c00,
            crate::forms::fields::read_u8_at_99(e, crate::word_as(this))
        ),
        CASE => engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_5c20,
            crate::forms::fields::read_u8_at_9a(e, crate::word_as(this))
        ),
        CASE_2 => engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_9560,
            crate::pathing::search_variants::allow_incomplete_path(e, crate::word_as(this))
        ),
        CASE_3 => engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009e_8670,
            crate::ai::fields::detailedactorpathhandler_read_u8_at_9c(e, crate::word_as(this))
        ),
        _ => 0,
    }
}

// Typed from 005092f0
pub fn tes_furniture_copy(e: &mut Engine, this: Ptr, source: Ptr) {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_FURNITURE: u32 = 0x0118_a220;
    const FIELD_90: u32 = 0x90;
    const I_FURN_FLAGS: u32 = 0x90;
    let furniture = super::components::component_cast_between_types(
        e,
        source.addr(),
        TYPE_TES_FORM,
        TYPE_TES_FURNITURE,
    );
    if furniture == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
    let flags = e.mem.u32(furniture + FIELD_90);
    e.mem.set_u32(this.byte_add(I_FURN_FLAGS).addr(), flags);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_9350,
        crate::forms::inventory_updates::tes_furniture_verify_markers(e, crate::word_as(this)); inline);
}

// Typed from 00509350
pub fn tes_furniture_verify_markers(e: &mut Engine, this: Ptr) {
    const I_FURN_FLAGS: u32 = 0x90;
    const SLOT: u32 = 0x178;
    const FIELD_3C: u32 = 0x3c;
    const SLOT_2: u32 = 0x14;
    const NO_MARKERS_FORMAT: u32 = 0x0102_6ecc;
    const SLOT_3: u32 = 0x130;
    const NO_MARKERS_SELECTED_FORMAT: u32 = 0x0102_6e8c;
    const SLOT_4: u32 = 0x150;
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(this))
    ) {
        return;
    }
    if e.mem.u32(this.byte_add(I_FURN_FLAGS).addr()) != 0 {
        return;
    }
    let model_data = e.vcall(this.addr(), SLOT, &args![0u32]).u32();
    let markers = engine_core::typed_call!(crate::scene::FAMILY, 0x00c5_4400, crate::scene::bsfurnituremarker::bs_furniture_marker_find(e,crate::word_as(model_data)); registers model_data).u32();
    if markers == 0 {
        let model = this.addr() + FIELD_3C;
        let path = e.vcall(model, SLOT_2, &args![]).u32();
        e.call(0x005b_5e40, &args![NO_MARKERS_FORMAT, path]);
    } else {
        let name = e.vcall(this.addr(), SLOT_3, &args![]).u32();
        e.call(0x005b_5e40, &args![NO_MARKERS_SELECTED_FORMAT, name]);
    }
    e.vcall(this.addr(), SLOT_4, &args![0u32]);
}

// Typed from 00509ac0
pub fn get_f32(e: &mut Engine, this: Ptr) -> f32 {
    const ARGUMENT: u32 = 0x49;
    component_percent_byte(e, this, ARGUMENT)
}

// Typed from 00509af0
pub fn get_f32_2(e: &mut Engine, this: Ptr) -> f32 {
    const ARGUMENT: u32 = 0x4a;
    component_percent_byte(e, this, ARGUMENT)
}

// Typed from 00509ee0
pub fn construct(e: &mut Engine, this: Ptr) {
    const FIELD_48: u32 = 0x48;
    const VALUE: u8 = 0x1e;
    const FIELD_49: u32 = 0x49;
    const FIELD_4A: u32 = 0x4a;
    const VALUE_2: u8 = 0x5a;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const CONSTANT: u32 = 0x0101_e340;
    const FIELD_58: u32 = 0x58;
    const CONSTANT_2: u32 = 0x0101_df44;
    const FIELD_5C: u32 = 0x5c;
    const CONSTANT_3: u32 = 0x0101_6248;
    const FIELD_60: u32 = 0x60;
    const CONSTANT_4: u32 = 0x0101_7b78;
    const FIELD_64: u32 = 0x64;
    let base = this.addr();
    e.mem.set_u8(base + FIELD_48, VALUE);
    e.mem.set_u8(base + FIELD_49, 0);
    e.mem.set_u8(base + FIELD_4A, VALUE_2);
    e.mem.set_u16(base + FIELD_4C, 0);
    e.mem.set_u32(base + FIELD_50, 0);
    for (offset, constant) in [
        (FIELD_54, CONSTANT),
        (FIELD_58, CONSTANT_2),
        (FIELD_5C, CONSTANT_3),
        (FIELD_60, CONSTANT_4),
    ] {
        let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(constant));
        e.mem.set_u32(base + offset, bits);
    }
    e.mem.set_u8(base + FIELD_64, 0);
}

// Typed from 0050d060
pub fn tes_light_copy_from_form(e: &mut Engine, this: Ptr, other: u32) {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_LIGH: u32 = 0x0118_3938;
    const LIMIT: u32 = 0x18;
    const STRIDE: u32 = 4;
    const FIELD_9C: u32 = 0x9c;
    let source = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_LIGH),
            0u32
        )
    );
    if source == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(other))
    );
    let data = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_d100,
        crate::forms::fields::teslight_member_address_at_9c(
            e,
            crate::word_as(Ptr::<()>::new(source))
        )
    );
    for offset in (0..LIMIT).step_by(STRIDE as usize) {
        let word = e.mem.u32(data + offset);
        e.mem.set_u32((this.addr() + FIELD_9C) + offset, word);
    }
    let fade = engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_2c40, crate::pathing::pathfind_accessors::max_distance(e, crate::word_as(source)); registers source).f64();
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_5ee0,
        crate::pathing::requests::opt_set_max(
            e,
            crate::word_as(this),
            crate::word_as(crate::native::to_float(fade).to_bits())
        )
    );
    let sound = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_36b0,
        crate::magic::alchemy_item::cost_override(e, crate::word_as(source))
    ))
    .u32();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_c9e0,
        crate::forms::fields::write_u32_at_b8(e, crate::word_as(this), crate::word_as(sound))
    );
}

// Typed from 0050d120
pub fn tes_light_compare_with_form(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_LIGH: u32 = 0x0118_3938;
    const FIELD_B8: u32 = 0xb8;
    const FIELD_9C: u32 = 0x9c;
    const ARGUMENT: u32 = 0x18;
    let source = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_LIGH),
            0u32
        )
    );
    if source == 0 {
        return true;
    }
    if (engine_core::typed_call!(crate::forms::FAMILY, 0x0048_5270, crate::forms::tesform::compare_all_components(e, crate::word_as(this), crate::word_as(source)); registers this, source)
        .u32()
        .to_le_bytes()[0])
        != 0
    {
        return true;
    }
    let sound = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_36b0,
        crate::magic::alchemy_item::cost_override(e, crate::word_as(source))
    ))
    .u32();
    if (e.mem.u32(this.addr() + FIELD_B8)) != sound {
        return true;
    }
    let data = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_d100,
        crate::forms::fields::teslight_member_address_at_9c(
            e,
            crate::word_as(Ptr::<()>::new(source))
        )
    );
    if (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(this.addr() + FIELD_9C),
            crate::word_as(data),
            crate::word_as(ARGUMENT)
        )
    ))
    .u32())
        != 0
    {
        return true;
    }
    let mine = engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_2c40, crate::pathing::pathfind_accessors::max_distance(e, crate::word_as(this)); registers this).f64();
    let theirs = engine_core::typed_call!(crate::pathing::FAMILY, 0x006d_2c40, crate::pathing::pathfind_accessors::max_distance(e, crate::word_as(source)); registers source).f64();
    mine != theirs
}

// Typed from 0050d600
pub fn teslight_invoke_model_has_name(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const FIELD_3C: u32 = 0x3c;
    const SLOT: u32 = 0x14;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    let base = this.addr();
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(base + FIELD_3C))
    ) != 0
    {
        let name = e.vcall(base + FIELD_3C, SLOT, &args![]).u32();
        let loader = e.mem.u32(MODEL_LOADER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_a5e0,
            crate::cell_refs::tes_p2::fn_0045a5e0(e, crate::word_as(loader), crate::word_as(name))
        );
    }
}

// Typed from 005129f0
pub fn create_form_of_type_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_48: u32 = 0x48;
    const FIELD_58: u32 = 0x58;
    const FIELD_60: u32 = 0x60;
    const FIELD_68: u32 = 0x68;
    const FIELD_70: u32 = 0x70;
    const FIELD_14C: u32 = 0x14c;
    const FIELD_154: u32 = 0x154;
    const FIELD_15C: u32 = 0x15c;
    const FIELD_164: u32 = 0x164;
    const FIELD_16C: u32 = 0x16c;
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0102_a62c;
    const VTABLE_2: u32 = 0x0102_a614;
    const VTABLE_3: u32 = 0x0102_a600;
    const VTABLE_4: u32 = 0x0102_a5e8;
    const VTABLE_5: u32 = 0x0102_a5c8;
    const VTABLE_6: u32 = 0x0102_a5b4;
    const VTABLE_7: u32 = 0x0102_a59c;
    const VTABLE_8: u32 = 0x0102_a588;
    const VTABLE_9: u32 = 0x0102_a574;
    const VTABLE_10: u32 = 0x0102_a560;
    const VTABLE_11: u32 = 0x0102_a54c;
    const VTABLE_12: u32 = 0x0102_a538;
    const VTABLE_13: u32 = 0x0102_a524;
    const ARGUMENT: u32 = 0x18;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + FIELD_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cc50,
        crate::forms::component_parts::scriptable_form_construct(
            e,
            crate::word_as(base + FIELD_3C)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_30a0,
        crate::forms::component_members::construct_enchantable(e, crate::word_as(base + FIELD_48))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e7a0,
        crate::forms::component_parts::value_form_construct(e, crate::word_as(base + FIELD_58))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_eac0,
        crate::forms::component_parts::weight_form_construct(e, crate::word_as(base + FIELD_60))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_71d0,
        crate::forms::form_components::construct_health_form(e, crate::word_as(base + FIELD_68))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_02f0,
        crate::forms::attributes::construct_biped_model_form(e, crate::word_as(base + FIELD_70))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5350,
        crate::forms::lifecycle::bgs_destructible_object_form_construct(
            e,
            crate::word_as(base + FIELD_14C)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_9320,
        crate::forms::lifecycle::bgs_equip_type_construct(e, crate::word_as(base + FIELD_154))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b850,
        crate::forms::lifecycle::bgs_repair_item_list_construct(
            e,
            crate::word_as(base + FIELD_15C)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_4d10,
        crate::forms::lifecycle::base_form_component_construct(e, crate::word_as(base + FIELD_164))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b4f0,
        crate::forms::lifecycle::bgs_pickup_putdown_sounds_construct(
            e,
            crate::word_as(base + FIELD_16C)
        )
    );
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_30, VTABLE_2),
        (FIELD_3C, VTABLE_3),
        (FIELD_48, VTABLE_4),
        (FIELD_58, VTABLE_5),
        (FIELD_60, VTABLE_6),
        (FIELD_68, VTABLE_7),
        (FIELD_70, VTABLE_8),
        (FIELD_14C, VTABLE_9),
        (FIELD_154, VTABLE_10),
        (FIELD_15C, VTABLE_11),
        (FIELD_164, VTABLE_12),
        (FIELD_16C, VTABLE_13),
    ] {
        e.mem.set_u32(base + offset, vtable);
    }
    e.call(0x004f_15a0, &args![this, ARGUMENT]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_2e10,
        crate::forms::lifecycle::non_actor_magic_caster_construct(e, crate::word_as(this))
    );
    this
}

// Typed from 00515040
pub fn tes_object_book_read(e: &mut Engine, this: Ptr, reader: u32) -> bool {
    const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
    const TYPE_ACTOR: u32 = 0x0118_46d4;
    const SLOT: u32 = 0x360;
    const CANNOT_READ_SETTING: u32 = 0x011d_4ccc;
    const PLAYER: u32 = 0x011d_ea3c;
    const FIELD_A4: u32 = 0xa4;
    const SLOT_2: u32 = 0x1c;
    const LIMIT: i32 = 0xc8;
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const BOOK_SKILL_POINTS_SETTING: u32 = 0x011c_9284;
    const ARGUMENT: u32 = 0xb;
    const SLOT_3: u32 = 0x3a4;
    const ARGUMENT_2: u32 = 0xf;
    const SKILL_MESSAGE_SETTING: u32 = 0x011d_49c0;
    let actor = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(reader),
            0u32,
            crate::word_as(TYPE_TES_OBJECT_REFR),
            crate::word_as(TYPE_ACTOR),
            0u32
        )
    );
    if (e.vcall(actor, SLOT, &args![]).u32().to_le_bytes()[0]) == 0 {
        return false;
    }
    if ((engine_core::typed_call!(crate::ai_queries::FAMILY, 0x0049_3bb0, crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor)); registers actor).u32().to_le_bytes()[0]) != 0)
        && ((engine_core::typed_call!(crate::interface::FAMILY, 0x0070_2360, crate::interface::interface_cpp::interface_is_in_menu_mode(e); registers ).u32().to_le_bytes()[0]) == 0)
    {
        let text = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3df0, crate::game_update::readers::setting_string(e, crate::word_as(CANNOT_READ_SETTING)));
        component_show_message(e, text, 0);
        return false;
    }
    let skill = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_4fd0,
        crate::forms::methods::tesobjectbook_query_to_actor_value(e, crate::word_as(this))
    );
    if (engine_core::typed_call!(crate::forms::FAMILY, 0x0047_f060, crate::forms::ai_form::is_skill(e, crate::word_as(skill)); registers skill).u32().to_le_bytes()[0]) == 0 {
        return false;
    }
    let player = e.mem.u32(PLAYER);
    let current = e.vcall(player + FIELD_A4, SLOT_2, &args![skill]).i32();
    if current >= LIMIT {
        return false;
    }
    e.with_stack(FRAME_BYTES, |e, locals| {
        let points_at = locals.addr();
        let message = locals.addr() + FIELD_4;
        let setting = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(
                e,
                crate::word_as(BOOK_SKILL_POINTS_SETTING)
            )
        );
        let points = engine_core::x87::x87_quiet_bits(e.mem.u32(setting));
        e.mem.set_u32(points_at, points);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(message))
        );
        let player = e.mem.u32(PLAYER);
        e.call(0x005e_58f0, &args![ARGUMENT, player, points_at]);
        let points = engine_core::x87::x87_quiet_bits(e.mem.u32(points_at));
        let player = e.mem.u32(PLAYER);
        e.vcall(player, SLOT_3, &args![skill, points, 0u32]);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_5c60,
            crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(ARGUMENT_2))
        );
        let value = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            e.mem.u32(points_at),
        )));
        let whole = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, value)
        ))
        .u32();
        let name = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0066_e950,
            crate::forms::actorvalue::actor_value_get_actor_value_name(e, crate::word_as(skill))
        );
        let format = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SKILL_MESSAGE_SETTING))
        );
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![message, format, name, whole]); words message, format, name, whole);
        let text = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, message)
        );
        component_show_message(e, text, 1);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(message))
        );
    });
    true
}

// Typed from 00516240
pub fn tesobjectcont_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0102_aeb4;
    const FIELD_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_ae9c;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_ae88;
    const FIELD_48: u32 = 0x48;
    const VTABLE_4: u32 = 0x0102_ae64;
    const FIELD_68: u32 = 0x68;
    const VTABLE_5: u32 = 0x0102_ae50;
    const FIELD_74: u32 = 0x74;
    const VTABLE_6: u32 = 0x0102_ae3c;
    const FIELD_7C: u32 = 0x7c;
    const VTABLE_7: u32 = 0x0102_ae28;
    const FIELD_84: u32 = 0x84;
    const VTABLE_8: u32 = 0x0102_ae18;
    let base = this.addr();
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_30, VTABLE_2),
        (FIELD_3C, VTABLE_3),
        (FIELD_48, VTABLE_4),
        (FIELD_68, VTABLE_5),
        (FIELD_74, VTABLE_6),
        (FIELD_7C, VTABLE_7),
        (FIELD_84, VTABLE_8),
    ] {
        e.mem.set_u32(base + offset, vtable);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5380,
        crate::forms::lifecycle::bgs_destructible_object_form_destruct(
            e,
            crate::word_as(base + FIELD_7C)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_eaf0,
        crate::forms::component_parts::weight_form_destruct(e, crate::word_as(base + FIELD_74))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a490,
        crate::forms::operations::tes_model_texture_swap_destruct(
            e,
            crate::word_as(base + FIELD_48)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(base + FIELD_3C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_1680,
        crate::forms::operations::tescontainer_destruct(e, crate::word_as(base + FIELD_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_f740,
        crate::forms::object::bound_anim_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 00516cd0
pub fn tes_object_cont_can_activate(
    e: &mut Engine,
    _this: Ptr,
    reference: u32,
    actor: u32,
    use_item: u8,
) -> bool {
    const SLOT: u32 = 0x100;
    const PLAYER: u32 = 0x011d_ea3c;
    const FRAME_BYTES: u32 = 4;
    const FIELD_4: u32 = 4;
    const USED_ITEM_FORM: u32 = 0x011c_a268;
    if (actor == 0) || ((e.vcall(actor, SLOT, &args![]).u32().to_le_bytes()[0]) == 0) {
        return false;
    }
    let lock = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9160,
        crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(reference))
    );
    if (lock == 0)
        || ((u32::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_21a0,
            crate::forms::unplaced_a_004::flag_bit_0_at_8(e, crate::word_as(lock))
        ))
        .to_le_bytes()[0])
            == 0)
    {
        return true;
    }
    if (actor != e.mem.u32(PLAYER))
        && ((engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_85e0,
            crate::cell_refs::scene_effects::tes_object_refr_is_an_owner(
                e,
                crate::word_as(reference),
                crate::word_as(actor),
                crate::word_as(1u32)
            )
        ; words reference, actor, 1u32))
        .u32()
        .to_le_bytes()[0])
            != 0)
    {
        return true;
    }
    e.with_stack(FRAME_BYTES, |e, count| {
        let key = e.mem.u32(lock + FIELD_4);
        if (key != 0)
            && ((e
                .call(0x0089_1db0, &args![actor, key, 0u32, 1u32, 0u32, count])
                .u32()
                .to_le_bytes()[0])
                != 0)
        {
            return true;
        }
        if use_item != 0 {
            let item = e.mem.u32(USED_ITEM_FORM);
            if (e
                .call(0x0089_1db0, &args![actor, item, 0u32, 1u32, 0u32, count])
                .u32()
                .to_le_bytes()[0])
                != 0
            {
                return true;
            }
        }
        false
    })
}

// Typed from 00519570
pub fn tes_object_cell_test_form_type(e: &mut Engine, form: u32) -> bool {
    const CASE: u32 = 0x39;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_CELL: u32 = 0x0118_3fb4;
    const CASE_2: u32 = 0x41;
    if form == 0 {
        return false;
    }
    match engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() {
        CASE => {
            let cell = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_43fb, crate::crt::rtti::rt_dyn_cast(e, crate::word_as(form), 0u32, crate::word_as(TYPE_TES_FORM), crate::word_as(TYPE_TES_OBJECT_CELL), 0u32));
            (cell != 0) && engine_core::typed_call!(crate::game_update::FAMILY, 0x0042_5fd0, crate::game_update::frame::cell_is_interior(e, crate::word_as(cell)))
        }
        CASE_2 => true,
        _ => false,
    }
}

// Typed from 0051c140
pub fn tesobjecttree_update_copy_all_components(e: &mut Engine, this: Ptr, other: u32) {
    const LIST_OFFSET: u32 = 0x5c;
    const FIELD_1: u32 = 1;
    const SLOT: u32 = 0x18c;
    const LIMIT: u32 = 0x20;
    const STRIDE: u32 = 4;
    const CNAM_OFFSET: u32 = 0x6c;
    const BNAM_OFFSET: u32 = 0x8c;
    const BNAM_SECOND_OFFSET: u32 = 0x90;
    let source = super::component_queries::component_as_tree(e, other);
    if source == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(other))
    );
    let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(source + LIST_OFFSET)); registers source + LIST_OFFSET).u32();
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_03d0,
        crate::scripts::reputation_commands::clear_pointer_array(
            e,
            crate::word_as(this.addr() + LIST_OFFSET)
        )
    );
    let mut index = 0u32;
    while index < count {
        let element = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0087_7a30,
            engine_core::typed::leaf::array_element(e, source + LIST_OFFSET, index)
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0099_38d0,
            crate::ai::combat_behavior::combatmanager_update_array_set_at_grow(
                e,
                crate::word_as(this.addr() + LIST_OFFSET),
                crate::word_as(element)
            )
        );
        index += FIELD_1;
    }
    let data = e.vcall(source, SLOT, &args![]).u32();
    for offset in (0..LIMIT).step_by(STRIDE as usize) {
        let word = e.mem.u32(data + offset);
        e.mem.set_u32((this.addr() + CNAM_OFFSET) + offset, word);
    }
    let first = e.mem.u32(source + BNAM_OFFSET);
    let second = e.mem.u32(source + BNAM_SECOND_OFFSET);
    e.mem.set_u32(this.addr() + BNAM_OFFSET, first);
    e.mem.set_u32(this.addr() + BNAM_SECOND_OFFSET, second);
}

// Typed from 0051cf00
pub fn ni_node_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const BILLBOARD_NODE_VTABLE: u32 = 0x0102_bf44;
    const BILLBOARD_FLAGS_OFFSET: u32 = 0xac;
    const BILLBOARD_FLOAT_OFFSET: u32 = 0xb0;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_ecb0,
        crate::scene::node::node_new(e, crate::word_as(this), 0u32)
    );
    e.mem.set_u32(this.addr(), BILLBOARD_NODE_VTABLE);
    e.mem
        .set_u16(this.addr().wrapping_add(BILLBOARD_FLAGS_OFFSET), 0);
    e.mem.set_u32(
        this.addr().wrapping_add(BILLBOARD_FLOAT_OFFSET),
        crate::native::to_float(0.0f64).to_bits(),
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0051_d000, crate::forms::operations::tesobjecttree_invoke_argument_3(e, crate::word_as(this), crate::word_as(1u16)); words this, 1u16);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0051_d060, crate::forms::operations::tesobjecttree_invoke_argument_3_2(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
    this
}

// Typed from 0051d250
pub fn tesobjecttree_get_bnam_lower(e: &mut Engine, this: Ptr) -> bool {
    const BNAM_LOWER: u32 = 0x0101_2060;
    const BNAM_OFFSET: u32 = 0x8c;
    const BNAM_FIRST_UPPER: u32 = 0x0101_79e0;
    const BNAM_SECOND_OFFSET: u32 = 0x90;
    const BNAM_SECOND_UPPER: u32 = 0x0102_c188;
    let lower = e.mem.f64(BNAM_LOWER);
    let first = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this.addr().wrapping_add(BNAM_OFFSET)),
    )));
    if (first > lower) && (first <= e.mem.f64(BNAM_FIRST_UPPER)) {
        return false;
    }
    let second = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this.addr().wrapping_add(BNAM_SECOND_OFFSET)),
    )));
    if second.partial_cmp(&lower) != Some(std::cmp::Ordering::Greater) {
        return true;
    }
    !matches!(
        second.partial_cmp(&e.mem.f64(BNAM_SECOND_UPPER)),
        Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
    )
}

// Typed from 00525450
pub fn bgs_preloadable_queue_files(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const PRELOADABLE: u32 = 0xcc;
    const SHELL_CASING_MODEL: u32 = 0x1d0;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    let weapon = Ptr::<()>::new(this.addr().wrapping_sub(PRELOADABLE));
    let model = weapon.addr() + SHELL_CASING_MODEL;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(model))
    ) != 0
    {
        let loader = e.mem.u32(MODEL_LOADER);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_3d30, crate::cell_refs::reference_queries::model_loader_queue_model(e, crate::word_as(loader), crate::word_as(model), crate::word_as(first), crate::word_as(second), crate::word_as(0u32), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(0u32)); words loader, model, first, second, 0u32, 1u32, 0u32, 0u32);
    }
    component_queue_ammo_and_impact_files(e, weapon, first, second);
}

// Typed from 00525510
pub fn tes_object_weap_queue_files(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    include_scope: bool,
) {
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    const SHELL_CASING_MODEL: u32 = 0x1d0;
    const SCOPE_MODEL: u32 = 0x1e8;
    let weapon = this.addr();
    let loader = e.mem.u32(MODEL_LOADER);
    let model = weapon + SHELL_CASING_MODEL;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(model))
    ) != 0
    {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_3d30, crate::cell_refs::reference_queries::model_loader_queue_model(e, crate::word_as(loader), crate::word_as(model), crate::word_as(first), crate::word_as(second), crate::word_as(0u32), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(0u32)); words loader, model, first, second, 0u32, 1u32, 0u32, 0u32);
    }
    if include_scope
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_d010,
            crate::cell_refs::fields::bipedanim_test_bit_2_at_100(e, crate::word_as(this))
        )
    {
        let scope = weapon + SCOPE_MODEL;
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(scope))
        ) != 0
        {
            let detail = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_c6b0,
                crate::cell_refs::tes_p2::fn_0045c6b0(e, crate::word_as(this))
            );
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_3d30, crate::cell_refs::reference_queries::model_loader_queue_model(e, crate::word_as(loader), crate::word_as(scope), crate::word_as(first), crate::word_as(second), crate::word_as(detail), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(0u32)); words loader, scope, first, second, detail, 1u32, 0u32, 0u32);
        }
    }
    component_queue_ammo_and_impact_files(e, this, first, second);
}

// Typed from 00525620
pub fn tesobjectweap_query_setting_get_word_pointer(
    e: &mut Engine,
    this: Ptr,
    force_two: bool,
    force_one: bool,
) -> u32 {
    const E_SOUND_LEVEL: u32 = 0x364;
    const VALUE: u32 = 2;
    const SETTING_SOUND_LEVEL_LOUD: u32 = 0x011c_dde0;
    const SETTING_SOUND_LEVEL_NORMAL: u32 = 0x011c_d538;
    const CASE: u32 = 2;
    const SETTING_SOUND_LEVEL_SILENT: u32 = 0x011c_d3b4;
    let mut level = e.mem.u32(this.byte_add(E_SOUND_LEVEL).addr());
    if force_two {
        level = VALUE;
    }
    if force_one {
        level = 1;
    }
    let object = match level {
        0 => SETTING_SOUND_LEVEL_LOUD,
        1 => SETTING_SOUND_LEVEL_NORMAL,
        CASE => SETTING_SOUND_LEVEL_SILENT,
        _ => {
            return 0;
        }
    };
    let word = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(object))
    );
    e.mem.u32(word)
}

// Typed from 00527900
pub fn bgs_world_location_get_cell(e: &mut Engine, this: Ptr) -> u32 {
    const P_SPACE: u32 = 0xc;
    const SPACE_CELL: u32 = 0x39;
    const SPACE_WORLD: u32 = 0x41;
    const SHIFT: i32 = 0xc;
    const FIELD_4: u32 = 4;
    let space = e.mem.u32(this.byte_add(P_SPACE).addr());
    if space == 0 {
        return 0;
    }
    match super::record_streams::component_form_type_of(e, space) {
        SPACE_CELL => space,
        SPACE_WORLD => {
            let x = component_float_to_int_2(e, this.addr()) >> SHIFT;
            let y = (component_float_to_int_2(e, this.addr() + FIELD_4)) >> SHIFT;
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_75a0,
                crate::cell_refs::world_terrain::get_cell_from_cell_coord(
                    e,
                    crate::word_as(space),
                    crate::word_as(x),
                    crate::word_as(y)
                )
            ))
            .u32()
        }
        _ => 0,
    }
}

// Typed from 00527990
pub fn bgs_world_location_get_cell_or_world(
    e: &mut Engine,
    this: Ptr,
    cell: Ptr,
    world: Ptr,
) -> bool {
    const P_SPACE: u32 = 0xc;
    const SPACE_WORLD: u32 = 0x41;
    const SPACE_CELL: u32 = 0x39;
    let space = e.mem.u32(this.byte_add(P_SPACE).addr());
    if space == 0 {
        return false;
    }
    match super::record_streams::component_form_type_of(e, space) {
        SPACE_WORLD => {
            e.mem.set_u32(world.addr(), space);
            e.mem.set_u32(cell.addr(), 0);
            true
        }
        SPACE_CELL => {
            e.mem.set_u32(cell.addr(), space);
            e.mem.set_u32(world.addr(), 0);
            true
        }
        _ => false,
    }
}

// Typed from 00527b20
pub fn bgsworldlocation_test_cell_flag_0(e: &mut Engine, space: u32) -> bool {
    const SPACE_CELL: u32 = 0x39;
    const SPACE_WORLD: u32 = 0x41;
    if space == 0 {
        return true;
    }
    match super::record_streams::component_form_type_of(e, space) {
        SPACE_CELL => engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(space))
        ),
        SPACE_WORLD => true,
        _ => false,
    }
}

// Typed from 0052af10
pub fn tesclimate_invoke_form_copy_all_components(e: &mut Engine, this: Ptr, other: Ptr) {
    const FIELD_30: u32 = 0x30;
    const COUNT: u32 = 2;
    const VALUE: u32 = 0x38;
    const STEP: u32 = 0xc;
    const SLOT: u32 = 8;
    const FIELD_18: u32 = 0x18;
    const FIELD_50: u32 = 0x50;
    const ARGUMENT: u32 = 6;
    let source = component_cast_climate(e, other);
    if source == 0 {
        return;
    }
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_25a0,
        crate::forms::weather_lists::copy_list(
            e,
            crate::word_as(base + FIELD_30),
            source + FIELD_30,
            0u8
        )
    );
    for index in 0..COUNT {
        let offset = VALUE + index * STEP;
        e.vcall(base + offset, SLOT, &args![source + offset]);
    }
    e.vcall(base + FIELD_18, SLOT, &args![source + FIELD_18]);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(base + FIELD_50),
            crate::word_as(source + FIELD_50),
            crate::word_as(ARGUMENT)
        )
    );
}

// Typed from 0052afe0
pub fn tesclimate_test_form_compare_all_components(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const COUNT: u32 = 2;
    const VALUE: u32 = 0x38;
    const STEP: u32 = 0xc;
    const SLOT: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_30: u32 = 0x30;
    const FIELD_50: u32 = 0x50;
    const ARGUMENT: u32 = 6;
    let source = component_cast_climate(e, other);
    if source == 0 {
        return true;
    }
    let base = this.addr();
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(source)
        )
    ) != 0
    {
        return true;
    }
    for index in 0..COUNT {
        let offset = VALUE + index * STEP;
        if e.vcall(base + offset, SLOT, &args![source + offset]).u8() != 0 {
            return true;
        }
    }
    if e.vcall(base + FIELD_18, SLOT, &args![source + FIELD_18])
        .u8()
        != 0
    {
        return true;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_2690,
        crate::forms::weather_lists::differs(e, crate::word_as(base + FIELD_30), source + FIELD_30)
    ) {
        return true;
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(base + FIELD_50),
            crate::word_as(source + FIELD_50),
            crate::word_as(ARGUMENT)
        )
    ))
    .u32()
        != 0
}

// Typed from 00581b40
pub fn tes_weather_initialize_data(e: &mut Engine, this: Ptr) {
    const I_NUM_CLOUD_LAYERS: u32 = 0x368;
    const VALUE: i32 = 3;
    const UI_COLOR_DATA: u32 = 0x108;
    const ARGUMENT: u32 = 0xf0;
    const UC_WEATHER_DATA: u32 = 0xe0;
    const ARGUMENT_2: u32 = 0xf;
    const F_FOG_DATA: u32 = 0xf0;
    const ARGUMENT_3: u32 = 0x18;
    const FIELD_100: u32 = 0x100;
    const FIELD_104: u32 = 0x104;
    const UC_CLOUD_LAYER_SPEED: u32 = 0x64;
    const ARGUMENT_4: u32 = 4;
    const UI_CLOUD_COLOR_DATA: u32 = 0x68;
    const ARGUMENT_5: u32 = 0x60;
    e.mem
        .set_i32(this.byte_add(I_NUM_CLOUD_LAYERS).addr(), VALUE);
    let base = this.addr();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + UI_COLOR_DATA),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + UC_WEATHER_DATA),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_2)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + F_FOG_DATA),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
    e.mem
        .set_u32(base + FIELD_100, crate::native::to_float(1.0f64).to_bits());
    e.mem
        .set_u32(base + FIELD_104, crate::native::to_float(1.0f64).to_bits());
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + UC_CLOUD_LAYER_SPEED),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_4)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + UI_CLOUD_COLOR_DATA),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_5)
        )
    );
}

// Typed from 00583070
pub fn tes_world_space_update_form_test(e: &mut Engine, this: Ptr) {
    const PARENT_WORLD: u32 = 0x70;
    const ENCOUNTER_ZONE: u32 = 0xd0;
    const FLAGS: u32 = 0x4c;
    const PARENT_USE_FLAGS: u32 = 0x4e;
    const CLIMATE: u32 = 0x40;
    const IMAGE_SPACE: u32 = 0x44;
    const WORLD_WATER: u32 = 0x74;
    const LOD_WATER: u32 = 0x78;
    const STEP: u32 = 0x7c;
    const STEP_2: u32 = 0x90;
    const STEP_3: u32 = 0x94;
    const STEP_4: u32 = 0x98;
    const MUSIC_TYPE: u32 = 0x9c;
    const IMPACT_SWAP: u32 = 0x48;
    const DEFAULT_LAND_HEIGHT: u32 = 0x0103_1920;
    const STEP_5: u32 = 0xc8;
    const STEP_6: u32 = 0xcc;
    const STEP_7: u32 = 0x6c;
    const STEP_8: u32 = 0xd4;
    const SLOT: u32 = 0;
    const STEP_9: u32 = 0xe0;
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(PARENT_WORLD), 0);
    e.mem.set_u32(base.wrapping_add(ENCOUNTER_ZONE), 0);
    e.mem.set_u8(base.wrapping_add(FLAGS), 0);
    e.mem.set_u16(base.wrapping_add(PARENT_USE_FLAGS), 0);
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4e40,
        crate::forms::tesform::has_low_id(e, crate::word_as(this))
    ) {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_61d0, crate::cell_refs::methods::tesworldspace_clear_c_flags(e, crate::word_as(this), true); words this, 1u32);
    }
    e.mem.set_u32(base.wrapping_add(CLIMATE), 0);
    e.mem.set_u32(base.wrapping_add(IMAGE_SPACE), 0);
    e.mem.set_u32(base.wrapping_add(WORLD_WATER), 0);
    e.mem.set_u32(base.wrapping_add(LOD_WATER), 0);
    let zero = crate::native::to_float(0.0f64).to_bits();
    e.mem.set_u32(base.wrapping_add(STEP), zero);
    e.mem.set_u32(
        base.wrapping_add(STEP_2),
        crate::native::to_float(1.0f64).to_bits(),
    );
    e.mem.set_u32(base.wrapping_add(STEP_3), zero);
    e.mem.set_u32(base.wrapping_add(STEP_4), zero);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6480,
        crate::cell_refs::operations::tesworldspace_invoke_set_climate(e, crate::word_as(this))
    );
    e.mem.set_u32(base.wrapping_add(MUSIC_TYPE), 0);
    e.mem.set_u32(base.wrapping_add(IMPACT_SWAP), 0);
    let height = engine_core::x87::x87_quiet_bits(e.mem.u32(DEFAULT_LAND_HEIGHT));
    e.mem.set_u32(base.wrapping_add(STEP_5), height);
    e.mem.set_u32(base.wrapping_add(STEP_6), zero);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(STEP_7)),
            engine_core::Ptr::new(0)
        )
    );
    e.vcall(base.wrapping_add(STEP_8), SLOT, &args![]);
    e.vcall(base.wrapping_add(STEP_9), SLOT, &args![]);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_e920, get_offset(Ptr, Ptr) -> bool),
        entry!(0x0040_e9c0, get_offset_2(Ptr) -> bool),
        entry!(
            0x0040_eb90,
            container_item_extra_update_float_larger(Ptr, f32)
        ),
        entry!(0x0046_23f0, tesdatahandler_clear(Ptr, u8) -> u8),
        entry!(0x0046_9570, tesdatahandler_get_tls_flag_word() -> bool),
        entry!(0x0046_e8a0, tesdatahandler_get_offset() -> u32),
        entry!(0x0046_f090, tesdatahandler_get_offset_2(Ptr) -> u32),
        entry!(0x0047_0bc0, tesfile_update_list_remove_head(Ptr)),
        entry!(0x0047_3c70, tesfile_get_p_thread_safe_parent(Ptr) -> Ptr),
        entry!(0x0047_3cb0, tesfile_set_p_thread_safe_parent(Ptr, Ptr)),
        entry!(0x0047_5920, bgs_destructible_object_form_get_model_swap_index(Ptr, u32) -> u32),
        entry!(0x0047_6b90, bgsdestructibleobjectform_query_two_pow_32(Ptr, f32, f32) -> f32),
        entry!(0x0047_6f50, bgs_destructible_object_form_update_current_damage_stage(Ptr, Ptr, bool) -> bool),
        entry!(0x0047_7900, bgs_explosion_get_radius_bs_units(Ptr) -> f32),
        entry!(0x0047_a200, bgs_message_icon_initialize_data_component(Ptr) -> u32),
        entry!(0x0047_a220, bgs_message_icon_clear_data_component(Ptr) -> u32),
        entry!(0x0047_a3a0, bgs_open_close_form_get_as_open_close_form(u32) -> u32),
        entry!(0x0047_b200, bgsopencloseform_get_tls_index_word_offset() -> u32),
        entry!(0x0047_bac0, query_form_type(u32) -> u32),
        entry!(
            0x0048_04d0,
            tes_biped_model_form_initialize_data_component(Ptr)
        ),
        entry!(0x0048_0570, tes_biped_model_form_clear_data_component(Ptr)),
        entry!(0x0048_07a0, tes_biped_model_form_copy_component(Ptr, u32)),
        entry!(0x0048_08f0, tes_biped_model_form_compare_component(Ptr, u32) -> bool),
        entry!(0x0048_0ce0, tes_biped_model_form_constraint_template_name(Ptr) -> u32),
        entry!(0x0048_b720, tes_produce_form_init_item(Ptr, u32)),
        entry!(0x0048_bb10, tes_reaction_form_free_reaction_list(Ptr)),
        entry!(0x0048_cd90, tes_scriptable_form_init_item(Ptr, Ptr)),
        entry!(0x0048_d210, tes_spell_list_add_spell_ov2(Ptr, u32) -> bool),
        entry!(0x0048_e140, tes_spell_list_load_game_ov2(Ptr, u32)),
        entry!(0x0048_e5b0, tes_texture_get_as_normal_file(Ptr, u32) -> u32),
        entry!(0x0048_e8a0, tes_value_form_get_form_value(Ptr) -> i32),
        entry!(0x0048_eb10, tes_weight_form_copy_component(Ptr, u32)),
        entry!(0x0048_eb60, tes_weight_form_compare_component(Ptr, u32) -> bool),
        entry!(0x0049_3770, query_first_value(Ptr) -> f32),
        entry!(0x0049_fa20, initialize_offset(Ptr, Ptr)),
        entry!(0x004b_1460, globalfunc_query_crt_arc_tangent(f32) -> f32),
        entry!(0x004b_1480, clamp_angle(f32) -> f32),
        entry!(0x004b_1520, globalfunc_query_crt_fmod(f32, f32) -> f32),
        entry!(0x004b_2780, globalfunc_test_pick_set_root(Ptr, Ptr, Ptr, f32, Ptr, bool) -> bool),
        entry!(0x004b_2960, globalfunc_test_bound_radius(Ptr) -> bool),
        entry!(0x004b_54c0, ni_a_sin(f32) -> f64),
        entry!(0x004b_cf00, tes_object_weap_get_form_health(Ptr, u8) -> i32),
        entry!(0x004b_cf60, tes_object_weap_get_mod_effect_value(Ptr, u32, u8) -> f32),
        entry!(0x004b_d400, item_change_get_item_value(Ptr) -> f32),
        entry!(0x004b_df00, item_change_get_modified_attack_damage(Ptr, Ptr, f32, u8) -> f32),
        entry!(0x004b_e080, inventorychanges_get_armor_rating(Ptr) -> f32),
        entry!(0x004b_e1a0, inventorychanges_query(Ptr) -> u32),
        entry!(0x004b_e380, tes_object_weap_get_form_weight(Ptr, u8) -> f32),
        entry!(
            0x004c_0c90,
            inventorychanges_set_animation_minimum_double(Ptr, f32)
        ),
        entry!(0x004d_7d70, update_list_next(Ptr, u32) -> u32),
        entry!(0x004d_8560, query_offset(Ptr) -> u32),
        entry!(0x004f_aa20, clear_offset(Ptr)),
        entry!(0x004f_b990, invoke_handle_object(Ptr, Ptr)),
        entry!(0x004f_c9e0, tes_idle_manager_test_slot(Ptr, u32, u32, u8, u32, u32) -> bool),
        entry!(0x004f_d050, bgsprojectile_update_data_pointer(Ptr)),
        entry!(0x004f_d090, bgsprojectile_set_muzzle_flash_model(Ptr)),
        entry!(
            0x004f_dcf0,
            bgsprojectile_update_form_copy_all_components(Ptr, u32)
        ),
        entry!(0x004f_dd80, bgsprojectile_test_form_compare_all_components(Ptr, u32) -> bool),
        entry!(
            0x004f_dfb0,
            bgs_preloadable_invoke_model_path_length(Ptr, u32, u32)
        ),
        entry!(0x004f_e1d0, query(Ptr) -> u32),
        entry!(0x004f_ec10, bgstalkingactivator_invoke_start_form(Ptr)),
        entry!(0x0050_1bb0, invoke_frame_bytes(Ptr, u32)),
        entry!(0x0050_4640, tescasinochips_invoke_memset(Ptr)),
        entry!(0x0050_5b80, query_step(Ptr, u32) -> u8),
        entry!(0x0050_92f0, tes_furniture_copy(Ptr, Ptr)),
        entry!(0x0050_9350, tes_furniture_verify_markers(Ptr)),
        entry!(0x0050_9ac0, get_f32(Ptr) -> f32),
        entry!(0x0050_9af0, get_f32_2(Ptr) -> f32),
        entry!(0x0050_9ee0, construct(Ptr)),
        entry!(0x0050_d060, tes_light_copy_from_form(Ptr, u32)),
        entry!(0x0050_d120, tes_light_compare_with_form(Ptr, u32) -> bool),
        entry!(0x0050_d600, teslight_invoke_model_has_name(Ptr, u32)),
        entry!(0x0051_29f0, create_form_of_type_construct(Ptr) -> Ptr),
        entry!(0x0051_5040, tes_object_book_read(Ptr, u32) -> bool),
        entry!(0x0051_6240, tesobjectcont_destruct(Ptr)),
        entry!(0x0051_6cd0, tes_object_cont_can_activate(Ptr, u32, u32, u8) -> bool),
        entry!(0x0051_9570, tes_object_cell_test_form_type(u32) -> bool),
        entry!(
            0x0051_c140,
            tesobjecttree_update_copy_all_components(Ptr, u32)
        ),
        entry!(0x0051_cf00, ni_node_construct(Ptr) -> Ptr),
        entry!(0x0051_d250, tesobjecttree_get_bnam_lower(Ptr) -> bool),
        entry!(0x0052_5450, bgs_preloadable_queue_files(Ptr, u32, u32)),
        entry!(
            0x0052_5510,
            tes_object_weap_queue_files(Ptr, u32, u32, bool)
        ),
        entry!(0x0052_5620, tesobjectweap_query_setting_get_word_pointer(Ptr, bool, bool) -> u32),
        entry!(0x0052_7900, bgs_world_location_get_cell(Ptr) -> u32),
        entry!(0x0052_7990, bgs_world_location_get_cell_or_world(Ptr, Ptr, Ptr) -> bool),
        entry!(0x0052_7b20, bgsworldlocation_test_cell_flag_0(u32) -> bool),
        entry!(
            0x0052_af10,
            tesclimate_invoke_form_copy_all_components(Ptr, Ptr)
        ),
        entry!(0x0052_afe0, tesclimate_test_form_compare_all_components(Ptr, Ptr) -> bool),
        entry!(0x0058_1b40, tes_weather_initialize_data(Ptr)),
        entry!(0x0058_3070, tes_world_space_update_form_test(Ptr)),
    ]
}
