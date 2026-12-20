//! `BSMain/bsmultiboundaabb.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! A `BSMultiBoundAABB` is a `BSMultiBoundShape` (0xC bytes: the `NiObject`
//! base and `kCullResult` at +8) followed by an axis-aligned box: the centre
//! (`Center`, +0xC) and the half extents (`HalfExtents`, +0x18), 0x24 bytes in
//! all; its vtable is at `0101e8e4`. Its virtual slots (Xbox PDB names, slot
//! numbers checked against the vtable) are `QType` 0x8c, `CheckBound` 0x94
//! (a `BSMultiBound`) and 0x98 (a bound sphere), `WithinFrustum` 0x9c,
//! `CompletelyWithinFrustum` 0xa0, `GetNiBound` 0xa4, `MakeDebugGeom` 0xa8,
//! `QPointWithin` 0xb4 and `SetCenter` 0xb8.
//!
//! Float comparisons follow the exe's flag tests: the `FCOMP`/`FUCOMPP` +
//! `TEST AH,mask` + `JP`/`JZ` sequences are transcribed per instruction, so
//! unordered (NaN) operands take the branch the exe takes. Values the exe
//! copies through `FLD`/`FSTP` are quieted (a signaling NaN becomes quiet).
//!
//! Functions with the compiler's C++ exception-unwinding frame (`FS:[0]`) or
//! its stack-cookie check (`00ec408c`) are marked `Translation incomplete`.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::types::NiPoint3;
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_sub, X87Ext};

/// Address of the `BSMultiBoundAABB` vtable.
pub(crate) const BS_MULTI_BOUND_AABB_VTABLE: u32 = 0x0101_e8e4;
/// Size of a `BSMultiBoundAABB`.
pub(crate) const BS_MULTI_BOUND_AABB_SIZE: u32 = 0x24;

/// The word `01202820`, the argument of the first viewer string.
const TYPE_NAME_WORD: u32 = 0x0120_2820;
/// The viewer-string labels: `"Center"` and `"Half Extents"`.
const CENTER_LABEL: u32 = 0x010c_1040;
const HALF_EXTENTS_LABEL: u32 = 0x010c_1030;

/// The double compared against (0.0, `01012060`) and the tolerance
/// (`01016408`, 0.01).
const ZERO: u32 = 0x0101_2060;
const TOLERANCE: u32 = 0x0101_6408;
/// The four colour words of the lines (`011a9be0`).
const LINE_COLOR: u32 = 0x011a_9be0;

/// Vtable slots (byte offsets).
const SLOT_TYPE: u32 = 0x8c;
const SLOT_CHECK_BOUND_SPHERE: u32 = 0x98;
const SLOT_GET_NI_BOUND: u32 = 0xa4;
const SLOT_SET_CENTER: u32 = 0xb8;

/// The edges of the debug box as pairs of vertex indices (12 edges).
const EDGE_VERTICES: [u16; 24] = [
    0, 1, 0, 2, 1, 3, 3, 2, 4, 5, 4, 6, 5, 7, 7, 6, 0, 4, 1, 5, 2, 6, 3, 7,
];
/// The triangles of the debug box as vertex indices (12 triangles).
const TRIANGLE_VERTICES: [u16; 36] = [
    2, 3, 1, 2, 1, 0, 5, 7, 6, 5, 6, 4, 7, 2, 6, 7, 3, 2, 4, 0, 5, 5, 0, 1, 6, 0, 4, 6, 2, 0, 3, 7,
    1, 7, 5, 1,
];

crate::image! {
    /// `BSMultiBoundAABB` (Xbox PDB), 0x24 bytes on PC.
    pub struct BSMultiBoundAABB / BSMultiBoundAABBImage: 0x24 {
0x0 reserved_0: [u8; 12],
0x0C Center: Inline<NiPoint3>,
0xc reserved_c: [u8; 12],
0x18 HalfExtents: Inline<NiPoint3>,
0x18 reserved_18: [u8; 12],
}
}

/// A float the exe copies through `FLD` and `FSTP`: a signaling NaN comes
/// out quiet.
fn quiet(value: f32) -> f32 {
    engine_core::x87::x87_quiet(value)
}

