//! `BSMain/bsscissortrishape.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! `BSScissorTriShape` is an `NiTriShape` (0xD4 bytes on PC) with a
//! rectangle (`kRect`, a Windows `RECT`: left, top, right, bottom). Its
//! `RenderImmediate` switches a render state on the renderer's device and
//! hands it the rectangle around the `NiTriShape` drawing when the
//! rectangle passes the test described there.
//!
//! The C++ exception-unwinding frame of `CreateClone` is not translated;
//! it carries the `Translation incomplete` marker.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// Address of the `BSScissorTriShape` vtable.
pub(crate) const BS_SCISSOR_TRI_SHAPE_VTABLE: u32 = 0x010c_2e7c;
/// Address of `BSScissorTriShape`'s run-time type information.
pub(crate) const BS_SCISSOR_TRI_SHAPE_RTTI: u32 = 0x0120_3348;
/// Size of a `BSScissorTriShape` on PC (the Xbox build is 0x100).
pub(crate) const BS_SCISSOR_TRI_SHAPE_SIZE: u32 = 0xd4;

/// Offset in the renderer of the device object `RenderImmediate` calls.
const RENDERER_DEVICE: u32 = 0x288;
/// The device's vtable slot called with a state number and a value. The
/// device is a COM interface (`this` is pushed); in the Direct3D 9 device
/// interface this slot is `SetRenderState` (not confirmed from the exe).
const DEVICE_SLOT_SET_STATE: u32 = 0xe4;
/// The device's vtable slot called with the address of the rectangle; in
/// the Direct3D 9 device interface it is `SetScissorRect` (not confirmed
/// from the exe).
const DEVICE_SLOT_SET_RECTANGLE: u32 = 0x12c;
/// The state number passed to [`DEVICE_SLOT_SET_STATE`] (in Direct3D 9,
/// `D3DRS_SCISSORTESTENABLE`; not confirmed from the exe).
const DEVICE_STATE_0XAE: u32 = 0xae;

crate::image! {
    /// `BSScissorTriShape` (Xbox PDB), 0xD4 bytes on PC; `kRect` sits 0x2C
    /// lower than in the Xbox PDB (+0xF0 there).
    pub struct BSScissorTriShape / BSScissorTriShapeImage: 0xd4 {
0x0 reserved_0: [u8; 196],
0xC4 kRect_left: i32,
0xC8 kRect_top: i32,
0xCC kRect_right: i32,
0xD0 kRect_bottom: i32,
}
}

type Shape = Ptr<BSScissorTriShape>;

// Typed from 00c5ceb0
/// Build a default triangle shape with scissor support.
pub fn fn_00c5ceb0(e: &mut Engine, this: Shape) -> Shape {
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00a7_44a0,
        crate::geometry::nimain_objects::tri_shape_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), BS_SCISSOR_TRI_SHAPE_VTABLE);
    this
}

// Typed from 00c5cf30
/// Pass the first nine constructor arguments to the triangle base.
#[allow(clippy::too_many_arguments)]
pub fn bs_scissor_tri_shape_bs_scissor_tri_shape(
    e: &mut Engine,
    this: Shape,
    tri_shape_arg_1: u16,
    tri_shape_arg_2: u32,
    tri_shape_arg_3: u32,
    tri_shape_arg_4: u32,
    tri_shape_arg_5: u32,
    tri_shape_arg_6: u16,
    tri_shape_arg_7: u32,
    tri_shape_arg_8: u16,
    tri_shape_arg_9: u32,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
) -> Shape {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_4410,
        crate::nimain::tri_shape::construct_from_arrays(
            e,
            crate::word_as(this),
            crate::word_as(tri_shape_arg_1),
            crate::word_as(tri_shape_arg_2),
            crate::word_as(tri_shape_arg_3),
            crate::word_as(tri_shape_arg_4),
            crate::word_as(tri_shape_arg_5),
            crate::word_as(tri_shape_arg_6),
            crate::word_as(tri_shape_arg_7),
            crate::word_as(tri_shape_arg_8),
            crate::word_as(tri_shape_arg_9)
        )
    );
    e.mem.set_u32(this.addr(), BS_SCISSOR_TRI_SHAPE_VTABLE);
    e.set(this, BSScissorTriShape::kRect_left, left);
    e.set(this, BSScissorTriShape::kRect_top, top);
    e.set(this, BSScissorTriShape::kRect_right, right);
    e.set(this, BSScissorTriShape::kRect_bottom, bottom);
    this
}

// Typed from 00c5cfb0
/// Restore scissor shape dispatch before triangle base destruction.
pub fn fn_00c5cfb0(e: &mut Engine, this: Shape) {
    e.mem.set_u32(this.addr(), BS_SCISSOR_TRI_SHAPE_VTABLE);
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00a8_9760,
        crate::geometry::nimain_objects::tri_based_geom_destruct(e, crate::word_as(this))
    );
}

// Typed from 00c5cfd0
/// Store the four clipping edges in left, top, right, bottom order.
pub fn fn_00c5cfd0(e: &mut Engine, this: Shape, left: i32, top: i32, right: i32, bottom: i32) {
    e.set(this, BSScissorTriShape::kRect_left, left);
    e.set(this, BSScissorTriShape::kRect_top, top);
    e.set(this, BSScissorTriShape::kRect_right, right);
    e.set(this, BSScissorTriShape::kRect_bottom, bottom);
}

