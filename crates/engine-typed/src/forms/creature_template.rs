//! Copy creature template groups in engine order.
use super::{
    actor_base_data as data, ai_form, component_queries, components, creature, entry_conditions,
    fields, methods, object, operations, record_values, run_005e, FAMILY,
};
use crate::{ai, cell_refs, dispatch, magic, pathing, scripts};
use engine_core::prelude::*;
use engine_core::x87::x87_store32;

fn inherit(e: &mut Engine, dst: u32, index: i32) -> bool {
    typed_call!(FAMILY, 0x0047_cd40, data::template_use_flag(e, dst, index))
}

fn copy_mask(e: &mut Engine, dst: u32, src: u32, mask: u32) {
    let own = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(dst))
    );
    let retained = e.mem.u32(own) & !mask;
    let source = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(src))
    );
    let merged = retained | (e.mem.u32(source) & mask);
    typed_call!(FAMILY, 0x0047_dd30, data::set_base_flags(e, dst, merged));
}

fn local_sounds(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x005f_91d0,
        methods::tescreature_query_form_flags_test_2(e, form)
    )
}

fn copy_sounds(e: &mut Engine, dst: Ptr, src: Ptr) {
    if local_sounds(e, src) != 0 {
        let sounds = typed_call!(
            FAMILY,
            0x005f_9210,
            methods::tescreature_update_form_flags_test(e, dst)
        );
        let source = local_sounds(e, src);
        typed_call!(
            FAMILY,
            0x005f_0640,
            run_005e::creature_sounds_copy(e, Ptr::new(sounds), source)
        );
    } else {
        let other = typed_call!(
            FAMILY,
            0x005f_9100,
            methods::tescreature_query_form_flags_test(e, src)
        );
        typed_call!(
            FAMILY,
            0x005f_9140,
            operations::tescreature_update_form_flags_test(e, dst, other)
        );
    }
}

fn copy_model(e: &mut Engine, dst: Ptr, src: Ptr) {
    typed_call!(
        FAMILY,
        0x0048_9430,
        components::tes_model_copy_component(e, dst.byte_add(0xdc), src.addr() + 0xdc)
    );
    typed_call!(
        FAMILY,
        0x0048_9db0,
        record_values::tes_model_list_copy_component(e, dst.byte_add(0x114), src.addr() + 0x114)
    );
    typed_call!(
        FAMILY,
        0x0047_fb50,
        super::animation::copy_component(e, dst.addr() + 0xc4, src.addr() + 0xc4)
    );
    let value = e.vcall(src.addr(), 0x180, &[]).u32();
    e.vcall(dst.addr(), 0x184, &args![value]);
    typed_call!(
        FAMILY,
        0x0050_eaa0,
        object::copy_bound(e, dst.addr(), src.addr())
    );
    let value = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_9b30,
        crate::forms::unplaced_a_006::creature_word_14c(e, crate::word_as(src))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_8bb0,
        crate::forms::unplaced_a_005::creature_notes_misc::set_word_14c(
            e,
            crate::word_as(dst),
            crate::word_as(value)
        )
    );
    let value = e.vcall(src.addr() + 0x30, 0x58, &[]).u32();
    e.vcall(dst.addr() + 0x30, 0x5c, &args![value]);
    typed_call!(
        FAMILY,
        0x0047_86e0,
        super::impact_records::copy_destructible_data(
            e,
            Ptr::new(dst.addr() + 0x104),
            src.byte_add(0x104)
        )
    );
    copy_mask(e, dst.addr() + 0x30, src.addr() + 0x30, 0x4b8f_8071);
    copy_sounds(e, dst, src);
    let value = typed_call!(ai::FAMILY, 0x009c_0070, ai::projectile::fn_009c0070(e, src));
    e.mem.set_u32(dst.addr() + 0x154, value);
}

fn copy_traits(e: &mut Engine, dst: Ptr, src: Ptr) {
    let from = src.addr() + 0x30;
    let to = dst.addr() + 0x30;
    let value = typed_call!(
        pathing::FAMILY,
        0x0044_1110,
        pathing::location::world_space(e, Ptr::new(from))
    );
    typed_call!(FAMILY, 0x0050_f9a0, object::set_previous(e, to, value));
    let value = e.vcall(from, 0x68, &[]).u32();
    typed_call!(FAMILY, 0x0050_f9c0, object::set_word_20(e, to, value));
    let karma = f32::from_bits(x87_store32(e.vcall(from, 0x64, &[]).f64()));
    typed_call!(FAMILY, 0x0047_e1c0, data::set_karma(e, to, karma));
    let kind = typed_call!(
        scripts::FAMILY,
        0x0059_f3a0,
        scripts::conditions::fn_0059f3a0(e, src)
    );
    typed_call!(
        FAMILY,
        0x005f_bdb0,
        fields::tescreature_write_u8_at_12c(e, dst, kind)
    );
    let value = typed_call!(
        ai::FAMILY,
        0x005f_9b50,
        ai::fields::middle_high_process_get_commanding_actor(e, src)
    );
    typed_call!(
        ai::FAMILY,
        0x005f_8bd0,
        ai::fields::middle_high_process_set_commanding_actor(e, dst, value)
    );
    let style = e.vcall(src.addr(), 0x188, &[]).u32();
    e.vcall(dst.addr(), 0x18c, &args![style]);
}

