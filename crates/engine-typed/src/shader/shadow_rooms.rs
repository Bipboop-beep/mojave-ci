//! BSShader: shadow rooms.
use super::layout::ShadowSceneNode;
use super::FAMILY;
use engine_core::prelude::*;

use engine_core::types::{NiTListItem, NiTPointerList};

const LIGHT_LIST: u32 = 0xb4;

const SHADOW_LIGHT_LIST: u32 = 0xc0;

const SHADOW_SCENE_NODE_VTABLE: u32 = 0x010a_dcf8;

const FIXED_STRING_MAKE: u32 = 0x00a5_b690;

const NAME_TEXT: u32 = 0x010a_dce0;

const FIXED_STRING_NONE: u32 = 0x0109_b220;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const POINT: u32 = 0x011f_426c;

const COLOR: u32 = 0x011f_4998;

const FOG_DISTANCE: u32 = 0x010a_d6e0;

const FOG_COLOR: u32 = 0x0101_6248;

const LIGHT_SP_LIGHT: u32 = 0xf8;

const AV_WORLD_TRANSLATE: u32 = 0x8c;

const LIGHT_CAST_SHADOW: u32 = 0xec;

const ITEM_FREE_LIST: u32 = 0x011c_5f58;

const ITEM_LOCK: u32 = 0x011c_5f80;

const ITEM_LOCK_COUNT: u32 = 0x011c_5f84;

const LIGHT_LIST_COUNT: u32 = 0xbc;

const QUARTER: u32 = 0x0102_90b0;

const THREE_QUARTERS: u32 = 0x0101_de30;

const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;

const SHADOW_SCENE_NODE_RTTI: u32 = 0x011f_9e80;

const TEXT_LIGHT_COUNT: u32 = 0x010a_dcd4;

const TEXT_SHADOW_LIGHT_COUNT: u32 = 0x010a_dcc0;
fn copy_three_words(e: &mut Engine, to: u32, from: u32) {
    for i in 0..3 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

use super::bs_shader::release_reference;

fn assign(e: &mut Engine, slot: u32, object: u32) {
    let old = e.mem.u32(slot);
    if old != object {
        if old != 0 {
            release_reference(e, old);
        }
        e.mem.set_u32(slot, object);
        if object != 0 {
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
        }
    }
}

fn new_shadow_scene_light(e: &mut Engine) -> u32 {
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x250)
    );
    if memory != 0 {
        typed_call!(
            crate::lights::FAMILY,
            0x00b9_fda0,
            crate::lights::scene_light::construct(e, crate::word_as(memory))
        )
        .addr()
    } else {
        0
    }
}

fn list_head(e: &Engine, list: u32) -> u32 {
    e.get(Ptr::<NiTPointerList>::new(list), NiTPointerList::m_pkHead)
}

fn item_next(e: &Engine, item: u32) -> u32 {
    e.get(Ptr::<NiTListItem>::new(item), NiTListItem::m_pkNext)
}

fn item_element(e: &Engine, item: u32) -> u32 {
    e.get(Ptr::<NiTListItem>::new(item), NiTListItem::m_element)
}

fn x87_keep_larger(a: f64, b: f64) -> f64 {
    if b < a {
        a
    } else {
        b
    }
}

fn colour_peak(e: &Engine, colour: u32) -> u32 {
    let r = x87_load32(e.mem.u32(colour));
    let g = x87_load32(e.mem.u32(colour.wrapping_add(4)));
    let b = x87_load32(e.mem.u32(colour.wrapping_add(8)));
    let gb = x87_store32(x87_keep_larger(g, b));
    let peak = x87_store32(x87_keep_larger(r, x87_load32(gb)));
    x87_quiet_bits(peak)
}

fn unlock_items(e: &mut Engine) {
    let count = e.global::<u32>(ITEM_LOCK_COUNT).wrapping_sub(1);
    e.set_global(ITEM_LOCK_COUNT, count);
    if count == 0 {
        e.mem.set_u32_release(ITEM_LOCK, 0);
    }
}

fn occluder_active(e: &mut Engine, occluder: u32, word: u32, point: u32) -> bool {
    match e.mem.u32(occluder.wrapping_add(0x40)) {
        1 => true,
        0 => {
            typed_call!(crate::geometry::FAMILY, 0x00c3_44c0, crate::geometry::occlusion::covers_point(e, crate::word_as(occluder), crate::word_as(word), crate::word_as(point)); registers occluder, word, point)
                .u8()
                != 0
        }
        _ => false,
    }
}

