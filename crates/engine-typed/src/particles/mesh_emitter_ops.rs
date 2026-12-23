//! `NiPSysMeshEmitter` lifecycle, geometry/skinned-data arrays, streaming, viewer strings and
//! skinned vertex/face/edge emission (`gamebryo-045`: 27 functions).

use super::shared::{
    copy_global_point3, copy_words, push_viewer_class_name, push_viewer_string,
    same_optional_object, stream_read, stream_write,
};
use super::{bound_update, emitter_base, mesh_emitter, modifier_base, objects, FAMILY};
use crate::nimain::helpers::{
    add_ref, assign_ref_counted, low_u16, ni_new, ni_sized_delete, release_and_clear, release_ref,
    store_viewer_string_inline, viewer_f32_bits, viewer_str, INTERLOCKED_DECREMENT,
    INTERLOCKED_INCREMENT, NI_REF_OBJECT_VTABLE, REF_OBJECT_COUNT,
};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_fistp64_chop, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
    x87_sub, X87Ext,
};
use engine_core::{args, typed_call, Engine};

/// `NiPSysMeshEmitter` vtable, RTTI, object size, field offsets and embedded array vtables.
const RTTI: u32 = 0x0120_2500;
const MESH_EMITTER_VTABLE: u32 = 0x010b_d7fc;
const MESH_EMITTER_SIZE: u32 = 0x88;
const SKINNED_EMITTER_DATA_VTABLE: u32 = 0x010b_d68c;
const SKINNED_EMITTER_DATA_SIZE: u32 = 0x0c;
const ARRAY_BASE_VTABLE: u32 = 0x010b_d698;
const GEOMETRY_ARRAY_VTABLE: u32 = 0x010b_d6a8;
const SKINNED_ARRAY_VTABLE: u32 = 0x010b_d7f4;
const SKINNED_ARRAY_DESTROYED_VTABLE: u32 = 0x010b_d6a0;

const GEOM_ARRAY: u32 = 0x54;
const GEOM_ITEMS: u32 = 0x58;
const GEOM_MAX_SIZE: u32 = 0x5c;
const GEOM_SIZE: u32 = 0x5e;
const GEOM_EFFECTIVE: u32 = 0x60;
const GEOM_GROW_BY: u32 = 0x62;
const SKINNED_ARRAY: u32 = 0x64;
const SKINNED_ITEMS: u32 = 0x68;
const SKINNED_MAX_SIZE: u32 = 0x6c;
const SKINNED_SIZE: u32 = 0x6e;
const SKINNED_EFFECTIVE: u32 = 0x70;
const SKINNED_GROW_BY: u32 = 0x72;
const INIT_VELOCITY_TYPE: u32 = 0x74;
const EMISSION_TYPE: u32 = 0x78;
const EMIT_AXIS: u32 = 0x7c;

/// Memory manager, alloc/free seams and vector-array element constructors.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOC: u32 = 0x00aa_3e40;
const MEMORY_FREE: u32 = 0x00aa_4060;
const ELEMENT_CTOR_GEOM: u32 = 0x0066_94e0;
const ELEMENT_CTOR_REF: u32 = 0x00b5_4620;

/// Function-local static default `NiPointer` guards/slots and `atexit` handlers for `SetAt`.
const GEOM_DEFAULT: u32 = 0x0120_24f0;
const GEOM_GUARD: u32 = 0x0120_24f4;
const GEOM_ATEXIT: u32 = 0x00fd_d3e0;
const SKINNED_DEFAULT: u32 = 0x0120_24f8;
const SKINNED_GUARD: u32 = 0x0120_24fc;
const SKINNED_ATEXIT: u32 = 0x00fd_d3b0;

const SLOT_SAVE_LINK_ID: u32 = 0x30;
const SLOT_TRIANGLE_BASED: u32 = 0x1c;

/// Global math & default-point addresses.
const DEFAULT_EMIT_AXIS: u32 = 0x011a_946c;
const ORIGIN: u32 = 0x011f_426c;
const RAND_DIVISOR: u32 = 0x0102_9790;
const THREE_FLOAT: u32 = 0x0101_7718;
const TWO_FLOAT: u32 = 0x0101_62c0;

/// Geometry / skin partition field offsets.
const GEOM_WORLD: u32 = 0x68;
const GEOM_MODEL_DATA: u32 = 0xb8;
const GEOM_SKIN_INSTANCE: u32 = 0xbc;
const DATA_NORMALS: u32 = 0x24;
const DATA_VERTICES: u32 = 0x20;
const DATA_CONSISTENCY: u32 = 0x38;
const SKIN_DATA_BONE_STRIDE: u32 = 0x4c;
const PARTITION_ENTRY_STRIDE: u32 = 0x2c;

/// Viewer string labels and enum names.
const LABEL_EMITTER_OBJECT: u32 = 0x010b_d7e0;
const LABEL_EMISSION_TYPE: u32 = 0x010b_d748;
const EMISSION_TYPE_NAMES: [u32; 5] = [
    0x010b_d7c8,
    0x010b_d7ac,
    0x010b_d790,
    0x010b_d774,
    0x010b_d758,
];
const LABEL_VELOCITY_TYPE: u32 = 0x010b_d6e8;
const VELOCITY_TYPE_NAMES: [u32; 3] = [0x010b_d6fc, 0x010b_d714, 0x010b_d72c];
const TEXT_UNKNOWN: u32 = 0x0109_d014;
const LABEL_AXIS: [u32; 3] = [0x010b_d6d4, 0x010b_d6c0, 0x010b_d6ac];

/// Allocates a vector-constructed array of `count` 4-byte `NiPointer` slots with a leading count.
fn alloc_ptr_array(e: &mut Engine, count: u32, element_ctor: u32) -> Ptr {
    let bytes = u32::try_from(u64::from(count) * 4).unwrap_or(u32::MAX);
    let total = bytes.saturating_add(4);
    let block = e.call(MEMORY_ALLOC, &args![MEMORY_MANAGER, total]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    e.mem.set_u32(block, count);
    let elements = block.wrapping_add(4);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            elements,
            4,
            i32::from_ne_bytes(count.to_ne_bytes()),
            element_ctor
        )
    );
    Ptr::new(elements)
}

fn set_at_ptr_array(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    value: Ptr,
    guard: u32,
    default: u32,
    exit_handler: u32,
) {
    if e.global::<u8>(guard) & 1 == 0 {
        let flags: u32 = e.global(guard);
        e.set_global(guard, flags | 1);
        e.set_global(default, 0u32);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_658f,
            crate::crt::runtime::atexit(e, Ptr::new(exit_handler))
        );
    }
    let a = this.addr();
    let size = u32::from(e.mem.u16(a.wrapping_add(0x0a)));
    let effective = e.mem.u16(a.wrapping_add(0x0c));
    if index >= size {
        e.mem
            .set_u16(a.wrapping_add(0x0a), low_u16(index.wrapping_add(1)));
        if e.mem.u32(value.addr()) != e.global::<u32>(default) {
            e.mem
                .set_u16(a.wrapping_add(0x0c), effective.wrapping_add(1));
        }
    } else {
        let null: u32 = e.global(default);
        let base = e.mem.u32(a.wrapping_add(4));
        let current = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
        if e.mem.u32(value.addr()) == null {
            if current != null {
                e.mem
                    .set_u16(a.wrapping_add(0x0c), effective.wrapping_sub(1));
            }
        } else if current == null {
            e.mem
                .set_u16(a.wrapping_add(0x0c), effective.wrapping_add(1));
        }
    }
    let base = e.mem.u32(a.wrapping_add(4));
    let slot = base.wrapping_add(index.wrapping_mul(4));
    let new = e.mem.u32(value.addr());
    assign_ref_counted(e, slot, new);
}

