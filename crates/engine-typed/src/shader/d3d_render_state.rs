//! `NiD3DRenderState` base implementation (`run_00e87980`, `gamebryo-060`, 40 functions).

use super::d3d_shader_declaration::i32_to_bits;
use crate::nimain::helpers::{
    assign_ref_counted, ni_new, ni_sized_delete, release_ref, INTERLOCKED_DECREMENT,
    INTERLOCKED_INCREMENT,
};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    fistp_chop, x87_add, x87_div, x87_load32, x87_load64, x87_m32, x87_mul, x87_quiet_bits,
    x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_REF_OBJECT_VTABLE: u32 = 0x0101_dce4;
const OBJECT_COUNT_GLOBAL: u32 = 0x011f_4400;
const RENDER_STATE_BASE_VTABLE: u32 = 0x010e_f60c;
const RENDER_STATE_SIZE: u32 = 0x1100;
const ALPHA_PROPERTY_SIZE: u32 = 0x1c;
const ALPHA_PROPERTY_VTABLE: u32 = 0x0101_62dc;

const DEFAULT_COLOR_GLOBAL: u32 = 0x011f_4998;
const COLOUR_SCALE_255: u32 = 0x0101_e568;
const LEAST_FOG_DEPTH_GLOBAL: u32 = 0x0107_18c0;
const RENDER_STATE_PAIRS_GLOBAL: u32 = 0x011b_fce8;
const SAMPLER_PAIRS_GLOBAL: u32 = 0x011c_04f0;
const STAGE_PAIRS_GLOBAL: u32 = 0x011c_0538;
const SAMPLER_COUNT_GLOBAL: u32 = 0x011b_f558;
const STAGE_COUNT_GLOBAL: u32 = 0x011b_f560;
const STAGE_STATE_SLOTS_GLOBAL: u32 = 0x0126_f958;
const SAMPLER_STATE_SLOTS_GLOBAL: u32 = 0x0126_f92c;

const FIELD_DEVICE: u32 = 0x10f8;
const FIELD_RENDERER: u32 = 0x10fc;
const FIELD_MATERIAL_MGR: u32 = 0xf8;
const CACHE_UNSET_SENTINEL: u32 = 0x7fff_ffff;
const PAIR_END_SENTINEL: u32 = u32::MAX;

const SLOT_COM_ADD_REF: u32 = 4;
const SLOT_COM_RELEASE: u32 = 8;
const SLOT_SET_RENDER_STATE: u32 = 0x68;
const SLOT_SET_PIXEL_SHADER: u32 = 0x7c;
const SLOT_SET_SAMPLER_STATE_SELF: u32 = 0xcc;
const SLOT_DEVICE_SET_RENDER_STATE: u32 = 0xe4;
const SLOT_DEVICE_SET_TEXTURE: u32 = 0x104;
const SLOT_DEVICE_SET_TSS: u32 = 0x10c;
const SLOT_DEVICE_SET_SAMPLER_STATE: u32 = 0x114;
const SLOT_DEVICE_SET_PIXEL_SHADER: u32 = 0x1ac;

const STAGE_SLOT_LIMIT: u32 = 8;
const TEXTURE_STAGE_COUNT: u32 = 0x10;

fn channel_byte(value: f64) -> u32 {
    i32_to_bits(fistp_chop(value)) & 0xff
}

pub(super) fn pack_fog_color(e: &Engine, red_bits: u32, green_bits: u32, blue_bits: u32) -> u32 {
    let scale = x87_load64(e.mem.u64(COLOUR_SCALE_255));
    let red = x87_mul(x87_load32(red_bits), scale);
    let mut packed = (0xffff_ff00 | channel_byte(red)) << 8;
    let green = x87_mul(x87_load32(green_bits), scale);
    packed = (packed | channel_byte(green)) << 8;
    let blue = x87_mul(scale, x87_m32(blue_bits));
    packed | channel_byte(blue)
}

// Typed from 00e87980
pub fn apply_material(e: &mut Engine, this: Ptr, record: u32) {
    let base = this.addr();
    let member = Ptr::new(base.wrapping_add(FIELD_MATERIAL_MGR));
    typed_call!(
        super::FAMILY,
        0x00e9_40d0,
        super::d3d_vb_blocks::material_manager_set_record(e, member, record)
    );
    let device = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
    typed_call!(
        super::FAMILY,
        0x00e9_4050,
        super::d3d_vb_blocks::material_manager_apply(e, member, device)
    );
}

// Typed from 00e87a40
pub fn purge_material(e: &mut Engine, this: Ptr, record: u32) {
    let member = Ptr::new(this.addr().wrapping_add(FIELD_MATERIAL_MGR));
    typed_call!(
        super::FAMILY,
        0x00e9_4070,
        super::d3d_vb_blocks::material_manager_purge_record(e, member, record)
    );
}

