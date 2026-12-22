use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `BSShaderProperty::RenderPass` (Xbox PDB), 0x10 bytes; the offsets
    /// match the PC constructor.
    pub struct RenderPass: 0x10 {
        /// `pGeometry` (Xbox PDB).
        0x00 pGeometry: u32,
        /// `usPassEnum` (Xbox PDB).
        0x04 usPassEnum: u16,
        /// `eAccumulationHint` (Xbox PDB).
        0x06 eAccumulationHint: u8,
        /// `bFirstPass` (Xbox PDB).
        0x07 bFirstPass: u8,
        /// `bLastPass` (Xbox PDB).
        0x08 bLastPass: u8,
        /// `ucNumLights` (Xbox PDB).
        0x09 ucNumLights: u8,
        /// `ucMaxNumLights` (Xbox PDB).
        0x0a ucMaxNumLights: u8,
        /// `ucExtraParam` (Xbox PDB).
        0x0b ucExtraParam: u8,
        /// `ppSceneLights` (Xbox PDB).
        0x0c ppSceneLights: u32,
    }
}
/// The renderer (`011f4748`), the default bound (`011f4288`), the fade distances and the
/// byte that keeps the passes on under flag bit 20 (`011f91a7`).
const RENDERER: u32 = 0x011f_4748;
const DEFAULT_BOUND: u32 = 0x011f_4288;
const SPECULAR_LOD_END: u32 = 0x011f_9458;
const ENV_MAP_LOD_END: u32 = 0x011f_9460;
const EYE_ENV_MAP_LOD_END: u32 = 0x011f_9468;
const DECAL_LOD_START: u32 = 0x011f_946c;
const DECAL_LOD_END: u32 = 0x011f_9470;
const LITE_BRITE_FLAG: u32 = 0x011f_91a7;
/// `BSShaderProperty` fields (Xbox PDB names, PC offsets as `00bb4740` reads them): the two
/// flag words, the alpha and fade alpha, the camera distance, the last render pass state,
/// the pass arrays, the "resort lights" byte and the pointers at +0xb4 and +0xdc.
const FLAGS0: u32 = 0x20;
const FLAGS1: u32 = 0x24;
const ALPHA: u32 = 0x28;
const FADE_ALPHA: u32 = 0x2c;
const CAMERA_DISTANCE: u32 = 0x34;
const LAST_STATE: u32 = 0x38;
const PASSES: u32 = 0x3c;
const DEPTH_PASSES: u32 = 0x40;
const CONST_ALPHA_PASSES: u32 = 0x44;
const LOCAL_MAP_PASSES: u32 = 0x48;
const SILHOUETTE_PASSES: u32 = 0x54;
const LIGHTS_DIRTY: u32 = 0x74;
const POINTER_AT_B4: u32 = 0xb4;
const POINTER_AT_DC: u32 = 0xdc;

/// `004a2020` on the property: its flag bit.
fn flag(e: &mut Engine, this: u32, flag: u32) -> bool {
    typed_call!(
        crate::render::FAMILY,
        0x004a_2020,
        crate::render::passes::has_flag(e, crate::word_as(this), crate::word_as(flag))
    )
    .into_ret()
    .bool()
}

/// The renderer's light word (`[[011f4748] + 8] + 0x1a0`).
fn renderer_light(e: &Engine) -> u32 {
    let renderer = e.mem.u32(RENDERER);
    e.mem.u32(e.mem.u32(renderer + 8) + 0x1a0)
}

/// The accumulator's +0x194 object.
fn accumulator_object(e: &mut Engine) -> u32 {
    let accumulator = engine_core::typed_call!(
        crate::render::FAMILY,
        0x00b4_f5c0,
        crate::render::passes::shader_accumulator(e)
    );
    e.mem.u32(accumulator + 0x194)
}

/// `RenderPassArray::Add` on `list` with the eight words.
fn add_pass(e: &mut Engine, list: u32, words: [u32; 8]) {
    let mut call = vec![list];
    call.extend_from_slice(&words);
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

/// The main list's last pass.
fn last_pass(e: &Engine, this: u32) -> Ptr<RenderPass> {
    let list = e.mem.u32(this + PASSES);
    let size = e.mem.u32(list + 0x10);
    let items = e.mem.u32(list + 4);
    Ptr::new(
        e.mem
            .u32(items.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4)),
    )
}

/// A float as the x87 loads it.
fn load(e: &Engine, addr: u32) -> f64 {
    x87_load32(e.mem.u32(addr))
}

