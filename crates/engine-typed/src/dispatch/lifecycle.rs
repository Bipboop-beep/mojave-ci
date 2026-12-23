// The functions at 00b43db0 to 00b4dea0 are an altered version of zlib 1.2.1, Copyright (C)
// 1995-2003 Jean-loup Gailly and Mark Adler, zlib licence: see ../../LICENSE-zlib.
//! Object initialization, teardown, and member access.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 00802860
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_40: u32 = 0x40;
    e.mem.set_u32(this.addr() + OFFSET_40, 0);
    this
}

// Typed from 00802a00
pub fn object_get(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0u32
}

// Typed from 00802b20
pub fn construct_2(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const VTABLE: u32 = 0x0107_9170;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0080_2b80,
        crate::main_unit::methods::ni_t_map_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 008126e0
pub fn set_field_140(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET_140: u32 = 0x140;
    e.mem.set_u32(this.addr().wrapping_add(OFFSET_140), value);
}

// Typed from 00815300
pub fn construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0107_ac5c;
    const OFFSET_8: u32 = 8;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), 0u32)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), 0u32)
    );
    e.mem.set_u32(this.addr() + OFFSET_8, 0);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    this
}

// Typed from 00824060
pub fn get_field_11(e: &mut Engine, this: Ptr) -> u8 {
    const OFFSET_11: u32 = 0x11;
    e.mem.u8(this.addr() + OFFSET_11)
}

// Typed from 0083b770
pub fn query_member_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const SECOND_MEMBER: u32 = 0xc;
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(
            e,
            crate::word_as(this.addr().wrapping_add(SECOND_MEMBER))
        )
    );
    this
}

// Typed from 0083b7d0
pub fn invoke_member_destruct(e: &mut Engine, this: Ptr) {
    const SECOND_MEMBER: u32 = 0xc;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(
            e,
            crate::word_as(this.addr().wrapping_add(SECOND_MEMBER))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 0083da50
pub fn menu_topic_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const P_CURRENT_RESPONSE: u32 = 0x20;
    const P_QUEST: u32 = 0x14;
    const P_TOPIC: u32 = 0x28;
    const P_INFO: u32 = 0x18;
    const TEXT: u32 = 0x0101_1584;
    const B_INFO_REFUSAL: u32 = 9;
    const B_PERSUASION: u32 = 0xa;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.addr() + FIELD_C))
    );
    e.mem.set_u32(this.addr() + P_CURRENT_RESPONSE, 0);
    e.mem.set_u32(this.addr() + P_QUEST, 0);
    e.mem.set_u32(this.addr() + P_TOPIC, 0);
    e.mem.set_u32(this.addr() + P_INFO, 0);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this),
            crate::word_as(TEXT),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u8(this.addr() + B_INFO_REFUSAL, 0);
    e.mem.set_u8(this.addr() + B_PERSUASION, 0);
    this
}

// Typed from 00844840
pub fn destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0107_eca8;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let buckets = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 00844940
pub fn destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0107_ecc8;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let buckets = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 00844a40
pub fn destruct_3(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0107_ece8;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let buckets = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 00844e80
pub fn destruct_4(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0107_ed1c;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.addr().wrapping_add(OFFSET_8));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(table))
    );
}

// Typed from 00844fa0
pub fn bs_simple_array_destruct(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0107_ed50;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 0084b720
pub fn destruct_5(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0107_f4c8;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let block = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(block))
    );
}

// Typed from 0084fc50
pub fn initialize_field_2c(e: &mut Engine, this: Ptr, out: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const OFFSET_30: u32 = 0x30;
    const OFFSET_4: u32 = 4;
    let low = e.mem.u32(this.addr() + FIELD_2C);
    let high = e.mem.u32(this.addr() + OFFSET_30);
    e.mem.set_u32(out.addr(), low);
    e.mem.set_u32(out.addr() + OFFSET_4, high);
}

// Typed from 0084fda0
pub fn bs_string_t_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_D: u32 = 0xd;
    const FIELD_E: u32 = 0xe;
    const FIELD_F: u32 = 0xf;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_11: u32 = 0x11;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    const RECORD: u32 = 0xffff_ffff;
    const FIELD_1C: u32 = 0x1c;
    const OFFSET_20: u32 = 0x20;
    const OFFSET_24: u32 = 0x24;
    const OFFSET_25: u32 = 0x25;
    const OFFSET_26: u32 = 0x26;
    const OFFSET_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const OFFSET_30: u32 = 0x30;
    let t = this.addr();
    e.mem.set_u32(t, 0);
    e.mem.set_u32(t + OFFSET_4, 0);
    e.mem.set_u32(t + OFFSET_8, 0);
    e.mem.set_u8(t + FIELD_C, 0);
    e.mem.set_u8(t + FIELD_D, 0);
    e.mem.set_u8(t + FIELD_E, 0);
    e.mem.set_u8(t + FIELD_F, 0);
    e.mem.set_u8(t + OFFSET_10, 0);
    e.mem.set_u8(t + OFFSET_11, 0);
    e.mem.set_u32(t + OFFSET_14, 0);
    e.mem.set_u32(t + OFFSET_18, RECORD);
    e.mem.set_u8(t + FIELD_1C, 0);
    e.mem.set_u32(t + OFFSET_20, 0);
    e.mem.set_u8(t + OFFSET_24, 1);
    e.mem.set_u8(t + OFFSET_25, 0);
    e.mem.set_u8(t + OFFSET_26, 0);
    e.mem.set_u32(t + OFFSET_28, 0);
    e.mem.set_u32(t + FIELD_2C, 0);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(t + OFFSET_30))
    );
    this
}

// Typed from 0084fe50
pub fn bs_string_t_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET_14: u32 = 0x14;
    const OFFSET_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0085_1540,
        crate::save::manager_ops::fn_00851540(e, crate::word_as(this))
    );
    let block = e.mem.u32(this.addr() + OFFSET_14);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(block))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this.addr() + OFFSET_30))
    );
}

// Typed from 0084ff30
pub fn invoke_base_path(e: &mut Engine, _this: Ptr, path: u32) {
    const PATH_SIZE: u32 = 0x104;
    const LOCAL_SAVE_PATH_SETTING: u32 = 0x011c_3f74;
    let base = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c110,
        crate::cell_refs::fields::renderer_return_constant_1(e)
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(path),
            crate::word_as(PATH_SIZE),
            crate::word_as(base)
        )
    );
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(LOCAL_SAVE_PATH_SETTING))
    );
    let text = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text)); words text; unused 0u32);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d50,
        crate::crt::game_wrappers::strcat_s(
            e,
            crate::word_as(path),
            crate::word_as(PATH_SIZE),
            crate::word_as(text)
        )
    );
    e.call(0x00fd_f0b8, &args![path, 0u32]);
}

// Typed from 00864100
pub fn destruct_6(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0108_1fc8;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE);
    let block = e.mem.u32(this.addr() + OFFSET_4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(block))
    );
}

// Typed from 0086d580
pub fn get_object(_e: &mut Engine) -> u32 {
    const OBJECT: u32 = 0x011c_6fc8;
    OBJECT
}