// Typed from 00e87a50
pub fn reset_shader_cache(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(0x10e0), 0);
    e.mem.set_u32(base.wrapping_add(0x10e4), 1);
    e.mem.set_u32(base.wrapping_add(0x10e8), 0);
    e.mem.set_u32(base.wrapping_add(0x10ec), 1);
}

// Typed from 00e87a70
pub fn save_shader_state(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let vertex = e.mem.u32(base.wrapping_add(0x10e0));
    let pixel = e.mem.u32(base.wrapping_add(0x10e8));
    e.mem.set_u32(base.wrapping_add(0x10e4), vertex);
    e.mem.set_u32(base.wrapping_add(0x10ec), pixel);
}

// Typed from 00e87a90
pub fn restore_shader_state(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.vcall(base, 0x84, &args![]);
    e.vcall(base, 0x94, &args![]);
}

// Typed from 00e87ab0
pub fn init_render_state(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for slot in [0x58u32, 0x70, 0xbc, 0xd8] {
        e.vcall(base, slot, &args![]);
    }
    typed_call!(
        super::FAMILY,
        0x00e9_4130,
        super::d3d_vb_blocks::material_manager_set_default(
            e,
            Ptr::new(base.wrapping_add(FIELD_MATERIAL_MGR))
        )
    );
}

// Typed from 00e87af0
pub fn set_renderer(e: &mut Engine, this: Ptr, renderer: u32) {
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(FIELD_RENDERER), renderer);
    if renderer != 0 {
        let object = e.mem.u32(renderer.wrapping_add(0x288));
        let held = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
        if held != 0 {
            e.vcall(held, SLOT_COM_RELEASE, &args![]);
        }
        e.mem.set_u32(base.wrapping_add(FIELD_DEVICE), object);
        if object != 0 {
            e.vcall(object, SLOT_COM_ADD_REF, &args![]);
        }
        return;
    }
    let held = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
    if held != 0 {
        e.vcall(held, SLOT_COM_RELEASE, &args![]);
    }
    e.mem.set_u32(base.wrapping_add(FIELD_DEVICE), 0);
}

// Typed from 00e87b60
pub fn set_alpha(e: &mut Engine, this: Ptr, property: u32) {
    let base = this.addr();
    let flags_at = property.wrapping_add(0x18);
    if e.mem.u8(flags_at) & 1 != 0 {
        e.vcall(
            base,
            SLOT_SET_RENDER_STATE,
            &args![0x1bu32, 1u32, 0u32, 0u32],
        );
        let source = u32::from(e.mem.u16(flags_at) >> 1) & 0xf;
        let value = e.mem.u32(base.wrapping_add(0x20 + 4 * source));
        e.vcall(
            base,
            SLOT_SET_RENDER_STATE,
            &args![0x13u32, value, 0u32, 0u32],
        );
        let destination = u32::from(e.mem.u16(flags_at) >> 5) & 0xf;
        let value = e.mem.u32(base.wrapping_add(0x20 + 4 * destination));
        e.vcall(
            base,
            SLOT_SET_RENDER_STATE,
            &args![0x14u32, value, 0u32, 0u32],
        );
    } else {
        e.vcall(
            base,
            SLOT_SET_RENDER_STATE,
            &args![0x1bu32, 0u32, 0u32, 0u32],
        );
    }
    if (e.mem.u16(flags_at) >> 9) & 1 != 0 {
        e.vcall(
            base,
            SLOT_SET_RENDER_STATE,
            &args![0xfu32, 1u32, 0u32, 0u32],
        );
        let test = u32::from(e.mem.u16(flags_at) >> 10) & 7;
        let value = e.mem.u32(base.wrapping_add(0x4c + 4 * test));
        e.vcall(
            base,
            SLOT_SET_RENDER_STATE,
            &args![0x19u32, value, 0u32, 0u32],
        );
        let reference = u32::from(e.mem.u8(property.wrapping_add(0x1a)));
        e.vcall(
            base,
            SLOT_SET_RENDER_STATE,
            &args![0x18u32, reference, 0u32, 0u32],
        );
    } else {
        e.vcall(
            base,
            SLOT_SET_RENDER_STATE,
            &args![0xfu32, 0u32, 0u32, 0u32],
        );
    }
}

// Typed from 00e87c30
pub fn set_dither(e: &mut Engine, this: Ptr, property: u32) {
    let value = u32::from(e.mem.u8(property.wrapping_add(0x18))) & 1;
    e.vcall(
        this.addr(),
        SLOT_SET_RENDER_STATE,
        &args![0x1au32, value, 0u32, 0u32],
    );
}

