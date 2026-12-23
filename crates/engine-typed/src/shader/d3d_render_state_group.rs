//! `NiD3DRenderStateGroup` and its entry/block pools (`run_00e7eea0` 4, `run_00e7ef80` 19)
//! and `NiD3DShader` pipeline/extra-data methods (`run_00e81170` 10, excl. `00e812f0` in
//! `render/stream.rs`) (`gamebryo-061`, 33 functions).

use super::d3d_shader_declaration::{array_bytes, bits_to_i32, new_pool_block, pool_add_block};
use crate::nimain::helpers::{assign_ref_counted, ni_free, ni_new, ni_sized_delete};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;

const RENDERER_GLOBAL: u32 = 0x0126_f710;
const RENDER_STATE_GLOBAL: u32 = 0x0126_f714;
const BLOCK_POOL_GLOBAL: u32 = 0x0126_f718;
const ENTRY_POOL_GLOBAL: u32 = 0x0126_f71c;
const PASS_TARGET_GLOBAL: u32 = 0x0126_f728;
const CURRENT_PASS_GLOBAL: u32 = 0x0126_f74c;
const EXTRA_DATA_NAME_GLOBAL: u32 = 0x0126_f750;
const SHIFT_GLOBAL: u32 = 0x0110_1294;

const SHADER_INTERFACE_VTABLE: u32 = 0x010e_f39c;
const ENTRY_CONSTRUCT_ADDR: u32 = 0x00e7_ee70;
const BLOCK_CONSTRUCT_ADDR: u32 = 0x00e7_ee80;

const POOL_HEADER_SIZE: u32 = 0x18;
const POOL_CHAIN_BLOCK_SIZE: u32 = 0x0c;
const STATE_BLOCK_SIZE: u32 = 0x14;
const STATE_ENTRY_SIZE: u32 = 0x10;
const EXTRA_DATA_SIZE: u32 = 0x30;
const BLOCK_POOL_INITIAL_GROWTH: u32 = 8;
const ENTRY_POOL_INITIAL_GROWTH: u32 = 0x10;

fn ni_array_free(e: &mut Engine, block: u32, elem_size: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1490,
        crate::crt::ni_file::free(e, block);
        words block;
        unused elem_size
    );
}

fn ni_array_alloc(e: &mut Engine, bytes: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1420,
        crate::crt::ni_file::allocate_kind_2(e, bytes)
    )
}

fn pool_add_unique(e: &mut Engine, pool: u32, slot: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x00e7_ec00,
        crate::animation::sequence_update::add_unique(e, Ptr::new(pool), slot)
    );
}

fn make_pool_header(e: &mut Engine, slot: u32, size: u32) {
    let block = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER, POOL_HEADER_SIZE],
        )
        .u32();
    if block == 0 {
        e.mem.set_u32(slot, 0);
        return;
    }
    e.mem.set_u32(block, 0);
    e.mem.set_u32(block + 4, 0);
    e.mem.set_u32(block + 8, 0);
    e.mem.set_u32(block + 0xc, 0);
    e.mem.set_u32(block + 0x10, size);
    e.mem.set_u32(block + 0x14, size);
    e.mem.set_u32(slot, block);
}

fn pool_take(e: &mut Engine, pool: u32, grow_pool: impl FnOnce(&mut Engine, Ptr, u32)) -> u32 {
    if e.mem.u32(pool.wrapping_add(8)) == 0 {
        let growth = e.mem.u32(pool.wrapping_add(0x10));
        grow_pool(e, Ptr::new(pool), growth);
        let growth = e.mem.u32(pool.wrapping_add(0x10));
        e.mem
            .set_u32(pool.wrapping_add(0x10), growth.wrapping_add(growth));
    }
    let elements = e.mem.u32(pool);
    let element = e.mem.u32(elements);
    let count = e.mem.u32(pool.wrapping_add(8)).wrapping_sub(1);
    e.mem.set_u32(pool.wrapping_add(8), count);
    let last = e.mem.u32(elements.wrapping_add(count.wrapping_mul(4)));
    e.mem.set_u32(elements, last);
    element
}

