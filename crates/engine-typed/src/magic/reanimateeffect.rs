use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `ReanimateEffect` (Xbox PDB), 0x70 bytes (`Copy` allocates 0x70): an
    /// `ActiveEffect` (0x48) and the reanimation's state; the PC code uses
    /// the PDB's offsets.
    pub struct ReanimateEffect: 0x70 {
        /// `ActiveEffect::fElapsedSeconds` (Xbox PDB).
        0x04 fElapsedSeconds: u32,
        /// `ActiveEffect::pCaster` (Xbox PDB).
        0x28 pCaster: u32,
        /// `pBody` (Xbox PDB): `bhkRigidBody*`.
        0x48 pBody: u32,
        /// `iState` (Xbox PDB).
        0x4C iState: i32,
        /// `fSaveTime` (Xbox PDB).
        0x50 fSaveTime: u32,
    }
}

/// `StartPos` (`NiPoint3`, +0x54) and `StartRot` (`NiQuaternion`, +0x60).
const START_POS: u32 = 0x54;
const START_ROT: u32 = 0x60;
/// `ReanimateEffect`'s vtable (`0107c06c`).
const REANIMATE_EFFECT_VTABLE: u32 = 0x0107_c06c;
/// `ActiveEffect`'s constructor body (`00803d30`, `thiscall`, three words).
const ACTIVE_EFFECT_CONSTRUCT: u32 = 0x0080_3d30;
/// The four words of the identity rotation the constructor copies
/// (`011a9ea4`).
const IDENTITY_ROTATION: u32 = 0x011a_9ea4;
/// `operator new` (`00401000`, `cdecl`: the size).
const OPERATOR_NEW: u32 = 0x0040_1000;
const GET_CASTER_AS_ACTOR: u32 = 0x0081_5410;
/// `ActiveEffect::Dispel` (engine map, `00804210`, `thiscall`, one word).
const DISPEL: u32 = 0x0080_4210;
/// `0059bb30` (`thiscall`): the effect's magic target;
/// `MagicTarget::GetTargetAsActor` (engine map, `00822b40`).
const EFFECT_TARGET_0059BB30: u32 = 0x0059_bb30;
const GET_TARGET_AS_ACTOR: u32 = 0x0082_2b40;
/// `Actor::SetLifeState` (engine map, `008a1800`, one word),
/// `Actor::SetGhost` (`008acf10`, one word), `00493bb0` (returns a byte),
/// `MiddleHighProcess::GetSavedAcquireObject` (`008d8520`: the process),
/// `0045bb80` (the 3D's position), `TESObjectREFR::SetLocationOnReference`
/// (`00575830`, one word), `008a6840` (one word),
/// `TESObjectREFR::InitAnimation` (`005659f0`),
/// `Actor::InitLightingPropertyPtr` (`008b0bd0`, one word), all `thiscall`
/// on the actor.
const SET_LIFE_STATE: u32 = 0x008a_1800;
const SET_GHOST: u32 = 0x008a_cf10;
const ACTOR_TEST_00493BB0: u32 = 0x0049_3bb0;
const POSITION_0045BB80: u32 = 0x0045_bb80;
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
const ACTOR_00826941_008A6840: u32 = 0x008a_6840;
const INIT_ANIMATION: u32 = 0x0056_59f0;
const INIT_LIGHTING_PROPERTY_PTR: u32 = 0x008b_0bd0;
/// `TESPackage::CreatePackage` (engine map, `00670b90`, `cdecl`, one word),
/// `TESPackage::SetPackType` (`00670fc0`, `thiscall`, one word), `00984f60`
/// and `0067a3a0` (`thiscall`, one word).
const CREATE_PACKAGE: u32 = 0x0067_0b90;
const SET_PACK_TYPE: u32 = 0x0067_0fc0;
const PACKAGE_SET_00984F60: u32 = 0x0098_4f60;
const PACKAGE_SET_0067A3A0: u32 = 0x0067_a3a0;
/// `bhkWorld::SetMotion` (engine map, `00c6a350`, `cdecl`, five words).
const SET_MOTION: u32 = 0x00c6_a350;
/// The fixed string constructor `00438170` (`thiscall`, one word) and
/// destructor `004381b0`, and the bone name `"Bip01 Spine2"` (`0101f618`).
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
const SPINE_BONE: u32 = 0x0101_f618;
/// `bhkCollisionObject::GetbhkCollisionObject` (engine map, `0043b610`,
/// `cdecl`) and `006fa820` (`thiscall`: the collision object's body).
const GET_COLLISION_OBJECT: u32 = 0x0043_b610;
const COLLISION_BODY_006FA820: u32 = 0x006f_a820;
/// `bhkRigidBody::GetPosition` / `GetRotation` (engine map, `00560bc0` /
/// `00560c20`, `thiscall`, one word: where to write).
const GET_POSITION: u32 = 0x0056_0bc0;
const GET_ROTATION: u32 = 0x0056_0c20;
/// `005b5e40` (`cdecl`, one word: a message) and the two messages
/// (`0107c0c8` from `Start`, `0107c110` from `FinishInitLoadGame`).
const PRINT_005B5E40: u32 = 0x005b_5e40;
const NO_BONE_MESSAGE: u32 = 0x0107_c0c8;
const NO_BONE_LOAD_MESSAGE: u32 = 0x0107_c110;
/// The `double`s 5.0 (`01020998`), 4.0 (`0101db80`), 2.0 (`01011590`) and
/// 1.0 (`01012070`), the `float`s 100.0 (`01016410`) and 0.5 (`01016248`),
/// and the `float` global at `011dcb54`.
const RISE_TIME: u32 = 0x0102_0998;
const RISE_DIVISOR: u32 = 0x0101_db80;
const STAND_TIME: u32 = 0x0101_1590;
const ONE_DOUBLE: u32 = 0x0101_2070;
const RISE_HEIGHT: u32 = 0x0101_6410;
const HALF: u32 = 0x0101_6248;
const ANGLE_011DCB54: u32 = 0x011d_cb54;
/// `0040ebd0` (`cdecl`, two floats: the smaller), `004a3e00` (`cdecl`, two
/// words: copies a point), `00560d30` (`thiscall`, one word: the address of
/// a coordinate), `004a3e90` (`cdecl`, one float), `005dbf20` (`thiscall`,
/// one float) and `005dbf70` (`thiscall`, three words): the rise's
/// interpolation.
const MIN_0040EBD0: u32 = 0x0040_ebd0;
const COPY_POINT_004A3E00: u32 = 0x004a_3e00;
const COORDINATE_00560D30: u32 = 0x0056_0d30;
const SCALE_004A3E90: u32 = 0x004a_3e90;
const SET_FRACTION_005DBF20: u32 = 0x005d_bf20;
const LERP_005DBF70: u32 = 0x005d_bf70;
/// `00439ef0` (`thiscall`, two words: the difference of two points) and
/// `atan2` (`004b5550`, `cdecl`, two floats).
const SUBTRACT_00439EF0: u32 = 0x0043_9ef0;
const ATAN2: u32 = 0x004b_5550;
/// `NiMatrix3::FromEulerAnglesZYX` (engine map, `00a59780`, `thiscall`,
/// three floats), `0056df00` and `006240d0` (`thiscall`: construct),
/// `0056dff0` and `00561500` (`cdecl`, two words: convert),
/// `hkQuaternion::set` (`00cb26e0`, `thiscall`, one word),
/// `hkQuaternion::setSlerp` (`00cb2850`, `thiscall`, three words) and
/// `00c8de20` (`thiscall` on the body, four words).
const FROM_EULER_ANGLES_ZYX: u32 = 0x00a5_9780;
const CONSTRUCT_0056DF00: u32 = 0x0056_df00;
const CONVERT_0056DFF0: u32 = 0x0056_dff0;
const QUATERNION_CONSTRUCT_006240D0: u32 = 0x0062_40d0;
const CONVERT_00561500: u32 = 0x0056_1500;
const QUATERNION_SET_SLERP: u32 = 0x00cb_2850;
const BODY_MOVE_00C8DE20: u32 = 0x00c8_de20;
/// `Actor::ReloadTargets` (engine map, `008b0b00`, one word),
/// `Animation::PlayGroup` (`00494740`, four words), `00c9bdf0` (`cdecl`,
/// two words), `005d43c0` (`thiscall`: the actor's extra data list) and
/// `ExtraDataList::SetRagDollData` (`0041d490`, one word).
const RELOAD_TARGETS: u32 = 0x008b_0b00;
const PLAY_GROUP: u32 = 0x0049_4740;
const RAGDOLL_00C9BDF0: u32 = 0x00c9_bdf0;
const EXTRA_LIST_005D43C0: u32 = 0x005d_43c0;
const SET_RAGDOLL_DATA: u32 = 0x0041_d490;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_TES_NPC: u32 = 0x0118_3a1c;
/// `TESNPC::SwapEyes` (engine map, `0060a950`, one word) with the word at
/// `011cb600`, and `Actor::GetFaceAnimationData` (`008adcb0`).
const SWAP_EYES: u32 = 0x0060_a950;
const EYES_011CB600: u32 = 0x011c_b600;
const GET_FACE_ANIMATION_DATA: u32 = 0x008a_dcb0;
/// `CommandEffect::InitCommandedActor` (engine map, `0080b850`, `cdecl`),
/// `0080b8f0` (`cdecl`) and `CommandEffect::CleanupCommandedActor`
/// (`0080b9e0`, `cdecl`, three words).
const INIT_COMMANDED_ACTOR: u32 = 0x0080_b850;
const COMMANDED_UPDATE_0080B8F0: u32 = 0x0080_b8f0;
const CLEANUP_COMMANDED_ACTOR: u32 = 0x0080_b9e0;
/// `004226e0` (`thiscall`, returns a byte) on the object at `011c3f2c`.
const GAME_TEST_004226E0: u32 = 0x0042_26e0;
const GAME_011C3F2C: u32 = 0x011c_3f2c;
/// `Actor::Kill` (engine map, `0089d900`, `thiscall`, two words).
const KILL: u32 = 0x0089_d900;
const ACTIVE_EFFECT_FINISH_INIT_LOAD_GAME: u32 = 0x0080_5760;
/// The states `iState` steps through.
const STATE_START: i32 = 0;
const STATE_RISING: i32 = 10;
const STATE_RAGDOLL: i32 = 0x14;
const STATE_STANDING: i32 = 0x1e;
const STATE_WAKING: i32 = 0x28;
const STATE_COMMANDED: i32 = 0x32;