// Typed from 00e87c50
pub fn set_fog(e: &mut Engine, this: Ptr, property: u32) {
    let base = this.addr();
    if e.mem.u8(property.wrapping_add(0x18)) & 1 == 0 {
        e.vcall(
            base,
            SLOT_SET_RENDER_STATE,
            &args![0x1cu32, 0u32, 0u32, 0u32],
        );
        return;
    }
    e.vcall(
        base,
        SLOT_SET_RENDER_STATE,
        &args![0x1cu32, 1u32, 0u32, 0u32],
    );
    let field = |e: &Engine, offset: u32| e.mem.u32(base.wrapping_add(offset));
    let product = x87_mul(
        x87_load32(field(e, 0x80)),
        x87_m32(e.mem.u32(property.wrapping_add(0x1c))),
    );
    let product = x87_load32(x87_store32(product));
    let start = x87_store32(x87_sub(x87_load32(field(e, 0x7c)), product));
    let scaled = x87_mul(x87_load32(field(e, 0x84)), product);
    let end = x87_store32(x87_add(scaled, x87_m32(field(e, 0x7c))));
    let density = x87_store32(x87_div(1.0, product));
    e.vcall(
        base,
        SLOT_SET_RENDER_STATE,
        &args![0x26u32, density, 0u32, 0u32],
    );
    let start = x87_quiet_bits(start);
    e.vcall(
        base,
        SLOT_SET_RENDER_STATE,
        &args![0x24u32, start, 0u32, 0u32],
    );
    let end = x87_quiet_bits(end);
    e.vcall(
        base,
        SLOT_SET_RENDER_STATE,
        &args![0x25u32, end, 0u32, 0u32],
    );
    let mode = (e.mem.u16(property.wrapping_add(0x18)) >> 1) & 3;
    let (state, value) = match mode {
        0 => {
            if e.mem.u8(base.wrapping_add(8)) & 1 != 0 {
                e.vcall(
                    base,
                    SLOT_SET_RENDER_STATE,
                    &args![0x23u32, 3u32, 0u32, 0u32],
                );
                e.vcall(
                    base,
                    SLOT_SET_RENDER_STATE,
                    &args![0x8cu32, 0u32, 0u32, 0u32],
                );
            }
            (0x30u32, 0u32)
        }
        1 => {
            if e.mem.u8(base.wrapping_add(8)) & 1 != 0 {
                e.vcall(
                    base,
                    SLOT_SET_RENDER_STATE,
                    &args![0x23u32, 0u32, 0u32, 0u32],
                );
                e.vcall(
                    base,
                    SLOT_SET_RENDER_STATE,
                    &args![0x8cu32, 3u32, 0u32, 0u32],
                );
            }
            (0x30, 1)
        }
        _ => (0x1c, 0),
    };
    e.vcall(
        base,
        SLOT_SET_RENDER_STATE,
        &args![state, value, 0u32, 0u32],
    );
    let differs = [(0x20u32, 0x8cu32), (0x24, 0x90), (0x28, 0x94)]
        .iter()
        .any(|&(new, cached)| {
            x87_load32(field(e, cached)) != x87_load32(e.mem.u32(property.wrapping_add(new)))
        });
    if differs {
        let packed = pack_fog_color(
            e,
            e.mem.u32(property.wrapping_add(0x20)),
            e.mem.u32(property.wrapping_add(0x24)),
            e.mem.u32(property.wrapping_add(0x28)),
        );
        e.mem.set_u32(base.wrapping_add(0x98), packed);
        for (new, cached) in [(0x20u32, 0x8cu32), (0x24, 0x90), (0x28, 0x94)] {
            let word = e.mem.u32(property.wrapping_add(new));
            e.mem.set_u32(base.wrapping_add(cached), word);
        }
    }
    let packed = field(e, 0x98);
    e.vcall(
        base,
        SLOT_SET_RENDER_STATE,
        &args![0x22u32, packed, 0u32, 0u32],
    );
}

// Typed from 00e87ea0
pub fn set_shade(e: &mut Engine, this: Ptr, property: u32) {
    let value = u32::from(e.mem.u8(property.wrapping_add(0x18)) & 1 != 0) + 1;
    e.vcall(
        this.addr(),
        SLOT_SET_RENDER_STATE,
        &args![9u32, value, 0u32, 0u32],
    );
}

// Typed from 00e87ed0
pub fn set_specular(e: &mut Engine, this: Ptr, property: u32) {
    let value = u32::from(e.mem.u8(property.wrapping_add(0x18))) & 1;
    e.vcall(
        this.addr(),
        SLOT_SET_RENDER_STATE,
        &args![0x1du32, value, 0u32, 0u32],
    );
}

