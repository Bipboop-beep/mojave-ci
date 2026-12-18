//! `NiIntersector` destructor (`00eae6d0`), derived scalar deleting destructor (`00eaee30`),
//! and the six derived intersector constructors (`00eae9e0`, `00eaedc0`, `00eb3750`, `00eb3890`,
//! `00eb3c40`, `00eb5e30`).

use super::bv_common::{
    copy_point, load_r, spill_r, store_r, use_x87, MEMORY_DEALLOCATE, MEMORY_MANAGER,
};
use super::FAMILY;
use crate::native::{Main24, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// Base `NiIntersector` constructor (`00eae720`) and vtable (`010f1a84`).
const NI_INTERSECTOR_VTABLE: u32 = 0x010f_1a84;

/// Derived intersector vtables and initial `FLT_MAX` parameter constants in `.rdata`.
const CAPSULE_SPHERE_VTABLE: u32 = 0x010f_1aa0;
const CAPSULE_SPHERE_PARAM_INIT: u32 = 0x010f_1a98;

const CAPSULE_CAPSULE_VTABLE: u32 = 0x010f_1abc;
const CAPSULE_CAPSULE_PARAM_INIT: u32 = 0x010f_1ab4;

const CAPSULE_TRI_VTABLE: u32 = 0x010f_1ad8;
const CAPSULE_TRI_PARAM_INIT: u32 = 0x010f_1ad0;

const BOX_CAPSULE_VTABLE: u32 = 0x010f_1af4;
const BOX_CAPSULE_PARAM_INIT: u32 = 0x010f_1aec;

const BOX_SPHERE_VTABLE: u32 = 0x010f_1b10;
const BOX_SPHERE_PARAM_INIT: u32 = 0x010f_1b08;

const SPHERE_TRI_VTABLE: u32 = 0x010f_1b2c;
const SPHERE_TRI_PARAM_INIT: u32 = 0x010f_1b24;

/// Calls `NiIntersector::NiIntersector` (`00eae720`) with quieted float arguments.
fn init_intersector_base(
    e: &mut Engine,
    this: Ptr,
    max_time: f32,
    derivative_time_step: f32,
    pseudodistance_threshold: f32,
    max_iterations: i32,
) {
    let quiet = |v: f32| x87_quiet_bits(v.to_bits());
    engine_core::typed_call!(
        crate::collision::FAMILY,
        0x00ea_e720,
        crate::collision::intersector_base::construct(
            e,
            crate::word_as(this),
            crate::word_as(quiet(max_time)),
            crate::word_as(quiet(derivative_time_step)),
            crate::word_as(quiet(pseudodistance_threshold)),
            crate::word_as(max_iterations)
        )
    );
}

fn store_inv_radius_sum_sqr_in<R: Real>(e: &mut Engine, dst: u32, r0_addr: u32, r1_addr: u32) {
    let sum = spill_r(load_r::<R>(e, r0_addr) + load_r::<R>(e, r1_addr));
    store_r(e, dst, R::ONE / (sum * sum));
}

fn store_inv_radius_sqr_in<R: Real>(e: &mut Engine, dst: u32, r_addr: u32) {
    let r = load_r::<R>(e, r_addr);
    store_r(e, dst, R::ONE / (r * r));
}

/// Shared body of `NiCapsuleSphereIntersector` (`00eae9e0`) and `NiCapsuleCapsuleIntersector`
/// (`00eaedc0`): base ctor, pair pointers, vtable, `1 / (r0 + r1)^2`, and initial parameter slots.
#[allow(clippy::too_many_arguments)]
fn construct_sum_radius_pair(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    max_time: f32,
    derivative_time_step: f32,
    pseudodistance_threshold: f32,
    max_iterations: i32,
    vtable: u32,
    first_radius_offset: u32,
    second_radius_offset: u32,
    init_param_addr: u32,
    param_offsets: &[u32],
) -> Ptr {
    init_intersector_base(
        e,
        this,
        max_time,
        derivative_time_step,
        pseudodistance_threshold,
        max_iterations,
    );
    let base = this.addr();
    e.mem.set_u32(base + 0x38, first.addr());
    e.mem.set_u32(base, vtable);
    e.mem.set_u32(base + 0x3c, second.addr());
    let r0 = first.addr().wrapping_add(first_radius_offset);
    let r1 = second.addr().wrapping_add(second_radius_offset);
    if use_x87() {
        store_inv_radius_sum_sqr_in::<Main24>(e, base + 0x40, r0, r1);
    } else {
        store_inv_radius_sum_sqr_in::<f64>(e, base + 0x40, r0, r1);
    }
    let parameter = x87_quiet_bits(e.mem.u32(init_param_addr));
    for &offset in param_offsets {
        e.mem.set_u32(base + offset, parameter);
    }
    this
}

/// Shared body of `NiBoxCapsuleIntersector` (`00eb3890`) and `NiBoxSphereIntersector` (`00eb3c40`):
/// base ctor, volume pointers, vtable, `1 / r^2`, and three initial parameter slots.
#[allow(clippy::too_many_arguments)]
fn construct_box_volume_pair(
    e: &mut Engine,
    this: Ptr,
    box_volume: Ptr,
    other: Ptr,
    max_time: f32,
    derivative_time_step: f32,
    pseudodistance_threshold: f32,
    max_iterations: i32,
    vtable: u32,
    other_radius_offset: u32,
    init_param_addr: u32,
) -> Ptr {
    init_intersector_base(
        e,
        this,
        max_time,
        derivative_time_step,
        pseudodistance_threshold,
        max_iterations,
    );
    let base = this.addr();
    e.mem.set_u32(base + 0x3c, other.addr());
    e.mem.set_u32(base, vtable);
    e.mem.set_u32(base + 0x38, box_volume.addr());
    let r = other.addr().wrapping_add(other_radius_offset);
    if use_x87() {
        store_inv_radius_sqr_in::<Main24>(e, base + 0x40, r);
    } else {
        store_inv_radius_sqr_in::<f64>(e, base + 0x40, r);
    }
    let parameter = x87_quiet_bits(e.mem.u32(init_param_addr));
    for offset in [0x44u32, 0x48, 0x4c] {
        e.mem.set_u32(base + offset, parameter);
    }
    this
}

fn fill_triangle_edges_in<R: Real>(e: &mut Engine, base: u32, origin: u32, v1: u32, v2: u32) {
    for (edge, vertex) in [(0x48u32, v1), (0x54, v2)] {
        for offset in [0u32, 4, 8] {
            let diff = load_r::<R>(e, vertex.wrapping_add(offset))
                - load_r::<R>(e, origin.wrapping_add(offset));
            store_r(e, base + edge + offset, diff);
        }
    }
}

/// Shared body of `NiCapsuleTriIntersector` (`00eb3750`) and `NiSphereTriIntersector` (`00eb5e30`):
/// base ctor, vtable, volume pointer, triangle origin + two edge vectors, `1 / r^2`, and two
/// initial parameter slots.
#[allow(clippy::too_many_arguments)]
fn construct_volume_triangle(
    e: &mut Engine,
    this: Ptr,
    volume: Ptr,
    vertex0: Ptr,
    vertex1: Ptr,
    vertex2: Ptr,
    max_time: f32,
    derivative_time_step: f32,
    pseudodistance_threshold: f32,
    max_iterations: i32,
    vtable: u32,
    radius_offset: u32,
    init_param_addr: u32,
) -> Ptr {
    init_intersector_base(
        e,
        this,
        max_time,
        derivative_time_step,
        pseudodistance_threshold,
        max_iterations,
    );
    let base = this.addr();
    e.mem.set_u32(base, vtable);
    e.mem.set_u32(base + 0x38, volume.addr());
    let origin = vertex0.addr();
    copy_point(e, base + 0x3c, origin);
    let r = volume.addr().wrapping_add(radius_offset);
    if use_x87() {
        fill_triangle_edges_in::<Main24>(e, base, origin, vertex1.addr(), vertex2.addr());
        store_inv_radius_sqr_in::<Main24>(e, base + 0x60, r);
    } else {
        fill_triangle_edges_in::<f64>(e, base, origin, vertex1.addr(), vertex2.addr());
        store_inv_radius_sqr_in::<f64>(e, base + 0x60, r);
    }
    let parameter = x87_quiet_bits(e.mem.u32(init_param_addr));
    e.mem.set_u32(base + 0x64, parameter);
    e.mem.set_u32(base + 0x68, parameter);
    this
}

// Typed from 00eae6d0
/// `NiIntersector::~NiIntersector` body: restores base vtable `010f1a84`.
pub fn intersector_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), NI_INTERSECTOR_VTABLE);
}

