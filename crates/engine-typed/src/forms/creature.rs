//! Creature level scaling, model damage checks and sound inheritance.
use super::{actor_base_data, fields, methods, operations, run_005e, FAMILY};
use crate::{cell_refs, crt, game_update, main_unit, scripts};
use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::x87::{fistp_chop, x87_load32, x87_mul};

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005f_7c20, save(Ptr)),
        entry!(0x005f_8d70,attack_damage(Ptr)->u16),
        entry!(0x005f_8e90,health(Ptr)->u32),
        entry!(0x005f_8f10,fatigue(Ptr)->u16),
        entry!(0x005f_8f70,combat_skill(Ptr)->u8),
        entry!(0x005f_92d0,pick_sound(Ptr,u32)->u32),
        entry!(0x005f_bf20,is_humanoid(Ptr)->bool),
    ]
}

fn scaling_level(e: &mut Engine, data: u32) -> Option<i16> {
    if !typed_call!(
        FAMILY,
        0x0046_1560,
        operations::tesdatahandler_test_argument(e, Ptr::new(data))
    ) {
        return None;
    }
    let level = typed_call!(
        FAMILY,
        0x0047_ded0,
        actor_base_data::calculated_level(e, data)
    ) as i16;
    Some(level.max(1))
}

fn bonus(e: &mut Engine, setting: u32, level: i16) -> f64 {
    let at = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    x87_mul(x87_load32(e.mem.u32(at)), f64::from(level))
}

fn has_attack(e: &mut Engine, damage: Ptr) -> bool {
    let state = damage.addr() + 0x50;
    let map = e.global::<u32>(0x011c_b6a0);
    if typed_call!(
        main_unit::FAMILY,
        0x0084_3150,
        main_unit::fields::bgsreconstructformsinallfilesmap_read_u8_at_14(e, Ptr::new(map))
    ) != 0
    {
        let tes = e.global::<u32>(0x011c_3f2c);
        if typed_call!(
            cell_refs::FAMILY,
            0x0045_16b0,
            cell_refs::fields::tes_data_handler_read_u8_at_61a(e, Ptr::new(tes))
        ) == 0
            && e.mem.u8(state) == u8::MAX
        {
            let model = e
                .vcall(damage.addr().wrapping_sub(0x30), 0x14, &args![])
                .u32();
            let map = e.global::<u32>(0x011c_b6a0);
            let list = e.call(0x0060_0700, &args![map, model, 1u32]).u32();
            let present = list != 0 && super::actor_base_data::node_item(e, list) != 0;
            e.mem.set_u8(state, u8::from(present));
        }
    }
    e.mem.u8(state) != 0
}

// Typed from 005f8d70
pub fn attack_damage(e: &mut Engine, damage: Ptr) -> u16 {
    if !has_attack(e, damage) {
        return 0;
    }
    let level = scaling_level(e, damage.addr().wrapping_sub(0xdc));
    let base = typed_call!(
        FAMILY,
        0x0047_ff30,
        fields::tes_attack_damage_form_get_attack_damage(e, damage)
    );
    let Some(level) = level else {
        return base;
    };
    let amount = bonus(e, 0x011c_b58c, level);
    let extra = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, amount));
    base.wrapping_add(extra as u16)
}

// Typed from 005f8e90
pub fn health(e: &mut Engine, part: Ptr) -> u32 {
    let level = scaling_level(e, part.addr().wrapping_sub(0x80)).unwrap_or(1);
    let base = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, part));
    u32::from((base as u16).wrapping_mul(level as u16))
}

// Typed from 005f8f10
pub fn fatigue(e: &mut Engine, data: Ptr) -> u16 {
    let base = typed_call!(
        FAMILY,
        0x004a_8ae0,
        actor_base_data::fatigue(e, data.addr())
    );
    base.wrapping_mul(scaling_level(e, data.addr()).unwrap_or(1) as u16)
}

// Typed from 005f8f70
pub fn combat_skill(e: &mut Engine, creature: Ptr) -> u8 {
    let skill = e.mem.u8(creature.addr() + 0x12d);
    match scaling_level(e, creature.addr() + 0x30) {
        Some(level) => skill.wrapping_add(fistp_chop(bonus(e, 0x011c_b5b4, level)) as u8),
        None => skill,
    }
}

// Typed from 005f92d0
pub fn pick_sound(e: &mut Engine, creature: Ptr, kind: u32) -> u32 {
    if typed_call!(
        FAMILY,
        0x0046_1580,
        methods::tesdatahandler_get_offset(e, creature.byte_add(0x30), 0x100u32)
    ) {
        let sounds = typed_call!(
            FAMILY,
            0x005f_91d0,
            methods::tescreature_query_form_flags_test_2(e, creature)
        );
        if sounds == 0 {
            return 0;
        }
        typed_call!(
            FAMILY,
            0x005f_0a30,
            run_005e::creature_sounds_pick(e, Ptr::new(sounds), kind as i32)
        )
    } else {
        let other = typed_call!(
            FAMILY,
            0x005f_9100,
            methods::tescreature_query_form_flags_test(e, creature)
        );
        if other == 0 {
            return 0;
        }
        typed_call!(FAMILY, 0x005f_92d0, pick_sound(e, Ptr::new(other), kind))
    }
}

