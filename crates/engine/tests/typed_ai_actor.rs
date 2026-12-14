//! The differential tests of the actor classes (claim #1492: batches ai-001 to ai-014, ai-016 and
//! ai-047, `engine_typed::ai`: `Actor`, `ActorMover`, `Character` and `MobileObject`) against their
//! translations, in one test program: each module is one part of a class with its own world, and
//! each test compares several related addresses, under both x87 control words where floats are
//! involved.

#[path = "typed_ai/locks.rs"]
mod locks;
use engine as _;

const AMMO_REGEN_RATE: u32 = 0x0070_9430;

#[path = "typed_ai_actor/actor_core_life.rs"]
mod actor_core_life;
#[path = "typed_ai_actor/actor_core_packages.rs"]
mod actor_core_packages;
#[path = "typed_ai_actor/actor_core_values.rs"]
mod actor_core_values;
#[path = "typed_ai_actor/actor_magic.rs"]
mod actor_magic;
#[path = "typed_ai_actor/actor_mover_bodies.rs"]
mod actor_mover_bodies;
#[path = "typed_ai_actor/actor_p2_equip.rs"]
mod actor_p2_equip;
#[path = "typed_ai_actor/actor_p2_frame.rs"]
mod actor_p2_frame;
#[path = "typed_ai_actor/actor_p2_hit.rs"]
mod actor_p2_hit;
#[path = "typed_ai_actor/actor_p2_items.rs"]
mod actor_p2_items;
#[path = "typed_ai_actor/actor_p2_sight.rs"]
mod actor_p2_sight;
#[path = "typed_ai_actor/actor_p2_speed.rs"]
mod actor_p2_speed;
#[path = "typed_ai_actor/actor_p2_trap.rs"]
mod actor_p2_trap;
#[path = "typed_ai_actor/actor_p2_update.rs"]
mod actor_p2_update;
#[path = "typed_ai_actor/actor_p3_animation.rs"]
mod actor_p3_animation;
#[path = "typed_ai_actor/actor_p3_combat.rs"]
mod actor_p3_combat;
#[path = "typed_ai_actor/actor_p3_hooks.rs"]
mod actor_p3_hooks;
#[path = "typed_ai_actor/actor_p3_items.rs"]
mod actor_p3_items;
#[path = "typed_ai_actor/actor_p3_senses.rs"]
mod actor_p3_senses;
#[path = "typed_ai_actor/actor_p3_world.rs"]
mod actor_p3_world;
#[path = "typed_ai_actor/actor_p4_alert.rs"]
mod actor_p4_alert;
#[path = "typed_ai_actor/actor_p4_ammo.rs"]
mod actor_p4_ammo;
#[path = "typed_ai_actor/actor_p4_life_state.rs"]
mod actor_p4_life_state;
#[path = "typed_ai_actor/actor_p4_melee.rs"]
mod actor_p4_melee;
#[path = "typed_ai_actor/actor_p4_packages.rs"]
mod actor_p4_packages;
#[path = "typed_ai_actor/actor_p4_save_buffer.rs"]
mod actor_p4_save_buffer;
#[path = "typed_ai_actor/actor_p4_save_load.rs"]
mod actor_p4_save_load;
#[path = "typed_ai_actor/actor_p5_dialogue.rs"]
mod actor_p5_dialogue;
#[path = "typed_ai_actor/actor_p5_dismember.rs"]
mod actor_p5_dismember;
#[path = "typed_ai_actor/actor_p5_factions.rs"]
mod actor_p5_factions;
#[path = "typed_ai_actor/actor_p5_limbs.rs"]
mod actor_p5_limbs;
#[path = "typed_ai_actor/actor_p5_locomotion.rs"]
mod actor_p5_locomotion;
#[path = "typed_ai_actor/actor_p5_pathing.rs"]
mod actor_p5_pathing;
#[path = "typed_ai_actor/actor_p5_reactions.rs"]
mod actor_p5_reactions;
#[path = "typed_ai_actor/actor_p6.rs"]
mod actor_p6;
#[path = "typed_ai_actor/actor_p6b.rs"]
mod actor_p6b;
#[path = "typed_ai_actor/actor_p7.rs"]
mod actor_p7;
#[path = "typed_ai_actor/character.rs"]
mod character;
#[path = "typed_ai_actor/mobile_object.rs"]
mod mobile_object;
#[path = "typed_ai_actor/mobile_object_dialogue.rs"]
mod mobile_object_dialogue;

