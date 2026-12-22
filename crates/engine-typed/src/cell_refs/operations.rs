//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

// Typed from 00435e20
pub fn extra_friend_hits_get_hit_count(e: &mut Engine, this: Ptr) -> u32 {
    const HITS: u32 = 0xc;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5e40,
        crate::cell_refs::scene_effects::extra_friend_hits_remove_old_hits(e, crate::word_as(this))
    );
    let hits = this.byte_add(HITS);
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, hits)
    )
}

// Typed from 00437ab0
pub fn extra_patrol_ref_in_use_data_get_can_be_used_by(
    e: &mut Engine,
    this: Ptr,
    user: Ptr,
) -> bool {
    const USER: u32 = 0xc;
    const SLOT: u32 = 0x22c;
    const SLOT_2: u32 = 0x100;
    const FIELD_87: u32 = 0x87;
    if !user.is_null() {
        let handle = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, user)
        );
        if handle == e.mem.u32(this.byte_add(USER).addr()) {
            return true;
        }
    }
    let handle = e.mem.u32(this.byte_add(USER).addr());
    let reference = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(handle))
    ))
    .ptr::<()>();
    if reference.is_null() {
        e.mem.set_u32(this.byte_add(USER).addr(), 0);
        return true;
    }
    if e.vcall(reference.addr(), SLOT, &args![0u32]).bool()
        || engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7b90,
            crate::cell_refs::fields::extradataobjects_test_u32_at_8(e, crate::word_as(reference))
        )
    {
        e.mem.set_u32(this.byte_add(USER).addr(), 0);
        return true;
    }
    if !e.vcall(reference.addr(), SLOT_2, &args![]).bool() {
        return false;
    }
    let releases = (engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7bf0,
        crate::cell_refs::methods::extradataobjects_test_reference_kind_2(
            e,
            crate::word_as(reference)
        )
    ) || engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7bd0,
        crate::cell_refs::methods::extradataobjects_test_reference_kind(
            e,
            crate::word_as(reference)
        )
    )) || ((engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_1850,
        crate::ai::mobile_object::current_process_type(e, crate::word_as(reference))
    ))
    .u32()
        != 0)
        && ((e.mem.u8(reference.addr() + FIELD_87)) == 0));
    if releases {
        e.mem.set_u32(this.byte_add(USER).addr(), 0);
        return true;
    }
    false
}

// Typed from 004381b0
pub fn fixed_string_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_81d0,
        crate::cell_refs::operations::fixed_string_release(e, crate::word_as(this))
    );
}

// Typed from 004381d0
pub fn fixed_string_release(e: &mut Engine, slot: Ptr) {
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    if e.mem.u32(slot.addr()) == e.mem.u32(EMPTY_FIXED_STRING) {
        return;
    }
    let header = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8210,
        crate::cell_refs::methods::extradataobjects_get_step(e, crate::word_as(slot))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_19a0,
        crate::dispatch::refs::decrement(e, crate::word_as(header))
    );
}

// Typed from 00438eb0
pub fn mapmarkerdata_query(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(this))
    )
}

// Typed from 00438ed0
pub fn map_marker_data_get_visible(e: &mut Engine, this: Ptr) -> bool {
    const C_FLAGS: u32 = 0xc;
    (e.mem.u8(this.byte_add(C_FLAGS).addr()) & 1) != 0
}

// Typed from 00438ef0
pub fn map_marker_data_get_travel_loc(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u8 = 2;
    const C_FLAGS: u32 = 0xc;
    (e.mem.u8(this.byte_add(C_FLAGS).addr()) & ARGUMENT) != 0
}

// Typed from 00438f10
pub fn map_marker_data_get_hidden(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u8 = 4;
    const C_FLAGS: u32 = 0xc;
    (e.mem.u8(this.byte_add(C_FLAGS).addr()) & ARGUMENT) != 0
}

// Typed from 00438f90
pub fn multi_bound_marker_data_save(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x4f42_4d58;
    const ARGUMENT: u32 = 3;
    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9150,
        crate::cell_refs::operations::multi_bound_marker_data_is_default(e, crate::word_as(this))
    ) {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5710,
            crate::forms::tesform::add_chunk_array_words(
                e,
                crate::word_as(RECORD),
                crate::word_as(this),
                crate::word_as(ARGUMENT)
            )
        );
    }
}

// Typed from 00439060
pub fn multi_bound_marker_data_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    other.is_null()
        || (!engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_90c0,
            crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
                e,
                crate::word_as(this),
                crate::word_as(other)
            )
        ))
}

// Typed from 00439090
pub fn multi_bound_marker_data_differs(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_90c0,
        crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    )
}

// Typed from 00439150
pub fn multi_bound_marker_data_is_default(e: &mut Engine, this: Ptr) -> bool {
    const DEFAULT_HALF_EXTENTS: u32 = 0x011c_3ae4;
    !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9090,
        crate::cell_refs::operations::multi_bound_marker_data_differs(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(DEFAULT_HALF_EXTENTS))
        )
    )
}

// Typed from 004391c0
pub fn ni_alpha_property_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x0101_62dc;
    const FIELD_18: u32 = 0x18;
    const ARGUMENT_2: u16 = 6;
    const ARGUMENT_2_2: u16 = 7;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9260,
        crate::cell_refs::lifecycle::ni_property_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), RECORD);
    e.mem.set_u16(this.addr() + FIELD_18, 0);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0049_ed90, crate::dispatch::forward::bgsautowater_forward(e, crate::word_as(this), 0u8); words this, 0u32);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_9340, crate::cell_refs::operations::ni_alpha_property_set_field_1(e, crate::word_as(this), crate::word_as(ARGUMENT_2)); words this, ARGUMENT_2);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_9390, crate::cell_refs::operations::ni_alpha_property_set_field_5(e, crate::word_as(this), crate::word_as(ARGUMENT_2_2)); words this, ARGUMENT_2_2);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_93c0, crate::dispatch::forward::ni_alpha_property_set_flag_9(e, crate::word_as(this), crate::word_as(0u8)); words this, 0u8);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_93e0, crate::cell_refs::operations::ni_alpha_property_set_field_10(e, crate::word_as(this), crate::word_as(0u16)); words this, 0u16);
    engine_core::typed_call!(crate::ai::FAMILY, 0x0094_db80, crate::ai::fields::playercharacter_write_u8_at_1a(e, crate::word_as(this), 0u8); words this, 0u32);
    this
}

// Typed from 00439320
pub fn ni_alpha_property_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_92c0,
        crate::dispatch::forward::ni_property_destruct(e, crate::word_as(this))
    );
}

// Typed from 00439340
pub fn ni_alpha_property_set_field_1(e: &mut Engine, this: Ptr, value: u16) {
    const ARGUMENT_3: u16 = 0x1e;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9360,
        crate::cell_refs::multiboundmarkerdata::ni_alpha_property_update_flags(
            e,
            crate::word_as(this),
            crate::word_as(value),
            crate::word_as(ARGUMENT_3),
            crate::word_as(1u32)
        )
    );
}

// Typed from 00439390
pub fn ni_alpha_property_set_field_5(e: &mut Engine, this: Ptr, value: u16) {
    const ARGUMENT_3: u16 = 0x1e0;
    const ARGUMENT_4: u32 = 5;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9360,
        crate::cell_refs::multiboundmarkerdata::ni_alpha_property_update_flags(
            e,
            crate::word_as(this),
            crate::word_as(value),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    );
}

// Typed from 004393e0
pub fn ni_alpha_property_set_field_10(e: &mut Engine, this: Ptr, value: u16) {
    const ARGUMENT_3: u16 = 0x1c00;
    const ARGUMENT_4: u32 = 0xa;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9360,
        crate::cell_refs::multiboundmarkerdata::ni_alpha_property_update_flags(
            e,
            crate::word_as(this),
            crate::word_as(value),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    );
}

// Typed from 0043a210
pub fn door_teleport_data_set_connected_cells_public(
    e: &mut Engine,
    this: Ptr,
    reference: Ptr,
    public: u8,
) {
    if reference.is_null() {
        return;
    }
    let cell = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_a2b0,
        crate::cell_refs::methods::door_teleport_data_get_teleport_cell(e, crate::word_as(this))
    );
    if (cell != 0)
        && (engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6a40,
            crate::cell_refs::components::tes_object_cell_get_owner(e, crate::word_as(cell))
        ) != 0)
    {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_4390, crate::cell_refs::methods::tes_object_cell_set_temp_public(e, crate::word_as(cell), crate::word_as(u32::from(public))); words cell, u32::from(public));
    }
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    );
    if (cell != 0)
        && (engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6a40,
            crate::cell_refs::components::tes_object_cell_get_owner(e, crate::word_as(cell))
        ) != 0)
    {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_4390, crate::cell_refs::methods::tes_object_cell_set_temp_public(e, crate::word_as(cell), crate::word_as(u32::from(public))); words cell, u32::from(public));
    }
}

// Typed from 0043a390
pub fn door_teleport_data_get_teleport_world_location(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
) -> Ptr {
    let space = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_a3f0,
        crate::cell_refs::methods::teleportdata_get_space(e, crate::word_as(this))
    );
    let position = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, this)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_a3c0,
        crate::cell_refs::reference_updates::bgs_world_location_bgs_world_location(
            e,
            crate::word_as(result),
            crate::word_as(Ptr::<()>::new(position)),
            crate::word_as(space)
        )
    );
    result
}

// Typed from 0043a810
pub fn teleportdata_update_set_first_word(e: &mut Engine, this: Ptr, other: Ptr) {
    const C_FLAGS: u32 = 0x1c;
    let door = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, other)
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0053_7e90,
        crate::save::unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
            e,
            crate::word_as(this),
            crate::word_as(door)
        )
    );
    let position = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, other)
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006f_4ed0,
        crate::pathing::virtual_node::copy_point_to_location(
            e,
            crate::word_as(this),
            crate::word_as(position)
        )
    );
    let rotation = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(other))
    )
    .addr();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_a280,
        crate::cell_refs::reference_updates::teleportdata_initialize_offset(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(rotation))
        )
    );
    let flags = e.mem.u8(other.byte_add(C_FLAGS).addr());
    e.mem.set_u8(this.byte_add(C_FLAGS).addr(), flags);
}

// Typed from 0043aaf0
pub fn model_model(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    stream: Ptr,
    prepare: u8,
    force: u8,
) -> Ptr {
    const SP_OBJECT3_D: u32 = 0xc;
    let object_3d = this.byte_add(SP_OBJECT3_D);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(object_3d),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(object_3d),
            engine_core::Ptr::new(0)
        )
    );
    typed_call!(
        super::FAMILY,
        0x0043_ace0,
        super::model_requests::model_init_model(e, this.cast(), name, stream, prepare, force)
    );
    this
}

// Typed from 0043ab70
pub fn model_destructor(e: &mut Engine, this: Ptr) {
    const SP_OBJECT3_D: u32 = 0xc;
    let object_3d = this.byte_add(SP_OBJECT3_D);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(object_3d),
            engine_core::Ptr::new(0)
        )
    );
    let filename = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(filename))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(object_3d))
    );
}

// Typed from 0043b250
pub fn modelloader_read_global_shared_property_second(e: &mut Engine) -> Ptr {
    const SHARED_PROPERTY_SECOND: u32 = 0x011f_4438;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, Ptr::<()>::new(SHARED_PROPERTY_SECOND))
    ))
}

// Typed from 0043b2a0
pub fn modelloader_read_global_shared_property_first(e: &mut Engine) -> Ptr {
    const SHARED_PROPERTY_FIRST: u32 = 0x011f_4444;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, Ptr::<()>::new(SHARED_PROPERTY_FIRST))
    ))
}

// Typed from 0043b750
pub fn modelloader_destruct(e: &mut Engine, this: Ptr) {
    const SP_SEQUENCE: u32 = 4;
    const SP_ANIM_GROUP: u32 = 8;
    let sequence = this.byte_add(SP_SEQUENCE);
    let anim_group = this.byte_add(SP_ANIM_GROUP);
    let filename = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(filename))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(sequence),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(anim_group),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(anim_group))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(sequence))
    );
}

// Typed from 0043b9f0
pub fn ni_fixed_string_query_offset(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    const FIELD_8: u32 = 8;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_ba10,
        crate::cell_refs::reference_lifecycle::modelloader_initialize(
            e,
            crate::word_as(this.byte_add(FIELD_8)),
            crate::word_as(name)
        )
    )
    .cast::<()>()
}

// Typed from 0043bde0
pub fn queued_file_notify_child_finished(e: &mut Engine, this: Ptr, _child: Ptr) {
    const P_CHILDREN: u32 = 0x20;
    const SLOT: u32 = 0x28;
    let children = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CHILDREN).addr()));
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_be10,
        crate::cell_refs::methods::modelloader_call_member_interlocked_increment(
            e,
            crate::word_as(children)
        )
    );
    e.vcall(this.addr(), SLOT, &args![]);
}

// Typed from 0043be60
pub fn modelloader_construct(e: &mut Engine, this: Ptr, file_entry: Ptr, context: u32) -> Ptr {
    const QUEUED_TEXTURE_VTABLE: u32 = 0x0101_6788;
    const SP_TEXTURE: u32 = 0x30;
    const C_FLAGS: u32 = 0x34;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_ce60,
        crate::lockfree::queued_files::construct_entry(
            e,
            crate::word_as(this),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_TEXTURE_VTABLE);
    let texture = this.byte_add(SP_TEXTURE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(texture),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u8(this.byte_add(C_FLAGS).addr(), 0);
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cf40,
        crate::lockfree::queued_files::set_entry(
            e,
            crate::word_as(this),
            crate::word_as(file_entry)
        )
    );
    this
}

// Typed from 0043bef0
pub fn modelloader_construct_2(e: &mut Engine, this: Ptr, texture: Ptr, context: u32) -> Ptr {
    const QUEUED_TEXTURE_VTABLE: u32 = 0x0101_6788;
    const SP_TEXTURE: u32 = 0x30;
    const C_FLAGS: u32 = 0x34;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_ce60,
        crate::lockfree::queued_files::construct_entry(
            e,
            crate::word_as(this),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_TEXTURE_VTABLE);
    let slot = this.byte_add(SP_TEXTURE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(slot), engine_core::Ptr::new(0))
    );
    e.mem.set_u8(this.byte_add(C_FLAGS).addr(), 0);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(texture))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_9150,
        crate::cell_refs::loader_members::task_set_state_5(e, crate::word_as(this))
    );
    this
}

// Typed from 0043bf80
pub fn modelloader_destruct_2(e: &mut Engine, this: Ptr) {
    const QUEUED_TEXTURE_VTABLE: u32 = 0x0101_6788;
    const SP_TEXTURE: u32 = 0x30;
    e.mem.set_u32(this.addr(), QUEUED_TEXTURE_VTABLE);
    let texture = this.byte_add(SP_TEXTURE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(texture))
    );
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cea0,
        crate::lockfree::queued_files::destroy_entry(e, crate::word_as(this))
    );
}

// Typed from 0043c0d0
pub fn modelloader_invoke_set_flag_bit_2(e: &mut Engine, this: Ptr, flag: u8) {
    const C_FLAGS: u32 = 0x34;
    let flags = this.byte_add(C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_ae60, crate::cell_refs::components::modelloader_clear_2(e, crate::word_as(u32::from(flag)), crate::word_as(flags)); words u32::from(flag), flags);
}

// Typed from 0043c100
pub fn modelloader_invoke_set_flag_bit_4(e: &mut Engine, this: Ptr, flag: u8) {
    const C_FLAGS: u32 = 0x34;
    let flags = this.byte_add(C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_aea0, crate::cell_refs::components::modelloader_clear_3(e, crate::word_as(u32::from(flag)), crate::word_as(flags)); words u32::from(flag), flags);
}

// Typed from 0043c4c0
pub fn bs_texture_palette_get_texture(e: &mut Engine, file_entry: u32, out: Ptr) {
    const TEXTURE_MAP: u32 = 0x011f_4468;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(out), engine_core::Ptr::new(0))
    );
    let map = e.mem.u32(TEXTURE_MAP);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4f0,
        crate::cell_refs::operations::modelloader_test_texture_map_find(
            e,
            crate::word_as(Ptr::<()>::new(map)),
            crate::word_as(file_entry),
            crate::word_as(out)
        )
    );
}

// Typed from 0043c4f0
pub fn modelloader_test_texture_map_find(
    e: &mut Engine,
    this: Ptr,
    file_entry: u32,
    out: Ptr,
) -> bool {
    let bucket = typed_call!(
        super::FAMILY,
        0x0043_c530,
        super::model_requests::palette_bucket(e, file_entry)
    );
    e.call(0x00a6_1a60, &args![this, bucket, file_entry, out])
        .bool()
}

// Typed from 0043c6e0
pub fn modelloader_construct_3(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    context: u32,
    lod_fade_mult: u32,
    first_flag: u8,
    second_flag: u8,
) -> Ptr {
    const QUEUED_MODEL_VTABLE: u32 = 0x0101_6890;
    const SP_MODEL: u32 = 0x30;
    const P_TES_MODEL: u32 = 0x34;
    const E_LOD_FADE_MULT: u32 = 0x38;
    const C_FLAGS: u32 = 0x3c;
    const MF_OVERRIDDEN_VISUAL_DISTANCE: u32 = 0x40;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_ce60,
        crate::lockfree::queued_files::construct_entry(
            e,
            crate::word_as(this),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_MODEL_VTABLE);
    let model = this.byte_add(SP_MODEL);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(model), engine_core::Ptr::new(0))
    );
    e.mem
        .set_u32(this.byte_add(P_TES_MODEL).addr(), (Ptr::<()>::NULL).addr());
    e.mem
        .set_u32(this.byte_add(E_LOD_FADE_MULT).addr(), lod_fade_mult);
    e.mem.set_u8(this.byte_add(C_FLAGS).addr(), 0);
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cee0,
        crate::lockfree::queued_files::set_name(e, crate::word_as(this), crate::word_as(name))
    );
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cf60,
        crate::lockfree::queued_files::find_entry(e, crate::word_as(this), 0u32)
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c7a0, crate::cell_refs::methods::modelloader_call_member_set_flag_bit_1(e, crate::word_as(this), crate::word_as(first_flag)); words this, first_flag);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c7d0, crate::cell_refs::methods::modelloader_call_member_set_flag_bit_2(e, crate::word_as(this), crate::word_as(second_flag)); words this, second_flag);
    e.mem
        .set_f32(this.byte_add(MF_OVERRIDDEN_VISUAL_DISTANCE).addr(), 0.0);
    this
}

// Typed from 0043c830
pub fn modelloader_destruct_3(e: &mut Engine, this: Ptr) {
    const SP_MODEL: u32 = 0x30;
    let model = this.byte_add(SP_MODEL);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_c110,
        crate::magic::operations::invoke_2(e, crate::word_as(model))
    );
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cea0,
        crate::lockfree::queued_files::destroy_entry(e, crate::word_as(this))
    );
}

// Typed from 0043c890
pub fn tes_model_construct(
    e: &mut Engine,
    this: Ptr,
    tes_model: Ptr,
    context: u32,
    lod_fade_mult: u32,
    first_flag: u8,
    second_flag: u8,
) -> Ptr {
    const QUEUED_MODEL_VTABLE: u32 = 0x0101_6890;
    const SP_MODEL: u32 = 0x30;
    const P_TES_MODEL: u32 = 0x34;
    const E_LOD_FADE_MULT: u32 = 0x38;
    const C_FLAGS: u32 = 0x3c;
    const SLOT: u32 = 0x14;
    const MF_OVERRIDDEN_VISUAL_DISTANCE: u32 = 0x40;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_ce60,
        crate::lockfree::queued_files::construct_entry(
            e,
            crate::word_as(this),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_MODEL_VTABLE);
    let model = this.byte_add(SP_MODEL);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(model), engine_core::Ptr::new(0))
    );
    e.mem
        .set_u32(this.byte_add(P_TES_MODEL).addr(), tes_model.addr());
    e.mem
        .set_u32(this.byte_add(E_LOD_FADE_MULT).addr(), lod_fade_mult);
    e.mem.set_u8(this.byte_add(C_FLAGS).addr(), 0);
    let name = e.vcall(tes_model.addr(), SLOT, &args![]).u32();
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cee0,
        crate::lockfree::queued_files::set_name(e, crate::word_as(this), crate::word_as(name))
    );
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cf60,
        crate::lockfree::queued_files::find_entry(e, crate::word_as(this), 0u32)
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c7a0, crate::cell_refs::methods::modelloader_call_member_set_flag_bit_1(e, crate::word_as(this), crate::word_as(first_flag)); words this, first_flag);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c7d0, crate::cell_refs::methods::modelloader_call_member_set_flag_bit_2(e, crate::word_as(this), crate::word_as(second_flag)); words this, second_flag);
    e.mem
        .set_f32(this.byte_add(MF_OVERRIDDEN_VISUAL_DISTANCE).addr(), 0.0);
    this
}

// Typed from 0043c960
pub fn modelloader_construct_4(e: &mut Engine, this: Ptr, model: Ptr, context: u32) -> Ptr {
    const QUEUED_MODEL_VTABLE: u32 = 0x0101_6890;
    const SP_MODEL: u32 = 0x30;
    const P_TES_MODEL: u32 = 0x34;
    const E_LOD_FADE_MULT: u32 = 0x38;
    const C_FLAGS: u32 = 0x3c;
    const MF_OVERRIDDEN_VISUAL_DISTANCE: u32 = 0x40;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_ce60,
        crate::lockfree::queued_files::construct_entry(
            e,
            crate::word_as(this),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_MODEL_VTABLE);
    let slot = this.byte_add(SP_MODEL);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(slot), engine_core::Ptr::new(0))
    );
    e.mem
        .set_u32(this.byte_add(P_TES_MODEL).addr(), (Ptr::<()>::NULL).addr());
    e.mem.set_u32(this.byte_add(E_LOD_FADE_MULT).addr(), 0);
    e.mem.set_u8(this.byte_add(C_FLAGS).addr(), 0);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_aed0,
        crate::cell_refs::methods::ni_pointer_model_assign(
            e,
            crate::word_as(slot),
            crate::word_as(model)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_9150,
        crate::cell_refs::loader_members::task_set_state_5(e, crate::word_as(this))
    );
    e.mem
        .set_f32(this.byte_add(MF_OVERRIDDEN_VISUAL_DISTANCE).addr(), 0.0);
    this
}

