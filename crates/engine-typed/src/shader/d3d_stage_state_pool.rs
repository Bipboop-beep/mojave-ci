//! Texture stage state group pool (`run_00e88fc0`, 13), `NiDX9VertexBufferManager`
//! layout, packers and lifecycle (`run_00e8c0d0`, 1; `run_00e8c570`, 8), and
//! `NiDX9FragmentShader` texture stage setup & constructor (`run_00e8d890`, 2)
//! (`gamebryo-064`, 24 functions).

use super::d3d_geometry_buffers::{construct_map, delete_map, destruct_map, map_first, map_next};
use super::d3d_shader_declaration::{
    array_bytes, bits_to_i32, i32_to_bits, new_pool_block, pool_add_block,
};
use crate::nimain::helpers::{
    ni_free, ni_sized_delete, INTERLOCKED_DECREMENT, INTERLOCKED_INCREMENT,
};
use engine_core::ptr::Ptr;
use engine_core::x87::{fistp, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const MEMORY_MANAGER_OBJECT: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;

const STAGE_STATE_POOL: u32 = 0x0126_f9a0;
const STAGE_STATE_SLOTS: u32 = 0x0126_f958;
const STAGE_STATE_POOL_SIZE: u32 = 0x18;
const STAGE_STATE_INITIAL_GROWTH: u32 = 8;
const STAGE_STATE_SLOT_LIMIT: u32 = 8;
const STAGE_STATE_ITEM_SIZE: u32 = 0xb8;
const STAGE_STATE_ITEM_CONSTRUCT: u32 = 0x00e8_9350;

const STAGE_STATE_RELEASE_WORDS: [u32; 38] = [
    0xc, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x3c, 0x40, 0x44, 0x48, 0x4c, 0x50,
    0x54, 0x58, 0x5c, 0x60, 0x6c, 0x70, 0x74, 0x78, 0x7c, 0x80, 0x90, 0x94, 0x98, 0x9c, 0xa0, 0xa4,
    0xb0, 0x34, 0x4, 0x88, 0x64, 0xac,
];
const STAGE_STATE_RELEASE_BYTES: [u32; 3] = [0x84, 0xa8, 0xb4];
const STAGE_STATE_CONSTRUCT_WORDS: [u32; 9] = [4, 8, 0x34, 0x38, 0x64, 0x68, 0x88, 0x8c, 0xac];

const NI_REF_OBJECT_VTABLE: u32 = 0x0101_dce4;
const OBJECT_COUNT_GLOBAL: u32 = 0x011f_4400;
const VB_MANAGER_VTABLE: u32 = 0x010e_fe94;
const VB_MAP_BASE_VTABLE: u32 = 0x010e_fe54;
const VB_MAP_VTABLE: u32 = 0x010e_fe74;
const VB_MANAGER_SIZE: u32 = 0x100;
const VB_ENTRY_SIZE: u32 = 0x3c;
const VB_RECORD_SIZE: u32 = 0x1c;
const VB_DESC_VERTEX_BUFFER_TYPE: u32 = 0x64;

const IMPORT_INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
const IMPORT_DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

const TEXTURE_SET_LIMIT_GLOBAL: u32 = 0x011b_f558;
const COLOUR_SCALE_255: u32 = 0x0101_e568;
const WEIGHT_TOLERANCE_GLOBAL: u32 = 0x0107_18c0;
const ILLEGAL_WEIGHTS_FORMAT: u32 = 0x010e_fe14;

const FRAGMENT_SHADER_VTABLE: u32 = 0x010e_ff44;
const INSTANCE_DESCRIPTOR_VTABLE: u32 = 0x010e_fefc;

const SLOT_COM_ADD_REF: u32 = 4;
const SLOT_COM_RELEASE: u32 = 8;

const FVF_XYZ: u32 = 0x02;
const FVF_XYZRHW: u32 = 0x04;
const FVF_XYZB3: u32 = 0x0a;
const FVF_NORMAL: u32 = 0x10;
const FVF_DIFFUSE: u32 = 0x40;
const FVF_TEX1: u32 = 0x100;

const STAGE_TEXCOORD_INDEX: u32 = 0x0b;
const MAP_CATEGORY_MASK: u32 = 0x0f00_0000;
const MAP_SUBTYPE_MASK: u32 = 0x00f0_0000;
const MAP_DECAL_CATEGORY: u32 = 0x0100_0000;
const MAP_SHADER_CATEGORY: u32 = 0x0200_0000;
const STAGE_MODIFIER_MASK: u32 = 0xf000_0000;
const STAGE_MODIFIER_ACTIVE: u32 = 0x1000_0000;

fn free_vb_record(e: &mut Engine, record: u32) {
    for slot in 0..5u32 {
        let entry = e.mem.u32(record.wrapping_add(8 + 4 * slot));
        if entry == 0 {
            continue;
        }
        let held = e.mem.u32(entry.wrapping_add(0x20));
        if held != 0 {
            engine_core::native_draw::release(e, held);
        }
        typed_call!(
            super::FAMILY,
            0x00e9_5b80,
            super::d3d_renderer_helpers::vb_entry_cleanup(e, Ptr::new(entry))
        );
        ni_sized_delete(e, entry, VB_ENTRY_SIZE);
    }
    ni_sized_delete(e, record, VB_RECORD_SIZE);
}

fn colour_channel(e: &Engine, bits: u32) -> u32 {
    let scale = f64::from_bits(e.mem.u64(COLOUR_SCALE_255));
    let scaled = x87_store32(x87_mul(x87_load32(bits), scale));
    i32_to_bits(fistp(x87_load32(scaled)))
}

fn packed_colour(e: &Engine, at: u32) -> u32 {
    let alpha = colour_channel(e, e.mem.u32(at.wrapping_add(0xc)));
    let red = colour_channel(e, e.mem.u32(at));
    let green = colour_channel(e, e.mem.u32(at.wrapping_add(4)));
    let blue = colour_channel(e, e.mem.u32(at.wrapping_add(8)));
    ((alpha.wrapping_shl(8) | red).wrapping_shl(8) | green).wrapping_shl(8) | blue
}

fn unlock_staging(e: &mut Engine, base: u32, buffer: u32) -> i32 {
    let size = e.mem.u32(base.wrapping_add(0x4c));
    let block = e.mem.u32(base.wrapping_add(0x40));
    let locked = e.mem.u32(base.wrapping_add(0x48));
    let _: u32 = typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, locked, block, size)
    );
    e.mem.set_u32(base.wrapping_add(0x48), 0);
    e.mem.set_u32(base.wrapping_add(0x4c), 0);
    e.call(
        IMPORT_LEAVE_CRITICAL_SECTION,
        &args![base.wrapping_add(0x80)],
    );
    engine_core::native_draw::unlock(e, buffer).i32()
}