fn add_active_occluders(e: &mut Engine, frustum: u32, list: u32, word: u32, point: u32) {
    let mut item = e.mem.u32(list);
    let mut started = false;
    while item != 0 {
        let occluder = item_element(e, item);
        item = item_next(e, item);
        if occluder == 0 || !occluder_active(e, occluder, word, point) {
            continue;
        }
        if !started {
            typed_call!(
                crate::culling::FAMILY,
                0x00c4_7a00,
                crate::culling::compound_build::start_group_intersection(
                    e,
                    crate::word_as(frustum)
                )
            );
            started = true;
        }
        engine_core::typed_call!(
            crate::culling::FAMILY,
            0x00c4_7d20,
            crate::culling::bscompoundfrustum::bs_compound_frustum_add_occlusion_plane(
                e,
                crate::word_as(frustum),
                crate::word_as(occluder)
            )
        );
    }
    if started {
        typed_call!(
            crate::culling::FAMILY,
            0x00c4_7ae0,
            crate::culling::compound_build::end_group(e, crate::word_as(frustum))
        );
    }
}

fn has_planes(e: &Engine, frustum: u32) -> bool {
    frustum != 0 && e.mem.u32(frustum.wrapping_add(0x28)) != 0
}

fn merge_cut(e: &mut Engine, target: u32, frustum: u32, portal: u32) {
    e.with_stack(0xa4, |e, local| {
        typed_call!(
            crate::culling::FAMILY,
            0x00c4_7660,
            crate::culling::compound_arrays::new(e, crate::word_as(local))
        );
        engine_core::typed_call!(
            crate::culling::FAMILY,
            0x00c4_8db0,
            crate::culling::bscompoundfrustum::bs_compound_frustum_build_for_portal(
                e,
                crate::word_as(local),
                crate::word_as(frustum),
                crate::word_as(portal)
            )
        );
        typed_call!(
            crate::culling::FAMILY,
            0x00c4_8800,
            crate::culling::compound_build::add_compound_frustum(
                e,
                crate::word_as(target),
                crate::word_as(local)
            )
        );
        typed_call!(
            crate::culling::FAMILY,
            0x00c4_7770,
            crate::culling::compound_arrays::destroy(e, crate::word_as(local))
        );
    });
}

fn add_tested(e: &mut Engine, frustum: u32, list: u32, test: u32, unchecked: bool) {
    let mut item = e.mem.u32(list);
    while item != 0 {
        let occluder = item_element(e, item);
        item = item_next(e, item);
        if occluder == 0 {
            continue;
        }
        if unchecked && test == 0
            || engine_core::typed_call!(
                crate::culling::FAMILY, 0x00c4_9560,
                crate::culling::bscompoundfrustum::fn_00c49560(e,
                    crate::word_as(test),
                    crate::word_as(occluder)
                ); registers test, occluder
            )
            .u8()
                != 0
        {
            engine_core::typed_call!(
                crate::culling::FAMILY,
                0x00c4_7d20,
                crate::culling::bscompoundfrustum::bs_compound_frustum_add_occlusion_plane(
                    e,
                    crate::word_as(frustum),
                    crate::word_as(occluder)
                )
            );
        }
    }
}

fn marks_flag(e: &mut Engine, frustum: u32, portal: u32) -> bool {
    if frustum == 0 || e.mem.u8(frustum.wrapping_add(0xa0)) != 0 {
        return true;
    }
    if e.mem.u32(frustum.wrapping_add(0x28)) != 0 {
        return false;
    }
    typed_call!(
        FAMILY,
        0x00b5_aa00,
        crate::shader::shader_flags::pack(e, crate::word_as(portal))
    ) == 0xf
}

