//! `NiOldScreenSpace` (`gamebryo-028`, 51 functions):
//! `NiScreenGeometry`, `NiScreenGeometryData`, `NiScreenGeometryData::ScreenElement`,
//! `NiScreenPolygon`, `NiScreenSpaceCamera`, their SDM pool lifecycle, and helper arrays.

use super::helpers::{
    add_ref, append_slot_viewer_text, low_u16, ni_alloc, ni_free, ni_new, ni_sized_delete,
    release_ref, store_viewer_string_inline, stream_io_one, viewer_class_name, viewer_ptr,
    viewer_u16, viewer_u32,
};
use super::palette::{memory_allocate, memory_deallocate};
use super::{
    av_object, camera, color, geometry_data, misc, object, particle_meshes, tri_shape,
    tri_shape_data, viewer_strings,
};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_load32;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_SCREEN_GEOMETRY_RTTI: u32 = 0x011f_5e5c;
const NI_SCREEN_POLYGON_RTTI: u32 = 0x011f_5e64;
const NI_SCREEN_GEOMETRY_DATA_RTTI: u32 = 0x011f_5e54;
const NI_SCREEN_SPACE_CAMERA_RTTI: u32 = 0x011f_5e6c;

const SCREEN_SPACE_POOL_SLOT: u32 = 0x011f_5e50;

const SCREEN_ELEMENT_CONSTRUCT_ADDR: u32 = 0x00a8_ff50;
const COLOR_CONSTRUCT_ADDR: u32 = 0x004a_7800;

const NI_SCREEN_GEOMETRY_VTABLE: u32 = 0x0109_f81c;
const NI_SCREEN_POLYGON_VTABLE: u32 = 0x0109_f914;
const SCREEN_ELEMENT_VTABLE: u32 = 0x0109_f814;
const NI_SCREEN_GEOMETRY_DATA_VTABLE: u32 = 0x0109_f9c4;
const NI_SCREEN_SPACE_CAMERA_VTABLE: u32 = 0x0109_fab4;
const ELEMENT_ARRAY_VTABLE: u32 = 0x0109_f9a4;
const ELEMENT_PRIMITIVE_ARRAY_VTABLE: u32 = 0x0109_f9ac;
const POLYGON_ARRAY_VTABLE: u32 = 0x0109_f9b4;
const TEXTURE_ARRAY_VTABLE: u32 = 0x0109_f9bc;
const POLYGON_OBJECT_ARRAY_VTABLE: u32 = 0x0109_fa7c;
const TEXTURE_OBJECT_ARRAY_VTABLE: u32 = 0x0109_fa84;

const NI_SCREEN_GEOMETRY_SIZE: u32 = 0xc4;
const NI_SCREEN_POLYGON_SIZE: u32 = 0x1c;
const NI_SCREEN_GEOMETRY_DATA_SIZE: u32 = 0x70;
const NI_SCREEN_SPACE_CAMERA_SIZE: u32 = 0x134;
const ELEMENT_SIZE: u32 = 0x14;
const POOL_SIZE: u32 = 0x18;
const POOL_CHUNK_HEADER_SIZE: u32 = 0x0c;
const PROPERTY_STATE_SIZE: u32 = 0x1c;

const STREAM_FILE_VERSION: u32 = 0xd8;
const VERSION_4010000: u32 = 0x0401_0000;
const VERSION_A00010F: u32 = 0x0a00_010f;

const SLOT_GET_RTTI: u32 = 0x08;
const SLOT_SAVE_LINK_ID: u32 = 0x30;
const SLOT_CREATE_CLONE: u32 = 0x48;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_PROCESS_CLONE: u32 = 0x68;
const SLOT_PROPERTY_TYPE: u32 = 0x8c;

const LABEL_PIXEL_ACCURATE: u32 = 0x0109_fa98;
const LABEL_NUM_ELEMENTS: u32 = 0x0109_fa88;
const LABEL_VERTICES: u32 = 0x0109_c14c;
const LABEL_VERTEX: u32 = 0x0109_c140;
const LABEL_TEXTURE: u32 = 0x0109_c0e4;
const LABEL_COLOR: u32 = 0x0109_c104;

const POLYGON_NULL: u32 = 0x011f_5e74;
const POLYGON_NULL_GUARD: u32 = 0x011f_5e78;
const POLYGON_NULL_DESTRUCT: u32 = 0x00fd_b140;
const TEXTURE_NULL: u32 = 0x011f_5e7c;
const TEXTURE_NULL_GUARD: u32 = 0x011f_5e80;
const TEXTURE_NULL_DESTRUCT: u32 = 0x00fd_b110;

const FIELD_PIXEL_ACCURATE: u32 = 0x58;
const FIELD_ELEMENTS: u32 = 0x60;
const FIELD_POLYGON_PROPERTIES: u32 = 0x08;
const FIELD_POLYGON_VERTEX_COUNT: u32 = 0x0c;
const FIELD_POLYGON_VERTICES: u32 = 0x10;
const FIELD_POLYGON_TEXTURE: u32 = 0x14;
const FIELD_POLYGON_COLORS: u32 = 0x18;
const FIELD_CAMERA_POLYGONS: u32 = 0x114;
const FIELD_CAMERA_TEXTURES: u32 = 0x124;

fn block_bytes(count: u32, size: u32) -> u32 {
    count.saturating_mul(size)
}

fn destroy_element(e: &mut Engine, element: u32) {
    let vertices = e.mem.u32(element + 8);
    e.mem.set_u32(element, SCREEN_ELEMENT_VTABLE);
    memory_deallocate(e, vertices);
    let colors = e.mem.u32(element + 0x0c);
    memory_deallocate(e, colors);
    let coords = e.mem.u32(element + 0x10);
    memory_deallocate(e, coords);
}

fn same_float(e: &Engine, a: u32, b: u32) -> bool {
    x87_load32(e.mem.u32(b)) == x87_load32(e.mem.u32(a))
}

fn same_optional_floats(e: &Engine, mine: u32, theirs: u32, count: u32, floats: u32) -> bool {
    if (mine != 0) != (theirs != 0) {
        return false;
    }
    if mine == 0 {
        return true;
    }
    (0..count).all(|entry| {
        let base = entry * 4 * floats;
        (0..floats).all(|f| same_float(e, mine + base + 4 * f, theirs + base + 4 * f))
    })
}

fn object_array_set_at(
    e: &mut Engine,
    array: u32,
    index: u32,
    value: Ptr,
    null_slot: u32,
    guard: u32,
    destructor: u32,
) {
    if e.mem.u8(guard) & 1 == 0 {
        let word = e.mem.u32(guard);
        e.mem.set_u32(guard, word | 1);
        e.mem.set_u32(null_slot, 0);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_658f,
            crate::crt::runtime::atexit(e, Ptr::new(destructor))
        );
    }
    let size = u32::from(e.mem.u16(array + 0x0a));
    let new = e.mem.u32(value.addr());
    let empty = e.mem.u32(null_slot);
    if index >= size {
        e.mem.set_u16(array + 0x0a, low_u16(index.wrapping_add(1)));
        if new != empty {
            let count = e.mem.u16(array + 0x0c);
            e.mem.set_u16(array + 0x0c, count.wrapping_add(1));
        }
    } else {
        let base = e.mem.u32(array + 4);
        let entry = e.mem.u32(base.wrapping_add(4 * index));
        if new != empty {
            if entry == empty {
                let count = e.mem.u16(array + 0x0c);
                e.mem.set_u16(array + 0x0c, count.wrapping_add(1));
            }
        } else if entry != empty {
            let count = e.mem.u16(array + 0x0c);
            e.mem.set_u16(array + 0x0c, count.wrapping_add(0xffff));
        }
    }
    let slot = e.mem.u32(array + 4).wrapping_add(index.wrapping_mul(4));
    let old = e.mem.u32(slot);
    if old == e.mem.u32(value.addr()) {
        return;
    }
    if old != 0 {
        release_ref(e, old);
    }
    let new = e.mem.u32(value.addr());
    e.mem.set_u32(slot, new);
    if new != 0 {
        add_ref(e, new);
    }
}

