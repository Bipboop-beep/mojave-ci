//! Native implementations of 18 Havok MOPP compiler, convex-vertices, threading, forwarding,
//! and convex-hull builder functions from `unplaced-b` Group B5.

use engine_core::prelude::*;
use engine_core::sse::{self, Xmm};

// Non-native Havok SDK callees.

// Win32 import slots.
const CREATE_THREAD: u32 = 0x00fd_f124;
const RAISE_EXCEPTION: u32 = 0x00fd_f154;
const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;

// Globals and `.rdata` constants.
const KEYED_SERVICE: u32 = 0x0126_8360;
const SERVICE_KEY: u32 = 0x7dd6_5995;
const HALF: u32 = 0x0101_6248;
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const HALF_SCALE_WEIGHT: u32 = 0x0101_df44;
const WELD_TOLERANCE: u32 = 0x0101_81bc;
const BUILD_STEP_ONE: u32 = 0x0101_7870;
const BUILD_STEP_TWO: u32 = 0x0102_31a8;
const BUILD_STEP_THREE: u32 = 0x0101_e2bc;
const HULL_FAR: u32 = 0x0104_da48;
const HULL_EPSILON: u32 = 0x0104_da4c;
const HULL_EDGE_SCALE: u32 = 0x010e_b190;
const HULL_PLANE_SCALE: u32 = 0x0106_b9e8;
const HULL_COSINE_LIMIT: u32 = 0x0102_295c;
const HULL_EDGE_TABLE: u32 = 0x010e_d0f0;

const SHAPE_VERTEX_COUNT: u32 = 0x4c;
const SHAPE_ARRAY: u32 = 0x54;
const SHAPE_GEOMETRY: u32 = 0x60;

const THREAD_NAME_EXCEPTION: u32 = 0x406d_1388;
const THREAD_NAME_INFO_TYPE: u32 = 0x1000;

const HULL_FREE_COUNT: u32 = 0x0c;
const HULL_FACE_COUNT: u32 = 0x10;
const HULL_FREE_FACES: u32 = 0xde0;
const HULL_FACES: u32 = 0xf70;
const FACE_DISTANCE: u32 = 0x40;
const FACE_MARK: u32 = 0x44;

fn copy_float_quiet(e: &mut Engine, to: u32, from: u32) {
    let bits = e.mem.u32(from);
    e.mem.set_u32(to, x87_quiet_bits(bits));
}

fn load_vec4(e: &Engine, addr: u32) -> Xmm {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr.wrapping_add(4 * u32::try_from(lane).unwrap()))
    })
}

fn store_vec4(e: &mut Engine, addr: u32, v: Xmm) {
    for (lane, x) in v.iter().enumerate() {
        e.mem.set_u32(
            addr.wrapping_add(4 * u32::try_from(lane).unwrap()),
            x.to_bits(),
        );
    }
}

fn copy_vec16(e: &mut Engine, to: u32, from: u32) {
    let bytes = e.mem.bytes(from, 0x10);
    e.mem.write(to, &bytes);
}

fn shuffle_vec4(v: Xmm, imm: u8) -> Xmm {
    std::array::from_fn(|lane| v[usize::from((imm >> (2 * lane)) & 3)])
}

fn sum3_vec4(v: Xmm) -> f32 {
    sse::add(v[2], sse::add(v[1], v[0]))
}

fn cross_vec4(a: Xmm, b: Xmm) -> Xmm {
    sse::subps(
        sse::mulps(shuffle_vec4(b, 0xd2), shuffle_vec4(a, 0xc9)),
        sse::mulps(shuffle_vec4(b, 0xc9), shuffle_vec4(a, 0xd2)),
    )
}

fn hull_unit_scale(e: &Engine, length2: f32, zero: f32) -> f32 {
    let estimate = engine_core::x87::rsqrt_estimate(length2);
    let scaled = sse::mul(sse::mul(length2, estimate), estimate);
    let three = e.mem.f32(THREE);
    let half = e.mem.f32(HALF);
    let step = sse::mul(sse::mul(half, estimate), sse::sub(three, scaled));
    if sse::compare(length2, zero, 0) {
        0.0
    } else {
        step
    }
}

fn hull_normalize(e: &Engine, v: Xmm) -> Xmm {
    let zero = e.mem.f32(ZERO);
    let scale = hull_unit_scale(e, sum3_vec4(sse::mulps(v, v)), zero);
    sse::mulps([scale; 4], v)
}

fn memory_router(e: &mut Engine) -> u32 {
    typed_call!(super::FAMILY, 0x00c8_5750, super::agents::memory_router(e))
}

