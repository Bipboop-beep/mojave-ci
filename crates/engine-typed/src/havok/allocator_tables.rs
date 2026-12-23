use super::components::{
    component_allocate, component_allocate_2, component_allocator, component_heap_allocator,
    component_map_insert, component_raise_end, component_release_array_2,
    component_router_allocator_2,
};
use crate::native::Real;
use engine_core::x87::x87_step;

/// `$e` with `R` the running thread's x87 stack: [`crate::native::Main24`] on main (24 bits, a
/// double memory operand exact and the exponent kept until a store), `f64` on the Havok threads.
/// These functions take double constants by `FMUL QWORD` and run several steps before a store
/// (`00e0c09d`, `00e65dd8`, `00e65e07`), which `f32` steps would round and bound early.
macro_rules! x87_steps {
    ($e:expr) => {
        if crate::native::float_precision() {
            type R = crate::native::Main24;
            $e
        } else {
            type R = f64;
            $e
        }
    };
}
use engine_core::{args, entry, AbiFn, Engine, Ptr};

pub(super) fn component_copy_float(e: &mut Engine, from: u32, to: u32) {
    let bits = engine_core::x87::x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

pub(super) fn component_allocate_sized(e: &mut Engine, size: u32) -> u32 {
    const SLOT: u32 = 4;
    const FIELD_4: u32 = 4;
    let heap = component_allocator(e);
    let block = e.vcall(heap, SLOT, &args![size]).u32();
    e.mem.set_u16(
        block + FIELD_4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}

fn component_set_empty_array(e: &mut Engine, array: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const NOT_OWNED: u32 = 0x8000_0000;
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + FIELD_4, 0);
    e.mem.set_u32(array + FIELD_8, NOT_OWNED);
}

fn component_delete_object(e: &mut Engine, object: u32) {
    const SLOT: u32 = 0;
    if object != 0 {
        e.vcall(object, SLOT, &args![1u32]);
    }
}

fn component_move_node(e: &mut Engine, base: u32, destination: u32, source: u32) {
    const STEP: u32 = 4;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x7fff_fffc;
    const SHIFT: i32 = 3;
    const STRIDE: u32 = 8;
    const MASK_2: u32 = 0x8000_0003;
    let word = e.mem.u32(source);
    let target = base.wrapping_add(destination);
    if (i32::from_ne_bytes(word.to_ne_bytes())) >= 0 {
        e.mem.set_u32(target, word);
        let second = e.mem.u32(source.wrapping_add(STEP));
        e.mem.set_u32(target + FIELD_4, second);
    } else {
        e.mem.set_u32(target, word);
        let second = e.mem.u32(source.wrapping_add(STEP));
        e.mem.set_u32(target + FIELD_4, second);
        let offset =
            (((word & MASK).wrapping_add(source)).wrapping_sub(base)).wrapping_sub(destination);
        let relative = (u32::from_ne_bytes(
            ((i32::from_ne_bytes(offset.to_ne_bytes())) >> SHIFT).to_ne_bytes(),
        ))
        .wrapping_mul(STRIDE);
        e.mem.set_u32(target, relative | (word & MASK_2));
    }
}

fn component_map_construct(e: &mut Engine, map: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + FIELD_4, 0);
    e.mem.set_u32(map + FIELD_8, u32::MAX);
    let allocator = component_allocator(e);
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
}

fn component_array_ensure_capacity(e: &mut Engine, array: Ptr, wanted: i32, element_size: i32) {
    const ARGUMENT: u32 = 0xc;
    const M_CAPACITY_AND_FLAGS: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    let allocator = component_router_allocator_2(e, ARGUMENT);
    let capacity = i32::from_ne_bytes(
        (e.mem.u32(array.byte_add(M_CAPACITY_AND_FLAGS).addr()) & CAPACITY_MASK).to_ne_bytes(),
    );
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = if wanted < doubled { doubled } else { wanted };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(new_capacity),
                crate::word_as(element_size)
            )
        );
    }
}

fn component_push_word_2(e: &mut Engine, array: u32, value: u32) {
    const ARGUMENT: u32 = 0x10;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const ARGUMENT_2: u32 = 4;
    const STRIDE: u32 = 4;
    let allocator = super::simulation_operations::component_router_field(e, ARGUMENT);
    let size = e.mem.u32(array + FIELD_4);
    if size == (e.mem.u32(array + FIELD_8) & CAPACITY_MASK) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT_2)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), value);
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

fn component_push_back_pointer(e: &mut Engine, array: u32, value: u32) {
    const FIELD_8: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const STEP: u32 = 4;
    const FIELD_1: u32 = 1;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + FIELD_8) & CAPACITY_MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem.set_u32(data + (size * STEP), value);
    e.mem.set_u32(array + FIELD_4, size + FIELD_1);
}

fn component_array_push_slot(e: &mut Engine, array: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 8;
    const STRIDE: u32 = 8;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    if e.mem.u32(array + FIELD_4) == (e.mem.u32(array + FIELD_8) & MASK) {
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let size = e.mem.u32(array + FIELD_4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(STRIDE));
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
    slot
}

fn component_push_word_3(e: &mut Engine, allocator: u32, array: u32, value: u32) {
    const ARGUMENT: u32 = 4;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 4;
    super::vehicle_meshes::component_reserve_one_more(e, allocator, array, ARGUMENT);
    let size = e.mem.u32(array + FIELD_4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), value);
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

fn component_swap_bytes_at(e: &mut Engine, first: u32, second: u32) {
    let a = e.mem.u8(first);
    let b = e.mem.u8(second);
    e.mem.set_u8(first, b);
    e.mem.set_u8(second, a);
}

fn component_push_byte(e: &mut Engine, array: u32, value: u8) {
    const FIELD_8: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + FIELD_8) & CAPACITY_MASK;
    if e.mem.u32(array + FIELD_4) == capacity {
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(1u32)
            )
        );
    }
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + FIELD_4);
    e.mem.set_u8(data.wrapping_add(size), value);
    e.mem.set_u32(array + FIELD_4, size.wrapping_add(1));
}

fn component_release_array_3(e: &mut Engine, array: u32, element_size: u32) {
    const STEP: u32 = 8;
    const STEP_2: u32 = 4;
    const NOT_OWNED: u32 = 0x8000_0000;
    const SLOT: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    let allocator = component_heap_allocator(e);
    let flags = e.mem.u32(array.wrapping_add(STEP));
    e.mem.set_u32(array.wrapping_add(STEP_2), 0);
    if (flags & NOT_OWNED) == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            SLOT,
            &args![data, (flags & MASK).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array.wrapping_add(STEP), NOT_OWNED);
}

// Typed from 00d73390
pub fn hk_math_util_update_set_bottom_row(e: &mut Engine, source: u32, decomposition: u32) {
    const FRAME_BYTES: u32 = 0x40;
    const LIMIT: u32 = 0x30;
    const STRIDE: u32 = 4;
    const LIMIT_2: u32 = 0x10;
    const TRANSLATION_COLUMN: u32 = 0x0126_7e30;
    const FIELD_30: u32 = 0x30;
    e.with_stack(FRAME_BYTES, |e, matrix| {
        let matrix = matrix.addr();
        for offset in (0..LIMIT).step_by(STRIDE as usize) {
            let word = e.mem.u32(source.wrapping_add(offset));
            e.mem.set_u32(matrix + offset, word);
        }
        for offset in (0..LIMIT_2).step_by(STRIDE as usize) {
            let word = e.mem.u32(TRANSLATION_COLUMN + offset);
            e.mem.set_u32((matrix + FIELD_30) + offset, word);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00de_8f10,
            crate::havok::lifecycle::initialize_field_2c(e, crate::word_as(matrix))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00d7_3380,
            crate::dispatch::forward::forward_decompose_4x4_col_transform(
                e,
                crate::word_as(matrix),
                crate::word_as(decomposition)
            )
        );
    });
}

// Typed from 00d74420
pub fn collapse_shape_with_new_shared_data(
    e: &mut Engine,
    shape: Ptr,
    policy: Ptr,
    counters: Ptr,
    out: Ptr,
) -> u32 {
    const FRAME_BYTES: u32 = 0xc;
    let (shape, policy, counters, out) = (shape.addr(), policy.addr(), counters.addr(), out.addr());
    e.with_stack(FRAME_BYTES, |e, shared| {
        let shared = shared.addr();
        component_set_empty_array(e, shared);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_38f0, crate::havok::transform_and_triangle::hkptransformcollapseutil_agent::shared_shapes_add_shape(e,crate::word_as(shared),crate::word_as(shape)));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_4a20, crate::havok::axis_selection_helpers::support_96_elements_below_two_are_released_and_replaced_by_the_last_object::elements_below_two_are_released_and_replaced_by_the_last(e,crate::word_as(shared)));
        let collapsed = engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_39f0, crate::havok::transform_and_triangle::hkptransformcollapseutil_agent::collapse_transform_shape(e,crate::word_as(shape),crate::word_as(policy),crate::word_as(shared),crate::word_as(counters)); registers shape, policy, shared, counters)
            .u32();
        e.mem.set_u32(out, collapsed);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_4aa0, crate::havok::transform_and_triangle::hkptransformcollapseutil_agent::shared_shapes_clear(e,crate::word_as(shared)));
    });
    0
}

// Typed from 00d75440
pub fn hkgp_convex_hull_get_sphericity(e: &mut Engine, this: Ptr) -> f32 {
    const SPHERICITY_EXPONENT: u32 = 0x010d_35e8;
    const SPHERICITY_FACTOR: u32 = 0x010d_35e0;
    let volume = e.inline_helper().call(0x00d7_52e0, &args![this]).f32();
    let exponent = e.mem.f64(SPHERICITY_EXPONENT);
    let power = crate::native::to_float(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_9b00,
        crate::crt::math_a::ci_pow(e, f64::from(engine_core::x87::x87_quiet(volume)), exponent)
    ));
    let factor = e.mem.f64(SPHERICITY_FACTOR);
    let numerator = (x87_step(f64::from(engine_core::x87::x87_quiet(power))) * factor).value();
    let area = e.inline_helper().call(0x00d7_5390, &args![this]).f32();
    engine_core::x87::x87_quiet(
        (x87_step(numerator) / f64::from(engine_core::x87::x87_quiet(area))).single(),
    )
}

// Typed from 00d79f90
pub fn hk_array_invoke_frame_bytes(
    e: &mut Engine,
    hull: Ptr,
    points: Ptr,
    clusters: Ptr,
    out: Ptr,
    radius: f32,
) {
    const FRAME_BYTES: u32 = 8;
    const SPLIT_TOLERANCE: u32 = 0x0106_c288;
    e.inline_helper().call(
        0x00d7_9ab0,
        &args![hull, points, clusters, engine_core::x87::x87_quiet(radius)],
    );
    let clone = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_6cf0,
        crate::havok::operations::hkgp_convex_hull_clone(e, crate::word_as(hull))
    ))
    .ptr::<()>();
    e.with_stack(FRAME_BYTES, |e, config| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_4d90,
            crate::havok::components::hkgpconvexhull_construct(e, crate::word_as(config))
        );
        let margin = -engine_core::x87::x87_quiet(radius);
        e.inline_helper()
            .call(0x00d7_8720, &args![clone, margin, config]);
    });
    let tolerance = engine_core::x87::x87_quiet(e.mem.f32(SPLIT_TOLERANCE));
    e.inline_helper()
        .call(0x00d7_9580, &args![clone, clusters, out, tolerance]);
    component_delete_object(e, clone.addr());
}

// Typed from 00d7a4b0
pub fn hk_pseudo_random_generator_get_random_vector11(e: &mut Engine, this: Ptr, out: Ptr) {
    const RANDOM_SCALE: u32 = 0x0102_29c0;
    const RANDOM_TWO: u32 = 0x0101_1590;
    const COUNT: u32 = 4;
    const FIELD_4: u32 = 4;
    const STRIDE: u32 = 0x0019_660d;
    const STEP: u32 = 0x3c6e_f35f;
    const RANDOM_UNSIGNED_FIX: u32 = 0x0109_9378;
    const VALUE: u32 = 4;
    let scale = e.mem.f64(RANDOM_SCALE);
    let two = e.mem.f64(RANDOM_TWO);
    for lane in 0..COUNT {
        let state = ((e.mem.u32(this.addr() + FIELD_4)).wrapping_mul(STRIDE)).wrapping_add(STEP);
        e.mem.set_u32(this.addr() + FIELD_4, state);
        let mut value = f64::from(i32::from_ne_bytes(state.to_ne_bytes()));
        if (i32::from_ne_bytes(state.to_ne_bytes())) < 0 {
            value += {
                let fld_value = e.mem.f32(RANDOM_UNSIGNED_FIX);
                f64::from(engine_core::x87::x87_quiet(fld_value))
            };
        }
        let unit = (x87_step(value) * scale).single();
        let drawn =
            ((x87_step(f64::from(engine_core::x87::x87_quiet(unit))) * two) - 1.0f64).single();
        e.mem.set_f32(out.addr() + VALUE * lane, drawn);
    }
}

// Typed from 00d7ce20
pub fn hkgp_convex_hull_impl_destruct(e: &mut Engine, this: Ptr) {
    const DATA_OFFSET: u32 = 0x60;
    const SIZE_OFFSET: u32 = 0x64;
    const CAPACITY_OFFSET: u32 = 0x68;
    const ELEMENT_SIZE: u32 = 0x30;
    const DATA_OFFSET_2: u32 = 0x54;
    const SIZE_OFFSET_2: u32 = 0x58;
    const CAPACITY_OFFSET_2: u32 = 0x5c;
    const ELEMENT_SIZE_2: u32 = 0x10;
    const DATA_OFFSET_3: u32 = 0x48;
    const SIZE_OFFSET_3: u32 = 0x4c;
    const CAPACITY_OFFSET_3: u32 = 0x50;
    const ELEMENT_SIZE_3: u32 = 0x40;
    const FIELD_10: u32 = 0x10;
    const MASK: u32 = 0x3fff_ffff;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    const MESH_VTABLE: u32 = 0x010d_36cc;
    const FIELD_30: u32 = 0x30;
    const FIELD_18: u32 = 0x18;
    const HULL_BASE_VTABLE: u32 = 0x0102_e388;
    let at = this.addr();
    e.inline_helper().call(0x00d7_ac40, &args![this, 0u8]);
    for (data_offset, size_offset, capacity_offset, element_size) in [
        (DATA_OFFSET, SIZE_OFFSET, CAPACITY_OFFSET, ELEMENT_SIZE),
        (
            DATA_OFFSET_2,
            SIZE_OFFSET_2,
            CAPACITY_OFFSET_2,
            ELEMENT_SIZE_2,
        ),
        (
            DATA_OFFSET_3,
            SIZE_OFFSET_3,
            CAPACITY_OFFSET_3,
            ELEMENT_SIZE_3,
        ),
    ] {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let capacity = e.mem.u32(at + capacity_offset);
        e.mem.set_u32(at + size_offset, 0);
        if (i32::from_ne_bytes(capacity.to_ne_bytes())) >= 0 {
            let data = e.mem.u32(at + data_offset);
            let bytes = (capacity & MASK).wrapping_mul(element_size);
            e.vcall(allocator, SLOT, &args![data, bytes]);
        }
        e.mem.set_u32(at + data_offset, 0);
        e.mem.set_u32(at + capacity_offset, RECORD);
    }
    e.mem.set_u32(at + FIELD_10, MESH_VTABLE);
    e.inline_helper()
        .call(0x00d7_c250, &args![Ptr::<()>::new(at + FIELD_30)]);
    e.inline_helper()
        .call(0x00d7_c8d0, &args![Ptr::<()>::new(at + FIELD_30)]);
    e.inline_helper()
        .call(0x00d7_c200, &args![Ptr::<()>::new(at + FIELD_18)]);
    e.inline_helper()
        .call(0x00d7_c850, &args![Ptr::<()>::new(at + FIELD_18)]);
    e.mem.set_u32(at + FIELD_10, HULL_BASE_VTABLE);
}

// Typed from 00d7f6a0
pub fn hkgp_convex_hull_impl_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_10: u32 = 0x10;
    const MESH_VTABLE: u32 = 0x010d_36cc;
    const FIELD_16: u32 = 0x16;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_20: u32 = 0x20;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_40: u32 = 0x40;
    const FIELD_48: u32 = 0x48;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const FIELD_58: u32 = 0x58;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_60: u32 = 0x60;
    const FIELD_64: u32 = 0x64;
    const FIELD_68: u32 = 0x68;
    const IMPLEMENTATION_COUNTER: u32 = 0x0126_914c;
    const FIELD_1B0: u32 = 0x1b0;
    let at = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d7_4d40,
        crate::havok::components::hkgp_convex_hull_build_config_build_config(
            e,
            crate::word_as(this)
        )
    );
    e.mem.set_u32(at + FIELD_10, MESH_VTABLE);
    e.mem.set_u16(at + FIELD_16, 1);
    for (offset, value) in [
        (FIELD_18, 0),
        (FIELD_1C, 0),
        (FIELD_24, 0),
        (FIELD_28, 0),
        (FIELD_20, RECORD),
        (FIELD_30, 0),
        (FIELD_34, 0),
        (FIELD_38, RECORD),
        (FIELD_3C, 0),
        (FIELD_40, 0),
        (FIELD_48, 0),
        (FIELD_4C, 0),
        (FIELD_50, RECORD),
        (FIELD_54, 0),
        (FIELD_58, 0),
        (FIELD_5C, RECORD),
        (FIELD_60, 0),
        (FIELD_64, 0),
        (FIELD_68, RECORD),
    ] {
        e.mem.set_u32(at + offset, value);
    }
    let number = e
        .call(0x00fd_f1ec, &args![IMPLEMENTATION_COUNTER, 1u32])
        .u32();
    e.mem.set_u32(at + FIELD_1B0, number);
    e.inline_helper()
        .call(0x00d7_ac40, &args![Ptr::<()>::new(at), 0u8]);
    Ptr::<()>::new(at)
}

// Typed from 00d84b70
pub fn point_to_plane_is_valid(e: &mut Engine, this: Ptr, valid: u32) -> u32 {
    const FRAME_BYTES: u32 = 8;
    const ORTHONORMAL_EPSILON: u32 = 0x0101_7d00;
    const ROTATION: u32 = 0x20;
    const FIELD_2: u32 = 2;
    const BASIS: u32 = 0x60;
    const FIELD_3: u32 = 3;
    let data = this.addr();
    let ok = e.with_stack(FRAME_BYTES, |e, scratch| {
        let result = scratch.addr();
        let epsilon = engine_core::x87::x87_quiet(e.mem.f32(ORTHONORMAL_EPSILON));
        let got = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2e70, crate::havok::world_utilities::hkrotation_state::hk_rotation_is_orthonormal(e,crate::word_as(data + ROTATION),crate::word_as(result + FIELD_2),crate::word_as(epsilon.to_bits())); registers data + ROTATION, result + FIELD_2, epsilon.to_bits())
            .u32();
        if e.mem.u8(got) == 0 {
            return false;
        }
        let epsilon = engine_core::x87::x87_quiet(e.mem.f32(ORTHONORMAL_EPSILON));
        let got = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2e70, crate::havok::world_utilities::hkrotation_state::hk_rotation_is_orthonormal(e,crate::word_as(data + BASIS),crate::word_as(result + FIELD_3),crate::word_as(epsilon.to_bits())); registers data + BASIS, result + FIELD_3, epsilon.to_bits())
            .u32();
        e.mem.u8(got) != 0
    });
    e.mem.set_u8(valid, u8::from(ok));
    valid
}

// Typed from 00d84bd0
pub fn hkpconstraintdatacloningutil_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD: u32 = 0x010d_37e4;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const VALUE: u16 = 2;
    const FIELD_A0: u32 = 0xa0;
    const VALUE_2: u16 = 7;
    const LIMIT: u32 = 0x20;
    const LIMIT_2: u32 = 0xa0;
    const STRIDE: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const FIELD_34: u32 = 0x34;
    const FIELD_48: u32 = 0x48;
    const FIELD_60: u32 = 0x60;
    const FIELD_74: u32 = 0x74;
    const FIELD_88: u32 = 0x88;
    const FIELD_A2: u32 = 0xa2;
    let at = this.addr();
    e.mem.set_u32(at, RECORD);
    e.mem.set_u16(at + FIELD_6, 1);
    e.mem.set_u32(at + FIELD_8, 0);
    e.mem.set_u16(at + FIELD_10, VALUE);
    e.mem.set_u16(at + FIELD_A0, VALUE_2);
    for offset in (LIMIT..LIMIT_2).step_by(STRIDE as usize) {
        e.mem.set_u32(at + offset, 0);
    }
    for offset in [FIELD_20, FIELD_34, FIELD_48, FIELD_60, FIELD_74, FIELD_88] {
        e.mem.set_f32(at + offset, 1.0f32);
    }
    e.mem.set_u8(at + FIELD_A2, 0);
    this
}

// Typed from 00d85a20
pub fn hkp_limited_hinge_constraint_data_atoms_assign(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) -> Ptr {
    const LIMIT: u32 = 0x90;
    const LIMIT_2: u32 = 0xc8;
    const STRIDE: u32 = 4;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_5300, crate::havok::axis_selection_helpers::support_96_locators_follow_both_kinds_of_wrapper_sdk::record_copy_moves_the_word_and_eight_vectors(e,crate::word_as(this),crate::word_as(source)));
    for offset in (LIMIT..=LIMIT_2).step_by(STRIDE as usize) {
        let word = e.mem.u32(source.addr() + offset);
        e.mem.set_u32(this.addr() + offset, word);
    }
    this
}

