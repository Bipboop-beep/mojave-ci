//! `NiDX9SystemDesc`, `NiDX9AdapterDesc`, `NiDX9DeviceDesc`, `NiDX9PixelFormat`,
//! `NiD3DDefaultShader` texture stage setup, and render-target helpers (`gamebryo-061`, 33
//! functions: `run_00e7a640` 5, `run_00e7acb0` 2, `run_00e7af60` 5, `run_00e7b200` 8,
//! `run_00e7bcd0` 5, `run_00e7ca20` 2, `run_00e7cc50` 6).

use super::d3d_geometry_buffers::{construct_map, delete_map, destruct_map, map_first, map_next};
use super::d3d_shader_declaration::{bits_to_i32, i32_to_bits, packer_array_delete_with};
use crate::nimain::helpers::{low_u16, ni_alloc, ni_free, ni_new, ni_sized_delete};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MAP_GET_AT: u32 = 0x00a5_3c30;

const OUTER_TABLE_GLOBAL: u32 = 0x0126_f550;
const DEPTH_FORMATS_GLOBAL: u32 = 0x011b_f140;
const NODE_POOL_LOCK: u32 = 0x011c_5f80;
const NODE_POOL_LOCK_COUNT: u32 = 0x011c_5f84;
const NODE_POOL_FREE_LIST: u32 = 0x011c_5f58;
const CURRENT_PASS_GLOBAL: u32 = 0x0126_f74c;
const TARGETS_GLOBAL: u32 = 0x0126_f580;
const DEPTH_TARGET_GLOBAL: u32 = 0x0126_f590;
const BUFFER_DATA_RTTI: u32 = 0x0126_f59c;

const PACKER_PART_VTABLE: u32 = 0x010e_e8a0;
const PACKER_PART_BASE_VTABLE: u32 = 0x010e_e890;
const OUTER_TABLE_VTABLE: u32 = 0x010e_e898;
const RT_MAP_BASE_VTABLE: u32 = 0x010e_ec54;
const RT_MAP_VTABLE: u32 = 0x010e_ec7c;
const MODE_ARRAY_BASE_VTABLE: u32 = 0x010e_ec74;
const MODE_ARRAY_VTABLE: u32 = 0x010e_ec9c;
const ADAPTER_ARRAY_VTABLE: u32 = 0x010e_ec4c;
const DEFAULT_SHADER_VTABLE: u32 = 0x010e_ecac;

const PACKER_PART_SIZE: u32 = 0x14;
const OUTER_TABLE_SIZE: u32 = 0x10;
const PACKER_OUTER_COUNT: u32 = 0x12;
const PACKER_INNER_CAPACITY: u32 = 0x26;
const PACKER_SECOND_LIMIT: u32 = 0x21;
const DEPTH_FORMAT_COUNT: u32 = 9;
const RENDER_TARGET_INFO_SIZE: u32 = 0x48;
const DISPLAY_FORMAT_INFO_SIZE: u32 = 0x18;
const MODE_DESC_SIZE: u32 = 0x1c;
const DEVICE_DESC_SIZE: u32 = 0x144;
const ADAPTER_DESC_SIZE: u32 = 0x468;
const PIXEL_FORMAT_SIZE: u32 = 0x44;
const PIXEL_FORMAT_WORDS: u32 = 0x11;

const DEVICE_CAPS: u32 = 4;
const DEVICE_FORMATS: u32 = 0x134;
const DEVICE_WINDOWED: u32 = 0x140;
const ADAPTER_IDENTIFIER: u32 = 4;
const ADAPTER_MODES: u32 = 0x450;
const ADAPTER_DEVICE_1: u32 = 0x460;
const ADAPTER_DEVICE_2: u32 = 0x464;

const SLOT_DELETE: u32 = 0x00;
const SLOT_GET_ADAPTER_COUNT: u32 = 0x10;
const SLOT_GET_ADAPTER_IDENTIFIER: u32 = 0x14;
const SLOT_GET_ADAPTER_MODE_COUNT: u32 = 0x18;
const SLOT_ENUM_ADAPTER_MODES: u32 = 0x1c;
const SLOT_GET_ADAPTER_DISPLAY_MODE: u32 = 0x20;
const SLOT_CHECK_DEVICE_TYPE: u32 = 0x24;
const SLOT_CHECK_DEVICE_FORMAT: u32 = 0x28;
const SLOT_CHECK_DEVICE_MULTISAMPLE: u32 = 0x2c;
const SLOT_CHECK_DEPTH_STENCIL_MATCH: u32 = 0x30;
const SLOT_GET_DEVICE_CAPS: u32 = 0x38;
const SLOT_SET_RENDER_TARGET: u32 = 0x94;
const SLOT_SET_DEPTH_STENCIL: u32 = 0x9c;

const CODE_MET1: i32 = 0x3154_454d;
const CODES_ANSWERING_0: [u32; 9] = [
    0x3154_5844,
    0x3254_5844,
    0x3354_5844,
    0x3454_5844,
    0x3554_5844,
    0x5956_5955,
    0x3259_5559,
    0x4247_5247,
    0x4742_4752,
];

const SIZE_TABLE: [(u32, u32); 17] = [
    (0x0126_f508, 4),
    (0x0126_f50c, 8),
    (0x0126_f510, 0xc),
    (0x0126_f514, 0x10),
    (0x0126_f518, 4),
    (0x0126_f51c, 4),
    (0x0126_f520, 4),
    (0x0126_f524, 8),
    (0x0126_f528, 4),
    (0x0126_f52c, 4),
    (0x0126_f530, 8),
    (0x0126_f534, 4),
    (0x0126_f538, 8),
    (0x0126_f53c, 4),
    (0x0126_f540, 4),
    (0x0126_f544, 4),
    (0x0126_f548, 8),
];

fn array_set_size(e: &mut Engine, array: u32, size: u32) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, Ptr::new(array), size)
    );
}

fn take_list_item(e: &mut Engine) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, Ptr::new(NODE_POOL_LOCK), 0)
    );
    let mut item = e.mem.u32(NODE_POOL_FREE_LIST);
    if item == 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0043a080,
            crate::forms::forms_016::refill(e)
        );
        item = e.mem.u32(NODE_POOL_FREE_LIST);
    }
    let next = e.mem.u32(item);
    e.mem.set_u32(NODE_POOL_FREE_LIST, next);
    e.mem.set_u32(item.wrapping_add(8), 0);
    e.mem.set_u32(item, 0);
    e.mem.set_u32(item.wrapping_add(4), 0);
    let count = e.mem.u32(NODE_POOL_LOCK_COUNT).wrapping_sub(1);
    e.mem.set_u32(NODE_POOL_LOCK_COUNT, count);
    if count == 0 {
        e.mem.set_u32_release(NODE_POOL_LOCK, 0);
    }
    item
}

