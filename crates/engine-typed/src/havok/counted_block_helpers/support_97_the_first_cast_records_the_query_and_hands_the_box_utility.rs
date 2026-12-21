use engine_core::prelude::*;

struct CastArguments {
    arg1: u32,
    arg2: u32,
    arg3: u32,
    arg4: u32,
    arg5: u32,
    arg6: u32,
    arg7: u32,
}

fn cast_setup(e: &mut Engine, this: u32, shift: u32, a: &CastArguments, frame: u32) {
    e.mem.set_u32(this + 0xc + shift, a.arg6);
    e.mem.set_u32(this + 8 + shift, a.arg3);
    e.mem.set_u32(this + 0x10 + shift, a.arg7);
    e.mem.set_u32(this + 0x14 + shift, a.arg1);
    e.mem.set_u32(this + 4 + shift, a.arg2);
    let node = e.mem.u32(a.arg1);
    let word = e.mem.u32(node + 0xc);
    e.mem.set_u32(this + 0x18 + shift, word);
    for offset in [0u32, 4, 8, 0xc, 0x10, 0x14] {
        let word = e.mem.u32(a.arg4 + offset);
        e.mem.set_u32(this + 0x20 + offset, word);
    }
    for (from, to) in [(0x20u32, 0x40u32), (0x30, 0x50), (0x40, 0x60)] {
        let vector = load_vec(e, a.arg4 + from);
        store_vec(e, this + to, vector);
    }
    e.mem.set_u32(this + 0x88, a.arg5);
    let radius = x87_quiet_bits(e.mem.u32(a.arg2 + 0x14));
    e.mem.set_u32(frame + 0x1c, radius);
    let transform = e.mem.u32(a.arg1 + 8);
    let translation = load_vec(e, transform + 0x30);
    let origin = load_vec(e, a.arg2);
    let difference = subps(origin, translation);
    store_vec(e, this + 0x70, difference);
    store_vec(e, frame + 0x20, difference);
    let squares = mulps(difference, difference);
    let y = shufps(squares, squares, 0x55);
    let z = shufps(squares, squares, 0xaa);
    let partial = addss(y, squares);
    let total = addss(z, partial);
    let length = sqrtss(total, total);
    e.mem.set_f32(frame + 0x18, length[0]);
    let stored = x87_quiet_bits(e.mem.u32(frame + 0x18));
    e.mem.set_u32(this + 0x84, stored);
    let radius_again = x87_quiet_bits(e.mem.u32(frame + 0x1c));
    e.mem.set_u32(this + 0x28, radius_again);
    let object = e.mem.u32(a.arg1);
    let shape_transform = e.mem.u32(a.arg1 + 8);
    let tolerance = x87_quiet_bits(e.mem.u32(a.arg2 + 0x14));
    e.vcall(
        object,
        0x1c,
        &args![shape_transform, f32::from_bits(tolerance), frame + 0x30],
    );
    let padding = [f32::from_bits(e.mem.u32(PADDING)), 0.0, 0.0, 0.0];
    let box_scale = load_vec(e, BOX_SCALE);
    let maximum = load_vec(e, frame + 0x40);
    let minimum = load_vec(e, frame + 0x30);
    let padding_all = shufps(padding, padding, 0);
    let scale = subps(box_scale, padding_all);
    let scaled_minimum = mulps(scale, minimum);
    let scaled_maximum = mulps(maximum, padding_all);
    let first_distance = x87_quiet_bits(e.mem.u32(a.arg2 + 0x10));
    e.mem.set_u32(this + 0x80, first_distance);
    let first = addps(scaled_minimum, scaled_maximum);
    store_vec(e, frame + 0x50, first);
    let moved = addps(first, load_vec(e, frame + 0x20));
    store_vec(e, frame + 0x60, moved);
    let extent = subps(maximum, minimum);
    let broadcast = shufps(padding, padding, 0);
    store_vec(e, frame + 0x70, mulps(broadcast, extent));
}

const BOX_SCALE: u32 = 0x010e_c7f0;

const PADDING: u32 = 0x0101_6248;

use crate::havok::geometry_support::wavelet_analysis::addps;

use crate::havok::geometry_support::corner_weights::addss;

use crate::havok::geometry_support::shared::load_vec_at as load_vec;

use crate::havok::geometry_support::shared::mulps;

use crate::havok::geometry_support::corner_weights::shufps;

use crate::havok::simple_contacts::hkpsimplecontactconstraintinfo_link::sqrtss;

use crate::havok::geometry_support::shared::store_vec_at as store_vec;

use crate::havok::geometry_support::corner_weights::subps;

// Typed from 00d984b0
#[allow(clippy::too_many_arguments)] // Preserve the upstream calling convention.
pub fn the_first_cast_records_the_query_and_hands_the_box(
    e: &mut Engine,
    this: Ptr,
    a0: u32,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
) -> u32 {
    let this = this.addr();
    let arguments = CastArguments {
        arg1: a1,
        arg2: a2,
        arg3: a3,
        arg4: a4,
        arg5: a5,
        arg6: a6,
        arg7: a7,
    };
    e.with_stack(0x80, |e, frame| {
        let frame = frame.addr();
        cast_setup(e, this, 0, &arguments, frame);
        let ray_float = x87_quiet_bits(e.mem.u32(a5));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00df_2750, crate::havok::display_construction_helpers::quantized_rays_havok::sweep(e,crate::word_as(frame + 0x17),crate::word_as(a0),crate::word_as(frame + 0x50),crate::word_as(this),crate::word_as(f32::from_bits(ray_float))); registers frame + 0x17,
                a0,
                frame + 0x50,
                this,
                f32::from_bits(ray_float))
        .u32()
    })
}

// Typed from 00d9a2a0
#[allow(clippy::too_many_arguments)] // Preserve the upstream calling convention.
pub fn the_second_cast_shifts_the_fields_and_ends_in(
    e: &mut Engine,
    this: Ptr,
    a0: u32,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
) -> u32 {
    let this = this.addr();
    let arguments = CastArguments {
        arg1: a1,
        arg2: a2,
        arg3: a3,
        arg4: a4,
        arg5: a5,
        arg6: a6,
        arg7: a7,
    };
    e.with_stack(0x80, |e, frame| {
        let frame = frame.addr();
        cast_setup(e, this, 4, &arguments, frame);
        let ray_float = x87_quiet_bits(e.mem.u32(a2 + 0x10));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_c2b0, crate::havok::animation_and_bounds::hkaabbtreequeryutils_movement::cast_padded_ray_narrow(e,crate::word_as(a0),crate::word_as(frame + 0x30),crate::word_as(frame + 0x50),crate::word_as(this + 4),crate::word_as(f32::from_bits(ray_float)),crate::word_as(0u32),crate::word_as(0u32)); registers a0,
                frame + 0x30,
                frame + 0x50,
                this + 4,
                f32::from_bits(ray_float),
                0u32,
                0u32)
        .u32()
    })
}
