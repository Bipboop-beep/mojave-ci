//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 00705fe0
pub fn fo_rendered_menu_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const RENDERED_TERMINAL_VTABLE: u32 = 0x0106_ebe4;
    const FIELD_D8: u32 = 0xd8;
    const FIELD_E4: u32 = 0xe4;
    e.call(0x007f_aa20, &args![this]);
    e.mem.set_u32(this.addr(), RENDERED_TERMINAL_VTABLE);
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.addr() + FIELD_D8)
    );
    e.call(0x0063_3c90, &args![this.addr() + FIELD_E4, 0u32]);
    this
}

// Typed from 0070a8a0
pub fn timer_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const P_PREV: u32 = 0xc;
    const P_NEXT: u32 = 0x10;
    const F_ELAPSED: u32 = 4;
    const TIMER_DEFAULT_END: u32 = 0x0101_7d00;
    const F_END: u32 = 8;
    e.mem.set_u32(this.byte_add(P_PREV).addr(), 0);
    e.mem.set_u32(this.byte_add(P_NEXT).addr(), 0);
    e.mem.set_f32(this.byte_add(F_ELAPSED).addr(), 0.0);
    let default_end = e.mem.f32(TIMER_DEFAULT_END);
    e.mem.set_f32(this.byte_add(F_END).addr(), default_end);
    e.mem.set_u32(this.addr(), 0);
    this
}

// Typed from 0070ad00
pub fn interfacemanager_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0071_b040, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 0070b6c0
pub fn tile_image_destruct(e: &mut Engine, this: Ptr) {
    const TILE_IMAGE_VTABLE: u32 = 0x0106_f01c;
    const FIELD_40: u32 = 0x40;
    const FIELD_3C: u32 = 0x3c;
    e.mem.set_u32(this.addr(), TILE_IMAGE_VTABLE);
    e.call(0x0066_b0d0, &args![this.addr() + FIELD_40, 0u32]);
    if !e.call(0x0070_9a20, &args![this]).bool() {
        e.call(0x009f_f690, &args![this]);
    }
    e.call(0x0045_cec0, &args![this.addr() + FIELD_40]);
    e.call(0x0045_cec0, &args![this.addr() + FIELD_3C]);
    e.call(0x009f_f340, &args![this]);
}

// Typed from 0070ed30
pub fn inventory_menu_is_keyring_open(e: &mut Engine) -> bool {
    const INVENTORY_MENU: u32 = 0x011d_9ea4;
    const KEYRING_TRAIT: u32 = 0x011d_9eb8;
    let menu = e.mem.u32(INVENTORY_MENU);
    if menu == 0 {
        return false;
    }
    let trait_id = e.mem.u32(KEYRING_TRAIT);
    let tile = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, menu)
    );
    e.call(0x00a0_1230, &args![tile, trait_id]).bool()
}

// Typed from 00713d60
pub fn interfacemanager_initialize_globals_tile_update_depth(e: &mut Engine) {
    const TILE_UPDATE_DEPTH: u32 = 0x011f_32d4;
    e.mem.set_u32(TILE_UPDATE_DEPTH, 0u32);
}

// Typed from 007148c0
pub fn interfacemanager_invoke_object_is_kind(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const KIND_NAME: u32 = 0x0106_f2e0;
    const SLOT: u32 = 0x188;
    if e.call(0x004a_0e10, &args![this, KIND_NAME, 1u32]).bool() {
        e.vcall(this.addr(), SLOT, &args![first, second]);
    }
}

// Typed from 007149b0
pub fn interfacemanager_query_wait_for_single_object(
    e: &mut Engine,
    this: Ptr,
    timeout: u32,
) -> u32 {
    const FIELD_8: u32 = 8;
    const LIMIT: u32 = 0x102;
    let handle = e.mem.u32(this.addr() + FIELD_8);
    let status = e.call(0x00fd_f1c8, &args![handle, timeout]).u32();
    if status == LIMIT {
        1
    } else {
        e.call(0x0040_19a0, &args![this]).u32()
    }
}

// Typed from 007149f0
pub fn interfacemanager_initialize_globals_worker_was_blocked(e: &mut Engine) {
    const WORKER_WAS_BLOCKED: u32 = 0x011f_5b08;
    e.mem.set_u8(WORKER_WAS_BLOCKED, 1u8);
}

// Typed from 00714a00
pub fn interfacemanager_read_global_worker_object(e: &mut Engine) -> bool {
    const WORKER_OBJECT: u32 = 0x011f_5b04;
    const FIELD_1B0: u32 = 0x1b0;
    let manager = e.mem.u32(WORKER_OBJECT);
    (manager != 0) && (e.mem.u8(manager + FIELD_1B0) != 0)
}

// Typed from 00715770
pub fn interfacemanager_xui_is_up(e: &mut Engine) -> bool {
    const FLAGS_OWNER: u32 = 0x011d_aac0;
    const ARGUMENT: u32 = 0x0008_0000;
    if e.call(0x0070_edf0, &args![]).bool() {
        let owner = e.mem.u32(FLAGS_OWNER);
        if e.call(0x004a_4080, &args![owner, ARGUMENT]).bool() {
            return true;
        }
    }
    false
}

// Typed from 007160b0
pub fn interface_manager_force_texture_release(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x1c;
    const TEXTURE_CLEANUP_OWNER: u32 = 0x011d_ea10;
    e.call(0x007f_fe00, &args![]);
    let root = e.call(0x0058_6150, &args![this]).u32();
    e.vcall(root, SLOT, &args![]);
    e.call(0x007a_1670, &args![]);
    let owner = e.mem.u32(TEXTURE_CLEANUP_OWNER);
    e.call(0x0045_2490, &args![owner, 1u32]);
}

// Typed from 00716980
pub fn interfacemanager_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_8: u32 = 8;
    const ACTIVE: u32 = 0x21;
    const CURSOR: u32 = 0x10;
    const CARET_PHASE: u32 = 0x20;
    const MAX_WIDTH: u32 = 0x14;
    const LAST_BLINK_TIME: u32 = 0x1c;
    const FIELD_18: u32 = 0x18;
    e.call(0x0040_37b0, &args![this]);
    e.call(0x0040_37b0, &args![this.addr() + FIELD_8]);
    e.mem.set_u8(this.byte_add(ACTIVE).addr(), 0);
    e.mem.set_i32(this.byte_add(CURSOR).addr(), 0);
    e.mem.set_u8(this.byte_add(CARET_PHASE).addr(), 0);
    e.mem.set_i32(this.byte_add(MAX_WIDTH).addr(), -1);
    e.mem.set_u32(this.byte_add(LAST_BLINK_TIME).addr(), 0);
    e.mem.set_u32(this.byte_add(FIELD_18).addr(), 1);
    this
}

// Typed from 00717010
pub fn interfacemanager_update_string_length(e: &mut Engine, this: Ptr, active: u8) {
    const ACTIVE: u32 = 0x21;
    const CURSOR: u32 = 0x10;
    if (e.mem.u8(this.byte_add(ACTIVE).addr()) == 0) && (active != 0) {
        let length = e.call(0x0040_48e0, &args![this]).i32();
        e.mem.set_i32(this.byte_add(CURSOR).addr(), length);
    }
    e.mem.set_u8(this.byte_add(ACTIVE).addr(), active);
}

// Typed from 00717050
pub fn interfacemanager_update_fade_clock_read(e: &mut Engine, this: Ptr) {
    const FADE_CLOCK: u32 = 0x011f_6394;
    const LAST_BLINK_TIME: u32 = 0x1c;
    const LIMIT: u32 = 0x1f4;
    const CARET_PHASE: u32 = 0x20;
    let now = e.call(0x0082_5c00, &args![FADE_CLOCK]).u32();
    if now.wrapping_sub(e.mem.u32(this.byte_add(LAST_BLINK_TIME).addr())) > LIMIT {
        let phase = e.mem.u8(this.byte_add(CARET_PHASE).addr());
        e.mem
            .set_u8(this.byte_add(CARET_PHASE).addr(), u8::from((phase == 0)));
        e.mem.set_u32(this.byte_add(LAST_BLINK_TIME).addr(), now);
    }
}

// Typed from 00718960
pub fn interfacemanager_clear_offset(e: &mut Engine, this: Ptr, set: u8) {
    const FIELD_66D: u32 = 0x66d;
    const MASK: i32 = 4;
    const VALUE: i32 = 4;
    let address = this.addr() + FIELD_66D;
    let flags = i32::from(e.mem.i8(address));
    let flags = if set != 0 {
        flags | MASK
    } else {
        flags & (!VALUE)
    };
    e.mem.set_u8(address, flags.to_le_bytes()[0]);
}

// Typed from 00718e90
pub fn interfacemanager_get_shift(
    _e: &mut Engine,
    byte_3: u32,
    byte_2: u32,
    byte_1: u32,
    byte_0: u32,
) -> u32 {
    const SHIFT: u32 = 0x18;
    const MASK: u32 = 0xff;
    const SHIFT_2: u32 = 0x10;
    const SHIFT_3: u32 = 8;
    (((byte_3 << SHIFT) | ((byte_2 & MASK) << SHIFT_2)) | ((byte_1 & MASK) << SHIFT_3))
        | (byte_0 & MASK)
}

// Typed from 00719160
pub fn interfacemanager_construct_2(e: &mut Engine, this: Ptr, name: u32, id: u32) -> Ptr {
    const SYSTEM_COLOR_VTABLE: u32 = 0x0106_f418;
    const FIELD_4: u32 = 4;
    const SYSTEM_COLOR_NAME_FORMAT: u32 = 0x0106_f40c;
    e.mem.set_u32(this.addr(), SYSTEM_COLOR_VTABLE);
    let text = this.addr() + FIELD_4;
    e.call(0x0040_37b0, &args![text]);
    e.call(0x0040_6f60, &args![text, SYSTEM_COLOR_NAME_FORMAT, name]);
    e.call(0x004a_fad0, &args![text]);
    let characters = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, text)
    );
    e.call(0x009f_f8a0, &args![characters, id]);
    this
}

// Typed from 00719320
pub fn soft_system_color_get_color(e: &mut Engine, this: Ptr) -> u32 {
    const P_SETTING: u32 = 0xc;
    let setting = e.mem.u32(this.byte_add(P_SETTING).addr());
    let value = e.call(0x0043_d4d0, &args![setting]).u32();
    e.mem.u32(value)
}

// Typed from 00719340
pub fn soft_system_color_set_color(e: &mut Engine, this: Ptr, rgb: u32) {
    const P_SETTING: u32 = 0xc;
    let setting = e.mem.u32(this.byte_add(P_SETTING).addr());
    let value = e.call(0x0043_d4d0, &args![setting]).u32();
    e.mem.set_u32(value, rgb);
}