fn add_tail(e: &mut Engine, list: u32, element: u32) {
    let item = take_list_item(e);
    e.mem.set_u32(item.wrapping_add(8), element);
    e.mem.set_u32(item, 0);
    let tail = e.mem.u32(list.wrapping_add(4));
    e.mem.set_u32(item.wrapping_add(4), tail);
    let tail = e.mem.u32(list.wrapping_add(4));
    if tail != 0 {
        e.mem.set_u32(tail, item);
    } else {
        e.mem.set_u32(list, item);
    }
    let count = e.mem.u32(list.wrapping_add(8)).wrapping_add(1);
    e.mem.set_u32(list.wrapping_add(8), count);
    e.mem.set_u32(list.wrapping_add(4), item);
}

fn store_array_slot(e: &mut Engine, array: u32, index: u32, value: u32) {
    let size = u32::from(e.mem.u16(array.wrapping_add(0xa)));
    let elements = e.mem.u32(array.wrapping_add(4));
    let slot = elements.wrapping_add(index.wrapping_mul(4));
    if index >= size {
        e.mem
            .set_u16(array.wrapping_add(0xa), low_u16(index.wrapping_add(1)));
        if value != 0 {
            let used = e.mem.u16(array.wrapping_add(0xc)).wrapping_add(1);
            e.mem.set_u16(array.wrapping_add(0xc), used);
        }
    } else if value != 0 {
        if e.mem.u32(slot) == 0 {
            let used = e.mem.u16(array.wrapping_add(0xc)).wrapping_add(1);
            e.mem.set_u16(array.wrapping_add(0xc), used);
        }
    } else if e.mem.u32(slot) != 0 {
        let used = e.mem.u16(array.wrapping_add(0xc)).wrapping_add(0xffff);
        e.mem.set_u16(array.wrapping_add(0xc), used);
    }
    let elements = e.mem.u32(array.wrapping_add(4));
    e.mem
        .set_u32(elements.wrapping_add(index.wrapping_mul(4)), value);
}

// Typed from 00e7a640
pub fn packer_part_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 0x12, 1);
    e.mem.set_u16(base + 0xc, 0);
    e.mem.set_u16(base + 0xe, 0);
    e.mem.set_u16(base + 0x10, 0);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 4, PACKER_PART_VTABLE);
    e.mem.set_u32(base, 0x11);
    let count = u32::from(e.mem.u16(base + 0xe));
    if count > 0 {
        let entries = e.mem.u32(base + 8);
        for index in 0..count {
            e.mem.set_u32(entries.wrapping_add(index * 4), 0);
        }
    }
    e.mem.set_u16(base + 0xe, 0);
    e.mem.set_u16(base + 0x10, 0);
    this
}

// Typed from 00e7a6a0
pub fn packer_table_shutdown(e: &mut Engine) {
    let mut table = e.mem.u32(OUTER_TABLE_GLOBAL);
    let mut index = 0u32;
    if e.mem.u16(table + 0xa) != 0 {
        loop {
            let entries = e.mem.u32(table + 4);
            let object = e.mem.u32(entries.wrapping_add(index.wrapping_mul(4)));
            if object != 0 {
                let mut inner = 0u16;
                if e.mem.u16(object + 0xe) != 0 {
                    loop {
                        let array = e.mem.u32(object + 8);
                        e.mem.set_u32(array.wrapping_add(u32::from(inner) * 4), 0);
                        inner = inner.wrapping_add(1);
                        if inner >= e.mem.u16(object + 0xe) {
                            break;
                        }
                    }
                }
                e.mem.set_u16(object + 0xe, 0);
                e.mem.set_u16(object + 0x10, 0);
                let array = e.mem.u32(object + 8);
                e.mem.set_u32(object + 4, PACKER_PART_BASE_VTABLE);
                ni_free(e, array);
                ni_sized_delete(e, object, PACKER_PART_SIZE);
                table = e.mem.u32(OUTER_TABLE_GLOBAL);
            }
            index = index.wrapping_add(1);
            if index >= u32::from(e.mem.u16(table + 0xa)) {
                break;
            }
        }
    }
    let mut cleared = 0u16;
    if e.mem.u16(table + 0xa) != 0 {
        loop {
            let entries = e.mem.u32(table + 4);
            e.mem
                .set_u32(entries.wrapping_add(u32::from(cleared) * 4), 0);
            cleared = cleared.wrapping_add(1);
            if cleared >= e.mem.u16(table + 0xa) {
                break;
            }
        }
    }
    e.mem.set_u16(table + 0xc, 0);
    e.mem.set_u16(table + 0xa, 0);
    let holder = e.mem.u32(OUTER_TABLE_GLOBAL);
    if holder != 0 {
        e.vcall(holder, SLOT_DELETE, &args![1u32]);
    }
}

// Typed from 00e7a760
pub fn packer_table_populate(e: &mut Engine) -> bool {
    let table = e.mem.u32(OUTER_TABLE_GLOBAL);
    if u32::from(e.mem.u16(table + 0xa)) == PACKER_OUTER_COUNT {
        return true;
    }
    for (address, value) in SIZE_TABLE {
        e.mem.set_u32(address, value);
    }
    for index in 0..PACKER_OUTER_COUNT {
        let block = ni_new(e, PACKER_PART_SIZE);
        let object = if block != 0 {
            typed_call!(
                super::FAMILY,
                0x00e7_a640,
                packer_part_construct(e, Ptr::new(block))
            )
            .addr()
        } else {
            0
        };
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), object);
            e.mem.set_u32(object, index);
            array_set_size(e, object + 4, PACKER_INNER_CAPACITY);
            let table = e.mem.u32(OUTER_TABLE_GLOBAL);
            let count = u32::from(e.mem.u16(table + 8));
            if index >= count {
                let wanted = u32::from(e.mem.u16(table + 0xe)) + index;
                array_set_size(e, table, wanted);
            }
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3aa0,
                crate::scene::frame::texture_array_set_at(e, Ptr::new(table), index, local)
            );
        });
    }
    for first in 0..PACKER_OUTER_COUNT {
        for second in 0..PACKER_SECOND_LIMIT {
            typed_call!(
                super::FAMILY,
                0x00e7_8560,
                super::d3d_vertex_packers::set_packer_handler(e, first, second)
            );
        }
    }
    true
}

// Typed from 00e7a860
pub fn packer_table_init(e: &mut Engine) -> bool {
    let block = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER, OUTER_TABLE_SIZE],
        )
        .u32();
    if block == 0 {
        e.mem.set_u32(OUTER_TABLE_GLOBAL, 0);
        return typed_call!(super::FAMILY, 0x00e7_a760, packer_table_populate(e));
    }
    e.mem.set_u16(block + 8, 0);
    e.mem.set_u16(block + 0xe, 1);
    e.mem.set_u16(block + 0xa, 0);
    e.mem.set_u16(block + 0xc, 0);
    e.mem.set_u32(block + 4, 0);
    e.mem.set_u32(block, OUTER_TABLE_VTABLE);
    e.mem.set_u32(OUTER_TABLE_GLOBAL, block);
    typed_call!(super::FAMILY, 0x00e7_a760, packer_table_populate(e))
}