fn visit_other_side(
    e: &mut Engine,
    this: Ptr<ShadowSceneNode>,
    queue: u32,
    frustum: u32,
    portal: u32,
    other: u32,
    camera: u32,
) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, crate::word_as(ITEM_LOCK), 0)
    );
    let mut item = e.global::<u32>(ITEM_FREE_LIST);
    if item == 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0043a080,
            crate::forms::forms_016::refill(e)
        );
        item = e.global::<u32>(ITEM_FREE_LIST);
    }
    let following = e.mem.u32(item);
    e.set_global(ITEM_FREE_LIST, following);
    e.mem.set_u32(item + 8, 0);
    e.mem.set_u32(item, 0);
    e.mem.set_u32(item + 4, 0);
    unlock_items(e);
    let tail = e.mem.u32(queue + 4);
    e.mem.set_u32(item + 8, other);
    e.mem.set_u32(item, 0);
    e.mem.set_u32(item + 4, tail);
    if tail != 0 {
        e.mem.set_u32(tail, item);
    } else {
        e.mem.set_u32(queue, item);
    }
    let count = e.mem.u32(queue + 8).wrapping_add(1);
    e.mem.set_u32(queue + 8, count);
    e.mem.set_u32(queue + 4, item);

    let base = this.addr();
    if other == 0 {
        let graph = e.get(this, ShadowSceneNode::pBSPortalGraph);
        let occluders = graph.wrapping_add(8);
        let node_frustum = base.wrapping_add(0x138);
        let involved = |e: &Engine| has_planes(e, frustum) || e.mem.u32(occluders + 8) != 0;
        if e.mem.u32(base.wrapping_add(0x160)) == 0 {
            if involved(e) {
                typed_call!(
                    crate::culling::FAMILY,
                    0x00c4_7a00,
                    crate::culling::compound_build::start_group_intersection(
                        e,
                        crate::word_as(node_frustum)
                    )
                );
                if has_planes(e, frustum) {
                    merge_cut(e, node_frustum, frustum, portal);
                }
            }
            engine_core::typed_call!(
                crate::culling::FAMILY,
                0x00c4_7b50,
                crate::culling::bscompoundfrustum::fn_00c47b50(
                    e,
                    crate::word_as(node_frustum),
                    crate::word_as(portal),
                    crate::word_as(0u32)
                )
            );
            add_tested(e, node_frustum, occluders, frustum, false);
            if involved(e) {
                typed_call!(
                    crate::culling::FAMILY,
                    0x00c4_7ae0,
                    crate::culling::compound_build::end_group(e, crate::word_as(node_frustum))
                );
            }

            let marks = frustum == 0
                || (e.mem.u32(frustum.wrapping_add(0x28)) == 0
                    && typed_call!(
                        FAMILY,
                        0x00b5_aa00,
                        crate::shader::shader_flags::pack(e, crate::word_as(portal))
                    ) == 0xf);
            if marks {
                e.mem.set_u8(base.wrapping_add(0x1d8), 1);
            }
        } else {
            typed_call!(
                crate::culling::FAMILY,
                0x00c4_8b90,
                crate::culling::compound_build::wrap_in_union(e, crate::word_as(node_frustum))
            );
            if involved(e) {
                typed_call!(
                    crate::culling::FAMILY,
                    0x00c4_7a00,
                    crate::culling::compound_build::start_group_intersection(
                        e,
                        crate::word_as(node_frustum)
                    )
                );
                if has_planes(e, frustum) {
                    typed_call!(
                        crate::culling::FAMILY,
                        0x00c4_8800,
                        crate::culling::compound_build::add_compound_frustum(
                            e,
                            crate::word_as(node_frustum),
                            crate::word_as(frustum)
                        )
                    );
                }
            }
            engine_core::typed_call!(
                crate::culling::FAMILY,
                0x00c4_7b50,
                crate::culling::bscompoundfrustum::fn_00c47b50(
                    e,
                    crate::word_as(node_frustum),
                    crate::word_as(portal),
                    crate::word_as(0u32)
                )
            );
            add_tested(e, node_frustum, occluders, frustum, false);
            typed_call!(
                crate::culling::FAMILY,
                0x00c4_7ae0,
                crate::culling::compound_build::end_group(e, crate::word_as(node_frustum))
            );
            if involved(e) {
                typed_call!(
                    crate::culling::FAMILY,
                    0x00c4_7ae0,
                    crate::culling::compound_build::end_group(e, crate::word_as(node_frustum))
                );
            }
        }
        return;
    }
    let mut target = e.mem.u32(other.wrapping_add(0xcc));
    if target != 0 && e.mem.u32(target.wrapping_add(0x28)) != 0 {
        typed_call!(
            crate::culling::FAMILY,
            0x00c4_8b90,
            crate::culling::compound_build::wrap_in_union(e, crate::word_as(target))
        );
        let involved =
            |e: &Engine| has_planes(e, frustum) || e.mem.u32(other.wrapping_add(0xc8)) != 0;
        if involved(e) {
            typed_call!(
                crate::culling::FAMILY,
                0x00c4_7a00,
                crate::culling::compound_build::start_group_intersection(e, crate::word_as(target))
            );
            if has_planes(e, frustum) {
                typed_call!(
                    crate::culling::FAMILY,
                    0x00c4_8800,
                    crate::culling::compound_build::add_compound_frustum(
                        e,
                        crate::word_as(target),
                        crate::word_as(frustum)
                    )
                );
            }
        }
        engine_core::typed_call!(
            crate::culling::FAMILY,
            0x00c4_7b50,
            crate::culling::bscompoundfrustum::fn_00c47b50(
                e,
                crate::word_as(target),
                crate::word_as(portal),
                crate::word_as(0u32)
            )
        );
        add_tested(e, target, other.wrapping_add(0xc0), frustum, false);
        typed_call!(
            crate::culling::FAMILY,
            0x00c4_7ae0,
            crate::culling::compound_build::end_group(e, crate::word_as(target))
        );
        if involved(e) {
            typed_call!(
                crate::culling::FAMILY,
                0x00c4_7ae0,
                crate::culling::compound_build::end_group(e, crate::word_as(target))
            );
        }
        return;
    }
    if target == 0 {
        let memory = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0xa4u32])
            .u32();
        target = if memory != 0 {
            typed_call!(
                crate::culling::FAMILY,
                0x00c4_7660,
                crate::culling::compound_arrays::new(e, crate::word_as(memory))
            )
            .addr()
        } else {
            0
        };
    }
    typed_call!(
        crate::culling::FAMILY,
        0x00c4_7980,
        crate::culling::compound::set_camera(e, crate::word_as(target), crate::word_as(camera))
    );
    let planes = e.mem.i32(frustum.wrapping_add(0x28));
    let source = if planes > 0x19 { 0 } else { frustum };
    let cut = planes > 0x19 || planes == 0;
    if !cut || e.mem.u32(other.wrapping_add(0xc8)) != 0 {
        typed_call!(
            crate::culling::FAMILY,
            0x00c4_7a00,
            crate::culling::compound_build::start_group_intersection(e, crate::word_as(target))
        );
        if has_planes(e, source) {
            merge_cut(e, target, source, portal);
        }
    }
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00c4_7b50,
        crate::culling::bscompoundfrustum::fn_00c47b50(
            e,
            crate::word_as(target),
            crate::word_as(portal),
            crate::word_as(0u32)
        )
    );
    add_tested(e, target, other.wrapping_add(0xc0), source, true);
    if has_planes(e, source) || e.mem.u32(other.wrapping_add(0xc8)) != 0 {
        if e.mem.u32(target.wrapping_add(0x28)) == 1 {
            typed_call!(
                crate::culling::FAMILY,
                0x00c4_7980,
                crate::culling::compound::set_camera(
                    e,
                    crate::word_as(target),
                    crate::word_as(camera)
                )
            );
        } else {
            typed_call!(
                crate::culling::FAMILY,
                0x00c4_7ae0,
                crate::culling::compound_build::end_group(e, crate::word_as(target))
            );
        }
    }
    if marks_flag(e, source, portal) {
        e.mem.set_u8(target.wrapping_add(0xa0), 1);
    }
    if e.mem.u32(other.wrapping_add(0xcc)) == 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_c4e0,
            crate::cell_refs::tes_p2::fn_0045c4e0(e, crate::word_as(other), crate::word_as(target))
        );
    }
}
// Typed from 00b5b610
#[allow(clippy::too_many_arguments)]
pub fn clip_edge(
    e: &mut Engine,
    this: Ptr<ShadowSceneNode>,
    ax: u32,
    ay: u32,
    az: u32,
    count: Ptr,
    first_peak: Ptr,
    second_peak: Ptr,
    bx: u32,
    by: u32,
    bz: u32,
    word: u32,
) -> f32 {
    let mut sum = x87_store32(0.0);
    let mut largest = x87_store32(0.0);
    e.mem.set_u32(count.addr(), 0);
    let mut item = list_head(e, this.addr().wrapping_add(LIGHT_LIST));
    while item != 0 {
        let light = item_element(e, item);
        item = item_next(e, item);
        if light == 0 {
            continue;
        }
        let value = f64::from(typed_call!(
            crate::lights::FAMILY,
            0x00b9_bdf0,
            crate::lights::scene_light::facing_luminance(
                e,
                crate::word_as(light),
                crate::word_as(ax),
                crate::word_as(ay),
                crate::word_as(az),
                crate::word_as(bx),
                crate::word_as(by),
                crate::word_as(bz),
                crate::word_as(word)
            )
        ));
        sum = x87_store32(x87_add(value, x87_m32(sum)));
        let running = x87_load32(sum);
        if x87_load32(largest) < running {
            let n = e.mem.u32(count.addr()).wrapping_add(1);
            e.mem.set_u32(count.addr(), n);
            largest = x87_store32(running);
        }
    }
    let running = x87_load32(sum);
    let sun = e.get(this, ShadowSceneNode::pSunLight);
    let ni_light = e.mem.u32(sun.wrapping_add(LIGHT_SP_LIGHT));
    let first = colour_peak(e, ni_light.wrapping_add(0xc8));
    e.mem.set_u32(first_peak.addr(), first);
    let quarter = f64::from_bits(e.global::<u64>(QUARTER));
    let direction = [
        e.mem.u32(ni_light.wrapping_add(0xf0)),
        e.mem.u32(ni_light.wrapping_add(0xf4)),
        e.mem.u32(ni_light.wrapping_add(0xf8)),
    ];
    let sum = x87_store32(x87_add(running, x87_mul(x87_load32(first), quarter)));
    let second = colour_peak(e, ni_light.wrapping_add(0xd4));
    e.mem.set_u32(second_peak.addr(), second);

    let (towards, sun_direction) = e.with_stack(0x18, |e, frame| {
        let towards = frame.addr();
        let sun_direction = frame.addr() + 0xc;
        for (i, (to, from)) in [(bx, ax), (by, ay), (bz, az)].iter().enumerate() {
            let difference = x87_store32(x87_sub(x87_load32(*to), x87_m32(*from)));
            e.mem
                .set_u32(towards + 4 * u32::try_from(i).unwrap(), difference);
            e.mem
                .set_u32(sun_direction + 4 * u32::try_from(i).unwrap(), direction[i]);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(towards))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(sun_direction))
        );
        let read =
            |e: &Engine, base: u32| [e.mem.u32(base), e.mem.u32(base + 4), e.mem.u32(base + 8)];
        (read(e, towards), read(e, sun_direction))
    });
    let scale = x87_load64(e.global::<u64>(THREE_QUARTERS));

    let scaled_x = x87_store32(x87_mul(x87_load32(towards[0]), scale));
    let scaled_y = x87_store32(x87_mul(x87_load32(towards[1]), scale));
    let scaled_z = x87_store32(x87_mul(scale, x87_m32(towards[2])));
    let dot = x87_add(
        x87_mul(x87_load32(sun_direction[1]), x87_m32(scaled_y)),
        x87_mul(x87_load32(scaled_x), x87_m32(sun_direction[0])),
    );
    let dot = x87_add(
        dot,
        x87_mul(x87_load32(sun_direction[2]), x87_m32(scaled_z)),
    );
    let c = x87_store32(dot);
    let c = x87_store32(x87_add(x87_load32(c), quarter));
    let value = x87_load32(c);
    let c = if 1.0 < value {
        x87_store32(1.0)
    } else {
        x87_store32(value)
    };
    let value = x87_load32(c);
    let c = if value < 0.0 {
        x87_store32(0.0)
    } else {
        x87_store32(value)
    };
    let rest = x87_store32(x87_sub(1.0, x87_m32(c)));
    let result = x87_store32(x87_add(
        x87_mul(x87_load32(rest), x87_m32(second)),
        x87_m32(sum),
    ));
    x87_quiet(f32::from_bits(result))
}

