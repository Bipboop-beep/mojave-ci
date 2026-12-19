use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn sized_by_array(e: &mut Engine, member: u32, element_size: i32) -> u32 {
    let count = typed_call!(
        FAMILY,
        0x00d8_6940,
        crate::havok::methods::hk_class_member_get_cstyle_array_size(e, Ptr::new(member))
    );
    if count != 0 {
        let count = typed_call!(
            FAMILY,
            0x00d8_6940,
            crate::havok::methods::hk_class_member_get_cstyle_array_size(e, Ptr::new(member))
        );
        return count.wrapping_mul(element_size) as u32;
    }
    element_size as u32
}

fn unknown_member_type(e: &mut Engine) -> u32 {
    let broke = e.with_stack(OSTREAM_FRAME, |e, stream| {
        let buffer = stream.addr() + OSTREAM_OBJECT_SIZE;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::methods::hk_err_stream_construct(e, stream, buffer, OSTREAM_BUFFER_SIZE)
        );
        typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::operations::hkostream_query_offset(
                e,
                stream,
                Ptr::new(UNKNOWN_MEMBER_TYPE_MESSAGE)
            )
        );
        let handler: u32 = e.global(ERROR_HANDLER);
        let broke = e
            .vcall(
                handler,
                0xc,
                &args![
                    3u32,
                    UNKNOWN_MEMBER_TYPE_ID,
                    buffer,
                    SOURCE_FILE_NAME,
                    UNKNOWN_MEMBER_TYPE_LINE
                ],
            )
            .u32()
            != 0;
        if !broke {
            typed_call!(
                FAMILY,
                0x00cc_00e0,
                crate::havok::methods::hk_ostream_destruct(e, Ptr::new(stream.addr()))
            );
        }
        broke
    });
    assert!(!broke, "INT3 at 00dc17eb (computeMemberSize)");
    0
}

const ERROR_HANDLER: u32 = 0x0126_8360;

const OSTREAM_BUFFER_SIZE: u32 = 0x200;

const OSTREAM_FRAME: u32 = 0x20c;

const OSTREAM_OBJECT_SIZE: u32 = 0xc;

const SOURCE_FILE_NAME: u32 = 0x010d_6b34;

const UNKNOWN_MEMBER_TYPE_ID: u32 = 0x50a1_8b58;

const UNKNOWN_MEMBER_TYPE_LINE: u32 = 0xc3;

const UNKNOWN_MEMBER_TYPE_MESSAGE: u32 = 0x010d_6b54;

fn type_byte(e: &Engine, member: u32) -> u32 {
    u32::from(e.mem.u8(member.wrapping_add(0xc)))
}

const CAPACITY_MASK: u32 = 0x3fff_ffff;

const EMPTY_ARRAY_CAPACITY: u32 = 0x8000_0000;

fn allocators(e: &mut Engine) -> (u32, u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    (e.mem.u32(router + 0x10), e.mem.u32(router + 0xc))
}

fn round_up(value: i32, alignment: i32) -> i32 {
    let remainder = value % alignment;
    if remainder != 0 {
        value.wrapping_add(alignment.wrapping_sub(remainder))
    } else {
        value
    }
}

// Typed from 00dc1690
pub fn compute_member_size(e: &mut Engine, member: Ptr, rules: Ptr, kind: u32) -> u32 {
    match kind {
        1..=0x12 | 0x18 | 0x1f | 0x20 => engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6980, crate::havok::class_and_stream_ops::hkclassmember_service::hk_class_member_get_size_in_bytes(e,crate::word_as(member)); registers member).i32() as u32,
        0x13 => {
            let sub_type = u32::from(e.mem.u8(member.addr() + 0xd));
            typed_call!(FAMILY, 0x00dc_1690, crate::havok::strings_and_transforms::hkstructurelayout_class_layout::compute_member_size(e, member, rules, sub_type))
        }
        0x14 | 0x15 | 0x1d | 0x1e | 0x21 => {
            let pointer_size = i32::from(e.mem.u8(rules.addr()));
            sized_by_array(e, member.addr(), pointer_size)
        }
        0x16 => 4 + 4 + u32::from(e.mem.u8(rules.addr())),
        0x17 => 0,
        0x19 => {
            let class = typed_call!(
                FAMILY,
                0x00d8_6910,
                crate::havok::fields::hk_class_member_get_struct_class(e, member)
            );
            let object_size = typed_call!(
                FAMILY,
                0x00d4_70d0,
                crate::havok::fields::hk_class_get_object_size(e, Ptr::new(class))
            );
            sized_by_array(e, member.addr(), object_size)
        }
        0x1a => 4 + u32::from(e.mem.u8(rules.addr())),
        0x1b => u32::from(e.mem.u8(rules.addr())) * 2 + 4,
        0x1c => u32::from(e.mem.u8(rules.addr())) * 2,
        _ => unknown_member_type(e),
    }
}