fn copy_stats(e: &mut Engine, dst: Ptr, src: Ptr) {
    let from = src.addr() + 0x30;
    let to = dst.addr() + 0x30;
    let level = typed_call!(FAMILY, 0x0047_d370, data::level(e, from));
    typed_call!(FAMILY, 0x0047_dfe0, data::set_level(e, to, level));
    let base = src.byte_add(0x30);
    let scaled=typed_call!(FAMILY,0x0046_1560,operations::tesdatahandler_test_argument(e,base); registers base).u8();
    typed_call!(
        dispatch::FAMILY,
        0x005d_1070,
        dispatch::forward::tesscriptfunctions_forward_actor_base_data_set_flag_bit(
            e,
            Ptr::new(to),
            scaled
        )
    );
    let min = typed_call!(FAMILY, 0x0047_d390, data::calc_level_min(e, from));
    typed_call!(FAMILY, 0x0047_de40, data::set_calc_level_min(e, to, min));
    let max = typed_call!(FAMILY, 0x0047_d3b0, data::calc_level_max(e, from));
    typed_call!(FAMILY, 0x0047_de70, data::set_calc_level_max(e, to, max));
    typed_call!(
        FAMILY,
        0x0048_0000,
        super::attributes::copy_component(e, to + 0x88, from + 0x88)
    );
    typed_call!(
        FAMILY,
        0x0048_7240,
        methods::tes_health_form_copy_component(e, dst.byte_add(0xb0), src.byte_add(0xb0))
    );
    typed_call!(
        FAMILY,
        0x0047_fe30,
        methods::tes_attack_damage_form_copy_component(e, dst.byte_add(0x10c), src.byte_add(0x10c))
    );
    let speed = typed_call!(
        ai::FAMILY,
        0x008f_21d0,
        ai::fields::highprocess_read_u16_at_12(e, base)
    );
    typed_call!(FAMILY, 0x0047_e270, data::set_speed_mult(e, to, speed));
    let fatigue = e.vcall(from, 0x60, &[]).u16();
    typed_call!(FAMILY, 0x0047_e010, data::set_fatigue(e, to, fatigue));
    let skill = typed_call!(FAMILY, 0x005f_8f70, creature::combat_skill(e, src));
    typed_call!(
        FAMILY,
        0x005f_a2c0,
        fields::tescreature_write_u8_at_12d(e, dst, skill)
    );
    let reach = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_9ad0,
        crate::forms::unplaced_a_006::creature_byte_130(e, crate::word_as(src))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_9af0,
        crate::forms::unplaced_a_006::creature_set_byte_130(
            e,
            crate::word_as(dst),
            crate::word_as(reach)
        )
    );
    let value=typed_call!(magic::FAMILY,0x0082_1640,magic::fields::magicshaderhiteffect_read_f32_at_134(e,src); registers src).f64();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_7780,
        crate::forms::unplaced_a_005::weapons::set_float_134(
            e,
            crate::word_as(dst),
            crate::word_as(x87_store32(value))
        )
    );
    let value=typed_call!(cell_refs::FAMILY,0x0056_7470,cell_refs::refr_ownership::base_scale(e,src.addr()); registers src.addr()).f64();
    let scale = f32::from_bits(x87_store32(value));
    typed_call!(
        magic::FAMILY,
        0x0080_3a90,
        magic::absorb_effect::fn_00803a90(e, dst, scale)
    );
    let value=typed_call!(magic::FAMILY,0x0082_1660,magic::fields::magicshaderhiteffect_read_f32_at_138(e,src); registers src).f64();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_9b10,
        crate::forms::unplaced_a_006::creature_set_float_138(
            e,
            crate::word_as(dst),
            crate::word_as(x87_store32(value))
        )
    );
}

