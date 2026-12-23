//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

// Typed from 00c681b0
pub fn bhk_on_startup_callback_operator(e: &mut Engine) {
    const RECORD: u32 = 0x0126_7830;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_8050, crate::havok::world_object_updates::bhkworld_world::bhk_tasklet_manager_callback_bhk_thread_state_create_thread_memory(e,crate::word_as(Ptr::<()>::new(RECORD))));
}

// Typed from 00c68a00
pub fn bhkworld_invoke_in_order(e: &mut Engine, this: Ptr, partial: u8) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_7df0,
        crate::havok::world_queries::flush_constraint_removals(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_7cd0,
        crate::havok::world_queries::flush_action_removals(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_7bc0,
        crate::havok::world_queries::flush_phantom_removals(e, crate::word_as(this))
    );
    if partial != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_7aa0,
            crate::havok::world_queries::bhk_world_remove_batched_entities_partial(
                e,
                crate::word_as(this)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_79a0,
            crate::havok::world_queries::flush_entity_removals(e, crate::word_as(this))
        );
    }
}

// Typed from 00c68ae0
pub fn bhkworld_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 4;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_7f20,
        crate::havok::world_queries::clear_world_list(e, crate::word_as(this))
    );
    let head = e.mem.u32(this.addr());
    if head != 0 {
        let count = e.call(0x00fd_f1c4, &args![head + FIELD_4]).i32();
        if count == 0 {
            e.vcall(head, SLOT, &args![]);
        }
    }
}

// Typed from 00c68de0
pub fn bhk_world_update_debugger(e: &mut Engine, this: Ptr) {
    const P_DEBUGGER: u32 = 0x10;
    const SLOT: u32 = 0xc;
    const GLOBAL: u32 = 0x0126_835c;
    const GLOBAL_MULTITHREADED_SYSTEM: u32 = 0x0126_77d0;
    const FIELD_18: u32 = 0x18;
    const SLOT_2: u32 = 0x24;
    let debugger = Ptr::<()>::new(e.mem.u32(this.byte_add(P_DEBUGGER).addr()));
    if !debugger.is_null() {
        e.vcall(debugger.addr(), SLOT, &args![0.0f32]);
        let slot = e.mem.u32(GLOBAL);
        let stream = e.call(0x00fd_f044, &args![slot]).u32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0da0,
            crate::havok::lifecycle::hk_monitor_stream_reset(e, crate::word_as(stream))
        );
        let system = e.mem.u32(GLOBAL_MULTITHREADED_SYSTEM);
        let monitor = e.mem.u32(system + FIELD_18);
        if monitor != 0 {
            e.vcall(monitor, SLOT_2, &args![]);
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_88b0,
        crate::havok::world_queries::bhk_world_update_debug_color(e, crate::word_as(this))
    );
}

// Typed from 00c68ec0
pub fn bhkworld_test_offset(e: &mut Engine, object: Ptr, request: Ptr, callback: u32) -> bool {
    if object.is_null() || !super::display_streams::object_is_registered(e, object) {
        return false;
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_8900,
        crate::havok::display_streams::visit_request_targets(
            e,
            crate::word_as(object),
            crate::word_as(request),
            crate::word_as(callback)
        )
    );
    true
}

// Typed from 00c6bb70
pub fn bhk_ni_collision_object_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    const M_PK_SCENE_OBJECT: u32 = 8;
    const FIELD_30: u32 = 0x30;
    const MASK: u32 = 0xffff_ffef;
    const MASK_2: u32 = 6;
    {
        let arg0 = this;
        let arg1 = stream;
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a8_0ff0, crate::nimain::collision_object::link_object(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    let scene = Ptr::<()>::new(e.mem.u32(this.byte_add(M_PK_SCENE_OBJECT).addr()));
    if !scene.is_null() {
        let flags = e.mem.u32(scene.addr() + FIELD_30);
        e.mem
            .set_u32(scene.addr() + FIELD_30, (flags & MASK) | MASK_2);
    }
    let body = Ptr::<()>::new(typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, stream.cast())
    ));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_b980,
        crate::havok::shape_resources::bhk_ni_collision_object_set_world_object(
            e,
            this.cast(),
            body
        )
    );
}

// Typed from 00c7a730
pub fn bhkragdollcontroller_update(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 4;
    const FIELD_4: u32 = 4;
    const VALUE: u32 = 4;
    const LIMIT: u32 = 0x400;
    const STEP: u32 = 0x400;
    let array = this.addr();
    let size = e.mem.u32(array + FIELD_8);
    let capacity = e.mem.u32(array + FIELD_C);
    if size == capacity {
        if capacity == 0 {
            let block = e.vcall(array, SLOT, &args![ARGUMENT]).u32();
            let used = e.mem.u32(array + FIELD_8);
            e.mem.set_u32(array + FIELD_8, used.wrapping_add(1));
            e.mem.set_u32(array + FIELD_4, block);
            e.mem.set_u32(array + FIELD_C, VALUE);
            return e.mem.u32(array + FIELD_8).wrapping_sub(1);
        }
        let grown = if capacity > LIMIT {
            capacity.wrapping_add(STEP)
        } else {
            capacity.wrapping_add(capacity)
        };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_6180,
            crate::havok::entity_simulation::bhkragdollcontroller_update_offset(
                e,
                crate::word_as(this),
                crate::word_as(grown),
                crate::word_as(size)
            )
        );
        e.mem.set_u32(array + FIELD_C, grown);
    }
    let used = e.mem.u32(array + FIELD_8).wrapping_add(1);
    e.mem.set_u32(array + FIELD_8, used);
    used.wrapping_sub(1)
}

// Typed from 00c7ba10
pub fn bhk_ragdoll_controller_enable_ragdoll_feedback(e: &mut Engine, this: Ptr, enable: u8) {
    const FIELD_28C: u32 = 0x28c;
    const FIELD_28D: u32 = 0x28d;
    const FIELD_28E: u32 = 0x28e;
    let base = this.addr();
    if (e.mem.u8(base + FIELD_28C) != 0) && (enable != 0) {
        e.mem.set_u8(base + FIELD_28D, 1);
        return;
    }
    if e.mem.u8(base + FIELD_28E) != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_b6a0,
            crate::havok::ragdoll_motion::set_ragdoll_feedback_active(e, this, 0u8)
        );
    }
    e.mem.set_u8(base + FIELD_28D, 0);
}

// Typed from 00c7f4e0
pub fn hk_vector4_is_ok3(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const ARGUMENT_2: i32 = 3;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_f4a0, crate::havok::strings_and_transforms::hkvector4_dispatch::the_finite_check_stops_at_the_first_infinity_or_nan(e,crate::word_as(out),crate::word_as(ARGUMENT_2),crate::word_as(this)));
    out
}

// Typed from 00c7f500
pub fn hkvector4_query_argument_2(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const ARGUMENT_2: i32 = 4;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_f4a0, crate::havok::strings_and_transforms::hkvector4_dispatch::the_finite_check_stops_at_the_first_infinity_or_nan(e,crate::word_as(out),crate::word_as(ARGUMENT_2),crate::word_as(this)));
    out
}

// Typed from 00c7fc60
pub fn bhkutilfunctions_update(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 4;
    const FIELD_4: u32 = 4;
    const VALUE: u32 = 4;
    const LIMIT: u32 = 0x400;
    const STEP: u32 = 0x400;
    const STRIDE: u32 = 2;
    let me = this.addr();
    let count = e.mem.u32(me + FIELD_8);
    let capacity = e.mem.u32(me + FIELD_C);
    if count == capacity {
        if capacity == 0 {
            let block = e.vcall(me, SLOT, &args![ARGUMENT]).u32();
            let used = e.mem.u32(me + FIELD_8);
            e.mem.set_u32(me + FIELD_8, used.wrapping_add(1));
            e.mem.set_u32(me + FIELD_4, block);
            e.mem.set_u32(me + FIELD_C, VALUE);
            return e.mem.u32(me + FIELD_8).wrapping_sub(1);
        }
        let bigger = if capacity > LIMIT {
            capacity.wrapping_add(STEP)
        } else {
            capacity.wrapping_mul(STRIDE)
        };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f970,
            crate::havok::methods::bhkutilfunctions_update_copy_elements(
                e,
                crate::word_as(this),
                crate::word_as(bigger),
                crate::word_as(count)
            )
        );
        e.mem.set_u32(me + FIELD_C, bigger);
    }
    let used = e.mem.u32(me + FIELD_8);
    e.mem.set_u32(me + FIELD_8, used.wrapping_add(1));
    e.mem.u32(me + FIELD_8).wrapping_sub(1)
}

// Typed from 00c80020
pub fn bhkutilfunctions_query(e: &mut Engine, object: Ptr) -> u32 {
    const VALUE: u32 = 0x24;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0xe0;
    let owner = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_ffd0,
        crate::havok::world_queries::kind_payload(e, crate::word_as(object))
    ))
    .u32();
    if owner == 0 {
        return VALUE;
    }
    let argument = e.mem.u32(object.addr() + FIELD_4);
    e.vcall(owner, SLOT, &args![argument]).u32()
}

// Typed from 00c88930
pub fn weapon_object_destructor(e: &mut Engine, this: u32) {
    const WEAPON_VTABLE: u32 = 0x010c_5c1c;
    e.mem.set_u32(this, WEAPON_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_86c0,
        crate::havok::world_shapes::weapon_object_kill(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_1550,
        crate::havok::lifecycle::destruct(e, crate::word_as(this))
    );
}

// Typed from 00c894d0
pub fn weapon_object_weapon_object(
    e: &mut Engine,
    this: u32,
    first: u32,
    root: u32,
    third: u32,
    collision: u32,
    last: u32,
) -> u32 {
    const WEAPON_VTABLE: u32 = 0x010c_5c1c;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_1600,
        crate::havok::blend::fn_00c81600(e, crate::word_as(this))
    );
    e.mem.set_u32(this, WEAPON_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_92c0,
        crate::havok::triangle_and_weapon_shapes::weaponobject_strip_transforms::weapon_object_init(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(root),
            crate::word_as(third),
            crate::word_as(collision),
            crate::word_as(last)
        )
    );
    this
}

// Typed from 00c8b410
pub fn bhk_list_shape_link(e: &mut Engine, this: Ptr, flag: u32) {
    if (flag.to_le_bytes()[0]) != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_b2b0,
            crate::havok::shape_resources::retain_wrappers(e, this)
        );
    } else {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_b310,
            crate::havok::shape_resources::release_wrappers(e, this)
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4e50,
        crate::havok::methods::bhk_shape_link(e, crate::word_as(this), crate::word_as(flag))
    );
}

// Typed from 00c8e9c0
pub fn bhk_rigid_body_destruct(e: &mut Engine, this: Ptr) {
    const BHK_RIGID_BODY_VTABLE: u32 = 0x0103_01b4;
    const RIGID_BODY_COUNT: u32 = 0x0126_81bc;
    const ACTION_CONSTRAINT: u32 = 0x14;
    e.mem.set_u32(this.addr(), BHK_RIGID_BODY_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_da40,
        crate::havok::world_shapes::bhk_rigid_body_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(RIGID_BODY_COUNT);
    e.mem.set_u32(RIGID_BODY_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_e840,
        crate::dispatch::decal_node::destroy_list(
            e,
            crate::word_as(this.byte_add(ACTION_CONSTRAINT))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_d620,
        crate::havok::methods::bhk_entity_destruct(e, crate::word_as(this))
    );
}

// Typed from 00c8eb00
pub fn bhk_rigid_body_remove(e: &mut Engine, this: Ptr) -> u32 {
    const I_FLAGS: u32 = 0x10;
    const MASK: u32 = 0xffff_ff77;
    let flags = e.mem.u32(this.byte_add(I_FLAGS).addr());
    e.mem.set_u32(this.byte_add(I_FLAGS).addr(), flags & MASK);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_e770,
        crate::havok::ragdoll_motion::remove_action_constraints_from_world(e, this.cast())
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_d590, crate::havok::methods::bhk_entity_remove(e, crate::word_as(this)); registers this).u32()
}

const SHAPE_BYTES: u32 = 0x14;
const SERIALIZABLE_BYTES: u32 = 0x10;

#[derive(Clone, Copy)]
struct Class {
    vtable: u32,
    counter: Option<u32>,
}

fn enter_class(e: &mut Engine, this: u32, class: Class, initialize: Option<u32>) {
    const INFO: u32 = 0xc;
    const MATERIAL: u32 = 0x10;
    e.mem.set_u32(this, class.vtable);
    if let Some(bytes) = initialize {
        e.mem.set_u32(this + INFO, 0);
        if bytes == SHAPE_BYTES {
            e.mem.set_u32(this + MATERIAL, 0);
        }
    }
    if let Some(counter) = class.counter {
        super::actions::count_up(e, counter);
    }
}

fn construct_classes(e: &mut Engine, this: Ptr, bytes: u32, classes: &[Class]) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00c8_7c30,
        super::lifecycle::construct(e, this)
    );
    enter_class(e, this.addr(), classes[0], Some(bytes));
    for &class in &classes[1..] {
        enter_class(e, this.addr(), class, None);
    }
}

fn new_serializable(e: &mut Engine, bytes: u32, classes: &[Class]) -> Ptr {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, bytes)
    );
    let this = Ptr::new(block);
    if !this.is_null() {
        construct_classes(e, this, bytes, classes);
    }
    this
}
const SHAPE: Class = Class {
    vtable: 0x0103_0bf4,
    counter: Some(0x0126_80f8),
};
const TRI_STRIPS_BASE: Class = Class {
    vtable: 0x010c_44e4,
    counter: Some(0x0126_86d0),
};
const PACKED_TRI_STRIPS: Class = Class {
    vtable: 0x010c_761c,
    counter: Some(0x0126_82d8),
};
const TRI_STRIPS: Class = Class {
    vtable: 0x010c_771c,
    counter: Some(0x0126_82e4),
};
const ACTION: Class = Class {
    vtable: 0x0102_016c,
    counter: Some(0x0126_8154),
};
const HINGE_BASE: Class = Class {
    vtable: 0x0102_009c,
    counter: Some(0x0126_8118),
};

// The hinged action constructor installs its own table without incrementing its counter.
const ORIENT_HINGED_BODY_ACTION: Class = Class {
    vtable: 0x010c_8914,
    counter: None,
};
const BINARY_ACTION: Class = Class {
    vtable: 0x010c_5ef4,
    counter: Some(0x0126_8194),
};
const DASHPOT_ACTION: Class = Class {
    vtable: 0x010c_970c,
    counter: Some(0x0126_85c4),
};
const CONSTRAINT: Class = Class {
    vtable: 0x0108_febc,
    counter: Some(0x0126_8188),
};
const PRISMATIC_CONSTRAINT: Class = Class {
    vtable: 0x010c_9c84,
    counter: Some(0x0126_8618),
};
const BV_TREE: Class = Class {
    vtable: 0x0104_dbac,
    counter: Some(0x0126_82cc),
};
const MOPP_BV_TREE: Class = Class {
    vtable: 0x010c_a24c,
    counter: Some(0x0126_8654),
};
const PLANE_BASE: Class = Class {
    vtable: 0x010c_a5c4,
    counter: Some(0x0126_8f8c),
};
const PLANE: Class = Class {
    vtable: 0x010c_a4dc,
    counter: Some(0x0126_866c),
};

// Typed from 00ca53b0
pub fn bhkpackednitristripsshape_construct(e: &mut Engine) -> Ptr {
    new_serializable(e, SHAPE_BYTES, &[SHAPE, TRI_STRIPS_BASE, PACKED_TRI_STRIPS])
}

// Typed from 00ca6670
pub fn bhknitristripsshape_construct(e: &mut Engine) -> Ptr {
    new_serializable(e, SHAPE_BYTES, &[SHAPE, TRI_STRIPS_BASE, TRI_STRIPS])
}

// Typed from 00cada70
pub fn hkpcharacterproxy_construct(e: &mut Engine, this: Ptr, cinfo: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const BASE_ENTITY_LISTENER_VTABLE: u32 = 0x0102_f13c;
    const FIELD_C: u32 = 0xc;
    const BASE_PHANTOM_LISTENER_VTABLE: u32 = 0x0104_e3d0;
    const PROXY_VTABLE: u32 = 0x010c_84a4;
    const ENTITY_LISTENER_VTABLE: u32 = 0x010c_8488;
    const PHANTOM_LISTENER_VTABLE: u32 = 0x010c_8470;
    const FIELD_30: u32 = 0x30;
    const FIELD_74: u32 = 0x74;
    const FIELD_78: u32 = 0x78;
    const FIELD_7C: u32 = 0x7c;
    const NO_STORAGE: u32 = 0x8000_0000;
    const FIELD_88: u32 = 0x88;
    const FIELD_80: u32 = 0x80;
    const FIELD_84: u32 = 0x84;
    const FIELD_94: u32 = 0x94;
    const FIELD_8C: u32 = 0x8c;
    const FIELD_90: u32 = 0x90;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_98: u32 = 0x98;
    const FIELD_9C: u32 = 0x9c;
    let me = this.addr();
    e.mem.set_u16(me + FIELD_6, 1);
    e.mem.set_u32(me + FIELD_8, BASE_ENTITY_LISTENER_VTABLE);
    e.mem.set_u32(me + FIELD_C, BASE_PHANTOM_LISTENER_VTABLE);
    e.mem.set_u32(me, PROXY_VTABLE);
    e.mem.set_u32(me + FIELD_8, ENTITY_LISTENER_VTABLE);
    e.mem.set_u32(me + FIELD_C, PHANTOM_LISTENER_VTABLE);
    e.mem.set_u32(me + FIELD_30, 0);
    e.mem.set_u32(me + FIELD_74, 0);
    e.mem.set_u32(me + FIELD_78, 0);
    e.mem.set_u32(me + FIELD_7C, NO_STORAGE);
    e.mem.set_u32(me + FIELD_88, NO_STORAGE);
    e.mem.set_u32(me + FIELD_80, 0);
    e.mem.set_u32(me + FIELD_84, 0);
    e.mem.set_u32(me + FIELD_94, NO_STORAGE);
    e.mem.set_u32(me + FIELD_8C, 0);
    e.mem.set_u32(me + FIELD_90, 0);
    e.mem.set_u32(me + FIELD_A0, NO_STORAGE);
    e.mem.set_u32(me + FIELD_98, 0);
    e.mem.set_u32(me + FIELD_9C, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_d500,
        crate::havok::world_queries::initialize_proxy(
            e,
            crate::word_as(this),
            crate::word_as(cinfo)
        )
    );
    this
}

// Typed from 00cafbd0
pub fn hkp_character_proxy_integrate_with_collectors(
    e: &mut Engine,
    this: Ptr,
    step: Ptr,
    velocity: Ptr,
    cast_collector: Ptr,
    start_collector: Ptr,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_de20, crate::havok::proxy_integration::hkpcharacterproxy_proxy_motion::hkp_character_proxy_integrate_implementation(e,crate::word_as(this),crate::word_as(step),crate::word_as(velocity),crate::word_as(cast_collector),crate::word_as(start_collector),crate::word_as(Ptr::<()>::new(0)),crate::word_as(0i32)));
}

// Typed from 00cb0b80
pub fn hk_string_ptr_hk_string_ptr_ov2(e: &mut Engine, this: Ptr, text: Ptr) -> Ptr {
    const EMPTY_STRING_WORD: u32 = 0x0126_8358;
    let empty = e.mem.u32(EMPTY_STRING_WORD);
    e.mem.set_u32(this.addr(), empty);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0b10,
        crate::havok::components::assign(
            e,
            crate::word_as(-1i32),
            crate::word_as(text),
            crate::word_as(this)
        )
    );
    this
}

// Typed from 00cb0bd0
pub fn hk_string_ptr_hk_string_ptr_ov3(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    const EMPTY_STRING_WORD: u32 = 0x0126_8358;
    const MASK: u32 = 0xffff_fffe;
    let empty = e.mem.u32(EMPTY_STRING_WORD);
    e.mem.set_u32(this.addr(), empty);
    let text = e.mem.u32(other.addr()) & MASK;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0b10,
        crate::havok::components::assign(
            e,
            crate::word_as(-1i32),
            crate::word_as(Ptr::<()>::new(text)),
            crate::word_as(this)
        )
    );
    this
}

// Typed from 00cb0c00
pub fn hk_string_ptr_dtor(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0b10,
        crate::havok::components::assign(
            e,
            crate::word_as(-1i32),
            crate::word_as(Ptr::<()>::NULL),
            crate::word_as(this)
        )
    );
}

// Typed from 00cb0c10
pub fn hk_string_ptr_operator_assign(e: &mut Engine, this: Ptr, text: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0b10,
        crate::havok::components::assign(
            e,
            crate::word_as(-1i32),
            crate::word_as(text),
            crate::word_as(this)
        )
    );
    this
}

// Typed from 00cb0c30
pub fn hk_string_ptr_operator_assign_ov2(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    const MASK: u32 = 0xffff_fffe;
    let text = e.mem.u32(other.addr()) & MASK;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0b10,
        crate::havok::components::assign(
            e,
            crate::word_as(-1i32),
            crate::word_as(Ptr::<()>::new(text)),
            crate::word_as(this)
        )
    );
    this
}

// Typed from 00cb0c50
pub fn hk_string_ptr_set(e: &mut Engine, this: Ptr, text: Ptr, length: i32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0b10,
        crate::havok::components::assign(
            e,
            crate::word_as(length),
            crate::word_as(text),
            crate::word_as(this)
        )
    );
}

// Typed from 00cb1160
pub fn hkstring_query_easy_alloc(e: &mut Engine, text: Ptr, allocator: u32) -> Ptr {
    let length = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10d0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e,crate::word_as(text)); registers text).i32();
    let block = e
        .call(0x00c8_5690, &args![allocator, length.wrapping_add(1)])
        .ptr::<()>();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1090,
        crate::havok::entity_simulation::hk_string_str_cpy(
            e,
            crate::word_as(block),
            crate::word_as(text)
        )
    );
    block
}

// Typed from 00cb13c0
pub fn hk_string_str_free(e: &mut Engine, block: Ptr) {
    const FIELD_10: u32 = 0x10;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1190,
        crate::dispatch::forward::hkstring_forward_easy_free(
            e,
            crate::word_as(block),
            crate::word_as(allocator)
        )
    );
}

// Typed from 00cb1a90
pub fn hk_map_base_u32_clear_and_deallocate(e: &mut Engine, this: Ptr, allocator: Ptr) {
    const M_NUM_ELEMS: u32 = 4;
    const NOT_OWNED: u32 = 0x8000_0000;
    const SLOT: u32 = 8;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a60, crate::havok::matrix_and_memory_ops::hkmap_group::clear_empties_the_slots_and_keeps_the_ownership_flag(e,crate::word_as(this)));
    if (e.mem.u32(this.byte_add(M_NUM_ELEMS).addr()) & NOT_OWNED) == 0 {
        let bytes = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_17e0,
            crate::havok::methods::hk_map_base_u32_get_mem_size(e, crate::word_as(this))
        );
        let storage = e.mem.u32(this.addr());
        e.vcall(allocator.addr(), SLOT, &args![storage, bytes]);
    }
}

// Typed from 00cb1e40
pub fn hk_map_base_clear_and_deallocate(e: &mut Engine, this: Ptr, allocator: Ptr) {
    const M_NUM_ELEMS: u32 = 4;
    const NOT_OWNED: u32 = 0x8000_0000;
    const M_HASH_MOD: u32 = 8;
    const SLOT: u32 = 8;
    const SHIFT: u32 = 4;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1e00,
        crate::havok::world_shapes::hkmap_initialize_m_hash_mod(e, crate::word_as(this))
    );
    if (e.mem.u32(this.byte_add(M_NUM_ELEMS).addr()) & NOT_OWNED) == 0 {
        let slots = u32::from_ne_bytes(
            e.mem
                .i32(this.byte_add(M_HASH_MOD).addr())
                .wrapping_add(1)
                .to_ne_bytes(),
        );
        let storage = e.mem.u32(this.addr());
        e.vcall(allocator.addr(), SLOT, &args![storage, slots << SHIFT]);
    }
}