// Typed from 00e7a8b0
pub fn depth_stencil_format_bits(e: &mut Engine, format: u32, depth: Ptr, stencil: Ptr) {
    let (depth_bits, stencil_bits) = match format {
        0x46 | 0x50 => (0x10, 0),
        0x47 => (0x20, 0),
        0x49 => (0xf, 1),
        0x4b => (0x18, 8),
        0x4d => (0x18, 0),
        0x4f => (0x18, 4),
        _ => (0, 0),
    };
    e.mem.set_u32(depth.addr(), depth_bits);
    e.mem.set_u32(stencil.addr(), stencil_bits);
}

// Typed from 00e7acb0
pub fn d3d_format_bit_size(_e: &mut Engine, format: i32) -> i32 {
    if format > CODE_MET1 {
        return if CODES_ANSWERING_0.contains(&i32_to_bits(format)) {
            0
        } else {
            -1
        };
    }
    if format == CODE_MET1 {
        return 0;
    }
    match i32_to_bits(format) {
        0 | 0x64 => 0,
        0x14 => 0x18,
        0x15
        | 0x16
        | 0x1f..=0x21
        | 0x23
        | 0x3e..=0x40
        | 0x43
        | 0x47
        | 0x4b
        | 0x4d
        | 0x4f
        | 0x52
        | 0x53
        | 0x66
        | 0x70
        | 0x72 => 0x20,
        0x17..=0x1a
        | 0x1d
        | 0x1e
        | 0x22
        | 0x28
        | 0x33
        | 0x3c
        | 0x3d
        | 0x46
        | 0x49
        | 0x50
        | 0x51
        | 0x65
        | 0x6f
        | 0x75 => 0x10,
        0x1b | 0x1c | 0x29 | 0x32 | 0x34 => 8,
        0x24 | 0x6e | 0x71 | 0x73 => 0x40,
        0x74 => 0x80,
        _ => -1,
    }
}

// Typed from 00e7ade0
pub fn display_format_choose_depth_stencil(
    e: &mut Engine,
    this: Ptr,
    back_buffer: u32,
    depth_bits: i32,
    stencil_bits: i32,
) -> u32 {
    let entry = e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), 0);
        let found = e
            .call(
                MAP_GET_AT,
                &args![this.addr().wrapping_add(8), back_buffer, out],
            )
            .u8();
        if found != 0 {
            Some(e.mem.u32(out.addr()))
        } else {
            None
        }
    });
    let Some(entry) = entry else {
        return 0;
    };
    let distance = |value: i32, wanted: i32| value.wrapping_sub(wanted).wrapping_abs();
    let mut flag = entry.wrapping_add(0x24);
    let mut chosen = 0u32;
    let mut best_depth = i32::MAX;
    let mut best_stencil = i32::MAX;
    for slot in 0..DEPTH_FORMAT_COUNT {
        if e.mem.u8(flag) != 0 {
            let format = e.mem.u32(DEPTH_FORMATS_GLOBAL + 4 * slot);
            let (depth, stencil) = e.with_stack(8, |e, counts| {
                e.mem.set_u32(counts.addr(), 0);
                e.mem.set_u32(counts.addr() + 4, 0);
                typed_call!(
                    super::FAMILY,
                    0x00e7_a8b0,
                    depth_stencil_format_bits(e, format, counts, Ptr::new(counts.addr() + 4))
                );
                (
                    bits_to_i32(e.mem.u32(counts.addr())),
                    bits_to_i32(e.mem.u32(counts.addr() + 4)),
                )
            });
            if distance(best_depth, depth_bits) >= distance(depth, depth_bits)
                && distance(best_stencil, stencil_bits) >= distance(stencil, stencil_bits)
            {
                best_depth = depth;
                best_stencil = stencil;
                chosen = format;
            }
        }
        flag = flag.wrapping_add(4);
    }
    chosen
}

// Typed from 00e7af60
pub fn mode_desc_closest_refresh_rate(e: &mut Engine, this: Ptr, wanted: u32) -> u32 {
    if wanted == 0 {
        return 0;
    }
    let list = e.mem.u32(this.addr().wrapping_add(0x10));
    let mut node = e.mem.u32(list);
    let distance = |value: u32| i32_to_bits(bits_to_i32(value.wrapping_sub(wanted)).wrapping_abs());
    let mut best = distance(e.mem.u32(list.wrapping_add(8)));
    let mut found = 0u32;
    while node != 0 {
        let value = e.mem.u32(node.wrapping_add(8));
        node = e.mem.u32(node);
        let d = distance(value);
        if d < best {
            best = d;
            found = value;
        }
    }
    found
}

// Typed from 00e7afc0
pub fn rt_info_map_base_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[RT_MAP_BASE_VTABLE])
}

// Typed from 00e7b000
pub fn rt_info_map_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[RT_MAP_VTABLE, RT_MAP_BASE_VTABLE])
}

// Typed from 00e7b040
pub fn display_format_info_destruct(e: &mut Engine, this: Ptr) {
    let map = this.addr().wrapping_add(8);
    let mut node = map_first(e, map);
    while node != 0 {
        let value = e.mem.u32(node.wrapping_add(8));
        node = map_next(e, map, node);
        ni_sized_delete(e, value, RENDER_TARGET_INFO_SIZE);
    }
    destruct_map(e, map, RT_MAP_VTABLE, RT_MAP_BASE_VTABLE);
}

// Typed from 00e7b0f0
pub fn device_desc_choose_depth_stencil(
    e: &mut Engine,
    this: Ptr,
    display_format: u32,
    back_buffer: u32,
    depth_bits: u32,
    stencil: u32,
) -> u32 {
    let mut item = e.mem.u32(this.addr().wrapping_add(DEVICE_FORMATS));
    let record = loop {
        if item == 0 {
            return 0;
        }
        let record = e.mem.u32(item.wrapping_add(8));
        item = e.mem.u32(item);
        if e.mem.u32(record) == display_format {
            break record;
        }
    };
    let (depth, stencil_bits) = if stencil == 0 {
        (depth_bits, 0u32)
    } else if depth_bits > 0x10 {
        if stencil == 1 {
            (0x18, 1)
        } else {
            (0x18, 8)
        }
    } else if stencil == 1 {
        (0xf, 1)
    } else {
        (0x18, 8)
    };
    typed_call!(
        super::FAMILY,
        0x00e7_ade0,
        display_format_choose_depth_stencil(
            e,
            Ptr::new(record),
            back_buffer,
            bits_to_i32(depth),
            bits_to_i32(stencil_bits),
        )
    )
}

// Typed from 00e7b200
pub fn mode_desc_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    packer_array_delete_with(e, this, flags, MODE_ARRAY_BASE_VTABLE)
}

// Typed from 00e7b230
pub fn adapter_desc_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    packer_array_delete_with(e, this, flags, ADAPTER_ARRAY_VTABLE)
}

