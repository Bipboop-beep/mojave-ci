//! `NiDX9IndexBufferManager` and its index buffer maps (`run_00e8f190`, `gamebryo-063`, 12
//! functions).

use super::d3d_geometry_buffers::{construct_map, delete_map, destruct_map, map_first, map_next};
use super::d3d_shader_factory::map_remove_all;
use super::dx9_renderer::report_message;
use crate::nimain::helpers::{
    low_u16, ni_new, ni_sized_delete, INTERLOCKED_DECREMENT, INTERLOCKED_INCREMENT,
    NI_REF_OBJECT_VTABLE, REF_OBJECT_COUNT,
};
use engine_core::native_draw::{self, NewBuffer};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_DX9_INDEX_BUFFER_MANAGER_VTABLE: u32 = 0x010f_02f0;
const IB_MAP_BASE_VTABLE: u32 = 0x010f_02b0;
const IB_MAP_VTABLE: u32 = 0x010f_02d0;

const CREATE_INDEX_BUFFER_FAILED: u32 = 0x010f_0184;
const PACK_CREATE_FAILED: u32 = 0x010f_01b8;
const PACK_LOCK_FAILED: u32 = 0x010e_ddd0;
const POINT_CONNECTIVITY_FAILED: u32 = 0x010f_0200;
const LINE_CONNECTIVITY_FAILED: u32 = 0x010f_0258;

const FORMAT_INDEX16: u32 = 0x65;
const RESOURCE_INDEX_BUFFER: u32 = 7;
const SLOT_COM_ADD_REF: u32 = 4;
const SLOT_COM_RELEASE: u32 = 8;
const SLOT_DEVICE_SET_INDICES: u32 = 0x1a0;

const FIELD_DEVICE: u32 = 0x08;
const FIELD_TEMP_POINT_IB: u32 = 0x0c;
const FIELD_TEMP_POINT_SIZE: u32 = 0x10;
const FIELD_TEMP_LINE_IB: u32 = 0x14;
const FIELD_TEMP_LINE_SIZE: u32 = 0x18;
const INDEX_BUFFER_MAPS: [u32; 3] = [0x1c, 0x2c, 0x3c];

const MANAGER_SIZE: u32 = 0x4c;
const IB_INFO_SIZE: u32 = 0x1c;
const IB_ENTRY_SIZE: u32 = 0x38;
const IB_INFO_SLOTS: u32 = 5;
const DESC_WORDS: u32 = 5;
const DESC_BYTES: u32 = DESC_WORDS * 4;
const QUAD_INDEX_BYTES: u32 = 12;

fn index_buffer_fits(e: &mut Engine, buffer: u32, usage: u32, pool: u32, size: u32) -> bool {
    e.with_stack(DESC_BYTES, |e, desc| {
        let desc = desc.addr();
        for word in 0..DESC_WORDS {
            e.mem.set_u32(desc + 4 * word, 0);
        }
        if native_draw::buffer_desc(e, buffer, desc).i32() < 0 {
            return false;
        }
        let fits = e.mem.u32(desc) == FORMAT_INDEX16
            && e.mem.u32(desc + 4) == RESOURCE_INDEX_BUFFER
            && e.mem.u32(desc + 8) == usage
            && e.mem.u32(desc + 0xc) == pool
            && e.mem.u32(desc + 0x10) >= size;
        if !fits {
            native_draw::release(e, buffer);
        }
        fits
    })
}

fn free_ib_info(e: &mut Engine, record: u32) {
    for slot in 0..IB_INFO_SLOTS {
        let entry = e.mem.u32(record.wrapping_add(8 + 4 * slot));
        if entry == 0 {
            continue;
        }
        let held = e.mem.u32(entry.wrapping_add(0x20));
        if held != 0 {
            native_draw::release(e, held);
        }
        typed_call!(
            super::FAMILY,
            0x00e9_5b80,
            super::d3d_renderer_helpers::vb_entry_cleanup(e, Ptr::new(entry))
        );
        ni_sized_delete(e, entry, IB_ENTRY_SIZE);
    }
    ni_sized_delete(e, record, IB_INFO_SIZE);
}