// Typed from 00cb1fb0
pub fn hkmap_query_m_hash_mod(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    const M_HASH_MOD: u32 = 8;
    let slot = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_18f0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_find_key(e,crate::word_as(this),crate::word_as(key)); registers this, key).u32();
    if (i32::from_ne_bytes(slot.to_ne_bytes())) <= e.mem.i32(this.byte_add(M_HASH_MOD).addr()) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_19b0,
            crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_remove(
                e,
                crate::word_as(this),
                crate::word_as(slot)
            )
        );
        return 0;
    }
    1
}

// Typed from 00cb2000
pub fn hkmap_query_m_hash_mod_2(e: &mut Engine, this: Ptr, key_low: u32, key_high: u32) -> u32 {
    const M_HASH_MOD: u32 = 8;
    let slot = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1c60,
        crate::havok::world_shapes::hk_map_base_find_key(
            e,
            crate::word_as(this),
            crate::word_as(key_low),
            crate::word_as(key_high)
        )
    );
    if (i32::from_ne_bytes(slot.to_ne_bytes())) <= e.mem.i32(this.byte_add(M_HASH_MOD).addr()) {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1d20, crate::havok::matrix_and_memory_ops::hkmap_dispatch::remove_moves_displaced_elements_back(e,crate::word_as(this),crate::word_as(slot)));
        return 0;
    }
    1
}

// Typed from 00cb26e0
pub fn hk_quaternion_set(e: &mut Engine, this: Ptr, rotation: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_2550,
        crate::havok::world_utilities::hkquaternion_link::quaternion_from_rotation(
            e,
            crate::word_as(rotation),
            crate::word_as(this)
        )
    );
}

// Typed from 00cb2830
pub fn hk_quaternion_set_and_normalize(e: &mut Engine, this: Ptr, rotation: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_2550,
        crate::havok::world_utilities::hkquaternion_link::quaternion_from_rotation(
            e,
            crate::word_as(rotation),
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0056_11c0,
        crate::havok::maths::normalize(e, crate::word_as(this))
    );
}

// Typed from 00cb84f0
pub fn bhkorienthingedbodyaction_construct(e: &mut Engine) -> Ptr {
    new_serializable(
        e,
        SERIALIZABLE_BYTES,
        &[ACTION, HINGE_BASE, ORIENT_HINGED_BODY_ACTION],
    )
}

// Typed from 00cba2d0
pub fn bhkragdolltemplate_query_operator_new(e: &mut Engine) -> Ptr {
    const ARGUMENT: u32 = 0x40;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if block == 0 {
        return Ptr::<()>::NULL;
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_a110, crate::havok::ragdoll_templates::bhkragdolltemplate_dispatch::constructs_a_template_data(e,crate::word_as(Ptr::<()>::new(block))); registers Ptr::<()>::new(block))
        .ptr::<()>()
}

// Typed from 00cbf430
pub fn setting_t_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_f2f0,
        crate::havok::world_shapes::bhkmultithreadedsystem_release(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_f4f0,
        crate::cell_refs::operations::modelloader_destruct_11(e, crate::word_as(this))
    );
}

// Typed from 00cc01c0
pub fn hkostream_query_offset(e: &mut Engine, this: Ptr, text: Ptr) -> Ptr {
    const FIELD_8: u32 = 8;
    let writer = e.mem.u32(this.addr() + FIELD_8);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0080,
        crate::havok::methods::hkostream_query_string_length(
            e,
            crate::word_as(Ptr::<()>::new(writer)),
            crate::word_as(text)
        )
    );
    this
}

// Typed from 00cc0d30
pub fn hkphavoksnapshot_query_physics_data_class(
    e: &mut Engine,
    out: Ptr,
    object: u32,
    tag: u32,
    flag: u32,
    last: u32,
) -> Ptr {
    const PHYSICS_DATA_CLASS: u32 = 0x0126_8b9c;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_0bc0, crate::havok::gsk_contacts::hkphavoksnapshot_snapshot_encoding::hkp_havok_snapshot_save_under_root_level(e,crate::word_as(out),crate::word_as(object),crate::word_as(PHYSICS_DATA_CLASS),crate::word_as(tag),crate::word_as(flag),crate::word_as(last)));
    out
}

// Typed from 00cc3b30
pub fn bhkdashpotaction_query_operator_new(e: &mut Engine) -> Ptr {
    new_serializable(
        e,
        SERIALIZABLE_BYTES,
        &[ACTION, BINARY_ACTION, DASHPOT_ACTION],
    )
}

// Typed from 00cc7500
pub fn bhkprismaticconstraint_construct(e: &mut Engine) -> Ptr {
    new_serializable(e, SERIALIZABLE_BYTES, &[CONSTRAINT, PRISMATIC_CONSTRAINT])
}

// Typed from 00cca4e0
pub fn bhk_mopp_bv_tree_shape_construct(e: &mut Engine, this: Ptr, shape: u32) -> Ptr {
    construct_classes(e, this, SHAPE_BYTES, &[SHAPE, BV_TREE, MOPP_BV_TREE]);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_a360, crate::havok::mopp_shapes_and_actions::bhkmoppbvtreeshape_dispatch::builds_the_code_and_runs_init_with_a_stack_cinfo(e, crate::word_as(this), crate::word_as(shape)); words this, shape);
    this
}

// Typed from 00ccb200
pub fn bhkplaneshape_construct(e: &mut Engine) -> Ptr {
    new_serializable(e, SHAPE_BYTES, &[SHAPE, PLANE_BASE, PLANE])
}

// Typed from 00cd0c70
pub fn hk_free_list_memory_system_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> Ptr {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_09d0, crate::havok::geometry_and_allocators::hkfreelistmemorysystem_dispatch::hk_free_list_memory_system_destructor(e,crate::word_as(this)));
    this
}

// Typed from 00cd1e20
pub fn hkvisualdebugger_invoke(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    source: u32,
    count: i32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_1d80,
        crate::havok::inertia_vectors::hkvisualdebugger_update_array_reserve(
            e, this, allocator, index, 0i32, source, count
        )
    );
}

// Typed from 00cd5530
pub fn hk_matrix3_set_mul_mat3_mat3(e: &mut Engine, destination: Ptr, a: Ptr, b: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_55b0,
        crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::hk_matrix3_set_mul_ov2(
            e,
            crate::word_as(destination),
            crate::word_as(a),
            crate::word_as(b)
        )
    );
}

// Typed from 00cd55a0
pub fn hkmatrix3_invoke(e: &mut Engine, matrix: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_5050,
        crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::hk_matrix3_invert_symmetric(
            e,
            crate::word_as(matrix)
        )
    );
}

// Typed from 00cde920
pub fn invoke(e: &mut Engine, this: Ptr, allocator: u32, index: i32, source: u32, count: i32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_e880,
        crate::havok::inertia_vectors::hk_array_update_array_reserve(
            e, this, allocator, index, 0i32, source, count
        )
    );
}

// Typed from 00ce5300
pub fn invoke_2(e: &mut Engine, this: Ptr, out: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ce_51f0,
        crate::havok::inertia_vectors::hk_matrix3_update_build_matrix(e, this, out)
    );
}

// Typed from 00cf2160
pub fn hk_swept_transform_util_warp_to_rotation(e: &mut Engine, rotation: Ptr, motion_state: Ptr) {
    const STEP: u32 = 0x30;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_1f80, crate::havok::strings_and_transforms::hkswepttransformutil_dispatch::hk_swept_transform_util_warp_to(e,crate::word_as(Ptr::<()>::new(motion_state.addr().wrapping_add(STEP))),crate::word_as(rotation),crate::word_as(motion_state)));
}

// Typed from 00cf4d80
pub fn hkp_binary_action_construct(
    e: &mut Engine,
    this: Ptr,
    entity_a: u32,
    entity_b: u32,
    user_data: u32,
) -> Ptr {
    const USER_DATA: u32 = 0x10;
    const FIELD_6: u32 = 6;
    const ACTION_VTABLE: u32 = 0x010c_c2fc;
    const WORLD: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const NAME: u32 = 0x14;
    const BINARY_ACTION_VTABLE: u32 = 0x010c_c320;
    const ENTITY_A: u32 = 0x18;
    const ENTITY_B: u32 = 0x1c;
    let action = this.addr();
    e.mem.set_u32(action + USER_DATA, user_data);
    e.mem.set_u16(action + FIELD_6, 1);
    e.mem.set_u32(action, ACTION_VTABLE);
    e.mem.set_u32(action + WORLD, 0);
    e.mem.set_u32(action + FIELD_C, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(action + NAME))
    );
    e.mem.set_u32(action, BINARY_ACTION_VTABLE);
    e.mem.set_u32(action + ENTITY_A, entity_a);
    e.mem.set_u32(action + ENTITY_B, entity_b);
    if (entity_b != 0) || (entity_a != 0) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cf_4ca0,
            crate::havok::methods::hkpbinaryaction_invoke_add_reference(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00cf5880
pub fn query(e: &mut Engine, this: Ptr) -> i32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_5840, crate::havok::runtime_helpers::support_90_constructor_writes_the_final_tables_and_numbers_dispatch::next_set_bit_walks_up_to_the_count(e,crate::word_as(this),crate::word_as(-1i32)); registers this, -1i32).i32()
}

// Typed from 00cf5990
pub fn hkp_transform_shape_hkp_transform_shape(
    e: &mut Engine,
    this: Ptr,
    child: Ptr,
    transform: Ptr,
) -> Ptr {
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const VALUE: u32 = 0xf;
    const SHAPE_VTABLE: u32 = 0x010c_c41c;
    const FIELD_10: u32 = 0x10;
    const CONTAINER_VTABLE: u32 = 0x010c_6fd0;
    const FIELD_14: u32 = 0x14;
    e.mem.set_u16(this.addr() + FIELD_6, 1);
    e.mem.set_u32(this.addr() + FIELD_8, 0);
    e.mem.set_u32(this.addr() + FIELD_C, VALUE);
    e.mem.set_u32(this.addr(), SHAPE_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_10, CONTAINER_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_14, child.addr());
    e.call(0x00c9_0510, &args![child]);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_5950, crate::havok::transform_and_triangle::hkptransformshape_dispatch::set_transform_copies_the_matrix_and_sets_the_quaternion(e,crate::word_as(this),crate::word_as(transform)));
    this
}

// Typed from 00cf6b50
pub fn clear(e: &mut Engine, this: Ptr, mode: u32) {
    const FIELD_4: u32 = 4;
    const SHIFT: u16 = 0xf;
    const CRITICAL_SECTION: u32 = 0x0126_8794;
    const LIMIT: u32 = 0xffff_ffc1;
    const LIMIT_2: u32 = 0xffff_ffe1;
    const NO_OWNER: u32 = 0xffff_fff1;
    const RECORD: u32 = 0xffff_ffc1;
    const RECORD_2: u32 = 0xffff_ffe1;
    const FIELD_6: u32 = 6;
    let base = this.addr();
    if !((e.mem.u16(base + FIELD_4) >> SHIFT) == 0) {
        return;
    }
    let owner = e.mem.u32(base);
    let section = e.mem.u32(CRITICAL_SECTION);
    e.call(0x00fd_f05c, &args![section]);
    if ((owner == LIMIT) || (owner == LIMIT_2)) || (owner == NO_OWNER) {
        e.mem
            .set_u32(base, if mode != 1 { RECORD } else { RECORD_2 });
    }
    let marks = e.mem.u16(base + FIELD_6);
    e.mem.set_u16(base + FIELD_6, marks << 1);
    let count = e.mem.u16(base + FIELD_4);
    e.mem.set_u16(base + FIELD_4, count.wrapping_add(1));
    let section = e.mem.u32(CRITICAL_SECTION);
    e.call(0x00fd_f100, &args![section]);
}

// Typed from 00cf6bc0
pub fn update_enter_critical_section(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const SHIFT: u16 = 0xf;
    const CRITICAL_SECTION: u32 = 0x0126_8794;
    const FIELD_6: u32 = 6;
    const NO_OWNER: u32 = 0xffff_fff1;
    let base = this.addr();
    if !((e.mem.u16(base + FIELD_4) >> SHIFT) == 0) {
        return;
    }
    let section = e.mem.u32(CRITICAL_SECTION);
    e.call(0x00fd_f05c, &args![section]);
    let token = u32::from_le_bytes({
        let b = (engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_7a40,
            crate::havok::unplaced_b_g5::current_thread_id_u64(e)
        ))
        .to_le_bytes();
        [b[0], b[1], b[2], b[3]]
    });
    let marks = e.mem.u16(base + FIELD_6);
    let count = e.mem.u16(base + FIELD_4);
    e.mem.set_u16(base + FIELD_4, count.wrapping_add(1));
    e.mem.set_u16(base + FIELD_6, (marks << 1) | 1);
    if e.mem.u32(base) == NO_OWNER {
        e.mem.set_u32(base, token);
    }
    e.call(0x00fd_f100, &args![section]);
}

// Typed from 00cf6c10
pub fn test_enter_critical_section(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_4: u32 = 4;
    const SHIFT: u16 = 0xf;
    const CRITICAL_SECTION: u32 = 0x0126_8794;
    let base = this.addr();
    if !((e.mem.u16(base + FIELD_4) >> SHIFT) == 0) {
        return true;
    }
    let section = e.mem.u32(CRITICAL_SECTION);
    e.call(0x00fd_f05c, &args![section]);
    let token = u32::from_le_bytes({
        let b = (engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_7a40,
            crate::havok::unplaced_b_g5::current_thread_id_u64(e)
        ))
        .to_le_bytes();
        [b[0], b[1], b[2], b[3]]
    });
    let same = e.mem.u32(base) == token;
    e.call(0x00fd_f100, &args![section]);
    same
}

// Typed from 00cf6d30
pub fn initialize_offset(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const SHIFT: u16 = 0xf;
    const NO_OWNER: u32 = 0xffff_fff1;
    let base = this.addr();
    if !((e.mem.u16(base + FIELD_4) >> SHIFT) == 0) {
        e.mem.set_u32(base, NO_OWNER);
        e.mem.set_u16(base + FIELD_4, 0);
    }
}

// Typed from 00cfc550
pub fn hkp_collision_dispatcher_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const M_MEM_SIZE_AND_FLAGS: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_c140,
        super::collision_manifolds::destroy_dispatcher(e, crate::word_as(this))
    );
    if (flags & 1) != 0 {
        let size = u32::from(e.mem.u16(this.byte_add(M_MEM_SIZE_AND_FLAGS).addr()));
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00cfd660
pub fn hkp_simple_constraint_contact_mgr_get_all_contact_point_ids(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) {
    const FIELD_20: u32 = 0x20;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_d9f0, crate::havok::simple_contacts::hkpsimpleconstraintcontactmgr_contact_event::hkp_dynamics_cp_id_mgr_get_all_used_ids(e,crate::word_as(Ptr::<()>::new(this.addr() + FIELD_20)),crate::word_as(out)));
}

// Typed from 00cfd720
pub fn hkp_simple_constraint_contact_mgr_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_3C: u32 = 0x3c;
    const RECORD: u32 = 0x010c_c984;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_44: u32 = 0x44;
    const FIELD_58: u32 = 0x58;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_50: u32 = 0x50;
    const FIELD_14: u32 = 0x14;
    const RECORD_2: u32 = 0x0102_e388;
    let base = this.addr();
    let atom = e.mem.u32(base + FIELD_3C);
    e.mem.set_u32(base, RECORD);
    if e.mem.u16(atom + FIELD_4) != 0 {
        let world = e.mem.u32(base + FIELD_C);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb3dd0,
            crate::havok::world_simulation::remove_constraint_immediately(
                e,
                crate::word_as(world),
                crate::word_as(base + FIELD_44),
                crate::word_as(1u32)
            )
        );
    }
    e.mem.set_u32(base + FIELD_58, 0);
    e.mem.set_u32(base + FIELD_5C, 0);
    e.mem.set_u32(base + FIELD_50, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_40b0,
        crate::havok::inertia_vectors::destruct_instance(e, crate::word_as(base + FIELD_44))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_da50,
        crate::havok::methods::hkp_simple_contact_constraint_data_destructor(
            e,
            crate::word_as(Ptr::<()>::new(base + FIELD_14))
        )
    );
    e.mem.set_u32(base, RECORD_2);
}

// Typed from 00cfd780
pub fn hkp_simple_constraint_contact_mgr_factory_create_contact_mgr(
    e: &mut Engine,
    this: Ptr,
    collidable_a: u32,
    collidable_b: u32,
    _unused_3: u32,
) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x80;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x80;
    const FIELD_8: u32 = 8;
    let body_a = collidable_a.wrapping_add(u32::from_ne_bytes(
        i32::from(e.mem.i8(collidable_a + FIELD_10)).to_ne_bytes(),
    ));
    let body_b = collidable_b.wrapping_add(u32::from_ne_bytes(
        i32::from(e.mem.i8(collidable_b + FIELD_10)).to_ne_bytes(),
    ));
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block + FIELD_4, VALUE);
    let world = e.mem.u32(this.addr() + FIELD_8);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_d670,
        super::collision_manifolds::construct_contact_manager(
            e,
            Ptr::new(block),
            world,
            body_a,
            body_b
        )
    )
}

// Typed from 00d049d0
pub fn hkjobqueue_update_offset(e: &mut Engine, this: Ptr, flag: u32) {
    const FIELD_18: u32 = 0x18;
    const STEP: u32 = 0x1c;
    let data = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_4400,
        crate::havok::lifecycle::hk_job_queue_lock_queue(e, crate::word_as(this), 0u32)
    );
    let shared = e.mem.u32(this.addr() + FIELD_18);
    e.mem.set_u32(shared.wrapping_add(STEP), flag);
    if flag == 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_44f0,
            crate::havok::inertia_vectors::hkjobqueue_update_offset(e, this, crate::word_as(data))
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00d0_4420,
        crate::dispatch::forward::hk_job_queue_unlock_queue(
            e,
            crate::word_as(this),
            crate::word_as(data)
        )
    );
}

// Typed from 00d04b50
pub fn hk_job_queue_add_job(e: &mut Engine, this: Ptr, job: Ptr, flag: u32) {
    let data = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_4400,
        crate::havok::lifecycle::hk_job_queue_lock_queue(e, crate::word_as(this), 0u32)
    );
    typed_call!(
        super::FAMILY,
        0x00d0_4b00,
        super::object_patches::hk_job_queue_add_job_queue_locked(
            e,
            this,
            Ptr::new(data),
            job,
            flag
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00d0_4420,
        crate::dispatch::forward::hk_job_queue_unlock_queue(
            e,
            crate::word_as(this),
            crate::word_as(data)
        )
    );
}

// Typed from 00d05190
pub fn hkjobqueue_query(e: &mut Engine, this: Ptr, job_out: Ptr, no_wait: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00d0_4e80,
        super::object_patches::get_next_job(e, this, 0, job_out, no_wait)
    )
}

// Typed from 00d07030
pub fn hk_statistics_collector_add_string_ptr(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    string_ptr: u32,
) {
    const MASK: u32 = 0xffff_fffe;
    const SLOT: u32 = 0x14;
    const CHUNK_KIND_STRING: u32 = 3;
    let text = e.mem.u32(string_ptr) & MASK;
    if text == 0 {
        return;
    }
    let length = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10d0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e,crate::word_as(text)); registers text).u32();
    let allocated = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_6f80,
        crate::havok::methods::hk_statistics_collector_get_allocated_size(
            e,
            crate::word_as(text),
            crate::word_as(length)
        )
    );
    e.vcall(
        this.addr(),
        SLOT,
        &args![CHUNK_KIND_STRING, name, text, length, allocated],
    );
}

// Typed from 00d089c0
pub fn hkpaabbtreeworldmanager_invoke_step(e: &mut Engine, this: Ptr, object: u32) {
    const STEP: u32 = 0x14;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_8570,
        crate::havok::hkpaabbtreeworldmanager::removes_a_listed_collidable_by_moving_the_last_one_in(
            e,
            Ptr::new(this.addr().wrapping_sub(STEP)),
            object
        )
    );
}

// Typed from 00d089d0
pub fn hkpaabbtreeworldmanager_invoke_step_2(e: &mut Engine, this: Ptr, object: u32) {
    const STEP: u32 = 0x14;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_8570,
        crate::havok::hkpaabbtreeworldmanager::removes_a_listed_collidable_by_moving_the_last_one_in(
            e,
            Ptr::new(this.addr().wrapping_sub(STEP)),
            object
        )
    );
}

// Typed from 00d089e0
pub fn hkpaabbtreeworldmanager_invoke_step_3(e: &mut Engine, this: Ptr, object: u32) {
    const STEP: u32 = 0x18;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_8570,
        crate::havok::hkpaabbtreeworldmanager::removes_a_listed_collidable_by_moving_the_last_one_in(
            e,
            Ptr::new(this.addr().wrapping_sub(STEP)),
            object
        )
    );
}

// Typed from 00d08a90
pub fn hkpaabbtreeworldmanager_update_offset(e: &mut Engine, this: Ptr, entity: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_49: u32 = 0x49;
    const FIELD_48: u32 = 0x48;
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 0x10;
    let base = this.addr();
    if e.mem.u8(base + FIELD_4) == 0 {
        return;
    }
    e.mem.set_u8(base + FIELD_49, 1);
    e.mem.set_u8(base + FIELD_48, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_8940,
        crate::havok::hkpaabbtreeworldmanager::inserts_an_absent_key_with_the_value_one(
            e,
            Ptr::new(base.wrapping_sub(STEP)),
            entity.wrapping_add(STEP_2)
        )
    );
}

// Typed from 00d08fb0
pub fn hkpaabbtreeworldmanager_update_offset_2(e: &mut Engine, this: Ptr, object: u32) {
    const FIELD_55: u32 = 0x55;
    const FIELD_54: u32 = 0x54;
    const STEP: u32 = 0x14;
    const STEP_2: u32 = 0x10;
    let base = this.addr();
    e.mem.set_u8(base + FIELD_55, 1);
    e.mem.set_u8(base + FIELD_54, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_8c90,
        crate::havok::components::push_back_to_active_list(
            e,
            crate::word_as(Ptr::<()>::new(base.wrapping_sub(STEP))),
            crate::word_as(object.wrapping_add(STEP_2))
        )
    );
}

// Typed from 00d08fd0
pub fn hkpaabbtreeworldmanager_update_offset_3(e: &mut Engine, this: Ptr, object: u32) {
    const FIELD_51: u32 = 0x51;
    const FIELD_50: u32 = 0x50;
    const STEP: u32 = 0x18;
    const STEP_2: u32 = 0x10;
    let base = this.addr();
    e.mem.set_u8(base + FIELD_51, 1);
    e.mem.set_u8(base + FIELD_50, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_8c90,
        crate::havok::components::push_back_to_active_list(
            e,
            crate::word_as(Ptr::<()>::new(base.wrapping_sub(STEP))),
            crate::word_as(object.wrapping_add(STEP_2))
        )
    );
}

// Typed from 00d08ff0
pub fn hkpaabbtreeworldmanager_update_offset_4(e: &mut Engine, array: u32, world: u32) {
    const FIELD_4: u32 = 4;
    e.mem.set_u32(array + FIELD_4, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_8ac0,
        crate::havok::hkpaabbtreeworldmanager::gathers_the_active_islands_and_the_world_entities(
            e, array, world
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_8b90,
        crate::havok::hkpaabbtreeworldmanager::gathers_the_inactive_islands_and_the_fixed_island(
            e, array, world
        )
    );
}

// Typed from 00d099a0
pub fn hkpaabbtreeworldmanager_invoke_offset(
    e: &mut Engine,
    this: Ptr,
    array: u32,
    job_queue: u32,
    thread_pool: u32,
) {
    const FIELD_48: u32 = 0x48;
    const FIELD_28: u32 = 0x28;
    const FIELD_10: u32 = 0x10;
    let base = this.addr();
    if e.mem.u32(base + FIELD_48) == 0 {
        return;
    }
    let world = e.mem.u32(base + FIELD_28);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_94a0,
        crate::havok::hkpaabbtreeworldmanager::build_kd_tree(
            e,
            this,
            base + FIELD_10,
            array,
            world,
            job_queue,
            thread_pool
        )
    );
}

