use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `BSShaderProperty::pRenderPassList` (Xbox PDB) +0x3C and
/// `pDepthMapRenderPassList` +0x40.
const PASSES: u32 = 0x3c;
/// The black colour (`011f4998`: three `float`s) the light colours are
/// compared with, and the byte at `011ad80d` that enables the material
/// variants.
const BLACK: u32 = 0x011f_4998;
/// The byte at `011f94ab` that enables the landscape's extra pass.
const LANDSCAPE_EXTRA_PASS: u32 = 0x011f_94ab;

/// `RenderPassArray::Add` on the property's main list.
fn add_pass(e: &mut Engine, this: Ptr, words: [u32; 8]) {
    let list = e.mem.u32(this.addr() + PASSES);
    let mut call = [list; 9];
    call[1..].copy_from_slice(&words);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_9ee0,
        crate::shader::pass_list::add(
            e,
            crate::word_as(call[0]),
            crate::word_as(call[1]),
            crate::word_as(call[2]),
            crate::word_as(call[3]),
            crate::word_as(call[4]),
            crate::word_as(call[5]),
            crate::word_as(call[6]),
            crate::word_as(call[7]),
            crate::word_as(call[8])
        )
    );
}

/// The byte argument as the exe tests it.
fn on(word: u32) -> bool {
    crate::crt::low_byte(word) != 0
}

/// The last pass of the main list.
fn last_pass(e: &Engine, this: Ptr) -> u32 {
    let list = e.mem.u32(this.addr() + PASSES);
    let size = e.mem.u32(list + 0x10);
    let items = e.mem.u32(list + 4);
    e.mem
        .u32(items.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4))
}

/// Whether a light's colour (+0xF8 object, +0xD4) is the black at
/// `011f4998` (each component compared, equal and ordered).
fn is_black(e: &Engine, light: u32) -> bool {
    let colour = e.mem.u32(light + 0xf8) + 0xd4;
    (0..3).all(|i| {
        x87_load32(e.global::<u32>(BLACK + 4 * i)) == x87_load32(e.mem.u32(colour + 4 * i))
    })
}

// Typed from 00bdf3e0
/// `BSShaderPPLightingProperty::AddLandscapePasses_2x`: adds the pass for up to three lights and the number of
/// textures, then pass 0x230 when its switch is on.
#[allow(clippy::too_many_arguments)]
pub fn bs_shader_pp_lighting_property_add_landscape_passes_2x(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light: u32,
    count: u32,
    one: u32,
    flag: u32,
    _unused_6: u32,
    f7: u32,
) {
    let base = this.addr();
    let [first, second, third] = e.with_stack(4, |e, iterator| {
        let mut found = [0u32; 3];
        let mut next = typed_call!(
            crate::draw::FAMILY,
            0x00b7_0600,
            crate::draw::lights::first_active_non_shadow_light(
                e,
                crate::word_as(this),
                crate::word_as(iterator)
            )
        )
        .into_ret()
        .u32();
        for (index, slot) in found.iter_mut().enumerate() {
            if index > 0 {
                next = typed_call!(
                    crate::draw::FAMILY,
                    0x00b7_0700,
                    crate::draw::lights::next_active_non_shadow_light(
                        e,
                        crate::word_as(this),
                        crate::word_as(iterator)
                    )
                )
                .into_ret()
                .u32();
            }
            while next != 0 && is_black(e, next) {
                next = typed_call!(
                    crate::draw::FAMILY,
                    0x00b7_0700,
                    crate::draw::lights::next_active_non_shadow_light(
                        e,
                        crate::word_as(this),
                        crate::word_as(iterator)
                    )
                )
                .into_ret()
                .u32();
            }
            *slot = next;
        }
        found
    });
    let textures = e.vcall(base, 0xec, &[]).u16();
    let textures = u32::from(if textures >= 7 { 7 } else { textures });
    let wide = e.mem.u32(base + 0x24) & 0x0010_0000 != 0;
    let mut pass = if first == 0 {
        textures * 8 + 0x1f7
    } else {
        textures * 8 + 0x1fb
    };
    if on(f7) {
        pass += 1;
    }
    if wide {
        pass += 2;
    }
    let raise = |e: &mut Engine| {
        let value = e.mem.u16(count);
        e.mem.set_u16(count, value.wrapping_add(1));
    };
    if crate::crt::low_byte(one) == 1 {
        if first == 0 {
            add_pass(e, this, [geometry, pass, 1, 1, light, 0, 0, 0]);
        } else {
            add_pass(e, this, [geometry, pass, 1, 4, light, first, second, third]);
        }
    } else {
        raise(e);
    }
    e.mem.set_u8(flag, 0);
    if crate::crt::low_byte(one) != 1
        || e.global::<u8>(LANDSCAPE_EXTRA_PASS) == 0
        || e.mem.u32(base + 0x24) & 0x4000 != 0
    {
        raise(e);
        return;
    }
    add_pass(e, this, [geometry, 0x230, 0, 1, light, 0, 0, 0]);
    let added = last_pass(e, this);
    e.mem.set_u8(added + 0xb, 9);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x00bd_f3e0,
        bs_shader_pp_lighting_property_add_landscape_passes_2x(
            Ptr, u32, u32, u32, u32, u32, u32, u32
        )
    )]
}