// Typed from 00e7b260
#[allow(clippy::too_many_arguments)]
pub fn display_format_info_construct(
    e: &mut Engine,
    this: Ptr,
    direct3d: u32,
    adapter: u32,
    device_type: u32,
    display_format: u32,
    full_screen: u8,
    windowed: u8,
) -> Ptr {
    let base = this.addr();
    let map = base.wrapping_add(8);
    construct_map(e, map, RT_MAP_BASE_VTABLE, RT_MAP_VTABLE);
    e.mem.set_u32(base, display_format);
    e.mem.set_u8(base.wrapping_add(5), full_screen);
    e.mem.set_u8(base.wrapping_add(4), windowed);
    e.with_stack(0xc, |e, levels| {
        let display_level = levels.addr();
        let windowed_level = levels.addr() + 4;
        let full_screen_level = levels.addr() + 8;
        for index in 1..0x13u32 {
            let format = typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_cbe0,
                crate::cell_refs::reference_updates::renderer_get_case(e, index)
            );
            let usable = e
                .vcall(
                    direct3d,
                    SLOT_CHECK_DEVICE_FORMAT,
                    &args![adapter, device_type, display_format, 1u32, 1u32, format],
                )
                .i32();
            if usable < 0 {
                continue;
            }
            let record = ni_new(e, RENDER_TARGET_INFO_SIZE);
            if record != 0 {
                for word in 0..RENDER_TARGET_INFO_SIZE / 4 {
                    e.mem.set_u32(record + 4 * word, 0);
                }
            }
            let mut windowed_samples = 0u32;
            let mut full_screen_samples = 0u32;
            let mut bit = 1u32;
            for samples in 1..=16u32 {
                if windowed != 0
                    && e.vcall(
                        direct3d,
                        SLOT_CHECK_DEVICE_MULTISAMPLE,
                        &args![
                            adapter,
                            device_type,
                            display_format,
                            1u32,
                            samples,
                            display_level
                        ],
                    )
                    .i32()
                        >= 0
                {
                    windowed_samples |= bit;
                }
                if full_screen != 0
                    && e.vcall(
                        direct3d,
                        SLOT_CHECK_DEVICE_MULTISAMPLE,
                        &args![
                            adapter,
                            device_type,
                            display_format,
                            0u32,
                            samples,
                            display_level
                        ],
                    )
                    .i32()
                        >= 0
                {
                    full_screen_samples |= bit;
                }
                bit = bit.rotate_left(1);
            }
            let mut usable_depth = false;
            for depth_index in 0..DEPTH_FORMAT_COUNT {
                let cursor = record.wrapping_add(4 * depth_index);
                let depth = e
                    .mem
                    .u32(DEPTH_FORMATS_GLOBAL.wrapping_add(4 * depth_index));
                if e.vcall(
                    direct3d,
                    SLOT_CHECK_DEVICE_FORMAT,
                    &args![adapter, device_type, display_format, 2u32, 1u32, depth],
                )
                .i32()
                    < 0
                {
                    continue;
                }
                if e.vcall(
                    direct3d,
                    SLOT_CHECK_DEPTH_STENCIL_MATCH,
                    &args![adapter, device_type, display_format, format, depth],
                )
                .i32()
                    < 0
                {
                    continue;
                }
                e.mem.set_u8(cursor, windowed);
                usable_depth = true;
                e.mem.set_u8(cursor.wrapping_add(0x24), full_screen);
                let mut bit = 1u32;
                for samples in 1..=16u32 {
                    if (bit | windowed_samples) != 0
                        && e.vcall(
                            direct3d,
                            SLOT_CHECK_DEVICE_MULTISAMPLE,
                            &args![adapter, device_type, depth, 1u32, samples, windowed_level],
                        )
                        .i32()
                            >= 0
                    {
                        if samples == 1 {
                            let level = e.mem.u8(windowed_level);
                            e.mem.set_u8(cursor.wrapping_add(1), level);
                        }
                        let mask = e.mem.u16(cursor.wrapping_add(2)) | low_u16(bit);
                        e.mem.set_u16(cursor.wrapping_add(2), mask);
                    }
                    if (bit | full_screen_samples) != 0
                        && e.vcall(
                            direct3d,
                            SLOT_CHECK_DEVICE_MULTISAMPLE,
                            &args![
                                adapter,
                                device_type,
                                depth,
                                0u32,
                                samples,
                                full_screen_level
                            ],
                        )
                        .i32()
                            >= 0
                    {
                        if samples == 1 {
                            let level = e.mem.u8(full_screen_level);
                            e.mem.set_u8(cursor.wrapping_add(0x25), level);
                        }
                        let mask = e.mem.u16(cursor.wrapping_add(0x26)) | low_u16(bit);
                        e.mem.set_u16(cursor.wrapping_add(0x26), mask);
                    }
                    bit = bit.rotate_left(1);
                }
            }
            if usable_depth {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00b5_7ea0,
                    crate::dispatch::object_callbacks::set_at_initialize_slot(
                        e,
                        Ptr::new(map),
                        format,
                        record,
                    )
                );
            } else {
                ni_sized_delete(e, record, RENDER_TARGET_INFO_SIZE);
            }
        }
    });
    this
}

// Typed from 00e7b550
pub fn device_desc_destruct(e: &mut Engine, this: Ptr) {
    let list = this.addr().wrapping_add(DEVICE_FORMATS);
    let mut node = e.mem.u32(list);
    while node != 0 {
        let record = e.mem.u32(node.wrapping_add(8));
        node = e.mem.u32(node);
        if record != 0 {
            typed_call!(
                super::FAMILY,
                0x00e7_b040,
                display_format_info_destruct(e, Ptr::new(record))
            );
            ni_sized_delete(e, record, DISPLAY_FORMAT_INFO_SIZE);
        }
    }
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, list)
    );
}