// Typed from 00dc1850
pub fn get_layout_alignment(
    e: &mut Engine,
    member: Ptr,
    member_type: u32,
    pointer_size: i32,
) -> i32 {
    let mut alignment = -1i32;
    if member_type <= 0x21 {
        match member_type {
            0..=0x12 | 0x18 | 0x1f | 0x20 => {
                alignment = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_6a90, crate::havok::class_and_stream_ops::hkclassmember_dispatch::hk_class_member_get_alignment(e,crate::word_as(member)); registers member).i32();
            }
            0x13 => {
                let sub_type = u32::from(e.mem.u8(member.addr() + 0xd));
                alignment = typed_call!(FAMILY, 0x00dc_1850, crate::havok::strings_and_transforms::hkstructurelayout_class_layout::get_layout_alignment(e, member, sub_type, pointer_size));
            }
            0x14 | 0x15 | 0x16 | 0x1a..=0x1e | 0x21 => alignment = pointer_size,
            0x19 => {
                let class = typed_call!(
                    FAMILY,
                    0x00d8_6910,
                    crate::havok::fields::hk_class_member_get_struct_class(e, member)
                );
                let mut largest = 1i32;
                let mut index = 0i32;
                let mut count = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f00, crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e,crate::word_as(Ptr::<()>::new(class))); registers Ptr::<()>::new(class)).i32();
                if count > 0 {
                    loop {
                        let inner = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f20, crate::havok::class_metadata::reflection_havok::hk_class_get_member(e,crate::word_as(Ptr::<()>::new(class)),crate::word_as(index)); registers Ptr::<()>::new(class),
                                index).u32();
                        let inner_type = type_byte(e, inner);
                        let found = typed_call!(FAMILY, 0x00dc_1850, crate::havok::strings_and_transforms::hkstructurelayout_class_layout::get_layout_alignment(
                            e,
                            Ptr::new(inner),
                            inner_type,
                            pointer_size,
                        ));
                        if found > largest {
                            largest = found;
                        }
                        index += 1;
                        count = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f00, crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e,crate::word_as(Ptr::<()>::new(class))); registers Ptr::<()>::new(class)).i32();
                        if index >= count {
                            break;
                        }
                    }
                }
                alignment = largest;
            }
            // `0x17` and anything else in range: no alignment (the -1 stays).
            _ => {}
        }
    }
    let flags = u32::from(e.mem.u16(member.addr() + 0x10)) & 0x180;
    if flags != 0 {
        let minimum = u32::from(flags == 0x100) as i32 * 8 + 8;
        if minimum > alignment {
            alignment = minimum;
        }
    }
    alignment
}