// Typed from 00e87ef0
pub fn set_stencil(e: &mut Engine, this: Ptr, property: u32) {
    let base = this.addr();
    let flags_at = property.wrapping_add(0x18);
    let flags = |e: &Engine| u32::from(e.mem.u16(flags_at));
    let word = |e: &Engine, offset: u32| e.mem.u32(base.wrapping_add(offset));
    if e.mem.u8(flags_at) & 1 != 0 {
        e.vcall(
            base,
            SLOT_SET_RENDER_STATE,
            &args![0x34u32, 1u32, 0u32, 0u32],
        );
        let value = word(e, 0x9c + 4 * (flags(e) >> 12));
        e.vcall(
            base,
            SLOT_SET_RENDER_STATE,
            &args![0x38u32, value, 0u32, 0u32],
        );
        let value = e.mem.u32(property.wrapping_add(0x1c));
        e.vcall(
            base,
            SLOT_SET_RENDER_STATE,
            &args![0x39u32, value, 0u32, 0u32],
        );
        let value = e.mem.u32(property.wrapping_add(0x20));
        e.vcall(
            base,
            SLOT_SET_RENDER_STATE,
            &args![0x3au32, value, 0u32, 0u32],
        );
        for (state, shift) in [(0x35u32, 1u32), (0x36, 4), (0x37, 7)] {
            let value = word(e, 0xbc + 4 * ((flags(e) >> shift) & 7));
            e.vcall(
                base,
                SLOT_SET_RENDER_STATE,
                &args![state, value, 0u32, 0u32],
            );
        }
        e.vcall(
            base,
            SLOT_SET_RENDER_STATE,
            &args![0x3bu32, 0xffu32, 0u32, 0u32],
        );
    }
    let row = word(e, 0xf4).wrapping_add(((flags(e) >> 10) & 3) * 2);
    let value = word(e, 0xd4u32.wrapping_add(row.wrapping_mul(4)));
    e.vcall(
        base,
        SLOT_SET_RENDER_STATE,
        &args![0x16u32, value, 0u32, 0u32],
    );
}

// Typed from 00e88000
pub fn init_default_render_states(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut pair = RENDER_STATE_PAIRS_GLOBAL;
    let mut state = e.mem.u32(pair);
    if state == PAIR_END_SENTINEL {
        return;
    }
    loop {
        let value = e.mem.u32(pair.wrapping_add(4));
        e.mem.set_u32(
            base.wrapping_add(0x124).wrapping_add(state.wrapping_mul(8)),
            value,
        );
        let state_again = e.mem.u32(pair);
        let value = e.mem.u32(pair.wrapping_add(4));
        e.mem.set_u32(
            base.wrapping_add(0x120)
                .wrapping_add(state_again.wrapping_mul(8)),
            value,
        );
        let value = e.mem.u32(pair.wrapping_add(4));
        let device = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
        let state_now = e.mem.u32(pair);
        e.vcall(
            device,
            SLOT_DEVICE_SET_RENDER_STATE,
            &args![state_now, value],
        );
        state = e.mem.u32(pair.wrapping_add(8));
        pair = pair.wrapping_add(8);
        if state == PAIR_END_SENTINEL {
            break;
        }
    }
}

