use crate::havok::data_objects::array_free;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator as router_allocator;

use crate::havok::hkdataobjectdict_b::int_array_set_all_with;

// Typed from 00dca3c0
pub fn int_array_implementation_set_all_ov3(e: &mut Engine, this: u32, source: u32, count: i32) {
    int_array_set_all_with(e, this, source, count, |byte| (u32::from(byte), 0));
}

// Typed from 00dca6b0
pub fn cstring_array_implementation_destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010d_7244);
    let mut index = 0i32;
    while index < e.mem.i32(this + 0x10) {
        let data = e.mem.u32(this + 0xc);
        let text = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        typed_call!(
            FAMILY,
            0x00cb_13c0,
            crate::havok::operations::hk_string_str_free(e, Ptr::new(text))
        );
        index += 1;
    }
    array_free(e, this + 0xc, 4);
    e.mem.set_u32(this, 0x010d_62f4);
}
