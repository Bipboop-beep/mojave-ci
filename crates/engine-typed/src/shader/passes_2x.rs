//! Two-texture lighting passes. The pass selectors consume low bytes, but their
//! callers pass full words from overlapping stack slots. Keep the frame in guest
//! memory so the light iterators and pass flags alias those words on both routes.

use super::{low8, FAMILY};
use crate::scripts;
use crate::{cell_refs, dispatch, draw, render};
use engine_core::prelude::*;
use engine_core::x87;

/// `BSShaderProperty::RenderPassArray::Add` (`00ba9ee0`, `thiscall` on a
/// pass list, eight words: geometry, pass enum, first-pass flag, light
/// count, four lights).
const RENDER_PASS_ARRAY_ADD: u32 = 0x00ba_9ee0;
/// `BSShaderProperty::pRenderPassList` (Xbox PDB) +0x3C and
/// `pDepthMapRenderPassList` +0x40.
const PASSES: u32 = 0x3c;
const DEPTH_PASSES: u32 = 0x40;
/// `BSShaderPPLightingProperty::AddTexturePass_1x` (`00bdac00`, `thiscall`,
/// eleven words).
const ADD_TEXTURE_PASS_1X: u32 = 0x00bd_ac00;
/// The RGB equality test.
const COLOUR_COMPARE_004390C0: u32 = 0x0043_90c0;
/// The black colour (`011f4998`: three `float`s) the light colours are
/// compared with, and the byte at `011ad80d` that enables the material
/// variants.
const BLACK: u32 = 0x011f_4998;
const MATERIAL_VARIANTS_011AD80D: u32 = 0x011a_d80d;
/// The pass's light-array helpers (`00ba8c30` frees, `00ba8c00` allocates
/// for a count).
const PASS_FREE_LIGHTS: u32 = 0x00ba_8c30;
const PASS_ALLOCATE_LIGHTS: u32 = 0x00ba_8c00;

/// What a pass table chose: a pass enum to add, the skipped-pass count to
/// raise, or neither (the exe's jump past the count).
enum Pick {
    Pass(u32),
    Count,
    Skip,
}

/// A table leaf: the pass when the pass word's low byte is 1, else counted.
fn leaf(one: u32, pass: u32) -> Pick {
    if low8(one) == 1 {
        Pick::Pass(pass)
    } else {
        Pick::Count
    }
}

/// `RenderPassArray::Add` on the property's main list.
fn add_pass(e: &mut Engine, this: Ptr, words: [u32; 8]) {
    let list = e.mem.u32(this.addr() + PASSES);
    let [geometry, kind, first, n, a, b, c, d] = words;
    add_pass_to(e, list, geometry, kind, [first, n, a, b, c, d]);
}

/// The tail the table functions share: the chosen pass added (with the
/// words `words` makes of its enum), or the `u16` at `count` raised; then
/// the byte at `flag` cleared. Answers 0.
fn finish(
    e: &mut Engine,
    this: Ptr,
    pick: Pick,
    words: impl FnOnce(u32) -> [u32; 8],
    count: u32,
    flag: u32,
) -> u32 {
    match pick {
        Pick::Pass(pass) => add_pass(e, this, words(pass)),
        Pick::Count => {
            let value = e.mem.u16(count);
            e.mem.set_u16(count, value.wrapping_add(1));
        }
        Pick::Skip => {}
    }
    e.mem.set_u8(flag, 0);
    0
}

/// The byte argument as the exe tests it (`CMP byte ptr [..], 0`).
fn on(word: u32) -> bool {
    low8(word) != 0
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
/// `011f4998` (`FUCOMPP` on each component, `TEST AH,0x44`: equal).
fn is_black(e: &Engine, light: u32) -> bool {
    let colour = e.mem.u32(light + 0xf8) + 0xd4;
    (0..3).all(|i| e.global::<f32>(BLACK + 4 * i) == e.mem.f32(colour + 4 * i))
}

/// The material test the variant passes share: the variants enabled
/// (`011ad80d`), the geometry's material (+0xA4) absent or its colour (+0x34,
/// or the material's own colour at +0x28) equal to black (`004390c0`).
fn material_is_black(e: &mut Engine, geometry: u32) -> bool {
    if e.global::<u8>(MATERIAL_VARIANTS_011AD80D) == 0 {
        return false;
    }
    let material = e.mem.u32(geometry + 0xa4);
    if material == 0 {
        return true;
    }
    let mut colour = e.mem.u32(material + 0x34);
    if colour == 0 {
        colour = material + 0x28;
    }
    e.call(COLOUR_COMPARE_004390C0, &args![colour, BLACK])
        .bool()
}

/// `1.0 > value` as `FLD1; FCOMP [value]; TEST AH,0x41; JZ` tests it.
fn below_one(e: &Engine, addr: u32) -> bool {
    1.0 > e.mem.f32(addr)
}

// Typed from 00bdbf60
/// `BSShaderPPLightingProperty::AddEnvmapPass_2x` (Xbox PDB): `thiscall`,
/// nine words. With the pass word `one` at 1, adds pass 0x249 (`toggle`
/// set), 0x24B (`second` set), 0x24A (`third` set: no light) or 0x248, with
/// the byte at `first_pass` as the first-pass flag and one light
/// (`light_override`, or `light` when that is 0); otherwise raises the `u16`
/// at `count`. Answers 0.
#[allow(clippy::too_many_arguments)]
pub fn add_envmap_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light: u32,
    light_override: u32,
    count: u32,
    one: u32,
    first_pass: u32,
    toggle: u32,
    second: u32,
    third: u32,
) -> u32 {
    let chosen = if light_override != 0 {
        light_override
    } else {
        light
    };
    if low8(one) != 1 {
        let value = e.mem.u16(count);
        e.mem.set_u16(count, value.wrapping_add(1));
        return 0;
    }
    let first = u32::from(e.mem.u8(first_pass));
    let words = if on(toggle) {
        [geometry, 0x249, first, 1, chosen, 0, 0, 0]
    } else if on(second) {
        [geometry, 0x24b, first, 1, chosen, 0, 0, 0]
    } else if on(third) {
        [geometry, 0x24a, first, 0, 0, 0, 0, 0]
    } else {
        [geometry, 0x248, first, 1, chosen, 0, 0, 0]
    };
    add_pass(e, this, words);
    0
}

// Typed from 00bdc530
/// Unnamed (engine map unit `bsshaderpplightingproperty_passes_2x.cpp`):
/// `thiscall`, fourteen words. A pass table of three lights (passes 0xE9 to
/// 0xFA, first pass, `(light0, light1, light2)`) chosen by the byte flags
/// `f8` to `f14` (`f11` is not read); with `one` not 1, or a combination
/// without a pass, the `u16` at `count` is raised (some combinations skip
/// both). Clears the byte at `flag`; answers 0.
#[allow(clippy::too_many_arguments)]
pub fn add_three_lights(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light0: u32,
    light1: u32,
    light2: u32,
    count: u32,
    one: u32,
    flag: u32,
    f8: u32,
    f9: u32,
    f10: u32,
    _unused_11: u32,
    f12: u32,
    f13: u32,
    f14: u32,
) -> u32 {
    let l = |pass| leaf(one, pass);
    let pick = if !on(f8) {
        if !on(f9) {
            if !on(f10) {
                if !on(f13) {
                    if !on(f12) {
                        if !on(f14) {
                            l(0xe9)
                        } else {
                            l(0xf1)
                        }
                    } else if !on(f14) {
                        l(0xf2)
                    } else {
                        l(0xfa)
                    }
                } else if !on(f12) {
                    l(0xeb)
                } else {
                    l(0xf4)
                }
            } else if !on(f12) {
                l(0xed)
            } else {
                l(0xf6)
            }
        } else if on(f10) {
            Pick::Skip
        } else if !on(f13) {
            if !on(f12) {
                l(0xea)
            } else {
                l(0xf3)
            }
        } else if !on(f12) {
            l(0xec)
        } else {
            l(0xf5)
        }
    } else if !on(f9) {
        if !on(f10) {
            if on(f13) {
                Pick::Skip
            } else if !on(f12) {
                l(0xee)
            } else {
                l(0xf7)
            }
        } else if !on(f12) {
            l(0xf0)
        } else {
            l(0xf9)
        }
    } else if on(f10) || on(f13) {
        Pick::Skip
    } else if !on(f12) {
        l(0xef)
    } else {
        l(0xf8)
    };
    finish(
        e,
        this,
        pick,
        |pass| [geometry, pass, 1, 3, light0, light1, light2, 0],
        count,
        flag,
    )
}

// Typed from 00bdca60
/// `BSShaderPPLightingProperty::AddAmbDiffTex2Pass_2x` (Xbox PDB):
/// `thiscall`, fourteen words. A pass table of two lights (passes 0x116 to
/// 0x12B, first pass, `(light0, light1)`) chosen by the byte flags `f7`,
/// `f8`, `f9`, `f11` to `f14` (`f10` is not read); otherwise the `u16` at
/// `count` is raised (some combinations skip both). Clears the byte at
/// `flag`; answers 0.
#[allow(clippy::too_many_arguments)]
pub fn add_amb_diff_tex2_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light0: u32,
    light1: u32,
    count: u32,
    one: u32,
    flag: u32,
    f7: u32,
    f8: u32,
    f9: u32,
    _unused_10: u32,
    f11: u32,
    f12: u32,
    f13: u32,
    f14: u32,
) -> u32 {
    let l = |pass| leaf(one, pass);
    let pick = if !on(f7) {
        if !on(f8) {
            if !on(f9) {
                if !on(f12) {
                    if !on(f11) {
                        if !on(f13) {
                            if !on(f14) {
                                l(0x116)
                            } else {
                                l(0x11b)
                            }
                        } else {
                            l(0x11f)
                        }
                    } else if !on(f13) {
                        if !on(f14) {
                            l(0x121)
                        } else {
                            l(0x126)
                        }
                    } else {
                        l(0x12a)
                    }
                } else if !on(f11) {
                    l(0x119)
                } else {
                    l(0x124)
                }
            } else if !on(f11) {
                l(0x118)
            } else {
                l(0x123)
            }
        } else if on(f9) {
            Pick::Skip
        } else if !on(f12) {
            if !on(f11) {
                l(0x117)
            } else {
                l(0x122)
            }
        } else if !on(f11) {
            l(0x11a)
        } else {
            l(0x125)
        }
    } else if !on(f8) {
        if !on(f9) {
            if on(f12) {
                Pick::Skip
            } else if !on(f11) {
                if !on(f14) {
                    l(0x11c)
                } else {
                    l(0x120)
                }
            } else if !on(f14) {
                l(0x127)
            } else {
                l(0x12b)
            }
        } else if !on(f11) {
            l(0x11e)
        } else {
            l(0x129)
        }
    } else if on(f9) || on(f12) {
        Pick::Skip
    } else if !on(f11) {
        l(0x11d)
    } else {
        l(0x128)
    };
    finish(
        e,
        this,
        pick,
        |pass| [geometry, pass, 1, 2, light0, light1, 0, 0],
        count,
        flag,
    )
}

