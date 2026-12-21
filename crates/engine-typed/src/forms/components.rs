//! Object fields and shared component operations.

use engine_core::{args, entry, AbiFn, Engine, Ptr};
fn component_form_by_id_as(e: &mut Engine, form_id: u32, target: u32) -> Ptr {
    const FORM_TYPE_DESCRIPTOR: u32 = 0x0118_3028;
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
    );
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(FORM_TYPE_DESCRIPTOR),
            crate::word_as(target),
            0u32
        )
    ))
    .ptr::<()>()
}

pub(super) fn component_list_item(e: &mut Engine, node: u32) -> u32 {
    let slot = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, node)
    );
    e.mem.u32(slot)
}

fn component_texture_map(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const TEXTURE_MAPS: u32 = 0x1c;
    let slot = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0087_7a30,
        engine_core::typed::leaf::array_element(e, this.addr() + TEXTURE_MAPS, index)
    );
    e.mem.u32(slot)
}

fn component_modify_flags(e: &mut Engine, this: Ptr, set: u32, clear: u32) {
    const M__FLAGS: u32 = 0x3e8;
    let flags = e.mem.u32(this.byte_add(M__FLAGS).addr());
    e.mem
        .set_u32(this.byte_add(M__FLAGS).addr(), (flags | set) & (!clear));
}

fn component_seek(e: &mut Engine, file: Ptr, offset: u32) {
    const SEEK_MODE: u32 = 0x010a_2480;
    const SLOT: u32 = 0x14;
    let whence = e.mem.u32(SEEK_MODE);
    e.vcall(file.addr(), SLOT, &args![offset, whence]);
}

fn component_clear_current_form(e: &mut Engine, this: Ptr) {
    const M_CURRENTFORM: u32 = 0x240;
    const ARGUMENT: u32 = 0x18;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.byte_add(M_CURRENTFORM)),
            crate::word_as(0i32),
            crate::word_as(ARGUMENT)
        )
    );
}

fn component_seek_from_end(e: &mut Engine, file: Ptr, offset: u32) {
    const SEEK_FROM_END: u32 = 0x010a_2488;
    const SLOT: u32 = 0x14;
    let whence = e.mem.u32(SEEK_FROM_END);
    e.vcall(file.addr(), SLOT, &args![offset, whence]);
}

fn component_count_form(e: &mut Engine, this: Ptr) {
    const FILE_HEADER_INFO: u32 = 0x3dc;
    const I_FORM_COUNT: u32 = 4;
    let header = this.byte_add(FILE_HEADER_INFO);
    let count = e.mem.u32(header.byte_add(I_FORM_COUNT).addr());
    e.mem
        .set_u32(header.byte_add(I_FORM_COUNT).addr(), count.wrapping_add(1));
}

pub(super) fn component_delete(e: &mut Engine, block: u32) {
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(block))
    );
}

fn component_construct_map_base(e: &mut Engine, this: Ptr, vtable: u32, hash_size: u32) {
    const M_UI_HASH_SIZE: u32 = 4;
    const M_UI_COUNT: u32 = 0xc;
    const STEP: u32 = 2;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), vtable);
    e.mem
        .set_u32(this.byte_add(M_UI_HASH_SIZE).addr(), hash_size);
    e.mem.set_u32(this.byte_add(M_UI_COUNT).addr(), 0);
    let bytes = hash_size.wrapping_shl(STEP);
    let buckets = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(bytes))
    ))
    .u32();
    e.mem
        .set_u32(this.byte_add(M_PPK_HASH_TABLE).addr(), buckets);
    let buckets = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
    let bytes = e
        .mem
        .u32(this.byte_add(M_UI_HASH_SIZE).addr())
        .wrapping_shl(STEP);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(buckets),
            crate::word_as(0u32),
            crate::word_as(bytes)
        )
    );
}

pub(super) fn component_stage_at(e: &mut Engine, data: Ptr, index: u32) -> Ptr {
    const P_STAGES_ARRAY: u32 = 8;
    const STRIDE: u32 = 4;
    let stages = Ptr::<()>::new(e.mem.u32(data.byte_add(P_STAGES_ARRAY).addr()));
    Ptr::<()>::new(
        e.mem
            .u32(stages.addr().wrapping_add(index.wrapping_mul(STRIDE))),
    )
}

fn component_cast_to_message_icon(e: &mut Engine, other: Ptr) -> u32 {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_BGS_MESSAGE_ICON: u32 = 0x0118_3234;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_BGS_MESSAGE_ICON),
            0u32
        )
    )
}

fn component_cast_component(e: &mut Engine, other: Ptr) -> u32 {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_PICKUP_PUTDOWN_SOUNDS: u32 = 0x0118_32d4;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_PICKUP_PUTDOWN_SOUNDS),
            0u32
        )
    )
}

fn component_cast_component_2(e: &mut Engine, other: Ptr) -> u32 {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_REPAIR_ITEM_LIST: u32 = 0x0118_6a64;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_REPAIR_ITEM_LIST),
            0u32
        )
    )
}

fn component_cast_modifiable_form(e: &mut Engine, other: Ptr) -> u32 {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_MODIFIABLE_FORM: u32 = 0x0118_6ae8;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_MODIFIABLE_FORM),
            0u32
        )
    )
}

pub(super) fn component_checked_cast(e: &mut Engine, object: u32, source: u32, target: u32) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(source),
            crate::word_as(target),
            0u32
        )
    )
}

pub(super) fn component_model_name(e: &mut Engine, model: u32) -> u32 {
    const SLOT: u32 = 0x14;
    e.vcall(model, SLOT, &args![]).u32()
}

fn component_as_produce_form(e: &mut Engine, other: u32) -> u32 {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_PRODUCE_FORM: u32 = 0x0118_6bfc;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_TES_PRODUCE_FORM),
            0u32
        )
    )
}

fn component_as_value_form(e: &mut Engine, other: u32) -> u32 {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_VALUE_FORM: u32 = 0x0118_6b6c;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_TES_VALUE_FORM),
            0u32
        )
    )
}

fn component_delete_if_flagged(e: &mut Engine, this: Ptr, flags: u32) {
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
}

pub(super) fn component_setting_value(e: &mut Engine, setting: u32) -> u32 {
    let address = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    );
    e.mem.u32(address)
}

pub(super) fn component_destroy_map_base(e: &mut Engine, this: Ptr, vtable: u32) {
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

pub(super) fn component_name_of(e: &mut Engine, object: Ptr) -> u32 {
    let holder = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(object))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(holder))
    )
}

pub(super) fn component_send_message(
    e: &mut Engine,
    window: u32,
    message: u32,
    wparam: u32,
    lparam: u32,
) -> u32 {
    e.call(0x00fd_f28c, &args![window, message, wparam, lparam])
        .u32()
}

fn component_array_constructor(
    e: &mut Engine,
    vtable: u32,
    this: Ptr,
    max_size: u16,
    grow_by: u16,
) -> Ptr {
    const M_US_MAX_SIZE: u32 = 8;
    const M_US_GROW_BY: u32 = 0xe;
    const M_US_SIZE: u32 = 0xa;
    const M_US_E_SIZE: u32 = 0xc;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), vtable);
    e.mem.set_u16(this.byte_add(M_US_MAX_SIZE).addr(), max_size);
    e.mem.set_u16(this.byte_add(M_US_GROW_BY).addr(), grow_by);
    e.mem.set_u16(this.byte_add(M_US_SIZE).addr(), 0);
    e.mem.set_u16(this.byte_add(M_US_E_SIZE).addr(), 0);
    let max_size = e.mem.u16(this.byte_add(M_US_MAX_SIZE).addr());
    let base = if max_size != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0096_afc0,
            crate::forms::methods::allocate_words(e, u32::from(max_size))
        )
        .addr()
    } else {
        0u32
    };
    e.mem.set_u32(this.byte_add(M_P_BASE).addr(), base);
    this
}

fn component_cast_to_addon_node(e: &mut Engine, form: Ptr) -> Ptr {
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const BGS_ADDON_NODE_TYPE: u32 = 0x0118_61a0;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            crate::word_as(0i32),
            crate::word_as(TES_FORM_TYPE),
            crate::word_as(BGS_ADDON_NODE_TYPE),
            crate::word_as(0i32)
        )
    ))
    .ptr::<()>()
}

fn component_cast_talking_activator(e: &mut Engine, other: Ptr) -> u32 {
    const CAST_SOURCE_TYPE: u32 = 0x0118_3028;
    const TYPE_TALKING_ACTIVATOR: u32 = 0x0118_9e04;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(CAST_SOURCE_TYPE),
            crate::word_as(TYPE_TALKING_ACTIVATOR),
            0u32
        )
    )
}

pub(super) fn component_talking_actor_extra(e: &mut Engine, reference: Ptr) -> u32 {
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_e110,
        crate::extra_data::more_setters::talking_actor(e, crate::word_as(list))
    )
}

fn component_cast_casino_chips(e: &mut Engine, other: Ptr) -> u32 {
    const TYPE_FORM: u32 = 0x0118_3028;
    const TYPE_CASINO_CHIPS: u32 = 0x0118_9ee4;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_FORM),
            crate::word_as(TYPE_CASINO_CHIPS),
            0u32
        )
    )
}

fn component_component(this: u32, offset: u32) -> u32 {
    const STEP: u32 = 0xc;
    if this.wrapping_sub(STEP) == 0 {
        0
    } else {
        this.wrapping_add(offset)
    }
}

pub(super) fn component_cast_flora(e: &mut Engine, other: Ptr) -> u32 {
    const TYPE_FORM: u32 = 0x0118_3028;
    const TYPE_FLORA: u32 = 0x0118_9f7c;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_FORM),
            crate::word_as(TYPE_FLORA),
            0u32
        )
    )
}

pub(super) fn component_cast_between_types(e: &mut Engine, object: u32, from: u32, to: u32) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            0u32,
            crate::word_as(from),
            crate::word_as(to),
            0u32
        )
    )
}

fn component_set_flag_64(e: &mut Engine, this: Ptr, value: u8, bit: u8) {
    const FIELD_64: u32 = 0x64;
    let flags = e.mem.u8(this.addr() + FIELD_64);
    let flags = if value != 0 {
        flags | bit
    } else {
        flags & (!bit)
    };
    e.mem.set_u8(this.addr() + FIELD_64, flags);
}

fn component_static_word(e: &mut Engine, holder: u32) -> u32 {
    let address = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(holder))
    );
    e.mem.u32(address)
}

fn component_copy_if_cast(e: &mut Engine, this: Ptr, other: u32, to: u32) {
    const RECORD: u32 = 0x0118_3028;
    let cast = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(RECORD),
            crate::word_as(to),
            0u32
        )
    );
    if cast != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_51b0,
            crate::forms::tesform::copy_all_components(
                e,
                crate::word_as(this),
                crate::word_as(other)
            )
        );
    }
}

fn component_set_float_then_update(e: &mut Engine, this: Ptr, offset: u32, value: f32) {
    e.mem.set_u32(
        this.addr() + offset,
        engine_core::x87::x87_quiet_bits(value.to_bits()),
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004b_c2c0,
        crate::game_update::cell_frame::light_bump_revision(e, crate::word_as(this))
    );
}

fn component_cast_to_anio(e: &mut Engine, form: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_ANIO: u32 = 0x0118_6244;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_ANIO),
            0u32
        )
    )
}

fn component_as_book(e: &mut Engine, other: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_BOOK: u32 = 0x0118_a650;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_BOOK),
            0u32
        )
    )
}

fn component_cast_to_clot(e: &mut Engine, form: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_CLOT: u32 = 0x0118_6fcc;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_CLOT),
            0u32
        )
    )
}

fn component_as_container(e: &mut Engine, other: u32) -> u32 {
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_CONT: u32 = 0x0118_a674;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TES_FORM_TYPE),
            crate::word_as(TYPE_TES_OBJECT_CONT),
            0u32
        )
    )
}

fn component_cast_to_imod(e: &mut Engine, form: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_IMOD: u32 = 0x0118_a754;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_IMOD),
            0u32
        )
    )
}

fn component_cast_to_misc(e: &mut Engine, form: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_MISC: u32 = 0x0118_654c;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_MISC),
            0u32
        )
    )
}

pub(super) fn component_list_of_forms(e: &mut Engine, form: u32) -> u32 {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(form))
    )
}

fn component_cast_to_menu_icon(e: &mut Engine, form: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_MENU_ICON: u32 = 0x0118_63f0;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_MENU_ICON),
            0u32
        )
    )
}

fn component_copy_float(e: &mut Engine, source: u32, destination: u32) {
    let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(source));
    e.mem.set_u32(destination, bits);
}

pub(super) fn component_cast_caravan_card(e: &mut Engine, other: Ptr) -> u32 {
    const TYPE_FORM: u32 = 0x0118_3028;
    const TYPE_CARAVAN_CARD: u32 = 0x0118_c5c4;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_FORM),
            crate::word_as(TYPE_CARAVAN_CARD),
            0u32
        )
    )
}

fn component_data_if_type(e: &mut Engine, this: Ptr, note_type: i32) -> u32 {
    const P_NOTE_DATA: u32 = 0x6c;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_8d40,
        crate::forms::methods::bgsnote_address_of_c_type(e, crate::word_as(this))
    ) == note_type
    {
        e.mem.u32(this.byte_add(P_NOTE_DATA).addr())
    } else {
        0
    }
}

pub(super) fn component_cast_entry(e: &mut Engine, other: Ptr, target: u32) -> u32 {
    const TYPE_PERK_ENTRY: u32 = 0x0119_7530;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_PERK_ENTRY),
            crate::word_as(target),
            0u32
        )
    )
}

pub(super) fn component_store_constant(e: &mut Engine, at: u32, constant: u32) {
    let value = e.mem.f32(constant);
    e.mem.set_f32(at, engine_core::x87::x87_quiet(value));
}

fn component_set_flag(e: &mut Engine, this: Ptr, set: u8, bit: u32) {
    const FIELD_70: u32 = 0x70;
    let at = this.addr() + FIELD_70;
    let flags = e.mem.u32(at);
    if set == 0 {
        e.mem.set_u32(at, flags & (!bit));
    } else {
        e.mem.set_u32(at, flags | bit);
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005f_5800,
        crate::dispatch::forward::call_slot_48(e, crate::word_as(this))
    );
}

fn component_cast_class(e: &mut Engine, other: Ptr) -> u32 {
    const TYPE_FORM: u32 = 0x0118_3028;
    const TYPE_CLASS: u32 = 0x0118_6424;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_FORM),
            crate::word_as(TYPE_CLASS),
            0u32
        )
    )
}

fn component_set_eyes_bit(e: &mut Engine, this: Ptr, bit: u8, set: bool) {
    const FIELD_30: u32 = 0x30;
    let at = this.addr() + FIELD_30;
    let flags = e.mem.u8(at);
    e.mem
        .set_u8(at, if set { flags | bit } else { flags & (!bit) });
}

fn component_add_and_notify(
    e: &mut Engine,
    this: Ptr,
    offset: u32,
    amount: u32,
    notify: u8,
    which: u32,
) {
    const FIELD_38: u32 = 0x38;
    const SLOT: u32 = 0x48;
    const RECORD: u32 = 0x8000_0000;
    let at = this.addr() + offset;
    let value = e.mem.u32(at).wrapping_add(amount);
    e.mem.set_u32(at, value);
    let target = e.mem.u32(this.addr() + FIELD_38);
    if (target != 0) && (notify != 0) {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0061_6c20, crate::forms::methods::invoke_setting_value(e, crate::word_as(target), crate::word_as(which)); words target, which);
    }
    e.vcall(this.addr(), SLOT, &args![RECORD]);
}

fn component_as_reputation(e: &mut Engine, other: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_REPUTATION: u32 = 0x0118_64e4;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_REPUTATION),
            0u32
        )
    )
}

fn component_owner_topic(e: &mut Engine, info: u32) -> u32 {
    e.call(0x0061_a310, &args![info]).u32()
}

pub(super) fn component_setting_pointer(e: &mut Engine, setting: u32) -> u32 {
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
}

pub(super) fn component_setting(e: &mut Engine, setting: u32) -> f32 {
    let pointer = component_setting_pointer(e, setting);
    e.mem.f32(pointer)
}

fn component_cast_actor_value_info(e: &mut Engine, other: Ptr) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_ACTOR_VALUE_INFO: u32 = 0x0119_a554;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_ACTOR_VALUE_INFO),
            0u32
        )
    )
}

fn component_cast_patrol(e: &mut Engine, other: Ptr) -> u32 {
    const TES_PACKAGE_DATA_TYPE: u32 = 0x0119_bdec;
    const TES_PATROL_PACKAGE_DATA_TYPE: u32 = 0x0119_beb0;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TES_PACKAGE_DATA_TYPE),
            crate::word_as(TES_PATROL_PACKAGE_DATA_TYPE),
            0u32
        )
    )
}

pub(super) fn component_cast_to_use_item_data(e: &mut Engine, data: Ptr) -> Ptr {
    const TYPE_PACKAGE_DATA: u32 = 0x0119_bdec;
    const TYPE_USE_ITEM_PACKAGE_DATA: u32 = 0x0119_bed8;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(data),
            0u32,
            crate::word_as(TYPE_PACKAGE_DATA),
            crate::word_as(TYPE_USE_ITEM_PACKAGE_DATA),
            0u32
        )
    ))
    .ptr::<()>()
}

fn component_package_location_get_loc_reference(e: &mut Engine, this: Ptr) -> Ptr {
    const P_REF: u32 = 8;
    if i32::from(e.mem.i8(this.addr())) == 0 {
        Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()))
    } else {
        Ptr::<()>::NULL
    }
}

pub(super) fn component_game_unavailable(e: &mut Engine, game: Ptr) -> bool {
    engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(game))
    )
}

pub(super) fn component_array_count(e: &mut Engine, array: u32) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, array)
    )
}

pub(super) fn component_array_slot(e: &mut Engine, array: u32, index: u32) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0087_7a30,
        engine_core::typed::leaf::array_element(e, array, index)
    )
}

fn component_construct_large_array(
    e: &mut Engine,
    this: Ptr,
    max_size: u32,
    grow_by: u32,
    vtable: u32,
) -> Ptr {
    const M_UI_MAX_SIZE: u32 = 8;
    const M_UI_GROW_BY: u32 = 0x14;
    const M_UI_SIZE: u32 = 0xc;
    const M_UI_E_SIZE: u32 = 0x10;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), vtable);
    e.mem.set_u32(this.byte_add(M_UI_MAX_SIZE).addr(), max_size);
    e.mem.set_u32(this.byte_add(M_UI_GROW_BY).addr(), grow_by);
    e.mem.set_u32(this.byte_add(M_UI_SIZE).addr(), 0);
    e.mem.set_u32(this.byte_add(M_UI_E_SIZE).addr(), 0);
    let base = if max_size > 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0096_afc0,
            crate::forms::methods::allocate_words(e, crate::word_as(max_size))
        )
        .addr()
    } else {
        0u32
    };
    e.mem.set_u32(this.byte_add(M_P_BASE).addr(), base);
    this
}

