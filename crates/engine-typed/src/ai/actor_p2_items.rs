//! The `Actor` source unit's part 2 (batch ai-004), the actor's items: the weapon's condition and
//! the damage its equipment takes, the inventory queries through the container changes and the
//! small vector and flag helpers beside them.
//!
//! - The weapon condition effects (`Actor::UpdateWeaponConditionEffects`, `00891190`) with the
//!   node key they look up (`00891350`), and `Actor::DamageEquipment` (`00891360`): the entry
//!   point's damage, the item's new health, the messages to the player, and for a weapon that is
//!   gone its removal (the VATS playback's end or the unequip) or its drop (the explosive's
//!   projectile or the placed item), with the weapon's flag 8 at +0x100 (`00891b70`).
//! - The container changes' queries: `Actor::GetArmorBeingWorn` (`00891b90`), the item's weight
//!   (`00891be0`), the item query behind JIP's LockEquipment seam (`00891c80`), the base form
//!   query (`00891ce0`) and `Actor::GetBestFoodItem` (`00891d30`).
//! - The trap record's helpers: the first lane's product (`00891060`), the spread product's
//!   subtraction (`008910c0`) and bit 0 of the flag word at +0x10 (`00891130`, `00891150`).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the extra data's container
//! changes and base form, the dispatch family's vector copy, controllers and 3D, the AI queries'
//! object type and parent cell, the settings and the audio, the world translate, the dropped item
//! and the C runtime's `_ftol2`). Every slot is called through the slot, and every other callee
//! by address, as the exe calls it; the weapon's ammo (`00525a90`) and the message (`007052f0`)
//! stay calls by address, as mods replace them.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! The vector helpers are the exe's SSE (`MULSS`, `MULPS`, `SUBPS`): plain `f32` at any precision.
//! The item's remaining health is the exe's x87 difference at the running thread's precision
//! (`engine_core::x87`) stored as a float; a moved float is loaded as `FLD` loads it (a signalling
//! NaN quieted) and compared as the exe's `FCOMP` and flag tests compare it.

use super::actor_frame::process_of;
use super::actor_steps::base_form;
use super::{
    actor_p2_equip, actor_p3, actor_p6, actor_p7, actor_update, middle_low_process, movement,
    word_as, FAMILY,
};
use crate::{ai_queries, cell_refs, dispatch, draw, extra_data, game_update};
use engine_core::extend::Hook;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The exe's 0.0 and 1.0 as doubles, and the percentage (25.0, a double) below which the player is
/// told the item is damaged.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const PERCENTAGE_LIMIT: u32 = 0x0104_f2f0;
/// The node key `00891350` answers.
const NODE_KEY: u32 = 0x011c_61ec;
/// The VATS object (its state word at +8).
const VATS: u32 = 0x011f_2250;
/// The identity matrix (nine floats) a drop without a source takes.
const IDENTITY_MATRIX: u32 = 0x011a_9448;
/// The node name `Backpack`.
const BACKPACK_NAME: u32 = 0x0101_f5cc;
/// The damage messages: their text, their duration (a float), and the settings of the weapon and
/// armor below 25 percent and of the player's weapon destroyed.
const DAMAGE_MESSAGE_TEXT: u32 = 0x0108_49c0;
const DAMAGE_MESSAGE_DURATION: u32 = 0x0101_e570;
const WEAPON_DAMAGED_MESSAGE: u32 = 0x011d_45c4;
const ARMOR_DAMAGED_MESSAGE: u32 = 0x011d_3234;
const WEAPON_DESTROYED_MESSAGE: u32 = 0x011d_291c;
/// The debug line's format (`"%.20s's %s takes %.2f points of damage (%.2f/%.2f)!"`).
const DAMAGE_LINE_FORMAT: u32 = 0x0108_49cc;
/// The entry point `DamageEquipment` hands the damage to.
const ENTRY_POINT_EQUIPMENT_DAMAGE: u32 = 0x44;
/// The form types of a weapon and an armor, and the acquired object's types that take no damage.
const FORM_TYPE_WEAPON: u32 = 0x28;
const FORM_TYPE_ARMOR: u32 = 0x18;
const OBJECT_TYPE_NO_DAMAGE_A: i32 = 8;
const OBJECT_TYPE_NO_DAMAGE_B: i32 = 0x10;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const WEAPON_AMMO_FOR_ACTOR: u32 = 0x0052_5a90;
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
const PRINT_LINE: u32 = 0x0070_3c00;
const ARMOR_LOCATION_NAME: u32 = 0x0040_8da0;
const REFERENCE_FULL_NAME: u32 = 0x0055_d520;
const LAUNCH_PROJECTILE: u32 = 0x009a_c9c0;
const TRIGGER_FOLLOWER_BARK: u32 = 0x008d_5cb0;

