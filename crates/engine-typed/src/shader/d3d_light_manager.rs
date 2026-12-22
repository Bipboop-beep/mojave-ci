//! `NiDX9LightManager` and `NiDX9LightManager::LightEntry` (`gamebryo-062`, 16 functions from
//! `run_00e89ed0`).

use super::d3d_geometry_buffers::{delete_map, destruct_map};
use super::d3d_vb_blocks::copy_x87_float;
use crate::nimain::helpers::{ni_alloc, ni_new, ni_sized_delete};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_fistp64_chop, x87_load32, x87_load64, x87_m32, x87_mul, x87_quiet_bits,
    x87_store32, X87Ext,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const LIGHT_MAP_BASE_VTABLE: u32 = 0x010e_fdd8;
const LIGHT_MAP_VTABLE: u32 = 0x010e_fdf8;

const NODE_POOL_LOCK: u32 = 0x011c_5f80;
const NODE_POOL_LOCK_COUNT: u32 = 0x011c_5f84;
const NODE_POOL_FREE_LIST: u32 = 0x011c_5f58;

const PI_DOUBLE_GLOBAL: u32 = 0x0101_ff40;
const NINETY_DOUBLE_GLOBAL: u32 = 0x0106_6808;
const LIGHT_RANGE_GLOBAL: u32 = 0x0126_f9c4;
const LEAST_DIMMER_GLOBAL: u32 = 0x0101_3ea4;
const AMBIENT_SCALE_GLOBAL: u32 = 0x0101_e568;

const LIGHT_MAP_BUCKETS: u32 = 0x25;
const LIGHT_MAP_BUCKET_BYTES: u32 = LIGHT_MAP_BUCKETS * 4;
const LIGHT_BITSET_BYTES: u32 = 0x200;
const LIGHT_INDEX_CAPACITY: u32 = 0x1000;
const LIGHT_INDEX_MASK: u32 = LIGHT_INDEX_CAPACITY - 1;
const D3DLIGHT9_BYTES: u32 = 0x68;
const LIGHT_ENTRY_SIZE: u32 = 0x74;
const MAX_ACTIVE_LIGHTS: u32 = 8;

const SLOT_MAP_HASH: u32 = 0x04;
const SLOT_COM_ADD_REF: u32 = 0x04;
const SLOT_COM_RELEASE: u32 = 0x08;
const SLOT_RENDER_STATE_SET: u32 = 0x68;
const SLOT_DEVICE_SET_LIGHT: u32 = 0xcc;
const SLOT_DEVICE_LIGHT_ENABLE: u32 = 0xd4;

fn set_render_state(e: &mut Engine, base: u32, state: u32, value: u32) {
    let render_state = e.mem.u32(base.wrapping_add(0x20));
    e.vcall(
        render_state,
        SLOT_RENDER_STATE_SET,
        &args![state, value, 0u32, 0u32],
    );
}

pub(super) fn return_node_to_pool(e: &mut Engine, list: u32, node: u32) {
    e.mem.set_u32(node.wrapping_add(8), 0);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, Ptr::new(NODE_POOL_LOCK), 0)
    );
    e.mem.set_u32(node.wrapping_add(4), 0);
    let free = e.mem.u32(NODE_POOL_FREE_LIST);
    e.mem.set_u32(node, free);
    let count = e.mem.u32(NODE_POOL_LOCK_COUNT).wrapping_sub(1);
    e.mem.set_u32(NODE_POOL_LOCK_COUNT, count);
    e.mem.set_u32(NODE_POOL_FREE_LIST, node);
    if count == 0 {
        e.mem.set_u32_release(NODE_POOL_LOCK, 0);
    }
    let left = e.mem.u32(list.wrapping_add(8));
    e.mem.set_u32(list.wrapping_add(8), left.wrapping_sub(1));
}

fn pop_light_node(e: &mut Engine, list: u32) -> u32 {
    let node = e.mem.u32(list);
    unlink_head(e, list, node);
    let light = e.mem.u32(node.wrapping_add(8));
    return_node_to_pool(e, list, node);
    light
}

