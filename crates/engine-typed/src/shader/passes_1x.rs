//! Single-texture lighting. Builders count or append, then consume the first-pass byte.
//! The main walk also writes accumulation hints through the address returned by a builder,
//! even when the guest address is zero.
use super::{
    low8,
    passes_2x::{add_pass_to, is_black},
    FAMILY,
};
use crate::{cell_refs, crt::low_half, dispatch, draw, render};
use engine_core::prelude::*;
/// The formatter `00406d00` (`cdecl`: buffer, size, format, arguments).
const FORMAT: u32 = 0x0040_6d00;
/// `"Parent:%s,Child:%s"`.
const PARENT_CHILD_FORMAT: u32 = 0x010b_c5f4;
/// `"Parent:%s"`.
const PARENT_FORMAT: u32 = 0x010b_c5e8;
/// The one-string format at `01019f08` the code uses for the geometry's own name.
const NAME_FORMAT: u32 = 0x0101_9f08;
/// The format without arguments at `010250cc` the code uses when there is no name.
const NO_NAME_FORMAT: u32 = 0x0102_50cc;
/// `"SHADER ERROR (%s)(%08X) : no shader to handle TEXTURE_SFgVc ( texture skinned facegen
/// vertexcolors )"`.
const SKINNED_FACEGEN_ERROR_FORMAT: u32 = 0x010b_c580;

