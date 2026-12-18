//! Material manager (`run_00e93f50`, 7), `NiVBBlock` / `NiVBChip` / `NiVBSet`
//! pools and maps (`run_00e941a0`, 5; `run_00e94390`, 2; `run_00e944f0`, 2;
//! `run_00e94810`, 2; `run_00e94d70`, 1; `run_00e984d0`, 8; `run_00e987c0`, 1)
//! (`gamebryo-064`, 28 functions).

use super::d3d_geometry_buffers::{delete_map, take_from_array};
use super::d3d_shader_declaration::packer_array_delete_with;
use crate::nimain::helpers::{ni_free, ni_new, ni_sized_delete};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const RENDERER_GLOBAL: u32 = 0x0126_fa2c;
const DEVICE_GLOBAL: u32 = 0x0126_fa28;
const MATERIAL_DEFAULT_FLOATS: [u32; 3] = [0x011f_4998, 0x011f_499c, 0x011f_49a0];
const DEFAULT_MATERIAL_RECORD_GLOBAL: u32 = 0x011f_4a64;
const MATERIAL_COPY_SIZE: u32 = 0x48;

const FREE_CHIPS_HEAD_GLOBAL: u32 = 0x0126_fa30;
const CHIP_REFILL_COUNT_GLOBAL: u32 = 0x011c_0cdc;
const CHIP_SIZE: u32 = 0x44;
const DYNAMIC_TEXTURE_FLAG_GLOBAL: u32 = 0x0126_f0d0;

const CHIP_ARRAY_VTABLE: u32 = 0x010f_0f7c;
const BLOCK_ARRAY_VTABLE: u32 = 0x010f_0f84;
const CHIP_PRIMITIVE_ARRAY_VTABLE: u32 = 0x010f_0f8c;
const VB_SET_MAP_BASE_VTABLE: u32 = 0x010f_0f94;
const VB_SET_MAP_VTABLE: u32 = 0x010f_0fb4;

const UNSHARED_GROUP_SINGLETON_GLOBAL: u32 = 0x0126_fa34;
const UNSHARED_GROUP_VTABLE: u32 = 0x010f_1008;
const GEOMETRY_GROUP_SIZE: u32 = 0x0c;

const FREE_CHUNKS_HEAD_GLOBAL: u32 = 0x0126_fa58;
const CHUNK_REFILL_COUNT_GLOBAL: u32 = 0x011c_1118;
const CHUNK_SIZE: u32 = 0x20;
const GEOMETRY_GROUP_BASE_VTABLE: u32 = 0x010f_1644;
const IMPORT_INTERLOCKED_EXCHANGE: u32 = 0x00fd_f0e4;

const ARRAY_ADD: u32 = 0x00a6_4330;

const SLOT_COM_ADD_REF: u32 = 4;
const SLOT_COM_RELEASE: u32 = 8;
const SLOT_DEVICE_SET_MATERIAL: u32 = 0xc4;

const USAGE_STATIC_WRITEONLY: u32 = 0x08;
const USAGE_DYNAMIC_WRITEONLY: u32 = 0x18;
const DESC_FLAG_DYNAMIC: u32 = 0x8000_0000;
const BLOCK_FLAG_EXACT_SIZE: u32 = 0x1000_0000;
const DYN_VB_USAGE_WRITEONLY: u32 = 0x218;
const DYN_VB_USAGE_DEFAULT: u32 = 0x208;
const LOCK_APPEND: u32 = 0x1000;
const LOCK_DISCARD: u32 = 0x2000;