// Typed from 008265b0
/// `ReanimateEffect`'s constructor (`thiscall`, `RET 0xC`: caster, magic
/// item, effect item): the `ActiveEffect` base (`00803d30`), the vtable,
/// `StartPos` and `StartRot` constructed (`006815c0`), `pBody` 0,
/// `fSaveTime` 0.0, `iState` 0, `StartPos` from a local point of zeros
/// (`00416870`), `StartRot` from the four words at `011a9ea4`. Returns
/// `this`.
pub fn fn_008265b0(
    e: &mut Engine,
    this: Ptr<ReanimateEffect>,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr<ReanimateEffect> {
    let base = this.addr();
    typed_call!(
        crate::magic::FAMILY,
        0x0080_3d30,
        crate::magic::active_effect_lifetime::construct(
            e,
            crate::word_as(this),
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(effect)
        )
    );
    e.mem.set_u32(base, REANIMATE_EFFECT_VTABLE);
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, base.wrapping_add(START_POS))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, base.wrapping_add(START_ROT))
    );
    e.set(this, ReanimateEffect::pBody, 0);
    e.set(this, ReanimateEffect::fSaveTime, 0);
    e.set(this, ReanimateEffect::iState, 0);
    e.with_stack(0xc, |e, point| {
        let filled = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, point, 0u32, 0u32, 0u32)
        );
        for i in 0..3 {
            let word = e.mem.u32(filled.wrapping_add(4 * i));
            e.mem.set_u32(base.wrapping_add(START_POS + 4 * i), word);
        }
    });
    for i in 0..4 {
        let word = e.mem.u32(IDENTITY_ROTATION + 4 * i);
        e.mem.set_u32(base.wrapping_add(START_ROT + 4 * i), word);
    }
    this
}