// Typed from 00bdd050
/// `BSShaderPPLightingProperty::AddAmbDiffTexSpecularPass_2x` (Xbox PDB):
/// `thiscall`, thirteen words. A pass table of one light (passes 0x95 to
/// 0xAA, first pass) chosen by the byte flags `f6`, `f7`, `f8`, `f10` to
/// `f13` (`f9` is not read); otherwise the `u16` at `count` is raised (some
/// combinations skip both). Clears the byte at `flag`; answers 0.
#[allow(clippy::too_many_arguments)]
pub fn add_amb_diff_tex_specular_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light: u32,
    count: u32,
    one: u32,
    flag: u32,
    f6: u32,
    f7: u32,
    f8: u32,
    _unused_9: u32,
    f10: u32,
    f11: u32,
    f12: u32,
    f13: u32,
) -> u32 {
    let l = |pass| leaf(one, pass);
    let pick = if !on(f6) {
        if on(f8) {
            Pick::Skip
        } else if !on(f7) {
            if !on(f11) {
                if !on(f10) {
                    if !on(f12) {
                        if !on(f13) {
                            l(0x95)
                        } else {
                            l(0x97)
                        }
                    } else {
                        l(0x9f)
                    }
                } else if !on(f12) {
                    if !on(f13) {
                        l(0xa0)
                    } else {
                        l(0xa2)
                    }
                } else {
                    l(0xaa)
                }
            } else if !on(f10) {
                l(0x99)
            } else {
                l(0xa4)
            }
        } else if !on(f11) {
            if !on(f10) {
                l(0x96)
            } else {
                l(0xa1)
            }
        } else if !on(f10) {
            l(0x9a)
        } else {
            l(0xa5)
        }
    } else if on(f8) || on(f11) {
        Pick::Skip
    } else if !on(f7) {
        if !on(f10) {
            if !on(f13) {
                l(0x9b)
            } else {
                l(0x9d)
            }
        } else if !on(f13) {
            l(0xa6)
        } else {
            l(0xa8)
        }
    } else if !on(f10) {
        l(0x9c)
    } else {
        l(0xa7)
    };
    finish(
        e,
        this,
        pick,
        |pass| [geometry, pass, 1, 1, light, 0, 0, 0],
        count,
        flag,
    )
}

// Typed from 00bdd520
/// `BSShaderPPLightingProperty::AddAmbDiffTexSpecular2Pass_2x` (Xbox PDB):
/// `thiscall`, fourteen words. A pass table (passes 0xAB to 0xC0, first
/// pass; two lights `(light0, light1)`, one light for 0xB0 and 0xBB) chosen
/// by the byte flags `f7`, `f8`, `f9`, `f11` to `f14` (`f10` is not read);
/// otherwise the `u16` at `count` is raised (some combinations skip both).
/// Clears the byte at `flag`; answers 0.
#[allow(clippy::too_many_arguments)]
pub fn add_amb_diff_tex_specular2_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light0: u32,
    light1: u32,
    count: u32,
    one: u32,
    flag: u32,
    f7: u32,
    f8: u32,
    f9: u32,
    _unused_10: u32,
    f11: u32,
    f12: u32,
    f13: u32,
    f14: u32,
) -> u32 {
    let l = |pass| leaf(one, pass);
    let pick = if !on(f7) {
        if on(f9) {
            Pick::Skip
        } else if !on(f8) {
            if !on(f12) {
                if !on(f11) {
                    if !on(f13) {
                        if !on(f14) {
                            l(0xab)
                        } else {
                            l(0xad)
                        }
                    } else {
                        l(0xb5)
                    }
                } else if !on(f13) {
                    if !on(f14) {
                        l(0xb6)
                    } else {
                        l(0xb8)
                    }
                } else {
                    l(0xc0)
                }
            } else if !on(f11) {
                l(0xaf)
            } else {
                l(0xba)
            }
        } else if !on(f12) {
            if !on(f11) {
                l(0xac)
            } else {
                l(0xb7)
            }
        } else if !on(f11) {
            l(0xb0)
        } else {
            l(0xbb)
        }
    } else if on(f9) || on(f12) {
        Pick::Skip
    } else if !on(f8) {
        if !on(f11) {
            if !on(f14) {
                l(0xb1)
            } else {
                l(0xb3)
            }
        } else if !on(f14) {
            l(0xbc)
        } else {
            l(0xbe)
        }
    } else if !on(f11) {
        l(0xb2)
    } else {
        l(0xbd)
    };
    finish(
        e,
        this,
        pick,
        |pass| {
            if pass == 0xb0 || pass == 0xbb {
                [geometry, pass, 1, 1, light0, 0, 0, 0]
            } else {
                [geometry, pass, 1, 2, light0, light1, 0, 0]
            }
        },
        count,
        flag,
    )
}

// Typed from 00bdda20
/// `BSShaderPPLightingProperty::AddDiffusePt2Pass_2x` (Xbox PDB): `thiscall`,
/// eleven words. A pass table of two lights (passes 0x132 to 0x137, the byte
/// at `flag` as the first-pass flag) chosen by the byte flags `f7`, `f8`,
/// `f10`, `f11` (`f9` is not read); otherwise the `u16` at `count` is raised
/// (one combination skips both). Clears the byte at `flag`; answers 0.
#[allow(clippy::too_many_arguments)]
pub fn add_diffuse_pt2_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light0: u32,
    light1: u32,
    count: u32,
    one: u32,
    flag: u32,
    f7: u32,
    f8: u32,
    _unused_9: u32,
    f10: u32,
    f11: u32,
) -> u32 {
    let l = |pass| leaf(one, pass);
    let pick = if !on(f7) {
        if !on(f8) {
            if !on(f10) {
                if !on(f11) {
                    l(0x132)
                } else {
                    l(0x137)
                }
            } else {
                l(0x134)
            }
        } else {
            l(0x133)
        }
    } else if !on(f8) {
        if on(f10) {
            Pick::Skip
        } else {
            l(0x135)
        }
    } else {
        l(0x136)
    };
    let first = u32::from(e.mem.u8(flag));
    finish(
        e,
        this,
        pick,
        |pass| [geometry, pass, first, 2, light0, light1, 0, 0],
        count,
        flag,
    )
}

// Typed from 00bddbc0
/// `BSShaderPPLightingProperty::AddDiffusePt3Pass_2x` (Xbox PDB): `thiscall`,
/// twelve words. A pass table of three lights (passes 0x13E to 0x143, the
/// byte at `flag` as the first-pass flag) chosen by the byte flags `f8`,
/// `f9`, `f11`, `f12` (`f10` is not read); otherwise the `u16` at `count` is
/// raised (one combination skips both). Clears the byte at `flag`; answers
/// 0.
#[allow(clippy::too_many_arguments)]
pub fn add_diffuse_pt3_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light0: u32,
    light1: u32,
    light2: u32,
    count: u32,
    one: u32,
    flag: u32,
    f8: u32,
    f9: u32,
    _unused_10: u32,
    f11: u32,
    f12: u32,
) -> u32 {
    let l = |pass| leaf(one, pass);
    let pick = if !on(f8) {
        if !on(f9) {
            if !on(f11) {
                if !on(f12) {
                    l(0x13e)
                } else {
                    l(0x143)
                }
            } else {
                l(0x140)
            }
        } else {
            l(0x13f)
        }
    } else if !on(f9) {
        if on(f11) {
            Pick::Skip
        } else {
            l(0x141)
        }
    } else {
        l(0x142)
    };
    let first = u32::from(e.mem.u8(flag));
    finish(
        e,
        this,
        pick,
        |pass| [geometry, pass, first, 3, light0, light1, light2, 0],
        count,
        flag,
    )
}

// Typed from 00bddd80
/// `BSShaderPPLightingProperty::AddTexturePass_2x` (Xbox PDB): `thiscall`,
/// thirteen words. Without `use_2x` the 1x version
/// (`AddTexturePass_1x`, `00bdac00`) gets the first ten words and the
/// thirteenth and answers. Otherwise, unless `skip` is set: with the pass
/// word `one` at 1 pass 0x153 is added (the byte at `first_pass` as the
/// first-pass flag, no lights), else the `u16` at `count` is raised.
/// Answers 0.
#[allow(clippy::too_many_arguments)]
pub fn add_texture_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    word2: u32,
    count: u32,
    one: u32,
    first_pass: u32,
    skip: u32,
    word7: u32,
    word8: u32,
    word9: u32,
    word10: u32,
    _unused_11: u32,
    use_2x: u32,
    word13: u32,
) -> u32 {
    if !on(use_2x) {
        return e
            .call(
                ADD_TEXTURE_PASS_1X,
                &args![
                    this, geometry, word2, count, one, first_pass, skip, word7, word8, word9,
                    word10, word13
                ],
            )
            .u32();
    }
    if on(skip) {
        return 0;
    }
    if low8(one) != 1 {
        let value = e.mem.u16(count);
        e.mem.set_u16(count, value.wrapping_add(1));
        return 0;
    }
    let first = u32::from(e.mem.u8(first_pass));
    add_pass(e, this, [geometry, 0x153, first, 0, 0, 0, 0, 0]);
    0
}