pub(super) fn unlink_head(e: &mut Engine, list: u32, node: u32) {
    let next = e.mem.u32(node);
    e.mem.set_u32(list, next);
    if next != 0 {
        e.mem.set_u32(next.wrapping_add(4), 0);
    } else {
        e.mem.set_u32(list.wrapping_add(4), 0);
    }
}

pub(super) fn unlink_middle(e: &mut Engine, list: u32, node: u32) {
    let previous = e.mem.u32(node.wrapping_add(4));
    let next = e.mem.u32(node);
    if previous != 0 {
        e.mem.set_u32(previous, next);
    }
    if next != 0 {
        e.mem.set_u32(next.wrapping_add(4), previous);
    }
    return_node_to_pool(e, list, node);
}

fn clear_light_bit(e: &mut Engine, base: u32, index: u32) {
    let word = base.wrapping_add(0x3c).wrapping_add((index >> 5) * 4);
    let bits = e.mem.u32(word);
    e.mem.set_u32(word, bits & !(1u32 << (index & 0x1f)));
}

fn ambient_byte(value: f64) -> u32 {
    let bytes = x87_fistp64_chop(X87Ext::from(value)).to_le_bytes();
    let low = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    low.min(0xff)
}

fn remove_light_from_map(e: &mut Engine, map: Ptr, light: u32) {
    let _: bool = typed_call!(
        crate::dispatch::FAMILY,
        0x00e9_1fd0,
        crate::dispatch::object_callbacks::remove_at_get_slot(e, map, light)
    );
}

fn remove_light_from_list(e: &mut Engine, list: u32, slot: u32) {
    let _: u32 = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_c730,
        crate::cell_refs::reference_lifecycle::tesobjectrefr_update_frame_bytes_3(
            e,
            Ptr::new(list),
            slot,
        )
    );
}

// Typed from 00e8b170
pub fn light_manager_reset(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    set_render_state(e, base, 0x8b, 0);
    set_render_state(e, base, 0x89, 0);
    e.mem.set_u32(base.wrapping_add(0x30), 0);
    e.mem.set_u8(base.wrapping_add(0x2d), 0);
    e.mem.set_u32(base.wrapping_add(0x34), 0);
    set_render_state(e, base, 0x94, 0);
    set_render_state(e, base, 0x93, 0);
    set_render_state(e, base, 0x91, 0);
    e.mem.set_u8(base.wrapping_add(0x2c), 0);
    let value = e.mem.u32(base.wrapping_add(0x24));
    e.mem.set_u32(base.wrapping_add(0x28), value);
}

// Typed from 00e8b1f0
pub fn light_manager_alloc_index(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let start = e.mem.u32(base.wrapping_add(0x38));
    let mut index = start;
    loop {
        let bit = 1u32 << (index & 0x1f);
        let word = base
            .wrapping_add(0x3c)
            .wrapping_add((index >> 5).wrapping_mul(4));
        if e.mem.u32(word) & bit == 0 {
            let bits = e.mem.u32(word);
            e.mem.set_u32(word, bits | bit);
            e.mem.set_u32(
                base.wrapping_add(0x38),
                index.wrapping_add(1) & LIGHT_INDEX_MASK,
            );
            return index;
        }
        index = index.wrapping_add(1);
        if index == LIGHT_INDEX_CAPACITY {
            index = 0;
        }
        if index == start {
            return u32::MAX;
        }
    }
}