// Typed from 0043ccc0
pub fn modelloader_invoke_set_flag_bit_4_2(e: &mut Engine, this: Ptr, flag: u8) {
    const C_FLAGS: u32 = 0x3c;
    let flags = this.byte_add(C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_aea0, crate::cell_refs::components::modelloader_clear_3(e, crate::word_as(u32::from(flag)), crate::word_as(flags)); words u32::from(flag), flags);
}

// Typed from 0043cf60
pub fn modelloader_invoke_set_flag_bit_8(e: &mut Engine, this: Ptr, flag: u8) {
    const C_FLAGS: u32 = 0x3c;
    let flags = this.byte_add(C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_af30, crate::cell_refs::components::modelloader_clear_4(e, crate::word_as(u32::from(flag)), crate::word_as(flags)); words u32::from(flag), flags);
}

// Typed from 0043d090
pub fn bs_stream_destructor(e: &mut Engine, this: Ptr) {
    const BS_STREAM_VTABLE: u32 = 0x0101_6904;
    const SP_NODE_REFERENCES: u32 = 0x5c8;
    e.mem.set_u32(this.addr(), BS_STREAM_VTABLE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_d100,
        crate::cell_refs::methods::modelloader_destruct(e, crate::word_as(this))
    );
    let references = this.byte_add(SP_NODE_REFERENCES);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(references))
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_5300,
        crate::nimain::stream::destruct(e, this.cast())
    );
}

// Typed from 0043d540
pub fn modelloader_construct_5(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    context: u32,
    data: Ptr,
) -> Ptr {
    const QUEUED_TREE_BILLBOARD_VTABLE: u32 = 0x0101_698c;
    const P_BILLBOARD_DATA: u32 = 0x38;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_bd10,
        crate::cell_refs::reference_lifecycle::modelloader_construct(
            e,
            crate::word_as(this),
            crate::word_as(name),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_TREE_BILLBOARD_VTABLE);
    e.mem
        .set_u32(this.byte_add(P_BILLBOARD_DATA).addr(), data.addr());
    this
}

// Typed from 0043d5b0
pub fn queued_texture_destruct(e: &mut Engine, this: Ptr) {
    const QUEUED_TREE_BILLBOARD_VTABLE: u32 = 0x0101_698c;
    const P_BILLBOARD_DATA: u32 = 0x38;
    e.mem.set_u32(this.addr(), QUEUED_TREE_BILLBOARD_VTABLE);
    let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_BILLBOARD_DATA).addr()));
    if !data.is_null() {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_d640,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_1(
                e,
                crate::word_as(data),
                1u32
            )
        );
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_bf80,
        crate::cell_refs::operations::modelloader_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 0043d670
pub fn queued_tree_billboard_finish(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c550,
        crate::cell_refs::reference_lifecycle::queued_texture_finish(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_d690,
        crate::cell_refs::operations::iomanager_add_post_process_task(e, crate::word_as(this))
    );
}

// Typed from 0043d690
pub fn iomanager_add_post_process_task(e: &mut Engine, task: Ptr) {
    const TASK_QUEUE: u32 = 0x0120_2d98;
    let manager = e.mem.u32(TASK_QUEUE);
    typed_call!(
        super::FAMILY,
        0x0043_d6b0,
        super::model_requests::queue_post_process(e, Ptr::new(manager), task.cast())
    );
}

// Typed from 0043d850
pub fn tes_model_construct_2(
    e: &mut Engine,
    this: Ptr,
    reference: Ptr,
    tree: Ptr,
    context: u32,
    lod_fade_mult: u32,
) -> Ptr {
    const FIELD_30: u32 = 0x30;
    const QUEUED_TREE_MODEL_VTABLE: u32 = 0x0101_69d4;
    const P_REF: u32 = 0x48;
    const P_TREE: u32 = 0x4c;
    const E_CONTEXT: u32 = 0x18;
    const TREE_MODEL_CONTEXT: u32 = 0x1e;
    let tes_model = if tree.is_null() {
        Ptr::<()>::NULL
    } else {
        tree.byte_add(FIELD_30)
    };
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c890, crate::cell_refs::operations::tes_model_construct(e, crate::word_as(this), crate::word_as(tes_model), crate::word_as(context), crate::word_as(lod_fade_mult), crate::word_as(1u8), crate::word_as(0u8)); words this, tes_model, context, lod_fade_mult, 1u8, 0u8);
    e.mem.set_u32(this.addr(), QUEUED_TREE_MODEL_VTABLE);
    e.mem.set_u32(this.byte_add(P_REF).addr(), reference.addr());
    e.mem.set_u32(this.byte_add(P_TREE).addr(), tree.addr());
    e.mem
        .set_u32(this.byte_add(E_CONTEXT).addr(), TREE_MODEL_CONTEXT);
    this
}

// Typed from 0043d8f0
pub fn queued_model_destruct(e: &mut Engine, this: Ptr) {
    const QUEUED_TREE_MODEL_VTABLE: u32 = 0x0101_69d4;
    e.mem.set_u32(this.addr(), QUEUED_TREE_MODEL_VTABLE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c830,
        crate::cell_refs::operations::modelloader_destruct_3(e, crate::word_as(this))
    );
}

// Typed from 0043daa0
pub fn modelloader_finish(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_c610,
        crate::dispatch::forward::modelloader_call_slot_28(e, crate::word_as(this))
    );
}

// Typed from 0043e080
pub fn queued_magic_item_check_finished(e: &mut Engine, this: Ptr) {
    const P_MAGIC_ITEM: u32 = 0x28;
    const SLOT: u32 = 0;
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_9110,
        crate::cell_refs::loader_members::task_state_at_least_4(e, crate::word_as(this))
    ) && engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_caa0,
        crate::cell_refs::methods::modelloader_test_finished_count_getter(e, crate::word_as(this))
    ) {
        let magic_item = Ptr::<()>::new(e.mem.u32(this.byte_add(P_MAGIC_ITEM).addr()));
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040ab70, crate::magic::effect_updates::magic_item_finished_loading(e, crate::word_as(magic_item)); registers magic_item);
        if ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, this)
        )) == 0)
            && (!this.is_null())
        {
            e.vcall(this.addr(), SLOT, &args![1u32]);
        }
    }
}

// Typed from 0043e0f0
pub fn queued_kf_queued_kf(e: &mut Engine, this: Ptr, name: u32, context: u32) -> Ptr {
    const QUEUED_KF_VTABLE: u32 = 0x0101_6a48;
    const SP_KF_MODEL: u32 = 0x30;
    const C_FLAGS: u32 = 0x34;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_ce60,
        crate::lockfree::queued_files::construct_entry(
            e,
            crate::word_as(this),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_KF_VTABLE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_afe0,
        crate::cell_refs::operations::modelloader_construct_14(
            e,
            crate::word_as(this.byte_add(SP_KF_MODEL)),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u8(this.byte_add(C_FLAGS).addr(), 0);
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cee0,
        crate::lockfree::queued_files::set_name(e, crate::word_as(this), crate::word_as(name))
    );
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cf60,
        crate::lockfree::queued_files::find_entry(e, crate::word_as(this), 0u32)
    );
    this
}

// Typed from 0043e1b0
pub fn queued_file_entry_destruct(e: &mut Engine, this: Ptr) {
    const SP_KF_MODEL: u32 = 0x30;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b030,
        crate::cell_refs::operations::modelloader_destruct_8(
            e,
            crate::word_as(this.byte_add(SP_KF_MODEL))
        )
    );
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cea0,
        crate::lockfree::queued_files::destroy_entry(e, crate::word_as(this))
    );
}

// Typed from 0043e210
pub fn queued_file_entry_construct(e: &mut Engine, this: Ptr, model: Ptr, context: u32) -> Ptr {
    const QUEUED_KF_VTABLE: u32 = 0x0101_6a48;
    const SP_KF_MODEL: u32 = 0x30;
    const C_FLAGS: u32 = 0x34;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_ce60,
        crate::lockfree::queued_files::construct_entry(
            e,
            crate::word_as(this),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_KF_VTABLE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_afe0,
        crate::cell_refs::operations::modelloader_construct_14(
            e,
            crate::word_as(this.byte_add(SP_KF_MODEL)),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u8(this.byte_add(C_FLAGS).addr(), 0);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b070,
        crate::cell_refs::operations::modelloader_initialize(
            e,
            crate::word_as(this.byte_add(SP_KF_MODEL)),
            crate::word_as(model)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_9150,
        crate::cell_refs::loader_members::task_set_state_5(e, crate::word_as(this))
    );
    this
}

// Typed from 0043e4b0
pub fn queued_kf_finish(e: &mut Engine, this: Ptr) {
    const SP_KF_MODEL: u32 = 0x30;
    const FILE_MAP_OWNER: u32 = 0x011c_3b3c;
    let slot = this.byte_add(SP_KF_MODEL);
    if (!((Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, slot)
    )))
    .is_null()))
        && (!engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_e530,
            crate::cell_refs::lifecycle::modelloader_test_test_flag_bit_1_2(
                e,
                crate::word_as(this)
            )
        ))
    {
        let model = Ptr::<()>::new(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, slot)
        ));
        let name = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0045_cd60,
            engine_core::typed::leaf::word_at_28(e, this)
        );
        let owner = e.mem.u32(FILE_MAP_OWNER);
        if !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_7040,
            crate::cell_refs::reference_lifecycle::modelloader_get_offset_3(
                e,
                crate::word_as(owner),
                crate::word_as(name),
                crate::word_as(model)
            )
        ) {
            let name = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0045_cd60,
                engine_core::typed::leaf::word_at_28(e, this)
            );
            let found = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_83e0,
                crate::cell_refs::model_loader_queue::fn_004483e0(
                    e,
                    crate::word_as(owner),
                    crate::word_as(name)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_b070,
                crate::cell_refs::operations::modelloader_initialize(
                    e,
                    crate::word_as(slot),
                    crate::word_as(found)
                )
            );
        }
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_c610,
        crate::dispatch::forward::modelloader_call_slot_28(e, crate::word_as(this))
    );
}

// Typed from 0043e580
pub fn queued_kf_construct(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    context: u32,
    anim_idle: Ptr,
    reference: Ptr,
) -> Ptr {
    const QUEUED_ANIM_IDLE_VTABLE: u32 = 0x0101_6a80;
    const P_QUEUED_FOR_REF: u32 = 0x38;
    const SP_ANIM_IDLE: u32 = 0x3c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_e0f0,
        crate::cell_refs::operations::queued_kf_queued_kf(
            e,
            crate::word_as(this),
            crate::word_as(name),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_ANIM_IDLE_VTABLE);
    e.mem
        .set_u32(this.byte_add(P_QUEUED_FOR_REF).addr(), reference.addr());
    let idle = this.byte_add(SP_ANIM_IDLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(idle), crate::word_as(anim_idle))
    );
    this
}

// Typed from 0043e630
pub fn queued_kf_destruct(e: &mut Engine, this: Ptr) {
    const SP_ANIM_IDLE: u32 = 0x3c;
    let idle = this.byte_add(SP_ANIM_IDLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(idle))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_e1b0,
        crate::cell_refs::operations::queued_file_entry_destruct(e, crate::word_as(this))
    );
}

// Typed from 0043e770
pub fn queued_anim_idle_check_finished(e: &mut Engine, this: Ptr) {
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_9110,
        crate::cell_refs::loader_members::task_state_at_least_4(e, crate::word_as(this))
    ) && engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_caa0,
        crate::cell_refs::methods::modelloader_test_finished_count_getter(e, crate::word_as(this))
    ) {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_d690,
            crate::cell_refs::operations::iomanager_add_post_process_task(e, crate::word_as(this))
        );
    }
}

// Typed from 0043e7b0
pub fn queued_anim_idle_post_process(e: &mut Engine, this: Ptr) {
    const SP_KF_MODEL: u32 = 0x30;
    const SP_ANIM_IDLE: u32 = 0x3c;
    const FILE_MAP_OWNER: u32 = 0x011c_3b3c;
    let model_slot = this.byte_add(SP_KF_MODEL);
    let idle_slot = this.byte_add(SP_ANIM_IDLE);
    if (!((Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, model_slot)
    )))
    .is_null()))
        && (!engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_9130,
            crate::cell_refs::loader_members::task_state_is_6(e, crate::word_as(this))
        ))
    {
        let model = Ptr::<()>::new(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, model_slot)
        ));
        let idle = Ptr::<()>::new(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, idle_slot)
        ));
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_6cd0,
            crate::animation::idle::anim_idle_loaded(
                e,
                crate::word_as(idle),
                crate::word_as(model)
            )
        );
    }
    let idle = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, idle_slot)
    ));
    let owner = e.mem.u32(FILE_MAP_OWNER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_e810,
        crate::cell_refs::methods::modelloader_set_offset(
            e,
            crate::word_as(Ptr::<()>::new(owner)),
            crate::word_as(idle)
        )
    );
}

// Typed from 0043e840
pub fn queued_anim_idle_cancel(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const SP_ANIM_IDLE: u32 = 0x3c;
    const FILE_MAP_OWNER: u32 = 0x011c_3b3c;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cb70,
        crate::lockfree::queued_files::cancel(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    let idle_slot = this.byte_add(SP_ANIM_IDLE);
    let idle = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, idle_slot)
    ));
    let owner = e.mem.u32(FILE_MAP_OWNER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_e810,
        crate::cell_refs::methods::modelloader_set_offset(
            e,
            crate::word_as(Ptr::<()>::new(owner)),
            crate::word_as(idle)
        )
    );
}

// Typed from 0043e8b0
pub fn modelloader_construct_6(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    context: u32,
    animation: Ptr,
    owner: Ptr,
) -> Ptr {
    const QUEUED_REPLACEMENT_KF_VTABLE: u32 = 0x0101_6ac0;
    const P_ANIM: u32 = 0x38;
    const P_OWNER: u32 = 0x3c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_e0f0,
        crate::cell_refs::operations::queued_kf_queued_kf(
            e,
            crate::word_as(this),
            crate::word_as(name),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_REPLACEMENT_KF_VTABLE);
    e.mem
        .set_u32(this.byte_add(P_ANIM).addr(), animation.addr());
    e.mem.set_u32(this.byte_add(P_OWNER).addr(), owner.addr());
    this
}

// Typed from 0043e920
pub fn modelloader_destruct_4(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_e1b0,
        crate::cell_refs::operations::queued_file_entry_destruct(e, crate::word_as(this))
    );
}

// Typed from 0043e940
pub fn queued_replacement_kf_finish(e: &mut Engine, this: Ptr) {
    const SP_KF_MODEL: u32 = 0x30;
    const P_OWNER: u32 = 0x3c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_e4b0,
        crate::cell_refs::operations::queued_kf_finish(e, crate::word_as(this))
    );
    let model_slot = this.byte_add(SP_KF_MODEL);
    if (!((Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, model_slot)
    )))
    .is_null()))
        && (!engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_9130,
            crate::cell_refs::loader_members::task_state_is_6(e, crate::word_as(this))
        ))
    {
        let owner = Ptr::<()>::new(e.mem.u32(this.byte_add(P_OWNER).addr()));
        if !owner.is_null() {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_e990,
                crate::cell_refs::lifecycle::modelloader_set_i_post_processing_child_count(
                    e,
                    crate::word_as(owner)
                )
            );
        }
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_d690,
            crate::cell_refs::operations::iomanager_add_post_process_task(e, crate::word_as(this))
        );
    }
}

// Typed from 0043e9b0
pub fn queued_replacement_kf_post_process(e: &mut Engine, this: Ptr) {
    const SP_KF_MODEL: u32 = 0x30;
    const P_ANIM: u32 = 0x38;
    const P_OWNER: u32 = 0x3c;
    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_9130,
        crate::cell_refs::loader_members::task_state_is_6(e, crate::word_as(this))
    ) {
        let model_slot = this.byte_add(SP_KF_MODEL);
        let model = Ptr::<()>::new(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, model_slot)
        ));
        let animation = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ANIM).addr()));
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_0fa0,
            crate::animation::anim_object::queue_kf_model(
                e,
                crate::word_as(animation),
                crate::word_as(model)
            )
        );
        let owner = Ptr::<()>::new(e.mem.u32(this.byte_add(P_OWNER).addr()));
        if !owner.is_null() {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_ea30,
                crate::cell_refs::operations::modelloader_update_task_state_at_least_4(
                    e,
                    crate::word_as(owner)
                )
            );
        }
    }
}

// Typed from 0043ea30
pub fn modelloader_update_task_state_at_least_4(e: &mut Engine, this: Ptr) {
    const I_POST_PROCESSED_CHILD_COUNT: u32 = 0x30;
    const I_POST_PROCESSING_CHILD_COUNT: u32 = 0x2c;
    const P_ANIM: u32 = 0x28;
    const FILE_MAP_OWNER: u32 = 0x011c_3b3c;
    let processed = e
        .mem
        .u32(this.byte_add(I_POST_PROCESSED_CHILD_COUNT).addr());
    e.mem.set_u32(
        this.byte_add(I_POST_PROCESSED_CHILD_COUNT).addr(),
        processed.wrapping_add(1),
    );
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_9110,
        crate::cell_refs::loader_members::task_state_at_least_4(e, crate::word_as(this))
    ) && engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_caa0,
        crate::cell_refs::methods::modelloader_test_finished_count_getter(e, crate::word_as(this))
    ) {
        let processing = e
            .mem
            .u32(this.byte_add(I_POST_PROCESSING_CHILD_COUNT).addr());
        let processed = e
            .mem
            .u32(this.byte_add(I_POST_PROCESSED_CHILD_COUNT).addr());
        if processing == processed {
            let animation = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ANIM).addr()));
            let loader = e.mem.u32(FILE_MAP_OWNER);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_ea90,
                crate::cell_refs::methods::modelloader_set_offset_2(
                    e,
                    crate::word_as(Ptr::<()>::new(loader)),
                    crate::word_as(animation)
                )
            );
        }
    }
}

// Typed from 0043eac0
pub fn queued_replacement_kf_list_cancel(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const P_ANIM: u32 = 0x28;
    const FILE_MAP_OWNER: u32 = 0x011c_3b3c;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cb70,
        crate::lockfree::queued_files::cancel(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    let animation = Ptr::<()>::new(e.mem.u32(this.byte_add(P_ANIM).addr()));
    let loader = e.mem.u32(FILE_MAP_OWNER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_ea90,
        crate::cell_refs::methods::modelloader_set_offset_2(
            e,
            crate::word_as(Ptr::<()>::new(loader)),
            crate::word_as(animation)
        )
    );
}

// Typed from 0043ec20
pub fn queued_head_queue_me(e: &mut Engine, this: Ptr) {
    const P_NPC: u32 = 0x28;
    const SLOT: u32 = 0x28;
    let key = u32::from(typed_call!(
        super::FAMILY,
        0x0043_cc60,
        super::model_requests::task_priority_byte(e, this.cast())
    ));
    let npc = Ptr::<()>::new(e.mem.u32(this.byte_add(P_NPC).addr()));
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_7150,
        crate::facegen::model_files::queue_face(
            e,
            crate::word_as(npc),
            crate::word_as(key),
            crate::word_as(this)
        )
    );
    e.vcall(this.addr(), SLOT, &args![]);
}

// Typed from 0043ec60
pub fn queued_head_check_finished(e: &mut Engine, this: Ptr) {
    const TASK_QUEUE: u32 = 0x0120_2d98;
    const SLOT: u32 = 0x48;
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_caa0,
        crate::cell_refs::methods::modelloader_test_finished_count_getter(e, crate::word_as(this))
    ) {
        if engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0069_b080,
            crate::pathing::vertex_map::map_is_empty(e, crate::word_as(this))
        ) {
            let queue = e.mem.u32(TASK_QUEUE);
            e.vcall(queue, SLOT, &args![this]);
        } else {
            engine_core::typed_call!(
                crate::lockfree::FAMILY,
                0x00c3_c930,
                crate::lockfree::queued_files::check_finished(e, crate::word_as(this))
            );
        }
    }
}

// Typed from 0043eff0
pub fn queued_helmet_post_process(e: &mut Engine, this: Ptr) {
    typed_call!(
        super::FAMILY,
        0x0043_fb80,
        super::model_requests::queued_helmet_attach(e, this.cast())
    );
}

// Typed from 0043f1f0
pub fn modelloader_invoke_set_flag_bit_1(e: &mut Engine, this: Ptr, flag: u8) {
    const C_FLAGS: u32 = 0x120;
    let flags = this.byte_add(C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_ae20, crate::cell_refs::components::modelloader_clear(e, crate::word_as(u32::from(flag)), crate::word_as(flags)); words u32::from(flag), flags);
}

// Typed from 0043f2b0
pub fn queued_helmet_finish(e: &mut Engine, this: Ptr) {
    const QUEUED_FILE_PARENT_OFFSET: u32 = 0x1c;
    let parent = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(QUEUED_FILE_PARENT_OFFSET))
    ));
    if parent.is_null()
        && (!engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_9130,
            crate::cell_refs::loader_members::task_state_is_6(e, crate::word_as(this))
        ))
    {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_d690,
            crate::cell_refs::operations::iomanager_add_post_process_task(e, crate::word_as(this))
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_c610,
        crate::dispatch::forward::modelloader_call_slot_28(e, crate::word_as(this))
    );
}