fn free_vectors(e: &mut Engine, array: u32, reset_size: bool) {
    let router = memory_router(e);
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let capacity = e.mem.i32(array.wrapping_add(8));
    if reset_size {
        e.mem.set_u32(array.wrapping_add(4), 0);
    }
    if capacity >= 0 {
        let data = e.mem.u32(array);
        let bytes = ((capacity as u32) & 0x3fff_ffff) << 4;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}

fn clear_hull_marks(e: &mut Engine, hull: u32) {
    let mut index = 0i32;
    if e.mem.i32(hull.wrapping_add(0x10)) > 0 {
        let mut record = hull.wrapping_add(0xfb4);
        loop {
            e.mem.set_u32(record, 0);
            index += 1;
            record = record.wrapping_add(0x50);
            if index >= e.mem.i32(hull.wrapping_add(0x10)) {
                break;
            }
        }
    }
    index = 0;
    if e.mem.i32(hull.wrapping_add(8)) > 0 {
        let mut record = hull.wrapping_add(0x50);
        loop {
            e.mem.set_u32(record, 0);
            index += 1;
            record = record.wrapping_add(0x40);
            if index >= e.mem.i32(hull.wrapping_add(8)) {
                break;
            }
        }
    }
}

// Typed from 00d54a40
/// Compiles MOPP code for `mediator` using the compiler parameters in `settings`, optionally copying chunk info to `copy_to`.
pub fn compile_mopp_with_mediator(
    e: &mut Engine,
    mediator: Ptr,
    _unused_1: u32,
    settings: Ptr,
    copy_to: Ptr,
) -> u32 {
    let settings_addr = settings.addr();
    e.with_stack(0x110, |e, frame| {
        let frame = frame.addr();
        let compiler = frame.wrapping_add(0xa0);
        let block = frame.wrapping_add(0x20);
        let cost = frame.wrapping_add(0x70);
        let output = frame.wrapping_add(0x4c);
        let buffer_slot = frame.wrapping_add(0x18);
        let service_local = frame.wrapping_add(0x48);
        typed_call!(
            super::FAMILY,
            0x00dd_4bf0,
            super::object_dispatch_helpers::support_98_the_constructor_initializes_both_sub_records_and_sets_the_defaults_sdk::the_constructor_initializes_both_sub_records_and_sets_the_defaults(e, compiler, 0)
        );
        typed_call!(
            super::FAMILY,
            0x00dd_5150,
            super::data_containers::initialize_count_7(e, block, 0)
        );
        e.mem.set_f32(block, 1.0);
        if e.mem.u8(settings_addr.wrapping_add(0x1c)) == 0
            || e.mem.u8(settings_addr.wrapping_add(0x1e)) != 0
        {
            e.mem.set_f32(frame.wrapping_add(0x30), 0.0);
        }
        typed_call!(
            super::FAMILY,
            0x00dd_4b40,
            super::data_containers::initialize_count_5(e, compiler, block)
        );
        let mut flag = u8::from(e.mem.u8(settings_addr.wrapping_add(0x1f)) != 0);
        if e.mem.u8(settings_addr.wrapping_add(0x1e)) != 0 {
            flag = 0;
        }
        let weight = e.mem.u32(HALF_SCALE_WEIGHT);
        let tolerance = e.mem.u32(WELD_TOLERANCE);
        let zero = e.mem.u32(ZERO);
        copy_float_quiet(e, cost, HALF);
        copy_float_quiet(e, cost.wrapping_add(4), HALF_SCALE_WEIGHT);
        e.mem.set_f32(cost.wrapping_add(8), 1.0);
        e.mem.set_u32(frame.wrapping_add(0x90), 5);
        e.mem.set_u8(frame.wrapping_add(0x94), 1);
        for (lane, &bits) in [weight, weight, tolerance, zero].iter().enumerate() {
            e.mem.set_u32(
                frame
                    .wrapping_add(0x80)
                    .wrapping_add(4 * u32::try_from(lane).unwrap()),
                bits,
            );
        }
        let v0 = typed_call!(
            crate::dispatch::FAMILY,
            0x00d5_4db0,
            crate::dispatch::methods::get_offset_7(e, settings)
        );
        e.mem.set_u32(cost, v0.to_bits());
        let v1 = typed_call!(
            crate::dispatch::FAMILY,
            0x00d5_4dd0,
            crate::dispatch::methods::get_offset_8(e, settings)
        );
        e.mem.set_u32(cost.wrapping_add(4), v1.to_bits());
        let v2 = typed_call!(
            crate::dispatch::FAMILY,
            0x00d5_4d70,
            crate::dispatch::methods::get_offset_6(e, settings)
        );
        e.mem.set_u32(cost.wrapping_add(8), v2.to_bits());
        let copied = typed_call!(
            crate::dispatch::FAMILY,
            0x00d5_4d80,
            crate::dispatch::runtime_objects::initialize_count(e, settings, Ptr::new(block));
            inline
        )
        .addr();
        copy_vec16(e, frame.wrapping_add(0x80), copied);
        e.mem.set_u8(frame.wrapping_add(0x94), flag);
        typed_call!(
            super::FAMILY,
            0x00dd_4c70,
            super::data_containers::initialize_count_6(e, compiler, cost)
        );
        typed_call!(
            super::FAMILY,
            0x00dd_50f0,
            super::data_containers::initialize_default_value(e, block, 0)
        );
        if e.mem.u8(settings_addr.wrapping_add(0x1d)) != 0 {
            e.mem.set_u32(frame.wrapping_add(0x28), 0x32);
        } else {
            e.mem.set_u32(frame.wrapping_add(0x24), 0);
            e.mem.set_u32(frame.wrapping_add(0x28), 0);
        }
        e.mem.set_u8(frame.wrapping_add(0x34), flag);
        e.mem.set_u32(frame.wrapping_add(0x2c), 5);
        typed_call!(
            super::FAMILY,
            0x00dd_4b10,
            super::data_containers::initialize_count_4(e, compiler, block)
        );
        let size = typed_call!(
            super::FAMILY,
            0x00dd_4b80,
            super::object_dispatch_helpers::support_98_the_size_uses_the_object_count_and_the_fixed_capacity_flag_sdk::the_size_uses_the_object_count_and_the_fixed_capacity_flag(e, compiler, mediator.addr())
        );
        let router = memory_router(e);
        let heap = e.mem.u32(router.wrapping_add(0xc));
        let buffer = e.vcall(heap, 0x4, &args![size]).u32();
        e.mem.set_u32(buffer_slot, buffer);
        for (offset, value) in [
            (0x00u32, 0x200u32),
            (0x04, 0),
            (0x08, 0),
            (0x0c, 0x8000_0000),
            (0x10, 0),
            (0x14, 0),
            (0x18, 0x8000_0000),
            (0x1c, 0),
            (0x20, 0x14),
        ] {
            e.mem.set_u32(output.wrapping_add(offset), value);
        }
        if e.mem.u8(settings_addr.wrapping_add(0x1e)) != 0 {
            e.mem.set_u32(compiler.wrapping_add(4), output);
        }
        let service = e.global::<u32>(KEYED_SERVICE);
        e.vcall(service, 0x14, &args![service_local, SERVICE_KEY]);
        let service = e.global::<u32>(KEYED_SERVICE);
        e.vcall(service, 0x10, &args![SERVICE_KEY, service & 0xffff_ff00]);
        let buffer = e.mem.u32(buffer_slot);
        let code = typed_call!(
            super::FAMILY,
            0x00dd_4cb0,
            super::mopp_compilation::hkpmoppcompiler_link::hkp_mopp_compiler_compile(
                e,
                Ptr::new(compiler),
                mediator,
                buffer,
                size
            )
        )
        .addr();
        let service = e.global::<u32>(KEYED_SERVICE);
        let local = e.mem.u32(service_local);
        e.vcall(service, 0x10, &args![SERVICE_KEY, local]);
        if !copy_to.is_null() {
            let data = e.mem.u32(output.wrapping_add(4));
            let count = e.mem.u32(output.wrapping_add(8));
            let router = memory_router(e);
            let allocator = e.mem.u32(router.wrapping_add(0x10));
            typed_call!(
                super::FAMILY,
                0x00d5_ed80,
                super::lifecycle::invoke(e, copy_to, allocator, 0, data, count)
            );
        }
        let router = memory_router(e);
        let heap = e.mem.u32(router.wrapping_add(0xc));
        let buffer = e.mem.u32(buffer_slot);
        e.vcall(heap, 0x8, &args![buffer, size]);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00d5_49d0,
            crate::dispatch::components::hk_array_destruct(e, Ptr::new(output))
        );
        typed_call!(
            super::FAMILY,
            0x00dd_4b00,
            super::callbacks::empty_callback_36(e, engine_core::abi::Unread(compiler))
        );
        code
    })
}

