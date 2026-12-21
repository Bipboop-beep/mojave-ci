//! BSShader: tile clone.
use super::FAMILY;
use engine_core::prelude::*;

const DEPTH_FACTOR: u32 = 0x010b_9e30;

const DISTANCE_SCALE: u32 = 0x0103_a480;

const END_DISTANCE: u32 = 0x0103_17c4;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const TILE_SHADER_PROPERTY_VTABLE: u32 = 0x010b_9d28;

const TILE_SHADER_PROPERTY_RTTI: u32 = 0x0120_07d8;

const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;

const TEXTURE_RTTI: u32 = 0x011f_444c;

const TEXTURE_SLOT_9C: u32 = 0x9c;

const TEXT_TINT_R: u32 = 0x010b_9e1c;

const TEXT_TINT_G: u32 = 0x010b_9e0c;

const TEXT_TINT_B: u32 = 0x010b_9dfc;

const TEXT_ALPHA: u32 = 0x010b_9df4;

const TEXT_TEXTURE: u32 = 0x010b_9dec;

// Typed from 00bb7d70
pub fn destroy(e: &mut Engine, this: Ptr) {
    let at = |off: u32| this.addr().wrapping_add(off);
    e.mem.set_u32(this.addr(), TILE_SHADER_PROPERTY_VTABLE);
    let texture = e.mem.u32(at(0x60));
    if texture != 0 {
        super::bs_shader::release_reference(e, texture);
        e.mem.set_u32(at(0x60), 0);
    }
    let text = e.mem.u32(at(0x94));
    if text != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, text]);
    }
    e.mem.set_u32(at(0x94), 0);
    e.mem.set_u16(at(0x9a), 0);
    e.mem.set_u16(at(0x98), 0);
    let alpha_map = e.mem.u32(at(0x64));
    if alpha_map != 0 {
        super::bs_shader::release_reference(e, alpha_map);
    }
    let texture = e.mem.u32(at(0x60));
    if texture != 0 {
        super::bs_shader::release_reference(e, texture);
    }
    typed_call!(
        FAMILY,
        0x00ba_a0e0,
        crate::shader::effects::property_destroy(e, crate::word_as(this))
    );
}

// Typed from 00bb7e70
pub fn clone_property(e: &mut Engine, this: Ptr, cloning: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xb0)
    );
    let clone = if block != 0 {
        typed_call!(FAMILY, 0x00bb_7c30, crate::shader::tile_property::construct(e, crate::word_as(block), crate::word_as(0u32)); words block, 0u32).addr()
    } else {
        0
    };
    typed_call!(
        FAMILY,
        0x00bb_7ac0,
        crate::shader::tile_property::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(cloning)
        )
    );
    clone
}

// Typed from 00bb7ef0
pub fn create(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xb0)
    );
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY, 0x00bb_7c30, crate::shader::tile_property::construct(e, crate::word_as(block), crate::word_as(0u32)); words block, 0u32).addr()
}

// Typed from 00bb7f90
pub fn viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    typed_call!(
        FAMILY,
        0x00ba_9890,
        crate::shader::base_property::viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let add = |e: &mut Engine, text: u32| {
            e.mem.set_u32(slot, text);
            let index = u32::from(e.mem.u16(strings + 0xa));
            if index >= u32::from(e.mem.u16(strings + 8)) {
                let grow = u32::from(e.mem.u16(strings + 0xe));
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0096_ad30,
                    crate::ai::run_0096ad00::fn_0096ad30(
                        e,
                        crate::word_as(strings),
                        crate::word_as(grow.wrapping_add(index))
                    )
                );
            }
            typed_call!(
                crate::process::FAMILY,
                0x0096_ae90,
                crate::process::array::set_element(
                    e,
                    crate::word_as(strings),
                    crate::word_as(index),
                    crate::word_as(slot)
                )
            );
        };
        let class_name = e.global::<u32>(TILE_SHADER_PROPERTY_RTTI);
        let text = typed_call!(
            crate::nimain::FAMILY,
            0x00a7_d330,
            crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name))
        )
        .addr();
        add(e, text);
        for (label, offset) in [
            (TEXT_TINT_R, 0x68u32),
            (TEXT_TINT_G, 0x6c),
            (TEXT_TINT_B, 0x70),
            (TEXT_ALPHA, 0x74),
        ] {
            let value = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(offset)));
            let text = typed_call!(
                crate::nimain::FAMILY,
                0x00a7_d550,
                crate::nimain::viewer_strings::f32_value(
                    e,
                    crate::word_as(label),
                    crate::word_as(value)
                )
            )
            .addr();
            add(e, text);
        }
        let texture = e.mem.u32(this.addr().wrapping_add(0x60));
        if texture == 0 {
            return;
        }
        let cast = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(e, crate::word_as(texture), crate::word_as(TEXTURE_RTTI))
        )
        .addr();
        if cast == 0 {
            return;
        }
        let name = e.vcall(cast, TEXTURE_SLOT_9C, &args![]).u32();
        let name = e.mem.u32(name);
        let text = typed_call!(
            crate::nimain::FAMILY,
            0x00a7_d5e0,
            crate::nimain::viewer_strings::str_value(
                e,
                crate::word_as(TEXT_TEXTURE),
                crate::word_as(name)
            )
        )
        .addr();
        add(e, text);
    });
}

// Typed from 00bb8140
pub fn scale_depth(e: &mut Engine, this: Ptr, value: f32) {
    let factor: f64 = e.global(DEPTH_FACTOR);
    let scale: f64 = e.global(DISTANCE_SCALE);
    let product = x87_mul(x87_load32(value.to_bits()), factor);
    let start = x87_mul(x87_sub(1.0, product), scale);
    e.mem
        .set_u32(this.addr().wrapping_add(0x2c), x87_store32(start));
    let end = x87_quiet_bits(e.global::<u32>(END_DISTANCE));
    e.mem.set_u32(this.addr().wrapping_add(0x30), end);
}