// Typed from 0087d480
pub fn destruct_7(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0108_40e4;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::magic::FAMILY, 0x006c_6200, crate::magic::methods::magicshaderhiteffect_update_array_destruct_items(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 0088b0a0
pub fn set_value_offset(e: &mut Engine, this: Ptr, value: u32) {
    const VALUE_OFFSET: u32 = 0x520;
    e.mem.set_u32(this.addr() + VALUE_OFFSET, value);
}

// Typed from 008a8150
pub fn set_field_1c(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD_1C: u32 = 0x1c;
    e.mem.set_u8(this.addr() + FIELD_1C, value);
}

// Typed from 008c7250
pub fn construct_4(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT_3: u32 = 0x14;
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0086_c6a0,
        crate::main_unit::unit::fn_0086c6a0(
            e,
            crate::word_as(this),
            0u32,
            crate::word_as(ARGUMENT_3)
        )
    );
    this
}

// Typed from 0097ce90
pub fn combat_action_activate_combat_item_construct(e: &mut Engine, this: Ptr, kind: u32) -> Ptr {
    const ACTIVATE_COMBAT_ITEM_VTABLE: u32 = 0x0108_cd74;
    const ARGUMENT_2: u32 = 0xd;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0097_9bd0,
        crate::ai::actor_state::combat_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    e.mem.set_u32(this.addr(), ACTIVATE_COMBAT_ITEM_VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0098_4390,
        crate::dispatch::forward::run_forward_to_member_list_add(
            e,
            crate::word_as(this),
            1u32,
            crate::word_as(u32::MAX)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0097_adc0,
        crate::dispatch::forward::forward_to_member_list_add(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(u32::MAX)
        )
    );
    this
}

// Typed from 009d9f00
pub fn get_field_144(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_144: u32 = 0x144;
    e.mem.u32(this.addr().wrapping_add(OFFSET_144))
}

// Typed from 009f9f40
pub fn c_async_reader_get_e_notimpl(_e: &mut Engine, _unused_0: u32, _unused_1: u32) -> u32 {
    const E_NOTIMPL: u32 = 0x8000_4001;
    E_NOTIMPL
}

// Typed from 009fa4d0
pub fn clear_field_24(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_24: u32 = 0x24;
    e.mem.set_u8(this.addr().wrapping_add(OFFSET_24), 0);
    0u32
}

// Typed from 009faba0
pub fn e_notimpl_get_e_notimpl(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    const E_NOTIMPL: u32 = 0x8000_4001;
    E_NOTIMPL
}

// Typed from 009fce60
pub fn interlocked_increment_construct(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    const OBJECT_COUNT: u32 = 0x011f_3298;
    e.call(0x00fd_f1c0, &args![OBJECT_COUNT]);
    this
}

// Typed from 009fcfc0
pub fn construct_5(e: &mut Engine, this: Ptr, manual_reset: u32) -> Ptr {
    let event = e
        .call(0x00fd_f0cc, &args![0u32, manual_reset, 0u32, 0u32])
        .u32();
    e.mem.set_u32(this.addr(), event);
    this
}

// Typed from 009fea24
pub fn read_global_library_first_cell(e: &mut Engine) -> u32 {
    const LIBRARY_FIRST_CELL: u32 = 0x011a_6224;
    e.mem.u32(LIBRARY_FIRST_CELL)
}

// Typed from 00a235d0
pub fn object_get_2(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    1u32
}

// Typed from 00a23a30
pub fn get_word_1b08(e: &mut Engine, this: Ptr) -> u32 {
    const WORD_1B08: u32 = 0x1b08;
    e.mem.u32(this.addr() + WORD_1B08)
}

// Typed from 00a25870
pub fn read_global_flag(e: &mut Engine) -> u8 {
    const FLAG: u32 = 0x011f_3630;
    e.mem.u8(FLAG)
}

// Typed from 00a25d70
pub fn object_get_3(_e: &mut Engine, _this: u32) -> u32 {
    0u32
}

// Typed from 00a25d80
pub fn object_get_4(_e: &mut Engine, _this: u32) -> bool {
    false
}

// Typed from 00a25da0
pub fn object_get_5(_e: &mut Engine, _this: u32) -> bool {
    false
}

// Typed from 00a25fc0
pub fn object_get_6(_e: &mut Engine) -> bool {
    false
}

// Typed from 00a26010
pub fn object_get_7(_e: &mut Engine, _this: u32) -> bool {
    true
}

// Typed from 00a262d0
pub fn construct_6(e: &mut Engine, this: u32, owner: u32) -> u32 {
    const OFFSET_38: u32 = 0x38;
    e.mem.set_u32(this, owner);
    let ticks = e.call(0x00fd_f060, &args![]).u32();
    e.mem.set_u32(this + OFFSET_38, ticks);
    this
}

// Typed from 00a29640
pub fn ni_color_a_invoke_load_base(e: &mut Engine, this: Ptr, stream: Ptr) {
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a3_da20,
        crate::dispatch::object_callbacks::ni_stream_update_2(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    {
        let arg0 = this.addr() + OFFSET_4;
        let arg1 = stream;
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_9800, crate::nimain::color::color_a_load_binary(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
}

// Typed from 00a29660
pub fn ni_color_a_query_save_base(e: &mut Engine, stream: Ptr, key: Ptr) -> u32 {
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::anim_keys::FAMILY,
        0x00a3_da50,
        crate::anim_keys::key_ops::stream_write_u32(e, stream, key)
    );
    { let arg0 = key.addr() + OFFSET_4; let arg1 = stream; engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_98a0, crate::nimain::color::color_a_save_binary(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1) }
        .u32()
}

// Typed from 00a31240
pub fn load_binary_get_field_4(e: &mut Engine, this: u32) -> u32 {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const DEFAULT_BYTE: u32 = 0x0109_6968;
    const FIELD_C: u32 = 0xc;
    const FIELD_D: u32 = 0xd;
    const VALUE: u8 = 0xff;
    e.mem.set_u32(this, 0);
    e.mem.set_u32(this + OFFSET_4, 0);
    e.mem.set_u32(this + OFFSET_8, 0);
    let byte = e.mem.u8(DEFAULT_BYTE);
    e.mem.set_u8(this + FIELD_C, byte);
    e.mem.set_u8(this + FIELD_D, VALUE);
    this
}

// Typed from 00a31680
pub fn id_tag_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const STATIC_FIXED_STRING: u32 = 0x011f_49e0;
    let s = STATIC_FIXED_STRING;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a3_12d0,
        crate::animation::controller_sequence::fn_00a312d0(
            e,
            crate::word_as(this),
            crate::word_as(s),
            crate::word_as(s),
            crate::word_as(s),
            crate::word_as(s),
            crate::word_as(s)
        )
    ))
    .ptr::<()>()
}

// Typed from 00a57640
pub fn ni_float_interp_controller_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const NI_FLOAT_INTERP_CONTROLLER_VTABLE: u32 = 0x0109_ab44;
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a3_8e00,
        crate::animation::bool_interp_controller::fn_00a38e00(e, crate::word_as(this))
    );
    e.mem
        .set_u32(this.addr(), NI_FLOAT_INTERP_CONTROLLER_VTABLE);
    this
}

// Typed from 00a57790
pub fn ni_bool_interp_controller_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const NI_BOOL_INTERP_CONTROLLER_VTABLE: u32 = 0x0109_ac54;
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a3_8e00,
        crate::animation::bool_interp_controller::fn_00a38e00(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), NI_BOOL_INTERP_CONTROLLER_VTABLE);
    this
}

// Typed from 00a84c60
pub fn construct_7(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u16(this, 0);
    this
}

// Typed from 00a84c90
pub fn ni_skin_data_bone_data_bone_data(e: &mut Engine, this: Ptr) -> Ptr {
    const BONE_VERT_DATA: u32 = 0x44;
    const BONE_VERTS: u32 = 0x48;
    e.mem.set_u32(this.addr() + BONE_VERT_DATA, 0);
    e.mem.set_u16(this.addr() + BONE_VERTS, 0);
    this
}

// Typed from 00a8f440
pub fn ni_shader_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const NI_REF_OBJECT_VTABLE: u32 = 0x0101_dce4;
    const OFFSET_4: u32 = 4;
    const NI_REF_OBJECT_COUNT: u32 = 0x011f_4400;
    const NI_SHADER_VTABLE: u32 = 0x0109_f584;
    const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    let base = this.addr();
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(base + OFFSET_4, 0);
    e.call(0x00fd_f1c0, &args![NI_REF_OBJECT_COUNT]);
    e.mem.set_u32(base, NI_SHADER_VTABLE);
    let empty = e.mem.u32(FIXED_STRING_EMPTY);
    e.mem.set_u32(base + OFFSET_8, empty);
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u8(base + OFFSET_10, 0);
    this
}

// Typed from 00a950e0
pub fn ni_specular_property_get_u32(_e: &mut Engine, _this: u32) -> u32 {
    const VALUE: u32 = 9;
    VALUE
}

// Typed from 00a99c40
pub fn ni_extra_data_update_extra_data_copy_members(
    e: &mut Engine,
    this: Ptr,
    clone: Ptr,
    cloning: Ptr,
) {
    const FIELD_C: u32 = 0xc;
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b330,
        crate::nimain::extra_data::copy_members(e, this, clone, cloning.addr())
    );
    let value = e.mem.u32(this.addr() + FIELD_C);
    e.mem.set_u32(clone.addr() + FIELD_C, value);
}

// Typed from 00a9be80
pub fn ni_shader_constant_map_construct(e: &mut Engine, this: Ptr, program_type: u32) -> Ptr {
    const NI_REF_OBJECT_VTABLE: u32 = 0x0101_dce4;
    const OFFSET_4: u32 = 4;
    const NI_REF_OBJECT_COUNT: u32 = 0x011f_4400;
    const OFFSET_8: u32 = 8;
    const CONSTANT_MAP_VTABLE: u32 = 0x010a_1478;
    let base = this.addr();
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(base + OFFSET_4, 0);
    e.call(0x00fd_f1c0, &args![NI_REF_OBJECT_COUNT]);
    e.mem.set_u32(base + OFFSET_8, program_type);
    e.mem.set_u32(base, CONSTANT_MAP_VTABLE);
    this
}

// Typed from 00aa1d10
pub fn ni_mem_stream_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const BASE_VTABLE: u32 = 0x010a_24b8;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_4: u32 = 4;
    let base = this.addr();
    e.mem.set_u32(base, BASE_VTABLE);
    e.mem.set_u32(base + OFFSET_8, 0);
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + OFFSET_4, 0);
    this
}

// Typed from 00aa1d30
pub fn ni_mem_stream_destruct(e: &mut Engine, this: Ptr) {
    const BASE_VTABLE: u32 = 0x010a_24b8;
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00aa1d40
pub fn read_global_endian_flag(e: &mut Engine) -> u8 {
    const ENDIAN_FLAG: u32 = 0x011f_607c;
    e.mem.u8(ENDIAN_FLAG)
}

// Typed from 00aaa650
pub fn bs_save_data_system_utility_get(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    0u32
}

// Typed from 00aaa6d0
pub fn object_get_8(_e: &mut Engine, this: u32) -> u32 {
    this
}

// Typed from 00ad7000
pub fn bs_audio_destruct(e: &mut Engine, this: Ptr) {
    const BS_AUDIO_VTABLE: u32 = 0x010a_323c;
    const BS_AUDIO_SYNCH_TIMER: u32 = 0x14;
    e.mem.set_u32(this.addr(), BS_AUDIO_VTABLE);
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_a0d0,
        crate::bs_audio::win_audio::fn_00aea0d0(
            e,
            crate::word_as(this.addr() + BS_AUDIO_SYNCH_TIMER)
        )
    );
}

// Typed from 00afe9f0
pub fn construct_8(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const SIMPLE_ARRAY_OF_STRINGS_VTABLE: u32 = 0x0104_72d0;
    e.mem.set_u32(this.addr(), SIMPLE_ARRAY_OF_STRINGS_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(
            e,
            crate::word_as(this),
            crate::word_as(size),
            crate::word_as(size)
        )
    );
    this
}