/// The `Add` call every builder makes: the pass with the first-pass byte, no lights.
fn add_pass(e: &mut Engine, this: Ptr, geometry: u32, pass: u32, first_pass: Ptr<u8>) {
    let first = u32::from(e.mem.u8(first_pass.addr()));
    let list = e.mem.u32(this.addr() + 0x3c);
    typed_call!(
        super::FAMILY,
        0x00ba_9ee0,
        super::pass_list::add(e, list, geometry, pass, first, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
}

/// Adds `pass` when `pass_count` is 1, else counts one more pass in `counter`.
fn add_or_count(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    pass: u32,
    counter: Ptr<u16>,
    pass_count: u8,
    first_pass: Ptr<u8>,
) {
    if pass_count == 1 {
        add_pass(e, this, geometry, pass, first_pass);
    } else {
        let count = e.mem.u16(counter.addr());
        e.mem.set_u16(counter.addr(), count.wrapping_add(1));
    }
}

// Typed from 00bd9e60
pub fn add_flag_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    counter: Ptr<u16>,
    pass_count: u8,
    first_pass: Ptr<u8>,
    flag: bool,
) -> u32 {
    let pass = if flag { 0x1e6 } else { 0x1e5 };
    add_or_count(e, this, geometry, pass, counter, pass_count, first_pass);
    e.mem.set_u8(first_pass.addr(), 0);
    0
}

// Typed from 00bd9f00
#[allow(clippy::too_many_arguments)]
pub fn add_alpha(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    counter: Ptr<u16>,
    pass_count: u8,
    first_pass: Ptr<u8>,
    flag: bool,
    second_flag: bool,
) -> u32 {
    let pass = if flag { 3 } else { u32::from(second_flag) + 1 };
    add_or_count(e, this, geometry, pass, counter, pass_count, first_pass);
    e.mem.set_u8(first_pass.addr(), 0);
    0
}

// Typed from 00bdac00
#[allow(clippy::too_many_arguments)]
pub fn add_texture(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    _unused_2: u32,
    counter: Ptr<u16>,
    pass_count: u8,
    first_pass: Ptr<u8>,
    flag6: bool,
    _unused_7: u32,
    flag8: bool,
    flag9: bool,
    flag10: bool,
    flag11: bool,
) -> u32 {
    let pass = if !flag6 {
        if flag10 {
            Some(0x151)
        } else if flag9 {
            Some(if flag11 { 0x14c } else { 0x14e })
        } else if flag8 {
            Some(0x14b)
        } else {
            Some(0x14a)
        }
    } else if !flag8 {
        if !flag9 {
            Some(0x14d)
        } else if flag11 {
            Some(0x152)
        } else {
            Some(0x14f)
        }
    } else if !flag9 {
        Some(0x150)
    } else {
        None
    };
    match pass {
        Some(pass) => add_or_count(e, this, geometry, pass, counter, pass_count, first_pass),
        None => e.with_stack(0x180, |e, buffers| {
            let description = buffers.addr();
            let message = description + 0x80;
            if geometry == 0 {
                e.call(FORMAT, &args![description, 0x80u32, NO_NAME_FORMAT]);
            } else {
                // NiAVObject::m_pkParent (Xbox PDB) +0x18, m_kName +0x08.
                let parent = e.mem.u32(geometry + 0x18);
                let parent_name = if parent != 0 {
                    e.mem.u32(parent + 8)
                } else {
                    0
                };
                let name = e.mem.u32(geometry + 8);
                if parent_name != 0 {
                    if name != 0 {
                        e.call(
                            FORMAT,
                            &args![description, 0x80u32, PARENT_CHILD_FORMAT, parent_name, name],
                        );
                    } else {
                        e.call(
                            FORMAT,
                            &args![description, 0x80u32, PARENT_FORMAT, parent_name],
                        );
                    }
                } else if name != 0 {
                    e.call(FORMAT, &args![description, 0x80u32, NAME_FORMAT, name]);
                } else {
                    e.call(FORMAT, &args![description, 0x80u32, NO_NAME_FORMAT]);
                }
            }
            e.call(
                FORMAT,
                &args![
                    message,
                    0xffu32,
                    SKINNED_FACEGEN_ERROR_FORMAT,
                    description,
                    geometry
                ],
            );
        }),
    }
    e.mem.set_u8(first_pass.addr(), 0);
    0
}

/// `BSShaderProperty::RenderPass::RenderPass` (`00ba8ec0`, `cdecl`: the pass, geometry, pass
/// enum, first-pass flag, light count, lights), the memory manager's allocation and the
/// colour compare `00439090` (`thiscall` on a colour, the address of another: answers a
/// byte) with the colour at `011f4998`.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const COLOR: u32 = 0x011f_4998;

/// The `Add` call with the first-pass flag 1 and the given lights (count, then up to four).
fn add_pass_lit(e: &mut Engine, list: u32, geometry: u32, pass: u32, first: u32, lights: [u32; 5]) {
    let [n, a, b, c, d] = lights;
    add_pass_to(e, list, geometry, pass, [first, n, a, b, c, d]);
}

// Typed from 00bd9540
#[allow(clippy::too_many_arguments)]
pub fn add_primary(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light: u32,
    counter: Ptr<u16>,
    count: u8,
    first: Ptr<u8>,
    a: bool,
    b: bool,
    c: bool,
    d: bool,
) -> u32 {
    let variant = (u32::from(a) << 2) | (u32::from(b) << 1) | u32::from(c);
    let kind = if variant == 0 && d {
        0x60
    } else {
        0x58 + variant
    };
    if count == 1 {
        let list = e.mem.u32(this.addr() + 0x3c);
        add_pass_lit(e, list, geometry, kind, 1, [1, light, 0, 0, 0]);
    } else {
        e.mem
            .set_u16(counter.addr(), e.mem.u16(counter.addr()).wrapping_add(1));
    }
    e.mem.set_u8(first.addr(), 0);
    0
}

// Typed from 00bd9840
#[allow(clippy::too_many_arguments)]
pub fn add_secondary(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light: u32,
    counter: Ptr<u16>,
    count: u8,
    first: Ptr<u8>,
    a: bool,
    b: bool,
    _unused: u32,
    c: bool,
) -> u32 {
    let pair = if a {
        0x12e
    } else if c {
        0x130
    } else {
        0x12c
    };
    if count == 1 {
        let flag = u32::from(e.mem.u8(first.addr()));
        let list = e.mem.u32(this.addr() + 0x3c);
        add_pass_lit(
            e,
            list,
            geometry,
            pair + u32::from(b),
            flag,
            [1, light, 0, 0, 0],
        );
    } else {
        e.mem
            .set_u16(counter.addr(), e.mem.u16(counter.addr()).wrapping_add(1));
    }
    e.mem.set_u8(first.addr(), 0);
    0
}

// Typed from 00bd9bc0
#[allow(clippy::too_many_arguments)]
pub fn add_final(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    counter: Ptr<u16>,
    count: u8,
    first: Ptr<u8>,
    a: bool,
    b: bool,
    c: bool,
) -> u32 {
    let kind = if b {
        0x256
    } else {
        0x252 + 2 * u32::from(a) + u32::from(c)
    };
    add_or_count(e, this, geometry, kind, counter, count, first);
    e.mem.set_u8(first.addr(), 0);
    0
}

// Typed from 00bd9770
#[allow(clippy::too_many_arguments)]
pub fn add_two_lights(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    first_light: u32,
    second_light: u32,
    counter: Ptr<u16>,
    pass_count: u8,
    first_pass: Ptr<u8>,
    flag: bool,
    second_flag: bool,
) -> u32 {
    let pass = if flag {
        0x7d
    } else if second_flag {
        0x7e
    } else {
        0x7c
    };
    if pass_count == 1 {
        let list = e.mem.u32(this.addr() + 0x3c);
        add_pass_lit(
            e,
            list,
            geometry,
            pass,
            1,
            [2, first_light, second_light, 0, 0],
        );
    } else {
        let count = e.mem.u16(counter.addr());
        e.mem.set_u16(counter.addr(), count.wrapping_add(1));
    }
    e.mem.set_u8(first_pass.addr(), 0);
    0
}

// Typed from 00bd99c0
#[allow(clippy::too_many_arguments)]
pub fn add_sun(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light: u32,
    counter: Ptr<u16>,
    pass_count: u8,
    first_pass: Ptr<u8>,
    flag: bool,
    second_flag: bool,
    _unused_8: u32,
    _unused_9: u32,
    _unused_10: u32,
    _unused_11: u32,
) -> u32 {
    let pass = match (flag, second_flag) {
        (false, false) => 0x154,
        (false, true) => 0x155,
        (true, false) => 0x156,
        (true, true) => 0x157,
    };
    if pass_count == 1 {
        let first = u32::from(e.mem.u8(first_pass.addr()));
        let list = e.mem.u32(this.addr() + 0x3c);
        add_pass_lit(e, list, geometry, pass, first, [1, light, 0, 0, 0]);
    } else {
        let count = e.mem.u16(counter.addr());
        e.mem.set_u16(counter.addr(), count.wrapping_add(1));
    }
    e.mem.set_u8(first_pass.addr(), 0);
    0
}

// Typed from 00bd9ac0
#[allow(clippy::too_many_arguments)]
pub fn add_environment(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    counter: Ptr<u16>,
    pass_count: u8,
    first_pass: Ptr<u8>,
    flag: bool,
    second_flag: bool,
) -> u32 {
    let pass = match (flag, second_flag) {
        (false, false) => 0x244,
        (false, true) => 0x245,
        (true, false) => 0x246,
        (true, true) => 0x247,
    };
    add_or_count(e, this, geometry, pass, counter, pass_count, first_pass);
    e.mem.set_u8(first_pass.addr(), 0);
    0
}

// Typed from 00bd9d00
pub fn add_texture_effect(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    counter: Ptr<u16>,
    pass_count: u8,
    first_pass: Ptr<u8>,
    flag: bool,
) -> u32 {
    let pass = if flag { 0x24f } else { 0x24e };
    add_or_count(e, this, geometry, pass, counter, pass_count, first_pass);
    e.mem.set_u8(first_pass.addr(), 0);
    0
}

// Typed from 00bd9da0
#[allow(clippy::too_many_arguments)]
pub fn add_refraction(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    counter: Ptr<u16>,
    pass_count: u8,
    first_pass: Ptr<u8>,
    flag: bool,
    second_flag: bool,
) -> u32 {
    let pass = if second_flag {
        0x1e4
    } else if flag {
        0x1e3
    } else {
        0x1e2
    };
    add_or_count(e, this, geometry, pass, counter, pass_count, first_pass);
    e.mem.set_u8(first_pass.addr(), 0);
    0
}

// Typed from 00bd9f90
pub fn add_extra(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    counter: Ptr<u16>,
    pass_count: u8,
    first_pass: Ptr<u8>,
    flag: bool,
) -> u32 {
    let pass = if flag { 5 } else { 4 };
    add_or_count(e, this, geometry, pass, counter, pass_count, first_pass);
    e.mem.set_u8(first_pass.addr(), 0);
    0
}

// Typed from 00bda030
pub fn add_si_block(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    _unused_2: u32,
    wanted: u8,
    flag: bool,
) -> u32 {
    if wanted == 0 {
        return 0;
    }
    let list = e.mem.u32(this.addr() + 0x4c);
    if list == 0 {
        return 0;
    }
    let pass = 0x14 + u32::from(flag);
    typed_call!(
        super::FAMILY,
        0x00ba_9ee0,
        super::pass_list::add(e, list, geometry, pass, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
    0
}

// Typed from 00bda060
pub fn add_constant_alpha(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    flag: u8,
    second_flag: u8,
) -> u32 {
    let list = e.mem.u32(this.addr() + 0x44);
    let pass = if flag != 0 {
        8
    } else {
        6 + u32::from(second_flag != 0)
    };
    typed_call!(super::FAMILY, 0x00ba_9ee0, super::pass_list::add(e, list, geometry, pass, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32); registers list, geometry, pass, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32).u32()
}

// Typed from 00bdb380
pub fn add_emittance(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    counter: Ptr<u16>,
    pass_count: u8,
    flag: u8,
    _unused_5: u32,
) -> u32 {
    let object = e.mem.u32(geometry.wrapping_add(0xa4));
    if object == 0 {
        return 0;
    }
    let differs = e.with_stack(0xc, |e, color| {
        let mut source = e.mem.u32(object.wrapping_add(0x34));
        if source == 0 {
            source = object.wrapping_add(0x28);
        }
        for k in 0..3u32 {
            let v = e.mem.u32(source.wrapping_add(4 * k));
            e.mem.set_u32(color.addr() + 4 * k, v);
        }
        typed_call!(
            cell_refs::FAMILY,
            0x0043_9090,
            cell_refs::operations::multi_bound_marker_data_differs(e, color, Ptr::new(COLOR))
        )
    });
    if !differs {
        return 0;
    }
    let list = e.mem.u32(this.addr() + 0x3c);
    let used = e.mem.u32(list.wrapping_add(0x10));
    let base = e.mem.u32(list.wrapping_add(4));
    let last = e
        .mem
        .u32(base.wrapping_add(used.wrapping_mul(4)).wrapping_sub(4));
    if last != 0 {
        e.mem.set_u8(last.wrapping_add(8), 1);
    }
    if pass_count != 1 {
        let count = e.mem.u16(counter.addr());
        e.mem.set_u16(counter.addr(), count.wrapping_add(1));
        return 0;
    }
    let pass = if flag != 0 { 0x2d7 } else { 0x2d6 };
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x10u32])
        .u32();
    if block == 0 {
        return 0;
    }
    typed_call!(super::FAMILY, 0x00ba_8ec0, super::pass_list::construct_pass(e, crate::word_as(block), geometry, crate::word_as(pass), crate::word_as(0u32), 0u8, 0u32); words block, geometry, pass, 0u32, 0u32, 0u32).addr()
}

/// The landscape globals: the shader level (`011f91c0`), the most layers drawn (`011ad828`)
/// and the byte that selects the simple landscape passes (`011f91a7`).
const SHADER_LEVEL: u32 = 0x011f_91c0;
const LANDSCAPE_LAYERS: u32 = 0x011a_d828;

/// The landscape builders' `Add`: then the new last pass of the render-pass list gets the
/// layer number plus one in its `ucExtraParam` (`+0xb`).
#[allow(clippy::too_many_arguments)]
fn add_layer_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    pass: u32,
    first: u32,
    lights: [u32; 5],
    layer: u8,
) {
    let list = e.mem.u32(this.addr() + 0x3c);
    add_pass_lit(e, list, geometry, pass, first, lights);
    let list = e.mem.u32(this.addr() + 0x3c);
    let used = e.mem.u32(list + 0x10);
    let last = e.mem.u32(
        e.mem
            .u32(list + 4)
            .wrapping_add(used.wrapping_mul(4))
            .wrapping_sub(4),
    );
    e.mem.set_u8(last.wrapping_add(0xb), layer.wrapping_add(1));
}

