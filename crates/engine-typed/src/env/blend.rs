//! Blend-setting registration and collection lifetime.
use engine_core::prelude::*;

const COLLECTION: u32 = 0x011c_c694;

// Typed from 00632e20
pub fn collection(e: &mut Engine) -> u32 {
    typed_call!(super::FAMILY,0x0063_2e30,ensure_collection(e);inline);
    e.global(COLLECTION)
}

// Typed from 00632e30
pub fn ensure_collection(e: &mut Engine) {
    if e.global::<u32>(COLLECTION) != 0 {
        return;
    }
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x114u32)
    );
    let instance = if memory.is_null() {
        0
    } else {
        typed_call!(super::FAMILY,0x0063_2ec0,construct_collection(e,memory);inline).addr()
    };
    e.set_global(COLLECTION, instance);
}

// Typed from 00632ec0
pub fn construct_collection(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_f600,
        crate::cell_refs::operations::modelloader_construct_17(e, this)
    );
    e.mem.set_u32(this.addr(), 0x0104_e6ac);
    this
}

// Typed from 00632ee0
pub fn construct_setting(e: &mut Engine, this: Ptr, name: u32, value: f32) -> Ptr {
    let bits = engine_core::x87::x87_quiet_bits(value.to_bits());
    typed_call!(
        crate::magic::FAMILY,
        0x0040_e130,
        crate::magic::methods::setting_construct(e, this, name, bits)
    );
    e.mem.set_u32(this.addr(), 0x0104_e6e8);
    let owner = typed_call!(super::FAMILY,0x0063_2e20,collection(e);inline);
    e.vcall(owner, 4, &args![this]);
    this
}

// Typed from 00632f60
pub fn delete_setting(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0063_2f90,
        crate::havok::unplaced_a_006::blend_setting_destruct(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_2e20,collection()->u32),
        entry!(0x0063_2e30, ensure_collection()),
        entry!(0x0063_2ec0,construct_collection(Ptr)->Ptr),
        entry!(0x0063_2ee0,construct_setting(Ptr,u32,f32)->Ptr),
        entry!(0x0063_2f60,delete_setting(Ptr,u32)->Ptr),
    ]
}