// Typed from 00c5d010
/// Create the scissor clone in a 212-byte allocation.
// Translation incomplete: 00c5d010 - C++ exception unwinding frame is not translated.
pub fn bs_scissor_tri_shape_create_clone(e: &mut Engine, this: Shape, clone_process: u32) -> Shape {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(BS_SCISSOR_TRI_SHAPE_SIZE)); registers BS_SCISSOR_TRI_SHAPE_SIZE).u32();
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c5_ceb0, fn_00c5ceb0(e, Ptr::new(block)))
    };
    typed_call!(
        FAMILY,
        0x00c5_d0a0,
        fn_00c5d0a0(e, this, clone, clone_process)
    );
    clone
}

// Typed from 00c5d0a0
/// Transfer the clipping rectangle before copying triangle members.
pub fn fn_00c5d0a0(e: &mut Engine, this: Shape, target: Shape, clone_process: u32) {
    for word in 0..4 {
        let value = e.mem.u32(this.addr() + 0xc4 + 4 * word);
        e.mem.set_u32(target.addr() + 0xc4 + 4 * word, value);
    }
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00a7_44c0,
        crate::geometry::nimain_objects::tri_shape_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(target),
            crate::word_as(clone_process)
        )
    );
}

// Typed from 00c5d0f0
/// Use the standard triangle shape viewer description.
pub fn bs_scissor_tri_shape_get_viewer_strings(e: &mut Engine, this: Shape, strings: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_4690,
        crate::nimain::tri_shape::get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
}

/// The device object of the renderer (re-read before every use, as the
/// game does).
fn renderer_device(e: &Engine, renderer: Ptr) -> u32 {
    e.mem.u32(renderer.addr() + RENDERER_DEVICE)
}

// Typed from 00c5d110
/// Apply the clipping rectangle as needed for immediate rendering.
pub fn bs_scissor_tri_shape_render_immediate(e: &mut Engine, this: Shape, renderer: Ptr) {
    let left = || e.get(this, BSScissorTriShape::kRect_left);
    let top = || e.get(this, BSScissorTriShape::kRect_top);
    let right = || e.get(this, BSScissorTriShape::kRect_right);
    let bottom = || e.get(this, BSScissorTriShape::kRect_bottom);
    let any_set = bottom() != 0 || top() != 0 || left() != 0 || right() != 0;
    let enable = any_set
        && ((left() < 0 && right() < 0)
            || (left() > 1 && right() > 1)
            || (top() < 0 && bottom() < 0)
            || (top() > 1 && bottom() > 1));
    if enable {
        let device = renderer_device(e, renderer);
        e.vcall(
            device,
            DEVICE_SLOT_SET_STATE,
            &args![DEVICE_STATE_0XAE, 1u32],
        );
        let device = renderer_device(e, renderer);
        e.vcall(
            device,
            DEVICE_SLOT_SET_RECTANGLE,
            &args![this.addr() + 0xc4],
        );
    }
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_45c0,
        crate::nimain::tri_shape::render_immediate(
            e,
            crate::word_as(this),
            crate::word_as(renderer)
        )
    );
    if enable {
        let device = renderer_device(e, renderer);
        e.vcall(
            device,
            DEVICE_SLOT_SET_STATE,
            &args![DEVICE_STATE_0XAE, 0u32],
        );
    }
}

// Typed from 00c5d260
/// Tear down the scissor shape and optionally release its 212 bytes.
pub fn bs_scissor_tri_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Shape,
    flags: u32,
) -> Shape {
    typed_call!(FAMILY, 0x00c5_cfb0, fn_00c5cfb0(e, this));
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(
                e,
                crate::word_as(this),
                crate::word_as(BS_SCISSOR_TRI_SHAPE_SIZE)
            )
        );
    }
    this
}

// Typed from 00c5d2a0
/// Return the scissor triangle shape type descriptor.
pub fn bs_scissor_tri_shape_get_rtti(_e: &mut Engine, _this: Shape) -> u32 {
    BS_SCISSOR_TRI_SHAPE_RTTI
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c5_ceb0,
            fn_00c5ceb0(Ptr<BSScissorTriShape>) -> Ptr<BSScissorTriShape>
        ),
        entry!(
            0x00c5_cf30,
            bs_scissor_tri_shape_bs_scissor_tri_shape(
                Ptr<BSScissorTriShape>,
                u16,
                u32,
                u32,
                u32,
                u32,
                u16,
                u32,
                u16,
                u32,
                i32,
                i32,
                i32,
                i32,
            ) -> Ptr<BSScissorTriShape>
        ),
        entry!(0x00c5_cfb0, fn_00c5cfb0(Ptr<BSScissorTriShape>)),
        entry!(
            0x00c5_cfd0,
            fn_00c5cfd0(Ptr<BSScissorTriShape>, i32, i32, i32, i32)
        ),
        entry!(
            0x00c5_d010,
            bs_scissor_tri_shape_create_clone(
                Ptr<BSScissorTriShape>,
                u32,
            ) -> Ptr<BSScissorTriShape>
        ),
        entry!(
            0x00c5_d0a0,
            fn_00c5d0a0(Ptr<BSScissorTriShape>, Ptr<BSScissorTriShape>, u32)
        ),
        entry!(
            0x00c5_d0f0,
            bs_scissor_tri_shape_get_viewer_strings(Ptr<BSScissorTriShape>, Ptr)
        ),
        entry!(
            0x00c5_d110,
            bs_scissor_tri_shape_render_immediate(Ptr<BSScissorTriShape>, Ptr)
        ),
        entry!(
            0x00c5_d260,
            bs_scissor_tri_shape_scalar_deleting_destructor(
                Ptr<BSScissorTriShape>,
                u32,
            ) -> Ptr<BSScissorTriShape>
        ),
        entry!(
            0x00c5_d2a0,
            bs_scissor_tri_shape_get_rtti(Ptr<BSScissorTriShape>) -> u32
        ),
    ]
}
