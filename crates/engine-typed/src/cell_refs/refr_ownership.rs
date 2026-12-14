//! The reference's script, scale, ownership and encounter zone members (`005673c0` to `00567f40`):
//! `GetScriptPointer`, `GetScriptVariables`, `GetScale`, `GetOwner`, `IsPartofEvilFaction`,
//! `GetOwnershipGlobal` and `GetOwnershipRank` with the owner, global and rank setters and the
//! ownership's clear, `GetEncounterZone` and `SetEncounterZone`, `GetCalcLevel`, the actor cause
//! extra and the small field getters between (the base form's scale, the character controller's two
//! floats, the zone's rank and level). Most read or set an extra data of the reference's
//! `ExtraDataList`, the linked reference's after it. The scale setter (`00567490`) stays a
//! translation: JIP LN patches inside it (`0x5674D5`).
//!
//! The reference's list is looked up again before each access, including each write
//! to a linked reference. Called with `typed_call!` are the extra data
//! list's getters and setters (the extra data family's), the leaves (the words at +0 and +0x20),
//! the parent cell (`008d6f30`), the zone's owner (`009611e0`), the faction tests (the forms
//! family's), a setting's value, the first controller, and the module's own functions where one
//! calls another. Called by address: a form's type (`00401170`), as the reference's other members
//! call it, and the functions with no native body yet (the link `00568e50`, the furniture test
//! `00568680`, the default zone `00546a90`, the cell's and the world space's getters, the NPC's
//! scale, the player's level, the zone's level fallback). Virtual calls stay virtual, but for the
//! actor test (slot 0x100), which is the family's [`super::is_actor`].
//!
//! **Which thread.** Main for the scripts', the AI's and the menus' asks; the loaders' threads for
//! the scale a model load asks. Integers, but for the scale: `GetScale` multiplies the reference's
//! scale by the base form's through the x87 ([`x87_mul`], rounded by the control word, stored as a
//! float). The floats loaded go through the x87's load (a signalling NaN comes out quiet).

use super::load_3d::extra_list;
use super::queue::parent_cell;
use super::refr_animation::form_type;
use super::{base_form, is_actor, FAMILY};
use crate::{ai, dispatch, extra_data, forms, multibound};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0056_73c0, script_pointer(u32) -> u32),
        entry!(0x0056_73e0, script_variables(u32) -> u32),
        entry!(0x0056_7400, scale(u32) -> f32),
        entry!(0x0056_7470, base_scale(u32) -> f32),
        entry!(0x0056_7730, controller_float_550(u32) -> f32),
        entry!(0x0056_7750, controller_float_554(u32) -> f32),
        entry!(0x0056_7770, own_owner(u32) -> u32),
        entry!(0x0056_7790, owner(u32) -> u32),
        entry!(0x0056_78a0, is_part_of_evil_faction(u32) -> bool),
        entry!(0x0056_7960, ownership_global(u32) -> u32),
        entry!(0x0056_79f0, ownership_rank(u32) -> i32),
        entry!(0x0056_7ab0, zone_rank(u32) -> i32),
        entry!(0x0056_7ad0, set_owner(u32, u32)),
        entry!(0x0056_7b50, set_global(u32, u32)),
        entry!(0x0056_7bd0, set_rank(u32, i32)),
        entry!(0x0056_7c50, clear_ownership(u32)),
        entry!(0x0056_7d20, encounter_zone(u32) -> u32),
        entry!(0x0056_7d90, cell_encounter_zone(u32) -> u32),
        entry!(0x0056_7dd0, set_encounter_zone(u32, u32)),
        entry!(0x0056_7e10, calc_level(u32, u8) -> u32),
        entry!(0x0056_7ec0, zone_level(u32) -> u16),
        entry!(0x0056_7f00, actor_cause_controller(u32) -> u32),
        entry!(0x0056_7f40, set_actor_cause(u32, u32)),
    ]
}