// Typed from 00d85af0
pub fn hkpconstraintdatacloningutil_initialize(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const LIMIT: u32 = 0x90;
    const LIMIT_2: u32 = 0xbc;
    const STRIDE: u32 = 4;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_5300, crate::havok::axis_selection_helpers::support_96_locators_follow_both_kinds_of_wrapper_sdk::record_copy_moves_the_word_and_eight_vectors(e,crate::word_as(this),crate::word_as(source)));
    for offset in (LIMIT..=LIMIT_2).step_by(STRIDE as usize) {
        let word = e.mem.u32(source.addr() + offset);
        e.mem.set_u32(this.addr() + offset, word);
    }
    this
}

// Typed from 00d85ba0
pub fn hkpconstraintdatacloningutil_initialize_2(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const FIELD_90: u32 = 0x90;
    const FIELD_92: u32 = 0x92;
    const FIELD_94: u32 = 0x94;
    const FIELD_96: u32 = 0x96;
    const LIMIT: u32 = 0xa0;
    const LIMIT_2: u32 = 0xd0;
    const STRIDE: u32 = 4;
    const FIELD_D0: u32 = 0xd0;
    const FIELD_D4: u32 = 0xd4;
    const FIELD_D8: u32 = 0xd8;
    const LIMIT_3: u32 = 0xe0;
    const LIMIT_4: u32 = 0x12c;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_5300, crate::havok::axis_selection_helpers::support_96_locators_follow_both_kinds_of_wrapper_sdk::record_copy_moves_the_word_and_eight_vectors(e,crate::word_as(this),crate::word_as(source)));
    let (to, from) = (this.addr(), source.addr());
    let word = e.mem.u16(from + FIELD_90);
    e.mem.set_u16(to + FIELD_90, word);
    let byte = e.mem.u8(from + FIELD_92);
    e.mem.set_u8(to + FIELD_92, byte);
    let word = e.mem.u16(from + FIELD_94);
    e.mem.set_u16(to + FIELD_94, word);
    let word = e.mem.u16(from + FIELD_96);
    e.mem.set_u16(to + FIELD_96, word);
    for offset in (LIMIT..LIMIT_2).step_by(STRIDE as usize) {
        let value = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, value);
    }
    for offset in [FIELD_D0, FIELD_D4, FIELD_D8] {
        let value = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, value);
    }
    for offset in (LIMIT_3..=LIMIT_4).step_by(STRIDE as usize) {
        let value = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, value);
    }
    this
}

// Typed from 00d86470
pub fn hk_point_to_path_constraint_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const DATA_SIZE: u32 = 0xb0;
    let (word, saved) = super::actions::enter_scope(e);
    if (e.mem.u32(this.addr() + FIELD_4)) == 0 {
        let block = component_allocate_sized(e, DATA_SIZE);
        let data = e
            .call(0x00de_e750, &engine_core::args![block])
            .ptr::<()>()
            .addr();
        e.mem.set_u32(this.addr() + FIELD_4, data);
    }
    e.mem.set_u32(word, saved);
    DATA_SIZE
}

// Typed from 00d92510
pub fn hkp_simple_contact_constraint_atom_util_allocate_atom(
    e: &mut Engine,
    count: u32,
    user_datas_a: u32,
    user_datas_b: u32,
    max_points: u32,
) -> Ptr {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x14;
    const STEP_2: u32 = 0x20;
    const STEP_3: u32 = 0x3f;
    const MASK: u32 = 0xffff_fff0;
    const SLOT: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_9: u32 = 9;
    const FIELD_2: u32 = 2;
    const FIELD_6: u32 = 6;
    const FIELD_A: u32 = 0xa;
    const FIELD_12: u32 = 0x12;
    const VALUE: u16 = 3;
    const FIELD_10: u32 = 0x10;
    const LIMIT: u32 = 0x14;
    const LIMIT_2: u32 = 0x30;
    const VALUE_2: u16 = 0x16;
    const FIELD_4: u32 = 4;
    let striding = user_datas_a
        .wrapping_add(user_datas_b)
        .wrapping_mul(STRIDE)
        .wrapping_add(STEP);
    let size = striding
        .wrapping_add(STEP_2)
        .wrapping_mul(count)
        .wrapping_add(STEP_3)
        & MASK;
    let allocator = component_allocator(e);
    let rounded = e
        .inline_helper()
        .call(0x00d9_2440, &args![i32::from_ne_bytes(size.to_ne_bytes())])
        .i32();
    let atom = e.vcall(allocator, SLOT, &args![rounded]).u32();
    e.mem.set_u8(atom + FIELD_8, user_datas_a.to_le_bytes()[0]);
    e.mem.set_u16(
        atom + FIELD_C,
        u16::from_le_bytes([max_points.to_le_bytes()[0], max_points.to_le_bytes()[1]]),
    );
    e.mem.set_u8(atom + FIELD_9, user_datas_b.to_le_bytes()[0]);
    e.mem.set_u16(
        atom + FIELD_2,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        atom + FIELD_6,
        u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]]),
    );
    e.mem.set_u8(atom + FIELD_A, striding.to_le_bytes()[0]);
    e.mem.set_u16(atom + FIELD_12, VALUE);
    e.mem.set_u16(atom + FIELD_10, 0);
    for offset in (LIMIT..LIMIT_2).step_by(STRIDE as usize) {
        e.mem.set_u32(atom + offset, 0);
    }
    e.mem.set_u16(atom, VALUE_2);
    e.mem.set_u16(atom + FIELD_4, 0);
    Ptr::<()>::new(atom)
}

// Typed from 00d96530
pub fn hkp_agent_sector_header_allocate(e: &mut Engine, count: i32, size: u32) -> Ptr {
    const STEP: i32 = 4;
    const FIELD_C: i32 = 0xc;
    const SHIFT: u32 = 4;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_20: u32 = 0x20;
    const OFFSET_5: u32 = 0xc;
    const VALUE: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const VALUE_2: u32 = 0x10;
    let block = component_allocate_2(
        e,
        u32::from_ne_bytes(
            ((i32::from(i16::from_le_bytes([
                count.to_le_bytes()[0],
                count.to_le_bytes()[1],
            ])) * STEP)
                + FIELD_C)
                .to_ne_bytes(),
        ),
    );
    let sector_size = size << SHIFT;
    e.mem
        .set_u32(block + FIELD_4, u32::from_ne_bytes(count.to_ne_bytes()));
    e.mem
        .set_u32(block, u32::from_ne_bytes(count.to_ne_bytes()));
    e.mem.set_u32(block + FIELD_8, sector_size + FIELD_20);
    for index in 0..u32::from_ne_bytes(count.max(0).to_ne_bytes()) {
        let sector = component_allocate_2(e, sector_size + FIELD_20);
        e.mem.set_u32((block + OFFSET_5) + VALUE * index, sector);
        if sector != 0 {
            let header = sector + FIELD_10;
            e.mem.set_u32(header, VALUE_2);
            e.mem.set_u32(header + FIELD_4, 0);
            e.mem.set_u32(header + FIELD_8, sector_size);
        }
    }
    Ptr::<()>::new(block)
}

// Typed from 00d983f0
pub fn hkp_kd_tree_world_linear_caster_has_hit(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const HIT_FRACTION: u32 = 4;
    let record = e.mem.u32(this.addr() + FIELD_C);
    let found = 1.0f32 > e.mem.f32(record + HIT_FRACTION);
    e.mem.set_u8(out.addr(), u8::from(found));
    out
}

// Typed from 00d9a260
pub fn destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const STEP: u32 = 4;
    const FIELD_4: u32 = 4;
    const VTABLE_FIRST_BASE: u32 = 0x010c_cfac;
    const DESTROYED_VTABLE: u32 = 0x010c_cfa0;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 8;
    const ARGUMENT: u32 = 0x20;
    let base = this.addr().wrapping_sub(STEP);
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

// Typed from 00d9d950
pub fn hk_kd_tree_building_utils_complete_distributed_build(
    e: &mut Engine,
    tree: Ptr,
    count: i32,
    bounds: Ptr,
    offsets: Ptr,
) {
    const LIMIT: i32 = 8;
    const ARGUMENT: u32 = 0x20;
    const STEP: u32 = 0x40;
    const STEP_2: u32 = 8;
    const ARGUMENT_2: u32 = 0x28;
    const STRIDE: u32 = 8;
    const FIELD_4: u32 = 4;
    const ARGUMENT_3: u32 = 0x30;
    const FIELD_8: u32 = 8;
    const ARGUMENT_4: u32 = 0x38;
    const FIELD_C: u32 = 0xc;
    if count >= LIMIT {
        let base = e.mem.u32(tree.addr());
        component_move_node(e, base, ARGUMENT, base.wrapping_add(STEP));
        let mut slot = e.mem.u32(offsets.addr()).wrapping_add(STEP_2);
        component_move_node(
            e,
            base,
            ARGUMENT_2,
            base.wrapping_add(slot.wrapping_mul(STRIDE)),
        );
        slot = slot.wrapping_add(e.mem.u32(offsets.addr() + FIELD_4));
        component_move_node(
            e,
            base,
            ARGUMENT_3,
            base.wrapping_add(slot.wrapping_mul(STRIDE)),
        );
        slot = slot.wrapping_add(e.mem.u32(offsets.addr() + FIELD_8));
        component_move_node(
            e,
            base,
            ARGUMENT_4,
            base.wrapping_add(slot.wrapping_mul(STRIDE)),
        );
    }
    if bounds.addr() != 0 {
        let b = bounds.addr();
        let mut high = e.mem.i32(b + FIELD_8);
        if high <= e.mem.i32(b + FIELD_C) {
            high = e.mem.i32(b + FIELD_C);
        }
        let mut low = e.mem.i32(b);
        if low <= e.mem.i32(b + FIELD_4) {
            low = e.mem.i32(b + FIELD_4);
        }
        if low <= high {
            low = high;
        }
        e.mem.set_i32(tree.addr() + FIELD_C, low);
    }
}

// Typed from 00d9fbb0
pub fn hkp_default_toi_resource_mgr_begin_toi_and_setup_resources(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    _unused_2: u32,
    record: Ptr,
) -> u32 {
    const FRAME_BYTES: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_8: u32 = 8;
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const COUNTER_START: u32 = 0x3e8;
    const FIELD_10: u32 = 0x10;
    const VALUE: u32 = 3;
    const FIELD_14: u32 = 0x14;
    const VALUE_2: u32 = 4;
    let (me, record) = (this.addr(), record.addr());
    e.with_stack(FRAME_BYTES, |e, scratch| {
        e.mem.set_u32(scratch.addr(), first);
        let flag = e
            .call(0x00d9_fb40, &args![this, scratch, first])
            .ptr::<()>();
        if e.mem.u8(flag.addr()) == 0 {
            return 1;
        }
        let start = e.mem.u32(me + FIELD_C);
        e.mem.set_u32(record + FIELD_1C, start);
        e.mem.set_u32(me + FIELD_8, start);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_18);
        e.mem.set_u32(scratch.addr(), start);
        let buffer = e.vcall(allocator, SLOT, &args![scratch.addr()]).u32();
        let size = e.mem.u32(scratch.addr());
        e.mem.set_u32(me + FIELD_8, size);
        e.mem.set_u32(record + FIELD_18, buffer);
        for offset in [FIELD_8, FIELD_C, FIELD_4] {
            e.mem.set_u32(record + offset, COUNTER_START);
        }
        e.mem.set_u32(record + FIELD_10, VALUE);
        e.mem.set_u32(record + FIELD_14, VALUE_2);
        e.mem.set_u32(record, VALUE);
        0
    })
}

// Typed from 00da0ba0
pub fn get_offset_2(e: &mut Engine, out: u32, words: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let first = e.mem.u32(words);
    let second = e.mem.u32(words + FIELD_4);
    let same = (first == second)
        || ({
            let third = e.mem.u32(words + FIELD_8);
            (first == third) || (second == third)
        });
    e.mem.set_u8(out, u8::from(same));
    out
}

// Typed from 00da30d0
pub fn hk_bsd_socket_listen(e: &mut Engine, this: Ptr, port: u32) -> u32 {
    const FRAME_BYTES: u32 = 0x3b4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_28: u32 = 0x28;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_1B4: u32 = 0x1b4;
    const VALUE: u16 = 2;
    const FIELD_4: u32 = 4;
    const FIELD_2: u32 = 2;
    const HANDLE: u32 = 0x20;
    const ARGUMENT: u32 = 0xffff;
    const ARGUMENT_2: u32 = 4;
    const ARGUMENT_3: u32 = 0x10;
    const ARGUMENT_4: u32 = 2;
    const ARGUMENT_5: u32 = 0x100;
    const ARGUMENT_6: u32 = 0x200;
    const TEXT_LISTENING: u32 = 0x010d_505c;
    const TEXT_PORT: u32 = 0x010d_5070;
    const REPORT_SINK: u32 = 0x0126_8360;
    const SLOT: u32 = 0xc;
    const SOURCE_FILE: u32 = 0x010d_4fdc;
    const ARGUMENT_7: u32 = 0x16c;
    const SLOT_2: u32 = 0x10;
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_2de0,
        crate::havok::methods::open_bsd_socket(e, crate::word_as(this))
    ) {
        return 1;
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        let option = frame + FIELD_8;
        let address = frame + FIELD_C;
        let builder = frame + FIELD_1C;
        let string_buf = frame + FIELD_28;
        let host_name = frame + FIELD_B4;
        let message = frame + FIELD_1B4;
        e.mem.set_u16(address, VALUE);
        e.mem.set_u32(address + FIELD_4, 0);
        let network_port = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ee_6d74, crate::dispatch::forward::forward_53(e, crate::word_as(port)); words port);
        e.mem.set_u16(address + FIELD_2, network_port);
        e.mem.set_u32(option, 1);
        let handle = e.mem.u32(this.addr() + HANDLE);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ee_6d9e, crate::dispatch::forward::forward_59(e, crate::word_as(handle), crate::word_as(ARGUMENT), crate::word_as(ARGUMENT_2), crate::word_as(option), crate::word_as(ARGUMENT_2)));
        let handle = e.mem.u32(this.addr() + HANDLE);
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ee_6d98, crate::dispatch::forward::forward_58(e, crate::word_as(handle), crate::word_as(address), crate::word_as(ARGUMENT_3)))
            != (-1)
        {
            let handle = e.mem.u32(this.addr() + HANDLE);
            if engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ee_6d92, crate::dispatch::forward::forward_57(e, crate::word_as(handle), crate::word_as(ARGUMENT_4))) != (-1) {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_bd80, crate::havok::binary_serialization::hkbasesystem_group::string_buffer_construction_points_at_its_own_storage_and_holds_one_zero_byte(e,crate::word_as(string_buf)));
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00ee_6d8c, crate::dispatch::forward::forward_56(e, crate::word_as(host_name), crate::word_as(ARGUMENT_5)));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_1c10, crate::havok::streams_and_strings::hkstringbuf_dispatch::hk_string_buf_operator_assign(e,crate::word_as(string_buf),crate::word_as(host_name)));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1600, crate::havok::methods::hk_err_stream_construct(e, crate::word_as(builder), crate::word_as(message), crate::word_as(ARGUMENT_6)));
                let text = engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_01c0, crate::havok::operations::hkostream_query_offset(e, crate::word_as(builder), crate::word_as(TEXT_LISTENING))).addr();
                let text = engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_05f0, crate::havok::methods::hkostream_get_offset_2(e, crate::word_as(text), crate::word_as(string_buf))).addr();
                let text = engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_01c0, crate::havok::operations::hkostream_query_offset(e, crate::word_as(text), crate::word_as(TEXT_PORT))).addr();
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_0280, crate::havok::display_streams::insert_signed_word(e, crate::word_as(text), crate::word_as(port)));
                let sink = e.mem.u32(REPORT_SINK);
                e.vcall(
                    sink,
                    SLOT,
                    &args![0u32, u32::MAX, message, SOURCE_FILE, ARGUMENT_7],
                );
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_00e0, crate::havok::methods::hk_ostream_destruct(e, crate::word_as(builder)));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_bd40, crate::havok::inertia_vectors::hkbasesystem_clear(e, crate::word_as(string_buf)));
                return 0;
            }
        }
        e.vcall(this.addr(), SLOT_2, &args![]);
        1
    })
}

// Typed from 00dbc670
pub fn hk_binary_packfile_writer_hk_binary_packfile_writer(e: &mut Engine, this: Ptr) -> Ptr {
    const WRITER_VTABLE: u32 = 0x010d_65bc;
    const CLASS_NAMES_TAG_POINTER: u32 = 0x011b_7a7c;
    const CLASS: u32 = 0x0126_cae8;
    const CLASS_2: u32 = 0x0126_ca58;
    const CLASS_3: u32 = 0x0126_cab8;
    const CLASS_4: u32 = 0x0126_ca88;
    const TYPES_TAG_POINTER: u32 = 0x011b_7aec;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_e4d0,
        crate::havok::allocator_tables::hkp_packfile_writer_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), WRITER_VTABLE);
    let tag = e.mem.u32(CLASS_NAMES_TAG_POINTER);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_def0,
        crate::havok::operations::hkp_packfile_writer_add_section(
            e,
            crate::word_as(this),
            crate::word_as(tag)
        )
    );
    for class in [CLASS, CLASS_2, CLASS_3, CLASS_4] {
        let tag = e.mem.u32(TYPES_TAG_POINTER);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_df30,
            crate::havok::operations::hkp_packfile_writer_set_section_for_class(
                e,
                crate::word_as(this),
                crate::word_as(class),
                crate::word_as(tag)
            )
        );
    }
    this
}

// Typed from 00dbe4d0
pub fn hkp_packfile_writer_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const PACKFILE_WRITER_VTABLE: u32 = 0x010d_6708;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const NOT_OWNED: u32 = 0x8000_0000;
    const FIELD_14: u32 = 0x14;
    const FIELD_20: u32 = 0x20;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_38: u32 = 0x38;
    const FIELD_48: u32 = 0x48;
    const FIELD_58: u32 = 0x58;
    const FIELD_64: u32 = 0x64;
    const FIELD_68: u32 = 0x68;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_70: u32 = 0x70;
    const FIELD_88: u32 = 0x88;
    const FIELD_80: u32 = 0x80;
    const FIELD_84: u32 = 0x84;
    const FIELD_8C: u32 = 0x8c;
    const FIELD_90: u32 = 0x90;
    const FIELD_94: u32 = 0x94;
    const FIELD_98: u32 = 0x98;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_A8: u32 = 0xa8;
    const FIELD_B8: u32 = 0xb8;
    const CLASS_OBJECT_A: u32 = 0x0126_cab8;
    const CLASS_OBJECT_B: u32 = 0x0126_ca58;
    const CLASS_OBJECT_C: u32 = 0x0126_cae8;
    let base = this.addr();
    e.mem.set_u32(base, PACKFILE_WRITER_VTABLE);
    e.mem.set_u16(base + FIELD_6, 1);
    e.mem.set_u32(base + FIELD_8, 0);
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + FIELD_10, NOT_OWNED);
    component_map_construct(e, base + FIELD_14);
    component_map_construct(e, base + FIELD_20);
    component_map_construct(e, base + FIELD_2C);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(base + FIELD_38),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(base + FIELD_48),
            0u32
        )
    );
    component_map_construct(e, base + FIELD_58);
    e.mem.set_u32(base + FIELD_64, 0);
    e.mem.set_u32(base + FIELD_68, 0);
    e.mem.set_u32(base + FIELD_6C, NOT_OWNED);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(base + FIELD_70),
            0u32
        )
    );
    e.mem.set_u32(base + FIELD_88, NOT_OWNED);
    e.mem.set_u32(base + FIELD_80, 0);
    e.mem.set_u32(base + FIELD_84, 0);
    e.mem.set_u32(base + FIELD_8C, u32::MAX);
    e.mem.set_u32(base + FIELD_90, u32::MAX);
    e.mem.set_u32(base + FIELD_94, 0);
    e.mem.set_u32(base + FIELD_98, 0);
    component_map_construct(e, base + FIELD_9C);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7790,
        crate::havok::components::hk_cached_hash_map_hk_cached_hash_map(
            e,
            crate::word_as(base + FIELD_A8),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dc_9e70,
        crate::havok::methods::clear(e, crate::word_as(base + FIELD_B8))
    );
    for class_object in [CLASS_OBJECT_A, CLASS_OBJECT_B, CLASS_OBJECT_C] {
        component_map_insert(e, base + FIELD_14, class_object, u32::MAX);
    }
    this
}