// Typed from 00719440
pub fn interfacemanager_initialize_shift(
    e: &mut Engine,
    packed: u32,
    byte_3: Ptr,
    byte_2: Ptr,
    byte_1: Ptr,
    byte_0: Ptr,
) {
    const SHIFT: u32 = 0x18;
    const MASK: u32 = 0xff;
    const SHIFT_2: u32 = 0x10;
    const SHIFT_3: u32 = 8;
    e.mem.set_u32(byte_3.addr(), (packed >> SHIFT) & MASK);
    e.mem.set_u32(byte_2.addr(), (packed >> SHIFT_2) & MASK);
    e.mem.set_u32(byte_1.addr(), (packed >> SHIFT_3) & MASK);
    e.mem.set_u32(byte_0.addr(), packed & MASK);
}

// Typed from 00719ae0
pub fn interfacemanager_test_object(e: &mut Engine, _unused_0: Ptr) -> bool {
    const OBJECT: u32 = 0x011d_ea3c;
    let object = e.mem.u32(OBJECT);
    e.call(0x0071_9b00, &args![Ptr::<()>::new(object)]).bool()
}

// Typed from 00719bb0
pub fn interfacemanager_destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0071_9be0, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 00723030
pub fn list_box_belongs_to(e: &mut Engine, this: Ptr, menu: u32) -> bool {
    const P_CONTAINER_RECT: u32 = 0xc;
    let container = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()));
    (!container.is_null()) && (e.call(0x00a0_3c90, &args![container]).u32() == menu)
}

// Typed from 0072ce60
pub fn bs_simple_array_tes_recipe_category_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.call(0x0072_ce90, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 0073af60
pub fn bookmenu_address_of_p_text_tile(e: &mut Engine, this: Ptr) -> bool {
    const P_TEXT_TILE: u32 = 0x28;
    const P_SCROLL_TILE: u32 = 0x2c;
    (e.mem.u32(this.byte_add(P_TEXT_TILE).addr()) != 0)
        && (e.mem.u32(this.byte_add(P_SCROLL_TILE).addr()) != 0)
}

// Typed from 0073b480
pub fn book_menu_close(e: &mut Engine, this: Ptr) {
    const BOOK_MENU_CLASS: u32 = 0x402;
    const ARGUMENT: u32 = 0x1772;
    const P_BOOK: u32 = 0x34;
    const VALUE: u32 = 0x19;
    const VALUE_2: u32 = 0x1b;
    let tile = e.call(0x00a0_9030, &args![BOOK_MENU_CLASS]).u32();
    if (tile == 0) || (e.call(0x00a0_3c90, &args![tile]).u32() == 0) {
        return;
    }
    e.call(0x0070_0320, &args![tile, ARGUMENT, 1u32]);
    let menu = e.call(0x00a0_3c90, &args![tile]).u32();
    e.call(0x00a1_d910, &args![menu]);
    let book = e.mem.u32(this.byte_add(P_BOOK).addr());
    let sound = if e.call(0x0040_9700, &args![book]).bool() {
        VALUE
    } else {
        VALUE_2
    };
    e.call(0x0071_7280, &args![sound]);
}

// Typed from 007533b0
pub fn char_gen_menu_destruct(e: &mut Engine, this: Ptr) {
    const CHAR_GEN_MENU_VTABLE: u32 = 0x0107_1bb4;
    const CHAR_GEN_MENU: u32 = 0x011d_920c;
    const ITEM_LIST: u32 = 0x58;
    e.mem.set_u32(this.addr(), CHAR_GEN_MENU_VTABLE);
    e.mem.set_u32(CHAR_GEN_MENU, 0u32);
    e.call(0x0072_1150, &args![this.byte_add(ITEM_LIST)]);
    e.call(0x00a1_c520, &args![this]);
}

// Typed from 007583b0
pub fn computersmenu_clear_step(e: &mut Engine, this: Ptr, set: u8) {
    const STEP: u32 = 0x74;
    const MASK: u8 = 4;
    const MASK_2: u8 = 0xfb;
    let field = this.addr().wrapping_add(STEP);
    let flags = e.mem.u8(field);
    let flags = if set != 0 {
        flags | MASK
    } else {
        flags & MASK_2
    };
    e.mem.set_u8(field, flags);
}

// Typed from 007598a0
pub fn animating_text_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0072_6cf0, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 0075a0d0
pub fn list_box_unsigned_int_initialize(
    e: &mut Engine,
    this: Ptr,
    container: u32,
    template_name: u32,
) {
    const P_CONTAINER_RECT: u32 = 0xc;
    const P_TEMPLATE_NAME: u32 = 0x18;
    const TEXT_CHILD_LB_SCROLLBAR: u32 = 0x0107_05f8;
    const P_SCROLL_BAR: u32 = 0x14;
    e.mem.set_u32(
        this.byte_add(P_CONTAINER_RECT).addr(),
        (Ptr::<()>::new(container)).addr(),
    );
    e.mem.set_u32(
        this.byte_add(P_TEMPLATE_NAME).addr(),
        (Ptr::<()>::new(template_name)).addr(),
    );
    let container = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()))).addr();
    let scroll_bar = e
        .call(0x00a0_8b20, &args![container, TEXT_CHILD_LB_SCROLLBAR])
        .u32();
    e.mem.set_u32(
        this.byte_add(P_SCROLL_BAR).addr(),
        (Ptr::<()>::new(scroll_bar)).addr(),
    );
}

// Typed from 0075b270
pub fn container_menu_destruct(e: &mut Engine, this: Ptr) {
    const CONTAINER_MENU_VTABLE: u32 = 0x0107_21ac;
    const CONTAINER_MENU: u32 = 0x011d_93f8;
    const REACTIVITY_BARK: u32 = 0x100;
    const CONTAINER: u32 = 0xc8;
    const ITEMS: u32 = 0x98;
    const ACTIVE_MINE_LIST: u32 = 0x78;
    e.mem.set_u32(this.addr(), CONTAINER_MENU_VTABLE);
    e.mem.set_u32(CONTAINER_MENU, 0u32);
    e.call(0x0048_3710, &args![this.byte_add(REACTIVITY_BARK)]);
    e.call(0x0073_08e0, &args![this.byte_add(CONTAINER)]);
    e.call(0x0073_08e0, &args![this.byte_add(ITEMS)]);
    e.call(0x0046_ffb0, &args![this.byte_add(ACTIVE_MINE_LIST)]);
    e.call(0x00a1_c520, &args![this]);
}

// Typed from 0075b6e0
pub fn containermenu_set_flag_holder(e: &mut Engine, value: u8) {
    const FLAG_HOLDER: u32 = 0x011d_8a80;
    const STEP: u32 = 0x4cd;
    let holder = e.mem.u32(FLAG_HOLDER);
    if holder != 0 {
        e.mem.set_u8(holder.wrapping_add(STEP), value);
    }
}

// Typed from 0075d4a0
pub fn container_menu_do_wheel_move(e: &mut Engine, this: Ptr, id: i32, _unused_2: u32) {
    const LIMIT: i32 = 6;
    const VALUE: u32 = 5;
    const FIELD_2: u32 = 2;
    const SLOT: u32 = 0xc;
    if (id != 1) && (id != LIMIT) {
        return;
    }
    let interface = e.call(0x004b_7210, &args![]).u32();
    let direction = e.call(0x0070_ec70, &args![interface]).i32();
    let first = if id != 1 { VALUE } else { 0u32 };
    let button = if direction < 0 {
        first
    } else {
        first + FIELD_2
    };
    e.vcall(this.addr(), SLOT, &args![button, 0u32]);
}

// Typed from 0075f6f0
pub fn creditsmenu_set_step(e: &mut Engine, this: Ptr, mask: u32, set: u8) {
    const STEP: u32 = 0x1a8;
    let field = this.addr().wrapping_add(STEP);
    let flags = e.mem.u32(field);
    let flags = if set != 0 {
        flags | mask
    } else {
        (!mask) & flags
    };
    e.mem.set_u32(field, flags);
}

// Typed from 007614c0
pub fn creditsmenu_query_array_construct_elements(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    const P_BUFFER: u32 = 4;
    const STRIDE: u32 = 4;
    let index = e.call(0x0076_1540, &args![this]).u32();
    let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
    e.call(
        0x0076_1630,
        &args![this, buffer.wrapping_add(index.wrapping_mul(STRIDE)), 1u32],
    );
    let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
    e.call(
        0x0043_ba10,
        &args![buffer.wrapping_add(index.wrapping_mul(STRIDE)), value],
    );
    index
}

// Typed from 007616d0
pub fn creditsmenu_update_array_construct_elements(
    e: &mut Engine,
    this: Ptr,
    capacity: u32,
    size: u32,
) {
    const P_BUFFER: u32 = 4;
    const I_SIZE: u32 = 8;
    const I_RESERVED_SIZE: u32 = 0xc;
    const SLOT: u32 = 4;
    e.mem.set_u32(this.byte_add(P_BUFFER).addr(), 0);
    e.mem.set_u32(this.byte_add(I_SIZE).addr(), 0);
    e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), 0);
    let capacity = if size > capacity { size } else { capacity };
    if capacity != 0 {
        let buffer = e.vcall(this.addr(), SLOT, &args![capacity]).u32();
        e.mem.set_u32(this.byte_add(P_BUFFER).addr(), buffer);
        e.mem
            .set_u32(this.byte_add(I_RESERVED_SIZE).addr(), capacity);
    }
    if size != 0 {
        let buffer = e.mem.u32(this.byte_add(P_BUFFER).addr());
        e.call(0x0076_1630, &args![this, buffer, size]);
        e.mem.set_u32(this.byte_add(I_SIZE).addr(), size);
    }
}

// Typed from 00762150
pub fn dialogmenu_initialize_globals_flag(e: &mut Engine) {
    const FLAG: u32 = 0x011d_cfa4;
    e.mem.set_u8(FLAG, 1u8);
}

// Typed from 007624c0
pub fn dialogmenu_initialize_globals_flag_2(e: &mut Engine) {
    const FLAG: u32 = 0x011d_cfa4;
    e.mem.set_u8(FLAG, 0u8);
}

// Typed from 007627c0
pub fn dialogmenu_get_step(e: &mut Engine, this: Ptr) -> bool {
    const STEP: u32 = 0x25;
    const MASK: i32 = 0x80;
    ((i32::from(i8::from_ne_bytes(
        e.mem.u8(this.addr().wrapping_add(STEP)).to_ne_bytes(),
    ))) & MASK)
        != 0
}

// Typed from 007627e0
pub fn dialogmenu_query_form_type(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x40;
    const LIMIT: u32 = 0x56;
    let prompt = e.mem.u32(this.addr().wrapping_add(STEP));
    if (prompt != 0) && (e.call(0x0040_1170, &args![prompt]).u32() != LIMIT) {
        e.mem.u32(this.addr().wrapping_add(STEP))
    } else {
        0
    }
}

