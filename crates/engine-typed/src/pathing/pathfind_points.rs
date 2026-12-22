//! The point side of `Pathfind` (the `fallout shared/pathfinding` unit of
//! `engine-fallout-pathfinding`): `Pathing::FindSafeStraightLinePathPoint` (`006d3780`) with the
//! safe-straight-line request's origin, radii and target-radius setters and destructor
//! (`006d3ac0`, `006d3ae0`, `006d3b00`, `006d3b20`), the search point its solver copies out
//! (`006d3ff0`), and the height-band comparator (`006d4020`) and candidate constructor
//! (`006d4550`) of the nearby-point collector. The solver, the collector and the point finder that
//! floods a navmesh's triangles are [`super::pathfind_steps`].
//!
//! **Floats:** the chains longer than one operation (the minimum distance `0.9 * distance + radius`
//! in `006d3780`, the reference footprint's scale product and half in its helper) are written as
//! the exe's x87 steps on the main thread (24 bits, through [`x87_mul`]/[`x87_add`]) and as plain
//! `f64` operations on the 53-bit threads, rounded to a float only at the store, as
//! [`super::pathfind::random_angle_on`] does; a single operation on two floats (the maximum
//! distance, the corner differences) goes through [`x87_step`] as well, whose result for a
//! denormal is the game's. The comparisons keep the branch the exe's `FCOM` and flag test take, so a NaN takes the exe's
//! branch; the height-band test compares against the exe's doubles as doubles.

use super::layout::{PathingLocation, PathingRequest, PathingRequestSafeStraightLine};
use super::{double_global, float_global, FAMILY};
use crate::native::{float_precision, to_float};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_mul, x87_quiet, x87_step};
use engine_core::{args, typed_call, Engine};

// Callees (cdecl unless noted; `ECX` is the first word otherwise).

/// `ECX` = safe-straight-line request: the base destructor `fn_006d3b20` runs.
const REQUEST_BASE_DESTRUCT: u32 = 0x006d_ad70;

// Data.

/// `double` `0.9`.
const NINE_TENTHS: u32 = 0x0106_b9e8;
/// `double` `0.5`.
const HALF: u32 = 0x0101_1588;
/// `float` `32.0`: the least reference size of the safe-straight-line request.
const MINIMUM_RADIUS: u32 = 0x0101_e340;
/// `double` -64.0 and 180.0: the open height band `fn_006d4020` sorts into first.
const HEIGHT_BAND_MINIMUM: u32 = 0x0106_b9f0;
const HEIGHT_BAND_MAXIMUM: u32 = 0x0104_ed58;