// Typed from 00e7b590
pub fn device_desc_construct(
    e: &mut Engine,
    this: Ptr,
    direct3d: u32,
    adapter: u32,
    device_type: u32,
    display_format: u32,
    formats: Ptr,
) -> Ptr {
    let this_addr = this.addr();
    e.mem.set_u32(this_addr, device_type);
    let records = this_addr.wrapping_add(DEVICE_FORMATS);
    e.mem.set_u32(records.wrapping_add(8), 0);
    e.mem.set_u32(records, 0);
    e.mem.set_u32(records.wrapping_add(4), 0);
    let caps = this_addr.wrapping_add(DEVICE_CAPS);
    let device = e.mem.u32(this_addr);
    let status = e
        .vcall(
            direct3d,
            SLOT_GET_DEVICE_CAPS,
            &args![adapter, device, caps],
        )
        .i32();
    if status < 0 {
        e.mem.set_u32(caps, 0);
    } else {
        e.with_stack(0x10, |e, mode| {
            let mode_format = |e: &Engine| e.mem.u32(mode.addr() + 0xc);
            let mut node = e.mem.u32(formats.addr());
            while node != 0 {
                let next = e.mem.u32(node);
                let format = e.mem.u32(node.wrapping_add(8));
                node = next;
                if format == 0 {
                    continue;
                }
                let count = e
                    .vcall(
                        direct3d,
                        SLOT_GET_ADAPTER_MODE_COUNT,
                        &args![adapter, format],
                    )
                    .u32();
                let mut index = 0u32;
                while index < count {
                    let mut full_screen = 0u8;
                    let mut windowed = 0u8;
                    let enumerated = e
                        .vcall(
                            direct3d,
                            SLOT_ENUM_ADAPTER_MODES,
                            &args![adapter, format, index, mode],
                        )
                        .i32();
                    if enumerated >= 0 {
                        let device = e.mem.u32(this_addr);
                        let back_buffer = mode_format(e);
                        e.vcall(
                            direct3d,
                            SLOT_CHECK_DEVICE_TYPE,
                            &args![adapter, device, format, back_buffer, 0u32],
                        );
                        full_screen = 1;
                    }
                    let device = e.mem.u32(this_addr);
                    let back_buffer = mode_format(e);
                    if e.vcall(
                        direct3d,
                        SLOT_CHECK_DEVICE_TYPE,
                        &args![adapter, device, display_format, back_buffer, 1u32],
                    )
                    .i32()
                        >= 0
                    {
                        windowed = 1;
                    }
                    if full_screen != 0 || windowed != 0 {
                        let wanted = mode_format(e);
                        let mut present = false;
                        let mut walk = e.mem.u32(records);
                        while walk != 0 {
                            let record = e.mem.u32(walk.wrapping_add(8));
                            walk = e.mem.u32(walk);
                            if e.mem.u32(record) == wanted {
                                present = true;
                                break;
                            }
                        }
                        if !present {
                            let block = ni_new(e, DISPLAY_FORMAT_INFO_SIZE);
                            let record = if block != 0 {
                                let device = e.mem.u32(this_addr);
                                let back_buffer = mode_format(e);
                                typed_call!(
                                    super::FAMILY,
                                    0x00e7_b260,
                                    display_format_info_construct(
                                        e,
                                        Ptr::new(block),
                                        direct3d,
                                        adapter,
                                        device,
                                        back_buffer,
                                        full_screen,
                                        windowed,
                                    )
                                )
                                .addr()
                            } else {
                                0
                            };
                            add_tail(e, records, record);
                        }
                    }
                    index += 1;
                }
            }
        });
    }
    let mut windowed = 0u8;
    let mut walk = e.mem.u32(records);
    while walk != 0 {
        let record = e.mem.u32(walk.wrapping_add(8));
        walk = e.mem.u32(walk);
        if e.mem.u32(record) == display_format {
            if e.mem.u8(record.wrapping_add(4)) != 0 {
                windowed = 1;
            }
            break;
        }
    }
    e.mem
        .set_u8(this_addr.wrapping_add(DEVICE_WINDOWED), windowed);
    this
}

// Typed from 00e7b7d0
pub fn adapter_desc_construct(
    e: &mut Engine,
    this: Ptr,
    direct3d: u32,
    adapter: u32,
    formats: Ptr,
) -> Ptr {
    let this_addr = this.addr();
    e.mem.set_u32(this_addr, adapter);
    let modes = this_addr.wrapping_add(ADAPTER_MODES);
    e.mem.set_u16(modes.wrapping_add(8), 0x20);
    e.mem.set_u32(modes, MODE_ARRAY_BASE_VTABLE);
    e.mem.set_u16(modes.wrapping_add(0xe), 0x10);
    e.mem.set_u16(modes.wrapping_add(0xa), 0);
    e.mem.set_u16(modes.wrapping_add(0xc), 0);
    let elements = ni_alloc(e, 0x80);
    e.mem.set_u32(modes.wrapping_add(4), elements);
    e.mem.set_u32(modes, MODE_ARRAY_VTABLE);
    let identifier = this_addr.wrapping_add(ADAPTER_IDENTIFIER);
    let stored_adapter = e.mem.u32(this_addr);
    e.vcall(
        direct3d,
        SLOT_GET_ADAPTER_IDENTIFIER,
        &args![stored_adapter, 0u32, identifier],
    );
    e.with_stack(0x20, |e, frame| {
        let mode = frame.addr();
        let display_mode = frame.addr() + 0x10;
        let mut node = e.mem.u32(formats.addr());
        while node != 0 {
            let format = e.mem.u32(node.wrapping_add(8));
            node = e.mem.u32(node);
            if format == 0 {
                continue;
            }
            let stored_adapter = e.mem.u32(this_addr);
            let count = e
                .vcall(
                    direct3d,
                    SLOT_GET_ADAPTER_MODE_COUNT,
                    &args![stored_adapter, format],
                )
                .u32();
            let mut index = 0u32;
            while index < count {
                let stored_adapter = e.mem.u32(this_addr);
                let enumerated = e
                    .vcall(
                        direct3d,
                        SLOT_ENUM_ADAPTER_MODES,
                        &args![stored_adapter, format, index, mode],
                    )
                    .i32();
                index += 1;
                if enumerated < 0 {
                    continue;
                }
                let width = e.mem.u32(mode);
                let height = e.mem.u32(mode + 4);
                let refresh = e.mem.u32(mode + 8);
                let mode_format = e.mem.u32(mode + 0xc);
                let mut found = 0u32;
                let mut slot = 0u32;
                while slot < u32::from(e.mem.u16(modes.wrapping_add(0xa))) {
                    let base = e.mem.u32(modes.wrapping_add(4));
                    let record = e.mem.u32(base.wrapping_add(4 * slot));
                    slot += 1;
                    if record == 0
                        || e.mem.u32(record.wrapping_add(0xc)) != format
                        || e.mem.u32(record) != width
                        || e.mem.u32(record.wrapping_add(4)) != height
                    {
                        continue;
                    }
                    found = record;
                    add_tail(e, record.wrapping_add(0x10), refresh);
                }
                if found != 0 {
                    continue;
                }
                let record = ni_new(e, MODE_DESC_SIZE);
                if record != 0 {
                    e.mem.set_u32(record, width);
                    e.mem.set_u32(record.wrapping_add(4), height);
                    e.mem.set_u32(record.wrapping_add(0xc), mode_format);
                    let rates = record.wrapping_add(0x10);
                    e.mem.set_u32(rates.wrapping_add(8), 0);
                    e.mem.set_u32(rates, 0);
                    e.mem.set_u32(rates.wrapping_add(4), 0);
                    let rate = take_list_item(e);
                    e.mem.set_u32(rate.wrapping_add(8), refresh);
                    e.mem.set_u32(rate.wrapping_add(4), 0);
                    let head = e.mem.u32(rates);
                    e.mem.set_u32(rate, head);
                    let head = e.mem.u32(rates);
                    if head != 0 {
                        e.mem.set_u32(head.wrapping_add(4), rate);
                    } else {
                        e.mem.set_u32(rates.wrapping_add(4), rate);
                    }
                    let count = e.mem.u32(rates.wrapping_add(8)).wrapping_add(1);
                    e.mem.set_u32(rates.wrapping_add(8), count);
                    e.mem.set_u32(rates, rate);
                    let bits = i32_to_bits(typed_call!(
                        super::FAMILY,
                        0x00e7_acb0,
                        d3d_format_bit_size(e, bits_to_i32(mode_format))
                    ));
                    e.mem.set_u32(record.wrapping_add(8), bits);
                }
                let at = u32::from(e.mem.u16(modes.wrapping_add(0xa)));
                if at >= u32::from(e.mem.u16(modes.wrapping_add(8))) {
                    let capacity = u32::from(e.mem.u16(modes.wrapping_add(0xe))).wrapping_add(at);
                    array_set_size(e, modes, capacity);
                }
                store_array_slot(e, modes, at, record);
            }
        }
        let stored_adapter = e.mem.u32(this_addr);
        e.vcall(
            direct3d,
            SLOT_GET_ADAPTER_DISPLAY_MODE,
            &args![stored_adapter, display_mode],
        );
        let display_format = e.mem.u32(display_mode + 0xc);
        for (device_type, field) in [(1u32, ADAPTER_DEVICE_1), (2u32, ADAPTER_DEVICE_2)] {
            let block = ni_new(e, DEVICE_DESC_SIZE);
            let device = if block != 0 {
                typed_call!(
                    super::FAMILY,
                    0x00e7_b590,
                    device_desc_construct(
                        e,
                        Ptr::new(block),
                        direct3d,
                        adapter,
                        device_type,
                        display_format,
                        formats,
                    )
                )
                .addr()
            } else {
                0
            };
            e.mem.set_u32(this_addr.wrapping_add(field), device);
        }
    });
    this
}