// Typed from 00d0ac40
pub fn hkpkdtreeworldmanager_invoke_in_order(
    e: &mut Engine,
    this: Ptr,
    tree_slot: Ptr,
    collidables: Ptr,
    job_queue: Ptr,
    workers: Ptr,
) {
    if (job_queue.addr() != 0) && (workers.addr() != 0) {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_a810, crate::havok::linear_casting::hkpkdtreeworldmanager_numeric::runs_a_job_on_the_queue_and_waits(e,crate::word_as(this),crate::word_as(tree_slot),crate::word_as(collidables),crate::word_as(job_queue),crate::word_as(workers)));
    } else {
        engine_core::typed_call!(
            super::FAMILY,
            0x00d0_a560,
            super::simulation_operations::build_tree_single_threaded(
                e,
                this,
                tree_slot,
                collidables
            )
        );
    }
}

// Typed from 00d0c970
pub fn hkp_continuous_simulation_reset_collision_information_for_entities(
    e: &mut Engine,
    this: Ptr,
    entities: u32,
    count: i32,
    unused_3: u32,
    flags: u32,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_a430, crate::havok::methods::hkp_simulation_reset_collision_information_for_entities(e, crate::word_as(this), crate::word_as(entities), crate::word_as(count), crate::word_as(unused_3), crate::word_as(flags)); words this, entities, count, unused_3, flags);
    if (flags & 1) != 0 {
        if count == 1 {
            let entity = e.mem.u32(entities);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d0c3e0,
                crate::havok::world_simulation::cancel_entity_events(
                    e,
                    crate::word_as(this),
                    crate::word_as(entity)
                )
            );
        } else {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d0c290,
                crate::havok::world_simulation::cancel_body_events(
                    e,
                    crate::word_as(this),
                    crate::word_as(entities),
                    crate::word_as(count)
                )
            );
        }
    }
}

// Typed from 00d119c0
pub fn get_aabb(e: &mut Engine, this: Ptr, index: u32, out: u32) {
    const NODES: u32 = 0xa0;
    const SHIFT: u32 = 4;
    let nodes = e.mem.u32(this.byte_add(NODES).addr());
    let node = nodes.wrapping_add(e.mem.u32(index) << SHIFT);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d1_1650,
        crate::havok::hkp3axissweep::get_aabb_from_node(e, this.cast(), Ptr::new(node), out)
    );
}

// Typed from 00d182a0
pub fn hkp3axissweep_initialize(
    e: &mut Engine,
    world_min: u32,
    world_max: u32,
    marker_request: i32,
) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0xe0;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0xe0;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let heap = e.mem.u32(router + FIELD_10);
    let object = e.vcall(heap, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(object + FIELD_4, VALUE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d1_3bd0,
        crate::havok::hkp3axissweep::hkp_3_axis_sweep(
            e,
            Ptr::new(object),
            world_min,
            world_max,
            marker_request
        )
    )
    .cast()
}

// Typed from 00d1a2d0
pub fn hkp_3_axis_sweep_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d1_82e0,
        crate::havok::hkp3axissweep::hkp_3_axis_sweep_destructor(e, this.cast())
    );
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let size = u32::from(e.mem.u16(this.addr() + FIELD_4));
        let heap = e.mem.u32(router + FIELD_10);
        e.vcall(heap, SLOT, &args![this.addr(), size]);
    }
    this
}

// Typed from 00d1d490
pub fn hkaabbtreequeryutils_invoke(
    e: &mut Engine,
    tree: Ptr,
    start: Ptr,
    stop: Ptr,
    rays: Ptr,
    collectors: Ptr,
    fractions: Ptr,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d1_bfa0,
        crate::havok::animation_and_bounds::hkaabbtreequeryutils_movement::cast_four_rays_narrow(
            e,
            crate::word_as(tree),
            crate::word_as(start),
            crate::word_as(stop),
            crate::word_as(rays),
            crate::word_as(collectors),
            crate::word_as(fractions)
        )
    );
}

// Typed from 00d1d4a0
pub fn hkaabbtreequeryutils_query(e: &mut Engine, tree: Ptr, query: Ptr, array: Ptr) -> u32 {
    if tree.addr() == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_c560, crate::havok::animation_and_bounds::hkaabbtreequeryutils_movement::query_aabb_narrow_applies_scale_and_offset(e,crate::word_as(tree),crate::word_as(query),crate::word_as(Ptr::<()>::new(0)),crate::word_as(array),crate::word_as(Ptr::<()>::new(0)),crate::word_as(0i32)); registers tree,
            query,
            Ptr::<()>::new(0),
            array,
            Ptr::<()>::new(0),
            0i32)
    .u32()
}

// Typed from 00d1d4d0
pub fn hkaabbtreequeryutils_query_2(
    e: &mut Engine,
    tree: Ptr,
    query: Ptr,
    cursor: Ptr,
    max_count: i32,
) -> u32 {
    if tree.addr() == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_c560, crate::havok::animation_and_bounds::hkaabbtreequeryutils_movement::query_aabb_narrow_applies_scale_and_offset(e,crate::word_as(tree),crate::word_as(query),crate::word_as(Ptr::<()>::new(0)),crate::word_as(Ptr::<()>::new(0)),crate::word_as(cursor),crate::word_as(max_count)); registers tree,
            query,
            Ptr::<()>::new(0),
            Ptr::<()>::new(0),
            cursor,
            max_count)
    .u32()
}

// Typed from 00d1d500
pub fn hkaabbtreequeryutils_query_3(e: &mut Engine, tree: Ptr, query: Ptr, collector: Ptr) -> u32 {
    if tree.addr() == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_c560, crate::havok::animation_and_bounds::hkaabbtreequeryutils_movement::query_aabb_narrow_applies_scale_and_offset(e,crate::word_as(tree),crate::word_as(query),crate::word_as(collector),crate::word_as(Ptr::<()>::new(0)),crate::word_as(Ptr::<()>::new(0)),crate::word_as(0i32)); registers tree,
            query,
            collector,
            Ptr::<()>::new(0),
            Ptr::<()>::new(0),
            0i32)
    .u32()
}

// Typed from 00d1d530
pub fn hkaabbtreequeryutils_invoke_2(
    e: &mut Engine,
    tree: Ptr,
    start: Ptr,
    stop: Ptr,
    rays: Ptr,
    collectors: Ptr,
    fractions: Ptr,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d1_ca00,
        crate::havok::animation_and_bounds::hkaabbtreequeryutils_movement::cast_four_rays_float16(
            e,
            crate::word_as(tree),
            crate::word_as(start),
            crate::word_as(stop),
            crate::word_as(rays),
            crate::word_as(collectors),
            crate::word_as(fractions)
        )
    );
}

// Typed from 00d1d540
pub fn hkaabbtreequeryutils_query_4(
    e: &mut Engine,
    tree: Ptr,
    query: Ptr,
    cursor: Ptr,
    max_count: i32,
) -> u32 {
    if tree.addr() == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_ce50, crate::havok::animation_and_bounds::hkaabbtreequeryutils_movement::query_aabb_float16(e,crate::word_as(tree),crate::word_as(query),crate::word_as(Ptr::<()>::new(0)),crate::word_as(Ptr::<()>::new(0)),crate::word_as(cursor),crate::word_as(max_count)); registers tree,
            query,
            Ptr::<()>::new(0),
            Ptr::<()>::new(0),
            cursor,
            max_count)
    .u32()
}

// Typed from 00d1d570
pub fn hk_aabb_tree_query_utils_query_aabb_uint(
    e: &mut Engine,
    tree: Ptr,
    query: Ptr,
    collector: Ptr,
) -> u32 {
    if tree.addr() == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_d240, crate::havok::animation_and_bounds::hkaabbtreequeryutils_movement::query_aabb_wide(e,crate::word_as(tree),crate::word_as(query),crate::word_as(collector),crate::word_as(Ptr::<()>::new(0)),crate::word_as(Ptr::<()>::new(0)),crate::word_as(0i32)); registers tree,
            query,
            collector,
            Ptr::<()>::new(0),
            Ptr::<()>::new(0),
            0i32)
    .u32()
}

// Typed from 00d272e0
pub fn hk_buffered_stream_writer_flush(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 0x14;
    let flushed = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_7210,
        crate::havok::collision_agents::hk_buffered_stream_writer_flush_buffer(
            e,
            crate::word_as(this)
        )
    );
    let stream = e.mem.u32(this.addr() + FIELD_8);
    if stream == 0 {
        return flushed;
    }
    e.vcall(stream, SLOT, &args![]).u32()
}

// Typed from 00d27520
pub fn hk_buffered_stream_writer_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x010c_e448;
    const FIELD_8: u32 = 8;
    const FIELD_18: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let t = this.addr();
    e.mem.set_u32(t, VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_72e0,
        crate::havok::operations::hk_buffered_stream_writer_flush(e, crate::word_as(this))
    );
    let stream = e.mem.u32(t + FIELD_8);
    if stream != 0 {
        e.call(0x00c9_05b0, &args![stream]);
    }
    if e.mem.u8(t + FIELD_18) != 0 {
        let buffer = e.mem.u32(t + FIELD_C);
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
                crate::word_as(buffer)
            )
        );
    }
    e.mem.set_u32(t, BASE_VTABLE);
}

// Typed from 00d2bc30
pub fn construct_buffered_reader(e: &mut Engine, this: Ptr, stream: u32, size: u32) -> Ptr {
    const FIELD_8: u32 = 8;
    const FIELD_6: u32 = 6;
    const VTABLE: u32 = 0x010c_e688;
    const FIELD_C: u32 = 0xc;
    let t = this.addr();
    e.mem.set_u32(t + FIELD_8, stream);
    e.mem.set_u16(t + FIELD_6, 1);
    e.mem.set_u32(t, VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_bbd0,
        crate::havok::methods::construct_stream_buffer(
            e,
            crate::word_as(Ptr::<()>::new(t + FIELD_C)),
            crate::word_as(size)
        )
    );
    let stream = e.mem.u32(t + FIELD_8);
    e.call(0x00c9_0510, &args![stream]);
    this
}

// Typed from 00d2bc70
pub fn destroy_buffered_reader(e: &mut Engine, this: Ptr) {
    const FIELD_8: u32 = 8;
    const VTABLE: u32 = 0x010c_e688;
    const FIELD_C: u32 = 0xc;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let t = this.addr();
    let stream = e.mem.u32(t + FIELD_8);
    e.mem.set_u32(t, VTABLE);
    e.call(0x00c9_05b0, &args![stream]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_bc10,
        crate::havok::methods::destruct_stream_buffer(
            e,
            crate::word_as(Ptr::<()>::new(t + FIELD_C))
        )
    );
    e.mem.set_u32(t, BASE_VTABLE);
}

// Typed from 00d2be80
pub fn hk_stdio_stream_writer_write(e: &mut Engine, this: Ptr, buffer: Ptr, size: u32) -> i32 {
    const FILE: u32 = 8;
    let file = Ptr::<()>::new(e.mem.u32(this.byte_add(FILE).addr()));
    if file.is_null() {
        return 0;
    }
    let written = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_b086,
        crate::crt::stdio::fwrite(
            e,
            crate::word_as(buffer),
            1u32,
            crate::word_as(size),
            crate::word_as(file)
        )
    ))
    .i32();
    if written < 1 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d2_be50,
            crate::havok::collision_agents::hkstdiostreamwriter_update_crt_fclose(
                e,
                crate::word_as(this)
            )
        );
    }
    written
}

// Typed from 00d2bfb0
pub fn hkstdiostreamwriter_destruct(e: &mut Engine, this: Ptr) {
    const STDIO_STREAM_WRITER_VTABLE: u32 = 0x010c_e6f4;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(this.addr(), STDIO_STREAM_WRITER_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_be50,
        crate::havok::collision_agents::hkstdiostreamwriter_update_crt_fclose(
            e,
            crate::word_as(this)
        )
    );
    e.mem.set_u32(this.addr(), BASE_OBJECT_VTABLE);
}

// Typed from 00d2ec30
pub fn hkp_symmetric_agent_linear_cast_bv_tree_stream_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    third: u32,
    fourth: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_de20,
        crate::havok::hkpbvtreestreamagent::hkp_bv_tree_stream_agent_update_shape_collection_filter(
            e, this, body_b, body_a, third, fourth
        )
    );
}

// Typed from 00d32030
pub fn hkp_height_field_agent_linear_cast(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_1d30, crate::havok::gsk_contacts::hkpheightfieldagent_conversion::hkp_height_field_agent_static_linear_cast(e,crate::word_as(body_a),crate::word_as(body_b),crate::word_as(input),crate::word_as(cast_collector),crate::word_as(start_collector)));
}

// Typed from 00d32150
pub fn hkp_height_field_agent_get_penetrations(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_17d0, crate::havok::gsk_contacts::hkpheightfieldagent_conversion::hkp_height_field_agent_static_get_penetrations(e,crate::word_as(body_a),crate::word_as(body_b),crate::word_as(input),crate::word_as(collector)));
}

// Typed from 00d32170
pub fn hkp_height_field_agent_get_closest_points(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_19e0, crate::havok::gsk_contacts::hkpheightfieldagent_conversion::hkp_height_field_agent_static_get_closest_points(e,crate::word_as(body_a),crate::word_as(body_b),crate::word_as(input),crate::word_as(collector)));
}

// Typed from 00d33740
pub fn hkp_convex_list_agent_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    stats: Ptr,
    _unused_3: u32,
) {
    const FIELD_84: u32 = 0x84;
    const FIELD_8: u32 = 8;
    const FIELD_30: u32 = 0x30;
    if !((e.mem.u8(this.addr() + FIELD_84)) != 0) {
        let nested = e.mem.u32(stats.addr() + FIELD_8);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_7250, crate::havok::box_contacts::hkpagentmachineutil_sdk::hkp_agent_machine_util_calc_1n_statistics(e,crate::word_as(this.addr() + FIELD_30),crate::word_as(nested),crate::word_as(stats.addr())));
    }
}

// Typed from 00d33770
pub fn hkp_convex_list_agent_invalidate_tim(e: &mut Engine, this: Ptr, word: u32) {
    const FIELD_84: u32 = 0x84;
    const FIELD_30: u32 = 0x30;
    if (e.mem.u8(this.addr() + FIELD_84)) != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00da_beb0, crate::havok::gsk_contacts::hkpgskbaseagent_sdk::stores_the_constant_and_clears_sixteen_bytes(e,crate::word_as(this.addr()),crate::word_as(word)));
    } else {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00da_3510, crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_invalidate_tim(e,crate::word_as(this.addr() + FIELD_30),crate::word_as(word)));
    }
}

// Typed from 00d337a0
pub fn hkp_convex_list_agent_warp_time(
    e: &mut Engine,
    this: Ptr,
    first: f32,
    second: f32,
    word: u32,
) {
    const FIELD_84: u32 = 0x84;
    const FIELD_30: u32 = 0x30;
    let first = engine_core::x87::x87_quiet(first).to_bits();
    let second = engine_core::x87::x87_quiet(second).to_bits();
    if (e.mem.u8(this.addr() + FIELD_84)) != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00da_bed0,
            crate::havok::gsk_contacts::hkpgskbaseagent_sdk::hkp_gsk_base_agent_warp_time(
                e,
                crate::word_as(this.addr()),
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(word)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00da_35f0,
            crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_warp_time(
                e,
                crate::word_as(this.addr() + FIELD_30),
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(word)
            )
        );
    }
}

// Typed from 00d337f0
pub fn hkp_convex_list_agent_remove_point(e: &mut Engine, this: Ptr, word: u32) {
    const FIELD_84: u32 = 0x84;
    if (e.mem.u8(this.addr() + FIELD_84)) != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00da_cb20,
            crate::havok::gsk_contacts::hkpgskfagent_sdk::answers_the_count_when_the_id_is_missing(
                e,
                crate::word_as(this.addr()),
                crate::word_as(word)
            )
        );
    }
}

// Typed from 00d33810
pub fn hkp_convex_list_agent_commit_potential(e: &mut Engine, this: Ptr, word: u32) {
    const FIELD_84: u32 = 0x84;
    if (e.mem.u8(this.addr() + FIELD_84)) != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00da_cb60,
            crate::havok::gsk_contacts::hkpgskfagent_sdk::stores_the_id_in_the_first_free_entry(
                e,
                crate::word_as(this.addr()),
                crate::word_as(word)
            )
        );
    }
}

// Typed from 00d33830
pub fn hkp_convex_list_agent_create_zombie(e: &mut Engine, this: Ptr, word: u32) {
    const FIELD_84: u32 = 0x84;
    if (e.mem.u8(this.addr() + FIELD_84)) != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00da_cba0, crate::havok::gsk_contacts::hkpgskfagent_sdk::clears_the_two_bytes_of_the_entry_with_the_id(e,crate::word_as(this.addr()),crate::word_as(word)));
    }
}

// Typed from 00d33890
pub fn hkp_convex_list_agent_cleanup(e: &mut Engine, this: Ptr, word: u32) {
    const FIELD_8: u32 = 8;
    const FIELD_84: u32 = 0x84;
    const FIELD_30: u32 = 0x30;
    const FIELD_80: u32 = 0x80;
    const SLOT: u32 = 0;
    let this = this.addr();
    let owner = e.mem.u32(this + FIELD_8);
    if e.mem.u8(this + FIELD_84) != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00da_d640,
            crate::havok::gsk_contacts::hkpgskmanifoldutil_manifold::hkgsk_manifold_cleanup(
                e,
                crate::word_as(this + FIELD_30),
                crate::word_as(owner),
                crate::word_as(word)
            )
        );
    } else {
        let key = e.mem.u32(this + FIELD_80);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00da_42b0,
            crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_destroy(
                e,
                crate::word_as(this + FIELD_30),
                crate::word_as(key),
                crate::word_as(owner),
                crate::word_as(word)
            )
        );
    }
    e.vcall(this, SLOT, &args![1u32]);
}

// Typed from 00d33b70
pub fn hkp_convex_list_agent_get_closest_points(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_39d0, crate::havok::convex_list::hkpconvexlistagent_agent::hkp_convex_list_agent_static_get_closest_points(e,crate::word_as(body_a),crate::word_as(body_b),crate::word_as(input),crate::word_as(collector)));
}

// Typed from 00d33c80
pub fn hkp_convex_list_agent_get_penetrations(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_3b90, crate::havok::convex_list::hkpconvexlistagent_agent::hkp_convex_list_agent_static_get_penetrations(e,crate::word_as(body_a),crate::word_as(body_b),crate::word_as(input),crate::word_as(collector)));
}

// Typed from 00d33da0
pub fn hkp_convex_list_agent_linear_cast(
    e: &mut Engine,
    _this: u32,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_3ca0, crate::havok::convex_list::hkpconvexlistagent_link::convex_cast_forwards_only_when_the_collector_flag_is_set(e,crate::word_as(first),crate::word_as(second),crate::word_as(input),crate::word_as(cast_collector),crate::word_as(start_collector)));
}

// Typed from 00d34770
pub fn hkp_simple_closest_contact_collector_reset(e: &mut Engine, this: Ptr) {
    const FAR_DISTANCE: u32 = 0x0104_da48;
    const FIELD_8: u32 = 8;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_4: u32 = 4;
    let far = engine_core::x87::x87_quiet_bits(e.mem.u32(FAR_DISTANCE));
    e.mem.set_u8(this.addr() + FIELD_8, 0);
    e.mem.set_u32(this.addr() + FIELD_2C, far);
    e.mem.set_u32(this.addr() + FIELD_4, far);
}

// Typed from 00d34aa0
pub fn hkp_symmetric_agent_linear_cast_convex_list_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    third: u32,
    fourth: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_38e0,
        crate::havok::collision_agents::hkp_convex_list_agent_update_shape_collection_filter(
            e,
            crate::word_as(this),
            crate::word_as(second),
            crate::word_as(first),
            crate::word_as(third),
            crate::word_as(fourth)
        )
    );
}

// Typed from 00d36960
pub fn hkp_list_agent_linear_cast(
    e: &mut Engine,
    _this: Ptr,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00d3_6930,
        crate::dispatch::forward::hkplistagent_forward_linear_cast_body(
            e,
            crate::word_as(a),
            crate::word_as(b),
            crate::word_as(c),
            crate::word_as(d),
            crate::word_as(f)
        )
    );
}

// Typed from 00d36cc0
pub fn hkp_symmetric_agent_linear_cast_hkp_list_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_68c0,
        crate::havok::collision_agents::hkp_list_agent_update_shape_collection_filter(
            e,
            crate::word_as(this),
            crate::word_as(second),
            crate::word_as(first),
            crate::word_as(third),
            crate::word_as(fourth)
        )
    );
}

// Typed from 00d37690
pub fn hkp_multi_ray_convex_agent_get_penetrations(
    e: &mut Engine,
    _this: u32,
    body_a: Ptr,
    body_b: Ptr,
    input: u32,
    collector: Ptr,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_74f0, crate::havok::multi_shape::hkpmultirayconvexagent_scene::hkp_multi_ray_convex_agent_static_get_penetrations(e,crate::word_as(body_a),crate::word_as(body_b),crate::word_as(input),crate::word_as(collector)));
}

// Typed from 00d39130
pub fn query_2(e: &mut Engine, word_1: u32, word_2: u32, word_3: u32, word_4: u32) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_90e0,
        crate::havok::collision_agents::get_count_3(
            e,
            crate::word_as(word_1),
            crate::word_as(word_2),
            crate::word_as(word_3),
            crate::word_as(word_4)
        )
    )
}

// Typed from 00d3c590
pub fn hkp_sphere_box_agent_get_penetrations(
    e: &mut Engine,
    _this: u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_c440, crate::havok::island_solver::hkpsphereboxagent_dispatch::hkp_sphere_box_agent_static_get_penetrations(e,crate::word_as(a),crate::word_as(b),crate::word_as(c),crate::word_as(d)));
}

// Typed from 00d3e510
pub fn hkp_sphere_capsule_agent_get_penetrations(
    e: &mut Engine,
    _this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: u32,
    collector: Ptr,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_e330, crate::havok::island_solver::hkpspherecapsuleagent_request::hkp_sphere_capsule_agent_static_get_penetrations(e,crate::word_as(body_a),crate::word_as(body_b),crate::word_as(input),crate::word_as(collector)));
}

// Typed from 00d3fcc0
pub fn hkp_sphere_sphere_agent_get_penetrations(
    e: &mut Engine,
    _this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: u32,
    collector: Ptr,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_f6a0,
        crate::havok::island_solver::hkpspheresphereagent_dispatch::static_penetration(
            e,
            crate::word_as(body_a),
            crate::word_as(body_b),
            crate::word_as(input),
            crate::word_as(collector)
        )
    );
}

// Typed from 00d3fe70
pub fn query_3(e: &mut Engine, owner: u32, object: Ptr, receiver: u32, argument: u32) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_fe10,
        crate::havok::inertia_vectors::get_offset(e, owner, object, receiver, argument)
    )
}

// Typed from 00d406a0
pub fn hkp_box_box_agent_get_closest_points(
    e: &mut Engine,
    _this: u32,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_0470, crate::havok::box_contacts::hkpboxboxagent_link::hkp_box_box_agent_static_get_closest_points(e,crate::word_as(body_a),crate::word_as(body_b),crate::word_as(input),crate::word_as(collector)));
}

// Typed from 00d408c0
pub fn hkp_box_box_agent_get_penetrations(
    e: &mut Engine,
    _this: u32,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_06c0,
        crate::havok::box_contacts::hkpboxboxagent_link::hkp_box_box_agent_static_get_penetrations(
            e,
            crate::word_as(body_a),
            crate::word_as(body_b),
            crate::word_as(input),
            crate::word_as(collector)
        )
    );
}