// Typed from 00dbebe0
pub fn writer_listener_cache_get_cached_data_object(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    object: Ptr,
) -> Ptr {
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const HANDLES: u32 = 4;
    const OBJECTS: u32 = 0x10;
    const STRIDE: u32 = 4;
    if (((Ptr::<()>::new(e.mem.u32(this.addr()))).addr()) != 0)
        && (engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a980, crate::havok::hkdataobject_b::hk_data_object_is_null(e, crate::word_as(object)); registers object).u32() == 0)
    {
        let found = e.with_stack(FRAME_BYTES, |e, handle| {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a810, crate::havok::hkdataobject_a::hk_data_object_get_handle(e, crate::word_as(object), crate::word_as(handle)));
            let (low, high) = (e.mem.u32(handle.addr()), e.mem.u32(handle.addr() + FIELD_4));
            e.inline_helper().call(
                0x00db_e8c0,
                &args![this.byte_add(HANDLES), low, high, u32::MAX],
            )
            .u32()
        });
        if found != u32::MAX {
            let objects = this.byte_add(OBJECTS);
            let data = (Ptr::<()>::new(e.mem.u32(objects.addr()))).addr();
            let cached = e.mem.u32(data.wrapping_add(found.wrapping_mul(STRIDE)));
            let implementation = e.mem.u32(cached);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a760, crate::havok::hkdataobject_a::hk_data_object_constructor(e, crate::word_as(out), crate::word_as(implementation)));
            return out;
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_a780,
        crate::havok::hkdataobject_a::hk_data_object_constructor_ov2(
            e,
            crate::word_as(out),
            crate::word_as(object)
        )
    );
    out
}

// Typed from 00dbedd0
pub fn writer_listener_cache_call_listener_and_cache(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    object: Ptr,
) -> Ptr {
    const FRAME_BYTES: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const HANDLES: u32 = 4;
    const OBJECTS: u32 = 0x10;
    const STRIDE: u32 = 4;
    const SLOT: u32 = 0xc;
    const MASK: u32 = 0xff;
    const M_SIZE: u32 = 4;
    const ARGUMENT: u32 = 0x10;
    const FIELD_10: u32 = 0x10;
    const SLOT_2: u32 = 4;
    const ARGUMENT_2: u32 = 4;
    const ARGUMENT_3: u32 = 0xc;
    const M_CAPACITY_AND_FLAGS: u32 = 8;
    const CAPACITY_MASK: u32 = 0x3fff_ffff;
    let listener = (Ptr::<()>::new(e.mem.u32(this.addr()))).addr();
    if (listener != 0) && (engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a980, crate::havok::hkdataobject_b::hk_data_object_is_null(e, crate::word_as(object)); registers object).u32() == 0) {
        let accepted = e.with_stack(FRAME_BYTES, |e, block| {
            let handle = block.addr();
            let replacement = block.addr() + FIELD_8;
            engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a810, crate::havok::hkdataobject_a::hk_data_object_get_handle(e, crate::word_as(object), crate::word_as(handle)));
            let (low, high) = (e.mem.u32(handle), e.mem.u32(handle + FIELD_4));
            let handles = this.byte_add(HANDLES);
            let found = e.inline_helper().call(0x00db_e8c0, &args![handles, low, high, u32::MAX])
                .u32();
            if found != u32::MAX {
                let objects = this.byte_add(OBJECTS);
                let data = (Ptr::<()>::new(e.mem.u32(objects.addr()))).addr();
                let cached = e.mem.u32(data.wrapping_add(found.wrapping_mul(STRIDE)));
                let implementation = e.mem.u32(cached);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a760, crate::havok::hkdataobject_a::hk_data_object_constructor(e, crate::word_as(out), crate::word_as(implementation)));
                return true;
            }
            e.vcall(listener, SLOT, &args![replacement, object]);
            if (engine_core::typed_call!(crate::havok::FAMILY, 0x00db_af90, crate::havok::hkdataobject_d::object_not_equal(e, crate::word_as(replacement), crate::word_as(object)); registers replacement, object).u32() & MASK) != 0 {
                let objects = this.byte_add(OBJECTS);
                let count = e.mem.i32(objects.byte_add(M_SIZE).addr());
                let allocator = component_router_allocator_2(e, ARGUMENT);
                e.inline_helper().call(
                    0x00db_e810,
                    &args![
                        handles,
                        Ptr::<()>::new(allocator),
                        low,
                        high,
                        u32::from_ne_bytes(count.to_ne_bytes())
                    ],
                );
                let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                let heap = e.mem.u32(router + FIELD_10);
                let copy = e.vcall(heap, SLOT_2, &args![ARGUMENT_2]).u32();
                let element = if copy != 0 {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a780, crate::havok::hkdataobject_a::hk_data_object_constructor_ov2(e, crate::word_as(copy), crate::word_as(replacement))).addr()
                } else {
                    0u32
                };
                let grow_allocator = component_router_allocator_2(e, ARGUMENT_3);
                let size = e.mem.i32(objects.byte_add(M_SIZE).addr());
                let capacity =
                    e.mem.u32(objects.byte_add(M_CAPACITY_AND_FLAGS).addr()) & CAPACITY_MASK;
                if u32::from_ne_bytes(size.to_ne_bytes()) == capacity {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_0940, crate::havok::world::reserve_more(e, crate::word_as(grow_allocator), crate::word_as(objects), crate::word_as(ARGUMENT_2)));
                }
                let size = e.mem.i32(objects.byte_add(M_SIZE).addr());
                let data = (Ptr::<()>::new(e.mem.u32(objects.addr()))).addr();
                e.mem
                    .set_i32(objects.byte_add(M_SIZE).addr(), size.wrapping_add(1));
                e.mem.set_u32(
                    data.wrapping_add(
                        (u32::from_ne_bytes(size.to_ne_bytes())).wrapping_mul(STRIDE),
                    ),
                    element,
                );
                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a780, crate::havok::hkdataobject_a::hk_data_object_constructor_ov2(e, crate::word_as(out), crate::word_as(replacement)));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(replacement)));
                return true;
            }
            engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(replacement)));
            false
        });
        if accepted {
            return out;
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_a780,
        crate::havok::hkdataobject_a::hk_data_object_constructor_ov2(
            e,
            crate::word_as(out),
            crate::word_as(object)
        )
    );
    out
}

// Typed from 00dbf0d0
pub fn writer_member_write_flags_to_bytes(e: &mut Engine, this: Ptr, out: u32) {
    const M_SIZE: u32 = 4;
    const STEP: i32 = 7;
    const VALUE: i32 = 7;
    const STEP_2: u32 = 7;
    const LIMIT: u32 = 7;
    const STEP_3: u32 = 8;
    let size = e.mem.i32(this.byte_add(M_SIZE).addr());
    let rounded = size.wrapping_add(STEP) & (!VALUE);
    component_array_ensure_capacity(e, this, rounded, 1);
    let current = e.mem.i32(this.byte_add(M_SIZE).addr());
    let data = (Ptr::<()>::new(e.mem.u32(this.addr()))).addr();
    let padding = rounded.wrapping_sub(current);
    if padding > 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(
                e,
                crate::word_as(data.wrapping_add(u32::from_ne_bytes(current.to_ne_bytes()))),
                0u32,
                crate::word_as(padding)
            )
        );
    }
    e.mem.set_i32(this.byte_add(M_SIZE).addr(), rounded);
    let mut flag_offset = 0u32;
    let mut out = out;
    if rounded > 0 {
        loop {
            let data = ((Ptr::<()>::new(e.mem.u32(this.addr()))).addr()).wrapping_add(flag_offset);
            let mut packed = e.mem.u8(data.wrapping_add(STEP_2));
            for bit in (0..LIMIT).rev() {
                packed = packed.wrapping_add(packed) | e.mem.u8(data.wrapping_add(bit));
            }
            e.mem.set_u8(out, packed);
            out = out.wrapping_add(1);
            flag_offset = flag_offset.wrapping_add(STEP_3);
            if (i32::from_ne_bytes(flag_offset.to_ne_bytes()))
                >= e.mem.i32(this.byte_add(M_SIZE).addr())
            {
                break;
            }
        }
    }
    component_array_ensure_capacity(e, this, size, 1);
    e.mem.set_i32(this.byte_add(M_SIZE).addr(), size);
}

// Typed from 00dc3b90
pub fn hk_map_base_get(e: &mut Engine, this: Ptr, key_low: u32, key_high: u32, out: Ptr) -> u32 {
    const M_HASH_MOD: u32 = 8;
    const LARGE_SLOT_SIZE: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_4: u32 = 4;
    let index = e
        .inline_helper()
        .call(0x00dc_3920, &engine_core::args![this, key_low, key_high])
        .u32();
    if i32::from_ne_bytes(index.to_ne_bytes()) <= e.mem.i32(this.byte_add(M_HASH_MOD).addr()) {
        let table = e.mem.u32(this.addr());
        let slot = table.wrapping_add(index.wrapping_mul(LARGE_SLOT_SIZE));
        let (low, high) = (e.mem.u32(slot + FIELD_8), e.mem.u32(slot + FIELD_C));
        e.mem.set_u32(out.addr(), low);
        e.mem.set_u32(out.addr() + FIELD_4, high);
        return 0;
    }
    1
}

// Typed from 00dc4210
pub fn cloner_copy_value(e: &mut Engine, this: Ptr, destination: Ptr, source: Ptr, member: Ptr) {
    const FRAME_BYTES: u32 = 0x20;
    const TYPE_WORD: u32 = 8;
    const MASK: u32 = 0x30;
    const VALUE: u32 = 0;
    const ARRAY_T: u32 = 0x18;
    const CLASS: u32 = 0x10;
    const SLOT: u32 = 0x14;
    const ARRAY_D: u32 = 0x14;
    const MASK_2: u32 = 0x20;
    const TUPLE_SIZE: u32 = 0x10;
    const VALUE_2: u32 = 8;
    const FIELD_4: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let f = frame.addr();
        let type_word = e.mem.u32(member.byte_add(TYPE_WORD).addr());
        let name = e.mem.u32(member.addr());
        if (type_word & MASK) != 0 {
            let value = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_a890,
                crate::havok::hkdataobject_b::hk_data_object_operator_ov2(
                    e,
                    crate::word_as(source),
                    crate::word_as(f + VALUE),
                    crate::word_as(name)
                )
            )
            .addr();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_afb0,
                crate::havok::hkdataobject_d::object_value_as_array(
                    e,
                    crate::word_as(value),
                    crate::word_as(f + ARRAY_T)
                )
            );
            let class = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_a850,
                crate::havok::hkdataobject_a::hk_data_object_get_class(
                    e,
                    crate::word_as(destination),
                    crate::word_as(f + CLASS)
                )
            )
            .addr();
            let world = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_a6c0,
                crate::havok::hkdataobject_a::hk_data_class_get_world(e, crate::word_as(class))
            );
            let implementation = e.vcall(world, SLOT, &args![destination, member]).u32();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_ab50,
                crate::havok::hkdataobject_c::hk_data_array_constructor(
                    e,
                    crate::word_as(f + ARRAY_D),
                    crate::word_as(implementation)
                )
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_a660,
                crate::havok::hkdataobject_a::hk_data_class_destructor(
                    e,
                    crate::word_as(f + CLASS)
                )
            );
            if (type_word & MASK_2) != 0 {
                let tuple_size = e.mem.u32(member.byte_add(TUPLE_SIZE).addr());
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00db_abe0,
                    crate::havok::hkdataobject_c::hk_data_array_set_size(
                        e,
                        crate::word_as(f + ARRAY_D),
                        crate::word_as(tuple_size)
                    )
                );
                engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_3d40, crate::havok::object_patches::cloner_copy_array(e, crate::word_as(this), crate::word_as(Ptr::<()>::new(f + ARRAY_D)), crate::word_as(Ptr::<()>::new(f + ARRAY_T)), crate::word_as(i32::from_ne_bytes(tuple_size.to_ne_bytes()))); inline);
            } else {
                let size = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00db_ac00,
                    crate::havok::hkdataobject_c::hk_data_array_get_size(
                        e,
                        crate::word_as(f + ARRAY_T)
                    )
                );
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00db_abe0,
                    crate::havok::hkdataobject_c::hk_data_array_set_size(
                        e,
                        crate::word_as(f + ARRAY_D),
                        crate::word_as(size)
                    )
                );
                let size = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00db_ac00,
                    crate::havok::hkdataobject_c::hk_data_array_get_size(
                        e,
                        crate::word_as(f + ARRAY_T)
                    )
                );
                engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_3d40, crate::havok::object_patches::cloner_copy_array(e, crate::word_as(this), crate::word_as(Ptr::<()>::new(f + ARRAY_D)), crate::word_as(Ptr::<()>::new(f + ARRAY_T)), crate::word_as(size)); inline);
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_ab70,
                crate::havok::hkdataobject_c::hk_data_array_destructor(
                    e,
                    crate::word_as(f + ARRAY_D)
                )
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00db_ab70,
                crate::havok::hkdataobject_c::hk_data_array_destructor(
                    e,
                    crate::word_as(f + ARRAY_T)
                )
            );
            return;
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a870,
            crate::havok::hkdataobject_a::hk_data_object_operator(
                e,
                crate::word_as(destination),
                crate::word_as(f + VALUE),
                crate::word_as(name)
            )
        );
        let source_value = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a890,
            crate::havok::hkdataobject_b::hk_data_object_operator_ov2(
                e,
                crate::word_as(source),
                crate::word_as(f + VALUE_2),
                crate::word_as(name)
            )
        )
        .addr();
        let (implementation, index) = (e.mem.u32(f + VALUE), e.mem.u32((f + VALUE) + FIELD_4));
        e.inline_helper().call(
            0x00dc_5ab0,
            &args![this, implementation, index, Ptr::<()>::new(source_value)],
        );
    });
}

// Typed from 00dc5970
pub fn cloner_copy_object(e: &mut Engine, this: Ptr, out: Ptr, source: Ptr) -> Ptr {
    const FRAME_BYTES: u32 = 0x30;
    const HANDLE: u32 = 0;
    const FIELD_4: u32 = 4;
    const OBJECTS: u32 = 8;
    const STORED: u32 = 8;
    const SLOT: u32 = 0x28;
    const CLASS: u32 = 0x10;
    const NEW_CLASS: u32 = 0x14;
    const SLOT_2: u32 = 0x10;
    const NEW_OBJECT: u32 = 0x18;
    const NEW_HANDLE: u32 = 0x1c;
    const SOURCE_HANDLE: u32 = 0x24;
    const ARGUMENT: u32 = 0x10;
    if engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a980, crate::havok::hkdataobject_b::hk_data_object_is_null(e, crate::word_as(source)); registers source).u32() != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a760, crate::havok::hkdataobject_a::hk_data_object_constructor(e, crate::word_as(out), 0u32));
        return out;
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
        let f = frame.addr();
        let handle = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a810,
            crate::havok::hkdataobject_a::hk_data_object_get_handle(
                e,
                crate::word_as(source),
                crate::word_as(f + HANDLE)
            )
        )
        .addr();
        let (low, high) = (e.mem.u32(handle), e.mem.u32(handle + FIELD_4));
        let objects = this.byte_add(OBJECTS);
        let destination = (Ptr::<()>::new(e.mem.u32(this.addr()))).addr();
        if engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_3b90,
            crate::havok::allocator_tables::hk_map_base_get(
                e,
                crate::word_as(objects),
                crate::word_as(low),
                crate::word_as(high),
                crate::word_as(Ptr::<()>::new(f + STORED))
            ); inline)
            == 0
        {
            e.vcall(destination, SLOT, &args![out, f + STORED]);
            return out;
        }
        let class_ret = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a850,
            crate::havok::hkdataobject_a::hk_data_object_get_class(
                e,
                crate::word_as(source),
                crate::word_as(f + CLASS)
            )
        )
        .addr();
        let class_name = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a680,
            crate::havok::hkdataobject_a::hk_data_class_get_name(e, crate::word_as(class_ret))
        );
        let destination_class = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_5440, crate::havok::object_patches::cloner_find_dest_class(e, crate::word_as(this), crate::word_as(class_name)); inline)).u32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a650,
            crate::havok::hkdataobject_a::hk_data_class_constructor(
                e,
                crate::word_as(f + NEW_CLASS),
                crate::word_as(destination_class)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, crate::word_as(f + CLASS))
        );
        let implementation = e.vcall(destination, SLOT_2, &args![f + NEW_CLASS]).u32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a760,
            crate::havok::hkdataobject_a::hk_data_object_constructor(
                e,
                crate::word_as(f + NEW_OBJECT),
                crate::word_as(implementation)
            )
        );
        let new_handle = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a810,
            crate::havok::hkdataobject_a::hk_data_object_get_handle(
                e,
                crate::word_as(f + NEW_OBJECT),
                crate::word_as(f + NEW_HANDLE)
            )
        )
        .addr();
        let (new_low, new_high) = (e.mem.u32(new_handle), e.mem.u32(new_handle + FIELD_4));
        let source_handle = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a810,
            crate::havok::hkdataobject_a::hk_data_object_get_handle(
                e,
                crate::word_as(source),
                crate::word_as(f + SOURCE_HANDLE)
            )
        )
        .addr();
        let (key_low, key_high) = (e.mem.u32(source_handle), e.mem.u32(source_handle + FIELD_4));
        let allocator = component_router_allocator_2(e, ARGUMENT);
        e.inline_helper().call(
            0x00dc_3740,
            &args![
                objects,
                Ptr::<()>::new(allocator),
                key_low,
                key_high,
                new_low,
                new_high
            ],
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dc_58a0, crate::havok::object_patches::cloner_copy_object_members(e, crate::word_as(this), crate::word_as(Ptr::<()>::new(f + NEW_OBJECT)), crate::word_as(source)); inline);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a780,
            crate::havok::hkdataobject_a::hk_data_object_constructor_ov2(
                e,
                crate::word_as(out),
                crate::word_as(f + NEW_OBJECT)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a7f0,
            crate::havok::hkdataobject_a::hk_data_object_destructor(
                e,
                crate::word_as(f + NEW_OBJECT)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(
                e,
                crate::word_as(f + NEW_CLASS)
            )
        );
        out
    })
}

// Typed from 00dc5d90
pub fn read_string(e: &mut Engine, this: u32) -> u32 {
    const ARGUMENT: u32 = 0x10;
    const FIELD_24: u32 = 0x24;
    const STRIDE: u32 = 4;
    let length = i32::from_ne_bytes(
        e.inline_helper()
            .call(0x00dc_5bd0, &args![this])
            .u32()
            .to_ne_bytes(),
    );
    if length > 0 {
        let allocator = super::simulation_operations::component_router_field(e, ARGUMENT);
        let size = (u32::from_ne_bytes(length.to_ne_bytes())).wrapping_add(1);
        let text = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5690,
            crate::havok::methods::hk_memory_router_easy_alloc(
                e,
                crate::word_as(allocator),
                crate::word_as(size)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dd_90d0,
            crate::havok::methods::hk_i_archive_read_raw(
                e,
                crate::word_as(this),
                crate::word_as(text),
                crate::word_as(u32::from_ne_bytes(length.to_ne_bytes()))
            )
        );
        e.mem.set_u8(
            text.wrapping_add(u32::from_ne_bytes(length.to_ne_bytes())),
            0,
        );
        component_push_word_2(e, this + FIELD_24, text);
        text
    } else {
        let table = e.mem.u32(this + FIELD_24);
        e.mem.u32(
            table.wrapping_sub((u32::from_ne_bytes(length.to_ne_bytes())).wrapping_mul(STRIDE)),
        )
    }
}

// Typed from 00dcaf70
pub fn hk_data_array_impl_set(
    e: &mut Engine,
    this: u32,
    index: i32,
    value_first: u32,
    value_second: u32,
) {
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 4;
    const MASK: u8 = 0x20;
    const SLOT_2: u32 = 0x5c;
    const SLOT_3: u32 = 0x44;
    const CASE: u32 = 2;
    const SLOT_4: u32 = 0x34;
    const CASE_2: u32 = 3;
    const CASE_3: u32 = 6;
    const STRIDE: u32 = 4;
    const STEP: u32 = 0xc;
    const SLOT_5: u32 = 0x24;
    const CASE_4: u32 = 7;
    const CASE_5: u32 = 8;
    const SLOT_6: u32 = 0x54;
    const CASE_6: u32 = 9;
    const SLOT_7: u32 = 0x2c;
    e.with_stack(FRAME_BYTES, |e, block| {
        let value = block.addr();
        let local = value + FIELD_8;
        e.mem.set_u32(value, value_first);
        e.mem.set_u32(value + FIELD_4, value_second);
        let array_type = e.vcall(this, SLOT, &args![]).u8();
        if (array_type & MASK) != 0 {
            let array = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_afb0, crate::havok::hkdataobject_d::object_value_as_array(e, crate::word_as(value), crate::word_as(local))).addr();
            let implementation = e.mem.u32(array);
            e.vcall(this, SLOT_2, &args![index, implementation]);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00db_ab70, crate::havok::hkdataobject_c::hk_data_array_destructor(e, crate::word_as(local)));
            return;
        }
        let kind = e.vcall(this, SLOT, &args![]).u32().wrapping_sub(1);
        match kind {
            0 | 1 => {
                let int_value = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a990, crate::havok::hkdataobject_b::hk_data_object_value_as_int(e, crate::word_as(value)));
                e.vcall(this, SLOT_3, &args![index, int_value]);
            }
            CASE => {
                let real = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_aa00, crate::havok::hkdataobject_b::hk_data_object_value_as_real(e, crate::word_as(value)); registers value).f64();
                e.vcall(this, SLOT_4, &args![index, crate::native::to_float(real)]);
            }
            CASE_2..=CASE_3 => {
                let array_type = e.vcall(this, SLOT, &args![]).u32();
                let count = array_type.wrapping_mul(STRIDE).wrapping_sub(STEP);
                let floats = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a9a0, crate::havok::hkdataobject_b::hk_data_object_value_as_vec(e, crate::word_as(value), crate::word_as(count)));
                e.vcall(this, SLOT_5, &args![index, floats]);
            }
            CASE_4 | CASE_5 => {
                let object = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a9d0, crate::havok::hkdataobject_b::hk_data_object_value_as_object(e, crate::word_as(value), crate::word_as(local))).addr();
                let implementation = e.mem.u32(object);
                e.vcall(this, SLOT_6, &args![index, implementation]);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a7f0, crate::havok::hkdataobject_a::hk_data_object_destructor(e, crate::word_as(local)));
            }
            CASE_6 => {
                let text = engine_core::typed_call!(crate::havok::FAMILY, 0x00db_a9c0, crate::havok::hkdataobject_b::hk_data_object_value_as_string(e, crate::word_as(value)));
                e.vcall(this, SLOT_7, &args![index, text]);
            }
            _ => {}
        };
    });
}