fn append_entry(e: &mut Engine, block: u32, entry: u32, count: u32, last: u32) {
    let tail = e.mem.u32(block + last);
    if tail != 0 {
        e.mem.set_u32(tail.wrapping_add(0xc), entry);
        let tail = e.mem.u32(block + last);
        e.mem.set_u32(entry.wrapping_add(8), tail);
    }
    e.mem.set_u32(entry.wrapping_add(0xc), 0);
    let entries = e.mem.u32(block + count).wrapping_add(1);
    e.mem.set_u32(block + count, entries);
    e.mem.set_u32(block + last, entry);
}

fn unlink_entry(e: &mut Engine, block: u32, entry: u32, count: u32, last: u32) {
    let before = e.mem.u32(entry.wrapping_add(8));
    let after = e.mem.u32(entry.wrapping_add(0xc));
    if before != 0 {
        e.mem.set_u32(before.wrapping_add(0xc), after);
    }
    if after != 0 {
        e.mem.set_u32(after.wrapping_add(8), before);
    }
    if entry == e.mem.u32(block.wrapping_add(last)) {
        e.mem.set_u32(block.wrapping_add(last), before);
    }
    let entries = e.mem.u32(block.wrapping_add(count)).wrapping_sub(1);
    e.mem.set_u32(block.wrapping_add(count), entries);
    e.mem.set_u32(entry.wrapping_add(8), 0);
    e.mem.set_u32(entry.wrapping_add(0xc), 0);
}

fn release_entries(e: &mut Engine, block: u32, last: u32, slot: Ptr) {
    let mut entry = e.mem.u32(block + last);
    while entry != 0 {
        let previous = e.mem.u32(entry.wrapping_add(8));
        let pool = e.global::<u32>(ENTRY_POOL_GLOBAL);
        e.mem.set_u32(slot.addr(), entry);
        pool_add_unique(e, pool, slot);
        entry = previous;
    }
}

fn add_unique_inline(e: &mut Engine, pool: u32, element: u32) -> u32 {
    let used = e.mem.u32(pool + 8);
    let elements = e.mem.u32(pool);
    let mut found = None;
    for index in 0..used {
        if e.mem.u32(elements.wrapping_add(4 * index)) == element {
            found = Some(index);
            break;
        }
    }
    if let Some(index) = found {
        if index != u32::MAX {
            return pool;
        }
    }
    let capacity = e.mem.u32(pool + 4);
    if used == capacity {
        let new = if capacity != 0 {
            capacity.wrapping_add(capacity)
        } else {
            1
        };
        engine_core::typed_call!(
            crate::misc_arrays::FAMILY,
            0x00a3_11e0,
            crate::misc_arrays::arrays::resize_word_set(e, pool, new)
        );
    }
    let used = e.mem.u32(pool + 8);
    let elements = e.mem.u32(pool);
    e.mem
        .set_u32(elements.wrapping_add(used.wrapping_mul(4)), element);
    e.mem.set_u32(pool + 8, used.wrapping_add(1));
    e.global::<u32>(ENTRY_POOL_GLOBAL)
}

// Typed from 00e7ee70
pub fn state_entry_construct(e: &mut Engine, this: Ptr) -> Ptr {
    for offset in [0u32, 4, 8, 0xc] {
        e.mem.set_u32(this.addr() + offset, 0);
    }
    this
}

// Typed from 00e7ee80
pub fn state_block_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u8(base, 0);
    for offset in [4u32, 8, 0xc, 0x10] {
        e.mem.set_u32(base + offset, 0);
    }
    this
}

// Typed from 00e7eea0
pub fn render_state_group_set_renderer(e: &mut Engine, renderer: u32) {
    e.mem.set_u32(RENDERER_GLOBAL, renderer);
    let library = if renderer != 0 {
        e.mem.u32(renderer.wrapping_add(0x8b8))
    } else {
        0
    };
    e.mem.set_u32(RENDER_STATE_GLOBAL, library);
}

// Typed from 00e7eed0
pub fn render_state_group_apply(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    for (start, list) in [(8u32, 0u32), (0x10, 1)] {
        let mut entry = e.mem.u32(base.wrapping_add(start));
        while entry != 0 {
            let value = e.mem.u32(entry.wrapping_add(4));
            let library = e.mem.u32(RENDER_STATE_GLOBAL);
            let state = e.mem.u32(entry);
            e.vcall(library, 0x68, &args![state, value, list, 0u32]);
            entry = e.mem.u32(entry.wrapping_add(8));
        }
    }
    0
}