// Typed from 00d43600
pub fn hkp_symmetric_agent_linear_cast_transform_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    third: u32,
    fourth: u32,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_2fc0, crate::havok::transform_and_triangle::hkptransformagent_agent::hkp_transform_agent_update_shape_collection_filter(e,crate::word_as(this),crate::word_as(body_b),crate::word_as(body_a),crate::word_as(third),crate::word_as(fourth)));
}

// Typed from 00d46180
pub fn hkp_symmetric_agent_linear_cast_bv_agent_update_shape_collection_filter(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    third: u32,
    fourth: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_5350,
        crate::havok::collision_agents::hkp_bv_agent_update_shape_collection_filter(
            e,
            crate::word_as(this),
            crate::word_as(body_b),
            crate::word_as(body_a),
            crate::word_as(third),
            crate::word_as(fourth)
        )
    );
}

// Typed from 00d468a0
pub fn memory_track_stream_writer_write(e: &mut Engine, this: Ptr, source: u32, size: i32) -> i32 {
    const FIELD_8: u32 = 8;
    let track = e.mem.u32(this.addr() + FIELD_8);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_67c0,
        crate::havok::animation_and_ragdoll::hkarraystreamwriter_dispatch::memory_track_write(
            e,
            crate::word_as(Ptr::<()>::new(track)),
            crate::word_as(source),
            crate::word_as(size)
        )
    );
    size
}

// Typed from 00d46b20
pub fn memory_track_stream_writer_clear(e: &mut Engine, this: Ptr) {
    const FIELD_8: u32 = 8;
    let track = e.mem.u32(this.addr() + FIELD_8);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_69e0,
        crate::havok::animation_and_ragdoll::hkarraystreamwriter_dispatch::memory_track_clear(
            e,
            crate::word_as(Ptr::<()>::new(track))
        )
    );
}

// Typed from 00d46f60
pub fn hk_class_get_member_ov2(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f20, crate::havok::class_metadata::reflection_havok::hk_class_get_member(e,crate::word_as(this),crate::word_as(index)); registers this, index).u32()
}

// Typed from 00d47260
pub fn hk_class_get_attribute(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    const FIELD_24: u32 = 0x24;
    let attributes = e.mem.u32(this.addr() + FIELD_24);
    if attributes == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6cf0, crate::havok::class_metadata::reflection_havok::hk_custom_attributes_get_attribute(e,crate::word_as(Ptr::<()>::new(attributes)),crate::word_as(name)); registers Ptr::<()>::new(attributes), name)
        .u32()
}

// Typed from 00d478c0
pub fn construct_default_registry(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_6: u32 = 6;
    const VTABLE_DEFAULT_REGISTRY: u32 = 0x010c_f78c;
    e.mem.set_u16(this.addr() + FIELD_6, 1);
    e.mem.set_u32(this.addr(), VTABLE_DEFAULT_REGISTRY);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_7860,
        crate::havok::inertia_vectors::hk_default_builtin_type_registry_init(e)
    );
    this
}

// Typed from 00d47fd0
pub fn hk_type_info_release(e: &mut Engine, object: Ptr) -> Ptr {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_7fe0, crate::havok::group_index_helpers::support_93_destructs_the_elements_then_frees_the_block_dispatch::destructs_the_elements_then_frees_the_block(e,crate::word_as(object),crate::word_as(0u32)); registers object, 0u32).ptr::<()>()
}

// Typed from 00d50bd0
pub fn build_jacobian(e: &mut Engine, this: Ptr, info: Ptr, extra: u32) {
    const FIELD_64: u32 = 0x64;
    const ARGUMENT: u32 = 8;
    const FIELD_18: u32 = 0x18;
    let table = e.mem.u32(info.addr() + FIELD_64);
    engine_core::typed_call!(crate::havok::FAMILY,0x00d6_f2b0,crate::havok::collision_builders::hkpbuildjacobianfromatoms_sweep::both_header_records_hold_the_ids_the_value_and_the_flag(e,crate::word_as(info),crate::word_as(extra),crate::word_as(table),crate::word_as(ARGUMENT)));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_0640, crate::havok::extended_mesh_and_constraints::hkpgenericconstraintdata_generic_constraints::hatch_scheme(e,crate::word_as(this),crate::word_as(Ptr::<()>::new(this.addr() + FIELD_18)),crate::word_as(info),crate::word_as(extra)));
}

// Typed from 00d5e750
pub fn construct(e: &mut Engine, this: Ptr, source: u32, count: i32) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const VALUE: u32 = 0x16;
    const FIELD_14: u32 = 0x14;
    const RECORD: u32 = 0x010c_6fb0;
    const RECORD_2: u32 = 0x010d_10c4;
    const RECORD_3: u32 = 0x010d_10a4;
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    const FIELD_4C: u32 = 0x4c;
    const RECORD_4: u32 = 0x8000_0000;
    const FIELD_18: u32 = 0x18;
    let me = this.addr();
    e.mem.set_u32(me + FIELD_10, 0);
    e.mem.set_u16(me + FIELD_6, 1);
    e.mem.set_u32(me + FIELD_8, 0);
    e.mem.set_u32(me + FIELD_C, VALUE);
    e.mem.set_u32(me + FIELD_14, RECORD);
    e.mem.set_u32(me, RECORD_2);
    e.mem.set_u32(me + FIELD_14, RECORD_3);
    e.mem.set_u32(me + FIELD_44, 0);
    e.mem.set_u32(me + FIELD_48, 0);
    e.mem.set_u32(me + FIELD_4C, RECORD_4);
    e.mem.set_u32(me + FIELD_18, 1.0f32.to_bits());
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_e6e0, crate::havok::array_growth_helpers::support_94_copies_the_pointers_and_adds_a_reference_to_each_dispatch::copies_the_pointers_and_adds_a_reference_to_each(e,crate::word_as(this),crate::word_as(source),crate::word_as(count)));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_e210, crate::havok::array_growth_helpers::support_94_slot_10_gives_the_field_address_or_null_record::without_children_or_flag(e,crate::word_as(this),crate::word_as(1u32)));
    this
}

// Typed from 00d5ed70
pub fn hk_solver_allocator_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_e940,
        crate::havok::lifecycle::hksolverallocator_destruct(e, crate::word_as(this))
    );
    this
}

// Typed from 00d5f260
pub fn hk_leak_detect_allocator_block_alloc(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_f0a0,
        crate::havok::collision_agents::hk_leak_detect_allocator_checked_alloc(
            e,
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(size)
        )
    )
}

// Typed from 00d5f270
pub fn hk_leak_detect_allocator_block_free(e: &mut Engine, this: Ptr, block: u32, size: u32) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_f150, crate::havok::kdtree_and_streams::hkleakdetectallocator_allocation_checks::hk_leak_detect_allocator_checked_free(e,crate::word_as(this),crate::word_as(0u32),crate::word_as(block),crate::word_as(size)));
}

// Typed from 00d5f290
pub fn hk_leak_detect_allocator_buf_alloc(e: &mut Engine, this: Ptr, size_cell: Ptr) -> u32 {
    let size = e.mem.u32(size_cell.addr());
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_f0a0,
        crate::havok::collision_agents::hk_leak_detect_allocator_checked_alloc(
            e,
            crate::word_as(this),
            crate::word_as(1u32),
            crate::word_as(size)
        )
    )
}

// Typed from 00d5f2b0
pub fn hk_leak_detect_allocator_buf_free(e: &mut Engine, this: Ptr, block: u32, size: u32) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_f150, crate::havok::kdtree_and_streams::hkleakdetectallocator_allocation_checks::hk_leak_detect_allocator_checked_free(e,crate::word_as(this),crate::word_as(1u32),crate::word_as(block),crate::word_as(size)));
}

// Typed from 00d603e0
pub fn hk_free_list_allocator_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> Ptr {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_ffd0, crate::havok::geometry_and_allocators::hkfreelistallocator_link::hk_free_list_allocator_destructor(e,crate::word_as(this)));
    this
}

// Typed from 00d60aa0
pub fn hk_oarchive_write_array32u(e: &mut Engine, this: Ptr, data: Ptr, count: i32) {
    const ARGUMENT_3: i32 = 4;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_0600,
        crate::havok::display_streams::hk_oarchive_write_array_generic(
            e,
            crate::word_as(this),
            crate::word_as(data),
            crate::word_as(ARGUMENT_3),
            crate::word_as(count)
        )
    );
}

// Typed from 00d60b00
pub fn hk_oarchive_write_array_float32(e: &mut Engine, this: Ptr, data: Ptr, count: i32) {
    const ARGUMENT_3: i32 = 4;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_0600,
        crate::havok::display_streams::hk_oarchive_write_array_generic(
            e,
            crate::word_as(this),
            crate::word_as(data),
            crate::word_as(ARGUMENT_3),
            crate::word_as(count)
        )
    );
}

// Typed from 00d647f0
pub fn invoke_step(e: &mut Engine, this: Ptr, world: Ptr) {
    const STEP: u32 = 0x20;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_4650, crate::havok::world_slot_helpers::support_95_keeps_a_record_and_replays_every_entity_scene::keeps_a_record_and_replays_every_entity(e,crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP))),crate::word_as(world)));
}

// Typed from 00d64950
pub fn invoke_find_world_record(e: &mut Engine, this: Ptr, world: Ptr) {
    const STEP: u32 = 0x20;
    let whole = Ptr::<()>::new(this.addr().wrapping_sub(STEP));
    let index = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_3ff0,
        crate::havok::geometry_vectors::hkpswepttransformdisplayviewer_get_offset(
            e,
            crate::word_as(whole),
            crate::word_as(world)
        )
    );
    if index >= 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_4800, crate::havok::world_slot_helpers::support_95_keeps_a_record_and_replays_every_entity_scene::takes_a_record_down_and_moves_the_last_into_the_hole(e,crate::word_as(whole),crate::word_as(index)));
    }
}

// Typed from 00d66160
pub fn invoke_find_world_record_2(e: &mut Engine, this: Ptr, world: Ptr) {
    const STEP: u32 = 0x20;
    let whole = Ptr::<()>::new(this.addr().wrapping_sub(STEP));
    let index = engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_55e0, crate::havok::contact_storage::hkpshapedisplayviewer_utility::list_index_finds_the_entry_with_the_key(e,crate::word_as(whole),crate::word_as(world)); registers whole, world).i32();
    if index >= 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_5fc0, crate::havok::world_slot_helpers::support_95_runs_for_each_world_on_this_minus_8_group_22_utility::takes_a_record_down_through(e,crate::word_as(whole),crate::word_as(index)));
    }
}

// Typed from 00d66370
pub fn invoke_step_2(e: &mut Engine, this: Ptr, world: Ptr) {
    const STEP: u32 = 0x20;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_6250, crate::havok::world_slot_helpers::support_95_removes_the_listeners_and_notifies_slot_8_dispatch::removes_the_listeners_and_notifies_slot_8(e,crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP))),crate::word_as(world)));
}

// Typed from 00d66380
pub fn invoke_step_3(e: &mut Engine, this: Ptr, world: Ptr) {
    const STEP: u32 = 0x20;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_62c0, crate::havok::world_slot_helpers::support_95_removes_the_listeners_and_notifies_slot_8_dispatch::adds_the_listeners_and_notifies_slot_4(e,crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP))),crate::word_as(world)));
}

// Typed from 00d66cb0
pub fn hkpmousepickingviewer_invoke_offset(e: &mut Engine, this: Ptr, world: u32) {
    const FIELD_8: u32 = 8;
    const STEP: u32 = 0x20;
    if world == (e.mem.u32(this.addr() + FIELD_8)) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d6_6c10,
            crate::havok::methods::hkp_mouse_picking_viewer_release_object(
                e,
                crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP)))
            )
        );
    }
}

// Typed from 00d66cd0
pub fn hkpmousepickingviewer_destruct(e: &mut Engine, this: Ptr) {
    const VIEWER_VTABLE: u32 = 0x010d_1ce4;
    const FIELD_8: u32 = 8;
    const SECOND_VTABLE: u32 = 0x010d_1cc4;
    const FIELD_20: u32 = 0x20;
    const THIRD_VTABLE: u32 = 0x010d_1cb4;
    let viewer = this.addr();
    e.mem.set_u32(viewer, VIEWER_VTABLE);
    e.mem.set_u32(viewer + FIELD_8, SECOND_VTABLE);
    e.mem.set_u32(viewer + FIELD_20, THIRD_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_6c10,
        crate::havok::methods::hkp_mouse_picking_viewer_release_object(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_cc60,
        crate::havok::methods::hkpworldviewerbase_destruct(e, crate::word_as(this))
    );
}

// Typed from 00d67150
pub fn invoke_step_4(e: &mut Engine, this: Ptr, world: Ptr) {
    const STEP: u32 = 0x20;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_6f30, crate::havok::world_slot_helpers::support_95_removes_the_listeners_and_notifies_slot_8_for_every_entity_dispatch::removes_the_listeners_and_notifies_slot_8_for_every_entity(e,crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP))),crate::word_as(world)));
}

// Typed from 00d67160
pub fn invoke_step_5(e: &mut Engine, this: Ptr, world: Ptr) {
    const STEP: u32 = 0x20;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_7020, crate::havok::world_slot_helpers::support_95_removes_the_listeners_and_notifies_slot_8_for_every_entity_dispatch::adds_the_listeners_and_notifies_slot_4_and_skips_a_null_island(e,crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP))),crate::word_as(world)));
}

// Typed from 00d69000
pub fn hkp_convex_radius_viewer_invoke_step(e: &mut Engine, this: Ptr, world: u32) {
    const STEP: u32 = 0x20;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_8e60, crate::havok::axis_selection_helpers::support_96_add_world_registers_listeners_keeps_a_record_and_announces_every_entity_dispatch::add_world_registers_listeners_keeps_a_record_and_announces_every_entity(e,crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP))),crate::word_as(world)));
}

// Typed from 00d69160
pub fn hkp_convex_radius_viewer_invoke_find_world(e: &mut Engine, this: Ptr, world: u32) {
    const STEP: u32 = 0x20;
    let viewer = this.addr().wrapping_sub(STEP);
    let index = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_8a70,
        crate::havok::data_containers::hkpconvexradiusviewer_get_offset(
            e,
            crate::word_as(viewer),
            crate::word_as(world)
        )
    );
    if index >= 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_9010, crate::havok::axis_selection_helpers::support_96_add_world_registers_listeners_keeps_a_record_and_announces_every_entity_dispatch::remove_world_frees_an_owned_array_and_moves_the_last_record_in(e,crate::word_as(Ptr::<()>::new(viewer)),crate::word_as(u32::from_ne_bytes(index.to_ne_bytes()))));
    }
}

// Typed from 00d752d0
pub fn hkgpconvexhull_query_implementation(e: &mut Engine, this: Ptr) -> Ptr {
    const IMPLEMENTATION: u32 = 8;
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_a180,
        crate::havok::convex_hulls::vertex_average(e, implementation.cast())
    )
}

// Typed from 00d75850
pub fn hkgpconvexhull_invoke_implementation(e: &mut Engine, this: Ptr) {
    const IMPLEMENTATION: u32 = 8;
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_ac40,
        crate::havok::convex_hulls::impl_reset(e, implementation.cast(), 0u8)
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_4dd0,
        crate::havok::methods::hkgpconvexhull_set_owned_object(e, crate::word_as(this))
    );
}

// Typed from 00d76100
pub fn hkgpconvexhull_test_implementation(
    e: &mut Engine,
    this: Ptr,
    point: Ptr,
    flag: u32,
    tolerance: f32,
) -> bool {
    const IMPLEMENTATION: u32 = 8;
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_b330,
        crate::havok::convex_hull_geometry::hkgpconvexhull_hull_order::contains_hull_point(
            e,
            crate::word_as(implementation),
            crate::word_as(point),
            crate::word_as(flag.to_le_bytes()[0]),
            crate::word_as(engine_core::x87::x87_quiet(tolerance))
        )
    )
}

// Typed from 00d762f0
pub fn hkgp_convex_hull_build_mass_properties(e: &mut Engine, this: Ptr) -> bool {
    const IMPLEMENTATION: u32 = 8;
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_b600,
        crate::havok::convex_hulls::impl_build_mass_properties(e, implementation.cast())
    )
}

// Typed from 00d76940
pub fn hkgp_convex_hull_destruct(e: &mut Engine, this: Ptr) {
    const IMPLEMENTATION: u32 = 8;
    const HULL_VTABLE: u32 = 0x010d_36e0;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x1c0;
    const OWNED_OBJECT: u32 = 0x10;
    const SLOT_2: u32 = 0;
    const HULL_BASE_VTABLE: u32 = 0x0102_e388;
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    e.mem.set_u32(this.addr(), HULL_VTABLE);
    if !implementation.is_null() {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_ce20,
            crate::havok::allocator_tables::hkgp_convex_hull_impl_destruct(e, implementation)
        );
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![implementation, ARGUMENT]);
    }
    let owned = Ptr::<()>::new(e.mem.u32(this.byte_add(OWNED_OBJECT).addr()));
    if !owned.is_null() {
        e.vcall(owned.addr(), SLOT_2, &args![1u32]);
    }
    e.mem.set_u32(this.addr(), HULL_BASE_VTABLE);
    e.mem
        .set_u32(this.byte_add(OWNED_OBJECT).addr(), (Ptr::<()>::NULL).addr());
}

// Typed from 00d76ca0
pub fn hkgp_convex_hull_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const REFERENCE_COUNT: u32 = 6;
    const HULL_VTABLE: u32 = 0x010d_36e0;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x1c0;
    const IMPLEMENTATION: u32 = 8;
    const EXTRA_WORD: u32 = 0xc;
    const OWNED_OBJECT: u32 = 0x10;
    e.mem.set_u16(this.byte_add(REFERENCE_COUNT).addr(), 1);
    e.mem.set_u32(this.addr(), HULL_VTABLE);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    let implementation = if block != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_f6a0,
            crate::havok::allocator_tables::hkgp_convex_hull_impl_construct(
                e,
                Ptr::<()>::new(block)
            )
        )
    } else {
        Ptr::<()>::NULL
    };
    e.mem
        .set_u32(this.byte_add(IMPLEMENTATION).addr(), implementation.addr());
    e.mem.set_u32(this.byte_add(EXTRA_WORD).addr(), 0);
    e.mem
        .set_u32(this.byte_add(OWNED_OBJECT).addr(), (Ptr::<()>::NULL).addr());
    this
}

// Typed from 00d76cf0
pub fn hkgp_convex_hull_clone(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x14;
    const MEMORY_SIZE: u32 = 4;
    const VALUE: u16 = 0x14;
    const IMPLEMENTATION: u32 = 8;
    const SLOT_2: u32 = 8;
    const ARGUMENT_2: u32 = 0x1c0;
    const EXTRA_WORD: u32 = 0xc;
    const OWNED_OBJECT: u32 = 0x10;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    let block = Ptr::<()>::new(block);
    e.mem.set_u16(block.byte_add(MEMORY_SIZE).addr(), VALUE);
    let created = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_6ca0,
        crate::havok::operations::hkgp_convex_hull_construct(e, crate::word_as(block))
    ))
    .ptr::<()>();
    let old = Ptr::<()>::new(e.mem.u32(created.byte_add(IMPLEMENTATION).addr()));
    if !old.is_null() {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_ce20,
            crate::havok::allocator_tables::hkgp_convex_hull_impl_destruct(e, old)
        );
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT_2, &args![old, ARGUMENT_2]);
    }
    e.mem.set_u32(
        created.byte_add(IMPLEMENTATION).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    let source = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    let cloned = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_f720,
        crate::havok::convex_hulls::impl_clone(e, source.cast())
    );
    e.mem
        .set_u32(created.byte_add(IMPLEMENTATION).addr(), cloned.addr());
    let extra = e.mem.u32(this.byte_add(EXTRA_WORD).addr());
    e.mem.set_u32(created.byte_add(EXTRA_WORD).addr(), extra);
    let owned = Ptr::<()>::new(e.mem.u32(this.byte_add(OWNED_OBJECT).addr()));
    if !owned.is_null() {
        let copy = e.vcall(owned.addr(), SLOT, &args![]).ptr::<()>();
        e.mem
            .set_u32(created.byte_add(OWNED_OBJECT).addr(), copy.addr());
    } else {
        e.mem.set_u32(
            created.byte_add(OWNED_OBJECT).addr(),
            (Ptr::<()>::NULL).addr(),
        );
    }
    created
}

// Typed from 00d76d80
pub fn hkgp_convex_hull_impl_get_oriented_bounding_box(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
) {
    const IMPLEMENTATION: u32 = 8;
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_1340,
        crate::havok::convex_hulls::impl_get_oriented_rectangle(
            e,
            implementation.cast(),
            first,
            second
        )
    );
}

// Typed from 00d77bd0
pub fn hkgpconvexhull_test_implementation_2(
    e: &mut Engine,
    this: Ptr,
    count: i32,
    options: u32,
) -> bool {
    const IMPLEMENTATION: u32 = 8;
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_2ad0,
        crate::havok::convex_hulls::impl_decimate_vertices(
            e,
            implementation.cast(),
            count,
            options
        )
    )
}

// Typed from 00d790a0
pub fn hkgpconvexhull_query_implementation_2(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: f32,
) -> u32 {
    const IMPLEMENTATION: u32 = 8;
    let implementation = Ptr::<()>::new(e.mem.u32(this.byte_add(IMPLEMENTATION).addr()));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_3430,
        crate::havok::convex_hulls::impl_split_by_plane(
            e,
            implementation.cast(),
            first,
            second,
            third,
            engine_core::x87::x87_quiet(fourth)
        )
    )
}

// Typed from 00d7c950
pub fn hkgp_abstract_mesh_reset(e: &mut Engine, this: Ptr) {
    const FIELD_8: u32 = 8;
    const FIELD_20: u32 = 0x20;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_c200, crate::havok::convex_hull_geometry::hkgpconvexhull_forward::pool_clearing_frees_the_blocks_and_forgets_the_items_1(e,crate::word_as(Ptr::<()>::new(this.addr() + FIELD_8))));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_c250, crate::havok::convex_hull_geometry::hkgpconvexhull_forward::pool_clearing_frees_the_blocks_and_forgets_the_items_2(e,crate::word_as(Ptr::<()>::new(this.addr() + FIELD_20))));
}

// Typed from 00d7d1c0
pub fn hkgp_abstract_mesh_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const MESH_VTABLE: u32 = 0x010d_36cc;
    const FIELD_20: u32 = 0x20;
    const FIELD_8: u32 = 8;
    const HULL_BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    let at = this.addr();
    e.mem.set_u32(at, MESH_VTABLE);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_c250, crate::havok::convex_hull_geometry::hkgpconvexhull_forward::pool_clearing_frees_the_blocks_and_forgets_the_items_2(e,crate::word_as(Ptr::<()>::new(at + FIELD_20))));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_c8d0, crate::havok::convex_hull_geometry::hkgpconvexhull_forward::pool_destruction_also_frees_the_block_list_2(e,crate::word_as(Ptr::<()>::new(at + FIELD_20))));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_c200, crate::havok::convex_hull_geometry::hkgpconvexhull_forward::pool_clearing_frees_the_blocks_and_forgets_the_items_1(e,crate::word_as(Ptr::<()>::new(at + FIELD_8))));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_c850, crate::havok::convex_hull_geometry::hkgpconvexhull_forward::pool_destruction_also_frees_the_block_list_1(e,crate::word_as(Ptr::<()>::new(at + FIELD_8))));
    e.mem.set_u32(at, HULL_BASE_VTABLE);
    if (flags & 1) != 0 {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let size = u32::from(e.mem.u16(at + FIELD_4));
        let allocator = e.mem.u32(router + FIELD_10);
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00d87180
pub fn hk_class_member_accessor_construct(
    e: &mut Engine,
    this: Ptr,
    address: u32,
    member: Ptr,
) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7130,
        crate::havok::methods::hkclassmemberaccessor_initialize_offset(
            e,
            crate::word_as(this),
            crate::word_as(address),
            crate::word_as(member)
        )
    );
    this
}