pub(super) fn copy_x87_float(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

fn free_material_copy(e: &mut Engine, this: u32, record: u32) {
    if record == 0 {
        return;
    }
    let copy = e.mem.u32(record.wrapping_add(0x48));
    if copy == 0 {
        return;
    }
    e.mem.set_u32(record.wrapping_add(0x48), 0);
    if copy == e.mem.u32(this) {
        e.mem.set_u32(this, 0);
    }
    ni_sized_delete(e, copy, MATERIAL_COPY_SIZE);
}

fn push_free_chip(e: &mut Engine, chip: u32) {
    let next = e.mem.u32(chip.wrapping_add(0x3c));
    let previous = e.mem.u32(chip.wrapping_add(0x40));
    if next != 0 {
        e.mem.set_u32(next.wrapping_add(0x40), previous);
    }
    if previous != 0 {
        e.mem.set_u32(previous.wrapping_add(0x3c), next);
    }
    let head = e.mem.u32(FREE_CHIPS_HEAD_GLOBAL);
    if head != 0 {
        e.mem.set_u32(head.wrapping_add(0x40), chip);
    }
    let head = e.mem.u32(FREE_CHIPS_HEAD_GLOBAL);
    e.mem.set_u32(chip.wrapping_add(0x3c), head);
    e.mem.set_u32(chip.wrapping_add(0x40), 0);
    e.mem.set_u32(FREE_CHIPS_HEAD_GLOBAL, chip);
}

// Typed from 00e93f50
pub fn set_active_renderer(e: &mut Engine, renderer: u32) {
    e.mem.set_u32(RENDERER_GLOBAL, renderer);
    let held = e.mem.u32(DEVICE_GLOBAL);
    if renderer != 0 {
        let device = e.mem.u32(renderer.wrapping_add(0x288));
        if held != 0 {
            e.vcall(held, SLOT_COM_RELEASE, &args![]);
        }
        e.mem.set_u32(DEVICE_GLOBAL, device);
        if device != 0 {
            e.vcall(device, SLOT_COM_ADD_REF, &args![]);
        }
    } else {
        if held != 0 {
            e.vcall(held, SLOT_COM_RELEASE, &args![]);
        }
        e.mem.set_u32(DEVICE_GLOBAL, 0);
    }
}

// Typed from 00e93fb0
pub fn material_copy_update(e: &mut Engine, this: Ptr, record: u32) -> bool {
    let base = this.addr();
    let stamp = e.mem.u32(record.wrapping_add(0x44));
    if e.mem.u32(base.wrapping_add(0x44)) == stamp {
        return false;
    }
    e.mem.set_u32(base.wrapping_add(0x44), stamp);
    let mut source = e.mem.u32(record.wrapping_add(0x34));
    if source == 0 {
        source = record.wrapping_add(0x28);
    }
    let fourth = x87_quiet_bits(e.mem.u32(record.wrapping_add(0x3c)));
    for index in 0..3u32 {
        copy_x87_float(
            e,
            source.wrapping_add(4 * index),
            base.wrapping_add(0x30 + 4 * index),
        );
    }
    e.mem.set_u32(base.wrapping_add(0x3c), fourth);
    for (index, global) in MATERIAL_DEFAULT_FLOATS.into_iter().enumerate() {
        copy_x87_float(
            e,
            global,
            base.wrapping_add(0x10 + 4 * u32::try_from(index).unwrap_or(0)),
        );
    }
    e.mem.set_u32(base.wrapping_add(0x1c), fourth);
    for (index, global) in MATERIAL_DEFAULT_FLOATS.into_iter().enumerate() {
        copy_x87_float(
            e,
            global,
            base.wrapping_add(4 * u32::try_from(index).unwrap_or(0)),
        );
    }
    e.mem.set_u32(base.wrapping_add(0xc), fourth);
    for index in 0..3u32 {
        copy_x87_float(
            e,
            record.wrapping_add(0x1c + 4 * index),
            base.wrapping_add(0x20 + 4 * index),
        );
    }
    e.mem.set_u32(base.wrapping_add(0x2c), fourth);
    copy_x87_float(e, record.wrapping_add(0x38), base.wrapping_add(0x40));
    true
}

// Typed from 00e94050
pub fn material_manager_apply(e: &mut Engine, this: Ptr, device: u32) {
    let base = this.addr();
    if e.mem.u8(base.wrapping_add(4)) == 0 {
        return;
    }
    e.mem.set_u8(base.wrapping_add(4), 0);
    let record = e.mem.u32(base);
    e.vcall(device, SLOT_DEVICE_SET_MATERIAL, &args![record]);
}

// Typed from 00e94070
pub fn material_manager_purge_record(e: &mut Engine, this: Ptr, record: u32) {
    free_material_copy(e, this.addr(), record);
}

// Typed from 00e940a0
pub fn material_manager_purge_default(e: &mut Engine, this: Ptr) {
    let record = e.mem.u32(DEFAULT_MATERIAL_RECORD_GLOBAL);
    free_material_copy(e, this.addr(), record);
}

// Typed from 00e940d0
pub fn material_manager_set_record(e: &mut Engine, this: Ptr, record: u32) {
    let base = this.addr();
    let mut copy = e.mem.u32(record.wrapping_add(0x48));
    if copy == 0 {
        copy = ni_new(e, MATERIAL_COPY_SIZE);
        if copy != 0 {
            e.mem.set_u32(copy.wrapping_add(0x44), 0);
            let _: bool = typed_call!(
                super::FAMILY,
                0x00e9_3fb0,
                material_copy_update(e, Ptr::new(copy), record)
            );
        }
        e.mem.set_u32(record.wrapping_add(0x48), copy);
        e.mem.set_u8(base.wrapping_add(4), 1);
    }
    if typed_call!(
        super::FAMILY,
        0x00e9_3fb0,
        material_copy_update(e, Ptr::new(copy), record)
    ) {
        e.mem.set_u8(base.wrapping_add(4), 1);
    }
    if copy != e.mem.u32(base) {
        e.mem.set_u8(base.wrapping_add(4), 1);
        e.mem.set_u32(base, copy);
    }
}

// Typed from 00e94130
pub fn material_manager_set_default(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0);
    let record = e.mem.u32(DEFAULT_MATERIAL_RECORD_GLOBAL);
    typed_call!(
        super::FAMILY,
        0x00e9_40d0,
        material_manager_set_record(e, this, record)
    );
    e.mem.set_u8(this.addr().wrapping_add(4), 1);
}