// Typed from 00bdaf10
#[allow(clippy::too_many_arguments)]
pub fn add_landscape(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light: u32,
    counter: Ptr<u16>,
    pass_count: u8,
    first_pass: Ptr<u8>,
    flag: bool,
) {
    let property = typed_call!(
        cell_refs::FAMILY,
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(e, geometry, 3)
    );
    let low_level = e.mem.i32(SHADER_LEVEL) <= 1;
    let setting = e.mem.u32(LANDSCAPE_LAYERS);
    let own = u32::from(e.mem.u16(this.addr() + 0xc8));
    let layers = low_half(own.min(setting));
    let count_one = |e: &mut Engine| {
        let n = e.mem.u16(counter.addr());
        e.mem.set_u16(counter.addr(), n.wrapping_add(1));
    };
    let has_texture = |e: &Engine, offset: u32, layer: u8| {
        let array = e.mem.u32(property.wrapping_add(offset));
        e.mem.u32(array.wrapping_add(u32::from(layer) * 4 + 4)) != 0
    };
    if e.mem.u8(ALLOW_EXTRA_PASSES) != 0 {
        if pass_count == 1 {
            let first = u32::from(e.mem.u8(first_pass.addr()));
            let list = e.mem.u32(this.addr() + 0x3c);
            add_pass_lit(e, list, geometry, 0x93, first, [0; 5]);
        } else {
            count_one(e);
        }
        e.mem.set_u8(first_pass.addr(), 0);
        let mut layer = 0u8;
        while u16::from(layer) < layers {
            if has_texture(e, 0xac, layer) {
                if pass_count == 1 {
                    let first = u32::from(e.mem.u8(first_pass.addr()));
                    add_layer_pass(e, this, geometry, 0x1f2, first, [0; 5], layer);
                } else {
                    count_one(e);
                }
            }
            layer = layer.wrapping_add(1);
        }
        return;
    }
    if pass_count == 1 {
        let first = u32::from(e.mem.u8(first_pass.addr()));
        let pass = if flag { 0x94 } else { 0x93 };
        let list = e.mem.u32(this.addr() + 0x3c);
        add_pass_lit(e, list, geometry, pass, first, [1, light, 0, 0, 0]);
    } else {
        count_one(e);
    }
    e.mem.set_u8(first_pass.addr(), 0);
    let glow = e.mem.u32(property.wrapping_add(0xb4));
    if e.mem.u32(glow) != 0 {
        if pass_count == 1 {
            let list = e.mem.u32(this.addr() + 0x3c);
            add_pass_lit(e, list, geometry, 0x1f1, 0, [0; 5]);
        } else {
            count_one(e);
        }
    }
    e.with_stack(8, |e, iterators| {
        let first_iterator = iterators.addr();
        let layer_iterator = first_iterator + 4;
        if low_level {
            let mut lit = typed_call!(
                draw::FAMILY,
                0x00b7_0600,
                draw::lights::first_active_non_shadow_light(e, this, Ptr::new(first_iterator))
            );
            while lit != 0 {
                if !is_black(e, lit) {
                    if pass_count == 1 {
                        let first = u32::from(e.mem.u8(first_pass.addr()));
                        let list = e.mem.u32(this.addr() + 0x3c);
                        add_pass_lit(e, list, geometry, 0x1ef, first, [1, lit, 0, 0, 0]);
                    } else {
                        count_one(e);
                    }
                }
                lit = typed_call!(
                    draw::FAMILY,
                    0x00b7_0700,
                    draw::lights::next_active_non_shadow_light(e, this, Ptr::new(first_iterator))
                );
            }
        }
        let mut layer = 0u8;
        while u16::from(layer) < layers {
            if has_texture(e, 0xac, layer) {
                if pass_count == 1 {
                    let first = u32::from(e.mem.u8(first_pass.addr()));
                    let pass = if flag { 0x1f3 } else { 0x1f2 };
                    add_layer_pass(e, this, geometry, pass, first, [1, light, 0, 0, 0], layer);
                } else {
                    count_one(e);
                }
            }
            layer = layer.wrapping_add(1);
        }
        let mut layer = 0u8;
        while u16::from(layer) < layers {
            if has_texture(e, 0xac, layer) {
                if has_texture(e, 0xb4, layer) {
                    if pass_count == 1 {
                        let first = u32::from(e.mem.u8(first_pass.addr()));
                        add_layer_pass(e, this, geometry, 0x1f4, first, [0; 5], layer);
                    } else {
                        count_one(e);
                    }
                }
                if low_level {
                    let mut lit = typed_call!(
                        draw::FAMILY,
                        0x00b7_0600,
                        draw::lights::first_active_non_shadow_light(
                            e,
                            this,
                            Ptr::new(layer_iterator)
                        )
                    );
                    while lit != 0 {
                        if !is_black(e, lit) {
                            if pass_count == 1 {
                                let first = u32::from(e.mem.u8(first_pass.addr()));
                                add_layer_pass(
                                    e,
                                    this,
                                    geometry,
                                    0x1f5,
                                    first,
                                    [1, lit, 0, 0, 0],
                                    layer,
                                );
                            } else {
                                count_one(e);
                            }
                        }
                        lit = typed_call!(
                            draw::FAMILY,
                            0x00b7_0700,
                            draw::lights::next_active_non_shadow_light(
                                e,
                                this,
                                Ptr::new(layer_iterator)
                            )
                        );
                    }
                }
            }
            layer = layer.wrapping_add(1);
        }
    });
}