fn record_fits(e: &mut Engine, record: u32, format: u32, count: u32, size: u32) -> bool {
    if record == 0 {
        return false;
    }
    let buffer = e.mem.u32(record.wrapping_add(8));
    if buffer == 0 {
        return false;
    }
    e.with_stack(0x18, |e, desc| {
        let desc = desc.addr();
        engine_core::native_draw::buffer_desc(e, buffer, desc);
        e.mem.u32(desc) == VB_DESC_VERTEX_BUFFER_TYPE
            && e.mem.u32(desc + 0x14) == format
            && e.mem.u32(desc + 0x10) >= count.wrapping_mul(size)
    })
}

fn copy_indexed_triples(e: &mut Engine, indices: u32, count: u32, source: u32, at: u32, size: u32) {
    let mut at = at;
    for vertex in 0..count {
        let index = u32::from(e.mem.u16(indices.wrapping_add(vertex * 2)));
        let from = source.wrapping_add(index * 12);
        for word in 0..3u32 {
            let value = e.mem.u32(from + 4 * word);
            e.mem.set_u32(at.wrapping_add(4 * word), value);
        }
        at = at.wrapping_add(size);
    }
}

fn nth_light_on(e: &Engine, list: u32, wanted: u32) -> u32 {
    let mut node = list;
    let mut seen = 0u32;
    while node != 0 {
        let light = e.mem.u32(node.wrapping_add(4));
        node = e.mem.u32(node);
        if light != 0 && e.mem.u8(light.wrapping_add(0x9c)) == 1 {
            let position = seen & 0xffff;
            seen += 1;
            if position == wanted {
                return light;
            }
        }
    }
    0
}

// Typed from 00e88fc0
pub fn stage_state_set_render_state(e: &mut Engine, this: Ptr, state: u32, value: u32, flag: u8) {
    let base = this.addr();
    let slot = u32::from(
        e.mem
            .u16(STAGE_STATE_SLOTS.wrapping_add(state.wrapping_mul(2))),
    );
    if slot >= STAGE_STATE_SLOT_LIMIT {
        return;
    }
    let add = |e: &mut Engine, offset: u32, delta: u32| {
        let at = base.wrapping_add(offset);
        let counted = e.mem.u32(at).wrapping_add(delta);
        e.mem.set_u32(at, counted);
    };
    let set_byte = |e: &mut Engine, offset: u32, byte_val: u8| {
        e.mem.set_u8(base.wrapping_add(slot + offset), byte_val);
    };
    let byte = |e: &mut Engine, offset: u32| e.mem.u8(base.wrapping_add(slot + offset));
    if flag != 0 {
        let word = base.wrapping_add(0xc + slot * 4);
        if byte(e, 0x2c) != 0 {
            e.mem.set_u32(word, value);
            return;
        }
        if byte(e, 0x5c) != 0 {
            set_byte(e, 0x5c, 0);
            set_byte(e, 0x2c, 1);
            e.mem.set_u32(word, value);
            add(e, 0x34, u32::MAX);
            add(e, 4, 1);
        }
        set_byte(e, 0x2c, 1);
        e.mem.set_u32(word, value);
        add(e, 4, 1);
        return;
    }
    let word = base.wrapping_add(0x3c + slot * 4);
    if byte(e, 0x5c) != 0 {
        e.mem.set_u32(word, value);
        return;
    }
    if byte(e, 0x2c) != 0 {
        set_byte(e, 0x2c, 0);
        set_byte(e, 0x5c, 1);
        e.mem.set_u32(word, value);
        add(e, 0x34, 1);
        add(e, 4, u32::MAX);
    }
    set_byte(e, 0x5c, 1);
    e.mem.set_u32(word, value);
    add(e, 0x34, 1);
}

// Typed from 00e891f0
pub fn stage_state_clear_render_states(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for i in 0..STAGE_STATE_SLOT_LIMIT {
        e.mem.set_u8(base.wrapping_add(0x2c + i), 0);
        e.mem.set_u8(base.wrapping_add(0x5c + i), 0);
    }
    e.mem.set_u32(base.wrapping_add(0x34), 0);
    e.mem.set_u32(base.wrapping_add(4), 0);
}

// Typed from 00e89220
pub fn stage_state_clear_sampler_states(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for i in 0..5u32 {
        e.mem.set_u8(base.wrapping_add(0x80 + i), 0);
        e.mem.set_u8(base.wrapping_add(0xa4 + i), 0);
        e.mem.set_u8(base.wrapping_add(0xb0 + i), 0);
    }
    e.mem.set_u32(base.wrapping_add(0x88), 0);
    e.mem.set_u32(base.wrapping_add(0x64), 0);
    e.mem.set_u32(base.wrapping_add(0xac), 0);
}