// Typed from 00e7ef80
pub fn render_state_group_unlink_unsaved(e: &mut Engine, this: Ptr, entry: u32) {
    unlink_entry(e, this.addr(), entry, 4, 8);
}

// Typed from 00e7efc0
pub fn render_state_group_unlink_saved(e: &mut Engine, this: Ptr, entry: u32) {
    unlink_entry(e, this.addr(), entry, 0xc, 0x10);
}

// Typed from 00e7f000
pub fn render_state_group_find_entry(e: &mut Engine, this: Ptr, state: u32, list: Ptr) -> u32 {
    let base = this.addr();
    for (last, which) in [(8u32, 0u8), (0x10, 1)] {
        let mut entry = e.mem.u32(base + last);
        while entry != 0 {
            if e.mem.u32(entry) == state {
                e.mem.set_u8(list.addr(), which);
                return entry;
            }
            entry = e.mem.u32(entry + 8);
        }
    }
    0
}

// Typed from 00e7f050
pub fn entry_pool_block_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00e7_f070,
        entry_pool_block_destruct(e, this)
    );
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00e7f070
pub fn entry_pool_block_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let entries = e.mem.u32(base);
    ni_array_free(e, entries, STATE_ENTRY_SIZE);
    let next = e.mem.u32(base.wrapping_add(8));
    if next != 0 {
        typed_call!(
            super::FAMILY,
            0x00e7_f070,
            entry_pool_block_destruct(e, Ptr::new(next))
        );
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, next]);
    }
}

// Typed from 00e7f0a0
pub fn alloc_state_block_array(e: &mut Engine, count: u32) -> u32 {
    let total = array_bytes(count, STATE_BLOCK_SIZE).saturating_add(4);
    let block = ni_array_alloc(e, total);
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            block + 4,
            STATE_BLOCK_SIZE,
            bits_to_i32(count),
            BLOCK_CONSTRUCT_ADDR,
        )
    );
    block + 4
}

// Typed from 00e7f0f0
pub fn entry_pool_block_construct(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 4, count);
    e.mem.set_u32(base + 8, 0);
    if count == 0 {
        e.mem.set_u32(base, 0);
        return this;
    }
    let entries = ni_array_alloc(e, array_bytes(count, STATE_ENTRY_SIZE));
    if entries == 0 {
        e.mem.set_u32(base, 0);
        return this;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            entries,
            STATE_ENTRY_SIZE,
            bits_to_i32(count),
            ENTRY_CONSTRUCT_ADDR,
        )
    );
    e.mem.set_u32(base, entries);
    this
}

// Typed from 00e7f160
pub fn block_pool_grow(e: &mut Engine, this: Ptr, growth: u32) {
    let block = new_pool_block(e, growth, |e, n| {
        typed_call!(super::FAMILY, 0x00e7_f0a0, alloc_state_block_array(e, n))
    });
    pool_add_block(e, this.addr(), growth, block, STATE_BLOCK_SIZE);
}

// Typed from 00e7f210
pub fn entry_pool_grow(e: &mut Engine, this: Ptr, growth: u32) {
    let memory = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER, POOL_CHAIN_BLOCK_SIZE],
        )
        .u32();
    let block = if memory != 0 {
        typed_call!(
            super::FAMILY,
            0x00e7_f0f0,
            entry_pool_block_construct(e, Ptr::new(memory), growth)
        )
        .addr()
    } else {
        0
    };
    pool_add_block(e, this.addr(), growth, block, STATE_ENTRY_SIZE);
}

// Typed from 00e7f2b0
pub fn render_state_pools_init(e: &mut Engine) {
    make_pool_header(e, BLOCK_POOL_GLOBAL, BLOCK_POOL_INITIAL_GROWTH);
    make_pool_header(e, ENTRY_POOL_GLOBAL, ENTRY_POOL_INITIAL_GROWTH);
}

// Typed from 00e7f320
pub fn render_state_group_cleanup(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut pool = e.global::<u32>(ENTRY_POOL_GLOBAL);
    for last in [8u32, 0x10] {
        let mut entry = e.mem.u32(base + last);
        while entry != 0 {
            let previous = e.mem.u32(entry + 8);
            pool = add_unique_inline(e, pool, entry);
            entry = previous;
        }
    }
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0x10, 0);
}