// Typed from 00e88060
pub fn init_default_stage_and_sampler_states(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut sampler = 0u32;
    while sampler < e.mem.u32(SAMPLER_COUNT_GLOBAL) {
        let mut pair = SAMPLER_PAIRS_GLOBAL;
        let mut state = e.mem.u32(pair);
        if state != PAIR_END_SENTINEL {
            loop {
                if state == 0xb {
                    e.mem.set_u32(pair.wrapping_add(4), sampler);
                } else if (state == 1 || state == 4) && sampler != 0 {
                    e.mem.set_u32(pair.wrapping_add(4), 1);
                }
                let slot = u32::from(
                    e.mem
                        .u16(STAGE_STATE_SLOTS_GLOBAL.wrapping_add(state.wrapping_mul(2))),
                );
                let index = slot.wrapping_add(sampler.wrapping_mul(8));
                let value = e.mem.u32(pair.wrapping_add(4));
                e.mem.set_u32(
                    base.wrapping_add(0xa24).wrapping_add(index.wrapping_mul(8)),
                    value,
                );
                let value = e.mem.u32(pair.wrapping_add(4));
                let device = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
                e.vcall(device, SLOT_DEVICE_SET_TSS, &args![sampler, state, value]);
                state = e.mem.u32(pair.wrapping_add(8));
                pair = pair.wrapping_add(8);
                if state == PAIR_END_SENTINEL {
                    break;
                }
            }
        }
        sampler = sampler.wrapping_add(1);
    }
    let mut stage = 0u32;
    let mut offset = 0u32;
    while stage < e.mem.u32(STAGE_COUNT_GLOBAL) {
        let mut pair = STAGE_PAIRS_GLOBAL;
        let mut state = e.mem.u32(pair);
        if state != PAIR_END_SENTINEL {
            loop {
                let slot = u32::from(
                    e.mem
                        .u16(SAMPLER_STATE_SLOTS_GLOBAL.wrapping_add(state.wrapping_mul(2))),
                );
                let value = e.mem.u32(pair.wrapping_add(4));
                e.mem.set_u32(
                    base.wrapping_add(0xe24)
                        .wrapping_add(slot.wrapping_add(offset).wrapping_mul(8)),
                    value,
                );
                let value = e.mem.u32(pair.wrapping_add(4));
                e.vcall(
                    base,
                    SLOT_SET_SAMPLER_STATE_SELF,
                    &args![stage, state, value, 0u32],
                );
                let value = e.mem.u32(pair.wrapping_add(4));
                let device = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
                e.vcall(
                    device,
                    SLOT_DEVICE_SET_SAMPLER_STATE,
                    &args![stage, state, value],
                );
                state = e.mem.u32(pair.wrapping_add(8));
                pair = pair.wrapping_add(8);
                if state == PAIR_END_SENTINEL {
                    break;
                }
            }
        }
        offset = offset.wrapping_add(5);
        stage = stage.wrapping_add(1);
    }
}

// Typed from 00e881a0
pub fn construct(e: &mut Engine, this: Ptr, renderer: u32) -> Ptr {
    let base = this.addr();
    let set = |e: &mut Engine, offset: u32, value: u32| e.mem.set_u32(base + offset, value);
    let zero = x87_store32(0.0);
    let one = x87_store32(1.0);
    set(e, 0, NI_REF_OBJECT_VTABLE);
    set(e, 4, 0);
    e.call(INTERLOCKED_INCREMENT, &args![OBJECT_COUNT_GLOBAL]);
    set(e, 0, RENDER_STATE_BASE_VTABLE);
    set(e, 0x74, 0);
    for offset in [0x8cu32, 0x90, 0x94] {
        set(e, offset, zero);
    }
    let _: u32 = typed_call!(
        crate::render::FAMILY,
        0x00e6_8810,
        crate::render::stage::this_word(e, base + FIELD_MATERIAL_MGR)
    );
    for (start, count) in [(0x120u32, 0x100u32), (0xa20, 0x80), (0xe20, 0x50)] {
        for pair in 0..count {
            set(e, start + 8 * pair, CACHE_UNSET_SENTINEL);
        }
    }
    set(e, 0x10f0, 0);
    set(e, 0x10f8, 0);
    set(e, 0x10fc, 0);
    typed_call!(super::FAMILY, 0x00e8_7af0, set_renderer(e, this, renderer));
    set(e, 0xc, 0);
    set(e, 0x10, 1);
    set(e, 0x14, 1);
    set(e, 0x18, 2);
    set(e, 0x1c, 3);
    set(e, 0x6c, 0);
    set(e, 0x70, 0);
    let block = ni_new(e, ALPHA_PROPERTY_SIZE);
    let object = if block != 0 {
        let _: Ptr<crate::nimain::layout::NiObjectNET> = typed_call!(
            crate::nimain::FAMILY,
            0x00a5_c200,
            crate::nimain::object_net::construct(e, Ptr::new(block))
        );
        e.mem.set_u32(block, ALPHA_PROPERTY_VTABLE);
        e.mem.set_u16(block + 0x18, 0xec);
        e.mem.set_u8(block + 0x1a, 0);
        block
    } else {
        0
    };
    assign_ref_counted(e, base + 0x74, object);
    for offset in [0x78u32, 0x7c, 0x80, 0x84] {
        set(e, offset, zero);
    }
    for (offset, value) in [
        (0x2cu32, 4u32),
        (0x58, 4),
        (0xa8, 4),
        (0xc8, 4),
        (0x38, 5),
        (0x5c, 5),
        (0xac, 5),
        (0xcc, 5),
        (0x20, 2),
        (0x24, 1),
        (0x28, 3),
        (0x30, 9),
        (0x34, 0xa),
        (0x3c, 6),
        (0x40, 7),
        (0x44, 8),
        (0x48, 0xb),
        (0x4c, 8),
        (0x50, 2),
        (0x54, 3),
        (0x60, 6),
        (0x64, 7),
        (0x68, 1),
        (0xb8, 8),
        (0xa0, 2),
        (0xa4, 3),
        (0xb0, 6),
        (0xb4, 7),
        (0x9c, 1),
        (0xbc, 1),
        (0xc0, 2),
        (0xc4, 3),
        (0xd0, 6),
        (0xd4, 2),
        (0xdc, 2),
        (0xe4, 3),
        (0xec, 1),
        (0xd8, 3),
        (0xe0, 3),
        (0xe8, 2),
        (0xf0, 1),
        (0xf4, 0),
    ] {
        set(e, offset, value);
    }
    set(e, 0x88, one);
    for word in 0..3 {
        let value = e.mem.u32(DEFAULT_COLOR_GLOBAL + 4 * word);
        set(e, 0x8c + 4 * word, value);
    }
    let packed = pack_fog_color(
        e,
        e.mem.u32(base + 0x8c),
        e.mem.u32(base + 0x90),
        e.mem.u32(base + 0x94),
    );
    set(e, 8, 0);
    for (offset, value) in [
        (0x100u32, 8u32),
        (0x104, 2),
        (0x108, 3),
        (0x10c, 4),
        (0x110, 5),
        (0x114, 6),
        (0x118, 7),
        (0x11c, 1),
    ] {
        set(e, offset, value);
    }
    set(e, 0x98, packed);
    e.mem.set_u8(base + 0x10f4, 0);
    e.mem.set_u8(base + 0x10f5, 0);
    let _: u32 = typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, STAGE_STATE_SLOTS_GLOBAL, 0xffffu32, 0x42u32)
    );
    let half = |e: &mut Engine, at: u32, value: u16| e.mem.set_u16(at, value);
    for (at, value) in [
        (0x0126_f95au32, 0u16),
        (0x0126_f95e, 2),
        (0x0126_f95c, 1),
        (0x0126_f964, 5),
        (0x0126_f960, 3),
        (0x0126_f962, 4),
        (0x0126_f948, 1),
        (0x0126_f966, 6),
        (0x0126_f988, 7),
        (0x0126_f94e, 4),
        (0x0126_f94a, 2),
        (0x0126_f94c, 3),
        (0x0126_f954, 7),
        (0x0126_f950, 5),
        (0x0126_f952, 6),
    ] {
        half(e, at, value);
    }
    for at in [0x0126_f92cu32, 0x0126_f938, 0x0126_f930, 0x0126_f934] {
        e.mem.set_u32(at, u32::MAX);
    }
    half(e, 0x0126_f956, 0x18);
    for at in [0x0126_f93cu32, 0x0126_f940, 0x0126_f944] {
        e.mem.set_u32(at, u32::MAX);
    }
    for (at, value) in [
        (0x0126_f92eu32, 0u16),
        (0x0126_f930, 1),
        (0x0126_f936, 2),
        (0x0126_f938, 3),
        (0x0126_f93a, 4),
    ] {
        half(e, at, value);
    }
    for (at, value) in [
        (0x0126_f918u32, 1u32),
        (0x0126_f91c, 2),
        (0x0126_f920, 5),
        (0x0126_f924, 6),
        (0x0126_f928, 7),
    ] {
        e.mem.set_u32(at, value);
    }
    this
}