/// The actor's slots: its 3D (0x1d0), the weight source test (0x21c), the player test (0x360), the
/// step after an equipment change (0x3c4), the biped (0x1e8), the position (0x1f4), the item's
/// use (0x17c), the dropped item's placing (0x3cc), the combat controller (0x428) and the
/// animation (0x1e4).
const SLOT_3D: u32 = 0x1d0;
const SLOT_WEIGHT_SOURCE: u32 = 0x21c;
const SLOT_IS_PLAYER: u32 = 0x360;
const SLOT_AFTER_EQUIP_CHANGE: u32 = 0x3c4;
const SLOT_BIPED: u32 = 0x1e8;
const SLOT_POSITION: u32 = 0x1f4;
const SLOT_USE_ITEM: u32 = 0x17c;
const SLOT_PLACE_DROPPED_ITEM: u32 = 0x3cc;
const SLOT_COMBAT_CONTROLLER: u32 = 0x428;
const SLOT_ANIMATION: u32 = 0x1e4;
/// The process's slots: the weapon condition (0x368), the last one applied (0x788) and its setter
/// (0x78c), the damage stage object (0x6b8), the acquired object (0x27c), the drop sources of a
/// weapon (0x190) and an armor (0x198), and 0x450.
const PROCESS_SLOT_WEAPON_CONDITION: u32 = 0x368;
const PROCESS_SLOT_LAST_CONDITION: u32 = 0x788;
const PROCESS_SLOT_SET_LAST_CONDITION: u32 = 0x78c;
const PROCESS_SLOT_DAMAGE_STAGE_OBJECT: u32 = 0x6b8;
const PROCESS_SLOT_ACQUIRED: u32 = 0x27c;
const PROCESS_SLOT_DROP_SOURCE_WEAPON: u32 = 0x190;
const PROCESS_SLOT_DROP_SOURCE_ARMOR: u32 = 0x198;
const PROCESS_SLOT_450: u32 = 0x450;
/// The form's slot 0x94.
const FORM_SLOT_94: u32 = 0x94;

/// A double constant of the exe (a memory operand of an x87 instruction).
fn double_at(e: &Engine, at: u32) -> f64 {
    f64::from_bits(e.mem.u64(at))
}

/// An entry's form (`0044ddc0`).
fn form_of(e: &mut Engine, entry: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry))
}

/// The actor's container changes: its extra data list (`005d43c0`) and the list's changes
/// (`00418520`).
fn container_changes(e: &mut Engine, actor: u32) -> u32 {
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    typed_call!(
        extra_data::FAMILY,
        0x0041_8520,
        extra_data::access::container_changes(e, list)
    )
}

/// The worn entry's extra data: the entry's first word (`00559450`) through `006815c0`, loaded.
fn worn_entry_word(e: &mut Engine, entry: u32) -> u32 {
    let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
    let pointer = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first));
    e.mem.u32(pointer)
}

/// The actor's slot 0x360 (`AL`).
fn is_player_slot(e: &mut Engine, actor: u32) -> bool {
    e.vcall(actor, SLOT_IS_PLAYER, &[]).bool()
}

/// The weapon's ammo for the actor (`00525a90`).
fn ammo_of(e: &mut Engine, weapon: u32, actor: u32) -> u32 {
    e.call(WEAPON_AMMO_FOR_ACTOR, &args![weapon, actor]).u32()
}

/// Whether the weapon's form flag (`004c0bf0`) is set and its ammo for the actor (asked again) has
/// its flag (`004fd360`): an explosive weapon.
fn explosive(e: &mut Engine, weapon: u32, actor: u32) -> bool {
    typed_call!(
        crate::forms::FAMILY,
        0x004c_0bf0,
        crate::forms::operations::inventorychanges_test_in_order(e, crate::word_as(weapon))
    ) && ammo_of(e, weapon, actor) != 0
        && {
            let ammo = ammo_of(e, weapon, actor);
            typed_call!(
                crate::dispatch::FAMILY,
                0x004f_d360,
                crate::dispatch::forward::forward_4(e, crate::word_as(ammo))
            )
        }
}

