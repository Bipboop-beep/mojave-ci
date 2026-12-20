//! `BSMain/bsmultiboundcapsule.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00526ac0
/// Load the float at offset 0x24 into the x87 result.
pub fn fn_00526ac0(e: &mut Engine, this: Ptr) -> f64 {
    x87_load32(e.mem.u32(this.addr() + RADIUS))
}

// Typed from 00c60ec0
/// Forward the capsule stream operation to the shared shape routine.
pub fn fn_00c60ec0(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_fa10,
        crate::multibound::shape::link_object_forward(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00c61270
/// Return the fixed capsule type descriptor at 0x01204398.
pub fn fn_00c61270(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_4398
}

// ---- Batch n067 ---------------------------------------------------------------------------
//
// A `BSMultiBoundCapsule` is a `BSMultiBoundShape` (0xC bytes) followed by `PointA` (Xbox
// PDB, +0xC), `PointB` (+0x18) and `Radius` (+0x24): 0x28 bytes, vtable `010c34ac`. Floats
// the exe copies with `FLD`/`FSTP` are quieted; comparisons follow its `FUCOMPP` tests (a
// NaN is never equal).

/// `PointA`, `PointB` and `Radius` (Xbox PDB, PC offsets), the object's size and vtable.
const POINT_A: u32 = 0x0c;
const POINT_B: u32 = 0x18;
const RADIUS: u32 = 0x24;
const CAPSULE_SIZE: u32 = 0x28;
const CAPSULE_VTABLE: u32 = 0x010c_34ac;
const TYPE_NAME_WORD: u32 = 0x0120_4398;
/// The labels `"PointA"` (`010c3570`), `"PointB"` (`010c3568`) and `"Radius"` (`01015a9c`).
const POINT_A_LABEL: u32 = 0x010c_3570;
const POINT_B_LABEL: u32 = 0x010c_3568;
const RADIUS_LABEL: u32 = 0x0101_5a9c;

use super::obb::copy_words;

use crate::scene::bsbound::add_bound_string;

/// Whether the points at `a` and `b` are equal component by component (`FUCOMPP` with
/// `a`'s float loaded first; stops at the first difference).
fn points_equal(e: &Engine, a: u32, b: u32) -> bool {
    (0..3).all(|axis| x87_load32(e.mem.u32(a + 4 * axis)) == x87_load32(e.mem.u32(b + 4 * axis)))
}

// Typed from 00c60d50
/// Install capsule dispatch after constructing the shape base.
pub fn bs_multi_bound_capsule_bs_multi_bound_capsule(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_f980,
        crate::multibound::shape::constructor(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), CAPSULE_VTABLE);
    this
}

/// `operator new(0x28)` and the constructor when the block is not null.
fn new_capsule(e: &mut Engine) -> Ptr {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(CAPSULE_SIZE)); registers CAPSULE_SIZE).u32();
    if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x00c6_0d50,
            bs_multi_bound_capsule_bs_multi_bound_capsule(e, Ptr::new(block))
        )
    }
}

// Typed from 00c60d70
// Translation incomplete: 00c60d70 - the C++ exception frame (FS:[0] chain, unwind state 0) is not translated.
/// Allocate a 40-byte capsule and populate the clone.
pub fn bs_multi_bound_capsule_create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = new_capsule(e);
    typed_call!(
        FAMILY,
        0x00c6_0e00,
        bs_multi_bound_capsule_copy_members(e, this, clone, cloning)
    );
    clone
}

// Typed from 00c60e00
/// Copy the endpoints as words and the radius through x87.
pub fn bs_multi_bound_capsule_copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_f9b0,
        crate::multibound::shape::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(cloning)
        )
    );
    copy_words(e, this.addr() + POINT_A, clone.addr() + POINT_A, 3);
    copy_words(e, this.addr() + POINT_B, clone.addr() + POINT_B, 3);
    let radius = x87_quiet_bits(e.mem.u32(this.addr() + RADIUS));
    e.mem.set_u32(clone.addr() + RADIUS, radius);
}

