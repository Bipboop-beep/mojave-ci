use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn resolve_class(e: &mut Engine, process: u32, object: u32, class: u32) -> u32 {
    let context = e.mem.u32(process + 0x2c);
    if e.mem.u32(context + 0x4c) == 0 {
        return class;
    }
    let has_vtable = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), class);
        let answer = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_70f0, crate::havok::class_metadata::reflection_havok::hk_class_has_vtable(e,crate::word_as(Ptr::<()>::new(class)),crate::word_as(slot)); registers Ptr::<()>::new(class), slot).u32();
        e.mem.u8(answer) != 0
    });
    if !has_vtable {
        return class;
    }
    let registry = e.mem.u32(e.mem.u32(process + 0x2c) + 0x4c);
    let found = e.vcall(registry, 0x10, &args![object]).u32();
    if found == 0 {
        class
    } else {
        found
    }
}

pub(in crate::havok) fn find_entry(e: &Engine, array: u32, object: u32) -> i32 {
    let size = e.mem.i32(array + 4);
    let mut index = 0i32;
    if size > 0 {
        let mut entry = e.mem.u32(array);
        loop {
            if e.mem.u32(entry) == object {
                break;
            }
            index += 1;
            entry = entry.wrapping_add(8);
            if index >= size {
                break;
            }
        }
    }
    index
}

pub(in crate::havok) fn swap_remove_entry(e: &mut Engine, array: u32, index: i32) {
    let size = e.mem.u32(array + 4).wrapping_sub(1);
    e.mem.set_u32(array + 4, size);
    if size as i32 != index {
        let data = e.mem.u32(array);
        let last = data.wrapping_add(size.wrapping_mul(8));
        let target = data.wrapping_add((index as u32).wrapping_mul(8));
        for word in 0..2 {
            let value = e.mem.u32(last + 4 * word);
            e.mem.set_u32(target + 4 * word, value);
        }
    }
}

const LAYOUT_RULES: u32 = 0x010d_6ae8;

const NOT_OWNED: u32 = 0x8000_0000;

pub(in crate::havok) fn empty_array(e: &mut Engine, array: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element_size);
        let data = e.mem.u32(array);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}

pub(in crate::havok) fn push_entry(e: &mut Engine, array: u32, object: u32, class: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 8u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let entry = e.mem.u32(array).wrapping_add(size.wrapping_mul(8));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.mem.set_u32(entry, object);
    e.mem.set_u32(entry + 4, class);
}

const CAPACITY_MASK: u32 = 0x3fff_ffff;

// Typed from 00ddb310
pub fn hk_inspect_process_add_top_level_object(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    class: u32,
    extra: u32,
) -> u32 {
    let at = this.addr();
    let archive = e.mem.u32(at + 0x14);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_0960,
        crate::havok::display_streams::hk_oarchive_write32u(
            e,
            crate::word_as(archive),
            crate::word_as(0x19u32)
        )
    );
    let resolved = resolve_class(e, at, object, class);
    let archive = e.mem.u32(at + 0x14);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_05d0,
        crate::havok::memory_and_packfiles::hkoarchive_callback::writes_the_low_byte(
            e,
            crate::word_as(archive),
            crate::word_as(0x21u32)
        )
    );
    let archive = e.mem.u32(at + 0x14);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_09a0,
        crate::havok::display_streams::hk_oarchive_write64u(
            e,
            crate::word_as(archive),
            u64::from(object)
        )
    );
    let archive = e.mem.u32(at + 0x14);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_09a0,
        crate::havok::display_streams::hk_oarchive_write64u(
            e,
            crate::word_as(archive),
            u64::from(resolved)
        )
    );
    let archive = e.mem.u32(at + 0x14);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_09a0,
        crate::havok::display_streams::hk_oarchive_write64u(
            e,
            crate::word_as(archive),
            u64::from(extra)
        )
    );
    0x19
}