/// `TESObjectREFR::fRefScale` (+0x3c).
const REF_SCALE: u32 = 0x3c;
/// The base form types with a scale of their own: `TESNPC` (`00944300`) and `TESCreature` (its
/// float at +0x13c, [`base_scale`]).
const FORM_TYPE_NPC: u8 = 0x2a;
const FORM_TYPE_CREATURE: u8 = 0x2b;
const CREATURE_SCALE: u32 = 0x13c;
/// The character controller's two floats (the scale setter keeps them).
const CONTROLLER_FLOAT_550: u32 = 0x550;
const CONTROLLER_FLOAT_554: u32 = 0x554;
/// The reference's slots: the changed-flags setter (0x48) and its actor base (0x1a4).
const SLOT_SET_CHANGED: u32 = 0x48;
const SLOT_ACTOR_BASE: u32 = 0x1a4;
/// The changed flags: ownership (0x40), encounter zone, actor cause.
const CHANGED_OWNERSHIP: u32 = 0x40;
const CHANGED_ZONE: u32 = 0x2000_0000;
const CHANGED_ACTOR_CAUSE: u32 = 0x8000_0000;
/// The player (a global).
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// The base form types that never take a zone's or a cell's owner.
const FORM_TYPE_1C: u8 = 0x1c;
const FORM_TYPE_15: u8 = 0x15;
/// The owner form types the evil test knows: `TESFaction` (8) and `TESNPC` (its
/// `TESActorBaseData` at +0x30).
const FORM_TYPE_FACTION: u8 = 8;
const ACTOR_BASE_DATA: u32 = 0x30;
/// `TESObjectREFR::pParentCell` (+0x40).
const PARENT_CELL: u32 = 0x40;
/// No rank.
const NO_RANK: i32 = -1;
/// An encounter zone's rank (+0x1c, signed) and level (+0x2c, a word), the level fallback.
const ZONE_RANK: u32 = 0x1c;
const ZONE_LEVEL: u32 = 0x2c;
/// `GetCalcLevel`: the player's level, the counter and its two settings.
const CALC_LEVEL_COUNTER: u32 = 0x011c_a420;
const SETTING_COUNTER_LIMIT: u32 = 0x011c_a2b0;
const SETTING_COUNTER_RESTART: u32 = 0x011c_a31c;

/// The first word of the link (`00559450`).
#[inline]
fn link_target(e: &mut Engine, link: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, link))
}

/// The zone unless it is none or the default zone.
#[inline]
fn own_zone(e: &mut Engine, zone: u32) -> bool {
    zone != 0
        && zone
            != typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6a90,
                crate::cell_refs::fields::tesobjectcell_read_owner_excluded_form(e)
            )
}

// Typed from 005673c0
/// `TESObjectREFR::GetScriptPointer` (Xbox PDB), `thiscall(reference)`: the script of its extra
/// data list (`00418800`).
pub fn script_pointer(e: &mut Engine, this: u32) -> u32 {
    let list = extra_list(e, this);
    typed_call!(
        extra_data::FAMILY,
        0x0041_8800,
        extra_data::access::script(e, list)
    )
}

// Typed from 005673e0
/// `TESObjectREFR::GetScriptVariables` (Xbox PDB), `thiscall(reference)`: the script locals of its
/// extra data list (`00418830`).
pub fn script_variables(e: &mut Engine, this: u32) -> u32 {
    let list = extra_list(e, this);
    typed_call!(
        extra_data::FAMILY,
        0x0041_8830,
        extra_data::access::script_locals(e, list)
    )
}

// Typed from 00567400
/// `TESObjectREFR::GetScale` (Xbox PDB), `thiscall(reference)`: `fRefScale` (+0x3c), times the base
/// form's own scale for an NPC or a creature.
pub fn scale(e: &mut Engine, this: u32) -> f32 {
    let mut scale = x87_quiet_bits(e.mem.u32(this.wrapping_add(REF_SCALE)));
    let base = base_form(e, this);
    if base != 0 {
        let own = match form_type(e, base) {
            FORM_TYPE_NPC => Some(f64::from(typed_call!(
                crate::ai::FAMILY,
                0x0094_4300,
                crate::ai::records::get_player_character_f_time_since_last_ammo_regen_tick(
                    e,
                    crate::word_as(base)
                )
            ))),
            FORM_TYPE_CREATURE => Some(x87_load32(
                typed_call!(FAMILY, 0x0056_7470, base_scale(e, base)).to_bits(),
            )),
            _ => None,
        };
        if let Some(own) = own {
            scale = x87_store32(x87_mul(own, x87_m32(scale)));
        }
    }
    f32::from_bits(x87_quiet_bits(scale))
}

