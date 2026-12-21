//! The actor's frame work of the `Actor` source unit's part 2 (batch ai-004) that is not its speed,
//! update, sight, equipment, hit, trap or item code: the process level change (`008860d0`), the
//! reset-AI byte (`00886b10`), `Actor::ResetLoadedAnimations` (`00887d00`), the ragdoll and face
//! step `ProcessLists`' ragdoll pass makes (`00888970`) with the ragdoll controller's and the face
//! data's one-load getters and setters (`00888a20` to `00888aa0`) and the pick count override
//! (`00888960`), the process forwarders `Actor`'s vtable holds (`00888ac0`, `00888af0`,
//! `00888b20`), `Actor::UpdateActor3DPosition` (`0088b150`) and the process after the light read
//! (`0088b4e0`).
//!
//! **Native.** Between these and the AI family's other functions the calls are typed calls; the
//! other families' typed functions are typed calls too (the leaves, the C runtime's `operator new`,
//! the reference's position and the matrix product, the bone's translate, the extra data's base
//! form, light and dismemberment, the parent cell, the magic target's dispel, the moving test, the
//! rigid body, the shadow scene node and its lighting update). Every slot is called through the
//! slot, and every other callee by address, as the exe calls it; the desired process level
//! (`009334b0`) and the log (`005b5e40`) stay calls by address, as a fix can override them.
//!
//! **Threads and floats.** These run on main and on the AI threads, so the family's row says both.
//! No float is computed here: a float the exe moves with `FLD`/`FSTP` is moved with a signalling
//! NaN quieted, the controller's two angles are compared with 0 as the exe's `FCOMP` and parity
//! test compare them (a NaN is not 0), and the detection timer's `ST0` is passed on as it came.

use super::actor_frame::process_of;
use super::actor_steps::process;
use super::{
    actor_frame, actor_life_state, actor_magic, actor_mover, actor_packages, actor_pathing,
    actor_update, base_process, mobile_object, movement, FAMILY,
};
use crate::{ai_queries, animation, cell_refs, crt, dispatch, distant_terrain, extra_data};
use crate::{game_update, magic, multibound};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The player.
const PLAYER: u32 = 0x011d_ea3c;
/// The actor's process (+0x68), its magic target (+0x94), its ragdoll controller (+0xac), its
/// life state (+0x108), its reset-AI byte (+0x146), its lighting byte (+0x18e) and its mover
/// (+0x190).
const MAGIC_TARGET: u32 = 0x94;
const RAGDOLL_CONTROLLER: u32 = 0xac;
const LIFE_STATE: u32 = 0x108;
const RESET_AI: u32 = 0x146;
const LIGHTING_UPDATED_NON_MOVING: u32 = 0x18e;
const MOVER: u32 = 0x190;
/// The actor's slots: the destructor (0x10), the 3D (0x1d0), the process flag test (0x22c), the
/// process level's setters (0x240 to 0x24c), the heading (0x2bc) and the flag test (0x2e8).
const SLOT_DESTROY: u32 = 0x10;
const SLOT_GET_3D: u32 = 0x1d0;
const SLOT_PROCESS_FLAG: u32 = 0x22c;
const SLOT_HEADING: u32 = 0x2bc;
const SLOT_FLAG_2E8: u32 = 0x2e8;
/// The process's slots: the package target (0x128), the item (0x148), the package (0x27c), the
/// forwarders (0x2f0, 0x2f4, 0x2f8), the animation entries' clear (0x424) and the level state
/// (0x610).
const PROCESS_SLOT_TARGET: u32 = 0x128;
const PROCESS_SLOT_ITEM: u32 = 0x148;
const PROCESS_SLOT_PACKAGE: u32 = 0x27c;
const PROCESS_SLOT_2F0: u32 = 0x2f0;
const PROCESS_SLOT_DETECTION_TIMER: u32 = 0x2f4;
const PROCESS_SLOT_2F8: u32 = 0x2f8;
const PROCESS_SLOT_CLEAR_ENTRY: u32 = 0x424;
const PROCESS_SLOT_LEVEL_STATE: u32 = 0x610;