// ---- The trap record's helpers -----------------------------------------------------------------

// Typed from 00891060
/// `cdecl(out, a, b)`: `out = (a.x * b.x, a.y, a.z, a.w)` (`MULSS` on the first lane of `a`), copied
/// through `004a3c90`; answers `out`.
pub fn first_lane_product(e: &mut Engine, out: Ptr, a: Ptr, b: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, b));
    let b_first = e.mem.f32(b.addr());
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, a));
    e.with_stack(0x20, |e, scratch| {
        let result = scratch.addr();
        let product = e.mem.f32(a.addr()) * b_first;
        e.mem.set_f32(result, product);
        for word in 1..4 {
            let value = e.mem.u32(a.addr() + 4 * word);
            e.mem.set_u32(result + 4 * word, value);
        }
        typed_call!(
            dispatch::FAMILY,
            0x004a_3c90,
            dispatch::math::copy_16(e, out, scratch)
        );
    });
    out
}

// Typed from 008910c0
/// `this -= splat(x.first) * y` lane by lane (`MULPS`, `SUBPS`), the first lane of `x` spread by
/// `00561240` (`thiscall(this, x, y)`, `RET 8`).
pub fn subtract_spread_product(e: &mut Engine, this: Ptr, x: Ptr, y: Ptr) {
    e.with_stack(0x20, |e, scratch| {
        let spread = scratch.addr();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_1240,
            crate::cell_refs::reference_lifecycle::splat_first_lane(
                e,
                crate::word_as(x),
                crate::word_as(spread)
            )
        );
        for lane in 0..4 {
            let factor = e.mem.f32(spread + 4 * lane);
            let multiplier = e.mem.f32(y.addr() + 4 * lane);
            let current = e.mem.f32(this.addr() + 4 * lane);
            e.mem
                .set_f32(this.addr() + 4 * lane, current - factor * multiplier);
        }
    });
}

// Typed from 00891130
/// Bit 0 of the flag word at +0x10 set (`flag` not 0) or cleared (`00620760`; `RET 4`).
pub fn set_flag_1(e: &mut Engine, this: Ptr, flag: u8) {
    let link = Ptr::new(this.addr() + 0x10);
    engine_core::typed_call!(crate::havok::FAMILY,0x0062_0760,crate::havok::zone_target::update_link_flags(e, link, 1u32, crate::word_as(flag)); words link, 1u32, flag);
}

// Typed from 00891150
/// Whether bit 0 of the flag word at +0x10 is set (`008c1be0`).
pub fn flag_1(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x008c_1be0,
        actor_p7::masked_word(e, word_as(this.addr() + 0x10), 1u32)
    ) != 0
}

// ---- The weapon's condition and the equipment's damage -----------------------------------------

// Typed from 00891350
/// The node key the weapon condition effects look up: the word at `011c61ec`.
pub fn node_key(e: &mut Engine) -> u32 {
    e.mem.u32(NODE_KEY)
}

// Typed from 00891b70
/// Whether bit 3 of the byte at +0x100 is set (a weapon's flag 8; `AL`).
pub fn flag_8_at_100(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr() + 0x100) & 8 != 0
}

// Typed from 00891190
/// `Actor::UpdateWeaponConditionEffects` (Xbox PDB; `RET 4`): with a process and a current weapon,
/// the process's weapon condition (slot 0x368); unless `force`, nothing more when the last one
/// applied (slot 0x788) is the same. Otherwise it is stored (slot 0x78c) and the damage stage
/// nodes of the process's object (slot 0x6b8), of the actor's 3D (the player's third-person one)
/// and, for the player, of the first-person one follow it.
pub fn update_weapon_condition_effects(e: &mut Engine, this: Ptr, force: u8) {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return;
    }
    if typed_call!(FAMILY, 0x008a_1710, actor_update::current_weapon(e, this)) == 0 {
        return;
    }
    let condition = e
        .vcall(
            process_of(e, actor),
            PROCESS_SLOT_WEAPON_CONDITION,
            &args![actor],
        )
        .u32();
    if force == 0
        && e.vcall(process_of(e, actor), PROCESS_SLOT_LAST_CONDITION, &[])
            .u32()
            == condition
    {
        return;
    }
    e.vcall(
        process_of(e, actor),
        PROCESS_SLOT_SET_LAST_CONDITION,
        &args![condition],
    );
    let stage_object = e
        .vcall(process_of(e, actor), PROCESS_SLOT_DAMAGE_STAGE_OBJECT, &[])
        .u32();
    if stage_object != 0 {
        let destructible = typed_call!(
            dispatch::FAMILY,
            0x0043_b230,
            dispatch::scene::first_controller(e, Ptr::new(stage_object))
        );
        {
            let arg0 = destructible;
            let arg1 = condition;
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_6ec0, crate::forms::impact_records::bgs_destructible_object_form_update_damage_stage_nodes(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
        };
    }
    let player = e.mem.u32(PLAYER);
    let root = if actor == player {
        typed_call!(
            FAMILY,
            0x0095_0bb0,
            actor_update::player_3d(e, Ptr::new(player), 0)
        )
    } else {
        e.vcall(actor, SLOT_3D, &[]).u32()
    };
    update_condition_nodes(e, root, condition);
    if actor == e.mem.u32(PLAYER) {
        let player = e.mem.u32(PLAYER);
        let root = typed_call!(
            FAMILY,
            0x0095_0bb0,
            actor_update::player_3d(e, Ptr::new(player), 1)
        );
        update_condition_nodes(e, root, condition);
    }
}