// Typed from 00567470
/// `thiscall(form)`: the creature's scale (the float at +0x13c).
pub fn base_scale(e: &mut Engine, this: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(e.mem.u32(this.wrapping_add(CREATURE_SCALE))))
}

// Typed from 00567730
/// `thiscall(controller)`: the character controller's float at +0x550.
pub fn controller_float_550(e: &mut Engine, this: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(
        e.mem.u32(this.wrapping_add(CONTROLLER_FLOAT_550)),
    ))
}

// Typed from 00567750
/// `thiscall(controller)`: the character controller's float at +0x554.
pub fn controller_float_554(e: &mut Engine, this: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(
        e.mem.u32(this.wrapping_add(CONTROLLER_FLOAT_554)),
    ))
}

// Typed from 00567770
/// `thiscall(reference)`: the owner of its extra data list (`00418660`), 0 for none.
pub fn own_owner(e: &mut Engine, this: u32) -> u32 {
    let list = extra_list(e, this);
    typed_call!(
        extra_data::FAMILY,
        0x0041_8660,
        extra_data::access::ownership(e, list)
    )
}

// Typed from 00567790
/// `TESObjectREFR::GetOwner` (Xbox PDB), `thiscall(reference)`: its own owner; an actor's ends
/// there. Else that of the linked reference, then, for a reference that is not furniture with a
/// base form of a type other than 0x1c and 0x15, its encounter zone's (not the default zone) and
/// its parent cell's.
pub fn owner(e: &mut Engine, this: u32) -> u32 {
    let mut owner = typed_call!(FAMILY, 0x0056_7770, own_owner(e, this));
    if is_actor(e, this) {
        return owner;
    }
    if owner == 0 {
        let link = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8e50,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                e,
                crate::word_as(this)
            )
        );
        if link != 0 && link_target(e, link) != 0 {
            let target = link_target(e, link);
            owner = typed_call!(FAMILY, 0x0056_7770, own_owner(e, target));
        }
    }
    if owner != 0
        || typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8680,
            crate::cell_refs::methods::tes_object_refr_is_furniture(e, crate::word_as(this))
        )
        || base_form(e, this) == 0
    {
        return owner;
    }
    let base = base_form(e, this);
    if form_type(e, base) == FORM_TYPE_1C {
        return owner;
    }
    let base = base_form(e, this);
    if form_type(e, base) == FORM_TYPE_15 {
        return owner;
    }
    let zone = typed_call!(FAMILY, 0x0056_7d20, encounter_zone(e, this));
    if own_zone(e, zone) {
        owner = typed_call!(
            ai::FAMILY,
            0x0096_11e0,
            ai::actor_frame::word_at_18(e, Ptr::new(zone))
        );
    }
    if owner == 0 && parent_cell(e, this) != 0 {
        let cell = parent_cell(e, this);
        owner = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6a40,
            crate::cell_refs::components::tes_object_cell_get_owner(e, crate::word_as(cell))
        );
    }
    owner
}

/// `TESActorBaseData::IsInEvilFactionsOnly` (`0047d740`) of an NPC.
#[inline]
fn npc_evil(e: &mut Engine, npc: u32) -> bool {
    typed_call!(
        forms::FAMILY,
        0x0047_d740,
        forms::actor_base_data::in_evil_factions_only(e, npc.wrapping_add(ACTOR_BASE_DATA))
    )
}

// Typed from 005678a0
/// `TESObjectREFR::IsPartofEvilFaction` (Xbox PDB), `thiscall(reference)`: an owner faction's flag
/// (`0047d7c0`) or an owner NPC's factions; without an owner, the factions of its actor base (slot
/// 0x1a4, else the base form) when that is an NPC.
pub fn is_part_of_evil_faction(e: &mut Engine, this: u32) -> bool {
    let owner = typed_call!(FAMILY, 0x0056_7790, owner(e, this));
    if owner != 0 {
        if form_type(e, owner) == FORM_TYPE_FACTION {
            return typed_call!(
                forms::FAMILY,
                0x0047_d7c0,
                forms::actor_base_data::faction_flag_2(e, owner)
            );
        }
        if form_type(e, owner) == FORM_TYPE_NPC {
            return npc_evil(e, owner);
        }
        return false;
    }
    let mut form = e.vcall(this, SLOT_ACTOR_BASE, &args![]).u32();
    if form == 0 {
        form = base_form(e, this);
    }
    form != 0 && form_type(e, form) == FORM_TYPE_NPC && npc_evil(e, form)
}

