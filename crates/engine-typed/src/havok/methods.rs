//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

// Typed from 0056e6f0
pub fn bhkrefobject_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_SHAPE: u32 = 0x0103_0bf4;
    const FIELD_10: u32 = 0x10;
    const COUNT_SHAPE: u32 = 0x0126_80f8;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_5120,
        crate::forms::lifecycle::globalfunc_destruct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE_SHAPE);
    e.mem.set_u32(this.addr() + FIELD_10, 0);
    let count = e.mem.u32(COUNT_SHAPE);
    e.mem.set_u32(COUNT_SHAPE, count.wrapping_add(1));
    this
}

// Typed from 00c66210
pub fn bhk_world_reset_step_accumulators(e: &mut Engine) {
    const GLOBAL_WORLD_INTEGER: u32 = 0x0126_77c8;
    const GLOBAL_WORLD_FLOAT: u32 = 0x0126_77c4;
    e.mem.set_u32(GLOBAL_WORLD_INTEGER, 0u32);
    e.mem.set_f32(GLOBAL_WORLD_FLOAT, 0.0f32);
}

// Typed from 00c66250
pub fn bhkworld_set_m_u_flags(e: &mut Engine, collision_object: Ptr, _unused_1: u32) {
    const M_U_FLAGS: u32 = 0xc;
    const MASK: u16 = 0x40;
    let flags = e.mem.u16(collision_object.byte_add(M_U_FLAGS).addr());
    e.mem
        .set_u16(collision_object.byte_add(M_U_FLAGS).addr(), flags | MASK);
}

// Typed from 00c66260
pub fn bhkworld_initialize_step(e: &mut Engine, collision_object: Ptr, request: Ptr) {
    const STEP: u32 = 0xc;
    const M_U_FLAGS: u32 = 0xc;
    const MASK: u16 = 0xfffe;
    let value = e.mem.u32(request.addr().wrapping_add(STEP));
    let flags = e.mem.u16(collision_object.byte_add(M_U_FLAGS).addr());
    if value != 0 {
        e.mem
            .set_u16(collision_object.byte_add(M_U_FLAGS).addr(), flags | 1);
    } else {
        e.mem
            .set_u16(collision_object.byte_add(M_U_FLAGS).addr(), flags & MASK);
    }
}

// Typed from 00c66280
pub fn bhkworld_get_step(e: &mut Engine, collision_object: Ptr, request: Ptr) -> u32 {
    const STEP: u32 = 0x10;
    const STEP_2: u32 = 0xc;
    const SLOT: u32 = 0xb0;
    let flag = u32::from(e.mem.u32(request.addr().wrapping_add(STEP)) != 0);
    let value = e.mem.u32(request.addr().wrapping_add(STEP_2));
    e.vcall(collision_object.addr(), SLOT, &args![value, 0u32, flag])
        .u32()
}

// Typed from 00c662b0
pub fn bhkworld_get_step_2(e: &mut Engine, collision_object: Ptr, request: Ptr) -> u32 {
    const STEP: u32 = 0xc;
    const SLOT: u32 = 0xc0;
    let flag = u32::from(e.mem.u32(request.addr().wrapping_add(STEP)) != 0);
    e.vcall(collision_object.addr(), SLOT, &args![flag]).u32()
}

// Typed from 00c662d0
pub fn bhkworld_invoke_slot(e: &mut Engine, collision_object: Ptr, request: Ptr) {
    const SLOT: u32 = 0x3c;
    const STEP: u32 = 0xc;
    if collision_object.is_null() {
        return;
    }
    let blend = e.vcall(collision_object.addr(), SLOT, &args![]).u32();
    if blend == 0 {
        return;
    }
    if e.mem.u32(request.addr().wrapping_add(STEP)) == 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_1b40,
            crate::havok::blend::fn_00c81b40(e, crate::word_as(blend))
        );
    } else {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_1ae0,
            crate::havok::blend::fn_00c81ae0(e, crate::word_as(blend))
        );
    }
}

// Typed from 00c66420
pub fn hkp_collidable_collidable_filter_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RECORD: u32 = 0x010c_3b80;
    const HEAP_SINGLETON: u32 = 0x011f_6238;
    e.mem.set_u32(this.addr(), RECORD);
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![HEAP_SINGLETON, this]);
    }
    this
}

// Typed from 00c66450
pub fn hkp_ray_collidable_filter_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RECORD: u32 = 0x010c_3b8c;
    const HEAP_SINGLETON: u32 = 0x011f_6238;
    e.mem.set_u32(this.addr(), RECORD);
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![HEAP_SINGLETON, this]);
    }
    this
}

// Typed from 00c66480
pub fn hkp_shape_collection_filter_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RECORD: u32 = 0x010c_3b98;
    const HEAP_SINGLETON: u32 = 0x011f_6238;
    e.mem.set_u32(this.addr(), RECORD);
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![HEAP_SINGLETON, this]);
    }
    this
}

// Typed from 00c664b0
pub fn hkp_ray_shape_collection_filter_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RECORD: u32 = 0x010c_3bac;
    const HEAP_SINGLETON: u32 = 0x011f_6238;
    e.mem.set_u32(this.addr(), RECORD);
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![HEAP_SINGLETON, this]);
    }
    this
}

// Typed from 00c664e0
pub fn hkp_broad_phase_cast_collector_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RECORD: u32 = 0x010c_3bb8;
    const HEAP_SINGLETON: u32 = 0x011f_6238;
    e.mem.set_u32(this.addr(), RECORD);
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![HEAP_SINGLETON, this]);
    }
    this
}

// Typed from 00c66510
pub fn ahkp_world_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const HAVOK_WORLD_VTABLE: u32 = 0x010c_3bc4;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    e.mem.set_u32(this.addr(), HAVOK_WORLD_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_3e50,
        crate::havok::hkpworld_k::destructor(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let router_allocator = e.mem.u32(router + FIELD_10);
        let size = u32::from(e.mem.u16(this.addr() + FIELD_4));
        e.vcall(router_allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00c66600
pub fn bhk_on_startup_callback_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RECORD: u32 = 0x010a_47b8;
    const HEAP_SINGLETON: u32 = 0x011f_6238;
    e.mem.set_u32(this.addr(), RECORD);
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![HEAP_SINGLETON, this]);
    }
    this
}

// Typed from 00c66de0
pub fn bhk_world_link(e: &mut Engine, this: Ptr, linked: u32) {
    const SLOT: u32 = 0x94;
    const FIELD_350: u32 = 0x350;
    const MASK: u32 = 0xff;
    if !this.is_null() {
        let world = e.vcall(this.addr(), SLOT, &args![]).u32();
        if world != 0 {
            e.mem.set_u32(
                world + FIELD_350,
                if (linked & MASK) != 0 { this.addr() } else { 0 },
            );
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c90,
        crate::havok::world_shapes::bhk_ref_object_link(
            e,
            crate::word_as(this),
            crate::word_as(linked)
        );
        words this, linked
    );
}

// Typed from 00c66f90
pub fn bhk_world_has_active_items(e: &mut Engine, this: Ptr) -> bool {
    const SLOT: u32 = 0x94;
    const FIELD_2C: u32 = 0x2c;
    let world = e.vcall(this.addr(), SLOT, &args![]).u32();
    (world != 0) && (e.mem.u32(world + FIELD_2C) != 0)
}

// Typed from 00c66fb0
pub fn bhk_pick_data_get_ni_av_object(e: &mut Engine, this: Ptr) -> Ptr {
    const ROOT_COLLIDABLE: u32 = 0x80;
    let collidable = Ptr::<()>::new(e.mem.u32(this.byte_add(ROOT_COLLIDABLE).addr()));
    if collidable.is_null() {
        Ptr::<()>::NULL
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_fa90,
            crate::havok::world::scene_object_of(e, crate::word_as(collidable))
        ))
        .ptr::<()>()
    }
}

// Typed from 00c67110
pub fn bhkworld_set_sp_world_object(e: &mut Engine, collision_object: Ptr, _unused_1: u32) {
    const SP_WORLD_OBJECT: u32 = 0x10;
    const SLOT: u32 = 0xa0;
    let world_object = Ptr::<()>::new(e.mem.u32(collision_object.byte_add(SP_WORLD_OBJECT).addr()));
    if world_object.is_null() {
        return;
    }
    e.vcall(world_object.addr(), SLOT, &args![]);
}

// Typed from 00c67130
pub fn bhkworld_invoke_sp_world_object(e: &mut Engine, collision_object: Ptr, request: Ptr) {
    const SP_WORLD_OBJECT: u32 = 0x10;
    const STEP: u32 = 0xc;
    let world_object = Ptr::<()>::new(e.mem.u32(collision_object.byte_add(SP_WORLD_OBJECT).addr()));
    if world_object.is_null() {
        return;
    }
    let flag = u32::from(e.mem.u32(request.addr().wrapping_add(STEP)) != 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5d20,
        crate::havok::world_object::set_filter_flag(
            e,
            crate::word_as(world_object),
            crate::word_as(flag)
        )
    );
}

// Typed from 00c67150
pub fn bhkworld_set_sp_world_object_2(e: &mut Engine, collision_object: Ptr, request: Ptr) {
    const SP_WORLD_OBJECT: u32 = 0x10;
    const SLOT: u32 = 0x40;
    const STEP: u32 = 8;
    const STEP_2: u32 = 0xc;
    const STEP_3: u32 = 0x94;
    let world_object = Ptr::<()>::new(e.mem.u32(collision_object.byte_add(SP_WORLD_OBJECT).addr()));
    if world_object.is_null() {
        return;
    }
    let body = e.vcall(world_object.addr(), SLOT, &args![]).u32();
    if body == 0 {
        return;
    }
    let havok_object = e.mem.u32(body.wrapping_add(STEP));
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(request.addr().wrapping_add(STEP_2)));
    e.mem.set_u32(havok_object.wrapping_add(STEP_3), value);
}

// Typed from 00c67180
pub fn bhkworld_set_sp_world_object_3(e: &mut Engine, collision_object: Ptr, request: Ptr) {
    const SP_WORLD_OBJECT: u32 = 0x10;
    const SLOT: u32 = 0x40;
    const STEP: u32 = 8;
    const STEP_2: u32 = 0xc;
    const STEP_3: u32 = 0x90;
    let world_object = Ptr::<()>::new(e.mem.u32(collision_object.byte_add(SP_WORLD_OBJECT).addr()));
    if world_object.is_null() {
        return;
    }
    let body = e.vcall(world_object.addr(), SLOT, &args![]).u32();
    if body == 0 {
        return;
    }
    let havok_object = e.mem.u32(body.wrapping_add(STEP));
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(request.addr().wrapping_add(STEP_2)));
    e.mem.set_u32(havok_object.wrapping_add(STEP_3), value);
}

// Typed from 00c671b0
pub fn bhkworld_invoke_sp_world_object_2(e: &mut Engine, collision_object: Ptr, request: Ptr) {
    const SP_WORLD_OBJECT: u32 = 0x10;
    const SLOT: u32 = 0x40;
    const STEP: u32 = 0xc;
    if collision_object.is_null() {
        return;
    }
    let world_object = Ptr::<()>::new(e.mem.u32(collision_object.byte_add(SP_WORLD_OBJECT).addr()));
    if world_object.is_null() {
        return;
    }
    let body = e.vcall(world_object.addr(), SLOT, &args![]).u32();
    if body == 0 {
        return;
    }
    let flag = u32::from(e.mem.u32(request.addr().wrapping_add(STEP)) != 0);
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_1580, crate::cell_refs::methods::tesobjectrefr_invoke_body_entity(e, crate::word_as(body), crate::word_as(flag)); words body, flag);
}

// Typed from 00c67240
pub fn bhkworld_invoke_sp_world_object_3(e: &mut Engine, collision_object: Ptr, request: Ptr) {
    const SP_WORLD_OBJECT: u32 = 0x10;
    const STEP: u32 = 0xc;
    let world_object = Ptr::<()>::new(e.mem.u32(collision_object.byte_add(SP_WORLD_OBJECT).addr()));
    if world_object.is_null() {
        return;
    }
    let value = e.mem.u32(request.addr().wrapping_add(STEP));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5ce0,
        crate::havok::world_object::set_filter_group(
            e,
            crate::word_as(world_object),
            crate::word_as(value)
        )
    );
}

// Typed from 00c68990
pub fn bhkworld_initialize_sp_world_object(e: &mut Engine, collision_object: Ptr, request: Ptr) {
    const SP_WORLD_OBJECT: u32 = 0x10;
    const SLOT: u32 = 0x40;
    const STEP: u32 = 0x10;
    const STEP_2: u32 = 0xc;
    const MASK: u32 = 0x40;
    const MASK_2: u32 = 0xffff_ffbf;
    let world_object = Ptr::<()>::new(e.mem.u32(collision_object.byte_add(SP_WORLD_OBJECT).addr()));
    if world_object.is_null() {
        return;
    }
    let body = e.vcall(world_object.addr(), SLOT, &args![]).u32();
    if body == 0 {
        return;
    }
    let flags = e.mem.u32(body.wrapping_add(STEP));
    if e.mem.u32(request.addr().wrapping_add(STEP_2)) != 0 {
        e.mem.set_u32(body.wrapping_add(STEP), flags | MASK);
    } else {
        e.mem.set_u32(body.wrapping_add(STEP), flags & MASK_2);
    }
}

// Typed from 00c689c0
pub fn bhkworld_set_sp_world_object_4(e: &mut Engine, collision_object: Ptr, _unused_1: u32) {
    const SP_WORLD_OBJECT: u32 = 0x10;
    const SLOT: u32 = 0x40;
    const STEP: u32 = 8;
    const STEP_2: u32 = 0xe8;
    const LIMIT: u8 = 5;
    const SLOT_2: u32 = 0xe4;
    const ARGUMENT: u32 = 4;
    let world_object = Ptr::<()>::new(e.mem.u32(collision_object.byte_add(SP_WORLD_OBJECT).addr()));
    if world_object.is_null() {
        return;
    }
    let body = e.vcall(world_object.addr(), SLOT, &args![]).u32();
    if body == 0 {
        return;
    }
    let havok_object = e.mem.u32(body.wrapping_add(STEP));
    if (havok_object != 0) && (e.mem.u8(havok_object.wrapping_add(STEP_2)) != LIMIT) {
        return;
    }
    e.vcall(body, SLOT_2, &args![ARGUMENT]);
}

// Typed from 00c6b730
pub fn bhk_ni_collision_object_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
    const SP_WORLD_OBJECT: u32 = 0x10;
    const SLOT: u32 = 0x54;
    let body = Ptr::<()>::new(e.mem.u32(this.byte_add(SP_WORLD_OBJECT).addr()));
    if !body.is_null() {
        e.vcall(body.addr(), SLOT, &args![stream]);
    }
    { let arg0 = this; let arg1 = stream; engine_core::typed_call!(crate::nimain::FAMILY, 0x00a8_1010, crate::nimain::collision_object::register_streamables(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1) }.u8()
}

// Typed from 00c6b760
pub fn bhk_ni_collision_object_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    const SP_WORLD_OBJECT: u32 = 0x10;
    const M_U_FLAGS: u32 = 0xc;
    const SLOT: u32 = 0x5c;
    if !{ let arg0 = this; let arg1 = other; engine_core::typed_call!(crate::nimain::FAMILY, 0x00a8_1060, crate::nimain::collision_object::is_equal(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1) }.bool() {
        return 0;
    }
    let body = Ptr::<()>::new(e.mem.u32(this.byte_add(SP_WORLD_OBJECT).addr()));
    if body.is_null() {
        let both_missing =
            (Ptr::<()>::new(e.mem.u32(other.byte_add(SP_WORLD_OBJECT).addr()))).is_null();
        let same_flags = e.mem.u16(other.byte_add(M_U_FLAGS).addr())
            == e.mem.u16(this.byte_add(M_U_FLAGS).addr());
        u8::from(both_missing && same_flags)
    } else {
        let other_body = Ptr::<()>::new(e.mem.u32(other.byte_add(SP_WORLD_OBJECT).addr()));
        let bodies_equal = e.vcall(body.addr(), SLOT, &args![other_body]).u8();
        let same_flags = e.mem.u16(other.byte_add(M_U_FLAGS).addr())
            == e.mem.u16(this.byte_add(M_U_FLAGS).addr());
        bodies_equal & u8::from(same_flags)
    }
}

// Typed from 00c6c0e0
pub fn bhknicollisionobject_invoke_world_object_set_flag(e: &mut Engine, node: Ptr, flag: u32) {
    const FIELD_1C: u32 = 0x1c;
    const SLOT: u32 = 0x38;
    const FIELD_10: u32 = 0x10;
    let collision = e.mem.u32(node.addr() + FIELD_1C);
    if collision != 0 {
        let as_collision = e.vcall(collision, SLOT, &args![]).u32();
        if as_collision != 0 {
            let body = e.mem.u32(as_collision + FIELD_10);
            if body != 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_5d20,
                    crate::havok::world_object::set_filter_flag(
                        e,
                        crate::word_as(body),
                        crate::word_as(flag)
                    )
                );
            }
        }
    }
}

// Typed from 00c748b0
pub fn initialize_offset(e: &mut Engine, this: u32) {
    const FIELD_194: u32 = 0x194;
    const FIELD_181: u32 = 0x181;
    if e.mem.u32(this + FIELD_194) == 0 {
        e.mem.set_u8(this + FIELD_181, 1);
        e.mem.set_u32(this + FIELD_194, 1);
    }
}

// Typed from 00c74e70
pub fn hka_raycast_interface_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const RECORD: u32 = 0x010c_4b60;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    e.mem.set_u32(this.addr(), RECORD);
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00c761f0
pub fn bhkragdollcontroller_initialize_offset(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const FIELD_E8: u32 = 0xe8;
    const LIMIT: u8 = 5;
    const LIMIT_2: u8 = 4;
    let kind = e.mem.u8(this.addr() + FIELD_E8);
    e.mem
        .set_u8(out.addr(), u8::from((kind == LIMIT) || (kind == LIMIT_2)));
    out
}

// Typed from 00c76320
pub fn bhkragdollcontroller_get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_48: u32 = 0x48;
    const FIELD_8: u32 = 8;
    const FIELD_350: u32 = 0x350;
    let list = e.mem.u32(this.addr() + FIELD_48);
    if list == 0 {
        return 0;
    }
    let entries = e.mem.u32(list + FIELD_8);
    let first = e.mem.u32(entries);
    if first == 0 {
        return 0;
    }
    let inner = e.mem.u32(first + FIELD_8);
    if inner == 0 {
        return 0;
    }
    e.mem.u32(inner + FIELD_350)
}

// Typed from 00c7a8b0
pub fn bhk_ragdoll_share_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x20;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_6240,
        crate::havok::world_shapes::bhk_ragdoll_share_data_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00c7be90
pub fn bhkragdollcontroller_allocate(e: &mut Engine) -> u32 {
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    const ARGUMENT: u32 = 0xc;
    const FIELD_8: u32 = 8;
    let block = e.call(0x00aa_3e40, &args![MEMORY_MANAGER, ARGUMENT]).u32();
    if block != 0 {
        e.mem.set_u32(block + FIELD_8, 0);
    }
    block
}

// Typed from 00c7f970
pub fn bhkutilfunctions_update_copy_elements(
    e: &mut Engine,
    this: Ptr,
    new_capacity: u32,
    count: u32,
) {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SLOT_2: u32 = 0xc;
    const SLOT_3: u32 = 8;
    let me = this.addr();
    let data = e.mem.u32(me + FIELD_4);
    if data == 0 {
        let block = e.vcall(me, SLOT, &args![new_capacity]).u32();
        e.mem.set_u32(me + FIELD_C, new_capacity);
        e.mem.set_u32(me + FIELD_4, block);
        return;
    }
    if count == e.mem.u32(me + FIELD_C) {
        let block = e.vcall(me, SLOT_2, &args![data, new_capacity]).u32();
        e.mem.set_u32(me + FIELD_4, block);
        return;
    }
    let block = e.vcall(me, SLOT, &args![new_capacity]).u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c7_f900,
        crate::dispatch::unplaced_b_g4_b::fn_00c7f900(e, block, data, count)
    );
    let old = e.mem.u32(me + FIELD_4);
    e.vcall(me, SLOT_3, &args![old]);
    e.mem.set_u32(me + FIELD_4, block);
}

// Typed from 00c7f9e0
pub fn bhkutilfunctions_construct(e: &mut Engine, this: Ptr, cinfo: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    const VTABLE_CONSTRAINT: u32 = 0x0108_febc;
    const COUNT_CONSTRAINT: u32 = 0x0126_8188;
    const VTABLE_STIFF_SPRING: u32 = 0x010c_52bc;
    const FIELD_4: u32 = 4;
    const COUNT_STIFF_SPRING: u32 = 0x0126_85f4;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(me + FIELD_C, 0);
    e.mem.set_u32(me, VTABLE_CONSTRAINT);
    let count = e.mem.u32(COUNT_CONSTRAINT);
    e.mem.set_u32(COUNT_CONSTRAINT, count.wrapping_add(1));
    e.mem.set_u32(me, VTABLE_STIFF_SPRING);
    let field = if cinfo == 0 { 0u32 } else { cinfo + FIELD_4 };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9dd0,
        crate::havok::bhk_constraint::bhk_constraint_init(
            e,
            crate::word_as(this),
            crate::word_as(field)
        )
    );
    let count = e.mem.u32(COUNT_STIFF_SPRING);
    e.mem.set_u32(COUNT_STIFF_SPRING, count.wrapping_add(1));
    me
}

// Typed from 00c7fa70
pub fn bhk_stiff_spring_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_58c0,
        crate::havok::lifecycle::bhk_stiff_spring_constraint_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this.addr()
}

// Typed from 00c80240
pub fn do_thread_shutdown(e: &mut Engine, slot: Ptr) {
    const THREAD_SECTION: u32 = 0x0126_7e48;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x5000;
    const FIELD_8: u32 = 8;
    const SLOT_2: u32 = 0x10;
    let me = slot.addr();
    let router = e.mem.u32(me);
    if router == 0 {
        return;
    }
    e.call(0x00fd_f05c, &args![THREAD_SECTION]);
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.mem.u32(me + FIELD_4);
    e.vcall(allocator, SLOT, &args![block, ARGUMENT]);
    e.mem.set_u32(me + FIELD_4, 0);
    if e.call(0x00fd_f1d0, &args![]).u32() == e.mem.u32(me + FIELD_8) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_b990,
            crate::havok::methods::hk_base_system_quit_thread(e)
        );
    }
    let system = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_bfc0,
        crate::havok::fields::hk_memory_system_get_instance(e)
    );
    e.vcall(system, SLOT_2, &args![router, 1u32]);
    e.mem.set_u32(router + FIELD_4, 0);
    e.mem.set_u32(router, 0);
    e.mem.set_u32(router + FIELD_8, 0);
    e.mem.set_u32(me, 0);
    e.call(0x00fd_f100, &args![THREAD_SECTION]);
}

// Typed from 00c84dc0
pub fn bhk_shape_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const FIELD_10: u32 = 0x10;
    const MATERIAL_MASK: u32 = 0x1f;
    let equal = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ba_87d0,
        crate::dispatch::forward::forward_34(e, crate::word_as(this), crate::word_as(other))
    );
    if !equal {
        return false;
    }
    let difference = (e.mem.u32(other.addr() + FIELD_10)) ^ (e.mem.u32(this.addr() + FIELD_10));
    (difference & MATERIAL_MASK) == 0
}

// Typed from 00c84df0
pub fn bhk_shape_copy_members(e: &mut Engine, this: Ptr, clone: Ptr, process: Ptr) {
    const FIELD_10: u32 = 0x10;
    const MATERIAL_MASK: u32 = 0x1f;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_7600, crate::havok::rigid_body_serialization::bhkserializable_object::bhk_serializable_copy_members(e,crate::word_as(this),crate::word_as(clone),crate::word_as(process)));
    let material = (e.mem.u32(this.addr() + FIELD_10)) & MATERIAL_MASK;
    e.mem.set_u32(clone.addr() + FIELD_10, material);
}

// Typed from 00c84e50
pub fn bhk_shape_link(e: &mut Engine, this: Ptr, flag: u32) {
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0xff;
    if this.addr() != 0 {
        let object = e.mem.u32(this.addr() + FIELD_8);
        if object != 0 {
            let owner = if (flag & MASK) != 0 {
                this.addr()
            } else {
                0u32
            };
            e.mem.set_u32(object + FIELD_8, owner);
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c90,
        crate::havok::world_shapes::bhk_ref_object_link(
            e,
            crate::word_as(this),
            crate::word_as(flag)
        );
        words this, flag
    );
}

// Typed from 00c84e80
pub fn bhk_shape_calc_mass(e: &mut Engine, this: Ptr, properties: Ptr) -> bool {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    if this.addr() == 0 {
        return true;
    }
    let object = e.mem.u32(this.addr() + FIELD_8);
    if object == 0 {
        return true;
    }
    let volume = engine_core::x87::x87_quiet(e.mem.f32(properties.addr() + FIELD_4));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_0690,
        crate::havok::mesh_geometry::hkp_inertia_tensor_computer_compute_shape_volume_mass_properties(
            e, Ptr::new(object), volume, properties));
    false
}

// Typed from 00c84f10
pub fn bhkshape_get_slot(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const SLOT: u32 = 0xcc;
    const SLOT_2: u32 = 0xe0;
    const FIELD_10: u32 = 0x10;
    const MASK: u32 = 0x1f;
    if index != (-1) {
        let object = e.vcall(this.addr(), SLOT, &args![]).u32();
        if object != 0 {
            return e.vcall(object, SLOT_2, &args![index]).u32();
        }
    }
    (e.mem.u32(this.addr() + FIELD_10)) & MASK
}

// Typed from 00c855f0
pub fn invoke_sort_range(e: &mut Engine, this: Ptr) {
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const MASK: u32 = 0xffff_ff00;
    let base = this.addr();
    let count = e.mem.i32(base + FIELD_14);
    if count > 1 {
        let data = e.mem.u32(base + FIELD_10);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00c8_52c0,
            crate::dispatch::unplaced_b_g4_b::fn_00c852c0(
                e,
                data,
                0i32,
                count.wrapping_sub(1),
                base & MASK
            )
        );
    }
}

// Typed from 00c85690
pub fn hk_memory_router_easy_alloc(e: &mut Engine, router: u32, size: u32) -> u32 {
    const SLOT: u32 = 4;
    const STEP: u32 = 0x10;
    const STEP_2: u32 = 4;
    let block = e.vcall(router, SLOT, &args![size.wrapping_add(STEP)]).u32();
    e.mem.set_u32(block.wrapping_add(STEP_2), size);
    e.mem.set_u32(block, router);
    block.wrapping_add(STEP)
}

// Typed from 00c86480
pub fn hkp_motion_set_mass_inv(e: &mut Engine, this: Ptr, inverse_mass: u32) {
    const FIELD_CC: u32 = 0xcc;
    e.mem.set_u32(
        this.addr() + FIELD_CC,
        engine_core::x87::x87_quiet_bits(inverse_mass),
    );
}

// Typed from 00c86490
pub fn hkp_motion_approx_transform_at(e: &mut Engine, this: Ptr, time: u32, transform: u32) {
    const FIELD_50: u32 = 0x50;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_22d0, crate::havok::strings_and_transforms::hkswepttransform_vector::hk_swept_transform_approx_transform_at(e,crate::word_as(this.addr() + FIELD_50),crate::word_as(engine_core::x87::x87_quiet_bits(time)),crate::word_as(transform)));
}

// Typed from 00c87650
pub fn bhk_serializable_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    const SLOT: u32 = 0xac;
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d610, crate::nimain::object::load_binary(e, crate::word_as(this), crate::word_as(stream)); registers this, stream);
    e.vcall(this.addr(), SLOT, &args![stream]);
}

// Typed from 00c87670
pub fn bhk_serializable_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    const P_INFO: u32 = 0xc;
    const SLOT: u32 = 0xb0;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, crate::word_as(this), crate::word_as(stream))
    );
    let cinfo = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_INFO).addr()))).addr();
    if cinfo != 0 {
        e.vcall(this.addr(), SLOT, &args![cinfo]);
    }
}

// Typed from 00c876a0
pub fn bhk_serializable_kill(e: &mut Engine, this: Ptr) {
    const PHK_OBJECT: u32 = 8;
    const SLOT: u32 = 0x8c;
    const SLOT_2: u32 = 0xa4;
    if ((Ptr::<()>::new(e.mem.u32(this.byte_add(PHK_OBJECT).addr()))).addr()) != 0 {
        e.vcall(this.addr(), SLOT, &args![0u32]);
    }
    e.vcall(this.addr(), SLOT_2, &args![1u32]);
}

// Typed from 00c87760
pub fn bhk_serializable_seth_k_object(e: &mut Engine, this: Ptr, hk: u32) {
    const PHK_OBJECT: u32 = 8;
    const SLOT: u32 = 0x94;
    const FIELD_350: u32 = 0x350;
    const SLOT_2: u32 = 0xa0;
    let current = if this.addr() != 0 {
        (Ptr::<()>::new(e.mem.u32(this.byte_add(PHK_OBJECT).addr()))).addr()
    } else {
        0u32
    };
    if hk == current {
        return;
    }
    if current != 0 {
        let world = e.vcall(this.addr(), SLOT, &args![]).u32();
        if (world != 0) && (e.mem.u32(world + FIELD_350) != 0) {
            e.vcall(this.addr(), SLOT_2, &args![]);
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c50,
        crate::havok::methods::bhk_ref_object_set_hk_object(
            e,
            crate::word_as(this),
            crate::word_as(hk)
        )
    );
}

// Typed from 00c87c50
pub fn bhk_ref_object_set_hk_object(e: &mut Engine, this: Ptr, object: u32) {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x90;
    if (e.mem.u32(this.addr() + FIELD_8)) == object {
        return;
    }
    e.vcall(this.addr(), SLOT, &args![0u32]);
    e.mem.set_u32(this.addr() + FIELD_8, object);
    e.vcall(this.addr(), SLOT, &args![1u32]);
}

// Typed from 00c87dc0
pub fn bhk_ref_object_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT: u32 = 0xc;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7d20,
        crate::havok::world_shapes::bhk_ref_object_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00c88380
pub fn weaponobject_construct(e: &mut Engine, this: u32, info: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    const BASE_VTABLE: u32 = 0x0108_febc;
    const INSTANCE_COUNT_BASE: u32 = 0x0126_8188;
    const CONSTRAINT_VTABLE: u32 = 0x010c_5ce4;
    const FIELD_4: u32 = 4;
    const INSTANCE_COUNT_CLASS: u32 = 0x0126_8318;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this + FIELD_C, 0);
    e.mem.set_u32(this, BASE_VTABLE);
    let count = e.mem.u32(INSTANCE_COUNT_BASE);
    e.mem.set_u32(INSTANCE_COUNT_BASE, count.wrapping_add(1));
    e.mem.set_u32(this, CONSTRAINT_VTABLE);
    let data = if info != 0 { info + FIELD_4 } else { 0u32 };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9dd0,
        crate::havok::bhk_constraint::bhk_constraint_init(
            e,
            crate::word_as(this),
            crate::word_as(data)
        )
    );
    let count = e.mem.u32(INSTANCE_COUNT_CLASS);
    e.mem.set_u32(INSTANCE_COUNT_CLASS, count.wrapping_add(1));
    this
}

// Typed from 00c88410
pub fn bhk_limited_hinge_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_a140,
        crate::havok::lifecycle::bhk_limited_hinge_constraint_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00c88a20
pub fn weapon_object_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT: u32 = 0x2c;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_8930,
        crate::havok::operations::weapon_object_destructor(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00c8a7e0
pub fn bhk_binary_action_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a720,
        crate::havok::actions::bhk_binary_action_destructor(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00c8ccc0
pub fn bhk_rigid_body_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const I_FLAGS: u32 = 0x10;
    if !(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5800,
        crate::havok::world_object::is_equal(e, crate::word_as(this), crate::word_as(other))
    ) != 0)
    {
        return false;
    }
    e.mem.u32(this.byte_add(I_FLAGS).addr()) == e.mem.u32(other.byte_add(I_FLAGS).addr())
}

// Typed from 00c8cce0
pub fn bhkrigidbody_get_limit(e: &mut Engine, value: Ptr) -> bool {
    const LIMIT: i32 = 4;
    const LIMIT_2: i32 = 6;
    let motion = e.mem.i32(value.addr());
    (motion > 0) && ((motion < LIMIT) || (motion == LIMIT_2))
}

// Typed from 00c903e0
pub fn hkreferencedobject_update_in_order(e: &mut Engine) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x30;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x30;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_0830,
        crate::havok::lifecycle::destruct_2(e, crate::word_as(block))
    )
    .addr()
}

// Typed from 00c90410
pub fn set_lock_mode(e: &mut Engine, mode: u32) {
    const LOCK_RECORD: u32 = 0x0126_81d4;
    const FIELD_8: u32 = 8;
    let lock = e.mem.u32(LOCK_RECORD);
    e.mem.set_u32(lock + FIELD_8, mode);
}

// Typed from 00c90880
pub fn delete_critical_section_destruct(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_18: u32 = 0x18;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let base = this.addr();
    e.call(0x00fd_f058, &args![base + FIELD_18]);
    e.mem.set_u32(base, BASE_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let size = u32::from(e.mem.u16(base + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00c995f0
pub fn hkdebugdisplay_update_enter_critical_section(e: &mut Engine, this: Ptr) {
    const LOCK: u32 = 0x14;
    const HANDLER_COUNT: u32 = 0xc;
    let lock = (Ptr::<()>::new(e.mem.u32(this.byte_add(LOCK).addr()))).addr();
    e.call(0x00fd_f05c, &args![lock]);
    let lock = (Ptr::<()>::new(e.mem.u32(this.byte_add(LOCK).addr()))).addr();
    e.mem.set_i32(this.byte_add(HANDLER_COUNT).addr(), 0);
    e.call(0x00fd_f100, &args![lock]);
}

// Typed from 00c99eb0
pub fn hk_debug_display_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const DEBUG_DISPLAY_VTABLE: u32 = 0x010c_69cc;
    const HANDLERS: u32 = 8;
    const HANDLER_COUNT: u32 = 0xc;
    const HANDLER_CAPACITY: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x18;
    const ARGUMENT_2: u32 = 0x3e8;
    const LOCK: u32 = 0x14;
    e.mem.set_u16(this.addr() + FIELD_6, 1);
    e.mem.set_u32(this.addr(), DEBUG_DISPLAY_VTABLE);
    e.mem
        .set_u32(this.byte_add(HANDLERS).addr(), (Ptr::<()>::new(0)).addr());
    e.mem.set_i32(this.byte_add(HANDLER_COUNT).addr(), 0);
    e.mem
        .set_u32(this.byte_add(HANDLER_CAPACITY).addr(), RECORD);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    let lock = if block != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_6da0,
            crate::havok::lifecycle::hk_critical_section_hk_critical_section(
                e,
                crate::word_as(block),
                crate::word_as(ARGUMENT_2)
            )
        )
        .addr()
    } else {
        0u32
    };
    e.mem
        .set_u32(this.byte_add(LOCK).addr(), (Ptr::<()>::new(lock)).addr());
    this
}

// Typed from 00c99f10
pub fn hk_debug_display_destructor(e: &mut Engine, this: Ptr) {
    const LOCK: u32 = 0x14;
    const DEBUG_DISPLAY_VTABLE: u32 = 0x010c_69cc;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x18;
    const HANDLER_CAPACITY: u32 = 0x10;
    const HANDLER_COUNT: u32 = 0xc;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const HANDLERS: u32 = 8;
    const SLOT_2: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let lock = (Ptr::<()>::new(e.mem.u32(this.byte_add(LOCK).addr()))).addr();
    e.mem.set_u32(this.addr(), DEBUG_DISPLAY_VTABLE);
    if lock != 0 {
        e.call(0x00fd_f058, &args![lock]);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![lock, ARGUMENT]);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(this.byte_add(HANDLER_CAPACITY).addr());
    e.mem.set_i32(this.byte_add(HANDLER_COUNT).addr(), 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let bytes = (capacity & MASK).wrapping_mul(STRIDE);
        let data = (Ptr::<()>::new(e.mem.u32(this.byte_add(HANDLERS).addr()))).addr();
        e.vcall(allocator, SLOT_2, &args![data, bytes]);
    }
    e.mem
        .set_u32(this.byte_add(HANDLERS).addr(), (Ptr::<()>::new(0)).addr());
    e.mem
        .set_u32(this.byte_add(HANDLER_CAPACITY).addr(), RECORD);
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00c99f80
pub fn hkdebugdisplay_update_in_order(e: &mut Engine) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x18;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x18;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_9eb0,
        crate::havok::methods::hk_debug_display_constructor(e, crate::word_as(block))
    )
    .addr()
}

// Typed from 00c9a5e0
pub fn bhk_entity_listener_entity_removed_callback(e: &mut Engine, this: Ptr, event: u32) {
    const SLOT: u32 = 0x24;
    let entity = e.vcall(this.addr(), SLOT, &args![event]).u32();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_a520,
        crate::havok::world_shapes::bhk_entity_listener_remove_entity(
            e,
            crate::word_as(this),
            crate::word_as(entity)
        )
    );
}

// Typed from 00c9ae80
pub fn bhkextradata_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    const RECORD: u32 = 0x010c_6b04;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    let data = e.mem.u32(this.addr() + FIELD_4);
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(data))
    );
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00c9c380
pub fn hkpentity_get_offset(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD_B0: u32 = 0xb0;
    const ENTITY_SLAVES_SIZE: u32 = 0xb8;
    let masters = i32::from(e.mem.u16(this.addr() + FIELD_B0));
    masters.wrapping_add(e.mem.i32(this.addr() + ENTITY_SLAVES_SIZE))
}

// Typed from 00c9cce0
pub fn hkp_entity_construct(e: &mut Engine, this: Ptr, info: u32) -> Ptr {
    const ENTITY_VTABLE: u32 = 0x010c_6f7c;
    const ENTITY_DEFAULT_RESTITUTION: u32 = 0x0101_6248;
    const FIELD_90: u32 = 0x90;
    const ENTITY_DEFAULT_FRICTION: u32 = 0x0102_31a8;
    const FIELD_94: u32 = 0x94;
    const FIELD_AC: u32 = 0xac;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_B2: u32 = 0xb2;
    const VALUE: u16 = 0x8000;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_B8: u32 = 0xb8;
    const FIELD_BC: u32 = 0xbc;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_C8: u32 = 0xc8;
    const FIELD_C0: u32 = 0xc0;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_D8: u32 = 0xd8;
    const FIELD_DE: u32 = 0xde;
    const VALUE_2: u8 = 3;
    const FIELD_DF: u32 = 0xdf;
    const FIELD_DC: u32 = 0xdc;
    const FIELD_1F8: u32 = 0x1f8;
    const FIELD_E0: u32 = 0xe0;
    const MAX_SIZE_MOTION_VTABLE: u32 = 0x010c_6c64;
    const FIELD_200: u32 = 0x200;
    const FIELD_204: u32 = 0x204;
    const FIELD_206: u32 = 0x206;
    const FIELD_208: u32 = 0x208;
    const FIELD_20C: u32 = 0x20c;
    const FIELD_20E: u32 = 0x20e;
    const FIELD_210: u32 = 0x210;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_CC: u32 = 0xcc;
    const ENTITY_EXTENDED_LISTENERS: u32 = 0x214;
    const FIELD_98: u32 = 0x98;
    const FIELD_A4: u32 = 0xa4;
    const FIELD_D1: u32 = 0xd1;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_A8: u32 = 0xa8;
    const FIELD_D4: u32 = 0xd4;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2ce0,
        crate::havok::methods::hkp_world_object_construct(
            e,
            crate::word_as(me),
            crate::word_as(info),
            1u32
        )
    );
    e.mem.set_u32(me, ENTITY_VTABLE);
    let restitution = engine_core::x87::x87_quiet(e.mem.f32(ENTITY_DEFAULT_RESTITUTION));
    e.mem.set_f32(me + FIELD_90, restitution);
    let friction = engine_core::x87::x87_quiet(e.mem.f32(ENTITY_DEFAULT_FRICTION));
    e.mem.set_f32(me + FIELD_94, friction);
    e.mem.set_u32(me + FIELD_AC, 0);
    e.mem.set_u16(me + FIELD_B0, 0);
    e.mem.set_u16(me + FIELD_B2, VALUE);
    e.mem.set_u32(me + FIELD_B4, 0);
    e.mem.set_u32(me + FIELD_B8, 0);
    e.mem.set_u32(me + FIELD_BC, RECORD);
    e.mem.set_u32(me + FIELD_C8, RECORD);
    e.mem.set_u32(me + FIELD_C0, 0);
    e.mem.set_u32(me + FIELD_C4, 0);
    e.mem.set_u32(me + FIELD_D8, 0);
    e.mem.set_u8(me + FIELD_DE, VALUE_2);
    e.mem.set_u8(me + FIELD_DF, 1);
    e.mem.set_u16(me + FIELD_DC, 0);
    e.mem.set_u32(me + FIELD_1F8, 0);
    e.mem.set_u32(me + FIELD_E0, MAX_SIZE_MOTION_VTABLE);
    e.mem.set_u32(me + FIELD_200, 0);
    e.mem.set_u16(me + FIELD_204, 0);
    e.mem.set_u16(me + FIELD_206, VALUE);
    e.mem.set_u32(me + FIELD_208, 0);
    e.mem.set_u16(me + FIELD_20C, 0);
    e.mem.set_u16(me + FIELD_20E, VALUE);
    e.mem.set_u32(me + FIELD_210, 0);
    e.mem.set_f32(me + FIELD_9C, 1.0);
    e.mem.set_u32(me + FIELD_CC, 0);
    e.mem.set_u32(me + ENTITY_EXTENDED_LISTENERS, 0);
    e.mem.set_u32(me + FIELD_98, 0);
    e.mem.set_u32(me + FIELD_A4, 0);
    e.mem.set_u8(me + FIELD_D1, 0);
    e.mem.set_u32(me + FIELD_A0, 0);
    e.mem.set_u16(me + FIELD_A8, u16::MAX);
    e.mem.set_u32(me + FIELD_D4, u32::MAX);
    this
}

// Typed from 00c9d4c0
pub fn bhk_entity_kill(e: &mut Engine, this: Ptr) -> u32 {
    const PHK_OBJECT: u32 = 8;
    const FIELD_210: u32 = 0x210;
    let entity = (Ptr::<()>::new(e.mem.u32(this.byte_add(PHK_OBJECT).addr()))).addr();
    if entity != 0 {
        let frame = e.mem.u32(entity + FIELD_210);
        if frame != 0 {
            e.call(0x00c9_05b0, &args![frame]);
        }
        e.mem.set_u32(entity + FIELD_210, 0);
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_76a0, crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this)); registers this).u32()
}

// Typed from 00c9d590
pub fn bhk_entity_remove(e: &mut Engine, this: Ptr) -> u8 {
    const SLOT: u32 = 0x94;
    const FIELD_350: u32 = 0x350;
    const PHK_OBJECT: u32 = 8;
    let world_object = e.vcall(this.addr(), SLOT, &args![]).u32();
    let world = if world_object != 0 {
        e.mem.u32(world_object + FIELD_350)
    } else {
        0u32
    };
    if world != 0 {
        let entity = Ptr::<()>::new(e.mem.u32(this.byte_add(PHK_OBJECT).addr()));
        u8::from(engine_core::typed_call!(
            super::FAMILY,
            0x00c6_8bf0,
            super::world_queries::bhk_world_remove(e, crate::word_as(world), entity)
        ))
    } else {
        0
    }
}

// Typed from 00c9d5d0
pub fn bhk_entity_update_c_filter(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x98;
    const PHK_OBJECT: u32 = 8;
    let world = e.vcall(this.addr(), SLOT, &args![]).u32();
    if world != 0 {
        let entity = Ptr::<()>::new(e.mem.u32(this.byte_add(PHK_OBJECT).addr()));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_46e0,
            crate::havok::hkpworld_k::update_collision_filter_on_entity(
                e,
                crate::word_as(world),
                crate::word_as(entity),
                crate::word_as(0u32),
                1u32
            )
        );
    }
}

// Typed from 00c9d600
pub fn bhkentity_invoke_entity_deactivate(e: &mut Engine, this: Ptr) {
    const PHK_OBJECT: u32 = 8;
    if this.addr() != 0 {
        let entity = Ptr::<()>::new(e.mem.u32(this.byte_add(PHK_OBJECT).addr()));
        if entity.addr() != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_c240,
                crate::havok::entity_lifecycle::hkpentity_sdk::hkp_entity_deactivate(
                    e,
                    crate::word_as(entity)
                )
            );
        }
    }
}

// Typed from 00c9d620
pub fn bhk_entity_destruct(e: &mut Engine, this: Ptr) {
    const ENTITY_VTABLE: u32 = 0x0103_02bc;
    const PHK_OBJECT: u32 = 8;
    const FIELD_210: u32 = 0x210;
    const ENTITY_COUNT: u32 = 0x0126_81fc;
    e.mem.set_u32(this.addr(), ENTITY_VTABLE);
    let entity = (Ptr::<()>::new(e.mem.u32(this.byte_add(PHK_OBJECT).addr()))).addr();
    if entity != 0 {
        let frame = e.mem.u32(entity + FIELD_210);
        if frame != 0 {
            e.call(0x00c9_05b0, &args![frame]);
        }
        e.mem.set_u32(entity + FIELD_210, 0);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(ENTITY_COUNT);
    e.mem.set_u32(ENTITY_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5790,
        crate::havok::world_object::destruct(e, crate::word_as(this))
    );
}

// Typed from 00c9d890
pub fn hkp_shape_container_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    const BASE_VTABLE: u32 = 0x010c_6fb0;
    e.mem.set_u32(this, BASE_VTABLE);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00c9e340
pub fn hkp_convex_transform_shape_base_ctor(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: f32,
    child: Ptr,
    add_reference: u32,
) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const TRANSFORM_SHAPE_VTABLE: u32 = 0x010c_710c;
    const FIELD_14: u32 = 0x14;
    const SINGLE_SHAPE_CONTAINER_VTABLE: u32 = 0x010c_6fd0;
    const FIELD_18: u32 = 0x18;
    let base = this.addr();
    e.mem.set_u32(
        base + FIELD_10,
        engine_core::x87::x87_quiet(second).to_bits(),
    );
    e.mem.set_u32(base + FIELD_C, first);
    e.mem.set_u16(base + FIELD_6, 1);
    e.mem.set_u32(base + FIELD_8, 0);
    e.mem.set_u32(base, TRANSFORM_SHAPE_VTABLE);
    e.mem
        .set_u32(base + FIELD_14, SINGLE_SHAPE_CONTAINER_VTABLE);
    e.mem.set_u32(base + FIELD_18, child.addr());
    if add_reference == 1 {
        e.call(0x00c9_0510, &args![child]);
    }
    this
}

// Typed from 00c9ea90
pub fn hkpshapephantom_construct(e: &mut Engine, this: Ptr, argument: u32) -> Ptr {
    const ARGUMENT: u32 = 2;
    const RECORD: u32 = 0x010c_7214;
    const FIELD_8C: u32 = 0x8c;
    const FIELD_90: u32 = 0x90;
    const FIELD_94: u32 = 0x94;
    const RECORD_2: u32 = 0x8000_0000;
    const FIELD_98: u32 = 0x98;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_20: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2ce0,
        crate::havok::methods::hkp_world_object_construct(
            e,
            crate::word_as(this),
            crate::word_as(argument),
            crate::word_as(ARGUMENT)
        )
    );
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_8C, 0);
    e.mem.set_u32(base + FIELD_90, 0);
    e.mem.set_u32(base + FIELD_94, RECORD_2);
    e.mem.set_u32(base + FIELD_98, 0);
    e.mem.set_u32(base + FIELD_9C, 0);
    e.mem.set_u32(base + FIELD_A0, RECORD_2);
    e.mem.set_u8(
        base + FIELD_20,
        (base.to_le_bytes()[0]).wrapping_sub((base + FIELD_10).to_le_bytes()[0]),
    );
    this
}

// Typed from 00c9ef30
pub fn bhksimpleshapephantom_construct(e: &mut Engine) -> Ptr {
    const ARGUMENT: u32 = 0x18;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if block == 0 {
        return Ptr::<()>::new(0);
    }
    Ptr::<()>::new(
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_d190,
            crate::havok::character_controller::fn_00c6d190(e, crate::word_as(block))
        )
        .addr(),
    )
}

// Typed from 00c9f420
pub fn bhk_phantom_remove(e: &mut Engine, this: Ptr) -> u8 {
    const SLOT: u32 = 0x94;
    const FIELD_350: u32 = 0x350;
    const PHK_OBJECT: u32 = 8;
    let world_object = e.vcall(this.addr(), SLOT, &args![]).u32();
    let world = if world_object != 0 {
        e.mem.u32(world_object + FIELD_350)
    } else {
        0u32
    };
    if world != 0 {
        let phantom = Ptr::<()>::new(e.mem.u32(this.byte_add(PHK_OBJECT).addr()));
        u8::from(engine_core::typed_call!(
            super::FAMILY,
            0x00c6_8cb0,
            super::world_queries::bhk_world_remove_ov2(e, crate::word_as(world), phantom)
        ))
    } else {
        0
    }
}

// Typed from 00c9f460
pub fn bhk_phantom_update_c_filter(e: &mut Engine, this: Ptr) {
    const SLOT: u32 = 0x98;
    const PHK_OBJECT: u32 = 8;
    let world = e.vcall(this.addr(), SLOT, &args![]).u32();
    if world != 0 {
        let phantom = Ptr::<()>::new(e.mem.u32(this.byte_add(PHK_OBJECT).addr()));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_44a0,
            crate::havok::hkpworld_f::update_collision_filter_on_phantom(
                e,
                crate::word_as(world),
                crate::word_as(phantom),
                1u32
            )
        );
    }
}

// Typed from 00ca06d0
pub fn bhksphereshape_construct(e: &mut Engine) -> Ptr {
    const ARGUMENT: u32 = 0x14;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if block == 0 {
        return Ptr::<()>::new(0);
    }
    Ptr::<()>::new(
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0094_dbb0,
            crate::ai::methods::playercharacter_construct_2(e, crate::word_as(block))
        )
        .addr(),
    )
}

// Typed from 00ca0ca0
pub fn hka_ragdoll_raycast_interface_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const RAYCAST_INTERFACE_VTABLE: u32 = 0x010c_7304;
    const HEAP_SINGLETON: u32 = 0x011f_6238;
    e.mem.set_u32(this.addr(), RAYCAST_INTERFACE_VTABLE);
    if (flags & 1) != 0 {
        e.call(0x00aa_4060, &args![HEAP_SINGLETON, this]);
    }
    this
}

// Typed from 00ca3980
pub fn hk_packed_ni_tri_strips_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x30;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_3570,
        crate::havok::world_shapes::hkpackednitristripsshape_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00ca5310
pub fn bhkpackednitristripsshape_get_offset(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_8: u32 = 8;
    const FIELD_90: u32 = 0x90;
    if !this.is_null() {
        let havok = e.mem.u32(this.addr() + FIELD_8);
        if havok != 0 {
            return engine_core::x87::x87_quiet(e.mem.f32(havok + FIELD_90));
        }
    }
    1.0
}

// Typed from 00ca5340
pub fn bhk_packed_ni_tri_strips_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x14;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_5290,
        crate::havok::lifecycle::bhk_packed_ni_tri_strips_shape_destructor(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00ca6620
pub fn bhknitristripsshape_get_offset(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_8: u32 = 8;
    const FIELD_80: u32 = 0x80;
    if !this.is_null() {
        let havok = e.mem.u32(this.addr() + FIELD_8);
        if havok != 0 {
            return engine_core::x87::x87_quiet(e.mem.f32(havok + FIELD_80));
        }
    }
    1.0
}

// Typed from 00ca6650
pub fn bhk_ni_tri_strips_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x14;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_6590,
        crate::havok::lifecycle::bhk_ni_tri_strips_shape_destructor(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00ca98e0
pub fn bhkmalleableconstraint_read_global_max_linear_impulse(e: &mut Engine) -> f32 {
    const MAX_LINEAR_IMPULSE: u32 = 0x0104_da48;
    f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(MAX_LINEAR_IMPULSE),
    ))
}

// Typed from 00ca9920
pub fn bhk_malleable_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_9860,
        crate::havok::lifecycle::bhk_malleable_constraint_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00ca9aa0
pub fn ahkp_malleable_constraint_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const VTABLE_DATA: u32 = 0x010c_82a4;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const DEFAULT_STRENGTH: u32 = 0x0101_3ea4;
    const FIELD_1C: u32 = 0x1c;
    let me = this.addr();
    e.mem.set_u16(me + FIELD_6, 1);
    e.mem.set_u32(me + FIELD_8, 0);
    e.mem.set_u32(me, VTABLE_DATA);
    e.mem.set_u16(me + FIELD_10, 1);
    e.mem.set_u32(me + FIELD_C, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_1ce0,
        crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
            e,
            crate::word_as(me + FIELD_10),
            crate::word_as(me)
        )
    );
    let strength = engine_core::x87::x87_quiet_bits(e.mem.u32(DEFAULT_STRENGTH));
    e.mem.set_u32(me + FIELD_1C, strength);
    this
}

// Typed from 00ca9e50
pub fn hk_malleable_constraint_cinfo_set_wrapped_constraint_data(
    e: &mut Engine,
    this: Ptr,
    child: u32,
) {
    const FIELD_4: u32 = 4;
    let data = e.mem.u32(this.addr() + FIELD_4);
    if data != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_9b40,
            crate::havok::world_shapes::ahkp_malleable_constraint_data_set_child(
                e,
                crate::word_as(data),
                crate::word_as(child)
            )
        );
    }
}

// Typed from 00cac910
pub fn hkp_character_proxy_get_position(e: &mut Engine, this: Ptr) -> Ptr {
    const M_SHAPE_PHANTOM: u32 = 0x30;
    const FIELD_18: u32 = 0x18;
    const STEP: u32 = 0x30;
    let phantom = Ptr::<()>::new(e.mem.u32(this.byte_add(M_SHAPE_PHANTOM).addr()));
    let motion_state = e.mem.u32(phantom.addr() + FIELD_18);
    Ptr::<()>::new(motion_state.wrapping_add(STEP))
}

// Typed from 00cac950
pub fn hkp_character_proxy_get_linear_velocity(_e: &mut Engine, this: Ptr) -> Ptr {
    const M_VELOCITY: u32 = 0x10;
    this.byte_add(M_VELOCITY)
}

// Typed from 00cb0a60
pub fn hk_string_ptr_hk_string_ptr(e: &mut Engine, this: Ptr) -> Ptr {
    const EMPTY_STRING_WORD: u32 = 0x0126_8358;
    let empty = e.mem.u32(EMPTY_STRING_WORD);
    e.mem.set_u32(this.addr(), empty);
    this
}

// Typed from 00cb0a80
pub fn hk_string_ptr_get_length(e: &mut Engine, this: Ptr) -> i32 {
    const MASK: u32 = 0xffff_fffe;
    let text = e.mem.u32(this.addr()) & MASK;
    if text == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10d0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e,crate::word_as(text)); registers text).i32()
}

// Typed from 00cb0db0
pub fn hk_monitor_stream_init(e: &mut Engine) {
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x14;
    const MONITOR_STREAM_TLS_INDEX: u32 = 0x0126_835c;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_14);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    let index = e.mem.u32(MONITOR_STREAM_TLS_INDEX);
    e.call(0x00fd_f04c, &args![index, block]);
    e.mem.set_u8(block + FIELD_10, 0);
    e.mem.set_u32(block, 0);
    e.mem.set_u32(block + FIELD_8, 0);
    e.mem.set_u32(block + FIELD_4, 0);
    e.mem.set_u32(block + FIELD_C, 0);
}

// Typed from 00cb0df0
pub fn hk_monitor_stream_quit(e: &mut Engine, stream: Ptr) {
    const MONITOR_STREAM_TLS_INDEX: u32 = 0x0126_835c;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0x10;
    const SLOT_2: u32 = 8;
    const ARGUMENT: u32 = 0x14;
    let index = e.mem.u32(MONITOR_STREAM_TLS_INDEX);
    let block = e.call(0x00fd_f044, &args![index]).u32();
    let start = e.mem.u32(stream.addr());
    if (start != 0) && ((e.mem.u8(stream.addr() + FIELD_10)) != 0) {
        let end = e.mem.u32(stream.addr() + FIELD_8);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_14);
        e.vcall(allocator, SLOT, &args![start, end.wrapping_sub(start)]);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_14);
    e.vcall(allocator, SLOT_2, &args![block, ARGUMENT]);
    let index = e.mem.u32(MONITOR_STREAM_TLS_INDEX);
    e.call(0x00fd_f04c, &args![index, 0u32]);
}

// Typed from 00cb10b0
pub fn hk_string_str_ncpy(e: &mut Engine, destination: Ptr, source: Ptr, count: u32) -> Ptr {
    if count == 0 {
        return Ptr::<()>::NULL;
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_c7b0,
        crate::crt::text::strncpy(
            e,
            crate::word_as(destination),
            crate::word_as(source),
            crate::word_as(count)
        )
    ))
    .ptr::<()>()
}

// Typed from 00cb15a0
pub fn hk_stream_reader_tell(_e: &mut Engine, _this: Ptr) -> i32 {
    -1
}

// Typed from 00cb15e0
pub fn hk_stream_writer_tell(_e: &mut Engine, _this: Ptr) -> i32 {
    -1
}

// Typed from 00cb1600
pub fn hk_err_stream_construct(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> Ptr {
    const STEP: u32 = 0x20;
    const RECORD: u32 = 0x010c_85a0;
    const MASK: u32 = 0xffff_ff00;
    const FIELD_8: u32 = 8;
    let t = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_00b0,
        crate::havok::methods::hk_ostream_construct(
            e,
            crate::word_as(this),
            engine_core::Ptr::new(0)
        )
    );
    let end = buffer.wrapping_add(size).wrapping_sub(STEP);
    e.mem.set_u32(t, RECORD);
    if end != 0 {
        let flag = (end & MASK) | 1;
        let writer = e
            .call(
                0x00d2_74c0,
                &args![end, buffer, size.wrapping_sub(STEP), flag],
            )
            .u32();
        e.mem.set_u32(t + FIELD_8, writer);
        e.call(0x00c9_03a0, &args![writer]);
    } else {
        e.mem.set_u32(t + FIELD_8, 0);
        e.call(0x00c9_03a0, &args![0u32]);
    }
    this
}

// Typed from 00cb17e0
pub fn hk_map_base_u32_get_mem_size(e: &mut Engine, this: Ptr) -> u32 {
    const M_HASH_MOD: u32 = 8;
    const STRIDE: u32 = 8;
    const STEP: u32 = 8;
    ((u32::from_ne_bytes(e.mem.i32(this.byte_add(M_HASH_MOD).addr()).to_ne_bytes()))
        .wrapping_mul(STRIDE))
    .wrapping_add(STEP)
}

// Typed from 00cb2ff0
pub fn bhk_rigid_body_t_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE_CLASS: u32 = 0x010c_879c;
    const COUNT_CLASS: u32 = 0x0126_83c0;
    e.mem.set_u32(this.addr(), VTABLE_CLASS);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_da40,
        crate::havok::world_shapes::bhk_rigid_body_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(COUNT_CLASS);
    e.mem.set_u32(COUNT_CLASS, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_e9c0,
        crate::havok::operations::bhk_rigid_body_destruct(e, crate::word_as(this))
    );
}

// Typed from 00cb3da0
pub fn hkp_world_operation_util_remove_constraint_from_critical_locked_island(
    e: &mut Engine,
    world: Ptr,
    constraint: Ptr,
) {
    const WORLD_CONSTRAINT_LISTENERS_SIZE: u32 = 0x144;
    if (e.mem.u32(world.addr() + WORLD_CONSTRAINT_LISTENERS_SIZE)) != 0 {
        typed_call!(
            super::FAMILY,
            0x00d0_0a00,
            super::listeners::world_constraint_removed(e, world, constraint.addr())
        );
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_7820, crate::havok::world_utilities::hkpworldconstraintutil_sdk::hkp_world_constraint_util_remove_constraint(e,crate::word_as(constraint)));
}

// Typed from 00cb4740
pub fn hkp_world_operation_util_remove_entity_si(e: &mut Engine, world: Ptr, entity: Ptr) {
    const ENTITY_ISLAND: u32 = 0xcc;
    const ENTITY_WORLD: u32 = 8;
    const ISLAND_INDEX: u32 = 0x20;
    const ISLAND_ENTITY_COUNT: u32 = 0x4c;
    const WORLD_WANT_ISLANDS: u32 = 0xc8;
    const SLOT: u32 = 0;
    let entity_addr = entity.addr();
    let island = e.mem.u32(entity_addr + ENTITY_ISLAND);
    e.mem.set_u32(entity_addr + ENTITY_WORLD, 0);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_71b0, crate::havok::island_solver::hkpsimulationisland_record::remove_entity_moves_the_last_one_into_its_slot(e,crate::word_as(island),crate::word_as(entity_addr)));
    if ((e.mem.u16(island + ISLAND_INDEX) != u16::MAX)
        && (e.mem.u32(island + ISLAND_ENTITY_COUNT) == 0))
        && ((e.mem.u8(world.addr() + WORLD_WANT_ISLANDS)) != 0)
    {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb4000,
            crate::havok::world_simulation::remove_island_slot(
                e,
                crate::word_as(world.addr()),
                crate::word_as(island)
            )
        );
        e.vcall(island, SLOT, &args![1u32]);
    }
}

// Typed from 00cb7460
pub fn hkpworldoperationutil_get_offset(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const VALUE: u32 = 0x200;
    if key.wrapping_add(1) == (e.mem.u32(this.addr() + FIELD_8)) {
        e.mem.u32(this.addr())
    } else {
        VALUE
    }
}

// Typed from 00cb7640
pub fn bhkspcollisionobject_construct(e: &mut Engine) -> Ptr {
    const ARGUMENT: u32 = 0x14;
    const OBJECT_VTABLE: u32 = 0x0106_6acc;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if block == 0 {
        return Ptr::<()>::new(0);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_b910,
        crate::havok::components::bhknicollisionobject_construct(e, crate::word_as(block))
    );
    e.mem.set_u32(block, OBJECT_VTABLE);
    Ptr::<()>::new(block)
}

// Typed from 00cb8480
pub fn bhk_orient_hinged_body_action_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_83f0,
        crate::havok::lifecycle::bhk_orient_hinged_body_action_destructor(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00cb8ab0
pub fn hkp_limited_hinge_constraint_data_get_notified_body_index(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_D6: u32 = 0xd6;
    (u32::from(e.mem.u8(this.addr() + FIELD_D6))) >> 1
}

// Typed from 00cb8ac0
pub fn hkp_limited_hinge_constraint_data_set_motor(e: &mut Engine, this: Ptr, motor: Ptr) {
    const FIELD_B0: u32 = 0xb0;
    if motor.addr() != 0 {
        e.call(0x00c9_0510, &args![motor]);
    }
    let held = e.mem.u32(this.addr() + FIELD_B0);
    if held != 0 {
        e.call(0x00c9_05b0, &args![held]);
    }
    e.mem.set_u32(this.addr() + FIELD_B0, motor.addr());
}

// Typed from 00cb8b40
pub fn hk_referenced_object_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_B0: u32 = 0xb0;
    const VTABLE: u32 = 0x010c_89e4;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let motor = e.mem.u32(this.addr() + FIELD_B0);
    e.mem.set_u32(this.addr(), VTABLE);
    if motor != 0 {
        e.call(0x00c9_05b0, &args![motor]);
    }
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00cb9b60
pub fn bhk_ball_and_socket_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_9640,
        crate::havok::constraints::bhk_ball_and_socket_constraint_destructor(
            e,
            crate::word_as(this)
        )
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00cb9c10
pub fn bhk_ragdoll_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_66b0,
        crate::havok::methods::bhk_ragdoll_constraint_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00cba6d0
pub fn bhk_ragdoll_template_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x40;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_a1d0,
        crate::havok::ragdoll_templates::bhkragdolltemplate_dispatch::destroys_a_template_data(
            e,
            crate::word_as(this)
        )
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00cbb130
pub fn bhk_ragdoll_template_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x1c;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_af90,
        crate::havok::ragdoll_templates::bhkragdolltemplate_service::destroys_a_template(
            e,
            crate::word_as(this)
        )
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00cbb1b0
pub fn hkp_mouse_spring_action_set_max_relative_force(e: &mut Engine, this: Ptr, force: u32) {
    const FIELD_48: u32 = 0x48;
    e.mem.set_u32(
        this.addr() + FIELD_48,
        engine_core::x87::x87_quiet_bits(force),
    );
}

// Typed from 00cbb990
pub fn hk_base_system_quit_thread(e: &mut Engine) -> u32 {
    const MONITOR_TLS_INDEX: u32 = 0x0126_835c;
    let index = e.mem.u32(MONITOR_TLS_INDEX);
    let stream = e.call(0x00fd_f044, &args![index]).u32();
    if stream != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0df0,
            crate::havok::methods::hk_monitor_stream_quit(e, crate::word_as(stream))
        );
    }
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5760,
        crate::havok::lifecycle::hk_memory_router_get_instance_ptr(e)
    ) != 0
    {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5730,
            crate::havok::lifecycle::hk_memory_router_replace_instance(e, 0u32)
        );
    }
    0
}

// Typed from 00cbb9c0
pub fn hkbasesystem_install_table_and_call(e: &mut Engine) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 8;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 8;
    const FIELD_6: u32 = 6;
    const RECORD: u32 = 0x010c_8ed4;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block, RECORD);
    block
}

// Typed from 00cbd960
pub fn initialize_globals_callback_word(e: &mut Engine) {
    const CALLBACK_WORD: u32 = 0x0126_8430;
    const VALUE: u32 = 0x00cb_d7a0;
    e.mem.set_u32(CALLBACK_WORD, VALUE);
}

// Typed from 00cbe1d0
pub fn hkp_hinge_constraint_data_get_notified_body_index(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_A6: u32 = 0xa6;
    (u32::from(e.mem.u8(this.addr() + FIELD_A6))) >> 1
}

// Typed from 00cbf1b0
pub fn hk_memory_allocator_buf_alloc(e: &mut Engine, this: Ptr, size_cell: Ptr) -> u32 {
    const SLOT: u32 = 4;
    let size = e.mem.u32(size_cell.addr());
    e.vcall(this.addr(), SLOT, &args![size]).u32()
}

// Typed from 00cbf6e0
pub fn hkp_phantom_overlap_listener_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const VTABLE_PURECALL: u32 = 0x010c_925c;
    const POOL: u32 = 0x011f_6238;
    e.mem.set_u32(this.addr(), VTABLE_PURECALL);
    if ((flags.to_le_bytes()[0]) & 1) != 0 {
        e.call(0x00aa_4060, &args![POOL, this]);
    }
    this
}

// Typed from 00cc0080
pub fn hkostream_query_string_length(e: &mut Engine, stream: Ptr, text: Ptr) -> u32 {
    const SLOT: u32 = 0x10;
    const NULL_TEXT: u32 = 0x010c_9308;
    const ARGUMENT: u32 = 6;
    if text.addr() != 0 {
        let length = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10d0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e,crate::word_as(text)); registers text).u32();
        e.vcall(stream.addr(), SLOT, &args![text, length]).u32()
    } else {
        e.vcall(stream.addr(), SLOT, &args![NULL_TEXT, ARGUMENT])
            .u32()
    }
}

// Typed from 00cc00b0
pub fn hk_ostream_construct(e: &mut Engine, this: Ptr, writer: Ptr) -> Ptr {
    const M_REFERENCE_COUNT: u32 = 6;
    const OSTREAM_VTABLE: u32 = 0x010c_9314;
    const M_WRITER: u32 = 8;
    e.mem.set_i16(this.byte_add(M_REFERENCE_COUNT).addr(), 1);
    e.mem.set_u32(this.addr(), OSTREAM_VTABLE);
    e.mem.set_u32(this.byte_add(M_WRITER).addr(), writer.addr());
    if writer.addr() != 0 {
        e.call(0x00c9_03a0, &args![writer]);
    }
    this
}

// Typed from 00cc00e0
pub fn hk_ostream_destruct(e: &mut Engine, this: Ptr) {
    const OSTREAM_VTABLE: u32 = 0x010c_9314;
    const M_WRITER: u32 = 8;
    const REFERENCED_OBJECT_VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(this.addr(), OSTREAM_VTABLE);
    let writer = Ptr::<()>::new(e.mem.u32(this.byte_add(M_WRITER).addr()));
    if writer.addr() != 0 {
        e.call(0x00c9_03b0, &args![writer]);
    }
    e.mem.set_u32(this.addr(), REFERENCED_OBJECT_VTABLE);
}

// Typed from 00cc0470
pub fn hkostream_get_offset(e: &mut Engine, this: Ptr, buffer: Ptr, length: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x10;
    let writer = e.mem.u32(this.addr() + FIELD_8);
    e.vcall(writer, SLOT, &args![buffer, length]).u32()
}

// Typed from 00cc04a0
pub fn hk_ostream_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0xc;
    const WRITER_NAME: u32 = 0x010c_9330;
    let writer = e.mem.u32(this.addr() + FIELD_8);
    e.vcall(collector.addr(), SLOT, &args![WRITER_NAME, writer, 0u32]);
}

// Typed from 00cc04d0
pub fn hk_ostream_construct_2(e: &mut Engine, this: Ptr, name: u32) -> Ptr {
    const FIELD_6: u32 = 6;
    const OSTREAM_VTABLE: u32 = 0x010c_9314;
    const FILE_SYSTEM_GLOBAL: u32 = 0x0126_8364;
    const SLOT: u32 = 0x10;
    const FIELD_8: u32 = 8;
    e.mem.set_u16(this.addr() + FIELD_6, 1);
    e.mem.set_u32(this.addr(), OSTREAM_VTABLE);
    let file_system = e.mem.u32(FILE_SYSTEM_GLOBAL);
    let writer = e.vcall(file_system, SLOT, &args![name]).u32();
    e.mem.set_u32(this.addr() + FIELD_8, writer);
    this
}

// Typed from 00cc05a0
pub fn hk_ostream_shl_ov6(e: &mut Engine, this: Ptr, string: Ptr) -> Ptr {
    const MASK: u32 = 0xffff_fffe;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x10;
    const NULL_TEXT: u32 = 0x010c_9308;
    const ARGUMENT: u32 = 6;
    let text = e.mem.u32(string.addr()) & MASK;
    let writer = e.mem.u32(this.addr() + FIELD_8);
    if text != 0 {
        let length = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a80,
            crate::havok::methods::hk_string_ptr_get_length(e, crate::word_as(string))
        ))
        .u32();
        let writer = e.mem.u32(this.addr() + FIELD_8);
        e.vcall(writer, SLOT, &args![text, length]);
    } else {
        e.vcall(writer, SLOT, &args![NULL_TEXT, ARGUMENT]);
    }
    this
}

// Typed from 00cc05f0
pub fn hkostream_get_offset_2(e: &mut Engine, this: Ptr, string: Ptr) -> Ptr {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x10;
    const NULL_TEXT: u32 = 0x010c_9308;
    const ARGUMENT: u32 = 6;
    let data = e.mem.u32(string.addr());
    let writer = e.mem.u32(this.addr() + FIELD_8);
    if data != 0 {
        let size = e.mem.u32(string.addr() + FIELD_4);
        e.vcall(writer, SLOT, &args![data, size.wrapping_sub(1)]);
    } else {
        e.vcall(writer, SLOT, &args![NULL_TEXT, ARGUMENT]);
    }
    this
}

// Typed from 00cc0680
pub fn hk_memory_track_stream_writer_tell(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    let record = e.mem.u32(this.addr() + FIELD_8);
    e.mem
        .u32(record + FIELD_C)
        .wrapping_sub(1)
        .wrapping_mul(e.mem.u32(record))
        .wrapping_add(e.mem.u32(record + FIELD_4))
}

// Typed from 00cc1ef0
pub fn bhkextradata_query_heap_allocate(e: &mut Engine) -> u32 {
    const OBJECT_SIZE: u32 = 0x24;
    const FACTORY_NAME: u32 = 0x011f_49e0;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(OBJECT_SIZE))
    );
    let object = if block != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_1d80,
            crate::havok::world_shapes::ni_extra_data_construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0u32
    };
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(object), crate::word_as(FACTORY_NAME)); registers object, FACTORY_NAME);
    object
}

// Typed from 00cc1f60
pub fn bhk_extra_data_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT: u32 = 0x24;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_1e40,
        crate::havok::world_shapes::ni_extra_data_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00cc2b40
pub fn bhk_spring_action_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_2ac0,
        crate::havok::lifecycle::bhk_spring_action_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00cc3300
pub fn bhk_motor_action_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_3270,
        crate::havok::lifecycle::bhk_motor_action_destruct(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00cc39b0
pub fn bhk_dashpot_action_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE_DASHPOT_ACTION: u32 = 0x010c_970c;
    const COUNT_DASHPOT_ACTION: u32 = 0x0126_85c4;
    e.mem.set_u32(this.addr(), VTABLE_DASHPOT_ACTION);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(COUNT_DASHPOT_ACTION);
    e.mem.set_u32(COUNT_DASHPOT_ACTION, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a720,
        crate::havok::actions::bhk_binary_action_destructor(e, crate::word_as(this))
    );
}

// Typed from 00cc3a30
pub fn bhk_dashpot_action_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_39b0,
        crate::havok::methods::bhk_dashpot_action_destructor(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00cc5e60
pub fn bhk_ragdoll_limits_constraint_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE_CLASS: u32 = 0x010c_9b0c;
    const COUNT_CLASS: u32 = 0x0126_8600;
    e.mem.set_u32(this.addr(), VTABLE_CLASS);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(COUNT_CLASS);
    e.mem.set_u32(COUNT_CLASS, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9640,
        crate::havok::bhk_constraint::bhk_constraint_destructor(e, crate::word_as(this))
    );
}

// Typed from 00cc5f10
pub fn bhk_ragdoll_limits_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_5e60,
        crate::havok::methods::bhk_ragdoll_limits_constraint_destructor(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00cc66b0
pub fn bhk_ragdoll_constraint_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_RAGDOLL_CONSTRAINT: u32 = 0x010c_8bec;
    const COUNT_RAGDOLL_CONSTRAINT: u32 = 0x0126_860c;
    e.mem.set_u32(this.addr(), VTABLE_RAGDOLL_CONSTRAINT);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(COUNT_RAGDOLL_CONSTRAINT);
    e.mem
        .set_u32(COUNT_RAGDOLL_CONSTRAINT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9640,
        crate::havok::bhk_constraint::bhk_constraint_destructor(e, crate::word_as(this))
    );
}

// Typed from 00cc74e0
pub fn bhk_prismatic_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_7450,
        crate::havok::lifecycle::bhk_prismatic_constraint_destructor(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00cc7da0
pub fn bhk_generic_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    typed_call!(
        crate::havok::FAMILY,
        0x00d5_0020,
        crate::havok::constraint_context::bhk_generic_constraint_destruct(e, this)
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00cc7e50
pub fn bhk_fixed_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    typed_call!(
        crate::havok::FAMILY,
        0x00cc_7d00,
        crate::havok::constraint_context::bhk_fixed_constraint_destruct(e, this)
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00cc8500
pub fn bhk_hinge_limits_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    typed_call!(
        crate::havok::FAMILY,
        0x00cc_8480,
        crate::havok::constraint_context::bhk_hinge_limits_constraint_destruct(e, this)
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00cc9d00
pub fn bhkmoppbvtreeshape_construct(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    code: u32,
) -> Ptr {
    const VTABLE_SCALED_MOPP: u32 = 0x010c_a330;
    const FIELD_40: u32 = 0x40;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_44f0,
        crate::havok::lifecycle::hkpmoppbvtreeshape_construct(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_SCALED_MOPP);
    e.mem.set_u32(this.addr() + FIELD_40, code);
    if code != 0 {
        e.call(0x00c9_0510, &args![code]);
    }
    this
}

// Typed from 00ccb160
pub fn bhk_height_field_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x14;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00d5_4e60,
        crate::dispatch::lifecycle::bhk_height_field_shape_dtor(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00ccb180
pub fn bhk_plane_shape_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const VTABLE: u32 = 0x010c_a4dc;
    const OBJECT_COUNT: u32 = 0x0126_866c;
    const ARGUMENT: u32 = 0x14;
    e.mem.set_u32(this.addr(), VTABLE);
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00d5_4e60,
        crate::dispatch::lifecycle::bhk_height_field_shape_dtor(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00ccb1b0
pub fn bhk_plane_shape_copy_cinfo(e: &mut Engine, this: Ptr, cinfo: Ptr) {
    const PHK_OBJECT: u32 = 8;
    const FIELD_30: u32 = 0x30;
    const FIELD_20: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4e20,
        crate::havok::components::bhk_shape_copy_cinfo(
            e,
            crate::word_as(this),
            crate::word_as(cinfo)
        )
    );
    if this.is_null() {
        return;
    }
    let havok = (Ptr::<()>::new(e.mem.u32(this.byte_add(PHK_OBJECT).addr()))).addr();
    if havok == 0 {
        return;
    }
    let cinfo = cinfo.addr();
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4db0,
        crate::scene::unplaced_a_004::load_four_lane_floats(
            e,
            crate::word_as(cinfo + FIELD_30),
            crate::word_as(havok + FIELD_20)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4db0,
        crate::scene::unplaced_a_004::load_four_lane_floats(
            e,
            crate::word_as(cinfo + FIELD_20),
            crate::word_as(havok + FIELD_30)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4db0,
        crate::scene::unplaced_a_004::load_four_lane_floats(
            e,
            crate::word_as(cinfo + FIELD_10),
            crate::word_as(havok + FIELD_10)
        )
    );
}

// Typed from 00ccba20
pub fn bhk_extended_mesh_shape_data_is_equal(_e: &mut Engine, this: Ptr, other: u32) -> bool {
    other == this.addr()
}

// Typed from 00ccba30
pub fn bhk_extended_mesh_shape_register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0x54;
    let data = e.mem.u32(this.addr() + FIELD_14);
    e.vcall(data, SLOT, &args![stream]);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00aa_0ad0, crate::dispatch::forward::forward_31(e, crate::word_as(this), crate::word_as(stream)); registers this, stream).u32()
}

// Typed from 00ccba50
pub fn bhk_extended_mesh_shape_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const FIELD_14: u32 = 0x14;
    if !engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4dc0,
        crate::havok::methods::bhk_shape_is_equal(e, crate::word_as(this), crate::word_as(other))
    ) {
        return false;
    }
    (e.mem.u32(this.addr() + FIELD_14)) == (e.mem.u32(other.addr() + FIELD_14))
}

// Typed from 00ccba70
pub fn bhk_extended_mesh_shape_q_sub_material(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const VALUE: u32 = 0x24;
    const FIELD_4: u32 = 4;
    let shape = if this.addr() != 0 {
        e.mem.u32(this.addr() + FIELD_8)
    } else {
        0u32
    };
    if index == u32::MAX {
        return VALUE;
    }
    let record = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_5530,
        crate::havok::mesh_geometry::get_mesh_material(e, Ptr::new(shape), index)
    );
    e.mem.u32(record + FIELD_4)
}

// Typed from 00ccc420
pub fn bhk_extended_mesh_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x18;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_bc00,
        crate::havok::shape_resources::bhk_extended_mesh_shape_destruct(e, this)
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00cccfb0
pub fn bhk_extended_mesh_shape_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ARGUMENT: u32 = 0x10;
    typed_call!(
        crate::havok::FAMILY,
        0x00cc_c720,
        crate::havok::constraint_context::bhkextendedmeshshape_destruct(e, this)
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(ARGUMENT))
        );
    }
    this
}

// Typed from 00cd0740
pub fn hk_free_list_memory_system_main_init(
    e: &mut Engine,
    this: Ptr,
    info: Ptr,
    flags: u32,
) -> u32 {
    const FRAME_INFO: u32 = 0xb00;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0xc;
    const MEMORY_ROUTER: u32 = 0xb0c;
    const ROUTER_NAME_WORD: u32 = 0x0109_4d90;
    const MASK: u32 = 2;
    const SLOT_2: u32 = 4;
    const SOLVER_ALLOCATOR: u32 = 0xb30;
    let base = this.addr();
    let first = e.mem.u32(info.addr());
    e.mem.set_u32(base + FRAME_INFO, first);
    let second = e.mem.u32(info.addr() + FIELD_4);
    e.mem.set_u32((base + FRAME_INFO) + FIELD_4, second);
    if (flags & 1) != 0 {
        e.vcall(
            base,
            SLOT,
            &args![base + MEMORY_ROUTER, ROUTER_NAME_WORD, flags],
        );
    }
    if (flags & MASK) != 0 {
        let size = e.mem.u32(info.addr() + FIELD_4);
        if size != 0 {
            let allocator = e.mem.u32(base + FIELD_4);
            let buffer = e.vcall(allocator, SLOT_2, &args![size]).u32();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d5_e960,
                crate::havok::methods::hk_solver_allocator_set_buffer(
                    e,
                    crate::word_as(base + SOLVER_ALLOCATOR),
                    crate::word_as(buffer),
                    crate::word_as(size)
                )
            );
        }
    }
    base + MEMORY_ROUTER
}

// Typed from 00cd1e70
pub fn hkp_world_deletion_listener_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const WORLD_DELETION_LISTENER_VTABLE: u32 = 0x010c_b1c4;
    e.mem.set_u32(this.addr(), WORLD_DELETION_LISTENER_VTABLE);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this.addr()))
        );
    }
    this
}

// Typed from 00cd1e90
pub fn hkp_action_listener_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const ACTION_LISTENER_VTABLE: u32 = 0x010c_b1d4;
    e.mem.set_u32(this.addr(), ACTION_LISTENER_VTABLE);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this.addr()))
        );
    }
    this
}

// Typed from 00cd1eb0
pub fn hkp_constraint_listener_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const CONSTRAINT_LISTENER_VTABLE: u32 = 0x010c_b1e4;
    e.mem.set_u32(this.addr(), CONSTRAINT_LISTENER_VTABLE);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this.addr()))
        );
    }
    this
}

// Typed from 00cd2870
pub fn hk_process_context_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00cd_27f0,
        crate::havok::constraint_context::hkpphysicscontext_destruct(e, this)
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this.addr()))
        );
    }
    this
}

// Typed from 00cd2b00
pub fn hkp_world_object_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0xc;
    const SHAPE_TEXT: u32 = 0x0105_c390;
    const FIELD_68: u32 = 0x68;
    const FIELD_60: u32 = 0x60;
    const MASK: u32 = 0x3fff_ffff;
    const SHIFT: u32 = 3;
    const FIELD_64: u32 = 0x64;
    const SLOT_2: u32 = 0x14;
    const ARGUMENT: u32 = 3;
    const COLLISION_AGENT_TEXT: u32 = 0x010c_b2d8;
    const FIELD_80: u32 = 0x80;
    const FIELD_78: u32 = 0x78;
    const SHIFT_2: u32 = 4;
    const FIELD_7C: u32 = 0x7c;
    const PROPERTIES_TEXT: u32 = 0x0102_0e44;
    const FIELD_54: u32 = 0x54;
    const FIELD_52: u32 = 0x52;
    const CHILD_AABBS_TEXT: u32 = 0x010c_b2c8;
    const SHIFT_3: u32 = 5;
    const FIELD_58: u32 = 0x58;
    const SHIFT_4: u32 = 2;
    let me = this.addr();
    let sink = collector.addr();
    let shape = e.mem.u32(me + FIELD_10);
    e.vcall(sink, SLOT, &args![SHAPE_TEXT, shape, 0u32]);
    let agents = e.mem.i32(me + FIELD_68);
    if (agents >= 0) || (e.mem.u8(sink + FIELD_10) != 0) {
        let data = e.mem.u32(me + FIELD_60);
        let reserved = (u32::from_ne_bytes(agents.to_ne_bytes()) & MASK) << SHIFT;
        let allocated = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_6f80,
            crate::havok::methods::hk_statistics_collector_get_allocated_size(
                e,
                crate::word_as(data),
                crate::word_as(reserved)
            )
        );
        let data = e.mem.u32(me + FIELD_60);
        let used = e.mem.u32(me + FIELD_64) << SHIFT;
        e.vcall(
            sink,
            SLOT_2,
            &args![ARGUMENT, COLLISION_AGENT_TEXT, data, used, allocated],
        );
    }
    let capacity = e.mem.i32(me + FIELD_80);
    if (capacity >= 0) || (e.mem.u8(sink + FIELD_10) != 0) {
        let data = e.mem.u32(me + FIELD_78);
        let reserved = (u32::from_ne_bytes(capacity.to_ne_bytes()) & MASK) << SHIFT_2;
        let allocated = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_6f80,
            crate::havok::methods::hk_statistics_collector_get_allocated_size(
                e,
                crate::word_as(data),
                crate::word_as(reserved)
            )
        );
        let data = e.mem.u32(me + FIELD_78);
        let used = e.mem.u32(me + FIELD_7C) << SHIFT_2;
        e.vcall(
            sink,
            SLOT_2,
            &args![ARGUMENT, PROPERTIES_TEXT, data, used, allocated],
        );
    }
    let boxes = e.mem.u32(me + FIELD_54);
    if boxes != 0 {
        let count = u32::from(e.mem.u16(me + FIELD_52));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_6fb0,
            crate::havok::components::hk_statistics_collector_add_normal_chunk(
                e,
                crate::word_as(collector),
                crate::word_as(CHILD_AABBS_TEXT),
                crate::word_as(boxes),
                crate::word_as(count << SHIFT_3),
                0u32
            )
        );
        let array = e.mem.u32(me + FIELD_58);
        let count = u32::from(e.mem.u16(me + FIELD_52));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_6fb0,
            crate::havok::components::hk_statistics_collector_add_normal_chunk(
                e,
                crate::word_as(collector),
                crate::word_as(CHILD_AABBS_TEXT),
                crate::word_as(array),
                crate::word_as(count << SHIFT_4),
                0u32
            )
        );
    }
}

// Typed from 00cd2c50
pub fn hkpworldobject_construct(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    const WORLD_OBJECT_VTABLE: u32 = 0x010c_6f64;
    const FIELD_10: u32 = 0x10;
    const FIELD_40: u32 = 0x40;
    const FIELD_42: u32 = 0x42;
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    const FIELD_20: u32 = 0x20;
    const FIELD_30: u32 = 0x30;
    const FIELD_19: u32 = 0x19;
    const VALUE: u8 = 0xec;
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const FIELD_58: u32 = 0x58;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_6C: u32 = 0x6c;
    const RECORD_2: u32 = 0xffff_fff1;
    const FIELD_70: u32 = 0x70;
    const VALUE_2: u16 = 0x8000;
    const FIELD_74: u32 = 0x74;
    const VALUE_3: u8 = 0xf0;
    let me = this.addr();
    e.mem.set_u32(me, WORLD_OBJECT_VTABLE);
    let part = me + FIELD_10;
    if flag != 0 {
        e.mem.set_u16(part + FIELD_40, 0);
        e.mem.set_u16(part + FIELD_42, 0);
        e.mem.set_u32(part + FIELD_44, 0);
        e.mem.set_u32(part + FIELD_48, 0);
        e.mem.set_u32(part + FIELD_20, 1);
        e.mem.set_u32(part + FIELD_30, 0);
        e.mem.set_u8(part + FIELD_19, VALUE);
    }
    e.mem.set_u32(part + FIELD_50, 0);
    e.mem.set_u32(part + FIELD_54, 0);
    e.mem.set_u32(part + FIELD_58, RECORD);
    e.mem.set_u32(me + FIELD_6C, RECORD_2);
    e.mem.set_u16(me + FIELD_70, VALUE_2);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a70,
        crate::havok::fields::hkstringptr_return_self(
            e,
            crate::word_as(me + FIELD_74),
            crate::word_as(flag)
        )
    );
    if flag != 0 {
        e.mem.set_u8(part + FIELD_10, VALUE_3);
    }
    this
}

// Typed from 00cd2ce0
pub fn hkp_world_object_construct(e: &mut Engine, this: Ptr, shape: Ptr, second: u32) -> Ptr {
    const FIELD_6: u32 = 6;
    const WORLD_OBJECT_VTABLE: u32 = 0x010c_6f64;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_60: u32 = 0x60;
    const FIELD_64: u32 = 0x64;
    const FIELD_68: u32 = 0x68;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_6C: u32 = 0x6c;
    const RECORD_2: u32 = 0xffff_fff1;
    const FIELD_70: u32 = 0x70;
    const VALUE: u16 = 0x8000;
    const FIELD_74: u32 = 0x74;
    const FIELD_78: u32 = 0x78;
    const FIELD_7C: u32 = 0x7c;
    const FIELD_80: u32 = 0x80;
    const FIELD_84: u32 = 0x84;
    const FIELD_88: u32 = 0x88;
    const FIELD_20: u32 = 0x20;
    const VALUE_2: u8 = 0xf0;
    let me = this.addr();
    e.mem.set_u16(me + FIELD_6, 1);
    e.mem.set_u32(me, WORLD_OBJECT_VTABLE);
    e.mem.set_u32(me + FIELD_8, 0);
    e.mem.set_u32(me + FIELD_C, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2d80,
        crate::havok::methods::hkp_collidable_hkp_collidable(
            e,
            crate::word_as(me + FIELD_10),
            crate::word_as(shape),
            0u32,
            crate::word_as(second)
        )
    );
    e.mem.set_u32(me + FIELD_60, 0);
    e.mem.set_u32(me + FIELD_64, 0);
    e.mem.set_u32(me + FIELD_68, RECORD);
    e.mem.set_u32(me + FIELD_6C, RECORD_2);
    e.mem.set_u16(me + FIELD_70, VALUE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(me + FIELD_74))
    );
    e.mem.set_u32(me + FIELD_78, 0);
    e.mem.set_u32(me + FIELD_7C, 0);
    e.mem.set_u32(me + FIELD_80, RECORD);
    e.mem.set_u32(me + FIELD_84, 0);
    e.mem.set_u32(me + FIELD_88, u32::MAX);
    e.mem.set_u8(me + FIELD_20, VALUE_2);
    if shape.addr() != 0 {
        e.call(0x00c9_0510, &args![shape]);
    }
    this
}

// Typed from 00cd2d80
pub fn hkp_collidable_hkp_collidable(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
) -> Ptr {
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_1A: u32 = 0x1a;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_19: u32 = 0x19;
    const VALUE: u8 = 0x7f;
    const FIELD_20: u32 = 0x20;
    const COLLIDABLE_CONSTANT: u32 = 0x0101_2054;
    const FIELD_4C: u32 = 0x4c;
    const VALUE_2: u8 = 0xec;
    const FIELD_11: u32 = 0x11;
    const FIELD_12: u32 = 0x12;
    let base = this.addr();
    e.mem.set_u32(base + FIELD_8, second);
    e.mem.set_u32(base, first);
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + FIELD_4, u32::MAX);
    e.mem.set_u8(base + FIELD_10, 0);
    e.mem.set_u8(base + FIELD_1A, u8::MAX);
    e.mem.set_u32(base + FIELD_14, 0);
    e.mem.set_u8(base + FIELD_18, third.to_le_bytes()[0]);
    e.mem.set_u32(base + FIELD_1C, 0);
    e.mem.set_u8(base + FIELD_19, VALUE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_1a60,
        crate::havok::lifecycle::hkp_collidable_bounding_volume_data_constructor(
            e,
            crate::word_as(base + FIELD_20)
        )
    );
    let constant = engine_core::x87::x87_quiet_bits(e.mem.u32(COLLIDABLE_CONSTANT));
    e.mem.set_u32(base + FIELD_4C, constant);
    e.mem.set_u8(base + FIELD_19, VALUE_2);
    e.mem.set_u8(base + FIELD_11, 0);
    e.mem.set_u16(base + FIELD_12, 0);
    this
}

// Typed from 00cd3f90
pub fn construct(e: &mut Engine, this: u32) -> u32 {
    const DEFAULT_VALUE: u32 = 0x0101_3970;
    const FIELD_8: u32 = 8;
    const FIELD_6: u32 = 6;
    const VTABLE: u32 = 0x010c_b36c;
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(DEFAULT_VALUE));
    e.mem.set_u32(this + FIELD_8, value);
    e.mem.set_u16(this + FIELD_6, 1);
    e.mem.set_u32(this, VTABLE);
    this
}

// Typed from 00cd8160
pub fn hkp_sphere_shape_construct(e: &mut Engine, this: Ptr, radius: f32) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const SPHERE_SHAPE_VTABLE: u32 = 0x010c_b5ac;
    let base = this.addr();
    e.mem.set_u32(
        base + FIELD_10,
        engine_core::x87::x87_quiet_bits(radius.to_bits()),
    );
    e.mem.set_u16(base + FIELD_6, 1);
    e.mem.set_u32(base + FIELD_8, 0);
    e.mem.set_u32(base + FIELD_C, 1);
    e.mem.set_u32(base, SPHERE_SHAPE_VTABLE);
    this
}

// Typed from 00cd8a10
pub fn hka_foot_placement_ik_solver_input_input(e: &mut Engine, this: Ptr) -> Ptr {
    const INPUT_FLOAT: u32 = 0x0101_df44;
    const FIELD_68: u32 = 0x68;
    const FIELD_60: u32 = 0x60;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_64: u32 = 0x64;
    const FIELD_70: u32 = 0x70;
    const FIELD_80: u32 = 0x80;
    const FIELD_74: u32 = 0x74;
    const FIELD_84: u32 = 0x84;
    const FIELD_78: u32 = 0x78;
    const FIELD_7C: u32 = 0x7c;
    let me = this.addr();
    let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(INPUT_FLOAT));
    e.mem.set_u32(me + FIELD_68, bits);
    e.mem.set_u8(me + FIELD_60, 1);
    e.mem.set_f32(me + FIELD_6C, 1.0);
    e.mem.set_u32(me + FIELD_64, 0);
    e.mem.set_f32(me + FIELD_70, 1.0);
    e.mem.set_u32(me + FIELD_80, 0);
    e.mem.set_f32(me + FIELD_74, 1.0);
    e.mem.set_u8(me + FIELD_84, 0);
    e.mem.set_f32(me + FIELD_78, 1.0);
    e.mem.set_f32(me + FIELD_7C, 1.0);
    this
}

// Typed from 00cdf620
pub fn hkp_malleable_constraint_data_get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x3c;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const VALUE: u32 = 0xc;
    let wrapped = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(wrapped, SLOT, &args![info]);
    e.mem
        .set_u32(info.addr() + FIELD_10, this.addr() + FIELD_10);
    e.mem.set_u32(info.addr() + FIELD_14, VALUE);
}

// Typed from 00cdf650
pub fn hkp_malleable_constraint_data_get_runtime_info(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x24;
    let wrapped = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(wrapped, SLOT, &args![first, second]);
}

// Typed from 00cdf690
pub fn hkp_malleable_constraint_data_is_valid(e: &mut Engine, this: Ptr, word: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x1c;
    let wrapped = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(wrapped, SLOT, &args![word]);
    word
}

// Typed from 00cdf710
pub fn hkpmalleableconstraintdata_construct(e: &mut Engine, this: Ptr, wrapped: Ptr) -> Ptr {
    const DEFAULT_STRENGTH: u32 = 0x0101_3ea4;
    const FIELD_C: u32 = 0xc;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const VTABLE: u32 = 0x010c_82a4;
    const FIELD_10: u32 = 0x10;
    const FIELD_1C: u32 = 0x1c;
    let me = this.addr();
    let strength = engine_core::x87::x87_quiet(e.mem.f32(DEFAULT_STRENGTH));
    e.mem.set_u32(me + FIELD_C, wrapped.addr());
    e.mem.set_u16(me + FIELD_6, 1);
    e.mem.set_u32(me + FIELD_8, 0);
    e.mem.set_u32(me, VTABLE);
    e.mem.set_u16(me + FIELD_10, 1);
    e.mem.set_f32(me + FIELD_1C, strength);
    let wrapped = e.mem.u32(me + FIELD_C);
    if wrapped != 0 {
        e.call(0x00c9_0510, &args![wrapped]);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_1ce0,
        crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
            e,
            crate::word_as(me + FIELD_10),
            crate::word_as(this)
        )
    );
    this
}

// Typed from 00cdf760
pub fn hkpmalleableconstraintdata_destruct(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    const VTABLE: u32 = 0x010c_82a4;
    const FIELD_18: u32 = 0x18;
    const FIELD_10: u32 = 0x10;
    let me = this.addr();
    e.mem.set_u32(me, VTABLE);
    if flag != 0 {
        let word = e.mem.u32(me + FIELD_18);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d2_1ce0,
            crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
                e,
                crate::word_as(me + FIELD_10),
                crate::word_as(word)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d2_1ce0,
            crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
                e,
                crate::word_as(me + FIELD_10),
                crate::word_as(this)
            )
        );
    }
    this
}

// Typed from 00ce00f0
pub fn hk_math_query_atan2_approximation(e: &mut Engine, first: f32, second: f32) -> f32 {
    let first = engine_core::x87::x87_quiet_bits(first.to_bits());
    let second = engine_core::x87::x87_quiet_bits(second.to_bits());
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_ff80, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_atan2f_approximation(e,crate::word_as(first),crate::word_as(second)); registers first, second).f32()
}

// Typed from 00ce26f0
pub fn hkaragdollinstance_invoke_pose_from_current_bodies(e: &mut Engine, this: Ptr, out: Ptr) {
    const FIELD_8: u32 = 8;
    let first = e.mem.u32(e.mem.u32(this.addr() + FIELD_8));
    let world = if first != 0 {
        e.mem.u32(first + FIELD_8)
    } else {
        0u32
    };
    if world == 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ce_18d0,
            crate::dispatch::forward::hkaragdollinstance_forward_pose_from_rigid_bodies(
                e,
                crate::word_as(this),
                crate::word_as(out)
            )
        );
        return;
    }
    let time = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_1020,
        crate::havok::hkpworld_a::current_time(e, crate::word_as(world))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ce_2430,
        crate::havok::entity_simulation::hkaragdollinstance_invoke_bone_pose_at_time(
            e,
            crate::word_as(this),
            crate::word_as(time),
            crate::word_as(out)
        )
    );
}

// Typed from 00cf0930
pub fn bhk_stream_swap_hk_array(e: &mut Engine, data: u32, byte_count: i32, array: Ptr) {
    const SHIFT: i32 = 0x1f;
    const MASK: i32 = 3;
    const SHIFT_2: i32 = 2;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let n = (byte_count.wrapping_add((byte_count >> SHIFT) & MASK)) >> SHIFT_2;
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a6_2150,
        crate::animation::pixel_format::swap_words(e, Ptr::new(data), crate::word_as(n))
    );
    let size = e.mem.u32(array.addr() + FIELD_4);
    let capacity = e.mem.u32(array.addr() + FIELD_8);
    let first = e.mem.u32(array.addr());
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a6_2150,
        crate::animation::pixel_format::swap_words(e, Ptr::new(data), crate::word_as(n))
    );
    e.mem.set_u32(array.addr(), first);
    e.mem.set_u32(array.addr() + FIELD_4, size);
    e.mem.set_u32(array.addr() + FIELD_8, capacity);
}

// Typed from 00cf1480
pub fn hk_swept_transform_util_set_time_information(
    e: &mut Engine,
    first: f32,
    second: f32,
    target: Ptr,
) {
    const FIELD_4C: u32 = 0x4c;
    const FIELD_5C: u32 = 0x5c;
    e.mem
        .set_f32(target.addr() + FIELD_4C, engine_core::x87::x87_quiet(first));
    e.mem.set_f32(
        target.addr() + FIELD_5C,
        engine_core::x87::x87_quiet(second),
    );
}

// Typed from 00cf2ae0
pub fn hkp_aabb_phantom_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    const FIELD_D8: u32 = 0xd8;
    const FIELD_10: u32 = 0x10;
    const FIELD_D0: u32 = 0xd0;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const FIELD_D4: u32 = 0xd4;
    const SLOT: u32 = 0x14;
    const ARGUMENT: u32 = 3;
    const NAME_OVERLAPPING: u32 = 0x010c_bff0;
    const PHANTOM_CLASS_RECORD: u32 = 0x0126_902c;
    let capacity_word = e.mem.u32(this.addr() + FIELD_D8);
    if ((i32::from_ne_bytes(capacity_word.to_ne_bytes())) >= 0)
        || ((e.mem.u8(collector.addr() + FIELD_10)) != 0)
    {
        let data = e.mem.u32(this.addr() + FIELD_D0);
        let bytes = (capacity_word & MASK).wrapping_mul(STRIDE);
        let allocated = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_6f80,
            crate::havok::methods::hk_statistics_collector_get_allocated_size(
                e,
                crate::word_as(data),
                crate::word_as(bytes)
            )
        );
        let data = e.mem.u32(this.addr() + FIELD_D0);
        let used = (e.mem.u32(this.addr() + FIELD_D4)).wrapping_mul(STRIDE);
        e.vcall(
            collector.addr(),
            SLOT,
            &args![ARGUMENT, NAME_OVERLAPPING, data, used, allocated],
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_7cf0,
        crate::havok::components::hkp_phantom_calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(collector),
            crate::word_as(PHANTOM_CLASS_RECORD)
        )
    );
}

// Typed from 00cf3070
pub fn set_priority(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_30: u32 = 0x30;
    const FIELD_13: u32 = 0x13;
    e.mem.set_u8(this.addr() + FIELD_1C, value);
    let record = e.mem.u32(this.addr() + FIELD_30);
    if record != 0 {
        e.mem.set_u8(record + FIELD_13, value);
    }
}

// Typed from 00cf3090
pub fn entity_removed_callback(e: &mut Engine, this: Ptr, entity: Ptr) {
    const FIELD_8: u32 = 8;
    if (e.mem.u32(this.addr() + FIELD_8)) != 0 {
        let world = e.mem.u32(entity.addr() + FIELD_8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb3dd0,
            crate::havok::world_simulation::remove_constraint_immediately(
                e,
                crate::word_as(world),
                crate::word_as(this),
                crate::word_as(1u32)
            )
        );
    }
}

// Typed from 00cf3ea0
pub fn construct_instance(
    e: &mut Engine,
    this: Ptr,
    entity_a: u32,
    entity_b: u32,
    data: u32,
    priority: u8,
) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const RECORD: u32 = 0x010c_c040;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_1D: u32 = 0x1d;
    const FIELD_1E: u32 = 0x1e;
    const FIELD_26: u32 = 0x26;
    const VALUE: u16 = 0x8000;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const RECORD_2: u32 = 0xffff_fff0;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_10: u32 = 0x10;
    let at = this.addr();
    e.mem.set_u32(at + FIELD_C, data);
    e.mem.set_u32(at, RECORD);
    e.mem.set_u16(at + FIELD_6, 1);
    e.mem.set_u32(at + FIELD_8, 0);
    e.mem.set_u8(at + FIELD_1C, priority);
    e.mem.set_u8(at + FIELD_1D, 1);
    e.mem.set_u8(at + FIELD_1E, 0);
    e.mem.set_u16(at + FIELD_26, VALUE);
    e.mem.set_u32(at + FIELD_20, 0);
    e.mem.set_u16(at + FIELD_24, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(at + FIELD_28))
    );
    e.mem.set_u32(at + FIELD_2C, 0);
    e.mem.set_u32(at + FIELD_30, 0);
    e.mem.set_u32(at + FIELD_34, RECORD_2);
    e.mem.set_u32(at + FIELD_14, entity_a);
    e.mem.set_u32(at + FIELD_18, entity_b);
    e.mem.set_u32(at + FIELD_10, 0);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_0490, crate::havok::world_utilities::hkreferencedobject_dispatch::lock_enter_takes_the_critical_section_once_and_recurses(e));
    e.call(0x00c9_0510, &args![entity_a]);
    if entity_b != 0 {
        e.call(0x00c9_0510, &args![entity_b]);
    }
    e.call(0x00c9_0510, &args![data]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_04e0,
        crate::havok::components::hkreferencedobject_initialize_globals(e)
    );
    this
}

// Typed from 00cf43b0
pub fn construct_2(e: &mut Engine, this: u32) -> u32 {
    const TABLE_AT_0C: u32 = 0x010c_b790;
    const FIELD_C: u32 = 0xc;
    const FIELD_6: u32 = 6;
    const TABLE_AT_10: u32 = 0x0108_cb00;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const VALUE: u8 = 2;
    const FIELD_18: u32 = 0x18;
    const TABLE_AT_14: u32 = 0x0103_0ff0;
    const FIELD_14: u32 = 0x14;
    const FIELD_1C: u32 = 0x1c;
    const VTABLE: u32 = 0x010c_c0ec;
    let first = engine_core::x87::x87_quiet_bits(e.mem.u32(TABLE_AT_0C));
    e.mem.set_u32(this + FIELD_C, first);
    e.mem.set_u16(this + FIELD_6, 1);
    let second = engine_core::x87::x87_quiet_bits(e.mem.u32(TABLE_AT_10));
    e.mem.set_u32(this + FIELD_10, second);
    e.mem.set_u8(this + FIELD_8, VALUE);
    e.mem.set_f32(this + FIELD_18, 1.0);
    let third = engine_core::x87::x87_quiet_bits(e.mem.u32(TABLE_AT_14));
    e.mem.set_u32(this + FIELD_14, third);
    e.mem.set_u8(this + FIELD_1C, 0);
    e.mem.set_u32(this, VTABLE);
    this
}

// Typed from 00cf4ca0
pub fn hkpbinaryaction_invoke_add_reference(e: &mut Engine, this: Ptr) {
    const ENTITY_A: u32 = 0x18;
    const ENTITY_B: u32 = 0x1c;
    let action = this.addr();
    let entity_a = e.mem.u32(action + ENTITY_A);
    if entity_a != 0 {
        e.call(0x00c9_0510, &args![entity_a]);
    }
    let entity_b = e.mem.u32(action + ENTITY_B);
    if entity_b != 0 {
        e.call(0x00c9_0510, &args![entity_b]);
    }
}

// Typed from 00cf4cc0
pub fn hkp_binary_action_entity_removed_callback(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const WORLD: u32 = 8;
    let action = this.addr();
    let world = e.mem.u32(action + WORLD);
    if world != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_7510,
            crate::havok::hkpworld_i::remove_action_immediately(
                e,
                crate::word_as(world),
                crate::word_as(action)
            )
        );
    }
}

// Typed from 00cf4ce0
pub fn hkp_binary_action_set_entity_a(e: &mut Engine, this: Ptr, entity: u32) {
    const ENTITY_A: u32 = 0x18;
    const WORLD: u32 = 8;
    let action = this.addr();
    e.call(0x00c9_0510, &args![entity]);
    let old = e.mem.u32(action + ENTITY_A);
    if old != 0 {
        let world = e.mem.u32(action + WORLD);
        if world != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_76a0,
                crate::havok::hkpworld_f::move_action_to_island(
                    e,
                    crate::word_as(action),
                    crate::word_as(old)
                )
            );
        }
        let old = e.mem.u32(action + ENTITY_A);
        e.call(0x00c9_05b0, &args![old]);
        e.mem.set_u32(action + ENTITY_A, 0);
    }
    let world = e.mem.u32(action + WORLD);
    e.mem.set_u32(action + ENTITY_A, entity);
    if world != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_2bd0,
            crate::havok::hkpworld_e::add_entity_action(
                e,
                crate::word_as(world),
                crate::word_as(action),
                crate::word_as(entity)
            )
        );
    }
}

// Typed from 00cf4d30
pub fn hkp_binary_action_set_entity_b(e: &mut Engine, this: Ptr, entity: u32) {
    const ENTITY_B: u32 = 0x1c;
    const WORLD: u32 = 8;
    let action = this.addr();
    e.call(0x00c9_0510, &args![entity]);
    let old = e.mem.u32(action + ENTITY_B);
    if old != 0 {
        let world = e.mem.u32(action + WORLD);
        if world != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_76a0,
                crate::havok::hkpworld_f::move_action_to_island(
                    e,
                    crate::word_as(action),
                    crate::word_as(old)
                )
            );
        }
        let old = e.mem.u32(action + ENTITY_B);
        e.call(0x00c9_05b0, &args![old]);
        e.mem.set_u32(action + ENTITY_B, 0);
    }
    let world = e.mem.u32(action + WORLD);
    e.mem.set_u32(action + ENTITY_B, entity);
    if world != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_2bd0,
            crate::havok::hkpworld_e::add_entity_action(
                e,
                crate::word_as(world),
                crate::word_as(action),
                crate::word_as(entity)
            )
        );
    }
}

// Typed from 00cf4de0
pub fn hkp_binary_action_destruct(e: &mut Engine, this: Ptr) {
    const BINARY_ACTION_VTABLE: u32 = 0x010c_c320;
    const ENTITY_A: u32 = 0x18;
    const ENTITY_B: u32 = 0x1c;
    const ACTION_VTABLE: u32 = 0x010c_c2fc;
    const NAME: u32 = 0x14;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let action = this.addr();
    e.mem.set_u32(action, BINARY_ACTION_VTABLE);
    let entity_a = e.mem.u32(action + ENTITY_A);
    if entity_a != 0 {
        e.call(0x00c9_05b0, &args![entity_a]);
        e.mem.set_u32(action + ENTITY_A, 0);
    }
    let entity_b = e.mem.u32(action + ENTITY_B);
    if entity_b != 0 {
        e.call(0x00c9_05b0, &args![entity_b]);
        e.mem.set_u32(action + ENTITY_B, 0);
    }
    e.mem.set_u32(action, ACTION_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(action + NAME))
    );
    e.mem.set_u32(action, BASE_VTABLE);
}

// Typed from 00cf56f0
pub fn construct_3(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    const RECORD: u32 = 0x0103_05a8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const RECORD_2: u32 = 0x010c_6fb0;
    const RECORD_3: u32 = 0x010c_c364;
    const RECORD_4: u32 = 0x010c_c344;
    const VALUE: u32 = 7;
    const FIELD_15: u32 = 0x15;
    const VALUE_2: u8 = 3;
    const RECORD_5: u32 = 0x010c_c3d8;
    const RECORD_6: u32 = 0x010c_c3b8;
    const VALUE_3: u32 = 9;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    if flag != 0 {
        e.mem.set_u32(base + FIELD_C, 0);
    }
    e.mem.set_u32(base + FIELD_10, RECORD_2);
    e.mem.set_u32(base, RECORD_3);
    e.mem.set_u32(base + FIELD_10, RECORD_4);
    if flag != 0 {
        e.mem.set_u32(base + FIELD_C, VALUE);
        e.mem.set_u8(base + FIELD_15, VALUE_2);
    }
    e.mem.set_u32(base, RECORD_5);
    e.mem.set_u32(base + FIELD_10, RECORD_6);
    if flag != 0 {
        e.mem.set_u32(base + FIELD_C, VALUE_3);
        e.mem.set_u8(base + FIELD_15, 0);
    }
    this
}

// Typed from 00cf57e0
pub fn destruct(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const RECORD: u32 = 0x010c_6fb0;
    const RECORD_2: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    e.mem.set_u32(this.addr() + FIELD_10, RECORD);
    e.mem.set_u32(this.addr(), RECORD_2);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let size = u32::from(e.mem.u16(this.addr() + FIELD_4));
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00cf5830
pub fn get_offset(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD_C: u32 = 0xc;
    const FIELD_16: u32 = 0x16;
    let count = e.mem.i32(this.addr() + FIELD_C);
    count.wrapping_sub(i32::from(e.mem.u16(this.addr() + FIELD_16)))
}

// Typed from 00cf58c0
pub fn calc_content_statistics(e: &mut Engine, this: Ptr, collector: Ptr, _unused_1: u32) {
    const M_CHILD_SHAPE: u32 = 0x14;
    const SLOT: u32 = 0xc;
    const CHILD_SHAPE_NAME: u32 = 0x010c_c40c;
    const CLASS_RECORD: u32 = 0x0126_8910;
    let child = Ptr::<()>::new(e.mem.u32(this.byte_add(M_CHILD_SHAPE).addr()));
    e.vcall(
        collector.addr(),
        SLOT,
        &args![CHILD_SHAPE_NAME, child.addr(), 0u32],
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_0360,
        crate::havok::entity_simulation::calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(collector),
            crate::word_as(CLASS_RECORD)
        )
    );
}

// Typed from 00cf5e50
pub fn hkp_transform_shape_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const CONTAINER_VTABLE: u32 = 0x010c_6fd0;
    const CONTAINER_BASE_VTABLE: u32 = 0x010c_6fb0;
    const SHAPE_BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let child = e.mem.u32(this.addr() + FIELD_14);
    e.mem.set_u32(this.addr() + FIELD_10, CONTAINER_VTABLE);
    if child != 0 {
        e.call(0x00c9_05b0, &args![child]);
    }
    e.mem.set_u32(this.addr() + FIELD_10, CONTAINER_BASE_VTABLE);
    e.mem.set_u32(this.addr(), SHAPE_BASE_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let size = u32::from(e.mem.u16(this.addr() + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00cf5fe0
pub fn hk_statistics_collector_util_add_cstring(
    e: &mut Engine,
    member: u32,
    string: u32,
    collector: u32,
) {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0x2c;
    const SLOT_2: u32 = 0x14;
    if string == 0 {
        return;
    }
    let length = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10d0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e,crate::word_as(string)); registers string).u32().wrapping_add(1);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let allocated = e.vcall(allocator, SLOT, &args![string, length]).u32();
    let name = e.mem.u32(member);
    e.vcall(
        collector,
        SLOT_2,
        &args![1u32, name, string, length, allocated],
    );
}

// Typed from 00cf61c0
pub fn hk_statistics_collector_util_get_array_element_size(e: &mut Engine, member: u32) -> i32 {
    const FIELD_D: u32 = 0xd;
    const FIELD_8: u32 = 8;
    const MEMBER_STRUCT: u8 = 0x19;
    let item_type = e.mem.u8(member + FIELD_D);
    if item_type == 0 {
        return -1;
    }
    let properties = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_68a0,
        crate::havok::methods::hk_class_member_get_class_member_type_properties(
            e,
            u32::from(item_type)
        )
    );
    let size = e.mem.i16(properties + FIELD_8);
    if size > 0 {
        return i32::from(size);
    }
    if e.mem.u8(properties) == MEMBER_STRUCT {
        let class = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_6910,
            crate::havok::fields::hk_class_member_get_struct_class(e, crate::word_as(member))
        );
        return engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_70d0,
            crate::havok::fields::hk_class_get_object_size(e, crate::word_as(class))
        );
    }
    -1
}

// Typed from 00cf6d20
pub fn set_offset(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const MASK: u16 = 0x8000;
    let count = e.mem.u16(this.addr() + FIELD_4);
    e.mem.set_u16(this.addr() + FIELD_4, count | MASK);
}

// Typed from 00cf74b0
pub fn get_step(e: &mut Engine, first: Ptr, second: Ptr) -> u32 {
    const STEP: u32 = 8;
    const STEP_2: u32 = 0xd4;
    let first_object = e.mem.u32(first.addr());
    let second_object = e.mem.u32(second.addr());
    if first_object == second_object {
        let first_key = e.mem.u32(first.addr().wrapping_add(STEP));
        let second_key = e.mem.u32(second.addr().wrapping_add(STEP));
        return u32::from(second_key < first_key);
    }
    let first_key = e.mem.u32(first_object.wrapping_add(STEP_2));
    let second_key = e.mem.u32(second_object.wrapping_add(STEP_2));
    u32::from(first_key < second_key)
}

// Typed from 00cf8730
pub fn hkp_simulation_step_delta_time(e: &mut Engine, this: Ptr, delta_time: f32) -> u32 {
    const FIELD_28: u32 = 0x28;
    const SLOT: u32 = 0x10;
    const LIMIT: u32 = 2;
    const SLOT_2: u32 = 0x14;
    const LIMIT_2: u32 = 3;
    const SLOT_3: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    let stage = e.mem.u32(base + FIELD_28);
    if (stage == 0) || (stage == 1) {
        e.vcall(base, SLOT, &args![engine_core::x87::x87_quiet(delta_time)]);
    }
    let stage = e.mem.u32(base + FIELD_28);
    if (stage == 0) || (stage == LIMIT) {
        e.vcall(base, SLOT_2, &args![]);
    }
    let stage = e.mem.u32(base + FIELD_28);
    if (stage == 0) || (stage == LIMIT_2) {
        e.vcall(base, SLOT_3, &args![]);
    }
    if e.mem.u32(base + FIELD_28) != 0 {
        let world = e.mem.u32(base + FIELD_C);
        if engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_3570,
            crate::havok::hkpworld_a::memory_watch_dog(e, crate::word_as(world))
        )
        .addr()
            != 0
        {
            let world = e.mem.u32(base + FIELD_C);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_1df0, crate::havok::world_utilities::hkpworldmemoryutil_object::hkp_world_memory_util_try_to_recover_from_memory_errors(e,crate::word_as(world)));
        }
    }
    e.mem.u32(base + FIELD_28)
}

// Typed from 00cf87c0
pub fn hkp_simulation_construct(e: &mut Engine, this: Ptr, world: u32) -> Ptr {
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_6: u32 = 6;
    const NO_SNAP_TIME: u32 = 0x0101_2054;
    const FIELD_20: u32 = 0x20;
    const SNAP_TOLERANCE: u32 = 0x0101_41cc;
    const SIMULATION_VTABLE: u32 = 0x010c_c4f4;
    const FIELD_24: u32 = 0x24;
    const FIELD_C: u32 = 0xc;
    const FIELD_28: u32 = 0x28;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    let base = this.addr();
    e.mem.set_u32(base + FIELD_14, 0);
    e.mem.set_u32(base + FIELD_18, 0);
    e.mem.set_u16(base + FIELD_6, 1);
    let no_snap = engine_core::x87::x87_quiet_bits(e.mem.u32(NO_SNAP_TIME));
    e.mem.set_u32(base + FIELD_20, no_snap);
    let tolerance = engine_core::x87::x87_quiet_bits(e.mem.u32(SNAP_TOLERANCE));
    e.mem.set_u32(base, SIMULATION_VTABLE);
    e.mem.set_u32(base + FIELD_24, tolerance);
    e.mem.set_u32(base + FIELD_C, world);
    e.mem.set_u32(base + FIELD_28, 0);
    e.mem.set_u8(base + FIELD_10, 1);
    e.mem.set_u32(base + FIELD_8, 0);
    this
}

// Typed from 00cfa430
pub fn hkp_simulation_reset_collision_information_for_entities(
    e: &mut Engine,
    this: Ptr,
    entities: u32,
    count: i32,
    world: u32,
    flags: u8,
) {
    const MASK: u8 = 2;
    const FIELD_78: u32 = 0x78;
    const ARGUMENT: u32 = 0x00cf_87a0;
    const MASK_2: u8 = 4;
    if (flags & MASK) != 0 {
        let collision_input = e.mem.u32(world + FIELD_78);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_9480, crate::havok::simple_contacts::hkpsimulation_vector::collision_pass_calls_the_callback_for_unseen_entries_and_releases_its_storage(e,crate::word_as(this),crate::word_as(entities),crate::word_as(count),crate::word_as(collision_input),crate::word_as(ARGUMENT),crate::word_as(0u32)));
    }
    if (flags & MASK_2) != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d1_a300,
            crate::havok::collision_agents::initialize_stride(
                e,
                crate::word_as(entities),
                crate::word_as(count)
            )
        );
    }
}

// Typed from 00cfcb80
pub fn object_get(_e: &mut Engine, a: u16, b: u16) -> u16 {
    a.min(b)
}

// Typed from 00cfce30
pub fn hkp_simple_constraint_contact_mgr_confirm_toi(
    e: &mut Engine,
    _this: Ptr,
    toi_event: Ptr,
    value: f32,
    word_3: u32,
) {
    const FIELD_27: u32 = 0x27;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const MASK: u8 = 8;
    const FIELD_E8: u32 = 0xe8;
    const FIELD_10: u32 = 0x10;
    const LIMIT: u8 = 5;
    const LIMIT_2: u8 = 4;
    let toi = toi_event.addr();
    let flags = e.mem.u8(toi + FIELD_27);
    let body_a = e.mem.u32(toi + FIELD_C);
    let world = e.mem.u32(body_a + FIELD_8);
    if (flags & MASK) != 0 {
        return;
    }
    let type_a = e.mem.u8(body_a + FIELD_E8);
    let body_b = e.mem.u32(toi + FIELD_10);
    if (type_a == LIMIT) || (type_a == LIMIT_2) {
        let type_b = e.mem.u8(body_b + FIELD_E8);
        if (type_b == LIMIT) || (type_b == LIMIT_2) {
            return;
        }
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_c480, crate::havok::continuous_monitor::hkpcontinuoussimulation_monitoring::hk_ls_do_simple_collision_response(e,crate::word_as(world),crate::word_as(toi_event),crate::word_as(engine_core::x87::x87_quiet(value)),crate::word_as(word_3)));
}

// Typed from 00cfd5e0
pub fn hkp_simple_constraint_contact_mgr_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    const SLOT: u32 = 0x18;
    const RECORD: u32 = 0x010c_c90c;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_2: u32 = 2;
    const RECORD_2: u32 = 0x010c_c900;
    const FIELD_28: u32 = 0x28;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_24: u32 = 0x24;
    const SLOT_2: u32 = 0x14;
    const ARGUMENT: u32 = 3;
    const RECORD_3: u32 = 0x010c_c8f4;
    const SLOT_3: u32 = 0x1c;
    let base = this.addr();
    let target = collector.addr();
    e.vcall(target, SLOT, &args![RECORD]);
    let atom = e.mem.u32(base + FIELD_3C);
    let atom_size = u32::from(e.mem.u16(atom + FIELD_2));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_6fb0,
        crate::havok::components::hk_statistics_collector_add_normal_chunk(
            e,
            crate::word_as(collector),
            crate::word_as(RECORD_2),
            crate::word_as(atom),
            crate::word_as(atom_size),
            0u32
        )
    );
    let capacity = e.mem.u32(base + FIELD_28);
    if ((i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0) || (e.mem.u8(target + FIELD_10) != 0) {
        let ids = e.mem.u32(base + FIELD_20);
        let size = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_6f80,
            crate::havok::methods::hk_statistics_collector_get_allocated_size(
                e,
                crate::word_as(ids),
                crate::word_as(capacity & MASK)
            )
        );
        let ids = e.mem.u32(base + FIELD_20);
        let count = e.mem.u32(base + FIELD_24);
        e.vcall(target, SLOT_2, &args![ARGUMENT, RECORD_3, ids, count, size]);
    }
    e.vcall(target, SLOT_3, &args![]);
}

// Typed from 00cfda50
pub fn hkp_simple_contact_constraint_data_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_28: u32 = 0x28;
    const RECORD: u32 = 0x010c_c934;
    const FIELD_2: u32 = 2;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const FIELD_C: u32 = 0xc;
    const SLOT_2: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const RECORD_2: u32 = 0x8000_0000;
    const RECORD_3: u32 = 0x0102_e388;
    let base = this.addr();
    let atom = e.mem.u32(base + FIELD_28);
    e.mem.set_u32(base, RECORD);
    if atom != 0 {
        let size = engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_2440, crate::havok::collision_utilities::hkpconstraintatomutil_dispatch::atom_size_round_up(e,crate::word_as(u32::from(e.mem.u16(atom + FIELD_2)))); registers u32::from(e.mem.u16(atom + FIELD_2)))
            .u32();
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![atom, size]);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(base + FIELD_14);
    e.mem.set_u32(base + FIELD_10, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(base + FIELD_C);
        e.vcall(allocator, SLOT_2, &args![data, capacity & MASK]);
    }
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + FIELD_14, RECORD_2);
    e.mem.set_u32(base, RECORD_3);
}

// Typed from 00d01a80
pub fn hkp_collidable_bounding_volume_data_deallocate(e: &mut Engine, this: Ptr) {
    const FIELD_24: u32 = 0x24;
    const FIELD_22: u32 = 0x22;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const SHIFT: u32 = 5;
    const FIELD_28: u32 = 0x28;
    const STEP: u32 = 3;
    const MASK: u32 = 0xffff_fffc;
    const STRIDE: u32 = 4;
    const FIELD_20: u32 = 0x20;
    let entries = e.mem.u32(this.addr() + FIELD_24);
    let count = u32::from(e.mem.u16(this.addr() + FIELD_22));
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    e.vcall(allocator, SLOT, &args![entries, count << SHIFT]);
    let count = u32::from(e.mem.u16(this.addr() + FIELD_22));
    let words = e.mem.u32(this.addr() + FIELD_28);
    let rounded = count.wrapping_add(STEP) & MASK;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    e.vcall(allocator, SLOT, &args![words, rounded.wrapping_mul(STRIDE)]);
    e.mem.set_u32(this.addr() + FIELD_24, 0);
    e.mem.set_u32(this.addr() + FIELD_28, 0);
    e.mem.set_u16(this.addr() + FIELD_20, 0);
    e.mem.set_u16(this.addr() + FIELD_22, 0);
}

// Typed from 00d01ae0
pub fn hkp_collidable_bounding_volume_data_allocate(e: &mut Engine, this: Ptr, count: u32) {
    const FIELD_20: u32 = 0x20;
    const FIELD_22: u32 = 0x22;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const SHIFT: u32 = 5;
    const FIELD_3: u32 = 3;
    const MASK: u32 = 0xffff_fffc;
    const FIELD_24: u32 = 0x24;
    const STRIDE: u32 = 4;
    const FIELD_28: u32 = 0x28;
    e.mem.set_u16(
        this.addr() + FIELD_20,
        u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        this.addr() + FIELD_22,
        u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]]),
    );
    if count != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let entries = e
            .vcall(
                allocator,
                SLOT,
                &args![
                    u32::from(u16::from_le_bytes([
                        count.to_le_bytes()[0],
                        count.to_le_bytes()[1]
                    ])) << SHIFT
                ],
            )
            .u32();
        let rounded = ((u32::from(e.mem.u16(this.addr() + FIELD_22))) + FIELD_3) & MASK;
        e.mem.set_u32(this.addr() + FIELD_24, entries);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let words = e
            .vcall(allocator, SLOT, &args![rounded.wrapping_mul(STRIDE)])
            .u32();
        e.mem.set_u32(this.addr() + FIELD_28, words);
    }
}

// Typed from 00d01ce0
pub fn hkpworldmemoryutil_get_offset(e: &mut Engine, world: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_28: u32 = 0x28;
    const LIMIT: u32 = 2;
    const SLOT: u32 = 0x14;
    const LIMIT_2: u32 = 3;
    const SLOT_2: u32 = 0x18;
    let w = world.addr();
    let simulation = e.mem.u32(w + FIELD_8);
    let mode = e.mem.u32(simulation + FIELD_28);
    if (mode == 0) || (mode == LIMIT) {
        let simulation = e.mem.u32(w + FIELD_8);
        e.vcall(simulation, SLOT, &args![]);
    }
    let simulation = e.mem.u32(w + FIELD_8);
    let mode = e.mem.u32(simulation + FIELD_28);
    if (mode == 0) || (mode == LIMIT_2) {
        e.vcall(simulation, SLOT_2, &args![]).u32()
    } else {
        mode
    }
}

// Typed from 00d02220
pub fn hkpmultithreadedsimulation_get_offset(e: &mut Engine, out: u32, a: u32, b: u32) -> u32 {
    const FIELD_48: u32 = 0x48;
    const FIELD_D4: u32 = 0xd4;
    let a_block = e.mem.u32(a + FIELD_48);
    let a_object = e.mem.u32(a_block);
    let b_block = e.mem.u32(b + FIELD_48);
    let b_object = e.mem.u32(b_block);
    let less = e.mem.u32(a_object + FIELD_D4) < e.mem.u32(b_object + FIELD_D4);
    e.mem.set_u8(out, u8::from(less));
    out
}

// Typed from 00d04300
pub fn mt_entity_entity_broad_phase_listener_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const LISTENER_BASE_VTABLE: u32 = 0x010c_63bc;
    e.mem.set_u32(this.addr(), LISTENER_BASE_VTABLE);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00d04440
pub fn hkjobqueue_get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_18: u32 = 0x18;
    const STEP: u32 = 0x18;
    let data = e.mem.u32(this.addr() + FIELD_18);
    e.mem.u32(data.wrapping_add(STEP))
}

// Typed from 00d06d50
pub fn get_slot(e: &mut Engine, this: Ptr, object: Ptr) -> u32 {
    const SLOT: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SLOT_2: u32 = 0x10;
    if object.is_null() {
        return 0;
    }
    let answer = e.vcall(object.addr(), SLOT, &args![]).u32();
    if answer != 0 {
        return answer;
    }
    let next = e.mem.u32(this.addr() + FIELD_C);
    if next == 0 {
        return 0;
    }
    e.vcall(next, SLOT_2, &args![object]).u32()
}

// Typed from 00d06d90
pub fn hk_statistics_collector_get_referenced_object_size(
    e: &mut Engine,
    this: Ptr,
    object: u32,
) -> u32 {
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x7fff;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x10;
    let base = this.addr();
    let size = u32::from(e.mem.u16(object + FIELD_4)) & MASK;
    if (size != 0) || (e.mem.u8(base + FIELD_10) == 0) {
        return size;
    }
    let finder = e.mem.u32(base + FIELD_C);
    let class = e.vcall(finder, SLOT, &args![object]).u32();
    if class == 0 {
        return 0;
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_70d0,
        crate::havok::fields::hk_class_get_object_size(e, crate::word_as(class))
    ))
    .u32()
}

// Typed from 00d06f80
pub fn hk_statistics_collector_get_allocated_size(e: &mut Engine, ptr: u32, size: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0x2c;
    if ptr == 0 {
        return size;
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    e.vcall(allocator, SLOT, &args![ptr, size]).u32()
}

// Typed from 00d070c0
pub fn hkp_simulation_island_add_constraint_to_critical_locked_island(
    e: &mut Engine,
    _this: Ptr,
    constraint: Ptr,
) {
    const FIELD_14: u32 = 0x14;
    const FIELD_8: u32 = 8;
    let owner = e.mem.u32(constraint.addr() + FIELD_14);
    let world = e.mem.u32(owner + FIELD_8);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_3c80,
        crate::havok::lifecycle::hkp_world_operation_util_add_constraint_to_critical_locked_island(
            e,
            crate::word_as(world),
            crate::word_as(constraint)
        )
    );
}

// Typed from 00d070e0
pub fn hkp_simulation_island_remove_constraint_from_critical_locked_island(
    e: &mut Engine,
    _this: Ptr,
    constraint: Ptr,
) {
    const FIELD_14: u32 = 0x14;
    const FIELD_8: u32 = 8;
    let owner = e.mem.u32(constraint.addr() + FIELD_14);
    let world = e.mem.u32(owner + FIELD_8);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_3da0, crate::havok::methods::hkp_world_operation_util_remove_constraint_from_critical_locked_island(e, crate::word_as(world), crate::word_as(constraint)));
}

// Typed from 00d07100
pub fn hkp_simulation_island_add_callback_request(
    e: &mut Engine,
    _this: Ptr,
    constraint: Ptr,
    request: u8,
) {
    const FIELD_30: u32 = 0x30;
    const FIELD_12: u32 = 0x12;
    let internal = e.mem.u32(constraint.addr() + FIELD_30);
    let old = e.mem.u8(internal + FIELD_12);
    e.mem.set_u8(internal + FIELD_12, old | request);
}

// Typed from 00d081f0
pub fn hkplinkedcollidable_get_offset(e: &mut Engine, a: u32, b: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const FIELD_14: u32 = 0x14;
    let a_object = e.mem.u32(a + FIELD_4);
    let b_object = e.mem.u32(b + FIELD_4);
    u32::from(e.mem.u32(a_object + FIELD_14) < e.mem.u32(b_object + FIELD_14))
}

// Typed from 00d08390
pub fn set_count_and_return_byte_size(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    const FIELD_38: u32 = 0x38;
    const SHIFT: u32 = 5;
    e.mem.set_u32(this.addr() + FIELD_38, count);
    count << SHIFT
}

// Typed from 00d083a0
pub fn initialize_offset_2(e: &mut Engine, this: Ptr, data: u32) {
    const FIELD_38: u32 = 0x38;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const SHIFT: u32 = 4;
    let base = this.addr();
    let count = e.mem.u32(base + FIELD_38);
    e.mem.set_u32(base + FIELD_30, data);
    e.mem
        .set_u32(base + FIELD_34, (count << SHIFT).wrapping_add(data));
}

// Typed from 00d083e0
pub fn query_read_word_at_88(e: &mut Engine, object: Ptr) -> u32 {
    const FIELD_10: u32 = 0x10;
    let delta = u32::from_ne_bytes(
        (i32::from(i8::from_ne_bytes(
            (e.mem.u8(object.addr() + FIELD_10)).to_ne_bytes(),
        )))
        .to_ne_bytes(),
    );
    let part = object.addr().wrapping_add(delta);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2a00,
        crate::havok::fields::hkpworldobject_read_u32_at_88(e, crate::word_as(part))
    )
}

// Typed from 00d08400
pub fn hkp_world_object_set_tree_data(e: &mut Engine, collidable: Ptr, value: u16) {
    const FIELD_10: u32 = 0x10;
    let offset = i32::from(e.mem.i8(collidable.addr() + FIELD_10));
    let object = collidable
        .addr()
        .wrapping_add(u32::from_ne_bytes(offset.to_ne_bytes()));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_29f0,
        crate::havok::fields::hkpworldobject_write_u32_at_88(
            e,
            crate::word_as(Ptr::<()>::new(object)),
            u32::from(value)
        )
    );
}

// Typed from 00d0a1a0
pub fn construct_4(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_4: u32 = 4;
    const RECORD: u32 = 0x010c_cfac;
    const RECORD_2: u32 = 0x010c_cfa0;
    e.mem.set_u32(this.addr() + FIELD_4, RECORD);
    e.mem.set_u32(this.addr(), RECORD_2);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00d0a2b0
pub fn set_offset_2(e: &mut Engine, this: Ptr, other: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    if (e.mem.u32(other.addr() + FIELD_10)) != 0 {
        e.mem.set_u8(this.addr() + FIELD_8, 1);
    }
}

// Typed from 00d0a340
pub fn update_offset(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD_D: u32 = 0xd;
    const FIELD_C: u32 = 0xc;
    const STEP: u32 = 0x14;
    if (e.mem.u8(this.addr() + FIELD_D)) == 0 {
        e.mem.set_u8(this.addr() + FIELD_C, 1);
        return;
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_a270,
        crate::havok::lifecycle::invoke_field_10(
            e,
            crate::word_as(this.addr().wrapping_sub(STEP)),
            crate::word_as(value)
        )
    );
}

// Typed from 00d0a360
pub fn update_offset_2(e: &mut Engine, this: Ptr, other: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_9: u32 = 9;
    const STEP: u32 = 0x18;
    const FIELD_8: u32 = 8;
    if (e.mem.u32(other.addr() + FIELD_10)) == 0 {
        return;
    }
    if (e.mem.u8(this.addr() + FIELD_9)) != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_a270,
            crate::havok::lifecycle::invoke_field_10(
                e,
                crate::word_as(this.addr().wrapping_sub(STEP)),
                crate::word_as(other)
            )
        );
        return;
    }
    e.mem.set_u8(this.addr() + FIELD_8, 1);
}

// Typed from 00d0a4f0
pub fn hk_kd_tree_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x010c_d278;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x010c_d25c;
    const FIELD_18: u32 = 0x18;
    const RECORD_3: u32 = 0x010c_d244;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x50;
    const RECORD_4: u32 = 0x0102_e388;
    const RECORD_5: u32 = 0x0104_e3d0;
    const RECORD_6: u32 = 0x0102_f13c;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_14, RECORD_2);
    e.mem.set_u32(base + FIELD_18, RECORD_3);
    let owner = e.mem.u32(base + FIELD_1C);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_17a0,
        crate::havok::hkpworld_a::null_entity_listener(
            e,
            crate::word_as(owner),
            crate::word_as(base + FIELD_14)
        )
    );
    let owner = e.mem.u32(base + FIELD_1C);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_17f0,
        crate::havok::hkpworld_a::null_phantom_listener(
            e,
            crate::word_as(owner),
            crate::word_as(base + FIELD_18)
        )
    );
    let tree = e.mem.u32(base + FIELD_10);
    if tree != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_7850,
            crate::havok::methods::hk_kd_tree_destructor(e, crate::word_as(tree))
        );
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![tree, ARGUMENT]);
    }
    e.mem.set_u32(base, RECORD_4);
    e.mem.set_u32(base + FIELD_18, RECORD_5);
    e.mem.set_u32(base + FIELD_14, RECORD_6);
}

// Typed from 00d0ad90
pub fn set_offset_3(e: &mut Engine, this: Ptr, flag: u8) {
    const FIELD_20: u32 = 0x20;
    e.mem.set_u8(this.addr() + FIELD_20, u8::from(flag == 0));
}

// Typed from 00d0ae30
pub fn invoke_part_call(e: &mut Engine, this: Ptr, object: u32) {
    const STEP: u32 = 8;
    const STEP_2: u32 = 0xc;
    const STEP_3: u32 = 4;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_e280,
        crate::havok::methods::invoke_world_remove_post_simulation_listener(
            e,
            crate::word_as(base.wrapping_add(STEP)),
            crate::word_as(object)
        )
    );
    let owner = base.wrapping_sub(STEP_2);
    let first = if owner != 0 {
        base.wrapping_sub(STEP_3)
    } else {
        0u32
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_1750,
        crate::havok::hkpworld_a::null_constraint_listener(
            e,
            crate::word_as(object),
            crate::word_as(first)
        )
    );
    let second = if owner != 0 { base } else { 0u32 };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_1a70,
        crate::havok::hkpworld_b::remove_world_deletion_listener(
            e,
            crate::word_as(object),
            crate::word_as(second)
        )
    );
    e.call(0x00c9_05b0, &args![owner]);
}

// Typed from 00d0b230
pub fn hkp_default_world_maintenance_mgr_init(e: &mut Engine, this: Ptr, world: Ptr) {
    const FIELD_8: u32 = 8;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    let time = engine_core::x87::x87_quiet_bits(e.mem.u32(this.addr() + FIELD_8));
    let simulation = e.mem.u32(world.addr() + FIELD_8);
    e.mem.set_u32(simulation + FIELD_14, time);
    e.mem.set_u32(simulation + FIELD_18, time);
}

// Typed from 00d0b250
pub fn hkpdefaultworldmaintenancemgr_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const DEFAULT_TIME: u32 = 0x010c_d368;
    const FIELD_8: u32 = 8;
    const FIELD_6: u32 = 6;
    const DEFAULT_INTERVAL: u32 = 0x010c_d364;
    const FIELD_C: u32 = 0xc;
    const VTABLE: u32 = 0x010c_d34c;
    let me = this.addr();
    let time = engine_core::x87::x87_quiet_bits(e.mem.u32(DEFAULT_TIME));
    e.mem.set_u32(me + FIELD_8, time);
    e.mem.set_u16(me + FIELD_6, 1);
    let interval = engine_core::x87::x87_quiet_bits(e.mem.u32(DEFAULT_INTERVAL));
    e.mem.set_u32(me + FIELD_C, interval);
    e.mem.set_u32(me, VTABLE);
    this
}

// Typed from 00d0b5d0
pub fn hkpbroadphaseborder_get_offset(e: &mut Engine, a: u32, b: u32) -> u32 {
    const FIELD_D4: u32 = 0xd4;
    u32::from(e.mem.u32(a + FIELD_D4) < e.mem.u32(b + FIELD_D4))
}

// Typed from 00d0bc20
pub fn hkpcontinuoussimulation_get_event_flags(
    e: &mut Engine,
    result: u32,
    event: u32,
    arg: u32,
) -> u32 {
    const EVENT_FLAGS: u32 = 0x27;
    const EVENT_CONTACT_MANAGER: u32 = 0x14;
    const SLOT: u32 = 0x44;
    const SHIFT: u8 = 3;
    let flags = e.mem.u8(event + EVENT_FLAGS);
    e.mem.set_u8(event + EVENT_FLAGS, flags | 1);
    let manager = e.mem.u32(event + EVENT_CONTACT_MANAGER);
    e.vcall(manager, SLOT, &args![event, arg]);
    let flags = e.mem.u8(event + EVENT_FLAGS);
    e.mem.set_u8(result, (!(flags >> SHIFT)) & 1);
    result
}

// Typed from 00d0bc60
pub fn hkpcontinuoussimulation_get_step(e: &mut Engine, out: Ptr, first: Ptr, second: Ptr) -> u32 {
    const STEP: u32 = 0xd4;
    let first_key = e.mem.u32(first.addr().wrapping_add(STEP));
    let second_key = e.mem.u32(second.addr().wrapping_add(STEP));
    e.mem.set_u8(out.addr(), u8::from(first_key < second_key));
    out.addr()
}

// Typed from 00d0c8d0
pub fn hkp_continuous_simulation_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused_1: u32,
) {
    const EVENT_CAPACITY: u32 = 0x38;
    const FIELD_10: u32 = 0x10;
    const EVENT_DATA: u32 = 0x30;
    const MASK: u32 = 0x3fff_ffff;
    const TOI_EVENT_SIZE: u32 = 0x70;
    const EVENT_COUNT: u32 = 0x34;
    const SLOT: u32 = 0x14;
    const ARGUMENT: u32 = 3;
    const STATISTICS_NAME_TOI_EVENTS: u32 = 0x010c_d434;
    const TOI_RESOURCE_MANAGER: u32 = 0x48;
    const SLOT_2: u32 = 0xc;
    const STATISTICS_NAME_TOI_RESOURCE_MANAGER: u32 = 0x010c_d420;
    const SIM_ENTITIES_MAP: u32 = 0x3c;
    const STATISTICS_NAME_ENTITIES_MAP: u32 = 0x010c_d3f8;
    const STATISTICS_BASE_ARGUMENT: u32 = 0x0126_9514;
    let this_address = this.addr();
    let capacity = e.mem.u32(this.byte_add(EVENT_CAPACITY).addr());
    if ((i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0) || (e.mem.u8(collector + FIELD_10) != 0)
    {
        let data = e.mem.u32(this.byte_add(EVENT_DATA).addr());
        let allocated = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_6f80,
            crate::havok::methods::hk_statistics_collector_get_allocated_size(
                e,
                crate::word_as(data),
                crate::word_as((capacity & MASK).wrapping_mul(TOI_EVENT_SIZE))
            )
        );
        let count = e.mem.i32(this.byte_add(EVENT_COUNT).addr());
        e.vcall(
            collector,
            SLOT,
            &args![
                ARGUMENT,
                STATISTICS_NAME_TOI_EVENTS,
                data,
                (u32::from_ne_bytes(count.to_ne_bytes())).wrapping_mul(TOI_EVENT_SIZE),
                allocated
            ],
        );
    }
    let manager = Ptr::<()>::new(e.mem.u32(this.byte_add(TOI_RESOURCE_MANAGER).addr()));
    e.vcall(
        collector,
        SLOT_2,
        &args![STATISTICS_NAME_TOI_RESOURCE_MANAGER, manager.addr(), 0u32],
    );
    let map = this_address + SIM_ENTITIES_MAP;
    let map_size = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_17e0,
        crate::havok::methods::hk_map_base_u32_get_mem_size(e, crate::word_as(map))
    );
    let map_data = e.mem.u32(map);
    let allocated = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_6f80,
        crate::havok::methods::hk_statistics_collector_get_allocated_size(
            e,
            crate::word_as(map_data),
            crate::word_as(map_size)
        )
    );
    let map_data = e.mem.u32(map);
    e.vcall(
        collector,
        SLOT,
        &args![
            1u32,
            STATISTICS_NAME_ENTITIES_MAP,
            map_data,
            map_size,
            allocated
        ],
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_0360,
        crate::havok::entity_simulation::calc_content_statistics(
            e,
            crate::word_as(this_address),
            crate::word_as(collector),
            crate::word_as(STATISTICS_BASE_ARGUMENT)
        )
    );
}

// Typed from 00d10860
pub fn hkp_entity_entity_broad_phase_listener_remove_collision_pair(
    e: &mut Engine,
    _this: Ptr,
    pair: Ptr,
) {
    const FIELD_5: u32 = 5;
    const FIELD_4: u32 = 4;
    let pair = pair.addr();
    let first_handle = e.mem.u32(pair);
    let first = first_handle.wrapping_add(u32::from_ne_bytes(
        i32::from(e.mem.i8(first_handle + FIELD_5)).to_ne_bytes(),
    ));
    let second_handle = e.mem.u32(pair + FIELD_4);
    let second = second_handle.wrapping_add(u32::from_ne_bytes(
        i32::from(e.mem.i8(second_handle + FIELD_5)).to_ne_bytes(),
    ));
    let agent = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_dd70,
        super::collision_manifolds::hk_agent_nn_machine_find_agent(
            e,
            Ptr::new(first),
            Ptr::new(second)
        )
    )
    .addr();
    if agent != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_10b0, crate::havok::world_utilities::hkpworldagentutil_computation::hkp_world_agent_util_remove_agent(e,crate::word_as(agent)));
    }
}

// Typed from 00d11620
pub fn get_num_objects(e: &mut Engine, this: Ptr) -> i32 {
    const NODE_COUNT: u32 = 0xa4;
    e.mem.i32(this.byte_add(NODE_COUNT).addr()).wrapping_sub(1)
}

// Typed from 00d11630
pub fn get_aabb_cache_size(e: &mut Engine, this: Ptr) -> i32 {
    const NODE_COUNT: u32 = 0xa4;
    const MARKER_COUNT: u32 = 0xd0;
    const STRIDE: i32 = 3;
    const STRIDE_2: i32 = 8;
    const STEP: i32 = 0x24;
    let nodes = e.mem.i32(this.byte_add(NODE_COUNT).addr());
    let markers = e.mem.i32(this.byte_add(MARKER_COUNT).addr());
    nodes
        .wrapping_sub(markers)
        .wrapping_mul(STRIDE)
        .wrapping_mul(STRIDE_2)
        .wrapping_add(STEP)
}

// Typed from 00d19d70
pub fn hkp3axissweep_get(_e: &mut Engine, first: u16, second: u16) -> u16 {
    if first > second {
        first
    } else {
        second
    }
}

// Typed from 00d1df70
pub fn hkp_keyframed_rigid_motion_set_stored_motion(e: &mut Engine, this: Ptr, stored: Ptr) {
    const FIELD_118: u32 = 0x118;
    if stored.addr() != 0 {
        e.call(0x00c9_0510, &args![stored]);
    }
    let held = e.mem.u32(this.addr() + FIELD_118);
    if held != 0 {
        e.call(0x00c9_05b0, &args![held]);
    }
    e.mem.set_u32(this.addr() + FIELD_118, stored.addr());
}

// Typed from 00d1dff0
pub fn hkp_keyframed_rigid_motion_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_118: u32 = 0x118;
    const KEYFRAMED_MOTION_VTABLE: u32 = 0x010c_6bec;
    const REFERENCED_OBJECT_VTABLE: u32 = 0x0102_e388;
    let held = e.mem.u32(this.addr() + FIELD_118);
    e.mem.set_u32(this.addr(), KEYFRAMED_MOTION_VTABLE);
    if held != 0 {
        e.call(0x00c9_05b0, &args![held]);
    }
    e.mem.set_u32(this.addr(), REFERENCED_OBJECT_VTABLE);
}

// Typed from 00d1e810
pub fn hkp_box_motion_set_inertia_inv_local(e: &mut Engine, this: Ptr, inertia: Ptr) {
    const FIELD_14: u32 = 0x14;
    const FIELD_28: u32 = 0x28;
    const INVERSE_INERTIA: u32 = 0xc0;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let motion = this.addr();
    let matrix = inertia.addr();
    let x = e.mem.u32(matrix);
    let y = e.mem.u32(matrix + FIELD_14);
    let z = e.mem.u32(matrix + FIELD_28);
    let inverse_mass = e.mem.u32((motion + INVERSE_INERTIA) + FIELD_C);
    e.mem.set_u32(motion + INVERSE_INERTIA, x);
    e.mem.set_u32((motion + INVERSE_INERTIA) + FIELD_4, y);
    e.mem.set_u32((motion + INVERSE_INERTIA) + FIELD_8, z);
    e.mem
        .set_u32((motion + INVERSE_INERTIA) + FIELD_C, inverse_mass);
}

// Typed from 00d1f620
pub fn hkp_simple_shape_phantom_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused_1: u32,
) {
    const PHANTOM_CLASS: u32 = 0x0126_902c;
    const FIELD_168: u32 = 0x168;
    const FIELD_10: u32 = 0x10;
    const FIELD_160: u32 = 0x160;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const FIELD_164: u32 = 0x164;
    const SLOT: u32 = 0x14;
    const ARGUMENT: u32 = 3;
    const OVERLAP_PTR_NAME: u32 = 0x010c_e148;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_7cf0,
        crate::havok::components::hkp_phantom_calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(collector),
            crate::word_as(PHANTOM_CLASS)
        )
    );
    let capacity = e.mem.u32(base + FIELD_168);
    if ((i32::from_ne_bytes(capacity.to_ne_bytes())) < 0) && (e.mem.u8(collector + FIELD_10) == 0) {
        return;
    }
    let data = e.mem.u32(base + FIELD_160);
    let allocated = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_6f80,
        crate::havok::methods::hk_statistics_collector_get_allocated_size(
            e,
            crate::word_as(data),
            crate::word_as((capacity & MASK).wrapping_mul(STRIDE))
        )
    );
    let data = e.mem.u32(base + FIELD_160);
    let used = e.mem.u32(base + FIELD_164).wrapping_mul(STRIDE);
    e.vcall(
        collector,
        SLOT,
        &args![ARGUMENT, OVERLAP_PTR_NAME, data, used, allocated],
    );
}

// Typed from 00d21a30
pub fn hkp_constraint_data_add_instance(
    e: &mut Engine,
    _this: Ptr,
    _constraint: Ptr,
    runtime: Ptr,
    size: u32,
) {
    if !runtime.is_null() {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00cb_1280,
            crate::dispatch::forward::hk_string_mem_set(
                e,
                crate::word_as(runtime),
                crate::word_as(0u32),
                crate::word_as(size)
            )
        );
    }
}

// Typed from 00d21de0
pub fn hkpconstraintatom_initialize_offset(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    const FIELD_9: u32 = 9;
    const FIELD_8: u32 = 8;
    const STEP: u8 = 5;
    const FIELD_A: u32 = 0xa;
    const STRIDE: u8 = 4;
    if flag != 0 {
        let sum = ((e.mem.u8(this.addr() + FIELD_9)).wrapping_add(e.mem.u8(this.addr() + FIELD_8)))
            .wrapping_add(STEP);
        e.mem
            .set_u8(this.addr() + FIELD_A, sum.wrapping_mul(STRIDE));
    }
    this
}

// Typed from 00d22d70
pub fn hk_display_capsule_build_geometry(e: &mut Engine, this: Ptr) {
    const FIELD_80: u32 = 0x80;
    const FIELD_88: u32 = 0x88;
    const FIELD_84: u32 = 0x84;
    const FIELD_60: u32 = 0x60;
    const FIELD_70: u32 = 0x70;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    let capsule = this.addr();
    let radius = engine_core::x87::x87_quiet(e.mem.f32(capsule + FIELD_80));
    let count_88 = e.mem.u32(capsule + FIELD_88);
    let count_84 = e.mem.u32(capsule + FIELD_84);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00da_16d0, crate::havok::geometry_and_allocators::hkgeometryutils_link::hk_geometry_utils_create_capsule_geometry(e,crate::word_as(capsule + FIELD_60),crate::word_as(capsule + FIELD_70),crate::word_as(radius.to_bits()),crate::word_as(count_88),crate::word_as(count_84),crate::word_as(capsule + FIELD_10),crate::word_as(capsule + FIELD_8)));
}

// Typed from 00d26210
pub fn nearest_hit_collector_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const PURE_VIRTUAL_VTABLE: u32 = 0x0101_e594;
    e.mem.set_u32(this.addr(), PURE_VIRTUAL_VTABLE);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00d268b0
pub fn calc_size_for_spu(e: &mut Engine, this: Ptr, param: u32, _unused_1: u32) -> i32 {
    const M_CHILD_SHAPE: u32 = 0x18;
    const SLOT: u32 = 0x18;
    const ARGUMENT: u32 = 0x100;
    const LIMIT: u32 = 0x100;
    const M_CHILD_SIZE: u32 = 0x1c;
    const VALUE: i32 = 0x30;
    let collection = Ptr::<()>::new(e.mem.u32(this.byte_add(M_CHILD_SHAPE).addr()));
    let size = e
        .vcall(collection.addr(), SLOT, &args![param, ARGUMENT])
        .u32();
    if size > LIMIT {
        return -1;
    }
    e.mem.set_u32(this.byte_add(M_CHILD_SIZE).addr(), size);
    VALUE
}

// Typed from 00d26ae0
pub fn get_aabb_impl(e: &mut Engine, this: Ptr, transform: Ptr, tolerance: f32, aabb: Ptr) {
    const M_CHILD_SHAPE: u32 = 0x18;
    const SLOT: u32 = 0x1c;
    let collection = Ptr::<()>::new(e.mem.u32(this.byte_add(M_CHILD_SHAPE).addr()));
    e.vcall(
        collection.addr(),
        SLOT,
        &args![transform, engine_core::x87::x87_quiet(tolerance), aabb],
    );
}

// Typed from 00d26b00
pub fn cast_ray_impl(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) -> u32 {
    const M_CHILD_SHAPE: u32 = 0x18;
    const SLOT: u32 = 0x20;
    let collection = Ptr::<()>::new(e.mem.u32(this.byte_add(M_CHILD_SHAPE).addr()));
    let height_field = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_6450,
        crate::havok::height_field::height_field_of(e, crate::word_as(collection))
    )
    .addr();
    e.vcall(height_field, SLOT, &args![first, second, third]);
    first
}

// Typed from 00d273f0
pub fn hk_buffered_stream_writer_tell(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0x20;
    let t = this.addr();
    let stream = e.mem.u32(t + FIELD_8);
    if stream == 0 {
        return i32::from_ne_bytes(e.mem.u32(t + FIELD_10).to_ne_bytes());
    }
    let inner = e.vcall(stream, SLOT, &args![]).i32();
    if inner < 0 {
        return -1;
    }
    i32::from_ne_bytes(
        e.mem
            .u32(t + FIELD_10)
            .wrapping_add(u32::from_ne_bytes(inner.to_ne_bytes()))
            .to_ne_bytes(),
    )
}

// Typed from 00d27420
pub fn hk_buffered_stream_writer_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    visitor: u32,
    _unused_2: u32,
) {
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0x14;
    const RECORD: u32 = 0x0108_0668;
    const FIELD_8: u32 = 8;
    const SLOT_2: u32 = 0xc;
    const RECORD_2: u32 = 0x010c_e43c;
    let t = this.addr();
    let buffer = e.mem.u32(t + FIELD_C);
    let limit = e.mem.u32(t + FIELD_14);
    e.vcall(visitor, SLOT, &args![1u32, RECORD, buffer, limit, 0u32]);
    let stream = e.mem.u32(t + FIELD_8);
    e.vcall(visitor, SLOT_2, &args![RECORD_2, stream, 0u32]);
}

// Typed from 00d27460
pub fn hk_buffered_stream_writer_hk_buffered_stream_writer(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
    size: u32,
) -> Ptr {
    const FIELD_8: u32 = 8;
    const FIELD_6: u32 = 6;
    const VTABLE: u32 = 0x010c_e448;
    const FIELD_18: u32 = 0x18;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 0x40;
    const FIELD_14: u32 = 0x14;
    const FIELD_C: u32 = 0xc;
    let t = this.addr();
    e.mem.set_u32(t + FIELD_8, stream);
    e.mem.set_u16(t + FIELD_6, 1);
    e.mem.set_u32(t, VTABLE);
    e.mem.set_u8(t + FIELD_18, 1);
    let stream = e.mem.u32(t + FIELD_8);
    if stream != 0 {
        e.call(0x00c9_0510, &args![stream]);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let buffer = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5620, crate::havok::matrix_and_memory_ops::hkmemoryrouter_sdk::hk_memory_router_aligned_alloc(e,crate::word_as(allocator),crate::word_as(size),crate::word_as(ARGUMENT)); registers allocator, size, ARGUMENT).u32();
    e.mem.set_u32(t + FIELD_14, size);
    e.mem.set_u32(t + FIELD_C, buffer);
    e.mem.set_u32(t + FIELD_10, 0);
    this
}

// Typed from 00d274c0
pub fn hk_buffered_stream_writer_hk_buffered_stream_writer_ov2(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
    clear: u8,
) -> Ptr {
    const FIELD_6: u32 = 6;
    const RECORD: u32 = 0x010c_e448;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    let t = this.addr();
    e.mem.set_u16(t + FIELD_6, 1);
    e.mem.set_u32(t, RECORD);
    e.mem.set_u32(t + FIELD_8, 0);
    e.mem.set_u32(t + FIELD_C, buffer);
    e.mem.set_u32(t + FIELD_10, 0);
    let limit = if clear != 0 {
        size.wrapping_sub(1)
    } else {
        size
    };
    e.mem.set_u32(t + FIELD_14, limit);
    e.mem.set_u8(t + FIELD_18, 0);
    if clear != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00cb_1280,
            crate::dispatch::forward::hk_string_mem_set(
                e,
                crate::word_as(buffer),
                crate::word_as(0u32),
                crate::word_as(size)
            )
        );
    }
    this
}

// Typed from 00d27ec0
pub fn update_small_array_grow(e: &mut Engine, this: Ptr, index: u32, source: Ptr, count: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_6: u32 = 6;
    const MASK: u16 = 0x3fff;
    const ARGUMENT: u32 = 0x30;
    const STRIDE: u32 = 0x30;
    let size = u32::from(e.mem.u16(this.addr() + FIELD_4));
    let new_size = size.wrapping_add(count);
    let tail = size.wrapping_sub(index);
    let capacity = u32::from((e.mem.u16(this.addr() + FIELD_6)) & MASK);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) < (i32::from_ne_bytes(new_size.to_ne_bytes())) {
        let doubled = capacity.wrapping_add(capacity);
        let target = if (i32::from_ne_bytes(new_size.to_ne_bytes()))
            < (i32::from_ne_bytes(doubled.to_ne_bytes()))
        {
            doubled
        } else {
            new_size
        };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_6c30,
            crate::havok::components::update_in_order(
                e,
                crate::word_as(this),
                crate::word_as(target),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let data = e.mem.u32(this.addr());
    let offset = index.wrapping_mul(STRIDE);
    let moved_to = data.wrapping_add(index.wrapping_add(count).wrapping_mul(STRIDE));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_cb70, crate::havok::memory_and_packfiles::hkmemutil_query::backward_copy_overlaps_correctly_at_every_unit_size(e,crate::word_as(moved_to),crate::word_as(data.wrapping_add(offset)),crate::word_as(tail.wrapping_mul(STRIDE))));
    let data = e.mem.u32(this.addr());
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_cb70, crate::havok::memory_and_packfiles::hkmemutil_query::backward_copy_overlaps_correctly_at_every_unit_size(e,crate::word_as(data.wrapping_add(offset)),crate::word_as(source),crate::word_as(count.wrapping_mul(STRIDE))));
    e.mem.set_u16(
        this.addr() + FIELD_4,
        u16::from_le_bytes([new_size.to_le_bytes()[0], new_size.to_le_bytes()[1]]),
    );
}

// Typed from 00d2b1f0
pub fn entity_removed_callback_2(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const M_WORLD: u32 = 8;
    let world = Ptr::<()>::new(e.mem.u32(this.byte_add(M_WORLD).addr()));
    if world.addr() != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_7510,
            crate::havok::hkpworld_i::remove_action_immediately(
                e,
                crate::word_as(world),
                crate::word_as(this)
            )
        );
    }
}

// Typed from 00d2b210
pub fn hkpunaryaction_update_world_detach_entity(e: &mut Engine, this: Ptr, entity: Ptr) {
    const M_ENTITY: u32 = 0x18;
    const M_WORLD: u32 = 8;
    let old = Ptr::<()>::new(e.mem.u32(this.byte_add(M_ENTITY).addr()));
    if old.addr() != 0 {
        let world = Ptr::<()>::new(e.mem.u32(this.byte_add(M_WORLD).addr()));
        if world.addr() != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_76a0,
                crate::havok::hkpworld_f::move_action_to_island(
                    e,
                    crate::word_as(this),
                    crate::word_as(old)
                )
            );
        }
        let old = Ptr::<()>::new(e.mem.u32(this.byte_add(M_ENTITY).addr()));
        e.call(0x00c9_05b0, &args![old]);
        e.mem
            .set_u32(this.byte_add(M_ENTITY).addr(), (Ptr::<()>::new(0)).addr());
    }
    e.mem.set_u32(this.byte_add(M_ENTITY).addr(), entity.addr());
    e.call(0x00c9_0510, &args![entity]);
    let world = Ptr::<()>::new(e.mem.u32(this.byte_add(M_WORLD).addr()));
    if world.addr() != 0 {
        let entity = Ptr::<()>::new(e.mem.u32(this.byte_add(M_ENTITY).addr()));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_2bd0,
            crate::havok::hkpworld_e::add_entity_action(
                e,
                crate::word_as(world),
                crate::word_as(this),
                crate::word_as(entity)
            )
        );
    }
}

// Typed from 00d2b260
pub fn hkp_unary_action_hkp_unary_action(
    e: &mut Engine,
    this: Ptr,
    entity: Ptr,
    user_data: u32,
) -> Ptr {
    const M_USER_DATA: u32 = 0x10;
    const FIELD_6: u32 = 6;
    const ACTION_VTABLE: u32 = 0x010c_c2fc;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const UNARY_ACTION_VTABLE: u32 = 0x010c_e528;
    const M_ENTITY: u32 = 0x18;
    e.mem.set_u32(this.byte_add(M_USER_DATA).addr(), user_data);
    e.mem.set_u16(this.addr() + FIELD_6, 1);
    e.mem.set_u32(this.addr(), ACTION_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_8, 0);
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(
            e,
            crate::word_as(this.addr() + FIELD_14)
        )
    );
    e.mem.set_u32(this.addr(), UNARY_ACTION_VTABLE);
    e.mem.set_u32(this.byte_add(M_ENTITY).addr(), entity.addr());
    if entity.addr() != 0 {
        e.call(0x00c9_0510, &args![entity]);
    }
    this
}

// Typed from 00d2b2b0
pub fn hkp_unary_action_destructor(e: &mut Engine, this: Ptr) {
    const M_ENTITY: u32 = 0x18;
    const UNARY_ACTION_VTABLE: u32 = 0x010c_e528;
    const ACTION_VTABLE: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const REFERENCED_OBJECT_VTABLE: u32 = 0x0102_e388;
    let entity = Ptr::<()>::new(e.mem.u32(this.byte_add(M_ENTITY).addr()));
    e.mem.set_u32(this.addr(), UNARY_ACTION_VTABLE);
    if entity.addr() != 0 {
        e.call(0x00c9_05b0, &args![entity]);
        e.mem
            .set_u32(this.byte_add(M_ENTITY).addr(), (Ptr::<()>::new(0)).addr());
    }
    e.mem.set_u32(this.addr(), ACTION_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(this.addr() + FIELD_14))
    );
    e.mem.set_u32(this.addr(), REFERENCED_OBJECT_VTABLE);
}

// Typed from 00d2b360
pub fn query_argument(e: &mut Engine, text: u32, buffer: u32) -> u32 {
    const ARGUMENT: u32 = 0x5c;
    const ARGUMENT_2: u32 = 0x2f;
    const RECORD: u32 = 0x010c_e598;
    const RECORD_2: u32 = 0x0106_3cbc;
    const RECORD_3: u32 = 0x010c_e594;
    const ARGUMENT_3: u32 = 2;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_1c10,
        crate::havok::streams_and_strings::hkstringbuf_dispatch::hk_string_buf_operator_assign(
            e,
            crate::word_as(buffer),
            crate::word_as(text)
        )
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_1840, crate::havok::array_growth_helpers::support_94_replaces_the_first_or_every_match_object::replaces_the_first_or_every_match(e,crate::word_as(buffer),crate::word_as(ARGUMENT),crate::word_as(ARGUMENT_2),crate::word_as(1u32)));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_2190, crate::havok::array_growth_helpers::support_94_replace_text_in_buffer_text_replace::replace_text_in_buffer(e,crate::word_as(buffer),crate::word_as(RECORD),crate::word_as(RECORD_2),crate::word_as(1u32)));
    if engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_1560, crate::havok::array_growth_helpers::support_94_answers_minus_one_when_the_search_finds_nothing_sdk::tells_whether_the_other_string_starts_the_text(e,crate::word_as(buffer),crate::word_as(RECORD_3)); registers buffer, RECORD_3).u32() != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_17d0, crate::havok::array_growth_helpers::support_94_answers_minus_one_when_the_search_finds_nothing_sdk::removes_bytes_from_the_front(e,crate::word_as(buffer),crate::word_as(ARGUMENT_3)));
    }
    e.mem.u32(buffer)
}

// Typed from 00d2b3b0
pub fn hk_default_error_is_enabled(e: &mut Engine, this: Ptr, out: Ptr, id: u32) -> Ptr {
    const FIELD_8: u32 = 8;
    let value = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(this.addr() + FIELD_8),crate::word_as(id),crate::word_as(0u32)); registers this.addr() + FIELD_8, id, 0u32)
        .u32();
    e.mem.set_u8(out.addr(), u8::from(value == 0));
    out
}

// Typed from 00d2b5c0
pub fn hk_default_error_set_enabled(e: &mut Engine, this: Ptr, id: u32, enabled: u8) {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    let map = this.addr() + FIELD_8;
    if enabled != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1fb0,
            crate::havok::operations::hkmap_query_m_hash_mod(
                e,
                crate::word_as(map),
                crate::word_as(id)
            )
        );
    } else {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1870,
            crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(
                e,
                crate::word_as(map),
                crate::word_as(allocator),
                crate::word_as(id),
                crate::word_as(1u32)
            )
        );
    }
}

// Typed from 00d2b640
pub fn hkdefaulterror_construct(e: &mut Engine, this: Ptr, callback: u32, user: u32) -> Ptr {
    const FIELD_6: u32 = 6;
    const RECORD: u32 = 0x010c_e5d4;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const RECORD_2: u32 = 0x8000_0000;
    const FIELD_24: u32 = 0x24;
    const FIELD_20: u32 = 0x20;
    let handler = this.addr();
    e.mem.set_u16(handler + FIELD_6, 1);
    e.mem.set_u32(handler, RECORD);
    let map = handler + FIELD_8;
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + FIELD_4, 0);
    e.mem.set_u32(map + FIELD_8, u32::MAX);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1fe0,
        crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(
            e,
            crate::word_as(map),
            crate::word_as(allocator),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(handler + FIELD_14, 0);
    e.mem.set_u32(handler + FIELD_18, 0);
    e.mem.set_u32(handler + FIELD_1C, RECORD_2);
    e.mem.set_u32(handler + FIELD_24, user);
    e.mem.set_u32(handler + FIELD_20, callback);
    this
}

// Typed from 00d2b6b0
pub fn hk_default_error_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_18: u32 = 0x18;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_8: u32 = 8;
    const RECORD_2: u32 = 0x0102_e388;
    let handler = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(handler + FIELD_1C);
    e.mem.set_u32(handler + FIELD_18, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let bytes = (capacity & MASK).wrapping_mul(STRIDE);
        let data = e.mem.u32(handler + FIELD_14);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(handler + FIELD_14, 0);
    e.mem.set_u32(handler + FIELD_1C, RECORD);
    let map = handler + FIELD_8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1a90,
        crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
            e,
            crate::word_as(map),
            crate::word_as(allocator)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words map);
    e.mem.set_u32(handler, RECORD_2);
}

// Typed from 00d2b790
pub fn hk_socket_reader_adapter_is_ok(e: &mut Engine, this: u32, out: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0xc;
    let socket = e.mem.u32(this + FIELD_8);
    e.vcall(socket, SLOT, &args![out]);
    out
}

// Typed from 00d2b800
pub fn hk_socket_writer_adapter_is_ok(e: &mut Engine, this: u32, out: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0xc;
    let socket = e.mem.u32(this + FIELD_8);
    e.vcall(socket, SLOT, &args![out]);
    out
}

// Typed from 00d2b820
pub fn hksocket_construct(e: &mut Engine) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x24;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x24;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_30a0,
        crate::havok::operations::construct_bsd_socket(
            e,
            crate::word_as(block),
            crate::word_as(u32::MAX)
        )
    )
    .addr()
}

// Typed from 00d2b8c0
pub fn hk_socket_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_14: u32 = 0x14;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    let base = this.addr();
    e.mem.set_u32(base + FIELD_14, BASE_OBJECT_VTABLE);
    e.mem.set_u32(base + FIELD_8, BASE_OBJECT_VTABLE);
    e.mem.set_u32(base, BASE_OBJECT_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let size = u32::from(e.mem.u16(base + FIELD_4));
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00d2bb10
pub fn hk_buffered_stream_reader_mark_supported(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    const FIELD_18: u32 = 0x18;
    let supported = (e.mem.u32(this.addr() + FIELD_18)) != 0;
    e.mem.set_u8(out, u8::from(supported));
    out
}

// Typed from 00d2bb20
pub fn hk_buffered_stream_reader_set_mark(e: &mut Engine, this: Ptr, limit: u32) -> bool {
    const FIELD_10: u32 = 0x10;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_18: u32 = 0x18;
    let t = this.addr();
    let position = e.mem.u32(t + FIELD_10);
    e.mem.set_u32(t + FIELD_1C, position);
    e.mem.set_u32(t + FIELD_20, limit);
    i32::from_ne_bytes(limit.to_ne_bytes())
        > i32::from_ne_bytes(e.mem.u32(t + FIELD_18).to_ne_bytes())
}

// Typed from 00d2bb40
pub fn hk_buffered_stream_reader_rewind_to_mark(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_10: u32 = 0x10;
    let t = this.addr();
    let mark = e.mem.u32(t + FIELD_1C);
    if (i32::from_ne_bytes(mark.to_ne_bytes())) < 0 {
        return 1;
    }
    e.mem.set_u32(t + FIELD_10, mark);
    0
}

// Typed from 00d2bb60
pub fn hk_buffered_stream_reader_seek_tell_supported(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x24;
    let stream = e.mem.u32(this.addr() + FIELD_8);
    e.vcall(stream, SLOT, &args![out]);
    out
}

// Typed from 00d2bb80
pub fn hk_buffered_stream_reader_seek(e: &mut Engine, this: Ptr, offset: u32, whence: u32) -> u32 {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x28;
    let t = this.addr();
    e.mem.set_u32(t + FIELD_1C, u32::MAX);
    e.mem.set_u32(t + FIELD_20, u32::MAX);
    e.mem.set_u32(t + FIELD_10, 0);
    e.mem.set_u32(t + FIELD_14, 0);
    let stream = e.mem.u32(t + FIELD_8);
    e.vcall(stream, SLOT, &args![offset, whence]).u32()
}

// Typed from 00d2bba0
pub fn hk_buffered_stream_reader_tell(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x2c;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    let t = this.addr();
    let stream = e.mem.u32(t + FIELD_8);
    let inner = e.vcall(stream, SLOT, &args![]).i32();
    if inner < 0 {
        return -1;
    }
    (i32::from_ne_bytes(
        e.mem
            .u32(t + FIELD_10)
            .wrapping_sub(e.mem.u32(t + FIELD_14))
            .to_ne_bytes(),
    ))
    .wrapping_add(inner)
}

// Typed from 00d2bbd0
pub fn construct_stream_buffer(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 0x40;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    let t = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5620, crate::havok::matrix_and_memory_ops::hkmemoryrouter_sdk::hk_memory_router_aligned_alloc(e,crate::word_as(allocator),crate::word_as(size),crate::word_as(ARGUMENT)); registers allocator, size, ARGUMENT).u32();
    e.mem.set_u32(t, block);
    e.mem.set_u32(t + FIELD_4, 0);
    e.mem.set_u32(t + FIELD_8, 0);
    e.mem.set_u32(t + FIELD_C, size);
    e.mem.set_u32(t + FIELD_10, u32::MAX);
    e.mem.set_u32(t + FIELD_14, u32::MAX);
    this
}

// Typed from 00d2bc10
pub fn destruct_stream_buffer(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    let block = e.mem.u32(this.addr());
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5660,
        crate::havok::world_shapes::hk_memory_router_aligned_free(
            e,
            crate::word_as(allocator),
            crate::word_as(block)
        )
    );
}

// Typed from 00d2bcd0
pub fn hk_stdio_stream_reader_read(e: &mut Engine, this: Ptr, buffer: u32, count: u32) -> i32 {
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    let file = e.mem.u32(this.addr() + FIELD_C);
    let read = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_b3a8,
        crate::crt::stdio_b::fread(
            e,
            crate::word_as(buffer),
            1u32,
            crate::word_as(count),
            crate::word_as(file)
        )
    ))
    .i32();
    if read < 1 {
        e.mem.set_u8(this.addr() + FIELD_10, 0);
    }
    read
}

// Typed from 00d2bd30
pub fn hk_stdio_stream_reader_seek(e: &mut Engine, this: Ptr, offset: u32, origin: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    let file = e.mem.u32(this.addr() + FIELD_C);
    let result = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_b65a,
        crate::crt::stdio_b::fseek(
            e,
            crate::word_as(file),
            crate::word_as(offset),
            crate::word_as(origin)
        )
    );
    u32::from(result != 0)
}

// Typed from 00d2bd60
pub fn hkstdiostreamreader_construct(e: &mut Engine, this: Ptr, name: u32) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const STDIO_READER_VTABLE: u32 = 0x010c_e6c0;
    const FIELD_10: u32 = 0x10;
    const MODE_READ_BINARY: u32 = 0x0106_e79c;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    e.mem.set_u16(base + FIELD_6, 1);
    e.mem.set_u32(base + FIELD_8, u32::MAX);
    e.mem.set_u32(base, STDIO_READER_VTABLE);
    e.mem.set_u8(base + FIELD_10, 1);
    let file = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_9a47,
        crate::crt::stdio::fopen(e, crate::word_as(name), crate::word_as(MODE_READ_BINARY))
    )
    .addr();
    e.mem.set_u32(base + FIELD_C, file);
    e.mem.set_u8(base + FIELD_10, u8::from(file != 0));
    this
}

// Typed from 00d2bda0
pub fn hk_base_object_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const STDIO_READER_VTABLE: u32 = 0x010c_e6c0;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    let base = this.addr();
    let file = e.mem.u32(base + FIELD_C);
    e.mem.set_u32(base, STDIO_READER_VTABLE);
    if file != 0 {
        e.call(0x00ec_9907, &args![file]);
    }
    e.mem.set_u32(base, BASE_OBJECT_VTABLE);
}

// Typed from 00d2bdd0
pub fn hk_seekable_stream_reader_set_mark(e: &mut Engine, this: Ptr, _unused_1: u32) -> bool {
    const SLOT: u32 = 0x2c;
    const FIELD_8: u32 = 8;
    let position = e.vcall(this.addr(), SLOT, &args![]).u32();
    e.mem.set_u32(this.addr() + FIELD_8, position);
    position == u32::MAX
}

// Typed from 00d2bdf0
pub fn hk_seekable_stream_reader_rewind_to_mark(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x28;
    let mark = e.mem.u32(this.addr() + FIELD_8);
    e.vcall(this.addr(), SLOT, &args![mark, 0u32]).u32()
}

// Typed from 00d2be30
pub fn hkstdiostreamwriter_initialize(e: &mut Engine, this: Ptr, name: Ptr, mode: Ptr) -> Ptr {
    const FILE: u32 = 8;
    let file = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_9a47,
        crate::crt::stdio::fopen(e, crate::word_as(name), crate::word_as(mode))
    ))
    .ptr::<()>();
    e.mem.set_u32(this.byte_add(FILE).addr(), file.addr());
    file
}

// Typed from 00d2bec0
pub fn hk_stdio_stream_writer_flush(e: &mut Engine, this: Ptr) -> i32 {
    const FILE: u32 = 8;
    let file = Ptr::<()>::new(e.mem.u32(this.byte_add(FILE).addr()));
    if file.is_null() {
        return 0;
    }
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_da70,
        crate::crt::misc2::fflush(e, crate::word_as(file))
    ))
    .i32()
}

// Typed from 00d2bed0
pub fn hk_stdio_stream_writer_is_ok(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const FILE: u32 = 8;
    let open = !((Ptr::<()>::new(e.mem.u32(this.byte_add(FILE).addr()))).is_null());
    e.mem.set_u8(out.addr(), u8::from(open));
    out
}

// Typed from 00d2bf00
pub fn hk_stdio_stream_writer_seek(e: &mut Engine, this: Ptr, offset: i32, origin: i32) -> u32 {
    const FILE: u32 = 8;
    let file = Ptr::<()>::new(e.mem.u32(this.byte_add(FILE).addr()));
    let result = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_b65a,
        crate::crt::stdio_b::fseek(
            e,
            crate::word_as(file),
            crate::word_as(offset),
            crate::word_as(origin)
        )
    );
    u32::from(result != 0)
}

// Typed from 00d2c000
pub fn hk_thread_memory_buf_alloc(e: &mut Engine, this: Ptr, size: Ptr) -> u32 {
    const SLOT: u32 = 4;
    let wanted = e.mem.u32(size.addr());
    e.vcall(this.addr(), SLOT, &args![wanted]).u32()
}

// Typed from 00d2c0f0
pub fn hk_thread_memory_get_memory_statistics(e: &mut Engine, this: Ptr, statistics: u32) {
    const ALLOCATOR: u32 = 4;
    const SLOT: u32 = 0x28;
    let allocator = e.mem.u32(this.addr() + ALLOCATOR);
    e.vcall(allocator, SLOT, &args![statistics]);
}

// Typed from 00d2c3a0
pub fn hkthreadmemory_initialize_offset(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    if first != 0 {
        e.mem.set_u32(this.addr() + FIELD_4, first);
        e.mem.set_u32(this.addr() + FIELD_8, second);
    } else {
        e.mem.set_u32(this.addr() + FIELD_4, 0);
    }
}

// Typed from 00d2c670
pub fn hk_thread_memory_can_alloc_total(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    const ALLOCATOR: u32 = 4;
    const SLOT: u32 = 0x24;
    let allocator = e.mem.u32(this.addr() + ALLOCATOR);
    e.vcall(allocator, SLOT, &args![size]).u32()
}

// Typed from 00d2c6d0
pub fn hk_thread_memory_buf_realloc(
    e: &mut Engine,
    this: Ptr,
    block: u32,
    old_size: i32,
    size: Ptr,
) -> u32 {
    const SLOT: u32 = 4;
    const SLOT_2: u32 = 8;
    let wanted = e.mem.i32(size.addr());
    let new_block = e.vcall(this.addr(), SLOT, &args![wanted]).u32();
    let wanted = e.mem.i32(size.addr());
    let copied = wanted.min(old_size);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00d2_caa0,
        crate::dispatch::forward::hk_mem_util_mem_cpy(
            e,
            crate::word_as(new_block),
            crate::word_as(block),
            crate::word_as(copied)
        )
    );
    e.vcall(this.addr(), SLOT_2, &args![block, old_size]);
    new_block
}

// Typed from 00d2dbe0
pub fn destruct_2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RECORD: u32 = 0x0104_da3c;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 8;
    e.mem.set_u32(this.addr(), RECORD);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![this, ARGUMENT]);
    }
    this
}

// Typed from 00d2dc10
pub fn hkp_simple_closest_contact_collector_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const COLLECTOR_BASE_VTABLE: u32 = 0x0104_da3c;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x30;
    e.mem.set_u32(this.addr(), COLLECTOR_BASE_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let heap = e.mem.u32(router + FIELD_10);
        e.vcall(heap, SLOT, &args![this.addr(), ARGUMENT]);
    }
    this
}

// Typed from 00d2dc40
pub fn hkp_symmetric_agent_flip_body_collector_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const VTABLE_COLLECTOR: u32 = 0x0104_e328;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0xc;
    e.mem.set_u32(this.addr(), VTABLE_COLLECTOR);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![this, ARGUMENT]);
    }
    this
}

// Typed from 00d2dda0
pub fn hkp_bv_tree_stream_agent_cleanup(e: &mut Engine, this: Ptr, param: u32) {
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_30: u32 = 0x30;
    const SLOT: u32 = 0;
    let this = this.addr();
    let dispatcher = e.mem.u32(this + FIELD_C);
    let contact_mgr = e.mem.u32(this + FIELD_8);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_42b0,
        crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_destroy(
            e,
            crate::word_as(this + FIELD_30),
            crate::word_as(dispatcher),
            crate::word_as(contact_mgr),
            crate::word_as(param)
        )
    );
    e.vcall(this, SLOT, &args![1u32]);
}

// Typed from 00d2ddf0
pub fn hkp_bv_tree_stream_agent_warp_time(
    e: &mut Engine,
    this: Ptr,
    old_time: f32,
    new_time: f32,
    third: u32,
) {
    const FIELD_30: u32 = 0x30;
    let old_time = engine_core::x87::x87_quiet(old_time);
    let new_time = engine_core::x87::x87_quiet(new_time);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_35f0,
        crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_warp_time(
            e,
            crate::word_as(this.addr() + FIELD_30),
            crate::word_as(old_time),
            crate::word_as(new_time),
            crate::word_as(third)
        )
    );
}

// Typed from 00d2de90
pub fn hkp_bv_tree_stream_agent_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    const FIELD_30: u32 = 0x30;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x14;
    const ARGUMENT: u32 = 3;
    const LABEL_SECTOR_PTRS: u32 = 0x010c_e828;
    let array = this.addr() + FIELD_30;
    let collector = collector.addr();
    let capacity = e.mem.u32(array + FIELD_8);
    if ((i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0) || (e.mem.u8(collector + FIELD_10) != 0)
    {
        let data = e.mem.u32(array);
        let bytes = (capacity & MASK).wrapping_mul(STRIDE);
        let allocated = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_6f80,
            crate::havok::methods::hk_statistics_collector_get_allocated_size(
                e,
                crate::word_as(data),
                crate::word_as(bytes)
            )
        );
        let used = e.mem.u32(array + FIELD_4).wrapping_mul(STRIDE);
        e.vcall(
            collector,
            SLOT,
            &args![ARGUMENT, LABEL_SECTOR_PTRS, data, used, allocated],
        );
    }
    let word = e.mem.u32(collector + FIELD_8);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_7250, crate::havok::box_contacts::hkpagentmachineutil_sdk::hkp_agent_machine_util_calc_1n_statistics(e,crate::word_as(array),crate::word_as(word),crate::word_as(collector)));
}

// Typed from 00d2f240
pub fn hkpmoppagent_install_table_and_call(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    _unused_2: u32,
    manager: u32,
) -> u32 {
    const FIELD_14: u32 = 0x14;
    const FIELD_24: u32 = 0x24;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x40;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x40;
    const RECORD: u32 = 0x010c_e96c;
    let shape_a = e.mem.u32(body_a);
    let first = e.mem.u32(shape_a + FIELD_14);
    let shape_b = e.mem.u32(body_b);
    let second = e.mem.u32(shape_b + FIELD_14);
    let first_below = e.mem.i32(first + FIELD_24) < e.mem.i32(second + FIELD_24);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let built = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_f220,
        crate::havok::lifecycle::hkpmoppagent_construct(
            e,
            crate::word_as(block),
            crate::word_as(manager)
        )
    )
    .addr();
    if first_below {
        return built;
    }
    e.mem.set_u32(block, RECORD);
    block
}

// Typed from 00d2f380
pub fn hkpmoppagent_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_AGENT_BASE: u32 = 0x010c_e8f4;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 0xc;
    const RECORD: u32 = 0x8000_0000;
    const VTABLE_BASE: u32 = 0x0102_e388;
    let me = this.addr();
    e.mem.set_u32(me, VTABLE_AGENT_BASE);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(me + FIELD_14);
    e.mem.set_u32(me + FIELD_10, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(me + FIELD_C);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK).wrapping_mul(STRIDE)],
        );
    }
    e.mem.set_u32(me + FIELD_C, 0);
    e.mem.set_u32(me + FIELD_14, RECORD);
    e.mem.set_u32(me, VTABLE_BASE);
}

// Typed from 00d32ae0
pub fn calc_statistics(e: &mut Engine, _unused_0: u32, entry: Ptr, input: u32, collector: Ptr) {
    const FIELD_B: u32 = 0xb;
    const MASK: u8 = 0x20;
    const SLOT: u32 = 0x18;
    const AGENT_NAME: u32 = 0x010c_eb2c;
    const FIELD_10: u32 = 0x10;
    const SLOT_2: u32 = 0x1c;
    if ((e.mem.u8(entry.addr() + FIELD_B)) & MASK) != 0 {
        return;
    }
    e.vcall(collector.addr(), SLOT, &args![AGENT_NAME]);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_7250, crate::havok::box_contacts::hkpagentmachineutil_sdk::hkp_agent_machine_util_calc_1n_statistics(e,crate::word_as(entry.addr() + FIELD_10),crate::word_as(input),crate::word_as(collector)));
    e.vcall(collector.addr(), SLOT_2, &args![]);
}

// Typed from 00d32b20
pub fn hkpconvexlistagent3_query_invalidate_tim(
    e: &mut Engine,
    _unused_0: u32,
    entry: Ptr,
    word_3: u32,
) -> u32 {
    const FIELD_B: u32 = 0xb;
    const MASK: u8 = 0x20;
    const FIELD_10: u32 = 0x10;
    if ((e.mem.u8(entry.addr() + FIELD_B)) & MASK) != 0 {
        return entry.addr();
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00da_3510, crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_invalidate_tim(e,crate::word_as(entry.addr() + FIELD_10),crate::word_as(word_3)); registers entry.addr() + FIELD_10, word_3)
        .u32()
}

// Typed from 00d32b40
pub fn hkpconvexlistagent3_query_warp_time(
    e: &mut Engine,
    _unused_0: u32,
    entry: Ptr,
    time_1: u32,
    time_2: u32,
    word_5: u32,
) -> u32 {
    const FIELD_B: u32 = 0xb;
    const MASK: u8 = 0x20;
    const FIELD_10: u32 = 0x10;
    if ((e.mem.u8(entry.addr() + FIELD_B)) & MASK) != 0 {
        return entry.addr();
    }
    let first = engine_core::x87::x87_quiet_bits(time_1);
    let second = engine_core::x87::x87_quiet_bits(time_2);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00da_35f0, crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_warp_time(e,crate::word_as(entry.addr() + FIELD_10),crate::word_as(first),crate::word_as(second),crate::word_as(word_5)); registers entry.addr() + FIELD_10, first, second, word_5)
    .u32()
}

// Typed from 00d32b70
pub fn hkpconvexlistagent3_update_predicate_create(
    e: &mut Engine,
    input: u32,
    word_2: u32,
    entry: Ptr,
) -> u32 {
    const FIELD_B: u32 = 0xb;
    const MASK: u8 = 0xbf;
    const MASK_2: u8 = 0x20;
    let result = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_18d0, crate::havok::path_and_plane_constraints::hkppredgskagent3_group::hkp_pred_gsk_agent3_create(e,crate::word_as(input),crate::word_as(word_2),crate::word_as(entry.addr())); registers input, word_2, entry.addr())
        .u32();
    let flags = e.mem.u8(entry.addr() + FIELD_B);
    e.mem
        .set_u8(entry.addr() + FIELD_B, (flags & MASK) | MASK_2);
    result
}

// Typed from 00d32ba0
pub fn hkpconvexlistagent3_query_predicate_destroy(
    e: &mut Engine,
    word_1: u32,
    entry: Ptr,
    word_3: u32,
    word_4: u32,
    word_5: u32,
) -> u32 {
    const FIELD_B: u32 = 0xb;
    const MASK: u8 = 0x20;
    const FIELD_10: u32 = 0x10;
    if ((e.mem.u8(entry.addr() + FIELD_B)) & MASK) != 0 {
        return e
            .call(0x00d4_18b0, &args![word_1, entry.addr(), word_3, word_4])
            .u32();
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00da_42b0, crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_destroy(e,crate::word_as(entry.addr() + FIELD_10),crate::word_as(word_5),crate::word_as(word_3),crate::word_as(word_4)); registers entry.addr() + FIELD_10, word_5, word_3, word_4)
    .u32()
}

// Typed from 00d32be0
pub fn hkpconvexlistagent3_query_predicate_slot_0_c(
    e: &mut Engine,
    word_1: u32,
    entry: Ptr,
    word_3: u32,
) -> u32 {
    const FIELD_B: u32 = 0xb;
    const MASK: u8 = 0x20;
    if ((e.mem.u8(entry.addr() + FIELD_B)) & MASK) == 0 {
        return entry.addr();
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_17b0, crate::havok::group_index_helpers::support_93_finds_the_entry_and_calls_utility::finds_the_entry_and_calls(e,crate::word_as(word_1),crate::word_as(entry.addr()),crate::word_as(word_3)); registers word_1, entry.addr(), word_3)
        .u32()
}

// Typed from 00d32c00
pub fn hkpconvexlistagent3_query_predicate_slot_10(
    e: &mut Engine,
    word_1: u32,
    entry: Ptr,
    word_3: u32,
) -> u32 {
    const FIELD_B: u32 = 0xb;
    const MASK: u8 = 0x20;
    if ((e.mem.u8(entry.addr() + FIELD_B)) & MASK) == 0 {
        return entry.addr();
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_17f0, crate::havok::group_index_helpers::support_93_registers_the_group_twice_sdk::stores_into_the_first_free_entry(e,crate::word_as(word_1),crate::word_as(entry.addr()),crate::word_as(word_3)); registers word_1, entry.addr(), word_3)
        .u32()
}

// Typed from 00d32c20
pub fn hkpconvexlistagent3_query_predicate_slot_14(
    e: &mut Engine,
    word_1: u32,
    entry: Ptr,
    word_3: u32,
) -> u32 {
    const FIELD_B: u32 = 0xb;
    const MASK: u8 = 0x20;
    if ((e.mem.u8(entry.addr() + FIELD_B)) & MASK) == 0 {
        return entry.addr();
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_1830, crate::havok::group_index_helpers::support_93_registers_the_group_twice_sdk::clears_the_first_entry_with_the_id(e,crate::word_as(word_1),crate::word_as(entry.addr()),crate::word_as(word_3)); registers word_1, entry.addr(), word_3)
        .u32()
}

// Typed from 00d33210
pub fn cleanup(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x24;
    let inner = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(inner, SLOT, &args![]).u32()
}

// Typed from 00d33220
pub fn reserve_contact_points(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x10;
    let inner = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(inner, SLOT, &args![count]).u32()
}

// Typed from 00d33230
pub fn remove_contact_point(e: &mut Engine, this: Ptr, point_id: u32, owner: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x14;
    let inner = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(inner, SLOT, &args![point_id, owner]).u32()
}

// Typed from 00d33240
pub fn process_contact(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
) -> u32 {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x18;
    let inner = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(inner, SLOT, &args![word_1, word_2, word_3, word_4])
        .u32()
}

// Typed from 00d33250
pub fn remove_toi(e: &mut Engine, this: Ptr, word_1: u32, word_2: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x20;
    let inner = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(inner, SLOT, &args![word_1, word_2]).u32()
}

// Typed from 00d34900
pub fn hkpconvexlistagent_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const COLLECTOR_ARRAY_VTABLE: u32 = 0x0104_e328;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 8;
    e.mem.set_u32(this.addr(), COLLECTOR_ARRAY_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let heap = e.mem.u32(router + FIELD_10);
        e.vcall(heap, SLOT, &args![this.addr(), ARGUMENT]);
    }
    this
}

// Typed from 00d34d30
pub fn hkp_collection_collection_agent3_calc_statistics(
    e: &mut Engine,
    _unused_1: u32,
    stream: u32,
    word: u32,
    collector: Ptr,
) {
    const SLOT: u32 = 0x18;
    const LABEL_STATISTICS: u32 = 0x010c_eca8;
    const SLOT_2: u32 = 0x1c;
    e.vcall(collector.addr(), SLOT, &args![LABEL_STATISTICS]);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_7250, crate::havok::box_contacts::hkpagentmachineutil_sdk::hkp_agent_machine_util_calc_1n_statistics(e,crate::word_as(stream),crate::word_as(word),crate::word_as(collector)));
    e.vcall(collector.addr(), SLOT_2, &args![]);
}

// Typed from 00d36820
pub fn hkp_list_agent_cleanup(e: &mut Engine, this: Ptr, owner: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0;
    let second = e.mem.u32(this.addr() + FIELD_8);
    let first = e.mem.u32(this.addr() + FIELD_C);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_42b0,
        crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_destroy(
            e,
            crate::word_as(this.addr() + FIELD_10),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(owner)
        )
    );
    e.vcall(this.addr(), SLOT, &args![1u32]);
}

// Typed from 00d36f50
pub fn hkp_list_agent_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const FIELD_18: u32 = 0x18;
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const SHIFT: u32 = 2;
    const RECORD: u32 = 0x8000_0000;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    let me = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(me + FIELD_18);
    e.mem.set_u32(me + FIELD_14, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(me + FIELD_10);
        e.vcall(allocator, SLOT, &args![data, (capacity & MASK) << SHIFT]);
    }
    e.mem.set_u32(me + FIELD_10, 0);
    e.mem.set_u32(me + FIELD_18, RECORD);
    e.mem.set_u32(me, BASE_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let size = u32::from(e.mem.u16(me + FIELD_4));
        e.vcall(allocator, SLOT_2, &args![this, size]);
    }
    this
}

// Typed from 00d390a0
pub fn update_fill_from_shape(e: &mut Engine, input: u32, entry: u32, record: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const FIELD_2: u32 = 2;
    const FIELD_20: u32 = 0x20;
    const FIELD_8: u32 = 8;
    let holder = e.mem.u32(input + FIELD_4);
    let base = e.mem.u32(holder);
    e.mem.set_u8(entry + FIELD_2, 0);
    e.mem.set_u16(record + FIELD_2, u16::MAX);
    e.mem.set_u16(record, u16::MAX);
    e.mem.set_u16(record + FIELD_4, u16::MAX);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_72a0, crate::havok::runtime_helpers::support_90_right_angle_triangle_factors_contact::edge_lengths_and_normal_length_are_inverted(e,crate::word_as(base + FIELD_20),crate::word_as(record + FIELD_8)));
    record + FIELD_20
}

// Typed from 00d398c0
pub fn install_table_and_call(
    e: &mut Engine,
    _unused_0: u32,
    body_b: u32,
    _unused_2: u32,
    manager: u32,
) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x28;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x28;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_E: u32 = 0xe;
    const RECORD: u32 = 0x010c_eefc;
    const FIELD_20: u32 = 0x20;
    const FIELD_14: u32 = 0x14;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block + FIELD_8, manager);
    e.mem.set_u16(block + FIELD_C, u16::MAX);
    e.mem.set_u16(block + FIELD_E, u16::MAX);
    e.mem.set_u16(block + FIELD_10, u16::MAX);
    e.mem.set_u32(block, RECORD);
    let shape = e.mem.u32(body_b);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_72a0, crate::havok::runtime_helpers::support_90_right_angle_triangle_factors_contact::edge_lengths_and_normal_length_are_inverted(e,crate::word_as(shape + FIELD_20),crate::word_as(block + FIELD_14)));
    block
}

// Typed from 00d3b380
pub fn install_table_and_call_2(
    e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    manager: u32,
) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x14;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x010c_ef94;
    const FIELD_C: u32 = 0xc;
    const FIELD_E: u32 = 0xe;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block + FIELD_8, manager);
    e.mem.set_u32(block, RECORD);
    e.mem.set_u16(block + FIELD_C, u16::MAX);
    e.mem.set_u16(block + FIELD_E, u16::MAX);
    e.mem.set_u16(block + FIELD_10, u16::MAX);
    block
}

// Typed from 00d3c380
pub fn install_table_and_call_3(
    e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    manager: u32,
) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x10;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x010c_efdc;
    const FIELD_C: u32 = 0xc;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block + FIELD_8, manager);
    e.mem.set_u32(block, RECORD);
    e.mem.set_u16(block + FIELD_C, u16::MAX);
    block
}

// Typed from 00d3c3c0
pub fn hkp_sphere_box_agent_cleanup(e: &mut Engine, this: u32, owner_argument: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x14;
    const SLOT_2: u32 = 0;
    let id = e.mem.u16(this + FIELD_C);
    if id != u16::MAX {
        let owner = e.mem.u32(this + FIELD_8);
        e.vcall(owner, SLOT, &args![u32::from(id), owner_argument]);
    }
    e.vcall(this, SLOT_2, &args![1u32]).u32()
}

// Typed from 00d3c400
pub fn hkpsphereboxagent_install_table_and_call(
    e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    manager: u32,
) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x10;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x010c_f018;
    const FIELD_C: u32 = 0xc;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block + FIELD_8, manager);
    e.mem.set_u32(block, RECORD);
    e.mem.set_u16(block + FIELD_C, u16::MAX);
    block
}

// Typed from 00d3d1a0
pub fn install_table_and_call_4(
    e: &mut Engine,
    _unused_0: u32,
    body_b: u32,
    _unused_2: u32,
    manager: u32,
) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x20;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x20;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const RECORD: u32 = 0x010c_f060;
    const FIELD_20: u32 = 0x20;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block + FIELD_8, manager);
    e.mem.set_u16(block + FIELD_C, u16::MAX);
    e.mem.set_u32(block, RECORD);
    let shape = e.mem.u32(body_b);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_7160, crate::havok::runtime_helpers::support_90_right_angle_triangle_factors_contact::right_angle_triangle_factors(e,crate::word_as(shape + FIELD_20),crate::word_as(block + FIELD_10)));
    block
}

// Typed from 00d3d200
pub fn hkp_sphere_triangle_agent_cleanup(e: &mut Engine, this: Ptr, param: u32) {
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x14;
    const SLOT_2: u32 = 0;
    let id = e.mem.u16(this.addr() + FIELD_C);
    if id != u16::MAX {
        let manager = e.mem.u32(this.addr() + FIELD_8);
        e.vcall(manager, SLOT, &args![u32::from(id), param]);
    }
    e.vcall(this.addr(), SLOT_2, &args![1u32]);
}

// Typed from 00d3d240
pub fn hkpspheretriangleagent_install_table_and_call(
    e: &mut Engine,
    body_a: u32,
    _unused_1: u32,
    _unused_2: u32,
    manager: u32,
) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x20;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x20;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const RECORD: u32 = 0x010c_f060;
    const FIELD_20: u32 = 0x20;
    const RECORD_2: u32 = 0x010c_f09c;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block + FIELD_8, manager);
    e.mem.set_u16(block + FIELD_C, u16::MAX);
    e.mem.set_u32(block, RECORD);
    let shape = e.mem.u32(body_a);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_7160, crate::havok::runtime_helpers::support_90_right_angle_triangle_factors_contact::right_angle_triangle_factors(e,crate::word_as(shape + FIELD_20),crate::word_as(block + FIELD_10)));
    e.mem.set_u32(block, RECORD_2);
    block
}

// Typed from 00d3e270
pub fn install_table_and_call_5(
    e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    manager: u32,
) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x10;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x010c_f0e4;
    const FIELD_C: u32 = 0xc;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block + FIELD_8, manager);
    e.mem.set_u32(block, RECORD);
    e.mem.set_u16(block + FIELD_C, u16::MAX);
    block
}

// Typed from 00d3e2b0
pub fn hkp_sphere_capsule_agent_cleanup(e: &mut Engine, this: Ptr, param: u32) {
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x14;
    const SLOT_2: u32 = 0;
    let id = e.mem.u16(this.addr() + FIELD_C);
    if id != u16::MAX {
        let manager = e.mem.u32(this.addr() + FIELD_8);
        e.vcall(manager, SLOT, &args![u32::from(id), param]);
    }
    e.vcall(this.addr(), SLOT_2, &args![1u32]);
}

// Typed from 00d3e2f0
pub fn hkpspherecapsuleagent_install_table_and_call(
    e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    manager: u32,
) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x10;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x010c_f120;
    const FIELD_C: u32 = 0xc;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block + FIELD_8, manager);
    e.mem.set_u32(block, RECORD);
    e.mem.set_u16(block + FIELD_C, u16::MAX);
    block
}

// Typed from 00d3f620
pub fn install_table_and_call_6(
    e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    manager: u32,
) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x10;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x010c_f16c;
    const FIELD_C: u32 = 0xc;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block + FIELD_8, manager);
    e.mem.set_u32(block, RECORD);
    e.mem.set_u16(block + FIELD_C, u16::MAX);
    block
}

// Typed from 00d3f660
pub fn hkp_sphere_sphere_agent_cleanup(e: &mut Engine, this: Ptr, param: u32) {
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x14;
    const SLOT_2: u32 = 0;
    let id = e.mem.u16(this.addr() + FIELD_C);
    if id != u16::MAX {
        let manager = e.mem.u32(this.addr() + FIELD_8);
        e.vcall(manager, SLOT, &args![u32::from(id), param]);
        e.mem.set_u16(this.addr() + FIELD_C, u16::MAX);
    }
    e.vcall(this.addr(), SLOT_2, &args![1u32]);
}

// Typed from 00d3fdf0
pub fn query_step(e: &mut Engine, _unused_1: u32, _unused_2: u32, object: u32) -> u32 {
    const STEP: u32 = 0x40;
    if object != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_0920,
            crate::havok::data_containers::hkpboxboxmanifold_clear_offset(
                e,
                crate::word_as(object)
            )
        );
    }
    object.wrapping_add(STEP)
}

// Typed from 00d40b90
pub fn hkppredgskcylinderagent3_update_offset(
    e: &mut Engine,
    bodies: u32,
    second: u32,
    result: u32,
) -> u32 {
    const FIELD_B: u32 = 0xb;
    const MASK: u8 = 0xf0;
    const FIELD_C: u32 = 0xc;
    const LIMIT: u32 = 2;
    const MASK_2: u8 = 5;
    const FIELD_4: u32 = 4;
    const MASK_3: u8 = 0xa;
    let answer = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_18d0, crate::havok::path_and_plane_constraints::hkppredgskagent3_group::hkp_pred_gsk_agent3_create(e,crate::word_as(bodies),crate::word_as(second),crate::word_as(result)); registers bodies, second, result).u32();
    let kept = e.mem.u8(result + FIELD_B) & MASK;
    e.mem.set_u8(result + FIELD_B, kept);
    let first_body = e.mem.u32(bodies);
    let first_shape = e.mem.u32(first_body);
    if e.mem.u32(first_shape + FIELD_C) == LIMIT {
        e.mem.set_u8(result + FIELD_B, kept | MASK_2);
    }
    let second_body = e.mem.u32(bodies + FIELD_4);
    let second_shape = e.mem.u32(second_body);
    if e.mem.u32(second_shape + FIELD_C) == LIMIT {
        let flags = e.mem.u8(result + FIELD_B);
        e.mem.set_u8(result + FIELD_B, flags | MASK_3);
    }
    answer
}

// Typed from 00d41f50
pub fn hkp_gskf_agent_construct(e: &mut Engine, a: u32, b: u32, _unused_2: u32, flag: u32) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x80;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x80;
    const LARGE_AGENT_VTABLE: u32 = 0x010c_eb94;
    const ARGUMENT_2: u32 = 0x30;
    const VALUE_2: u16 = 0x30;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    if flag != 0 {
        let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
        e.mem.set_u16(block + FIELD_4, VALUE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00da_cbd0,
            crate::havok::lifecycle::hkp_gskf_agent_construct(
                e,
                crate::word_as(block),
                crate::word_as(a),
                crate::word_as(b),
                crate::word_as(flag)
            )
        );
        e.mem.set_u32(block, LARGE_AGENT_VTABLE);
        return Ptr::<()>::new(block);
    }
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT_2]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE_2);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00da_bf10, crate::havok::gsk_contacts::hkpgskbaseagent_sdk::hkp_gsk_base_agent_hkp_gsk_base_agent(e,crate::word_as(block),crate::word_as(a),crate::word_as(b),crate::word_as(0u32)); registers block, a, b, 0u32).ptr::<()>()
}

// Typed from 00d429c0
pub fn hkp_transform_agent_cleanup(e: &mut Engine, this: Ptr, param: u32) {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x1c;
    const SLOT_2: u32 = 0;
    let child = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(child, SLOT, &args![param]);
    e.vcall(this.addr(), SLOT_2, &args![1u32]);
}

// Typed from 00d429e0
pub fn hkp_transform_agent_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_1: u32,
) {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0xc;
    const CHILD_AGENT_NAME: u32 = 0x010c_f270;
    let child = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(
        collector.addr(),
        SLOT,
        &args![CHILD_AGENT_NAME, child, 0u32],
    );
}

// Typed from 00d42a00
pub fn hkp_transform_agent_invalidate_tim(e: &mut Engine, this: Ptr, word: u32) {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x24;
    let child = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(child, SLOT, &args![word]);
}

// Typed from 00d42a10
pub fn hkp_transform_agent_warp_time(
    e: &mut Engine,
    this: Ptr,
    old_time: f32,
    new_time: f32,
    third: u32,
) {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x28;
    let child = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(
        child,
        SLOT,
        &args![
            engine_core::x87::x87_quiet(old_time),
            engine_core::x87::x87_quiet(new_time),
            third
        ],
    );
}

// Typed from 00d42a40
pub fn hkp_transform_agent_remove_point(e: &mut Engine, this: Ptr, word: u32) {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x2c;
    let child = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(child, SLOT, &args![word]);
}

// Typed from 00d42a50
pub fn hkp_transform_agent_commit_potential(e: &mut Engine, this: Ptr, word: u32) {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x30;
    let child = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(child, SLOT, &args![word]);
}

// Typed from 00d42a60
pub fn hkp_transform_agent_create_zombie(e: &mut Engine, this: Ptr, word: u32) {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x34;
    let child = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(child, SLOT, &args![word]);
}

// Typed from 00d450f0
pub fn hkp_multi_sphere_agent_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const AGENTS: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const DONT_DEALLOCATE_FLAG: u32 = 0x8000_0000;
    const SLOT: u32 = 0x10;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const SHIFT: u32 = 3;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const SLOT_2: u32 = 8;
    let me = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32((me + AGENTS) + FIELD_8);
    e.mem.set_u32((me + AGENTS) + FIELD_4, 0);
    if (capacity & DONT_DEALLOCATE_FLAG) == 0 {
        let data = e.mem.u32(me + AGENTS);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & CAPACITY_MASK) << SHIFT],
        );
    }
    e.mem.set_u32(me + AGENTS, 0);
    e.mem.set_u32((me + AGENTS) + FIELD_8, DONT_DEALLOCATE_FLAG);
    e.mem.set_u32(me, BASE_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let size = u32::from(e.mem.u16(me + FIELD_4));
        e.vcall(allocator, SLOT_2, &args![me, size]);
    }
    this
}

// Typed from 00d45230
pub fn hkp_bv_agent_cleanup(e: &mut Engine, this: Ptr, param: u32) {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x1c;
    const FIELD_10: u32 = 0x10;
    const SLOT_2: u32 = 0;
    let first = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(first, SLOT, &args![param]);
    let second = e.mem.u32(this.addr() + FIELD_10);
    if second != 0 {
        e.vcall(second, SLOT, &args![param]);
        e.mem.set_u32(this.addr() + FIELD_10, 0);
    }
    e.vcall(this.addr(), SLOT_2, &args![1u32]);
}

// Typed from 00d45270
pub fn hkp_bv_agent_invalidate_tim(e: &mut Engine, this: Ptr, param: u32) {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x24;
    const FIELD_10: u32 = 0x10;
    let first = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(first, SLOT, &args![param]);
    let second = e.mem.u32(this.addr() + FIELD_10);
    if second != 0 {
        e.vcall(second, SLOT, &args![param]);
    }
}

// Typed from 00d452a0
pub fn hkp_bv_agent_warp_time(e: &mut Engine, this: Ptr, old_time: f32, new_time: f32, third: u32) {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x28;
    const FIELD_10: u32 = 0x10;
    let old_time = engine_core::x87::x87_quiet(old_time);
    let new_time = engine_core::x87::x87_quiet(new_time);
    let first = e.mem.u32(this.addr() + FIELD_C);
    e.vcall(first, SLOT, &args![old_time, new_time, third]);
    let second = e.mem.u32(this.addr() + FIELD_10);
    if second != 0 {
        e.vcall(second, SLOT, &args![old_time, new_time, third]);
    }
}

// Typed from 00d452f0
pub fn hkp_bv_agent_remove_point(e: &mut Engine, this: Ptr, param: u32) {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0x2c;
    let second = e.mem.u32(this.addr() + FIELD_10);
    if second != 0 {
        e.vcall(second, SLOT, &args![param]);
    }
}

// Typed from 00d45310
pub fn hkp_bv_agent_commit_potential(e: &mut Engine, this: Ptr, param: u32) {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0x30;
    let second = e.mem.u32(this.addr() + FIELD_10);
    if second != 0 {
        e.vcall(second, SLOT, &args![param]);
    }
}

// Typed from 00d45330
pub fn hkp_bv_agent_create_zombie(e: &mut Engine, this: Ptr, param: u32) {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0x34;
    let second = e.mem.u32(this.addr() + FIELD_10);
    if second != 0 {
        e.vcall(second, SLOT, &args![param]);
    }
}

// Typed from 00d46770
pub fn array_stream_writer_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x14;
    const ARGUMENT: u32 = 3;
    const ARRAY_LABEL: u32 = 0x010c_c460;
    let array = e.mem.u32(this.addr() + FIELD_8);
    if array == 0 {
        return;
    }
    let flags = e.mem.u32(array + FIELD_8);
    if ((i32::from_ne_bytes(flags.to_ne_bytes())) < 0)
        && ((e.mem.u8(collector.addr() + FIELD_10)) == 0)
    {
        return;
    }
    let data = e.mem.u32(array);
    let allocated = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_6f80,
        crate::havok::methods::hk_statistics_collector_get_allocated_size(
            e,
            crate::word_as(data),
            crate::word_as(flags & CAPACITY_MASK)
        )
    );
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + FIELD_4);
    e.vcall(
        collector.addr(),
        SLOT,
        &args![ARGUMENT, ARRAY_LABEL, data, size, allocated],
    );
}

// Typed from 00d46c80
pub fn memory_track_stream_reader_skip(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    let at = this.addr() + FIELD_C;
    e.mem.set_u32(at, e.mem.u32(at).wrapping_add(count));
    count
}

// Typed from 00d46ca0
pub fn memory_track_stream_reader_is_ok(e: &mut Engine, this: Ptr, result: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    let r = this.addr();
    let track = e.mem.u32(r + FIELD_8);
    let end = e
        .mem
        .u32(track + FIELD_C)
        .wrapping_sub(1)
        .wrapping_mul(e.mem.u32(track))
        .wrapping_add(e.mem.u32(track + FIELD_4));
    let ok = (i32::from_ne_bytes(e.mem.u32(r + FIELD_C).to_ne_bytes()))
        <= (i32::from_ne_bytes(end.to_ne_bytes()));
    e.mem.set_u8(result, u8::from(ok));
    result
}

// Typed from 00d46ee0
pub fn hkclass_get_offset(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const STRIDE: u32 = 0x14;
    (e.mem.u32(this.addr() + FIELD_10))
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE))
}

// Typed from 00d46f80
pub fn hk_class_get_declared_member(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const FIELD_18: u32 = 0x18;
    const STRIDE: u32 = 0x18;
    (e.mem.u32(this.addr() + FIELD_18))
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE))
}

// Typed from 00d47750
pub fn copy_construct(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let pointer = e.mem.u32(source.addr());
    if pointer != 0 {
        e.call(0x00c9_0510, &args![pointer]);
    }
    e.mem.set_u32(this.addr(), pointer);
    this
}

// Typed from 00d47770
pub fn hk_ref_variant_set(e: &mut Engine, this: Ptr, object: Ptr, _unused_2: u32) {
    if object.addr() != 0 {
        e.call(0x00c9_0510, &args![object]);
    }
    let held = e.mem.u32(this.addr());
    if held != 0 {
        e.call(0x00c9_05b0, &args![held]);
    }
    e.mem.set_u32(this.addr(), object.addr());
}

// Typed from 00d477a0
pub fn hk_ref_variant_get_class(e: &mut Engine, this: Ptr) -> u32 {
    const CLASS_FINDER_GLOBAL: u32 = 0x0126_9b10;
    const SLOT: u32 = 0x10;
    let held = e.mem.u32(this.addr());
    if held == 0 {
        return 0;
    }
    let finder = e.mem.u32(CLASS_FINDER_GLOBAL);
    e.vcall(finder, SLOT, &args![held]).u32()
}

// Typed from 00d477c0
pub fn hk_builtin_type_registry_add_type(e: &mut Engine, _this: u32, type_info: u32, class: u32) {
    const CLASS_NAME_REGISTRY: u32 = 0x0126_9b14;
    const SLOT: u32 = 0x1c;
    const TYPE_INFO_REGISTRY: u32 = 0x0126_9b18;
    const SLOT_2: u32 = 0xc;
    const VTABLE_CLASS_REGISTRY: u32 = 0x0126_9b10;
    const FIELD_C: u32 = 0xc;
    let class_names = e.mem.u32(CLASS_NAME_REGISTRY);
    let name = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_6d40,
        crate::havok::fields::hk_class_get_name(e, crate::word_as(class))
    );
    e.vcall(class_names, SLOT, &args![class, name]);
    let type_infos = e.mem.u32(TYPE_INFO_REGISTRY);
    e.vcall(type_infos, SLOT_2, &args![type_info]);
    let interfaces = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6de0, crate::havok::class_metadata::reflection_havok::hk_class_get_num_interfaces(e,crate::word_as(class)); registers class).i32();
    if interfaces > 0 {
        let vtable_classes = e.mem.u32(VTABLE_CLASS_REGISTRY);
        let vtable = e.mem.u32(type_info + FIELD_C);
        e.vcall(vtable_classes, SLOT_2, &args![vtable, class]);
    }
}

// Typed from 00d47820
pub fn hkbuiltintyperegistry_initialize_globals(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x0126_9b10;
    const GLOBAL_2: u32 = 0x0126_9b14;
    const GLOBAL_3: u32 = 0x0126_9b18;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 8;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 8;
    if ((e.mem.u32(GLOBAL) == 0) || (e.mem.u32(GLOBAL_2) == 0)) || (e.mem.u32(GLOBAL_3) == 0) {
        return 0;
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_78c0,
        crate::havok::operations::construct_default_registry(e, crate::word_as(block))
    )
    .addr()
}

// Typed from 00d47aa0
pub fn hk_dynamic_class_name_registry_register_class(
    e: &mut Engine,
    this: Ptr,
    class: u32,
    name: u32,
) {
    const FIELD_C: u32 = 0xc;
    let name = if name == 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_6d40,
            crate::havok::fields::hk_class_get_name(e, crate::word_as(class))
        )
    } else {
        name
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_74d0,
        crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(
            e,
            crate::word_as(this.addr() + FIELD_C),
            crate::word_as(name),
            crate::word_as(class)
        )
    );
}

// Typed from 00d47fa0
pub fn hk_string_ptr_release(e: &mut Engine, object: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    let this = object.addr();
    let referenced = e.mem.u32(this + FIELD_8);
    if referenced != 0 {
        e.call(0x00c9_05b0, &args![referenced]);
    }
    e.mem.set_u32(this + FIELD_8, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(this + FIELD_4))
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0c00, crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(this)); registers this).u32()
}

// Typed from 00d481d0
pub fn hk_root_level_container_named_variant_named_variant(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    object: u32,
    class: u32,
) -> Ptr {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    let base = this.addr();
    let variant = base + FIELD_8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(base))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(base + FIELD_4))
    );
    e.mem.set_u32(variant, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c10,
        crate::havok::operations::hk_string_ptr_operator_assign(
            e,
            crate::word_as(base),
            crate::word_as(name)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_7770,
        crate::havok::methods::hk_ref_variant_set(
            e,
            crate::word_as(variant),
            crate::word_as(object),
            crate::word_as(class)
        )
    );
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_77a0,
        crate::havok::methods::hk_ref_variant_get_class(e, crate::word_as(variant))
    ) != 0
    {
        let variant_class = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_77a0,
            crate::havok::methods::hk_ref_variant_get_class(e, crate::word_as(variant))
        );
        let class_name = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_6d40,
            crate::havok::fields::hk_class_get_name(e, crate::word_as(variant_class))
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c10,
            crate::havok::operations::hk_string_ptr_operator_assign(
                e,
                crate::word_as(base + FIELD_4),
                crate::word_as(class_name)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c10,
            crate::havok::operations::hk_string_ptr_operator_assign(
                e,
                crate::word_as(base + FIELD_4),
                engine_core::Ptr::new(0)
            )
        );
    }
    this
}

// Typed from 00d483a0
pub fn hk_binary_tagfile_is_binary_magic(e: &mut Engine, out: u32, first: u32, second: u32) -> u32 {
    const TAGFILE_MAGIC_FIRST: u32 = 0xcab0_0d1e;
    const TAGFILE_MAGIC_SECOND: u32 = 0xd011_face;
    let native = (first == TAGFILE_MAGIC_FIRST) && (second == TAGFILE_MAGIC_SECOND);
    let swapped = (first.swap_bytes() == TAGFILE_MAGIC_FIRST)
        && (second.swap_bytes() == TAGFILE_MAGIC_SECOND);
    e.mem.set_u8(out, u8::from(native || swapped));
    out
}

// Typed from 00d49350
pub fn hk_string_ptr_operator_ov3(e: &mut Engine, this: Ptr, text: u32) -> bool {
    const MASK: u32 = 0xffff_fffe;
    let own = e.mem.u32(this.addr()) & MASK;
    if own == 0 {
        return text == 0;
    }
    if text == 0 {
        return false;
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(own),crate::word_as(text)); registers own, text).u32() == 0
}

// Typed from 00d493e0
pub fn forwarding_packfile_listerer_wrap_object(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    object: u32,
    class: u32,
) -> u32 {
    const WORLD: u32 = 0xc;
    if object != 0 {
        let world = (Ptr::<()>::new(e.mem.u32(this.byte_add(WORLD).addr()))).addr();
        let wrapped = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_b4f0,
            crate::havok::data_containers::hk_data_world_native_wrap_object(
                e,
                crate::word_as(world),
                crate::word_as(object),
                crate::word_as(class)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a760,
            crate::havok::hkdataobject_a::hk_data_object_constructor(
                e,
                crate::word_as(out),
                crate::word_as(wrapped)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a760,
            crate::havok::hkdataobject_a::hk_data_object_constructor(e, crate::word_as(out), 0u32)
        );
    }
    out
}

// Typed from 00d495a0
pub fn install_table(e: &mut Engine, object: Ptr, extra: u32) -> u32 {
    const RECORD: u32 = 0x0103_05a8;
    const STEP: u32 = 0xc;
    const VALUE: u32 = 0x19;
    const RECORD_2: u32 = 0x010c_e31c;
    const VALUE_2: u32 = 0xd;
    const RECORD_3: u32 = 0x010c_fb34;
    const STEP_2: u32 = 0x1d;
    let base = object.addr();
    if base == 0 {
        return 0;
    }
    e.mem.set_u32(base, RECORD);
    if extra != 0 {
        e.mem.set_u32(base.wrapping_add(STEP), 0);
    }
    e.mem.set_u32(base.wrapping_add(STEP), VALUE);
    e.mem.set_u32(base, RECORD_2);
    if extra != 0 {
        e.mem.set_u32(base.wrapping_add(STEP), VALUE_2);
    }
    e.mem.set_u32(base, RECORD_3);
    if extra != 0 {
        e.mem.set_u8(base.wrapping_add(STEP_2), 0);
    }
    base
}

// Typed from 00d496b0
pub fn hkp_storage_sampled_height_field_shape_calc_size_for_spu(
    _e: &mut Engine,
    _this: u32,
    _unused: u32,
    buffer_size: u32,
) -> u32 {
    const LIMIT: i32 = 0x80;
    const VALUE: u32 = 0x80;
    if i32::from_ne_bytes(buffer_size.to_ne_bytes()) >= LIMIT {
        VALUE
    } else {
        u32::MAX
    }
}

// Typed from 00d496d0
pub fn hkpstoragesampledheightfieldshape_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_70: u32 = 0x70;
    const HEIGHT_FIELD_VTABLE: u32 = 0x010c_fb34;
    const FIELD_60: u32 = 0x60;
    let object = this.addr();
    let owned = e.mem.u8(object + FIELD_70);
    e.mem.set_u32(object, HEIGHT_FIELD_VTABLE);
    if owned != 0 {
        let samples = e.mem.u32(object + FIELD_60);
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(samples))
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_4660,
        crate::havok::fields::install_vtable_5(e, crate::word_as(this))
    );
}

// Typed from 00d4bd60
pub fn hk_array_install_table_and_call(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_48: u32 = 0x48;
    const FIELD_44: u32 = 0x44;
    const FIELD_40: u32 = 0x40;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 2;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_38: u32 = 0x38;
    const FIELD_34: u32 = 0x34;
    const STRIDE_2: u32 = 0x38;
    const RECORD_2: u32 = 0x010c_6fb0;
    const RECORD_3: u32 = 0x0102_e388;
    let me = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(me + FIELD_48);
    e.mem.set_u32(me + FIELD_44, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(me + FIELD_40);
        let bytes = (capacity & MASK).wrapping_mul(STRIDE);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(me + FIELD_40, 0);
    e.mem.set_u32(me + FIELD_48, RECORD);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(me + FIELD_3C);
    e.mem.set_u32(me + FIELD_38, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(me + FIELD_34);
        let bytes = (capacity & MASK).wrapping_mul(STRIDE_2);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(me + FIELD_34, 0);
    e.mem.set_u32(me + FIELD_3C, RECORD);
    e.mem.set_u32(me + FIELD_10, RECORD_2);
    e.mem.set_u32(me, RECORD_3);
}

// Typed from 00d4d340
pub fn hkp_spring_action_construct(
    e: &mut Engine,
    this: Ptr,
    entity_a: u32,
    entity_b: u32,
    user_data: u32,
) -> Ptr {
    const FIELD_50: u32 = 0x50;
    const SPRING_ACTION_VTABLE: u32 = 0x010d_08f4;
    const DEFAULT_STRENGTH: u32 = 0x0101_3974;
    const FIELD_54: u32 = 0x54;
    const DEFAULT_DAMPING: u32 = 0x0101_e2bc;
    const FIELD_58: u32 = 0x58;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_5D: u32 = 0x5d;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_4d80,
        crate::havok::operations::hkp_binary_action_construct(
            e,
            crate::word_as(this),
            crate::word_as(entity_a),
            crate::word_as(entity_b),
            crate::word_as(user_data)
        )
    );
    e.mem.set_f32(base + FIELD_50, 1.0);
    e.mem.set_u32(base, SPRING_ACTION_VTABLE);
    let strength = engine_core::x87::x87_quiet_bits(e.mem.u32(DEFAULT_STRENGTH));
    e.mem.set_u32(base + FIELD_54, strength);
    let damping = engine_core::x87::x87_quiet_bits(e.mem.u32(DEFAULT_DAMPING));
    e.mem.set_u32(base + FIELD_58, damping);
    e.mem.set_u8(base + FIELD_5C, 1);
    e.mem.set_u8(base + FIELD_5D, 1);
    this
}

// Typed from 00d4d7f0
pub fn hkp_motor_action_clone(
    e: &mut Engine,
    this: Ptr,
    first_array: Ptr,
    second_array: Ptr,
) -> u32 {
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x40;
    const VALUE: u16 = 0x40;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_20: u32 = 0x20;
    const FIELD_38: u32 = 0x38;
    let base = this.addr();
    if ((e.mem.u32(first_array.addr() + FIELD_4)) != 1)
        || ((e.mem.u32(second_array.addr() + FIELD_4)) != 0)
    {
        return 0;
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let clone = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(clone + FIELD_4, VALUE);
    let elements = e.mem.u32(first_array.addr());
    let entity = e.mem.u32(elements);
    let target = engine_core::x87::x87_quiet_bits(e.mem.u32(base + FIELD_30));
    let gain = engine_core::x87::x87_quiet_bits(e.mem.u32(base + FIELD_34));
    let result = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_d720, crate::havok::mopp_compilation::hkpmotoraction_callback::hkp_motor_action_hkp_motor_action(e,crate::word_as(clone),crate::word_as(entity),crate::word_as(base + FIELD_20),crate::word_as(target),crate::word_as(gain)); registers clone, entity, base + FIELD_20, target, gain)
        .u32();
    let enabled = e.mem.u8(base + FIELD_38);
    e.mem.set_u8(result + FIELD_38, enabled);
    let user_data = e.mem.u32(base + FIELD_10);
    e.mem.set_u32(result + FIELD_10, user_data);
    result
}

// Typed from 00d4de50
pub fn hkp_breakable_constraint_data_get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    const WRAPPED: u32 = 0x18;
    const SLOT: u32 = 0x3c;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const VALUE: u32 = 0xc;
    let wrapped = e.mem.u32(this.addr() + WRAPPED);
    e.vcall(wrapped, SLOT, &args![info]);
    e.mem.set_u32(info.addr() + FIELD_10, this.addr() + FIELD_C);
    e.mem.set_u32(info.addr() + FIELD_14, VALUE);
}

// Typed from 00d4de80
pub fn hkp_breakable_constraint_data_get_runtime_info(
    e: &mut Engine,
    this: Ptr,
    _unused: u32,
    info: Ptr,
) {
    const RUNTIME_COUNT: u32 = 0x1e;
    const FIELD_4: u32 = 4;
    const RUNTIME_OFFSET: u32 = 0x1c;
    const FIELD_34: u32 = 0x34;
    let data = this.addr();
    let results = u32::from(e.mem.u16(data + RUNTIME_COUNT));
    e.mem.set_u32(info.addr() + FIELD_4, results);
    let size = u32::from(e.mem.u16(data + RUNTIME_OFFSET)) + FIELD_34;
    e.mem.set_u32(info.addr(), size);
}

// Typed from 00d4dea0
pub fn hkp_breakable_constraint_data_is_valid(e: &mut Engine, this: Ptr, word: u32) -> u32 {
    const WRAPPED: u32 = 0x18;
    const SLOT: u32 = 0x1c;
    let wrapped = e.mem.u32(this.addr() + WRAPPED);
    e.vcall(wrapped, SLOT, &args![word]);
    word
}

// Typed from 00d4e580
pub fn hkp_wheel_constraint_data_get_runtime_info(e: &mut Engine, _this: Ptr, want: u8, info: u32) {
    const FIELD_4: u32 = 4;
    const VALUE: u32 = 6;
    const VALUE_2: u32 = 0x30;
    if want != 0 {
        e.mem.set_u32(info + FIELD_4, VALUE);
        e.mem.set_u32(info, VALUE_2);
    } else {
        e.mem.set_u32(info + FIELD_4, 0);
        e.mem.set_u32(info, 0);
    }
}

// Typed from 00d4f850
pub fn prismatic_set_motor(e: &mut Engine, this: Ptr, motor: Ptr) {
    const MOTOR: u32 = 0xac;
    let data = this.addr();
    if motor.addr() != 0 {
        e.call(0x00c9_0510, &args![motor]);
    }
    let old = e.mem.u32(data + MOTOR);
    if old != 0 {
        e.call(0x00c9_05b0, &args![old]);
    }
    e.mem.set_u32(data + MOTOR, motor.addr());
}

// Typed from 00d4f8d0
pub fn destroy_prismatic_constraint_data(e: &mut Engine, this: Ptr) {
    const MOTOR: u32 = 0xac;
    const PRISMATIC_VTABLE: u32 = 0x010d_0b3c;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    let data = this.addr();
    let motor = e.mem.u32(data + MOTOR);
    e.mem.set_u32(data, PRISMATIC_VTABLE);
    if motor != 0 {
        e.call(0x00c9_05b0, &args![motor]);
    }
    e.mem.set_u32(data, BASE_OBJECT_VTABLE);
}

// Typed from 00d50c00
pub fn hkpgenericconstraintdata_construct(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    const VTABLE: u32 = 0x010d_0b9c;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_18: u32 = 0x18;
    let t = this.addr();
    e.mem.set_u32(t, VTABLE);
    let atom = t + FIELD_C;
    if flag != 0 {
        let word = e.mem.u32(atom + FIELD_8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d2_1ce0,
            crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
                e,
                crate::word_as(atom),
                crate::word_as(word)
            )
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_0420,
        crate::havok::methods::update_fill_table(
            e,
            crate::word_as(t + FIELD_18),
            crate::word_as(flag)
        )
    );
    if flag != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d2_1ce0,
            crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
                e,
                crate::word_as(atom),
                crate::word_as(t)
            )
        );
    }
    this
}

// Typed from 00d53cf0
pub fn hkp_ball_socket_chain_data_get_runtime_info(e: &mut Engine, this: Ptr, flag: u8, info: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const STRIDE: u32 = 2;
    const FIELD_4: u32 = 4;
    const STRIDE_2: u32 = 8;
    let info = info.addr();
    if flag != 0 {
        let count = e.mem.u32(this.addr() + FIELD_1C);
        let triple = count.wrapping_add(count.wrapping_mul(STRIDE));
        e.mem.set_u32(info + FIELD_4, triple);
        e.mem.set_u32(info, triple.wrapping_mul(STRIDE_2));
    } else {
        e.mem.set_u32(info + FIELD_4, 0);
        e.mem.set_u32(info, 0);
    }
}

// Typed from 00d53d90
pub fn hkp_ball_socket_chain_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const SETTING_A: u32 = 0x0101_8180;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const CHAIN_DATA_VTABLE: u32 = 0x010d_0c8c;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const SETTING_C: u32 = 0x010d_0c80;
    const FIELD_2C: u32 = 0x2c;
    const SETTING_D: u32 = 0x0101_e2bc;
    const FIELD_30: u32 = 0x30;
    let object = this.addr();
    let setting_a = engine_core::x87::x87_quiet_bits(e.mem.u32(SETTING_A));
    e.mem.set_u16(object + FIELD_6, 1);
    e.mem.set_u32(object + FIELD_8, 0);
    e.mem.set_u32(object, CHAIN_DATA_VTABLE);
    e.mem.set_u16(object + FIELD_C, 1);
    e.mem.set_u32(object + FIELD_18, 0);
    e.mem.set_u32(object + FIELD_1C, 0);
    e.mem.set_u32(object + FIELD_20, RECORD);
    e.mem.set_u32(object + FIELD_24, setting_a);
    e.mem.set_f32(object + FIELD_28, 1.0);
    let setting_c = engine_core::x87::x87_quiet_bits(e.mem.u32(SETTING_C));
    e.mem.set_u32(object + FIELD_2C, setting_c);
    let setting_d = engine_core::x87::x87_quiet_bits(e.mem.u32(SETTING_D));
    e.mem.set_u32(object + FIELD_30, setting_d);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_1ce0,
        crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
            e,
            crate::word_as(object + FIELD_C),
            crate::word_as(object)
        )
    );
    this
}

// Typed from 00d53e30
pub fn hkpballsocketchaindata_destruct(e: &mut Engine, this: Ptr) {
    const CHAIN_DATA_VTABLE: u32 = 0x010d_0c8c;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const SHIFT: u32 = 5;
    const RECORD: u32 = 0x8000_0000;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let object = this.addr();
    e.mem.set_u32(object, CHAIN_DATA_VTABLE);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(object + FIELD_20);
    e.mem.set_u32(object + FIELD_1C, 0);
    if i32::from_ne_bytes(capacity.to_ne_bytes()) >= 0 {
        let data = e.mem.u32(object + FIELD_18);
        e.vcall(allocator, SLOT, &args![data, (capacity & MASK) << SHIFT]);
    }
    e.mem.set_u32(object + FIELD_18, 0);
    e.mem.set_u32(object + FIELD_20, RECORD);
    e.mem.set_u32(object, BASE_VTABLE);
}

// Typed from 00d54200
pub fn hkp_ball_and_socket_constraint_data_get_notified_body_index(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    const FIELD_42: u32 = 0x42;
    (u32::from(e.mem.u8(this.addr() + FIELD_42))) >> 1
}

// Typed from 00d54300
pub fn hkp_mopp_bv_tree_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    const FIELD_34: u32 = 0x34;
    const SLOT: u32 = 0xc;
    const STATISTICS_MESH: u32 = 0x010d_0d64;
    const FIELD_14: u32 = 0x14;
    const STATISTICS_MOPP: u32 = 0x010d_0d5c;
    const STATISTICS_BASE_ARGUMENT: u32 = 0x0126_9c8c;
    let me = this.addr();
    let child = e.mem.u32(me + FIELD_34);
    e.vcall(collector.addr(), SLOT, &args![STATISTICS_MESH, child, 0u32]);
    let code = e.mem.u32(me + FIELD_14);
    e.vcall(collector.addr(), SLOT, &args![STATISTICS_MOPP, code, 0u32]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_0360,
        crate::havok::entity_simulation::calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(collector),
            crate::word_as(STATISTICS_BASE_ARGUMENT)
        )
    );
}

// Typed from 00d543e0
pub fn hkpmoppbvtreeshape_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_MOPP_SHAPE: u32 = 0x010d_0dac;
    const FIELD_30: u32 = 0x30;
    const VTABLE_CONTAINER: u32 = 0x010c_6fd0;
    const FIELD_34: u32 = 0x34;
    const VTABLE_CONTAINER_BASE: u32 = 0x010c_6fb0;
    const FIELD_14: u32 = 0x14;
    const VTABLE_BV_TREE_BASE: u32 = 0x010d_0d70;
    const VTABLE_REFERENCED: u32 = 0x0102_e388;
    let me = this.addr();
    e.mem.set_u32(me, VTABLE_MOPP_SHAPE);
    e.mem.set_u32(me + FIELD_30, VTABLE_CONTAINER);
    let child = e.mem.u32(me + FIELD_34);
    if child != 0 {
        e.call(0x00c9_05b0, &args![child]);
    }
    e.mem.set_u32(me + FIELD_30, VTABLE_CONTAINER_BASE);
    let code = e.mem.u32(me + FIELD_14);
    e.mem.set_u32(me, VTABLE_BV_TREE_BASE);
    e.call(0x00c9_05b0, &args![code]);
    e.mem.set_u32(me, VTABLE_REFERENCED);
}

// Typed from 00d54420
pub fn get_aabb_impl_2(e: &mut Engine, this: Ptr, transform: u32, tolerance: f32, out: u32) {
    const M_CHILD_SHAPE: u32 = 0x34;
    const SLOT: u32 = 0x1c;
    let child = Ptr::<()>::new(e.mem.u32(this.byte_add(M_CHILD_SHAPE).addr()));
    e.vcall(
        child.addr(),
        SLOT,
        &args![
            transform,
            engine_core::x87::x87_quiet(tolerance).to_bits(),
            out
        ],
    );
}

// Typed from 00d548f0
pub fn hk_mopp_bv_tree_shape_base_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FIELD_14: u32 = 0x14;
    const VTABLE_BV_TREE_BASE: u32 = 0x010d_0d70;
    const VTABLE_REFERENCED: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    let me = this.addr();
    let code = e.mem.u32(me + FIELD_14);
    e.mem.set_u32(me, VTABLE_BV_TREE_BASE);
    e.call(0x00c9_05b0, &args![code]);
    e.mem.set_u32(me, VTABLE_REFERENCED);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let size = u32::from(e.mem.u16(me + FIELD_4));
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00d552c0
pub fn plane_shape_get_aabb_impl(
    e: &mut Engine,
    this: Ptr,
    transform: u32,
    tolerance: f32,
    output: u32,
) {
    const HALF_EXTENTS: u32 = 0x30;
    const CENTRE: u32 = 0x20;
    let shape = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_6230,
        crate::havok::bounds::calc_aabb(
            e,
            crate::word_as(transform),
            crate::word_as(shape + HALF_EXTENTS),
            crate::word_as(shape + CENTRE),
            crate::word_as(engine_core::x87::x87_quiet(tolerance)),
            crate::word_as(output)
        )
    );
}

// Typed from 00d554a0
pub fn update_count_child_shapes(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD_D0: u32 = 0xd0;
    if (e.mem.i32(this.addr() + FIELD_D0)) < 0 {
        let count = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d1_f1e0,
            crate::havok::collision_agents::hkp_shape_container_get_num_child_shapes(
                e,
                crate::word_as(this)
            )
        );
        e.mem.set_i32(this.addr() + FIELD_D0, count);
    }
    e.mem.i32(this.addr() + FIELD_D0)
}

// Typed from 00d56040
pub fn hkpextendedmeshshape_invoke_calc_aabb(
    e: &mut Engine,
    this: Ptr,
    transform: u32,
    tolerance: f32,
    out: u32,
) {
    const FIELD_90: u32 = 0x90;
    const FIELD_A0: u32 = 0xa0;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_6230,
        crate::havok::bounds::calc_aabb(
            e,
            crate::word_as(transform),
            crate::word_as(me + FIELD_90),
            crate::word_as(me + FIELD_A0),
            crate::word_as(engine_core::x87::x87_quiet(tolerance).to_bits()),
            crate::word_as(out)
        )
    );
}

// Typed from 00d59710
pub fn hkpconvexverticesshape_construct(e: &mut Engine, this: Ptr, radius: f32) -> Ptr {
    const RADIUS: u32 = 0x10;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const VALUE: u32 = 6;
    const SHAPE_VTABLE: u32 = 0x010d_0fc4;
    const ROTATED_VERTICES: u32 = 0x40;
    const ROTATED_VERTICES_SIZE: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    const EMPTY_CAPACITY: u32 = 0x8000_0000;
    const CONVEX_PIECE: u32 = 0x50;
    const PLANE_EQUATIONS: u32 = 0x54;
    const FIELD_58: u32 = 0x58;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_60: u32 = 0x60;
    let me = this.addr();
    e.mem
        .set_f32(me + RADIUS, engine_core::x87::x87_quiet(radius));
    e.mem.set_u16(me + FIELD_6, 1);
    e.mem.set_u32(me + FIELD_8, 0);
    e.mem.set_u32(me + FIELD_C, VALUE);
    e.mem.set_u32(me, SHAPE_VTABLE);
    e.mem.set_u32(me + ROTATED_VERTICES, 0);
    e.mem.set_u32(me + ROTATED_VERTICES_SIZE, 0);
    e.mem.set_u32(me + FIELD_48, EMPTY_CAPACITY);
    e.mem.set_u32(me + CONVEX_PIECE, 0);
    e.mem.set_u32(me + PLANE_EQUATIONS, 0);
    e.mem.set_u32(me + FIELD_58, 0);
    e.mem.set_u32(me + FIELD_5C, EMPTY_CAPACITY);
    e.mem.set_u32(me + FIELD_60, 0);
    this
}

// Typed from 00d59830
pub fn hkpconvexverticesshape_construct_2(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    const RECORD: u32 = 0x0103_05a8;
    const FIELD_C: u32 = 0xc;
    const VALUE: u32 = 0x12;
    const SHAPE_VTABLE: u32 = 0x010d_0fc4;
    const VALUE_2: u32 = 6;
    let me = this.addr();
    e.mem.set_u32(me, RECORD);
    if flag != 0 {
        e.mem.set_u32(me + FIELD_C, 0);
    }
    e.mem.set_u32(me + FIELD_C, VALUE);
    e.mem.set_u32(me, SHAPE_VTABLE);
    if flag != 0 {
        e.mem.set_u32(me + FIELD_C, VALUE_2);
    }
    this
}

// Typed from 00d5d720
pub fn hkp_convex_transform_shape_get_num_collision_spheres_impl(e: &mut Engine, this: Ptr) -> u32 {
    const M_CHILD_SHAPE: u32 = 0x18;
    const SLOT: u32 = 0x2c;
    let child = e.mem.u32(this.byte_add(M_CHILD_SHAPE).addr());
    e.vcall(child, SLOT, &args![]).u32()
}

// Typed from 00d5d730
pub fn hkp_convex_transform_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused_1: u32,
) {
    const M_CHILD_SHAPE: u32 = 0x18;
    const SLOT: u32 = 0xc;
    const CHILD_LABEL: u32 = 0x010c_6fec;
    const TRANSFORM_SHAPE_CLASS: u32 = 0x0126_8940;
    let child = e.mem.u32(this.byte_add(M_CHILD_SHAPE).addr());
    e.vcall(collector, SLOT, &args![CHILD_LABEL, child, 0u32]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_0360,
        crate::havok::entity_simulation::calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(collector),
            crate::word_as(TRANSFORM_SHAPE_CLASS)
        )
    );
}

// Typed from 00d5e070
pub fn hkp_tri_sampled_height_field_bv_tree_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const M_CHILD_SHAPE: u32 = 0x18;
    const FIELD_14: u32 = 0x14;
    const CONTAINER_VTABLE: u32 = 0x010c_6fd0;
    const CONTAINER_BASE_VTABLE: u32 = 0x010c_6fb0;
    const SHAPE_BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let collection = Ptr::<()>::new(e.mem.u32(this.byte_add(M_CHILD_SHAPE).addr()));
    e.mem.set_u32(this.addr() + FIELD_14, CONTAINER_VTABLE);
    if collection.addr() != 0 {
        e.call(0x00c9_05b0, &args![collection]);
    }
    e.mem.set_u32(this.addr() + FIELD_14, CONTAINER_BASE_VTABLE);
    e.mem.set_u32(this.addr(), SHAPE_BASE_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let size = u32::from(e.mem.u16(this.addr() + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00d5e0f0
pub fn get_offset_3(_e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_14: u32 = 0x14;
    if this.addr() == 0 {
        0
    } else {
        this.addr() + FIELD_14
    }
}

// Typed from 00d5e2e0
pub fn get_offset_4(e: &mut Engine, this: Ptr, key: i32) -> i32 {
    const FIELD_34: u32 = 0x34;
    let next = key.wrapping_add(1);
    if next < (e.mem.i32(this.addr() + FIELD_34)) {
        next
    } else {
        -1
    }
}

// Typed from 00d5e8a0
pub fn hk_solver_allocator_can_alloc_single_block(e: &mut Engine, this: Ptr, size: i32) -> bool {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    let base = this.addr();
    let capacity = e
        .mem
        .i32(base + FIELD_8)
        .wrapping_sub(e.mem.i32(base + FIELD_4));
    size <= capacity
}

// Typed from 00d5e8c0
pub fn hk_solver_allocator_get_memory_statistics(e: &mut Engine, this: Ptr, statistics: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    let base = this.addr();
    let size = e
        .mem
        .u32(base + FIELD_8)
        .wrapping_sub(e.mem.u32(base + FIELD_4));
    e.mem.set_u32(statistics, size);
    let free = e
        .mem
        .u32(base + FIELD_8)
        .wrapping_sub(e.mem.u32(base + FIELD_C));
    e.mem.set_u32(statistics + FIELD_C, free);
    let used = e
        .mem
        .u32(base + FIELD_C)
        .wrapping_sub(e.mem.u32(base + FIELD_4));
    e.mem.set_u32(statistics + FIELD_4, used);
    let peak = e.mem.u32(base + FIELD_14);
    e.mem.set_u32(statistics + FIELD_8, peak);
}

// Typed from 00d5e8f0
pub fn hk_solver_allocator_reset_peak_memory_statistics(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_14: u32 = 0x14;
    let base = this.addr();
    let used = e
        .mem
        .u32(base + FIELD_C)
        .wrapping_sub(e.mem.u32(base + FIELD_4));
    e.mem.set_u32(base + FIELD_14, used);
}

// Typed from 00d5e960
pub fn hk_solver_allocator_set_buffer(e: &mut Engine, this: Ptr, buffer: u32, size: u32) {
    const FIELD_124: u32 = 0x124;
    const FIELD_18: u32 = 0x18;
    const FIELD_24: u32 = 0x24;
    const FIELD_20: u32 = 0x20;
    const RECORD: u32 = 0x8000_0020;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    let base = this.addr();
    e.call(0x00fd_f05c, &args![base + FIELD_124]);
    e.mem.set_u32(base + FIELD_18, base + FIELD_24);
    e.mem.set_u32(base + FIELD_20, RECORD);
    e.mem.set_u32(base + FIELD_4, buffer);
    e.mem.set_u32(base + FIELD_C, buffer);
    e.mem.set_u32(base + FIELD_8, buffer.wrapping_add(size));
    e.mem.set_u32(base + FIELD_10, 0);
    e.call(0x00fd_f100, &args![base + FIELD_124]);
}

// Typed from 00d5ee60
pub fn hk_leak_detect_allocator_get_memory_statistics(
    e: &mut Engine,
    this: Ptr,
    stats: u32,
) -> u32 {
    const FIELD_30: u32 = 0x30;
    const SLOT: u32 = 0x28;
    let child = e.mem.u32(this.addr() + FIELD_30);
    e.vcall(child, SLOT, &args![stats]).u32()
}

// Typed from 00d5ee70
pub fn hk_leak_detect_allocator_get_allocated_size(
    e: &mut Engine,
    this: Ptr,
    block: u32,
    bytes: u32,
) -> u32 {
    const FIELD_30: u32 = 0x30;
    const SLOT: u32 = 0x2c;
    let child = e.mem.u32(this.addr() + FIELD_30);
    e.vcall(child, SLOT, &args![block, bytes]).u32()
}

// Typed from 00d5f640
pub fn destruct_3(e: &mut Engine, this: Ptr, allocator: u32) {
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x8000_0000;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 8;
    const SHIFT: u32 = 4;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_3980,
        crate::havok::data_containers::hkdataobjectutil_initialize_m_hash_mod(
            e,
            crate::word_as(this)
        )
    );
    if (e.mem.u32(me + FIELD_4) & MASK) == 0 {
        let mask = e.mem.u32(me + FIELD_8);
        let table = e.mem.u32(me);
        e.vcall(
            allocator,
            SLOT,
            &args![table, mask.wrapping_add(1) << SHIFT],
        );
    }
}

// Typed from 00d5fc70
pub fn hkfreelistallocator_update_free_list_clear(e: &mut Engine, this: Ptr, free_list: u32) {
    const POOL_NEXT: u32 = 0x238;
    const FREE_LIST_SIZE: u32 = 0x34;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_7200,
        crate::havok::data_containers::hkfreelist_update_offset(e, crate::word_as(free_list))
    );
    let next = e.mem.u32(this.addr() + POOL_NEXT);
    if free_list.wrapping_add(FREE_LIST_SIZE) == next {
        e.mem
            .set_u32(this.addr() + POOL_NEXT, next.wrapping_sub(FREE_LIST_SIZE));
    }
}

// Typed from 00d603f0
pub fn hk_system_memory_block_server_recommend_size(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    const M_MEMORY_LIMIT: u32 = 0xc;
    const M_MEMORY_USED: u32 = 8;
    const M_RECOMMENDED_SIZE: u32 = 4;
    const STEP: u32 = 0x7fff;
    const MASK: u32 = 0xffff_8000;
    let limit = e.mem.u32(this.byte_add(M_MEMORY_LIMIT).addr());
    if limit != 0 {
        let room = limit.wrapping_sub(e.mem.u32(this.byte_add(M_MEMORY_USED).addr()));
        if room >= size {
            return room;
        }
        return size;
    }
    let base = e.mem.u32(this.byte_add(M_RECOMMENDED_SIZE).addr());
    if size < base {
        return base;
    }
    size.wrapping_add(STEP) & MASK
}

// Typed from 00d60420
pub fn hk_system_memory_block_server_allocate(
    e: &mut Engine,
    this: Ptr,
    size: u32,
    granted: Ptr,
) -> u32 {
    const M_MEMORY_LIMIT: u32 = 0xc;
    const M_MEMORY_USED: u32 = 8;
    const M_ALLOCATOR: u32 = 0x10;
    const SLOT: u32 = 4;
    let limit = e.mem.u32(this.byte_add(M_MEMORY_LIMIT).addr());
    let used = e.mem.u32(this.byte_add(M_MEMORY_USED).addr());
    if (limit != 0) && (used.wrapping_add(size) > limit) {
        return 0;
    }
    e.mem.set_u32(granted.addr(), size);
    e.mem
        .set_u32(this.byte_add(M_MEMORY_USED).addr(), used.wrapping_add(size));
    let allocator = e.mem.u32(this.byte_add(M_ALLOCATOR).addr());
    e.vcall(allocator, SLOT, &args![size]).u32()
}

// Typed from 00d60460
pub fn hk_system_memory_block_server_free(e: &mut Engine, this: Ptr, block: Ptr, size: u32) -> u32 {
    const M_MEMORY_USED: u32 = 8;
    const M_ALLOCATOR: u32 = 0x10;
    const SLOT: u32 = 8;
    let used = e.mem.u32(this.byte_add(M_MEMORY_USED).addr());
    e.mem
        .set_u32(this.byte_add(M_MEMORY_USED).addr(), used.wrapping_sub(size));
    let allocator = e.mem.u32(this.byte_add(M_ALLOCATOR).addr());
    e.vcall(allocator, SLOT, &args![block, size]).u32()
}

// Typed from 00d60480
pub fn hk_system_memory_block_server_get_total_available_memory(e: &mut Engine, this: Ptr) -> i32 {
    const M_MEMORY_LIMIT: u32 = 0xc;
    const M_MEMORY_USED: u32 = 8;
    let limit = e.mem.u32(this.byte_add(M_MEMORY_LIMIT).addr());
    if limit == 0 {
        return -1;
    }
    i32::from_ne_bytes(
        limit
            .wrapping_sub(e.mem.u32(this.byte_add(M_MEMORY_USED).addr()))
            .to_ne_bytes(),
    )
}

// Typed from 00d604a0
pub fn hk_system_memory_block_server_set_memory_limit(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    limit: u32,
) -> Ptr {
    const M_MEMORY_LIMIT: u32 = 0xc;
    const M_MEMORY_USED: u32 = 8;
    if limit == 0 {
        e.mem.set_u32(this.byte_add(M_MEMORY_LIMIT).addr(), 0);
        e.mem.set_u8(result.addr(), 1);
        return result;
    }
    if e.mem.u32(this.byte_add(M_MEMORY_USED).addr()) > limit {
        e.mem.set_u8(result.addr(), 0);
        return result;
    }
    e.mem.set_u32(this.byte_add(M_MEMORY_LIMIT).addr(), limit);
    e.mem.set_u8(result.addr(), 1);
    result
}

// Typed from 00d604e0
pub fn hk_system_memory_block_server_critical_alloc(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    const M_ALLOCATOR: u32 = 0x10;
    const SLOT: u32 = 4;
    let allocator = e.mem.u32(this.byte_add(M_ALLOCATOR).addr());
    e.vcall(allocator, SLOT, &args![size]).u32()
}

// Typed from 00d604f0
pub fn hk_system_memory_block_server_critical_free(
    e: &mut Engine,
    this: Ptr,
    block: Ptr,
    size: u32,
) -> u32 {
    const M_ALLOCATOR: u32 = 0x10;
    const SLOT: u32 = 8;
    let allocator = e.mem.u32(this.byte_add(M_ALLOCATOR).addr());
    e.vcall(allocator, SLOT, &args![block, size]).u32()
}

// Typed from 00d60500
pub fn hkfreelistmemorysystem_construct(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const RECORD: u32 = 0x010d_14c8;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const VALUE: u32 = 0x0002_0000;
    let base = this.addr();
    e.mem.set_u32(base + FIELD_10, first);
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_8, 0);
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem
        .set_u32(base + FIELD_4, if second == 0 { VALUE } else { second });
    this
}

// Typed from 00d607b0
pub fn hk_oarchive_write_raw(e: &mut Engine, this: Ptr, buffer: Ptr, length: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x10;
    let writer = e.mem.u32(this.addr() + FIELD_8);
    e.vcall(writer, SLOT, &args![buffer, length]).u32()
}

// Typed from 00d607e0
pub fn hk_oarchive_is_ok(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0xc;
    let writer = e.mem.u32(this.addr() + FIELD_8);
    e.vcall(writer, SLOT, &args![value]);
    value
}

// Typed from 00d60860
pub fn hkoarchive_construct(e: &mut Engine, this: Ptr, name: u32, swap: u8) -> Ptr {
    const FIELD_6: u32 = 6;
    const OARCHIVE_VTABLE: u32 = 0x010d_14f8;
    const FIELD_C: u32 = 0xc;
    const FILE_SYSTEM_GLOBAL: u32 = 0x0126_8364;
    const SLOT: u32 = 0x10;
    const FIELD_8: u32 = 8;
    e.mem.set_u16(this.addr() + FIELD_6, 1);
    e.mem.set_u32(this.addr(), OARCHIVE_VTABLE);
    e.mem.set_u8(this.addr() + FIELD_C, swap);
    let file_system = e.mem.u32(FILE_SYSTEM_GLOBAL);
    let writer = e.vcall(file_system, SLOT, &args![name]).u32();
    e.mem.set_u32(this.addr() + FIELD_8, writer);
    this
}

// Typed from 00d608a0
pub fn hkoarchive_construct_2(e: &mut Engine, this: Ptr, first: u32, second: u32, swap: u8) -> Ptr {
    const FIELD_6: u32 = 6;
    const OARCHIVE_VTABLE: u32 = 0x010d_14f8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x1c;
    const FIELD_8: u32 = 8;
    e.mem.set_u16(this.addr() + FIELD_6, 1);
    e.mem.set_u32(this.addr(), OARCHIVE_VTABLE);
    e.mem.set_u8(this.addr() + FIELD_C, swap);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let writer = e
        .call(0x00d2_74c0, &args![block, first, second, 0u32])
        .u32();
    e.mem.set_u32(this.addr() + FIELD_8, writer);
    this
}

// Typed from 00d60b40
pub fn construct_5(e: &mut Engine, this: Ptr, source: u32, flag: u8) -> Ptr {
    const FIELD_6: u32 = 6;
    const RECORD: u32 = 0x010d_14f8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x14;
    const FIELD_8: u32 = 8;
    let me = this.addr();
    e.mem.set_u16(me + FIELD_6, 1);
    e.mem.set_u32(me, RECORD);
    e.mem.set_u8(me + FIELD_C, flag);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let built = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_06f0,
        crate::havok::components::hk_array_stream_writer_constructor(
            e,
            crate::word_as(block),
            crate::word_as(source),
            1u32
        )
    )
    .addr();
    e.mem.set_u32(me + FIELD_8, built);
    this
}

// Typed from 00d61240
pub fn hk_server_process_handler_query_factory_find_process(
    e: &mut Engine,
    _this: Ptr,
    name: u32,
) -> u32 {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    let factory = e.mem.u32(PROCESS_FACTORY);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9270, crate::havok::debug_display_helpers::support_99_entries_are_found_by_text_with_null_matching_the_empty_one_conversion::entries_are_found_by_text_with_null_matching_the_empty_one(e,crate::word_as(factory),crate::word_as(name)); registers factory, name).u32()
}

// Typed from 00d61250
pub fn hk_server_process_handler_query_factory_process_name(
    e: &mut Engine,
    _this: Ptr,
    index: u32,
) -> u32 {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    let factory = e.mem.u32(PROCESS_FACTORY);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_9240,
        crate::havok::components::query_enter_critical_section(
            e,
            crate::word_as(factory),
            crate::word_as(index)
        )
    )
}

// Typed from 00d61480
pub fn query(e: &mut Engine, this: Ptr, needle: u32, offset: u32, _unused_2: u32) -> i32 {
    let text = e.mem.u32(this.addr());
    let found = e
        .call(0x00cb_1130, &args![text.wrapping_add(offset), needle])
        .u32();
    if found == 0 {
        return -1;
    }
    i32::from_ne_bytes(found.wrapping_sub(e.mem.u32(this.addr())).to_ne_bytes())
}

// Typed from 00d623a0
pub fn initialize(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const STEP: u32 = 0xc;
    const STEP_2: u32 = 4;
    const STEP_3: u32 = 8;
    const RECORD: u32 = 0x8000_0080;
    const MASK: u32 = 0xffff_fffe;
    let at = this.addr();
    e.mem.set_u32(at, at.wrapping_add(STEP));
    e.mem.set_u32(at.wrapping_add(STEP_2), 0);
    e.mem.set_u32(at.wrapping_add(STEP_3), RECORD);
    let word = e.mem.u32(source.addr());
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_1c10,
        crate::havok::streams_and_strings::hkstringbuf_dispatch::hk_string_buf_operator_assign(
            e,
            crate::word_as(this),
            crate::word_as(word & MASK)
        )
    );
    this
}

// Typed from 00d62e20
pub fn hk_process_factory_update_in_order(e: &mut Engine, process_contexts: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x2c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x2c;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_26b0, crate::havok::array_growth_helpers::support_94_stores_the_vtables_and_registers_with_each_world_dispatch::stores_the_vtables_and_registers_with_each_world(e,crate::word_as(block),crate::word_as(process_contexts)); registers block, process_contexts).u32();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00d62e60
pub fn hkp_welding_viewer_register_viewer(e: &mut Engine) {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const WELDING_VIEWER_NAME: u32 = 0x010d_15e0;
    const WELDING_VIEWER_CREATOR: u32 = 0x00d6_2e20;
    const PROCESS_ID: u32 = 0x0126_8fbc;
    let factory = e.mem.u32(PROCESS_FACTORY);
    let process = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(WELDING_VIEWER_NAME),crate::word_as(WELDING_VIEWER_CREATOR)); registers factory, WELDING_VIEWER_NAME, WELDING_VIEWER_CREATOR)
        .u32();
    e.mem.set_u32(PROCESS_ID, process);
}

// Typed from 00d63000
pub fn hkp_world_snapshot_viewer_register_viewer(e: &mut Engine) {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const NATIVE_NAME: u32 = 0x010d_16b0;
    const NATIVE_CREATOR: u32 = 0x00d6_2f20;
    const NATIVE_PROCESS_ID: u32 = 0x0126_8fc4;
    const PC_NAME: u32 = 0x010d_16d0;
    const PC_CREATOR: u32 = 0x00d6_2f60;
    const PC_PROCESS_ID: u32 = 0x0126_8fc0;
    let factory = e.mem.u32(PROCESS_FACTORY);
    let native = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(NATIVE_NAME),crate::word_as(NATIVE_CREATOR)); registers factory, NATIVE_NAME, NATIVE_CREATOR)
        .u32();
    let factory = e.mem.u32(PROCESS_FACTORY);
    e.mem.set_u32(NATIVE_PROCESS_ID, native);
    let pc = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(PC_NAME),crate::word_as(PC_CREATOR)); registers factory, PC_NAME, PC_CREATOR)
        .u32();
    e.mem.set_u32(PC_PROCESS_ID, pc);
}

// Typed from 00d63210
pub fn hkp_world_snapshot_viewer_get_step(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x20;
    const SNAPSHOT_PROCESS_ID_SET: u32 = 0x0126_8fc0;
    const SNAPSHOT_PROCESS_ID_CLEAR: u32 = 0x0126_8fc4;
    if e.mem.u8(this.addr().wrapping_add(STEP)) != 0 {
        e.mem.u32(SNAPSHOT_PROCESS_ID_SET)
    } else {
        e.mem.u32(SNAPSHOT_PROCESS_ID_CLEAR)
    }
}

// Typed from 00d632c0
pub fn hkpworldmemoryviewer_update_in_order(e: &mut Engine, process_contexts: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x54;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x54;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = e
        .call(0x00d6_3280, &args![block, 0u32, process_contexts])
        .u32();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00d63480
pub fn hkpvehicleviewer_invoke_entity_call_a(e: &mut Engine, this: Ptr, entity: u32) {
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 8;
    const STEP_3: u32 = 0xc;
    let t = this.addr();
    let present = t.wrapping_sub(STEP) != 0;
    let first = if present {
        t.wrapping_add(STEP_2)
    } else {
        0u32
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_1700,
        crate::havok::hkpworld_a::null_action_listener(
            e,
            crate::word_as(entity),
            crate::word_as(first)
        )
    );
    let second = if present {
        t.wrapping_add(STEP_3)
    } else {
        0u32
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(
            e,
            crate::word_as(entity),
            crate::word_as(second)
        )
    );
}

// Typed from 00d63d60
pub fn hkpvehicleviewer_update_in_order(e: &mut Engine, process_contexts: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x3c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x3c;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_3c50,
        crate::havok::lifecycle::hkp_world_viewer_base_construct_2(
            e,
            crate::word_as(block),
            crate::word_as(process_contexts)
        )
    )
    .addr();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00d63da0
pub fn hkp_vehicle_viewer_register_viewer(e: &mut Engine) {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const VEHICLES_NAME: u32 = 0x010d_17c4;
    const VIEWER_CREATOR: u32 = 0x00d6_3d60;
    const PROCESS_ID: u32 = 0x0126_8fcc;
    let factory = e.mem.u32(PROCESS_FACTORY);
    let process = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(VEHICLES_NAME),crate::word_as(VIEWER_CREATOR)); registers factory, VEHICLES_NAME, VIEWER_CREATOR)
        .u32();
    e.mem.set_u32(PROCESS_ID, process);
}

// Typed from 00d645f0
pub fn hkpswepttransformdisplayviewer_update_in_order(
    e: &mut Engine,
    process_contexts: u32,
) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x3c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x3c;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_4260,
        crate::havok::lifecycle::hkpswepttransformdisplayviewer_construct(
            e,
            crate::word_as(block),
            crate::word_as(process_contexts)
        )
    )
    .addr();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00d65180
pub fn hkpsimulationislandviewer_update_in_order(e: &mut Engine, process_contexts: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x48;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x48;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_4a50, crate::havok::world_slot_helpers::support_95_keeps_a_record_and_replays_every_entity_scene::sets_up_the_island_viewer_and_registers_with_each_world(e,crate::word_as(block),crate::word_as(process_contexts)); registers block, process_contexts).u32();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00d651c0
pub fn hkp_simulation_island_viewer_register_viewer(e: &mut Engine) {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const VIEWER_PROCESS_NAME: u32 = 0x010d_19d0;
    const VIEWER_PROCESS_CREATOR: u32 = 0x00d6_5180;
    const VIEWER_PROCESS_TAG: u32 = 0x0126_8fdc;
    let factory = e.mem.u32(PROCESS_FACTORY);
    let tag = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(VIEWER_PROCESS_NAME),crate::word_as(VIEWER_PROCESS_CREATOR)); registers factory, VIEWER_PROCESS_NAME, VIEWER_PROCESS_CREATOR)
        .u32();
    e.mem.set_u32(VIEWER_PROCESS_TAG, tag);
}

// Typed from 00d652a0
pub fn hkp_shape_display_viewer_set_step(e: &mut Engine, this: Ptr, world: u32) {
    const STEP: u32 = 0x18;
    const SLOT: u32 = 0x10;
    let handler = e.mem.u32(this.addr().wrapping_add(STEP));
    e.vcall(this.addr(), SLOT, &args![handler, world]);
}

// Typed from 00d65910
pub fn hkpshapedisplayviewer_update_in_order(e: &mut Engine, process_contexts: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x74;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x74;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_57d0, crate::havok::contact_storage::hkpshapedisplayviewer_scene::hkp_shape_display_viewer_constructor(e,crate::word_as(block),crate::word_as(process_contexts)); registers block, process_contexts).u32();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00d65950
pub fn hkpshapedisplayviewer_initialize_globals(e: &mut Engine) -> u32 {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const PROCESS_NAME: u32 = 0x010c_41b0;
    const CREATE_VIEWER: u32 = 0x00d6_5910;
    const PROCESS_ID: u32 = 0x0126_8fe0;
    let factory = e.mem.u32(PROCESS_FACTORY);
    let id = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(PROCESS_NAME),crate::word_as(CREATE_VIEWER)); registers factory, PROCESS_NAME, CREATE_VIEWER)
        .u32();
    e.mem.set_u32(PROCESS_ID, id);
    id
}

// Typed from 00d66730
pub fn hkpphantomdisplayviewer_install_table_and_call(e: &mut Engine) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x14;
    const FIELD_6: u32 = 6;
    const RECORD: u32 = 0x010d_1c2c;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x8000_0000;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block, RECORD);
    e.mem.set_u32(block + FIELD_8, 0);
    e.mem.set_u32(block + FIELD_C, 0);
    e.mem.set_u32(block + FIELD_10, RECORD_2);
    block
}

// Typed from 00d66770
pub fn hkpphantomdisplayviewer_update_in_order(e: &mut Engine, process_contexts: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x3c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x3c;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_6430,
        crate::havok::lifecycle::hkp_phantom_display_viewer_construct(
            e,
            crate::word_as(block),
            crate::word_as(process_contexts)
        )
    )
    .addr();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00d66af0
pub fn hk_process_factory_initialize_globals(e: &mut Engine) {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const PHANTOMS_NAME: u32 = 0x010c_41a4;
    const PHANTOMS_CREATE: u32 = 0x00d6_6770;
    const PHANTOMS_PROCESS_ID: u32 = 0x0126_8ff0;
    let factory = e.mem.u32(PROCESS_FACTORY);
    let id = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(PHANTOMS_NAME),crate::word_as(PHANTOMS_CREATE)); registers factory, PHANTOMS_NAME, PHANTOMS_CREATE)
        .u32();
    e.mem.set_u32(PHANTOMS_PROCESS_ID, id);
}

// Typed from 00d66b90
pub fn hkp_mouse_picking_viewer_construct(e: &mut Engine, this: Ptr, contexts: Ptr) -> Ptr {
    const MOUSE_PICKING_SPRING: u32 = 0x0101_3974;
    const STEP: u32 = 0x30;
    const STEP_2: u32 = 0x28;
    const STEP_3: u32 = 0x2c;
    const VTABLE_VIEWER: u32 = 0x010d_1ce4;
    const STEP_4: u32 = 8;
    const VTABLE_PROCESS: u32 = 0x010d_1cc4;
    const STEP_5: u32 = 0x20;
    const VTABLE_FILTER: u32 = 0x010d_1cb4;
    let at = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_ccb0,
        crate::havok::world_utilities::hkpworldviewerbase_sdk::hkp_world_viewer_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(contexts)
        )
    );
    let spring = engine_core::x87::x87_quiet_bits(e.mem.u32(MOUSE_PICKING_SPRING));
    e.mem.set_u32(at.wrapping_add(STEP), spring);
    e.mem.set_u32(at.wrapping_add(STEP_2), 0);
    e.mem.set_u32(at.wrapping_add(STEP_3), 0);
    e.mem.set_u32(at, VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(STEP_4), VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(STEP_5), VTABLE_FILTER);
    this
}

// Typed from 00d66bf0
pub fn hkp_mouse_spring_action_set_mouse_position(e: &mut Engine, this: Ptr, position: u32) {
    const FIELD_2C: u32 = 0x2c;
    const FIELD_8: u32 = 8;
    let action = e.mem.u32(this.addr() + FIELD_2C);
    if (action != 0) && (e.mem.u32(action + FIELD_8) != 0) {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00cb_b150,
            crate::dispatch::unplaced_b_g4_b::fn_00cbb150(e, Ptr::new(action), Ptr::new(position))
        );
    }
}

// Typed from 00d66c10
pub fn hkp_mouse_picking_viewer_release_object(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const FIELD_8: u32 = 8;
    const FIELD_28: u32 = 0x28;
    const FIELD_18: u32 = 0x18;
    let viewer = this.addr();
    let action = e.mem.u32(viewer + FIELD_2C);
    if action != 0 {
        if e.mem.u32(action + FIELD_8) != 0 {
            let world = e.mem.u32(viewer + FIELD_28);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_7f50,
                crate::havok::hkpworld_c::remove_action(
                    e,
                    crate::word_as(world),
                    crate::word_as(action)
                )
            );
            let action = e.mem.u32(viewer + FIELD_2C);
            let entity = e.mem.u32(action + FIELD_18);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, crate::word_as(entity))
            );
        }
        let action = e.mem.u32(viewer + FIELD_2C);
        e.call(0x00c9_05b0, &args![action]);
        e.mem.set_u32(viewer + FIELD_2C, 0);
    }
    e.mem.set_u32(viewer + FIELD_28, 0);
}

// Typed from 00d66c50
pub fn hkpmousepickingviewer_update_in_order(e: &mut Engine, process_contexts: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x34;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x34;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_6b90,
        crate::havok::methods::hkp_mouse_picking_viewer_construct(
            e,
            crate::word_as(block),
            crate::word_as(process_contexts)
        )
    )
    .addr();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00d67970
pub fn invoke_world_add_post_simulation_listener(e: &mut Engine, this: Ptr, world: Ptr) {
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 0xc;
    const STEP_3: u32 = 8;
    let at = this.addr();
    let whole = at.wrapping_sub(STEP);
    let first = if whole != 0 {
        at.wrapping_add(STEP_2)
    } else {
        0u32
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(
            e,
            crate::word_as(world),
            crate::word_as(first)
        )
    );
    let second = if whole != 0 {
        at.wrapping_add(STEP_3)
    } else {
        0u32
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_3a20,
        crate::havok::hkpworld_b::push_collision_listener(
            e,
            crate::word_as(world),
            crate::word_as(second)
        )
    );
}

// Typed from 00d67ce0
pub fn hkp_toi_count_viewer_construct(e: &mut Engine, this: Ptr, world: u32) -> Ptr {
    const FIELD_28: u32 = 0x28;
    const RECORD: u32 = 0x0104_dd7c;
    const FIELD_2C: u32 = 0x2c;
    const RECORD_2: u32 = 0x010c_cf7c;
    const FIELD_30: u32 = 0x30;
    const RECORD_3: u32 = 0x0102_f13c;
    const RECORD_4: u32 = 0x010d_1e6c;
    const FIELD_8: u32 = 8;
    const RECORD_5: u32 = 0x010d_1e4c;
    const FIELD_20: u32 = 0x20;
    const RECORD_6: u32 = 0x010d_1e3c;
    const RECORD_7: u32 = 0x010d_1e1c;
    const RECORD_8: u32 = 0x010d_1e0c;
    const RECORD_9: u32 = 0x010d_1df0;
    const FIELD_34: u32 = 0x34;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    let object = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_ccb0,
        crate::havok::world_utilities::hkpworldviewerbase_sdk::hkp_world_viewer_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(world)
        )
    );
    e.mem.set_u32(object + FIELD_28, RECORD);
    e.mem.set_u32(object + FIELD_2C, RECORD_2);
    e.mem.set_u32(object + FIELD_30, RECORD_3);
    e.mem.set_u32(object, RECORD_4);
    e.mem.set_u32(object + FIELD_8, RECORD_5);
    e.mem.set_u32(object + FIELD_20, RECORD_6);
    e.mem.set_u32(object + FIELD_28, RECORD_7);
    e.mem.set_u32(object + FIELD_2C, RECORD_8);
    e.mem.set_u32(object + FIELD_30, RECORD_9);
    let map = object + FIELD_34;
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + FIELD_4, 0);
    e.mem.set_u32(map + FIELD_8, u32::MAX);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1fe0,
        crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(
            e,
            crate::word_as(map),
            crate::word_as(allocator),
            crate::word_as(0u32)
        )
    );
    this
}

// Typed from 00d67d60
pub fn hkptoicountviewer_update_in_order(e: &mut Engine, process_contexts: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x40;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x40;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_7ce0,
        crate::havok::methods::hkp_toi_count_viewer_construct(
            e,
            crate::word_as(block),
            crate::word_as(process_contexts)
        )
    )
    .addr();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00d68270
pub fn hkptoicontactpointviewer_query_step(e: &mut Engine, this: Ptr, list: Ptr) -> u32 {
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 8;
    let listener = if this.addr().wrapping_sub(STEP) != 0 {
        this.addr().wrapping_add(STEP_2)
    } else {
        0u32
    };
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_3a20, crate::havok::hkpworld_b::push_collision_listener(e, crate::word_as(list), crate::word_as(listener)); registers list, listener).u32()
}

// Typed from 00d682a0
pub fn hkptoicontactpointviewer_query_step_2(e: &mut Engine, this: Ptr, list: Ptr) -> u32 {
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 8;
    let listener = if this.addr().wrapping_sub(STEP) != 0 {
        this.addr().wrapping_add(STEP_2)
    } else {
        0u32
    };
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_1a20, crate::havok::hkpworld_b::remove_contact_listener(e, crate::word_as(list), crate::word_as(listener)); registers list, listener).u32()
}

// Typed from 00d686b0
pub fn hkptoicontactpointviewer_update_in_order(e: &mut Engine, process_contexts: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x2c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x2c;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_82d0,
        crate::havok::lifecycle::hkp_toi_contact_point_viewer_construct(
            e,
            crate::word_as(block),
            crate::word_as(process_contexts)
        )
    )
    .addr();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00d687c0
pub fn hk_process_factory_update_in_order_2(e: &mut Engine, process_contexts: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x34;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x34;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_8770,
        crate::havok::lifecycle::hkp_inactive_contact_point_viewer_construct(
            e,
            crate::word_as(block),
            crate::word_as(process_contexts)
        )
    )
    .addr();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00d68800
pub fn hkp_inactive_contact_point_viewer_register_viewer(e: &mut Engine) {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const PROCESS_NAME: u32 = 0x010d_1f50;
    const PROCESS_CREATE: u32 = 0x00d6_87c0;
    const PROCESS_ID: u32 = 0x0126_9008;
    let factory = e.mem.u32(PROCESS_FACTORY);
    let id = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(PROCESS_NAME),crate::word_as(PROCESS_CREATE)); registers factory, PROCESS_NAME, PROCESS_CREATE)
        .u32();
    e.mem.set_u32(PROCESS_ID, id);
}

// Typed from 00d68890
pub fn hk_process_factory_update_in_order_3(e: &mut Engine, process_contexts: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x34;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x34;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_8840,
        crate::havok::lifecycle::hkp_active_contact_point_viewer_construct(
            e,
            crate::word_as(block),
            crate::word_as(process_contexts)
        )
    )
    .addr();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00d68b90
pub fn hkpconvexradiusviewer_construct(e: &mut Engine, this: Ptr, process_list: u32) -> Ptr {
    const COLOUR_AT_3C: u32 = 0x0126_9018;
    const COLOUR_AT_40: u32 = 0x0126_9014;
    const FIELD_28: u32 = 0x28;
    const VTABLE_ENTITY_LISTENER_BASE: u32 = 0x0102_f13c;
    const FIELD_2C: u32 = 0x2c;
    const VTABLE_POST_SIMULATION_LISTENER_BASE: u32 = 0x010c_cf7c;
    const VTABLE_VIEWER: u32 = 0x010d_20f8;
    const FIELD_8: u32 = 8;
    const VTABLE_SECOND_BASE: u32 = 0x010d_20d8;
    const FIELD_20: u32 = 0x20;
    const VTABLE_THIRD_BASE: u32 = 0x010d_20c8;
    const VTABLE_ENTITY_LISTENER: u32 = 0x010d_20ac;
    const VTABLE_POST_SIMULATION_LISTENER: u32 = 0x010d_209c;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    const EMPTY_CAPACITY: u32 = 0x8000_0000;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_40: u32 = 0x40;
    let this = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_ccb0,
        crate::havok::world_utilities::hkpworldviewerbase_sdk::hkp_world_viewer_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(process_list)
        )
    );
    let colour_3c = e.mem.u32(COLOUR_AT_3C);
    let colour_40 = e.mem.u32(COLOUR_AT_40);
    e.mem.set_u32(this + FIELD_28, VTABLE_ENTITY_LISTENER_BASE);
    e.mem
        .set_u32(this + FIELD_2C, VTABLE_POST_SIMULATION_LISTENER_BASE);
    e.mem.set_u32(this, VTABLE_VIEWER);
    e.mem.set_u32(this + FIELD_8, VTABLE_SECOND_BASE);
    e.mem.set_u32(this + FIELD_20, VTABLE_THIRD_BASE);
    e.mem.set_u32(this + FIELD_28, VTABLE_ENTITY_LISTENER);
    e.mem
        .set_u32(this + FIELD_2C, VTABLE_POST_SIMULATION_LISTENER);
    e.mem.set_u32(this + FIELD_30, 0);
    e.mem.set_u32(this + FIELD_34, 0);
    e.mem.set_u32(this + FIELD_38, EMPTY_CAPACITY);
    e.mem.set_u32(this + FIELD_3C, colour_3c);
    e.mem.set_u32(this + FIELD_40, colour_40);
    Ptr::<()>::new(this)
}

// Typed from 00d68e00
pub fn hkpconvexradiusviewer_update_in_order(e: &mut Engine, process_contexts: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x44;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x44;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_8b90,
        crate::havok::methods::hkpconvexradiusviewer_construct(
            e,
            crate::word_as(block),
            crate::word_as(process_contexts)
        )
    )
    .addr();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00d68e40
pub fn hkp_convex_radius_viewer_register_viewer(e: &mut Engine) {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const PROCESS_NAME: u32 = 0x010d_2070;
    const CREATE_VIEWER: u32 = 0x00d6_8e00;
    const PROCESS_TAG: u32 = 0x0126_9010;
    let factory = e.mem.u32(PROCESS_FACTORY);
    let tag = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(PROCESS_NAME),crate::word_as(CREATE_VIEWER)); registers factory, PROCESS_NAME, CREATE_VIEWER)
        .u32();
    e.mem.set_u32(PROCESS_TAG, tag);
}

// Typed from 00d69200
pub fn hkp_constraint_viewer_invoke_world_add_post_simulation_listener(
    e: &mut Engine,
    this: Ptr,
    world: u32,
) {
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 8;
    let listener = if this.addr().wrapping_sub(STEP) == 0 {
        0u32
    } else {
        this.addr().wrapping_add(STEP_2)
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(
            e,
            crate::word_as(world),
            crate::word_as(listener)
        )
    );
}

// Typed from 00d69230
pub fn hkp_constraint_viewer_invoke_world_remove_listener_second(
    e: &mut Engine,
    this: Ptr,
    world: u32,
) {
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 8;
    let listener = if this.addr().wrapping_sub(STEP) == 0 {
        0u32
    } else {
        this.addr().wrapping_add(STEP_2)
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(
            e,
            crate::word_as(world),
            crate::word_as(listener)
        )
    );
}

// Typed from 00d699c0
pub fn hkpconstraintviewer_update_in_order(e: &mut Engine, process_contexts: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x38;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x38;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_98b0, crate::havok::constraint_tools::hkpconstraintviewer_dispatch::construct_viewer(e,crate::word_as(block),crate::word_as(process_contexts)); registers block, process_contexts).u32();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00d69a00
pub fn register_viewer(e: &mut Engine) {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const PROCESS_NAME: u32 = 0x010c_b200;
    const PROCESS_CREATE: u32 = 0x00d6_99c0;
    const PROCESS_ID: u32 = 0x0126_901c;
    let factory = e.mem.u32(PROCESS_FACTORY);
    let id = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(PROCESS_NAME),crate::word_as(PROCESS_CREATE)); registers factory, PROCESS_NAME, PROCESS_CREATE)
        .u32();
    e.mem.set_u32(PROCESS_ID, id);
}

// Typed from 00d6a810
pub fn hkpmidphaseviewer_update_in_order(e: &mut Engine, process_contexts: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x38;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x38;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_a280, crate::havok::axis_selection_helpers::support_96_stores_the_vtables_and_registers_with_each_world_dispatch::stores_the_vtables_and_registers_with_each_world(e,crate::word_as(block),crate::word_as(process_contexts)); registers block, process_contexts).u32();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00d6a850
pub fn hkp_midphase_viewer_register_viewer(e: &mut Engine) {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const VIEWER_NAME: u32 = 0x010d_22e0;
    const VIEWER_CREATOR: u32 = 0x00d6_a810;
    const PROCESS_ID: u32 = 0x0126_9024;
    let factory = e.mem.u32(PROCESS_FACTORY);
    let id = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(VIEWER_NAME),crate::word_as(VIEWER_CREATOR)); registers factory, VIEWER_NAME, VIEWER_CREATOR)
        .u32();
    e.mem.set_u32(PROCESS_ID, id);
}

// Typed from 00d6a8e0
pub fn hkp_broadphase_viewer_invoke_world_add_post_simulation_listener(
    e: &mut Engine,
    this: Ptr,
    world: u32,
) {
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 8;
    let listener = if this.addr().wrapping_sub(STEP) == 0 {
        0u32
    } else {
        this.addr().wrapping_add(STEP_2)
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(
            e,
            crate::word_as(world),
            crate::word_as(listener)
        )
    );
}

// Typed from 00d6a910
pub fn hkp_broadphase_viewer_invoke_world_remove_post_simulation_listener(
    e: &mut Engine,
    this: Ptr,
    world: u32,
) {
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 8;
    let listener = if this.addr().wrapping_sub(STEP) == 0 {
        0u32
    } else {
        this.addr().wrapping_add(STEP_2)
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(
            e,
            crate::word_as(world),
            crate::word_as(listener)
        )
    );
}

// Typed from 00d6ad00
pub fn hkpbroadphaseviewer_update_in_order(e: &mut Engine, process_contexts: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x38;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x38;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_a940, crate::havok::axis_selection_helpers::support_96_constructor_sets_the_vtables_and_registers_with_every_world_dispatch::constructor_sets_the_vtables_and_registers_with_every_world(e,crate::word_as(block),crate::word_as(process_contexts)); registers block, process_contexts).u32();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00d6ad40
pub fn hkp_broadphase_viewer_register_viewer(e: &mut Engine) {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const PROCESS_NAME: u32 = 0x010c_65b0;
    const PROCESS_CREATE: u32 = 0x00d6_ad00;
    const PROCESS_ID: u32 = 0x0126_9028;
    let factory = e.mem.u32(PROCESS_FACTORY);
    let id = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(PROCESS_NAME),crate::word_as(PROCESS_CREATE)); registers factory, PROCESS_NAME, PROCESS_CREATE)
        .u32();
    e.mem.set_u32(PROCESS_ID, id);
}

// Typed from 00d6ae10
pub fn destruct_4(e: &mut Engine, object: Ptr, text: u32) {
    const OBJECT_VTABLE: u32 = 0x010c_c040;
    const STEP: u32 = 0x26;
    const VALUE: u16 = 0x8000;
    const STEP_2: u32 = 0x20;
    const STEP_3: u32 = 0x24;
    const STEP_4: u32 = 0x28;
    const STEP_5: u32 = 0x34;
    const RECORD: u32 = 0xffff_fff0;
    if object.is_null() {
        return;
    }
    let at = object.addr();
    e.mem.set_u32(at, OBJECT_VTABLE);
    e.mem.set_u16(at.wrapping_add(STEP), VALUE);
    e.mem.set_u32(at.wrapping_add(STEP_2), 0);
    e.mem.set_u16(at.wrapping_add(STEP_3), 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a70,
        crate::havok::fields::hkstringptr_return_self(
            e,
            crate::word_as(at.wrapping_add(STEP_4)),
            crate::word_as(text)
        )
    );
    e.mem.set_u32(at.wrapping_add(STEP_5), RECORD);
}

// Typed from 00d74dd0
pub fn hkgpconvexhull_set_owned_object(e: &mut Engine, this: Ptr) {
    const OWNED_OBJECT: u32 = 0x10;
    const SLOT: u32 = 0;
    let owned = Ptr::<()>::new(e.mem.u32(this.byte_add(OWNED_OBJECT).addr()));
    if !owned.is_null() {
        e.vcall(owned.addr(), SLOT, &args![1u32]);
    }
    e.mem
        .set_u32(this.byte_add(OWNED_OBJECT).addr(), (Ptr::<()>::NULL).addr());
}

// Typed from 00d74e10
pub fn hkgp_convex_hull_get_dimensions(e: &mut Engine, this: Ptr) -> i32 {
    const IMPLEMENTATION: u32 = 8;
    const DIMENSIONS: u32 = 0x1a8;
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    e.mem.i32(implementation.byte_add(DIMENSIONS).addr())
}

// Typed from 00d75050
pub fn hkgpconvexhull_address_of_implementation(e: &mut Engine, this: Ptr) -> i32 {
    const IMPLEMENTATION: u32 = 8;
    const VERTEX_COUNT: u32 = 0x28;
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    e.mem.i32(implementation.byte_add(VERTEX_COUNT).addr())
}

// Typed from 00d75060
pub fn hkgpconvexhull_address_of_implementation_2(e: &mut Engine, this: Ptr) -> Ptr {
    const IMPLEMENTATION: u32 = 8;
    const VERTEX_LIST: u32 = 0x24;
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    Ptr::<()>::new(e.mem.u32(implementation.byte_add(VERTEX_LIST).addr()))
}

// Typed from 00d75130
pub fn hkgpconvexhull_get_implementation(e: &mut Engine, this: Ptr) -> u32 {
    const IMPLEMENTATION: u32 = 8;
    const FIELD_40: u32 = 0x40;
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    e.mem.u32(implementation.addr() + FIELD_40)
}

// Typed from 00d75140
pub fn hkgpconvexhull_get_implementation_2(e: &mut Engine, this: Ptr) -> u32 {
    const IMPLEMENTATION: u32 = 8;
    const FIELD_3C: u32 = 0x3c;
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    e.mem.u32(implementation.addr() + FIELD_3C)
}

// Typed from 00d861c0
pub fn clone(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x20;
    const FIRST_VTABLE: u32 = 0x010c_b76c;
    const M_MEMORY_SIZE: u32 = 4;
    const VALUE: u16 = 0x20;
    const M_REFERENCE_COUNT: u32 = 6;
    const M_TYPE: u32 = 8;
    const SECOND_VTABLE: u32 = 0x010c_b780;
    const M_MIN_FORCE: u32 = 0xc;
    const M_MAX_FORCE: u32 = 0x10;
    const VTABLE: u32 = 0x010c_c0d8;
    const M_TAU: u32 = 0x14;
    const M_VELOCITY_TARGET: u32 = 0x18;
    const M_USE_VELOCITY_TARGET_FROM_CONSTRAINT_TARGETS: u32 = 0x1c;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).ptr::<()>();
    e.mem.set_u32(block.addr(), FIRST_VTABLE);
    e.mem.set_u16(block.byte_add(M_MEMORY_SIZE).addr(), VALUE);
    e.mem.set_u16(block.byte_add(M_REFERENCE_COUNT).addr(), 1);
    let kind = e.mem.u8(this.byte_add(M_TYPE).addr());
    e.mem.set_u32(block.addr(), SECOND_VTABLE);
    e.mem.set_u8(block.byte_add(M_TYPE).addr(), kind);
    let min_force = engine_core::x87::x87_quiet(e.mem.f32(this.byte_add(M_MIN_FORCE).addr()));
    e.mem.set_f32(block.byte_add(M_MIN_FORCE).addr(), min_force);
    let max_force = engine_core::x87::x87_quiet(e.mem.f32(this.byte_add(M_MAX_FORCE).addr()));
    e.mem.set_u32(block.addr(), VTABLE);
    e.mem.set_f32(block.byte_add(M_MAX_FORCE).addr(), max_force);
    let tau = engine_core::x87::x87_quiet(e.mem.f32(this.byte_add(M_TAU).addr()));
    e.mem.set_f32(block.byte_add(M_TAU).addr(), tau);
    let velocity_target =
        engine_core::x87::x87_quiet(e.mem.f32(this.byte_add(M_VELOCITY_TARGET).addr()));
    e.mem
        .set_f32(block.byte_add(M_VELOCITY_TARGET).addr(), velocity_target);
    let flag = e.mem.u8(this
        .byte_add(M_USE_VELOCITY_TARGET_FROM_CONSTRAINT_TARGETS)
        .addr());
    e.mem.set_u8(
        block
            .byte_add(M_USE_VELOCITY_TARGET_FROM_CONSTRAINT_TARGETS)
            .addr(),
        flag,
    );
    block
}

// Typed from 00d86220
pub fn construct_6(e: &mut Engine, this: Ptr) -> Ptr {
    const FIRST_FLOAT: u32 = 0x010c_b790;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const SECOND_FLOAT: u32 = 0x0108_cb00;
    const VTABLE: u32 = 0x010d_3838;
    const FIELD_10: u32 = 0x10;
    const VALUE: u8 = 3;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    let this = this.addr();
    let first = engine_core::x87::x87_quiet_bits(e.mem.u32(FIRST_FLOAT));
    e.mem.set_u16(this + FIELD_6, 1);
    e.mem.set_u8(this + FIELD_8, 0);
    e.mem.set_u32(this + FIELD_C, first);
    let second = engine_core::x87::x87_quiet_bits(e.mem.u32(SECOND_FLOAT));
    e.mem.set_u32(this, VTABLE);
    e.mem.set_u32(this + FIELD_10, second);
    e.mem.set_u8(this + FIELD_8, VALUE);
    e.mem.set_f32(this + FIELD_14, 0.0);
    e.mem.set_f32(this + FIELD_18, 0.0);
    Ptr::<()>::new(this)
}

// Typed from 00d868a0
pub fn hk_class_member_get_class_member_type_properties(_e: &mut Engine, kind: u32) -> u32 {
    const TYPE_PROPERTIES: u32 = 0x011b_6ab0;
    const STRIDE: u32 = 0xc;
    TYPE_PROPERTIES.wrapping_add(kind.wrapping_mul(STRIDE))
}

// Typed from 00d86940
pub fn hk_class_member_get_cstyle_array_size(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD_E: u32 = 0xe;
    i32::from(e.mem.i16(this.addr() + FIELD_E))
}

// Typed from 00d86960
pub fn hk_class_member_get_attribute(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    const FIELD_14: u32 = 0x14;
    let attributes = e.mem.u32(this.addr() + FIELD_14);
    if attributes == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6cf0, crate::havok::class_metadata::reflection_havok::hk_custom_attributes_get_attribute(e,crate::word_as(attributes),crate::word_as(name)); registers attributes, name).u32()
}

// Typed from 00d86b30
pub fn hkclassmember_get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_D: u32 = 0xd;
    u32::from(e.mem.u8(this.addr() + FIELD_D))
}

// Typed from 00d87130
pub fn hkclassmemberaccessor_initialize_offset(
    e: &mut Engine,
    this: Ptr,
    address: u32,
    member: Ptr,
) {
    const FIELD_12: u32 = 0x12;
    const FIELD_4: u32 = 4;
    let offset = u32::from(e.mem.u16(member.addr() + FIELD_12));
    e.mem.set_u32(this.addr() + FIELD_4, member.addr());
    e.mem.set_u32(this.addr(), offset.wrapping_add(address));
}

// Typed from 00d87150
pub fn hkclassmemberaccessor_update_class_get_member_by_name(
    e: &mut Engine,
    this: Ptr,
    address: u32,
    class: Ptr,
    name: u32,
) {
    const FIELD_4: u32 = 4;
    const FIELD_12: u32 = 0x12;
    e.mem.set_u32(this.addr(), 0);
    let member = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6fe0, crate::havok::class_metadata::reflection_havok::hk_class_get_member_by_name(e,crate::word_as(class),crate::word_as(name)); registers class, name).u32();
    e.mem.set_u32(this.addr() + FIELD_4, member);
    if member != 0 {
        let offset = u32::from(e.mem.u16(member + FIELD_12));
        e.mem.set_u32(this.addr(), offset.wrapping_add(address));
    }
}

// Typed from 00d871e0
pub fn hk_class_member_accessor_is_ok(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    let ok = e.mem.u32(this.addr()) != 0;
    e.mem.set_u8(out.addr(), u8::from(ok));
    out.addr()
}

// Typed from 00d874b0
pub fn hk_cached_hash_map_is_valid(e: &mut Engine, this: Ptr, out: Ptr, index: i32) -> Ptr {
    const M_HASH_MOD: u32 = 8;
    let hash_mod = e.mem.i32(this.byte_add(M_HASH_MOD).addr());
    e.mem.set_u8(out.addr(), u8::from(index <= hash_mod));
    out
}

// Typed from 00d87b90
pub fn install_table_and_call_7(e: &mut Engine) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x1c;
    const FIELD_6: u32 = 6;
    const RECORD: u32 = 0x010d_3cc0;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const RECORD_2: u32 = 0x8000_0000;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block, RECORD);
    e.mem.set_u32(block + FIELD_10, 0);
    e.mem.set_u32(block + FIELD_14, 0);
    e.mem.set_u32(block + FIELD_18, RECORD_2);
    e.mem.set_u32(block + FIELD_8, 0);
    e.mem.set_u32(block + FIELD_C, 0);
    block
}

// Typed from 00d88310
pub fn buffer_has_room(e: &mut Engine, out: Ptr, buffer: Ptr, _unused_1: u32, count: u32) -> Ptr {
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const STEP: u32 = 0xffff_fff0;
    const STEP_2: u32 = 7;
    let at = buffer.addr();
    let used = e.mem.u32(at + FIELD_14);
    let free = e.mem.u32(at + FIELD_10).wrapping_sub(used);
    let count = if used == e.mem.u32(at + FIELD_C) {
        count.wrapping_add(1)
    } else {
        count
    };
    let room = i32::from_ne_bytes(free.wrapping_add(STEP).to_ne_bytes());
    let needed = i32::from_ne_bytes(count.wrapping_shl(STEP_2).to_ne_bytes());
    e.mem.set_u8(out.addr(), u8::from(needed <= room));
    out
}

// Typed from 00d921e0
pub fn get_slot_2(
    e: &mut Engine,
    _unused_0: u32,
    holder: Ptr,
    _unused_2: u32,
    argument: u32,
) -> u32 {
    const SLOT: u32 = 0x1c;
    let object = e.mem.u32(holder.addr());
    e.vcall(object, SLOT, &args![argument]).u32()
}

// Typed from 00d92230
pub fn get_slot_3(e: &mut Engine, _unused_0: u32, holder: Ptr, _unused_2: u32, target: Ptr) -> u32 {
    const SLOT: u32 = 0xc;
    const RECORD: u32 = 0x010d_3db0;
    let object = e.mem.u32(holder.addr());
    e.vcall(target.addr(), SLOT, &args![RECORD, object, 0u32])
        .u32()
}

// Typed from 00d92250
pub fn get_slot_4(e: &mut Engine, _unused_0: u32, holder: Ptr, argument: u32) -> u32 {
    const SLOT: u32 = 0x24;
    let object = e.mem.u32(holder.addr());
    e.vcall(object, SLOT, &args![argument]).u32()
}

// Typed from 00d92270
pub fn get_slot_5(
    e: &mut Engine,
    _unused_0: u32,
    holder: Ptr,
    first: f32,
    second: f32,
    third: u32,
) -> u32 {
    const SLOT: u32 = 0x28;
    let object = e.mem.u32(holder.addr());
    e.vcall(
        object,
        SLOT,
        &args![
            engine_core::x87::x87_quiet(first),
            engine_core::x87::x87_quiet(second),
            third
        ],
    )
    .u32()
}

// Typed from 00d922a0
pub fn get_slot_6(e: &mut Engine, _unused_0: u32, holder: Ptr, argument: u32) -> u32 {
    const SLOT: u32 = 0x2c;
    let object = e.mem.u32(holder.addr());
    e.vcall(object, SLOT, &args![argument]).u32()
}

// Typed from 00d922c0
pub fn get_slot_7(e: &mut Engine, _unused_0: u32, holder: Ptr, argument: u32) -> u32 {
    const SLOT: u32 = 0x30;
    let object = e.mem.u32(holder.addr());
    e.vcall(object, SLOT, &args![argument]).u32()
}

// Typed from 00d922e0
pub fn get_slot_8(e: &mut Engine, _unused_0: u32, holder: Ptr, argument: u32) -> u32 {
    const SLOT: u32 = 0x34;
    let object = e.mem.u32(holder.addr());
    e.vcall(object, SLOT, &args![argument]).u32()
}

// Typed from 00d92380
pub fn get_step_2(
    e: &mut Engine,
    input: Ptr,
    _unused_1: u32,
    agent_data: Ptr,
    _unused_3: u32,
    argument: u32,
) -> u32 {
    const STEP: u32 = 0xc;
    const STEP_2: u32 = 4;
    const SLOT: u32 = 0x18;
    const STEP_3: u32 = 0x10;
    let object = e.mem.u32(agent_data.addr());
    let first = e.mem.u32(input.addr().wrapping_add(STEP));
    let second = e.mem.u32(input.addr().wrapping_add(STEP_2));
    let third = e.mem.u32(input.addr());
    e.vcall(object, SLOT, &args![third, second, first, argument]);
    agent_data.addr().wrapping_add(STEP_3)
}

// Typed from 00d927b0
pub fn hkp_simple_contact_constraint_data_get_constraint_info(
    e: &mut Engine,
    this: Ptr,
    info: Ptr,
) {
    const FIELD_28: u32 = 0x28;
    const FIELD_2: u32 = 2;
    let atom = e.mem.u32(this.addr() + FIELD_28);
    let size = u32::from(e.mem.u16(atom + FIELD_2));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1a60, crate::havok::constraint_tools::hkpconstraintdata_scene::hkp_constraint_data_get_constraint_info_util(e,crate::word_as(atom),crate::word_as(size),crate::word_as(info)));
}

// Typed from 00d92820
pub fn hkp_simple_contact_constraint_data_get_simple_constraint_contact_mgr(
    _e: &mut Engine,
    this: Ptr,
) -> Ptr {
    const STEP: u32 = 0x14;
    Ptr::<()>::new(this.addr().wrapping_sub(STEP))
}

// Typed from 00d93330
pub fn hkp_deferred_constraint_owner_add_constraint_to_critical_locked_island(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
) {
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    let me = this.addr();
    let count = e.mem.u32(me + FIELD_18).wrapping_add(1);
    e.mem.set_u32(me + FIELD_18, count);
    e.mem.set_u32(me + FIELD_1C, constraint);
}

// Typed from 00d93340
pub fn hkp_deferred_constraint_owner_remove_constraint_from_critical_locked_island(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
) {
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    let me = this.addr();
    let count = e.mem.u32(me + FIELD_18).wrapping_sub(1);
    e.mem.set_u32(me + FIELD_18, count);
    e.mem.set_u32(me + FIELD_1C, constraint);
}

// Typed from 00d93350
pub fn hkp_deferred_constraint_owner_add_callback_request(
    e: &mut Engine,
    this: Ptr,
    constraint: Ptr,
    request: u32,
) {
    const FIELD_30: u32 = 0x30;
    const FIELD_12: u32 = 0x12;
    const FIELD_20: u32 = 0x20;
    let target = e.mem.u32(constraint.addr() + FIELD_30);
    if target != 0 {
        let byte = e.mem.u8(target + FIELD_12) | (request.to_le_bytes()[0]);
        e.mem.set_u8(target + FIELD_12, byte);
    } else {
        let mask = (e.mem.u32(this.addr() + FIELD_20)) | request;
        e.mem.set_u32(this.addr() + FIELD_20, mask);
    }
}

// Typed from 00d97070
pub fn hkp_broad_phase_enable_multi_threading(e: &mut Engine, this: Ptr, argument: u32) {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x18;
    const FIELD_8: u32 = 8;
    let base = this.addr();
    if e.mem.u32(base + FIELD_10) != 0 {
        return;
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    let section = if block != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_6da0,
            crate::havok::lifecycle::hk_critical_section_hk_critical_section(
                e,
                crate::word_as(block),
                crate::word_as(argument)
            )
        )
        .addr()
    } else {
        0u32
    };
    e.mem.set_u32(base + FIELD_10, section);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_6d30,
        crate::havok::operations::initialize_offset(e, crate::word_as(base + FIELD_8))
    );
}

// Typed from 00d970c0
pub fn hkp_broad_phase_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const RECORD: u32 = 0x010d_3f7c;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x18;
    const RECORD_2: u32 = 0x0102_e388;
    let base = this.addr();
    let section = e.mem.u32(base + FIELD_10);
    e.mem.set_u32(base, RECORD);
    if section != 0 {
        e.call(0x00fd_f058, &args![section]);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![section, ARGUMENT]);
        e.mem.set_u32(base + FIELD_10, 0);
    }
    e.mem.set_u32(base, RECORD_2);
}

// Typed from 00d97850
pub fn hk_kd_tree_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_24: u32 = 0x24;
    const FIELD_20: u32 = 0x20;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const SHIFT: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    const SLOT: u32 = 0x10;
    const NOT_OWNED: u32 = 0x8000_0000;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 8;
    let at = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(at + FIELD_24);
    e.mem.set_u32(at + FIELD_20, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let bytes = (capacity & CAPACITY_MASK) << SHIFT;
        let data = e.mem.u32(at + FIELD_1C);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(at + FIELD_1C, 0);
    e.mem.set_u32(at + FIELD_24, NOT_OWNED);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(at + FIELD_8);
    e.mem.set_u32(at + FIELD_4, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(STRIDE);
        let data = e.mem.u32(at);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(at + FIELD_8, NOT_OWNED);
    e.mem.set_u32(at, 0);
}

// Typed from 00d979a0
pub fn hk_kd_tree_bundle_cast_collector_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const BASE_VTABLE: u32 = 0x010d_4050;
    e.mem.set_u32(this.addr(), BASE_VTABLE);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00d979c0
pub fn hkp_kd_tree_collidable_raycaster_has_hit(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const HIT_COLLIDABLE: u32 = 0x50;
    let hit = e.mem.u32(this.addr() + FIELD_10);
    let found = e.mem.u32(hit + HIT_COLLIDABLE) != 0;
    e.mem.set_u8(out.addr(), u8::from(found));
    out
}

// Typed from 00d979e0
pub fn hkp_kd_tree_collidable_raycaster_get_hit_fraction(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_10: u32 = 0x10;
    const HIT_FRACTION: u32 = 0x10;
    let hit = e.mem.u32(this.addr() + FIELD_10);
    engine_core::x87::x87_quiet(e.mem.f32(hit + HIT_FRACTION))
}

// Typed from 00d98360
pub fn hk_kd_tree_collidable_ray_bundle_caster_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const BASE_VTABLE: u32 = 0x010d_4050;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const CASTER_SIZE: u32 = 0x14;
    e.mem.set_u32(this.addr(), BASE_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![this, CASTER_SIZE]);
    }
    this
}

// Typed from 00d98420
pub fn hkp_kd_tree_world_linear_caster_get_hit_fraction(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_C: u32 = 0xc;
    const HIT_FRACTION: u32 = 4;
    let record = e.mem.u32(this.addr() + FIELD_C);
    engine_core::x87::x87_quiet(e.mem.f32(record + HIT_FRACTION))
}

// Typed from 00d9a270
pub fn destruct_5(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const VTABLE_FIRST_BASE: u32 = 0x010c_cfac;
    const DESTROYED_VTABLE: u32 = 0x010c_cfa0;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x20;
    let base = this.addr();
    e.mem.set_u32(base + FIELD_4, VTABLE_FIRST_BASE);
    e.mem.set_u32(base, DESTROYED_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![base, ARGUMENT]);
    }
    base
}

// Typed from 00d9a4c0
pub fn get_stride(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STRIDE: u32 = 3;
    const STEP: u32 = 4;
    index
        .wrapping_mul(STRIDE)
        .wrapping_shl(STEP)
        .wrapping_add(e.mem.u32(this.addr()))
}

// Typed from 00d9a4d0
pub fn get_mask(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const MASK: u32 = 0xffff;
    const STRIDE: u32 = 5;
    const STRIDE_2: u32 = 4;
    let element = ((index & MASK).wrapping_mul(STRIDE)).wrapping_mul(STRIDE_2);
    e.mem.u32(this.addr()).wrapping_add(element)
}

// Typed from 00d9e000
pub fn hkp_collidable_mediator_get_num_primitives(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    let list = e.mem.u32(this.addr() + FIELD_8);
    e.mem.u32(list + FIELD_4)
}

// Typed from 00d9e250
pub fn hkp_world_invoke_world_add_post_simulation_listener(e: &mut Engine, this: Ptr, arg: u32) {
    const STEP: u32 = 8;
    let listener = if this.addr() == 0 {
        0u32
    } else {
        this.addr().wrapping_add(STEP)
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(
            e,
            crate::word_as(arg),
            crate::word_as(listener)
        )
    );
}

// Typed from 00d9e280
pub fn invoke_world_remove_post_simulation_listener(e: &mut Engine, this: Ptr, arg: u32) {
    const STEP: u32 = 8;
    let listener = if this.addr() == 0 {
        0u32
    } else {
        this.addr().wrapping_add(STEP)
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(
            e,
            crate::word_as(arg),
            crate::word_as(listener)
        )
    );
}

// Typed from 00d9fb50
pub fn hkp_default_toi_resource_mgr_calc_content_statistics(
    e: &mut Engine,
    _this: Ptr,
    collector: u32,
    _unused_2: u32,
) {
    const SLOT: u32 = 0x18;
    const STATISTICS_LABEL: u32 = 0x010d_42f0;
    const SLOT_2: u32 = 0x1c;
    e.vcall(collector, SLOT, &args![STATISTICS_LABEL]);
    e.vcall(collector, SLOT_2, &args![]);
}

// Typed from 00d9fc30
pub fn hkp_default_toi_resource_mgr_end_toi_and_free_resources(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    record: Ptr,
) {
    const FIELD_8: u32 = 8;
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0x10;
    let size = e.mem.u32(this.addr() + FIELD_8);
    let buffer = e.mem.u32(record.addr() + FIELD_18);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_18);
    e.vcall(allocator, SLOT, &args![buffer, size]);
}

// Typed from 00da0680
pub fn initialize_step(e: &mut Engine, object: Ptr, flag: u32) {
    const STEP: u32 = 0x42;
    const STEP_2: u32 = 0x40;
    const STEP_3: u32 = 0x14;
    const STEP_4: u32 = 0x44;
    const STEP_5: u32 = 0x48;
    const STEP_6: u32 = 0x20;
    const STEP_7: u32 = 0x30;
    const STEP_8: u32 = 5;
    const STEP_9: u32 = 0x50;
    const STEP_10: u32 = 0x54;
    const STEP_11: u32 = 0x58;
    const RECORD: u32 = 0x8000_0000;
    if object.is_null() {
        return;
    }
    let me = object.addr();
    if flag != 0 {
        e.mem.set_u16(me.wrapping_add(STEP), 0);
        e.mem.set_u16(me.wrapping_add(STEP_2), 0);
        let member = me.wrapping_add(STEP_3);
        let distance = (me.to_le_bytes()[0]).wrapping_sub(member.to_le_bytes()[0]);
        e.mem.set_u32(me.wrapping_add(STEP_4), 0);
        e.mem.set_u32(me.wrapping_add(STEP_5), 0);
        e.mem.set_u32(me.wrapping_add(STEP_6), 1);
        e.mem.set_u32(me.wrapping_add(STEP_7), 0);
        e.mem.set_u8(member.wrapping_add(STEP_8), distance);
    }
    e.mem.set_u32(me.wrapping_add(STEP_9), 0);
    e.mem.set_u32(me.wrapping_add(STEP_10), 0);
    e.mem.set_u32(me.wrapping_add(STEP_11), RECORD);
}

// Typed from 00da06d0
pub fn update_step(e: &mut Engine, object: Ptr) {
    const STEP: u32 = 0x10;
    const STEP_2: u32 = 0x58;
    const STEP_3: u32 = 0x54;
    const STEP_4: u32 = 0x50;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 8;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    let me = object.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router.wrapping_add(STEP));
    let capacity = e.mem.u32(me.wrapping_add(STEP_2));
    e.mem.set_u32(me.wrapping_add(STEP_3), 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(me.wrapping_add(STEP_4));
        let bytes = (capacity & MASK).wrapping_mul(STRIDE);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(me.wrapping_add(STEP_2), RECORD);
    e.mem.set_u32(me.wrapping_add(STEP_4), 0);
}

// Typed from 00da0800
pub fn hk_localframe_group_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_8: u32 = 8;
    const LOCAL_FRAME_GROUP_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(this.addr() + FIELD_8))
    );
    e.mem.set_u32(this.addr(), LOCAL_FRAME_GROUP_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let size = u32::from(e.mem.u16(this.addr() + FIELD_4));
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00da2560
pub fn hk_display_geometry_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_8: u32 = 8;
    const OWN_VTABLE: u32 = 0x010c_e2b4;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const GEOMETRY_BLOCK_SIZE: u32 = 0x18;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let block = e.mem.u32(this.addr() + FIELD_8);
    e.mem.set_u32(this.addr(), OWN_VTABLE);
    if block != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_e530,
            crate::havok::convex_vertices_shape::hk_geometry_destructor(e, crate::word_as(block))
        );
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![block, GEOMETRY_BLOCK_SIZE]);
        e.mem.set_u32(this.addr() + FIELD_8, 0);
    }
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00da2db0
pub fn hk_bsd_socket_is_ok(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    const HANDLE: u32 = 0x20;
    let open = (e.mem.u32(this.addr() + HANDLE)) != u32::MAX;
    e.mem.set_u8(out, u8::from(open));
    out
}

// Typed from 00da2dc0
pub fn hk_bsd_socket_close(e: &mut Engine, this: Ptr) {
    const HANDLE: u32 = 0x20;
    let handle = e.mem.u32(this.addr() + HANDLE);
    if handle != u32::MAX {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00ee_6d44,
            crate::dispatch::forward::forward_45(e, crate::word_as(handle))
        );
        e.mem.set_u32(this.addr() + HANDLE, u32::MAX);
    }
}

// Typed from 00da2de0
pub fn open_bsd_socket(e: &mut Engine, this: Ptr) -> bool {
    const SLOT: u32 = 0x10;
    const ARGUMENT: u32 = 2;
    const HANDLE: u32 = 0x20;
    e.vcall(this.addr(), SLOT, &args![]);
    let handle = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ee_6d4a,
        crate::dispatch::forward::forward_46(e, crate::word_as(ARGUMENT), 1u32, 0u32)
    );
    e.mem.set_u32(this.addr() + HANDLE, handle);
    handle == u32::MAX
}

// Typed from 00da2e10
pub fn hk_bsd_socket_read(e: &mut Engine, this: Ptr, buffer: u32, length: u32) -> i32 {
    const HANDLE: u32 = 0x20;
    const WOULD_BLOCK: u32 = 0x2733;
    const SLOT: u32 = 0x10;
    let handle = e.mem.u32(this.addr() + HANDLE);
    if handle == u32::MAX {
        return 0;
    }
    let count = e
        .call(0x00ee_6d56, &args![handle, buffer, length, 0u32])
        .i32();
    if (count > 0) && (count != (-1)) {
        return count;
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ee_6d50,
        crate::dispatch::forward::forward_47(e)
    ))
    .u32()
        != WOULD_BLOCK
    {
        e.vcall(this.addr(), SLOT, &args![]);
    }
    0
}

// Typed from 00da2e60
pub fn hk_bsd_socket_write(e: &mut Engine, this: Ptr, buffer: u32, length: u32) -> i32 {
    const HANDLE: u32 = 0x20;
    const WOULD_BLOCK: u32 = 0x2733;
    const SLOT: u32 = 0x10;
    let handle = e.mem.u32(this.addr() + HANDLE);
    if handle == u32::MAX {
        return 0;
    }
    let count = e
        .call(0x00ee_6d5c, &args![handle, buffer, length, 0u32])
        .i32();
    if (count > 0) && (count != (-1)) {
        return count;
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ee_6d50,
        crate::dispatch::forward::forward_47(e)
    ))
    .u32()
        != WOULD_BLOCK
    {
        e.vcall(this.addr(), SLOT, &args![]);
    }
    0
}

// Typed from 00da2eb0
pub fn socket_is_digit(e: &mut Engine, character: u32, out: u32) -> u32 {
    const STEP: u32 = 0x30;
    const LIMIT: u32 = 9;
    let digit = character.wrapping_sub(STEP) <= LIMIT;
    e.mem.set_u8(out, u8::from(digit));
    out
}

// Typed from 00da2f90
pub fn hk_bsd_socket_async_select(
    e: &mut Engine,
    this: Ptr,
    window: u32,
    message: u32,
    events: u32,
) -> bool {
    const MASK: u32 = 0xc;
    const SHIFT: u32 = 2;
    const MASK_2: u32 = 3;
    const HANDLE: u32 = 0x20;
    let flags = ((events & MASK) << SHIFT) | (events & MASK_2);
    let handle = e.mem.u32(this.addr() + HANDLE);
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00ee_6d7a,
        crate::dispatch::forward::forward_54(
            e,
            crate::word_as(handle),
            crate::word_as(window),
            crate::word_as(message),
            crate::word_as(flags)
        )
    ))
    .u32()
        != 0
}

// Typed from 00da6de0
pub fn hk_list_agent3_calc_statistics(
    e: &mut Engine,
    _unused_1: u32,
    first: u32,
    second: u32,
    collector: Ptr,
) {
    const SLOT: u32 = 0x18;
    const STATISTICS_NAME: u32 = 0x010d_50a8;
    const SLOT_2: u32 = 0x1c;
    e.vcall(collector.addr(), SLOT, &args![STATISTICS_NAME]);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_7250, crate::havok::box_contacts::hkpagentmachineutil_sdk::hkp_agent_machine_util_calc_1n_statistics(e,crate::word_as(first),crate::word_as(second),crate::word_as(collector)));
    e.vcall(collector.addr(), SLOT_2, &args![]);
}

// Typed from 00da6fa0
pub fn hk_agent1n_machine_update_track_first_sector(
    e: &mut Engine,
    _a0: u32,
    _a1: u32,
    track: u32,
) -> u32 {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x8000_0000;
    const STEP: u32 = 0x10;
    if track != 0 {
        e.mem.set_u32(track, 0);
        e.mem.set_u32(track + FIELD_4, 0);
        e.mem.set_u32(track + FIELD_8, RECORD);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_4430,
        crate::havok::packfile_agents::hkpagent1nmachine_contact::makes_a_track_with_one_end_sector(
            e,
            crate::word_as(track)
        )
    );
    track.wrapping_add(STEP)
}

// Typed from 00da7150
pub fn hkp_symmetric_agent_flip_body_collector_add_cd_body_pair(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
) {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 4;
    const FIELD_4: u32 = 4;
    let this = this.addr();
    let target = e.mem.u32(this + FIELD_8);
    e.vcall(target, SLOT, &args![second, first]);
    let status = e.mem.u8(target + FIELD_4);
    e.mem.set_u8(this + FIELD_4, status);
}

// Typed from 00dabe90
pub fn hkp_gsk_base_agent_cleanup(e: &mut Engine, this: Ptr, _unused_2: u32) {
    const SLOT: u32 = 0;
    if this.addr() != 0 {
        e.vcall(this.addr(), SLOT, &args![1u32]);
    }
}

// Typed from 00dacaf0
pub fn hkp_gskf_agent_cleanup(e: &mut Engine, this: Ptr, flag: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_30: u32 = 0x30;
    const SLOT: u32 = 0;
    let me = this.addr();
    let motion = e.mem.u32(me + FIELD_8);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_d640,
        crate::havok::gsk_contacts::hkpgskmanifoldutil_manifold::hkgsk_manifold_cleanup(
            e,
            crate::word_as(me + FIELD_30),
            crate::word_as(motion),
            crate::word_as(flag)
        )
    );
    e.vcall(me, SLOT, &args![1u32]);
}

// Typed from 00db7860
pub fn hkcrc32streamwriter_get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    !(e.mem.u32(this.addr() + FIELD_8))
}

// Typed from 00db7870
pub fn hkcrc32streamwriter_construct(e: &mut Engine, this: Ptr, initial: u32) -> Ptr {
    const FIELD_6: u32 = 6;
    const RECORD: u32 = 0x010d_538c;
    const FIELD_8: u32 = 8;
    e.mem.set_u16(this.addr() + FIELD_6, 1);
    e.mem.set_u32(this.addr(), RECORD);
    e.mem.set_u32(this.addr() + FIELD_8, !initial);
    this
}

// Typed from 00db8540
pub fn hk_array_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x010d_6138;
    const STEP: u32 = 6;
    const STEP_2: u32 = 0xc;
    const STEP_3: u32 = 0x10;
    const STEP_4: u32 = 0x14;
    const RECORD_2: u32 = 0x8000_0000;
    const STEP_5: u32 = 0x18;
    const STEP_6: u32 = 4;
    const STEP_7: u32 = 8;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x2c;
    const MASK: u32 = 0xffff_ff00;
    const STEP_8: u32 = 0x1c;
    let me = this.addr();
    e.mem.set_u32(me, RECORD);
    e.mem.set_u16(me.wrapping_add(STEP), 1);
    e.mem.set_u32(me.wrapping_add(STEP_2), 0);
    e.mem.set_u32(me.wrapping_add(STEP_3), 0);
    e.mem.set_u32(me.wrapping_add(STEP_4), RECORD_2);
    let array = me.wrapping_add(STEP_5);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array.wrapping_add(STEP_6), 0);
    e.mem.set_u32(array.wrapping_add(STEP_7), u32::MAX);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router.wrapping_add(STEP_3));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_2030,
        crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u64_reserve(
            e,
            crate::word_as(array),
            crate::word_as(allocator),
            crate::word_as(0u32)
        )
    );
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router.wrapping_add(STEP_3));
    let member = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    if member == 0 {
        e.mem.set_u32(me.wrapping_add(STEP_7), 0);
        return this;
    }
    let ignored = me & MASK;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(member),
            crate::word_as(ignored)
        )
    );
    e.mem.set_u32(member.wrapping_add(STEP_3), 0);
    e.mem.set_u32(member.wrapping_add(STEP_4), 0);
    e.mem.set_u32(member.wrapping_add(STEP_5), RECORD_2);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(member.wrapping_add(STEP_8)),
            crate::word_as(ignored)
        )
    );
    e.mem.set_u32(me.wrapping_add(STEP_7), member);
    this
}

// Typed from 00dba610
pub fn initialize_globals(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x0126_9b80;
    const GLOBAL_2: u32 = 0x0126_9b7e;
    const GLOBAL_3: u32 = 0x0126_9b78;
    const RECORD: u32 = 0x010d_6260;
    const ARGUMENT: u32 = 0x00fd_e2a0;
    const RECORD_2: u32 = 0x0126_9b78;
    let guard = e.mem.u32(GLOBAL);
    if (guard & 1) == 0 {
        e.mem.set_u32(GLOBAL, guard | 1);
        e.mem.set_u16(GLOBAL_2, 1);
        e.mem.set_u32(GLOBAL_3, RECORD);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_658f,
            crate::crt::runtime::atexit(e, crate::word_as(ARGUMENT))
        );
    }
    RECORD_2
}

// Typed from 00dbb920
pub fn hk_data_class_native_get_name(e: &mut Engine, this: Ptr) -> u32 {
    const CLASS: u32 = 0xc;
    let class = (Ptr::<()>::new(e.mem.u32(this.byte_add(CLASS).addr()))).addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_6d40,
        crate::havok::fields::hk_class_get_name(e, crate::word_as(class))
    )
}

// Typed from 00dbb930
pub fn hk_data_class_native_get_version(e: &mut Engine, this: Ptr) -> u32 {
    const CLASS: u32 = 0xc;
    let class = (Ptr::<()>::new(e.mem.u32(this.byte_add(CLASS).addr()))).addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_7120,
        crate::havok::fields::hk_class_get_described_version(e, crate::word_as(class))
    )
}

// Typed from 00dbb9d0
pub fn hk_data_class_native_get_num_declared_members(e: &mut Engine, this: Ptr) -> i32 {
    const CLASS: u32 = 0xc;
    let class = (Ptr::<()>::new(e.mem.u32(this.byte_add(CLASS).addr()))).addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_6f70,
        crate::havok::fields::hk_class_get_num_declared_members(e, crate::word_as(class))
    )
}

// Typed from 00dbb9e0
pub fn hk_data_class_native_get_declared_member_index_by_name(
    e: &mut Engine,
    this: Ptr,
    name: u32,
) -> i32 {
    const CLASS: u32 = 0xc;
    let class = (Ptr::<()>::new(e.mem.u32(this.byte_add(CLASS).addr()))).addr();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_7080, crate::havok::class_metadata::reflection_havok::hk_class_get_declared_member_index_by_name(e,crate::word_as(class),crate::word_as(name)); registers class, name).i32()
}

// Typed from 00dbb9f0
pub fn hk_data_class_native_get_num_members(e: &mut Engine, this: Ptr) -> i32 {
    const CLASS: u32 = 0xc;
    let class = (Ptr::<()>::new(e.mem.u32(this.byte_add(CLASS).addr()))).addr();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f00, crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e,crate::word_as(class)); registers class).i32()
}

// Typed from 00dbba00
pub fn hk_data_class_native_get_member_index_by_name(e: &mut Engine, this: Ptr, name: u32) -> i32 {
    const CLASS: u32 = 0xc;
    let class = (Ptr::<()>::new(e.mem.u32(this.byte_add(CLASS).addr()))).addr();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_7030, crate::havok::class_metadata::reflection_havok::hk_class_get_member_index_by_name(e,crate::word_as(class),crate::word_as(name)); registers class, name).i32()
}

// Typed from 00dbba10
pub fn hkdataobjectnative_get(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> f32 {
    0.0
}

// Typed from 00dbbb20
pub fn hk_data_object_native_is_valid(e: &mut Engine, this: Ptr, index: i32) -> bool {
    const CLASS: u32 = 0x10;
    let class = (Ptr::<()>::new(e.mem.u32(this.byte_add(CLASS).addr()))).addr();
    let count = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f00, crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e,crate::word_as(class)); registers class).i32();
    index < count
}

// Typed from 00dbbb40
pub fn hk_data_object_native_get_member_value(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    index: u32,
) -> Ptr {
    const SLOT: u32 = 0x20;
    const FIELD_4: u32 = 4;
    let value = e.vcall(this.addr(), SLOT, &args![index]).u32();
    e.mem.set_u32(out.addr(), this.addr());
    e.mem.set_u32(out.addr() + FIELD_4, value);
    out
}

// Typed from 00dbbe30
pub fn hk_data_object_native_get_member_name(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const CLASS: u32 = 0x10;
    let class = (Ptr::<()>::new(e.mem.u32(this.byte_add(CLASS).addr()))).addr();
    let member = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f20, crate::havok::class_metadata::reflection_havok::hk_class_get_member(e,crate::word_as(class),crate::word_as(index)); registers class, index).u32();
    e.mem.u32(member)
}

// Typed from 00dbd720
pub fn packfile_section_array_bytes(e: &mut Engine, array: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 3;
    const SHIFT: u32 = 4;
    e.mem.u32(array + FIELD_4).wrapping_mul(STRIDE) << SHIFT
}

// Typed from 00dbd730
pub fn sub_stream_is_ok(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0xc;
    let inner = e.mem.u32(this.addr() + FIELD_8);
    e.vcall(inner, SLOT, &args![out]);
    out
}

// Typed from 00dbd750
pub fn sub_stream_write(e: &mut Engine, this: Ptr, data: u32, size: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x10;
    let inner = e.mem.u32(this.addr() + FIELD_8);
    e.vcall(inner, SLOT, &args![data, size]).u32()
}

// Typed from 00dbd760
pub fn sub_stream_flush(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x14;
    let inner = e.mem.u32(this.addr() + FIELD_8);
    e.vcall(inner, SLOT, &args![]).u32()
}

// Typed from 00dbd770
pub fn sub_stream_seek_tell_supported(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x18;
    let inner = e.mem.u32(this.addr() + FIELD_8);
    e.vcall(inner, SLOT, &args![out]);
    out
}

// Typed from 00dbd790
pub fn sub_stream_seek(e: &mut Engine, this: Ptr, offset: u32, mode: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x1c;
    let t = this.addr();
    let inner = e.mem.u32(t + FIELD_8);
    if mode == 0 {
        let target = e.mem.u32(t + FIELD_C).wrapping_add(offset);
        e.vcall(inner, SLOT, &args![target, mode]).u32()
    } else {
        e.vcall(inner, SLOT, &args![offset, mode]).u32()
    }
}

// Typed from 00dbd7d0
pub fn sub_stream_tell(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x20;
    const FIELD_C: u32 = 0xc;
    let t = this.addr();
    let inner = e.mem.u32(t + FIELD_8);
    let position = e.vcall(inner, SLOT, &args![]).u32();
    position.wrapping_sub(e.mem.u32(t + FIELD_C))
}

// Typed from 00dc1670
pub fn hk_structure_layout_hk_structure_layout(e: &mut Engine, this: Ptr) -> Ptr {
    const DEFAULT_LAYOUT_RULES: u32 = 0x011b_7b88;
    let rules = e.mem.u32(DEFAULT_LAYOUT_RULES);
    e.mem.set_u32(this.addr(), rules);
    this
}

// Typed from 00dc1bb0
pub fn invoke_map_find_key(e: &mut Engine, this: u32, key: u32, map: u32, extra: u32) {
    const FIELD_8: u32 = 8;
    let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_18f0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_find_key(e,crate::word_as(map),crate::word_as(key)); registers map, key).i32();
    if found > e.mem.i32(map + FIELD_8) {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_1960, crate::havok::strings_and_transforms::hkstructurelayout_class_layout::retarget_class_inplace(e,crate::word_as(key),crate::word_as(this),crate::word_as(map),crate::word_as(extra)));
    }
}

// Typed from 00dc1bf0
pub fn hkdataobjectutil_query_object_value_as_int(
    e: &mut Engine,
    target: u32,
    member: Ptr,
    value: Ptr,
    _unused_4: u32,
) -> u32 {
    const M_TYPE: u32 = 0xc;
    const LIMIT: u8 = 0x18;
    const LIMIT_2: u8 = 0x1f;
    const M_ENUM: u32 = 8;
    let kind = e.mem.u8(member.byte_add(M_TYPE).addr());
    if (kind == LIMIT) || (kind == LIMIT_2) {
        if e.mem.u32(member.byte_add(M_ENUM).addr()) != 0 {
            let number = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_a990,
                crate::havok::hkdataobject_b::hk_data_object_value_as_int(e, crate::word_as(value))
            );
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6bc0, crate::havok::axis_selection_helpers::support_96_the_member_is_passed_to_the_size_function_object::the_member_is_passed_to_the_size_function(e,crate::word_as(member),crate::word_as(target),crate::word_as(number)));
        }
        return 0;
    }
    1
}

// Typed from 00dc9520
pub fn hk_data_object_native_get_next_member(_e: &mut Engine, _this: Ptr, index: i32) -> i32 {
    index.wrapping_add(1)
}

// Typed from 00dc9e70
pub fn clear(e: &mut Engine, this: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_18: u32 = 0x18;
    e.mem.set_u32(this, 0);
    e.mem.set_u32(this + FIELD_4, 0);
    e.mem.set_u32(this + FIELD_8, RECORD);
    let map = this + FIELD_C;
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + FIELD_4, 0);
    e.mem.set_u32(map + FIELD_8, u32::MAX);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1fe0,
        crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(
            e,
            crate::word_as(map),
            crate::word_as(allocator),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(this + FIELD_18, u32::MAX);
    this
}

// Typed from 00dcc160
pub fn hk_istream_destruct(e: &mut Engine, this: u32) {
    const FIELD_8: u32 = 8;
    const ISTREAM_VTABLE: u32 = 0x010d_7540;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    let reader = e.mem.u32(this + FIELD_8);
    e.mem.set_u32(this, ISTREAM_VTABLE);
    if reader != 0 {
        e.call(0x00c9_05b0, &args![reader]);
    }
    e.mem.set_u32(this, BASE_OBJECT_VTABLE);
}

// Typed from 00dcc670
pub fn hk_istream_construct(e: &mut Engine, this: u32, name: u32) -> u32 {
    const FIELD_6: u32 = 6;
    const ISTREAM_VTABLE: u32 = 0x010d_7540;
    const READER_FACTORY: u32 = 0x0126_8364;
    const SLOT: u32 = 0xc;
    const FIELD_8: u32 = 8;
    e.mem.set_u16(this + FIELD_6, 1);
    e.mem.set_u32(this, ISTREAM_VTABLE);
    let factory = e.mem.u32(READER_FACTORY);
    let reader = e.vcall(factory, SLOT, &args![name]).u32();
    e.mem.set_u32(this + FIELD_8, reader);
    this
}

// Typed from 00dcd140
pub fn hkp_mesh_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_1: u32,
) {
    const FIELD_3C: u32 = 0x3c;
    const FIELD_10: u32 = 0x10;
    const FIELD_34: u32 = 0x34;
    const MASK: u32 = 0x3fff_ffff;
    const ENTRY_SIZE: u32 = 0x38;
    const FIELD_38: u32 = 0x38;
    const SLOT: u32 = 0x14;
    const ARGUMENT: u32 = 3;
    const SUBPART_ARRAY_NAME: u32 = 0x010d_7724;
    const BASE_ARGUMENT: u32 = 0x0126_9198;
    let me = this.addr();
    let capacity = e.mem.u32(me + FIELD_3C);
    if ((i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0)
        || ((e.mem.u8(collector.addr() + FIELD_10)) != 0)
    {
        let data = e.mem.u32(me + FIELD_34);
        let capacity_bytes = (capacity & MASK).wrapping_mul(ENTRY_SIZE);
        let word = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_6f80,
            crate::havok::methods::hk_statistics_collector_get_allocated_size(
                e,
                crate::word_as(data),
                crate::word_as(capacity_bytes)
            )
        );
        let used = e.mem.u32(me + FIELD_38).wrapping_mul(ENTRY_SIZE);
        let data = e.mem.u32(me + FIELD_34);
        e.vcall(
            collector.addr(),
            SLOT,
            &args![ARGUMENT, SUBPART_ARRAY_NAME, data, used, word],
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_13e0,
        crate::havok::lifecycle::hkp_shape_collection_calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(collector),
            crate::word_as(BASE_ARGUMENT)
        )
    );
}

// Typed from 00dcd4b0
pub fn entity_selector_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const ENTITY_SELECTOR_VTABLE: u32 = 0x010d_77b4;
    e.mem.set_u32(this.addr(), ENTITY_SELECTOR_VTABLE);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00dd0420
pub fn update_fill_table(e: &mut Engine, this: u32, flag: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const VALUE: u32 = 0x10;
    const FIELD_1C: u32 = 0x1c;
    if flag != 0 {
        e.mem.set_u32(this, 0);
        e.mem.set_u32(this + FIELD_8, 0);
        e.mem.set_u32(this + FIELD_C, 0);
        e.mem.set_u32(this + FIELD_4, VALUE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d5_1760,
            crate::havok::array_growth_helpers::support_94_walk_geometry::walk(
                e,
                crate::word_as(this + FIELD_1C),
                crate::word_as(this)
            )
        );
        let word = e.mem.u32(this + FIELD_4);
        e.mem.set_u32(this, word);
    }
    this
}

// Typed from 00dd0460
pub fn hkp_constraint_chain_instance_entity_removed_callback(
    e: &mut Engine,
    this: Ptr,
    entity: Ptr,
) {
    const FIELD_8: u32 = 8;
    const FIELD_94: u32 = 0x94;
    const FIELD_44: u32 = 0x44;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_8C: u32 = 0x8c;
    const FIELD_A4: u32 = 0xa4;
    const FIELD_90: u32 = 0x90;
    let world = e.mem.u32(entity.addr() + FIELD_8);
    let counter = e.mem.u32(world + FIELD_94);
    e.mem.set_u32(world + FIELD_94, counter.wrapping_add(1));
    let action = e.mem.u32(this.addr() + FIELD_44);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_7510,
        crate::havok::hkpworld_i::remove_action_immediately(
            e,
            crate::word_as(world),
            crate::word_as(action)
        )
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_3da0, crate::havok::methods::hkp_world_operation_util_remove_constraint_from_critical_locked_island(e, crate::word_as(world), crate::word_as(this)));
    let counter = e.mem.u32(world + FIELD_94).wrapping_sub(1);
    e.mem.set_u32(world + FIELD_94, counter);
    if (counter == 0) && (e.mem.u8(world + FIELD_9C) == 0) {
        if e.mem.u32(world + FIELD_8C) != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_1120,
                crate::havok::hkpworld_c::flush_pending_operations(e, crate::word_as(world))
            );
        }
        if (e.mem.u32(world + FIELD_A4) == 1) && (e.mem.u32(world + FIELD_90) != 0) {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_1140,
                crate::havok::hkpworld_c::flush_body_operations(e, crate::word_as(world))
            );
        }
    }
}

// Typed from 00dd13e0
pub fn get_stride_2(_e: &mut Engine, base: u32, index: u32) -> u32 {
    const STRIDE: u32 = 9;
    const STEP: u32 = 4;
    const STEP_2: u32 = 0x20;
    index
        .wrapping_mul(STRIDE)
        .wrapping_shl(STEP)
        .wrapping_add(base)
        .wrapping_add(STEP_2)
}

// Typed from 00dd52a0
pub fn hkpmoppshapemediator_construct(e: &mut Engine, this: Ptr, container: u32) -> Ptr {
    const FIELD_6: u32 = 6;
    const MEDIATOR_VTABLE: u32 = 0x010d_7bb8;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 4;
    const FIELD_C: u32 = 0xc;
    let mediator = this.addr();
    e.mem.set_u16(mediator + FIELD_6, 1);
    e.mem.set_u32(mediator, MEDIATOR_VTABLE);
    e.mem.set_u32(mediator + FIELD_8, container);
    let count = e.vcall(container, SLOT, &args![]).u32();
    e.mem.set_u32(mediator + FIELD_C, count);
    this
}

// Typed from 00dd5d50
pub fn hkpmoppcachedshapemediator_construct(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const VTABLE_MEDIATOR: u32 = 0x010d_7be4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 4;
    const FIELD_18: u32 = 0x18;
    let me = this.addr();
    e.mem.set_u16(me + FIELD_6, 1);
    e.mem.set_u32(me, VTABLE_MEDIATOR);
    e.mem.set_u32(me + FIELD_8, 0);
    e.mem.set_u32(me + FIELD_C, 0);
    e.mem.set_u32(me + FIELD_10, RECORD);
    e.mem.set_u32(me + FIELD_14, source.addr());
    let count = e.vcall(source.addr(), SLOT, &args![]).u32();
    e.mem.set_u32(me + FIELD_18, count);
    this
}

// Typed from 00dd5d90
pub fn hkpmoppcachedshapemediator_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_MEDIATOR: u32 = 0x010d_7be4;
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const RECORD_SIZE: u32 = 0x6c;
    const RECORD: u32 = 0x8000_0000;
    const VTABLE_BASE: u32 = 0x0102_e388;
    let me = this.addr();
    e.mem.set_u32(me, VTABLE_MEDIATOR);
    e.mem.set_u32(me + FIELD_14, 0);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(me + FIELD_10);
    e.mem.set_u32(me + FIELD_C, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(me + FIELD_8);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK).wrapping_mul(RECORD_SIZE)],
        );
    }
    e.mem.set_u32(me + FIELD_8, 0);
    e.mem.set_u32(me + FIELD_10, RECORD);
    e.mem.set_u32(me, VTABLE_BASE);
}

// Typed from 00dd5e60
pub fn hkp_convex_translate_shape_get_num_collision_spheres_impl(e: &mut Engine, this: Ptr) -> u32 {
    const M_CHILD_SHAPE: u32 = 0x18;
    const SLOT: u32 = 0x2c;
    let child = e.mem.u32(this.byte_add(M_CHILD_SHAPE).addr());
    e.vcall(child, SLOT, &args![]).u32()
}

// Typed from 00dd5e70
pub fn hkp_convex_translate_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: u32,
    _unused_1: u32,
) {
    const M_CHILD_SHAPE: u32 = 0x18;
    const SLOT: u32 = 0xc;
    const CHILD_LABEL: u32 = 0x010c_6fec;
    const TRANSLATE_SHAPE_CLASS: u32 = 0x0126_8940;
    let child = e.mem.u32(this.byte_add(M_CHILD_SHAPE).addr());
    e.vcall(collector, SLOT, &args![CHILD_LABEL, child, 0u32]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_0360,
        crate::havok::entity_simulation::calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(collector),
            crate::word_as(TRANSLATE_SHAPE_CLASS)
        )
    );
}

// Typed from 00dd6ea0
pub fn object_get_2(e: &mut Engine, out: Ptr, first: Ptr, second: Ptr) -> u32 {
    let first_word = e.mem.u32(first.addr());
    let second_word = e.mem.u32(second.addr());
    e.mem.set_u8(out.addr(), u8::from(first_word < second_word));
    out.addr()
}

// Typed from 00dd70f0
pub fn object_get_3(e: &mut Engine, out: Ptr, first: u32, second: u32) -> u32 {
    e.mem.set_u8(out.addr(), u8::from(first < second));
    out.addr()
}

// Typed from 00dd73d0
pub fn hkfreelist_construct(_e: &mut Engine, base: u32, extra: u32) -> u32 {
    const LIMIT: u32 = 0x10;
    const STEP: u32 = 0x10;
    if extra > LIMIT {
        base.wrapping_add(extra)
    } else {
        base.wrapping_add(STEP)
    }
}

// Typed from 00dd7de0
pub fn hk_free_list_allocator_server_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const BASE_VTABLE: u32 = 0x010d_7c10;
    e.mem.set_u32(this.addr(), BASE_VTABLE);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00dd8fa0
pub fn install_table_and_call_8(e: &mut Engine) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 8;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 8;
    const FIELD_6: u32 = 6;
    const RECORD: u32 = 0x010d_7c58;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block, RECORD);
    block
}

// Typed from 00dd90d0
pub fn hk_i_archive_read_raw(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> u32 {
    const READER: u32 = 8;
    const SLOT: u32 = 0x10;
    let reader = (Ptr::<()>::new(e.mem.u32(this.byte_add(READER).addr()))).addr();
    e.vcall(reader, SLOT, &args![buffer, size]).u32()
}

// Typed from 00dd90e0
pub fn hk_i_archive_is_ok(e: &mut Engine, this: Ptr, flag: Ptr) -> Ptr {
    const READER: u32 = 8;
    const SLOT: u32 = 0xc;
    let reader = (Ptr::<()>::new(e.mem.u32(this.byte_add(READER).addr()))).addr();
    e.vcall(reader, SLOT, &args![flag]);
    flag
}

// Typed from 00dd9160
pub fn hk_i_archive_construct(e: &mut Engine, this: u32, name: u32, flag: u32) -> u32 {
    const FIELD_6: u32 = 6;
    const IARCHIVE_VTABLE: u32 = 0x010d_7c80;
    const FIELD_C: u32 = 0xc;
    const READER_FACTORY: u32 = 0x0126_8364;
    const SLOT: u32 = 0xc;
    const FIELD_8: u32 = 8;
    e.mem.set_u16(this + FIELD_6, 1);
    e.mem.set_u32(this, IARCHIVE_VTABLE);
    e.mem.set_u8(this + FIELD_C, flag.to_le_bytes()[0]);
    let factory = e.mem.u32(READER_FACTORY);
    let reader = e.vcall(factory, SLOT, &args![name]).u32();
    e.mem.set_u32(this + FIELD_8, reader);
    this
}

// Typed from 00dd91a0
pub fn hk_i_archive_construct_2(
    e: &mut Engine,
    this: u32,
    buffer: u32,
    size: u32,
    flag: u32,
) -> u32 {
    const FIELD_6: u32 = 6;
    const IARCHIVE_VTABLE: u32 = 0x010d_7c80;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x1c;
    const ARGUMENT_2: u32 = 2;
    const FIELD_8: u32 = 8;
    e.mem.set_u16(this + FIELD_6, 1);
    e.mem.set_u32(this, IARCHIVE_VTABLE);
    e.mem.set_u8(this + FIELD_C, flag.to_le_bytes()[0]);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let reader = e
        .call(0x00e0_5b40, &args![block, buffer, size, ARGUMENT_2])
        .u32();
    e.mem.set_u32(this + FIELD_8, reader);
    this
}

// Typed from 00dd91f0
pub fn hk_i_archive_destruct(e: &mut Engine, this: u32) {
    const FIELD_8: u32 = 8;
    const IARCHIVE_VTABLE: u32 = 0x010d_7c80;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    let reader = e.mem.u32(this + FIELD_8);
    e.mem.set_u32(this, IARCHIVE_VTABLE);
    if reader != 0 {
        e.call(0x00c9_05b0, &args![reader]);
    }
    e.mem.set_u32(this, BASE_OBJECT_VTABLE);
}

// Typed from 00dd9460
pub fn hk_process_factory_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const FACTORY_VTABLE: u32 = 0x010d_7c90;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const RECORD: u32 = 0x8000_0000;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x18;
    const ARGUMENT_2: u32 = 0x7d0;
    const FIELD_18: u32 = 0x18;
    let me = this.addr();
    e.mem.set_u16(me + FIELD_6, 1);
    e.mem.set_u32(me, FACTORY_VTABLE);
    e.mem.set_u32(me + FIELD_8, 0);
    e.mem.set_u32(me + FIELD_C, 0);
    e.mem.set_u32(me + FIELD_10, 0);
    e.mem.set_u32(me + FIELD_14, RECORD);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    if block != 0 {
        let section = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_6da0,
            crate::havok::lifecycle::hk_critical_section_hk_critical_section(
                e,
                crate::word_as(block),
                crate::word_as(ARGUMENT_2)
            )
        )
        .addr();
        e.mem.set_u32(me + FIELD_18, section);
    } else {
        e.mem.set_u32(me + FIELD_18, 0);
    }
    this
}

// Typed from 00dd9550
pub fn hkprocessfactory_update_in_order(e: &mut Engine) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x1c;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_9460,
        crate::havok::methods::hk_process_factory_construct(e, crate::word_as(block))
    )
    .addr()
}

// Typed from 00dd97c0
pub fn hk_debug_display_handler_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const HANDLER_VTABLE: u32 = 0x010d_7cfc;
    e.mem.set_u32(this.addr(), HANDLER_VTABLE);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00dd9cc0
pub fn hk_server_debug_display_handler_construct(e: &mut Engine, this: u32, archive: u32) -> u32 {
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const DISPLAY_HANDLER_VTABLE: u32 = 0x010d_7cfc;
    const HANDLER_VTABLE: u32 = 0x010d_7da8;
    const HANDLER_INTERFACE_VTABLE: u32 = 0x010d_7d54;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x18;
    const ARGUMENT_2: u32 = 0x3e8;
    e.mem.set_u16(this + FIELD_6, 1);
    e.mem.set_u32(this + FIELD_8, DISPLAY_HANDLER_VTABLE);
    e.mem.set_u32(this, HANDLER_VTABLE);
    e.mem.set_u32(this + FIELD_8, HANDLER_INTERFACE_VTABLE);
    e.mem.set_u32(this + FIELD_C, archive);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    if block != 0 {
        let section = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_6da0,
            crate::havok::lifecycle::hk_critical_section_hk_critical_section(
                e,
                crate::word_as(block),
                crate::word_as(ARGUMENT_2)
            )
        )
        .addr();
        e.mem.set_u32(this + FIELD_10, section);
        return this;
    }
    e.mem.set_u32(this + FIELD_10, 0);
    this
}

// Typed from 00dd9d20
pub fn hk_base_object_destruct_2(e: &mut Engine, this: u32) {
    const FIELD_10: u32 = 0x10;
    const HANDLER_VTABLE: u32 = 0x010d_7da8;
    const FIELD_8: u32 = 8;
    const HANDLER_INTERFACE_VTABLE: u32 = 0x010d_7d54;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x18;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    const DISPLAY_HANDLER_VTABLE: u32 = 0x010d_7cfc;
    let section = e.mem.u32(this + FIELD_10);
    e.mem.set_u32(this, HANDLER_VTABLE);
    e.mem.set_u32(this + FIELD_8, HANDLER_INTERFACE_VTABLE);
    if section != 0 {
        e.call(0x00fd_f058, &args![section]);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![section, ARGUMENT]);
    }
    e.mem.set_u32(this, BASE_OBJECT_VTABLE);
    e.mem.set_u32(this + FIELD_8, DISPLAY_HANDLER_VTABLE);
}

// Typed from 00dda690
pub fn hk_o_archive_construct(e: &mut Engine, this: u32, writer: u32) -> u32 {
    const MASK: u32 = 0xffff_ff00;
    const DISPLAY_OSTREAM_VTABLE: u32 = 0x010d_7db8;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0b40, crate::havok::methods::construct_5(e, crate::word_as(this), crate::word_as(writer), crate::word_as(this & MASK)); words this, writer, this & MASK);
    e.mem.set_u32(this, DISPLAY_OSTREAM_VTABLE);
    this
}

// Typed from 00dda6e0
pub fn hk_display_serialize_o_stream_constructor(e: &mut Engine, this: Ptr, stream: u32) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x1c;
    const ARGUMENT_2: u32 = 0x2000;
    const FIELD_8: u32 = 8;
    const OSTREAM_VTABLE: u32 = 0x010d_7db8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let writer = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(writer + FIELD_4, VALUE);
    let writer = e
        .call(0x00d2_7460, &args![writer, stream, ARGUMENT_2])
        .u32();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0830, crate::havok::lifecycle::hk_oarchive_constructor(e, crate::word_as(this), crate::word_as(writer), 0u8); words this, writer, 0u32);
    let held = e.mem.u32(this.addr() + FIELD_8);
    e.mem.set_u32(this.addr(), OSTREAM_VTABLE);
    e.call(0x00c9_05b0, &args![held]);
    this
}

// Typed from 00dda830
pub fn get_offset_5(e: &mut Engine, lists: u32) -> i32 {
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const STRIDE: i32 = 0xc;
    const STEP: i32 = 8;
    let total = e
        .mem
        .i32(lists + FIELD_10)
        .wrapping_add(e.mem.i32(lists + FIELD_4));
    total.wrapping_mul(STRIDE).wrapping_add(STEP)
}

// Typed from 00ddabe0
pub fn hk_i_archive_construct_3(e: &mut Engine, this: u32, reader: u32) -> u32 {
    const MASK: u32 = 0xffff_ff00;
    const DISPLAY_ISTREAM_VTABLE: u32 = 0x010d_7dc8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_9130,
        crate::havok::lifecycle::hk_i_archive_construct(
            e,
            crate::word_as(this),
            crate::word_as(reader),
            crate::word_as(this & MASK)
        )
    );
    e.mem.set_u32(this, DISPLAY_ISTREAM_VTABLE);
    this
}

// Typed from 00ddb5d0
pub fn hkinspectprocess_query_in_order(
    e: &mut Engine,
    first: u32,
    second: u32,
    flag: u8,
    fourth: u32,
    target: Ptr,
) -> u32 {
    if flag != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_b310, crate::havok::kdtree_and_streams::hkinspectprocess_dispatch::hk_inspect_process_add_top_level_object(e,crate::word_as(target),crate::word_as(first),crate::word_as(second),crate::word_as(fourth)); registers target, first, second, fourth)
            .u32()
    } else {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_b550, crate::havok::kdtree_and_streams::hkinspectprocess_dispatch::hk_inspect_process_remove_top_level_object(e,crate::word_as(target),crate::word_as(first)); registers target, first).u32()
    }
}

// Typed from 00ddb710
pub fn hkinspectprocess_update_in_order(e: &mut Engine, argument: u32) -> u32 {
    const STEP: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x30;
    const STEP_2: u32 = 4;
    const VALUE: u16 = 0x30;
    const STEP_3: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router.wrapping_add(STEP));
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block.wrapping_add(STEP_2), VALUE);
    let object = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_b600,
        crate::havok::data_containers::hkinspectprocess_construct(
            e,
            crate::word_as(block),
            crate::word_as(argument)
        )
    )
    .addr();
    if object == 0 {
        return 0;
    }
    object.wrapping_add(STEP_3)
}

// Typed from 00ddb750
pub fn hk_inspect_process_register_process(e: &mut Engine) {
    const PROCESS_FACTORY_GLOBAL: u32 = 0x0126_9cd0;
    const PROCESS_NAME: u32 = 0x010d_7dd4;
    const PROCESS_CREATOR: u32 = 0x00dd_b710;
    const PROCESS_ID_GLOBAL: u32 = 0x0126_9cd4;
    let factory = e.mem.u32(PROCESS_FACTORY_GLOBAL);
    let id = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(PROCESS_NAME),crate::word_as(PROCESS_CREATOR)); registers factory, PROCESS_NAME, PROCESS_CREATOR)
        .u32();
    e.mem.set_u32(PROCESS_ID_GLOBAL, id);
}

// Typed from 00ddc160
pub fn hkstatisticsprocess_update_in_order(e: &mut Engine, process_contexts: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x44;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x44;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_bf00, crate::havok::serialization_and_statistics::hkstatisticsprocess_dispatch::hk_statistics_process_hk_statistics_process(e,crate::word_as(block),crate::word_as(process_contexts)); registers block, process_contexts).u32();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00ddcb90
pub fn hk_process_factory_update_in_order_4(e: &mut Engine, _unused_0: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x24;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x24;
    const STEP: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let object = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_caf0,
        crate::havok::operations::hk_debug_display_process_ctor(e, crate::word_as(block))
    )
    .addr();
    if object != 0 {
        object.wrapping_add(STEP)
    } else {
        0
    }
}

// Typed from 00ddcbc0
pub fn hk_debug_display_process_register_process(e: &mut Engine) {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const PROCESS_NAME: u32 = 0x010c_ae0c;
    const PROCESS_CREATE: u32 = 0x00dd_cb90;
    const PROCESS_ID: u32 = 0x0126_9cdc;
    let factory = e.mem.u32(PROCESS_FACTORY);
    let id = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(PROCESS_NAME),crate::word_as(PROCESS_CREATE)); registers factory, PROCESS_NAME, PROCESS_CREATE)
        .u32();
    e.mem.set_u32(PROCESS_ID, id);
}

// Typed from 00ddcc40
pub fn hkp_physics_context_world_listener_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const LISTENER_VTABLE: u32 = 0x010d_7f04;
    e.mem.set_u32(this.addr(), LISTENER_VTABLE);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00ddcc60
pub fn hkpworldviewerbase_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_24: u32 = 0x24;
    const VIEWER_VTABLE_PRIMARY: u32 = 0x010d_7f44;
    const FIELD_8: u32 = 8;
    const VIEWER_VTABLE_SECONDARY: u32 = 0x010d_7f24;
    const FIELD_20: u32 = 0x20;
    const VIEWER_VTABLE_LISTENER: u32 = 0x010d_7f14;
    const LISTENER_VTABLE: u32 = 0x010d_7f04;
    const BASE_VTABLE_SECONDARY: u32 = 0x010d_1508;
    const BASE_VTABLE_PRIMARY: u32 = 0x0102_e388;
    let me = this.addr();
    let context = e.mem.u32(me + FIELD_24);
    e.mem.set_u32(me, VIEWER_VTABLE_PRIMARY);
    e.mem.set_u32(me + FIELD_8, VIEWER_VTABLE_SECONDARY);
    e.mem.set_u32(me + FIELD_20, VIEWER_VTABLE_LISTENER);
    if context != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_2210, crate::havok::physics_context::hkpphysicscontext_query::a_listener_is_removed_by_moving_the_last_one_into_its_place(e,crate::word_as(context),crate::word_as(me + FIELD_20)));
        let context = e.mem.u32(me + FIELD_24);
        e.call(0x00c9_05b0, &args![context]);
        e.mem.set_u32(me + FIELD_24, 0);
    }
    e.mem.set_u32(me + FIELD_20, LISTENER_VTABLE);
    e.mem.set_u32(me + FIELD_8, BASE_VTABLE_SECONDARY);
    e.mem.set_u32(me, BASE_VTABLE_PRIMARY);
}

// Typed from 00ddfcd0
pub fn hkpshapedisplaybuilder_install_table_and_call(e: &mut Engine) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x14;
    const FIELD_6: u32 = 6;
    const RECORD: u32 = 0x010d_80a4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x8000_0000;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block, RECORD);
    e.mem.set_u32(block + FIELD_8, 0);
    e.mem.set_u32(block + FIELD_C, 0);
    e.mem.set_u32(block + FIELD_10, RECORD_2);
    block
}

// Typed from 00de10b0
pub fn hk_base_object_destruct_3(e: &mut Engine, this: u32, flags: u32) -> u32 {
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    e.mem.set_u32(this, BASE_OBJECT_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let size = u32::from(e.mem.u16(this + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00de2950
pub fn hkp_world_invoke_world_add_listener(e: &mut Engine, this: Ptr, world: u32) {
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 8;
    let viewer = this.addr().wrapping_sub(STEP);
    let listener = if viewer != 0 {
        this.addr().wrapping_add(STEP_2)
    } else {
        0u32
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(
            e,
            crate::word_as(world),
            crate::word_as(listener)
        )
    );
}

// Typed from 00de2980
pub fn invoke_world_remove_listener(e: &mut Engine, this: Ptr, world: u32) {
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 8;
    let viewer = this.addr().wrapping_sub(STEP);
    let listener = if viewer != 0 {
        this.addr().wrapping_add(STEP_2)
    } else {
        0u32
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(
            e,
            crate::word_as(world),
            crate::word_as(listener)
        )
    );
}

// Typed from 00de3050
pub fn hkp_convex_radius_builder_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const SETUP_DEFAULT: u32 = 0x0101_7d00;
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(SETUP_DEFAULT));
    e.mem.set_u32(this.addr(), value);
    this
}

// Typed from 00de43e0
pub fn hkpconvexradiusbuilder_install_table_and_call(e: &mut Engine) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x14;
    const FIELD_6: u32 = 6;
    const RECORD: u32 = 0x010d_8224;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x8000_0000;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    e.mem.set_u16(block + FIELD_6, 1);
    e.mem.set_u32(block, RECORD);
    e.mem.set_u32(block + FIELD_8, 0);
    e.mem.set_u32(block + FIELD_C, 0);
    e.mem.set_u32(block + FIELD_10, RECORD_2);
    block
}

// Typed from 00de4470
pub fn hkp_constraint_viewer_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const STEP: u32 = 0xc0;
    const FIRST_CONSTANT: u32 = 0x0101_622c;
    const STEP_2: u32 = 8;
    const STEP_3: u32 = 0x18;
    const VALUE: u32 = 0x18;
    const SECOND_CONSTANT: u32 = 0x0101_6264;
    const STEP_4: u32 = 4;
    const STEP_5: u32 = 0xc;
    const THIRD_CONSTANT: u32 = 0x0101_6248;
    const STEP_6: u32 = 0x10;
    const STEP_7: u32 = 0x14;
    const STEP_8: u32 = 0x1c;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e1_0a00,
        crate::havok::fields::write_u32(e, crate::word_as(me.wrapping_add(STEP)))
    );
    let first = engine_core::x87::x87_quiet_bits(e.mem.u32(FIRST_CONSTANT));
    e.mem.set_u32(me.wrapping_add(STEP_2), first);
    e.mem.set_u32(me.wrapping_add(STEP_3), VALUE);
    let second = engine_core::x87::x87_quiet_bits(e.mem.u32(SECOND_CONSTANT));
    e.mem.set_u32(me.wrapping_add(STEP_4), second);
    e.mem.set_f32(me, 1.0);
    e.mem.set_f32(me.wrapping_add(STEP_5), 1.0);
    let third = engine_core::x87::x87_quiet_bits(e.mem.u32(THIRD_CONSTANT));
    e.mem.set_u32(me.wrapping_add(STEP_6), third);
    e.mem.set_u32(me.wrapping_add(STEP_7), first);
    e.mem.set_f32(me.wrapping_add(STEP_8), 1.0);
    this
}

// Typed from 00de47d0
pub fn set_scale(e: &mut Engine, this: Ptr, scale: u32) {
    const FIELD_1C: u32 = 0x1c;
    e.mem.set_u32(
        this.addr() + FIELD_1C,
        engine_core::x87::x87_quiet_bits(scale),
    );
}

// Typed from 00de8550
pub fn hk_type_info_registry_invoke_offset(e: &mut Engine, object: Ptr, finishing: u32) {
    const FIELD_8: u32 = 8;
    if (object.addr() != 0) && (finishing != 0) {
        let word = e.mem.u32(object.addr() + FIELD_8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d2_1ce0,
            crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
                e,
                crate::word_as(object.addr()),
                crate::word_as(word)
            )
        );
    }
}

// Typed from 00de8570
pub fn hk_type_info_registry_invoke_offset_2(e: &mut Engine, object: Ptr, finishing: u32) {
    const FIELD_8: u32 = 8;
    if (object.addr() != 0) && (finishing != 0) {
        let word = e.mem.u32(object.addr() + FIELD_8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d2_1ce0,
            crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
                e,
                crate::word_as(object.addr()),
                crate::word_as(word)
            )
        );
    }
}

// Typed from 00dee620
pub fn hk_geometry_processing_i_function_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FUNCTION_VTABLE: u32 = 0x010d_9fc4;
    e.mem.set_u32(this.addr(), FUNCTION_VTABLE);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00dee6c0
pub fn hk_geometry_processing_internals_nearest_feature_policy_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const NEAREST_FEATURE_POLICY_VTABLE: u32 = 0x010c_d664;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x40;
    e.mem.set_u32(this.addr(), NEAREST_FEATURE_POLICY_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![this, ARGUMENT]);
    }
    this
}

// Typed from 00dee6f0
pub fn hk_ref_ptr_update_add_reference(e: &mut Engine, this: Ptr, object: u32) {
    const STEP: u32 = 0x18;
    if object != 0 {
        e.call(0x00c9_0510, &args![object]);
    }
    let old = e.mem.u32(this.addr().wrapping_add(STEP));
    if old != 0 {
        e.call(0x00c9_05b0, &args![old]);
    }
    e.mem.set_u32(this.addr().wrapping_add(STEP), object);
}

// Typed from 00dee7d0
pub fn point_to_path_destruct(e: &mut Engine, this: Ptr) {
    const PATH: u32 = 0x18;
    const POINT_TO_PATH_VTABLE: u32 = 0x010d_a004;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let data = this.addr();
    let path = e.mem.u32(data + PATH);
    e.mem.set_u32(data, POINT_TO_PATH_VTABLE);
    if path != 0 {
        e.call(0x00c9_05b0, &args![path]);
    }
    e.mem.set_u32(data, BASE_VTABLE);
}

// Typed from 00dee840
pub fn point_to_path_is_valid(e: &mut Engine, this: Ptr, valid: u32) -> u32 {
    const PATH: u32 = 0x18;
    const ORIENTATION_TYPE: u32 = 0x20;
    let data = this.addr();
    let ok = (e.mem.u32(data + PATH) != 0) && (e.mem.u8(data + ORIENTATION_TYPE) != 0);
    e.mem.set_u8(valid, u8::from(ok));
    valid
}

// Typed from 00df25d0
pub fn update_prepare_body(e: &mut Engine, a1: u32, body: Ptr, flags: u32) {
    const STEP: u32 = 0x30;
    const STEP_2: u32 = 0x12;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_3c80,
        crate::havok::lifecycle::hkp_world_operation_util_add_constraint_to_critical_locked_island(
            e,
            crate::word_as(a1),
            crate::word_as(body)
        )
    );
    let object = e.mem.u32(body.addr().wrapping_add(STEP));
    let at = object.wrapping_add(STEP_2);
    let merged = e.mem.u8(at) | (flags.to_le_bytes()[0]);
    e.mem.set_u8(at, merged);
}

// Typed from 00df64d0
pub fn hk_type_info_initialize_offset(e: &mut Engine, object: Ptr, finishing: u32) {
    const FIELD_20: u32 = 0x20;
    const FIELD_22: u32 = 0x22;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_10: u32 = 0x10;
    let base = object.addr();
    if (base == 0) || (finishing == 0) {
        return;
    }
    e.mem.set_u16(base + FIELD_20, 0);
    e.mem.set_u16(base + FIELD_22, 0);
    e.mem.set_u32(base + FIELD_24, 0);
    e.mem.set_u32(base + FIELD_28, 0);
    e.mem.set_u32(base, 1);
    e.mem.set_u32(base + FIELD_10, 0);
}

// Typed from 00df6500
pub fn hk_type_info_initialize_offset_2(e: &mut Engine, object: Ptr, finishing: u32) {
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    const FIELD_30: u32 = 0x30;
    const FIELD_40: u32 = 0x40;
    const FIELD_42: u32 = 0x42;
    const FIELD_20: u32 = 0x20;
    const STEP: u32 = 0x14;
    const FIELD_5: u32 = 5;
    let base = object.addr();
    if (base == 0) || (finishing == 0) {
        return;
    }
    e.mem.set_u32(base + FIELD_44, 0);
    e.mem.set_u32(base + FIELD_48, 0);
    e.mem.set_u32(base + FIELD_30, 0);
    e.mem.set_u16(base + FIELD_40, 0);
    e.mem.set_u16(base + FIELD_42, 0);
    e.mem.set_u32(base + FIELD_20, 1);
    let inner = base.wrapping_add(STEP);
    e.mem.set_u8(
        inner + FIELD_5,
        (base.to_le_bytes()[0]).wrapping_sub(inner.to_le_bytes()[0]),
    );
}

// Typed from 00df6550
pub fn hk_simple_localframe_set_group(e: &mut Engine, this: Ptr, group: Ptr) {
    const FIELD_60: u32 = 0x60;
    if group.addr() != 0 {
        e.call(0x00c9_0510, &args![group]);
    }
    let old = e.mem.u32(this.addr() + FIELD_60);
    if old != 0 {
        e.call(0x00c9_05b0, &args![old]);
    }
    e.mem.set_u32(this.addr() + FIELD_60, group.addr());
}

// Typed from 00df6a30
pub fn get_step_3(e: &mut Engine, this: Ptr) -> f32 {
    const STEP: u32 = 8;
    const STEP_2: u32 = 4;
    let inner = e.mem.u32(this.addr().wrapping_add(STEP));
    engine_core::x87::x87_quiet(e.mem.f32(inner.wrapping_add(STEP_2)))
}

// Typed from 00df6a40
pub fn initialize_step_2(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const STEP: u32 = 8;
    const STEP_2: u32 = 0x14;
    let inner = e.mem.u32(this.addr().wrapping_add(STEP));
    let count = e.mem.i32(inner.wrapping_add(STEP_2));
    e.mem.set_u8(out.addr(), u8::from(count > 0));
    out
}

// Typed from 00df6af0
pub fn query_query(e: &mut Engine, this: Ptr, object: Ptr, _unused_2: u32) -> f32 {
    const STEP: u32 = 5;
    let shift = i32::from(i8::from_ne_bytes(
        e.mem.u8(object.addr().wrapping_add(STEP)).to_ne_bytes(),
    ));
    let adjusted = object
        .addr()
        .wrapping_add(u32::from_ne_bytes(shift.to_ne_bytes()));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00df_6a60, crate::havok::display_construction_helpers::support_101_a_vetted_slot_runs_the_handler_the_table_selects_scene::a_vetted_slot_runs_the_handler_the_table_selects(e,crate::word_as(this),crate::word_as(adjusted)); registers this, adjusted).f32()
}

// Typed from 00df6b10
pub fn query_query_2(e: &mut Engine, this: Ptr, object: Ptr) -> f32 {
    const STEP: u32 = 0xc;
    const STEP_2: u32 = 4;
    let slot = e.mem.u32(object.addr().wrapping_add(STEP));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00df_6a60, crate::havok::display_construction_helpers::support_101_a_vetted_slot_runs_the_handler_the_table_selects_scene::a_vetted_slot_runs_the_handler_the_table_selects(e,crate::word_as(this.addr().wrapping_sub(STEP_2)),crate::word_as(slot)); registers this.addr().wrapping_sub(STEP_2), slot)
        .f32()
}

// Typed from 00df6b30
pub fn initialize_2(e: &mut Engine, this: Ptr, out: Ptr, slot: Ptr) -> Ptr {
    const STEP: u32 = 8;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00df_6a60, crate::havok::display_construction_helpers::support_101_a_vetted_slot_runs_the_handler_the_table_selects_scene::a_vetted_slot_runs_the_handler_the_table_selects(e,crate::word_as(this.addr().wrapping_sub(STEP)),crate::word_as(slot)));
    e.mem.set_u8(out.addr(), 0);
    out
}

// Typed from 00df6dd0
pub fn destruct_6(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const VTABLE_WORD: u32 = 0x010c_cf8c;
    const FIELD_4: u32 = 4;
    const VTABLE_WORD_2: u32 = 0x010c_cfac;
    const VTABLE_WORD_3: u32 = 0x010c_3bb8;
    let base = this.addr();
    e.mem.set_u32(base + FIELD_8, VTABLE_WORD);
    e.mem.set_u32(base + FIELD_4, VTABLE_WORD_2);
    e.mem.set_u32(base, VTABLE_WORD_3);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(base))
        );
    }
    base
}

// Typed from 00df71c0
pub fn get_offset_6(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    let inner = e.mem.u32(this.addr() + FIELD_10);
    engine_core::x87::x87_quiet(e.mem.f32(inner + FIELD_4))
}

// Typed from 00df71d0
pub fn delete_four_interface_object(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const STEP: u32 = 0xc;
    const RECORD: u32 = 0x010c_cfac;
    const STEP_2: u32 = 8;
    const RECORD_2: u32 = 0x010c_cfa0;
    const STEP_3: u32 = 4;
    const RECORD_3: u32 = 0x010c_cf8c;
    const RECORD_4: u32 = 0x010c_3bb8;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x90;
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(STEP), RECORD);
    e.mem.set_u32(base.wrapping_add(STEP_2), RECORD_2);
    e.mem.set_u32(base.wrapping_add(STEP_3), RECORD_3);
    e.mem.set_u32(base, RECORD_4);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![base, ARGUMENT]);
    }
    this
}

// Typed from 00df7210
pub fn initialize_offset_3(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    let inner = e.mem.u32(this.addr() + FIELD_10);
    let count = e.mem.i32(inner + FIELD_14);
    e.mem.set_u8(out.addr(), u8::from(count > 0));
    out
}

// Typed from 00df7a90
pub fn ret_update_step(e: &mut Engine, _unused_1: u32, _unused_2: u32, job: Ptr) -> u32 {
    const STEP: u32 = 0x14;
    const LIMIT: u8 = 5;
    let kind = e.mem.u8(job.addr());
    let counter = e.mem.u32(job.addr().wrapping_add(STEP));
    if kind <= LIMIT {
        let left = e.mem.u32(counter).wrapping_sub(1);
        e.mem.set_u32(counter, left);
        if left == 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00df_7a60,
                crate::havok::components::interlocked_exchange_add_query_interlocked_exchange_add(
                    e,
                    crate::word_as(job)
                )
            );
        }
    }
    1
}

// Typed from 00df8960
pub fn delete_world_raycast_job(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RECORD: u32 = 0x0101_e594;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x1c;
    e.mem.set_u32(this.addr(), RECORD);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![this, ARGUMENT]);
    }
    this
}

// Typed from 00df9470
pub fn hk_cpu_world_ray_cast_collector_destruct(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const RECORD: u32 = 0x010c_cfac;
    const FIELD_8: u32 = 8;
    const RECORD_2: u32 = 0x010c_cfa0;
    const FIELD_4: u32 = 4;
    const RECORD_3: u32 = 0x010c_cf8c;
    const RECORD_4: u32 = 0x010c_3bb8;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x80;
    let me = this.addr();
    e.mem.set_u32(me + FIELD_C, RECORD);
    e.mem.set_u32(me + FIELD_8, RECORD_2);
    e.mem.set_u32(me + FIELD_4, RECORD_3);
    e.mem.set_u32(me, RECORD_4);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![me, ARGUMENT]);
    }
    this
}

// Typed from 00dfb040
pub fn clear_2(e: &mut Engine, this: Ptr, object: Ptr, arg: u32, out_a: Ptr, out_b: Ptr) -> u32 {
    const FIRST_LIMIT: u32 = 0x010d_bb3c;
    const SECOND_LIMIT: u32 = 0x0104_da48;
    const FIELD_4: u32 = 4;
    const FIELD_44: u32 = 0x44;
    const VALUE: u32 = 2;
    e.mem.set_u32(out_b.addr(), 0);
    e.mem.set_u32(out_a.addr(), 0);
    let first = engine_core::x87::x87_quiet_bits(e.mem.u32(FIRST_LIMIT));
    e.mem.set_u32(this.addr(), first);
    let second = engine_core::x87::x87_quiet_bits(e.mem.u32(SECOND_LIMIT));
    e.mem.set_u32(this.addr() + FIELD_4, second);
    let answer = engine_core::typed_call!(crate::havok::FAMILY, 0x00e6_3af0, crate::havok::geometry_support::plane_clip::clip_against_plane(e,crate::word_as(object),crate::word_as(arg),crate::word_as(this),crate::word_as(this.addr() + FIELD_4)); registers object, arg, this, this.addr() + FIELD_4)
        .u32();
    e.mem.set_u32(object.addr() + FIELD_44, answer);
    if answer == 1 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e2_d0d0, crate::havok::mesh_support::face_planes::walk_links_neighbours_that_are_in_state_two(e,crate::word_as(this),crate::word_as(object),crate::word_as(arg),crate::word_as(out_a),crate::word_as(out_b)); registers this, object, arg, out_a, out_b)
            .u32()
    } else {
        VALUE
    }
}

// Typed from 00dfb570
pub fn hka_wavelet_compressed_animation_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    flag: u32,
) {
    const RECORD: u32 = 0x010d_dc5c;
    if object.is_null() {
        return;
    }
    e.mem.set_u32(object.addr(), RECORD);
    if flag != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x00e2_fc10,
            super::animation_tracks::swap_spline_endian(e, object)
        );
    }
}

// Typed from 00dfb6d0
pub fn hka_animation_get_extracted_motion_reference_frame(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    out: u32,
) -> u32 {
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0xc;
    let frame = e.mem.u32(this.addr() + FIELD_18);
    e.vcall(frame, SLOT, &args![engine_core::x87::x87_quiet(time), out])
        .u32()
}

// Typed from 00dfb6f0
pub fn hkawaveletcompressedanimationclass_get_offset(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    delta: f32,
    third: u32,
    fourth: u32,
) -> u32 {
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0x10;
    let frame = e.mem.u32(this.addr() + FIELD_18);
    e.vcall(
        frame,
        SLOT,
        &args![
            engine_core::x87::x87_quiet(time),
            engine_core::x87::x87_quiet(delta),
            third,
            fourth
        ],
    )
    .u32()
}

// Typed from 00dfb8b0
pub fn hk_type_info_destruct(e: &mut Engine, object: Ptr, finishing: u32) {
    const RECORD: u32 = 0x010d_e0ec;
    if object.addr() == 0 {
        return;
    }
    e.mem.set_u32(object.addr(), RECORD);
    if finishing != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e3_1900,
            crate::havok::mesh_support::flagged_entries::does_nothing_without_a_flag_or_entries(
                e,
                crate::word_as(object.addr())
            )
        );
    }
}

// Typed from 00dfb9d0
pub fn update(e: &mut Engine, slot: Ptr) {
    let held = e.mem.u32(slot.addr());
    if held != 0 {
        e.call(0x00c9_05b0, &args![held]);
    }
    e.mem.set_u32(slot.addr(), 0);
}

// Typed from 00dfbac0
pub fn update_step_2(e: &mut Engine, array: Ptr) {
    const STEP: u32 = 0x10;
    const STEP_2: u32 = 8;
    const STEP_3: u32 = 4;
    const MASK: u32 = 0x3fff_ffff;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    let me = array.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router.wrapping_add(STEP));
    let capacity = e.mem.u32(me.wrapping_add(STEP_2));
    e.mem.set_u32(me.wrapping_add(STEP_3), 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(me);
        let masked = capacity & MASK;
        e.vcall(allocator, SLOT, &args![data, masked.wrapping_add(masked)]);
    }
    e.mem.set_u32(me.wrapping_add(STEP_2), RECORD);
    e.mem.set_u32(me, 0);
}

// Typed from 00dfbb50
pub fn hka_delta_compressed_animation_destruct(e: &mut Engine, object: Ptr, flag: u32) {
    const RECORD: u32 = 0x010d_e90c;
    if object.is_null() {
        return;
    }
    e.mem.set_u32(object.addr(), RECORD);
    if flag != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x00e3_5050,
            super::animation_tracks::swap_animation_endian(e, object)
        );
    }
}

// Typed from 00dfbcf0
pub fn hk_type_info_install_table(e: &mut Engine, object: Ptr, finishing: u32) {
    const RECORD: u32 = 0x010d_ec04;
    const FIELD_9: u32 = 9;
    const RECORD_2: u32 = 0x010d_ec3c;
    const FIELD_24: u32 = 0x24;
    const RECORD_3: u32 = 0x010c_925c;
    const FIELD_1C: u32 = 0x1c;
    const RECORD_4: u32 = 0x010d_ebf4;
    const RECORD_5: u32 = 0x010d_ebe4;
    const VALUE: u8 = 2;
    let base = object.addr();
    if base == 0 {
        return;
    }
    e.mem.set_u32(base, RECORD);
    if finishing != 0 {
        e.mem.set_u8(base + FIELD_9, 0);
    }
    e.mem.set_u32(base, RECORD_2);
    e.mem.set_u32(base + FIELD_24, RECORD_3);
    e.mem.set_u32(base + FIELD_1C, RECORD_4);
    e.mem.set_u32(base + FIELD_24, RECORD_5);
    if finishing != 0 {
        e.mem.set_u8(base + FIELD_9, VALUE);
    }
}

// Typed from 00dfbdf0
pub fn hk_string_ptr_destruct(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x010d_f34c;
    if object.addr() != 0 {
        e.mem.set_u32(object.addr(), RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_14),
                crate::word_as(extra)
            )
        );
        e.mem.set_u32(object.addr(), RECORD_2);
    }
}

// Typed from 00dfc080
pub fn hkp_vehicle_default_brake_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 0xc;
    const RECORD: u32 = 0x8000_0000;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    const SLOT_2: u32 = 8;
    let array = this.addr() + FIELD_8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(array + FIELD_8);
    e.mem.set_u32(array + FIELD_4, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK).wrapping_mul(STRIDE)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, RECORD);
    e.mem.set_u32(this.addr(), BASE_OBJECT_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let size = u32::from(e.mem.u16(this.addr() + FIELD_4));
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT_2, &args![this, size]);
    }
    this
}

// Typed from 00dfc2c0
pub fn hkp_tyremarks_wheel_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RECORD: u32 = 0x010e_00cc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const MASK: u32 = 0x3fff_ffff;
    const SHIFT: u32 = 5;
    const SLOT: u32 = 0x10;
    const RECORD_2: u32 = 0x8000_0000;
    const RECORD_3: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    let object = this.addr();
    e.mem.set_u32(object, RECORD);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    e.mem.set_u32(object + FIELD_14, 0);
    let capacity = e.mem.u32(object + FIELD_18);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(object + FIELD_10);
        let bytes = (capacity & MASK) << SHIFT;
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(object + FIELD_10, 0);
    e.mem.set_u32(object + FIELD_18, RECORD_2);
    e.mem.set_u32(object, RECORD_3);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let size = u32::from(e.mem.u16(object + FIELD_4));
        e.vcall(allocator, SLOT_2, &args![this, size]);
    }
    this
}

// Typed from 00dfc970
pub fn destruct_7(e: &mut Engine, object: Ptr, mode: u32) {
    const RECORD: u32 = 0x010d_0af4;
    const FIELD_9A: u32 = 0x9a;
    const MASK: u32 = 0xffff_ff00;
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, RECORD);
        if (mode != 0) && (e.mem.u8(base + FIELD_9A) != 0) {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_f270, crate::havok::ragdoll::ragdoll_limits_set_cone_flag(e, crate::word_as(object), crate::word_as((base & MASK) | 1)); words object, (base & MASK) | 1);
        }
    }
}

// Typed from 00dfca00
pub fn destruct_8(e: &mut Engine, object: Ptr, mode: u32) {
    const RECORD: u32 = 0x010c_b71c;
    const FIELD_116: u32 = 0x116;
    const MASK: u32 = 0xffff_ff00;
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, RECORD);
        if (mode != 0) && (e.mem.u8(base + FIELD_116) != 0) {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_ea00, crate::havok::ragdoll::ragdoll_set_flag_byte(e, crate::word_as(object), crate::word_as((base & MASK) | 1)); words object, (base & MASK) | 1);
        }
    }
}

// Typed from 00dfcf60
pub fn construct_7(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
    const RECORD: u32 = 0x0103_05a8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const RECORD_2: u32 = 0x010c_6fb0;
    const RECORD_3: u32 = 0x010c_c364;
    const RECORD_4: u32 = 0x010c_c344;
    const VALUE: u32 = 7;
    const FIELD_15: u32 = 0x15;
    const VALUE_2: u8 = 3;
    const RECORD_5: u32 = 0x010e_2144;
    const RECORD_6: u32 = 0x010e_2124;
    const VALUE_3: u32 = 0x17;
    const VALUE_4: u8 = 4;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_C, 0);
    }
    e.mem.set_u32(base + FIELD_10, RECORD_2);
    e.mem.set_u32(base, RECORD_3);
    e.mem.set_u32(base + FIELD_10, RECORD_4);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_C, VALUE);
        e.mem.set_u8(base + FIELD_15, VALUE_2);
    }
    e.mem.set_u32(base, RECORD_5);
    e.mem.set_u32(base + FIELD_10, RECORD_6);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_C, VALUE_3);
        e.mem.set_u8(base + FIELD_15, VALUE_4);
    }
    this
}

// Typed from 00dfd0f0
pub fn construct_8(e: &mut Engine, object: Ptr, mode: u32) {
    const RECORD: u32 = 0x0103_05a8;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010e_222c;
    const VALUE: u32 = 0x18;
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, RECORD);
        if mode != 0 {
            e.mem.set_u32(base + FIELD_C, 0);
        }
        e.mem.set_u32(base, RECORD_2);
        e.mem.set_u32(base + FIELD_C, VALUE);
    }
}

// Typed from 00dfd130
pub fn hkp_multi_ray_shape_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const RAYS: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const DONT_DEALLOCATE_FLAG: u32 = 0x8000_0000;
    const SLOT: u32 = 0x10;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const SHIFT: u32 = 5;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const SLOT_2: u32 = 8;
    let me = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32((me + RAYS) + FIELD_8);
    e.mem.set_u32((me + RAYS) + FIELD_4, 0);
    if (capacity & DONT_DEALLOCATE_FLAG) == 0 {
        let data = e.mem.u32(me + RAYS);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & CAPACITY_MASK) << SHIFT],
        );
    }
    e.mem.set_u32(me + RAYS, 0);
    e.mem.set_u32((me + RAYS) + FIELD_8, DONT_DEALLOCATE_FLAG);
    e.mem.set_u32(me, BASE_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let size = u32::from(e.mem.u16(me + FIELD_4));
        e.vcall(allocator, SLOT_2, &args![me, size]);
    }
    this
}

// Typed from 00dfd7d0
pub fn hk_string_ptr_destruct_2(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010e_311c;
    const FIELD_14: u32 = 0x14;
    const FIELD_40: u32 = 0x40;
    if object.addr() != 0 {
        e.mem.set_u32(object.addr(), RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_14),
                crate::word_as(extra)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_40),
                crate::word_as(extra)
            )
        );
    }
}

// Typed from 00dfd970
pub fn hk_type_info_release(e: &mut Engine, object: Ptr) {
    let referenced = e.mem.u32(object.addr());
    if referenced != 0 {
        e.call(0x00c9_05b0, &args![referenced]);
    }
    e.mem.set_u32(object.addr(), 0);
}

// Typed from 00dfdd90
pub fn hkx_attribute_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    const FIELD_4: u32 = 4;
    let base = object.addr();
    let held = e.mem.u32(base + FIELD_4);
    if held != 0 {
        e.call(0x00c9_05b0, &args![held]);
    }
    e.mem.set_u32(base + FIELD_4, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(object))
    );
}

// Typed from 00dfe5b0
pub fn hk_string_ptr_destruct_3(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010e_587c;
    const FIELD_8: u32 = 8;
    const FIELD_54: u32 = 0x54;
    if object.addr() != 0 {
        e.mem.set_u32(object.addr(), RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_8),
                crate::word_as(extra)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_54),
                crate::word_as(extra)
            )
        );
    }
}

// Typed from 00dfeac0
pub fn install_table_2(e: &mut Engine, object: Ptr, extra: u32) -> u32 {
    const RECORD: u32 = 0x010d_ec04;
    const STEP: u32 = 9;
    const RECORD_2: u32 = 0x010e_5ae4;
    const STEP_2: u32 = 0x1c;
    const RECORD_3: u32 = 0x010c_925c;
    const STEP_3: u32 = 0x14;
    const RECORD_4: u32 = 0x010d_ebf4;
    const RECORD_5: u32 = 0x010d_ebe4;
    let base = object.addr();
    if base == 0 {
        return 0;
    }
    e.mem.set_u32(base, RECORD);
    if extra != 0 {
        e.mem.set_u8(base.wrapping_add(STEP), 0);
    }
    e.mem.set_u32(base, RECORD_2);
    e.mem.set_u32(base.wrapping_add(STEP_2), RECORD_3);
    e.mem.set_u32(base.wrapping_add(STEP_3), RECORD_4);
    e.mem.set_u32(base.wrapping_add(STEP_2), RECORD_5);
    if extra != 0 {
        e.mem.set_u8(base.wrapping_add(STEP), 1);
    }
    base
}

// Typed from 00dfee20
pub fn hkp_vehicle_default_steering_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const RECORD: u32 = 0x8000_0000;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    const SLOT_2: u32 = 8;
    let array = this.addr() + FIELD_10;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(array + FIELD_8);
    e.mem.set_u32(array + FIELD_4, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK).wrapping_mul(1)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_8, RECORD);
    e.mem.set_u32(this.addr(), BASE_OBJECT_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let size = u32::from(e.mem.u16(this.addr() + FIELD_4));
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT_2, &args![this, size]);
    }
    this
}

// Typed from 00dfef20
pub fn hk_type_info_install_table_2(e: &mut Engine, object: Ptr, _unused_1: u32) {
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x010c_925c;
    const RECORD_2: u32 = 0x010d_ebf4;
    const RECORD_3: u32 = 0x010d_ebe4;
    if object.addr() != 0 {
        e.mem.set_u32(object.addr() + FIELD_8, RECORD);
        e.mem.set_u32(object.addr(), RECORD_2);
        e.mem.set_u32(object.addr() + FIELD_8, RECORD_3);
    }
}

// Typed from 00dfef50
pub fn hk_string_ptr_destruct_4(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x010d_08f4;
    if object.addr() != 0 {
        e.mem.set_u32(object.addr(), RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_14),
                crate::word_as(extra)
            )
        );
        e.mem.set_u32(object.addr(), RECORD_2);
    }
}

// Typed from 00dff0f0
pub fn hk_string_ptr_destruct_5(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x010e_6834;
    if object.addr() != 0 {
        e.mem.set_u32(object.addr(), RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_14),
                crate::word_as(extra)
            )
        );
        e.mem.set_u32(object.addr(), RECORD_2);
    }
}

// Typed from 00dff1f0
pub fn hk_string_ptr_destruct_6(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010c_ce28;
    const FIELD_38: u32 = 0x38;
    const RECORD_2: u32 = 0x010d_07f4;
    if object.addr() != 0 {
        e.mem.set_u32(object.addr(), RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_38),
                crate::word_as(extra)
            )
        );
        e.mem.set_u32(object.addr(), RECORD_2);
    }
}

// Typed from 00dff270
pub fn hk_array_destruct(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x010c_8e94;
    const FIELD_54: u32 = 0x54;
    const FIELD_58: u32 = 0x58;
    const FIELD_5C: u32 = 0x5c;
    const RECORD_3: u32 = 0x8000_0000;
    if object.addr() != 0 {
        let base = object.addr();
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(base + FIELD_14),
                crate::word_as(extra)
            )
        );
        e.mem.set_u32(base, RECORD_2);
        e.mem.set_u32(base + FIELD_54, 0);
        e.mem.set_u32(base + FIELD_58, 0);
        e.mem.set_u32(base + FIELD_5C, RECORD_3);
    }
}

// Typed from 00dff340
pub fn hk_string_ptr_destruct_7(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x010d_0944;
    if object.addr() != 0 {
        e.mem.set_u32(object.addr(), RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_14),
                crate::word_as(extra)
            )
        );
        e.mem.set_u32(object.addr(), RECORD_2);
    }
}

// Typed from 00dff3e0
pub fn hk_type_info_registry_install_table(e: &mut Engine, object: Ptr, _unused_1: u32) {
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x010c_3b80;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010c_3b98;
    const FIELD_10: u32 = 0x10;
    const RECORD_3: u32 = 0x010c_3bac;
    const FIELD_14: u32 = 0x14;
    const RECORD_4: u32 = 0x010c_3b8c;
    const RECORD_5: u32 = 0x010e_6dec;
    const RECORD_6: u32 = 0x010e_6de0;
    const RECORD_7: u32 = 0x010e_6dcc;
    const RECORD_8: u32 = 0x010e_6dc0;
    const RECORD_9: u32 = 0x010e_6db4;
    let me = object.addr();
    if me != 0 {
        e.mem.set_u32(me + FIELD_8, RECORD);
        e.mem.set_u32(me + FIELD_C, RECORD_2);
        e.mem.set_u32(me + FIELD_10, RECORD_3);
        e.mem.set_u32(me + FIELD_14, RECORD_4);
        e.mem.set_u32(me, RECORD_5);
        e.mem.set_u32(me + FIELD_8, RECORD_6);
        e.mem.set_u32(me + FIELD_C, RECORD_7);
        e.mem.set_u32(me + FIELD_10, RECORD_8);
        e.mem.set_u32(me + FIELD_14, RECORD_9);
    }
}

// Typed from 00dff470
pub fn delete_six_interface_object(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const STEP: u32 = 0x14;
    const RECORD: u32 = 0x010c_3b8c;
    const STEP_2: u32 = 0x10;
    const RECORD_2: u32 = 0x010c_3bac;
    const STEP_3: u32 = 0xc;
    const RECORD_3: u32 = 0x010c_3b98;
    const STEP_4: u32 = 8;
    const RECORD_4: u32 = 0x010c_3b80;
    const RECORD_5: u32 = 0x0102_e388;
    const STEP_5: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(STEP), RECORD);
    e.mem.set_u32(base.wrapping_add(STEP_2), RECORD_2);
    e.mem.set_u32(base.wrapping_add(STEP_3), RECORD_3);
    e.mem.set_u32(base.wrapping_add(STEP_4), RECORD_4);
    e.mem.set_u32(base, RECORD_5);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let size = u32::from(e.mem.u16(base.wrapping_add(STEP_5)));
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![base, size]);
    }
    this
}

// Typed from 00dff9b0
pub fn hk_string_ptr_destruct_8(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x010d_0994;
    if object.addr() != 0 {
        e.mem.set_u32(object.addr(), RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_14),
                crate::word_as(extra)
            )
        );
        e.mem.set_u32(object.addr(), RECORD_2);
    }
}

// Typed from 00dffbe0
pub fn hk_string_ptr_destruct_9(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x010d_09f4;
    if object.addr() != 0 {
        e.mem.set_u32(object.addr(), RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_14),
                crate::word_as(extra)
            )
        );
        e.mem.set_u32(object.addr(), RECORD_2);
    }
}

// Typed from 00dfff20
pub fn hkp_point_to_path_constraint_data_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    flag: u32,
) {
    const RECORD: u32 = 0x010d_a004;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    if object.is_null() {
        return;
    }
    e.mem.set_u32(object.addr(), RECORD);
    if flag != 0 {
        let member = object.addr() + FIELD_C;
        let word = e.mem.u32(member + FIELD_8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d2_1ce0,
            crate::havok::lifecycle::hkp_bridge_constraint_atom_init(
                e,
                crate::word_as(member),
                crate::word_as(word)
            )
        );
    }
}

// Typed from 00e001c0
pub fn hk_string_ptr_destruct_10(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010c_c2fc;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x010d_79c4;
    if object.addr() != 0 {
        e.mem.set_u32(object.addr(), RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_14),
                crate::word_as(extra)
            )
        );
        e.mem.set_u32(object.addr(), RECORD_2);
    }
}

// Typed from 00e00240
pub fn hk_string_ptr_destruct_11(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010c_c040;
    const FIELD_26: u32 = 0x26;
    const VALUE: u16 = 0x8000;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_34: u32 = 0x34;
    const RECORD_2: u32 = 0xffff_fff0;
    const RECORD_3: u32 = 0x010d_79e8;
    if object.addr() != 0 {
        let base = object.addr();
        e.mem.set_u32(base, RECORD);
        e.mem.set_u16(base + FIELD_26, VALUE);
        e.mem.set_u32(base + FIELD_20, 0);
        e.mem.set_u16(base + FIELD_24, 0);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(base + FIELD_28),
                crate::word_as(extra)
            )
        );
        e.mem.set_u32(base + FIELD_34, RECORD_2);
        e.mem.set_u32(base, RECORD_3);
    }
}

// Typed from 00e00570
pub fn construct_9(e: &mut Engine, object: Ptr, mode: u32) {
    const RECORD: u32 = 0x0103_05a8;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010c_749c;
    const VALUE: u32 = 3;
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, RECORD);
        if mode != 0 {
            e.mem.set_u32(base + FIELD_C, 0);
        }
        e.mem.set_u32(base, RECORD_2);
        e.mem.set_u32(base + FIELD_C, VALUE);
    }
}

// Typed from 00e00610
pub fn construct_10(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
    const RECORD: u32 = 0x0103_05a8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const RECORD_2: u32 = 0x010c_6fb0;
    const RECORD_3: u32 = 0x010c_c364;
    const RECORD_4: u32 = 0x010c_c344;
    const VALUE: u32 = 7;
    const FIELD_15: u32 = 0x15;
    const VALUE_2: u8 = 3;
    const RECORD_5: u32 = 0x010c_e390;
    const RECORD_6: u32 = 0x010c_e370;
    const VALUE_3: u8 = 2;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_C, 0);
    }
    e.mem.set_u32(base + FIELD_10, RECORD_2);
    e.mem.set_u32(base, RECORD_3);
    e.mem.set_u32(base + FIELD_10, RECORD_4);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_C, VALUE);
        e.mem.set_u8(base + FIELD_15, VALUE_2);
    }
    e.mem.set_u32(base, RECORD_5);
    e.mem.set_u32(base + FIELD_10, RECORD_6);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_C, VALUE);
        e.mem.set_u8(base + FIELD_15, VALUE_3);
    }
    this
}

// Typed from 00e006d0
pub fn construct_11(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
    const RECORD: u32 = 0x0103_05a8;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010c_e3c8;
    const VALUE: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const VALUE_2: u8 = 2;
    const RECORD_3: u32 = 0x010c_e404;
    const FIELD_14: u32 = 0x14;
    const RECORD_4: u32 = 0x010c_6fd0;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_C, 0);
    }
    e.mem.set_u32(base, RECORD_2);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_C, VALUE);
        e.mem.set_u8(base + FIELD_10, VALUE_2);
    }
    e.mem.set_u32(base, RECORD_3);
    e.mem.set_u32(base + FIELD_14, RECORD_4);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_C, VALUE);
        e.mem.set_u8(base + FIELD_10, 1);
    }
    this
}

// Typed from 00e00740
pub fn construct_12(e: &mut Engine, object: Ptr, mode: u32) {
    const RECORD: u32 = 0x0103_05a8;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010c_c41c;
    const FIELD_10: u32 = 0x10;
    const RECORD_3: u32 = 0x010c_6fd0;
    const VALUE: u32 = 0xf;
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, RECORD);
        if mode != 0 {
            e.mem.set_u32(base + FIELD_C, 0);
        }
        e.mem.set_u32(base, RECORD_2);
        e.mem.set_u32(base + FIELD_10, RECORD_3);
        e.mem.set_u32(base + FIELD_C, VALUE);
    }
}

// Typed from 00e007b0
pub fn construct_13(e: &mut Engine, object: Ptr, mode: u32) {
    const RECORD: u32 = 0x0103_05a8;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010c_b5ac;
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, RECORD);
        if mode != 0 {
            e.mem.set_u32(base + FIELD_C, 0);
        }
        e.mem.set_u32(base, RECORD_2);
        e.mem.set_u32(base + FIELD_C, 1);
    }
}

// Typed from 00e00950
pub fn hkp_remove_terminals_mopp_modifier_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _unused_1: u32,
) {
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x010e_8894;
    const RECORD_2: u32 = 0x010e_88b4;
    const RECORD_3: u32 = 0x010e_88a4;
    if !object.is_null() {
        let base = object.addr();
        e.mem.set_u32(base + FIELD_8, RECORD);
        e.mem.set_u32(base, RECORD_2);
        e.mem.set_u32(base + FIELD_8, RECORD_3);
    }
}

// Typed from 00e009e0
pub fn hkp_plane_shape_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    const RECORD: u32 = 0x0103_05a8;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010d_0e18;
    const VALUE: u32 = 0x1c;
    if object.is_null() {
        return;
    }
    let base = object.addr();
    e.mem.set_u32(base, RECORD);
    if flag != 0 {
        e.mem.set_u32(base + FIELD_C, 0);
    }
    e.mem.set_u32(base, RECORD_2);
    e.mem.set_u32(base + FIELD_C, VALUE);
}

// Typed from 00e00a80
pub fn construct_14(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x010c_3b80;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010c_3b98;
    const FIELD_10: u32 = 0x10;
    const RECORD_3: u32 = 0x010c_3bac;
    const FIELD_14: u32 = 0x14;
    const RECORD_4: u32 = 0x010c_3b8c;
    const RECORD_5: u32 = 0x010c_646c;
    const RECORD_6: u32 = 0x010c_6460;
    const RECORD_7: u32 = 0x010c_644c;
    const RECORD_8: u32 = 0x010c_6440;
    const RECORD_9: u32 = 0x010c_6434;
    const FIELD_20: u32 = 0x20;
    let base = this.addr();
    e.mem.set_u32(base + FIELD_8, RECORD);
    e.mem.set_u32(base + FIELD_C, RECORD_2);
    e.mem.set_u32(base + FIELD_10, RECORD_3);
    e.mem.set_u32(base + FIELD_14, RECORD_4);
    e.mem.set_u32(base, RECORD_5);
    e.mem.set_u32(base + FIELD_8, RECORD_6);
    e.mem.set_u32(base + FIELD_C, RECORD_7);
    e.mem.set_u32(base + FIELD_10, RECORD_8);
    e.mem.set_u32(base + FIELD_14, RECORD_9);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_20, 1);
    }
    this
}

// Typed from 00e00b00
pub fn hkp_multi_sphere_shape_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    const RECORD: u32 = 0x0103_05a8;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010c_e4bc;
    const VALUE: u32 = 0x15;
    if object.is_null() {
        return;
    }
    let base = object.addr();
    e.mem.set_u32(base, RECORD);
    if flag != 0 {
        e.mem.set_u32(base + FIELD_C, 0);
    }
    e.mem.set_u32(base, RECORD_2);
    e.mem.set_u32(base + FIELD_C, VALUE);
}

// Typed from 00e00ba0
pub fn construct_15(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x010c_3b80;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010c_3b98;
    const FIELD_10: u32 = 0x10;
    const RECORD_3: u32 = 0x010c_3bac;
    const FIELD_14: u32 = 0x14;
    const RECORD_4: u32 = 0x010c_3b8c;
    const RECORD_5: u32 = 0x010e_8a6c;
    const RECORD_6: u32 = 0x010e_8a60;
    const RECORD_7: u32 = 0x010e_8a4c;
    const RECORD_8: u32 = 0x010e_8a40;
    const RECORD_9: u32 = 0x010e_8a34;
    const FIELD_20: u32 = 0x20;
    const VALUE: u32 = 2;
    let base = this.addr();
    e.mem.set_u32(base + FIELD_8, RECORD);
    e.mem.set_u32(base + FIELD_C, RECORD_2);
    e.mem.set_u32(base + FIELD_10, RECORD_3);
    e.mem.set_u32(base + FIELD_14, RECORD_4);
    e.mem.set_u32(base, RECORD_5);
    e.mem.set_u32(base + FIELD_8, RECORD_6);
    e.mem.set_u32(base + FIELD_C, RECORD_7);
    e.mem.set_u32(base + FIELD_10, RECORD_8);
    e.mem.set_u32(base + FIELD_14, RECORD_9);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_20, VALUE);
    }
    this
}

// Typed from 00e00c90
pub fn destruct_9(e: &mut Engine, object: Ptr, mode: u32) {
    const RECORD: u32 = 0x010e_8ab0;
    const FIELD_10: u32 = 0x10;
    const RECORD_2: u32 = 0x010e_8a90;
    const FIELD_C: u32 = 0xc;
    const VALUE: u32 = 0x17;
    if object.addr() != 0 {
        let base = object.addr();
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_d380, crate::havok::object_dispatch_helpers::support_98_the_destructor_chain_ends_with_the_mesh_vtables_dispatch::the_destructor_chain_ends_with_the_mesh_vtables(e,crate::word_as(object),crate::word_as(mode)));
        e.mem.set_u32(base, RECORD);
        e.mem.set_u32(base + FIELD_10, RECORD_2);
        if mode != 0 {
            e.mem.set_u32(base + FIELD_C, VALUE);
        }
    }
}

// Typed from 00e00e90
pub fn hkp_shape_construct(e: &mut Engine, object: Ptr, flag: u32) {
    const RECORD: u32 = 0x0103_05a8;
    const STEP: u32 = 0xc;
    const STEP_2: u32 = 0x14;
    const RECORD_2: u32 = 0x010c_6fd0;
    const RECORD_3: u32 = 0x010d_0e5c;
    const VALUE: u32 = 0xb;
    if object.is_null() {
        return;
    }
    let me = object.addr();
    e.mem.set_u32(me, RECORD);
    if flag != 0 {
        e.mem.set_u32(me.wrapping_add(STEP), 0);
    }
    e.mem.set_u32(me.wrapping_add(STEP_2), RECORD_2);
    e.mem.set_u32(me, RECORD_3);
    e.mem.set_u32(me.wrapping_add(STEP), VALUE);
}

// Typed from 00e00f00
pub fn hkp_shape_construct_2(e: &mut Engine, object: Ptr, flag: u32) {
    const RECORD: u32 = 0x0103_05a8;
    const STEP: u32 = 0xc;
    const STEP_2: u32 = 0x14;
    const RECORD_2: u32 = 0x010c_6fd0;
    const RECORD_3: u32 = 0x010d_102c;
    const VALUE: u32 = 0xc;
    if object.is_null() {
        return;
    }
    let me = object.addr();
    e.mem.set_u32(me, RECORD);
    if flag != 0 {
        e.mem.set_u32(me.wrapping_add(STEP), 0);
    }
    e.mem.set_u32(me.wrapping_add(STEP_2), RECORD_2);
    e.mem.set_u32(me, RECORD_3);
    e.mem.set_u32(me.wrapping_add(STEP), VALUE);
}

// Typed from 00e00fb0
pub fn construct_16(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
    const RECORD: u32 = 0x0103_05a8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const RECORD_2: u32 = 0x010c_6fb0;
    const RECORD_3: u32 = 0x010c_c364;
    const RECORD_4: u32 = 0x010c_c344;
    const VALUE: u32 = 7;
    const FIELD_15: u32 = 0x15;
    const VALUE_2: u8 = 3;
    const RECORD_5: u32 = 0x010e_8e94;
    const RECORD_6: u32 = 0x010e_8e74;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_C, 0);
    }
    e.mem.set_u32(base + FIELD_10, RECORD_2);
    e.mem.set_u32(base, RECORD_3);
    e.mem.set_u32(base + FIELD_10, RECORD_4);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_C, VALUE);
        e.mem.set_u8(base + FIELD_15, VALUE_2);
    }
    e.mem.set_u32(base, RECORD_5);
    e.mem.set_u32(base + FIELD_10, RECORD_6);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_C, VALUE);
    }
    this
}

// Typed from 00e01070
pub fn hkp_shape_construct_3(e: &mut Engine, object: Ptr, flag: u32) {
    const RECORD: u32 = 0x0103_05a8;
    const STEP: u32 = 0xc;
    const STEP_2: u32 = 0x14;
    const RECORD_2: u32 = 0x010c_6fb0;
    const RECORD_3: u32 = 0x010d_10c4;
    const RECORD_4: u32 = 0x010d_10a4;
    const VALUE: u32 = 0x16;
    if object.is_null() {
        return;
    }
    let me = object.addr();
    e.mem.set_u32(me, RECORD);
    if flag != 0 {
        e.mem.set_u32(me.wrapping_add(STEP), 0);
    }
    e.mem.set_u32(me.wrapping_add(STEP_2), RECORD_2);
    e.mem.set_u32(me, RECORD_3);
    e.mem.set_u32(me.wrapping_add(STEP_2), RECORD_4);
    e.mem.set_u32(me.wrapping_add(STEP), VALUE);
}

// Typed from 00e010e0
pub fn hkp_shape_construct_4(e: &mut Engine, object: Ptr, flag: u32) {
    const RECORD: u32 = 0x0103_05a8;
    const STEP: u32 = 0xc;
    const VALUE: u32 = 0x19;
    const RECORD_2: u32 = 0x010c_e31c;
    const VALUE_2: u32 = 0xd;
    const RECORD_3: u32 = 0x010e_901c;
    const STEP_2: u32 = 0x1d;
    if object.is_null() {
        return;
    }
    let me = object.addr();
    e.mem.set_u32(me, RECORD);
    if flag != 0 {
        e.mem.set_u32(me.wrapping_add(STEP), 0);
    }
    e.mem.set_u32(me.wrapping_add(STEP), VALUE);
    e.mem.set_u32(me, RECORD_2);
    if flag != 0 {
        e.mem.set_u32(me.wrapping_add(STEP), VALUE_2);
    }
    e.mem.set_u32(me, RECORD_3);
    if flag != 0 {
        e.mem.set_u8(me.wrapping_add(STEP_2), 1);
    }
}

// Typed from 00e01180
pub fn hkp_compressed_sampled_height_field_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const FIELD_68: u32 = 0x68;
    const FIELD_64: u32 = 0x64;
    const FIELD_60: u32 = 0x60;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 2;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    let base = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(base + FIELD_68);
    e.mem.set_u32(base + FIELD_64, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(base + FIELD_60);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK).wrapping_mul(STRIDE)],
        );
    }
    e.mem.set_u32(base + FIELD_60, 0);
    e.mem.set_u32(base + FIELD_68, RECORD);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_4660,
        crate::havok::fields::install_vtable_5(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let size = u32::from(e.mem.u16(base + FIELD_4));
        e.vcall(allocator, SLOT_2, &args![this, size]);
    }
    this
}

// Typed from 00e01250
pub fn construct_17(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x010c_3b80;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010c_3b98;
    const FIELD_10: u32 = 0x10;
    const RECORD_3: u32 = 0x010c_3bac;
    const FIELD_14: u32 = 0x14;
    const RECORD_4: u32 = 0x010c_3b8c;
    const RECORD_5: u32 = 0x010e_90e8;
    const RECORD_6: u32 = 0x010e_90dc;
    const RECORD_7: u32 = 0x010e_90c8;
    const RECORD_8: u32 = 0x010e_90bc;
    const RECORD_9: u32 = 0x010e_90b0;
    const FIELD_20: u32 = 0x20;
    const VALUE: u32 = 3;
    let base = this.addr();
    e.mem.set_u32(base + FIELD_8, RECORD);
    e.mem.set_u32(base + FIELD_C, RECORD_2);
    e.mem.set_u32(base + FIELD_10, RECORD_3);
    e.mem.set_u32(base + FIELD_14, RECORD_4);
    e.mem.set_u32(base, RECORD_5);
    e.mem.set_u32(base + FIELD_8, RECORD_6);
    e.mem.set_u32(base + FIELD_C, RECORD_7);
    e.mem.set_u32(base + FIELD_10, RECORD_8);
    e.mem.set_u32(base + FIELD_14, RECORD_9);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_20, VALUE);
    }
    this
}

// Typed from 00e01340
pub fn construct_18(e: &mut Engine, object: Ptr, mode: u32) {
    const RECORD: u32 = 0x0103_05a8;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010c_e25c;
    const VALUE: u32 = 5;
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, RECORD);
        if mode != 0 {
            e.mem.set_u32(base + FIELD_C, 0);
        }
        e.mem.set_u32(base, RECORD_2);
        e.mem.set_u32(base + FIELD_C, VALUE);
    }
}

// Typed from 00e013a0
pub fn construct_19(e: &mut Engine, object: Ptr, mode: u32) {
    const RECORD: u32 = 0x0103_05a8;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010c_6ff8;
    const FIELD_14: u32 = 0x14;
    const RECORD_3: u32 = 0x010c_6fd0;
    const VALUE: u32 = 0x1b;
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, RECORD);
        if mode != 0 {
            e.mem.set_u32(base + FIELD_C, 0);
        }
        e.mem.set_u32(base, RECORD_2);
        e.mem.set_u32(base + FIELD_14, RECORD_3);
        e.mem.set_u32(base + FIELD_C, VALUE);
    }
}

// Typed from 00e01410
pub fn construct_20(e: &mut Engine, object: Ptr, mode: u32) {
    const RECORD: u32 = 0x0103_05a8;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x010c_70b4;
    const VALUE: u32 = 4;
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, RECORD);
        if mode != 0 {
            e.mem.set_u32(base + FIELD_C, 0);
        }
        e.mem.set_u32(base, RECORD_2);
        e.mem.set_u32(base + FIELD_C, VALUE);
    }
}

// Typed from 00e01470
pub fn hk_string_ptr_destruct_12(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010e_929c;
    const FIELD_2C: u32 = 0x2c;
    let base = object.addr();
    if base != 0 {
        e.mem.set_u32(base, RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(base + FIELD_2C),
                crate::word_as(extra)
            )
        );
    }
}

// Typed from 00e016e0
pub fn hk_string_ptr_destruct_13(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010e_9544;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    if object.addr() != 0 {
        e.mem.set_u32(object.addr(), RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_18),
                crate::word_as(extra)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_1C),
                crate::word_as(extra)
            )
        );
    }
}

// Typed from 00e01750
pub fn hkx_texture_inplace_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_18: u32 = 0x18;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const RECORD: u32 = 0x8000_0000;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(base + FIELD_1C))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(base + FIELD_18))
    );
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(base + FIELD_14);
    e.mem.set_u32(base + FIELD_10, 0);
    if i32::from_ne_bytes(capacity.to_ne_bytes()) >= 0 {
        let data = e.mem.u32(base + FIELD_C);
        e.vcall(allocator, SLOT, &args![data, capacity & MASK]);
    }
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + FIELD_14, RECORD);
    e.mem.set_u32(base, BASE_VTABLE);
}

// Typed from 00e017f0
pub fn hk_string_ptr_destruct_14(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010e_95b4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    if object.addr() != 0 {
        e.mem.set_u32(object.addr(), RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_8),
                crate::word_as(extra)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_C),
                crate::word_as(extra)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_10),
                crate::word_as(extra)
            )
        );
    }
}

// Typed from 00e01870
pub fn hkx_texture_file_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(base + FIELD_10))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(base + FIELD_C))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(base + FIELD_8))
    );
    e.mem.set_u32(base, BASE_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let size = u32::from(e.mem.u16(base + FIELD_4));
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00e01c30
pub fn hk_string_ptr_destruct_15(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010e_99d8;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    if object.addr() != 0 {
        e.mem.set_u32(object.addr(), RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_8),
                crate::word_as(extra)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_C),
                crate::word_as(extra)
            )
        );
    }
}

// Typed from 00e01e80
pub fn hk_string_ptr_destruct_16(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010e_9acc;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    if object.addr() != 0 {
        e.mem.set_u32(object.addr(), RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_14),
                crate::word_as(extra)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_18),
                crate::word_as(extra)
            )
        );
    }
}

// Typed from 00e02140
pub fn hk_string_ptr_destruct_17(e: &mut Engine, object: Ptr, extra: u32) {
    const RECORD: u32 = 0x010e_9ccc;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    if object.addr() != 0 {
        e.mem.set_u32(object.addr(), RECORD);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_8),
                crate::word_as(extra)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_10),
                crate::word_as(extra)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_14),
                crate::word_as(extra)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0a70,
            crate::havok::fields::hkstringptr_return_self(
                e,
                crate::word_as(object.addr() + FIELD_18),
                crate::word_as(extra)
            )
        );
    }
}

// Typed from 00e025a0
pub fn hkx_vertex_vector_data_channel_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const SHIFT: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    let base = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(base + FIELD_10);
    e.mem.set_u32(base + FIELD_C, 0);
    if i32::from_ne_bytes(capacity.to_ne_bytes()) >= 0 {
        let data = e.mem.u32(base + FIELD_8);
        e.vcall(allocator, SLOT, &args![data, (capacity & MASK) << SHIFT]);
    }
    e.mem.set_u32(base + FIELD_8, 0);
    e.mem.set_u32(base + FIELD_10, RECORD);
    e.mem.set_u32(base, BASE_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let size = u32::from(e.mem.u16(base + FIELD_4));
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT_2, &args![this, size]);
    }
    this
}

// Typed from 00e02650
pub fn hkx_animated_matrix_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const M_MATRICES_CAPACITY_AND_FLAGS: u32 = 0x10;
    const M_MATRICES_SIZE: u32 = 0xc;
    const M_MATRICES_DATA: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const SHIFT: u32 = 6;
    const SLOT: u32 = 0x10;
    const EMPTY_ARRAY_CAPACITY: u32 = 0x8000_0000;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    const M_MEM_SIZE_AND_FLAGS: u32 = 4;
    const SLOT_2: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity_word = e
        .mem
        .u32(this.byte_add(M_MATRICES_CAPACITY_AND_FLAGS).addr());
    e.mem.set_i32(this.byte_add(M_MATRICES_SIZE).addr(), 0);
    if (i32::from_ne_bytes(capacity_word.to_ne_bytes())) >= 0 {
        let data = Ptr::<()>::new(e.mem.u32(this.byte_add(M_MATRICES_DATA).addr()));
        let bytes = (capacity_word & CAPACITY_MASK) << SHIFT;
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(
        this.byte_add(M_MATRICES_DATA).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    e.mem.set_u32(
        this.byte_add(M_MATRICES_CAPACITY_AND_FLAGS).addr(),
        EMPTY_ARRAY_CAPACITY,
    );
    e.mem.set_u32(this.addr(), BASE_OBJECT_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let size = u32::from(e.mem.u16(this.byte_add(M_MEM_SIZE_AND_FLAGS).addr()));
        e.vcall(allocator, SLOT_2, &args![this, size]);
    }
    this
}

// Typed from 00e02a40
pub fn hk_platform_object_writer_write_raw(
    e: &mut Engine,
    _this: Ptr,
    stream: Ptr,
    buffer: u32,
    size: u32,
) -> u32 {
    const SLOT: u32 = 0x10;
    let written = e.vcall(stream.addr(), SLOT, &args![buffer, size]).u32();
    u32::from(written != size)
}

// Typed from 00e02a70
pub fn hk_platform_object_writer_get_layout(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    const STEP: u32 = 0xc;
    (e.mem.u32(this.addr() + FIELD_8)).wrapping_add(STEP)
}

// Typed from 00e03100
pub fn calc_c_array_size(e: &mut Engine, member: Ptr) -> i32 {
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_6940,
        crate::havok::methods::hk_class_member_get_cstyle_array_size(e, crate::word_as(member))
    ) != 0
    {
        return engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_6940,
            crate::havok::methods::hk_class_member_get_cstyle_array_size(e, crate::word_as(member))
        );
    }
    1
}

// Typed from 00e032d0
pub fn are_members_compatible(e: &mut Engine, _unused_0: Ptr, first: Ptr, second: Ptr) -> u32 {
    const FIELD_C: u32 = 0xc;
    const FIELD_D: u32 = 0xd;
    const LIMIT: u8 = 0x18;
    let ty = e.mem.u8(first.addr() + FIELD_C);
    let same_type = ty == (e.mem.u8(second.addr() + FIELD_C));
    let same_subtype = (e.mem.u8(first.addr() + FIELD_D)) == (e.mem.u8(second.addr() + FIELD_D));
    u32::from(same_type && (same_subtype || (ty == LIMIT)))
}

// Typed from 00e049c0
pub fn hkobjectcopier_get(_e: &mut Engine, a: i32, b: i32) -> i32 {
    if a < b {
        a
    } else {
        b
    }
}

// Typed from 00e04a60
pub fn initialize_step_3(e: &mut Engine, record: Ptr) {
    const STEP: u32 = 0xc;
    const LIMIT: u8 = 0x14;
    const STEP_2: u32 = 0xd;
    const LIMIT_2: u8 = 2;
    const VALUE: u8 = 0x1d;
    let at = record.addr();
    if (e.mem.u8(at.wrapping_add(STEP)) == LIMIT) && (e.mem.u8(at.wrapping_add(STEP_2)) == LIMIT_2)
    {
        e.mem.set_u8(at.wrapping_add(STEP), VALUE);
        e.mem.set_u8(at.wrapping_add(STEP_2), 0);
    }
}

// Typed from 00e04e70
pub fn hk_object_resource_steal_contents_pointer(e: &mut Engine, this: Ptr, a: u32, b: u32) -> u32 {
    const SLOT: u32 = 0x18;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let contents = e.vcall(this.addr(), SLOT, &args![a, b]).u32();
    e.mem.set_u32(this.addr() + FIELD_8, 0);
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    contents
}

// Typed from 00e04f10
pub fn hkobjectresource_construct(e: &mut Engine, this: Ptr, pair: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const OBJECT_RESOURCE_VTABLE: u32 = 0x010e_a4dc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const OBJECT_REGISTRY_GLOBAL: u32 = 0x0126_8b08;
    const SLOT: u32 = 0x10;
    const FIELD_10: u32 = 0x10;
    const SLOT_2: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    e.mem.set_u16(this.addr() + FIELD_6, 1);
    e.mem.set_u32(this.addr(), OBJECT_RESOURCE_VTABLE);
    let contents = e.mem.u32(pair.addr());
    e.mem.set_u32(this.addr() + FIELD_8, contents);
    let class = e.mem.u32(pair.addr() + FIELD_4);
    e.mem.set_u32(this.addr() + FIELD_C, class);
    let registry = e.mem.u32(OBJECT_REGISTRY_GLOBAL);
    let first = e.vcall(registry, SLOT, &args![]).u32();
    if first != 0 {
        e.call(0x00c9_0510, &args![first]);
    }
    e.mem.set_u32(this.addr() + FIELD_10, first);
    let registry = e.mem.u32(OBJECT_REGISTRY_GLOBAL);
    let second = e.vcall(registry, SLOT_2, &args![]).u32();
    if second != 0 {
        e.call(0x00c9_0510, &args![second]);
    }
    e.mem.set_u32(this.addr() + FIELD_14, second);
    this
}

// Typed from 00e05140
pub fn hkp_packfile_data_get_contents_type_name(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    let contents = e.mem.u32(this.addr() + FIELD_8);
    if contents == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(this.addr() + FIELD_10),crate::word_as(contents),crate::word_as(0u32)); registers this.addr() + FIELD_10, contents, 0u32)
        .u32()
}

// Typed from 00e059a0
pub fn hk_memory_stream_reader_is_ok(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const POSITION: u32 = 0xc;
    const SIZE: u32 = 0x10;
    let position = e.mem.u32(this.addr() + POSITION);
    let past_the_end = (e.mem.u32(this.addr() + SIZE)).wrapping_add(1);
    e.mem.set_u8(out.addr(), u8::from(position != past_the_end));
    out
}

// Typed from 00e059c0
pub fn hk_memory_stream_reader_mark_supported(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const SIZE: u32 = 0x10;
    let size = e.mem.u32(this.addr() + SIZE);
    e.mem.set_u8(out.addr(), u8::from(size != 0));
    out
}

// Typed from 00e059e0
pub fn hk_memory_stream_reader_rewind_to_mark(e: &mut Engine, this: Ptr) -> u32 {
    const MARK: u32 = 0x14;
    const POSITION: u32 = 0xc;
    let mark = e.mem.i32(this.addr() + MARK);
    if mark < 0 {
        return 1;
    }
    e.mem.set_i32(this.addr() + POSITION, mark);
    0
}

// Typed from 00e05b40
pub fn hk_memory_stream_reader_hk_memory_stream_reader(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
    memory_type: u32,
) -> Ptr {
    const FIELD_6: u32 = 6;
    const READER_VTABLE: u32 = 0x010e_a540;
    const POSITION: u32 = 0xc;
    const SIZE: u32 = 0x10;
    const MARK: u32 = 0x14;
    const MEMORY_TYPE: u32 = 0x18;
    const FIELD_10: u32 = 0x10;
    const BUFFER: u32 = 8;
    e.mem.set_u16(this.addr() + FIELD_6, 1);
    e.mem.set_u32(this.addr(), READER_VTABLE);
    e.mem.set_u32(this.addr() + POSITION, 0);
    e.mem.set_u32(this.addr() + SIZE, size);
    e.mem.set_u32(this.addr() + MARK, u32::MAX);
    e.mem.set_u32(this.addr() + MEMORY_TYPE, memory_type);
    if memory_type == 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let block = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5690,
            crate::havok::methods::hk_memory_router_easy_alloc(
                e,
                crate::word_as(allocator),
                crate::word_as(size)
            )
        );
        e.mem.set_u32(this.addr() + BUFFER, block);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00cb_1260,
            crate::dispatch::forward::hk_string_mem_cpy(
                e,
                crate::word_as(block),
                crate::word_as(buffer),
                crate::word_as(size)
            )
        );
    } else {
        e.mem.set_u32(this.addr() + BUFFER, buffer);
    }
    this
}

// Typed from 00e05bb0
pub fn hk_memory_stream_reader_destructor(e: &mut Engine, this: Ptr) {
    const MEMORY_TYPE: u32 = 0x18;
    const READER_VTABLE: u32 = 0x010e_a540;
    const BUFFER: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let memory_type = e.mem.u32(this.addr() + MEMORY_TYPE);
    e.mem.set_u32(this.addr(), READER_VTABLE);
    if (memory_type == 0) || (memory_type == 1) {
        let block = e.mem.u32(this.addr() + BUFFER);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_56c0,
            crate::havok::world_shapes::hk_memory_router_easy_free(
                e,
                crate::word_as(allocator),
                crate::word_as(block)
            )
        );
    }
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00e063e0
pub fn hkp_constraint_chain_instance_action_entity_removed_callback(
    e: &mut Engine,
    this: Ptr,
    entity: Ptr,
) {
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0x10;
    let instance = e.mem.u32(this.addr() + FIELD_18);
    e.vcall(instance, SLOT, &args![entity]);
}

// Typed from 00e06490
pub fn hkp_mopp_code_generator_resize(e: &mut Engine, this: Ptr) {
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 0xcd;
    let me = this.addr();
    let doubled = e
        .mem
        .u32(me + FIELD_8)
        .wrapping_add(e.mem.u32(me + FIELD_8));
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let fresh = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5690,
        crate::havok::methods::hk_memory_router_easy_alloc(
            e,
            crate::word_as(allocator),
            crate::word_as(doubled)
        )
    );
    let size = e.mem.u32(me + FIELD_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1280,
        crate::dispatch::forward::hk_string_mem_set(
            e,
            crate::word_as(fresh),
            crate::word_as(ARGUMENT),
            crate::word_as(size)
        )
    );
    let size = e.mem.u32(me + FIELD_8);
    let old = e.mem.u32(me + FIELD_10);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1260,
        crate::dispatch::forward::hk_string_mem_cpy(
            e,
            crate::word_as(size.wrapping_add(fresh)),
            crate::word_as(old),
            crate::word_as(size)
        )
    );
    let size = e.mem.u32(me + FIELD_8);
    let old = e.mem.u32(me + FIELD_10);
    e.mem.set_u32(me + FIELD_8, size.wrapping_add(size));
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_56c0,
        crate::havok::world_shapes::hk_memory_router_easy_free(
            e,
            crate::word_as(allocator),
            crate::word_as(old)
        )
    );
    e.mem.set_u32(me + FIELD_10, fresh);
}

// Typed from 00e065f0
pub fn hkp_mopp_code_generator_constructor(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    const FIELD_6: u32 = 6;
    const VTABLE_GENERATOR: u32 = 0x010e_a5b4;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let me = this.addr();
    e.mem.set_u16(me + FIELD_6, 1);
    e.mem.set_u32(me, VTABLE_GENERATOR);
    e.mem.set_u32(me + FIELD_14, 0);
    e.mem.set_u32(me + FIELD_18, 0);
    e.mem.set_u32(me + FIELD_1C, RECORD);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let buffer = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5690,
        crate::havok::methods::hk_memory_router_easy_alloc(
            e,
            crate::word_as(allocator),
            crate::word_as(size)
        )
    );
    e.mem.set_u32(me + FIELD_8, size);
    e.mem.set_u32(me + FIELD_10, buffer);
    e.mem.set_u32(me + FIELD_C, 0);
    this
}

// Typed from 00e06650
pub fn hkp_mopp_code_generator_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const VTABLE_GENERATOR: u32 = 0x010e_a5b4;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_18: u32 = 0x18;
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 8;
    const RECORD: u32 = 0x8000_0000;
    const VTABLE_BASE: u32 = 0x0102_e388;
    let me = this.addr();
    let buffer = e.mem.u32(me + FIELD_10);
    e.mem.set_u32(me, VTABLE_GENERATOR);
    if buffer != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_56c0,
            crate::havok::world_shapes::hk_memory_router_easy_free(
                e,
                crate::word_as(allocator),
                crate::word_as(buffer)
            )
        );
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(me + FIELD_1C);
    e.mem.set_u32(me + FIELD_18, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(me + FIELD_14);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK).wrapping_mul(STRIDE)],
        );
    }
    e.mem.set_u32(me + FIELD_14, 0);
    e.mem.set_u32(me + FIELD_1C, RECORD);
    e.mem.set_u32(me, VTABLE_BASE);
}

// Typed from 00e06af0
pub fn hkpmoppdefaultassembler_initialize_offset(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    node: Ptr,
    limit: Ptr,
) -> Ptr {
    const FIELD_8: u32 = 8;
    const LIMIT: i32 = 0x16;
    const FIELD_18: u32 = 0x18;
    if (e.mem.i32(node.addr() + FIELD_8)) < LIMIT {
        e.mem.set_u8(out.addr(), 1);
        return out;
    }
    let value = e.mem.i32(limit.addr());
    let flag = u8::from(value > (e.mem.i32(this.addr() + FIELD_18)));
    e.mem.set_u8(out.addr(), flag);
    out
}

// Typed from 00e07040
pub fn hkpmoppdefaultassembler_get_offset(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    const FIELD_8: u32 = 8;
    const STEP: i32 = 8;
    const FIELD_24: u32 = 0x24;
    let limit = ((e.mem.i32(second.addr() + FIELD_8)).wrapping_sub(STEP)).max(0);
    let shift = e.mem.i32(first.addr() + FIELD_24);
    let result = shift.wrapping_sub(limit);
    if result > shift {
        shift
    } else {
        result
    }
}

// Typed from 00e09450
pub fn hkp_mopp_default_assembler_destruct(e: &mut Engine, this: Ptr) {
    const ASSEMBLER_VTABLE: u32 = 0x010e_a5dc;
    const FIELD_10: u32 = 0x10;
    const FIELD_48: u32 = 0x48;
    const FIELD_44: u32 = 0x44;
    const FIELD_40: u32 = 0x40;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const SHIFT: u32 = 5;
    const RECORD: u32 = 0x8000_0000;
    const BASE_ASSEMBLER_VTABLE: u32 = 0x0102_e388;
    let this = this.addr();
    e.mem.set_u32(this, ASSEMBLER_VTABLE);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let flags = e.mem.u32(this + FIELD_48);
    e.mem.set_u32(this + FIELD_44, 0);
    if i32::from_ne_bytes(flags.to_ne_bytes()) >= 0 {
        let data = e.mem.u32(this + FIELD_40);
        e.vcall(allocator, SLOT, &args![data, (flags & MASK) << SHIFT]);
    }
    e.mem.set_u32(this + FIELD_40, 0);
    e.mem.set_u32(this + FIELD_48, RECORD);
    e.mem.set_u32(this, BASE_ASSEMBLER_VTABLE);
}

// Typed from 00e0a0a0
pub fn hkp_mopp_default_splitter_get_free_nodes(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_14: u32 = 0x14;
    let me = this.addr();
    e.mem
        .u32(me + FIELD_1C)
        .wrapping_add(e.mem.u32(me + FIELD_14))
}

// Typed from 00e0c320
pub fn hk_monitor_stream_frame_info_hk_monitor_stream_frame_info(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x010e_a690;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_4, 0);
    e.mem.set_u32(base + FIELD_8, 1);
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + FIELD_10, 1.0f32.to_bits());
    e.mem.set_u32(base + FIELD_14, 1.0f32.to_bits());
    e.mem.set_u32(base + FIELD_18, 0);
    e.mem.set_u32(base + FIELD_1C, 0);
    e.mem.set_u32(base + FIELD_20, 0);
    this
}

// Typed from 00e114c0
pub fn hkgpmesh_destruct(e: &mut Engine, this: Ptr) {
    const MESH_CONVEX_HULL: u32 = 0xe4;
    const SLOT: u32 = 0;
    let hull = e.mem.u32(this.addr() + MESH_CONVEX_HULL);
    if hull != 0 {
        e.vcall(hull, SLOT, &args![1u32]);
    }
    e.mem.set_u32(this.addr() + MESH_CONVEX_HULL, 0);
}

// Typed from 00e2def0
pub fn hk_resource_map_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const RESOURCE_MAP_VTABLE: u32 = 0x010e_b19c;
    e.mem.set_u32(this.addr(), RESOURCE_MAP_VTABLE);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00e2df40
pub fn hk_memory_resource_handle_get_name(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    const FIELD_C: u32 = 0xc;
    const MASK: u32 = 0xffff_fffe;
    const EMPTY_NAME: u32 = 0x010e_b1a4;
    let name = (e.mem.u32(this.addr() + FIELD_C)) & MASK;
    if name == 0 {
        EMPTY_NAME
    } else {
        name
    }
}

// Typed from 00e2df80
pub fn hk_container_resource_map_find_object_by_name(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    out_class: Ptr,
) -> u32 {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x1c;
    const SLOT_2: u32 = 0x18;
    if out_class.addr() != 0 {
        e.mem.set_u32(out_class.addr(), 0);
    }
    let object = e
        .call(0x00d8_7800, &args![this.addr() + FIELD_4, name, 0u32])
        .u32();
    if object == 0 {
        return object;
    }
    if out_class.addr() != 0 {
        let class = e.vcall(object, SLOT, &args![]).u32();
        e.mem.set_u32(out_class.addr(), class);
    }
    e.vcall(object, SLOT_2, &args![]).u32()
}

// Typed from 00e2f1e0
pub fn hk_container_resource_map_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_4: u32 = 4;
    const RESOURCE_MAP_VTABLE: u32 = 0x010e_b19c;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_77d0,
        crate::havok::components::hk_cached_hash_map_dtor(e, crate::word_as(this.addr() + FIELD_4))
    );
    e.mem.set_u32(this.addr(), RESOURCE_MAP_VTABLE);
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00e2f8e0
pub fn hka_wavelet_compressed_animation_sample_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    transforms: u32,
    floats: u32,
    cache: u32,
) -> u32 {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0x10;
    let transform_count = e.mem.u32(this.addr() + FIELD_10);
    let float_count = e.mem.u32(this.addr() + FIELD_14);
    e.vcall(
        this.addr(),
        SLOT,
        &args![
            engine_core::x87::x87_quiet(time),
            transform_count,
            transforms,
            float_count,
            floats,
            cache
        ],
    )
    .u32()
}

// Typed from 00e30f20
pub fn hkasplinecompressedanimationctor_get_shift(_e: &mut Engine, a: u32, b: u32, c: u32) -> u32 {
    const SHIFT: u32 = 4;
    const STRIDE: u32 = 4;
    (((c << SHIFT) | b).wrapping_mul(STRIDE)) | a
}

// Typed from 00e31740
pub fn update_step_3(e: &mut Engine, flags: u8, extra: u32, cursor: Ptr) {
    const STEP: u32 = 3;
    const MASK: u32 = 0xffff_fffc;
    if flags == 0 {
        return;
    }
    let length = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_1570,
        crate::havok::allocator_tables::update_mask(e, flags, cursor)
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_15a0,
        crate::havok::mesh_support::field_cursor::steps_over_the_selected_fields(
            e,
            crate::word_as(flags),
            crate::word_as(length),
            crate::word_as(extra),
            crate::word_as(cursor)
        )
    );
    let at = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), at.wrapping_add(STEP) & MASK);
}

// Typed from 00e31780
pub fn update_step_4(e: &mut Engine, flags: u8, extra: u32, cursor: Ptr) {
    const STEP: u32 = 3;
    const MASK: u32 = 0xffff_fffc;
    if flags == 0 {
        return;
    }
    let length = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_1570,
        crate::havok::allocator_tables::update_mask(e, flags, cursor)
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_1010,
        crate::havok::geometry_vectors::update_alignment_table(
            e,
            crate::word_as(flags),
            crate::word_as(length),
            crate::word_as(extra),
            crate::word_as(cursor)
        )
    );
    let at = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), at.wrapping_add(STEP) & MASK);
}

// Typed from 00e32ee0
pub fn hka_spline_compressed_animation_sample_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    transforms: u32,
    floats: u32,
    extra: u32,
) {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0x10;
    let this = this.addr();
    let transform_count = e.mem.u32(this + FIELD_10);
    let float_count = e.mem.u32(this + FIELD_14);
    e.vcall(
        this,
        SLOT,
        &args![
            engine_core::x87::x87_quiet(time),
            transform_count,
            transforms,
            float_count,
            floats,
            extra
        ],
    );
}

// Typed from 00e33330
pub fn hkasplinecompressedanimation_get_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_6C: u32 = 0x6c;
    const FIELD_60: u32 = 0x60;
    const FIELD_48: u32 = 0x48;
    const FIELD_78: u32 = 0x78;
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x84;
    let this = this.addr();
    let sizes = e
        .mem
        .u32(this + FIELD_6C)
        .wrapping_add(e.mem.u32(this + FIELD_60))
        .wrapping_add(e.mem.u32(this + FIELD_48));
    e.mem
        .u32(this + FIELD_78)
        .wrapping_add(sizes.wrapping_mul(STRIDE))
        .wrapping_add(STEP)
}

// Typed from 00e34a60
pub fn sample_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    transforms: u32,
    floats: u32,
    cache: u32,
) {
    const NUM_TRANSFORM_TRACKS: u32 = 0x10;
    const NUM_FLOAT_TRACKS: u32 = 0x14;
    const SLOT: u32 = 0x10;
    let transform_tracks = e.mem.u32(this.addr() + NUM_TRANSFORM_TRACKS);
    let float_tracks = e.mem.u32(this.addr() + NUM_FLOAT_TRACKS);
    e.vcall(
        this.addr(),
        SLOT,
        &args![
            f32::from_bits(engine_core::x87::x87_quiet_bits(time.to_bits())),
            transform_tracks,
            transforms,
            float_tracks,
            floats,
            cache
        ],
    );
}

// Typed from 00e36100
pub fn set_offset_4(e: &mut Engine, this: Ptr, other: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_18: u32 = 0x18;
    const FIELD_8: u32 = 8;
    let theirs = e.mem.u32(other.addr() + FIELD_4);
    let ours = e.mem.u32(this.addr() + FIELD_4);
    if (theirs == ours) || (e.mem.u8(theirs + FIELD_18) != 1) {
        e.mem.set_u32(other.addr() + FIELD_8, 1);
    }
}

// Typed from 00e36b20
pub fn construct_21(e: &mut Engine, this: Ptr) -> Ptr {
    const INITIAL_TOLERANCE: u32 = 0x0104_da4c;
    const VTABLE: u32 = 0x010d_ec3c;
    const FIELD_6: u32 = 6;
    const FIELD_18: u32 = 0x18;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_22: u32 = 0x22;
    const FIELD_24: u32 = 0x24;
    const LISTENER_BASE_VTABLE_FIRST: u32 = 0x010c_925c;
    const FIELD_1C: u32 = 0x1c;
    const LISTENER_VTABLE: u32 = 0x010d_ebf4;
    const LISTENER_BASE_VTABLE: u32 = 0x010d_ebe4;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    const FIELD_8: u32 = 8;
    const FIELD_9: u32 = 9;
    const VALUE: u8 = 2;
    let at = this.addr();
    let tolerance = engine_core::x87::x87_quiet_bits(e.mem.u32(INITIAL_TOLERANCE));
    e.mem.set_u32(at, VTABLE);
    e.mem.set_u16(at + FIELD_6, 1);
    e.mem.set_u32(at + FIELD_18, RECORD);
    e.mem.set_u32(at + FIELD_10, 0);
    e.mem.set_u32(at + FIELD_14, 0);
    e.mem.set_u16(at + FIELD_22, 1);
    e.mem.set_u32(at + FIELD_24, LISTENER_BASE_VTABLE_FIRST);
    e.mem.set_u32(at + FIELD_1C, LISTENER_VTABLE);
    e.mem.set_u32(at + FIELD_24, LISTENER_BASE_VTABLE);
    e.mem.set_u32(at + FIELD_2C, tolerance);
    e.mem.set_u32(at + FIELD_30, tolerance);
    e.mem.set_u8(at + FIELD_8, 0);
    e.mem.set_u8(at + FIELD_9, VALUE);
    this
}

// Typed from 00e36f50
pub fn hkp_vehicle_instance_get_phantoms(e: &mut Engine, this: Ptr, phantoms: u32) -> u32 {
    const FIELD_3C: u32 = 0x3c;
    const SLOT: u32 = 0x14;
    let wheel_collide = e.mem.u32(this.addr() + FIELD_3C);
    e.vcall(wheel_collide, SLOT, &args![phantoms]).u32()
}

// Typed from 00e36f60
pub fn hkpvehicleinstance_initialize_offset(e: &mut Engine, this: Ptr, value: f32, block: u32) {
    const FIELD_B0: u32 = 0xb0;
    const FIELD_D: u32 = 0xd;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_20: u32 = 0x20;
    const SLOT: u32 = 0xc;
    let t = this.addr();
    let flag = e.mem.u8(t + FIELD_B0);
    e.mem.set_u8(block + FIELD_D, flag);
    let word = e.mem.u32(t + FIELD_9C);
    let component = e.mem.u32(t + FIELD_20);
    e.vcall(
        component,
        SLOT,
        &args![engine_core::x87::x87_quiet(value), t, word, block],
    );
    let flag = e.mem.u8(block + FIELD_D);
    e.mem.set_u8(t + FIELD_B0, flag);
}

// Typed from 00e37080
pub fn hkpvehicleinstance_set_offset(e: &mut Engine, this: Ptr, value: f32, word: u32) {
    const FIELD_38: u32 = 0x38;
    const SLOT: u32 = 0xc;
    let component = e.mem.u32(this.addr() + FIELD_38);
    e.vcall(
        component,
        SLOT,
        &args![engine_core::x87::x87_quiet(value), this.addr(), word],
    );
}

// Typed from 00e371a0
pub fn hkpvehicleinstance_set_offset_2(
    e: &mut Engine,
    this: Ptr,
    value: f32,
    word: u32,
    word_ref: u32,
) {
    const FIELD_34: u32 = 0x34;
    const SLOT: u32 = 0xc;
    let component = e.mem.u32(this.addr() + FIELD_34);
    let referenced = e.mem.u32(word_ref);
    e.vcall(
        component,
        SLOT,
        &args![
            engine_core::x87::x87_quiet(value),
            this.addr(),
            word,
            referenced
        ],
    );
}

// Typed from 00e378e0
pub fn hkp_vehicle_instance_add_to_world(e: &mut Engine, this: Ptr, world: u32) {
    const FIELD_18: u32 = 0x18;
    const FIELD_3C: u32 = 0x3c;
    const SLOT: u32 = 0x20;
    let body = e.mem.u32(this.addr() + FIELD_18);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_14d0,
        crate::havok::hkpworld_j::add_entity(e, crate::word_as(world), crate::word_as(body), 1u32)
    );
    let wheel_collide = e.mem.u32(this.addr() + FIELD_3C);
    e.vcall(wheel_collide, SLOT, &args![world]);
}

// Typed from 00e3af80
pub fn hkp_stiff_spring_chain_data_get_runtime_info(
    e: &mut Engine,
    this: Ptr,
    flag: u8,
    info: Ptr,
) {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 8;
    let info = info.addr();
    if flag != 0 {
        let count = e.mem.u32(this.addr() + FIELD_1C);
        e.mem.set_u32(info + FIELD_4, count);
        e.mem.set_u32(info, count.wrapping_mul(STRIDE));
    } else {
        e.mem.set_u32(info + FIELD_4, 0);
        e.mem.set_u32(info, 0);
    }
}

// Typed from 00e3b0a0
pub fn hkpstiffspringchaindata_destruct(e: &mut Engine, this: Ptr) {
    const CHAIN_DATA_VTABLE: u32 = 0x010e_b98c;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_18: u32 = 0x18;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 0x30;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let object = this.addr();
    e.mem.set_u32(object, CHAIN_DATA_VTABLE);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(object + FIELD_20);
    e.mem.set_u32(object + FIELD_1C, 0);
    if i32::from_ne_bytes(capacity.to_ne_bytes()) >= 0 {
        let data = e.mem.u32(object + FIELD_18);
        let bytes = (capacity & MASK).wrapping_mul(STRIDE);
        e.vcall(allocator, SLOT, &args![data, bytes]);
    }
    e.mem.set_u32(object + FIELD_18, 0);
    e.mem.set_u32(object + FIELD_20, RECORD);
    e.mem.set_u32(object, BASE_VTABLE);
}

// Typed from 00e3b520
pub fn hkp_rotational_constraint_data_get_runtime_info(
    e: &mut Engine,
    _this: u32,
    want_runtime: u32,
    info: Ptr,
) {
    const FIELD_4: u32 = 4;
    const VALUE: u32 = 3;
    const VALUE_2: u32 = 0x18;
    if (want_runtime.to_le_bytes()[0]) != 0 {
        e.mem.set_u32(info.addr() + FIELD_4, VALUE);
        e.mem.set_u32(info.addr(), VALUE_2);
    } else {
        e.mem.set_u32(info.addr() + FIELD_4, 0);
        e.mem.set_u32(info.addr(), 0);
    }
}

// Typed from 00e3b720
pub fn powered_chain_get_constraint_info(e: &mut Engine, this: Ptr, info: u32) {
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const VALUE: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const VALUE_2: u32 = 0xc;
    const FIELD_1C: u32 = 0x1c;
    const STRIDE: u32 = 3;
    const STRIDE_2: u32 = 2;
    const STRIDE_3: u32 = 0x534;
    const STEP: u32 = 0x53;
    const VALUE_3: u32 = 0xf;
    const STEP_2: u32 = 0x10;
    e.mem.set_u32(info + FIELD_10, this.addr() + FIELD_C);
    e.mem.set_u32(info + FIELD_8, 0);
    e.mem.set_u32(info + FIELD_C, 0);
    e.mem.set_u32(info, 0);
    e.mem.set_u32(info + FIELD_4, VALUE);
    e.mem.set_u32(info + FIELD_14, VALUE_2);
    let links = e.mem.u32(this.addr() + FIELD_1C);
    let counts = links.wrapping_mul(STRIDE).wrapping_mul(STRIDE_2);
    let size = (links.wrapping_mul(STRIDE_3).wrapping_add(STEP) & (!VALUE_3)).wrapping_add(STEP_2);
    e.mem.set_u32(info + FIELD_4, size);
    e.mem.set_u32(info + FIELD_8, counts);
    e.mem.set_u32(info + FIELD_C, counts);
}

// Typed from 00e3b770
pub fn powered_chain_get_runtime_info(e: &mut Engine, this: Ptr, _unused_1: u32, info: u32) {
    const FIELD_1C: u32 = 0x1c;
    const STRIDE: u32 = 3;
    const STRIDE_2: u32 = 2;
    const FIELD_4: u32 = 4;
    const STEP: u32 = 3;
    const VALUE: u32 = 3;
    const STRIDE_3: u32 = 8;
    let links = e.mem.u32(this.addr() + FIELD_1C);
    let counts = links.wrapping_mul(STRIDE).wrapping_mul(STRIDE_2);
    e.mem.set_u32(info + FIELD_4, counts);
    let size = (links.wrapping_add(STEP) & (!VALUE)).wrapping_add(
        counts
            .wrapping_add(links.wrapping_mul(STRIDE_2))
            .wrapping_mul(STRIDE_3),
    );
    e.mem.set_u32(info, size);
}

// Typed from 00e3c620
pub fn hkp_multi_ray_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    const FIELD_18: u32 = 0x18;
    const FIELD_10: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const SHIFT: u32 = 5;
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0x14;
    const ARGUMENT: u32 = 3;
    const NAME_RAYS: u32 = 0x010e_ba30;
    const CLASS_RECORD: u32 = 0x0126_8910;
    let t = this.addr();
    let capacity_word = e.mem.u32(t + FIELD_18);
    if ((i32::from_ne_bytes(capacity_word.to_ne_bytes())) >= 0)
        || ((e.mem.u8(collector.addr() + FIELD_10)) != 0)
    {
        let data = e.mem.u32(t + FIELD_10);
        let bytes = (capacity_word & MASK) << SHIFT;
        let allocated = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_6f80,
            crate::havok::methods::hk_statistics_collector_get_allocated_size(
                e,
                crate::word_as(data),
                crate::word_as(bytes)
            )
        );
        let data = e.mem.u32(t + FIELD_10);
        let used = e.mem.u32(t + FIELD_14) << SHIFT;
        e.vcall(
            collector.addr(),
            SLOT,
            &args![ARGUMENT, NAME_RAYS, data, used, allocated],
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_0360,
        crate::havok::entity_simulation::calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(collector),
            crate::word_as(CLASS_RECORD)
        )
    );
}

// Typed from 00e3dbd0
pub fn construct_22(e: &mut Engine, this: Ptr, mode: u32) -> Ptr {
    const RECORD: u32 = 0x0103_05a8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const RECORD_2: u32 = 0x010c_6fb0;
    const RECORD_3: u32 = 0x010c_c364;
    const RECORD_4: u32 = 0x010c_c344;
    const VALUE: u32 = 7;
    const FIELD_15: u32 = 0x15;
    const VALUE_2: u8 = 3;
    const RECORD_5: u32 = 0x010e_ba5c;
    const RECORD_6: u32 = 0x010e_ba3c;
    const FIELD_CC: u32 = 0xcc;
    const VALUE_3: u32 = 0x10;
    const VALUE_4: u8 = 6;
    const FIELD_C8: u32 = 0xc8;
    const FIELD_C0: u32 = 0xc0;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_C, 0);
    }
    e.mem.set_u32(base + FIELD_10, RECORD_2);
    e.mem.set_u32(base, RECORD_3);
    e.mem.set_u32(base + FIELD_10, RECORD_4);
    if mode != 0 {
        e.mem.set_u32(base + FIELD_C, VALUE);
        e.mem.set_u8(base + FIELD_15, VALUE_2);
    }
    e.mem.set_u32(base, RECORD_5);
    e.mem.set_u32(base + FIELD_10, RECORD_6);
    if mode != 0 {
        let has_extra = e.mem.u32(base + FIELD_CC) != 0;
        e.mem.set_u32(base + FIELD_C, VALUE_3);
        e.mem.set_u8(base + FIELD_15, VALUE_4);
        if has_extra {
            let value = e.mem.u32(base + FIELD_C8);
            e.mem.set_u32(base + FIELD_C0, value);
        }
    }
    this
}

// Typed from 00e3e380
pub fn hkxvertexbuffer_construct(e: &mut Engine, this: Ptr, argument: u32) -> Ptr {
    const VERTEX_BUFFER_VTABLE: u32 = 0x010e_ba94;
    const FIELD_5C: u32 = 0x5c;
    e.mem.set_u32(this.addr(), VERTEX_BUFFER_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_df50,
        crate::havok::fields::hkx_vertex_description_return_self(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + FIELD_5C)),
            crate::word_as(argument)
        )
    );
    this
}

// Typed from 00e3f920
pub fn sample_tracks_2(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    transforms: u32,
    floats: u32,
    cache: u32,
) {
    const NUM_TRANSFORM_TRACKS: u32 = 0x10;
    const NUM_FLOAT_TRACKS: u32 = 0x14;
    const SLOT: u32 = 0x10;
    let transform_tracks = e.mem.u32(this.addr() + NUM_TRANSFORM_TRACKS);
    let float_tracks = e.mem.u32(this.addr() + NUM_FLOAT_TRACKS);
    e.vcall(
        this.addr(),
        SLOT,
        &args![
            engine_core::x87::x87_quiet(time),
            transform_tracks,
            transforms,
            float_tracks,
            floats,
            cache
        ],
    );
}

// Typed from 00e3f970
pub fn get_max_size_of_combined_data_chunks(e: &mut Engine, this: Ptr) -> u32 {
    const NUM_FLOAT_TRACKS: u32 = 0x14;
    const NUM_TRANSFORM_TRACKS: u32 = 0x10;
    const STRIDE: u32 = 8;
    const STEP: u32 = 0x1f;
    const MASK: u32 = 0xffff_fff0;
    const STRIDE_2: u32 = 3;
    const SHIFT: u32 = 5;
    const STEP_2: u32 = 0x40;
    let floats = e.mem.u32(this.addr() + NUM_FLOAT_TRACKS);
    let transforms = e.mem.u32(this.addr() + NUM_TRANSFORM_TRACKS);
    let float_bytes = floats.wrapping_mul(STRIDE).wrapping_add(STEP) & MASK;
    let transform_bytes = transforms.wrapping_mul(STRIDE_2) << SHIFT;
    float_bytes
        .wrapping_add(transform_bytes)
        .wrapping_add(STEP_2)
}

// Typed from 00e41f00
pub fn hkp_vehicle_ray_cast_wheel_collide_remove_from_world(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    let phantom = e.mem.u32(this.addr() + FIELD_10);
    let world = e.mem.u32(phantom + FIELD_8);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_2c70,
        crate::havok::hkpworld_h::remove_phantom(e, crate::word_as(world), crate::word_as(phantom))
    );
}

// Typed from 00e41f10
pub fn hkp_vehicle_ray_cast_wheel_collide_set_collision_filter_info(
    e: &mut Engine,
    this: Ptr,
    info: u32,
) {
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_2C: u32 = 0x2c;
    let t = this.addr();
    e.mem.set_u32(t + FIELD_C, info);
    let phantom = e.mem.u32(t + FIELD_10);
    if phantom != 0 {
        e.mem.set_u32(phantom + FIELD_2C, info);
    }
}

// Typed from 00e428d0
pub fn add_vehicle(e: &mut Engine, this: Ptr, vehicle: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const M_TOTAL_NUM_WHEELS: u32 = 0x14;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_26f0,
        crate::havok::components::add_vehicle(e, crate::word_as(this), crate::word_as(vehicle))
    );
    let data = e.mem.u32(vehicle.addr() + FIELD_1C);
    let wheels = u16::from(e.mem.u8(data + FIELD_20));
    let total = e.mem.u16(this.byte_add(M_TOTAL_NUM_WHEELS).addr());
    e.mem.set_u16(
        this.byte_add(M_TOTAL_NUM_WHEELS).addr(),
        total.wrapping_add(wheels),
    );
}

// Typed from 00e428f0
pub fn remove_vehicle(e: &mut Engine, this: Ptr, vehicle: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const M_TOTAL_NUM_WHEELS: u32 = 0x14;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_26b0,
        crate::havok::vehicle_controls::hkpvehiclemanager_scene::remove_vehicle(
            e,
            crate::word_as(this),
            crate::word_as(vehicle)
        )
    );
    let data = e.mem.u32(vehicle.addr() + FIELD_1C);
    let wheels = u16::from(e.mem.u8(data + FIELD_20));
    let total = e.mem.u16(this.byte_add(M_TOTAL_NUM_WHEELS).addr());
    e.mem.set_u16(
        this.byte_add(M_TOTAL_NUM_WHEELS).addr(),
        total.wrapping_sub(wheels),
    );
}

// Typed from 00e42940
pub fn hkpvehiclecastbatchingmanager_get_offset(e: &mut Engine, world: Ptr) -> u32 {
    const FIELD_7C: u32 = 0x7c;
    const FIELD_20: u32 = 0x20;
    const LIMIT: u32 = 2;
    const VALUE: u32 = 0x100;
    let simulation = e.mem.u32(world.addr() + FIELD_7C);
    if e.mem.u32(simulation + FIELD_20) == LIMIT {
        VALUE
    } else {
        0
    }
}

// Typed from 00e43c00
pub fn calc_is_reversing(
    e: &mut Engine,
    _unused_this: Ptr,
    result: Ptr,
    instance: Ptr,
    output: Ptr,
) -> Ptr {
    const FIELD_B0: u32 = 0xb0;
    const FIELD_E: u32 = 0xe;
    let reversing = ((e.mem.u8(instance.addr() + FIELD_B0)) != 0)
        && ((i8::from_ne_bytes((e.mem.u8(output.addr() + FIELD_E)).to_ne_bytes())) <= 0);
    e.mem.set_u8(result.addr(), u8::from(reversing));
    result
}

// Typed from 00e44c70
pub fn hkpprojectilegun_set_offset(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0xc;
    let projectile = this.addr();
    if (e.mem.u8(projectile + FIELD_C) & 1) == 0 {
        e.vcall(projectile, SLOT, &args![]);
        let flags = e.mem.u8(projectile + FIELD_C);
        e.mem.set_u8(projectile + FIELD_C, flags | 1);
    }
}

// Typed from 00e44c90
pub fn hkpprojectilegun_invoke_entity_fn_c9_c540(e: &mut Engine, this: Ptr, world: Ptr) {
    const FIELD_C: u32 = 0xc;
    const MASK: u8 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    let projectile = this.addr();
    if (e.mem.u8(projectile + FIELD_C) & MASK) != 0 {
        let entity = e.mem.u32(projectile + FIELD_10);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_c540, crate::havok::entity_lifecycle::hkpentity_sdk::listener_arrays_reuse_null_entries_and_grow_when_full(e,crate::word_as(entity),crate::word_as(projectile + FIELD_8)));
    }
    let entity = e.mem.u32(projectile + FIELD_10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_14d0,
        crate::havok::hkpworld_j::add_entity(
            e,
            crate::word_as(world),
            crate::word_as(entity),
            1u32
        )
    );
}

// Typed from 00e44fc0
pub fn hkpprojectilegun_construct(e: &mut Engine, this: Ptr, word_0: u32, word_1: u32) -> Ptr {
    const DEFAULT_RELOAD_TIME: u32 = 0x0101_7870;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const GUN_VTABLE: u32 = 0x010e_bfb0;
    const FIELD_20: u32 = 0x20;
    const VALUE: u32 = 5;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    let gun = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_6660,
        crate::havok::lifecycle::hkp_first_person_gun_constructor(e, crate::word_as(this))
    );
    let reload = engine_core::x87::x87_quiet_bits(e.mem.u32(DEFAULT_RELOAD_TIME));
    e.mem.set_u32(gun + FIELD_24, reload);
    e.mem.set_f32(gun + FIELD_28, 0.0);
    e.mem.set_u32(gun, GUN_VTABLE);
    e.mem.set_u32(gun + FIELD_20, VALUE);
    e.mem.set_u32(gun + FIELD_2C, 0);
    e.mem.set_u32(gun + FIELD_30, 0);
    e.mem.set_u32(gun + FIELD_34, RECORD);
    e.mem.set_u32(gun + FIELD_38, word_0);
    e.mem.set_u32(gun + FIELD_3C, word_1);
    this
}

// Typed from 00e450b0
pub fn hkpprojectilegun_set_offset_2(e: &mut Engine, this: Ptr, _unused_0: u32) {
    const FIELD_C: u32 = 0xc;
    const MASK: u8 = 2;
    let flags = e.mem.u8(this.addr() + FIELD_C);
    e.mem.set_u8(this.addr() + FIELD_C, flags | MASK);
}

// Typed from 00e45120
pub fn construct_23(e: &mut Engine, this: Ptr, source: u32) -> u32 {
    const RECORD: u32 = 0x010e_c004;
    const STEP: u32 = 8;
    const VALUE: u8 = 4;
    let this = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_6f20,
        crate::havok::components::hkpballgun_construct(
            e,
            crate::word_as(this),
            crate::word_as(source)
        )
    );
    e.mem.set_u32(this, RECORD);
    if source != 0 {
        e.mem.set_u8(this.wrapping_add(STEP), VALUE);
    }
    this
}

// Typed from 00e45150
pub fn hkp_mounted_ball_gun_hkp_mounted_ball_gun(
    e: &mut Engine,
    this: Ptr,
    max_bullets: u32,
) -> Ptr {
    const MOUNTED_BALL_GUN_VTABLE: u32 = 0x010e_c004;
    const FIELD_8: u32 = 8;
    const VALUE: u8 = 4;
    const FIELD_C: u32 = 0xc;
    const MOUNTED_BALL_GUN_NAME: u32 = 0x010e_c028;
    const VECTOR_FIRST_CONSTANT: u32 = 0x0101_1d78;
    const VECTOR_SECOND_CONSTANT: u32 = 0x0101_6410;
    const MUZZLE_VECTOR: u32 = 0x60;
    const FIELD_4: u32 = 4;
    let gun = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_6f90,
        crate::havok::geometry_vectors::hkp_ball_gun_construct(
            e,
            crate::word_as(this),
            crate::word_as(max_bullets)
        )
    );
    e.mem.set_u32(gun, MOUNTED_BALL_GUN_VTABLE);
    e.mem.set_u8(gun + FIELD_8, VALUE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c10,
        crate::havok::operations::hk_string_ptr_operator_assign(
            e,
            crate::word_as(gun + FIELD_C),
            crate::word_as(MOUNTED_BALL_GUN_NAME)
        )
    );
    let zero = e.mem.u32(VECTOR_FIRST_CONSTANT);
    let hundred = e.mem.u32(VECTOR_SECOND_CONSTANT);
    e.mem.set_u32(gun + MUZZLE_VECTOR, zero);
    e.mem.set_u32((gun + MUZZLE_VECTOR) + FIELD_4, hundred);
    e.mem.set_u32((gun + MUZZLE_VECTOR) + FIELD_8, zero);
    e.mem.set_u32((gun + MUZZLE_VECTOR) + FIELD_C, zero);
    this
}

// Typed from 00e46300
pub fn hkpgravitygun_construct(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    const VTABLE: u32 = 0x010e_c090;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_8: u32 = 8;
    const VALUE: u8 = 3;
    let t = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_66a0,
        crate::havok::methods::hk_string_ptr_construct(e, crate::word_as(t), crate::word_as(flag))
    );
    e.mem.set_u32(t, VTABLE);
    e.mem.set_u32(t + FIELD_20, 0);
    e.mem.set_u32(t + FIELD_24, 0);
    e.mem.set_u32(t + FIELD_28, RECORD);
    if flag != 0 {
        e.mem.set_u8(t + FIELD_8, VALUE);
    }
    this
}

// Typed from 00e46340
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const FIELD_28: u32 = 0x28;
    const FIELD_24: u32 = 0x24;
    const FIELD_20: u32 = 0x20;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const SHIFT: u32 = 2;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_4: u32 = 4;
    const SLOT_2: u32 = 8;
    let t = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.i32(t + FIELD_28);
    e.mem.set_u32(t + FIELD_24, 0);
    if capacity >= 0 {
        let block = e.mem.u32(t + FIELD_20);
        e.vcall(
            allocator,
            SLOT,
            &args![
                block,
                (u32::from_ne_bytes(capacity.to_ne_bytes()) & MASK) << SHIFT
            ],
        );
    }
    e.mem.set_u32(t + FIELD_20, 0);
    e.mem.set_u32(t + FIELD_28, RECORD);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e4_66e0, crate::havok::extended_mesh_and_constraints::hkpfirstpersongun_scene::hkp_first_person_gun_destructor(e,crate::word_as(t)));
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let size = u32::from(e.mem.u16(t + FIELD_4));
        e.vcall(allocator, SLOT_2, &args![t, size]);
    }
    this
}

// Typed from 00e463b0
pub fn hkp_first_person_gun_get_name(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_C: u32 = 0xc;
    (e.mem.u32(this.addr() + FIELD_C)) & (!1)
}

// Typed from 00e466a0
pub fn hk_string_ptr_construct(e: &mut Engine, this: Ptr, flag: u32) -> Ptr {
    const VTABLE: u32 = 0x010e_c0e4;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const EMPTY_CAPACITY: u32 = 0x8000_0000;
    const FIELD_8: u32 = 8;
    let me = this.addr();
    e.mem.set_u32(me, VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a70,
        crate::havok::fields::hkstringptr_return_self(
            e,
            crate::word_as(me + FIELD_C),
            crate::word_as(flag)
        )
    );
    e.mem.set_u32(me + FIELD_14, 0);
    e.mem.set_u32(me + FIELD_18, 0);
    e.mem.set_u32(me + FIELD_1C, EMPTY_CAPACITY);
    if flag != 0 {
        e.mem.set_u8(me + FIELD_8, 0);
    }
    this
}

// Typed from 00e46b30
pub fn construct_24(e: &mut Engine, this: Ptr, object: u32) -> u32 {
    const STEP: u32 = 0x30;
    const RECORD: u32 = 0x010c_b1e4;
    const RECORD_2: u32 = 0x010e_7874;
    const STEP_2: u32 = 8;
    const RECORD_3: u32 = 0x010e_7868;
    const STEP_3: u32 = 0xc;
    const RECORD_4: u32 = 0x010e_7854;
    const STEP_4: u32 = 0x10;
    const RECORD_5: u32 = 0x010e_7848;
    const STEP_5: u32 = 0x14;
    const RECORD_6: u32 = 0x010e_783c;
    const RECORD_7: u32 = 0x010e_781c;
    const STEP_6: u32 = 0x34;
    let this = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_fba0,
        crate::havok::lifecycle::construct_2(e, crate::word_as(this))
    );
    e.mem.set_u32(this.wrapping_add(STEP), RECORD);
    e.mem.set_u32(this, RECORD_2);
    e.mem.set_u32(this.wrapping_add(STEP_2), RECORD_3);
    e.mem.set_u32(this.wrapping_add(STEP_3), RECORD_4);
    e.mem.set_u32(this.wrapping_add(STEP_4), RECORD_5);
    e.mem.set_u32(this.wrapping_add(STEP_5), RECORD_6);
    e.mem.set_u32(this.wrapping_add(STEP), RECORD_7);
    e.mem.set_u32(this.wrapping_add(STEP_6), object);
    if object != 0 {
        e.call(0x00c9_0510, &args![object]);
    }
    this
}

// Typed from 00e46b80
pub fn hkpconstrainedsystemfilterclass_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_34: u32 = 0x34;
    const RECORD: u32 = 0x010e_7874;
    const FIELD_8: u32 = 8;
    const RECORD_2: u32 = 0x010e_7868;
    const FIELD_C: u32 = 0xc;
    const RECORD_3: u32 = 0x010e_7854;
    const FIELD_10: u32 = 0x10;
    const RECORD_4: u32 = 0x010e_7848;
    const FIELD_14: u32 = 0x14;
    const RECORD_5: u32 = 0x010e_783c;
    const FIELD_30: u32 = 0x30;
    const RECORD_6: u32 = 0x010e_781c;
    const RECORD_7: u32 = 0x010c_b1e4;
    const RECORD_8: u32 = 0x010c_3b8c;
    const RECORD_9: u32 = 0x010c_3bac;
    const RECORD_10: u32 = 0x010c_3b98;
    const RECORD_11: u32 = 0x010c_3b80;
    const RECORD_12: u32 = 0x0102_e388;
    let base = this.addr();
    let held = e.mem.u32(base + FIELD_34);
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_8, RECORD_2);
    e.mem.set_u32(base + FIELD_C, RECORD_3);
    e.mem.set_u32(base + FIELD_10, RECORD_4);
    e.mem.set_u32(base + FIELD_14, RECORD_5);
    e.mem.set_u32(base + FIELD_30, RECORD_6);
    if held != 0 {
        e.call(0x00c9_05b0, &args![held]);
    }
    e.mem.set_u32(base + FIELD_30, RECORD_7);
    e.mem.set_u32(base + FIELD_14, RECORD_8);
    e.mem.set_u32(base + FIELD_10, RECORD_9);
    e.mem.set_u32(base + FIELD_C, RECORD_10);
    e.mem.set_u32(base + FIELD_8, RECORD_11);
    e.mem.set_u32(base, RECORD_12);
}

// Typed from 00e46e30
pub fn invoke_find_agent(e: &mut Engine, _this: Ptr, entity: u32) {
    const STEP: u32 = 0xc;
    const SLOT: u32 = 0x20;
    const LIMIT: u32 = 0xb;
    const STEP_2: u32 = 0x18;
    const STEP_3: u32 = 0x10;
    const STEP_4: u32 = 0x14;
    let object = e.mem.u32(entity.wrapping_add(STEP));
    let kind = e.vcall(object, SLOT, &args![]).u32();
    if kind == LIMIT {
        return;
    }
    let second = e.mem.u32(entity.wrapping_add(STEP_2)).wrapping_add(STEP_3);
    let first = e.mem.u32(entity.wrapping_add(STEP_4)).wrapping_add(STEP_3);
    let agent = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_dd70,
        super::collision_manifolds::hk_agent_nn_machine_find_agent(
            e,
            Ptr::new(first),
            Ptr::new(second)
        )
    )
    .addr();
    if agent != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_1160,
            crate::havok::components::hkp_world_agent_util_remove_agent_and_its_toi_events(
                e,
                crate::word_as(agent)
            )
        );
    }
}

// Typed from 00e47410
pub fn hkp_linear_parametric_curve_get_start(_e: &mut Engine, _this: Ptr) -> f32 {
    0.0
}

// Typed from 00e49100
pub fn get_step_4(e: &mut Engine, this: Ptr, index: i32) -> i32 {
    const STEP: u32 = 8;
    const STEP_2: u32 = 0x24;
    const STEP_3: u32 = 0x18;
    let owner = e.mem.u32(this.addr().wrapping_add(STEP));
    let total = e
        .mem
        .i32(owner.wrapping_add(STEP_2))
        .wrapping_add(e.mem.i32(owner.wrapping_add(STEP_3)));
    let next = index.wrapping_add(1);
    if next >= total {
        -1
    } else {
        next
    }
}

// Typed from 00e4afa0
pub fn hk_align_scene_to_node_options_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FIELD_14: u32 = 0x14;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(me + FIELD_14))
    );
    e.mem.set_u32(me, BASE_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let size = u32::from(e.mem.u16(me + FIELD_4));
        e.vcall(allocator, SLOT, &args![me, size]);
    }
    this
}

// Typed from 00e4e3c0
pub fn delete_kd_tree_raycast_job(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const DESTROYED_VTABLE: u32 = 0x010d_4050;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x90;
    e.mem.set_u32(this.addr(), DESTROYED_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![this, ARGUMENT]);
    }
    this
}

// Typed from 00e51da0
pub fn hk_calc_quantized_size(e: &mut Engine, count: i32, record: Ptr) -> i32 {
    const FIELD_1: u32 = 1;
    const STEP: i32 = 7;
    const SHIFT: i32 = 0x1f;
    const MASK: i32 = 7;
    const SHIFT_2: i32 = 3;
    const STRIDE: i32 = 4;
    let bits = i32::from(e.mem.u8(record.addr()));
    let full = i32::from(e.mem.u8(record.addr() + FIELD_1));
    let total = count
        .wrapping_sub(full)
        .wrapping_mul(bits)
        .wrapping_add(STEP);
    let rounded = total.wrapping_add((total >> SHIFT) & MASK);
    (rounded >> SHIFT_2).wrapping_add(full.wrapping_mul(STRIDE))
}

// Typed from 00e53590
pub fn get_stride_3(_e: &mut Engine, this: Ptr, index: i32) -> Ptr {
    const STRIDE: u32 = 4;
    Ptr::<()>::new(
        this.addr()
            .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)),
    )
}

// Typed from 00e60660
pub fn get_step_5(_e: &mut Engine, this: Ptr) -> Ptr {
    const STEP: u32 = 0x14;
    if this.is_null() {
        Ptr::<()>::NULL
    } else {
        Ptr::<()>::new(this.addr().wrapping_add(STEP))
    }
}

// Typed from 00e60680
pub fn get_step_6(e: &mut Engine, this: Ptr, index: i32) -> i32 {
    const STEP: u32 = 0x14;
    let next = index.wrapping_add(1);
    if next < e.mem.i32(this.addr().wrapping_add(STEP)) {
        next
    } else {
        -1
    }
}

// Typed from 00e607c0
pub fn construct_25(e: &mut Engine, this: Ptr, value: f32) -> Ptr {
    const STEP: u32 = 0x10;
    const STEP_2: u32 = 6;
    const STEP_3: u32 = 8;
    const STEP_4: u32 = 0xc;
    const VALUE: u32 = 0x14;
    const STEP_5: u32 = 0x14;
    const RECORD: u32 = 0x010c_6fb0;
    const RECORD_2: u32 = 0x010e_ce2c;
    const RECORD_3: u32 = 0x010e_ce08;
    let base = this.addr();
    e.mem.set_u32(
        base.wrapping_add(STEP),
        engine_core::x87::x87_quiet_bits(value.to_bits()),
    );
    e.mem.set_u16(base.wrapping_add(STEP_2), 1);
    e.mem.set_u32(base.wrapping_add(STEP_3), 0);
    e.mem.set_u32(base.wrapping_add(STEP_4), VALUE);
    e.mem.set_u32(base.wrapping_add(STEP_5), RECORD);
    e.mem.set_u32(base, RECORD_2);
    e.mem.set_u32(base.wrapping_add(STEP_5), RECORD_3);
    this
}

// Typed from 00e60c30
pub fn destruct_10(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy_mesh_collection(e, this, flags)
}

pub(super) fn destroy_mesh_collection(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const STEP: u32 = 0x14;
    const RECORD: u32 = 0x010c_6fb0;
    const RECORD_2: u32 = 0x0102_e388;
    const STEP_2: u32 = 4;
    const STEP_3: u32 = 0x10;
    const SLOT: u32 = 8;
    let object = this.addr();
    e.mem.set_u32(object.wrapping_add(STEP), RECORD);
    e.mem.set_u32(object, RECORD_2);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let size = u32::from(e.mem.u16(object.wrapping_add(STEP_2)));
        let allocator = e.mem.u32(router.wrapping_add(STEP_3));
        e.vcall(allocator, SLOT, &args![object, size]);
    }
    this
}

// Typed from 00e65ea0
pub fn release(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_38: u32 = 0x38;
    const FIELD_34: u32 = 0x34;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const STRIDE: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    let t = this.addr();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(t + FIELD_3C);
    e.mem.set_u32(t + FIELD_38, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let data = e.mem.u32(t + FIELD_34);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (capacity & MASK).wrapping_mul(STRIDE)],
        );
    }
    e.mem.set_u32(t + FIELD_3C, RECORD);
    e.mem.set_u32(t + FIELD_34, 0);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0056_e6f0, bhkrefobject_construct(Ptr) -> Ptr),
        entry!(0x00c6_6210, bhk_world_reset_step_accumulators()),
        entry!(0x00c6_6250, bhkworld_set_m_u_flags(Ptr, u32)),
        entry!(0x00c6_6260, bhkworld_initialize_step(Ptr, Ptr)),
        entry!(0x00c6_6280, bhkworld_get_step(Ptr, Ptr) -> u32),
        entry!(0x00c6_62b0, bhkworld_get_step_2(Ptr, Ptr) -> u32),
        entry!(0x00c6_62d0, bhkworld_invoke_slot(Ptr, Ptr)),
        entry!(0x00c6_6420, hkp_collidable_collidable_filter_delete(Ptr, u8) -> Ptr),
        entry!(0x00c6_6450, hkp_ray_collidable_filter_delete(Ptr, u8) -> Ptr),
        entry!(0x00c6_6480, hkp_shape_collection_filter_delete(Ptr, u8) -> Ptr),
        entry!(0x00c6_64b0, hkp_ray_shape_collection_filter_delete(Ptr, u8) -> Ptr),
        entry!(0x00c6_64e0, hkp_broad_phase_cast_collector_delete(Ptr, u8) -> Ptr),
        entry!(0x00c6_6510, ahkp_world_delete(Ptr, u8) -> Ptr),
        entry!(0x00c6_6600, bhk_on_startup_callback_delete(Ptr, u8) -> Ptr),
        entry!(0x00c6_6de0, bhk_world_link(Ptr, u32)),
        entry!(0x00c6_6f90, bhk_world_has_active_items(Ptr) -> bool),
        entry!(0x00c6_6fb0, bhk_pick_data_get_ni_av_object(Ptr) -> Ptr),
        entry!(0x00c6_7110, bhkworld_set_sp_world_object(Ptr, u32)),
        entry!(0x00c6_7130, bhkworld_invoke_sp_world_object(Ptr, Ptr)),
        entry!(0x00c6_7150, bhkworld_set_sp_world_object_2(Ptr, Ptr)),
        entry!(0x00c6_7180, bhkworld_set_sp_world_object_3(Ptr, Ptr)),
        entry!(0x00c6_71b0, bhkworld_invoke_sp_world_object_2(Ptr, Ptr)),
        entry!(0x00c6_7240, bhkworld_invoke_sp_world_object_3(Ptr, Ptr)),
        entry!(0x00c6_8990, bhkworld_initialize_sp_world_object(Ptr, Ptr)),
        entry!(0x00c6_89c0, bhkworld_set_sp_world_object_4(Ptr, u32)),
        entry!(0x00c6_b730, bhk_ni_collision_object_register_streamables(Ptr, Ptr) -> u8),
        entry!(0x00c6_b760, bhk_ni_collision_object_is_equal(Ptr, Ptr) -> u8),
        entry!(
            0x00c6_c0e0,
            bhknicollisionobject_invoke_world_object_set_flag(Ptr, u32)
        ),
        entry!(0x00c7_48b0, initialize_offset(u32)),
        entry!(0x00c7_4e70, hka_raycast_interface_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00c7_61f0, bhkragdollcontroller_initialize_offset(Ptr, Ptr) -> Ptr),
        entry!(0x00c7_6320, bhkragdollcontroller_get_offset(Ptr) -> u32),
        entry!(0x00c7_a8b0, bhk_ragdoll_share_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c7_be90, bhkragdollcontroller_allocate() -> u32),
        entry!(
            0x00c7_f970,
            bhkutilfunctions_update_copy_elements(Ptr, u32, u32)
        ),
        entry!(0x00c7_f9e0, bhkutilfunctions_construct(Ptr, u32) -> u32),
        entry!(0x00c7_fa70, bhk_stiff_spring_constraint_scalar_deleting_destructor(Ptr, u32) -> u32),
        entry!(0x00c8_0240, do_thread_shutdown(Ptr)),
        entry!(0x00c8_4dc0, bhk_shape_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c8_4df0, bhk_shape_copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c8_4e50, bhk_shape_link(Ptr, u32)),
        entry!(0x00c8_4e80, bhk_shape_calc_mass(Ptr, Ptr) -> bool),
        entry!(0x00c8_4f10, bhkshape_get_slot(Ptr, i32) -> u32),
        entry!(0x00c8_55f0, invoke_sort_range(Ptr)),
        entry!(0x00c8_5690, hk_memory_router_easy_alloc(u32, u32) -> u32),
        entry!(0x00c8_6480, hkp_motion_set_mass_inv(Ptr, u32)),
        entry!(0x00c8_6490, hkp_motion_approx_transform_at(Ptr, u32, u32)),
        entry!(0x00c8_7650, bhk_serializable_load_binary(Ptr, Ptr)),
        entry!(0x00c8_7670, bhk_serializable_link_object(Ptr, Ptr)),
        entry!(0x00c8_76a0, bhk_serializable_kill(Ptr)),
        entry!(0x00c8_7760, bhk_serializable_seth_k_object(Ptr, u32)),
        entry!(0x00c8_7c50, bhk_ref_object_set_hk_object(Ptr, u32)),
        entry!(0x00c8_7dc0, bhk_ref_object_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c8_8380, weaponobject_construct(u32, u32) -> u32),
        entry!(0x00c8_8410, bhk_limited_hinge_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c8_8a20, weapon_object_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c8_a7e0, bhk_binary_action_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c8_ccc0, bhk_rigid_body_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c8_cce0, bhkrigidbody_get_limit(Ptr) -> bool),
        entry!(0x00c9_03e0, hkreferencedobject_update_in_order() -> u32),
        entry!(0x00c9_0410, set_lock_mode(u32)),
        entry!(0x00c9_0880, delete_critical_section_destruct(Ptr, u8) -> Ptr),
        entry!(
            0x00c9_95f0,
            hkdebugdisplay_update_enter_critical_section(Ptr)
        ),
        entry!(0x00c9_9eb0, hk_debug_display_constructor(Ptr) -> Ptr),
        entry!(0x00c9_9f10, hk_debug_display_destructor(Ptr)),
        entry!(0x00c9_9f80, hkdebugdisplay_update_in_order() -> u32),
        entry!(
            0x00c9_a5e0,
            bhk_entity_listener_entity_removed_callback(Ptr, u32)
        ),
        entry!(0x00c9_ae80, bhkextradata_destruct(Ptr, u32) -> Ptr),
        entry!(0x00c9_c380, hkpentity_get_offset(Ptr) -> i32),
        entry!(0x00c9_cce0, hkp_entity_construct(Ptr, u32) -> Ptr),
        entry!(0x00c9_d4c0, bhk_entity_kill(Ptr) -> u32),
        entry!(0x00c9_d590, bhk_entity_remove(Ptr) -> u8),
        entry!(0x00c9_d5d0, bhk_entity_update_c_filter(Ptr)),
        entry!(0x00c9_d600, bhkentity_invoke_entity_deactivate(Ptr)),
        entry!(0x00c9_d620, bhk_entity_destruct(Ptr)),
        entry!(0x00c9_d890, hkp_shape_container_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x00c9_e340, hkp_convex_transform_shape_base_ctor(Ptr, u32, f32, Ptr, u32) -> Ptr),
        entry!(0x00c9_ea90, hkpshapephantom_construct(Ptr, u32) -> Ptr),
        entry!(0x00c9_ef30, bhksimpleshapephantom_construct() -> Ptr),
        entry!(0x00c9_f420, bhk_phantom_remove(Ptr) -> u8),
        entry!(0x00c9_f460, bhk_phantom_update_c_filter(Ptr)),
        entry!(0x00ca_06d0, bhksphereshape_construct() -> Ptr),
        entry!(0x00ca_0ca0, hka_ragdoll_raycast_interface_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00ca_3980, hk_packed_ni_tri_strips_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ca_5310, bhkpackednitristripsshape_get_offset(Ptr) -> f32),
        entry!(0x00ca_5340, bhk_packed_ni_tri_strips_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ca_6620, bhknitristripsshape_get_offset(Ptr) -> f32),
        entry!(0x00ca_6650, bhk_ni_tri_strips_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ca_98e0, bhkmalleableconstraint_read_global_max_linear_impulse() -> f32),
        entry!(0x00ca_9920, bhk_malleable_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ca_9aa0, ahkp_malleable_constraint_data_construct(Ptr) -> Ptr),
        entry!(
            0x00ca_9e50,
            hk_malleable_constraint_cinfo_set_wrapped_constraint_data(Ptr, u32)
        ),
        entry!(0x00ca_c910, hkp_character_proxy_get_position(Ptr) -> Ptr),
        entry!(0x00ca_c950, hkp_character_proxy_get_linear_velocity(Ptr) -> Ptr),
        entry!(0x00cb_0a60, hk_string_ptr_hk_string_ptr(Ptr) -> Ptr),
        entry!(0x00cb_0a80, hk_string_ptr_get_length(Ptr) -> i32),
        entry!(0x00cb_0db0, hk_monitor_stream_init()),
        entry!(0x00cb_0df0, hk_monitor_stream_quit(Ptr)),
        entry!(0x00cb_10b0, hk_string_str_ncpy(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00cb_15a0, hk_stream_reader_tell(Ptr) -> i32),
        entry!(0x00cb_15e0, hk_stream_writer_tell(Ptr) -> i32),
        entry!(0x00cb_1600, hk_err_stream_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x00cb_17e0, hk_map_base_u32_get_mem_size(Ptr) -> u32),
        entry!(0x00cb_2ff0, bhk_rigid_body_t_destructor(Ptr)),
        entry!(
            0x00cb_3da0,
            hkp_world_operation_util_remove_constraint_from_critical_locked_island(Ptr, Ptr)
        ),
        entry!(
            0x00cb_4740,
            hkp_world_operation_util_remove_entity_si(Ptr, Ptr)
        ),
        entry!(0x00cb_7460, hkpworldoperationutil_get_offset(Ptr, u32) -> u32),
        entry!(0x00cb_7640, bhkspcollisionobject_construct() -> Ptr),
        entry!(0x00cb_8480, bhk_orient_hinged_body_action_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cb_8ab0, hkp_limited_hinge_constraint_data_get_notified_body_index(Ptr) -> u32),
        entry!(
            0x00cb_8ac0,
            hkp_limited_hinge_constraint_data_set_motor(Ptr, Ptr)
        ),
        entry!(0x00cb_8b40, hk_referenced_object_destruct(Ptr)),
        entry!(0x00cb_9b60, bhk_ball_and_socket_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cb_9c10, bhk_ragdoll_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cb_a6d0, bhk_ragdoll_template_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cb_b130, bhk_ragdoll_template_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x00cb_b1b0,
            hkp_mouse_spring_action_set_max_relative_force(Ptr, u32)
        ),
        entry!(0x00cb_b990, hk_base_system_quit_thread() -> u32),
        entry!(0x00cb_b9c0, hkbasesystem_install_table_and_call() -> u32),
        entry!(0x00cb_d960, initialize_globals_callback_word()),
        entry!(0x00cb_e1d0, hkp_hinge_constraint_data_get_notified_body_index(Ptr) -> u32),
        entry!(0x00cb_f1b0, hk_memory_allocator_buf_alloc(Ptr, Ptr) -> u32),
        entry!(0x00cb_f6e0, hkp_phantom_overlap_listener_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cc_0080, hkostream_query_string_length(Ptr, Ptr) -> u32),
        entry!(0x00cc_00b0, hk_ostream_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00cc_00e0, hk_ostream_destruct(Ptr)),
        entry!(0x00cc_0470, hkostream_get_offset(Ptr, Ptr, u32) -> u32),
        entry!(
            0x00cc_04a0,
            hk_ostream_calc_content_statistics(Ptr, Ptr, u32)
        ),
        entry!(0x00cc_04d0, hk_ostream_construct_2(Ptr, u32) -> Ptr),
        entry!(0x00cc_05a0, hk_ostream_shl_ov6(Ptr, Ptr) -> Ptr),
        entry!(0x00cc_05f0, hkostream_get_offset_2(Ptr, Ptr) -> Ptr),
        entry!(0x00cc_0680, hk_memory_track_stream_writer_tell(Ptr) -> u32),
        entry!(0x00cc_1ef0, bhkextradata_query_heap_allocate() -> u32),
        entry!(0x00cc_1f60, bhk_extra_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cc_2b40, bhk_spring_action_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cc_3300, bhk_motor_action_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cc_39b0, bhk_dashpot_action_destructor(Ptr)),
        entry!(0x00cc_3a30, bhk_dashpot_action_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cc_5e60, bhk_ragdoll_limits_constraint_destructor(Ptr)),
        entry!(0x00cc_5f10, bhk_ragdoll_limits_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cc_66b0, bhk_ragdoll_constraint_destruct(Ptr)),
        entry!(0x00cc_74e0, bhk_prismatic_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cc_7da0, bhk_generic_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cc_7e50, bhk_fixed_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cc_8500, bhk_hinge_limits_constraint_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cc_9d00, bhkmoppbvtreeshape_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00cc_b160, bhk_height_field_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cc_b180, bhk_plane_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cc_b1b0, bhk_plane_shape_copy_cinfo(Ptr, Ptr)),
        entry!(0x00cc_ba20, bhk_extended_mesh_shape_data_is_equal(Ptr, u32) -> bool),
        entry!(0x00cc_ba30, bhk_extended_mesh_shape_register_streamables(Ptr, u32) -> u32),
        entry!(0x00cc_ba50, bhk_extended_mesh_shape_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00cc_ba70, bhk_extended_mesh_shape_q_sub_material(Ptr, u32) -> u32),
        entry!(0x00cc_c420, bhk_extended_mesh_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cc_cfb0, bhk_extended_mesh_shape_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cd_0740, hk_free_list_memory_system_main_init(Ptr, Ptr, u32) -> u32),
        entry!(0x00cd_1e70, hkp_world_deletion_listener_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cd_1e90, hkp_action_listener_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cd_1eb0, hkp_constraint_listener_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cd_2870, hk_process_context_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x00cd_2b00,
            hkp_world_object_calc_content_statistics(Ptr, Ptr, u32)
        ),
        entry!(0x00cd_2c50, hkpworldobject_construct(Ptr, u32) -> Ptr),
        entry!(0x00cd_2ce0, hkp_world_object_construct(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00cd_2d80, hkp_collidable_hkp_collidable(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00cd_3f90, construct(u32) -> u32),
        entry!(0x00cd_8160, hkp_sphere_shape_construct(Ptr, f32) -> Ptr),
        entry!(0x00cd_8a10, hka_foot_placement_ik_solver_input_input(Ptr) -> Ptr),
        entry!(
            0x00cd_f620,
            hkp_malleable_constraint_data_get_constraint_info(Ptr, Ptr)
        ),
        entry!(
            0x00cd_f650,
            hkp_malleable_constraint_data_get_runtime_info(Ptr, u32, u32)
        ),
        entry!(0x00cd_f690, hkp_malleable_constraint_data_is_valid(Ptr, u32) -> u32),
        entry!(0x00cd_f710, hkpmalleableconstraintdata_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00cd_f760, hkpmalleableconstraintdata_destruct(Ptr, u32) -> Ptr),
        entry!(0x00ce_00f0, hk_math_query_atan2_approximation(f32, f32) -> f32),
        entry!(
            0x00ce_26f0,
            hkaragdollinstance_invoke_pose_from_current_bodies(Ptr, Ptr)
        ),
        entry!(0x00cf_0930, bhk_stream_swap_hk_array(u32, i32, Ptr)),
        entry!(
            0x00cf_1480,
            hk_swept_transform_util_set_time_information(f32, f32, Ptr)
        ),
        entry!(
            0x00cf_2ae0,
            hkp_aabb_phantom_calc_content_statistics(Ptr, Ptr, u32)
        ),
        entry!(0x00cf_3070, set_priority(Ptr, u8)),
        entry!(0x00cf_3090, entity_removed_callback(Ptr, Ptr)),
        entry!(0x00cf_3ea0, construct_instance(Ptr, u32, u32, u32, u8) -> Ptr),
        entry!(0x00cf_43b0, construct_2(u32) -> u32),
        entry!(0x00cf_4ca0, hkpbinaryaction_invoke_add_reference(Ptr)),
        entry!(
            0x00cf_4cc0,
            hkp_binary_action_entity_removed_callback(Ptr, u32)
        ),
        entry!(0x00cf_4ce0, hkp_binary_action_set_entity_a(Ptr, u32)),
        entry!(0x00cf_4d30, hkp_binary_action_set_entity_b(Ptr, u32)),
        entry!(0x00cf_4de0, hkp_binary_action_destruct(Ptr)),
        entry!(0x00cf_56f0, construct_3(Ptr, u32) -> Ptr),
        entry!(0x00cf_57e0, destruct(Ptr, u8) -> Ptr),
        entry!(0x00cf_5830, get_offset(Ptr) -> i32),
        entry!(0x00cf_58c0, calc_content_statistics(Ptr, Ptr, u32)),
        entry!(0x00cf_5e50, hkp_transform_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(
            0x00cf_5fe0,
            hk_statistics_collector_util_add_cstring(u32, u32, u32)
        ),
        entry!(0x00cf_61c0, hk_statistics_collector_util_get_array_element_size(u32) -> i32),
        entry!(0x00cf_6d20, set_offset(Ptr)),
        entry!(0x00cf_74b0, get_step(Ptr, Ptr) -> u32),
        entry!(0x00cf_8730, hkp_simulation_step_delta_time(Ptr, f32) -> u32),
        entry!(0x00cf_87c0, hkp_simulation_construct(Ptr, u32) -> Ptr),
        entry!(
            0x00cf_a430,
            hkp_simulation_reset_collision_information_for_entities(Ptr, u32, i32, u32, u8)
        ),
        entry!(0x00cf_cb80, object_get(u16, u16) -> u16),
        entry!(
            0x00cf_ce30,
            hkp_simple_constraint_contact_mgr_confirm_toi(Ptr, Ptr, f32, u32)
        ),
        entry!(
            0x00cf_d5e0,
            hkp_simple_constraint_contact_mgr_calc_content_statistics(Ptr, Ptr, u32)
        ),
        entry!(
            0x00cf_da50,
            hkp_simple_contact_constraint_data_destructor(Ptr)
        ),
        entry!(
            0x00d0_1a80,
            hkp_collidable_bounding_volume_data_deallocate(Ptr)
        ),
        entry!(
            0x00d0_1ae0,
            hkp_collidable_bounding_volume_data_allocate(Ptr, u32)
        ),
        entry!(0x00d0_1ce0, hkpworldmemoryutil_get_offset(Ptr) -> u32),
        entry!(0x00d0_2220, hkpmultithreadedsimulation_get_offset(u32, u32, u32) -> u32),
        entry!(0x00d0_4300, mt_entity_entity_broad_phase_listener_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d0_4440, hkjobqueue_get_offset(Ptr) -> u32),
        entry!(0x00d0_6d50, get_slot(Ptr, Ptr) -> u32),
        entry!(0x00d0_6d90, hk_statistics_collector_get_referenced_object_size(Ptr, u32) -> u32),
        entry!(0x00d0_6f80, hk_statistics_collector_get_allocated_size(u32, u32) -> u32),
        entry!(
            0x00d0_70c0,
            hkp_simulation_island_add_constraint_to_critical_locked_island(Ptr, Ptr)
        ),
        entry!(
            0x00d0_70e0,
            hkp_simulation_island_remove_constraint_from_critical_locked_island(Ptr, Ptr)
        ),
        entry!(
            0x00d0_7100,
            hkp_simulation_island_add_callback_request(Ptr, Ptr, u8)
        ),
        entry!(0x00d0_81f0, hkplinkedcollidable_get_offset(u32, u32) -> u32),
        entry!(0x00d0_8390, set_count_and_return_byte_size(Ptr, u32) -> u32),
        entry!(0x00d0_83a0, initialize_offset_2(Ptr, u32)),
        entry!(0x00d0_83e0, query_read_word_at_88(Ptr) -> u32),
        entry!(0x00d0_8400, hkp_world_object_set_tree_data(Ptr, u16)),
        entry!(0x00d0_a1a0, construct_4(Ptr, u8) -> Ptr),
        entry!(0x00d0_a2b0, set_offset_2(Ptr, Ptr)),
        entry!(0x00d0_a340, update_offset(Ptr, u32)),
        entry!(0x00d0_a360, update_offset_2(Ptr, Ptr)),
        entry!(0x00d0_a4f0, hk_kd_tree_destruct(Ptr)),
        entry!(0x00d0_ad90, set_offset_3(Ptr, u8)),
        entry!(0x00d0_ae30, invoke_part_call(Ptr, u32)),
        entry!(
            0x00d0_b230,
            hkp_default_world_maintenance_mgr_init(Ptr, Ptr)
        ),
        entry!(0x00d0_b250, hkpdefaultworldmaintenancemgr_construct(Ptr) -> Ptr),
        entry!(0x00d0_b5d0, hkpbroadphaseborder_get_offset(u32, u32) -> u32),
        entry!(0x00d0_bc20, hkpcontinuoussimulation_get_event_flags(u32, u32, u32) -> u32),
        entry!(0x00d0_bc60, hkpcontinuoussimulation_get_step(Ptr, Ptr, Ptr) -> u32),
        entry!(
            0x00d0_c8d0,
            hkp_continuous_simulation_calc_content_statistics(Ptr, u32, u32)
        ),
        entry!(
            0x00d1_0860,
            hkp_entity_entity_broad_phase_listener_remove_collision_pair(Ptr, Ptr)
        ),
        entry!(0x00d1_1620, get_num_objects(Ptr) -> i32),
        entry!(0x00d1_1630, get_aabb_cache_size(Ptr) -> i32),
        entry!(0x00d1_9d70, hkp3axissweep_get(u16, u16) -> u16),
        entry!(
            0x00d1_df70,
            hkp_keyframed_rigid_motion_set_stored_motion(Ptr, Ptr)
        ),
        entry!(0x00d1_dff0, hkp_keyframed_rigid_motion_destruct(Ptr)),
        entry!(0x00d1_e810, hkp_box_motion_set_inertia_inv_local(Ptr, Ptr)),
        entry!(
            0x00d1_f620,
            hkp_simple_shape_phantom_calc_content_statistics(Ptr, u32, u32)
        ),
        entry!(
            0x00d2_1a30,
            hkp_constraint_data_add_instance(Ptr, Ptr, Ptr, u32)
        ),
        entry!(0x00d2_1de0, hkpconstraintatom_initialize_offset(Ptr, u32) -> Ptr),
        entry!(0x00d2_2d70, hk_display_capsule_build_geometry(Ptr)),
        entry!(0x00d2_6210, nearest_hit_collector_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d2_68b0, calc_size_for_spu(Ptr, u32, u32) -> i32),
        entry!(0x00d2_6ae0, get_aabb_impl(Ptr, Ptr, f32, Ptr)),
        entry!(0x00d2_6b00, cast_ray_impl(Ptr, u32, u32, u32) -> u32),
        entry!(0x00d2_73f0, hk_buffered_stream_writer_tell(Ptr) -> i32),
        entry!(
            0x00d2_7420,
            hk_buffered_stream_writer_calc_content_statistics(Ptr, u32, u32)
        ),
        entry!(0x00d2_7460, hk_buffered_stream_writer_hk_buffered_stream_writer(Ptr, u32, u32) -> Ptr),
        entry!(0x00d2_74c0, hk_buffered_stream_writer_hk_buffered_stream_writer_ov2(Ptr, u32, u32, u8) -> Ptr),
        entry!(0x00d2_7ec0, update_small_array_grow(Ptr, u32, Ptr, u32)),
        entry!(0x00d2_b1f0, entity_removed_callback_2(Ptr, u32)),
        entry!(
            0x00d2_b210,
            hkpunaryaction_update_world_detach_entity(Ptr, Ptr)
        ),
        entry!(0x00d2_b260, hkp_unary_action_hkp_unary_action(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00d2_b2b0, hkp_unary_action_destructor(Ptr)),
        entry!(0x00d2_b360, query_argument(u32, u32) -> u32),
        entry!(0x00d2_b3b0, hk_default_error_is_enabled(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00d2_b5c0, hk_default_error_set_enabled(Ptr, u32, u8)),
        entry!(0x00d2_b640, hkdefaulterror_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x00d2_b6b0, hk_default_error_destruct(Ptr)),
        entry!(0x00d2_b790, hk_socket_reader_adapter_is_ok(u32, u32) -> u32),
        entry!(0x00d2_b800, hk_socket_writer_adapter_is_ok(u32, u32) -> u32),
        entry!(0x00d2_b820, hksocket_construct() -> u32),
        entry!(0x00d2_b8c0, hk_socket_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d2_bb10, hk_buffered_stream_reader_mark_supported(Ptr, u32) -> u32),
        entry!(0x00d2_bb20, hk_buffered_stream_reader_set_mark(Ptr, u32) -> bool),
        entry!(0x00d2_bb40, hk_buffered_stream_reader_rewind_to_mark(Ptr) -> u32),
        entry!(0x00d2_bb60, hk_buffered_stream_reader_seek_tell_supported(Ptr, u32) -> u32),
        entry!(0x00d2_bb80, hk_buffered_stream_reader_seek(Ptr, u32, u32) -> u32),
        entry!(0x00d2_bba0, hk_buffered_stream_reader_tell(Ptr) -> i32),
        entry!(0x00d2_bbd0, construct_stream_buffer(Ptr, u32) -> Ptr),
        entry!(0x00d2_bc10, destruct_stream_buffer(Ptr)),
        entry!(0x00d2_bcd0, hk_stdio_stream_reader_read(Ptr, u32, u32) -> i32),
        entry!(0x00d2_bd30, hk_stdio_stream_reader_seek(Ptr, u32, u32) -> u32),
        entry!(0x00d2_bd60, hkstdiostreamreader_construct(Ptr, u32) -> Ptr),
        entry!(0x00d2_bda0, hk_base_object_destruct(Ptr)),
        entry!(0x00d2_bdd0, hk_seekable_stream_reader_set_mark(Ptr, u32) -> bool),
        entry!(0x00d2_bdf0, hk_seekable_stream_reader_rewind_to_mark(Ptr) -> u32),
        entry!(0x00d2_be30, hkstdiostreamwriter_initialize(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00d2_bec0, hk_stdio_stream_writer_flush(Ptr) -> i32),
        entry!(0x00d2_bed0, hk_stdio_stream_writer_is_ok(Ptr, Ptr) -> Ptr),
        entry!(0x00d2_bf00, hk_stdio_stream_writer_seek(Ptr, i32, i32) -> u32),
        entry!(0x00d2_c000, hk_thread_memory_buf_alloc(Ptr, Ptr) -> u32),
        entry!(
            0x00d2_c0f0,
            hk_thread_memory_get_memory_statistics(Ptr, u32)
        ),
        entry!(0x00d2_c3a0, hkthreadmemory_initialize_offset(Ptr, u32, u32)),
        entry!(0x00d2_c670, hk_thread_memory_can_alloc_total(Ptr, u32) -> u32),
        entry!(0x00d2_c6d0, hk_thread_memory_buf_realloc(Ptr, u32, i32, Ptr) -> u32),
        entry!(0x00d2_dbe0, destruct_2(Ptr, u8) -> Ptr),
        entry!(0x00d2_dc10, hkp_simple_closest_contact_collector_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00d2_dc40, hkp_symmetric_agent_flip_body_collector_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d2_dda0, hkp_bv_tree_stream_agent_cleanup(Ptr, u32)),
        entry!(
            0x00d2_ddf0,
            hkp_bv_tree_stream_agent_warp_time(Ptr, f32, f32, u32)
        ),
        entry!(
            0x00d2_de90,
            hkp_bv_tree_stream_agent_calc_content_statistics(Ptr, Ptr, u32)
        ),
        entry!(0x00d2_f240, hkpmoppagent_install_table_and_call(u32, u32, u32, u32) -> u32),
        entry!(0x00d2_f380, hkpmoppagent_destruct(Ptr)),
        entry!(0x00d3_2ae0, calc_statistics(u32, Ptr, u32, Ptr)),
        entry!(0x00d3_2b20, hkpconvexlistagent3_query_invalidate_tim(u32, Ptr, u32) -> u32),
        entry!(0x00d3_2b40, hkpconvexlistagent3_query_warp_time(u32, Ptr, u32, u32, u32) -> u32),
        entry!(0x00d3_2b70, hkpconvexlistagent3_update_predicate_create(u32, u32, Ptr) -> u32),
        entry!(0x00d3_2ba0, hkpconvexlistagent3_query_predicate_destroy(u32, Ptr, u32, u32, u32) -> u32),
        entry!(0x00d3_2be0, hkpconvexlistagent3_query_predicate_slot_0_c(u32, Ptr, u32) -> u32),
        entry!(0x00d3_2c00, hkpconvexlistagent3_query_predicate_slot_10(u32, Ptr, u32) -> u32),
        entry!(0x00d3_2c20, hkpconvexlistagent3_query_predicate_slot_14(u32, Ptr, u32) -> u32),
        entry!(0x00d3_3210, cleanup(Ptr) -> u32),
        entry!(0x00d3_3220, reserve_contact_points(Ptr, u32) -> u32),
        entry!(0x00d3_3230, remove_contact_point(Ptr, u32, u32) -> u32),
        entry!(0x00d3_3240, process_contact(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00d3_3250, remove_toi(Ptr, u32, u32) -> u32),
        entry!(0x00d3_4900, hkpconvexlistagent_destruct(Ptr, u32) -> Ptr),
        entry!(
            0x00d3_4d30,
            hkp_collection_collection_agent3_calc_statistics(u32, u32, u32, Ptr)
        ),
        entry!(0x00d3_6820, hkp_list_agent_cleanup(Ptr, u32)),
        entry!(0x00d3_6f50, hkp_list_agent_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d3_90a0, update_fill_from_shape(u32, u32, u32) -> u32),
        entry!(0x00d3_98c0, install_table_and_call(u32, u32, u32, u32) -> u32),
        entry!(0x00d3_b380, install_table_and_call_2(u32, u32, u32, u32) -> u32),
        entry!(0x00d3_c380, install_table_and_call_3(u32, u32, u32, u32) -> u32),
        entry!(0x00d3_c3c0, hkp_sphere_box_agent_cleanup(u32, u32) -> u32),
        entry!(0x00d3_c400, hkpsphereboxagent_install_table_and_call(u32, u32, u32, u32) -> u32),
        entry!(0x00d3_d1a0, install_table_and_call_4(u32, u32, u32, u32) -> u32),
        entry!(0x00d3_d200, hkp_sphere_triangle_agent_cleanup(Ptr, u32)),
        entry!(0x00d3_d240, hkpspheretriangleagent_install_table_and_call(u32, u32, u32, u32) -> u32),
        entry!(0x00d3_e270, install_table_and_call_5(u32, u32, u32, u32) -> u32),
        entry!(0x00d3_e2b0, hkp_sphere_capsule_agent_cleanup(Ptr, u32)),
        entry!(0x00d3_e2f0, hkpspherecapsuleagent_install_table_and_call(u32, u32, u32, u32) -> u32),
        entry!(0x00d3_f620, install_table_and_call_6(u32, u32, u32, u32) -> u32),
        entry!(0x00d3_f660, hkp_sphere_sphere_agent_cleanup(Ptr, u32)),
        entry!(0x00d3_fdf0, query_step(u32, u32, u32) -> u32),
        entry!(0x00d4_0b90, hkppredgskcylinderagent3_update_offset(u32, u32, u32) -> u32),
        entry!(0x00d4_1f50, hkp_gskf_agent_construct(u32, u32, u32, u32) -> Ptr),
        entry!(0x00d4_29c0, hkp_transform_agent_cleanup(Ptr, u32)),
        entry!(
            0x00d4_29e0,
            hkp_transform_agent_calc_content_statistics(Ptr, Ptr, u32)
        ),
        entry!(0x00d4_2a00, hkp_transform_agent_invalidate_tim(Ptr, u32)),
        entry!(
            0x00d4_2a10,
            hkp_transform_agent_warp_time(Ptr, f32, f32, u32)
        ),
        entry!(0x00d4_2a40, hkp_transform_agent_remove_point(Ptr, u32)),
        entry!(0x00d4_2a50, hkp_transform_agent_commit_potential(Ptr, u32)),
        entry!(0x00d4_2a60, hkp_transform_agent_create_zombie(Ptr, u32)),
        entry!(0x00d4_50f0, hkp_multi_sphere_agent_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d4_5230, hkp_bv_agent_cleanup(Ptr, u32)),
        entry!(0x00d4_5270, hkp_bv_agent_invalidate_tim(Ptr, u32)),
        entry!(0x00d4_52a0, hkp_bv_agent_warp_time(Ptr, f32, f32, u32)),
        entry!(0x00d4_52f0, hkp_bv_agent_remove_point(Ptr, u32)),
        entry!(0x00d4_5310, hkp_bv_agent_commit_potential(Ptr, u32)),
        entry!(0x00d4_5330, hkp_bv_agent_create_zombie(Ptr, u32)),
        entry!(
            0x00d4_6770,
            array_stream_writer_calc_content_statistics(Ptr, Ptr, u32)
        ),
        entry!(0x00d4_6c80, memory_track_stream_reader_skip(Ptr, u32) -> u32),
        entry!(0x00d4_6ca0, memory_track_stream_reader_is_ok(Ptr, u32) -> u32),
        entry!(0x00d4_6ee0, hkclass_get_offset(Ptr, i32) -> u32),
        entry!(0x00d4_6f80, hk_class_get_declared_member(Ptr, i32) -> u32),
        entry!(0x00d4_7750, copy_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00d4_7770, hk_ref_variant_set(Ptr, Ptr, u32)),
        entry!(0x00d4_77a0, hk_ref_variant_get_class(Ptr) -> u32),
        entry!(
            0x00d4_77c0,
            hk_builtin_type_registry_add_type(u32, u32, u32)
        ),
        entry!(0x00d4_7820, hkbuiltintyperegistry_initialize_globals() -> u32),
        entry!(
            0x00d4_7aa0,
            hk_dynamic_class_name_registry_register_class(Ptr, u32, u32)
        ),
        entry!(0x00d4_7fa0, hk_string_ptr_release(Ptr) -> u32),
        entry!(0x00d4_81d0, hk_root_level_container_named_variant_named_variant(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00d4_83a0, hk_binary_tagfile_is_binary_magic(u32, u32, u32) -> u32),
        entry!(0x00d4_9350, hk_string_ptr_operator_ov3(Ptr, u32) -> bool),
        entry!(0x00d4_93e0, forwarding_packfile_listerer_wrap_object(Ptr, u32, u32, u32) -> u32),
        entry!(0x00d4_95a0, install_table(Ptr, u32) -> u32),
        entry!(0x00d4_96b0, hkp_storage_sampled_height_field_shape_calc_size_for_spu(u32, u32, u32) -> u32),
        entry!(0x00d4_96d0, hkpstoragesampledheightfieldshape_destruct(Ptr)),
        entry!(0x00d4_bd60, hk_array_install_table_and_call(Ptr)),
        entry!(0x00d4_d340, hkp_spring_action_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00d4_d7f0, hkp_motor_action_clone(Ptr, Ptr, Ptr) -> u32),
        entry!(
            0x00d4_de50,
            hkp_breakable_constraint_data_get_constraint_info(Ptr, Ptr)
        ),
        entry!(
            0x00d4_de80,
            hkp_breakable_constraint_data_get_runtime_info(Ptr, u32, Ptr)
        ),
        entry!(0x00d4_dea0, hkp_breakable_constraint_data_is_valid(Ptr, u32) -> u32),
        entry!(
            0x00d4_e580,
            hkp_wheel_constraint_data_get_runtime_info(Ptr, u8, u32)
        ),
        entry!(0x00d4_f850, prismatic_set_motor(Ptr, Ptr)),
        entry!(0x00d4_f8d0, destroy_prismatic_constraint_data(Ptr)),
        entry!(0x00d5_0c00, hkpgenericconstraintdata_construct(Ptr, u32) -> Ptr),
        entry!(
            0x00d5_3cf0,
            hkp_ball_socket_chain_data_get_runtime_info(Ptr, u8, Ptr)
        ),
        entry!(0x00d5_3d90, hkp_ball_socket_chain_data_construct(Ptr) -> Ptr),
        entry!(0x00d5_3e30, hkpballsocketchaindata_destruct(Ptr)),
        entry!(0x00d5_4200, hkp_ball_and_socket_constraint_data_get_notified_body_index(Ptr) -> u32),
        entry!(
            0x00d5_4300,
            hkp_mopp_bv_tree_shape_calc_content_statistics(Ptr, Ptr, u32)
        ),
        entry!(0x00d5_43e0, hkpmoppbvtreeshape_destruct(Ptr)),
        entry!(0x00d5_4420, get_aabb_impl_2(Ptr, u32, f32, u32)),
        entry!(0x00d5_48f0, hk_mopp_bv_tree_shape_base_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d5_52c0, plane_shape_get_aabb_impl(Ptr, u32, f32, u32)),
        entry!(0x00d5_54a0, update_count_child_shapes(Ptr) -> i32),
        entry!(
            0x00d5_6040,
            hkpextendedmeshshape_invoke_calc_aabb(Ptr, u32, f32, u32)
        ),
        entry!(0x00d5_9710, hkpconvexverticesshape_construct(Ptr, f32) -> Ptr),
        entry!(0x00d5_9830, hkpconvexverticesshape_construct_2(Ptr, u32) -> Ptr),
        entry!(0x00d5_d720, hkp_convex_transform_shape_get_num_collision_spheres_impl(Ptr) -> u32),
        entry!(
            0x00d5_d730,
            hkp_convex_transform_shape_calc_content_statistics(Ptr, u32, u32)
        ),
        entry!(0x00d5_e070, hkp_tri_sampled_height_field_bv_tree_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d5_e0f0, get_offset_3(Ptr) -> u32),
        entry!(0x00d5_e2e0, get_offset_4(Ptr, i32) -> i32),
        entry!(0x00d5_e8a0, hk_solver_allocator_can_alloc_single_block(Ptr, i32) -> bool),
        entry!(
            0x00d5_e8c0,
            hk_solver_allocator_get_memory_statistics(Ptr, u32)
        ),
        entry!(
            0x00d5_e8f0,
            hk_solver_allocator_reset_peak_memory_statistics(Ptr)
        ),
        entry!(0x00d5_e960, hk_solver_allocator_set_buffer(Ptr, u32, u32)),
        entry!(0x00d5_ee60, hk_leak_detect_allocator_get_memory_statistics(Ptr, u32) -> u32),
        entry!(0x00d5_ee70, hk_leak_detect_allocator_get_allocated_size(Ptr, u32, u32) -> u32),
        entry!(0x00d5_f640, destruct_3(Ptr, u32)),
        entry!(
            0x00d5_fc70,
            hkfreelistallocator_update_free_list_clear(Ptr, u32)
        ),
        entry!(0x00d6_03f0, hk_system_memory_block_server_recommend_size(Ptr, u32) -> u32),
        entry!(0x00d6_0420, hk_system_memory_block_server_allocate(Ptr, u32, Ptr) -> u32),
        entry!(0x00d6_0460, hk_system_memory_block_server_free(Ptr, Ptr, u32) -> u32),
        entry!(0x00d6_0480, hk_system_memory_block_server_get_total_available_memory(Ptr) -> i32),
        entry!(0x00d6_04a0, hk_system_memory_block_server_set_memory_limit(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00d6_04e0, hk_system_memory_block_server_critical_alloc(Ptr, u32) -> u32),
        entry!(0x00d6_04f0, hk_system_memory_block_server_critical_free(Ptr, Ptr, u32) -> u32),
        entry!(0x00d6_0500, hkfreelistmemorysystem_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x00d6_07b0, hk_oarchive_write_raw(Ptr, Ptr, u32) -> u32),
        entry!(0x00d6_07e0, hk_oarchive_is_ok(Ptr, u32) -> u32),
        entry!(0x00d6_0860, hkoarchive_construct(Ptr, u32, u8) -> Ptr),
        entry!(0x00d6_08a0, hkoarchive_construct_2(Ptr, u32, u32, u8) -> Ptr),
        entry!(0x00d6_0b40, construct_5(Ptr, u32, u8) -> Ptr),
        entry!(0x00d6_1240, hk_server_process_handler_query_factory_find_process(Ptr, u32) -> u32),
        entry!(0x00d6_1250, hk_server_process_handler_query_factory_process_name(Ptr, u32) -> u32),
        entry!(0x00d6_1480, query(Ptr, u32, u32, u32) -> i32),
        entry!(0x00d6_23a0, initialize(Ptr, Ptr) -> Ptr),
        entry!(0x00d6_2e20, hk_process_factory_update_in_order(u32) -> u32),
        entry!(0x00d6_2e60, hkp_welding_viewer_register_viewer()),
        entry!(0x00d6_3000, hkp_world_snapshot_viewer_register_viewer()),
        entry!(0x00d6_3210, hkp_world_snapshot_viewer_get_step(Ptr) -> u32),
        entry!(0x00d6_32c0, hkpworldmemoryviewer_update_in_order(u32) -> u32),
        entry!(0x00d6_3480, hkpvehicleviewer_invoke_entity_call_a(Ptr, u32)),
        entry!(0x00d6_3d60, hkpvehicleviewer_update_in_order(u32) -> u32),
        entry!(0x00d6_3da0, hkp_vehicle_viewer_register_viewer()),
        entry!(0x00d6_45f0, hkpswepttransformdisplayviewer_update_in_order(u32) -> u32),
        entry!(0x00d6_5180, hkpsimulationislandviewer_update_in_order(u32) -> u32),
        entry!(0x00d6_51c0, hkp_simulation_island_viewer_register_viewer()),
        entry!(0x00d6_52a0, hkp_shape_display_viewer_set_step(Ptr, u32)),
        entry!(0x00d6_5910, hkpshapedisplayviewer_update_in_order(u32) -> u32),
        entry!(0x00d6_5950, hkpshapedisplayviewer_initialize_globals() -> u32),
        entry!(0x00d6_6730, hkpphantomdisplayviewer_install_table_and_call() -> u32),
        entry!(0x00d6_6770, hkpphantomdisplayviewer_update_in_order(u32) -> u32),
        entry!(0x00d6_6af0, hk_process_factory_initialize_globals()),
        entry!(0x00d6_6b90, hkp_mouse_picking_viewer_construct(Ptr, Ptr) -> Ptr),
        entry!(
            0x00d6_6bf0,
            hkp_mouse_spring_action_set_mouse_position(Ptr, u32)
        ),
        entry!(0x00d6_6c10, hkp_mouse_picking_viewer_release_object(Ptr)),
        entry!(0x00d6_6c50, hkpmousepickingviewer_update_in_order(u32) -> u32),
        entry!(
            0x00d6_7970,
            invoke_world_add_post_simulation_listener(Ptr, Ptr)
        ),
        entry!(0x00d6_7ce0, hkp_toi_count_viewer_construct(Ptr, u32) -> Ptr),
        entry!(0x00d6_7d60, hkptoicountviewer_update_in_order(u32) -> u32),
        entry!(0x00d6_8270, hkptoicontactpointviewer_query_step(Ptr, Ptr) -> u32),
        entry!(0x00d6_82a0, hkptoicontactpointviewer_query_step_2(Ptr, Ptr) -> u32),
        entry!(0x00d6_86b0, hkptoicontactpointviewer_update_in_order(u32) -> u32),
        entry!(0x00d6_87c0, hk_process_factory_update_in_order_2(u32) -> u32),
        entry!(
            0x00d6_8800,
            hkp_inactive_contact_point_viewer_register_viewer()
        ),
        entry!(0x00d6_8890, hk_process_factory_update_in_order_3(u32) -> u32),
        entry!(0x00d6_8b90, hkpconvexradiusviewer_construct(Ptr, u32) -> Ptr),
        entry!(0x00d6_8e00, hkpconvexradiusviewer_update_in_order(u32) -> u32),
        entry!(0x00d6_8e40, hkp_convex_radius_viewer_register_viewer()),
        entry!(
            0x00d6_9200,
            hkp_constraint_viewer_invoke_world_add_post_simulation_listener(Ptr, u32)
        ),
        entry!(
            0x00d6_9230,
            hkp_constraint_viewer_invoke_world_remove_listener_second(Ptr, u32)
        ),
        entry!(0x00d6_99c0, hkpconstraintviewer_update_in_order(u32) -> u32),
        entry!(0x00d6_9a00, register_viewer()),
        entry!(0x00d6_a810, hkpmidphaseviewer_update_in_order(u32) -> u32),
        entry!(0x00d6_a850, hkp_midphase_viewer_register_viewer()),
        entry!(
            0x00d6_a8e0,
            hkp_broadphase_viewer_invoke_world_add_post_simulation_listener(Ptr, u32)
        ),
        entry!(
            0x00d6_a910,
            hkp_broadphase_viewer_invoke_world_remove_post_simulation_listener(Ptr, u32)
        ),
        entry!(0x00d6_ad00, hkpbroadphaseviewer_update_in_order(u32) -> u32),
        entry!(0x00d6_ad40, hkp_broadphase_viewer_register_viewer()),
        entry!(0x00d6_ae10, destruct_4(Ptr, u32)),
        entry!(0x00d7_4dd0, hkgpconvexhull_set_owned_object(Ptr)),
        entry!(0x00d7_4e10, hkgp_convex_hull_get_dimensions(Ptr) -> i32),
        entry!(0x00d7_5050, hkgpconvexhull_address_of_implementation(Ptr) -> i32),
        entry!(0x00d7_5060, hkgpconvexhull_address_of_implementation_2(Ptr) -> Ptr),
        entry!(0x00d7_5130, hkgpconvexhull_get_implementation(Ptr) -> u32),
        entry!(0x00d7_5140, hkgpconvexhull_get_implementation_2(Ptr) -> u32),
        entry!(0x00d8_61c0, clone(Ptr) -> Ptr),
        entry!(0x00d8_6220, construct_6(Ptr) -> Ptr),
        entry!(0x00d8_68a0, hk_class_member_get_class_member_type_properties(u32) -> u32),
        entry!(0x00d8_6940, hk_class_member_get_cstyle_array_size(Ptr) -> i32),
        entry!(0x00d8_6960, hk_class_member_get_attribute(Ptr, u32) -> u32),
        entry!(0x00d8_6b30, hkclassmember_get_offset(Ptr) -> u32),
        entry!(
            0x00d8_7130,
            hkclassmemberaccessor_initialize_offset(Ptr, u32, Ptr)
        ),
        entry!(
            0x00d8_7150,
            hkclassmemberaccessor_update_class_get_member_by_name(Ptr, u32, Ptr, u32)
        ),
        entry!(0x00d8_71e0, hk_class_member_accessor_is_ok(Ptr, Ptr) -> u32),
        entry!(0x00d8_74b0, hk_cached_hash_map_is_valid(Ptr, Ptr, i32) -> Ptr),
        entry!(0x00d8_7b90, install_table_and_call_7() -> u32),
        entry!(0x00d8_8310, buffer_has_room(Ptr, Ptr, u32, u32) -> Ptr),
        entry!(0x00d9_21e0, get_slot_2(u32, Ptr, u32, u32) -> u32),
        entry!(0x00d9_2230, get_slot_3(u32, Ptr, u32, Ptr) -> u32),
        entry!(0x00d9_2250, get_slot_4(u32, Ptr, u32) -> u32),
        entry!(0x00d9_2270, get_slot_5(u32, Ptr, f32, f32, u32) -> u32),
        entry!(0x00d9_22a0, get_slot_6(u32, Ptr, u32) -> u32),
        entry!(0x00d9_22c0, get_slot_7(u32, Ptr, u32) -> u32),
        entry!(0x00d9_22e0, get_slot_8(u32, Ptr, u32) -> u32),
        entry!(0x00d9_2380, get_step_2(Ptr, u32, Ptr, u32, u32) -> u32),
        entry!(
            0x00d9_27b0,
            hkp_simple_contact_constraint_data_get_constraint_info(Ptr, Ptr)
        ),
        entry!(0x00d9_2820, hkp_simple_contact_constraint_data_get_simple_constraint_contact_mgr(Ptr) -> Ptr),
        entry!(
            0x00d9_3330,
            hkp_deferred_constraint_owner_add_constraint_to_critical_locked_island(Ptr, u32)
        ),
        entry!(
            0x00d9_3340,
            hkp_deferred_constraint_owner_remove_constraint_from_critical_locked_island(Ptr, u32)
        ),
        entry!(
            0x00d9_3350,
            hkp_deferred_constraint_owner_add_callback_request(Ptr, Ptr, u32)
        ),
        entry!(
            0x00d9_7070,
            hkp_broad_phase_enable_multi_threading(Ptr, u32)
        ),
        entry!(0x00d9_70c0, hkp_broad_phase_destruct(Ptr)),
        entry!(0x00d9_7850, hk_kd_tree_destructor(Ptr)),
        entry!(0x00d9_79a0, hk_kd_tree_bundle_cast_collector_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d9_79c0, hkp_kd_tree_collidable_raycaster_has_hit(Ptr, Ptr) -> Ptr),
        entry!(0x00d9_79e0, hkp_kd_tree_collidable_raycaster_get_hit_fraction(Ptr) -> f32),
        entry!(0x00d9_8360, hk_kd_tree_collidable_ray_bundle_caster_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d9_8420, hkp_kd_tree_world_linear_caster_get_hit_fraction(Ptr) -> f32),
        entry!(0x00d9_a270, destruct_5(Ptr, u32) -> u32),
        entry!(0x00d9_a4c0, get_stride(Ptr, u32) -> u32),
        entry!(0x00d9_a4d0, get_mask(Ptr, u32) -> u32),
        entry!(0x00d9_e000, hkp_collidable_mediator_get_num_primitives(Ptr) -> u32),
        entry!(
            0x00d9_e250,
            hkp_world_invoke_world_add_post_simulation_listener(Ptr, u32)
        ),
        entry!(
            0x00d9_e280,
            invoke_world_remove_post_simulation_listener(Ptr, u32)
        ),
        entry!(
            0x00d9_fb50,
            hkp_default_toi_resource_mgr_calc_content_statistics(Ptr, u32, u32)
        ),
        entry!(
            0x00d9_fc30,
            hkp_default_toi_resource_mgr_end_toi_and_free_resources(Ptr, u32, u32, Ptr)
        ),
        entry!(0x00da_0680, initialize_step(Ptr, u32)),
        entry!(0x00da_06d0, update_step(Ptr)),
        entry!(0x00da_0800, hk_localframe_group_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00da_2560, hk_display_geometry_destructor(Ptr)),
        entry!(0x00da_2db0, hk_bsd_socket_is_ok(Ptr, u32) -> u32),
        entry!(0x00da_2dc0, hk_bsd_socket_close(Ptr)),
        entry!(0x00da_2de0, open_bsd_socket(Ptr) -> bool),
        entry!(0x00da_2e10, hk_bsd_socket_read(Ptr, u32, u32) -> i32),
        entry!(0x00da_2e60, hk_bsd_socket_write(Ptr, u32, u32) -> i32),
        entry!(0x00da_2eb0, socket_is_digit(u32, u32) -> u32),
        entry!(0x00da_2f90, hk_bsd_socket_async_select(Ptr, u32, u32, u32) -> bool),
        entry!(
            0x00da_6de0,
            hk_list_agent3_calc_statistics(u32, u32, u32, Ptr)
        ),
        entry!(0x00da_6fa0, hk_agent1n_machine_update_track_first_sector(u32, u32, u32) -> u32),
        entry!(
            0x00da_7150,
            hkp_symmetric_agent_flip_body_collector_add_cd_body_pair(Ptr, Ptr, Ptr)
        ),
        entry!(0x00da_be90, hkp_gsk_base_agent_cleanup(Ptr, u32)),
        entry!(0x00da_caf0, hkp_gskf_agent_cleanup(Ptr, u32)),
        entry!(0x00db_7860, hkcrc32streamwriter_get_offset(Ptr) -> u32),
        entry!(0x00db_7870, hkcrc32streamwriter_construct(Ptr, u32) -> Ptr),
        entry!(0x00db_8540, hk_array_construct(Ptr) -> Ptr),
        entry!(0x00db_a610, initialize_globals() -> u32),
        entry!(0x00db_b920, hk_data_class_native_get_name(Ptr) -> u32),
        entry!(0x00db_b930, hk_data_class_native_get_version(Ptr) -> u32),
        entry!(0x00db_b9d0, hk_data_class_native_get_num_declared_members(Ptr) -> i32),
        entry!(0x00db_b9e0, hk_data_class_native_get_declared_member_index_by_name(Ptr, u32) -> i32),
        entry!(0x00db_b9f0, hk_data_class_native_get_num_members(Ptr) -> i32),
        entry!(0x00db_ba00, hk_data_class_native_get_member_index_by_name(Ptr, u32) -> i32),
        entry!(0x00db_ba10, hkdataobjectnative_get(Ptr, u32) -> f32),
        entry!(0x00db_bb20, hk_data_object_native_is_valid(Ptr, i32) -> bool),
        entry!(0x00db_bb40, hk_data_object_native_get_member_value(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00db_be30, hk_data_object_native_get_member_name(Ptr, u32) -> u32),
        entry!(0x00db_d720, packfile_section_array_bytes(u32) -> u32),
        entry!(0x00db_d730, sub_stream_is_ok(Ptr, u32) -> u32),
        entry!(0x00db_d750, sub_stream_write(Ptr, u32, u32) -> u32),
        entry!(0x00db_d760, sub_stream_flush(Ptr) -> u32),
        entry!(0x00db_d770, sub_stream_seek_tell_supported(Ptr, u32) -> u32),
        entry!(0x00db_d790, sub_stream_seek(Ptr, u32, u32) -> u32),
        entry!(0x00db_d7d0, sub_stream_tell(Ptr) -> u32),
        entry!(0x00dc_1670, hk_structure_layout_hk_structure_layout(Ptr) -> Ptr),
        entry!(0x00dc_1bb0, invoke_map_find_key(u32, u32, u32, u32)),
        entry!(0x00dc_1bf0, hkdataobjectutil_query_object_value_as_int(u32, Ptr, Ptr, u32) -> u32),
        entry!(0x00dc_9520, hk_data_object_native_get_next_member(Ptr, i32) -> i32),
        entry!(0x00dc_9e70, clear(u32) -> u32),
        entry!(0x00dc_c160, hk_istream_destruct(u32)),
        entry!(0x00dc_c670, hk_istream_construct(u32, u32) -> u32),
        entry!(
            0x00dc_d140,
            hkp_mesh_shape_calc_content_statistics(Ptr, Ptr, u32)
        ),
        entry!(0x00dc_d4b0, entity_selector_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00dd_0420, update_fill_table(u32, u32) -> u32),
        entry!(
            0x00dd_0460,
            hkp_constraint_chain_instance_entity_removed_callback(Ptr, Ptr)
        ),
        entry!(0x00dd_13e0, get_stride_2(u32, u32) -> u32),
        entry!(0x00dd_52a0, hkpmoppshapemediator_construct(Ptr, u32) -> Ptr),
        entry!(0x00dd_5d50, hkpmoppcachedshapemediator_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00dd_5d90, hkpmoppcachedshapemediator_destruct(Ptr)),
        entry!(0x00dd_5e60, hkp_convex_translate_shape_get_num_collision_spheres_impl(Ptr) -> u32),
        entry!(
            0x00dd_5e70,
            hkp_convex_translate_shape_calc_content_statistics(Ptr, u32, u32)
        ),
        entry!(0x00dd_6ea0, object_get_2(Ptr, Ptr, Ptr) -> u32),
        entry!(0x00dd_70f0, object_get_3(Ptr, u32, u32) -> u32),
        entry!(0x00dd_73d0, hkfreelist_construct(u32, u32) -> u32),
        entry!(0x00dd_7de0, hk_free_list_allocator_server_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00dd_8fa0, install_table_and_call_8() -> u32),
        entry!(0x00dd_90d0, hk_i_archive_read_raw(Ptr, u32, u32) -> u32),
        entry!(0x00dd_90e0, hk_i_archive_is_ok(Ptr, Ptr) -> Ptr),
        entry!(0x00dd_9160, hk_i_archive_construct(u32, u32, u32) -> u32),
        entry!(0x00dd_91a0, hk_i_archive_construct_2(u32, u32, u32, u32) -> u32),
        entry!(0x00dd_91f0, hk_i_archive_destruct(u32)),
        entry!(0x00dd_9460, hk_process_factory_construct(Ptr) -> Ptr),
        entry!(0x00dd_9550, hkprocessfactory_update_in_order() -> u32),
        entry!(0x00dd_97c0, hk_debug_display_handler_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00dd_9cc0, hk_server_debug_display_handler_construct(u32, u32) -> u32),
        entry!(0x00dd_9d20, hk_base_object_destruct_2(u32)),
        entry!(0x00dd_a690, hk_o_archive_construct(u32, u32) -> u32),
        entry!(0x00dd_a6e0, hk_display_serialize_o_stream_constructor(Ptr, u32) -> Ptr),
        entry!(0x00dd_a830, get_offset_5(u32) -> i32),
        entry!(0x00dd_abe0, hk_i_archive_construct_3(u32, u32) -> u32),
        entry!(0x00dd_b5d0, hkinspectprocess_query_in_order(u32, u32, u8, u32, Ptr) -> u32),
        entry!(0x00dd_b710, hkinspectprocess_update_in_order(u32) -> u32),
        entry!(0x00dd_b750, hk_inspect_process_register_process()),
        entry!(0x00dd_c160, hkstatisticsprocess_update_in_order(u32) -> u32),
        entry!(0x00dd_cb90, hk_process_factory_update_in_order_4(u32) -> u32),
        entry!(0x00dd_cbc0, hk_debug_display_process_register_process()),
        entry!(0x00dd_cc40, hkp_physics_context_world_listener_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00dd_cc60, hkpworldviewerbase_destruct(Ptr)),
        entry!(0x00dd_fcd0, hkpshapedisplaybuilder_install_table_and_call() -> u32),
        entry!(0x00de_10b0, hk_base_object_destruct_3(u32, u32) -> u32),
        entry!(0x00de_2950, hkp_world_invoke_world_add_listener(Ptr, u32)),
        entry!(0x00de_2980, invoke_world_remove_listener(Ptr, u32)),
        entry!(0x00de_3050, hkp_convex_radius_builder_construct(Ptr) -> Ptr),
        entry!(0x00de_43e0, hkpconvexradiusbuilder_install_table_and_call() -> u32),
        entry!(0x00de_4470, hkp_constraint_viewer_construct(Ptr) -> Ptr),
        entry!(0x00de_47d0, set_scale(Ptr, u32)),
        entry!(0x00de_8550, hk_type_info_registry_invoke_offset(Ptr, u32)),
        entry!(0x00de_8570, hk_type_info_registry_invoke_offset_2(Ptr, u32)),
        entry!(0x00de_e620, hk_geometry_processing_i_function_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00de_e6c0, hk_geometry_processing_internals_nearest_feature_policy_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00de_e6f0, hk_ref_ptr_update_add_reference(Ptr, u32)),
        entry!(0x00de_e7d0, point_to_path_destruct(Ptr)),
        entry!(0x00de_e840, point_to_path_is_valid(Ptr, u32) -> u32),
        entry!(0x00df_25d0, update_prepare_body(u32, Ptr, u32)),
        entry!(0x00df_64d0, hk_type_info_initialize_offset(Ptr, u32)),
        entry!(0x00df_6500, hk_type_info_initialize_offset_2(Ptr, u32)),
        entry!(0x00df_6550, hk_simple_localframe_set_group(Ptr, Ptr)),
        entry!(0x00df_6a30, get_step_3(Ptr) -> f32),
        entry!(0x00df_6a40, initialize_step_2(Ptr, Ptr) -> Ptr),
        entry!(0x00df_6af0, query_query(Ptr, Ptr, u32) -> f32),
        entry!(0x00df_6b10, query_query_2(Ptr, Ptr) -> f32),
        entry!(0x00df_6b30, initialize_2(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00df_6dd0, destruct_6(Ptr, u32) -> u32),
        entry!(0x00df_71c0, get_offset_6(Ptr) -> f32),
        entry!(0x00df_71d0, delete_four_interface_object(Ptr, u8) -> Ptr),
        entry!(0x00df_7210, initialize_offset_3(Ptr, Ptr) -> Ptr),
        entry!(0x00df_7a90, ret_update_step(u32, u32, Ptr) -> u32),
        entry!(0x00df_8960, delete_world_raycast_job(Ptr, u8) -> Ptr),
        entry!(0x00df_9470, hk_cpu_world_ray_cast_collector_destruct(Ptr, u8) -> Ptr),
        entry!(0x00df_b040, clear_2(Ptr, Ptr, u32, Ptr, Ptr) -> u32),
        entry!(
            0x00df_b570,
            hka_wavelet_compressed_animation_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00df_b6d0, hka_animation_get_extracted_motion_reference_frame(Ptr, f32, u32) -> u32),
        entry!(0x00df_b6f0, hkawaveletcompressedanimationclass_get_offset(Ptr, f32, f32, u32, u32) -> u32),
        entry!(0x00df_b8b0, hk_type_info_destruct(Ptr, u32)),
        entry!(0x00df_b9d0, update(Ptr)),
        entry!(0x00df_bac0, update_step_2(Ptr)),
        entry!(
            0x00df_bb50,
            hka_delta_compressed_animation_destruct(Ptr, u32)
        ),
        entry!(0x00df_bcf0, hk_type_info_install_table(Ptr, u32)),
        entry!(0x00df_bdf0, hk_string_ptr_destruct(Ptr, u32)),
        entry!(0x00df_c080, hkp_vehicle_default_brake_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00df_c2c0, hkp_tyremarks_wheel_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00df_c970, destruct_7(Ptr, u32)),
        entry!(0x00df_ca00, destruct_8(Ptr, u32)),
        entry!(0x00df_cf60, construct_7(Ptr, u32) -> Ptr),
        entry!(0x00df_d0f0, construct_8(Ptr, u32)),
        entry!(0x00df_d130, hkp_multi_ray_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00df_d7d0, hk_string_ptr_destruct_2(Ptr, u32)),
        entry!(0x00df_d970, hk_type_info_release(Ptr)),
        entry!(0x00df_dd90, hkx_attribute_cleanup_loaded_object(Ptr)),
        entry!(0x00df_e5b0, hk_string_ptr_destruct_3(Ptr, u32)),
        entry!(0x00df_eac0, install_table_2(Ptr, u32) -> u32),
        entry!(0x00df_ee20, hkp_vehicle_default_steering_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00df_ef20, hk_type_info_install_table_2(Ptr, u32)),
        entry!(0x00df_ef50, hk_string_ptr_destruct_4(Ptr, u32)),
        entry!(0x00df_f0f0, hk_string_ptr_destruct_5(Ptr, u32)),
        entry!(0x00df_f1f0, hk_string_ptr_destruct_6(Ptr, u32)),
        entry!(0x00df_f270, hk_array_destruct(Ptr, u32)),
        entry!(0x00df_f340, hk_string_ptr_destruct_7(Ptr, u32)),
        entry!(0x00df_f3e0, hk_type_info_registry_install_table(Ptr, u32)),
        entry!(0x00df_f470, delete_six_interface_object(Ptr, u8) -> Ptr),
        entry!(0x00df_f9b0, hk_string_ptr_destruct_8(Ptr, u32)),
        entry!(0x00df_fbe0, hk_string_ptr_destruct_9(Ptr, u32)),
        entry!(
            0x00df_ff20,
            hkp_point_to_path_constraint_data_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00e0_01c0, hk_string_ptr_destruct_10(Ptr, u32)),
        entry!(0x00e0_0240, hk_string_ptr_destruct_11(Ptr, u32)),
        entry!(0x00e0_0570, construct_9(Ptr, u32)),
        entry!(0x00e0_0610, construct_10(Ptr, u32) -> Ptr),
        entry!(0x00e0_06d0, construct_11(Ptr, u32) -> Ptr),
        entry!(0x00e0_0740, construct_12(Ptr, u32)),
        entry!(0x00e0_07b0, construct_13(Ptr, u32)),
        entry!(
            0x00e0_0950,
            hkp_remove_terminals_mopp_modifier_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00e0_09e0, hkp_plane_shape_finish_loaded_object(Ptr, u32)),
        entry!(0x00e0_0a80, construct_14(Ptr, u32) -> Ptr),
        entry!(
            0x00e0_0b00,
            hkp_multi_sphere_shape_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00e0_0ba0, construct_15(Ptr, u32) -> Ptr),
        entry!(0x00e0_0c90, destruct_9(Ptr, u32)),
        entry!(0x00e0_0e90, hkp_shape_construct(Ptr, u32)),
        entry!(0x00e0_0f00, hkp_shape_construct_2(Ptr, u32)),
        entry!(0x00e0_0fb0, construct_16(Ptr, u32) -> Ptr),
        entry!(0x00e0_1070, hkp_shape_construct_3(Ptr, u32)),
        entry!(0x00e0_10e0, hkp_shape_construct_4(Ptr, u32)),
        entry!(0x00e0_1180, hkp_compressed_sampled_height_field_shape_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e0_1250, construct_17(Ptr, u32) -> Ptr),
        entry!(0x00e0_1340, construct_18(Ptr, u32)),
        entry!(0x00e0_13a0, construct_19(Ptr, u32)),
        entry!(0x00e0_1410, construct_20(Ptr, u32)),
        entry!(0x00e0_1470, hk_string_ptr_destruct_12(Ptr, u32)),
        entry!(0x00e0_16e0, hk_string_ptr_destruct_13(Ptr, u32)),
        entry!(0x00e0_1750, hkx_texture_inplace_destruct(Ptr)),
        entry!(0x00e0_17f0, hk_string_ptr_destruct_14(Ptr, u32)),
        entry!(0x00e0_1870, hkx_texture_file_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e0_1c30, hk_string_ptr_destruct_15(Ptr, u32)),
        entry!(0x00e0_1e80, hk_string_ptr_destruct_16(Ptr, u32)),
        entry!(0x00e0_2140, hk_string_ptr_destruct_17(Ptr, u32)),
        entry!(0x00e0_25a0, hkx_vertex_vector_data_channel_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e0_2650, hkx_animated_matrix_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e0_2a40, hk_platform_object_writer_write_raw(Ptr, Ptr, u32, u32) -> u32),
        entry!(0x00e0_2a70, hk_platform_object_writer_get_layout(Ptr) -> u32),
        entry!(0x00e0_3100, calc_c_array_size(Ptr) -> i32),
        entry!(0x00e0_32d0, are_members_compatible(Ptr, Ptr, Ptr) -> u32),
        entry!(0x00e0_49c0, hkobjectcopier_get(i32, i32) -> i32),
        entry!(0x00e0_4a60, initialize_step_3(Ptr)),
        entry!(0x00e0_4e70, hk_object_resource_steal_contents_pointer(Ptr, u32, u32) -> u32),
        entry!(0x00e0_4f10, hkobjectresource_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00e0_5140, hkp_packfile_data_get_contents_type_name(Ptr) -> u32),
        entry!(0x00e0_59a0, hk_memory_stream_reader_is_ok(Ptr, Ptr) -> Ptr),
        entry!(0x00e0_59c0, hk_memory_stream_reader_mark_supported(Ptr, Ptr) -> Ptr),
        entry!(0x00e0_59e0, hk_memory_stream_reader_rewind_to_mark(Ptr) -> u32),
        entry!(0x00e0_5b40, hk_memory_stream_reader_hk_memory_stream_reader(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00e0_5bb0, hk_memory_stream_reader_destructor(Ptr)),
        entry!(
            0x00e0_63e0,
            hkp_constraint_chain_instance_action_entity_removed_callback(Ptr, Ptr)
        ),
        entry!(0x00e0_6490, hkp_mopp_code_generator_resize(Ptr)),
        entry!(0x00e0_65f0, hkp_mopp_code_generator_constructor(Ptr, u32) -> Ptr),
        entry!(0x00e0_6650, hkp_mopp_code_generator_destructor(Ptr)),
        entry!(0x00e0_6af0, hkpmoppdefaultassembler_initialize_offset(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00e0_7040, hkpmoppdefaultassembler_get_offset(Ptr, Ptr) -> i32),
        entry!(0x00e0_9450, hkp_mopp_default_assembler_destruct(Ptr)),
        entry!(0x00e0_a0a0, hkp_mopp_default_splitter_get_free_nodes(Ptr) -> u32),
        entry!(0x00e0_c320, hk_monitor_stream_frame_info_hk_monitor_stream_frame_info(Ptr) -> Ptr),
        entry!(0x00e1_14c0, hkgpmesh_destruct(Ptr)),
        entry!(0x00e2_def0, hk_resource_map_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e2_df40, hk_memory_resource_handle_get_name(Ptr, u32) -> u32),
        entry!(0x00e2_df80, hk_container_resource_map_find_object_by_name(Ptr, u32, Ptr) -> u32),
        entry!(0x00e2_f1e0, hk_container_resource_map_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e2_f8e0, hka_wavelet_compressed_animation_sample_tracks(Ptr, f32, u32, u32, u32) -> u32),
        entry!(0x00e3_0f20, hkasplinecompressedanimationctor_get_shift(u32, u32, u32) -> u32),
        entry!(0x00e3_1740, update_step_3(u8, u32, Ptr)),
        entry!(0x00e3_1780, update_step_4(u8, u32, Ptr)),
        entry!(
            0x00e3_2ee0,
            hka_spline_compressed_animation_sample_tracks(Ptr, f32, u32, u32, u32)
        ),
        entry!(0x00e3_3330, hkasplinecompressedanimation_get_offset(Ptr) -> u32),
        entry!(0x00e3_4a60, sample_tracks(Ptr, f32, u32, u32, u32)),
        entry!(0x00e3_6100, set_offset_4(Ptr, Ptr)),
        entry!(0x00e3_6b20, construct_21(Ptr) -> Ptr),
        entry!(0x00e3_6f50, hkp_vehicle_instance_get_phantoms(Ptr, u32) -> u32),
        entry!(
            0x00e3_6f60,
            hkpvehicleinstance_initialize_offset(Ptr, f32, u32)
        ),
        entry!(0x00e3_7080, hkpvehicleinstance_set_offset(Ptr, f32, u32)),
        entry!(
            0x00e3_71a0,
            hkpvehicleinstance_set_offset_2(Ptr, f32, u32, u32)
        ),
        entry!(0x00e3_78e0, hkp_vehicle_instance_add_to_world(Ptr, u32)),
        entry!(
            0x00e3_af80,
            hkp_stiff_spring_chain_data_get_runtime_info(Ptr, u8, Ptr)
        ),
        entry!(0x00e3_b0a0, hkpstiffspringchaindata_destruct(Ptr)),
        entry!(
            0x00e3_b520,
            hkp_rotational_constraint_data_get_runtime_info(u32, u32, Ptr)
        ),
        entry!(0x00e3_b720, powered_chain_get_constraint_info(Ptr, u32)),
        entry!(0x00e3_b770, powered_chain_get_runtime_info(Ptr, u32, u32)),
        entry!(
            0x00e3_c620,
            hkp_multi_ray_shape_calc_content_statistics(Ptr, Ptr, u32)
        ),
        entry!(0x00e3_dbd0, construct_22(Ptr, u32) -> Ptr),
        entry!(0x00e3_e380, hkxvertexbuffer_construct(Ptr, u32) -> Ptr),
        entry!(0x00e3_f920, sample_tracks_2(Ptr, f32, u32, u32, u32)),
        entry!(0x00e3_f970, get_max_size_of_combined_data_chunks(Ptr) -> u32),
        entry!(
            0x00e4_1f00,
            hkp_vehicle_ray_cast_wheel_collide_remove_from_world(Ptr)
        ),
        entry!(
            0x00e4_1f10,
            hkp_vehicle_ray_cast_wheel_collide_set_collision_filter_info(Ptr, u32)
        ),
        entry!(0x00e4_28d0, add_vehicle(Ptr, Ptr)),
        entry!(0x00e4_28f0, remove_vehicle(Ptr, Ptr)),
        entry!(0x00e4_2940, hkpvehiclecastbatchingmanager_get_offset(Ptr) -> u32),
        entry!(0x00e4_3c00, calc_is_reversing(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00e4_4c70, hkpprojectilegun_set_offset(Ptr)),
        entry!(
            0x00e4_4c90,
            hkpprojectilegun_invoke_entity_fn_c9_c540(Ptr, Ptr)
        ),
        entry!(0x00e4_4fc0, hkpprojectilegun_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x00e4_50b0, hkpprojectilegun_set_offset_2(Ptr, u32)),
        entry!(0x00e4_5120, construct_23(Ptr, u32) -> u32),
        entry!(0x00e4_5150, hkp_mounted_ball_gun_hkp_mounted_ball_gun(Ptr, u32) -> Ptr),
        entry!(0x00e4_6300, hkpgravitygun_construct(Ptr, u32) -> Ptr),
        entry!(0x00e4_6340, deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e4_63b0, hkp_first_person_gun_get_name(Ptr) -> u32),
        entry!(0x00e4_66a0, hk_string_ptr_construct(Ptr, u32) -> Ptr),
        entry!(0x00e4_6b30, construct_24(Ptr, u32) -> u32),
        entry!(0x00e4_6b80, hkpconstrainedsystemfilterclass_destruct(Ptr)),
        entry!(0x00e4_6e30, invoke_find_agent(Ptr, u32)),
        entry!(0x00e4_7410, hkp_linear_parametric_curve_get_start(Ptr) -> f32),
        entry!(0x00e4_9100, get_step_4(Ptr, i32) -> i32),
        entry!(0x00e4_afa0, hk_align_scene_to_node_options_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00e4_e3c0, delete_kd_tree_raycast_job(Ptr, u8) -> Ptr),
        entry!(0x00e5_1da0, hk_calc_quantized_size(i32, Ptr) -> i32),
        entry!(0x00e5_3590, get_stride_3(Ptr, i32) -> Ptr),
        entry!(0x00e6_0660, get_step_5(Ptr) -> Ptr),
        entry!(0x00e6_0680, get_step_6(Ptr, i32) -> i32),
        entry!(0x00e6_07c0, construct_25(Ptr, f32) -> Ptr),
        entry!(0x00e6_0c30, destruct_10(Ptr, u8) -> Ptr),
        entry!(0x00e6_5ea0, release(Ptr)),
    ]
}