// Typed from 00762820
pub fn dialogmenu_query_form_type_2(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x40;
    const LIMIT: u32 = 0x56;
    let prompt = e.mem.u32(this.addr().wrapping_add(STEP));
    if (prompt != 0) && (e.call(0x0040_1170, &args![prompt]).u32() == LIMIT) {
        e.mem.u32(this.addr().wrapping_add(STEP))
    } else {
        0
    }
}

// Typed from 00762860
pub fn dialog_menu_set_goodbye_state(e: &mut Engine, this: Ptr, topic: u32) {
    const E_GOODBYE_STATE: u32 = 0x2c;
    const VALUE: u32 = 2;
    const ARGUMENT: u32 = 2;
    let info = e.call(0x0096_11e0, &args![topic]).u32();
    if e.call(0x0061_9df0, &args![info]).bool() {
        e.mem.set_u32(this.byte_add(E_GOODBYE_STATE).addr(), VALUE);
        return;
    }
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0045_cd60,
        engine_core::typed::leaf::word_at_28(e, topic)
    );
    if form == e.call(0x0061_a2d0, &args![1u32, ARGUMENT]).u32() {
        e.mem.set_u32(this.byte_add(E_GOODBYE_STATE).addr(), 1);
    }
}

// Typed from 00763fd0
pub fn dialogmenu_get_step_2(e: &mut Engine, this: Ptr) -> bool {
    const STEP: u32 = 0x26;
    const MASK: i32 = 2;
    ((i32::from(i8::from_ne_bytes(
        e.mem.u8(this.addr().wrapping_add(STEP)).to_ne_bytes(),
    ))) & MASK)
        != 0
}

// Typed from 007687d0
pub fn hacking_menu_grid_grid(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 3;
    let rows = e.mem.u32(this.addr());
    if rows != 0 {
        e.call(0x0070_21b0, &args![rows, ARGUMENT]);
    }
}

// Typed from 0076a3b0
pub fn hackingmenu_get(e: &mut Engine, this: Ptr, value: u32) -> bool {
    value
        != (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this)
        ))
}

// Typed from 0076af60
pub fn hackingmenu_get_2(_e: &mut Engine, a: u8, b: u8) -> u8 {
    if a > b {
        a
    } else {
        b
    }
}

// Typed from 0076b2e0
pub fn hackingmenu_query_random_below(e: &mut Engine) -> i32 {
    const ARGUMENT: u32 = 2;
    let random = e.call(0x005a_00a0, &args![ARGUMENT]).i32();
    random.wrapping_add(random).wrapping_sub(1)
}

// Typed from 00772820
pub fn hudmainmenu_get_offset(e: &mut Engine, object: Ptr) -> Ptr {
    const FIELD_CC: u32 = 0xcc;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, object.addr() + FIELD_CC)
    ))
}

// Typed from 007732b0
pub fn hudmainmenu_read_global(e: &mut Engine) -> Ptr {
    const GLOBAL: u32 = 0x011d_96c0;
    const FIELD_21C: u32 = 0x21c;
    let menu = e.mem.u32(GLOBAL);
    Ptr::<()>::new(if menu == 0 {
        0
    } else {
        e.mem.u32(menu + FIELD_21C)
    })
}

// Typed from 007737a0
pub fn hudmainmenu_get_offset_2(e: &mut Engine, object: Ptr, flag: u32) -> bool {
    const FIELD_20: u32 = 0x20;
    ((e.mem.u32(object.addr() + FIELD_20)) & flag) != 0
}

// Typed from 00775210
pub fn hudmainmenu_get_offset_3(e: &mut Engine, subtitle: Ptr) -> Ptr {
    const FIELD_10C: u32 = 0x10c;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, subtitle.addr() + FIELD_10C)
    );
    subtitle
}

// Typed from 0077a590
pub fn hudmainmenu_test_mask(e: &mut Engine, quest: Ptr) -> bool {
    const MASK: u8 = 0x40;
    let flags = e.call(0x005a_8080, &args![quest]).u32();
    (e.mem.u8(flags) & MASK) != 0
}

// Typed from 0077eac0
pub fn hudmainmenu_test_global(e: &mut Engine, target: Ptr) -> bool {
    const GLOBAL: u32 = 0x011c_3f2c;
    let location = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, target)
    );
    let registry = e.mem.u32(GLOBAL);
    !e.call(0x0046_9860, &args![registry, location]).bool()
}

// Typed from 0077fb80
pub fn inventory_menu_destruct(e: &mut Engine, this: Ptr) {
    const INVENTORY_MENU_VTABLE: u32 = 0x0107_39b4;
    const INVENTORY_MENU: u32 = 0x011d_9ea4;
    const ITEM_UPDATE_LIST: u32 = 0x11c;
    const HOT_KEY_WHEEL: u32 = 0xe8;
    const INVENTORY_LIST: u32 = 0xb8;
    e.mem.set_u32(this.addr(), INVENTORY_MENU_VTABLE);
    e.mem.set_u32(INVENTORY_MENU, 0u32);
    e.call(0x0046_ffb0, &args![this.byte_add(ITEM_UPDATE_LIST)]);
    e.call(0x0070_1520, &args![this.byte_add(HOT_KEY_WHEEL)]);
    e.call(0x0073_08e0, &args![this.byte_add(INVENTORY_LIST)]);
    e.call(0x00a1_c520, &args![this]);
}

// Typed from 00782810
pub fn inventorymenu_test_form_type(e: &mut Engine, item: u32) -> bool {
    const LIMIT: u32 = 0x2e;
    if item == 0 {
        return true;
    }
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, item)
    );
    e.call(0x0040_1170, &args![object]).u32() != LIMIT
}

// Typed from 007832e0
pub fn inventorymenu_update_list_restore_state(e: &mut Engine, this: Ptr, row: u32, scroll: u32) {
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    e.mem.set_u32(
        this.addr() + FIELD_24,
        engine_core::x87::x87_quiet_bits(row),
    );
    e.mem.set_u32(
        this.addr() + FIELD_28,
        engine_core::x87::x87_quiet_bits(scroll),
    );
    e.call(0x0073_1360, &args![this, 1u32]);
}

// Typed from 007881d0
pub fn levelupmenu_update_array_is_full(e: &mut Engine, this: Ptr) -> u32 {
    const I_RESERVED_SIZE: u32 = 0xc;
    const VALUE: u32 = 4;
    const SLOT: u32 = 4;
    const P_BUFFER: u32 = 4;
    const I_SIZE: u32 = 8;
    if e.call(0x0043_8b90, &args![this]).bool() {
        if e.mem.u32(this.byte_add(I_RESERVED_SIZE).addr()) == 0 {
            let size = VALUE;
            let buffer = e.vcall(this.addr(), SLOT, &args![size]).u32();
            e.mem.set_u32(this.byte_add(P_BUFFER).addr(), buffer);
            e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), size);
        } else {
            let size = e.call(0x009a_3910, &args![this]).u32();
            let count = e.mem.u32(this.byte_add(I_SIZE).addr());
            e.call(0x009a_3c50, &args![this, size, count]);
            e.mem.set_u32(this.byte_add(I_RESERVED_SIZE).addr(), size);
        }
    }
    let count = e.mem.u32(this.byte_add(I_SIZE).addr());
    e.mem
        .set_u32(this.byte_add(I_SIZE).addr(), count.wrapping_add(1));
    e.mem.u32(this.byte_add(I_SIZE).addr()).wrapping_sub(1)
}

// Typed from 00788360
pub fn levelupmenu_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0078_8390, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 0078a1f0
pub fn loadingmenu_test_sequence_state(e: &mut Engine, model_tile: u32) -> bool {
    const FIELD_3C: u32 = 0x3c;
    let sequence = e.mem.u32(model_tile + FIELD_3C);
    (sequence != 0) && (e.call(0x0080_41a0, &args![sequence]).u32() == 1)
}

// Typed from 0078ada0
pub fn loadingmenu_get_mask(e: &mut Engine, screen: u32) -> bool {
    const MASK: u32 = 0x400;
    ((engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, screen)
    )) & MASK)
        != 0
}

// Typed from 0078bc60
pub fn loadingmenu_get_offset(e: &mut Engine, screen: u32) -> u32 {
    const FIELD_34: u32 = 0x34;
    const STEP: u32 = 0x18;
    e.mem.u32(screen + FIELD_34).wrapping_add(STEP)
}

// Typed from 0078cdf0
pub fn loadingmenu_get_texture(e: &mut Engine, _unused_0: u32) -> u32 {
    const RENDERED_TEXTURE: u32 = 0x011d_ed3c;
    let rendered = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, RENDERED_TEXTURE)
    );
    e.call(0x004b_c320, &args![rendered, 0u32]).u32()
}

// Typed from 0078d200
pub fn loadingmenu_test_current_thread_id(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_4: u32 = 4;
    let thread_id = e.call(0x0040_fc90, &args![]).u32();
    if e.mem.u32(this.addr()) == thread_id {
        let count = e.mem.u32(this.addr() + FIELD_4);
        e.mem.set_u32(this.addr() + FIELD_4, count.wrapping_add(1));
        return true;
    }
    let previous = e.call(0x0043_b460, &args![this, 0u32, thread_id]).u32();
    let held = previous == 0;
    if held {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0040_fbe0,
            engine_core::typed::leaf::nothing(e)
        );
        e.mem.set_u32(this.addr() + FIELD_4, 1);
    }
    held
}

// Typed from 0078d570
pub fn loadingmenu_update_semaphore_release(e: &mut Engine, this: Ptr) {
    const B_FLAG_SUSPENDED: u32 = 0x49;
    const B_FLAG_SUSPEND: u32 = 0x48;
    const BACKGROUND_SEMAPHORE: u32 = 0x30;
    if e.mem.u8(this.byte_add(B_FLAG_SUSPENDED).addr()) != 0 {
        e.mem.set_u8(this.byte_add(B_FLAG_SUSPEND).addr(), 0);
        e.call(0x0044_2550, &args![this.addr() + BACKGROUND_SEMAPHORE]);
    }
}

// Typed from 007a8b10
pub fn menu_destruct(e: &mut Engine, this: Ptr) {
    const MESSAGE_MENU_VTABLE: u32 = 0x0107_566c;
    const WARNING_STATE_FLAG: u32 = 0x0119_f348;
    const MESSAGE_MENU: u32 = 0x011d_a4f0;
    const CHECK_FOR_DELETION: u32 = 0x011d_a4ed;
    const DELETED_DURING_CHECK: u32 = 0x011d_a4ee;
    const FIELD_40: u32 = 0x40;
    e.mem.set_u32(this.addr(), MESSAGE_MENU_VTABLE);
    e.mem.set_u8(WARNING_STATE_FLAG, 1u8);
    e.mem.set_u32(MESSAGE_MENU, 0u32);
    if e.mem.u8(CHECK_FOR_DELETION) != 0 {
        e.mem.set_u8(DELETED_DURING_CHECK, 1u8);
    }
    e.call(0x0076_43c0, &args![this.addr() + FIELD_40]);
    e.call(0x00a1_c520, &args![this]);
}