/// `|value|` as the exe computes it for a float: copy through the x87 stack,
/// `fabs` of the double (`00ec6cde`), store as a float.
fn absolute(e: &mut Engine, value: f32) -> f32 {
    let magnitude = crate::native::to_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6cde, crate::crt::math::fabs(e,quiet(value) as f64); registers quiet(value) as f64).f64());
    quiet(magnitude)
}

use super::obb::copy_words;

/// The point test of `QPointWithin` and `FastPointWithin`: the point minus the
/// box centre (`00439ef0`), and for each axis the magnitude minus the half
/// extent must not exceed the tolerance `01016408` (the comparison is
/// "greater", so an unordered value passes).
fn point_within(e: &mut Engine, this: Ptr<BSMultiBoundAABB>, point: Ptr) -> bool {
    let center = this.at(BSMultiBoundAABB::Center);
    let half = this.at(BSMultiBoundAABB::HalfExtents);
    e.with_stack(12, |e, offset| {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(point),
                crate::word_as(offset),
                crate::word_as(center)
            )
        );
        for axis in 0..3u32 {
            let value = e.mem.f32(offset.addr() + 4 * axis);
            let magnitude = absolute(e, value);
            let extent = e.mem.f32(half.addr() + 4 * axis);
            if x87_sub(f64::from(magnitude), x87_m32(extent.to_bits())) > e.global::<f64>(TOLERANCE)
            {
                return false;
            }
        }
        true
    })
}

// Typed from 00c37ec0
/// Initialize the shape base and switch to box dispatch.
pub fn bs_multi_bound_aabb_bs_multi_bound_aabb(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
) -> Ptr<BSMultiBoundAABB> {
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_f980,
        crate::multibound::shape::constructor(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), BS_MULTI_BOUND_AABB_VTABLE);
    this
}

/// Allocates a `BSMultiBoundAABB` and constructs it (null when the
/// allocation failed).
fn new_aabb(e: &mut Engine) -> Ptr<BSMultiBoundAABB> {
    let block = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(BS_MULTI_BOUND_AABB_SIZE))
    ))
    .ptr::<BSMultiBoundAABB>();
    if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x00c3_7ec0,
            bs_multi_bound_aabb_bs_multi_bound_aabb(e, block)
        )
    }
}

// Typed from 00c37ee0
// Translation incomplete: 00c37ee0 - C++ exception unwinding frame (FS:[0]) is not translated.
/// Allocate a box and copy this instance into it on success.
pub fn bs_multi_bound_aabb_create_clone(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    clone_process: u32,
) -> Ptr<BSMultiBoundAABB> {
    let clone = new_aabb(e);
    typed_call!(
        FAMILY,
        0x00c3_7f70,
        bs_multi_bound_aabb_copy_members(e, this, clone, clone_process)
    );
    clone
}

// Typed from 00c37f70
/// Copy common shape data before applying the box center and dimensions.
pub fn bs_multi_bound_aabb_copy_members(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    target: Ptr<BSMultiBoundAABB>,
    clone_process: u32,
) {
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_f9b0,
        crate::multibound::shape::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(target),
            crate::word_as(clone_process)
        )
    );
    let center = this.at(BSMultiBoundAABB::Center);
    e.vcall(target.addr(), SLOT_SET_CENTER, &args![center]);
    let half = this.at(BSMultiBoundAABB::HalfExtents);
    let target_half = target.at(BSMultiBoundAABB::HalfExtents);
    copy_words(e, half.addr(), target_half.addr(), 3);
}

// Typed from 00c37fc0
/// Read center and half extents after the shape payload.
pub fn bs_multi_bound_aabb_load_binary(e: &mut Engine, this: Ptr<BSMultiBoundAABB>, stream: Ptr) {
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_f9f0,
        crate::multibound::shape::load_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    let center = this.at(BSMultiBoundAABB::Center);
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(e, crate::word_as(center), crate::word_as(stream))
    );
    let half = this.at(BSMultiBoundAABB::HalfExtents);
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(e, crate::word_as(half), crate::word_as(stream))
    );
}

