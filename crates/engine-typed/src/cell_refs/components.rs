//! Object fields and shared component operations.

use engine_core::{args, entry, AbiFn, Engine, Ptr};
fn component_is_actor(e: &mut Engine, actor: u32) -> bool {
    const SLOT: u32 = 0x100;
    (actor != 0) && e.vcall(actor, SLOT, &args![]).bool()
}

fn component_extra_list(e: &mut Engine, refr: u32) -> u32 {
    e.call(0x005d_43c0, &args![refr]).u32()
}

fn component_construct_base(e: &mut Engine, this: Ptr, extra_type: u32, vtable: u32) {
    e.call(0x0040_ec80, &args![this, extra_type]);
    e.mem.set_u32(this.addr(), vtable);
}

fn component_construct_null_payload(e: &mut Engine, this: Ptr, extra_type: u32, vtable: u32) {
    const FIELD_C: u32 = 0xc;
    component_construct_base(e, this, extra_type, vtable);
    e.mem.set_u32(this.addr() + FIELD_C, 0);
}

fn component_delete_when_asked(e: &mut Engine, this: Ptr, flags: u32) {
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
}

fn component_construct_ni_pointer_holder(e: &mut Engine, this: Ptr, extra_type: u32, vtable: u32) {
    const FIELD_C: u32 = 0xc;
    component_construct_base(e, this, extra_type, vtable);
    e.call(
        0x0063_3c90,
        &args![Ptr::<()>::new(this.addr() + FIELD_C), 0u32],
    );
    e.call(
        0x0066_b0d0,
        &args![Ptr::<()>::new(this.addr() + FIELD_C), 0u32],
    );
}

fn component_node_item(e: &mut Engine, node: u32) -> u32 {
    let slot = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, node)
    );
    e.mem.u32(slot)
}

fn component_copy_name(e: &mut Engine, name: u32) -> u32 {
    let size = e.call(0x0044_a670, &args![name]).u32().wrapping_add(1);
    let copy = e.call(0x0040_1000, &args![size]).u32();
    e.call(0x0040_6d30, &args![copy, size, name]);
    copy
}

fn component_ni_pointer_get(e: &mut Engine, pointer: Ptr) -> Ptr {
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, pointer)
    ))
}

fn component_queued_file_entry(e: &mut Engine, this: Ptr) -> u32 {
    e.call(0x0055_b980, &args![this]).u32()
}

fn component_leave_texture_map(e: &mut Engine, this: Ptr) {
    const FILE_MAP_OWNER: u32 = 0x011c_3b3c;
    if (component_queued_file_entry(e, this) != 0) && e.call(0x0043_c630, &args![this]).bool() {
        e.call(0x0043_c100, &args![this, 0u8]);
        let file_entry = component_queued_file_entry(e, this);
        let owner = e.mem.u32(FILE_MAP_OWNER);
        e.call(0x0044_8f50, &args![owner, file_entry]);
    }
}

fn component_write_flag_bit(e: &mut Engine, value: u8, flags: Ptr, mask: u8) {
    let byte = e.mem.u8(flags.addr());
    let byte = if value != 0 {
        byte | mask
    } else {
        byte & (!mask)
    };
    e.mem.set_u8(flags.addr(), byte);
}

fn component_small_object_construct(e: &mut Engine, this: Ptr, vtable: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u32(this.addr(), vtable);
    e.mem.set_u32(this.addr() + FIELD_4, 0);
    e.mem.set_u32(this.addr() + FIELD_8, 0);
    e.mem.set_u8(this.addr() + FIELD_C, 0);
    this
}

fn component_queue_destruct(e: &mut Engine, this: Ptr, vtable: u32) {
    const FIELD_10: u32 = 0x10;
    e.mem.set_u32(this.addr(), vtable);
    e.call(0x0044_e170, &args![this, 1u32]);
    let slots = e.mem.u32(this.addr() + FIELD_10);
    e.call(0x0040_1030, &args![slots]);
    e.call(0x0044_b4b0, &args![this]);
}

fn component_set_flag(e: &mut Engine, this: Ptr, bit: u8, on: bool) {
    const C_FLAGS: u32 = 0xc;
    let flags = e.mem.u8(this.byte_add(C_FLAGS).addr());
    let flags = if on { flags | bit } else { flags & (!bit) };
    e.mem.set_u8(this.byte_add(C_FLAGS).addr(), flags);
}

fn component_setting_uint(e: &mut Engine, setting: u32) -> u32 {
    let value = e.call(0x0043_d4d0, &args![setting]).u32();
    e.mem.u32(value)
}

fn component_memset(e: &mut Engine, destination: u32, value: u32, size: u32) {
    e.call(0x0040_3d30, &args![destination, value, size]);
}

fn component_buffered(this: Ptr, slot: u32) -> Ptr {
    const BUFFERED_OFFSET: u32 = 0x16c;
    const STRIDE: u32 = 0x10;
    Ptr::<()>::new(
        this.addr()
            .wrapping_add(BUFFERED_OFFSET.wrapping_add(slot.wrapping_mul(STRIDE))),
    )
}

fn component_setting_text_set(e: &mut Engine, setting: u32) -> bool {
    let text = e.call(0x0040_8d60, &args![setting]).u32();
    e.mem.u8(text) != 0
}

fn component_ni_pointer_assign(e: &mut Engine, handle: Ptr, value: Ptr) {
    e.call(0x0066_b0d0, &args![handle, value]);
}

fn component_object(this: Ptr, slot: u32) -> Ptr {
    const OBJECTS_OFFSET: u32 = 0x2c;
    const STRIDE: u32 = 0x10;
    Ptr::<()>::new(
        this.addr()
            .wrapping_add(OBJECTS_OFFSET.wrapping_add(slot.wrapping_mul(STRIDE))),
    )
}

fn component_ni_pointer_get_2(e: &mut Engine, handle: Ptr) -> Ptr {
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, handle)
    ))
}

fn component_map_base_construct(e: &mut Engine, this: Ptr, hash_size: u32, vtable: u32) -> Ptr {
    const STEP: u32 = 4;
    const STEP_2: u32 = 0xc;
    const STEP_3: u32 = 2;
    const STEP_4: u32 = 8;
    e.mem.set_u32(this.addr(), vtable);
    e.mem.set_u32(this.addr().wrapping_add(STEP), hash_size);
    e.mem.set_u32(this.addr().wrapping_add(STEP_2), 0);
    let bytes = hash_size.wrapping_shl(STEP_3);
    let table = e.call(0x00aa_1070, &args![bytes]).u32();
    e.mem.set_u32(this.addr().wrapping_add(STEP_4), table);
    let bytes = e
        .mem
        .u32(this.addr().wrapping_add(STEP))
        .wrapping_shl(STEP_3);
    e.call(0x0040_3d30, &args![table, 0u32, bytes]);
    this
}

fn component_setting_value(e: &mut Engine, setting: u32) -> i32 {
    e.call(0x0045_03f0, &args![setting]).i32()
}

fn component_make_scene_graph(e: &mut Engine, holder: u32, name: u32, first: u32, second: u32) {
    const ARGUMENT: u32 = 0xc0;
    let memory = e.call(0x00aa_13e0, &args![ARGUMENT]).u32();
    let graph = if memory != 0 {
        e.call(0x0087_8610, &args![memory, name, first, second])
            .u32()
    } else {
        0u32
    };
    e.call(0x0066_b0d0, &args![holder, graph]);
}

fn component_form_flag(e: &mut Engine, form: u32, mask: u32) -> bool {
    e.call(0x0045_2460, &args![form, mask]).bool()
}

fn component_reference_node(e: &mut Engine, reference: u32) -> u32 {
    const SLOT: u32 = 0x1d0;
    e.vcall(reference, SLOT, &args![]).u32()
}

fn component_setting_flag(e: &mut Engine, setting: u32) -> bool {
    let value = e.call(0x0040_8d60, &args![setting]).u32();
    e.mem.u8(value) != 0
}

fn component_assign_slot(e: &mut Engine, slot: u32, value: u32) {
    e.call(0x0066_b0d0, &args![slot, value]);
}

fn component_setting_int(e: &mut Engine, setting: u32) -> u32 {
    let value = e.call(0x0043_d4d0, &args![setting]).u32();
    e.mem.u32(value)
}

fn component_setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = e.call(0x0040_3e20, &args![setting]).u32();
    e.mem.f32(value)
}

fn component_construct_pointer_map_base(e: &mut Engine, this: u32, size: u32, vtable: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SHIFT: u32 = 2;
    const FIELD_8: u32 = 8;
    e.mem.set_u32(this, vtable);
    e.mem.set_u32(this + FIELD_4, size);
    e.mem.set_u32(this + FIELD_C, 0);
    let bytes = e.mem.u32(this + FIELD_4) << SHIFT;
    let buckets = e.call(0x00aa_1070, &args![bytes]).u32();
    e.mem.set_u32(this + FIELD_8, buckets);
    let bytes = e.mem.u32(this + FIELD_4) << SHIFT;
    let buckets = e.mem.u32(this + FIELD_8);
    e.call(0x0040_3d30, &args![buckets, 0u32, bytes]);
    this
}

fn component_delete_if_requested(e: &mut Engine, this: u32, flags: u32, size: u32) {
    if (flags & 1) != 0 {
        e.call(0x00aa_1460, &args![this, size]);
    }
}

fn component_is_interior(e: &mut Engine, cell: Ptr) -> bool {
    e.call(0x0042_5fd0, &args![cell]).bool()
}

fn component_world_space(e: &mut Engine, cell: Ptr) -> Ptr {
    e.call(0x0054_ddd0, &args![cell]).ptr::<()>()
}

fn component_slot_get(e: &mut Engine, slot: Ptr) -> Ptr {
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, slot)
    ))
}

fn component_slot_assign(e: &mut Engine, slot: Ptr, value: Ptr) {
    e.call(0x0066_b0d0, &args![slot, value]);
}

fn component_dynamic_cast(e: &mut Engine, object: Ptr, target: u32) -> Ptr {
    const RTTI_TES_FORM: u32 = 0x0118_3028;
    e.call(
        0x00ec_43fb,
        &args![object, 0u32, RTTI_TES_FORM, target, 0u32],
    )
    .ptr::<()>()
}

fn component_cast_from(e: &mut Engine, object: Ptr, source: u32, target: u32) -> Ptr {
    e.call(0x00ec_43fb, &args![object, 0u32, source, target, 0u32])
        .ptr::<()>()
}

fn component_extra_list_2(e: &mut Engine, cell: Ptr) -> Ptr {
    e.call(0x0046_10d0, &args![cell]).ptr::<()>()
}

fn component_dynamic_cast_2(e: &mut Engine, object: Ptr, from: u32, to: u32) -> Ptr {
    e.call(0x00ec_43fb, &args![object, 0u32, from, to, 0u32])
        .ptr::<()>()
}

fn component_child_node(e: &mut Engine, cell: Ptr, index: u32) -> u32 {
    e.call(0x0045_6fc0, &args![cell, index]).u32()
}

fn component_lock_enter(e: &mut Engine, cell: Ptr) {
    e.call(0x0054_1ac0, &args![cell]);
}

fn component_lock_leave(e: &mut Engine, cell: Ptr) {
    e.call(0x0054_1ae0, &args![cell]);
}

fn component_first_node(e: &mut Engine, cell: Ptr) -> u32 {
    e.call(0x0096_04f0, &args![cell]).u32()
}

fn component_node_item_2(e: &mut Engine, node: u32) -> Ptr {
    let address = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, node)
    );
    Ptr::<()>::new(e.mem.u32(address))
}

fn component_free_if_requested(e: &mut Engine, this: Ptr, flags: u32) {
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
}

fn component_construct_map_base(e: &mut Engine, this: Ptr, vtable: u32, hash_size: u32) {
    const M_UI_HASH_SIZE: u32 = 4;
    const M_UI_COUNT: u32 = 0xc;
    const STRIDE: u32 = 4;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), vtable);
    e.mem
        .set_u32(this.byte_add(M_UI_HASH_SIZE).addr(), hash_size);
    e.mem.set_u32(this.byte_add(M_UI_COUNT).addr(), 0);
    let bytes = hash_size.wrapping_mul(STRIDE);
    let table = e.call(0x00aa_1070, &args![bytes]).u32();
    e.mem.set_u32(this.byte_add(M_PPK_HASH_TABLE).addr(), table);
    let size = e
        .mem
        .u32(this.byte_add(M_UI_HASH_SIZE).addr())
        .wrapping_mul(STRIDE);
    e.call(0x0040_3d30, &args![table, 0u32, size]);
}

fn component_loaded_3d(e: &mut Engine, refr: u32) -> u32 {
    e.call(0x0043_fcd0, &args![refr]).u32()
}

fn component_controller_of(e: &mut Engine, obj3d: u32) -> u32 {
    e.call(0x0043_b230, &args![obj3d]).u32()
}

fn component_manager_of(e: &mut Engine, controller: u32) -> u32 {
    const MANAGER_TYPE: u32 = 0x011f_36ac;
    e.call(0x0065_3270, &args![MANAGER_TYPE, controller]).u32()
}

fn component_manager_of_reference(e: &mut Engine, this: u32) -> u32 {
    let obj3d = component_loaded_3d(e, this);
    let mut manager = 0u32;
    if (obj3d != 0) && (component_controller_of(e, obj3d) != 0) {
        let controller = component_controller_of(e, obj3d);
        manager = component_manager_of(e, controller);
    }
    manager
}

fn component_bump_counter(e: &mut Engine, counter: u32) {
    let count = e.mem.u32(counter);
    e.mem.set_u32(counter, count.wrapping_add(1));
}

fn component_release_if_requested(e: &mut Engine, this: Ptr, flags: u32, size: u32) {
    if (flags & 1) != 0 {
        e.call(0x00aa_1460, &args![this, size]);
    }
}

fn component_is_actor_2(e: &mut Engine, refr: u32) -> bool {
    const SLOT: u32 = 0x100;
    e.vcall(refr, SLOT, &args![]).bool()
}

fn component_base_form(e: &mut Engine, refr: u32) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, refr)
    )
}

fn component_node_of(e: &mut Engine, refr: u32) -> u32 {
    const SLOT: u32 = 0x1d0;
    e.vcall(refr, SLOT, &args![]).u32()
}

fn component_form_type(e: &mut Engine, form: u32) -> u32 {
    e.call(0x0040_1170, &args![form]).u32()
}

fn component_base_form_type(e: &mut Engine, refr: u32) -> u32 {
    let base = component_base_form(e, refr);
    component_form_type(e, base)
}

fn component_parent_cell(e: &mut Engine, refr: u32) -> u32 {
    e.call(0x008d_6f30, &args![refr]).u32()
}

fn component_extra_list_of(e: &mut Engine, refr: u32) -> u32 {
    e.call(0x005d_43c0, &args![refr]).u32()
}

fn component_base_form_of(e: &mut Engine, refr: u32) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, refr)
    )
}

fn component_base_form_type_2(e: &mut Engine, refr: u32) -> u32 {
    let base = component_base_form_of(e, refr);
    e.call(0x0040_1170, &args![base]).u32()
}

fn component_free_if_flagged(e: &mut Engine, object: Ptr, flags: u32) {
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![object]);
    }
}

fn component_swap_dword(e: &mut Engine, at: u32) {
    e.call(0x0040_1080, &args![at, 0u32]);
}

fn component_swap_word(e: &mut Engine, at: u32) {
    e.call(0x0040_7a90, &args![at, 0u32]);
}

fn component_offset_data_of_file(e: &mut Engine, this: Ptr, file: Ptr) -> Ptr {
    e.call(0x0058_8a90, &args![this, file]).ptr::<()>()
}

fn component_form_get_file(e: &mut Engine, form: u32, index: u32) -> Ptr {
    e.call(0x0048_4e60, &args![form, index]).ptr::<()>()
}

fn component_cell_coordinate(e: &mut Engine, value: f32) -> i32 {
    const SHIFT: i32 = 0xc;
    e.call(0x0040_6d90, &args![value]).i32() >> SHIFT
}

fn component_delete_if_asked(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if (flags & 1) != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

fn component_map_base_construct_2(e: &mut Engine, this: Ptr, buckets: u32, vtable: u32) -> Ptr {
    const M_UI_HASH_SIZE: u32 = 4;
    const M_UI_COUNT: u32 = 0xc;
    const SHIFT: u32 = 2;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), vtable);
    e.mem.set_u32(this.byte_add(M_UI_HASH_SIZE).addr(), buckets);
    e.mem.set_u32(this.byte_add(M_UI_COUNT).addr(), 0);
    let table = e.call(0x00aa_1070, &args![buckets << SHIFT]).u32();
    e.mem.set_u32(this.byte_add(M_PPK_HASH_TABLE).addr(), table);
    let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
    e.call(0x0040_3d30, &args![table, 0u32, buckets << SHIFT]);
    this
}

fn component_map_base_destroy(e: &mut Engine, this: Ptr, vtable: u32) {
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), vtable);
    e.call(0x0043_8af0, &args![this]);
    let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
    e.call(0x00aa_10f0, &args![table]);
}

// Typed from 00426720
pub fn tes_form_invoke_mask(e: &mut Engine, this: Ptr, flags: u32, _unused: u32, target: Ptr) {
    const MASK: u32 = 0x0002_0000;
    let actor = component_is_actor(e, target.addr());
    if (!actor) && ((flags & MASK) != 0) {
        let entry = e.call(0x0041_8460, &args![this]).u32();
        e.call(0x0048_3710, &args![entry]);
    }
}

// Typed from 004267d0
pub fn tesobjectrefr_invoke_extra_remove_type(e: &mut Engine, this: Ptr, flags: u32, target: Ptr) {
    const MASK: u32 = 0x0002_0000;
    const MASK_2: u32 = 0x1000_0000;
    const GLOBAL_SAVE_LOAD: u32 = 0x011d_e45c;
    const ARGUMENT: u32 = 0x3a;
    let actor = component_is_actor(e, target.addr());
    if ((flags & MASK) != 0) && (!actor) {
        let teleport = e.call(0x0041_8460, &args![this]).u32();
        if teleport != 0 {
            e.call(0x0041_ae90, &args![this]);
        }
    }
    if (flags & MASK_2) != 0 {
        e.call(0x0042_2920, &args![this]);
    }
    let save_load = e.mem.u32(GLOBAL_SAVE_LOAD);
    if e.call(0x0055_f5b0, &args![save_load]).bool() {
        if actor {
            e.call(0x0041_cc60, &args![this]);
            e.call(0x0041_d930, &args![this]);
            e.call(0x0041_b060, &args![this]);
            e.call(0x0042_2720, &args![this]);
            e.call(0x0042_2670, &args![this]);
            e.call(0x0041_0140, &args![this, ARGUMENT]);
            e.call(0x0041_9dc0, &args![this, 0u32]);
            e.call(0x0041_aff0, &args![this]);
            e.call(0x0042_e040, &args![this]);
            e.call(0x0042_16b0, &args![this]);
        } else {
            let dropper = e.call(0x0041_de00, &args![this]).u32();
            if dropper != 0 {
                let dropper_extra = component_extra_list(e, dropper);
                e.call(0x0041_e0d0, &args![dropper_extra, target]);
                e.call(0x0041_de40, &args![this, 0u32]);
            }
        }
    }
}

