//! Object initialization, teardown, and member access.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 0070a8e0
pub fn interfacemanager_construct(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_6b90,
        crate::interface::interface_cpp_p2::fn_00706b90(e, crate::word_as(this))
    );
    this
}

// Typed from 0070b5d0
pub fn tile_image_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const TILE_IMAGE_VTABLE: u32 = 0x0106_f01c;
    const FIELD_3C: u32 = 0x3c;
    const OFFSET_40: u32 = 0x40;
    const F_SCALE: u32 = 0x38;
    const B_IS_SCISSOR: u32 = 0x44;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_9860,
        crate::interface::interface_cpp_p2::fn_00709860(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), TILE_IMAGE_VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + FIELD_3C),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + OFFSET_40),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_f32(this.addr() + F_SCALE, 1.0);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + FIELD_3C),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u8(this.addr() + B_IS_SCISSOR, 0);
    this
}

// Typed from 00714930
pub fn interfacemanager_release(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_b460,
        crate::dispatch::refs::increment(e, crate::word_as(this))
    );
    let handle = e.mem.u32(this.addr() + OFFSET_8);
    e.call(0x00fd_f1b4, &args![handle, 1u32, 0u32]);
    e.mem.u32(this.addr())
}

// Typed from 007166f0
pub fn interfacemanager_update_fade_clock_read(e: &mut Engine, this: Ptr, key: u32) {
    const FADE_CLOCK: u32 = 0x011f_6394;
    const U_KEY_DOWN_TIME: u32 = 0x154;
    const OFFSET_158: u32 = 0x158;
    const I_REPEATING_KEY: u32 = 0x150;
    let now = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(FADE_CLOCK))
    );
    e.mem.set_u32(this.addr() + U_KEY_DOWN_TIME, now);
    e.mem.set_u32(this.addr() + OFFSET_158, 0);
    e.mem.set_i32(
        this.addr() + I_REPEATING_KEY,
        i32::from_ne_bytes(key.to_ne_bytes()),
    );
}

// Typed from 00716a10
pub fn interfacemanager_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this.addr() + OFFSET_8))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this))
    );
}

// Typed from 00716a70
pub fn interfacemanager_invoke_string_set(e: &mut Engine, this: Ptr, text: u32) {
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8390,
        crate::extra_data::object_templates::fn_00438390(
            e,
            crate::word_as(this),
            crate::word_as(text)
        )
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8390,
        crate::extra_data::object_templates::fn_00438390(
            e,
            crate::word_as(this.addr() + OFFSET_8),
            crate::word_as(text)
        )
    );
}

// Typed from 00718d90
pub fn interfacemanager_query(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0076_b630,
        crate::forms::lifecycle::item_change_item_change_ov3(e, crate::word_as(this))
    );
    this
}

// Typed from 00719230
pub fn interfacemanager_destruct_2(e: &mut Engine, this: Ptr) {
    const SYSTEM_COLOR_VTABLE: u32 = 0x0106_f418;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), SYSTEM_COLOR_VTABLE);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this.addr() + OFFSET_4))
    );
}

// Typed from 00719b80
pub fn interfacemanager_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const TILE_ARRAY_VTABLE: u32 = 0x0106_f798;
    e.mem.set_u32(this.addr(), TILE_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 007278c0
pub fn recipemenu_query_string_text(e: &mut Engine, first: u32, second: u32) -> i32 {
    const OFFSET_18: u32 = 0x18;
    let a = e.mem.u32(first);
    let b = e.mem.u32(second);
    let a_name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(a + OFFSET_18))
    );
    let b_name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(b + OFFSET_18))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0046_9880,
        crate::dispatch::forward::tesdatahandler_forward_mbscmp(
            e,
            crate::word_as(a_name),
            crate::word_as(b_name)
        )
    )
}

// Typed from 00729970
pub fn recipemenu_invoke_qsort(e: &mut Engine, this: Ptr, compare: u32) {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const ARGUMENT_3: u32 = 4;
    let data = e.mem.u32(this.addr().wrapping_add(OFFSET_4));
    let count = e.mem.u32(this.addr().wrapping_add(OFFSET_8));
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6f20,
        crate::crt::sort::qsort(
            e,
            crate::word_as(data),
            crate::word_as(count),
            crate::word_as(ARGUMENT_3),
            crate::word_as(compare)
        )
    );
}