// Typed from 00bda0a0
// The exe's decision tree has neighbouring arms with the same leaf (no pass); kept as it is.
#[allow(clippy::if_same_then_else)]
#[allow(clippy::too_many_arguments)]
pub fn add_unlit(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light: u32,
    counter: Ptr<u16>,
    pass_count: u8,
    first_pass: Ptr<u8>,
    f6: bool,
    f7: bool,
    f8: bool,
    f9: bool,
    f10: bool,
    f11: bool,
    f12: bool,
) -> u32 {
    let pass: Option<u32> = {
        if f6 {
            if f7 {
                if f8 {
                    if f9 {
                        if f10 {
                            if f11 {
                                None
                            } else {
                                Some(0x92)
                            }
                        } else if f11 {
                            None
                        } else {
                            Some(0x79)
                        }
                    } else if f10 {
                        if f11 {
                            Some(0x91)
                        } else {
                            Some(0x90)
                        }
                    } else if f11 {
                        Some(0x77)
                    } else {
                        Some(0x76)
                    }
                } else if f9 {
                    if f10 {
                        None
                    } else if f11 {
                        None
                    } else {
                        Some(0x78)
                    }
                } else if f10 {
                    if f11 {
                        Some(0x8e)
                    } else {
                        Some(0x8d)
                    }
                } else if f11 {
                    Some(0x75)
                } else {
                    Some(0x74)
                }
            } else if f8 {
                if f9 {
                    None
                } else if f10 {
                    if f11 {
                        Some(0x8c)
                    } else {
                        Some(0x8b)
                    }
                } else if f11 {
                    Some(0x72)
                } else {
                    Some(0x71)
                }
            } else if f9 {
                if f10 {
                    if f11 {
                        None
                    } else {
                        Some(0x8f)
                    }
                } else if f11 {
                    None
                } else {
                    Some(0x73)
                }
            } else if f10 {
                if f11 {
                    Some(0x8a)
                } else {
                    Some(0x89)
                }
            } else if f11 {
                Some(0x70)
            } else {
                Some(0x6f)
            }
        } else if f7 {
            if f8 {
                if f9 {
                    if f10 {
                        if f11 {
                            None
                        } else {
                            Some(0x88)
                        }
                    } else if f11 {
                        None
                    } else {
                        Some(0x6e)
                    }
                } else if f10 {
                    if f11 {
                        Some(0x87)
                    } else {
                        Some(0x86)
                    }
                } else if f11 {
                    Some(0x6c)
                } else {
                    Some(0x6b)
                }
            } else if f9 {
                if f10 {
                    None
                } else if f11 {
                    None
                } else {
                    Some(0x6d)
                }
            } else if f10 {
                if f11 {
                    Some(0x84)
                } else {
                    Some(0x83)
                }
            } else if f11 {
                Some(0x6a)
            } else {
                Some(0x69)
            }
        } else if f8 {
            if f9 {
                None
            } else if f10 {
                if f11 {
                    Some(0x82)
                } else {
                    Some(0x81)
                }
            } else if f11 {
                Some(0x67)
            } else {
                Some(0x66)
            }
        } else if f9 {
            if f10 {
                if f11 {
                    None
                } else {
                    Some(0x85)
                }
            } else if f11 {
                None
            } else {
                Some(0x68)
            }
        } else if f10 {
            if f11 {
                if f12 {
                    Some(0x7b)
                } else {
                    Some(0x80)
                }
            } else {
                Some(0x7f)
            }
        } else if f11 {
            if f12 {
                Some(0x7a)
            } else {
                Some(0x65)
            }
        } else {
            Some(0x64)
        }
    };
    if let Some(pass) = pass {
        if pass_count == 1 {
            let list = e.mem.u32(this.addr() + 0x3c);
            add_pass_lit(e, list, geometry, pass, 1, [1, light, 0, 0, 0]);
        } else {
            let count = e.mem.u16(counter.addr());
            e.mem.set_u16(counter.addr(), count.wrapping_add(1));
        }
    }
    e.mem.set_u8(first_pass.addr(), 0);
    0
}