// Typed from 00b5c7d0
pub fn viewer_strings(e: &mut Engine, this: Ptr<ShadowSceneNode>, strings: Ptr) {
    let list = strings.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_ea70,
        crate::nimain::node::get_viewer_strings(e, crate::word_as(this), crate::word_as(strings))
    );
    let add = |e: &mut Engine, slot: u32| {
        let index = u32::from(e.mem.u16(list + 0xa));
        if index >= u32::from(e.mem.u16(list + 8)) {
            let grow = u32::from(e.mem.u16(list + 0xe));
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_ad30,
                crate::ai::run_0096ad00::fn_0096ad30(
                    e,
                    crate::word_as(list),
                    crate::word_as(grow.wrapping_add(index))
                )
            );
        }
        typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(list),
                crate::word_as(index),
                crate::word_as(slot)
            )
        );
    };
    let shadow_lights = e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(SHADOW_SCENE_NODE_RTTI);
        let text = typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name))).addr();
        e.mem.set_u32(slot, text);
        add(e, slot);
        let lights = e.mem.u32(this.addr().wrapping_add(LIGHT_LIST_COUNT));
        let text = typed_call!(crate::nimain::FAMILY, 0x00a7_d490, crate::nimain::viewer_strings::u16_value(e, crate::word_as(TEXT_LIGHT_COUNT), crate::word_as(lights)); words TEXT_LIGHT_COUNT, lights).addr();
        e.mem.set_u32(slot, text);
        add(e, slot);
        let lights = e.mem.u32(this.addr().wrapping_add(LIGHT_LIST_COUNT));
        e.mem.set_u32(slot, 0);
        let mut index = 0u32;
        while i32::from_ne_bytes(index.to_ne_bytes()) < i32::try_from(lights & 0xffff).unwrap() {
            let position = index & 0xffff;
            let light = if position >= lights {
                0
            } else {
                let mut item = list_head(e, this.addr().wrapping_add(LIGHT_LIST));
                let mut light = item_element(e, item);
                item = item_next(e, item);
                let mut steps = position;
                while steps != 0 {
                    steps -= 1;
                    light = item_element(e, item);
                    item = item_next(e, item);
                }
                light
            };
            if e.mem.u8(light.wrapping_add(LIGHT_CAST_SHADOW)) != 0 {
                let n = e.mem.u32(slot).wrapping_add(1);
                e.mem.set_u32(slot, n);
            }
            index = index.wrapping_add(1);
        }
        e.mem.u32(slot)
    });
    let text = typed_call!(
        crate::nimain::FAMILY,
        0x00a7_d4d0,
        crate::nimain::viewer_strings::i32_value(
            e,
            crate::word_as(TEXT_SHADOW_LIGHT_COUNT),
            crate::word_as(shadow_lights)
        )
    )
    .addr();
    let index = e.mem.u16(list + 0xa);
    if index >= e.mem.u16(list + 8) {
        let grow = u32::from(e.mem.u16(list + 0xe));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(list),
                crate::word_as(grow.wrapping_add(u32::from(index)))
            )
        );
    }
    let element = |e: &Engine| {
        e.mem
            .u32(list + 4)
            .wrapping_add(u32::from(index).wrapping_mul(4))
    };
    if index >= e.mem.u16(list + 0xa) {
        e.mem.set_u16(list + 0xa, index.wrapping_add(1));
        if text != 0 {
            let used = e.mem.u16(list + 0xc).wrapping_add(1);
            e.mem.set_u16(list + 0xc, used);
        }
    } else if text != 0 {
        if e.mem.u32(element(e)) == 0 {
            let used = e.mem.u16(list + 0xc).wrapping_add(1);
            e.mem.set_u16(list + 0xc, used);
        }
    } else if e.mem.u32(element(e)) != 0 {
        let used = e.mem.u16(list + 0xc).wrapping_add(0xffff);
        e.mem.set_u16(list + 0xc, used);
    }
    let at = element(e);
    e.mem.set_u32(at, text);
}