// Typed from 0072ce30
pub fn recipemenu_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0107_0660;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 0073ad30
pub fn bookmenu_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0107_0ecc;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(this))
    );
}

// Typed from 007593e0
pub fn font_text_data_destructor(e: &mut Engine, this: Ptr) {
    const OFFSET_20: u32 = 0x20;
    let list = this.addr().wrapping_add(OFFSET_20);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(list))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this))
    );
}

// Typed from 00759760
pub fn animating_text_manager_construct(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_f200,
        crate::animation::anim_object::list_construct(e, crate::word_as(this))
    );
    this
}

// Typed from 0075d130
pub fn containermenu_query_tile_get_string(e: &mut Engine, first: u32, second: u32) -> i32 {
    const TRAIT_STRING: u32 = 0xfc4;
    let second_text = e
        .call(0x00a0_11f0, &args![e.mem.u32(second), TRAIT_STRING])
        .u32();
    let first_text = e
        .call(0x00a0_11f0, &args![e.mem.u32(first), TRAIT_STRING])
        .u32();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0046_9880,
        crate::dispatch::forward::tesdatahandler_forward_mbscmp(
            e,
            crate::word_as(first_text),
            crate::word_as(second_text)
        )
    )
}

// Typed from 0075f8c0
pub fn creditsmenu_query_entry_load_data(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_C: u32 = 0xc;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_6900,
        crate::save::save_file::load_data(e, crate::word_as(this))
    );
    e.mem.u32(this.addr().wrapping_add(FIELD_C))
}

// Typed from 007613f0
pub fn creditsmenu_initialize_empty_fixed_string(e: &mut Engine, this: Ptr) -> Ptr {
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    let empty = e.mem.u32(EMPTY_FIXED_STRING);
    e.mem.set_u32(this.addr(), empty);
    this
}

// Typed from 007614a0
pub fn bs_simple_array_destruct(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0107_2514;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::interface::FAMILY, 0x0076_15d0, crate::interface::operations::creditsmenu_update_array_free_buffer(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 007642f0
pub fn dialogmenu_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const INT_LIST_BOX_VTABLE: u32 = 0x0107_286c;
    const P_SCROLL_BAR: u32 = 0x14;
    const P_HIGHLIGHTED_ITEM: u32 = 0x10;
    const P_CONTAINER_RECT: u32 = 0xc;
    const P_TEMPLATE_NAME: u32 = 0x18;
    const US_FLAGS: u32 = 0x2c;
    const US_NEXT_INDEX: u32 = 0x1c;
    const F_SAVED_SCROLLBAR_VALUE: u32 = 0x28;
    const F_SAVED_HIGHLIGHT_INDEX: u32 = 0x24;
    const F_TOTAL_LIST_HEIGHT: u32 = 0x20;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_40c0,
        crate::interface::menu_manager_p2::fn_007240c0(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.addr() + OFFSET_4))
    );
    e.mem.set_u32(this.addr(), INT_LIST_BOX_VTABLE);
    e.mem.set_u32(this.addr() + P_SCROLL_BAR, 0);
    e.mem.set_u32(this.addr() + P_HIGHLIGHTED_ITEM, 0);
    e.mem.set_u32(this.addr() + P_CONTAINER_RECT, 0);
    e.mem.set_u32(this.addr() + P_TEMPLATE_NAME, 0);
    e.mem.set_u16(this.addr() + US_FLAGS, 0);
    e.mem.set_u16(this.addr() + US_NEXT_INDEX, 0);
    e.mem.set_f32(this.addr() + F_SAVED_SCROLLBAR_VALUE, 0.0);
    e.mem.set_f32(this.addr() + F_SAVED_HIGHLIGHT_INDEX, 0.0);
    e.mem.set_f32(this.addr() + F_TOTAL_LIST_HEIGHT, 0.0);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007a_1950, crate::interface::map_menu::fn_007a1950(e, crate::word_as(this), 0u8, 1u8); words this, 0u32, 1u32);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_1130,
        crate::interface::menu_manager_p2::fn_00721130(e, crate::word_as(this))
    );
    this
}