// Typed from 007aae70
pub fn messagemenu_read_global(e: &mut Engine) {
    const PERK_ACTIVATIONS: u32 = 0x011d_a524;
    const P_ACTIVATED_OBJECT: u32 = 8;
    const P_SCRIPT: u32 = 4;
    const PLAYER: u32 = 0x011d_ea3c;
    let chosen = i32::from(i8::from_ne_bytes(
        e.call(0x0070_3fa0, &args![]).u8().to_ne_bytes(),
    ));
    let count = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, PERK_ACTIVATIONS)
    );
    if chosen != i32::from_ne_bytes(count.wrapping_sub(1).to_ne_bytes()) {
        let element = e
            .call(
                0x006a_7ad0,
                &args![PERK_ACTIVATIONS, u32::from_ne_bytes(chosen.to_ne_bytes())],
            )
            .u32();
        let perk = Ptr::<()>::new(e.mem.u32(element));
        let object = e.mem.u32(perk.byte_add(P_ACTIVATED_OBJECT).addr());
        let element = e
            .call(
                0x006a_7ad0,
                &args![PERK_ACTIVATIONS, u32::from_ne_bytes(chosen.to_ne_bytes())],
            )
            .u32();
        let perk = Ptr::<()>::new(e.mem.u32(element));
        let script = e.mem.u32(perk.byte_add(P_SCRIPT).addr());
        e.call(0x005a_c1e0, &args![script, object, 0u32, 0u32, 0u32]);
    } else {
        let element = e
            .call(
                0x006a_7ad0,
                &args![PERK_ACTIVATIONS, u32::from_ne_bytes(chosen.to_ne_bytes())],
            )
            .u32();
        let perk = Ptr::<()>::new(e.mem.u32(element));
        let object = e.mem.u32(perk.byte_add(P_ACTIVATED_OBJECT).addr());
        let count = e.call(0x0077_8930, &args![object]).i32();
        let player = e.mem.u32(PLAYER);
        let element = e
            .call(
                0x006a_7ad0,
                &args![PERK_ACTIVATIONS, u32::from_ne_bytes(chosen.to_ne_bytes())],
            )
            .u32();
        let perk = Ptr::<()>::new(e.mem.u32(element));
        let object = e.mem.u32(perk.byte_add(P_ACTIVATED_OBJECT).addr());
        e.call(0x0057_3170, &args![object, player, 0u32, 0u32, count]);
    }
    e.call(0x0084_54f0, &args![PERK_ACTIVATIONS, 1u32]);
}

// Typed from 007aafb0
pub fn messagemenu_query_string_index_assert(e: &mut Engine, this: u32, index: u32) -> u32 {
    const FIELD_14: u32 = 0x14;
    if index > e.mem.u32(this + FIELD_14) {
        e.call(0x00ec_7c56, &args![]);
    }
    let data = e.call(0x0044_a970, &args![this]).u32();
    data.wrapping_add(index)
}

// Typed from 007ab640
pub fn bs_simple_array_perk_activation_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    e.call(0x007a_b670, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 007ab810
pub fn read_global_entered_name(e: &mut Engine) -> u32 {
    const ENTERED_NAME: u32 = 0x011d_aed8;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, ENTERED_NAME)
    )
}

// Typed from 007ab9a0
pub fn stats_menu_update_set_string(e: &mut Engine, this: Ptr, name: u32) {
    const FIELD_28: u32 = 0x28;
    const FIELD_D0: u32 = 0xd0;
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 0x20;
    const FIELD_4: u32 = 4;
    const ARGUMENT_2: u32 = 0x1772;
    const FIELD_24: u32 = 0x24;
    const VALUE: u32 = 2;
    if name != 0 {
        let form = e.mem.u32(this.addr() + FIELD_28);
        e.call(0x0048_9100, &args![form + FIELD_D0, name]);
        let form = e.mem.u32(this.addr() + FIELD_28);
        e.vcall(form, SLOT, &args![ARGUMENT]);
        e.call(0x007d_f4e0, &args![]);
    }
    let tile = e.mem.u32(this.addr() + FIELD_4);
    e.call(0x0070_0320, &args![tile, ARGUMENT_2, 1u32]);
    e.mem.set_u32(this.addr() + FIELD_24, VALUE);
}

// Typed from 007ad9c0
pub fn racesexmenu_test_head_part_list(e: &mut Engine, option: u32) -> bool {
    const RACE_SEX_MENU_ME: u32 = 0x011d_a634;
    const FIELD_D8: u32 = 0xd8;
    if option == 0 {
        return false;
    }
    let me = e.mem.u32(RACE_SEX_MENU_ME);
    if (me == 0) || (e.mem.u32(me + FIELD_D8) == 0) {
        return false;
    }
    let player_base = e.mem.u32(me + FIELD_D8);
    let parts = e.call(0x0060_2170, &args![player_base]).u32();
    if u8::from(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0082_56d0,
        engine_core::typed::leaf::both_words_zero(e, parts)
    )) != 0
    {
        return false;
    }
    let me = e.mem.u32(RACE_SEX_MENU_ME);
    let player_base = e.mem.u32(me + FIELD_D8);
    let parts = e.call(0x0060_2170, &args![player_base]).u32();
    let first = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, parts)
    );
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, option)
    );
    e.mem.u32(first) == object
}

// Typed from 007adc30
pub fn race_sex_menu_get_flag(e: &mut Engine, this: Ptr, bit: u32) -> bool {
    const FIELD_EC: u32 = 0xec;
    let flags = e.mem.u32(this.addr() + FIELD_EC);
    (1u32.wrapping_shl(bit) & flags) != 0
}

// Typed from 007adc60
pub fn race_sex_menu_set_flag(e: &mut Engine, this: Ptr, bit: u32, on: bool) {
    const FIELD_EC: u32 = 0xec;
    let flags = e.mem.u32(this.addr() + FIELD_EC);
    let mask = 1u32.wrapping_shl(bit);
    let flags = if on { flags | mask } else { flags & (!mask) };
    e.mem.set_u32(this.addr() + FIELD_EC, flags);
}

// Typed from 007b1e50
pub fn racesexmenu_get_offset(e: &mut Engine, this: u32) -> u32 {
    const FIELD_A8: u32 = 0xa8;
    let slot = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this + FIELD_A8)
    );
    e.mem.u32(slot)
}

// Typed from 007b2570
pub fn racesexmenu_get_offset_2(e: &mut Engine, this: u32) -> u8 {
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    let inner = e.mem.u32(this + FIELD_C);
    u8::from(((inner != 0) && (e.mem.u32(inner + FIELD_8) != 0)))
}

// Typed from 007b3810
pub fn racesexmenu_invoke_set_string_trait(e: &mut Engine, this: Ptr, text: u32) {
    const ARGUMENT: u32 = 0x1009;
    let tile = e.mem.u32(this.addr());
    if (tile != 0) && (text != 0) {
        e.call(0x00a0_1350, &args![tile, ARGUMENT, text, 1u32]);
    }
}

// Typed from 007b3970
pub fn menu_option_set_enabled(e: &mut Engine, this: Ptr, enabled: u8) {
    const ENABLED_TRAIT_NAME: u32 = 0x0107_0244;
    let tile = e.mem.u32(this.addr());
    if tile == 0 {
        return;
    }
    let trait_id = e
        .call(0x00a0_0940, &args![ENABLED_TRAIT_NAME, u32::MAX])
        .u32();
    let tile = e.mem.u32(this.addr());
    e.call(0x0070_0320, &args![tile, trait_id, u32::from(enabled)]);
}

// Typed from 007b39e0
pub fn menu_option_list_menu_option_list(
    e: &mut Engine,
    this: Ptr,
    number: u32,
    caption: u32,
) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const VALUE: u32 = 0x14;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const RACE_SEX_MENU_ME: u32 = 0x011d_a634;
    const FIELD_78: u32 = 0x78;
    const LIST_ITEM_TEMPLATE: u32 = 0x0107_5b10;
    const FIELD_14: u32 = 0x14;
    const ARGUMENT: u32 = 0x1004;
    const TRAIT_STRING: u32 = 0xfc4;
    const ARGUMENT_2: u32 = 0xfaf;
    const HEADER_TRAIT_NAME: u32 = 0x0107_5b5c;
    const FIELD_20: u32 = 0x20;
    let base = this.addr();
    e.call(0x0048_f200, &args![this]);
    e.mem.set_u32(base + FIELD_10, VALUE);
    e.mem.set_u32(base + FIELD_C, VALUE);
    e.mem.set_f32(base + FIELD_18, 0.0);
    e.mem.set_u32(base + FIELD_1C, 0);
    let me = e.mem.u32(RACE_SEX_MENU_ME);
    let first_tile = e.mem.u32(me + FIELD_78);
    let me = e.mem.u32(RACE_SEX_MENU_ME);
    let rendered = e
        .call(
            0x00a1_ddb0,
            &args![me, first_tile, LIST_ITEM_TEMPLATE, 0u32],
        )
        .u32();
    e.mem.set_u32(base + FIELD_14, rendered);
    let tile = e.mem.u32(base + FIELD_14);
    e.call(0x0070_0320, &args![tile, ARGUMENT, number]);
    let tile = e.mem.u32(base + FIELD_14);
    e.call(0x00a0_1350, &args![tile, TRAIT_STRING, caption, 1u32]);
    let tile = e.mem.u32(base + FIELD_14);
    e.call(0x0070_0320, &args![tile, ARGUMENT_2, 0u32]);
    let trait_id = e
        .call(0x00a0_0940, &args![HEADER_TRAIT_NAME, u32::MAX])
        .u32();
    let tile = e.mem.u32(base + FIELD_14);
    e.call(0x0070_0320, &args![tile, trait_id, 1u32]);
    let tile = e.mem.u32(base + FIELD_14);
    e.call(0x00a0_4640, &args![tile, 0u32]);
    e.mem.set_u32(base + FIELD_20, 0);
    this
}

// Typed from 007b3af0
pub fn racesexmenu_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0;
    let base = this.addr();
    let tile = e.mem.u32(base + FIELD_14);
    if tile != 0 {
        e.vcall(tile, SLOT, &args![1u32]);
    }
    e.mem.set_u32(base + FIELD_14, 0);
    e.call(0x007b_45b0, &args![this]);
    e.call(0x004a_1a30, &args![this]);
}

