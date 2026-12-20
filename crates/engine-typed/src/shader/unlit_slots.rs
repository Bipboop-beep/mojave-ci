//! BSShader: unlit slots.
use super::layout::BSShaderProperty;
use super::FAMILY;
use engine_core::prelude::*;

const STRIP_PARTICLE_SYSTEM_RTTI: u32 = 0x0120_2560;

const SOURCE_TEXTURE_RTTI: u32 = 0x011f_444c;

const RENDERED_TEXTURE_RTTI: u32 = 0x011f_4ac4;
fn flag_bit(e: &mut Engine, this: Ptr<BSShaderProperty>, bit: u32) -> bool {
    typed_call!(
        crate::render::FAMILY,
        0x004a_2020,
        crate::render::passes::has_flag(e, crate::word_as(this), crate::word_as(bit))
    )
}

fn rtti_chain_has(e: &Engine, rtti: u32, wanted: u32) -> bool {
    let mut rtti = rtti;
    while rtti != 0 {
        if rtti == wanted {
            return true;
        }
        rtti = e.mem.u32(rtti.wrapping_add(4));
    }
    false
}
// Typed from 00b6f5c0
pub fn passes(
    e: &mut Engine,
    this: Ptr<BSShaderProperty>,
    geometry: u32,
    state_word: u32,
    _unused_3: u32,
    state_byte: u32,
    render_state: u32,
    _unused_6: u32,
) -> u32 {
    let key = (state_byte << 8) | state_word;
    if state_byte == 7 {
        return 0;
    }
    let geometry_state = geometry.wrapping_add(0x9c);
    if geometry_state != 0 {
        let alpha_object = e.mem.u32(geometry_state.wrapping_add(8));
        let fade = e.get(this, BSShaderProperty::fFadeAlpha).to_bits();
        let alpha = if alpha_object != 0 {
            let factor = x87_load32(e.mem.u32(alpha_object + 0x3c));
            x87_store32(x87_mul(factor, x87_m32(fade)))
        } else {
            x87_quiet_bits(fade)
        };
        typed_call!(
            FAMILY,
            0x00ba_8ab0,
            crate::shader::accumulator::set_alpha(e, crate::word_as(this), crate::word_as(alpha))
        );
    }
    if e.get(this, BSShaderProperty::iLastRenderPassState) == key {
        return e.get(this, BSShaderProperty::pRenderPassList);
    }

    typed_call!(
        FAMILY,
        0x00ba_95e0,
        crate::shader::accumulator::check_create_pass_array(
            e,
            crate::word_as(this),
            crate::word_as(1u32)
        )
    );
    let list = e.get(this, BSShaderProperty::pRenderPassList);

    e.mem.set_u32(list + 0x10, 0);

    let mut needs_alpha = false;
    let strip_particles =
        geometry != 0 && e.vcall(geometry, 8, &args![]).u32() == STRIP_PARTICLE_SYSTEM_RTTI;
    let pass = if strip_particles {
        let object = e.mem.u32(geometry + 0xb8);
        u32::from(e.mem.u8(object + 0x6c) != 0) + 0x56
    } else if e.vcall(geometry, 0x30, &args![]).u32() != 0 {
        let object = e.mem.u32(geometry + 0xb8);
        let byte_set = e.mem.u8(object + 0x6c) != 0;
        let bit = u32::from(flag_bit(e, this, 0x33));
        if byte_set {
            bit * 2 + 0x53
        } else {
            bit * 2 + 0x52
        }
    } else {
        let b = e.get(this, BSShaderProperty::ulFlags2) & 0x20 != 0;
        let a = e.get(this, BSShaderProperty::ulFlags) & 0x40 != 0;
        let has_word_60 = e.mem.u32(this.addr() + 0x60) != 0;
        let base = if has_word_60 {
            let bit3 = flag_bit(e, this, 3);
            if !bit3 && !b {
                0x42
            } else {
                0x44
            }
        } else if b {
            0x43
        } else {
            0x45
        };
        let bit1 = u32::from(flag_bit(e, this, 1));
        if a {
            needs_alpha = true;
            bit1 * 4 + base + 8
        } else {
            bit1 * 4 + base
        }
    };
    typed_call!(
        FAMILY,
        0x00ba_9ee0,
        crate::shader::pass_list::add(
            e,
            crate::word_as(list),
            crate::word_as(geometry),
            crate::word_as(pass),
            1,
            0,
            0,
            0,
            0,
            0
        )
    );

    let list = e.get(this, BSShaderProperty::pRenderPassList);
    let size = e.mem.u32(list + 0x10);

    let base = e.mem.u32(list + 4);
    let state_object = e.mem.u32(geometry.wrapping_add(0x9c));
    let state_bit = e.mem.u8(state_object + 0x18) & 1 != 0;
    let pass_object = e
        .mem
        .u32(base.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4));

    let mut value = None;
    if !state_bit
        && (e.mem.u32(render_state + 0x34) == 2
            || e.get(this, BSShaderProperty::ulFlags2) & 4 != 0
            || flag_bit(e, this, 0x21))
    {
        value = Some(10);
    }
    if value.is_none() {
        let flags = e.get(this, BSShaderProperty::ulFlags);
        value = if flags & 0x0400_0000 != 0 {
            Some(4)
        } else if flags & 0x0800_0000 != 0 {
            Some(5)
        } else if e.get(this, BSShaderProperty::unknown_1c) == 0x11
            && e.mem.u32(this.addr() + 0x114) == 8
        {
            Some(3)
        } else {
            let alpha = f64::from(e.get(this, BSShaderProperty::fAlpha));

            if 1.0 > alpha
                || state_bit
                || e.vcall(geometry, 0x30, &args![]).u32() != 0
                || needs_alpha
            {
                Some(1)
            } else {
                None
            }
        };
    }
    if let Some(value) = value {
        e.mem.set_u8(pass_object + 6, value);
    }
    e.set(this, BSShaderProperty::iLastRenderPassState, key);
    e.get(this, BSShaderProperty::pRenderPassList)
}

