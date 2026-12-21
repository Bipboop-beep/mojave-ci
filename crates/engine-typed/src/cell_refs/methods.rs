//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

// Typed from 00408da0
pub fn mapmarkerdata_get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const EMPTY_TEXT: u32 = 0x0101_1584;
    let string = this.addr() + FIELD_4;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, string)
    )) == 0
    {
        EMPTY_TEXT
    } else {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, string)
        )
    }
}

// Typed from 00435630
pub fn extra_multi_bound_data_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const BS_EXTRA_DATA_TYPE: u32 = 0x0118_3b2c;
    const EXTRA_MULTI_BOUND_DATA_TYPE: u32 = 0x0118_4f74;
    const P_BOUND: u32 = 0xc;
    let cast = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                BS_EXTRA_DATA_TYPE,
                EXTRA_MULTI_BOUND_DATA_TYPE,
                0u32
            ],
        )
        .ptr::<()>();
    if cast.is_null() {
        return true;
    }
    let other_bound = Ptr::<()>::new(e.mem.u32(cast.byte_add(P_BOUND).addr()));
    let bound = Ptr::<()>::new(e.mem.u32(this.byte_add(P_BOUND).addr()));
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9060,
        crate::cell_refs::operations::multi_bound_marker_data_compare(
            e,
            crate::word_as(bound),
            crate::word_as(other_bound)
        )
    )
}

// Typed from 00435de0
pub fn extradataobjects_construct(e: &mut Engine, this: Ptr, value: f32) -> Ptr {
    e.mem
        .set_u32(this.addr(), engine_core::x87::x87_quiet(value).to_bits());
    this
}

// Typed from 00436d80
pub fn extradataobjects_destruct(e: &mut Engine, this: Ptr) {
    const EXTRA_FACTION_CHANGES_VTABLE: u32 = 0x0101_5f30;
    const P_FACTION_CHANGES: u32 = 0xc;
    e.mem.set_u32(this.addr(), EXTRA_FACTION_CHANGES_VTABLE);
    let list = Ptr::<()>::new(e.mem.u32(this.byte_add(P_FACTION_CHANGES).addr()));
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(list))
    );
    if !list.is_null() {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
        );
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_ecb0,
        crate::cell_refs::extra_list::extra_data_drop(e, crate::word_as(this))
    );
}

// Typed from 00437240
pub fn extradataobjects_initialize_offset(e: &mut Engine, this: Ptr, source: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    if source.is_null() {
        return;
    }
    let radius = e.mem.u32(source.addr());
    e.mem
        .set_u32(this.addr(), engine_core::x87::x87_quiet_bits(radius));
    let range = e.mem.u32(source.addr() + FIELD_4);
    e.mem.set_u32(this.addr() + FIELD_4, range);
    let percentage = e.mem.u32(source.addr() + FIELD_8);
    e.mem.set_u32(
        this.addr() + FIELD_8,
        engine_core::x87::x87_quiet_bits(percentage),
    );
    let reference = e.mem.u32(source.addr() + FIELD_C);
    e.mem.set_u32(this.addr() + FIELD_C, reference);
}

// Typed from 00437a30
pub fn extra_patrol_ref_in_use_data_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const USER: u32 = 0xc;
    e.mem.u32(this.byte_add(USER).addr()) != e.mem.u32(other.byte_add(USER).addr())
}

// Typed from 00437bd0
pub fn extradataobjects_test_reference_kind(e: &mut Engine, this: Ptr) -> bool {
    const LIMIT: u32 = 3;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004f_8960,
        crate::dispatch::refs::word_108(e, crate::word_as(this))
    ) == LIMIT
}

// Typed from 00437bf0
pub fn extradataobjects_test_reference_kind_2(e: &mut Engine, this: Ptr) -> bool {
    const LIMIT: u32 = 5;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004f_8960,
        crate::dispatch::refs::word_108(e, crate::word_as(this))
    ) == LIMIT
}

// Typed from 00437c10
pub fn extradataobjects_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this)
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.addr() + FIELD_10)
    );
    this
}

// Typed from 00438170
pub fn fixed_string_construct(e: &mut Engine, this: Ptr, text: u32) -> Ptr {
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    let value = if text == 0 {
        e.mem.u32(EMPTY_FIXED_STRING)
    } else {
        e.call(0x00a5_b690, &args![text]).u32()
    };
    e.mem.set_u32(this.addr(), value);
    this
}

// Typed from 00438210
pub fn extradataobjects_get_step(e: &mut Engine, slot: Ptr) -> u32 {
    const STEP: u32 = 8;
    e.mem.u32(slot.addr()).wrapping_sub(STEP)
}

// Typed from 00438df0
pub fn mapmarkerdata_initialize_slot(e: &mut Engine, this: Ptr, source: Ptr) {
    const SLOT: u32 = 8;
    const C_FLAGS: u32 = 0xc;
    const S_TYPE: u32 = 0xe;
    const P_REPUTATION: u32 = 0x10;
    e.vcall(this.addr(), SLOT, &args![source]);
    let flags = e.mem.u8(source.byte_add(C_FLAGS).addr());
    e.mem.set_u8(this.byte_add(C_FLAGS).addr(), flags);
    let kind = e.mem.u16(source.byte_add(S_TYPE).addr());
    e.mem.set_u16(this.byte_add(S_TYPE).addr(), kind);
    let reputation = e.mem.u32(source.byte_add(P_REPUTATION).addr());
    e.mem
        .set_u32(this.byte_add(P_REPUTATION).addr(), reputation);
}

// Typed from 00438e40
pub fn map_marker_data_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const SLOT: u32 = 0xc;
    const C_FLAGS: u32 = 0xc;
    const S_TYPE: u32 = 0xe;
    const P_REPUTATION: u32 = 0x10;
    ((e.vcall(this.addr(), SLOT, &args![other]).bool()
        || e.mem.u8(this.byte_add(C_FLAGS).addr()) != e.mem.u8(other.byte_add(C_FLAGS).addr()))
        || e.mem.u16(this.byte_add(S_TYPE).addr()) != e.mem.u16(other.byte_add(S_TYPE).addr()))
        || e.mem.u32(this.byte_add(P_REPUTATION).addr())
            != e.mem.u32(other.byte_add(P_REPUTATION).addr())
}

// Typed from 00439f90
pub fn multi_bound_marker_data_is_marker_form(e: &mut Engine, reference: Ptr) -> bool {
    const MULTI_BOUND_FORM_A: u32 = 0x011c_a230;
    const MULTI_BOUND_FORM_B: u32 = 0x011c_a238;
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    (form == e.mem.u32(MULTI_BOUND_FORM_A))
        || ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, reference)
        )) == e.mem.u32(MULTI_BOUND_FORM_B))
}

// Typed from 0043a2b0
pub fn door_teleport_data_get_teleport_cell(e: &mut Engine, this: Ptr) -> u32 {
    let door = e.mem.u32(this.addr());
    if door == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(door))
    )
}

// Typed from 0043a2e0
pub fn door_teleport_data_get_teleport_cell_map_name(e: &mut Engine, this: Ptr, name: Ptr) {
    const EMPTY_STRING: u32 = 0x0101_1584;
    let door = e.mem.u32(this.addr());
    if door == 0 {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(name),
                crate::word_as(EMPTY_STRING),
                crate::word_as(0u32)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_8870,
            crate::cell_refs::scene_effects::reference_location_name(
                e,
                crate::word_as(door),
                crate::word_as(name)
            )
        );
    }
}

// Typed from 0043a3f0
pub fn teleportdata_get_space(e: &mut Engine, this: Ptr) -> u32 {
    let door = e.mem.u32(this.addr());
    if door == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5ca0,
        crate::cell_refs::components::tes_object_refr_get_space(e, crate::word_as(door))
    )
}

// Typed from 0043a860
pub fn door_teleport_data_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const C_FLAGS: u32 = 0x1c;
    let mine = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    );
    let theirs = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, other)
    );
    if mine != theirs {
        return true;
    }
    let theirs = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(other))
    );
    let mine = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(this))
    );
    if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_9090, crate::cell_refs::operations::multi_bound_marker_data_differs(e, crate::word_as(mine), crate::word_as(theirs)); registers mine, theirs).u8() != 0 {
        return true;
    }
    let theirs = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(other))
    )
    .addr();
    let mine = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(this))
    )
    .addr();
    if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_9090, crate::cell_refs::operations::multi_bound_marker_data_differs(e, crate::word_as(mine), crate::word_as(theirs)); registers mine, theirs).u8() != 0 {
        return true;
    }
    e.mem.u8(this.byte_add(C_FLAGS).addr()) != e.mem.u8(other.byte_add(C_FLAGS).addr())
}

// Typed from 0043a9f0
pub fn teleportdata_update_lookup_form(e: &mut Engine, this: Ptr) {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
    let id = e.mem.u32(this.addr());
    if id == 0 {
        return;
    }
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let door = e
        .call(
            0x00ec_43fb,
            &args![form, 0u32, TYPE_TES_FORM, TYPE_TES_OBJECT_REFR, 0u32],
        )
        .u32();
    e.mem.set_u32(this.addr(), door);
}

// Typed from 0043acb0
pub fn modelloader_call_member_interlocked_decrement(e: &mut Engine, this: Ptr) {
    const I_MANUAL_REF_COUNT: u32 = 8;
    if e.mem.i32(this.byte_add(I_MANUAL_REF_COUNT).addr()) > 0 {
        let counter = this.byte_add(I_MANUAL_REF_COUNT);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_19a0,
            crate::dispatch::refs::decrement(e, crate::word_as(counter))
        );
    }
}

// Typed from 0043b1e0
pub fn modelloader_address_of_offset(e: &mut Engine, stream: Ptr) -> u32 {
    const FIELD_21C: u32 = 0x21c;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, stream.byte_add(FIELD_21C))
    )
}

// Typed from 0043b260
pub fn modelloader_get_offset(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const FIELD_18: u32 = 0x18;
    (e.mem.u16(this.addr() + FIELD_18)) == (e.mem.u16(other.addr() + FIELD_18))
}

// Typed from 0043b2b0
pub fn message_handler_inc_disable_warning_count(e: &mut Engine, increment: u8) {
    const DISABLE_WARNING_COUNT: u32 = 0x0120_2d6c;
    if increment != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_b460,
            crate::dispatch::refs::increment(e, crate::word_as(DISABLE_WARNING_COUNT))
        );
    } else {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_19a0,
            crate::dispatch::refs::decrement(e, crate::word_as(DISABLE_WARNING_COUNT))
        );
    }
    if e.mem.i32(DISABLE_WARNING_COUNT) < 0 {
        e.mem.set_i32(DISABLE_WARNING_COUNT, 0i32);
    }
}

// Typed from 0043ba60
pub fn modelloader_invoke_fixed_string_refcount(e: &mut Engine, handle: Ptr) {
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    if e.mem.u32(handle.addr()) != e.mem.u32(EMPTY_FIXED_STRING) {
        let counter = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8210,
            crate::cell_refs::methods::extradataobjects_get_step(e, crate::word_as(handle))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_b460,
            crate::dispatch::refs::increment(e, crate::word_as(counter))
        );
    }
}

// Typed from 0043bac0
pub fn modelloader_call_member_interlocked_decrement_2(e: &mut Engine, this: Ptr) {
    const I_NUM_CHILDREN_FINISHED: u32 = 0x10;
    if i32::from_ne_bytes(
        e.mem
            .u32(this.byte_add(I_NUM_CHILDREN_FINISHED).addr())
            .to_ne_bytes(),
    ) > 0
    {
        let counter = this.byte_add(I_NUM_CHILDREN_FINISHED);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_19a0,
            crate::dispatch::refs::decrement(e, crate::word_as(counter))
        );
    }
}

// Typed from 0043be10
pub fn modelloader_call_member_interlocked_increment(e: &mut Engine, this: Ptr) {
    const I_NUM_CHILDREN_FINISHED: u32 = 0x10;
    let counter = this.byte_add(I_NUM_CHILDREN_FINISHED);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_b460,
        crate::dispatch::refs::increment(e, crate::word_as(counter))
    );
}

// Typed from 0043c430
pub fn modelloader_query_texture_get_surface(e: &mut Engine, this: Ptr) -> u32 {
    if crate::forms::unplaced_a_005::read_word_24(e, this) != 0 {
        let surface =
            engine_core::Ptr::<()>::new(crate::forms::unplaced_a_005::read_word_24(e, this));
        let descriptor = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(surface))
        ))
        .ptr::<()>();
        u32::from(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c470,
            crate::cell_refs::fields::modelloader_read_u8_at_3(e, crate::word_as(descriptor))
        ))
    } else {
        0
    }
}

// Typed from 0043c7a0
pub fn modelloader_call_member_set_flag_bit_1(e: &mut Engine, this: Ptr, flag: u8) {
    const C_FLAGS: u32 = 0x3c;
    let flags = this.byte_add(C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_ae20, crate::cell_refs::components::modelloader_clear(e, crate::word_as(u32::from(flag)), crate::word_as(flags)); words u32::from(flag), flags);
}

// Typed from 0043c7d0
pub fn modelloader_call_member_set_flag_bit_2(e: &mut Engine, this: Ptr, flag: u8) {
    const C_FLAGS: u32 = 0x3c;
    let flags = this.byte_add(C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_ae60, crate::cell_refs::components::modelloader_clear_2(e, crate::word_as(u32::from(flag)), crate::word_as(flags)); words u32::from(flag), flags);
}

// Typed from 0043caa0
pub fn modelloader_test_finished_count_getter(e: &mut Engine, this: Ptr) -> bool {
    const P_CHILDREN: u32 = 0x20;
    let children = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CHILDREN).addr()));
    if children.is_null() {
        return true;
    }
    let total = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, children)
    );
    let finished = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(children))
    );
    total == finished
}

// Typed from 0043cfd0
pub fn ni_stream_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const BS_STREAM_VTABLE: u32 = 0x0101_6904;
    const SP_NODE_REFERENCES: u32 = 0x5c8;
    const P_OBJECT_REF_MAP: u32 = 0x5c4;
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_6150,
        crate::nimain::stream::construct(e, this.cast())
    );
    e.mem.set_u32(this.addr(), BS_STREAM_VTABLE);
    let references = this.byte_add(SP_NODE_REFERENCES);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(references),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(
        this.byte_add(P_OBJECT_REF_MAP).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    this
}

// Typed from 0043d100
pub fn modelloader_destruct(e: &mut Engine, this: Ptr) {
    const P_OBJECT_REF_MAP: u32 = 0x5c4;
    const SLOT: u32 = 0;
    let map = Ptr::<()>::new(e.mem.u32(this.byte_add(P_OBJECT_REF_MAP).addr()));
    if !map.is_null() {
        e.vcall(map.addr(), SLOT, &args![1u32]);
    }
    e.mem.set_u32(
        this.byte_add(P_OBJECT_REF_MAP).addr(),
        (Ptr::<()>::NULL).addr(),
    );
}

// Typed from 0043dac0
pub fn queued_tree_model_cancel(e: &mut Engine, this: Ptr, first: i32, second: u32) {
    const LIMIT: i32 = 4;
    const TREE_MANAGER: u32 = 0x011d_5c48;
    const P_REF: u32 = 0x48;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cb70,
        crate::lockfree::queued_files::cancel(
            e,
            crate::word_as(this),
            u32::from_ne_bytes(first.to_ne_bytes()),
            crate::word_as(second)
        )
    );
    if first >= LIMIT {
        let manager = e.mem.u32(TREE_MANAGER);
        let reference = Ptr::<()>::new(e.mem.u32(this.byte_add(P_REF).addr()));
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_5be0,
            crate::scene::tree_manager::remove_background_loaded_tree(
                e,
                crate::word_as(manager),
                crate::word_as(reference)
            )
        );
    }
}

// Typed from 0043e480
pub fn modelloader_call_member_set_flag_bit_1_2(e: &mut Engine, this: Ptr, flag: u8) {
    const C_FLAGS: u32 = 0x34;
    let flags = this.byte_add(C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_ae20, crate::cell_refs::components::modelloader_clear(e, crate::word_as(u32::from(flag)), crate::word_as(flags)); words u32::from(flag), flags);
}

// Typed from 0043e810
pub fn modelloader_set_offset(e: &mut Engine, this: Ptr, idle: Ptr) {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0x14;
    let map = e.mem.u32(this.addr() + FIELD_10);
    e.vcall(map, SLOT, &args![idle]);
}

// Typed from 0043ea90
pub fn modelloader_set_offset_2(e: &mut Engine, this: Ptr, animation: Ptr) {
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0x14;
    let map = e.mem.u32(this.addr() + FIELD_14);
    e.vcall(map, SLOT, &args![animation]);
}

