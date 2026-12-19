use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d472a0
#[allow(clippy::too_many_arguments)] // Preserve the upstream calling convention.
pub fn initialize_class(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    parent: u32,
    size: u32,
    _reserved: u32,
    interfaces: u32,
    enums: u32,
    enum_count: u32,
    members: u32,
    member_count: u32,
    defaults: u32,
    attributes: u32,
    flags: u32,
    version: u32,
) -> Ptr {
    for (offset, word) in (0..48u32).step_by(4).zip([
        name,
        parent,
        size,
        interfaces,
        enums,
        enum_count,
        members,
        member_count,
        defaults,
        attributes,
        flags,
        version,
    ]) {
        e.mem.set_u32(this.addr() + offset, word);
    }
    this
}


// Typed from 00d46cf0
pub fn hk_custom_attributes_get_attribute(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let t = this.addr();
    if e.mem.i32(t + 4) <= 0 {
        return 0;
    }
    let mut index = 0u32;
    loop {
        let data = e.mem.u32(t);
        let entry_name = e.mem.u32(data.wrapping_add(index.wrapping_mul(12)));
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(entry_name),crate::word_as(name)); registers entry_name, name).i32() == 0 {
            let data = e.mem.u32(t);
            return data.wrapping_add(index.wrapping_mul(12)).wrapping_add(4);
        }
        index = index.wrapping_add(1);
        if index as i32 >= e.mem.i32(t + 4) {
            return 0;
        }
    }
}

fn chain_total(e: &mut Engine, this: Ptr, field: u32) -> i32 {
    let t = this.addr();
    let mut total = e.mem.i32(t + field);
    let mut parent = e.mem.u32(t + 4);
    while parent != 0 {
        total = total.wrapping_add(e.mem.i32(parent + field));
        parent = e.mem.u32(parent + 4);
    }
    total
}

// Typed from 00d46de0
pub fn hk_class_get_num_interfaces(e: &mut Engine, this: Ptr) -> i32 {
    chain_total(e, this, 0xc)
}

// Typed from 00d46e30
pub fn enum_count(e: &mut Engine, this: Ptr) -> i32 {
    chain_total(e, this, 0x14)
}

fn chain_record(e: &mut Engine, this: Ptr, index: i32, total: i32, layout: (u32, u32, u32)) -> u32 {
    let (count, array, stride) = layout;
    let t = this.addr();
    let mut rest = index.wrapping_sub(total);
    if t != 0 {
        let mut class = t;
        loop {
            rest = rest.wrapping_add(e.mem.i32(class + count));
            if rest >= 0 {
                return e
                    .mem
                    .u32(class + array)
                    .wrapping_add((rest as u32).wrapping_mul(stride));
            }
            class = e.mem.u32(class + 4);
            if class == 0 {
                break;
            }
        }
    }
    e.mem.u32(t + array)
}

// Typed from 00d46e50
pub fn enum_at(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    let total = typed_call!(
        FAMILY,
        0x00d4_6e30,
        crate::havok::class_metadata::reflection_havok::enum_count(e, this)
    );
    chain_record(e, this, index, total, (0x14, 0x10, 0x14))
}

// Typed from 00d46e90
pub fn enum_named(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let mut index = 0i32;
    if typed_call!(
        FAMILY,
        0x00d4_6e30,
        crate::havok::class_metadata::reflection_havok::enum_count(e, this)
    ) <= 0
    {
        return 0;
    }
    loop {
        let record = typed_call!(
            FAMILY,
            0x00d4_6e50,
            crate::havok::class_metadata::reflection_havok::enum_at(e, this, index)
        );
        let record_name = e.mem.u32(record);
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(record_name),crate::word_as(name)); registers record_name, name).i32() == 0 {
            return record;
        }
        index = index.wrapping_add(1);
        if index
            >= typed_call!(
                FAMILY,
                0x00d4_6e30,
                crate::havok::class_metadata::reflection_havok::enum_count(e, this)
            )
        {
            return 0;
        }
    }
}

// Typed from 00d46f00
pub fn hk_class_get_num_members(e: &mut Engine, this: Ptr) -> i32 {
    chain_total(e, this, 0x1c)
}

// Typed from 00d46f20
pub fn hk_class_get_member(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    let total = typed_call!(
        FAMILY,
        0x00d4_6f00,
        crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e, this)
    );
    chain_record(e, this, index, total, (0x1c, 0x18, 0x18))
}

// Typed from 00d46f90
pub fn declared_member_named(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let mut index = 0i32;
    if typed_call!(
        FAMILY,
        0x00d4_6f70,
        crate::havok::fields::hk_class_get_num_declared_members(e, this)
    ) <= 0
    {
        return 0;
    }
    loop {
        let member = typed_call!(
            FAMILY,
            0x00d4_6f80,
            crate::havok::methods::hk_class_get_declared_member(e, this, index)
        );
        let member_name = e.mem.u32(member);
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(member_name),crate::word_as(name)); registers member_name, name).i32() == 0 {
            return member;
        }
        index = index.wrapping_add(1);
        if index
            >= typed_call!(
                FAMILY,
                0x00d4_6f70,
                crate::havok::fields::hk_class_get_num_declared_members(e, this)
            )
        {
            return 0;
        }
    }
}