const PROPERTY_TYPE_A: u32 = 0x0120_0788;
const PROPERTY_TYPE_B: u32 = 0x0120_24c8;
const PROPERTY_TYPE_C: u32 = 0x0120_07a0;
/// The globals `GetRenderPasses_1x` reads: a byte (`011f91a7`) and one (`011f9422`), the
/// flag word it compares its second word with (`010a91d4`) and the three fade distances
/// (`011f9468`, `011f9460`, `011f9458`, `float`s).
const ALLOW_EXTRA_PASSES: u32 = 0x011f_91a7;
const ENABLE_EMITTANCE: u32 = 0x011f_9422;
const PASS_FLAGS: u32 = 0x010a_91d4;
const FAR_FADE_LIMIT: u32 = 0x011f_9468;
const MID_FADE_LIMIT: u32 = 0x011f_9460;
const NEAR_FADE_LIMIT: u32 = 0x011f_9458;

/// Whether the colour at `light`'s `+0xf8` object plus `offset` compares as different from
/// the colour at `011f4998` (`00439090`).
fn light_color_differs(e: &mut Engine, light: u32, offset: u32) -> bool {
    let color = e.mem.u32(light.wrapping_add(0xf8)).wrapping_add(offset);
    typed_call!(
        cell_refs::FAMILY,
        0x0043_9090,
        cell_refs::operations::multi_bound_marker_data_differs(e, Ptr::new(color), Ptr::new(COLOR))
    )
}

/// The fade test of `GetRenderPasses_1x`: a distance `c` of 0.0 keeps the feature (the
/// `FUCOM` with 0.0 is equal), otherwise the camera distance `d` must be below it (`FCOMPP`;
/// an unordered pair counts as below).
pub(super) fn within_fade(c: f32, d: f32) -> bool {
    c == 0.0 || d.partial_cmp(&c).map_or(true, |o| o.is_lt())
}