// Typed from 00e8f190
pub fn create_index_buffer(
    e: &mut Engine,
    this: Ptr,
    length: u32,
    usage: u32,
    format: u32,
    pool: u32,
    desc: u32,
) -> u32 {
    let device = e.mem.u32(this.addr().wrapping_add(FIELD_DEVICE));
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        let result = native_draw::make_buffer(
            e,
            device,
            NewBuffer {
                index: true,
                length,
                usage,
                format,
                pool,
                shared: 0,
            },
            slot.addr(),
        )
        .i32();
        if result < 0 {
            report_message(e, CREATE_INDEX_BUFFER_FAILED);
            return 0;
        }
        let buffer = e.mem.u32(slot.addr());
        if desc != 0 {
            native_draw::buffer_desc(e, buffer, desc);
        }
        e.mem.u32(slot.addr())
    })
}

// Typed from 00e8f200
#[allow(clippy::too_many_arguments)]
pub fn pack_buffer(
    e: &mut Engine,
    this: Ptr,
    indices: u32,
    count: u32,
    capacity: u32,
    reuse: u32,
    length_out: Ptr,
    pool: u32,
    usage: u32,
) -> u32 {
    let device = e.mem.u32(this.addr().wrapping_add(FIELD_DEVICE));
    if device == 0 || indices == 0 {
        return 0;
    }
    let length = capacity.wrapping_add(capacity);
    let bytes = count.wrapping_add(count);
    let reused = reuse != 0
        && e.with_stack(DESC_BYTES, |e, desc| {
            let desc = desc.addr();
            if native_draw::buffer_desc(e, reuse, desc).i32() < 0 {
                return false;
            }
            e.mem.u32(desc) == FORMAT_INDEX16
                && e.mem.u32(desc + 4) == RESOURCE_INDEX_BUFFER
                && e.mem.u32(desc + 8) == usage
                && e.mem.u32(desc + 0xc) == pool
                && e.mem.u32(desc + 0x10) >= length
        });
    let buffer = if reused {
        reuse
    } else {
        let made = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), 0);
            let device = e.mem.u32(this.addr().wrapping_add(FIELD_DEVICE));
            let result = native_draw::make_buffer(
                e,
                device,
                NewBuffer {
                    index: true,
                    length,
                    usage,
                    format: FORMAT_INDEX16,
                    pool,
                    shared: 0,
                },
                slot.addr(),
            )
            .i32();
            if result < 0 {
                report_message(e, CREATE_INDEX_BUFFER_FAILED);
                return 0;
            }
            e.mem.u32(slot.addr())
        });
        if made == 0 {
            report_message(e, PACK_CREATE_FAILED);
            return 0;
        }
        e.mem.set_u32(length_out.addr(), length);
        made
    };
    if bytes != 0 {
        let locked = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), 0);
            let result = native_draw::lock(e, buffer, 0, bytes, slot.addr(), 0).i32();
            if result < 0 {
                return false;
            }
            let data = e.mem.u32(slot.addr());
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_44d0,
                crate::crt::mem::memcpy(e, data, indices, bytes)
            );
            true
        });
        if locked {
            native_draw::unlock(e, buffer);
            return buffer;
        }
        report_message(e, PACK_LOCK_FAILED);
        native_draw::unlock(e, buffer);
        native_draw::release(e, buffer);
    }
    buffer
}

// Typed from 00e8f360
pub fn resize_temp_point_connectivity(
    e: &mut Engine,
    this: Ptr,
    needed: u32,
    quads: u32,
    refill: u8,
    usage: u32,
    pool: u32,
) -> u32 {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(FIELD_DEVICE)) == 0 || needed == 0 {
        return 0;
    }
    let size = quads.wrapping_mul(QUAD_INDEX_BYTES);
    let kept = e.mem.u32(base.wrapping_add(FIELD_TEMP_POINT_IB));
    let mut buffer = 0u32;
    if kept != 0 {
        let fits = index_buffer_fits(e, kept, usage, pool, needed.wrapping_mul(QUAD_INDEX_BYTES));
        if fits {
            if refill == 0 {
                return kept;
            }
            buffer = kept;
        }
    }
    e.with_stack(4, |e, out| {
        let out = out.addr();
        if buffer == 0 {
            let device = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
            e.mem.set_u32(out, 0);
            let result = native_draw::make_buffer(
                e,
                device,
                NewBuffer {
                    index: true,
                    length: size,
                    usage,
                    format: FORMAT_INDEX16,
                    pool,
                    shared: 0,
                },
                out,
            )
            .i32();
            if result < 0 {
                report_message(e, CREATE_INDEX_BUFFER_FAILED);
                e.mem.set_u32(out, 0);
                buffer = 0;
            } else {
                buffer = e.mem.u32(out);
            }
            if buffer == 0 {
                report_message(e, POINT_CONNECTIVITY_FAILED);
                return 0;
            }
        }
        e.mem.set_u32(out, 0);
        let result = native_draw::lock(e, buffer, 0, size, out, 0).i32();
        if result < 0 {
            report_message(e, PACK_LOCK_FAILED);
            native_draw::unlock(e, buffer);
            native_draw::release(e, buffer);
            e.mem.set_u32(base.wrapping_add(FIELD_TEMP_POINT_IB), 0);
            e.mem
                .set_u32(base.wrapping_add(FIELD_TEMP_POINT_SIZE), size);
            return 0;
        }
        let mut at = e.mem.u32(out);
        let mut first = 0u32;
        for _ in 0..quads {
            let index = first & 0xffff;
            for value in [index, index + 1, index + 2, index, index + 2, index + 3] {
                e.mem.set_u16(at, low_u16(value));
                at = at.wrapping_add(2);
            }
            first = first.wrapping_add(4);
        }
        native_draw::unlock(e, buffer);
        e.mem
            .set_u32(base.wrapping_add(FIELD_TEMP_POINT_IB), buffer);
        e.mem
            .set_u32(base.wrapping_add(FIELD_TEMP_POINT_SIZE), size);
        buffer
    })
}