// Typed from 00401930
pub fn get_sorted_form_count(e: &mut Engine, index: u32) -> Ptr {
    const SORTED_FORM_COUNT: u32 = 0x011c_3180;
    const SORTED_FORMS: u32 = 0x011c_3184;
    const STRIDE: u32 = 4;
    let count = e.mem.u32(SORTED_FORM_COUNT);
    if index < count {
        let forms = e.mem.u32(SORTED_FORMS);
        Ptr::<()>::new(e.mem.u32(forms.wrapping_add(index.wrapping_mul(STRIDE))))
    } else {
        Ptr::<()>::NULL
    }
}

// Typed from 004615a0
pub fn tesdatahandler_query_class_type_descriptor(e: &mut Engine, _this: Ptr, form_id: u32) -> Ptr {
    const CLASS_TYPE_DESCRIPTOR: u32 = 0x0118_6424;
    component_form_by_id_as(e, form_id, CLASS_TYPE_DESCRIPTOR)
}

// Typed from 004615d0
pub fn tes_data_handler_get_sound(e: &mut Engine, _this: Ptr, form_id: u32) -> Ptr {
    const SOUND_TYPE_DESCRIPTOR: u32 = 0x0118_32fc;
    component_form_by_id_as(e, form_id, SOUND_TYPE_DESCRIPTOR)
}

// Typed from 00461600
pub fn tes_data_handler_get_faction(e: &mut Engine, _this: Ptr, form_id: u32) -> Ptr {
    const FACTION_TYPE_DESCRIPTOR: u32 = 0x0118_4704;
    component_form_by_id_as(e, form_id, FACTION_TYPE_DESCRIPTOR)
}

// Typed from 00461630
pub fn tes_data_handler_get_reputation(e: &mut Engine, _this: Ptr, form_id: u32) -> Ptr {
    const REPUTATION_TYPE_DESCRIPTOR: u32 = 0x0118_64e4;
    component_form_by_id_as(e, form_id, REPUTATION_TYPE_DESCRIPTOR)
}

// Typed from 00461660
pub fn tesdatahandler_query_load_screen_type_type_descriptor(
    e: &mut Engine,
    _this: Ptr,
    form_id: u32,
) -> Ptr {
    const LOAD_SCREEN_TYPE_TYPE_DESCRIPTOR: u32 = 0x0118_6110;
    component_form_by_id_as(e, form_id, LOAD_SCREEN_TYPE_TYPE_DESCRIPTOR)
}

// Typed from 00461690
pub fn tes_data_handler_get_topic(e: &mut Engine, _this: Ptr, form_id: u32) -> Ptr {
    const TOPIC_TYPE_DESCRIPTOR: u32 = 0x0118_4720;
    component_form_by_id_as(e, form_id, TOPIC_TYPE_DESCRIPTOR)
}

// Typed from 004617e0
pub fn tes_data_handler_get_addon_node(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    const ARRAY_ADDON_NODES: u32 = 0x1ec;
    let nodes = this.byte_add(ARRAY_ADDON_NODES);
    let size = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(nodes)); registers nodes).u32();
    if index < size {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0087_7a30,
            engine_core::typed::leaf::array_element(e, nodes, index)
        );
        Ptr::<()>::new(e.mem.u32(slot))
    } else {
        Ptr::<()>::NULL
    }
}

// Typed from 00461980
pub fn tesdatahandler_query_cell_array_compact(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const ARRAY_INTERIOR_CELLS: u32 = 0x1dc;
    let cells = this.byte_add(ARRAY_INTERIOR_CELLS);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0bc0, crate::forms::unplaced_a_006::idle_array_compact(e, crate::word_as(cells)); registers cells);
    let slot = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0087_7a30,
        engine_core::typed::leaf::array_element(e, cells, index)
    );
    e.mem.u32(slot)
}

// Typed from 00461c20
pub fn tesdatahandler_query_log_message(
    e: &mut Engine,
    this: Ptr,
    x: i32,
    y: i32,
    world: Ptr,
    create: u8,
) -> Ptr {
    const LIST_WORLD_SPACES: u32 = 0x10;
    const LIMIT: i32 = 0x7fff;
    const VALUE: i32 = -32768;
    const INVALID_CELL_COORD_FORMAT: u32 = 0x0101_87a0;
    const RECORD: u32 = 0xffff_8000;
    const ARGUMENT: u32 = 0x7fff;
    const EMPTY_STRING: u32 = 0x0101_1584;
    let mut world = world;
    if world.is_null() {
        let worlds = this.byte_add(LIST_WORLD_SPACES).addr();
        world = Ptr::<()>::new(component_list_item(e, worlds));
        if world.is_null() {
            return Ptr::<()>::NULL;
        }
    }
    if (((x > LIMIT) || (y > LIMIT)) || (x < VALUE)) || (y < VALUE) {
        e.call(
            0x005b_5e40,
            &args![INVALID_CELL_COORD_FORMAT, RECORD, ARGUMENT],
        );
        return Ptr::<()>::NULL;
    }
    let cell = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_75a0,
        crate::cell_refs::world_terrain::get_cell_from_cell_coord(
            e,
            crate::word_as(world),
            crate::word_as(x),
            crate::word_as(y)
        )
    ))
    .u32();
    if cell != 0 {
        return Ptr::<()>::new(cell);
    }
    if (!(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_16b0,
        crate::cell_refs::fields::tes_data_handler_read_u8_at_61a(e, crate::word_as(this))
    ) != 0))
        && (create != 0)
    {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1330,
            crate::forms::record_streams::tes_data_handler_new_cell(
                e,
                crate::word_as(this),
                crate::word_as(EMPTY_STRING),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(world)
            )
        ))
        .ptr::<()>()
    } else {
        Ptr::<()>::NULL
    }
}

// Typed from 00462d40
#[allow(clippy::too_many_arguments)]
pub fn tesdatahandler_query_split_path_s(
    e: &mut Engine,
    path: Ptr,
    drive: Ptr,
    drive_size: u32,
    directory: Ptr,
    directory_size: u32,
    name: Ptr,
    name_size: u32,
    extension: Ptr,
    extension_size: u32,
) -> i32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_7f1e,
        crate::crt::ni_path::splitpath_s(
            e,
            crate::word_as(path),
            crate::word_as(drive),
            crate::word_as(drive_size),
            crate::word_as(directory),
            crate::word_as(directory_size),
            crate::word_as(name),
            crate::word_as(name_size),
            crate::word_as(extension),
            crate::word_as(extension_size)
        )
    )
}

// Typed from 0046eb00
pub fn tesdatahandler_get(e: &mut Engine, this: Ptr) -> u32 {
    component_texture_map(e, this, 1)
}

// Typed from 0046eb20
pub fn tesdatahandler_get_u32(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 2;
    component_texture_map(e, this, ARGUMENT)
}

// Typed from 0046eb40
pub fn tesdatahandler_get_u32_2(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 3;
    component_texture_map(e, this, ARGUMENT)
}

// Typed from 0046eb60
pub fn tesdatahandler_get_u32_3(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 4;
    component_texture_map(e, this, ARGUMENT)
}

// Typed from 0046eb80
pub fn tesdatahandler_get_u32_4(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 5;
    component_texture_map(e, this, ARGUMENT)
}

// Typed from 0046eba0
pub fn tesdatahandler_get_step(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STEP: u32 = 8;
    component_texture_map(e, this, index.wrapping_add(STEP))
}

// Typed from 0046f280
#[allow(clippy::too_many_arguments)]
pub fn tes_data_handler_enum_references_close_to_point(
    e: &mut Engine,
    _this: Ptr,
    cell: u32,
    first: u32,
    x: f32,
    second: u32,
    y: f32,
    callback: u32,
    context: u32,
) {
    if (cell == 0) || (callback == 0) {
        return;
    }
    if !engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
    ) {
        let world_space = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ddd0,
            crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
        );
        if world_space != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_85f0,
                crate::cell_refs::world_terrain::visit_cell_rings(
                    e,
                    crate::word_as(world_space),
                    crate::word_as(first),
                    crate::word_as(x),
                    crate::word_as(second),
                    crate::word_as(y),
                    crate::word_as(callback),
                    crate::word_as(context)
                )
            );
        }
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_da20,
            crate::cell_refs::cell_walks::references_in_range(
                e,
                crate::word_as(cell),
                crate::word_as(first),
                crate::word_as(x),
                crate::word_as(second),
                crate::word_as(y),
                crate::word_as(callback),
                crate::word_as(context)
            )
        );
    }
}

// Typed from 00471c50
pub fn tesfile_clear(e: &mut Engine, this: Ptr, on: bool) {
    if on {
        component_modify_flags(e, this, 1, 0);
    } else {
        component_modify_flags(e, this, 0, 1);
    }
}

// Typed from 00471d00
pub fn tesfile_clear_flag_bit_4(e: &mut Engine, this: Ptr, on: bool) {
    const FLAG_BIT_4: u32 = 4;
    const FLAG_ACTIVE: u32 = 8;
    if on {
        component_modify_flags(e, this, FLAG_BIT_4, 0);
    } else {
        component_modify_flags(e, this, 0, FLAG_BIT_4);
        component_modify_flags(e, this, 0, FLAG_ACTIVE);
    }
}

// Typed from 00471d90
pub fn tesfile_clear_flag_active(e: &mut Engine, this: Ptr, on: bool) {
    const FLAG_ACTIVE: u32 = 8;
    if on {
        component_modify_flags(e, this, FLAG_ACTIVE, 0);
    } else {
        component_modify_flags(e, this, 0, FLAG_ACTIVE);
    }
}

// Typed from 00471e10
pub fn tesfile_clear_flag_bit_40(e: &mut Engine, this: Ptr, on: bool) {
    const FLAG_BIT_40: u32 = 0x40;
    if on {
        component_modify_flags(e, this, FLAG_BIT_40, 0);
    } else {
        component_modify_flags(e, this, 0, FLAG_BIT_40);
    }
}

// Typed from 00471f80
pub fn tes_file_tes_rewind(e: &mut Engine, this: Ptr, load_first: u8) {
    const M_P_FILE: u32 = 0x10;
    const M_FILEOFFSET: u32 = 0x264;
    const M_FORMOFFSET: u32 = 0x268;
    const M_CHUNKOFFSET: u32 = 0x26c;
    let file = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_FILE).addr()));
    if !file.is_null() {
        component_seek(e, file, 0);
    }
    e.mem.set_u32(this.byte_add(M_FILEOFFSET).addr(), 0);
    e.mem.set_u32(this.byte_add(M_FORMOFFSET).addr(), 0);
    e.mem.set_u32(this.byte_add(M_CHUNKOFFSET).addr(), 0);
    component_clear_current_form(e, this);
    if load_first != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_2660,
            crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(this))
        );
    }
}

// Typed from 00472000
pub fn tesfile_update_form_header_size(e: &mut Engine, this: Ptr) {
    const M_FORMOFFSET: u32 = 0x268;
    const M_CHUNKOFFSET: u32 = 0x26c;
    const M_FILEOFFSET: u32 = 0x264;
    const M_P_FILE: u32 = 0x10;
    e.mem.set_u32(this.byte_add(M_FORMOFFSET).addr(), 0);
    e.mem.set_u32(this.byte_add(M_CHUNKOFFSET).addr(), 0);
    let header_size = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0047_1840,
        crate::ai::fields::explosion_return_constant(e, crate::word_as(this))
    );
    let position = e
        .mem
        .u32(this.byte_add(M_FILEOFFSET).addr())
        .wrapping_add(header_size)
        .wrapping_add(e.mem.u32(this.byte_add(M_FORMOFFSET).addr()));
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2100,
        crate::forms::methods::tes_file_form_is_compressed(e, crate::word_as(this))
    ) {
        let file = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_FILE).addr()));
        component_seek(e, file, position);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_20a0,
            crate::forms::methods::tesfile_get_offset(e, crate::word_as(file))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_20d0,
        crate::forms::lifecycle::tesfile_clear_m_currentchunk_id(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(this))
    );
}

// Typed from 004726f0
pub fn tes_file_next_chunk(e: &mut Engine, this: Ptr) -> bool {
    const M_CURRENTFORM: u32 = 0x240;
    const LENGTH: u32 = 4;
    const M_ACTUAL_CHUNK_SIZE: u32 = 0x25c;
    const M_FORMOFFSET: u32 = 0x268;
    const STEP: u32 = 6;
    const M_FILEOFFSET: u32 = 0x264;
    const SEEK_MODE: u32 = 0x010a_2480;
    const M_P_FILE: u32 = 0x10;
    const SLOT: u32 = 0x14;
    const M_CHUNKOFFSET: u32 = 0x26c;
    let form = this.byte_add(M_CURRENTFORM);
    let mut end = e.mem.u32(form.byte_add(LENGTH).addr());
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2100,
        crate::forms::methods::tes_file_form_is_compressed(e, crate::word_as(this))
    ) {
        end = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0047_27d0,
            crate::ai::movement::post_animation_actions(e, crate::word_as(this))
        );
    }
    let offset = e
        .mem
        .u32(this.byte_add(M_ACTUAL_CHUNK_SIZE).addr())
        .wrapping_add(e.mem.u32(this.byte_add(M_FORMOFFSET).addr()))
        .wrapping_add(STEP);
    e.mem.set_u32(this.byte_add(M_FORMOFFSET).addr(), offset);
    if e.mem.u32(this.byte_add(M_FORMOFFSET).addr()) >= end {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_20d0,
            crate::forms::lifecycle::tesfile_clear_m_currentchunk_id(e, crate::word_as(this))
        );
        return false;
    }
    let header_size = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0047_1840,
        crate::ai::fields::explosion_return_constant(e, crate::word_as(this))
    );
    let position = e
        .mem
        .u32(this.byte_add(M_FILEOFFSET).addr())
        .wrapping_add(header_size)
        .wrapping_add(e.mem.u32(this.byte_add(M_FORMOFFSET).addr()));
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2100,
        crate::forms::methods::tes_file_form_is_compressed(e, crate::word_as(this))
    ) {
        let whence = e.mem.u32(SEEK_MODE);
        let file = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_FILE).addr()));
        e.vcall(file.addr(), SLOT, &args![position, whence]);
    }
    e.mem.set_u32(this.byte_add(M_CHUNKOFFSET).addr(), 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_20d0,
        crate::forms::lifecycle::tesfile_clear_m_currentchunk_id(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(this))
    );
    true
}

// Typed from 00472bc0
pub fn tes_file_read_form_header(e: &mut Engine, this: Ptr) -> bool {
    const M_P_FILE: u32 = 0x10;
    const M_CURRENTFORM: u32 = 0x240;
    const ARGUMENT: u32 = 0x18;
    const LIMIT: u32 = 0x18;
    const RECORD_TAG: u32 = 0x0118_7020;
    const RECORD_TAG_2: u32 = 0x0118_73c8;
    const M_P_MASTER_PTRS: u32 = 0x400;
    const I_FORM_ID: u32 = 0xc;
    const SHIFT: u32 = 0x18;
    const C_COMPILE_INDEX: u32 = 0x40c;
    const MASK: u32 = 0x00ff_ffff;
    let file = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_FILE).addr()));
    if file.is_null() {
        return false;
    }
    let form = this.byte_add(M_CURRENTFORM);
    let read = engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b0_0650,
        crate::archives::files::read_f(
            e,
            crate::word_as(file),
            crate::word_as(form),
            crate::word_as(ARGUMENT)
        )
    );
    if read != LIMIT {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(form),
                crate::word_as(0u32),
                crate::word_as(ARGUMENT)
            )
        );
        return false;
    }
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1680,
        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(this))
    ) != 0)
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_0650,
            crate::forms::file_records::form_endian(e, crate::word_as(form))
        );
    }
    let tag = e.mem.u32(form.addr());
    if (tag != e.mem.u32(RECORD_TAG)) && (tag != e.mem.u32(RECORD_TAG_2)) {
        let mut master = Ptr::<()>::NULL;
        if !((Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_MASTER_PTRS).addr()))).is_null()) {
            let index = (e.mem.u32(form.byte_add(I_FORM_ID).addr()) >> SHIFT).wrapping_add(1);
            master = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_1a10, crate::forms::plugin_loading::get_index_file(e, crate::word_as(this), crate::word_as(index)); registers this, index).ptr::<()>();
        }
        let mod_index = if !master.is_null() {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_3250,
                crate::forms::records::get_tes_file_c_compile_index(e, crate::word_as(master))
            )
        } else {
            e.mem.u8(this.byte_add(C_COMPILE_INDEX).addr())
        };
        let form_id = e.mem.u32(form.byte_add(I_FORM_ID).addr());
        e.mem.set_u32(
            form.byte_add(I_FORM_ID).addr(),
            ((u32::from(mod_index)) << SHIFT) | (form_id & MASK),
        );
        let stripped = e.mem.u32(form.byte_add(I_FORM_ID).addr()) & MASK;
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4b40,
            crate::forms::tesform::id_in_low_range(e, crate::word_as(stripped))
        ) {
            e.mem.set_u32(form.byte_add(I_FORM_ID).addr(), stripped);
        }
    }
    true
}

// Typed from 00472fe0
pub fn tes_file_add_tes_form(e: &mut Engine, this: Ptr, form: Ptr) -> u32 {
    const M_P_FILE: u32 = 0x10;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_36c0, crate::forms::plugin_loading::start_and_end_groups_for_form(e, crate::word_as(this), crate::word_as(form)); registers this, form);
    let file = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_FILE).addr()));
    component_seek_from_end(e, file, 0);
    let size = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_3080,
        crate::forms::fields::tesfile_read_save_buffer_size(e, crate::word_as(form))
    );
    let data = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_3070,
        crate::forms::fields::tesfile_read_save_buffer(e, crate::word_as(form))
    );
    let result = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_3110, crate::forms::plugin_loading::easy_write(e, crate::word_as(this), crate::word_as(data), crate::word_as(size)); registers this, data, size).u32();
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_3070,
        crate::forms::fields::tesfile_read_save_buffer(e, crate::word_as(form))
    ) != 0)
        && (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_3080,
            crate::forms::fields::tesfile_read_save_buffer_size(e, crate::word_as(form))
        ) != 0)
    {
        component_count_form(e, this);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5b30,
        crate::forms::tesform::free_form_buffer(e, crate::word_as(form))
    );
    result
}