// Typed from 00e7bb50
pub fn adapter_desc_destruct(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let modes = t.wrapping_add(ADAPTER_MODES);
    let mut index = 0u32;
    if e.mem.u16(modes.wrapping_add(0xa)) != 0 {
        loop {
            let elements = e.mem.u32(modes.wrapping_add(4));
            let record = e.mem.u32(elements.wrapping_add(index * 4));
            if record != 0 {
                engine_core::typed_call!(
                    crate::main_unit::FAMILY,
                    0x004e_d900,
                    crate::main_unit::script_profiler::ni_t_pointer_list_base_remove_all(
                        e,
                        crate::word_as(record.wrapping_add(0x10))
                    )
                );
                ni_sized_delete(e, record, MODE_DESC_SIZE);
            }
            index += 1;
            if index >= u32::from(e.mem.u16(modes.wrapping_add(0xa))) {
                break;
            }
        }
    }
    for field in [ADAPTER_DEVICE_1, ADAPTER_DEVICE_2] {
        let device = e.mem.u32(t.wrapping_add(field));
        if device != 0 {
            typed_call!(
                super::FAMILY,
                0x00e7_b550,
                device_desc_destruct(e, Ptr::new(device))
            );
            ni_sized_delete(e, device, DEVICE_DESC_SIZE);
        }
    }
    let elements = e.mem.u32(modes.wrapping_add(4));
    e.mem.set_u32(modes, MODE_ARRAY_BASE_VTABLE);
    ni_free(e, elements);
}

// Typed from 00e7bbf0
pub fn system_desc_enumerate_adapters(e: &mut Engine, this: Ptr, direct3d: u32, formats: Ptr) {
    let t = this.addr();
    let count = e.vcall(direct3d, SLOT_GET_ADAPTER_COUNT, &args![]).u32();
    e.mem.set_u32(t, count);
    let array = t.wrapping_add(4);
    array_set_size(e, array, count);
    let mut index = 0u32;
    while index < e.mem.u32(t) {
        let block = ni_new(e, ADAPTER_DESC_SIZE);
        let desc = if block != 0 {
            typed_call!(
                super::FAMILY,
                0x00e7_b7d0,
                adapter_desc_construct(e, Ptr::new(block), direct3d, index, formats)
            )
            .addr()
        } else {
            0
        };
        store_array_slot(e, array, index, desc);
        index += 1;
    }
}

// Typed from 00e7bcd0
pub fn system_desc_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(base.wrapping_add(0xe))) {
        let data = e.mem.u32(base.wrapping_add(8));
        let desc = e.mem.u32(data.wrapping_add(index.wrapping_mul(4)));
        if desc != 0 {
            typed_call!(
                super::FAMILY,
                0x00e7_bb50,
                adapter_desc_destruct(e, Ptr::new(desc))
            );
            ni_sized_delete(e, desc, ADAPTER_DESC_SIZE);
        }
        index += 1;
    }
    let data = e.mem.u32(base.wrapping_add(8));
    e.mem.set_u32(base.wrapping_add(4), ADAPTER_ARRAY_VTABLE);
    ni_free(e, data);
}

// Typed from 00e7bd20
pub fn d3d_format_from_pixel_format(e: &mut Engine, pixel_format: Ptr) -> u32 {
    let format = pixel_format.addr();
    let hint = e.mem.u32(format.wrapping_add(0xc));
    if hint != u32::MAX {
        return hint;
    }
    let bits = e.mem.u8(format.wrapping_add(1));
    let mask = |e: &mut Engine, channel: u32| {
        engine_core::typed_call!(crate::animation::FAMILY, 0x00a6_2190, crate::animation::pixel_format::get_mask(e, crate::word_as(format), crate::word_as(channel)); registers format, channel).u32()
    };
    let channel_bits = |e: &mut Engine, channel: u32| {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_7980,
            crate::nimain::dev_image_converter::format_get_bits(e, Ptr::new(format), channel)
        )
    };
    match e.mem.u32(format.wrapping_add(4)) {
        0 => match bits {
            8 => {
                if mask(e, 0) == 0xe0 {
                    0x1b
                } else if mask(e, 0) == 0 {
                    0x32
                } else {
                    0
                }
            }
            0x10 => {
                if mask(e, 0) == 0xf800 {
                    0x17
                } else if mask(e, 0) == 0x7c00 {
                    0x18
                } else if mask(e, 0) == 0xf00 {
                    0x1e
                } else if mask(e, 0) == 0 {
                    0x51
                } else {
                    0
                }
            }
            0x18 => 0x14,
            0x20 => {
                if mask(e, 0) == 0x00ff_0000 {
                    0x16
                } else if mask(e, 0) == 0xff {
                    0x21
                } else if mask(e, 0) == 0xffff_0000 {
                    0x22
                } else {
                    0
                }
            }
            _ => 0,
        },
        1 => match bits {
            8 => {
                if mask(e, 9) == 0 {
                    0x1c
                } else if mask(e, 9) == 0xf {
                    0x34
                } else {
                    0
                }
            }
            0x10 => {
                if mask(e, 0) == 0x7c00 {
                    0x19
                } else if mask(e, 0) == 0xf00 {
                    0x1a
                } else if mask(e, 0) == 0xe0 {
                    0x1d
                } else if mask(e, 0) == 0 {
                    0x33
                } else {
                    0
                }
            }
            0x20 => {
                if mask(e, 0) == 0x00ff_0000 {
                    0x15
                } else if mask(e, 0) == 0x3ff {
                    0x1f
                } else if mask(e, 0) == 0xff {
                    0x20
                } else if mask(e, 0) == 0x3ff0_0000 {
                    0x23
                } else {
                    0
                }
            }
            0x40 => 0x71,
            0x80 => 0x74,
            _ => 0,
        },
        2 => 0x29,
        4 => 0x3154_5844,
        5 => 0x3354_5844,
        6 => 0x3554_5844,
        8 => 0x3c,
        9 => match bits {
            0x10 => 0x3d,
            0x20 => 0x3e,
            _ => 0,
        },
        0xb => match bits {
            8 => {
                let high = if mask(e, 3) != 0 { 0xffff_ffeau32 } else { 0 };
                high.wrapping_add(0x32)
            }
            0x10 => 0x6f,
            0x20 => 0x72,
            _ => 0,
        },
        0xc => match bits {
            0x10 => 0x33,
            0x20 => 0x70,
            0x40 => 0x73,
            _ => 0,
        },
        0xe => match bits {
            0x20 => 0x15,
            0x40 => 0x71,
            0x80 => 0x74,
            _ => 0,
        },
        0xf => match bits {
            0x10 => {
                if channel_bits(e, 0x12) != 1 {
                    0x50
                } else {
                    0x49
                }
            }
            0x20 => match channel_bits(e, 0x12) {
                4 => 0x4f,
                8 => 0x4b,
                _ => {
                    if channel_bits(e, 0x11) != 0x18 {
                        0x47
                    } else {
                        0x4d
                    }
                }
            },
            _ => 0,
        },
        _ => 0,
    }
}