// Typed from 00d54cd0
/// Builds a cached or uncached MOPP shape mediator, runs `00d54a40`, and sets byte `+0x2c` on the returned MOPP code.
pub fn build_mopp_code(e: &mut Engine, shape: Ptr, settings: Ptr, copy_to: Ptr) -> u32 {
    let cached = e.mem.u8(settings.addr().wrapping_add(0x20)) != 0;
    let code = e.with_stack(0x30, |e, frame| {
        if cached {
            let mediator = Ptr::new(frame.addr().wrapping_add(0x14));
            typed_call!(
                super::FAMILY,
                0x00dd_5d50,
                super::methods::hkpmoppcachedshapemediator_construct(e, mediator, shape)
            );
            let code = typed_call!(
                super::FAMILY,
                0x00d5_4a40,
                compile_mopp_with_mediator(e, mediator, shape.addr(), settings, copy_to)
            );
            typed_call!(
                super::FAMILY,
                0x00dd_5d90,
                super::methods::hkpmoppcachedshapemediator_destruct(e, mediator)
            );
            code
        } else {
            let mediator = Ptr::new(frame.addr().wrapping_add(4));
            typed_call!(
                super::FAMILY,
                0x00dd_52a0,
                super::methods::hkpmoppshapemediator_construct(e, mediator, shape.addr())
            );
            let code = typed_call!(
                super::FAMILY,
                0x00d5_4a40,
                compile_mopp_with_mediator(e, mediator, shape.addr(), settings, copy_to)
            );
            typed_call!(
                super::FAMILY,
                0x00dd_51d0,
                super::lifecycle::hk_base_object_install_table(e, mediator.addr())
            );
            code
        }
    });
    let clear = u8::from(e.mem.u8(settings.addr().wrapping_add(0x1e)) == 0);
    e.mem.set_u8(code.wrapping_add(0x2c), clear);
    code
}

// Typed from 00d54de0
/// Initializes a MOPP compiler settings block with its default weights, tolerance vector, and option flags.
pub fn init_mopp_settings(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let tolerance = e.mem.u32(WELD_TOLERANCE);
    let zero = e.mem.u32(ZERO);
    copy_float_quiet(e, base.wrapping_add(0x18), BUILD_STEP_ONE);
    copy_float_quiet(e, base.wrapping_add(0x10), BUILD_STEP_TWO);
    copy_float_quiet(e, base.wrapping_add(0x14), BUILD_STEP_THREE);
    for (lane, &bits) in [tolerance, tolerance, tolerance, zero].iter().enumerate() {
        e.mem
            .set_u32(base.wrapping_add(4 * u32::try_from(lane).unwrap()), bits);
    }
    e.mem.set_u8(base.wrapping_add(0x1c), 1);
    e.mem.set_u8(base.wrapping_add(0x1d), 1);
    e.mem.set_u8(base.wrapping_add(0x1f), 1);
    e.mem.set_u8(base.wrapping_add(0x20), 0);
    e.mem.set_u8(base.wrapping_add(0x1e), 0);
    this
}

// Typed from 00d54e40
/// Copies a 16-byte vector from `source` to `this`.
pub fn copy_vector16(e: &mut Engine, this: Ptr, source: Ptr) {
    copy_vec16(e, this.addr(), source.addr());
}

