use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

use super::{copy_words, extra_list, form_type, parent_cell};

// Typed from 00572160
pub fn fn_00572160(e: &mut Engine, this: Ptr) {
    let array = this.addr() + 0x9c;
    let count = u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0065_8930,
        crate::dispatch::scene::array_size(e, crate::word_as(array))
    ));
    let mut index = 0u32;
    while index < count {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, array, index)
        );
        let effect = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        if effect != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0050_f5a0,
                crate::forms::object::clear_parent_list(e, crate::word_as(effect))
            );
        }
        index += 1;
    }
    typed_call!(
        crate::garbage::FAMILY,
        0x004d_ffa0,
        crate::garbage::collector::ni_t_array_ni_pointer_bs_temp_effect_remove_all(
            e,
            crate::word_as(array)
        )
    );
}

// Typed from 00572220
pub fn fn_00572220(e: &mut Engine, value: u8) {
    e.set_global(0x011d_cfa7, value);
}

// Typed from 00572230
pub fn tes_object_refr_mark_as_picked_up(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let extra = extra_list(e, me);
    let dropper = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_de00,
        crate::extra_data::links::item_dropper(e, crate::word_as(extra))
    );
    if dropper != 0 {
        let dropper_extra = extra_list(e, dropper);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_e0d0,
            crate::extra_data::links::remove_dropped_item(
                e,
                crate::word_as(dropper_extra),
                crate::word_as(me)
            )
        );
    }
    typed_call!(
        super::FAMILY,
        0x0057_2270,
        tes_object_refr_mark_as_deleted(e, this)
    );
}

// Typed from 00572270
pub fn tes_object_refr_mark_as_deleted(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    e.vcall(me, 0xc4, &args![1u32]);
    e.vcall(me, 0xc8, &args![1u32]);
    e.vcall(me, 0x1cc, &args![0u32, 0u32]);
}

// Typed from 005722c0
pub fn tes_object_refr_is_dead(e: &mut Engine, this: Ptr, _unused_1: u32) -> bool {
    let me = this.addr();
    if super::is_actor(e, me) && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, me)) != 7
    {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
        let health = typed_call!(
            crate::forms::FAMILY,
            0x0048_73d0,
            crate::forms::methods::tes_health_form_get_form_health(e, crate::word_as(base))
        );
        let health = f64::from(health as f32);
        health <= e.global::<f64>(0x0101_2060)
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0047_7ba0,
            crate::forms::fields::test_bit_23_at_8(e, crate::word_as(me))
        )
    }
}

// Typed from 00572380
pub fn fn_00572380(e: &mut Engine, this: Ptr, position: u32) -> f32 {
    let me = this.addr();
    e.with_stack(0xc, |e, difference| {
        // OBJ_REFR::Location (Xbox PDB) +0x30
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(position),
                crate::word_as(difference),
                crate::word_as(me + 0x30)
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(difference))
        )
    })
}

// Typed from 005723b0
pub fn tes_object_refr_get_distance_from_reference(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
    include_disabled: u8,
    ignore_cells: u8,
) -> f32 {
    let me = this.addr();
    let other = other.addr();
    let far_away = e.global::<f32>(0x0101_6970);
    if other == 0 {
        return far_away;
    }
    if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, other))
        && include_disabled == 0
    {
        return far_away;
    }
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, other)) {
        return far_away;
    }
    let mut same_space = true;
    if ignore_cells == 0 {
        let mut interior_checked = false;
        let other_cell = parent_cell(e, other);
        let this_cell = parent_cell(e, me);
        if other_cell != 0
            && this_cell != 0
            && (typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(other_cell))
            ) || typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(this_cell))
            ))
        {
            if other_cell != this_cell {
                same_space = false;
            }
            interior_checked = true;
        }
        if same_space && !interior_checked {
            let other_space = if other_cell != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_ddd0,
                    crate::cell_refs::cell_members::world_space(e, crate::word_as(other_cell))
                )
            } else {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5d70,
                    crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                        e,
                        crate::word_as(me)
                    )
                )
            };
            let this_space = if this_cell != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_ddd0,
                    crate::cell_refs::cell_members::world_space(e, crate::word_as(this_cell))
                )
            } else {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5d70,
                    crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                        e,
                        crate::word_as(other)
                    )
                )
            };
            if other_space != this_space || other_space == 0 {
                same_space = false;
            }
        }
    }
    if same_space || ignore_cells != 0 {
        let position = e.vcall(other, 0x1f4, &args![]).u32();
        typed_call!(super::FAMILY, 0x0057_2380, fn_00572380(e, this, position))
    } else {
        far_away
    }
}