// Typed from 007b3fa0
pub fn racesexmenu_destruct_2(e: &mut Engine, this: u32, flags: u32) -> u32 {
    e.call(0x0048_3710, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 007b3fd0
pub fn menu_option_list_focus(e: &mut Engine, this: Ptr, focus: bool) -> u8 {
    const P_HIGHLIGHTED: u32 = 0x20;
    const ARGUMENT: u32 = 0xfc3;
    if focus {
        let highlighted = e.mem.u32(this.byte_add(P_HIGHLIGHTED).addr());
        if (highlighted == 0) || (e.mem.u32(highlighted) == 0) {
            return 0;
        }
        let tile = e.mem.u32(highlighted);
        let interface = e.call(0x004b_7210, &args![]).u32();
        e.call(0x0071_5860, &args![interface, tile, ARGUMENT, 1u32]);
    } else {
        let interface = e.call(0x004b_7210, &args![]).u32();
        e.call(0x0071_5860, &args![interface, 0u32, ARGUMENT, 1u32]);
        e.mem.set_u32(this.byte_add(P_HIGHLIGHTED).addr(), 0);
    }
    1
}

// Typed from 007bfb30
pub fn sleep_wait_menu_sleep_wait_menu(e: &mut Engine, this: Ptr) -> Ptr {
    const SLEEP_WAIT_MENU_VTABLE: u32 = 0x0107_63ac;
    const ELAPSED_SECS: u32 = 0x40;
    const RESTING_ACTIVE: u32 = 0x44;
    const PREV_QUANTITY: u32 = 0x48;
    const BUTTON_RELEASED: u32 = 0x46;
    const CURRENT_VALUE_TEXT: u32 = 0x0107_02d8;
    const CURRENT_VALUE_TRAIT: u32 = 0x011d_a918;
    let base = this.addr();
    e.call(0x00a1_c4a0, &args![this]);
    e.mem.set_u32(base, SLEEP_WAIT_MENU_VTABLE);
    e.mem.set_u32(base + ELAPSED_SECS, 0.0f32.to_bits());
    e.mem.set_u8(base + RESTING_ACTIVE, 0);
    e.mem.set_u32(base + PREV_QUANTITY, 0.0f32.to_bits());
    e.mem.set_u8(base + BUTTON_RELEASED, 0);
    let id = e.call(0x00a0_1860, &args![CURRENT_VALUE_TEXT]).u32();
    e.mem.set_u32(CURRENT_VALUE_TRAIT, id);
    this
}

// Typed from 007bfc00
pub fn sleep_wait_menu_destruct(e: &mut Engine, this: Ptr) {
    const SLEEP_WAIT_MENU_VTABLE: u32 = 0x0107_63ac;
    const OPEN_MENU: u32 = 0x011d_a920;
    e.mem.set_u32(this.addr(), SLEEP_WAIT_MENU_VTABLE);
    e.mem.set_u32(OPEN_MENU, 0u32);
    e.call(0x00a1_c520, &args![this]);
}

// Typed from 007c06f0
pub fn slot_machine_menu_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const SLOT_MACHINE_MENU_VTABLE: u32 = 0x0107_64dc;
    const FIELD_114: u32 = 0x114;
    const ARGUMENT: u32 = 4;
    const ARGUMENT_2: u32 = 8;
    const ELEMENT_CONSTRUCT: u32 = 0x0066_94e0;
    const ELEMENT_DESTRUCT: u32 = 0x0045_cec0;
    const LABEL_TRAIT_NAME: u32 = 0x0106_ed18;
    const LABEL_TRAIT: u32 = 0x011d_a99c;
    const TABLE_TRAIT_NAME: u32 = 0x0106_ec90;
    const TABLE_TRAIT: u32 = 0x011d_a998;
    const FIELD_28: u32 = 0x28;
    const FIELD_F4: u32 = 0xf4;
    const PLAYER: u32 = 0x011d_ea3c;
    const FIELD_154: u32 = 0x154;
    const FIELD_FC: u32 = 0xfc;
    const CASINO: u32 = 0x011d_a9ac;
    const FIELD_D4: u32 = 0xd4;
    let base = this.addr();
    e.call(0x00a1_c4a0, &args![this]);
    e.mem.set_u32(base, SLOT_MACHINE_MENU_VTABLE);
    e.call(
        0x00ec_782f,
        &args![
            base + FIELD_114,
            ARGUMENT,
            ARGUMENT_2,
            ELEMENT_CONSTRUCT,
            ELEMENT_DESTRUCT
        ],
    );
    let label = e
        .call(0x00a0_0940, &args![LABEL_TRAIT_NAME, u32::MAX])
        .u32();
    e.mem.set_u32(LABEL_TRAIT, label);
    let value = e
        .call(0x00a0_0940, &args![TABLE_TRAIT_NAME, u32::MAX])
        .u32();
    e.mem.set_u32(TABLE_TRAIT, value);
    e.mem.set_u32(base + FIELD_28, 0);
    e.mem.set_u32(base + FIELD_F4, 0);
    let player = e.mem.u32(PLAYER);
    let word = e.call(0x007b_8f10, &args![player]).u32();
    e.mem.set_u32(base + FIELD_154, word);
    e.mem.set_u32(base + FIELD_FC, 1);
    let casino = e.mem.u32(CASINO);
    if e.call(0x0073_16d0, &args![casino]).u32() != 0 {
        let casino = e.mem.u32(CASINO);
        let chip = e.call(0x0073_16d0, &args![casino]).u32();
        let player = e.mem.u32(PLAYER);
        let chips = e.call(0x0057_5610, &args![player, chip]).u32();
        e.mem.set_u32(base + FIELD_D4, chips);
    }
    this
}

// Typed from 007cb710
pub fn startmenu_construct(e: &mut Engine) -> Ptr {
    const LAZY_OBJECT: u32 = 0x011d_aac4;
    const ARGUMENT: u32 = 8;
    if e.mem.u32(LAZY_OBJECT) == 0 {
        let block = e.call(0x0040_1000, &args![ARGUMENT]).u32();
        let object = if block == 0 {
            0u32
        } else {
            e.call(0x0041_43c0, &args![block]).u32()
        };
        e.mem.set_u32(LAZY_OBJECT, object);
    }
    Ptr::<()>::new(e.mem.u32(LAZY_OBJECT))
}

// Typed from 007cb7a0
pub fn startmenu_initialize_globals(e: &mut Engine) {
    const LAZY_OBJECT: u32 = 0x011d_aac4;
    let object = e.mem.u32(LAZY_OBJECT);
    if object != 0 {
        e.call(0x0040_1030, &args![object]);
    }
    e.mem.set_u32(LAZY_OBJECT, 0u32);
}

// Typed from 007cc5d0
pub fn startmenu_option(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    const FIELD_C: u32 = 0xc;
    ((e.mem.u32(this.addr() + FIELD_C)) & mask) != 0
}

// Typed from 007cc680
pub fn startmenu_clear_offset(e: &mut Engine, this: Ptr, on: u8) {
    const FIELD_244: u32 = 0x244;
    const MASK: u32 = 0x80;
    const VALUE: u32 = 0x80;
    let flags = e.mem.u32(this.addr() + FIELD_244);
    let flags = if on != 0 {
        flags | MASK
    } else {
        flags & (!VALUE)
    };
    e.mem.set_u32(this.addr() + FIELD_244, flags);
}

// Typed from 007ce660
pub fn start_menu_option_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x007c_e690, &args![this]);
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 007ce970
pub fn startmenu_destruct(e: &mut Engine, _unused: u32, item: u32) -> u32 {
    const SLOT: u32 = 0;
    if item == 0 {
        return 0;
    }
    e.vcall(item, SLOT, &args![1u32]).u32()
}

// Typed from 007cf670
pub fn start_menu_do_down_click(e: &mut Engine, _this: Ptr, code: i32, tile: Ptr) {
    const LIMIT: i32 = 0x64;
    const LIMIT_2: i32 = 0x65;
    const TRAIT_BRIGHTNESS: u32 = 0xff5;
    if (!tile.is_null()) && ((code == LIMIT) || (code == LIMIT_2)) {
        e.call(0x0070_0320, &args![tile, TRAIT_BRIGHTNESS, u32::MAX]);
    }
}

// Typed from 007d0660
pub fn startmenu_address_of_offset(_e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_418: u32 = 0x418;
    this.byte_add(FIELD_418)
}

// Typed from 007d1400
pub fn startmenu_invoke_set_hardcore(e: &mut Engine, this: Ptr, value: u32) {
    if (value == 1) || (value == 0) {
        e.call(0x0096_9e90, &args![this, value, 0u32]);
    }
}

// Typed from 007d14c0
pub fn startmenu_set_flags_object(e: &mut Engine, flags: u32, value: u32) {
    const FLAGS_OBJECT: u32 = 0x011d_96c0;
    const FIELD_1C0: u32 = 0x1c0;
    let object = e.mem.u32(FLAGS_OBJECT);
    if object == 0 {
        return;
    }
    let old = e.mem.u32(object + FIELD_1C0);
    let object = e.mem.u32(FLAGS_OBJECT);
    let new = if value != 0 {
        old | flags
    } else {
        (!flags) & old
    };
    e.mem.set_u32(object + FIELD_1C0, new);
}

// Typed from 007d30b0
pub fn startmenu_set_object(e: &mut Engine, value: u8) {
    const OBJECT: u32 = 0x011f_35cc;
    const FIELD_1B88: u32 = 0x1b88;
    if e.mem.u32(OBJECT) != 0 {
        let object = e.mem.u32(OBJECT);
        e.mem.set_u8(object + FIELD_1B88, value);
    }
}

// Typed from 007d5280
pub fn startmenu_address_of_offset_2(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_40: u32 = 0x40;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_40))
    )
}

// Typed from 007d5eb0
pub fn startmenu_idle_timer(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    if !e.call(0x007d_5f10, &args![this]).bool() {
        return 0;
    }
    if e.call(0x007d_5f30, &args![this]).bool() {
        (e.mem.u32(this.addr() + FIELD_4)).wrapping_sub(e.mem.u32(this.addr()))
    } else {
        let now = e.call(0x0045_7fe0, &args![]).u32();
        now.wrapping_sub(e.mem.u32(this.addr()))
    }
}

// Typed from 007d6120
pub fn startmenu_get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_2C: u32 = 0x2c;
    u32::from(((e.mem.u32(this.addr() + FIELD_2C)) != 0))
}

// Typed from 007d6140
pub fn startmenu_get_offset_2(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_30: u32 = 0x30;
    u32::from(((e.mem.u32(this.addr() + FIELD_30)) != 0))
}

// Typed from 007d61b0
pub fn startmenu_initialize_limit(e: &mut Engine, selector: Ptr) -> Ptr {
    const LIMIT: i32 = 4;
    let next = e.mem.i32(selector.addr()).wrapping_add(1);
    e.mem
        .set_i32(selector.addr(), if next >= LIMIT { 0 } else { next });
    selector
}

// Typed from 007d6510
pub fn start_menu_option_list_box_get_highlight_target(
    e: &mut Engine,
    this: Ptr,
    direction: u32,
) -> u32 {
    const LIMIT: u32 = 0xf;
    const LIMIT_2: u32 = 0x10;
    if (direction == LIMIT) || (direction == LIMIT_2) {
        0
    } else {
        e.call(0x007d_76e0, &args![this, direction]).u32()
    }
}

