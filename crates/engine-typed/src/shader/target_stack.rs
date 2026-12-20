//! BSShader: target stack.
use engine_core::prelude::*;

const RENDERED_CUBE_MAP_RTTI_012708E4: u32 = 0x0127_08e4;

const RENDERER_011F9508: u32 = 0x011f_9508;

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const TABLE_010AE500: u32 = 0x010a_e500;

const ELEMENT_DESTRUCTOR_0045CEC0: u32 = 0x0045_cec0;

const ELEMENT_DESTRUCTOR_00B66F20: u32 = 0x00b6_6f20;

const POINTER_STACK_COUNT_011FA020: u32 = 0x011f_a020;

const POINTER_STACK_011FA024: u32 = 0x011f_a024;

const WATER_SHADER_PROPERTY_CONSTRUCT: u32 = 0x00b6_abb0;

const WATER_COPY_MEMBERS_00B6A6C0: u32 = 0x00b6_a6c0;
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

fn inner_word(e: &Engine, holder: u32) -> u32 {
    let inner = e.mem.u32(holder.wrapping_add(0x10));
    if inner == 0 {
        0
    } else {
        e.mem.u32(inner + 0x10)
    }
}

fn new_water_property(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x150)
    );
    if block == 0 {
        return 0;
    }
    e.call(WATER_SHADER_PROPERTY_CONSTRUCT, &args![block]).u32()
}
// Typed from 00b6ade0
pub fn clone_water(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    let clone = new_water_property(e);
    e.call(WATER_COPY_MEMBERS_00B6A6C0, &args![this, clone, process]);
    clone
}

// Typed from 00b6ae60
pub fn create_water(e: &mut Engine) -> u32 {
    new_water_property(e)
}

// Typed from 00b6aed0
pub fn hold(e: &mut Engine, this: Ptr, object: u32) -> Ptr {
    e.mem.set_u32(this.addr(), object);
    if object != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
    }
    this
}

// Typed from 00b6aef0
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, TABLE_010AE500);
    for (start, count) in [(8u32, 6u32), (0x30, 4)] {
        for index in 0..count {
            let at = base.wrapping_add(start + 4 * index);
            let object = e.mem.u32(at);
            if object != 0 {
                super::bs_shader::release_reference(e, object);
                e.mem.set_u32(at, 0);
            }
        }
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base.wrapping_add(0x30)),
            4,
            crate::word_as(4u32),
            crate::word_as(ELEMENT_DESTRUCTOR_0045CEC0)
        )
    );
    for offset in [0x28u32, 0x24, 0x20] {
        let object = e.mem.u32(base.wrapping_add(offset));
        super::bs_shader::release_reference(e, object);
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base.wrapping_add(8)),
            4,
            crate::word_as(6u32),
            crate::word_as(ELEMENT_DESTRUCTOR_00B66F20)
        )
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3d0,
        crate::nimain::object::destruct(e, crate::word_as(base))
    );
}

// Typed from 00b6b050
pub fn push(e: &mut Engine, object: u32) {
    let count = e.mem.u32(POINTER_STACK_COUNT_011FA020);
    if count >= 10 {
        return;
    }
    let slot = POINTER_STACK_011FA024.wrapping_add(count.wrapping_mul(4));
    let held = e.mem.u32(slot);
    if held != object {
        super::bs_shader::release_reference(e, held);
        e.mem.set_u32(slot, object);
        if object != 0 {
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
        }
    }
    let count = e.mem.u32(POINTER_STACK_COUNT_011FA020).wrapping_add(1);
    e.mem.set_u32(POINTER_STACK_COUNT_011FA020, count);
}

// Typed from 00b6b0b0
pub fn pop(e: &mut Engine) {
    let count = e.mem.u32(POINTER_STACK_COUNT_011FA020);
    if count == 0 {
        return;
    }
    let count = count.wrapping_sub(1);
    let slot = POINTER_STACK_011FA024.wrapping_add(count.wrapping_mul(4));
    let object = e.mem.u32(slot);
    e.mem.set_u32(POINTER_STACK_COUNT_011FA020, count);
    if object != 0 {
        super::bs_shader::release_reference(e, object);
        e.mem.set_u32(slot, 0);
    }
}

// Typed from 00b6b100
pub fn top(e: &mut Engine) -> u32 {
    let count = e.mem.u32(POINTER_STACK_COUNT_011FA020);
    let (top, made_temporary, temporary) = if count != 0 {
        let at = POINTER_STACK_COUNT_011FA020.wrapping_add(count.wrapping_mul(4));
        (e.mem.u32(at), false, 0u32)
    } else {
        (0, true, 0u32)
    };
    if made_temporary && temporary != 0 {
        super::bs_shader::release_reference(e, temporary);
    }
    top
}

// Typed from 00b6b180
pub fn select_target(e: &mut Engine, texture: Ptr, target: Ptr) -> u32 {
    let texture = texture.addr();
    let target = target.addr();
    if texture != 0 {
        let mut rtti = e.vcall(texture, 8, &args![]).u32();
        while rtti != 0 {
            if rtti == RENDERED_CUBE_MAP_RTTI_012708E4 {
                let buffer = e.mem.u32(texture + 0x4c);
                if target != 0
                    && e.mem.u32(target + 8) >= e.mem.u32(buffer.wrapping_add(8))
                    && e.mem.u32(target + 0xc) >= e.mem.u32(buffer.wrapping_add(0xc))
                {
                    return target;
                }
                let renderer = e.global::<u32>(RENDERER_011F9508);
                return typed_call!(
                    crate::nimain::FAMILY,
                    0x00a9_ff00,
                    crate::nimain::depth_stencil_buffer::create_for_buffer(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(renderer)
                    )
                )
                .addr();
            }
            rtti = e.mem.u32(rtti + 4);
        }
    }
    if target != 0 {
        let width = e.mem.u32(target + 8);
        if width >= e.vcall(texture, 0x94, &args![]).u32() {
            let height = e.mem.u32(target + 0xc);
            if height >= e.vcall(texture, 0x98, &args![]).u32() {
                let kept = inner_word(e, target);
                let buffer = e.vcall(texture, 0xa4, &args![]).u32();
                if kept == inner_word(e, buffer) {
                    return target;
                }
            }
        }
    }
    let renderer = e.global::<u32>(RENDERER_011F9508);
    let buffer = e.vcall(texture, 0xa4, &args![]).u32();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_ff00,
        crate::nimain::depth_stencil_buffer::create_for_buffer(
            e,
            crate::word_as(buffer),
            crate::word_as(renderer)
        )
    )
    .addr()
}