// Typed from 00bdde10
/// `BSShaderPPLightingProperty::AddSpecularPt2Pass_2x` (Xbox PDB):
/// `thiscall`, ten words. A pass table of two lights (passes 0x16C to
/// 0x171, the byte at `flag` as the first-pass flag) chosen by the byte
/// flags `f7` to `f10`; otherwise the `u16` at `count` is raised (one
/// combination skips both). Clears the byte at `flag`; answers 0.
#[allow(clippy::too_many_arguments)]
pub fn add_specular_pt2_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light0: u32,
    light1: u32,
    count: u32,
    one: u32,
    flag: u32,
    f7: u32,
    f8: u32,
    f9: u32,
    f10: u32,
) -> u32 {
    let l = |pass| leaf(one, pass);
    let pick = if !on(f7) {
        if !on(f8) {
            if !on(f9) {
                if !on(f10) {
                    l(0x16c)
                } else {
                    l(0x16d)
                }
            } else {
                l(0x171)
            }
        } else {
            l(0x16e)
        }
    } else if on(f8) {
        Pick::Skip
    } else if !on(f10) {
        l(0x16f)
    } else {
        l(0x170)
    };
    let first = u32::from(e.mem.u8(flag));
    finish(
        e,
        this,
        pick,
        |pass| [geometry, pass, first, 2, light0, light1, 0, 0],
        count,
        flag,
    )
}

// Typed from 00bddfb0
/// `BSShaderPPLightingProperty::AddSpecularPt3Pass_2x` (Xbox PDB):
/// `thiscall`, eleven words. A pass table of three lights (passes 0x172 to
/// 0x177, the byte at `flag` as the first-pass flag) chosen by the byte
/// flags `f8` to `f11`; otherwise the `u16` at `count` is raised (one
/// combination skips both). Clears the byte at `flag`; answers 0.
#[allow(clippy::too_many_arguments)]
pub fn add_specular_pt3_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light0: u32,
    light1: u32,
    light2: u32,
    count: u32,
    one: u32,
    flag: u32,
    f8: u32,
    f9: u32,
    f10: u32,
    f11: u32,
) -> u32 {
    let l = |pass| leaf(one, pass);
    let pick = if !on(f8) {
        if !on(f9) {
            if !on(f10) {
                if !on(f11) {
                    l(0x172)
                } else {
                    l(0x173)
                }
            } else {
                l(0x177)
            }
        } else {
            l(0x174)
        }
    } else if on(f9) {
        Pick::Skip
    } else if !on(f11) {
        l(0x175)
    } else {
        l(0x176)
    };
    let first = u32::from(e.mem.u8(flag));
    finish(
        e,
        this,
        pick,
        |pass| [geometry, pass, first, 3, light0, light1, light2, 0],
        count,
        flag,
    )
}

// Typed from 00bde1d0
/// `BSShaderPPLightingProperty::AddAmbDiffTexPass_2x` (Xbox PDB):
/// `thiscall`, sixteen words. A pass table of one light (passes 0xFB to
/// 0x115 and 0x235, first pass) chosen by the byte flags `f6`, `f7`, `f8`,
/// `f10` to `f15` (`f9` is not read). Two leaves depend on the geometry's
/// material and shader (+0xA4, +0xA8): 0xFC/0xFD (by the shader's flag
/// 0x22) instead of 0xFB when the material is black (`011ad80d` set), the
/// shader's alpha (+0x28) is not below 1 and its flag 0x25 is set; 0x102
/// instead of 0x101 when the material is black, flag 0x25 is set and its
/// fade alpha (+0x2C) is not below 1. Otherwise the `u16` at `count` is
/// raised (some combinations skip both). Clears the byte at `flag`;
/// answers 0.
#[allow(clippy::too_many_arguments)]
pub fn add_amb_diff_tex_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light: u32,
    count: u32,
    one: u32,
    flag: u32,
    f6: u32,
    f7: u32,
    f8: u32,
    _unused_9: u32,
    f10: u32,
    f11: u32,
    f12: u32,
    f13: u32,
    f14: u32,
    f15: u32,
    _unused_16: u32,
) -> u32 {
    let l = |pass| leaf(one, pass);
    let first_variant = |e: &mut Engine| -> Pick {
        if low8(one) != 1 {
            return Pick::Count;
        }
        let shader = e.mem.u32(geometry + 0xa8);
        if material_is_black(e, geometry)
            && !below_one(e, shader + 0x28)
            && typed_call!(
                render::FAMILY,
                0x004a_2020,
                render::passes::has_flag(e, shader, 0x25u32)
            )
        {
            let lit = typed_call!(
                render::FAMILY,
                0x004a_2020,
                render::passes::has_flag(e, shader, 0x22u32)
            );
            return Pick::Pass(0xfc + u32::from(lit));
        }
        Pick::Pass(0xfb)
    };
    let second_variant = |e: &mut Engine| -> Pick {
        if low8(one) != 1 {
            return Pick::Count;
        }
        let shader = e.mem.u32(geometry + 0xa8);
        if material_is_black(e, geometry)
            && typed_call!(
                render::FAMILY,
                0x004a_2020,
                render::passes::has_flag(e, shader, 0x25u32)
            )
            && !below_one(e, shader + 0x2c)
        {
            return Pick::Pass(0x102);
        }
        Pick::Pass(0x101)
    };
    let pick = if !on(f6) {
        if !on(f7) {
            if !on(f8) {
                if !on(f11) {
                    if !on(f12) {
                        if !on(f10) {
                            if !on(f13) {
                                if !on(f14) {
                                    if !on(f15) {
                                        first_variant(e)
                                    } else {
                                        l(0x104)
                                    }
                                } else {
                                    l(0x235)
                                }
                            } else if on(f14) {
                                l(0x235)
                            } else {
                                l(0x108)
                            }
                        } else if !on(f13) {
                            if !on(f15) {
                                l(0x10a)
                            } else {
                                l(0x110)
                            }
                        } else {
                            l(0x114)
                        }
                    } else if !on(f10) {
                        l(0xfe)
                    } else {
                        l(0x10b)
                    }
                } else if !on(f10) {
                    second_variant(e)
                } else {
                    l(0x10e)
                }
            } else if !on(f10) {
                l(0x100)
            } else {
                l(0x10d)
            }
        } else if on(f8) {
            Pick::Skip
        } else if !on(f11) {
            if !on(f10) {
                l(0xff)
            } else {
                l(0x10c)
            }
        } else if !on(f10) {
            l(0x103)
        } else {
            l(0x10f)
        }
    } else if !on(f7) {
        if !on(f8) {
            if on(f11) {
                Pick::Skip
            } else if !on(f10) {
                if !on(f15) {
                    l(0x105)
                } else {
                    l(0x109)
                }
            } else if !on(f15) {
                l(0x111)
            } else {
                l(0x115)
            }
        } else if !on(f10) {
            l(0x107)
        } else {
            l(0x113)
        }
    } else if on(f8) || on(f11) {
        Pick::Skip
    } else if !on(f10) {
        l(0x106)
    } else {
        l(0x112)
    };
    finish(
        e,
        this,
        pick,
        |pass| [geometry, pass, 1, 1, light, 0, 0, 0],
        count,
        flag,
    )
}

/// One of the variant tests of `AddAmbDiffTexSpecular10Pass_2x`: the
/// material black, the first light's colour (+0xF8 +0xD4) not black by
/// `00439090`, the shader's flag 0x25, `alpha_ok`, and none of the
/// property's flags 7, 0x15, 0x11 nor the shader's 0x1A, 0x1B (the tests in
/// the exe's order, each stopping the chain).
fn specular10_variant(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light: u32,
    alpha_ok: impl FnOnce(&mut Engine, u32) -> bool,
) -> bool {
    let shader = e.mem.u32(geometry + 0xa8);
    if !material_is_black(e, geometry) {
        return false;
    }
    let colour = e.mem.u32(light + 0xf8) + 0xd4;
    if typed_call!(
        cell_refs::FAMILY,
        0x0043_9090,
        cell_refs::operations::multi_bound_marker_data_differs(
            e,
            Ptr::new(colour),
            Ptr::new(BLACK)
        )
    ) {
        return false;
    }
    if !typed_call!(
        render::FAMILY,
        0x004a_2020,
        render::passes::has_flag(e, shader, 0x25u32)
    ) || !alpha_ok(e, shader)
    {
        return false;
    }
    for flag in [7u32, 0x15, 0x11] {
        if typed_call!(
            render::FAMILY,
            0x004a_2020,
            render::passes::has_flag(e, this.addr(), flag)
        ) {
            return false;
        }
    }
    for flag in [0x1au32, 0x1b] {
        if typed_call!(
            render::FAMILY,
            0x004a_2020,
            render::passes::has_flag(e, shader, flag)
        ) {
            return false;
        }
    }
    true
}