// Typed from 00ddb450
pub fn find_member_item(
    e: &mut Engine,
    member: u32,
    address: u32,
    kind: u32,
    path: u32,
    start: u32,
) -> u32 {
    let mut member = member;
    let mut address = address;
    let mut kind = kind;
    let mut offset = start.wrapping_add(start);
    loop {
        let index = kind.wrapping_sub(1);
        if index > 0x1f {
            return 0;
        }
        // The compiler's switch on the member kind less 1 (`0..=0x1f`): the case of each kind.
        let case = match index {
            0..=12 | 23 | 29..=31 => 0,
            13..=17 => 1,
            18 | 20 | 22 | 26..=28 => 5,
            19 => 2,
            21 | 25 => 3,
            24 => 4,
            _ => unreachable!(),
        };
        match case {
            0 => return address,
            1 => {
                let steps = e.mem.u32(path);
                let step = u32::from(e.mem.u16(steps.wrapping_add(offset).wrapping_add(2)));
                address = (step << 4).wrapping_add(address);
                kind = 0xc;
                offset = offset.wrapping_add(2);
            }
            3 => {
                let steps = e.mem.u32(path);
                let step = u32::from(e.mem.u16(steps.wrapping_add(offset).wrapping_add(2)));
                let size = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6b40, crate::havok::geometry_vectors::hk_class_member_get_array_member_size(e,crate::word_as(member)); registers member).u32();
                let pointer = e.mem.u32(address);
                address = size.wrapping_mul(step).wrapping_add(pointer);
                kind = u32::from(e.mem.u8(member + 0xd));
                offset = offset.wrapping_add(2);
            }
            4 => {
                if member == 0 || e.mem.u32(member + 4) == 0 {
                    return 0;
                }
                let class = typed_call!(
                    FAMILY,
                    0x00d8_6910,
                    crate::havok::fields::hk_class_member_get_struct_class(e, Ptr::new(member))
                );
                if class == 0 {
                    return 0;
                }
                let steps = e.mem.u32(path);
                let step = u32::from(e.mem.u16(steps.wrapping_add(offset).wrapping_add(2)));
                member = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f20, crate::havok::class_metadata::reflection_havok::hk_class_get_member(e,crate::word_as(Ptr::<()>::new(class)),crate::word_as(step as i32)); registers Ptr::<()>::new(class), step as i32).u32();
                let member_offset = u32::from(e.mem.u16(member + 0x12));
                kind = u32::from(e.mem.u8(member + 0xc));
                offset = offset.wrapping_add(2);
                address = address.wrapping_add(member_offset);
            }
            _ => return 0,
        }
    }
}

// Typed from 00ddb550
pub fn hk_inspect_process_remove_top_level_object(e: &mut Engine, this: Ptr, object: u32) -> u32 {
    let at = this.addr();
    let archive = e.mem.u32(at + 0x14);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_0960,
        crate::havok::display_streams::hk_oarchive_write32u(
            e,
            crate::word_as(archive),
            crate::word_as(9u32)
        )
    );
    let archive = e.mem.u32(at + 0x14);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_05d0,
        crate::havok::memory_and_packfiles::hkoarchive_callback::writes_the_low_byte(
            e,
            crate::word_as(archive),
            crate::word_as(0x22u32)
        )
    );
    let archive = e.mem.u32(at + 0x14);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_09a0,
        crate::havok::display_streams::hk_oarchive_write64u(
            e,
            crate::word_as(archive),
            u64::from(object)
        )
    );
    let size = e.mem.i32(at + 0x24);
    if size > 0 {
        let index = find_entry(e, at + 0x20, object);
        if index < size {
            swap_remove_entry(e, at + 0x20, index);
        }
    }
    9
}

// Typed from 00ddb770
pub fn hk_inspect_process_write_object(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    class: u32,
    flag: u32,
    visited: u32,
) -> u32 {
    visit_hk_inspect_process_write_object(e, this, object, class, flag, visited)
}