// Typed from 00dcc5e0
pub fn hk_istream_update_offset(e: &mut Engine, this: u32, out: u32) -> u32 {
    const FIELD_8: u32 = 8;
    let reader = e.mem.u32(this + FIELD_8);
    let value = e.inline_helper().call(0x00dc_c3b0, &args![reader]).f32();
    e.mem.set_f64(
        out,
        f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            value.to_bits(),
        ))),
    );
    this
}

// Typed from 00dcd4d0
pub fn hkp_save_contact_points_util_get_serialized_agent_type(
    _e: &mut Engine,
    process: u32,
) -> u32 {
    const CASE: u32 = 0x00d3_fe90;
    const CASE_2: u32 = 0x00d3_9390;
    const VALUE: u32 = 2;
    const CASE_3: u32 = 0x00d4_1a30;
    const VALUE_2: u32 = 3;
    const CASE_4: u32 = 0x00d4_0d80;
    const VALUE_3: u32 = 4;
    const CASE_5: u32 = 0x00d3_2cd0;
    const VALUE_4: u32 = 5;
    const CASE_6: u32 = 0x00da_6eb0;
    const VALUE_5: u32 = 6;
    const CASE_7: u32 = 0x00d2_d890;
    const VALUE_6: u32 = 7;
    const CASE_8: u32 = 0x00d3_5770;
    const VALUE_7: u32 = 8;
    const CASE_9: u32 = 0x00d3_65d0;
    const VALUE_8: u32 = 9;
    match process {
        CASE => 1,
        CASE_2 => VALUE,
        CASE_3 => VALUE_2,
        CASE_4 => VALUE_3,
        CASE_5 => VALUE_4,
        CASE_6 => VALUE_5,
        CASE_7 => VALUE_6,
        CASE_8 => VALUE_7,
        CASE_9 => VALUE_8,
        _ => 0,
    }
}

// Typed from 00dce930
pub fn hkpsavecontactpointsutil_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const RECORD_VTABLE: u32 = 0x010d_77d8;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_20: u32 = 0x20;
    const VALUE: u16 = 0x16;
    const FIELD_30: u32 = 0x30;
    const FIELD_32: u32 = 0x32;
    const VALUE_2: u16 = 3;
    const LIMIT: u32 = 0x34;
    const LIMIT_2: u32 = 0x54;
    const STRIDE: u32 = 4;
    const ARRAY: u32 = 0x58;
    const ARRAY_2: u32 = 0x64;
    const ARRAY_3: u32 = 0x70;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_60: u32 = 0x60;
    const FIELD_68: u32 = 0x68;
    const FIELD_6C: u32 = 0x6c;
    const ARRAY_4: u32 = 0x114;
    const ARRAY_5: u32 = 0x120;
    const FIELD_4: u32 = 4;
    const FIELD_12C: u32 = 0x12c;
    const VALUE_3: u32 = 0x103;
    const FIELD_130: u32 = 0x130;
    let at = this.addr();
    e.mem.set_u32(at, RECORD_VTABLE);
    e.mem.set_u32(at + FIELD_10, u32::MAX);
    e.mem.set_u32(at + FIELD_14, u32::MAX);
    e.mem.set_u16(at + FIELD_6, 1);
    e.mem.set_u32(at + FIELD_8, 0);
    e.mem.set_u32(at + FIELD_C, 0);
    e.mem.set_u8(at + FIELD_18, 0);
    e.mem.set_u16(at + FIELD_20, VALUE);
    e.mem.set_u16(at + FIELD_30, 0);
    e.mem.set_u16(at + FIELD_32, VALUE_2);
    for offset in (LIMIT..=LIMIT_2).step_by(STRIDE as usize) {
        e.mem.set_u32(at + offset, 0);
    }
    for array in [ARRAY, ARRAY_2, ARRAY_3] {
        e.mem.set_u32(at + array, RECORD);
    }
    for offset in [FIELD_5C, FIELD_60, FIELD_68, FIELD_6C] {
        e.mem.set_u32(at + offset, 0);
    }
    for array in [ARRAY_4, ARRAY_5] {
        e.mem.set_u32(at + array, 0);
        e.mem.set_u32((at + array) + FIELD_4, 0);
        e.mem.set_u32((at + array) + FIELD_8, RECORD);
    }
    e.mem.set_u32(at + FIELD_12C, VALUE_3);
    e.mem.set_u32(at + FIELD_130, 1);
    this
}

// Typed from 00dd1f00
pub fn hkpmopplongrayvirtualmachine_initialize_limit(e: &mut Engine, this: Ptr, source: Ptr) {
    const LIMIT: u32 = 0x10;
    const STRIDE: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    for offset in (0..LIMIT).step_by(STRIDE as usize) {
        let word = e.mem.u32(source.addr() + offset);
        e.mem.set_u32(this.addr() + offset, word);
    }
    let word = e.mem.u32(source.addr() + FIELD_10);
    e.mem.set_u32(this.addr() + FIELD_10, word);
    let float = engine_core::x87::x87_quiet_bits(e.mem.u32(source.addr() + FIELD_14));
    e.mem.set_u32(this.addr() + FIELD_14, float);
    for offset in [FIELD_18, FIELD_1C] {
        let word = e.mem.u32(source.addr() + offset);
        e.mem.set_u32(this.addr() + offset, word);
    }
}

// Typed from 00dd6270
pub fn get_convex_vertices_from_plane_equations(e: &mut Engine, planes: Ptr, out: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const LIMIT: i32 = 4;
    const FRAME_BYTES: u32 = 0x24;
    const FIELD_10: u32 = 0x10;
    let count = e.mem.i32(planes.addr() + FIELD_4);
    if count < LIMIT {
        return 1;
    }
    e.with_stack(FRAME_BYTES, |e, frame| {
        let config = frame.addr();
        let hull = frame.addr() + FIELD_10;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_6ca0,
            crate::havok::operations::hkgp_convex_hull_construct(e, crate::word_as(hull))
        );
        let data = e.mem.u32(planes.addr());
        let count = e.mem.u32(planes.addr() + FIELD_4);
        let config = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_4d40,
            crate::havok::components::hkgp_convex_hull_build_config_build_config(
                e,
                crate::word_as(config)
            )
        )
        .addr();
        let built = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_74a0,
            crate::havok::convex_hulls::build_from_planes(
                e,
                crate::word_as(hull),
                crate::word_as(data),
                crate::word_as(count),
                crate::word_as(config)
            )
        );
        if built == (-1) {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d7_6940,
                crate::havok::operations::hkgp_convex_hull_destruct(e, crate::word_as(hull))
            );
            return 1;
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_6120,
            crate::havok::convex_hulls::fetch_positions(
                e,
                crate::word_as(hull),
                crate::word_as(1u32),
                crate::word_as(out)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d7_6940,
            crate::havok::operations::hkgp_convex_hull_destruct(e, crate::word_as(hull))
        );
        0
    })
}

// Typed from 00dd7f10
pub fn hklargeblockallocator_initialize_offset(e: &mut Engine, this: Ptr) {
    const FIELD_C0: u32 = 0xc0;
    const FIELD_BC: u32 = 0xbc;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const LIMIT: u32 = 0x18;
    const LIMIT_2: u32 = 0x94;
    const STRIDE: u32 = 4;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_14: u32 = 0x14;
    const FIELD_A0: u32 = 0xa0;
    const VALUE: u32 = 3;
    const FIELD_10: u32 = 0x10;
    const FIELD_A8: u32 = 0xa8;
    const FIELD_A4: u32 = 0xa4;
    let base = this.addr();
    for offset in [FIELD_C0, FIELD_BC, FIELD_8, FIELD_C] {
        e.mem.set_u32(base + offset, 0);
    }
    for offset in (LIMIT..=LIMIT_2).step_by(STRIDE as usize) {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base + FIELD_9C, 0);
    e.mem.set_u32(base + FIELD_14, 0);
    e.mem.set_u32(base + FIELD_A0, VALUE);
    e.mem.set_u32(base + FIELD_10, base + FIELD_9C);
    e.mem.set_u32(base + FIELD_A8, base + FIELD_A4);
    e.mem.set_u32(base + FIELD_A4, base + FIELD_A4);
}

// Typed from 00dd83a0
pub fn hklargeblockallocator_initialize_offset_2(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_4: u32 = 4;
    let base = this.addr();
    let top = {
        let address = base + FIELD_10;
        e.mem.u32(address)
    };
    let size = {
        let address = base + FIELD_14;
        e.mem.u32(address)
    };
    {
        let address = top + FIELD_4;
        let value = size | 1;
        e.mem.set_u32(address, value)
    };
    let size = {
        let address = base + FIELD_14;
        e.mem.u32(address)
    };
    let top = {
        let address = base + FIELD_10;
        e.mem.u32(address)
    };
    {
        let address = size.wrapping_add(top);
        e.mem.set_u32(address, size)
    };
}

// Typed from 00dd8400
pub fn hk_large_block_allocator_resize_single_block_server_page(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    new_size: u32,
) -> u32 {
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_A8: u32 = 0xa8;
    const FIELD_98: u32 = 0x98;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x14;
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    const MASK: u32 = 0xffff_fff0;
    const MASK_2: u32 = 0xffff_fffc;
    const MASK_3: u32 = 2;
    let base = this.addr();
    e.with_stack(FRAME_BYTES, |e, cells| {
        let granted_cell = cells.addr();
        let answer_cell = cells.addr() + FIELD_4;
        e.mem.set_u32(granted_cell, base);
        e.mem.set_u32(answer_cell, new_size);
        let segment = {
            let address = base + FIELD_A8;
            e.mem.u32(address)
        };
        let server = {
            let address = base + FIELD_98;
            e.mem.u32(address)
        };
        let segment_size = {
            let address = segment + FIELD_C;
            e.mem.u32(address)
        };
        let answer = e
            .vcall(
                server,
                SLOT,
                &args![answer_cell, segment, segment_size, new_size, granted_cell],
            )
            .u32();
        if e.mem.u8(answer) == 0 {
            e.mem.set_u8(out.addr(), 0);
            return out.addr();
        }
        let top_size = {
            let address = base + FIELD_14;
            e.mem.u32(address)
        };
        let top = {
            let address = base + FIELD_10;
            e.mem.u32(address)
        };
        let fence = {
            let address = top.wrapping_add(top_size) + FIELD_4;
            e.mem.u32(address)
        };
        let granted = e.mem.u32(granted_cell);
        let delta = granted.wrapping_sub({
            let address = segment + FIELD_C;
            e.mem.u32(address)
        }) & MASK;
        let top_size = top_size.wrapping_add(delta);
        {
            let address = base + FIELD_14;
            e.mem.set_u32(address, top_size)
        };
        let end = ({
            let address = segment + FIELD_14;
            e.mem.u32(address)
        })
        .wrapping_add(delta);
        {
            let address = segment + FIELD_14;
            e.mem.set_u32(address, end)
        };
        {
            let address = segment + FIELD_C;
            e.mem.set_u32(address, granted)
        };
        let top = {
            let address = base + FIELD_10;
            e.mem.u32(address)
        };
        let header = ((fence & MASK_2).wrapping_sub(delta)) | MASK_3;
        let top_size = {
            let address = base + FIELD_14;
            e.mem.u32(address)
        };
        {
            let address = top.wrapping_add(top_size) + FIELD_4;
            e.mem.set_u32(address, header)
        };
        e.mem.set_u8(out.addr(), 1);
        out.addr()
    })
}

// Typed from 00dd8750
pub fn hk_large_block_allocator_critical_free(e: &mut Engine, this: Ptr, block: Ptr, size: u32) {
    const STEP: u32 = 0x10;
    const FIELD_98: u32 = 0x98;
    const STEP_2: u32 = 0x1f;
    const MASK: u32 = 0xffff_fff0;
    const SLOT: u32 = 0x28;
    const SLOT_2: u32 = 8;
    let header = block.addr().wrapping_sub(STEP);
    match e.mem.u32(header) {
        0 => {
            let server = {
                let address = this.addr() + FIELD_98;
                e.mem.u32(address)
            };
            let rounded = size.wrapping_add(STEP_2) & MASK;
            e.vcall(server, SLOT, &args![header, rounded]);
        }
        1 => {
            e.vcall(this.addr(), SLOT_2, &args![header]);
        }
        _ => {}
    };
}

// Typed from 00dd8a80
pub fn hk_large_block_allocator_get_allocated_size(
    e: &mut Engine,
    _this: Ptr,
    block: u32,
    _unused_2: u32,
) -> u32 {
    const STEP: u32 = 0xc;
    const MASK: u32 = 0xffff_fffc;
    const STEP_2: u32 = 0x10;
    (({
        let address = block.wrapping_sub(STEP);
        e.mem.u32(address)
    }) & MASK)
        .wrapping_sub(STEP_2)
}

// Typed from 00dd8a90
pub fn hk_large_block_allocator_get_allocated_size_with_overhead(
    e: &mut Engine,
    _this: Ptr,
    block: u32,
    _unused_2: u32,
) -> u32 {
    const STEP: u32 = 0xc;
    const MASK: u32 = 0xffff_fffc;
    ({
        let address = block.wrapping_sub(STEP);
        e.mem.u32(address)
    }) & MASK
}

// Typed from 00dda850
pub fn query(e: &mut Engine, shape: u32) -> i32 {
    const FIELD_50: u32 = 0x50;
    const CASE: u32 = 5;
    const VALUE: i32 = 0x35;
    const CASE_2: u32 = 2;
    const CASE_3: u32 = 7;
    const VALUE_2: i32 = 0x29;
    const CASE_4: u32 = 3;
    const VALUE_3: i32 = 0x19;
    const CASE_5: u32 = 4;
    const VALUE_4: i32 = 0x25;
    const CASE_6: u32 = 6;
    const FIELD_8: u32 = 8;
    const STEP: i32 = 0x1d;
    const CASE_7: u32 = 8;
    const CASE_8: u32 = 9;
    const VALUE_5: i32 = 0x41;
    match e.mem.u32(shape + FIELD_50) {
        1 | CASE => VALUE,
        CASE_2 | CASE_3 => VALUE_2,
        CASE_4 => VALUE_3,
        CASE_5 => VALUE_4,
        CASE_6 => {
            let lists = e.mem.u32(shape + FIELD_8);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00dd_a830,
                crate::havok::methods::get_offset_5(e, crate::word_as(lists))
            )
            .wrapping_add(STEP)
        }
        CASE_7 | CASE_8 => VALUE_5,
        _ => 1,
    }
}

// Typed from 00ddc8e0
pub fn get_step_2(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    _unused_4: u32,
    arg_5: u32,
) -> u32 {
    const STEP: u32 = 8;
    const PROCESS_ID: u32 = 0x0126_9cdc;
    const SLOT: u32 = 4;
    let handler = e.mem.u32(this.addr().wrapping_sub(STEP));
    let tag = e.mem.u32(PROCESS_ID);
    e.vcall(handler, SLOT, &args![arg_1, arg_2, arg_3, tag, arg_5])
        .u32()
}

// Typed from 00ddc900
pub fn get_step_3(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    _unused_4: u32,
    arg_5: u32,
) -> u32 {
    const STEP: u32 = 8;
    const PROCESS_ID: u32 = 0x0126_9cdc;
    const SLOT: u32 = 8;
    let handler = e.mem.u32(this.addr().wrapping_sub(STEP));
    let tag = e.mem.u32(PROCESS_ID);
    e.vcall(handler, SLOT, &args![arg_1, arg_2, arg_3, tag, arg_5])
        .u32()
}

// Typed from 00ddc920
pub fn get_step_4(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    arg_4: u32,
    _unused_5: u32,
) -> u32 {
    const STEP: u32 = 8;
    const PROCESS_ID: u32 = 0x0126_9cdc;
    const SLOT: u32 = 0x3c;
    let handler = e.mem.u32(this.addr().wrapping_sub(STEP));
    let tag = e.mem.u32(PROCESS_ID);
    e.vcall(handler, SLOT, &args![arg_1, arg_2, arg_3, arg_4, tag])
        .u32()
}

// Typed from 00ddc940
pub fn get_step_5(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    _unused_4: u32,
) -> u32 {
    const STEP: u32 = 8;
    const PROCESS_ID: u32 = 0x0126_9cdc;
    const SLOT: u32 = 0x38;
    let handler = e.mem.u32(this.addr().wrapping_sub(STEP));
    let tag = e.mem.u32(PROCESS_ID);
    e.vcall(handler, SLOT, &args![arg_1, arg_2, arg_3, tag])
        .u32()
}

// Typed from 00ddc960
pub fn get_step_6(e: &mut Engine, this: Ptr, arg_1: u32, arg_2: u32, _unused_3: u32) -> u32 {
    const STEP: u32 = 8;
    const PROCESS_ID: u32 = 0x0126_9cdc;
    const SLOT: u32 = 0xc;
    let handler = e.mem.u32(this.addr().wrapping_sub(STEP));
    let tag = e.mem.u32(PROCESS_ID);
    e.vcall(handler, SLOT, &args![arg_1, arg_2, tag]).u32()
}

// Typed from 00ddc980
pub fn get_step_7(e: &mut Engine, this: Ptr, arg_1: u32, arg_2: u32, _unused_3: u32) -> u32 {
    const STEP: u32 = 8;
    const PROCESS_ID: u32 = 0x0126_9cdc;
    const SLOT: u32 = 0x10;
    let handler = e.mem.u32(this.addr().wrapping_sub(STEP));
    let tag = e.mem.u32(PROCESS_ID);
    e.vcall(handler, SLOT, &args![arg_1, arg_2, tag]).u32()
}

// Typed from 00ddc9a0
pub fn get_step_8(e: &mut Engine, this: Ptr, arg_1: u32, _unused_2: u32, arg_3: u32) -> u32 {
    const STEP: u32 = 8;
    const PROCESS_ID: u32 = 0x0126_9cdc;
    const SLOT: u32 = 0x14;
    let handler = e.mem.u32(this.addr().wrapping_sub(STEP));
    let tag = e.mem.u32(PROCESS_ID);
    e.vcall(handler, SLOT, &args![arg_1, tag, arg_3]).u32()
}

// Typed from 00ddca10
pub fn get_step_9(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    _unused_4: u32,
) -> u32 {
    const STEP: u32 = 8;
    const PROCESS_ID: u32 = 0x0126_9cdc;
    const SLOT: u32 = 0x20;
    let handler = e.mem.u32(this.addr().wrapping_sub(STEP));
    let tag = e.mem.u32(PROCESS_ID);
    e.vcall(handler, SLOT, &args![arg_1, arg_2, arg_3, tag])
        .u32()
}

// Typed from 00ddca30
pub fn get_step_10(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    arg_4: u32,
    _unused_5: u32,
) -> u32 {
    const STEP: u32 = 8;
    const PROCESS_ID: u32 = 0x0126_9cdc;
    const SLOT: u32 = 0x24;
    let handler = e.mem.u32(this.addr().wrapping_sub(STEP));
    let tag = e.mem.u32(PROCESS_ID);
    e.vcall(handler, SLOT, &args![arg_1, arg_2, arg_3, arg_4, tag])
        .u32()
}

// Typed from 00ddca50
#[allow(clippy::too_many_arguments)]
pub fn get_step_11(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    arg_4: u32,
    arg_5: u32,
    _unused_6: u32,
) -> u32 {
    const STEP: u32 = 8;
    const PROCESS_ID: u32 = 0x0126_9cdc;
    const SLOT: u32 = 0x28;
    let handler = e.mem.u32(this.addr().wrapping_sub(STEP));
    let tag = e.mem.u32(PROCESS_ID);
    e.vcall(
        handler,
        SLOT,
        &args![arg_1, arg_2, arg_3, arg_4, arg_5, tag],
    )
    .u32()
}

// Typed from 00ddca70
pub fn get_step_12(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    _unused_4: u32,
) -> u32 {
    const STEP: u32 = 8;
    const PROCESS_ID: u32 = 0x0126_9cdc;
    const SLOT: u32 = 0x2c;
    let handler = e.mem.u32(this.addr().wrapping_sub(STEP));
    let tag = e.mem.u32(PROCESS_ID);
    e.vcall(handler, SLOT, &args![arg_1, arg_2, arg_3, tag])
        .u32()
}