// Typed from 00e7f430
pub fn render_state_group_set_state(
    e: &mut Engine,
    this: Ptr,
    state: u32,
    value: u32,
    second_list: u8,
) {
    let base = this.addr();
    let (entry, in_second) = e.with_stack(4, |e, local| {
        e.mem.set_u8(local.addr(), 0);
        let entry = typed_call!(
            super::FAMILY,
            0x00e7_f000,
            render_state_group_find_entry(e, this, state, local)
        );
        (entry, e.mem.u8(local.addr()))
    });
    if entry != 0 {
        e.mem.set_u32(entry + 4, value);
        if in_second == second_list {
            return;
        }
        if in_second != 0 {
            typed_call!(
                super::FAMILY,
                0x00e7_efc0,
                render_state_group_unlink_saved(e, this, entry)
            );
            append_entry(e, base, entry, 4, 8);
        } else {
            typed_call!(
                super::FAMILY,
                0x00e7_ef80,
                render_state_group_unlink_unsaved(e, this, entry)
            );
            append_entry(e, base, entry, 0xc, 0x10);
        }
        return;
    }
    let pool = e.global::<u32>(ENTRY_POOL_GLOBAL);
    let entry = pool_take(e, pool, |e, p, g| {
        typed_call!(super::FAMILY, 0x00e7_f210, entry_pool_grow(e, p, g));
    });
    e.mem.set_u32(entry.wrapping_add(8), 0);
    e.mem.set_u32(entry.wrapping_add(0xc), 0);
    e.mem.set_u32(entry, state);
    e.mem.set_u32(entry.wrapping_add(4), value);
    if second_list != 0 {
        append_entry(e, base, entry, 0xc, 0x10);
    } else {
        append_entry(e, base, entry, 4, 8);
    }
}

// Typed from 00e7f550
pub fn render_state_group_remove_state(e: &mut Engine, this: Ptr, state: u32) {
    let base = this.addr();
    let (entry, in_second) = e.with_stack(4, |e, local| {
        let flag = local.addr() + 3;
        e.mem.set_u8(flag, 0);
        let entry = typed_call!(
            super::FAMILY,
            0x00e7_f000,
            render_state_group_find_entry(e, this, state, Ptr::new(flag))
        );
        (entry, e.mem.u8(flag))
    });
    if entry == 0 {
        return;
    }
    if in_second != 0 {
        unlink_entry(e, base, entry, 0xc, 0x10);
    } else {
        unlink_entry(e, base, entry, 4, 8);
    }
    let pool = e.mem.u32(ENTRY_POOL_GLOBAL);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), entry);
        pool_add_unique(e, pool, slot);
    });
}

// Typed from 00e7f5d0
pub fn render_state_group_get_free(e: &mut Engine) -> u32 {
    let pool = e.global::<u32>(BLOCK_POOL_GLOBAL);
    let block = pool_take(e, pool, |e, p, g| {
        typed_call!(super::FAMILY, 0x00e7_f160, block_pool_grow(e, p, g));
    });
    if e.mem.u8(block) == 0 {
        e.mem.set_u8(block, 1);
    }
    block
}

// Typed from 00e7f610
pub fn render_state_pools_shutdown(e: &mut Engine) {
    let pool = e.mem.u32(BLOCK_POOL_GLOBAL);
    if pool != 0 {
        let chain = e.mem.u32(pool.wrapping_add(0xc));
        e.mem.set_u32(pool.wrapping_add(8), 0);
        if chain != 0 {
            typed_call!(
                super::FAMILY,
                0x00e7_f790,
                block_pool_block_destruct(e, Ptr::new(chain))
            );
            e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, chain]);
        }
        let elements = e.mem.u32(pool);
        ni_free(e, elements);
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, pool]);
    }
    let pool = e.mem.u32(ENTRY_POOL_GLOBAL);
    if pool != 0 {
        let chain = e.mem.u32(pool.wrapping_add(0xc));
        e.mem.set_u32(pool.wrapping_add(8), 0);
        if chain != 0 {
            let entries = e.mem.u32(chain);
            ni_array_free(e, entries, STATE_ENTRY_SIZE);
            let next = e.mem.u32(chain.wrapping_add(8));
            if next != 0 {
                let _: Ptr = typed_call!(
                    super::FAMILY,
                    0x00e7_f050,
                    entry_pool_block_delete(e, Ptr::new(next), 1)
                );
            }
            e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, chain]);
        }
        let elements = e.mem.u32(pool);
        ni_free(e, elements);
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, pool]);
    }
}

