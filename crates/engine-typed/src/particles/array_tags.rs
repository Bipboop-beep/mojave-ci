//! The named weight arrays and point markers read by the particle array emitter.
use super::{shared::rtti_inherits, FAMILY};
use crate::{
    animation, dispatch,
    nimain::{
        self, extra_data,
        helpers::{name_release, ni_free, ni_new},
        integers_extra_data,
    },
    scene,
};
use engine_core::{args, typed_call, Engine, Ptr};

const WEIGHTS: u32 = 0x0120_43a0;
const WEIGHTS_RTTI: u32 = 0x0120_43a4;
const POINT: u32 = 0x0120_43ac;
const ARRAY_VTABLE: u32 = 0x010c_357c;
const INTEGERS_VTABLE: u32 = 0x010a_0c7c;
const CREATED_NAME: u32 = 0x011f_49e0;
const POOL: u32 = 0x011f_6238;

fn set_name(e: &mut Engine, object: Ptr, cell: u32) {
    typed_call!(
        nimain::FAMILY,
        0x00a5_b950,
        nimain::object_net::set_name(e, object.cast(), Ptr::new(cell))
    );
}
pub(crate) fn create_tag(e: &mut Engine, global: u32, text: u32) {
    let cell = e.call(0x00aa_3e40, &args![POOL, 4u32]).u32();
    if cell != 0 {
        let handle = e.call(0x00a5_b690, &args![text]).u32();
        e.mem.set_u32(cell, handle);
    }
    e.set_global(global, cell);
}
pub(crate) fn destroy_tag(e: &mut Engine, global: u32) {
    let cell = e.global::<u32>(global);
    if cell != 0 {
        let handle = e.mem.u32(cell);
        name_release(e, handle);
        e.call(0x00aa_4060, &args![POOL, cell]);
    }
    e.set_global(global, 0u32);
}

// Typed from 00c612b0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(nimain::FAMILY, 0x00a7_b2e0, extra_data::construct(e, this));
    e.mem.set_u32(this.addr(), INTEGERS_VTABLE);
    e.mem.set_u32(this.addr() + 0x10, 0);
    e.mem.set_u32(this.addr() + 0xc, 0);
    finish_array(e, this)
}
fn finish_array(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    typed_call!(FAMILY, 0x00c6_1610, name_weights(e, this));
    this
}

// Typed from 00c61330
pub fn construct_with_values(e: &mut Engine, this: Ptr, count: u32, values: u32) -> Ptr {
    typed_call!(
        dispatch::FAMILY,
        0x00a9_9980,
        dispatch::methods::ni_extra_data_construct(e, this.addr(), count, values)
    );
    finish_array(e, this)
}

// Typed from 00c613a0
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE);
    e.mem.set_u32(this.addr(), INTEGERS_VTABLE);
    let values = e.mem.u32(this.addr() + 0x10);
    ni_free(e, values);
    e.mem.set_u32(this.addr() + 0x10, 0);
    typed_call!(nimain::FAMILY, 0x00a7_b300, extra_data::destruct(e, this));
}

// Typed from 00c61430
pub fn copy_weights(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    typed_call!(
        nimain::FAMILY,
        0x00a9_9870,
        integers_extra_data::copy_members(e, this, clone, cloning)
    );
}

// Typed from 00c61470
pub fn link(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        animation::FAMILY,
        0x00a9_af00,
        animation::forwarding::ni_text_key_extra_data_link_object(e, this, stream)
    );
}

// Typed from 00c61490
pub fn register(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    !typed_call!(
        nimain::FAMILY,
        0x00a8_9ae0,
        nimain::binary_extra_data::register_streamables(e, this, stream)
    )
}

// Typed from 00c614c0
pub fn save(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        nimain::FAMILY,
        0x00a8_9210,
        nimain::floats_extra_data::save_binary(e, this, stream)
    );
}

// Typed from 00c614e0
pub fn equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    u8::from(typed_call!(
        nimain::FAMILY,
        0x00a9_98e0,
        integers_extra_data::is_equal(e, this, other)
    ))
}

// Typed from 00c61510
pub fn create_weights(e: &mut Engine) -> u32 {
    let block = ni_new(e, 0x14);
    let object = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c6_12b0, construct(e, Ptr::new(block)))
    };
    set_name(e, object, CREATED_NAME);
    object.addr()
}

// Typed from 00c61610
pub fn name_weights(e: &mut Engine, this: Ptr) {
    let tag = e.global::<u32>(WEIGHTS);
    set_name(e, this, tag);
}

// Typed from 00c61630
pub fn find_weights(e: &mut Engine, object: Ptr) -> Ptr {
    if object.is_null() {
        return Ptr::NULL;
    }
    let tag = e.global::<u32>(WEIGHTS);
    let extra = typed_call!(
        scene::FAMILY,
        0x00a5_bdd0,
        scene::extra::get_extra_data(e, object, Ptr::new(tag))
    );
    if !extra.is_null() && rtti_inherits(e, extra.addr(), WEIGHTS_RTTI) {
        extra
    } else {
        Ptr::NULL
    }
}

// Typed from 00c616c0
pub fn init_weights(e: &mut Engine) {
    create_tag(e, WEIGHTS, 0x010c_3610);
}

// Typed from 00c61760
pub fn release_weights(e: &mut Engine) {
    destroy_tag(e, WEIGHTS);
}

// Typed from 00c61830
pub fn copy_point_marker(e: &mut Engine, this: Ptr, target: Ptr, cloning_process: u32) {
    typed_call!(
        nimain::FAMILY,
        0x00a7_b330,
        extra_data::copy_members(e, this, target, cloning_process)
    );
}

// Typed from 00c61850
pub fn create_point_marker(e: &mut Engine) -> Ptr {
    let object = Ptr::new(ni_new(e, 0xc));
    if !object.is_null() {
        let tag = e.global::<u32>(POINT);
        typed_call!(
            nimain::FAMILY,
            0x00a7_b440,
            extra_data::construct_with_name(e, object, Ptr::new(tag))
        );
        e.mem.set_u32(object.addr(), 0x010c_361c);
    }
    set_name(e, object, CREATED_NAME);
    object
}

// Typed from 00c618f0
pub fn init_points(e: &mut Engine) {
    create_tag(e, POINT, 0x010c_36b0);
}

// Typed from 00c61990
pub fn release_points(e: &mut Engine) {
    destroy_tag(e, POINT);
}
