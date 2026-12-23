use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `Actor` (Xbox PDB): the fields this file reads, at their PC offsets
    /// (Xbox PDB offset minus `0x10`). The PC size of the class is not known
    /// here; the declared size only has to cover the fields.
    pub struct Actor: 0x1b4 {
        /// `MobileObject::pCurrentProcess` (Xbox PDB `+0x78`): `BaseProcess*`.
        0x68 pCurrentProcess: Ptr,
        /// `MobileObject::bSpeakingDone` (Xbox PDB `+0x8c`).
        0x7c bSpeakingDone: u8,
        /// `MobileObject::bTalkingToPlayer` (Xbox PDB `+0x8d`).
        0x7d bTalkingToPlayer: u8,
        /// `MobileObject::bSoundFileDone` (Xbox PDB `+0x8f`).
        0x7f bSoundFileDone: u8,
        /// `MobileObject::bVoiceFileDone` (Xbox PDB `+0x90`).
        0x80 bVoiceFileDone: u8,
        /// `MobileObject::bUseEmotion` (Xbox PDB `+0x96`).
        0x86 bUseEmotion: u8,
        /// `Actor::pRagdollController` (Xbox PDB `+0xbc`).
        0xac pRagdollController: Ptr,
        /// `Actor::ePersuasionEmotion` (Xbox PDB `+0xc4`).
        0xb4 ePersuasionEmotion: u32,
        /// `Actor::bEVPBuffered` (Xbox PDB `+0x155`).
        0x145 bEVPBuffered: u8,
        /// `Actor::bResetAI` (Xbox PDB `+0x156`).
        0x146 bResetAI: u8,
        /// `Actor::pActorMover` (Xbox PDB `+0x1a0`).
        0x190 pActorMover: Ptr,
        /// `Actor::eCriticalStage` (Xbox PDB `+0x11c`).
        0x10c eCriticalStage: u32,
    }
}

/// The player character (`011dea3c` holds the pointer).
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;

// Typed from 008a8dd0
/// `Actor::ShouldUseAmmo`, with the script extender's own answer first when it replaces this function.
pub fn actor_should_use_ammo(e: &mut Engine, this: Ptr<Actor>, weapon: u32) -> bool {
    if e.hook_users(engine_core::extend::Hook::RemoveAmmo) != 0 {
        if let Some(answer) = e.site(0x008a_8dd0, &[this.addr(), weapon]) {
            return answer != 0;
        }
    }
    if this.addr() == e.global::<u32>(PLAYER_CHARACTER) {
        return true;
    }
    if weapon != 0 {
        if typed_call!(
            crate::ai::FAMILY,
            0x008a_8e30,
            crate::ai::actor_ammo::weapon_flag_2(e, crate::word_as(weapon))
        )
        .into_ret()
        .bool()
        {
            return true;
        }
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_bcf0,
            crate::forms::fields::test_bit_7_at_100(e, crate::word_as(weapon))
        )
        .into_ret()
        .bool()
        {
            return false;
        }
        if typed_call!(
            crate::ai::FAMILY,
            0x0056_6950,
            crate::ai::movement::is_player_teammate(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
        {
            return true;
        }
    }
    false
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x008a_8dd0,
        actor_should_use_ammo(Ptr<Actor>, u32) -> bool
    )]
}
