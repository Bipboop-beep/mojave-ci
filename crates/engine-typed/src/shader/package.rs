//! BSShader: package.
use super::FAMILY;
use engine_core::prelude::*;

use engine_core::types::NiTArray;

const SHADER_SETTING_011F91C0: u32 = 0x011f_91c0;

const BYTE_SETTING_011F94A4: u32 = 0x011f_94a4;

const BYTE_SETTING_011F941E: u32 = 0x011f_941e;

const BYTE_SETTING_011F941F: u32 = 0x011f_941f;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const PACKAGE_NAME_FORMAT: u32 = 0x010a_f68c;

const MAP_VTABLE_010ADE18: u32 = 0x010a_de18;

const MAP_VTABLE_010AF6CC: u32 = 0x010a_f6cc;

const MAP_BUCKETS: u32 = 0x25;

const MAP_BUCKET_BYTES: u32 = 0x94;

const PACKAGE_VERSION: u32 = 100;

const PACKAGE_HEADER_BYTES: u32 = 0xc;

const MAP_VTABLE_010AF6B0: u32 = 0x010a_f6b0;

use super::bs_shader::pass_render_state;
// Typed from 00b7fa40
pub fn init_entry(e: &mut Engine, this: Ptr, name: u32, data: u32, size: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 0x100, size);
    if size != 0 && data != 0 {
        let copy = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
        let size = e.mem.u32(base + 0x100);
        e.mem.set_u32(base + 0x104, copy);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(copy),
                crate::word_as(data),
                crate::word_as(size)
            )
        );
    } else {
        e.mem.set_u32(base + 0x104, 0);
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(base), 0, 0x100)
    );
    if name != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_65a6,
            crate::crt::string_b::strcpy_s(e, crate::word_as(base), 0x100, crate::word_as(name))
        );
    }
    this
}

// Typed from 00b7fac0
pub fn lookup(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let map = this.addr().wrapping_add(8);
    e.with_stack(4, |e, result| {
        let result = result.addr();
        e.mem.set_u32(result, 0);
        typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(
                e,
                crate::word_as(map),
                crate::word_as(name),
                crate::word_as(result)
            )
        );
        e.mem.u32(result)
    })
}

// Typed from 00b7faf0
pub fn index(e: &mut Engine) -> u32 {
    let refine = |e: &Engine, plain: u32, base: u32| -> u32 {
        if e.global::<u8>(BYTE_SETTING_011F941E) == 0 {
            plain
        } else {
            base + u32::from(e.global::<u8>(BYTE_SETTING_011F941F) != 0)
        }
    };
    match e.global::<u32>(SHADER_SETTING_011F91C0).wrapping_sub(1) {
        0 => 1,
        1 => 2,
        2 => 5,
        3 => 8,
        4 => {
            if e.global::<u8>(BYTE_SETTING_011F94A4) == 0 {
                refine(e, 3, 0xa)
            } else {
                refine(e, 4, 0xc)
            }
        }
        5 => {
            if e.global::<u8>(BYTE_SETTING_011F94A4) == 0 {
                refine(e, 6, 0xe)
            } else {
                refine(e, 7, 0x10)
            }
        }
        6 => refine(e, 9, 0x12),
        _ => 0,
    }
}

// Typed from 00b7fbe0
pub fn destroy_base(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    e.mem.set_u32(base, MAP_VTABLE_010AF6B0);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            crate::word_as(base)
        )
    );
    e.mem.set_u32(base, MAP_VTABLE_010ADE18);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            crate::word_as(base)
        )
    );
    let buckets = e.mem.u32(base.wrapping_add(8));
    typed_call!(crate::dispatch::FAMILY, 0x00aa_10f0, crate::dispatch::object_callbacks::release(e, crate::word_as(buckets)); registers buckets).u32()
}