fn array_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32, vtable: u32) -> Ptr {
    let elements = e.mem.u32(this.addr().wrapping_add(4));
    e.mem.set_u32(this.addr(), vtable);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a4_7600,
        crate::animation::sequence_native::controllers_delete_storage(e, crate::word_as(elements))
    );
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![MEMORY_MANAGER, this]);
    }
    this
}

fn add_first_empty(e: &mut Engine, this: Ptr, value: Ptr, skinned: bool) -> u32 {
    let wanted = e.mem.u32(value.addr());
    if wanted == 0 {
        return 0xffff_ffff;
    }
    let a = this.addr();
    let size = e.mem.u16(a.wrapping_add(0x0a));
    let mut i: u32 = 0;
    if size > 0 {
        let base = e.mem.u32(a.wrapping_add(4));
        loop {
            let index = u32::from(low_u16(i));
            let slot = base.wrapping_add(index * 4);
            if e.mem.u32(slot) == 0 {
                let current = e.mem.u32(slot);
                if current != wanted {
                    if current != 0 {
                        release_ref(e, current);
                    }
                    let new = e.mem.u32(value.addr());
                    e.mem.set_u32(slot, new);
                    if new != 0 {
                        add_ref(e, new);
                    }
                }
                let effective = e.mem.u16(a.wrapping_add(0x0c));
                e.mem
                    .set_u16(a.wrapping_add(0x0c), effective.wrapping_add(1));
                return index;
            }
            i = i.wrapping_add(1);
            if low_u16(i) >= e.mem.u16(a.wrapping_add(0x0a)) {
                break;
            }
        }
    }
    let size = u32::from(size);
    if size >= u32::from(e.mem.u16(a.wrapping_add(8))) {
        let grown = u32::from(e.mem.u16(a.wrapping_add(0x0e))).wrapping_add(size);
        if skinned {
            typed_call!(
                crate::animation::FAMILY,
                0x00a4_7770,
                crate::animation::controller_manager::sequence_array_set_size(e, this, grown)
            );
        } else {
            typed_call!(FAMILY, 0x00c1_e9a0, geom_array_set_size(e, this, grown));
        }
    }
    if skinned {
        typed_call!(
            FAMILY,
            0x00c1_d8b0,
            skinned_array_set_at(e, this, size, value)
        );
    } else {
        typed_call!(FAMILY, 0x00c1_d7e0, geom_array_set_at(e, this, size, value));
    }
    size
}

fn split_i64_le(value: i64) -> (u32, u32) {
    let [b0, b1, b2, b3, b4, b5, b6, b7] = value.to_le_bytes();
    (
        u32::from_le_bytes([b0, b1, b2, b3]),
        u32::from_le_bytes([b4, b5, b6, b7]),
    )
}

fn random_fraction_of(e: &Engine, random: i32) -> u32 {
    let divisor: f64 = e.global(RAND_DIVISOR);
    x87_store32(x87_div(f64::from(random), divisor))
}

fn random_partition(e: &mut Engine, partitions: u32, count_slot: u32, fraction_slot: u32) -> u32 {
    let count = u32::from(e.mem.u16(partitions.wrapping_add(8)));
    e.mem.set_u32(count_slot, count);
    let random = typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e));
    e.mem
        .set_u32(fraction_slot, u32::from_ne_bytes(random.to_ne_bytes()));
    e.mem.set_u32(fraction_slot, random_fraction_of(e, random));
    let count_i32 = i32::from_ne_bytes(e.mem.u32(count_slot).to_ne_bytes());
    let product = x87_mul(x87_load32(e.mem.u32(fraction_slot)), f64::from(count_i32));
    let (lo, hi) = split_i64_le(x87_fistp64_chop(X87Ext::load64(product)));
    e.mem.set_u32(count_slot, lo);
    e.mem.set_u32(count_slot.wrapping_add(4), hi);
    let last = count.wrapping_sub(1);
    let mut index = lo;
    if i32::from_ne_bytes(index.to_ne_bytes()) >= i32::from_ne_bytes(last.to_ne_bytes()) {
        index = last;
    }
    index
        .wrapping_mul(PARTITION_ENTRY_STRIDE)
        .wrapping_add(e.mem.u32(partitions.wrapping_add(0x0c)))
}

fn random_triangle(e: &mut Engine, triangles: u32, count_slot: u32, index_slot: u32) -> u32 {
    e.mem.set_u32(count_slot, triangles);
    let unit = typed_call!(
        crate::sky::FAMILY,
        0x0063_9780,
        crate::sky::precipitation::random_fraction(e)
    );
    let count_i32 = i32::from_ne_bytes(e.mem.u32(count_slot).to_ne_bytes());
    let product = x87_mul(x87_load32(unit.to_bits()), f64::from(count_i32));
    let (lo, hi) = split_i64_le(x87_fistp64_chop(X87Ext::load64(product)));
    e.mem.set_u32(index_slot, lo);
    e.mem.set_u32(index_slot.wrapping_add(4), hi);
    let last = triangles.wrapping_sub(1);
    let mut index = lo;
    if i32::from_ne_bytes(index.to_ne_bytes()) >= i32::from_ne_bytes(last.to_ne_bytes()) {
        index = last;
    }
    index
}

fn triangle_corners(e: &Engine, entry: u32, index: u32) -> [u32; 3] {
    let list = e.mem.u32(entry.wrapping_add(0x14));
    let first = if e.mem.u16(entry.wrapping_add(0x22)) != 0 {
        index
    } else {
        index.wrapping_mul(3)
    };
    let corner = |k: u32| u32::from(e.mem.u16(list.wrapping_add(2 * first.wrapping_add(k))));
    [corner(0), corner(1), corner(2)]
}

// Typed from 00c1f4f0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(RTTI)
}

// Typed from 00c1cf20
pub fn skinned_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let at = this.addr();
    e.mem.set_u32(at, NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(at.wrapping_add(4), 0);
    e.call(INTERLOCKED_INCREMENT, &args![REF_OBJECT_COUNT]);
    e.mem.set_u32(at, SKINNED_EMITTER_DATA_VTABLE);
    e.mem.set_u32(at.wrapping_add(8), 0);
    this
}

// Typed from 00c1d660
pub fn skinned_data_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let at = this.addr();
    let partition = e.mem.u32(at.wrapping_add(8));
    if partition != 0 {
        release_ref(e, partition);
    }
    e.mem.set_u32(at, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
    if flags & 1 != 0 {
        ni_sized_delete(e, at, SKINNED_EMITTER_DATA_SIZE);
    }
    this
}

// Typed from 00c1d740
pub fn alloc_geom_array_elements(e: &mut Engine, count: u32) -> Ptr {
    alloc_ptr_array(e, count, ELEMENT_CTOR_GEOM)
}

// Typed from 00c1d790
pub fn alloc_ref_array_elements(e: &mut Engine, count: u32) -> Ptr {
    alloc_ptr_array(e, count, ELEMENT_CTOR_REF)
}

// Typed from 00c1d7e0
pub fn geom_array_set_at(e: &mut Engine, this: Ptr, index: u32, value: Ptr) {
    set_at_ptr_array(e, this, index, value, GEOM_GUARD, GEOM_DEFAULT, GEOM_ATEXIT);
}

// Typed from 00c1d8b0
pub fn skinned_array_set_at(e: &mut Engine, this: Ptr, index: u32, value: Ptr) {
    set_at_ptr_array(
        e,
        this,
        index,
        value,
        SKINNED_GUARD,
        SKINNED_DEFAULT,
        SKINNED_ATEXIT,
    );
}

