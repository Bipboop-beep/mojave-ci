//! BSShader: grass passes.
use super::FAMILY;
use engine_core::prelude::*;

const LIGHTS_ENABLED: u32 = 0x011f_9ef0;

const SETTING_FLAGS: u32 = 0x011f_91d8;

const SHADER_LEVEL: u32 = 0x011f_91c0;

const SETTING: u32 = 0x011f_941e;
fn add_pass(e: &mut Engine, list: u32, words: [u32; 8]) {
    let [a, b, c, d, f, g, h, i] = words;
    typed_call!(
        FAMILY,
        0x00ba_9ee0,
        crate::shader::pass_list::add(
            e,
            crate::word_as(list),
            crate::word_as(a),
            crate::word_as(b),
            crate::word_as(c),
            crate::word_as(d),
            crate::word_as(f),
            crate::word_as(g),
            crate::word_as(h),
            crate::word_as(i)
        )
    );
}

fn base_pass_offset(wide: bool, long: bool, extra: bool, special: bool) -> u32 {
    match (wide, long, extra, special) {
        (true, true, _, false) => 0x19,
        (true, true, _, true) => 0x21,
        (true, false, _, false) => 0x17,
        (true, false, _, true) => 0x1f,
        (false, true, true, _) => 0x27,
        (false, true, false, false) => 0x18,
        (false, true, false, true) => 0x20,
        (false, false, true, _) => 0x26,
        (false, false, false, false) => 0x16,
        (false, false, false, true) => 0x1e,
    }
}

fn build_passes(e: &mut Engine, base: u32, geometry: u32) {
    typed_call!(
        FAMILY,
        0x00ba_95e0,
        crate::shader::accumulator::check_create_pass_array(
            e,
            crate::word_as(base),
            crate::word_as(2u32)
        )
    );
    let list = e.mem.u32(base + 0x3c);
    e.mem.set_u32(list + 0x10, 0);
    e.with_stack(4, |e, iterator| {
        let lights = if e.global::<u8>(LIGHTS_ENABLED) != 0 {
            u16::try_from(
                typed_call!(
                    crate::draw::FAMILY,
                    0x00b7_07d0,
                    crate::draw::lights::active_non_shadow_light_count(e, crate::word_as(base))
                ) & 0xffff,
            )
            .unwrap()
        } else {
            0
        };
        let flags = e.mem.u32(base + 0x24);
        let wide = flags & 0x400 != 0;
        let long = flags & 0x1000 != 0;
        let extra = flags & 0x2000 != 0;
        let special = e.global::<u8>(0x011f_9427u32) == 0
            && e.global::<u32>(0x011f_95e4u32) != 0
            && e.global::<u8>(SETTING_FLAGS) & 0x20 != 0
            && e.global::<i32>(SHADER_LEVEL) >= 2
            && {
                let value: u32 = e.global(0x011f_d890u32);
                engine_core::x87::x87_fistp64_chop(X87Ext::load32(value)) & 0xffff_ffff != 0
            };
        let mut pass = if e.global::<u8>(SETTING) != 0 {
            0x246
        } else {
            0
        };
        if lights > 0 {
            pass += 0x14;
        }
        pass += base_pass_offset(wide, long, extra, special);
        let list = e.mem.u32(base + 0x3c);
        add_pass(e, list, [geometry, pass, 1, 0, 0, 0, 0, 0]);
        if lights > 0 {
            let light = typed_call!(
                crate::draw::FAMILY,
                0x00b7_0600,
                crate::draw::lights::first_active_non_shadow_light(
                    e,
                    crate::word_as(base),
                    crate::word_as(iterator)
                )
            );
            let list = e.mem.u32(base + 0x3c);
            let count = e.mem.u32(list + 0x10);
            let passes = e.mem.u32(list + 4);
            let last = e
                .mem
                .u32(passes.wrapping_add(count.wrapping_mul(4)).wrapping_sub(4));
            typed_call!(
                FAMILY,
                0x00ba_8c50,
                crate::shader::pass_list::set_lights(
                    e,
                    Ptr::new(last),
                    1,
                    crate::varargs::Call([light])
                )
            );
        }
        if e.global::<i32>(SHADER_LEVEL) >= 3 && e.global::<u8>(SETTING_FLAGS) & 0x10 != 0 {
            let mut light = typed_call!(
                crate::draw::FAMILY,
                0x00b7_0590,
                crate::draw::lights::first_active_light(
                    e,
                    crate::word_as(base),
                    crate::word_as(iterator)
                )
            );
            while light != 0 {
                if e.mem.u8(light + 0xec) != 0 {
                    let list = e.mem.u32(base + 0x3c);
                    let light_pass = match (long, extra) {
                        (true, true) => 0x287,
                        (true, false) => 0x285,
                        (false, true) => 0x286,
                        (false, false) => 0x284,
                    };
                    add_pass(e, list, [geometry, light_pass, 0, 1, light, 0, 0, 0]);
                }
                light = typed_call!(
                    crate::draw::FAMILY,
                    0x00b7_0680,
                    crate::draw::lights::next_active_light(
                        e,
                        crate::word_as(base),
                        crate::word_as(iterator)
                    )
                );
            }
        }
    });
}
// Typed from 00b60790
#[allow(clippy::too_many_arguments)]
pub fn passes(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    key: u32,
    _unused_3: u32,
    high: u32,
    _unused_5: u32,
    _unused_6: u32,
) -> u32 {
    let base = this.addr();
    super::beam::with_allocation_context(e, 0x1c, |e| {
        if e.mem.u32(base + 0x38) != key {
            build_passes(e, base, geometry);
            e.mem.set_u32(base + 0x38, (high << 8) | key);
        }
        e.mem.u32(base + 0x3c)
    })
}