// Typed from 007d6bd0
pub fn startmenu_test_form_fn_570_f40(e: &mut Engine, this: Ptr, clear: bool) -> bool {
    const FIELD_244: u32 = 0x244;
    let result = e.call(0x0057_0f40, &args![this]).bool();
    let flags = e.mem.u32(this.addr() + FIELD_244);
    let flags = if !clear { flags | 1 } else { flags & (!1) };
    e.mem.set_u32(this.addr() + FIELD_244, flags);
    result
}

// Typed from 007d7630
pub fn startmenu_is_visible(e: &mut Engine, this: Ptr) -> bool {
    const P_CONTAINER_RECT: u32 = 0xc;
    let container = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_RECT).addr()));
    (!container.is_null()) && e.call(0x00a0_40a0, &args![container]).bool()
}

// Typed from 007d86c0
pub fn startmenu_query_file_entry_list_get_at(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    flag: u8,
) -> u32 {
    const LIST_ITEM_DATA: u32 = 4;
    let item = e
        .call(0x007a_6fa0, &args![this, index, u32::from(flag)])
        .u32();
    if item == 0 {
        0
    } else {
        e.mem.u32(item + LIST_ITEM_DATA)
    }
}

// Typed from 007e4260
pub fn surgery_menu_do_key(e: &mut Engine, this: Ptr, key: u32) -> bool {
    const LIMIT: u32 = 0x57;
    const LIMIT_2: u32 = 0x77;
    const SLOT: u32 = 0xc;
    const ARGUMENT: u32 = 6;
    const LIMIT_3: u32 = 0x53;
    const LIMIT_4: u32 = 0x73;
    const ARGUMENT_2: u32 = 5;
    if (key == LIMIT) || (key == LIMIT_2) {
        e.vcall(this.addr(), SLOT, &args![ARGUMENT, 0u32]);
        return true;
    }
    if (key == LIMIT_3) || (key == LIMIT_4) {
        e.vcall(this.addr(), SLOT, &args![ARGUMENT_2, 0u32]);
        return true;
    }
    false
}

// Typed from 007e4fc0
pub fn surgerymenu_get_stride(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STRIDE: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    index
        .wrapping_mul(STRIDE)
        .wrapping_add(e.mem.u32(this.addr() + FIELD_18))
}

// Typed from 007e6760
pub fn test(e: &mut Engine, this: Ptr) -> bool {
    e.call(0x007a_b810, &args![this]).u32() != 0
}

// Typed from 007e6910
pub fn menu_destruct_2(e: &mut Engine, this: Ptr) {
    const TRAIT_MENU_VTABLE: u32 = 0x0107_79bc;
    const TRAIT_MENU_ME: u32 = 0x011d_af74;
    const AVAILABLE_PERKS: u32 = 0x84;
    const PERKS_LIST: u32 = 0x54;
    let base = this.addr();
    e.mem.set_u32(base, TRAIT_MENU_VTABLE);
    e.mem.set_u32(TRAIT_MENU_ME, 0u32);
    e.call(0x0046_ffb0, &args![base + AVAILABLE_PERKS]);
    e.call(0x0078_6c80, &args![base + PERKS_LIST]);
    e.call(0x00a1_c520, &args![base]);
}

// Typed from 007e6e10
pub fn trait_menu_close(e: &mut Engine) {
    const TRAIT_MENU_ME: u32 = 0x011d_af74;
    const PERKS_LIST: u32 = 0x54;
    const CALLBACK_APPLY_SELECTED: u32 = 0x007e_76e0;
    const RECORD: u32 = 0x7fff_ffff;
    const PLAYER: u32 = 0x011d_ea3c;
    const ARGUMENT: u32 = 0x1772;
    e.call(0x0077_da30, &args![]);
    let menu = e.mem.u32(TRAIT_MENU_ME);
    if menu == 0 {
        return;
    }
    e.call(
        0x0073_14c0,
        &args![menu + PERKS_LIST, CALLBACK_APPLY_SELECTED, 0u32, RECORD],
    );
    let player = e.mem.u32(PLAYER);
    let progression = e.call(0x0046_4e10, &args![player]).u32();
    if e.call(0x008d_51f0, &args![progression]).bool() {
        let player = e.mem.u32(PLAYER);
        e.call(0x008c_3c40, &args![player, 1u32, 0u32]);
    }
    e.call(0x007d_f4e0, &args![]);
    e.call(0x007d_f5d0, &args![]);
    let menu = e.mem.u32(TRAIT_MENU_ME);
    let tile = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, menu)
    );
    e.call(0x0070_0320, &args![tile, ARGUMENT, 1u32]);
    let menu = e.mem.u32(TRAIT_MENU_ME);
    e.call(0x00a1_d910, &args![menu]);
    e.mem.set_u32(TRAIT_MENU_ME, 0u32);
}

// Typed from 007e73c0
pub fn trait_menu_do_idle(e: &mut Engine, this: Ptr) {
    const FADE_STATE: u32 = 0x24;
    const LIMIT: u32 = 4;
    const IDLE_FLAG_OBJECT: u32 = 0x011f_2250;
    if ((e.mem.u32(this.addr() + FADE_STATE)) == LIMIT)
        && (!e.call(0x0052_5430, &args![IDLE_FLAG_OBJECT]).bool())
    {
        e.call(0x00a1_dc20, &args![this, 0u32]);
    }
}

// Typed from 007e75d0
pub fn trait_menu_do_gamepad_up_event(
    e: &mut Engine,
    this: Ptr,
    button: u32,
    _unused_2: u32,
) -> bool {
    const LIMIT: u32 = 0xb;
    const FIELD_40: u32 = 0x40;
    const ARGUMENT: u32 = 0xfaf;
    const SLOT: u32 = 0xc;
    const ARGUMENT_2: u32 = 6;
    if button != LIMIT {
        return false;
    }
    let tile = e.mem.u32(this.addr() + FIELD_40);
    if !e.call(0x00a0_1230, &args![tile, ARGUMENT]).bool() {
        return false;
    }
    e.call(0x0070_6f30, &args![1u32]);
    e.vcall(this.addr(), SLOT, &args![ARGUMENT_2, 0u32]);
    true
}

// Typed from 007e76e0
pub fn traitmenu_invoke_tile_is_true(e: &mut Engine, tile: u32, perk: u32) {
    const USER_TRAIT: u32 = 0x011d_af5c;
    const PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x4a0;
    const SLOT_2: u32 = 0x498;
    const FIELD_1: u32 = 1;
    let trait_id = e.mem.u32(USER_TRAIT);
    if !e.call(0x00a0_1230, &args![tile, trait_id]).bool() {
        return;
    }
    let player = e.mem.u32(PLAYER);
    let rank = u32::from(e.vcall(player, SLOT, &args![perk, 0u32]).u8());
    let player = e.mem.u32(PLAYER);
    e.vcall(player, SLOT_2, &args![perk, rank + FIELD_1, 0u32]);
}

// Typed from 007e7b30
pub fn trait_select_menu_destruct(e: &mut Engine, this: Ptr) {
    const TRAIT_SELECT_MENU_VTABLE: u32 = 0x0107_7abc;
    const TRAIT_SELECT_MENU_ME: u32 = 0x011d_b00c;
    e.mem.set_u32(this.addr(), TRAIT_SELECT_MENU_VTABLE);
    e.mem.set_u32(TRAIT_SELECT_MENU_ME, 0u32);
    e.call(0x00a1_c520, &args![this]);
}

// Typed from 007e7de0
pub fn trait_select_menu_close(e: &mut Engine) {
    const TRAIT_SELECT_MENU_ME: u32 = 0x011d_b00c;
    const FLAGS_OBJECT: u32 = 0x011d_df38;
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const ARGUMENT: u32 = 0x1772;
    if e.mem.u32(TRAIT_SELECT_MENU_ME) == 0 {
        return;
    }
    let object = e.mem.u32(FLAGS_OBJECT);
    if !e.call(0x0042_ce10, &args![object]).bool() {
        e.call(0x0097_5d10, &args![PROCESS_LISTS]);
    }
    let me = e.mem.u32(TRAIT_SELECT_MENU_ME);
    let tile = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, me)
    );
    e.call(0x0070_0320, &args![tile, ARGUMENT, 1u32]);
    let me = e.mem.u32(TRAIT_SELECT_MENU_ME);
    e.call(0x00a1_d910, &args![me]);
}

// Typed from 007e9130
pub fn vats_menu_destruct(e: &mut Engine, this: Ptr) {
    const VATS_MENU_VTABLE: u32 = 0x0107_00d4;
    const FADER_MANAGER: u32 = 0x011d_8804;
    const STATIC: u32 = 0x011d_b0d4;
    const SLOT: u32 = 0;
    const FIELD_11C: u32 = 0x11c;
    const FIELD_B0: u32 = 0xb0;
    let base = this.addr();
    e.mem.set_u32(base, VATS_MENU_VTABLE);
    let fader = e.mem.u32(FADER_MANAGER);
    e.call(0x0070_10e0, &args![fader, 0u32, 0u32]);
    e.call(0x007f_6920, &args![]);
    let holder = e.mem.u32(STATIC);
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, holder)
    );
    if object != 0 {
        e.vcall(object, SLOT, &args![1u32]);
    }
    e.mem.set_u32(STATIC, 0u32);
    e.call(0x009c_a4c0, &args![base + FIELD_11C]);
    e.call(0x0072_3820, &args![base + FIELD_B0]);
    e.call(0x00a1_c520, &args![this]);
}

// Typed from 007f3bf0
pub fn vats_menu_get_actor_value_from_body_part(e: &mut Engine, _this: Ptr, limb: u32) -> u32 {
    const TARGET_REFERENCE: u32 = 0x011f_21cc;
    const SLOT: u32 = 0x100;
    const VALUE: u32 = 0x1a;
    const SLOT_2: u32 = 0x180;
    const LIMIT: u32 = 0xe;
    let reference = e.mem.u32(TARGET_REFERENCE);
    if (reference == 0) || (!e.vcall(reference, SLOT, &args![]).bool()) {
        return VALUE;
    }
    let reference = e.mem.u32(TARGET_REFERENCE);
    let base = e.call(0x0041_81e0, &args![reference]).u32();
    let body_parts = e.vcall(base, SLOT_2, &args![]).u32();
    if body_parts != 0 {
        let part = e.call(0x005e_50f0, &args![body_parts, limb]).u32();
        if part != 0 {
            return u32::from_ne_bytes(
                i32::from(i8::from_ne_bytes(
                    e.call(0x005e_5190, &args![part]).u8().to_ne_bytes(),
                ))
                .to_ne_bytes(),
            );
        }
    }
    if limb == LIMIT {
        u32::MAX
    } else {
        VALUE
    }
}