// Typed from 00c1d980
pub fn geom_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    array_deleting_destructor(e, this, flags, ARRAY_BASE_VTABLE)
}

// Typed from 00c1d9b0
pub fn skinned_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    array_deleting_destructor(e, this, flags, SKINNED_ARRAY_DESTROYED_VTABLE)
}

// Typed from 00c1e9a0
pub fn geom_array_set_size(e: &mut Engine, this: Ptr, max_size: u32) {
    let a = this.addr();
    if max_size == u32::from(e.mem.u16(a.wrapping_add(8))) {
        return;
    }
    let size = e.mem.u16(a.wrapping_add(0x0a));
    if max_size < u32::from(size) {
        let mut index = low_u16(max_size);
        if index < size {
            loop {
                let base = e.mem.u32(a.wrapping_add(4));
                let slot = base.wrapping_add(u32::from(index) * 4);
                if e.mem.u32(slot) != 0 {
                    release_and_clear(e, slot);
                    let effective = e.mem.u16(a.wrapping_add(0x0c));
                    e.mem
                        .set_u16(a.wrapping_add(0x0c), effective.wrapping_sub(1));
                }
                index = index.wrapping_add(1);
                if index >= e.mem.u16(a.wrapping_add(0x0a)) {
                    break;
                }
            }
        }
        e.mem.set_u16(a.wrapping_add(0x0a), low_u16(max_size));
    }
    let old = e.mem.u32(a.wrapping_add(4));
    e.mem.set_u16(a.wrapping_add(8), low_u16(max_size));
    if max_size == 0 {
        e.mem.set_u32(a.wrapping_add(4), 0);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a4_7600,
            crate::animation::sequence_native::controllers_delete_storage(e, crate::word_as(old))
        );
        return;
    }
    let new = typed_call!(
        FAMILY,
        0x00c1_d740,
        alloc_geom_array_elements(e, u32::from(low_u16(max_size)))
    )
    .addr();
    e.mem.set_u32(a.wrapping_add(4), new);
    let mut i: u32 = 0;
    while low_u16(i) < e.mem.u16(a.wrapping_add(0x0a)) {
        let offset = u32::from(low_u16(i)) * 4;
        let target = e.mem.u32(a.wrapping_add(4)).wrapping_add(offset);
        let value = e.mem.u32(old.wrapping_add(offset));
        assign_ref_counted(e, target, value);
        i = i.wrapping_add(1);
    }
    let mut index = e.mem.u16(a.wrapping_add(0x0a));
    if index < e.mem.u16(a.wrapping_add(8)) {
        loop {
            let slot = e
                .mem
                .u32(a.wrapping_add(4))
                .wrapping_add(u32::from(index) * 4);
            release_and_clear(e, slot);
            index = index.wrapping_add(1);
            if index >= e.mem.u16(a.wrapping_add(8)) {
                break;
            }
        }
    }
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a4_7600,
        crate::animation::sequence_native::controllers_delete_storage(e, crate::word_as(old))
    );
}

// Typed from 00c1f360
pub fn geom_array_add_first_empty(e: &mut Engine, this: Ptr, value: Ptr) -> u32 {
    add_first_empty(e, this, value, false)
}

// Typed from 00c1f420
pub fn skinned_array_add_first_empty(e: &mut Engine, this: Ptr, value: Ptr) -> u32 {
    add_first_empty(e, this, value, true)
}

// Typed from 00c1f500
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let a = this.addr();
    let skinned = e.mem.u32(a.wrapping_add(SKINNED_ITEMS));
    e.mem.set_u32(
        a.wrapping_add(SKINNED_ARRAY),
        SKINNED_ARRAY_DESTROYED_VTABLE,
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a4_7600,
        crate::animation::sequence_native::controllers_delete_storage(e, crate::word_as(skinned))
    );
    let geometries = e.mem.u32(a.wrapping_add(GEOM_ITEMS));
    e.mem.set_u32(a.wrapping_add(GEOM_ARRAY), ARRAY_BASE_VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a4_7600,
        crate::animation::sequence_native::controllers_delete_storage(
            e,
            crate::word_as(geometries)
        )
    );
    typed_call!(FAMILY, 0x00c3_1750, modifier_base::destruct(e, this.cast()));
    if flags & 1 != 0 {
        ni_sized_delete(e, a, MESH_EMITTER_SIZE);
    }
    this
}

// Typed from 00c1f550
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let a = this.addr();
    typed_call!(FAMILY, 0x00c2_1f00, objects::emitter_constructor(e, this));
    e.mem.set_u32(a, MESH_EMITTER_VTABLE);
    e.mem.set_u16(a.wrapping_add(GEOM_MAX_SIZE), 1);
    e.mem.set_u32(a.wrapping_add(GEOM_ARRAY), ARRAY_BASE_VTABLE);
    e.mem.set_u16(a.wrapping_add(GEOM_GROW_BY), 2);
    e.mem.set_u16(a.wrapping_add(GEOM_SIZE), 0);
    e.mem.set_u16(a.wrapping_add(GEOM_EFFECTIVE), 0);
    let block = typed_call!(FAMILY, 0x00c1_d740, alloc_geom_array_elements(e, 1)).addr();
    e.mem.set_u32(a.wrapping_add(GEOM_ITEMS), block);
    e.mem
        .set_u32(a.wrapping_add(GEOM_ARRAY), GEOMETRY_ARRAY_VTABLE);
    e.mem
        .set_u32(a.wrapping_add(SKINNED_ARRAY), SKINNED_ARRAY_VTABLE);
    e.mem.set_u16(a.wrapping_add(SKINNED_SIZE), 0);
    e.mem.set_u32(a.wrapping_add(SKINNED_ITEMS), 0);
    e.mem.set_u16(a.wrapping_add(SKINNED_MAX_SIZE), 0);
    e.mem.set_u16(a.wrapping_add(SKINNED_EFFECTIVE), 0);
    e.mem.set_u16(a.wrapping_add(SKINNED_GROW_BY), 1);
    e.mem.set_u32(a.wrapping_add(INIT_VELOCITY_TYPE), 0);
    e.mem.set_u32(a.wrapping_add(EMISSION_TYPE), 0);
    copy_global_point3(e, a.wrapping_add(EMIT_AXIS), DEFAULT_EMIT_AXIS);
    this
}

// Typed from 00c1f790
pub fn add_geometry_emitter(e: &mut Engine, this: Ptr, geometry: Ptr) {
    if geometry.is_null() {
        return;
    }
    let g = geometry.addr();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), g);
        add_ref(e, g);
        typed_call!(
            FAMILY,
            0x00c1_f360,
            geom_array_add_first_empty(e, Ptr::new(this.addr().wrapping_add(GEOM_ARRAY)), slot)
        );
        release_ref(e, g);
        let skin = e.mem.u32(g.wrapping_add(GEOM_SKIN_INSTANCE));
        let make_data = |e: &mut Engine, block: u32| -> u32 {
            if block == 0 {
                0
            } else {
                typed_call!(
                    FAMILY,
                    0x00c1_cf20,
                    skinned_data_construct(e, Ptr::new(block))
                )
                .addr()
            }
        };
        let data = if skin != 0 {
            let partition = e.mem.u32(skin.wrapping_add(0x0c));
            let block = ni_new(e, SKINNED_EMITTER_DATA_SIZE);
            let made = make_data(e, block);
            if partition != 0 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        Ptr::new(made.wrapping_add(8)),
                        Ptr::new(partition)
                    )
                );
            }
            made
        } else {
            let block = ni_new(e, SKINNED_EMITTER_DATA_SIZE);
            make_data(e, block)
        };
        e.mem.set_u32(slot.addr(), data);
        if data != 0 {
            add_ref(e, data);
        }
        typed_call!(
            FAMILY,
            0x00c1_f420,
            skinned_array_add_first_empty(
                e,
                Ptr::new(this.addr().wrapping_add(SKINNED_ARRAY)),
                slot
            )
        );
        if data != 0 {
            release_ref(e, data);
        }
    });
    let geometry_data = e.mem.u32(g.wrapping_add(GEOM_MODEL_DATA));
    if geometry_data != 0 {
        let bits = e.mem.u8(geometry_data.wrapping_add(DATA_CONSISTENCY));
        e.mem
            .set_u8(geometry_data.wrapping_add(DATA_CONSISTENCY), bits | 0x33);
    }
}