// Typed from 00766a10
pub fn animating_text_update_max_of_two(e: &mut Engine, this: Ptr, interval: u32) {
    const OFFSET_10: u32 = 0x10;
    let value = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3940,
        crate::magic::methods::object_get(e, 1u32, crate::word_as(interval))
    );
    e.mem.set_u32(this.addr() + OFFSET_10, value);
}

// Typed from 00768920
pub fn hackingmenu_grid_row(e: &mut Engine, this: Ptr, size: u32) {
    const OFFSET_4: u32 = 4;
    let data = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(data))
    );
    e.mem.set_u32(this.addr() + OFFSET_4, size);
    let data = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    e.mem.set_u32(this.addr(), data);
}

// Typed from 007694f0
pub fn animating_text_terminal_io(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_30: u32 = 0x30;
    const FIELD_2C: u32 = 0x2c;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_6c90,
        crate::interface::small_units::fn_00726c90(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr() + OFFSET_30, 0);
    e.mem.set_u32(this.addr() + FIELD_2C, 0);
    this
}

// Typed from 00771520
pub fn hudmainmenu_invoke_in_order(e: &mut Engine, object: Ptr) {
    let converted = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    );
    e.call(0x00aa_4ee0, &args![object, converted]);
}

// Typed from 0077f9c0
pub fn hudmainmenu_square(_e: &mut Engine, value: i32) -> i32 {
    value.wrapping_mul(value)
}

// Typed from 00786bb0
pub fn list_box_base_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const PERK_LIST_BOX_VTABLE: u32 = 0x0107_3e28;
    const P_SCROLL_BAR: u32 = 0x14;
    const P_HIGHLIGHTED_ITEM: u32 = 0x10;
    const P_CONTAINER_RECT: u32 = 0xc;
    const P_TEMPLATE_NAME: u32 = 0x18;
    const US_FLAGS: u32 = 0x2c;
    const US_NEXT_INDEX: u32 = 0x1c;
    const F_SAVED_SCROLLBAR_VALUE: u32 = 0x28;
    const F_SAVED_HIGHLIGHT_INDEX: u32 = 0x24;
    const F_TOTAL_LIST_HEIGHT: u32 = 0x20;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_40c0,
        crate::interface::menu_manager_p2::fn_007240c0(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.addr() + OFFSET_4))
    );
    e.mem.set_u32(this.addr(), PERK_LIST_BOX_VTABLE);
    e.mem.set_u32(this.addr() + P_SCROLL_BAR, 0);
    e.mem.set_u32(this.addr() + P_HIGHLIGHTED_ITEM, 0);
    e.mem.set_u32(this.addr() + P_CONTAINER_RECT, 0);
    e.mem.set_u32(this.addr() + P_TEMPLATE_NAME, 0);
    e.mem.set_u16(this.addr() + US_FLAGS, 0);
    e.mem.set_u16(this.addr() + US_NEXT_INDEX, 0);
    e.mem.set_f32(this.addr() + F_SAVED_SCROLLBAR_VALUE, 0.0);
    e.mem.set_f32(this.addr() + F_SAVED_HIGHLIGHT_INDEX, 0.0);
    e.mem.set_f32(this.addr() + F_TOTAL_LIST_HEIGHT, 0.0);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007a_1950, crate::interface::map_menu::fn_007a1950(e, crate::word_as(this), 0u8, 1u8); words this, 0u32, 1u32);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_1130,
        crate::interface::menu_manager_p2::fn_00721130(e, crate::word_as(this))
    );
    this
}

// Typed from 00788300
pub fn levelupmenu_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0107_3e50;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0078_83b0,
        crate::interface::components::levelupmenu_construct(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 00788330
pub fn levelupmenu_query_allocate(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    const VALUE: u32 = 0x14;
    let _ = this;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(count.wrapping_mul(VALUE)))
    )
    .addr()
}

// Typed from 0078a910
pub fn loadingmenu_get_field_1(e: &mut Engine, counter: u32, _unused_1: u32) -> u32 {
    const OFFSET_1: u32 = 1;
    let old = e.mem.u32(counter);
    e.mem.set_u32(counter, old.wrapping_add(OFFSET_1));
    old
}