// Typed from 0043fad0
pub fn ni_pointer_address_of_offset(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_BC: u32 = 0xbc;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_BC))
    ))
}

// Typed from 0043fb10
pub fn queued_helmet_cancel(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const P_REF: u32 = 0x11c;
    const FILE_MAP_OWNER: u32 = 0x011c_3b3c;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cb70,
        crate::lockfree::queued_files::cancel(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
    let loader = e.mem.u32(FILE_MAP_OWNER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fb50,
        crate::cell_refs::methods::modelloader_set_offset_3(
            e,
            crate::word_as(Ptr::<()>::new(loader)),
            crate::word_as(reference)
        )
    );
}

// Typed from 004404c0
pub fn modelloader_construct_7(e: &mut Engine, this: Ptr, reference: Ptr, node: Ptr) -> Ptr {
    const ATTACH_DISTANT_3D_TASK_VTABLE: u32 = 0x0101_6bec;
    const P_REF: u32 = 0x18;
    const SP_NODE: u32 = 0x1c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_0540,
        crate::cell_refs::operations::io_task_construct(e, crate::word_as(this), 0u32)
    );
    e.mem.set_u32(this.addr(), ATTACH_DISTANT_3D_TASK_VTABLE);
    e.mem.set_u32(this.byte_add(P_REF).addr(), reference.addr());
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(SP_NODE)),
            crate::word_as(node)
        )
    );
    this
}

// Typed from 00440540
pub fn io_task_construct(e: &mut Engine, this: Ptr, priority: u32) -> Ptr {
    const IO_TASK_VTABLE: u32 = 0x0101_6c10;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_9090,
        crate::cell_refs::loader_members::task_new(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), IO_TASK_VTABLE);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_05b0, crate::cell_refs::operations::modelloader_invoke(e, crate::word_as(this), crate::word_as(priority.to_le_bytes()[0])); words this, priority.to_le_bytes()[0]);
    this
}

// Typed from 004405b0
pub fn modelloader_invoke(e: &mut Engine, this: Ptr, priority: u8) {
    typed_call!(
        super::FAMILY,
        0x0044_05d0,
        super::model_requests::set_task_priority(e, this.cast(), priority)
    );
}

// Typed from 004406b0
pub fn io_task_destruct(e: &mut Engine, this: Ptr) {
    const SP_NODE: u32 = 0x1c;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.byte_add(SP_NODE)))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0044_0640,
        crate::dispatch::forward::modelloader_forward_io_task_base_destruct(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 004408f0
pub fn queued_reference_cancel(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const SP_ATTACH_DISTANT3_D_TASK: u32 = 0x38;
    const SP_CLONED3_D: u32 = 0x34;
    const P_REF: u32 = 0x28;
    const SLOT: u32 = 0x1cc;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    let attach_slot = this.byte_add(SP_ATTACH_DISTANT3_D_TASK);
    let attach_task = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, attach_slot)
    );
    if attach_task != 0 {
        let attach_task = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, attach_slot)
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_9170,
            crate::cell_refs::loader_members::task_set_state_6(e, crate::word_as(attach_task))
        );
    }
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cb70,
        crate::lockfree::queued_files::cancel(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    let cloned_slot = this.byte_add(SP_CLONED3_D);
    let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, cloned_slot)
    )) != 0
    {
        let cloned = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, cloned_slot)
        );
        engine_core::typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_1080,
            crate::refr_3d::set_3d::tes_object_refr_set_3d_very_simple(
                e,
                crate::word_as(reference),
                crate::word_as(cloned)
            )
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(cloned_slot),
                engine_core::Ptr::new(0)
            )
        );
        e.vcall(reference.addr(), SLOT, &args![0u32, 0u32]);
    }
    let loader = e.mem.u32(MODEL_LOADER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_09e0,
        crate::cell_refs::attach::reference_done(
            e,
            crate::word_as(loader),
            crate::word_as(reference)
        )
    );
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
    );
    if cell != 0 {
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_0a10,
            crate::cell_refs::attach::queued_count_down(e, crate::word_as(cell))
        );
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_2350,
            crate::cell_refs::queue::is_3d_critical(e, crate::word_as(reference))
        ) {
            let cell = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_0a50,
                crate::cell_refs::attach::critical_count_down(e, crate::word_as(cell))
            );
        }
    }
}

// Typed from 00440dc0
pub fn queued_reference_get_description(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> bool {
    const P_REF: u32 = 0x28;
    const SLOT: u32 = 0x130;
    const QUEUED_REF_FORMAT: u32 = 0x0101_6c30;
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_9130,
        crate::cell_refs::loader_members::task_state_is_6(e, crate::word_as(this))
    ) {
        return false;
    }
    let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    let type_name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_0e30,
        crate::cell_refs::reference_updates::modelloader_get_c_form_type(
            e,
            crate::word_as(Ptr::<()>::new(form))
        )
    );
    let form_id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, reference)
    );
    let text = e.vcall(reference.addr(), SLOT, &args![]).u32();
    e.call(
        0x0040_6d00,
        &args![buffer, size, QUEUED_REF_FORMAT, text, form_id, type_name],
    );
    true
}

// Typed from 00440e50
pub fn modelloader_construct_8(e: &mut Engine, this: Ptr, reference: Ptr, context: u32) -> Ptr {
    const QUEUED_TREE_VTABLE: u32 = 0x0101_6c5c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fd40,
        crate::cell_refs::methods::modelloader_construct(
            e,
            crate::word_as(this),
            crate::word_as(reference),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_TREE_VTABLE);
    this
}

// Typed from 00440eb0
pub fn modelloader_destruct_5(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fe40,
        crate::cell_refs::methods::queued_file_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 004411d0
pub fn modelloader_construct_9(e: &mut Engine, this: Ptr, reference: Ptr, context: u32) -> Ptr {
    const QUEUED_ACTOR_VTABLE: u32 = 0x0101_6ca4;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fd40,
        crate::cell_refs::methods::modelloader_construct(
            e,
            crate::word_as(this),
            crate::word_as(reference),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_ACTOR_VTABLE);
    this
}

// Typed from 00441200
pub fn queued_actor_queue_me(e: &mut Engine, this: Ptr) {
    const P_REF: u32 = 0x28;
    const SLOT: u32 = 0x260;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    const SPECIAL_REFERENCE: u32 = 0x011d_ea3c;
    let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
    e.vcall(reference.addr(), SLOT, &args![]);
    let old_flag = e
        .call(0x0043_c130, &args![Ptr::<()>::new(e.mem.u32(MODEL_LOADER))])
        .u8();
    let loader = e.mem.u32(MODEL_LOADER);
    if reference.addr() != e.mem.u32(SPECIAL_REFERENCE)
        && (engine_core::typed_call!(crate::ai::FAMILY, 0x0093_6ef0, crate::ai::actor_step::within_notice_limit(e, crate::word_as(reference)); registers reference).u32() == 0)
    {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_1290, crate::cell_refs::reference_updates::modelloader_get_tls_queued_flag_2(e, crate::word_as(Ptr::<()>::new(loader)), crate::word_as(1u8)); words Ptr::<()>::new(loader), 1u8);
    }
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008b_7b70,
        crate::ai::actor_locomotion::is_hurt(e, crate::word_as(reference))
    ) {
        engine_core::typed_call!(crate::ai::FAMILY, 0x008b_7360, crate::ai::actor_locomotion::reload_locomotion(e, crate::word_as(reference), 1u8, crate::word_as(this)); words reference, 1u32, this);
    }
    typed_call!(
        super::FAMILY,
        0x0043_fed0,
        super::model_requests::queued_reference_queue_me(e, this.cast())
    );
    let loader = e.mem.u32(MODEL_LOADER);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_1290, crate::cell_refs::reference_updates::modelloader_get_tls_queued_flag_2(e, crate::word_as(Ptr::<()>::new(loader)), crate::word_as(old_flag)); words Ptr::<()>::new(loader), old_flag);
}

// Typed from 00441440
pub fn modelloader_construct_10(e: &mut Engine, this: Ptr, reference: Ptr, context: u32) -> Ptr {
    const QUEUED_CHARACTER_VTABLE: u32 = 0x0101_6cec;
    const SP_QUEUED_HEAD: u32 = 0x40;
    const SP_QUEUED_HELMET: u32 = 0x44;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_11d0,
        crate::cell_refs::operations::modelloader_construct_9(
            e,
            crate::word_as(this),
            crate::word_as(reference),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_CHARACTER_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_8cb0,
        crate::forms::fallout_shared::store_counted(
            e,
            crate::word_as(this.byte_add(SP_QUEUED_HEAD)),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_8cb0,
        crate::forms::fallout_shared::store_counted(
            e,
            crate::word_as(this.byte_add(SP_QUEUED_HELMET)),
            0u32
        )
    );
    this
}

// Typed from 004414f0
pub fn queued_reference_destruct(e: &mut Engine, this: Ptr) {
    const SP_QUEUED_HELMET: u32 = 0x44;
    const SP_QUEUED_HEAD: u32 = 0x40;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_cbf0,
        crate::cell_refs::queue::task_pointer_release(
            e,
            crate::word_as(this.byte_add(SP_QUEUED_HELMET))
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_cbf0,
        crate::cell_refs::queue::task_pointer_release(
            e,
            crate::word_as(this.byte_add(SP_QUEUED_HEAD))
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_0eb0,
        crate::cell_refs::operations::modelloader_destruct_5(e, crate::word_as(this))
    );
}

// Typed from 004418b0
pub fn modelloader_call_member_reference_query(e: &mut Engine, this: Ptr) {
    const P_REF: u32 = 0x28;
    const SP_QUEUED_HEAD: u32 = 0x40;
    const SP_QUEUED_HELMET: u32 = 0x44;
    let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
    let answer = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_9f90,
        crate::scripts::fields::tesscriptfunctions_read_u32_at_1b4(e, crate::word_as(reference))
    );
    let head_slot = this.byte_add(SP_QUEUED_HEAD);
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, head_slot)
    )) != 0
    {
        let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
        let head = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, head_slot)
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_ed90,
            crate::cell_refs::reference_lifecycle::modelloader_update_memory_context_enter(
                e,
                crate::word_as(head),
                crate::word_as(reference),
                crate::word_as(answer)
            )
        );
    }
    let helmet_slot = this.byte_add(SP_QUEUED_HELMET);
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, helmet_slot)
    )) != 0
    {
        let helmet = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, helmet_slot)
        );
        typed_call!(
            super::FAMILY,
            0x0043_fb80,
            super::model_requests::queued_helmet_attach(e, Ptr::new(helmet))
        );
    }
}

// Typed from 00441920
pub fn modelloader_construct_11(e: &mut Engine, this: Ptr, reference: Ptr, context: u32) -> Ptr {
    const QUEUED_CREATURE_VTABLE: u32 = 0x0101_6d34;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_11d0,
        crate::cell_refs::operations::modelloader_construct_9(
            e,
            crate::word_as(this),
            crate::word_as(reference),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_CREATURE_VTABLE);
    this
}

// Typed from 00441980
pub fn modelloader_destruct_6(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_0eb0,
        crate::cell_refs::operations::modelloader_destruct_5(e, crate::word_as(this))
    );
}

// Typed from 00441b20
pub fn modelloader_construct_12(e: &mut Engine, this: Ptr, context: u32) -> Ptr {
    const SPECIAL_REFERENCE: u32 = 0x011d_ea3c;
    const QUEUED_PLAYER_VTABLE: u32 = 0x0101_6d7c;
    let player = Ptr::<()>::new(e.mem.u32(SPECIAL_REFERENCE));
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_1440,
        crate::cell_refs::operations::modelloader_construct_10(
            e,
            crate::word_as(this),
            crate::word_as(player),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_PLAYER_VTABLE);
    this
}

// Typed from 00441b80
pub fn modelloader_destruct_7(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_14f0,
        crate::cell_refs::operations::queued_reference_destruct(e, crate::word_as(this))
    );
}

// Typed from 00441f80
pub fn modelloader_construct_13(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    context: u32,
    file_kind: u32,
) -> Ptr {
    const QUEUED_FACE_GEN_FILE_VTABLE: u32 = 0x0101_6e1c;
    const SP_FACE_GEN_MODEL: u32 = 0x38;
    const SP_MODEL_MESH_DATA: u32 = 0x3c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_1c50,
        crate::cell_refs::methods::modelloader_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(name),
            crate::word_as(context),
            crate::word_as(file_kind)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_FACE_GEN_FILE_VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(SP_FACE_GEN_MODEL)),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b270,
        crate::cell_refs::operations::modelloader_construct_16(
            e,
            crate::word_as(this.byte_add(SP_MODEL_MESH_DATA)),
            engine_core::Ptr::new(0)
        )
    );
    this
}

// Typed from 00442040
pub fn queued_file_load_destruct(e: &mut Engine, this: Ptr) {
    const SP_MODEL_MESH_DATA: u32 = 0x3c;
    const SP_FACE_GEN_MODEL: u32 = 0x38;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b2c0,
        crate::cell_refs::operations::modelloader_destruct_10(
            e,
            crate::word_as(this.byte_add(SP_MODEL_MESH_DATA))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.byte_add(SP_FACE_GEN_MODEL)))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_1d20,
        crate::cell_refs::methods::modelloader_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 004420b0
pub fn queued_file_load_construct(e: &mut Engine, this: Ptr, file: Ptr, context: u32) -> Ptr {
    const QUEUED_FACE_GEN_FILE_VTABLE: u32 = 0x0101_6e1c;
    const SP_FACE_GEN_MODEL: u32 = 0x38;
    const SP_MODEL_MESH_DATA: u32 = 0x3c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_1d80,
        crate::cell_refs::methods::queued_file_entry_construct(
            e,
            crate::word_as(this),
            crate::word_as(file),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_FACE_GEN_FILE_VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(SP_FACE_GEN_MODEL)),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b270,
        crate::cell_refs::operations::modelloader_construct_16(
            e,
            crate::word_as(this.byte_add(SP_MODEL_MESH_DATA)),
            engine_core::Ptr::new(0)
        )
    );
    this
}

// Typed from 00442130
pub fn queued_file_load_construct_2(
    e: &mut Engine,
    this: Ptr,
    face_model: Ptr,
    mesh_data: Ptr,
) -> Ptr {
    const ARGUMENT: u32 = 5;
    const QUEUED_FACE_GEN_FILE_VTABLE: u32 = 0x0101_6e1c;
    const SP_FACE_GEN_MODEL: u32 = 0x38;
    const SP_MODEL_MESH_DATA: u32 = 0x3c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_1d80,
        crate::cell_refs::methods::queued_file_entry_construct(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::NULL),
            crate::word_as(ARGUMENT)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_FACE_GEN_FILE_VTABLE);
    let model_slot = this.byte_add(SP_FACE_GEN_MODEL);
    let mesh_slot = this.byte_add(SP_MODEL_MESH_DATA);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(model_slot),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b270,
        crate::cell_refs::operations::modelloader_construct_16(
            e,
            crate::word_as(mesh_slot),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(model_slot),
            crate::word_as(face_model)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b300,
        crate::cell_refs::operations::modelloader_initialize_3(
            e,
            crate::word_as(mesh_slot),
            crate::word_as(mesh_data)
        )
    );
    this
}

// Typed from 00443aa0
pub fn modelloader_call_member_task_pointer_assign(e: &mut Engine, this: Ptr, parent: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    let slot = this.byte_add(FIELD_1C);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x006f_74f0,
        crate::cell_refs::queue::task_pointer_assign(
            e,
            crate::word_as(slot),
            crate::word_as(parent)
        )
    );
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, slot)
    )) != 0
    {
        let parent = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, slot)
        );
        engine_core::typed_call!(
            crate::lockfree::FAMILY,
            0x00c3_c700,
            crate::lockfree::queued_files::add_child(
                e,
                crate::word_as(parent),
                crate::word_as(this)
            )
        );
    }
}

// Typed from 00446dc0
pub fn modelloader_query_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_28: u32 = 0x28;
    let thread = e.mem.u32(this.addr() + FIELD_28);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6de0,
        crate::cell_refs::methods::modelloader_get_offset_5(
            e,
            crate::word_as(Ptr::<()>::new(thread))
        )
    )
}

// Typed from 00446e30
pub fn modelloader_read_global(e: &mut Engine) {
    const LOADER: u32 = 0x011c_3b3c;
    let loader = e.mem.u32(LOADER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6cb0,
        crate::cell_refs::reference_lifecycle::modelloader_update_task_manager_task_count(
            e,
            crate::word_as(Ptr::<()>::new(loader))
        )
    );
}

// Typed from 00446f00
pub fn modelloader_read_global_2(e: &mut Engine) -> u32 {
    const LOADER: u32 = 0x011c_3b3c;
    let loader = e.mem.u32(LOADER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6dc0,
        crate::cell_refs::operations::modelloader_query_offset(
            e,
            crate::word_as(Ptr::<()>::new(loader))
        )
    )
}

// Typed from 00446f10
pub fn modelloader_read_global_3(e: &mut Engine) {
    const LOADER: u32 = 0x011c_3b3c;
    let loader = e.mem.u32(LOADER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6f20,
        crate::cell_refs::operations::modelloader_invoke_offset(
            e,
            crate::word_as(Ptr::<()>::new(loader))
        )
    );
}

// Typed from 00446f20
pub fn modelloader_invoke_offset(e: &mut Engine, this: Ptr) {
    const FIELD_28: u32 = 0x28;
    let thread = e.mem.u32(this.addr() + FIELD_28);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6f40,
        crate::cell_refs::operations::modelloader_invoke_current_thread_id(
            e,
            crate::word_as(Ptr::<()>::new(thread))
        )
    );
}

// Typed from 00446f40
pub fn modelloader_invoke_current_thread_id(e: &mut Engine, this: Ptr) {
    let thread_id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    );
    if thread_id
        != engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fc90,
            crate::dispatch::refs::current_thread(e)
        )
    {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6f70,
            crate::cell_refs::lifecycle::modelloader_invoke_clone_thread_call_first(e,this); inline
        );
    }
}

// Typed from 00446f90
pub fn modelloader_read_global_4(e: &mut Engine) {
    const LOADER: u32 = 0x011c_3b3c;
    let loader = e.mem.u32(LOADER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6fa0,
        crate::cell_refs::operations::modelloader_invoke_offset_2(
            e,
            crate::word_as(Ptr::<()>::new(loader))
        )
    );
}

// Typed from 00446fa0
pub fn modelloader_invoke_offset_2(e: &mut Engine, this: Ptr) {
    const FIELD_28: u32 = 0x28;
    let thread = e.mem.u32(this.addr() + FIELD_28);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6fc0,
        crate::cell_refs::operations::modelloader_invoke_current_thread_id_2(
            e,
            crate::word_as(Ptr::<()>::new(thread))
        )
    );
}

// Typed from 00446fc0
pub fn modelloader_invoke_current_thread_id_2(e: &mut Engine, this: Ptr) {
    let thread_id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    );
    if thread_id
        != engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fc90,
            crate::dispatch::refs::current_thread(e)
        )
    {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6ff0,
            crate::cell_refs::lifecycle::modelloader_invoke_clone_thread_call_first_2(
                e,
                crate::word_as(this)
            )
        );
    }
}

// Typed from 004489b0
pub fn model_loader_load_addon_nodes(e: &mut Engine, this: Ptr, object: Ptr, node: u32) {
    if node == 0 {
        return;
    }
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_8a80,
        crate::cell_refs::fields::modelloader_read_addon_node_name(e)
    );
    let extra = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_bdd0,
        crate::scene::extra::get_extra_data(e, crate::word_as(node), crate::word_as(name))
    )
    .addr();
    if (((extra != 0) && (!object.is_null()))
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_8a40,
            crate::cell_refs::operations::modelloader_test_argument(
                e,
                crate::word_as(Ptr::<()>::new(extra))
            )
        ))
        && (!engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_8a20,
            crate::cell_refs::fields::modelloader_test_bit_7_at_8(e, crate::word_as(object))
        ))
    {
        typed_call!(
            super::FAMILY,
            0x0044_8a90,
            super::model_requests::model_loader_load_addons(e, this, node)
        );
    }
}

// Typed from 00448a40
pub fn modelloader_test_argument(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x10;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_8a60,
        crate::cell_refs::methods::modelloader_get_offset_6(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    ) != 0
}

// Typed from 0044afe0
pub fn modelloader_construct_14(e: &mut Engine, this: Ptr, object: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), object.addr());
    if e.mem.u32(this.addr()) != 0 {
        let held = Ptr::<()>::new(e.mem.u32(this.addr()));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_b010,
            crate::cell_refs::lifecycle::modelloader_call_member_interlocked_increment(
                e,
                crate::word_as(held)
            )
        );
    }
    this
}

// Typed from 0044b030
pub fn modelloader_destruct_8(e: &mut Engine, this: Ptr) {
    let held = e.mem.u32(this.addr());
    if held != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_b050,
            crate::cell_refs::lifecycle::modelloader_call_member_interlocked_decrement(
                e,
                crate::word_as(Ptr::<()>::new(held))
            )
        );
    }
}

// Typed from 0044b070
pub fn modelloader_initialize(e: &mut Engine, this: Ptr, object: Ptr) -> Ptr {
    if e.mem.u32(this.addr()) != object.addr() {
        let old = e.mem.u32(this.addr());
        if old != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_b050,
                crate::cell_refs::lifecycle::modelloader_call_member_interlocked_decrement(
                    e,
                    crate::word_as(Ptr::<()>::new(old))
                )
            );
        }
        e.mem.set_u32(this.addr(), object.addr());
        let new = e.mem.u32(this.addr());
        if new != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_b010,
                crate::cell_refs::lifecycle::modelloader_call_member_interlocked_increment(
                    e,
                    crate::word_as(Ptr::<()>::new(new))
                )
            );
        }
    }
    this
}

