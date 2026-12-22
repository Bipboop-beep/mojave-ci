//! Actor hooks with the patch absent, installed without an answer, and handling the call.

use super::actor_p3_world::{
    answer, answer_slot, eax, quiet, ACTOR, GOES_BY_ADDRESS, PROCESS, SPARE,
};
use engine_core::extend::{jip_patches, Hook};
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::ai::actor_p3::{self, Actor, HitData};
use std::cell::RefCell;

const PLAYER: u32 = 0x011d_ea3c;
const CURRENT_PROCESS: u32 = 0x68;
const GET_PROCESS: u32 = 0x008d_8520;
const ACTOR_KIND: u32 = 0x360;
const NODE: u32 = 0x1d0;
const COMBAT: u32 = 0x0049_3bb0;
const OTHER: u32 = SPARE[0];
const HIT: u32 = SPARE[1];
const WEAPON: u32 = SPARE[2];
const ITEM: u32 = SPARE[3];

const CHALLENGE: u32 = 0x0089_dc0e;
const STORE_KILLER: u32 = 0x0089_e790;
const KEEP_KILLER: u32 = 0x0089_f351;
const ON_KILL: u32 = 0x0089_f4a4;
const AMMO_IMPACT: u32 = 0x0089_abdc;
const ATTACKER_WEAPON: u32 = 0x0089_b455;
const ARMOR_DAMAGE: u32 = 0x0089_d2ff;
const CONTROL_FLAG: u32 = 0x008a_04b2;
const NO_HEALTH_RESET: u32 = 0x008a_0963;
const TEAMMATE: u32 = 0x008a_0dab;
const STEALTH: u32 = 0x008a_1291;
const TEAMMATE_FLAG: u32 = 0x008a_131d;
const LEVEL_SOURCE: u32 = 0x008a_147c;
const DETECTION: u32 = 0x008a_152d;
const LIFE_STATE: u32 = 0x008a_19cf;

const MODE: u32 = 0x0310_0000;
const COUNT: u32 = MODE + 4;
const TRACE: u32 = COUNT + 4;
const RECORD_BYTES: u32 = 4 * (1 + 3);
const OFF: u32 = 0;
const PASS: u32 = 1;
const REPLACE: u32 = 2;
const ADJUST: u32 = 3;

