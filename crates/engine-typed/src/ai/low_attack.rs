//! Low-process attacks use cached weapon damage and a probabilistic hit.
use super::{actor_p7, components, operations, FAMILY};
use crate::{ai_queries, cell_refs, crt, forms, game_update};
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed::leaf, typed_call, AbiFn, Engine, Ptr};

fn equipped(e: &Engine, p: Ptr) -> Ptr {
    Ptr::new(e.mem.u32(p.byte_add(0x1c).addr()))
}
fn weapon_kind(e: &mut Engine, item: Ptr) -> u32 {
    if item.is_null() {
        6
    } else {
        typed_call!(
            forms::FAMILY,
            0x0052_2c80,
            forms::component_queries::tes_object_weap_get_combat_weapon_type(e, item)
        )
    }
}
fn refresh_weapon(e: &mut Engine, state: Ptr) {
    typed_call!(
        FAMILY,
        0x0097_f450,
        super::fields::combatcontroller_write_u8_at_77(e, state, 1u8)
    );
}

fn initialize_weapon(e: &mut Engine, p: Ptr, state: Ptr, actor: Ptr) -> bool {
    let weapon = typed_call!(
        FAMILY,
        0x0099_a2d0,
        super::combat_procedures::combatstate_query_count(e, state.addr())
    );
    e.mem.set_u32(p.byte_add(0x1c).addr(), weapon);
    let kind = weapon_kind(e, Ptr::new(weapon));
    let damage = typed_call!(
        FAMILY,
        0x0097_ac90,
        components::combataction_get_stride(e, state, kind)
    );
    e.mem
        .set_u32(p.byte_add(0x14).addr(), x87_store32(f64::from(damage)));
    let current = equipped(e, p);
    if !current.is_null() {
        let id = typed_call!(
            cell_refs::FAMILY,
            0x0057_6260,
            cell_refs::components::tes_object_refr_get_inventory_item(
                e,
                actor,
                current.addr(),
                0u32
            )
        );
        if id == 0 {
            refresh_weapon(e, state);
            return false;
        }
        let item = Ptr::new(id);
        let health = typed_call!(
            forms::FAMILY,
            0x004b_cdb0,
            forms::component_queries::item_change_get_item_health(e, item, true)
        );
        e.mem
            .set_u32(p.byte_add(0x18).addr(), x87_store32(f64::from(health)));
        typed_call!(
            cell_refs::FAMILY,
            0x0044_59e0,
            cell_refs::destroy::modelloader_scalar_deleting_destructor_12(e, item, 1u32)
        );
    }
    e.mem.set_u32(p.byte_add(16).addr(), 1);
    true
}

fn apply_hit(e: &mut Engine, p: Ptr, actor: Ptr, enemy: Ptr) {
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, 100u32)
    );
    let hit = if block.is_null() {
        0
    } else {
        typed_call!(
            FAMILY,
            0x009b_4d90,
            operations::hit_data_constructor(e, block)
        )
        .addr()
    };
    e.with_stack(4, |e, slot| {
        typed_call!(
            FAMILY,
            0x008c_1c30,
            actor_p7::construct_hit_data_pointer(e, slot, hit)
        );
        let damage = f32::from_bits(x87_quiet_bits(e.mem.u32(p.byte_add(20).addr())));
        let raw = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot.addr()));
        typed_call!(
            FAMILY,
            0x009b_5720,
            components::hit_data_initialize_hit_data_ov5(
                e,
                Ptr::new(raw),
                actor.addr(),
                enemy.addr(),
                damage
            )
        );
        let raw = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot.addr()));
        typed_call!(
            FAMILY,
            0x0089_a760,
            super::actor_p3::actor_hit_me(e, enemy.cast(), Ptr::new(raw), 0u8)
        );
        typed_call!(
            FAMILY,
            0x008c_1c60,
            actor_p7::release_hit_data_pointer(e, slot)
        );
    });
}