// Typed from 00572500
pub fn tes_object_refr_get_delta_for_angle(e: &mut Engine, this: Ptr, out: Ptr, angle: f32) -> Ptr {
    let me = this.addr();
    let rotation = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0830,
        crate::extra_data::objects::angles_of(e, crate::word_as(me))
    );
    #[allow(clippy::cast_possible_truncation)] // The exe stores the result as float.
    let sum = (f64::from(e.mem.f32(rotation + 8)) + f64::from(angle)) as f32;
    let clamped = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_1480,
        crate::forms::inventory_updates::clamp_angle(e, crate::word_as(sum))
    );
    e.with_stack(0x3c, |e, frame| {
        let vector = frame.addr();
        let rotated_copy = vector + 0xc;
        let matrix = vector + 0x18;
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, vector, 0.0f32, 1.0f32, 0.0f32)
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(matrix),
                crate::word_as(clamped)
            )
        );
        let rotated = e
            .call(0x004b_4500, &args![matrix, rotated_copy, vector])
            .u32();
        copy_words(e, vector, rotated, 3);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(vector))
        );
        copy_words(e, out.addr(), vector, 3);
    });
    out
}

// Typed from 005726c0
pub fn fn_005726c0(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(this), engine_core::Ptr::new(0))
    );
    this
}

/// What `fn_00572610` and `fn_00572770` share: allocates the 8-byte holder,
/// constructs it, stores `value` in it, and passes it to `setter`.
fn store_light_holder(e: &mut Engine, me: u32, value: u32, setter: u32) {
    let holder = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 8u32)
    )
    .addr();
    let holder = if holder == 0 {
        0
    } else {
        typed_call!(super::FAMILY, 0x0057_26c0, fn_005726c0(e, Ptr::new(holder))).addr()
    };
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(holder), crate::word_as(value))
    );
    e.mem.set_f32(holder + 4, 1.0);
    let extra = extra_list(e, me);
    e.call(setter, &args![extra, holder]);
}

// Typed from 00572610
pub fn fn_00572610(e: &mut Engine, this: Ptr, value: u32) {
    store_light_holder(e, this.addr(), value, 0x0041_8e30);
}

// Typed from 005726e0
pub fn tes_object_refr_set_light(e: &mut Engine, _this: Ptr, node: u32, flag: u8) {
    if node == 0 {
        return;
    }
    let off = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(node),
            engine_core::Ptr::new(0x0103_0e54)
        )
    )
    .addr();
    if off != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(
                e,
                crate::word_as(off),
                crate::word_as(u32::from(flag))
            )
        );
    }
    let on = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(node),
            engine_core::Ptr::new(0x0103_0e48)
        )
    )
    .addr();
    if on != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(
                e,
                crate::word_as(on),
                crate::word_as(u32::from(flag == 0))
            )
        );
    }
}

// Typed from 00572750
pub fn tes_object_refr_get_spell_effect_light(e: &mut Engine, this: Ptr) -> u32 {
    let extra = extra_list(e, this.addr());
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8280,
        crate::extra_data::access::spell_effect_light(e, crate::word_as(extra))
    )
}