// Typed from 00aff090
pub fn close_handle_query_close_handle(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_10: u32 = 0x10;
    let handle = e.mem.u32(this.addr() + OFFSET_10);
    e.call(0x00fd_f07c, &args![handle]).u32()
}

// Typed from 00b01340
pub fn bs_file_cache_get(_e: &mut Engine, _this: u32, _unused_1: u32, _unused_2: u32) -> u32 {
    0u32
}

// Typed from 00b01350
pub fn bs_file_cache_get_2(_e: &mut Engine, _this: u32, _unused_1: u32) -> bool {
    false
}

// Typed from 00b02e20
pub fn s_textures_initialize_m_ui_leaf_texture_count(e: &mut Engine, this: Ptr) -> Ptr {
    const M_UI_LEAF_TEXTURE_COUNT: u32 = 4;
    const M_P_LEAF_TEXTURE_FILENAMES: u32 = 8;
    const M_UI_FROND_TEXTURE_COUNT: u32 = 0xc;
    const M_P_FROND_TEXTURE_FILENAMES: u32 = 0x10;
    const M_P_COMPOSITE_FILENAME: u32 = 0x14;
    const M_P_SELF_SHADOW_FILENAME: u32 = 0x18;
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + M_UI_LEAF_TEXTURE_COUNT, 0);
    e.mem.set_u32(this.addr() + M_P_LEAF_TEXTURE_FILENAMES, 0);
    e.mem.set_u32(this.addr() + M_UI_FROND_TEXTURE_COUNT, 0);
    e.mem.set_u32(this.addr() + M_P_FROND_TEXTURE_FILENAMES, 0);
    e.mem.set_u32(this.addr() + M_P_COMPOSITE_FILENAME, 0);
    e.mem.set_u32(this.addr() + M_P_SELF_SHADOW_FILENAME, 0);
    this
}

// Typed from 00b02e80
pub fn s_textures_release(e: &mut Engine, this: Ptr) {
    const M_P_LEAF_TEXTURE_FILENAMES: u32 = 8;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const M_P_FROND_TEXTURE_FILENAMES: u32 = 0x10;
    const M_P_COMPOSITE_FILENAME: u32 = 0x14;
    const M_P_SELF_SHADOW_FILENAME: u32 = 0x18;
    let leaves = e.mem.u32(this.addr() + M_P_LEAF_TEXTURE_FILENAMES);
    e.call(0x00aa_4060, &args![MEMORY_MANAGER, leaves]);
    e.mem.set_u32(this.addr() + M_P_LEAF_TEXTURE_FILENAMES, 0);
    let fronds = e.mem.u32(this.addr() + M_P_FROND_TEXTURE_FILENAMES);
    e.call(0x00aa_4060, &args![MEMORY_MANAGER, fronds]);
    e.mem.set_u32(this.addr() + M_P_FROND_TEXTURE_FILENAMES, 0);
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + M_P_COMPOSITE_FILENAME, 0);
    e.mem.set_u32(this.addr() + M_P_SELF_SHADOW_FILENAME, 0);
}

// Typed from 00b45bd0
pub fn install_table(e: &mut Engine, state: u32) {
    const OFFSET_44: u32 = 0x44;
    const FIXED_LENGTH_CODES: u32 = 0x010a_5a98;
    const FIELD_4C: u32 = 0x4c;
    const VALUE: u32 = 9;
    const OFFSET_48: u32 = 0x48;
    const FIXED_DISTANCE_CODES: u32 = 0x010a_6298;
    const OFFSET_50: u32 = 0x50;
    const VALUE_2: u32 = 5;
    e.mem.set_u32(state + OFFSET_44, FIXED_LENGTH_CODES);
    e.mem.set_u32(state + FIELD_4C, VALUE);
    e.mem.set_u32(state + OFFSET_48, FIXED_DISTANCE_CODES);
    e.mem.set_u32(state + OFFSET_50, VALUE_2);
}

// Typed from 00b48ee0
pub fn get_vtable(_e: &mut Engine) -> u32 {
    const VTABLE: u32 = 0x011a_d714;
    VTABLE
}

// Typed from 00b4a060
pub fn get_crc_table(_e: &mut Engine) -> u32 {
    const CRC_TABLE: u32 = 0x010a_6550;
    CRC_TABLE
}

// Typed from 00b4f540
pub fn invoke_render_step(e: &mut Engine, a: u32, b: u32, c: u32, d: u32) {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b9_7d20,
        crate::shader::image_setup::scissor(
            e,
            crate::word_as(a),
            crate::word_as(b),
            crate::word_as(c),
            crate::word_as(d),
            crate::word_as(1u32)
        )
    );
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b9_84f0, crate::shader::scissor_state::enable(e, crate::word_as(1u32), crate::word_as(1u32)); words 1u32, 1u32);
}

// Typed from 00b71410
pub fn destruct_8(e: &mut Engine, this: Ptr) {
    const DESTRUCTED_VTABLE: u32 = 0x010a_e7b0;
    const OFFSET_60: u32 = 0x60;
    e.mem.set_u32(this.addr(), DESTRUCTED_VTABLE);
    let list = this.addr() + OFFSET_60;
    engine_core::typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, crate::word_as(list))
    );
    engine_core::typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, crate::word_as(list))
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_a0e0,
        crate::shader::effects::property_destroy(e, crate::word_as(this))
    );
}

// Typed from 00b71440
pub fn ni_rtti_get_lighting_property_rtti(_e: &mut Engine) -> u32 {
    const LIGHTING_PROPERTY_RTTI: u32 = 0x011f_a560;
    LIGHTING_PROPERTY_RTTI
}

// Typed from 00b79db0
pub fn bs_shader_initialize_field_60(e: &mut Engine, this: Ptr, pass: u32, first_pass: u8) {
    const OFFSET_60: u32 = 0x60;
    const OFFSET_64: u32 = 0x64;
    e.mem.set_u32(this.addr() + OFFSET_60, pass);
    e.mem.set_u8(this.addr() + OFFSET_64, first_pass);
}

// Typed from 00b79dd0
pub fn get_rtti_get_record(_e: &mut Engine) -> Ptr {
    const RECORD: u32 = 0x011f_ed88;
    Ptr::<()>::new(RECORD)
}

// Typed from 00ba8630
pub fn ni_rtti_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const SPEEDTREE_BILLBOARD_VTABLE: u32 = 0x010b_8330;
    const OFFSET_58: u32 = 0x58;
    const FIELD_1C: u32 = 0x1c;
    const VALUE: u32 = 0xb;
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_6f50,
        crate::shader::lighting_textures::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), SPEEDTREE_BILLBOARD_VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_58, 1);
    e.mem.set_u32(this.addr() + FIELD_1C, VALUE);
    this
}

// Typed from 00ba8670
pub fn is_equal_test_base_slot_5_c(e: &mut Engine, this: Ptr, other: u32) -> bool {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_65c0,
        crate::shader::lighting_slots::equal(e, crate::word_as(this), crate::word_as(other))
    );
    false
}

// Typed from 00ba8680
pub fn ni_rtti_get_speedtree_billboard_rtti(_e: &mut Engine) -> u32 {
    const SPEEDTREE_BILLBOARD_RTTI: u32 = 0x0120_043c;
    SPEEDTREE_BILLBOARD_RTTI
}

// Typed from 00bc3100
pub fn bs_material_emittance_mult_controller_get_rtti(_e: &mut Engine) -> u32 {
    const EMITTANCE_MULT_RTTI: u32 = 0x0120_1f90;
    EMITTANCE_MULT_RTTI
}

// Typed from 00bc3340
pub fn bs_refraction_fire_period_controller_get_rtti(_e: &mut Engine) -> u32 {
    const FIRE_PERIOD_RTTI: u32 = 0x0120_1f9c;
    FIRE_PERIOD_RTTI
}

// Typed from 00bc3610
pub fn bs_refraction_strength_controller_get_rtti(_e: &mut Engine) -> u32 {
    const REFRACTION_STRENGTH_RTTI: u32 = 0x0120_1fa8;
    REFRACTION_STRENGTH_RTTI
}

// Typed from 00bc3750
pub fn volumetric_fog_shader_property_query_shader_property_load(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
) -> u32 {
    const OFFSET_60: u32 = 0x60;
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_92c0,
        crate::shader::base_property::load(e, crate::word_as(this), crate::word_as(stream))
    );
    { let arg0 = this.addr() + OFFSET_60; let arg1 = stream; engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_9800, crate::nimain::color::color_a_load_binary(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1) }
        .u32()
}

// Typed from 00bc3780
pub fn volumetric_fog_shader_property_query_shader_property_save(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
) -> u32 {
    const OFFSET_60: u32 = 0x60;
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_9380,
        crate::shader::base_property::save(e, crate::word_as(this), crate::word_as(stream))
    );
    { let arg0 = this.addr() + OFFSET_60; let arg1 = stream; engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_98a0, crate::nimain::color::color_a_save_binary(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1) }
        .u32()
}

// Typed from 00bc37a0
pub fn volumetric_fog_shader_property_get_fog_rtti(_e: &mut Engine) -> u32 {
    const FOG_RTTI: u32 = 0x0120_1fb0;
    FOG_RTTI
}

// Typed from 00bc3ba0
pub fn hair_shader_property_get_hair_rtti(_e: &mut Engine) -> u32 {
    const HAIR_RTTI: u32 = 0x0120_1fb8;
    HAIR_RTTI
}