// Typed from 00eae9e0
/// `NiCapsuleSphereIntersector::NiCapsuleSphereIntersector`.
#[allow(clippy::too_many_arguments)]
pub fn capsule_sphere_construct(
    e: &mut Engine,
    this: Ptr,
    capsule: Ptr,
    sphere: Ptr,
    max_time: f32,
    derivative_time_step: f32,
    pseudodistance_threshold: f32,
    max_iterations: i32,
) -> Ptr {
    construct_sum_radius_pair(
        e,
        this,
        capsule,
        sphere,
        max_time,
        derivative_time_step,
        pseudodistance_threshold,
        max_iterations,
        CAPSULE_SPHERE_VTABLE,
        0x38,
        0x10,
        CAPSULE_SPHERE_PARAM_INIT,
        &[0x44],
    )
}

// Typed from 00eaedc0
/// `NiCapsuleCapsuleIntersector::NiCapsuleCapsuleIntersector`.
#[allow(clippy::too_many_arguments)]
pub fn capsule_capsule_construct(
    e: &mut Engine,
    this: Ptr,
    capsule0: Ptr,
    capsule1: Ptr,
    max_time: f32,
    derivative_time_step: f32,
    pseudodistance_threshold: f32,
    max_iterations: i32,
) -> Ptr {
    construct_sum_radius_pair(
        e,
        this,
        capsule0,
        capsule1,
        max_time,
        derivative_time_step,
        pseudodistance_threshold,
        max_iterations,
        CAPSULE_CAPSULE_VTABLE,
        0x38,
        0x38,
        CAPSULE_CAPSULE_PARAM_INIT,
        &[0x44, 0x48],
    )
}