// Typed from 004269c0
pub fn tesobjectrefr_invoke_extra_get_persistent_cell(
    e: &mut Engine,
    this: Ptr,
    _unused: u32,
    target: Ptr,
) {
    if !component_is_actor(e, target.addr()) {
        return;
    }
    let cell = e.call(0x0041_d460, &args![this]).u32();
    if (cell != 0) && (e.call(0x008d_6f30, &args![target]).u32() != 0) {
        e.call(0x0041_d390, &args![this, 0u32]);
        e.call(0x0054_ca90, &args![cell, target]);
    }
}

// Typed from 00435440
pub fn extradataobjects_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const TYPE_EMITTANCE_SOURCE: u32 = 0x67;
    const EXTRA_EMITTANCE_SOURCE_VTABLE: u32 = 0x0101_5e34;
    component_construct_null_payload(
        e,
        this,
        TYPE_EMITTANCE_SOURCE,
        EXTRA_EMITTANCE_SOURCE_VTABLE,
    );
    this
}

// Typed from 00435470
pub fn extradataobjects_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0043_54a0, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 00435510
pub fn extradataobjects_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const TYPE_MULTI_BOUND_REF: u32 = 0x63;
    const EXTRA_MULTI_BOUND_REF_VTABLE: u32 = 0x0101_5e40;
    component_construct_null_payload(e, this, TYPE_MULTI_BOUND_REF, EXTRA_MULTI_BOUND_REF_VTABLE);
    this
}

// Typed from 00435590
pub fn extradataobjects_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const TYPE_MULTI_BOUND_DATA: u32 = 0x62;
    const EXTRA_MULTI_BOUND_DATA_VTABLE: u32 = 0x0101_5e4c;
    component_construct_null_payload(
        e,
        this,
        TYPE_MULTI_BOUND_DATA,
        EXTRA_MULTI_BOUND_DATA_VTABLE,
    );
    this
}

// Typed from 004355c0
pub fn extra_multi_bound_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.call(0x0043_55f0, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 00435690
pub fn extradataobjects_construct_4(e: &mut Engine, this: Ptr) -> Ptr {
    const TYPE_MULTI_BOUND: u32 = 0x61;
    const EXTRA_MULTI_BOUND_VTABLE: u32 = 0x0101_5e58;
    component_construct_ni_pointer_holder(e, this, TYPE_MULTI_BOUND, EXTRA_MULTI_BOUND_VTABLE);
    this
}

// Typed from 00435710
pub fn extra_multi_bound_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0043_5740, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 00435740
pub fn ni_pointer_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    e.call(0x0045_cec0, &args![Ptr::<()>::new(this.addr() + FIELD_C)]);
    e.call(0x0040_ecb0, &args![this]);
}

// Typed from 004357a0
pub fn extradataobjects_construct_5(e: &mut Engine, this: Ptr) -> Ptr {
    const TYPE_OCCLUSION_PLANE: u32 = 0x71;
    const EXTRA_OCCLUSION_PLANE_VTABLE: u32 = 0x0101_5e64;
    component_construct_ni_pointer_holder(
        e,
        this,
        TYPE_OCCLUSION_PLANE,
        EXTRA_OCCLUSION_PLANE_VTABLE,
    );
    this
}

// Typed from 00435820
pub fn extradataobjects_construct_6(e: &mut Engine, this: Ptr) -> Ptr {
    const TYPE_PORTAL: u32 = 0x78;
    const EXTRA_PORTAL_VTABLE: u32 = 0x0101_5e70;
    component_construct_ni_pointer_holder(e, this, TYPE_PORTAL, EXTRA_PORTAL_VTABLE);
    this
}

// Typed from 004358a0
pub fn extradataobjects_construct_7(e: &mut Engine, this: Ptr) -> Ptr {
    const TYPE_ROOM: u32 = 0x79;
    const EXTRA_ROOM_VTABLE: u32 = 0x0101_5e7c;
    component_construct_ni_pointer_holder(e, this, TYPE_ROOM, EXTRA_ROOM_VTABLE);
    this
}

// Typed from 00435920
pub fn extradataobjects_construct_8(e: &mut Engine, this: Ptr) -> Ptr {
    const TYPE_ITEM_DROPPER: u32 = 0x39;
    const EXTRA_ITEM_DROPPER_VTABLE: u32 = 0x0101_5e88;
    component_construct_null_payload(e, this, TYPE_ITEM_DROPPER, EXTRA_ITEM_DROPPER_VTABLE);
    this
}

// Typed from 00435950
pub fn extradataobjects_construct_9(e: &mut Engine, this: Ptr) -> Ptr {
    const TYPE_DROPPED_ITEM_LIST: u32 = 0x3a;
    const EXTRA_DROPPED_ITEM_LIST_VTABLE: u32 = 0x0101_5e94;
    const FIELD_C: u32 = 0xc;
    component_construct_base(
        e,
        this,
        TYPE_DROPPED_ITEM_LIST,
        EXTRA_DROPPED_ITEM_LIST_VTABLE,
    );
    e.call(0x0096_a2d0, &args![Ptr::<()>::new(this.addr() + FIELD_C)]);
    this
}