/// Copies `count` words from `source` to `destination`.
fn copy_words(e: &mut Engine, destination: u32, source: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

// Typed from 006d3780
/// `Pathing::FindSafeStraightLinePathPoint` (Xbox PDB): builds a
/// `PathingRequestSafeStraightLine` from reference `from` to reference `to` and asks `006d3b40`
/// for a safe point, stored in `out`. Each reference's size is the larger of its two bound
/// extents in x and y (the vtable slots +0x1dc and +0x1d8 write the maximum and minimum corners)
/// times its scale, at least 32, halved; these are the origin's (`fActorRadius`) and the
/// destination's (`fTargetRadius`, +0x74) radii. The request's `fMinDistance` is
/// `0.9 * distance + origin radius` and its `fMaxDistance` `distance + origin radius`.
pub fn pathing_find_safe_straight_line_path_point(
    e: &mut Engine,
    from: Ptr,
    to: Ptr,
    distance: f32,
    out: Ptr,
) -> bool {
    // The frame the game keeps on its stack: `EBP` at `block + 0x170 + 0x40`, the locals by their
    // `EBP`-relative offsets.
    e.with_stack(0x170 + 0x80, |e, block| {
        let ebp = block.addr() + 0x170 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let request = at(-0xd4);
        typed_call!(
            FAMILY,
            0x006e_5fa0,
            super::request::new(e, Ptr::<PathingRequestSafeStraightLine>::new(request))
        );
        let origin_location = at(-0x120);
        let result = engine_core::typed_call!(
            FAMILY,
            0x006d_cd70,
            super::location::new_from_reference(
                e,
                crate::word_as(origin_location),
                crate::word_as(from)
            )
        )
        .addr();
        typed_call!(
            FAMILY,
            0x006d_3ac0,
            super::pathfind_array_entries::set_origin(e, Ptr::new(request), Ptr::new(result))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(origin_location))
        );
        let destination_location = at(-0x148);
        let result = engine_core::typed_call!(
            FAMILY,
            0x006d_cd70,
            super::location::new_from_reference(
                e,
                crate::word_as(destination_location),
                crate::word_as(to)
            )
        )
        .addr();
        typed_call!(
            FAMILY,
            0x006d_1bc0,
            super::pathfind_accessors::set_embedded_location(
                e,
                Ptr::new(request),
                Ptr::new(result)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f7e0,
            crate::forms::fields::write_save_game_vtable(e, crate::word_as(destination_location))
        );

        // The origin's extent, from the first reference's own bounds.
        let maximum_corner = at(-0xf0);
        let minimum_corner = at(-0xe0);
        e.vcall(from.addr(), 0x1dc, &args![maximum_corner]);
        e.vcall(from.addr(), 0x1d8, &args![minimum_corner]);
        let origin_radius = reference_radius(e, from.addr(), ebp);
        typed_call!(
            FAMILY,
            0x006d_3ae0,
            super::pathfind_request_fields::set_actor_radius(
                e,
                Ptr::<PathingRequest>::new(request),
                origin_radius
            )
        );

        // The destination's extent.
        let bounds_a = at(-0x154);
        let corner = e.vcall(to.addr(), 0x1dc, &args![bounds_a]).u32();
        copy_words(e, maximum_corner, corner, 3);
        let bounds_b = at(-0x160);
        let corner = e.vcall(to.addr(), 0x1d8, &args![bounds_b]).u32();
        copy_words(e, minimum_corner, corner, 3);
        let destination_radius = reference_radius(e, to.addr(), ebp);
        typed_call!(
            FAMILY,
            0x006d_3b00,
            super::pathfind_request_fields::set_target_radius(
                e,
                Ptr::<PathingRequest>::new(request),
                destination_radius
            )
        );

        // `0.9 * distance + origin radius`: the exe rounds the product before the add when the
        // control word says 24 bits.
        let nine_tenths = double_global(e, NINE_TENTHS);
        let minimum =
            (x87_step(f64::from(distance)) * nine_tenths + f64::from(origin_radius)).single();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_7610,
            crate::forms::unplaced_a_004::set_float_b0(
                e,
                crate::word_as(request),
                crate::word_as(minimum)
            )
        );
        // One operation on two floats: plain `f32`.
        let maximum = (x87_step(f64::from(distance)) + f64::from(origin_radius)).single();
        typed_call!(
            FAMILY,
            0x006e_5ee0,
            super::requests::opt_set_max(e, Ptr::new(request), maximum)
        );
        // The third argument the game passes (0) is not read.
        let found = typed_call!(
            FAMILY,
            0x006d_3b40,
            super::pathfind_steps::safe_straight_line_find(e, Ptr::new(request), out);
            words request, out; unused 0u32
        );
        typed_call!(
            FAMILY,
            0x006d_3b20,
            super::pathfind_solvers_a::safe_straight_line_destruct(
                e,
                Ptr::<PathingRequest>::new(request)
            )
        );
        found
    })
}

/// Half the reference's footprint: the larger of the x and y differences of the corners at
/// `EBP - 0xf0` and `EBP - 0xe0` (maximum minus minimum), times the reference's scale
/// (`TESObjectREFR::GetScale`), at least 32, times 0.5.
fn reference_radius(e: &mut Engine, reference: u32, ebp: u32) -> f32 {
    let at = |off: i32| ebp.wrapping_add(off as u32);
    // One operation on two floats each: plain `f32`.
    let width =
        (x87_step(f64::from(e.mem.f32(at(-0xf0)))) - f64::from(e.mem.f32(at(-0xe0)))).single();
    let depth =
        (x87_step(f64::from(e.mem.f32(at(-0xec)))) - f64::from(e.mem.f32(at(-0xdc)))).single();
    let larger = e.call(0x0040_4010, &args![width, depth]).f32();
    let scale = f64::from(typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7400,
        crate::cell_refs::refr_ownership::scale(e, reference)
    ));
    // A double times a float, stored to a float: not exact in an `f32` on main (24 bits), so the
    // product goes through the x87 model there.
    let size = if float_precision() {
        to_float(x87_mul(scale, f64::from(larger)))
    } else {
        to_float(scale * f64::from(larger))
    };
    let least = float_global(e, MINIMUM_RADIUS);
    let size = e.call(0x0040_4010, &args![size, least]).f32();
    if float_precision() {
        to_float(x87_mul(f64::from(size), double_global(e, HALF)))
    } else {
        (x87_step(f64::from(size)) * double_global(e, HALF)).single()
    }
}