// Typed from 008266a0
/// `ReanimateEffect::Copy` (engine map; `thiscall`): a new 0x70-byte
/// `ReanimateEffect` (`00401000`, `008265b0` with the caster +0x28, magic
/// item +8 and effect item +0xC, or 0), handed to `this`'s slot +0x44
/// (`CopyData`), then `pBody`, `iState`, `fSaveTime` (through `FLD`/`FSTP`),
/// `StartPos` and `StartRot` copied into it (a failed allocation writes
/// through the null copy, as the code does). Returns the copy.
pub fn reanimate_effect_copy(e: &mut Engine, this: Ptr<ReanimateEffect>) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x70u32))
    )
    .into_ret()
    .u32();
    let copy = if block != 0 {
        let base = this.addr();
        let caster = e.mem.u32(base.wrapping_add(0x28));
        let spell = e.mem.u32(base.wrapping_add(8));
        let effect = e.mem.u32(base.wrapping_add(0xc));
        typed_call!(
            crate::magic::FAMILY,
            0x0082_65b0,
            crate::magic::reanimateeffect::fn_008265b0(
                e,
                crate::word_as(Ptr::<()>::new(block)),
                crate::word_as(caster),
                crate::word_as(spell),
                crate::word_as(effect)
            )
        )
        .into_ret()
        .ptr::<()>()
        .addr()
    } else {
        0
    };
    e.vcall(this.addr(), 0x44, &args![copy]);
    let target = Ptr::<ReanimateEffect>::new(copy);
    let body = e.get(this, ReanimateEffect::pBody);
    e.set(target, ReanimateEffect::pBody, body);
    let state = e.get(this, ReanimateEffect::iState);
    e.set(target, ReanimateEffect::iState, state);
    let time = x87_quiet_bits(e.get(this, ReanimateEffect::fSaveTime));
    e.set(target, ReanimateEffect::fSaveTime, time);
    for i in 0..3 {
        let word = e.mem.u32(this.addr().wrapping_add(START_POS + 4 * i));
        e.mem.set_u32(copy.wrapping_add(START_POS + 4 * i), word);
    }
    for i in 0..4 {
        let word = e.mem.u32(this.addr().wrapping_add(START_ROT + 4 * i));
        e.mem.set_u32(copy.wrapping_add(START_ROT + 4 * i), word);
    }
    copy
}

/// The effect's target as an actor (`0059bb30`, then
/// `MagicTarget::GetTargetAsActor`), or 0.
fn target_actor(e: &mut Engine, this: u32) -> u32 {
    if typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        == 0
    {
        return 0;
    }
    let target = typed_call!(
        crate::forms::FAMILY,
        0x0059_bb30,
        crate::forms::unplaced_a_005::creature_notes_misc::word_at_24(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::magic::FAMILY,
        0x0082_2b40,
        crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
    )
    .into_ret()
    .u32()
}

/// The effect's caster as an actor (`0045cd60`, then
/// `MagicCaster::GetCasterAsActor`), or 0.
fn caster_actor(e: &mut Engine, this: u32) -> u32 {
    if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this)) == 0 {
        return 0;
    }
    let caster = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
    typed_call!(
        crate::magic::FAMILY,
        0x0081_5410,
        crate::magic::magic_caster::magic_caster_get_caster_as_actor(e, crate::word_as(caster))
    )
    .addr()
}