// Typed from 00be08e0
pub fn test_pass_step(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_5C: u32 = 0x5c;
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_04d0,
        crate::shader::decal_passes::new_pass(
            e,
            crate::word_as(this.addr().wrapping_add(FIELD_5C))
        )
    );
    true
}

// Typed from 00be08f0
pub fn ni_d3_d_pixel_shader_construct(e: &mut Engine, this: Ptr, program: u32) -> Ptr {
    const PIXEL_SHADER_KIND: u32 = 2;
    const PIXEL_SHADER_VTABLE: u32 = 0x010e_f7d4;
    const PIXEL_SHADER_EXTRA: u32 = 0x2c;
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_97d0,
        crate::shader::d3d_shader_interface::program_construct(
            e,
            this,
            Ptr::new(program),
            PIXEL_SHADER_KIND
        )
    );
    e.mem.set_u32(this.addr(), PIXEL_SHADER_VTABLE);
    e.mem.set_u32(this.addr() + PIXEL_SHADER_EXTRA, 0);
    this
}

// Typed from 00c04d20
pub fn effect_cinematic_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_58: u32 = 0x58;
    const OFFSET_64: u32 = 0x64;
    const VTABLE: u32 = 0x010b_cae8;
    const FIELD_5C: u32 = 0x5c;
    const VTABLE_2: u32 = 0x011a_e684;
    const OFFSET_60: u32 = 0x60;
    const VTABLE_3: u32 = 0x011a_e694;
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(this))
    );
    e.mem.set_u8(base + OFFSET_58, 0);
    e.mem.set_u32(base + OFFSET_64, 0);
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + FIELD_5C, VTABLE_2);
    e.mem.set_u32(base + OFFSET_60, VTABLE_3);
    this
}

// Typed from 00c04d50
pub fn initialize_field_58(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET_58: u32 = 0x58;
    const OFFSET_5: u32 = 5;
    const FIELD_5C: u32 = 0x5c;
    let base = this.addr();
    let flag = e.mem.u8(base + OFFSET_58);
    e.mem.set_u8(base + OFFSET_5, flag);
    e.mem.set_u32(base + FIELD_5C, value);
}

// Typed from 00c05420
pub fn effect_refraction_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_58: u32 = 0x58;
    const VTABLE: u32 = 0x010b_cb18;
    const FIELD_5C: u32 = 0x5c;
    const ARGUMENT_2: u32 = 0x10;
    const ARGUMENT_3: u32 = 2;
    const TEXTURE_CONSTRUCT: u32 = 0x004e_bb70;
    const TEXTURE_DESTRUCT: u32 = 0x00ba_3a00;
    const EFFECT_TEXTURES: u32 = 0x28;
    const ARGUMENT_2_2: u32 = 4;
    let base = this.addr();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base + OFFSET_58, 0);
    e.mem.set_u32(base, VTABLE);
    e.call(
        0x00ec_782f,
        &args![
            base + FIELD_5C,
            ARGUMENT_2,
            ARGUMENT_3,
            TEXTURE_CONSTRUCT,
            TEXTURE_DESTRUCT
        ],
    );
    {
        let arg0 = base + EFFECT_TEXTURES;
        let arg1 = ARGUMENT_2_2;
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a9_0180, crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    this
}

// Typed from 00c1a3a0
pub fn get_rtti_get_ptr(_e: &mut Engine) -> Ptr {
    const RECORD: u32 = 0x0120_24b8;
    Ptr::<()>::new(RECORD)
}

// Typed from 00c1a480
pub fn ni_tri_strips_ov2(e: &mut Engine, this: Ptr, data: Ptr) -> Ptr {
    const VTABLE: u32 = 0x010b_cc90;
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_1cc0, crate::nimain::tri_strips::construct_with_data(e, crate::word_as(this), crate::word_as(data)); registers this, data);
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00c1a640
pub fn set_field_c4(e: &mut Engine, this: Ptr, value: u16) {
    const FIELD_C4: u32 = 0xc4;
    e.mem.set_u16(this.addr().wrapping_add(FIELD_C4), value);
}

// Typed from 00c1a650
pub fn tall_grass_tri_shape_get_grass_shape_rtti(_e: &mut Engine) -> u32 {
    const GRASS_SHAPE_RTTI: u32 = 0x0120_24c0;
    GRASS_SHAPE_RTTI
}

// Typed from 00c1a660
pub fn tall_grass_tri_shape_construct(e: &mut Engine, this: Ptr, data: u32) -> Ptr {
    const GRASS_SHAPE_VTABLE: u32 = 0x010b_cdc8;
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_4480, crate::nimain::tri_shape::construct_with_data(e, crate::word_as(this), crate::word_as(data)); registers this, data);
    e.mem.set_u32(this.addr(), GRASS_SHAPE_VTABLE);
    this
}

// Typed from 00c1a680
pub fn tall_grass_tri_shape_query_bound_update(e: &mut Engine, this: Ptr) -> u32 {
    const WORLD_BOUND: u32 = 0x20;
    const LOCAL_BOUND: u32 = 0xc8;
    const OFFSET_68: u32 = 0x68;
    let world = e.mem.u32(this.addr() + WORLD_BOUND);
    engine_core::typed_call!(crate::culling::FAMILY, 0x00a7_fdd0, crate::culling::update::bound_update(e, crate::word_as(world), crate::word_as(this.addr() + LOCAL_BOUND), crate::word_as(this.addr() + OFFSET_68)); registers world, this.addr() + LOCAL_BOUND, this.addr() + OFFSET_68)
    .u32()
}

// Typed from 00c64c30
pub fn object_get_9(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> bool {
    false
}

// Typed from 00c64fc0
pub fn object_get_10(_e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    this
}

// Typed from 00c65680
pub fn attach_point_array_dtor(e: &mut Engine, this: Ptr) {
    const ARRAY_BASE_VTABLE: u32 = 0x010c_3a08;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), ARRAY_BASE_VTABLE);
    let base = e.mem.u32(this.addr() + OFFSET_4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(base))
    );
}

// Typed from 00c657e0
pub fn get_u32(_e: &mut Engine, _this: Ptr) -> u32 {
    const RECORD: u32 = 0x0120_43f0;
    RECORD
}

// Typed from 00c90350
pub fn object_get_11(_e: &mut Engine, _this: Ptr) -> u32 {
    0u32
}

// Typed from 00c9d8b0
pub fn get_u32_2(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    const RECORD: u32 = 0xffff_ffff;
    RECORD
}

// Typed from 00ca95e0
pub fn hk_base_object_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const VTABLE: u32 = 0x010c_8198;
    const VTABLE_HK_BASE_OBJECT: u32 = 0x0102_e388;
    let base = this.addr();
    let referenced = e.mem.u32(base + FIELD_C);
    e.mem.set_u32(base, VTABLE);
    e.call(0x00c9_05b0, &args![referenced]);
    e.mem.set_u32(base, VTABLE_HK_BASE_OBJECT);
}

// Typed from 00ca9600
pub fn get_field_10(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_10: u32 = 0x10;
    e.mem.u32(this.addr() + OFFSET_10)
}

// Typed from 00cac900
pub fn get_field_74(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_74: u32 = 0x74;
    Ptr::<()>::new(this.addr().wrapping_add(OFFSET_74))
}

// Typed from 00cc1280
pub fn get_static_object_address(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8590;
    RECORD
}

// Typed from 00d2c7e0
pub fn hkp_action_construct(e: &mut Engine, this: Ptr, argument: u32) -> Ptr {
    const VTABLE_HKP_ACTION: u32 = 0x010c_c2fc;
    const OFFSET_14: u32 = 0x14;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_HKP_ACTION);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a70,
        crate::havok::fields::hkstringptr_return_self(
            e,
            crate::word_as(base + OFFSET_14),
            crate::word_as(argument)
        )
    );
    this
}

// Typed from 00d54e60
pub fn bhk_height_field_shape_dtor(e: &mut Engine, this: Ptr) {
    const VTABLE_BHK_HEIGHT_FIELD_SHAPE: u32 = 0x010c_a5c4;
    const HEIGHT_FIELD_COUNT: u32 = 0x0126_8f8c;
    e.mem.set_u32(this.addr(), VTABLE_BHK_HEIGHT_FIELD_SHAPE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(HEIGHT_FIELD_COUNT);
    e.mem.set_u32(HEIGHT_FIELD_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4c50,
        crate::havok::lifecycle::bhk_shape_destructor(e, crate::word_as(this))
    );
}

// Typed from 00d87910
pub fn hk_semaphore_clear(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    this
}

// Typed from 00e687a0
pub fn ni_dx9_source_texture_data_construct(
    e: &mut Engine,
    this: Ptr,
    texture: Ptr,
    renderer: Ptr,
) -> Ptr {
    const M_B_REPLACEMENT_DATA: u32 = 0x6c;
    const M_B_MIPMAP: u32 = 0x6d;
    const M_UI_FORMATTED_SIZE: u32 = 0x70;
    const SOURCE_TEXTURE_DATA_VTABLE: u32 = 0x010e_d37c;
    const M_SP_PALETTE: u32 = 0x74;
    const M_UI_LEVELS_SKIPPED: u32 = 0x78;
    const M_UI_SOURCE_REV_ID: u32 = 0x7c;
    const M_UI_PAL_REV_ID: u32 = 0x80;
    let _: Ptr = engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e8_a260,
        crate::shader::d3d_texture_data::texture_data_construct(
            e,
            this,
            texture.addr(),
            renderer.addr(),
        )
    );
    e.mem.set_u8(this.addr() + M_B_REPLACEMENT_DATA, 0);
    e.mem.set_u8(this.addr() + M_B_MIPMAP, 0);
    e.mem.set_u32(this.addr() + M_UI_FORMATTED_SIZE, 0);
    e.mem.set_u32(this.addr(), SOURCE_TEXTURE_DATA_VTABLE);
    e.mem.set_u32(this.addr() + M_SP_PALETTE, 0);
    e.mem.set_u32(this.addr() + M_UI_LEVELS_SKIPPED, 0);
    e.mem.set_u32(this.addr() + M_UI_SOURCE_REV_ID, 0);
    e.mem.set_u32(this.addr() + M_UI_PAL_REV_ID, 0);
    this
}