// Typed from 00e941a0
pub fn vb_set_desc_init_usage(e: &mut Engine, desc: u32) -> u32 {
    let flags = e.mem.u32(desc.wrapping_add(8));
    e.mem
        .set_u32(desc.wrapping_add(0x14), USAGE_STATIC_WRITEONLY);
    if flags & DESC_FLAG_DYNAMIC != 0 {
        e.mem
            .set_u32(desc.wrapping_add(0x14), USAGE_DYNAMIC_WRITEONLY);
    }
    let pool = u32::from(e.mem.u8(DYNAMIC_TEXTURE_FLAG_GLOBAL) == 0);
    e.mem.set_u32(desc.wrapping_add(0x18), pool);
    desc
}

// Typed from 00e941d0
pub fn vb_set_take_fitting_block(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    let base = this.addr();
    let mut node = e.mem.u32(base.wrapping_add(0x2c));
    while node != 0 {
        if e.mem.u32(node.wrapping_add(0x24)) >= size {
            let next = e.mem.u32(node.wrapping_add(0x3c));
            if next != 0 {
                let previous = e.mem.u32(node.wrapping_add(0x40));
                e.mem.set_u32(next.wrapping_add(0x40), previous);
            }
            let previous = e.mem.u32(node.wrapping_add(0x40));
            if previous != 0 {
                let next = e.mem.u32(node.wrapping_add(0x3c));
                e.mem.set_u32(previous.wrapping_add(0x3c), next);
            }
            if node == e.mem.u32(base.wrapping_add(0x2c)) {
                let next = e.mem.u32(node.wrapping_add(0x3c));
                e.mem.set_u32(base.wrapping_add(0x2c), next);
            }
            return node;
        }
        node = e.mem.u32(node.wrapping_add(0x3c));
    }
    0
}