// Typed from 00c60e70
/// Read both capsule endpoints and radius after the base fields.
pub fn bs_multi_bound_capsule_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_f9f0,
        crate::multibound::shape::load_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(
            e,
            crate::word_as(this.addr() + POINT_A),
            crate::word_as(stream)
        )
    );
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(
            e,
            crate::word_as(this.addr() + POINT_B),
            crate::word_as(stream)
        )
    );
    engine_core::typed_call!(
        crate::anim_keys::FAMILY,
        0x00a2_6df0,
        crate::anim_keys::key_ops::stream_read_u32(
            e,
            crate::word_as(stream),
            crate::word_as(this.addr() + RADIUS)
        )
    );
}

// Typed from 00c60ee0
/// Normalize the shape registration result to a boolean.
pub fn fn_00c60ee0(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_fa30,
        crate::multibound::shape::register_streamables(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    ))
    .bool()
}

// Typed from 00c60f10
/// Write both endpoints and the radius after the shape record.
pub fn bs_multi_bound_capsule_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_fa60,
        crate::multibound::shape::save_binary_forward(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(
            e,
            crate::word_as(this.addr() + POINT_A),
            crate::word_as(stream)
        )
    );
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(
            e,
            crate::word_as(this.addr() + POINT_B),
            crate::word_as(stream)
        )
    );
    engine_core::typed_call!(crate::anim_keys::FAMILY, 0x00a3_da50, crate::anim_keys::key_ops::stream_write_u32(e, crate::word_as(stream), crate::word_as(this.addr() + RADIUS)); registers stream, this.addr() + RADIUS);
}

// Typed from 00c60f60
/// Compare the base shape, both endpoints and the capsule radius.
pub fn bs_multi_bound_capsule_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_fa80,
        crate::multibound::shape::is_equal(e, crate::word_as(this), crate::word_as(other))
    ))
    .bool()
    {
        return false;
    }
    let first = points_equal(e, this.addr() + POINT_A, other.addr() + POINT_A);
    let second = points_equal(e, this.addr() + POINT_B, other.addr() + POINT_B);
    let radius = x87_load32(x87_quiet_bits(e.mem.u32(this.addr() + RADIUS)))
        == x87_load32(e.mem.u32(other.addr() + RADIUS));
    first & second & radius
}

// Typed from 00c610a0
// Translation incomplete: 00c610a0 - the C++ exception frame (FS:[0] chain, unwind state 0) is not translated.
/// Create a default capsule for stream loading.
pub fn fn_00c610a0(e: &mut Engine) -> Ptr {
    new_capsule(e)
}

// Typed from 00c61120
/// Extend the shape description with capsule geometry.
pub fn bs_multi_bound_capsule_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x00c4_fab0,
        crate::multibound::shape::get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    e.with_stack(16, |e, frame| {
        let type_name = e.mem.u32(TYPE_NAME_WORD);
        let string = typed_call!(
            crate::nimain::FAMILY, 0x00a7_d330,
            crate::nimain::viewer_strings::class_name(e, crate::word_as(type_name)); registers type_name
        ).u32();
        add_bound_string(e, strings, frame.addr() + 12, string);
        for (off, label, slot) in [(POINT_A, POINT_A_LABEL, 8), (POINT_B, POINT_B_LABEL, 4)] {
            let point = this.addr() + off;
            let string = typed_call!(
                crate::nimain::FAMILY, 0x00a5_9af0,
                crate::nimain::point3::get_viewer_string(e, crate::word_as(point), crate::word_as(label)); registers point, label
            ).u32();
            add_bound_string(e, strings, frame.addr() + slot, string);
        }
        let radius = x87_quiet_bits(e.mem.u32(this.addr() + RADIUS));
        let string = typed_call!(
            crate::nimain::FAMILY, 0x00a7_d550,
            crate::nimain::viewer_strings::f32_value(e, crate::word_as(RADIUS_LABEL), crate::word_as(radius)); registers RADIUS_LABEL, radius
        ).u32();
        add_bound_string(e, strings, frame.addr(), string);
    });
}

// Typed from 00c611d0
/// `BSMultiBoundCapsule::QType` (Xbox PDB): returns 4.
pub fn bs_multi_bound_capsule_q_type(_e: &mut Engine, _this: Ptr) -> u32 {
    4
}