// Typed from 00473090
pub fn tesfile_update_m_saveform(e: &mut Engine, this: Ptr) -> u32 {
    const M_SAVEFORM: u32 = 0x270;
    const M_SAVECHUNKOFFSET: u32 = 0x28c;
    const LENGTH: u32 = 4;
    const M_P_FILE: u32 = 0x10;
    const M_SAVEFORMOFFSET: u32 = 0x288;
    const ARGUMENT_3: u32 = 0x18;
    component_count_form(e, this);
    let save = this.byte_add(M_SAVEFORM);
    let length = e.mem.u32(this.byte_add(M_SAVECHUNKOFFSET).addr());
    e.mem.set_u32(save.byte_add(LENGTH).addr(), length);
    let file = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_FILE).addr()));
    let position = e.mem.u32(this.byte_add(M_SAVEFORMOFFSET).addr());
    component_seek(e, file, position);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_3110, crate::forms::plugin_loading::easy_write(e, crate::word_as(this), crate::word_as(save.addr()), crate::word_as(ARGUMENT_3)); registers this, save.addr(), ARGUMENT_3)
        .u32()
}

// Typed from 004732d0
pub fn tesfile_get_m_grouplist(e: &mut Engine, this: Ptr) -> u32 {
    const M_GROUPLIST: u32 = 0x290;
    let list = this.byte_add(M_GROUPLIST).addr();
    component_list_item(e, list)
}

// Typed from 00473310
pub fn tes_file_start_group(e: &mut Engine, this: Ptr, group_header: Ptr) {
    const M_P_FILE: u32 = 0x10;
    const I_GROUP_OFFSET: u32 = 0x18;
    const ARGUMENT_3: u32 = 0x18;
    if group_header.is_null() {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_3440,
        crate::forms::file_records::tesfile_update_operator_new(
            e,
            crate::word_as(this),
            crate::word_as(group_header)
        )
    );
    let file = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_FILE).addr()));
    if !file.is_null() {
        let group = Ptr::<()>::new(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_32d0,
            crate::forms::components::tesfile_get_m_grouplist(e, crate::word_as(this))
        ));
        component_seek_from_end(e, file, 0);
        let position = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_20a0,
            crate::forms::methods::tesfile_get_offset(e, crate::word_as(file))
        );
        e.mem
            .set_u32(group.byte_add(I_GROUP_OFFSET).addr(), position);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_3110, crate::forms::plugin_loading::easy_write(e, crate::word_as(this), crate::word_as(group.addr()), crate::word_as(ARGUMENT_3)); registers this, group.addr(), ARGUMENT_3);
        component_count_form(e, this);
    }
}

// Typed from 004733a0
pub fn tes_file_end_group(e: &mut Engine, this: Ptr) {
    const M_P_FILE: u32 = 0x10;
    const I_GROUP_OFFSET: u32 = 0x18;
    const LENGTH: u32 = 4;
    const ARGUMENT_3: u32 = 0x18;
    let group = Ptr::<()>::new(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_32d0,
        crate::forms::components::tesfile_get_m_grouplist(e, crate::word_as(this))
    ));
    if group.is_null() {
        return;
    }
    let file = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_FILE).addr()));
    if !file.is_null() {
        component_seek_from_end(e, file, 0);
        let end = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_20a0,
            crate::forms::methods::tesfile_get_offset(e, crate::word_as(file))
        );
        let start = e.mem.u32(group.byte_add(I_GROUP_OFFSET).addr());
        e.mem
            .set_u32(group.byte_add(LENGTH).addr(), end.wrapping_sub(start));
        component_seek(e, file, start);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_3110, crate::forms::plugin_loading::easy_write(e, crate::word_as(this), crate::word_as(group.addr()), crate::word_as(ARGUMENT_3)); registers this, group.addr(), ARGUMENT_3);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_3490,
        crate::forms::components::tesfile_call_member_list_remove_head(e, crate::word_as(this))
    );
}

// Typed from 00473490
pub fn tesfile_call_member_list_remove_head(e: &mut Engine, this: Ptr) {
    const M_GROUPLIST: u32 = 0x290;
    let group = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_32d0,
        crate::forms::components::tesfile_get_m_grouplist(e, crate::word_as(this))
    );
    if group != 0 {
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(this.byte_add(M_GROUPLIST)))
        );
        component_delete(e, group);
    }
}

// Typed from 00473d20
pub fn tesfile_clear_flag_registered(e: &mut Engine, this: Ptr, on: bool) {
    const FLAG_REGISTERED: u32 = 0x20;
    if on {
        component_modify_flags(e, this, FLAG_REGISTERED, 0);
    } else {
        component_modify_flags(e, this, 0, FLAG_REGISTERED);
    }
}

// Typed from 00474500
pub fn ni_t_pointer_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_45d0,
        crate::forms::operations::tesfile_destruct_2(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 00474530
pub fn ni_t_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_46d0,
        crate::forms::operations::tesfile_destruct_3(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 00474560
pub fn tesfile_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const VTABLE_POINTER_MAP_BASE: u32 = 0x0101_a364;
    component_construct_map_base(e, this, VTABLE_POINTER_MAP_BASE, hash_size);
    this
}

// Typed from 00474660
pub fn tesfile_construct_2(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const VTABLE_MAP_BASE: u32 = 0x0101_a384;
    component_construct_map_base(e, this, VTABLE_MAP_BASE, hash_size);
    this
}

// Typed from 004747c0
pub fn ni_t_map_base_pointer_allocator_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_4630,
        crate::forms::lifecycle::tesfile_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 004747f0
pub fn ni_t_map_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_4730,
        crate::forms::lifecycle::tesfile_destruct_2(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 004759a0
pub fn bgsdestructibleobjectform_query_c_num_stages(e: &mut Engine, form: Ptr, index: i32) -> u32 {
    const C_NUM_STAGES: u32 = 4;
    const P_REPLACEMENT_MODEL: u32 = 0x14;
    let component = { let arg0 = form; engine_core::typed_call!(crate::forms::FAMILY, 0x0047_5400, crate::forms::impact_records::bgs_destructible_object_form_get_destruction_form(e, crate::word_as(arg0)); registers arg0) }.ptr::<()>();
    if component.is_null() || (index == (-1)) {
        return 0;
    }
    let data = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, component)
    ));
    if data.is_null() {
        return 0;
    }
    if index < i32::from(e.mem.u8(data.byte_add(C_NUM_STAGES).addr())) {
        let stage = component_stage_at(e, data, u32::from_ne_bytes(index.to_ne_bytes()));
        (Ptr::<()>::new(e.mem.u32(stage.byte_add(P_REPLACEMENT_MODEL).addr()))).addr()
    } else {
        0
    }
}

// Typed from 00476a40
pub fn bgsdestructibleobjectform_get_p_data(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    const P_DATA: u32 = 4;
    const C_NUM_STAGES: u32 = 4;
    let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_DATA).addr()));
    if data.is_null() || (index >= u32::from(e.mem.u8(data.byte_add(C_NUM_STAGES).addr()))) {
        return Ptr::<()>::NULL;
    }
    component_stage_at(e, data, index)
}

// Typed from 0047a110
pub fn object_set(e: &mut Engine, this: Ptr, key: u32, value: Ptr) {
    let slot = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0087_7a30,
        engine_core::typed::leaf::array_element(e, this, key)
    );
    let word = e.mem.u32(value.addr());
    e.mem.set_u32(slot, word);
}

// Typed from 0047a2b0
pub fn bgs_message_icon_copy_component(e: &mut Engine, this: Ptr, other: Ptr) {
    let cast = component_cast_to_message_icon(e, other);
    if cast == 0 {
        return;
    }
    let name = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0047_a300,
        crate::dispatch::forward::bgsmessageicon_forward_to_member(
            e,
            crate::word_as(Ptr::<()>::new(cast))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0047_a380,
        crate::dispatch::forward::forward_to_member_4(
            e,
            crate::word_as(this),
            crate::word_as(name)
        )
    );
}

// Typed from 0047a320
pub fn bgs_message_icon_compare_component(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let cast = component_cast_to_message_icon(e, other);
    if cast == 0 {
        return true;
    }
    let theirs = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0047_a300,
        crate::dispatch::forward::bgsmessageicon_forward_to_member(
            e,
            crate::word_as(Ptr::<()>::new(cast))
        )
    );
    let ours = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0047_a300,
        crate::dispatch::forward::bgsmessageicon_forward_to_member(e, crate::word_as(this))
    );
    e.call(0x0040_4dc0, &args![ours, theirs]).u32() != 0
}

// Typed from 0047aab0
#[allow(clippy::too_many_arguments)]
pub fn bgsopencloseform_invoke_sequence_activate(
    e: &mut Engine,
    _unused_this: Ptr,
    sequence: u32,
    first: u8,
    second: u8,
    weight: f32,
    time: f32,
    word: u32,
) {
    e.call(
        0x00a3_4f20,
        &args![
            sequence,
            u32::from(first),
            u32::from(second),
            engine_core::x87::x87_quiet_bits(weight.to_bits()),
            engine_core::x87::x87_quiet_bits(time.to_bits()),
            word,
            0u32
        ],
    );
}

// Typed from 0047b5d0
pub fn bgs_pickup_putdown_sounds_copy_component(e: &mut Engine, this: Ptr, other: Ptr) {
    let source = component_cast_component(e, other);
    if source == 0 {
        return;
    }
    let pickup = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, source)
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
            e,
            crate::word_as(this),
            crate::word_as(pickup)
        )
    );
    let putdown = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, source)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_3550,
        crate::cell_refs::extra_list::set_next(e, crate::word_as(this), crate::word_as(putdown))
    );
}

// Typed from 0047b630
pub fn bgs_pickup_putdown_sounds_compare_component(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let source = component_cast_component(e, other);
    if source == 0 {
        return true;
    }
    let mine = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    );
    if mine
        != (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, source)
        ))
    {
        return true;
    }
    let mine = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    );
    mine != (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, source)
    ))
}

// Typed from 0047b9d0
pub fn bgs_repair_item_list_copy_component(e: &mut Engine, this: Ptr, other: Ptr) {
    let source = component_cast_component_2(e, other);
    if source != 0 {
        let list = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, source)
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006e_cd40,
            crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                e,
                crate::word_as(this),
                crate::word_as(list)
            )
        );
    }
}

// Typed from 0047ba20
pub fn bgs_repair_item_list_compare_component(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let source = component_cast_component_2(e, other);
    if source == 0 {
        return true;
    }
    let theirs = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, source)
    );
    theirs
        != (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, this)
        ))
}

// Typed from 00481010
pub fn tes_biped_model_form_get_world_tes_model(e: &mut Engine, form: u32, reference: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_BIPED_MODEL_FORM: u32 = 0x0118_3978;
    const FIELD_4C: u32 = 0x4c;
    const LIMIT: u32 = 0x2a;
    let biped = engine_core::typed_call!(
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
    );
    if biped == 0 {
        return 0;
    }
    if reference == 0 {
        return biped + FIELD_4C;
    }
    let owner = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7790,
        crate::cell_refs::refr_ownership::owner(e, crate::word_as(reference))
    );
    let mut sex = 0u32;
    if (owner != 0) && (engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(owner)); registers owner).u32() == LIMIT) {
        sex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x005f_0cc0, crate::forms::actor_base::get_sex(e, crate::word_as(owner)))).u32();
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_1110,
        crate::forms::components::tes_biped_model_form_get_world_tes_model_ov2(
            e,
            crate::word_as(Ptr::<()>::new(biped)),
            crate::word_as(sex)
        )
    )
}

// Typed from 00481110
pub fn tes_biped_model_form_get_world_tes_model_ov2(e: &mut Engine, this: Ptr, sex: u32) -> u32 {
    const STEP: u32 = 5;
    const STEP_2: u32 = 0x4c;
    let mut sex = sex;
    let model = this
        .addr()
        .wrapping_add(sex.wrapping_shl(STEP))
        .wrapping_add(STEP_2);
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(model))
    ) == 0)
        && (sex == 1)
    {
        sex = 0;
    }
    this.addr()
        .wrapping_add(sex.wrapping_shl(STEP))
        .wrapping_add(STEP_2)
}

// Typed from 00481150
pub fn tes_biped_model_form_get_biped_tes_model_ov2(e: &mut Engine, this: Ptr, sex: u32) -> u32 {
    const STEP: u32 = 5;
    const STEP_2: u32 = 0xc;
    let mut sex = sex;
    let model = this
        .addr()
        .wrapping_add(sex.wrapping_shl(STEP))
        .wrapping_add(STEP_2);
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(model))
    ) == 0)
        && (sex == 1)
    {
        sex = 0;
    }
    this.addr()
        .wrapping_add(sex.wrapping_shl(STEP))
        .wrapping_add(STEP_2)
}

// Typed from 00481470
pub fn tescontainer_test_extra_is_default(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const P_OBJ: u32 = 4;
    const P_ITEM_EXTRA: u32 = 8;
    if other.is_null() {
        return true;
    }
    if e.mem.i32(this.addr()) != e.mem.i32(other.addr()) {
        return true;
    }
    if e.mem.u32(this.byte_add(P_OBJ).addr()) != e.mem.u32(other.byte_add(P_OBJ).addr()) {
        return true;
    }
    let mine = e.mem.u32(this.byte_add(P_ITEM_EXTRA).addr());
    if ((mine != 0)
        && (!engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_e9c0,
            crate::forms::inventory_updates::get_offset_2(e, crate::word_as(mine))
        )))
        && (e.mem.u32(other.byte_add(P_ITEM_EXTRA).addr()) == 0)
    {
        return true;
    }
    if e.mem.u32(this.byte_add(P_ITEM_EXTRA).addr()) == 0 {
        let theirs = e.mem.u32(other.byte_add(P_ITEM_EXTRA).addr());
        if (theirs != 0)
            && (!engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0040_e9c0,
                crate::forms::inventory_updates::get_offset_2(e, crate::word_as(theirs))
            ))
        {
            return true;
        }
    }
    let mine = e.mem.u32(this.byte_add(P_ITEM_EXTRA).addr());
    if mine != 0 {
        let theirs = e.mem.u32(other.byte_add(P_ITEM_EXTRA).addr());
        if (theirs != 0)
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0040_e920,
                crate::forms::inventory_updates::get_offset(
                    e,
                    crate::word_as(mine),
                    crate::word_as(theirs)
                )
            )
        {
            return true;
        }
    }
    false
}

// Typed from 00482e90
pub fn tes_description_get_description(e: &mut Engine, this: Ptr, form: Ptr, chunk: u32) -> Ptr {
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const CAST_FROM: u32 = 0x0118_38f8;
    const CAST_TO: u32 = 0x0118_3028;
    const DESCRIPTION_TEXT: u32 = 0x011c_5498;
    const EMPTY_STRING: u32 = 0x0101_1584;
    let handler = Ptr::<()>::new(e.mem.u32(DATA_HANDLER));
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_2f20,
        crate::forms::fields::tesdescription_read_u8_at_620(e, crate::word_as(handler))
    ) == 0
    {
        let mut source = form;
        if source.is_null() {
            source = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(this),
                    0u32,
                    crate::word_as(CAST_FROM),
                    crate::word_as(CAST_TO),
                    0u32
                )
            ))
            .ptr::<()>();
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_2f40,
            crate::forms::record_loaders::load_description(e, this, source, chunk)
        );
    }
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, DESCRIPTION_TEXT)
    )) != 0
    {
        Ptr::<()>::new(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, DESCRIPTION_TEXT)
        ))
    } else {
        Ptr::<()>::new(EMPTY_STRING)
    }
}

// Typed from 00487570
pub fn tes_image_space_modifiable_form_copy_component(e: &mut Engine, this: Ptr, other: Ptr) {
    let source = component_cast_modifiable_form(e, other);
    if source == 0 {
        return;
    }
    let modifier = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, source)
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
            e,
            crate::word_as(this),
            crate::word_as(modifier)
        )
    );
}

// Typed from 004875c0
pub fn tes_image_space_modifiable_form_compare_component(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
) -> bool {
    let source = component_cast_modifiable_form(e, other);
    if source == 0 {
        return true;
    }
    let own = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    );
    own != (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, source)
    ))
}

// Typed from 00489190
pub fn tes_model_get_distant_model_name_ov2(e: &mut Engine, buffer: u32, form: u32) {
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const TES_MODEL_TYPE: u32 = 0x0118_31e8;
    if form != 0 {
        let model = component_checked_cast(e, form, TES_FORM_TYPE, TES_MODEL_TYPE);
        if model != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_9120,
                crate::forms::record_streams::tes_model_get_distant_model_name(
                    e,
                    crate::word_as(Ptr::<()>::new(model)),
                    crate::word_as(buffer)
                )
            );
        }
    }
}

// Typed from 004891d0
pub fn tes_model_save(e: &mut Engine, this: Ptr, model_chunk: u32, texture_chunk: u32) {
    const FIELD_C: u32 = 0xc;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(this))
    ) == 0
    {
        return;
    }
    if model_chunk != 0 {
        let size = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(this))
        )
        .wrapping_add(1);
        let name = component_model_name(e, this.addr());
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_56f0,
            crate::forms::tesform::add_chunk_array(
                e,
                crate::word_as(model_chunk),
                crate::word_as(name),
                crate::word_as(size)
            )
        );
    }
    if texture_chunk != 0 {
        let name = component_model_name(e, this.addr());
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_0600,
            crate::ai::process_lists::print_lists(
                e,
                crate::word_as(this.addr() + FIELD_C),
                crate::word_as(texture_chunk),
                crate::word_as(name)
            )
        );
    }
}

// Typed from 004893e0
pub fn tes_model_load_model_texture_chunk(e: &mut Engine, model: u32, file: u32) {
    const TES_MODEL_TYPE: u32 = 0x0118_31e8;
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const FIELD_C: u32 = 0xc;
    if (model == 0) || (file == 0) {
        return;
    }
    let name = component_model_name(e, model);
    let form = component_checked_cast(e, model, TES_MODEL_TYPE, TES_FORM_TYPE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9940,
        crate::forms::models::load_textures(e, Ptr::new(model + FIELD_C), file, form, name)
    );
}

// Typed from 00489430
pub fn tes_model_copy_component(e: &mut Engine, this: Ptr, other: u32) {
    const BASE_FORM_COMPONENT_TYPE: u32 = 0x0118_3040;
    const TES_MODEL_TYPE: u32 = 0x0118_31e8;
    const SLOT: u32 = 0x18;
    let model = component_checked_cast(e, other, BASE_FORM_COMPONENT_TYPE, TES_MODEL_TYPE);
    if model == 0 {
        return;
    }
    let name = component_model_name(e, model);
    e.vcall(this.addr(), SLOT, &args![name]);
}

// Typed from 00489620
pub fn tesmodel_clear(e: &mut Engine, this: Ptr) -> bool {
    const P_TEXTURE_OFFSET_ARRAY: u32 = 4;
    let mut freed = false;
    if e.mem.u32(this.byte_add(P_TEXTURE_OFFSET_ARRAY).addr()) != 0 {
        let array = e.mem.u32(this.byte_add(P_TEXTURE_OFFSET_ARRAY).addr());
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(array))
        );
        e.mem
            .set_u32(this.byte_add(P_TEXTURE_OFFSET_ARRAY).addr(), 0);
        freed = true;
    }
    e.mem.set_u8(this.addr(), 0);
    freed
}