// Typed from 00e89350
pub fn stage_state_item_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u8(base, 0);
    for offset in STAGE_STATE_CONSTRUCT_WORDS {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    for offset in (0xcu32..=0x30)
        .step_by(4)
        .chain((0x3c..=0x60).step_by(4))
        .chain((0x6c..=0x80).step_by(4))
    {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.mem.set_u8(base.wrapping_add(0x84), 0);
    for offset in (0x90u32..=0xa4).step_by(4) {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.mem.set_u8(base.wrapping_add(0xa8), 0);
    e.mem.set_u32(base.wrapping_add(0xb0), 0);
    e.mem.set_u8(base.wrapping_add(0xb4), 0);
    this
}

// Typed from 00e89440
pub fn stage_state_block_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00e8_9560,
        stage_state_block_destruct(e, this)
    );
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, this]);
    }
    this
}

// Typed from 00e89460
pub fn stage_state_alloc_items(e: &mut Engine, count: u32) -> u32 {
    let total = array_bytes(count, STAGE_STATE_ITEM_SIZE).saturating_add(4);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_1420,
        crate::crt::ni_file::allocate_kind_2(e, total)
    );
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    let first = block.wrapping_add(4);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            first,
            STAGE_STATE_ITEM_SIZE,
            bits_to_i32(count),
            STAGE_STATE_ITEM_CONSTRUCT
        )
    );
    first
}

// Typed from 00e894b0
pub fn stage_state_pool_grow(e: &mut Engine, this: Ptr, growth: u32) {
    let block = new_pool_block(e, growth, |e, count| {
        typed_call!(
            super::FAMILY,
            0x00e8_9460,
            stage_state_alloc_items(e, count)
        )
    });
    pool_add_block(e, this.addr(), growth, block, STAGE_STATE_ITEM_SIZE);
}

// Typed from 00e89560
pub fn stage_state_block_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let items = e.mem.u32(base);
    if items != 0 {
        let block = items.wrapping_sub(4);
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1490,
            crate::crt::ni_file::free(e, block);
            words block;
            unused STAGE_STATE_ITEM_SIZE
        );
    }
    let next = e.mem.u32(base.wrapping_add(8));
    if next != 0 {
        typed_call!(
            super::FAMILY,
            0x00e8_9560,
            stage_state_block_destruct(e, Ptr::new(next))
        );
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, next]);
    }
}

// Typed from 00e895a0
pub fn stage_state_pool_destruct(e: &mut Engine, this: Ptr) {
    let pool = this.addr();
    let chain = e.mem.u32(pool.wrapping_add(0xc));
    e.mem.set_u32(pool.wrapping_add(8), 0);
    if chain != 0 {
        let items = e.mem.u32(chain);
        if items != 0 {
            let block = items.wrapping_sub(4);
            typed_call!(
                crate::crt::FAMILY,
                0x00aa_1490,
                crate::crt::ni_file::free(e, block);
                words block;
                unused STAGE_STATE_ITEM_SIZE
            );
        }
        let next = e.mem.u32(chain.wrapping_add(8));
        if next != 0 {
            let _: Ptr = typed_call!(
                super::FAMILY,
                0x00e8_9440,
                stage_state_block_delete(e, Ptr::new(next), 1u32)
            );
        }
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, chain]);
    }
    let elements = e.mem.u32(pool);
    ni_free(e, elements);
}

// Typed from 00e895f0
pub fn stage_state_pool_init(e: &mut Engine) {
    let block = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER_OBJECT, STAGE_STATE_POOL_SIZE],
        )
        .u32();
    if block == 0 {
        e.mem.set_u32(STAGE_STATE_POOL, 0);
        return;
    }
    for offset in [0u32, 4, 8, 0xc] {
        e.mem.set_u32(block.wrapping_add(offset), 0);
    }
    e.mem
        .set_u32(block.wrapping_add(0x10), STAGE_STATE_INITIAL_GROWTH);
    e.mem
        .set_u32(block.wrapping_add(0x14), STAGE_STATE_INITIAL_GROWTH);
    e.mem.set_u32(STAGE_STATE_POOL, block);
}

// Typed from 00e89630
pub fn stage_state_pool_acquire(e: &mut Engine) -> u32 {
    let pool = e.mem.u32(STAGE_STATE_POOL);
    if e.mem.u32(pool.wrapping_add(8)) == 0 {
        let growth = e.mem.u32(pool.wrapping_add(0x10));
        typed_call!(
            super::FAMILY,
            0x00e8_94b0,
            stage_state_pool_grow(e, Ptr::new(pool), growth)
        );
        let growth = e.mem.u32(pool.wrapping_add(0x10));
        e.mem
            .set_u32(pool.wrapping_add(0x10), growth.wrapping_add(growth));
    }
    let elements = e.mem.u32(pool);
    let item = e.mem.u32(elements);
    let count = e.mem.u32(pool.wrapping_add(8)).wrapping_sub(1);
    e.mem.set_u32(pool.wrapping_add(8), count);
    let last = e.mem.u32(elements.wrapping_add(count.wrapping_mul(4)));
    e.mem.set_u32(elements, last);
    if e.mem.u8(item) == 0 {
        e.mem.set_u8(item, 1);
    }
    item
}

// Typed from 00e89670
pub fn stage_state_pool_release(e: &mut Engine, item: Ptr) {
    let item = item.addr();
    if e.mem.u8(item) == 0 {
        return;
    }
    for offset in STAGE_STATE_RELEASE_WORDS {
        e.mem.set_u32(item.wrapping_add(offset), 0);
    }
    for offset in STAGE_STATE_RELEASE_BYTES {
        e.mem.set_u8(item.wrapping_add(offset), 0);
    }
    let pool = e.global::<u32>(STAGE_STATE_POOL);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        typed_call!(
            crate::animation::FAMILY,
            0x00e7_ec00,
            crate::animation::sequence_update::add_unique(e, Ptr::new(pool), slot)
        );
    });
}