// Typed from 00bde9b0
/// `BSShaderPPLightingProperty::AddAmbDiffTexSpecular10Pass_2x` (Xbox PDB):
/// `thiscall`, ten words. With the pass word `one` set (its low byte), a
/// pass 0 is added (first pass, no lights) and gets the active non-shadow
/// lights: `light` first, then as many as the count allows (the count is
/// the number of such lights plus one, at most 6/5/3 by `f8`, `f9` and
/// `f10`, unless both `f8` and `f9` are set). Then the pass enum (0xC3 to
/// 0xD6) comes from the byte flags `f6` to `f9` and whether fewer than five
/// lights were set, with the material variants 0xCA (over 0xC9) and 0xD1
/// (over 0xD0); with `one` not 1 the `u16` at `count` is raised. The byte at
/// `flag` is cleared. Answers the pass. With `one` clear no pass is added
/// and the exe reads the light count at address 9 (the null pass's +9).
/// The light iterator lives in the `geometry` argument's stack slot.
#[allow(clippy::too_many_arguments)]
pub fn add_amb_diff_tex_specular10_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light: u32,
    count: u32,
    one: u32,
    flag: u32,
    f6: u32,
    f7: u32,
    f8: u32,
    f9: u32,
    f10: u32,
) -> u32 {
    let mut pass = 0u32;
    if on(one) {
        add_pass(e, this, [geometry, 0, 1, 0, 0, 0, 0, 0]);
        pass = last_pass(e, this);
        let lights = low8(typed_call!(
            draw::FAMILY,
            0x00b7_07d0,
            draw::lights::active_non_shadow_light_count(e, this)
        ))
        .wrapping_add(1);
        e.mem.set_u8(pass + 9, lights);
        e.mem.set_u8(pass + 0xa, lights);
        e.call(PASS_FREE_LIGHTS, &args![pass]);
        let lights = u32::from(e.mem.u8(pass + 9));
        e.call(PASS_ALLOCATE_LIGHTS, &args![pass, lights]);
        let array = e.mem.u32(pass + 0xc);
        e.mem.set_u32(array, light);
        let current = i32::from(e.mem.u8(pass + 9));
        let extra = i32::from(on(f10)) + 1;
        let limit = match (on(f8), on(f9)) {
            (false, false) => Some(extra + 5),
            (false, true) => Some(extra + 4),
            (true, false) => Some(extra + 2),
            (true, true) => None,
        };
        let clamped = match limit {
            Some(limit) if current >= limit => limit,
            _ => current,
        };
        e.mem.set_u8(pass + 9, low8(clamped as u32));
        e.with_stack(4, |e, iterator| {
            let mut next = typed_call!(
                draw::FAMILY,
                0x00b7_0600,
                draw::lights::first_active_non_shadow_light(e, this, iterator)
            );
            let mut index: i32 = 1;
            while next != 0 {
                if index >= i32::from(e.mem.u8(pass + 9)) {
                    break;
                }
                let array = e.mem.u32(pass + 0xc);
                e.mem.set_u32(array + 4 * index as u32, next);
                index += 1;
                next = typed_call!(
                    draw::FAMILY,
                    0x00b7_0700,
                    draw::lights::next_active_non_shadow_light(e, this, iterator)
                );
            }
        });
    }
    let few = i32::from(e.mem.u8(pass + 9)) < 5;
    let leaf = |pass_enum: u16| -> Option<u16> {
        if low8(one) == 1 {
            Some(pass_enum)
        } else {
            None
        }
    };
    let pick = if !on(f6) {
        if on(f7) {
            if on(f8) {
                leaf(0xd2)
            } else if few {
                leaf(0xcb)
            } else {
                leaf(0xc4)
            }
        } else if on(f8) {
            if on(f9) {
                leaf(0xd3)
            } else if low8(one) == 1 {
                let property_state = e.mem.u32(geometry + 0x9c);
                let variant = specular10_variant(e, this, geometry, light, |e, shader| {
                    property_state == 0
                        || (e.mem.u16(property_state + 0x18) >> 9) & 1 == 0
                        || !below_one(e, shader + 0x2c)
                });
                Some(if variant { 0xd1 } else { 0xd0 })
            } else {
                None
            }
        } else if on(f9) {
            if few {
                leaf(0xcc)
            } else {
                leaf(0xc5)
            }
        } else if few {
            if low8(one) == 1 {
                let variant = specular10_variant(e, this, geometry, light, |e, shader| {
                    !below_one(e, shader + 0x2c)
                });
                Some(if variant { 0xca } else { 0xc9 })
            } else {
                None
            }
        } else {
            leaf(0xc3)
        }
    } else if on(f7) {
        if on(f8) {
            leaf(0xd5)
        } else if few {
            leaf(0xce)
        } else {
            leaf(0xc7)
        }
    } else if on(f8) {
        if on(f9) {
            leaf(0xd6)
        } else {
            leaf(0xd4)
        }
    } else if on(f9) {
        if few {
            leaf(0xcf)
        } else {
            leaf(0xc8)
        }
    } else if few {
        leaf(0xcd)
    } else {
        leaf(0xc6)
    };
    match pick {
        Some(pass_enum) => e.mem.set_u16(pass + 4, pass_enum),
        None => {
            let value = e.mem.u16(count);
            e.mem.set_u16(count, value.wrapping_add(1));
        }
    }
    e.mem.set_u8(flag, 0);
    pass
}

// Typed from 00bdef40
/// `BSShaderPPLightingProperty::AddSpecularPass_2x` (Xbox PDB): `thiscall`,
/// eleven words. Nothing (answers 0) for a black light (its +0xF8 object's
/// colour at +0xD4). Otherwise a pass table of one light (passes 0x15A to
/// 0x16B, the byte at `flag` as the first-pass flag) chosen by the byte flag
/// `f6`, the light's byte +0xF4 and `f8` to `f11`; otherwise the `u16` at
/// `count` is raised (some combinations skip both). Clears the byte at
/// `flag`; answers 0.
#[allow(clippy::too_many_arguments)]
pub fn add_specular_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    light: u32,
    count: u32,
    one: u32,
    flag: u32,
    f6: u32,
    _unused_7: u32,
    f8: u32,
    f9: u32,
    f10: u32,
    f11: u32,
) -> u32 {
    let own = e.mem.u8(light + 0xf4) != 0;
    if is_black(e, light) {
        return 0;
    }
    let l = |pass| leaf(one, pass);
    let pick = if !on(f6) {
        if !own {
            if !on(f9) {
                if !on(f8) {
                    if !on(f10) {
                        if !on(f11) {
                            l(0x15a)
                        } else {
                            l(0x15b)
                        }
                    } else {
                        l(0x15f)
                    }
                } else if !on(f10) {
                    if !on(f11) {
                        l(0x160)
                    } else {
                        l(0x161)
                    }
                } else {
                    l(0x165)
                }
            } else if !on(f8) {
                l(0x15c)
            } else {
                l(0x162)
            }
        } else if !on(f9) {
            if !on(f10) {
                if !on(f11) {
                    l(0x166)
                } else {
                    l(0x167)
                }
            } else {
                l(0x16b)
            }
        } else {
            l(0x168)
        }
    } else if !own {
        if on(f9) {
            Pick::Skip
        } else if !on(f8) {
            if !on(f11) {
                l(0x15d)
            } else {
                l(0x15e)
            }
        } else if !on(f11) {
            l(0x163)
        } else {
            l(0x164)
        }
    } else if on(f9) {
        Pick::Skip
    } else if !on(f11) {
        l(0x169)
    } else {
        l(0x16a)
    };
    let first = u32::from(e.mem.u8(flag));
    finish(
        e,
        this,
        pick,
        |pass| [geometry, pass, first, 1, light, 0, 0, 0],
        count,
        flag,
    )
}

// Typed from 00bdf650
/// `BSShaderPPLightingProperty::AddDepthMapPass_2x` (Xbox PDB): `thiscall`,
/// four words. Adds to the depth-map list (+0x40) pass 0x10 to 0x13 (by the
/// byte flags `skinned` and `second`; first pass) with the accumulator's
/// light (+0x1A0).
pub fn add_depth_map_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    skinned: u32,
    second: u32,
    accumulator: u32,
) {
    let light = e.mem.u32(accumulator + 0x1a0);
    let list = e.mem.u32(this.addr() + DEPTH_PASSES);
    let pass: u32 = match (on(skinned), on(second)) {
        (false, false) => 0x10,
        (false, true) => 0x11,
        (true, false) => 0x12,
        (true, true) => 0x13,
    };
    e.call(
        RENDER_PASS_ARRAY_ADD,
        &args![list, geometry, pass, 1u32, 1u32, light, 0u32, 0u32, 0u32],
    );
}

/// Additional passes in the 1x lighting unit.
const PASS_00BD9F00: u32 = 0x00bd_9f00;
const PASS_00BD9F90: u32 = 0x00bd_9f90;
const PASS_00BD9E60: u32 = 0x00bd_9e60;
const PASS_00BD9540: u32 = 0x00bd_9540;
const PASS_00BD9840: u32 = 0x00bd_9840;
const PASS_00BD9BC0: u32 = 0x00bd_9bc0;
const PASS_00BDB380: u32 = 0x00bd_b380;
const PASS_00BDA030: u32 = 0x00bd_a030;
const PASS_00BD9DA0: u32 = 0x00bd_9da0;
const RTTI_01200788: u32 = 0x0120_0788;
const RTTI_012024C8: u32 = 0x0120_24c8;
const RTTI_012007A0: u32 = 0x0120_07a0;
/// The render settings `GetRenderPasses_2x` reads: bytes `011f9427`,
/// `011f91a7` and `011f9422`, the word `011f95e4`, the byte `011f91d8`, the
/// shader level `011f91c0`, the `float` `011fd890`, the fade distances
/// `011f9458`/`011f9460`/`011f9468`, and the pass mask `010a91d4`.
const SETTING_011F9427: u32 = 0x011f_9427;
const SETTING_011F95E4: u32 = 0x011f_95e4;
const SETTING_011F91D8: u32 = 0x011f_91d8;
const SHADER_LEVEL_011F91C0: u32 = 0x011f_91c0;
const SETTING_011FD890: u32 = 0x011f_d890;
const PASSES_FORCED_011F91A7: u32 = 0x011f_91a7;
const SETTING_011F9422: u32 = 0x011f_9422;
const FADE_FAR_011F9458: u32 = 0x011f_9458;
const FADE_FAR_011F9460: u32 = 0x011f_9460;
const FADE_FAR_011F9468: u32 = 0x011f_9468;
const PASS_MASK_010A91D4: u32 = 0x010a_91d4;

/// The call words of the pass helpers, built as the exe pushes them (each a
/// 32-bit read of the frame; the helpers read the low byte).
struct Frame {
    base: u32,
}

impl Frame {
    fn b(&self, e: &Engine, k: u32) -> bool {
        e.mem.u8(self.base + k) != 0
    }
    fn set(&self, e: &mut Engine, k: u32, value: bool) {
        e.mem.set_u8(self.base + k, u8::from(value));
    }
    fn w(&self, e: &Engine, k: u32) -> u32 {
        e.mem.u32(self.base + k)
    }
    fn set_w(&self, e: &mut Engine, k: u32, value: u32) {
        e.mem.set_u32(self.base + k, value);
    }
    fn at(&self, k: u32) -> u32 {
        self.base + k
    }
}

/// The last pass of the main list gets the accumulation hint `hint`.
fn hint_last(e: &mut Engine, this: Ptr, hint: u8) {
    let pass = last_pass(e, this);
    e.mem.set_u8(pass + 6, hint);
}