// Typed from 0048b310
pub fn tes_model_texture_swap_has_texture_swap(e: &mut Engine, form: u32, which: u32) -> bool {
    const RECORD: u32 = 0x0118_3028;
    const RECORD_2: u32 = 0x0118_31c4;
    let mut model = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_1010,
        crate::forms::components::tes_biped_model_form_get_world_tes_model(
            e,
            crate::word_as(form),
            crate::word_as(which)
        )
    );
    if model == 0 {
        model = engine_core::typed_call!(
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
    }
    if model == 0 {
        return false;
    }
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(model))
    );
    !(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0082_56d0,
        engine_core::typed::leaf::both_words_zero(e, list)
    ))
}

// Typed from 0048b610
pub fn tes_produce_form_copy_component(e: &mut Engine, this: Ptr, other: u32) {
    const PRODUCE_CHANCE: u32 = 8;
    let source = component_as_produce_form(e, other);
    if source == 0 {
        return;
    }
    let ingredient = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, source)
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
            e,
            crate::word_as(this),
            crate::word_as(ingredient)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_b670,
        crate::forms::methods::tesproduceform_invoke_memcpy(
            e,
            crate::word_as(this),
            crate::word_as(source + PRODUCE_CHANCE)
        )
    );
}

// Typed from 0048b6a0
pub fn tes_produce_form_compare_component(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const PRODUCE_CHANCE: u32 = 8;
    const ARGUMENT: u32 = 4;
    let source = component_as_produce_form(e, other);
    if source == 0 {
        return true;
    }
    let mine = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    );
    let theirs = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, source)
    );
    if mine != theirs {
        return true;
    }
    (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(this.addr() + PRODUCE_CHANCE),
            crate::word_as(source + PRODUCE_CHANCE),
            crate::word_as(ARGUMENT)
        )
    ))
    .u32())
        != 0
}

// Typed from 0048e7f0
pub fn tes_value_form_copy_component(e: &mut Engine, this: Ptr, other: u32) {
    let source = component_as_value_form(e, other);
    if source == 0 {
        return;
    }
    let value = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, source)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e960,
        crate::forms::methods::tesvalueform_update_rt_cast(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    );
}

// Typed from 0048e840
pub fn tes_value_form_compare_component(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let source = component_as_value_form(e, other);
    if source == 0 {
        return true;
    }
    let mine = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, this)
    );
    mine != (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, source)
    ))
}

// Typed from 0048e9b0
pub fn tes_value_form_get_save_size(_e: &mut Engine, _this: Ptr, flags: u32) -> u16 {
    const MASK: u32 = 2;
    const STEP: u16 = 4;
    let mut size = 0u16;
    if (flags & MASK) != 0 {
        size = size.wrapping_add(STEP);
    }
    size
}

// Typed from 004937a0
pub fn get_shift(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const SHIFT: u32 = 4;
    const FIELD_14: u32 = 0x14;
    let element = (index << SHIFT).wrapping_add(e.mem.u32(this.addr() + FIELD_14));
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, element)
    )
}

// Typed from 004a7ca0
pub fn bgs_scene_info_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_7cd0,
        crate::forms::fields::bgssceneinfo_write_bgs_scene_info_vtable(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags);
    this
}

// Typed from 004a9100
pub fn bgssceneinfo_query_setting_actor_memory_budget(e: &mut Engine) -> u32 {
    const SETTING_ACTOR_MEMORY_BUDGET: u32 = 0x011c_59e0;
    component_setting_value(e, SETTING_ACTOR_MEMORY_BUDGET)
}

// Typed from 004a9630
pub fn ni_t_map_ni_texture_p_tex_user_data_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004a_9850,
        crate::scene::string_maps::texture_map_destruct(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags);
    this
}

// Typed from 004a9660
pub fn ni_t_map_tes_object_cell_p_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_9970,
        crate::forms::lifecycle::bgssceneinfo_destruct(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags);
    this
}

// Typed from 004a9a00
pub fn ni_t_map_base_ni_texture_p_tex_user_data_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004a_98b0,
        crate::scene::string_maps::texture_map_base_destruct(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags);
    this
}

// Typed from 004a9a30
pub fn ni_t_map_base_tes_object_cell_p_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004a_99d0,
        crate::scene::string_maps::cell_map_base_destruct(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags);
    this
}

// Typed from 004a9c20
pub fn ni_t_map_ni_texture_p_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_9cc0,
        crate::forms::operations::bgssceneinfo_destruct(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags);
    this
}

// Typed from 004a9d50
pub fn ni_t_map_base_ni_texture_p_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_9d20,
        crate::forms::lifecycle::bgssceneinfo_destruct_2(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags);
    this
}

// Typed from 004a9db0
pub fn bs_simple_array_scene_info_data_struct_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_9de0,
        crate::forms::lifecycle::bgssceneinfo_destruct_3(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags);
    this
}

// Typed from 004a9ec0
pub fn ni_t_map_tes_actor_base_p_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_9f60,
        crate::forms::operations::bgssceneinfo_destruct_2(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags);
    this
}

// Typed from 004a9fc0
pub fn bgssceneinfo_destruct(e: &mut Engine, this: Ptr) {
    const ACTOR_FLAG_MAP_BASE_VTABLE: u32 = 0x0101_ede0;
    component_destroy_map_base(e, this, ACTOR_FLAG_MAP_BASE_VTABLE);
}

// Typed from 004a9ff0
pub fn ni_t_map_base_tes_actor_base_p_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_9fc0,
        crate::forms::components::bgssceneinfo_destruct(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags);
    this
}

// Typed from 004aa050
pub fn ni_t_map_int_int_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_a0f0,
        crate::forms::operations::bgssceneinfo_destruct_3(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags);
    this
}

// Typed from 004aa150
pub fn bgssceneinfo_destruct_2(e: &mut Engine, this: Ptr) {
    const INT_MAP_BASE_VTABLE: u32 = 0x0101_ee20;
    component_destroy_map_base(e, this, INT_MAP_BASE_VTABLE);
}

// Typed from 004aa180
pub fn ni_t_map_base_int_int_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_a150,
        crate::forms::components::bgssceneinfo_destruct_2(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags);
    this
}

// Typed from 004aa1e0
pub fn ni_t_map_shadow_scene_light_p_int_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_a280,
        crate::forms::operations::bgssceneinfo_destruct_4(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags);
    this
}

// Typed from 004aa2e0
pub fn bgssceneinfo_destruct_3(e: &mut Engine, this: Ptr) {
    const LIGHT_INT_MAP_BASE_VTABLE: u32 = 0x0101_ee60;
    component_destroy_map_base(e, this, LIGHT_INT_MAP_BASE_VTABLE);
}

// Typed from 004aa310
pub fn ni_t_map_base_shadow_scene_light_p_int_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_a2e0,
        crate::forms::components::bgssceneinfo_destruct_3(e, crate::word_as(this))
    );
    component_delete_if_flagged(e, this, flags);
    this
}

// Typed from 004b6740
pub fn globalfunc_update_is_of_class(e: &mut Engine, object: Ptr, context: Ptr) {
    const FIELD_18: u32 = 0x18;
    const IS_OF_CLASS_KEY: u32 = 0x0126_817c;
    const MASK: u32 = 2;
    const IS_OF_CLASS_KEY_2: u32 = 0x011f_9140;
    const ARROW_NAME: u32 = 0x0102_031c;
    const FIELD_C: u32 = 0xc;
    let flags = e.mem.u32(context.addr() + FIELD_18);
    if ((flags & 1) != 0)
        && engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(IS_OF_CLASS_KEY),
                crate::word_as(object)
            )
        )
    {
        return;
    }
    if ((e.mem.u32(context.addr() + FIELD_18)) & MASK) != 0 {
        let inner = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, object)
        );
        if engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(IS_OF_CLASS_KEY_2),
                crate::word_as(inner)
            )
        ) {
            return;
        }
    }
    if (((e.mem.u32(context.addr() + FIELD_18)) & MASK) != 0)
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, object)
        )) != 0)
    {
        let inner = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, object)
        );
        if component_name_of(e, Ptr::<()>::new(inner)) != 0 {
            let inner = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_ddc0,
                engine_core::typed::leaf::word_at_8(e, object)
            );
            let name = component_name_of(e, Ptr::<()>::new(inner));
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_8b20,
                crate::dispatch::forward::forward_strcmp(
                    e,
                    crate::word_as(name),
                    crate::word_as(ARROW_NAME)
                )
            ))
            .u32()
                == 0
            {
                return;
            }
        }
    }
    let count = e.mem.u32(context.addr() + FIELD_C);
    e.mem
        .set_u32(context.addr() + FIELD_C, count.wrapping_add(1));
}

// Typed from 004bc240
pub fn query_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_1C: u32 = 0x1c;
    let entry = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0087_7a30,
        engine_core::typed::leaf::array_element(e, this.addr() + FIELD_1C, 0)
    );
    let element = e.mem.u32(entry);
    if element == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0055_85e0,
        crate::scene::frame::held_at_8(e, crate::word_as(element))
    )
}

// Typed from 004ce340
#[allow(clippy::too_many_arguments)]
pub fn inventorychanges_query(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    target: u32,
    set_owner: u8,
    flag_b: u8,
    strip_owner: u8,
    quiet: u8,
    filter: i32,
    mode: i32,
) -> f32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004c_e380,
        crate::forms::inventorychanges::fn_004ce380(
            e,
            crate::word_as(this),
            crate::word_as(actor),
            crate::word_as(target),
            crate::word_as(set_owner),
            crate::word_as(flag_b),
            crate::word_as(strip_owner),
            crate::word_as(quiet),
            crate::word_as(filter),
            crate::word_as(u32::from_ne_bytes(mode.to_ne_bytes()))
        )
    )
}

// Typed from 004d61b0
#[allow(clippy::too_many_arguments)]
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    module: u32,
    word: u32,
    root: u32,
    title: u32,
    left: u32,
    top: u32,
    width: u32,
    height: u32,
) -> Ptr {
    const FIELD_18: u32 = 0x18;
    const ARGUMENT: u32 = 0x25;
    const FIELD_4: u32 = 4;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_8fa0,
        crate::forms::operations::construct_3(
            e,
            crate::word_as(Ptr::<()>::new(base + FIELD_18)),
            crate::word_as(ARGUMENT)
        )
    );
    e.mem.set_u32(base, module);
    e.mem.set_u32(base + FIELD_4, word);
    e.mem.set_u32(base + FIELD_28, root);
    let length = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(title))
    );
    let copy = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(length.wrapping_add(1)))
    )
    .addr();
    e.mem.set_u32(base + FIELD_2C, copy);
    let source = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(title)); words title; unused 0u32);
    let destination = e.mem.u32(base + FIELD_2C);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_46f0,
        crate::dispatch::forward::effectitem_forward_2(
            e,
            crate::word_as(destination),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_6340,
        crate::forms::file_records::init_common_controls_ex_update_init_common_controls_ex(
            e,
            crate::word_as(this),
            crate::word_as(left),
            crate::word_as(top),
            crate::word_as(width),
            crate::word_as(height)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_6490,
        crate::forms::lifecycle::image_list_load_image_a_update_image_list_load_image_a(
            e,
            crate::word_as(this)
        )
    );
    if root != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004d_64c0,
            crate::forms::file_records::tvm_setimagelist_update_item_text(
                e,
                crate::word_as(this),
                crate::word_as(root),
                crate::word_as(0u32)
            )
        );
    }
    this
}

// Typed from 004d7490
pub fn tvm_deleteitem_invoke_offset(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const TVM_DELETEITEM: u32 = 0x1101;
    const TVI_ROOT: u32 = 0xffff_0000;
    let tree = e.mem.u32(this.addr() + FIELD_C);
    component_send_message(e, tree, TVM_DELETEITEM, 0, TVI_ROOT);
}

// Typed from 004eddb0
pub fn destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004e_dc60,
            crate::scene::unplaced_a_004::texture_type_array_destruct(e, crate::word_as(this))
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

// Typed from 004edde0
pub fn destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004e_bb30,
            crate::dispatch::forward::teswater_forward_effect_param_first_member_destruct(
                e,
                crate::word_as(this)
            )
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

// Typed from 004ede10
pub fn destruct_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004e_dcc0,
            crate::scene::unplaced_a_004::filter_mode_array_destruct(e, crate::word_as(this))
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

// Typed from 004ede40
pub fn destruct_4(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004e_bb50,
            crate::dispatch::forward::teswater_forward_effect_param_second_member_destruct(
                e,
                crate::word_as(this)
            )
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

// Typed from 004edf70
pub fn construct_2(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const TEXTURE_TYPE_ARRAY_VTABLE: u32 = 0x0102_32b4;
    component_array_constructor(e, TEXTURE_TYPE_ARRAY_VTABLE, this, max_size, grow_by)
}

// Typed from 004edfe0
pub fn construct_3(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const FILTER_MODE_ARRAY_VTABLE: u32 = 0x0102_32c4;
    component_array_constructor(e, FILTER_MODE_ARRAY_VTABLE, this, max_size, grow_by)
}

// Typed from 004f90a0
pub fn bgs_addon_node_copy(e: &mut Engine, this: Ptr, form: Ptr) {
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const FIELD_58: u32 = 0x58;
    const ARGUMENT: u32 = 4;
    let source = component_cast_to_addon_node(e, form);
    if source.is_null() {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
    let index = e.mem.u32(source.addr() + FIELD_50);
    e.mem.set_u32(this.addr() + FIELD_50, index);
    let sound = e.mem.u32(source.addr() + FIELD_54);
    e.mem.set_u32(this.addr() + FIELD_54, sound);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(this.addr() + FIELD_58),
            crate::word_as(source.addr() + FIELD_58),
            crate::word_as(ARGUMENT)
        )
    );
}

// Typed from 004f9110
pub fn bgs_addon_node_compare(e: &mut Engine, this: Ptr, form: Ptr) -> bool {
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const FIELD_58: u32 = 0x58;
    const ARGUMENT: u32 = 4;
    let other = component_cast_to_addon_node(e, form);
    if other.is_null() {
        return true;
    }
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ) != 0)
    {
        return true;
    }
    if (e.mem.u32(this.addr() + FIELD_50)) != (e.mem.u32(other.addr() + FIELD_50)) {
        return true;
    }
    if (e.mem.u32(this.addr() + FIELD_54)) != (e.mem.u32(other.addr() + FIELD_54)) {
        return true;
    }
    (engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(this.addr() + FIELD_58),
            crate::word_as(other.addr() + FIELD_58),
            crate::word_as(ARGUMENT)
        )
    )) != 0
}

// Typed from 004fecf0
pub fn bgstalkingactivator_invoke_activator_copy(e: &mut Engine, this: Ptr, other: Ptr) {
    let source = component_cast_talking_activator(e, other);
    if source == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_1120,
        crate::forms::file_records::tes_object_acti_invoke_form(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    );
    let voice = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0091_85e0,
        crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_ebf0,
        crate::forms::fields::bgstalkingactivator_write_u32_at_94(
            e,
            crate::word_as(this),
            crate::word_as(voice)
        )
    );
}

// Typed from 004fed50
pub fn bgstalkingactivator_test_activator_differs(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let source = component_cast_talking_activator(e, other);
    if source == 0 {
        return true;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_11e0,
        crate::forms::run_005110e0::fn_005111e0(e, crate::word_as(this), crate::word_as(other))
    ) {
        return true;
    }
    let mine = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0091_85e0,
        crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(this))
    );
    mine != engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0091_85e0,
        crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(source))
    )
}

// Typed from 004ff070
pub fn bgs_talking_activator_add_mobile_object_extra(
    e: &mut Engine,
    this: Ptr,
    reference: Ptr,
) -> u32 {
    const SLOT: u32 = 0x48;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_C: u32 = 0xc;
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_e060,
        crate::extra_data::more_setters::set_talking_actor(
            e,
            crate::word_as(list),
            crate::word_as(this),
            crate::word_as(reference)
        )
    );
    e.vcall(reference.addr(), SLOT, &args![RECORD]);
    if component_talking_actor_extra(e, reference) == 0 {
        return 0;
    }
    let extra = component_talking_actor_extra(e, reference);
    e.mem.u32(extra + FIELD_C)
}

// Typed from 00501a30
pub fn bgs_terminal_get_raw_difficulty(e: &mut Engine, this: Ptr, reference: u32) -> i32 {
    const C_DIFFICULTY: u32 = 0xa4;
    let mut level = -1;
    if reference != 0 {
        let extra = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        );
        level = i8::from_ne_bytes(
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_c060,
                crate::extra_data::cell_data::lock_override(e, crate::word_as(extra))
            )
            .to_ne_bytes(),
        );
    }
    if level < 0 {
        level = i8::from_ne_bytes(e.mem.u8(this.byte_add(C_DIFFICULTY).addr()).to_ne_bytes());
    }
    i32::from(level)
}

// Typed from 005039f0
pub fn tesammo_query_offset(e: &mut Engine, this: Ptr, flags: u32) -> u16 {
    const FIELD_78: u32 = 0x78;
    let mut size: u16 = 0;
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4bf0,
        crate::forms::tesform::flags_save_size(e, crate::word_as(this), crate::word_as(flags))
    );
    size = size.wrapping_add(form);
    let value = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e9b0,
        crate::forms::components::tes_value_form_get_save_size(
            e,
            crate::word_as(this.addr() + FIELD_78),
            crate::word_as(flags)
        )
    );
    size.wrapping_add(value)
}

// Typed from 00504340
pub fn tescasinochips_invoke_form_copy_all_components(e: &mut Engine, this: Ptr, other: Ptr) {
    const FIELD_94: u32 = 0x94;
    let source = component_cast_casino_chips(e, other);
    if source == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
    let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(source)); registers source).u32();
    e.call(0x004f_15a0, &args![this, form_type]);
    let text = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, source + FIELD_94)
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this.addr() + FIELD_94),
            crate::word_as(text),
            crate::word_as(0u32)
        )
    );
}

// Typed from 005043b0
pub fn tescasinochips_test_form_compare_all_components(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
) -> bool {
    const FIELD_94: u32 = 0x94;
    let source = component_cast_casino_chips(e, other);
    if source == 0 {
        return true;
    }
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
    (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0050_1c90, crate::forms::methods::query(e, crate::word_as(this.addr() + FIELD_94), crate::word_as(source + FIELD_94), 1u8); words this.addr() + FIELD_94, source + FIELD_94, 1u32))
    .u32())
        != 0
}

