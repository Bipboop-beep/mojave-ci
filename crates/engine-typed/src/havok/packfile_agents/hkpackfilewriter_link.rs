use super::hkpackfilewriter_dispatch::class_has_vtable;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const DATA_TAG_POINTER: u32 = 0x011b_7ae8;

const SOURCE_OBJECT_GLOBAL: u32 = 0x0126_8b08;

// Typed from 00dbddc0
pub fn hkp_packfile_writer_find_section_for(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    class: u32,
    tag: u32,
) -> u32 {
    let base = this.addr();
    let section = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(base + 0x9c),crate::word_as(object),crate::word_as(0xffff_ffffu32)); registers base + 0x9c, object, 0xffff_ffffu32)
        .u32();
    if section != 0xffff_ffff {
        return section;
    }
    let name = typed_call!(
        FAMILY,
        0x00d4_6d40,
        crate::havok::fields::hk_class_get_name(e, Ptr::new(class))
    );
    let section = typed_call!(
        FAMILY,
        0x00d8_7800,
        crate::havok::data_containers::hk_cached_hash_map_get_with_default(
            e,
            Ptr::new(base + 0xa8),
            Ptr::new(name),
            0xffff_ffffu32
        )
    );
    if section != 0xffff_ffff {
        return section;
    }
    let mut current = class;
    loop {
        current = typed_call!(
            FAMILY,
            0x00d4_6d50,
            crate::havok::fields::hk_class_get_parent(e, Ptr::new(current))
        );
        if current == 0 {
            return engine_core::typed_call!(crate::havok::FAMILY, 0x00db_dd40, crate::havok::packfile_agents::hkpackfilewriter_agent::hkp_packfile_writer_section_tag_to_index(e,crate::word_as(this),crate::word_as(tag)); registers this, tag).u32();
        }
        let name = typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::fields::hk_class_get_name(e, Ptr::new(current))
        );
        let section = typed_call!(
            FAMILY,
            0x00d8_7800,
            crate::havok::data_containers::hk_cached_hash_map_get_with_default(
                e,
                Ptr::new(base + 0xa8),
                Ptr::new(name),
                0xffff_ffffu32
            )
        );
        if section != 0xffff_ffff {
            return section;
        }
    }
}

// Typed from 00dbe680
pub fn hkp_packfile_writer_set_contents_with_registry(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    class: u32,
    registry: u32,
    rewriter: u32,
) {
    let base = this.addr();
    let used = if registry == 0 {
        let source = e.mem.u32(SOURCE_OBJECT_GLOBAL);
        e.vcall(source, 0x14, &args![]).u32()
    } else {
        registry
    };
    let exact = if class_has_vtable(e, class) {
        e.vcall(used, 0x10, &args![object]).u32()
    } else {
        class
    };
    let tag = e.mem.u32(DATA_TAG_POINTER);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_e150,
        crate::havok::packfile_agents::hkpackfilewriter_agent::hkp_packfile_writer_add_object(
            e,
            crate::word_as(this),
            crate::word_as(object),
            crate::word_as(exact),
            crate::word_as(registry),
            crate::word_as(rewriter),
            crate::word_as(tag)
        )
    );
    let object_index = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(base + 0x14),crate::word_as(object),crate::word_as(0xffff_ffffu32)); registers base + 0x14, object, 0xffff_ffffu32)
        .u32();
    e.mem.set_u32(base + 0x8c, object_index);
    let class_index = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(base + 0x14),crate::word_as(exact),crate::word_as(0xffff_ffffu32)); registers base + 0x14, exact, 0xffff_ffffu32)
        .u32();
    e.mem.set_u32(base + 0x90, class_index);
}