// Typed from 0078d3b0
pub fn loadingmenu_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_8: u32 = 8;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + OFFSET_8, 1);
    let handle = e.call(0x00fd_f0b4, &args![0u32, 0u32, 1u32, 0u32]).u32();
    e.mem.set_u32(this.addr() + OFFSET_4, handle);
    this
}

// Typed from 0078d420
pub fn loadingmenu_destruct(e: &mut Engine, this: Ptr) {
    const THREAD_VTABLE: u32 = 0x0107_40ac;
    const MAIN_SEMAPHORE: u32 = 0x3c;
    const BACKGROUND_SEMAPHORE: u32 = 0x30;
    e.mem.set_u32(this.addr(), THREAD_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0055_a2d0,
        crate::forms::fallout_shared::close_handle_4(
            e,
            crate::word_as(this.addr() + MAIN_SEMAPHORE)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0055_a2d0,
        crate::forms::fallout_shared::close_handle_4(
            e,
            crate::word_as(this.addr() + BACKGROUND_SEMAPHORE)
        )
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_63c0,
        crate::bs_core::bsthread_xenon::fn_00aa63c0(e, crate::word_as(this))
    );
}

// Typed from 0078d880
pub fn loadingmenu_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const CANDIDATE_ARRAY_VTABLE: u32 = 0x0107_410c;
    e.mem.set_u32(this.addr(), CANDIDATE_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 0078d8b0
pub fn loadingmenu_destruct_2(e: &mut Engine, this: Ptr) {
    const CANDIDATE_ARRAY_VTABLE: u32 = 0x0107_410c;
    e.mem.set_u32(this.addr(), CANDIDATE_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 00795dc0
pub fn love_tester_button_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + OFFSET_8),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr() + OFFSET_8))
    );
}

// Typed from 007a8960
pub fn messagemenu_message_menu_entry(e: &mut Engine, this: Ptr) {
    const STR_TITLE: u32 = 8;
    const STR_AUDIO_OVERRIDE: u32 = 0x30;
    const STR_HOTKEYS: u32 = 0x20;
    const STR_BUTTONS_TEXT: u32 = 0x14;
    const STR_MESSAGE_TEXT: u32 = 0xc;
    let title = Ptr::<()>::new(e.mem.u32(this.addr() + STR_TITLE));
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(title))
    );
    e.mem.set_u32(this.addr() + STR_TITLE, 0);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this.byte_add(STR_AUDIO_OVERRIDE)))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this.byte_add(STR_HOTKEYS)))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this.byte_add(STR_BUTTONS_TEXT)))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this.byte_add(STR_MESSAGE_TEXT)))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this))
    );
}

// Typed from 007ab230
pub fn messagemenu_query_allocator_copy(e: &mut Engine, this: u32, target: u32) -> u32 {
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_de30,
        crate::facegen::unplaced_a_007::allocator_copy_construct(e, crate::word_as(target), this)
    );
    target
}