thread_local! {
    static SITES: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

fn record<const SITE: u32>(e: &mut Engine, args: &[u32]) -> Option<u32> {
    SITES.with(|sites| sites.borrow_mut().push(SITE));
    let n = e.mem.u32(COUNT);
    let at = TRACE + n * RECORD_BYTES;
    e.mem.set_u32(COUNT, n + 1);
    e.mem.set_u32(at, SITE);
    for (arg, offset) in args.iter().zip([4, 8, 12]) {
        e.mem.set_u32(at + offset, *arg);
    }
    let mode = e.mem.u32(MODE);
    if mode == PASS {
        return None;
    }
    Some(match SITE {
        DETECTION if mode == ADJUST => 0x1_fff9, // Add -7 to the formula.
        DETECTION => 39,
        LEVEL_SOURCE => ACTOR + 0xa4,
        ATTACKER_WEAPON => WEAPON,
        TEAMMATE | TEAMMATE_FLAG | STEALTH | CHALLENGE if mode == ADJUST => 0x100,
        _ => 1,
    })
}

fn install(e: &mut Engine, mode: u32) {
    SITES.with(|sites| sites.borrow_mut().clear());
    e.map(MODE, 0x1000);
    e.mem.set_u32(MODE, mode);
    if mode != OFF {
        e.set_jip_patches(jip_patches::INSTALLED | jip_patches::FIXES | jip_patches::NPC_PERKS);
        e.set_hook_users(Hook::NoHealthReset, 1);
        e.set_hook_users(Hook::GetDetectionValue, 1);
        e.set_jg_events(true);
    }
    e.on_site_for_test(CHALLENGE, record::<CHALLENGE>);
    e.on_site_for_test(STORE_KILLER, record::<STORE_KILLER>);
    e.on_site_for_test(KEEP_KILLER, record::<KEEP_KILLER>);
    e.on_site_for_test(ON_KILL, record::<ON_KILL>);
    e.on_site_for_test(AMMO_IMPACT, record::<AMMO_IMPACT>);
    e.on_site_for_test(ATTACKER_WEAPON, record::<ATTACKER_WEAPON>);
    e.on_site_for_test(ARMOR_DAMAGE, record::<ARMOR_DAMAGE>);
    e.on_site_for_test(CONTROL_FLAG, record::<CONTROL_FLAG>);
    e.on_site_for_test(NO_HEALTH_RESET, record::<NO_HEALTH_RESET>);
    e.on_site_for_test(TEAMMATE, record::<TEAMMATE>);
    e.on_site_for_test(STEALTH, record::<STEALTH>);
    e.on_site_for_test(TEAMMATE_FLAG, record::<TEAMMATE_FLAG>);
    e.on_site_for_test(LEVEL_SOURCE, record::<LEVEL_SOURCE>);
    e.on_site_for_test(DETECTION, record::<DETECTION>);
    e.on_site_for_test(LIFE_STATE, record::<LIFE_STATE>);
}

fn compare_sites(entry: (u32, AbiFn), expected: &[u32], seed: fn(&mut Engine) -> Vec<u32>) {
    let at = entry.0;
    for mode in [OFF, PASS, REPLACE, ADJUST] {
        Diff::new(entry)
            .family_with_doubles(&engine_typed::ai::AI)
            .goes_by_address(GOES_BY_ADDRESS)
            .setup(move |e, _| {
                quiet(e, at);
                install(e, mode);
                e.mem.set_u32(OTHER + CURRENT_PROCESS, PROCESS);
                answer(e, GET_PROCESS, eax(PROCESS));
                seed(e)
            })
            .goes_by_address(&[0x0055_32a0])
            .goes_by_address(&[0x004c_8c10])
            .goes_by_address(&[0x0057_b0a0, 0x005f_5950, 0x0070_14e0])
            .goes_by_address(&[0x0057_b0a0])
            .goes_by_address(&[
                0x00ad_8930,
                0x00ad_8d10,
                0x00ad_88f0,
                0x00ad_8ce0,
                0x00ad_8830,
            ])
            .goes_by_address(&[0x0057_4900])
            .goes_by_address(&[0x0043_5e00, 0x0055_d520, 0x005d_8a70])
            .run()
            .assert_same();
        let wanted = if mode == OFF { &[][..] } else { expected };
        SITES.with(|sites| assert_eq!(&*sites.borrow(), wanted, "mode {mode} at {at:08x}"));
    }
}

#[test]
fn detection_override_and_teammate_sources() {
    const DISTANCE_LIMIT: u32 = 0x0108_4d28;
    const FORMULA: u32 = 0x0064_2ed0;
    const SEEN: u32 = SPARE[2];
    const SEEN_LINE: u32 = SPARE[3];
    compare_sites(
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
        &[TEAMMATE, STEALTH, TEAMMATE_FLAG, LEVEL_SOURCE, DETECTION],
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
fn kill_event_on_early_return() {
    compare_sites(kill(), &[ON_KILL], |e| {
        answer_slot(e, ACTOR, 0x22c, eax(1));
        vec![ACTOR, OTHER, 1.0_f32.to_bits()]
    });
}

#[test]
fn kill_challenge_for_player_attacker() {
    compare_sites(kill(), &[CHALLENGE, LIFE_STATE, LIFE_STATE, ON_KILL], |e| {
        e.mem.set_u32(PLAYER, OTHER);
        answer_slot(e, OTHER, ACTOR_KIND, eax(1));
        vec![ACTOR, OTHER, 1.0_f32.to_bits()]
    });
}

#[test]
fn player_killer_survives_progress_export() {
    const EXPORT_PROGRESS: u32 = 0x0045_4af0;
    compare_sites(
        kill(),
        &[STORE_KILLER, LIFE_STATE, LIFE_STATE, KEEP_KILLER, ON_KILL],
        |e| {
            e.mem.set_u32(PLAYER, ACTOR);
            answer(e, EXPORT_PROGRESS, eax(1));
            vec![ACTOR, OTHER, 1.0_f32.to_bits()]
        },
    );
}

#[test]
fn impact_script_attacker_weapon_and_armor_damage() {
    const CONTAINER_CHANGES: u32 = 0x0041_8520;
    const WORN_ITEM: u32 = 0x004c_8c10;
    compare_sites(
        entry!(
            0x0089_a760,
            actor_p3::actor_hit_me(Ptr<Actor>, Ptr<HitData>, u8)
        ),
        &[AMMO_IMPACT, ATTACKER_WEAPON, ARMOR_DAMAGE],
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
    compare_sites(
        entry!(0x008a_03a0, actor_p3::fn_008a03a0(Ptr<Actor>)),
        &[CONTROL_FLAG],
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
fn skip_health_reset() {
    compare_sites(
        entry!(
            0x008a_0960,
            actor_p3::actor_restore_full_health_and_conditions(Ptr<Actor>)
        ),
        &[NO_HEALTH_RESET],
        |_| vec![ACTOR],
    );
}

#[test]
fn life_state_change_mark() {
    compare_sites(
        entry!(0x008a_1800, actor_p3::actor_set_life_state(Ptr<Actor>, u32)),
        &[LIFE_STATE],
        |_| vec![ACTOR, 1],
    );
}