// Typed from 004359c0
pub fn extra_dropped_item_list_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.call(0x0043_59f0, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 004359f0
pub fn extradataobjects_destruct_2(e: &mut Engine, this: Ptr) {
    const EXTRA_DROPPED_ITEM_LIST_VTABLE: u32 = 0x0101_5e94;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u32(this.addr(), EXTRA_DROPPED_ITEM_LIST_VTABLE);
    e.call(0x0047_0470, &args![Ptr::<()>::new(this.addr() + FIELD_C)]);
    e.call(0x0046_ffb0, &args![Ptr::<()>::new(this.addr() + FIELD_C)]);
    e.call(0x0040_ecb0, &args![this]);
}

// Typed from 00435a60
pub fn extradataobjects_construct_10(e: &mut Engine, this: Ptr) -> Ptr {
    const TYPE_SAVED_ANIMATION: u32 = 0x42;
    const EXTRA_SAVED_ANIMATION_VTABLE: u32 = 0x0101_5ea0;
    component_construct_null_payload(e, this, TYPE_SAVED_ANIMATION, EXTRA_SAVED_ANIMATION_VTABLE);
    this
}

// Typed from 00435a90
pub fn extra_saved_animation_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.call(0x0043_5ac0, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 00435b50
pub fn extradataobjects_construct_11(e: &mut Engine, this: Ptr) -> Ptr {
    const TYPE_SAVED_HAVOK_DATA: u32 = 0x3d;
    const EXTRA_SAVED_HAVOK_DATA_VTABLE: u32 = 0x0101_5eac;
    component_construct_null_payload(
        e,
        this,
        TYPE_SAVED_HAVOK_DATA,
        EXTRA_SAVED_HAVOK_DATA_VTABLE,
    );
    this
}

// Typed from 00435b80
pub fn extra_saved_havok_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.call(0x0043_5bb0, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 00435c40
pub fn extra_friend_hits_extra_friend_hits(e: &mut Engine, this: Ptr) -> Ptr {
    const TYPE_FRIEND_HITS: u32 = 0x45;
    const EXTRA_FRIEND_HITS_VTABLE: u32 = 0x0101_5eb8;
    const FIELD_C: u32 = 0xc;
    component_construct_base(e, this, TYPE_FRIEND_HITS, EXTRA_FRIEND_HITS_VTABLE);
    e.call(0x0043_85c0, &args![Ptr::<()>::new(this.addr() + FIELD_C)]);
    this
}

// Typed from 00435cb0
pub fn extra_friend_hits_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0043_5ce0, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 00435ce0
pub fn hits_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    e.call(0x0043_85f0, &args![Ptr::<()>::new(this.addr() + FIELD_C)]);
    e.call(0x0040_ecb0, &args![this]);
}

// Typed from 00435ec0
pub fn extradataobjects_construct_12(e: &mut Engine, this: Ptr, target: Ptr) -> Ptr {
    const TYPE_HEADING_TARGET: u32 = 0x46;
    const EXTRA_HEADING_TARGET_VTABLE: u32 = 0x0101_5968;
    const PHEADINGTARGET: u32 = 0xc;
    component_construct_base(e, this, TYPE_HEADING_TARGET, EXTRA_HEADING_TARGET_VTABLE);
    e.mem
        .set_u32(this.byte_add(PHEADINGTARGET).addr(), target.addr());
    this
}

// Typed from 00435f20
pub fn extradataobjects_construct_13(e: &mut Engine, this: Ptr, power: f32) -> Ptr {
    const TYPE_REFRACTION_PROPERTY: u32 = 0x48;
    const EXTRA_REFRACTION_PROPERTY_VTABLE: u32 = 0x0101_5ec4;
    const F_REFRACTION_POWER: u32 = 0xc;
    component_construct_base(
        e,
        this,
        TYPE_REFRACTION_PROPERTY,
        EXTRA_REFRACTION_PROPERTY_VTABLE,
    );
    e.mem
        .set_f32(this.byte_add(F_REFRACTION_POWER).addr(), power);
    this
}

// Typed from 00435f50
pub fn extradataobjects_destruct_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0043_5f80, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 00436090
pub fn extradataobjects_construct_14(e: &mut Engine, this: Ptr, no_rumors: u8) -> Ptr {
    const TYPE_HAS_NO_RUMORS: u32 = 0x4e;
    const EXTRA_HAS_NO_RUMORS_VTABLE: u32 = 0x0101_5974;
    const B_NO_RUMORS: u32 = 0xc;
    component_construct_base(e, this, TYPE_HAS_NO_RUMORS, EXTRA_HAS_NO_RUMORS_VTABLE);
    e.mem.set_u8(this.byte_add(B_NO_RUMORS).addr(), no_rumors);
    this
}

// Typed from 00436150
pub fn extradataobjects_destruct_4(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0043_6180, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 00436270
pub fn extradataobjects_destruct_5(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0043_62a0, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 00436390
pub fn extradataobjects_destruct_6(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0043_63c0, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 004364b0
pub fn extradataobjects_destruct_7(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0043_64e0, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 004365d0
pub fn extradataobjects_destruct_8(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0043_6600, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 004366f0
pub fn extradataobjects_destruct_9(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0043_6720, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 00436ac0
pub fn extradataobjects_construct_15(e: &mut Engine, this: Ptr) -> Ptr {
    const TYPE_TALKING_ACTOR: u32 = 0x55;
    const EXTRA_TALKING_ACTOR_VTABLE: u32 = 0x0101_5f24;
    component_construct_null_payload(e, this, TYPE_TALKING_ACTOR, EXTRA_TALKING_ACTOR_VTABLE);
    this
}

// Typed from 00436af0
pub fn extradataobjects_destruct_10(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0043_6bb0, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 00436b20
pub fn extra_talking_actor_extra_talking_actor(
    e: &mut Engine,
    this: Ptr,
    base_object: Ptr,
    source: Ptr,
) -> Ptr {
    const TYPE_TALKING_ACTOR: u32 = 0x55;
    const EXTRA_TALKING_ACTOR_VTABLE: u32 = 0x0101_5f24;
    const P_TALK_OBJECT: u32 = 0xc;
    const SLOT: u32 = 0x1f4;
    component_construct_base(e, this, TYPE_TALKING_ACTOR, EXTRA_TALKING_ACTOR_VTABLE);
    let object = e
        .call(0x0043_6780, &args![this, base_object, source])
        .ptr::<()>();
    e.mem
        .set_u32(this.byte_add(P_TALK_OBJECT).addr(), object.addr());
    let location = e.vcall(source.addr(), SLOT, &args![]).u32();
    e.call(0x0057_5830, &args![object, location]);
    this
}

// Typed from 00436d50
pub fn extra_faction_changes_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.call(0x0043_6d80, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 004374e0
pub fn extra_say_topic_info_once_a_day_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.call(0x0043_75c0, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 00437690
pub fn extradataobjects_construct_16(e: &mut Engine, this: Ptr) -> Ptr {
    const TYPE_SAY_TO_TOPIC_INFO: u32 = 0x75;
    const EXTRA_SAY_TO_TOPIC_INFO_VTABLE: u32 = 0x0101_5f48;
    const P_INFO: u32 = 0xc;
    const P_TOPIC: u32 = 0x10;
    const N_RESPONSE_ID: u32 = 0x14;
    const B_VOICE_DONE: u32 = 0x18;
    component_construct_base(
        e,
        this,
        TYPE_SAY_TO_TOPIC_INFO,
        EXTRA_SAY_TO_TOPIC_INFO_VTABLE,
    );
    e.mem
        .set_u32(this.byte_add(P_INFO).addr(), (Ptr::<()>::new(0)).addr());
    e.mem
        .set_u32(this.byte_add(P_TOPIC).addr(), (Ptr::<()>::new(0)).addr());
    e.mem.set_u32(this.byte_add(N_RESPONSE_ID).addr(), 0);
    e.mem.set_u8(this.byte_add(B_VOICE_DONE).addr(), 0);
    this
}

// Typed from 004376e0
pub fn extradataobjects_construct_17(e: &mut Engine, this: Ptr, info: u32) -> Ptr {
    const TYPE_SAY_TO_TOPIC_INFO: u32 = 0x75;
    const EXTRA_SAY_TO_TOPIC_INFO_VTABLE: u32 = 0x0101_5f48;
    const P_INFO: u32 = 0xc;
    const P_TOPIC: u32 = 0x10;
    const N_RESPONSE_ID: u32 = 0x14;
    const B_VOICE_DONE: u32 = 0x18;
    component_construct_base(
        e,
        this,
        TYPE_SAY_TO_TOPIC_INFO,
        EXTRA_SAY_TO_TOPIC_INFO_VTABLE,
    );
    e.mem
        .set_u32(this.byte_add(P_INFO).addr(), (Ptr::<()>::new(info)).addr());
    e.mem
        .set_u32(this.byte_add(P_TOPIC).addr(), (Ptr::<()>::new(0)).addr());
    e.mem.set_u32(this.byte_add(N_RESPONSE_ID).addr(), 0);
    e.mem.set_u8(this.byte_add(B_VOICE_DONE).addr(), 0);
    this
}

// Typed from 00437750
pub fn extradataobjects_construct_18(e: &mut Engine, this: Ptr) -> Ptr {
    const TYPE_WATER_ZONE_MAP: u32 = 0x7e;
    const EXTRA_WATER_ZONE_MAP_VTABLE: u32 = 0x0101_5f54;
    const FIELD_C: u32 = 0xc;
    const ARGUMENT: u32 = 0x25;
    const P_HIGHEST_WATER_ZONE: u32 = 0x1c;
    component_construct_base(e, this, TYPE_WATER_ZONE_MAP, EXTRA_WATER_ZONE_MAP_VTABLE);
    e.call(0x0043_83b0, &args![this.addr() + FIELD_C, ARGUMENT]);
    e.mem.set_u32(
        this.byte_add(P_HIGHEST_WATER_ZONE).addr(),
        (Ptr::<()>::new(0)).addr(),
    );
    this
}

// Typed from 004377c0
pub fn extra_water_zone_map_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.call(0x0043_77f0, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 00437970
pub fn extradataobjects_construct_19(e: &mut Engine, this: Ptr) -> Ptr {
    const TYPE_IGNORED_BY_SANDBOX: u32 = 0x80;
    const EXTRA_IGNORED_BY_SANDBOX_VTABLE: u32 = 0x0101_5f64;
    component_construct_base(
        e,
        this,
        TYPE_IGNORED_BY_SANDBOX,
        EXTRA_IGNORED_BY_SANDBOX_VTABLE,
    );
    this
}

// Typed from 004379a0
pub fn extradataobjects_construct_20(e: &mut Engine, this: Ptr, user: Ptr) -> Ptr {
    const TYPE_PATROL_REF_IN_USE_DATA: u32 = 0x88;
    const EXTRA_PATROL_REF_IN_USE_DATA_VTABLE: u32 = 0x0101_5f70;
    const USER: u32 = 0xc;
    component_construct_base(
        e,
        this,
        TYPE_PATROL_REF_IN_USE_DATA,
        EXTRA_PATROL_REF_IN_USE_DATA_VTABLE,
    );
    let handle = if user.is_null() {
        0u32
    } else {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, user)
        )
    };
    e.mem.set_u32(this.byte_add(USER).addr(), handle);
    this
}

// Typed from 00437a60
pub fn extradataobjects_destruct_11(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0043_7a90, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 00437ce0
pub fn extra_follower_swim_breadcrumbs_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.call(0x0043_7d10, &args![this]);
    component_delete_when_asked(e, this, flags);
    this
}

// Typed from 00437dd0
pub fn extradataobjects_get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_20: u32 = 0x20;
    component_node_item(e, this.addr() + FIELD_20)
}

// Typed from 0043abf0
pub fn modelloader_construct(e: &mut Engine, this: Ptr, name: u32, node: Ptr) -> Ptr {
    const SP_OBJECT3_D: u32 = 0xc;
    const I_REF_COUNT: u32 = 4;
    const I_MANUAL_REF_COUNT: u32 = 8;
    let object_3d = this.byte_add(SP_OBJECT3_D);
    e.call(0x0063_3c90, &args![object_3d, 0u32]);
    let copy = component_copy_name(e, name);
    e.mem.set_u32(this.addr(), copy);
    e.call(0x0066_b0d0, &args![object_3d, node]);
    e.mem.set_i32(this.byte_add(I_REF_COUNT).addr(), 0);
    e.mem.set_i32(this.byte_add(I_MANUAL_REF_COUNT).addr(), 0);
    this
}

// Typed from 0043b200
pub fn modelloader_get_offset(e: &mut Engine, stream: Ptr, index: u32) -> Ptr {
    const FIELD_21C: u32 = 0x21c;
    let element = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0087_7a30,
        engine_core::typed::leaf::array_element(e, stream.byte_add(FIELD_21C), index)
    ));
    component_ni_pointer_get(e, element)
}

// Typed from 0043b640
pub fn kf_model_kf_model(e: &mut Engine, this: Ptr, name: u32, file: Ptr) -> Ptr {
    const SP_SEQUENCE: u32 = 4;
    const SP_ANIM_GROUP: u32 = 8;
    const I_REF_COUNT: u32 = 0xc;
    const I_MANUAL_REF_COUNT: u32 = 0x10;
    const NO_SEQUENCE_MESSAGE: u32 = 0x0101_6698;
    let sequence = this.byte_add(SP_SEQUENCE);
    let anim_group = this.byte_add(SP_ANIM_GROUP);
    e.call(0x0063_3c90, &args![sequence, 0u32]);
    e.call(0x0063_3c90, &args![anim_group, 0u32]);
    e.mem.set_i32(this.byte_add(I_REF_COUNT).addr(), 0);
    e.mem.set_i32(this.byte_add(I_MANUAL_REF_COUNT).addr(), 0);
    e.call(0x0066_b0d0, &args![anim_group, 0u32]);
    let copy = component_copy_name(e, name);
    e.mem.set_u32(this.addr(), copy);
    e.call(0x004e_eb60, &args![file, 0u32, sequence]);
    if !component_ni_pointer_get(e, sequence).is_null() {
        e.call(0x0043_b7e0, &args![this, name]);
    } else {
        let filename = e.mem.u32(this.addr());
        e.call(0x005b_5e40, &args![NO_SEQUENCE_MESSAGE, filename]);
    }
    this
}

// Typed from 0043bfe0
pub fn queued_texture_get_file_index(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 2;
    const STEP: u32 = 4;
    if component_queued_file_entry(e, this) != 0 {
        let file_entry = component_queued_file_entry(e, this);
        let archive = e.call(0x00af_6910, &args![file_entry, ARGUMENT]).u32();
        if archive != 0 {
            return e
                .call(0x0043_c030, &args![Ptr::<()>::new(archive)])
                .u32()
                .wrapping_add(STEP);
        }
    }
    0
}

// Typed from 0043c050
pub fn queued_texture_queue_me(e: &mut Engine, this: Ptr) {
    const FILE_MAP_OWNER: u32 = 0x011c_3b3c;
    const TASK_QUEUE: u32 = 0x0120_2d98;
    const SLOT: u32 = 0x48;
    if component_queued_file_entry(e, this) != 0 {
        let file_entry = component_queued_file_entry(e, this);
        let owner = e.mem.u32(FILE_MAP_OWNER);
        let added = e.call(0x0044_8ed0, &args![owner, file_entry, this]).u8();
        e.call(0x0043_c100, &args![this, added]);
    }
    let loader = e.mem.u32(FILE_MAP_OWNER);
    if e.call(0x0043_c130, &args![Ptr::<()>::new(loader)]).u8() != 0 {
        e.call(0x0043_c0d0, &args![this, 1u8]);
    }
    let queue = e.mem.u32(TASK_QUEUE);
    e.vcall(queue, SLOT, &args![this]);
}

// Typed from 0043c650
pub fn queued_texture_cancel(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    e.call(0x00c3_cb70, &args![this, first, second]);
    component_leave_texture_map(e, this);
}

// Typed from 0043cb10
pub fn queued_model_queue_me(e: &mut Engine, this: Ptr) {
    const P_TES_MODEL: u32 = 0x34;
    const SLOT: u32 = 0x30;
    let mut block = 0u32;
    let tes_model = Ptr::<()>::new(e.mem.u32(this.byte_add(P_TES_MODEL).addr()));
    if !tes_model.is_null() {
        block = e.call(0x0048_d150, &args![tes_model]).u32();
    }
    e.vcall(this.addr(), SLOT, &args![block]);
}

// Typed from 00446a60
pub fn modelloader_query_reference_get_tes_model(
    e: &mut Engine,
    _this: Ptr,
    form: Ptr,
    reference: Ptr,
) -> Ptr {
    const WEAPON_FORM_TYPE: u32 = 0x28;
    const FORM_SOURCE_TYPE: u32 = 0x0118_3108;
    const FORM_MODEL_TYPE: u32 = 0x0118_31e8;
    const FORM_BIPED_TYPE: u32 = 0x0118_3978;
    const ACTOR_BASE_FORM_TYPE: u32 = 0x2a;
    if (!reference.is_null())
        && ((Ptr::<()>::new(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, reference)
        ))) == form)
    {
        return e.call(0x0057_1630, &args![reference]).ptr::<()>();
    }
    if (!form.is_null()) && (e.call(0x0040_1170, &args![form]).u32() == WEAPON_FORM_TYPE) {
        return e.call(0x0052_2d80, &args![form]).ptr::<()>();
    }
    let as_model = e
        .call(
            0x00ec_43fb,
            &args![form, 0u32, FORM_SOURCE_TYPE, FORM_MODEL_TYPE, 0u32],
        )
        .ptr::<()>();
    if !as_model.is_null() {
        return as_model;
    }
    let as_biped = e
        .call(
            0x00ec_43fb,
            &args![form, 0u32, FORM_SOURCE_TYPE, FORM_BIPED_TYPE, 0u32],
        )
        .u32();
    if as_biped == 0 {
        return Ptr::<()>::NULL;
    }
    let mut sex = 0u32;
    if !reference.is_null() {
        let owner = e.call(0x0056_7790, &args![reference]).u32();
        if (owner != 0) && (e.call(0x0040_1170, &args![owner]).u32() == ACTOR_BASE_FORM_TYPE) {
            sex = e.call(0x005f_0cc0, &args![owner]).u32();
        }
    }
    e.call(0x0048_1110, &args![as_biped, sex]).ptr::<()>()
}

// Typed from 00448920
pub fn model_loader_try_and_remove_model(e: &mut Engine, this: Ptr, model: u32, key: u32) {
    const MAIN_LOOP_FLAG_OBJECT: u32 = 0x011d_df38;
    const FIELD_2C: u32 = 0x2c;
    const SLOT: u32 = 0x14;
    if e.call(0x0044_3190, &args![model]).u32() != 0 {
        return;
    }
    let mut remove = true;
    let main_loop = e.mem.u32(MAIN_LOOP_FLAG_OBJECT);
    if (main_loop != 0) && e.call(0x0042_ce10, &args![main_loop]).bool() {
        remove = false;
        e.mem.set_u8(this.addr() + FIELD_2C, 1);
    }
    if remove {
        let models = e.mem.u32(this.addr());
        e.vcall(models, SLOT, &args![key]);
        if model != 0 {
            e.call(0x0044_31f0, &args![model, 1u32]);
        }
    }
}

// Typed from 0044ae20
pub fn modelloader_clear(e: &mut Engine, value: u8, flags: Ptr) {
    component_write_flag_bit(e, value, flags, 1);
}

// Typed from 0044ae60
pub fn modelloader_clear_2(e: &mut Engine, value: u8, flags: Ptr) {
    const ARGUMENT: u8 = 2;
    component_write_flag_bit(e, value, flags, ARGUMENT);
}

// Typed from 0044aea0
pub fn modelloader_clear_3(e: &mut Engine, value: u8, flags: Ptr) {
    const ARGUMENT: u8 = 4;
    component_write_flag_bit(e, value, flags, ARGUMENT);
}

// Typed from 0044af30
pub fn modelloader_clear_4(e: &mut Engine, value: u8, flags: Ptr) {
    const ARGUMENT: u8 = 8;
    component_write_flag_bit(e, value, flags, ARGUMENT);
}

// Typed from 0044af70
pub fn modelloader_clear_5(e: &mut Engine, value: u8, flags: Ptr) {
    const ARGUMENT: u8 = 0x10;
    component_write_flag_bit(e, value, flags, ARGUMENT);
}

// Typed from 0044afb0
pub fn modelloader_clear_6(e: &mut Engine, value: u8, flags: Ptr) {
    const ARGUMENT: u8 = 0x20;
    component_write_flag_bit(e, value, flags, ARGUMENT);
}

// Typed from 0044cb70
pub fn modelloader_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const SMALL_OBJECT_VTABLE_CB70: u32 = 0x0101_7294;
    component_small_object_construct(e, this, SMALL_OBJECT_VTABLE_CB70)
}

// Typed from 0044cbb0
pub fn modelloader_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const SMALL_OBJECT_VTABLE_CBB0: u32 = 0x0101_72ac;
    component_small_object_construct(e, this, SMALL_OBJECT_VTABLE_CBB0)
}

// Typed from 0044cc10
pub fn modelloader_construct_4(e: &mut Engine, this: Ptr) -> Ptr {
    const SMALL_OBJECT_VTABLE_CC10: u32 = 0x0101_72b8;
    component_small_object_construct(e, this, SMALL_OBJECT_VTABLE_CC10)
}

// Typed from 0044cc50
pub fn modelloader_construct_5(e: &mut Engine, this: Ptr) -> Ptr {
    const SMALL_OBJECT_VTABLE_CC50: u32 = 0x0101_72c4;
    component_small_object_construct(e, this, SMALL_OBJECT_VTABLE_CC50)
}

// Typed from 0044cc90
pub fn modelloader_construct_6(e: &mut Engine, this: Ptr) -> Ptr {
    const SMALL_OBJECT_VTABLE_CC90: u32 = 0x0101_72d0;
    component_small_object_construct(e, this, SMALL_OBJECT_VTABLE_CC90)
}

// Typed from 0044d770
pub fn modelloader_destruct(e: &mut Engine, this: Ptr) {
    const QUEUE_VTABLE_A: u32 = 0x0101_7440;
    component_queue_destruct(e, this, QUEUE_VTABLE_A);
}

// Typed from 0044d840
pub fn modelloader_destruct_2(e: &mut Engine, this: Ptr) {
    const QUEUE_VTABLE_B: u32 = 0x0101_7464;
    component_queue_destruct(e, this, QUEUE_VTABLE_B);
}

// Typed from 0044de40
pub fn map_marker_data_set_visible(e: &mut Engine, this: Ptr, visible: bool) {
    component_set_flag(e, this, 1, visible);
}

// Typed from 0044de80
pub fn map_marker_data_set_travel_loc(e: &mut Engine, this: Ptr, travel: bool) {
    const ARGUMENT: u8 = 2;
    component_set_flag(e, this, ARGUMENT, travel);
}

// Typed from 00451110
pub fn tes_test_get_interior_cell(e: &mut Engine, this: Ptr, pos: Ptr) -> bool {
    const SHIFT: i32 = 0xc;
    const FIELD_4: u32 = 4;
    const SETTING_GRIDS_TO_LOAD: u32 = 0x011c_63cc;
    const I_CURRENT_GRID_X: u32 = 0x24;
    const I_CURRENT_GRID_Y: u32 = 0x28;
    if e.call(0x005f_36f0, &args![this]).u32() != 0 {
        return true;
    }
    let x_value = e.mem.f32(pos.addr());
    let cell_x = e.call(0x0040_6d90, &args![x_value]).i32() >> SHIFT;
    let y_value = e.mem.f32(pos.addr() + FIELD_4);
    let cell_y = e.call(0x0040_6d90, &args![y_value]).i32() >> SHIFT;
    let half = component_setting_uint(e, SETTING_GRIDS_TO_LOAD) >> 1;
    let first_x = e
        .mem
        .i32(this.byte_add(I_CURRENT_GRID_X).addr())
        .wrapping_sub(i32::from_ne_bytes(half.to_ne_bytes()));
    let half = component_setting_uint(e, SETTING_GRIDS_TO_LOAD) >> 1;
    let first_y = e
        .mem
        .i32(this.byte_add(I_CURRENT_GRID_Y).addr())
        .wrapping_sub(i32::from_ne_bytes(half.to_ne_bytes()));
    if cell_x < first_x {
        return false;
    }
    let count = component_setting_uint(e, SETTING_GRIDS_TO_LOAD);
    if cell_x >= first_x.wrapping_add(i32::from_ne_bytes(count.to_ne_bytes())) {
        return false;
    }
    if cell_y < first_y {
        return false;
    }
    let count = component_setting_uint(e, SETTING_GRIDS_TO_LOAD);
    cell_y < first_y.wrapping_add(i32::from_ne_bytes(count.to_ne_bytes()))
}

// Typed from 00451900
pub fn tes_query_grid_cell_array_get(e: &mut Engine, this: Ptr, x: i32, y: i32) -> u32 {
    const SETTING_GRIDS_TO_LOAD: u32 = 0x011c_63cc;
    const I_CURRENT_GRID_X: u32 = 0x24;
    const I_CURRENT_GRID_Y: u32 = 0x28;
    const P_GRID_CELL_A: u32 = 8;
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    let half = component_setting_uint(e, SETTING_GRIDS_TO_LOAD) >> 1;
    let relative_x = (u32::from_ne_bytes(x.to_ne_bytes())).wrapping_sub(u32::from_ne_bytes(
        e.mem
            .i32(this.byte_add(I_CURRENT_GRID_X).addr())
            .wrapping_sub(i32::from_ne_bytes(half.to_ne_bytes()))
            .to_ne_bytes(),
    ));
    let half = component_setting_uint(e, SETTING_GRIDS_TO_LOAD) >> 1;
    let relative_y = (u32::from_ne_bytes(y.to_ne_bytes())).wrapping_sub(u32::from_ne_bytes(
        e.mem
            .i32(this.byte_add(I_CURRENT_GRID_Y).addr())
            .wrapping_sub(i32::from_ne_bytes(half.to_ne_bytes()))
            .to_ne_bytes(),
    ));
    let mut cell = 0u32;
    if (((relative_x < component_setting_uint(e, SETTING_GRIDS_TO_LOAD))
        && (relative_y < component_setting_uint(e, SETTING_GRIDS_TO_LOAD)))
        && ((i32::from_ne_bytes(relative_x.to_ne_bytes())) >= 0))
        && ((i32::from_ne_bytes(relative_y.to_ne_bytes())) >= 0)
    {
        let grid_cells = Ptr::<()>::new(e.mem.u32(this.byte_add(P_GRID_CELL_A).addr()));
        let slot = e
            .call(0x004b_a490, &args![grid_cells, relative_x, relative_y])
            .u32();
        cell = e.mem.u32(slot);
    }
    if (cell == 0) && (e.call(0x004f_d3e0, &args![this]).u32() != 0) {
        let world_space = e.call(0x004f_d3e0, &args![this]).u32();
        let data_handler = e.mem.u32(DATA_HANDLER);
        cell = e
            .call(0x0046_1c20, &args![data_handler, x, y, world_space, 0u32])
            .u32();
    }
    cell
}

// Typed from 004a71d0
pub fn bgs_primitive_sphere_set_radii(e: &mut Engine, this: Ptr, radii: Ptr) {
    let radius = {
        let bits = e.mem.u32(radii.addr());
        engine_core::x87::x87_quiet_bits(bits)
    };
    e.call(0x004a_78e0, &args![this, f32::from_bits(radius)]);
}

// Typed from 004aaca0
pub fn biped_anim_biped_anim(e: &mut Engine, this: Ptr, requester: Ptr, root: Ptr) -> Ptr {
    const ARGUMENT: u32 = 0x2b4;
    const ARGUMENT_2: u32 = 0x140;
    const M_P_REQUESTER: u32 = 0x2b0;
    component_memset(e, this.addr(), 0, ARGUMENT);
    component_memset(e, component_buffered(this, 0).addr(), 0, ARGUMENT_2);
    e.mem
        .set_u32(this.byte_add(M_P_REQUESTER).addr(), requester.addr());
    if !root.is_null() {
        e.call(0x004a_ad00, &args![this, root]);
    }
    this
}

// Typed from 004abfa0
pub fn bipedanim_test_setting_pair_first(e: &mut Engine) -> bool {
    const SETTING_PAIR_FIRST: u32 = 0x011d_5a10;
    const SETTING_PAIR_SECOND: u32 = 0x011d_5a44;
    component_setting_text_set(e, SETTING_PAIR_FIRST)
        && component_setting_text_set(e, SETTING_PAIR_SECOND)
}

// Typed from 004adda0
pub fn bipedanim_set_step(e: &mut Engine, this: Ptr, index: u32, value: Ptr) {
    const STEP: u32 = 0x14;
    const STRIDE: u32 = 4;
    let table = e.mem.u32(this.addr().wrapping_add(STEP));
    e.mem
        .set_u32(table.wrapping_add(index.wrapping_mul(STRIDE)), value.addr());
}

// Typed from 004addc0
pub fn ni_pointer_call_member_offset(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD_C: u32 = 0xc;
    component_ni_pointer_assign(e, this.byte_add(FIELD_C), value);
}

// Typed from 004adde0
pub fn ni_pointer_call_member_offset_2(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD_BC: u32 = 0xbc;
    component_ni_pointer_assign(e, this.byte_add(FIELD_BC), value);
}

// Typed from 004ae8a0
pub fn bipedanim_test_p_part(e: &mut Engine, this: Ptr, slot: u32) -> bool {
    const P_PART: u32 = 4;
    let part = Ptr::<()>::new(
        e.mem
            .u32(component_object(this, slot).byte_add(P_PART).addr()),
    );
    (!part.is_null()) && (e.call(0x004a_e8f0, &args![part]).u8() != 0)
}

// Typed from 004aee60
pub fn ni_pointer_invoke_queued_file_assign(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    handle: Ptr,
    slot: u32,
) {
    const P_PART: u32 = 4;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    if !component_ni_pointer_get_2(e, handle).is_null() {
        return;
    }
    let part = Ptr::<()>::new(
        e.mem
            .u32(component_object(this, slot).byte_add(P_PART).addr()),
    );
    if part.is_null() || (part.addr() == u32::MAX) {
        e.call(0x006f_74f0, &args![handle, 0u32]);
    } else {
        let loader = e.mem.u32(MODEL_LOADER);
        e.call(
            0x0044_50c0,
            &args![loader, this, handle, first, second, slot],
        );
    }
}

// Typed from 004aff30
pub fn bipedanim_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const CLONE_MAP_BASE_VTABLE: u32 = 0x0101_fbdc;
    component_map_base_construct(e, this, hash_size, CLONE_MAP_BASE_VTABLE)
}

// Typed from 004b0030
pub fn bipedanim_construct_2(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const PROCESS_MAP_BASE_VTABLE: u32 = 0x0101_fbfc;
    component_map_base_construct(e, this, hash_size, PROCESS_MAP_BASE_VTABLE)
}

// Typed from 004dc210
pub fn renderer_query_i_adapter(e: &mut Engine) -> i32 {
    const I_ADAPTER: u32 = 0x011c_738c;
    component_setting_value(e, I_ADAPTER)
}

// Typed from 004dc2b0
pub fn renderer_query_i_n_patches(e: &mut Engine) -> i32 {
    const I_N_PATCHES: u32 = 0x011c_7100;
    component_setting_value(e, I_N_PATCHES)
}

// Typed from 004dc5c0
pub fn renderer_invoke_menu_scene_graph(e: &mut Engine) {
    const MENU_SCENE_GRAPH: u32 = 0x011d_ee84;
    const MENU_NAME: u32 = 0x0102_1600;
    component_make_scene_graph(e, MENU_SCENE_GRAPH, MENU_NAME, 1, 0);
}

// Typed from 004dc650
pub fn renderer_invoke_menu_3d_scene_graph(e: &mut Engine) {
    const MENU_3D_SCENE_GRAPH: u32 = 0x011d_eca4;
    const MENU_3D_NAME: u32 = 0x0102_1608;
    component_make_scene_graph(e, MENU_3D_SCENE_GRAPH, MENU_3D_NAME, 0, 0);
}

// Typed from 004dcd00
pub fn renderer_get_step(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STEP: u32 = 0x450;
    let element = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0087_7a30,
        engine_core::typed::leaf::array_element(e, this.addr().wrapping_add(STEP), index)
    );
    e.mem.u32(element)
}

// Typed from 004dcdf0
pub fn renderer_query_array_count(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STEP: u32 = 4;
    let array = this.addr().wrapping_add(STEP);
    if index >= e.call(0x0065_8930, &args![array]).u32() {
        return 0;
    }
    let element = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0087_7a30,
        engine_core::typed::leaf::array_element(e, array, index)
    );
    e.mem.u32(element)
}

