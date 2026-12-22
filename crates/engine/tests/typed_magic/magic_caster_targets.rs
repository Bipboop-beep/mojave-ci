//! The `MagicCaster` target search (`magic::magic_caster_targets`) against its translations:
//! `FindTargets`, `FindTargetsInArea`, `FindTargets_ov2`, `GetTouchTarget` and the collection
//! `00818ce0`.
//!
//! What stands in: the caster's, spell's, reference's and projectile's vtable slots, the effect
//! items' getters, the settings and the other units' functions. Where a test names the magic
//! family, the batch's own functions run natively in the typed run.

use engine_core::extend::{jip_patches, Owner, SiteSlot};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, magic_caster_targets as targets};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

/// The constants the target search reads: the doubles `0.0`, `0.5`, `2.0`, `0.75`, the float
/// `4.0`, the default point and the explosion offset.
fn constants(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_d000,
        0x0101_e000,
        0x011a_9000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f64(0x0101_1590, 2.0);
    e.mem.set_f64(0x0101_de30, 0.75);
    e.mem.set_f32(0x0101_e570, 4.0);
    e.mem.set_u32(0x011f_426c, 0x1010);
    e.mem.set_u32(0x011f_4270, 0x2020);
    e.mem.set_u32(0x011f_4274, 0x3030);
    e.mem.set_u32(0x011a_9478, 0x1111);
    e.mem.set_u32(0x011a_947c, 0x2222);
    e.mem.set_u32(0x011a_9480, 0x3333);
}

/// An object whose vtable maps the given slots (byte offset, target).
fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let o = e.mem.alloc(0x100);
    let vt = e.mem.alloc(0x800);
    e.mem.set_u32(o, vt);
    for (slot, target) in slots {
        e.mem.set_u32(vt + slot, *target);
    }
    o
}

/// A `float` setting read through `00403e20`: each named setting's value.
fn settings(e: &mut Engine, values: &[(u32, f32)]) {
    let values = values.to_vec();
    e.register_double(0x0040_3e20, move |e, a| {
        let value = values
            .iter()
            .find(|(s, _)| *s == a[0])
            .map(|(_, v)| *v)
            .unwrap_or(0.0);
        let p = e.mem.alloc(4);
        e.mem.set_f32(p, value);
        p.into_ret()
    });
}

const AREA_FACTOR: u32 = 0x011d_15e0;
const TOUCH_DISTANCE: u32 = 0x011d_1a90;
const DEFAULT_TOUCH_SETTING: u32 = 0x011c_f84c;
const FLOAT_MAX: u32 = 0x0101_6970;
const PLAYER: u32 = 0x011d_ea3c;
const FTOL: u32 = 0x00ec_62c0;
const DISTANCE_TO_POINT: u32 = 0x0057_2380;
const ACTOR_EXCLUDED: u32 = 0x008a_ce90;
const GET_SCALE: u32 = 0x0056_7400;
const ACTOR_REACHES: u32 = 0x009a_6ae0;
const DISTANCE_BETWEEN_FACING_ACTORS: u32 = 0x009a_64d0;
const HIGH_ACTORS: u32 = 0x0071_7e50;
const ACTOR_COUNT: u32 = 0x005b_e5c0;
const ACTOR_AT: u32 = 0x0096_8670;
const LIST_ADD: u32 = 0x005a_e3d0;
const LOCAL_LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LOCAL_LIST_REMOVE_ALL: u32 = 0x0047_0470;
const LOCAL_LIST_DESTRUCT: u32 = 0x0046_ffb0;
const GET_COSTLIEST_EFFECT: u32 = 0x0040_64d0;
const GET_AV_EFFECT: u32 = 0x0040_a300;
const HAS_TOUCH_EFFECT: u32 = 0x0040_5fe0;
const HAS_TARGET_EFFECT: u32 = 0x0040_5f30;
const CAN_BE_POISON: u32 = 0x0040_5da0;

