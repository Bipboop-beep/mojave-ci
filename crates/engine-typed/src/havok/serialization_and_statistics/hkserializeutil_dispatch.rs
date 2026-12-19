use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PATCH_MANAGER_GET_UID: u32 = 0x00db_7dd0;
const STRING_PTR_PRINTF: u32 = 0x00cb_0c70;

const TAGFILE_WRITER_SAVE_SLOT: u32 = TAGFILE_WRITER_VTABLE + 0xc;

const TAGFILE_WRITER_VTABLE: u32 = 0x010c_f9c8;

fn check_tagfile_world_in_frame(
    e: &mut Engine,
    array: u32,
    world: u32,
    error_details: u32,
    patch_manager: u32,
    class_registry: u32,
) -> u32 {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    e.vcall(world, 0x20, &args![array]);
    let mut index: u32 = 0;
    if e.mem.i32(array + 4) > 0 {
        loop {
            let data = e.mem.u32(array);
            let class_object = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
            let name = e.vcall(class_object, 8, &args![]).u32();
            let data = e.mem.u32(array);
            let class_object = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
            let version = e.vcall(class_object, 0xc, &args![]).u32();
            let known = e.vcall(class_registry, 0x10, &args![name]).u32();
            let current = known != 0
                && typed_call!(
                    FAMILY,
                    0x00d4_7120,
                    crate::havok::fields::hk_class_get_described_version(e, Ptr::new(known))
                ) == version;
            if !current {
                let uid = e
                    .call(PATCH_MANAGER_GET_UID, &args![patch_manager, name, version])
                    .u64();
                let patch = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1cb0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u64_get_with_default(e,crate::word_as(patch_manager + 0x18),crate::word_as(u32::from_le_bytes(uid.to_le_bytes()[..4].try_into().unwrap())),crate::word_as((uid >> 32) as u32),crate::word_as(0xffff_ffffu32),crate::word_as(0xffff_ffffu32)); registers patch_manager + 0x18,
                            u32::from_le_bytes(uid.to_le_bytes()[..4].try_into().unwrap()),
                            (uid >> 32) as u32,
                            0xffff_ffffu32,
                            0xffff_ffffu32)
                    .u32();
                if patch == 0xffff_ffff {
                    e.mem.set_u32(error_details, 4);
                    e.call(
                        STRING_PTR_PRINTF,
                        &args![error_details + 4, FORMAT_UNABLE_TO_VERSION, name, version],
                    );
                    let router =
                        typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                    let flags = e.mem.u32(array + 8);
                    let allocator = e.mem.u32(router + 0x10);
                    e.mem.set_u32(array + 4, 0);
                    if (flags as i32) >= 0 {
                        let data = e.mem.u32(array);
                        release_storage(e, allocator, data, (flags & 0x3fff_ffff) * 4);
                    }
                    return 0;
                }
            }
            index = index.wrapping_add(1);
            if (index as i32) >= e.mem.i32(array + 4) {
                index = 0;
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let flags = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, index);
    if (flags as i32) >= 0 {
        let data = e.mem.u32(array);
        release_storage(e, allocator, data, (flags & 0x3fff_ffff) * 4);
    }
    1
}

const FORMAT_UNABLE_TO_VERSION: u32 = 0x010c_f9f4;


pub(in crate::havok) fn release_storage(e: &mut Engine, allocator: u32, data: u32, bytes: u32) {
    e.vcall(allocator, 0x10, &args![data, bytes]);
}

// Typed from 00d48560
pub fn saves_through_the_writer_vtable_word(
    e: &mut Engine,
    stream: u32,
    listener: u32,
    object: u32,
) -> u32 {
    if stream == 0 {
        return 1;
    }
    // The exe's frame (`SUB ESP,0x8`): the writer is all of it (00d48578).
    e.with_stack(8, |e, writer| {
        let writer = writer.addr();
        e.mem.set_u16(writer + 6, 1);
        e.mem.set_u32(writer, TAGFILE_WRITER_VTABLE);
        let save = e.mem.u32(TAGFILE_WRITER_SAVE_SLOT);
        e.call(save, &args![writer, object, stream, listener]).u32()
    })
}

// Typed from 00d48950
pub fn check_tagfile_world(
    e: &mut Engine,
    world: u32,
    error_details: u32,
    patch_manager: u32,
    class_registry: u32,
) -> u32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_8670, crate::havok::object_patches::hk_version_patch_manager_recompute_patch_dependencies(e, crate::word_as(patch_manager)); words patch_manager);
    // The exe's frame (`SUB ESP,0xc`, four pushes): 0x1c bytes, the class array at +0x10
    // (00d4896b).
    e.with_stack(0x1c, |e, frame| {
        check_tagfile_world_in_frame(
            e,
            frame.addr() + 0x10,
            world,
            error_details,
            patch_manager,
            class_registry,
        )
    })
}

// Typed from 00d493a0
pub fn hk_structure_layout_layout_rules_operator(
    e: &mut Engine,
    this: u32,
    out: u32,
    other: u32,
) -> u32 {
    let equal = (0..4).all(|i| e.mem.u8(this + i) == e.mem.u8(other + i));
    e.mem.set_u8(out, u8::from(equal));
    out
}