// Typed from 005085b0
pub fn tes_flora_init_item(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0xc;
    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_13e0, crate::dispatch::form_words::flag_8(e, crate::word_as(this)); registers this).u8() != 0 {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_0770,
        crate::forms::component_queries::tes_object_acti_init_item(e, crate::word_as(this))
    );
    let form = component_component(this.addr(), 0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_b720,
        crate::forms::inventory_updates::tes_produce_form_init_item(
            e,
            crate::word_as(this.addr().wrapping_sub(STEP)),
            crate::word_as(form)
        )
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 00508990
pub fn tesflora_invoke_form_copy_all_components(e: &mut Engine, this: Ptr, other: Ptr) {
    if component_cast_flora(e, other) == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(other))
    );
}

// Typed from 00508d90
pub fn get_step(e: &mut Engine, this: Ptr, index: u32) -> u8 {
    const STEP: u32 = 8;
    e.mem.u8(this.addr().wrapping_add(index).wrapping_add(STEP))
}

// Typed from 00509540
pub fn tesfurniture_test_compare_all_components(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_FURNITURE: u32 = 0x0118_a220;
    const I_FURN_FLAGS: u32 = 0x90;
    const FIELD_90: u32 = 0x90;
    let furniture =
        component_cast_between_types(e, other.addr(), TYPE_TES_FORM, TYPE_TES_FURNITURE);
    if furniture == 0 {
        return true;
    }
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(furniture)
        )
    ) != 0)
    {
        return true;
    }
    e.mem.u32(this.byte_add(I_FURN_FLAGS).addr()) != e.mem.u32(furniture + FIELD_90)
}

// Typed from 00509b60
pub fn clear(e: &mut Engine, this: Ptr, value: u8) {
    component_set_flag_64(e, this, value, 1);
}

// Typed from 00509bd0
pub fn clear_2(e: &mut Engine, this: Ptr, value: u8) {
    const ARGUMENT: u8 = 2;
    component_set_flag_64(e, this, value, ARGUMENT);
}

// Typed from 00509c40
pub fn clear_3(e: &mut Engine, this: Ptr, value: u8) {
    const ARGUMENT: u8 = 4;
    component_set_flag_64(e, this, value, ARGUMENT);
}

// Typed from 0050ad90
pub fn query_lev_creature_static(e: &mut Engine, _this: Ptr) -> u32 {
    const LEV_CREATURE_STATIC: u32 = 0x011c_8e1c;
    component_static_word(e, LEV_CREATURE_STATIC)
}

// Typed from 0050b2e0
pub fn invoke_record(e: &mut Engine, this: Ptr, other: u32) {
    const RECORD: u32 = 0x0118_9c10;
    component_copy_if_cast(e, this, other, RECORD);
}

// Typed from 0050b370
pub fn query_lev_item_static(e: &mut Engine, _this: Ptr) -> u32 {
    const LEV_ITEM_STATIC: u32 = 0x011c_8ed4;
    component_static_word(e, LEV_ITEM_STATIC)
}

// Typed from 0050b800
pub fn invoke_record_2(e: &mut Engine, this: Ptr, other: u32) {
    const RECORD: u32 = 0x0118_6f7c;
    component_copy_if_cast(e, this, other, RECORD);
}

// Typed from 0050b8d0
pub fn query_lev_spell_static(e: &mut Engine, _this: Ptr) -> u32 {
    const LEV_SPELL_STATIC: u32 = 0x011c_8f00;
    component_static_word(e, LEV_SPELL_STATIC)
}

// Typed from 0050bcd0
pub fn invoke_record_3(e: &mut Engine, this: Ptr, other: u32) {
    const RECORD: u32 = 0x0118_7818;
    component_copy_if_cast(e, this, other, RECORD);
}

// Typed from 0050c630
pub fn update_argument(e: &mut Engine, this: Ptr, value: f32) {
    const ARGUMENT: u32 = 0xf0;
    component_set_float_then_update(e, this, ARGUMENT, value);
}

// Typed from 0050c660
pub fn update_argument_2(e: &mut Engine, this: Ptr, value: f32) {
    const ARGUMENT: u32 = 0xf4;
    component_set_float_then_update(e, this, ARGUMENT, value);
}

// Typed from 0050c690
pub fn update_argument_3(e: &mut Engine, this: Ptr, value: f32) {
    const ARGUMENT: u32 = 0xf8;
    component_set_float_then_update(e, this, ARGUMENT, value);
}

// Typed from 0050e4f0
pub fn query_step(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    const STEP: u32 = 0x8c;
    let mut size: u16 = 0;
    size = size.wrapping_add(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4bf0,
        crate::forms::tesform::flags_save_size(e, crate::word_as(this), crate::word_as(argument))
    ));
    let component = this.addr().wrapping_add(STEP);
    size.wrapping_add(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e9b0,
        crate::forms::components::tes_value_form_get_save_size(
            e,
            crate::word_as(component),
            crate::word_as(argument)
        )
    ))
}

// Typed from 00511d70
pub fn tes_object_anio_update_copy_all_components(e: &mut Engine, this: Ptr, source: u32) {
    const FIELD_38: u32 = 0x38;
    let other = component_cast_to_anio(e, source);
    if other == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
    let value = e.mem.u32(other + FIELD_38);
    e.mem.set_u32(this.addr() + FIELD_38, value);
}

// Typed from 00511dc0
pub fn tes_object_anio_test_compare_all_components(e: &mut Engine, this: Ptr, form: u32) -> bool {
    const FIELD_38: u32 = 0x38;
    let other = component_cast_to_anio(e, form);
    if other == 0 {
        return true;
    }
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ) != 0)
    {
        return true;
    }
    (e.mem.u32(this.addr() + FIELD_38)) != e.mem.u32(other + FIELD_38)
}

// Typed from 00514470
pub fn query_step_2(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    const STEP: u32 = 0x58;
    let mut size: u16 = 0;
    size = size.wrapping_add(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4bf0,
        crate::forms::tesform::flags_save_size(e, crate::word_as(this), crate::word_as(argument))
    ));
    let component = this.addr().wrapping_add(STEP);
    size.wrapping_add(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e9b0,
        crate::forms::components::tes_value_form_get_save_size(
            e,
            crate::word_as(component),
            crate::word_as(argument)
        )
    ))
}

// Typed from 00514ed0
pub fn tesobjectbook_update_copy_all_components(e: &mut Engine, this: Ptr, other: u32) {
    const FIELD_C0: u32 = 0xc0;
    let source = component_as_book(e, other);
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
        0x0051_4f30,
        crate::forms::fields::tesobjectbook_member_address_at_c0(
            e,
            crate::word_as(Ptr::<()>::new(source))
        )
    );
    let word = e.mem.u16(data);
    e.mem.set_u16(this.addr() + FIELD_C0, word);
}

// Typed from 00514f50
pub fn tesobjectbook_test_compare_all_components(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const FIELD_C0: u32 = 0xc0;
    const ARGUMENT: u32 = 2;
    let source = component_as_book(e, other);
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
    let data = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_4f30,
        crate::forms::fields::tesobjectbook_member_address_at_c0(
            e,
            crate::word_as(Ptr::<()>::new(source))
        )
    );
    (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(this.addr() + FIELD_C0),
            crate::word_as(data),
            crate::word_as(ARGUMENT)
        )
    ))
    .u32())
        != 0
}

// Typed from 00515220
pub fn query_step_3(e: &mut Engine, this: Ptr, flags: u32) -> u16 {
    const STEP: u32 = 0x84;
    const MASK: u32 = 0x20;
    let mut size: u16 = 0;
    size = size.wrapping_add(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4bf0,
        crate::forms::tesform::flags_save_size(e, crate::word_as(this), crate::word_as(flags))
    ));
    let component = this.addr().wrapping_add(STEP);
    size = size.wrapping_add(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e9b0,
        crate::forms::components::tes_value_form_get_save_size(
            e,
            crate::word_as(component),
            crate::word_as(flags)
        )
    ));
    if (flags & MASK) != 0 {
        size = size.wrapping_add(1);
    }
    size
}

// Typed from 00515fb0
pub fn tes_object_clot_invoke_copy_all_components(e: &mut Engine, this: Ptr, source: u32) {
    if component_cast_to_clot(e, source) != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_51b0,
            crate::forms::tesform::copy_all_components(
                e,
                crate::word_as(this),
                crate::word_as(source)
            )
        );
    }
}

// Typed from 00515ff0
pub fn tes_object_clot_test_compare_all_components(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let other = component_cast_to_clot(e, form);
    if other == 0 {
        return true;
    }
    (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ) != 0)
}

// Typed from 00516b60
pub fn tesobjectcont_update_copy_all_components(e: &mut Engine, this: Ptr, other: u32) {
    const FIELD_98: u32 = 0x98;
    let source = component_as_container(e, other);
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
        0x0046_1150,
        crate::forms::unplaced_members::member_98(e, crate::word_as(source))
    );
    let byte = e.mem.u8(data);
    e.mem.set_u8(this.addr() + FIELD_98, byte);
    let open = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_e390,
        crate::ai::run_008ce180::word_at_8c(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_c6d0,
        crate::ai::run_008caa70::set_word_8c(e, crate::word_as(this), crate::word_as(open))
    );
    let close = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_6bf0,
        crate::forms::fields::tesobjectcont_read_u32_at_90(
            e,
            crate::word_as(Ptr::<()>::new(source))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_b0b0,
        crate::forms::bgs_explosion::set_word_90(e, crate::word_as(this), crate::word_as(close))
    );
    let looping = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0091_85e0,
        crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_ebf0,
        crate::forms::fields::bgstalkingactivator_write_u32_at_94(
            e,
            crate::word_as(this),
            crate::word_as(looping)
        )
    );
}

// Typed from 00516c10
pub fn tesobjectcont_test_compare_all_components(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const FIELD_98: u32 = 0x98;
    let source = component_as_container(e, other);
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
    let mine = e.mem.i8(this.addr() + FIELD_98);
    let data = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1150,
        crate::forms::unplaced_members::member_98(e, crate::word_as(source))
    );
    if mine != e.mem.i8(data) {
        return true;
    }
    let mine = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_e390,
        crate::ai::run_008ce180::word_at_8c(e, crate::word_as(this))
    );
    if mine
        != engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008c_e390,
            crate::ai::run_008ce180::word_at_8c(e, crate::word_as(source))
        )
    {
        return true;
    }
    let mine = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_6bf0,
        crate::forms::fields::tesobjectcont_read_u32_at_90(e, crate::word_as(this))
    );
    if mine
        != engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_6bf0,
            crate::forms::fields::tesobjectcont_read_u32_at_90(
                e,
                crate::word_as(Ptr::<()>::new(source))
            )
        )
    {
        return true;
    }
    let mine = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0091_85e0,
        crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(this))
    );
    mine != engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0091_85e0,
        crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(source))
    )
}

// Typed from 0051a4c0
pub fn tes_object_imod_invoke_copy_all_components(e: &mut Engine, this: Ptr, source: u32) {
    if component_cast_to_imod(e, source) != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_51b0,
            crate::forms::tesform::copy_all_components(
                e,
                crate::word_as(this),
                crate::word_as(source)
            )
        );
    }
}

// Typed from 0051a500
pub fn tes_object_imod_test_compare_all_components(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let other = component_cast_to_imod(e, form);
    if other == 0 {
        return true;
    }
    (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ) != 0)
}

// Typed from 0051a550
pub fn query_step_4(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    const STEP: u32 = 0x7c;
    let mut size: u16 = 0;
    size = size.wrapping_add(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4bf0,
        crate::forms::tesform::flags_save_size(e, crate::word_as(this), crate::word_as(argument))
    ));
    let component = this.addr().wrapping_add(STEP);
    size.wrapping_add(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e9b0,
        crate::forms::components::tes_value_form_get_save_size(
            e,
            crate::word_as(component),
            crate::word_as(argument)
        )
    ))
}

// Typed from 0051af50
pub fn tes_object_misc_invoke_get(e: &mut Engine, this: Ptr, source: u32) {
    let other = component_cast_to_misc(e, source);
    if other == 0 {
        return;
    }
    let value = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_dd90,
        crate::ai::run_008caa70::word_at_a8(e, crate::word_as(other))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009d_b930,
        crate::ai::actor_mover::set_retry_count(e, crate::word_as(this), crate::word_as(value))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
}

// Typed from 0051afb0
pub fn tes_object_misc_test_get(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let other = component_cast_to_misc(e, form);
    if other == 0 {
        return true;
    }
    let mine = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008c_dd90,
        crate::ai::run_008caa70::word_at_a8(e, crate::word_as(this))
    );
    if mine
        != engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008c_dd90,
            crate::ai::run_008caa70::word_at_a8(e, crate::word_as(other))
        )
    {
        return true;
    }
    (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ) != 0)
}

// Typed from 0051b020
pub fn query_step_5(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    const STEP: u32 = 0x74;
    let mut size: u16 = 0;
    size = size.wrapping_add(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4bf0,
        crate::forms::tesform::flags_save_size(e, crate::word_as(this), crate::word_as(argument))
    ));
    let component = this.addr().wrapping_add(STEP);
    size.wrapping_add(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e9b0,
        crate::forms::components::tes_value_form_get_save_size(
            e,
            crate::word_as(component),
            crate::word_as(argument)
        )
    ))
}

// Typed from 00525700
pub fn tes_object_weap_get_fire_node(e: &mut Engine, this: Ptr, root: Ptr) -> Ptr {
    const HASHED_PROJECTILE_NODE_NAME: u32 = 0x0102_cb20;
    let name = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_56b0,
        crate::forms::methods::tesobjectweap_query_weapon_flag_20_test(e, crate::word_as(this))
    );
    let mut node = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(root),
            crate::word_as(name)
        )
    ))
    .ptr::<()>();
    if node.is_null() {
        node = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(root),
                crate::word_as(HASHED_PROJECTILE_NODE_NAME)
            )
        ))
        .ptr::<()>();
    }
    node
}

// Typed from 00581fb0
pub fn tesweather_set_stride(e: &mut Engine, this: Ptr, index: u32, modifier: u32) {
    const STRIDE: u32 = 4;
    const STEP: u32 = 4;
    e.mem.set_u32(
        this.addr()
            .wrapping_add(index.wrapping_mul(STRIDE))
            .wrapping_add(STEP),
        modifier,
    );
}

// Typed from 005822a0
pub fn copy_component_get_stride(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STRIDE: u32 = 4;
    const STEP: u32 = 4;
    e.mem.u32(
        this.addr()
            .wrapping_add(index.wrapping_mul(STRIDE))
            .wrapping_add(STEP),
    )
}

// Typed from 0058f740
pub fn bgsimpactdataset_update_allocate(
    e: &mut Engine,
    this: Ptr,
    material: u32,
    old: u32,
    new: u32,
) {
    const STRIDE: u32 = 4;
    const ARGUMENT: u32 = 0x10;
    const ARGUMENT_2: u32 = 0x25;
    if old == new {
        return;
    }
    let slot = this.addr().wrapping_add(material.wrapping_mul(STRIDE));
    if e.mem.u32(slot) == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
        )
        .addr();
        let map = if block == 0 {
            0u32
        } else {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0058_f820,
                crate::forms::operations::bgsimpactdataset_construct(
                    e,
                    crate::word_as(Ptr::<()>::new(block)),
                    crate::word_as(ARGUMENT_2)
                )
            )
            .addr()
        };
        e.mem.set_u32(slot, map);
    }
    let map = e.mem.u32(slot);
    engine_core::typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_9a80,
        crate::distant_terrain::tree_block::set_map_value(
            e,
            crate::word_as(map),
            crate::word_as(old),
            crate::word_as(new)
        )
    );
}

// Typed from 0058f7f0
pub fn bgsimpactdataset_get_stride(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const STRIDE: u32 = 0x1e;
    const STEP: u32 = 0x30;
    let entry = this
        .addr()
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE))
        .wrapping_add(STEP);
    if i8::from_ne_bytes(e.mem.u8(entry).to_ne_bytes()) != 0 {
        entry
    } else {
        0
    }
}

// Typed from 0058fb00
pub fn bgslistform_update_list_remove_all(e: &mut Engine, this: Ptr) {
    const I_SCRIPT_ADDED_FORM_COUNT: u32 = 0x20;
    let list = component_list_of_forms(e, this.addr());
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    e.mem
        .set_u32(this.byte_add(I_SCRIPT_ADDED_FORM_COUNT).addr(), 0);
}

// Typed from 005904a0
pub fn bgs_menu_icon_invoke_copy_all_components(e: &mut Engine, this: Ptr, source: u32) {
    let other = component_cast_to_menu_icon(e, source);
    if other != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_51b0,
            crate::forms::tesform::copy_all_components(
                e,
                crate::word_as(this),
                crate::word_as(other)
            )
        );
    }
}

// Typed from 005904e0
pub fn bgs_menu_icon_test_compare_all_components(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let other = component_cast_to_menu_icon(e, form);
    if other == 0 {
        return true;
    }
    (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ) != 0)
}

// Typed from 005922a0
pub fn bgsradiation_get_stage_count(e: &mut Engine, index: u32) -> u32 {
    const STAGE_COUNT: u32 = 0x011c_a87c;
    const STAGES: u32 = 0x011c_a880;
    const STRIDE: u32 = 4;
    if index < e.mem.u32(STAGE_COUNT) {
        let stages = e.mem.u32(STAGES);
        e.mem.u32(stages.wrapping_add(index.wrapping_mul(STRIDE)))
    } else {
        0
    }
}

// Typed from 00593240
pub fn construct_4(e: &mut Engine, this: Ptr) -> Ptr {
    const CONSTANT: u32 = 0x0102_918c;
    const FIELD_8: u32 = 8;
    const CONSTANT_2: u32 = 0x0101_e340;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    const VALUE: u8 = 4;
    const FIELD_18: u32 = 0x18;
    const FIELD_10: u32 = 0x10;
    const CONSTANT_3: u32 = 0x0101_e570;
    const FIELD_14: u32 = 0x14;
    const FIELD_20: u32 = 0x20;
    let base = this.addr();
    component_copy_float(e, CONSTANT, base + FIELD_8);
    component_copy_float(e, CONSTANT_2, base + FIELD_C);
    component_copy_float(e, CONSTANT, base);
    component_copy_float(e, CONSTANT_2, base + FIELD_4);
    e.mem.set_u8(base + FIELD_1C, VALUE);
    e.mem.set_f32(base + FIELD_18, 1.0f32);
    component_copy_float(e, CONSTANT_2, base + FIELD_10);
    component_copy_float(e, CONSTANT_3, base + FIELD_14);
    e.mem.set_u32(base + FIELD_20, u32::MAX);
    this
}