// Typed from 00c1f880
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = ni_new(e, MESH_EMITTER_SIZE);
    let clone = if block == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x00c1_f550, construct(e, Ptr::new(block))).addr()
    };
    typed_call!(
        FAMILY,
        0x00c2_1f60,
        objects::emitter_copy_members(e, this, Ptr::new(clone), process)
    );
    let size = u32::from(e.mem.u16(this.addr().wrapping_add(GEOM_SIZE)));
    typed_call!(
        FAMILY,
        0x00c1_e9a0,
        geom_array_set_size(e, Ptr::new(clone.wrapping_add(GEOM_ARRAY)), size)
    );
    for offset in [0x74u32, 0x78, 0x7c, 0x80, 0x84] {
        let word = e.mem.u32(this.addr().wrapping_add(offset));
        e.mem.set_u32(clone.wrapping_add(offset), word);
    }
    Ptr::new(clone)
}

// Typed from 00c1f8f0
pub fn process_clone(e: &mut Engine, this: Ptr, process: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_17e0,
        modifier_base::process_clone(e, this.cast(), process)
    );
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        let map = e.mem.u32(process.addr());
        engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(this), crate::word_as(slot)));
        let clone = Ptr::new(e.mem.u32(slot.addr()));
        let mut i: u32 = 0;
        while i < u32::from(e.mem.u16(this.addr().wrapping_add(GEOM_EFFECTIVE))) {
            let base = e.mem.u32(this.addr().wrapping_add(GEOM_ITEMS));
            let geometry = e.mem.u32(base.wrapping_add(i * 4));
            if geometry != 0 {
                let map = e.mem.u32(process.addr());
                let found = engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(geometry), crate::word_as(slot)); registers map, geometry, slot).bool();
                let emitter = if found {
                    e.mem.u32(slot.addr())
                } else {
                    geometry
                };
                typed_call!(
                    FAMILY,
                    0x00c1_f790,
                    add_geometry_emitter(e, clone, Ptr::new(emitter))
                );
            }
            i += 1;
        }
    });
}

// Typed from 00c1f970
pub fn factory(e: &mut Engine) -> Ptr {
    let block = ni_new(e, MESH_EMITTER_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(FAMILY, 0x00c1_f550, construct(e, Ptr::new(block)))
}

// Typed from 00c1f990
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c2_d6d0,
        bound_update::link_object(e, this, stream)
    );
    let count = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3460,
        crate::nimain::stream::get_number_of_link_ids(e, stream.cast())
    );
    if count == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x00c1_e9a0,
        geom_array_set_size(e, Ptr::new(this.addr().wrapping_add(GEOM_ARRAY)), count)
    );
    let mut left = count;
    while left != 0 {
        let object = typed_call!(
            crate::nimain::FAMILY,
            0x00a6_3430,
            crate::nimain::stream::get_object_from_link_id(e, stream.cast())
        );
        typed_call!(
            FAMILY,
            0x00c1_f790,
            add_geometry_emitter(e, this, Ptr::new(object))
        );
        left -= 1;
    }
}

// Typed from 00c1d6b0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(FAMILY, 0x00c2_26a0, emitter_base::is_equal(e, this, other)) {
        return false;
    }
    let (a, b) = (this.addr(), other.addr());
    let count = u32::from(e.mem.u16(a.wrapping_add(GEOM_SIZE)));
    if count != u32::from(e.mem.u16(b.wrapping_add(GEOM_SIZE))) {
        return false;
    }
    for i in 0..count {
        let mine = e
            .mem
            .u32(e.mem.u32(a.wrapping_add(GEOM_ITEMS)).wrapping_add(4 * i));
        let theirs = e
            .mem
            .u32(e.mem.u32(b.wrapping_add(GEOM_ITEMS)).wrapping_add(4 * i));
        if !same_optional_object(e, mine, theirs) {
            return false;
        }
    }
    if e.mem.u32(a.wrapping_add(INIT_VELOCITY_TYPE))
        != e.mem.u32(b.wrapping_add(INIT_VELOCITY_TYPE))
        || e.mem.u32(a.wrapping_add(EMISSION_TYPE)) != e.mem.u32(b.wrapping_add(EMISSION_TYPE))
    {
        return false;
    }
    !typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9090,
        crate::cell_refs::operations::multi_bound_marker_data_differs(
            e,
            Ptr::new(a.wrapping_add(EMIT_AXIS)),
            Ptr::new(b.wrapping_add(EMIT_AXIS))
        )
    )
}

// Typed from 00c1e850
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let (a, s) = (this.addr(), stream.addr());
    typed_call!(
        FAMILY,
        0x00c2_23b0,
        emitter_base::load_binary(e, this, stream)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_4670,
        crate::nimain::stream::read_multiple_link_ids(e, stream.cast())
    );
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let count = local.wrapping_add(4);
        e.mem.set_u32(local, a);
        e.mem.set_u32(count, s);
        for off in [INIT_VELOCITY_TYPE, EMISSION_TYPE] {
            stream_read(e, s, local, 4, 4, count);
            let value = e.mem.u32(local);
            e.mem.set_u32(a.wrapping_add(off), value);
        }
    });
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(e, Ptr::new(a.wrapping_add(EMIT_AXIS)), stream)
    );
}

// Typed from 00c1e8e0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let (a, s) = (this.addr(), stream.addr());
    typed_call!(
        FAMILY,
        0x00c2_2530,
        emitter_base::save_binary(e, this, stream)
    );
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let argument_slot = local.wrapping_add(4);
        e.mem.set_u32(
            argument_slot,
            u32::from(e.mem.u16(a.wrapping_add(GEOM_SIZE))),
        );
        stream_write(e, s, argument_slot, 4, local);
        let mut i = 0u32;
        while i < e.mem.u32(argument_slot) {
            let geometry = e
                .mem
                .u32(e.mem.u32(a.wrapping_add(GEOM_ITEMS)).wrapping_add(4 * i));
            e.vcall(s, SLOT_SAVE_LINK_ID, &args![geometry]);
            i += 1;
        }
        stream_write(e, s, a.wrapping_add(INIT_VELOCITY_TYPE), 4, local);
        stream_write(e, s, a.wrapping_add(EMISSION_TYPE), 4, local);
    });
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(e, Ptr::new(a.wrapping_add(EMIT_AXIS)), stream)
    );
}