/// The node [`node_key`] names and the node `Backpack` under `root`: the damage stage nodes of the
/// first updated for each found (the exe passes the first node for both).
fn update_condition_nodes(e: &mut Engine, root: u32, condition: u32) {
    let key = typed_call!(FAMILY, 0x0089_1350, node_key(e));
    let node = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_de00,
        crate::dispatch::forward::ni_fixed_string_forward_get_object_by_name(
            e,
            crate::word_as(root),
            crate::word_as(key)
        )
    )
    .addr();
    if node != 0 {
        {
            let arg0 = node;
            let arg1 = condition;
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_6ec0, crate::forms::impact_records::bgs_destructible_object_form_update_damage_stage_nodes(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
        };
    }
    let backpack = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(root),
            crate::word_as(BACKPACK_NAME)
        )
    )
    .addr();
    if backpack != 0 {
        {
            let arg0 = node;
            let arg1 = condition;
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_6ec0, crate::forms::impact_records::bgs_destructible_object_form_update_damage_stage_nodes(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
        };
    }
}

/// A damage message: the setting's text (`00403df0`) shown (`007052f0`) with (2, 0, text,
/// duration, 0), the duration loaded as `FLD` loads it.
fn show_damage_message(e: &mut Engine, setting: u32) {
    let duration = x87_quiet_bits(e.mem.u32(DAMAGE_MESSAGE_DURATION));
    let message = typed_call!(
        game_update::FAMILY,
        0x0040_3df0,
        game_update::readers::setting_string(e, setting)
    );
    e.call(
        SHOW_MESSAGE,
        &args![message, 2u32, 0u32, DAMAGE_MESSAGE_TEXT, duration, 0u32],
    );
}

/// The form of `entry` when the form's type (`00401170`) is `kind`, else 0 (the form asked up to
/// three times, as the exe asks it).
fn entry_form_of_type(e: &mut Engine, entry: u32, kind: u32) -> u32 {
    if form_of(e, entry) == 0 {
        return 0;
    }
    let form = form_of(e, entry);
    let form_type = typed_call!(
        dispatch::FAMILY,
        0x0040_1170,
        dispatch::form_words::byte_at_4(e, Ptr::new(form))
    );
    if u32::from(form_type) != kind {
        return 0;
    }
    form_of(e, entry)
}