fn pixel_format_template(format: u32) -> u32 {
    match format {
        0x3154_5844 => 0x011a_a498,
        0x3354_5844 => 0x011a_a4e0,
        0x3554_5844 => 0x011a_a528,
        0x14 => 0x011a_aa80,
        0x15 => 0x011a_aac8,
        0x16 => 0x011a_ab58,
        0x17 => 0x011a_a8d0,
        0x18 => 0x011a_a9a8,
        0x19 => 0x011a_a960,
        0x1a => 0x011a_a9f0,
        0x1b => 0x011a_a7b0,
        0x1c => 0x011a_a768,
        0x1d => 0x011a_a7f8,
        0x1e => 0x011a_aa38,
        0x1f => 0x011a_abe8,
        0x20 => 0x011a_a2a0,
        0x21 => 0x011a_aba0,
        0x22 => 0x011a_acc0,
        0x23 => 0x011a_ac30,
        0x24 | 0x71 => 0x011a_a5b8,
        0x28 => 0x011a_ad50,
        0x29 => 0x011a_a210,
        0x32 => 0x011a_ad98,
        0x33 => 0x011a_ae28,
        0x34 => 0x011a_ae70,
        0x3c => 0x011a_a408,
        0x3d => 0x011a_ad08,
        0x3e => 0x011a_af90,
        0x3f => 0x011a_aeb8,
        0x40 => 0x011a_af00,
        0x43 => 0x011a_af48,
        0x46 | 0x50 => 0x011a_b140,
        0x47 => 0x011a_b188,
        0x49 => 0x011a_b1d0,
        0x4b => 0x011a_b218,
        0x4d => 0x011a_b2a8,
        0x4f => 0x011a_b2f0,
        0x51 => 0x011a_ade0,
        0x52 | 0x53 => 0x011a_b0b0,
        0x6e => 0x011a_b0f8,
        0x6f => 0x011a_a6d8,
        0x70 => 0x011a_a648,
        0x72 => 0x011a_a600,
        0x73 => 0x011a_a690,
        0x74 => 0x011a_a570,
        0x75 => 0x011a_b068,
        _ => 0x011a_b020,
    }
}

// Typed from 00e7c1e0
pub fn init_pixel_format_from_d3d(e: &mut Engine, format: u32, pixel_format: Ptr) {
    let target = pixel_format.addr();
    let record = pixel_format_template(format);
    for word in 0..PIXEL_FORMAT_WORDS {
        let value = e.mem.u32(record + 4 * word);
        e.mem.set_u32(target.wrapping_add(4 * word), value);
    }
    e.mem.set_u32(target.wrapping_add(0xc), format);
    e.mem.set_u32(target.wrapping_add(0x10), 0);
}

// Typed from 00e7c500
pub fn create_pixel_format_from_d3d(e: &mut Engine, format: u32) -> u32 {
    let block = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER, PIXEL_FORMAT_SIZE],
        )
        .u32();
    let pixel_format = if block != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_cca0,
            crate::nimain::pixel_format::default(e, Ptr::new(block))
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        super::FAMILY,
        0x00e7_c1e0,
        init_pixel_format_from_d3d(e, format, Ptr::new(pixel_format))
    );
    pixel_format
}

// Typed from 00e7c540
pub fn default_shader_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let block = e.mem.u32(base.wrapping_add(0x50));
    e.mem.set_u32(base, DEFAULT_SHADER_VTABLE);
    ni_free(e, block);
    typed_call!(
        super::FAMILY,
        0x00e8_06c0,
        super::d3d_shader::destruct(e, this)
    );
}

fn coordinate_index(e: &Engine, this: u32, texture: u32) -> u32 {
    let index = u32::from(e.mem.u16(texture + 4) & 0xff);
    if index > e.mem.u32(this + 0x40) {
        u32::from(e.mem.u16(this + 0x40))
    } else {
        index
    }
}

fn set_stage_state(e: &mut Engine, stage: u32, state: u32, value: u32) {
    let states = e.mem.u32(stage + 0x10);
    typed_call!(
        super::FAMILY,
        0x00e8_8fc0,
        super::d3d_stage_state_pool::stage_state_set_render_state(
            e,
            Ptr::new(states),
            state,
            value,
            0u8,
        )
    );
}

// Typed from 00e7ca20
pub fn default_shader_finish_pass_stages(e: &mut Engine, this: Ptr, texture: Ptr) {
    if e.mem.u32(CURRENT_PASS_GLOBAL) == 0 {
        return;
    }
    let base = this.addr();
    let texture = texture.addr();
    if e.mem.u8(base + 0x3c) != 0 && texture != 0 {
        let index = coordinate_index(e, base, texture);
        let stage = typed_call!(
            super::FAMILY,
            0x00e7_c830,
            super::d3d_default_shader::default_shader_add_texture_stage(e, this, texture, index)
        );
        if stage != 0 {
            set_stage_state(e, stage, 1, 3);
            if e.mem.u8(base + 0x3c) != 0 {
                set_stage_state(e, stage, 4, 4);
                set_stage_state(e, stage, 6, 0);
            } else {
                set_stage_state(e, stage, 4, 2);
            }
        }
    }
    e.mem.set_u32(base + 0x44, 0);
    e.mem.set_u32(base + 0x48, 0);
}