// Typed from 0059ac20
pub fn tescaravan_update_form_copy_all_components(e: &mut Engine, this: Ptr, other: Ptr) {
    const FIELD_9C: u32 = 0x9c;
    const FIELD_A8: u32 = 0xa8;
    const FIELD_4: u32 = 4;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_B8: u32 = 0xb8;
    let source = component_cast_caravan_card(e, other);
    if source == 0 {
        return;
    }
    let at = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
    let texture = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_d100,
        crate::forms::fields::teslight_member_address_at_9c(e, crate::word_as(source))
    );
    let path = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(texture))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9100,
        crate::forms::lifecycle::tessoundfile_set_sound_file(
            e,
            crate::word_as(at + FIELD_9C),
            crate::word_as(path)
        )
    );
    let texture = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_3650,
        crate::forms::fields::tesammo_member_address_at_a8(e, crate::word_as(source))
    )
    .addr();
    let path = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(texture))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9100,
        crate::forms::lifecycle::tessoundfile_set_sound_file(
            e,
            crate::word_as(at + FIELD_A8),
            crate::word_as(path)
        )
    );
    let pair = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_b360,
        crate::pathing::point::member_b4(e, crate::word_as(source))
    )
    .addr();
    let first = e.mem.u32(pair);
    let second = e.mem.u32(pair + FIELD_4);
    e.mem.set_u32(at + FIELD_B4, first);
    e.mem.set_u32(at + FIELD_B8, second);
    let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(other)); registers other).u32();
    e.call(0x004f_15a0, &args![this, form_type]);
}

// Typed from 005e9100
pub fn bgsnote_query(e: &mut Engine, this: Ptr) -> u32 {
    component_data_if_type(e, this, 0)
}

// Typed from 005e9160
pub fn bgsnote_query_argument(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: i32 = 2;
    component_data_if_type(e, this, ARGUMENT)
}

// Typed from 005e91d0
pub fn bgsnote_query_2(e: &mut Engine, this: Ptr) -> u32 {
    component_data_if_type(e, this, 1)
}

// Typed from 005e9240
pub fn bgsnote_query_argument_2(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: i32 = 3;
    component_data_if_type(e, this, ARGUMENT)
}

// Typed from 005e99f0
pub fn bgs_quest_perk_entry_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TYPE_QUEST_PERK_ENTRY: u32 = 0x0119_754c;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let source = component_cast_entry(e, other, TYPE_QUEST_PERK_ENTRY);
    if (source == 0)
        || engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_95e0,
            crate::forms::methods::bgs_perk_entry_compare(
                e,
                crate::word_as(this),
                crate::word_as(other)
            )
        )
    {
        return true;
    }
    ((e.mem.u32(this.addr() + FIELD_8)) != e.mem.u32(source + FIELD_8))
        || ((e.mem.u8(this.addr() + FIELD_C)) != e.mem.u8(source + FIELD_C))
}

// Typed from 005e9d60
pub fn bgs_ability_perk_entry_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TYPE_ABILITY_PERK_ENTRY: u32 = 0x0119_756c;
    const FIELD_8: u32 = 8;
    let source = component_cast_entry(e, other, TYPE_ABILITY_PERK_ENTRY);
    if (source == 0)
        || engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_95e0,
            crate::forms::methods::bgs_perk_entry_compare(
                e,
                crate::word_as(this),
                crate::word_as(other)
            )
        )
    {
        return true;
    }
    (e.mem.u32(this.addr() + FIELD_8)) != e.mem.u32(source + FIELD_8)
}

// Typed from 005eda60
pub fn clear_offset(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_2: u32 = 2;
    const FIELD_4: u32 = 4;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const RECORD: u32 = 0x0101_e2bc;
    const FIELD_14: u32 = 0x14;
    let base = this.addr();
    e.mem.set_u16(base, u16::MAX);
    e.mem.set_u16(base + FIELD_2, u16::MAX);
    e.mem.set_u16(base + FIELD_4, u16::MAX);
    e.mem.set_u8(base + FIELD_6, 0);
    e.mem.set_f32(base + FIELD_8, 0.0f32);
    e.mem.set_f32(base + FIELD_C, 0.0f32);
    component_store_constant(e, base + FIELD_10, RECORD);
    e.mem.set_f32(base + FIELD_14, 0.0f32);
    this
}

// Typed from 005f6000
pub fn clear_4(e: &mut Engine, this: Ptr, set: u8) {
    const ARGUMENT: u32 = 2;
    component_set_flag(e, this, set, ARGUMENT);
}

// Typed from 005f6060
pub fn clear_5(e: &mut Engine, this: Ptr, set: u8) {
    const ARGUMENT: u32 = 4;
    component_set_flag(e, this, set, ARGUMENT);
}

// Typed from 005f6570
pub fn clear_6(e: &mut Engine, this: Ptr, set: u8) {
    component_set_flag(e, this, set, 1);
}

// Typed from 005f6cf0
pub fn tesclass_test_form_compare_all_components(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const FIELD_44: u32 = 0x44;
    const ARGUMENT: u32 = 0x1c;
    let source = component_cast_class(e, other);
    if source == 0 {
        return true;
    }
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
    let data = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(source))
    );
    (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(this.addr() + FIELD_44),
            crate::word_as(data),
            crate::word_as(ARGUMENT)
        )
    ))
    .u32())
        != 0
}

// Typed from 005f6d70
pub fn tesclass_invoke_form_copy_all_components(e: &mut Engine, this: Ptr, other: Ptr) {
    const FIELD_44: u32 = 0x44;
    const ARGUMENT: u32 = 0x1c;
    let source = component_cast_class(e, other);
    if source == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(other))
    );
    let data = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(this.addr() + FIELD_44),
            crate::word_as(data),
            crate::word_as(ARGUMENT)
        )
    );
}

// Typed from 005f6e80
pub fn tes_class_set_tag_skill(e: &mut Engine, this: Ptr, index: i32, skill: i32) {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x44;
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 2;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_f060,
        crate::forms::ai_form::is_skill(e, crate::word_as(skill))
    ) || (skill == (-1))
    {
        let at = this
            .addr()
            .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE))
            .wrapping_add(STEP);
        e.mem.set_i32(at, skill);
        e.vcall(this.addr(), SLOT, &args![ARGUMENT]);
    }
}

// Typed from 005fb180
pub fn tescreature_query_base_changed_size(e: &mut Engine, this: Ptr, flags: u32) -> u16 {
    const MASK: u32 = 0x200;
    const STEP: u16 = 3;
    let mut size = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_16f0,
        crate::forms::actor_base::save_size(e, crate::word_as(this), crate::word_as(flags))
    );
    if (flags & MASK) != 0 {
        size = size.wrapping_add(STEP);
    }
    size
}

// Typed from 005fc4f0
pub fn tes_eyes_set(e: &mut Engine, this: Ptr, value: u8) {
    component_set_eyes_bit(e, this, 1, value != 0);
}

// Typed from 005fc550
pub fn tes_eyes_clear(e: &mut Engine, this: Ptr, value: u8) {
    const ARGUMENT: u8 = 2;
    component_set_eyes_bit(e, this, ARGUMENT, value == 0);
}

// Typed from 005fc5b0
pub fn tes_eyes_clear_2(e: &mut Engine, this: Ptr, value: u8) {
    const ARGUMENT: u8 = 4;
    component_set_eyes_bit(e, this, ARGUMENT, value == 0);
}

// Typed from 005fd550
pub fn tesfaction_query_form_changed_size(e: &mut Engine, this: Ptr, flags: u32) -> u16 {
    const FIELD_24: u32 = 0x24;
    const MASK: u32 = 2;
    const STEP: u16 = 4;
    let mut size = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4bf0,
        crate::forms::tesform::flags_save_size(e, crate::word_as(this), crate::word_as(flags))
    );
    let reactions = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_c2e0,
        crate::forms::reaction_io::save_size(e, Ptr::new(this.addr() + FIELD_24), flags)
    );
    size = size.wrapping_add(reactions);
    if (flags & MASK) != 0 {
        size = size.wrapping_add(STEP);
    }
    size
}

// Typed from 005fda00
pub fn update_argument_4(e: &mut Engine, this: Ptr, amount: u32, notify: u8) {
    const ARGUMENT: u32 = 0x48;
    component_add_and_notify(e, this, ARGUMENT, amount, notify, 0);
}

// Typed from 005fda50
pub fn update_argument_5(e: &mut Engine, this: Ptr, amount: u32, notify: u8) {
    const ARGUMENT: u32 = 0x44;
    component_add_and_notify(e, this, ARGUMENT, amount, notify, 1);
}

// Typed from 00600d40
pub fn bst_case_insensitive_string_map_idle_anim_root_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_0b00,
            crate::forms::operations::tesidlemanager_destruct(e, crate::word_as(this))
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

// Typed from 00600ee0
pub fn ni_t_map_base_idle_anim_root_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_0eb0,
            crate::forms::lifecycle::tesidlemanager_destruct(e, crate::word_as(this))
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

// Typed from 00600f10
pub fn ni_t_map_idle_anim_root_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_0e50,
            crate::forms::operations::ni_t_map_base_destruct(e, crate::word_as(this))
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

// Typed from 00600f40
pub fn ni_t_string_template_map_idle_anim_root_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_0d90,
            crate::forms::idle_manager::string_template_map_destruct(e, crate::word_as(this))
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

// Typed from 00600f70
pub fn destruct_5(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0b90, crate::forms::unplaced_a_006::idle_array_destruct(e, crate::word_as(this)); registers this);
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

// Typed from 00600fa0
pub fn destruct_6(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x005f_fbd0,
            crate::dispatch::forward::tesidlemanager_forward(e, crate::word_as(this))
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

// Typed from 00601070
pub fn destruct_7(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0060_0d70,
            crate::dispatch::forward::tesidlemanager_forward_2(e, crate::word_as(this))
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

// Typed from 00603b50
pub fn tesnpc_query_get_sex(e: &mut Engine, this: Ptr) -> Ptr {
    const P_HAIR: u32 = 0x1b8;
    const P_ORIGINAL_RACE: u32 = 0x1ec;
    const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
    const COMPONENT_RACE: u32 = 0x10c;
    let mut hair = Ptr::<()>::new(e.mem.u32(this.byte_add(P_HAIR).addr()));
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_ORIGINAL_RACE).addr()))) != (Ptr::<()>::NULL) {
        let player = e.mem.u32(PLAYER_SINGLETON);
        let player_base = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, player)
        );
        if this.addr() != player_base {
            let sex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_0cc0,
                crate::forms::actor_base::get_sex(e, crate::word_as(this))
            ))
            .u32();
            let race = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, this.addr() + COMPONENT_RACE)
            );
            hair = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0061_3870,
                crate::forms::components::tesrace_get_stride(
                    e,
                    crate::word_as(race),
                    crate::word_as(sex)
                )
            ))
            .ptr::<()>();
        }
    }
    hair
}

// Typed from 00604780
pub fn tesnpc_get_step(e: &mut Engine, race: Ptr, sex: i32) -> Ptr {
    const STEP: u32 = 0x4fc;
    const STRIDE: u32 = 4;
    Ptr::<()>::new(
        e.mem.u32(
            race.addr()
                .wrapping_add(STEP)
                .wrapping_add((u32::from_ne_bytes(sex.to_ne_bytes())).wrapping_mul(STRIDE)),
        ),
    )
}

// Typed from 006078e0
pub fn tesnpc_update_argument(e: &mut Engine, this: Ptr, index: u32, value: u32) {
    const ARGUMENT: u32 = 2;
    const STEP: u32 = 0x114;
    const SLOT: u32 = 0x48;
    const ARGUMENT_2: u32 = 0x200;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_f060,
        crate::forms::ai_form::is_skill(e, crate::word_as(index))
    ) {
        let skill = u32::from_ne_bytes(
            i32::from(i8::from_ne_bytes(
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0066_ec80,
                    crate::forms::actorvalue::fn_0066ec80(
                        e,
                        crate::word_as(ARGUMENT),
                        crate::word_as(index)
                    )
                )
                .to_ne_bytes(),
            ))
            .to_ne_bytes(),
        );
        e.mem.set_u8(
            this.addr().wrapping_add(skill).wrapping_add(STEP),
            value.to_le_bytes()[0],
        );
        e.vcall(this.addr(), SLOT, &args![ARGUMENT_2]);
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_12d0,
            crate::forms::actor_base::set_actor_value(
                e,
                crate::word_as(this),
                crate::word_as(index),
                crate::word_as(value)
            )
        );
    }
}

// Typed from 00608da0
pub fn npc_data_query_mask(e: &mut Engine, this: Ptr, changes: u32) -> u16 {
    const MASK: u32 = 0x200;
    const STEP: u16 = 0xe;
    let mut size = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_16f0,
        crate::forms::actor_base::save_size(e, crate::word_as(this), crate::word_as(changes))
    );
    if (changes & MASK) != 0 {
        size = size.wrapping_add(STEP);
    }
    size
}

// Typed from 0060b900
pub fn tesnpc_initialize(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    if !engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005c_a4f0,
        crate::scripts::commands::a::fn_005ca4f0(e, crate::word_as(this))
    ) {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7c56,
            crate::crt::runtime::invalid_parameter_noinfo(e)
        );
    }
    let target = e
        .mem
        .u32(base + FIELD_4)
        .wrapping_add(count.wrapping_mul(STRIDE));
    let container = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_b980,
        crate::forms::methods::tesnpc_get(e, crate::word_as(this))
    );
    let mut invalid = target > e.mem.u32(container + FIELD_10);
    if !invalid {
        let target = e
            .mem
            .u32(base + FIELD_4)
            .wrapping_add(count.wrapping_mul(STRIDE));
        let container = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_b980,
            crate::forms::methods::tesnpc_get(e, crate::word_as(this))
        );
        invalid = target < e.mem.u32(container + FIELD_C);
    }
    if invalid {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7c56,
            crate::crt::runtime::invalid_parameter_noinfo(e)
        );
    }
    let moved = e
        .mem
        .u32(base + FIELD_4)
        .wrapping_add(count.wrapping_mul(STRIDE));
    e.mem.set_u32(base + FIELD_4, moved);
    this
}

// Typed from 00611e30
pub fn tesrace_set_step(e: &mut Engine, this: Ptr, index: i32, value: u8) {
    const STEP: u32 = 0x9c;
    let at = this
        .addr()
        .wrapping_add(u32::from_ne_bytes(index.to_ne_bytes()))
        .wrapping_add(STEP);
    e.mem.set_u8(at, value);
}

// Typed from 00613100
pub fn tesrace_get_step(e: &mut Engine, this: Ptr, index: i32) -> u8 {
    const STEP: u32 = 0x9c;
    e.mem.u8(this
        .addr()
        .wrapping_add(u32::from_ne_bytes(index.to_ne_bytes()))
        .wrapping_add(STEP))
}

// Typed from 00613870
pub fn tesrace_get_stride(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x94;
    e.mem.u32(
        this.addr()
            .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE))
            .wrapping_add(STEP),
    )
}

// Typed from 00613890
pub fn tesrace_set_stride(e: &mut Engine, this: Ptr, index: i32, hair: u32) {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x94;
    let at = this
        .addr()
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE))
        .wrapping_add(STEP);
    e.mem.set_u32(at, hair);
}

// Typed from 00616500
pub fn tesreputation_update_memcpy(e: &mut Engine, this: Ptr, other: u32) {
    const FIELD_48: u32 = 0x48;
    const FIELD_44: u32 = 0x44;
    const FIELD_40: u32 = 0x40;
    const ARGUMENT: u32 = 4;
    let source = component_as_reputation(e, other);
    if source == 0 {
        return;
    }
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(source + FIELD_48));
    e.mem.set_u32(this.addr() + FIELD_48, value);
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(source + FIELD_44));
    e.mem.set_u32(this.addr() + FIELD_44, value);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(this.addr() + FIELD_40),
            crate::word_as(source + FIELD_40),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(other))
    );
}

// Typed from 00616570
pub fn tesreputation_test_data_address(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const FIELD_40: u32 = 0x40;
    const ARGUMENT: u32 = 4;
    let source = component_as_reputation(e, other);
    if source == 0 {
        return true;
    }
    let data = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0087_eaa0,
        crate::ai::actor_core::address_40(e, crate::word_as(source))
    );
    if (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(this.addr() + FIELD_40),
            crate::word_as(data),
            crate::word_as(ARGUMENT)
        )
    ))
    .u32())
        != 0
    {
        return true;
    }
    (engine_core::typed_call!(crate::forms::FAMILY, 0x0048_5270, crate::forms::tesform::compare_all_components(e, crate::word_as(this), crate::word_as(source)); registers this, source)
        .u32()
        .to_le_bytes()[0])
        != 0
}

// Typed from 0061a790
#[allow(clippy::too_many_arguments)]
pub fn testopic_get_matching_info(
    e: &mut Engine,
    this: Ptr,
    said: Ptr,
    speaker: u32,
    target: u32,
    random_only: u8,
    about: u32,
    exclude: u32,
) -> u32 {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_a7d0,
        super::dialogue_selection::pick_topic_info(
            e,
            this,
            said,
            speaker,
            target,
            random_only,
            about,
            exclude
        )
    )
}

// Typed from 0061d6a0
pub fn testopicinfo_invoke_form(e: &mut Engine, this: Ptr, flag: u8) {
    const SLOT: u32 = 0xc8;
    if ((!engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(this))
    )) && (flag != 0))
        && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_13e0,
            crate::dispatch::form_words::flag_8(e, crate::word_as(this))
        )
    {
        let topic = component_owner_topic(e, this.addr());
        if topic != 0 {
            e.vcall(topic, SLOT, &args![1u32]);
        }
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4730, crate::forms::tesform::set_listed_flag(e, crate::word_as(this), crate::word_as(u32::from(flag))); words this, u32::from(flag));
}

// Typed from 0061d8c0
pub fn testopicinfo_update(e: &mut Engine, this: Ptr, out: u32, condition: u32) {
    const STEP: u32 = 0xc;
    const STEP_2: u32 = 8;
    const CONDITION_FUNCTION_WORD: u32 = 0x0118_7344;
    const CONDITION_VTABLE_WORD: u32 = 0x0118_7020;
    const VALUE: u32 = 7;
    const STEP_3: u32 = 4;
    const STEP_4: u32 = 0x10;
    if out == 0 {
        return;
    }
    e.mem.set_u32(out, 0);
    if (condition == 0) || (e.mem.u32(condition.wrapping_add(STEP)) != 0) {
        return;
    }
    if e.mem.u32(condition.wrapping_add(STEP_2)) != e.mem.u32(CONDITION_FUNCTION_WORD) {
        return;
    }
    let topic = component_owner_topic(e, this.addr());
    if topic == 0 {
        return;
    }
    let first = e.mem.u32(CONDITION_VTABLE_WORD);
    e.mem.set_u32(out, first);
    e.mem.set_u32(out.wrapping_add(STEP), VALUE);
    let id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, topic)
    );
    e.mem.set_u32(out.wrapping_add(STEP_2), id);
    e.mem.set_u32(out.wrapping_add(STEP_3), 0);
    e.mem.set_u32(out.wrapping_add(STEP_4), 0);
}