// Typed from 00c1f050
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let a = this.addr();
    typed_call!(
        FAMILY,
        0x00c2_2780,
        emitter_base::get_viewer_strings(e, this, strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    let mut i = 0u32;
    while i < u32::from(e.mem.u16(a.wrapping_add(GEOM_EFFECTIVE))) {
        let geometry = e
            .mem
            .u32(e.mem.u32(a.wrapping_add(GEOM_ITEMS)).wrapping_add(4 * i));
        if geometry != 0 {
            let name = e.mem.u32(geometry.wrapping_add(8));
            let text = viewer_str(e, LABEL_EMITTER_OBJECT, Ptr::new(name));
            push_viewer_string(e, strings, text);
        }
        i += 1;
    }
    let emission = e.mem.u32(a.wrapping_add(EMISSION_TYPE));
    let name = usize::try_from(emission)
        .ok()
        .and_then(|idx| EMISSION_TYPE_NAMES.get(idx).copied())
        .unwrap_or(TEXT_UNKNOWN);
    let text = viewer_str(e, LABEL_EMISSION_TYPE, Ptr::new(name));
    push_viewer_string(e, strings, text);
    let velocity = e.mem.u32(a.wrapping_add(INIT_VELOCITY_TYPE));
    let name = usize::try_from(velocity)
        .ok()
        .and_then(|idx| VELOCITY_TYPE_NAMES.get(idx).copied())
        .unwrap_or(TEXT_UNKNOWN);
    let text = viewer_str(e, LABEL_VELOCITY_TYPE, Ptr::new(name));
    push_viewer_string(e, strings, text);
    for (k, &label) in LABEL_AXIS.iter().enumerate() {
        let value = x87_quiet_bits(
            e.mem.u32(
                a.wrapping_add(EMIT_AXIS)
                    .wrapping_add(4 * u32::try_from(k).unwrap_or(0)),
            ),
        );
        let text = viewer_f32_bits(e, label, value);
        store_viewer_string_inline(e, strings.addr(), text);
    }
}

// Typed from 00c1d230
#[allow(clippy::too_many_arguments)]
pub fn skin_vertex(
    e: &mut Engine,
    _this: Ptr,
    position: Ptr,
    normal: Ptr,
    geometry: Ptr,
    skin: Ptr,
    partition: Ptr,
    vertex: u32,
) {
    let (skin, partition) = (skin.addr(), partition.addr());
    let skin_data = e.mem.u32(skin.wrapping_add(8));
    e.with_stack(0x180, |e, frame| {
        let at = |x: u32| frame.addr().wrapping_add(x);
        let lf = |e: &Engine, x: u32| x87_load32(e.mem.u32(at(x)));
        let mf = |e: &Engine, x: u32| x87_m32(e.mem.u32(at(x)));
        let root = e.mem.u32(skin.wrapping_add(0x10));
        typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4880,
            crate::dispatch::math::invert_non_uniform(
                e,
                Ptr::new(root.wrapping_add(GEOM_WORLD)),
                Ptr::new(at(0x78))
            )
        );
        let product = typed_call!(
            crate::dispatch::FAMILY,
            0x0062_c250,
            crate::dispatch::math::compose(
                e,
                Ptr::new(skin_data.wrapping_add(0x0c)),
                Ptr::new(at(0xac)),
                Ptr::new(at(0x78))
            )
        )
        .addr();
        copy_words(e, at(0xe0), product, 13);
        let bone_data = e.mem.u32(skin_data.wrapping_add(0x40));
        copy_global_point3(e, at(0x20), ORIGIN);
        copy_global_point3(e, at(0x14), ORIGIN);
        e.mem.set_u32(at(0x5c), bone_data);
        let data = e.mem.u32(geometry.addr().wrapping_add(GEOM_MODEL_DATA));
        let normals = e.mem.u32(data.wrapping_add(DATA_NORMALS));
        let vertices = e.mem.u32(data.wrapping_add(DATA_VERTICES));
        let map = e.mem.u32(partition.wrapping_add(0x0c));
        let mapped = u32::from(e.mem.u16(map.wrapping_add(2 * vertex)));
        let offset = mapped.wrapping_mul(12);
        copy_words(e, at(0x60), vertices.wrapping_add(offset), 3);
        if normals != 0 {
            copy_words(e, at(0x38), normals.wrapping_add(offset), 3);
        } else {
            e.mem.set_u32(at(0x2c), 1.0f32.to_bits());
            e.mem.set_u32(at(0x30), 0);
            let one = e.mem.u32(at(0x2c));
            e.mem.set_u32(at(0x38), one);
            e.mem.set_u32(at(0x34), 0);
            let (y, z) = (e.mem.u32(at(0x30)), e.mem.u32(at(0x34)));
            e.mem.set_u32(at(0x3c), y);
            e.mem.set_u32(at(0x40), z);
        }
        let mut bones_per_vertex = u32::from(e.mem.u16(partition.wrapping_add(0x24)));
        if bones_per_vertex != 0 {
            e.mem.set_u32(at(0x10), vertex << 4);
            let mut k = 0u32;
            loop {
                let bones = e.mem.u32(partition.wrapping_add(4));
                let palette = e.mem.u32(partition.wrapping_add(0x10));
                let bone = if palette != 0 {
                    let entry = bones_per_vertex.wrapping_mul(vertex).wrapping_add(palette);
                    let slot = u32::from(e.mem.u8(entry.wrapping_add(k)));
                    e.mem.u16(bones.wrapping_add(2 * slot))
                } else {
                    e.mem.u16(bones.wrapping_add(2 * k))
                };
                let bone = u32::from(bone);
                let node = e
                    .mem
                    .u32(e.mem.u32(skin.wrapping_add(0x14)).wrapping_add(4 * bone));
                let bone_entry = bone
                    .wrapping_mul(SKIN_DATA_BONE_STRIDE)
                    .wrapping_add(e.mem.u32(at(0x5c)));
                let world = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0062_c250,
                    crate::dispatch::math::compose(
                        e,
                        Ptr::new(at(0xe0)),
                        Ptr::new(at(0x148)),
                        Ptr::new(node.wrapping_add(GEOM_WORLD))
                    )
                );
                let full = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0062_c250,
                    crate::dispatch::math::compose(
                        e,
                        world,
                        Ptr::new(at(0x114)),
                        Ptr::new(bone_entry)
                    )
                )
                .addr();
                copy_words(e, at(0x78), full, 13);
                let m0 = lf(e, 0x78);
                let scale = lf(e, 0xa8);
                e.mem.set_u32(at(0xac), x87_store32(x87_mul(m0, scale)));
                let m1 = lf(e, 0x7c);
                for i in 1..8u32 {
                    let scaled = x87_mul(lf(e, 0x78 + 4 * i), scale);
                    e.mem.set_u32(at(0xac + 4 * i), x87_store32(scaled));
                }
                let scaled = x87_mul(scale, lf(e, 0x98));
                e.mem.set_u32(at(0xcc), x87_store32(scaled));
                let weights = e.mem.u32(partition.wrapping_add(8));
                let weight_offset = e.mem.u32(at(0x10));
                let weight = x87_quiet_bits(e.mem.u32(weights.wrapping_add(weight_offset)));
                e.mem.set_u32(at(0x10), weight);
                let (vx, vy, vz) = (lf(e, 0x60), lf(e, 0x64), lf(e, 0x68));
                let r = |e: &Engine, i: u32| lf(e, 0xac + 4 * i);
                let s = x87_add(x87_mul(r(e, 0), vx), x87_mul(r(e, 1), vy));
                let p = x87_add(x87_add(x87_mul(r(e, 2), vz), s), mf(e, 0x9c));
                e.mem.set_u32(at(0x2c), x87_store32(p));
                let s = x87_add(x87_mul(r(e, 4), vy), x87_mul(r(e, 3), vx));
                let p = x87_add(x87_add(s, x87_mul(r(e, 5), vz)), mf(e, 0xa0));
                e.mem.set_u32(at(0x30), x87_store32(p));
                let s = x87_add(x87_mul(vx, r(e, 6)), x87_mul(vy, r(e, 7)));
                let p = x87_add(x87_add(s, x87_mul(vz, mf(e, 0xcc))), mf(e, 0xa4));
                e.mem.set_u32(at(0x34), x87_store32(p));
                let (ny, nx, nz) = (lf(e, 0x3c), lf(e, 0x38), lf(e, 0x40));
                let s0 = x87_add(x87_mul(m0, nx), x87_mul(m1, ny));
                e.mem
                    .set_u32(at(0x50), x87_store32(x87_add(x87_mul(lf(e, 0x80), nz), s0)));
                let s = x87_add(x87_mul(lf(e, 0x88), ny), x87_mul(lf(e, 0x84), nx));
                e.mem
                    .set_u32(at(0x54), x87_store32(x87_add(s, x87_mul(lf(e, 0x8c), nz))));
                let s = x87_add(x87_mul(nx, lf(e, 0x90)), x87_mul(ny, mf(e, 0x94)));
                e.mem
                    .set_u32(at(0x58), x87_store32(x87_add(x87_mul(nz, lf(e, 0x98)), s)));
                let w = lf(e, 0x10);
                e.mem
                    .set_u32(at(0x44), x87_store32(x87_mul(lf(e, 0x2c), w)));
                e.mem
                    .set_u32(at(0x48), x87_store32(x87_mul(lf(e, 0x30), w)));
                e.mem
                    .set_u32(at(0x4c), x87_store32(x87_mul(lf(e, 0x34), w)));
                e.mem
                    .set_u32(at(0x20), x87_store32(x87_add(lf(e, 0x44), mf(e, 0x20))));
                e.mem
                    .set_u32(at(0x24), x87_store32(x87_add(lf(e, 0x24), mf(e, 0x48))));
                e.mem
                    .set_u32(at(0x28), x87_store32(x87_add(lf(e, 0x28), mf(e, 0x4c))));
                e.mem
                    .set_u32(at(0x6c), x87_store32(x87_mul(lf(e, 0x50), w)));
                e.mem
                    .set_u32(at(0x70), x87_store32(x87_mul(lf(e, 0x54), w)));
                e.mem
                    .set_u32(at(0x74), x87_store32(x87_mul(w, mf(e, 0x58))));
                e.mem
                    .set_u32(at(0x14), x87_store32(x87_add(lf(e, 0x6c), mf(e, 0x14))));
                e.mem
                    .set_u32(at(0x18), x87_store32(x87_add(lf(e, 0x18), mf(e, 0x70))));
                e.mem.set_u32(at(0x10), weight_offset.wrapping_add(4));
                e.mem
                    .set_u32(at(0x1c), x87_store32(x87_add(lf(e, 0x1c), mf(e, 0x74))));
                k += 1;
                bones_per_vertex = u32::from(e.mem.u16(partition.wrapping_add(0x24)));
                if k >= bones_per_vertex {
                    break;
                }
            }
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, Ptr::new(at(0x14)))
        );
        copy_words(e, position.addr(), at(0x20), 3);
        copy_words(e, normal.addr(), at(0x14), 3);
    });
}