// Typed from 00eaee30
/// Derived `NiIntersector` scalar deleting destructor (shared across capsule/box/sphere intersectors).
pub fn intersector_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00ea_e6d0, intersector_destruct(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00eb3750
/// `NiCapsuleTriIntersector::NiCapsuleTriIntersector`.
#[allow(clippy::too_many_arguments)]
pub fn capsule_tri_construct(
    e: &mut Engine,
    this: Ptr,
    capsule: Ptr,
    vertex0: Ptr,
    vertex1: Ptr,
    vertex2: Ptr,
    max_time: f32,
    derivative_time_step: f32,
    pseudodistance_threshold: f32,
    max_iterations: i32,
) -> Ptr {
    construct_volume_triangle(
        e,
        this,
        capsule,
        vertex0,
        vertex1,
        vertex2,
        max_time,
        derivative_time_step,
        pseudodistance_threshold,
        max_iterations,
        CAPSULE_TRI_VTABLE,
        0x38,
        CAPSULE_TRI_PARAM_INIT,
    )
}

// Typed from 00eb3890
/// `NiBoxCapsuleIntersector::NiBoxCapsuleIntersector`.
#[allow(clippy::too_many_arguments)]
pub fn box_capsule_construct(
    e: &mut Engine,
    this: Ptr,
    box_volume: Ptr,
    capsule: Ptr,
    max_time: f32,
    derivative_time_step: f32,
    pseudodistance_threshold: f32,
    max_iterations: i32,
) -> Ptr {
    construct_box_volume_pair(
        e,
        this,
        box_volume,
        capsule,
        max_time,
        derivative_time_step,
        pseudodistance_threshold,
        max_iterations,
        BOX_CAPSULE_VTABLE,
        0x38,
        BOX_CAPSULE_PARAM_INIT,
    )
}

// Typed from 00eb3c40
/// `NiBoxSphereIntersector::NiBoxSphereIntersector`.
#[allow(clippy::too_many_arguments)]
pub fn box_sphere_construct(
    e: &mut Engine,
    this: Ptr,
    box_volume: Ptr,
    sphere: Ptr,
    max_time: f32,
    derivative_time_step: f32,
    pseudodistance_threshold: f32,
    max_iterations: i32,
) -> Ptr {
    construct_box_volume_pair(
        e,
        this,
        box_volume,
        sphere,
        max_time,
        derivative_time_step,
        pseudodistance_threshold,
        max_iterations,
        BOX_SPHERE_VTABLE,
        0x10,
        BOX_SPHERE_PARAM_INIT,
    )
}

// Typed from 00eb5e30
/// `NiSphereTriIntersector::NiSphereTriIntersector`.
#[allow(clippy::too_many_arguments)]
pub fn sphere_tri_construct(
    e: &mut Engine,
    this: Ptr,
    sphere: Ptr,
    vertex0: Ptr,
    vertex1: Ptr,
    vertex2: Ptr,
    max_time: f32,
    derivative_time_step: f32,
    pseudodistance_threshold: f32,
    max_iterations: i32,
) -> Ptr {
    construct_volume_triangle(
        e,
        this,
        sphere,
        vertex0,
        vertex1,
        vertex2,
        max_time,
        derivative_time_step,
        pseudodistance_threshold,
        max_iterations,
        SPHERE_TRI_VTABLE,
        0x10,
        SPHERE_TRI_PARAM_INIT,
    )
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ea_e6d0, intersector_destruct(Ptr)),
        entry!(0x00ea_e9e0, capsule_sphere_construct(Ptr, Ptr, Ptr, f32, f32, f32, i32) -> Ptr),
        entry!(0x00ea_edc0, capsule_capsule_construct(Ptr, Ptr, Ptr, f32, f32, f32, i32) -> Ptr),
        entry!(0x00ea_ee30, intersector_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00eb_3750, capsule_tri_construct(Ptr, Ptr, Ptr, Ptr, Ptr, f32, f32, f32, i32) -> Ptr),
        entry!(0x00eb_3890, box_capsule_construct(Ptr, Ptr, Ptr, f32, f32, f32, i32) -> Ptr),
        entry!(0x00eb_3c40, box_sphere_construct(Ptr, Ptr, Ptr, f32, f32, f32, i32) -> Ptr),
        entry!(0x00eb_5e30, sphere_tri_construct(Ptr, Ptr, Ptr, Ptr, Ptr, f32, f32, f32, i32) -> Ptr),
    ]
}