// Typed from 00e7f6b0
pub fn render_state_group_release(e: &mut Engine, block: Ptr) {
    let block = block.addr();
    if block == 0 {
        return;
    }
    if e.mem.u8(block) == 0 {
        typed_call!(
            super::FAMILY,
            0x00e7_f320,
            render_state_group_cleanup(e, Ptr::new(block))
        );
        ni_sized_delete(e, block, STATE_BLOCK_SIZE);
        return;
    }
    e.with_stack(4, |e, slot| {
        release_entries(e, block, 8, slot);
        e.mem.set_u32(block + 8, 0);
        e.mem.set_u32(block + 4, 0);
        release_entries(e, block, 0x10, slot);
        e.mem.set_u32(block + 0x10, 0);
        e.mem.set_u32(block + 0xc, 0);
        let pool = e.global::<u32>(BLOCK_POOL_GLOBAL);
        e.mem.set_u32(slot.addr(), block);
        pool_add_unique(e, pool, slot);
    });
}

// Typed from 00e7f750
pub fn delete_state_block_array(e: &mut Engine, array: u32) {
    if array == 0 {
        return;
    }
    let count = e.mem.u32(array.wrapping_sub(4));
    let mut block = array.wrapping_add(count.wrapping_mul(STATE_BLOCK_SIZE));
    let mut left = count.wrapping_sub(1);
    while bits_to_i32(left) >= 0 {
        block = block.wrapping_sub(STATE_BLOCK_SIZE);
        typed_call!(
            super::FAMILY,
            0x00e7_f320,
            render_state_group_cleanup(e, Ptr::new(block))
        );
        left = left.wrapping_sub(1);
    }
    ni_array_free(e, array.wrapping_sub(4), STATE_BLOCK_SIZE);
}

// Typed from 00e7f790
pub fn block_pool_block_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let blocks = e.mem.u32(base);
    typed_call!(
        super::FAMILY,
        0x00e7_f750,
        delete_state_block_array(e, blocks)
    );
    let next = e.mem.u32(base.wrapping_add(8));
    if next != 0 {
        typed_call!(
            super::FAMILY,
            0x00e7_f790,
            block_pool_block_destruct(e, Ptr::new(next))
        );
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, next]);
    }
}

// Typed from 00e7f7c0
pub fn pass_get_render_state(e: &mut Engine, _this: Ptr) -> u32 {
    e.mem.u32(PASS_TARGET_GLOBAL)
}

// Typed from 00e81170
#[allow(clippy::too_many_arguments)]
pub fn d3d_shader_pre_process_pipeline(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    a4: u32,
    a5: u32,
    _unused_6: u32,
    _unused_7: u32,
) -> u32 {
    let base = this.addr();
    if e.mem.u8(base.wrapping_add(0x10)) == 0 {
        return u32::MAX;
    }
    if e.mem.u8(base.wrapping_add(0x24)) != 0 {
        let state = e.mem.u32(base.wrapping_add(0x1c));
        e.vcall(state, 8, &args![a4]);
    }
    if e.mem.u8(base.wrapping_add(0x25)) != 0 {
        let renderer = e.mem.u32(base.wrapping_add(0x18));
        let object = e.mem.u32(renderer.wrapping_add(0x8c8));
        if object != 0 {
            let word = e.mem.u32(a4.wrapping_add(0x14));
            typed_call!(
                super::FAMILY,
                0x00e8_bb70,
                super::d3d_light_manager::light_manager_setup_lighting(
                    e,
                    Ptr::new(object),
                    a5,
                    word,
                    0u32,
                )
            );
        }
    }
    let block = e.mem.u32(base.wrapping_add(0x2c));
    if block != 0 {
        let _: u32 = typed_call!(
            super::FAMILY,
            0x00e7_eed0,
            render_state_group_apply(e, Ptr::new(block))
        );
    }
    0
}