// Typed from 00ddca90
pub fn get_step_13(
    e: &mut Engine,
    this: Ptr,
    arg_1: u32,
    arg_2: u32,
    arg_3: u32,
    arg_4: u32,
    _unused_5: u32,
) -> u32 {
    const STEP: u32 = 8;
    const PROCESS_ID: u32 = 0x0126_9cdc;
    const SLOT: u32 = 0x30;
    let handler = e.mem.u32(this.addr().wrapping_sub(STEP));
    let tag = e.mem.u32(PROCESS_ID);
    e.vcall(handler, SLOT, &args![arg_1, arg_2, arg_3, arg_4, tag])
        .u32()
}

// Typed from 00de2a00
pub fn set_step(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0x1c;
    const STEP_2: u32 = 0x70;
    const STEP_3: u32 = 0x6c;
    const STRIDE: u32 = 4;
    const STEP_4: u32 = 0x18;
    const SLOT: u32 = 4;
    let me = this.addr();
    let mut index: i32 = 0;
    let mut context = e.mem.u32(me.wrapping_add(STEP));
    while context != 0 {
        if index >= e.mem.i32(context.wrapping_add(STEP_2)) {
            break;
        }
        let worlds = e.mem.u32(context.wrapping_add(STEP_3));
        let world = e.mem.u32(
            worlds.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)),
        );
        e.vcall(me.wrapping_add(STEP_4), SLOT, &args![world]);
        index = index.wrapping_add(1);
        context = e.mem.u32(me.wrapping_add(STEP));
    }
}

// Typed from 00de4340
pub fn hkpconvexradiusbuilder_update_display_convex_constructor(
    e: &mut Engine,
    this: Ptr,
    list: Ptr,
) -> u32 {
    const BUILDER_DISPLAY_CONVEX: u32 = 0xc;
    const ARGUMENT: u32 = 0x18;
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const EMPTY_CAPACITY: u32 = 0x8000_0000;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const ARGUMENT_2: u32 = 0x60;
    const VALUE: u16 = 0x60;
    let this = this.addr();
    if e.mem.u32(this + BUILDER_DISPLAY_CONVEX) == 0 {
        let geometry = component_allocate(e, ARGUMENT);
        if geometry != 0 {
            for (offset, value) in [
                (FIELD_0, 0),
                (FIELD_4, 0),
                (FIELD_8, EMPTY_CAPACITY),
                (FIELD_C, 0),
                (FIELD_10, 0),
                (FIELD_14, EMPTY_CAPACITY),
            ] {
                e.mem.set_u32(geometry + offset, value);
            }
        }
        let block = component_allocate(e, ARGUMENT_2);
        e.mem.set_u16(block + FIELD_4, VALUE);
        let display = engine_core::typed_call!(crate::havok::FAMILY, 0x00de_1d20, crate::havok::command_and_memory_ops::hkdisplayconvex_group::hk_display_convex_constructor(e,crate::word_as(block),crate::word_as(geometry)); registers block, geometry).u32();
        e.mem.set_u32(this + BUILDER_DISPLAY_CONVEX, display);
        component_push_back_pointer(e, list.addr(), display);
    }
    e.mem.u32(this + BUILDER_DISPLAY_CONVEX)
}

// Typed from 00de44c0
pub fn draw_pivots(e: &mut Engine, this: Ptr, first_word: u32, second_word: u32) {
    const FROM: u32 = 0x40;
    const TO: u32 = 0x60;
    const COLOUR: u32 = 0xffff_0000;
    const FROM_2: u32 = 0x50;
    const TO_2: u32 = 0x90;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_8: u32 = 8;
    const FIELD_C0: u32 = 0xc0;
    let at = this.addr();
    for (from, to, colour) in [(FROM, TO, COLOUR), (FROM_2, TO_2, u32::MAX)] {
        let (first, second) = (e.mem.u32(at + FIELD_1C), e.mem.u32(at + FIELD_8));
        let product = x87_steps!((R::load(first) * R::load(second)).wide());
        let scale = engine_core::x87::x87_quiet_bits(crate::native::to_float(product).to_bits());
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e1_0bf0, crate::havok::path_and_plane_constraints::hkpprimitivedrawer_link::crosshair_draws_a_line_along_each_row(e,crate::word_as(at + FIELD_C0),crate::word_as(at + from),crate::word_as(at + to),crate::word_as(scale),crate::word_as(colour),crate::word_as(first_word),crate::word_as(second_word)));
    }
}

// Typed from 00de87c0
pub fn initialize_low(e: &mut Engine, this: Ptr) {
    const LOW: u32 = 4;
    const HIGH: u32 = 0x10;
    const LOW_2: u32 = 8;
    const HIGH_2: u32 = 0x20;
    const LOW_3: u32 = 0xc;
    const HIGH_3: u32 = 0x30;
    const LOW_4: u32 = 0x18;
    const HIGH_4: u32 = 0x24;
    const LOW_5: u32 = 0x1c;
    const HIGH_5: u32 = 0x34;
    const LOW_6: u32 = 0x2c;
    const HIGH_6: u32 = 0x38;
    let me = this.addr();
    for (low, high) in [
        (LOW, HIGH),
        (LOW_2, HIGH_2),
        (LOW_3, HIGH_3),
        (LOW_4, HIGH_4),
        (LOW_5, HIGH_5),
        (LOW_6, HIGH_6),
    ] {
        let temporary = engine_core::x87::x87_quiet_bits(e.mem.u32(me.wrapping_add(high)));
        component_copy_float(e, me.wrapping_add(low), me.wrapping_add(high));
        e.mem.set_u32(
            me.wrapping_add(low),
            engine_core::x87::x87_quiet_bits(temporary),
        );
    }
}

// Typed from 00de9080
pub fn initialize_count(e: &mut Engine, this: Ptr, source: Ptr) {
    const COUNT: u32 = 0x10;
    const VALUE: u32 = 4;
    for element in 0..COUNT {
        component_copy_float(
            e,
            source.addr().wrapping_add(VALUE * element),
            this.addr().wrapping_add(VALUE * element),
        );
    }
}

// Typed from 00def120
pub fn hkp_pair_collision_filter_is_collision_enabled(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    a: u32,
    b: u32,
) -> u32 {
    const FILTER_OBJECT: u32 = 0x28;
    const FRAME_BYTES: u32 = 4;
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 4;
    let object = e.mem.u32(this.addr() + FILTER_OBJECT);
    if object != 0 {
        let enabled = e.with_stack(FRAME_BYTES, |e, scratch| {
            let result = e
                .vcall(object + FIELD_14, SLOT, &args![scratch, a, b])
                .u32();
            e.mem.u8(result) != 0
        });
        if !enabled {
            e.mem.set_u8(out, 0);
            return out;
        }
    }
    e.mem.set_u8(out, 1);
    out
}

// Typed from 00def160
pub fn hkppaircollisionfilter_destruct(e: &mut Engine, this: Ptr) {
    const REFERENCED: u32 = 0x3c;
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x010d_a0c8;
    const FIELD_8: u32 = 8;
    const VTABLE_2: u32 = 0x010d_a0bc;
    const FIELD_C: u32 = 0xc;
    const VTABLE_3: u32 = 0x010d_a0a8;
    const FIELD_10: u32 = 0x10;
    const VTABLE_4: u32 = 0x010d_a09c;
    const FIELD_14: u32 = 0x14;
    const VTABLE_5: u32 = 0x010d_a090;
    const MAP: u32 = 0x30;
    const VTABLE_6: u32 = 0x010c_3b8c;
    const VTABLE_7: u32 = 0x010c_3bac;
    const VTABLE_8: u32 = 0x010c_3b98;
    const VTABLE_9: u32 = 0x010c_3b80;
    const VTABLE_10: u32 = 0x0102_e388;
    let me = this.addr();
    let referenced = e.mem.u32(me + REFERENCED);
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_8, VTABLE_2),
        (FIELD_C, VTABLE_3),
        (FIELD_10, VTABLE_4),
        (FIELD_14, VTABLE_5),
    ] {
        e.mem.set_u32(me + offset, vtable);
    }
    if referenced != 0 {
        e.call(0x00c9_05b0, &args![referenced]);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1e40,
        crate::havok::operations::hk_map_base_clear_and_deallocate(
            e,
            crate::word_as(me + MAP),
            crate::word_as(allocator)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words me + MAP);
    for (offset, vtable) in [
        (FIELD_14, VTABLE_6),
        (FIELD_10, VTABLE_7),
        (FIELD_C, VTABLE_8),
        (FIELD_8, VTABLE_9),
        (FIELD_0, VTABLE_10),
    ] {
        e.mem.set_u32(me + offset, vtable);
    }
}

// Typed from 00def350
pub fn hkppaircollisionfilter_destruct_2(e: &mut Engine, this: Ptr, object: u32) -> Ptr {
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x010d_a0c8;
    const FIELD_8: u32 = 8;
    const VTABLE_2: u32 = 0x010d_a0bc;
    const FIELD_C: u32 = 0xc;
    const VTABLE_3: u32 = 0x010d_a0a8;
    const FIELD_10: u32 = 0x10;
    const VTABLE_4: u32 = 0x010d_a09c;
    const FIELD_14: u32 = 0x14;
    const VTABLE_5: u32 = 0x010d_a090;
    const MAP: u32 = 0x30;
    const FIELD_4: u32 = 4;
    const REFERENCED: u32 = 0x3c;
    const FIELD_20: u32 = 0x20;
    const VALUE: u32 = 5;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_fba0,
        crate::havok::lifecycle::construct_2(e, crate::word_as(me))
    );
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_8, VTABLE_2),
        (FIELD_C, VTABLE_3),
        (FIELD_10, VTABLE_4),
        (FIELD_14, VTABLE_5),
    ] {
        e.mem.set_u32(me + offset, vtable);
    }
    let map = me + MAP;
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
        0x00cb_2030,
        crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u64_reserve(
            e,
            crate::word_as(map),
            crate::word_as(allocator),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(me + REFERENCED, object);
    e.mem.set_u32(me + FIELD_20, VALUE);
    if object != 0 {
        e.call(0x00c9_0510, &args![object]);
    }
    this
}

// Typed from 00df25f0
pub fn invoke_apply_record(e: &mut Engine, a1: u32, data: Ptr, size: u32) {
    const STEP: u32 = 8;
    const STEP_2: u32 = 4;
    const STEP_3: u32 = 0x10;
    let end = data.addr().wrapping_add(size);
    let mut record = data.addr();
    if record >= end {
        return;
    }
    loop {
        match e.mem.u8(record) {
            0 => {
                let flags = e.mem.u32(record.wrapping_add(STEP));
                let body = e.mem.u32(record.wrapping_add(STEP_2));
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00df_25d0,
                    crate::havok::methods::update_prepare_body(
                        e,
                        crate::word_as(a1),
                        crate::word_as(body),
                        crate::word_as(flags)
                    )
                );
            }
            1 => {
                let body = e.mem.u32(record.wrapping_add(STEP_2));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_3da0, crate::havok::methods::hkp_world_operation_util_remove_constraint_from_critical_locked_island(e, crate::word_as(a1), crate::word_as(body)));
            }
            _ => {
                return;
            }
        };
        record = record.wrapping_add(STEP_3);
        if record >= end {
            return;
        }
    }
}

// Typed from 00df9ae0
pub fn get_f32(e: &mut Engine, seed: u32) -> f32 {
    const VALUE: u32 = 0x3039;
    const STRIDE: u32 = 0x3e39_b193;
    const MASK: u32 = 0x7fff_ffff;
    const RANDOM_SCALE: u32 = 0x0102_29b8;
    let bits = VALUE.wrapping_sub(seed.wrapping_mul(STRIDE)) & MASK;
    let scale = e.mem.f64(RANDOM_SCALE);
    (x87_step(f64::from(i32::from_ne_bytes(bits.to_ne_bytes()))) * scale).single()
}

// Typed from 00dfb0b0
pub fn get_offset_3(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_F70: u32 = 0xf70;
    const FIELD_10: u32 = 0x10;
    const FIELD_FB0: u32 = 0xfb0;
    const VALUE: u32 = 0x50;
    const FIELD_40: u32 = 0x40;
    let base = this.addr() + FIELD_F70;
    let count = e.mem.i32(this.addr() + FIELD_10);
    let mut best = base;
    let mut smallest = engine_core::x87::x87_quiet(e.mem.f32(this.addr() + FIELD_FB0));
    for index in 1..count.max(1) {
        let entry = base.wrapping_add(VALUE * u32::from_ne_bytes(index.to_ne_bytes()));
        let value = engine_core::x87::x87_quiet(e.mem.f32(entry + FIELD_40));
        if value < smallest {
            smallest = value;
            best = entry;
        }
    }
    Ptr::<()>::new(best)
}

// Typed from 00dfbb80
pub fn hka_delta_compressed_animation_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FIELD_6C: u32 = 0x6c;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let me = this.addr();
    component_release_array_2(e, me + FIELD_6C, 1);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00df_b720, crate::havok::spline_and_track_analysis::hkawaveletcompressedanimationclass_query::hka_animation_destructor(e,crate::word_as(this)));
    if (flags & 1) != 0 {
        let alloc = component_allocator(e);
        let size = u32::from(e.mem.u16(me + FIELD_4));
        e.vcall(alloc, SLOT, &args![me, size]);
    }
    this
}

// Typed from 00dfcfd0
pub fn hk_array_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const FIELD_24: u32 = 0x24;
    const ARGUMENT: u32 = 0x10;
    const FIELD_18: u32 = 0x18;
    const FIELD_10: u32 = 0x10;
    const RECORD: u32 = 0x010c_6fb0;
    const RECORD_2: u32 = 0x0102_e388;
    let base = this.addr();
    component_release_array_2(e, base + FIELD_30, 1);
    component_release_array_2(e, base + FIELD_24, ARGUMENT);
    component_release_array_2(e, base + FIELD_18, ARGUMENT);
    e.mem.set_u32(base + FIELD_10, RECORD);
    e.mem.set_u32(base, RECORD_2);
}

// Typed from 00dfd380
pub fn hk_array_release(e: &mut Engine, this: Ptr) {
    const FIELD_34: u32 = 0x34;
    const ARGUMENT: u32 = 2;
    const FIELD_28: u32 = 0x28;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_10: u32 = 0x10;
    let base = this.addr();
    component_release_array_2(e, base + FIELD_34, ARGUMENT);
    component_release_array_2(e, base + FIELD_28, ARGUMENT);
    component_release_array_2(e, base + FIELD_1C, ARGUMENT);
    component_release_array_2(e, base + FIELD_10, ARGUMENT);
}

// Typed from 00dfd440
pub fn hk_array_release_2(e: &mut Engine, this: Ptr) {
    const FIELD_28: u32 = 0x28;
    const ARGUMENT: u32 = 2;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_10: u32 = 0x10;
    let base = this.addr();
    component_release_array_2(e, base + FIELD_28, ARGUMENT);
    component_release_array_2(e, base + FIELD_1C, 1);
    component_release_array_2(e, base + FIELD_10, ARGUMENT);
}

// Typed from 00dfd5a0
pub fn hk_array_release_3(e: &mut Engine, object: Ptr) {
    const ARGUMENT: u32 = 0xc;
    component_release_array_2(e, object.addr(), ARGUMENT);
}

// Typed from 00dfd680
pub fn hk_array_release_4(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const FIELD_24: u32 = 0x24;
    const ARGUMENT: u32 = 2;
    const FIELD_18: u32 = 0x18;
    const ARGUMENT_2: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const ARGUMENT_3: u32 = 0x10;
    let base = this.addr();
    component_release_array_2(e, base + FIELD_30, 1);
    component_release_array_2(e, base + FIELD_24, ARGUMENT);
    component_release_array_2(e, base + FIELD_18, ARGUMENT_2);
    component_release_array_2(e, base + FIELD_C, ARGUMENT_2);
    component_release_array_2(e, base, ARGUMENT_3);
}

// Typed from 00dfe360
pub fn hka_interleaved_uncompressed_animation_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_34: u32 = 0x34;
    const ARGUMENT: u32 = 4;
    const FIELD_28: u32 = 0x28;
    const ARGUMENT_2: u32 = 0x30;
    let me = this.addr();
    component_release_array_2(e, me + FIELD_34, ARGUMENT);
    component_release_array_2(e, me + FIELD_28, ARGUMENT_2);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00df_b720, crate::havok::spline_and_track_analysis::hkawaveletcompressedanimationclass_query::hka_animation_destructor(e,crate::word_as(this)));
}

// Typed from 00dfe520
pub fn hka_default_animated_reference_frame_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    const FIELD_34: u32 = 0x34;
    const ARGUMENT: u32 = 0x10;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let me = this.addr();
    component_release_array_2(e, me + FIELD_34, ARGUMENT);
    e.mem.set_u32(me, BASE_VTABLE);
    if (flags & 1) != 0 {
        let alloc = component_allocator(e);
        let size = u32::from(e.mem.u16(me + FIELD_4));
        e.vcall(alloc, SLOT, &args![me, size]);
    }
    this
}

// Typed from 00dfe620
pub fn hka_bone_attachment_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_54: u32 = 0x54;
    const FIELD_50: u32 = 0x50;
    const FIELD_8: u32 = 8;
    const BASE_VTABLE: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(me + FIELD_54))
    );
    let attached = e.mem.u32(me + FIELD_50);
    if attached != 0 {
        e.call(0x00c9_05b0, &args![attached]);
    }
    e.mem.set_u32(me + FIELD_50, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(me + FIELD_8))
    );
    e.mem.set_u32(me, BASE_VTABLE);
    if (flags & 1) != 0 {
        let alloc = component_allocator(e);
        let size = u32::from(e.mem.u16(me + FIELD_4));
        e.vcall(alloc, SLOT, &args![me, size]);
    }
    this
}

// Typed from 00dfe9e0
pub fn hka_animation_binding_destructor(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 2;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let me = this.addr();
    component_release_array_2(e, me + FIELD_1C, ARGUMENT);
    component_release_array_2(e, me + FIELD_10, ARGUMENT);
    let animation = e.mem.u32(me + FIELD_C);
    if animation != 0 {
        e.call(0x00c9_05b0, &args![animation]);
    }
    e.mem.set_u32(me + FIELD_C, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(me + FIELD_8))
    );
    e.mem.set_u32(me, BASE_VTABLE);
}

// Typed from 00e00000
pub fn hkplinearparametriccurveclass_destruct(e: &mut Engine, this: Ptr) {
    const DATA_AT: u32 = 0x2c;
    const ELEMENT_SHIFT: u32 = 2;
    const DATA_AT_2: u32 = 0x20;
    const ELEMENT_SHIFT_2: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x3fff_ffff;
    const SLOT: u32 = 0x10;
    const RECORD: u32 = 0x8000_0000;
    const RECORD_2: u32 = 0x0102_e388;
    let me = this.addr();
    for (data_at, element_shift) in [(DATA_AT, ELEMENT_SHIFT), (DATA_AT_2, ELEMENT_SHIFT_2)] {
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + FIELD_10);
        let flags = e.mem.u32((me + data_at) + FIELD_8);
        e.mem.set_u32((me + data_at) + FIELD_4, 0);
        if (i32::from_ne_bytes(flags.to_ne_bytes())) >= 0 {
            let data = e.mem.u32(me + data_at);
            let bytes = (flags & MASK) << element_shift;
            e.vcall(allocator, SLOT, &args![data, bytes]);
        }
        e.mem.set_u32(me + data_at, 0);
        e.mem.set_u32((me + data_at) + FIELD_8, RECORD);
    }
    e.mem.set_u32(me, RECORD_2);
}

// Typed from 00e01150
pub fn hkp_compressed_sampled_height_field_shape_get_height_at_impl(
    e: &mut Engine,
    this: Ptr,
    x: i32,
    z: i32,
) -> f32 {
    const FIELD_10: u32 = 0x10;
    const FIELD_60: u32 = 0x60;
    const STRIDE: u32 = 2;
    const FIELD_74: u32 = 0x74;
    const FIELD_70: u32 = 0x70;
    let base = this.addr();
    let width = i32::from_ne_bytes(e.mem.u32(base + FIELD_10).to_ne_bytes());
    let index = u32::from_ne_bytes(width.wrapping_mul(z).wrapping_add(x).to_ne_bytes());
    let data = e.mem.u32(base + FIELD_60);
    let sample = e.mem.u16(data.wrapping_add(index.wrapping_mul(STRIDE)));
    let scale = e.mem.f32(base + FIELD_74);
    let offset = e.mem.f32(base + FIELD_70);
    ((x87_step(f64::from(sample)) * f64::from(scale)) + f64::from(offset)).single()
}

// Typed from 00e015d0
pub fn delete_word_array_owner(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 4;
    const RECORD: u32 = 0x0102_e388;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    let base = this.addr();
    component_release_array_2(e, base + FIELD_8, ARGUMENT);
    e.mem.set_u32(base, RECORD);
    if (flags & 1) != 0 {
        let allocator = component_allocator(e);
        let size = u32::from(e.mem.u16(base + FIELD_4));
        e.vcall(allocator, SLOT, &args![this, size]);
    }
    this
}