// Typed from 004e3280
pub fn teswater_test_form_flag_0200(e: &mut Engine, form: u32) -> bool {
    const FORM_FLAG_0200: u32 = 0x200;
    component_form_flag(e, form, FORM_FLAG_0200)
}

// Typed from 004e32a0
pub fn teswater_test_form_flag_0800(e: &mut Engine, form: u32) -> bool {
    const FORM_FLAG_0800: u32 = 0x800;
    component_form_flag(e, form, FORM_FLAG_0800)
}

// Typed from 004e32c0
pub fn teswater_test_form_flag_8000000(e: &mut Engine, form: u32) -> bool {
    const FORM_FLAG_8000000: u32 = 0x0800_0000;
    component_form_flag(e, form, FORM_FLAG_8000000)
}

// Typed from 004e32e0
pub fn teswater_test_form_flag_10000000(e: &mut Engine, form: u32) -> bool {
    const FORM_FLAG_10000000: u32 = 0x1000_0000;
    component_form_flag(e, form, FORM_FLAG_10000000)
}

// Typed from 004e3300
pub fn teswater_test_form_flag_40000(e: &mut Engine, form: u32) -> bool {
    const FORM_FLAG_40000: u32 = 0x0004_0000;
    component_form_flag(e, form, FORM_FLAG_40000)
}

// Typed from 004e3c50
pub fn teswater_test(e: &mut Engine, form: u32) -> bool {
    component_form_flag(e, form, 1)
}

// Typed from 004e3c70
pub fn teswater_test_form_flag_80000000(e: &mut Engine, form: u32) -> bool {
    const FORM_FLAG_80000000: u32 = 0x8000_0000;
    !component_form_flag(e, form, FORM_FLAG_80000000)
}

// Typed from 004e3ca0
pub fn teswater_test_form_flag_20000000(e: &mut Engine, form: u32) -> bool {
    const FORM_FLAG_20000000: u32 = 0x2000_0000;
    component_form_flag(e, form, FORM_FLAG_20000000)
}

// Typed from 004e62e0
pub fn teswater_query_node_first_child(
    e: &mut Engine,
    _unused_0: u32,
    reference: u32,
    viewer: u32,
) -> u8 {
    const FACE_GEN_NODE_RTTI: u32 = 0x0120_2e74;
    let node = component_reference_node(e, reference);
    if node == 0 {
        return 0;
    }
    let child = e.call(0x0043_b4a0, &args![node, 0u32]).u32();
    if e.call(0x0045_bad0, &args![FACE_GEN_NODE_RTTI, child])
        .bool()
    {
        let child = e.call(0x0043_b4a0, &args![node, 0u32]).u32();
        let animation_data = e.call(0x0066_29f0, &args![child]).u32();
        let target = e.call(0x0043_b230, &args![animation_data]).u32();
        u8::from(
            (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_ddc0,
                engine_core::typed::leaf::word_at_8(e, target)
            )) == 1,
        )
    } else {
        e.call(0x004b_5fc0, &args![node, viewer]).u8()
    }
}

// Typed from 004e65d0
pub fn tes_water_system_enable_water_system(e: &mut Engine, this: Ptr) -> bool {
    const WATER_REQUEST_FLAG: u32 = 0x011a_d86e;
    const WATER_ENABLED: u32 = 0x0118_9624;
    const SETTING_USE_WATER: u32 = 0x011c_7adc;
    e.mem.set_u8(WATER_REQUEST_FLAG, 1u8);
    if (e.mem.u8(WATER_ENABLED) == 0) && component_setting_flag(e, SETTING_USE_WATER) {
        e.mem.set_u8(WATER_ENABLED, 1u8);
        e.call(0x004e_6370, &args![this, true, false, false]);
        return true;
    }
    false
}

// Typed from 004e69e0
pub fn ni_pointer_invoke_offset(e: &mut Engine, this: u32, value: u32) {
    const FIELD_23C: u32 = 0x23c;
    component_assign_slot(e, this + FIELD_23C, value);
}

// Typed from 004e6a00
pub fn ni_pointer_invoke_offset_2(e: &mut Engine, this: u32, value: u32) {
    const FIELD_238: u32 = 0x238;
    component_assign_slot(e, this + FIELD_238, value);
}

// Typed from 004e6a20
pub fn ni_pointer_invoke_offset_3(e: &mut Engine, this: u32, value: u32) {
    const FIELD_248: u32 = 0x248;
    component_assign_slot(e, this + FIELD_248, value);
}

// Typed from 004e6a40
pub fn ni_pointer_invoke_offset_4(e: &mut Engine, this: u32, value: u32) {
    const FIELD_24C: u32 = 0x24c;
    component_assign_slot(e, this + FIELD_24C, value);
}

// Typed from 004e7600
pub fn teswater_query_setting_near_water_radius(e: &mut Engine, _unused_0: u32) -> u32 {
    const SETTING_NEAR_WATER_RADIUS: u32 = 0x011c_7b2c;
    component_setting_int(e, SETTING_NEAR_WATER_RADIUS)
}

// Typed from 004e7620
pub fn teswater_query_setting_near_water_points(e: &mut Engine, _unused_0: u32) -> u32 {
    const SETTING_NEAR_WATER_POINTS: u32 = 0x011c_7bb0;
    component_setting_int(e, SETTING_NEAR_WATER_POINTS)
}

// Typed from 004e7640
pub fn teswater_query_setting_near_water_indoor_tolerance(e: &mut Engine, _unused_0: u32) -> f32 {
    const SETTING_NEAR_WATER_INDOOR_TOLERANCE: u32 = 0x011c_7bd8;
    component_setting_float(e, SETTING_NEAR_WATER_INDOOR_TOLERANCE)
}

// Typed from 004e7660
pub fn teswater_query_setting_near_water_outdoor_tolerance(e: &mut Engine, _unused_0: u32) -> f32 {
    const SETTING_NEAR_WATER_OUTDOOR_TOLERANCE: u32 = 0x011c_7ba4;
    component_setting_float(e, SETTING_NEAR_WATER_OUTDOOR_TOLERANCE)
}

// Typed from 004e8000
pub fn teswater_read_global(e: &mut Engine) {
    const WATER_ROOT_SLOT: u32 = 0x011c_7c28;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, WATER_ROOT_SLOT)
    )) != 0
    {
        let root = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, WATER_ROOT_SLOT)
        );
        e.call(0x004d_ef90, &args![root]);
    }
    component_assign_slot(e, WATER_ROOT_SLOT, 0);
}

// Typed from 004e8030
pub fn teswater_update_node_first_child(e: &mut Engine, this: Ptr, reference: u32) -> u32 {
    const I_GLOBAL_GET_WATER_GEOMETRY_COUNT: u32 = 4;
    const SLOT: u32 = 0xc;
    if (reference == 0) || (component_reference_node(e, reference) == 0) {
        return 0;
    }
    let base_form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    let count = e
        .mem
        .i32(this.byte_add(I_GLOBAL_GET_WATER_GEOMETRY_COUNT).addr());
    e.mem.set_i32(
        this.byte_add(I_GLOBAL_GET_WATER_GEOMETRY_COUNT).addr(),
        count.wrapping_add(1),
    );
    if component_reference_node(e, reference) == 0 {
        return 0;
    }
    let node = component_reference_node(e, reference);
    if e.vcall(node, SLOT, &args![]).u32() == 0 {
        return 0;
    }
    let node = component_reference_node(e, reference);
    let child = e.call(0x0043_b4a0, &args![node, 0u32]).u32();
    if (child == 0) || (e.vcall(child, SLOT, &args![]).u32() == 0) {
        return 0;
    }
    let grandchild = e.call(0x0043_b4a0, &args![child, 0u32]).u32();
    if (base_form == 0) || (!e.call(0x0045_2440, &args![base_form]).bool()) {
        return grandchild;
    }
    if (grandchild != 0) && (e.vcall(grandchild, SLOT, &args![]).u32() != 0) {
        return e.call(0x0043_b4a0, &args![grandchild, 0u32]).u32();
    }
    0
}

// Typed from 004ea8b0
pub fn teswater_test_form_flag_0004(e: &mut Engine, form: u32) -> bool {
    const FORM_FLAG_0004: u32 = 4;
    component_form_flag(e, form, FORM_FLAG_0004)
}

// Typed from 004ea8d0
pub fn teswater_test_form_flag_0008(e: &mut Engine, form: u32) -> bool {
    const FORM_FLAG_0008: u32 = 8;
    component_form_flag(e, form, FORM_FLAG_0008)
}

// Typed from 004ea8f0
pub fn teswater_test_form_flag_0010(e: &mut Engine, form: u32) -> bool {
    const FORM_FLAG_0010: u32 = 0x10;
    component_form_flag(e, form, FORM_FLAG_0010)
}

// Typed from 004ea910
pub fn teswater_test_form_flag_0020(e: &mut Engine, form: u32) -> bool {
    const FORM_FLAG_0020: u32 = 0x20;
    component_form_flag(e, form, FORM_FLAG_0020)
}

// Typed from 004ea930
pub fn teswater_test_form_flag_0040(e: &mut Engine, form: u32) -> bool {
    const FORM_FLAG_0040: u32 = 0x40;
    component_form_flag(e, form, FORM_FLAG_0040)
}

// Typed from 004ebbc0
pub fn teswater_get_offset(e: &mut Engine, this: u32, index: u32) -> u32 {
    const FIELD_4: u32 = 4;
    let slot = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0087_7a30,
        engine_core::typed::leaf::array_element(e, this + FIELD_4, index)
    );
    e.mem.u32(slot)
}

// Typed from 004ec7e0
pub fn teswater_test_form_flag_0400(e: &mut Engine, form: u32) -> bool {
    const FORM_FLAG_0400: u32 = 0x400;
    component_form_flag(e, form, FORM_FLAG_0400)
}

// Typed from 004ed960
pub fn teswater_construct(e: &mut Engine, this: u32, size: u32) -> u32 {
    const REFERENCE_MAP_BASE_VTABLE: u32 = 0x0102_3254;
    component_construct_pointer_map_base(e, this, size, REFERENCE_MAP_BASE_VTABLE)
}

// Typed from 004eda60
pub fn teswater_install_table_and_call(e: &mut Engine, this: u32, size: u32) -> u32 {
    const WATER_FORM_MAP_BASE_VTABLE: u32 = 0x0102_3274;
    component_construct_pointer_map_base(e, this, size, WATER_FORM_MAP_BASE_VTABLE)
}

// Typed from 004edb60
pub fn teswater_construct_2(e: &mut Engine, this: u32, size: u32) -> u32 {
    const WADING_MAP_BASE_VTABLE: u32 = 0x0102_3294;
    component_construct_pointer_map_base(e, this, size, WADING_MAP_BASE_VTABLE)
}

// Typed from 00529630
pub fn image_space_modifier_instance_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x1c;
    e.call(0x0052_95c0, &args![this]);
    component_delete_if_requested(e, this.addr(), flags, ARGUMENT);
    this
}

// Typed from 00529660
pub fn image_space_modifier_instance_form_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x30;
    e.call(0x0052_9690, &args![this]);
    component_delete_if_requested(e, this.addr(), flags, ARGUMENT);
    this
}

// Typed from 0052a010
pub fn image_space_modifier_instance_dof_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x30;
    e.call(0x0052_a650, &args![this]);
    component_delete_if_requested(e, this.addr(), flags, ARGUMENT);
    this
}

// Typed from 0052a300
pub fn image_space_modifier_instance_rb_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x38;
    e.call(0x0052_a650, &args![this]);
    component_delete_if_requested(e, this.addr(), flags, ARGUMENT);
    this
}

// Typed from 0052a620
pub fn image_space_modifier_instance_drb_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x44;
    e.call(0x0052_a650, &args![this]);
    component_delete_if_requested(e, this.addr(), flags, ARGUMENT);
    this
}

// Typed from 0052a8f0
pub fn imagespacemodifierinstance_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT: u32 = 0x20;
    e.call(0x0052_a040, &args![this]);
    component_delete_if_requested(e, this.addr(), flags, ARGUMENT);
    this
}

// Typed from 0053a550
pub fn tesland_query_cell_get_world_space(e: &mut Engine, this: Ptr) -> f32 {
    const F32_MINUS_2048: u32 = 0x0102_dcc4;
    let mut height = e.mem.f32(F32_MINUS_2048);
    let cell = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, this)
    );
    if cell != 0 {
        let world_space = e.call(0x0054_ddd0, &args![cell]).u32();
        if world_space != 0 {
            height = e.call(0x009a_1260, &args![world_space]).f32();
        }
    }
    height
}

// Typed from 0053e260
pub fn tesland_get_p_loaded_data(e: &mut Engine, this: Ptr, quadrant: i32, vertex: i32) -> u8 {
    const P_LOADED_DATA: u32 = 0x28;
    const PP_NORMALS_SET: u32 = 0x10;
    const STRIDE: u32 = 4;
    let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOADED_DATA).addr()));
    let set = Ptr::<()>::new(e.mem.u32(data.byte_add(PP_NORMALS_SET).addr()));
    let block = {
        let index = u32::from_ne_bytes(quadrant.to_ne_bytes());
        e.mem
            .u32(set.addr().wrapping_add(index.wrapping_mul(STRIDE)))
    };
    e.mem
        .u8(block.wrapping_add(u32::from_ne_bytes(vertex.to_ne_bytes())))
}

// Typed from 0053f120
pub fn tesland_query_node_first_geometry(e: &mut Engine, this: Ptr, info: Ptr) -> Ptr {
    const P_LOADED_DATA: u32 = 0x28;
    const QUADRANT: u32 = 0x18;
    const STRIDE: u32 = 4;
    let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOADED_DATA).addr()));
    if data.is_null() {
        return Ptr::<()>::NULL;
    }
    let meshes = Ptr::<()>::new(e.mem.u32(data.addr()));
    if meshes.is_null() {
        return Ptr::<()>::NULL;
    }
    let quadrant = u32::from_ne_bytes(e.mem.i32(info.byte_add(QUADRANT).addr()).to_ne_bytes());
    let node = e
        .mem
        .u32(meshes.addr().wrapping_add(quadrant.wrapping_mul(STRIDE)));
    if node == 0 {
        return Ptr::<()>::NULL;
    }
    e.call(0x0045_bc00, &args![node, 0u32]).ptr::<()>()
}

// Typed from 00540540
pub fn tesland_get_offset(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const FIELD_AC: u32 = 0xac;
    const STRIDE: u32 = 4;
    let table = e.mem.u32(this.addr() + FIELD_AC);
    let slot = table.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE));
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, slot)
    )
}

// Typed from 00540570
pub fn tesland_get_offset_2(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const FIELD_B0: u32 = 0xb0;
    const STRIDE: u32 = 4;
    let table = e.mem.u32(this.addr() + FIELD_B0);
    let slot = table.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE));
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, slot)
    )
}

// Typed from 00541b00
pub fn tesobjectcell_clear(e: &mut Engine, this: Ptr) {
    const EXTRA_DATA_OFFSET: u32 = 0x28;
    const P_CELL_DATA: u32 = 0x48;
    const I_LIGHTING_TEMPLATE_INHERITANCE_FLAGS: u32 = 0xdc;
    e.call(0x0041_20b0, &args![this.byte_add(EXTRA_DATA_OFFSET)]);
    let _ = component_is_interior(e, this);
    let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CELL_DATA).addr()));
    e.call(0x0040_1030, &args![data]);
    e.mem
        .set_u32(this.byte_add(P_CELL_DATA).addr(), (Ptr::<()>::NULL).addr());
    e.call(0x0055_8b60, &args![this, 0u32]);
    e.mem.set_u32(
        this.byte_add(I_LIGHTING_TEMPLATE_INHERITANCE_FLAGS).addr(),
        0,
    );
}

// Typed from 005444c0
pub fn tesobjectcell_query_world_space_flag_80000(e: &mut Engine, this: Ptr) -> u8 {
    const MASK: u32 = 0x0008_0000;
    if component_is_interior(e, this) {
        u8::from(
            ((engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_ddc0,
                engine_core::typed::leaf::word_at_8(e, this)
            )) & MASK)
                != 0,
        )
    } else {
        let world = component_world_space(e, this);
        if world.is_null() {
            0
        } else {
            e.call(0x0058_6230, &args![world]).u8()
        }
    }
}

// Typed from 00544520
pub fn tesobjectcell_query_world_space_flag_4_c_2(e: &mut Engine, this: Ptr) -> u8 {
    const C_CELL_FLAGS: u32 = 0x24;
    const MASK: u8 = 4;
    let mut flag = (e.mem.u8(this.byte_add(C_CELL_FLAGS).addr()) & MASK) != 0;
    if component_is_interior(e, this) {
        flag = !flag;
    }
    if flag {
        return 1;
    }
    let world = component_world_space(e, this);
    if world.is_null() {
        0
    } else {
        e.call(0x0058_6210, &args![world]).u8()
    }
}

// Typed from 00544600
pub fn tesobjectcell_query_p_cell_data(e: &mut Engine, this: Ptr) -> Ptr {
    const P_CELL_DATA: u32 = 0x48;
    if component_is_interior(e, this) {
        Ptr::<()>::new(e.mem.u32(this.byte_add(P_CELL_DATA).addr()))
    } else {
        Ptr::<()>::NULL
    }
}