// Typed from 00b6f8d0
pub fn visit_textures(e: &mut Engine, this: Ptr, callback: u32, data: u32) {
    let base = this.addr();
    let texture = e.mem.u32(base.wrapping_add(0x60));
    if texture == 0 {
        return;
    }
    let rtti = e.vcall(texture, 8, &args![]).u32();
    if !rtti_chain_has(e, rtti, SOURCE_TEXTURE_RTTI) {
        let texture = e.mem.u32(base.wrapping_add(0x60));
        if texture != 0 {
            let rtti = e.vcall(texture, 8, &args![]).u32();
            rtti_chain_has(e, rtti, RENDERED_TEXTURE_RTTI);
        }
    }
    let texture = e.mem.u32(base.wrapping_add(0x60));
    e.call(callback, &args![texture, 0u32, data]);
}

// Typed from 00b6f930
pub fn fog_passes(e: &mut Engine, this: Ptr<BSShaderProperty>, geometry: u32) -> u32 {
    let property = e.mem.u32(geometry.wrapping_add(0x9c));
    let bit9 = property != 0 && (e.mem.u16(property.wrapping_add(0x18)) >> 9) & 1 != 0;
    let flagged = e.mem.u8(this.addr().wrapping_add(0x24)) & 0x20 != 0;
    typed_call!(
        FAMILY,
        0x00ba_97b0,
        crate::shader::pass_list::ensure_water_fog(e, crate::word_as(this), 1)
    );
    let list = e.mem.u32(this.addr() + 0x50);
    if e.mem.u32(list.wrapping_add(0x10)) != 0 {
        return e.mem.u32(this.addr() + 0x50);
    }
    let high = e.mem.u8(this.addr().wrapping_add(0x20)) & 2 != 0;
    let pass: u32 = match (flagged, bit9, high) {
        (true, true, true) => 0x2ef,
        (true, true, false) => 0x2ee,
        (true, false, true) => 0x2e9,
        (true, false, false) => 0x2e8,
        (false, true, true) => 0x2e3,
        (false, true, false) => 0x2e2,
        (false, false, true) => 0x2dd,
        (false, false, false) => 0x2dc,
    };
    typed_call!(
        FAMILY,
        0x00ba_9ee0,
        crate::shader::pass_list::add(
            e,
            crate::word_as(list),
            crate::word_as(geometry),
            crate::word_as(pass),
            0,
            0,
            0,
            0,
            0,
            0
        )
    );
    e.mem.u32(this.addr() + 0x50)
}