// Typed from 00e02e90
pub fn hk_offset_only_stream_writer_seek(e: &mut Engine, this: Ptr, offset: u32, mode: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const CASE: u32 = 2;
    const FIELD_C: u32 = 0xc;
    match mode {
        0 => e.mem.set_u32(this.addr() + FIELD_8, offset),
        1 => {
            let position = e.mem.u32(this.addr() + FIELD_8);
            e.mem
                .set_u32(this.addr() + FIELD_8, position.wrapping_add(offset));
        }
        CASE => {
            let end = e.mem.u32(this.addr() + FIELD_C);
            e.mem
                .set_u32(this.addr() + FIELD_8, end.wrapping_sub(offset));
        }
        _ => {}
    };
    component_raise_end(e, this);
    0
}

// Typed from 00e05a10
pub fn hk_memory_stream_reader_seek(e: &mut Engine, this: Ptr, offset: i32, whence: i32) -> u32 {
    const POSITION: u32 = 0xc;
    const CASE: i32 = 2;
    const SIZE: u32 = 0x10;
    let target = match whence {
        0 => offset,
        1 => (e.mem.i32(this.addr() + POSITION)).wrapping_add(offset),
        CASE => (e.mem.i32(this.addr() + SIZE)).wrapping_sub(offset),
        _ => -1,
    };
    if target < 0 {
        e.mem.set_u32(this.addr() + POSITION, 0);
        return 1;
    }
    let size = e.mem.i32(this.addr() + SIZE);
    if target > size {
        e.mem.set_i32(this.addr() + POSITION, size);
        return 1;
    }
    e.mem.set_i32(this.addr() + POSITION, target);
    0
}

// Typed from 00e05d10
pub fn hk_array_destruct_2(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x010d_77d8;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_114: u32 = 0x114;
    const FIELD_68: u32 = 0x68;
    const FIELD_5C: u32 = 0x5c;
    const ARGUMENT: u32 = 0x20;
    const FIELD_50: u32 = 0x50;
    const RECORD_2: u32 = 0x0102_e388;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    let first = e.mem.u32(base + FIELD_8);
    if first != 0 {
        e.call(0x00c9_05b0, &args![first]);
    }
    let second = e.mem.u32(base + FIELD_C);
    if second != 0 {
        e.call(0x00c9_05b0, &args![second]);
    }
    e.inline_helper()
        .call(0x00e0_5c20, &args![Ptr::<()>::new(base + FIELD_114)]);
    component_release_array_2(e, base + FIELD_68, 1);
    component_release_array_2(e, base + FIELD_5C, ARGUMENT);
    component_release_array_2(e, base + FIELD_50, 1);
    e.mem.set_u32(base, RECORD_2);
}

// Typed from 00e06aa0
pub fn hkp_mopp_default_assembler_release_node(e: &mut Engine, this: Ptr, node: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_74: u32 = 0x74;
    const FIELD_C: u32 = 0xc;
    const FIELD_70: u32 = 0x70;
    const SLOT: u32 = 0xc;
    let (this, node) = (this.addr(), node.addr());
    if (e.mem.u8(node + FIELD_4) == 0) && (e.mem.u8(this + FIELD_74) != 0) {
        let owner = e.mem.u32(this + FIELD_C);
        let first = e.mem.u32(node + FIELD_70);
        e.vcall(owner, SLOT, &args![first]);
        let owner = e.mem.u32(this + FIELD_C);
        let second = e.mem.u32(node + FIELD_74);
        e.vcall(owner, SLOT, &args![second]);
        e.mem.set_u32(node + FIELD_70, 0);
        e.mem.set_u32(node + FIELD_74, 0);
    }
}

// Typed from 00e06b50
pub fn hkpmoppdefaultassembler_initialize_offset(
    e: &mut Engine,
    _this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
) {
    const FIELD_34: u32 = 0x34;
    const FIELD_24: u32 = 0x24;
    const FIELD_38: u32 = 0x38;
    const LIMIT: u32 = 0x20;
    const LIMIT_2: u32 = 2;
    const LIMIT_3: u32 = 0x100;
    const LIMIT_4: u32 = 0x0001_0000;
    let (first, second, third) = (first.addr(), second.addr(), third.addr());
    let carried = e.mem.u32(second + FIELD_34);
    e.mem.set_u32(third + FIELD_34, carried);
    let base = e.mem.u32(first + FIELD_24);
    let own = e.mem.u32(third + FIELD_38);
    let size = own
        .wrapping_sub(e.mem.u32(second + FIELD_34))
        .wrapping_add(base);
    if size < LIMIT {
        return;
    }
    if (own <= LIMIT_2) && (size < LIMIT_3) {
        return;
    }
    let other = e.mem.u32(second + FIELD_38);
    let reset = (((own < LIMIT) && (other >= LIMIT)) || ((own < LIMIT_3) && (other >= LIMIT_3)))
        || ((own < LIMIT_4) && (other >= LIMIT_4));
    if reset {
        e.mem.set_u32(third + FIELD_34, base);
    }
}

// Typed from 00e06db0
pub fn hkpmoppdefaultassembler_invoke_offset(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
) {
    const FIELD_44: u32 = 0x44;
    const FIELD_40: u32 = 0x40;
    let (first, second, third) = (first.addr(), second.addr(), third.addr());
    if e.mem.u32(first) == 0 {
        if e.mem.u32(third + FIELD_44) != 0 {
            return;
        }
        let value = e.mem.i32(third + FIELD_40);
        if value == 0 {
            return;
        }
        e.inline_helper()
            .call(0x00e0_6bc0, &engine_core::args![this, 0u32, value]);
    } else {
        if e.mem.u32(third + FIELD_44) != 0 {
            return;
        }
        if e.mem.u32(second + FIELD_44) == 0 {
            return;
        }
        let value = e.mem.i32(third + FIELD_40);
        e.inline_helper()
            .call(0x00e0_6bc0, &engine_core::args![this, 0u32, value]);
    }
}

// Typed from 00e08380
pub fn copy_code_and_embed_terminals(
    e: &mut Engine,
    generator: Ptr,
    assembler: Ptr,
    source: Ptr,
    terminals: Ptr,
) -> i32 {
    const FIELD_C: u32 = 0xc;
    const MASK: u32 = 3;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 4;
    const STEP: u32 = 0x7f;
    const MASK_2: u32 = 0xffff_ff80;
    const SLOT_2: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_14: u32 = 0x14;
    let (generator, assembler, source, terminals) = (
        generator.addr(),
        assembler.addr(),
        source.addr(),
        terminals.addr(),
    );
    let padding = e.mem.u32(source + FIELD_C).wrapping_neg() & MASK;
    if e.mem.u32(assembler + FIELD_1C) == 0 {
        e.mem.set_u32(terminals + FIELD_4, 0);
    }
    let count = e.mem.u32(terminals + FIELD_4);
    if count != 0 {
        let data = e.mem.u32(terminals);
        let object = e.mem.u32(assembler + FIELD_1C);
        let size = e.vcall(object, SLOT, &args![data, count]).u32();
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_6a60, crate::havok::data_objects::hkp_mopp_code_generator_pad(e, crate::word_as(Ptr::<()>::new(generator)), crate::word_as(i32::from_ne_bytes(size.to_ne_bytes()))); inline);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let cursor = e.mem.u32(router);
        let rounded = size.wrapping_add(STEP) & MASK_2;
        e.mem.set_u32(router, rounded.wrapping_add(cursor));
        let object = e.mem.u32(assembler + FIELD_1C);
        let count = e.mem.u32(terminals + FIELD_4);
        let data = e.mem.u32(terminals);
        e.vcall(object, SLOT_2, &args![data, count, cursor]);
        let target = e
            .mem
            .u32(generator + FIELD_10)
            .wrapping_sub(e.mem.u32(generator + FIELD_C))
            .wrapping_add(e.mem.u32(generator + FIELD_8));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00cb_1260,
            crate::dispatch::forward::hk_string_mem_cpy(
                e,
                crate::word_as(target),
                crate::word_as(cursor),
                crate::word_as(size)
            )
        );
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        e.mem.set_u32(router, cursor);
    }
    let start = e.mem.u32(generator + FIELD_C);
    let length = e.mem.u32(source + FIELD_C);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_6a60, crate::havok::data_objects::hkp_mopp_code_generator_pad(e, crate::word_as(Ptr::<()>::new(generator)), crate::word_as(i32::from_ne_bytes(length.wrapping_add(padding).to_ne_bytes()))); inline);
    let from = e
        .mem
        .u32(source + FIELD_10)
        .wrapping_add(e.mem.u32(source + FIELD_8))
        .wrapping_sub(length);
    let to = e
        .mem
        .u32(generator + FIELD_10)
        .wrapping_add(e.mem.u32(generator + FIELD_8))
        .wrapping_sub(e.mem.u32(generator + FIELD_C));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1260,
        crate::dispatch::forward::hk_string_mem_cpy(
            e,
            crate::word_as(to),
            crate::word_as(from),
            crate::word_as(length)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e0_6480,
        crate::havok::callbacks::hkp_mopp_code_generator_validate_jump_commands(
            e,
            crate::word_as(source)
        )
    );
    let offset = i32::from_ne_bytes(
        e.mem
            .u32(generator + FIELD_C)
            .wrapping_sub(e.mem.u32(source + FIELD_C))
            .to_ne_bytes(),
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_8320, crate::havok::data_objects::copy_jump_command_info(e, crate::word_as(Ptr::<()>::new(generator + FIELD_14)), crate::word_as(Ptr::<()>::new(source + FIELD_14)), crate::word_as(offset)); inline);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e0_6480,
        crate::havok::callbacks::hkp_mopp_code_generator_validate_jump_commands(
            e,
            crate::word_as(generator)
        )
    );
    i32::from_ne_bytes(
        e.mem
            .u32(generator + FIELD_C)
            .wrapping_sub(start)
            .to_ne_bytes(),
    )
}

// Typed from 00e08470
pub fn hkp_mopp_default_assembler_assemble_jump_chunk_command(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
) -> i32 {
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_40: u32 = 0x40;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_38: u32 = 0x38;
    const FIELD_14: u32 = 0x14;
    const FIELD_4: u32 = 4;
    let (this_addr, node_addr) = (this.addr(), node.addr());
    let generator = e.mem.u32(this_addr + FIELD_10);
    let start = e.mem.u32(generator + FIELD_C);
    let target = e.mem.u32(node_addr + FIELD_40);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e0_6c20,
        crate::havok::operations::hkpmoppdefaultassembler_query(
            e,
            crate::word_as(this),
            crate::word_as(target)
        )
    );
    let generator = e.mem.u32(this_addr + FIELD_10);
    let used = e.mem.u32(generator + FIELD_C);
    e.mem.set_u32(node_addr + FIELD_5C, used);
    e.mem.set_u8(node_addr + FIELD_38, 1);
    let generator = e.mem.u32(this_addr + FIELD_10);
    let slot = component_array_push_slot(e, generator + FIELD_14);
    let target = e.mem.u32(node_addr + FIELD_40);
    e.mem.set_u32(slot + FIELD_4, target);
    e.mem.set_u32(slot, used);
    let generator = e.mem.u32(this_addr + FIELD_10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e0_6480,
        crate::havok::callbacks::hkp_mopp_code_generator_validate_jump_commands(
            e,
            crate::word_as(generator)
        )
    );
    i32::from_ne_bytes(used.wrapping_sub(start).to_ne_bytes())
}

// Typed from 00e094a0
pub fn hkp_mopp_assembler_node_info_update_extents(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    origin: Ptr,
) {
    const COUNT: u32 = 3;
    const FIELD_C: u32 = 0xc;
    const VALUE: u32 = 8;
    const VALUE_2: u32 = 4;
    const FIELD_10: u32 = 0x10;
    let (this, node, origin) = (this.addr(), node.addr(), origin.addr());
    for lane in 0..COUNT {
        let scale = engine_core::x87::x87_quiet(e.mem.f32(origin + FIELD_C));
        let bound = e.mem.u32((node + FIELD_C) + VALUE * lane);
        let start = e.mem.u32(origin + VALUE_2 * lane);
        let product = f32::from_bits(x87_steps!(((R::load(bound) - R::load(start))
            * R::load(scale.to_bits()))
        .store()));
        let low = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_fe20, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_hk_floor_to_int(e,crate::word_as(product.to_bits())); registers product.to_bits()).u32();
        e.mem.set_u32((this + FIELD_C) + VALUE * lane, low);
        let scale = engine_core::x87::x87_quiet(e.mem.f32(origin + FIELD_C));
        let bound = e.mem.u32((node + FIELD_10) + VALUE * lane);
        let start = e.mem.u32(origin + VALUE_2 * lane);
        let product = f32::from_bits(x87_steps!(((R::load(bound) - R::load(start))
            * R::load(scale.to_bits()))
        .store()));
        let high = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_fe20, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_hk_floor_to_int(e,crate::word_as(product.to_bits())); registers product.to_bits())
            .u32()
            .wrapping_add(1);
        e.mem.set_u32((this + FIELD_10) + VALUE * lane, high);
    }
}

// Typed from 00e0bfe0
pub fn print_single_node_values(e: &mut Engine, stream: u32, total: f32, node: Ptr) {
    const COUNT: u32 = 8;
    const COUNTS: u32 = 0x20;
    const VALUE: u32 = 2;
    const NODE_NAME: u32 = 0x4c;
    const FRAME_BYTES: u32 = 0x134;
    const FIELD_4: u32 = 4;
    const HUNDRED: u32 = 0x0101_7a40;
    const ARGUMENT: u32 = 0xc8;
    const RECORD: u32 = 0x010e_a680;
    const RECORD_2: u32 = 0x010e_a678;
    const RECORD_3: u32 = 0x010e_a66c;
    const RECORD_4: u32 = 0x010e_a674;
    const VALUE_2: u32 = 4;
    const RECORD_5: u32 = 0x010e_a660;
    const RECORD_6: u32 = 0x0101_2648;
    let node = node.addr();
    let mut count = 0u32;
    for slot in 0..COUNT {
        let value = u32::from(e.mem.u16((node + COUNTS) + VALUE * slot));
        if value > count {
            count = value;
        }
    }
    let name = e.mem.u32(node + NODE_NAME);
    e.with_stack(FRAME_BYTES, |e, buffer| {
        let buffer = buffer.addr();
        if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            total.to_bits(),
        ))) > 0.0f64
        {
            let (value, hundred) = (e.mem.u32(node + FIELD_4), e.mem.f64(HUNDRED));
            let percent =
                x87_steps!((R::load(value) * R::narrow(hundred) / R::load(total.to_bits())).wide());
            e.call(
                0x00cb_0f60,
                &args![buffer, ARGUMENT, RECORD, name, count, percent],
            );
        } else {
            e.call(0x00cb_0f60, &args![buffer, ARGUMENT, RECORD_2, name, count]);
        }
        engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, RECORD_3, buffer, RECORD_4]
        ); registers stream, RECORD_3, buffer, RECORD_4
    );
        for slot in 0..COUNT {
            if (e.mem.u16((node + COUNTS) + VALUE * slot)) != 0 {
                let value = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
                    e.mem.u32(node + VALUE_2 * slot),
                )));
                engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, RECORD_5, value]
        ); registers stream, RECORD_5, value
    );
            }
        }
        engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0410,
        crate::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments(
            e, &args![stream, RECORD_6]
        ); registers stream, RECORD_6
    );
    });
}

// Typed from 00e0d000
pub fn hkmonitorstreamanalyzer_node(
    e: &mut Engine,
    this: Ptr,
    parent: Ptr,
    name: u32,
    kind: u32,
) -> Ptr {
    const CHILDREN: u32 = 0x30;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const NOT_OWNED: u32 = 0x8000_0000;
    const FIELD_48: u32 = 0x48;
    const NODE_NAME: u32 = 0x4c;
    const NODE_FLAGS: u32 = 0x50;
    const NODE_KIND: u32 = 0x54;
    const COUNT: u32 = 8;
    const VALUE: u32 = 4;
    const COUNTS: u32 = 0x20;
    const VALUE_2: u32 = 2;
    const START_TIME: u32 = 0x40;
    let node = this.addr();
    e.mem.set_u32(node + CHILDREN, 0);
    e.mem.set_u32((node + CHILDREN) + FIELD_4, 0);
    e.mem.set_u32((node + CHILDREN) + FIELD_8, NOT_OWNED);
    e.mem.set_u32(node + FIELD_48, parent.addr());
    e.mem.set_u32(node + NODE_NAME, name);
    e.mem.set_u32(node + NODE_FLAGS, 0);
    e.mem.set_u32(node + NODE_KIND, kind);
    if parent.addr() != 0 {
        let allocator = component_allocator(e);
        component_push_word_3(e, allocator, parent.addr() + CHILDREN, node);
    }
    for slot in 0..COUNT {
        e.mem.set_u32(node + VALUE * slot, 0);
        e.mem.set_u16((node + COUNTS) + VALUE_2 * slot, 0);
    }
    e.mem.set_f64(node + START_TIME, 0.0f64);
    this
}

// Typed from 00e10740
pub fn get_offset_4(e: &mut Engine, a: u32, b: u32) -> u32 {
    const FIELD_4: u32 = 4;
    u32::from(e.mem.f32(b + FIELD_4) > e.mem.f32(a + FIELD_4))
}

// Typed from 00e12920
pub fn mesh_is_closed_manifold(e: &mut Engine, this: Ptr) -> bool {
    const MESH_TRIANGLE_HEAD: u32 = 0x2c;
    const COUNT: u32 = 3;
    const TRIANGLE_LINK_0: u32 = 0x14;
    const VALUE: u32 = 4;
    const MASK: u32 = 0xffff_fffc;
    const ELEMENT_NEXT: u32 = 0;
    let mut triangle = e.mem.u32(this.addr() + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        for slot in 0..COUNT {
            if ((e.mem.u32((triangle + TRIANGLE_LINK_0) + VALUE * slot)) & MASK) == 0 {
                return false;
            }
        }
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
    true
}

// Typed from 00e29250
pub fn hk_matrix3_invoke_matrix3_set_transpose(e: &mut Engine, target: Ptr, source: Ptr) {
    const FIELD_30: u32 = 0x30;
    const FIELD_60: u32 = 0x60;
    const FIELD_90: u32 = 0x90;
    let (target, source) = (target.addr(), source.addr());
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_4ba0,
        crate::havok::maths::set_transpose(e, crate::word_as(target), crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_4ba0,
        crate::havok::maths::set_transpose(
            e,
            crate::word_as(target + FIELD_30),
            crate::word_as(source + FIELD_60)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_4ba0,
        crate::havok::maths::set_transpose(
            e,
            crate::word_as(target + FIELD_60),
            crate::word_as(source + FIELD_30)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_4ba0,
        crate::havok::maths::set_transpose(
            e,
            crate::word_as(target + FIELD_90),
            crate::word_as(source + FIELD_90)
        )
    );
}

// Typed from 00e2baa0
pub fn initialize_offset_2(e: &mut Engine, object: Ptr, source: Ptr, extra: u32) {
    const FIELD_14: u32 = 0x14;
    const RECORD: u32 = 0x3f80_0000;
    const FIELD_18: u32 = 0x18;
    const FIELD_30: u32 = 0x30;
    const FIELD_24: u32 = 0x24;
    const FIELD_20: u32 = 0x20;
    const FIELD_28: u32 = 0x28;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const STEP: u32 = 0x10;
    let (object, source) = (object.addr(), source.addr());
    e.mem.set_u32(object + FIELD_14, RECORD);
    e.mem.set_u8(object + FIELD_18, 0);
    let first = e.mem.u32(source + FIELD_30);
    e.mem.set_u32(object + FIELD_24, first);
    let second = e.mem.u32(source + FIELD_30);
    e.mem.set_u32(object + FIELD_20, source);
    e.mem.set_u32(object + FIELD_28, second);
    let third = e.mem.u32(source + FIELD_24);
    e.mem.set_u32(object + FIELD_1C, source);
    e.mem.set_u32(object + FIELD_50, third);
    let selected = if e.mem.i8(source + FIELD_20) != 0 {
        extra
    } else {
        0u32
    };
    if selected != 0 {
        e.mem
            .set_u32(object + FIELD_54, selected.wrapping_add(STEP));
    } else {
        e.mem.set_u32(object + FIELD_54, 0);
    }
}

// Typed from 00e2fbc0
pub fn hka_wavelet_compressed_animation_sample_individual_transform_tracks(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    count: u32,
    out: u32,
) {
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    const IDENTITY_ROTATION: u32 = 0x010c_71b0;
    const FIELD_10: u32 = 0x10;
    const ONE: u32 = 0x0101_2068;
    const FIELD_20: u32 = 0x20;
    const STEP: u32 = 0x30;
    let mut at = out;
    for _ in 0..count {
        for lane in 0..COUNT {
            e.mem.set_u32(at + VALUE * lane, 0);
        }
        for lane in 0..COUNT {
            let word = e.mem.u32(IDENTITY_ROTATION + VALUE * lane);
            e.mem.set_u32((at + FIELD_10) + VALUE * lane, word);
        }
        let one = e.mem.u32(ONE);
        for lane in 0..COUNT {
            e.mem.set_u32((at + FIELD_20) + VALUE * lane, one);
        }
        at = at.wrapping_add(STEP);
    }
}

// Typed from 00e31510
pub fn initialize_case(e: &mut Engine, size: u32, cursor: Ptr) {
    const CASE: u32 = 2;
    const CASE_2: u32 = 4;
    const STEP: u32 = 3;
    const STEP_2: u32 = 2;
    match size {
        CASE => {
            let at = e.mem.u32(cursor.addr());
            component_swap_bytes_at(e, at, at.wrapping_add(1));
        }
        CASE_2 => {
            let at = e.mem.u32(cursor.addr());
            component_swap_bytes_at(e, at, at.wrapping_add(STEP));
            let at = e.mem.u32(cursor.addr());
            component_swap_bytes_at(e, at.wrapping_add(1), at.wrapping_add(STEP_2));
        }
        _ => {}
    };
    let at = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), at.wrapping_add(size));
}

// Typed from 00e31570
pub fn update_mask(e: &mut Engine, flags: u8, cursor: Ptr) -> u32 {
    const MASK: u8 = 0xf0;
    const ARGUMENT_1: u32 = 2;
    const STEP: u32 = 2;
    const STEP_2: u32 = 3;
    if (flags & MASK) == 0 {
        return u32::MAX;
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_1510,
        crate::havok::allocator_tables::initialize_case(
            e,
            crate::word_as(ARGUMENT_1),
            crate::word_as(cursor)
        ); inline);
    let at = e.mem.u32(cursor.addr());
    let skip = u32::from(e.mem.u8(at));
    let length = u32::from(e.mem.u16(at.wrapping_sub(STEP)));
    e.mem.set_u32(
        cursor.addr(),
        at.wrapping_add(skip)
            .wrapping_add(length)
            .wrapping_add(STEP_2),
    );
    length
}

// Typed from 00e317c0
pub fn hk_array_update_in_order(e: &mut Engine, value: u8, array: Ptr) {
    component_push_byte(e, array.addr(), value);
}

// Typed from 00e32f10
pub fn hkasplinecompressedanimation_update_knot_search(
    e: &mut Engine,
    cursor: u32,
    count_out: u32,
    degree_out: u32,
    key: u32,
    scale: f32,
    floats_out: u32,
) -> u32 {
    const STEP: u32 = 2;
    const STRIDE: u32 = 2;
    const STRIDE_2: u32 = 4;
    let at = e.mem.u32(cursor);
    let count = u32::from(e.mem.u16(at));
    let degree_at = at.wrapping_add(STEP);
    let degree = u32::from(e.mem.u8(degree_at));
    let knots = degree_at.wrapping_add(1);
    e.mem.set_u32(cursor, knots);
    let span = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_2d90,
        crate::havok::animation_tracks::find_knot_span(
            e,
            crate::word_as(count),
            crate::word_as(degree),
            crate::word_as(key),
            crate::word_as(knots)
        )
    ))
    .u32();
    let scale = f64::from(engine_core::x87::x87_quiet(scale));
    for k in 0..degree.wrapping_mul(STRIDE) {
        let index = knots
            .wrapping_sub(degree)
            .wrapping_add(k)
            .wrapping_add(span)
            .wrapping_add(1);
        let knot = f64::from(e.mem.u8(index));
        e.mem.set_f32(
            floats_out.wrapping_add(k.wrapping_mul(STRIDE_2)),
            crate::native::to_float(knot * scale),
        );
    }
    let end = degree
        .wrapping_add(count)
        .wrapping_add(1)
        .wrapping_add(knots)
        .wrapping_add(1);
    e.mem.set_u32(cursor, end);
    e.mem.set_u32(count_out, count);
    e.mem.set_u32(degree_out, degree);
    span
}