// Typed from 00e8b250
pub fn light_entry_update(e: &mut Engine, this: Ptr, light: u32) -> bool {
    let base = this.addr();
    let revision = e.mem.u32(light.wrapping_add(0xa8));
    if e.mem.u32(base.wrapping_add(0x68)) == revision {
        return false;
    }
    e.mem.set_u32(base.wrapping_add(0x68), revision);
    let _: u32 = typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, base, 0, D3DLIGHT9_BYTES)
    );
    let kind = e.mem.u8(light.wrapping_add(0x9d));
    let positioned = match kind {
        2 => {
            e.mem.set_u32(base, 1);
            for i in 0..3u32 {
                copy_x87_float(
                    e,
                    light.wrapping_add(0x8c + 4 * i),
                    base.wrapping_add(0x34 + 4 * i),
                );
            }
            true
        }
        3 => {
            e.mem.set_u32(base, 3);
            for i in 0..3u32 {
                copy_x87_float(
                    e,
                    light.wrapping_add(0xf0 + 4 * i),
                    base.wrapping_add(0x40 + 4 * i),
                );
            }
            false
        }
        4 => {
            e.mem.set_u32(base, 2);
            for i in 0..3u32 {
                copy_x87_float(
                    e,
                    light.wrapping_add(0x8c + 4 * i),
                    base.wrapping_add(0x34 + 4 * i),
                );
            }
            for i in 0..3u32 {
                copy_x87_float(
                    e,
                    light.wrapping_add(0xfc + 4 * i),
                    base.wrapping_add(0x40 + 4 * i),
                );
            }
            e.mem.set_u32(base.wrapping_add(0x60), x87_store32(0.0));
            let angle = x87_load32(e.mem.u32(light.wrapping_add(0x108)));
            let angle = x87_mul(angle, f64::from_bits(e.mem.u64(PI_DOUBLE_GLOBAL)));
            let angle = x87_div(angle, f64::from_bits(e.mem.u64(NINETY_DOUBLE_GLOBAL)));
            e.mem.set_u32(base.wrapping_add(0x64), x87_store32(angle));
            copy_x87_float(e, light.wrapping_add(0x110), base.wrapping_add(0x50));
            true
        }
        _ => false,
    };
    if positioned {
        for i in 0..3u32 {
            copy_x87_float(
                e,
                light.wrapping_add(0xf0 + 4 * i),
                base.wrapping_add(0x54 + 4 * i),
            );
        }
        copy_x87_float(e, LIGHT_RANGE_GLOBAL, base.wrapping_add(0x4c));
    }
    let dimmer = x87_load32(x87_quiet_bits(e.mem.u32(light.wrapping_add(0xc4))));
    let mut products = [0u32; 9];
    for (i, offset) in (0xc8u32..0xe8).step_by(4).enumerate() {
        let component = x87_load32(e.mem.u32(light.wrapping_add(offset)));
        products[i] = x87_store32(x87_mul(component, dimmer));
    }
    products[8] = x87_store32(x87_mul(
        dimmer,
        x87_m32(e.mem.u32(light.wrapping_add(0xe8))),
    ));
    let one = x87_store32(1.0);
    for (i, to) in [0x24u32, 0x28, 0x2c].iter().enumerate() {
        e.mem
            .set_u32(base.wrapping_add(*to), x87_quiet_bits(products[i]));
    }
    e.mem.set_u32(base.wrapping_add(0x30), one);
    for (i, to) in [0x4u32, 0x8, 0xc].iter().enumerate() {
        e.mem
            .set_u32(base.wrapping_add(*to), x87_quiet_bits(products[3 + i]));
    }
    e.mem.set_u32(base.wrapping_add(0x10), one);
    for (i, to) in [0x14u32, 0x18, 0x1c].iter().enumerate() {
        e.mem
            .set_u32(base.wrapping_add(*to), x87_quiet_bits(products[6 + i]));
    }
    e.mem.set_u32(base.wrapping_add(0x20), one);
    true
}

// Typed from 00e8b490
pub fn map_item_set_pair(e: &mut Engine, _unused_this: Ptr, item: Ptr, key: u32, value: u32) {
    e.mem.set_u32(item.addr().wrapping_add(4), key);
    e.mem.set_u32(item.addr().wrapping_add(8), value);
}

// Typed from 00e8b4b0
pub fn light_entry_construct(e: &mut Engine, this: Ptr, light: u32, index: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(0x6c), index);
    e.mem.set_u32(base.wrapping_add(0x68), 0);
    e.mem.set_u8(base.wrapping_add(0x70), 0);
    e.mem.set_u8(base.wrapping_add(0x71), 0);
    let _: bool = typed_call!(
        super::FAMILY,
        0x00e8_b250,
        light_entry_update(e, this, light)
    );
    this
}

// Typed from 00e8b4e0
pub fn light_map_base_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[LIGHT_MAP_BASE_VTABLE])
}