// Typed from 00891360
/// `Actor::DamageEquipment` (Xbox PDB; `RET 0xc`, the third stack word unread): `amount` of damage
/// (through the entry point 0x44) to the item change `entry` of an equipped weapon or armor. 0 when
/// nothing is damaged (no entry, no damage, an acquired object of type 8 or 0x10, a weapon whose
/// ammo or flag forbids it) or the item survives; 1 when the item is gone: an armor is left as it
/// is, a weapon removed ([`remove_destroyed_weapon`]) or dropped ([`drop_destroyed_weapon`]).
pub fn damage_equipment(e: &mut Engine, this: Ptr, entry: Ptr, amount: f32, _unused: u32) -> u8 {
    let actor = this.addr();
    if entry.is_null() || x87_load32(amount.to_bits()) <= double_at(e, ZERO_DOUBLE) {
        return 0;
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    let acquired = if process != 0 {
        e.vcall(process, PROCESS_SLOT_ACQUIRED, &[]).u32()
    } else {
        0
    };
    if acquired != 0 {
        let object_type = |e: &mut Engine| {
            typed_call!(
                ai_queries::FAMILY,
                0x0041_ca90,
                ai_queries::queries::package_type(e, acquired)
            )
        };
        if object_type(e) == OBJECT_TYPE_NO_DAMAGE_A || object_type(e) == OBJECT_TYPE_NO_DAMAGE_B {
            return 0;
        }
    }
    let weapon = entry_form_of_type(e, entry.addr(), FORM_TYPE_WEAPON);
    if weapon != 0 && is_player_slot(e, actor) && explosive(e, weapon, actor) {
        return 0;
    }
    if weapon != 0
        && !typed_call!(
            crate::forms::FAMILY,
            0x0047_bcf0,
            crate::forms::fields::test_bit_7_at_100(e, crate::word_as(weapon))
        )
    {
        return 0;
    }
    let mut damage = e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), amount.to_bits());
        e.call(
            HANDLE_ENTRY_POINT,
            &args![ENTRY_POINT_EQUIPMENT_DAMAGE, this, local],
        );
        x87_quiet_bits(e.mem.u32(local.addr()))
    });
    if weapon != 0 && !is_player_slot(e, actor) && explosive(e, weapon, actor) {
        damage = x87_store32(f64::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_cdb0,
            crate::forms::component_queries::item_change_get_item_health(
                e,
                crate::word_as(entry),
                crate::word_as(0u32)
            )
        )));
    }
    let armor = entry_form_of_type(e, entry.addr(), FORM_TYPE_ARMOR);
    let health = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(entry),
            crate::word_as(0u32)
        )
    ));
    let mut remaining = x87_store32(x87_sub(health, x87_m32(damage)));
    if x87_load32(remaining) < double_at(e, ONE_DOUBLE) {
        remaining = 0;
    }
    if (typed_call!(
        crate::scripts::FAMILY,
        0x005b_6f70,
        crate::scripts::fields::tesscriptfunctions_read_verbose_messages(e)
    ) != 0)
        && armor != 0
    {
        let health = f64::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_cdb0,
            crate::forms::component_queries::item_change_get_item_health(
                e,
                crate::word_as(entry),
                crate::word_as(0u32)
            )
        ));
        let location = e
            .call(ARMOR_LOCATION_NAME, &args![armor.wrapping_add(0x30)])
            .u32();
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(this))
        );
        e.call(
            PRINT_LINE,
            &args![
                DAMAGE_LINE_FORMAT,
                name,
                location,
                x87_load32(damage),
                x87_load32(remaining),
                health
            ],
        );
    }
    e.vcall(actor, SLOT_IS_PLAYER, &[]);
    let percentage = x87_store32(f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_cdb0,
        crate::forms::component_queries::item_change_get_item_health(
            e,
            crate::word_as(entry),
            crate::word_as(1u32)
        )
    )));
    let keeps_health = weapon != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x004c_0bf0,
            crate::forms::operations::inventorychanges_test_in_order(e, crate::word_as(weapon))
        );
    if !keeps_health {
        let extra = worn_entry_word(e, entry.addr());
        let changes = container_changes(e, actor);
        engine_core::typed_call!(crate::forms::FAMILY, 0x004b_d030, crate::forms::inventory_stacks::item_change_set_item_health(e, crate::word_as(entry), crate::word_as(remaining), crate::word_as(changes), crate::word_as(extra), true); words entry, remaining, changes, extra, 1u32);
        let limit = double_at(e, PERCENTAGE_LIMIT);
        if x87_load32(percentage) >= limit
            && f64::from(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_cdb0,
                crate::forms::component_queries::item_change_get_item_health(
                    e,
                    crate::word_as(entry),
                    crate::word_as(1u32)
                )
            )) < limit
        {
            if weapon != 0 && is_player_slot(e, actor) {
                show_damage_message(e, WEAPON_DAMAGED_MESSAGE);
            } else if armor != 0 && is_player_slot(e, actor) {
                show_damage_message(e, ARMOR_DAMAGED_MESSAGE);
            }
        }
        if armor != 0 {
            e.vcall(actor, SLOT_AFTER_EQUIP_CHANGE, &[]);
        }
        if weapon != 0 {
            typed_call!(FAMILY, 0x008b_be00, actor_p6::reset_float_188(e, this));
        }
        typed_call!(
            FAMILY,
            0x0089_1190,
            update_weapon_condition_effects(e, this, 0)
        );
        if x87_load32(remaining) > double_at(e, ZERO_DOUBLE) {
            return 0;
        }
    }
    if weapon == 0 {
        return 1;
    }
    let removed = is_player_slot(e, actor)
        || typed_call!(FAMILY, 0x0089_1b70, flag_8_at_100(e, Ptr::new(weapon)))
        || {
            let form = form_of(e, entry.addr());
            e.vcall(form, FORM_SLOT_94, &[]).bool()
        }
        || typed_call!(
            crate::forms::FAMILY,
            0x0046_e8c0,
            crate::forms::fields::tesdatahandler_test_bit_5_at_100(e, crate::word_as(weapon))
        );
    if removed {
        remove_destroyed_weapon(e, this, entry, weapon);
    } else {
        drop_destroyed_weapon(e, this, entry, weapon, armor);
    }
    1
}