// Typed from 00e38b20
pub fn hkp_vehicle_instance_constructor(e: &mut Engine, this: Ptr, entity: u32) -> Ptr {
    const RECORD: u32 = 0x010d_f34c;
    const ARRAY: u32 = 0x48;
    const ARRAY_2: u32 = 0xa0;
    const ARRAY_3: u32 = 0xc0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const RECORD_2: u32 = 0x8000_0000;
    const LIMIT: u32 = 0x54;
    const LIMIT_2: u32 = 0x98;
    const STRIDE: u32 = 4;
    const LIMIT_3: u32 = 0x1c;
    const LIMIT_4: u32 = 0x44;
    const FIELD_9C: u32 = 0x9c;
    let t = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_b260,
        crate::havok::methods::hkp_unary_action_hkp_unary_action(
            e,
            crate::word_as(t),
            crate::word_as(entity),
            0u32
        )
    );
    e.mem.set_u32(t, RECORD);
    for array in [ARRAY, ARRAY_2, ARRAY_3] {
        e.mem.set_u32(t + array, 0);
        e.mem.set_u32((t + array) + FIELD_4, 0);
        e.mem.set_u32((t + array) + FIELD_8, RECORD_2);
    }
    for offset in (LIMIT..=LIMIT_2).step_by(STRIDE as usize) {
        e.mem.set_f32(t + offset, 0.0f32);
    }
    for offset in (LIMIT_3..=LIMIT_4).step_by(STRIDE as usize) {
        e.mem.set_u32(t + offset, 0);
    }
    e.mem.set_u32(t + FIELD_9C, 0);
    this
}

// Typed from 00e3af40
pub fn hkp_stiff_spring_chain_data_get_constraint_info(e: &mut Engine, this: Ptr, info: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const VALUE: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const VALUE_2: u32 = 0xc;
    const FIELD_1C: u32 = 0x1c;
    const STRIDE: u32 = 0x50;
    const STEP: u32 = 0x33;
    const MASK: u32 = 0xffff_fff0;
    const STEP_2: u32 = 0x10;
    let (this, info) = (this.addr(), info.addr());
    e.mem.set_u32(info + FIELD_10, this + FIELD_C);
    e.mem.set_u32(info + FIELD_8, 0);
    e.mem.set_u32(info + FIELD_C, 0);
    e.mem.set_u32(info, 0);
    e.mem.set_u32(info + FIELD_4, VALUE);
    e.mem.set_u32(info + FIELD_14, VALUE_2);
    let count = e.mem.u32(this + FIELD_1C);
    let size = (count.wrapping_mul(STRIDE).wrapping_add(STEP) & MASK).wrapping_add(STEP_2);
    e.mem.set_u32(info + FIELD_4, size);
    e.mem.set_u32(info + FIELD_8, count);
    e.mem.set_u32(info + FIELD_C, count);
}

// Typed from 00e3b550
pub fn hkp_rotational_constraint_data_is_valid(e: &mut Engine, this: Ptr, valid: Ptr) -> Ptr {
    const ORTHONORMAL_TOLERANCE: u32 = 0x0101_7d00;
    const FRAME_BYTES: u32 = 2;
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 0x50;
    const FIELD_1: u32 = 1;
    let tolerance = engine_core::x87::x87_quiet_bits(e.mem.u32(ORTHONORMAL_TOLERANCE));
    let result = e.with_stack(FRAME_BYTES, |e, buffer| {
        let buffer = buffer.addr();
        let first = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2e70, crate::havok::world_utilities::hkrotation_state::hk_rotation_is_orthonormal(e,crate::word_as(this.addr().wrapping_add(STEP)),crate::word_as(buffer),crate::word_as(tolerance)); registers this.addr().wrapping_add(STEP), buffer, tolerance)
            .u32();
        if e.mem.u8(first) != 0 {
            let second = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2e70, crate::havok::world_utilities::hkrotation_state::hk_rotation_is_orthonormal(e,crate::word_as(this.addr().wrapping_add(STEP_2)),crate::word_as(buffer + FIELD_1),crate::word_as(tolerance)); registers this.addr().wrapping_add(STEP_2),
                        buffer + FIELD_1,
                        tolerance)
                .u32();
            return e.mem.u8(second) != 0;
        }
        false
    });
    e.mem.set_u8(valid.addr(), u8::from(result));
    valid
}

// Typed from 00e3e670
pub fn hkx_vertex_buffer_copy(e: &mut Engine, this: Ptr, other: Ptr, resize: u8) {
    const FIELD_5C: u32 = 0x5c;
    const FIELD_44: u32 = 0x44;
    const ARRAY: u32 = 0x38;
    const STRIDE: u32 = 0x58;
    const ARRAY_2: u32 = 0x2c;
    const STRIDE_2: u32 = 0x54;
    const ELEMENT: u32 = 2;
    const ARRAY_3: u32 = 0x20;
    const STRIDE_3: u32 = 0x50;
    const ELEMENT_2: u32 = 4;
    const ARRAY_4: u32 = 0x14;
    const STRIDE_4: u32 = 0x4c;
    const ARRAY_5: u32 = 8;
    const STRIDE_5: u32 = 0x48;
    const ELEMENT_3: u32 = 0x10;
    let (base, other_base) = (this.addr(), other.addr());
    let same = engine_core::typed_call!(crate::havok::FAMILY, 0x00e3_dee0, crate::havok::scene_attributes::hkxvertexdescription_vertex_match::hkx_vertex_description_operator_eq(e,crate::word_as(base + FIELD_5C),crate::word_as(other_base + FIELD_5C)));
    if resize != 0 {
        let count = e.mem.i32(other_base + FIELD_44);
        e.inline_helper().call(
            0x00e3_e3a0,
            &args![this, count, Ptr::<()>::new(base + FIELD_5C)],
        );
    }
    if same {
        let mut count = e.mem.u32(other_base + FIELD_44);
        let mine = e.mem.u32(base + FIELD_44);
        if count >= mine {
            count = mine;
        }
        for (array, stride, _, _) in [
            (ARRAY, STRIDE, 0, 1),
            (ARRAY_2, STRIDE_2, 1, ELEMENT),
            (ARRAY_3, STRIDE_3, ELEMENT, ELEMENT_2),
            (ARRAY_4, STRIDE_4, ELEMENT, ELEMENT_2),
            (ARRAY_5, STRIDE_5, ELEMENT_2, ELEMENT_3),
        ] {
            let size = e.mem.u32(base + stride);
            if size > 0 {
                let to = e.mem.u32(base + array);
                let from = e.mem.u32(other_base + array);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00cb_1260,
                    crate::dispatch::forward::hk_string_mem_cpy(
                        e,
                        crate::word_as(to),
                        crate::word_as(from),
                        crate::word_as(size.wrapping_mul(count))
                    )
                );
            }
        }
    } else {
        let mut index = 0u32;
        if e.mem.u32(other_base + FIELD_44) > 0 {
            loop {
                e.inline_helper().call(
                    0x00e3_e030,
                    &args![
                        this,
                        other,
                        i32::from_ne_bytes(index.to_ne_bytes()),
                        i32::from_ne_bytes(index.to_ne_bytes())
                    ],
                );
                index = index.wrapping_add(1);
                if index >= e.mem.u32(other_base + FIELD_44) {
                    break;
                }
            }
        }
    }
}

// Typed from 00e40cb0
pub fn hka_footstep_analysis_info_destructor(e: &mut Engine, this: Ptr) {
    const INFO_VTABLE: u32 = 0x010e_bd64;
    const ARRAY: u32 = 0x80;
    const ARRAY_2: u32 = 0x74;
    const ARRAY_3: u32 = 0x68;
    const ARRAY_4: u32 = 0x5c;
    const ARRAY_5: u32 = 0x50;
    const ARRAY_6: u32 = 0x44;
    const ARGUMENT: u32 = 4;
    const ARRAY_7: u32 = 0x38;
    const ARRAY_8: u32 = 0x2c;
    const ARRAY_9: u32 = 0x20;
    const ARRAY_10: u32 = 0x14;
    const ARRAY_11: u32 = 8;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let t = this.addr();
    e.mem.set_u32(t, INFO_VTABLE);
    for array in [ARRAY, ARRAY_2, ARRAY_3, ARRAY_4, ARRAY_5, ARRAY_6] {
        component_release_array_2(e, t + array, ARGUMENT);
    }
    for array in [ARRAY_7, ARRAY_8, ARRAY_9, ARRAY_10, ARRAY_11] {
        component_release_array_2(e, t + array, 1);
    }
    e.mem.set_u32(t, BASE_VTABLE);
}

// Typed from 00e41e20
pub fn hk_array_destruct_3(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x010e_58c8;
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 4;
    const RECORD_2: u32 = 0x0102_e388;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    component_release_array_2(e, base + FIELD_8, ARGUMENT);
    e.mem.set_u32(base, RECORD_2);
}

// Typed from 00e43c30
pub fn get_current_ratio(e: &mut Engine, this: Ptr, _unused_1: u32, output: Ptr) -> f32 {
    const FIELD_D: u32 = 0xd;
    const M_REVERSE_GEAR_RATIO: u32 = 0x18;
    const FIELD_E: u32 = 0xe;
    const M_GEARS_RATIO: u32 = 0x1c;
    const STRIDE: u32 = 4;
    const M_PRIMARY_TRANSMISSION_RATIO: u32 = 0x10;
    let ratio = if (e.mem.u8(output.addr() + FIELD_D)) != 0 {
        -engine_core::x87::x87_quiet(e.mem.f32(this.byte_add(M_REVERSE_GEAR_RATIO).addr()))
    } else {
        let gear = i32::from(i8::from_ne_bytes(
            (e.mem.u8(output.addr() + FIELD_E)).to_ne_bytes(),
        ));
        let ratios = (Ptr::<()>::new(e.mem.u32(this.byte_add(M_GEARS_RATIO).addr()))).addr();
        engine_core::x87::x87_quiet(e.mem.f32(
            ratios.wrapping_add((u32::from_ne_bytes(gear.to_ne_bytes())).wrapping_mul(STRIDE)),
        ))
    };
    let primary = f64::from(engine_core::x87::x87_quiet(
        e.mem
            .f32(this.byte_add(M_PRIMARY_TRANSMISSION_RATIO).addr()),
    ));
    engine_core::x87::x87_quiet(crate::native::to_float(primary * f64::from(ratio)))
}

// Typed from 00e43d00
pub fn calc_main_transmitted_torque(e: &mut Engine, this: Ptr, instance: Ptr, output: Ptr) -> f32 {
    const FIELD_F: u32 = 0xf;
    const FIELD_B4: u32 = 0xb4;
    const SLOT: u32 = 0x20;
    if (e.mem.u8(output.addr() + FIELD_F)) != 0 {
        return 0.0f32;
    }
    let factor = engine_core::x87::x87_quiet(e.mem.f32(instance.addr() + FIELD_B4));
    let ratio = e.vcall(this.addr(), SLOT, &args![instance, output]).f32();
    engine_core::x87::x87_quiet(crate::native::to_float(
        f64::from(ratio) * f64::from(factor),
    ))
}

// Typed from 00e43ea0
pub fn update_current_gear(
    e: &mut Engine,
    this: Ptr,
    delta_time: f32,
    _unused_2: u32,
    output: Ptr,
) {
    const FIELD_F: u32 = 0xf;
    const FIELD_10: u32 = 0x10;
    const FIELD_D: u32 = 0xd;
    const M_DOWNSHIFT_RPM: u32 = 8;
    const FIELD_E: u32 = 0xe;
    const M_CLUTCH_DELAY_TIME: u32 = 0x14;
    const M_UPSHIFT_RPM: u32 = 0xc;
    const FIELD_1: i32 = 1;
    const M_GEARS_RATIO_SIZE: u32 = 0x20;
    let out = output.addr();
    let shifting = e.mem.u8(out + FIELD_F) != 0;
    let countdown = engine_core::x87::x87_quiet(e.mem.f32(out + FIELD_10));
    let remaining = f32::from_bits(x87_steps!((R::load(countdown.to_bits())
        - R::load(delta_time.to_bits()))
    .store()));
    e.mem.set_f32(out + FIELD_10, remaining);
    if shifting && (remaining <= 0.0f32) {
        e.mem.set_u8(out + FIELD_F, 0);
    }
    if e.mem.u8(out + FIELD_D) != 0 {
        return;
    }
    let rpm = engine_core::x87::x87_quiet(e.mem.f32(out));
    if e.mem.f32(this.byte_add(M_DOWNSHIFT_RPM).addr()) > rpm {
        let gear = e.mem.u8(out + FIELD_E);
        if (i8::from_ne_bytes(gear.to_ne_bytes())) > 0 {
            e.mem.set_u8(out + FIELD_E, gear.wrapping_sub(1));
            let delay =
                engine_core::x87::x87_quiet(e.mem.f32(this.byte_add(M_CLUTCH_DELAY_TIME).addr()));
            e.mem.set_f32(out + FIELD_10, delay);
            e.mem.set_u8(out + FIELD_F, 1);
        }
    }
    let rpm = engine_core::x87::x87_quiet(e.mem.f32(out));
    if e.mem.f32(this.byte_add(M_UPSHIFT_RPM).addr()) < rpm {
        let gear = e.mem.u8(out + FIELD_E);
        let next = i32::from(i8::from_ne_bytes(gear.to_ne_bytes())) + FIELD_1;
        if next < e.mem.i32(this.byte_add(M_GEARS_RATIO_SIZE).addr()) {
            e.mem.set_u8(out + FIELD_E, gear.wrapping_add(1));
            let delay =
                engine_core::x87::x87_quiet(e.mem.f32(this.byte_add(M_CLUTCH_DELAY_TIME).addr()));
            e.mem.set_f32(out + FIELD_10, delay);
            e.mem.set_u8(out + FIELD_F, 1);
        }
    }
}

// Typed from 00e44d20
pub fn hkpprojectilegun_set_offset(e: &mut Engine, this: Ptr, step: f32) {
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const SLOT: u32 = 0x14;
    let projectile = this.addr();
    if (e.mem.u8(projectile + FIELD_C) & 1) != 0 {
        return;
    }
    let age = f64::from(engine_core::x87::x87_quiet(
        e.mem.f32(projectile + FIELD_14),
    ));
    let step = engine_core::x87::x87_quiet(step);
    e.mem.set_f32(
        projectile + FIELD_14,
        crate::native::to_float(age + f64::from(step)),
    );
    e.vcall(projectile, SLOT, &args![step]);
}

// Typed from 00e44de0
pub fn hkpprojectilegun_invoke_offset(e: &mut Engine, this: Ptr, step: f32) {
    const FIELD_30: u32 = 0x30;
    let gun = this.addr();
    let count = e.mem.i32(gun + FIELD_30);
    for index in 0..count {
        let projectile = super::simulation_operations::component_projectile_at(
            e,
            gun,
            u32::from_ne_bytes(index.to_ne_bytes()),
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e4_4d20,
            crate::havok::allocator_tables::hkpprojectilegun_set_offset(
                e,
                crate::word_as(Ptr::<()>::new(projectile)),
                crate::word_as(engine_core::x87::x87_quiet(step))
            ); inline);
    }
}

// Typed from 00e44e10
pub fn hkpprojectilegun_clear_offset(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const FIELD_C: u32 = 0xc;
    const MASK: u8 = 0xfd;
    let gun = this.addr();
    let count = e.mem.i32(gun + FIELD_30);
    for index in 0..count {
        let projectile = super::simulation_operations::component_projectile_at(
            e,
            gun,
            u32::from_ne_bytes(index.to_ne_bytes()),
        );
        let flags = e.mem.u8(projectile + FIELD_C);
        e.mem.set_u8(projectile + FIELD_C, flags & MASK);
    }
}

// Typed from 00e44eb0
pub fn hkp_projectile_gun_clear_projectiles(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    let gun = this.addr();
    let count = e.mem.i32(gun + FIELD_30);
    for index in 0..count {
        let projectile = super::simulation_operations::component_projectile_at(
            e,
            gun,
            u32::from_ne_bytes(index.to_ne_bytes()),
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e4_4c70,
            crate::havok::methods::hkpprojectilegun_set_offset(
                e,
                crate::word_as(Ptr::<()>::new(projectile))
            )
        );
        e.call(0x00c9_05b0, &args![projectile]);
    }
    e.mem.set_u32(gun + FIELD_30, 0);
}

// Typed from 00e45090
pub fn hkpprojectilegun_set_step(e: &mut Engine, this: Ptr, word: u32) {
    const STEP: u32 = 8;
    const SLOT: u32 = 0x10;
    e.vcall(this.addr().wrapping_sub(STEP), SLOT, &args![word]);
}

// Typed from 00e46000
pub fn take_object(e: &mut Engine, this: Ptr, body: u32) {
    const FIELD_20: u32 = 0x20;
    const FIELD_8: u32 = 8;
    const MASK: u32 = 0x3fff_ffff;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const STRIDE: u32 = 4;
    const FIELD_1AC: u32 = 0x1ac;
    const HUNDRED: u32 = 0x0101_7a40;
    let list = this.addr() + FIELD_20;
    e.call(0x00c9_0510, &args![body]);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(list + FIELD_8) & MASK;
    if e.mem.u32(list + FIELD_4) == capacity {
        let allocator = e.mem.u32(router + FIELD_10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(list),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let data = e.mem.u32(list);
    let size = e.mem.u32(list + FIELD_4);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(STRIDE)), body);
    let size = e.mem.u32(list + FIELD_4).wrapping_add(1);
    e.mem.set_u32(list + FIELD_4, size);
    let scaled = (x87_step(f64::from(e.mem.f32(body + FIELD_1AC))) * e.mem.f64(HUNDRED)).single();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_88e0,
        crate::havok::rigid_body::rigid_body_set_motion_float_10(
            e,
            crate::word_as(body),
            crate::word_as(engine_core::x87::x87_quiet(scaled).to_bits())
        )
    );
}