// Typed from 00bdf790
/// `BSShaderPPLightingProperty::GetRenderPasses_2x` (Xbox PDB): `thiscall`,
/// six words: the geometry, the pass mask word (`mask`: bits 0 to 3), the
/// address of the `u16` pass count, a kind word (3 counts as bit 5 of the
/// flags), the accumulator and the pass word. Builds the main pass list
/// from the flags of the property (+0x20, +0x24), the geometry's property 0
/// (or its property state), the alpha and fade alpha, the fade distances,
/// the active lights and the render settings: the translucent pass
/// (`00bd9f00`), the +0xDC pass (`00bd9f90`), the +0x24 bit-6 pass
/// (`00bd9e60`), the shadow passes 0x231 to 0x234 (last pass), then one of
/// the ambient-diffuse tables (`AddAmbDiffTex*Pass_2x`, `00bdc0d0`,
/// `00bdc530`, `00bd9540`), the point-light passes (`00bd9840`,
/// `AddDiffusePt2Pass_2x`, `AddDiffusePt3Pass_2x`), the texture pass, the
/// specular passes (`AddSpecularPass_2x`, `AddSpecularPt2Pass_2x`,
/// `AddSpecularPt3Pass_2x`), the envmap or landscape passes, the last-pass
/// mark or `00bd9bc0`, `00bdc030`, `00bdb380` and `00bda030`; finally every
/// pass without an accumulation hint gets 0xA, 4, 0xE or 1. Two flag
/// combinations hand over to vtable slot +0x114 or to `00bd9da0` instead.
/// The exe keeps its many flags as bytes of its stack frame and passes them
/// as 32-bit reads of it; the translation keeps the same frame (the frame's
/// other bytes are zero where the exe has whatever its stack held; the
/// helpers read only the low bytes).
#[allow(clippy::too_many_arguments)]
pub fn get_render_passes(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    mask: u32,
    count: u32,
    kind: u32,
    accumulator: u32,
    one: u32,
) {
    let base = this.addr();
    e.with_stack(0x90, |e, frame| {
        let f = Frame { base: frame.addr() };
        let flags0 = e.mem.u32(base + 0x20);
        f.set(e, 0x59, flags0 & 1 != 0);
        f.set(e, 0x13, flags0 & 0x80 != 0);
        f.set(e, 0x7c, flags0 & 0x0002_0000 != 0);
        let wide_bit = flags0 & 0x0020_0000 != 0;
        f.set(e, 0x14, flags0 & 2 != 0);
        f.set(e, 0x80, wide_bit);
        f.set(e, 0x18, flags0 & 0x20 != 0 || kind == 3);
        let b4 = e.mem.u32(base + 0xb4);
        f.set(e, 0x47, flags0 & 0x100 != 0);
        let bit10 = flags0 & 0x400 != 0;
        f.set(e, 0x1c, bit10);
        f.set(e, 0x3c, e.mem.u32(b4) != 0 && !bit10);
        let data = e.mem.u32(geometry + 0xb8);
        let colours = e.mem.u32(data + 0x28) != 0 || e.mem.u8(base + 0x24) & 0x20 != 0;
        f.set(e, 0x74, colours);
        let mut shadows = false;
        if e.global::<u8>(SETTING_011F9427) == 0
            && e.global::<u32>(SETTING_011F95E4) != 0
            && e.global::<u8>(SETTING_011F91D8) & 0x20 != 0
            && e.global::<i32>(SHADER_LEVEL_011F91C0) >= 2
            && flags0 & 0x2000 == 0
        {
            // `FNSTCW`, the word with rounding toward zero, `FISTP qword`.
            let control = x87::control_word();
            e.mem.set_u16(f.at(0x54), control);
            f.set_w(e, 0x6c, u32::from(control) | 0xc00);
            let value = f64::from(e.global::<f32>(SETTING_011FD890));
            let whole = x87::fistp_chop64(value) as u64;
            e.mem.set_u64(f.at(0x84), whole);
            if whole & 0xffff_ffff != 0 {
                let accumulator_now = typed_call!(render::FAMILY, 0x00b4_f5c0, render::passes::shader_accumulator(e));
                let object = e.mem.u32(accumulator_now + 0x194);
                if e.mem.u8(object + 0x120) != 1 {
                    let accumulator_now = typed_call!(render::FAMILY, 0x00b4_f5c0, render::passes::shader_accumulator(e));
                    let object = e.mem.u32(accumulator_now + 0x194);
                    shadows = e.mem.u8(object + 0x120) != 3;
                }
            }
        }
        f.set(e, 0x33, shadows);
        let kind_a = typed_call!(dispatch::FAMILY, 0x0065_3290, dispatch::scene::cast(e, this, RTTI_01200788)).addr();
        f.set(e, 0x64, kind_a != 0);
        let kind_b = typed_call!(dispatch::FAMILY, 0x0065_3290, dispatch::scene::cast(e, this, RTTI_012024C8)).addr();
        f.set(e, 0x5d, kind_b != 0);
        let kind_c = typed_call!(dispatch::FAMILY, 0x0065_3290, dispatch::scene::cast(e, this, RTTI_012007A0)).addr();
        f.set(e, 0x5e, kind_c != 0);
        let flags0 = e.mem.u32(base + 0x20);
        f.set(e, 0x70, flags0 & 0x0040_0000 != 0);
        f.set(e, 0x20, flags0 & 0x800 != 0);
        f.set(e, 0x60, flags0 & 0x1000 != 0);
        f.set(e, 0x19, flags0 & 0x4000 != 0);
        f.set(e, 0x5f, flags0 & 0x8000 != 0);
        f.set(e, 0x4c, flags0 & 0x0001_0000 != 0);
        f.set(e, 0x1b, flags0 & 0x200 != 0);
        f.set(
            e,
            0x46,
            flags0 & 0x0010_0000 == 0 || e.global::<u8>(PASSES_FORCED_011F91A7) != 0,
        );
        f.set(e, 0x38, flags0 & 0x0004_0000 != 0);
        f.set(
            e,
            0x45,
            flags0 & 0x0400_0000 != 0 || flags0 & 0x0800_0000 != 0,
        );
        let state_slot = geometry.wrapping_add(0x9c);
        let property_state = e.mem.u32(geometry + 0x9c);
        let flags1 = e.mem.u32(base + 0x24);
        let blend_hint = e.mem.u8(property_state + 0x18) & 1 == 0
            && (e.mem.u32(accumulator + 0x34) == 2
                || flags1 & 4 != 0
                || flags1 & 2 != 0);
        f.set(e, 0x30, blend_hint);

        let mut property = typed_call!(cell_refs::FAMILY, 0x00a5_9d30, cell_refs::scenegraph::get_property(e, geometry, 0i32));
        if property == 0 {
            property = if state_slot == 0 {
                0
            } else {
                e.mem.u32(state_slot)
            };
        }
        f.set_w(e, 0x78, property);
        let blended = (property != 0 && e.mem.u8(property + 0x18) & 1 != 0)
            || 1.0 > e.mem.f32(base + 0x28)
            || 1.0 > e.mem.f32(base + 0x2c);
        f.set(e, 0x68, blended);
        if property != 0 && (e.mem.u16(property + 0x18) >> 9) & 1 != 0 {
            f.set(e, 0x40, true);
            f.set(e, 0x47, false);
        } else {
            f.set(e, 0x40, false);
        }
        if e.mem.u32(base + 0x24) & 0x0080_0000 == 0 {
            let distance = e.mem.f32(base + 0x34);
            if f.b(e, 0x7c) {
                let limit = e.global::<f32>(FADE_FAR_011F9468);
                let near = limit == 0.0 || distance.partial_cmp(&limit).is_none_or(|order| order.is_lt());
                f.set(e, 0x13, near);
                f.set(e, 0x59, false);
            } else {
                let limit = e.global::<f32>(FADE_FAR_011F9460);
                if limit != 0.0 && distance >= limit {
                    f.set(e, 0x13, false);
                }
            }
            let limit = e.global::<f32>(FADE_FAR_011F9458);
            if limit != 0.0 && distance >= limit {
                f.set(e, 0x59, false);
            }
        }
        let accumulator_now = typed_call!(render::FAMILY, 0x00b4_f5c0, render::passes::shader_accumulator(e));
        let object = e.mem.u32(accumulator_now + 0x194);
        let word = e.mem.u32(object + 0xe0);
        f.set_w(e, 0x2c, word);
        let lit = f.b(e, 0x59) && {
            let colour = e.mem.u32(word + 0xf8) + 0xe0;
            typed_call!(cell_refs::FAMILY, 0x0043_9090, cell_refs::operations::multi_bound_marker_data_differs(e, Ptr::new(colour), Ptr::new(BLACK)))
        };
        f.set(e, 0x31, lit);
        let pass_flag = f.at(0x12);
        if f.b(e, 0x68) {
            f.set(e, 0x1a, true);
            let go = (f.b(e, 0x1b) || below_one(e, base + 0x2c))
                && !(property != 0 && e.mem.u8(property + 0x18) & 1 != 0)
                && e.mem.u32(base + 0x20) & 0x8000 == 0
                && e.mem.u32(base + 0x20) & 0x0001_0000 == 0;
            if go {
                let w14 = f.w(e, 0x14);
                let w40 = f.w(e, 0x40);
                e.call(
                    PASS_00BD9F00,
                    &args![base, geometry, count, one, f.at(0x1a), w14, w40],
                );
                if below_one(e, base + 0x2c) || below_one(e, base + 0x28) {
                    hint_last(e, this, 0xe);
                }
                f.set(e, 0x59, false);
            }
            f.set(e, 0x18, true);
        }
        f.set(e, 0x12, true);
        let extra = e.mem.u32(base + 0xdc);
        if extra != 0 && e.mem.u32(extra + 0x6c) != 0 {
            let w14 = f.w(e, 0x14);
            e.call(
                PASS_00BD9F90,
                &args![base, geometry, count, one, pass_flag, w14],
            );
            hint_last(e, this, 0xe);
        }
        let lights = typed_call!(draw::FAMILY, 0x00b7_07d0, draw::lights::active_non_shadow_light_count(e, this)) & 0xffff;
        f.set(e, 0x54, mask & 1 != 0);
        f.set(e, 0x32, mask & 2 != 0);
        f.set_w(e, 0x84, mask & 1);
        f.set(e, 0x37, mask & 4 != 0);
        f.set_w(e, 0x50, lights);
        let bit3 = mask & 8 != 0;
        let lit_specular = bit3 && f.b(e, 0x59);
        f.set(e, 0x28, lit_specular);
        let envmap = f.b(e, 0x13) && bit3;
        f.set(e, 0x1b, envmap);
        let wanted = e.global::<u32>(PASS_MASK_010A91D4);
        f.set(e, 0x13, wanted & mask == wanted);
        f.set(e, 0x1a, true);
        f.set_w(e, 0x6c, lights);
        f.set_w(e, 0x48, lights);
        if f.b(e, 0x5f) || f.b(e, 0x4c) {
            let w4c = f.w(e, 0x4c);
            let w14 = f.w(e, 0x14);
            e.call(
                PASS_00BD9DA0,
                &args![base, geometry, count, one, pass_flag, w14, w4c],
            );
            hint_last(e, this, 6);
            return;
        }
        if e.mem.u8(base + 0x24) & 0x40 != 0 {
            let w14 = f.w(e, 0x14);
            e.call(
                PASS_00BD9E60,
                &args![base, geometry, count, one, pass_flag, w14],
            );
            hint_last(e, this, 7);
        }
        if f.b(e, 0x5d) || f.b(e, 0x5e) {
            let lights_word = e.mem.u32(accumulator + 0x19c);
            e.vcall(
                base,
                0x114,
                &args![geometry, mask, count, lights_word, accumulator, one],
            );
            return;
        }
        let iterator = f.at(0x24);
        f.set_w(e, 0x24, 0);
        if typed_call!(scripts::FAMILY, 0x005b_f7b0, scripts::methods::tesscriptfunctions_read_global_2(e)) && !f.b(e, 0x30) && !f.b(e, 0x60) {
            let shadow_iterator = f.at(0x4c);
            f.set_w(e, 0x4c, 0);
            let mut light = typed_call!(draw::FAMILY, 0x00b7_0590, draw::lights::first_active_light(e, this, Ptr::new(shadow_iterator)));
            while light != 0 {
                if e.mem.u8(light + 0xec) != 0 {
                    add_pass(e, this, [geometry, 0, 1, 1, light, 0, 0, 0]);
                    let pass = last_pass(e, this);
                    let pass_enum: u16 = if f.b(e, 0x14) {
                        0x232
                    } else if f.b(e, 0x19) {
                        0x233
                    } else if f.b(e, 0x64) {
                        0x234
                    } else {
                        0x231
                    };
                    e.mem.set_u16(pass + 4, pass_enum);
                    e.mem.set_u8(pass + 8, 1);
                }
                light = typed_call!(draw::FAMILY, 0x00b7_0680, draw::lights::next_active_light(e, this, Ptr::new(shadow_iterator)));
            }
        }
        let w64 = f.w(e, 0x64);
        let main_tables = |e: &mut Engine| -> Option<bool> {
            // `None`: on to the specular part (`00be017b`); `Some(lit)`:
            // done (`00be061d`), `lit` asking for the specular passes.
            let n16 = e.mem.u16(f.at(0x50));
            let shortcut = n16 <= 1
                && f.b(e, 0x31)
                && (n16 == 0 || !f.b(e, 0x33))
                && f.b(e, 0x28)
                && !f.b(e, 0x1c);
            let ambient = shortcut
                || (f.b(e, 0x18)
                    && (f.b(e, 0x20)
                        || f.b(e, 0x38)
                        || f.b(e, 0x33)
                        || f.b(e, 0x60)
                        || f.b(e, 0x64)
                        || f.b(e, 0x3c)));
            let words = |e: &Engine| {
                [
                    f.w(e, 0x14),
                    f.w(e, 0x3c),
                    f.w(e, 0x1c),
                    f.w(e, 0x33),
                    f.w(e, 0x20),
                    f.w(e, 0x38),
                ]
            };
            if ambient {
                let specular = (shortcut || !f.b(e, 0x1c)) && f.b(e, 0x28);
                let [w14, w3c, w1c, w33, w20, w38] = words(e);
                if specular {
                    if n16 != 0 {
                        let light = typed_call!(draw::FAMILY, 0x00b7_0600, draw::lights::first_active_non_shadow_light(e, this, Ptr::new(iterator)));
                        typed_call!(FAMILY, 0x00bd_d520, add_amb_diff_tex_specular2_pass(e, this, geometry, word, light, count, one, pass_flag, w14, w3c, w1c,
                            0u32, w33, w20, w64, w38));
                    } else {
                        typed_call!(FAMILY, 0x00bd_d050, add_amb_diff_tex_specular_pass(e, this, geometry, word, count, one, pass_flag, w14, w3c, w1c, 0u32,
                            w33, w20, w64, w38));
                    }
                } else if n16 == 0 {
                    let w60 = f.w(e, 0x60);
                    let w70 = f.w(e, 0x70);
                    let w40 = f.w(e, 0x40);
                    typed_call!(FAMILY, 0x00bd_e1d0, add_amb_diff_tex_pass(e, this, geometry, word, count, one, pass_flag, w14, w3c, w1c, 0u32, w33,
                        w20, w60, w64, w70, w38, w40));
                } else {
                    let light = typed_call!(draw::FAMILY, 0x00b7_0600, draw::lights::first_active_non_shadow_light(e, this, Ptr::new(iterator)));
                    typed_call!(FAMILY, 0x00bd_ca60, add_amb_diff_tex2_pass(e, this, geometry, word, light, count, one, pass_flag, w14, w3c, w1c, 0u32,
                        w33, w20, w64, w38));
                }
                f.set(e, 0x13, false);
                return Some(false);
            }
            // `00bdffb8`: the specular-10 pass.
            f.set_w(e, 0x54, 1);
            let material_black = material_is_black(e, geometry);
            let variant = material_black
                && {
                    let colour = e.mem.u32(word + 0xf8) + 0xd4;
                    !typed_call!(cell_refs::FAMILY, 0x0043_9090, cell_refs::operations::multi_bound_marker_data_differs(e, Ptr::new(colour), Ptr::new(BLACK)))
                }
                && typed_call!(render::FAMILY, 0x004a_2020, render::passes::has_flag(e, base, 0x25u32))
                && {
                    let property = f.w(e, 0x78);
                    property == 0
                        || (e.mem.u16(property + 0x18) >> 9) & 1 == 0
                        || !below_one(e, base + 0x2c)
                }
                && !typed_call!(render::FAMILY, 0x004a_2020, render::passes::has_flag(e, base, 0x1au32))
                && !typed_call!(render::FAMILY, 0x004a_2020, render::passes::has_flag(e, base, 0x1bu32))
                && !typed_call!(render::FAMILY, 0x004a_2020, render::passes::has_flag(e, base, 7u32))
                && !typed_call!(render::FAMILY, 0x004a_2020, render::passes::has_flag(e, base, 0x15u32))
                && !typed_call!(render::FAMILY, 0x004a_2020, render::passes::has_flag(e, base, 0x11u32))
                && e.mem.u32(geometry + 0xbc) == 0;
            if !variant {
                f.set_w(e, 0x54, 0);
            }
            let mut take = f.b(e, 0x18);
            if !take {
                let v = f.w(e, 0x54) as i32;
                let n = f.w(e, 0x6c) as i32;
                let (s28, s1c) = (f.b(e, 0x28), f.b(e, 0x1c));
                let middle = (n <= v + 5 && !s28 && !s1c)
                    || (n <= v + 4 && !s28 && s1c)
                    || (n <= v + 2 && s28 && !s1c);
                take = middle
                    && (e.mem.u16(f.at(0x50)) > 1 || f.b(e, 0x59))
                    && !f.b(e, 0x20)
                    && !f.b(e, 0x38)
                    && !f.b(e, 0x33)
                    && !f.b(e, 0x60)
                    && !f.b(e, 0x64)
                    && !f.b(e, 0x3c);
            }
            if take {
                let ten = u32::from(f.w(e, 0x54) != 0);
                let [w14, w3c, w1c, _, _, _] = words(e);
                let w28 = f.w(e, 0x28);
                typed_call!(FAMILY, 0x00bd_e9b0, add_amb_diff_tex_specular10_pass(e, this, geometry, word, count, one, pass_flag, w14, w3c, w28, w1c, ten));
                f.set(e, 0x13, false);
                return Some(false);
            }
            None
        };
        // The flow from `00bdfd87`.
        let mut to_specular_tail = false;
        let mut done = false;
        if f.b(e, 0x19) {
            // `00be0660`: the landscape passes.
            let w33 = f.w(e, 0x33);
            let w59 = f.w(e, 0x59);
            e.call(0x00bd_f3e0, &args![this, geometry, word, count, one, pass_flag, w59, w33]);
            done = true;
        } else if !f.b(e, 0x46) {
            done = true;
        }
        let mut stage = if done { 3 } else { 0 };
        if stage == 0 {
            if !f.b(e, 0x54) {
                stage = 2;
            } else if e.global::<u8>(SETTING_011F9422) != 0 {
                stage = 1;
            } else if !f.b(e, 0x18) && !f.b(e, 0x68) {
                if !f.b(e, 0x32) {
                    stage = 4;
                } else if !f.b(e, 0x37) || f.b(e, 0x47) || f.b(e, 0x70) {
                    stage = 1;
                }
            }
        }
        if stage == 0 {
            match main_tables(e) {
                Some(_) => stage = 6,
                None => stage = 1,
            }
        }
        if stage == 1 {
            // `00be017b`.
            if !f.b(e, 0x32) {
                stage = 4;
            } else {
                let byte_9427 = e.global::<u8>(SETTING_011F9427) != 0;
                let ambient = f.b(e, 0x37)
                    && !(f.b(e, 0x1c) && byte_9427)
                    && (e.mem.u16(f.at(0x50)) <= 1 || f.b(e, 0x18));
                if ambient {
                    let n16 = e.mem.u16(f.at(0x50));
                    let w14 = f.w(e, 0x14);
                    let w3c = f.w(e, 0x3c);
                    let w1c = f.w(e, 0x1c);
                    let w33 = f.w(e, 0x33);
                    let w20 = f.w(e, 0x20);
                    let w38 = f.w(e, 0x38);
                    if n16 == 0 {
                        let w60 = f.w(e, 0x60);
                        let w70 = f.w(e, 0x70);
                        let w40 = f.w(e, 0x40);
                        typed_call!(FAMILY, 0x00bd_e1d0, add_amb_diff_tex_pass(e, this, geometry, word, count, one, pass_flag, w14, w3c, w1c, 0u32,
                            w33, w20, w60, w64, w70, w38, w40));
                    } else {
                        let light = typed_call!(draw::FAMILY, 0x00b7_0600, draw::lights::first_active_non_shadow_light(e, this, Ptr::new(iterator)));
                        typed_call!(FAMILY, 0x00bd_ca60, add_amb_diff_tex2_pass(e, this, geometry, word, light, count, one, pass_flag, w14, w3c, w1c,
                            0u32, w33, w20, w64, w38));
                    }
                    if f.b(e, 0x28) {
                        to_specular_tail = true;
                        stage = 5;
                    } else {
                        f.set(e, 0x13, false);
                        stage = 6;
                    }
                } else if f.b(e, 0x1c) && byte_9427 {
                    stage = 4;
                } else {
                    // `00be0279`.
                    let light = typed_call!(draw::FAMILY, 0x00b7_0600, draw::lights::first_active_non_shadow_light(e, this, Ptr::new(iterator)));
                    let w14 = f.w(e, 0x14);
                    let w3c = f.w(e, 0x3c);
                    let w1c = f.w(e, 0x1c);
                    let w33 = f.w(e, 0x33);
                    let w20 = f.w(e, 0x20);
                    if e.mem.u16(f.at(0x50)) <= 1 {
                        typed_call!(FAMILY, 0x00bd_c0d0, add_two_lights(e, this, geometry, word, light, Ptr::new(count), low8(one), Ptr::new(pass_flag), low8(w14), low8(w3c), low8(w1c), 0u32, low8(w33), low8(w20), low8(w64)); words base, geometry, word, light, count, one, pass_flag, w14, w3c, w1c, 0u32, w33, w20, w64);
                        f.set_w(e, 0x48, 0);
                    } else {
                        f.set_w(e, 0x4c, light);
                        let second = typed_call!(draw::FAMILY, 0x00b7_0700, draw::lights::next_active_non_shadow_light(e, this, Ptr::new(iterator)));
                        typed_call!(FAMILY, 0x00bd_c530, add_three_lights(e, this, geometry, word, light, second, count, one, pass_flag, w14,
                            w3c, w1c, 0u32, w33, w20, w64));
                        let left = f.w(e, 0x48).wrapping_sub(2);
                        f.set_w(e, 0x48, left);
                    }
                    f.set(e, 0x1a, false);
                    stage = 2;
                }
            }
        }
        if stage == 4 {
            // `00be0330`.
            let w3c = f.w(e, 0x3c);
            let w40 = f.w(e, 0x40);
            let w14 = f.w(e, 0x14);
            e.call(
                PASS_00BD9540,
                &args![base, geometry, word, count, one, pass_flag, w14, w40, w3c, w64],
            );
            stage = 2;
        }
        if stage == 2 {
            // `00be035b`: the point-light passes.
            if f.b(e, 0x32) {
                let light = if f.b(e, 0x1a) {
                    let w14 = f.w(e, 0x14);
                    e.call(
                        PASS_00BD9840,
                        &args![base, geometry, word, count, one, pass_flag, w14, 0u32, 0u32, w64],
                    );
                    typed_call!(draw::FAMILY, 0x00b7_0600, draw::lights::first_active_non_shadow_light(e, this, Ptr::new(iterator)))
                } else {
                    typed_call!(draw::FAMILY, 0x00b7_0700, draw::lights::next_active_non_shadow_light(e, this, Ptr::new(iterator)))
                };
                f.set_w(e, 0x40, light);
                let mut light = light;
                while light != 0 {
                    let w14 = f.w(e, 0x14);
                    let w1c = f.w(e, 0x1c);
                    let w20 = f.w(e, 0x20);
                    if f.w(e, 0x48) <= 2 {
                        let second = typed_call!(draw::FAMILY, 0x00b7_0700, draw::lights::next_active_non_shadow_light(e, this, Ptr::new(iterator)));
                        let first = f.w(e, 0x40);
                        typed_call!(FAMILY, 0x00bd_da20, add_diffuse_pt2_pass(e, this, geometry, first, second, count, one, pass_flag, w14, w1c,
                            0u32, w20, w64));
                        let left = f.w(e, 0x48);
                        f.set_w(e, 0x48, if left <= 1 { 0 } else { left - 2 });
                    } else {
                        let second = typed_call!(draw::FAMILY, 0x00b7_0700, draw::lights::next_active_non_shadow_light(e, this, Ptr::new(iterator)));
                        f.set_w(e, 0x4c, second);
                        let third = typed_call!(draw::FAMILY, 0x00b7_0700, draw::lights::next_active_non_shadow_light(e, this, Ptr::new(iterator)));
                        let first = f.w(e, 0x40);
                        let second = f.w(e, 0x4c);
                        typed_call!(FAMILY, 0x00bd_dbc0, add_diffuse_pt3_pass(e, this, geometry, first, second, third, count, one, pass_flag, w14,
                            w1c, 0u32, w20, w64));
                        let left = f.w(e, 0x48).wrapping_sub(3);
                        f.set_w(e, 0x48, left);
                    }
                    light = typed_call!(draw::FAMILY, 0x00b7_0700, draw::lights::next_active_non_shadow_light(e, this, Ptr::new(iterator)));
                    f.set_w(e, 0x40, light);
                }
            }
            // `00be0483`: the texture pass.
            if f.b(e, 0x37) {
                let w38 = f.w(e, 0x38);
                let w20 = f.w(e, 0x20);
                let w74 = f.w(e, 0x74);
                let w1c = f.w(e, 0x1c);
                let w14 = f.w(e, 0x14);
                typed_call!(FAMILY, 0x00bd_dd80, add_texture_pass(e, this, geometry, word, count, one, pass_flag, w14, 0u32, w1c, w74, w64, 0u32,
                    w20, w38));
            }
            if f.b(e, 0x28) {
                to_specular_tail = true;
            }
            stage = if to_specular_tail { 5 } else { 6 };
        }
        if stage == 5 {
            // `00be04ce`: the specular passes.
            let lit = f.b(e, 0x31);
            let left = f.w(e, 0x6c);
            f.set_w(e, 0x28, left);
            if lit {
                let w38 = f.w(e, 0x38);
                let w14 = f.w(e, 0x14);
                let w20 = f.w(e, 0x20);
                let w33 = f.w(e, 0x33);
                typed_call!(FAMILY, 0x00bd_ef40, add_specular_pass(e, this, geometry, word, count, one, pass_flag, w14, 0u32, w33, w20, w64, w38));
            }
            let mut light = typed_call!(draw::FAMILY, 0x00b7_0600, draw::lights::first_active_non_shadow_light(e, this, Ptr::new(iterator)));
            f.set_w(e, 0x50, light);
            while light != 0 {
                let left = f.w(e, 0x28) as i32;
                let w38 = f.w(e, 0x38);
                let w14 = f.w(e, 0x14);
                let w20 = f.w(e, 0x20);
                if left > 2 {
                    let second = typed_call!(draw::FAMILY, 0x00b7_0700, draw::lights::next_active_non_shadow_light(e, this, Ptr::new(iterator)));
                    f.set_w(e, 0x74, second);
                    let third = typed_call!(draw::FAMILY, 0x00b7_0700, draw::lights::next_active_non_shadow_light(e, this, Ptr::new(iterator)));
                    let first = f.w(e, 0x50);
                    let second = f.w(e, 0x74);
                    typed_call!(FAMILY, 0x00bd_dfb0, add_specular_pt3_pass(e, this, geometry, first, second, third, count, one, pass_flag, w14, w20,
                        w64, w38));
                    f.set_w(e, 0x28, (left - 3) as u32);
                } else if left > 1 {
                    let second = typed_call!(draw::FAMILY, 0x00b7_0700, draw::lights::next_active_non_shadow_light(e, this, Ptr::new(iterator)));
                    let first = f.w(e, 0x50);
                    typed_call!(FAMILY, 0x00bd_de10, add_specular_pt2_pass(e, this, geometry, first, second, count, one, pass_flag, w14, w20, w64, w38));
                    f.set_w(e, 0x28, (left - 2) as u32);
                } else if left > 0 {
                    let w33 = f.w(e, 0x33);
                    let first = f.w(e, 0x50);
                    typed_call!(FAMILY, 0x00bd_ef40, add_specular_pass(e, this, geometry, first, count, one, pass_flag, w14, 0u32, w33, w20, w64,
                        w38));
                    f.set_w(e, 0x28, (left - 1) as u32);
                }
                light = typed_call!(draw::FAMILY, 0x00b7_0700, draw::lights::next_active_non_shadow_light(e, this, Ptr::new(iterator)));
                f.set_w(e, 0x50, light);
            }
            stage = 6;
        }
        let mut mark_last = true;
        if stage == 6 {
            // `00be061d`: the envmap pass.
            if f.b(e, 0x1b) {
                let light = typed_call!(draw::FAMILY, 0x00b7_0600, draw::lights::first_active_non_shadow_light(e, this, Ptr::new(iterator)));
                let w80 = f.w(e, 0x80);
                let w7c = f.w(e, 0x7c);
                let w14 = f.w(e, 0x14);
                typed_call!(FAMILY, 0x00bd_bf60, add_envmap_pass(e, this, geometry, word, light, count, one, pass_flag, w14, w7c, w80));
                mark_last = false;
            }
        }
        // `00be0685`.
        let mut closing = !mark_last;
        if mark_last {
            if !f.b(e, 0x13) {
                let list = e.mem.u32(base + 0x3c);
                if e.mem.u32(list + 0x10) != 0 && !f.b(e, 0x19) {
                    let pass = last_pass(e, this);
                    let pass_enum = e.mem.u16(pass + 4);
                    if pass_enum != 0x252 && pass_enum != 0x254 {
                        e.mem.set_u8(pass + 8, 1);
                    }
                }
            } else if !f.b(e, 0x19) {
                closing = true;
            }
        }
        if closing {
            // `00be06cb`.
            let w68 = f.w(e, 0x68);
            let w14 = f.w(e, 0x14);
            e.call(
                PASS_00BD9BC0,
                &args![base, geometry, count, one, pass_flag, w14, w64, w68],
            );
        }
        if e.mem.u32(base + 0xdc) != 0 {
            let w14 = f.w(e, 0x14);
            typed_call!(FAMILY, 0x00bd_c030, add_extra_pass(e, this, geometry, Ptr::new(count), low8(one), Ptr::new(pass_flag), low8(w14)); words base, geometry, count, one, pass_flag, w14);
            hint_last(e, this, 1);
        }
        if e.global::<u8>(SETTING_011F9422) != 0 {
            if f.w(e, 0x84) != 0 {
                let w3c = f.w(e, 0x3c);
                let w14 = f.w(e, 0x14);
                e.call(PASS_00BDB380, &args![base, geometry, count, one, w14, w3c]);
            }
            if !f.b(e, 0x64)
                && !f.b(e, 0x70)
                && !f.b(e, 0x20)
                && !f.b(e, 0x60)
                && !f.b(e, 0x19)
                && !f.b(e, 0x38)
            {
                let w14 = f.w(e, 0x14);
                e.call(PASS_00BDA030, &args![base, geometry, count, one, w14]);
            }
        }
        // `00be078f`: the default accumulation hint.
        let hint: u8 = if f.b(e, 0x30) {
            0xa
        } else if f.b(e, 0x45) {
            4
        } else if f.b(e, 0x68) {
            if below_one(e, base + 0x2c) {
                0xe
            } else {
                1
            }
        } else {
            0
        };
        let list = e.mem.u32(base + 0x3c);
        if list != 0 {
            let mut index = 0u32;
            while index < e.mem.u32(e.mem.u32(base + 0x3c) + 0x10) {
                let list = e.mem.u32(base + 0x3c);
                let pass = e.mem.u32(e.mem.u32(list + 4) + 4 * index);
                if e.mem.u8(pass + 6) == 0 {
                    e.mem.set_u8(pass + 6, hint);
                }
                index += 1;
            }
        }
    });
}