// Typed from 0043eaf0
pub fn queued_file_construct(e: &mut Engine, this: Ptr, npc: Ptr, context: u32) -> Ptr {
    const QUEUED_HEAD_VTABLE: u32 = 0x0101_6b04;
    const P_NPC: u32 = 0x28;
    const SP_BIPED_NODE: u32 = 0x2c;
    const SP_SKINNED_NODE: u32 = 0x30;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_c590,
        crate::lockfree::queued_files::construct(e, crate::word_as(this), crate::word_as(context))
    );
    e.mem.set_u32(this.addr(), QUEUED_HEAD_VTABLE);
    e.mem.set_u32(this.byte_add(P_NPC).addr(), npc.addr());
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(SP_BIPED_NODE)),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(SP_SKINNED_NODE)),
            engine_core::Ptr::new(0)
        )
    );
    this
}

// Typed from 0043ebb0
pub fn queued_file_destruct(e: &mut Engine, this: Ptr) {
    const SP_SKINNED_NODE: u32 = 0x30;
    const SP_BIPED_NODE: u32 = 0x2c;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.byte_add(SP_SKINNED_NODE)))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.byte_add(SP_BIPED_NODE)))
    );
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_c620,
        crate::lockfree::queued_files::destroy(e, crate::word_as(this))
    );
}

// Typed from 0043faf0
pub fn modelloader_query_setting_byte_pointer(e: &mut Engine) -> u8 {
    const HELMET_ROTATION_SETTING: u32 = 0x011d_5a44;
    let address = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(HELMET_ROTATION_SETTING))
    );
    e.mem.u8(address)
}

// Typed from 0043fb50
pub fn modelloader_set_offset_3(e: &mut Engine, this: Ptr, reference: Ptr) {
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0x14;
    let map = e.mem.u32(this.addr() + FIELD_18);
    e.vcall(map, SLOT, &args![reference]);
}

// Typed from 0043fd40
pub fn modelloader_construct(e: &mut Engine, this: Ptr, reference: Ptr, context: u32) -> Ptr {
    const QUEUED_REFERENCE_VTABLE: u32 = 0x0101_6ba4;
    const P_REF: u32 = 0x28;
    const SP_QUEUED_MODEL: u32 = 0x2c;
    const SP_MODEL: u32 = 0x30;
    const SP_CLONED3_D: u32 = 0x34;
    const SP_ATTACH_DISTANT3_D_TASK: u32 = 0x38;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_c590,
        crate::lockfree::queued_files::construct(e, crate::word_as(this), crate::word_as(context))
    );
    e.mem.set_u32(this.addr(), QUEUED_REFERENCE_VTABLE);
    e.mem.set_u32(this.byte_add(P_REF).addr(), reference.addr());
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_8cb0,
        crate::forms::fallout_shared::store_counted(
            e,
            crate::word_as(this.byte_add(SP_QUEUED_MODEL)),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(SP_MODEL)),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(SP_CLONED3_D)),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_8cb0,
        crate::forms::fallout_shared::store_counted(
            e,
            crate::word_as(this.byte_add(SP_ATTACH_DISTANT3_D_TASK)),
            0u32
        )
    );
    this
}

// Typed from 0043fe40
pub fn queued_file_destruct_2(e: &mut Engine, this: Ptr) {
    const SP_ATTACH_DISTANT3_D_TASK: u32 = 0x38;
    const SP_CLONED3_D: u32 = 0x34;
    const SP_MODEL: u32 = 0x30;
    const SP_QUEUED_MODEL: u32 = 0x2c;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_cbf0,
        crate::cell_refs::queue::task_pointer_release(
            e,
            crate::word_as(this.byte_add(SP_ATTACH_DISTANT3_D_TASK))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.byte_add(SP_CLONED3_D)))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_c110,
        crate::magic::operations::invoke_2(e, crate::word_as(this.byte_add(SP_MODEL)))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_cbf0,
        crate::cell_refs::queue::task_pointer_release(
            e,
            crate::word_as(this.byte_add(SP_QUEUED_MODEL))
        )
    );
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_c620,
        crate::lockfree::queued_files::destroy(e, crate::word_as(this))
    );
}

// Typed from 00441420
pub fn modelloader_query_array_element_address(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const FIELD_20: u32 = 0x20;
    let slot = e
        .call(0x006a_7ad0, &args![this.addr() + FIELD_20, index])
        .u32();
    e.mem.u32(slot)
}

// Typed from 00441c50
pub fn modelloader_construct_2(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    context: u32,
    file_kind: u32,
) -> Ptr {
    const QUEUED_FILE_LOAD_VTABLE: u32 = 0x0101_6dc4;
    const SP_LOADED_FILE: u32 = 0x30;
    const E_FILE_INDEX: u32 = 0x34;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_ce60,
        crate::lockfree::queued_files::construct_entry(
            e,
            crate::word_as(this),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_FILE_LOAD_VTABLE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b0c0,
        crate::cell_refs::operations::modelloader_construct_15(
            e,
            crate::word_as(this.byte_add(SP_LOADED_FILE)),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(this.byte_add(E_FILE_INDEX).addr(), file_kind);
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cee0,
        crate::lockfree::queued_files::set_name(e, crate::word_as(this), crate::word_as(name))
    );
    let kind = e.mem.u32(this.byte_add(E_FILE_INDEX).addr());
    let index = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_9050,
        crate::cell_refs::loader_members::kind_index(e, crate::word_as(kind))
    );
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cf60,
        crate::lockfree::queued_files::find_entry(e, crate::word_as(this), crate::word_as(index))
    );
    this
}

// Typed from 00441d20
pub fn modelloader_destruct_2(e: &mut Engine, this: Ptr) {
    const SP_LOADED_FILE: u32 = 0x30;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b160,
        crate::cell_refs::operations::modelloader_destruct_9(
            e,
            crate::word_as(this.byte_add(SP_LOADED_FILE))
        )
    );
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cea0,
        crate::lockfree::queued_files::destroy_entry(e, crate::word_as(this))
    );
}

// Typed from 00441d80
pub fn queued_file_entry_construct(e: &mut Engine, this: Ptr, file: Ptr, context: u32) -> Ptr {
    const QUEUED_FILE_LOAD_VTABLE: u32 = 0x0101_6dc4;
    const SP_LOADED_FILE: u32 = 0x30;
    const E_FILE_INDEX: u32 = 0x34;
    const VALUE: u32 = 3;
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_ce60,
        crate::lockfree::queued_files::construct_entry(
            e,
            crate::word_as(this),
            crate::word_as(context)
        )
    );
    e.mem.set_u32(this.addr(), QUEUED_FILE_LOAD_VTABLE);
    let file_slot = this.byte_add(SP_LOADED_FILE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b0c0,
        crate::cell_refs::operations::modelloader_construct_15(
            e,
            crate::word_as(file_slot),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(this.byte_add(E_FILE_INDEX).addr(), VALUE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b220,
        crate::cell_refs::operations::modelloader_initialize_2(
            e,
            crate::word_as(file_slot),
            crate::word_as(file)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_9150,
        crate::cell_refs::loader_members::task_set_state_5(e, crate::word_as(this))
    );
    this
}

// Typed from 00441e10
pub fn queued_kf_queue_me(e: &mut Engine, this: Ptr) {
    const TASK_QUEUE: u32 = 0x0120_2d98;
    const SLOT: u32 = 0x48;
    let manager = e.mem.u32(TASK_QUEUE);
    e.vcall(manager, SLOT, &args![this]);
}

// Typed from 004421d0
pub fn background_clone_thread_background_clone_thread(
    e: &mut Engine,
    this: Ptr,
    queue_size: u32,
) -> Ptr {
    const ARGUMENT: u32 = 3;
    const BACKGROUND_CLONE_THREAD_NAME: u32 = 0x0101_6e58;
    const BACKGROUND_CLONE_THREAD_VTABLE: u32 = 0x0101_6e50;
    const I_RUNNING_COUNT: u32 = 0x34;
    const B_EXIT: u32 = 0x30;
    const ARGUMENT_2: u32 = 0x40;
    const ARGUMENT_3: u32 = 8;
    const P_CLONE_REFERENCES_QUEUE: u32 = 0x38;
    let _: u32 = typed_call!(
        crate::lockfree::FAMILY,
        0x00c4_2dd0,
        crate::lockfree::retirement::new_thread(
            e,
            this.addr(),
            ARGUMENT,
            BACKGROUND_CLONE_THREAD_NAME
        )
    );
    e.mem.set_u32(this.addr(), BACKGROUND_CLONE_THREAD_VTABLE);
    e.mem.set_i32(this.byte_add(I_RUNNING_COUNT).addr(), 0);
    e.mem.set_u8(this.byte_add(B_EXIT).addr(), 0);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_2))
    )
    .addr();
    let queue = if block != 0 {
        engine_core::typed_call!(
            crate::lockfree::FAMILY,
            0x0044_b350,
            crate::lockfree::queue::clone_queue(
                e,
                Ptr::new(block),
                crate::word_as(queue_size),
                crate::word_as(ARGUMENT_3)
            )
        )
    } else {
        Ptr::<()>::NULL
    };
    e.mem
        .set_u32(this.byte_add(P_CLONE_REFERENCES_QUEUE).addr(), queue.addr());
    this
}

// Typed from 004422c0
pub fn bs_task_thread_destruct(e: &mut Engine, this: Ptr) {
    const BACKGROUND_CLONE_THREAD_VTABLE: u32 = 0x0101_6e50;
    const P_CLONE_REFERENCES_QUEUE: u32 = 0x38;
    const SLOT: u32 = 0;
    e.mem.set_u32(this.addr(), BACKGROUND_CLONE_THREAD_VTABLE);
    let queue = Ptr::<()>::new(e.mem.u32(this.byte_add(P_CLONE_REFERENCES_QUEUE).addr()));
    if !queue.is_null() {
        e.vcall(queue.addr(), SLOT, &args![1u32]);
    }
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c4_2f00,
        crate::lockfree::retirement::drop_thread(e, this.addr())
    );
}

// Typed from 00443190
pub fn modelloader_address_of_i_ref_count(e: &mut Engine, this: Ptr) -> i32 {
    const I_REF_COUNT: u32 = 4;
    const I_MANUAL_REF_COUNT: u32 = 8;
    let count = e.mem.i32(this.byte_add(I_REF_COUNT).addr());
    count.wrapping_add(e.mem.i32(this.byte_add(I_MANUAL_REF_COUNT).addr()))
}

// Typed from 004431b0
pub fn modelloader_address_of_i_ref_count_2(e: &mut Engine, this: Ptr) -> i32 {
    const I_REF_COUNT: u32 = 0xc;
    const I_MANUAL_REF_COUNT: u32 = 0x10;
    let count = e.mem.i32(this.byte_add(I_REF_COUNT).addr());
    count.wrapping_add(e.mem.i32(this.byte_add(I_MANUAL_REF_COUNT).addr()))
}

// Typed from 00443ff0
pub fn modelloader_call_member_queued_model_set_flag_bit_20(e: &mut Engine, this: Ptr, value: u8) {
    const C_FLAGS: u32 = 0x3c;
    let flags = this.byte_add(C_FLAGS);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_afb0, crate::cell_refs::components::modelloader_clear_6(e, crate::word_as(value), crate::word_as(flags)); words value, flags);
}

// Typed from 00444020
pub fn modelloader_set_mf_overridden_visual_distance(e: &mut Engine, this: Ptr, distance: f32) {
    const MF_OVERRIDDEN_VISUAL_DISTANCE: u32 = 0x40;
    e.mem.set_f32(
        this.byte_add(MF_OVERRIDDEN_VISUAL_DISTANCE).addr(),
        engine_core::x87::x87_quiet(distance),
    );
}

// Typed from 00444d00
pub fn modelloader_get_offset_2(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    const FIELD_C8: u32 = 0xc8;
    ((e.mem.u32(this.addr() + FIELD_C8)) & mask) != 0
}

// Typed from 00444ed0
pub fn modelloader_query_reference_process_slot(e: &mut Engine, this: Ptr) -> u8 {
    const SLOT: u32 = 0x154;
    let slot = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(this))
    );
    let object = e.mem.u32(slot);
    if object == 0 {
        0
    } else {
        e.vcall(object, SLOT, &args![]).u8()
    }
}

// Typed from 00446390
pub fn modelloader_get_current_weapon(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD_F4: u32 = 0xf4;
    i32::from(e.mem.i8(this.addr() + FIELD_F4))
}

// Typed from 00446990
pub fn modelloader_get_p_children(e: &mut Engine, this: Ptr) -> u32 {
    const P_CHILDREN: u32 = 0x20;
    let children = e.mem.u32(this.addr() + P_CHILDREN);
    if children == 0 {
        0
    } else {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, children)
        )
    }
}

// Typed from 00446c90
pub fn modelloader_get_offset_3(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x44;
    let map = e.mem.u32(this.addr() + FIELD_8);
    e.vcall(map, SLOT, &args![]).u32()
}

// Typed from 00446da0
pub fn modelloader_get_offset_4(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_64: u32 = 0x64;
    const SLOT: u32 = 0xc;
    let queues = e.mem.u32(this.addr() + FIELD_64);
    e.vcall(queues, SLOT, &args![]).u32()
}

// Typed from 00446de0
pub fn modelloader_get_offset_5(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_38: u32 = 0x38;
    const SLOT: u32 = 0x10;
    const FIELD_34: u32 = 0x34;
    let queue = e.mem.u32(this.addr() + FIELD_38);
    let queued = e.vcall(queue, SLOT, &args![]).u32();
    queued.wrapping_add(e.mem.u32(this.addr() + FIELD_34))
}

// Typed from 00446e10
pub fn modelloader_query_setting_value_pointer(e: &mut Engine) -> u8 {
    const LOADING_SETTING: u32 = 0x011c_77b4;
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(LOADING_SETTING))
    );
    e.mem.u8(value)
}

// Typed from 00446e40
pub fn modelloader_read_global(e: &mut Engine) -> bool {
    const LOADER: u32 = 0x011c_3b3c;
    let loader = e.mem.u32(LOADER);
    let first = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_8c10,
        crate::cell_refs::loader_members::drain_finished(e, crate::word_as(loader))
    );
    let second = e.call(0x0044_8cc0, &args![loader]).bool();
    first && second
}

// Typed from 00446ea0
pub fn modelloader_read_global_2(e: &mut Engine) {
    const MAIN_LOOP_OBJECT: u32 = 0x011d_e45c;
    let object = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6ef0,
        crate::cell_refs::fields::modelloader_return_constant_2(e)
    );
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0087_8080,
        crate::main_unit::misc_018::fn_00878080(e, crate::word_as(object), 0u32)
    );
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x0082_fb70,
        crate::audio::media::fn_0082fb70(e)
    );
    let main_loop = e.mem.u32(MAIN_LOOP_OBJECT);
    if engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(main_loop))
    ) {
        let main_loop = e.mem.u32(MAIN_LOOP_OBJECT);
        if engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0047_c850,
            crate::draw::shapes::answers_false(e, crate::word_as(main_loop))
        ) {
            let main_loop = e.mem.u32(MAIN_LOOP_OBJECT);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0086_1ea0,
                crate::forms::record_streams::tes_invoke_get_tick_count_import(
                    e,
                    crate::word_as(main_loop)
                )
            );
        }
    }
}

// Typed from 00447190
pub fn modelloader_call_member_set_flag_bit_10(e: &mut Engine, this: Ptr, flag: u8) {
    const C_FLAGS: u32 = 0x3c;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_af70, crate::cell_refs::components::modelloader_clear_5(e, crate::word_as(flag), crate::word_as(this.byte_add(C_FLAGS))); words flag, this.byte_add(C_FLAGS));
}

// Typed from 00447950
pub fn modelloader_test_object_positive_count(e: &mut Engine, _this: Ptr, object: u32) -> bool {
    (object != 0)
        && (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_d400,
            crate::forms::fields::read_u32_at_a0(e, crate::word_as(object))
        ))
        .i32()
            > 0)
}

// Typed from 00448370
pub fn modelloader_set_offset_4(e: &mut Engine, this: Ptr, name: u32) {
    const FIELD_24: u32 = 0x24;
    const SLOT: u32 = 0x14;
    let map = e.mem.u32(this.addr() + FIELD_24);
    e.vcall(map, SLOT, &args![name]);
}

// Typed from 00448a60
pub fn modelloader_get_offset_6(e: &mut Engine, this: Ptr, mask: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    (e.mem.u32(this.addr() + FIELD_C)) & mask
}

// Typed from 00449c00
pub fn lock_free_map_iterator_queued_helmet_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x0044_9a00,
        crate::lockfree::instances::map_18_iterator_drop(e, crate::word_as(this))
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

// Typed from 0044ae10
pub fn modelloader_get(_e: &mut Engine, flags: u8) -> bool {
    (flags & 1) != 0
}