// Typed from 00bdb4a0
#[allow(clippy::too_many_arguments)]
pub fn get_render_passes(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    pass_flags: u32,
    counter: u32,
    mode: u32,
    accumulator: u32,
    pass_count: u32,
) -> u32 {
    let base = this.addr();
    let flags0 = e.mem.u32(base + 0x20);
    let mut spec = flags0 & 1 != 0;
    let mut env = flags0 & 0x80 != 0;
    let alpha_flag = flags0 & 2 != 0;
    let f20 = flags0 & 1 != 0;
    let mut f35 = flags0 & 0x20 != 0 || mode == 3;
    let f18 = e.mem.u32(e.mem.u32(base + 0xb4)) != 0;
    let f14 = flags0 & 0x400 != 0;
    let model = e.mem.u32(geometry.wrapping_add(0xb8));
    let f1c = e.mem.u32(model.wrapping_add(0x28)) != 0 || e.mem.u8(base + 0x24) & 0x20 != 0;
    let f2c = !typed_call!(
        dispatch::FAMILY,
        0x0065_3290,
        dispatch::scene::cast(e, this, PROPERTY_TYPE_A)
    )
    .is_null();
    let f2e = !typed_call!(
        dispatch::FAMILY,
        0x0065_3290,
        dispatch::scene::cast(e, this, PROPERTY_TYPE_B)
    )
    .is_null();
    let f2d = !typed_call!(
        dispatch::FAMILY,
        0x0065_3290,
        dispatch::scene::cast(e, this, PROPERTY_TYPE_C)
    )
    .is_null();
    let flags0 = e.mem.u32(base + 0x20);
    let f33 = flags0 & 0x4000 != 0;
    let f2f = flags0 & 0x8000 != 0;
    let f4 = flags0 & 0x10000 != 0;
    let mode_byte = flags0 & 0x200 != 0;
    let f32 = flags0 & 0x10_0000 == 0 || e.mem.u8(ALLOW_EXTRA_PASSES) != 0;
    let f8 = flags0 & 0x4_0000 != 0;
    let f30 = flags0 & 0x400_0000 != 0 || flags0 & 0x800_0000 != 0;
    let skin = e.mem.u32(geometry.wrapping_add(0x9c));
    let f31 = if e.mem.u8(skin.wrapping_add(0x18)) & 1 != 0 {
        false
    } else if e.mem.u32(accumulator.wrapping_add(0x34)) == 2 {
        true
    } else {
        let flags1 = e.mem.u32(base + 0x24);
        flags1 & 4 != 0 || flags1 & 2 != 0
    };
    let alpha = typed_call!(
        cell_refs::FAMILY,
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(e, geometry, 0)
    );
    let f24 = alpha != 0 && (e.mem.u16(alpha + 0x18) >> 9) & 1 != 0;
    let f10 = if alpha != 0 && e.mem.u8(alpha + 0x18) & 1 != 0 {
        true
    } else {
        1.0 > e.mem.f32(base + 0x28)
    };
    let mut bl = spec;
    let distance = e.mem.f32(base + 0x34);
    if e.mem.u32(base + 0x20) & 0x2_0000 != 0 {
        let c = e.mem.f32(FAR_FADE_LIMIT);
        bl = false;
        env = within_fade(c, distance);
        spec = false;
    } else {
        let c = e.mem.f32(MID_FADE_LIMIT);
        if !within_fade(c, distance) {
            env = false;
        }
    }
    let c = e.mem.f32(NEAR_FADE_LIMIT);
    if !within_fade(c, distance) {
        bl = false;
        spec = false;
    }
    let shader_accumulator = typed_call!(
        render::FAMILY,
        0x00b4_f5c0,
        render::passes::shader_accumulator(e)
    );
    let sun = e.mem.u32(
        e.mem
            .u32(shader_accumulator.wrapping_add(0x194))
            .wrapping_add(0xe0),
    );
    let sun_specular = bl && light_color_differs(e, sun, 0xe0);
    let b = |v: bool| u32::from(v);
    e.with_stack(0xc, |e, slots| {
        let alpha_first = Ptr::<u8>::new(slots.addr());
        let first = Ptr::<u8>::new(slots.addr() + 4);
        let iterator = slots.addr() + 8;
        let counter_ptr = Ptr::<u16>::new(counter);
        let count = low8(pass_count);
        if f10 {
            e.mem.set_u8(alpha_first.addr(), 1);
            if mode_byte {
                typed_call!(
                    FAMILY,
                    0x00bd_9f00,
                    add_alpha(
                        e,
                        this,
                        geometry,
                        counter_ptr,
                        count,
                        alpha_first,
                        alpha_flag,
                        f24
                    )
                );
                spec = false;
            }
            f35 = true;
        }
        e.mem.set_u8(first.addr(), 1);
        if f2f || f4 {
            let r = typed_call!(
                FAMILY,
                0x00bd_9da0,
                add_refraction(e, this, geometry, counter_ptr, count, first, alpha_flag, f4)
            );
            // The exe stores 6 at address 6 here (its builder answers 0, folded into a
            // constant address): a null-pointer write.
            e.mem.set_u8(6, 6);
            return r;
        }
        if e.mem.u8(base + 0x24) & 0x40 != 0 {
            let r = typed_call!(
                FAMILY,
                0x00bd_9e60,
                add_flag_pass(e, this, geometry, counter_ptr, count, first, alpha_flag)
            );
            e.mem.set_u8(r.wrapping_add(6), 7);
        }
        let lights = low_half(typed_call!(
            draw::FAMILY,
            0x00b7_07d0,
            draw::lights::active_non_shadow_light_count(e, this)
        ));
        // Same order as the exe: the pass-flags word is read only when f32 is set and f35 is not.
        let unlit_or_lit = f32 && (f35 || pass_flags == e.mem.u32(PASS_FLAGS));
        if unlit_or_lit && !f35 && f33 {
            // Straight to the landscape passes.
            landscape_and_rest(
                e, this, geometry, pass_flags, counter, pass_count, first, sun, f35, alpha_flag,
                f2c, f10, f18,
            );
        } else if unlit_or_lit {
            if lights >= 1 && !f35 {
                e.mem.set_u32(iterator, 0);
                let mut light = typed_call!(
                    draw::FAMILY,
                    0x00b7_0600,
                    draw::lights::first_active_non_shadow_light(e, this, Ptr::new(iterator))
                );
                if !f24 && !alpha_flag && !f18 {
                    typed_call!(
                        FAMILY,
                        0x00bd_9770,
                        add_two_lights(
                            e,
                            this,
                            geometry,
                            sun,
                            light,
                            counter_ptr,
                            count,
                            first,
                            false,
                            f2c
                        )
                    );
                } else {
                    if pass_flags & 1 != 0 {
                        typed_call!(
                            FAMILY, 0x00bd_9540,
                            add_primary(
                                e, this, geometry, sun, Ptr::new(counter),
                                crate::word_as(pass_count), first, alpha_flag, f24, f18, f2c
                            );
                            words this, geometry, sun, counter, pass_count, first,
                                u32::from(alpha_flag), u32::from(f24), u32::from(f18),
                                u32::from(f2c)
                        );
                    }
                    if light_color_differs(e, sun, 0xd4) {
                        typed_call!(
                            FAMILY, 0x00bd_9840,
                            add_secondary(
                                e, this, geometry, sun, Ptr::new(counter),
                                crate::word_as(pass_count), first, alpha_flag,
                                crate::word_as(0u32), 0u32, f2c
                            );
                            words this, geometry, sun, counter, pass_count, first,
                                u32::from(alpha_flag), 0u32, 0u32, u32::from(f2c)
                        );
                    }
                    if light_color_differs(e, light, 0xd4) {
                        typed_call!(
                            FAMILY, 0x00bd_9840,
                            add_secondary(
                                e, this, geometry, light, Ptr::new(counter),
                                crate::word_as(pass_count), first, alpha_flag,
                                crate::word_as(1u32), 0u32, f2c
                            );
                            words this, geometry, light, counter, pass_count, first,
                                u32::from(alpha_flag), 1u32, 0u32, u32::from(f2c)
                        );
                    }
                }
                light = typed_call!(
                    draw::FAMILY,
                    0x00b7_0700,
                    draw::lights::next_active_non_shadow_light(e, this, Ptr::new(iterator))
                );
                while light != 0 {
                    if light_color_differs(e, light, 0xd4) {
                        typed_call!(
                            FAMILY, 0x00bd_9840,
                            add_secondary(
                                e, this, geometry, light, Ptr::new(counter),
                                crate::word_as(pass_count), first, alpha_flag,
                                crate::word_as(1u32), 0u32, f2c
                            );
                            words this, geometry, light, counter, pass_count, first,
                                u32::from(alpha_flag), 1u32, 0u32, u32::from(f2c)
                        );
                    }
                    light = typed_call!(
                        draw::FAMILY,
                        0x00b7_0700,
                        draw::lights::next_active_non_shadow_light(e, this, Ptr::new(iterator))
                    );
                }
                typed_call!(
                    FAMILY,
                    0x00bd_ac00,
                    add_texture(
                        e,
                        this,
                        geometry,
                        sun,
                        counter_ptr,
                        count,
                        first,
                        alpha_flag,
                        0,
                        f14,
                        f1c,
                        f2c,
                        f8
                    )
                );
                if spec {
                    let mut light = typed_call!(
                        draw::FAMILY,
                        0x00b7_0600,
                        draw::lights::first_active_non_shadow_light(e, this, Ptr::new(iterator))
                    );
                    if sun_specular && light_color_differs(e, sun, 0xd4) {
                        typed_call!(
                            FAMILY,
                            0x00bd_99c0,
                            add_sun(
                                e,
                                this,
                                geometry,
                                sun,
                                counter_ptr,
                                count,
                                first,
                                alpha_flag,
                                false,
                                0,
                                b(f20),
                                0,
                                b(f2c)
                            )
                        );
                    } else {
                        typed_call!(
                            FAMILY,
                            0x00bd_99c0,
                            add_sun(
                                e,
                                this,
                                geometry,
                                light,
                                counter_ptr,
                                count,
                                first,
                                alpha_flag,
                                true,
                                0,
                                b(f20),
                                0,
                                b(f2c)
                            )
                        );
                        light = typed_call!(
                            draw::FAMILY,
                            0x00b7_0700,
                            draw::lights::next_active_non_shadow_light(e, this, Ptr::new(iterator))
                        );
                    }
                    while light != 0 {
                        if light_color_differs(e, light, 0xd4) {
                            typed_call!(
                                FAMILY,
                                0x00bd_99c0,
                                add_sun(
                                    e,
                                    this,
                                    geometry,
                                    light,
                                    counter_ptr,
                                    count,
                                    first,
                                    alpha_flag,
                                    true,
                                    0,
                                    b(f20),
                                    0,
                                    b(f2c)
                                )
                            );
                        }
                        light = typed_call!(
                            draw::FAMILY,
                            0x00b7_0700,
                            draw::lights::next_active_non_shadow_light(e, this, Ptr::new(iterator))
                        );
                    }
                }
            } else {
                // No light (or the alpha passes were made): the unlit passes.
                let skip_unlit = lights < 1 && !f35 && sun_specular;
                if !skip_unlit && !f2e && !f2d {
                    typed_call!(
                        FAMILY,
                        0x00bd_a0a0,
                        add_unlit(
                            e,
                            this,
                            geometry,
                            sun,
                            counter_ptr,
                            count,
                            first,
                            alpha_flag,
                            f24,
                            f18,
                            f14,
                            true,
                            f1c,
                            f2c
                        )
                    );
                    f35 = true;
                } else {
                    typed_call!(
                        FAMILY,
                        0x00bd_a0a0,
                        add_unlit(
                            e,
                            this,
                            geometry,
                            sun,
                            counter_ptr,
                            count,
                            first,
                            alpha_flag,
                            f24,
                            f18,
                            f14,
                            false,
                            f1c,
                            f2c
                        )
                    );
                }
                if sun_specular && !f35 {
                    typed_call!(
                        FAMILY,
                        0x00bd_99c0,
                        add_sun(
                            e,
                            this,
                            geometry,
                            sun,
                            counter_ptr,
                            count,
                            first,
                            alpha_flag,
                            false,
                            0,
                            b(f20),
                            0,
                            b(f2c)
                        )
                    );
                }
            }
            if env {
                typed_call!(
                    FAMILY,
                    0x00bd_9ac0,
                    add_environment(
                        e,
                        this,
                        geometry,
                        counter_ptr,
                        count,
                        first,
                        alpha_flag,
                        f1c
                    )
                );
            }
            if f33 {
                typed_call!(
                    FAMILY,
                    0x00bd_af10,
                    add_landscape(e, this, geometry, sun, counter_ptr, count, first, false)
                );
            }
            rest_passes(
                e, this, geometry, pass_flags, counter, pass_count, first, f35, alpha_flag, f2c,
                f10, f18,
            );
        } else if f33 {
            landscape_and_rest(
                e, this, geometry, pass_flags, counter, pass_count, first, sun, f35, alpha_flag,
                f2c, f10, f18,
            );
        } else {
            e.mem.set_u8(first.addr(), 1);
            if pass_flags & 1 != 0 {
                typed_call!(
                    FAMILY, 0x00bd_9540,
                    add_primary(
                        e, this, geometry, sun, Ptr::new(counter), crate::word_as(pass_count),
                        first, alpha_flag, f24, f18, f2c
                    );
                    words this, geometry, sun, counter, pass_count, first, u32::from(alpha_flag),
                        u32::from(f24), u32::from(f18), u32::from(f2c)
                );
            }
            if pass_flags & 2 != 0 {
                if light_color_differs(e, sun, 0xd4) {
                    typed_call!(
                        FAMILY, 0x00bd_9840,
                        add_secondary(
                            e, this, geometry, sun, Ptr::new(counter),
                            crate::word_as(pass_count), first, alpha_flag, crate::word_as(0u32),
                            0u32, f2c
                        );
                        words this, geometry, sun, counter, pass_count, first,
                            u32::from(alpha_flag), 0u32, 0u32, u32::from(f2c)
                    );
                }
                e.mem.set_u32(iterator, 0);
                let mut light = typed_call!(
                    draw::FAMILY,
                    0x00b7_0600,
                    draw::lights::first_active_non_shadow_light(e, this, Ptr::new(iterator))
                );
                while light != 0 {
                    if light_color_differs(e, light, 0xd4) {
                        typed_call!(
                            FAMILY, 0x00bd_9840,
                            add_secondary(
                                e, this, geometry, light, Ptr::new(counter),
                                crate::word_as(pass_count), first, alpha_flag,
                                crate::word_as(1u32), 0u32, f2c
                            );
                            words this, geometry, light, counter, pass_count, first,
                                u32::from(alpha_flag), 1u32, 0u32, u32::from(f2c)
                        );
                    }
                    light = typed_call!(
                        draw::FAMILY,
                        0x00b7_0700,
                        draw::lights::next_active_non_shadow_light(e, this, Ptr::new(iterator))
                    );
                }
            }
            if pass_flags & 4 != 0 {
                typed_call!(
                    FAMILY,
                    0x00bd_ac00,
                    add_texture(
                        e,
                        this,
                        geometry,
                        sun,
                        counter_ptr,
                        count,
                        first,
                        alpha_flag,
                        0,
                        f14,
                        f1c,
                        f2c,
                        f8
                    )
                );
            }
            if spec && pass_flags & 8 != 0 {
                e.mem.set_u32(iterator, 0);
                let mut light = typed_call!(
                    draw::FAMILY,
                    0x00b7_0600,
                    draw::lights::first_active_non_shadow_light(e, this, Ptr::new(iterator))
                );
                if sun_specular && light_color_differs(e, sun, 0xd4) {
                    typed_call!(
                        FAMILY,
                        0x00bd_99c0,
                        add_sun(
                            e,
                            this,
                            geometry,
                            sun,
                            counter_ptr,
                            count,
                            first,
                            alpha_flag,
                            false,
                            0,
                            b(f20),
                            0,
                            b(f2c)
                        )
                    );
                    e.mem.set_u8(first.addr(), 0);
                } else if light != 0 && light_color_differs(e, light, 0xd4) {
                    typed_call!(
                        FAMILY,
                        0x00bd_99c0,
                        add_sun(
                            e,
                            this,
                            geometry,
                            light,
                            counter_ptr,
                            count,
                            first,
                            alpha_flag,
                            true,
                            0,
                            b(f20),
                            0,
                            b(f2c)
                        )
                    );
                    light = typed_call!(
                        draw::FAMILY,
                        0x00b7_0700,
                        draw::lights::next_active_non_shadow_light(e, this, Ptr::new(iterator))
                    );
                }
                while light != 0 {
                    if light_color_differs(e, light, 0xd4) {
                        typed_call!(
                            FAMILY,
                            0x00bd_99c0,
                            add_sun(
                                e,
                                this,
                                geometry,
                                light,
                                counter_ptr,
                                count,
                                first,
                                alpha_flag,
                                true,
                                0,
                                b(f20),
                                0,
                                b(f2c)
                            )
                        );
                    }
                    light = typed_call!(
                        draw::FAMILY,
                        0x00b7_0700,
                        draw::lights::next_active_non_shadow_light(e, this, Ptr::new(iterator))
                    );
                }
            }
            if env && pass_flags & 8 != 0 {
                typed_call!(
                    FAMILY,
                    0x00bd_9ac0,
                    add_environment(
                        e,
                        this,
                        geometry,
                        counter_ptr,
                        count,
                        first,
                        alpha_flag,
                        f1c
                    )
                );
            }
            rest_passes(
                e, this, geometry, pass_flags, counter, pass_count, first, f35, alpha_flag, f2c,
                f10, f18,
            );
        }
        let hint: u8 = if f31 {
            0xa
        } else if f30 {
            if e.mem.u32(base + 0x24) & 0x20_0000 != 0 {
                1
            } else {
                4
            }
        } else if f10 {
            1
        } else {
            0
        };
        let mut index = 0u32;
        let mut list = e.mem.u32(base + 0x3c);
        while index < e.mem.u32(list + 0x10) {
            let pass = e
                .mem
                .u32(e.mem.u32(list + 4).wrapping_add(index.wrapping_mul(4)));
            if e.mem.u8(pass.wrapping_add(6)) == 0 {
                e.mem.set_u8(pass.wrapping_add(6), hint);
            }
            list = e.mem.u32(base + 0x3c);
            index += 1;
        }
        list
    })
}