/// A pass of `kind` added to the array at `array` (`RenderPassArray::Add`: geometry, kind,
/// then six words).
fn add_pass_to(e: &mut Engine, array: u32, geometry: u32, kind: u32, words: [u32; 6]) {
    e.call(
        RENDER_PASS_ARRAY_ADD,
        &args![array, geometry, kind, words[0], words[1], words[2], words[3], words[4], words[5]],
    );
}

// Typed from 00bdc030
/// Unnamed in the engine map (unit `bsshaderpplightingproperty_passes_2x.cpp`), `thiscall`,
/// five words (a geometry, a u16 counter, a byte, a byte flag by address, a byte): with the
/// third word's byte 1 a pass 0x251 (0x250 when the fifth's byte is clear) is added to the
/// passes (+0x3c) with the flag byte, else the counter goes up; the flag byte is cleared.
/// Answers 0.
pub fn add_extra_pass(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    counter: Ptr,
    add: u8,
    flag: Ptr,
    second: u8,
) -> u32 {
    let kind = if second != 0 { 0x251 } else { 0x250 };
    if add == 1 {
        let byte = u32::from(e.mem.u8(flag.addr()));
        let array = e.mem.u32(this.addr() + PASSES);
        add_pass_to(e, array, geometry, kind, [byte, 0, 0, 0, 0, 0]);
    } else {
        let count = e.mem.u16(counter.addr()).wrapping_add(1);
        e.mem.set_u16(counter.addr(), count);
    }
    e.mem.set_u8(flag.addr(), 0);
    0
}

