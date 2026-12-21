//! Distant tree block construction/destruction, blend reset, and four-way LOD tree
//! traversal from batch `unplaced-a-012`.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

use super::{held, object_block, terrain_chunk, tree_block, with_heap_context, FAMILY};
use crate::{cell_refs, crt, dispatch, extra_data, forms, scene};

const TREE_BLOCK_SOURCE_FILE: u32 = 0x0106_dd30;
const TREE_BLOCK_POOL: u32 = 0x25;
const TREE_BLOCK_LINE: u32 = 0x2e;
const TREE_BLOCK_COUNT: u32 = 0x011d_8598;
const TREE_BLOCK_LAST_ARG: u32 = 0x011d_859c;
const TASK_MANAGER: u32 = 0x0120_2d98;
const TASK_SIZE: u32 = 0x48;
const TASK_SLOT_QUEUE: u32 = 0x20;

const TARGET_LEVEL: u32 = 0x0059_bb30;

// Typed from 006f7540
/// Constructs a `BGSDistantTreeBlock`, queues its load task, and invokes virtual slot `+0x20`.
pub fn tree_block_ctor(e: &mut Engine, this: Ptr, first: u32, second: u32, x: i16, y: i16) -> Ptr {
    let base = this.addr();
    typed_call!(
        forms::FAMILY,
        0x0052_8cb0,
        forms::fallout_shared::store_counted(e, base, 0)
    );
    typed_call!(
        FAMILY,
        0x006f_9870,
        tree_block::construct_group_array(e, Ptr::new(base + 0x04))
    );
    typed_call!(
        FAMILY,
        0x006f_9680,
        tree_block::construct_instance_map(e, Ptr::new(base + 0x14), TREE_BLOCK_POOL)
    );
    typed_call!(
        FAMILY,
        0x006f_96b0,
        tree_block::construct_group_map(e, Ptr::new(base + 0x24), TREE_BLOCK_POOL)
    );
    typed_call!(
        extra_data::FAMILY,
        0x0043_8660,
        extra_data::object_templates::fn_00438660(e, base + 0x34)
    );
    with_heap_context(
        e,
        TREE_BLOCK_POOL,
        TREE_BLOCK_SOURCE_FILE,
        TREE_BLOCK_LINE,
        |e| {
            e.set_global(TREE_BLOCK_LAST_ARG, second);
            let count = e.global::<u32>(TREE_BLOCK_COUNT).wrapping_add(1);
            e.set_global(TREE_BLOCK_COUNT, count);
            e.mem.set_u32(base + 0x44, first);
            e.mem.set_u8(base + 0x48, 0);
            e.mem.set_u8(base + 0x49, 0);
            let inner = held(e, Ptr::new(first));
            let target = held(e, Ptr::new(inner));
            let memory = typed_call!(
                crt::FAMILY,
                0x0040_1000,
                crt::crt_a::operator_new(e, TASK_SIZE)
            )
            .addr();
            let task = if memory == 0 {
                0
            } else {
                typed_call!(
                    FAMILY,
                    0x006f_9360,
                    tree_block::construct_load_task(
                        e,
                        Ptr::new(memory),
                        this.cast(),
                        target,
                        u32::from_ne_bytes(i32::from(x).to_ne_bytes()),
                        u32::from_ne_bytes(i32::from(y).to_ne_bytes()),
                        second,
                        0u32,
                    )
                )
                .addr()
            };
            typed_call!(
                cell_refs::FAMILY,
                0x006f_74f0,
                cell_refs::queue::task_pointer_assign(e, base, task)
            );
            let queued = held(e, this);
            e.vcall(queued, TASK_SLOT_QUEUE, &args![]);
        },
    );
    this
}