// Typed from 00b5e0f0
pub fn construct(e: &mut Engine, this: Ptr<ShadowSceneNode>) -> Ptr<ShadowSceneNode> {
    let base = this.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_ecb0,
        crate::scene::node::node_new(e, crate::word_as(base), 0)
    );
    e.mem.set_u32(base, SHADOW_SCENE_NODE_VTABLE);

    for list in [LIGHT_LIST, SHADOW_LIGHT_LIST] {
        e.mem.set_u32(base + list + 8, 0);
        e.mem.set_u32(base + list, 0);
        e.mem.set_u32(base + list + 4, 0);
    }
    e.set(this, ShadowSceneNode::kShadowLightActiveFenceObject, 0);
    e.set(this, ShadowSceneNode::kShadowLightFadingInFenceObject, 0);

    for list in [0xe4u32, 0xf0, 0xfc, 0x108, 0x114] {
        e.mem.set_u32(base + list + 8, 0);
        e.mem.set_u32(base + list, 0);
        e.mem.set_u32(base + list + 4, 0);
    }
    e.set(this, ShadowSceneNode::pWindowReflectionEnvMap, 0);
    e.set(this, ShadowSceneNode::spCubeMapCamera, 0);
    e.set(this, ShadowSceneNode::spFog, 0);
    typed_call!(
        crate::culling::FAMILY,
        0x00c4_7660,
        crate::culling::compound_arrays::new(e, crate::word_as(base + 0x138))
    );

    let name = e.call(FIXED_STRING_MAKE, &args![NAME_TEXT]).u32();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), name);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(e, crate::word_as(base), crate::word_as(slot))
        );
        let name = e.mem.u32(slot.addr());
        if name != e.global::<u32>(FIXED_STRING_NONE) {
            e.call(IMPORT_INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
        }
    });
    typed_call!(
        crate::scene_node::FAMILY,
        0x00e7_4d40,
        crate::scene_node::lists::remove_all(e, crate::word_as(base + LIGHT_LIST))
    );
    typed_call!(
        crate::scene_node::FAMILY,
        0x00e7_4d40,
        crate::scene_node::lists::remove_all(e, crate::word_as(base + SHADOW_LIGHT_LIST))
    );

    let map = e.get(this, ShadowSceneNode::pWindowReflectionEnvMap);
    if map != 0 {
        release_reference(e, map);
        e.set(this, ShadowSceneNode::pWindowReflectionEnvMap, 0);
    }
    e.set(this, ShadowSceneNode::iCurrentCubeMapFace, 0);
    e.set(this, ShadowSceneNode::bDisableLightUpdate, 0);
    e.set(this, ShadowSceneNode::bVisibleUnboundSpace, 1);
    copy_three_words(e, base + 0x1f0, POINT);
    e.set(this, ShadowSceneNode::pBSPortalGraph, 0);

    let light = new_shadow_scene_light(e);
    assign(e, base + 0xd8, light);
    let light = new_shadow_scene_light(e);
    assign(e, base + 0xdc, light);
    e.set(this, ShadowSceneNode::kShadowLightActiveFence, 0);
    e.set(this, ShadowSceneNode::kShadowLightFadingInFence, 0);

    let memory = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xfc)
    );
    let directional = if memory != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_5c20,
            crate::nimain::directional_light::construct(e, crate::word_as(memory))
        )
        .addr()
    } else {
        0
    };
    copy_three_words(e, directional.wrapping_add(0xc8), COLOR);
    let count = e.mem.u32(directional.wrapping_add(0xa8)).wrapping_add(1);
    e.mem.set_u32(directional.wrapping_add(0xa8), count);
    copy_three_words(e, directional.wrapping_add(0xd4), COLOR);
    let count = e.mem.u32(directional.wrapping_add(0xa8)).wrapping_add(1);
    e.mem.set_u32(directional.wrapping_add(0xa8), count);
    let sun = new_shadow_scene_light(e);
    e.set(this, ShadowSceneNode::pSunLight, sun);
    typed_call!(
        crate::lights::FAMILY,
        0x00b9_dda0,
        crate::lights::scene_light::set_light(e, crate::word_as(sun), crate::word_as(directional))
    );

    let flags = e.get(this, ShadowSceneNode::m_uFlags);
    e.set(this, ShadowSceneNode::m_uFlags, flags | 0x800);
    if e.get(this, ShadowSceneNode::m_kWorldBound) == 0 {
        let bound = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x10u32])
            .u32();
        e.vcall(base, 0x78, &args![bound]);
        let bound = e.get(this, ShadowSceneNode::m_kWorldBound);
        let x = e.global::<u32>(POINT);
        e.mem.set_u32(bound, x);
        let y = e.global::<u32>(POINT + 4);
        e.mem.set_u32(bound + 4, y);
        let z = e.global::<u32>(POINT + 8);
        e.mem.set_u32(bound + 0xc, 0);
        e.mem.set_u32(bound + 8, z);
    }
    let bound = e.get(this, ShadowSceneNode::m_kWorldBound);
    e.mem.set_u32(bound + 0xc, 1.0f32.to_bits());

    let flags = e.get(this, ShadowSceneNode::m_uFlags);
    e.set(this, ShadowSceneNode::m_uFlags, flags | 0x2000);
    e.set(this, ShadowSceneNode::bWireframe, 0);
    copy_three_words(e, base + 0x1e4, POINT);
    e.set(this, ShadowSceneNode::bAllowLightRemoveQueues, 1);

    let memory = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x64)
    );
    let fog = if memory != 0 {
        typed_call!(
            FAMILY,
            0x00bb_8180,
            crate::shader::fog_property::construct(e, crate::word_as(memory))
        )
        .addr()
    } else {
        0
    };
    assign(e, base + 0x134, fog);

    let distance = x87_quiet_bits(e.global::<u32>(FOG_DISTANCE));
    let fog = e.get(this, ShadowSceneNode::spFog);
    e.mem.set_u32(fog + 0x2c, distance);
    e.mem.set_u32(fog + 0x30, distance);
    let fog = e.get(this, ShadowSceneNode::spFog);
    e.mem.set_u32(fog + 0x34, distance);
    e.mem.set_u32(fog + 0x38, distance);
    let color = x87_quiet_bits(e.global::<u32>(FOG_COLOR));
    let fog = e.get(this, ShadowSceneNode::spFog);
    for offset in [0x20u32, 0x24, 0x28] {
        e.mem.set_u32(fog + offset, color);
    }
    let fog = e.get(this, ShadowSceneNode::spFog);
    for offset in [0x54u32, 0x58, 0x5c] {
        e.mem.set_u32(fog + offset, color);
    }
    this
}

