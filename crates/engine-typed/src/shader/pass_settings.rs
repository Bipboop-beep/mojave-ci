//! BSShader: pass settings.
use super::FAMILY;
use engine_core::prelude::*;

const WEIGHT_2_010AE8B0: u32 = 0x010a_e8b0;

const WEIGHT_0_010AE8B8: u32 = 0x010a_e8b8;

const WEIGHT_1_010AE8C0: u32 = 0x010a_e8c0;

const LIGHTING_PROPERTY_VTABLE: u32 = 0x010a_e7b0;

// Typed from 00b71920
pub fn create_lighting(e: &mut Engine) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x7c)
    );
    if object == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00ba_8e50,
        crate::shader::base_property::construct(e, crate::word_as(object))
    );
    let list = object + 0x60;
    e.mem.set_u32(object, LIGHTING_PROPERTY_VTABLE);
    e.mem.set_u32(list + 8, 0);
    e.mem.set_u32(list, 0);
    e.mem.set_u32(list + 4, 0);
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, crate::word_as(list))
    );
    e.mem.set_u32(object + 0x6c, x87_store32(1.0));
    e.mem.set_u32(object + 0x70, 0);
    e.mem.set_u8(object + 0x74, 0);
    e.mem.set_u32(object + 0x1c, 1);
    e.mem.set_u32(object + 0x78, 0);
    object
}

// Typed from 00b719c0
pub fn minimum(_e: &mut Engine, a: f64, b: f64) -> f64 {
    if a < b {
        a
    } else {
        b
    }
}

// Typed from 00b719e0
pub fn intensity(e: &mut Engine, this: Ptr) -> f32 {
    let base = this.addr();
    let channel = |e: &Engine, offset: u32| x87_load32(e.mem.u32(base + offset));
    let green = x87_mul(channel(e, 4), e.mem.f64(WEIGHT_1_010AE8C0));
    let red = x87_mul(channel(e, 0), e.mem.f64(WEIGHT_0_010AE8B8));
    let sum = x87_add(green, red);
    let blue = x87_mul(channel(e, 8), e.mem.f64(WEIGHT_2_010AE8B0));
    let sum = x87_add(sum, blue);
    f32::from_bits(x87_store32(sum))
}

// Typed from 00b71a10
pub fn set_render_state(e: &mut Engine, this: Ptr, first: u32, second: u32, _unused_2: u32) {
    let base = this.addr();
    if e.mem.u32(base + 0x30) == 0 {
        let object = typed_call!(
            FAMILY,
            0x00e7_f5d0,
            crate::shader::d3d_render_state_group::render_state_group_get_free(e)
        );
        e.mem.set_u32(base + 0x30, object);
    }
    let object = e.mem.u32(base + 0x30);
    typed_call!(
        FAMILY,
        0x00e7_f430,
        super::d3d_render_state_group::render_state_group_set_state(
            e,
            Ptr::new(object),
            first,
            second,
            1
        )
    );
}