// Typed from 00e811d0
#[allow(clippy::too_many_arguments)]
pub fn d3d_shader_setup_programs(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
    a8: u32,
) -> u32 {
    let base = this.addr();
    if geometry != 0 {
        let extra = typed_call!(
            crate::scene::FAMILY,
            0x00a5_bdd0,
            crate::scene::extra::get_extra_data(
                e,
                Ptr::new(geometry),
                Ptr::new(EXTRA_DATA_NAME_GLOBAL),
            )
        )
        .addr();
        if extra != 0 {
            e.mem.set_u32(extra.wrapping_add(0x18), 0);
            e.mem.set_u32(extra.wrapping_add(0x20), 0);
        }
    }
    let pass_word = e.mem.u32(base.wrapping_add(0x38));
    let pass = e.mem.u32(CURRENT_PASS_GLOBAL);
    let result = e
        .vcall(
            pass,
            4,
            &args![geometry, a2, a3, a4, a5, a6, a7, a8, pass_word],
        )
        .u32();
    for (map_at, shader_at) in [(0x30u32, 0x44u32), (0x34, 0x5c)] {
        let map = e.mem.u32(base.wrapping_add(map_at));
        if map == 0 {
            continue;
        }
        let pass = e.mem.u32(CURRENT_PASS_GLOBAL);
        let shader = e.mem.u32(pass.wrapping_add(shader_at));
        if shader != 0 {
            let pass_word = e.mem.u32(base.wrapping_add(0x38));
            e.vcall(
                map,
                0x78,
                &args![shader, geometry, a2, a3, a4, a5, a6, a7, a8, pass_word, 1u32],
            );
        }
    }
    if e.mem.u32(base.wrapping_add(0x38)) == 0 {
        let own = e.mem.u32(base.wrapping_add(0x28));
        if own != 0 {
            let state = e.mem.u32(base.wrapping_add(0x1c));
            let vtable = e.mem.u32(state);
            let declaration = e.vcall(own, 0xb4, &args![]).u32();
            let state = e.mem.u32(base.wrapping_add(0x1c));
            let set = e.mem.u32(vtable.wrapping_add(0xac));
            e.call(set, &args![state, declaration, 0u32]);
        }
    }
    result
}

// Typed from 00e81420
pub fn d3d_shader_set_declaration(e: &mut Engine, this: Ptr, object: u32) {
    assign_ref_counted(e, this.addr().wrapping_add(0x28), object);
}

// Typed from 00e81470
pub fn d3d_shader_destroy_renderer_data(e: &mut Engine, this: Ptr) {
    let current = e.mem.u32(CURRENT_PASS_GLOBAL);
    if current != 0 {
        let first = e.mem.u32(current.wrapping_add(0x44));
        if first != 0 {
            e.vcall(first, 0x84, &args![]);
        }
        let second = e.mem.u32(current.wrapping_add(0x5c));
        if second != 0 {
            e.vcall(second, 0x9c, &args![]);
        }
    }
    e.mem.set_u8(this.addr().wrapping_add(0x10), 0);
}

// Typed from 00e814b0
pub fn d3d_shader_recreate_renderer_data(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x18)) == 0 {
        return;
    }
    let pass = e.mem.u32(CURRENT_PASS_GLOBAL);
    if pass != 0 {
        let first = e.mem.u32(pass.wrapping_add(0x44));
        if first != 0 {
            e.vcall(first, 0x88, &args![]);
        }
        let second = e.mem.u32(pass.wrapping_add(0x5c));
        if second != 0 {
            e.vcall(second, 0xa0, &args![]);
        }
    }
    e.mem.set_u8(base.wrapping_add(0x10), 1);
}

// Typed from 00e814f0
pub fn d3d_shader_has_pixel_shader(e: &mut Engine, _unused_this: Ptr) -> u32 {
    let pass = e.mem.u32(CURRENT_PASS_GLOBAL);
    (pass & 0xffff_ff00) | u32::from(e.mem.u32(pass.wrapping_add(0x5c)) != 0)
}

// Typed from 00e81500
pub fn d3d_shader_has_vertex_shader(e: &mut Engine, _unused_this: Ptr) -> u32 {
    let pass = e.mem.u32(CURRENT_PASS_GLOBAL);
    (pass & 0xffff_ff00) | u32::from(e.mem.u32(pass.wrapping_add(0x44)) != 0)
}

fn counted_entry(e: &Engine, entry: u32) -> bool {
    entry != 0 && e.mem.u32(entry.wrapping_add(0x14)) & 0xf000_0000 == 0x3000_0000
}