// Typed from 00e8f520
pub fn resize_temp_line_connectivity(
    e: &mut Engine,
    this: Ptr,
    count: u32,
    flags: u32,
    indices: Ptr,
    usage: u32,
    pool: u32,
) -> u32 {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(FIELD_DEVICE)) == 0 || count == 0 || flags == 0 {
        return 0;
    }
    let size = count.wrapping_mul(4).wrapping_add(4);
    let kept = e.mem.u32(base.wrapping_add(FIELD_TEMP_LINE_IB));
    let mut buffer = 0u32;
    if kept != 0 && index_buffer_fits(e, kept, usage, pool, size) {
        buffer = kept;
    }
    if buffer == 0 {
        buffer = typed_call!(
            super::FAMILY,
            0x00e8_f190,
            create_index_buffer(e, this, size, usage, FORMAT_INDEX16, pool, 0)
        );
        if buffer == 0 {
            report_message(e, LINE_CONNECTIVITY_FAILED);
            return 0;
        }
    }
    let result = e.with_stack(4, |e, out| {
        let out = out.addr();
        e.mem.set_u32(indices.addr(), 0);
        e.mem.set_u32(out, 0);
        let locked = native_draw::lock(e, buffer, 0, size, out, 0).i32();
        if locked < 0 {
            report_message(e, PACK_LOCK_FAILED);
            native_draw::unlock(e, buffer);
            native_draw::release(e, buffer);
            return 0;
        }
        let mut at = e.mem.u32(out);
        let last = count.wrapping_sub(1);
        let mut flag = flags;
        let mut vertex = 0u32;
        let raise = |e: &mut Engine| {
            let value = e.mem.u32(indices.addr()).wrapping_add(2);
            e.mem.set_u32(indices.addr(), value);
        };
        while vertex < last {
            if e.mem.u8(flag) != 0 {
                let index = vertex & 0xffff;
                e.mem.set_u16(at, low_u16(index));
                e.mem.set_u16(at.wrapping_add(2), low_u16(index + 1));
                at = at.wrapping_add(4);
                raise(e);
            }
            flag = flag.wrapping_add(1);
            vertex += 1;
        }
        if e.mem.u8(flag) != 0 {
            e.mem.set_u16(at, low_u16(last));
            e.mem.set_u16(at.wrapping_add(2), 0);
            raise(e);
        }
        native_draw::unlock(e, buffer);
        buffer
    });
    e.mem.set_u32(base.wrapping_add(FIELD_TEMP_LINE_IB), result);
    e.mem.set_u32(base.wrapping_add(FIELD_TEMP_LINE_SIZE), size);
    result
}