// Typed from 00d46fe0
pub fn hk_class_get_member_by_name(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let mut index = 0i32;
    if typed_call!(
        FAMILY,
        0x00d4_6f00,
        crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e, this)
    ) <= 0
    {
        return 0;
    }
    loop {
        let member = typed_call!(
            FAMILY,
            0x00d4_6f20,
            crate::havok::class_metadata::reflection_havok::hk_class_get_member(e, this, index)
        );
        let member_name = e.mem.u32(member);
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(member_name),crate::word_as(name)); registers member_name, name).i32() == 0 {
            return member;
        }
        index = index.wrapping_add(1);
        if index
            >= typed_call!(
                FAMILY,
                0x00d4_6f00,
                crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e, this)
            )
        {
            return 0;
        }
    }
}

// Typed from 00d47030
pub fn hk_class_get_member_index_by_name(e: &mut Engine, this: Ptr, name: u32) -> i32 {
    let mut index = 0i32;
    if typed_call!(
        FAMILY,
        0x00d4_6f00,
        crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e, this)
    ) <= 0
    {
        return -1;
    }
    loop {
        let member = typed_call!(
            FAMILY,
            0x00d4_6f20,
            crate::havok::class_metadata::reflection_havok::hk_class_get_member(e, this, index)
        );
        let member_name = e.mem.u32(member);
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(member_name),crate::word_as(name)); registers member_name, name).i32() == 0 {
            return index;
        }
        index = index.wrapping_add(1);
        if index
            >= typed_call!(
                FAMILY,
                0x00d4_6f00,
                crate::havok::class_metadata::reflection_havok::hk_class_get_num_members(e, this)
            )
        {
            return -1;
        }
    }
}

// Typed from 00d47080
pub fn hk_class_get_declared_member_index_by_name(e: &mut Engine, this: Ptr, name: u32) -> i32 {
    let mut index = 0i32;
    if typed_call!(
        FAMILY,
        0x00d4_6f70,
        crate::havok::fields::hk_class_get_num_declared_members(e, this)
    ) <= 0
    {
        return -1;
    }
    loop {
        let member = typed_call!(
            FAMILY,
            0x00d4_6f80,
            crate::havok::methods::hk_class_get_declared_member(e, this, index)
        );
        let member_name = e.mem.u32(member);
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(member_name),crate::word_as(name)); registers member_name, name).i32() == 0 {
            return index;
        }
        index = index.wrapping_add(1);
        if index
            >= typed_call!(
                FAMILY,
                0x00d4_6f70,
                crate::havok::fields::hk_class_get_num_declared_members(e, this)
            )
        {
            return -1;
        }
    }
}

// Typed from 00d470f0
pub fn hk_class_has_vtable(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    let mut top = this.addr();
    let mut parent = typed_call!(
        FAMILY,
        0x00d4_6d50,
        crate::havok::fields::hk_class_get_parent(e, this)
    );
    while parent != 0 {
        top = parent;
        parent = typed_call!(
            FAMILY,
            0x00d4_6d50,
            crate::havok::fields::hk_class_get_parent(e, Ptr::new(top))
        );
    }
    let flag = e.mem.u32(top + 0xc) != 0;
    e.mem.set_u8(out.addr(), u8::from(flag));
    out.addr()
}

// Typed from 00d47300
pub fn declared_enum_named(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let mut index = 0i32;
    if typed_call!(
        FAMILY,
        0x00d4_6ef0,
        crate::havok::fields::hkclass_read_i32_at_14(e, this)
    ) <= 0
    {
        return 0;
    }
    loop {
        let record = typed_call!(
            FAMILY,
            0x00d4_6ee0,
            crate::havok::methods::hkclass_get_offset(e, this, index)
        );
        let record_name = e.mem.u32(record);
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fa0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_cmp(e,crate::word_as(record_name),crate::word_as(name)); registers record_name, name).i32() == 0 {
            return record;
        }
        index = index.wrapping_add(1);
        if index
            >= typed_call!(
                FAMILY,
                0x00d4_6ef0,
                crate::havok::fields::hkclass_read_i32_at_14(e, this)
            )
        {
            return 0;
        }
    }
}