fn count_entries(e: &mut Engine, map: u32, reread: Option<u32>) -> u32 {
    let mut found = 0u32;
    if map == 0 {
        return found;
    }
    let count = u32::from(e.mem.u16(map.wrapping_add(0x18)));
    for index in 0..count {
        let map = reread.map_or(map, |at| e.mem.u32(at));
        let entry = e.vcall(map, 0x74, &args![index]).u32();
        if counted_entry(e, entry) {
            found += 1;
        }
    }
    found
}

#[allow(clippy::too_many_arguments)]
fn record_entries(
    e: &mut Engine,
    map: u32,
    reread: Option<u32>,
    count: u32,
    geometry: u32,
    extra: u32,
    records: u32,
    tally: u32,
    shifted: bool,
) {
    for index in 0..count {
        let map = reread.map_or(map, |at| e.mem.u32(at));
        let entry = e.vcall(map, 0x74, &args![index]).u32();
        if !counted_entry(e, entry) {
            continue;
        }
        let found = typed_call!(
            crate::scene::FAMILY,
            0x00a5_bdd0,
            crate::scene::extra::get_extra_data(
                e,
                Ptr::new(geometry),
                Ptr::new(entry.wrapping_add(0xc)),
            )
        )
        .addr();
        if found == 0 {
            continue;
        }
        let shift = e.mem.u32(SHIFT_GLOBAL) & 0x1f;
        let high = if shifted { 0xffu32 << shift } else { 0 };
        let value = high | e.mem.u32(entry.wrapping_add(0x1c));
        let index = e.mem.u32(extra.wrapping_add(tally));
        let array = e.mem.u32(extra.wrapping_add(records));
        e.mem
            .set_u32(array.wrapping_add(index.wrapping_mul(8)), value);
        let index = e.mem.u32(extra.wrapping_add(tally));
        let array = e.mem.u32(extra.wrapping_add(records));
        e.mem.set_u32(
            array.wrapping_add(index.wrapping_mul(8)).wrapping_add(4),
            found,
        );
        let next = e.mem.u32(extra.wrapping_add(tally)).wrapping_add(1);
        e.mem.set_u32(extra.wrapping_add(tally), next);
    }
}

// Typed from 00e81510
pub fn d3d_shader_rebuild_constant_extra_data(e: &mut Engine, shader: Ptr, geometry: u32) {
    let shader = shader.addr();
    let _: bool = typed_call!(
        crate::nimain::FAMILY,
        0x00a5_be90,
        crate::nimain::object_net::remove_extra_data(
            e,
            Ptr::new(geometry),
            Ptr::new(EXTRA_DATA_NAME_GLOBAL),
        )
    );
    let vertex_map_at = shader.wrapping_add(0x34);
    let pixel_map_at = shader.wrapping_add(0x30);
    let vertex_map = e.mem.u32(vertex_map_at);
    let mut first = count_entries(e, vertex_map, Some(vertex_map_at));
    let pixel_map = e.mem.u32(pixel_map_at);
    let mut second = count_entries(e, pixel_map, Some(pixel_map_at));
    let pass = e.mem.u32(CURRENT_PASS_GLOBAL);
    if pass != 0 {
        let map = e.mem.u32(pass.wrapping_add(0x34));
        second = second.wrapping_add(count_entries(e, map, None));
        let map = e.mem.u32(pass.wrapping_add(0x48));
        first = first.wrapping_add(count_entries(e, map, None));
    }
    if first == 0 && second == 0 {
        return;
    }
    let block = ni_new(e, EXTRA_DATA_SIZE);
    let extra = if block != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00ee_8910,
            crate::nimain::scm_extra_data::construct(
                e,
                Ptr::new(block),
                EXTRA_DATA_NAME_GLOBAL,
                first,
                second,
            )
        )
        .addr()
    } else {
        0
    };
    let pass = e.mem.u32(CURRENT_PASS_GLOBAL);
    if pass != 0 {
        for (map_at, records, tally) in [
            (pixel_map_at, 0x2cu32, 0x20u32),
            (vertex_map_at, 0x24, 0x18),
        ] {
            let map = e.mem.u32(map_at);
            let count = if map != 0 {
                u32::from(e.mem.u16(map.wrapping_add(0x18)))
            } else {
                0
            };
            record_entries(
                e,
                map,
                Some(map_at),
                count,
                geometry,
                extra,
                records,
                tally,
                true,
            );
        }
        for (map_at, records, tally) in [(0x34u32, 0x2cu32, 0x20u32), (0x48, 0x24, 0x18)] {
            let map = e.mem.u32(pass.wrapping_add(map_at));
            if map == 0 {
                continue;
            }
            let count = u32::from(e.mem.u16(map.wrapping_add(0x18)));
            record_entries(e, map, None, count, geometry, extra, records, tally, false);
        }
    }
    let _: bool = typed_call!(
        crate::nimain::FAMILY,
        0x00a5_bca0,
        crate::nimain::object_net::add_extra_data_unnamed(e, Ptr::new(geometry), Ptr::new(extra))
    );
}