// Typed from 0044b0c0
pub fn modelloader_construct_15(e: &mut Engine, this: Ptr, file: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), file.addr());
    if e.mem.u32(this.addr()) != 0 {
        let held = Ptr::<()>::new(e.mem.u32(this.addr()));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_b0f0,
            crate::cell_refs::reference_lifecycle::modelloader_invoke_interlocked_increment(
                e,
                crate::word_as(held)
            )
        );
    }
    this
}

// Typed from 0044b160
pub fn modelloader_destruct_9(e: &mut Engine, this: Ptr) {
    let held = e.mem.u32(this.addr());
    if held != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_b180,
            crate::cell_refs::reference_lifecycle::modelloader_release(
                e,
                crate::word_as(Ptr::<()>::new(held))
            )
        );
    }
}

// Typed from 0044b220
pub fn modelloader_initialize_2(e: &mut Engine, this: Ptr, file: Ptr) -> Ptr {
    if e.mem.u32(this.addr()) != file.addr() {
        let old = e.mem.u32(this.addr());
        if old != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_b180,
                crate::cell_refs::reference_lifecycle::modelloader_release(
                    e,
                    crate::word_as(Ptr::<()>::new(old))
                )
            );
        }
        e.mem.set_u32(this.addr(), file.addr());
        let new = e.mem.u32(this.addr());
        if new != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_b0f0,
                crate::cell_refs::reference_lifecycle::modelloader_invoke_interlocked_increment(
                    e,
                    crate::word_as(Ptr::<()>::new(new))
                )
            );
        }
    }
    this
}

// Typed from 0044b270
pub fn modelloader_construct_16(e: &mut Engine, this: Ptr, object: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), object.addr());
    if e.mem.u32(this.addr()) != 0 {
        let held = Ptr::<()>::new(e.mem.u32(this.addr()));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_b2a0,
            crate::cell_refs::lifecycle::modelloader_call_member_interlocked_increment_2(
                e,
                crate::word_as(held)
            )
        );
    }
    this
}

// Typed from 0044b2c0
pub fn modelloader_destruct_10(e: &mut Engine, this: Ptr) {
    let held = e.mem.u32(this.addr());
    if held != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_b2e0,
            crate::cell_refs::lifecycle::modelloader_call_member_interlocked_decrement_2(
                e,
                crate::word_as(Ptr::<()>::new(held))
            )
        );
    }
}

// Typed from 0044b300
pub fn modelloader_initialize_3(e: &mut Engine, this: Ptr, object: Ptr) -> Ptr {
    if e.mem.u32(this.addr()) != object.addr() {
        let old = e.mem.u32(this.addr());
        if old != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_b2e0,
                crate::cell_refs::lifecycle::modelloader_call_member_interlocked_decrement_2(
                    e,
                    crate::word_as(Ptr::<()>::new(old))
                )
            );
        }
        e.mem.set_u32(this.addr(), object.addr());
        let new = e.mem.u32(this.addr());
        if new != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_b2a0,
                crate::cell_refs::lifecycle::modelloader_call_member_interlocked_increment_2(
                    e,
                    crate::word_as(Ptr::<()>::new(new))
                )
            );
        }
    }
    this
}

// Typed from 0044f4f0
pub fn modelloader_destruct_11(e: &mut Engine, this: Ptr) {
    const INI_COLLECTION_VTABLE: u32 = 0x0101_7720;
    const SLOT: u32 = 8;
    e.mem.set_u32(this.addr(), INI_COLLECTION_VTABLE);
    let instance = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_f560,
        crate::cell_refs::operations::modelloader_read_global_5(e)
    ))
    .ptr::<()>();
    e.vcall(instance.addr(), SLOT, &args![this]);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4950,
        crate::magic::effect_processing::effectitem_destruct(e, crate::word_as(this))
    );
}

// Typed from 0044f560
pub fn modelloader_read_global_5(e: &mut Engine) -> Ptr {
    const SETTINGS_INSTANCE: u32 = 0x011f_96a0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_f570,
        crate::cell_refs::operations::ensure_ini_collection(e)
    );
    Ptr::<()>::new(e.mem.u32(SETTINGS_INSTANCE))
}

// Typed from 0044f570
/// Lazily construct the INI setting collection. A failed allocation permits a retry.
pub fn ensure_ini_collection(e: &mut Engine) {
    const INSTANCE: u32 = 0x011f_96a0;
    if e.global::<u32>(INSTANCE) != 0 {
        return;
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x114)
    );
    let created = if block.is_null() {
        0
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_f600,
            modelloader_construct_17(e, block)
        )
        .addr()
    };
    e.set_global(INSTANCE, created);
}

// Typed from 0044f600
pub fn modelloader_construct_17(e: &mut Engine, this: Ptr) -> Ptr {
    const SETTINGS_DERIVED_VTABLE: u32 = 0x0101_772c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_f700,
        crate::cell_refs::lifecycle::modelloader_construct_6(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), SETTINGS_DERIVED_VTABLE);
    this
}

// Typed from 00450d00
pub fn tes_destruct(e: &mut Engine, this: Ptr) {
    const P_WATER_SYSTEM: u32 = 0x64;
    let water_system = Ptr::<()>::new(e.mem.u32(this.byte_add(P_WATER_SYSTEM).addr()));
    if !water_system.is_null() {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_0d50,
            crate::cell_refs::destroy::tes_scalar_deleting_destructor_5(
                e,
                crate::word_as(water_system),
                1u32
            )
        );
    }
    e.mem.set_u32(
        this.byte_add(P_WATER_SYSTEM).addr(),
        (Ptr::<()>::NULL).addr(),
    );
}

// Typed from 0049ec80
pub fn bgsautowater_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x0101_e07c;
    const STEP: u32 = 0x18;
    const STEP_2: u32 = 0x1c;
    const STEP_3: u32 = 0x20;
    const ARGUMENT: u16 = 4;
    const ARGUMENT_2: u16 = 3;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9260,
        crate::cell_refs::lifecycle::ni_property_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), RECORD);
    e.mem.set_u16(this.addr().wrapping_add(STEP), 0);
    e.mem.set_u32(this.addr().wrapping_add(STEP_2), 0);
    e.mem.set_u32(this.addr().wrapping_add(STEP_3), u32::MAX);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0049_ed90, crate::dispatch::forward::bgsautowater_forward(e, crate::word_as(this), crate::word_as(0u8)); words this, 0u8);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0049_edb0, crate::dispatch::forward::bgsautowater_forward_2(e, crate::word_as(this), crate::word_as(ARGUMENT)); words this, ARGUMENT);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_3fb0, crate::cell_refs::tesland::fn_00533fb0(e, crate::word_as(this), crate::word_as(0u32)); words this, 0u32);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0049_ee10, crate::dispatch::forward::bgsautowater_forward_4(e, crate::word_as(this), crate::word_as(0u16)); words this, 0u16);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0049_ede0, crate::dispatch::forward::bgsautowater_forward_3(e, crate::word_as(this), crate::word_as(ARGUMENT_2)); words this, ARGUMENT_2);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0049_ee30, crate::dispatch::forward::bgsautowater_forward_5(e, crate::word_as(this), crate::word_as(0u16)); words this, 0u16);
    this
}

// Typed from 0049ee60
pub fn bgsautowater_invoke(e: &mut Engine, this: Ptr, value: u8) {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0049_ee80, crate::dispatch::forward::bgsautowater_forward_6(e, crate::word_as(this), crate::word_as(value)); words this, value);
}

// Typed from 0049f190
pub fn bgsautowater_test_argument_4(e: &mut Engine, array: Ptr, comparison_value: u32) -> bool {
    const ARGUMENT_4: u32 = 0x0049_f830;
    let index = e
        .call(
            0x0049_f7d0,
            &args![array, comparison_value, 0u32, ARGUMENT_4],
        )
        .u32();
    index != u32::MAX
}

// Typed from 0049f640
pub fn bgsautowater_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x0101_e128;
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0049_fbf0,
        crate::cell_refs::reference_queries::bgsautowater_update_array_set_size_2(
            e,
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    this
}

// Typed from 0049fe20
pub fn bgs_decal_manager_destruct(e: &mut Engine, this: Ptr) {
    const NI_POINTER: u32 = 0x011c_58e0;
    const FIELD_8: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_2bc0,
        crate::havok::decal_caster::clear_cached_casters(e)
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(NI_POINTER),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_4650,
        crate::forms::record_values::update_free_node(e, crate::word_as(base + FIELD_8))
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x004e_d900,
        crate::main_unit::script_profiler::ni_t_pointer_list_base_remove_all(
            e,
            crate::word_as(base + FIELD_14)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + FIELD_20),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + FIELD_24),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + FIELD_24))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + FIELD_20))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1a30,
        crate::cell_refs::operations::bgsdecalmanager_destruct(e, crate::word_as(base + FIELD_14))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0049_fe00,
        crate::dispatch::forward::forward(e, crate::word_as(Ptr::<()>::new(base + FIELD_8)))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base))
    );
}

// Typed from 0049fef0
pub fn initialize_globals(e: &mut Engine) -> Ptr {
    const INSTANCE: u32 = 0x011c_57f8;
    const ARGUMENT: u32 = 0x28;
    if e.mem.u32(INSTANCE) == 0 {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
        )
        .addr();
        let instance = if block == 0 {
            0u32
        } else {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0049_fcd0,
                crate::cell_refs::methods::bgs_decal_manager_construct(
                    e,
                    crate::word_as(Ptr::<()>::new(block))
                )
            )
            .addr()
        };
        e.mem.set_u32(INSTANCE, instance);
    }
    Ptr::<()>::new(e.mem.u32(INSTANCE))
}

// Typed from 0049ff80
pub fn initialize_globals_2(e: &mut Engine) {
    const INSTANCE: u32 = 0x011c_57f8;
    let instance = e.mem.u32(INSTANCE);
    if instance != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0049_ffc0,
            crate::cell_refs::destroy::scalar_deleting_destructor_8(
                e,
                crate::word_as(Ptr::<()>::new(instance)),
                1u32
            )
        );
    }
    e.mem.set_u32(INSTANCE, 0u32);
}

// Typed from 0049fff0
pub fn bgs_decal_manager_invoke_in_order(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0010,
        crate::cell_refs::methods::initialize_globals_counter(e)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0030,
        crate::cell_refs::bgsdecalmanager::bgs_decal_manager_update_simple_decals(
            e,
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_03f0,
        crate::cell_refs::bgsdecalmanager::fn_004a03f0(e, crate::word_as(this))
    );
}

// Typed from 004a0dd0
pub fn bgsdecalmanager_invoke_text_set_screen_space_camera_data(
    e: &mut Engine,
    this: Ptr,
    camera_data: u32,
) {
    const TEXT_SET_SCREEN_SPACE_CAMERA_DATA: u32 = 0x0101_e2c8;
    const SLOT: u32 = 0x190;
    if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_0e10, crate::cell_refs::operations::bgsdecalmanager_test_offset(e, crate::word_as(this), crate::word_as(TEXT_SET_SCREEN_SPACE_CAMERA_DATA), crate::word_as(1u8)); words this, TEXT_SET_SCREEN_SPACE_CAMERA_DATA, 1u8)
    {
        e.vcall(this.addr(), SLOT, &args![camera_data]);
    }
}

// Typed from 004a0e10
pub fn bgsdecalmanager_test_offset(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    expected: u8,
) -> bool {
    const FIELD_208: u32 = 0x208;
    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0e50,
        crate::cell_refs::methods::bgsdecalmanager_get_offset(e, crate::word_as(this))
    ) {
        return false;
    }
    (e.mem.u8(this.addr() + FIELD_208)) == expected
}

// Typed from 004a1a30
pub fn bgsdecalmanager_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_47b0,
        crate::cell_refs::lifecycle::bgsdecalmanager_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 004a3a70
pub fn bgsdecalmanager_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const COLLECTOR_VTABLE: u32 = 0x0101_e588;
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3b30,
        crate::cell_refs::operations::bgsdecalmanager_construct_2(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), COLLECTOR_VTABLE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4730,
        crate::cell_refs::lifecycle::bgsdecalmanager_construct(
            e,
            crate::word_as(this.byte_add(FIELD_10)),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3b70,
        crate::cell_refs::operations::bgsdecalmanager_invoke_hit_array_constructor(
            e,
            crate::word_as(this)
        )
    );
    this
}

// Typed from 004a3b30
pub fn bgsdecalmanager_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const COLLECTOR_BASE_VTABLE: u32 = 0x0101_e594;
    e.mem.set_u32(this.addr(), COLLECTOR_BASE_VTABLE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3b50,
        crate::cell_refs::lifecycle::bgsdecalmanager_set_field_4(e, crate::word_as(this))
    );
    this
}

// Typed from 004a3b70
pub fn bgsdecalmanager_invoke_hit_array_constructor(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_6870,
        crate::havok::bodies::clear_count(e, crate::word_as(this.addr() + FIELD_10))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3b50,
        crate::cell_refs::lifecycle::bgsdecalmanager_set_field_4(e, crate::word_as(this))
    );
}

// Typed from 004a3bc0
pub fn bgsdecalmanager_destruct_2(e: &mut Engine, this: Ptr) {
    const COLLECTOR_VTABLE: u32 = 0x0101_e588;
    const FIELD_10: u32 = 0x10;
    e.mem.set_u32(this.addr(), COLLECTOR_VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_4440,
        crate::dispatch::forward::bgsdecalmanager_forward_hit_array_destructor(
            e,
            crate::word_as(this.byte_add(FIELD_10))
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3ae0,
        crate::cell_refs::fields::bgsdecalmanager_write_collector_base_vtable(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 004a3d00
pub fn hkp_world_ray_cast_output_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const M_ROOT_COLLIDABLE: u32 = 0x50;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3d20,
        crate::cell_refs::operations::hkp_shape_ray_cast_output_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(
        this.byte_add(M_ROOT_COLLIDABLE).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    this
}

// Typed from 004a3d20
pub fn hkp_shape_ray_cast_output_construct(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3d40,
        crate::cell_refs::operations::hkp_shape_ray_cast_collector_output_construct(
            e,
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3d80,
        crate::cell_refs::methods::initialize_m_shape_key_index(e, crate::word_as(this))
    );
    this
}

// Typed from 004a3d40
pub fn hkp_shape_ray_cast_collector_output_construct(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3d60,
        crate::cell_refs::methods::initialize_m_hit_fraction(e, crate::word_as(this))
    );
    this
}

// Typed from 004a3f40
pub fn hk_length_call_member_default_length_vector(e: &mut Engine, this: Ptr, to: Ptr) {
    const M_TO: u32 = 0x10;
    let default_length = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0045_8b20,
        crate::scene::frame::zero_vector(e)
    ))
    .ptr::<()>();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f90,
        crate::cell_refs::operations::hk_length_call_member_hk_length(
            e,
            crate::word_as(this),
            crate::word_as(default_length)
        )
    );
    let m_to = this.byte_add(M_TO);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f10,
        crate::cell_refs::decal_picks::fn_004a3f10(e, crate::word_as(m_to), crate::word_as(to))
    );
}

// Typed from 004a3f90
pub fn hk_length_call_member_hk_length(e: &mut Engine, this: Ptr, vector: Ptr) {
    const HK_LENGTH: u32 = 0x90;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f10,
        crate::cell_refs::decal_picks::fn_004a3f10(
            e,
            crate::word_as(this.byte_add(HK_LENGTH)),
            crate::word_as(vector)
        )
    );
}

// Typed from 004a4040
pub fn interface_manager_read_global(e: &mut Engine) -> bool {
    const INTERFACE_MANAGER_INSTANCE: u32 = 0x011d_aac0;
    let instance = Ptr::<()>::new(e.mem.u32(INTERFACE_MANAGER_INSTANCE));
    (!instance.is_null())
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4080,
            crate::cell_refs::methods::get_offset_2(e, crate::word_as(instance), 1u32)
        )
}

// Typed from 004a40a0
pub fn query_offset(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_54: u32 = 0x54;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7f50,
        crate::pathing::search::first_float(e, crate::word_as(this.byte_add(FIELD_54)))
    ))
    .f32()
}

// Typed from 004a40c0
pub fn query_offset_2(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_54: u32 = 0x54;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_9130,
        crate::pathing::search::second_float(e, crate::word_as(this.byte_add(FIELD_54)))
    ))
    .f32()
}

// Typed from 004a40e0
pub fn tes_actor_base_data_query_offset(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_54: u32 = 0x54;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_c860,
        crate::forms::actor_base_data::karma(e, crate::word_as(this.byte_add(FIELD_54)))
    )
}

// Typed from 004a4100
pub fn test_offset(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_54: u32 = 0x54;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4120,
        crate::cell_refs::fields::test_bit_0_at_1d(e, crate::word_as(this.byte_add(FIELD_54)))
    )
}

// Typed from 004a4140
pub fn test_offset_2(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_54: u32 = 0x54;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4160,
        crate::cell_refs::fields::test_bit_1_at_1d(e, crate::word_as(this.byte_add(FIELD_54)))
    )
}

// Typed from 004a4180
pub fn test_offset_3(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_54: u32 = 0x54;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_41a0,
        crate::cell_refs::fields::test_bit_2_at_1d(e, crate::word_as(this.byte_add(FIELD_54)))
    )
}

// Typed from 004a41c0
pub fn virtual_actor_path_handler_query_offset(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_54: u32 = 0x54;
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x004a_7bd0,
        crate::ai::records::virtual_actor_path_handler_get_distance_traveled(
            e,
            crate::word_as(this.byte_add(FIELD_54))
        )
    )
}

// Typed from 004a41e0
pub fn query_offset_3(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD_54: u32 = 0x54;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4200,
        crate::cell_refs::methods::get_offset_3(e, crate::word_as(this.byte_add(FIELD_54)))
    )
}

// Typed from 004a4220
pub fn bgs_save_form_buffer_get_form(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_54: u32 = 0x54;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, this.byte_add(FIELD_54))
    )
}

// Typed from 004a4240
pub fn query_elapsed_time_owner(e: &mut Engine) -> f32 {
    let owner = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6c00,
        crate::forms::methods::bgsdestructibleobjectform_initialize_globals(e)
    ))
    .ptr::<()>();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4260,
        crate::cell_refs::reference_updates::query_elapsed_ticks(e, crate::word_as(owner))
    )
}

// Typed from 004a4c90
pub fn bgsprimitive_query(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    u32::from(
        !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4cc0,
            crate::cell_refs::scene_effects::equal_float_lanes(
                e,
                crate::word_as(this),
                crate::word_as(other)
            )
        ))
        .bool(),
    )
}

// Typed from 004a5200
pub fn bgsprimitive_query_offset(e: &mut Engine, this: Ptr, bound: Ptr) -> Ptr {
    const FIELD_B8: u32 = 0xb8;
    let object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_B8)
    );
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_5230,
        crate::cell_refs::operations::bgsprimitive_query_step(
            e,
            crate::word_as(Ptr::<()>::new(object)),
            crate::word_as(bound)
        )
    ))
    .ptr::<()>()
}

// Typed from 004a5230
pub fn bgsprimitive_query_step(e: &mut Engine, this: Ptr, bound: Ptr) -> Ptr {
    const STEP: u32 = 0x10;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_5250,
        crate::cell_refs::reference_queries::bgsprimitive_initialize_offset(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(STEP))),
            crate::word_as(bound)
        )
    )
}

// Typed from 004a5280
pub fn bgsprimitive_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const BGS_PRIMITIVE_PLANE_VTABLE: u32 = 0x0101_e75c;
    const FIELD_24: u32 = 0x24;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_4: u32 = 4;
    const VALUE: u32 = 3;
    let t = this.addr();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4ac0,
        crate::cell_refs::reference_updates::bgsprimitive_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(t, BGS_PRIMITIVE_PLANE_VTABLE);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(t + FIELD_24),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(t + FIELD_2C),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(t + FIELD_4, VALUE);
    this
}

// Typed from 004a61f0
pub fn bgsprimitive_construct_2(
    e: &mut Engine,
    this: Ptr,
    center: Ptr,
    size: Ptr,
    rotation: Ptr,
) -> Ptr {
    const PORTAL_VTABLE: u32 = 0x0101_e82c;
    const FIELD_104: u32 = 0x104;
    const FIELD_E4: u32 = 0xe4;
    const FIELD_E5: u32 = 0xe5;
    const FIELD_40: u32 = 0x40;
    const FIELD_100: u32 = 0x100;
    const FIELD_FC: u32 = 0xfc;
    let t = this.addr();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_5ff0,
        crate::cell_refs::reference_lifecycle::ni_object_construct(
            e,
            crate::word_as(this),
            crate::word_as(center),
            crate::word_as(size),
            crate::word_as(rotation)
        )
    );
    e.mem.set_u32(t, PORTAL_VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(t + FIELD_104),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u8(t + FIELD_E4, 1);
    e.mem.set_u8(t + FIELD_E5, 1);
    e.mem.set_u32(t + FIELD_40, 0);
    e.mem.set_u32(t + FIELD_100, 0);
    e.mem.set_u32(t + FIELD_FC, 0);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(t + FIELD_104),
            engine_core::Ptr::new(0)
        )
    );
    this
}

// Typed from 004a6310
pub fn ni_pointer_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_104: u32 = 0x104;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.addr() + FIELD_104))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_7090,
        crate::dispatch::forward::bgsprimitive_forward_ni_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 004a6370