// Typed from 00e8f6d0
pub fn destroy_default_buffers(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let map = base.wrapping_add(INDEX_BUFFER_MAPS[0]);
    let first = map_first(e, map);
    e.with_stack(0xc, |e, words| {
        let iterator = words.addr();
        let key = iterator + 4;
        let value = iterator + 8;
        e.mem.set_u32(iterator, first);
        while e.mem.u32(iterator) != 0 {
            engine_core::typed_call!(
                crate::misc_arrays::FAMILY,
                0x00b5_7f20,
                crate::misc_arrays::arrays::next_word(e, map, iterator, key, value)
            );
            let record = e.mem.u32(value);
            if record != 0 {
                free_ib_info(e, record);
            }
        }
    });
    map_remove_all(e, map);
    for offset in [FIELD_TEMP_POINT_IB, FIELD_TEMP_LINE_IB] {
        let buffer = e.mem.u32(base.wrapping_add(offset));
        if buffer != 0 {
            native_draw::release(e, buffer);
            e.mem.set_u32(base.wrapping_add(offset), 0);
        }
    }
}

// Typed from 00e8f7c0
pub fn ib_map_base_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[IB_MAP_BASE_VTABLE])
}

// Typed from 00e8f800
pub fn ib_map_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[IB_MAP_VTABLE, IB_MAP_BASE_VTABLE])
}

// Typed from 00e8f840
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, NI_DX9_INDEX_BUFFER_MANAGER_VTABLE);
    for offset in INDEX_BUFFER_MAPS {
        let map = base.wrapping_add(offset);
        let mut item = map_first(e, map);
        while item != 0 {
            let info = e.mem.u32(item.wrapping_add(8));
            let following = map_next(e, map, item);
            if info != 0 {
                free_ib_info(e, info);
            }
            item = following;
        }
    }
    for offset in INDEX_BUFFER_MAPS {
        map_remove_all(e, base.wrapping_add(offset));
    }
    let device = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
    e.vcall(device, SLOT_DEVICE_SET_INDICES, &args![0u32]);
    for offset in [FIELD_TEMP_POINT_IB, FIELD_TEMP_LINE_IB] {
        let held = e.mem.u32(base.wrapping_add(offset));
        if held != 0 {
            native_draw::release(e, held);
        }
    }
    let device = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
    if device != 0 {
        e.vcall(device, SLOT_COM_RELEASE, &args![]);
        e.mem.set_u32(base.wrapping_add(FIELD_DEVICE), 0);
    }
    for offset in [
        INDEX_BUFFER_MAPS[2],
        INDEX_BUFFER_MAPS[1],
        INDEX_BUFFER_MAPS[0],
    ] {
        destruct_map(
            e,
            base.wrapping_add(offset),
            IB_MAP_VTABLE,
            IB_MAP_BASE_VTABLE,
        );
    }
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
}

// Typed from 00e8fa80
pub fn find_or_create_ib_info(
    e: &mut Engine,
    this: Ptr,
    usage: u32,
    format: u32,
    pool: u32,
) -> u32 {
    let key = (usage << 16) | format;
    let offset = match pool {
        0 => INDEX_BUFFER_MAPS[0],
        1 => INDEX_BUFFER_MAPS[1],
        2 => INDEX_BUFFER_MAPS[2],
        _ => return 0,
    };
    let map = this.addr().wrapping_add(offset);
    let found = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        if engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(key), crate::word_as(slot)); registers map, key, slot).u8() != 0 {
            Some(e.mem.u32(slot.addr()))
        } else {
            None
        }
    });
    if let Some(block) = found {
        return block;
    }
    let block = ni_new(e, IB_INFO_SIZE);
    e.mem.set_u32(block, 0);
    e.mem.set_u8(block.wrapping_add(4), 0);
    for slot in 0..IB_INFO_SLOTS {
        e.mem.set_u32(block.wrapping_add(8 + 4 * slot), 0);
    }
    e.mem.set_u32(block, key);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b5_7ea0,
        crate::dispatch::object_callbacks::set_at_initialize_slot(e, Ptr::new(map), key, block)
    );
    block
}

// Typed from 00e8fb20
pub fn construct(e: &mut Engine, this: Ptr, device: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(base.wrapping_add(4), 0);
    e.call(INTERLOCKED_INCREMENT, &args![REF_OBJECT_COUNT]);
    e.mem.set_u32(base, NI_DX9_INDEX_BUFFER_MANAGER_VTABLE);
    for offset in INDEX_BUFFER_MAPS {
        construct_map(
            e,
            base.wrapping_add(offset),
            IB_MAP_BASE_VTABLE,
            IB_MAP_VTABLE,
        );
    }
    e.mem.set_u32(base.wrapping_add(FIELD_DEVICE), device);
    e.vcall(device, SLOT_COM_ADD_REF, &args![]);
    for offset in [
        FIELD_TEMP_POINT_IB,
        FIELD_TEMP_POINT_SIZE,
        FIELD_TEMP_LINE_IB,
        FIELD_TEMP_LINE_SIZE,
    ] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    for offset in INDEX_BUFFER_MAPS {
        map_remove_all(e, base.wrapping_add(offset));
    }
    this
}