// Typed from 00c38050
/// Serialize the base shape followed by both box vectors.
pub fn bs_multi_bound_aabb_save_binary(e: &mut Engine, this: Ptr<BSMultiBoundAABB>, stream: Ptr) {
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_fa60,
        crate::multibound::shape::save_binary_forward(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let center = this.at(BSMultiBoundAABB::Center);
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(e, crate::word_as(center), crate::word_as(stream))
    );
    let half = this.at(BSMultiBoundAABB::HalfExtents);
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(e, crate::word_as(half), crate::word_as(stream))
    );
}

/// Whether the three floats at `a` and `b` are all equal (`FUCOMPP`: a NaN
/// is never equal).
fn points_equal(e: &Engine, a: u32, b: u32) -> bool {
    (0..3).all(|axis| e.mem.f32(a + 4 * axis) == e.mem.f32(b + 4 * axis))
}

// Typed from 00c38090
/// Require matching shape data, center and half extents.
pub fn bs_multi_bound_aabb_is_equal(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    other: Ptr<BSMultiBoundAABB>,
) -> bool {
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_fa80,
        crate::multibound::shape::is_equal(e, crate::word_as(this), crate::word_as(other))
    ))
    .bool()
    {
        return false;
    }
    let center = points_equal(
        e,
        other.at(BSMultiBoundAABB::Center).addr(),
        this.at(BSMultiBoundAABB::Center).addr(),
    );
    let half = points_equal(
        e,
        other.at(BSMultiBoundAABB::HalfExtents).addr(),
        this.at(BSMultiBoundAABB::HalfExtents).addr(),
    );
    center && half
}

// Typed from 00c381a0
// Translation incomplete: 00c381a0 - C++ exception unwinding frame (FS:[0]) is not translated.
/// Allocate a default axis-aligned box.
pub fn fn_00c381a0(e: &mut Engine) -> Ptr<BSMultiBoundAABB> {
    new_aabb(e)
}

// Typed from 00c38220
/// Append box geometry to the base viewer description.
pub fn bs_multi_bound_aabb_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    strings: Ptr,
) {
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_fab0,
        crate::multibound::shape::get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let type_name = e.mem.u32(TYPE_NAME_WORD);
    let first = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e,crate::word_as(type_name)); registers type_name).u32();
    add_viewer_string(e, strings, first);
    let center = this.at(BSMultiBoundAABB::Center);
    let second = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9af0, crate::nimain::point3::get_viewer_string(e,crate::word_as(center),crate::word_as(CENTER_LABEL)); registers center, CENTER_LABEL)
        .u32();
    add_viewer_string(e, strings, second);
    let half = this.at(BSMultiBoundAABB::HalfExtents);
    let third = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9af0, crate::nimain::point3::get_viewer_string(e,crate::word_as(half),crate::word_as(HALF_EXTENTS_LABEL)); registers half, HALF_EXTENTS_LABEL)
        .u32();
    add_viewer_string(e, strings, third);
}

use super::obb::add_viewer_string;

// Typed from 00c382a0
/// Report box type 1.
pub fn bs_multi_bound_aabb_q_type(_e: &mut Engine, _this: Ptr<BSMultiBoundAABB>) -> bool {
    true
}

// Typed from 00c382b0
/// Classify a bounding sphere against the axis-aligned box.
pub fn bs_multi_bound_aabb_check_bound(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    sphere: Ptr,
) -> u32 {
    // The sphere is copied before the first call. Each axis reads the
    // box center before fabs and its half extent after fabs.
    let points = [0, 4, 8].map(|offset| e.mem.u32(sphere.addr() + offset));
    let radius = x87_load32(e.mem.u32(sphere.addr() + 0xc));
    let mut inside = true;
    let mut overlapping = true;
    for (offset, point) in [0, 4, 8].into_iter().zip(points) {
        if !inside && !overlapping {
            break;
        }
        let center = x87_load32(e.mem.u32(this.addr() + 0xc + offset));
        let difference = x87_sub(x87_m32(point), center);
        let distance = f64::from(absolute(
            e,
            f32::from_bits(X87Ext::load64(difference).store32()),
        ));
        let extent = this.addr() + 0x18 + offset;
        if inside {
            let half = x87_load32(e.mem.u32(extent));
            inside = x87_sub(distance, x87_sub(half, radius)) <= e.global::<f64>(ZERO);
        }
        let half = x87_load32(e.mem.u32(extent));
        overlapping &= x87_sub(distance, x87_add(half, radius)) <= e.global::<f64>(ZERO);
    }
    if inside {
        2
    } else {
        overlapping as u32
    }
}