// Typed from 00bdc0d0
/// Unnamed in the engine map (unit `bsshaderpplightingproperty_passes_2x.cpp`), `thiscall`,
/// thirteen words: a geometry, two words passed on, a u16 counter, a byte, a byte flag by
/// address and seven bytes (the tenth word not read). The seventh, eighth, ninth, eleventh,
/// twelfth and thirteenth bytes pick a pass kind 0xd7 to 0xe8 (some combinations add none and
/// leave the counter); with the fifth byte 1 that pass is added to the passes (+0x3c) with
/// (1, 2, the two words, 0, 0), else the counter goes up. The flag byte is cleared. Answers 0.
#[allow(clippy::too_many_arguments)]
pub fn add_two_lights(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    first: u32,
    second: u32,
    counter: Ptr,
    add: u8,
    flag: Ptr,
    a: u8,
    b: u8,
    c: u8,
    _unused_9: u32,
    d: u8,
    f: u8,
    g: u8,
) -> u32 {
    let pick = |yes: u32, no: u32, test: u8| if test == 0 { yes } else { no };
    let kind = if a == 0 {
        if b == 0 {
            if c == 0 {
                if f == 0 {
                    Some(if d == 0 {
                        pick(0xd7, 0xdf, g)
                    } else {
                        pick(0xe0, 0xe8, g)
                    })
                } else {
                    Some(pick(0xd9, 0xe2, d))
                }
            } else {
                Some(pick(0xdb, 0xe4, d))
            }
        } else if c != 0 {
            None
        } else {
            Some(pick(0xd8, 0xe1, d))
        }
    } else if b == 0 {
        if c == 0 {
            if f != 0 {
                None
            } else {
                Some(pick(0xdc, 0xe5, d))
            }
        } else {
            Some(pick(0xde, 0xe7, d))
        }
    } else if c != 0 {
        None
    } else {
        Some(pick(0xdd, 0xe6, d))
    };
    if let Some(kind) = kind {
        if add == 1 {
            let array = e.mem.u32(this.addr() + PASSES);
            add_pass_to(e, array, geometry, kind, [1, 2, first, second, 0, 0]);
            e.mem.set_u8(flag.addr(), 0);
            return 0;
        }
        let count = e.mem.u16(counter.addr()).wrapping_add(1);
        e.mem.set_u16(counter.addr(), count);
    }
    e.mem.set_u8(flag.addr(), 0);
    0
}