// Typed from 00d871a0
pub fn hk_class_member_accessor_construct_ov2(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
    name: u32,
) -> Ptr {
    const FIELD_4: u32 = 4;
    let address = e.mem.u32(source.addr());
    let class = e.mem.u32(source.addr() + FIELD_4);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7150,
        crate::havok::methods::hkclassmemberaccessor_update_class_get_member_by_name(
            e,
            crate::word_as(this),
            crate::word_as(address),
            crate::word_as(Ptr::<()>::new(class)),
            crate::word_as(name)
        )
    );
    this
}

// Typed from 00d87210
pub fn hk_class_member_accessor_as_pointer(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 4;
    e.mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(ARGUMENT))
}

// Typed from 00d87220
pub fn hk_class_member_accessor_as_cstring(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 4;
    e.mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(ARGUMENT))
}

// Typed from 00d87230
pub fn hk_class_member_accessor_as_string_ptr(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 4;
    e.mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(ARGUMENT))
}

// Typed from 00d87250
pub fn hkclassmemberaccessor_get_u32(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 4;
    e.mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(ARGUMENT))
}

// Typed from 00d87260
pub fn hkclassmemberaccessor_get_u32_2(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 2;
    e.mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(ARGUMENT))
}

// Typed from 00d87270
pub fn hkclassmemberaccessor_get_u32_3(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 4;
    e.mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(ARGUMENT))
}

// Typed from 00d87280
pub fn hkclassmemberaccessor_get_u32_4(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 4;
    e.mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(ARGUMENT))
}

// Typed from 00d87290
pub fn hkclassmemberaccessor_get_u32_5(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 8;
    e.mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(ARGUMENT))
}

// Typed from 00d872a0
pub fn hkclassmemberaccessor_get_u32_6(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 8;
    e.mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(ARGUMENT))
}

// Typed from 00d872b0
pub fn hkclassmemberaccessor_get_u32_7(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 4;
    e.mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(ARGUMENT))
}

// Typed from 00d872c0
pub fn hkclassmemberaccessor_get_u32_8(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 2;
    e.mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(ARGUMENT))
}

// Typed from 00d872d0
pub fn hkclassmemberaccessor_get_u32_9(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 2;
    e.mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(ARGUMENT))
}

// Typed from 00d872e0
pub fn hkclassmemberaccessor_get(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    e.mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(1))
}

// Typed from 00d872f0
pub fn hkclassmemberaccessor_get_2(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    e.mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(1))
}

// Typed from 00d87340
pub fn hk_class_member_accessor_as_simple_array(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 8;
    e.mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(ARGUMENT))
}

// Typed from 00d87350
pub fn hk_class_member_accessor_as_homogeneous_array(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 0xc;
    e.mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(ARGUMENT))
}

// Typed from 00d87360
pub fn hk_class_member_accessor_as_variant(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const ARGUMENT: u32 = 8;
    e.mem
        .u32(this.addr())
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(ARGUMENT))
}

// Typed from 00d97970
pub fn hk_kd_tree_hk_kd_tree(e: &mut Engine, this: Ptr, cinfo: Ptr) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const NOT_OWNED: u32 = 0x8000_0000;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    let at = this.addr();
    e.mem.set_u32(at, 0);
    e.mem.set_u32(at + FIELD_4, 0);
    e.mem.set_u32(at + FIELD_8, NOT_OWNED);
    e.mem.set_u32(at + FIELD_1C, 0);
    e.mem.set_u32(at + FIELD_20, 0);
    e.mem.set_u32(at + FIELD_24, NOT_OWNED);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_78d0,
        crate::havok::kdtree_and_streams::hkkdtree_service::hk_kd_tree_reset(
            e,
            crate::word_as(this),
            crate::word_as(cinfo)
        )
    );
    this
}

// Typed from 00d9a220
pub fn query_offset(e: &mut Engine, this: Ptr, arg: u32) -> f32 {
    const FIELD_20: u32 = 0x20;
    const FIELD_1C: u32 = 0x1c;
    let word = e.mem.u32(arg + FIELD_20);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_a070, crate::havok::counted_block_helpers::support_97_the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction_dispatch::the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction(e,crate::word_as(this),crate::word_as(word)));
    f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this.addr() + FIELD_1C),
    ))
}

// Typed from 00d9a240
pub fn query_offset_2(e: &mut Engine, this: Ptr, arg: u32) -> f32 {
    const FIELD_C: u32 = 0xc;
    const STEP: u32 = 4;
    const FIELD_18: u32 = 0x18;
    let word = e.mem.u32(arg + FIELD_C);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_a070, crate::havok::counted_block_helpers::support_97_the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction_dispatch::the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction(e,crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP))),crate::word_as(word)));
    f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this.addr() + FIELD_18),
    ))
}

// Typed from 00d9a480
pub fn query_offset_3(e: &mut Engine, this: Ptr, arg: u32) -> f32 {
    const FIELD_C: u32 = 0xc;
    const STEP: u32 = 4;
    const FIELD_4: u32 = 4;
    let word = e.mem.u32(arg + FIELD_C);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_a410, crate::havok::counted_block_helpers::support_97_the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction_dispatch::the_dispatching_callback_calls_the_function_the_table_picks(e,crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP))),crate::word_as(word)));
    let holder = e.mem.u32(this.addr() + FIELD_C);
    f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(holder + FIELD_4),
    ))
}

// Typed from 00d9a4a0
pub fn query_offset_4(e: &mut Engine, this: Ptr, arg: u32) -> f32 {
    const FIELD_20: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const FIELD_4: u32 = 4;
    let word = e.mem.u32(arg + FIELD_20);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_a410, crate::havok::counted_block_helpers::support_97_the_ray_query_with_a_collector_calls_slot_0x24_and_keeps_its_fraction_dispatch::the_dispatching_callback_calls_the_function_the_table_picks(e,crate::word_as(this),crate::word_as(word)));
    let holder = e.mem.u32(this.addr() + FIELD_10);
    f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(holder + FIELD_4),
    ))
}

// Typed from 00d9be30
pub fn hk_aabb_tree_aabb_uint_clear(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const NONE_WIDE: u32 = 0x7fff_ffff;
    const FIELD_18: u32 = 0x18;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_be20,
        crate::havok::lifecycle::hkaabbtree_initialize_field_4(
            e,
            crate::word_as(Ptr::<()>::new(me + FIELD_1C))
        )
    );
    e.mem.set_u32(me + FIELD_10, 0);
    e.mem.set_u32(me + FIELD_14, NONE_WIDE);
    e.mem.set_u32(me + FIELD_18, 0);
}

// Typed from 00d9bed0
pub fn hkaabbtree_clear(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const NONE_NARROW: u16 = 0x7fff;
    const FIELD_18: u32 = 0x18;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_be20,
        crate::havok::lifecycle::hkaabbtree_initialize_field_4(
            e,
            crate::word_as(Ptr::<()>::new(me + FIELD_1C))
        )
    );
    e.mem.set_u32(me + FIELD_10, 0);
    e.mem.set_u16(me + FIELD_14, NONE_NARROW);
    e.mem.set_u32(me + FIELD_18, 0);
}

// Typed from 00d9c2d0
pub fn hkaabbtree_invoke(e: &mut Engine, this: Ptr, value: u16) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_bef0, crate::havok::components::hkaabbtree_update_array_reserve_more(e, crate::word_as(this), crate::word_as(value)); words this, value);
}

// Typed from 00d9db30
pub fn hk_kd_tree_building_utils_build_tree_ov2(e: &mut Engine, buffers: Ptr, job: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    let j = job.addr();
    let count = e.mem.i32(j + FIELD_10);
    if count > 0 {
        let counter = e.mem.u32(j + FIELD_18);
        let leaf_data = e.mem.u32(j + FIELD_1C);
        let context_word = e.mem.u32(j + FIELD_4);
        let nodes = e.mem.u32(j);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_d880, crate::havok::kdtree_and_streams::hkkdtreebuildingutils_traversal::hk_kd_tree_building_utils_build_tree(e,crate::word_as(buffers),crate::word_as(nodes),crate::word_as(leaf_data),crate::word_as(context_word),crate::word_as(u32::from_ne_bytes(count.to_ne_bytes())),crate::word_as(counter),crate::word_as(Ptr::<()>::new(j + FIELD_C))));
    }
}

// Typed from 00da2bc0
pub fn hk_stack_tracer_create(e: &mut Engine) -> Ptr {
    const STACK_TRACER_OBJECT: u32 = 0x0126_9a90;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_2b90,
        crate::havok::lifecycle::hk_stack_tracer_constructor(
            e,
            crate::word_as(Ptr::<()>::new(STACK_TRACER_OBJECT))
        )
    ))
    .ptr::<()>()
}

// Typed from 00da3080
pub fn destroy_bsd_socket(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x010d_5030;
    const FIELD_14: u32 = 0x14;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_8: u32 = 8;
    let t = this.addr();
    e.mem.set_u32(t, VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_2dc0,
        crate::havok::methods::hk_bsd_socket_close(e, crate::word_as(this))
    );
    e.mem.set_u32(t + FIELD_14, BASE_VTABLE);
    e.mem.set_u32(t + FIELD_8, BASE_VTABLE);
    e.mem.set_u32(t, BASE_VTABLE);
}

// Typed from 00da30a0
pub fn construct_bsd_socket(e: &mut Engine, this: Ptr, handle: u32) -> Ptr {
    const VTABLE: u32 = 0x010d_5030;
    const HANDLE: u32 = 0x20;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_b850,
        crate::havok::serialization_and_statistics::hksocket_sdk::hk_socket_constructor(
            e,
            crate::word_as(this)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + HANDLE, handle);
    if handle == u32::MAX {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00da_2de0,
            crate::havok::methods::open_bsd_socket(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00da48e0
pub fn hk_agent1n_machine_update_shape_collection_filter(e: &mut Engine, track: Ptr, input: Ptr) {
    const UPDATE_SHAPE_CALLBACK: u32 = 0x00da_3f90;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00da_44d0, crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_visit_all_agents(e,crate::word_as(track),crate::word_as(input),crate::word_as(UPDATE_SHAPE_CALLBACK)));
}

// Typed from 00dacc00
pub fn hkpgskfagent_update_memory_router(
    e: &mut Engine,
    first: u32,
    second: u32,
    _unused_1: u32,
    fourth: u32,
) -> u32 {
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x80;
    const FIELD_4: u32 = 4;
    const VALUE: u16 = 0x80;
    const ARGUMENT_2: u32 = 0x30;
    const VALUE_2: u16 = 0x30;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    if fourth != 0 {
        let agent = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
        e.mem.set_u16(agent + FIELD_4, VALUE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00da_cbd0,
            crate::havok::lifecycle::hkp_gskf_agent_construct(
                e,
                crate::word_as(Ptr::<()>::new(agent)),
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(fourth)
            )
        )
        .addr()
    } else {
        let agent = e.vcall(allocator, SLOT, &args![ARGUMENT_2]).u32();
        e.mem.set_u16(agent + FIELD_4, VALUE_2);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00da_bf10, crate::havok::gsk_contacts::hkpgskbaseagent_sdk::hkp_gsk_base_agent_hkp_gsk_base_agent(e,crate::word_as(agent),crate::word_as(first),crate::word_as(second),crate::word_as(0u32)); registers agent, first, second, 0u32)
            .u32()
    }
}

// Typed from 00db0060
pub fn initialize_shift(e: &mut Engine, this: u32, source: u32, value: u32) {
    const SHIFT: i32 = 0x1f;
    const MASK: u32 = 0x8000_0001;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    let word = e.mem.u32(source);
    e.mem.set_u32(
        this,
        (((u32::from_ne_bytes(((i32::from_ne_bytes(word.to_ne_bytes())) >> SHIFT).to_ne_bytes()))
            | MASK)
            ^ word)
            >> 1,
    );
    let word = e.mem.u32(source + FIELD_4);
    e.mem.set_u32(
        this + FIELD_4,
        (((u32::from_ne_bytes(((i32::from_ne_bytes(word.to_ne_bytes())) >> SHIFT).to_ne_bytes()))
            | MASK)
            ^ word)
            >> 1,
    );
    let word = e.mem.u32(source + FIELD_8);
    e.mem.set_u32(
        this + FIELD_8,
        (((u32::from_ne_bytes(((i32::from_ne_bytes(word.to_ne_bytes())) >> SHIFT).to_ne_bytes()))
            | MASK)
            ^ word)
            >> 1,
    );
    e.mem.set_u32(this + FIELD_C, value);
    let word = e.mem.u32(source + FIELD_10);
    e.mem.set_u32(
        this + FIELD_10,
        ((((u32::from_ne_bytes(
            ((i32::from_ne_bytes(word.to_ne_bytes())) >> SHIFT).to_ne_bytes(),
        )) | MASK)
            ^ word)
            >> 1)
            .wrapping_add(1),
    );
    let word = e.mem.u32(source + FIELD_14);
    e.mem.set_u32(
        this + FIELD_14,
        ((((u32::from_ne_bytes(
            ((i32::from_ne_bytes(word.to_ne_bytes())) >> SHIFT).to_ne_bytes(),
        )) | MASK)
            ^ word)
            >> 1)
            .wrapping_add(1),
    );
    let word = e.mem.u32(source + FIELD_18);
    e.mem.set_u32(
        this + FIELD_18,
        ((((u32::from_ne_bytes(
            ((i32::from_ne_bytes(word.to_ne_bytes())) >> SHIFT).to_ne_bytes(),
        )) | MASK)
            ^ word)
            >> 1)
            .wrapping_add(1),
    );
}

// Typed from 00db7a80
pub fn hk_version_util_recompute_class_member_offsets(e: &mut Engine, this: Ptr) {
    const FIELD_14: u32 = 0x14;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    let base = this.addr();
    if e.mem.u32(base + FIELD_14) == 0 {
        let classes = e.mem.u32(base + FIELD_C);
        let second = e.mem.u32(base + FIELD_10);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_1230, crate::havok::scene_attributes::hkversionutil_sweep::the_map_starts_as_zero_zero_minus_one(e,crate::word_as(Ptr::<()>::new(classes)),crate::word_as(second)));
        e.mem.set_u32(base + FIELD_14, 1);
    }
}

// Typed from 00dba1a0
pub fn hk_version_patch_manager_apply_patches_debug(e: &mut Engine, this: Ptr, world: Ptr) -> u32 {
    const FIELD_1C: u32 = 0x1c;
    const MASK: u32 = 0x7fff_ffff;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    if ((e.mem.u32(base + FIELD_1C) & MASK) == 0) && (e.mem.u32(base + FIELD_10) != 0) {
        let result = typed_call!(
            super::FAMILY,
            0x00db_8670,
            super::object_patches::hk_version_patch_manager_recompute_patch_dependencies(e, this)
        );
        if result == 1 {
            return 1;
        }
    }
    typed_call!(
        super::FAMILY,
        0x00db_8000,
        super::object_patches::apply_patches_finally(e, world, Ptr::new(base + FIELD_C))
    )
}

// Typed from 00dba1e0
pub fn hkversionpatchmanager_initialize(e: &mut Engine) -> Ptr {
    const STEP: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT: u32 = 0x24;
    const STEP_2: u32 = 4;
    const VALUE: u16 = 0x24;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router.wrapping_add(STEP));
    let block = e.vcall(allocator, SLOT, &args![ARGUMENT]).u32();
    e.mem.set_u16(block.wrapping_add(STEP_2), VALUE);
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_8540,
        crate::havok::methods::hk_array_construct(e, crate::word_as(Ptr::<()>::new(block)))
    ))
    .ptr::<()>()
}

// Typed from 00dba320
pub fn hkversionpatchmanager_invoke(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    source: u32,
    count: i32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_a270,
        crate::havok::geometry_vectors::hkversionpatchmanager_update_array_reserve(
            e,
            crate::word_as(this),
            crate::word_as(allocator),
            crate::word_as(index),
            crate::word_as(0i32),
            crate::word_as(source),
            crate::word_as(count)
        )
    );
}

// Typed from 00dba340
pub fn hkversionpatchmanager_invoke_2(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    source: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_a320,
        crate::havok::operations::hkversionpatchmanager_invoke(
            e,
            crate::word_as(this),
            crate::word_as(allocator),
            crate::word_as(index),
            crate::word_as(source),
            crate::word_as(1i32)
        )
    );
}

// Typed from 00dbbfa0
pub fn hk_data_class_native_get_declared_member_info(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    out: u32,
) -> u32 {
    const CLASS: u32 = 0xc;
    let class = (Ptr::<()>::new(e.mem.u32(this.byte_add(CLASS).addr()))).addr();
    let member = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_6f80,
        crate::havok::methods::hk_class_get_declared_member(
            e,
            crate::word_as(class),
            crate::word_as(index)
        )
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_be80, crate::havok::native_data_objects::hkdataobjectnative_dispatch::hk_data_class_native_fill_member_info(e,crate::word_as(this),crate::word_as(member),crate::word_as(out)); registers this, member, out).u32()
}

// Typed from 00dbbfd0
pub fn hk_data_class_native_get_member_info(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    out: u32,
) -> u32 {
    const CLASS: u32 = 0xc;
    let class = (Ptr::<()>::new(e.mem.u32(this.byte_add(CLASS).addr()))).addr();
    let member = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f20, crate::havok::class_metadata::reflection_havok::hk_class_get_member(e,crate::word_as(class),crate::word_as(index)); registers class, index).u32();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_be80, crate::havok::native_data_objects::hkdataobjectnative_dispatch::hk_data_class_native_fill_member_info(e,crate::word_as(this),crate::word_as(member),crate::word_as(out)); registers this, member, out).u32()
}

// Typed from 00dbdef0
pub fn hkp_packfile_writer_add_section(e: &mut Engine, this: Ptr, tag: u32) -> u32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_dd40, crate::havok::packfile_agents::hkpackfilewriter_agent::hkp_packfile_writer_section_tag_to_index(e,crate::word_as(this),crate::word_as(tag)); registers this, tag).u32()
}

// Typed from 00dbdf30
pub fn hkp_packfile_writer_set_section_for_class(e: &mut Engine, this: Ptr, class: u32, tag: u32) {
    const FIELD_A8: u32 = 0xa8;
    let index = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_dd40, crate::havok::packfile_agents::hkpackfilewriter_agent::hkp_packfile_writer_section_tag_to_index(e,crate::word_as(this),crate::word_as(tag)); registers this, tag).u32();
    let name = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_6d40,
        crate::havok::fields::hk_class_get_name(e, crate::word_as(class))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_74d0,
        crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(
            e,
            crate::word_as(this.addr() + FIELD_A8),
            crate::word_as(name),
            crate::word_as(index)
        )
    );
}

// Typed from 00dbe950
pub fn hkbinarytagfilewriter_invoke_m_num_elems(e: &mut Engine, this: Ptr, allocator: Ptr) {
    const M_NUM_ELEMS: u32 = 4;
    const NOT_OWNED: u32 = 0x8000_0000;
    const M_HASH_MOD: u32 = 8;
    const SLOT: u32 = 8;
    const SLOT_SIZE: u32 = 0xc;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_e920, crate::havok::binary_serialization::hkbinarytagfilewriter_dispatch::clear_empties_every_slot_and_keeps_the_not_owned_flag(e,crate::word_as(this)));
    if (e.mem.u32(this.byte_add(M_NUM_ELEMS).addr()) & NOT_OWNED) == 0 {
        let slots = u32::from_ne_bytes(
            e.mem
                .i32(this.byte_add(M_HASH_MOD).addr())
                .wrapping_add(1)
                .to_ne_bytes(),
        );
        let table = e.mem.u32(this.addr());
        e.vcall(
            allocator.addr(),
            SLOT,
            &args![table, slots.wrapping_mul(SLOT_SIZE)],
        );
    }
}

// Typed from 00dbed30
pub fn writer_write_string(e: &mut Engine, this: Ptr, string: u32) {
    const STRINGS: u32 = 0x10;
    const SHIFT: i32 = 0x1f;
    const FIELD_4: u32 = 4;
    if string == 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_e790,
            crate::havok::binary_serialization::hkbinarytagfilewriter_callback::varint_bytes(
                e,
                crate::word_as(this),
                crate::word_as(u32::MAX),
                crate::word_as(-1i32)
            )
        );
        return;
    }
    let strings = this.byte_add(STRINGS).addr();
    let number = i32::from_ne_bytes(
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_7800,
            crate::havok::data_containers::hk_cached_hash_map_get_with_default(
                e,
                crate::word_as(strings),
                crate::word_as(string),
                crate::word_as(u32::MAX)
            )
        )
        .to_ne_bytes(),
    );
    if number == (-1) {
        let length = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10d0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e,crate::word_as(string)); registers string).i32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_e790,
            crate::havok::binary_serialization::hkbinarytagfilewriter_callback::varint_bytes(
                e,
                crate::word_as(this),
                crate::word_as(u32::from_ne_bytes(length.to_ne_bytes())),
                crate::word_as(length >> SHIFT)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d6_07b0,
            crate::havok::methods::hk_oarchive_write_raw(
                e,
                crate::word_as(this),
                crate::word_as(string),
                crate::word_as(length)
            )
        );
        let count = e.mem.u32(strings + FIELD_4);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_74d0, crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(e,crate::word_as(strings),crate::word_as(string),crate::word_as(count.wrapping_add(1))));
    } else {
        let negated = number.wrapping_neg();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_e790,
            crate::havok::binary_serialization::hkbinarytagfilewriter_callback::varint_bytes(
                e,
                crate::word_as(this),
                crate::word_as(u32::from_ne_bytes(negated.to_ne_bytes())),
                crate::word_as(negated >> SHIFT)
            )
        );
    }
}

// Typed from 00dc0ed0
pub fn hk_native_resource_get_imports_exports(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const FIELD_8: u32 = 8;
    let buffer = e.mem.u32(this.addr() + FIELD_8);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_08f0, crate::havok::memory_and_packfiles::hknativepackfileutils_dispatch::hk_native_packfile_utils_get_imports_exports(e,crate::word_as(Ptr::<()>::new(buffer)),crate::word_as(second),crate::word_as(first)));
}

// Typed from 00dc0ef0
pub fn hk_native_resource_call_destructors(e: &mut Engine, this: Ptr) {
    const FIELD_14: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    if (e.mem.u32(this.addr() + FIELD_14)) != 0 {
        let buffer = e.mem.u32(this.addr() + FIELD_8);
        let size = e.mem.u32(this.addr() + FIELD_C);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_0de0, crate::havok::memory_and_packfiles::hknativepackfileutils_dispatch::hk_native_packfile_utils_unload(e,crate::word_as(Ptr::<()>::new(buffer)),crate::word_as(size)));
        e.mem.set_u32(this.addr() + FIELD_14, 0);
        e.mem.set_u32(this.addr() + FIELD_18, 0);
    }
}

// Typed from 00dc0f20
pub fn hk_native_resource_destructor(e: &mut Engine, this: Ptr) {
    const RESOURCE_VTABLE: u32 = 0x010d_6a94;
    const FIELD_14: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0x10;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const DONT_DEALLOCATE: u32 = 0x8000_0000;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let base = this.addr();
    e.mem.set_u32(base, RESOURCE_VTABLE);
    if e.mem.u32(base + FIELD_14) != 0 {
        let buffer = e.mem.u32(base + FIELD_8);
        let size = e.mem.u32(base + FIELD_C);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_0de0, crate::havok::memory_and_packfiles::hknativepackfileutils_dispatch::hk_native_packfile_utils_unload(e,crate::word_as(Ptr::<()>::new(buffer)),crate::word_as(size)));
        e.mem.set_u32(base + FIELD_14, 0);
        e.mem.set_u32(base + FIELD_18, 0);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let capacity = e.mem.u32(base + FIELD_10);
    e.mem.set_u32(base + FIELD_C, 0);
    if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
        let buffer = e.mem.u32(base + FIELD_8);
        e.vcall(allocator, SLOT, &args![buffer, capacity & CAPACITY_MASK]);
    }
    e.mem.set_u32(base + FIELD_8, 0);
    e.mem.set_u32(base + FIELD_10, DONT_DEALLOCATE);
    e.mem.set_u32(base, BASE_VTABLE);
}