// Typed from 00e81880
pub fn d3d_shader_setup_geometry(e: &mut Engine, this: Ptr, geometry: u32) -> bool {
    typed_call!(
        super::FAMILY,
        0x00e8_1510,
        d3d_shader_rebuild_constant_extra_data(e, this, geometry)
    );
    true
}

// Typed from 00e818a0
pub fn shader_interface_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let _: Ptr = typed_call!(
        crate::dispatch::FAMILY,
        0x00a8_f440,
        crate::dispatch::lifecycle::ni_shader_construct(e, this)
    );
    for offset in [0x14u32, 0x18, 0x1c] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u8(base + 0x20, 0);
    e.mem.set_u32(base, SHADER_INTERFACE_VTABLE);
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e7_ee70, state_entry_construct(Ptr) -> Ptr),
        entry!(0x00e7_ee80, state_block_construct(Ptr) -> Ptr),
        entry!(0x00e7_eea0, render_state_group_set_renderer(u32)),
        entry!(0x00e7_eed0, render_state_group_apply(Ptr) -> u32),
        entry!(0x00e7_ef80, render_state_group_unlink_unsaved(Ptr, u32)),
        entry!(0x00e7_efc0, render_state_group_unlink_saved(Ptr, u32)),
        entry!(
            0x00e7_f000,
            render_state_group_find_entry(Ptr, u32, Ptr) -> u32
        ),
        entry!(0x00e7_f050, entry_pool_block_delete(Ptr, u32) -> Ptr),
        entry!(0x00e7_f070, entry_pool_block_destruct(Ptr)),
        entry!(0x00e7_f0a0, alloc_state_block_array(u32) -> u32),
        entry!(0x00e7_f0f0, entry_pool_block_construct(Ptr, u32) -> Ptr),
        entry!(0x00e7_f160, block_pool_grow(Ptr, u32)),
        entry!(0x00e7_f210, entry_pool_grow(Ptr, u32)),
        entry!(0x00e7_f2b0, render_state_pools_init()),
        entry!(0x00e7_f320, render_state_group_cleanup(Ptr)),
        entry!(0x00e7_f430, render_state_group_set_state(Ptr, u32, u32, u8)),
        entry!(0x00e7_f550, render_state_group_remove_state(Ptr, u32)),
        entry!(0x00e7_f5d0, render_state_group_get_free() -> u32),
        entry!(0x00e7_f610, render_state_pools_shutdown()),
        entry!(0x00e7_f6b0, render_state_group_release(Ptr)),
        entry!(0x00e7_f750, delete_state_block_array(u32)),
        entry!(0x00e7_f790, block_pool_block_destruct(Ptr)),
        entry!(0x00e7_f7c0, pass_get_render_state(Ptr) -> u32),
        entry!(
            0x00e8_1170,
            d3d_shader_pre_process_pipeline(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e8_11d0,
            d3d_shader_setup_programs(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00e8_1420, d3d_shader_set_declaration(Ptr, u32)),
        entry!(0x00e8_1470, d3d_shader_destroy_renderer_data(Ptr)),
        entry!(0x00e8_14b0, d3d_shader_recreate_renderer_data(Ptr)),
        entry!(0x00e8_14f0, d3d_shader_has_pixel_shader(Ptr) -> u32),
        entry!(0x00e8_1500, d3d_shader_has_vertex_shader(Ptr) -> u32),
        entry!(
            0x00e8_1510,
            d3d_shader_rebuild_constant_extra_data(Ptr, u32)
        ),
        entry!(0x00e8_1880, d3d_shader_setup_geometry(Ptr, u32) -> bool),
        entry!(0x00e8_18a0, shader_interface_construct(Ptr) -> Ptr),
    ]
}