// Typed from 00e94220
pub fn vb_set_insert_block_sorted(e: &mut Engine, this: Ptr, node: u32) {
    let base = this.addr();
    let head = e.mem.u32(base.wrapping_add(0x2c));
    if head == 0 {
        e.mem.set_u32(base.wrapping_add(0x2c), node);
        e.mem.set_u32(node.wrapping_add(0x3c), 0);
        let head = e.mem.u32(base.wrapping_add(0x2c));
        e.mem.set_u32(head.wrapping_add(0x40), 0);
        return;
    }
    let size = e.mem.u32(node.wrapping_add(0x24));
    let mut previous = 0u32;
    let mut current = head;
    while current != 0 {
        if e.mem.u32(current.wrapping_add(0x24)) > size {
            if previous != 0 {
                e.mem.set_u32(previous.wrapping_add(0x3c), node);
            }
            e.mem.set_u32(current.wrapping_add(0x40), node);
            e.mem.set_u32(node.wrapping_add(0x3c), current);
            e.mem.set_u32(node.wrapping_add(0x40), previous);
            if current == e.mem.u32(base.wrapping_add(0x2c)) {
                e.mem.set_u32(base.wrapping_add(0x2c), node);
            }
            return;
        }
        previous = current;
        current = e.mem.u32(current.wrapping_add(0x3c));
    }
    e.mem.set_u32(previous.wrapping_add(0x3c), node);
    e.mem.set_u32(node.wrapping_add(0x40), previous);
    e.mem.set_u32(node.wrapping_add(0x3c), current);
}

// Typed from 00e94290
pub fn vb_free_pools_shutdown(e: &mut Engine) {
    typed_call!(super::FAMILY, 0x00e9_8610, free_chunk_chain_shutdown(e));
    let mut node = e.mem.u32(FREE_CHIPS_HEAD_GLOBAL);
    while node != 0 {
        let next = e.mem.u32(node.wrapping_add(0x3c));
        typed_call!(
            super::FAMILY,
            0x00e9_8640,
            vb_block_chunk_array_destruct(e, Ptr::new(node))
        );
        ni_sized_delete(e, node, CHIP_SIZE);
        node = next;
    }
    e.mem.set_u32(FREE_CHIPS_HEAD_GLOBAL, 0);
}

// Typed from 00e942d0
pub fn vb_block_clear(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for offset in [0u32, 8, 0xc, 0x10, 0x14, 4, 0x18, 0x1c, 0x20, 0x24, 0x28] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(base.wrapping_add(0x36))) {
        let array = e.mem.u32(base.wrapping_add(0x30));
        e.mem.set_u32(array.wrapping_add(index * 4), 0);
        index = (index + 1) & 0xffff;
    }
    e.mem.set_u16(base.wrapping_add(0x36), 0);
    e.mem.set_u16(base.wrapping_add(0x38), 0);
    e.mem.set_u32(base.wrapping_add(0x3c), 0);
    e.mem.set_u32(base.wrapping_add(0x40), 0);
}

// Typed from 00e94390
pub fn vb_chip_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    packer_array_delete_with(e, this, flags, CHIP_ARRAY_VTABLE)
}

// Typed from 00e943c0
pub fn vb_set_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let size = |e: &Engine| u32::from(e.mem.u16(base.wrapping_add(0x26)));
    if size(e) != 0 {
        let mut index = 0u32;
        loop {
            if let Some(chip) = take_from_array(
                e,
                base.wrapping_add(0x20),
                base.wrapping_add(0x26),
                base.wrapping_add(0x28),
                index,
            ) {
                if chip != 0 {
                    let buffer = e.mem.u32(chip.wrapping_add(8));
                    if buffer != 0 {
                        engine_core::native_draw::release(e, buffer);
                        e.mem.set_u32(chip.wrapping_add(8), 0);
                    }
                    typed_call!(
                        super::FAMILY,
                        0x00e9_42d0,
                        vb_block_clear(e, Ptr::new(chip))
                    );
                    push_free_chip(e, chip);
                }
            }
            index += 1;
            if index >= size(e) {
                break;
            }
        }
    }
    let buffer = e.mem.u32(base.wrapping_add(0x10));
    if buffer != 0 {
        engine_core::native_draw::release(e, buffer);
    }
    e.mem.set_u32(base.wrapping_add(0x10), 0);
    let elements = e.mem.u32(base.wrapping_add(0x20));
    e.mem.set_u32(base.wrapping_add(0x1c), BLOCK_ARRAY_VTABLE);
    ni_free(e, elements);
}