// Typed from 00e8b520
pub fn light_map_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[LIGHT_MAP_VTABLE, LIGHT_MAP_BASE_VTABLE])
}

// Typed from 00e8b560
pub fn light_manager_disable_all(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x18)) != 0 {
        loop {
            let light = pop_light_node(e, base.wrapping_add(0x10));
            let entry = e.mem.u32(light.wrapping_add(0xec));
            let device = e.mem.u32(base.wrapping_add(0x1c));
            let index = e.mem.u32(entry.wrapping_add(0x6c));
            e.vcall(device, SLOT_DEVICE_LIGHT_ENABLE, &args![index, 0u32]);
            e.mem.set_u8(entry.wrapping_add(0x71), 0);
            if e.mem.u32(base.wrapping_add(0x18)) == 0 {
                break;
            }
        }
    }
    let value = e.mem.u32(base.wrapping_add(0x24));
    e.mem.set_u32(base.wrapping_add(0x28), value);
}

// Typed from 00e8b5f0
pub fn light_list_add_head(e: &mut Engine, this: Ptr, item: Ptr) {
    let list = this.addr();
    let count_at = list.wrapping_add(8);
    let node = typed_call!(
        crate::draw_f::FAMILY,
        0x0043_a010,
        crate::draw_f::helpers::allocate_node(e, Ptr::new(count_at))
    )
    .addr();
    let value = e.mem.u32(item.addr());
    e.mem.set_u32(node.wrapping_add(8), value);
    e.mem.set_u32(node.wrapping_add(4), 0);
    let head = e.mem.u32(list);
    e.mem.set_u32(node, head);
    let head = e.mem.u32(list);
    let count = e.mem.u32(count_at).wrapping_add(1);
    if head != 0 {
        e.mem.set_u32(head.wrapping_add(4), node);
        e.mem.set_u32(count_at, count);
        e.mem.set_u32(list, node);
    } else {
        e.mem.set_u32(count_at, count);
        e.mem.set_u32(list.wrapping_add(4), node);
        e.mem.set_u32(list, node);
    }
}

// Typed from 00e8b630
pub fn light_manager_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    while e.mem.u32(base.wrapping_add(0xc)) != 0 {
        let item = typed_call!(
            crate::nimain::FAMILY,
            0x00ee_8ac0,
            crate::nimain::gpu_program_cache::map_get_first_pos(e, this)
        );
        let light = e.mem.u32(item.wrapping_add(4));
        let entry = e.mem.u32(item.wrapping_add(8));
        if e.mem.u32(item) == 0 {
            let mut index = e
                .vcall(base, SLOT_MAP_HASH, &args![light])
                .u32()
                .wrapping_add(1);
            if index < e.mem.u32(base.wrapping_add(4)) {
                let buckets = e.mem.u32(base.wrapping_add(8));
                while e.mem.u32(buckets.wrapping_add(index.wrapping_mul(4))) == 0 {
                    index = index.wrapping_add(1);
                    if index >= e.mem.u32(base.wrapping_add(4)) {
                        break;
                    }
                }
            }
        }
        remove_light_from_map(e, this, light);
        e.mem.set_u32(light.wrapping_add(0xec), 0);
        let index = e.mem.u32(entry.wrapping_add(0x6c));
        clear_light_bit(e, base, index);
        ni_sized_delete(e, entry, LIGHT_ENTRY_SIZE);
    }
    while e.mem.u32(base.wrapping_add(0x18)) != 0 {
        pop_light_node(e, base.wrapping_add(0x10));
    }
    let device = e.mem.u32(base.wrapping_add(0x1c));
    if device != 0 {
        e.vcall(device, SLOT_COM_RELEASE, &args![]);
        e.mem.set_u32(base.wrapping_add(0x1c), 0);
    }
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x004e_d900,
        crate::main_unit::script_profiler::ni_t_pointer_list_base_remove_all(
            e,
            crate::word_as(base.wrapping_add(0x10))
        )
    );
    destruct_map(e, base, LIGHT_MAP_VTABLE, LIGHT_MAP_BASE_VTABLE);
}