// Typed from 00e89740
pub fn stage_state_pool_shutdown(e: &mut Engine) {
    let pool = e.mem.u32(STAGE_STATE_POOL);
    if pool != 0 {
        typed_call!(
            super::FAMILY,
            0x00e8_95a0,
            stage_state_pool_destruct(e, Ptr::new(pool))
        );
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, pool]);
    }
}

// Typed from 00e8c120
#[allow(clippy::too_many_arguments)]
pub fn vb_manager_layout_vertex_format(
    e: &mut Engine,
    _this: Ptr,
    data: u32,
    partition: u32,
    flags: Ptr,
    size: Ptr,
    position: Ptr,
    weights: Ptr,
    normal: Ptr,
    colour: Ptr,
    coordinates: Ptr,
) {
    let (flags, size) = (flags.addr(), size.addr());
    e.mem.set_u32(flags, 0);
    e.mem.set_u32(size, 0);
    let weight_count = if partition != 0 {
        e.mem.u16(partition.wrapping_add(0x20))
    } else {
        0
    };
    e.mem.set_u32(position.addr(), 0);
    let grow = |e: &mut Engine, bytes: u32| {
        let value = e.mem.u32(size).wrapping_add(bytes);
        e.mem.set_u32(size, value);
    };
    let set_flag = |e: &mut Engine, bit: u32| {
        let value = e.mem.u32(flags) | bit;
        e.mem.set_u32(flags, value);
    };
    grow(e, 0xc);
    let offset = e.mem.u32(size);
    e.mem.set_u32(weights.addr(), offset);
    if weight_count == 0 {
        set_flag(e, FVF_XYZ);
    } else {
        e.mem.set_u32(flags, FVF_XYZB3);
        grow(e, 0xc);
    }
    if e.mem.u32(data.wrapping_add(0x24)) != 0 {
        set_flag(e, FVF_NORMAL);
        let offset = e.mem.u32(size);
        e.mem.set_u32(normal.addr(), offset);
        grow(e, 0xc);
    }
    if e.mem.u32(data.wrapping_add(0x28)) != 0 {
        set_flag(e, FVF_DIFFUSE);
        let offset = e.mem.u32(size);
        e.mem.set_u32(colour.addr(), offset);
        grow(e, 4);
    }
    let mut count = u32::from(e.mem.u16(data.wrapping_add(0xc))) & 1;
    if count == 0 {
        count = 1;
    } else {
        let limit = e.mem.u32(TEXTURE_SET_LIMIT_GLOBAL);
        if count > limit {
            count = limit;
        }
        if count == 0 {
            return;
        }
    }
    set_flag(e, count << 8);
    let offset = e.mem.u32(size);
    e.mem.set_u32(coordinates.addr(), offset);
    grow(e, count.wrapping_mul(8));
}

// Typed from 00e8c570
#[allow(clippy::too_many_arguments)]
pub fn vb_manager_pack_screen_vertices(
    e: &mut Engine,
    this: Ptr,
    data: u32,
    count: u16,
    positions: u32,
    colours: u32,
    coordinates: u32,
    flags: u8,
    record: u32,
    locked: u32,
) -> u32 {
    let base = this.addr();
    if count == 0 || positions == 0 {
        return record;
    }
    let mut format = FVF_XYZRHW;
    let mut size = 0x10u32;
    let mut colour_offset = 0u32;
    let mut coordinate_offset = 0u32;
    if colours != 0 {
        format = FVF_XYZRHW | FVF_DIFFUSE;
        colour_offset = 0x10;
        size = 0x14;
    }
    if coordinates != 0 {
        format |= FVF_TEX1;
        coordinate_offset = size;
        size += 8;
    }
    typed_call!(
        super::FAMILY,
        0x00e8_f010,
        super::d3d_geometry_buffers::buffer_data_set_fvf(e, Ptr::new(data), format)
    );
    if e.mem.u32(data.wrapping_add(0x20)) != 0 {
        let first = e.mem.u32(data.wrapping_add(0x24));
        e.mem.set_u32(first, size);
    }
    let mut unlock = true;
    let (result, vertices) = if locked != 0 {
        unlock = false;
        (record, locked)
    } else {
        let used = if record_fits(e, record, format, u32::from(count), size) {
            record
        } else {
            if !typed_call!(
                crate::draw::FAMILY,
                0x00e8_bfa0,
                crate::draw::packing::remake_chip(e, Ptr::new(base), Ptr::new(data), 0u32)
            ) {
                return 0;
            }
            engine_core::typed_call!(crate::shader::FAMILY, 0x00e6_9b40, crate::shader::dx9_renderer::stream_chip_at(e, crate::word_as(data), crate::word_as(0u32)); registers data, 0u32).u32()
        };
        let words = [0x10u32, 0x14, 0xc, 8].map(|offset| e.mem.u32(used.wrapping_add(offset)));
        let address = typed_call!(
            crate::draw::FAMILY,
            0x00e8_bff0,
            crate::draw::packing::lock_vertices(
                e,
                Ptr::new(base),
                words[3],
                words[2],
                words[1],
                words[0]
            )
        );
        (used, address)
    };
    let count = u32::from(count);
    if flags & 1 != 0 {
        let mut at = vertices;
        let mut source = positions;
        let zero = x87_store32(0.0);
        let one = x87_store32(1.0);
        for _ in 0..count {
            let x = e.mem.u32(source);
            e.mem.set_u32(at, x);
            let y = e.mem.u32(source.wrapping_add(4));
            e.mem.set_u32(at.wrapping_add(4), y);
            e.mem.set_u32(at.wrapping_add(8), zero);
            source = source.wrapping_add(8);
            e.mem.set_u32(at.wrapping_add(0xc), one);
            at = at.wrapping_add(size);
        }
    }
    if colours != 0 && flags & 4 != 0 {
        let mut at = vertices.wrapping_add(colour_offset);
        let mut source = colours;
        for _ in 0..count {
            let packed = packed_colour(e, source);
            source = source.wrapping_add(0x10);
            e.mem.set_u32(at, packed);
            at = at.wrapping_add(size);
        }
    }
    if coordinates != 0 && flags & 2 != 0 {
        let mut at = vertices.wrapping_add(coordinate_offset);
        let mut source = coordinates;
        for _ in 0..count {
            let u = e.mem.u32(source);
            e.mem.set_u32(at, u);
            let v = e.mem.u32(source.wrapping_add(4));
            e.mem.set_u32(at.wrapping_add(4), v);
            at = at.wrapping_add(size);
            source = source.wrapping_add(8);
        }
    }
    if unlock {
        let buffer = e.mem.u32(result.wrapping_add(8));
        if unlock_staging(e, base, buffer) < 0 {
            return 0;
        }
    }
    result
}