/// The process level change's callees: `MobileObject::GetDesiredProcessLevel` (overridable), the
/// reference's disable, whether the reference persists, the delete test, the save game's form
/// unload and the two globals those take.
const DESIRED_PROCESS_LEVEL: u32 = 0x0093_34b0;
const REFERENCE_DISABLE: u32 = 0x0057_4400;
const MANAGER: u32 = 0x011d_e45c;
const SAVE_LOAD_GAME: u32 = 0x011d_df38;

const KF_GROUP_TABLE: u32 = 0x0118_a838;
const ANIMATION_SIZE: u32 = 0x13c;
const INIT_ANIMATION: u32 = 0x0048_ffd0;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const BAD_INIT_ANIMATION_FORMAT: u32 = 0x0108_4840;
const FOLDER_OF: u32 = 0x0071_7e50;

/// The pick count override's byte.
const PICK_COUNT_OVERRIDE: u32 = 0x0126_77a3;

/// `UpdateActor3DPosition`'s callees: the skip of the position's set, the heading rotation, the
/// controller's pitch and roll, the x and y rotations, the race's matrix, the world rotation's set,
/// the extra data list, the cell's reference update, the collision object search and the rigid
/// body's activity test.
const SKIP_SET_POSITION: u32 = 0x011e_0550;
const MAKE_ROTATION: u32 = 0x004a_0c90;
const MAKE_X_ROTATION: u32 = 0x0052_4ac0;
const MAKE_Y_ROTATION: u32 = 0x0043_f850;
const MULTIPLY_BY_RACE: u32 = 0x0056_fac0;
const CELL_UPDATE_REFERENCE: u32 = 0x0054_a070;

/// The actor's destructor (slot 0x10 with 1), after the exe's test of the pointer.
fn destroy(e: &mut Engine, actor: u32) {
    if actor != 0 {
        e.vcall(actor, SLOT_DESTROY, &args![1u32]);
    }
}

// ---- The process level ------------------------------------------------------------------------

// Typed from 008860d0
/// Moves the actor to the process level `MobileObject::GetDesiredProcessLevel` asks for (`AL`):
/// true when the level already is that one or the actor stays; false without a process, when the
/// level state (process slot 0x610, asked again for each test) of a level-0 process is 6 (the
/// actor destroyed) or 5 (disabled), or when a level of 2 or 3 unloads an actor whose reference
/// does not persist (its magic and save game state dropped first unless it is being deleted or has
/// no parent cell, then the actor destroyed). A desired level other than 0 stops the actor's moving
/// when its package is of type 8 targeting the player and the mover's test fails. The process is
/// read again for each slot, as the exe reads it.
pub fn change_process_level(e: &mut Engine, this: Ptr) -> bool {
    let actor = this.addr();
    if process_of(e, actor) == 0 {
        return false;
    }
    let process = process_of(e, actor);
    let current = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
    let desired = e.call(DESIRED_PROCESS_LEVEL, &args![this]).u32();
    if current == desired {
        return true;
    }
    if current == 0 {
        let process = process_of(e, actor);
        if e.vcall(process, PROCESS_SLOT_LEVEL_STATE, &[]).u32() != 0 {
            let process = process_of(e, actor);
            if e.vcall(process, PROCESS_SLOT_LEVEL_STATE, &[]).u32() == 6 {
                destroy(e, actor);
                return false;
            }
            let process = process_of(e, actor);
            if e.vcall(process, PROCESS_SLOT_LEVEL_STATE, &[]).u32() == 5 {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_4400,
                    crate::cell_refs::object_refr_p4::tes_object_refr_disable(
                        e,
                        crate::word_as(this)
                    )
                );
                return false;
            }
        }
    }
    if desired != 0 {
        let process = process_of(e, actor);
        let package = e.vcall(process, PROCESS_SLOT_PACKAGE, &[]).u32();
        if package != 0
            && typed_call!(
                FAMILY,
                0x0096_11e0,
                actor_frame::word_at_18(e, Ptr::new(package))
            ) == 8
        {
            let process = process_of(e, actor);
            if e.vcall(process, PROCESS_SLOT_TARGET, &[]).u32() == e.mem.u32(PLAYER) {
                let mover = e.mem.u32(actor.wrapping_add(MOVER));
                if !typed_call!(
                    FAMILY,
                    0x009d_ccf0,
                    actor_mover::handler_slot_44(e, Ptr::new(mover))
                ) {
                    typed_call!(FAMILY, 0x008b_3ab0, actor_pathing::stop_moving(e, this));
                }
            }
        }
    }
    let unload = match desired {
        0 => {
            e.vcall(actor, 0x240, &[]);
            false
        }
        1 => {
            e.vcall(actor, 0x24c, &[]);
            false
        }
        2 => {
            e.vcall(actor, 0x248, &[]);
            !typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_53d0,
                crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(this))
            )
        }
        3 => {
            e.vcall(actor, 0x244, &[]);
            !typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_53d0,
                crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(this))
            )
        }
        _ => false,
    };
    if !unload {
        return true;
    }
    if !typed_call!(
        FAMILY,
        0x008c_51f0,
        super::run_008c51f0::dispel_summon_effects(e, crate::word_as(this))
    ) && typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, actor)
    ) != 0
    {
        typed_call!(
            FAMILY,
            0x008c_2b60,
            actor_magic::dispel_permanent_magic(e, this)
        );
        typed_call!(
            magic::FAMILY,
            0x0082_4970,
            magic::magic_target::dispel_all(e, Ptr::new(actor.wrapping_add(MAGIC_TARGET)))
        );
        typed_call!(
            FAMILY,
            0x008c_26e0,
            actor_magic::cast_permanent_magic(e, this, false)
        );
        let manager = e.mem.u32(MANAGER);
        typed_call!(
            FAMILY,
            0x008d_0370,
            base_process::false_1(e, Ptr::new(manager), actor)
        );
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        typed_call!(
            crate::save::FAMILY,
            0x0084_9730,
            crate::save::game::bgssaveloadgame_unload_form(
                e,
                crate::word_as(save_load),
                crate::word_as(this),
                false
            )
        );
    }
    destroy(e, actor);
    false
}