// Typed from 00c384f0
/// Test another multibound against this box.
pub fn bs_multi_bound_aabb_check_bound_ov2(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    other: Ptr,
) -> u32 {
    let shape = e.mem.u32(other.addr() + 0xc);
    match e.vcall(shape, SLOT_TYPE, &args![]).u32() {
        1 => {
            let center = this.at(BSMultiBoundAABB::Center);
            let half = this.at(BSMultiBoundAABB::HalfExtents);
            e.with_stack(12, |e, offset| {
                engine_core::typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        crate::word_as(center),
                        crate::word_as(offset),
                        crate::word_as(shape + 0xc)
                    )
                );
                let mut excess = [0f32; 3];
                for axis in 0..3u32 {
                    let value = e.mem.f32(offset.addr() + 4 * axis);
                    let magnitude = absolute(e, value);
                    let other_half = e.mem.f32(shape + 0x18 + 4 * axis);
                    let own_half = e.mem.f32(half.addr() + 4 * axis);
                    let total = x87_add(f64::from(magnitude), x87_m32(other_half.to_bits()));
                    let delta = x87_sub(total, x87_m32(own_half.to_bits()));
                    excess[axis as usize] = f32::from_bits(X87Ext::load64(delta).store32());
                }
                if excess
                    .iter()
                    .any(|value| f64::from(*value) > e.global::<f64>(ZERO))
                {
                    0
                } else {
                    2
                }
            })
        }
        2 => {
            let center = e.mem.f32(shape + 0xc);
            let center_y = e.mem.f32(shape + 0x10);
            let center_z = e.mem.f32(shape + 0x14);
            if !typed_call!(
                FAMILY,
                0x00c3_9560,
                bs_multi_bound_aabb_fast_point_within(e, this, center, center_y, center_z)
            ) {
                return 0;
            }
            e.with_stack(96, |e, vertices| {
                engine_core::typed_call!(
                    crate::multibound::FAMILY,
                    0x00c3_7a00,
                    crate::multibound::obb::get_vertices(
                        e,
                        crate::word_as(shape),
                        crate::word_as(vertices)
                    )
                );
                for vertex in 0..8u32 {
                    let at = vertices.addr() + 12 * vertex;
                    let (x, y, z) = (e.mem.f32(at), e.mem.f32(at + 4), e.mem.f32(at + 8));
                    if !typed_call!(
                        FAMILY,
                        0x00c3_9560,
                        bs_multi_bound_aabb_fast_point_within(e, this, x, y, z)
                    ) {
                        return 0;
                    }
                }
                2
            })
        }
        3 => e.with_stack(16, |e, sphere| {
            e.vcall(shape, SLOT_GET_NI_BOUND, &args![sphere]);
            e.vcall(this.addr(), SLOT_CHECK_BOUND_SPHERE, &args![sphere])
                .u32()
        }),
        _ => 0,
    }
}

// Typed from 00c38920
/// Reject any box corner outside a tested frustum plane.
pub fn bs_multi_bound_aabb_completely_within_frustum(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    frustum: Ptr,
) -> bool {
    e.with_stack(96, |e, vertices| {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00c3_9270,
            crate::dispatch::math::box_corners(e, crate::word_as(this), crate::word_as(vertices))
        );
        for plane in 0..6u32 {
            if (1u32 << plane) & e.mem.u32(frustum.addr() + 0x60) == 0 {
                continue;
            }
            for vertex in 0..8u32 {
                let side = typed_call!(
                    leaf::FAMILY,
                    0x0049_da80,
                    leaf::plane_side(
                        e,
                        frustum.byte_add(plane << 4),
                        vertices.byte_add(12 * vertex)
                    )
                );
                if side == 2 {
                    return false;
                }
            }
        }
        true
    })
}