/// The first pass of `list` gets the renderer's light in its first light slot when it has
/// lights.
fn refresh_first_light(e: &mut Engine, list: u32) {
    let pass: Ptr<RenderPass> = Ptr::new(e.mem.u32(e.mem.u32(list + 4)));
    if e.get(pass, RenderPass::ucNumLights) > 0 {
        let light = renderer_light(e);
        let lights = e.get(pass, RenderPass::ppSceneLights);
        e.mem.set_u32(lights, light);
    }
}

/// The exe's fade-distance crossing test (two pairs, every compare ordered): the
/// limit is above the new distance and at most the old one, or at most the new one and
/// above the old one.
fn crossed(new: f64, old: f64, limit: f64) -> bool {
    (limit > new && limit <= old) || (new >= limit && limit > old)
}

/// The accumulation hint from flags 0x1a and 0x1b (1 with 0x35, else 4 or 5), or `None`.
fn blend_hint(e: &mut Engine, this: u32) -> Option<u8> {
    if flag(e, this, 0x1a) {
        Some(if flag(e, this, 0x35) { 1 } else { 4 })
    } else if flag(e, this, 0x1b) {
        Some(if flag(e, this, 0x35) { 1 } else { 5 })
    } else {
        None
    }
}

/// The main pass enum of the rebuild (`None`: it keeps the 0 it was added with), by the
/// flags the exe tests in its decision tree's order.
#[allow(clippy::too_many_arguments)]
fn main_pass_enum(
    flag_12: bool,
    specular: bool,
    flag_1: bool,
    flag_0b: bool,
    flag_1c: bool,
    flag_0a: bool,
    has_b4: bool,
    colours: bool,
    shadowed: bool,
) -> Option<u16> {
    let pick = |yes: u16, no: u16| if shadowed { yes } else { no };
    if flag_12 {
        return Some(if specular {
            pick(0x1ae, 0x190)
        } else {
            pick(0x19f, 0x181)
        });
    }
    let value = match (specular, flag_1) {
        (true, false) => {
            if flag_0b {
                match (colours, flag_1c) {
                    (true, true) => pick(0x1b8, 0x19a),
                    (true, false) => pick(0x1b7, 0x199),
                    (false, true) => pick(0x1b0, 0x192),
                    (false, false) => pick(0x1af, 0x191),
                }
            } else if flag_0a {
                pick(0x1b1, 0x193)
            } else if has_b4 {
                if colours {
                    pick(0x1b9, 0x19b)
                } else {
                    pick(0x1b3, 0x195)
                }
            } else if colours {
                pick(0x1b5, 0x197)
            } else {
                pick(0x1ac, 0x18e)
            }
        }
        (true, true) => {
            if flag_0b {
                return None;
            } else if flag_0a {
                pick(0x1b2, 0x194)
            } else if has_b4 {
                if colours {
                    pick(0x1ba, 0x19c)
                } else {
                    pick(0x1b4, 0x196)
                }
            } else if colours {
                pick(0x1b6, 0x198)
            } else {
                pick(0x1ad, 0x18f)
            }
        }
        (false, false) => {
            if flag_0b {
                match (colours, flag_1c) {
                    (true, true) => pick(0x1a9, 0x18b),
                    (true, false) => pick(0x1a8, 0x18a),
                    (false, true) => pick(0x1a1, 0x183),
                    (false, false) => pick(0x1a0, 0x182),
                }
            } else if flag_0a {
                pick(0x1a2, 0x184)
            } else if has_b4 {
                if colours {
                    pick(0x1aa, 0x18c)
                } else {
                    pick(0x1a4, 0x186)
                }
            } else if colours {
                pick(0x1a6, 0x188)
            } else {
                pick(0x19d, 0x17f)
            }
        }
        (false, true) => {
            if flag_0b {
                return None;
            } else if flag_0a {
                pick(0x1a3, 0x185)
            } else if has_b4 {
                if colours {
                    pick(0x1ab, 0x18d)
                } else {
                    pick(0x1a5, 0x187)
                }
            } else if colours {
                pick(0x1a7, 0x189)
            } else {
                pick(0x19e, 0x180)
            }
        }
    };
    Some(value)
}