// Typed from 007f6820
pub fn vatsmenu_chance_to_hit(e: &mut Engine, this: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_2D: u32 = 0x2d;
    const FIELD_2E: u32 = 0x2e;
    const FIELD_2F: u32 = 0x2f;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this)
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this + FIELD_8)
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this + FIELD_14)
    );
    e.mem.set_i32(this + FIELD_20, -1);
    e.mem.set_f32(this + FIELD_24, 0.0);
    e.mem.set_f32(this + FIELD_28, 0.0);
    e.mem.set_u8(this + FIELD_2C, 0);
    e.mem.set_u8(this + FIELD_2D, 0);
    e.mem.set_u8(this + FIELD_2E, 1);
    e.mem.set_u8(this + FIELD_2F, 1);
    e.mem.set_u32(this + FIELD_30, 0);
    e.mem.set_f32(this + FIELD_34, 0.0);
    e.mem.set_u8(this + FIELD_38, 0);
    this
}

// Typed from 007f6fb0
pub fn list_box_unsigned_int_get_last_item(e: &mut Engine, this: Ptr) -> u32 {
    const SLOT: u32 = 0x14;
    let count = e.call(0x0072_6b40, &args![this]).u32();
    e.vcall(this.addr(), SLOT, &args![count.wrapping_sub(1), 0u32])
        .u32()
}

// Typed from 007f7a50
pub fn initialize_offset_x(e: &mut Engine, x: f32, y: f32) {
    const OFFSET_X: u32 = 0x0120_07d0;
    const OFFSET_Y: u32 = 0x0120_07d4;
    const OFFSET_SET: u32 = 0x011a_e5d4;
    e.mem
        .set_u32(OFFSET_X, engine_core::x87::x87_quiet_bits(x.to_bits()));
    e.mem
        .set_u32(OFFSET_Y, engine_core::x87::x87_quiet_bits(y.to_bits()));
    e.mem.set_u8(OFFSET_SET, 1u8);
}

// Typed from 007f8160
pub fn fopipboymanager_set_open_state(e: &mut Engine, value: u32) {
    const OPEN_STATE: u32 = 0x0118_abb1;
    e.mem.set_u8(OPEN_STATE, value.to_le_bytes()[0]);
}

// Typed from 007f9030
pub fn fopipboymanager_set_f_blur_intensity(e: &mut Engine, this: Ptr, value: u32) {
    const F_BLUR_INTENSITY: u32 = 0x44;
    e.mem.set_u32(
        this.byte_add(F_BLUR_INTENSITY).addr(),
        engine_core::x87::x87_quiet_bits(value),
    );
}

// Typed from 007f9050
pub fn fopipboymanager_initialize_b_do_scanlines(e: &mut Engine, this: Ptr, on: u8, scale: u32) {
    const B_DO_SCANLINES: u32 = 0x4c;
    const F_SCANLINE_SCALE: u32 = 0x48;
    e.mem.set_u8(this.byte_add(B_DO_SCANLINES).addr(), on);
    e.mem.set_u32(
        this.byte_add(F_SCANLINE_SCALE).addr(),
        engine_core::x87::x87_quiet_bits(scale),
    );
}

// Typed from 007f99b0
pub fn fopipboymanager_set_f_screen_light_flicker_intensity(e: &mut Engine, this: Ptr, value: u32) {
    const F_SCREEN_LIGHT_FLICKER_INTENSITY: u32 = 0x3c;
    e.mem.set_u32(
        this.byte_add(F_SCREEN_LIGHT_FLICKER_INTENSITY).addr(),
        engine_core::x87::x87_quiet_bits(value),
    );
}

// Typed from 007fa970
pub fn address_of_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_E0: u32 = 0xe0;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_E0))
    )
}

// Typed from 007fa990
pub fn invoke_step(e: &mut Engine, this: Ptr) {
    const OBJECT: u32 = 0x0120_2d98;
    const ARGUMENT: u32 = 5;
    const PLAYER: u32 = 0x011d_ea3c;
    const SLOT: u32 = 0x170;
    const SLOT_2: u32 = 0x468;
    const SLOT_3: u32 = 0x464;
    const SLOT_4: u32 = 0x28;
    const SLOT_5: u32 = 0x24;
    let object = e.mem.u32(OBJECT);
    e.call(0x00c3_dfa0, &args![object, ARGUMENT]);
    let player = e.mem.u32(PLAYER);
    let player_object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x008d_8520,
        engine_core::typed::leaf::word_at_68(e, player)
    );
    let player = e.mem.u32(PLAYER);
    e.vcall(player_object, SLOT, &args![player]);
    e.vcall(player_object, SLOT_2, &args![1u32]);
    let player = e.mem.u32(PLAYER);
    e.vcall(player_object, SLOT_3, &args![player]);
    e.vcall(this.addr(), SLOT_4, &args![]);
    e.vcall(this.addr(), SLOT_5, &args![]);
    e.call(0x005d_b4c0, &args![this, 0u32]);
}

// Typed from 007fae70
pub fn fo_rendered_menu_set_screen_texture(e: &mut Engine, this: Ptr, texture: u32) {
    const B_INITIALIZED: u32 = 0x28;
    const FIELD_4: u32 = 4;
    const NO_SCREEN_MESSAGE: u32 = 0x0107_8470;
    const FIELD_10: u32 = 0x10;
    let base = this.addr();
    if e.mem.u8(this.byte_add(B_INITIALIZED).addr()) == 0 {
        return;
    }
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_4)
    )) == 0
    {
        e.call(0x005b_5e40, &args![NO_SCREEN_MESSAGE]);
        return;
    }
    let kind = e.call(0x0043_8220, &args![]).u32();
    let geometry = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_4)
    );
    let property = e.call(0x00a5_9d30, &args![geometry, kind]).u32();
    if texture != 0 {
        e.call(0x0043_8230, &args![property, texture]);
    } else {
        let default = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_10)
        );
        e.call(0x0043_8230, &args![property, default]);
    }
}

// Typed from 007fb040
pub fn fo_rendered_menu_on_menu_open(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const B_MENU_RENDERING: u32 = 0xb9;
    let base = this.addr();
    if e.call(0x0096_11e0, &args![this]).u32() != 0 {
        let object = e.call(0x0096_11e0, &args![this]).u32();
        let menu = e.call(0x00a0_3c90, &args![object]).u32();
        e.call(0x0086_7a20, &args![menu]);
    }
    let root = e.call(0x0070_6cd0, &args![]).u32();
    e.call(0x00a0_79d0, &args![root]);
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_1C)
    )) != 0
    {
        let light = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_1C)
        );
        e.call(0x0045_0f90, &args![light, 0u32]);
    }
    e.mem.set_u8(this.byte_add(B_MENU_RENDERING).addr(), 1);
}

// Typed from 007fc6f0
pub fn fo_rendered_menu_clear_menu_light(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const SLOT: u32 = 0xc;
    const SLOT_2: u32 = 0xe8;
    const P_LIGHT_SHADOW_SCENE_NODE: u32 = 0x20;
    let base = this.addr();
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_1C)
    )) == 0
    {
        return;
    }
    let root = e.call(0x0055_85e0, &args![this]).u32();
    if e.vcall(root, SLOT, &args![]).u32() != 0 {
        let root = e.call(0x0055_85e0, &args![this]).u32();
        let parent = e.vcall(root, SLOT, &args![]).u32();
        let light = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_1C)
        );
        e.vcall(parent, SLOT_2, &args![light]);
    }
    let light = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_1C)
    );
    let node = e.mem.u32(this.byte_add(P_LIGHT_SHADOW_SCENE_NODE).addr());
    e.call(0x00b5_eed0, &args![node, light]);
    e.call(0x0066_b0d0, &args![base + FIELD_1C, 0u32]);
}

// Typed from 007fe4e0
pub fn forendered_menu_race_sex_on_idle(e: &mut Engine, this: Ptr) -> u8 {
    const GLOBAL: u32 = 0x011d_ea3c;
    const ARGUMENT: u32 = 0x17;
    const SLOT: u32 = 0x1e0;
    let me = this.addr();
    if !e.call(0x0097_4d90, &args![me]).bool() {
        e.call(0x0070_37e0, &args![]);
        return 0;
    }
    let manager = e.mem.u32(GLOBAL);
    let object = e.call(0x0095_0a60, &args![manager, 0u32]).u32();
    e.call(0x008e_eaa0, &args![object, ARGUMENT]);
    e.vcall(manager, SLOT, &args![]);
    let object = e.call(0x0095_0a60, &args![manager, 0u32]).u32();
    e.call(0x0088_85e0, &args![manager, object, 0.0f32]);
    e.call(0x007f_af10, &args![me]).u8()
}

// Typed from 007ffb80
pub fn forenderedterminal_query_setting_value_address(e: &mut Engine) -> u32 {
    const SETTING: u32 = 0x011f_9148;
    let value = e.call(0x0043_d4d0, &args![SETTING]).u32();
    e.mem.u32(value)
}

// Typed from 007ffe00
pub fn fo_rendered_terminal_release_static_geometry(e: &mut Engine) {
    const HOLDER: u32 = 0x011d_b63c;
    const TERMINAL_MODEL_PATH: u32 = 0x011a_0bb0;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, HOLDER)
    )) != 0
    {
        let path = e.mem.u32(TERMINAL_MODEL_PATH);
        let loader = e.mem.u32(MODEL_LOADER);
        e.call(0x0044_5300, &args![loader, path, 1u32, 1u32]);
    }
    e.call(0x0066_b0d0, &args![HOLDER, 0u32]);
}