// Typed from 00dc3b60
pub fn hkdataobjectutil_invoke_m_num_elems(e: &mut Engine, this: Ptr, allocator: Ptr) {
    const M_NUM_ELEMS: u32 = 4;
    const NOT_OWNED: u32 = 0x8000_0000;
    const M_HASH_MOD: u32 = 8;
    const SLOT: u32 = 8;
    const SMALL_SLOT_SIZE: u32 = 0xc;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_38f0, crate::havok::data_object_utilities::hkdataobjectutil_query::the_small_map_inserts_looks_up_clears_and_resizes(e,crate::word_as(this)));
    if (e.mem.u32(this.byte_add(M_NUM_ELEMS).addr()) & NOT_OWNED) == 0 {
        let slots = u32::from_ne_bytes(
            e.mem
                .i32(this.byte_add(M_HASH_MOD).addr())
                .wrapping_add(1)
                .to_ne_bytes(),
        );
        let table = e.mem.u32(this.addr());
        e.vcall(
            allocator.addr(),
            SLOT,
            &args![table, slots.wrapping_mul(SMALL_SLOT_SIZE)],
        );
    }
}

// Typed from 00dcc5c0
pub fn hk_istream_update_offset(e: &mut Engine, this: u32, out: u32) -> u32 {
    const FIELD_8: u32 = 8;
    let reader = e.mem.u32(this + FIELD_8);
    let value = engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_c3b0, crate::havok::object_dispatch_helpers::support_98_a_leading_sign_and_point_are_a_number_service::a_leading_sign_and_point_are_a_number(e,crate::word_as(reader)); registers reader).f32();
    e.mem.set_u32(out, value.to_bits());
    this
}

// Typed from 00dd7360
pub fn hk_free_list_free_all_free_blocks(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    let blocks = e.mem.u32(this.addr() + FIELD_10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_71c0,
        crate::havok::geometry_vectors::hk_free_list_free_blocks(
            e,
            crate::word_as(this),
            crate::word_as(blocks)
        )
    );
    e.mem.set_u32(this.addr() + FIELD_10, 0);
}

// Typed from 00dd7430
pub fn hkfreelist_update_offset(e: &mut Engine, this: Ptr, out: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_28: u32 = 0x28;
    const FIELD_4: u32 = 4;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_14: u32 = 0x14;
    let base = this.addr();
    let spare = e.mem.u32(base + FIELD_10);
    let first = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_72a0,
        crate::havok::geometry_vectors::hkfreelist_get_offset(
            e,
            crate::word_as(this),
            crate::word_as(spare)
        )
    );
    let blocks = e.mem.u32(base + FIELD_C);
    let second = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_72a0,
        crate::havok::geometry_vectors::hkfreelist_get_offset(
            e,
            crate::word_as(this),
            crate::word_as(blocks)
        )
    );
    let target = out.addr();
    e.mem.set_u32(target, first.wrapping_add(second));
    let used = e.mem.u32(base + FIELD_28);
    let element_size = e.mem.u32(base + FIELD_4);
    let all = e.mem.u32(base + FIELD_2C);
    let used_bytes = element_size.wrapping_mul(used);
    let free_bytes = all.wrapping_sub(used).wrapping_mul(element_size);
    e.mem.set_u32(target + FIELD_C, used_bytes);
    e.mem.set_u32(target + FIELD_4, free_bytes);
    let element_size = e.mem.u32(base + FIELD_4);
    e.mem.set_u32(target + FIELD_14, element_size);
    e.mem.set_u32(target + FIELD_10, used_bytes);
}

// Typed from 00dd7510
pub fn hkfreelist_construct(
    e: &mut Engine,
    this: Ptr,
    element_size: u32,
    alignment: u32,
    block_size: u32,
    allocator: u32,
) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_7200,
        crate::havok::data_containers::hkfreelist_update_offset(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_74b0,
        crate::havok::data_containers::hk_free_list_construct(
            e,
            crate::word_as(this),
            crate::word_as(element_size),
            crate::word_as(alignment),
            crate::word_as(block_size),
            crate::word_as(allocator)
        )
    )
}

// Typed from 00dd7650
pub fn hkfreelist_construct_2(
    e: &mut Engine,
    this: Ptr,
    element_size: u32,
    alignment: u32,
    block_size: u32,
    allocator: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_74b0,
        crate::havok::data_containers::hk_free_list_construct(
            e,
            crate::word_as(this),
            crate::word_as(element_size),
            crate::word_as(alignment),
            crate::word_as(block_size),
            crate::word_as(allocator)
        )
    );
    this
}

// Typed from 00dd8480
pub fn hk_large_block_allocator_underscore_alloc(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const STEP: u32 = 0x100;
    const FIELD_14: u32 = 0x14;
    let base = this.addr();
    if e.mem.u32(base + FIELD_8) != 0 {
        let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_8180, crate::havok::kdtree_and_streams::hklargeblockallocator_link::hk_large_block_allocator_alloc_large(e,crate::word_as(this),crate::word_as(size)); registers this, size).u32();
        if found != 0 {
            return found;
        }
    }
    if size.wrapping_add(STEP) >= e.mem.u32(base + FIELD_14) {
        return 0;
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_83c0,
        crate::havok::components::hklargeblockallocator_get_offset(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    )
}

// Typed from 00dd8700
pub fn hk_large_block_allocator_critical_alloc(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    const STEP: u32 = 0x1f;
    const MASK: u32 = 0xffff_fff0;
    const SLOT: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_98: u32 = 0x98;
    const SLOT_2: u32 = 0x24;
    let rounded = size.wrapping_add(STEP) & MASK;
    let block = e.vcall(this.addr(), SLOT, &args![rounded]).u32();
    if block != 0 {
        e.mem.set_u32(block, 1);
        return block + FIELD_10;
    }
    let server = e.mem.u32(this.addr() + FIELD_98);
    let block = e.vcall(server, SLOT_2, &args![rounded]).u32();
    if block != 0 {
        e.mem.set_u32(block, 0);
        return block + FIELD_10;
    }
    0
}

// Typed from 00dd8b20
pub fn hklargeblockallocator_initialize_offset(e: &mut Engine, this: Ptr, out: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const FIELD_A8: u32 = 0xa8;
    const FIELD_A4: u32 = 0xa4;
    const STEP: u32 = 0x10;
    const FIELD_8: u32 = 8;
    let base = this.addr();
    let top = e.mem.u32(base + FIELD_10);
    let size = e.mem.u32(base + FIELD_14);
    e.mem.set_u32(top + FIELD_4, size | 1);
    let segment = e.mem.u32(base + FIELD_A8);
    if segment == (base + FIELD_A4) {
        e.mem.set_u32(out.addr(), 0);
        return;
    }
    let first = e.mem.u32(segment + FIELD_10);
    e.mem.set_u32(out.addr() + FIELD_4, segment);
    let end = e.mem.u32(segment + FIELD_14).wrapping_sub(STEP);
    e.mem.set_u32(out.addr(), first);
    e.mem.set_u32(out.addr() + FIELD_8, end);
}

// Typed from 00dd8d40
pub fn hk_large_block_allocator_hk_large_block_allocator(
    e: &mut Engine,
    this: Ptr,
    parent: u32,
) -> Ptr {
    const VTABLE: u32 = 0x010d_7c34;
    const FIELD_4: u32 = 4;
    const FIELD_98: u32 = 0x98;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + FIELD_4, 0);
    e.mem.set_u32(base + FIELD_98, parent);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_7f10,
        crate::havok::allocator_tables::hklargeblockallocator_initialize_offset(e, this)
    );
    this
}

// Typed from 00dd8d70
pub fn hklargeblockallocator_update_offset(e: &mut Engine, this: Ptr, out: Ptr) {
    const FIELD_C0: u32 = 0xc0;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    let total = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_8c20,
        crate::havok::geometry_vectors::hklargeblockallocator_get_offset_2(e, crate::word_as(this))
    );
    e.mem.set_u32(out.addr(), total);
    let handed = e.mem.u32(this.addr() + FIELD_C0);
    e.mem.set_u32(out.addr() + FIELD_4, handed);
    let free = total.wrapping_sub(e.mem.u32(this.addr() + FIELD_C0));
    e.mem.set_u32(out.addr() + FIELD_C, free);
    let largest = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_8350,
        crate::havok::geometry_vectors::hklargeblockallocator_query_in_order(
            e,
            crate::word_as(this)
        )
    );
    e.mem.set_u32(out.addr() + FIELD_14, largest);
    e.mem.set_u32(out.addr() + FIELD_10, 0);
}

// Typed from 00dd8df0
pub fn hk_large_block_allocator_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> Ptr {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_7ec0, crate::havok::kdtree_and_streams::hklargeblockallocator_dispatch::hk_large_block_allocator_destructor(e,crate::word_as(this)));
    this
}

// Typed from 00dd9330
pub fn query_enter_critical_section(e: &mut Engine, this: u32, name: u32, argument: u32) -> u32 {
    const FIELD_18: u32 = 0x18;
    let section = e.mem.u32(this + FIELD_18);
    e.call(0x00fd_f05c, &args![section]);
    let index = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9270, crate::havok::debug_display_helpers::support_99_entries_are_found_by_text_with_null_matching_the_empty_one_conversion::entries_are_found_by_text_with_null_matching_the_empty_one(e,crate::word_as(this),crate::word_as(name)); registers this, name).i32();
    if index < 0 {
        e.call(0x00fd_f100, &args![section]);
        return 0;
    }
    let result = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_92f0, crate::havok::debug_display_helpers::support_99_the_archive_destructor_releases_its_reader_dispatch::the_function_of_an_entry_is_called_with_the_argument(e,crate::word_as(this),crate::word_as(u32::from_ne_bytes(index.to_ne_bytes())),crate::word_as(argument)); registers this, u32::from_ne_bytes(index.to_ne_bytes()), argument)
        .u32();
    e.call(0x00fd_f100, &args![section]);
    result
}

// Typed from 00ddcaf0
pub fn hk_debug_display_process_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 6;
    const STEP_3: u32 = 8;
    const PROCESS_BASE_VTABLE: u32 = 0x010d_1508;
    const STEP_4: u32 = 0xc;
    const HANDLER_VTABLE: u32 = 0x010d_7cfc;
    const PROCESS_VTABLE_ROOT: u32 = 0x010d_7ed0;
    const PROCESS_VTABLE_OBJECT: u32 = 0x010d_7eb0;
    const PROCESS_VTABLE_HANDLER: u32 = 0x010d_7e5c;
    const PROCESS_ID: u32 = 0x0126_9cdc;
    const DEBUG_DISPLAY: u32 = 0x0126_81e0;
    let base = this.addr();
    let handler = base.wrapping_add(STEP);
    e.mem.set_u16(base.wrapping_add(STEP_2), 1);
    e.mem
        .set_u32(base.wrapping_add(STEP_3), PROCESS_BASE_VTABLE);
    e.mem.set_u8(base.wrapping_add(STEP_4), 1);
    e.mem.set_u32(handler, HANDLER_VTABLE);
    e.mem.set_u32(base, PROCESS_VTABLE_ROOT);
    e.mem
        .set_u32(base.wrapping_add(STEP_3), PROCESS_VTABLE_OBJECT);
    e.mem.set_u32(handler, PROCESS_VTABLE_HANDLER);
    if e.mem.u32(PROCESS_ID) == 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dd_cbc0,
            crate::havok::methods::hk_debug_display_process_register_process(e)
        );
    }
    let display = e.mem.u32(DEBUG_DISPLAY);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_9ce0,
        crate::havok::components::hkdebugdisplay_update_enter_critical_section(
            e,
            crate::word_as(display),
            crate::word_as(handler)
        )
    );
    this
}

// Typed from 00ddecb0
pub fn invoke_3(e: &mut Engine, this: Ptr, allocator: u32, index: i32, source: u32, count: i32) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_eab0, crate::havok::display_construction_helpers::support_101_the_record_copy_moves_seventeen_words_and_returns_this_dispatch::splicing_replaces_elements_and_moves_the_tail(e,crate::word_as(this),crate::word_as(allocator),crate::word_as(index),crate::word_as(0i32),crate::word_as(source),crate::word_as(count)));
}

// Typed from 00ddecd0
pub fn invoke_4(e: &mut Engine, this: Ptr, allocator: u32, index: i32, source: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_ecb0,
        crate::havok::operations::invoke_3(
            e,
            crate::word_as(this),
            crate::word_as(allocator),
            crate::word_as(index),
            crate::word_as(source),
            crate::word_as(1i32)
        )
    );
}

// Typed from 00df71b0
pub fn delete_from_subobject_at_c(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const STEP: u32 = 0xc;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00df_71d0, crate::havok::methods::delete_four_interface_object(e, crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP))), crate::word_as(flags)); words Ptr::<()>::new(this.addr().wrapping_sub(STEP)), flags))
    .ptr::<()>()
}

// Typed from 00df72c0
pub fn query_offset_5(e: &mut Engine, this: Ptr, node: Ptr) -> f32 {
    const FIELD_20: u32 = 0x20;
    const STEP: u32 = 8;
    let inner = e.mem.u32(node.addr() + FIELD_20);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00df_7230, crate::havok::sweep_record_helpers::support_102_null_record_returns_the_float_only_scene::null_record_returns_the_float_only(e,crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP))),crate::word_as(Ptr::<()>::new(inner))); registers Ptr::<()>::new(this.addr().wrapping_sub(STEP)),
            Ptr::<()>::new(inner))
    .f32()
}

// Typed from 00df72e0
pub fn query_offset_6(e: &mut Engine, this: Ptr, node: Ptr) -> f32 {
    const FIELD_C: u32 = 0xc;
    const STEP: u32 = 0xc;
    let inner = e.mem.u32(node.addr() + FIELD_C);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00df_7230, crate::havok::sweep_record_helpers::support_102_null_record_returns_the_float_only_scene::null_record_returns_the_float_only(e,crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP))),crate::word_as(Ptr::<()>::new(inner))); registers Ptr::<()>::new(this.addr().wrapping_sub(STEP)),
            Ptr::<()>::new(inner))
    .f32()
}

// Typed from 00df7300
pub fn initialize(e: &mut Engine, this: Ptr, out: Ptr, node: Ptr) -> Ptr {
    const STEP: u32 = 4;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00df_7230, crate::havok::sweep_record_helpers::support_102_null_record_returns_the_float_only_scene::null_record_returns_the_float_only(e,crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP))),crate::word_as(node)));
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00df7320
pub fn query_offset_7(e: &mut Engine, this: Ptr, object: Ptr, _unused_1: u32) -> f32 {
    const FIELD_5: u32 = 5;
    let offset = i32::from(e.mem.i8(object.addr() + FIELD_5));
    let node = object
        .addr()
        .wrapping_add(u32::from_ne_bytes(offset.to_ne_bytes()));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00df_7230, crate::havok::sweep_record_helpers::support_102_null_record_returns_the_float_only_scene::null_record_returns_the_float_only(e,crate::word_as(this),crate::word_as(Ptr::<()>::new(node))); registers this, Ptr::<()>::new(node))
        .f32()
}

// Typed from 00df8d90
pub fn hkpcpuworldraycastjob_query_step(e: &mut Engine, this: Ptr, out: Ptr, hit: Ptr) -> Ptr {
    const STEP: u32 = 4;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00df_8aa0, crate::havok::simulation_jobs::hkpcpuworldraycastjob_agent::a_null_object_only_clears_the_output_byte(e,crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP))),crate::word_as(out),crate::word_as(hit)));
    out
}

// Typed from 00dfb290
pub fn hkp_mopp_bv_tree_shape_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00df_b2d0,
            crate::havok::data_containers::construct_8(
                e,
                crate::word_as(object),
                crate::word_as(flag)
            )
        );
    }
}

// Typed from 00dfc810
pub fn invoke_5(e: &mut Engine, object: Ptr, extra: u32) {
    if object.addr() != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00df_c850,
            crate::havok::lifecycle::hk_array_construct(
                e,
                crate::word_as(object),
                crate::word_as(extra)
            )
        );
    }
}

// Typed from 00dfcf20
pub fn invoke_6(e: &mut Engine, object: Ptr, extra: u32) {
    if object.addr() != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00df_cf60,
            crate::havok::methods::construct_7(e, crate::word_as(object), crate::word_as(extra))
        );
    }
}

// Typed from 00dfd360
pub fn hk_type_info_registry_release(e: &mut Engine, object: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00df_d380,
        crate::havok::allocator_tables::hk_array_release(e, object)
    );
}

// Typed from 00dfd370
pub fn hk_type_info_registry_release_2(e: &mut Engine, object: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00df_d440,
        crate::havok::allocator_tables::hk_array_release_2(e, object)
    );
}

// Typed from 00dfd670
pub fn hk_type_info_registry_release_3(e: &mut Engine, object: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00df_d680,
        crate::havok::allocator_tables::hk_array_release_4(e, object)
    );
}

// Typed from 00dff460
pub fn delete_from_subobject_at_14(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const STEP: u32 = 0x14;
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00df_f470, crate::havok::methods::delete_six_interface_object(e, crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP))), crate::word_as(flags)); words Ptr::<()>::new(this.addr().wrapping_sub(STEP)), flags))
    .ptr::<()>()
}

// Typed from 00e00390
pub fn invoke_7(e: &mut Engine, object: Ptr, extra: u32) {
    if object.addr() != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_03d0,
            crate::havok::lifecycle::hk_array_construct_2(
                e,
                crate::word_as(object),
                crate::word_as(extra)
            )
        );
    }
}

// Typed from 00e004b0
pub fn invoke_8(e: &mut Engine, object: Ptr, extra: u32) {
    if object.addr() != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_04f0,
            crate::havok::lifecycle::hk_array_construct_3(
                e,
                crate::word_as(object),
                crate::word_as(extra)
            )
        );
    }
}

// Typed from 00e005d0
pub fn invoke_9(e: &mut Engine, object: Ptr, extra: u32) {
    if object.addr() != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_0610,
            crate::havok::methods::construct_10(e, crate::word_as(object), crate::word_as(extra))
        );
    }
}

// Typed from 00e00690
pub fn invoke_10(e: &mut Engine, object: Ptr, extra: u32) {
    if object.addr() != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_06d0,
            crate::havok::methods::construct_11(e, crate::word_as(object), crate::word_as(extra))
        );
    }
}

// Typed from 00e00a40
pub fn hkp_null_collision_filter_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_0a80,
            crate::havok::methods::construct_14(e, crate::word_as(object), crate::word_as(flag))
        );
    }
}

// Typed from 00e00b60
pub fn hkp_group_filter_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_0ba0,
            crate::havok::methods::construct_15(e, crate::word_as(object), crate::word_as(flag))
        );
    }
}

// Typed from 00e01210
pub fn invoke_11(e: &mut Engine, object: Ptr, extra: u32) {
    if object.addr() != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_1250,
            crate::havok::methods::construct_17(e, crate::word_as(object), crate::word_as(extra))
        );
    }
}

// Typed from 00e04d30
pub fn hk_class_update_metadata_inplace(e: &mut Engine, class: u32, map: u32, version: i32) {
    const LIMIT: i32 = 4;
    const ARGUMENT_3: u32 = 2;
    const FIRST_STEP_CALLBACK: u32 = 0x00e0_4a60;
    const LIMIT_2: i32 = 5;
    const ARGUMENT_3_2: u32 = 8;
    const SECOND_STEP_CALLBACK: u32 = 0x00e0_4a80;
    if version == 1 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_4bb0, crate::havok::class_and_stream_ops::hkclassupdate_dispatch::update_class_version1_inplace(e,crate::word_as(class),crate::word_as(map)));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_4cc0,
            crate::havok::components::update_constraint_instance300(
                e,
                crate::word_as(class),
                crate::word_as(map)
            )
        );
    }
    if version < LIMIT {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_4af0,
            crate::havok::class_and_stream_ops::hkclassupdate_dispatch::walk_members(
                e,
                crate::word_as(class),
                crate::word_as(map),
                crate::word_as(ARGUMENT_3),
                crate::word_as(FIRST_STEP_CALLBACK)
            )
        );
    }
    if version < LIMIT_2 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_4af0,
            crate::havok::class_and_stream_ops::hkclassupdate_dispatch::walk_members(
                e,
                crate::word_as(class),
                crate::word_as(map),
                crate::word_as(ARGUMENT_3_2),
                crate::word_as(SECOND_STEP_CALLBACK)
            )
        );
    }
}

// Typed from 00e06c20
pub fn hkpmoppdefaultassembler_query(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    const FIELD_10: u32 = 0x10;
    const ARGUMENT_2: u8 = 0x70;
    const VALUE: u32 = 5;
    let generator = Ptr::<()>::new(e.mem.u32(this.addr() + FIELD_10));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e0_69a0,
        crate::havok::data_objects::emit_command(
            e,
            crate::word_as(generator),
            crate::word_as(ARGUMENT_2),
            crate::word_as(value)
        )
    );
    VALUE
}

// Typed from 00e07510
pub fn hkp_mopp_default_assembler_init_top_down(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: Ptr,
) {
    const FIELD_3A: u32 = 0x3a;
    if (e.mem.u8(first.addr() + FIELD_3A)) == 1 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_7070,
            crate::havok::data_objects::requantize_words(
                e,
                crate::word_as(second),
                crate::word_as(third),
                crate::word_as(fourth)
            )
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e0_6b50,
        crate::havok::allocator_tables::hkpmoppdefaultassembler_initialize_offset(
            e, this, first, second, third
        )
    );
}

// Typed from 00e07c50
pub fn hkp_mopp_default_assembler_assemble_cut_and_terminal_command(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: Ptr,
    third: Ptr,
) -> i32 {
    const FIELD_10: u32 = 0x10;
    const FIELD_28: u32 = 0x28;
    const FIELD_C: u32 = 0xc;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_38: u32 = 0x38;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e0_6b20,
        crate::havok::geometry_vectors::hkpmoppdefaultassembler_initialize_offset(
            e,
            crate::word_as(node)
        )
    );
    let generator = e.mem.u32(this.addr() + FIELD_10);
    let commands = (e.mem.u32(this.addr() + FIELD_28)).wrapping_add(1);
    e.mem.set_u32(this.addr() + FIELD_28, commands);
    let start = e.mem.u32(generator + FIELD_C);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e0_6e00,
        crate::havok::data_objects::hkp_mopp_default_assembler_add_terminals(
            e,
            crate::word_as(this),
            crate::word_as(node),
            crate::word_as(second),
            crate::word_as(third)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e0_7550,
        crate::havok::data_objects::hkp_mopp_default_assembler_add_cut(
            e,
            crate::word_as(this),
            crate::word_as(node),
            crate::word_as(third)
        )
    );
    let generator = e.mem.u32(this.addr() + FIELD_10);
    let used = e.mem.u32(generator + FIELD_C);
    e.mem.set_u32(node.addr() + FIELD_5C, used);
    e.mem.set_u8(node.addr() + FIELD_38, 1);
    let generator = e.mem.u32(this.addr() + FIELD_10);
    i32::from_ne_bytes(
        e.mem
            .u32(generator + FIELD_C)
            .wrapping_sub(start)
            .to_ne_bytes(),
    )
}

// Typed from 00e0d280
pub fn hkmonitorstreamanalyzer_invoke_in_order(
    e: &mut Engine,
    a: Ptr,
    b: u32,
    dest_index: i32,
    source_index: u32,
    scale: f32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e0_c700,
        crate::havok::data_objects::scale_node_value(
            e,
            crate::word_as(a),
            crate::word_as(u32::from_ne_bytes(dest_index.to_ne_bytes())),
            crate::word_as(engine_core::x87::x87_quiet(scale))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e0_d180,
        crate::havok::data_objects::merge_child_values(
            e,
            crate::word_as(a.addr()),
            crate::word_as(b),
            crate::word_as(dest_index),
            crate::word_as(source_index),
            crate::word_as(engine_core::x87::x87_quiet(scale))
        )
    );
}