// Typed from 00e8b740
pub fn light_manager_apply_effects(e: &mut Engine, this: Ptr, state: u32) {
    let base = this.addr();
    let list = base.wrapping_add(0x10);
    let zero = x87_store32(0.0);
    let mut sums = [zero; 3];
    let mut node = e.mem.u32(list);
    while node != 0 {
        let light = e.mem.u32(node.wrapping_add(8));
        node = e.mem.u32(node);
        let entry = e.mem.u32(light.wrapping_add(0xec));
        e.mem.set_u8(entry.wrapping_add(0x70), 1);
    }
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        if e.mem.u8(base.wrapping_add(0x2d)) == 0 {
            return;
        }
        let mut item = if state != 0 {
            e.mem.u32(state.wrapping_add(0xc))
        } else {
            0
        };
        let mut set = 0u32;
        while item != 0 {
            if set >= MAX_ACTIVE_LIGHTS {
                break;
            }
            let light = e.mem.u32(item.wrapping_add(4));
            item = e.mem.u32(item);
            e.mem.set_u32(slot, light);
            if e.mem.u8(light.wrapping_add(0x9c)) == 0 {
                continue;
            }
            let least = x87_load32(e.mem.u32(LEAST_DIMMER_GLOBAL));
            let dimmer_bits = e.mem.u32(light.wrapping_add(0xc4));
            if least > x87_m32(dimmer_bits) {
                continue;
            }
            if e.mem.u8(light.wrapping_add(0x9d)) == 0 {
                let dimmer = x87_load32(x87_quiet_bits(dimmer_bits));
                let red = x87_mul(x87_load32(e.mem.u32(light.wrapping_add(0xc8))), dimmer);
                sums[0] = x87_store32(x87_add(red, x87_load32(sums[0])));
                let green = x87_mul(x87_load32(e.mem.u32(light.wrapping_add(0xcc))), dimmer);
                sums[1] = x87_store32(x87_add(green, x87_m32(sums[1])));
                let blue = x87_mul(dimmer, x87_m32(e.mem.u32(light.wrapping_add(0xd0))));
                sums[2] = x87_store32(x87_add(blue, x87_m32(sums[2])));
                continue;
            }
            let mut entry = e.mem.u32(light.wrapping_add(0xec));
            let send = if entry == 0 {
                let index = typed_call!(
                    super::FAMILY,
                    0x00e8_b1f0,
                    light_manager_alloc_index(e, this)
                );
                if index == u32::MAX {
                    continue;
                }
                let block = ni_new(e, LIGHT_ENTRY_SIZE);
                entry = if block != 0 {
                    typed_call!(
                        super::FAMILY,
                        0x00e8_b4b0,
                        light_entry_construct(e, Ptr::new(block), light, index)
                    )
                    .addr()
                } else {
                    0
                };
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00b5_7ea0,
                    crate::dispatch::object_callbacks::set_at_initialize_slot(
                        e, this, light, entry
                    )
                );
                e.mem.set_u32(light.wrapping_add(0xec), entry);
                true
            } else {
                typed_call!(
                    super::FAMILY,
                    0x00e8_b250,
                    light_entry_update(e, Ptr::new(entry), light)
                )
            };
            if send {
                let device = e.mem.u32(base.wrapping_add(0x1c));
                let index = e.mem.u32(entry.wrapping_add(0x6c));
                e.vcall(device, SLOT_DEVICE_SET_LIGHT, &args![index, entry]);
            }
            if e.mem.u8(entry.wrapping_add(0x71)) == 0 {
                typed_call!(
                    super::FAMILY,
                    0x00e8_b5f0,
                    light_list_add_head(e, Ptr::new(list), Ptr::new(slot))
                );
            }
            e.mem.set_u8(entry.wrapping_add(0x70), 0);
            set += 1;
        }
    });
    let mut node = e.mem.u32(list);
    while node != 0 {
        let light = e.mem.u32(node.wrapping_add(8));
        let entry = e.mem.u32(light.wrapping_add(0xec));
        let current = node;
        node = e.mem.u32(node);
        if e.mem.u8(entry.wrapping_add(0x70)) == 0 {
            continue;
        }
        let device = e.mem.u32(base.wrapping_add(0x1c));
        let index = e.mem.u32(entry.wrapping_add(0x6c));
        e.vcall(device, SLOT_DEVICE_LIGHT_ENABLE, &args![index, 0u32]);
        e.mem.set_u8(entry.wrapping_add(0x71), 0);
        if current == e.mem.u32(list) {
            pop_light_node(e, base.wrapping_add(0x10));
        } else if current == e.mem.u32(list.wrapping_add(4)) {
            let _: u32 = typed_call!(
                crate::forms::FAMILY,
                0x004e_df00,
                crate::forms::methods::update_m_pk_tail(e, Ptr::new(list))
            );
        } else {
            unlink_middle(e, base.wrapping_add(0x10), current);
        }
    }
    let mut node = e.mem.u32(list);
    while node != 0 {
        let light = e.mem.u32(node.wrapping_add(8));
        let entry = e.mem.u32(light.wrapping_add(0xec));
        node = e.mem.u32(node);
        if e.mem.u8(entry.wrapping_add(0x70)) == 0 && e.mem.u8(entry.wrapping_add(0x71)) == 0 {
            let device = e.mem.u32(base.wrapping_add(0x1c));
            let index = e.mem.u32(entry.wrapping_add(0x6c));
            e.vcall(device, SLOT_DEVICE_LIGHT_ENABLE, &args![index, 1u32]);
            e.mem.set_u8(entry.wrapping_add(0x71), 1);
        }
    }
    let scale = x87_load64(e.mem.u64(AMBIENT_SCALE_GLOBAL));
    let red = ambient_byte(x87_mul(x87_load32(sums[0]), scale));
    let green = ambient_byte(x87_mul(x87_load32(sums[1]), scale));
    let blue = ambient_byte(x87_mul(scale, x87_m32(sums[2])));
    let packed = (((red | 0xffff_ff00) << 8) | green) << 8 | blue;
    set_render_state(e, base, 0x8b, packed);
}

