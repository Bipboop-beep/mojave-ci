//! The detection level, the death, the hit, the player's combat and the life state on the paths of
//! the player and a teammate.

use super::actor_p3_world::{answer, answer_slot, eax, quiet, ACTOR, PROCESS, SPARE};
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::ai::actor_p3::{self, Actor, HitData};

const PLAYER: u32 = 0x011d_ea3c;
const CURRENT_PROCESS: u32 = 0x68;
const GET_PROCESS: u32 = 0x008d_8520;
const ACTOR_KIND: u32 = 0x360;
const NODE: u32 = 0x1d0;
const COMBAT: u32 = 0x0049_3bb0;
const TEAMMATE: u32 = 0x0056_6950;
const OTHER: u32 = SPARE[0];
const HIT: u32 = SPARE[1];
const WEAPON: u32 = SPARE[2];
const ITEM: u32 = SPARE[3];

fn compare(entry: (u32, AbiFn), seed: fn(&mut Engine) -> Vec<u32>) {
    let at = entry.0;
    for teammate in [0, 1] {
        Diff::new(entry)
            .family_with_doubles(&engine_typed::ai::AI)
            .setup(move |e, _| {
                quiet(e, at);
                answer(e, TEAMMATE, eax(teammate));
                e.mem.set_u32(OTHER + CURRENT_PROCESS, PROCESS);
                answer(e, GET_PROCESS, eax(PROCESS));
                seed(e)
            })
            .run()
            .assert_same();
    }
}

#[test]
fn detection_teammate_sources() {
    const DISTANCE_LIMIT: u32 = 0x0108_4d28;
    const FORMULA: u32 = 0x0064_2ed0;
    const SEEN: u32 = SPARE[2];
    const SEEN_LINE: u32 = SPARE[3];
    compare(
        entry!(
            0x008a_0d10,
            actor_p3::actor_get_detection_level_against_actor(
                Ptr<Actor>,
                u8,
                Ptr<Actor>,
                Ptr,
                u8,
                u8,
                u32,
                Ptr,
            ) -> i32
        ),
        |e| {
            e.mem.set_u32(PLAYER, ACTOR);
            e.mem.set_f64(DISTANCE_LIMIT, 8192.0);
            answer_slot(e, OTHER, NODE, eax(1));
            answer_slot(e, OTHER + 0xa4, 0x28, eax(7));
            answer(e, COMBAT, eax(1));
            answer(e, FORMULA, eax(55));
            vec![ACTOR, 1, OTHER, SEEN, 9, 0, 0, SEEN_LINE]
        },
    );
}

fn kill() -> (u32, AbiFn) {
    entry!(
        0x0089_d900,
        actor_p3::actor_kill(Ptr<Actor>, Ptr<Actor>, f32)
    )
}

#[test]
fn kill_on_its_early_return() {
    compare(kill(), |e| {
        answer_slot(e, ACTOR, 0x22c, eax(1));
        vec![ACTOR, OTHER, 1.0_f32.to_bits()]
    });
}

#[test]
fn kill_challenge_for_player_attacker() {
    compare(kill(), |e| {
        e.mem.set_u32(PLAYER, OTHER);
        answer_slot(e, OTHER, ACTOR_KIND, eax(1));
        vec![ACTOR, OTHER, 1.0_f32.to_bits()]
    });
}

#[test]
fn player_killed_with_progress_export() {
    const EXPORT_PROGRESS: u32 = 0x0045_4af0;
    compare(kill(), |e| {
        e.mem.set_u32(PLAYER, ACTOR);
        answer(e, EXPORT_PROGRESS, eax(1));
        vec![ACTOR, OTHER, 1.0_f32.to_bits()]
    });
}

#[test]
fn impact_script_attacker_weapon_and_armor_damage() {
    const CONTAINER_CHANGES: u32 = 0x0041_8520;
    const WORN_ITEM: u32 = 0x004c_8c10;
    compare(
        entry!(
            0x0089_a760,
            actor_p3::actor_hit_me(Ptr<Actor>, Ptr<HitData>, u8)
        ),
        |e| {
            e.mem.set_u32(PLAYER, OTHER);
            let hit = Ptr::new(HIT);
            e.set(hit, HitData::pAggressor, Ptr::new(OTHER));
            e.set(hit, HitData::pTarget, Ptr::new(ACTOR));
            e.set(hit, HitData::pWeapon, Ptr::new(WEAPON));
            e.set(hit, HitData::eDamageLimb, -1);
            e.set(hit, HitData::fHealthDamage, 12.0);
            e.set(hit, HitData::fTotalDamage, 15.0);
            e.set(hit, HitData::fArmorDamage, 6.0);
            answer_slot(e, ACTOR, ACTOR_KIND, eax(1));
            answer_slot(e, ACTOR, NODE, eax(ITEM));
            answer(e, CONTAINER_CHANGES, eax(WEAPON));
            answer(e, WORN_ITEM, eax(ITEM));
            vec![ACTOR, HIT, 1]
        },
    );
}

#[test]
fn combat_respects_player_controls() {
    const CONTROLLER: u32 = SPARE[1];
    const TARGET_OFFSET: u32 = 0xc0;
    const TARGET: u32 = 0x0040_30b0;
    const COMBAT_GROUP: u32 = 0x80;
    compare(
        entry!(0x008a_03a0, actor_p3::fn_008a03a0(Ptr<Actor>)),
        |e| {
            e.mem.set_u32(PLAYER, OTHER);
            answer(e, COMBAT, eax(1));
            answer_slot(e, PROCESS, 0x22c, eax(CONTROLLER));
            answer(e, TARGET, eax(OTHER));
            e.mem.set_u32(CONTROLLER + TARGET_OFFSET, OTHER);
            // The group's target array (+8: elements at +4, count at +8) lists the target; the
            // count (`0044ddc0`) reads its word at +8.
            e.mem.set_u32(CONTROLLER + COMBAT_GROUP, SPARE[2]);
            e.register_double(0x0044_ddc0, |e, a| eax(e.mem.u32(a[0] + 8)));
            let targets = e.mem.alloc(0x68);
            e.mem.set_u32(targets, OTHER);
            e.mem.set_u32(SPARE[2] + 0xc, targets);
            e.mem.set_u32(SPARE[2] + 0x10, 1);
            vec![ACTOR]
        },
    );
}

#[test]
fn health_reset() {
    compare(
        entry!(
            0x008a_0960,
            actor_p3::actor_restore_full_health_and_conditions(Ptr<Actor>)
        ),
        |_| vec![ACTOR],
    );
}

#[test]
fn life_state_change_mark() {
    compare(
        entry!(0x008a_1800, actor_p3::actor_set_life_state(Ptr<Actor>, u32)),
        |_| vec![ACTOR, 1],
    );
}
