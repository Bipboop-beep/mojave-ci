//! `NiCollisionObject` (`gamebryo-024`, 10 functions):
//! RTTI, construction, scene-graph binding, streaming, equality, and viewer strings.

use super::helpers::{append_viewer_class_name, append_viewer_text, viewer_ptr};
use super::object;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_COLLISION_OBJECT_RTTI: u32 = 0x011f_4ad4;
const NI_COLLISION_OBJECT_VTABLE: u32 = 0x0109_e174;
const FIELD_SCENE_OBJECT: u32 = 0x08;
const AV_OBJECT_COLLISION_SLOT: u32 = 0x1c;
const LABEL_SCENE_OBJECT: u32 = 0x0109_e214;

const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_ADD_VIEWER_STRINGS: u32 = 0x64;
const STREAM_SLOT_SAVE_LINK_ID: u32 = 0x30;

fn bind_scene_object(e: &mut Engine, this: Ptr, object: Ptr) {
    e.mem
        .set_u32(this.addr().wrapping_add(FIELD_SCENE_OBJECT), object.addr());
    if !object.is_null()
        && e.mem
            .u32(object.addr().wrapping_add(AV_OBJECT_COLLISION_SLOT))
            != this.addr()
    {
        engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_bc90,
            crate::env::collision::set_collision(e, crate::word_as(object), crate::word_as(this))
        );
    }
}

// Typed from 00a80fd0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d610,
        object::load_binary(e, this, stream)
    );
    typed_call!(
        super::FAMILY,
        0x00a6_45b0,
        super::stream::read_link_id(e, stream.cast())
    );
}

// Typed from 00a80ff0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
    let scene_object = typed_call!(
        super::FAMILY,
        0x00a6_3430,
        super::stream::get_object_from_link_id(e, stream.cast())
    );
    e.mem
        .set_u32(this.addr().wrapping_add(FIELD_SCENE_OBJECT), scene_object);
}

// Typed from 00a81010
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_d2f0,
        object::register_streamables(e, this, stream)
    ) {
        return false;
    }
    let scene_object = e.mem.u32(this.addr() + FIELD_SCENE_OBJECT);
    if scene_object != 0 {
        e.vcall(scene_object, SLOT_REGISTER_STREAMABLES, &args![stream]);
    }
    true
}

// Typed from 00a81040
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
    let scene_object = e.mem.u32(this.addr() + FIELD_SCENE_OBJECT);
    e.vcall(
        stream.addr(),
        STREAM_SLOT_SAVE_LINK_ID,
        &args![scene_object],
    );
}

// Typed from 00a81060
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(super::FAMILY, 0x00a5_d470, object::is_equal(e, this, other)) {
        return false;
    }
    let scene_object = e.mem.u32(this.addr() + FIELD_SCENE_OBJECT);
    (scene_object != 0) == !other.is_null()
}

// Typed from 00a810a0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_COLLISION_OBJECT_RTTI)
}

// Typed from 00a810b0
pub fn set_scene_graph_object(e: &mut Engine, this: Ptr, scene_object: Ptr) {
    bind_scene_object(e, this, scene_object);
}

// Typed from 00a810d0
pub fn construct(e: &mut Engine, this: Ptr, scene_object: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, this.cast())
    );
    e.mem.set_u32(this.addr(), NI_COLLISION_OBJECT_VTABLE);
    bind_scene_object(e, this, scene_object);
    this
}

// Typed from 00a81100
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d6e0,
        object::get_viewer_strings(e, this, strings.cast())
    );
    append_viewer_class_name(e, NI_COLLISION_OBJECT_RTTI, strings);
    e.vcall(this.addr(), SLOT_ADD_VIEWER_STRINGS, &args![strings]);
}

// Typed from 00a81160
pub fn add_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    append_viewer_class_name(e, NI_COLLISION_OBJECT_RTTI, strings);
    let scene_object = e.mem.u32(this.addr() + FIELD_SCENE_OBJECT);
    let text = viewer_ptr(e, LABEL_SCENE_OBJECT, scene_object);
    append_viewer_text(e, strings, text);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_0fd0, load_binary(Ptr, Ptr)),
        entry!(0x00a8_0ff0, link_object(Ptr, Ptr)),
        entry!(0x00a8_1010, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a8_1040, save_binary(Ptr, Ptr)),
        entry!(0x00a8_1060, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a8_10a0, get_rtti() -> Ptr),
        entry!(0x00a8_10b0, set_scene_graph_object(Ptr, Ptr)),
        entry!(0x00a8_10d0, construct(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_1100, get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a8_1160, add_viewer_strings(Ptr, Ptr)),
    ]
}
