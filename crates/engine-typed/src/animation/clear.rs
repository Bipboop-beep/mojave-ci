//! Clearing and reloading an `Animation`'s sequences: the blend interpolators of every group
//! sequence the controller manager holds (and the queued KF models released twice), the
//! interpolators of every controller of a node and its children, the re-aim of every sequence on
//! the animation's root (with or without retargeting) and the blend out of one slot (the
//! blend-time settings, the drawn-weapon skips and the anim action the actor starts after). The
//! manager's sequences come from this family's count and the frame manager's sequence-at, the
//! group helpers are the game code's (called by address) and the walking test is the game update
//! family's.

use super::helpers::{
    anim_action, cast_if, child_at, child_count, clearing_data, controller_of_kind,
    current_sequence_at, double_constant, first_controller, float_setting, group_kind,
    group_movement, iron_sights_type, manager_of, next_controller, object_name, pointer_get,
    rebuild_interpolators, to_float, Animation,
};
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_step;
use engine_core::{args, typed_call, Engine};

/// The zero vector (`011f426c`), the float half (`01016248`) and the double constants (30.0 at
/// `0101db88`, 0.5 at `01011588`).
const ZERO_VECTOR: u32 = 0x011f_426c;
const FLOAT_HALF: u32 = 0x0101_6248;
const DOUBLE_THIRTY: u32 = 0x0101_db88;
const DOUBLE_HALF: u32 = 0x0101_1588;
/// The blend time and movement scale settings (`011c56fc`, `011c5724`).
const SETTING_BLEND_TIME: u32 = 0x011c_56fc;
const SETTING_MOVEMENT_SCALE: u32 = 0x011c_5724;
/// The dynamic cast's type descriptors: the anim group sequence, controller kind, controller
/// first, controller second and palette kind run-time types.
const RTTI_ANIM_GROUP_SEQUENCE: u32 = 0x011c_7d74;
const RTTI_CONTROLLER_KIND: u32 = 0x011f_3714;
const RTTI_CONTROLLER_FIRST: u32 = 0x011f_36bc;
const RTTI_CONTROLLER_SECOND: u32 = 0x011f_36e4;
const RTTI_PALETTE_KIND: u32 = 0x011f_4a04;
/// The controllers of an object (`0043b230`, through `first_controller`), the next controller
/// (`004a8a90`, through `next_controller`), the controller of a kind (`00a5c570`, through
/// `controller_of_kind`) and its removal (`00a5c480`), the node as node (slot 0xc), child count
/// (`0043b480`, through `child_count`) and child at (`0043b4a0`, through `child_at`).
const SLOT_NODE_AS_NODE: u32 = 0xc;
/// The controller clear virtual slot (+0xc8).
const SLOT_CONTROLLER_CLEAR: u32 = 0xc8;
/// The actor tests: weapon drawn (`008a16d0`, the anim action (`008a7570`) through
/// `anim_action`), start animation (`008b28c0`), the data handler (`011c3f2c`) and its flag byte
/// (`004226e0`, through `clearing_data`), the process of an actor (`008d8520`, a leaf) and the
/// held object slot (+0x3e8).
const DATA_HANDLER: u32 = 0x011c_3f2c;
const SLOT_PROCESS_HELD_OBJECT: u32 = 0x3e8;
/// The player singleton (`011dea3c`).
const PLAYER_SINGLETON: u32 = 0x011d_ea3c;