// Typed from 00544c90
pub fn tes_object_cell_set_data_coord(e: &mut Engine, this: Ptr, x: i32, y: i32) {
    const I_CELL_Y: u32 = 4;
    if component_is_interior(e, this) {
        return;
    }
    let data = e.call(0x0054_45d0, &args![this]).ptr::<()>();
    if !data.is_null() {
        e.mem.set_i32(data.addr(), x);
        e.mem.set_i32(data.byte_add(I_CELL_Y).addr(), y);
    }
}

// Typed from 00545b30
pub fn tesobjectcell_query_node_allocate(e: &mut Engine, this: Ptr) -> Ptr {
    const SP_PORTAL_GRAPH: u32 = 0xd4;
    const ARGUMENT: u32 = 0x78;
    let slot = this.byte_add(SP_PORTAL_GRAPH);
    if component_slot_get(e, slot).is_null() {
        if component_is_interior(e, this) {
            let block = e.call(0x00aa_13e0, &args![ARGUMENT]).ptr::<()>();
            let graph = if block.is_null() {
                Ptr::<()>::NULL
            } else {
                e.call(0x00c5_a9d0, &args![block]).ptr::<()>()
            };
            component_slot_assign(e, slot, graph);
        } else {
            let world = component_world_space(e, this);
            let graph = e.call(0x0058_31d0, &args![world]).ptr::<()>();
            component_slot_assign(e, slot, graph);
        }
    }
    component_slot_get(e, slot)
}

// Typed from 00545c10
pub fn tesobjectcell_call_member_global_table_entry(e: &mut Engine, this: Ptr) {
    const SP_PORTAL_GRAPH: u32 = 0xd4;
    let slot = this.byte_add(SP_PORTAL_GRAPH);
    if component_slot_get(e, slot).is_null() {
        return;
    }
    if component_is_interior(e, this) {
        let entry = e.call(0x0045_0b80, &args![0u32]).ptr::<()>();
        let current = e.call(0x0045_4b30, &args![entry]).u32();
        if current == component_slot_get(e, slot).addr() {
            let entry = e.call(0x0045_0b80, &args![0u32]).ptr::<()>();
            e.call(0x00b5_ddf0, &args![entry, 0u32]);
        }
    }
    component_slot_assign(e, slot, Ptr::<()>::NULL);
    if !component_world_space(e, this).is_null() {
        let world = component_world_space(e, this);
        e.call(0x0058_3270, &args![world]);
    }
}

// Typed from 00546910
pub fn tesobjectcell_call_member_offset(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD_4C: u32 = 0x4c;
    component_slot_assign(e, this.byte_add(FIELD_4C), value);
}

// Typed from 00546a40
pub fn tes_object_cell_get_owner(e: &mut Engine, this: Ptr) -> u32 {
    let list = e.call(0x0046_10d0, &args![this]).ptr::<()>();
    let mut owner = e.call(0x0041_8660, &args![list]).u32();
    if owner == 0 {
        let candidate = e.call(0x0054_6c20, &args![this]).u32();
        if (candidate != 0) && (candidate != e.call(0x0054_6a90, &args![]).u32()) {
            owner = e.call(0x0096_11e0, &args![candidate]).u32();
        }
    }
    owner
}

// Typed from 00546c20
pub fn tesobjectcell_query_cell_extra_data_list(e: &mut Engine, this: Ptr) -> u32 {
    let list = e.call(0x0046_10d0, &args![this]).ptr::<()>();
    let mut result = e.call(0x0042_1c30, &args![list]).u32();
    if (result == 0) && (!component_world_space(e, this).is_null()) {
        let world = component_world_space(e, this);
        result = e.call(0x0045_8400, &args![world]).u32();
    }
    result
}

// Typed from 00546ca0
pub fn tesobjectcell_test_actor_base_get_faction_rank(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
) -> bool {
    const SLOT: u32 = 0x218;
    const RTTI_OWNER_CHARACTER: u32 = 0x0118_3a1c;
    const RTTI_OWNER_FACTION: u32 = 0x0118_4704;
    const RTTI_OWNER_SOURCE_FORM: u32 = 0x0118_3108;
    const ACTOR_SINGLETON_POINTER: u32 = 0x011d_ea3c;
    const FIELD_30: u32 = 0x30;
    let owner = Ptr::<()>::new(e.call(0x0054_6a40, &args![this]).u32());
    if owner.is_null() {
        return false;
    }
    if !e.vcall(actor.addr(), SLOT, &args![]).bool() {
        return false;
    }
    let character = component_dynamic_cast(e, owner, RTTI_OWNER_CHARACTER);
    if !character.is_null() {
        let form = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, actor)
        );
        return character.addr() == form;
    }
    let faction = component_dynamic_cast(e, owner, RTTI_OWNER_FACTION);
    if faction.is_null() {
        return false;
    }
    let rank = e.call(0x0054_6ac0, &args![this]).i32();
    let form = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, actor)
    ));
    let base = component_cast_from(e, form, RTTI_OWNER_SOURCE_FORM, RTTI_OWNER_CHARACTER);
    let singleton = e.mem.u32(ACTOR_SINGLETON_POINTER);
    let actor_rank = e
        .call(
            0x0047_d680,
            &args![base.byte_add(FIELD_30), faction, actor.addr() == singleton],
        )
        .i32();
    actor_rank >= rank
}

// Typed from 00546da0
pub fn tesobjectcell_test_actor_base_get_faction_rank_2(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
) -> bool {
    const SLOT: u32 = 0x304;
    const SLOT_2: u32 = 0x218;
    const RTTI_OWNER_CHARACTER: u32 = 0x0118_3a1c;
    const RTTI_OWNER_FACTION: u32 = 0x0118_4704;
    const RTTI_OWNER_SOURCE_FORM: u32 = 0x0118_3108;
    const ACTOR_SINGLETON_POINTER: u32 = 0x011d_ea3c;
    const FIELD_30: u32 = 0x30;
    if e.vcall(actor.addr(), SLOT, &args![]).bool() {
        return false;
    }
    let owner = Ptr::<()>::new(e.call(0x0054_6a40, &args![this]).u32());
    if owner.is_null() || e.call(0x0054_43e0, &args![this]).bool() {
        return false;
    }
    if (e.call(0x0054_6aa0, &args![this]).u32() != 0)
        || (!e.vcall(actor.addr(), SLOT_2, &args![]).bool())
    {
        return false;
    }
    let character = component_dynamic_cast(e, owner, RTTI_OWNER_CHARACTER);
    if !character.is_null() {
        let form = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, actor)
        );
        return character.addr() != form;
    }
    let faction = component_dynamic_cast(e, owner, RTTI_OWNER_FACTION);
    if faction.is_null() {
        return false;
    }
    let rank = e.call(0x0054_6ac0, &args![this]).i32();
    let form = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, actor)
    ));
    let base = component_cast_from(e, form, RTTI_OWNER_SOURCE_FORM, RTTI_OWNER_CHARACTER);
    let singleton = e.mem.u32(ACTOR_SINGLETON_POINTER);
    let actor_rank = e
        .call(
            0x0047_d680,
            &args![base.byte_add(FIELD_30), faction, actor.addr() == singleton],
        )
        .i32();
    actor_rank < rank
}

// Typed from 00546ee0
pub fn tesobjectcell_test_actor_base_get_faction_rank_3(
    e: &mut Engine,
    this: Ptr,
    form: Ptr,
) -> bool {
    const RTTI_OWNER_CHARACTER: u32 = 0x0118_3a1c;
    const RTTI_OWNER_FACTION: u32 = 0x0118_4704;
    const RTTI_OWNER_SOURCE_ARGUMENT: u32 = 0x0118_46e8;
    const FIELD_30: u32 = 0x30;
    let owner = Ptr::<()>::new(e.call(0x0054_6a40, &args![this]).u32());
    if owner.is_null() {
        return false;
    }
    let character = component_dynamic_cast(e, owner, RTTI_OWNER_CHARACTER);
    if !character.is_null() {
        return character.addr() == form.addr();
    }
    let faction = component_dynamic_cast(e, owner, RTTI_OWNER_FACTION);
    if faction.is_null() {
        return false;
    }
    let rank = e.call(0x0054_6ac0, &args![this]).i32();
    let base = component_cast_from(e, form, RTTI_OWNER_SOURCE_ARGUMENT, RTTI_OWNER_CHARACTER);
    if base.is_null() {
        return false;
    }
    let form_rank = e
        .call(0x0047_d680, &args![base.byte_add(FIELD_30), faction, false])
        .i32();
    form_rank >= rank
}

// Typed from 005470a0
pub fn tes_object_cell_set_land(e: &mut Engine, this: Ptr, land: Ptr) {
    const P_CELL_LAND: u32 = 0x4c;
    const SLOT: u32 = 0x10;
    if component_is_interior(e, this) {
        return;
    }
    let old = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CELL_LAND).addr()));
    if old.addr() == land.addr() {
        return;
    }
    if !old.is_null() {
        e.vcall(old.addr(), SLOT, &args![1u32]);
    }
    e.mem
        .set_u32(this.byte_add(P_CELL_LAND).addr(), land.addr());
}

// Typed from 00547110
pub fn tes_object_cell_get_region_list(e: &mut Engine, this: Ptr, create: bool) -> Ptr {
    const EXTRA_DATA_OFFSET: u32 = 0x28;
    const ARGUMENT: u32 = 0x10;
    if component_is_interior(e, this) {
        return Ptr::<()>::NULL;
    }
    let list = this.byte_add(EXTRA_DATA_OFFSET);
    let mut regions = e.call(0x0041_bce0, &args![list]).ptr::<()>();
    if regions.is_null() && create {
        let block = e.call(0x0040_1000, &args![ARGUMENT]).ptr::<()>();
        regions = if block.is_null() {
            Ptr::<()>::NULL
        } else {
            e.call(0x004f_6320, &args![block, 0u32]).ptr::<()>()
        };
        e.call(0x0041_bbd0, &args![list, regions]);
    }
    regions
}

// Typed from 00547440
pub fn tesobjectcell_update_world_space_water_height(e: &mut Engine, this: Ptr, height: f32) {
    const WATER_HEIGHT_TOLERANCE: u32 = 0x0101_7d00;
    const DEFAULT_WATER_HEIGHT: u32 = 0x0101_6970;
    const F_WATER_HEIGHT: u32 = 0x50;
    let world = component_world_space(e, this);
    if !world.is_null() {
        let default_height = e.call(0x0045_36e0, &args![world]).f32();
        let tolerance = e.mem.f32(WATER_HEIGHT_TOLERANCE);
        if e.call(0x0040_eb10, &args![default_height, height, tolerance])
            .bool()
        {
            let unset = e.mem.f32(DEFAULT_WATER_HEIGHT);
            e.mem.set_f32(this.byte_add(F_WATER_HEIGHT).addr(), unset);
            return;
        }
    }
    e.mem.set_f32(this.byte_add(F_WATER_HEIGHT).addr(), height);
}

// Typed from 005475b0
pub fn tesobjectcell_query_cell_flag_80(e: &mut Engine, this: Ptr) -> u32 {
    if component_is_interior(e, this) {
        if !e.call(0x0045_4b10, &args![this]).bool() {
            return 0;
        }
        let list = e.call(0x0046_10d0, &args![this]).ptr::<()>();
        e.call(0x0041_c260, &args![list]).u32()
    } else {
        let world = component_world_space(e, this);
        e.call(0x0058_5fe0, &args![world]).u32()
    }
}

// Typed from 00547610
pub fn tesobjectcell_query_cell_extra_data_list_2(e: &mut Engine, this: Ptr) -> u32 {
    if component_is_interior(e, this) {
        let list = e.call(0x0046_10d0, &args![this]).ptr::<()>();
        e.call(0x0041_c460, &args![list]).u32()
    } else {
        0
    }
}

// Typed from 00547650
pub fn extra_data_list_query_extra_list_get_cell_form(e: &mut Engine, this: Ptr) -> u32 {
    let list = component_extra_list_2(e, this);
    e.call(0x0041_c360, &args![list]).u32()
}

// Typed from 00547680
pub fn tesobjectcell_query_world_space_get_cell_form(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT: u32 = 0x160;
    const RTTI_TES_FORM: u32 = 0x0118_3028;
    const RTTI_CELL_FORM_TARGET: u32 = 0x0118_4154;
    const ARGUMENT_2: u32 = 0x161;
    let mut found = Ptr::<()>::new(e.call(0x0054_7650, &args![this]).u32());
    if (found.is_null() && (!component_is_interior(e, this)))
        && (!component_world_space(e, this).is_null())
    {
        let world = component_world_space(e, this);
        found = e.call(0x0058_6020, &args![world]).ptr::<()>();
    }
    if (found.is_null() && component_is_interior(e, this))
        && (!e.call(0x0045_4b10, &args![this]).bool())
    {
        let form = e.call(0x0048_39c0, &args![ARGUMENT]).ptr::<()>();
        return component_dynamic_cast_2(e, form, RTTI_TES_FORM, RTTI_CELL_FORM_TARGET);
    }
    if found.is_null() {
        let form = e.call(0x0048_39c0, &args![ARGUMENT_2]).ptr::<()>();
        found = component_dynamic_cast_2(e, form, RTTI_TES_FORM, RTTI_CELL_FORM_TARGET);
    }
    found
}

// Typed from 00547750
pub fn tesobjectcell_invoke_extra_list_set_cell_form(e: &mut Engine, this: Ptr, value: u32) {
    let list = component_extra_list_2(e, this);
    e.call(0x0041_c290, &args![list, value]);
}

// Typed from 00547770
pub fn tes_object_cell_get_water_type(e: &mut Engine, this: Ptr) -> Ptr {
    const DEFAULT_WATER_TYPE: u32 = 0x011c_a53c;
    let list = component_extra_list_2(e, this);
    let mut water = e.call(0x0041_e130, &args![list]).ptr::<()>();
    if water.is_null() {
        let world = component_world_space(e, this);
        if !world.is_null() {
            water = e.call(0x0058_6070, &args![world]).ptr::<()>();
        }
    }
    if water.is_null() {
        water = Ptr::<()>::new(e.mem.u32(DEFAULT_WATER_TYPE));
    }
    if ((!water.is_null()) && e.call(0x0040_13e0, &args![this]).bool())
        && (!e.call(0x004f_b070, &args![water]).ptr::<()>().is_null())
    {
        water = e.call(0x004f_b070, &args![water]).ptr::<()>();
    }
    water
}

// Typed from 005477f0
pub fn tesobjectcell_query_extra_list_get_canopy_mask(
    e: &mut Engine,
    this: Ptr,
    texture_out: Ptr,
    rect_out: Ptr,
) -> u32 {
    if component_is_interior(e, this) {
        return 0;
    }
    let list = component_extra_list_2(e, this);
    e.call(0x0041_c580, &args![list, texture_out, rect_out])
        .u32()
}

// Typed from 005497a0
pub fn tesobjectcell_query_argument(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT: u32 = 4;
    Ptr::<()>::new(component_child_node(e, this, ARGUMENT))
}

// Typed from 0054a050
pub fn tesobjectcell_query(e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::<()>::new(component_child_node(e, this, 0))
}

// Typed from 0054aa60
pub fn tesobjectcell_query_argument_2(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT: u32 = 3;
    Ptr::<()>::new(component_child_node(e, this, ARGUMENT))
}

// Typed from 0054af40
pub fn tesobjectcell_invoke_cell_reference_list(e: &mut Engine, this: Ptr, flag: u8) {
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    component_lock_enter(e, this);
    let list = e.call(0x0096_04f0, &args![this]).u32();
    e.call(0x0096_e150, &args![PROCESS_LISTS, list, u32::from(flag)]);
    component_lock_leave(e, this);
}

// Typed from 0054af80
pub fn tesobjectcell_invoke_cell_reference_list_2(e: &mut Engine, this: Ptr) {
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    component_lock_enter(e, this);
    let list = e.call(0x0096_04f0, &args![this]).u32();
    e.call(0x0096_dcb0, &args![PROCESS_LISTS, list]);
    component_lock_leave(e, this);
}

// Typed from 0054cee0
pub fn tes_object_cell_get_first_refr(e: &mut Engine, this: Ptr) -> Ptr {
    component_lock_enter(e, this);
    let head = component_first_node(e, this);
    let first = component_node_item_2(e, head);
    component_lock_leave(e, this);
    first
}

// Typed from 00558e20
pub fn tesobjectcell_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0055_9020, &args![this]);
    component_free_if_requested(e, this, flags);
    this
}

// Typed from 00558e50
pub fn tesobjectcell_destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0055_91d0, &args![this]);
    component_free_if_requested(e, this, flags);
    this
}

// Typed from 00558eb0
pub fn tesobjectcell_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const NI_T_MAP_BASE_REFERENCE_NODE_VTABLE: u32 = 0x0102_f358;
    component_construct_map_base(e, this, NI_T_MAP_BASE_REFERENCE_NODE_VTABLE, hash_size);
    this
}

// Typed from 00558f20
pub fn tesobjectcell_destruct_3(e: &mut Engine, this: Ptr) {
    const NI_T_MAP_REFERENCE_NODE_VTABLE: u32 = 0x0102_f2f8;
    {
        e.mem.set_u32(this.addr(), NI_T_MAP_REFERENCE_NODE_VTABLE);
        e.call(0x0043_8af0, &args![this]);
        e.call(0x0055_8f80, &args![this]);
    };
}

// Typed from 00558fb0
pub fn tesobjectcell_construct_2(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const NI_T_MAP_BASE_FORM_REFERENCE_VTABLE: u32 = 0x0102_f378;
    component_construct_map_base(e, this, NI_T_MAP_BASE_FORM_REFERENCE_VTABLE, hash_size);
    this
}

// Typed from 00559020
pub fn tesobjectcell_destruct_4(e: &mut Engine, this: Ptr) {
    const NI_T_MAP_FORM_REFERENCE_VTABLE: u32 = 0x0102_f318;
    {
        e.mem.set_u32(this.addr(), NI_T_MAP_FORM_REFERENCE_VTABLE);
        e.call(0x0043_8af0, &args![this]);
        e.call(0x0055_9080, &args![this]);
    };
}

// Typed from 005590b0
pub fn tesobjectcell_construct_3(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const NI_T_MAP_BASE_MULTI_BOUND_VTABLE: u32 = 0x0102_f398;
    component_construct_map_base(e, this, NI_T_MAP_BASE_MULTI_BOUND_VTABLE, hash_size);
    this
}

// Typed from 005591d0
pub fn tesobjectcell_destruct_5(e: &mut Engine, this: Ptr) {
    const NI_T_MAP_MULTI_BOUND_VTABLE: u32 = 0x0102_f338;
    {
        e.mem.set_u32(this.addr(), NI_T_MAP_MULTI_BOUND_VTABLE);
        e.call(0x0043_8af0, &args![this]);
        e.call(0x0055_9230, &args![this]);
    };
}