// Typed from 00e687e0
pub fn ni_dx9_source_texture_data_set_field_64(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET_64: u32 = 0x64;
    e.mem.set_u32(this.addr() + OFFSET_64, value);
}

// Typed from 00e68820
pub fn ni_dx9_source_texture_data_get_field_74(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_74: u32 = 0x74;
    e.mem.u32(this.addr() + OFFSET_74)
}

// Typed from 00e80610
pub fn initialize_global_object(e: &mut Engine, this: u32) {
    const GLOBAL_OBJECT: u32 = 0x0126_f74c;
    const OFFSET_38: u32 = 0x38;
    e.mem.set_u32(GLOBAL_OBJECT, 0);
    e.mem.set_u32(this + OFFSET_38, 0);
}

// Typed from 00e80630
pub fn invoke_release_first(e: &mut Engine) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00e8_03f0,
        crate::dispatch::methods::memory_manager_initialize_globals(e)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00e7_ed80,
        crate::dispatch::methods::initialize_globals_5(e)
    );
}

// Typed from 00ec1a00
pub fn interlocked_increment_release(e: &mut Engine, this: Ptr) {
    const OFFSET_30: u32 = 0x30;
    const OFFSET_4: u32 = 4;
    const FIELD_3C: u32 = 0x3c;
    let counter = this.addr().wrapping_add(OFFSET_30);
    let semaphore = e.mem.u32(counter.wrapping_add(OFFSET_4));
    e.call(0x00fd_f1b4, &args![semaphore, 1u32, 0u32]);
    e.call(0x00fd_f1c0, &args![counter]);
    e.mem.set_u8(this.addr().wrapping_add(FIELD_3C), 1);
}

// Typed from 00ec3093
pub fn out_of_range_ctor(e: &mut Engine, this: Ptr, message: u32) -> Ptr {
    const OUT_OF_RANGE_VTABLE: u32 = 0x010a_57fc;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a310,
        crate::forms::std_exceptions::logic_error_construct(
            e,
            crate::word_as(this),
            crate::word_as(message)
        )
    );
    e.mem.set_u32(this.addr(), OUT_OF_RANGE_VTABLE);
    this
}

// Typed from 00ec3246
pub fn mutex_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT_1: u32 = 0x18;
    let section = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_1))
    )
    .addr();
    e.mem.set_u32(this.addr(), section);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ec_3acf,
        crate::dispatch::forward::mtxinit(e, crate::word_as(section))
    );
    this
}

// Typed from 00ec3260
pub fn destruct_9(e: &mut Engine, this: Ptr) {
    let section = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ec_3adf,
        crate::dispatch::forward::forward_delete_critical_section_2(e, crate::word_as(section))
    );
    let section = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(section))
    );
}

// Typed from 00ec3277
pub fn query_mutex_lock(e: &mut Engine, this: Ptr) -> u32 {
    let section = e.mem.u32(this.addr());
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ec_3aef, crate::dispatch::forward::mtxlock(e, crate::word_as(section)); registers section).u32()
}

// Typed from 00ec3280
pub fn query_mutex_unlock(e: &mut Engine, this: Ptr) -> u32 {
    let section = e.mem.u32(this.addr());
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ec_3aff, crate::dispatch::forward::mtxunlock(e, crate::word_as(section)); registers section).u32()
}

// Typed from 00ec34d4
pub fn read_global_global_locale(e: &mut Engine) -> u32 {
    const GLOBAL_LOCALE: u32 = 0x0126_fb98;
    e.mem.u32(GLOBAL_LOCALE)
}

// Typed from 00ec35ff
pub fn locimp_ctor(e: &mut Engine, this: Ptr, transparent: u32) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const LOCIMP_VFTABLE: u32 = 0x010f_1ed8;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    const STAR: u32 = 0x0101_ffbc;
    let base = this.addr();
    e.mem.set_u32(base + OFFSET_4, 1);
    e.mem.set_u32(base + OFFSET_8, 0);
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + OFFSET_10, 0);
    e.mem.set_u32(base, LOCIMP_VFTABLE);
    e.mem
        .set_u8(base + OFFSET_14, crate::crt::low_byte(transparent));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a4c0,
        crate::forms::debug_string::construct_from_text(
            e,
            crate::word_as(base + OFFSET_18),
            crate::word_as(STAR)
        )
    );
    this
}

// Typed from 00ec3a4f
pub fn construct_9(e: &mut Engine, this: Ptr, file: u32) -> Ptr {
    const VFTABLE: u32 = 0x010a_3138;
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x00ad_0630,
        crate::facegen::streambuf::streambuf_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VFTABLE);
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x00ac_fc10,
        crate::facegen::streambuf::filebuf_init(
            e,
            crate::word_as(this),
            crate::word_as(file),
            0u32
        )
    );
    this
}

// Typed from 00ec78e0
pub fn construct_10(e: &mut Engine, this: Ptr) -> Ptr {
    const MYWHAT: u32 = 4;
    const MYDOFREE: u32 = 8;
    const EXCEPTION_VTABLE: u32 = 0x010f_1fa4;
    e.mem.set_u32(this.addr() + MYWHAT, 0);
    e.mem.set_u32(this.addr() + MYDOFREE, 0);
    e.mem.set_u32(this.addr(), EXCEPTION_VTABLE);
    this
}

// Typed from 00ec7af9
pub fn set_pointer(e: &mut Engine, value: u32) {
    const POINTER: u32 = 0x0126_fd9c;
    e.mem.set_u32(POINTER, value);
}

// Typed from 00edd4e7
pub fn initialize(e: &mut Engine) -> u32 {
    const ARGUMENT_1: u32 = 0x00ed_d4a5;
    e.call(0x00fd_f180, &args![ARGUMENT_1]);
    0u32
}

// Typed from 00eea520
pub fn ni_material_resource_get_field_18(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    Ptr::<()>::new(this.addr().wrapping_add(OFFSET_18))
}

// Typed from 00eea530
pub fn get_field_28(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_28: u32 = 0x28;
    e.mem.u32(this.addr().wrapping_add(OFFSET_28))
}

// Typed from 00eea550
pub fn ni_material_resource_set_field_20(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET_20: u32 = 0x20;
    e.mem.set_u32(this.addr().wrapping_add(OFFSET_20), value);
}

// Typed from 00eea560
pub fn ni_material_resource_set_field_24(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET_24: u32 = 0x24;
    e.mem.set_u32(this.addr().wrapping_add(OFFSET_24), value);
}

// Typed from 00eea570
pub fn ni_material_resource_set_field_28(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET_28: u32 = 0x28;
    e.mem.set_u32(this.addr().wrapping_add(OFFSET_28), value);
}

// Typed from 00f48900
pub fn initialize_globals(e: &mut Engine) {
    const GLOBAL: u32 = 0x011c_8fa1;
    let result = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e6c0,
        crate::forms::run_0050de20::fn_0050e6c0(e)
    ))
    .u8();
    e.mem.set_u8(GLOBAL, result);
}

// Typed from 00f9e0e0
pub fn create_event_a_initialize_globals(e: &mut Engine) {
    const GLOBAL: u32 = 0x011d_d3b0;
    let r0 = e.call(0x00fd_f0cc, &args![0u32, 0u32, 0u32, 0u32]).u32();
    e.mem.set_u32(GLOBAL, r0);
}

// Typed from 00fa4860
pub fn construct_11(e: &mut Engine) {
    const ARGUMENT_1: u32 = 0x011d_f7a0;
    const ARGUMENT_2: u32 = 0xc;
    const ARGUMENT_3: u32 = 5;
    const ARGUMENT_4: u32 = 0x0068_15c0;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            crate::word_as(ARGUMENT_1),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    );
}

// Typed from 00fb3250
pub fn initialize_globals_2(e: &mut Engine) {
    const ARGUMENT_1: u32 = 0x011f_32f4;
    const ARGUMENT_2: u32 = 0x101;
    const GLOBAL: u32 = 0x011f_32f4;
    const VTABLE: u32 = 0x0109_4dfc;
    const VTABLE_2: u32 = 0x0109_4ddc;
    const GLOBAL_2: u32 = 0x011f_3304;
    const VTABLE_3: u32 = 0x0109_4dbc;
    const VTABLE_4: u32 = 0x0109_4d9c;
    const ARGUMENT_1_2: u32 = 0x00fd_a000;
    engine_core::typed_call!(
        super::FAMILY,
        0x00a0_d5f0,
        super::menu_maps::init_tile_map(e, Ptr::new(ARGUMENT_1), ARGUMENT_2)
    );
    e.mem.set_u32(GLOBAL, VTABLE);
    e.mem.set_u32(GLOBAL, VTABLE_2);
    e.mem.set_u8(GLOBAL_2, 1);
    e.mem.set_u32(GLOBAL, VTABLE_3);
    e.mem.set_u32(GLOBAL, VTABLE_4);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1_2))
    );
}