fn call_array_set_at(e: &mut Engine, is_texture: bool, target: Ptr, index: u32, value: Ptr) {
    if is_texture {
        typed_call!(
            super::FAMILY,
            0x00a9_0980,
            texture_array_set_at(e, target, index, value)
        );
    } else {
        typed_call!(
            super::FAMILY,
            0x00a9_08b0,
            polygon_array_set_at(e, target, index, value)
        );
    }
}

fn copy_pointer_array(
    e: &mut Engine,
    this: u32,
    clone: u32,
    cloning: Ptr,
    offset: u32,
    is_texture: bool,
    temporary: Ptr,
) {
    let (source, target) = (this + offset, clone.wrapping_add(offset));
    let size = u32::from(e.mem.u16(source + 0x0a));
    typed_call!(
        crate::animation::FAMILY,
        0x00a4_7770,
        crate::animation::controller_manager::sequence_array_set_size(e, Ptr::new(target), size)
    );
    let grow = e.mem.u16(source + 0x0e);
    e.mem.set_u16(target + 0x0e, grow);
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(source + 0x0a)) {
        let base = e.mem.u32(source + 4);
        let original = e.mem.u32(base.wrapping_add(4 * index));
        if original == 0 {
            e.mem.set_u32(temporary.addr(), 0);
            call_array_set_at(e, is_texture, Ptr::new(target), index, temporary);
        } else {
            add_ref(e, original);
            let copy = e.vcall(original, SLOT_CREATE_CLONE, &args![cloning]).u32();
            e.mem.set_u32(temporary.addr(), copy);
            if copy != 0 {
                add_ref(e, copy);
            }
            call_array_set_at(e, is_texture, Ptr::new(target), index, temporary);
            if copy != 0 {
                release_ref(e, copy);
            }
            release_ref(e, original);
        }
        index += 1;
    }
}

fn pointer_array_scalar_dtor(e: &mut Engine, this: Ptr, flags: u32, vtable: u32) -> Ptr {
    let block = e.mem.u32(this.addr() + 4);
    e.mem.set_u32(this.addr(), vtable);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a4_7600,
        crate::animation::sequence_native::controllers_delete_storage(e, crate::word_as(block))
    );
    if flags & 1 != 0 {
        memory_deallocate(e, this.addr());
    }
    this
}

// Typed from 00a877d0
pub fn screen_geometry_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a9_8ea0,
        particle_meshes::load_binary(e, this.cast(), stream)
    );
}

// Typed from 00a877e0
pub fn screen_geometry_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_1d10,
        particle_meshes::save_binary(e, this.cast(), stream)
    );
}

// Typed from 00a8ff70
pub fn screen_geometry_get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_SCREEN_GEOMETRY_RTTI)
}

// Typed from 00a8ff80
pub fn screen_geometry_create_object(e: &mut Engine) -> Ptr {
    let object = ni_new(e, NI_SCREEN_GEOMETRY_SIZE);
    if object == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_44a0,
        crate::geometry::nimain_objects::tri_shape_construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, NI_SCREEN_GEOMETRY_VTABLE);
    Ptr::new(object)
}

// Typed from 00a8ffb0
pub fn screen_polygon_get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_SCREEN_POLYGON_RTTI)
}

// Typed from 00a8ffc0
pub fn screen_polygon_create_object(e: &mut Engine) -> Ptr {
    let obj = ni_new(e, NI_SCREEN_POLYGON_SIZE);
    if obj == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, Ptr::new(obj))
    );
    e.mem.set_u16(obj + FIELD_POLYGON_VERTEX_COUNT, 0);
    e.mem.set_u32(obj + FIELD_POLYGON_VERTICES, 0);
    e.mem.set_u32(obj + FIELD_POLYGON_TEXTURE, 0);
    e.mem.set_u32(obj + FIELD_POLYGON_COLORS, 0);
    e.mem.set_u32(obj, NI_SCREEN_POLYGON_VTABLE);
    Ptr::new(obj)
}

// Typed from 00a90000
pub fn screen_space_camera_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_1450,
        camera::load_binary(e, this, stream)
    );
}

// Typed from 00a90020
pub fn screen_space_camera_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_16c0,
        camera::save_binary(e, this, stream)
    );
}

// Typed from 00a90030
pub fn screen_space_camera_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    typed_call!(super::FAMILY, 0x00a6_ff20, camera::is_equal(e, this, other))
}

// Typed from 00a90040
pub fn screen_geometry_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_SCREEN_GEOMETRY_VTABLE);
    typed_call!(
        crate::geometry::FAMILY,
        0x00a8_9760,
        crate::geometry::nimain_objects::tri_based_geom_destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_SCREEN_GEOMETRY_SIZE);
    }
    this
}

// Typed from 00a90070
pub fn screen_geometry_create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = ni_new(e, NI_SCREEN_GEOMETRY_SIZE);
    if clone != 0 {
        typed_call!(
            crate::geometry::FAMILY,
            0x00a7_44a0,
            crate::geometry::nimain_objects::tri_shape_construct(e, Ptr::new(clone))
        );
        e.mem.set_u32(clone, NI_SCREEN_GEOMETRY_VTABLE);
    }
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_44c0,
        crate::geometry::nimain_objects::tri_shape_copy_members(e, this, Ptr::new(clone), cloning)
    );
    Ptr::new(clone)
}

// Typed from 00a900c0
pub fn screen_polygon_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_d2f0,
        object::register_streamables(e, this, stream)
    ) {
        return false;
    }
    for offset in (0..0x1cu32).step_by(4) {
        let state = e.mem.u32(this.addr() + FIELD_POLYGON_PROPERTIES);
        let prop = e.mem.u32(state.wrapping_add(offset));
        e.vcall(prop, SLOT_REGISTER_STREAMABLES, &args![stream]);
    }
    true
}

// Typed from 00a90100
pub fn screen_space_camera_process_clone(e: &mut Engine, this: Ptr, cloning: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_9ec0,
        av_object::process_clone(e, this.cast(), cloning)
    );
    for offset in [FIELD_CAMERA_POLYGONS, FIELD_CAMERA_TEXTURES] {
        let array = this.addr() + offset;
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(array + 0x0a)) {
            let base = e.mem.u32(array + 4);
            let obj = e.mem.u32(base.wrapping_add(4 * index));
            if obj != 0 {
                e.vcall(obj, SLOT_PROCESS_CLONE, &args![cloning]);
            }
            index += 1;
        }
    }
}

// Typed from 00a90180
pub fn element_array_set_size(e: &mut Engine, this: Ptr, new_max: u32) {
    let base = this.addr();
    if new_max == u32::from(e.mem.u16(base + 8)) {
        return;
    }
    let low = low_u16(new_max);
    if new_max < u32::from(e.mem.u16(base + 0x0a)) {
        let mut index = low;
        if index < e.mem.u16(base + 0x0a) {
            loop {
                let ptrs = e.mem.u32(base + 4);
                let slot = ptrs.wrapping_add(u32::from(index) * 4);
                if e.mem.u32(slot) != 0 {
                    e.mem.set_u32(slot, 0);
                    let present = e.mem.u16(base + 0x0c);
                    e.mem.set_u16(base + 0x0c, present.wrapping_sub(1));
                }
                index = index.wrapping_add(1);
                if index >= e.mem.u16(base + 0x0a) {
                    break;
                }
            }
        }
        e.mem.set_u16(base + 0x0a, low);
    }
    let old = e.mem.u32(base + 4);
    e.mem.set_u16(base + 8, low);
    if new_max != 0 {
        let storage = ni_alloc(e, u32::from(low) * 4);
        e.mem.set_u32(base + 4, storage);
        let size = e.mem.u16(base + 0x0a);
        if size != 0 {
            let mut index = 0u16;
            loop {
                let dst = e.mem.u32(base + 4);
                let value = e.mem.u32(old.wrapping_add(u32::from(index) * 4));
                e.mem.set_u32(dst.wrapping_add(u32::from(index) * 4), value);
                index = index.wrapping_add(1);
                if index >= e.mem.u16(base + 0x0a) {
                    break;
                }
            }
        }
        let mut index = e.mem.u16(base + 0x0a);
        if index < e.mem.u16(base + 8) {
            loop {
                let dst = e.mem.u32(base + 4);
                e.mem.set_u32(dst.wrapping_add(u32::from(index) * 4), 0);
                index = index.wrapping_add(1);
                if index >= e.mem.u16(base + 8) {
                    break;
                }
            }
        }
    } else {
        e.mem.set_u32(base + 4, 0);
    }
    ni_free(e, old);
}