// Typed from 00c1dec0
pub fn skinned_vertex_emit(
    e: &mut Engine,
    this: Ptr,
    skinned: Ptr,
    geometry: Ptr,
    position: Ptr,
    velocity: Ptr,
) -> bool {
    let g = geometry.addr();
    if g == 0 || e.vcall(g, SLOT_TRIANGLE_BASED, &args![]).u32() == 0 {
        return false;
    }
    let partitions = e.mem.u32(skinned.addr().wrapping_add(8));
    if partitions == 0 {
        return false;
    }
    let count = u32::from(e.mem.u16(partitions.wrapping_add(8)));
    e.with_stack(0x44, |e, frame| {
        let at = |x: u32| frame.addr().wrapping_add(x);
        e.mem.set_u32(at(0x34), count);
        let random = typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e));
        e.mem
            .set_u32(at(0x38), u32::from_ne_bytes(random.to_ne_bytes()));
        let last = count.wrapping_sub(1);
        e.mem.set_u32(at(0x38), random_fraction_of(e, random));
        let count_i32 = i32::from_ne_bytes(e.mem.u32(at(0x34)).to_ne_bytes());
        let product = x87_mul(x87_load32(e.mem.u32(at(0x38))), f64::from(count_i32));
        let (lo, hi) = split_i64_le(x87_fistp64_chop(X87Ext::load64(product)));
        e.mem.set_u32(at(0x10), lo);
        e.mem.set_u32(at(0x14), hi);
        let mut index = lo;
        if i32::from_ne_bytes(index.to_ne_bytes()) >= i32::from_ne_bytes(last.to_ne_bytes()) {
            index = last;
        }
        let partitions = e.mem.u32(skinned.addr().wrapping_add(8));
        let entry = index
            .wrapping_mul(PARTITION_ENTRY_STRIDE)
            .wrapping_add(e.mem.u32(partitions.wrapping_add(0x0c)));
        let random = typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e));
        e.mem
            .set_u32(at(0x38), u32::from_ne_bytes(random.to_ne_bytes()));
        let skin = e.mem.u32(g.wrapping_add(GEOM_SKIN_INSTANCE));
        e.mem.set_u32(at(0x34), random_fraction_of(e, random));
        if skin == 0 {
            return false;
        }
        copy_global_point3(e, at(0x18), ORIGIN);
        copy_global_point3(e, at(0x24), ORIGIN);
        let vertices = u32::from(e.mem.u16(entry.wrapping_add(0x1c))).wrapping_sub(1);
        e.mem.set_u32(at(0x38), vertices);
        let verts_i32 = i32::from_ne_bytes(vertices.to_ne_bytes());
        let product = x87_mul(f64::from(verts_i32), x87_m32(e.mem.u32(at(0x34))));
        let (lo, hi) = split_i64_le(x87_fistp64_chop(X87Ext::load64(product)));
        e.mem.set_u32(at(0x10), lo);
        e.mem.set_u32(at(0x14), hi);
        typed_call!(
            FAMILY,
            0x00c1_d230,
            skin_vertex(
                e,
                this,
                Ptr::new(at(0x18)),
                Ptr::new(at(0x24)),
                geometry,
                Ptr::new(skin),
                Ptr::new(entry),
                lo
            )
        );
        copy_words(e, position.addr(), at(0x18), 3);
        if e.mem.u32(this.addr().wrapping_add(INIT_VELOCITY_TYPE)) == 0
            && e.mem.u32(
                e.mem
                    .u32(g.wrapping_add(GEOM_MODEL_DATA))
                    .wrapping_add(DATA_NORMALS),
            ) != 0
        {
            let length = typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, velocity.cast())
            );
            e.mem
                .set_u32(at(0x38), x87_store32(x87_load32(length.to_bits())));
            let length = x87_quiet_bits(e.mem.u32(at(0x38)));
            let scaled = typed_call!(
                crate::pathing::FAMILY,
                0x004a_3760,
                crate::pathing::point::scaled(
                    e,
                    Ptr::new(at(0x18)),
                    f32::from_bits(length),
                    Ptr::new(at(0x24))
                )
            )
            .addr();
            copy_words(e, velocity.addr(), scaled, 3);
        }
        typed_call!(
            FAMILY,
            0x00c1_cf50,
            mesh_emitter::into_system(e, this, geometry, position, velocity)
        );
        true
    })
}