// Typed from 00e944f0
pub fn vb_free_chips_refill(e: &mut Engine) {
    let mut made = 0u32;
    while made < e.mem.u32(CHIP_REFILL_COUNT_GLOBAL) {
        let block = ni_new(e, CHIP_SIZE);
        let chip = if block != 0 {
            e.mem.set_u16(block.wrapping_add(0x3a), 1);
            e.mem.set_u16(block.wrapping_add(0x34), 0);
            e.mem.set_u16(block.wrapping_add(0x36), 0);
            e.mem.set_u16(block.wrapping_add(0x38), 0);
            e.mem.set_u32(block.wrapping_add(0x30), 0);
            e.mem
                .set_u32(block.wrapping_add(0x2c), CHIP_PRIMITIVE_ARRAY_VTABLE);
            typed_call!(
                super::FAMILY,
                0x00e9_42d0,
                vb_block_clear(e, Ptr::new(block))
            );
            block
        } else {
            0
        };
        push_free_chip(e, chip);
        made += 1;
    }
}

// Typed from 00e94580
pub fn vb_set_create_block(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    let base = this.addr();
    let mut size = size;
    if e.mem.u32(base.wrapping_add(8)) & BLOCK_FLAG_EXACT_SIZE == 0 {
        let least = e.mem.u32(base.wrapping_add(0xc));
        if size <= least {
            size = least;
        }
    }
    e.with_stack(8, |e, words| {
        let out = words.addr();
        let local = out + 4;
        let device = e.mem.u32(base.wrapping_add(0x10));
        let pool = e.mem.u32(base.wrapping_add(0x18));
        let format = e.mem.u32(base.wrapping_add(4));
        let usage = e.mem.u32(base.wrapping_add(0x14));
        e.mem.set_u32(out, 0);
        if engine_core::native_draw::make_buffer(
            e,
            device,
            engine_core::native_draw::NewBuffer {
                index: false,
                length: size,
                usage,
                format,
                pool,
                shared: 0,
            },
            out,
        )
        .i32()
            < 0
        {
            return 0;
        }
        let mut chip = e.mem.u32(FREE_CHIPS_HEAD_GLOBAL);
        if chip == 0 {
            typed_call!(super::FAMILY, 0x00e9_44f0, vb_free_chips_refill(e));
            chip = e.mem.u32(FREE_CHIPS_HEAD_GLOBAL);
        }
        let next = e.mem.u32(chip.wrapping_add(0x3c));
        e.mem.set_u32(FREE_CHIPS_HEAD_GLOBAL, next);
        if next != 0 {
            e.mem.set_u32(next.wrapping_add(0x40), 0);
        }
        e.mem.set_u32(chip.wrapping_add(0x3c), 0);
        e.mem.set_u32(chip.wrapping_add(0x40), 0);
        e.mem.set_u32(chip, base);
        let buffer = e.mem.u32(out);
        e.mem.set_u32(chip.wrapping_add(8), buffer);
        e.mem.set_u32(chip.wrapping_add(0xc), size);
        e.mem.set_u32(chip.wrapping_add(0x24), size);
        e.mem.set_u32(chip.wrapping_add(0x28), size);
        for (from, to) in [(4u32, 0x10u32), (8, 0x14), (0x18, 0x1c), (0x14, 0x18)] {
            let word = e.mem.u32(base.wrapping_add(from));
            e.mem.set_u32(chip.wrapping_add(to), word);
        }
        e.mem.set_u32(local, chip);
        let index = e
            .call(ARRAY_ADD, &args![base.wrapping_add(0x1c), local])
            .u32();
        e.mem.set_u32(chip.wrapping_add(4), index);
        chip
    })
}

// Typed from 00e94810
pub fn vb_set_map_base_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[VB_SET_MAP_BASE_VTABLE])
}

// Typed from 00e94850
pub fn vb_set_map_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[VB_SET_MAP_VTABLE, VB_SET_MAP_BASE_VTABLE])
}

// Typed from 00e94d70
pub fn unshared_geometry_group_create(e: &mut Engine) -> u32 {
    let group = e.mem.u32(UNSHARED_GROUP_SINGLETON_GLOBAL);
    if group != 0 {
        return group;
    }
    let block = ni_new(e, GEOMETRY_GROUP_SIZE);
    if block == 0 {
        e.mem.set_u32(UNSHARED_GROUP_SINGLETON_GLOBAL, 0);
        return 0;
    }
    let _: Ptr = typed_call!(
        super::FAMILY,
        0x00e9_86f0,
        geometry_group_base_construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, UNSHARED_GROUP_VTABLE);
    e.mem.set_u32(UNSHARED_GROUP_SINGLETON_GLOBAL, block);
    block
}