/// The end of `DamageEquipment` for a weapon that vanishes: the player is told (the first-person
/// model's moving sounds stopped first), the actor's moving sounds stop, and the VATS playback ends
/// (the player's weapon, with VATS in state 4) or the weapon is unequipped (`0088d7d0`).
fn remove_destroyed_weapon(e: &mut Engine, this: Ptr, entry: Ptr, weapon: u32) {
    let actor = this.addr();
    let player = e.mem.u32(PLAYER);
    if actor == player {
        let root = typed_call!(
            FAMILY,
            0x0095_0bb0,
            actor_update::player_3d(e, Ptr::new(player), 1)
        );
        let audio = typed_call!(
            game_update::FAMILY,
            0x0045_3a70,
            game_update::readers::audio(e)
        );
        typed_call!(
            crate::audio::FAMILY,
            0x00ad_8570,
            crate::audio::bsaudio::bs_audio_stop_moving_sounds(
                e,
                crate::word_as(audio),
                crate::word_as(root),
                crate::word_as(0u32),
                0u32
            )
        );
        show_damage_message(e, WEAPON_DESTROYED_MESSAGE);
    }
    let root = typed_call!(
        dispatch::FAMILY,
        0x0043_fcd0,
        dispatch::scene::reference_3d(e, this)
    );
    let audio = typed_call!(
        game_update::FAMILY,
        0x0045_3a70,
        game_update::readers::audio(e)
    );
    typed_call!(
        crate::audio::FAMILY,
        0x00ad_8570,
        crate::audio::bsaudio::bs_audio_stop_moving_sounds(
            e,
            crate::word_as(audio),
            crate::word_as(root),
            crate::word_as(0u32),
            0u32
        )
    );
    if is_player_slot(e, actor)
        && weapon != 0
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS)) == 4
    {
        let extra = worn_entry_word(e, entry.addr());
        let form = form_of(e, entry.addr());
        typed_call!(
            FAMILY,
            0x009c_8a90,
            super::operations::vats_quit_vats_playback_ov2(
                e,
                crate::word_as(VATS),
                crate::word_as(form),
                crate::word_as(extra)
            )
        );
        return;
    }
    let extra = worn_entry_word(e, entry.addr());
    let form = form_of(e, entry.addr());
    typed_call!(
        FAMILY,
        0x0088_d7d0,
        actor_p2_equip::un_equip_object(
            e,
            this,
            Ptr::new(form),
            1i32,
            Ptr::new(extra),
            0u8,
            1u8,
            1u8
        )
    );
}