// Typed from 00e8bae0
pub fn light_manager_construct(e: &mut Engine, this: Ptr, library: u32, device: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, LIGHT_MAP_BASE_VTABLE);
    e.mem.set_u32(base.wrapping_add(4), LIGHT_MAP_BUCKETS);
    e.mem.set_u32(base.wrapping_add(0xc), 0);
    let buckets = ni_alloc(e, LIGHT_MAP_BUCKET_BYTES);
    e.mem.set_u32(base.wrapping_add(8), buckets);
    let size = e.mem.u32(base.wrapping_add(4)).wrapping_mul(4);
    let _: u32 = typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, buckets, 0, size)
    );
    e.mem.set_u32(base, LIGHT_MAP_VTABLE);
    e.mem.set_u32(base.wrapping_add(0x18), 0);
    e.mem.set_u32(base.wrapping_add(0x10), 0);
    e.mem.set_u32(base.wrapping_add(0x14), 0);
    e.mem.set_u32(base.wrapping_add(0x20), library);
    e.mem.set_u32(base.wrapping_add(0x24), u32::MAX);
    e.mem.set_u32(base.wrapping_add(0x1c), device);
    e.vcall(device, SLOT_COM_ADD_REF, &args![]);
    e.mem.set_u32(base.wrapping_add(0x38), 0);
    let _: u32 = typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, base.wrapping_add(0x3c), 0, LIGHT_BITSET_BYTES)
    );
    typed_call!(super::FAMILY, 0x00e8_b170, light_manager_reset(e, this));
    this
}