// Typed from 00b7fc50
pub fn destroy_map(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    e.mem.set_u32(base, MAP_VTABLE_010AF6CC);
    if e.mem.u8(base.wrapping_add(0x10)) != 0 && e.mem.u32(base.wrapping_add(4)) != 0 {
        let mut index = 0u32;
        loop {
            let buckets = e.mem.u32(base.wrapping_add(8));
            let mut entry = e.mem.u32(buckets.wrapping_add(index.wrapping_mul(4)));
            while entry != 0 {
                let key = e.mem.u32(entry.wrapping_add(4));
                entry = e.mem.u32(entry);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00aa_10f0,
                    crate::dispatch::object_callbacks::release(e, crate::word_as(key))
                );
            }
            index = index.wrapping_add(1);
            if index >= e.mem.u32(base.wrapping_add(4)) {
                break;
            }
        }
    }
    typed_call!(
        FAMILY,
        0x00b7_fbe0,
        crate::shader::package::destroy_base(e, crate::word_as(base))
    )
}

// Typed from 00b7fce0
pub fn keys_equal(e: &mut Engine, _this: Ptr, key1: u32, key2: u32) -> bool {
    u32::from_ne_bytes(
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1360,
            crate::crt::ni_system::ni_stricmp(e, crate::word_as(key1), crate::word_as(key2))
        )
        .to_ne_bytes(),
    ) == 0
}

// Typed from 00b7fd00
pub fn delete_base(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(FAMILY, 0x00b7_fbe0, destroy_base(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00b7fd20
pub fn delete_map(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(FAMILY, 0x00b7_fc50, destroy_map(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00b7fd50
pub fn destroy(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    for offset in [0u32, 4] {
        let block = e.mem.u32(base.wrapping_add(offset));
        if block != 0 {
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, block]);
            e.mem.set_u32(base.wrapping_add(offset), 0);
        }
    }
    typed_call!(
        FAMILY,
        0x00b7_fc50,
        crate::shader::package::destroy_map(e, crate::word_as(base.wrapping_add(8)))
    )
}

// Typed from 00b7fd90
pub fn append(e: &mut Engine, this: Ptr, name: u32, data: u32, size: u32) {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x108u32])
        .u32();
    let entry = if block != 0 {
        typed_call!(
            FAMILY,
            0x00b7_fa40,
            init_entry(e, Ptr::new(block), name, data, size)
        )
        .addr()
    } else {
        0
    };
    let array: Ptr<NiTArray> = this.cast();
    let index = u32::from(e.get(array, NiTArray::m_usSize));
    let capacity = u32::from(e.get(array, NiTArray::m_usMaxSize));
    e.with_stack(4, |e, element| {
        e.mem.set_u32(element.addr(), entry);
        if index >= capacity {
            let grow = u32::from(e.get(array, NiTArray::m_usGrowBy));
            typed_call!(
                crate::nimain::FAMILY,
                0x00a9_0180,
                crate::nimain::old_screen_space::element_array_set_size(
                    e,
                    crate::word_as(this),
                    crate::word_as(grow.wrapping_add(index))
                )
            );
        }
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(this),
                crate::word_as(index),
                crate::word_as(element)
            )
        );
    });
}