// Typed from 00499080
/// `Animation::ClearBlendInterps` (Xbox PDB), `thiscall`: with a controller manager, clears
/// the interpolators of every `BSAnimGroupSequence` it holds (`004efa50`); then releases the
/// models still queued in `kfModelList` (twice each, as the game does) and empties the list.
pub fn clear_blend_interps(e: &mut Engine, this: Ptr<Animation>) {
    if typed_call!(FAMILY, 0x0049_6940, manager_of(e, this)) == 0 {
        return;
    }
    let manager = typed_call!(FAMILY, 0x0049_6940, manager_of(e, this));
    let count = typed_call!(
        FAMILY,
        0x0049_5d00,
        super::controllers::sequence_count(e, Ptr::new(manager))
    );
    for index in 0..count {
        let manager = typed_call!(FAMILY, 0x0049_6940, manager_of(e, this));
        let sequence = typed_call!(
            crate::game_update::FAMILY,
            0x0049_5d20,
            crate::game_update::cell_frame::manager_sequence_at(e, manager, index)
        );
        let cast = cast_if(e, RTTI_ANIM_GROUP_SEQUENCE, sequence);
        if cast != 0 {
            typed_call!(
                crate::animation::FAMILY,
                0x004e_fa50,
                crate::animation::anim_group_sequence::clear_interpolators(e, crate::word_as(cast))
            );
        }
    }
    let list = this.addr() + Animation::kfModelList.off;
    while typed_call!(
        crate::forms::FAMILY,
        0x0049_3830,
        crate::forms::methods::get_offset_2(e, crate::word_as(this))
    ) {
        let cell = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let model = e.mem.u32(cell);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_bac0,
            crate::cell_refs::methods::modelloader_call_member_interlocked_decrement_2(
                e,
                crate::word_as(model)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_bac0,
            crate::cell_refs::methods::modelloader_call_member_interlocked_decrement_2(
                e,
                crate::word_as(model)
            )
        );
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
}

// Typed from 00499160
/// `Animation::ClearControllersInterpolators` (Xbox PDB), `cdecl(node)`: for every controller
/// of `node` and, recursively, its children, one of the `RTTI_CONTROLLER_KIND` kind gets its
/// virtual slot 0xc8 called with (0, 0), and otherwise one of the `RTTI_CONTROLLER_FIRST` kind
/// gets `00a30160`.
pub fn clear_controllers_interpolators(e: &mut Engine, node: Ptr) {
    if node.is_null() {
        return;
    }
    let mut controller = first_controller(e, node.addr());
    while controller != 0 {
        let kind = cast_if(e, RTTI_CONTROLLER_KIND, controller);
        if kind != 0 {
            e.vcall(kind, SLOT_CONTROLLER_CLEAR, &args![0u32, 0u32]);
        } else {
            let first = cast_if(e, RTTI_CONTROLLER_FIRST, controller);
            if first != 0 {
                rebuild_interpolators(e, first);
            }
        }
        controller = next_controller(e, controller);
    }
    let as_node = e.vcall(node.addr(), SLOT_NODE_AS_NODE, &args![]).u32();
    if as_node != 0 {
        let mut index = 0u32;
        while index < child_count(e, as_node) {
            let child = Ptr::new(child_at(e, as_node, index));
            typed_call!(
                FAMILY,
                0x0049_9160,
                clear_controllers_interpolators(e, child)
            );
            index += 1;
        }
    }
}

// Typed from 00499240
/// `Animation::ReloadTargets` (Xbox PDB), `thiscall(retarget)`: with a controller manager,
/// resets the manager's palette object (when it casts to `RTTI_PALETTE_KIND`), removes the two
/// controllers (`RTTI_CONTROLLER_FIRST` and `_SECOND`) from the animation root and deactivates
/// every sequence. Then finds the largest object count among the manager's sequences and re-aims
/// each sequence: with `retarget` set, a sequence is given the root and that count (`004eedd0`)
/// when the root has no first controller yet, and unless its name starts with `"__"` it is
/// attached to the root (`00a32c70`); without it the sequence is prepared (`004eee00`) and
/// re-aimed. Finally activates the sequence of every slot that has one.
pub fn reload_targets(e: &mut Engine, this: Ptr<Animation>, retarget: u8) {
    let a = this.addr();
    if typed_call!(FAMILY, 0x0049_6940, manager_of(e, this)) == 0 {
        return;
    }
    let manager = typed_call!(FAMILY, 0x0049_6940, manager_of(e, this));
    let palette = typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_7bd0,
        crate::cell_refs::tesland::fn_00537bd0(e, crate::word_as(manager))
    );
    if palette != 0 {
        let cast = cast_if(e, RTTI_PALETTE_KIND, palette);
        if cast != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a6_e960,
                crate::dispatch::methods::ni_default_av_object_palette_invoke_map_remove_all(
                    e,
                    crate::word_as(cast)
                )
            );
        }
    }
    let root = pointer_get(e, a + Animation::pAnimRoot.off);
    let first = controller_of_kind(e, root, RTTI_CONTROLLER_FIRST);
    let root = pointer_get(e, a + Animation::pAnimRoot.off);
    let second = controller_of_kind(e, root, RTTI_CONTROLLER_SECOND);
    if first != 0 {
        let root = pointer_get(e, a + Animation::pAnimRoot.off);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_c480, crate::nimain::object_net::remove_controller(e, crate::word_as(root), crate::word_as(first)); registers root, first);
    }
    if second != 0 {
        let root = pointer_get(e, a + Animation::pAnimRoot.off);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_c480, crate::nimain::object_net::remove_controller(e, crate::word_as(root), crate::word_as(second)); registers root, second);
    }
    let manager = typed_call!(FAMILY, 0x0049_6940, manager_of(e, this));
    typed_call!(
        crate::animation::FAMILY,
        0x0048_fef0,
        crate::animation::anim_object::deactivate_all(e, crate::word_as(manager), 0.0f32)
    );
    let mut largest = 0u32;
    let mut index = 0u32;
    loop {
        let manager = typed_call!(FAMILY, 0x0049_6940, manager_of(e, this));
        if index
            >= typed_call!(
                FAMILY,
                0x0049_5d00,
                super::controllers::sequence_count(e, Ptr::new(manager))
            )
        {
            break;
        }
        let manager = typed_call!(FAMILY, 0x0049_6940, manager_of(e, this));
        let sequence = typed_call!(
            crate::game_update::FAMILY,
            0x0049_5d20,
            crate::game_update::cell_frame::manager_sequence_at(e, manager, index)
        );
        if sequence != 0
            && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sequence)) > largest
        {
            largest = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sequence));
        }
        index += 1;
    }
    index = 0;
    loop {
        let manager = typed_call!(FAMILY, 0x0049_6940, manager_of(e, this));
        if index
            >= typed_call!(
                FAMILY,
                0x0049_5d00,
                super::controllers::sequence_count(e, Ptr::new(manager))
            )
        {
            break;
        }
        let manager = typed_call!(FAMILY, 0x0049_6940, manager_of(e, this));
        let sequence = typed_call!(
            crate::game_update::FAMILY,
            0x0049_5d20,
            crate::game_update::cell_frame::manager_sequence_at(e, manager, index)
        );
        if sequence != 0 {
            if retarget != 0 {
                let root = pointer_get(e, a + Animation::pAnimRoot.off);
                let controller = controller_of_kind(e, root, RTTI_CONTROLLER_FIRST);
                if controller == 0 && largest != 0 {
                    let root = pointer_get(e, a + Animation::pAnimRoot.off);
                    typed_call!(
                        crate::animation::FAMILY,
                        0x004e_edd0,
                        crate::animation::anim_group_sequence::id_tag_tread_test(
                            e,
                            crate::word_as(sequence),
                            crate::word_as(root),
                            crate::word_as(largest)
                        )
                    );
                }
                let name = object_name(e, sequence);
                if e.mem.u16(name) != 0x5f5f {
                    let root = pointer_get(e, a + Animation::pAnimRoot.off);
                    typed_call!(
                        FAMILY,
                        0x00a3_2c70,
                        super::controller_sequence::fn_00a32c70(
                            e,
                            Ptr::new(sequence),
                            Ptr::new(root)
                        )
                    );
                }
            } else {
                typed_call!(
                    crate::animation::FAMILY,
                    0x004e_ee00,
                    crate::animation::anim_group_sequence::rebind_by_names(
                        e,
                        crate::word_as(sequence)
                    )
                );
                let root = pointer_get(e, a + Animation::pAnimRoot.off);
                typed_call!(
                    crate::animation::FAMILY,
                    0x004e_edd0,
                    crate::animation::anim_group_sequence::id_tag_tread_test(
                        e,
                        crate::word_as(sequence),
                        crate::word_as(root),
                        crate::word_as(largest)
                    )
                );
            }
        }
        index += 1;
    }
    for slot in 0..8u32 {
        let sequence = e.mem.u32(current_sequence_at(this, slot));
        if sequence != 0 {
            let manager = typed_call!(FAMILY, 0x0049_6940, manager_of(e, this));
            typed_call!(crate::forms::FAMILY, 0x0047_aab0, crate::forms::components::bgsopencloseform_invoke_sequence_activate(e, crate::word_as(manager), crate::word_as(sequence), 0u8, 0u8, 1.0f32, 0.0f32, 0u32); words manager, sequence, 0u32, 0u32, 1.0f32, 0.0f32, 0u32);
        }
    }
}