// Typed from 00d47490
pub fn hk_class_write_signature(e: &mut Engine, this: Ptr, stream: u32) {
    let t = this.addr();
    e.with_stack(0x10, |e, archive| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0830, crate::havok::lifecycle::hk_oarchive_constructor(e,crate::word_as(archive),crate::word_as(stream),crate::word_as(t & 0xffff_ff00)); words archive, stream, t & 0xffff_ff00);
        let word = e.mem.u32(t + 0xc);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0940, crate::havok::display_streams::hk_oarchive_write32(e,crate::word_as(archive),crate::word_as(word)));
        let mut index = 0i32;
        if e.mem.i32(t + 0x14) > 0 {
            loop {
                let enums = e.mem.u32(t + 0x10);
                let record = enums.wrapping_add((index as u32).wrapping_mul(0x14));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00db_7600, crate::havok::class_and_stream_ops::hkclassenum_group::hk_class_enum_write_signature(e,crate::word_as(record),crate::word_as(stream)));
                index += 1;
                if index >= e.mem.i32(t + 0x14) {
                    break;
                }
            }
        }
        let enum_count = e.mem.u32(t + 0x14);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0940, crate::havok::display_streams::hk_oarchive_write32(e,crate::word_as(archive),crate::word_as(enum_count)));
        let mut member_index = 0i32;
        if e.mem.i32(t + 0x1c) > 0 {
            let mut offset = 0u32;
            loop {
                let member = e.mem.u32(t + 0x18).wrapping_add(offset);
                let name = e.mem.u32(member);
                let member_class = e.mem.u32(member + 4);
                let enum_record = e.mem.u32(member + 8);
                let type_word = e.mem.u32(member + 0xc);

                let mut flags = e.mem.u16(member + 0x10);
                let offset_field = e.mem.u16(member + 0x12);
                let array_size = e.mem.u16(member + 0xe);
                let mut type_byte = type_word.to_le_bytes()[0];
                let mut second = if type_byte == 0x18 || type_byte == 0x1f {
                    let subtype = (type_word >> 8) & 0xff;
                    let properties = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_68a0, crate::havok::methods::hk_class_member_get_class_member_type_properties(e,crate::word_as(subtype)); registers subtype).u32();
                    let size = e.mem.u16(properties + 8);
                    flags ^= size.wrapping_mul(8);
                    0
                } else {
                    type_word.to_le_bytes()[1]
                };
                let mut third = 0u32;
                if flags & 0x400 != 0 {
                    flags ^= 0x400;
                    if second != 0 {
                        third = u32::from(second);
                    }
                    second = type_byte;
                    type_byte = 0x13;
                }
                if member_class != 0
                    && e.mem.u8(member + 0xc) != 0x14
                    && e.mem.u8(member + 0xd) != 0x14
                {
                    let mut class = typed_call!(
                        FAMILY,
                        0x00d8_6920,
                        crate::havok::fields::hk_class_member_get_class(e, Ptr::new(member))
                    );
                    while class != 0 {
                        typed_call!(
                            FAMILY,
                            0x00d4_7490,
                            crate::havok::class_metadata::reflection_havok::hk_class_write_signature(e, Ptr::new(class), stream)
                        );
                        class = typed_call!(
                            FAMILY,
                            0x00d4_6d50,
                            crate::havok::fields::hk_class_get_parent(e, Ptr::new(class))
                        );
                    }
                }
                if enum_record != 0 {
                    let enum_record = typed_call!(
                        FAMILY,
                        0x00d8_6930,
                        crate::havok::fields::hkclassmember_read_u32_at_8(e, Ptr::new(member))
                    );
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_7600, crate::havok::class_and_stream_ops::hkclassenum_group::hk_class_enum_write_signature(e,crate::word_as(enum_record),crate::word_as(stream)));
                }
                let length = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10d0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e,crate::word_as(name)); registers name).u32();
                engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_07b0, crate::havok::methods::hk_oarchive_write_raw(e,crate::word_as(archive),crate::word_as(name),crate::word_as(length)));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0900, crate::havok::display_streams::hk_oarchive_write16(e,crate::word_as(archive),crate::word_as(u32::from(type_byte))));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0900, crate::havok::display_streams::hk_oarchive_write16(e,crate::word_as(archive),crate::word_as(u32::from(second))));
                if third != 0 {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0900, crate::havok::display_streams::hk_oarchive_write16(e,crate::word_as(archive),crate::word_as(third)));
                }
                let size_and_flags = u32::from(array_size) | (u32::from(flags) << 16);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0900, crate::havok::display_streams::hk_oarchive_write16(e,crate::word_as(archive),crate::word_as(size_and_flags)));
                let flags_and_offset = u32::from(flags) | (u32::from(offset_field) << 16);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0900, crate::havok::display_streams::hk_oarchive_write16(e,crate::word_as(archive),crate::word_as(flags_and_offset)));
                offset = offset.wrapping_add(0x18);
                member_index += 1;
                if member_index >= e.mem.i32(t + 0x1c) {
                    break;
                }
            }
        }
        let member_count = e.mem.u32(t + 0x1c);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0940, crate::havok::display_streams::hk_oarchive_write32(e,crate::word_as(archive),crate::word_as(member_count)));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0590, crate::havok::lifecycle::hk_oarchive_destructor(e,crate::word_as(archive)));
    });
}
