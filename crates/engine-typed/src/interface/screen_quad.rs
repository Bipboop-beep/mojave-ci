//! Geometry and properties shared by credits images and screen faders.
use crate::{cell_refs, crt, dispatch, nimain, scene, shader};
use engine_core::prelude::*;
pub(super) struct Quad {
    pub(super) vertices: u32,
    pub(super) coordinates: u32,
    pub(super) indices: Ptr,
}

pub(super) fn points(e: &mut Engine, stride: u32) -> u32 {
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, 4 * stride)
    );
    if !block.is_null() {
        typed_call!(
            dispatch::FAMILY,
            0x0040_1050,
            dispatch::math::construct_array(e, block.addr(), stride, 4, 0x0068_15c0)
        );
    }
    block.addr()
}

pub(super) fn copy_point(e: &mut Engine, from: u32, to: u32, size: u32) {
    for offset in (0..size).step_by(4) {
        let bits = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.wrapping_add(offset), bits);
    }
}

pub(super) fn allocated(
    e: &mut Engine,
    size: u32,
    initialize_block: impl FnOnce(&mut Engine, Ptr) -> Ptr,
) -> Ptr {
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, size));
    if block == 0 {
        Ptr::NULL
    } else {
        initialize_block(e, Ptr::new(block))
    }
}

pub(super) fn attach(e: &mut Engine, object: Ptr, property: Ptr) {
    typed_call!(
        cell_refs::FAMILY,
        0x0043_9410,
        cell_refs::reference_lifecycle::ni_av_object_attach_property(e, object, property)
    );
}

pub(super) fn new_node(e: &mut Engine) -> Ptr {
    let node = allocated(e, 0xac, |e, block| {
        typed_call!(
            scene::FAMILY,
            0x00a5_ecb0,
            scene::node::node_new(e, block, 0)
        )
    });
    node
}
pub(super) fn alpha_property(e: &mut Engine) -> Ptr {
    let property = allocated(e, 0x1c, |e, block| {
        typed_call!(
            cell_refs::FAMILY,
            0x0043_91c0,
            cell_refs::operations::ni_alpha_property_construct(e, block)
        )
    });
    typed_call!(
        dispatch::FAMILY,
        0x0049_ed90,
        dispatch::forward::bgsautowater_forward(e, property, 1)
    );
    property
}
pub(super) fn tile_shader(e: &mut Engine) -> Ptr {
    let property = allocated(e, 0xb0, |e, block| {
        typed_call!(
            shader::FAMILY,
            0x00bb_7c30,
            shader::tile_property::construct(e, block.cast(), 0)
        )
        .cast()
    });
    property
}
pub(super) fn fixed(e: &mut Engine, slot: Ptr, path: Ptr) -> Ptr {
    typed_call!(
        cell_refs::FAMILY,
        0x0043_8170,
        cell_refs::methods::fixed_string_construct(e, slot, path.addr())
    )
}

pub(super) fn release(e: &mut Engine, slot: Ptr) {
    typed_call!(
        cell_refs::FAMILY,
        0x0043_81b0,
        cell_refs::operations::fixed_string_destruct(e, slot)
    );
}

pub(super) fn shape(e: &mut Engine, mesh: &Quad) -> Ptr {
    let shape = allocated(e, 0xc4, |e, block| {
        typed_call!(
            nimain::FAMILY,
            0x00a7_4410,
            nimain::tri_shape::construct_from_arrays(
                e,
                block,
                4,
                mesh.vertices,
                0,
                0,
                mesh.coordinates,
                1,
                0,
                2,
                mesh.indices.addr()
            )
        )
    });
    shape
}
pub(super) fn compute_bound(e: &mut Engine, shape: Ptr, mesh: &Quad) {
    let bound = typed_call!(
        cell_refs::FAMILY,
        0x0053_7b10,
        cell_refs::tesland::fn_00537b10(e, shape.addr())
    );
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_ee30,
        crate::geometry::bound::compute_from_data(e, Ptr::new(bound), 4, Ptr::new(mesh.vertices))
    );
}
