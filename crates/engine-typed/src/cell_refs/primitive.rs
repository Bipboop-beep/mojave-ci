use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

const FLOAT_HALF: u32 = 0x0101_6248;
const DOUBLE_HALF: u32 = 0x0101_1588;

// Typed from 004a4f80
/// Unnamed in the engine map (`cdecl`, two words: the address of a two-float
/// size and a word): a `BGSPrimitivePlane` (0x34 bytes, `00401000`, built by
/// `004a5280`; a failed allocation is used as it is) gets the word through
/// its vtable slot `+8`, half of each size coordinate at `+0x18` and `+0x20`
/// (times the double 0.5), 1.0 at `+0x1c` and the type 3 at `+4`. Answers it.
pub fn fn_004a4f80(e: &mut Engine, size: Ptr, word: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x34u32))
    )
    .into_ret()
    .u32();
    let plane = if block != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_5280,
            crate::cell_refs::operations::bgsprimitive_construct(
                e,
                crate::word_as(Ptr::<()>::new(block))
            )
        )
        .addr()
    } else {
        0
    };
    e.vcall(plane, 8, &args![word]);
    let half = x87_load64(e.mem.u64(DOUBLE_HALF));
    let x = x87_store32(x87_mul(x87_load32(e.mem.u32(size.addr())), half));
    e.mem.set_u32(plane.wrapping_add(0x18), x);
    e.mem.set_u32(plane.wrapping_add(0x1c), x87_store32(1.0));
    let y = x87_store32(x87_mul(x87_load32(e.mem.u32(size.addr() + 4)), half));
    e.mem.set_u32(plane.wrapping_add(0x20), y);
    e.mem.set_u32(plane.wrapping_add(4), 3);
    plane
}

// Typed from 004a5040
/// Unnamed in the engine map (`cdecl`, two words: the address of a
/// three-float size and a word): a `BGSPrimitiveBox` (0x4c bytes, built by
/// `004a6370`; a failed allocation is used as it is) gets the word (slot
/// `+8`) and half the size (`0045bb20` with 0.5, through slot `+0xc`), and the
/// type 1 at `+4`. Answers it.
pub fn fn_004a5040(e: &mut Engine, size: Ptr, word: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x4cu32))
    )
    .into_ret()
    .u32();
    let shape = if block != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_6370,
            crate::cell_refs::operations::bgsprimitive_construct_3(
                e,
                crate::word_as(Ptr::<()>::new(block))
            )
        )
        .addr()
    } else {
        0
    };
    e.vcall(shape, 8, &args![word]);
    e.with_stack(0xc, |e, half| {
        let factor = x87_quiet_bits(e.mem.u32(FLOAT_HALF));
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(size),
                crate::word_as(half),
                crate::word_as(factor)
            )
        );
        e.vcall(shape, 0xc, &args![half]);
    });
    e.mem.set_u32(shape.wrapping_add(4), 1);
    shape
}
const BOUND_CONSTRUCT_006240D0: u32 = 0x0062_40d0;
/// The 0x70 unit-sphere vertices (three `double`s each, 0x18 bytes apart,
/// from `01187ac8`).
const SPHERE_POINTS: u32 = 0x0118_7ac8;
/// The vertex count and strip length of the sphere (0x70) and its triangle
/// count (0x6E).
const SPHERE_VERTICES: u32 = 0x70;

/// `FLD dword` then `FSTP dword` of a float word (a signalling NaN comes out
/// quiet).
fn reloaded(bits: u32) -> u32 {
    x87_quiet_bits(bits)
}

// Typed from 004a5100
/// Makes a sphere (cdecl: a radius `float`, a word): a `BGSPrimitiveSphere`
/// (0x34 bytes from `00401000`, built by `fn_004a7150`; a failed allocation
/// is used as it is) gets the word through its vtable slot 8, the radius
/// (`SetRadius`, the float through `FLD`/`FSTP`) and the type 2 at +4.
pub fn fn_004a5100(e: &mut Engine, radius: f32, word: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x34u32))
    )
    .into_ret()
    .u32();
    let sphere = if block == 0 {
        0
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_7150,
            crate::cell_refs::operations::bgsprimitive_construct_4(
                e,
                crate::word_as(Ptr::<()>::new(block))
            )
        )
        .addr()
    };
    e.vcall(sphere, 8, &args![word]);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_78e0,
        crate::cell_refs::primitive::bgs_primitive_sphere_set_radius(
            e,
            crate::word_as(Ptr::<()>::new(sphere)),
            crate::word_as(f32::from_bits(reloaded(radius.to_bits())))
        )
    );
    e.mem.set_u32(sphere.wrapping_add(4), 2);
    sphere
}