// Typed from 00d59f40
/// Reorders the plane-candidate vector array at `this + 0x54` to align with the geometry's face normals.
pub fn reorder_convex_vertices(e: &mut Engine, this: Ptr) {
    let this_addr = this.addr();
    let target = this_addr.wrapping_add(SHAPE_ARRAY);
    e.with_stack(0x50, |e, frame| {
        let frame = frame.addr();
        let candidates = frame;
        let originals = frame.wrapping_add(0xc);
        let saved_top = frame.wrapping_add(0x18);
        let size_slot = frame.wrapping_add(0x1c);
        e.mem.set_u32(candidates, 0);
        e.mem.set_u32(candidates.wrapping_add(8), 0x8000_0000);
        let router = memory_router(e);
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        let count = e.mem.i32(target.wrapping_add(4));
        if count > 0 {
            e.mem.set_u32(size_slot, (count as u32) << 4);
            let data = e.vcall(allocator, 0xc, &args![size_slot]).u32();
            e.mem.set_u32(candidates, data);
            let bytes = e.mem.i32(size_slot);
            e.mem.set_i32(candidates.wrapping_add(8), bytes / 16);
        }
        let count = e.mem.i32(target.wrapping_add(4));
        let source = e.mem.u32(target);
        e.mem.set_i32(candidates.wrapping_add(4), count);
        let data = e.mem.u32(candidates);
        for i in 0..count.max(0) as u32 {
            copy_vec16(e, data.wrapping_add(16 * i), source.wrapping_add(16 * i));
        }
        let capacity = e.mem.u32(this_addr.wrapping_add(SHAPE_VERTEX_COUNT));
        e.mem.set_u32(this_addr.wrapping_add(0x58), 0);
        e.mem.set_u32(originals.wrapping_add(4), 0);
        e.mem.set_u32(originals.wrapping_add(8), 0x8000_0000);
        let router = memory_router(e);
        let top = e.mem.u32(router);
        let rounded = ((capacity << 4).wrapping_add(0x7f) & 0xffff_ff80).wrapping_add(top);
        e.mem.set_u32(router, rounded);
        e.mem.set_u32(originals, top);
        e.mem.set_u32(saved_top, top);
        e.mem
            .set_u32(originals.wrapping_add(8), capacity | 0x8000_0000);
        typed_call!(
            super::FAMILY,
            0x00d5_9200,
            super::convex_geometry::hkpconvexverticesshape_dispatch::hkp_convex_vertices_shape_get_original_vertices(
                e,
                this,
                Ptr::new(originals)
            )
        );

        let start = e.mem.u32(candidates);
        let mut end = start.wrapping_add(e.mem.u32(candidates.wrapping_add(4)) << 4);
        let mut cursor = 0u32;
        let mut face = 0i32;
        let mut exhausted = false;
        let geometry = e.mem.u32(this_addr.wrapping_add(SHAPE_GEOMETRY));
        if e.mem.i32(geometry.wrapping_add(0x18)) > 0 {
            loop {
                if e.mem.u32(candidates.wrapping_add(4)) == 0 {
                    exhausted = true;
                    break;
                }
                let geometry = e.mem.u32(this_addr.wrapping_add(SHAPE_GEOMETRY));
                let sizes = e.mem.u32(geometry.wrapping_add(0x14));
                let corners = u32::from(e.mem.u8(sizes.wrapping_add(face as u32)));
                if corners >= 3 {
                    let indices = e.mem.u32(geometry.wrapping_add(8));
                    let index = |e: &Engine, k: u32| {
                        u32::from(e.mem.u16(indices.wrapping_add(cursor.wrapping_add(k) * 2)))
                    };
                    let (i0, i1, i2) = (index(e, 0), index(e, 1), index(e, 2));
                    cursor = cursor.wrapping_add(corners);
                    let vertices = e.mem.u32(originals);
                    let p0 = load_vec4(e, vertices.wrapping_add(i0 << 4));
                    let p1 = load_vec4(e, vertices.wrapping_add(i1 << 4));
                    let p2 = load_vec4(e, vertices.wrapping_add(i2 << 4));
                    let e1 = sse::subps(p1, p0);
                    let e2 = sse::subps(p2, p0);
                    let normal = sse::subps(
                        sse::mulps(shuffle_vec4(e2, 0xd2), shuffle_vec4(e1, 0xc9)),
                        sse::mulps(shuffle_vec4(e2, 0xc9), shuffle_vec4(e1, 0xd2)),
                    );
                    let length2 = sum3_vec4(sse::mulps(normal, normal));
                    if f64::from(length2) == 0.0 {
                        let data = e.mem.u32(candidates);
                        let size = e.mem.u32(target.wrapping_add(4));
                        let slot = e.mem.u32(target).wrapping_add(size << 4);
                        copy_vec16(e, slot, data);
                        e.mem.set_u32(target.wrapping_add(4), e.mem.u32(target.wrapping_add(4)).wrapping_add(1));
                    } else {
                        let length = typed_call!(
                            crate::crt::FAMILY,
                            0x00ec_6040,
                            crate::crt::math::ci_sqrt(e, x87_load32(length2.to_bits()))
                        );
                        let length = x87_load32(x87_store32(length));
                        let data = e.mem.u32(candidates);
                        let inverse = f32::from_bits(x87_store32(x87_div(1.0, length)));
                        let unit = sse::mulps([inverse; 4], normal);
                        let total = e.mem.i32(candidates.wrapping_add(4));
                        let mut best = 0u32;
                        let mut best_dot =
                            x87_quiet(sum3_vec4(sse::mulps(unit, load_vec4(e, data))));
                        let mut k = 1i32;
                        while k < total {
                            let dot = x87_quiet(sum3_vec4(sse::mulps(
                                unit,
                                load_vec4(e, data.wrapping_add(16 * (k as u32))),
                            )));
                            if best_dot < dot {
                                best_dot = dot;
                                best = k as u32;
                            }
                            k += 1;
                        }
                        end = end.wrapping_sub(0x10);
                        let size = e.mem.u32(target.wrapping_add(4));
                        let slot = e.mem.u32(target).wrapping_add(size << 4);
                        let chosen = data.wrapping_add(best << 4);
                        copy_vec16(e, slot, chosen);
                        e.mem.set_u32(target.wrapping_add(4), e.mem.u32(target.wrapping_add(4)).wrapping_add(1));
                        let remaining = (total - 1) as u32;
                        e.mem.set_u32(candidates.wrapping_add(4), remaining);
                        if remaining != best {
                            copy_vec16(e, chosen, end);
                        }
                    }
                }
                face += 1;
                let geometry = e.mem.u32(this_addr.wrapping_add(SHAPE_GEOMETRY));
                if face >= e.mem.i32(geometry.wrapping_add(0x18)) {
                    break;
                }
            }
        }
        if !exhausted && e.mem.i32(candidates.wrapping_add(4)) > 0 {
            let index = e.mem.u32(this_addr.wrapping_add(0x58));
            let router = memory_router(e);
            let allocator = e.mem.u32(router.wrapping_add(0x10));
            let data = e.mem.u32(candidates);
            let remaining = e.mem.u32(candidates.wrapping_add(4));
            typed_call!(
                crate::dispatch::FAMILY,
                0x00d5_a4c0,
                crate::dispatch::operations::invoke(
                    e,
                    Ptr::new(target),
                    Ptr::new(allocator),
                    index,
                    Ptr::new(data),
                    remaining
                )
            );
        }
        let top = e.mem.u32(saved_top);
        if top == e.mem.u32(originals) {
            e.mem.set_u32(originals.wrapping_add(4), 0);
        }
        let router = memory_router(e);
        e.mem.set_u32(router, top);
        free_vectors(e, originals, true);
        e.mem.set_u32(originals, 0);
        e.mem.set_u32(originals.wrapping_add(8), 0x8000_0000);
        free_vectors(e, candidates, false);
    });
}