// Typed from 007ab590
pub fn messagemenu_construct(e: &mut Engine, this: u32) -> u32 {
    const ENTRY_ARRAY_VTABLE: u32 = 0x0107_5794;
    e.mem.set_u32(this, ENTRY_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 007ab5f0
pub fn messagemenu_destruct(e: &mut Engine, this: u32) {
    const ENTRY_ARRAY_VTABLE: u32 = 0x0107_5794;
    e.mem.set_u32(this, ENTRY_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 007ab610
pub fn messagemenu_construct_2(e: &mut Engine, this: u32) -> u32 {
    const PERK_ARRAY_VTABLE: u32 = 0x0107_57a8;
    e.mem.set_u32(this, PERK_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 007b4900
pub fn menu_option_construct(e: &mut Engine, this: u32) -> u32 {
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this, 0);
    e.mem.set_u32(this + OFFSET_8, 0);
    this
}

// Typed from 007cb540
pub fn startmenu_option_list_box(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_OPTION_LIST: u32 = 0x0107_6d68;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_6eb0,
        crate::interface::components::list_box_option_ptr_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE_OPTION_LIST);
    this
}

// Typed from 007ce620
pub fn startmenu_option(e: &mut Engine, this: Ptr, text: u32, choose: u32, modes: u32) -> Ptr {
    const VTABLE_OPTION: u32 = 0x0107_6ee0;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u32(this.addr(), VTABLE_OPTION);
    e.mem.set_u32(this.addr() + OFFSET_4, text);
    e.mem.set_u32(this.addr() + OFFSET_8, choose);
    e.mem.set_u32(this.addr() + FIELD_C, modes);
    this
}

// Typed from 007cf5c0
pub fn startmenu_clear_field_4(e: &mut Engine, this: Ptr) {
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    e.mem.set_u32(this.addr(), 0);
}

// Typed from 007d5120
pub fn startmenu_idle_timer(e: &mut Engine, this: Ptr) {
    const OFFSET_4: u32 = 4;
    let now = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    );
    e.mem.set_u32(this.addr(), now);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
}

// Typed from 007d5140
pub fn startmenu_query_file_entry_load_data(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_6900,
        crate::save::save_file::load_data(e, crate::word_as(this))
    );
    e.mem.u32(this.addr() + OFFSET_10)
}

// Typed from 007d5160
pub fn startmenu_query_file_entry_load_data_2(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_1C: u32 = 0x1c;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_6900,
        crate::save::save_file::load_data(e, crate::word_as(this))
    );
    e.mem.u32(this.addr() + FIELD_1C)
}

// Typed from 007d5180
pub fn startmenu_query_file_entry_load_data_3(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_18: u32 = 0x18;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_6900,
        crate::save::save_file::load_data(e, crate::word_as(this))
    );
    e.mem.u32(this.addr() + OFFSET_18)
}

// Typed from 007d64d0
pub fn option_user_option(e: &mut Engine, this: Ptr) {
    const USER_OPTION_VTABLE: u32 = 0x0107_704c;
    const P_VALUE_STRINGS: u32 = 0x28;
    e.mem.set_u32(this.addr(), USER_OPTION_VTABLE);
    let strings = e.mem.u32(this.addr() + P_VALUE_STRINGS);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(strings))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007c_e690,
        crate::interface::fields::start_menu_option_write_vtable_option(e, crate::word_as(this))
    );
}

// Typed from 007d6950
pub fn startmenu_query_file_entry_load_data_4(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_6900,
        crate::save::save_file::load_data(e, crate::word_as(this))
    );
    e.mem.u32(this.addr() + OFFSET_8)
}

// Typed from 007d6970
pub fn startmenu_query_file_entry_load_data_5(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_14: u32 = 0x14;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_6900,
        crate::save::save_file::load_data(e, crate::word_as(this))
    );
    e.mem.u32(this.addr() + OFFSET_14)
}

// Typed from 007d74c0
pub fn list_box_option_sort(e: &mut Engine, this: Ptr, argument: u32) {
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0083_fd60,
        crate::dispatch::unplaced_b_g1::vats_camera::bs_simple_list_sort(
            e,
            this.byte_add(OFFSET_4),
            argument
        )
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_8f10,
        crate::interface::menu_lists::option_synchronize(e, crate::word_as(this))
    );
}