// Typed from 00e984d0
pub fn stream_invoke_and_advance(e: &mut Engine, object: u32, first: u32, second: u32) -> u32 {
    let function = e.mem.u32(object.wrapping_add(0xc));
    let answer = e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), 1);
        e.call(function, &args![object, first, second, local, 1u32])
            .u32()
    });
    let total = e.mem.u32(object.wrapping_add(4)).wrapping_add(answer);
    e.mem.set_u32(object.wrapping_add(4), total);
    answer
}

// Typed from 00e98500
pub fn vb_block_free_chunk(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let base = this.addr();
    let array = e.mem.u32(base.wrapping_add(0x30));
    let chunk = e.mem.u32(array.wrapping_add(index.wrapping_mul(4)));
    if chunk == 0 {
        return 0;
    }
    let size = e.mem.u32(chunk.wrapping_add(0x14));
    let below = e.mem.u32(base.wrapping_add(0x20)).wrapping_sub(size);
    if below == e.mem.u32(chunk.wrapping_add(0xc)) {
        e.mem.set_u32(base.wrapping_add(0x20), 0);
        let mut slot = array;
        for _ in 0..index {
            let other = e.mem.u32(slot);
            if other != 0 {
                let end = e
                    .mem
                    .u32(other.wrapping_add(0x14))
                    .wrapping_add(e.mem.u32(other.wrapping_add(0xc)));
                if end > e.mem.u32(base.wrapping_add(0x20)) {
                    e.mem.set_u32(base.wrapping_add(0x20), end);
                }
            }
            slot = slot.wrapping_add(4);
        }
    }
    let free = e
        .mem
        .u32(base.wrapping_add(0xc))
        .wrapping_sub(e.mem.u32(base.wrapping_add(0x20)));
    let used = e.mem.u32(base.wrapping_add(0x28)).wrapping_add(size);
    e.mem.set_u32(base.wrapping_add(0x28), used);
    e.mem.set_u32(base.wrapping_add(0x24), free);
    e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), 0);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                Ptr::new(base.wrapping_add(0x2c)),
                index,
                word
            )
        );
    });
    e.mem.set_u32(chunk.wrapping_add(0x1c), 0);
    let head = e.mem.u32(FREE_CHUNKS_HEAD_GLOBAL);
    e.mem.set_u32(chunk.wrapping_add(0x18), head);
    let head = e.mem.u32(FREE_CHUNKS_HEAD_GLOBAL);
    if head != 0 {
        e.mem.set_u32(head.wrapping_add(0x1c), chunk);
    }
    e.mem.set_u32(FREE_CHUNKS_HEAD_GLOBAL, chunk);
    size
}

// Typed from 00e985a0
pub fn free_chunk_chain_refill(e: &mut Engine) {
    let mut made = 0u32;
    while made < e.mem.u32(CHUNK_REFILL_COUNT_GLOBAL) {
        let block = ni_new(e, CHUNK_SIZE);
        if block != 0 {
            for offset in [0u32, 4, 8, 0xc, 0x14, 0x10, 0x18, 0x1c] {
                e.mem.set_u32(block.wrapping_add(offset), 0);
            }
        }
        let head = e.mem.u32(FREE_CHUNKS_HEAD_GLOBAL);
        if head != 0 {
            e.mem.set_u32(head.wrapping_add(0x1c), block);
        }
        let head = e.mem.u32(FREE_CHUNKS_HEAD_GLOBAL);
        e.mem.set_u32(block.wrapping_add(0x18), head);
        e.mem.set_u32(block.wrapping_add(0x1c), 0);
        made += 1;
        e.mem.set_u32(FREE_CHUNKS_HEAD_GLOBAL, block);
    }
}