// Typed from 00e88670
pub fn set_scissor_test(e: &mut Engine, this: Ptr, value: u32, last: u32) {
    e.vcall(
        this.addr(),
        SLOT_SET_RENDER_STATE,
        &args![0xc3u32, value, 0u32, last],
    );
}

// Typed from 00e886b0
pub fn get_max_fog_factor(e: &mut Engine, this: Ptr) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(0x88))))
}

// Typed from 00e886c0
pub fn get_fog_scale(e: &mut Engine, this: Ptr) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(0x84))))
}

// Typed from 00e886d0
pub fn set_max_fog_factor(e: &mut Engine, this: Ptr, value: f32) {
    let base = this.addr();
    let mut current = x87_load32(value.to_bits());
    if current <= 0.0 {
        current = x87_load32(x87_quiet_bits(e.mem.u32(LEAST_FOG_DEPTH_GLOBAL)));
    }
    e.mem.set_u32(base.wrapping_add(0x88), x87_store32(current));
    let inverse = x87_div(1.0, current);
    let result = x87_sub(inverse, 1.0);
    e.mem.set_u32(base.wrapping_add(0x84), x87_store32(result));
}

// Typed from 00e88710
pub fn get_camera_near_and_far(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    let base = this.addr();
    let near = x87_quiet_bits(e.mem.u32(base.wrapping_add(0x78)));
    e.mem.set_u32(first.addr(), near);
    let far = x87_quiet_bits(e.mem.u32(base.wrapping_add(0x7c)));
    e.mem.set_u32(second.addr(), far);
}