// Typed from 0044ae50
pub fn modelloader_get_mask(_e: &mut Engine, flags: u8) -> bool {
    const MASK: u8 = 2;
    (flags & MASK) != 0
}

// Typed from 0044ae90
pub fn modelloader_get_mask_2(_e: &mut Engine, flags: u8) -> bool {
    const MASK: u8 = 4;
    (flags & MASK) != 0
}

// Typed from 0044aed0
pub fn ni_pointer_model_assign(e: &mut Engine, this: Ptr, model: Ptr) -> Ptr {
    if e.mem.u32(this.addr()) != model.addr() {
        let old = e.mem.u32(this.addr());
        if old != 0 {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_c130,
                crate::magic::lifecycle::wait_for_single_object_ex_invoke_wait(
                    e,
                    crate::word_as(old)
                )
            );
        }
        e.mem.set_u32(this.addr(), model.addr());
        let new = e.mem.u32(this.addr());
        if new != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_f6e0,
                crate::dispatch::refs::add_reference(e, crate::word_as(new))
            );
        }
    }
    this
}

// Typed from 0044af20
pub fn modelloader_get_mask_3(_e: &mut Engine, flags: u8) -> bool {
    const MASK: u8 = 8;
    (flags & MASK) != 0
}

// Typed from 0044af60
pub fn modelloader_get_mask_4(_e: &mut Engine, flags: u8) -> bool {
    const MASK: u8 = 0x10;
    (flags & MASK) != 0
}

// Typed from 0044afa0
pub fn modelloader_get_mask_5(_e: &mut Engine, flags: u8) -> bool {
    const MASK: u8 = 0x20;
    (flags & MASK) != 0
}

// Typed from 0044b130
pub fn modelloader_test_try_enter_critical_section(e: &mut Engine, section: Ptr) -> bool {
    e.call(0x00fd_f1b0, &args![section]).i32() != 0
}

// Typed from 0044b4d0
pub fn interfaced_class_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b4b0,
        crate::cell_refs::fields::modelloader_write_interfaced_class_vtable_1(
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

// Typed from 0044f620
pub fn modelloader_destruct_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0087_7a10,
        crate::main_unit::main_p2::fn_00877a10(e, crate::word_as(this))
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

// Typed from 004503f0
pub fn tes_query_setting_value_address_int(e: &mut Engine, this: Ptr) -> u32 {
    let value = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(this))
    );
    e.mem.u32(value)
}

// Typed from 00450410
pub fn tes_query_setting_value_address_float(e: &mut Engine, this: Ptr) -> f32 {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(this))
    );
    e.mem.f32(value)
}

// Typed from 00450570
pub fn tes_query_offset(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_20: u32 = 0x20;
    let atmosphere = e.mem.u32(this.addr() + FIELD_20);
    if atmosphere == 0 {
        Ptr::<()>::NULL
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(atmosphere))
        ))
        .ptr::<()>()
    }
}

// Typed from 004505a0
pub fn tes_query_offset_2(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_28: u32 = 0x28;
    let sun = e.mem.u32(this.addr() + FIELD_28);
    if sun == 0 {
        Ptr::<()>::NULL
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0068_38b0,
            crate::dispatch::scene::collision_word(e, crate::word_as(sun))
        ))
        .ptr::<()>()
    }
}

// Typed from 00450d80
pub fn tes_initialize_i_current_grid_x(e: &mut Engine, this: Ptr) {
    const I_CURRENT_GRID_X: u32 = 0x24;
    const I_CURRENT_GRID_Y: u32 = 0x28;
    const I_CURRENT_QUEUED_X: u32 = 0x2c;
    const I_CURRENT_QUEUED_Y: u32 = 0x30;
    const I_SAVE_GRID_X: u32 = 0x48;
    const I_SAVE_GRID_Y: u32 = 0x4c;
    e.mem
        .set_i32(this.byte_add(I_CURRENT_GRID_X).addr(), i32::MAX);
    e.mem
        .set_i32(this.byte_add(I_CURRENT_GRID_Y).addr(), i32::MAX);
    e.mem
        .set_i32(this.byte_add(I_CURRENT_QUEUED_X).addr(), i32::MAX);
    e.mem
        .set_i32(this.byte_add(I_CURRENT_QUEUED_Y).addr(), i32::MAX);
    e.mem.set_i32(this.byte_add(I_SAVE_GRID_X).addr(), i32::MAX);
    e.mem.set_i32(this.byte_add(I_SAVE_GRID_Y).addr(), i32::MAX);
}

// Typed from 00450fb0
pub fn tes_test_limit(e: &mut Engine, this: Ptr) -> bool {
    const LIMIT: u8 = 3;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0fd0,
        crate::cell_refs::fields::tes_read_u8_at_26(e, crate::word_as(this))
    ) == LIMIT
}

// Typed from 00451010
pub fn tes_read_global_exterior_world(e: &mut Engine) -> u32 {
    const EXTERIOR_WORLD: u32 = 0x011c_a0d8;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, EXTERIOR_WORLD)
    )
}

// Typed from 00451250
pub fn tes_clear_offset(e: &mut Engine, cell: Ptr, flag: u8) {
    const FIELD_24: u32 = 0x24;
    const MASK: u8 = 2;
    const VALUE: u8 = 2;
    let flags = e.mem.u8(cell.addr() + FIELD_24);
    let flags = if flag != 0 {
        flags | MASK
    } else {
        flags & (!VALUE)
    };
    e.mem.set_u8(cell.addr() + FIELD_24, flags);
}

// Typed from 00451da0
pub fn tes_invoke_slot(e: &mut Engine, _this: Ptr, refr: Ptr) {
    const SLOT: u32 = 0x1d0;
    const SLOT_2: u32 = 0xe8;
    let r = refr.addr();
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0056_4e60,
        crate::forms::fallout_shared::flag_8000_or_related(e, crate::word_as(r))
    ) {
        return;
    }
    if e.vcall(r, SLOT, &args![]).u32() == 0 {
        return;
    }
    if !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0056_51e0,
        crate::forms::fallout_shared::form_flag_80000(e, crate::word_as(r))
    ) {
        return;
    }
    let parent = e.vcall(r, SLOT, &args![]).u32();
    let handler = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(parent))
    );
    if handler != 0 {
        let parent = e.vcall(r, SLOT, &args![]).u32();
        e.vcall(handler, SLOT_2, &args![parent]);
    }
    engine_core::typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_0f70,
        crate::refr_3d::set_3d::fn_00570f70(e, crate::word_as(r), 0u32)
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0056_5210, crate::forms::actor_base::set_starts_dead(e, crate::word_as(r), 0u8); words r, 0u32);
}

// Typed from 00451e40
pub fn tes_test_form_get_type(e: &mut Engine, _this: Ptr, refr: Ptr) -> bool {
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, refr)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    );
    if engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_0d80,
        engine_core::typed::leaf::form_flag_20(e, refr)
    ) {
        return false;
    }
    !(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_0da0,
        engine_core::typed::leaf::form_flag_800(e, refr)
    ))
}

// Typed from 00451ea0
pub fn tes_invoke_slot_2(e: &mut Engine, _this: Ptr, refr: Ptr) {
    const SLOT: u32 = 0x100;
    const SLOT_2: u32 = 0x260;
    const OBJECT: u32 = 0x011e_0e80;
    let r = refr.addr();
    if e.vcall(r, SLOT, &args![]).bool() {
        e.vcall(r, SLOT_2, &args![]);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_f400,
            crate::ai::process_lists::remove_actor_from_temp_change_list(
                e,
                crate::word_as(OBJECT),
                crate::word_as(r)
            )
        );
    }
}

// Typed from 00452390
pub fn tes_set_offset(e: &mut Engine, cell: Ptr) {
    const FIELD_AA: u32 = 0xaa;
    let count = e.mem.u16(cell.addr() + FIELD_AA);
    e.mem.set_u16(cell.addr() + FIELD_AA, count.wrapping_add(1));
}

// Typed from 004523c0
pub fn tes_test_limit_2(e: &mut Engine, cell: Ptr) -> bool {
    const LIMIT: u8 = 5;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_0fd0,
        crate::cell_refs::fields::tes_read_u8_at_26(e, crate::word_as(cell))
    ) == LIMIT
}

// Typed from 0049db00
pub fn bgsautowater_get_step(e: &mut Engine, this: Ptr) -> f32 {
    const STEP: u32 = 0x28;
    const STEP_2: u32 = 0xa0;
    let land = e.mem.u32(this.addr().wrapping_add(STEP));
    if land == 0 {
        0.0
    } else {
        engine_core::x87::x87_quiet(e.mem.f32(land.wrapping_add(STEP_2)))
    }
}

// Typed from 0049db30
pub fn bgsautowater_get_step_2(e: &mut Engine, this: Ptr) -> Ptr {
    const STEP: u32 = 0x28;
    const FIELD_4: u32 = 4;
    let node = e.mem.u32(this.addr().wrapping_add(STEP));
    Ptr::<()>::new(if node == 0 {
        0
    } else {
        e.mem.u32(node + FIELD_4)
    })
}

// Typed from 0049ec60
pub fn bgsautowater_get_step_3(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0xb8;
    let buffer = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr().wrapping_add(STEP))
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, buffer)
    )
}

// Typed from 0049f510
pub fn bgsautowater_update_step(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 8;
    const STEP_2: u32 = 4;
    const STRIDE: u32 = 0xc;
    const STEP_3: u32 = 0xc;
    let size = e.mem.u32(this.addr().wrapping_add(STEP));
    if size != 0 {
        let item = e
            .mem
            .u32(this.addr().wrapping_add(STEP_2))
            .wrapping_add(size.wrapping_mul(STRIDE).wrapping_sub(STEP_3));
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0072_ba80,
            crate::interface::fields::recipemenu_empty_callback(
                e,
                crate::word_as(this),
                crate::word_as(item),
                1u32
            )
        );
        let current_size = e.mem.u32(this.addr().wrapping_add(STEP));
        e.mem
            .set_u32(this.addr().wrapping_add(STEP), current_size.wrapping_sub(1));
    }
}

// Typed from 0049f590
pub fn bgsautowater_update_step_2(e: &mut Engine, this: Ptr, cursor: Ptr) -> u32 {
    const STEP: u32 = 4;
    const STEP_2: u32 = 8;
    let node = e.mem.u32(cursor.addr());
    if node == e.mem.u32(this.addr()) {
        let next = e.mem.u32(node);
        e.mem.set_u32(cursor.addr(), next);
        return engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007b_5390,
            crate::dispatch::unplaced_a_011::list_pop_head(e, crate::word_as(this))
        );
    }
    if node == e.mem.u32(this.addr().wrapping_add(STEP)) {
        e.mem.set_u32(cursor.addr(), 0);
        return engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004e_df00,
            crate::forms::methods::update_m_pk_tail(e, crate::word_as(this))
        );
    }
    let previous = e.mem.u32(node.wrapping_add(STEP));
    let next = e.mem.u32(node);
    e.mem.set_u32(cursor.addr(), next);
    if previous != 0 {
        e.mem.set_u32(previous, next);
    }
    if next != 0 {
        e.mem.set_u32(next.wrapping_add(STEP), previous);
    }
    let payload = e.mem.u32(node.wrapping_add(STEP_2));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_49e0,
        crate::forms::methods::update_list_free_node(e, crate::word_as(this), crate::word_as(node))
    );
    let size = e.mem.u32(this.addr().wrapping_add(STEP_2));
    e.mem
        .set_u32(this.addr().wrapping_add(STEP_2), size.wrapping_sub(1));
    payload
}

// Typed from 0049f850
pub fn ni_point3_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0049_f1f0,
        crate::scene::containers::point_array_destruct(e, crate::word_as(this))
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

// Typed from 0049faa0
pub fn bgsautowater_query_array_set_size(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    const STEP: u32 = 4;
    const STRIDE: u32 = 0x10;
    let index = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006f_31f0,
        crate::pathing::search::array_push(e, crate::word_as(this))
    );
    let storage = e
        .mem
        .u32(this.addr().wrapping_add(STEP))
        .wrapping_add(index.wrapping_mul(STRIDE));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0049_fb50,
        crate::forms::file_records::invoke_placement_new_2(
            e,
            crate::word_as(this),
            crate::word_as(storage),
            crate::word_as(1u32)
        )
    );
    let element = e
        .mem
        .u32(this.addr().wrapping_add(STEP))
        .wrapping_add(index.wrapping_mul(STRIDE));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0049_f8b0,
        crate::forms::file_records::initialize_offset(
            e,
            crate::word_as(element),
            crate::word_as(value)
        )
    );
    index
}

// Typed from 0049fcd0
pub fn bgs_decal_manager_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_8: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const ARGUMENT: u32 = 0x280;
    const ARGUMENT_2: u32 = 0x63;
    const ARGUMENT_3: u32 = 0x2f7;
    const ARGUMENT_4: u32 = 0x114;
    let base = this.addr();
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(base), engine_core::Ptr::new(0))
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_f200,
        crate::animation::anim_object::list_construct(e, crate::word_as(base + FIELD_8))
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_f200,
        crate::animation::anim_object::list_construct(e, crate::word_as(base + FIELD_14))
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_20),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_24),
            engine_core::Ptr::new(0)
        )
    );
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let accumulator = if block == 0 {
        0u32
    } else {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_60d0,
            crate::shader::accumulator_passes::construct(
                e,
                crate::word_as(block),
                crate::word_as(ARGUMENT_2),
                1,
                crate::word_as(ARGUMENT_3)
            )
        )
        .addr()
    };
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + FIELD_20),
            crate::word_as(accumulator)
        )
    );
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT_4))
    );
    let camera = if block == 0 {
        0u32
    } else {
        engine_core::typed_call!(
            crate::culling::FAMILY,
            0x00a7_12f0,
            crate::culling::camera::camera_new(e, crate::word_as(block))
        )
        .addr()
    };
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + FIELD_24),
            crate::word_as(camera)
        )
    );
    this
}

// Typed from 004a0010
pub fn initialize_globals_counter(e: &mut Engine) {
    const COUNTER: u32 = 0x011c_57e4;
    const COUNTER_2: u32 = 0x011c_57e8;
    e.mem.set_u32(COUNTER, 0u32);
    e.mem.set_u32(COUNTER_2, 0u32);
}

// Typed from 004a0330
pub fn ni_pointer_address_of_decal_target_node(e: &mut Engine, this: Ptr) -> u32 {
    const DECAL_TARGET_NODE: u32 = 0x10c;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(DECAL_TARGET_NODE))
    )
}

// Typed from 004a03a0
pub fn bgsdecalmanager_address_of_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_80: u32 = 0x80;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x00ac_bb70,
        engine_core::typed::leaf::zero_of_this(e, this.byte_add(FIELD_80))
    )
}

// Typed from 004a0e50
pub fn bgsdecalmanager_get_offset(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_200: u32 = 0x200;
    const LIMIT: u32 = 2;
    let mode = e.mem.u32(this.addr() + FIELD_200);
    (mode == 1) || (mode == LIMIT)
}

// Typed from 004a0e90
pub fn bgsdecalmanager_read_global_query_texture_format(e: &mut Engine) -> u32 {
    const QUERY_TEXTURE_FORMAT: u32 = 0x011f_9508;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, QUERY_TEXTURE_FORMAT)
    )
}

// Typed from 004a0ff0
pub fn bs_culling_process_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004a_0f60,
        crate::scene::frame::culling_process_destruct(e, crate::word_as(this))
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

// Typed from 004a1ff0
pub fn bgsdecalmanager_query_object_of_node(e: &mut Engine, this: Ptr) -> u16 {
    const SLOT: u32 = 0xa8;
    let object = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(this))
    )
    .addr();
    e.vcall(object, SLOT, &args![]).u16()
}

// Typed from 004a39f0
pub fn bgsdecalmanager_set_mask(e: &mut Engine, this: Ptr, value: u32) {
    const MASK: u32 = 0xffff_ff80;
    const MASK_2: u32 = 0x7f;
    let word = e.mem.u32(this.addr());
    e.mem.set_u32(this.addr(), (word & MASK) | (value & MASK_2));
}

// Typed from 004a3a20
pub fn bgsdecalmanager_get_shift(e: &mut Engine, this: Ptr) -> u32 {
    const SHIFT: u32 = 0x10;
    e.mem.u32(this.addr()) >> SHIFT
}

// Typed from 004a3a40
pub fn bgsdecalmanager_get(e: &mut Engine, list: u32) -> u32 {
    if list == 0 {
        0
    } else {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, list)
        )
    }
}