// Typed from 00dc1960
pub fn retarget_class_inplace(e: &mut Engine, class: Ptr, rules: Ptr, map: Ptr, recurse: u32) {
    let (heap_allocator, _) = allocators(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1870,
        crate::havok::matrix_and_memory_ops::hkmap_map_storage::hk_map_base_u32_insert(
            e,
            crate::word_as(map.cast::<()>()),
            crate::word_as(Ptr::<()>::new(heap_allocator)),
            crate::word_as(class.addr()),
            crate::word_as(0u32)
        )
    );
    if recurse != 0 {
        let count = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_6f00, crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e,crate::word_as(class)); registers class).i32();
        for index in 0..count {
            let member = typed_call!(
                FAMILY,
                0x00d4_6f60,
                crate::havok::operations::hk_class_get_member_ov2(e, class, index)
            );
            if e.mem.u32(member + 4) != 0 {
                let struct_class = typed_call!(
                    FAMILY,
                    0x00d8_6910,
                    crate::havok::fields::hk_class_member_get_struct_class(e, Ptr::new(member))
                );
                let slot = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_18f0, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_find_key(e,crate::word_as(map.cast::<()>()),crate::word_as(struct_class)); registers map.cast::<()>(),
                        struct_class).u32() as i32;
                if slot > e.mem.i32(map.addr() + 8) {
                    let struct_class = typed_call!(
                        FAMILY,
                        0x00d8_6910,
                        crate::havok::fields::hk_class_member_get_struct_class(e, Ptr::new(member))
                    );
                    typed_call!(FAMILY, 0x00dc_1960, crate::havok::strings_and_transforms::hkstructurelayout_class_layout::retarget_class_inplace(e, Ptr::new(struct_class), rules, map, recurse));
                }
            }
        }
    }
    e.with_stack(0xc, |e, chain| {
        let chain_address = chain.addr();
        e.mem.set_u32(chain_address, 0);
        e.mem.set_u32(chain_address + 4, 0);
        e.mem.set_u32(chain_address + 8, EMPTY_ARRAY_CAPACITY);
        // The class and its parents, base class first.
        let mut current = class.addr();
        while current != 0 {
            let (_, temp_allocator) = allocators(e);
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), current);
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00d1_0710, crate::dispatch::forward::hkpcontinuoussimulation_forward_array_insert_at(e,crate::word_as(chain.addr()),crate::word_as(temp_allocator),crate::word_as(0u32),crate::word_as(slot.addr())));
            });
            current = typed_call!(FAMILY,0x00d4_6d50, crate::havok::fields::hk_class_get_parent(e, Ptr::new(current)));
        }
        let pointer_size = i32::from(e.mem.u8(rules.addr()));
        let mut offset = 0i32;
        let mut largest = 1i32;
        let mut class_index = 0i32;
        if e.mem.i32(chain_address + 4) > 0 {
            loop {
                let data = e.mem.u32(chain_address);
                let current = e.mem.u32(data + 4 * class_index as u32);
                let mut slot = 0i32;
                let mut slots = typed_call!(FAMILY,0x00d4_6e20, crate::havok::fields::hkclass_read_i32_at_c(e, Ptr::new(current)));
                if slots > 0 {
                    loop {
                        offset = round_up(offset, pointer_size).wrapping_add(pointer_size);
                        if pointer_size > largest {
                            largest = pointer_size;
                        }
                        slot += 1;
                        slots = typed_call!(FAMILY,0x00d4_6e20, crate::havok::fields::hkclass_read_i32_at_c(e, Ptr::new(current)));
                        if slot >= slots {
                            break;
                        }
                    }
                }
                let mut member_index = 0i32;
                let mut declared = typed_call!(FAMILY,0x00d4_6f70, crate::havok::fields::hk_class_get_num_declared_members(e, Ptr::new(current)));
                if declared > 0 {
                    loop {
                        let member = typed_call!(FAMILY,0x00d4_6f80, crate::havok::methods::hk_class_get_declared_member(e, Ptr::new(current), member_index));
                        if offset == 0 && class_index != 0 && e.mem.u8(rules.addr() + 3) == 0 {
                            offset = 1;
                        }
                        let kind = type_byte(e, member);
                        let alignment =
                            typed_call!(FAMILY,0x00dc_1850, crate::havok::strings_and_transforms::hkstructurelayout_class_layout::get_layout_alignment(e, Ptr::new(member), kind, pointer_size));
                        if alignment > largest {
                            largest = alignment;
                        }
                        offset = round_up(offset, alignment);
                        if u32::from(e.mem.u16(member + 0x12)) != offset as u32 {
                            e.mem.set_u16(member + 0x12, u16::from_le_bytes([offset.to_le_bytes()[0],offset.to_le_bytes()[1]]));
                        }
                        let size = typed_call!(FAMILY,0x00dc_1690, crate::havok::strings_and_transforms::hkstructurelayout_class_layout::compute_member_size(e, Ptr::new(member), rules, kind));
                        offset = offset.wrapping_add(size as i32);
                        member_index += 1;
                        declared = typed_call!(FAMILY,0x00d4_6f70, crate::havok::fields::hk_class_get_num_declared_members(e, Ptr::new(current)));
                        if member_index >= declared {
                            break;
                        }
                    }
                }
                let rounded = round_up(offset, largest);
                let object_size = if rounded == 0 { 1 } else { rounded };
                if typed_call!(FAMILY,0x00d4_70d0, crate::havok::fields::hk_class_get_object_size(e, Ptr::new(current))) != object_size {
                    typed_call!(FAMILY,0x00d4_70e0, crate::havok::fields::hkclass_write_i32_at_8(e, Ptr::new(current), object_size));
                }
                if e.mem.u8(rules.addr() + 2) == 0 {
                    offset = rounded;
                }
                class_index += 1;
                if class_index >= e.mem.i32(chain_address + 4) {
                    break;
                }
            }
        }
        let (_, temp_allocator) = allocators(e);
        let capacity_word = e.mem.u32(chain_address + 8);
        e.mem.set_u32(chain_address + 4, 0);
        if (capacity_word as i32) >= 0 {
            let data = e.mem.u32(chain_address);
            e.vcall(
                temp_allocator,
                0x10,
                &args![data, (capacity_word & CAPACITY_MASK).wrapping_mul(4)],
            );
        }
    });
}