// Typed from 00e88760
pub fn set_left_handed(e: &mut Engine, this: Ptr, value: u8) {
    e.mem
        .set_u32(this.addr().wrapping_add(0xf4), u32::from(value != 0));
}

// Typed from 00e887d0
pub fn set_alpha_blend_factors(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
    let base = this.addr();
    for (state, cached, value) in [(0x13u32, 0x1b8u32, first), (0x14, 0x1c0, second)] {
        if e.mem.u32(base.wrapping_add(cached)) != value {
            let device = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
            e.vcall(device, SLOT_DEVICE_SET_RENDER_STATE, &args![state, value]);
        }
        e.mem.set_u32(base.wrapping_add(cached), value);
    }
}

// Typed from 00e88830
pub fn set_alpha_blend_enable(
    e: &mut Engine,
    this: Ptr,
    value: u32,
    _unused_1: u32,
    _unused_2: u32,
) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x1f8)) != value {
        let device = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
        e.vcall(device, SLOT_DEVICE_SET_RENDER_STATE, &args![0x1bu32, value]);
    }
    e.mem.set_u32(base.wrapping_add(0x1f8), value);
}

// Typed from 00e88860
pub fn get_render_state(e: &mut Engine, this: Ptr, state: u32) -> u32 {
    e.mem.u32(
        this.addr()
            .wrapping_add(0x120)
            .wrapping_add(state.wrapping_mul(8)),
    )
}

// Typed from 00e888b0
pub fn get_pixel_shader(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x10e8))
}

// Typed from 00e888c0
pub fn restore_pixel_shader(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let kept = e.mem.u32(base.wrapping_add(0x10ec));
    e.vcall(base, SLOT_SET_PIXEL_SHADER, &args![kept, 0u32]);
}

// Typed from 00e888e0
pub fn clear_pixel_shader(e: &mut Engine, this: Ptr, shader: u32) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x10e8)) == shader {
        let device = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
        e.mem.set_u32(base.wrapping_add(0x10e8), 0);
        e.vcall(device, SLOT_DEVICE_SET_PIXEL_SHADER, &args![0u32]);
    }
    if e.mem.u32(base.wrapping_add(0x10ec)) == shader {
        e.mem.set_u32(base.wrapping_add(0x10ec), 0);
    }
}

// Typed from 00e88980
pub fn get_texture_stage_state(e: &mut Engine, this: Ptr, stage: u32, state: u32) -> u32 {
    let slot = u32::from(
        e.mem
            .u16(STAGE_STATE_SLOTS_GLOBAL.wrapping_add(state.wrapping_mul(2))),
    );
    if slot >= STAGE_SLOT_LIMIT {
        return 0;
    }
    let index = slot.wrapping_add(stage.wrapping_mul(STAGE_SLOT_LIMIT));
    e.mem.u32(
        this.addr()
            .wrapping_add(0xa20)
            .wrapping_add(index.wrapping_mul(8)),
    )
}

// Typed from 00e889b0
pub fn clear_texture_cache(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for stage in 0..TEXTURE_STAGE_COUNT {
        e.mem.set_u32(base.wrapping_add(0x10a0 + 4 * stage), 0);
    }
}

// Typed from 00e88a50
pub fn get_texture(e: &mut Engine, this: Ptr, stage: u32) -> u32 {
    e.mem.u32(
        this.addr()
            .wrapping_add(0x10a0)
            .wrapping_add(stage.wrapping_mul(4)),
    )
}

// Typed from 00e88a60
pub fn clear_texture(e: &mut Engine, this: Ptr, texture: u32) {
    if texture == 0 {
        return;
    }
    let base = this.addr();
    for stage in 0..TEXTURE_STAGE_COUNT {
        let slot = base.wrapping_add(0x10a0 + 4 * stage);
        if e.mem.u32(slot) == texture {
            e.mem.set_u32(slot, 0);
            let device = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
            e.vcall(device, SLOT_DEVICE_SET_TEXTURE, &args![stage, 0u32]);
        }
    }
}

// Typed from 00e88ab0
pub fn set_force_normalize_normals(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x10f4), value);
}

// Typed from 00e88ac0
pub fn get_force_normalize_normals(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x10f4))
}

// Typed from 00e88ae0
pub fn get_internal_normalize_normals(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x10f5))
}

// Typed from 00e88af0
pub fn apply_default_alpha(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let object = e.mem.u32(base.wrapping_add(0x74));
    e.vcall(base, 0xc, &args![object]);
}