// Typed from 00567960
/// `TESObjectREFR::GetOwnershipGlobal` (Xbox PDB), `thiscall(reference)`: its global, else the
/// linked reference's, else its parent cell's.
pub fn ownership_global(e: &mut Engine, this: u32) -> u32 {
    let list = extra_list(e, this);
    let mut global = typed_call!(
        extra_data::FAMILY,
        0x0041_8690,
        extra_data::access::global(e, list)
    );
    if global == 0 {
        let link = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8e50,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                e,
                crate::word_as(this)
            )
        );
        if link != 0 && link_target(e, link) != 0 {
            let target = link_target(e, link);
            let list = extra_list(e, target);
            global = typed_call!(
                extra_data::FAMILY,
                0x0041_8690,
                extra_data::access::global(e, list)
            );
        }
    }
    if global == 0 && parent_cell(e, this) != 0 {
        let cell = parent_cell(e, this);
        global = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6aa0,
            crate::cell_refs::methods::tes_object_cell_get_ownership_global(
                e,
                crate::word_as(cell)
            )
        );
    }
    global
}

// Typed from 005679f0
/// `TESObjectREFR::GetOwnershipRank` (Xbox PDB), `thiscall(reference)`: its rank, else the linked
/// reference's, else its encounter zone's (not the default zone), else its parent cell's; 0 for
/// none (-1).
pub fn ownership_rank(e: &mut Engine, this: u32) -> i32 {
    let list = extra_list(e, this);
    let mut rank = typed_call!(
        extra_data::FAMILY,
        0x0041_86c0,
        extra_data::access::rank(e, list)
    );
    if rank == NO_RANK {
        let link = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8e50,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                e,
                crate::word_as(this)
            )
        );
        if link != 0 && link_target(e, link) != 0 {
            let target = link_target(e, link);
            let list = extra_list(e, target);
            rank = typed_call!(
                extra_data::FAMILY,
                0x0041_86c0,
                extra_data::access::rank(e, list)
            );
        }
    }
    if rank == NO_RANK {
        let zone = typed_call!(FAMILY, 0x0056_7d20, encounter_zone(e, this));
        if own_zone(e, zone) {
            rank = typed_call!(FAMILY, 0x0056_7ab0, zone_rank(e, zone));
        }
        if rank == NO_RANK && parent_cell(e, this) != 0 {
            let cell = parent_cell(e, this);
            rank = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6ac0,
                crate::cell_refs::methods::tes_object_cell_get_ownership_rank(
                    e,
                    crate::word_as(cell)
                )
            );
        }
    }
    if rank == NO_RANK {
        rank = 0;
    }
    rank
}

// Typed from 00567ab0
/// `thiscall(zone)`: the encounter zone's rank (the signed byte at +0x1c).
pub fn zone_rank(e: &mut Engine, this: u32) -> i32 {
    i32::from(e.mem.u8(this.wrapping_add(ZONE_RANK)) as i8)
}

/// The linked reference of the ownership setters: `for_link` on its extra data list, then it is
/// marked changed (0x40). The link's word is asked once per use, as the exe does.
fn on_linked(e: &mut Engine, this: u32, for_link: impl FnOnce(&mut Engine, u32)) {
    let link = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
            e,
            crate::word_as(this)
        )
    );
    if link != 0 && link_target(e, link) != 0 {
        for_link(e, link);
        let target = link_target(e, link);
        e.vcall(target, SLOT_SET_CHANGED, &args![CHANGED_OWNERSHIP]);
    }
}

/// The extra data list of the link's reference.
#[inline]
fn linked_list(e: &mut Engine, link: u32) -> u32 {
    let target = link_target(e, link);
    extra_list(e, target)
}

fn put_owner(e: &mut Engine, list: u32, owner: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_9700,
        extra_data::access::set_ownership(e, list, owner)
    );
}

fn put_global(e: &mut Engine, list: u32, global: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_97d0,
        extra_data::access::set_global(e, list, global)
    );
}

fn put_rank(e: &mut Engine, list: u32, rank: i32) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_98a0,
        extra_data::access::set_rank(e, list, rank)
    );
}