// Typed from 00e8c820
#[allow(clippy::too_many_arguments)]
pub fn vb_manager_pack_skinned_vertices(
    e: &mut Engine,
    this: Ptr,
    data: u32,
    _unused_1: u32,
    partition: u32,
    mask: u32,
    record: u32,
    locked: u32,
) -> u32 {
    let base = this.addr();
    let positions = e.mem.u32(data.wrapping_add(0x20));
    let normals = e.mem.u32(data.wrapping_add(0x24));
    let colours = e.mem.u32(data.wrapping_add(0x28));
    let mut sets = u32::from(e.mem.u16(data.wrapping_add(0xc))) & 1;
    let limit = e.mem.u32(TEXTURE_SET_LIMIT_GLOBAL);
    if sets > limit {
        sets = limit;
    }
    let weight_count = u32::from(e.mem.u16(partition.wrapping_add(0x20)));
    let vertex_count = u32::from(e.mem.u16(partition.wrapping_add(0x1c)));
    let indices = e.mem.u32(partition.wrapping_add(0xc));
    let mut mask = mask;
    e.with_stack(0x140, |e, frame| {
        let frame = frame.addr();
        let (flags_at, size_at) = (frame, frame + 4);
        let offsets = frame + 8;
        let desc = frame + 0x20;
        let text = frame + 0x40;
        e.mem.set_u32(flags_at, 0);
        e.mem.set_u32(size_at, 0);
        typed_call!(
            super::FAMILY,
            0x00e8_c120,
            vb_manager_layout_vertex_format(
                e,
                Ptr::new(base),
                data,
                partition,
                Ptr::new(flags_at),
                Ptr::new(size_at),
                Ptr::new(offsets),
                Ptr::new(offsets + 4),
                Ptr::new(offsets + 8),
                Ptr::new(offsets + 12),
                Ptr::new(offsets + 16),
            )
        );
        let stream = e.mem.u32(partition.wrapping_add(0x28));
        let format = e.mem.u32(flags_at);
        typed_call!(
            super::FAMILY,
            0x00e8_f010,
            super::d3d_geometry_buffers::buffer_data_set_fvf(e, Ptr::new(stream), format)
        );
        let size = e.mem.u32(size_at);
        if e.mem.u32(stream.wrapping_add(0x20)) != 0 {
            let first = e.mem.u32(stream.wrapping_add(0x24));
            e.mem.set_u32(first, size);
        }
        let offset = |e: &Engine, index: u32| e.mem.u32(offsets + 4 * index);
        let mut unlock = true;
        let (used, vertices) = if locked != 0 {
            unlock = false;
            (record, locked)
        } else {
            let fits = record != 0 && {
                let buffer = e.mem.u32(record.wrapping_add(8));
                buffer != 0 && {
                    engine_core::native_draw::buffer_desc(e, buffer, desc);
                    e.mem.u32(desc) == VB_DESC_VERTEX_BUFFER_TYPE
                        && e.mem.u32(desc + 0x14) == format
                        && e.mem.u32(desc + 0x10) >= (vertex_count & 0xffff).wrapping_mul(size)
                }
            };
            let used = if fits {
                record
            } else {
                if !typed_call!(
                    crate::draw::FAMILY,
                    0x00e8_bfa0,
                    crate::draw::packing::remake_chip(e, Ptr::new(base), Ptr::new(stream), 0u32)
                ) {
                    return 0;
                }
                let first = if e.mem.u32(stream.wrapping_add(0x20)) != 0 {
                    e.mem.u32(e.mem.u32(stream.wrapping_add(0x28)))
                } else {
                    0
                };
                mask = 0xfff;
                first
            };
            let words = [0x10u32, 0x14, 0xc, 8].map(|at| e.mem.u32(used.wrapping_add(at)));
            let address = typed_call!(
                crate::draw::FAMILY,
                0x00e8_bff0,
                crate::draw::packing::lock_vertices(
                    e,
                    Ptr::new(base),
                    words[3],
                    words[2],
                    words[1],
                    words[0]
                )
            );
            (used, address)
        };
        if positions != 0 && mask & 1 != 0 {
            let at = vertices.wrapping_add(offset(e, 0));
            copy_indexed_triples(e, indices, vertex_count, positions, at, size);
            let mut weights = e.mem.u32(partition.wrapping_add(8));
            let mut at = vertices.wrapping_add(offset(e, 1));
            let tolerance = e.mem.u32(WEIGHT_TOLERANCE_GLOBAL);
            for vertex in 0..vertex_count {
                let mut sum = x87_store32(1.0);
                let mut done = 0u32;
                if bits_to_i32(weight_count) >= 4 {
                    let groups = ((weight_count - 4) >> 2) + 1;
                    done = groups * 4;
                    for group in 0..groups {
                        for lane in 0..4u32 {
                            let weight = e.mem.u32(weights + 4 * (group * 4 + lane));
                            sum = x87_store32(x87_sub(x87_load32(sum), x87_m32(weight)));
                        }
                    }
                }
                while done < weight_count {
                    done += 1;
                    let weight = e.mem.u32(weights + 4 * (done - 1));
                    sum = x87_store32(x87_sub(x87_load32(sum), x87_m32(weight)));
                }
                let total = x87_load32(sum);
                let magnitude = x87_load32(x87_store32(total.abs()));
                if magnitude > x87_m32(tolerance) {
                    let sum_bytes = x87_sub(1.0, total).to_le_bytes();
                    let sum_lo =
                        u32::from_le_bytes([sum_bytes[0], sum_bytes[1], sum_bytes[2], sum_bytes[3]]);
                    let sum_hi =
                        u32::from_le_bytes([sum_bytes[4], sum_bytes[5], sum_bytes[6], sum_bytes[7]]);
                    let total_bytes = total.to_le_bytes();
                    let total_lo = u32::from_le_bytes([
                        total_bytes[0],
                        total_bytes[1],
                        total_bytes[2],
                        total_bytes[3],
                    ]);
                    let total_hi = u32::from_le_bytes([
                        total_bytes[4],
                        total_bytes[5],
                        total_bytes[6],
                        total_bytes[7],
                    ]);
                    typed_call!(
                        super::FAMILY,
                        0x00a3_05b0,
                        super::d3d_shader_factory::ni_sprintf_entry(e, &args![text, 0x100u32, ILLEGAL_WEIGHTS_FORMAT, vertex, sum_lo, sum_hi, total_lo, total_hi]);
                        words text, 0x100u32, ILLEGAL_WEIGHTS_FORMAT, vertex, sum_lo, sum_hi, total_lo, total_hi
                    );
                }
                let last = bits_to_i32(weight_count.wrapping_sub(1));
                let mut copied = 0u32;
                if last > 0 {
                    while bits_to_i32(copied) < last {
                        let weight = x87_quiet_bits(e.mem.u32(weights + 4 * copied));
                        e.mem.set_u32(at + 4 * copied, weight);
                        copied = (copied + 1) & 0xffff;
                    }
                }
                if weight_count & 0xffff == 3 || weight_count & 0xffff == 1 {
                    let weight = x87_quiet_bits(e.mem.u32(weights + 4 * copied));
                    e.mem.set_u32(at + 4 * copied, weight);
                }
                at = at.wrapping_add(size);
                weights = weights.wrapping_add(weight_count * 4);
            }
        }
        if normals != 0 && mask & 2 != 0 {
            let at = vertices.wrapping_add(offset(e, 2));
            copy_indexed_triples(e, indices, vertex_count, normals, at, size);
        }
        if colours != 0 && mask & 4 != 0 {
            let mut at = vertices.wrapping_add(offset(e, 3));
            for vertex in 0..vertex_count {
                let index = u32::from(e.mem.u16(indices.wrapping_add(vertex * 2)));
                let packed = packed_colour(e, colours.wrapping_add(index * 0x10));
                e.mem.set_u32(at, packed);
                at = at.wrapping_add(size);
            }
        }
        if mask & 8 != 0 {
            let mut column = vertices.wrapping_add(offset(e, 4));
            for set in 0..sets {
                let coordinates = typed_call!(
                    crate::geometry::FAMILY,
                    0x00a6_6960,
                    crate::geometry::pack::texture_set(e, Ptr::new(data), set)
                );
                let mut at = column;
                for vertex in 0..vertex_count {
                    let index = u32::from(e.mem.u16(indices.wrapping_add(vertex * 2)));
                    let from = coordinates.wrapping_add(index * 8);
                    let u = e.mem.u32(from);
                    e.mem.set_u32(at, u);
                    let v = e.mem.u32(from + 4);
                    e.mem.set_u32(at.wrapping_add(4), v);
                    at = at.wrapping_add(size);
                }
                column = column.wrapping_add(8);
            }
        }
        if unlock {
            let buffer = e.mem.u32(used.wrapping_add(8));
            if unlock_staging(e, base, buffer) < 0 {
                return 0;
            }
        }
        used
    })
}