// Typed from 006f76b0
/// Destroys a `BGSDistantTreeBlock`, cancels any live load task, and destroys its members.
pub fn tree_block_dtor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let count = e.global::<u32>(TREE_BLOCK_COUNT).wrapping_sub(1);
    e.set_global(TREE_BLOCK_COUNT, count);
    typed_call!(
        FAMILY,
        0x006f_86e0,
        tree_block::clear_groups(e, this.cast())
    );
    typed_call!(FAMILY, 0x006f_7780, tree_block_release_array(e, this));
    if held(e, this) != 0 {
        let task = held(e, this);
        let manager = e.global::<u32>(TASK_MANAGER);
        typed_call!(
            cell_refs::FAMILY,
            0x0044_ac40,
            cell_refs::queue::cancel_task(e, Ptr::new(manager), Ptr::new(task), 0)
        );
    }
    typed_call!(
        cell_refs::FAMILY,
        0x006f_74f0,
        cell_refs::queue::task_pointer_assign(e, base, 0)
    );
    typed_call!(
        extra_data::FAMILY,
        0x0043_8690,
        extra_data::object_templates::fn_00438690(e, base + 0x34)
    );
    typed_call!(
        FAMILY,
        0x006f_9b80,
        tree_block::destroy_group_map(e, Ptr::new(base + 0x24))
    );
    typed_call!(
        FAMILY,
        0x006f_9940,
        tree_block::destroy_instance_map(e, Ptr::new(base + 0x14))
    );
    typed_call!(
        FAMILY,
        0x006f_98a0,
        tree_block::destroy_group_array(e, Ptr::new(base + 0x04))
    );
    typed_call!(
        cell_refs::FAMILY,
        0x0044_cbf0,
        cell_refs::queue::task_pointer_release(e, base)
    );
}

// Typed from 006f7780
/// Releases the array member at `+0x34` of a `BGSDistantTreeBlock`.
pub fn tree_block_release_array(e: &mut Engine, this: Ptr) {
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, Ptr::new(this.addr() + 0x34), 1)
    );
}

// Typed from 006ff380
/// Clears the flag at `+0x54` and resets blend weights and virtual slot `+0xf0` on the held node.
pub fn chunk_blend_reset(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + 0x54, 0);
    let source = e.mem.u32(this.addr() + 0x10);
    let target = typed_call!(
        scene::FAMILY,
        0x0056_c7f0,
        scene::helpers::held_at_2c(e, Ptr::new(source))
    );
    if target != 0 {
        typed_call!(
            FAMILY,
            0x006f_b940,
            terrain_chunk::set_blend_weights(e, Ptr::new(target), 0.0, 0.0, 1.0)
        );
        e.vcall(target, 0xf0, &args![0u32, 1u32, 0u32]);
        e.vcall(target, 0xf0, &args![1u32, 1u32, 0u32]);
    }
}

// Typed from 006ff4c0
/// Recursively traverses a four-way distant-terrain tree and dispatches payloads at target level.
pub fn tree_node_visit_level(e: &mut Engine, this: Ptr) {
    let node = this.addr();
    let level = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
    let parent = e.mem.u32(node);
    let target = e.call(TARGET_LEVEL, &args![parent]).u32();
    if level == target && e.mem.u32(node + 0x14) != 0 {
        let height = u32::from(e.mem.u16(node + 0xa));
        let width = u32::from(e.mem.u16(node + 0x8));
        let key = e.mem.u32(node + 4);
        let first = held(e, this);
        let second = held(e, Ptr::new(first));
        let payload = e.mem.u32(node + 0x14);
        typed_call!(
            FAMILY,
            0x006f_6270,
            object_block::queue_high_priority_load(
                e,
                Ptr::new(payload),
                second,
                key,
                crate::word_as(width),
                crate::word_as(height),
            );
            words payload, second, key, width, height
        );
    } else {
        let level = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
        let parent = e.mem.u32(node);
        let target = e.call(TARGET_LEVEL, &args![parent]).u32();
        if level > target {
            for index in 0..4u32 {
                if e.mem.u32(node + 0x20 + index * 4) != 0 {
                    let child = e.mem.u32(node + 0x20 + index * 4);
                    typed_call!(
                        FAMILY,
                        0x006f_f4c0,
                        tree_node_visit_level(e, Ptr::new(child))
                    );
                }
            }
        }
    }
}

/// Registered native entries for this batch's distant-terrain functions.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006f_7540, tree_block_ctor(Ptr, u32, u32, i16, i16) -> Ptr),
        entry!(0x006f_76b0, tree_block_dtor(Ptr)),
        entry!(0x006f_7780, tree_block_release_array(Ptr)),
        entry!(0x006f_f380, chunk_blend_reset(Ptr)),
        entry!(0x006f_f4c0, tree_node_visit_level(Ptr)),
    ]
}
