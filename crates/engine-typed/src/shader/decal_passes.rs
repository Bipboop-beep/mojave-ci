//! BSShader: decal passes.
use super::FAMILY;
use engine_core::prelude::*;

const PASS_POOL: u32 = 0x0126_f72c;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

// Typed from 00e80420
pub fn setup(e: &mut Engine, this: Ptr, growth: u32) {
    let base = this.addr();
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0xcu32])
        .u32();
    if block != 0 {
        e.mem.set_u32(block + 4, growth);
        e.mem.set_u32(block + 8, 0);
        if growth != 0 {
            let passes = engine_core::typed_call!(
                crate::render::FAMILY,
                0x00e8_0390,
                crate::render::unplaced_b_g5::pass_element_array_new(e, crate::word_as(growth))
            );
            e.mem.set_u32(block, passes);
        } else {
            e.mem.set_u32(block, 0);
        }
    }
    let mut index = 0u32;
    let mut offset = 0u32;
    while index < growth {
        let pass = if index < e.mem.u32(block.wrapping_add(4)) {
            e.mem.u32(block).wrapping_add(offset)
        } else {
            0
        };
        let capacity = e.mem.u32(base + 4);
        if e.mem.u32(base + 8) == capacity {
            let size = if capacity != 0 {
                capacity.wrapping_add(capacity)
            } else {
                1
            };
            typed_call!(
                crate::misc_arrays::FAMILY,
                0x00a3_11e0,
                crate::misc_arrays::arrays::resize_word_set(
                    e,
                    crate::word_as(base),
                    crate::word_as(size)
                )
            );
        }
        let used = e.mem.u32(base + 8);
        let elements = e.mem.u32(base);
        e.mem
            .set_u32(elements.wrapping_add(used.wrapping_mul(4)), pass);
        e.mem.set_u32(base + 8, used.wrapping_add(1));
        index += 1;
        offset = offset.wrapping_add(0x68);
    }
    let chain = e.mem.u32(base + 0xc);
    e.mem.set_u32(block.wrapping_add(8), chain);
    e.mem.set_u32(base + 0xc, block);
}

// Typed from 00e804d0
pub fn new_pass(e: &mut Engine, slot: Ptr) {
    let pool = e.global::<u32>(PASS_POOL);
    if e.mem.u32(pool + 8) == 0 {
        let growth = e.mem.u32(pool + 0x10);
        typed_call!(
            FAMILY,
            0x00e8_0420,
            crate::shader::decal_passes::setup(e, crate::word_as(pool), crate::word_as(growth))
        );
        let growth = e.mem.u32(pool + 0x10);
        e.mem.set_u32(pool + 0x10, growth.wrapping_add(growth));
    }
    let elements = e.mem.u32(pool);
    let pass = e.mem.u32(elements);
    let count = e.mem.u32(pool + 8).wrapping_sub(1);
    e.mem.set_u32(pool + 8, count);
    let last = e.mem.u32(elements.wrapping_add(count.wrapping_mul(4)));
    e.mem.set_u32(elements, last);
    if pass != 0 {
        let held = e.mem.u32(pass + 0x64).wrapping_add(1);
        e.mem.set_u32(pass + 0x64, held);
    }
    if e.mem.u8(pass.wrapping_add(0x61)) == 0 {
        e.mem.set_u8(pass.wrapping_add(0x61), 1);
    }
    let block = typed_call!(
        FAMILY,
        0x00e7_f5d0,
        crate::shader::d3d_render_state_group::render_state_group_get_free(e)
    );
    let old_block = e.mem.u32(pass.wrapping_add(0x30));
    if old_block != block {
        typed_call!(
            FAMILY,
            0x00e7_f6b0,
            crate::shader::d3d_render_state_group::render_state_group_release(
                e,
                crate::word_as(old_block)
            )
        );
    }
    e.mem.set_u32(pass.wrapping_add(0x30), block);
    let old = e.mem.u32(slot.addr());
    if old != pass {
        if old != 0 {
            let left = e.mem.u32(old + 0x64).wrapping_sub(1);
            e.mem.set_u32(old + 0x64, left);
            if left == 0 {
                typed_call!(
                    FAMILY,
                    0x00e8_0190,
                    crate::shader::d3d_pass::delete_or_recycle(e, crate::word_as(old))
                );
            }
        }
        e.mem.set_u32(slot.addr(), pass);
        let held = e.mem.u32(pass.wrapping_add(0x64)).wrapping_add(1);
        e.mem.set_u32(pass.wrapping_add(0x64), held);
    }
    let left = e.mem.u32(pass.wrapping_add(0x64)).wrapping_sub(1);
    e.mem.set_u32(pass.wrapping_add(0x64), left);
    if left == 0 {
        typed_call!(
            FAMILY,
            0x00e8_0190,
            crate::shader::d3d_pass::delete_or_recycle(e, crate::word_as(pass))
        );
    }
}