// Typed from 00644520
pub fn combat_formulas_get_power_attack_damage_multiplier(
    e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
) -> f32 {
    const SETTING_DAMAGE_POWER_ATTACK_BONUS: u32 = 0x011c_e678;
    component_setting(e, SETTING_DAMAGE_POWER_ATTACK_BONUS)
}

// Typed from 00670540
pub fn actor_value_info_test_offset(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const FIELD_3C: u32 = 0x3c;
    let cast = component_cast_actor_value_info(e, other);
    if cast == 0 {
        return true;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(cast)
        )
    ) != 0
    {
        return true;
    }
    (engine_core::typed_call!(crate::forms::FAMILY, 0x0050_1c30, crate::forms::operations::text_differs(e, crate::word_as(this.addr() + FIELD_3C), crate::word_as(cast + FIELD_3C)); registers this.addr() + FIELD_3C, cast + FIELD_3C)
        .u8())
        != 0
}

// Typed from 0067b210
#[allow(clippy::too_many_arguments)]
pub fn packagedatadialogue_construct(
    e: &mut Engine,
    this: Ptr,
    fov: f32,
    topic: Ptr,
    flag_bytes: u32,
    distance_start_talking: f32,
    say_to: u32,
    trigger_type: u32,
) -> Ptr {
    const DIALOGUE_PACKAGE_DATA_VTABLE: u32 = 0x0106_88ac;
    const F_FOV: u32 = 4;
    const B_NO_HEADTRACKING: u32 = 0x10;
    const PTOPIC: u32 = 8;
    const F_DISTANCE_START_TALKING: u32 = 0x14;
    const P_TARGET_LOCATION: u32 = 0xc;
    const B_DO_NOT_CONTROL_TARGET: u32 = 0x11;
    const SHIFT: u32 = 8;
    const B_SAY_TO: u32 = 0x18;
    const E_TRIGGER_TYPE: u32 = 0x1c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_ad20,
        crate::forms::package_data::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), DIALOGUE_PACKAGE_DATA_VTABLE);
    e.mem.set_f32(this.byte_add(F_FOV).addr(), fov);
    e.mem.set_u8(
        this.byte_add(B_NO_HEADTRACKING).addr(),
        flag_bytes.to_le_bytes()[0],
    );
    e.mem.set_u32(this.byte_add(PTOPIC).addr(), topic.addr());
    e.mem.set_f32(
        this.byte_add(F_DISTANCE_START_TALKING).addr(),
        distance_start_talking,
    );
    e.mem.set_u32(
        this.byte_add(P_TARGET_LOCATION).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    e.mem.set_u8(
        this.byte_add(B_DO_NOT_CONTROL_TARGET).addr(),
        (flag_bytes >> SHIFT).to_le_bytes()[0],
    );
    e.mem
        .set_u8(this.byte_add(B_SAY_TO).addr(), say_to.to_le_bytes()[0]);
    e.mem
        .set_u32(this.byte_add(E_TRIGGER_TYPE).addr(), trigger_type);
    this
}

// Typed from 0067c4b0
pub fn tes_patrol_package_data_copy(e: &mut Engine, this: Ptr, other: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_5: u32 = 5;
    let cast = component_cast_patrol(e, other);
    if cast == 0 {
        return;
    }
    let first = e.mem.u8(cast + FIELD_4);
    e.mem.set_u8(this.addr() + FIELD_4, first);
    let second = e.mem.u8(cast + FIELD_5);
    e.mem.set_u8(this.addr() + FIELD_5, second);
}

// Typed from 0067c500
pub fn tes_patrol_package_data_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const FIELD_4: u32 = 4;
    const FIELD_5: u32 = 5;
    let cast = component_cast_patrol(e, other);
    if cast == 0 {
        return true;
    }
    ((e.mem.u8(this.addr() + FIELD_4)) != e.mem.u8(cast + FIELD_4))
        || ((e.mem.u8(this.addr() + FIELD_5)) != e.mem.u8(cast + FIELD_5))
}

// Typed from 0067c960
pub fn tes_use_item_package_data_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const P_SEARCH_LOCATION: u32 = 4;
    let other = component_cast_to_use_item_data(e, other);
    if other.is_null() {
        return true;
    }
    let location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_SEARCH_LOCATION).addr()));
    let other_location = Ptr::<()>::new(e.mem.u32(other.byte_add(P_SEARCH_LOCATION).addr()));
    if !location.is_null() {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f600,
            crate::forms::components::package_location_compare(
                e,
                crate::word_as(location),
                crate::word_as(other_location)
            )
        )
    } else {
        !other_location.is_null()
    }
}

// Typed from 0067d1c0
pub fn tes_use_weapon_package_data_init_item(e: &mut Engine, this: Ptr, package: u32) {
    const P_ATTACK_TARGET: u32 = 4;
    const SPECIAL_FORM_A: u32 = 0x011c_a244;
    const SPECIAL_FORM_B: u32 = 0x011c_a248;
    const ARGUMENT: u32 = 0x10;
    const P_WEAPON: u32 = 0x20;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_WEAP: u32 = 0x0118_3998;
    let location = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0055_b980,
        crate::ai_queries::queries::word_at_2c(e, crate::word_as(package))
    );
    let mut init_target = true;
    if ((e.mem.u32(this.byte_add(P_ATTACK_TARGET).addr()) == 0) && (location != 0))
        && (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_8ca0,
            crate::forms::records::package_location_get_loc_type(e, crate::word_as(location))
        ))
        .u32()
            == 0)
    {
        let reference = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0067_f390,
            crate::ai_queries::queries::location_reference(e, crate::word_as(location))
        );
        if reference != 0 {
            let form = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x007a_f430,
                engine_core::typed::leaf::word_at_20(e, reference)
            );
            if (form == e.mem.u32(SPECIAL_FORM_A)) || (form == e.mem.u32(SPECIAL_FORM_B)) {
                let extra = engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(reference)
                    )
                );
                if extra != 0 {
                    let target_ref = engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0042_1b40,
                        crate::extra_data::followers::x_target(e, crate::word_as(extra))
                    );
                    if target_ref != 0 {
                        let block = engine_core::typed_call!(
                            crate::crt::FAMILY,
                            0x0040_1000,
                            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
                        )
                        .addr();
                        let target = if block != 0 {
                            engine_core::typed_call!(
                                crate::forms::FAMILY,
                                0x0067_ff70,
                                crate::forms::package_target::construct(e, crate::word_as(block))
                            )
                        } else {
                            0u32
                        };
                        e.mem.set_u32(this.byte_add(P_ATTACK_TARGET).addr(), target);
                        let target = e.mem.u32(this.byte_add(P_ATTACK_TARGET).addr());
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0068_00b0,
                            crate::forms::package_target::set_targ_type(
                                e,
                                crate::word_as(target),
                                0u32
                            )
                        );
                        let target = e.mem.u32(this.byte_add(P_ATTACK_TARGET).addr());
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0068_0110,
                            crate::forms::package_target::set_targ_reference(
                                e,
                                crate::word_as(target),
                                crate::word_as(target_ref)
                            )
                        );
                        init_target = false;
                    }
                }
            }
        }
    }
    let target = e.mem.u32(this.byte_add(P_ATTACK_TARGET).addr());
    if (target != 0) && init_target {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0068_03b0,
            crate::forms::package_target::init_item(
                e,
                crate::word_as(target),
                crate::word_as(package)
            )
        );
    }
    let weapon_id = e.mem.u32(this.byte_add(P_WEAPON).addr());
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(weapon_id))
    );
    let weapon = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_WEAP),
            0u32
        )
    );
    e.mem.set_u32(this.byte_add(P_WEAPON).addr(), weapon);
}

// Typed from 0067f600
pub fn package_location_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if other.is_null() {
        return true;
    }
    ((((engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_8ca0,
        crate::forms::records::package_location_get_loc_type(e, crate::word_as(this))
    ) != engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_8ca0,
        crate::forms::records::package_location_get_loc_type(e, crate::word_as(other))
    ) || engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_f1c0,
        crate::forms::methods::packagelocation_get_i_rad(e, crate::word_as(this))
    ) != engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_f1c0,
        crate::forms::methods::packagelocation_get_i_rad(e, crate::word_as(other))
    )) || component_package_location_get_loc_reference(e, this)
        != component_package_location_get_loc_reference(e, other))
        || engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f3e0,
            crate::forms::methods::package_location_get_loc_cell(e, crate::word_as(this))
        ))
        .ptr::<()>()
            != engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_f3e0,
                crate::forms::methods::package_location_get_loc_cell(e, crate::word_as(other))
            ))
            .ptr::<()>())
        || engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f430,
            crate::forms::methods::package_location_get_loc_object(e, crate::word_as(this))
        ))
        .ptr::<()>()
            != engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_f430,
                crate::forms::methods::package_location_get_loc_object(e, crate::word_as(other))
            ))
            .ptr::<()>())
        || engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f480,
            crate::forms::methods::package_location_get_loc_object_type(e, crate::word_as(this))
        ) != engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f480,
            crate::forms::methods::package_location_get_loc_object_type(e, crate::word_as(other))
        )
}

// Typed from 006823d0
pub fn script_for_parameter(e: &mut Engine, index: u32, data: Ptr) -> Ptr {
    const STEP: u32 = 4;
    const STRIDE: u32 = 4;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_SCRIPTABLE_FORM: u32 = 0x0118_3254;
    const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
    if engine_core::typed_call!(
        super::FAMILY,
        0x0068_22a0,
        super::parameters::form_parameter(e, data, index)
    ) == 0
    {
        return Ptr::<()>::NULL;
    }
    let param = e.mem.u32(
        data.addr()
            .wrapping_add(STEP)
            .wrapping_add(index.wrapping_mul(STRIDE)),
    );
    let scriptable = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(param),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_SCRIPTABLE_FORM),
            0u32
        )
    );
    if scriptable != 0 {
        return Ptr::<()>::new(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, scriptable)
        ));
    }
    let reference = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(param),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_REFR),
            0u32
        )
    );
    if reference == 0 {
        return Ptr::<()>::NULL;
    }
    let base = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0048_26d0,
        crate::cell_refs::script::form_script(e, crate::word_as(base))
    ))
    .ptr::<()>()
}

// Typed from 00854e10
pub fn tessaveloadgame_destruct(e: &mut Engine, this: Ptr) {
    const P_BUFFER: u32 = 4;
    let buffer = Ptr::<()>::new(e.mem.u32(this.byte_add(P_BUFFER).addr()));
    if !buffer.is_null() {
        component_delete(e, buffer.addr());
    }
}

// Typed from 00854ed0
pub fn changes_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_4f00,
        crate::forms::operations::ni_t_pointer_map_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 00854fe0
pub fn tessaveloadgame_destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_4e10,
        crate::forms::components::tessaveloadgame_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 008552e0
pub fn interior_cell_new_references_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0085_5310,
        super::save_maps::destroy_interior(e, this)
    );
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 00855410
pub fn exterior_cell_new_references_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0085_5440,
        super::save_maps::destroy_exterior(e, this)
    );
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 00855580
pub fn numeric_id_buffer_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0085_55b0,
        super::save_maps::destroy_buffers(e, this)
    );
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 00857250
pub fn tessaveloadgame_destruct_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        super::FAMILY,
        0x0085_5730,
        super::save_maps::destroy_stats(e, this)
    );
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 00857b50
pub fn tessaveloadgame_update_file_write(
    e: &mut Engine,
    this: Ptr,
    file: Ptr,
    data: Ptr,
    size: u32,
) -> u32 {
    const M_I_SIMULATION_FILE_SIZE: u32 = 0x94;
    if component_game_unavailable(e, this) {
        let counted = e.mem.u32(this.byte_add(M_I_SIMULATION_FILE_SIZE).addr());
        e.mem.set_u32(
            this.byte_add(M_I_SIMULATION_FILE_SIZE).addr(),
            counted.wrapping_add(size),
        );
        size
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_3180,
            crate::forms::file_records::bs_file_update_bsfile_write(
                e,
                crate::word_as(file),
                crate::word_as(data),
                crate::word_as(size)
            )
        )
    }
}

// Typed from 00858700
pub fn tessaveloadgame_clear(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const M_P_BUFFER: u32 = 0x14;
    component_delete(e, buffer.addr());
    e.mem
        .set_u32(this.byte_add(M_P_BUFFER).addr(), (Ptr::<()>::NULL).addr());
}

// Typed from 0085a2e0
pub fn tes_save_load_game_delete_form(e: &mut Engine, this: Ptr, form: Ptr) {
    const MSG_DELETE_FORM_NOT_LOADING: u32 = 0x0108_09a0;
    const RTTI_FORM: u32 = 0x0118_3028;
    const RTTI_CELL: u32 = 0x0118_3fb4;
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const SLOT: u32 = 0x128;
    const SLOT_2: u32 = 0x134;
    const EMPTY_STRING: u32 = 0x0101_1584;
    if !component_game_unavailable(e, this) {
        e.call(0x005b_5e40, &args![MSG_DELETE_FORM_NOT_LOADING]);
    }
    let changes = Ptr::<()>::new(e.mem.u32(this.addr()));
    engine_core::typed_call!(crate::forms::FAMILY, 0x0085_51f0, crate::forms::operations::tessaveloadgame_test(e, crate::word_as(changes), crate::word_as(form), crate::word_as(1u8)); words changes, form, 1u8);
    let cell = component_checked_cast(e, form.addr(), RTTI_FORM, RTTI_CELL);
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(form))
    ) || (cell != 0)
    {
        let handler = e.mem.u32(DATA_HANDLER);
        let id = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_9800,
            crate::forms::file_records::tes_data_handler_get_next_id(e, crate::word_as(handler))
        );
        e.vcall(form.addr(), SLOT, &args![id, 1u32]);
    } else {
        e.vcall(form.addr(), SLOT, &args![0u32, 1u32]);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_3c70,
            crate::forms::tesform::remove_from_data_structures(e, crate::word_as(form))
        );
        e.vcall(form.addr(), SLOT_2, &args![EMPTY_STRING]);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_a3d0,
            crate::forms::record_streams::tes_save_load_game_add_form_to_deferred_deletions_list(
                e,
                crate::word_as(this),
                crate::word_as(form)
            )
        );
    }
}

// Typed from 0085a450
pub fn tes_save_load_game_get_initial_data_save_size(
    e: &mut Engine,
    _this: Ptr,
    form: Ptr,
    flags: u32,
) -> u16 {
    const RTTI_FORM: u32 = 0x0118_3028;
    const RTTI_REFERENCE: u32 = 0x0118_41cc;
    const RTTI_CELL: u32 = 0x0118_3fb4;
    const MASK: u32 = 6;
    const VALUE: u16 = 0x1c;
    let reference = component_checked_cast(e, form.addr(), RTTI_FORM, RTTI_REFERENCE);
    if reference == 0 {
        component_checked_cast(e, form.addr(), RTTI_FORM, RTTI_CELL);
        return 0;
    }
    if (flags & MASK) != 0 {
        VALUE
    } else {
        0
    }
}

// Typed from 0085f850
pub fn tessaveloadgame_invoke_process_lists_fn(e: &mut Engine, this: Ptr, settle: bool) {
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const TES_OBJECT: u32 = 0x011d_ea10;
    const PLAYER: u32 = 0x011d_ea3c;
    if !component_game_unavailable(e, this) {
        return;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0085_f070,
        super::save_blocks::load_animations(e, this)
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0085_f2e0,
        super::save_blocks::load_attached(e, this)
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0085_f450,
        super::save_blocks::load_controllers(e, this)
    );
    if settle {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0097_8420,
            crate::ai::process_lists::fn_00978420(e, crate::word_as(PROCESS_LISTS), 0.0f32, 0u32)
        );
        let tes = e.mem.u32(TES_OBJECT);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_3550,
            crate::cell_refs::tes::fn_00453550(e, crate::word_as(tes), 0.0f32)
        );
        let player = e.mem.u32(PLAYER);
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        );
        if cell != 0 {
            let world = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_43c0,
                crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
            );
            if world != 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_a870,
                    crate::havok::world_queries::bhk_world_deactivate_all_islands(
                        e,
                        crate::word_as(world)
                    )
                );
            }
        }
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x0085_f5d0,
        super::save_blocks::load_havok(e, this)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_f750,
        crate::forms::record_streams::tessaveloadgame_invoke_ref_get_node(e, crate::word_as(this))
    );
}

// Typed from 0085fb80
pub fn tessaveloadgame_destruct_4(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0085_fbb0,
        crate::dispatch::forward::bs_file_forward_bsfile_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        component_delete(e, this.addr());
    }
    this
}

// Typed from 00861cd0
pub fn tessaveloadgame_get_worldspace_id_array(e: &mut Engine, this: Ptr, index: u16) -> u32 {
    const WORLDSPACE_ID_ARRAY: u32 = 0x7c;
    let array = e.mem.u32(this.addr() + WORLDSPACE_ID_ARRAY);
    let count = component_array_count(e, array);
    if u32::from(index) > count {
        return 0;
    }
    let array = e.mem.u32(this.addr() + WORLDSPACE_ID_ARRAY);
    let slot = component_array_slot(e, array, u32::from(index));
    e.mem.u32(slot)
}

// Typed from 00864160
pub fn tessaveloadgame_construct(e: &mut Engine, this: Ptr, max_size: u32, grow_by: u32) -> Ptr {
    const ARRAY_BASE_VTABLE: u32 = 0x0108_1fc8;
    component_construct_large_array(e, this, max_size, grow_by, ARRAY_BASE_VTABLE)
}