// Typed from 005fbf20
pub fn is_humanoid(e: &mut Engine, creature: Ptr) -> bool {
    let kind = typed_call!(
        scripts::FAMILY,
        0x0059_f3a0,
        scripts::conditions::fn_0059f3a0(e, creature)
    );
    matches!(kind, 3..=5 | 7)
}

fn save_word(e: &mut Engine, tag: u32, value: u32) {
    typed_call!(
        FAMILY,
        0x0048_5910,
        super::tesform::add_chunk_word(e, tag, value)
    );
}

fn save_reference(e: &mut Engine, tag: u32, form: u32) {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    save_word(e, tag, id);
}

fn swap_data(e: &mut Engine, data: u32) {
    if typed_call!(FAMILY, 0x0040_1500, fields::read_byte_order_flag(e)) != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, data)
        );
    }
}

// Typed from 005f7c20
pub fn save(e: &mut Engine, creature: Ptr) {
    let base = creature.addr();
    typed_call!(FAMILY, 0x0048_55a0, super::tesform::start_form(e, base));
    typed_call!(
        FAMILY,
        0x0048_7010,
        methods::tes_full_name_save(e, creature.byte_add(0xd0))
    );
    typed_call!(
        FAMILY,
        0x0048_91d0,
        super::components::tes_model_save(
            e,
            creature.byte_add(0xdc),
            0x4c44_4f4du32,
            0x5444_4f4du32
        )
    );
    typed_call!(
        FAMILY,
        0x0048_d330,
        super::component_queries::tes_spell_list_save(e, creature.byte_add(0x7c))
    );
    typed_call!(
        FAMILY,
        0x0047_bd70,
        methods::tes_enchantable_form_save(e, creature.byte_add(0x70))
    );
    e.call(
        0x0048_9ba0,
        &args![base + 0x114, 0x5a46_494eu32, 0x5446_494eu32],
    );
    typed_call!(FAMILY, 0x0047_cac0, actor_base_data::save(e, base + 0x30));
    typed_call!(
        FAMILY,
        0x0047_7f20,
        super::impact_records::bgs_destructible_object_form_save(e, Ptr::new(base + 0x104))
    );
    let data = base + 0x12c;
    swap_data(e, data);
    typed_call!(
        FAMILY,
        0x0048_5e20,
        super::tesform::save_data_chunk(e, base, data, 4u32)
    );
    swap_data(e, data);
    let reach = u32::from(e.mem.u8(base + 0x130));
    typed_call!(
        FAMILY,
        0x0048_58f0,
        super::tesform::add_chunk_byte(e, 0x4d41_4e52u32, reach)
    );
    for (slot, tag) in [(0x188, 0x4d41_4e5a), (0x180, 0x4d41_4e50)] {
        if e.vcall(base, slot, &args![]).u32() != 0 {
            let form = e.vcall(base, slot, &args![]).u32();
            save_reference(e, tag, form);
        }
    }
    for (offset, tag) in [
        (0x134, 0x4d41_4e54),
        (0x13c, 0x4d41_4e42),
        (0x138, 0x4d41_4e57),
    ] {
        let value = engine_core::x87::x87_quiet_bits(e.mem.u32(base + offset));
        save_word(e, tag, value);
    }
    for (offset, tag) in [(0x148, 0x344d_414e), (0x154, 0x354d_414e)] {
        let value = e.mem.u32(base + offset);
        save_word(e, tag, value);
    }
    if typed_call!(
        FAMILY,
        0x0046_1580,
        methods::tesdatahandler_get_offset(e, creature.byte_add(0x30), 0x100u32)
    ) {
        let sounds = typed_call!(
            FAMILY,
            0x005f_91d0,
            methods::tescreature_query_form_flags_test_2(e, creature)
        );
        if sounds != 0 {
            typed_call!(
                FAMILY,
                0x005f_03a0,
                run_005e::creature_sounds_write(e, Ptr::new(sounds))
            );
        }
    } else {
        let other = typed_call!(
            FAMILY,
            0x005f_9100,
            methods::tescreature_query_form_flags_test(e, creature)
        );
        if other != 0 {
            save_reference(e, 0x5243_5343, other);
        }
    }
    for (offset, tag) in [(0x14c, 0x4d41_4e43), (0x158, 0x4d41_4e4c)] {
        let form = e.mem.u32(base + offset);
        if form != 0 {
            save_reference(e, tag, form);
        }
    }
    typed_call!(FAMILY, 0x0048_5680, super::tesform::close_form(e, base));
}