// Typed from 00a90260
pub fn element_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let block = e.mem.u32(this.addr() + 4);
    e.mem.set_u32(this.addr(), ELEMENT_ARRAY_VTABLE);
    ni_free(e, block);
    if flags & 1 != 0 {
        memory_deallocate(e, this.addr());
    }
    this
}

// Typed from 00a90290
pub fn screen_element_array_new(e: &mut Engine, count: u32) -> Ptr {
    let bytes = block_bytes(count, ELEMENT_SIZE);
    let size = bytes.saturating_add(4);
    let block = memory_allocate(e, size);
    if block == 0 {
        return Ptr::NULL;
    }
    let first = block + 4;
    e.mem.set_u32(block, count);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            first,
            ELEMENT_SIZE,
            i32::from_ne_bytes(count.to_ne_bytes()),
            SCREEN_ELEMENT_CONSTRUCT_ADDR
        )
    );
    Ptr::new(first)
}

// Typed from 00a902e0
pub fn screen_element_vector_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 2 != 0 {
        let block = this.addr().wrapping_sub(4);
        let count = e.mem.u32(block);
        let mut end = this
            .addr()
            .wrapping_add(count.wrapping_mul(5).wrapping_mul(4));
        let mut remaining = i32::from_ne_bytes(count.to_ne_bytes()).wrapping_sub(1);
        while remaining >= 0 {
            end = end.wrapping_sub(ELEMENT_SIZE);
            destroy_element(e, end);
            remaining = remaining.wrapping_sub(1);
        }
        if flags & 1 != 0 {
            memory_deallocate(e, block);
        }
        return Ptr::new(block);
    }
    destroy_element(e, this.addr());
    if flags & 1 != 0 {
        memory_deallocate(e, this.addr());
    }
    this
}

// Typed from 00a903a0
pub fn screen_geometry_data_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (a, b) = (this.addr(), other.addr());
    if !typed_call!(
        super::FAMILY,
        0x00a7_b7e0,
        tri_shape_data::is_equal(e, this, other)
    ) {
        return false;
    }
    if e.mem.u8(b + FIELD_PIXEL_ACCURATE) != e.mem.u8(a + FIELD_PIXEL_ACCURATE) {
        return false;
    }
    let count = u32::from(e.mem.u16(b + 0x6c));
    if count != u32::from(e.mem.u16(a + 0x6c)) {
        return false;
    }
    if e.mem.u16(b + 0x6a) != e.mem.u16(a + 0x6a) {
        return false;
    }
    let mine_base = e.mem.u32(a + 0x64);
    let theirs_offset = e.mem.u32(b + 0x64).wrapping_sub(mine_base);
    for index in 0..count {
        let slot = mine_base.wrapping_add(4 * index);
        let theirs = e.mem.u32(slot.wrapping_add(theirs_offset));
        let mine = e.mem.u32(slot);
        if theirs == 0 {
            if mine != 0 {
                return false;
            }
            continue;
        }
        if mine == 0 {
            return false;
        }
        let vertices = u32::from(e.mem.u16(theirs + 4));
        let sets = u32::from(e.mem.u16(theirs + 6));
        if vertices != u32::from(e.mem.u16(mine + 4)) || sets != u32::from(e.mem.u16(mine + 6)) {
            return false;
        }
        let (mut point, other_point) = (e.mem.u32(theirs + 8), e.mem.u32(mine + 8));
        let (mut col, other_col) = (e.mem.u32(theirs + 0x0c), e.mem.u32(mine + 0x0c));
        let (mut coords, other_coords) = (e.mem.u32(theirs + 0x10), e.mem.u32(mine + 0x10));
        let point_offset = other_point.wrapping_sub(point);
        let col_offset = other_col.wrapping_sub(col);
        let coord_offset = other_coords.wrapping_sub(coords);
        for _ in 0..vertices {
            let pair = point.wrapping_add(point_offset);
            if typed_call!(
                crate::forms::FAMILY,
                0x0051_c330,
                crate::forms::methods::tesobjecttree_test_pair_equals(e, Ptr::new(point), pair)
            ) {
                return false;
            }
            let pair = col.wrapping_add(col_offset);
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_4c90,
                crate::cell_refs::operations::bgsprimitive_query(e, Ptr::new(col), Ptr::new(pair))
            ) != 0
            {
                return false;
            }
            let mut coord = coords;
            for _ in 0..sets {
                let pair = coord.wrapping_add(coord_offset);
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0051_c330,
                    crate::forms::methods::tesobjecttree_test_pair_equals(e, Ptr::new(coord), pair)
                ) {
                    return false;
                }
                coord = coord.wrapping_add(8);
            }
            point = point.wrapping_add(8);
            col = col.wrapping_add(0x10);
            coords = coords.wrapping_add(sets.wrapping_mul(8));
        }
    }
    true
}

// Typed from 00a90560
pub fn screen_polygon_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let polygon = this.addr();
    let vertices = e.mem.u32(polygon + FIELD_POLYGON_VERTICES);
    e.mem.set_u32(polygon, NI_SCREEN_POLYGON_VTABLE);
    memory_deallocate(e, vertices);
    for field in [FIELD_POLYGON_TEXTURE, FIELD_POLYGON_COLORS] {
        let block = e.mem.u32(polygon + field);
        memory_deallocate(e, block);
    }
    typed_call!(super::FAMILY, 0x00a5_d3d0, object::destruct(e, this.cast()));
    if flags & 1 != 0 {
        ni_sized_delete(e, polygon, NI_SCREEN_POLYGON_SIZE);
    }
    this
}

// Typed from 00a905c0
pub fn screen_polygon_create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = ni_new(e, NI_SCREEN_POLYGON_SIZE);
    if clone != 0 {
        typed_call!(
            super::FAMILY,
            0x00a5_d3a0,
            object::construct(e, Ptr::new(clone))
        );
        e.mem.set_u32(clone, NI_SCREEN_POLYGON_VTABLE);
        e.mem.set_u16(clone + FIELD_POLYGON_VERTEX_COUNT, 0);
        e.mem.set_u32(clone + FIELD_POLYGON_VERTICES, 0);
        e.mem.set_u32(clone + FIELD_POLYGON_TEXTURE, 0);
        e.mem.set_u32(clone + FIELD_POLYGON_COLORS, 0);
    }
    typed_call!(
        super::FAMILY,
        0x00a5_d450,
        object::copy_members(e, this, Ptr::new(clone), cloning)
    );
    let block = memory_allocate(e, PROPERTY_STATE_SIZE);
    let state = if block != 0 {
        let original = e.mem.u32(this.addr() + FIELD_POLYGON_PROPERTIES);
        typed_call!(
            crate::scene::FAMILY,
            0x00a8_9810,
            crate::scene::properties::state_copy(e, Ptr::new(block), Ptr::new(original))
        )
        .addr()
    } else {
        0
    };
    e.mem
        .set_u32(clone.wrapping_add(FIELD_POLYGON_PROPERTIES), state);
    Ptr::new(clone)
}