// Typed from 00d5a360
/// Replaces the 16-byte vector array at `this + 0x54` from `source`, reallocating if needed and reordering if geometry is present.
pub fn assign_convex_vertices(e: &mut Engine, this: Ptr, source: Ptr) {
    let this_addr = this.addr();
    let source_addr = source.addr();
    let router = memory_router(e);
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let capacity = e.mem.i32(this_addr.wrapping_add(0x5c));
    let wanted = e.mem.i32(source_addr.wrapping_add(4));
    if (capacity & 0x3fff_ffff) < wanted {
        if capacity >= 0 {
            let bytes = ((capacity & 0x3fff_ffff) as u32) << 4;
            let data = e.mem.u32(this_addr.wrapping_add(0x54));
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        let bytes = e.mem.u32(source_addr.wrapping_add(4)) << 4;
        e.with_stack(4, |e, size| {
            e.mem.set_u32(size.addr(), bytes);
            let data = e.vcall(allocator, 0xc, &args![size]).u32();
            e.mem.set_u32(this_addr.wrapping_add(0x54), data);
            let granted = e.mem.i32(size.addr());
            e.mem.set_i32(this_addr.wrapping_add(0x5c), granted / 16);
        });
    }
    let count = e.mem.i32(source_addr.wrapping_add(4));
    let data = e.mem.u32(this_addr.wrapping_add(0x54));
    e.mem.set_i32(this_addr.wrapping_add(0x58), count);
    let from = e.mem.u32(source_addr);
    for i in 0..count.max(0) as u32 {
        copy_vec16(e, data.wrapping_add(16 * i), from.wrapping_add(16 * i));
    }
    if e.mem.u32(this_addr.wrapping_add(SHAPE_GEOMETRY)) != 0 {
        typed_call!(super::FAMILY, 0x00d5_9f40, reorder_convex_vertices(e, this));
    }
}

// Typed from 00d5a410
/// Splices `inserted` 16-byte vectors from `source` in place of `removed` elements at `index` of `hkArray` `this`.
pub fn splice_vector_array(
    e: &mut Engine,
    this: Ptr,
    allocator: Ptr,
    index: u32,
    removed: u32,
    source: Ptr,
    inserted: u32,
) {
    let this_addr = this.addr();
    let size = e.mem.u32(this_addr.wrapping_add(4));
    let new_size = size.wrapping_sub(removed).wrapping_add(inserted);
    let tail = size.wrapping_sub(index).wrapping_sub(removed);
    let capacity = (e.mem.u32(this_addr.wrapping_add(8)) & 0x3fff_ffff) as i32;
    if capacity < new_size as i32 {
        let doubled = capacity.wrapping_add(capacity);
        let grown = if (new_size as i32) < doubled {
            doubled
        } else {
            new_size as i32
        };
        typed_call!(
            super::FAMILY,
            0x00c9_08c0,
            super::world::reserve(e, allocator, this, grown, 0x10)
        );
    }
    let data = e.mem.u32(this_addr);
    let to = (index.wrapping_add(inserted) << 4).wrapping_add(data);
    let from = (removed.wrapping_add(index) << 4).wrapping_add(data);
    typed_call!(
        super::FAMILY,
        0x00d2_cc70,
        super::collision_agents::hk_mem_util_mem_move(e, to, from, tail << 4)
    );
    let start = (index << 4).wrapping_add(e.mem.u32(this_addr));
    if (inserted as i32) > 0 {
        for i in 0..inserted {
            copy_vec16(
                e,
                start.wrapping_add(16 * i),
                source.addr().wrapping_add(16 * i),
            );
        }
    }
    e.mem.set_u32(this_addr.wrapping_add(4), new_size);
}

// Typed from 00d87940
/// Starts a Win32 worker thread for `this` and raises `MS_VC_EXCEPTION` (`0x406d1388`) to name it for debuggers.
pub fn start_worker_thread(
    e: &mut Engine,
    this: Ptr,
    start: u32,
    parameter: u32,
    name: Ptr,
    stack_size: u32,
) -> u32 {
    let (handle, thread_id) = e.with_stack(4, |e, id_slot| {
        e.mem.set_u32(id_slot.addr(), parameter);
        let handle = e
            .call(
                CREATE_THREAD,
                &args![0u32, stack_size, start, parameter, 0u32, id_slot],
            )
            .u32();
        (handle, e.mem.u32(id_slot.addr()))
    });
    e.mem.set_u32(this.addr(), handle);
    if handle == 0 {
        return 1;
    }
    e.mem.set_u32(this.addr().wrapping_add(8), thread_id);
    e.mem.set_u32(this.addr().wrapping_add(0xc), 0);
    e.with_stack(16, |e, info| {
        e.mem.set_u32(info.addr(), THREAD_NAME_INFO_TYPE);
        e.mem.set_u32(info.addr().wrapping_add(4), name.addr());
        e.mem.set_u32(info.addr().wrapping_add(8), thread_id);
        e.mem.set_u32(info.addr().wrapping_add(12), 0);
        e.call(
            RAISE_EXCEPTION,
            &args![THREAD_NAME_EXCEPTION, 0u32, 4u32, info],
        );
    });
    0
}

// Typed from 00d87a40
/// Returns `GetCurrentThreadId()` zero-extended to 64 bits.
pub fn current_thread_id_u64(e: &mut Engine) -> u64 {
    u64::from(e.call(GET_CURRENT_THREAD_ID, &args![]).u32())
}

// Typed from 00dcb0b0
/// Tail-forwards a virtual call to slot `+0x18` of the inner object at `this + 0xc`, preserving all stack arguments and return registers.
pub fn forward_vslot_18(e: &mut Engine, words: &[u32]) -> Ret {
    let inner = e.mem.u32(words[0].wrapping_add(0xc));
    e.vcall(inner, 0x18, &words[1..])
}

// Typed from 00e673f0
/// Returns the triangle count for triangle-list geometry (`index_count / 3`), or 0 for other topology types.
pub fn geometry_triangle_count(e: &mut Engine, this: Ptr) -> i32 {
    let this = this.addr();
    let mut count = e.mem.i32(this.wrapping_add(0x10));
    if count == 0 {
        count = e.mem.i32(this.wrapping_add(0x1c));
    }
    if e.mem.i8(this.wrapping_add(8)) == 1 {
        count / 3
    } else {
        0
    }
}

// Typed from 00e67420
/// Writes the three vertex indices of `triangle` into `first`/`second`/`third` for 16- or 32-bit list/strip geometry, or `-1` on failure.
pub fn geometry_triangle_indices(
    e: &mut Engine,
    this: Ptr,
    triangle: u32,
    first: Ptr,
    second: Ptr,
    third: Ptr,
) -> bool {
    let this = this.addr();
    let outs = [first.addr(), second.addr(), third.addr()];
    let (array_at, size, start) = if e.mem.u32(this.wrapping_add(0x10)) != 0 {
        match e.mem.i8(this.wrapping_add(8)) {
            1 => (0x0cu32, 2u32, triangle.wrapping_mul(3)),
            2 => (0x0c, 2, triangle),
            _ => (0, 0, 0),
        }
    } else if e.mem.u32(this.wrapping_add(0x1c)) != 0 {
        match e.mem.i8(this.wrapping_add(8)) {
            1 => (0x18, 4, triangle.wrapping_mul(3)),
            2 => (0x18, 4, triangle),
            _ => (0, 0, 0),
        }
    } else {
        (0, 0, 0)
    };
    if size == 0 {
        for out in outs {
            e.mem.set_u32(out, 0xffff_ffff);
        }
        return false;
    }
    for (k, &out) in outs.iter().enumerate() {
        let base = e.mem.u32(this.wrapping_add(array_at));
        let at = base.wrapping_add(
            start
                .wrapping_add(u32::try_from(k).unwrap())
                .wrapping_mul(size),
        );
        let index = if size == 2 {
            u32::from(e.mem.u16(at))
        } else {
            e.mem.u32(at)
        };
        e.mem.set_u32(out, index);
    }
    true
}

// Typed from 00e67570
/// Computes and stores a convex-hull face's unit plane normal at `+0` and plane distance at `+0x40`.
pub fn hull_compute_face_plane(e: &mut Engine, this: Ptr) {
    let face = this.addr();
    let p1 = load_vec4(e, e.mem.u32(face.wrapping_add(0x20)));
    let p0_at = e.mem.u32(face.wrapping_add(0x10));
    let p0 = load_vec4(e, p0_at);
    let p2 = load_vec4(e, e.mem.u32(face.wrapping_add(0x30)));
    let normal = cross_vec4(sse::subps(p0, p1), sse::subps(p1, p2));
    let unit = hull_normalize(e, normal);
    store_vec4(e, face, normal);
    store_vec4(e, face, unit);
    let p0 = load_vec4(e, p0_at);
    let distance = sum3_vec4(sse::mulps(unit, p0));
    e.mem.set_u32(
        face.wrapping_add(FACE_DISTANCE),
        x87_quiet(distance).to_bits(),
    );
}

// Typed from 00e67660
/// Recursively removes faces visible from `point`, collects horizon edges, and pushes removed faces onto the free stack.
pub fn hull_remove_visible_faces(
    e: &mut Engine,
    this: Ptr,
    face: Ptr,
    point: Ptr,
    count: Ptr,
    edge: Ptr,
) -> u32 {
    let hull = this.addr();
    let face_at = face.addr();
    let mut result = 0u32;
    for k in 0..3u32 {
        let twin = e.mem.u32(face_at.wrapping_add(0x18 + 0x10 * k));
        let other = e.mem.u32(twin.wrapping_add(0xc));
        let mut mark = e.mem.u32(other.wrapping_add(FACE_MARK));
        if mark == 0 {
            mark = typed_call!(
                super::FAMILY,
                0x00e6_3af0,
                super::geometry_support::plane_clip::clip_against_plane(
                    e,
                    Ptr::new(other),
                    point,
                    this,
                    Ptr::new(hull.wrapping_add(4))
                )
            );
            e.mem.set_u32(other.wrapping_add(FACE_MARK), mark);
            if mark == 1 {
                result = typed_call!(
                    super::FAMILY,
                    0x00e6_7660,
                    hull_remove_visible_faces(e, this, Ptr::new(other), point, count, edge)
                );
                if result == 2 {
                    break;
                }
                continue;
            }
            if mark == 4 {
                result = 2;
                break;
            }
        }
        if mark == 2 {
            let vertex = e.mem.u32(twin);
            e.mem.set_u32(vertex.wrapping_add(0x30), twin);
            let n = e.mem.u32(count.addr());
            e.mem.set_u32(count.addr(), n.wrapping_add(1));
            e.mem.set_u32(edge.addr(), twin);
        }
    }
    let far = x87_quiet_bits(e.mem.u32(HULL_FAR));
    e.mem.set_u32(face_at.wrapping_add(FACE_DISTANCE), far);
    let free = e.mem.i32(hull.wrapping_add(HULL_FREE_COUNT));
    if free >= 100 {
        return 2;
    }
    e.mem.set_u32(
        hull.wrapping_add(HULL_FREE_FACES)
            .wrapping_add(4 * (free as u32)),
        face_at,
    );
    e.mem.set_i32(hull.wrapping_add(HULL_FREE_COUNT), free + 1);
    result
}

// Typed from 00e67740
/// Builds `count` cone faces joining the horizon ring starting at `start` to `point`, then clears hull marks.
pub fn hull_build_horizon_cone(
    e: &mut Engine,
    this: Ptr,
    count: i32,
    start: Ptr,
    point: Ptr,
) -> u32 {
    let hull = this.addr();
    let point = point.addr();
    e.with_stack(0x1c0, |e, frame| {
        let faces = frame.addr().wrapping_add(0x30);
        let mut top = e
            .mem
            .i32(hull.wrapping_add(HULL_FREE_COUNT))
            .wrapping_sub(1);
        let mut taken = 0u32;
        let mut remaining = count;
        if count != 0 {
            let mut slot = hull
                .wrapping_add(HULL_FREE_FACES)
                .wrapping_add((top as u32).wrapping_mul(4));
            loop {
                if top < 0 {
                    break;
                }
                let face = e.mem.u32(slot);
                let free = e.mem.u32(hull.wrapping_add(HULL_FREE_COUNT));
                e.mem
                    .set_u32(hull.wrapping_add(HULL_FREE_COUNT), free.wrapping_sub(1));
                e.mem.set_u32(faces.wrapping_add(4 * taken), face);
                remaining -= 1;
                taken += 1;
                top -= 1;
                slot = slot.wrapping_sub(4);
                if remaining == 0 {
                    break;
                }
            }
        }
        if remaining > 0 {
            let records = e.mem.i32(hull.wrapping_add(HULL_FACE_COUNT));
            let grown = records.wrapping_add(remaining);
            let mut offset = (records as u32).wrapping_mul(0x50);
            for _ in 0..remaining {
                e.mem.set_u32(
                    faces.wrapping_add(4 * taken),
                    hull.wrapping_add(HULL_FACES).wrapping_add(offset),
                );
                offset = offset.wrapping_add(0x50);
                taken += 1;
            }
            e.mem.set_i32(hull.wrapping_add(HULL_FACE_COUNT), grown);
        }
        let mut edge = start.addr();
        if count > 0 {
            let zero = e.mem.f32(ZERO);
            let mut index = 0i32;
            loop {
                if edge == 0 {
                    return 2;
                }
                let face = e.mem.u32(faces.wrapping_add(4 * (index as u32)));
                let next_index = index + 1;
                let next = if next_index < count {
                    e.mem.u32(faces.wrapping_add(4 * (next_index as u32)))
                } else {
                    e.mem.u32(faces)
                };
                e.mem.set_u32(face.wrapping_add(0x1c), face);
                e.mem.set_u32(face.wrapping_add(0x2c), face);
                e.mem.set_u32(face.wrapping_add(0x3c), face);
                e.mem
                    .set_u32(face.wrapping_add(0x14), face.wrapping_add(0x20));
                e.mem
                    .set_u32(face.wrapping_add(0x24), face.wrapping_add(0x30));
                e.mem
                    .set_u32(face.wrapping_add(0x34), face.wrapping_add(0x10));
                let end_vertex = e.mem.u32(e.mem.u32(edge.wrapping_add(4)));
                let start_vertex = e.mem.u32(edge);
                e.mem.set_u32(face.wrapping_add(0x10), end_vertex);
                e.mem.set_u32(face.wrapping_add(0x30), point);
                e.mem.set_u32(face.wrapping_add(0x20), start_vertex);
                e.mem.set_u32(edge.wrapping_add(8), face.wrapping_add(0x10));
                e.mem.set_u32(face.wrapping_add(0x18), edge);
                e.mem
                    .set_u32(next.wrapping_add(0x28), face.wrapping_add(0x30));
                e.mem
                    .set_u32(face.wrapping_add(0x38), next.wrapping_add(0x20));
                let b = load_vec4(e, end_vertex);
                let a = load_vec4(e, start_vertex);
                let p = load_vec4(e, point);
                let normal = cross_vec4(sse::subps(b, a), sse::subps(a, p));
                let length2 = sum3_vec4(sse::mulps(normal, normal));
                if f64::from(length2) == 0.0 {
                    return 2;
                }
                let scale = hull_unit_scale(e, length2, zero);
                let unit = sse::mulps([scale; 4], normal);
                let distance = sum3_vec4(sse::mulps(b, unit));
                e.mem.set_u32(
                    face.wrapping_add(FACE_DISTANCE),
                    x87_quiet(distance).to_bits(),
                );
                store_vec4(e, face, unit);
                let vertex = e.mem.u32(e.mem.u32(edge.wrapping_add(4)));
                edge = e.mem.u32(vertex.wrapping_add(0x30));
                e.mem.set_u32(vertex.wrapping_add(0x30), 0);
                index = next_index;
                if index >= count {
                    break;
                }
            }
        }
        clear_hull_marks(e, hull);
        if start.addr() != edge {
            2
        } else {
            0
        }
    })
}

// Typed from 00e679d0
/// Constructs the initial 4-face tetrahedron from the edge table at `010ed0f0`, fixing winding orientation if inverted.
pub fn hull_init_tetrahedron(e: &mut Engine, this: Ptr) {
    let hull = this.addr();
    e.mem.set_u32(hull.wrapping_add(HULL_FACE_COUNT), 4);
    let mut table = HULL_EDGE_TABLE;
    for face_index in 0..4u32 {
        let face = hull
            .wrapping_add(HULL_FACES)
            .wrapping_add(0x50 * face_index);
        e.mem
            .set_u32(face.wrapping_add(0x14), face.wrapping_add(0x20));
        e.mem
            .set_u32(face.wrapping_add(0x24), face.wrapping_add(0x30));
        e.mem.set_u32(face.wrapping_add(FACE_MARK), 0);
        e.mem
            .set_u32(face.wrapping_add(0x34), face.wrapping_add(0x10));
        for k in 0..3u32 {
            let edge = face.wrapping_add(0x10 + 0x10 * k);
            e.mem.set_u32(edge.wrapping_add(0xc), face);
            let vertex = e.mem.u32(table).wrapping_add(hull).wrapping_add(0x20);
            e.mem.set_u32(edge, vertex);
            let twin = e
                .mem
                .u32(table.wrapping_add(8))
                .wrapping_add(e.mem.u32(table.wrapping_add(4)))
                .wrapping_add(hull)
                .wrapping_add(0xf80);
            e.mem.set_u32(edge.wrapping_add(8), twin);
            table = table.wrapping_add(0xc);
        }
    }
    let last = hull.wrapping_add(0x1060);
    typed_call!(
        super::FAMILY,
        0x00e6_7570,
        hull_compute_face_plane(e, Ptr::new(last))
    );
    let v1 = load_vec4(e, hull.wrapping_add(0x60));
    let v0 = load_vec4(e, hull.wrapping_add(0x20));
    let normal = load_vec4(e, last);
    let side = sum3_vec4(sse::mulps(sse::subps(v0, v1), normal));
    if 0.0 < f64::from(side) {
        let (first, second) = (hull.wrapping_add(0x60), hull.wrapping_add(0x20));
        e.mem.set_u32(hull.wrapping_add(0x1020), first);
        e.mem.set_u32(hull.wrapping_add(0xfd0), first);
        e.mem.set_u32(hull.wrapping_add(0xf80), first);
        e.mem.set_u32(hull.wrapping_add(0x1070), second);
        e.mem.set_u32(hull.wrapping_add(0xfe0), second);
        e.mem.set_u32(hull.wrapping_add(0xfa0), second);
    }
    for face_index in 0..4u32 {
        let face = hull
            .wrapping_add(HULL_FACES)
            .wrapping_add(0x50 * face_index);
        typed_call!(
            super::FAMILY,
            0x00e6_7570,
            hull_compute_face_plane(e, Ptr::new(face))
        );
    }
}

// Typed from 00e67ae0
/// Walks across convex-hull half-edges from `face` toward the closest supporting face, stopping at a local minimum or cycle.
pub fn hull_walk_to_face(e: &mut Engine, this: Ptr, face: Ptr) -> Ptr {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00e6_7fd0,
        crate::dispatch::object_callbacks::clear_offset(e, this);
        inline
    );
    let edge_scale = x87_load64(e.mem.u64(HULL_EDGE_SCALE));
    let plane_scale = x87_load64(e.mem.u64(HULL_PLANE_SCALE));
    let start = face.addr();
    let mut current = start;
    let mut entered = 0u32;
    loop {
        e.mem.set_u32(current.wrapping_add(FACE_MARK), 3);
        let mut crossing = None;
        for k in 0..3u32 {
            let edge = current.wrapping_add(0x10 + 0x10 * k);
            if edge == entered {
                continue;
            }
            let v0 = load_vec4(e, e.mem.u32(edge));
            let v1 = load_vec4(e, e.mem.u32(e.mem.u32(edge.wrapping_add(4))));
            let d = sse::subps(v1, v0);
            let length2 = sum3_vec4(sse::mulps(d, d));
            let normal = load_vec4(e, current);
            let c = sse::subps(
                sse::mulps(shuffle_vec4(d, 0xc9), shuffle_vec4(normal, 0xd2)),
                sse::mulps(shuffle_vec4(d, 0xd2), shuffle_vec4(normal, 0xc9)),
            );
            let side = x87_load32(sum3_vec4(sse::mulps(c, v0)).to_bits());
            let magnitude = x87_store32(side.abs());
            let weighted = x87_mul(side, x87_m32(magnitude));
            let limit = x87_load32(x87_store32(x87_mul(
                x87_load32(length2.to_bits()),
                edge_scale,
            )));
            if limit.partial_cmp(&weighted) != Some(std::cmp::Ordering::Greater) {
                continue;
            }
            let twin = e.mem.u32(edge.wrapping_add(8));
            let neighbour = e.mem.u32(twin.wrapping_add(0xc));
            let start_distance = e.mem.u32(start.wrapping_add(FACE_DISTANCE));
            let crosses =
                if 0.0.partial_cmp(&x87_m32(start_distance)) != Some(std::cmp::Ordering::Less) {
                    true
                } else {
                    let theirs = x87_load32(e.mem.u32(neighbour.wrapping_add(FACE_DISTANCE)));
                    let ours = x87_mul(x87_load32(start_distance), plane_scale);
                    ours.partial_cmp(&theirs) != Some(std::cmp::Ordering::Greater)
                };
            if crosses {
                crossing = Some((k, neighbour));
                break;
            }
        }
        let Some((k, neighbour)) = crossing else {
            return Ptr::new(current);
        };
        let done = e.mem.u32(neighbour.wrapping_add(FACE_MARK)) == 3;
        entered = e.mem.u32(current.wrapping_add(0x18 + 0x10 * k));
        current = neighbour;
        if done {
            return Ptr::new(current);
        }
    }
}