pub fn bgsprimitive_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const BGS_PRIMITIVE_BOX_VTABLE: u32 = 0x0101_e8c4;
    const FIELD_24: u32 = 0x24;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_4: u32 = 4;
    let t = this.addr();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4ac0,
        crate::cell_refs::reference_updates::bgsprimitive_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(t, BGS_PRIMITIVE_BOX_VTABLE);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(t + FIELD_24),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(t + FIELD_2C),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(t + FIELD_4, 1);
    this
}

// Typed from 004a7130
pub fn bgsprimitive_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_7c20,
        crate::cell_refs::operations::bgsprimitive_invoke(e, crate::word_as(this))
    );
}

// Typed from 004a7150
pub fn bgsprimitive_construct_4(e: &mut Engine, this: Ptr) -> Ptr {
    const SPHERE_VTABLE: u32 = 0x0101_ea64;
    const FIELD_24: u32 = 0x24;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_4: u32 = 4;
    const VALUE: u32 = 2;
    let t = this.addr();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4ac0,
        crate::cell_refs::reference_updates::bgsprimitive_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(t, SPHERE_VTABLE);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(t + FIELD_24),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(t + FIELD_2C),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(t + FIELD_4, VALUE);
    this
}

// Typed from 004a7c20
pub fn bgsprimitive_invoke(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_7090,
        crate::dispatch::forward::bgsprimitive_forward_ni_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 004aae50
pub fn bipedanim_invoke(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_ae70,
        crate::cell_refs::reference_queries::biped_anim_remove_all_parts(e, crate::word_as(this))
    );
}

// Typed from 004aaff0
pub fn bipedanim_invoke_objects_offset(
    e: &mut Engine,
    this: Ptr,
    slot: u32,
    clear: u8,
    new_part: Ptr,
) {
    const OBJECTS_OFFSET: u32 = 0x2c;
    const STRIDE: u32 = 0x10;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_b020, crate::cell_refs::operations::bipedanim_update_must_defer(e, crate::word_as(this), crate::word_as(Ptr::<()>::new(
                this.addr()
                    .wrapping_add(OBJECTS_OFFSET.wrapping_add(slot.wrapping_mul(STRIDE)))
            )), crate::word_as(clear), crate::word_as(new_part)); words this, Ptr::<()>::new(
                this.addr()
                    .wrapping_add(OBJECTS_OFFSET.wrapping_add(slot.wrapping_mul(STRIDE)))
            ), clear, new_part);
}

// Typed from 004ab020
pub fn bipedanim_update_must_defer(
    e: &mut Engine,
    this: Ptr,
    entry: Ptr,
    clear: u8,
    new_part: Ptr,
) {
    const P_PART_CLONE: u32 = 8;
    const P_PART: u32 = 4;
    const SLOT: u32 = 0x14;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    let clone = Ptr::<()>::new(e.mem.u32(entry.byte_add(P_PART_CLONE).addr()));
    if !clone.is_null() {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_b130, crate::cell_refs::biped_anim::biped_anim_recursively_remove_all_decal_placement_vector_data_from_weapon_bone(e, crate::word_as(this), crate::word_as(clone)));
        if !engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008c_7aa0,
            crate::ai::actor_update::thread_is_special(e)
        ) {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_b0c0,
                crate::cell_refs::methods::biped_anim_run_biped_3d_detach(e, crate::word_as(clone))
            );
        } else {
            let queue = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0045_37b0,
                crate::ai::actor_update::current_object(e)
            );
            engine_core::typed_call!(
                crate::task_queue::FAMILY,
                0x0087_acb0,
                crate::task_queue::interface::fn_0087acb0(
                    e,
                    crate::word_as(queue),
                    crate::word_as(clone)
                )
            );
        }
        let part = Ptr::<()>::new(e.mem.u32(entry.byte_add(P_PART).addr()));
        let path = e.vcall(part.addr(), SLOT, &args![]).u32();
        let loader = e.mem.u32(MODEL_LOADER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_a5e0,
            crate::cell_refs::tes_p2::fn_0045a5e0(e, crate::word_as(loader), crate::word_as(path))
        );
        e.mem.set_u32(
            entry.byte_add(P_PART_CLONE).addr(),
            (Ptr::<()>::NULL).addr(),
        );
    }
    if clear != 0 {
        e.mem.set_u32(entry.addr(), (Ptr::<()>::NULL).addr());
        e.mem
            .set_u32(entry.byte_add(P_PART).addr(), new_part.addr());
    }
}

// Typed from 004ad050
pub fn bipedanim_query_argument(e: &mut Engine, this: Ptr, scale: f32) -> Ptr {
    const ARGUMENT: u32 = 0x101;
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_d0c0,
        crate::cell_refs::methods::bipedanim_initialize(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.byte_add(FIELD_10))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_d240,
        crate::cell_refs::methods::bipedanim_initialize_m_f_scale_z(
            e,
            crate::word_as(this),
            crate::word_as(scale)
        )
    );
    this
}

// Typed from 004ad270
pub fn ni_cloning_process_destructor(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_d1d0,
        crate::cell_refs::methods::bipedanim_set_slot(e, crate::word_as(this))
    );
}

// Typed from 004ade20
pub fn bipedanim_invoke_2(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_fc20,
        crate::cell_refs::lifecycle::bipedanim_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 004afad0
pub fn bipedanim_invoke_step(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 4;
    const FIELD_1: u32 = 1;
    let text = e.mem.u32(this.addr());
    if text != 0 {
        let size = u32::from(e.mem.u16(this.addr().wrapping_add(STEP))) + FIELD_1;
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_fb00,
            crate::dispatch::forward::bipedanim_forward_strlwr_s(
                e,
                crate::word_as(text),
                crate::word_as(size)
            )
        );
    }
}

// Typed from 004d52f0
pub fn lip_synch_anim_load_from_file(e: &mut Engine, path: u32) -> u32 {
    const ARGUMENT: u32 = 0x4000;
    const ARGUMENT_2: u32 = 0x10;
    if path == 0 {
        return 0;
    }
    if engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_6a20,
        crate::game_update::tes_helpers::file_finder_exist(
            e,
            crate::word_as(path),
            0u32,
            0u32,
            crate::word_as(u32::MAX)
        )
    ) == 0
    {
        return 0;
    }
    let file = e
        .call(0x00af_df20, &args![path, 0u32, ARGUMENT, ARGUMENT_2])
        .u32();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_5350,
        crate::cell_refs::lipsynchanim::lip_synch_anim_load_from_file_ov2(e, crate::word_as(file))
    )
}

// Typed from 004d9ab0
pub fn ragdolldata_test(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_9ae0,
        crate::cell_refs::reference_updates::ni_matrix3_operator_eq(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    )
}

// Typed from 004d9fa0
pub fn ragdolldata_invoke_argument(e: &mut Engine, this: Ptr, flag: u8) {
    const ARGUMENT: u16 = 0x40;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_9fc0, crate::cell_refs::methods::ragdolldata_clear_offset(e, crate::word_as(this), crate::word_as(flag), crate::word_as(ARGUMENT)); words this, flag, ARGUMENT);
}

// Typed from 004dcd30
pub fn renderer_query_in_order(e: &mut Engine, this: Ptr, selector: u32) -> u8 {
    let info = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c160,
        crate::cell_refs::reference_queries::renderer_query_adapter_hal_info_offset(
            e,
            crate::word_as(this),
            crate::word_as(selector)
        )
    );
    if info.is_null() {
        return 0;
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_cd60,
        crate::cell_refs::fields::renderer_read_u8_at_140(e, crate::word_as(info))
    )
}

// Typed from 004dcdb0
pub fn renderer_query_adapter_list_pointer(e: &mut Engine, index: u32) -> u32 {
    const ADAPTER_LIST_POINTER: u32 = 0x011c_70dc;
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_ce30,
        crate::cell_refs::methods::renderer_initialize_globals(e)
    ) == 0
    {
        return 0;
    }
    let list = e.mem.u32(ADAPTER_LIST_POINTER);
    let count = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, list)
    );
    if index >= count {
        return 0;
    }
    let list = e.mem.u32(ADAPTER_LIST_POINTER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_cdf0,
        crate::cell_refs::components::renderer_query_array_count(
            e,
            crate::word_as(Ptr::<()>::new(list)),
            crate::word_as(index)
        )
    )
}

// Typed from 004de2d0
pub fn renderer_query(e: &mut Engine, this: Ptr, value: u8) -> Ptr {
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_e2b0, crate::cell_refs::methods::renderer_initialize_offset(e, crate::word_as(this), crate::word_as(value)); words this, value);
    this
}

// Typed from 004e4430
pub fn teswater_query(e: &mut Engine, value: f32) -> f32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_4450,
        crate::cell_refs::reference_updates::teswater_query_crt_ceil(e, crate::word_as(value))
    )
}

// Typed from 004e4470
/// The cosine of `value`.
pub fn teswater_query_2(e: &mut Engine, value: f32) -> f32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_4490,
        crate::cell_refs::reference_updates::teswater_query_crt_cos(e, crate::word_as(value))
    )
}

// Typed from 004e44b0
/// The sine of `value`.
pub fn teswater_query_3(e: &mut Engine, value: f32) -> f32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_44d0,
        crate::cell_refs::reference_updates::teswater_query_crt_sin(e, crate::word_as(value))
    )
}

// Typed from 004e5df0
pub fn tes_water_system_remove_tes_object_from_water_group(
    e: &mut Engine,
    this: Ptr,
    reference: u32,
    object: u32,
    height: f32,
) {
    if (reference == 0)
        && ((object == 0)
            || (engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(object))
            ) == 0))
    {
        return;
    }
    let group = e
        .call(0x004e_59f0, &args![this, reference, object, height])
        .u32();
    if group == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_5e50,
        crate::cell_refs::water::tes_water_system_remove_tes_object_from_water_group_ov2(
            e,
            crate::word_as(this),
            crate::word_as(object),
            crate::word_as(group)
        )
    );
}

// Typed from 004e7730
pub fn teswater_query_4(
    e: &mut Engine,
    this: Ptr,
    size: f32,
    ignored_word: u32,
    texture_scale: u32,
    normals: bool,
    colors: bool,
) -> u32 {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_7770,
        crate::cell_refs::water::tes_water_system_create_quad_data(
            e,
            crate::word_as(this.addr()),
            crate::word_as(size),
            crate::word_as(size),
            crate::word_as(ignored_word),
            crate::word_as(texture_scale),
            crate::word_as(normals),
            crate::word_as(colors)
        )
    )
}

// Typed from 004ea980
pub fn ni_pointer_get_offset(e: &mut Engine, this: u32) -> u32 {
    const FIELD_134: u32 = 0x134;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this + FIELD_134)
    )
}

// Typed from 004ea9a0
pub fn ni_pointer_get_terrain_pointer_a(e: &mut Engine, _unused_0: u32) -> u32 {
    const TERRAIN_POINTER_A: u32 = 0x011d_86a8;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, TERRAIN_POINTER_A)
    )
}

// Typed from 004ea9c0
pub fn ni_pointer_get_terrain_pointer_b(e: &mut Engine, _unused_0: u32) -> u32 {
    const TERRAIN_POINTER_B: u32 = 0x011d_8690;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, TERRAIN_POINTER_B)
    )
}

// Typed from 004ea9e0
pub fn ni_pointer_get_terrain_pointer_c(e: &mut Engine, _unused_0: u32) -> u32 {
    const TERRAIN_POINTER_C: u32 = 0x011d_86bc;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, TERRAIN_POINTER_C)
    )
}

// Typed from 004eba90
pub fn teswater_destruct(e: &mut Engine, this: u32) {
    const IMAGE_SPACE_EFFECT_PARAM_VTABLE: u32 = 0x0102_31cc;
    const FIELD_14: u32 = 0x14;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this, IMAGE_SPACE_EFFECT_PARAM_VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_bb50,
        crate::dispatch::forward::teswater_forward_effect_param_second_member_destruct(
            e,
            crate::word_as(this + FIELD_14)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_bb30,
        crate::dispatch::forward::teswater_forward_effect_param_first_member_destruct(
            e,
            crate::word_as(this + FIELD_4)
        )
    );
}

// Typed from 004ed7a0
pub fn teswater_construct(e: &mut Engine, this: u32, size: u32) -> u32 {
    const REFERENCE_MAP_VTABLE: u32 = 0x0102_31f4;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_d960,
        crate::cell_refs::components::teswater_construct(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
    e.mem.set_u32(this, REFERENCE_MAP_VTABLE);
    this
}

// Typed from 004ed7d0
pub fn teswater_construct_2(e: &mut Engine, this: u32, size: u32) -> u32 {
    const WATER_FORM_MAP_VTABLE: u32 = 0x0102_3214;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_da60,
        crate::cell_refs::components::teswater_install_table_and_call(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
    e.mem.set_u32(this, WATER_FORM_MAP_VTABLE);
    this
}

// Typed from 00527cb0
pub fn exterior_cell_loader_task_run(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_C: u32 = 0xc;
    let loader = e.mem.u32(this.addr() + FIELD_18);
    let data = e.mem.u32(this.addr() + FIELD_1C);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0052_8620,
        crate::cell_refs::reference_updates::exteriorcellloader_update_offset(
            e,
            crate::word_as(Ptr::<()>::new(loader)),
            crate::word_as(Ptr::<()>::new(data))
        )
    );
    let data = e.mem.u32(this.addr() + FIELD_1C);
    let cell = e.mem.u32(data + FIELD_C);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x005571a0, crate::cell_refs::cell_state::tes_object_cell_queue_references(e, crate::word_as(cell), crate::word_as(1u32)); registers cell, 1u32);
}

// Typed from 00527d00
pub fn exterior_cell_loader_task_post_process(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_18: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    let data = e.mem.u32(this.addr() + FIELD_1C);
    let loader = e.mem.u32(this.addr() + FIELD_18);
    let cell = e.mem.u32(data + FIELD_C);
    let ready = e.mem.u8(data + FIELD_10) != 0;
    if ((!engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_9130,
        crate::cell_refs::loader_members::task_state_is_6(e, crate::word_as(this))
    )) && (cell != 0))
        && ready
    {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_87b0,
            crate::cell_refs::methods::exterior_cell_loader_attach_loaded_cell(
                e,
                crate::word_as(Ptr::<()>::new(loader)),
                crate::word_as(cell)
            )
        );
    }
    e.mem.set_u8(data + FIELD_10, 0);
    let x = e.mem.u16(data);
    let y = e.mem.u16(data + FIELD_4);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0052_8560, crate::cell_refs::methods::exteriorcellloader_invoke_slot(e, crate::word_as(Ptr::<()>::new(loader)), crate::word_as(x), crate::word_as(y)); words Ptr::<()>::new(loader), x, y);
}

// Typed from 00527d80
pub fn exterior_cell_loader_task_cancel(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_18: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const TES_SINGLETON_GLOBAL: u32 = 0x011d_ea10;
    const DATA_HANDLER_GLOBAL: u32 = 0x011c_3f2c;
    const FIELD_4: u32 = 4;
    let data = e.mem.u32(this.addr() + FIELD_1C);
    let loader = e.mem.u32(this.addr() + FIELD_18);
    let cell = e.mem.u32(data + FIELD_C);
    if (cell != 0)
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_11e0,
            crate::cell_refs::attach::is_cell_loaded(
                e,
                crate::word_as(e.mem.u32(TES_SINGLETON_GLOBAL)),
                crate::word_as(cell),
                0u8
            )
        )
    {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0046_2290, crate::forms::plugin_loading::unload_cell(e, crate::word_as(e.mem.u32(DATA_HANDLER_GLOBAL)), crate::word_as(cell)); registers e.mem.u32(DATA_HANDLER_GLOBAL), cell);
    }
    let x = e.mem.u16(data);
    let y = e.mem.u16(data + FIELD_4);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0052_8560, crate::cell_refs::methods::exteriorcellloader_invoke_slot(e, crate::word_as(Ptr::<()>::new(loader)), crate::word_as(x), crate::word_as(y)); words Ptr::<()>::new(loader), x, y);
}

// Typed from 00527e50
pub fn exteriorcellloader_invoke_in_order(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0052_7fc0,
        crate::cell_refs::reference_lifecycle::exteriorcellloader_invoke_frame_bytes(
            e,
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0052_8be0,
        crate::lockfree::map::destroy_cell_task_map(e, crate::word_as(this))
    );
}

// Typed from 00527eb0
pub fn exteriorcellloader_initialize_globals(e: &mut Engine) {
    const LOADER: u32 = 0x011c_9618;
    const ARGUMENT: u32 = 0x40;
    if e.mem.u32(LOADER) == 0 {
        let allocation = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
        )
        .addr();
        let loader = if allocation == 0 {
            0u32
        } else {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0052_7e30,
                crate::dispatch::forward::exteriorcellloader_forward_2(
                    e,
                    crate::word_as(Ptr::<()>::new(allocation))
                )
            )
            .addr()
        };
        e.mem.set_u32(LOADER, loader);
    }
}

// Typed from 00527f40
pub fn exteriorcellloader_initialize_globals_2(e: &mut Engine) {
    const LOADER: u32 = 0x011c_9618;
    let loader = e.mem.u32(LOADER);
    if loader != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_7f90,
            crate::cell_refs::destroy::exteriorcellloader_scalar_deleting_destructor_2(
                e,
                crate::word_as(Ptr::<()>::new(loader)),
                1u32
            )
        );
        e.mem.set_u32(LOADER, 0u32);
    }
}

// Typed from 00528540
pub fn exterior_cell_loader_cancel_all_cell_loads(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0052_7fc0,
        crate::cell_refs::reference_lifecycle::exteriorcellloader_invoke_frame_bytes(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 00529690
pub fn imagespacemodifierinstance_destruct(e: &mut Engine, this: Ptr) {
    const FORM_VTABLE: u32 = 0x0102_d12c;
    const FIELD_28: u32 = 0x28;
    e.mem.set_u32(this.addr(), FORM_VTABLE);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(FIELD_28)),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.byte_add(FIELD_28)))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0052_95c0,
        crate::cell_refs::lifecycle::ni_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 0052a040
pub fn imagespacemodifierinstance_destruct_2(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0052_95c0,
        crate::cell_refs::lifecycle::ni_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 0052a650
pub fn imagespacemodifierinstance_destruct_3(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0052_a040,
        crate::cell_refs::operations::imagespacemodifierinstance_destruct_2(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 00539f50
pub fn tesland_destruct(e: &mut Engine, this: Ptr, size: u32, data: u32) -> Ptr {
    const BINARY_EXTRA_DATA_VTABLE: u32 = 0x0102_e394;
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b2e0,
        crate::nimain::extra_data::construct(e, this)
    );
    e.mem.set_u32(this.addr(), BINARY_EXTRA_DATA_VTABLE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_a070,
        crate::cell_refs::lifecycle::tesland_initialize_field_10(
            e,
            crate::word_as(this),
            crate::word_as(size),
            crate::word_as(data)
        )
    );
    this
}

// Typed from 0053df00
pub fn tesland_get_p_loaded_data(e: &mut Engine, this: Ptr) -> u32 {
    const P_LOADED_DATA: u32 = 0x28;
    const PP_NORMALS: u32 = 8;
    let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOADED_DATA).addr()));
    if data.is_null() {
        0
    } else {
        (Ptr::<()>::new(e.mem.u32(data.byte_add(PP_NORMALS).addr()))).addr()
    }
}

// Typed from 00540700
pub fn tesland_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const GRASS_MAP_HASH_SIZE: u32 = 0x25;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_0780,
        crate::cell_refs::operations::tesland_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(GRASS_MAP_HASH_SIZE)
        )
    ))
    .ptr::<()>()
}

// Typed from 00540780
pub fn tesland_construct_2(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const GRASS_MAP_VTABLE: u32 = 0x0102_e44c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_0940,
        crate::cell_refs::methods::tesland_construct(
            e,
            crate::word_as(this),
            crate::word_as(hash_size)
        )
    );
    e.mem.set_u32(this.addr(), GRASS_MAP_VTABLE);
    this
}

// Typed from 00540830
pub fn tesland_construct_3(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const BLOCK_PRIMITIVE_ARRAY_VTABLE: u32 = 0x0102_e474;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_0b00, crate::cell_refs::reference_lifecycle::tesland_construct(e, crate::word_as(this), crate::word_as(max_size), crate::word_as(grow_by)); words this, max_size, grow_by);
    e.mem.set_u32(this.addr(), BLOCK_PRIMITIVE_ARRAY_VTABLE);
    this
}

// Typed from 005408e0
pub fn tesland_destruct_2(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_0ad0,
        crate::cell_refs::reference_lifecycle::tesland_release(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 005409b0
pub fn tesland_destruct_3(e: &mut Engine, this: Ptr) {
    const GRASS_MAP_VTABLE: u32 = 0x0102_e44c;
    e.mem.set_u32(this.addr(), GRASS_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_0a10,
        crate::cell_refs::lifecycle::tesland_destruct_3(e, crate::word_as(this))
    );
}

// Typed from 00541c80
pub fn tesobjectcell_query(e: &mut Engine, object: Ptr) -> u32 {
    if object.is_null() {
        0
    } else {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0054_1cb0,
            crate::dispatch::forward::tesobjectcell_call_slot_94(e, crate::word_as(object))
        )
    }
}

// Typed from 005443e0
pub fn tesobjectcell_test_cell_flag_20(e: &mut Engine, this: Ptr) -> bool {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_2180,
        crate::forms::unplaced_a_004::flag_bit_20_at_24(e, crate::word_as(this))
    ) || engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_4420,
        crate::cell_refs::records::tes_object_cell_c_cell_flags_bit_6_set(e, crate::word_as(this))
    )
}

// Typed from 00546930
pub fn tesobjectcell_address_of_offset(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4C: u32 = 0x4c;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_4C))
    ))
}