// Typed from 00a90640
pub fn screen_polygon_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
    let mut remaining = typed_call!(
        super::FAMILY,
        0x00a6_3460,
        super::stream::get_number_of_link_ids(e, stream.cast())
    );
    while remaining != 0 {
        remaining -= 1;
        let obj = typed_call!(
            super::FAMILY,
            0x00a6_3430,
            super::stream::get_object_from_link_id(e, stream.cast())
        );
        let state = e.mem.u32(this.addr() + FIELD_POLYGON_PROPERTIES);
        if obj == 0 {
            continue;
        }
        if e.vcall(obj, SLOT_PROPERTY_TYPE, &args![]).i32() > 7 {
            continue;
        }
        let kind = e.vcall(obj, SLOT_PROPERTY_TYPE, &args![]).u32();
        let slot = state.wrapping_add(kind.wrapping_mul(4));
        let old = e.mem.u32(slot);
        if old == obj {
            continue;
        }
        if old != 0 {
            release_ref(e, old);
        }
        e.mem.set_u32(slot, obj);
        add_ref(e, obj);
    }
}

// Typed from 00a906e0
pub fn screen_polygon_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (a, b) = (this.addr(), other.addr());
    if !typed_call!(super::FAMILY, 0x00a5_d470, object::is_equal(e, this, other)) {
        return false;
    }
    let count = e.mem.u16(a + FIELD_POLYGON_VERTEX_COUNT);
    if count != e.mem.u16(b + FIELD_POLYGON_VERTEX_COUNT) {
        return false;
    }
    let count = u32::from(count);
    let (theirs, mine) = (
        e.mem.u32(b + FIELD_POLYGON_VERTICES),
        e.mem.u32(a + FIELD_POLYGON_VERTICES),
    );
    let verts_eq = (0..count)
        .all(|v| (0..3).all(|f| same_float(e, mine + 0x0c * v + 4 * f, theirs + 0x0c * v + 4 * f)));
    if !verts_eq {
        return false;
    }
    let (mine, theirs) = (
        e.mem.u32(a + FIELD_POLYGON_TEXTURE),
        e.mem.u32(b + FIELD_POLYGON_TEXTURE),
    );
    if !same_optional_floats(e, mine, theirs, count, 2) {
        return false;
    }
    let (mine, theirs) = (
        e.mem.u32(a + FIELD_POLYGON_COLORS),
        e.mem.u32(b + FIELD_POLYGON_COLORS),
    );
    if !same_optional_floats(e, mine, theirs, count, 4) {
        return false;
    }
    let (theirs, mine) = (
        e.mem.u32(b + FIELD_POLYGON_PROPERTIES),
        e.mem.u32(a + FIELD_POLYGON_PROPERTIES),
    );
    (0..7).all(|i| e.mem.u32(mine + 4 * i) == e.mem.u32(theirs + 4 * i))
}

// Typed from 00a908b0
pub fn polygon_array_set_at(e: &mut Engine, this: Ptr, index: u32, value: Ptr) {
    object_array_set_at(
        e,
        this.addr(),
        index,
        value,
        POLYGON_NULL,
        POLYGON_NULL_GUARD,
        POLYGON_NULL_DESTRUCT,
    );
}

// Typed from 00a90980
pub fn texture_array_set_at(e: &mut Engine, this: Ptr, index: u32, value: Ptr) {
    object_array_set_at(
        e,
        this.addr(),
        index,
        value,
        TEXTURE_NULL,
        TEXTURE_NULL_GUARD,
        TEXTURE_NULL_DESTRUCT,
    );
}

// Typed from 00a90a50
pub fn screen_geometry_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let data = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a7_b690,
        tri_shape_data::construct_default(e, this)
    );
    e.mem.set_u8(data + FIELD_PIXEL_ACCURATE, 0);
    e.mem.set_u8(data + 0x59, 0);
    e.mem.set_u32(data + 0x5c, 0);
    e.mem.set_u32(data, NI_SCREEN_GEOMETRY_DATA_VTABLE);
    e.mem.set_u16(data + 0x68, 4);
    e.mem.set_u32(data + FIELD_ELEMENTS, ELEMENT_ARRAY_VTABLE);
    e.mem.set_u16(data + 0x6e, 4);
    e.mem.set_u16(data + 0x6a, 0);
    e.mem.set_u16(data + 0x6c, 0);
    let block = ni_alloc(e, 0x10);
    e.mem.set_u32(data + 0x64, block);
    e.mem
        .set_u32(data + FIELD_ELEMENTS, ELEMENT_PRIMITIVE_ARRAY_VTABLE);
    this
}

// Typed from 00a90ab0
pub fn screen_geometry_data_get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_SCREEN_GEOMETRY_DATA_RTTI)
}

// Typed from 00a90ac0
pub fn element_pool_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let inner = e.mem.u32(base + 0x0c);
    e.mem.set_u32(base + 8, 0);
    if inner != 0 {
        let first = e.mem.u32(inner);
        if first != 0 {
            let header = first.wrapping_sub(4);
            if e.mem.u32(header) == 0 {
                memory_deallocate(e, header);
            } else {
                e.vcall(first, 0, &args![3u32]);
            }
        }
        let third = e.mem.u32(inner + 8);
        if third != 0 {
            typed_call!(
                crate::shader::FAMILY,
                0x00e7_f900,
                crate::shader::d3d_pass::chain_node_scalar_deleting_destructor(
                    e,
                    Ptr::new(third),
                    1,
                )
            );
        }
        memory_deallocate(e, inner);
    }
    let storage = e.mem.u32(base);
    ni_free(e, storage);
}

// Typed from 00a90b20
pub fn screen_geometry_data_create_object(e: &mut Engine) -> Ptr {
    let obj = ni_new(e, NI_SCREEN_GEOMETRY_DATA_SIZE);
    if obj == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        super::FAMILY,
        0x00a9_0a50,
        screen_geometry_data_construct(e, Ptr::new(obj))
    )
}

// Typed from 00a90b40
pub fn screen_geometry_data_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let data = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a7_bbe0,
        tri_shape_data::save_binary(e, this, stream)
    );
    e.with_stack(0x10, |e, frame| {
        let (component, byte, count, vertices) = (
            frame.addr(),
            frame.addr() + 4,
            frame.addr() + 8,
            frame.addr() + 0x0c,
        );
        let accurate = e.mem.u8(data + FIELD_PIXEL_ACCURATE);
        e.mem.set_u8(byte, accurate);
        stream_io_one(e, stream, true, byte, 1, component, 1);
        let elements = u32::from(e.mem.u16(data + 0x6a));
        e.mem.set_u32(count, elements);
        stream_io_one(e, stream, true, count, 4, component, 4);
        for index in 0..elements {
            let base = e.mem.u32(data + 0x64);
            let element = e.mem.u32(base.wrapping_add(4 * index));
            let vertex_count = if element != 0 {
                u32::from(e.mem.u16(element + 4))
            } else {
                0
            };
            e.mem.set_u32(vertices, vertex_count);
            stream_io_one(e, stream, true, vertices, 2, component, 2);
            let vc16 = low_u16(vertex_count);
            if vc16 == 0 {
                continue;
            }
            let coords = e.mem.u32(element + 0x10);
            let sets = u32::from(e.mem.u16(element + 6));
            let colors = e.mem.u32(element + 0x0c);
            let points = e.mem.u32(element + 8);
            e.mem.set_u8(byte, u8::from(points != 0));
            stream_io_one(e, stream, true, byte, 1, component, 1);
            if e.mem.u8(byte) != 0 {
                for v in 0..u32::from(vc16) {
                    typed_call!(
                        super::FAMILY,
                        0x00a6_8ce0,
                        misc::save_point2_binary(e, Ptr::new(points + 8 * v), stream.addr())
                    );
                }
            }
            e.mem.set_u8(byte, u8::from(colors != 0));
            stream_io_one(e, stream, true, byte, 1, component, 1);
            if e.mem.u8(byte) != 0 {
                for v in 0..u32::from(vc16) {
                    typed_call!(
                        super::FAMILY,
                        0x00a6_98a0,
                        color::color_a_save_binary(e, Ptr::new(colors + 0x10 * v), stream)
                    );
                }
            }
            e.mem.set_u32(byte, sets);
            stream_io_one(e, stream, true, byte, 2, component, 2);
            let sets_low = low_u16(e.mem.u32(byte));
            if sets_low != 0 {
                let total = u32::from(sets_low).wrapping_mul(u32::from(vc16));
                for c in 0..total {
                    typed_call!(
                        super::FAMILY,
                        0x00a6_8ce0,
                        misc::save_point2_binary(e, Ptr::new(coords + 8 * c), stream.addr())
                    );
                }
            }
        }
    });
}