/// The end of `DamageEquipment` for a weapon that stays in the world: the position and matrix of
/// the process's drop source (the actor's own position and the identity without one); an explosive
/// weapon is used up and its ammo's projectile launched, a drawn one placed as a dropped item (the
/// combat controller and the follower barks told); a drawn weapon is then put away.
fn drop_destroyed_weapon(e: &mut Engine, this: Ptr, entry: Ptr, weapon: u32, armor: u32) {
    let actor = this.addr();
    e.with_stack(0x70, |e, frame| {
        let euler = frame.addr();
        let matrix = euler + 0x0c;
        let position = euler + 0x30;
        let biped = e.vcall(actor, SLOT_BIPED, &[]).u32();
        let slot = if armor != 0 {
            PROCESS_SLOT_DROP_SOURCE_ARMOR
        } else {
            PROCESS_SLOT_DROP_SOURCE_WEAPON
        };
        let source = e.vcall(process_of(e, actor), slot, &args![biped]).u32();
        let source_position = if source != 0 {
            typed_call!(
                draw::FAMILY,
                0x0045_bb80,
                draw::packet::world_translate(e, source)
            )
        } else {
            e.vcall(actor, SLOT_POSITION, &[]).u32()
        };
        for word in 0..3 {
            let value = e.mem.u32(source_position + 4 * word);
            e.mem.set_u32(position + 4 * word, value);
        }
        let source_matrix = if source != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0046_1130,
                crate::forms::unplaced_members::member_68(e, crate::word_as(source))
            )
        } else {
            IDENTITY_MATRIX
        };
        for word in 0..9 {
            let value = e.mem.u32(source_matrix + 4 * word);
            e.mem.set_u32(matrix + 4 * word, value);
        }
        if explosive(e, weapon, actor) {
            let extra = worn_entry_word(e, entry.addr());
            let form = form_of(e, entry.addr());
            e.vcall(
                actor,
                SLOT_USE_ITEM,
                &args![form, extra, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
            );
            let cell = typed_call!(
                ai_queries::FAMILY,
                0x008d_6f30,
                ai_queries::queries::word_at_40(e, actor)
            );
            let ammo = ammo_of(e, weapon, actor);
            let projectile = typed_call!(
                crate::forms::FAMILY,
                0x004f_d3c0,
                crate::forms::fields::read_u32_at_84(e, crate::word_as(ammo))
            );
            let mut words = vec![projectile, 0, 0, cell];
            for word in 0..3 {
                words.push(e.mem.u32(position + 4 * word));
            }
            for word in 0..9 {
                words.push(e.mem.u32(matrix + 4 * word));
            }
            engine_core::typed_call!(crate::ai::FAMILY, 0x009a_c9c0, crate::ai::explosion::fn_009ac9c0(e, crate::word_as(words[0]), crate::word_as(words[1]), crate::word_as(words[2]), crate::word_as(words[3]), crate::word_as(words[4]), crate::word_as(words[5]), crate::word_as(words[6]), crate::word_as(words[7]), crate::word_as(words[8]), crate::word_as(words[9]), crate::word_as(words[10]), crate::word_as(words[11]), crate::word_as(words[12]), crate::word_as(words[13]), crate::word_as(words[14]), crate::word_as(words[15])));
        } else if typed_call!(
            FAMILY,
            0x008a_16d0,
            actor_p3::actor_is_weapon_drawn(e, this.cast())
        ) != 0
        {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, euler));
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9400, crate::nimain::matrix3::to_euler_angles_zxy(e, crate::word_as(matrix), crate::word_as(euler + 8), crate::word_as(euler), crate::word_as(euler + 4)); registers matrix, euler + 8, euler, euler + 4);
            let extra = worn_entry_word(e, entry.addr());
            let form = form_of(e, entry.addr());
            let placed = e
                .vcall(
                    actor,
                    SLOT_PLACE_DROPPED_ITEM,
                    &args![form, extra, 1u32, position, euler],
                )
                .u32();
            typed_call!(
                cell_refs::FAMILY,
                0x0056_acb0,
                cell_refs::refr_members::add_dropped_item(e, actor, placed)
            );
            let controller = e.vcall(actor, SLOT_COMBAT_CONTROLLER, &[]).u32();
            if controller != 0 {
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0097_f6d0,
                    crate::ai::combat_decisions::reset_attack_deltas(
                        e,
                        crate::word_as(controller),
                        crate::word_as(0u32)
                    )
                );
            }
            if typed_call!(FAMILY, 0x0056_6950, movement::force_next_update(e, this)) != 0 {
                engine_core::typed_call!(crate::ai::FAMILY, 0x008d_5cb0, crate::ai::followerbarks::follower_barks_trigger_follower_bark(e, crate::word_as(this), crate::word_as(8u32)));
            }
        }
        if typed_call!(
            FAMILY,
            0x008a_16d0,
            actor_p3::actor_is_weapon_drawn(e, this.cast())
        ) != 0
        {
            e.vcall(process_of(e, actor), PROCESS_SLOT_450, &args![0u32]);
            let animation = e.vcall(actor, SLOT_ANIMATION, &[]).u32();
            if animation != 0 {
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_94f0,
                    crate::animation::clear::blend_out(
                        e,
                        crate::word_as(animation),
                        crate::word_as(4u32),
                        0u8
                    )
                );
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_94f0,
                    crate::animation::clear::blend_out(
                        e,
                        crate::word_as(animation),
                        crate::word_as(2u32),
                        0u8
                    )
                );
            }
        }
    });
}