// Typed from 00546c70
pub fn tesobjectcell_invoke_detach_time_source(e: &mut Engine, this: Ptr) {
    const DETACH_TIME_SOURCE_OBJECT: u32 = 0x011d_e7b8;
    let time = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0086_7e30,
        crate::dispatch::misc_018::fn_00867e30(e, crate::word_as(DETACH_TIME_SOURCE_OBJECT))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_6b10,
        crate::cell_refs::reference_queries::tes_object_cell_set_detach_time(
            e,
            crate::word_as(this),
            crate::word_as(time),
            crate::word_as(false)
        )
    );
}

// Typed from 00553300
pub fn tesobjectcell_query_argument_1(e: &mut Engine, size: u32) -> u32 {
    const ARGUMENT_1: u8 = 0x10;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00553320, crate::cell_refs::cell_state::allocate_aligned(e, crate::word_as(ARGUMENT_1), crate::word_as(size)); registers ARGUMENT_1, size).u32()
}

// Typed from 00553440
pub fn tesobjectcell_invoke_holder_get_world(e: &mut Engine, this: Ptr, value: u32) {
    let world = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_1c80,
        crate::cell_refs::operations::tesobjectcell_query(e, crate::word_as(this))
    );
    if world != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_33c0,
            crate::cell_refs::methods::tesobjectcell_invoke_holder_get_world(
                e,
                crate::word_as(this)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_3a20,
            crate::havok::hkpworld_b::push_collision_listener(
                e,
                crate::word_as(world),
                crate::word_as(value)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_33c0,
            crate::cell_refs::methods::tesobjectcell_invoke_holder_get_world(
                e,
                crate::word_as(this)
            )
        );
    }
}

// Typed from 00553480
pub fn tesobjectcell_update_holder_get_world(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD_14: u32 = 0x14;
    const FIELD_20: u32 = 0x20;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_33f0,
        crate::cell_refs::reference_lifecycle::tesobjectcell_update_holder_get_world(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    );
    let world = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_1c80,
        crate::cell_refs::operations::tesobjectcell_query(e, crate::word_as(this))
    );
    if world != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_33c0,
            crate::cell_refs::methods::tesobjectcell_invoke_holder_get_world(
                e,
                crate::word_as(this)
            )
        );
        let inner = if value == 0 { 0u32 } else { value + FIELD_14 };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_3860,
            crate::havok::hkpworld_b::push_phantom_listener(
                e,
                crate::word_as(world),
                crate::word_as(inner)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_33c0,
            crate::cell_refs::methods::tesobjectcell_invoke_holder_get_world(
                e,
                crate::word_as(this)
            )
        );
    }
    e.mem.set_u32(this.addr() + FIELD_20, value);
}

// Typed from 005534f0
pub fn tesobjectcell_update_offset(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD_28: u32 = 0x28;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_33f0,
        crate::cell_refs::reference_lifecycle::tesobjectcell_update_holder_get_world(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    );
    e.mem.set_u32(this.addr() + FIELD_28, value);
}

// Typed from 00553520
pub fn tesobjectcell_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_3540,
        crate::cell_refs::reference_lifecycle::hkp_world_cinfo_destructor(e, crate::word_as(this))
    );
}

// Typed from 005535c0
pub fn hkp_world_cinfo_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_3540,
        crate::cell_refs::reference_lifecycle::hkp_world_cinfo_destructor(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_8eb0,
            crate::cell_refs::tesland::fn_00538eb0(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 005545b0
pub fn tesobjectcell_invoke(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_45d0,
        crate::cell_refs::operations::tesobjectcell_invoke_2(e, crate::word_as(this))
    );
}

// Typed from 005545d0
pub fn tesobjectcell_invoke_2(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_45f0,
        crate::cell_refs::lifecycle::tesobjectcell_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 00554810
pub fn tes_object_cell_is_form_cell_child(e: &mut Engine, form: Ptr) -> u8 {
    const CELL_CHILD_FORM_WORD: u32 = 0x0118_7020;
    const FIELD_C: u32 = 0xc;
    const LIMIT: u32 = 6;
    const LIMIT_2: u32 = 7;
    const LIMIT_3: u32 = 9;
    if form.is_null() {
        return 0;
    }
    let first = e.mem.u32(form.addr());
    let expected = e.mem.u32(CELL_CHILD_FORM_WORD);
    if first == expected {
        let kind = e.mem.u32(form.addr() + FIELD_C);
        u8::from((kind == LIMIT) || ((kind > LIMIT_2) && (kind <= LIMIT_3)))
    } else {
        let kind = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_6890,
            crate::forms::tesform::form_type_from_string(e, crate::word_as(first))
        );
        u8::from(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_48a0,
            crate::cell_refs::cell_flags::fn_005548a0(e, crate::word_as(kind.to_le_bytes()[0]))
        ))
    }
}

// Typed from 00554880
pub fn tesobjectcell_test(e: &mut Engine, _unused_0: Ptr, kind: u8) -> bool {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_48a0,
        crate::cell_refs::cell_flags::fn_005548a0(e, crate::word_as(kind))
    )
}

// Typed from 00554910
pub fn tesobjectcell_query_cell_havok_world(e: &mut Engine, this: Ptr) -> u8 {
    let world = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(this))
    );
    if world == 0 {
        return 0;
    }
    let flag = u8::from(
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x004b_ae00,
            crate::game_update::grid_cell_array::fn_004bae00(e, crate::word_as(world))
        ) == 0,
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_4960, crate::cell_refs::operations::tesobjectcell_get3_d(e, crate::word_as(this), crate::word_as(flag)); words this, flag);
    flag
}

// Typed from 00554960
pub fn tesobjectcell_get3_d(e: &mut Engine, this: Ptr, flag: u8) {
    const SLOT: u32 = 0xd8;
    let world = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(this))
    );
    let node = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0054_5cb0,
        crate::multibound::getters::cell_3d(e, crate::word_as(this))
    );
    if (world != 0) && (node != 0) {
        e.vcall(world, SLOT, &args![node, flag]);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_4a20,
            crate::cell_refs::reference_queries::tesobjectcell_invoke_cell_node_b(
                e,
                crate::word_as(this),
                crate::word_as(flag)
            )
        );
        {
            let arg0 = node;
            engine_core::typed_call!(crate::forms::FAMILY, 0x004b_6f90, crate::forms::impact_records::prepare_object_with_no_lighting_recurse(e, crate::word_as(arg0)); registers arg0)
        };
    }
}

// Typed from 00557da0
pub fn render_test_cell_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_18: u32 = 0x18;
    const RENDER_FAILURE_CALLBACK: u32 = 0x0055_86c0;
    const FIELD_1C: u32 = 0x1c;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00557d50, crate::cell_refs::cell_state::initialize_render_limits(e, crate::word_as(this)); registers this);
    e.mem
        .set_u32(this.addr() + FIELD_18, RENDER_FAILURE_CALLBACK);
    e.mem.set_u32(this.addr() + FIELD_1C, 0);
    this
}

// Typed from 00558690
pub fn tesobjectcell_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_28: u32 = 0x28;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00557d50, crate::cell_refs::cell_state::initialize_render_limits(e, crate::word_as(this)); registers this);
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.addr() + FIELD_1C)
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.addr() + FIELD_28)
    );
    this
}

// Typed from 005586c0
pub fn tesobjectcell_invoke_3(e: &mut Engine, record: Ptr) {
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x005586e0, crate::cell_refs::cell_state::tes_object_cell_save_render_failure_data(e, crate::word_as(record)); registers record);
}

// Typed from 005594b0
pub fn ni_t_array_construct(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const NI_T_PRIMITIVE_ARRAY_VTABLE: u32 = 0x0102_f3c0;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_9ad0, crate::cell_refs::methods::tesobjectcell_construct(e, crate::word_as(this), crate::word_as(max_size), crate::word_as(grow_by)); words this, max_size, grow_by);
    e.mem.set_u32(this.addr(), NI_T_PRIMITIVE_ARRAY_VTABLE);
    this
}

// Typed from 005595e0
pub fn bs_scrap_map_bs_scrap_map(
    e: &mut Engine,
    this: Ptr,
    hash_size: u32,
    clear_on_destruct: u8,
) -> Ptr {
    const BS_SCRAP_MAP_VTABLE: u32 = 0x0102_f3c8;
    const MAP_HEAP: u32 = 0x14;
    const M_UI_HASH_SIZE: u32 = 4;
    const B_CLEAR_ON_DESTRUCT: u32 = 0x10;
    const STEP: u32 = 2;
    const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
    const M_PPK_HASH_TABLE: u32 = 8;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_9b40,
        crate::cell_refs::methods::tesobjectcell_construct_2(e, crate::word_as(this), 0u32)
    );
    e.mem.set_u32(this.addr(), BS_SCRAP_MAP_VTABLE);
    let heap = this.byte_add(MAP_HEAP);
    e.call(0x00aa_53f0, &args![heap]);
    e.mem
        .set_u32(this.byte_add(M_UI_HASH_SIZE).addr(), hash_size);
    e.mem
        .set_u8(this.byte_add(B_CLEAR_ON_DESTRUCT).addr(), clear_on_destruct);
    let bytes = hash_size.wrapping_shl(STEP);
    let alignment = e.mem.u32(SCRAP_ALIGNMENT);
    let table = e.call(0x00aa_54a0, &args![heap, bytes, alignment]).u32();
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

// Typed from 005596e0
pub fn scrap_heap_destruct(e: &mut Engine, this: Ptr) {
    const BS_SCRAP_MAP_VTABLE: u32 = 0x0102_f3c8;
    const B_CLEAR_ON_DESTRUCT: u32 = 0x10;
    const M_PPK_HASH_TABLE: u32 = 8;
    const M_UI_COUNT: u32 = 0xc;
    const M_UI_HASH_SIZE: u32 = 4;
    const MAP_HEAP: u32 = 0x14;
    e.mem.set_u32(this.addr(), BS_SCRAP_MAP_VTABLE);
    if e.mem.u8(this.byte_add(B_CLEAR_ON_DESTRUCT).addr()) != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_9bc0,
            crate::cell_refs::reference_updates::tesobjectcell_clear_m_ui_hash_size(
                e,
                crate::word_as(this)
            )
        );
    }
    e.mem.set_u32(this.byte_add(M_PPK_HASH_TABLE).addr(), 0);
    e.mem.set_u32(this.byte_add(M_UI_COUNT).addr(), 0);
    e.mem.set_u32(this.byte_add(M_UI_HASH_SIZE).addr(), 0);
    e.call(0x00aa_5460, &args![this.byte_add(MAP_HEAP)]);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_96a0,
        crate::cell_refs::methods::tesobjectcell_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 005597d0
pub fn add_tail_update_list_allocate_node(e: &mut Engine, this: Ptr, element: Ptr) {
    const FIELD_8: u32 = 8;
    let node = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_05c0,
        crate::scene::containers::list_new_node(e, crate::word_as(this))
    );
    let value = e.mem.u32(element.addr());
    e.mem.set_u32(node + FIELD_8, value);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_9a70,
        crate::cell_refs::cell_queries::fn_00559a70(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(node))
        )
    );
}

// Typed from 00559810
pub fn tesobjectcell_destruct_2(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_9c30,
        crate::cell_refs::reference_updates::remove_all_update_m_ui_count(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 00559cc0
pub fn ni_t_map_base_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const NI_T_MAP_REFERENCE_REFERENCE_VTABLE: u32 = 0x0102_f408;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_9d20,
        crate::cell_refs::components::tesobjectcell_construct_4(
            e,
            crate::word_as(this),
            crate::word_as(hash_size)
        )
    );
    e.mem
        .set_u32(this.addr(), NI_T_MAP_REFERENCE_REFERENCE_VTABLE);
    this
}

// Typed from 00559e50
pub fn tesobjectcell_construct_2(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const NI_T_MAP_QUEUED_ATTACH_VTABLE: u32 = 0x0102_f448;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_9eb0,
        crate::cell_refs::components::tesobjectcell_construct_5(
            e,
            crate::word_as(this),
            crate::word_as(hash_size)
        )
    );
    e.mem.set_u32(this.addr(), NI_T_MAP_QUEUED_ATTACH_VTABLE);
    this
}

// Typed from 00559f90
pub fn tesobjectcell_destruct_3(e: &mut Engine, this: Ptr) {
    const NI_T_MAP_QUEUED_ATTACH_VTABLE: u32 = 0x0102_f448;
    e.mem.set_u32(this.addr(), NI_T_MAP_QUEUED_ATTACH_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_9ff0,
        crate::cell_refs::lifecycle::tesobjectcell_destruct_5(e, crate::word_as(this))
    );
}

// Typed from 0055a020
pub fn tesobjectcell_query_offset(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_C: u32 = 0xc;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_a160,
        crate::cell_refs::operations::tesobjectcell_query_allocate(
            e,
            crate::word_as(this.byte_add(FIELD_C))
        )
    ))
    .ptr::<()>()
}

// Typed from 0055a160
pub fn tesobjectcell_query_allocate(e: &mut Engine, _this: Ptr) -> Ptr {
    const ARGUMENT: u32 = 0x14;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    if block != 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_a220,
            crate::cell_refs::lifecycle::tesobjectcell_construct_7(
                e,
                crate::word_as(Ptr::<()>::new(block))
            )
        ))
        .ptr::<()>()
    } else {
        Ptr::<()>::new(0)
    }
}

// Typed from 0055a2f0
pub fn tes_object_refr_tes_object_refr(e: &mut Engine, this: Ptr) -> Ptr {
    const CHILD_CELL_OFFSET: u32 = 0x18;
    const REFR_VTABLE: u32 = 0x0102_f55c;
    const VFPTR_TES_CHILD_CELL: u32 = 0x18;
    const CHILD_CELL_VTABLE: u32 = 0x0102_f550;
    const DATA: u32 = 0x20;
    const EXTRA_OFFSET: u32 = 0x44;
    const ARGUMENT: u32 = 0x3a;
    const P_LOADED_DATA: u32 = 0x64;
    const P_PARENT_CELL: u32 = 0x40;
    const P_RANDOM_SOUND: u32 = 0x1c;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_3240,
        crate::cell_refs::tesland::fn_00533240(e, crate::word_as(this.addr() + CHILD_CELL_OFFSET))
    );
    e.mem.set_u32(this.addr(), REFR_VTABLE);
    e.mem.set_u32(
        this.byte_add(VFPTR_TES_CHILD_CELL).addr(),
        CHILD_CELL_VTABLE,
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_a400,
        crate::cell_refs::methods::obj_refr_construct(e, crate::word_as(this.byte_add(DATA)))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0041_0360,
        crate::cell_refs::extra_list::data_list_new(e, crate::word_as(this.addr() + EXTRA_OFFSET))
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT]);
    e.mem.set_u32(
        this.byte_add(P_LOADED_DATA).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_ac90,
        crate::cell_refs::operations::tesobjectrefr_update_memset(e, crate::word_as(this))
    );
    let data = this.byte_add(DATA);
    e.mem.set_u32(data.addr(), (Ptr::<()>::NULL).addr());
    e.mem.set_u32(
        this.byte_add(P_PARENT_CELL).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    e.mem.set_u32(
        this.byte_add(P_RANDOM_SOUND).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    this
}

// Typed from 0055ac90
pub fn tesobjectrefr_update_memset(e: &mut Engine, this: Ptr) {
    const DATA: u32 = 0x20;
    const ARGUMENT: u32 = 0x1c;
    const F_REF_SCALE: u32 = 0x3c;
    const P_LOADED_DATA: u32 = 0x64;
    const LOADED_DATA_DEFAULT_HEIGHT: u32 = 0x0101_5f5c;
    const F_RELEVANT_WATER_HEIGHT: u32 = 8;
    const GLOBAL_LOADING_OBJECT: u32 = 0x011d_df38;
    let data = this.byte_add(DATA);
    let base = Ptr::<()>::new(e.mem.u32(data.addr()));
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(data),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT)
        )
    );
    e.mem.set_u32(data.addr(), base.addr());
    e.mem.set_f32(this.byte_add(F_REF_SCALE).addr(), 1.0f32);
    let loaded = Ptr::<()>::new(e.mem.u32(this.byte_add(P_LOADED_DATA).addr()));
    if !loaded.is_null() {
        e.mem.set_u32(loaded.addr(), (Ptr::<()>::NULL).addr());
        let height = e.mem.f32(LOADED_DATA_DEFAULT_HEIGHT);
        e.mem
            .set_f32(loaded.byte_add(F_RELEVANT_WATER_HEIGHT).addr(), height);
    }
    let loading = e.mem.u32(GLOBAL_LOADING_OBJECT);
    if (loading == 0)
        || (!engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_21b0,
            crate::extra_data::copy::thread_flag_4(e, crate::word_as(loading))
        ))
    {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_c300,
            crate::cell_refs::scene_effects::delete_loaded_data(e, crate::word_as(this))
        );
    }
}

// Typed from 00560c80
pub fn hk_quaternion_query_quaternion_set_0(e: &mut Engine, dest: Ptr, source: Ptr) -> Ptr {
    const ARGUMENT_2: u32 = 2;
    const ARGUMENT_2_2: u32 = 3;
    let at = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_0d10,
        crate::cell_refs::operations::tesobjectrefr_get_stride(e, crate::word_as(source), 0u32)
    ))
    .ptr::<()>();
    let value = e.mem.f32(at.addr());
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_5d90,
        crate::forms::region::set_second_float(e, crate::word_as(dest), crate::word_as(value))
    );
    let at = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_0d10,
        crate::cell_refs::operations::tesobjectrefr_get_stride(e, crate::word_as(source), 1u32)
    ))
    .ptr::<()>();
    let value = e.mem.f32(at.addr());
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_0cf0,
        crate::cell_refs::fields::tesobjectrefr_write_f32_at_8(
            e,
            crate::word_as(dest),
            crate::word_as(value)
        )
    );
    let at = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_0d10,
        crate::cell_refs::operations::tesobjectrefr_get_stride(
            e,
            crate::word_as(source),
            crate::word_as(ARGUMENT_2)
        )
    ))
    .ptr::<()>();
    let value = e.mem.f32(at.addr());
    engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_f790,
        crate::sky::runs::store_float_at_0c(e, crate::word_as(dest), crate::word_as(value))
    );
    let at = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_0d10,
        crate::cell_refs::operations::tesobjectrefr_get_stride(
            e,
            crate::word_as(source),
            crate::word_as(ARGUMENT_2_2)
        )
    ))
    .ptr::<()>();
    let value = e.mem.f32(at.addr());
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_ce20,
        crate::forms::methods::tesimagespacemodifier_set(
            e,
            crate::word_as(dest),
            crate::word_as(value)
        )
    );
    dest
}

// Typed from 00560d10
pub fn tesobjectrefr_get_stride(_e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    const STRIDE: u32 = 4;
    Ptr::<()>::new(this.addr().wrapping_add(index.wrapping_mul(STRIDE)))
}

// Typed from 005621f0
pub fn tesobjectrefr_invoke_offset(e: &mut Engine, this: Ptr, mask: u32) {
    const FIELD_17: u32 = 0x17;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_2210,
        crate::cell_refs::methods::bgs_change_flags_clear(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + FIELD_17)),
            crate::word_as(mask)
        )
    );
}

// Typed from 005631e0
pub fn tesobjectrefr_test(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_3200,
        crate::cell_refs::methods::tesobjectrefr_get_offset(
            e,
            crate::word_as(this),
            crate::word_as(mask)
        )
    ) != 0
}

// Typed from 00568fa0
pub fn tes_object_refr_get_linked_door_teleport_position(e: &mut Engine, this: Ptr) -> u32 {
    const NO_DOOR_POSITION: u32 = 0x011f_426c;
    let link = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
            e,
            crate::word_as(this)
        )
    );
    if link != 0 {
        let door = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, link)
        );
        if door != 0 {
            let door_link = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8e50,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                    e,
                    crate::word_as(Ptr::<()>::new(door))
                )
            );
            if door_link != 0 {
                return engine_core::typed_call!(
                    engine_core::typed::shared::FAMILY,
                    0x0071_7e50,
                    engine_core::typed::shared::address_plus_4(e, door_link)
                );
            }
        }
    }
    NO_DOOR_POSITION
}

// Typed from 005691b0
pub fn tes_object_refr_get_lock_level(e: &mut Engine, this: Ptr) -> u32 {
    let lock = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9160,
        crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(this))
    );
    if lock == 0 {
        return 0;
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0a10,
        crate::extra_data::objects::lock_base_level(e, crate::word_as(lock), this.addr())
    ))
    .u32()
}

// Typed from 00569250
pub fn tes_object_refr_lock(e: &mut Engine, this: Ptr) {
    let lock = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_91f0,
        crate::cell_refs::object_refr_p2::tes_object_refr_get_extra_lock(e, crate::word_as(this))
    );
    if lock != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9280,
            crate::cell_refs::lifecycle::tesobjectrefr_invoke_lock_set_locked(
                e,
                crate::word_as(Ptr::<()>::new(lock))
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_89b0,
            crate::cell_refs::operations::tes_object_refr_add_lock_change(
                e,
                crate::word_as(this.addr())
            )
        );
    }
}

// Typed from 005692a0
pub fn tes_object_refr_un_lock(e: &mut Engine, this: Ptr) {
    let lock = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_91f0,
        crate::cell_refs::object_refr_p2::tes_object_refr_get_extra_lock(e, crate::word_as(this))
    );
    if lock != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_7360,
            crate::forms::lifecycle::tesobjectcont_query_field_c(e, crate::word_as(lock))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_89b0,
            crate::cell_refs::operations::tes_object_refr_add_lock_change(
                e,
                crate::word_as(this.addr())
            )
        );
    }
}