// Typed from 00a90d70
pub fn screen_polygon_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let polygon = this.addr();
    let s = stream.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_d610,
        object::load_binary(e, this, stream)
    );
    e.with_stack(0x0c, |e, frame| {
        let (component, texture_flag, color_flag) =
            (frame.addr(), frame.addr() + 4, frame.addr() + 8);
        stream_io_one(
            e,
            stream,
            false,
            polygon + FIELD_POLYGON_VERTEX_COUNT,
            2,
            component,
            2,
        );
        let count = |e: &Engine| u32::from(e.mem.u16(polygon + FIELD_POLYGON_VERTEX_COUNT));
        let block = memory_allocate(e, block_bytes(count(e), 0x0c));
        e.mem.set_u32(polygon + FIELD_POLYGON_VERTICES, block);
        let mut index = 0u32;
        while index < count(e) {
            let base = e.mem.u32(polygon + FIELD_POLYGON_VERTICES);
            typed_call!(
                super::FAMILY,
                0x00a5_9be0,
                color::color_load_binary(e, Ptr::new(base + 0x0c * index), stream)
            );
            index += 1;
        }
        if e.mem.u32(s + STREAM_FILE_VERSION) < VERSION_4010000 {
            stream_io_one(
                e,
                stream,
                false,
                polygon + FIELD_POLYGON_TEXTURE,
                4,
                component,
                4,
            );
            let present = e.mem.u32(polygon + FIELD_POLYGON_TEXTURE) != 0;
            e.mem.set_u8(texture_flag, u8::from(present));
        } else {
            stream_io_one(e, stream, false, texture_flag, 1, component, 1);
        }
        if e.mem.u8(texture_flag) != 0 {
            let block = memory_allocate(e, block_bytes(count(e), 8));
            e.mem.set_u32(polygon + FIELD_POLYGON_TEXTURE, block);
            let mut index = 0u32;
            while index < count(e) {
                let base = e.mem.u32(polygon + FIELD_POLYGON_TEXTURE);
                typed_call!(
                    super::FAMILY,
                    0x00a6_8c80,
                    misc::load_point2_binary(e, Ptr::new(base + 8 * index), s)
                );
                index += 1;
            }
        }
        if e.mem.u32(s + STREAM_FILE_VERSION) < VERSION_4010000 {
            stream_io_one(
                e,
                stream,
                false,
                polygon + FIELD_POLYGON_COLORS,
                4,
                component,
                4,
            );
            let present = e.mem.u32(polygon + FIELD_POLYGON_COLORS) != 0;
            e.mem.set_u8(color_flag, u8::from(present));
        } else {
            stream_io_one(e, stream, false, color_flag, 1, component, 1);
        }
        if e.mem.u8(color_flag) != 0 {
            let entries = count(e);
            let block = memory_allocate(e, block_bytes(entries, 0x10));
            if block != 0 {
                let mut remaining = i32::from_ne_bytes(entries.to_ne_bytes()).wrapping_sub(1);
                let mut at = block;
                while remaining >= 0 {
                    for word in 0..4u32 {
                        e.mem.set_u32(at + 4 * word, 0);
                    }
                    at = at.wrapping_add(0x10);
                    remaining = remaining.wrapping_sub(1);
                }
            }
            e.mem.set_u32(polygon + FIELD_POLYGON_COLORS, block);
            let mut index = 0u32;
            while index < count(e) {
                let base = e.mem.u32(polygon + FIELD_POLYGON_COLORS);
                typed_call!(
                    super::FAMILY,
                    0x00a6_9800,
                    color::color_a_load_binary(e, Ptr::new(base + 0x10 * index), stream)
                );
                index += 1;
            }
        }
    });
    typed_call!(
        super::FAMILY,
        0x00a6_4670,
        super::stream::read_multiple_link_ids(e, stream.cast())
    );
}

// Typed from 00a90f70
pub fn screen_polygon_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let polygon = this.addr();
    let s = stream.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, s)
    );
    e.with_stack(0x0c, |e, frame| {
        let (component, byte, properties) = (frame.addr(), frame.addr() + 4, frame.addr() + 8);
        stream_io_one(
            e,
            stream,
            true,
            polygon + FIELD_POLYGON_VERTEX_COUNT,
            2,
            component,
            2,
        );
        let count = |e: &Engine| u32::from(e.mem.u16(polygon + FIELD_POLYGON_VERTEX_COUNT));
        let mut index = 0u32;
        while index < count(e) {
            let base = e.mem.u32(polygon + FIELD_POLYGON_VERTICES);
            typed_call!(
                super::FAMILY,
                0x00a6_9780,
                color::color_save_binary(e, Ptr::new(base + 0x0c * index), stream)
            );
            index += 1;
        }
        let has_tex = e.mem.u32(polygon + FIELD_POLYGON_TEXTURE) != 0;
        e.mem.set_u8(byte, u8::from(has_tex));
        stream_io_one(e, stream, true, byte, 1, component, 1);
        if e.mem.u8(byte) != 0 {
            let mut index = 0u32;
            while index < count(e) {
                let base = e.mem.u32(polygon + FIELD_POLYGON_TEXTURE);
                typed_call!(
                    super::FAMILY,
                    0x00a6_8ce0,
                    misc::save_point2_binary(e, Ptr::new(base + 8 * index), s)
                );
                index += 1;
            }
        }
        let has_col = e.mem.u32(polygon + FIELD_POLYGON_COLORS) != 0;
        e.mem.set_u8(byte, u8::from(has_col));
        stream_io_one(e, stream, true, byte, 1, component, 1);
        if e.mem.u8(byte) != 0 {
            let mut index = 0u32;
            while index < count(e) {
                let base = e.mem.u32(polygon + FIELD_POLYGON_COLORS);
                typed_call!(
                    super::FAMILY,
                    0x00a6_98a0,
                    color::color_a_save_binary(e, Ptr::new(base + 0x10 * index), stream)
                );
                index += 1;
            }
        }
        e.mem.set_u32(properties, 7);
        stream_io_one(e, stream, true, properties, 4, component, 4);
        let mut index = 0u32;
        while index < e.mem.u32(properties) {
            let state = e.mem.u32(polygon + FIELD_POLYGON_PROPERTIES);
            let prop = e.mem.u32(state.wrapping_add(4 * index));
            e.vcall(s, SLOT_SAVE_LINK_ID, &args![prop]);
            index = (index + 1) & 0xffff;
        }
    });
}

// Typed from 00a910f0
pub fn texture_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    pointer_array_scalar_dtor(e, this, flags, TEXTURE_ARRAY_VTABLE)
}