// Typed from 00e46cf0
#[allow(clippy::too_many_arguments)]
pub fn hkp_constrained_system_filter_is_collision_enabled_ov3(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
) -> Ptr {
    const FIELD_28: u32 = 0x28;
    const FRAME_BYTES: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 4;
    let filter = e.mem.u32(this.addr() + FIELD_28);
    if filter != 0 {
        let enabled = e.with_stack(FRAME_BYTES, |e, result| {
            let answer = e
                .vcall(
                    filter + FIELD_C,
                    SLOT,
                    &args![result, word_1, word_2, word_3, word_4, word_5],
                )
                .u32();
            e.mem.u8(answer)
        });
        if enabled == 0 {
            e.mem.set_u8(out.addr(), 0);
            return out;
        }
    }
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00e46d40
#[allow(clippy::too_many_arguments)]
pub fn hkp_constrained_system_filter_is_collision_enabled_ov4(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
    word_7: u32,
) -> Ptr {
    const FIELD_28: u32 = 0x28;
    const FRAME_BYTES: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0;
    let filter = e.mem.u32(this.addr() + FIELD_28);
    if filter != 0 {
        let enabled = e.with_stack(FRAME_BYTES, |e, result| {
            let answer = e
                .vcall(
                    filter + FIELD_C,
                    SLOT,
                    &args![result, word_1, word_2, word_3, word_4, word_5, word_6, word_7],
                )
                .u32();
            e.mem.u8(answer)
        });
        if enabled == 0 {
            e.mem.set_u8(out.addr(), 0);
            return out;
        }
    }
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00e46da0
pub fn hkpconstrainedsystemfilterclass_destruct(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
) -> Ptr {
    const FIELD_24: u32 = 0x24;
    const FRAME_BYTES: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const SLOT: u32 = 0;
    let filter = e.mem.u32(this.addr() + FIELD_24);
    if filter != 0 {
        let enabled = e.with_stack(FRAME_BYTES, |e, result| {
            let answer = e
                .vcall(
                    filter + FIELD_10,
                    SLOT,
                    &args![result, word_1, word_2, word_3, word_4],
                )
                .u32();
            e.mem.u8(answer)
        });
        if enabled == 0 {
            e.mem.set_u8(out.addr(), 0);
            return out;
        }
    }
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00e46df0
pub fn get_step_14(e: &mut Engine, this: Ptr, out: u32, first: u32, second: u32) -> u32 {
    const STEP: u32 = 0x20;
    const FRAME_BYTES: u32 = 4;
    const STEP_2: u32 = 0x14;
    const SLOT: u32 = 4;
    let owner = e.mem.u32(this.addr().wrapping_add(STEP));
    if owner != 0 {
        let answer = e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), second);
            let at = e
                .vcall(
                    owner.wrapping_add(STEP_2),
                    SLOT,
                    &args![slot, first, second],
                )
                .u32();
            e.mem.u8(at)
        });
        if answer == 0 {
            e.mem.set_u8(out, 0);
            return out;
        }
    }
    e.mem.set_u8(out, 1);
    out
}

// Typed from 00e47c20
pub fn hkp_linear_parametric_curve_get_end(e: &mut Engine, this: Ptr) -> f64 {
    const FIELD_24: u32 = 0x24;
    f64::from((e.mem.i32(this.addr() + FIELD_24)).wrapping_sub(1))
}

// Typed from 00e49290
pub fn get_step_15(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const STEP: u32 = 8;
    const STEP_2: u32 = 0x18;
    const STEP_3: u32 = 0x14;
    const STRIDE: u32 = 4;
    const STEP_4: u32 = 4;
    const STEP_5: u32 = 0x20;
    const STEP_6: u32 = 0xc;
    const STEP_7: u32 = 0x10;
    const SLOT: u32 = 0x10;
    let this = this.addr();
    let owner = e.mem.u32(this.wrapping_add(STEP));
    let polygons = e.mem.u32(owner.wrapping_add(STEP_2));
    let item = if index < polygons {
        let numbers = e.mem.u32(owner.wrapping_add(STEP_3));
        let number = e.mem.u32(numbers.wrapping_add(index.wrapping_mul(STRIDE)));
        let words = e.mem.u32(owner.wrapping_add(STEP));
        e.mem.u32(
            words
                .wrapping_add(number.wrapping_mul(STRIDE))
                .wrapping_add(STEP_4),
        )
    } else {
        let extra = e.mem.u32(owner.wrapping_add(STEP_5));
        e.mem
            .u32(extra.wrapping_add(index.wrapping_sub(polygons).wrapping_mul(STRIDE)))
    };
    let source = e.mem.u32(this.wrapping_add(STEP_6));
    e.vcall(source.wrapping_add(STEP_7), SLOT, &args![item])
        .u32()
}

// Typed from 00e50ca0
pub fn hk_array_update_step(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0x3c;
    const FIELD_30: u32 = 0x30;
    const FIELD_24: u32 = 0x24;
    const FIELD_18: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const ARGUMENT: u32 = 4;
    let this = this.addr();
    component_release_array_3(e, this.wrapping_add(STEP), 1);
    for offset in [FIELD_30, FIELD_24, FIELD_18, FIELD_C] {
        component_release_array_3(e, this.wrapping_add(offset), ARGUMENT);
    }
}

// Typed from 00e54ae0
pub fn query_crt_sqrt(e: &mut Engine, this: Ptr) -> f32 {
    let squared = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e5_4ad0,
        crate::havok::operations::query_5(e, crate::word_as(this))
    );
    let root = e
        .call(
            0x00ec_6040,
            &args![f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
                squared.to_bits()
            )))],
        )
        .f64();
    f32::from_bits({
        let bits = crate::native::to_float(root).to_bits();
        engine_core::x87::x87_quiet_bits(bits)
    })
}

// Typed from 00e60cb0
pub fn hk_mesh_primitive_util_calculate_num_indices(_e: &mut Engine, kind: u32, count: u32) -> u32 {
    const CASE: u32 = 2;
    const STRIDE: u32 = 2;
    const CASE_2: u32 = 3;
    const STEP: u32 = 2;
    match kind.wrapping_sub(1) {
        0 => count,
        1 => count.wrapping_add(count),
        CASE => count.wrapping_add(count.wrapping_mul(STRIDE)),
        CASE_2 => count.wrapping_add(STEP),
        _ => 0,
    }
}

// Typed from 00e65d90
pub fn update_query_recurse(e: &mut Engine, this: Ptr, shape: Ptr, settings: Ptr, stack: u32) {
    const FIELD_40: u32 = 0x40;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_10: u32 = 0x10;
    const COUNT: u32 = 4;
    const VALUE: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const FIELD_C0: u32 = 0xc0;
    const BOUND_SCALE_DOUBLE: u32 = 0x0109_1c00;
    const FIELD_B0: u32 = 0xb0;
    const TWO_DOUBLE: u32 = 0x0101_1590;
    const FIELD_30: u32 = 0x30;
    const FIELD_AC: u32 = 0xac;
    const COUNT_2: u32 = 0xd;
    const FIELD_44: u32 = 0x44;
    const VALUE_2: u32 = 8;
    const FIELD_48: u32 = 0x48;
    const FRAME_BYTES: u32 = 0x18;
    let t = this.addr();
    let shape = shape.addr();
    e.mem.set_u32(t + FIELD_40, stack);
    let divisor = e.mem.u32(shape + FIELD_1C);
    let scale_bits = x87_steps!((R::ONE / R::load(divisor)).store());
    e.mem.set_u32(t + FIELD_10, scale_bits);
    for word in 0..COUNT {
        let bits = e.mem.u32((shape + FIELD_10) + VALUE * word);
        e.mem.set_u32((t + FIELD_20) + VALUE * word, bits);
    }
    e.mem.set_u8(t + FIELD_C0, 0);
    let scale = e.mem.u32(t + FIELD_10);
    let bound_scale = e.mem.f64(BOUND_SCALE_DOUBLE);
    let product = x87_steps!((R::load(scale) * R::narrow(bound_scale)).store());
    for word in 0..COUNT {
        let bits = e.mem.u32(settings.addr() + VALUE * word);
        e.mem.set_u32((t + FIELD_B0) + VALUE * word, bits);
    }
    let half_range = engine_core::x87::x87_quiet_bits(product);
    let two = e.mem.f64(TWO_DOUBLE);
    e.mem.set_u32(t + FIELD_30, u32::MAX);
    e.mem.set_u32(t + FIELD_AC, 0);
    let lower = x87_steps!((-R::load(half_range) * R::narrow(two)).store());
    let upper = x87_steps!((R::load(half_range) * R::narrow(two)).store());
    for pair in 0..COUNT_2 {
        e.mem.set_u32(
            (t + FIELD_44) + VALUE_2 * pair,
            engine_core::x87::x87_quiet_bits(lower),
        );
        e.mem.set_u32(
            (t + FIELD_48) + VALUE_2 * pair,
            engine_core::x87::x87_quiet_bits(upper),
        );
    }
    let code = e.mem.u32(shape + FIELD_20);
    e.with_stack(FRAME_BYTES, |e, state| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e6_5140, crate::havok::mopp_compilation::hkpmoppkdopgeometriesvirtualmachine_geometry::hkp_mopp_k_dop_geometries_virtual_machine_query_mopp_k_dop_geometries_recurse(e,crate::word_as(this),crate::word_as(state),crate::word_as(code)));
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00d7_3390, hk_math_util_update_set_bottom_row(u32, u32)),
        entry!(0x00d7_4420, collapse_shape_with_new_shared_data(Ptr, Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d7_5440, hkgp_convex_hull_get_sphericity(Ptr) -> f32),
        entry!(
            0x00d7_9f90,
            hk_array_invoke_frame_bytes(Ptr, Ptr, Ptr, Ptr, f32)
        ),
        entry!(
            0x00d7_a4b0,
            hk_pseudo_random_generator_get_random_vector11(Ptr, Ptr)
        ),
        entry!(0x00d7_ce20, hkgp_convex_hull_impl_destruct(Ptr)),
        entry!(0x00d7_f6a0, hkgp_convex_hull_impl_construct(Ptr) -> Ptr),
        entry!(0x00d8_4b70, point_to_plane_is_valid(Ptr, u32) -> u32),
        entry!(0x00d8_4bd0, hkpconstraintdatacloningutil_construct(Ptr) -> Ptr),
        entry!(0x00d8_5a20, hkp_limited_hinge_constraint_data_atoms_assign(Ptr, Ptr) -> Ptr),
        entry!(0x00d8_5af0, hkpconstraintdatacloningutil_initialize(Ptr, Ptr) -> Ptr),
        entry!(0x00d8_5ba0, hkpconstraintdatacloningutil_initialize_2(Ptr, Ptr) -> Ptr),
        entry!(0x00d8_6470, hk_point_to_path_constraint_cinfo_create_data(Ptr) -> u32),
        entry!(0x00d9_2510, hkp_simple_contact_constraint_atom_util_allocate_atom(u32, u32, u32, u32) -> Ptr),
        entry!(0x00d9_6530, hkp_agent_sector_header_allocate(i32, u32) -> Ptr),
        entry!(0x00d9_83f0, hkp_kd_tree_world_linear_caster_has_hit(Ptr, Ptr) -> Ptr),
        entry!(0x00d9_a260, destruct_2(Ptr, u32) -> u32),
        entry!(
            0x00d9_d950,
            hk_kd_tree_building_utils_complete_distributed_build(Ptr, i32, Ptr, Ptr)
        ),
        entry!(0x00d9_fbb0, hkp_default_toi_resource_mgr_begin_toi_and_setup_resources(Ptr, u32, u32, Ptr) -> u32),
        entry!(0x00da_0ba0, get_offset_2(u32, u32) -> u32),
        entry!(0x00da_30d0, hk_bsd_socket_listen(Ptr, u32) -> u32),
        entry!(0x00db_c670, hk_binary_packfile_writer_hk_binary_packfile_writer(Ptr) -> Ptr),
        entry!(0x00db_e4d0, hkp_packfile_writer_construct(Ptr) -> Ptr),
        entry!(0x00db_ebe0, writer_listener_cache_get_cached_data_object(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00db_edd0, writer_listener_cache_call_listener_and_cache(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00db_f0d0, writer_member_write_flags_to_bytes(Ptr, u32)),
        entry!(0x00dc_3b90, hk_map_base_get(Ptr, u32, u32, Ptr) -> u32),
        entry!(0x00dc_4210, cloner_copy_value(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00dc_5970, cloner_copy_object(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00dc_5d90, read_string(u32) -> u32),
        entry!(0x00dc_af70, hk_data_array_impl_set(u32, i32, u32, u32)),
        entry!(0x00dc_c5e0, hk_istream_update_offset(u32, u32) -> u32),
        entry!(0x00dc_d4d0, hkp_save_contact_points_util_get_serialized_agent_type(u32) -> u32),
        entry!(0x00dc_e930, hkpsavecontactpointsutil_construct(Ptr) -> Ptr),
        entry!(
            0x00dd_1f00,
            hkpmopplongrayvirtualmachine_initialize_limit(Ptr, Ptr)
        ),
        entry!(0x00dd_6270, get_convex_vertices_from_plane_equations(Ptr, Ptr) -> u32),
        entry!(0x00dd_7f10, hklargeblockallocator_initialize_offset(Ptr)),
        entry!(0x00dd_83a0, hklargeblockallocator_initialize_offset_2(Ptr)),
        entry!(0x00dd_8400, hk_large_block_allocator_resize_single_block_server_page(Ptr, Ptr, u32) -> u32),
        entry!(
            0x00dd_8750,
            hk_large_block_allocator_critical_free(Ptr, Ptr, u32)
        ),
        entry!(0x00dd_8a80, hk_large_block_allocator_get_allocated_size(Ptr, u32, u32) -> u32),
        entry!(0x00dd_8a90, hk_large_block_allocator_get_allocated_size_with_overhead(Ptr, u32, u32) -> u32),
        entry!(0x00dd_a850, query(u32) -> i32),
        entry!(0x00dd_c8e0, get_step_2(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00dd_c900, get_step_3(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00dd_c920, get_step_4(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00dd_c940, get_step_5(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00dd_c960, get_step_6(Ptr, u32, u32, u32) -> u32),
        entry!(0x00dd_c980, get_step_7(Ptr, u32, u32, u32) -> u32),
        entry!(0x00dd_c9a0, get_step_8(Ptr, u32, u32, u32) -> u32),
        entry!(0x00dd_ca10, get_step_9(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00dd_ca30, get_step_10(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00dd_ca50, get_step_11(Ptr, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00dd_ca70, get_step_12(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00dd_ca90, get_step_13(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00de_2a00, set_step(Ptr)),
        entry!(0x00de_4340, hkpconvexradiusbuilder_update_display_convex_constructor(Ptr, Ptr) -> u32),
        entry!(0x00de_44c0, draw_pivots(Ptr, u32, u32)),
        entry!(0x00de_87c0, initialize_low(Ptr)),
        entry!(0x00de_9080, initialize_count(Ptr, Ptr)),
        entry!(0x00de_f120, hkp_pair_collision_filter_is_collision_enabled(Ptr, u32, u32, u32) -> u32),
        entry!(0x00de_f160, hkppaircollisionfilter_destruct(Ptr)),
        entry!(0x00de_f350, hkppaircollisionfilter_destruct_2(Ptr, u32) -> Ptr),
        entry!(0x00df_25f0, invoke_apply_record(u32, Ptr, u32)),
        entry!(0x00df_9ae0, get_f32(u32) -> f32),
        entry!(0x00df_b0b0, get_offset_3(Ptr) -> Ptr),
        entry!(0x00df_bb80, hka_delta_compressed_animation_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00df_cfd0, hk_array_destruct(Ptr)),
        entry!(0x00df_d380, hk_array_release(Ptr)),
        entry!(0x00df_d440, hk_array_release_2(Ptr)),
        entry!(0x00df_d5a0, hk_array_release_3(Ptr)),
        entry!(0x00df_d680, hk_array_release_4(Ptr)),
        entry!(
            0x00df_e360,
            hka_interleaved_uncompressed_animation_destructor(Ptr)
        ),
        entry!(0x00df_e520, hka_default_animated_reference_frame_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00df_e620, hka_bone_attachment_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00df_e9e0, hka_animation_binding_destructor(Ptr)),
        entry!(0x00e0_0000, hkplinearparametriccurveclass_destruct(Ptr)),
        entry!(0x00e0_1150, hkp_compressed_sampled_height_field_shape_get_height_at_impl(Ptr, i32, i32) -> f32),
        entry!(0x00e0_15d0, delete_word_array_owner(Ptr, u8) -> Ptr),
        entry!(0x00e0_2e90, hk_offset_only_stream_writer_seek(Ptr, u32, u32) -> u32),
        entry!(0x00e0_5a10, hk_memory_stream_reader_seek(Ptr, i32, i32) -> u32),
        entry!(0x00e0_5d10, hk_array_destruct_2(Ptr)),
        entry!(
            0x00e0_6aa0,
            hkp_mopp_default_assembler_release_node(Ptr, Ptr)
        ),
        entry!(
            0x00e0_6b50,
            hkpmoppdefaultassembler_initialize_offset(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00e0_6db0,
            hkpmoppdefaultassembler_invoke_offset(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00e0_8380, copy_code_and_embed_terminals(Ptr, Ptr, Ptr, Ptr) -> i32),
        entry!(0x00e0_8470, hkp_mopp_default_assembler_assemble_jump_chunk_command(Ptr, Ptr) -> i32),
        entry!(
            0x00e0_94a0,
            hkp_mopp_assembler_node_info_update_extents(Ptr, Ptr, Ptr)
        ),
        entry!(0x00e0_bfe0, print_single_node_values(u32, f32, Ptr)),
        entry!(0x00e0_d000, hkmonitorstreamanalyzer_node(Ptr, Ptr, u32, u32) -> Ptr),
        entry!(0x00e1_0740, get_offset_4(u32, u32) -> u32),
        entry!(0x00e1_2920, mesh_is_closed_manifold(Ptr) -> bool),
        entry!(
            0x00e2_9250,
            hk_matrix3_invoke_matrix3_set_transpose(Ptr, Ptr)
        ),
        entry!(0x00e2_baa0, initialize_offset_2(Ptr, Ptr, u32)),
        entry!(
            0x00e2_fbc0,
            hka_wavelet_compressed_animation_sample_individual_transform_tracks(
                Ptr, u32, u32, u32, u32
            )
        ),
        entry!(0x00e3_1510, initialize_case(u32, Ptr)),
        entry!(0x00e3_1570, update_mask(u8, Ptr) -> u32),
        entry!(0x00e3_17c0, hk_array_update_in_order(u8, Ptr)),
        entry!(0x00e3_2f10, hkasplinecompressedanimation_update_knot_search(u32, u32, u32, u32, f32, u32) -> u32),
        entry!(0x00e3_8b20, hkp_vehicle_instance_constructor(Ptr, u32) -> Ptr),
        entry!(
            0x00e3_af40,
            hkp_stiff_spring_chain_data_get_constraint_info(Ptr, Ptr)
        ),
        entry!(0x00e3_b550, hkp_rotational_constraint_data_is_valid(Ptr, Ptr) -> Ptr),
        entry!(0x00e3_e670, hkx_vertex_buffer_copy(Ptr, Ptr, u8)),
        entry!(0x00e4_0cb0, hka_footstep_analysis_info_destructor(Ptr)),
        entry!(0x00e4_1e20, hk_array_destruct_3(Ptr)),
        entry!(0x00e4_3c30, get_current_ratio(Ptr, u32, Ptr) -> f32),
        entry!(0x00e4_3d00, calc_main_transmitted_torque(Ptr, Ptr, Ptr) -> f32),
        entry!(0x00e4_3ea0, update_current_gear(Ptr, f32, u32, Ptr)),
        entry!(0x00e4_4d20, hkpprojectilegun_set_offset(Ptr, f32)),
        entry!(0x00e4_4de0, hkpprojectilegun_invoke_offset(Ptr, f32)),
        entry!(0x00e4_4e10, hkpprojectilegun_clear_offset(Ptr)),
        entry!(0x00e4_4eb0, hkp_projectile_gun_clear_projectiles(Ptr)),
        entry!(0x00e4_5090, hkpprojectilegun_set_step(Ptr, u32)),
        entry!(0x00e4_6000, take_object(Ptr, u32)),
        entry!(0x00e4_6cf0, hkp_constrained_system_filter_is_collision_enabled_ov3(Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00e4_6d40, hkp_constrained_system_filter_is_collision_enabled_ov4(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00e4_6da0, hkpconstrainedsystemfilterclass_destruct(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00e4_6df0, get_step_14(Ptr, u32, u32, u32) -> u32),
        entry!(0x00e4_7c20, hkp_linear_parametric_curve_get_end(Ptr) -> f64),
        entry!(0x00e4_9290, get_step_15(Ptr, u32) -> u32),
        entry!(0x00e5_0ca0, hk_array_update_step(Ptr)),
        entry!(0x00e5_4ae0, query_crt_sqrt(Ptr) -> f32),
        entry!(0x00e6_0cb0, hk_mesh_primitive_util_calculate_num_indices(u32, u32) -> u32),
        entry!(0x00e6_5d90, update_query_recurse(Ptr, Ptr, Ptr, u32)),
    ]
}