// Typed from 00886b10
/// `Actor::bResetAI` (Xbox PDB): the byte +0x146 (`AL`).
pub fn reset_ai(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(RESET_AI))
}

// ---- The loaded animations ----------------------------------------------------------------------

// Typed from 00887d00
/// `Actor::ResetLoadedAnimations` (Xbox PDB): nothing for the player or an actor without a 3D
/// (slot 0x1d0). When the running thread is treated specially (`008c7aa0`) the reset is queued on
/// the task queue (`TaskQueueInterface::QueueActorResetLoadedAnims`). Otherwise the animation is
/// cleared, the process's three entries cleared (slot 0x424 for 0 to 2), the KF group picked (for
/// a process of level 0 or 1: the item's group from the table at `0118a838`, or 1 when the actor
/// passes `008a6970`), a new animation made, set and initialized from the KF file list, a failure
/// logged with the base form's name and id, and for an actor not in life state 2 whose base form
/// has KF files the special animations of the model's folder added (the path cut at its last `\`
/// in a 0x104-byte local).
pub fn reset_loaded_animations(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    if actor == e.mem.u32(PLAYER) {
        return;
    }
    if e.vcall(actor, SLOT_GET_3D, &[]).u32() == 0 {
        return;
    }
    if typed_call!(FAMILY, 0x008c_7aa0, actor_update::thread_is_special(e)) {
        let queue = typed_call!(FAMILY, 0x0045_37b0, actor_update::current_object(e));
        typed_call!(
            crate::task_queue::FAMILY,
            0x0087_b850,
            crate::task_queue::interface::task_queue_interface_queue_actor_reset_loaded_anims(
                e,
                crate::word_as(queue),
                crate::word_as(this)
            )
        );
        return;
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_2e50,
        crate::cell_refs::reference_queries::tes_object_refr_set_animation(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    if process_of(e, actor) != 0 {
        for entry in 0..3u32 {
            let process = process_of(e, actor);
            e.vcall(process, PROCESS_SLOT_CLEAR_ENTRY, &args![entry, 0u32]);
        }
    }
    let mut kf_group = 0u32;
    if process(e, actor) != 0 {
        let first = process(e, actor);
        let level = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, first)) as i32;
        if (0..=1).contains(&level) {
            let held = process(e, actor);
            if e.vcall(held, PROCESS_SLOT_ITEM, &[]).u32() != 0 {
                let item = e.vcall(held, PROCESS_SLOT_ITEM, &[]).u32();
                let value = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                let index = engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_6390,
                    crate::cell_refs::methods::modelloader_get_current_weapon(
                        e,
                        crate::word_as(value)
                    )
                ))
                .u32();
                kf_group = e
                    .mem
                    .u32(KF_GROUP_TABLE.wrapping_add(index.wrapping_mul(4)));
            } else if typed_call!(FAMILY, 0x008a_6970, actor_packages::is_weapon_out(e, this)) != 0
            {
                kf_group = 1;
            }
        }
    }
    let raw = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, ANIMATION_SIZE)
    )
    .addr();
    let animation = if raw != 0 {
        typed_call!(
            crate::animation::FAMILY,
            0x0048_f810,
            crate::animation::anim_object::animation_construct(e, crate::word_as(raw))
        )
        .addr()
    } else {
        0
    };
    let new_animation = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_2e50,
        crate::cell_refs::reference_queries::tes_object_refr_set_animation(
            e,
            crate::word_as(this),
            crate::word_as(animation)
        )
    );
    let kf_list = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_6970,
        crate::cell_refs::refr_animation::build_kf_file_list(
            e,
            crate::word_as(this),
            crate::word_as(kf_group)
        )
    );
    let base = typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, actor)
    );
    let model = e.vcall(actor, SLOT_GET_3D, &[]).u32();
    let not_flag = !e.vcall(actor, SLOT_PROCESS_FLAG, &args![0u32]).bool();
    let item = e.vcall(model, 0xc, &[]).u32();
    let ok = e
        .call(
            INIT_ANIMATION,
            &args![new_animation, kf_list, item, this, not_flag],
        )
        .bool();
    if !ok {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base));
        let name = e.vcall(base, 0x130, &[]).u32();
        e.call(
            LOG_MESSAGE,
            &args![BAD_INIT_ANIMATION_FORMAT, name, form_id],
        );
    }
    let files = base.wrapping_add(0xc4);
    if e.mem.u32(actor.wrapping_add(LIFE_STATE)) != 2
        && typed_call!(
            crate::forms::FAMILY,
            0x0047_fd90,
            crate::forms::methods::tes_animation_has_kf_files(e, crate::word_as(files))
        )
    {
        let model = typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_15d0,
            crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(this))
        );
        e.with_stack(0x104, |e, buffer| {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(buffer),
                    0x104u32,
                    crate::word_as(model)
                )
            );
            let slash = typed_call!(
                crate::dispatch::FAMILY,
                0x0040_ab30,
                crate::dispatch::forward::magicitem_forward_crt_strrchr(
                    e,
                    crate::word_as(buffer),
                    0x5cu32
                )
            )
            .addr();
            if slash != 0 {
                e.mem.set_u8(slash, 0);
                let folder = engine_core::typed_call!(
                    engine_core::typed::shared::FAMILY,
                    0x0071_7e50,
                    engine_core::typed::shared::address_plus_4(e, crate::word_as(files))
                );
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_0330,
                    crate::animation::anim_object::add_special_animations(
                        e,
                        crate::word_as(new_animation),
                        crate::word_as(folder),
                        crate::word_as(buffer)
                    )
                );
            }
        });
    }
}