// Typed from 00e8cd60
pub fn vb_manager_clear_primary_map(e: &mut Engine, this: Ptr) {
    let map = this.addr().wrapping_add(0xc);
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
                free_vb_record(e, record);
            }
        }
    });
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(e, Ptr::new(map))
    );
}

// Typed from 00e8ce30
pub fn vb_info_map_base_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[VB_MAP_BASE_VTABLE])
}

// Typed from 00e8ce70
pub fn vb_info_map_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map(e, this, flags, &[VB_MAP_VTABLE, VB_MAP_BASE_VTABLE])
}

// Typed from 00e8ceb0
pub fn vb_manager_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VB_MANAGER_VTABLE);
    for offset in [0xcu32, 0x1c, 0x2c] {
        let map = base.wrapping_add(offset);
        let mut node = map_first(e, map);
        while node != 0 {
            let value = e.mem.u32(node.wrapping_add(8));
            node = map_next(e, map, node);
            if value != 0 {
                free_vb_record(e, value);
            }
        }
    }
    for offset in [0xcu32, 0x1c, 0x2c] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00b6_01a0,
            crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
                e,
                Ptr::new(base.wrapping_add(offset))
            )
        );
    }
    let device = e.mem.u32(base.wrapping_add(8));
    e.vcall(device, SLOT_COM_RELEASE, &args![]);
    let block = e.mem.u32(base.wrapping_add(0x40));
    e.mem.set_u32(base.wrapping_add(8), 0);
    ni_free(e, block);
    e.call(
        IMPORT_DELETE_CRITICAL_SECTION,
        &args![base.wrapping_add(0x80)],
    );
    for offset in [0x2cu32, 0x1c, 0xc] {
        destruct_map(
            e,
            base.wrapping_add(offset),
            VB_MAP_VTABLE,
            VB_MAP_BASE_VTABLE,
        );
    }
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![OBJECT_COUNT_GLOBAL]);
}