// Typed from 00559870
pub fn tesobjectcell_destruct_6(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0055_8f80, &args![this]);
    component_free_if_requested(e, this, flags);
    this
}

// Typed from 005598a0
pub fn tesobjectcell_destruct_7(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0055_9080, &args![this]);
    component_free_if_requested(e, this, flags);
    this
}

// Typed from 005598d0
pub fn tesobjectcell_destruct_8(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0055_9230, &args![this]);
    component_free_if_requested(e, this, flags);
    this
}

// Typed from 00559940
pub fn ni_t_array_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0055_9460, &args![this]);
    component_free_if_requested(e, this, flags);
    this
}

// Typed from 00559970
pub fn tesobjectcell_destruct_9(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0054_22b0, &args![this]);
    component_free_if_requested(e, this, flags);
    this
}

// Typed from 005599a0
pub fn tesobjectcell_destruct_10(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0055_96a0, &args![this]);
    component_free_if_requested(e, this, flags);
    this
}

// Typed from 005599d0
pub fn tesobjectcell_destruct_11(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0055_96e0, &args![this]);
    component_free_if_requested(e, this, flags);
    this
}

// Typed from 00559cf0
pub fn tesobjectcell_destruct_12(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0055_9d90, &args![this]);
    component_free_if_requested(e, this, flags);
    this
}

// Typed from 00559d20
pub fn tesobjectcell_construct_4(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const NI_T_MAP_BASE_REFERENCE_REFERENCE_VTABLE: u32 = 0x0102_f428;
    component_construct_map_base(e, this, NI_T_MAP_BASE_REFERENCE_REFERENCE_VTABLE, hash_size);
    this
}

// Typed from 00559d90
pub fn tesobjectcell_destruct_13(e: &mut Engine, this: Ptr) {
    const NI_T_MAP_REFERENCE_REFERENCE_VTABLE: u32 = 0x0102_f408;
    {
        e.mem
            .set_u32(this.addr(), NI_T_MAP_REFERENCE_REFERENCE_VTABLE);
        e.call(0x0043_8af0, &args![this]);
        e.call(0x0055_9df0, &args![this]);
    };
}

// Typed from 00559e20
pub fn tesobjectcell_destruct_14(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0055_9df0, &args![this]);
    component_free_if_requested(e, this, flags);
    this
}

// Typed from 00559e80
pub fn tesobjectcell_destruct_15(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0055_9f90, &args![this]);
    component_free_if_requested(e, this, flags);
    this
}

// Typed from 00559eb0
pub fn tesobjectcell_construct_5(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const NI_T_MAP_BASE_QUEUED_ATTACH_VTABLE: u32 = 0x0102_f468;
    component_construct_map_base(e, this, NI_T_MAP_BASE_QUEUED_ATTACH_VTABLE, hash_size);
    this
}

// Typed from 0055a130
pub fn tesobjectcell_destruct_16(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0055_9ff0, &args![this]);
    component_free_if_requested(e, this, flags);
    this
}

// Typed from 0055a3b0
pub fn tesobjectrefr_query_in_order(e: &mut Engine, this: Ptr) -> u32 {
    let extra = component_extra_list(e, this.addr());
    e.call(0x0041_8220, &args![extra]).u32()
}

// Typed from 0055ad20
pub fn tes_object_refr_clear_data(e: &mut Engine, this: Ptr) {
    const GLOBAL_LOADING_OBJECT: u32 = 0x011d_df38;
    const EXTRA_OFFSET: u32 = 0x44;
    const SLOT: u32 = 0x1d0;
    const ARGUMENT: u32 = 0x5b;
    const SLOT_2: u32 = 0x1cc;
    let me = this.addr();
    let loading_object = e.mem.u32(GLOBAL_LOADING_OBJECT);
    if (loading_object == 0) || (!e.call(0x0041_21b0, &args![loading_object]).bool()) {
        e.call(0x0056_b0b0, &args![this]);
    }
    e.call(0x0057_2a50, &args![this, 0u32]);
    let cell = e.call(0x0041_d460, &args![me + EXTRA_OFFSET]).u32();
    let loading = e.call(0x0041_21b0, &args![loading_object]).bool();
    let mut extra = 0u32;
    if e.vcall(me, SLOT, &args![]).u32() != 0 {
        let list = component_extra_list(e, me);
        extra = e.call(0x0041_0220, &args![list, ARGUMENT]).u32();
        if extra != 0 {
            let list = component_extra_list(e, me);
            e.call(0x0041_0020, &args![list, extra, 0u32]);
        }
    }
    e.call(0x0057_b520, &args![this, 0u32]);
    if loading {
        e.call(0x0040_fcb0, &args![me + EXTRA_OFFSET, 1u32]);
    } else {
        e.call(0x0040_fae0, &args![me + EXTRA_OFFSET, 1u32]);
    }
    if extra != 0 {
        let list = component_extra_list(e, me);
        e.call(0x0040_ff60, &args![list, extra]);
    }
    if cell != 0 {
        e.call(0x0041_d390, &args![me + EXTRA_OFFSET, cell]);
    }
    let loading_object = e.mem.u32(GLOBAL_LOADING_OBJECT);
    if !e.call(0x0041_21b0, &args![loading_object]).bool() {
        e.vcall(me, SLOT_2, &args![0u32, 1u32]);
    }
    if extra != 0 {
        let list = component_extra_list(e, me);
        e.call(0x0041_0020, &args![list, extra, 1u32]);
    }
}

// Typed from 0055d3b0
pub fn tesobjectrefr_test_in_order(e: &mut Engine, this: Ptr, form: Ptr) -> bool {
    let list = component_extra_list(e, this.addr());
    let original = e.call(0x0042_16f0, &args![list]).u32();
    let list = component_extra_list(e, this.addr());
    let template = e.call(0x0042_1720, &args![list]).u32();
    let base = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, this)
    );
    ((base == form.addr()) || (original == form.addr())) || (template == form.addr())
}

// Typed from 0055f880
pub fn tesobjectrefr_query_in_order_2(e: &mut Engine, this: Ptr) -> u16 {
    let manager = component_manager_of_reference(e, this.addr());
    0u16.wrapping_add(e.call(0x0055_fdb0, &args![Ptr::<()>::new(manager)]).u16())
}

// Typed from 0055f900
pub fn tesobjectrefr_invoke_minus_one_float(e: &mut Engine, this: Ptr) {
    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
    let manager = component_manager_of_reference(e, this.addr());
    let marker = e.mem.f32(MINUS_ONE_FLOAT);
    e.call(0x0055_fe70, &args![Ptr::<()>::new(manager), marker]);
}

// Typed from 00563650
pub fn tes_object_refr_save_animation(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
    let me = this.addr();
    let mut manager = 0u32;
    let obj3d = component_loaded_3d(e, me);
    if (obj3d != 0) && (component_controller_of(e, obj3d) != 0) {
        let controller = component_controller_of(e, obj3d);
        manager = component_manager_of(e, controller);
    }
    let list = component_extra_list(e, me);
    let last = e.call(0x0042_28f0, &args![list]).u32();
    e.call(0x0086_5e70, &args![buffer, last, 0u32]);
    let marker = e.mem.f32(MINUS_ONE_FLOAT);
    e.call(0x0056_3f30, &args![manager, buffer, marker]);
}

// Typed from 00569160
pub fn tes_object_refr_get_lock(e: &mut Engine, this: Ptr) -> u32 {
    let mut lock = e.call(0x0056_9140, &args![this.addr()]).u32();
    if lock == 0 {
        let link = e.call(0x0056_8e50, &args![this]).u32();
        if (link != 0)
            && ((engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, link)
            )) != 0)
        {
            let door = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, link)
            );
            lock = e.call(0x0056_9140, &args![door]).u32();
        }
    }
    lock
}

// Typed from 0056e2d0
pub fn bhk_simple_shape_phantom_bhk_simple_shape_phantom(
    e: &mut Engine,
    this: Ptr,
    cinfo: Ptr,
) -> Ptr {
    const VTABLE_BHK_SIMPLE_SHAPE_PHANTOM: u32 = 0x0103_05dc;
    const COUNT_BHK_SIMPLE_SHAPE_PHANTOM: u32 = 0x0126_822c;
    e.call(0x0056_e370, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE_BHK_SIMPLE_SHAPE_PHANTOM);
    e.call(0x00c9_f050, &args![this, cinfo]);
    component_bump_counter(e, COUNT_BHK_SIMPLE_SHAPE_PHANTOM);
    e.call(0x0056_e350, &args![this]);
    this
}

// Typed from 0056e370
pub fn tesobjectrefr_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_BHK_SHAPE_PHANTOM: u32 = 0x0103_06b4;
    const COUNT_BHK_SHAPE_PHANTOM: u32 = 0x0126_8208;
    e.call(0x0056_e3e0, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE_BHK_SHAPE_PHANTOM);
    component_bump_counter(e, COUNT_BHK_SHAPE_PHANTOM);
    e.call(0x0056_e350, &args![this]);
    this
}

// Typed from 0056e3e0
pub fn tesobjectrefr_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_BHK_PHANTOM: u32 = 0x0103_078c;
    const COUNT_BHK_PHANTOM: u32 = 0x0126_8238;
    e.call(0x0056_d440, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE_BHK_PHANTOM);
    component_bump_counter(e, COUNT_BHK_PHANTOM);
    this
}

// Typed from 0056e420
pub fn bhk_phantom_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT_2: u32 = 0x18;
    {
        e.call(0x00c9_f3b0, &args![this]);
        component_release_if_requested(e, this, flags, ARGUMENT_2);
        this
    }
}

// Typed from 0056e460
pub fn bhk_shape_phantom_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT_2: u32 = 0x18;
    {
        e.call(0x00c9_eb30, &args![this]);
        component_release_if_requested(e, this, flags, ARGUMENT_2);
        this
    }
}

// Typed from 0056e4b0
pub fn bhk_simple_shape_phantom_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT_2: u32 = 0x18;
    {
        e.call(0x00c9_eec0, &args![this]);
        component_release_if_requested(e, this, flags, ARGUMENT_2);
        this
    }
}

// Typed from 0056e550
pub fn bhk_aabb_phantom_bhk_aabb_phantom(e: &mut Engine, this: Ptr, cinfo: Ptr) -> Ptr {
    const VTABLE_BHK_AABB_PHANTOM: u32 = 0x0103_0864;
    const COUNT_BHK_AABB_PHANTOM: u32 = 0x0126_8244;
    e.call(0x0056_e3e0, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE_BHK_AABB_PHANTOM);
    e.call(0x00c9_f890, &args![this, cinfo]);
    component_bump_counter(e, COUNT_BHK_AABB_PHANTOM);
    e.call(0x0056_e350, &args![this]);
    this
}

// Typed from 0056e5e0
pub fn bhk_aabb_phantom_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT_2: u32 = 0x18;
    {
        e.call(0x00c9_f530, &args![this]);
        component_release_if_requested(e, this, flags, ARGUMENT_2);
        this
    }
}

// Typed from 0056e610
pub fn bhk_box_shape_bhk_box_shape(e: &mut Engine, this: Ptr, half_extents: Ptr) -> Ptr {
    const VTABLE_BHK_BOX_SHAPE: u32 = 0x0103_093c;
    const COUNT_BHK_BOX_SHAPE: u32 = 0x0126_825c;
    e.call(0x0056_e690, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE_BHK_BOX_SHAPE);
    component_bump_counter(e, COUNT_BHK_BOX_SHAPE);
    e.call(0x0056_e810, &args![this, half_extents]);
    this
}

// Typed from 0056e740
pub fn bhk_shape_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT_2: u32 = 0x14;
    {
        e.call(0x00c8_4c50, &args![this]);
        component_release_if_requested(e, this, flags, ARGUMENT_2);
        this
    }
}

// Typed from 0056e780
pub fn bhk_sphere_rep_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT_2: u32 = 0x14;
    {
        e.call(0x00ca_0540, &args![this]);
        component_release_if_requested(e, this, flags, ARGUMENT_2);
        this
    }
}

// Typed from 0056e7c0
pub fn bhk_convex_shape_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT_2: u32 = 0x14;
    {
        e.call(0x00c9_fb00, &args![this]);
        component_release_if_requested(e, this, flags, ARGUMENT_2);
        this
    }
}

// Typed from 0056e920
pub fn bhk_box_shape_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT_2: u32 = 0x14;
    {
        e.call(0x00c9_fd70, &args![this]);
        component_release_if_requested(e, this, flags, ARGUMENT_2);
        this
    }
}

// Typed from 0056e950
pub fn bhk_sphere_shape_bhk_sphere_shape(
    e: &mut Engine,
    this: Ptr,
    radius: f32,
    convert: u8,
) -> Ptr {
    const VTABLE_BHK_SPHERE_SHAPE: u32 = 0x0103_0cdc;
    const COUNT_BHK_SPHERE_SHAPE: u32 = 0x0126_8280;
    e.call(0x0056_e690, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE_BHK_SPHERE_SHAPE);
    component_bump_counter(e, COUNT_BHK_SPHERE_SHAPE);
    let radius = if convert != 0 {
        e.call(0x004a_3e90, &args![radius]).f32()
    } else {
        radius
    };
    e.call(0x0056_ea00, &args![this, radius]);
    this
}

// Typed from 00572d10
pub fn tesobjectrefr_query_in_order_3(e: &mut Engine, this: Ptr) -> u8 {
    let extra = component_extra_list(e, this.addr());
    e.call(0x0041_b370, &args![extra]).u8()
}

// Typed from 00572e10
pub fn tesobjectrefr_invoke_in_order(e: &mut Engine, this: Ptr, reference: u32) {
    let extra = component_extra_list(e, this.addr());
    e.call(0x0041_b4b0, &args![extra, reference]);
}

// Typed from 00572e30
pub fn tes_object_refr_get_action_ref(e: &mut Engine, this: Ptr) -> u32 {
    let extra = component_extra_list(e, this.addr());
    e.call(0x0041_b520, &args![extra]).u32()
}

// Typed from 00572fc0
pub fn tes_object_refr_set_dismembered(
    e: &mut Engine,
    this: Ptr,
    limb: i32,
    arg_0c: u32,
    arg_10: u32,
    arg_14: u32,
    flag: u8,
) {
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 0x0002_0000;
    let me = this.addr();
    let extra = component_extra_list(e, me);
    let dismembered = e.call(0x0042_e820, &args![extra]).u32();
    if limb != (-1) {
        e.call(
            0x0043_0410,
            &args![
                dismembered,
                me,
                u32::from_ne_bytes(limb.to_ne_bytes()),
                u32::from(flag)
            ],
        );
    }
    e.call(0x0043_7730, &args![dismembered, arg_10]);
    e.call(0x0060_0ab0, &args![dismembered, arg_0c]);
    let chosen = if limb == (-1) {
        arg_14
    } else {
        u32::from_ne_bytes(limb.to_ne_bytes())
    };
    e.call(0x0098_4f60, &args![dismembered, chosen]);
    e.vcall(me, SLOT, &args![ARGUMENT]);
}

// Typed from 00573050
pub fn tesobjectrefr_invoke_in_order_2(e: &mut Engine, this: Ptr, limb: u32, flag: u8) {
    let extra = component_extra_list(e, this.addr());
    let dismembered = e.call(0x0042_e8c0, &args![extra]).u32();
    if dismembered != 0 {
        e.call(0x0043_05f0, &args![dismembered, limb, u32::from(flag)]);
    }
}

// Typed from 00573090
pub fn tes_object_refr_get_dismembered(e: &mut Engine, this: Ptr, limb: u32) -> bool {
    let extra = component_extra_list(e, this.addr());
    let dismembered = e.call(0x0042_e8c0, &args![extra]).u32();
    if dismembered == 0 {
        false
    } else {
        e.call(0x0043_03e0, &args![dismembered, limb]).bool()
    }
}

// Typed from 005730d0
pub fn tesobjectrefr_query_in_order_4(e: &mut Engine, this: Ptr) -> i32 {
    let extra = component_extra_list(e, this.addr());
    let dismembered = e.call(0x0042_e8c0, &args![extra]).u32();
    if dismembered != 0 {
        e.call(0x0044_edb0, &args![dismembered]).i32()
    } else {
        -1
    }
}

// Typed from 00573110
pub fn tes_object_refr_get_last_hit_limb(e: &mut Engine, this: Ptr) -> i32 {
    let extra = component_extra_list(e, this.addr());
    let dismembered = e.call(0x0042_e8c0, &args![extra]).u32();
    if dismembered != 0 {
        e.call(0x0096_11e0, &args![dismembered]).i32()
    } else {
        -1
    }
}

// Typed from 00575700
pub fn tesobjectrefr_angle(e: &mut Engine, this: Ptr, x: u32, y: u32, z: u32) {
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 2;
    let me = this.addr();
    e.mem.set_u32(me + FIELD_24, x);
    e.mem.set_u32(me + FIELD_28, y);
    e.mem.set_u32(me + FIELD_2C, z);
    if component_is_actor_2(e, me) {
        let angle = e.mem.f32(me + FIELD_2C);
        let clamped = e.call(0x004b_1480, &args![angle]).f32();
        e.mem.set_f32(me + FIELD_2C, clamped);
    }
    e.vcall(me, SLOT, &args![ARGUMENT]);
}

// Typed from 005757d0
pub fn z_angle(e: &mut Engine, this: Ptr, angle: f32) {
    const FIELD_2C: u32 = 0x2c;
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 2;
    let me = this.addr();
    e.mem.set_f32(me + FIELD_2C, angle);
    if component_is_actor_2(e, me) {
        let stored = e.mem.f32(me + FIELD_2C);
        let clamped = e.call(0x004b_1480, &args![stored]).f32();
        e.mem.set_f32(me + FIELD_2C, clamped);
    }
    e.vcall(me, SLOT, &args![ARGUMENT]);
}

// Typed from 00575ca0
pub fn tes_object_refr_get_space(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_40: u32 = 0x40;
    let me = this.addr();
    let cell = e.mem.u32(me + FIELD_40);
    if cell != 0 {
        let world = e.call(0x0054_ddd0, &args![cell]).u32();
        if world != 0 {
            world
        } else {
            e.mem.u32(me + FIELD_40)
        }
    } else {
        let list = component_extra_list(e, me);
        let persistent = e.call(0x0041_d460, &args![list]).u32();
        if persistent != 0 {
            e.call(0x0054_ddd0, &args![persistent]).u32()
        } else {
            0
        }
    }
}