/// The light refresh for an unchanged pass state (the exe's three light iterators at
/// `frame`): each main-list pass gets its lights again; a shadow pass without a usable
/// shadow light clears the state and stops. `count_word` is the stack word whose low byte
/// holds the light count passed to `00ba8c00`.
fn refresh_lights(e: &mut Engine, this: u32, frame: u32, word: u32, count_word: &mut u32) {
    let first_iterator = frame;
    let second_iterator = frame + 0x10;
    let third_iterator = frame + 0x14;
    let list = e.mem.u32(this + PASSES);
    if e.mem.u32(list + 0x10) == 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let list = e.mem.u32(this + PASSES);
        let items = e.mem.u32(list + 4);
        let pass: Ptr<RenderPass> = Ptr::new(e.mem.u32(items.wrapping_add(index * 4)));
        let pass_enum = e.get(pass, RenderPass::usPassEnum);
        if (0x17f..=0x1ba).contains(&pass_enum) {
            let mut count: u8 = 1;
            *count_word = (*count_word & 0xffff_ff00) | 1;
            let mut light = typed_call!(
                crate::draw::FAMILY,
                0x00b7_0600,
                crate::draw::lights::first_active_non_shadow_light(
                    e,
                    crate::word_as(this),
                    crate::word_as(first_iterator)
                )
            )
            .into_ret()
            .u32();
            let mut skip = false;
            if light != 0 {
                while light != 0 {
                    count = count.wrapping_add(1);
                    light = typed_call!(
                        crate::draw::FAMILY,
                        0x00b7_0700,
                        crate::draw::lights::next_active_non_shadow_light(
                            e,
                            crate::word_as(this),
                            crate::word_as(first_iterator)
                        )
                    )
                    .into_ret()
                    .u32();
                }
                *count_word = (*count_word & 0xffff_ff00) | u32::from(count);
                if count == 0 {
                    e.set(pass, RenderPass::ucNumLights, 0);
                    skip = true;
                }
            }
            if !skip {
                if e.get(pass, RenderPass::ucMaxNumLights) < count {
                    typed_call!(
                        crate::shader::FAMILY,
                        0x00ba_8c30,
                        crate::shader::pass_list::free_lights(e, crate::word_as(pass))
                    );
                    typed_call!(
                        crate::shader::FAMILY,
                        0x00ba_8c00,
                        crate::shader::pass_list::allocate_lights(
                            e,
                            crate::word_as(pass),
                            crate::word_as(*count_word)
                        )
                    );
                    e.set(pass, RenderPass::ucMaxNumLights, count);
                }
                let mut light = typed_call!(
                    crate::draw::FAMILY,
                    0x00b7_0600,
                    crate::draw::lights::first_active_non_shadow_light(
                        e,
                        crate::word_as(this),
                        crate::word_as(first_iterator)
                    )
                )
                .into_ret()
                .u32();
                let lights = e.get(pass, RenderPass::ppSceneLights);
                e.mem.set_u32(lights, word);
                let mut stored: u32 = 1;
                if light != 0 {
                    let limit = *count_word & 0xff;
                    while (stored as i32) < limit as i32 {
                        let lights = e.get(pass, RenderPass::ppSceneLights);
                        e.mem.set_u32(lights + stored * 4, light);
                        stored += 1;
                        light = typed_call!(
                            crate::draw::FAMILY,
                            0x00b7_0700,
                            crate::draw::lights::next_active_non_shadow_light(
                                e,
                                crate::word_as(this),
                                crate::word_as(first_iterator)
                            )
                        )
                        .into_ret()
                        .u32();
                        if light == 0 {
                            break;
                        }
                    }
                }
                e.set(pass, RenderPass::ucNumLights, crate::crt::low_byte(stored));
            }
        } else if (0x1bd..=0x1c3).contains(&pass_enum) {
            if e.get(pass, RenderPass::ucNumLights) == 1 {
                let light = typed_call!(
                    crate::draw::FAMILY,
                    0x00b7_0600,
                    crate::draw::lights::first_active_non_shadow_light(
                        e,
                        crate::word_as(this),
                        crate::word_as(second_iterator)
                    )
                )
                .into_ret()
                .u32();
                let lights = e.get(pass, RenderPass::ppSceneLights);
                e.mem.set_u32(lights, if light != 0 { light } else { word });
            }
        } else if (0x1c4..=0x1c7).contains(&pass_enum) && e.get(pass, RenderPass::ucNumLights) == 1
        {
            let light = typed_call!(
                crate::draw::FAMILY,
                0x00b7_0590,
                crate::draw::lights::first_active_light(
                    e,
                    crate::word_as(this),
                    crate::word_as(third_iterator)
                )
            )
            .into_ret()
            .u32();
            if light == 0
                || e.mem.u8(light + 0xec) == 0
                || e.mem.u8(e.mem.u32(light + 0xf8) + 0x30) & 1 != 0
            {
                e.mem.set_u32(this + LAST_STATE, 0);
                return;
            }
            let lights = e.get(pass, RenderPass::ppSceneLights);
            e.mem.set_u32(lights, light);
        }
        index += 1;
        let list = e.mem.u32(this + PASSES);
        if index >= e.mem.u32(list + 0x10) {
            return;
        }
    }
}