// Typed from 00e88b00
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, RENDER_STATE_BASE_VTABLE);
    let held = e.mem.u32(base.wrapping_add(0x74));
    if held != 0 {
        release_ref(e, held);
        e.mem.set_u32(base.wrapping_add(0x74), 0);
    }
    let device = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
    e.mem.set_u32(base.wrapping_add(FIELD_RENDERER), 0);
    if device != 0 {
        e.vcall(device, SLOT_COM_RELEASE, &args![]);
    }
    e.mem.set_u32(base.wrapping_add(FIELD_DEVICE), 0);
    let object = e.mem.u32(base.wrapping_add(0x10f0));
    release_ref(e, object);
    typed_call!(
        super::FAMILY,
        0x00e9_40a0,
        super::d3d_vb_blocks::material_manager_purge_default(
            e,
            Ptr::new(base.wrapping_add(FIELD_MATERIAL_MGR))
        )
    );
    let held = e.mem.u32(base.wrapping_add(0x74));
    release_ref(e, held);
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![OBJECT_COUNT_GLOBAL]);
}

// Typed from 00e88bb0
pub fn update_render_state(e: &mut Engine, this: Ptr, record: u32) {
    let base = this.addr();
    for (slot, offset) in [(0x1cu32, 0xcu32), (0xc, 0), (0x24, 0x10), (0x18, 8)] {
        let word = e.mem.u32(record.wrapping_add(offset));
        e.vcall(base, slot, &args![word]);
    }
}

// Typed from 00e88bf0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00e8_8b00, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), RENDER_STATE_SIZE);
    }
    this
}

// Typed from 00e88c20
pub fn set_flag_byte_18(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x18), value);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e8_7980, apply_material(Ptr, u32)),
        entry!(0x00e8_7a40, purge_material(Ptr, u32)),
        entry!(0x00e8_7a50, reset_shader_cache(Ptr)),
        entry!(0x00e8_7a70, save_shader_state(Ptr)),
        entry!(0x00e8_7a90, restore_shader_state(Ptr)),
        entry!(0x00e8_7ab0, init_render_state(Ptr)),
        entry!(0x00e8_7af0, set_renderer(Ptr, u32)),
        entry!(0x00e8_7b60, set_alpha(Ptr, u32)),
        entry!(0x00e8_7c30, set_dither(Ptr, u32)),
        entry!(0x00e8_7c50, set_fog(Ptr, u32)),
        entry!(0x00e8_7ea0, set_shade(Ptr, u32)),
        entry!(0x00e8_7ed0, set_specular(Ptr, u32)),
        entry!(0x00e8_7ef0, set_stencil(Ptr, u32)),
        entry!(0x00e8_8000, init_default_render_states(Ptr)),
        entry!(0x00e8_8060, init_default_stage_and_sampler_states(Ptr)),
        entry!(0x00e8_81a0, construct(Ptr, u32) -> Ptr),
        entry!(0x00e8_8670, set_scissor_test(Ptr, u32, u32)),
        entry!(0x00e8_86b0, get_max_fog_factor(Ptr) -> f32),
        entry!(0x00e8_86c0, get_fog_scale(Ptr) -> f32),
        entry!(0x00e8_86d0, set_max_fog_factor(Ptr, f32)),
        entry!(0x00e8_8710, get_camera_near_and_far(Ptr, Ptr, Ptr)),
        entry!(0x00e8_8760, set_left_handed(Ptr, u8)),
        entry!(
            0x00e8_87d0,
            set_alpha_blend_factors(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x00e8_8830, set_alpha_blend_enable(Ptr, u32, u32, u32)),
        entry!(0x00e8_8860, get_render_state(Ptr, u32) -> u32),
        entry!(0x00e8_88b0, get_pixel_shader(Ptr) -> u32),
        entry!(0x00e8_88c0, restore_pixel_shader(Ptr)),
        entry!(0x00e8_88e0, clear_pixel_shader(Ptr, u32)),
        entry!(0x00e8_8980, get_texture_stage_state(Ptr, u32, u32) -> u32),
        entry!(0x00e8_89b0, clear_texture_cache(Ptr)),
        entry!(0x00e8_8a50, get_texture(Ptr, u32) -> u32),
        entry!(0x00e8_8a60, clear_texture(Ptr, u32)),
        entry!(0x00e8_8ab0, set_force_normalize_normals(Ptr, u8)),
        entry!(0x00e8_8ac0, get_force_normalize_normals(Ptr) -> u8),
        entry!(0x00e8_8ae0, get_internal_normalize_normals(Ptr) -> u8),
        entry!(0x00e8_8af0, apply_default_alpha(Ptr)),
        entry!(0x00e8_8b00, destruct(Ptr)),
        entry!(0x00e8_8bb0, update_render_state(Ptr, u32)),
        entry!(0x00e8_8bf0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e8_8c20, set_flag_byte_18(Ptr, u8)),
    ]
}