/// Finds the `"Bip01 Spine2"` bone of `node` through its slot +0x9C, with
/// the name as a fixed string on the stack.
fn spine_bone(e: &mut Engine, node: u32) -> u32 {
    e.with_stack(4, |e, name| {
        let made = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(name),
                crate::word_as(SPINE_BONE)
            )
        )
        .addr();
        let bone = e.vcall(node, 0x9c, &args![made]).u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
        );
        bone
    })
}

/// Takes the body of `bone`'s collision object as `pBody` and calls its
/// slot +0xE4 with 4; `false` when the bone has no collision object.
fn take_body(e: &mut Engine, this: Ptr<ReanimateEffect>, bone: u32) -> bool {
    let collision = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b610,
        crate::dispatch::scene::collision_object(e, crate::word_as(bone))
    )
    .addr();
    if collision == 0 {
        return false;
    }
    let body = typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_a820,
        crate::distant_terrain::runs::held_at_10(e, crate::word_as(collision))
    )
    .into_ret()
    .u32();
    e.set(this, ReanimateEffect::pBody, body);
    let body = e.get(this, ReanimateEffect::pBody);
    e.vcall(body, 0xe4, &args![4u32]);
    true
}

// Typed from 008267b0
/// `ReanimateEffect::Start` (engine map; `thiscall`). Without a caster
/// (`0045cd60`) the effect is dispelled with 1. Without a target actor, or
/// when its slot +0x22C (with 0) answers false, it is dispelled with 0.
/// Otherwise, on the actor: slot +0xD4 with 0, `SetLifeState(4)`, slot
/// +0x434 with 0 when `00493bb0` answers true, the process's slot +0x6F8
/// with 1 when `0045cd60` on the process answers 0, `SetGhost(1)`, slot
/// +0x2C0 with the caster's slot +0x2C, `SetLocationOnReference` at its
/// 3D's position (slot +0x1D0) when it has 3D, slot +0x1C4, the process's
/// slot +0x628 with 0, `008a6840` with 0, slot +0x3AC with 0x10 and the
/// actor value 0x10's base (slot 0 of +0xA4, with 0) minus its current
/// value (slot +0xC), `InitAnimation` and `InitLightingPropertyPtr` when
/// it has 3D; a new package of type 0x1B (`CreatePackage`, `SetPackType`,
/// both flags of this file set, `00984f60` with 0x19, `0067a3a0` with 1)
/// given through slot +0x2F4 (with 1, 1). With 3D: `bhkWorld::SetMotion`
/// (1, 1, 0, 1), then the `"Bip01 Spine2"` bone's body becomes `pBody`
/// (slot +0xE4 with 4) and gives `StartPos` and `StartRot`; a missing bone
/// prints the message at `0107c0c8`.
pub fn reanimate_effect_start(e: &mut Engine, this: Ptr<ReanimateEffect>) {
    let base = this.addr();
    if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, base)) == 0 {
        typed_call!(
            crate::magic::FAMILY,
            0x0080_4210,
            crate::magic::active_effect::active_effect_dispel(
                e,
                crate::word_as(base),
                crate::word_as(1u32)
            )
        );
        return;
    }
    let actor = target_actor(e, base);
    if actor == 0 || !e.vcall(actor, 0x22c, &args![0u32]).bool() {
        typed_call!(
            crate::magic::FAMILY,
            0x0080_4210,
            crate::magic::active_effect::active_effect_dispel(
                e,
                crate::word_as(base),
                crate::word_as(0u32)
            )
        );
        return;
    }
    e.vcall(actor, 0xd4, &args![0u32]);
    typed_call!(
        crate::ai::FAMILY,
        0x008a_1800,
        crate::ai::actor_p3::actor_set_life_state(e, crate::word_as(actor), crate::word_as(4u32))
    );
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0049_3bb0,
        crate::ai_queries::queries::byte_at_104(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        e.vcall(actor, 0x434, &args![0u32]);
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
        e.vcall(process, 0x6f8, &args![1u32]);
    }
    typed_call!(
        crate::ai::FAMILY,
        0x008a_cf10,
        crate::ai::actor_life_state::set_ghost(e, crate::word_as(actor), crate::word_as(1u32))
    );
    let caster = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, base));
    let heading = e.vcall(caster, 0x2c, &[]).u32();
    e.vcall(actor, 0x2c0, &args![heading]);
    if e.vcall(actor, 0x1d0, &[]).u32() != 0 {
        let node = e.vcall(actor, 0x1d0, &[]).u32();
        let position = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(node))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5830,
            crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                e,
                crate::word_as(actor),
                crate::word_as(position)
            )
        );
    }
    e.vcall(actor, 0x1c4, &[]);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(process, 0x628, &args![0u32]);
    typed_call!(
        crate::ai::FAMILY,
        0x008a_6840,
        crate::ai::actor_packages::set_weapon_out(e, crate::word_as(actor), crate::word_as(0u32))
    );
    let values = actor.wrapping_add(0xa4);
    let base_value = e.vcall(values, 0, &args![0x10u32, 0u32]).i32();
    let current = e.vcall(values, 0xc, &args![0x10u32]).st0;
    let damage = x87_store32(x87_sub(f64::from(base_value), current));
    e.vcall(actor, 0x3ac, &args![0x10u32, damage]);
    if e.vcall(actor, 0x1d0, &[]).u32() != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_59f0,
            crate::cell_refs::refr_animation::init_animation(e, crate::word_as(actor))
        );
        let node = e.vcall(actor, 0x1d0, &[]).u32();
        typed_call!(
            crate::ai::FAMILY,
            0x008b_0bd0,
            crate::ai::actor_reactions::init_lighting_property(
                e,
                crate::word_as(actor),
                crate::word_as(node)
            )
        );
    }
    let package = typed_call!(
        crate::forms::FAMILY,
        0x0067_0b90,
        crate::forms::package::create_package(e, crate::word_as(0x1bu32))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::forms::FAMILY,
        0x0067_0fc0,
        crate::forms::package::set_pack_type(e, crate::word_as(package), crate::word_as(0x1bu32))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0082_6b40,
        crate::magic::components::reanimateeffect_set(
            e,
            crate::word_as(Ptr::<()>::new(package)),
            crate::word_as(true)
        )
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0082_6b90,
        crate::magic::components::reanimateeffect_set_2(
            e,
            crate::word_as(Ptr::<()>::new(package)),
            crate::word_as(true)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0098_4f60,
        crate::ai::fields::write_u32_at_18(e, crate::word_as(package), crate::word_as(0x19u32))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0067_a3a0,
        crate::forms::package_flags::set_pack_flag_1000(
            e,
            crate::word_as(package),
            crate::word_as(1u32)
        )
    );
    e.vcall(actor, 0x2f4, &args![package, 1u32, 1u32]);
    let node = e.vcall(actor, 0x1d0, &[]).u32();
    if node == 0 {
        return;
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_a350,
        crate::havok::display_streams::bhk_world_set_motion(
            e,
            crate::word_as(node),
            crate::word_as(1u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    let bone = spine_bone(e, node);
    if bone == 0 {
        e.call(PRINT_005B5E40, &args![NO_BONE_MESSAGE]);
        return;
    }
    if take_body(e, this, bone) {
        let body = e.get(this, ReanimateEffect::pBody);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_0bc0,
            crate::cell_refs::object_refr::bhk_rigid_body_get_position(
                e,
                crate::word_as(body),
                crate::word_as(base.wrapping_add(START_POS))
            )
        );
        let body = e.get(this, ReanimateEffect::pBody);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_0c20,
            crate::cell_refs::reference_lifecycle::bhk_rigid_body_get_rotation(
                e,
                crate::word_as(body),
                crate::word_as(base.wrapping_add(START_ROT))
            )
        );
    }
}

/// `fElapsedSeconds - fSaveTime` as the x87 computes it (`FLD`, `FSUB`).
fn time_in_state(e: &Engine, this: Ptr<ReanimateEffect>) -> f64 {
    let elapsed = e.get(this, ReanimateEffect::fElapsedSeconds);
    let saved = e.get(this, ReanimateEffect::fSaveTime);
    x87_sub(x87_load32(elapsed), x87_m32(saved))
}

/// The rising state's step of `ReanimateEffect::Update` (`00826cd6` to
/// `00826f77`): the locals at their `EBP` offsets in `frame` (`ebp` is
/// `EBP`).
fn rise(
    e: &mut Engine,
    this: Ptr<ReanimateEffect>,
    actor: u32,
    caster: u32,
    seconds: u32,
    ebp: u32,
) {
    let base = this.addr();
    let local = |offset: u32| ebp.wrapping_sub(offset);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
        e.vcall(process, 0x6f8, &args![1u32]);
    }
    if time_in_state(e, this) > e.global::<f64>(RISE_TIME) {
        e.set(this, ReanimateEffect::iState, STATE_RAGDOLL);
    }
    let fraction = x87_store32(x87_div(
        time_in_state(e, this),
        e.global::<f64>(RISE_DIVISOR),
    ));
    e.mem.set_u32(local(0x20), fraction);
    let fraction = x87_store32(
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(
                e,
                crate::word_as(1.0f32.to_bits()),
                crate::word_as(x87_quiet_bits(fraction))
            )
        )
        .into_ret()
        .st0,
    );
    e.mem.set_u32(local(0x24), fraction);
    let (low, high) = (local(0x50), local(0x40));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, high));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, low));
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3e00,
        crate::dispatch::math::havok_vector(
            e,
            crate::word_as(high),
            crate::word_as(base.wrapping_add(START_POS))
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3e00,
        crate::dispatch::math::havok_vector(
            e,
            crate::word_as(low),
            crate::word_as(base.wrapping_add(START_POS))
        )
    );
    let z = typed_call!(
        crate::dispatch::FAMILY,
        0x0056_0d30,
        crate::dispatch::math::lane(e, crate::word_as(high), crate::word_as(2u32))
    )
    .addr();
    let height = x87_quiet_bits(e.global::<u32>(RISE_HEIGHT));
    let lift = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3e90,
        crate::dispatch::math::havok_scale(e, crate::word_as(height))
    )
    .into_ret()
    .st0;
    let lifted = x87_store32(x87_add(lift, x87_m32(e.mem.u32(z))));
    e.mem.set_u32(z, lifted);
    let position = local(0x70);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
    let blend = local(0x80);
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_bf20,
        crate::scripts::command_queries::axis_vector(
            e,
            crate::word_as(blend),
            crate::word_as(x87_quiet_bits(fraction))
        )
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_bf70,
        crate::scripts::control::interpolate_vectors(
            e,
            crate::word_as(position),
            crate::word_as(low),
            crate::word_as(high),
            crate::word_as(blend)
        )
    );
    let body_position = local(0x8c);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, body_position));
    let body = e.get(this, ReanimateEffect::pBody);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_0bc0,
        crate::cell_refs::object_refr::bhk_rigid_body_get_position(
            e,
            crate::word_as(body),
            crate::word_as(body_position)
        )
    );
    let caster_position = e.vcall(caster, 0x1f4, &[]).u32();
    let direction = local(0x98);
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(caster_position),
            crate::word_as(direction),
            crate::word_as(body_position)
        )
    );
    e.mem.set_u32(local(0x90), 0);
    let x = x87_quiet_bits(e.mem.u32(direction));
    let y = x87_quiet_bits(e.mem.u32(local(0x94)));
    let angle = typed_call!(
        crate::crt::FAMILY,
        0x004b_5550,
        crate::crt::misc4::atan2_float(e, crate::word_as(y), crate::word_as(x))
    )
    .into_ret()
    .st0;
    let heading = x87_store32(-angle);
    e.mem.set_u32(local(0x9c), heading);
    let angle = x87_quiet_bits(e.global::<u32>(ANGLE_011DCB54));
    e.mem.set_u32(local(0xa0), angle);
    let half = x87_quiet_bits(e.global::<u32>(HALF));
    e.mem.set_u32(local(0xa4), half);
    let rotation = local(0xc8);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
    let heading = x87_quiet_bits(e.mem.u32(local(0x9c)));
    let half = x87_quiet_bits(e.mem.u32(local(0xa4)));
    let angle = x87_quiet_bits(e.mem.u32(local(0xa0)));
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9780,
        crate::nimain::matrix3::from_euler_angles_zyx(
            e,
            crate::word_as(rotation),
            crate::word_as(heading),
            crate::word_as(half),
            crate::word_as(angle)
        )
    );
    let target_rotation = local(0x100);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_df00,
        crate::cell_refs::lifecycle::tesobjectrefr_query(e, crate::word_as(target_rotation))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_dff0,
        crate::cell_refs::refr_updates::fn_0056dff0(
            e,
            crate::word_as(target_rotation),
            crate::word_as(rotation)
        )
    );
    let start = local(0x110);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_40d0,
        crate::havok::collision_listener::construct_record(e, crate::word_as(start))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_1500,
        crate::cell_refs::object_refr::fn_00561500(
            e,
            crate::word_as(start),
            crate::word_as(base.wrapping_add(START_ROT))
        )
    );
    let end = local(0x120);
    typed_call!(
        crate::magic::FAMILY,
        0x0082_7200,
        crate::magic::methods::reanimateeffect_query_quaternion_set(
            e,
            crate::word_as(Ptr::<()>::new(end)),
            crate::word_as(target_rotation)
        )
    );
    let blended = local(0x130);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_40d0,
        crate::havok::collision_listener::construct_record(e, crate::word_as(blended))
    );
    let fraction = x87_quiet_bits(e.mem.u32(local(0x24)));
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_2850,
        crate::havok::world_utilities::hkquaternion_vector::hk_quaternion_set_slerp(
            e,
            crate::word_as(blended),
            crate::word_as(start),
            crate::word_as(end),
            crate::word_as(fraction)
        )
    );
    let inverse = x87_store32(x87_div(1.0, x87_m32(seconds)));
    e.mem.set_u32(local(0x134), inverse);
    let body = e.get(this, ReanimateEffect::pBody);
    typed_call!(crate::havok::FAMILY, 0x00c8_de20, crate::havok::rigid_body_updates::bhkrigidbody_service::blends_the_velocity_towards_the_target(e, crate::word_as(body), crate::word_as(position), crate::word_as(blended), crate::word_as(x87_quiet_bits(inverse)), crate::word_as(1.0f32.to_bits())));
    let caster = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, base));
    let heading = e.vcall(caster, 0x2c, &[]).u32();
    e.vcall(actor, 0x2c0, &args![heading]);
}