// Typed from 004a78e0
/// `BGSPrimitiveSphere::SetRadius` (Xbox PDB; `RET 4`): the radius becomes
/// its magnitude (`00408840`, stored as a `float`). With a geometry at
/// +0x24 each of its 0x70 vertices is the unit-sphere point at `01187ac8`
/// (`double`s stored as `float`s) scaled by the radius (`00439180`), the
/// data marked changed (1). The radius goes to +0x20, +0x1C and +0x18. A
/// zero point is made (`0043d410`); with a node at +0x2C a bound of a zero
/// centre (`00416870`) and the radius goes to the geometry
/// (`fn_004a5200`), the zero point to the node (`00a59c60`), the geometry's
/// properties are updated and the node's slot 0xBC runs.
pub fn bgs_primitive_sphere_set_radius(e: &mut Engine, this: Ptr, radius: f32) {
    let t = this.addr();
    let magnitude = typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(reloaded(radius.to_bits())))
    )
    .into_ret()
    .f64();
    let radius = x87_store32(magnitude);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24)) != 0 {
        let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24));
        let data = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_95f0,
            crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                e,
                crate::word_as(geometry)
            )
        )
        .addr();
        let vertices = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, data));
        for index in 0..SPHERE_VERTICES {
            let vertex = vertices.wrapping_add(index * 0xc);
            for c in 0..3u32 {
                let unit = e.mem.u64(SPHERE_POINTS + index * 0x18 + 8 * c);
                let value = reloaded(x87_store32(x87_load64(unit)));
                e.mem.set_u32(vertex.wrapping_add(4 * c), value);
            }
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9180,
                crate::pathing::point::scale_by(
                    e,
                    crate::word_as(vertex),
                    crate::word_as(reloaded(radius))
                )
            );
        }
        typed_call!(
            crate::particles::FAMILY,
            0x00a6_7090,
            crate::particles::data::mark_as_changed(e, crate::word_as(data), crate::word_as(1u32))
        );
    }
    for field in [0x20u32, 0x1c, 0x18] {
        e.mem.set_u32(t + field, reloaded(radius));
    }
    e.with_stack(0x30, |e, frame| {
        // The frame: the zero point (+0), the bound (+0x10), the centre
        // (+0x20).
        let point = frame.addr();
        let bound = point + 0x10;
        let center = point + 0x20;
        let zero = x87_store32(0.0);
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(point),
                crate::word_as(zero),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x2c)) == 0 {
            return;
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_40d0,
            crate::havok::collision_listener::construct_record(e, crate::word_as(bound))
        );
        let made = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, center, zero, zero, zero)
        );
        typed_call!(
            crate::culling::FAMILY,
            0x004a_51d0,
            crate::culling::update::set_center_and_radius(
                e,
                crate::word_as(Ptr::<()>::new(bound)),
                crate::word_as(Ptr::<()>::new(made)),
                crate::word_as(f32::from_bits(reloaded(radius)))
            )
        );
        let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_5200,
            crate::cell_refs::operations::bgsprimitive_query_offset(
                e,
                crate::word_as(Ptr::<()>::new(geometry)),
                crate::word_as(Ptr::<()>::new(bound))
            )
        );
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x2c));
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(point))
        );
        let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x24));
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(geometry))
        );
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x2c));
        e.vcall(node, 0xbc, &[]);
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004a_4f80, fn_004a4f80(Ptr, u32) -> u32),
        entry!(0x004a_5040, fn_004a5040(Ptr, u32) -> u32),
        entry!(0x004a_5100, fn_004a5100(f32, u32) -> u32),
        entry!(0x004a_78e0, bgs_primitive_sphere_set_radius(Ptr, f32)),
    ]
}