// Typed from 00c058f0
/// `GetRenderPasses` of a lighting property: the list of passes for a geometry, a render mode and its lights.
#[allow(clippy::too_many_arguments)]
pub fn lighting_render_passes(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    render_mode: u32,
    _unused_3: u32,
    kind: u32,
    accumulator: u32,
    _unused_6: u32,
) -> u32 {
    let base = this.addr();
    let state = (kind << 8) | render_mode;
    let properties = geometry.wrapping_add(0x9c);

    if kind == 7 {
        let flags = e.mem.u32(base + FLAGS0);
        if flags & 0x8000 != 0 || flags & 0x0001_0000 != 0 {
            return 0;
        }
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_9660,
            crate::shader::pass_list::ensure_depth_map(
                e,
                crate::word_as(base),
                crate::word_as(1u32)
            )
        );
        let list = e.mem.u32(base + DEPTH_PASSES);
        if e.mem.u32(list + 0x10) != 0 {
            refresh_first_light(e, list);
            return e.mem.u32(base + DEPTH_PASSES);
        }
        let data = e.mem.u32(geometry + 0xb8);
        let colours = e.mem.u32(data + 0x28) != 0;
        let flag_1 = flag(e, base, 1);
        let light = renderer_light(e);
        let pass_enum = match (colours, flag_1) {
            (true, true) => 0x1cb,
            (true, false) => 0x1c9,
            (false, true) => 0x1ca,
            (false, false) => 0x1c8,
        };
        add_pass(e, list, [geometry, pass_enum, 1, 1, light, 0, 0, 0]);
        return e.mem.u32(base + DEPTH_PASSES);
    }
    if kind == 8 {
        let flags = e.mem.u32(base + FLAGS0);
        if flags & 0x8000 != 0 || flags & 0x0001_0000 != 0 || e.mem.u8(base + FLAGS1) & 0x10 != 0 {
            return e.mem.u32(base + CONST_ALPHA_PASSES);
        }
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_9740,
            crate::shader::pass_list::ensure_const_alpha(
                e,
                crate::word_as(base),
                crate::word_as(1u32)
            )
        );
        let list = e.mem.u32(base + CONST_ALPHA_PASSES);
        if e.mem.u32(list + 0x10) != 0 {
            refresh_first_light(e, list);
            return e.mem.u32(base + CONST_ALPHA_PASSES);
        }
        let data = e.mem.u32(geometry + 0xb8);
        let colours = e.mem.u32(data + 0x28) != 0;
        let flag_1 = flag(e, base, 1);
        let light = renderer_light(e);
        let pass_enum = match (flag_1, colours) {
            (false, true) => 0x1d4,
            (false, false) => 0x1d3,
            (true, true) => 0x1d6,
            (true, false) => 0x1d5,
        };
        add_pass(e, list, [geometry, pass_enum, 1, 1, light, 0, 0, 0]);
        return e.mem.u32(base + CONST_ALPHA_PASSES);
    }
    if kind == 9 {
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_96d0,
            crate::shader::pass_list::ensure_local_map(
                e,
                crate::word_as(base),
                crate::word_as(1u32)
            )
        );
        let list = e.mem.u32(base + LOCAL_MAP_PASSES);
        if e.mem.u32(list + 0x10) == 0 {
            let pass_enum = if e.mem.u32(base + FLAGS0) & 0x0010_0000 != 0 {
                0x1df
            } else if flag(e, base, 1) {
                0x1de
            } else {
                0x1dd
            };
            add_pass(e, list, [geometry, pass_enum, 1, 0, 0, 0, 0, 0]);
        }
        return e.mem.u32(base + LOCAL_MAP_PASSES);
    }
    if kind == 0xf {
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_9820,
            crate::shader::pass_list::ensure_silhouette(
                e,
                crate::word_as(base),
                crate::word_as(1u32)
            )
        );
        let list = e.mem.u32(base + SILHOUETTE_PASSES);
        if e.mem.u32(list + 0x10) == 0 && e.mem.u32(geometry + 0xbc) == 0 {
            let pass_enum = if flag(e, base, 0x25) { 0x1bc } else { 0x1bb };
            add_pass(e, list, [geometry, pass_enum, 1, 0, 0, 0, 0, 0]);
        }
        return e.mem.u32(base + SILHOUETTE_PASSES);
    }

    e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        // The render mode's stack slot, reused by the exe.
        let mut slot = render_mode;
        let mut fade_allowed = true;
        let mut translucent = false;
        let old = x87_load32(x87_quiet_bits(e.mem.u32(base + CAMERA_DISTANCE)));
        let flags = e.mem.u32(base + FLAGS0);
        let fade_80 = flags & 0x80 != 0 && 0.0 < load(e, ENV_MAP_LOD_END);
        let fade_20000 = flags & 0x0002_0000 != 0 && 0.0 < load(e, EYE_ENV_MAP_LOD_END);
        slot = (slot & 0xffff_ff00) | u32::from(fade_20000);
        let lod_on = flags & 0x0400_0000 != 0
            || typed_call!(
                crate::render::FAMILY,
                0x004a_2020,
                crate::render::passes::has_flag(e, crate::word_as(base), crate::word_as(0x1bu32))
            )
            .into_ret()
            .u8()
                == 1;
        let lod_fade = lod_on && 0.0 < load(e, DECAL_LOD_END) && !flag(e, base, 0x23);
        let main_fade = flags & 1 != 0 && 0.0 < load(e, SPECULAR_LOD_END);
        let below_main = main_fade;

        if fade_20000 || fade_80 || lod_fade || main_fade {
            let camera = e.mem.u32(accumulator + 0x194);
            let mut bound = e.mem.u32(geometry + 0x20);
            if bound == 0 {
                bound = DEFAULT_BOUND;
            }
            // The camera position at `frame + 0x18`, the bound at `+0x30`, the difference
            // at `+0x24`.
            for word in 0..3 {
                let value = e.mem.u32(camera + 0x1f0 + 4 * word);
                e.mem.set_u32(frame + 0x18 + 4 * word, value);
            }
            for word in 0..4 {
                let value = e.mem.u32(bound + 4 * word);
                e.mem.set_u32(frame + 0x30 + 4 * word, value);
            }
            for word in 0..3 {
                let difference = x87_sub(
                    load(e, frame + 0x30 + 4 * word),
                    x87_m32(e.mem.u32(frame + 0x18 + 4 * word)),
                );
                e.mem
                    .set_u32(frame + 0x24 + 4 * word, x87_store32(difference));
            }
            let length = typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(frame + 0x24))
            )
            .into_ret()
            .f64();
            let distance = x87_sub(length, x87_m32(e.mem.u32(frame + 0x3c)));
            e.mem.set_u32(base + CAMERA_DISTANCE, x87_store32(distance));
            let accumulator_now = engine_core::typed_call!(
                crate::render::FAMILY,
                0x00b4_f5c0,
                crate::render::passes::shader_accumulator(e)
            );
            if e.mem.u32(accumulator_now + 8) != 0 {
                let accumulator_now = engine_core::typed_call!(
                    crate::render::FAMILY,
                    0x00b4_f5c0,
                    crate::render::passes::shader_accumulator(e)
                );
                let object = e.mem.u32(accumulator_now + 8);
                let scaled = x87_mul(
                    load(e, object + 0x110),
                    x87_m32(e.mem.u32(base + CAMERA_DISTANCE)),
                );
                e.mem.set_u32(base + CAMERA_DISTANCE, x87_store32(scaled));
            }
            let new = load(e, base + CAMERA_DISTANCE);
            if !(old == new) {
                if fade_20000 {
                    if crossed(new, old, load(e, EYE_ENV_MAP_LOD_END)) {
                        e.mem.set_u32(base + LAST_STATE, 0);
                    }
                } else if fade_80 && crossed(new, old, load(e, ENV_MAP_LOD_END)) {
                    e.mem.set_u32(base + LAST_STATE, 0);
                }
                if lod_fade && crossed(new, old, load(e, DECAL_LOD_END)) {
                    e.mem.set_u32(base + LAST_STATE, 0);
                }
                if main_fade {
                    let limit = load(e, SPECULAR_LOD_END);
                    if crossed(new, old, limit) {
                        e.mem.set_u32(base + LAST_STATE, 0);
                    }
                    // The exe then stores 1 into the main-fade byte when the distance is
                    // not below the limit; the byte is already 1 here.
                }
            }
        }

        if properties != 0 {
            let material = e.mem.u32(geometry + 0xa4);
            slot = 1.0f32.to_bits();
            if material == 0 {
                slot = x87_quiet_bits(e.mem.u32(base + FADE_ALPHA));
            } else if !lod_fade {
                let alpha = x87_mul(
                    load(e, material + 0x3c),
                    x87_m32(e.mem.u32(base + FADE_ALPHA)),
                );
                slot = x87_store32(alpha);
            } else {
                let far = load(e, DECAL_LOD_END);
                let distance = load(e, base + CAMERA_DISTANCE);
                if !(0.0 == far) && distance >= far {
                    fade_allowed = false;
                } else {
                    let near = load(e, DECAL_LOD_START);
                    if !(near == 0.0) && !(0.0 == far) && distance >= near && distance < far {
                        let faded = typed_call!(
                            crate::scene::FAMILY,
                            0x004b_3ab0,
                            crate::scene::maths::lerp(
                                e,
                                crate::word_as(0u32),
                                crate::word_as(1.0f32.to_bits()),
                                crate::word_as(x87_store32(far)),
                                crate::word_as(x87_store32(near)),
                                crate::word_as(x87_store32(distance))
                            )
                        )
                        .into_ret()
                        .f64();
                        slot = x87_store32(faded);
                    } else {
                        let alpha = x87_mul(
                            load(e, material + 0x3c),
                            x87_m32(e.mem.u32(base + FADE_ALPHA)),
                        );
                        slot = x87_store32(alpha);
                    }
                }
            }
            typed_call!(
                crate::shader::FAMILY,
                0x00ba_8ab0,
                crate::shader::accumulator::set_alpha(
                    e,
                    crate::word_as(base),
                    crate::word_as(x87_quiet_bits(slot))
                )
            );
            if 1.0 > x87_m32(slot) {
                translucent = true;
            }
        }

        if e.mem.u8(base + LIGHTS_DIRTY) != 0 {
            let mut bound = e.mem.u32(geometry + 0x20);
            if bound == 0 {
                bound = DEFAULT_BOUND;
            }
            for word in 0..4 {
                let value = e.mem.u32(bound + 4 * word);
                e.mem.set_u32(frame + 0x30 + 4 * word, value);
            }
            typed_call!(
                crate::lights::FAMILY,
                0x00b7_0390,
                crate::lights::resort::resort_lights(
                    e,
                    crate::word_as(base),
                    crate::word_as(frame + 0x30)
                )
            );
        }

        if e.mem.u32(base + LAST_STATE) == state && e.mem.u8(base + LIGHTS_DIRTY) != 0 {
            let object = accumulator_object(e);
            let word = e.mem.u32(object + 0xe0);
            refresh_lights(e, base, frame, word, &mut slot);
            e.mem.set_u8(base + LIGHTS_DIRTY, 0);
        }

        if e.mem.u32(base + LAST_STATE) == state {
            return;
        }
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_95e0,
            crate::shader::accumulator::check_create_pass_array(
                e,
                crate::word_as(base),
                crate::word_as(u32::MAX)
            )
        );
        let list = e.mem.u32(base + PASSES);
        e.mem.set_u32(list + 0x10, 0);
        e.mem.set_u8(base + LIGHTS_DIRTY, 0);
        let enabled = e.mem.u32(base + FLAGS0) & 0x0010_0000 == 0 || e.mem.u8(LITE_BRITE_FLAG) != 0;
        let fade_flags = fade_allowed && (flag(e, base, 0x1a) || flag(e, base, 0x1b));
        if 0.0 == x87_m32(e.mem.u32(base + ALPHA)) || !enabled || (lod_fade && !fade_flags) {
            return;
        }
        let flag_1 = flag(e, base, 1);
        let flag_7 = flag(e, base, 7);
        let flag_11 = flag(e, base, 0x11);
        let flag_15 = flag(e, base, 0x15);
        let flag_0f = flag(e, base, 0xf);
        let flag_10 = flag(e, base, 0x10);
        let flag_0b = flag(e, base, 0xb);
        let flag_1c = flag(e, base, 0x1c);
        let flag_0a = flag(e, base, 0xa);
        let has_b4 = e.mem.u32(e.mem.u32(base + POINTER_AT_B4)) != 0;
        let specular = flag(e, base, 0) && state & 8 != 0 && below_main;
        let alpha_blend = translucent || {
            let property_state = e.mem.u32(geometry + 0x9c);
            e.mem.u8(property_state + 0x18) & 1 != 0
        };
        let mut shadowed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00b6_0330,
            crate::dispatch::fields::extra_lighting_enabled(e)
        ))
        .bool()
            && !flag(e, base, 0xd)
            && engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_0170,
                crate::shader::grass::instance_limit(e)
            ) != 0
            && {
                let object = accumulator_object(e);
                e.mem.u8(object + 0x120) != 1
            }
            && {
                let object = accumulator_object(e);
                e.mem.u8(object + 0x120) != 3
            };
        let data = e.mem.u32(geometry + 0xb8);
        let colours = e.mem.u32(data + 0x28) != 0 || flag(e, base, 0x25);
        if e.mem.u32(base + POINTER_AT_DC) != 0 {
            shadowed = false;
        }
        let one = u32::from(flag_1);
        let colour = u32::from(colours);

        if flag_0f {
            let pass_enum = if flag_10 {
                0x1d0
            } else if colours {
                0x1cd + 2 * one
            } else {
                0x1cc + 2 * one
            };
            let list = e.mem.u32(base + PASSES);
            add_pass(e, list, [geometry, pass_enum, 1, 0, 0, 0, 0, 0]);
            let pass = last_pass(e, base);
            e.set(pass, RenderPass::eAccumulationHint, 6);
            e.mem.set_u32(base + LAST_STATE, state);
            return;
        }
        if e.mem.u8(base + FLAGS1) & 0x40 != 0 {
            let list = e.mem.u32(base + PASSES);
            add_pass(e, list, [geometry, 0x1d1 + one, 1, 0, 0, 0, 0, 0]);
            let pass = last_pass(e, base);
            e.set(pass, RenderPass::eAccumulationHint, 7);
        }
        let word = {
            let object = accumulator_object(e);
            e.mem.u32(object + 0xe0)
        };
        let list = e.mem.u32(base + PASSES);
        add_pass(e, list, [geometry, 0, 1, 0, 0, 0, 0, 0]);
        let pass = last_pass(e, base);
        let iterator = frame;
        e.set(pass, RenderPass::ucNumLights, 1);
        let mut light = typed_call!(
            crate::draw::FAMILY,
            0x00b7_0590,
            crate::draw::lights::first_active_light(
                e,
                crate::word_as(base),
                crate::word_as(iterator)
            )
        )
        .into_ret()
        .u32();
        while light != 0 {
            if e.mem.u8(light + 0xec) == 0 {
                let count = e.get(pass, RenderPass::ucNumLights);
                e.set(pass, RenderPass::ucNumLights, count.wrapping_add(1));
            }
            light = typed_call!(
                crate::draw::FAMILY,
                0x00b7_0680,
                crate::draw::lights::next_active_light(
                    e,
                    crate::word_as(base),
                    crate::word_as(iterator)
                )
            )
            .into_ret()
            .u32();
        }
        let count = e.get(pass, RenderPass::ucNumLights);
        if count == 0 {
            e.set(pass, RenderPass::ppSceneLights, 0);
        } else {
            if e.get(pass, RenderPass::ucMaxNumLights) < count {
                typed_call!(
                    crate::shader::FAMILY,
                    0x00ba_8c30,
                    crate::shader::pass_list::free_lights(e, crate::word_as(pass))
                );
                let count = u32::from(e.get(pass, RenderPass::ucNumLights));
                typed_call!(
                    crate::shader::FAMILY,
                    0x00ba_8c00,
                    crate::shader::pass_list::allocate_lights(
                        e,
                        crate::word_as(pass),
                        crate::word_as(count)
                    )
                );
                let count = e.get(pass, RenderPass::ucNumLights);
                e.set(pass, RenderPass::ucMaxNumLights, count);
            }
            let mut light = typed_call!(
                crate::draw::FAMILY,
                0x00b7_0590,
                crate::draw::lights::first_active_light(
                    e,
                    crate::word_as(base),
                    crate::word_as(iterator)
                )
            )
            .into_ret()
            .u32();
            let lights = e.get(pass, RenderPass::ppSceneLights);
            e.mem.set_u32(lights, word);
            let mut stored: u8 = 1;
            while light != 0 {
                if e.mem.u8(light + 0xec) == 0 {
                    let lights = e.get(pass, RenderPass::ppSceneLights);
                    e.mem.set_u32(lights + u32::from(stored) * 4, light);
                    stored = stored.wrapping_add(1);
                }
                light = typed_call!(
                    crate::draw::FAMILY,
                    0x00b7_0680,
                    crate::draw::lights::next_active_light(
                        e,
                        crate::word_as(base),
                        crate::word_as(iterator)
                    )
                )
                .into_ret()
                .u32();
            }
            e.set(pass, RenderPass::ucNumLights, stored);
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_1130,
            crate::cell_refs::model_requests::bs_shader_property_set_flag(
                e,
                crate::word_as(base),
                crate::word_as(0x1eu32),
                crate::word_as(0u32)
            )
        );
        let flag_12 = flag(e, base, 0x12);
        if let Some(pass_enum) = main_pass_enum(
            flag_12, specular, flag_1, flag_0b, flag_1c, flag_0a, has_b4, colours, shadowed,
        ) {
            e.set(pass, RenderPass::usPassEnum, pass_enum);
        }
        if let Some(hint) = blend_hint(e, base) {
            e.set(pass, RenderPass::eAccumulationHint, hint);
        } else if alpha_blend {
            let hint = if 1.0 > x87_m32(e.mem.u32(base + FADE_ALPHA)) {
                0xe
            } else {
                1
            };
            e.set(pass, RenderPass::eAccumulationHint, hint);
        } else if e.mem.u32(accumulator + 0x34) == 2 || flag(e, base, 0x22) || flag(e, base, 0x21) {
            e.set(pass, RenderPass::eAccumulationHint, 0xa);
        }

        if engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005b_f7b0,
            crate::scripts::methods::tesscriptfunctions_read_global_2(e)
        ) {
            let mut light = typed_call!(
                crate::draw::FAMILY,
                0x00b7_0590,
                crate::draw::lights::first_active_light(
                    e,
                    crate::word_as(base),
                    crate::word_as(iterator)
                )
            )
            .into_ret()
            .u32();
            while light != 0 {
                if e.mem.u8(light + 0xec) != 0 {
                    let list = e.mem.u32(base + PASSES);
                    add_pass(e, list, [geometry, 0, 0, 1, light, 0, 0, 0]);
                    let shadow = last_pass(e, base);
                    let pass_enum =
                        (if colours { 0x1c5 } else { 0x1c4 }) + 2 * crate::crt::low_half(one);
                    e.set(shadow, RenderPass::usPassEnum, pass_enum);
                    if let Some(hint) = blend_hint(e, base) {
                        e.set(shadow, RenderPass::eAccumulationHint, hint);
                    }
                }
                light = typed_call!(
                    crate::draw::FAMILY,
                    0x00b7_0680,
                    crate::draw::lights::next_active_light(
                        e,
                        crate::word_as(base),
                        crate::word_as(iterator)
                    )
                )
                .into_ret()
                .u32();
            }
        }

        let extra = e.mem.u32(base + POINTER_AT_DC);
        if extra != 0 && e.mem.u32(extra + 0x6c) != 0 {
            let list = e.mem.u32(base + PASSES);
            add_pass(e, list, [geometry, 0xe + one, 1, 0, 0, 0, 0, 0]);
            let pass = last_pass(e, base);
            e.set(pass, RenderPass::eAccumulationHint, 0xe);
        } else if (flag(e, base, 9) || 1.0 > x87_m32(e.mem.u32(base + FADE_ALPHA))) && {
            let property_state = e.mem.u32(geometry + 0x9c);
            property_state == 0 || e.mem.u8(property_state + 0x18) & 1 == 0
        } {
            let pass_enum = if colours { 0xc + one } else { 0xa + one };
            let list = e.mem.u32(base + PASSES);
            add_pass(e, list, [geometry, pass_enum, 1, 0, 0, 0, 0, 0]);
            let pass = last_pass(e, base);
            let hint = if flag(e, base, 9) { 1 } else { 0xe };
            e.set(pass, RenderPass::eAccumulationHint, hint);
            if 1.0 > x87_m32(e.mem.u32(base + FADE_ALPHA)) || 1.0 > x87_m32(e.mem.u32(base + ALPHA))
            {
                e.set(pass, RenderPass::eAccumulationHint, 0xe);
            }
        }
        if e.mem.u32(base + POINTER_AT_DC) != 0 {
            let list = e.mem.u32(base + PASSES);
            add_pass(e, list, [geometry, 0x1e0 + one, 1, 0, 0, 0, 0, 0]);
            let pass = last_pass(e, base);
            e.set(pass, RenderPass::eAccumulationHint, 1);
        }
        if flag_7 {
            let pass = if !flag_15 && flag_11 {
                let light = typed_call!(
                    crate::draw::FAMILY,
                    0x00b7_0590,
                    crate::draw::lights::first_active_light(
                        e,
                        crate::word_as(base),
                        crate::word_as(iterator)
                    )
                )
                .into_ret()
                .u32();
                let light = if light != 0 { light } else { word };
                let list = e.mem.u32(base + PASSES);
                add_pass(e, list, [geometry, 0, 0, 1, light, 0, 0, 0]);
                let pass = last_pass(e, base);
                e.set(pass, RenderPass::usPassEnum, 0x1c3);
                pass
            } else {
                let pass_enum = if flag_15 {
                    0x1be + 2 * colour
                } else if flag_1 {
                    0x1c1 + colour
                } else {
                    0x1bd + 2 * colour
                };
                let list = e.mem.u32(base + PASSES);
                add_pass(e, list, [geometry, 0, 0, 0, 0, 0, 0, 0]);
                let pass = last_pass(e, base);
                e.set(
                    pass,
                    RenderPass::usPassEnum,
                    crate::crt::low_half(pass_enum),
                );
                pass
            };
            if alpha_blend {
                e.set(pass, RenderPass::eAccumulationHint, 1);
            }
        }
        e.mem.set_u32(base + LAST_STATE, state);
    });
    e.mem.u32(base + PASSES)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00c0_58f0, lighting_render_passes(Ptr, u32, u32, u32, u32, u32, u32) -> u32)]
}