// Typed from 00e8fc30
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00e8_f840, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), MANAGER_SIZE);
    }
    this
}

// Typed from 00e8fc50
pub fn get_index_buffer(
    e: &mut Engine,
    this: Ptr,
    length: u32,
    usage: u32,
    format: u32,
    pool: u32,
) -> u32 {
    if e.mem.u32(this.addr().wrapping_add(FIELD_DEVICE)) == 0 {
        return 0;
    }
    let mut answer = 0;
    let info = typed_call!(
        super::FAMILY,
        0x00e8_fa80,
        find_or_create_ib_info(e, this, usage, format, pool)
    );
    if info == 0 {
        return answer;
    }
    let index = e.mem.u8(info.wrapping_add(4));
    let mut entry = e.mem.u32(info.wrapping_add(8 + 4 * u32::from(index)));
    if entry != 0 {
        if e.mem.u32(entry.wrapping_add(0x14)) > length {
            let held = e.mem.u32(entry.wrapping_add(0x20));
            native_draw::release(e, held);
            e.mem.set_u32(entry.wrapping_add(0x20), 0);
        } else {
            answer = e.mem.u32(entry.wrapping_add(0x20));
            e.mem.set_u8(info.wrapping_add(4), index.wrapping_add(1));
        }
    } else {
        let block = ni_new(e, IB_ENTRY_SIZE);
        entry = if block != 0 {
            typed_call!(
                super::FAMILY,
                0x00e9_5b60,
                super::d3d_renderer_helpers::vb_entry_construct(e, Ptr::new(block))
            );
            block
        } else {
            0
        };
        e.mem.set_u32(entry.wrapping_add(8), pool);
        e.mem.set_u32(entry.wrapping_add(0xc), usage);
        e.mem.set_u32(entry.wrapping_add(4), 4);
        e.mem.set_u32(entry.wrapping_add(0x14), length);
        e.mem.set_u32(entry.wrapping_add(0x18), format);
        e.mem.set_u32(entry.wrapping_add(0x1c), 0);
        e.mem.set_u32(entry.wrapping_add(0x20), 0);
    }
    if e.mem.u32(entry.wrapping_add(0x20)) == 0 {
        let buffer = typed_call!(
            super::FAMILY,
            0x00e8_f190,
            create_index_buffer(
                e,
                this,
                length,
                usage,
                format,
                pool,
                entry.wrapping_add(0x24)
            )
        );
        e.mem.set_u32(entry.wrapping_add(0x20), buffer);
        e.mem.set_u32(entry.wrapping_add(0x14), length);
        e.mem.set_u32(entry.wrapping_add(0x18), format);
        e.mem.set_u32(entry.wrapping_add(0x1c), 0);
        let index = e.mem.u8(info.wrapping_add(4)).wrapping_add(1);
        e.mem.set_u8(info.wrapping_add(4), index);
        answer = buffer;
    }
    if e.mem.u8(info.wrapping_add(4)) == 5 {
        e.mem.set_u8(info.wrapping_add(4), 0);
    }
    answer
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00e8_f190,
            create_index_buffer(Ptr, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e8_f200,
            pack_buffer(Ptr, u32, u32, u32, u32, Ptr, u32, u32) -> u32
        ),
        entry!(
            0x00e8_f360,
            resize_temp_point_connectivity(Ptr, u32, u32, u8, u32, u32) -> u32
        ),
        entry!(
            0x00e8_f520,
            resize_temp_line_connectivity(Ptr, u32, u32, Ptr, u32, u32) -> u32
        ),
        entry!(0x00e8_f6d0, destroy_default_buffers(Ptr)),
        entry!(0x00e8_f7c0, ib_map_base_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e8_f800, ib_map_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e8_f840, destruct(Ptr)),
        entry!(
            0x00e8_fa80,
            find_or_create_ib_info(Ptr, u32, u32, u32) -> u32
        ),
        entry!(0x00e8_fb20, construct(Ptr, u32) -> Ptr),
        entry!(0x00e8_fc30, deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x00e8_fc50,
            get_index_buffer(Ptr, u32, u32, u32, u32) -> u32
        ),
    ]
}