/// The caster actor's stats object and this caster's vtable slots.
fn actor_caster(e: &mut Engine, is_actor: bool, slots: &[(u32, u32)]) -> u32 {
    let stats = e.mem.alloc(8);
    let stats_vt = e.mem.alloc(0x200);
    e.mem.set_u32(stats, stats_vt);
    e.mem.set_u32(stats_vt + 0x100, 0x0300_0100);
    e.register_double(0x0300_0100, move |_, _| ret(u32::from(is_actor)));
    let mut all = slots.to_vec();
    all.push((0x2c, 0x0300_002c));
    let this = object(e, &all);
    e.register_double(0x0300_002c, move |_, _| ret(stats));
    this
}

#[test]
fn find_targets_in_area_walks_the_reference_list() {
    Diff::new(entry!(
        0x0081_6f10,
        targets::magic_caster_find_targets_in_area(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, f32
        )
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        let w = case.word(0);
        settings(e, &[(AREA_FACTOR, 2.0)]);
        e.register_double(FTOL, |_, _| ret(2));
        let this = actor_caster(e, w & 0x40 != 0, &[]);
        let actor = if w & 0x40 != 0 {
            this.wrapping_sub(0x88)
        } else {
            0
        };
        let effect = e.mem.alloc(0x20);
        e.mem.set_u32(effect + 0xc, 0x4444);
        let reference = object(
            e,
            &[
                (0x19c, 0x0300_019c),
                (0x1d0, 0x0300_01d0),
                (0x1f4, 0x0300_01f4),
            ],
        );
        let target = if actor == 0 {
            let target = object(e, &[(0, 0x0300_0000), (0xc, 0x0300_000c)]);
            e.register(0x0300_000c, |_, _| ret(0));
            target
        } else {
            let target = super::actor_target(e, actor);
            e.mem.set_u32(e.mem.u32(target), 0x0300_0000);
            target
        };
        e.register_double(0x0300_0000, |_, _| ret(1));
        e.register_double(0x0300_019c, move |_, _| {
            ret(if w & 2 != 0 { target } else { 0 })
        });
        e.register_double(0x0300_01d0, |_, _| ret(1));
        e.register_double(0x0300_01f4, |e, _| ret(e.mem.alloc(0xc)));
        e.register_double(DISTANCE_TO_POINT, move |_, _| Ret {
            st0: if w & 0x20 != 0 { 100.0 } else { 1.0 },
            ..Ret::default()
        });
        e.register_double(ACTOR_EXCLUDED, |_, _| ret(0));
        let projectile = object(e, &[(0x318, 0x0300_0318), (0x308, 0x0300_0308)]);
        e.register_double(0x0300_0318, |_, _| ret(1));
        e.register_double(0x0300_0308, ok);
        let spell = object(e, &[(0x18, 0x0300_0018)]);
        e.register_double(0x0300_0018, move |_, _| {
            ret(if w & 0x10 != 0 { 5 } else { 0 })
        });
        let _actor_object = object(e, &[(0x480, 0x0300_0480)]);
        e.register_double(0x0300_0480, ok);
        // The list: one node with a reference, then an empty node.
        let node = e.mem.alloc(8);
        let empty = e.mem.alloc(8);
        e.mem.set_u32(node, if w & 1 != 0 { reference } else { 0 });
        e.mem.set_u32(node + 4, empty);
        let found = e.mem.alloc(4);
        e.mem.set_u8(found, 0);
        vec![
            this,
            spell,
            effect,
            if w & 8 != 0 { 0x1000 } else { 0 },
            if w & 8 != 0 { 1 } else { 0 },
            2,
            3,
            object(e, &[(0x0, 0x0300_0000)]),
            if w & 4 != 0 { projectile } else { 0 },
            node,
            found,
            1.0f32.to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn get_touch_target_takes_the_nearest_candidate() {
    Diff::new(entry!(
        0x0081_7620,
        targets::magic_caster_get_touch_target(Ptr) -> u32
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0056_7400, 0x005b_e5c0, 0x009a_6ae0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        let w = case.word(0);
        e.map(0x0101_6000, 0x1000);
        e.mem.set_f32(FLOAT_MAX, f32::MAX);
        e.map(0x011d_e000, 0x1000);
        e.mem.set_u32(PLAYER, if w & 1 != 0 { 0x5000 } else { 0 });
        settings(e, &[(DEFAULT_TOUCH_SETTING, 3.0)]);
        let base = e.mem.alloc(0x100);
        let this = base + 0x88;
        let this_vt = e.mem.alloc(0x800);
        e.mem.set_u32(this, this_vt);
        e.mem.set_u32(this_vt + 0x2c, 0x0300_002c);
        let stats = e.mem.alloc(8);
        let stats_vt = e.mem.alloc(0x200);
        e.mem.set_u32(stats, stats_vt);
        e.mem.set_u32(stats_vt + 0x100, 0x0300_0100);
        let is_actor = w & 2 != 0;
        e.register_double(0x0300_0100, move |_, _| ret(u32::from(is_actor)));
        e.register_double(0x0300_002c, move |_, _| ret(stats));
        let actor_vt = e.mem.alloc(0x800);
        e.mem.set_u32(base, actor_vt);
        e.mem.set_u32(actor_vt + 0x380, 0x0300_0380);
        e.register_double(0x0300_0380, |_, _| Ret {
            st0: 2.0,
            ..Ret::default()
        });
        e.register_double(GET_SCALE, |_, _| Ret {
            st0: 1.0,
            ..Ret::default()
        });
        let distance = if w & 4 != 0 { 10.0 } else { 1.0 };
        e.register_double(DISTANCE_BETWEEN_FACING_ACTORS, move |_, _| Ret {
            st0: distance,
            ..Ret::default()
        });
        e.register_double(ACTOR_REACHES, move |e, a| {
            e.mem.set_u32(a[2], 0.5f32.to_bits());
            ret(u32::from(w & 8 != 0))
        });
        let actors = e.mem.alloc(8);
        e.register_double(HIGH_ACTORS, move |_, _| {
            ret(if w & 0x10 != 0 { actors } else { 0 })
        });
        e.register_double(ACTOR_COUNT, move |_, _| {
            ret(if w & 0x10 != 0 { 1 } else { 0 })
        });
        let item = object(
            e,
            &[
                (0x100, 0x0300_0100),
                (0x22c, 0x0300_022c),
                (0x1d0, 0x0300_01d0),
            ],
        );
        e.register_double(ACTOR_AT, move |_, _| ret(item));
        e.register_double(0x0300_0100, |_, _| ret(1));
        e.register_double(0x0300_022c, |_, _| ret(0));
        e.register_double(0x0300_01d0, |_, _| ret(1));
        vec![this]
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

#[test]
fn the_area_collection_adds_the_player() {
    Diff::new(entry!(
        0x0081_8ce0,
        targets::fn_00818ce0(Ptr, u32, u32, u32, u32, u32, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0040_3e20,
        0x0057_2380,
        0x005b_e5c0,
        0x008a_ce90,
        0x00ec_43fb,
    ])
    .goes_by_address(&[0x008d_6f30])
    .goes_by_address(&[0x008d_6f30])
    .goes_by_address(&[0x0040_3e60])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w = case.word(0);
        settings(e, &[(AREA_FACTOR, 1.0)]);
        e.map(0x011d_e000, 0x1000);
        let this = actor_caster(e, false, &[]);
        let item = e.mem.alloc(0x20);
        super::item_setting(e, item, 0);
        e.mem.set_u32(item + 4, 10);
        e.mem.set_u32(item + 0xc, 2);
        let spell = object(e, &[]);
        e.mem.set_u32(spell + 0x10, item);
        let spell_item = object(e, &[]);
        e.register_double(0x00ec_43fb, move |_, _| {
            ret(if w & 1 != 0 { spell_item } else { 0 })
        });
        let actors = e.mem.alloc(8);
        e.register_double(HIGH_ACTORS, move |_, _| ret(actors));
        e.register_double(ACTOR_COUNT, |_, _| ret(0));
        let player = object(e, &[(0x1d0, 0x0300_01d0)]);
        e.mem.set_u32(PLAYER, if w & 2 != 0 { player } else { 0 });
        e.register_double(0x0300_01d0, |_, _| ret(1));
        e.register_double(DISTANCE_TO_POINT, |_, _| Ret {
            st0: 1.0,
            ..Ret::default()
        });
        e.register_double(ACTOR_EXCLUDED, |_, _| ret(0));
        e.register_double(LIST_ADD, ok);
        let caster = object(e, &[]);
        e.register_double(0x0043_0830, move |_, _| ret(caster));
        vec![this, spell, 2, 1, 2, 3, e.mem.alloc(0x10)]
    })
    .goes_by_address(&[0x0071_7e50])
    .run()
    .assert_same();
}

const HOOK_MODE: u32 = 0x0301_f000;
const CAST_ARGUMENT: u32 = HOOK_MODE + 4;
const ALCHEMY_ARGUMENTS: u32 = CAST_ARGUMENT + 4;

fn touch_slot(e: &mut Engine, a: &[u32]) -> Option<u32> {
    e.mem.set_u32(CAST_ARGUMENT, a[0]);
    match e.mem.u32(HOOK_MODE) {
        2 => None,
        3 => Some(0),
        _ => Some(1),
    }
}

fn alchemy_skills(e: &mut Engine, a: &[u32]) -> Option<u32> {
    for (i, &word) in a.iter().enumerate() {
        e.mem.set_u32(ALCHEMY_ARGUMENTS + i as u32 * 4, word);
    }
    (e.mem.u32(HOOK_MODE) != 2).then_some(0)
}

fn install_target_hooks(e: &mut Engine, mode: u32) {
    const TOUCH_SLOT: u32 = 0x0081_5ee6;
    const ALCHEMY_SKILLS: u32 = 0x0081_6519;
    if mode == 0 {
        return;
    }
    e.map(HOOK_MODE, 0x1000);
    e.mem.set_u32(HOOK_MODE, mode);
    e.set_jip_patches(if mode == 1 {
        jip_patches::INSTALLED
    } else {
        jip_patches::FIXES
    });
    e.on_site(SiteSlot::new(Owner::Jip, TOUCH_SLOT), touch_slot);
    e.on_site(SiteSlot::new(Owner::Jip, ALCHEMY_SKILLS), alchemy_skills);
}

#[test]
fn find_targets_applies_the_spell() {
    Diff::new(entry!(
        0x0081_5d00,
        targets::magic_caster_find_targets(Ptr, f32, u32, u8, f32, u8)
    ))
    .goes_by_address(&[0x0040_a300])
    .goes_by_address(&[0x0081_8af0, 0x0081_5410])
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0040_5f30,
        0x0040_5fe0,
        0x0046_ffb0,
        0x0047_0470,
        0x0096_a2d0,
        0x00ec_43fb,
    ])
    .goes_by_address(&[
        0x0040_3e20,
        0x0040_4010,
        0x0040_5da0,
        0x0056_7400,
        0x0081_8ce0,
        0x0082_4e70,
        0x0082_5c00,
    ])
    .goes_by_address(&[0x0063_9b20])
    .control_words(&super::ROUNDING_BY_THREAD)
    .goes_by_address(&[0x0040_29d0])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 0x17, 0x1f, 0x24, 0x25]),
        Input::Of(&[0, 1, 2, 3, 4]),
    ])
    .setup(|e, case| {
        let w = case.word(0);
        constants(e);
        e.map(0x011d_e000, 0x1000);
        install_target_hooks(e, case.word(1));
        settings(e, &[(TOUCH_DISTANCE, 1.0)]);
        let caster_ref = object(
            e,
            &[
                (0x100, 0x0300_0100),
                (0x360, 0x0300_0360),
                (0x380, 0x0300_0380),
            ],
        );
        e.register_double(0x0300_0360, |_, _| ret(0));
        // With no process the alchemy getters dispatch through CachedValuesOwner.
        let owner_vt = e.mem.alloc(0x1c);
        e.mem.set_u32(caster_ref + 0xa8, owner_vt);
        e.mem.set_u32(owner_vt + 0x14, 0x0300_0a14);
        e.mem.set_u32(owner_vt + 0x18, 0x0300_0a18);
        e.register_double(0x0300_0a14, |_, _| st0(1.25));
        e.register_double(0x0300_0a18, |_, _| st0(0.75));
        e.mem
            .set_u32(PLAYER, if w & 8 != 0 { caster_ref } else { 0 });
        e.register_double(0x0300_0100, move |_, _| ret(u32::from(w & 4 != 0)));
        e.register_double(0x0300_0380, |_, _| st0(2.0));
        e.register_double(GET_SCALE, |_, _| st0(1.0));
        e.register_double(0x0040_4010, |_, _| st0(1.0));
        e.register_double(DISTANCE_BETWEEN_FACING_ACTORS, move |_, _| Ret {
            st0: if w & 0x10 != 0 { 10.0 } else { 0.5 },
            ..Ret::default()
        });
        let caster = object(
            e,
            &[
                (0x18, 0x0300_0018),
                (0x2c, 0x0300_002c),
                (0x30, 0x0300_0030),
                (0x34, 0x0300_0034),
                (0x38, 0x0300_0038),
                (0x3c, 0x0300_003c),
                (0x4c, 0x0300_004c),
                (0x40, 0x0300_0040),
                (0x44, 0x0300_0044),
                (0x48, 0x0300_0048),
            ],
        );
        // GetCasterAsActor subtracts the offset of the embedded MagicCaster.
        let this = caster_ref + 0x88;
        e.mem.set_u32(this, e.mem.u32(caster));
        e.register_double(0x0300_002c, move |_, _| ret(caster_ref));
        e.register_double(0x0300_0018, |_, _| ret(0));
        e.register_double(0x0300_0030, |_, _| ret(0));
        let spell = object(e, &[(0x18, 0x3000_0018)]);
        e.register_double(0x0300_0034, move |_, _| ret(spell));
        e.register_double(0x0300_0040, ok);
        let desired = object(e, &[(4, 0x0300_0004)]);
        let other = object(
            e,
            &[
                (0x100, 0x0300_0100),
                (0x214, 0x0300_0214),
                (0x1f4, 0x0300_01f4),
            ],
        );
        const POSITION: u32 = 0x30;
        e.register_double(0x0300_01f4, |_, a| ret(a[0] + POSITION));
        e.register_double(0x0300_0214, |_, _| ret(9));
        e.register_double(0x0300_0004, move |_, _| {
            ret(if w & 0x10 != 0 { other } else { 0 })
        });
        e.register_double(0x0300_0044, move |_, _| {
            ret(if w & 2 != 0 { desired } else { 0 })
        });
        e.register_double(0x0300_0048, ok);
        e.register_double(0x3000_0018, move |_, _| {
            ret(if w & 0x20 != 0 { 7 } else { 0 })
        });
        const SETTING_DURATION: u32 = 0x0063_9b20;
        const ALCHEMY_TYPE: u32 = 0x0118_30cc;
        const ITEM: u32 = 0x0c;
        const FIRST_EFFECT: u32 = 0x10;
        let alchemy = e.mem.alloc(0xd8);
        let item = e.mem.alloc(0x30);
        let active = object(e, &[(0, 0x0300_004d)]);
        // The alchemy path consults the setting's archetype and its actor value flags.
        super::item_setting(e, item, 0);
        e.mem.set_u32(active + ITEM, item);
        if w & 0x20 != 0 {
            e.mem.set_u32(spell + FIRST_EFFECT, item);
        }
        e.register_double(0x0300_0038, |_, _| ret(1));
        e.register_double(0x0300_003c, |_, _| st0(0.5));
        e.register_double(0x0300_004c, move |_, _| ret(active));
        e.register_double(0x0300_004d, ok);
        e.mem.set_u8(alchemy + 0xbc, 6);
        e.register_double(SETTING_DURATION, |_, _| st0(10.0));
        e.register_double(HAS_TOUCH_EFFECT, move |_, _| ret(u32::from(w & 1 != 0)));
        e.register_double(0x00ec_43fb, move |_, a| {
            ret(if a[3] == ALCHEMY_TYPE { alchemy } else { 0 })
        });
        e.register_double(CAN_BE_POISON, |_, _| ret(0));
        e.register_double(HAS_TARGET_EFFECT, |_, _| ret(0));
        e.register_double(GET_COSTLIEST_EFFECT, |e, a| {
            ret(if a[1] == 0 { e.mem.u32(a[0] + 4) } else { 0 })
        });
        e.register_double(GET_AV_EFFECT, |_, _| ret(0));
        e.register_double(LOCAL_LIST_CONSTRUCT, ok);
        e.register_double(LOCAL_LIST_REMOVE_ALL, ok);
        e.register_double(LOCAL_LIST_DESTRUCT, ok);
        vec![
            this,
            1.5f32.to_bits(),
            0,
            u32::from(w & 0x20 == 0),
            2.0f32.to_bits(),
            0,
        ]
    })
    .goes_by_address(&[0x00a6_d2d0, 0x0040_29d0])
    .goes_by_address(&[0x0080_4bc0, 0x0040_3ea0])
    .run()
    .assert_same();
}