// Typed from 00e67c50
/// Finds the closest separating plane pair between two hulls, storing the winning faces and normalized separating direction/distance.
pub fn hull_closest_plane_pair(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    direction: Ptr,
    first_face: Ptr,
    second_face: Ptr,
) {
    let store = |value: f64| x87_load32(x87_store32(value));
    let mut best = store(x87_load32(e.mem.u32(HULL_FAR)));
    let mut weight_a = 0.0f64;
    let mut weight_b = 0.0f64;
    let one = 1.0f64;
    let zero = 0.0f64;
    let first = first.addr();
    let second = second.addr();
    let mut index_a = e
        .mem
        .i32(first.wrapping_add(HULL_FACE_COUNT))
        .wrapping_sub(1);
    while index_a >= 0 {
        let face_a = first
            .wrapping_add(HULL_FACES)
            .wrapping_add(0x50 * (index_a as u32));
        let distance_a = x87_load32(e.mem.u32(face_a.wrapping_add(FACE_DISTANCE)));
        let square_a = x87_mul(distance_a, distance_a);
        if best.partial_cmp(&square_a) != Some(std::cmp::Ordering::Less) {
            let count_b = e
                .mem
                .i32(second.wrapping_add(HULL_FACE_COUNT))
                .wrapping_sub(1);
            if count_b >= 1 {
                let mut index_b = count_b;
                while index_b != 0 {
                    let face_b = second
                        .wrapping_add(HULL_FACES)
                        .wrapping_add(0x50 * (index_b as u32));
                    let distance_b = x87_load32(e.mem.u32(face_b.wrapping_add(FACE_DISTANCE)));
                    let square_b = x87_mul(distance_b, distance_b);
                    if best.partial_cmp(&square_b) != Some(std::cmp::Ordering::Less) {
                        let limit = x87_load32(e.mem.u32(HULL_COSINE_LIMIT));
                        let normal_a = load_vec4(e, face_a);
                        let normal_b = load_vec4(e, face_b);
                        let c = x87_load32(sum3_vec4(sse::mulps(normal_b, normal_a)).to_bits());
                        if c.partial_cmp(&limit) != Some(std::cmp::Ordering::Less) {
                            let a =
                                store(x87_load32(e.mem.u32(face_a.wrapping_add(FACE_DISTANCE))));
                            let b =
                                store(x87_load32(e.mem.u32(face_b.wrapping_add(FACE_DISTANCE))));
                            let p = store(x87_sub(a, x87_mul(c, b)));
                            let q = store(x87_sub(b, x87_mul(c, a)));
                            let epsilon = x87_load32(e.mem.u32(HULL_EPSILON));
                            let (value, wa, wb) = if p > epsilon {
                                if q > epsilon {
                                    let (x, w, u, v) = if q < p {
                                        let r = store(x87_div(q, p));
                                        let denominator = x87_add(x87_mul(c, r), one);
                                        let u = store(x87_div(one, denominator));
                                        let v = store(x87_mul(u, r));
                                        let w = store(x87_div(a, denominator));
                                        (store(x87_mul(r, w)), w, u, v)
                                    } else {
                                        let r = store(x87_div(p, q));
                                        let denominator = x87_add(x87_mul(c, r), one);
                                        let v = store(x87_div(one, denominator));
                                        let u = store(x87_mul(r, v));
                                        let x = store(x87_div(b, denominator));
                                        (x, store(x87_mul(r, x)), u, v)
                                    };
                                    let y = store(x87_add(x87_mul(c, x), w));
                                    let c2 = x87_mul(c, c);
                                    let spread = x87_sub(one, c2);
                                    let xs = x87_mul(spread, x);
                                    let xx = x87_mul(x, xs);
                                    let yy = x87_mul(y, y);
                                    (store(x87_add(yy, xx)), u, v)
                                } else if b > zero {
                                    (store(x87_mul(a, a)), one, store(zero))
                                } else {
                                    let half = x87_load32(e.mem.u32(HALF));
                                    (store(x87_mul(c, -c)), store(half), store(half))
                                }
                            } else if epsilon < a {
                                (store(x87_mul(b, b)), store(zero), one)
                            } else {
                                let half = x87_load32(e.mem.u32(HALF));
                                (store(x87_mul(c, -c)), store(half), store(half))
                            };
                            if best > value {
                                weight_a = wa;
                                e.mem.set_u32(first_face.addr(), face_a);
                                weight_b = wb;
                                e.mem.set_u32(second_face.addr(), face_b);
                                best = value;
                            }
                        }
                    }
                    index_b -= 1;
                }
            }
        }
        index_a -= 1;
    }
    let face_a = e.mem.u32(first_face.addr());
    let floor = f64::from_bits(e.mem.u64(DOUBLE_ZERO));
    let scaled_a = sse::mulps(
        [f32::from_bits(x87_store32(weight_a)); 4],
        load_vec4(e, face_a),
    );
    let zero_bits = e.mem.f32(ZERO);
    store_vec4(e, direction.addr(), scaled_a);
    let face_b = e.mem.u32(second_face.addr());
    let sum = sse::addps(
        sse::mulps(
            [f32::from_bits(x87_store32(weight_b)); 4],
            load_vec4(e, face_b),
        ),
        scaled_a,
    );
    let scale = hull_unit_scale(e, sum3_vec4(sse::mulps(sum, sum)), zero_bits);
    store_vec4(e, direction.addr(), sse::mulps([scale; 4], sum));
    let clamped = if best < floor { zero } else { best };
    let root = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, x87_load32(x87_store32(clamped)))
    );
    let root = x87_store32(x87_load32(x87_store32(root)));
    e.mem.set_u32(direction.addr().wrapping_add(0xc), root);
}