// Typed from 00fb32e0
pub fn initialize_globals_3(e: &mut Engine) {
    const GLOBAL: u32 = 0x011f_3320;
    const GLOBAL_2: u32 = 0x011f_3318;
    const GLOBAL_3: u32 = 0x011f_331c;
    const ARGUMENT_1: u32 = 0x00fd_a0a0;
    e.mem.set_u32(GLOBAL, 0);
    e.mem.set_u32(GLOBAL_2, 0);
    e.mem.set_u32(GLOBAL_3, 0);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1))
    );
}

// Typed from 00fb3310
pub fn initialize_globals_4(e: &mut Engine) {
    const GLOBAL: u32 = 0x011f_332c;
    const GLOBAL_2: u32 = 0x011f_3324;
    const GLOBAL_3: u32 = 0x011f_3328;
    const ARGUMENT_1: u32 = 0x00fd_a0f0;
    e.mem.set_u32(GLOBAL, 0);
    e.mem.set_u32(GLOBAL_2, 0);
    e.mem.set_u32(GLOBAL_3, 0);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1))
    );
}

// Typed from 00fb3360
pub fn initialize_globals_5(e: &mut Engine) {
    const GLOBAL: u32 = 0x011f_3348;
    const GLOBAL_2: u32 = 0x011f_334c;
    const ARGUMENT_1: u32 = 0x00fd_a150;
    e.mem.set_u32(GLOBAL, 0);
    e.mem.set_u32(GLOBAL_2, 0);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1))
    );
}

// Typed from 00fb3390
pub fn initialize_globals_6(e: &mut Engine) {
    const GLOBAL: u32 = 0x011f_3350;
    const GLOBAL_2: u32 = 0x011f_3354;
    const ARGUMENT_1: u32 = 0x00fd_a170;
    e.mem.set_u32(GLOBAL, 0);
    e.mem.set_u32(GLOBAL_2, 0);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1))
    );
}

// Typed from 00fb3dc0
pub fn initialize_globals_7(e: &mut Engine) {
    const ARGUMENT_1: u32 = 0x011f_34e0;
    const ARGUMENT_2: u32 = 0x25;
    const GLOBAL: u32 = 0x011f_34e0;
    const VTABLE: u32 = 0x0109_55c4;
    const VTABLE_2: u32 = 0x0109_55a4;
    const GLOBAL_2: u32 = 0x011f_34f0;
    const VTABLE_3: u32 = 0x0109_5584;
    const ARGUMENT_1_2: u32 = 0x00fd_a7c0;
    engine_core::typed_call!(
        super::FAMILY,
        0x00a1_eaa0,
        super::menu_maps::init_xml_map(e, Ptr::new(ARGUMENT_1), ARGUMENT_2)
    );
    e.mem.set_u32(GLOBAL, VTABLE);
    e.mem.set_u32(GLOBAL, VTABLE_2);
    e.mem.set_u8(GLOBAL_2, 1);
    e.mem.set_u32(GLOBAL, VTABLE_3);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1_2))
    );
}

// Typed from 00fb3e10
pub fn initialize_globals_8(e: &mut Engine) {
    const ARGUMENT_1: u32 = 0x011f_34f4;
    const ARGUMENT_2: u32 = 0x25;
    const GLOBAL: u32 = 0x011f_34f4;
    const VTABLE: u32 = 0x0109_5644;
    const VTABLE_2: u32 = 0x0109_5624;
    const GLOBAL_2: u32 = 0x011f_3504;
    const VTABLE_3: u32 = 0x0109_5604;
    const ARGUMENT_1_2: u32 = 0x00fd_a7e0;
    engine_core::typed_call!(
        super::FAMILY,
        0x00a1_ede0,
        super::menu_maps::init_build_map(e, Ptr::new(ARGUMENT_1), ARGUMENT_2)
    );
    e.mem.set_u32(GLOBAL, VTABLE);
    e.mem.set_u32(GLOBAL, VTABLE_2);
    e.mem.set_u8(GLOBAL_2, 1);
    e.mem.set_u32(GLOBAL, VTABLE_3);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1_2))
    );
}

// Typed from 00fb3e60
pub fn initialize_globals_9(e: &mut Engine) {
    const ARGUMENT_1: u32 = 0x011f_3508;
    const GLOBAL: u32 = 0x011f_3508;
    const VTABLE: u32 = 0x0109_5684;
    const ARGUMENT_1_2: u32 = 0x00fd_a800;
    engine_core::typed_call!(
        super::FAMILY,
        0x00a1_eeb0,
        super::menu_arrays::init_tile_array(e, Ptr::new(ARGUMENT_1), 0u32, 1u32)
    );
    e.mem.set_u32(GLOBAL, VTABLE);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1_2))
    );
}

// Typed from 00fb41d0
pub fn get_tick_count_initialize(e: &mut Engine) {
    const ARGUMENT_1: u32 = 0x011f_3560;
    let r0 = e.call(0x00fd_f060, &args![]).u32();
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_50f0,
        crate::bs_core::timer_state::fn_00aa50f0(e, crate::word_as(ARGUMENT_1), crate::word_as(r0))
    );
}

// Typed from 00fb49f0
pub fn initialize_globals_10(e: &mut Engine) {
    const GLOBAL: u32 = 0x011f_426c;
    const GLOBAL_2: u32 = 0x011f_4270;
    const GLOBAL_3: u32 = 0x011f_4274;
    const GLOBAL_4: u32 = 0x011f_365c;
    const GLOBAL_5: u32 = 0x011f_3660;
    const GLOBAL_6: u32 = 0x011f_3664;
    let a = e.mem.u32(GLOBAL);
    let b = e.mem.u32(GLOBAL_2);
    let c = e.mem.u32(GLOBAL_3);
    e.mem.set_u32(GLOBAL_4, a);
    e.mem.set_u32(GLOBAL_5, b);
    e.mem.set_u32(GLOBAL_6, c);
}

// Typed from 00fb58b0
pub fn initialize_globals_11(e: &mut Engine) {
    const GLOBAL: u32 = 0x011f_4790;
    const GLOBAL_2: u32 = 0x011f_4794;
    const GLOBAL_3: u32 = 0x011f_4798;
    const ARGUMENT_1: u32 = 0x00fd_af60;
    e.mem.set_u32(GLOBAL, 0);
    e.mem.set_u32(GLOBAL_2, 1);
    let handle = e.call(0x00fd_f0b4, &args![0u32, 0u32, 1u32, 0u32]).u32();
    e.mem.set_u32(GLOBAL_3, handle);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1))
    );
}

// Typed from 00fb66d0
pub fn get_tick_count_initialize_2(e: &mut Engine) {
    const ARGUMENT_1: u32 = 0x011f_6394;
    let r0 = e.call(0x00fd_f060, &args![]).u32();
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_50f0,
        crate::bs_core::timer_state::fn_00aa50f0(e, crate::word_as(ARGUMENT_1), crate::word_as(r0))
    );
}

// Typed from 00fb7080
pub fn initialize_globals_12(e: &mut Engine) {
    const GLOBAL: u32 = 0x011f_6df0;
    const RECORD: u32 = 0xffff_ffff;
    const GLOBAL_2: u32 = 0x011f_6df4;
    const GLOBAL_3: u32 = 0x011f_6df8;
    const ARGUMENT_1: u32 = 0x00fd_b640;
    e.mem.set_u32(GLOBAL, RECORD);
    e.mem.set_u8(GLOBAL_2, 0);
    e.mem.set_u32(GLOBAL_3, 0);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1))
    );
}

// Typed from 00fb8740
pub fn initialize_2(e: &mut Engine) {
    const ARGUMENT_1: u32 = 0x011f_8bdc;
    const ARGUMENT_1_2: u32 = 0x00fd_c410;
    engine_core::typed_call!(
        crate::speedtree::FAMILY,
        0x00b0_dce0,
        crate::speedtree::vector_storage::construct_words(e, crate::word_as(ARGUMENT_1))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1_2))
    );
}

// Typed from 00fb88c0
pub fn initialize_3(e: &mut Engine) {
    const ARGUMENT_1: u32 = 0x011f_8c68;
    const ARGUMENT_1_2: u32 = 0x00fd_c4d0;
    engine_core::typed_call!(
        crate::speedtree::FAMILY,
        0x00b1_7db0,
        crate::speedtree::branch_sort::construct_word_vector(e, crate::word_as(ARGUMENT_1))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1_2))
    );
}

// Typed from 00fb88f0
pub fn initialize_4(e: &mut Engine) {
    const ARGUMENT_1: u32 = 0x011f_8c18;
    const ARGUMENT_1_2: u32 = 0x00fd_c530;
    engine_core::typed_call!(
        crate::speedtree::FAMILY,
        0x00b1_7db0,
        crate::speedtree::branch_sort::construct_word_vector(e, crate::word_as(ARGUMENT_1))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1_2))
    );
}

// Typed from 00fb8920
pub fn initialize_5(e: &mut Engine) {
    const ARGUMENT_1: u32 = 0x011f_8c50;
    const ARGUMENT_1_2: u32 = 0x00fd_c590;
    engine_core::typed_call!(
        crate::speedtree::FAMILY,
        0x00b1_7db0,
        crate::speedtree::branch_sort::construct_word_vector(e, crate::word_as(ARGUMENT_1))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1_2))
    );
}

// Typed from 00fb8950
pub fn initialize_6(e: &mut Engine) {
    const ARGUMENT_1: u32 = 0x011f_8c80;
    const ARGUMENT_1_2: u32 = 0x00fd_c5f0;
    engine_core::typed_call!(
        crate::speedtree::FAMILY,
        0x00b1_7db0,
        crate::speedtree::branch_sort::construct_word_vector(e, crate::word_as(ARGUMENT_1))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1_2))
    );
}