// Typed from 00e98610
pub fn free_chunk_chain_shutdown(e: &mut Engine) {
    let mut record = e.mem.u32(FREE_CHUNKS_HEAD_GLOBAL);
    while record != 0 {
        let next = e.mem.u32(record.wrapping_add(0x18));
        e.mem.set_u32(record.wrapping_add(8), 0);
        ni_sized_delete(e, record, CHUNK_SIZE);
        record = next;
    }
    e.mem.set_u32(FREE_CHUNKS_HEAD_GLOBAL, 0);
}

// Typed from 00e98640
pub fn vb_block_chunk_array_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let elements = e.mem.u32(base.wrapping_add(0x30));
    e.mem.set_u32(base.wrapping_add(0x2c), CHIP_ARRAY_VTABLE);
    ni_free(e, elements);
}

// Typed from 00e98660
pub fn vb_block_alloc_chunk(e: &mut Engine, this: Ptr, size: u32) -> u32 {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x24)) < size {
        return 0;
    }
    let mut chunk = e.mem.u32(FREE_CHUNKS_HEAD_GLOBAL);
    if chunk == 0 {
        typed_call!(super::FAMILY, 0x00e9_85a0, free_chunk_chain_refill(e));
        chunk = e.mem.u32(FREE_CHUNKS_HEAD_GLOBAL);
    }
    let next = e.mem.u32(chunk.wrapping_add(0x18));
    e.mem.set_u32(FREE_CHUNKS_HEAD_GLOBAL, next);
    if next != 0 {
        e.mem.set_u32(next.wrapping_add(0x1c), 0);
    }
    e.mem.set_u32(chunk.wrapping_add(0x18), 0);
    e.mem.set_u32(chunk.wrapping_add(0x1c), 0);
    e.mem.set_u32(chunk.wrapping_add(4), base);
    let buffer = e.mem.u32(base.wrapping_add(8));
    e.mem.set_u32(chunk.wrapping_add(8), buffer);
    let offset = e.mem.u32(base.wrapping_add(0x20));
    e.mem.set_u32(chunk.wrapping_add(0xc), offset);
    e.mem.set_u32(chunk.wrapping_add(0x14), size);
    for (at, grows) in [(0x20u32, true), (0x24, false), (0x28, false)] {
        let value = e.mem.u32(base.wrapping_add(at));
        let value = if grows {
            value.wrapping_add(size)
        } else {
            value.wrapping_sub(size)
        };
        e.mem.set_u32(base.wrapping_add(at), value);
    }
    let index = e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), chunk);
        engine_core::typed_call!(crate::collision::FAMILY, 0x00a6_4330, crate::collision::union_bv::array_add_first_empty(e, crate::word_as(base.wrapping_add(0x2c)), crate::word_as(word)); registers base.wrapping_add(0x2c), word)
            .u32()
    });
    e.mem.set_u32(chunk, index);
    chunk
}

// Typed from 00e986f0
pub fn geometry_group_base_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, GEOMETRY_GROUP_BASE_VTABLE);
    e.call(
        IMPORT_INTERLOCKED_EXCHANGE,
        &args![base.wrapping_add(4), 0u32],
    );
    e.mem.set_u32(base.wrapping_add(8), 0);
    this
}

// Typed from 00e98710
pub fn geometry_group_base_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, GEOMETRY_GROUP_BASE_VTABLE);
    let held = e.mem.u32(base.wrapping_add(8));
    if held != 0 {
        e.vcall(held, SLOT_COM_RELEASE, &args![]);
    }
}