// Typed from 007d9f90
pub fn startmenu_destruct(e: &mut Engine, this: Ptr) -> Ptr {
    const OPTION_ARRAY_VTABLE: u32 = 0x0107_71d8;
    e.mem.set_u32(this.addr(), OPTION_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 007d9ff0
pub fn startmenu_destruct_2(e: &mut Engine, this: Ptr) {
    const OPTION_ARRAY_VTABLE: u32 = 0x0107_71d8;
    e.mem.set_u32(this.addr(), OPTION_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 007da010
pub fn startmenu_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const USER_OPTION_ARRAY_VTABLE: u32 = 0x0107_71ec;
    e.mem.set_u32(this.addr(), USER_OPTION_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 007da070
pub fn bs_simple_array_destruct_2(e: &mut Engine, this: Ptr) {
    const USER_OPTION_ARRAY_VTABLE: u32 = 0x0107_71ec;
    e.mem.set_u32(this.addr(), USER_OPTION_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 007da090
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0107_7200;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_a110,
        crate::interface::components::construct(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 007da0f0
pub fn bs_simple_array_destruct_3(e: &mut Engine, this: Ptr) {
    const ARRAY_VTABLE: u32 = 0x0107_7200;
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    engine_core::typed_call!(crate::interface::FAMILY, 0x007d_8e20, crate::interface::operations::startmenu_update_array_buffer_release(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 007da240
pub fn start_menu_video_res_video_res(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_8: u32 = 8;
    const FIELD_A: u32 = 0xa;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(this))
    );
    e.mem.set_u16(this.addr() + OFFSET_8, 0);
    e.mem.set_u16(this.addr() + FIELD_A, 0);
    this
}

// Typed from 007da270
pub fn query_actor_value_name(e: &mut Engine, first: u32, second: u32) -> i32 {
    const OFFSET_4: u32 = 4;
    let first_word = e.mem.u32(first + OFFSET_4);
    let first_name = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0066_e950,
        crate::forms::actorvalue::actor_value_get_actor_value_name(e, crate::word_as(first_word))
    );
    let second_word = e.mem.u32(second + OFFSET_4);
    let second_name = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0066_e950,
        crate::forms::actorvalue::actor_value_get_actor_value_name(e, crate::word_as(second_word))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_8b20,
        crate::dispatch::forward::forward_strcmp(
            e,
            crate::word_as(first_name),
            crate::word_as(second_name)
        )
    )
}

// Typed from 007e65a0
pub fn get_text_edit_class(_e: &mut Engine) -> u32 {
    const TEXT_EDIT_CLASS: u32 = 0x41b;
    TEXT_EDIT_CLASS
}

// Typed from 007e7a80
pub fn trait_select_menu_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const TRAIT_SELECT_MENU_VTABLE: u32 = 0x0107_7abc;
    const OFFSET_78: u32 = 0x78;
    const RECORD: u32 = 0xffff_ffff;
    const FIELD_7C: u32 = 0x7c;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c4a0,
        crate::dispatch::menu_lifetime::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), TRAIT_SELECT_MENU_VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_78, RECORD);
    e.mem.set_u32(this.addr() + FIELD_7C, RECORD);
    this
}

// Typed from 007f6900
pub fn vatsmenu_vats_target(e: &mut Engine, this: u32) -> u32 {
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this + OFFSET_8))
    );
    this
}

// Typed from 007fbeb0
pub fn ni_pointer_update_pointer_set(e: &mut Engine, this: u32, flag: u8, pointer: u32) {
    const FIELD_1FC: u32 = 0x1fc;
    const FIELD_1F8: u32 = 0x1f8;
    e.mem.set_u8(this + FIELD_1FC, flag);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this + FIELD_1F8),
            crate::word_as(pointer)
        )
    );
}