// Typed from 0056d5f0
pub fn tesobjectrefr_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_BHK_WATER_PHANTOM_CALLBACK_SHAPE: u32 = 0x0103_0534;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_d610,
        crate::cell_refs::operations::tesobjectrefr_construct_2(e, crate::word_as(this))
    );
    e.mem
        .set_u32(this.addr(), VTABLE_BHK_WATER_PHANTOM_CALLBACK_SHAPE);
    this
}

// Typed from 0056d610
pub fn tesobjectrefr_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT_2: u32 = 0x1d;
    const VTABLE_HKP_PHANTOM_CALLBACK_SHAPE: u32 = 0x0103_0570;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_d640,
        crate::cell_refs::refr_updates::fn_0056d640(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2)
        )
    );
    e.mem
        .set_u32(this.addr(), VTABLE_HKP_PHANTOM_CALLBACK_SHAPE);
    this
}

// Typed from 0056d6e0
pub fn tesobjectrefr_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_d710,
        crate::cell_refs::operations::tesobjectrefr_destruct_2(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_8eb0,
            crate::cell_refs::tesland::fn_00538eb0(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0056d710
pub fn tesobjectrefr_destruct_2(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0056_d6c0,
        crate::dispatch::forward::tesobjectrefr_forward(e, crate::word_as(this))
    );
}

// Typed from 0056d730
pub fn tesobjectrefr_invoke(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_d780,
        crate::cell_refs::operations::tesobjectrefr_invoke_2(e, crate::word_as(this))
    );
}

// Typed from 0056d750
pub fn tesobjectrefr_destruct_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_d7c0,
        crate::cell_refs::operations::tesobjectrefr_destruct_4(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_8eb0,
            crate::cell_refs::tesland::fn_00538eb0(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0056d780
pub fn tesobjectrefr_invoke_2(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0056_d7a0,
        crate::dispatch::forward::tesobjectrefr_forward_to_member(e, crate::word_as(this))
    );
}

// Typed from 0056d7c0
pub fn tesobjectrefr_destruct_4(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_d710,
        crate::cell_refs::operations::tesobjectrefr_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 0056e0b0
pub fn tesobjectrefr_query_offset(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_20: u32 = 0x20;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_e180,
        crate::cell_refs::operations::tesobjectrefr_query_offset_2(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_e270,
        crate::cell_refs::operations::tesobjectrefr_query_offset_3(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + FIELD_20))
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_e120,
        crate::cell_refs::operations::tesobjectrefr_invoke_offset_2(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + FIELD_20))
        )
    );
    this
}

// Typed from 0056e120
pub fn tesobjectrefr_invoke_offset_2(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_e140,
        crate::cell_refs::lifecycle::tesobjectrefr_update_field_10(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4fc0,
        crate::scene::unplaced_a_004::vec4_zero_fill(e, crate::word_as(this.addr() + FIELD_30))
    );
}

// Typed from 0056e180
pub fn tesobjectrefr_query_offset_2(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 2;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_e1e0,
        crate::cell_refs::methods::tesobjectrefr_initialize(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_07b0, crate::cell_refs::fields::tesland_write_u8(e, crate::word_as(this.addr() + FIELD_8), crate::word_as(ARGUMENT)); words this.addr() + FIELD_8, ARGUMENT);
    this
}

// Typed from 0056e270
pub fn tesobjectrefr_query_offset_3(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_e2a0,
        crate::cell_refs::lifecycle::tesobjectrefr_query_field_10(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4fa0,
        crate::scene::unplaced_a_004::vec4_default_construct(
            e,
            crate::word_as(this.addr() + FIELD_30)
        )
    );
    this
}

// Typed from 0056e4e0
pub fn tesobjectrefr_construct_3(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_e180,
        crate::cell_refs::operations::tesobjectrefr_query_offset_2(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7c10,
        crate::cell_refs::methods::extradataobjects_construct_2(
            e,
            crate::word_as(this.addr() + FIELD_20)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_8f40,
        crate::cell_refs::tesland::fn_00538f40(e, crate::word_as(this.addr() + FIELD_20))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_8f40,
        crate::cell_refs::tesland::fn_00538f40(e, crate::word_as(this.addr() + FIELD_30))
    );
    this
}

// Typed from 0056e860
pub fn tesobjectrefr_query_offset_4(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_e8d0,
        crate::cell_refs::operations::tesobjectrefr_initialize(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4fa0,
        crate::scene::unplaced_a_004::vec4_default_construct(
            e,
            crate::word_as(this.addr() + FIELD_10)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_e8a0,
        crate::cell_refs::methods::tesobjectrefr_initialize_offset(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + FIELD_10)),
            1.0f32
        )
    );
    this
}

// Typed from 0056e8d0
pub fn tesobjectrefr_initialize(e: &mut Engine, this: Ptr) -> Ptr {
    const DEFAULT_CONVEX_RADIUS: u32 = 0x010c_72bc;
    const FIELD_4: u32 = 4;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_e900,
        crate::cell_refs::lifecycle::tesobjectrefr_query_3(e, crate::word_as(this))
    );
    let radius = e.mem.f32(DEFAULT_CONVEX_RADIUS);
    e.mem.set_f32(this.addr() + FIELD_4, radius);
    this
}

// Typed from 00575650
pub fn tes_object_refr_get_world_location(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const SLOT: u32 = 0x1f4;
    let me = this.addr();
    let space = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5ca0,
        crate::cell_refs::components::tes_object_refr_get_space(e, crate::word_as(this))
    );
    let location = e.vcall(me, SLOT, &args![]).u32();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_a3c0,
        crate::cell_refs::reference_updates::bgs_world_location_bgs_world_location(
            e,
            crate::word_as(out),
            crate::word_as(location),
            crate::word_as(space)
        )
    );
    out
}

// Typed from 00575690
pub fn tes_object_refr_set_object_reference(e: &mut Engine, this: Ptr, object: u32) {
    const FIELD_20: u32 = 0x20;
    const SLOT: u32 = 0xfc;
    const FIELD_30: u32 = 0x30;
    const SLOT_2: u32 = 0x1f8;
    let me = this.addr();
    e.mem.set_u32(me + FIELD_20, object);
    let destructible = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_53d0, crate::forms::operations::bgs_destructible_object_form_is_destructible(e, crate::word_as(object)); registers object).u8();
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_46a0, crate::forms::tesform::set_destructible(e, crate::word_as(me), crate::word_as(u32::from(destructible))); words me, u32::from(destructible));
    if e.vcall(me, SLOT, &args![]).bool() {
        let flag = e
            .call(0x0055_e200, &args![Ptr::<()>::new(object + FIELD_30)])
            .bool();
        e.vcall(me, SLOT_2, &args![u32::from(flag)]);
    }
}

// Typed from 00576800
pub fn tesobjectrefr_invoke_in_order(e: &mut Engine, this: Ptr, argument: u32) {
    let found = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_6830,
        crate::cell_refs::methods::tesobjectrefr_query_offset(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_05e0,
        crate::havok::zone_target::discard_target(e, this, found)
    );
}

// Typed from 00577070
pub fn tesobjectrefr_invoke_offset_3(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_7090,
        crate::cell_refs::reference_lifecycle::tesobjectrefr_update_count(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_8f40,
        crate::cell_refs::tesland::fn_00538f40(e, crate::word_as(this.addr() + FIELD_30))
    );
}

// Typed from 00577190
pub fn tesobjectrefr_query_in_order(e: &mut Engine, this: Ptr) -> u32 {
    let inner = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_71f0,
        crate::cell_refs::reference_lifecycle::tesobjectrefr_query_slot(e, crate::word_as(this))
    );
    if inner == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0057_71d0,
            crate::dispatch::forward::tesobjectrefr_forward_6(e, crate::word_as(inner))
        )
    }
}

// Typed from 00577c10
pub fn hk_u_float8_query_offset(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_AC: u32 = 0xac;
    let body = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f40,
        crate::dispatch::scene::part_e0(e, crate::word_as(this))
    )
    .addr();
    let info = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(body))
    )
    .addr();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_7bf0,
        crate::cell_refs::reference_updates::hk_u_float8_get_ufloat8_table(
            e,
            crate::word_as(Ptr::<()>::new(info + FIELD_AC))
        )
    )
}

// Typed from 00577c40
pub fn hk_u_float8_invoke_in_order(e: &mut Engine, this: Ptr, value: f32) {
    let object = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if object != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_7c70,
            crate::cell_refs::reference_streams::hk_u_float8_update_block_bytes_2(
                e,
                crate::word_as(Ptr::<()>::new(object)),
                crate::word_as(value)
            )
        );
    }
}

// Typed from 005789b0
pub fn tes_object_refr_add_lock_change(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x48;
    const CHANGE_FLAG_LOCK: u32 = 0x1000;
    let me = this.addr();
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0056_9140,
        crate::extra_data::more_setters::lock_data_at_44(e, crate::word_as(me))
    ) != 0
    {
        e.vcall(me, SLOT, &args![CHANGE_FLAG_LOCK]);
        return;
    }
    let teleport = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
            e,
            crate::word_as(me)
        )
    );
    if teleport == 0 {
        return;
    }
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, teleport)
    )) == 0
    {
        return;
    }
    let linked = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, teleport)
    );
    if engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0056_9140,
        crate::extra_data::more_setters::lock_data_at_44(e, crate::word_as(linked))
    ) == 0
    {
        return;
    }
    let target = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, teleport)
    );
    e.vcall(target, SLOT, &args![CHANGE_FLAG_LOCK]);
}

// Typed from 00579220
pub fn tesobjectrefr_invoke_in_order_2(e: &mut Engine, this: Ptr, amount: f32, flag: u8) {
    let me = this.addr();
    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_2370,
        crate::cell_refs::fields::tes_test_bit_24_at_8(e, crate::word_as(me))
    ) {
        return;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_7ba0,
        crate::forms::fields::test_bit_23_at_8(e, crate::word_as(me))
    ) && (flag == 0)
    {
        return;
    }
    let base = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, me)
    );
    let destruction = { let arg0 = base; engine_core::typed_call!(crate::forms::FAMILY, 0x0047_5400, crate::forms::impact_records::bgs_destructible_object_form_get_destruction_form(e, crate::word_as(arg0)); registers arg0) }.u32();
    {
        let arg0 = destruction;
        let arg1 = me;
        let arg2 = amount;
        let arg3 = flag;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_5b20, crate::forms::impact_records::apply_stage_damage(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2), crate::word_as(arg3)); registers arg0, arg1, arg2, arg3)
    };
}

// Typed from 0057a3c0
pub fn tes_object_refr_update_addon_node_sounds(e: &mut Engine, this: Ptr, flag: u8) {
    const ARGUMENT: u32 = 2;
    let me = this.addr();
    let model = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(me))
    )
    .addr();
    if (model != 0)
        && engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_23e0,
            crate::game_update::tes_cells::reference_has_flags(
                e,
                crate::word_as(me),
                crate::word_as(ARGUMENT)
            )
        )
    {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_a410,
            crate::cell_refs::scene_effects::play_reference_sound(
                e,
                crate::word_as(this),
                crate::word_as(model),
                crate::word_as(flag)
            )
        );
    }
}

// Typed from 0057b410
pub fn tesobjectrefr_get_slot(e: &mut Engine, this: Ptr) -> bool {
    const SLOT: u32 = 0xb8;
    let me = this.addr();
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, me)
    )) == 0
    {
        return false;
    }
    let base = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, me)
    );
    e.vcall(base, SLOT, &args![]).bool()
}

// Typed from 0057b700
pub fn tesobjectrefr_invoke_in_order_3(e: &mut Engine, this: Ptr, form_id: u32) {
    let found = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_b730,
        crate::cell_refs::operations::tesobjectrefr_query_offset_5(
            e,
            crate::word_as(this),
            crate::word_as(form_id)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0061_ff30,
        crate::havok::zone_target::set_current_target(
            e,
            crate::word_as(this),
            crate::word_as(found)
        )
    );
}

// Typed from 0057b730
pub fn tesobjectrefr_query_offset_5(e: &mut Engine, this: Ptr, form_id: u32) -> u32 {
    const FIELD_14: u32 = 0x14;
    let held = e.mem.u32(this.addr() + FIELD_14);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_b750,
        crate::cell_refs::reference_lifecycle::tesobjectrefr_query_offset_2(
            e,
            crate::word_as(Ptr::<()>::new(held)),
            crate::word_as(form_id)
        )
    )
}

// Typed from 0057b790
pub fn tesobjectrefr_test_offset(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_40: u32 = 0x40;
    const GLOBAL_TES: u32 = 0x011d_ea10;
    let cell = e.mem.u32(this.addr() + FIELD_40);
    if cell == 0 {
        return false;
    }
    let tes = e.mem.u32(GLOBAL_TES);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_11e0, crate::cell_refs::attach::is_cell_loaded(e, crate::word_as(tes), crate::word_as(cell), 0u8); words tes, cell, 0u32)
}

// Typed from 0057c470
pub fn tesobjectrefr_construct_4(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const VTABLE_NI_POINTER_MAP_REFR_BOOL: u32 = 0x0103_0f6c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_c7e0,
        crate::cell_refs::reference_streams::tesobjectrefr_construct(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_NI_POINTER_MAP_REFR_BOOL);
    this
}

// Typed from 0057c8d0
pub fn tesobjectrefr_destruct_5(e: &mut Engine, this: Ptr) {
    const VTABLE_NI_POINTER_MAP_REFR_BOOL: u32 = 0x0103_0f6c;
    e.mem.set_u32(this.addr(), VTABLE_NI_POINTER_MAP_REFR_BOOL);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_c930,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 0057c9d0
pub fn tesobjectrefr_destruct_6(e: &mut Engine, this: Ptr) {
    const VTABLE_NI_POINTER_MAP_UINT_BOOL: u32 = 0x0103_0f8c;
    e.mem.set_u32(this.addr(), VTABLE_NI_POINTER_MAP_UINT_BOOL);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
}

// Typed from 00586480
pub fn tesworldspace_invoke_set_climate(e: &mut Engine, this: Ptr) {
    const RESET_LAND_HEIGHT: u32 = 0x0103_1920;
    const FIELD_24: u32 = 0x24;
    const FIELD_80: u32 = 0x80;
    const ARGUMENT: u32 = 0x10;
    engine_core::typed_call!(
        crate::task_queue::FAMILY,
        0x0087_ce80,
        crate::task_queue::interface::fn_0087ce80(e, crate::word_as(this), 0u32)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_ebb0,
        crate::forms::fields::bgstalkingactivator_write_u32_at_74(e, crate::word_as(this), 0u32)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_2a80,
        crate::cell_refs::fields::modelloader_write_u32_at_78(e, crate::word_as(this), 0u32)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_4150,
        crate::cell_refs::records::set_tes_world_space_f_lod_water_height(
            e,
            crate::word_as(this),
            0.0f32
        )
    );
    let land_height = e.mem.f32(RESET_LAND_HEIGHT);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6110,
        crate::cell_refs::records::set_tes_world_space_f_default_land_height(
            e,
            crate::word_as(this),
            crate::word_as(land_height)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6130,
        crate::cell_refs::records::set_tes_world_space_f_default_water_height(
            e,
            crate::word_as(this),
            0.0f32
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9100,
        crate::forms::lifecycle::tessoundfile_set_sound_file(
            e,
            crate::word_as(this.addr() + FIELD_24),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.addr() + FIELD_80),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT)
        )
    );
}

// Typed from 00587ff0
pub fn tes_world_space_add_persistent_ref(e: &mut Engine, this: Ptr, reference: Ptr) {
    if reference.is_null()
        || engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_77c0,
            crate::game_update::changes::form_temporary(e, crate::word_as(reference))
        )
    {
        return;
    }
    let cell = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_8070,
        crate::cell_refs::methods::tes_world_space_create_persistent_cell(e, crate::word_as(this))
    ))
    .ptr::<()>();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_8230,
        crate::cell_refs::scene_effects::tes_object_cell_add_reference(
            e,
            crate::word_as(cell),
            crate::word_as(reference),
            crate::word_as(0u32)
        )
    );
}

// Typed from 00588a40
pub fn tesworldspace_test(e: &mut Engine, _this: Ptr, record_type: u8) -> bool {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_8a60,
        crate::cell_refs::reference_streams::tesworldspace_test_record_type_check(
            e,
            crate::word_as(record_type)
        )
    )
}

// Typed from 00588fa0
pub fn tesworldspace_construct(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const LIST_MAP_VTABLE: u32 = 0x0103_1fac;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_90c0,
        crate::cell_refs::components::ni_t_map_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(buckets)
        )
    );
    e.mem.set_u32(this.addr(), LIST_MAP_VTABLE);
    this
}

// Typed from 00588fd0
pub fn tesworldspace_construct_2(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const OFFSET_MAP_VTABLE: u32 = 0x0103_1fcc;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_91c0,
        crate::cell_refs::components::ni_t_map_base_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(buckets)
        )
    );
    e.mem.set_u32(this.addr(), OFFSET_MAP_VTABLE);
    this
}

// Typed from 00589000
pub fn tesworldspace_construct_3(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    const CELL_MAP_VTABLE: u32 = 0x0103_1fec;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_92c0,
        crate::cell_refs::components::ni_t_map_base_construct_3(
            e,
            crate::word_as(this),
            crate::word_as(buckets)
        )
    );
    e.mem.set_u32(this.addr(), CELL_MAP_VTABLE);
    this
}

// Typed from 00589130
pub fn tesworldspace_destruct(e: &mut Engine, this: Ptr) {
    const LIST_MAP_VTABLE: u32 = 0x0103_1fac;
    e.mem.set_u32(this.addr(), LIST_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_9190,
        crate::cell_refs::components::ni_t_map_base_destruct(e, crate::word_as(this))
    );
}