// Typed from 004994f0
/// `Animation::BlendOut` (Xbox PDB), `thiscall(slot, flag)`: blends the group in `slot` out
/// (0x14 is slot 1, 0x15 slot 4). Slot 1 resets `movementDelta` to the zero vector. The blend
/// time is 0 without a sequence in the slot (or while `cSkipNextBlend` is set); otherwise the
/// blend-time setting, or the group's byte (`00495520`, in 1/30 s) when it is not 0, divided by
/// the movement-scale setting. For an actor holding a drawn weapon (slot 4 or section 0x14, and
/// not while the data handler's flag byte is set) the blend may be skipped (`do_clear` false)
/// for slot 4: it clears slots 5 and 6 itself, with the blend time raised to 0.5 when the
/// actor's anim action is 9 or 0x11, it is not the player and the time is below 0.5, depending
/// on the group's move type and `004997b0`. Then clears the slot (`ClearGroup(slot, time)`) and
/// tells the actor to start the anim action of the sequence its process holds (type from the
/// held sequence's group, 3 less for an iron sights action) when `flag` is set, the anim action
/// is 2 and the process holds one, or action 0x11 otherwise.
pub fn blend_out(e: &mut Engine, this: Ptr<Animation>, slot: i32, flag: u8) {
    let a = this.addr();
    let mapped = match slot {
        0x14 => 1,
        0x15 => 4,
        other => other,
    };
    let actor = e.get(this, Animation::pActorRef).addr();
    if mapped == 1 {
        for i in 0..3u32 {
            let word = e.mem.u32(ZERO_VECTOR + 4 * i);
            e.mem
                .set_u32(a + Animation::movementDelta.off + 4 * i, word);
        }
    }
    let mut time = 0.0f32;
    let sequence = e.mem.u32(current_sequence_at(this, mapped as u32));
    if sequence != 0 && e.get(this, Animation::cSkipNextBlend) as i8 == 0 {
        time = float_setting(e, SETTING_BLEND_TIME);
        let group = typed_call!(
            crate::animation::FAMILY,
            0x0048_f7f0,
            crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
        )
        .addr();
        let speed = typed_call!(
            crate::animation::FAMILY,
            0x0049_5520,
            crate::animation::anim_object::max_blend_byte_b(e, crate::word_as(group))
        ) as i8;
        if speed != 0 {
            time = (x87_step(speed as f64) / double_constant(e, DOUBLE_THIRTY)).single();
        }
        let scale = float_setting(e, SETTING_MOVEMENT_SCALE);
        time = to_float(time as f64 / scale as f64);
    }
    let mut clear_slot = true;
    let mut start_held = false;
    let mut start_plain = false;
    let drawn = e.get(this, Animation::pActorRef).addr() != 0
        && (mapped == 4 || slot == 0x14)
        && (typed_call!(
            crate::ai::FAMILY,
            0x008a_16d0,
            crate::ai::actor_p3::actor_is_weapon_drawn(e, crate::word_as(actor))
        ) != 0)
        && {
            let handler: u32 = e.global(DATA_HANDLER);
            clearing_data(e, handler) == 0
        };
    if drawn {
        let mut held = false;
        if flag != 0 && anim_action(e, actor) == 2 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            if e.vcall(process, SLOT_PROCESS_HELD_OBJECT, &args![]).u32() != 0 {
                held = true;
            }
        }
        if held {
            start_held = true;
        } else {
            start_plain = true;
        }
        if mapped == 4 {
            clear_slot = false;
            let player: u32 = e.global(PLAYER_SINGLETON);
            if (anim_action(e, actor) == 9 || anim_action(e, actor) == 0x11)
                && actor != player
                && (time as f64) < double_constant(e, DOUBLE_HALF)
            {
                let group = typed_call!(
                    crate::animation::FAMILY,
                    0x0048_f7f0,
                    crate::animation::anim_object::sequence_group(e, crate::word_as(sequence))
                )
                .addr();
                let move_type = group_movement(e, group);
                let weapon_flag = typed_call!(
                    crate::game_update::FAMILY,
                    0x0049_97b0,
                    crate::game_update::readers::is_walking(e, actor)
                );
                if move_type == 1 {
                    if !weapon_flag {
                        time = e.global::<f32>(FLOAT_HALF);
                    }
                } else if weapon_flag {
                    time = e.global::<f32>(FLOAT_HALF);
                }
            }
            typed_call!(
                crate::animation::FAMILY,
                0x0049_6080,
                crate::animation::anim_object::clear_group(
                    e,
                    crate::word_as(this),
                    crate::word_as(5i32),
                    crate::word_as(time)
                )
            );
            typed_call!(
                crate::animation::FAMILY,
                0x0049_6080,
                crate::animation::anim_object::clear_group(
                    e,
                    crate::word_as(this),
                    crate::word_as(6i32),
                    crate::word_as(time)
                )
            );
        }
    }
    if clear_slot {
        typed_call!(
            crate::animation::FAMILY,
            0x0049_6080,
            crate::animation::anim_object::clear_group(
                e,
                crate::word_as(this),
                crate::word_as(slot),
                crate::word_as(time)
            )
        );
    }
    if start_held {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let held = e.vcall(process, SLOT_PROCESS_HELD_OBJECT, &args![]).u32();
        let group = typed_call!(
            crate::animation::FAMILY,
            0x0048_f7f0,
            crate::animation::anim_object::sequence_group(e, crate::word_as(held))
        )
        .addr();
        let mut group_type = group_kind(e, group);
        if iron_sights_type(e, group_type) {
            group_type = group_type.wrapping_sub(3);
        }
        typed_call!(
            crate::ai::FAMILY,
            0x008b_28c0,
            crate::ai::actor_dialogue::play_anim_group(
                e,
                crate::word_as(actor),
                crate::word_as(group_type),
                crate::word_as(this)
            )
        );
    } else if start_plain {
        typed_call!(
            crate::ai::FAMILY,
            0x008b_28c0,
            crate::ai::actor_dialogue::play_anim_group(
                e,
                crate::word_as(actor),
                0x11u32,
                crate::word_as(this)
            )
        );
    }
}