// Typed from 00fb8cc0
pub fn initialize_globals_13(e: &mut Engine) {
    const GLOBAL: u32 = 0x011f_8d84;
    const GLOBAL_2: u32 = 0x011f_8d88;
    const ARGUMENT_1: u32 = 0x011f_8d84;
    const ARGUMENT_2: u32 = 4;
    const ARGUMENT_1_2: u32 = 0x00fd_c660;
    e.mem.set_u16(GLOBAL, 0);
    e.mem.set_u32(GLOBAL_2, 0);
    engine_core::typed_call!(crate::speedtree::FAMILY, 0x00b0_7f20, crate::speedtree::speedtreert::resize_wind_matrices(e, crate::word_as(ARGUMENT_1), crate::word_as(ARGUMENT_2)); words ARGUMENT_1, ARGUMENT_2);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1_2))
    );
}

// Typed from 00fb92a0
pub fn initialize_globals_14(e: &mut Engine) {
    const GLOBAL: u32 = 0x011f_8ebc;
    const VTABLE: u32 = 0x010a_58c8;
    const VTABLE_2: u32 = 0x010a_58a0;
    const ARGUMENT_1: u32 = 0x00fd_c720;
    e.mem.set_u32(GLOBAL, VTABLE);
    e.mem.set_u32(GLOBAL, VTABLE_2);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1))
    );
}

// Typed from 00fbab30
pub fn initialize_globals_15(e: &mut Engine) {
    const GLOBAL: u32 = 0x011a_d80e;
    const GLOBAL_2: u32 = 0x0120_1fd4;
    let b = e.mem.u8(GLOBAL);
    e.mem.set_u8(GLOBAL_2, b);
}

// Typed from 00fbbb00
pub fn initialize_globals_16(e: &mut Engine) {
    const ARGUMENT_1: u32 = 0x0120_2e20;
    const ARGUMENT_3: u32 = 0x3e8;
    const GLOBAL: u32 = 0x0120_2e20;
    const VTABLE: u32 = 0x010c_1c54;
    const ARGUMENT_1_2: u32 = 0x00fd_d640;
    engine_core::typed_call!(
        crate::garbage::FAMILY,
        0x00c4_6530,
        crate::garbage::deferred::construct(
            e,
            crate::word_as(ARGUMENT_1),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT_3)
        )
    );
    e.mem.set_u32(GLOBAL, VTABLE);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1_2))
    );
}

// Typed from 00fc1530
pub fn initialize_globals_17(e: &mut Engine) {
    const GLOBAL: u32 = 0x011b_9e78;
    const GLOBAL_2: u32 = 0x011b_9f78;
    const GLOBAL_3: u32 = 0x011b_9e7c;
    const GLOBAL_4: u32 = 0x011b_9f90;
    const GLOBAL_5: u32 = 0x011b_9fa8;
    const GLOBAL_6: u32 = 0x011b_9fc0;
    let a = e.mem.u32(GLOBAL);
    e.mem.set_u32(GLOBAL_2, a);
    let b = e.mem.u32(GLOBAL_3);
    e.mem.set_u32(GLOBAL_4, b);
    e.mem.set_u32(GLOBAL_5, b);
    e.mem.set_u32(GLOBAL_6, b);
}

// Typed from 00fc3b30
pub fn initialize_globals_18(e: &mut Engine) {
    const GLOBAL: u32 = 0x011b_c1f8;
    const GLOBAL_2: u32 = 0x011b_c270;
    const GLOBAL_3: u32 = 0x011b_c288;
    const GLOBAL_4: u32 = 0x011b_c1fc;
    const GLOBAL_5: u32 = 0x011b_c2b8;
    let a = e.mem.u32(GLOBAL);
    e.mem.set_u32(GLOBAL_2, a);
    e.mem.set_u32(GLOBAL_3, a);
    let b = e.mem.u32(GLOBAL_4);
    e.mem.set_u32(GLOBAL_5, b);
}

// Typed from 00fc7200
pub fn initialize_globals_19(e: &mut Engine) {
    const GLOBAL: u32 = 0x011b_e5f0;
    const GLOBAL_2: u32 = 0x011b_e650;
    const GLOBAL_3: u32 = 0x011b_e668;
    let a = e.mem.u32(GLOBAL);
    e.mem.set_u32(GLOBAL_2, a);
    e.mem.set_u32(GLOBAL_3, a);
}

// Typed from 00fc7680
pub fn fld1_initialize(e: &mut Engine) {
    const ARGUMENT_1: u32 = 0x0126_fa68;
    const ARGUMENT_2: u32 = 0x3f80_0000;
    const ARGUMENT_3: u32 = 0x011f_426c;
    const ARGUMENT_1_2: u32 = 0x00fd_e3c0;
    engine_core::typed_call!(
        crate::collision::FAMILY,
        0x00ea_b8a0,
        crate::collision::sphere_bv::construct(e, Ptr::new(ARGUMENT_1), crate::word_as(ARGUMENT_2), Ptr::new(ARGUMENT_3));
        words ARGUMENT_1, ARGUMENT_2, ARGUMENT_3
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1_2))
    );
}