// Typed from 00e7cac0
#[allow(clippy::too_many_arguments)]
pub fn default_shader_construct_pipeline(
    e: &mut Engine,
    this: Ptr,
    geometry: Ptr,
    _unused_2: u32,
    block: Ptr,
    description: Ptr,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
) -> u32 {
    let base = this.addr();
    let geometry = geometry.addr();
    let mut block = block.addr();
    let description = description.addr();
    if geometry == 0 {
        let ok = block != 0
            && typed_call!(
                super::FAMILY,
                0x00e8_eeb0,
                super::state::has_streams(e, Ptr::new(block))
            );
        if !ok || description == 0 {
            return u32::MAX;
        }
    } else if block == 0 {
        return u32::MAX;
    }
    let pass = e.mem.u32(description + 0x14);
    let mut texture = 0u32;
    if block == 0 {
        let data = e.mem.u32(geometry + 0xb8);
        block = e.mem.u32(data + 0x34);
    }
    let coordinates = u32::from(e.mem.u8(block + 7));
    e.mem.set_u32(base + 0x40, 0);
    let mut has_texture = false;
    if coordinates != 0 {
        let textures = e.mem.u32(pass + 0x20);
        texture = e.mem.u32(textures);
        e.mem.set_u32(base + 0x40, coordinates - 1);
        has_texture = texture != 0 && e.mem.u32(texture + 8) != 0;
    }
    let second = (u32::from(e.mem.u16(pass + 0x18)) >> 1) & 7 != 0;
    if !second && !has_texture {
        return 0;
    }
    typed_call!(
        super::FAMILY,
        0x00e7_c790,
        super::d3d_default_shader::default_shader_open_pass(e, this, 1, 3, 0, 0)
    );
    if has_texture {
        let index = coordinate_index(e, base, texture);
        let stage = typed_call!(
            super::FAMILY,
            0x00e7_c830,
            super::d3d_default_shader::default_shader_add_texture_stage(e, this, texture, index)
        );
        if second {
            set_stage_state(e, stage, 1, 4);
            set_stage_state(e, stage, 3, 0);
            set_stage_state(e, stage, 4, 4);
            set_stage_state(e, stage, 6, 0);
        } else {
            set_stage_state(e, stage, 1, 2);
            set_stage_state(e, stage, 4, 2);
        }
    } else {
        let stage = typed_call!(
            super::FAMILY,
            0x00e7_c830,
            super::d3d_default_shader::default_shader_add_texture_stage(e, this, 0, 0)
        );
        set_stage_state(e, stage, 1, 2);
        set_stage_state(e, stage, 4, 2);
    }
    typed_call!(
        super::FAMILY,
        0x00e7_ca20,
        default_shader_finish_pass_stages(e, this, Ptr::new(texture))
    );
    0
}

// Typed from 00e7cc50
pub fn clear_render_target_slot(e: &mut Engine, device: u32, index: u32) {
    if index == 0 {
        return;
    }
    let entry = TARGETS_GLOBAL.wrapping_add(index.wrapping_mul(4));
    if e.mem.u32(entry) == 0 {
        return;
    }
    e.vcall(device, SLOT_SET_RENDER_TARGET, &args![index, 0u32]);
    e.mem.set_u32(entry, 0);
}

// Typed from 00e7cc90
pub fn buffer_data_reset_slot(e: &mut Engine, this: Ptr) -> bool {
    e.vcall(this.addr(), 0x68, &args![]);
    true
}

// Typed from 00e7cca0
pub fn clear_depth_stencil_target(e: &mut Engine, device: u32) -> bool {
    if e.global::<u32>(DEPTH_TARGET_GLOBAL) != 0 {
        let result = e.vcall(device, SLOT_SET_DEPTH_STENCIL, &args![0u32]).u32();
        if bits_to_i32(result) < 0 {
            return false;
        }
        e.set_global(DEPTH_TARGET_GLOBAL, 0u32);
    }
    true
}

// Typed from 00e7ccd0
pub fn buffer_data_display_present(e: &mut Engine, this: Ptr) -> bool {
    let object = e.mem.u32(this.addr() + 0x58);
    let result = e.vcall(object, 0x44, &args![0u32, 0u32, 0u32, 0u32]).u32();
    bits_to_i32(result) >= 0
}

// Typed from 00e7ccf0
pub fn multisample_type_from_kind(_e: &mut Engine, value: u32) -> u32 {
    match value {
        1 => 2,
        2 => 4,
        3 => 8,
        _ => 0,
    }
}

// Typed from 00e7cd30
pub fn buffer_data_get_rtti(_e: &mut Engine) -> u32 {
    BUFFER_DATA_RTTI
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e7_a640, packer_part_construct(Ptr) -> Ptr),
        entry!(0x00e7_a6a0, packer_table_shutdown()),
        entry!(0x00e7_a760, packer_table_populate() -> bool),
        entry!(0x00e7_a860, packer_table_init() -> bool),
        entry!(0x00e7_a8b0, depth_stencil_format_bits(u32, Ptr, Ptr)),
        entry!(0x00e7_acb0, d3d_format_bit_size(i32) -> i32),
        entry!(
            0x00e7_ade0,
            display_format_choose_depth_stencil(Ptr, u32, i32, i32) -> u32
        ),
        entry!(0x00e7_af60, mode_desc_closest_refresh_rate(Ptr, u32) -> u32),
        entry!(0x00e7_afc0, rt_info_map_base_delete(Ptr, u32) -> Ptr),
        entry!(0x00e7_b000, rt_info_map_delete(Ptr, u32) -> Ptr),
        entry!(0x00e7_b040, display_format_info_destruct(Ptr)),
        entry!(
            0x00e7_b0f0,
            device_desc_choose_depth_stencil(Ptr, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00e7_b200, mode_desc_array_delete(Ptr, u32) -> Ptr),
        entry!(0x00e7_b230, adapter_desc_array_delete(Ptr, u32) -> Ptr),
        entry!(
            0x00e7_b260,
            display_format_info_construct(Ptr, u32, u32, u32, u32, u8, u8) -> Ptr
        ),
        entry!(0x00e7_b550, device_desc_destruct(Ptr)),
        entry!(
            0x00e7_b590,
            device_desc_construct(Ptr, u32, u32, u32, u32, Ptr) -> Ptr
        ),
        entry!(
            0x00e7_b7d0,
            adapter_desc_construct(Ptr, u32, u32, Ptr) -> Ptr
        ),
        entry!(0x00e7_bb50, adapter_desc_destruct(Ptr)),
        entry!(0x00e7_bbf0, system_desc_enumerate_adapters(Ptr, u32, Ptr)),
        entry!(0x00e7_bcd0, system_desc_destruct(Ptr)),
        entry!(0x00e7_bd20, d3d_format_from_pixel_format(Ptr) -> u32),
        entry!(0x00e7_c1e0, init_pixel_format_from_d3d(u32, Ptr)),
        entry!(0x00e7_c500, create_pixel_format_from_d3d(u32) -> u32),
        entry!(0x00e7_c540, default_shader_destruct(Ptr)),
        entry!(0x00e7_ca20, default_shader_finish_pass_stages(Ptr, Ptr)),
        entry!(
            0x00e7_cac0,
            default_shader_construct_pipeline(Ptr, Ptr, u32, Ptr, Ptr, u32, u32, u32) -> u32
        ),
        entry!(0x00e7_cc50, clear_render_target_slot(u32, u32)),
        entry!(0x00e7_cc90, buffer_data_reset_slot(Ptr) -> bool),
        entry!(0x00e7_cca0, clear_depth_stencil_target(u32) -> bool),
        entry!(0x00e7_ccd0, buffer_data_display_present(Ptr) -> bool),
        entry!(0x00e7_ccf0, multisample_type_from_kind(u32) -> u32),
        entry!(0x00e7_cd30, buffer_data_get_rtti() -> u32),
    ]
}