// Typed from 00e8d0e0
pub fn vb_manager_construct(e: &mut Engine, this: Ptr, device: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(base.wrapping_add(4), 0);
    e.call(INTERLOCKED_INCREMENT, &args![OBJECT_COUNT_GLOBAL]);
    e.mem.set_u32(base, VB_MANAGER_VTABLE);
    for offset in [0xcu32, 0x1c, 0x2c] {
        construct_map(
            e,
            base.wrapping_add(offset),
            VB_MAP_BASE_VTABLE,
            VB_MAP_VTABLE,
        );
    }
    for offset in [0x40u32, 0x44, 0x48, 0x4c] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.call(
        IMPORT_INITIALIZE_CRITICAL_SECTION,
        &args![base.wrapping_add(0x80)],
    );
    e.mem.set_u32(base.wrapping_add(8), device);
    e.vcall(device, SLOT_COM_ADD_REF, &args![]);
    for offset in [0xcu32, 0x1c, 0x2c] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00b6_01a0,
            crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
                e,
                Ptr::new(base.wrapping_add(offset))
            )
        );
    }
    e.mem.set_u32(base.wrapping_add(0x3c), 0);
    this
}

// Typed from 00e8d200
pub fn vb_manager_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00e8_ceb0, vb_manager_destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), VB_MANAGER_SIZE);
    }
    this
}

// Typed from 00e8d890
pub fn fragment_shader_setup_texture_stage(
    e: &mut Engine,
    this: Ptr,
    stage: u32,
    property: u32,
    effects: u32,
) {
    let kind = e.mem.u16(stage.wrapping_add(0x5c));
    let word = e.mem.u32(stage.wrapping_add(0xc));
    let mut texture = 0u32;
    let mut clamp = 0u32;
    let mut filter = 0u32;
    if kind == 0 {
        if word != 0 {
            let maps = |e: &Engine| e.mem.u32(property.wrapping_add(0x20));
            let index = word & 0xffff;
            let map = match word & MAP_CATEGORY_MASK {
                0 => match word & MAP_SUBTYPE_MASK {
                    0x0020_0000 => Some(e.mem.u32(maps(e))),
                    0x0030_0000 => Some(e.mem.u32(maps(e).wrapping_add(4))),
                    0x0040_0000 => Some(e.mem.u32(maps(e).wrapping_add(8))),
                    0x0050_0000 => Some(e.mem.u32(maps(e).wrapping_add(0xc))),
                    0x0060_0000 => Some(e.mem.u32(maps(e).wrapping_add(0x10))),
                    0x0070_0000 => Some(e.mem.u32(maps(e).wrapping_add(0x14))),
                    0x0080_0000 => Some(e.mem.u32(maps(e).wrapping_add(0x18))),
                    0x0090_0000 => Some(e.mem.u32(maps(e).wrapping_add(0x1c))),
                    _ => None,
                },
                MAP_DECAL_CATEGORY => {
                    let decals = u32::from(e.mem.u16(property.wrapping_add(0x26))).wrapping_sub(8);
                    if index >= decals {
                        None
                    } else {
                        Some(e.mem.u32(maps(e).wrapping_add(index * 4 + 0x20)))
                    }
                }
                MAP_SHADER_CATEGORY => {
                    let array = e.mem.u32(property.wrapping_add(0x2c));
                    if array == 0 || index >= u32::from(e.mem.u16(array.wrapping_add(0xa))) {
                        None
                    } else {
                        Some(typed_call!(
                            crate::animation::FAMILY,
                            0x00a4_63e0,
                            crate::animation::texture_transform::shader_map_at(
                                e,
                                Ptr::new(property),
                                index
                            )
                        ))
                    }
                }
                _ => None,
            };
            if let Some(map) = map {
                if map != 0 {
                    texture = e.mem.u32(map.wrapping_add(8));
                    let bits = u32::from(e.mem.u16(map.wrapping_add(4)));
                    clamp = (bits >> 12) & 3;
                    filter = (bits >> 8) & 0xf;
                    if word & STAGE_MODIFIER_MASK == STAGE_MODIFIER_ACTIVE {
                        let low = u32::from(e.mem.u16(map.wrapping_add(4))) & 0xff;
                        let high = typed_call!(
                            crate::render::FAMILY,
                            0x00e7_ddf0,
                            crate::render::dx9_buffer_data::texture_stage_coord_index(
                                e,
                                Ptr::new(stage)
                            )
                        );
                        let value = low | (high & 0xffff_0000);
                        let flag = typed_call!(
                            super::FAMILY,
                            0x00e8_d3a0,
                            super::d3d_fragment_shader::stage_query_texcoord_save_flag(
                                e,
                                Ptr::new(stage)
                            )
                        );
                        let target = e.mem.u32(stage.wrapping_add(0x10));
                        let pushed = (property & 0xffff_ff00) | u32::from(flag);
                        typed_call!(
                            super::FAMILY,
                            0x00e8_8fc0,
                            stage_state_set_render_state(
                                e,
                                Ptr::new(target),
                                STAGE_TEXCOORD_INDEX,
                                value,
                                crate::word_as(pushed)
                            ); words target, STAGE_TEXCOORD_INDEX, value, pushed
                        );
                    }
                }
            }
        }
    } else if effects != 0 && (u32::from(kind) >> 8).wrapping_sub(5) <= 3 {
        let wanted = u32::from(kind) & 0xff;
        let light = match u32::from(kind) >> 8 {
            5 | 8 => {
                let offset = if kind >> 8 == 5 { 0x18 } else { 0x1c };
                let light = e.mem.u32(effects.wrapping_add(offset));
                if light != 0 && e.mem.u8(light.wrapping_add(0x9c)) != 0 {
                    light
                } else {
                    0
                }
            }
            6 => nth_light_on(e, e.mem.u32(effects.wrapping_add(0x14)), wanted),
            _ => nth_light_on(e, e.mem.u32(effects.wrapping_add(0x10)), wanted),
        };
        if light != 0 {
            texture = e.mem.u32(light.wrapping_add(0x124));
            clamp = e.mem.u32(light.wrapping_add(0x12c));
            filter = e.mem.u32(light.wrapping_add(0x128));
            if word & STAGE_MODIFIER_MASK == STAGE_MODIFIER_ACTIVE {
                let flag = typed_call!(
                    super::FAMILY,
                    0x00e8_d3a0,
                    super::d3d_fragment_shader::stage_query_texcoord_save_flag(e, Ptr::new(stage))
                );
                let extra = e.mem.u32(this.addr().wrapping_add(0x18));
                typed_call!(
                    super::FAMILY,
                    0x00e8_d3d0,
                    super::d3d_fragment_shader::fragment_shader_invoke_matrix_packer(
                        e,
                        Ptr::new(light),
                        stage,
                        u32::from(flag),
                        extra
                    )
                );
            }
        }
    }
    e.mem.set_u32(stage.wrapping_add(8), texture);
    typed_call!(
        super::FAMILY,
        0x00e7_de90,
        super::state::set_address_modes(e, Ptr::new(stage), clamp)
    );
    typed_call!(
        super::FAMILY,
        0x00e7_def0,
        super::state::set_filter_mode(e, Ptr::new(stage), filter)
    );
}