// Typed from 00a91120
pub fn element_pool_grow(e: &mut Engine, this: Ptr, count: u32) {
    let pool = this.addr();
    let header = memory_allocate(e, POOL_CHUNK_HEADER_SIZE);
    if header != 0 {
        e.mem.set_u32(header + 4, count);
        e.mem.set_u32(header + 8, 0);
        let block = if count > 0 {
            typed_call!(
                super::FAMILY,
                0x00a9_0290,
                screen_element_array_new(e, count)
            )
            .addr()
        } else {
            0
        };
        e.mem.set_u32(header, block);
    }
    for index in 0..count {
        let element = if index < e.mem.u32(header + 4) {
            e.mem
                .u32(header)
                .wrapping_add(index.wrapping_mul(ELEMENT_SIZE))
        } else {
            0
        };
        let capacity = e.mem.u32(pool + 4);
        if e.mem.u32(pool + 8) == capacity {
            let grown = if capacity > 0 {
                capacity.wrapping_add(capacity)
            } else {
                1
            };
            engine_core::typed_call!(
                crate::misc_arrays::FAMILY,
                0x00a3_11e0,
                crate::misc_arrays::arrays::resize_word_set(e, pool, grown)
            );
        }
        let used = e.mem.u32(pool + 8);
        let free = e.mem.u32(pool);
        e.mem
            .set_u32(free.wrapping_add(used.wrapping_mul(4)), element);
        let used = e.mem.u32(pool + 8).wrapping_add(1);
        e.mem.set_u32(pool + 8, used);
    }
    let chunks = e.mem.u32(pool + 0x0c);
    e.mem.set_u32(header.wrapping_add(8), chunks);
    e.mem.set_u32(pool + 0x0c, header);
}

// Typed from 00a911d0
pub fn screen_geometry_data_destruct(e: &mut Engine, this: Ptr) {
    let data = this.addr();
    e.mem.set_u32(data, NI_SCREEN_GEOMETRY_DATA_VTABLE);
    e.with_stack(4, |e, local| {
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(data + 0x6a)) {
            let size = u32::from(e.mem.u16(data + 0x6a));
            let base = e.mem.u32(data + 0x64);
            let element = e.mem.u32(base.wrapping_add(4 * index));
            if index >= size {
                e.mem.set_u16(data + 0x6a, low_u16(index.wrapping_add(1)));
            } else if e.mem.u32(base.wrapping_add(4 * index)) != 0 {
                let count = e.mem.u16(data + 0x6c);
                e.mem.set_u16(data + 0x6c, count.wrapping_add(0xffff));
            }
            let base = e.mem.u32(data + 0x64);
            e.mem.set_u32(base.wrapping_add(4 * index), 0);
            if element != 0 {
                for field in [8u32, 0x0c, 0x10] {
                    let block = e.mem.u32(element + field);
                    memory_deallocate(e, block);
                }
                let pool = e.mem.u32(SCREEN_SPACE_POOL_SLOT);
                e.mem.set_u32(local.addr(), element);
                typed_call!(
                    crate::animation::FAMILY,
                    0x00e7_ec00,
                    crate::animation::sequence_update::add_unique(e, Ptr::new(pool), local)
                );
            }
            index += 1;
        }
    });
    typed_call!(
        super::FAMILY,
        0x00a9_0180,
        element_array_set_size(e, Ptr::new(data + FIELD_ELEMENTS), 0)
    );
    let block = e.mem.u32(data + FIELD_ELEMENTS + 4);
    e.mem.set_u32(data + FIELD_ELEMENTS, ELEMENT_ARRAY_VTABLE);
    ni_free(e, block);
    typed_call!(
        super::FAMILY,
        0x00a7_b8c0,
        tri_shape_data::destruct(e, this)
    );
}

// Typed from 00a91290
pub fn sdm_init(e: &mut Engine) {
    let block = memory_allocate(e, POOL_SIZE);
    if block == 0 {
        e.mem.set_u32(SCREEN_SPACE_POOL_SLOT, 0);
        return;
    }
    for offset in [0u32, 4, 8, 0x0c] {
        e.mem.set_u32(block + offset, 0);
    }
    e.mem.set_u32(block + 0x10, 8);
    e.mem.set_u32(block + 0x14, 8);
    e.mem.set_u32(SCREEN_SPACE_POOL_SLOT, block);
}

// Typed from 00a912d0
pub fn screen_geometry_data_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let data = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a6_88b0,
        geometry_data::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let name = e.mem.u32(NI_SCREEN_GEOMETRY_DATA_RTTI);
        let text = viewer_class_name(e, Ptr::new(name));
        append_slot_viewer_text(e, strings, slot.addr(), text);
        let accurate = u32::from(e.mem.u8(data + FIELD_PIXEL_ACCURATE));
        let text = typed_call!(
            super::FAMILY,
            0x00a7_d370,
            viewer_strings::bool_value(e, Ptr::new(LABEL_PIXEL_ACCURATE), crate::word_as(accurate));
            words LABEL_PIXEL_ACCURATE, accurate
        )
        .addr();
        append_slot_viewer_text(e, strings, slot.addr(), text);
        let count = u32::from(e.mem.u16(data + 0x6c));
        let text = viewer_u32(e, LABEL_NUM_ELEMENTS, count);
        append_slot_viewer_text(e, strings, slot.addr(), text);
    });
}

// Typed from 00a913a0
pub fn screen_geometry_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_4690,
        tri_shape::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let name = e.mem.u32(NI_SCREEN_GEOMETRY_RTTI);
        let text = viewer_class_name(e, Ptr::new(name));
        append_slot_viewer_text(e, strings, slot.addr(), text);
    });
}

// Typed from 00a913f0
pub fn screen_polygon_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let polygon = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_d6e0,
        object::get_viewer_strings(e, this, strings.cast())
    );
    e.with_stack(4, |e, slot| {
        let name = e.mem.u32(NI_SCREEN_POLYGON_RTTI);
        let text = viewer_class_name(e, Ptr::new(name));
        append_slot_viewer_text(e, strings, slot.addr(), text);
        let count = e.mem.u16(polygon + FIELD_POLYGON_VERTEX_COUNT);
        let text = viewer_u16(e, LABEL_VERTICES, count);
        append_slot_viewer_text(e, strings, slot.addr(), text);
        for (label, field) in [
            (LABEL_VERTEX, FIELD_POLYGON_VERTICES),
            (LABEL_TEXTURE, FIELD_POLYGON_TEXTURE),
            (LABEL_COLOR, FIELD_POLYGON_COLORS),
        ] {
            let value = e.mem.u32(polygon + field);
            let text = viewer_ptr(e, label, value);
            append_slot_viewer_text(e, strings, slot.addr(), text);
        }
    });
    for offset in (0..0x1cu32).step_by(4) {
        let state = e.mem.u32(polygon + FIELD_POLYGON_PROPERTIES);
        let prop = e.mem.u32(state.wrapping_add(offset));
        let rtti = e.vcall(prop, SLOT_GET_RTTI, &args![]).u32();
        let label = e.mem.u32(rtti);
        let text = viewer_ptr(e, label, prop);
        store_viewer_string_inline(e, strings.addr(), text);
    }
}

// Typed from 00a915d0
pub fn screen_space_camera_destruct(e: &mut Engine, this: Ptr) {
    let cam = this.addr();
    e.mem.set_u32(cam, NI_SCREEN_SPACE_CAMERA_VTABLE);
    e.with_stack(4, |e, null| {
        let polygons = cam + FIELD_CAMERA_POLYGONS;
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(polygons + 0x0a)) {
            typed_call!(
                super::FAMILY,
                0x00a9_08b0,
                polygon_array_set_at(e, Ptr::new(polygons), index, null)
            );
            index += 1;
        }
        typed_call!(
            crate::animation::FAMILY,
            0x00a2_e620,
            crate::animation::controller_manager::sequence_array_remove_all(e, Ptr::new(polygons))
        );
        let textures = cam + FIELD_CAMERA_TEXTURES;
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(textures + 0x0a)) {
            typed_call!(
                super::FAMILY,
                0x00a9_0980,
                texture_array_set_at(e, Ptr::new(textures), index, null)
            );
            index += 1;
        }
        typed_call!(
            crate::animation::FAMILY,
            0x00a2_e620,
            crate::animation::controller_manager::sequence_array_remove_all(e, Ptr::new(textures))
        );
    });
    let textures = cam + FIELD_CAMERA_TEXTURES;
    let block = e.mem.u32(textures + 4);
    e.mem.set_u32(textures, TEXTURE_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a4_7600,
        crate::animation::sequence_native::controllers_delete_storage(e, crate::word_as(block))
    );
    let polygons = cam + FIELD_CAMERA_POLYGONS;
    let block = e.mem.u32(polygons + 4);
    e.mem.set_u32(polygons, POLYGON_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a4_7600,
        crate::animation::sequence_native::controllers_delete_storage(e, crate::word_as(block))
    );
    typed_call!(
        crate::geometry::FAMILY,
        0x00a6_fae0,
        crate::geometry::nimain_objects::av_object_construct(e, this)
    );
}