// Typed from 00e118e0
pub fn hkgpmesh_query_triangle_vertex_0(
    e: &mut Engine,
    this: Ptr,
    triangle: Ptr,
    out: Ptr,
    check: u8,
) -> u8 {
    const TRIANGLE_VERTEX_0: u32 = 8;
    const TRIANGLE_VERTEX_1: u32 = 0xc;
    const TRIANGLE_VERTEX_2: u32 = 0x10;
    const VERTEX_POSITION: u32 = 0x10;
    let t = triangle.addr();
    let v0 = e.mem.u32(t + TRIANGLE_VERTEX_0);
    let v1 = e.mem.u32(t + TRIANGLE_VERTEX_1);
    let v2 = e.mem.u32(t + TRIANGLE_VERTEX_2);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e1_1710,
        crate::havok::mesh_pools::mesh_set_plane(
            e,
            this,
            Ptr::<()>::new(v0 + VERTEX_POSITION),
            Ptr::<()>::new(v1 + VERTEX_POSITION),
            Ptr::<()>::new(v2 + VERTEX_POSITION),
            out,
            check
        )
    )
}

// Typed from 00e238e0
pub fn reset_mesh_pools(e: &mut Engine, this: Ptr) {
    const MESH_VERTEX_POOL: u32 = 8;
    const MESH_TRIANGLE_POOL: u32 = 0x20;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_34e0,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::releases_the_blocks_of_a_0xa08_pool(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + MESH_VERTEX_POOL))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_34e0,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::releases_the_blocks_of_a_0xa08_pool(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + MESH_TRIANGLE_POOL))
        )
    );
}

// Typed from 00e24a80
pub fn reset_triangulator_pools(e: &mut Engine, this: Ptr) {
    const MESH_VERTEX_POOL: u32 = 8;
    const MESH_TRIANGLE_POOL: u32 = 0x20;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_39c0,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::releases_the_blocks_of_a_0x288_pool(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + MESH_VERTEX_POOL))
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_3a10,
        crate::havok::geometry_mesh_ops::hkgpmesh_callback::releases_the_blocks_of_a_0x488_pool(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + MESH_TRIANGLE_POOL))
        )
    );
}

// Typed from 00e298f0
pub fn invoke_12(e: &mut Engine, this: Ptr, source: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_9620,
        crate::havok::serialized_blocks::invert_blocks(
            e,
            crate::word_as(this),
            crate::word_as(source)
        )
    );
}

// Typed from 00e3cad0
pub fn get_step(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x60;
    const STEP_2: u32 = 0xc;
    const STEP_3: u32 = 0x6c;
    const STEP_4: u32 = 0x78;
    const VALUE: u32 = 0x20;
    let this = this.addr();
    if e.mem.u32(this.wrapping_add(STEP)) != 0 {
        return 0;
    }
    let shift = e.mem.u32(this.wrapping_add(STEP_2));
    if e.mem.u32(this.wrapping_add(STEP_3)) != 0 {
        return 1u32.wrapping_shl(shift);
    }
    if e.mem.u32(this.wrapping_add(STEP_4)) != 0 {
        let mask = 1u32.wrapping_shl(VALUE.wrapping_sub(shift)).wrapping_sub(1);
        return mask.wrapping_shl(shift);
    }
    u32::MAX
}

// Typed from 00e3cd20
pub fn invoke_step_6(e: &mut Engine, this: Ptr, scale: f32, out: u32, factor: u32) {
    const STEP: u32 = 0x10;
    let table = this.addr().wrapping_add(STEP);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_cc20,
        crate::havok::mesh_support::quantized_bounds::quantised_box_takes_the_largest_triple_values(
            e,
            crate::word_as(table),
            crate::word_as(this.addr()),
            crate::word_as(engine_core::x87::x87_quiet(scale)),
            crate::word_as(out),
            crate::word_as(factor)
        )
    );
}

// Typed from 00e3e020
pub fn hkxvertexbuffer_query(e: &mut Engine, this: Ptr, element: Ptr) -> u32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e3_dfb0, crate::havok::scene_attributes::hkxvertexbuffer_query::hkx_vertex_buffer_get_vertex_data_ptr(e,crate::word_as(this),crate::word_as(element)); registers this, element).u32()
}

// Typed from 00e42ac0
pub fn hkp_vehicle_ray_cast_batching_manager_get_buffer_size(
    e: &mut Engine,
    this: Ptr,
    count: u32,
) -> u32 {
    const FIELD_14: u32 = 0x14;
    const FIELD_C: u32 = 0xc;
    const STRIDE: u32 = 3;
    const SHIFT: u32 = 5;
    const STEP: u32 = 0xf;
    const MASK: u32 = 0xffff_fff0;
    const STRIDE_2: u32 = 5;
    const SHIFT_2: u32 = 4;
    let entries = u32::from(e.mem.u16(this.addr() + FIELD_14));
    let vehicles = e.mem.u32(this.addr() + FIELD_C);
    let outputs = ((entries.wrapping_mul(STRIDE) << SHIFT).wrapping_add(STEP)) & MASK;
    let commands = ((entries.wrapping_mul(STRIDE_2) << SHIFT_2).wrapping_add(STEP)) & MASK;
    let jobs = ((count << SHIFT_2).wrapping_add(STEP)) & MASK;
    outputs
        .wrapping_add(commands)
        .wrapping_add(jobs)
        .wrapping_add(vehicles.wrapping_add(STEP) & MASK)
}

// Typed from 00e42b00
pub fn hkpvehicleraycastbatchingmanager_initialize_offset(
    e: &mut Engine,
    this: Ptr,
    base: u32,
    _unused_2: u32,
    layout: u32,
) {
    const FIELD_14: u32 = 0x14;
    const FIELD_C: u32 = 0xc;
    const STRIDE: u32 = 5;
    const SHIFT: u32 = 4;
    const STEP: u32 = 0xf;
    const MASK: u32 = 0xffff_fff0;
    const FIELD_4: u32 = 4;
    const STRIDE_2: u32 = 3;
    const SHIFT_2: u32 = 5;
    const FIELD_8: u32 = 8;
    let entries = u32::from(e.mem.u16(this.addr() + FIELD_14));
    let vehicles = e.mem.u32(this.addr() + FIELD_C);
    let outputs =
        base.wrapping_add(((entries.wrapping_mul(STRIDE) << SHIFT).wrapping_add(STEP)) & MASK);
    e.mem.set_u32(layout + FIELD_4, outputs);
    let counts = outputs
        .wrapping_add(((entries.wrapping_mul(STRIDE_2) << SHIFT_2).wrapping_add(STEP)) & MASK);
    e.mem.set_u32(layout, base);
    e.mem.set_u32(
        layout + FIELD_C,
        (vehicles.wrapping_add(STEP) & MASK).wrapping_add(counts),
    );
    e.mem.set_u32(layout + FIELD_8, counts);
}

// Typed from 00e43010
pub fn get_buffer_size(e: &mut Engine, this: Ptr, jobs: u32) -> u32 {
    const M_TOTAL_NUM_WHEELS: u32 = 0x14;
    const STRIDE: u32 = 0x50;
    const STEP: u32 = 0xf;
    const MASK: u32 = 0xffff_fff0;
    const STRIDE_2: u32 = 0x70;
    const STRIDE_3: u32 = 0x40;
    const SHIFT: u32 = 4;
    let casts = engine_core::typed_call!(crate::havok::FAMILY, 0x00e4_2fe0, crate::havok::vehicle_controls::hkpvehiclelinearcastbatchingmanager_scene::the_cast_total_adds_every_colliders_answer(e,crate::word_as(this)); registers this).u32();
    let wheels = u32::from(e.mem.u16(this.byte_add(M_TOTAL_NUM_WHEELS).addr()));
    let wheel_records = wheels.wrapping_mul(STRIDE).wrapping_add(STEP) & MASK;
    let cast_records = casts.wrapping_mul(STRIDE_2).wrapping_add(STEP) & MASK;
    let cast_inputs = casts.wrapping_mul(STRIDE_3).wrapping_add(STEP) & MASK;
    let job_headers = ((jobs << SHIFT).wrapping_add(STEP)) & MASK;
    wheel_records
        .wrapping_add(cast_records)
        .wrapping_add(cast_inputs)
        .wrapping_add(job_headers)
}

// Typed from 00e43060
pub fn hkpvehiclelinearcastbatchingmanager_update_total_casts(
    e: &mut Engine,
    this: Ptr,
    base: u32,
    _unused_2: u32,
    regions: Ptr,
) {
    const M_TOTAL_NUM_WHEELS: u32 = 0x14;
    const STRIDE: u32 = 0x50;
    const STEP: u32 = 0xf;
    const MASK: u32 = 0xffff_fff0;
    const STEP_2: u32 = 6;
    const STRIDE_2: u32 = 0x70;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let casts = engine_core::typed_call!(crate::havok::FAMILY, 0x00e4_2fe0, crate::havok::vehicle_controls::hkpvehiclelinearcastbatchingmanager_scene::the_cast_total_adds_every_colliders_answer(e,crate::word_as(this)); registers this).u32();
    let wheels = u32::from(e.mem.u16(this.byte_add(M_TOTAL_NUM_WHEELS).addr()));
    let cast_inputs_at = base.wrapping_add(wheels.wrapping_mul(STRIDE).wrapping_add(STEP) & MASK);
    let cast_records_at =
        cast_inputs_at.wrapping_add(casts.wrapping_shl(STEP_2).wrapping_add(STEP) & MASK);
    let job_headers_at =
        cast_records_at.wrapping_add(casts.wrapping_mul(STRIDE_2).wrapping_add(STEP) & MASK);
    e.mem.set_u32(regions.addr(), base);
    e.mem.set_u32(regions.addr() + FIELD_4, cast_inputs_at);
    e.mem.set_u32(regions.addr() + FIELD_8, cast_records_at);
    e.mem.set_u32(regions.addr() + FIELD_C, job_headers_at);
}

// Typed from 00e44cf0
pub fn hkpprojectilegun_update_remove_reference(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    let projectile = this.addr();
    let entity = e.mem.u32(projectile + FIELD_10);
    if entity == 0 {
        return;
    }
    if e.mem.u32(entity + FIELD_8) != 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x00e4_4cc0,
            super::vehicle_meshes::hkpprojectilegun_invoke_world_remove_entity(e, this)
        );
    }
    let entity = e.mem.u32(projectile + FIELD_10);
    e.call(0x00c9_05b0, &args![entity]);
    e.mem.set_u32(projectile + FIELD_10, 0);
}

// Typed from 00e44e70
pub fn hkpprojectilegun_destruct(e: &mut Engine, this: Ptr) {
    const GUN_PARTS_VTABLE: u32 = 0x010e_bf94;
    const FIELD_8: u32 = 8;
    const GUN_SECOND_BASE_VTABLE: u32 = 0x010e_bf74;
    const SECOND_BASE_FINAL_VTABLE: u32 = 0x0104_dd7c;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    let object = this.addr();
    e.mem.set_u32(object, GUN_PARTS_VTABLE);
    e.mem.set_u32(object + FIELD_8, GUN_SECOND_BASE_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_4cf0,
        crate::havok::operations::hkpprojectilegun_update_remove_reference(e, crate::word_as(this))
    );
    e.mem.set_u32(object + FIELD_8, SECOND_BASE_FINAL_VTABLE);
    e.mem.set_u32(object, BASE_OBJECT_VTABLE);
}

// Typed from 00e44ea0
pub fn hkpprojectilegun_invoke(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_4cf0,
        crate::havok::operations::hkpprojectilegun_update_remove_reference(e, crate::word_as(this))
    );
}

// Typed from 00e44f50
pub fn hkp_projectile_gun_reset(e: &mut Engine, this: Ptr, _unused_0: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_4eb0,
        crate::havok::allocator_tables::hkp_projectile_gun_clear_projectiles(e, this)
    );
}

// Typed from 00e45890
pub fn query_step(e: &mut Engine, this: Ptr, out: u32, first: u32, second: u32) -> u32 {
    const STEP: u32 = 0x1c;
    const STEP_2: u32 = 8;
    let first_mask = e.mem.u32(first.wrapping_add(STEP));
    let second_mask = e.mem.u32(second.wrapping_add(STEP));
    engine_core::typed_call!(
        super::FAMILY,
        0x00e4_55f0,
        super::vehicle_meshes::get_step(
            e,
            Ptr::new(this.addr().wrapping_sub(STEP_2)),
            out,
            first_mask,
            second_mask
        )
    );
    out
}

// Typed from 00e45950
pub fn query_slot(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    holder: u32,
    _unused_3: u32,
    object: u32,
    argument: u32,
) -> u32 {
    const SLOT: u32 = 0x10;
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 0x10;
    let against = e.vcall(object, SLOT, &args![argument]).u32();
    let layers = e.mem.u32(holder.wrapping_add(STEP));
    engine_core::typed_call!(
        super::FAMILY,
        0x00e4_55f0,
        super::vehicle_meshes::get_step(
            e,
            Ptr::new(this.addr().wrapping_sub(STEP_2)),
            out,
            layers,
            against
        )
    );
    out
}

// Typed from 00e45990
pub fn query_step_2(e: &mut Engine, this: Ptr, out: u32, first: u32, second: u32) -> u32 {
    const STEP: u32 = 0x24;
    const STEP_2: u32 = 0x1c;
    const STEP_3: u32 = 0x14;
    let first_mask = e.mem.u32(first.wrapping_add(STEP));
    let second_mask = e.mem.u32(second.wrapping_add(STEP_2));
    engine_core::typed_call!(
        super::FAMILY,
        0x00e4_55f0,
        super::vehicle_meshes::get_step(
            e,
            Ptr::new(this.addr().wrapping_sub(STEP_3)),
            out,
            first_mask,
            second_mask
        )
    );
    out
}

// Typed from 00e45fb0
pub fn hkpgravitygun_invoke_offset(e: &mut Engine, this: Ptr, _a: u32, _b: u32, _c: u32) {
    const FIELD_24: u32 = 0x24;
    if (e.mem.u32(this.addr() + FIELD_24)) != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e4_5e60, crate::havok::extended_mesh_and_constraints::hkpgravitygun_movement::release_slot_removes_a_held_body_and_scales_its_float(e,crate::word_as(this),crate::word_as(0i32)));
    }
}

// Typed from 00e488a0
pub fn query_slot_2(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    holder: u32,
    _unused_3: u32,
    object: u32,
    argument: u32,
) -> u32 {
    const SLOT: u32 = 0x10;
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 0x10;
    let second = e.vcall(object, SLOT, &args![argument]).u32();
    let first = e.mem.u32(holder.wrapping_add(STEP));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_8830,
        crate::havok::geometry_support::group_filter::the_group_filter_answers_its_out_pointer(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP_2))),
            crate::word_as(out),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    out
}

// Typed from 00e48ab0
pub fn query_step_3(e: &mut Engine, this: Ptr, out: u32, first: u32, second: u32) -> u32 {
    const STEP: u32 = 0x1c;
    const STEP_2: u32 = 8;
    let first_value = e.mem.u32(first.wrapping_add(STEP));
    let second_value = e.mem.u32(second.wrapping_add(STEP));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_8830,
        crate::havok::geometry_support::group_filter::the_group_filter_answers_its_out_pointer(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP_2))),
            crate::word_as(out),
            crate::word_as(first_value),
            crate::word_as(second_value)
        )
    );
    out
}

// Typed from 00e48b60
pub fn query_step_4(e: &mut Engine, this: Ptr, out: u32, first: u32, second: u32) -> u32 {
    const STEP: u32 = 0x24;
    const STEP_2: u32 = 0x1c;
    const STEP_3: u32 = 0x14;
    let first_value = e.mem.u32(first.wrapping_add(STEP));
    let second_value = e.mem.u32(second.wrapping_add(STEP_2));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_8830,
        crate::havok::geometry_support::group_filter::the_group_filter_answers_its_out_pointer(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP_3))),
            crate::word_as(out),
            crate::word_as(first_value),
            crate::word_as(second_value)
        )
    );
    out
}

// Typed from 00e533a0
pub fn query_4(e: &mut Engine, result: Ptr, scalar: f32, vector: Ptr) -> Ptr {
    let scalar = f32::from_bits(engine_core::x87::x87_quiet_bits(scalar.to_bits()));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e5_3300,
        crate::havok::spline_fitting::vector::vector_times_scalar_into_a_result(
            e,
            crate::word_as(vector),
            crate::word_as(result),
            crate::word_as(scalar)
        )
    );
    result
}

// Typed from 00e54ad0
pub fn query_5(e: &mut Engine, this: Ptr) -> f32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e5_35a0, crate::havok::spline_fitting::vector::dot_product(e,crate::word_as(this),crate::word_as(this)); registers this, this).f32()
}

// Typed from 00e54b00
pub fn query_in_order(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    let length = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e5_4ae0,
        crate::havok::allocator_tables::query_crt_sqrt(e, this)
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e5_3350,
        crate::havok::spline_fitting::vector::vector_over_scalar_into_a_result(
            e,
            crate::word_as(this),
            crate::word_as(result),
            crate::word_as(f32::from_bits(engine_core::x87::x87_quiet_bits(
                length.to_bits()
            )))
        )
    );
    result
}

// Typed from 00e5c420
pub fn invoke_13(e: &mut Engine, this: Ptr, allocator: u32, index: u32, items: u32, count: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e5_c370,
        crate::havok::geometry_support::block_insert::insert_shifts_the_tail_by_32_byte_elements(
            e,
            crate::word_as(this),
            crate::word_as(allocator),
            crate::word_as(i32::from_ne_bytes(index.to_ne_bytes())),
            crate::word_as(0i32),
            crate::word_as(items),
            crate::word_as(i32::from_ne_bytes(count.to_ne_bytes()))
        )
    );
}

// Typed from 00e5c440
pub fn invoke_14(e: &mut Engine, this: Ptr, allocator: u32, index: u32, items: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e5_c420,
        crate::havok::operations::invoke_13(
            e,
            crate::word_as(this),
            crate::word_as(allocator),
            crate::word_as(index),
            crate::word_as(items),
            1u32
        )
    );
}

// Typed from 00e5cec0
pub fn hkxattributegroup_invoke(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    source: u32,
    count: i32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e5_cdb0,
        crate::havok::geometry_vectors::hk_array_base_hkx_attribute_splice_into(
            e,
            crate::word_as(this),
            crate::word_as(allocator),
            crate::word_as(index),
            crate::word_as(0i32),
            crate::word_as(source),
            crate::word_as(count)
        )
    );
}