// Typed from 004a3b00
pub fn bgsdecalmanager_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3ae0,
        crate::cell_refs::fields::bgsdecalmanager_write_collector_base_vtable(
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

// Typed from 004a3cc0
pub fn hk_bool_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const M_TO: u32 = 0x10;
    const M_ENABLE_SHAPE_COLLECTION_FILTER: u32 = 0x20;
    const M_FILTER_INFO: u32 = 0x24;
    let from = this;
    let to = this.byte_add(M_TO);
    let filter = this.byte_add(M_ENABLE_SHAPE_COLLECTION_FILTER);
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, from)
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, to)
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_2570,
        crate::havok::cell_mopp::construct_bool(e, crate::word_as(filter), crate::word_as(0u32))
    );
    e.mem.set_u32(this.byte_add(M_FILTER_INFO).addr(), 0);
    this
}

// Typed from 004a3d60
pub fn initialize_m_hit_fraction(e: &mut Engine, this: Ptr) {
    const M_HIT_FRACTION: u32 = 0x10;
    const M_EXTRA_INFO: u32 = 0x14;
    e.mem.set_f32(this.byte_add(M_HIT_FRACTION).addr(), 1.0);
    e.mem.set_i32(this.byte_add(M_EXTRA_INFO).addr(), -1);
}

// Typed from 004a3d80
pub fn initialize_m_shape_key_index(e: &mut Engine, this: Ptr) {
    const M_SHAPE_KEY_INDEX: u32 = 0x40;
    const M_SHAPE_KEY_0: u32 = 0x20;
    e.mem.set_i32(this.byte_add(M_SHAPE_KEY_INDEX).addr(), 0);
    e.mem.set_i32(this.byte_add(M_SHAPE_KEY_0).addr(), -1);
}

// Typed from 004a3fe0
pub fn bgs_decal_emitter_update_decal_manager_instance(
    e: &mut Engine,
    this: Ptr,
    placement: Ptr,
    decal_type: u32,
    force: u8,
) {
    const OBJECT_48: u32 = 0x48;
    if (Ptr::<()>::new(e.mem.u32(placement.byte_add(OBJECT_48).addr()))).is_null() {
        e.mem
            .set_u32(placement.byte_add(OBJECT_48).addr(), this.addr());
    }
    let manager = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0049_fef0,
        crate::cell_refs::operations::initialize_globals(e)
    ))
    .ptr::<()>();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_10d0,
        crate::cell_refs::bgsdecalmanager::bgs_decal_manager_add_decal(
            e,
            crate::word_as(manager),
            crate::word_as(placement),
            crate::word_as(decal_type),
            crate::word_as(u32::from(force))
        )
    );
}

// Typed from 004a4020
pub fn get_offset(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_38: u32 = 0x38;
    (e.mem.i8(this.addr() + FIELD_38)) > 0
}

// Typed from 004a4080
pub fn get_offset_2(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    const FIELD_1A8: u32 = 0x1a8;
    ((e.mem.u32(this.addr() + FIELD_1A8)) & mask) != 0
}

// Typed from 004a4200
pub fn get_offset_3(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD_1C: u32 = 0x1c;
    u16::from(e.mem.u8(this.addr() + FIELD_1C))
}

// Typed from 004a51b0
pub fn bgsprimitive_get_stride(_e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STRIDE: u32 = 4;
    this.addr().wrapping_add(index.wrapping_mul(STRIDE))
}

// Typed from 004ab0c0
pub fn biped_anim_run_biped_3d_detach(e: &mut Engine, node: Ptr) {
    const SLOT: u32 = 0xe8;
    if node.is_null() {
        return;
    }
    {
        let arg0 = node;
        engine_core::typed_call!(crate::forms::FAMILY, 0x004b_6ce0, crate::forms::impact_records::notify_first_match(e, crate::word_as(arg0)); registers arg0)
    };
    let shadow = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    engine_core::typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_b1c0,
        crate::scene_node::lists::remove_object(e, crate::word_as(shadow), crate::word_as(node))
    );
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
    ) != 0
    {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_9ee0,
            crate::havok::display_streams::bhk_world_remove_objects(
                e,
                crate::word_as(node),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
        let parent = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
        );
        e.vcall(parent, SLOT, &args![node]);
    }
}

// Typed from 004abf80
pub fn bipedanim_get_offset(e: &mut Engine, item: Ptr) -> u32 {
    const FIELD_14: u32 = 0x14;
    const MASK: u8 = 0xe;
    u32::from((e.mem.u8(item.addr() + FIELD_14)) & MASK)
}

// Typed from 004ac110
pub fn tes_race_address_of_offset(e: &mut Engine, npc: Ptr) -> u32 {
    const FIELD_10C: u32 = 0x10c;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, npc.byte_add(FIELD_10C))
    )
}

// Typed from 004ad0c0
pub fn bipedanim_initialize(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    const M_PK_PROCESS_MAP: u32 = 4;
    const M_E_COPY_TYPE: u32 = 8;
    const M_C_APPEND_CHAR: u32 = 0xc;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let clone_map = if block != 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_fb20,
            crate::cell_refs::lifecycle::bipedanim_destruct(
                e,
                crate::word_as(block),
                crate::word_as(hash_size)
            )
        ))
        .ptr::<()>()
    } else {
        Ptr::<()>::NULL
    };
    e.mem.set_u32(this.addr(), clone_map.addr());
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let process_map = if block != 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_fb50,
            crate::cell_refs::lifecycle::bipedanim_construct(
                e,
                crate::word_as(block),
                crate::word_as(hash_size)
            )
        ))
        .ptr::<()>()
    } else {
        Ptr::<()>::NULL
    };
    e.mem
        .set_u32(this.byte_add(M_PK_PROCESS_MAP).addr(), process_map.addr());
    let copy_type = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_d1b0,
        crate::cell_refs::fields::bipedanim_read_clone_copy_type(e)
    );
    e.mem
        .set_u32(this.byte_add(M_E_COPY_TYPE).addr(), copy_type);
    let append = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_d1c0,
        crate::cell_refs::fields::bipedanim_read_clone_append_char(e)
    );
    e.mem.set_u8(this.byte_add(M_C_APPEND_CHAR).addr(), append);
    this
}

// Typed from 004ad1d0
pub fn bipedanim_set_slot(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0;
    const M_PK_PROCESS_MAP: u32 = 4;
    let clone_map = Ptr::<()>::new(e.mem.u32(this.addr()));
    if !clone_map.is_null() {
        e.vcall(clone_map.addr(), SLOT, &args![1u32]);
    }
    let process_map = Ptr::<()>::new(e.mem.u32(this.byte_add(M_PK_PROCESS_MAP).addr()));
    if !process_map.is_null() {
        e.vcall(process_map.addr(), SLOT, &args![1u32]);
    }
}

// Typed from 004ad240
pub fn bipedanim_initialize_m_f_scale_z(e: &mut Engine, this: Ptr, scale: f32) {
    const M_F_SCALE_Z: u32 = 0x18;
    const M_F_SCALE_Y: u32 = 0x14;
    const M_F_SCALE_X: u32 = 0x10;
    e.mem.set_f32(
        this.byte_add(M_F_SCALE_Z).addr(),
        engine_core::x87::x87_quiet(scale),
    );
    e.mem.set_f32(
        this.byte_add(M_F_SCALE_Y).addr(),
        engine_core::x87::x87_quiet(scale),
    );
    e.mem.set_f32(
        this.byte_add(M_F_SCALE_X).addr(),
        engine_core::x87::x87_quiet(scale),
    );
}

// Typed from 004af240
pub fn bipedanim_add_addon_nodes(
    e: &mut Engine,
    file: Ptr,
    node: Ptr,
    _unused_2: u32,
    _unused_3: u32,
) {
    let key = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_8a80,
        crate::cell_refs::fields::modelloader_read_addon_node_name(e)
    );
    let extra = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_bdd0,
        crate::scene::extra::get_extra_data(e, crate::word_as(file), crate::word_as(key))
    )
    .addr();
    if (extra != 0)
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_8a40,
            crate::cell_refs::operations::modelloader_test_argument(e, crate::word_as(extra))
        )
    {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_7e20,
            crate::cell_refs::scene_effects::tes_object_refr_add_addon_nodes(
                e,
                crate::word_as(node)
            )
        ));
    }
}

// Typed from 004af290
pub fn biped_anim_get_lighting_property(e: &mut Engine, node: Ptr) -> Ptr {
    const SLOT: u32 = 0x18;
    const ARGUMENT: u32 = 3;
    const LIMIT: i32 = 8;
    const LIMIT_2: i32 = 0xc;
    if node.is_null() || (e.vcall(node.addr(), SLOT, &args![]).u32() == 0) {
        return Ptr::<()>::NULL;
    }
    let first = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_f350,
        crate::cell_refs::fields::bipedanim_return_constant_2(e)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(node), crate::word_as(first))
    );
    let second = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_f340,
        crate::cell_refs::fields::bipedanim_return_constant_1(e)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(node), crate::word_as(second))
    );
    let property = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(node),
            crate::word_as(ARGUMENT)
        )
    ))
    .ptr::<()>();
    let in_range = ((!property.is_null())
        && (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(property))
        ))
        .i32()
            >= LIMIT))
        && (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(property))
        ))
        .i32()
            <= LIMIT_2);
    if in_range {
        property
    } else {
        Ptr::<()>::NULL
    }
}

// Typed from 004afa20
pub fn bipedanim_query_set_path_entry(e: &mut Engine, _this: Ptr, index: u32, path: Ptr) -> u32 {
    const PATH_TABLE: u32 = 0x011c_5d10;
    const STRIDE: u32 = 0x18;
    let entry = PATH_TABLE.wrapping_add(index.wrapping_mul(STRIDE));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9100,
        crate::forms::lifecycle::tessoundfile_set_sound_file(
            e,
            crate::word_as(entry),
            crate::word_as(path)
        )
    );
    entry
}

// Typed from 004afc50
pub fn bipedanim_invoke_step(e: &mut Engine, this: Ptr, item: Ptr) {
    const STEP: u32 = 0xa;
    let count = u32::from(e.mem.u16(this.addr().wrapping_add(STEP)));
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_02d0,
        crate::scene::containers::object_array_set_at_grow(
            e,
            crate::word_as(this),
            crate::word_as(count),
            crate::word_as(item)
        )
    );
}

// Typed from 004d5080
pub fn lipsynchanim_destruct(e: &mut Engine, this: Ptr) {
    const PP_PHONEMES: u32 = 8;
    const PP_MODIFIERS: u32 = 0xc;
    let phonemes = e.mem.u32(this.byte_add(PP_PHONEMES).addr());
    let block = e.mem.u32(phonemes);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(block))
    );
    let phonemes = e.mem.u32(this.byte_add(PP_PHONEMES).addr());
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(phonemes))
    );
    let modifiers = e.mem.u32(this.byte_add(PP_MODIFIERS).addr());
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(modifiers))
    );
}

// Typed from 004d52d0
pub fn lip_synch_anim_load_from_file(e: &mut Engine, path: Ptr) -> u32 {
    let text = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, path)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_52f0,
        crate::cell_refs::operations::lip_synch_anim_load_from_file(e, crate::word_as(text))
    )
}

// Typed from 004d9da0
pub fn ragdolldata_get_shift(e: &mut Engine, this: Ptr) -> u32 {
    const SHIFT: u32 = 8;
    const MASK: u32 = 0x1f;
    (e.mem.u32(this.addr()) >> SHIFT) & MASK
}

// Typed from 004d9fc0
pub fn ragdolldata_clear_offset(e: &mut Engine, this: Ptr, flag: u8, mask: u16) {
    const FIELD_C: u32 = 0xc;
    let flags = e.mem.u16(this.addr() + FIELD_C);
    let flags = if flag != 0 {
        flags | mask
    } else {
        flags & (!mask)
    };
    e.mem.set_u16(this.addr() + FIELD_C, flags);
}

// Typed from 004da4d0
pub fn renderer_kill(e: &mut Engine, report_leaks: u8) {
    const RENDERER_POINTER: u32 = 0x011c_73b4;
    const LIMIT: i32 = 2;
    const MESSAGE_ONE_REFERENCE: u32 = 0x0102_1128;
    const MESSAGE_MANY_REFERENCES: u32 = 0x0102_10c8;
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_4630, crate::shader::manager::shutdown(e, crate::word_as(report_leaks)); words report_leaks);
    if (report_leaks != 0)
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, RENDERER_POINTER)
        )) != 0)
    {
        let renderer = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, RENDERER_POINTER)
        );
        let references = i32::from_ne_bytes(
            (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, renderer)
            ))
            .to_ne_bytes(),
        );
        if references != 1 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_1300,
                crate::forms::unplaced_members::set_load_error_seen(e)
            );
            let renderer = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, RENDERER_POINTER)
            );
            let references = i32::from_ne_bytes(
                (engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0072_6070,
                    engine_core::typed::leaf::word_at_4(e, renderer)
                ))
                .to_ne_bytes(),
            );
            if references == LIMIT {
                e.call(0x005b_5e40, &args![MESSAGE_ONE_REFERENCE]);
            } else {
                let renderer = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, RENDERER_POINTER)
                );
                let references = i32::from_ne_bytes(
                    (engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0072_6070,
                        engine_core::typed::leaf::word_at_4(e, renderer)
                    ))
                    .to_ne_bytes(),
                );
                e.call(
                    0x005b_5e40,
                    &args![MESSAGE_MANY_REFERENCES, references.wrapping_sub(1)],
                );
            }
        }
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(RENDERER_POINTER),
            engine_core::Ptr::new(0)
        )
    );
}

// Typed from 004dc060
pub fn renderer_get_value_when_set(e: &mut Engine, selector: u8) -> i32 {
    const TABLE_WHEN_SET: u32 = 0x011f_91bc;
    const TABLE_WHEN_CLEAR: u32 = 0x011f_91c0;
    if selector != 0 {
        e.mem.i32(TABLE_WHEN_SET)
    } else {
        e.mem.i32(TABLE_WHEN_CLEAR)
    }
}

// Typed from 004dc0c0
pub fn renderer_update_shadow_filter_map(e: &mut Engine, value: i32) {
    const TABLE_WHEN_CLEAR: u32 = 0x011f_91c0;
    const LIMIT: i32 = 5;
    const VALUE: u32 = 2;
    const SHADOW_FILTER_RESULT: u32 = 0x011f_948c;
    let level = e.mem.i32(TABLE_WHEN_CLEAR);
    let kind = if level < LIMIT { 0 } else { VALUE };
    let mapped = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f5a0,
        crate::extra_data::arrays::min_word(e, crate::word_as(kind), crate::word_as(value))
    );
    let built = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3940,
        crate::magic::methods::object_get(e, 0u32, crate::word_as(mapped))
    );
    e.mem.set_u32(SHADOW_FILTER_RESULT, built);
}

// Typed from 004dc310
pub fn renderer_read_global_multisample_type(e: &mut Engine) -> bool {
    const MULTISAMPLE_TYPE: u32 = 0x011c_70cc;
    const LIMIT: i32 = 2;
    e.mem.i32(MULTISAMPLE_TYPE) >= LIMIT
}

// Typed from 004dc330
pub fn renderer_clear(e: &mut Engine, message: u32) {
    const ERROR_MESSAGE: u32 = 0x011c_6fc8;
    e.mem.set_u8(ERROR_MESSAGE, 0u8);
    if message != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_46f0,
            crate::dispatch::forward::effectitem_forward_2(
                e,
                crate::word_as(ERROR_MESSAGE),
                crate::word_as(message)
            )
        );
    }
}

// Typed from 004dc560
pub fn renderer_read_global(e: &mut Engine) {
    const SMART_POINTER_A: u32 = 0x011d_ee84;
    let held = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SMART_POINTER_A)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(held))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(SMART_POINTER_A),
            engine_core::Ptr::new(0)
        )
    );
}

// Typed from 004dc590
pub fn renderer_read_global_2(e: &mut Engine) {
    const SMART_POINTER_B: u32 = 0x011d_eca4;
    let held = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, SMART_POINTER_B)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(held))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(SMART_POINTER_B),
            engine_core::Ptr::new(0)
        )
    );
}

// Typed from 004dc6e0
pub fn renderer_invoke_full_screen_mode(e: &mut Engine, x: u32, y: u32) {
    const I_LOCATION_X: u32 = 0x011c_75d4;
    const I_LOCATION_Y: u32 = 0x011c_7654;
    if (engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6e10,
        crate::cell_refs::methods::modelloader_query_setting_value_pointer(e)
    ) != 0)
    {
        return;
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_ce80,
        crate::game_update::tes_settings::set_word_4_through(
            e,
            crate::word_as(I_LOCATION_X),
            crate::word_as(x)
        )
    );
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_ce80,
        crate::game_update::tes_settings::set_word_4_through(
            e,
            crate::word_as(I_LOCATION_Y),
            crate::word_as(y)
        )
    );
}