// Typed from 00e8bb70
pub fn light_manager_setup_lighting(
    e: &mut Engine,
    this: Ptr,
    effects: u32,
    property: u32,
    second: u32,
) {
    let base = this.addr();
    let mode = u32::from(e.mem.u16(property.wrapping_add(0x18)) >> 1) & 7;
    e.mem.set_u32(base.wrapping_add(0x30), mode);
    let object = e.mem.u32(e.mem.u32(property.wrapping_add(0x20)));
    if object != 0 && e.mem.u32(object.wrapping_add(8)) != 0 && mode == 0 {
        let render_state = e.mem.u32(base.wrapping_add(0x20));
        e.vcall(
            render_state,
            SLOT_RENDER_STATE_SET,
            &args![0x89u32, mode, mode, mode],
        );
        return;
    }
    let mut source = 0u32;
    let mut lit = true;
    if second != 0 {
        let flags = u32::from(e.mem.u16(second.wrapping_add(0x18)));
        source = (flags >> 4) & 3;
        if (flags >> 3) & 1 == 0 {
            match source {
                1 | 3 => {
                    set_render_state(e, base, 0x89, 0);
                    return;
                }
                _ => {
                    e.mem.set_u8(base.wrapping_add(0x2d), 0);
                    if e.mem.u32(base.wrapping_add(0x34)) == 1 {
                        set_render_state(e, base, 0x94, 0);
                        set_render_state(e, base, 0x93, 0);
                        set_render_state(e, base, 0x91, 0);
                        e.mem.set_u32(base.wrapping_add(0x34), 0);
                    }
                    lit = false;
                }
            }
        }
    }
    if lit {
        if source != e.mem.u32(base.wrapping_add(0x34)) {
            let values = match source {
                0 => Some((0, 0, 0)),
                1 => Some((1, 0, 0)),
                2 => Some((0, 1, 1)),
                _ => None,
            };
            if let Some((first, middle, last)) = values {
                set_render_state(e, base, 0x94, first);
                set_render_state(e, base, 0x93, middle);
                set_render_state(e, base, 0x91, last);
            }
            e.mem.set_u32(base.wrapping_add(0x34), source);
        }
        e.mem.set_u8(base.wrapping_add(0x2d), 1);
    }
    set_render_state(e, base, 0x89, 1);
    let last = e.mem.u32(base.wrapping_add(0x28));
    if last != e.mem.u32(base.wrapping_add(0x24))
        && effects == last
        && e.mem.u8(base.wrapping_add(0x2d)) == e.mem.u8(base.wrapping_add(0x2c))
    {
        return;
    }
    typed_call!(
        super::FAMILY,
        0x00e8_b740,
        light_manager_apply_effects(e, this, effects)
    );
    let flag = e.mem.u8(base.wrapping_add(0x2d));
    e.mem.set_u32(base.wrapping_add(0x28), effects);
    e.mem.set_u8(base.wrapping_add(0x2c), flag);
}

// Typed from 00e8bd40
pub fn light_manager_remove_light(e: &mut Engine, this: Ptr, light: u32) {
    let base = this.addr();
    let entry = e.mem.u32(light.wrapping_add(0xec));
    e.with_stack(8, |e, slots| {
        let slot = slots.addr();
        let local = slot + 4;
        e.mem.set_u32(slot, entry);
        if entry != 0 {
            engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(this), crate::word_as(light), crate::word_as(slot)));
            let device = e.mem.u32(base.wrapping_add(0x1c));
            let index = e.mem.u32(entry.wrapping_add(0x6c));
            e.vcall(device, SLOT_DEVICE_LIGHT_ENABLE, &args![index, 0u32]);
            e.mem.set_u8(entry.wrapping_add(0x71), 0);
            remove_light_from_map(e, this, light);
            e.mem.set_u32(slot, light);
            remove_light_from_list(e, base.wrapping_add(0x10), slot);
            e.mem.set_u32(light.wrapping_add(0xec), 0);
            let index = e.mem.u32(entry.wrapping_add(0x6c));
            clear_light_bit(e, base, index);
            ni_sized_delete(e, entry, LIGHT_ENTRY_SIZE);
            return;
        }
        if engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(this), crate::word_as(light), crate::word_as(slot)); registers this, light, slot).bool() {
            remove_light_from_map(e, this, light);
            e.mem.set_u32(local, light);
            remove_light_from_list(e, base.wrapping_add(0x10), local);
            let found = e.mem.u32(slot);
            e.mem.set_u32(light.wrapping_add(0xec), 0);
            let index = e.mem.u32(found.wrapping_add(0x6c));
            clear_light_bit(e, base, index);
        }
    });
}