// Typed from 00c389e0
/// Use the half diagonal as the enclosing sphere's radius.
pub fn bs_multi_bound_aabb_get_ni_bound(e: &mut Engine, this: Ptr<BSMultiBoundAABB>, out: Ptr) {
    let half = this.at(BSMultiBoundAABB::HalfExtents);
    let radius = f32::from_bits(X87Ext::load64(engine_core::typed_call!(crate::pathing::FAMILY, 0x0045_7990, crate::pathing::point::length(e,crate::word_as(half)); registers half).f64()).store32());
    let center = this.at(BSMultiBoundAABB::Center);
    copy_words(e, center.addr(), out.addr(), 3);
    e.mem.set_f32(out.addr() + 0xc, quiet(radius));
}

// Typed from 00c38a20
/// Check all three coordinates against the expanded box limits.
pub fn bs_multi_bound_aabb_q_point_within(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    point: Ptr,
) -> bool {
    point_within(e, this, point)
}

// Typed from 00c38b00
// Translation incomplete: 00c38b00 - the stack-cookie check (00ec408c) at the end is not translated.
/// Build debug geometry from the eight box corners.
#[allow(clippy::too_many_arguments)]
pub fn bs_multi_bound_aabb_make_debug_geom(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    lines: Ptr,
    triangles: Ptr,
    color_0: u32,
    color_1: u32,
    color_2: u32,
    color_3: u32,
) {
    let center = this.at(BSMultiBoundAABB::Center);
    // Five point temporaries sit below the eight vertices. Two belong to
    // the edge loop and three to the triangle loop.
    e.with_stack(0x44 + 96, |e, frame| {
        let vertices = frame.byte_add(0x44);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00c3_9270, crate::dispatch::math::box_corners(e,crate::word_as(this),crate::word_as(vertices)));
        let line_color = [
            e.mem.u32(LINE_COLOR),
            e.mem.u32(LINE_COLOR + 4),
            e.mem.u32(LINE_COLOR + 8),
            e.mem.u32(LINE_COLOR + 12),
        ];
        let triangle_color = [color_0, color_1, color_2, color_3];
        let line_data = e.mem.u32(lines.addr() + 0xb8);
        let positions = e.mem.u32(line_data + 0x20);
        let colors = e.mem.u32(line_data + 0x28);
        let flags = e.mem.u32(line_data + 0x40);
        copy_words(e, center.addr(), lines.addr() + 0x58, 3);
        for edge in 0..12u32 {
            for end in 0..2u32 {
                let offset = frame.byte_add(0x30 - end * 12);
                let vertex = EDGE_VERTICES[(edge * 2 + end) as usize] as u32;
                let relative = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e,crate::word_as(vertices.byte_add(12 * vertex)),crate::word_as(offset),crate::word_as(center)); registers vertices.byte_add(12 * vertex), offset, center)
                    .u32();
                let slot = edge * 2 + end;
                copy_words(e, relative, positions + 12 * slot, 3);
                for (word, value) in line_color.iter().enumerate() {
                    e.mem.set_u32(
                        colors + 16 * slot + 4 * u32::try_from(word).expect("four channels"),
                        *value,
                    );
                }
            }
            e.mem.set_u8(flags + edge * 2, 1);
            e.mem.set_u8(flags + edge * 2 + 1, 0);
        }
        let triangle_data = e.mem.u32(triangles.addr() + 0xb8);
        let positions = e.mem.u32(triangle_data + 0x20);
        let colors = e.mem.u32(triangle_data + 0x28);
        let list = engine_core::typed_call!(crate::scene::FAMILY, 0x00a7_b850, crate::scene::helpers::tri_list(e,crate::word_as(triangle_data)); registers triangle_data).u32();
        copy_words(e, center.addr(), triangles.addr() + 0x58, 3);
        for triangle in 0..12u32 {
            for corner in 0..3u32 {
                let slot = triangle * 3 + corner;
                let offset = frame.byte_add(0x18 - corner * 12);
                let vertex = TRIANGLE_VERTICES[slot as usize] as u32;
                let relative = engine_core::typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e,crate::word_as(vertices.byte_add(12 * vertex)),crate::word_as(offset),crate::word_as(center)); registers vertices.byte_add(12 * vertex), offset, center)
                    .u32();
                copy_words(e, relative, positions + 12 * slot, 3);
                for (word, value) in triangle_color.iter().enumerate() {
                    e.mem.set_u32(
                        colors + 16 * slot + 4 * u32::try_from(word).expect("four channels"),
                        *value,
                    );
                }
            }
            for slot in triangle * 3..triangle * 3 + 3 {
                e.mem
                    .set_u16(list + 2 * slot, u16::try_from(slot).expect("36 indices"));
            }
        }
    });
}