// Typed from 004dce30
pub fn renderer_initialize_globals(e: &mut Engine) -> u32 {
    const ADAPTER_LIST_POINTER: u32 = 0x011c_70dc;
    if e.mem.u32(ADAPTER_LIST_POINTER) == 0 {
        let list = typed_call!(
            crate::shader::FAMILY,
            0x00e6_9a60,
            crate::shader::dx9_renderer::get_system_desc(e)
        );
        e.mem.set_u32(ADAPTER_LIST_POINTER, list);
    }
    e.mem.u32(ADAPTER_LIST_POINTER)
}

// Typed from 004dd270
pub fn renderer_update_free(e: &mut Engine, block: Ptr) {
    let address = e.mem.u32(block.addr());
    if address != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(address))
        );
        e.mem.set_u32(block.addr(), 0);
    }
}

// Typed from 004de080
pub fn renderer_read_global_eyefinity_flag(e: &mut Engine) -> u8 {
    const EYEFINITY_FLAG: u32 = 0x011c_70ed;
    const EYEFINITY_SECOND_FLAG: u32 = 0x011c_70ee;
    u8::from((e.mem.u8(EYEFINITY_FLAG) != 0) && (e.mem.u8(EYEFINITY_SECOND_FLAG) != 0))
}

// Typed from 004de0c0
pub fn renderer_read_global_eyefinity_total_width(e: &mut Engine) -> f32 {
    const EYEFINITY_TOTAL_WIDTH: u32 = 0x0118_948c;
    let bits = e.mem.u32(EYEFINITY_TOTAL_WIDTH);
    f32::from_bits(engine_core::x87::x87_quiet_bits(bits))
}

// Typed from 004de0d0
pub fn renderer_read_global_eyefinity_total_height(e: &mut Engine) -> f32 {
    const EYEFINITY_TOTAL_HEIGHT: u32 = 0x0118_9490;
    let bits = e.mem.u32(EYEFINITY_TOTAL_HEIGHT);
    f32::from_bits(engine_core::x87::x87_quiet_bits(bits))
}

// Typed from 004de0f0
pub fn renderer_read_global_eyefinity_view_height(e: &mut Engine) -> f32 {
    const EYEFINITY_VIEW_HEIGHT: u32 = 0x0118_9498;
    let bits = e.mem.u32(EYEFINITY_VIEW_HEIGHT);
    f32::from_bits(engine_core::x87::x87_quiet_bits(bits))
}

// Typed from 004de290
pub fn renderer_initialize_step(e: &mut Engine, this: Ptr, value: f32) -> Ptr {
    const STEP: u32 = 4;
    if !this.is_null() {
        e.mem.set_u32(
            this.addr().wrapping_add(STEP),
            engine_core::x87::x87_quiet_bits(value.to_bits()),
        );
    }
    this
}

// Typed from 004de2b0
pub fn renderer_initialize_offset(e: &mut Engine, this: Ptr, value: u8) -> Ptr {
    const FIELD_4: u32 = 4;
    if !this.is_null() {
        e.mem.set_u8(this.addr() + FIELD_4, value);
    }
    this
}

// Typed from 004de2f0
pub fn renderer_construct(e: &mut Engine, this: Ptr, name: u32, value: u8) -> Ptr {
    const PREF_SETTING_VTABLE: u32 = 0x0101_84fc;
    const SLOT: u32 = 4;
    engine_core::typed_call!(crate::game_update::FAMILY, 0x0045_cfb0, crate::game_update::tes_settings::setting_byte(e, crate::word_as(this), crate::word_as(name), crate::word_as(u32::from(value))); words this, name, u32::from(value));
    e.mem.set_u32(this.addr(), PREF_SETTING_VTABLE);
    let collection = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_d180,
        crate::game_update::tes_settings::renderer_collection(e)
    )
    .addr();
    e.vcall(collection, SLOT, &args![this]);
    this
}

// Typed from 004de370
pub fn renderer_construct_2(e: &mut Engine, this: Ptr, name: u32, value: u32) -> Ptr {
    const MASK: u32 = 0x7f80_0000;
    const LIMIT: u32 = 0x7f80_0000;
    const MASK_2: u32 = 0x007f_ffff;
    const MASK_3: u32 = 0x0040_0000;
    const INTERFACE_SETTING_VTABLE: u32 = 0x0102_2738;
    const SLOT: u32 = 4;
    let nan = ((value & MASK) == LIMIT) && ((value & MASK_2) != 0);
    let value = if nan { value | MASK_3 } else { value };
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_e130,
        crate::magic::methods::setting_construct(
            e,
            crate::word_as(this),
            crate::word_as(name),
            crate::word_as(value)
        )
    );
    e.mem.set_u32(this.addr(), INTERFACE_SETTING_VTABLE);
    let collection = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_e490,
        crate::forms::operations::ini_pref_setting_collection_read_global(e)
    )
    .addr();
    e.vcall(collection, SLOT, &args![this]);
    this
}

// Typed from 004e3c00
pub fn teswater_invoke_p_render_pass_list(e: &mut Engine, property: Ptr) {
    const P_RENDER_PASS_LIST: u32 = 0x3c;
    let list = Ptr::<()>::new(e.mem.u32(property.byte_add(P_RENDER_PASS_LIST).addr()));
    if !list.is_null() {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_3c20,
            crate::cell_refs::fields::teswater_write_u32_at_10(e, crate::word_as(list))
        );
    }
}

// Typed from 004e6540
pub fn teswater_get_offset(e: &mut Engine, this: u32) -> u32 {
    const FIELD_F8: u32 = 0xf8;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this + FIELD_F8)
    )
}

// Typed from 004e7ff0
pub fn teswater_read_global_water_root_slot(e: &mut Engine) -> u32 {
    const WATER_ROOT_SLOT: u32 = 0x011c_7c28;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, WATER_ROOT_SLOT)
    )
}

// Typed from 004e89e0
pub fn teswater_query_setting_value(e: &mut Engine) -> u8 {
    const SETTING_USE_WATER_DISPLACEMENTS: u32 = 0x011c_7ac4;
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(
            e,
            crate::word_as(SETTING_USE_WATER_DISPLACEMENTS)
        )
    );
    e.mem.u8(value)
}

// Typed from 004e9510
pub fn teswater_test_render_global_object(e: &mut Engine) -> bool {
    let object = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_9530,
        crate::cell_refs::fields::teswater_read_u32_at_200(e, crate::word_as(object))
    ) == 0
}

// Typed from 00527df0
pub fn exterior_cell_loader_task_get_description(
    e: &mut Engine,
    this: Ptr,
    output: Ptr,
    capacity: u32,
) -> bool {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const RECORD: u32 = 0x0102_d048;
    let data = e.mem.u32(this.addr() + FIELD_1C);
    let x = e.mem.u32(data);
    let y = e.mem.u32(data + FIELD_4);
    e.call(0x0040_6d00, &args![output, capacity, RECORD, x, y]);
    true
}

// Typed from 00528560
pub fn exteriorcellloader_invoke_slot(e: &mut Engine, this: Ptr, x: u16, y: u16) {
    const SLOT: u32 = 0x14;
    let key = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0058_7410, crate::cell_refs::methods::tesworldspace_get_shift(e, crate::word_as(x), crate::word_as(y)); words x, y);
    e.vcall(this.addr(), SLOT, &args![key]);
}

// Typed from 005285c0
pub fn exteriorcellloader_initialize(
    e: &mut Engine,
    _loader: Ptr,
    worldspace: u32,
    x: u32,
    y: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x14;
    const STEP: u32 = 8;
    const STEP_2: u32 = 4;
    const STEP_3: u32 = 0x10;
    const STEP_4: u32 = 0xc;
    if worldspace == 0 {
        return Ptr::<()>::NULL;
    }
    let data = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    e.mem.set_u32(data.wrapping_add(STEP), worldspace);
    e.mem.set_u32(data, x);
    e.mem.set_u32(data.wrapping_add(STEP_2), y);
    e.mem.set_u8(data.wrapping_add(STEP_3), 0);
    e.mem.set_u32(data.wrapping_add(STEP_4), 0);
    Ptr::<()>::new(data)
}

// Typed from 005287b0
pub fn exterior_cell_loader_attach_loaded_cell(e: &mut Engine, _loader: Ptr, cell: u32) {
    const TES_SINGLETON_GLOBAL: u32 = 0x011d_ea10;
    if (cell != 0)
        && (engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0054_5cb0,
            crate::multibound::getters::cell_3d(e, crate::word_as(cell))
        ) != 0)
    {
        let tes = e.mem.u32(TES_SINGLETON_GLOBAL);
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_4b90,
            crate::game_update::tes_buffers::add_to_buffer(
                e,
                crate::word_as(tes),
                crate::word_as(cell)
            )
        );
    }
}

// Typed from 005287e0
pub fn exteriorcellloader_get_offset(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_C: u32 = 0xc;
    const LIMIT: u32 = 5;
    (e.mem.u32(this.addr() + FIELD_C)) == LIMIT
}

// Typed from 00528840
pub fn exteriorcellloader_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0052_8800,
        crate::cell_refs::fields::exteriorcellloader_install_vtable(e, crate::word_as(this))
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

// Typed from 00539ef0
pub fn tesland_call_member_geometry_data_set_shared(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD_B8: u32 = 0xb8;
    let held = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_B8))
    );
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_7260,
        crate::nimain::geometry_data::set_additional_data(
            e,
            crate::word_as(held),
            crate::word_as(value)
        )
    );
}

// Typed from 0053ca40
pub fn tesland_query_setting_get_float_address(e: &mut Engine) -> f32 {
    const GRASS_DENSITY_SETTING: u32 = 0x011c_8dcc;
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(GRASS_DENSITY_SETTING))
    );
    e.mem.f32(value)
}

// Typed from 0053fa10
pub fn tesland_test_quadrant(e: &mut Engine, this: Ptr, info: Ptr, out: Ptr) -> bool {
    const QUADRANT: u32 = 0x18;
    const NEAREST_VERTEX: u32 = 0x3c;
    let quadrant = u32::from_ne_bytes(e.mem.i32(info.byte_add(QUADRANT).addr()).to_ne_bytes());
    let vertex = e.mem.i32(info.byte_add(NEAREST_VERTEX).addr());
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_45c0,
        crate::cell_refs::tesland::fn_005345c0(
            e,
            crate::word_as(this),
            crate::word_as(quadrant),
            crate::word_as(vertex),
            crate::word_as(out)
        )
    );
    true
}

// Typed from 00540940
pub fn tesland_construct(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const MAP_BASE_VTABLE: u32 = 0x0102_e47c;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SHIFT: u32 = 2;
    const FIELD_8: u32 = 8;
    e.mem.set_u32(this.addr(), MAP_BASE_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_4, hash_size);
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    let size = hash_size << SHIFT;
    let table = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(size))
    ))
    .u32();
    e.mem.set_u32(this.addr() + FIELD_8, table);
    let table = e.mem.u32(this.addr() + FIELD_8);
    let size = (e.mem.u32(this.addr() + FIELD_4)) << SHIFT;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(table),
            crate::word_as(0u32),
            crate::word_as(size)
        )
    );
    this
}

// Typed from 00540a70
pub fn tesland_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_7ce0,
        crate::cell_refs::tesland::fn_00537ce0(e, crate::word_as(this))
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

// Typed from 00541cd0
pub fn tesobjectcell_initialize_globals_static_reset_word(e: &mut Engine) {
    const STATIC_RESET_WORD: u32 = 0x011c_c54c;
    e.mem.set_u32(STATIC_RESET_WORD, 0u32);
}

// Typed from 00544300
pub fn tes_object_cell_set_interior(e: &mut Engine, this: Ptr, interior: bool) {
    const C_CELL_FLAGS: u32 = 0x24;
    let flags = e.mem.u8(this.byte_add(C_CELL_FLAGS).addr());
    let flags = if interior { flags | 1 } else { flags & (!1) };
    e.mem.set_u8(this.byte_add(C_CELL_FLAGS).addr(), flags);
}

// Typed from 00544340
pub fn tesobjectcell_clear_c_cell_flags(e: &mut Engine, this: Ptr, set: bool) {
    const C_CELL_FLAGS: u32 = 0x24;
    const MASK: u8 = 0x20;
    const VALUE: u8 = 0x20;
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 2;
    let flags = e.mem.u8(this.byte_add(C_CELL_FLAGS).addr());
    let flags = if set { flags | MASK } else { flags & (!VALUE) };
    e.mem.set_u8(this.byte_add(C_CELL_FLAGS).addr(), flags);
    e.vcall(this.addr(), SLOT, &args![ARGUMENT]);
}

// Typed from 00544390
pub fn tes_object_cell_set_temp_public(e: &mut Engine, this: Ptr, set: bool) {
    const C_CELL_FLAGS: u32 = 0x24;
    const MASK: u8 = 0x40;
    const VALUE: u8 = 0x40;
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 2;
    let flags = e.mem.u8(this.byte_add(C_CELL_FLAGS).addr());
    let flags = if set { flags | MASK } else { flags & (!VALUE) };
    e.mem.set_u8(this.byte_add(C_CELL_FLAGS).addr(), flags);
    e.vcall(this.addr(), SLOT, &args![ARGUMENT]);
}

// Typed from 00544440
pub fn tesobjectcell_clear_c_cell_game_flags(e: &mut Engine, this: Ptr, set: bool) {
    const C_CELL_GAME_FLAGS: u32 = 0x25;
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 2;
    let flags = e.mem.u8(this.byte_add(C_CELL_GAME_FLAGS).addr());
    let flags = if set { flags | 1 } else { flags & (!1) };
    e.mem.set_u8(this.byte_add(C_CELL_GAME_FLAGS).addr(), flags);
    e.vcall(this.addr(), SLOT, &args![ARGUMENT]);
}

// Typed from 00544490
pub fn tesobjectcell_get_mask(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u32 = 0x0002_0000;
    ((engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    )) & MASK)
        != 0
}

// Typed from 00546aa0
pub fn tes_object_cell_get_ownership_global(e: &mut Engine, this: Ptr) -> u32 {
    let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_10d0,
        crate::forms::unplaced_members::member_28(e, crate::word_as(this))
    ))
    .ptr::<()>();
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8690,
        crate::extra_data::access::global(e, crate::word_as(list))
    )
}

// Typed from 00546ac0
pub fn tes_object_cell_get_ownership_rank(e: &mut Engine, this: Ptr) -> i32 {
    let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_10d0,
        crate::forms::unplaced_members::member_28(e, crate::word_as(this))
    ))
    .ptr::<()>();
    let rank = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_86c0,
        crate::extra_data::access::rank(e, crate::word_as(list))
    );
    if rank == (-1) {
        0
    } else {
        rank
    }
}

// Typed from 00546af0
pub fn tes_object_cell_get_detach_time(e: &mut Engine, this: Ptr) -> u32 {
    let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_10d0,
        crate::forms::unplaced_members::member_28(e, crate::word_as(this))
    ))
    .ptr::<()>();
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_1820,
        crate::extra_data::followers::detach_time(e, crate::word_as(list))
    )
}

// Typed from 00546bf0
pub fn tesobjectcell_invoke_cell_extra_data_list(e: &mut Engine, this: Ptr, owner: u32) {
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 8;
    let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_10d0,
        crate::forms::unplaced_members::member_28(e, crate::word_as(this))
    ))
    .ptr::<()>();
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_9700,
        crate::extra_data::access::set_ownership(e, crate::word_as(list), crate::word_as(owner))
    );
    e.vcall(this.addr(), SLOT, &args![ARGUMENT]);
}

// Typed from 00547590
pub fn tes_object_cell_get_acoustic_space(e: &mut Engine, this: Ptr) -> u32 {
    let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_10d0,
        crate::forms::unplaced_members::member_28(e, crate::word_as(this))
    ))
    .ptr::<()>();
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_c160,
        crate::extra_data::cell_data::acoustic_space(e, crate::word_as(list))
    )
}

// Typed from 00548720
pub fn tesobjectcell_test_cell_state(e: &mut Engine, this: Ptr) -> bool {
    const LIMIT: u8 = 2;
    (engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_0fd0, crate::cell_refs::fields::tes_read_u8_at_26(e, crate::word_as(this)); registers this).u32().to_le_bytes()[0]) == LIMIT
}

// Typed from 005495d0
pub fn tesobjectcell_address_of_offset(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_B4: u32 = 0xb4;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_B4))
    ))
}

// Typed from 005495f0
pub fn tesobjectcell_address_of_offset_2(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_B8: u32 = 0xb8;
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.byte_add(FIELD_B8))
    ))
}