fn visit_hk_inspect_process_write_object(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    class: u32,
    flag: u32,
    visited: u32,
) -> u32 {
    let at = this.addr();
    let recursion = flag & 0xff != 0;
    e.with_stack(4, |e, layout| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_1680,
            crate::havok::lifecycle::hk_structure_layout_hk_structure_layout_ov2(
                e,
                crate::word_as(layout),
                crate::word_as(LAYOUT_RULES)
            )
        );
        // The child list: data, size, capacity word.
        e.with_stack(0xc, |e, children| {
            let list = children.addr();
            e.mem.set_u32(list, 0);
            e.mem.set_u32(list + 4, 0);
            e.mem.set_u32(list + 8, NOT_OWNED);
            let resolved = resolve_class(e, at, object, class);
            if recursion {
                let index = find_entry(e, visited, object);
                let size = e.mem.i32(visited + 4);
                if index < size {
                    empty_array(e, list, 0x18);
                    return 0;
                }
                push_entry(e, visited, object, resolved);
            }
            // The character array the writer fills, and the writer over it.
            e.with_stack(0xc, |e, text| {
                let characters = text.addr();
                e.mem.set_u32(characters, 0);
                e.mem.set_u32(characters + 4, 0);
                e.mem.set_u32(characters + 8, NOT_OWNED);
                e.with_stack(0x14, |e, writer| {
                    typed_call!(
                        FAMILY,
                        0x00cc_06f0,
                        crate::havok::components::hk_array_stream_writer_constructor(
                            e,
                            writer,
                            Ptr::new(characters),
                            1u32
                        )
                    );
                    let written = engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_bd40, crate::havok::memory_and_packfiles::hkobjectserialize_link::write_object(e,crate::word_as(writer),crate::word_as(layout),crate::word_as(object),crate::word_as(0u32),crate::word_as(object),crate::word_as(resolved),crate::word_as(children)); registers writer, layout, object, 0u32, object, resolved, children)
                        .i32();
                    let text_size = e.mem.i32(characters + 4);
                    let result = if written == text_size && written >= 1 {
                        let mut total = (written + 1) as u32;
                        let archive = e.mem.u32(at + 0x14);
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00d6_0960,
                            crate::havok::display_streams::hk_oarchive_write32u(
                                e,
                                crate::word_as(archive),
                                crate::word_as(total)
                            )
                        );
                        let archive = e.mem.u32(at + 0x14);
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_05d0, crate::havok::memory_and_packfiles::hkoarchive_callback::writes_the_low_byte(e,crate::word_as(archive),crate::word_as(0x24u32)));
                        let data = e.mem.u32(characters);
                        let archive = e.mem.u32(at + 0x14);
                        typed_call!(
                            FAMILY,
                            0x00d6_07b0,
                            crate::havok::methods::hk_oarchive_write_raw(
                                e,
                                Ptr::new(archive),
                                Ptr::new(data),
                                text_size as u32
                            )
                        );
                        if recursion && e.mem.i32(list + 4) > 0 {
                            let mut index = 0i32;
                            let mut offset = 0u32;
                            loop {
                                let records = e.mem.u32(list);
                                let child = e.mem.u32(records.wrapping_add(offset) + 8);
                                let child_class = e.mem.u32(records.wrapping_add(offset) + 0x10);
                                let child_flag = (child & 0xffff_ff00) | 1;
                                let sub = engine_core::typed_call!(
                                    crate::havok::FAMILY,
                                    0x00dd_b770,
                                    hk_inspect_process_write_object(
                                        e,
                                        this,
                                        child,
                                        child_class,
                                        child_flag,
                                        visited,
                                    )
                                );
                                total = total.wrapping_add(sub);
                                index += 1;
                                offset = offset.wrapping_add(0x18);
                                if index >= e.mem.i32(list + 4) {
                                    break;
                                }
                            }
                        }
                        total
                    } else {
                        u32::MAX
                    };
                    typed_call!(
                        FAMILY,
                        0x00cc_0780,
                        crate::havok::components::hk_array_stream_writer_destructor(e, writer)
                    );
                    empty_array(e, characters, 1);
                    e.mem.set_u32(characters, 0);
                    e.mem.set_u32(characters + 8, NOT_OWNED);
                    empty_array(e, list, 0x18);
                    result
                })
            })
        })
    })
}