// Typed from 00c39560
/// Pass three coordinate values to the box containment test.
pub fn bs_multi_bound_aabb_fast_point_within(
    e: &mut Engine,
    this: Ptr<BSMultiBoundAABB>,
    x: f32,
    y: f32,
    z: f32,
) -> bool {
    e.with_stack(12, |e, point| {
        e.mem.set_f32(point.addr(), x);
        e.mem.set_f32(point.addr() + 4, y);
        e.mem.set_f32(point.addr() + 8, z);
        point_within(e, this, point)
    })
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c3_7ec0,
            bs_multi_bound_aabb_bs_multi_bound_aabb(Ptr<BSMultiBoundAABB>) -> Ptr<BSMultiBoundAABB>
        ),
        entry!(
            0x00c3_7ee0,
            bs_multi_bound_aabb_create_clone(Ptr<BSMultiBoundAABB>, u32) -> Ptr<BSMultiBoundAABB>
        ),
        entry!(
            0x00c3_7f70,
            bs_multi_bound_aabb_copy_members(Ptr<BSMultiBoundAABB>, Ptr<BSMultiBoundAABB>, u32)
        ),
        entry!(
            0x00c3_7fc0,
            bs_multi_bound_aabb_load_binary(Ptr<BSMultiBoundAABB>, Ptr)
        ),
        entry!(
            0x00c3_8050,
            bs_multi_bound_aabb_save_binary(Ptr<BSMultiBoundAABB>, Ptr)
        ),
        entry!(
            0x00c3_8090,
            bs_multi_bound_aabb_is_equal(Ptr<BSMultiBoundAABB>, Ptr<BSMultiBoundAABB>) -> bool
        ),
        entry!(0x00c3_81a0, fn_00c381a0()-> Ptr<BSMultiBoundAABB>),
        entry!(
            0x00c3_8220,
            bs_multi_bound_aabb_get_viewer_strings(Ptr<BSMultiBoundAABB>, Ptr)
        ),
        entry!(
            0x00c3_82a0,
            bs_multi_bound_aabb_q_type(Ptr<BSMultiBoundAABB>) -> bool
        ),
        entry!(
            0x00c3_82b0,
            bs_multi_bound_aabb_check_bound(Ptr<BSMultiBoundAABB>, Ptr) -> u32
        ),
        entry!(
            0x00c3_84f0,
            bs_multi_bound_aabb_check_bound_ov2(Ptr<BSMultiBoundAABB>, Ptr) -> u32
        ),
        entry!(
            0x00c3_8920,
            bs_multi_bound_aabb_completely_within_frustum(Ptr<BSMultiBoundAABB>, Ptr) -> bool
        ),
        entry!(
            0x00c3_89e0,
            bs_multi_bound_aabb_get_ni_bound(Ptr<BSMultiBoundAABB>, Ptr)
        ),
        entry!(
            0x00c3_8a20,
            bs_multi_bound_aabb_q_point_within(Ptr<BSMultiBoundAABB>, Ptr) -> bool
        ),
        entry!(
            0x00c3_8b00,
            bs_multi_bound_aabb_make_debug_geom(
                Ptr<BSMultiBoundAABB>,
                Ptr,
                Ptr,
                u32,
                u32,
                u32,
                u32,
            )
        ),
        entry!(
            0x00c3_9560,
            bs_multi_bound_aabb_fast_point_within(Ptr<BSMultiBoundAABB>, f32, f32, f32) -> bool
        ),
    ]
}