// Typed from 00b7fe40
pub fn load(e: &mut Engine, this: Ptr, name: Ptr) -> bool {
    let base = this.addr();
    let mut loaded = false;
    if name.is_null() {
        return loaded;
    }
    let file = typed_call!(
        crate::archives::FAMILY,
        0x00af_df00,
        crate::archives::finder::get_file(e, crate::word_as(name), 0, 0)
    );
    if file == 0 {
        return loaded;
    }
    e.vcall(file, 0x20, &args![0u32, 0u32]);
    e.with_stack(PACKAGE_HEADER_BYTES + 4, |e, header| {
        let header = header.addr();
        let argument_slot = header.wrapping_add(PACKAGE_HEADER_BYTES);
        e.mem.set_u32(argument_slot, 1);
        let read = e.mem.u32(file.wrapping_add(8));
        let got = e
            .call(
                read,
                &args![file, header, PACKAGE_HEADER_BYTES, argument_slot, 1u32],
            )
            .u32();
        let position = e.mem.u32(file.wrapping_add(4)).wrapping_add(got);
        e.mem.set_u32(file.wrapping_add(4), position);
        if got == PACKAGE_HEADER_BYTES && e.mem.u32(header) == PACKAGE_VERSION {
            let size = e.mem.u32(header.wrapping_add(8));
            let contents = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
            e.mem.set_u32(base.wrapping_add(4), contents);
            let read = typed_call!(
                crate::forms::FAMILY,
                0x0046_2d80,
                crate::forms::file_records::tesdatahandler_update_frame_bytes(
                    e,
                    crate::word_as(file),
                    crate::word_as(contents),
                    crate::word_as(size)
                )
            );
            if read == size {
                let mut record = e.mem.u32(base.wrapping_add(4));
                loaded = true;
                let shaders = e.mem.u32(header.wrapping_add(4));
                if shaders != 0 {
                    let mut index = 0u32;
                    loop {
                        typed_call!(
                            crate::dispatch::FAMILY,
                            0x00a6_42a0,
                            crate::dispatch::object_callbacks::set_at_update_allocate_node(
                                e,
                                crate::word_as(base.wrapping_add(8)),
                                crate::word_as(record),
                                crate::word_as(record)
                            )
                        );
                        let length = e.mem.u32(record.wrapping_add(0x100));
                        index = index.wrapping_add(1);
                        record = record.wrapping_add(length).wrapping_add(0x104);
                        if index >= e.mem.u32(header.wrapping_add(4)) {
                            break;
                        }
                    }
                }
            } else {
                let contents = e.mem.u32(base.wrapping_add(4));
                e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, contents]);
                e.mem.set_u32(base.wrapping_add(4), 0);
            }
        }
    });
    e.vcall(file, 0, &args![1u32]);
    loaded
}

// Typed from 00b7ff40
pub fn construct(e: &mut Engine, this: Ptr, index: i32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(8), MAP_VTABLE_010ADE18);
    e.mem.set_u32(base.wrapping_add(0xc), MAP_BUCKETS);
    e.mem.set_u32(base.wrapping_add(0x14), 0);
    let buckets = typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(MAP_BUCKET_BYTES))
    )
    .addr();
    let count = e.mem.u32(base.wrapping_add(0xc));
    e.mem.set_u32(base.wrapping_add(0x10), buckets);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(buckets),
            0,
            crate::word_as(count.wrapping_mul(4))
        )
    );
    e.mem.set_u8(base.wrapping_add(0x18), 1);
    e.mem.set_u32(base.wrapping_add(8), MAP_VTABLE_010AF6CC);
    e.mem.set_u32(base.wrapping_add(4), 0);
    e.mem.set_u32(base, 0);
    if index > 0 {
        e.with_stack(100, |e, buffer| {
            typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![buffer, 100u32, PACKAGE_NAME_FORMAT, index]); words buffer, 100u32, PACKAGE_NAME_FORMAT, index);

            let size = u32::try_from(e.mem.cstr(buffer.addr()).len()).unwrap().wrapping_add(1);
            let name = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
            e.mem.set_u32(base, name);
            typed_call!(crate::crt::FAMILY, 0x00ec_65a6, crate::crt::string_b::strcpy_s(e, crate::word_as(name), crate::word_as(size), crate::word_as(buffer)));
        });
    }
    this
}

// Typed from 00b80040
pub fn set_blend(
    e: &mut Engine,
    this: Ptr,
    source_blend: u32,
    destination_blend: u32,
    _unused_3: u32,
) {
    pass_render_state(e, this.addr(), 0x13, source_blend);
    pass_render_state(e, this.addr(), 0x14, destination_blend);
}