// Typed from 00c1e080
pub fn skinned_face_emit(
    e: &mut Engine,
    this: Ptr,
    skinned: Ptr,
    geometry: Ptr,
    position: Ptr,
    velocity: Ptr,
) -> bool {
    let g = geometry.addr();
    if g == 0 || e.vcall(g, SLOT_TRIANGLE_BASED, &args![]).u32() == 0 {
        return false;
    }
    let partitions = e.mem.u32(skinned.addr().wrapping_add(8));
    if partitions == 0 {
        return false;
    }
    e.with_stack(0x84, |e, frame| {
        let at = |x: u32| frame.addr().wrapping_add(x);
        e.mem.set_u32(at(0x74), skinned.addr());
        e.mem.set_u32(at(0x78), g);
        let entry = random_partition(e, partitions, at(0x10), at(0x78));
        let triangles = u32::from(e.mem.u16(entry.wrapping_add(0x1e)));
        if triangles == 0 {
            return typed_call!(
                FAMILY,
                0x00c1_dec0,
                skinned_vertex_emit(e, this, skinned, geometry, position, velocity)
            );
        }
        let index = random_triangle(e, triangles, at(0x74), at(0x10));
        let skin = e.mem.u32(g.wrapping_add(GEOM_SKIN_INSTANCE));
        if skin == 0 {
            return false;
        }
        let [c0, c1, c2] = triangle_corners(e, entry, index);
        e.mem.set_u32(at(0x74), c0);
        e.mem.set_u32(at(0x78), c1);
        e.mem.set_u32(at(0x10), c2);
        for base in [0x1c, 0x28, 0x34, 0x40, 0x4c, 0x58] {
            copy_global_point3(e, at(base), ORIGIN);
        }
        let skin_ptr = Ptr::new(skin);
        let entry_ptr = Ptr::new(entry);
        for (point, normal, slot) in [(0x1c, 0x40, 0x74), (0x28, 0x4c, 0x78), (0x34, 0x58, 0x10)] {
            let corner = e.mem.u32(at(slot));
            typed_call!(
                FAMILY,
                0x00c1_d230,
                skin_vertex(
                    e,
                    this,
                    Ptr::new(at(point)),
                    Ptr::new(at(normal)),
                    geometry,
                    skin_ptr,
                    entry_ptr,
                    corner
                )
            );
        }
        let lf = |e: &Engine, x: u32| x87_load32(e.mem.u32(at(x)));
        let mf = |e: &Engine, x: u32| x87_m32(e.mem.u32(at(x)));
        let three = x87_quiet_bits(e.global::<u32>(THREE_FLOAT));
        e.mem
            .set_u32(at(0x10), x87_store32(x87_add(lf(e, 0x28), mf(e, 0x1c))));
        e.mem
            .set_u32(at(0x14), x87_store32(x87_add(lf(e, 0x20), mf(e, 0x2c))));
        e.mem
            .set_u32(at(0x18), x87_store32(x87_add(lf(e, 0x24), mf(e, 0x30))));
        e.mem
            .set_u32(at(0x64), x87_store32(x87_add(lf(e, 0x10), mf(e, 0x34))));
        e.mem
            .set_u32(at(0x68), x87_store32(x87_add(lf(e, 0x38), mf(e, 0x14))));
        e.mem
            .set_u32(at(0x6c), x87_store32(x87_add(lf(e, 0x3c), mf(e, 0x18))));
        typed_call!(
            crate::dispatch::FAMILY,
            0x0053_d280,
            crate::dispatch::math::divided(
                e,
                Ptr::new(at(0x64)),
                Ptr::new(at(0x10)),
                f32::from_bits(three)
            )
        );
        copy_words(e, position.addr(), at(0x10), 3);
        if e.mem.u32(this.addr().wrapping_add(INIT_VELOCITY_TYPE)) == 0 {
            e.mem
                .set_u32(at(0x10), x87_store32(x87_add(lf(e, 0x4c), mf(e, 0x40))));
            e.mem
                .set_u32(at(0x14), x87_store32(x87_add(lf(e, 0x44), mf(e, 0x50))));
            e.mem
                .set_u32(at(0x18), x87_store32(x87_add(lf(e, 0x48), mf(e, 0x54))));
            e.mem
                .set_u32(at(0x64), x87_store32(x87_add(lf(e, 0x10), mf(e, 0x58))));
            e.mem
                .set_u32(at(0x68), x87_store32(x87_add(lf(e, 0x5c), mf(e, 0x14))));
            e.mem
                .set_u32(at(0x6c), x87_store32(x87_add(lf(e, 0x60), mf(e, 0x18))));
            typed_call!(
                crate::dispatch::FAMILY,
                0x0053_d280,
                crate::dispatch::math::divided(
                    e,
                    Ptr::new(at(0x64)),
                    Ptr::new(at(0x58)),
                    f32::from_bits(three)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0052_5340,
                crate::forms::impact_records::normalize_direction(e, Ptr::new(at(0x58)))
            );
            let length = typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, velocity.cast())
            );
            e.mem
                .set_u32(at(0x74), x87_store32(x87_load32(length.to_bits())));
            let length = x87_quiet_bits(e.mem.u32(at(0x74)));
            let scaled = typed_call!(
                crate::pathing::FAMILY,
                0x004a_3760,
                crate::pathing::point::scaled(
                    e,
                    Ptr::new(at(0x64)),
                    f32::from_bits(length),
                    Ptr::new(at(0x58))
                )
            )
            .addr();
            copy_words(e, velocity.addr(), scaled, 3);
        }
        if e.mem.u32(this.addr().wrapping_add(EMISSION_TYPE)) == 3 {
            let (p0x, p0y, p0z) = (lf(e, 0x1c), lf(e, 0x20), lf(e, 0x24));
            e.mem
                .set_u32(at(0x10), x87_store32(x87_sub(lf(e, 0x28), p0x)));
            e.mem
                .set_u32(at(0x14), x87_store32(x87_sub(lf(e, 0x2c), p0y)));
            e.mem
                .set_u32(at(0x18), x87_store32(x87_sub(lf(e, 0x30), p0z)));
            e.mem
                .set_u32(at(0x64), x87_store32(x87_sub(lf(e, 0x34), p0x)));
            e.mem
                .set_u32(at(0x68), x87_store32(x87_sub(mf(e, 0x38), p0y)));
            e.mem
                .set_u32(at(0x6c), x87_store32(x87_sub(mf(e, 0x3c), p0z)));
            let first = typed_call!(
                crate::sky::FAMILY,
                0x0063_9780,
                crate::sky::precipitation::random_fraction(e)
            );
            let root = typed_call!(
                FAMILY,
                0x00c1_ced0,
                mesh_emitter::fast_sqrt(
                    e,
                    f32::from_bits(x87_store32(x87_load32(first.to_bits())))
                )
            );
            e.mem.set_u32(at(0x74), x87_store32(f64::from(root)));
            let second = typed_call!(
                crate::sky::FAMILY,
                0x0063_9780,
                crate::sky::precipitation::random_fraction(e)
            );
            let q = typed_call!(
                crate::pathing::FAMILY,
                0x004a_3760,
                crate::pathing::point::scaled(
                    e,
                    Ptr::new(at(0x4c)),
                    f32::from_bits(x87_store32(x87_load32(second.to_bits()))),
                    Ptr::new(at(0x64))
                )
            )
            .addr();
            for k in 0..3u32 {
                let d = x87_sub(
                    x87_load32(e.mem.u32(q.wrapping_add(4 * k))),
                    mf(e, 0x10 + 4 * k),
                );
                e.mem.set_u32(at(0x64 + 4 * k), x87_store32(d));
            }
            let s = x87_quiet_bits(e.mem.u32(at(0x74)));
            let m = typed_call!(
                crate::pathing::FAMILY,
                0x004a_3760,
                crate::pathing::point::scaled(
                    e,
                    Ptr::new(at(0x40)),
                    f32::from_bits(s),
                    Ptr::new(at(0x64))
                )
            )
            .addr();
            for k in 0..3u32 {
                let o = x87_add(
                    x87_load32(e.mem.u32(m.wrapping_add(4 * k))),
                    mf(e, 0x1c + 4 * k),
                );
                e.mem.set_u32(at(0x58 + 4 * k), x87_store32(o));
            }
            let p = position.addr();
            for k in 0..3u32 {
                let value = x87_store32(x87_add(lf(e, 0x58 + 4 * k), mf(e, 0x10 + 4 * k)));
                e.mem.set_u32(at(0x4c + 4 * k), value);
                e.mem.set_u32(p.wrapping_add(4 * k), value);
            }
        }
        typed_call!(
            FAMILY,
            0x00c1_cf50,
            mesh_emitter::into_system(e, this, geometry, position, velocity)
        );
        true
    })
}