fn consume_ammo(e: &mut Engine, p: Ptr, actor: Ptr, state: Ptr) {
    let weapon = equipped(e, p);
    if weapon.is_null() || e.call(0x0052_5980, &args![weapon, actor]).u32() == 0 {
        return;
    }
    let weapon = equipped(e, p);
    if !e.call(0x008a_8dd0, &args![actor, weapon]).bool() {
        return;
    }
    let weapon = equipped(e, p);
    let ammo = e.call(0x0052_5980, &args![weapon, actor]).u32();
    let count = typed_call!(
        FAMILY,
        0x0057_5610,
        super::actor_core::item_count_in_container(e, actor, ammo)
    ) as i32;
    let owner = if actor.is_null() {
        Ptr::NULL
    } else {
        actor.byte_add(0xa4)
    };
    let weapon = equipped(e, p);
    let rate = typed_call!(
        forms::FAMILY,
        0x0064_5d00,
        forms::impact_records::combat_formulas_get_weapon_rate_of_fire(e, owner, weapon, Ptr::NULL)
    );
    let value = typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, f64::from(rate))
    );
    let rounds = crt::signed(crt::low_word(value));
    let minimum = typed_call!(
        forms::FAMILY,
        0x0064_7b70,
        forms::methods::object_get_3(e, rounds, 1i32)
    );
    let used = typed_call!(
        forms::FAMILY,
        0x004a_8f20,
        forms::methods::object_get_2(e, minimum, count)
    );
    e.vcall(
        actor.addr(),
        0x17c,
        &args![ammo, 0u32, used, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
    );
    if used == count {
        refresh_weapon(e, state);
        e.mem.set_u32(p.byte_add(16).addr(), 0);
    }
}

// Typed from 009cbb70
pub fn update_low_attack(e: &mut Engine, p: Ptr) {
    let actor = Ptr::new(typed_call!(
        FAMILY,
        0x0099_6de0,
        operations::combat_procedure_get_attacker(e, p)
    ));
    let enemy = Ptr::new(typed_call!(
        FAMILY,
        0x0099_6e00,
        operations::combat_procedure_get_target(e, p)
    ));
    let owner = Ptr::new(e.mem.u32(p.byte_add(4).addr()));
    let state = typed_call!(
        cell_refs::FAMILY,
        0x0058_6150,
        cell_refs::records::get_tes_world_space_p_music_type(e, owner)
    );
    if enemy.is_null()
        || typed_call!(
            cell_refs::FAMILY,
            0x0057_5ca0,
            cell_refs::components::tes_object_refr_get_space(e, enemy)
        ) != typed_call!(
            cell_refs::FAMILY,
            0x0057_5ca0,
            cell_refs::components::tes_object_refr_get_space(e, actor)
        )
    {
        typed_call!(
            FAMILY,
            0x009c_aac0,
            super::lifecycle::combatprocedureactivateobject_initialize_field_c(
                e,
                p,
                0x0109_0b30u32
            )
        );
        return;
    }
    if e.mem.u32(p.byte_add(16).addr()) == 0 && !initialize_weapon(e, p, state, actor) {
        return;
    }
    let item = equipped(e, p);
    let kind = weapon_kind(e, item);
    if !equipped(e, p).is_null() {
        let current = typed_call!(
            FAMILY,
            0x0097_c150,
            components::combatactions_get_stride_2(e, state, kind)
        );
        if equipped(e, p).addr() != current {
            refresh_weapon(e, state);
            e.mem.set_u32(p.byte_add(16).addr(), 0);
            return;
        }
    }
    let setting = if typed_call!(
        ai_queries::FAMILY,
        0x008a_6650,
        ai_queries::queries::is_fleeing(e, enemy.addr(), 0u8)
    ) {
        0x011c_e230u32
    } else {
        0x011c_fbb4u32
    };
    let value = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    let chance = x87_quiet_bits(e.mem.u32(value));
    let roll = typed_call!(
        forms::FAMILY,
        0x0047_6b70,
        forms::operations::random_float(e, 0.0f32, 1.0f32)
    );
    if x87_load32(chance) > f64::from(roll) {
        apply_hit(e, p, actor, enemy);
    }
    consume_ammo(e, p, actor, state);
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009c_bb70, update_low_attack(Ptr))]
}