// Typed from 00576070
pub fn tesobjectrefr_query_in_order_5(e: &mut Engine, this: Ptr) -> u8 {
    let me = this.addr();
    let mut result = 0u8;
    if e.call(0x0045_2370, &args![me]).bool() {
        let base = component_base_form(e, me);
        let destruction = e.call(0x0047_5400, &args![base]).u32();
        if destruction != 0 {
            result = u8::from(
                e.call(0x0057_6100, &args![Ptr::<()>::new(destruction)])
                    .bool(),
            );
        }
        if e.call(0x0057_60e0, &args![this]).bool() {
            result = u8::from(result == 0);
        }
    }
    result
}

// Typed from 00576260
pub fn tes_object_refr_get_inventory_item(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) -> u32 {
    let list = component_extra_list(e, this.addr());
    let changes = e.call(0x0041_8520, &args![list]).u32();
    if changes != 0 {
        e.call(0x004d_0650, &args![changes, first, second]).u32()
    } else {
        0
    }
}

// Typed from 00576680
pub fn tesobjectrefr_test_global_tes(e: &mut Engine, this: Ptr) -> bool {
    const GLOBAL_TES: u32 = 0x011d_ea10;
    const FIELD_64: u32 = 0x64;
    const FIELD_18: u32 = 0x18;
    const LIMIT: u32 = 0xe;
    let me = this.addr();
    let mut removed = false;
    let manager = e.mem.u32(GLOBAL_TES);
    e.call(0x0045_3860, &args![manager, 1u32]);
    let node = component_node_of(e, me);
    if node != 0 {
        e.call(0x0057_6760, &args![this]);
        e.call(0x00c6_9ee0, &args![node, 1u32, 0u32]);
        removed = true;
    }
    let loaded = e.mem.u32(me + FIELD_64);
    if loaded != 0 {
        e.call(0x0066_b0d0, &args![loaded + FIELD_18, 0u32]);
    }
    if ((component_base_form(e, me) != 0) && (component_base_form_type(e, me) == LIMIT))
        && (component_parent_cell(e, me) != 0)
    {
        let cell = component_parent_cell(e, me);
        let first = e.call(0x0045_43c0, &args![cell]).u32();
        let second = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0045_cd60,
            engine_core::typed::leaf::word_at_28(e, first)
        );
        e.call(0x0061_f890, &args![second, me, 1u32]);
    }
    e.call(0x0056_c880, &args![me, 1u32, 0u32]);
    e.call(0x0045_3860, &args![manager, 0u32]);
    removed
}

// Typed from 00577d50
pub fn tesobjectrefr_query_get_extra_list(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0xf;
    let mut result = 0u32;
    if e.call(0x0055_d310, &args![this]).u32() != 0 {
        let owner = e.call(0x004b_f220, &args![this]).u32();
        let block = e.call(0x0048_39c0, &args![ARGUMENT]).u32();
        if block != 0 {
            result = e.call(0x004c_8f30, &args![owner, block]).u32();
        }
        if e.call(0x0042_cde0, &args![owner]).bool() {
            let extra = e.call(0x005d_43c0, &args![this]).u32();
            e.call(0x0041_aeb0, &args![extra]);
        }
    }
    result
}

// Typed from 00578970
pub fn tes_object_refr_get_mobile_object_extra(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_C: u32 = 0xc;
    let mut result = 0u32;
    let extra = e.call(0x005d_43c0, &args![this]).u32();
    if e.call(0x0042_e110, &args![extra]).u32() != 0 {
        let extra = e.call(0x005d_43c0, &args![this]).u32();
        let talking = e.call(0x0042_e110, &args![extra]).u32();
        result = e.mem.u32(talking + FIELD_C);
    }
    result
}

// Typed from 005790f0
pub fn tesobjectrefr_update_extra_get_say_to(e: &mut Engine, form_id: u32, _unused_1: u32) {
    const SLOT: u32 = 0xf0;
    const FIELD_18: u32 = 0x18;
    let speaker = e.call(0x0048_39c0, &args![form_id]).u32();
    if speaker == 0 {
        return;
    }
    if !e.vcall(speaker, SLOT, &args![]).bool() {
        return;
    }
    let list = component_extra_list_of(e, speaker);
    let say_to = e.call(0x0042_ede0, &args![list]).u32();
    if say_to != 0 {
        e.mem.set_u8(say_to + FIELD_18, 1);
    }
}

// Typed from 00579160
pub fn tes_object_refr_update_sound_call_back(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 0x0004_0000;
    let me = this.addr();
    let list = component_extra_list_of(e, me);
    let say_to = e.call(0x0042_ede0, &args![list]).u32();
    if (say_to == 0) || (e.mem.u8(say_to + FIELD_18) == 0) {
        return;
    }
    let info = e.mem.u32(say_to + FIELD_C);
    if (info != 0) && (!e.call(0x0057_9200, &args![Ptr::<()>::new(info)]).bool()) {
        e.call(0x0061_f170, &args![info, 1u32, me]);
    }
    let script = e.mem.u32(say_to + FIELD_10);
    if script != 0 {
        let list = component_extra_list_of(e, me);
        e.call(0x005a_c750, &args![script, list, ARGUMENT]);
    }
    let list = component_extra_list_of(e, me);
    e.call(0x0042_edb0, &args![list]);
}

// Typed from 0057a370
pub fn tesobjectrefr_test_limit(e: &mut Engine, this: Ptr) -> bool {
    const LIMIT: u32 = 0x1c;
    let me = this.addr();
    if e.call(0x0043_7b90, &args![me]).bool() {
        return false;
    }
    !((component_base_form_type_2(e, me) == LIMIT) && e.call(0x0047_7ba0, &args![me]).bool())
}

// Typed from 0057ace0
pub fn tesobjectrefr_set_say_to_topic_info(e: &mut Engine, this: Ptr, info: u32) {
    const SLOT: u32 = 0x48;
    const CHANGE_FLAG_SAY_TO: u32 = 0x8000_0000;
    let me = this.addr();
    let list = component_extra_list_of(e, me);
    e.call(0x0042_ec70, &args![list, info]);
    e.vcall(me, SLOT, &args![CHANGE_FLAG_SAY_TO]);
}

// Typed from 0057ad20
pub fn tesobjectrefr_set_say_to_topic(e: &mut Engine, this: Ptr, topic: u32) {
    const SLOT: u32 = 0x48;
    const CHANGE_FLAG_SAY_TO: u32 = 0x8000_0000;
    let me = this.addr();
    let list = component_extra_list_of(e, me);
    e.call(0x0042_ee00, &args![list, topic]);
    e.vcall(me, SLOT, &args![CHANGE_FLAG_SAY_TO]);
}

// Typed from 0057ad60
pub fn tesobjectrefr_invoke_extra_set_say_to_other(e: &mut Engine, this: Ptr, value: u32) {
    const SLOT: u32 = 0x48;
    const CHANGE_FLAG_SAY_TO: u32 = 0x8000_0000;
    let me = this.addr();
    let list = component_extra_list_of(e, me);
    e.call(0x0042_eec0, &args![list, value]);
    e.vcall(me, SLOT, &args![CHANGE_FLAG_SAY_TO]);
}

// Typed from 0057b500
pub fn tesobjectrefr_test_in_order_2(e: &mut Engine, this: Ptr) -> bool {
    let list = component_extra_list_of(e, this.addr());
    e.call(0x0042_f2d0, &args![list]).bool()
}

// Typed from 0057bd40
pub fn tesobjectrefr_query_in_order_6(e: &mut Engine, this: Ptr) -> u32 {
    let list = component_extra_list_of(e, this.addr());
    e.call(0x0042_ed30, &args![list]).u32()
}

// Typed from 0057c370
pub fn tesobjectrefr_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0057_c3a0, &args![this]);
    component_free_if_flagged(e, this, flags);
    this
}

// Typed from 0057c4a0
pub fn bs_map_refr_bool_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0057_c780, &args![this]);
    component_free_if_flagged(e, this, flags);
    this
}

// Typed from 0057c4d0
pub fn ni_t_pointer_map_refr_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.call(0x0057_c8d0, &args![this]);
    component_free_if_flagged(e, this, flags);
    this
}

// Typed from 0057c500
pub fn ni_t_pointer_map_uint_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.call(0x0057_c9d0, &args![this]);
    component_free_if_flagged(e, this, flags);
    this
}

// Typed from 0057ca60
pub fn tesobjectrefr_destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x004b_05b0, &args![this]);
    component_free_if_flagged(e, this, flags);
    this
}

// Typed from 0057ca90
pub fn ni_t_map_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0057_c930, &args![this]);
    component_free_if_flagged(e, this, flags);
    this
}

// Typed from 005840b0
pub fn tesworldspace_invoke_offset(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_A: u32 = 0xa;
    const FIELD_C: u32 = 0xc;
    const FIELD_E: u32 = 0xe;
    component_swap_dword(e, this.addr());
    component_swap_dword(e, this.addr() + FIELD_4);
    component_swap_word(e, this.addr() + FIELD_8);
    component_swap_word(e, this.addr() + FIELD_A);
    component_swap_word(e, this.addr() + FIELD_C);
    component_swap_word(e, this.addr() + FIELD_E);
}

// Typed from 005858b0
pub fn tesworldspace_find_in_file_fast(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    const I_FILE_OFFSET: u32 = 0x14;
    const WORLD_SPACE_RECORD_TYPE: u32 = 0x0118_730c;
    let data = component_offset_data_of_file(e, this, file);
    if ((!file.is_null()) && e.call(0x0047_1c20, &args![file]).bool()) && (!data.is_null()) {
        let position = e.mem.u32(data.byte_add(I_FILE_OFFSET).addr());
        if (position != 0) && e.call(0x0047_23a0, &args![file, position]).bool() {
            let record_type = e.call(0x0047_2660, &args![file]).u32();
            if record_type == u32::from(e.mem.u8(WORLD_SPACE_RECORD_TYPE)) {
                let record_id = e.call(0x008d_8ac0, &args![file]).u32();
                let own_id = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0084_e3a0,
                    engine_core::typed::leaf::word_at_c(e, this)
                );
                return record_id == own_id;
            }
        }
    }
    false
}

// Typed from 00585e00
pub fn tes_world_space_un_load_cell(e: &mut Engine, this: Ptr, cell: Ptr) {
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const LOADER_STATE: u32 = 0x011c_3f2c;
    const GAME_LOADER: u32 = 0x011d_df38;
    const SLOT: u32 = 0x10;
    if cell.is_null() || (e.call(0x0054_ddd0, &args![cell]).ptr::<()>() != this) {
        return;
    }
    let file = component_form_get_file(e, cell.addr(), u32::MAX);
    if file.is_null() || e.call(0x0047_1c20, &args![file]).bool() {
        e.call(0x0055_08b0, &args![cell]);
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        e.call(0x008d_0370, &args![save_load, cell]);
        let cell_id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, cell)
        );
        let loader_state = e.mem.u32(LOADER_STATE);
        if !e.call(0x0046_9860, &args![loader_state, cell_id]).bool() {
            let loader = e.mem.u32(GAME_LOADER);
            e.call(0x0084_9730, &args![loader, cell, 0u32]);
        }
        e.call(0x0058_7760, &args![this, cell]);
        e.vcall(cell.addr(), SLOT, &args![1u32]);
    } else {
        e.call(0x0055_08b0, &args![cell]);
    }
}

// Typed from 00587550
pub fn tes_world_space_get_cell_from_world_coord(e: &mut Engine, this: Ptr, coords: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    let x = e.mem.f32(coords.addr());
    let cell_x = component_cell_coordinate(e, x);
    let y = e.mem.f32(coords.addr() + FIELD_4);
    let cell_y = component_cell_coordinate(e, y);
    e.call(0x0058_75a0, &args![this, cell_x, cell_y])
        .ptr::<()>()
}

// Typed from 00589030
pub fn tesworldspace_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0058_9130, &args![this]);
    component_delete_if_asked(e, this, flags)
}

// Typed from 00589060
pub fn tesworldspace_destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0058_9230, &args![this]);
    component_delete_if_asked(e, this, flags)
}

// Typed from 00589090
pub fn tesworldspace_destruct_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0058_9330, &args![this]);
    component_delete_if_asked(e, this, flags)
}

// Typed from 005890c0
pub fn ni_t_map_base_construct(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const LIST_MAP_BASE_VTABLE: u32 = 0x0103_200c;
    component_map_base_construct_2(e, this, buckets, LIST_MAP_BASE_VTABLE)
}

// Typed from 00589190
pub fn ni_t_map_base_destruct(e: &mut Engine, this: Ptr) {
    const LIST_MAP_BASE_VTABLE: u32 = 0x0103_200c;
    component_map_base_destroy(e, this, LIST_MAP_BASE_VTABLE);
}

// Typed from 005891c0
pub fn ni_t_map_base_construct_2(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const OFFSET_MAP_BASE_VTABLE: u32 = 0x0103_202c;
    component_map_base_construct_2(e, this, buckets, OFFSET_MAP_BASE_VTABLE)
}

// Typed from 00589290
pub fn ni_t_map_base_destruct_2(e: &mut Engine, this: Ptr) {
    const OFFSET_MAP_BASE_VTABLE: u32 = 0x0103_202c;
    component_map_base_destroy(e, this, OFFSET_MAP_BASE_VTABLE);
}

// Typed from 005892c0
pub fn ni_t_map_base_construct_3(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const CELL_MAP_BASE_VTABLE: u32 = 0x0103_204c;
    component_map_base_construct_2(e, this, buckets, CELL_MAP_BASE_VTABLE)
}

// Typed from 00589390
pub fn ni_t_map_base_destruct_3(e: &mut Engine, this: Ptr) {
    const CELL_MAP_BASE_VTABLE: u32 = 0x0103_204c;
    component_map_base_destroy(e, this, CELL_MAP_BASE_VTABLE);
}

// Typed from 005893c0
pub fn tesworldspace_destruct_4(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0058_9190, &args![this]);
    component_delete_if_asked(e, this, flags)
}

// Typed from 005893f0
pub fn tesworldspace_destruct_5(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0058_9290, &args![this]);
    component_delete_if_asked(e, this, flags)
}