// Typed from 00801420
pub fn fovatseffectmanager_invoke_draw(e: &mut Engine, this: Ptr, flag: u8, word: u32) {
    if e.mem.u32(this.addr()) == 0 {
        e.call(0x0080_1450, &args![this, u32::from(flag), word]);
    } else {
        e.call(0x0080_1880, &args![this]);
    }
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070_5fe0, fo_rendered_menu_construct(Ptr) -> Ptr),
        entry!(0x0070_a8a0, timer_construct(Ptr) -> Ptr),
        entry!(0x0070_ad00, interfacemanager_destruct(Ptr, u32) -> Ptr),
        entry!(0x0070_b6c0, tile_image_destruct(Ptr)),
        entry!(0x0070_ed30, inventory_menu_is_keyring_open() -> bool),
        entry!(
            0x0071_3d60,
            interfacemanager_initialize_globals_tile_update_depth()
        ),
        entry!(
            0x0071_48c0,
            interfacemanager_invoke_object_is_kind(Ptr, u32, u32)
        ),
        entry!(0x0071_49b0, interfacemanager_query_wait_for_single_object(Ptr, u32) -> u32),
        entry!(
            0x0071_49f0,
            interfacemanager_initialize_globals_worker_was_blocked()
        ),
        entry!(0x0071_4a00, interfacemanager_read_global_worker_object() -> bool),
        entry!(0x0071_5770, interfacemanager_xui_is_up() -> bool),
        entry!(0x0071_60b0, interface_manager_force_texture_release(Ptr)),
        entry!(0x0071_6980, interfacemanager_construct(Ptr) -> Ptr),
        entry!(0x0071_7010, interfacemanager_update_string_length(Ptr, u8)),
        entry!(0x0071_7050, interfacemanager_update_fade_clock_read(Ptr)),
        entry!(0x0071_8960, interfacemanager_clear_offset(Ptr, u8)),
        entry!(0x0071_8e90, interfacemanager_get_shift(u32, u32, u32, u32) -> u32),
        entry!(0x0071_9160, interfacemanager_construct_2(Ptr, u32, u32) -> Ptr),
        entry!(0x0071_9320, soft_system_color_get_color(Ptr) -> u32),
        entry!(0x0071_9340, soft_system_color_set_color(Ptr, u32)),
        entry!(
            0x0071_9440,
            interfacemanager_initialize_shift(u32, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x0071_9ae0, interfacemanager_test_object(Ptr) -> bool),
        entry!(0x0071_9bb0, interfacemanager_destruct_2(Ptr, u32) -> Ptr),
        entry!(0x0072_3030, list_box_belongs_to(Ptr, u32) -> bool),
        entry!(0x0072_ce60, bs_simple_array_tes_recipe_category_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0073_af60, bookmenu_address_of_p_text_tile(Ptr) -> bool),
        entry!(0x0073_b480, book_menu_close(Ptr)),
        entry!(0x0075_33b0, char_gen_menu_destruct(Ptr)),
        entry!(0x0075_83b0, computersmenu_clear_step(Ptr, u8)),
        entry!(0x0075_98a0, animating_text_destruct(Ptr, u32) -> Ptr),
        entry!(0x0075_a0d0, list_box_unsigned_int_initialize(Ptr, u32, u32)),
        entry!(0x0075_b270, container_menu_destruct(Ptr)),
        entry!(0x0075_b6e0, containermenu_set_flag_holder(u8)),
        entry!(0x0075_d4a0, container_menu_do_wheel_move(Ptr, i32, u32)),
        entry!(0x0075_f6f0, creditsmenu_set_step(Ptr, u32, u8)),
        entry!(0x0076_14c0, creditsmenu_query_array_construct_elements(Ptr, u32) -> u32),
        entry!(
            0x0076_16d0,
            creditsmenu_update_array_construct_elements(Ptr, u32, u32)
        ),
        entry!(0x0076_2150, dialogmenu_initialize_globals_flag()),
        entry!(0x0076_24c0, dialogmenu_initialize_globals_flag_2()),
        entry!(0x0076_27c0, dialogmenu_get_step(Ptr) -> bool),
        entry!(0x0076_27e0, dialogmenu_query_form_type(Ptr) -> u32),
        entry!(0x0076_2820, dialogmenu_query_form_type_2(Ptr) -> u32),
        entry!(0x0076_2860, dialog_menu_set_goodbye_state(Ptr, u32)),
        entry!(0x0076_3fd0, dialogmenu_get_step_2(Ptr) -> bool),
        entry!(0x0076_87d0, hacking_menu_grid_grid(Ptr)),
        entry!(0x0076_a3b0, hackingmenu_get(Ptr, u32) -> bool),
        entry!(0x0076_af60, hackingmenu_get_2(u8, u8) -> u8),
        entry!(0x0076_b2e0, hackingmenu_query_random_below() -> i32),
        entry!(0x0077_2820, hudmainmenu_get_offset(Ptr) -> Ptr),
        entry!(0x0077_32b0, hudmainmenu_read_global() -> Ptr),
        entry!(0x0077_37a0, hudmainmenu_get_offset_2(Ptr, u32) -> bool),
        entry!(0x0077_5210, hudmainmenu_get_offset_3(Ptr) -> Ptr),
        entry!(0x0077_a590, hudmainmenu_test_mask(Ptr) -> bool),
        entry!(0x0077_eac0, hudmainmenu_test_global(Ptr) -> bool),
        entry!(0x0077_fb80, inventory_menu_destruct(Ptr)),
        entry!(0x0078_2810, inventorymenu_test_form_type(u32) -> bool),
        entry!(
            0x0078_32e0,
            inventorymenu_update_list_restore_state(Ptr, u32, u32)
        ),
        entry!(0x0078_81d0, levelupmenu_update_array_is_full(Ptr) -> u32),
        entry!(0x0078_8360, levelupmenu_destruct(Ptr, u32) -> Ptr),
        entry!(0x0078_a1f0, loadingmenu_test_sequence_state(u32) -> bool),
        entry!(0x0078_ada0, loadingmenu_get_mask(u32) -> bool),
        entry!(0x0078_bc60, loadingmenu_get_offset(u32) -> u32),
        entry!(0x0078_cdf0, loadingmenu_get_texture(u32) -> u32),
        entry!(0x0078_d200, loadingmenu_test_current_thread_id(Ptr) -> bool),
        entry!(0x0078_d570, loadingmenu_update_semaphore_release(Ptr)),
        entry!(0x007a_8b10, menu_destruct(Ptr)),
        entry!(0x007a_ae70, messagemenu_read_global()),
        entry!(0x007a_afb0, messagemenu_query_string_index_assert(u32, u32) -> u32),
        entry!(0x007a_b640, bs_simple_array_perk_activation_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x007a_b810, read_global_entered_name() -> u32),
        entry!(0x007a_b9a0, stats_menu_update_set_string(Ptr, u32)),
        entry!(0x007a_d9c0, racesexmenu_test_head_part_list(u32) -> bool),
        entry!(0x007a_dc30, race_sex_menu_get_flag(Ptr, u32) -> bool),
        entry!(0x007a_dc60, race_sex_menu_set_flag(Ptr, u32, bool)),
        entry!(0x007b_1e50, racesexmenu_get_offset(u32) -> u32),
        entry!(0x007b_2570, racesexmenu_get_offset_2(u32) -> u8),
        entry!(0x007b_3810, racesexmenu_invoke_set_string_trait(Ptr, u32)),
        entry!(0x007b_3970, menu_option_set_enabled(Ptr, u8)),
        entry!(0x007b_39e0, menu_option_list_menu_option_list(Ptr, u32, u32) -> Ptr),
        entry!(0x007b_3af0, racesexmenu_destruct(Ptr)),
        entry!(0x007b_3fa0, racesexmenu_destruct_2(u32, u32) -> u32),
        entry!(0x007b_3fd0, menu_option_list_focus(Ptr, bool) -> u8),
        entry!(0x007b_fb30, sleep_wait_menu_sleep_wait_menu(Ptr) -> Ptr),
        entry!(0x007b_fc00, sleep_wait_menu_destruct(Ptr)),
        entry!(0x007c_06f0, slot_machine_menu_construct(Ptr) -> Ptr),
        entry!(0x007c_b710, startmenu_construct() -> Ptr),
        entry!(0x007c_b7a0, startmenu_initialize_globals()),
        entry!(0x007c_c5d0, startmenu_option(Ptr, u32) -> bool),
        entry!(0x007c_c680, startmenu_clear_offset(Ptr, u8)),
        entry!(0x007c_e660, start_menu_option_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007c_e970, startmenu_destruct(u32, u32) -> u32),
        entry!(0x007c_f670, start_menu_do_down_click(Ptr, i32, Ptr)),
        entry!(0x007d_0660, startmenu_address_of_offset(Ptr) -> Ptr),
        entry!(0x007d_1400, startmenu_invoke_set_hardcore(Ptr, u32)),
        entry!(0x007d_14c0, startmenu_set_flags_object(u32, u32)),
        entry!(0x007d_30b0, startmenu_set_object(u8)),
        entry!(0x007d_5280, startmenu_address_of_offset_2(Ptr) -> u32),
        entry!(0x007d_5eb0, startmenu_idle_timer(Ptr) -> u32),
        entry!(0x007d_6120, startmenu_get_offset(Ptr) -> u32),
        entry!(0x007d_6140, startmenu_get_offset_2(Ptr) -> u32),
        entry!(0x007d_61b0, startmenu_initialize_limit(Ptr) -> Ptr),
        entry!(0x007d_6510, start_menu_option_list_box_get_highlight_target(Ptr, u32) -> u32),
        entry!(0x007d_6bd0, startmenu_test_form_fn_570_f40(Ptr, bool) -> bool),
        entry!(0x007d_7630, startmenu_is_visible(Ptr) -> bool),
        entry!(0x007d_86c0, startmenu_query_file_entry_list_get_at(Ptr, u32, u8) -> u32),
        entry!(0x007e_4260, surgery_menu_do_key(Ptr, u32) -> bool),
        entry!(0x007e_4fc0, surgerymenu_get_stride(Ptr, u32) -> u32),
        entry!(0x007e_6760, test(Ptr) -> bool),
        entry!(0x007e_6910, menu_destruct_2(Ptr)),
        entry!(0x007e_6e10, trait_menu_close()),
        entry!(0x007e_73c0, trait_menu_do_idle(Ptr)),
        entry!(0x007e_75d0, trait_menu_do_gamepad_up_event(Ptr, u32, u32) -> bool),
        entry!(0x007e_76e0, traitmenu_invoke_tile_is_true(u32, u32)),
        entry!(0x007e_7b30, trait_select_menu_destruct(Ptr)),
        entry!(0x007e_7de0, trait_select_menu_close()),
        entry!(0x007e_9130, vats_menu_destruct(Ptr)),
        entry!(0x007f_3bf0, vats_menu_get_actor_value_from_body_part(Ptr, u32) -> u32),
        entry!(0x007f_6820, vatsmenu_chance_to_hit(u32) -> u32),
        entry!(0x007f_6fb0, list_box_unsigned_int_get_last_item(Ptr) -> u32),
        entry!(0x007f_7a50, initialize_offset_x(f32, f32)),
        entry!(0x007f_8160, fopipboymanager_set_open_state(u32)),
        entry!(0x007f_9030, fopipboymanager_set_f_blur_intensity(Ptr, u32)),
        entry!(
            0x007f_9050,
            fopipboymanager_initialize_b_do_scanlines(Ptr, u8, u32)
        ),
        entry!(
            0x007f_99b0,
            fopipboymanager_set_f_screen_light_flicker_intensity(Ptr, u32)
        ),
        entry!(0x007f_a970, address_of_offset(Ptr) -> u32),
        entry!(0x007f_a990, invoke_step(Ptr)),
        entry!(0x007f_ae70, fo_rendered_menu_set_screen_texture(Ptr, u32)),
        entry!(0x007f_b040, fo_rendered_menu_on_menu_open(Ptr)),
        entry!(0x007f_c6f0, fo_rendered_menu_clear_menu_light(Ptr)),
        entry!(0x007f_e4e0, forendered_menu_race_sex_on_idle(Ptr) -> u8),
        entry!(0x007f_fb80, forenderedterminal_query_setting_value_address() -> u32),
        entry!(0x007f_fe00, fo_rendered_terminal_release_static_geometry()),
        entry!(0x0080_1420, fovatseffectmanager_invoke_draw(Ptr, u8, u32)),
    ]
}