// Typed from 00e987c0
pub fn dynamic_vb_alloc_range(
    e: &mut Engine,
    this: Ptr,
    size: u32,
    offset_out: u32,
    flags_out: u32,
    discard: u8,
    write_only: u8,
) -> u32 {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(8)) < size {
        let buffer = e.mem.u32(base.wrapping_add(0x10));
        if buffer != 0 {
            engine_core::native_draw::release(e, buffer);
        }
        e.mem.set_u32(base.wrapping_add(0x10), 0);
        let capacity = if size & 0xf != 0 {
            (size & 0xffff_fff0).wrapping_add(0x20)
        } else {
            size
        };
        e.mem.set_u32(base.wrapping_add(8), capacity);
    }
    if e.mem.u32(base.wrapping_add(0x10)) == 0 {
        let usage = if write_only != 0 {
            DYN_VB_USAGE_WRITEONLY
        } else {
            DYN_VB_USAGE_DEFAULT
        };
        let device = e.mem.u32(base.wrapping_add(0xc));
        let format = e.mem.u32(base.wrapping_add(4));
        let capacity = e.mem.u32(base.wrapping_add(8));
        let result = engine_core::native_draw::make_buffer(
            e,
            device,
            engine_core::native_draw::NewBuffer {
                index: false,
                length: capacity,
                usage,
                format,
                pool: 0u32,
                shared: 0,
            },
            base.wrapping_add(0x10),
        )
        .i32();
        if result >= 0 {
            e.mem.set_u32(base.wrapping_add(0x14), 0);
        }
    }
    let used = e.mem.u32(base.wrapping_add(0x14));
    if discard == 0 && e.mem.u32(base.wrapping_add(8)).wrapping_sub(used) >= size {
        e.mem.set_u32(offset_out, used);
        e.mem
            .set_u32(base.wrapping_add(0x14), used.wrapping_add(size));
        e.mem.set_u32(flags_out, LOCK_APPEND);
    } else {
        e.mem.set_u32(offset_out, 0);
        e.mem.set_u32(base.wrapping_add(0x14), size);
        e.mem.set_u32(flags_out, LOCK_DISCARD);
    }
    if e.mem.u32(offset_out) == 0 {
        e.mem.set_u32(flags_out, LOCK_DISCARD);
    }
    e.mem.u32(base.wrapping_add(0x10))
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e9_3f50, set_active_renderer(u32)),
        entry!(0x00e9_3fb0, material_copy_update(Ptr, u32) -> bool),
        entry!(0x00e9_4050, material_manager_apply(Ptr, u32)),
        entry!(0x00e9_4070, material_manager_purge_record(Ptr, u32)),
        entry!(0x00e9_40a0, material_manager_purge_default(Ptr)),
        entry!(0x00e9_40d0, material_manager_set_record(Ptr, u32)),
        entry!(0x00e9_4130, material_manager_set_default(Ptr)),
        entry!(0x00e9_41a0, vb_set_desc_init_usage(u32) -> u32),
        entry!(0x00e9_41d0, vb_set_take_fitting_block(Ptr, u32) -> u32),
        entry!(0x00e9_4220, vb_set_insert_block_sorted(Ptr, u32)),
        entry!(0x00e9_4290, vb_free_pools_shutdown()),
        entry!(0x00e9_42d0, vb_block_clear(Ptr)),
        entry!(0x00e9_4390, vb_chip_array_delete(Ptr, u32) -> Ptr),
        entry!(0x00e9_43c0, vb_set_destruct(Ptr)),
        entry!(0x00e9_44f0, vb_free_chips_refill()),
        entry!(0x00e9_4580, vb_set_create_block(Ptr, u32) -> u32),
        entry!(0x00e9_4810, vb_set_map_base_delete(Ptr, u32) -> Ptr),
        entry!(0x00e9_4850, vb_set_map_delete(Ptr, u32) -> Ptr),
        entry!(0x00e9_4d70, unshared_geometry_group_create() -> u32),
        entry!(0x00e9_84d0, stream_invoke_and_advance(u32, u32, u32) -> u32),
        entry!(0x00e9_8500, vb_block_free_chunk(Ptr, u32) -> u32),
        entry!(0x00e9_85a0, free_chunk_chain_refill()),
        entry!(0x00e9_8610, free_chunk_chain_shutdown()),
        entry!(0x00e9_8640, vb_block_chunk_array_destruct(Ptr)),
        entry!(0x00e9_8660, vb_block_alloc_chunk(Ptr, u32) -> u32),
        entry!(0x00e9_86f0, geometry_group_base_construct(Ptr) -> Ptr),
        entry!(0x00e9_8710, geometry_group_base_destruct(Ptr)),
        entry!(
            0x00e9_87c0,
            dynamic_vb_alloc_range(Ptr, u32, u32, u32, u8, u8) -> u32
        ),
    ]
}