// Typed from 00800170
pub fn fovatseffectmanager_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(OFFSET_4)),
            engine_core::Ptr::new(0)
        )
    );
    this
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070_a8e0, interfacemanager_construct(Ptr) -> Ptr),
        entry!(0x0070_b5d0, tile_image_construct(Ptr) -> Ptr),
        entry!(0x0071_4930, interfacemanager_release(Ptr) -> u32),
        entry!(
            0x0071_66f0,
            interfacemanager_update_fade_clock_read(Ptr, u32)
        ),
        entry!(0x0071_6a10, interfacemanager_destruct(Ptr)),
        entry!(0x0071_6a70, interfacemanager_invoke_string_set(Ptr, u32)),
        entry!(0x0071_8d90, interfacemanager_query(Ptr) -> Ptr),
        entry!(0x0071_9230, interfacemanager_destruct_2(Ptr)),
        entry!(0x0071_9b80, interfacemanager_construct_2(Ptr) -> Ptr),
        entry!(0x0072_78c0, recipemenu_query_string_text(u32, u32) -> i32),
        entry!(0x0072_9970, recipemenu_invoke_qsort(Ptr, u32)),
        entry!(0x0072_ce30, recipemenu_construct(Ptr) -> Ptr),
        entry!(0x0073_ad30, bookmenu_destruct(Ptr)),
        entry!(0x0075_93e0, font_text_data_destructor(Ptr)),
        entry!(0x0075_9760, animating_text_manager_construct(Ptr) -> Ptr),
        entry!(0x0075_d130, containermenu_query_tile_get_string(u32, u32) -> i32),
        entry!(0x0075_f8c0, creditsmenu_query_entry_load_data(Ptr) -> u32),
        entry!(0x0076_13f0, creditsmenu_initialize_empty_fixed_string(Ptr) -> Ptr),
        entry!(0x0076_14a0, bs_simple_array_destruct(Ptr)),
        entry!(0x0076_42f0, dialogmenu_construct(Ptr) -> Ptr),
        entry!(0x0076_6a10, animating_text_update_max_of_two(Ptr, u32)),
        entry!(0x0076_8920, hackingmenu_grid_row(Ptr, u32)),
        entry!(0x0076_94f0, animating_text_terminal_io(Ptr) -> Ptr),
        entry!(0x0077_1520, hudmainmenu_invoke_in_order(Ptr)),
        entry!(0x0077_f9c0, hudmainmenu_square(i32) -> i32),
        entry!(0x0078_6bb0, list_box_base_construct(Ptr) -> Ptr),
        entry!(0x0078_8300, levelupmenu_construct(Ptr) -> Ptr),
        entry!(0x0078_8330, levelupmenu_query_allocate(Ptr, u32) -> u32),
        entry!(0x0078_a910, loadingmenu_get_field_1(u32, u32) -> u32),
        entry!(0x0078_d3b0, loadingmenu_construct(Ptr) -> Ptr),
        entry!(0x0078_d420, loadingmenu_destruct(Ptr)),
        entry!(0x0078_d880, loadingmenu_construct_2(Ptr) -> Ptr),
        entry!(0x0078_d8b0, loadingmenu_destruct_2(Ptr)),
        entry!(0x0079_5dc0, love_tester_button_destruct(Ptr)),
        entry!(0x007a_8960, messagemenu_message_menu_entry(Ptr)),
        entry!(0x007a_b230, messagemenu_query_allocator_copy(u32, u32) -> u32),
        entry!(0x007a_b590, messagemenu_construct(u32) -> u32),
        entry!(0x007a_b5f0, messagemenu_destruct(u32)),
        entry!(0x007a_b610, messagemenu_construct_2(u32) -> u32),
        entry!(0x007b_4900, menu_option_construct(u32) -> u32),
        entry!(0x007c_b540, startmenu_option_list_box(Ptr) -> Ptr),
        entry!(0x007c_e620, startmenu_option(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x007c_f5c0, startmenu_clear_field_4(Ptr)),
        entry!(0x007d_5120, startmenu_idle_timer(Ptr)),
        entry!(0x007d_5140, startmenu_query_file_entry_load_data(Ptr) -> u32),
        entry!(0x007d_5160, startmenu_query_file_entry_load_data_2(Ptr) -> u32),
        entry!(0x007d_5180, startmenu_query_file_entry_load_data_3(Ptr) -> u32),
        entry!(0x007d_64d0, option_user_option(Ptr)),
        entry!(0x007d_6950, startmenu_query_file_entry_load_data_4(Ptr) -> u32),
        entry!(0x007d_6970, startmenu_query_file_entry_load_data_5(Ptr) -> u32),
        entry!(0x007d_74c0, list_box_option_sort(Ptr, u32)),
        entry!(0x007d_9f90, startmenu_destruct(Ptr) -> Ptr),
        entry!(0x007d_9ff0, startmenu_destruct_2(Ptr)),
        entry!(0x007d_a010, startmenu_construct(Ptr) -> Ptr),
        entry!(0x007d_a070, bs_simple_array_destruct_2(Ptr)),
        entry!(0x007d_a090, construct(Ptr) -> Ptr),
        entry!(0x007d_a0f0, bs_simple_array_destruct_3(Ptr)),
        entry!(0x007d_a240, start_menu_video_res_video_res(Ptr) -> Ptr),
        entry!(0x007d_a270, query_actor_value_name(u32, u32) -> i32),
        entry!(0x007e_65a0, get_text_edit_class() -> u32),
        entry!(0x007e_7a80, trait_select_menu_construct(Ptr) -> Ptr),
        entry!(0x007f_6900, vatsmenu_vats_target(u32) -> u32),
        entry!(0x007f_beb0, ni_pointer_update_pointer_set(u32, u8, u32)),
        entry!(0x0080_0170, fovatseffectmanager_construct(Ptr) -> Ptr),
    ]
}