// Typed from 00549690
pub fn tesobjectcell_test_mask_test(e: &mut Engine, this: Ptr) -> bool {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_8a60,
        crate::cell_refs::methods::modelloader_get_offset_6(e, crate::word_as(this), 1u32)
    ) != 0
}

// Typed from 005524d0
pub fn tesobjectcell_query_byte_holder_get(e: &mut Engine) -> u8 {
    const BYTE_HOLDER: u32 = 0x0126_7c24;
    let holder = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(BYTE_HOLDER))
    );
    e.mem.u8(holder)
}

// Typed from 00552900
pub fn tesobjectcell_invoke_cell_update_reference_flags(e: &mut Engine, this: Ptr, flag: u8) {
    const SLOT: u32 = 0xc8;
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4730, crate::forms::tesform::set_listed_flag(e, crate::word_as(this), crate::word_as(flag)); words this, flag);
    if ((!engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(this))
    )) && engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_0340,
        crate::forms::fields::tesdatahandler_test_bit_1_at_8(e, crate::word_as(this))
    )) && (!engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(this))
    )) {
        let world_space = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ddd0,
            crate::cell_refs::cell_members::world_space(e, crate::word_as(this))
        ))
        .ptr::<()>();
        if !world_space.is_null() {
            e.vcall(world_space.addr(), SLOT, &args![1u32]);
        }
    }
}

// Typed from 005533c0
pub fn tesobjectcell_invoke_holder_get_world(e: &mut Engine, this: Ptr) {
    let world = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_1c80,
        crate::cell_refs::operations::tesobjectcell_query(e, crate::word_as(this))
    );
    if world != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(world))
        );
    }
}

// Typed from 00554670
pub fn tesobjectcell_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_4650,
        crate::cell_refs::fields::tesobjectcell_write_entity_listener_vtable(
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

// Typed from 005547c0
pub fn tes_object_cell_get_land_height(e: &mut Engine, this: Ptr, position: Ptr, out: Ptr) -> u8 {
    let land = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_6fb0,
        crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(e, crate::word_as(this))
    )
    .addr();
    if land == 0 {
        e.mem.set_f32(out.addr(), 0.0);
        0
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_f180,
            crate::cell_refs::world_terrain::get_land_height(
                e,
                crate::word_as(land),
                crate::word_as(position),
                crate::word_as(out)
            )
        ))
        .u8()
    }
}

// Typed from 00557760
pub fn tesobjectcell_update_release_held(e: &mut Engine, this: Ptr, value: Ptr) {
    const HELD_POINTER_OFFSET: u32 = 0x64;
    let held = e.mem.u32(this.addr() + HELD_POINTER_OFFSET);
    if held != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_1a30,
            crate::cell_refs::destroy::tesobjectcell_scalar_deleting_destructor_2(
                e,
                crate::word_as(held),
                1u32
            )
        );
    }
    e.mem
        .set_u32(this.addr() + HELD_POINTER_OFFSET, value.addr());
}

// Typed from 00558c30
pub fn tesobjectcell_get_held_pointer_offset(e: &mut Engine, this: Ptr) -> u32 {
    const HELD_POINTER_OFFSET: u32 = 0x64;
    let held = e.mem.u32(this.addr() + HELD_POINTER_OFFSET);
    if held == 0 {
        0
    } else {
        e.mem.u32(held)
    }
}

// Typed from 00558c60
pub fn tesobjectcell_set_held_pointer_offset(e: &mut Engine, this: Ptr, value: u32) {
    const HELD_POINTER_OFFSET: u32 = 0x64;
    let held = e.mem.u32(this.addr() + HELD_POINTER_OFFSET);
    if held != 0 {
        e.mem.set_u32(held, value);
    }
}

// Typed from 00558e80
pub fn tesobjectcell_release(e: &mut Engine, this: Ptr) {
    let object = e.mem.u32(this.addr());
    if object != 0 {
        e.call(0x00c9_05b0, &args![object]);
    }
    e.mem.set_u32(this.addr(), 0);
}

// Typed from 005596a0
pub fn tesobjectcell_destruct_2(e: &mut Engine, this: Ptr) {
    const BS_MAP_BASE_VTABLE: u32 = 0x0102_f3e8;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), BS_MAP_BASE_VTABLE);
    let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
    if table != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(table))
        );
    }
}

// Typed from 00559ad0
pub fn tesobjectcell_construct(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const NI_T_ARRAY_VTABLE: u32 = 0x0102_f3b8;
    const M_US_MAX_SIZE: u32 = 8;
    const M_US_GROW_BY: u32 = 0xe;
    const M_US_SIZE: u32 = 0xa;
    const M_US_E_SIZE: u32 = 0xc;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), NI_T_ARRAY_VTABLE);
    e.mem.set_u16(this.byte_add(M_US_MAX_SIZE).addr(), max_size);
    e.mem.set_u16(this.byte_add(M_US_GROW_BY).addr(), grow_by);
    e.mem.set_u16(this.byte_add(M_US_SIZE).addr(), 0);
    e.mem.set_u16(this.byte_add(M_US_E_SIZE).addr(), 0);
    if e.mem.u16(this.byte_add(M_US_MAX_SIZE).addr()) > 0 {
        let capacity = u32::from(e.mem.u16(this.byte_add(M_US_MAX_SIZE).addr()));
        let buffer = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0096_afc0,
            crate::forms::methods::allocate_words(e, crate::word_as(capacity))
        )
        .addr();
        e.mem.set_u32(this.byte_add(M_P_BASE).addr(), buffer);
    } else {
        e.mem.set_u32(this.byte_add(M_P_BASE).addr(), 0);
    }
    this
}

// Typed from 00559b40
pub fn tesobjectcell_construct_2(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    const BS_MAP_BASE_VTABLE: u32 = 0x0102_f3e8;
    const M_UI_HASH_SIZE: u32 = 4;
    const M_UI_COUNT: u32 = 0xc;
    const STEP: u32 = 2;
    const M_PPK_HASH_TABLE: u32 = 8;
    e.mem.set_u32(this.addr(), BS_MAP_BASE_VTABLE);
    e.mem
        .set_u32(this.byte_add(M_UI_HASH_SIZE).addr(), hash_size);
    e.mem.set_u32(this.byte_add(M_UI_COUNT).addr(), 0);
    if hash_size != 0 {
        let bytes = e
            .mem
            .u32(this.byte_add(M_UI_HASH_SIZE).addr())
            .wrapping_shl(STEP);
        let table = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
        )
        .addr();
        e.mem.set_u32(this.byte_add(M_PPK_HASH_TABLE).addr(), table);
        let bytes = e
            .mem
            .u32(this.byte_add(M_UI_HASH_SIZE).addr())
            .wrapping_shl(STEP);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, crate::word_as(table), 0u32, crate::word_as(bytes))
        );
    }
    this
}

// Typed from 0055a1e0
pub fn deallocate_destruct(e: &mut Engine, _this: Ptr, item: Ptr) -> u32 {
    if item.addr() != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0055_a240,
            crate::forms::fallout_shared::deleting_destructor(e, crate::word_as(item), 1u32)
        )
    } else {
        0
    }
}

// Typed from 0055a400
pub fn obj_refr_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.addr() + FIELD_4)
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.addr() + FIELD_10)
    );
    this
}

// Typed from 0055ac80
pub fn tesobjectrefr_initialize_globals_global_last_refr(e: &mut Engine) {
    const GLOBAL_LAST_REFR: u32 = 0x011d_ea24;
    e.mem.set_u32(GLOBAL_LAST_REFR, 0u32);
}

// Typed from 0055d6d0
pub fn tesobjectrefr_invoke_slot(e: &mut Engine, refr: Ptr, object: Ptr) {
    const SLOT: u32 = 0x10;
    const LIMIT: i32 = 9;
    const ARGUMENT: u32 = 9;
    if object.is_null() {
        return;
    }
    let target = e.vcall(object.addr(), SLOT, &args![]).u32();
    if target == 0 {
        return;
    }
    let wanted = engine_core::typed_call!(crate::forms::FAMILY, 0x0056_5090, crate::forms::fallout_shared::extra_flag_8(e, crate::word_as(refr)); registers refr).u8();
    let has_flag = u8::from(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_58c0,
            crate::interface::interface_cpp::fn_007058c0(e, crate::word_as(target))
        ))
        .i32()
            == LIMIT,
    );
    if wanted == has_flag {
        return;
    }
    if wanted != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5b10,
            crate::interface::interface_cpp_p2::fn_00705b10(
                e,
                crate::word_as(target),
                crate::word_as(ARGUMENT)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_b800,
            crate::cell_refs::lifecycle::tesobjectcell_clear(e, crate::word_as(target))
        );
    } else {
        let base = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, refr)
        );
        let lod = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_c6b0,
            crate::cell_refs::tes_p2::fn_0045c6b0(e, crate::word_as(base))
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5b10,
            crate::interface::interface_cpp_p2::fn_00705b10(
                e,
                crate::word_as(target),
                crate::word_as(lod)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_6ab0,
            crate::forms::operations::bgsdestructibleobjectform_update_offset(
                e,
                crate::word_as(target)
            )
        );
    }
}

// Typed from 0055e200
pub fn tesobjectrefr_test_argument(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT: u32 = 0x200;
    !engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1580,
        crate::forms::methods::tesdatahandler_get_offset(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    )
}

// Typed from 00561580
pub fn tesobjectrefr_invoke_body_entity(e: &mut Engine, this: Ptr, active: u8) {
    let entity = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if entity != 0 {
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
        if active != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, crate::word_as(entity))
            );
        } else {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_c240,
                crate::havok::entity_lifecycle::hkpentity_sdk::hkp_entity_deactivate(
                    e,
                    crate::word_as(entity)
                )
            );
        }
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
    }
}

// Typed from 00562210
pub fn bgs_change_flags_clear(e: &mut Engine, this: Ptr, mask: u32) {
    let flags = e.mem.u32(this.addr());
    e.mem.set_u32(this.addr(), (!mask) & flags);
}

// Typed from 00563200
pub fn tesobjectrefr_get_offset(e: &mut Engine, this: Ptr, mask: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    (e.mem.u32(this.addr() + FIELD_10)) & mask
}

// Typed from 00568680
pub fn tes_object_refr_is_furniture(e: &mut Engine, this: Ptr) -> bool {
    const DATA: u32 = 0x20;
    const LIMIT: u32 = 0x27;
    let data = this.byte_add(DATA);
    if ((Ptr::<()>::new(e.mem.u32(data.addr()))).addr()) != 0 {
        let base = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, this.addr())
        );
        return engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base)); registers base).u32() == LIMIT;
    }
    false
}

// Typed from 0056e050
pub fn tesobjectrefr_invoke_in_order(e: &mut Engine, this: Ptr, transform: Ptr) {
    let object = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if object != 0 {
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_e910,
            crate::havok::world_shapes::hkp_shape_phantom_set_transform(
                e,
                crate::word_as(object),
                crate::word_as(transform)
            )
        );
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
    }
}

// Typed from 0056e1e0
pub fn tesobjectrefr_initialize(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this)
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.addr() + FIELD_8)
    );
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_99a0,
        crate::env::loadedareabound::fn_006299a0(e, crate::word_as(this.addr() + FIELD_C))
    );
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + FIELD_4, 0);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_07b0, crate::cell_refs::fields::tesland_write_u8(e, crate::word_as(this.addr() + FIELD_8), 1u8); words this.addr() + FIELD_8, 1u32);
    this
}

// Typed from 0056e8a0
pub fn tesobjectrefr_initialize_offset(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    e.mem
        .set_f32(this.addr(), engine_core::x87::x87_quiet(value));
    e.mem
        .set_f32(this.addr() + FIELD_4, engine_core::x87::x87_quiet(value));
    e.mem
        .set_f32(this.addr() + FIELD_8, engine_core::x87::x87_quiet(value));
}

// Typed from 00573ed0
pub fn tesobjectrefr_invoke_argument(e: &mut Engine, this: Ptr, flag: u8) {
    const ARGUMENT: u32 = 4;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004d_9fc0, crate::cell_refs::methods::ragdolldata_clear_offset(e, crate::word_as(this), crate::word_as(u32::from(flag)), crate::word_as(ARGUMENT)); words this, u32::from(flag), ARGUMENT);
    if flag != 0 {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0057_3f00, crate::dispatch::forward::tesobjectrefr_forward_3(e, crate::word_as(this), 1u8); words this, 1u32);
    }
}

// Typed from 00575770
pub fn x_angle(e: &mut Engine, this: Ptr, angle: f32) {
    const FIELD_24: u32 = 0x24;
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 2;
    let me = this.addr();
    e.mem.set_f32(me + FIELD_24, angle);
    e.vcall(me, SLOT, &args![ARGUMENT]);
}

// Typed from 005757a0
pub fn tes_object_refr_set_angle_on_reference_y(e: &mut Engine, this: Ptr, angle: f32) {
    const FIELD_28: u32 = 0x28;
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 2;
    let me = this.addr();
    e.mem.set_f32(me + FIELD_28, angle);
    e.vcall(me, SLOT, &args![ARGUMENT]);
}

// Typed from 00576100
pub fn tesobjectrefr_get_offset_2(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_4: u32 = 4;
    const FIELD_5: u32 = 5;
    let data = e.mem.u32(this.addr() + FIELD_4);
    (data != 0) && ((e.mem.u8(data + FIELD_5) & 1) != 0)
}

// Typed from 00576420
pub fn tes_object_refr_get_face_animation_data(e: &mut Engine, this: Ptr, argument: u32) -> u32 {
    const SLOT: u32 = 0x1b4;
    const SLOT_2: u32 = 0x100;
    let face = e.vcall(this.addr(), SLOT, &args![argument]).u32();
    if face != 0 {
        e.vcall(face, SLOT_2, &args![]).u32()
    } else {
        0
    }
}

// Typed from 00576830
pub fn tesobjectrefr_query_offset(e: &mut Engine, this: Ptr, argument: u32) -> u32 {
    const FIELD_4: u32 = 4;
    let inner = e.mem.u32(this.addr() + FIELD_4);
    if inner != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_6870,
            crate::cell_refs::reference_lifecycle::tesobjectrefr_query_offset(
                e,
                crate::word_as(inner),
                crate::word_as(argument)
            )
        )
    } else {
        0
    }
}

// Typed from 00577ca0
pub fn tes_object_refr_debug_display_callback(e: &mut Engine, node: Ptr) {
    const ARGUMENT: u32 = 0x80;
    const ARGUMENT_2: u32 = 0x30;
    if node.is_null() {
        return;
    }
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let object = if memory != 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_fc90,
            crate::shader::unlit::construct(e, engine_core::ptr::Ptr::new(memory))
        )
        .addr()
    } else {
        0u32
    };
    typed_call!(super::FAMILY, 0x0044_1130, super::model_requests::bs_shader_property_set_flag(e, Ptr::new(object), ARGUMENT_2, 1); words object, ARGUMENT_2, 1u32);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9410,
        crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            crate::word_as(node),
            crate::word_as(object)
        )
    );
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(node), crate::word_as(0u32), crate::word_as(0u32)); words node, 0u32, 0u32);
}

// Typed from 00577de0
pub fn tesobjectrefr_test_in_order(e: &mut Engine, this: Ptr) -> bool {
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d310,
        crate::cell_refs::script::has_container(e, crate::word_as(this))
    ) == 0
    {
        return false;
    }
    let owner = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004d_0360,
        crate::forms::inventory_stacks::find_script_on_form(e, crate::word_as(owner))
    )
}

// Typed from 005784b0
pub fn tes_object_refr_has_addon_flags(e: &mut Engine, object: u32) -> bool {
    let kind = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_8a80,
        crate::cell_refs::fields::modelloader_read_addon_node_name(e)
    );
    let entry = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_bdd0,
        crate::scene::extra::get_extra_data(e, crate::word_as(object), crate::word_as(kind))
    )
    .addr();
    (entry != 0)
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_8a40,
            crate::cell_refs::operations::modelloader_test_argument(e, crate::word_as(entry))
        )
}

// Typed from 00578920
pub fn tesobjectrefr_invoke_slot_2(e: &mut Engine, this: Ptr, flag: u8) {
    const SLOT: u32 = 0x1d0;
    let model = e.vcall(this.addr(), SLOT, &args![]).u32();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_bd00,
        crate::havok::shape_resources::bhk_ni_collision_object_reset_sim(e, Ptr::new(model), flag)
    );
}

// Typed from 00578950
pub fn tes_object_refr_add_talking_activator_mobile_object_refr(e: &mut Engine, this: Ptr) -> u32 {
    let base = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, this)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_f070,
        crate::forms::components::bgs_talking_activator_add_mobile_object_extra(
            e,
            crate::word_as(base),
            crate::word_as(this)
        )
    )
}