// ---- The ragdoll and the face ------------------------------------------------------------------

// Typed from 00888960
/// The pick count override: the global byte `012677a3` (`AL`).
pub fn pick_count_override(e: &mut Engine) -> u8 {
    e.mem.u8(PICK_COUNT_OVERRIDE)
}

// Typed from 00888970
/// The ragdoll and face step (`thiscall`, `RET 4`; the stack word is not read): the ragdoll
/// controller's (+0xac, read again for each call) ragdoll animation (`00c7d630` with 1); with face
/// animation data (`Actor::GetFaceAnimationData`), its two floats set from the controller's
/// ([`ragdoll_floats`] into two locals, each pushed with `FLD`/`FSTP`) when the controller's byte
/// +0xb3 is set, or to 0.0; then the controller's float +0x23c cleared unless `004955a0` holds.
pub fn ragdoll_face_step(e: &mut Engine, this: Ptr, _unused: u32) {
    let actor = this.addr();
    let controller = e.mem.u32(actor.wrapping_add(RAGDOLL_CONTROLLER));
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_d630,
        crate::havok::ragdoll_motion::do_ragdoll_anim(e, Ptr::new(controller), 1u32)
    );
    let face = typed_call!(
        FAMILY,
        0x008a_dcb0,
        actor_life_state::face_animation_data(e, this)
    );
    if face != 0 {
        let controller = Ptr::new(e.mem.u32(actor.wrapping_add(RAGDOLL_CONTROLLER)));
        if typed_call!(FAMILY, 0x0088_8a50, ragdoll_byte_b3(e, controller)) != 0 {
            let (first, second) = e.with_stack(8, |e, slot| {
                let first = slot.addr();
                let second = first.wrapping_add(4);
                let controller = Ptr::new(e.mem.u32(actor.wrapping_add(RAGDOLL_CONTROLLER)));
                typed_call!(
                    FAMILY,
                    0x0088_8a70,
                    ragdoll_floats(e, controller, Ptr::new(first), Ptr::new(second))
                );
                (
                    f32::from_bits(x87_quiet_bits(e.mem.u32(first))),
                    f32::from_bits(x87_quiet_bits(e.mem.u32(second))),
                )
            });
            typed_call!(
                FAMILY,
                0x0088_8a20,
                set_face_floats(e, Ptr::new(face), first, second)
            );
        } else {
            typed_call!(
                FAMILY,
                0x0088_8a20,
                set_face_floats(e, Ptr::new(face), 0.0, 0.0)
            );
        }
    }
    let controller = e.mem.u32(actor.wrapping_add(RAGDOLL_CONTROLLER));
    if !(typed_call!(
        crate::animation::FAMILY,
        0x0049_55a0,
        crate::animation::anim_object::ragdoll_byte(e, crate::word_as(controller))
    ) != 0)
    {
        let controller = Ptr::new(e.mem.u32(actor.wrapping_add(RAGDOLL_CONTROLLER)));
        typed_call!(FAMILY, 0x0088_8aa0, clear_ragdoll_float(e, controller));
    }
}