// Typed from 00572770
pub fn fn_00572770(e: &mut Engine, this: Ptr, value: u32) {
    store_light_holder(e, this.addr(), value, 0x0041_8f60);
}

/// The light holder the extra list keeps for the reference.
fn light_holder(e: &mut Engine, me: u32, spell_effect: bool) -> u32 {
    let extra = extra_list(e, me);
    if spell_effect {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8280,
            crate::extra_data::access::spell_effect_light(e, crate::word_as(extra))
        )
    } else {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8250,
            crate::extra_data::access::light(e, crate::word_as(extra))
        )
    }
}

// Typed from 00572820
pub fn fn_00572820(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let extra = extra_list(e, me);
    let light = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8250,
        crate::extra_data::access::light(e, crate::word_as(extra))
    );
    let mut base_light = 0u32;
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me)) != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
        if form_type(e, base) == 0x1e {
            base_light = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
        }
    }
    if light != 0 && base_light != 0 {
        e.call(0x0050_de20, &args![base_light, light, 0u32]);
    }
    let extra = extra_list(e, me);
    let spell_light = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8280,
        crate::extra_data::access::spell_effect_light(e, crate::word_as(extra))
    );
    if spell_light != 0 && base_light != 0 {
        e.call(0x0050_de20, &args![base_light, spell_light, 0u32]);
    }
}

// Typed from 005728c0
pub fn fn_005728c0(e: &mut Engine, this: Ptr, spell_effect: u8) {
    let me = this.addr();
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, me))
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, me))
    {
        return;
    }
    let light = light_holder(e, me, spell_effect != 0);
    if light == 0 || typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, light)) == 0 {
        return;
    }
    let extra = extra_list(e, me);
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0041_f810,
        crate::extra_data::rooms::lit_water_refs(e, crate::word_as(extra))
    ) != 0
    {
        let extra = extra_list(e, me);
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0041_f810,
            crate::extra_data::rooms::lit_water_refs(e, crate::word_as(extra))
        ) == 0
        {
            return;
        }
        let extra = extra_list(e, me);
        let lit_water = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_f810,
            crate::extra_data::rooms::lit_water_refs(e, crate::word_as(extra))
        );
        if !typed_call!(
            leaf::FAMILY,
            0x0082_56d0,
            leaf::both_words_zero(e, lit_water)
        ) {
            return;
        }
    }
    let mut shadow = 1u8;
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me)) != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
        if form_type(e, base) == 0x1e {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
            shadow = u8::from(typed_call!(
                crate::forms::FAMILY,
                0x0050_dd90,
                crate::forms::fields::test_bit_0_at_a8(e, crate::word_as(base))
            ));
        }
    }
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, light));
    let scene = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_c940,
        crate::scene_node::lists::add_light(
            e,
            crate::word_as(scene),
            crate::word_as(node),
            crate::word_as(u32::from(shadow))
        )
    );
}

// Typed from 005729e0
pub fn tes_object_refr_remove_light(e: &mut Engine, this: Ptr, spell_effect: u8) {
    let light = light_holder(e, this.addr(), spell_effect != 0);
    if light != 0 && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, light)) != 0 {
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, light));
        let scene = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, 0u32)
        );
        typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_eed0,
            crate::scene_node::lists::remove_light(e, crate::word_as(scene), crate::word_as(node))
        );
    }
}

// Typed from 00572a50
pub fn tes_object_refr_kill_light(e: &mut Engine, this: Ptr, spell_effect: u8) {
    let me = this.addr();
    let light = light_holder(e, me, spell_effect != 0);
    if light != 0 {
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, light)) != 0 {
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, light));
            let scene = typed_call!(
                crate::multibound::FAMILY,
                0x0045_0b80,
                crate::multibound::getters::shadow_scene_node(e, 0u32)
            );
            typed_call!(
                crate::scene_node::FAMILY,
                0x00b5_eed0,
                crate::scene_node::lists::remove_light(
                    e,
                    crate::word_as(scene),
                    crate::word_as(node)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(light),
                    engine_core::Ptr::new(0)
                )
            );
        }
        let extra = extra_list(e, me);
        if spell_effect != 0 {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_ae50,
                crate::extra_data::setters::remove_spell_effect_light(e, crate::word_as(extra))
            );
        } else {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_ae30,
                crate::extra_data::setters::remove_light(e, crate::word_as(extra))
            );
        }
    }
}