// Typed from 00c1e4e0
pub fn skinned_edge_emit(
    e: &mut Engine,
    this: Ptr,
    skinned: Ptr,
    geometry: Ptr,
    position: Ptr,
    velocity: Ptr,
) -> bool {
    let g = geometry.addr();
    if g == 0 || e.vcall(g, SLOT_TRIANGLE_BASED, &args![]).u32() == 0 {
        return false;
    }
    let partitions = e.mem.u32(skinned.addr().wrapping_add(8));
    if partitions == 0 {
        return false;
    }
    e.with_stack(0x6c, |e, frame| {
        let at = |x: u32| frame.addr().wrapping_add(x);
        e.mem.set_u32(at(0x5c), skinned.addr());
        e.mem.set_u32(at(0x60), g);
        let entry = random_partition(e, partitions, at(0x10), at(0x5c));
        let triangles = u32::from(e.mem.u16(entry.wrapping_add(0x1e)));
        if triangles == 0 {
            return typed_call!(
                FAMILY,
                0x00c1_dec0,
                skinned_vertex_emit(e, this, skinned, geometry, position, velocity)
            );
        }
        let index = random_triangle(e, triangles, at(0x5c), at(0x10));
        let skin = e.mem.u32(g.wrapping_add(GEOM_SKIN_INSTANCE));
        e.mem.set_u32(at(0x10), skin);
        if skin == 0 {
            return false;
        }
        let [c0, c1, c2] = triangle_corners(e, entry, index);
        e.mem.set_u32(at(0x5c), c2);
        let edge_roll = typed_call!(crate::crt::FAMILY, 0x00ec_adb8, crate::crt::math::rand(e));
        let (first, second) = match edge_roll % 3 {
            1 => (c1, c2),
            2 => (c0, c2),
            _ => (c0, c1),
        };
        for base in [0x1c, 0x28, 0x34, 0x40] {
            copy_global_point3(e, at(base), ORIGIN);
        }
        let skin_ptr = Ptr::new(skin);
        let entry_ptr = Ptr::new(entry);
        for (point, normal, corner) in [(0x1c, 0x34, first), (0x28, 0x40, second)] {
            typed_call!(
                FAMILY,
                0x00c1_d230,
                skin_vertex(
                    e,
                    this,
                    Ptr::new(at(point)),
                    Ptr::new(at(normal)),
                    geometry,
                    skin_ptr,
                    entry_ptr,
                    corner
                )
            );
        }
        let lf = |e: &Engine, x: u32| x87_load32(e.mem.u32(at(x)));
        let mf = |e: &Engine, x: u32| x87_m32(e.mem.u32(at(x)));
        let two = x87_quiet_bits(e.global::<u32>(TWO_FLOAT));
        e.mem
            .set_u32(at(0x10), x87_store32(x87_add(lf(e, 0x28), mf(e, 0x1c))));
        e.mem
            .set_u32(at(0x14), x87_store32(x87_add(lf(e, 0x20), mf(e, 0x2c))));
        e.mem
            .set_u32(at(0x18), x87_store32(x87_add(lf(e, 0x24), mf(e, 0x30))));
        typed_call!(
            crate::dispatch::FAMILY,
            0x0053_d280,
            crate::dispatch::math::divided(
                e,
                Ptr::new(at(0x10)),
                Ptr::new(at(0x4c)),
                f32::from_bits(two)
            )
        );
        copy_words(e, position.addr(), at(0x4c), 3);
        if e.mem.u32(this.addr().wrapping_add(INIT_VELOCITY_TYPE)) == 0 {
            e.mem
                .set_u32(at(0x4c), x87_store32(x87_add(lf(e, 0x40), mf(e, 0x34))));
            e.mem
                .set_u32(at(0x50), x87_store32(x87_add(lf(e, 0x38), mf(e, 0x44))));
            e.mem
                .set_u32(at(0x54), x87_store32(x87_add(lf(e, 0x3c), mf(e, 0x48))));
            typed_call!(
                crate::dispatch::FAMILY,
                0x0053_d280,
                crate::dispatch::math::divided(
                    e,
                    Ptr::new(at(0x4c)),
                    Ptr::new(at(0x40)),
                    f32::from_bits(two)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0052_5340,
                crate::forms::impact_records::normalize_direction(e, Ptr::new(at(0x40)))
            );
            let length = typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, velocity.cast())
            );
            e.mem
                .set_u32(at(0x60), x87_store32(x87_load32(length.to_bits())));
            let length = x87_quiet_bits(e.mem.u32(at(0x60)));
            let scaled = typed_call!(
                crate::pathing::FAMILY,
                0x004a_3760,
                crate::pathing::point::scaled(
                    e,
                    Ptr::new(at(0x4c)),
                    f32::from_bits(length),
                    Ptr::new(at(0x40))
                )
            )
            .addr();
            copy_words(e, velocity.addr(), scaled, 3);
        }
        if e.mem.u32(this.addr().wrapping_add(EMISSION_TYPE)) == 4 {
            for k in 0..3u32 {
                let d = x87_sub(lf(e, 0x28 + 4 * k), mf(e, 0x1c + 4 * k));
                e.mem.set_u32(at(0x40 + 4 * k), x87_store32(d));
            }
            let unit = typed_call!(
                crate::sky::FAMILY,
                0x0063_9780,
                crate::sky::precipitation::random_fraction(e)
            );
            e.mem
                .set_u32(at(0x60), x87_store32(x87_load32(unit.to_bits())));
            let fraction = lf(e, 0x60);
            e.mem
                .set_u32(at(0x34), x87_store32(x87_mul(lf(e, 0x40), fraction)));
            e.mem
                .set_u32(at(0x38), x87_store32(x87_mul(lf(e, 0x44), fraction)));
            e.mem
                .set_u32(at(0x3c), x87_store32(x87_mul(fraction, mf(e, 0x48))));
            let p = position.addr();
            for k in 0..3u32 {
                let value = x87_store32(x87_add(lf(e, 0x34 + 4 * k), mf(e, 0x1c + 4 * k)));
                e.mem.set_u32(at(0x40 + 4 * k), value);
                e.mem.set_u32(p.wrapping_add(4 * k), value);
            }
        }
        typed_call!(
            FAMILY,
            0x00c1_cf50,
            mesh_emitter::into_system(e, this, geometry, position, velocity)
        );
        true
    })
}