// Typed from 00e61720
pub fn hkx_mesh_section_copy_construct(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const MESH_SECTION_VTABLE: u32 = 0x010e_9b7c;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_18: u32 = 0x18;
    const FIELD_24: u32 = 0x24;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    let t = this.addr();
    e.mem.set_u32(t, MESH_SECTION_VTABLE);
    e.mem.set_u16(t + FIELD_6, 1);
    e.mem.set_u32(t + FIELD_8, 0);
    e.mem.set_u32(t + FIELD_C, 0);
    e.mem.set_u32(t + FIELD_10, 0);
    e.mem.set_u32(t + FIELD_14, RECORD);
    e.mem.set_u32(t + FIELD_18, 0);
    e.mem.set_u32(t + FIELD_24, RECORD);
    e.mem.set_u32(t + FIELD_1C, 0);
    e.mem.set_u32(t + FIELD_20, 0);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e6_1770, crate::havok::geometry_support::referenced_arrays::assigns_pointers_and_arrays_with_reference_counts(e,crate::word_as(this),crate::word_as(source)); registers this, source).ptr::<()>()
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c6_81b0, bhk_on_startup_callback_operator()),
        entry!(0x00c6_8a00, bhkworld_invoke_in_order(Ptr, u8)),
        entry!(0x00c6_8ae0, bhkworld_destruct(Ptr)),
        entry!(0x00c6_8de0, bhk_world_update_debugger(Ptr)),
        entry!(0x00c6_8ec0, bhkworld_test_offset(Ptr, Ptr, u32) -> bool),
        entry!(0x00c6_bb70, bhk_ni_collision_object_link_object(Ptr, Ptr)),
        entry!(0x00c7_a730, bhkragdollcontroller_update(Ptr) -> u32),
        entry!(
            0x00c7_ba10,
            bhk_ragdoll_controller_enable_ragdoll_feedback(Ptr, u8)
        ),
        entry!(0x00c7_f4e0, hk_vector4_is_ok3(Ptr, Ptr) -> Ptr),
        entry!(0x00c7_f500, hkvector4_query_argument_2(Ptr, Ptr) -> Ptr),
        entry!(0x00c7_fc60, bhkutilfunctions_update(Ptr) -> u32),
        entry!(0x00c8_0020, bhkutilfunctions_query(Ptr) -> u32),
        entry!(0x00c8_8930, weapon_object_destructor(u32)),
        entry!(0x00c8_94d0, weapon_object_weapon_object(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00c8_b410, bhk_list_shape_link(Ptr, u32)),
        entry!(0x00c8_e9c0, bhk_rigid_body_destruct(Ptr)),
        entry!(0x00c8_eb00, bhk_rigid_body_remove(Ptr) -> u32),
        entry!(0x00ca_53b0, bhkpackednitristripsshape_construct() -> Ptr),
        entry!(0x00ca_6670, bhknitristripsshape_construct() -> Ptr),
        entry!(0x00ca_da70, hkpcharacterproxy_construct(Ptr, Ptr) -> Ptr),
        entry!(
            0x00ca_fbd0,
            hkp_character_proxy_integrate_with_collectors(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00cb_0b80, hk_string_ptr_hk_string_ptr_ov2(Ptr, Ptr) -> Ptr),
        entry!(0x00cb_0bd0, hk_string_ptr_hk_string_ptr_ov3(Ptr, Ptr) -> Ptr),
        entry!(0x00cb_0c00, hk_string_ptr_dtor(Ptr)),
        entry!(0x00cb_0c10, hk_string_ptr_operator_assign(Ptr, Ptr) -> Ptr),
        entry!(0x00cb_0c30, hk_string_ptr_operator_assign_ov2(Ptr, Ptr) -> Ptr),
        entry!(0x00cb_0c50, hk_string_ptr_set(Ptr, Ptr, i32)),
        entry!(0x00cb_1160, hkstring_query_easy_alloc(Ptr, u32) -> Ptr),
        entry!(0x00cb_13c0, hk_string_str_free(Ptr)),
        entry!(0x00cb_1a90, hk_map_base_u32_clear_and_deallocate(Ptr, Ptr)),
        entry!(0x00cb_1e40, hk_map_base_clear_and_deallocate(Ptr, Ptr)),
        entry!(0x00cb_1fb0, hkmap_query_m_hash_mod(Ptr, u32) -> u32),
        entry!(0x00cb_2000, hkmap_query_m_hash_mod_2(Ptr, u32, u32) -> u32),
        entry!(0x00cb_26e0, hk_quaternion_set(Ptr, Ptr)),
        entry!(0x00cb_2830, hk_quaternion_set_and_normalize(Ptr, Ptr)),
        entry!(0x00cb_84f0, bhkorienthingedbodyaction_construct() -> Ptr),
        entry!(0x00cb_a2d0, bhkragdolltemplate_query_operator_new() -> Ptr),
        entry!(0x00cb_f430, setting_t_destruct(Ptr)),
        entry!(0x00cc_01c0, hkostream_query_offset(Ptr, Ptr) -> Ptr),
        entry!(0x00cc_0d30, hkphavoksnapshot_query_physics_data_class(Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00cc_3b30, bhkdashpotaction_query_operator_new() -> Ptr),
        entry!(0x00cc_7500, bhkprismaticconstraint_construct() -> Ptr),
        entry!(0x00cc_a4e0, bhk_mopp_bv_tree_shape_construct(Ptr, u32) -> Ptr),
        entry!(0x00cc_b200, bhkplaneshape_construct() -> Ptr),
        entry!(0x00cd_0c70, hk_free_list_memory_system_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x00cd_1e20,
            hkvisualdebugger_invoke(Ptr, u32, i32, u32, i32)
        ),
        entry!(0x00cd_5530, hk_matrix3_set_mul_mat3_mat3(Ptr, Ptr, Ptr)),
        entry!(0x00cd_55a0, hkmatrix3_invoke(Ptr)),
        entry!(0x00cd_e920, invoke(Ptr, u32, i32, u32, i32)),
        entry!(0x00ce_5300, invoke_2(Ptr, Ptr)),
        entry!(
            0x00cf_2160,
            hk_swept_transform_util_warp_to_rotation(Ptr, Ptr)
        ),
        entry!(0x00cf_4d80, hkp_binary_action_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00cf_5880, query(Ptr) -> i32),
        entry!(0x00cf_5990, hkp_transform_shape_hkp_transform_shape(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00cf_6b50, clear(Ptr, u32)),
        entry!(0x00cf_6bc0, update_enter_critical_section(Ptr)),
        entry!(0x00cf_6c10, test_enter_critical_section(Ptr) -> bool),
        entry!(0x00cf_6d30, initialize_offset(Ptr)),
        entry!(0x00cf_c550, hkp_collision_dispatcher_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x00cf_d660,
            hkp_simple_constraint_contact_mgr_get_all_contact_point_ids(Ptr, Ptr)
        ),
        entry!(
            0x00cf_d720,
            hkp_simple_constraint_contact_mgr_destructor(Ptr)
        ),
        entry!(0x00cf_d780, hkp_simple_constraint_contact_mgr_factory_create_contact_mgr(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00d0_49d0, hkjobqueue_update_offset(Ptr, u32)),
        entry!(0x00d0_4b50, hk_job_queue_add_job(Ptr, Ptr, u32)),
        entry!(0x00d0_5190, hkjobqueue_query(Ptr, Ptr, u32) -> u32),
        entry!(
            0x00d0_7030,
            hk_statistics_collector_add_string_ptr(Ptr, u32, u32)
        ),
        entry!(0x00d0_89c0, hkpaabbtreeworldmanager_invoke_step(Ptr, u32)),
        entry!(0x00d0_89d0, hkpaabbtreeworldmanager_invoke_step_2(Ptr, u32)),
        entry!(0x00d0_89e0, hkpaabbtreeworldmanager_invoke_step_3(Ptr, u32)),
        entry!(0x00d0_8a90, hkpaabbtreeworldmanager_update_offset(Ptr, u32)),
        entry!(
            0x00d0_8fb0,
            hkpaabbtreeworldmanager_update_offset_2(Ptr, u32)
        ),
        entry!(
            0x00d0_8fd0,
            hkpaabbtreeworldmanager_update_offset_3(Ptr, u32)
        ),
        entry!(
            0x00d0_8ff0,
            hkpaabbtreeworldmanager_update_offset_4(u32, u32)
        ),
        entry!(
            0x00d0_99a0,
            hkpaabbtreeworldmanager_invoke_offset(Ptr, u32, u32, u32)
        ),
        entry!(
            0x00d0_ac40,
            hkpkdtreeworldmanager_invoke_in_order(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00d0_c970,
            hkp_continuous_simulation_reset_collision_information_for_entities(
                Ptr, u32, i32, u32, u32
            )
        ),
        entry!(0x00d1_19c0, get_aabb(Ptr, u32, u32)),
        entry!(0x00d1_82a0, hkp3axissweep_initialize(u32, u32, i32) -> Ptr),
        entry!(0x00d1_a2d0, hkp_3_axis_sweep_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x00d1_d490,
            hkaabbtreequeryutils_invoke(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00d1_d4a0, hkaabbtreequeryutils_query(Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d1_d4d0, hkaabbtreequeryutils_query_2(Ptr, Ptr, Ptr, i32) -> u32),
        entry!(0x00d1_d500, hkaabbtreequeryutils_query_3(Ptr, Ptr, Ptr) -> u32),
        entry!(
            0x00d1_d530,
            hkaabbtreequeryutils_invoke_2(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00d1_d540, hkaabbtreequeryutils_query_4(Ptr, Ptr, Ptr, i32) -> u32),
        entry!(0x00d1_d570, hk_aabb_tree_query_utils_query_aabb_uint(Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d2_72e0, hk_buffered_stream_writer_flush(Ptr) -> u32),
        entry!(0x00d2_7520, hk_buffered_stream_writer_destructor(Ptr)),
        entry!(0x00d2_bc30, construct_buffered_reader(Ptr, u32, u32) -> Ptr),
        entry!(0x00d2_bc70, destroy_buffered_reader(Ptr)),
        entry!(0x00d2_be80, hk_stdio_stream_writer_write(Ptr, Ptr, u32) -> i32),
        entry!(0x00d2_bfb0, hkstdiostreamwriter_destruct(Ptr)),
        entry!(
            0x00d2_ec30,
            hkp_symmetric_agent_linear_cast_bv_tree_stream_agent_update_shape_collection_filter(
                Ptr, Ptr, Ptr, u32, u32
            )
        ),
        entry!(
            0x00d3_2030,
            hkp_height_field_agent_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)
        ),
        entry!(
            0x00d3_2150,
            hkp_height_field_agent_get_penetrations(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00d3_2170,
            hkp_height_field_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00d3_3740,
            hkp_convex_list_agent_calc_content_statistics(Ptr, Ptr, u32)
        ),
        entry!(0x00d3_3770, hkp_convex_list_agent_invalidate_tim(Ptr, u32)),
        entry!(
            0x00d3_37a0,
            hkp_convex_list_agent_warp_time(Ptr, f32, f32, u32)
        ),
        entry!(0x00d3_37f0, hkp_convex_list_agent_remove_point(Ptr, u32)),
        entry!(
            0x00d3_3810,
            hkp_convex_list_agent_commit_potential(Ptr, u32)
        ),
        entry!(0x00d3_3830, hkp_convex_list_agent_create_zombie(Ptr, u32)),
        entry!(0x00d3_3890, hkp_convex_list_agent_cleanup(Ptr, u32)),
        entry!(
            0x00d3_3b70,
            hkp_convex_list_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00d3_3c80,
            hkp_convex_list_agent_get_penetrations(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00d3_3da0,
            hkp_convex_list_agent_linear_cast(u32, Ptr, Ptr, Ptr, u32, u32)
        ),
        entry!(0x00d3_4770, hkp_simple_closest_contact_collector_reset(Ptr)),
        entry!(
            0x00d3_4aa0,
            hkp_symmetric_agent_linear_cast_convex_list_update_shape_collection_filter(
                Ptr, Ptr, Ptr, u32, u32
            )
        ),
        entry!(
            0x00d3_6960,
            hkp_list_agent_linear_cast(Ptr, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00d3_6cc0,
            hkp_symmetric_agent_linear_cast_hkp_list_agent_update_shape_collection_filter(
                Ptr, u32, u32, u32, u32
            )
        ),
        entry!(
            0x00d3_7690,
            hkp_multi_ray_convex_agent_get_penetrations(u32, Ptr, Ptr, u32, Ptr)
        ),
        entry!(0x00d3_9130, query_2(u32, u32, u32, u32) -> u32),
        entry!(
            0x00d3_c590,
            hkp_sphere_box_agent_get_penetrations(u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00d3_e510,
            hkp_sphere_capsule_agent_get_penetrations(Ptr, Ptr, Ptr, u32, Ptr)
        ),
        entry!(
            0x00d3_fcc0,
            hkp_sphere_sphere_agent_get_penetrations(Ptr, Ptr, Ptr, u32, Ptr)
        ),
        entry!(0x00d3_fe70, query_3(u32, Ptr, u32, u32) -> u32),
        entry!(
            0x00d4_06a0,
            hkp_box_box_agent_get_closest_points(u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00d4_08c0,
            hkp_box_box_agent_get_penetrations(u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00d4_3600,
            hkp_symmetric_agent_linear_cast_transform_agent_update_shape_collection_filter(
                Ptr, Ptr, Ptr, u32, u32
            )
        ),
        entry!(
            0x00d4_6180,
            hkp_symmetric_agent_linear_cast_bv_agent_update_shape_collection_filter(
                Ptr, Ptr, Ptr, u32, u32
            )
        ),
        entry!(0x00d4_68a0, memory_track_stream_writer_write(Ptr, u32, i32) -> i32),
        entry!(0x00d4_6b20, memory_track_stream_writer_clear(Ptr)),
        entry!(0x00d4_6f60, hk_class_get_member_ov2(Ptr, i32) -> u32),
        entry!(0x00d4_7260, hk_class_get_attribute(Ptr, u32) -> u32),
        entry!(0x00d4_78c0, construct_default_registry(Ptr) -> Ptr),
        entry!(0x00d4_7fd0, hk_type_info_release(Ptr) -> Ptr),
        entry!(0x00d5_0bd0, build_jacobian(Ptr, Ptr, u32)),
        entry!(0x00d5_e750, construct(Ptr, u32, i32) -> Ptr),
        entry!(0x00d5_ed70, hk_solver_allocator_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00d5_f260, hk_leak_detect_allocator_block_alloc(Ptr, u32) -> u32),
        entry!(
            0x00d5_f270,
            hk_leak_detect_allocator_block_free(Ptr, u32, u32)
        ),
        entry!(0x00d5_f290, hk_leak_detect_allocator_buf_alloc(Ptr, Ptr) -> u32),
        entry!(
            0x00d5_f2b0,
            hk_leak_detect_allocator_buf_free(Ptr, u32, u32)
        ),
        entry!(0x00d6_03e0, hk_free_list_allocator_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00d6_0aa0, hk_oarchive_write_array32u(Ptr, Ptr, i32)),
        entry!(0x00d6_0b00, hk_oarchive_write_array_float32(Ptr, Ptr, i32)),
        entry!(0x00d6_47f0, invoke_step(Ptr, Ptr)),
        entry!(0x00d6_4950, invoke_find_world_record(Ptr, Ptr)),
        entry!(0x00d6_6160, invoke_find_world_record_2(Ptr, Ptr)),
        entry!(0x00d6_6370, invoke_step_2(Ptr, Ptr)),
        entry!(0x00d6_6380, invoke_step_3(Ptr, Ptr)),
        entry!(0x00d6_6cb0, hkpmousepickingviewer_invoke_offset(Ptr, u32)),
        entry!(0x00d6_6cd0, hkpmousepickingviewer_destruct(Ptr)),
        entry!(0x00d6_7150, invoke_step_4(Ptr, Ptr)),
        entry!(0x00d6_7160, invoke_step_5(Ptr, Ptr)),
        entry!(0x00d6_9000, hkp_convex_radius_viewer_invoke_step(Ptr, u32)),
        entry!(
            0x00d6_9160,
            hkp_convex_radius_viewer_invoke_find_world(Ptr, u32)
        ),
        entry!(0x00d7_52d0, hkgpconvexhull_query_implementation(Ptr) -> Ptr),
        entry!(0x00d7_5850, hkgpconvexhull_invoke_implementation(Ptr)),
        entry!(0x00d7_6100, hkgpconvexhull_test_implementation(Ptr, Ptr, u32, f32) -> bool),
        entry!(0x00d7_62f0, hkgp_convex_hull_build_mass_properties(Ptr) -> bool),
        entry!(0x00d7_6940, hkgp_convex_hull_destruct(Ptr)),
        entry!(0x00d7_6ca0, hkgp_convex_hull_construct(Ptr) -> Ptr),
        entry!(0x00d7_6cf0, hkgp_convex_hull_clone(Ptr) -> Ptr),
        entry!(
            0x00d7_6d80,
            hkgp_convex_hull_impl_get_oriented_bounding_box(Ptr, Ptr, Ptr)
        ),
        entry!(0x00d7_7bd0, hkgpconvexhull_test_implementation_2(Ptr, i32, u32) -> bool),
        entry!(0x00d7_90a0, hkgpconvexhull_query_implementation_2(Ptr, u32, u32, u32, f32) -> u32),
        entry!(0x00d7_c950, hkgp_abstract_mesh_reset(Ptr)),
        entry!(0x00d7_d1c0, hkgp_abstract_mesh_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00d8_7180, hk_class_member_accessor_construct(Ptr, u32, Ptr) -> Ptr),
        entry!(0x00d8_71a0, hk_class_member_accessor_construct_ov2(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00d8_7210, hk_class_member_accessor_as_pointer(Ptr, i32) -> u32),
        entry!(0x00d8_7220, hk_class_member_accessor_as_cstring(Ptr, i32) -> u32),
        entry!(0x00d8_7230, hk_class_member_accessor_as_string_ptr(Ptr, i32) -> u32),
        entry!(0x00d8_7250, hkclassmemberaccessor_get_u32(Ptr, i32) -> u32),
        entry!(0x00d8_7260, hkclassmemberaccessor_get_u32_2(Ptr, i32) -> u32),
        entry!(0x00d8_7270, hkclassmemberaccessor_get_u32_3(Ptr, i32) -> u32),
        entry!(0x00d8_7280, hkclassmemberaccessor_get_u32_4(Ptr, i32) -> u32),
        entry!(0x00d8_7290, hkclassmemberaccessor_get_u32_5(Ptr, i32) -> u32),
        entry!(0x00d8_72a0, hkclassmemberaccessor_get_u32_6(Ptr, i32) -> u32),
        entry!(0x00d8_72b0, hkclassmemberaccessor_get_u32_7(Ptr, i32) -> u32),
        entry!(0x00d8_72c0, hkclassmemberaccessor_get_u32_8(Ptr, i32) -> u32),
        entry!(0x00d8_72d0, hkclassmemberaccessor_get_u32_9(Ptr, i32) -> u32),
        entry!(0x00d8_72e0, hkclassmemberaccessor_get(Ptr, i32) -> u32),
        entry!(0x00d8_72f0, hkclassmemberaccessor_get_2(Ptr, i32) -> u32),
        entry!(0x00d8_7340, hk_class_member_accessor_as_simple_array(Ptr, i32) -> u32),
        entry!(0x00d8_7350, hk_class_member_accessor_as_homogeneous_array(Ptr, i32) -> u32),
        entry!(0x00d8_7360, hk_class_member_accessor_as_variant(Ptr, i32) -> u32),
        entry!(0x00d9_7970, hk_kd_tree_hk_kd_tree(Ptr, Ptr) -> Ptr),
        entry!(0x00d9_a220, query_offset(Ptr, u32) -> f32),
        entry!(0x00d9_a240, query_offset_2(Ptr, u32) -> f32),
        entry!(0x00d9_a480, query_offset_3(Ptr, u32) -> f32),
        entry!(0x00d9_a4a0, query_offset_4(Ptr, u32) -> f32),
        entry!(0x00d9_be30, hk_aabb_tree_aabb_uint_clear(Ptr)),
        entry!(0x00d9_bed0, hkaabbtree_clear(Ptr)),
        entry!(0x00d9_c2d0, hkaabbtree_invoke(Ptr, u16)),
        entry!(
            0x00d9_db30,
            hk_kd_tree_building_utils_build_tree_ov2(Ptr, Ptr)
        ),
        entry!(0x00da_2bc0, hk_stack_tracer_create() -> Ptr),
        entry!(0x00da_3080, destroy_bsd_socket(Ptr)),
        entry!(0x00da_30a0, construct_bsd_socket(Ptr, u32) -> Ptr),
        entry!(
            0x00da_48e0,
            hk_agent1n_machine_update_shape_collection_filter(Ptr, Ptr)
        ),
        entry!(0x00da_cc00, hkpgskfagent_update_memory_router(u32, u32, u32, u32) -> u32),
        entry!(0x00db_0060, initialize_shift(u32, u32, u32)),
        entry!(
            0x00db_7a80,
            hk_version_util_recompute_class_member_offsets(Ptr)
        ),
        entry!(0x00db_a1a0, hk_version_patch_manager_apply_patches_debug(Ptr, Ptr) -> u32),
        entry!(0x00db_a1e0, hkversionpatchmanager_initialize() -> Ptr),
        entry!(
            0x00db_a320,
            hkversionpatchmanager_invoke(Ptr, u32, i32, u32, i32)
        ),
        entry!(
            0x00db_a340,
            hkversionpatchmanager_invoke_2(Ptr, u32, i32, u32)
        ),
        entry!(0x00db_bfa0, hk_data_class_native_get_declared_member_info(Ptr, u32, u32) -> u32),
        entry!(0x00db_bfd0, hk_data_class_native_get_member_info(Ptr, u32, u32) -> u32),
        entry!(0x00db_def0, hkp_packfile_writer_add_section(Ptr, u32) -> u32),
        entry!(
            0x00db_df30,
            hkp_packfile_writer_set_section_for_class(Ptr, u32, u32)
        ),
        entry!(
            0x00db_e950,
            hkbinarytagfilewriter_invoke_m_num_elems(Ptr, Ptr)
        ),
        entry!(0x00db_ed30, writer_write_string(Ptr, u32)),
        entry!(
            0x00dc_0ed0,
            hk_native_resource_get_imports_exports(Ptr, u32, u32)
        ),
        entry!(0x00dc_0ef0, hk_native_resource_call_destructors(Ptr)),
        entry!(0x00dc_0f20, hk_native_resource_destructor(Ptr)),
        entry!(0x00dc_3b60, hkdataobjectutil_invoke_m_num_elems(Ptr, Ptr)),
        entry!(0x00dc_c5c0, hk_istream_update_offset(u32, u32) -> u32),
        entry!(0x00dd_7360, hk_free_list_free_all_free_blocks(Ptr)),
        entry!(0x00dd_7430, hkfreelist_update_offset(Ptr, Ptr)),
        entry!(0x00dd_7510, hkfreelist_construct(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00dd_7650, hkfreelist_construct_2(Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00dd_8480, hk_large_block_allocator_underscore_alloc(Ptr, u32) -> u32),
        entry!(0x00dd_8700, hk_large_block_allocator_critical_alloc(Ptr, u32) -> u32),
        entry!(
            0x00dd_8b20,
            hklargeblockallocator_initialize_offset(Ptr, Ptr)
        ),
        entry!(0x00dd_8d40, hk_large_block_allocator_hk_large_block_allocator(Ptr, u32) -> Ptr),
        entry!(0x00dd_8d70, hklargeblockallocator_update_offset(Ptr, Ptr)),
        entry!(0x00dd_8df0, hk_large_block_allocator_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00dd_9330, query_enter_critical_section(u32, u32, u32) -> u32),
        entry!(0x00dd_caf0, hk_debug_display_process_ctor(Ptr) -> Ptr),
        entry!(0x00dd_ecb0, invoke_3(Ptr, u32, i32, u32, i32)),
        entry!(0x00dd_ecd0, invoke_4(Ptr, u32, i32, u32)),
        entry!(0x00df_71b0, delete_from_subobject_at_c(Ptr, u8) -> Ptr),
        entry!(0x00df_72c0, query_offset_5(Ptr, Ptr) -> f32),
        entry!(0x00df_72e0, query_offset_6(Ptr, Ptr) -> f32),
        entry!(0x00df_7300, initialize(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00df_7320, query_offset_7(Ptr, Ptr, u32) -> f32),
        entry!(0x00df_8d90, hkpcpuworldraycastjob_query_step(Ptr, Ptr, Ptr) -> Ptr),
        entry!(
            0x00df_b290,
            hkp_mopp_bv_tree_shape_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00df_c810, invoke_5(Ptr, u32)),
        entry!(0x00df_cf20, invoke_6(Ptr, u32)),
        entry!(0x00df_d360, hk_type_info_registry_release(Ptr)),
        entry!(0x00df_d370, hk_type_info_registry_release_2(Ptr)),
        entry!(0x00df_d670, hk_type_info_registry_release_3(Ptr)),
        entry!(0x00df_f460, delete_from_subobject_at_14(Ptr, u8) -> Ptr),
        entry!(0x00e0_0390, invoke_7(Ptr, u32)),
        entry!(0x00e0_04b0, invoke_8(Ptr, u32)),
        entry!(0x00e0_05d0, invoke_9(Ptr, u32)),
        entry!(0x00e0_0690, invoke_10(Ptr, u32)),
        entry!(
            0x00e0_0a40,
            hkp_null_collision_filter_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00e0_0b60, hkp_group_filter_finish_loaded_object(Ptr, u32)),
        entry!(0x00e0_1210, invoke_11(Ptr, u32)),
        entry!(0x00e0_4d30, hk_class_update_metadata_inplace(u32, u32, i32)),
        entry!(0x00e0_6c20, hkpmoppdefaultassembler_query(Ptr, u32) -> u32),
        entry!(
            0x00e0_7510,
            hkp_mopp_default_assembler_init_top_down(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00e0_7c50, hkp_mopp_default_assembler_assemble_cut_and_terminal_command(Ptr, Ptr, Ptr, Ptr) -> i32),
        entry!(
            0x00e0_d280,
            hkmonitorstreamanalyzer_invoke_in_order(Ptr, u32, i32, u32, f32)
        ),
        entry!(0x00e1_18e0, hkgpmesh_query_triangle_vertex_0(Ptr, Ptr, Ptr, u8) -> u8),
        entry!(0x00e2_38e0, reset_mesh_pools(Ptr)),
        entry!(0x00e2_4a80, reset_triangulator_pools(Ptr)),
        entry!(0x00e2_98f0, invoke_12(Ptr, Ptr)),
        entry!(0x00e3_cad0, get_step(Ptr) -> u32),
        entry!(0x00e3_cd20, invoke_step_6(Ptr, f32, u32, u32)),
        entry!(0x00e3_e020, hkxvertexbuffer_query(Ptr, Ptr) -> u32),
        entry!(0x00e4_2ac0, hkp_vehicle_ray_cast_batching_manager_get_buffer_size(Ptr, u32) -> u32),
        entry!(
            0x00e4_2b00,
            hkpvehicleraycastbatchingmanager_initialize_offset(Ptr, u32, u32, u32)
        ),
        entry!(0x00e4_3010, get_buffer_size(Ptr, u32) -> u32),
        entry!(
            0x00e4_3060,
            hkpvehiclelinearcastbatchingmanager_update_total_casts(Ptr, u32, u32, Ptr)
        ),
        entry!(0x00e4_4cf0, hkpprojectilegun_update_remove_reference(Ptr)),
        entry!(0x00e4_4e70, hkpprojectilegun_destruct(Ptr)),
        entry!(0x00e4_4ea0, hkpprojectilegun_invoke(Ptr)),
        entry!(0x00e4_4f50, hkp_projectile_gun_reset(Ptr, u32)),
        entry!(0x00e4_5890, query_step(Ptr, u32, u32, u32) -> u32),
        entry!(0x00e4_5950, query_slot(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00e4_5990, query_step_2(Ptr, u32, u32, u32) -> u32),
        entry!(0x00e4_5fb0, hkpgravitygun_invoke_offset(Ptr, u32, u32, u32)),
        entry!(0x00e4_88a0, query_slot_2(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00e4_8ab0, query_step_3(Ptr, u32, u32, u32) -> u32),
        entry!(0x00e4_8b60, query_step_4(Ptr, u32, u32, u32) -> u32),
        entry!(0x00e5_33a0, query_4(Ptr, f32, Ptr) -> Ptr),
        entry!(0x00e5_4ad0, query_5(Ptr) -> f32),
        entry!(0x00e5_4b00, query_in_order(Ptr, Ptr) -> Ptr),
        entry!(0x00e5_c420, invoke_13(Ptr, u32, u32, u32, u32)),
        entry!(0x00e5_c440, invoke_14(Ptr, u32, u32, u32)),
        entry!(
            0x00e5_cec0,
            hkxattributegroup_invoke(Ptr, u32, i32, u32, i32)
        ),
        entry!(0x00e6_1720, hkx_mesh_section_copy_construct(Ptr, Ptr) -> Ptr),
    ]
}