// Superseded at 006d3ac0 by pathfind_array_entries::set_origin (kept for its callers).
/// Assigns `location` to the request's `Origin` (+0x0C).
pub fn fn_006d3ac0(e: &mut Engine, this: Ptr, location: Ptr) {
    let _: Ptr<PathingLocation> = typed_call!(
        FAMILY,
        0x006d_cce0,
        super::location::assign(
            e,
            Ptr::<PathingLocation>::new(this.addr() + 0xc),
            location.cast()
        )
    );
}

// Superseded at 006d3ae0 by pathfind_request_fields::set_actor_radius (kept for its callers).
/// Stores the request's `fActorRadius` (+0x68), a signalling NaN quieted as the x87 stack does.
pub fn fn_006d3ae0(e: &mut Engine, this: Ptr<PathingRequest>, radius: f32) {
    e.set(this, PathingRequest::radius, x87_quiet(radius));
}

// Superseded at 006d3b00 by pathfind_request_fields::set_target_radius (kept for its callers).
/// Stores the request's `fTargetRadius` (+0x74), a signalling NaN quieted as the x87 stack does.
pub fn fn_006d3b00(e: &mut Engine, this: Ptr<PathingRequest>, radius: f32) {
    // `fTargetRadius` (+0x74) is past the native `PathingRequest` layout's end (0x6c).
    e.mem.set_f32(this.addr() + 0x74, x87_quiet(radius));
}

// Superseded at 006d3b20 by pathfind_solvers_a::safe_straight_line_destruct (kept for its callers).
/// Destructor of a `PathingRequestSafeStraightLine` (Xbox PDB): runs the base destructor
/// `006dad70`.
pub fn fn_006d3b20(e: &mut Engine, this: Ptr<PathingRequest>) {
    e.call(REQUEST_BASE_DESTRUCT, &args![this]);
}

// Superseded at 006d3ff0 by pathfind_request_fields::copy_search_point (kept for its callers).
/// Copies the point the point search found (this + 0x20cc) to `out`.
pub fn fn_006d3ff0(e: &mut Engine, this: Ptr, out: Ptr) {
    copy_words(e, out.addr(), this.addr() + 0x20cc, 3);
}

// Superseded at 006d4020 by pathfind_array_entries::compare_path_points (kept for its callers).
/// Comparison function `pathfind_steps::nearby_points` gives `qsort` for its 0x20-byte candidates (cdecl, two
/// element pointers). A candidate is in the height band when its float at +0x1c is above -64.0
/// and below 180.0 (exclusive; NaN is outside). Candidates in the band come first (-1 when only
/// `first` is in it, 1 when only `second` is); otherwise the smaller float at +0x18 comes first.
pub fn fn_006d4020(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    // `FCOM m64`: the heights compare as doubles against the exe's doubles.
    let minimum = double_global(e, HEIGHT_BAND_MINIMUM);
    let maximum = double_global(e, HEIGHT_BAND_MAXIMUM);
    let first_height = f64::from(e.mem.f32(first.addr() + 0x1c));
    let second_height = f64::from(e.mem.f32(second.addr() + 0x1c));
    let first_in_band = first_height > minimum && first_height < maximum;
    let second_in_band = second_height > minimum && second_height < maximum;
    if first_in_band && !second_in_band {
        return -1;
    }
    if !first_in_band && second_in_band {
        return 1;
    }
    let first_distance = e.mem.f32(first.addr() + 0x18);
    let second_distance = e.mem.f32(second.addr() + 0x18);
    if second_distance > first_distance {
        -1
    } else if second_distance < first_distance {
        1
    } else {
        0
    }
}

// Superseded at 006d4550 by pathfind_solvers_a::path_point_construct (kept for its callers).
/// Constructor of the path point `pathfind_steps::nearby_points` builds its candidates on: runs `006a0480`,
/// returns `this`.
pub fn fn_006d4550(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x006a_0480, super::pov::vertex_new(e, this));
    this
}