// Typed from 00bde170
/// `BSShaderPPLightingProperty::AddLocalMapPass_2x` (Xbox PDB), `thiscall`, three words (a
/// geometry, two bytes): when the array at +0x48 has no passes (+0x10), adds a pass 0x1ee
/// (third byte set), 0x1ec (second clear) or 0x1ed to it with (1, 0, 0, 0, 0, 0).
pub fn add_local_map_pass(e: &mut Engine, this: Ptr, geometry: u32, second: u8, third: u8) {
    let array = e.mem.u32(this.addr() + 0x48);
    if e.mem.u32(array + 0x10) != 0 {
        return;
    }
    let kind = if third != 0 {
        0x1ee
    } else if second == 0 {
        0x1ec
    } else {
        0x1ed
    };
    add_pass_to(e, array, geometry, kind, [1, 0, 0, 0, 0, 0]);
}

// Typed from 00bdf6c0
/// Unnamed in the engine map (unit `bsshaderpplightingproperty_passes_2x.cpp`), `thiscall`,
/// two words (a geometry, a byte): adds to the array at +0x54 a pass 0x22f (flag 0x4000 of
/// +0x20), 0x61 (bit 1 of +0x24), or without the byte 0x63 when the geometry's +0x9c has bit 9
/// of its u16 +0x18 set and else 0x62 (with the byte, none); then with passes in that array
/// (+0x10) its first pass's byte +6 becomes 10 (bit 1 or 2 of +0x24), 1 or 4 (flag 0x4000000
/// of +0x20, by bit 21 of +0x24) or 0.
pub fn add_hinted_pass(e: &mut Engine, this: Ptr, geometry: u32, skip: u8) {
    let base = this.addr();
    let kind = if e.mem.u32(base + 0x20) & 0x4000 != 0 {
        Some(0x22f)
    } else if e.mem.u8(base + 0x24) & 2 != 0 {
        Some(0x61)
    } else if skip != 0 {
        None
    } else {
        let data = e.mem.u32(geometry + 0x9c);
        if data != 0 && (e.mem.u16(data + 0x18) >> 9) & 1 != 0 {
            Some(0x63)
        } else {
            Some(0x62)
        }
    };
    if let Some(kind) = kind {
        let array = e.mem.u32(base + 0x54);
        add_pass_to(e, array, geometry, kind, [1, 0, 0, 0, 0, 0]);
    }
    let array = e.mem.u32(base + 0x54);
    if e.mem.u32(array + 0x10) == 0 {
        return;
    }
    let pass = e.mem.u32(e.mem.u32(array + 4));
    let flags = e.mem.u32(base + 0x24);
    let hint = if flags & 2 != 0 || flags & 4 != 0 {
        10
    } else if e.mem.u32(base + 0x20) & 0x400_0000 != 0 {
        if flags & 0x20_0000 != 0 {
            1
        } else {
            4
        }
    } else {
        0
    };
    e.mem.set_u8(pass + 6, hint);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00bd_c030, add_extra_pass(Ptr, u32, Ptr, u8, Ptr, u8) -> u32),
        entry!(
            0x00bd_c0d0,
            add_two_lights(Ptr, u32, u32, u32, Ptr, u8, Ptr, u8, u8, u8, u32, u8, u8, u8) -> u32
        ),
        entry!(0x00bd_e170, add_local_map_pass(Ptr, u32, u8, u8)),
        entry!(0x00bd_f6c0, add_hinted_pass(Ptr, u32, u8)),
        entry!(
            0x00bd_bf60,
            add_envmap_pass(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(
            0x00bd_c530,
            add_three_lights(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(
            0x00bd_ca60,
            add_amb_diff_tex2_pass(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(
            0x00bd_d050,
            add_amb_diff_tex_specular_pass(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(
            0x00bd_d520,
            add_amb_diff_tex_specular2_pass(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(
            0x00bd_da20,
            add_diffuse_pt2_pass(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(
            0x00bd_dbc0,
            add_diffuse_pt3_pass(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(
            0x00bd_dd80,
            add_texture_pass(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(
            0x00bd_de10,
            add_specular_pt2_pass(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(
            0x00bd_dfb0,
            add_specular_pt3_pass(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(
            0x00bd_e1d0,
            add_amb_diff_tex_pass(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(
            0x00bd_e9b0,
            add_amb_diff_tex_specular10_pass(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(
            0x00bd_ef40,
            add_specular_pass(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(0x00bd_f650, add_depth_map_pass(Ptr, u32, u32, u32, u32)),
        entry!(
            0x00bd_f790,
            get_render_passes(Ptr, u32, u32, u32, u32, u32, u32)
        ),
    ]
}
