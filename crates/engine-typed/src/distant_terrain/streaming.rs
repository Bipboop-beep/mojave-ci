//! Texture blend completion and recursive selection of high-priority object blocks.
use super::FAMILY;
use engine_core::prelude::*;

// Typed from 006ff380
pub fn end_texture_morph(e: &mut Engine, node: Ptr) {
    e.mem.set_u8(node.addr() + 0x54, 0);
    let source = e.mem.u32(node.addr() + 0x10);
    let target = typed_call!(
        crate::scene::FAMILY,
        0x0056_c7f0,
        crate::scene::helpers::held_at_2c(e, Ptr::new(source))
    );
    if target == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x006f_b940,
        super::terrain_chunk::set_blend_weights(e, Ptr::new(target), 0.0f32, 0.0f32, 1.0f32)
    );
    for stage in [0u32, 1] {
        e.vcall(target, 0xf0, &args![stage, 1u32, 0u32]);
    }
}

fn levels(e: &mut Engine, node: Ptr) -> (u32, u32) {
    let level = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    let parent = e.mem.u32(node.addr());
    let target = e.call(0x0059_bb30, &args![parent]).u32();
    (level, target)
}

// Typed from 006ff4c0
pub fn queue_objects(e: &mut Engine, node: Ptr) {
    let (level, target) = levels(e, node);
    let base = node.addr();
    let payload = e.mem.u32(base + 0x14);
    if level == target && payload != 0 {
        let y = u32::from(e.mem.u16(base + 10));
        let x = u32::from(e.mem.u16(base + 8));
        let key = e.mem.u32(base + 4);
        let parent = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, node));
        let world = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, parent));
        // The original pushes zero-extended coordinates even for negative i16 values.
        typed_call!(FAMILY,0x006f_6270,super::object_block::queue_high_priority_load(e,Ptr::new(payload),world,key,crate::word_as(x),crate::word_as(y)); words payload,world,key,x,y);
        return;
    }
    // Re-read both levels: the target getter can change the tree.
    let (level, target) = levels(e, node);
    if level > target {
        for offset in [0x20, 0x24, 0x28, 0x2c] {
            let child = e.mem.u32(base + offset);
            if child != 0 {
                typed_call!(FAMILY,0x006f_f4c0,queue_objects(e,Ptr::new(child)); inline);
            }
        }
    }
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006f_7540,construct_tree_block(Ptr,u32,u32,i16,i16)->Ptr),
        entry!(0x006f_76b0, destroy_tree_block(Ptr)),
        entry!(0x006f_7780, clear_hidden_trees(Ptr)),
        entry!(0x006f_f380, end_texture_morph(Ptr)),
        entry!(0x006f_f4c0, queue_objects(Ptr)),
    ]
}
const LAST_LEVEL: u32 = 0x011d_859c;
const HIDDEN_TREES: u32 = 0x34;
const SOURCE_FILE_NAME: u32 = 0x0106_dd30;
const BLOCK_COUNT: u32 = 0x011d_8598;
const TASK_SLOT_20: u32 = 0x20;
const TASK_MANAGER: u32 = 0x0120_2d98;
// Typed from 006f7540
pub fn construct_tree_block(
    e: &mut Engine,
    this: Ptr,
    owner: u32,
    level: u32,
    x: i16,
    y: i16,
) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::forms::FAMILY,
        0x0052_8cb0,
        crate::forms::fallout_shared::store_counted(e, crate::word_as(this), crate::word_as(0u32))
    );
    typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_9870,
        crate::distant_terrain::tree_block::construct_group_array(e, crate::word_as(base + 0x04))
    );
    typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_9680,
        crate::distant_terrain::tree_block::construct_instance_map(
            e,
            crate::word_as(base + 0x14),
            crate::word_as(0x25u32)
        )
    );
    typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_96b0,
        crate::distant_terrain::tree_block::construct_group_map(
            e,
            crate::word_as(base + 0x24),
            crate::word_as(0x25u32)
        )
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8660,
        crate::extra_data::object_templates::fn_00438660(e, crate::word_as(base + 0x34))
    );
    e.with_stack(4, |e, context| {
        typed_call!(crate::scene::FAMILY,0x0040_4eb0,crate::scene::helpers::scope_enter(e, crate::word_as(context), crate::word_as(0x25u32), crate::word_as(1u32), crate::word_as(SOURCE_FILE_NAME), crate::word_as(0x2eu32)));
        e.set_global(LAST_LEVEL, level);
        let count = e.global::<u32>(BLOCK_COUNT).wrapping_add(1);
        e.set_global(BLOCK_COUNT, count);
        let block=this.cast::<super::layout::BGSDistantTreeBlock>();
 e.set(block,super::layout::BGSDistantTreeBlock::node,Ptr::new(owner));
        e.set(block,super::layout::BGSDistantTreeBlock::loaded,0);
        e.set(block,super::layout::BGSDistantTreeBlock::attached,0);
        let inner = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, owner));
        let target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, inner));
        let memory = typed_call!(crate::crt::FAMILY,0x0040_1000,crate::crt::crt_a::operator_new(e, crate::word_as(0x48u32)); registers 0x48u32).u32();
        let task = if memory == 0 {
            0
        } else {
            typed_call!(crate::distant_terrain::FAMILY,0x006f_9360,crate::distant_terrain::tree_block::construct_load_task(e, crate::word_as(memory), crate::word_as(this), crate::word_as(target), crate::word_as(i32::from(x) as u32), crate::word_as(i32::from(y) as u32), crate::word_as(level), crate::word_as(0u32)); registers memory, this, target, i32::from(x) as u32, i32::from(y) as u32, level, 0u32)
            .u32()
        };
        typed_call!(crate::cell_refs::FAMILY,0x006f_74f0,crate::cell_refs::queue::task_pointer_assign(e, crate::word_as(this), crate::word_as(task)));
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this));
        e.vcall(held, TASK_SLOT_20, &args![]);
        typed_call!(crate::scene::FAMILY,0x0040_4ee0,crate::scene::helpers::scope_leave(e, crate::word_as(context)));
    });
    this
}