// Typed from 00fc78de
pub fn initialize_7(e: &mut Engine) {
    const ARGUMENT_1: u32 = 0x0126_fbc0;
    const OFFSET_40: u32 = 0x40;
    const ARGUMENT_1_2: u32 = 0x00fd_e56d;
    let streams = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_df44,
        crate::crt::crt_a::iob_func(e)
    )
    .addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ec_3a4f,
        crate::dispatch::lifecycle::construct_9(
            e,
            crate::word_as(ARGUMENT_1),
            crate::word_as(streams.wrapping_add(OFFSET_40))
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_658f,
        crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT_1_2))
    );
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_2860, construct(Ptr) -> Ptr),
        entry!(0x0080_2a00, object_get(Ptr, u32, u32) -> u32),
        entry!(0x0080_2b20, construct_2(Ptr, u32) -> Ptr),
        entry!(0x0081_26e0, set_field_140(Ptr, u32)),
        entry!(0x0081_5300, construct_3(Ptr) -> Ptr),
        entry!(0x0082_4060, get_field_11(Ptr) -> u8),
        entry!(0x0083_b770, query_member_construct(Ptr) -> Ptr),
        entry!(0x0083_b7d0, invoke_member_destruct(Ptr)),
        entry!(0x0083_da50, menu_topic_construct(Ptr) -> Ptr),
        entry!(0x0084_4840, destruct(Ptr)),
        entry!(0x0084_4940, destruct_2(Ptr)),
        entry!(0x0084_4a40, destruct_3(Ptr)),
        entry!(0x0084_4e80, destruct_4(Ptr)),
        entry!(0x0084_4fa0, bs_simple_array_destruct(Ptr)),
        entry!(0x0084_b720, destruct_5(Ptr)),
        entry!(0x0084_fc50, initialize_field_2c(Ptr, Ptr)),
        entry!(0x0084_fda0, bs_string_t_construct(Ptr) -> Ptr),
        entry!(0x0084_fe50, bs_string_t_destruct(Ptr)),
        entry!(0x0084_ff30, invoke_base_path(Ptr, u32)),
        entry!(0x0086_4100, destruct_6(Ptr)),
        entry!(0x0086_d580, get_object() -> u32),
        entry!(0x0087_d480, destruct_7(Ptr)),
        entry!(0x0088_b0a0, set_value_offset(Ptr, u32)),
        entry!(0x008a_8150, set_field_1c(Ptr, u8)),
        entry!(0x008c_7250, construct_4(Ptr) -> Ptr),
        entry!(0x0097_ce90, combat_action_activate_combat_item_construct(Ptr, u32) -> Ptr),
        entry!(0x009d_9f00, get_field_144(Ptr) -> u32),
        entry!(0x009f_9f40, c_async_reader_get_e_notimpl(u32, u32) -> u32),
        entry!(0x009f_a4d0, clear_field_24(Ptr) -> u32),
        entry!(0x009f_aba0, e_notimpl_get_e_notimpl(u32, u32, u32) -> u32),
        entry!(0x009f_ce60, interlocked_increment_construct(Ptr, u32) -> Ptr),
        entry!(0x009f_cfc0, construct_5(Ptr, u32) -> Ptr),
        entry!(0x009f_ea24, read_global_library_first_cell() -> u32),
        entry!(0x00a2_35d0, object_get_2(Ptr, u32, u32) -> u32),
        entry!(0x00a2_3a30, get_word_1b08(Ptr) -> u32),
        entry!(0x00a2_5870, read_global_flag() -> u8),
        entry!(0x00a2_5d70, object_get_3(u32) -> u32),
        entry!(0x00a2_5d80, object_get_4(u32) -> bool),
        entry!(0x00a2_5da0, object_get_5(u32) -> bool),
        entry!(0x00a2_5fc0, object_get_6() -> bool),
        entry!(0x00a2_6010, object_get_7(u32) -> bool),
        entry!(0x00a2_62d0, construct_6(u32, u32) -> u32),
        entry!(0x00a2_9640, ni_color_a_invoke_load_base(Ptr, Ptr)),
        entry!(0x00a2_9660, ni_color_a_query_save_base(Ptr, Ptr) -> u32),
        entry!(0x00a3_1240, load_binary_get_field_4(u32) -> u32),
        entry!(0x00a3_1680, id_tag_construct(Ptr) -> Ptr),
        entry!(0x00a5_7640, ni_float_interp_controller_construct(Ptr) -> Ptr),
        entry!(0x00a5_7790, ni_bool_interp_controller_construct(Ptr) -> Ptr),
        entry!(0x00a8_4c60, construct_7(u32) -> u32),
        entry!(0x00a8_4c90, ni_skin_data_bone_data_bone_data(Ptr) -> Ptr),
        entry!(0x00a8_f440, ni_shader_construct(Ptr) -> Ptr),
        entry!(0x00a9_50e0, ni_specular_property_get_u32(u32) -> u32),
        entry!(
            0x00a9_9c40,
            ni_extra_data_update_extra_data_copy_members(Ptr, Ptr, Ptr)
        ),
        entry!(0x00a9_be80, ni_shader_constant_map_construct(Ptr, u32) -> Ptr),
        entry!(0x00aa_1d10, ni_mem_stream_construct(Ptr) -> Ptr),
        entry!(0x00aa_1d30, ni_mem_stream_destruct(Ptr)),
        entry!(0x00aa_1d40, read_global_endian_flag() -> u8),
        entry!(0x00aa_a650, bs_save_data_system_utility_get(Ptr, u32, u32, u32) -> u32),
        entry!(0x00aa_a6d0, object_get_8(u32) -> u32),
        entry!(0x00ad_7000, bs_audio_destruct(Ptr)),
        entry!(0x00af_e9f0, construct_8(Ptr, u32) -> Ptr),
        entry!(0x00af_f090, close_handle_query_close_handle(Ptr) -> u32),
        entry!(0x00b0_1340, bs_file_cache_get(u32, u32, u32) -> u32),
        entry!(0x00b0_1350, bs_file_cache_get_2(u32, u32) -> bool),
        entry!(0x00b0_2e20, s_textures_initialize_m_ui_leaf_texture_count(Ptr) -> Ptr),
        entry!(0x00b0_2e80, s_textures_release(Ptr)),
        entry!(0x00b4_5bd0, install_table(u32)),
        entry!(0x00b4_8ee0, get_vtable() -> u32),
        entry!(0x00b4_a060, get_crc_table() -> u32),
        entry!(0x00b4_f540, invoke_render_step(u32, u32, u32, u32)),
        entry!(0x00b7_1410, destruct_8(Ptr)),
        entry!(0x00b7_1440, ni_rtti_get_lighting_property_rtti() -> u32),
        entry!(0x00b7_9db0, bs_shader_initialize_field_60(Ptr, u32, u8)),
        entry!(0x00b7_9dd0, get_rtti_get_record() -> Ptr),
        entry!(0x00ba_8630, ni_rtti_construct(Ptr) -> Ptr),
        entry!(0x00ba_8670, is_equal_test_base_slot_5_c(Ptr, u32) -> bool),
        entry!(0x00ba_8680, ni_rtti_get_speedtree_billboard_rtti() -> u32),
        entry!(0x00bc_3100, bs_material_emittance_mult_controller_get_rtti() -> u32),
        entry!(0x00bc_3340, bs_refraction_fire_period_controller_get_rtti() -> u32),
        entry!(0x00bc_3610, bs_refraction_strength_controller_get_rtti() -> u32),
        entry!(0x00bc_3750, volumetric_fog_shader_property_query_shader_property_load(Ptr, u32) -> u32),
        entry!(0x00bc_3780, volumetric_fog_shader_property_query_shader_property_save(Ptr, u32) -> u32),
        entry!(0x00bc_37a0, volumetric_fog_shader_property_get_fog_rtti() -> u32),
        entry!(0x00bc_3ba0, hair_shader_property_get_hair_rtti() -> u32),
        entry!(0x00be_08e0, test_pass_step(Ptr) -> bool),
        entry!(0x00be_08f0, ni_d3_d_pixel_shader_construct(Ptr, u32) -> Ptr),
        entry!(0x00c0_4d20, effect_cinematic_construct(Ptr) -> Ptr),
        entry!(0x00c0_4d50, initialize_field_58(Ptr, u32)),
        entry!(0x00c0_5420, effect_refraction_construct(Ptr) -> Ptr),
        entry!(0x00c1_a3a0, get_rtti_get_ptr() -> Ptr),
        entry!(0x00c1_a480, ni_tri_strips_ov2(Ptr, Ptr) -> Ptr),
        entry!(0x00c1_a640, set_field_c4(Ptr, u16)),
        entry!(0x00c1_a650, tall_grass_tri_shape_get_grass_shape_rtti() -> u32),
        entry!(0x00c1_a660, tall_grass_tri_shape_construct(Ptr, u32) -> Ptr),
        entry!(0x00c1_a680, tall_grass_tri_shape_query_bound_update(Ptr) -> u32),
        entry!(0x00c6_4c30, object_get_9(Ptr, u32) -> bool),
        entry!(0x00c6_4fc0, object_get_10(Ptr, u32) -> Ptr),
        entry!(0x00c6_5680, attach_point_array_dtor(Ptr)),
        entry!(0x00c6_57e0, get_u32(Ptr) -> u32),
        entry!(0x00c9_0350, object_get_11(Ptr) -> u32),
        entry!(0x00c9_d8b0, get_u32_2(Ptr, u32) -> u32),
        entry!(0x00ca_95e0, hk_base_object_destruct(Ptr)),
        entry!(0x00ca_9600, get_field_10(Ptr) -> u32),
        entry!(0x00ca_c900, get_field_74(Ptr) -> Ptr),
        entry!(0x00cc_1280, get_static_object_address() -> u32),
        entry!(0x00d2_c7e0, hkp_action_construct(Ptr, u32) -> Ptr),
        entry!(0x00d5_4e60, bhk_height_field_shape_dtor(Ptr)),
        entry!(0x00d8_7910, hk_semaphore_clear(Ptr) -> Ptr),
        entry!(0x00e6_87a0, ni_dx9_source_texture_data_construct(Ptr, Ptr, Ptr) -> Ptr),
        entry!(
            0x00e6_87e0,
            ni_dx9_source_texture_data_set_field_64(Ptr, u32)
        ),
        entry!(0x00e6_8820, ni_dx9_source_texture_data_get_field_74(Ptr) -> u32),
        entry!(0x00e8_0610, initialize_global_object(u32)),
        entry!(0x00e8_0630, invoke_release_first()),
        entry!(0x00ec_1a00, interlocked_increment_release(Ptr)),
        entry!(0x00ec_3093, out_of_range_ctor(Ptr, u32) -> Ptr),
        entry!(0x00ec_3246, mutex_ctor(Ptr) -> Ptr),
        entry!(0x00ec_3260, destruct_9(Ptr)),
        entry!(0x00ec_3277, query_mutex_lock(Ptr) -> u32),
        entry!(0x00ec_3280, query_mutex_unlock(Ptr) -> u32),
        entry!(0x00ec_34d4, read_global_global_locale() -> u32),
        entry!(0x00ec_35ff, locimp_ctor(Ptr, u32) -> Ptr),
        entry!(0x00ec_3a4f, construct_9(Ptr, u32) -> Ptr),
        entry!(0x00ec_78e0, construct_10(Ptr) -> Ptr),
        entry!(0x00ec_7af9, set_pointer(u32)),
        entry!(0x00ed_d4e7, initialize() -> u32),
        entry!(0x00ee_a520, ni_material_resource_get_field_18(Ptr) -> Ptr),
        entry!(0x00ee_a530, get_field_28(Ptr) -> u32),
        entry!(0x00ee_a550, ni_material_resource_set_field_20(Ptr, u32)),
        entry!(0x00ee_a560, ni_material_resource_set_field_24(Ptr, u32)),
        entry!(0x00ee_a570, ni_material_resource_set_field_28(Ptr, u32)),
        entry!(0x00f4_8900, initialize_globals()),
        entry!(0x00f9_e0e0, create_event_a_initialize_globals()),
        entry!(0x00fa_4860, construct_11()),
        entry!(0x00fb_3250, initialize_globals_2()),
        entry!(0x00fb_32e0, initialize_globals_3()),
        entry!(0x00fb_3310, initialize_globals_4()),
        entry!(0x00fb_3360, initialize_globals_5()),
        entry!(0x00fb_3390, initialize_globals_6()),
        entry!(0x00fb_3dc0, initialize_globals_7()),
        entry!(0x00fb_3e10, initialize_globals_8()),
        entry!(0x00fb_3e60, initialize_globals_9()),
        entry!(0x00fb_41d0, get_tick_count_initialize()),
        entry!(0x00fb_49f0, initialize_globals_10()),
        entry!(0x00fb_58b0, initialize_globals_11()),
        entry!(0x00fb_66d0, get_tick_count_initialize_2()),
        entry!(0x00fb_7080, initialize_globals_12()),
        entry!(0x00fb_8740, initialize_2()),
        entry!(0x00fb_88c0, initialize_3()),
        entry!(0x00fb_88f0, initialize_4()),
        entry!(0x00fb_8920, initialize_5()),
        entry!(0x00fb_8950, initialize_6()),
        entry!(0x00fb_8cc0, initialize_globals_13()),
        entry!(0x00fb_92a0, initialize_globals_14()),
        entry!(0x00fb_ab30, initialize_globals_15()),
        entry!(0x00fb_bb00, initialize_globals_16()),
        entry!(0x00fc_1530, initialize_globals_17()),
        entry!(0x00fc_3b30, initialize_globals_18()),
        entry!(0x00fc_7200, initialize_globals_19()),
        entry!(0x00fc_7680, fld1_initialize()),
        entry!(0x00fc_78de, initialize_7()),
    ]
}