/// The bytes of a `CombatController`.
const COMBAT_CONTROLLER_BYTES: u32 = 0x1ac;

/// A combat controller with its combat state (+0x9c, 0097f6e4, 0097f83b) pointing back at it
/// (+0x1c4, read by 0099a7dc and 00999411). The state's floats at +0x58 and +0x64 are equal, so
/// `0099a720` goes straight to `CombatState::Update` (0099a733..0099a73a); the controller's word
/// at +0xa0 and its kind at +0x144 are clear, so `00981990` answers not fleeing.
fn combat_controller_with_state(e: &mut engine_core::Engine, controller: u32) {
    const COMBAT_STATE: u32 = 0x9c;
    const STATE_CONTROLLER: u32 = 0x1c4;
    let state = e.mem.alloc(STATE_CONTROLLER + 4);
    e.mem.set_u32(state + STATE_CONTROLLER, controller);
    e.mem.set_u32(controller + COMBAT_STATE, state);
}

fn low_process_dependencies(e: &mut engine_core::Engine) {
    const MINUS_ONE: u32 = 0x0101_2054;
    e.map(MINUS_ONE, 4);
    e.mem.set_f32(MINUS_ONE, -1.0);
    e.register(0x0090_6f80, |_, _| engine_core::Ret::default());
}

fn lip_task_slots(e: &mut engine_core::Engine) {
    const MANAGER: u32 = 0x011f_11e0;
    const FIND: u32 = 8;
    const ADD: u32 = 0x10;
    const EMPTY: u32 = 0x00ff_8a40;
    e.map(MANAGER, 4);
    let table = e.mem.alloc(ADD + 4);
    e.mem.set_u32(MANAGER, table);
    e.mem.set_u32(table + FIND, EMPTY);
    e.mem.set_u32(table + ADD, EMPTY);
    e.register(EMPTY, |_, _| engine_core::Ret::default());
}

/// The process list can now insert an actor at any of the four levels.
fn empty_process_array(e: &mut engine_core::Engine) {
    const ARRAY: u32 = 0x011e_0e80 + 4;
    const ELEMENTS: u32 = 4;
    const CAPACITY: u32 = 8;
    const SIZE: u32 = 0xa;
    const HEADS: u32 = 0x10;
    const TAILS: u32 = 0x20;
    const CURSORS: u32 = 0x30;
    const LEVELS: u16 = 4;
    const PER_LEVEL: u16 = 8;
    const COUNT: u16 = PER_LEVEL * LEVELS;
    let storage = e.mem.alloc(4 * u32::from(COUNT));
    e.mem.set_u32(ARRAY + ELEMENTS, storage);
    e.mem.set_u16(ARRAY + CAPACITY, COUNT);
    e.mem.set_u16(ARRAY + SIZE, COUNT);
    for level in 0..LEVELS {
        for table in [HEADS, TAILS, CURSORS] {
            e.mem.set_u32(
                ARRAY + table + 4 * u32::from(level),
                u32::from(level * PER_LEVEL),
            );
        }
    }
}

fn middle_low_process_slots(e: &mut engine_core::Engine, vtable: u32) {
    const VTABLE: u32 = 0x0108_9bcc;
    const LOAD_GAME: u32 = 0x558;
    const INIT_LOAD_GAME: u32 = 0x560;
    e.map(VTABLE, INIT_LOAD_GAME + 4);
    for slot in [LOAD_GAME, INIT_LOAD_GAME] {
        e.mem.set_u32(VTABLE + slot, e.mem.u32(vtable + slot));
    }
}
