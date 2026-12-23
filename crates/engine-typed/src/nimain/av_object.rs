//! `NiAVObject` (the remaining streaming, equality, property removal, viewer strings,
//! cloning, deleting destructor and renderer purge functions) and `NiTMapBase::GetAt`.

use super::bound;
use super::color;
use super::helpers::{
    add_ref, append_slot_bool_viewer, append_slot_viewer_text, cstr_equal, ni_alloc, ni_free,
    ni_sized_delete, release_ref, store_viewer_string_inline, stream_io_one,
};
use super::layout::{NiTPointerList, NiTPointerMap};
use super::matrix3;
use super::object_net;
use super::point3;
use super::transform;
use crate::culling::layout::NiAVObject;
use crate::shader::layout::NiTArray;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiAVObject` size, RTTI, null bound and field offsets.
const NI_AV_OBJECT_SIZE: u32 = 0x9c;
const NI_AV_OBJECT_RTTI: u32 = 0x011f_4280;
const NULL_BOUND: u32 = 0x011f_4288;
const COMPARED_POINT: u32 = 0x011f_426c;
const COLLISION_SWITCH_NAME: u32 = 0x0109_b0f8;
const COLLISION_DATA_NAME: u32 = 0x0109_b0e8;
const PROPERTY_LIST_OFFSET: u32 = 0x24;
const FLAGS_OFFSET: u32 = 0x30;
const LOCAL_ROTATE: u32 = 0x34;
const LOCAL_TRANSLATE: u32 = 0x58;
const LOCAL_SCALE: u32 = 0x64;
const WORLD_ROTATE: u32 = 0x68;
const WORLD_TRANSLATE: u32 = 0x8c;
const WORLD_SCALE: u32 = 0x98;
const PROPERTY_TYPE_COUNT: i32 = 7;

/// `NiStream` field offsets.
const STREAM_BS_VERSION: u32 = 0x04;
const STREAM_NIF_VERSION: u32 = 0xd8;
const STREAM_AV_OBJECT_FLAGS: u32 = 0x284;
const STREAM_COMPARED_NAME: u32 = 0x3bc;

/// Viewer-string labels.
const TEXT_APP_CULLED: u32 = 0x0109_b204;
const TEXT_ALWAYS_DRAW: u32 = 0x0109_b1f8;
const TEXT_LOCAL_TRANSLATE: u32 = 0x0109_b1e4;
const TEXT_LOCAL_ROTATE: u32 = 0x0109_b1d4;
const TEXT_LOCAL_SCALE: u32 = 0x0109_b1c4;
const TEXT_WORLD_TRANSLATE: u32 = 0x0109_b1b0;
const TEXT_WORLD_ROTATE: u32 = 0x0109_b1a0;
const TEXT_WORLD_SCALE: u32 = 0x0109_b190;
const TEXT_WORLD_BOUND: u32 = 0x0109_b184;
const TEXT_SEL_UPDATE: u32 = 0x0109_b178;
const TEXT_SEL_UPDATE_TRANSFORMS: u32 = 0x0109_b164;
const TEXT_SEL_UPDATE_RIGID: u32 = 0x0109_b154;
const TEXT_SEL_UPDATE_PROP_CONTROLLERS: u32 = 0x0109_b138;
const TEXT_COLLISION_OBJECT: u32 = 0x0109_b124;
const TEXT_NO_DECALS: u32 = 0x0109_b118;
const TEXT_FIXED_BOUND: u32 = 0x0109_b10c;

/// Virtual slots.
const SLOT_MAP_HASH_INDEX: u32 = 0x04;
const SLOT_MAP_KEYS_EQUAL: u32 = 0x08;
const SLOT_GET_RTTI: u32 = 0x08;
const SLOT_SAVE_LINK_ID: u32 = 0x30;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_IS_EQUAL: u32 = 0x5c;
const SLOT_PROCESS_CLONE: u32 = 0x68;
const SLOT_PROPERTY_TYPE: u32 = 0x8c;
const SLOT_COLLISION_INITIALIZE: u32 = 0x98;
const SLOT_COLLISION_CONVERT: u32 = 0x9c;
const SLOT_RENDERER_PURGE: u32 = 0xf4;

fn property_list(this: Ptr<NiAVObject>) -> Ptr<NiTPointerList> {
    Ptr::new(this.addr().wrapping_add(PROPERTY_LIST_OFFSET))
}

fn property_count(e: &Engine, this: Ptr<NiAVObject>) -> u32 {
    e.get(property_list(this), NiTPointerList::m_uiCount)
}

fn nif_version(e: &Engine, stream: Ptr) -> u32 {
    e.mem.u32(stream.addr() + STREAM_NIF_VERSION)
}

// Typed from 00b63170
pub fn pointer_map_get_at(e: &mut Engine, this: Ptr<NiTPointerMap>, key: u32, value: Ptr) -> bool {
    let index = e.vcall(this.addr(), SLOT_MAP_HASH_INDEX, &args![key]).u32();
    let table = e.get(this, NiTPointerMap::m_ppkHashTable);
    let mut item = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
    while item != 0 {
        let item_key = e.mem.u32(item + 4);
        if e.vcall(this.addr(), SLOT_MAP_KEYS_EQUAL, &args![key, item_key])
            .bool()
        {
            let found = e.mem.u8(item + 8);
            e.mem.set_u8(value.addr(), found);
            return true;
        }
        item = e.mem.u32(item);
    }
    false
}

// Typed from 00a59e50
pub fn purge_renderer_data(e: &mut Engine, this: Ptr<NiAVObject>, renderer: Ptr) {
    let property = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, this.addr(), 2)
    );
    if property != 0 {
        e.vcall(renderer.addr(), SLOT_RENDERER_PURGE, &args![property]);
    }
}

// Typed from 00a59e70
pub fn process_property_clones(
    e: &mut Engine,
    _this: Ptr<NiAVObject>,
    list: Ptr<NiTPointerList>,
    cloning: Ptr,
) {
    e.with_stack(4, |e, found_value| {
        e.mem.set_u32(found_value.addr(), list.addr());
        let mut node = e.get(list, NiTPointerList::m_pkTail);
        while node != 0 {
            let property = e.mem.u32(node + 8);
            node = e.mem.u32(node + 4);
            let process_map: Ptr<NiTPointerMap> = Ptr::new(e.mem.u32(cloning.addr() + 4));
            if !typed_call!(
                super::FAMILY,
                0x00b6_3170,
                pointer_map_get_at(e, process_map, property, found_value)
            ) {
                e.vcall(property, SLOT_PROCESS_CLONE, &args![cloning]);
            }
        }
    });
}

// Typed from 00a59ec0
pub fn process_clone(e: &mut Engine, this: Ptr<NiAVObject>, cloning: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_b8f0,
        object_net::process_clone(e, this.cast(), cloning)
    );
    if property_count(e, this) != 0 {
        typed_call!(
            super::FAMILY,
            0x00a5_9e70,
            process_property_clones(e, this, property_list(this), cloning)
        );
    }
    let collision = e.get(this, NiAVObject::m_spCollisionObject);
    if collision != 0 {
        e.vcall(collision, SLOT_PROCESS_CLONE, &args![cloning]);
    }
}

// Typed from 00a59f00
pub fn register_streamables(e: &mut Engine, this: Ptr<NiAVObject>, stream: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_c180,
        object_net::register_streamables(e, this.cast(), stream)
    ) {
        return false;
    }
    let mut node = e.get(property_list(this), NiTPointerList::m_pkHead);
    while node != 0 {
        let property = e.mem.u32(node + 8);
        node = e.mem.u32(node);
        if property != 0 {
            e.vcall(property, SLOT_REGISTER_STREAMABLES, &args![stream]);
        }
    }
    let collision = e.get(this, NiAVObject::m_spCollisionObject);
    if collision != 0 {
        e.vcall(collision, SLOT_REGISTER_STREAMABLES, &args![stream]);
    }
    true
}

// Typed from 00a59f50
pub fn property_state_set_property(e: &mut Engine, this: Ptr, property: Ptr) {
    if property.is_null() {
        return;
    }
    let kind = e.vcall(property.addr(), SLOT_PROPERTY_TYPE, &args![]).i32();
    if kind > PROPERTY_TYPE_COUNT {
        return;
    }
    let kind = e.vcall(property.addr(), SLOT_PROPERTY_TYPE, &args![]).u32();
    let slot = this.addr().wrapping_add(kind.wrapping_mul(4));
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, Ptr::new(slot), property)
    );
}

// Typed from 00a5a260
pub fn is_equal(e: &mut Engine, this: Ptr<NiAVObject>, other: Ptr<NiAVObject>) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_c820,
        object_net::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    if (e.mem.u8(other.addr() + FLAGS_OFFSET) ^ e.mem.u8(this.addr() + FLAGS_OFFSET)) & 1 != 0 {
        return false;
    }
    if typed_call!(
        super::FAMILY,
        0x00a8_6c30,
        transform::not_equal(
            e,
            Ptr::new(this.addr() + LOCAL_ROTATE),
            Ptr::new(other.addr() + LOCAL_ROTATE),
        )
    ) {
        return false;
    }
    let count = property_count(e, this);
    if count != property_count(e, other) {
        return false;
    }
    if count != 0 {
        let mut mine = e.get(property_list(this), NiTPointerList::m_pkHead);
        let mut theirs = e.get(property_list(other), NiTPointerList::m_pkHead);
        while mine != 0 {
            let a = e.mem.u32(mine + 8);
            mine = e.mem.u32(mine);
            let b = e.mem.u32(theirs + 8);
            theirs = e.mem.u32(theirs);
            if a == 0 {
                if b != 0 {
                    return false;
                }
            } else if b == 0 || !e.vcall(a, SLOT_IS_EQUAL, &args![b]).bool() {
                return false;
            }
        }
    }
    let a = e.get(this, NiAVObject::m_spCollisionObject);
    let b = e.get(other, NiAVObject::m_spCollisionObject);
    if a != 0 && b != 0 {
        e.vcall(a, SLOT_IS_EQUAL, &args![b]).bool()
    } else {
        a == b
    }
}

// Typed from 00a5a510
pub fn load_binary(e: &mut Engine, this: Ptr<NiAVObject>, stream: Ptr) {
    e.with_stack(0x28, |e, frame| {
        let base = frame.addr();
        let mode = base;
        let size_slot = base + 0x04;
        let bound_word = base + 0x08;
        let velocity = base + 0x0c;
        let initialize_data = base + 0x18;
        let argument = base + 0x24;
        e.mem.set_u32(argument, stream.addr());

        typed_call!(
            super::FAMILY,
            0x00a5_c080,
            object_net::load_binary(e, this.cast(), stream)
        );
        let flags_addr = this.addr() + FLAGS_OFFSET;
        if e.mem.u32(stream.addr() + STREAM_BS_VERSION) < 0x1c {
            stream_io_one(e, stream, false, argument, 2, mode, 2);
            let value = u32::from(e.mem.u16(argument));
            e.mem.set_u32(flags_addr, value);
        } else {
            stream_io_one(e, stream, false, flags_addr, 4, argument, 4);
        }
        if nif_version(e, stream) < 0x0401_000b {
            let low = u32::from(e.mem.u16(flags_addr));
            let value = (e.mem.u32(flags_addr) & 0xffff_fff8)
                .wrapping_add(e.mem.u32(flags_addr) & 0xffff_fff8);
            e.mem.set_u32(flags_addr, value | (low & 7));
        }
        if nif_version(e, stream) < 0x0401_000c {
            let low = u32::from(e.mem.u16(flags_addr));
            let shifted = (e.mem.u32(flags_addr) << 4) & 0xffff_ff00 & 0xffff_ff7f;
            e.mem.set_u32(flags_addr, (low & 0xf) | shifted | 0x70);
        }
        if nif_version(e, stream) < 0x0500_0001 {
            let low = u32::from(e.mem.u16(flags_addr)) & 0xff;
            let high = e.mem.u32(flags_addr) & 0xffff_ff00;
            e.mem.set_u32(flags_addr, high.wrapping_add(high) | low);
        }
        typed_call!(
            super::FAMILY,
            0x00a5_9be0,
            color::color_load_binary(e, Ptr::new(this.addr() + LOCAL_TRANSLATE), stream)
        );
        typed_call!(
            super::FAMILY,
            0x00a5_9a30,
            matrix3::load_binary(e, Ptr::new(this.addr() + LOCAL_ROTATE), stream)
        );
        stream_io_one(e, stream, false, this.addr() + LOCAL_SCALE, 4, argument, 4);

        if nif_version(e, stream) >= 0x0500_0013 {
            typed_call!(
                super::FAMILY,
                0x00a6_4670,
                super::stream::read_multiple_link_ids(e, stream.cast())
            );
            typed_call!(
                super::FAMILY,
                0x00a6_45b0,
                super::stream::read_link_id(e, stream.cast())
            );
        } else {
            let value = e.mem.u32(flags_addr);
            for i in 0..3 {
                e.mem.set_f32(velocity + 4 * i, 0.0);
            }
            e.mem.set_u32(mode, (value >> 1) & 7);
            e.mem
                .set_u32(flags_addr, ((value >> 3) & 0xfffe) | (value & 1));
            typed_call!(
                super::FAMILY,
                0x00a5_9be0,
                color::color_load_binary(e, Ptr::new(velocity), stream)
            );
            typed_call!(
                super::FAMILY,
                0x00a6_4670,
                super::stream::read_multiple_link_ids(e, stream.cast())
            );
            if nif_version(e, stream) < 0x0401_0000 {
                stream_io_one(e, stream, false, bound_word, 4, size_slot, 4);
                let present = e.mem.u32(bound_word) != 0;
                e.mem.set_u8(argument, u8::from(present));
            } else {
                stream_io_one(e, stream, false, argument, 1, size_slot, 1);
            }
            if cstr_equal(
                e,
                stream.addr() + STREAM_COMPARED_NAME,
                COLLISION_SWITCH_NAME,
            ) && (e.mem.u32(flags_addr) >> 3) & 1 == 0
            {
                e.mem.set_u32(mode, 4);
            }
            let create = e.mem.u8(argument) != 0
                || typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_9090,
                    crate::cell_refs::operations::multi_bound_marker_data_differs(
                        e,
                        Ptr::new(velocity),
                        Ptr::new(COMPARED_POINT)
                    )
                )
                || e.mem.u16(mode) != 2;
            if create {
                let object = typed_call!(
                    super::FAMILY,
                    0x00a6_34b0,
                    super::stream::create_object(e, COLLISION_DATA_NAME)
                );
                if object != 0 {
                    let collision_slot = this.addr() + 0x1c;
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0066_b0d0,
                        crate::scene::helpers::pointer_assign(
                            e,
                            Ptr::new(collision_slot),
                            Ptr::new(object)
                        )
                    );
                    let present = e.mem.u8(argument) != 0;
                    let mode_value = e.mem.u16(mode);
                    e.mem.set_u16(initialize_data + 0x0a, mode_value);
                    let collision = e.mem.u32(collision_slot);
                    e.mem.set_u8(initialize_data + 0x08, u8::from(present));
                    e.mem.set_u32(initialize_data, this.addr());
                    e.mem.set_u32(initialize_data + 0x04, stream.addr());
                    e.vcall(
                        collision,
                        SLOT_COLLISION_INITIALIZE,
                        &args![initialize_data],
                    );
                }
            }
        }

        if nif_version(e, stream) < 0x0a00_0102 {
            let value = e.mem.u16(flags_addr);
            e.mem.set_u16(stream.addr() + STREAM_AV_OBJECT_FLAGS, value);
            let value = e.mem.u32(flags_addr) & 0x3f;
            e.mem.set_u32(flags_addr, value);
        }
        let version = nif_version(e, stream);
        if version < 0x0a00_0106 {
            let collision = e.get(this, NiAVObject::m_spCollisionObject);
            if collision != 0 {
                e.vcall(collision, SLOT_COLLISION_CONVERT, &args![version, 0u32]);
            }
        }
        if nif_version(e, stream) < 0x1400_0004 {
            let value = e.mem.u32(flags_addr) & 0xffff_ffbf;
            e.mem.set_u32(flags_addr, value);
        }
        let value = e.mem.u32(flags_addr);
        e.mem
            .set_u32(flags_addr, (value & 0xffff_ffef) | 0x0008_000e);
    });
}

// Typed from 00a5a7f0
pub fn link_object(e: &mut Engine, this: Ptr<NiAVObject>, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_c0e0,
        object_net::link_object(e, this.cast(), stream)
    );
    let mut count = typed_call!(
        super::FAMILY,
        0x00a6_3460,
        super::stream::get_number_of_link_ids(e, stream.cast())
    );
    let old_layout = nif_version(e, stream) < 0x0401_0008;
    e.with_stack(4, |e, pointer| {
        e.mem.set_u32(pointer.addr(), stream.addr());
        while count != 0 {
            count -= 1;
            let object = typed_call!(
                super::FAMILY,
                0x00a6_3430,
                super::stream::get_object_from_link_id(e, stream.cast())
            );
            e.mem.set_u32(pointer.addr(), object);
            if object != 0 {
                add_ref(e, object);
            }
            let list = property_list(this);
            if old_layout {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x00a5_a310,
                    crate::cell_refs::lighting::list_add_tail(e, list.addr(), pointer.addr())
                );
            } else {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_9fd0,
                    crate::cell_refs::lifecycle::ni_property_pointer_list_add_head(
                        e,
                        list.cast(),
                        pointer
                    )
                );
            }
            if object != 0 {
                release_ref(e, object);
            }
        }
    });
    if old_layout || nif_version(e, stream) < 0x0500_0013 {
        return;
    }
    let object = typed_call!(
        super::FAMILY,
        0x00a6_3430,
        super::stream::get_object_from_link_id(e, stream.cast())
    );
    let collision_slot = this.addr() + 0x1c;
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, Ptr::new(collision_slot), Ptr::new(object))
    );
    let collision = e.mem.u32(collision_slot);
    if collision != 0 {
        let version = nif_version(e, stream);
        e.vcall(collision, SLOT_COLLISION_CONVERT, &args![version, 0u32]);
    }
}

// Typed from 00a5a900
pub fn save_binary(e: &mut Engine, this: Ptr<NiAVObject>, stream: Ptr) {
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let argument = frame.addr() + 4;
        e.mem.set_u32(argument, stream.addr());
        typed_call!(
            super::FAMILY,
            0x00a5_c5b0,
            object_net::save_binary(e, this.cast(), stream)
        );
        stream_io_one(e, stream, true, this.addr() + FLAGS_OFFSET, 4, local, 4);
        typed_call!(
            super::FAMILY,
            0x00a6_9780,
            color::color_save_binary(e, Ptr::new(this.addr() + LOCAL_TRANSLATE), stream)
        );
        typed_call!(
            super::FAMILY,
            0x00a5_9a90,
            matrix3::save_binary(e, Ptr::new(this.addr() + LOCAL_ROTATE), stream)
        );
        stream_io_one(e, stream, true, this.addr() + LOCAL_SCALE, 4, local, 4);
        let count = property_count(e, this);
        e.mem.set_u32(argument, count);
        stream_io_one(e, stream, true, argument, 4, local, 4);
        let count = e.mem.i32(argument);
        if count > 0 {
            let buffer = ni_alloc(e, (count as u32).wrapping_mul(4));
            e.mem.set_u32(local, buffer);
            let mut node = e.get(property_list(this), NiTPointerList::m_pkHead);
            let mut out = buffer;
            while node != 0 {
                let next = e.mem.u32(node);
                let property = e.mem.u32(node + 8);
                e.mem.set_u32(out, property);
                out = out.wrapping_add(4);
                node = next;
            }
            let mut index = e.mem.i32(argument).wrapping_sub(1);
            while index >= 0 {
                let buffer = e.mem.u32(local);
                let object = e
                    .mem
                    .u32(buffer.wrapping_add((index as u32).wrapping_mul(4)));
                e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![object]);
                index -= 1;
            }
            let buffer = e.mem.u32(local);
            ni_free(e, buffer);
        }
        let collision = e.get(this, NiAVObject::m_spCollisionObject);
        e.vcall(stream.addr(), SLOT_SAVE_LINK_ID, &args![collision]);
    });
}

// Typed from 00a5aa90
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiAVObject>,
    flags: u32,
) -> Ptr<NiAVObject> {
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a390,
        crate::scene::node::object_drop(e, this.cast())
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_AV_OBJECT_SIZE);
    }
    this
}

// Typed from 00a5aac0
pub fn remove_property(e: &mut Engine, this: Ptr<NiAVObject>, kind: i32, result: Ptr) {
    let clear_result = |e: &mut Engine| {
        let old = e.mem.u32(result.addr());
        if old != 0 {
            release_ref(e, old);
            e.mem.set_u32(result.addr(), 0);
        }
    };
    if kind >= PROPERTY_TYPE_COUNT {
        clear_result(e);
        return;
    }
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let removed = frame.addr() + 4;
        e.mem.set_i32(removed, kind);
        let list = property_list(this);
        let mut node = e.get(list, NiTPointerList::m_pkHead);
        while node != 0 {
            let property = e.mem.u32(node + 8);
            node = e.mem.u32(node);
            e.mem.set_u32(local, property);
            if property == 0 {
                continue;
            }
            add_ref(e, property);
            if e.vcall(property, SLOT_PROPERTY_TYPE, &args![]).i32() == e.mem.i32(removed) {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_c5d0,
                    crate::cell_refs::reference_lifecycle::tesobjectrefr_update_frame_bytes_2(
                        e,
                        list.cast(),
                        removed,
                        local
                    )
                );
                let old = e.mem.u32(removed);
                if old != 0 {
                    release_ref(e, old);
                }
                typed_call!(
                    crate::ai::FAMILY,
                    0x006e_5cc0,
                    crate::ai::movement::ni_pointer_assign(e, result, Ptr::new(local))
                );
                let found = e.mem.u32(local);
                if found != 0 {
                    release_ref(e, found);
                }
                return;
            }
            release_ref(e, property);
        }
        clear_result(e);
    });
}

// Typed from 00a5ad00
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiAVObject>, strings: Ptr<NiTArray>) {
    let strings_ptr = strings.cast();
    e.with_stack(4, |e, frame| {
        let slot = frame.addr();
        e.mem.set_u32(slot, strings.addr());
        typed_call!(
            super::FAMILY,
            0x00a5_ca80,
            object_net::get_viewer_strings(e, this.cast(), strings_ptr)
        );
        let class_name = e.global::<u32>(NI_AV_OBJECT_RTTI);
        let text = super::helpers::viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings_ptr, slot, text);

        let value = e.get(this, NiAVObject::m_uFlags);
        append_slot_bool_viewer(
            e,
            strings_ptr,
            slot,
            TEXT_APP_CULLED,
            u8::from(value & 1 != 0),
        );
        if (e.get(this, NiAVObject::m_uFlags) >> 11) & 1 != 0 {
            append_slot_bool_viewer(e, strings_ptr, slot, TEXT_ALWAYS_DRAW, 1);
        }

        let text = typed_call!(
            super::FAMILY,
            0x00a5_9af0,
            point3::get_viewer_string(
                e,
                Ptr::new(this.addr() + LOCAL_TRANSLATE),
                Ptr::new(TEXT_LOCAL_TRANSLATE)
            )
        )
        .addr();
        append_slot_viewer_text(e, strings_ptr, slot, text);

        let text = typed_call!(
            super::FAMILY,
            0x00a5_98f0,
            matrix3::get_viewer_string(
                e,
                Ptr::new(this.addr() + LOCAL_ROTATE),
                Ptr::new(TEXT_LOCAL_ROTATE)
            )
        )
        .addr();
        append_slot_viewer_text(e, strings_ptr, slot, text);

        let scale = x87_quiet_bits(e.mem.u32(this.addr() + LOCAL_SCALE));
        let text = super::helpers::viewer_f32_bits(e, TEXT_LOCAL_SCALE, scale);
        append_slot_viewer_text(e, strings_ptr, slot, text);

        let text = typed_call!(
            super::FAMILY,
            0x00a5_9af0,
            point3::get_viewer_string(
                e,
                Ptr::new(this.addr() + WORLD_TRANSLATE),
                Ptr::new(TEXT_WORLD_TRANSLATE)
            )
        )
        .addr();
        append_slot_viewer_text(e, strings_ptr, slot, text);

        let text = typed_call!(
            super::FAMILY,
            0x00a5_98f0,
            matrix3::get_viewer_string(
                e,
                Ptr::new(this.addr() + WORLD_ROTATE),
                Ptr::new(TEXT_WORLD_ROTATE)
            )
        )
        .addr();
        append_slot_viewer_text(e, strings_ptr, slot, text);

        let scale = x87_quiet_bits(e.mem.u32(this.addr() + WORLD_SCALE));
        let text = super::helpers::viewer_f32_bits(e, TEXT_WORLD_SCALE, scale);
        append_slot_viewer_text(e, strings_ptr, slot, text);

        let mut bound = e.get(this, NiAVObject::m_kWorldBound).addr();
        if bound == 0 {
            bound = NULL_BOUND;
        }
        let text = typed_call!(
            super::FAMILY,
            0x00a7_fb20,
            bound::get_viewer_string(e, Ptr::new(bound), Ptr::new(TEXT_WORLD_BOUND))
        )
        .addr();
        append_slot_viewer_text(e, strings_ptr, slot, text);

        for (bit, label) in [
            (1, TEXT_SEL_UPDATE),
            (2, TEXT_SEL_UPDATE_TRANSFORMS),
            (4, TEXT_SEL_UPDATE_RIGID),
            (3, TEXT_SEL_UPDATE_PROP_CONTROLLERS),
        ] {
            let set = (e.get(this, NiAVObject::m_uFlags) >> bit) & 1 != 0;
            append_slot_bool_viewer(e, strings_ptr, slot, label, u8::from(set));
        }

        if property_count(e, this) != 0 {
            let mut node = e.get(property_list(this), NiTPointerList::m_pkHead);
            while node != 0 {
                let property = e.mem.u32(node + 8);
                node = e.mem.u32(node);
                let rtti = e.vcall(property, SLOT_GET_RTTI, &args![]).u32();
                let name = e.mem.u32(rtti);
                let text = super::helpers::viewer_ptr(e, name, property);
                store_viewer_string_inline(e, strings.addr(), text);
            }
        }

        let collision = e.get(this, NiAVObject::m_spCollisionObject);
        if collision != 0 {
            let text = super::helpers::viewer_ptr(e, TEXT_COLLISION_OBJECT, collision);
            append_slot_viewer_text(e, strings_ptr, slot, text);
        }
        if (e.get(this, NiAVObject::m_uFlags) >> 10) & 1 != 0 {
            append_slot_bool_viewer(e, strings_ptr, slot, TEXT_NO_DECALS, 1);
        }
        if (e.get(this, NiAVObject::m_uFlags) >> 13) & 1 != 0 {
            append_slot_bool_viewer(e, strings_ptr, slot, TEXT_FIXED_BOUND, 1);
        }
    });
}

// Typed from 00a5b230
pub fn remove_property_discard(e: &mut Engine, this: Ptr<NiAVObject>, kind: i32) {
    e.with_stack(4, |e, local| {
        typed_call!(
            super::FAMILY,
            0x00a5_aac0,
            remove_property(e, this, kind, local)
        );
        let removed = e.mem.u32(local.addr());
        if removed != 0 {
            release_ref(e, removed);
        }
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a5_9e50, purge_renderer_data(Ptr<NiAVObject>, Ptr)),
        entry!(
            0x00a5_9e70,
            process_property_clones(Ptr<NiAVObject>, Ptr<NiTPointerList>, Ptr)
        ),
        entry!(0x00a5_9ec0, process_clone(Ptr<NiAVObject>, Ptr)),
        entry!(
            0x00a5_9f00,
            register_streamables(Ptr<NiAVObject>, Ptr) -> bool
        ),
        entry!(0x00a5_9f50, property_state_set_property(Ptr, Ptr)),
        entry!(
            0x00a5_a260,
            is_equal(Ptr<NiAVObject>, Ptr<NiAVObject>) -> bool
        ),
        entry!(0x00a5_a510, load_binary(Ptr<NiAVObject>, Ptr)),
        entry!(0x00a5_a7f0, link_object(Ptr<NiAVObject>, Ptr)),
        entry!(0x00a5_a900, save_binary(Ptr<NiAVObject>, Ptr)),
        entry!(
            0x00a5_aa90,
            scalar_deleting_destructor(Ptr<NiAVObject>, u32) -> Ptr<NiAVObject>
        ),
        entry!(0x00a5_aac0, remove_property(Ptr<NiAVObject>, i32, Ptr)),
        entry!(
            0x00a5_ad00,
            get_viewer_strings(Ptr<NiAVObject>, Ptr<NiTArray>)
        ),
        entry!(0x00a5_b230, remove_property_discard(Ptr<NiAVObject>, i32)),
        entry!(
            0x00b6_3170,
            pointer_map_get_at(Ptr<NiTPointerMap>, u32, Ptr) -> bool
        ),
    ]
}