// Typed from 00572b00
pub fn fn_00572b00(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let me = this.addr();
    let extra = extra_list(e, me);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_b080,
        crate::extra_data::setters::starting_rotation(
            e,
            crate::word_as(extra),
            crate::word_as(out),
            crate::word_as(me)
        )
    );
    out
}

// Typed from 00572b30
pub fn fn_00572b30(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let me = this.addr();
    let extra = extra_list(e, me);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_b0d0,
        crate::extra_data::setters::starting_location(
            e,
            crate::word_as(extra),
            crate::word_as(out),
            crate::word_as(me)
        )
    );
    out
}

// Typed from 00572b60
pub fn fn_00572b60(e: &mut Engine, this: Ptr, x: u32, y: u32, z: u32) {
    let me = this.addr();
    e.with_stack(0x10, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                0x31u32,
                1u8,
                0x0102_fc20u32,
                0x3b01u32
            )
        );
        // the vector argument lives in the caller's stack words
        let given = e.with_stack(0xc, |e, vector| {
            e.mem.set_u32(vector.addr(), x);
            e.mem.set_u32(vector.addr() + 4, y);
            e.mem.set_u32(vector.addr() + 8, z);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_9090,
                crate::cell_refs::operations::multi_bound_marker_data_differs(
                    e,
                    crate::word_as(vector),
                    engine_core::Ptr::new(0x011f_426c)
                )
            )
        });
        let (px, py, pz) = if given {
            (x, y, z)
        } else {
            let position = e.vcall(me, 0x1f4, &args![]).u32();
            (
                e.mem.u32(position),
                e.mem.u32(position + 4),
                e.mem.u32(position + 8),
            )
        };
        e.with_stack(0xc, |e, result| {
            let extra = extra_list(e, me);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_b180,
                crate::extra_data::setters::set_starting_location(
                    e,
                    crate::word_as(extra),
                    crate::word_as(result),
                    crate::word_as(me),
                    crate::word_as(px),
                    crate::word_as(py),
                    crate::word_as(pz)
                )
            );
        });
        let rotation = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(me))
        );
        let (rx, ry, rz) = (
            e.mem.u32(rotation),
            e.mem.u32(rotation + 4),
            e.mem.u32(rotation + 8),
        );
        e.with_stack(0xc, |e, result| {
            let extra = extra_list(e, me);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_b120,
                crate::extra_data::setters::set_starting_rotation(
                    e,
                    crate::word_as(extra),
                    crate::word_as(result),
                    crate::word_as(me),
                    crate::word_as(rx),
                    crate::word_as(ry),
                    crate::word_as(rz)
                )
            );
        });
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
    });
}

// Typed from 00572c80
pub fn fn_00572c80(e: &mut Engine, this: Ptr) -> bool {
    let me = this.addr();
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, me));
    let handler = e.global::<u32>(super::GLOBAL_DATA_HANDLER);
    if typed_call!(
        crate::save::FAMILY,
        0x0046_9860,
        crate::save::refs::is_created_id(e, crate::word_as(handler), crate::word_as(id))
    ) {
        return true;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
    match form_type(e, base) {
        0x20 => {
            (typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_4ed0,
                crate::cell_refs::methods::modelloader_query_reference_process_slot(
                    e,
                    crate::word_as(me)
                )
            ) != 0)
        }
        0x21 | 0x25..=0x27 => false,
        _ => true,
    }
}