// Typed from 00888a20
/// The face animation data's floats +0x150 and +0x154 set (`thiscall`, `RET 8`; each
/// `FLD`/`FSTP`, a signalling NaN quieted).
pub fn set_face_floats(e: &mut Engine, this: Ptr, first: f32, second: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0x150),
        x87_quiet_bits(first.to_bits()),
    );
    e.mem.set_u32(
        this.addr().wrapping_add(0x154),
        x87_quiet_bits(second.to_bits()),
    );
}

// Typed from 00888a50
/// The ragdoll controller's byte +0xb3 (`AL`).
pub fn ragdoll_byte_b3(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0xb3))
}

// Typed from 00888a70
/// The ragdoll controller's floats +0x19c and +0x1a0 stored where `first` and `second` point
/// (`thiscall`, `RET 8`; each `FLD`/`FSTP`, a signalling NaN quieted).
pub fn ragdoll_floats(e: &mut Engine, this: Ptr, first: Ptr, second: Ptr) {
    let a = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(0x19c)));
    e.mem.set_u32(first.addr(), a);
    let b = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(0x1a0)));
    e.mem.set_u32(second.addr(), b);
}

// Typed from 00888aa0
/// The ragdoll controller's float +0x23c set to 0.0 (`FLDZ`/`FSTP`).
pub fn clear_ragdoll_float(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr().wrapping_add(0x23c), 0);
}

// ---- The process forwarders --------------------------------------------------------------------

// Typed from 00888ac0
/// The process's slot 0x2f0 with the actor and `value` (`thiscall`, `RET 4`; the float pushed
/// with `FLD`/`FSTP`, a signalling NaN quieted).
pub fn process_slot_2f0(e: &mut Engine, this: Ptr, value: f32) {
    let process = process_of(e, this.addr());
    let value = f32::from_bits(x87_quiet_bits(value.to_bits()));
    e.vcall(process, PROCESS_SLOT_2F0, &args![this, value]);
}

// Typed from 00888af0
/// The detection timer: the process's slot 0x2f4, its `ST0` passed on as it came (the exe ends on
/// that call).
pub fn detection_timer(e: &mut Engine, this: Ptr) -> f64 {
    let process = process_of(e, this.addr());
    e.vcall(process, PROCESS_SLOT_DETECTION_TIMER, &[]).st0
}