/// Havok functions from `unplaced-b` Group B5, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00d5_4a40,
            compile_mopp_with_mediator(Ptr, u32, Ptr, Ptr) -> u32
        ),
        entry!(0x00d5_4cd0, build_mopp_code(Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d5_4de0, init_mopp_settings(Ptr) -> Ptr),
        entry!(0x00d5_4e40, copy_vector16(Ptr, Ptr)),
        entry!(0x00d5_9f40, reorder_convex_vertices(Ptr)),
        entry!(0x00d5_a360, assign_convex_vertices(Ptr, Ptr)),
        entry!(
            0x00d5_a410,
            splice_vector_array(Ptr, Ptr, u32, u32, Ptr, u32)
        ),
        entry!(
            0x00d8_7940,
            start_worker_thread(Ptr, u32, u32, Ptr, u32) -> u32
        ),
        entry!(0x00d8_7a40, current_thread_id_u64() -> u64),
        (0x00dc_b0b0, forward_vslot_18 as AbiFn),
        entry!(0x00e6_73f0, geometry_triangle_count(Ptr) -> i32),
        entry!(
            0x00e6_7420,
            geometry_triangle_indices(Ptr, u32, Ptr, Ptr, Ptr) -> bool
        ),
        entry!(0x00e6_7570, hull_compute_face_plane(Ptr)),
        entry!(
            0x00e6_7660,
            hull_remove_visible_faces(Ptr, Ptr, Ptr, Ptr, Ptr) -> u32
        ),
        entry!(
            0x00e6_7740,
            hull_build_horizon_cone(Ptr, i32, Ptr, Ptr) -> u32
        ),
        entry!(0x00e6_79d0, hull_init_tetrahedron(Ptr)),
        entry!(0x00e6_7ae0, hull_walk_to_face(Ptr, Ptr) -> Ptr),
        entry!(
            0x00e6_7c50,
            hull_closest_plane_pair(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
    ]
}