// Typed from 00567ad0
/// `thiscall(reference, owner)`, `ret 4`: the owner set (`00419700`), the reference marked changed
/// (0x40); the linked reference's owner cleared.
pub fn set_owner(e: &mut Engine, this: u32, owner: u32) {
    let list = extra_list(e, this);
    put_owner(e, list, owner);
    e.vcall(this, SLOT_SET_CHANGED, &args![CHANGED_OWNERSHIP]);
    on_linked(e, this, |e, link| {
        let list = linked_list(e, link);
        put_owner(e, list, 0);
    });
}

// Typed from 00567b50
/// `TESObjectREFR::SetGlobal` (Xbox PDB), `thiscall(reference, global)`, `ret 4`: as [`set_owner`]
/// for the global (`004197d0`).
pub fn set_global(e: &mut Engine, this: u32, global: u32) {
    let list = extra_list(e, this);
    put_global(e, list, global);
    e.vcall(this, SLOT_SET_CHANGED, &args![CHANGED_OWNERSHIP]);
    on_linked(e, this, |e, link| {
        let list = linked_list(e, link);
        put_global(e, list, 0);
    });
}

// Typed from 00567bd0
/// `thiscall(reference, rank)`, `ret 4`: as [`set_owner`] for the rank (`004198a0`), the linked
/// reference's set to none (-1).
pub fn set_rank(e: &mut Engine, this: u32, rank: i32) {
    let list = extra_list(e, this);
    put_rank(e, list, rank);
    e.vcall(this, SLOT_SET_CHANGED, &args![CHANGED_OWNERSHIP]);
    on_linked(e, this, |e, link| {
        let list = linked_list(e, link);
        put_rank(e, list, NO_RANK);
    });
}

// Typed from 00567c50
/// `thiscall(reference)`: owner, global and rank cleared on the reference, which is marked changed
/// (0x40), then on the linked reference.
pub fn clear_ownership(e: &mut Engine, this: u32) {
    let list = extra_list(e, this);
    put_owner(e, list, 0);
    let list = extra_list(e, this);
    put_global(e, list, 0);
    let list = extra_list(e, this);
    put_rank(e, list, NO_RANK);
    e.vcall(this, SLOT_SET_CHANGED, &args![CHANGED_OWNERSHIP]);
    on_linked(e, this, |e, link| {
        let list = linked_list(e, link);
        put_owner(e, list, 0);
        let list = linked_list(e, link);
        put_global(e, list, 0);
        let list = linked_list(e, link);
        put_rank(e, list, NO_RANK);
    });
}

// Typed from 00567d20
/// `TESObjectREFR::GetEncounterZone` (Xbox PDB), `thiscall(reference)`: its extra data list's zone
/// (`00421c30`), else its parent cell's (`00546c20`), else its world space's (`00458400`).
pub fn encounter_zone(e: &mut Engine, this: u32) -> u32 {
    let list = extra_list(e, this);
    let mut zone = typed_call!(
        extra_data::FAMILY,
        0x0042_1c30,
        extra_data::followers::encounter_zone(e, list)
    );
    if zone != 0 {
        return zone;
    }
    if parent_cell(e, this) != 0 {
        let cell = parent_cell(e, this);
        zone = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6c20,
            crate::cell_refs::components::tesobjectcell_query_cell_extra_data_list(
                e,
                crate::word_as(cell)
            )
        );
    }
    if zone == 0
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(this)
            )
        ) != 0
    {
        let world = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(this)
            )
        );
        zone = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8400,
            crate::cell_refs::tes_p2::fn_00458400(e, crate::word_as(world))
        );
    }
    zone
}

// Typed from 00567d90
/// `thiscall(reference)`: its parent cell's zone (`pParentCell`, +0x40), else, with no cell, its
/// world space's, else 0.
pub fn cell_encounter_zone(e: &mut Engine, this: u32) -> u32 {
    if e.mem.u32(this.wrapping_add(PARENT_CELL)) != 0 {
        let cell = e.mem.u32(this.wrapping_add(PARENT_CELL));
        return typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6c20,
            crate::cell_refs::components::tesobjectcell_query_cell_extra_data_list(
                e,
                crate::word_as(cell)
            )
        );
    }
    match engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(this)
        )
    ) {
        0 => 0,
        world => typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8400,
            crate::cell_refs::tes_p2::fn_00458400(e, crate::word_as(world))
        ),
    }
}