// Typed from 00888b20
/// The process's slot 0x2f8.
pub fn process_slot_2f8(e: &mut Engine, this: Ptr) {
    let process = process_of(e, this.addr());
    e.vcall(process, PROCESS_SLOT_2F8, &[]);
}

// ---- The 3D's position -------------------------------------------------------------------------

// Typed from 0088b150
/// `Actor::UpdateActor3DPosition` (Xbox PDB): for an actor with a 3D (slot 0x1d0), the 3D put at a
/// copy of the reference's position (unless the byte `011e0550` is set) and its rotation built from
/// the heading (`Actor::GetHeading` for the player, slot 0x2bc otherwise) times the character
/// controller's pitch and roll where they are not 0, adjusted by the race (`0056fac0`). Then, for an
/// actor that is not the player while the player is not sleeping or resting, and still has its 3D:
/// the cell's reference update (with the dismemberment's presence), and the 3D's lighting updated
/// and `bLightingUpdatedNonMoving` (+0x18e) kept: moving (`004938e0`) or with an active rigid
/// body, a full update and the byte cleared; otherwise once, with the byte set. The matrices are
/// nine-word locals in one 0xf0-byte frame; a product is copied back word by word.
pub fn update_3d_position(e: &mut Engine, this: Ptr) {
    let actor = this.addr();
    let object = e.vcall(actor, SLOT_GET_3D, &[]).u32();
    if object == 0 {
        return;
    }
    let controller = typed_call!(FAMILY, 0x0093_06d0, mobile_object::char_controller(e, this));
    let position = typed_call!(
        dispatch::FAMILY,
        0x0043_6aa0,
        dispatch::refs::position(e, this)
    )
    .addr();
    let vector = [
        e.mem.u32(position),
        e.mem.u32(position.wrapping_add(4)),
        e.mem.u32(position.wrapping_add(8)),
    ];
    let heading = if actor == e.mem.u32(PLAYER) {
        typed_call!(FAMILY, 0x008b_d7b0, movement::heading(e, this, 1))
    } else {
        e.vcall(actor, SLOT_HEADING, &args![1u32]).f32()
    };
    e.with_stack(0xf0, |e, frame| {
        let rotation = frame.addr();
        let second = rotation.wrapping_add(0x24);
        let product = rotation.wrapping_add(0x48);
        let adjusted = rotation.wrapping_add(0x6c);
        let position_copy = rotation.wrapping_add(0x90);
        for (at, word) in (0u32..).step_by(4).zip(vector) {
            e.mem.set_u32(position_copy.wrapping_add(at), word);
        }
        if e.mem.u8(SKIP_SET_POSITION) == 0 {
            typed_call!(
                animation::FAMILY,
                0x0044_0460,
                animation::bone::set_translate(e, Ptr::new(object), Ptr::new(position_copy))
            );
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(rotation),
                crate::word_as(heading)
            )
        );
        if controller != 0 {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second));
            for make in [MAKE_X_ROTATION, MAKE_Y_ROTATION] {
                let angle = |e: &mut Engine| {
                    if make == MAKE_X_ROTATION {
                        typed_call!(
                            cell_refs::FAMILY,
                            0x0056_7730,
                            cell_refs::refr_ownership::controller_float_550(e, controller)
                        )
                    } else {
                        typed_call!(
                            cell_refs::FAMILY,
                            0x0056_7750,
                            cell_refs::refr_ownership::controller_float_554(e, controller)
                        )
                    }
                };
                if angle(e) != 0.0 {
                    let value = angle(e);
                    if make == MAKE_X_ROTATION {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0052_4ac0,
                            crate::forms::impact_records::nimatrix3_make_x_rotation(
                                e,
                                Ptr::new(second),
                                value
                            )
                        );
                    } else if make == MAKE_Y_ROTATION {
                        typed_call!(
                            cell_refs::FAMILY,
                            0x0043_f850,
                            cell_refs::model_requests::ni_matrix3_make_y_rotation(
                                e,
                                Ptr::new(second),
                                value
                            )
                        );
                    } else {
                        e.call(make, &args![second, value]);
                    }
                    let result = typed_call!(
                        dispatch::FAMILY,
                        0x0043_f8d0,
                        dispatch::math::multiply(
                            e,
                            Ptr::new(rotation),
                            Ptr::new(product),
                            Ptr::new(second)
                        )
                    )
                    .addr();
                    for at in (0..9u32).map(|i| 4 * i) {
                        let word = e.mem.u32(result.wrapping_add(at));
                        e.mem.set_u32(rotation.wrapping_add(at), word);
                    }
                }
            }
        }
        let result = e
            .call(MULTIPLY_BY_RACE, &args![this, adjusted, rotation])
            .u32();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(object),
                crate::word_as(result)
            )
        );
    });
    if actor == e.mem.u32(PLAYER) {
        return;
    }
    let player = e.mem.u32(PLAYER);
    if typed_call!(
        FAMILY,
        0x0094_df60,
        movement::is_sleeping_or_resting(e, Ptr::new(player))
    ) {
        return;
    }
    if e.vcall(actor, SLOT_GET_3D, &[]).u32() == 0 {
        return;
    }
    let lists = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    let dismembered = typed_call!(
        extra_data::FAMILY,
        0x0042_e8c0,
        extra_data::more_setters::dismemberment(e, lists)
    ) != 0;
    let cell = typed_call!(
        ai_queries::FAMILY,
        0x008d_6f30,
        ai_queries::queries::word_at_40(e, actor)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_a070,
        crate::cell_refs::cell_updates::fn_0054a070(
            e,
            crate::word_as(cell),
            crate::word_as(this),
            crate::word_as(1u32),
            crate::word_as(dismembered)
        )
    );
    if typed_call!(
        game_update::FAMILY,
        0x0049_38e0,
        game_update::readers::is_moving(e, actor)
    ) {
        update_object_lighting(e, actor, true);
        e.mem
            .set_u8(actor.wrapping_add(LIGHTING_UPDATED_NON_MOVING), 0);
        return;
    }
    let mut updated_moving = false;
    if e.vcall(actor, SLOT_PROCESS_FLAG, &args![0u32]).bool()
        || e.vcall(actor, SLOT_FLAG_2E8, &[]).bool()
    {
        let object = e.vcall(actor, SLOT_GET_3D, &[]).u32();
        let collision = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_02d0,
            crate::havok::world_queries::bhk_util_functions_find_next_collision_object(
                e,
                crate::word_as(object)
            )
        ))
        .u32();
        let rigid_body = if collision != 0 {
            typed_call!(
                distant_terrain::FAMILY,
                0x006f_a820,
                distant_terrain::runs::held_at_10(e, Ptr::new(collision))
            )
        } else {
            0
        };
        if rigid_body != 0
            && engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_09b0,
                crate::cell_refs::reference_lifecycle::bhk_rigid_body_is_active(
                    e,
                    crate::word_as(rigid_body)
                )
            )
        {
            update_object_lighting(e, actor, true);
            e.mem
                .set_u8(actor.wrapping_add(LIGHTING_UPDATED_NON_MOVING), 0);
            updated_moving = true;
        }
    }
    if e.mem.u8(actor.wrapping_add(LIGHTING_UPDATED_NON_MOVING)) == 0 && !updated_moving {
        update_object_lighting(e, actor, false);
        e.mem
            .set_u8(actor.wrapping_add(LIGHTING_UPDATED_NON_MOVING), 1);
    }
}

/// `ShadowSceneNode::UpdateObjectLighting` (Xbox PDB) of the actor's 3D (slot 0x1d0, asked first)
/// on the scene node `00450b80(0)` answers.
fn update_object_lighting(e: &mut Engine, actor: u32, flag: bool) {
    let object = e.vcall(actor, SLOT_GET_3D, &[]).u32();
    let node = typed_call!(
        multibound::FAMILY,
        0x0045_0b80,
        multibound::getters::shadow_scene_node(e, 0)
    );
    typed_call!(
        cell_refs::FAMILY,
        0x00b5_d9f0,
        cell_refs::lighting::update_object_lighting(e, node, object, u8::from(flag))
    );
}

// Typed from 0088b4e0
/// The actor's process (`008d8520`) after the light word of its extra data list (`00418250`) is
/// read and dropped.
pub fn process_after_light(e: &mut Engine, this: Ptr) -> u32 {
    let lists = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    typed_call!(
        extra_data::FAMILY,
        0x0041_8250,
        extra_data::access::light(e, lists)
    );
    process(e, this.addr())
}