// Typed from 005790b0
pub fn tesobjectrefr_query_object_sound_range_min(e: &mut Engine) -> f32 {
    const OBJECT_SOUND_RANGE_MIN: u32 = 0x011f_6da8;
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(OBJECT_SOUND_RANGE_MIN))
    );
    e.mem.f32(value)
}

// Typed from 005790d0
pub fn tesobjectrefr_query_object_sound_range_max(e: &mut Engine) -> f32 {
    const OBJECT_SOUND_RANGE_MAX: u32 = 0x011f_6db4;
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(OBJECT_SOUND_RANGE_MAX))
    );
    e.mem.f32(value)
}

// Typed from 00579620
pub fn tesobjectrefr_query_cast(e: &mut Engine, form: u32) -> u32 {
    const TYPE_CAST_SOURCE: u32 = 0x0118_3028;
    const TYPE_CAST_TARGET: u32 = 0x0118_3158;
    let cast = e
        .call(
            0x00ec_43fb,
            &args![form, 0u32, TYPE_CAST_SOURCE, TYPE_CAST_TARGET, 0u32],
        )
        .u32();
    if cast == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(cast))
        )
    }
}

// Typed from 00579670
pub fn tesobjectrefr_get_offset_3(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_1AC: u32 = 0x1ac;
    const LIMIT: u32 = 9;
    (e.mem.u32(this.addr() + FIELD_1AC)) == LIMIT
}

// Typed from 0057a740
pub fn tesobjectrefr_query_find_record_by_type(e: &mut Engine, this: Ptr) -> u32 {
    const RECORD_TYPE_0X6D: u32 = 0x6d;
    const FIELD_C: u32 = 0xc;
    let record = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0052_7080, crate::dispatch::loaded_refs::extra_data_lookup(e, crate::word_as(this), crate::word_as(RECORD_TYPE_0X6D)); words this, RECORD_TYPE_0X6D);
    if record == 0 {
        0
    } else {
        e.mem.u32(record + FIELD_C)
    }
}

// Typed from 0057a8d0
pub fn tesobjectrefr_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_SAY_TO_RECORD: u32 = 0x0103_0f14;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0;
    let me = this.addr();
    e.mem.set_u32(me, VTABLE_SAY_TO_RECORD);
    let wrapped = e.mem.u32(me + FIELD_C);
    if wrapped != 0 {
        e.vcall(wrapped, SLOT, &args![1u32]);
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_ecb0,
        crate::cell_refs::extra_list::extra_data_drop(e, crate::word_as(me))
    );
}

// Typed from 0057cb70
pub fn ni_t_array_construct(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const ANIM_NOTE_RECEIVER_ARRAY_VTABLE: u32 = 0x0101_fc8c;
    const M_US_MAX_SIZE: u32 = 8;
    const M_US_GROW_BY: u32 = 0xe;
    const M_US_SIZE: u32 = 0xa;
    const M_US_E_SIZE: u32 = 0xc;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), ANIM_NOTE_RECEIVER_ARRAY_VTABLE);
    e.mem.set_u16(this.byte_add(M_US_MAX_SIZE).addr(), max_size);
    e.mem.set_u16(this.byte_add(M_US_GROW_BY).addr(), grow_by);
    e.mem.set_u16(this.byte_add(M_US_SIZE).addr(), 0);
    e.mem.set_u16(this.byte_add(M_US_E_SIZE).addr(), 0);
    let storage = if max_size == 0 {
        0u32
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0096_afc0,
            crate::forms::methods::allocate_words(e, u32::from(max_size))
        )
        .addr()
    };
    e.mem.set_u32(this.byte_add(M_P_BASE).addr(), storage);
    this
}

// Typed from 005861d0
pub fn tesworldspace_clear_c_flags(e: &mut Engine, this: Ptr, set: bool) {
    const C_FLAGS: u32 = 0x4c;
    let flags = e.mem.u8(this.byte_add(C_FLAGS).addr());
    let flags = if set { flags | 1 } else { flags & (!1) };
    e.mem.set_u8(this.byte_add(C_FLAGS).addr(), flags);
}

// Typed from 00586230
pub fn tesworldspace_get_mask(e: &mut Engine, this: Ptr) -> bool {
    const MASK: u32 = 0x0008_0000;
    ((engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    )) & MASK)
        != 0
}

// Typed from 00586280
pub fn tesworldspace_clear_c_flags_2(e: &mut Engine, this: Ptr, set: bool) {
    const C_FLAGS: u32 = 0x4c;
    const MASK: u8 = 8;
    const VALUE: u8 = 8;
    let flags = e.mem.u8(this.byte_add(C_FLAGS).addr());
    let flags = if set { flags | MASK } else { flags & (!VALUE) };
    e.mem.set_u8(this.byte_add(C_FLAGS).addr(), flags);
}

// Typed from 005863d0
pub fn tesworldspace_initialize_p_parent_world(e: &mut Engine, this: Ptr, parent: Ptr) {
    const P_PARENT_WORLD: u32 = 0x70;
    const S_PARENT_USE_FLAGS: u32 = 0x4e;
    e.mem
        .set_u32(this.byte_add(P_PARENT_WORLD).addr(), parent.addr());
    if parent.is_null() {
        e.mem.set_u16(this.byte_add(S_PARENT_USE_FLAGS).addr(), 0);
    }
}

// Typed from 00586440
pub fn tes_texture_query_parent_for(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT: u32 = 2;
    const FIELD_24: u32 = 0x24;
    let parent = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0058_6390,
        crate::game_update::cell_frame::world_parent_for(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    ))
    .ptr::<()>();
    let holder = if !parent.is_null() {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0058_6390,
            crate::game_update::cell_frame::world_parent_for(
                e,
                crate::word_as(this),
                crate::word_as(ARGUMENT)
            )
        ))
        .ptr::<()>()
        .addr()
            + FIELD_24
    } else {
        this.addr() + FIELD_24
    };
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(holder))
    ))
    .ptr::<()>()
}

// Typed from 00587410
pub fn tesworldspace_get_shift(_e: &mut Engine, x: i16, y: i16) -> u32 {
    const SHIFT: u32 = 0x10;
    ((u32::from_ne_bytes(i32::from(x).to_ne_bytes())) << SHIFT)
        | (u32::from(u16::from_ne_bytes(y.to_ne_bytes())))
}

// Typed from 00588030
pub fn tes_world_space_remove_persistent_ref(e: &mut Engine, this: Ptr, reference: Ptr) {
    if reference.is_null() {
        return;
    }
    let cell = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    );
    if cell != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ca90,
            crate::cell_refs::scene_effects::tes_object_cell_remove_reference(
                e,
                crate::word_as(cell),
                crate::word_as(reference)
            )
        );
    }
}

// Typed from 00588070
pub fn tes_world_space_create_persistent_cell(e: &mut Engine, this: Ptr) -> Ptr {
    const P_PERSISTENT_CELL: u32 = 0x34;
    const CELL_SIZE: u32 = 0xe0;
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_PERSISTENT_CELL).addr()))).is_null() {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(CELL_SIZE))
        )
        .addr();
        let cell = if block == 0 {
            0u32
        } else {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x005415b0, crate::cell_refs::cell_state::tes_object_cell_tes_object_cell(e, crate::word_as(block)); registers block).u32()
        };
        e.mem.set_u32(
            this.byte_add(P_PERSISTENT_CELL).addr(),
            (Ptr::<()>::new(cell)).addr(),
        );
        let cell = Ptr::<()>::new(e.mem.u32(this.byte_add(P_PERSISTENT_CELL).addr()));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_16f0, crate::cell_refs::cell_members::set_persistent_cell(e, crate::word_as(cell), 1u8); words cell, 1u32);
        let cell = Ptr::<()>::new(e.mem.u32(this.byte_add(P_PERSISTENT_CELL).addr()));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x00544630, crate::cell_refs::cell_state::tes_object_cell_create_cell_data(e, crate::word_as(cell)); registers cell);
    }
    Ptr::<()>::new(e.mem.u32(this.byte_add(P_PERSISTENT_CELL).addr()))
}

// Typed from 00588120
pub fn tesworldspace_invoke_get_persistent_cell(e: &mut Engine, this: Ptr) {
    let cell = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    );
    if cell != 0 {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0054_c8c0, crate::cell_refs::scene_effects::tes_object_cell_assign_persistent_refs_to_cells_in_world(e, crate::word_as(cell), crate::word_as(this)));
    }
}

// Typed from 00588270
pub fn tesworldspace_invoke_get_persistent_cell_2(e: &mut Engine, this: Ptr, argument: u32) {
    let cell = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    );
    if cell != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_db50,
            crate::cell_refs::cell_walks::door_references(
                e,
                crate::word_as(cell),
                crate::word_as(argument)
            )
        );
    }
}

// Typed from 005884e0
pub fn tesworldspace_invoke_get_persistent_cell_3(e: &mut Engine, this: Ptr, list: Ptr) {
    if list.is_null() {
        return;
    }
    let cell = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    );
    if cell != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_b830,
            crate::cell_refs::reference_queries::tesobjectcell_update_reference_get_map_marker_data(
                e,
                crate::word_as(cell),
                crate::word_as(list)
            )
        );
    }
}

// Typed from 00588520
pub fn tesworldspace_invoke_get_persistent_cell_4(e: &mut Engine, this: Ptr, list: Ptr) {
    if list.is_null() {
        return;
    }
    let cell = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(this))
    );
    if cell != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_b8c0,
            crate::cell_refs::reference_queries::tesobjectcell_update_reference_get_marker_data_228(
                e,
                crate::word_as(cell),
                crate::word_as(list)
            )
        );
    }
}

// Typed from 00588c50
pub fn tesworldspace_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.addr() + FIELD_4)
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this.addr() + FIELD_C)
    );
    this
}

// Typed from 005c1c10
pub fn tes_object_refr_set_scale(e: &mut Engine, reference: Ptr, scale: f32) {
    const SLOT: u32 = 0xc8;
    if reference.addr() == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7490,
        crate::cell_refs::refr_models::fn_00567490(
            e,
            crate::word_as(reference),
            crate::word_as(scale)
        )
    );
    e.vcall(reference.addr(), SLOT, &args![1u32]);
}

// Typed from 0088b0c0
pub fn tes_test_offset(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_410: u32 = 0x410;
    const ARGUMENT: u32 = 0x100;
    (engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_1270,
        crate::havok::bodies::flags_masked(
            e,
            crate::word_as(this.addr() + FIELD_410),
            crate::word_as(ARGUMENT)
        )
    )) != 0
}