// Typed from 006f76b0
pub fn destroy_tree_block(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let count = e.global::<u32>(BLOCK_COUNT).wrapping_sub(1);
    e.set_global(BLOCK_COUNT, count);
    typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_86e0,
        crate::distant_terrain::tree_block::clear_groups(e, crate::word_as(this))
    );
    typed_call!(FAMILY,0x006f_7780,clear_hidden_trees(e,this); inline);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this)) != 0 {
        let task = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this));
        let manager = e.global::<u32>(TASK_MANAGER);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_ac40,
            crate::cell_refs::queue::cancel_task(
                e,
                crate::word_as(manager),
                crate::word_as(task),
                crate::word_as(0u32)
            )
        );
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x006f_74f0,
        crate::cell_refs::queue::task_pointer_assign(e, crate::word_as(this), crate::word_as(0u32))
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8690,
        crate::extra_data::object_templates::fn_00438690(e, crate::word_as(base + 0x34))
    );
    typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_9b80,
        crate::distant_terrain::tree_block::destroy_group_map(e, crate::word_as(base + 0x24))
    );
    typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_9940,
        crate::distant_terrain::tree_block::destroy_instance_map(e, crate::word_as(base + 0x14))
    );
    typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_98a0,
        crate::distant_terrain::tree_block::destroy_group_array(e, crate::word_as(base + 0x04))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_cbf0,
        crate::cell_refs::queue::task_pointer_release(e, crate::word_as(this))
    );
}

// Typed from 006f7780
pub fn clear_hidden_trees(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(
            e,
            crate::word_as(this.addr() + HIDDEN_TREES),
            crate::word_as(1u32)
        )
    );
}