// Typed from 00589230
pub fn tesworldspace_destruct_2(e: &mut Engine, this: Ptr) {
    const OFFSET_MAP_VTABLE: u32 = 0x0103_1fcc;
    e.mem.set_u32(this.addr(), OFFSET_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_9290,
        crate::cell_refs::components::ni_t_map_base_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 00589330
pub fn tesworldspace_destruct_3(e: &mut Engine, this: Ptr) {
    const CELL_MAP_VTABLE: u32 = 0x0103_1fec;
    e.mem.set_u32(this.addr(), CELL_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_9390,
        crate::cell_refs::components::ni_t_map_base_destruct_3(e, crate::word_as(this))
    );
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0043_5e20, extra_friend_hits_get_hit_count(Ptr) -> u32),
        entry!(0x0043_7ab0, extra_patrol_ref_in_use_data_get_can_be_used_by(Ptr, Ptr) -> bool),
        entry!(0x0043_81b0, fixed_string_destruct(Ptr)),
        entry!(0x0043_81d0, fixed_string_release(Ptr)),
        entry!(0x0043_8eb0, mapmarkerdata_query(Ptr) -> u32),
        entry!(0x0043_8ed0, map_marker_data_get_visible(Ptr) -> bool),
        entry!(0x0043_8ef0, map_marker_data_get_travel_loc(Ptr) -> bool),
        entry!(0x0043_8f10, map_marker_data_get_hidden(Ptr) -> bool),
        entry!(0x0043_8f90, multi_bound_marker_data_save(Ptr)),
        entry!(0x0043_9060, multi_bound_marker_data_compare(Ptr, Ptr) -> bool),
        entry!(0x0043_9090, multi_bound_marker_data_differs(Ptr, Ptr) -> bool),
        entry!(0x0043_9150, multi_bound_marker_data_is_default(Ptr) -> bool),
        entry!(0x0043_91c0, ni_alpha_property_construct(Ptr) -> Ptr),
        entry!(0x0043_9320, ni_alpha_property_destruct(Ptr)),
        entry!(0x0043_9340, ni_alpha_property_set_field_1(Ptr, u16)),
        entry!(0x0043_9390, ni_alpha_property_set_field_5(Ptr, u16)),
        entry!(0x0043_93e0, ni_alpha_property_set_field_10(Ptr, u16)),
        entry!(
            0x0043_a210,
            door_teleport_data_set_connected_cells_public(Ptr, Ptr, u8)
        ),
        entry!(0x0043_a390, door_teleport_data_get_teleport_world_location(Ptr, Ptr) -> Ptr),
        entry!(0x0043_a810, teleportdata_update_set_first_word(Ptr, Ptr)),
        entry!(0x0043_aaf0, model_model(Ptr, u32, Ptr, u8, u8) -> Ptr),
        entry!(0x0043_ab70, model_destructor(Ptr)),
        entry!(0x0043_b250, modelloader_read_global_shared_property_second() -> Ptr),
        entry!(0x0043_b2a0, modelloader_read_global_shared_property_first() -> Ptr),
        entry!(0x0043_b750, modelloader_destruct(Ptr)),
        entry!(0x0043_b9f0, ni_fixed_string_query_offset(Ptr, Ptr) -> Ptr),
        entry!(0x0043_bde0, queued_file_notify_child_finished(Ptr, Ptr)),
        entry!(0x0043_be60, modelloader_construct(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0043_bef0, modelloader_construct_2(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0043_bf80, modelloader_destruct_2(Ptr)),
        entry!(0x0043_c0d0, modelloader_invoke_set_flag_bit_2(Ptr, u8)),
        entry!(0x0043_c100, modelloader_invoke_set_flag_bit_4(Ptr, u8)),
        entry!(0x0043_c4c0, bs_texture_palette_get_texture(u32, Ptr)),
        entry!(0x0043_c4f0, modelloader_test_texture_map_find(Ptr, u32, Ptr) -> bool),
        entry!(0x0043_c6e0, modelloader_construct_3(Ptr, u32, u32, u32, u8, u8) -> Ptr),
        entry!(0x0043_c830, modelloader_destruct_3(Ptr)),
        entry!(0x0043_c890, tes_model_construct(Ptr, Ptr, u32, u32, u8, u8) -> Ptr),
        entry!(0x0043_c960, modelloader_construct_4(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0043_ccc0, modelloader_invoke_set_flag_bit_4_2(Ptr, u8)),
        entry!(0x0043_cf60, modelloader_invoke_set_flag_bit_8(Ptr, u8)),
        entry!(0x0043_d090, bs_stream_destructor(Ptr)),
        entry!(0x0043_d540, modelloader_construct_5(Ptr, u32, u32, Ptr) -> Ptr),
        entry!(0x0043_d5b0, queued_texture_destruct(Ptr)),
        entry!(0x0043_d670, queued_tree_billboard_finish(Ptr)),
        entry!(0x0043_d690, iomanager_add_post_process_task(Ptr)),
        entry!(0x0043_d850, tes_model_construct_2(Ptr, Ptr, Ptr, u32, u32) -> Ptr),
        entry!(0x0043_d8f0, queued_model_destruct(Ptr)),
        entry!(0x0043_daa0, modelloader_finish(Ptr)),
        entry!(0x0043_e080, queued_magic_item_check_finished(Ptr)),
        entry!(0x0043_e0f0, queued_kf_queued_kf(Ptr, u32, u32) -> Ptr),
        entry!(0x0043_e1b0, queued_file_entry_destruct(Ptr)),
        entry!(0x0043_e210, queued_file_entry_construct(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0043_e4b0, queued_kf_finish(Ptr)),
        entry!(0x0043_e580, queued_kf_construct(Ptr, u32, u32, Ptr, Ptr) -> Ptr),
        entry!(0x0043_e630, queued_kf_destruct(Ptr)),
        entry!(0x0043_e770, queued_anim_idle_check_finished(Ptr)),
        entry!(0x0043_e7b0, queued_anim_idle_post_process(Ptr)),
        entry!(0x0043_e840, queued_anim_idle_cancel(Ptr, u32, u32)),
        entry!(0x0043_e8b0, modelloader_construct_6(Ptr, u32, u32, Ptr, Ptr) -> Ptr),
        entry!(0x0043_e920, modelloader_destruct_4(Ptr)),
        entry!(0x0043_e940, queued_replacement_kf_finish(Ptr)),
        entry!(0x0043_e9b0, queued_replacement_kf_post_process(Ptr)),
        entry!(0x0043_ea30, modelloader_update_task_state_at_least_4(Ptr)),
        entry!(
            0x0043_eac0,
            queued_replacement_kf_list_cancel(Ptr, u32, u32)
        ),
        entry!(0x0043_ec20, queued_head_queue_me(Ptr)),
        entry!(0x0043_ec60, queued_head_check_finished(Ptr)),
        entry!(0x0043_eff0, queued_helmet_post_process(Ptr)),
        entry!(0x0043_f1f0, modelloader_invoke_set_flag_bit_1(Ptr, u8)),
        entry!(0x0043_f2b0, queued_helmet_finish(Ptr)),
        entry!(0x0043_fad0, ni_pointer_address_of_offset(Ptr) -> Ptr),
        entry!(0x0043_fb10, queued_helmet_cancel(Ptr, u32, u32)),
        entry!(0x0044_04c0, modelloader_construct_7(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x0044_0540, io_task_construct(Ptr, u32) -> Ptr),
        entry!(0x0044_05b0, modelloader_invoke(Ptr, u8)),
        entry!(0x0044_06b0, io_task_destruct(Ptr)),
        entry!(0x0044_08f0, queued_reference_cancel(Ptr, u32, u32)),
        entry!(0x0044_0dc0, queued_reference_get_description(Ptr, u32, u32) -> bool),
        entry!(0x0044_0e50, modelloader_construct_8(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0044_0eb0, modelloader_destruct_5(Ptr)),
        entry!(0x0044_11d0, modelloader_construct_9(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0044_1200, queued_actor_queue_me(Ptr)),
        entry!(0x0044_1440, modelloader_construct_10(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0044_14f0, queued_reference_destruct(Ptr)),
        entry!(0x0044_18b0, modelloader_call_member_reference_query(Ptr)),
        entry!(0x0044_1920, modelloader_construct_11(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0044_1980, modelloader_destruct_6(Ptr)),
        entry!(0x0044_1b20, modelloader_construct_12(Ptr, u32) -> Ptr),
        entry!(0x0044_1b80, modelloader_destruct_7(Ptr)),
        entry!(0x0044_1f80, modelloader_construct_13(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0044_2040, queued_file_load_destruct(Ptr)),
        entry!(0x0044_20b0, queued_file_load_construct(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0044_2130, queued_file_load_construct_2(Ptr, Ptr, Ptr) -> Ptr),
        entry!(
            0x0044_3aa0,
            modelloader_call_member_task_pointer_assign(Ptr, Ptr)
        ),
        entry!(0x0044_6dc0, modelloader_query_offset(Ptr) -> u32),
        entry!(0x0044_6e30, modelloader_read_global()),
        entry!(0x0044_6f00, modelloader_read_global_2() -> u32),
        entry!(0x0044_6f10, modelloader_read_global_3()),
        entry!(0x0044_6f20, modelloader_invoke_offset(Ptr)),
        entry!(0x0044_6f40, modelloader_invoke_current_thread_id(Ptr)),
        entry!(0x0044_6f90, modelloader_read_global_4()),
        entry!(0x0044_6fa0, modelloader_invoke_offset_2(Ptr)),
        entry!(0x0044_6fc0, modelloader_invoke_current_thread_id_2(Ptr)),
        entry!(0x0044_89b0, model_loader_load_addon_nodes(Ptr, Ptr, u32)),
        entry!(0x0044_8a40, modelloader_test_argument(Ptr) -> bool),
        entry!(0x0044_afe0, modelloader_construct_14(Ptr, Ptr) -> Ptr),
        entry!(0x0044_b030, modelloader_destruct_8(Ptr)),
        entry!(0x0044_b070, modelloader_initialize(Ptr, Ptr) -> Ptr),
        entry!(0x0044_b0c0, modelloader_construct_15(Ptr, Ptr) -> Ptr),
        entry!(0x0044_b160, modelloader_destruct_9(Ptr)),
        entry!(0x0044_b220, modelloader_initialize_2(Ptr, Ptr) -> Ptr),
        entry!(0x0044_b270, modelloader_construct_16(Ptr, Ptr) -> Ptr),
        entry!(0x0044_b2c0, modelloader_destruct_10(Ptr)),
        entry!(0x0044_b300, modelloader_initialize_3(Ptr, Ptr) -> Ptr),
        entry!(0x0044_f4f0, modelloader_destruct_11(Ptr)),
        entry!(0x0044_f560, modelloader_read_global_5() -> Ptr),
        entry!(0x0044_f570, ensure_ini_collection()),
        entry!(0x0044_f600, modelloader_construct_17(Ptr) -> Ptr),
        entry!(0x0045_0d00, tes_destruct(Ptr)),
        entry!(0x0049_ec80, bgsautowater_construct(Ptr) -> Ptr),
        entry!(0x0049_ee60, bgsautowater_invoke(Ptr, u8)),
        entry!(0x0049_f190, bgsautowater_test_argument_4(Ptr, u32) -> bool),
        entry!(0x0049_f640, bgsautowater_construct_2(Ptr) -> Ptr),
        entry!(0x0049_fe20, bgs_decal_manager_destruct(Ptr)),
        entry!(0x0049_fef0, initialize_globals() -> Ptr),
        entry!(0x0049_ff80, initialize_globals_2()),
        entry!(0x0049_fff0, bgs_decal_manager_invoke_in_order(Ptr)),
        entry!(
            0x004a_0dd0,
            bgsdecalmanager_invoke_text_set_screen_space_camera_data(Ptr, u32)
        ),
        entry!(0x004a_0e10, bgsdecalmanager_test_offset(Ptr, u32, u8) -> bool),
        entry!(0x004a_1a30, bgsdecalmanager_destruct(Ptr)),
        entry!(0x004a_3a70, bgsdecalmanager_construct(Ptr) -> Ptr),
        entry!(0x004a_3b30, bgsdecalmanager_construct_2(Ptr) -> Ptr),
        entry!(
            0x004a_3b70,
            bgsdecalmanager_invoke_hit_array_constructor(Ptr)
        ),
        entry!(0x004a_3bc0, bgsdecalmanager_destruct_2(Ptr)),
        entry!(0x004a_3d00, hkp_world_ray_cast_output_construct(Ptr) -> Ptr),
        entry!(0x004a_3d20, hkp_shape_ray_cast_output_construct(Ptr) -> Ptr),
        entry!(0x004a_3d40, hkp_shape_ray_cast_collector_output_construct(Ptr) -> Ptr),
        entry!(
            0x004a_3f40,
            hk_length_call_member_default_length_vector(Ptr, Ptr)
        ),
        entry!(0x004a_3f90, hk_length_call_member_hk_length(Ptr, Ptr)),
        entry!(0x004a_4040, interface_manager_read_global() -> bool),
        entry!(0x004a_40a0, query_offset(Ptr) -> f32),
        entry!(0x004a_40c0, query_offset_2(Ptr) -> f32),
        entry!(0x004a_40e0, tes_actor_base_data_query_offset(Ptr) -> f32),
        entry!(0x004a_4100, test_offset(Ptr) -> bool),
        entry!(0x004a_4140, test_offset_2(Ptr) -> bool),
        entry!(0x004a_4180, test_offset_3(Ptr) -> bool),
        entry!(0x004a_41c0, virtual_actor_path_handler_query_offset(Ptr) -> f32),
        entry!(0x004a_41e0, query_offset_3(Ptr) -> u16),
        entry!(0x004a_4220, bgs_save_form_buffer_get_form(Ptr) -> u32),
        entry!(0x004a_4240, query_elapsed_time_owner() -> f32),
        entry!(0x004a_4c90, bgsprimitive_query(Ptr, Ptr) -> u32),
        entry!(0x004a_5200, bgsprimitive_query_offset(Ptr, Ptr) -> Ptr),
        entry!(0x004a_5230, bgsprimitive_query_step(Ptr, Ptr) -> Ptr),
        entry!(0x004a_5280, bgsprimitive_construct(Ptr) -> Ptr),
        entry!(0x004a_61f0, bgsprimitive_construct_2(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x004a_6310, ni_pointer_destruct(Ptr)),
        entry!(0x004a_6370, bgsprimitive_construct_3(Ptr) -> Ptr),
        entry!(0x004a_7130, bgsprimitive_destruct(Ptr)),
        entry!(0x004a_7150, bgsprimitive_construct_4(Ptr) -> Ptr),
        entry!(0x004a_7c20, bgsprimitive_invoke(Ptr)),
        entry!(0x004a_ae50, bipedanim_invoke(Ptr)),
        entry!(
            0x004a_aff0,
            bipedanim_invoke_objects_offset(Ptr, u32, u8, Ptr)
        ),
        entry!(0x004a_b020, bipedanim_update_must_defer(Ptr, Ptr, u8, Ptr)),
        entry!(0x004a_d050, bipedanim_query_argument(Ptr, f32) -> Ptr),
        entry!(0x004a_d270, ni_cloning_process_destructor(Ptr)),
        entry!(0x004a_de20, bipedanim_invoke_2(Ptr)),
        entry!(0x004a_fad0, bipedanim_invoke_step(Ptr)),
        entry!(0x004d_52f0, lip_synch_anim_load_from_file(u32) -> u32),
        entry!(0x004d_9ab0, ragdolldata_test(Ptr, Ptr) -> bool),
        entry!(0x004d_9fa0, ragdolldata_invoke_argument(Ptr, u8)),
        entry!(0x004d_cd30, renderer_query_in_order(Ptr, u32) -> u8),
        entry!(0x004d_cdb0, renderer_query_adapter_list_pointer(u32) -> u32),
        entry!(0x004d_e2d0, renderer_query(Ptr, u8) -> Ptr),
        entry!(0x004e_4430, teswater_query(f32) -> f32),
        entry!(0x004e_4470, teswater_query_2(f32) -> f32),
        entry!(0x004e_44b0, teswater_query_3(f32) -> f32),
        entry!(
            0x004e_5df0,
            tes_water_system_remove_tes_object_from_water_group(Ptr, u32, u32, f32)
        ),
        entry!(0x004e_7730, teswater_query_4(Ptr, f32, u32, u32, bool, bool) -> u32),
        entry!(0x004e_a980, ni_pointer_get_offset(u32) -> u32),
        entry!(0x004e_a9a0, ni_pointer_get_terrain_pointer_a(u32) -> u32),
        entry!(0x004e_a9c0, ni_pointer_get_terrain_pointer_b(u32) -> u32),
        entry!(0x004e_a9e0, ni_pointer_get_terrain_pointer_c(u32) -> u32),
        entry!(0x004e_ba90, teswater_destruct(u32)),
        entry!(0x004e_d7a0, teswater_construct(u32, u32) -> u32),
        entry!(0x004e_d7d0, teswater_construct_2(u32, u32) -> u32),
        entry!(0x0052_7cb0, exterior_cell_loader_task_run(Ptr)),
        entry!(0x0052_7d00, exterior_cell_loader_task_post_process(Ptr)),
        entry!(0x0052_7d80, exterior_cell_loader_task_cancel(Ptr)),
        entry!(0x0052_7e50, exteriorcellloader_invoke_in_order(Ptr)),
        entry!(0x0052_7eb0, exteriorcellloader_initialize_globals()),
        entry!(0x0052_7f40, exteriorcellloader_initialize_globals_2()),
        entry!(0x0052_8540, exterior_cell_loader_cancel_all_cell_loads(Ptr)),
        entry!(0x0052_9690, imagespacemodifierinstance_destruct(Ptr)),
        entry!(0x0052_a040, imagespacemodifierinstance_destruct_2(Ptr)),
        entry!(0x0052_a650, imagespacemodifierinstance_destruct_3(Ptr)),
        entry!(0x0053_9f50, tesland_destruct(Ptr, u32, u32) -> Ptr),
        entry!(0x0053_df00, tesland_get_p_loaded_data(Ptr) -> u32),
        entry!(0x0054_0700, tesland_construct(Ptr) -> Ptr),
        entry!(0x0054_0780, tesland_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0054_0830, tesland_construct_3(Ptr, u16, u16) -> Ptr),
        entry!(0x0054_08e0, tesland_destruct_2(Ptr)),
        entry!(0x0054_09b0, tesland_destruct_3(Ptr)),
        entry!(0x0054_1c80, tesobjectcell_query(Ptr) -> u32),
        entry!(0x0054_43e0, tesobjectcell_test_cell_flag_20(Ptr) -> bool),
        entry!(0x0054_6930, tesobjectcell_address_of_offset(Ptr) -> Ptr),
        entry!(0x0054_6c70, tesobjectcell_invoke_detach_time_source(Ptr)),
        entry!(0x0055_3300, tesobjectcell_query_argument_1(u32) -> u32),
        entry!(0x0055_3440, tesobjectcell_invoke_holder_get_world(Ptr, u32)),
        entry!(0x0055_3480, tesobjectcell_update_holder_get_world(Ptr, u32)),
        entry!(0x0055_34f0, tesobjectcell_update_offset(Ptr, u32)),
        entry!(0x0055_3520, tesobjectcell_destruct(Ptr)),
        entry!(0x0055_35c0, hkp_world_cinfo_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0055_45b0, tesobjectcell_invoke(Ptr)),
        entry!(0x0055_45d0, tesobjectcell_invoke_2(Ptr)),
        entry!(0x0055_4810, tes_object_cell_is_form_cell_child(Ptr) -> u8),
        entry!(0x0055_4880, tesobjectcell_test(Ptr, u8) -> bool),
        entry!(0x0055_4910, tesobjectcell_query_cell_havok_world(Ptr) -> u8),
        entry!(0x0055_4960, tesobjectcell_get3_d(Ptr, u8)),
        entry!(0x0055_7da0, render_test_cell_construct(Ptr) -> Ptr),
        entry!(0x0055_8690, tesobjectcell_construct(Ptr) -> Ptr),
        entry!(0x0055_86c0, tesobjectcell_invoke_3(Ptr)),
        entry!(0x0055_94b0, ni_t_array_construct(Ptr, u16, u16) -> Ptr),
        entry!(0x0055_95e0, bs_scrap_map_bs_scrap_map(Ptr, u32, u8) -> Ptr),
        entry!(0x0055_96e0, scrap_heap_destruct(Ptr)),
        entry!(0x0055_97d0, add_tail_update_list_allocate_node(Ptr, Ptr)),
        entry!(0x0055_9810, tesobjectcell_destruct_2(Ptr)),
        entry!(0x0055_9cc0, ni_t_map_base_construct(Ptr, u32) -> Ptr),
        entry!(0x0055_9e50, tesobjectcell_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0055_9f90, tesobjectcell_destruct_3(Ptr)),
        entry!(0x0055_a020, tesobjectcell_query_offset(Ptr) -> Ptr),
        entry!(0x0055_a160, tesobjectcell_query_allocate(Ptr) -> Ptr),
        entry!(0x0055_a2f0, tes_object_refr_tes_object_refr(Ptr) -> Ptr),
        entry!(0x0055_ac90, tesobjectrefr_update_memset(Ptr)),
        entry!(0x0056_0c80, hk_quaternion_query_quaternion_set_0(Ptr, Ptr) -> Ptr),
        entry!(0x0056_0d10, tesobjectrefr_get_stride(Ptr, u32) -> Ptr),
        entry!(0x0056_21f0, tesobjectrefr_invoke_offset(Ptr, u32)),
        entry!(0x0056_31e0, tesobjectrefr_test(Ptr, u32) -> bool),
        entry!(0x0056_8fa0, tes_object_refr_get_linked_door_teleport_position(Ptr) -> u32),
        entry!(0x0056_91b0, tes_object_refr_get_lock_level(Ptr) -> u32),
        entry!(0x0056_9250, tes_object_refr_lock(Ptr)),
        entry!(0x0056_92a0, tes_object_refr_un_lock(Ptr)),
        entry!(0x0056_d5f0, tesobjectrefr_construct(Ptr) -> Ptr),
        entry!(0x0056_d610, tesobjectrefr_construct_2(Ptr) -> Ptr),
        entry!(0x0056_d6e0, tesobjectrefr_destruct(Ptr, u32) -> Ptr),
        entry!(0x0056_d710, tesobjectrefr_destruct_2(Ptr)),
        entry!(0x0056_d730, tesobjectrefr_invoke(Ptr)),
        entry!(0x0056_d750, tesobjectrefr_destruct_3(Ptr, u32) -> Ptr),
        entry!(0x0056_d780, tesobjectrefr_invoke_2(Ptr)),
        entry!(0x0056_d7c0, tesobjectrefr_destruct_4(Ptr)),
        entry!(0x0056_e0b0, tesobjectrefr_query_offset(Ptr) -> Ptr),
        entry!(0x0056_e120, tesobjectrefr_invoke_offset_2(Ptr)),
        entry!(0x0056_e180, tesobjectrefr_query_offset_2(Ptr) -> Ptr),
        entry!(0x0056_e270, tesobjectrefr_query_offset_3(Ptr) -> Ptr),
        entry!(0x0056_e4e0, tesobjectrefr_construct_3(Ptr) -> Ptr),
        entry!(0x0056_e860, tesobjectrefr_query_offset_4(Ptr) -> Ptr),
        entry!(0x0056_e8d0, tesobjectrefr_initialize(Ptr) -> Ptr),
        entry!(0x0057_5650, tes_object_refr_get_world_location(Ptr, Ptr) -> Ptr),
        entry!(0x0057_5690, tes_object_refr_set_object_reference(Ptr, u32)),
        entry!(0x0057_6800, tesobjectrefr_invoke_in_order(Ptr, u32)),
        entry!(0x0057_7070, tesobjectrefr_invoke_offset_3(Ptr)),
        entry!(0x0057_7190, tesobjectrefr_query_in_order(Ptr) -> u32),
        entry!(0x0057_7c10, hk_u_float8_query_offset(Ptr) -> f32),
        entry!(0x0057_7c40, hk_u_float8_invoke_in_order(Ptr, f32)),
        entry!(0x0057_89b0, tes_object_refr_add_lock_change(Ptr)),
        entry!(0x0057_9220, tesobjectrefr_invoke_in_order_2(Ptr, f32, u8)),
        entry!(
            0x0057_a3c0,
            tes_object_refr_update_addon_node_sounds(Ptr, u8)
        ),
        entry!(0x0057_b410, tesobjectrefr_get_slot(Ptr) -> bool),
        entry!(0x0057_b700, tesobjectrefr_invoke_in_order_3(Ptr, u32)),
        entry!(0x0057_b730, tesobjectrefr_query_offset_5(Ptr, u32) -> u32),
        entry!(0x0057_b790, tesobjectrefr_test_offset(Ptr) -> bool),
        entry!(0x0057_c470, tesobjectrefr_construct_4(Ptr, u32) -> Ptr),
        entry!(0x0057_c8d0, tesobjectrefr_destruct_5(Ptr)),
        entry!(0x0057_c9d0, tesobjectrefr_destruct_6(Ptr)),
        entry!(0x0058_6480, tesworldspace_invoke_set_climate(Ptr)),
        entry!(0x0058_7ff0, tes_world_space_add_persistent_ref(Ptr, Ptr)),
        entry!(0x0058_8a40, tesworldspace_test(Ptr, u8) -> bool),
        entry!(0x0058_8fa0, tesworldspace_construct(Ptr, u32) -> Ptr),
        entry!(0x0058_8fd0, tesworldspace_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0058_9000, tesworldspace_construct_3(Ptr, u32) -> Ptr),
        entry!(0x0058_9130, tesworldspace_destruct(Ptr)),
        entry!(0x0058_9230, tesworldspace_destruct_2(Ptr)),
        entry!(0x0058_9330, tesworldspace_destruct_3(Ptr)),
    ]
}