// ---- The container changes' queries ------------------------------------------------------------

// Typed from 00891b90
/// `Actor::GetArmorBeingWorn` (Xbox PDB; `RET 4`): the container changes' worn item of `slot`
/// (`InventoryChanges::GetWornItem`, `004c8c10`), 0 without changes.
pub fn armor_being_worn(e: &mut Engine, this: Ptr, slot: u32) -> u32 {
    let changes = container_changes(e, this.addr());
    if changes == 0 {
        return 0;
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x004c_8c10, crate::forms::inventory_stacks::worn_item_at_slot(e, crate::word_as(changes), crate::word_as(slot), 1u8); words changes, slot, 1u32)
}

// Typed from 00891be0
/// An item's weight as an integer (`RET 4`): 5 when the flag `00525420` answers true; else for an
/// actor its slot 0x21c selects, the truncated `00821660` of its base form (0 without one); else
/// for an item, the truncated `GetFormWeight` (`0048ebc0`) of its form with the player's weight
/// mode test; else 0.
pub fn item_weight(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    if (typed_call!(
        crate::forms::FAMILY,
        0x0052_5420,
        crate::forms::fields::tesobjectweap_read_global_u8(e)
    ) != 0)
    {
        return 5;
    }
    if e.vcall(this.addr(), SLOT_WEIGHT_SOURCE, &[]).bool() {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if form == 0 {
            return 0;
        }
        let weight = f64::from(typed_call!(
            crate::magic::FAMILY,
            0x0082_1660,
            crate::magic::fields::magicshaderhiteffect_read_f32_at_138(e, crate::word_as(form))
        ));
        return middle_low_process::truncate(e, weight);
    }
    if item.is_null() {
        return 0;
    }
    let player = e.mem.u32(PLAYER);
    let flag = typed_call!(
        game_update::FAMILY,
        0x004d_1360,
        game_update::readers::weight_mode_one(e, player)
    );
    let form = form_of(e, item.addr());
    let weight = engine_core::typed_call!(
        crate::forms::FAMILY, 0x0048_ebc0,
        crate::forms::record_values::form_weight(e, crate::word_as(form), crate::word_as(u32::from(flag)));
        registers form, u32::from(flag)
    ).f64();
    middle_low_process::truncate(e, weight)
}

// Typed from 00891c80
/// The container changes asked about `item` with the actor's base form (`004c7400`, the count
/// word a local 0.0), 0 without changes (`RET 4`).
///
/// The seam at its entry (`0x891C86`, ADR-0016): JIP LN NVSE's LockEquipment hook, asked with the
/// actor and the item; an answer is returned at once. While the hook has no user: one load.
pub fn query_item(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    if e.hook_users(Hook::LockEquipment) != 0 {
        if let Some(answer) = e.site(0x0089_1c86, &[this.addr(), item.addr()]) {
            return answer;
        }
    }
    let changes = container_changes(e, this.addr());
    if changes == 0 {
        return 0;
    }
    e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), 0);
        let base = base_form(e, this.addr());
        engine_core::typed_call!(crate::forms::FAMILY, 0x004c_7400, crate::forms::actor_inventory::best_weapon(e, crate::word_as(changes), crate::word_as(base), crate::word_as(out), crate::word_as(item), crate::word_as(0u32)); registers changes, base, out, item, 0u32)
            .u32()
    })
}

// Typed from 00891ce0
/// The container changes asked with the actor's base form (`004c6f60`), 0 without changes.
pub fn query_base(e: &mut Engine, this: Ptr) -> u32 {
    let changes = container_changes(e, this.addr());
    if changes == 0 {
        return 0;
    }
    let base = base_form(e, this.addr());
    engine_core::typed_call!(crate::forms::FAMILY, 0x004c_6f60, crate::forms::actor_inventory::best_ammunition(e, crate::word_as(changes), crate::word_as(base), crate::word_as(0u32)); registers changes, base, 0u32)
        .u32()
}

// Typed from 00891d30
/// `Actor::GetBestFoodItem` (Xbox PDB): `InventoryChanges::GetBestFood` (`004cafe0`) of the
/// container changes, 0 without changes.
pub fn best_food_item(e: &mut Engine, this: Ptr) -> u32 {
    let changes = container_changes(e, this.addr());
    if changes == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004c_afe0,
        crate::forms::inventory_stacks::inventory_changes_get_best_food(e, crate::word_as(changes))
    )
}