// Typed from 00567dd0
/// `TESObjectREFR::SetEncounterZone` (Xbox PDB), `thiscall(reference, zone)`, `ret 4`: the zone set
/// (`00421c60`), the reference marked changed (0x20000000).
pub fn set_encounter_zone(e: &mut Engine, this: u32, zone: u32) {
    let list = extra_list(e, this);
    typed_call!(
        extra_data::FAMILY,
        0x0042_1c60,
        extra_data::followers::set_encounter_zone(e, list, zone)
    );
    e.vcall(this, SLOT_SET_CHANGED, &args![CHANGED_ZONE]);
}

/// A setting's integer (`0043d4d0` answers its address).
#[inline]
fn setting(e: &mut Engine, setting: u32) -> i32 {
    let at = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(setting))
    );
    e.mem.i32(at)
}

// Typed from 00567e10
/// `TESObjectREFR::GetCalcLevel` (Xbox PDB), `thiscall(reference, vary)`, `ret 4`: its encounter
/// zone's level (not the default zone's), else the player's (`0087f9f0`, a word); with `vary` the
/// counter at `011ca420` is stepped (past its limit setting, it restarts at minus the restart
/// setting) and added. At least 1.
pub fn calc_level(e: &mut Engine, this: u32, vary: u8) -> u32 {
    let zone = typed_call!(FAMILY, 0x0056_7d20, encounter_zone(e, this));
    let mut level = if own_zone(e, zone) {
        u32::from(typed_call!(FAMILY, 0x0056_7ec0, zone_level(e, zone)))
    } else {
        let player = e.mem.u32(PLAYER_POINTER);
        typed_call!(
            crate::ai::FAMILY,
            0x0087_f9f0,
            crate::ai::actor_core_values::base_calculated_level(e, crate::word_as(player))
        ) & 0xffff
    };
    if vary != 0 {
        let counter = e.mem.i32(CALC_LEVEL_COUNTER).wrapping_add(1);
        e.mem.set_i32(CALC_LEVEL_COUNTER, counter);
        let limit = setting(e, SETTING_COUNTER_LIMIT);
        if e.mem.i32(CALC_LEVEL_COUNTER) > limit {
            let restart = setting(e, SETTING_COUNTER_RESTART);
            e.mem.set_i32(CALC_LEVEL_COUNTER, restart.wrapping_mul(-1));
        }
        level = level.wrapping_add(e.mem.u32(CALC_LEVEL_COUNTER));
    }
    level.max(1)
}

// Typed from 00567ec0
/// `thiscall(zone)`: the encounter zone's level (the word at +0x2c), else its fallback
/// (`00526190`, a word).
pub fn zone_level(e: &mut Engine, this: u32) -> u16 {
    match e.mem.u16(this.wrapping_add(ZONE_LEVEL)) {
        0 => typed_call!(
            crate::forms::FAMILY,
            0x0052_6190,
            crate::forms::bgs_encounter_zone::zone_level(e, crate::word_as(this))
        ),
        level => level,
    }
}

// Typed from 00567f00
/// `thiscall(reference)`: the first controller (`0043b230`) of its actor cause extra
/// (`0042e910`), 0 without one.
pub fn actor_cause_controller(e: &mut Engine, this: u32) -> u32 {
    let list = extra_list(e, this);
    let extra = typed_call!(
        extra_data::FAMILY,
        0x0042_e910,
        extra_data::more_setters::actor_cause(e, list)
    );
    if extra == 0 {
        return 0;
    }
    typed_call!(
        dispatch::FAMILY,
        0x0043_b230,
        dispatch::scene::first_controller(e, Ptr::new(extra))
    )
    .addr()
}

// Typed from 00567f40
/// `thiscall(reference, cause)`, `ret 4`: the actor cause extra set (`0042e930`), the reference
/// marked changed (0x80000000).
pub fn set_actor_cause(e: &mut Engine, this: u32, cause: u32) {
    let list = extra_list(e, this);
    typed_call!(
        extra_data::FAMILY,
        0x0042_e930,
        extra_data::more_setters::set_actor_cause(e, list, cause)
    );
    e.vcall(this, SLOT_SET_CHANGED, &args![CHANGED_ACTOR_CAUSE]);
}