// Typed from 00c611e0
/// Return zero for every capsule versus sphere query.
pub fn bs_multi_bound_capsule_check_bound(_e: &mut Engine, _this: Ptr, _sphere: Ptr) -> u32 {
    0
}

// Typed from 00c611f0
/// Query the other shape's type but always return zero.
pub fn bs_multi_bound_capsule_check_bound_ov2(e: &mut Engine, _this: Ptr, other: Ptr) -> u32 {
    let shape = e.mem.u32(other.addr() + 0xc);
    e.vcall(shape, 0x8c, &[]);
    0
}

// Typed from 00c61230
/// Reject the capsule frustum test without inspecting its planes.
pub fn bs_multi_bound_capsule_within_frustum(_e: &mut Engine, _this: Ptr, _frustum: Ptr) -> bool {
    false
}

// Typed from 00c61240
/// Return false for the alternate capsule frustum query.
pub fn bs_multi_bound_capsule_completely_within_frustum(
    _e: &mut Engine,
    _this: Ptr,
    _frustum: Ptr,
) -> bool {
    false
}

// Typed from 00c61250
/// Leave the caller's bounding volume untouched.
pub fn bs_multi_bound_capsule_get_ni_bound(_e: &mut Engine, _this: Ptr, _out: Ptr) {}

// Typed from 00c61260
/// Skip capsule debug drawing for all color inputs.
#[allow(clippy::too_many_arguments)]
pub fn bs_multi_bound_capsule_make_debug_geom(
    _e: &mut Engine,
    _this: Ptr,
    _lines: Ptr,
    _triangles: Ptr,
    _color_0: u32,
    _color_1: u32,
    _color_2: u32,
    _color_3: u32,
) {
}

// Typed from 00c61280
/// Destroy the object base and optionally release the 40-byte capsule.
pub fn bs_multi_bound_capsule_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3d0,
        crate::nimain::object::destruct(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(CAPSULE_SIZE))
        );
    }
    this
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c6_0d50, bs_multi_bound_capsule_bs_multi_bound_capsule(Ptr)-> Ptr),
        entry!(0x00c6_0d70, bs_multi_bound_capsule_create_clone(Ptr, Ptr)-> Ptr),
        entry!(
            0x00c6_0e00,
            bs_multi_bound_capsule_copy_members(Ptr, Ptr, Ptr)
        ),
        entry!(0x00c6_0e70, bs_multi_bound_capsule_load_binary(Ptr, Ptr)),
        entry!(0x00c6_0ee0, fn_00c60ee0(Ptr, Ptr)-> bool),
        entry!(0x00c6_0f10, bs_multi_bound_capsule_save_binary(Ptr, Ptr)),
        entry!(0x00c6_0f60, bs_multi_bound_capsule_is_equal(Ptr, Ptr)-> bool),
        entry!(0x00c6_10a0, fn_00c610a0()-> Ptr),
        entry!(
            0x00c6_1120,
            bs_multi_bound_capsule_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c6_11d0, bs_multi_bound_capsule_q_type(Ptr)-> u32),
        entry!(0x00c6_11e0, bs_multi_bound_capsule_check_bound(Ptr, Ptr)-> u32),
        entry!(0x00c6_11f0, bs_multi_bound_capsule_check_bound_ov2(Ptr, Ptr)-> u32),
        entry!(0x00c6_1230, bs_multi_bound_capsule_within_frustum(Ptr, Ptr)-> bool),
        entry!(0x00c6_1240, bs_multi_bound_capsule_completely_within_frustum(Ptr, Ptr)-> bool),
        entry!(0x00c6_1250, bs_multi_bound_capsule_get_ni_bound(Ptr, Ptr)),
        entry!(
            0x00c6_1260,
            bs_multi_bound_capsule_make_debug_geom(Ptr, Ptr, Ptr, u32, u32, u32, u32)
        ),
        entry!(0x00c6_1280, bs_multi_bound_capsule_scalar_deleting_destructor(Ptr, u32)-> Ptr),
        entry!(0x00c6_1270, fn_00c61270(Ptr)-> u32),
        entry!(0x0052_6ac0, fn_00526ac0(Ptr)-> f64),
        entry!(0x00c6_0ec0, fn_00c60ec0(Ptr, Ptr)),
    ]
}