// Typed from 008641d0
pub fn tessaveloadgame_construct_2(e: &mut Engine, this: Ptr, max_size: u32, grow_by: u32) -> Ptr {
    const FORM_ARRAY_VTABLE: u32 = 0x0108_1f98;
    component_construct_large_array(e, this, max_size, grow_by, FORM_ARRAY_VTABLE)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_1930, get_sorted_form_count(u32) -> Ptr),
        entry!(0x0046_15a0, tesdatahandler_query_class_type_descriptor(Ptr, u32) -> Ptr),
        entry!(0x0046_15d0, tes_data_handler_get_sound(Ptr, u32) -> Ptr),
        entry!(0x0046_1600, tes_data_handler_get_faction(Ptr, u32) -> Ptr),
        entry!(0x0046_1630, tes_data_handler_get_reputation(Ptr, u32) -> Ptr),
        entry!(0x0046_1660, tesdatahandler_query_load_screen_type_type_descriptor(Ptr, u32) -> Ptr),
        entry!(0x0046_1690, tes_data_handler_get_topic(Ptr, u32) -> Ptr),
        entry!(0x0046_17e0, tes_data_handler_get_addon_node(Ptr, u32) -> Ptr),
        entry!(0x0046_1980, tesdatahandler_query_cell_array_compact(Ptr, u32) -> u32),
        entry!(0x0046_1c20, tesdatahandler_query_log_message(Ptr, i32, i32, Ptr, u8) -> Ptr),
        entry!(0x0046_2d40, tesdatahandler_query_split_path_s(Ptr, Ptr, u32, Ptr, u32, Ptr, u32, Ptr, u32) -> i32),
        entry!(0x0046_eb00, tesdatahandler_get(Ptr) -> u32),
        entry!(0x0046_eb20, tesdatahandler_get_u32(Ptr) -> u32),
        entry!(0x0046_eb40, tesdatahandler_get_u32_2(Ptr) -> u32),
        entry!(0x0046_eb60, tesdatahandler_get_u32_3(Ptr) -> u32),
        entry!(0x0046_eb80, tesdatahandler_get_u32_4(Ptr) -> u32),
        entry!(0x0046_eba0, tesdatahandler_get_step(Ptr, u32) -> u32),
        entry!(
            0x0046_f280,
            tes_data_handler_enum_references_close_to_point(Ptr, u32, u32, f32, u32, f32, u32, u32)
        ),
        entry!(0x0047_1c50, tesfile_clear(Ptr, bool)),
        entry!(0x0047_1d00, tesfile_clear_flag_bit_4(Ptr, bool)),
        entry!(0x0047_1d90, tesfile_clear_flag_active(Ptr, bool)),
        entry!(0x0047_1e10, tesfile_clear_flag_bit_40(Ptr, bool)),
        entry!(0x0047_1f80, tes_file_tes_rewind(Ptr, u8)),
        entry!(0x0047_2000, tesfile_update_form_header_size(Ptr)),
        entry!(0x0047_26f0, tes_file_next_chunk(Ptr) -> bool),
        entry!(0x0047_2bc0, tes_file_read_form_header(Ptr) -> bool),
        entry!(0x0047_2fe0, tes_file_add_tes_form(Ptr, Ptr) -> u32),
        entry!(0x0047_3090, tesfile_update_m_saveform(Ptr) -> u32),
        entry!(0x0047_32d0, tesfile_get_m_grouplist(Ptr) -> u32),
        entry!(0x0047_3310, tes_file_start_group(Ptr, Ptr)),
        entry!(0x0047_33a0, tes_file_end_group(Ptr)),
        entry!(0x0047_3490, tesfile_call_member_list_remove_head(Ptr)),
        entry!(0x0047_3d20, tesfile_clear_flag_registered(Ptr, bool)),
        entry!(0x0047_4500, ni_t_pointer_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0047_4530, ni_t_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0047_4560, tesfile_construct(Ptr, u32) -> Ptr),
        entry!(0x0047_4660, tesfile_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0047_47c0, ni_t_map_base_pointer_allocator_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0047_47f0, ni_t_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0047_59a0, bgsdestructibleobjectform_query_c_num_stages(Ptr, i32) -> u32),
        entry!(0x0047_6a40, bgsdestructibleobjectform_get_p_data(Ptr, u32) -> Ptr),
        entry!(0x0047_a110, object_set(Ptr, u32, Ptr)),
        entry!(0x0047_a2b0, bgs_message_icon_copy_component(Ptr, Ptr)),
        entry!(0x0047_a320, bgs_message_icon_compare_component(Ptr, Ptr) -> bool),
        entry!(
            0x0047_aab0,
            bgsopencloseform_invoke_sequence_activate(Ptr, u32, u8, u8, f32, f32, u32)
        ),
        entry!(
            0x0047_b5d0,
            bgs_pickup_putdown_sounds_copy_component(Ptr, Ptr)
        ),
        entry!(0x0047_b630, bgs_pickup_putdown_sounds_compare_component(Ptr, Ptr) -> bool),
        entry!(0x0047_b9d0, bgs_repair_item_list_copy_component(Ptr, Ptr)),
        entry!(0x0047_ba20, bgs_repair_item_list_compare_component(Ptr, Ptr) -> bool),
        entry!(0x0048_1010, tes_biped_model_form_get_world_tes_model(u32, u32) -> u32),
        entry!(0x0048_1110, tes_biped_model_form_get_world_tes_model_ov2(Ptr, u32) -> u32),
        entry!(0x0048_1150, tes_biped_model_form_get_biped_tes_model_ov2(Ptr, u32) -> u32),
        entry!(0x0048_1470, tescontainer_test_extra_is_default(Ptr, Ptr) -> bool),
        entry!(0x0048_2e90, tes_description_get_description(Ptr, Ptr, u32) -> Ptr),
        entry!(
            0x0048_7570,
            tes_image_space_modifiable_form_copy_component(Ptr, Ptr)
        ),
        entry!(0x0048_75c0, tes_image_space_modifiable_form_compare_component(Ptr, Ptr) -> bool),
        entry!(0x0048_9190, tes_model_get_distant_model_name_ov2(u32, u32)),
        entry!(0x0048_91d0, tes_model_save(Ptr, u32, u32)),
        entry!(0x0048_93e0, tes_model_load_model_texture_chunk(u32, u32)),
        entry!(0x0048_9430, tes_model_copy_component(Ptr, u32)),
        entry!(0x0048_9620, tesmodel_clear(Ptr) -> bool),
        entry!(0x0048_b310, tes_model_texture_swap_has_texture_swap(u32, u32) -> bool),
        entry!(0x0048_b610, tes_produce_form_copy_component(Ptr, u32)),
        entry!(0x0048_b6a0, tes_produce_form_compare_component(Ptr, u32) -> bool),
        entry!(0x0048_e7f0, tes_value_form_copy_component(Ptr, u32)),
        entry!(0x0048_e840, tes_value_form_compare_component(Ptr, u32) -> bool),
        entry!(0x0048_e9b0, tes_value_form_get_save_size(Ptr, u32) -> u16),
        entry!(0x0049_37a0, get_shift(Ptr, u32) -> u32),
        entry!(0x004a_7ca0, bgs_scene_info_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_9100, bgssceneinfo_query_setting_actor_memory_budget() -> u32),
        entry!(0x004a_9630, ni_t_map_ni_texture_p_tex_user_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_9660, ni_t_map_tes_object_cell_p_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_9a00, ni_t_map_base_ni_texture_p_tex_user_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_9a30, ni_t_map_base_tes_object_cell_p_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_9c20, ni_t_map_ni_texture_p_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_9d50, ni_t_map_base_ni_texture_p_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_9db0, bs_simple_array_scene_info_data_struct_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_9ec0, ni_t_map_tes_actor_base_p_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_9fc0, bgssceneinfo_destruct(Ptr)),
        entry!(0x004a_9ff0, ni_t_map_base_tes_actor_base_p_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_a050, ni_t_map_int_int_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_a150, bgssceneinfo_destruct_2(Ptr)),
        entry!(0x004a_a180, ni_t_map_base_int_int_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_a1e0, ni_t_map_shadow_scene_light_p_int_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_a2e0, bgssceneinfo_destruct_3(Ptr)),
        entry!(0x004a_a310, ni_t_map_base_shadow_scene_light_p_int_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004b_6740, globalfunc_update_is_of_class(Ptr, Ptr)),
        entry!(0x004b_c240, query_offset(Ptr) -> u32),
        entry!(0x004c_e340, inventorychanges_query(Ptr, u32, u32, u8, u8, u8, u8, i32, i32) -> f32),
        entry!(0x004d_61b0, construct(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x004d_7490, tvm_deleteitem_invoke_offset(Ptr)),
        entry!(0x004e_ddb0, destruct(Ptr, u32) -> Ptr),
        entry!(0x004e_dde0, destruct_2(Ptr, u32) -> Ptr),
        entry!(0x004e_de10, destruct_3(Ptr, u32) -> Ptr),
        entry!(0x004e_de40, destruct_4(Ptr, u32) -> Ptr),
        entry!(0x004e_df70, construct_2(Ptr, u16, u16) -> Ptr),
        entry!(0x004e_dfe0, construct_3(Ptr, u16, u16) -> Ptr),
        entry!(0x004f_90a0, bgs_addon_node_copy(Ptr, Ptr)),
        entry!(0x004f_9110, bgs_addon_node_compare(Ptr, Ptr) -> bool),
        entry!(
            0x004f_ecf0,
            bgstalkingactivator_invoke_activator_copy(Ptr, Ptr)
        ),
        entry!(0x004f_ed50, bgstalkingactivator_test_activator_differs(Ptr, Ptr) -> bool),
        entry!(0x004f_f070, bgs_talking_activator_add_mobile_object_extra(Ptr, Ptr) -> u32),
        entry!(0x0050_1a30, bgs_terminal_get_raw_difficulty(Ptr, u32) -> i32),
        entry!(0x0050_39f0, tesammo_query_offset(Ptr, u32) -> u16),
        entry!(
            0x0050_4340,
            tescasinochips_invoke_form_copy_all_components(Ptr, Ptr)
        ),
        entry!(0x0050_43b0, tescasinochips_test_form_compare_all_components(Ptr, Ptr) -> bool),
        entry!(0x0050_85b0, tes_flora_init_item(Ptr)),
        entry!(
            0x0050_8990,
            tesflora_invoke_form_copy_all_components(Ptr, Ptr)
        ),
        entry!(0x0050_8d90, get_step(Ptr, u32) -> u8),
        entry!(0x0050_9540, tesfurniture_test_compare_all_components(Ptr, Ptr) -> bool),
        entry!(0x0050_9b60, clear(Ptr, u8)),
        entry!(0x0050_9bd0, clear_2(Ptr, u8)),
        entry!(0x0050_9c40, clear_3(Ptr, u8)),
        entry!(0x0050_ad90, query_lev_creature_static(Ptr) -> u32),
        entry!(0x0050_b2e0, invoke_record(Ptr, u32)),
        entry!(0x0050_b370, query_lev_item_static(Ptr) -> u32),
        entry!(0x0050_b800, invoke_record_2(Ptr, u32)),
        entry!(0x0050_b8d0, query_lev_spell_static(Ptr) -> u32),
        entry!(0x0050_bcd0, invoke_record_3(Ptr, u32)),
        entry!(0x0050_c630, update_argument(Ptr, f32)),
        entry!(0x0050_c660, update_argument_2(Ptr, f32)),
        entry!(0x0050_c690, update_argument_3(Ptr, f32)),
        entry!(0x0050_e4f0, query_step(Ptr, u32) -> u16),
        entry!(
            0x0051_1d70,
            tes_object_anio_update_copy_all_components(Ptr, u32)
        ),
        entry!(0x0051_1dc0, tes_object_anio_test_compare_all_components(Ptr, u32) -> bool),
        entry!(0x0051_4470, query_step_2(Ptr, u32) -> u16),
        entry!(
            0x0051_4ed0,
            tesobjectbook_update_copy_all_components(Ptr, u32)
        ),
        entry!(0x0051_4f50, tesobjectbook_test_compare_all_components(Ptr, u32) -> bool),
        entry!(0x0051_5220, query_step_3(Ptr, u32) -> u16),
        entry!(
            0x0051_5fb0,
            tes_object_clot_invoke_copy_all_components(Ptr, u32)
        ),
        entry!(0x0051_5ff0, tes_object_clot_test_compare_all_components(Ptr, u32) -> bool),
        entry!(
            0x0051_6b60,
            tesobjectcont_update_copy_all_components(Ptr, u32)
        ),
        entry!(0x0051_6c10, tesobjectcont_test_compare_all_components(Ptr, u32) -> bool),
        entry!(
            0x0051_a4c0,
            tes_object_imod_invoke_copy_all_components(Ptr, u32)
        ),
        entry!(0x0051_a500, tes_object_imod_test_compare_all_components(Ptr, u32) -> bool),
        entry!(0x0051_a550, query_step_4(Ptr, u32) -> u16),
        entry!(0x0051_af50, tes_object_misc_invoke_get(Ptr, u32)),
        entry!(0x0051_afb0, tes_object_misc_test_get(Ptr, u32) -> bool),
        entry!(0x0051_b020, query_step_5(Ptr, u32) -> u16),
        entry!(0x0052_5700, tes_object_weap_get_fire_node(Ptr, Ptr) -> Ptr),
        entry!(0x0058_1fb0, tesweather_set_stride(Ptr, u32, u32)),
        entry!(0x0058_22a0, copy_component_get_stride(Ptr, u32) -> u32),
        entry!(
            0x0058_f740,
            bgsimpactdataset_update_allocate(Ptr, u32, u32, u32)
        ),
        entry!(0x0058_f7f0, bgsimpactdataset_get_stride(Ptr, i32) -> u32),
        entry!(0x0058_fb00, bgslistform_update_list_remove_all(Ptr)),
        entry!(
            0x0059_04a0,
            bgs_menu_icon_invoke_copy_all_components(Ptr, u32)
        ),
        entry!(0x0059_04e0, bgs_menu_icon_test_compare_all_components(Ptr, u32) -> bool),
        entry!(0x0059_22a0, bgsradiation_get_stage_count(u32) -> u32),
        entry!(0x0059_3240, construct_4(Ptr) -> Ptr),
        entry!(
            0x0059_ac20,
            tescaravan_update_form_copy_all_components(Ptr, Ptr)
        ),
        entry!(0x005e_9100, bgsnote_query(Ptr) -> u32),
        entry!(0x005e_9160, bgsnote_query_argument(Ptr) -> u32),
        entry!(0x005e_91d0, bgsnote_query_2(Ptr) -> u32),
        entry!(0x005e_9240, bgsnote_query_argument_2(Ptr) -> u32),
        entry!(0x005e_99f0, bgs_quest_perk_entry_compare(Ptr, Ptr) -> bool),
        entry!(0x005e_9d60, bgs_ability_perk_entry_compare(Ptr, Ptr) -> bool),
        entry!(0x005e_da60, clear_offset(Ptr) -> Ptr),
        entry!(0x005f_6000, clear_4(Ptr, u8)),
        entry!(0x005f_6060, clear_5(Ptr, u8)),
        entry!(0x005f_6570, clear_6(Ptr, u8)),
        entry!(0x005f_6cf0, tesclass_test_form_compare_all_components(Ptr, Ptr) -> bool),
        entry!(
            0x005f_6d70,
            tesclass_invoke_form_copy_all_components(Ptr, Ptr)
        ),
        entry!(0x005f_6e80, tes_class_set_tag_skill(Ptr, i32, i32)),
        entry!(0x005f_b180, tescreature_query_base_changed_size(Ptr, u32) -> u16),
        entry!(0x005f_c4f0, tes_eyes_set(Ptr, u8)),
        entry!(0x005f_c550, tes_eyes_clear(Ptr, u8)),
        entry!(0x005f_c5b0, tes_eyes_clear_2(Ptr, u8)),
        entry!(0x005f_d550, tesfaction_query_form_changed_size(Ptr, u32) -> u16),
        entry!(0x005f_da00, update_argument_4(Ptr, u32, u8)),
        entry!(0x005f_da50, update_argument_5(Ptr, u32, u8)),
        entry!(0x0060_0d40, bst_case_insensitive_string_map_idle_anim_root_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0060_0ee0, ni_t_map_base_idle_anim_root_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0060_0f10, ni_t_map_idle_anim_root_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0060_0f40, ni_t_string_template_map_idle_anim_root_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0060_0f70, destruct_5(Ptr, u32) -> Ptr),
        entry!(0x0060_0fa0, destruct_6(Ptr, u32) -> Ptr),
        entry!(0x0060_1070, destruct_7(Ptr, u32) -> Ptr),
        entry!(0x0060_3b50, tesnpc_query_get_sex(Ptr) -> Ptr),
        entry!(0x0060_4780, tesnpc_get_step(Ptr, i32) -> Ptr),
        entry!(0x0060_78e0, tesnpc_update_argument(Ptr, u32, u32)),
        entry!(0x0060_8da0, npc_data_query_mask(Ptr, u32) -> u16),
        entry!(0x0060_b900, tesnpc_initialize(Ptr, u32) -> Ptr),
        entry!(0x0061_1e30, tesrace_set_step(Ptr, i32, u8)),
        entry!(0x0061_3100, tesrace_get_step(Ptr, i32) -> u8),
        entry!(0x0061_3870, tesrace_get_stride(Ptr, i32) -> u32),
        entry!(0x0061_3890, tesrace_set_stride(Ptr, i32, u32)),
        entry!(0x0061_6500, tesreputation_update_memcpy(Ptr, u32)),
        entry!(0x0061_6570, tesreputation_test_data_address(Ptr, u32) -> bool),
        entry!(0x0061_a790, testopic_get_matching_info(Ptr, Ptr, u32, u32, u8, u32, u32) -> u32),
        entry!(0x0061_d6a0, testopicinfo_invoke_form(Ptr, u8)),
        entry!(0x0061_d8c0, testopicinfo_update(Ptr, u32, u32)),
        entry!(0x0064_4520, combat_formulas_get_power_attack_damage_multiplier(u32, u32) -> f32),
        entry!(0x0067_0540, actor_value_info_test_offset(Ptr, Ptr) -> bool),
        entry!(0x0067_b210, packagedatadialogue_construct(Ptr, f32, Ptr, u32, f32, u32, u32) -> Ptr),
        entry!(0x0067_c4b0, tes_patrol_package_data_copy(Ptr, Ptr)),
        entry!(0x0067_c500, tes_patrol_package_data_compare(Ptr, Ptr) -> bool),
        entry!(0x0067_c960, tes_use_item_package_data_compare(Ptr, Ptr) -> bool),
        entry!(0x0067_d1c0, tes_use_weapon_package_data_init_item(Ptr, u32)),
        entry!(0x0067_f600, package_location_compare(Ptr, Ptr) -> bool),
        entry!(0x0068_23d0, script_for_parameter(u32, Ptr) -> Ptr),
        entry!(0x0085_4e10, tessaveloadgame_destruct(Ptr)),
        entry!(0x0085_4ed0, changes_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0085_4fe0, tessaveloadgame_destruct_2(Ptr, u32) -> Ptr),
        entry!(0x0085_52e0, interior_cell_new_references_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0085_5410, exterior_cell_new_references_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0085_5580, numeric_id_buffer_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0085_7250, tessaveloadgame_destruct_3(Ptr, u32) -> Ptr),
        entry!(0x0085_7b50, tessaveloadgame_update_file_write(Ptr, Ptr, Ptr, u32) -> u32),
        entry!(0x0085_8700, tessaveloadgame_clear(Ptr, Ptr)),
        entry!(0x0085_a2e0, tes_save_load_game_delete_form(Ptr, Ptr)),
        entry!(0x0085_a450, tes_save_load_game_get_initial_data_save_size(Ptr, Ptr, u32) -> u16),
        entry!(
            0x0085_f850,
            tessaveloadgame_invoke_process_lists_fn(Ptr, bool)
        ),
        entry!(0x0085_fb80, tessaveloadgame_destruct_4(Ptr, u32) -> Ptr),
        entry!(0x0086_1cd0, tessaveloadgame_get_worldspace_id_array(Ptr, u16) -> u32),
        entry!(0x0086_4160, tessaveloadgame_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0086_41d0, tessaveloadgame_construct_2(Ptr, u32, u32) -> Ptr),
    ]
}
