//! Point-light attenuation, record loading and scene graph construction.
use super::{components, operations, tesform, FAMILY};
use crate::{
    ai, animation, cell_refs, crt, dispatch, draw_f, game_update, multibound, nimain, pathing,
    scene,
};
use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_div, x87_load32, x87_load64, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
};
const ZERO: u32 = 0x0101_2060;
const FLAGS: u32 = 0x011c_8fa0;
const LIGHT_RTTI: u32 = 0x011f_4a98;
const QUADRATIC: u32 = 0x011c_9040;
fn setting_bits(e: &mut Engine, key: u32) -> u32 {
    let at = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, key)
    );
    e.mem.u32(at)
}
fn enabled(e: &mut Engine, linear: bool) -> bool {
    if e.global::<u8>(FLAGS) & (if linear { 2 } else { 4 }) != 0 {
        return true;
    }
    let tes: u32 = e.global(0x011d_ea10);
    let interior = typed_call!(
        ai::FAMILY,
        0x005f_36f0,
        ai::movement::word_at_34(e, Ptr::new(tes))
    ) != 0;
    interior == linear
        && typed_call!(
            FAMILY,
            0x0050_e620,
            operations::test_3(e, Ptr::new(0x011c_8fc0), 1u8)
        )
}
fn quadratic_value(e: &mut Engine) -> f64 {
    typed_call!(
        cell_refs::FAMILY,
        0x0045_0410,
        cell_refs::methods::tes_query_setting_value_address_float(e, Ptr::new(QUADRATIC)); registers QUADRATIC)
    .f64()
}
fn coefficient(e: &mut Engine, radius: u32, zero: f64, linear: bool) -> f32 {
    let (multiplier, method, setting) = if linear {
        (0x011c_8fb0, 0x011c_9054, 0x011c_908c)
    } else {
        (0x011c_906c, 0x011c_907c, QUADRATIC)
    };
    let scale = x87_load32(setting_bits(e, multiplier));
    let factor = x87_store32(x87_mul(scale, f64::from(radius)));
    let method_at = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(method))
    );
    let method = e.mem.u32(method_at);
    if method == 0 {
        return f32::from_bits(x87_quiet_bits(setting_bits(e, setting)));
    }
    let t = x87_load32(factor);
    let result = if t == zero {
        x87_load64(e.global::<u64>(0x0101_6408))
    } else if linear && method == 2 {
        let value = x87_m32(setting_bits(e, setting));
        x87_div(value, x87_mul(t, x87_m32(factor)))
    } else if linear {
        let inverse = x87_div(1.0, t);
        x87_mul(x87_load32(setting_bits(e, setting)), inverse)
    } else if method == 1 {
        // This path uses the raw radius, even though the zero test used the scaled radius.
        let inverse = x87_div(1.0, f64::from(radius));
        x87_mul(quadratic_value(e), inverse)
    } else {
        let value = quadratic_value(e);
        x87_div(value, x87_mul(t, x87_m32(factor)))
    };
    f32::from_bits(x87_store32(result))
}
// Typed from 0050c350
pub fn attenuate(e: &mut Engine, key: u32, radius: u32) {
    let light = typed_call!(
        dispatch::FAMILY,
        0x0065_3270,
        dispatch::scene::cast_if(e, LIGHT_RTTI, key)
    );
    if light == 0 {
        return;
    }
    let light = Ptr::new(light);
    let constant = if e.global::<u8>(FLAGS) & 1 != 0 {
        f32::from_bits(x87_quiet_bits(setting_bits(e, 0x011c_9000)))
    } else {
        0.0
    };
    typed_call!(
        FAMILY,
        0x0050_c630,
        components::update_argument(e, light, constant)
    );
    typed_call!(
        FAMILY,
        0x0050_c660,
        components::update_argument_2(e, light, 0.0f32)
    );
    typed_call!(
        FAMILY,
        0x0050_c690,
        components::update_argument_3(e, light, 0.0f32)
    );
    let zero = e.global::<f64>(ZERO);
    if enabled(e, true) {
        let value = coefficient(e, radius, zero, true);
        typed_call!(
            FAMILY,
            0x0050_c660,
            components::update_argument_2(e, light, value)
        );
    }
    if enabled(e, false) {
        let value = coefficient(e, radius, zero, false);
        typed_call!(
            FAMILY,
            0x0050_c690,
            components::update_argument_3(e, light, value)
        );
    }
}
pub(super) fn child_count(e: &mut Engine, node: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0043_b480,
        dispatch::scene::child_count(e, Ptr::new(node)); registers node)
    .u32()
}
pub(super) fn child_at(e: &mut Engine, node: u32, index: u32) -> Ptr {
    typed_call!(
        dispatch::FAMILY,
        0x0043_b4a0,
        dispatch::scene::child(e, Ptr::new(node), index)
    )
}
// Typed from 0050d640
pub fn stop_particles(e: &mut Engine, node: u32) {
    let mut index = 0;
    while index < child_count(e, node) {
        let child = child_at(e, node, index).addr();
        index += 1;
        if child == 0 {
            continue;
        }
        if e.vcall(child, 0xc, &[]).u32() != 0 {
            typed_call!(FAMILY, 0x0050_d640, stop_particles(e, child));
        } else {
            let property = typed_call!(
                cell_refs::FAMILY,
                0x00a5_9d30,
                cell_refs::scenegraph::get_property(e, child, 2i32)
            );
            if property != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_c450,
                    crate::forms::run_004bc3d0::fn_004bc450(
                        e,
                        crate::word_as(property),
                        crate::word_as(0x011f_4998u32)
                    )
                );
            }
        }
    }
}
fn hold(e: &mut Engine, slot: Ptr, object: Ptr) {
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, slot, object)
    );
}
pub(super) fn release(e: &mut Engine, slot: Ptr) {
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, slot)
    );
}
fn held(e: &mut Engine, slot: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}
// Typed from 0050d6d0
pub fn find_light(e: &mut Engine, node: u32) -> u32 {
    if node == 0 {
        return 0;
    }
    let mut index = 0;
    while index < child_count(e, node) {
        let child = child_at(e, node, index);
        let result = e.with_stack(4, |e, slot| {
            hold(e, slot, child);
            let found = if held(e, slot) == 0 {
                None
            } else {
                let object = held(e, slot);
                let branch = e.vcall(object, 0xc, &[]).u32() != 0;
                let object = held(e, slot);
                if branch {
                    let found = typed_call!(FAMILY, 0x0050_d6d0, find_light(e, object));
                    (found != 0).then_some(found)
                } else if typed_call!(
                    draw_f::FAMILY,
                    0x0043_b300,
                    draw_f::helpers::is_kind_of(e, 0x011f_4a28u32, Ptr::new(object))
                ) {
                    Some(held(e, slot))
                } else {
                    None
                }
            };
            release(e, slot);
            found
        });
        if let Some(found) = result {
            return found;
        }
        index += 1;
    }
    0
}
use super::{fields, file_records, methods, record_values};
use crate::{ai_queries, extra_data, geometry, refr_3d, scene_node, scripts};
fn fire_allowed(e: &mut Engine, form: Ptr, reference: u32, node: u32) -> bool {
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    if e.mem.u32(form.addr() + 0xa8) & 0x20 == 0 {
        if typed_call!(
            ai_queries::FAMILY,
            0x008d_6f30,
            ai_queries::queries::word_at_40(e, reference)
        ) == 0
        {
            return true;
        }
        let position = e.vcall(reference, 0x1f4, &[]).u32();
        let water = typed_call!(
            cell_refs::FAMILY,
            0x0057_b0a0,
            cell_refs::reference_streams::tes_object_refr_get_relevant_water_height(
                e,
                Ptr::new(reference)
            ); registers reference)
        .f64();
        if x87_load32(e.mem.u32(position + 8)).partial_cmp(&water) != Some(std::cmp::Ordering::Less)
        {
            return true;
        }
    }
    if typed_call!(
        dispatch::FAMILY,
        0x0040_1170,
        dispatch::form_words::byte_at_4(e, Ptr::new(base)); registers base)
    .u32()
        == 0x1e
        && typed_call!(
            cell_refs::FAMILY,
            0x0057_8400,
            cell_refs::scene_effects::tes_object_refr_has_addon_nodes(e, node)
        )
    {
        typed_call!(
            FAMILY,
            0x0048_4a70,
            tesform::set_fire_off(e, reference, true)
        );
        typed_call!(FAMILY, 0x0050_d640, stop_particles(e, node));
    }
    e.vcall(reference, 0x100, &[]).bool() || e.mem.u32(form.addr() + 0xa8) & 0x20 == 0
}
fn lit_water(e: &mut Engine, reference: u32) -> u32 {
    let extra = typed_call!(
        scripts::FAMILY,
        0x005d_43c0,
        scripts::fields::tesscriptfunctions_member_address_at_44(e, reference)
    );
    typed_call!(
        extra_data::FAMILY,
        0x0041_f810,
        extra_data::rooms::lit_water_refs(e, extra)
    )
}
fn set_name(e: &mut Engine, object: u32, slot: Ptr, text: u32) {
    let name = typed_call!(
        cell_refs::FAMILY,
        0x0043_8170,
        cell_refs::methods::fixed_string_construct(e, slot, text)
    );
    typed_call!(
        nimain::FAMILY,
        0x00a5_b950,
        nimain::object_net::set_name(e, Ptr::new(object), name)
    );
    typed_call!(
        cell_refs::FAMILY,
        0x0043_81b0,
        cell_refs::operations::fixed_string_destruct(e, slot)
    );
}
fn allocate(e: &mut Engine, size: u32) -> u32 {
    typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, size))
}
fn attach_light(e: &mut Engine, form: Ptr, parent: u32, text: Ptr, slot: Ptr) -> u32 {
    let label = e.vcall(form.addr(), 0x130, &[]).u32();
    e.call(0x0040_6d00, &args![text, 0x104u32, 0x0102_90a4u32, label]);
    let size = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x0050_da73, &[]).unwrap_or(0xfc)
    } else {
        0xfc
    };
    let block = allocate(e, size);
    let light = if block == 0 {
        0
    } else {
        typed_call!(
            geometry::FAMILY,
            0x00a7_d670,
            geometry::nimain_objects::point_light_construct(e, Ptr::new(block))
        )
        .addr()
    };
    set_name(e, light, slot, text.addr());
    e.vcall(parent, 0xdc, &args![light, 1u32]);
    light
}
fn update_controllers(e: &mut Engine, form: Ptr, node: u32) {
    let mut current = typed_call!(
        dispatch::FAMILY,
        0x0043_b230,
        dispatch::scene::first_controller(e, Ptr::new(node))
    )
    .addr();
    while current != 0 {
        if e.vcall(current, 0x9c, &[]).bool() {
            typed_call!(
                FAMILY,
                0x0050_ddb0,
                methods::teslight_clear_offset(e, form, 1u8)
            );
            break;
        }
        current = typed_call!(
            dispatch::FAMILY,
            0x004a_8a90,
            dispatch::scene::next_controller(e, Ptr::new(current))
        );
    }
}
fn apply_vector(e: &mut Engine, light: Ptr, vector: Ptr) {
    typed_call!(
        FAMILY,
        0x0050_dd50,
        file_records::update_after_change(e, light, vector)
    );
}
// Typed from 0050d810
pub fn generate(e: &mut Engine, form: Ptr, reference: u32, node: u32, force: bool) -> u32 {
    if node == 0 || (reference != 0 && !fire_allowed(e, form, reference, node)) {
        return 0;
    }
    e.with_stack(0x140, |e, frame| {
        let color = frame;
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, color, 0u32, 0u32, 0u32)
        );
        let bytes = e.mem.u32(form.addr() + 0xa4).to_le_bytes();
        let scale = e.global::<f64>(0x0101_e568);
        for (offset, byte) in [0, 4, 8].into_iter().zip(bytes) {
            e.mem.set_u32(
                color.addr() + offset,
                x87_store32(x87_div(f64::from(byte), scale)),
            );
        }
        if e.mem.u32(form.addr() + 0xa8) & 4 != 0 {
            let src = typed_call!(
                pathing::FAMILY,
                0x004a_0bd0,
                pathing::point::negated(e, Ptr::new(color.addr()), Ptr::new(frame.addr() + 12))
            );
            for offset in [0, 4, 8] {
                let channel = e.mem.u32(src.addr() + offset);
                e.mem.set_u32(color.addr() + offset, channel);
            }
        }
        let key = typed_call!(FAMILY, 0x0050_de10, fields::teslight_read_global_u32(e));
        let holder = e.vcall(node, 0x9c, &args![key]).u32();
        let parent = if holder == 0 {
            0
        } else {
            e.vcall(holder, 0xc, &[]).u32()
        };
        let parent = if parent == 0 { node } else { parent };
        let mut light = typed_call!(FAMILY, 0x0050_d6d0, find_light(e, parent));
        if light == 0 {
            light = attach_light(e, form, parent, frame.byte_add(0x18), frame.byte_add(0x11c));
        }
        if reference != 0 {
            typed_call!(
                refr_3d::FAMILY,
                0x0057_2610,
                refr_3d::queries::fn_00572610(e, Ptr::new(reference), light)
            );
        }
        let origin = Ptr::new(0x011f_4998);
        typed_call!(
            FAMILY,
            0x004b_c280,
            record_values::update_offset(e, Ptr::new(light), origin)
        );
        apply_vector(e, Ptr::new(light), origin);
        let mut radius = x87_store32(f64::from(e.mem.u32(form.addr() + 0xa0)));
        if reference != 0 {
            radius = x87_store32(
                typed_call!(
                    cell_refs::FAMILY,
                    0x0056_8cb0,
                    cell_refs::reference_streams::tes_object_refr_get_radius(
                        e,
                        Ptr::new(reference)
                    ); registers reference)
                .f64(),
            );
        }
        let r = x87_quiet_bits(radius);
        let vector = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, frame.byte_add(0x124), r, r, r)
        );
        apply_vector(e, Ptr::new(light), Ptr::new(vector));
        typed_call!(
            game_update::FAMILY,
            0x004b_c2e0,
            game_update::cell_frame::light_set_color(e, light, color.addr())
        );
        update_controllers(e, form, node);
        // Each query can return a different list.
        let add = reference == 0
            || lit_water(e, reference) == 0
            || (lit_water(e, reference) != 0 && {
                let list = lit_water(e, reference);
                typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list))
            });
        if add {
            let cast = if force {
                1u8
            } else {
                typed_call!(
                    FAMILY,
                    0x0050_dd90,
                    fields::test_bit_0_at_a8(e, form); registers form)
                .u8()
            };
            let scene = typed_call!(
                multibound::FAMILY,
                0x0045_0b80,
                multibound::getters::shadow_scene_node(e, 0u32)
            );
            typed_call!(
                scene_node::FAMILY,
                0x00b5_c940,
                scene_node::lists::add_light(e, Ptr::new(scene), light, cast)
            );
        }
        if light != 0 {
            let [a, b, c, d, ..] = engine_core::x87::fistp_chop64(x87_load32(radius)).to_le_bytes();
            let whole = u32::from_le_bytes([a, b, c, d]);
            typed_call!(FAMILY, 0x0050_c350, attenuate(e, light, whole));
            let extra = f32::from_bits(x87_quiet_bits(e.mem.u32(form.addr() + 0xb4)));
            typed_call!(
                FAMILY,
                0x0050_dd20,
                methods::update_after_change(e, Ptr::new(light), extra)
            );
        }
        light
    })
}
fn new_node(e: &mut Engine) -> u32 {
    let block = allocate(e, 0xac);
    if block == 0 {
        return 0;
    }
    typed_call!(
        scene::FAMILY,
        0x00a5_ecb0,
        scene::node::node_new(e, Ptr::new(block), 0u32)
    )
    .addr()
}
// Typed from 0050d4c0
pub fn model_node(e: &mut Engine, form: Ptr, argument: u32) -> u32 {
    let name = e.vcall(form.addr() + 0x3c, 0x14, &[]).u32();
    let object = if typed_call!(
        FAMILY,
        0x0044_a670,
        super::debug_string::text_length(e, name)
    ) == 0
    {
        new_node(e)
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_fe50,
            crate::forms::run_0050fe50::fn_0050fe50(
                e,
                crate::word_as(form),
                crate::word_as(argument)
            )
        )
    };
    if object == 0 || e.vcall(object, 0xc, &[]).u32() != 0 {
        return object;
    }
    let root = new_node(e);
    e.vcall(root, 0xdc, &args![object, 1u32]);
    root
}
fn has_model(e: &mut Engine, form: Ptr) -> bool {
    let model = form.addr() + 0x3c;
    typed_call!(
        FAMILY,
        0x0048_cee0,
        super::component_parts::string_part_length(e, model)
    ) != 0
}
// Typed from 0050d250
pub fn clone_3d(e: &mut Engine, form: Ptr, reference: u32) -> u32 {
    e.with_stack(0x30, |e, frame| {
        let model = frame.byte_add(4);
        let process = frame.byte_add(0x10);
        hold(e, frame, Ptr::new(0));
        let source = e.vcall(form.addr(), 0x174, &args![reference]).u32();
        hold(e, model, Ptr::new(source));
        if held(e, model) == 0 {
            release(e, model);
            release(e, frame);
            return 0;
        }
        let size = e.call(0x0047_4cb0, &args![form]).u32().wrapping_add(0x10);
        e.with_stack(size, |e, _| {
            let mut node = 0;
            if !has_model(e, form) {
                let object = held(e, model);
                node = e.vcall(object, 0x10, &[]).u32();
                if node != 0 {
                    let name = e.vcall(form.addr(), 0x130, &[]).u32();
                    set_name(e, node, frame.byte_add(8), name);
                }
            }
            if typed_call!(
                game_update::FAMILY,
                0x0050_d4a0,
                game_update::readers::flag_10(e, form.addr())
            ) && reference != 0
            {
                typed_call!(
                    pathing::FAMILY,
                    0x0069_3ef0,
                    pathing::navmesh_loadsave::info_flag_10(e, Ptr::new(reference), true)
                );
            }
            let scale = if reference == 0 {
                1.0f32
            } else {
                let scale = typed_call!(
                    cell_refs::FAMILY,
                    0x0056_7400,
                    cell_refs::refr_ownership::scale(e, reference); registers reference)
                .f64();
                f32::from_bits(x87_quiet_bits(x87_store32(scale)))
            };
            typed_call!(
                cell_refs::FAMILY,
                0x004a_d050,
                cell_refs::operations::bipedanim_query_argument(e, process, scale)
            );
            if has_model(e, form) {
                let object = held(e, model);
                node = typed_call!(
                    nimain::FAMILY,
                    0x00a5_d2c0,
                    nimain::object::clone_with_process(e, Ptr::new(object), process)
                )
                .addr();
            } else if node == 0 {
                let block = allocate(e, 0xe4);
                if block != 0 {
                    node = engine_core::typed_call!(crate::culling::FAMILY, 0x00b4_e150, crate::culling::fade::construct(e, crate::word_as(block)); registers block).u32();
                }
            }
            typed_call!(
                FAMILY,
                0x0050_d810,
                generate(e, form, reference, node, false)
            );
            typed_call!(
                scene::FAMILY,
                0x00a5_a040,
                scene::properties::update_properties(e, Ptr::new(node))
            );
            typed_call!(
                cell_refs::FAMILY,
                0x004a_d270,
                cell_refs::operations::ni_cloning_process_destructor(e, process)
            );
            release(e, model);
            release(e, frame);
            node
        })
    })
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0050_c350, attenuate(u32, u32)),
        entry!(0x0050_d250,clone_3d(Ptr,u32)->u32),
        entry!(0x0050_d4c0,model_node(Ptr,u32)->u32),
        entry!(0x0050_d640, stop_particles(u32)),
        entry!(0x0050_d6d0,find_light(u32)->u32),
        entry!(0x0050_d810,generate(Ptr,u32,u32,bool)->u32),
    ]
}