// Typed from 00e8db90
pub fn fragment_shader_construct(e: &mut Engine, this: Ptr, descriptor_name: u32) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00e8_18a0,
        super::d3d_render_state_group::shader_interface_construct(e, this)
    );
    e.mem.set_u8(base.wrapping_add(0x24), 0);
    e.mem.set_u8(base.wrapping_add(0x25), 0);
    for offset in [0x28u32, 0x2c, 0x30, 0x34, 0x38] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.mem.set_u32(base, FRAGMENT_SHADER_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(0x3c), INSTANCE_DESCRIPTOR_VTABLE);
    let member = Ptr::new(base.wrapping_add(0x40));
    let _: Ptr = typed_call!(
        crate::nimain::FAMILY,
        0x00ee_89f0,
        crate::nimain::scm_extra_data::entry_construct(e, member)
    );
    let _: Ptr = typed_call!(
        crate::nimain::FAMILY,
        0x00ee_8a10,
        crate::nimain::scm_extra_data::entry_assign(e, member, Ptr::new(descriptor_name))
    );
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e8_8fc0, stage_state_set_render_state(Ptr, u32, u32, u8)),
        entry!(0x00e8_91f0, stage_state_clear_render_states(Ptr)),
        entry!(0x00e8_9220, stage_state_clear_sampler_states(Ptr)),
        entry!(0x00e8_9350, stage_state_item_construct(Ptr) -> Ptr),
        entry!(0x00e8_9440, stage_state_block_delete(Ptr, u32) -> Ptr),
        entry!(0x00e8_9460, stage_state_alloc_items(u32) -> u32),
        entry!(0x00e8_94b0, stage_state_pool_grow(Ptr, u32)),
        entry!(0x00e8_9560, stage_state_block_destruct(Ptr)),
        entry!(0x00e8_95a0, stage_state_pool_destruct(Ptr)),
        entry!(0x00e8_95f0, stage_state_pool_init()),
        entry!(0x00e8_9630, stage_state_pool_acquire() -> u32),
        entry!(0x00e8_9670, stage_state_pool_release(Ptr)),
        entry!(0x00e8_9740, stage_state_pool_shutdown()),
        entry!(
            0x00e8_c120,
            vb_manager_layout_vertex_format(Ptr, u32, u32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00e8_c570,
            vb_manager_pack_screen_vertices(Ptr, u32, u16, u32, u32, u32, u8, u32, u32) -> u32
        ),
        entry!(
            0x00e8_c820,
            vb_manager_pack_skinned_vertices(Ptr, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00e8_cd60, vb_manager_clear_primary_map(Ptr)),
        entry!(0x00e8_ce30, vb_info_map_base_delete(Ptr, u32) -> Ptr),
        entry!(0x00e8_ce70, vb_info_map_delete(Ptr, u32) -> Ptr),
        entry!(0x00e8_ceb0, vb_manager_destruct(Ptr)),
        entry!(0x00e8_d0e0, vb_manager_construct(Ptr, u32) -> Ptr),
        entry!(0x00e8_d200, vb_manager_delete(Ptr, u32) -> Ptr),
        entry!(
            0x00e8_d890,
            fragment_shader_setup_texture_stage(Ptr, u32, u32, u32)
        ),
        entry!(0x00e8_db90, fragment_shader_construct(Ptr, u32) -> Ptr),
    ]
}