// Typed from 00a91690
pub fn screen_space_camera_get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_SCREEN_SPACE_CAMERA_RTTI)
}

// Typed from 00a916a0
pub fn screen_space_camera_copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_0f60,
        camera::copy_members(e, this, clone, cloning.addr())
    );
    e.with_stack(4, |e, temporary| {
        copy_pointer_array(
            e,
            this.addr(),
            clone.addr(),
            cloning,
            FIELD_CAMERA_POLYGONS,
            false,
            temporary,
        );
        copy_pointer_array(
            e,
            this.addr(),
            clone.addr(),
            cloning,
            FIELD_CAMERA_TEXTURES,
            true,
            temporary,
        );
    });
}

// Typed from 00a91890
pub fn screen_space_camera_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_1920,
        camera::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let name = e.mem.u32(NI_SCREEN_SPACE_CAMERA_RTTI);
        let text = viewer_class_name(e, Ptr::new(name));
        append_slot_viewer_text(e, strings, slot.addr(), text);
    });
}

// Typed from 00a918e0
pub fn polygon_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    pointer_array_scalar_dtor(e, this, flags, POLYGON_ARRAY_VTABLE)
}

// Typed from 00a91910
pub fn screen_geometry_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a9_11d0,
        screen_geometry_data_destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_SCREEN_GEOMETRY_DATA_SIZE);
    }
    this
}

// Typed from 00a91930
pub fn sdm_shutdown(e: &mut Engine) {
    let obj = e.mem.u32(SCREEN_SPACE_POOL_SLOT);
    if obj != 0 {
        typed_call!(
            super::FAMILY,
            0x00a9_0ac0,
            element_pool_destruct(e, Ptr::new(obj))
        );
        memory_deallocate(e, obj);
    }
}

// Typed from 00a91950
pub fn screen_geometry_data_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let data = this.addr();
    let s = stream.addr();
    let old_format = |e: &Engine| e.mem.u32(s + STREAM_FILE_VERSION) < VERSION_A00010F;
    if old_format(e) {
        typed_call!(
            crate::geometry::FAMILY,
            0x00a6_7ea0,
            crate::geometry::lifecycle::load_binary(e, this, stream)
        );
    } else {
        typed_call!(
            super::FAMILY,
            0x00a7_b940,
            tri_shape_data::load_binary(e, this, stream)
        );
    }
    e.with_stack(0x20, |e, frame| {
        let f = frame.addr();
        let (component, byte, word, count) = (f, f + 4, f + 8, f + 0x0c);
        let (vertices, sets, element_slot) = (f + 0x10, f + 0x14, f + 0x18);
        stream_io_one(e, stream, false, byte, 1, component, 1);
        let accurate = e.mem.u8(byte) != 0;
        e.mem
            .set_u8(data + FIELD_PIXEL_ACCURATE, u8::from(accurate));
        if old_format(e) {
            stream_io_one(e, stream, false, word, 2, component, 2);
            let vc = e.mem.u16(word);
            e.mem.set_u16(data + 8, vc);
            stream_io_one(e, stream, false, data + 0x40, 2, component, 2);
        }
        if old_format(e) {
            stream_io_one(e, stream, false, word, 2, component, 2);
            let length = e.mem.u16(word);
            e.mem.set_u32(data + 0x44, u32::from(length));
            if length > 0 {
                let list = ni_alloc(e, u32::from(length) * 2);
                let bytes = u32::from(e.mem.u16(word)) * 2;
                e.mem.set_u32(data + 0x48, list);
                stream_io_one(e, stream, false, list, bytes, component, 2);
            }
        }
        e.mem.set_u32(count, 0);
        stream_io_one(e, stream, false, count, 4, component, 4);
        let elements = e.mem.u32(count);
        if elements == 0 {
            return;
        }
        let array = data + FIELD_ELEMENTS;
        typed_call!(
            super::FAMILY,
            0x00a9_0180,
            element_array_set_size(e, Ptr::new(array), elements)
        );
        for index in 0..elements {
            e.mem.set_u32(vertices, 0);
            stream_io_one(e, stream, false, vertices, 2, component, 2);
            let vc = u32::from(e.mem.u16(vertices));
            if vc == 0 {
                continue;
            }
            e.mem.set_u32(sets, 0);
            let mut points = 0u32;
            let mut colors = 0u32;
            stream_io_one(e, stream, false, byte, 1, component, 1);
            if e.mem.u8(byte) != 0 {
                points = memory_allocate(e, block_bytes(vc, 8));
                stream_io_one(e, stream, false, points, vc.wrapping_mul(8), component, 8);
            }
            stream_io_one(e, stream, false, byte, 1, component, 1);
            if e.mem.u8(byte) != 0 {
                let block = memory_allocate(e, block_bytes(vc, 0x10));
                if block != 0 {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_1050,
                        crate::dispatch::math::construct_array(
                            e,
                            block,
                            0x10,
                            i32::from_ne_bytes(vc.to_ne_bytes()),
                            COLOR_CONSTRUCT_ADDR
                        )
                    );
                }
                colors = block;
                stream_io_one(e, stream, false, colors, vc << 4, component, 0x10);
            }
            stream_io_one(e, stream, false, sets, 2, component, 2);
            let set_count = low_u16(e.mem.u32(sets));
            let mut coords = 0u32;
            if set_count != 0 {
                let total = u32::from(set_count).wrapping_mul(vc);
                coords = memory_allocate(e, block_bytes(total, 8));
                stream_io_one(
                    e,
                    stream,
                    false,
                    coords,
                    total.wrapping_mul(8),
                    component,
                    8,
                );
            }
            let pool = e.mem.u32(SCREEN_SPACE_POOL_SLOT);
            if e.mem.u32(pool + 8) == 0 {
                let chunk = e.mem.u32(pool + 0x10);
                typed_call!(
                    super::FAMILY,
                    0x00a9_1120,
                    element_pool_grow(e, Ptr::new(pool), chunk)
                );
                let doubled = e.mem.u32(pool + 0x10).wrapping_add(e.mem.u32(pool + 0x10));
                e.mem.set_u32(pool + 0x10, doubled);
            }
            let free = e.mem.u32(pool);
            let element = e.mem.u32(free);
            let used = e.mem.u32(pool + 8).wrapping_sub(1);
            e.mem.set_u32(pool + 8, used);
            let last = e.mem.u32(free.wrapping_add(used.wrapping_mul(4)));
            e.mem.set_u32(free, last);
            let old = e.mem.u32(element + 8);
            e.mem.set_u32(element_slot, element);
            memory_deallocate(e, old);
            e.mem.set_u16(element + 4, low_u16(vc));
            e.mem.set_u32(element + 8, points);
            let old = e.mem.u32(element + 0x0c);
            memory_deallocate(e, old);
            e.mem.set_u32(element + 0x0c, colors);
            let old = e.mem.u32(element + 0x10);
            memory_deallocate(e, old);
            e.mem.set_u32(element + 0x10, coords);
            e.mem.set_u16(element + 6, set_count);
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3aa0,
                crate::scene::frame::texture_array_set_at(
                    e,
                    Ptr::new(array),
                    index,
                    Ptr::new(element_slot)
                )
            );
        }
    });
}