// Typed from 00ae78e0
pub fn bs_semaphore_signal(e: &mut Engine, this: Ptr) {
    const FIELD_48: u32 = 0x48;
    const FIELD_30: u32 = 0x30;
    const FIELD_4: u32 = 4;
    if (e.mem.u8(this.addr() + FIELD_48)) != 0 {
        let counter = this.byte_add(FIELD_30);
        let handle = e.mem.u32(counter.addr() + FIELD_4);
        e.call(0x00fd_f1b4, &args![handle, 1u32, 0u32]);
        e.call(0x00fd_f1c0, &args![counter]);
    }
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_8da0, mapmarkerdata_get_offset(Ptr) -> u32),
        entry!(0x0043_5630, extra_multi_bound_data_compare(Ptr, Ptr) -> bool),
        entry!(0x0043_5de0, extradataobjects_construct(Ptr, f32) -> Ptr),
        entry!(0x0043_6d80, extradataobjects_destruct(Ptr)),
        entry!(0x0043_7240, extradataobjects_initialize_offset(Ptr, Ptr)),
        entry!(0x0043_7a30, extra_patrol_ref_in_use_data_compare(Ptr, Ptr) -> bool),
        entry!(0x0043_7bd0, extradataobjects_test_reference_kind(Ptr) -> bool),
        entry!(0x0043_7bf0, extradataobjects_test_reference_kind_2(Ptr) -> bool),
        entry!(0x0043_7c10, extradataobjects_construct_2(Ptr) -> Ptr),
        entry!(0x0043_8170, fixed_string_construct(Ptr, u32) -> Ptr),
        entry!(0x0043_8210, extradataobjects_get_step(Ptr) -> u32),
        entry!(0x0043_8df0, mapmarkerdata_initialize_slot(Ptr, Ptr)),
        entry!(0x0043_8e40, map_marker_data_compare(Ptr, Ptr) -> bool),
        entry!(0x0043_9f90, multi_bound_marker_data_is_marker_form(Ptr) -> bool),
        entry!(0x0043_a2b0, door_teleport_data_get_teleport_cell(Ptr) -> u32),
        entry!(
            0x0043_a2e0,
            door_teleport_data_get_teleport_cell_map_name(Ptr, Ptr)
        ),
        entry!(0x0043_a3f0, teleportdata_get_space(Ptr) -> u32),
        entry!(0x0043_a860, door_teleport_data_compare(Ptr, Ptr) -> bool),
        entry!(0x0043_a9f0, teleportdata_update_lookup_form(Ptr)),
        entry!(
            0x0043_acb0,
            modelloader_call_member_interlocked_decrement(Ptr)
        ),
        entry!(0x0043_b1e0, modelloader_address_of_offset(Ptr) -> u32),
        entry!(0x0043_b260, modelloader_get_offset(Ptr, Ptr) -> bool),
        entry!(0x0043_b2b0, message_handler_inc_disable_warning_count(u8)),
        entry!(0x0043_ba60, modelloader_invoke_fixed_string_refcount(Ptr)),
        entry!(
            0x0043_bac0,
            modelloader_call_member_interlocked_decrement_2(Ptr)
        ),
        entry!(
            0x0043_be10,
            modelloader_call_member_interlocked_increment(Ptr)
        ),
        entry!(0x0043_c430, modelloader_query_texture_get_surface(Ptr) -> u32),
        entry!(0x0043_c7a0, modelloader_call_member_set_flag_bit_1(Ptr, u8)),
        entry!(0x0043_c7d0, modelloader_call_member_set_flag_bit_2(Ptr, u8)),
        entry!(0x0043_caa0, modelloader_test_finished_count_getter(Ptr) -> bool),
        entry!(0x0043_cfd0, ni_stream_construct(Ptr) -> Ptr),
        entry!(0x0043_d100, modelloader_destruct(Ptr)),
        entry!(0x0043_dac0, queued_tree_model_cancel(Ptr, i32, u32)),
        entry!(
            0x0043_e480,
            modelloader_call_member_set_flag_bit_1_2(Ptr, u8)
        ),
        entry!(0x0043_e810, modelloader_set_offset(Ptr, Ptr)),
        entry!(0x0043_ea90, modelloader_set_offset_2(Ptr, Ptr)),
        entry!(0x0043_eaf0, queued_file_construct(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0043_ebb0, queued_file_destruct(Ptr)),
        entry!(0x0043_faf0, modelloader_query_setting_byte_pointer() -> u8),
        entry!(0x0043_fb50, modelloader_set_offset_3(Ptr, Ptr)),
        entry!(0x0043_fd40, modelloader_construct(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0043_fe40, queued_file_destruct_2(Ptr)),
        entry!(0x0044_1420, modelloader_query_array_element_address(Ptr, u32) -> u32),
        entry!(0x0044_1c50, modelloader_construct_2(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0044_1d20, modelloader_destruct_2(Ptr)),
        entry!(0x0044_1d80, queued_file_entry_construct(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0044_1e10, queued_kf_queue_me(Ptr)),
        entry!(0x0044_21d0, background_clone_thread_background_clone_thread(Ptr, u32) -> Ptr),
        entry!(0x0044_22c0, bs_task_thread_destruct(Ptr)),
        entry!(0x0044_3190, modelloader_address_of_i_ref_count(Ptr) -> i32),
        entry!(0x0044_31b0, modelloader_address_of_i_ref_count_2(Ptr) -> i32),
        entry!(
            0x0044_3ff0,
            modelloader_call_member_queued_model_set_flag_bit_20(Ptr, u8)
        ),
        entry!(
            0x0044_4020,
            modelloader_set_mf_overridden_visual_distance(Ptr, f32)
        ),
        entry!(0x0044_4d00, modelloader_get_offset_2(Ptr, u32) -> bool),
        entry!(0x0044_4ed0, modelloader_query_reference_process_slot(Ptr) -> u8),
        entry!(0x0044_6390, modelloader_get_current_weapon(Ptr) -> i32),
        entry!(0x0044_6990, modelloader_get_p_children(Ptr) -> u32),
        entry!(0x0044_6c90, modelloader_get_offset_3(Ptr) -> u32),
        entry!(0x0044_6da0, modelloader_get_offset_4(Ptr) -> u32),
        entry!(0x0044_6de0, modelloader_get_offset_5(Ptr) -> u32),
        entry!(0x0044_6e10, modelloader_query_setting_value_pointer() -> u8),
        entry!(0x0044_6e40, modelloader_read_global() -> bool),
        entry!(0x0044_6ea0, modelloader_read_global_2()),
        entry!(
            0x0044_7190,
            modelloader_call_member_set_flag_bit_10(Ptr, u8)
        ),
        entry!(0x0044_7950, modelloader_test_object_positive_count(Ptr, u32) -> bool),
        entry!(0x0044_8370, modelloader_set_offset_4(Ptr, u32)),
        entry!(0x0044_8a60, modelloader_get_offset_6(Ptr, u32) -> u32),
        entry!(0x0044_9c00, lock_free_map_iterator_queued_helmet_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0044_ae10, modelloader_get(u8) -> bool),
        entry!(0x0044_ae50, modelloader_get_mask(u8) -> bool),
        entry!(0x0044_ae90, modelloader_get_mask_2(u8) -> bool),
        entry!(0x0044_aed0, ni_pointer_model_assign(Ptr, Ptr) -> Ptr),
        entry!(0x0044_af20, modelloader_get_mask_3(u8) -> bool),
        entry!(0x0044_af60, modelloader_get_mask_4(u8) -> bool),
        entry!(0x0044_afa0, modelloader_get_mask_5(u8) -> bool),
        entry!(0x0044_b130, modelloader_test_try_enter_critical_section(Ptr) -> bool),
        entry!(0x0044_b4d0, interfaced_class_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0044_f620, modelloader_destruct_3(Ptr, u32) -> Ptr),
        entry!(0x0045_03f0, tes_query_setting_value_address_int(Ptr) -> u32),
        entry!(0x0045_0410, tes_query_setting_value_address_float(Ptr) -> f32),
        entry!(0x0045_0570, tes_query_offset(Ptr) -> Ptr),
        entry!(0x0045_05a0, tes_query_offset_2(Ptr) -> Ptr),
        entry!(0x0045_0d80, tes_initialize_i_current_grid_x(Ptr)),
        entry!(0x0045_0fb0, tes_test_limit(Ptr) -> bool),
        entry!(0x0045_1010, tes_read_global_exterior_world() -> u32),
        entry!(0x0045_1250, tes_clear_offset(Ptr, u8)),
        entry!(0x0045_1da0, tes_invoke_slot(Ptr, Ptr)),
        entry!(0x0045_1e40, tes_test_form_get_type(Ptr, Ptr) -> bool),
        entry!(0x0045_1ea0, tes_invoke_slot_2(Ptr, Ptr)),
        entry!(0x0045_2390, tes_set_offset(Ptr)),
        entry!(0x0045_23c0, tes_test_limit_2(Ptr) -> bool),
        entry!(0x0049_db00, bgsautowater_get_step(Ptr) -> f32),
        entry!(0x0049_db30, bgsautowater_get_step_2(Ptr) -> Ptr),
        entry!(0x0049_ec60, bgsautowater_get_step_3(Ptr) -> u32),
        entry!(0x0049_f510, bgsautowater_update_step(Ptr)),
        entry!(0x0049_f590, bgsautowater_update_step_2(Ptr, Ptr) -> u32),
        entry!(0x0049_f850, ni_point3_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0049_faa0, bgsautowater_query_array_set_size(Ptr, u32) -> u32),
        entry!(0x0049_fcd0, bgs_decal_manager_construct(Ptr) -> Ptr),
        entry!(0x004a_0010, initialize_globals_counter()),
        entry!(0x004a_0330, ni_pointer_address_of_decal_target_node(Ptr) -> u32),
        entry!(0x004a_03a0, bgsdecalmanager_address_of_offset(Ptr) -> u32),
        entry!(0x004a_0e50, bgsdecalmanager_get_offset(Ptr) -> bool),
        entry!(0x004a_0e90, bgsdecalmanager_read_global_query_texture_format() -> u32),
        entry!(0x004a_0ff0, bs_culling_process_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_1ff0, bgsdecalmanager_query_object_of_node(Ptr) -> u16),
        entry!(0x004a_39f0, bgsdecalmanager_set_mask(Ptr, u32)),
        entry!(0x004a_3a20, bgsdecalmanager_get_shift(Ptr) -> u32),
        entry!(0x004a_3a40, bgsdecalmanager_get(u32) -> u32),
        entry!(0x004a_3b00, bgsdecalmanager_destruct(Ptr, u32) -> Ptr),
        entry!(0x004a_3cc0, hk_bool_construct(Ptr) -> Ptr),
        entry!(0x004a_3d60, initialize_m_hit_fraction(Ptr)),
        entry!(0x004a_3d80, initialize_m_shape_key_index(Ptr)),
        entry!(
            0x004a_3fe0,
            bgs_decal_emitter_update_decal_manager_instance(Ptr, Ptr, u32, u8)
        ),
        entry!(0x004a_4020, get_offset(Ptr) -> bool),
        entry!(0x004a_4080, get_offset_2(Ptr, u32) -> bool),
        entry!(0x004a_4200, get_offset_3(Ptr) -> u16),
        entry!(0x004a_51b0, bgsprimitive_get_stride(Ptr, u32) -> u32),
        entry!(0x004a_b0c0, biped_anim_run_biped_3d_detach(Ptr)),
        entry!(0x004a_bf80, bipedanim_get_offset(Ptr) -> u32),
        entry!(0x004a_c110, tes_race_address_of_offset(Ptr) -> u32),
        entry!(0x004a_d0c0, bipedanim_initialize(Ptr, u32) -> Ptr),
        entry!(0x004a_d1d0, bipedanim_set_slot(Ptr)),
        entry!(0x004a_d240, bipedanim_initialize_m_f_scale_z(Ptr, f32)),
        entry!(0x004a_f240, bipedanim_add_addon_nodes(Ptr, Ptr, u32, u32)),
        entry!(0x004a_f290, biped_anim_get_lighting_property(Ptr) -> Ptr),
        entry!(0x004a_fa20, bipedanim_query_set_path_entry(Ptr, u32, Ptr) -> u32),
        entry!(0x004a_fc50, bipedanim_invoke_step(Ptr, Ptr)),
        entry!(0x004d_5080, lipsynchanim_destruct(Ptr)),
        entry!(0x004d_52d0, lip_synch_anim_load_from_file(Ptr) -> u32),
        entry!(0x004d_9da0, ragdolldata_get_shift(Ptr) -> u32),
        entry!(0x004d_9fc0, ragdolldata_clear_offset(Ptr, u8, u16)),
        entry!(0x004d_a4d0, renderer_kill(u8)),
        entry!(0x004d_c060, renderer_get_value_when_set(u8) -> i32),
        entry!(0x004d_c0c0, renderer_update_shadow_filter_map(i32)),
        entry!(0x004d_c310, renderer_read_global_multisample_type() -> bool),
        entry!(0x004d_c330, renderer_clear(u32)),
        entry!(0x004d_c560, renderer_read_global()),
        entry!(0x004d_c590, renderer_read_global_2()),
        entry!(0x004d_c6e0, renderer_invoke_full_screen_mode(u32, u32)),
        entry!(0x004d_ce30, renderer_initialize_globals() -> u32),
        entry!(0x004d_d270, renderer_update_free(Ptr)),
        entry!(0x004d_e080, renderer_read_global_eyefinity_flag() -> u8),
        entry!(0x004d_e0c0, renderer_read_global_eyefinity_total_width() -> f32),
        entry!(0x004d_e0d0, renderer_read_global_eyefinity_total_height() -> f32),
        entry!(0x004d_e0f0, renderer_read_global_eyefinity_view_height() -> f32),
        entry!(0x004d_e290, renderer_initialize_step(Ptr, f32) -> Ptr),
        entry!(0x004d_e2b0, renderer_initialize_offset(Ptr, u8) -> Ptr),
        entry!(0x004d_e2f0, renderer_construct(Ptr, u32, u8) -> Ptr),
        entry!(0x004d_e370, renderer_construct_2(Ptr, u32, u32) -> Ptr),
        entry!(0x004e_3c00, teswater_invoke_p_render_pass_list(Ptr)),
        entry!(0x004e_6540, teswater_get_offset(u32) -> u32),
        entry!(0x004e_7ff0, teswater_read_global_water_root_slot() -> u32),
        entry!(0x004e_89e0, teswater_query_setting_value() -> u8),
        entry!(0x004e_9510, teswater_test_render_global_object() -> bool),
        entry!(0x0052_7df0, exterior_cell_loader_task_get_description(Ptr, Ptr, u32) -> bool),
        entry!(0x0052_8560, exteriorcellloader_invoke_slot(Ptr, u16, u16)),
        entry!(0x0052_85c0, exteriorcellloader_initialize(Ptr, u32, u32, u32) -> Ptr),
        entry!(
            0x0052_87b0,
            exterior_cell_loader_attach_loaded_cell(Ptr, u32)
        ),
        entry!(0x0052_87e0, exteriorcellloader_get_offset(Ptr) -> bool),
        entry!(0x0052_8840, exteriorcellloader_destruct(Ptr, u32) -> Ptr),
        entry!(
            0x0053_9ef0,
            tesland_call_member_geometry_data_set_shared(Ptr, u32)
        ),
        entry!(0x0053_ca40, tesland_query_setting_get_float_address() -> f32),
        entry!(0x0053_fa10, tesland_test_quadrant(Ptr, Ptr, Ptr) -> bool),
        entry!(0x0054_0940, tesland_construct(Ptr, u32) -> Ptr),
        entry!(0x0054_0a70, tesland_destruct(Ptr, u32) -> Ptr),
        entry!(
            0x0054_1cd0,
            tesobjectcell_initialize_globals_static_reset_word()
        ),
        entry!(0x0054_4300, tes_object_cell_set_interior(Ptr, bool)),
        entry!(0x0054_4340, tesobjectcell_clear_c_cell_flags(Ptr, bool)),
        entry!(0x0054_4390, tes_object_cell_set_temp_public(Ptr, bool)),
        entry!(
            0x0054_4440,
            tesobjectcell_clear_c_cell_game_flags(Ptr, bool)
        ),
        entry!(0x0054_4490, tesobjectcell_get_mask(Ptr) -> bool),
        entry!(0x0054_6aa0, tes_object_cell_get_ownership_global(Ptr) -> u32),
        entry!(0x0054_6ac0, tes_object_cell_get_ownership_rank(Ptr) -> i32),
        entry!(0x0054_6af0, tes_object_cell_get_detach_time(Ptr) -> u32),
        entry!(
            0x0054_6bf0,
            tesobjectcell_invoke_cell_extra_data_list(Ptr, u32)
        ),
        entry!(0x0054_7590, tes_object_cell_get_acoustic_space(Ptr) -> u32),
        entry!(0x0054_8720, tesobjectcell_test_cell_state(Ptr) -> bool),
        entry!(0x0054_95d0, tesobjectcell_address_of_offset(Ptr) -> Ptr),
        entry!(0x0054_95f0, tesobjectcell_address_of_offset_2(Ptr) -> Ptr),
        entry!(0x0054_9690, tesobjectcell_test_mask_test(Ptr) -> bool),
        entry!(0x0055_24d0, tesobjectcell_query_byte_holder_get() -> u8),
        entry!(
            0x0055_2900,
            tesobjectcell_invoke_cell_update_reference_flags(Ptr, u8)
        ),
        entry!(0x0055_33c0, tesobjectcell_invoke_holder_get_world(Ptr)),
        entry!(0x0055_4670, tesobjectcell_destruct(Ptr, u32) -> Ptr),
        entry!(0x0055_47c0, tes_object_cell_get_land_height(Ptr, Ptr, Ptr) -> u8),
        entry!(0x0055_7760, tesobjectcell_update_release_held(Ptr, Ptr)),
        entry!(0x0055_8c30, tesobjectcell_get_held_pointer_offset(Ptr) -> u32),
        entry!(0x0055_8c60, tesobjectcell_set_held_pointer_offset(Ptr, u32)),
        entry!(0x0055_8e80, tesobjectcell_release(Ptr)),
        entry!(0x0055_96a0, tesobjectcell_destruct_2(Ptr)),
        entry!(0x0055_9ad0, tesobjectcell_construct(Ptr, u16, u16) -> Ptr),
        entry!(0x0055_9b40, tesobjectcell_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0055_a1e0, deallocate_destruct(Ptr, Ptr) -> u32),
        entry!(0x0055_a400, obj_refr_construct(Ptr) -> Ptr),
        entry!(
            0x0055_ac80,
            tesobjectrefr_initialize_globals_global_last_refr()
        ),
        entry!(0x0055_d6d0, tesobjectrefr_invoke_slot(Ptr, Ptr)),
        entry!(0x0055_e200, tesobjectrefr_test_argument(Ptr) -> bool),
        entry!(0x0056_1580, tesobjectrefr_invoke_body_entity(Ptr, u8)),
        entry!(0x0056_2210, bgs_change_flags_clear(Ptr, u32)),
        entry!(0x0056_3200, tesobjectrefr_get_offset(Ptr, u32) -> u32),
        entry!(0x0056_8680, tes_object_refr_is_furniture(Ptr) -> bool),
        entry!(0x0056_e050, tesobjectrefr_invoke_in_order(Ptr, Ptr)),
        entry!(0x0056_e1e0, tesobjectrefr_initialize(Ptr) -> Ptr),
        entry!(0x0056_e8a0, tesobjectrefr_initialize_offset(Ptr, f32)),
        entry!(0x0057_3ed0, tesobjectrefr_invoke_argument(Ptr, u8)),
        entry!(0x0057_5770, x_angle(Ptr, f32)),
        entry!(
            0x0057_57a0,
            tes_object_refr_set_angle_on_reference_y(Ptr, f32)
        ),
        entry!(0x0057_6100, tesobjectrefr_get_offset_2(Ptr) -> bool),
        entry!(0x0057_6420, tes_object_refr_get_face_animation_data(Ptr, u32) -> u32),
        entry!(0x0057_6830, tesobjectrefr_query_offset(Ptr, u32) -> u32),
        entry!(0x0057_7ca0, tes_object_refr_debug_display_callback(Ptr)),
        entry!(0x0057_7de0, tesobjectrefr_test_in_order(Ptr) -> bool),
        entry!(0x0057_84b0, tes_object_refr_has_addon_flags(u32) -> bool),
        entry!(0x0057_8920, tesobjectrefr_invoke_slot_2(Ptr, u8)),
        entry!(0x0057_8950, tes_object_refr_add_talking_activator_mobile_object_refr(Ptr) -> u32),
        entry!(0x0057_90b0, tesobjectrefr_query_object_sound_range_min() -> f32),
        entry!(0x0057_90d0, tesobjectrefr_query_object_sound_range_max() -> f32),
        entry!(0x0057_9620, tesobjectrefr_query_cast(u32) -> u32),
        entry!(0x0057_9670, tesobjectrefr_get_offset_3(Ptr) -> bool),
        entry!(0x0057_a740, tesobjectrefr_query_find_record_by_type(Ptr) -> u32),
        entry!(0x0057_a8d0, tesobjectrefr_destruct(Ptr)),
        entry!(0x0057_cb70, ni_t_array_construct(Ptr, u16, u16) -> Ptr),
        entry!(0x0058_61d0, tesworldspace_clear_c_flags(Ptr, bool)),
        entry!(0x0058_6230, tesworldspace_get_mask(Ptr) -> bool),
        entry!(0x0058_6280, tesworldspace_clear_c_flags_2(Ptr, bool)),
        entry!(
            0x0058_63d0,
            tesworldspace_initialize_p_parent_world(Ptr, Ptr)
        ),
        entry!(0x0058_6440, tes_texture_query_parent_for(Ptr) -> Ptr),
        entry!(0x0058_7410, tesworldspace_get_shift(i16, i16) -> u32),
        entry!(0x0058_8030, tes_world_space_remove_persistent_ref(Ptr, Ptr)),
        entry!(0x0058_8070, tes_world_space_create_persistent_cell(Ptr) -> Ptr),
        entry!(0x0058_8120, tesworldspace_invoke_get_persistent_cell(Ptr)),
        entry!(
            0x0058_8270,
            tesworldspace_invoke_get_persistent_cell_2(Ptr, u32)
        ),
        entry!(
            0x0058_84e0,
            tesworldspace_invoke_get_persistent_cell_3(Ptr, Ptr)
        ),
        entry!(
            0x0058_8520,
            tesworldspace_invoke_get_persistent_cell_4(Ptr, Ptr)
        ),
        entry!(0x0058_8c50, tesworldspace_construct(Ptr) -> Ptr),
        entry!(0x005c_1c10, tes_object_refr_set_scale(Ptr, f32)),
        entry!(0x0088_b0c0, tes_test_offset(Ptr) -> bool),
        entry!(0x00ae_78e0, bs_semaphore_signal(Ptr)),
    ]
}
