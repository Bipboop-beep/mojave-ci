use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00db7ae0
pub fn hk_static_class_name_registry_get_class_by_name(
    e: &mut Engine,
    this: Ptr,
    name: u32,
) -> u32 {
    let base = this.addr();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_7a80, crate::havok::operations::hk_version_util_recompute_class_member_offsets(e, crate::word_as(this)); words this);
    let classes = e.mem.u32(base + 0xc);
    if e.mem.u32(classes) == 0 {
        return 0;
    }
    let mut classes = classes;
    let mut index: u32 = 0;
    loop {
        let class = e.mem.u32(classes.wrapping_add(index.wrapping_mul(4)));
        let class_name = typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::fields::hk_class_get_name(e, Ptr::new(class))
        );
        let different = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e, crate::word_as(name), crate::word_as(class_name)); registers name, class_name).u32();
        classes = e.mem.u32(base + 0xc);
        if different == 0 {
            return e.mem.u32(classes.wrapping_add(index.wrapping_mul(4)));
        }
        index += 1;
        if e.mem.u32(classes.wrapping_add(index.wrapping_mul(4))) == 0 {
            return 0;
        }
    }
}