// Typed from 00a91d80
pub fn screen_space_camera_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let cam = this.addr();
    typed_call!(
        crate::culling::FAMILY,
        0x00a7_12f0,
        crate::culling::camera::camera_new(e, this)
    );
    e.mem.set_u32(cam, NI_SCREEN_SPACE_CAMERA_VTABLE);
    for (array, base_vtable, vtable) in [
        (
            FIELD_CAMERA_POLYGONS,
            POLYGON_ARRAY_VTABLE,
            POLYGON_OBJECT_ARRAY_VTABLE,
        ),
        (
            FIELD_CAMERA_TEXTURES,
            TEXTURE_ARRAY_VTABLE,
            TEXTURE_OBJECT_ARRAY_VTABLE,
        ),
    ] {
        let at = cam + array;
        e.mem.set_u16(at + 8, 5);
        e.mem.set_u32(at, base_vtable);
        e.mem.set_u16(at + 0x0e, 5);
        e.mem.set_u16(at + 0x0a, 0);
        e.mem.set_u16(at + 0x0c, 0);
        let block = typed_call!(
            crate::particles::FAMILY,
            0x00c1_d790,
            crate::particles::mesh_emitter_ops::alloc_ref_array_elements(e, 5)
        )
        .addr();
        e.mem.set_u32(at + 4, block);
        e.mem.set_u32(at, vtable);
    }
    e.with_stack(0x0c, |e, update| {
        e.mem.set_u32(update.addr(), 0);
        e.mem.set_u8(cam + 0xf4, 1);
        for flag in 4..9u32 {
            e.mem.set_u8(update.addr() + flag, 0);
        }
        typed_call!(
            crate::culling::FAMILY,
            0x00a7_11b0,
            crate::culling::camera::update_world_data(e, this, update.addr())
        );
    });
    typed_call!(
        crate::culling::FAMILY,
        0x00a7_0b40,
        crate::culling::camera::update_world_bound(e, this)
    );
    this
}

// Typed from 00a91e60
pub fn screen_space_camera_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a9_15d0,
        screen_space_camera_destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_SCREEN_SPACE_CAMERA_SIZE);
    }
    this
}

// Typed from 00a91e90
pub fn screen_space_camera_create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = ni_new(e, NI_SCREEN_SPACE_CAMERA_SIZE);
    let clone = if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00a9_1d80,
            screen_space_camera_construct(e, Ptr::new(block))
        )
    } else {
        Ptr::NULL
    };
    typed_call!(
        super::FAMILY,
        0x00a9_16a0,
        screen_space_camera_copy_members(e, this, clone, cloning)
    );
    clone
}

// Typed from 00a91ee0
pub fn screen_space_camera_create_object(e: &mut Engine) -> Ptr {
    let obj = ni_new(e, NI_SCREEN_SPACE_CAMERA_SIZE);
    if obj == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        super::FAMILY,
        0x00a9_1d80,
        screen_space_camera_construct(e, Ptr::new(obj))
    )
}

// Typed from 00a91f00
pub fn screen_space_camera_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    let cam = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a7_11d0,
        camera::link_object(e, this, stream)
    );
    for (offset, is_texture) in [
        (FIELD_CAMERA_POLYGONS, false),
        (FIELD_CAMERA_TEXTURES, true),
    ] {
        let array = cam + offset;
        let count = u32::from(e.mem.u16(array + 0x0a));
        for index in 0..count {
            let size = u32::from(e.mem.u16(array + 0x0a));
            let capacity = u32::from(e.mem.u16(array + 8));
            let entry = e.mem.u32(array + 4).wrapping_add(4 * index);
            if size >= capacity {
                let grow = u32::from(e.mem.u16(array + 0x0e));
                typed_call!(
                    crate::animation::FAMILY,
                    0x00a4_7770,
                    crate::animation::controller_manager::sequence_array_set_size(
                        e,
                        Ptr::new(array),
                        grow + size
                    )
                );
            }
            call_array_set_at(e, is_texture, Ptr::new(array), size, Ptr::new(entry));
        }
        typed_call!(
            crate::animation::FAMILY,
            0x00a2_e620,
            crate::animation::controller_manager::sequence_array_remove_all(e, Ptr::new(array))
        );
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_77d0, screen_geometry_load_binary(Ptr, Ptr)),
        entry!(0x00a8_77e0, screen_geometry_save_binary(Ptr, Ptr)),
        entry!(0x00a8_ff70, screen_geometry_get_rtti() -> Ptr),
        entry!(0x00a8_ff80, screen_geometry_create_object() -> Ptr),
        entry!(0x00a8_ffb0, screen_polygon_get_rtti() -> Ptr),
        entry!(0x00a8_ffc0, screen_polygon_create_object() -> Ptr),
        entry!(0x00a9_0000, screen_space_camera_load_binary(Ptr, Ptr)),
        entry!(0x00a9_0020, screen_space_camera_save_binary(Ptr, Ptr)),
        entry!(0x00a9_0030, screen_space_camera_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_0040, screen_geometry_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_0070, screen_geometry_create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_00c0, screen_polygon_register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a9_0100, screen_space_camera_process_clone(Ptr, Ptr)),
        entry!(0x00a9_0180, element_array_set_size(Ptr, u32)),
        entry!(0x00a9_0260, element_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_0290, screen_element_array_new(u32) -> Ptr),
        entry!(0x00a9_02e0, screen_element_vector_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_03a0, screen_geometry_data_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_0560, screen_polygon_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_05c0, screen_polygon_create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_0640, screen_polygon_link_object(Ptr, Ptr)),
        entry!(0x00a9_06e0, screen_polygon_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_08b0, polygon_array_set_at(Ptr, u32, Ptr)),
        entry!(0x00a9_0980, texture_array_set_at(Ptr, u32, Ptr)),
        entry!(0x00a9_0a50, screen_geometry_data_construct(Ptr) -> Ptr),
        entry!(0x00a9_0ab0, screen_geometry_data_get_rtti() -> Ptr),
        entry!(0x00a9_0ac0, element_pool_destruct(Ptr)),
        entry!(0x00a9_0b20, screen_geometry_data_create_object() -> Ptr),
        entry!(0x00a9_0b40, screen_geometry_data_save_binary(Ptr, Ptr)),
        entry!(0x00a9_0d70, screen_polygon_load_binary(Ptr, Ptr)),
        entry!(0x00a9_0f70, screen_polygon_save_binary(Ptr, Ptr)),
        entry!(0x00a9_10f0, texture_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_1120, element_pool_grow(Ptr, u32)),
        entry!(0x00a9_11d0, screen_geometry_data_destruct(Ptr)),
        entry!(0x00a9_1290, sdm_init()),
        entry!(
            0x00a9_12d0,
            screen_geometry_data_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00a9_13a0, screen_geometry_get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a9_13f0, screen_polygon_get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a9_15d0, screen_space_camera_destruct(Ptr)),
        entry!(0x00a9_1690, screen_space_camera_get_rtti() -> Ptr),
        entry!(0x00a9_16a0, screen_space_camera_copy_members(Ptr, Ptr, Ptr)),
        entry!(
            0x00a9_1890,
            screen_space_camera_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00a9_18e0, polygon_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_1910, screen_geometry_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_1930, sdm_shutdown()),
        entry!(0x00a9_1950, screen_geometry_data_load_binary(Ptr, Ptr)),
        entry!(0x00a9_1d80, screen_space_camera_construct(Ptr) -> Ptr),
        entry!(0x00a9_1e60, screen_space_camera_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_1e90, screen_space_camera_create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_1ee0, screen_space_camera_create_object() -> Ptr),
        entry!(0x00a9_1f00, screen_space_camera_link_object(Ptr, Ptr)),
    ]
}