// Typed from 00826be0
/// `ReanimateEffect::Update` (engine map; `thiscall`, `RET 4`: the elapsed
/// seconds). Without a caster actor the effect is dispelled with 1; with
/// no `pBody` or no target actor nothing happens; a target whose slot
/// +0x22C (with 0) answers true dispels it with 0. Otherwise `iState`
/// steps: 0 sets `fSaveTime` 0.0 and goes to 10 (rising, at once); while
/// rising (process slot +0x6F8 with 1 when `0045cd60` on the process is 0;
/// after more than 5 seconds the state becomes 0x14) the body is moved to
/// the start position raised by 100 and the heading towards the caster,
/// interpolated by `min(1, t / 4)`, through `00c8de20` with `1 / seconds`,
/// and the actor's heading follows the caster's; at 0x14, once the actor
/// has a biped (slot +0x1E4) and 3D, it goes to 0x1E (`ReloadTargets`,
/// `PlayGroup`, `00c9bdf0`, process slot +0x6F8 with 0, the rag doll data
/// cleared, `fSaveTime` set); after 2 seconds at 0x1E to 0x28 (`SetMotion`
/// 4, an NPC's eyes swapped, face animation slot +0xD8 with 0, 0); after 1
/// second at 0x28 to 0x32 (`SetLifeState(4)`, `SetGhost(0)`,
/// `InitCommandedActor`); at 0x32 the process's slot +0x644 with 0 and
/// `0080b8f0`.
///
/// The stack frame is modelled as a block of the frame's size, the locals
/// at their `EBP` offsets.
pub fn reanimate_effect_update(e: &mut Engine, this: Ptr<ReanimateEffect>, seconds: f32) {
    let base = this.addr();
    let actor = target_actor(e, base);
    let caster = caster_actor(e, base);
    if caster == 0 {
        typed_call!(
            crate::magic::FAMILY,
            0x0080_4210,
            crate::magic::active_effect::active_effect_dispel(
                e,
                crate::word_as(base),
                crate::word_as(1u32)
            )
        );
        return;
    }
    if e.get(this, ReanimateEffect::pBody) == 0 || actor == 0 {
        return;
    }
    if e.vcall(actor, 0x22c, &args![0u32]).bool() {
        typed_call!(
            crate::magic::FAMILY,
            0x0080_4210,
            crate::magic::active_effect::active_effect_dispel(
                e,
                crate::word_as(base),
                crate::word_as(0u32)
            )
        );
        return;
    }
    if e.get(this, ReanimateEffect::iState) == STATE_START {
        e.set(this, ReanimateEffect::fSaveTime, 0);
        e.set(this, ReanimateEffect::iState, STATE_RISING);
    }
    let state = e.get(this, ReanimateEffect::iState);
    if state == STATE_RISING {
        e.with_stack(0x160, |e, frame| {
            let ebp = frame.addr().wrapping_add(0x160);
            rise(e, this, actor, caster, seconds.to_bits(), ebp);
        });
    } else if state == STATE_RAGDOLL {
        let biped = e.vcall(actor, 0x1e4, &[]).u32();
        let node = e.vcall(actor, 0x1d0, &[]).u32();
        if node != 0 && biped != 0 {
            e.set(this, ReanimateEffect::iState, STATE_STANDING);
            typed_call!(
                crate::ai::FAMILY,
                0x008b_0b00,
                crate::ai::actor_reactions::reload_targets(
                    e,
                    crate::word_as(actor),
                    crate::word_as(1u32)
                )
            );
            typed_call!(
                crate::animation::FAMILY,
                0x0049_4740,
                crate::animation::anim_object::play_group(
                    e,
                    crate::word_as(biped),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0xffff_ffffu32),
                    crate::word_as(0xffff_ffffu32)
                )
            );
            typed_call!(
                crate::havok::FAMILY,
                0x00c9_bdf0,
                crate::havok::blend_controller::fn_00c9bdf0(
                    e,
                    crate::word_as(node),
                    crate::word_as(0u32)
                )
            );
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
                e.vcall(process, 0x6f8, &args![0u32]);
            }
            let list = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_d490,
                crate::extra_data::packages::set_rag_doll_data(
                    e,
                    crate::word_as(list),
                    crate::word_as(0u32)
                )
            );
            let elapsed = x87_quiet_bits(e.get(this, ReanimateEffect::fElapsedSeconds));
            e.set(this, ReanimateEffect::fSaveTime, elapsed);
        }
    } else if state == STATE_STANDING {
        if time_in_state(e, this) > e.global::<f64>(STAND_TIME) {
            let elapsed = x87_quiet_bits(e.get(this, ReanimateEffect::fElapsedSeconds));
            e.set(this, ReanimateEffect::fSaveTime, elapsed);
            e.set(this, ReanimateEffect::iState, STATE_WAKING);
            let node = e.vcall(actor, 0x1d0, &[]).u32();
            if node != 0 {
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_a350,
                    crate::havok::display_streams::bhk_world_set_motion(
                        e,
                        crate::word_as(node),
                        crate::word_as(4u32),
                        crate::word_as(1u32),
                        crate::word_as(0u32),
                        crate::word_as(1u32)
                    )
                );
            }
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
            let npc = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    crate::word_as(0u32),
                    crate::word_as(TYPE_TES_BOUND_OBJECT),
                    crate::word_as(TYPE_TES_NPC),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            if npc != 0 {
                let eyes = e.mem.u32(EYES_011CB600);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0060_a950,
                    crate::forms::actor_inventory::swap_eyes(
                        e,
                        crate::word_as(npc),
                        crate::word_as(eyes)
                    )
                );
            }
            let face = typed_call!(
                crate::ai::FAMILY,
                0x008a_dcb0,
                crate::ai::actor_life_state::face_animation_data(e, crate::word_as(actor))
            )
            .into_ret()
            .u32();
            if face != 0 {
                e.vcall(face, 0xd8, &args![0u32, 0u32]);
            }
        }
    } else if state == STATE_WAKING {
        if time_in_state(e, this) > e.global::<f64>(ONE_DOUBLE) {
            e.set(this, ReanimateEffect::iState, STATE_COMMANDED);
            typed_call!(
                crate::ai::FAMILY,
                0x008a_1800,
                crate::ai::actor_p3::actor_set_life_state(
                    e,
                    crate::word_as(actor),
                    crate::word_as(4u32)
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x008a_cf10,
                crate::ai::actor_life_state::set_ghost(
                    e,
                    crate::word_as(actor),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0080_b850,
                crate::magic::command_effect::command_effect_init_commanded_actor(
                    e,
                    crate::word_as(actor),
                    crate::word_as(caster)
                )
            );
        }
    } else if state == STATE_COMMANDED {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        e.vcall(process, 0x644, &args![0u32]);
        typed_call!(
            crate::magic::FAMILY,
            0x0080_b8f0,
            crate::magic::command_effect::fn_0080b8f0(
                e,
                crate::word_as(actor),
                crate::word_as(caster)
            )
        );
    }
}

// Typed from 00827230
/// `ReanimateEffect::Finish` (engine map; `thiscall`): nothing when
/// `004226e0` on `011c3f2c` answers true or there is no target actor.
/// Before the commanded state (0x32): `SetGhost(0)`, the body's slot +0xE4
/// with 1, `Actor::Kill(0, 0.0)`; in it, `Kill` only when the actor's slot
/// +0x22C (with 0) answers false. Then `CleanupCommandedActor` with the
/// caster actor when there is one.
pub fn reanimate_effect_finish(e: &mut Engine, this: Ptr<ReanimateEffect>) {
    let base = this.addr();
    let game = e.mem.u32(GAME_011C3F2C);
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(game))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let actor = target_actor(e, base);
    if actor == 0 {
        return;
    }
    if e.get(this, ReanimateEffect::iState) < STATE_COMMANDED {
        typed_call!(
            crate::ai::FAMILY,
            0x008a_cf10,
            crate::ai::actor_life_state::set_ghost(e, crate::word_as(actor), crate::word_as(0u32))
        );
        if e.get(this, ReanimateEffect::pBody) != 0 {
            let body = e.get(this, ReanimateEffect::pBody);
            e.vcall(body, 0xe4, &args![1u32]);
        }
        typed_call!(
            crate::ai::FAMILY,
            0x0089_d900,
            crate::ai::actor_p3::actor_kill(
                e,
                crate::word_as(actor),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    } else if !e.vcall(actor, 0x22c, &args![0u32]).bool() {
        typed_call!(
            crate::ai::FAMILY,
            0x0089_d900,
            crate::ai::actor_p3::actor_kill(
                e,
                crate::word_as(actor),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
    let caster = caster_actor(e, base);
    if caster != 0 {
        typed_call!(
            crate::magic::FAMILY,
            0x0080_b9e0,
            crate::magic::command_effect::command_effect_cleanup_commanded_actor(
                e,
                crate::word_as(actor),
                crate::word_as(caster),
                crate::word_as(0u32)
            )
        );
    }
}

// Typed from 00827580
/// `ReanimateEffect::FinishInitLoadGame` (engine map; `thiscall`, `RET 4`:
/// the actor): `ActiveEffect::FinishInitLoadGame`, then, when the actor
/// has 3D (slot +0x1D0): its face animation's slot +0xD8 with (1, 1)
/// before the waking state (0x28) and (0, 0) from it,
/// `bhkWorld::SetMotion` (1, 1, 0, 1) before the standing state (0x1E),
/// and the `"Bip01 Spine2"` bone's body as `pBody` (slot +0xE4 with 4); a
/// missing bone prints the message at `0107c110`.
pub fn reanimate_effect_finish_init_load_game(
    e: &mut Engine,
    this: Ptr<ReanimateEffect>,
    actor: u32,
) {
    typed_call!(
        crate::magic::FAMILY,
        0x0080_5760,
        crate::magic::active_effect::active_effect_finish_init_load_game(
            e,
            crate::word_as(this),
            crate::word_as(actor)
        )
    );
    let node = e.vcall(actor, 0x1d0, &[]).u32();
    if node == 0 {
        return;
    }
    let face = typed_call!(
        crate::ai::FAMILY,
        0x008a_dcb0,
        crate::ai::actor_life_state::face_animation_data(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    if face != 0 {
        if e.get(this, ReanimateEffect::iState) < STATE_WAKING {
            e.vcall(face, 0xd8, &args![1u32, 1u32]);
        } else {
            e.vcall(face, 0xd8, &args![0u32, 0u32]);
        }
    }
    if e.get(this, ReanimateEffect::iState) < STATE_STANDING {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a350,
            crate::havok::display_streams::bhk_world_set_motion(
                e,
                crate::word_as(node),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
    }
    let bone = spine_bone(e, node);
    if bone == 0 {
        e.call(PRINT_005B5E40, &args![NO_BONE_LOAD_MESSAGE]);
        return;
    }
    take_body(e, this, bone);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0082_65b0,
            fn_008265b0(Ptr<ReanimateEffect>, u32, u32, u32) -> Ptr<ReanimateEffect>
        ),
        entry!(
            0x0082_66a0,
            reanimate_effect_copy(Ptr<ReanimateEffect>) -> u32
        ),
        entry!(0x0082_67b0, reanimate_effect_start(Ptr<ReanimateEffect>)),
        entry!(
            0x0082_6be0,
            reanimate_effect_update(Ptr<ReanimateEffect>, f32)
        ),
        entry!(0x0082_7230, reanimate_effect_finish(Ptr<ReanimateEffect>)),
        entry!(
            0x0082_7580,
            reanimate_effect_finish_init_load_game(Ptr<ReanimateEffect>, u32)
        ),
    ]
}