// Typed from 00e8be20
pub fn light_manager_remove_all_lights(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let bucket_count = |e: &Engine| e.mem.u32(base.wrapping_add(4));
    let buckets = |e: &Engine| e.mem.u32(base.wrapping_add(8));
    let mut item = 0u32;
    let mut index = 0u32;
    while index < bucket_count(e) {
        let first = e.mem.u32(buckets(e).wrapping_add(index * 4));
        if first != 0 {
            item = first;
            break;
        }
        index += 1;
    }
    while item != 0 {
        let entry = e.mem.u32(item.wrapping_add(8));
        let light = e.mem.u32(item.wrapping_add(4));
        let next = e.mem.u32(item);
        item = if next != 0 {
            next
        } else {
            let mut index = e
                .vcall(base, SLOT_MAP_HASH, &args![light])
                .u32()
                .wrapping_add(1);
            let mut found = 0u32;
            while index < bucket_count(e) {
                let candidate = e.mem.u32(buckets(e).wrapping_add(index.wrapping_mul(4)));
                if candidate != 0 {
                    found = candidate;
                    break;
                }
                index += 1;
            }
            found
        };
        if entry == 0 {
            continue;
        }
        let device = e.mem.u32(base.wrapping_add(0x1c));
        let light_index = e.mem.u32(entry.wrapping_add(0x6c));
        e.vcall(device, SLOT_DEVICE_LIGHT_ENABLE, &args![light_index, 0u32]);
        e.mem.set_u8(entry.wrapping_add(0x71), 0);
        remove_light_from_map(e, this, light);
        let list = base.wrapping_add(0x10);
        let head = e.mem.u32(list);
        let mut node = head;
        let mut found = 0u32;
        while node != 0 {
            let next = e.mem.u32(node);
            if e.mem.u32(node.wrapping_add(8)) == light {
                found = node;
                break;
            }
            node = next;
        }
        if found != 0 {
            if found == head {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x007b_5390,
                    crate::dispatch::unplaced_a_011::list_pop_head(e, Ptr::new(list))
                );
            } else if found == e.mem.u32(list.wrapping_add(4)) {
                let _: u32 = typed_call!(
                    crate::forms::FAMILY,
                    0x004e_df00,
                    crate::forms::methods::update_m_pk_tail(e, Ptr::new(list))
                );
            } else {
                unlink_middle(e, base.wrapping_add(0x10), found);
            }
        }
        e.mem.set_u32(light.wrapping_add(0xec), 0);
        ni_sized_delete(e, entry, LIGHT_ENTRY_SIZE);
    }
}

// Typed from 00e8bf80
pub fn increment_field_3c(e: &mut Engine, this: Ptr) {
    let at = this.addr().wrapping_add(0x3c);
    let value = e.mem.u32(at);
    e.mem.set_u32(at, value.wrapping_add(1));
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e8_b170, light_manager_reset(Ptr)),
        entry!(0x00e8_b1f0, light_manager_alloc_index(Ptr) -> u32),
        entry!(0x00e8_b250, light_entry_update(Ptr, u32) -> bool),
        entry!(0x00e8_b490, map_item_set_pair(Ptr, Ptr, u32, u32)),
        entry!(0x00e8_b4b0, light_entry_construct(Ptr, u32, u32) -> Ptr),
        entry!(
            0x00e8_b4e0,
            light_map_base_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x00e8_b520, light_map_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e8_b560, light_manager_disable_all(Ptr)),
        entry!(0x00e8_b5f0, light_list_add_head(Ptr, Ptr)),
        entry!(0x00e8_b630, light_manager_destruct(Ptr)),
        entry!(0x00e8_b740, light_manager_apply_effects(Ptr, u32)),
        entry!(0x00e8_bae0, light_manager_construct(Ptr, u32, u32) -> Ptr),
        entry!(
            0x00e8_bb70,
            light_manager_setup_lighting(Ptr, u32, u32, u32)
        ),
        entry!(0x00e8_bd40, light_manager_remove_light(Ptr, u32)),
        entry!(0x00e8_be20, light_manager_remove_all_lights(Ptr)),
        entry!(0x00e8_bf80, increment_field_3c(Ptr)),
    ]
}