fn copy_groups(e: &mut Engine, dst: Ptr, src: Ptr) {
    let to = dst.addr() + 0x30;
    let from = src.addr() + 0x30;
    if inherit(e, to, 9) {
        typed_call!(
            FAMILY,
            0x0048_cce0,
            methods::tesscriptableform_invoke_rt_cast(e, dst.byte_add(0xf4), src.byte_add(0xf4))
        );
    }
    if inherit(e, to, 8) {
        typed_call!(
            FAMILY,
            0x0048_1c80,
            record_values::tes_container_copy_component(e, dst.byte_add(0x64), src.byte_add(0x64))
        );
    }
    if inherit(e, to, 7) {
        typed_call!(
            FAMILY,
            0x0048_70f0,
            super::form_components::copy_full_name(e, to + 0xa0, from + 0xa0)
        );
        copy_mask(e, to, from, 0x1070_220a);
    }
    if inherit(e, to, 6) {
        copy_model(e, dst, src);
    }
    if e.mem.u32(to + 0xf8) == 0 {
        copy_sounds(e, dst, src);
    }
    if inherit(e, to, 0) {
        copy_traits(e, dst, src);
    }
    if inherit(e, to, 1) {
        copy_stats(e, dst, src);
    }
    if inherit(e, to, 2) {
        typed_call!(FAMILY, 0x0047_ca20, data::copy_faction_list(e, to, from));
    }
    if inherit(e, to, 3) {
        typed_call!(
            FAMILY,
            0x0048_d630,
            component_queries::tes_spell_list_copy_component(e, dst.byte_add(0x7c), from + 0x4c)
        );
        typed_call!(
            FAMILY,
            0x0047_bdd0,
            methods::bgs_touch_spell_form_invoke_rt_cast(e, dst.byte_add(0x70), src.byte_add(0x70))
        );
    }
    if inherit(e, to, 4) {
        typed_call!(
            FAMILY,
            0x0047_f1e0,
            ai_form::copy_ai_data(e, to + 0x60, from + 0x60)
        );
    }
    if inherit(e, to, 5) {
        typed_call!(
            FAMILY,
            0x0047_f2d0,
            ai_form::copy_packages(e, to + 0x60, from + 0x60)
        );
    }
}

fn choose_source(e: &mut Engine, data: Ptr, given: u32, local: Ptr) -> Ptr {
    let mut template = if typed_call!(
        FAMILY,
        0x0047_cdd0,
        data::has_actor_template(e, data.addr())
    ) {
        0
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_bb30,
            crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(data))
        )
    };
    if given != 0 {
        let candidate = Ptr::new(given);
        let kind=typed_call!(dispatch::FAMILY,0x0040_1170,dispatch::form_words::byte_at_4(e,candidate); registers candidate).u32();
        if kind == 0x2b {
            template = given;
        }
    }
    if template == 0 {
        return local;
    }
    let base = template + 0x30;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(base))
    ) != 0
        && !typed_call!(FAMILY, 0x0047_cca0, data::template_use_flag_15(e, base))
    {
        e.vcall(base, 0x10, &args![0u32]);
    }
    Ptr::new(template)
}

// Typed from 005fb450
pub fn apply(e: &mut Engine, base: Ptr, given: u32) {
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(base))
    ) == 0
        && given == 0
    {
        return;
    }
    let dst = Ptr::new(base.addr().wrapping_sub(0x30));
    e.with_stack(0x160, |e, local| {
        typed_call!(FAMILY,0x005f_7230,entry_conditions::tescreature_tescreature(e,local); inline);
        let style = typed_call!(
            dispatch::FAMILY,
            0x0050_5000,
            dispatch::forward::tes_combat_style_forward_lookup_form(e)
        );
        typed_call!(
            dispatch::FAMILY,
            0x0081_26e0,
            dispatch::lifecycle::set_field_140(e, local, style)
        );
        let src = choose_source(e, base, given, local);
        copy_groups(e, dst, src);
        e.with_stack(4, |e, packing| {
            e.mem.set_u16(packing.addr(), 0);
            let chain = typed_call!(
                FAMILY,
                0x0047_d1a0,
                data::template_chain_mask(e, dst.addr(), packing.addr())
            );
            if chain != 0 {
                typed_call!(
                    dispatch::FAMILY,
                    0x0070_37c0,
                    dispatch::refs::set_date(e, base, chain)
                );
                let flags = e.mem.u16(packing.addr());
                typed_call!(
                    FAMILY,
                    0x0047_cd90,
                    data::set_template_use_flags(e, base.addr(), flags)
                );
            }
        });
        typed_call!(
            FAMILY,
            0x0047_ccc0,
            data::set_template_use_flag_15(e, base.addr(), 1u8)
        );
        typed_call!(FAMILY,0x005f_7900,entry_conditions::tes_creature_destruct(e,local); inline);
    });
}