/// `GetRenderPasses_1x`'s landscape entry (its `00bdba92`): the landscape passes and the rest.
#[allow(clippy::too_many_arguments)]
fn landscape_and_rest(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    pass_flags: u32,
    counter: u32,
    pass_count: u32,
    first: Ptr<u8>,
    sun: u32,
    f35: bool,
    alpha_flag: bool,
    f2c: bool,
    f10: bool,
    f18: bool,
) {
    typed_call!(
        FAMILY,
        0x00bd_af10,
        add_landscape(
            e,
            this,
            geometry,
            sun,
            Ptr::new(counter),
            low8(pass_count),
            first,
            false
        )
    );
    rest_passes(
        e, this, geometry, pass_flags, counter, pass_count, first, f35, alpha_flag, f2c, f10, f18,
    );
}

/// `GetRenderPasses_1x`'s common tail (its `00bdbaac`): `00bd9bc0` when the flag word is the
/// one at `010a91d4` and the alpha passes were not made; the texture effect passes with
/// texture effect data (`+0xdc`; [`add_extra`] first when its `+0x6c` is set), each answer
/// getting 1 at its `+6` as the exe stores it; and the emittance pass ([`add_emittance`]) when
/// the byte at `011f9422` and bit 0 of the flag word are set.
#[allow(clippy::too_many_arguments)]
fn rest_passes(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    pass_flags: u32,
    counter: u32,
    pass_count: u32,
    first: Ptr<u8>,
    f35: bool,
    alpha_flag: bool,
    f2c: bool,
    f10: bool,
    f18: bool,
) {
    let counter_ptr = Ptr::<u16>::new(counter);
    let count = low8(pass_count);
    if pass_flags == e.mem.u32(PASS_FLAGS) && !f35 {
        typed_call!(
            FAMILY, 0x00bd_9bc0,
            add_final(
                e, this, geometry, Ptr::new(counter), crate::word_as(pass_count), first,
                alpha_flag, f2c, f10
            );
            words this, geometry, counter, pass_count, first, u32::from(alpha_flag),
                u32::from(f2c), u32::from(f10)
        );
    }
    let data = e.mem.u32(this.addr() + 0xdc);
    if data != 0 {
        if e.mem.u32(data + 0x6c) != 0 {
            let r = typed_call!(
                FAMILY,
                0x00bd_9f90,
                add_extra(e, this, geometry, counter_ptr, count, first, alpha_flag)
            );
            e.mem.set_u8(r.wrapping_add(6), 1);
        }
        let r = typed_call!(
            FAMILY,
            0x00bd_9d00,
            add_texture_effect(e, this, geometry, counter_ptr, count, first, alpha_flag)
        );
        e.mem.set_u8(r.wrapping_add(6), 1);
    }
    if e.mem.u8(ENABLE_EMITTANCE) != 0 && pass_flags & 1 != 0 {
        typed_call!(
            FAMILY,
            0x00bd_b380,
            add_emittance(
                e,
                this,
                geometry,
                counter_ptr,
                count,
                u8::from(alpha_flag),
                u32::from(f18)
            )
        );
    }
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00bd_9540,
            add_primary(Ptr, u32, u32, Ptr<u16>, u8, Ptr<u8>, bool, bool, bool, bool) -> u32
        ),
        entry!(
            0x00bd_9840,
            add_secondary(Ptr, u32, u32, Ptr<u16>, u8, Ptr<u8>, bool, bool, u32, bool) -> u32
        ),
        entry!(
            0x00bd_9bc0,
            add_final(Ptr, u32, Ptr<u16>, u8, Ptr<u8>, bool, bool, bool) -> u32
        ),
        entry!(
            0x00bd_9e60,
            add_flag_pass(Ptr, u32, Ptr<u16>, u8, Ptr<u8>, bool) -> u32
        ),
        entry!(
            0x00bd_9f00,
            add_alpha(Ptr, u32, Ptr<u16>, u8, Ptr<u8>, bool, bool) -> u32
        ),
        entry!(
            0x00bd_ac00,
            add_texture(
                Ptr,
                u32,
                u32,
                Ptr<u16>,
                u8,
                Ptr<u8>,
                bool,
                u32,
                bool,
                bool,
                bool,
                bool,
            ) -> u32
        ),
        entry!(
            0x00bd_9770,
            add_two_lights(Ptr, u32, u32, u32, Ptr<u16>, u8, Ptr<u8>, bool, bool) -> u32
        ),
        entry!(
            0x00bd_99c0,
            add_sun(Ptr, u32, u32, Ptr<u16>, u8, Ptr<u8>, bool, bool, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00bd_9ac0,
            add_environment(Ptr, u32, Ptr<u16>, u8, Ptr<u8>, bool, bool) -> u32
        ),
        entry!(
            0x00bd_9d00,
            add_texture_effect(Ptr, u32, Ptr<u16>, u8, Ptr<u8>, bool) -> u32
        ),
        entry!(
            0x00bd_9da0,
            add_refraction(Ptr, u32, Ptr<u16>, u8, Ptr<u8>, bool, bool) -> u32
        ),
        entry!(
            0x00bd_9f90,
            add_extra(Ptr, u32, Ptr<u16>, u8, Ptr<u8>, bool) -> u32
        ),
        entry!(
            0x00bd_a030,
            add_si_block(Ptr, u32, u32, u8, bool) -> u32
        ),
        entry!(
            0x00bd_a060,
            add_constant_alpha(Ptr, u32, u8, u8) -> u32
        ),
        entry!(
            0x00bd_a0a0,
            add_unlit(
                Ptr,
                u32,
                u32,
                Ptr<u16>,
                u8,
                Ptr<u8>,
                bool,
                bool,
                bool,
                bool,
                bool,
                bool,
                bool,
            ) -> u32
        ),
        entry!(
            0x00bd_af10,
            add_landscape(Ptr, u32, u32, Ptr<u16>, u8, Ptr<u8>, bool)
        ),
        entry!(
            0x00bd_b380,
            add_emittance(Ptr, u32, Ptr<u16>, u8, u8, u32) -> u32
        ),
        entry!(
            0x00bd_b4a0,
            get_render_passes(
                Ptr,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> u32
        ),
    ]
}