#[test]
fn find_targets_ov2_walks_a_projectile() {
    Diff::new(entry!(
        0x0081_7160,
        targets::magic_caster_find_targets_ov2(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, f32, f32
        )
    ))
    .goes_by_address(&[0x0081_8ce0, 0x0081_7940, 0x0081_6f10, 0x0081_5410])
    .family(&leaf::LEAVES)
    .goes_by_address(&[
        0x0040_86a0,
        0x0046_ffb0,
        0x0047_0470,
        0x0080_4bc0,
        0x0096_a2d0,
    ])
    .goes_by_address(&[0x0080_3e80])
    .goes_by_address(&[0x004f_d400])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w = case.word(0);
        constants(e);
        settings(e, &[(AREA_FACTOR, 1.0)]);
        const PROCESS_LISTS: u32 = 0x011e_0e80;
        const HIGH_ACTOR_COUNT: u32 = 4 + 0x20;
        e.map(PROCESS_LISTS, HIGH_ACTOR_COUNT + 4);
        e.mem.set_u32(PROCESS_LISTS + HIGH_ACTOR_COUNT, 0);
        let player = object(e, &[(0x1d0, 0x0300_01d0)]);
        e.map(PLAYER, 4);
        e.mem.set_u32(PLAYER, player);
        e.register_double(0x0300_01d0, ok);
        e.register_double(0x00ec_43fb, |_, _| ret(0));
        e.register_double(LOCAL_LIST_CONSTRUCT, ok);
        e.register_double(LOCAL_LIST_REMOVE_ALL, ok);
        e.register_double(LOCAL_LIST_DESTRUCT, ok);
        e.register_double(GET_COSTLIEST_EFFECT, |_, _| ret(0));
        e.register_double(0x0040_86a0, |_, _| ret(3));
        e.register_double(0x004f_d400, |_, _| ret(0x4444));
        e.register_double(0x0080_3e80, ok);
        e.register_double(0x0080_4bc0, ok);
        e.register_double(0x0080_4cb0, ok);
        e.register_double(0x0069_3d50, ok);
        let this = actor_caster(e, false, &[(0x3c, 0x0300_003c), (0x4c, 0x0300_004c)]);
        e.register_double(0x0300_003c, |_, _| Ret {
            st0: 0.5,
            ..Ret::default()
        });
        let active = object(e, &[(0, 0x0300_0000)]);
        e.register_double(0x0300_0000, ok);
        e.register_double(0x0300_004c, move |_, _| ret(active));
        let spell = object(e, &[(0x18, 0x3000_0018)]);
        e.register_double(0x3000_0018, move |_, _| ret(if w & 1 != 0 { 0 } else { 2 }));
        let item = e.mem.alloc(0x20);
        super::item_setting(e, item, 0);
        e.mem.set_u32(item + 4, 10);
        e.mem.set_u32(item + 0xc, 2);
        e.mem.set_u32(spell + 0x10, item);
        const EFFECT_ITEM: u32 = 0xc;
        e.mem.set_u32(active + EFFECT_ITEM, item);
        let reference = object(e, &[(0x19c, 0x0300_019c)]);
        let magic_target = object(e, &[(0, 0x0300_0000)]);
        e.register_double(0x0300_019c, move |_, _| ret(magic_target));
        e.register_double(0x0091_85e0, |_, _| ret(0));
        vec![
            this,
            spell,
            0x1000,
            1,
            2,
            3,
            0,
            if w & 2 != 0 { reference } else { 0 },
            0,
            1.0f32.to_bits(),
            1.0f32.to_bits(),
        ]
    })
    .run()
    .assert_same();
}