// Typed from 00589420
pub fn tesworldspace_destruct_6(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0058_9390, &args![this]);
    component_delete_if_asked(e, this, flags)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0042_6720, tes_form_invoke_mask(Ptr, u32, u32, Ptr)),
        entry!(
            0x0042_67d0,
            tesobjectrefr_invoke_extra_remove_type(Ptr, u32, Ptr)
        ),
        entry!(
            0x0042_69c0,
            tesobjectrefr_invoke_extra_get_persistent_cell(Ptr, u32, Ptr)
        ),
        entry!(0x0043_5440, extradataobjects_construct(Ptr) -> Ptr),
        entry!(0x0043_5470, extradataobjects_destruct(Ptr, u32) -> Ptr),
        entry!(0x0043_5510, extradataobjects_construct_2(Ptr) -> Ptr),
        entry!(0x0043_5590, extradataobjects_construct_3(Ptr) -> Ptr),
        entry!(0x0043_55c0, extra_multi_bound_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_5690, extradataobjects_construct_4(Ptr) -> Ptr),
        entry!(0x0043_5710, extra_multi_bound_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_5740, ni_pointer_destruct(Ptr)),
        entry!(0x0043_57a0, extradataobjects_construct_5(Ptr) -> Ptr),
        entry!(0x0043_5820, extradataobjects_construct_6(Ptr) -> Ptr),
        entry!(0x0043_58a0, extradataobjects_construct_7(Ptr) -> Ptr),
        entry!(0x0043_5920, extradataobjects_construct_8(Ptr) -> Ptr),
        entry!(0x0043_5950, extradataobjects_construct_9(Ptr) -> Ptr),
        entry!(0x0043_59c0, extra_dropped_item_list_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_59f0, extradataobjects_destruct_2(Ptr)),
        entry!(0x0043_5a60, extradataobjects_construct_10(Ptr) -> Ptr),
        entry!(0x0043_5a90, extra_saved_animation_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_5b50, extradataobjects_construct_11(Ptr) -> Ptr),
        entry!(0x0043_5b80, extra_saved_havok_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_5c40, extra_friend_hits_extra_friend_hits(Ptr) -> Ptr),
        entry!(0x0043_5cb0, extra_friend_hits_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_5ce0, hits_destruct(Ptr)),
        entry!(0x0043_5ec0, extradataobjects_construct_12(Ptr, Ptr) -> Ptr),
        entry!(0x0043_5f20, extradataobjects_construct_13(Ptr, f32) -> Ptr),
        entry!(0x0043_5f50, extradataobjects_destruct_3(Ptr, u32) -> Ptr),
        entry!(0x0043_6090, extradataobjects_construct_14(Ptr, u8) -> Ptr),
        entry!(0x0043_6150, extradataobjects_destruct_4(Ptr, u32) -> Ptr),
        entry!(0x0043_6270, extradataobjects_destruct_5(Ptr, u32) -> Ptr),
        entry!(0x0043_6390, extradataobjects_destruct_6(Ptr, u32) -> Ptr),
        entry!(0x0043_64b0, extradataobjects_destruct_7(Ptr, u32) -> Ptr),
        entry!(0x0043_65d0, extradataobjects_destruct_8(Ptr, u32) -> Ptr),
        entry!(0x0043_66f0, extradataobjects_destruct_9(Ptr, u32) -> Ptr),
        entry!(0x0043_6ac0, extradataobjects_construct_15(Ptr) -> Ptr),
        entry!(0x0043_6af0, extradataobjects_destruct_10(Ptr, u32) -> Ptr),
        entry!(0x0043_6b20, extra_talking_actor_extra_talking_actor(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x0043_6d50, extra_faction_changes_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_74e0, extra_say_topic_info_once_a_day_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_7690, extradataobjects_construct_16(Ptr) -> Ptr),
        entry!(0x0043_76e0, extradataobjects_construct_17(Ptr, u32) -> Ptr),
        entry!(0x0043_7750, extradataobjects_construct_18(Ptr) -> Ptr),
        entry!(0x0043_77c0, extra_water_zone_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_7970, extradataobjects_construct_19(Ptr) -> Ptr),
        entry!(0x0043_79a0, extradataobjects_construct_20(Ptr, Ptr) -> Ptr),
        entry!(0x0043_7a60, extradataobjects_destruct_11(Ptr, u32) -> Ptr),
        entry!(0x0043_7ce0, extra_follower_swim_breadcrumbs_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_7dd0, extradataobjects_get_offset(Ptr) -> u32),
        entry!(0x0043_abf0, modelloader_construct(Ptr, u32, Ptr) -> Ptr),
        entry!(0x0043_b200, modelloader_get_offset(Ptr, u32) -> Ptr),
        entry!(0x0043_b640, kf_model_kf_model(Ptr, u32, Ptr) -> Ptr),
        entry!(0x0043_bfe0, queued_texture_get_file_index(Ptr) -> u32),
        entry!(0x0043_c050, queued_texture_queue_me(Ptr)),
        entry!(0x0043_c650, queued_texture_cancel(Ptr, u32, u32)),
        entry!(0x0043_cb10, queued_model_queue_me(Ptr)),
        entry!(0x0044_6a60, modelloader_query_reference_get_tes_model(Ptr, Ptr, Ptr) -> Ptr),
        entry!(
            0x0044_8920,
            model_loader_try_and_remove_model(Ptr, u32, u32)
        ),
        entry!(0x0044_ae20, modelloader_clear(u8, Ptr)),
        entry!(0x0044_ae60, modelloader_clear_2(u8, Ptr)),
        entry!(0x0044_aea0, modelloader_clear_3(u8, Ptr)),
        entry!(0x0044_af30, modelloader_clear_4(u8, Ptr)),
        entry!(0x0044_af70, modelloader_clear_5(u8, Ptr)),
        entry!(0x0044_afb0, modelloader_clear_6(u8, Ptr)),
        entry!(0x0044_cb70, modelloader_construct_2(Ptr) -> Ptr),
        entry!(0x0044_cbb0, modelloader_construct_3(Ptr) -> Ptr),
        entry!(0x0044_cc10, modelloader_construct_4(Ptr) -> Ptr),
        entry!(0x0044_cc50, modelloader_construct_5(Ptr) -> Ptr),
        entry!(0x0044_cc90, modelloader_construct_6(Ptr) -> Ptr),
        entry!(0x0044_d770, modelloader_destruct(Ptr)),
        entry!(0x0044_d840, modelloader_destruct_2(Ptr)),
        entry!(0x0044_de40, map_marker_data_set_visible(Ptr, bool)),
        entry!(0x0044_de80, map_marker_data_set_travel_loc(Ptr, bool)),
        entry!(0x0045_1110, tes_test_get_interior_cell(Ptr, Ptr) -> bool),
        entry!(0x0045_1900, tes_query_grid_cell_array_get(Ptr, i32, i32) -> u32),
        entry!(0x004a_71d0, bgs_primitive_sphere_set_radii(Ptr, Ptr)),
        entry!(0x004a_aca0, biped_anim_biped_anim(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x004a_bfa0, bipedanim_test_setting_pair_first() -> bool),
        entry!(0x004a_dda0, bipedanim_set_step(Ptr, u32, Ptr)),
        entry!(0x004a_ddc0, ni_pointer_call_member_offset(Ptr, Ptr)),
        entry!(0x004a_dde0, ni_pointer_call_member_offset_2(Ptr, Ptr)),
        entry!(0x004a_e8a0, bipedanim_test_p_part(Ptr, u32) -> bool),
        entry!(
            0x004a_ee60,
            ni_pointer_invoke_queued_file_assign(Ptr, u32, u32, Ptr, u32)
        ),
        entry!(0x004a_ff30, bipedanim_construct(Ptr, u32) -> Ptr),
        entry!(0x004b_0030, bipedanim_construct_2(Ptr, u32) -> Ptr),
        entry!(0x004d_c210, renderer_query_i_adapter() -> i32),
        entry!(0x004d_c2b0, renderer_query_i_n_patches() -> i32),
        entry!(0x004d_c5c0, renderer_invoke_menu_scene_graph()),
        entry!(0x004d_c650, renderer_invoke_menu_3d_scene_graph()),
        entry!(0x004d_cd00, renderer_get_step(Ptr, u32) -> u32),
        entry!(0x004d_cdf0, renderer_query_array_count(Ptr, u32) -> u32),
        entry!(0x004e_3280, teswater_test_form_flag_0200(u32) -> bool),
        entry!(0x004e_32a0, teswater_test_form_flag_0800(u32) -> bool),
        entry!(0x004e_32c0, teswater_test_form_flag_8000000(u32) -> bool),
        entry!(0x004e_32e0, teswater_test_form_flag_10000000(u32) -> bool),
        entry!(0x004e_3300, teswater_test_form_flag_40000(u32) -> bool),
        entry!(0x004e_3c50, teswater_test(u32) -> bool),
        entry!(0x004e_3c70, teswater_test_form_flag_80000000(u32) -> bool),
        entry!(0x004e_3ca0, teswater_test_form_flag_20000000(u32) -> bool),
        entry!(0x004e_62e0, teswater_query_node_first_child(u32, u32, u32) -> u8),
        entry!(0x004e_65d0, tes_water_system_enable_water_system(Ptr) -> bool),
        entry!(0x004e_69e0, ni_pointer_invoke_offset(u32, u32)),
        entry!(0x004e_6a00, ni_pointer_invoke_offset_2(u32, u32)),
        entry!(0x004e_6a20, ni_pointer_invoke_offset_3(u32, u32)),
        entry!(0x004e_6a40, ni_pointer_invoke_offset_4(u32, u32)),
        entry!(0x004e_7600, teswater_query_setting_near_water_radius(u32) -> u32),
        entry!(0x004e_7620, teswater_query_setting_near_water_points(u32) -> u32),
        entry!(0x004e_7640, teswater_query_setting_near_water_indoor_tolerance(u32) -> f32),
        entry!(0x004e_7660, teswater_query_setting_near_water_outdoor_tolerance(u32) -> f32),
        entry!(0x004e_8000, teswater_read_global()),
        entry!(0x004e_8030, teswater_update_node_first_child(Ptr, u32) -> u32),
        entry!(0x004e_a8b0, teswater_test_form_flag_0004(u32) -> bool),
        entry!(0x004e_a8d0, teswater_test_form_flag_0008(u32) -> bool),
        entry!(0x004e_a8f0, teswater_test_form_flag_0010(u32) -> bool),
        entry!(0x004e_a910, teswater_test_form_flag_0020(u32) -> bool),
        entry!(0x004e_a930, teswater_test_form_flag_0040(u32) -> bool),
        entry!(0x004e_bbc0, teswater_get_offset(u32, u32) -> u32),
        entry!(0x004e_c7e0, teswater_test_form_flag_0400(u32) -> bool),
        entry!(0x004e_d960, teswater_construct(u32, u32) -> u32),
        entry!(0x004e_da60, teswater_install_table_and_call(u32, u32) -> u32),
        entry!(0x004e_db60, teswater_construct_2(u32, u32) -> u32),
        entry!(0x0052_9630, image_space_modifier_instance_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0052_9660, image_space_modifier_instance_form_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0052_a010, image_space_modifier_instance_dof_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0052_a300, image_space_modifier_instance_rb_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0052_a620, image_space_modifier_instance_drb_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0052_a8f0, imagespacemodifierinstance_destruct(Ptr, u32) -> Ptr),
        entry!(0x0053_a550, tesland_query_cell_get_world_space(Ptr) -> f32),
        entry!(0x0053_e260, tesland_get_p_loaded_data(Ptr, i32, i32) -> u8),
        entry!(0x0053_f120, tesland_query_node_first_geometry(Ptr, Ptr) -> Ptr),
        entry!(0x0054_0540, tesland_get_offset(Ptr, i32) -> u32),
        entry!(0x0054_0570, tesland_get_offset_2(Ptr, i32) -> u32),
        entry!(0x0054_1b00, tesobjectcell_clear(Ptr)),
        entry!(0x0054_44c0, tesobjectcell_query_world_space_flag_80000(Ptr) -> u8),
        entry!(0x0054_4520, tesobjectcell_query_world_space_flag_4_c_2(Ptr) -> u8),
        entry!(0x0054_4600, tesobjectcell_query_p_cell_data(Ptr) -> Ptr),
        entry!(0x0054_4c90, tes_object_cell_set_data_coord(Ptr, i32, i32)),
        entry!(0x0054_5b30, tesobjectcell_query_node_allocate(Ptr) -> Ptr),
        entry!(
            0x0054_5c10,
            tesobjectcell_call_member_global_table_entry(Ptr)
        ),
        entry!(0x0054_6910, tesobjectcell_call_member_offset(Ptr, Ptr)),
        entry!(0x0054_6a40, tes_object_cell_get_owner(Ptr) -> u32),
        entry!(0x0054_6c20, tesobjectcell_query_cell_extra_data_list(Ptr) -> u32),
        entry!(0x0054_6ca0, tesobjectcell_test_actor_base_get_faction_rank(Ptr, Ptr) -> bool),
        entry!(0x0054_6da0, tesobjectcell_test_actor_base_get_faction_rank_2(Ptr, Ptr) -> bool),
        entry!(0x0054_6ee0, tesobjectcell_test_actor_base_get_faction_rank_3(Ptr, Ptr) -> bool),
        entry!(0x0054_70a0, tes_object_cell_set_land(Ptr, Ptr)),
        entry!(0x0054_7110, tes_object_cell_get_region_list(Ptr, bool) -> Ptr),
        entry!(
            0x0054_7440,
            tesobjectcell_update_world_space_water_height(Ptr, f32)
        ),
        entry!(0x0054_75b0, tesobjectcell_query_cell_flag_80(Ptr) -> u32),
        entry!(0x0054_7610, tesobjectcell_query_cell_extra_data_list_2(Ptr) -> u32),
        entry!(0x0054_7650, extra_data_list_query_extra_list_get_cell_form(Ptr) -> u32),
        entry!(0x0054_7680, tesobjectcell_query_world_space_get_cell_form(Ptr) -> Ptr),
        entry!(
            0x0054_7750,
            tesobjectcell_invoke_extra_list_set_cell_form(Ptr, u32)
        ),
        entry!(0x0054_7770, tes_object_cell_get_water_type(Ptr) -> Ptr),
        entry!(0x0054_77f0, tesobjectcell_query_extra_list_get_canopy_mask(Ptr, Ptr, Ptr) -> u32),
        entry!(0x0054_97a0, tesobjectcell_query_argument(Ptr) -> Ptr),
        entry!(0x0054_a050, tesobjectcell_query(Ptr) -> Ptr),
        entry!(0x0054_aa60, tesobjectcell_query_argument_2(Ptr) -> Ptr),
        entry!(
            0x0054_af40,
            tesobjectcell_invoke_cell_reference_list(Ptr, u8)
        ),
        entry!(0x0054_af80, tesobjectcell_invoke_cell_reference_list_2(Ptr)),
        entry!(0x0054_cee0, tes_object_cell_get_first_refr(Ptr) -> Ptr),
        entry!(0x0055_8e20, tesobjectcell_destruct(Ptr, u32) -> Ptr),
        entry!(0x0055_8e50, tesobjectcell_destruct_2(Ptr, u32) -> Ptr),
        entry!(0x0055_8eb0, tesobjectcell_construct(Ptr, u32) -> Ptr),
        entry!(0x0055_8f20, tesobjectcell_destruct_3(Ptr)),
        entry!(0x0055_8fb0, tesobjectcell_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0055_9020, tesobjectcell_destruct_4(Ptr)),
        entry!(0x0055_90b0, tesobjectcell_construct_3(Ptr, u32) -> Ptr),
        entry!(0x0055_91d0, tesobjectcell_destruct_5(Ptr)),
        entry!(0x0055_9870, tesobjectcell_destruct_6(Ptr, u32) -> Ptr),
        entry!(0x0055_98a0, tesobjectcell_destruct_7(Ptr, u32) -> Ptr),
        entry!(0x0055_98d0, tesobjectcell_destruct_8(Ptr, u32) -> Ptr),
        entry!(0x0055_9940, ni_t_array_destruct(Ptr, u32) -> Ptr),
        entry!(0x0055_9970, tesobjectcell_destruct_9(Ptr, u32) -> Ptr),
        entry!(0x0055_99a0, tesobjectcell_destruct_10(Ptr, u32) -> Ptr),
        entry!(0x0055_99d0, tesobjectcell_destruct_11(Ptr, u32) -> Ptr),
        entry!(0x0055_9cf0, tesobjectcell_destruct_12(Ptr, u32) -> Ptr),
        entry!(0x0055_9d20, tesobjectcell_construct_4(Ptr, u32) -> Ptr),
        entry!(0x0055_9d90, tesobjectcell_destruct_13(Ptr)),
        entry!(0x0055_9e20, tesobjectcell_destruct_14(Ptr, u32) -> Ptr),
        entry!(0x0055_9e80, tesobjectcell_destruct_15(Ptr, u32) -> Ptr),
        entry!(0x0055_9eb0, tesobjectcell_construct_5(Ptr, u32) -> Ptr),
        entry!(0x0055_a130, tesobjectcell_destruct_16(Ptr, u32) -> Ptr),
        entry!(0x0055_a3b0, tesobjectrefr_query_in_order(Ptr) -> u32),
        entry!(0x0055_ad20, tes_object_refr_clear_data(Ptr)),
        entry!(0x0055_d3b0, tesobjectrefr_test_in_order(Ptr, Ptr) -> bool),
        entry!(0x0055_f880, tesobjectrefr_query_in_order_2(Ptr) -> u16),
        entry!(0x0055_f900, tesobjectrefr_invoke_minus_one_float(Ptr)),
        entry!(0x0056_3650, tes_object_refr_save_animation(Ptr, Ptr)),
        entry!(0x0056_9160, tes_object_refr_get_lock(Ptr) -> u32),
        entry!(0x0056_e2d0, bhk_simple_shape_phantom_bhk_simple_shape_phantom(Ptr, Ptr) -> Ptr),
        entry!(0x0056_e370, tesobjectrefr_construct(Ptr) -> Ptr),
        entry!(0x0056_e3e0, tesobjectrefr_construct_2(Ptr) -> Ptr),
        entry!(0x0056_e420, bhk_phantom_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0056_e460, bhk_shape_phantom_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0056_e4b0, bhk_simple_shape_phantom_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0056_e550, bhk_aabb_phantom_bhk_aabb_phantom(Ptr, Ptr) -> Ptr),
        entry!(0x0056_e5e0, bhk_aabb_phantom_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0056_e610, bhk_box_shape_bhk_box_shape(Ptr, Ptr) -> Ptr),
        entry!(0x0056_e740, bhk_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0056_e780, bhk_sphere_rep_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0056_e7c0, bhk_convex_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0056_e920, bhk_box_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0056_e950, bhk_sphere_shape_bhk_sphere_shape(Ptr, f32, u8) -> Ptr),
        entry!(0x0057_2d10, tesobjectrefr_query_in_order_3(Ptr) -> u8),
        entry!(0x0057_2e10, tesobjectrefr_invoke_in_order(Ptr, u32)),
        entry!(0x0057_2e30, tes_object_refr_get_action_ref(Ptr) -> u32),
        entry!(
            0x0057_2fc0,
            tes_object_refr_set_dismembered(Ptr, i32, u32, u32, u32, u8)
        ),
        entry!(0x0057_3050, tesobjectrefr_invoke_in_order_2(Ptr, u32, u8)),
        entry!(0x0057_3090, tes_object_refr_get_dismembered(Ptr, u32) -> bool),
        entry!(0x0057_30d0, tesobjectrefr_query_in_order_4(Ptr) -> i32),
        entry!(0x0057_3110, tes_object_refr_get_last_hit_limb(Ptr) -> i32),
        entry!(0x0057_5700, tesobjectrefr_angle(Ptr, u32, u32, u32)),
        entry!(0x0057_57d0, z_angle(Ptr, f32)),
        entry!(0x0057_5ca0, tes_object_refr_get_space(Ptr) -> u32),
        entry!(0x0057_6070, tesobjectrefr_query_in_order_5(Ptr) -> u8),
        entry!(0x0057_6260, tes_object_refr_get_inventory_item(Ptr, u32, u32) -> u32),
        entry!(0x0057_6680, tesobjectrefr_test_global_tes(Ptr) -> bool),
        entry!(0x0057_7d50, tesobjectrefr_query_get_extra_list(Ptr) -> u32),
        entry!(0x0057_8970, tes_object_refr_get_mobile_object_extra(Ptr) -> u32),
        entry!(0x0057_90f0, tesobjectrefr_update_extra_get_say_to(u32, u32)),
        entry!(0x0057_9160, tes_object_refr_update_sound_call_back(Ptr)),
        entry!(0x0057_a370, tesobjectrefr_test_limit(Ptr) -> bool),
        entry!(0x0057_ace0, tesobjectrefr_set_say_to_topic_info(Ptr, u32)),
        entry!(0x0057_ad20, tesobjectrefr_set_say_to_topic(Ptr, u32)),
        entry!(
            0x0057_ad60,
            tesobjectrefr_invoke_extra_set_say_to_other(Ptr, u32)
        ),
        entry!(0x0057_b500, tesobjectrefr_test_in_order_2(Ptr) -> bool),
        entry!(0x0057_bd40, tesobjectrefr_query_in_order_6(Ptr) -> u32),
        entry!(0x0057_c370, tesobjectrefr_destruct(Ptr, u32) -> Ptr),
        entry!(0x0057_c4a0, bs_map_refr_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0057_c4d0, ni_t_pointer_map_refr_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0057_c500, ni_t_pointer_map_uint_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0057_ca60, tesobjectrefr_destruct_2(Ptr, u32) -> Ptr),
        entry!(0x0057_ca90, ni_t_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0058_40b0, tesworldspace_invoke_offset(Ptr)),
        entry!(0x0058_58b0, tesworldspace_find_in_file_fast(Ptr, Ptr) -> bool),
        entry!(0x0058_5e00, tes_world_space_un_load_cell(Ptr, Ptr)),
        entry!(0x0058_7550, tes_world_space_get_cell_from_world_coord(Ptr, Ptr) -> Ptr),
        entry!(0x0058_9030, tesworldspace_destruct(Ptr, u32) -> Ptr),
        entry!(0x0058_9060, tesworldspace_destruct_2(Ptr, u32) -> Ptr),
        entry!(0x0058_9090, tesworldspace_destruct_3(Ptr, u32) -> Ptr),
        entry!(0x0058_90c0, ni_t_map_base_construct(Ptr, u32) -> Ptr),
        entry!(0x0058_9190, ni_t_map_base_destruct(Ptr)),
        entry!(0x0058_91c0, ni_t_map_base_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0058_9290, ni_t_map_base_destruct_2(Ptr)),
        entry!(0x0058_92c0, ni_t_map_base_construct_3(Ptr, u32) -> Ptr),
        entry!(0x0058_9390, ni_t_map_base_destruct_3(Ptr)),
        entry!(0x0058_93c0, tesworldspace_destruct_4(Ptr, u32) -> Ptr),
        entry!(0x0058_93f0, tesworldspace_destruct_5(Ptr, u32) -> Ptr),
        entry!(0x0058_9420, tesworldspace_destruct_6(Ptr, u32) -> Ptr),
    ]
}