// Typed from 00b5f170
pub fn visit_rooms(
    e: &mut Engine,
    this: Ptr<ShadowSceneNode>,
    start: u32,
    camera: u32,
    word: u32,
    clear_unbound: u32,
) {
    let base = this.addr();
    let node_frustum = base.wrapping_add(0x138);
    e.with_stack(0x24, |e, frame| {
        let queue = frame.addr();
        let other_list = queue + 0xc;
        let point = queue + 0x18;
        if clear_unbound & 0xff != 0 {
            e.set(this, ShadowSceneNode::bVisibleUnboundSpace, 0);
        }
        typed_call!(
            crate::culling::FAMILY,
            0x00c4_7980,
            crate::culling::compound::set_camera(
                e,
                crate::word_as(node_frustum),
                crate::word_as(camera)
            )
        );
        for word_index in 0..3u32 {
            let value = e
                .mem
                .u32(camera.wrapping_add(AV_WORLD_TRANSLATE + 4 * word_index));
            e.mem.set_u32(point + 4 * word_index, value);
        }
        let first_item = if start == 0 {
            let graph = e.get(this, ShadowSceneNode::pBSPortalGraph);
            e.set(this, ShadowSceneNode::bVisibleUnboundSpace, 1);
            if e.mem.u32(graph.wrapping_add(0x10)) != 0 {
                add_active_occluders(e, node_frustum, graph.wrapping_add(8), word, point);
            }
            let item = typed_call!(
                crate::draw_f::FAMILY,
                0x0043_a010,
                crate::draw_f::helpers::allocate_node(e, crate::word_as(queue))
            )
            .addr();
            e.mem.set_u32(item + 8, 0);
            e.mem.set_u32(item, 0);
            e.mem.set_u32(item + 4, 0);
            item
        } else {
            let memory = e
                .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0xa4u32])
                .u32();
            let frustum = if memory != 0 {
                typed_call!(
                    crate::culling::FAMILY,
                    0x00c4_7660,
                    crate::culling::compound_arrays::new(e, crate::word_as(memory))
                )
                .addr()
            } else {
                0
            };
            typed_call!(
                crate::culling::FAMILY,
                0x00c4_7980,
                crate::culling::compound::set_camera(
                    e,
                    crate::word_as(frustum),
                    crate::word_as(camera)
                )
            );
            add_active_occluders(e, frustum, start.wrapping_add(0xc0), word, point);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_c4e0,
                crate::cell_refs::tes_p2::fn_0045c4e0(
                    e,
                    crate::word_as(start),
                    crate::word_as(frustum)
                )
            );
            let item = typed_call!(
                crate::draw_f::FAMILY,
                0x0043_a010,
                crate::draw_f::helpers::allocate_node(e, crate::word_as(queue))
            )
            .addr();
            e.mem.set_u32(item + 8, start);
            e.mem.set_u32(item, 0);
            e.mem.set_u32(item + 4, 0);
            item
        };
        e.mem.set_u32(queue + 8, 1);
        e.mem.set_u32(queue + 4, first_item);
        let mut item = first_item;
        loop {
            let next = e.mem.u32(item);
            e.mem.set_u32(queue, next);
            if next != 0 {
                e.mem.set_u32(next + 4, 0);
            } else {
                e.mem.set_u32(queue + 4, 0);
            }
            let room = e.mem.u32(item + 8);
            e.mem.set_u32(item + 8, 0);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_fbf0,
                crate::dispatch::refs::lock(e, crate::word_as(ITEM_LOCK), 0)
            );
            e.mem.set_u32(item + 4, 0);
            let free = e.global::<u32>(ITEM_FREE_LIST);
            e.mem.set_u32(item, free);
            e.set_global(ITEM_FREE_LIST, item);
            unlock_items(e);
            let count = e.mem.u32(queue + 8).wrapping_sub(1);
            e.mem.set_u32(queue + 8, count);
            let graph = e.get(this, ShadowSceneNode::pBSPortalGraph);
            typed_call!(
                crate::scene_node::FAMILY,
                0x00b5_c6e0,
                crate::scene_node::lists::add_unique(
                    e,
                    crate::word_as(graph),
                    crate::word_as(room)
                )
            );
            let (frustum, portals) = if room != 0 {
                let shape = e
                    .mem
                    .u32(e.mem.u32(room.wrapping_add(0xac)).wrapping_add(0xc));
                e.mem.set_u32(shape.wrapping_add(8), 1);
                let mut object = e.mem.u32(room.wrapping_add(0xd0));
                while object != 0 {
                    let element = item_element(e, object);
                    object = item_next(e, object);
                    if element != 0 {
                        let shape = e.mem.u32(element.wrapping_add(0xc));
                        e.mem.set_u32(shape.wrapping_add(8), 1);
                    }
                }
                (e.mem.u32(room.wrapping_add(0xcc)), room.wrapping_add(0xb4))
            } else {
                let graph = e.get(this, ShadowSceneNode::pBSPortalGraph);
                e.set(this, ShadowSceneNode::bVisibleUnboundSpace, 1);
                (node_frustum, graph.wrapping_add(0x14))
            };
            engine_core::typed_call!(
                crate::culling::FAMILY,
                0x00c4_9850,
                crate::culling::bscompoundfrustum::bs_compound_frustum_prethread_op_list(
                    e,
                    crate::word_as(frustum)
                )
            );
            let mut portal_item = e.mem.u32(portals);
            while portal_item != 0 {
                let portal = item_element(e, portal_item);
                portal_item = item_next(e, portal_item);
                if portal == 0 || e.mem.u32(portal.wrapping_add(0x40)) != 0 {
                    continue;
                }
                if engine_core::typed_call!(
                    crate::culling::FAMILY, 0x00c4_9560,
                    crate::culling::bscompoundfrustum::fn_00c49560(e,
                        crate::word_as(frustum),
                        crate::word_as(portal)
                    ); registers frustum, portal
                )
                .u8()
                    == 0
                {
                    continue;
                }
                let mut other = e.mem.u32(portal.wrapping_add(0xfc));
                if other == room {
                    other = e.mem.u32(portal.wrapping_add(0x100));
                    if other == room {
                        continue;
                    }
                }
                if other != start {
                    visit_other_side(e, this, queue, frustum, portal, other, camera);
                }
                e.mem.set_u32(portal.wrapping_add(0x40), 1);
            }
            if e.mem.u32(queue + 8) == 0 {
                break;
            }
            item = e.mem.u32(queue);
        }
        typed_call!(
            crate::draw::FAMILY,
            0x00b7_1300,
            crate::draw::own::remove_all(e, crate::word_as(queue))
        );
        typed_call!(
            crate::draw::FAMILY,
            0x00b7_1300,
            crate::draw::own::remove_all(e, crate::word_as(other_list))
        );
    });
}
