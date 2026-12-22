//! `Projectile` (its Xbox PDB source unit), the whole projectile unit: every function from
//! `009bb970` to `009c6440` in `FalloutNV.exe` 1.4.0.525, over the translation in
//! `engine-fallout-ai`'s `projectile`.
//!
//! **Threads and floats.** Projectiles run on main and on the AI threads, so the family's row is
//! [`Threads::Both`](engine_core::typed::Threads::Both) and the tests compare under both control
//! words. Floats are moved, compared or a single x87 step; where the exe keeps a partial result the
//! code uses the same x87 helpers as the translation, and a value stored to a float is rounded as
//! the exe stores it.

// `!(a < b)` mirrors the exe's x87 flag tests, which are true for NaN.
#![allow(clippy::neg_cmp_op_on_partial_ord)]
// The functions are the exe's, with its argument counts.
#![allow(clippy::too_many_arguments)]

use super::FAMILY;
use crate::image;
use crate::native::to_float;
use engine_core::abi::RetVal;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_step;
use engine_core::x87::{
    fistp_chop64, x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits,
    x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

// ---------------------------------------------------------------------------
// Layout

image! {
    /// `Projectile` (Xbox PDB): a `MobileObject` (0x88 bytes on PC) and its own fields at the PC
    /// offsets the constructors write. Its last field (`fSoundDist`) ends at +0x150.
    pub struct Projectile / ProjectileImage: 0x150 {
        0x000 padding_000: [u8; 0x68],
        /// `MobileObject::pCurrentProcess` (Xbox PDB).
        0x068 pCurrentProcess: u32,
        0x06c padding_06c: [u8; 0x24],
        /// `bImpactProcessed` (Xbox PDB).
        0x090 bImpactProcessed: bool,
        0x091 padding_091: [u8; 0x37],
        /// `iFlags` (Xbox PDB), tested by `00444d00`.
        0x0C8 iFlags: u32,
        /// `fPower` (Xbox PDB).
        0x0CC fPower: f32,
        /// `fSpeedMult` (Xbox PDB).
        0x0D0 fSpeedMult: f32,
        /// `fRange` (Xbox PDB).
        0x0D4 fRange: f32,
        /// `fAge` (Xbox PDB).
        0x0D8 fAge: f32,
        /// `fDamage` (Xbox PDB).
        0x0DC fDamage: f32,
        /// `fAlpha` (Xbox PDB).
        0x0E0 fAlpha: f32,
        /// `fExplosionTimer` (Xbox PDB).
        0x0E4 fExplosionTimer: f32,
        /// `fBlinkTimer` (Xbox PDB).
        0x0E8 fBlinkTimer: f32,
        /// `fSpreadHeading` (Xbox PDB).
        0x0EC fSpreadHeading: f32,
        /// `fSpreadLooking` (Xbox PDB).
        0x0F0 fSpreadLooking: f32,
        /// `fWeaponCondition` (Xbox PDB).
        0x0F4 fWeaponCondition: f32,
        /// `pWeaponSource` (Xbox PDB): `TESObjectWEAP*`.
        0x0F8 pWeaponSource: u32,
        /// `pShooter` (Xbox PDB): `TESObjectREFR*`.
        0x0FC pShooter: u32,
        /// `pDesiredTarget` (Xbox PDB): `TESObjectREFR*`.
        0x100 pDesiredTarget: u32,
        0x104 padding_104: [u8; 0x0c],
        /// `fDistanceMoved` (Xbox PDB).
        0x110 fDistanceMoved: f32,
        0x114 padding_114: [u8; 4],
        /// `bSendAlarm` (Xbox PDB).
        0x118 bSendAlarm: bool,
        0x119 padding_119: [u8; 0x0b],
        /// `fDecalSize` (Xbox PDB).
        0x124 fDecalSize: f32,
        0x128 padding_128: [u8; 0x18],
        /// `pTarget` (Xbox PDB): `ProjectileTarget*`.
        0x140 pTarget: u32,
        /// `pSecondaryItemChange` (Xbox PDB): `ItemChange*`.
        0x144 pSecondaryItemChange: u32,
        /// `bSoundFired` (Xbox PDB).
        0x148 bSoundFired: bool,
        0x149 padding_149: [u8; 3],
        /// `fSoundDist` (Xbox PDB).
        0x14C fSoundDist: f32,
    }

    /// `Projectile::ImpactData` (Xbox PDB), 0x30 bytes.
    pub struct ImpactData / ImpactDataImage: 0x30 {
        /// `pCollidee` (Xbox PDB): `TESObjectREFR*`.
        0x00 pCollidee: u32,
        /// `kLocation` (Xbox PDB): `NiPoint3`, x.
        0x04 kLocationX: f32,
        0x08 padding_08: [u8; 8],
        /// `kNormal` (Xbox PDB): `NiPoint3`, x.
        0x10 kNormalX: f32,
        0x14 padding_14: [u8; 8],
        /// `pTargetWorldObject` (Xbox PDB): `hkpWorldObject*`.
        0x1C pTargetWorldObject: u32,
        /// `eMaterial` (Xbox PDB).
        0x20 eMaterial: u32,
        /// `eDamageLimb` (Xbox PDB).
        0x24 eDamageLimb: u32,
        /// `bProcessed` (Xbox PDB).
        0x28 bProcessed: bool,
        /// `bDoDamage` (Xbox PDB).
        0x29 bDoDamage: bool,
        /// `sTargetWorldObjectCount` (Xbox PDB).
        0x2A sTargetWorldObjectCount: i16,
        /// `sTargetWorldObjectIndex` (Xbox PDB).
        0x2C sTargetWorldObjectIndex: i16,
        0x2E padding_2e: [u8; 2],
    }
}

/// `ImpactList` (Xbox PDB): `BSSimpleList<Projectile::ImpactData*>` at +0x88.
const IMPACT_LIST: u32 = 0x88;
/// `kFollowOffset` (Xbox PDB): `NiTransform` (0x34 bytes on PC) at +0x94.
const FOLLOW_OFFSET: u32 = 0x94;
/// `MovementDirection` (Xbox PDB): `NiPoint3` at +0x104.
const MOVEMENT_DIRECTION: u32 = 0x104;
/// `spLight` (Xbox PDB): `NiPointer<NiLight>` at +0x114.
const LIGHT: u32 = 0x114;
/// `spPickCache` (Xbox PDB): `NiPointer<ProjectilePickCache>` at +0x11C.
const PICK_CACHE: u32 = 0x11C;
/// `spActorCause` (Xbox PDB): `NiPointer<ActorCause>` at +0x120.
const ACTOR_CAUSE: u32 = 0x120;
/// `sndHandle` (Xbox PDB): `BSSoundHandle` (0xC bytes) at +0x128.
const SOUND_HANDLE: u32 = 0x128;
/// `sndCountdown` (Xbox PDB): `BSSoundHandle` at +0x134.
const COUNTDOWN_SOUND: u32 = 0x134;

/// `TESObjectREFR` rotation (`data` +4, PC +0x24): x, y (+0x28), z (+0x2C).
const REFR_ANGLE_X: u32 = 0x24;
const REFR_ANGLE_Z: u32 = 0x2C;
/// `TESObjectREFR` position (`data` +0x10, PC +0x30).
const REFR_POSITION: u32 = 0x30;

/// The projectile's primary vtable and the `TESChildCell` base's vtable.
const VTABLE: u32 = 0x0109_00dc;
const CHILD_CELL_VTABLE: u32 = 0x0109_00d0;

/// The thread-unsafe "copy of a `NiPoint3`" pattern: three words.
const NI_POINT3_SIZE: u32 = 0xC;

/// `PlayerCharacter*` singleton.
const PLAYER: u32 = 0x011d_ea3c;
/// `TES*` singleton.
const TES: u32 = 0x011d_ea10;
/// The `VATS` singleton (object at this address).
const VATS: u32 = 0x011f_2250;
/// `ProcessLists` singleton (object at this address).
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// A global `NiPoint3` the constructors copy into `MovementDirection`.
const ZERO_POINT: u32 = 0x011f_426c;
/// `FLT_MAX` (`float`): the initial `fExplosionTimer`.
const FLOAT_MAX: u32 = 0x0101_6970;
/// `10000.0` (`float`): the initial `fSoundDist`.
const INITIAL_SOUND_DISTANCE: u32 = 0x0102_2958;
/// `double` multiplier of the damage when the weapon's mod effect 0xC is active.
const MOD_DAMAGE_SCALE: u32 = 0x0105_1678;

/// Settings read through [`SETTING_VALUE`].
const SETTING_ROCKIT_DAMAGE: u32 = 0x011c_ed70;
const SETTING_ROCKIT_WEIGHT: u32 = 0x011c_f6b4;
const SETTING_EXPLOSION_TIMER: u32 = 0x011c_e6cc;
const SETTING_ALARM_DISTANCE: u32 = 0x011c_ed88;
/// `bool` settings read through [`BOOL_SETTING_VALUE`].
const SETTING_DEBUG_VATS_TARGETING: u32 = 0x011f_20b8;
const SETTING_DEBUG_IMPACTS: u32 = 0x011f_20ec;
/// `float` setting: lifetime of the debug objects (`TES::AddTempDebugObject`).
const SETTING_DEBUG_OBJECT_TIME: u32 = 0x011f_210c;

fn test_flags(e: &mut Engine, this: Ptr<Projectile>, mask: u32) -> bool {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_4d00,
        crate::cell_refs::methods::modelloader_get_offset_2(
            e,
            crate::word_as(this),
            crate::word_as(mask)
        )
    )
}

fn set_flags(e: &mut Engine, this: Ptr<Projectile>, mask: u32, set: bool) {
    typed_call!(crate::scripts::FAMILY, 0x005d_e0a0, crate::scripts::methods::tesscriptfunctions_clear_offset_2(e, crate::word_as(this), crate::word_as(mask), crate::word_as(set)); words this, mask, set);
}

/// `IsActor` (virtual +0x100).
fn is_actor(e: &mut Engine, object: u32) -> bool {
    e.vcall(object, 0x100, &args![]).bool()
}

/// The `float` a setting holds, through `FLD`/`FSTP` (quieted).
fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    x87_quiet(e.mem.f32(value))
}

fn bool_setting(e: &mut Engine, setting: u32) -> bool {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    );
    e.mem.u8(value) != 0
}

fn allocate(e: &mut Engine, size: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr()
}

fn copy_point(e: &mut Engine, destination: u32, source: u32) {
    for offset in [0, 4, 8] {
        let word = e.mem.u32(source + offset);
        e.mem.set_u32(destination + offset, word);
    }
}

pub(super) fn point_words(e: &Engine, point: u32) -> [u32; 3] {
    [e.mem.u32(point), e.mem.u32(point + 4), e.mem.u32(point + 8)]
}

pub(crate) fn float_global(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.global::<f32>(address))
}

/// A word's low byte (a byte argument).
#[allow(clippy::cast_possible_truncation)]
fn low_byte(word: u32) -> u8 {
    word as u8
}

// Typed from 009c3d90
pub fn fn_009c3d90(e: &mut Engine, this: Ptr<Projectile>) {
    if e.vcall(this.addr(), 0x1d0, &args![]).u32() == 0 {
        return;
    }
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004f_d380,
        crate::cell_refs::records::tes_world_space_get_parent_world_simple(e, crate::word_as(base))
    )
    .addr()
        == 0
    {
        return;
    }
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) {
        return;
    }
    let light_base = e.vcall(this.addr(), 0x1d0, &args![]).u32();
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let light = typed_call!(
        crate::cell_refs::FAMILY,
        0x004f_d380,
        crate::cell_refs::records::tes_world_space_get_parent_world_simple(e, crate::word_as(base))
    )
    .addr();
    let dynamic = typed_call!(
        crate::forms::FAMILY,
        0x0050_d810,
        crate::forms::lights::generate(e, Ptr::new(light), this.addr(), light_base, false)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr() + LIGHT),
            crate::word_as(dynamic)
        )
    );
}

// Typed from 009c3e10
pub fn fn_009c3e10(e: &mut Engine, this: Ptr<Projectile>) {
    let slot = this.addr() + LIGHT;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) == 0 {
        return;
    }
    let light = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
    let scene = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_eed0,
        crate::scene_node::lists::remove_light(e, crate::word_as(scene), crate::word_as(light))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(slot), engine_core::Ptr::new(0))
    );
}

/// The projectile's start in the world (`009bda10`) at `0x9BDC92`: its light made (`009c3d90`, by address). JIP LN
/// NVSE's G95 (group GK's row and handler, a fix row: the call becomes `AddProjectileLightHook`) answers the seam
/// with the projectile and makes one of JIP's point lights instead; one load while JIP's fixes are not in.
fn make_light(e: &mut Engine, this: Ptr<Projectile>) {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(0x009b_dc92, &[this.addr()]).is_some()
    {
        return;
    }
    typed_call!(FAMILY, 0x009c_3d90, fn_009c3d90(e, this));
}

/// The projectile's destructor (`009bc470`) at `0x9BC6D9`: its light removed (`009c3e10`, by address). JIP LN
/// NVSE's G95 (group GK's row and handler, a fix row: the call becomes `RemoveProjectileLightHook`) answers the seam
/// with the projectile and takes JIP's light off its node instead; one load while JIP's fixes are not in.
fn remove_light(e: &mut Engine, this: Ptr<Projectile>) {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(0x009b_c6d9, &[this.addr()]).is_some()
    {
        return;
    }
    typed_call!(FAMILY, 0x009c_3e10, fn_009c3e10(e, this));
}

// Typed from 009c3e60
pub fn fn_009c3e60(e: &mut Engine, this: Ptr<Projectile>) {
    let slot = this.addr() + LIGHT;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) == 0
        || !test_flags(e, this, 0x20)
    {
        return;
    }
    let alpha = x87_quiet_bits(e.mem.u32(this.addr() + 0xe0));
    let capped = f64::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0040_ebd0,
        crate::draw_f::helpers::float_min(e, 1.0f32, crate::word_as(alpha))
    ));
    let capped = x87_store32(capped);
    let clamped = f64::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, 0.0f32, crate::word_as(capped))
    ));
    let clamped = x87_store32(clamped);
    let light = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
    typed_call!(
        crate::forms::FAMILY,
        0x0050_dd20,
        crate::forms::methods::update_after_change(
            e,
            crate::word_as(light),
            crate::word_as(clamped)
        )
    );
}

/// The blend setting (`011ce1d0`).
const BLEND_SETTING: u32 = 0x011c_e1d0;

// Typed from 009c3f50
pub fn fn_009c3f50(e: &mut Engine, value: f32, mix: f32, scale: f32) -> f32 {
    let mixed = x87_mul(x87_load32(value.to_bits()), x87_m32(mix.to_bits()));
    let rest = x87_sub(1.0, x87_load32(mix.to_bits()));
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(BLEND_SETTING))
    );
    let setting = x87_load32(e.mem.u32(setting));
    let blended = x87_add(x87_mul(setting, rest), mixed);
    let result = x87_store32(x87_mul(blended, x87_m32(scale.to_bits())));
    f32::from_bits(x87_quiet_bits(result))
}

// Typed from 009c4e60
pub fn fn_009c4e60(
    e: &mut Engine,
    this: Ptr<Projectile>,
    x: u32,
    y: u32,
    z: u32,
    add_distance: bool,
) {
    let direction = this.addr() + MOVEMENT_DIRECTION;
    e.mem.set_u32(direction, x);
    e.mem.set_u32(direction + 4, y);
    e.mem.set_u32(direction + 8, z);
    if add_distance {
        let length = f64::from(typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7910,
            crate::cell_refs::tes::ni_point3_unitize_get_length(e, crate::word_as(direction))
        ));
        let moved = this.addr() + 0x110;
        let total = x87_add(length, x87_m32(e.mem.u32(moved)));
        e.mem.set_u32(moved, x87_store32(total));
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(direction))
        );
    }
}

// Typed from 009c4f90
pub fn projectile_stop_countdown_sound(e: &mut Engine, this: Ptr<Projectile>) {
    let handle = this.addr() + COUNTDOWN_SOUND;
    if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8ce0,
        crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
    ))
    .bool()
    {
        return;
    }
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_88f0,
        crate::bs_audio::handle::stop(e, crate::word_as(handle))
    );
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8ce0,
        crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
    ))
    .bool()
    {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8d10,
            crate::bs_audio::handle::release(e, crate::word_as(handle))
        );
    }
}

// Typed from 009c4da0
pub fn fn_009c4da0(e: &mut Engine, this: Ptr<Projectile>) {
    let list = this.addr() + IMPACT_LIST;
    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let head = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let impact = e.mem.u32(head);
        if impact != 0 {
            typed_call!(
                super::FAMILY,
                0x009b_3490,
                super::run_009b30b0::havok_object_scalar_deleting_destructor(
                    e,
                    crate::word_as(impact),
                    1u32
                )
            );
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f780,
        crate::extra_data::arrays::actor_cause_assign(
            e,
            crate::word_as(this.addr() + ACTOR_CAUSE),
            0u32
        )
    );
    if typed_call!(
        super::FAMILY,
        0x008d_8b80,
        super::fields::middle_high_process_get_current_furniture(e, crate::word_as(this))
    )
    .addr()
        != 0
    {
        let target = typed_call!(
            super::FAMILY,
            0x008d_8b80,
            super::fields::middle_high_process_get_current_furniture(e, crate::word_as(this))
        )
        .addr();
        if target != 0 {
            typed_call!(FAMILY, 0x009b_c890, fn_009bc890(e, Ptr::new(target), 1));
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0081_26e0,
            crate::dispatch::lifecycle::set_field_140(e, crate::word_as(this), 0u32)
        );
    }
}

// Typed from 009c5af0
pub fn projectile_pick_auto_water(
    e: &mut Engine,
    this: Ptr<Projectile>,
    pick: Ptr,
    fraction: Ptr,
) -> bool {
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    if cell == 0
        || !typed_call!(
            crate::scene::FAMILY,
            0x0045_18e0,
            crate::scene::frame::cell_has_water(e, crate::word_as(cell))
        )
    {
        return false;
    }
    let height = x87_store32(typed_call!(crate::cell_refs::FAMILY, 0x0054_71e0, crate::cell_refs::reference_updates::tes_object_cell_get_water_height(e, crate::word_as(cell)); registers cell).f64());
    e.with_stack(0x24, |e, frame| {
        let start = frame.addr();
        let end = start + 0xc;
        let difference = start + 0x18;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, start));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_85f0,
            crate::cell_refs::tes_p2::fn_004585f0(e, crate::word_as(pick), crate::word_as(start))
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, end));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_87f0,
            crate::cell_refs::tes_p2::fn_004587f0(e, crate::word_as(pick), crate::word_as(end))
        );
        let level = x87_load32(height);
        if !(level < x87_load32(e.mem.u32(start + 8))) {
            return false;
        }
        let end_z = x87_load32(e.mem.u32(end + 8));
        if !(level >= end_z) {
            return false;
        }
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(end),
                crate::word_as(difference),
                crate::word_as(start)
            )
        );
        let drop = x87_store32(x87_sub(level, x87_m32(e.mem.u32(start + 8))));
        let ratio = x87_div(x87_load32(drop), x87_m32(e.mem.u32(difference + 8)));
        e.mem.set_u32(fraction.addr(), x87_store32(ratio));
        true
    })
}

// Typed from 009c40c0
pub fn projectile_check_shot_behind_wall(e: &mut Engine, this: Ptr<Projectile>) -> bool {
    let player = e.global::<u32>(PLAYER);
    if e.get(this, Projectile::pShooter) != player {
        return false;
    }
    // The exe's locals from its aligned `EBP`: at(k) is `EBP - k`.
    e.with_stack(0x450, |e, frame| {
        let at = |k: u32| frame.addr() + 0x450 - k;
        let pick = at(0xd0);
        let eye = at(0xdc);
        let position = at(0xe8);
        let ray = at(0xf4);
        let filter = at(0x114);
        let collector = at(0x440);
        let distance = at(0x44c);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3c20,
            crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(pick))
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, eye));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, ray));
        let own = e.vcall(this.addr(), 0x1f4, &args![]).u32();
        copy_point(e, position, own);
        let player = e.global::<u32>(PLAYER);
        let theirs = e.vcall(player, 0x1f4, &args![]).u32();
        copy_point(e, eye, theirs);
        let player = e.global::<u32>(PLAYER);
        let height = f64::from(typed_call!(
            crate::main_unit::FAMILY,
            0x0070_c3b0,
            crate::main_unit::records::get_player_character_f_eye_height(e, crate::word_as(player))
        ));
        let player = e.global::<u32>(PLAYER);
        let scale = f64::from(typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7400,
            crate::cell_refs::refr_ownership::scale(e, crate::word_as(player))
        ));
        let raised = x87_add(x87_mul(scale, height), x87_m32(e.mem.u32(eye + 8)));
        e.mem.set_u32(eye + 8, x87_store32(raised));
        let difference = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(position),
                crate::word_as(at(0x10c)),
                crate::word_as(eye)
            )
        )
        .addr();
        copy_point(e, ray, difference);
        let controller = typed_call!(
            super::FAMILY,
            0x0093_06d0,
            super::mobile_object::char_controller(e, crate::word_as(this))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, crate::word_as(filter), 0u32)
        );
        let source = if controller != 0 {
            engine_core::typed_call!(
                crate::main_unit::FAMILY,
                0x0070_c440,
                crate::main_unit::activate_pick::fn_0070c440(
                    e,
                    crate::word_as(controller),
                    crate::word_as(at(0x118))
                )
            )
            .addr()
        } else {
            let player = e.global::<u32>(PLAYER);
            typed_call!(
                super::FAMILY,
                0x0093_1ed0,
                super::movement::controller_word(
                    e,
                    crate::word_as(player),
                    crate::word_as(at(0x11c))
                )
            )
        };
        let value = e.mem.u32(source);
        e.mem.set_u32(filter, value);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_39f0,
            crate::cell_refs::methods::bgsdecalmanager_set_mask(e, crate::word_as(filter), 6u32)
        );
        let filter_word = e.mem.u32(filter);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f70,
            crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
                e,
                crate::word_as(pick),
                crate::word_as(filter_word)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3da0,
            crate::cell_refs::decal_picks::fn_004a3da0(
                e,
                crate::word_as(pick),
                crate::word_as(eye)
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x007f_68a0,
            crate::interface::framed::vatsmenu_invoke_convert_4_a3_e00(
                e,
                crate::word_as(pick),
                crate::word_as(ray)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a70,
            crate::cell_refs::operations::bgsdecalmanager_construct(e, crate::word_as(collector))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3fb0,
            crate::cell_refs::lifecycle::clear_p_all_collector(
                e,
                crate::word_as(pick),
                crate::word_as(collector)
            )
        );
        let player = e.global::<u32>(PLAYER);
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        );
        let world = typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        );
        let mut hit = e.vcall(world, 0xc8, &args![pick]).u8();
        let far = x87_quiet_bits(e.global::<u32>(FLOAT_MAX));
        e.mem.set_u32(distance, far);
        let water = typed_call!(
            FAMILY,
            0x009c_5af0,
            projectile_pick_auto_water(e, this, Ptr::new(pick), Ptr::new(distance))
        );
        hit |= u8::from(water);
        if hit != 0 {
            let base = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            );
            let fraction = x87_quiet_bits(e.mem.u32(distance));
            let confirmed = typed_call!(
                FAMILY,
                0x009c_0d80,
                fn_009c0d80(
                    e,
                    Ptr::new(pick),
                    this,
                    base,
                    0,
                    1,
                    f32::from_bits(fraction),
                )
            );
            hit = u8::from(confirmed != 0);
        }
        if hit != 0 {
            typed_call!(
                super::FAMILY,
                0x0097_95c0,
                super::methods::set_offset(e, crate::word_as(this), 0.0f32)
            );
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3bc0,
            crate::cell_refs::operations::bgsdecalmanager_destruct_2(e, crate::word_as(collector))
        );
        hit != 0
    })
}

// Typed from 009c45d0
pub fn projectile_change_process_level(e: &mut Engine, this: Ptr<Projectile>) -> bool {
    let object = this.addr();
    let process = e.get(this, Projectile::pCurrentProcess);
    let current = if process != 0 {
        typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process))
    } else {
        3
    };
    let mut wanted = 3u32;
    let middle = e.vcall(object, 0x324, &args![]).bool();
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    let wants_processing = e.vcall(object, 0x1d0, &args![]).u32() != 0 || {
        let list = e.global::<u32>(0x011c_3b3c);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_5750,
            crate::cell_refs::reference_queries::model_loader_has_queued_reference(
                e,
                crate::word_as(list),
                crate::word_as(this)
            )
        ) != 0
    };
    if wants_processing {
        let tes = e.global::<u32>(TES);
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_11e0,
            crate::cell_refs::attach::is_cell_loaded(
                e,
                crate::word_as(tes),
                crate::word_as(cell),
                1u8
            )
        ) {
            wanted = 0;
        } else if middle {
            let tes = e.global::<u32>(TES);
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_11e0,
                crate::cell_refs::attach::is_cell_loaded(
                    e,
                    crate::word_as(tes),
                    crate::word_as(cell),
                    0u8
                )
            ) {
                wanted = 1;
            }
        }
    }
    if current == wanted {
        return true;
    }
    match wanted {
        0 => {
            e.vcall(object, 0x240, &args![]);
            true
        }
        1 => {
            e.vcall(object, 0x24c, &args![]);
            true
        }
        _ => {
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
            let handler = e.global::<u32>(0x011c_3f2c);
            if typed_call!(
                crate::save::FAMILY,
                0x0046_9860,
                crate::save::refs::is_created_id(
                    e,
                    crate::word_as(handler),
                    crate::word_as(form_id)
                )
            ) {
                if middle {
                    let save_load = e.global::<u32>(0x011d_df38);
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
                e.vcall(object, 0xc4, &args![1u32]);
                return false;
            }
            let process = e.get(this, Projectile::pCurrentProcess);
            let level = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_fbf0,
                crate::dispatch::refs::lock(e, engine_core::Ptr::new(0x011f_11a0), 0u32)
            );
            typed_call!(
                super::FAMILY,
                0x0096_d470,
                super::process_lists::remove_reference(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(this),
                    crate::word_as(level)
                )
            );
            let process = e.get(this, Projectile::pCurrentProcess);
            if process != 0 {
                e.vcall(process, 0, &args![1u32]);
            }
            e.set(this, Projectile::pCurrentProcess, 0);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_fba0,
                crate::dispatch::refs::unlock(e, engine_core::Ptr::new(0x011f_11a0))
            );
            e.vcall(object, 0x2a0, &args![]);
            e.vcall(object, 0x2fc, &args![]);
            true
        }
    }
}

// Typed from 009c3ee0
pub fn fn_009c3ee0(e: &mut Engine, this: Ptr<Projectile>, collidee: u32) -> u32 {
    let mut found = 0;
    let mut node = this.addr() + IMPACT_LIST;
    while found == 0
        && node != 0
        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
    {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let data = e.mem.u32(item);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if e.mem.u32(data) == collidee {
            found = data;
        }
    }
    found
}

// Typed from 009c3f90
pub fn fn_009c3f90(
    e: &mut Engine,
    out: u32,
    count: i32,
    center_x: f32,
    center_y: f32,
    center_z: f32,
    a: f32,
    b: f32,
    radius: f32,
    length: f32,
    phase: f32,
) {
    let (a, b, radius, length, phase) = (
        a.to_bits(),
        b.to_bits(),
        radius.to_bits(),
        length.to_bits(),
        phase.to_bits(),
    );
    e.with_stack(0x58, |e, frame| {
        let ebp = frame.addr() + 0x58;
        let center = ebp - 0x50;
        e.mem.set_u32(center, center_x.to_bits());
        e.mem.set_u32(center + 4, center_y.to_bits());
        e.mem.set_u32(center + 8, center_z.to_bits());
        let mut index = 0i32;
        while index < count {
            let turn = x87_div(f64::from(index), f64::from(count));
            let turn = x87_mul(turn, e.global::<f64>(0x0101_ff48));
            let angle = x87_store32(x87_add(turn, x87_m32(phase)));
            let cosine = typed_call!(crate::cell_refs::FAMILY, 0x004e_44b0, crate::cell_refs::operations::teswater_query_3(e, crate::word_as(x87_quiet_bits(angle))); registers x87_quiet_bits(angle)).f64();
            let p = x87_store32(x87_add(x87_mul(cosine, x87_m32(radius)), x87_m32(b)));
            let sine = typed_call!(crate::cell_refs::FAMILY, 0x004e_4470, crate::cell_refs::operations::teswater_query_2(e, crate::word_as(x87_quiet_bits(angle))); registers x87_quiet_bits(angle)).f64();
            let q = x87_store32(x87_add(x87_mul(sine, x87_m32(radius)), x87_m32(a)));
            let sin_p = x87_store32(typed_call!(crate::cell_refs::FAMILY, 0x004e_4470, crate::cell_refs::operations::teswater_query_2(e, crate::word_as(x87_quiet_bits(p))); registers x87_quiet_bits(p)).f64());
            let cos_p = x87_store32(typed_call!(crate::cell_refs::FAMILY, 0x004e_44b0, crate::cell_refs::operations::teswater_query_3(e, crate::word_as(x87_quiet_bits(p))); registers x87_quiet_bits(p)).f64());
            let sin_q = x87_store32(typed_call!(crate::cell_refs::FAMILY, 0x004e_4470, crate::cell_refs::operations::teswater_query_2(e, crate::word_as(x87_quiet_bits(q))); registers x87_quiet_bits(q)).f64());
            let cos_q = x87_store32(typed_call!(crate::cell_refs::FAMILY, 0x004e_44b0, crate::cell_refs::operations::teswater_query_3(e, crate::word_as(x87_quiet_bits(q))); registers x87_quiet_bits(q)).f64());
            let z = x87_store32(-x87_load32(cos_p));
            let y = x87_store32(x87_mul(x87_load32(sin_q), x87_m32(sin_p)));
            let x = x87_store32(x87_mul(x87_load32(cos_q), x87_m32(sin_p)));
            let direction = ebp - 0x20;
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, direction, x87_quiet_bits(x), x87_quiet_bits(y), z)
            );
            let scaled = typed_call!(
                crate::dispatch::FAMILY,
                0x0045_bb20,
                crate::dispatch::math::times(
                    e,
                    crate::word_as(direction),
                    crate::word_as(ebp - 0x38),
                    crate::word_as(x87_quiet_bits(length))
                )
            )
            .addr();
            let point = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(center),
                    crate::word_as(ebp - 0x44),
                    crate::word_as(scaled)
                )
            )
            .addr();
            let slot = out.wrapping_add((index as u32).wrapping_mul(0xc));
            copy_point(e, slot, point);
            index += 1;
        }
    });
}

// Typed from 009c43e0
pub fn fn_009c43e0(e: &mut Engine, this: Ptr<Projectile>, target: u32, silent: u32) -> bool {
    let silent = low_byte(silent);
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x004f_df20,
        crate::dispatch::forward::bgsprojectile_forward_flags_test(e, crate::word_as(base))
    ) {
        return false;
    }
    if test_flags(e, this, 0x200) {
        return false;
    }
    typed_call!(
        FAMILY,
        0x009c_4f90,
        projectile_stop_countdown_sound(e, this)
    );
    if silent == 0 {
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        let sound = typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(base))
        )
        .addr();
        if sound != 0 {
            e.with_stack(0xc, |e, handle| {
                let file = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0051_1840,
                    crate::dispatch::forward::forward_to_member_get_location_name(
                        e,
                        crate::word_as(sound)
                    )
                );
                let audio = typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3a70,
                    crate::game_update::readers::audio(e)
                );
                typed_call!(
                    crate::audio::FAMILY,
                    0x00ad_7480,
                    crate::audio::bsaudio::bs_audio_get_sound_handle_by_filename(
                        e,
                        crate::word_as(audio),
                        crate::word_as(handle),
                        crate::word_as(file),
                        0x4102u32,
                        crate::word_as(sound)
                    )
                );
                let position = e.vcall(this.addr(), 0x1f4, &args![]).u32();
                typed_call!(
                    crate::magic::FAMILY,
                    0x0068_a7d0,
                    crate::magic::methods::bstempeffectparticle_invoke_bs_sound_handle_set_position(
                        e,
                        crate::word_as(handle),
                        crate::word_as(position)
                    )
                );
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8830,
                    crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3710,
                    crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
                );
            });
        }
    }
    set_flags(e, this, 0x200, true);
    let mut actor = 0;
    let mut owner = 0;
    let shooter = e.get(this, Projectile::pShooter);
    if shooter != 0 && is_actor(e, shooter) {
        actor = e.get(this, Projectile::pShooter);
    } else {
        let form = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(this))
        );
        if form != 0
            && u32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
            )) == 8
        {
            owner = form;
        }
    }
    if silent == 0 {
        let timer = e.mem.u32(this.addr() + 0xe4);
        // `FCOMP` with the `double` `FLT_MAX`, `TEST AH,0x44`/`JP`.
        let reacts = if x87_load32(timer) == e.global::<f64>(0x0102_31b0) {
            typed_call!(
                FAMILY,
                0x009c_3930,
                projectile_get_mine_reacts_to_target(e, this, target, actor, owner)
            )
        } else {
            true
        };
        if reacts {
            typed_call!(
                crate::forms::FAMILY,
                0x004d_5c60,
                crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(0xbu32))
            );
            let value = typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(e, engine_core::Ptr::new(0x011c_ecdc))
            );
            if e.mem.i32(value) > 0 {
                let value = typed_call!(
                    crate::multibound::FAMILY,
                    0x0043_d4d0,
                    crate::multibound::getters::setting_value(
                        e,
                        engine_core::Ptr::new(0x011c_ecdc)
                    )
                );
                let amount = e.mem.u32(value);
                let player = e.global::<u32>(PLAYER);
                e.vcall(player, 0x488, &args![amount]);
            }
        }
    }
    true
}

/// The process change [`fn_009c47d0`] .. [`fn_009c4b60`] share: under the
/// process-lists lock, the old process's level change is reported
/// (`0096d470(this, 0045cd60(old))`), a new process of `size` bytes is
/// built by `constructor` (null when the allocation failed), copies the old
/// one (its virtual +4), the old one is deleted (its virtual +0(1)), and the
/// new one (`+0x68`) is registered at `level` (`0096d450(this, level, 0, 0,
/// 0)`).
fn change_process(e: &mut Engine, this: Ptr<Projectile>, size: u32, constructor: u32, level: u32) {
    let base = this.addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fbf0,
        crate::dispatch::refs::lock(e, crate::word_as(PROCESS_LOCK), 0u32)
    );
    let old = e.mem.u32(base + 0x68);
    if old != 0 {
        let old_level = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, old));
        typed_call!(
            super::FAMILY,
            0x0096_d470,
            super::process_lists::remove_reference(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(this),
                crate::word_as(old_level)
            )
        );
    }
    let block = allocate(e, size);
    let process = if block != 0 {
        e.call(constructor, &args![block]).u32()
    } else {
        0
    };
    let old = e.mem.u32(base + 0x68);
    e.vcall(process, 4, &args![old]);
    let old = e.mem.u32(base + 0x68);
    if old != 0 {
        e.vcall(old, 0, &args![1u32]);
    }
    e.mem.set_u32(base + 0x68, process);
    typed_call!(
        super::FAMILY,
        0x0096_d450,
        super::process_lists::add_reference(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(this),
            crate::word_as(level),
            0u32,
            0u32,
            0u32
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fba0,
        crate::dispatch::refs::unlock(e, crate::word_as(PROCESS_LOCK))
    );
}

/// The process-lists lock (`011f11a0`): `0040fbf0(0)` takes it, `0040fba0`
/// leaves it.
const PROCESS_LOCK: u32 = 0x011f_11a0;

// Typed from 009c47d0
pub fn fn_009c47d0(e: &mut Engine, this: Ptr<Projectile>) -> bool {
    change_process(e, this, 0x46c, 0x008d_7510, 0);
    e.vcall(this.addr(), 0x1fc, &args![0u32]);
    let process = e.mem.u32(this.addr() + 0x68);
    e.vcall(process, 0x48, &args![]);
    true
}

// Typed from 009c4920
pub fn fn_009c4920(e: &mut Engine, this: Ptr<Projectile>) -> bool {
    change_process(e, this, 0x25c, 0x0091_3fe0, 1);
    true
}

// Typed from 009c4a40
pub fn fn_009c4a40(e: &mut Engine, this: Ptr<Projectile>) -> bool {
    change_process(e, this, 0xc8, 0x0092_c950, 2);
    true
}

// Typed from 009c4b60
pub fn fn_009c4b60(e: &mut Engine, this: Ptr<Projectile>) -> bool {
    change_process(e, this, 0xb4, 0x0090_6dc0, 3);
    true
}

// Typed from 009c4c80
pub fn fn_009c4c80(e: &mut Engine, this: Ptr<Projectile>, reference: u32) {
    if typed_call!(
        super::FAMILY,
        0x009b_4440,
        super::run_009b36f0::attached_reference(e, crate::word_as(this))
    ) == reference
    {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_0ba0,
            crate::extra_data::rooms::portal_set_second_room(e, crate::word_as(this), 0u32)
        );
        if test_flags(e, this, 0x400) {
            typed_call!(FAMILY, 0x009b_c8f0, fn_009bc8f0(e, this));
        }
    }
    let list = this.addr() + IMPACT_LIST;
    if !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let mut found = false;
        let mut node = list;
        while !found
            && node != 0
            && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
        {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let data = e.mem.u32(item);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            if e.mem.u32(data) == reference {
                typed_call!(FAMILY, 0x009b_c8f0, fn_009bc8f0(e, this));
                found = true;
            }
        }
    }
    if typed_call!(
        crate::setup::FAMILY,
        0x0087_4480,
        crate::setup::pass::word_fc(e, crate::word_as(this))
    ) == reference
    {
        typed_call!(FAMILY, 0x009b_c8f0, fn_009bc8f0(e, this));
    }
    if typed_call!(
        super::FAMILY,
        0x008d_8b80,
        super::fields::middle_high_process_get_current_furniture(e, crate::word_as(this))
    )
    .addr()
        != 0
    {
        let object = typed_call!(
            super::FAMILY,
            0x008d_8b80,
            super::fields::middle_high_process_get_current_furniture(e, crate::word_as(this))
        )
        .addr();
        if e.mem.u32(object) == reference {
            let object = typed_call!(
                super::FAMILY,
                0x008d_8b80,
                super::fields::middle_high_process_get_current_furniture(e, crate::word_as(this))
            )
            .addr();
            if object != 0 {
                typed_call!(FAMILY, 0x009b_c890, fn_009bc890(e, Ptr::new(object), 1));
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x0081_26e0,
                crate::dispatch::lifecycle::set_field_140(e, crate::word_as(this), 0u32)
            );
        }
    }
}

// Typed from 009c4ec0
pub fn projectile_start_countdown_sound(e: &mut Engine, this: Ptr<Projectile>) {
    let handle = this.addr() + COUNTDOWN_SOUND;
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8ce0,
        crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
    ))
    .bool()
    {
        return;
    }
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if typed_call!(
        crate::magic::FAMILY,
        0x0081_0fd0,
        crate::magic::magic_ball_projectile::fn_00810fd0(e, crate::word_as(base))
    ) == 0
    {
        return;
    }
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let sound = typed_call!(
        crate::magic::FAMILY,
        0x0081_0fd0,
        crate::magic::magic_ball_projectile::fn_00810fd0(e, crate::word_as(base))
    );
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
    e.with_stack(0xc, |e, temporary| {
        let played = e
            .call(
                0x0093_3150,
                &args![this, temporary, id, 0u32, 0x4000_0102u32, 1u32],
            )
            .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(handle),
                crate::word_as(played)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
    });
}

// Typed from 009c4ff0
pub fn projectile_save_game(e: &mut Engine, this: Ptr<Projectile>, buffer: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x0093_2880,
        super::mobile_object::save_game_ov2(e, crate::word_as(this), crate::word_as(buffer))
    );
    for offset in [0xc8u32, 0xcc, 0xd4, 0xd0, 0xd8, 0xdc, 0xe0, 0xe4, 0xe8] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + offset),
                4u32,
                0u32
            )
        );
    }
    for offset in [0xf8u32, 0xfc, 0x100] {
        let form = e.mem.u32(base + offset);
        typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(form), 0u32)
        );
    }
    for (offset, size) in [(0x104u32, 0xcu32), (0x110, 4), (0x118, 1), (0x124, 4)] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + offset),
                crate::word_as(size),
                0u32
            )
        );
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ee0,
        crate::save::savegame_buffer::bgs_save_game_buffer_save_data(
            e,
            crate::word_as(buffer),
            crate::word_as(base + FOLLOW_OFFSET),
            0x24u32,
            0u32
        )
    );
    for (offset, size) in [
        (0xb8u32, 0xcu32),
        (0xc4, 4),
        (0xec, 4),
        (0xf0, 4),
        (0xf4, 4),
    ] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + offset),
                crate::word_as(size),
                0u32
            )
        );
    }
    e.with_stack(8, |e, locals| {
        let cause = if typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base + ACTOR_CAUSE)
        ) != 0
        {
            let cause = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, base + ACTOR_CAUSE)
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(cause))
            )
        } else {
            u32::MAX
        };
        e.mem.set_u32(locals.addr() + 4, cause);
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(locals.addr() + 4),
                4u32,
                0u32
            )
        );
        let has_item = e.get(this, Projectile::pSecondaryItemChange) != 0;
        e.mem.set_u8(locals.addr() + 3, u8::from(has_item));
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(locals.addr() + 3),
                1u32,
                0u32
            )
        );
        if e.mem.u8(locals.addr() + 3) != 0 {
            let item = e.get(this, Projectile::pSecondaryItemChange);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_ed60,
                crate::forms::record_streams::item_change_save_game(
                    e,
                    crate::word_as(item),
                    crate::word_as(buffer)
                )
            );
        }
    });
    let mut count = 0u32;
    let block = typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    for data in impact_items(e, this) {
        if data != 0 {
            typed_call!(
                FAMILY,
                0x009b_b970,
                projectile_impact_data_save_game(e, Ptr::new(data), buffer)
            );
            count = count.wrapping_add(1);
        }
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(block)
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(base + 0x90),
            1u32,
            0u32
        )
    );
}

// Typed from 009c52f0
pub fn projectile_load_game(e: &mut Engine, this: Ptr<Projectile>, buffer: Ptr) {
    let base = this.addr();
    e.call(0x0093_2a00, &args![this, buffer]);
    for offset in [0xc8u32, 0xcc, 0xd4, 0xd0, 0xd8, 0xdc, 0xe0, 0xe4, 0xe8] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(base + offset),
                4u32
            )
        );
    }
    let form = typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    );
    let source = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(form))
    );
    let weapon = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(source),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_WEAP),
            0u32
        )
    );
    e.set(this, Projectile::pWeaponSource, weapon);
    typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(base + 0xfc)
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(base + 0x100)
        )
    );
    for (offset, size) in [(0x104u32, 0xcu32), (0x110, 4), (0x118, 1), (0x124, 4)] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(base + offset),
                crate::word_as(size)
            )
        );
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_4a20,
        crate::save::load_game_buffer::bgs_load_game_buffer_load_data(
            e,
            crate::word_as(buffer),
            crate::word_as(base + FOLLOW_OFFSET),
            0x24u32
        )
    );
    if i32::from(e.vcall(buffer.addr(), 0, &args![]).u8()) >= 0xd {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(base + 0xb8),
                0xcu32
            )
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(base + 0xc4),
                4u32
            )
        );
    }
    if i32::from(e.vcall(buffer.addr(), 0, &args![]).u8()) >= 8 {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(base + 0xec),
                4u32
            )
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(base + 0xf0),
                4u32
            )
        );
    }
    if i32::from(e.vcall(buffer.addr(), 0, &args![]).u8()) >= 0xe {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(base + 0xf4),
                4u32
            )
        );
    }
    e.with_stack(8, |e, locals| {
        let id = locals.addr() + 4;
        e.mem.set_u32(id, u32::MAX);
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(id),
                4u32
            )
        );
        let cause = typed_call!(
            crate::forms::FAMILY,
            0x0066_e330,
            crate::forms::actorcause::actor_cause_get_actor_cause_by_id(
                e,
                crate::word_as(e.mem.u32(id))
            )
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_f780,
            crate::extra_data::arrays::actor_cause_assign(
                e,
                crate::word_as(base + ACTOR_CAUSE),
                crate::word_as(cause)
            )
        );
        if i32::from(e.vcall(buffer.addr(), 0, &args![]).u8()) >= 3 {
            let flag = locals.addr() + 3;
            e.mem.set_u8(flag, 0);
            typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(flag),
                    1u32
                )
            );
            if e.mem.u8(flag) != 0 {
                let block = allocate(e, 0xc);
                let item = if block != 0 {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0076_b630,
                        crate::forms::lifecycle::item_change_item_change_ov3(
                            e,
                            crate::word_as(block)
                        )
                    )
                    .addr()
                } else {
                    0
                };
                e.set(this, Projectile::pSecondaryItemChange, item);
                let item = e.get(this, Projectile::pSecondaryItemChange);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_ee00,
                    crate::forms::inventory_stacks::load_stack_buffer(
                        e,
                        crate::word_as(item),
                        crate::word_as(buffer)
                    )
                );
                let item = e.get(this, Projectile::pSecondaryItemChange);
                if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item)) == 0 {
                    let item = e.get(this, Projectile::pSecondaryItemChange);
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004b_c780,
                        crate::forms::inventory_stacks::item_change_delete_all_extra(
                            e,
                            crate::word_as(item)
                        )
                    );
                    let item = e.get(this, Projectile::pSecondaryItemChange);
                    if item != 0 {
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0044_59e0,
                            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                                e,
                                crate::word_as(item),
                                1u32
                            )
                        );
                    }
                    e.set(this, Projectile::pSecondaryItemChange, 0);
                }
            }
        }
    });
    if i32::from(e.vcall(buffer.addr(), 0, &args![]).u8()) >= 0xe {
        let count = typed_call!(
            crate::save::FAMILY,
            0x0086_4a60,
            crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
        );
        let mut index = 0u32;
        while index < count {
            let block = allocate(e, 0x30);
            let data = if block != 0 {
                typed_call!(FAMILY, 0x009b_ffb0, fn_009bffb0(e, Ptr::new(block))).addr()
            } else {
                0
            };
            typed_call!(
                FAMILY,
                0x009b_ba90,
                projectile_impact_data_load_game(e, Ptr::new(data), buffer)
            );
            if e.vcall(base, 0x1d0, &args![]).u32() == 0 {
                e.mem.set_u8(data.wrapping_add(0x28), 0);
            }
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), data);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5820,
                    crate::ai::actor_state::highprocess_update_operator_new(
                        e,
                        crate::word_as(base + IMPACT_LIST),
                        crate::word_as(slot)
                    )
                );
            });
            index += 1;
        }
    }
    if i32::from(e.vcall(buffer.addr(), 0, &args![]).u8()) >= 0x10 {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(base + 0x90),
                1u32
            )
        );
    }
}

/// RTTI type descriptors `.?AVTESForm@@`, `.?AVTESObjectREFR@@` and
/// `.?AVTESObjectWEAP@@`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const TYPE_TES_OBJECT_WEAP: u32 = 0x0118_3998;

/// The impact data of the projectile's impact list, in order (each node's
/// item; the walk stops at an empty node or a null next).
fn impact_items(e: &mut Engine, this: Ptr<Projectile>) -> Vec<u32> {
    let mut items = Vec::new();
    let mut node = this.addr() + IMPACT_LIST;
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        items.push(e.mem.u32(item));
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    items
}

/// The form of a loaded form id word, cast to a reference: `__RTDynamicCast(
/// 004839c0(form), 0, TESForm, TESObjectREFR, 0)`, or 0 for none.
fn as_reference(e: &mut Engine, form: u32) -> u32 {
    if form == 0 {
        return 0;
    }
    let source = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(form))
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(source),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_REFR),
            0u32
        )
    )
}

// Typed from 009c5740
pub fn fn_009c5740(e: &mut Engine, this: Ptr<Projectile>, buffer: Ptr) {
    e.call(0x0093_2b70, &args![this, buffer]);
    let shooter = e.get(this, Projectile::pShooter);
    let shooter = as_reference(e, shooter);
    e.set(this, Projectile::pShooter, shooter);
    let target = e.get(this, Projectile::pDesiredTarget);
    let target = as_reference(e, target);
    e.set(this, Projectile::pDesiredTarget, target);
    let item = e.get(this, Projectile::pSecondaryItemChange);
    if item != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_ef60,
            crate::forms::record_streams::inventorychanges_invoke_extra_after_load_game_buffer(
                e,
                crate::word_as(item),
                crate::word_as(buffer)
            )
        );
    }
    if i32::from(e.vcall(buffer.addr(), 0, &args![]).u8()) >= 0xe {
        for data in impact_items(e, this) {
            if data != 0 {
                typed_call!(
                    super::FAMILY,
                    0x009a_4f40,
                    super::combat_threat_map::threat_resolve_form(
                        e,
                        crate::word_as(data),
                        crate::word_as(buffer)
                    )
                );
            }
        }
    }
}

// Typed from 009c5870
pub fn fn_009c5870(e: &mut Engine, this: Ptr<Projectile>, buffer: Ptr) {
    typed_call!(
        super::FAMILY,
        0x0093_2d60,
        super::mobile_object::finish_load_ov2(e, crate::word_as(this), crate::word_as(buffer))
    );
    if i32::from(e.vcall(buffer.addr(), 0, &args![]).u8()) >= 0xe {
        for data in impact_items(e, this) {
            if data != 0 {
                typed_call!(
                    FAMILY,
                    0x009b_bb40,
                    fn_009bbb40(e, Ptr::new(data), buffer.addr())
                );
            }
        }
    }
}

// Typed from 009c58e0
pub fn fn_009c58e0(e: &mut Engine, this: Ptr<Projectile>, buffer: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x0093_2f60,
        super::mobile_object::reset_voice_ov2(e, crate::word_as(this), crate::word_as(buffer))
    );
    while !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, base + IMPACT_LIST)
    ) {
        let item = typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, base + IMPACT_LIST)
        );
        let data = e.mem.u32(item);
        if data != 0 {
            typed_call!(
                super::FAMILY,
                0x009b_3490,
                super::run_009b30b0::havok_object_scalar_deleting_destructor(
                    e,
                    crate::word_as(data),
                    1u32
                )
            );
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(base + IMPACT_LIST))
        );
    }
    let one = 1.0f32.to_bits();
    e.set(this, Projectile::iFlags, 0);
    for (offset, bits) in [
        (0xccu32, one),
        (0xd0, one),
        (0xd4, 0),
        (0xd8, 0),
        (0xdc, 0),
        (0xe0, one),
        (0x110, 0),
    ] {
        e.mem.set_u32(base + offset, bits);
    }
    copy_point(e, base + MOVEMENT_DIRECTION, ZERO_POINT);
    e.set(this, Projectile::pWeaponSource, 0);
    e.set(this, Projectile::pShooter, 0);
    e.set(this, Projectile::pDesiredTarget, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + LIGHT),
            engine_core::Ptr::new(0)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + PICK_CACHE),
            engine_core::Ptr::new(0)
        )
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f780,
        crate::extra_data::arrays::actor_cause_assign(e, crate::word_as(base + ACTOR_CAUSE), 0u32)
    );
    e.mem.set_u8(base + 0x118, 0);
    e.mem.set_u32(base + 0x124, 0);
    let max = x87_quiet_bits(e.global::<u32>(FLOAT_MAX));
    e.mem.set_u32(base + 0xe4, max);
    e.mem.set_u32(base + 0xe8, 0);
    e.mem.set_u32(base + 0xf4, one);
    e.mem.set_u8(base + 0x90, 0);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a8_6bf0,
        crate::dispatch::math::make_identity(e, crate::word_as(base + FOLLOW_OFFSET))
    );
    e.set(this, Projectile::pTarget, 0);
    let item = e.get(this, Projectile::pSecondaryItemChange);
    if item != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(item),
                1u32
            )
        );
    }
    e.set(this, Projectile::pSecondaryItemChange, 0);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_2d00,
        crate::cell_refs::fields::tesobjectrefr_test_bit_2_at_28(e, crate::word_as(buffer))
    ) {
        e.vcall(base, 0x308, &args![]);
    }
}

// Typed from 009c5ba0
pub fn fn_009c5ba0(e: &mut Engine, pick: u32, node: u32, phantoms_only: u32, flush: u32) -> bool {
    let phantoms_only = low_byte(phantoms_only);
    let flush = low_byte(flush);
    let mut hit = false;
    if node != 0 {
        e.with_stack(0x1a0, |e, frame| {
            let ebp = frame.addr() + 0x1a0;
            hit = cast_node(e, pick, node, phantoms_only, ebp);
        });
        let children = e.vcall(node, 0xc, &args![]).u32();
        if children != 0 {
            let mut index = 0u32;
            while index
                < u32::from(typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b480,
                    crate::dispatch::scene::child_count(e, crate::word_as(children))
                ))
            {
                let child = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4a0,
                    crate::dispatch::scene::child(
                        e,
                        crate::word_as(children),
                        crate::word_as(index)
                    )
                )
                .addr();
                let child_hit = typed_call!(
                    FAMILY,
                    0x009c_5ba0,
                    fn_009c5ba0(e, pick, child, u32::from(phantoms_only), 0)
                );
                hit |= child_hit;
                index += 1;
            }
        }
    }
    if flush != 0 {
        let collector = typed_call!(
            super::FAMILY,
            0x008c_dd90,
            super::run_008caa70::word_at_a8(e, crate::word_as(pick))
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_55f0,
            crate::havok::methods::invoke_sort_range(e, crate::word_as(collector))
        );
    }
    hit
}

/// The cast of [`fn_009c5ba0`] on one node, on its frame (`ebp`).
fn cast_node(e: &mut Engine, pick: u32, node: u32, phantoms_only: u8, ebp: u32) -> bool {
    let collision = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b610,
        crate::dispatch::scene::collision_object(e, crate::word_as(node))
    )
    .addr();
    if collision == 0 {
        return false;
    }
    let world_object = typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_a820,
        crate::distant_terrain::runs::held_at_10(e, crate::word_as(collision))
    );
    let shape = if world_object != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x004a_e6a0,
            crate::scene::containers::proxy_list_count(e, crate::word_as(world_object))
        )
    } else {
        0
    };
    if shape == 0 {
        return false;
    }
    let world = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4f0,
        crate::dispatch::scene::loaded_3d(
            e,
            crate::word_as(world_object),
            crate::word_as(ebp - 0x1c)
        )
    )
    .addr();
    if !typed_call!(
        crate::havok::FAMILY,
        0x0062_4070,
        crate::havok::filter::biped_layer(e, crate::word_as(world))
    ) {
        return false;
    }
    if phantoms_only != 0 {
        let world = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(
                e,
                crate::word_as(world_object),
                crate::word_as(ebp - 0x20)
            )
        )
        .addr();
        if typed_call!(
            crate::havok::FAMILY,
            0x0062_40b0,
            crate::havok::collision_listener::filter_kind(e, crate::word_as(world))
        ) == 1
        {
            return false;
        }
    }
    let transform = ebp - 0x60;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_ded0,
        crate::cell_refs::refr_updates::fn_0056ded0(e, crate::word_as(transform))
    );
    if typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(e, 0x0126_7e64u32, crate::word_as(collision))
    ) {
        let follows_node = !(typed_call!(
            super::FAMILY,
            0x008c_ffa0,
            super::run_008cfbc0::object_byte(e, crate::word_as(world_object))
        ) != 0)
            || {
                // `FCOMP` with the `double` 1.0, `TEST AH,0x44`/`JP`: only an
                // equal value passes.
                let value = f64::from(typed_call!(
                    super::FAMILY,
                    0x004a_7bd0,
                    super::records::virtual_actor_path_handler_get_distance_traveled(
                        e,
                        crate::word_as(collision)
                    )
                ));
                value == e.global::<f64>(0x0101_2070)
            };
        if follows_node {
            let node_transform = typed_call!(
                crate::forms::FAMILY,
                0x0046_1130,
                crate::forms::unplaced_members::member_68(e, crate::word_as(node))
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_df80,
                crate::cell_refs::refr_updates::ni2hk(
                    e,
                    crate::word_as(transform),
                    crate::word_as(node_transform)
                )
            );
            if typed_call!(
                crate::draw_f::FAMILY,
                0x0043_b300,
                crate::draw_f::helpers::is_kind_of(e, 0x0126_83c8u32, crate::word_as(world_object))
            ) {
                let motion = ebp - 0xb0;
                let copy = ebp - 0xf0;
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_ded0,
                    crate::cell_refs::refr_updates::fn_0056ded0(e, crate::word_as(motion))
                );
                engine_core::typed_call!(
                    crate::env::FAMILY,
                    0x0063_2b40,
                    crate::env::view::copy_transform(
                        e,
                        crate::word_as(copy),
                        crate::word_as(transform)
                    )
                );
                let position = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_6aa0,
                    crate::dispatch::refs::position(e, crate::word_as(world_object))
                )
                .addr();
                let rotation = typed_call!(
                    crate::scene::FAMILY,
                    0x0089_1170,
                    crate::scene::frame::member_at_20(e, crate::word_as(world_object))
                );
                typed_call!(
                    super::FAMILY,
                    0x008c_d6a0,
                    super::run_008caa70::forward_two_words(
                        e,
                        crate::word_as(motion),
                        crate::word_as(rotation),
                        crate::word_as(position)
                    )
                );
                typed_call!(
                    crate::havok::FAMILY,
                    0x00cb_2240,
                    crate::havok::maths::set_mul(
                        e,
                        crate::word_as(transform),
                        crate::word_as(copy),
                        crate::word_as(motion)
                    )
                );
            }
        } else {
            e.vcall(world_object, 0xf4, &args![transform]);
        }
    } else {
        e.vcall(world_object, 0xf4, &args![transform]);
    }
    let ray = ebp - 0x120;
    let output = ebp - 0x170;
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0063_2ca0,
        crate::env::cast::initialize_ray(e, crate::word_as(ray))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3d20,
        crate::cell_refs::operations::hkp_shape_ray_cast_output_construct(
            e,
            crate::word_as(output)
        )
    );
    let start = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, pick));
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_f690,
        crate::havok::vector_geometry::set_transformed_inverse_pos(
            e,
            crate::word_as(ray),
            crate::word_as(transform),
            crate::word_as(start)
        )
    );
    let end = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8820,
        crate::cell_refs::tes_p2::fn_00458820(e, crate::word_as(pick))
    )
    .addr();
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_f690,
        crate::havok::vector_geometry::set_transformed_inverse_pos(
            e,
            crate::word_as(ebp - 0x110),
            crate::word_as(transform),
            crate::word_as(end)
        )
    );
    let cast = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(shape))
    );
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0063_2c30,
        crate::env::cast::cast_ray(
            e,
            crate::word_as(cast),
            crate::word_as(ebp - 0x171),
            crate::word_as(ray),
            crate::word_as(output)
        )
    );
    let result = engine_core::typed_call!(
        crate::env::FAMILY,
        0x0063_2c60,
        crate::env::cast::ray_hit(e, crate::word_as(output), crate::word_as(ebp - 0x172))
    )
    .addr();
    if !typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_09f0,
        crate::cell_refs::fields::tesobjectrefr_read_i8(e, crate::word_as(result))
    ) {
        return false;
    }
    let collector = typed_call!(
        super::FAMILY,
        0x008c_dd90,
        super::run_008caa70::word_at_a8(e, crate::word_as(pick))
    );
    let object = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(world_object))
    );
    let collidable = typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(object))
    )
    .addr();
    e.vcall(collector, 0, &args![collidable, output]);
    true
}

// Typed from 009c5ee0
pub fn fn_009c5ee0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.addr() + 4),
            engine_core::Ptr::new(0)
        )
    );
    copy_point(e, this.addr() + 8, ZERO_POINT);
    this
}

// Typed from 009c5f30
pub fn fn_009c5f30(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let base = this.addr();
    e.with_stack(0x1c, |e, frame| {
        let ebp = frame.addr() + 0x1c;
        let point = ebp - 0xc;
        copy_point(e, point, ZERO_POINT);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 4)) != 0 {
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 4));
            let transform = typed_call!(
                crate::forms::FAMILY,
                0x0046_1130,
                crate::forms::unplaced_members::member_68(e, crate::word_as(node))
            );
            let world = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_4c40,
                crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
                    e,
                    crate::word_as(transform),
                    crate::word_as(ebp - 0x18),
                    crate::word_as(base + 8)
                )
            )
            .addr();
            copy_point(e, point, world);
        } else {
            let reference = e.mem.u32(base);
            if reference != 0 {
                if e.vcall(reference, 0x1d0, &args![]).u32() != 0 {
                    let root = e.vcall(reference, 0x1d0, &args![]).u32();
                    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, root));
                    let center = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
                    copy_point(e, point, center);
                } else {
                    let position = e.vcall(reference, 0x1f4, &args![]).u32();
                    copy_point(e, point, position);
                }
            }
        }
        copy_point(e, out.addr(), point);
    });
    out
}

// Typed from 009c6030
pub fn projectile_aim_at_point(e: &mut Engine, this: Ptr<Projectile>, x: u32, y: u32, z: u32) {
    let base = this.addr();
    // The frame (locals at `ebp - x`) and, above it at `ebp + 8`, the
    // point the caller pushed.
    e.with_stack(0x50, |e, frame| {
        let ebp = frame.addr() + 0x38;
        let target = ebp + 8;
        e.mem.set_u32(target, x);
        e.mem.set_u32(target + 4, y);
        e.mem.set_u32(target + 8, z);
        let position = e.vcall(base, 0x1f4, &args![]).u32();
        let offset = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(target),
                crate::word_as(ebp - 0x20),
                crate::word_as(position)
            )
        )
        .addr();
        let direction = ebp - 0x10;
        copy_point(e, direction, offset);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(direction))
        );
        // The current heading is stored and then overwritten below.
        let _ = x87_store32(e.vcall(base, 0x2bc, &args![0u32]).f64());
        let mut looking = x87_store32(typed_call!(
            super::FAMILY,
            0x0093_1d70,
            super::movement::looking(e, crate::word_as(this))
        ));
        let object = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        let flat = x87_store32(f64::from(typed_call!(
            super::FAMILY,
            0x0096_6980,
            super::playercharacter_p3::fn_00966980(e, crate::word_as(object))
        )));
        let zero = e.global::<f64>(0x0101_2060);
        let height = e.mem.u32(direction + 8);
        if x87_load32(flat) == zero {
            let square = x87_mul(x87_load32(height), x87_m32(height));
            let rest = x87_sub(1.0, square);
            let ratio = x87_store32(x87_div(x87_m32(height), rest));
            let angle = f64::from(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_1460, crate::forms::inventory_updates::globalfunc_query_crt_arc_tangent(e, crate::word_as(x87_quiet_bits(ratio)))));
            looking = x87_store32(-angle);
        }
        let heading = x87_store32(typed_call!(crate::forms::FAMILY, 0x004b_13c0, crate::forms::operations::get_z_angle_from_vector(e, crate::word_as(direction)); registers direction).f64());
        let set_heading = if x87_load32(flat) == zero {
            true
        } else {
            let current = e.vcall(base, 0x2bc, &args![0u32]).f64();
            let change = x87_store32(x87_sub(x87_m32(heading), current));
            let size = f64::from(typed_call!(
                crate::pathing::FAMILY,
                0x0040_8840,
                crate::pathing::point::abs(e, crate::word_as(x87_quiet_bits(change)))
            ));
            // `FCOMP` with the `double` 2.5, `TEST AH,0x41`/`JP`: an
            // ordered "at most" sets it.
            size <= e.global::<f64>(0x0101_8c00)
        };
        if set_heading {
            e.vcall(base, 0x2c4, &args![x87_quiet_bits(heading)]);
        }
        typed_call!(
            super::FAMILY,
            0x0093_1d90,
            super::movement::set_looking(
                e,
                crate::word_as(this),
                crate::word_as(x87_quiet_bits(looking))
            )
        );
    });
}

// Typed from 009c6160
pub fn fn_009c6160(e: &mut Engine, this: Ptr<Projectile>, _unused_0: u32) {
    let base = this.addr();
    let controller = typed_call!(
        super::FAMILY,
        0x0093_06d0,
        super::mobile_object::char_controller(e, crate::word_as(this))
    );
    if controller == 0 && !test_flags(e, this, 4) {
        return;
    }
    let node = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(this))
    )
    .addr();
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    let cell_world = if cell != 0 {
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        )
    } else {
        0
    };
    let current;
    if controller != 0 {
        current = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_1ad0,
            crate::havok::camera_caster::controller_world(e, crate::word_as(controller))
        );
        if cell_world != current {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0088_b0a0,
                crate::dispatch::lifecycle::set_value_offset(e, crate::word_as(controller), 0u32)
            );
            let height = if cell != 0 {
                x87_store32(typed_call!(crate::cell_refs::FAMILY, 0x0054_71e0, crate::cell_refs::reference_updates::tes_object_cell_get_water_height(e, crate::word_as(cell)); registers cell).f64())
            } else {
                x87_store32(0.0)
            };
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_b1d0,
                crate::cell_refs::lifecycle::tesobjectrefr_update_field_53c(
                    e,
                    crate::word_as(controller),
                    crate::word_as(x87_quiet_bits(height))
                )
            );
            let position = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_6aa0,
                crate::dispatch::refs::position(e, crate::word_as(this))
            )
            .addr();
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_20e0,
                crate::cell_refs::object_refr::bhk_character_controller_set_position(
                    e,
                    crate::word_as(controller),
                    crate::word_as(position)
                )
            );
        }
        if typed_call!(
            crate::magic::FAMILY,
            0x0081_0660,
            crate::magic::magic_ball_projectile::fn_00810660(e, crate::word_as(controller))
        ) != node
        {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_d7a0,
                crate::havok::character_controller::bhk_character_controller_set_ni_object(
                    e,
                    crate::word_as(controller),
                    crate::word_as(node)
                )
            );
        }
    } else {
        let root = e.vcall(base, 0x1d0, &args![]).u32();
        let first = { let arg0 = root; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5260, crate::forms::impact_records::find_first_collision_object(e, crate::word_as(arg0)); registers arg0) }.u32();
        let object = if first != 0 {
            typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_a820,
                crate::distant_terrain::runs::held_at_10(e, crate::word_as(first))
            )
        } else {
            0
        };
        current = if object != 0 {
            let world = e.vcall(object, 0x94, &args![]).u32();
            engine_core::typed_call!(crate::havok::FAMILY, 0x0062_1480, crate::havok::unplaced_a_006::bhk_world_from_hk_world(e, crate::word_as(world)); registers world).u32()
        } else {
            0
        };
    }
    let mut moved = false;
    if current != cell_world {
        if current != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_9ee0,
                crate::havok::display_streams::bhk_world_remove_objects(
                    e,
                    crate::word_as(node),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        }
        moved = true;
    }
    if cell_world != 0 {
        if moved {
            e.vcall(cell_world, 0xd0, &args![node, 1u32, 1u32, 0u32, 0u32]);
        } else {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_9f50,
                crate::havok::display_streams::bhk_world_update_position(
                    e,
                    crate::word_as(node),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        }
    }
}

// Typed from 009c6330
pub fn projectile_set_projectile_orientation(e: &mut Engine, this: Ptr<Projectile>, matrix: u32) {
    e.with_stack(0x10, |e, frame| {
        let ebp = frame.addr() + 0x10;
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9400, crate::nimain::matrix3::to_euler_angles_zxy(e, crate::word_as(matrix), crate::word_as(ebp - 8), crate::word_as(ebp - 4), crate::word_as(ebp - 0xc)); registers matrix, ebp - 8, ebp - 4, ebp - 0xc);
        let heading = x87_quiet_bits(e.mem.u32(ebp - 8));
        e.vcall(this.addr(), 0x2c4, &args![heading]);
        let looking = x87_quiet_bits(e.mem.u32(ebp - 4));
        typed_call!(
            super::FAMILY,
            0x0093_1d90,
            super::movement::set_looking(e, crate::word_as(this), crate::word_as(looking))
        );
    });
}

// Typed from 009c6440
pub fn fn_009c6440(e: &mut Engine, this: Ptr, info: u32, projectile: u32) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_41e0, crate::havok::triangle_and_weapon_shapes::support_21_constructs_a_character_controller_sweep::constructs_a_character_controller(e,crate::word_as(this),crate::word_as(info)));
    e.mem.set_u32(base, 0x0109_0594);
    e.mem.set_u32(base + 0x3e0, 0x0109_0584);
    e.mem.set_u32(base + 0x410, 0x0109_0568);
    e.mem.set_u32(base + 0x650, projectile);
    this
}

// Typed from 009bb970
pub fn projectile_impact_data_save_game(e: &mut Engine, this: Ptr<ImpactData>, buffer: Ptr) {
    for (offset, size) in [(0x04, 0xC), (0x10, 0xC), (0x20, 4), (0x24, 4), (0x28, 1)] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(this.byte_add(offset)),
                crate::word_as(size),
                0u32
            )
        );
    }
    e.set(this, ImpactData::sTargetWorldObjectCount, 0);
    e.set(this, ImpactData::sTargetWorldObjectIndex, 0);
    let collidee = e.get(this, ImpactData::pCollidee);
    if collidee != 0 && e.get(this, ImpactData::pTargetWorldObject) != 0 {
        let root = e.vcall(collidee, 0x1D0, &args![]).u32();
        let count = crate::word_as::<i16>(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_6ae0,
            crate::forms::file_records::get_havok_world_object_count_in_scene_graph(
                e,
                crate::word_as(root)
            )
        ));
        e.set(this, ImpactData::sTargetWorldObjectCount, count);
        let target = e.get(this, ImpactData::pTargetWorldObject);
        let collidee = e.get(this, ImpactData::pCollidee);
        let root = e.vcall(collidee, 0x1D0, &args![]).u32();
        let index = crate::word_as::<i16>(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_6b60,
            crate::forms::file_records::globalfunc_update_walk_scene_graph_3(
                e,
                crate::word_as(root),
                crate::word_as(target)
            )
        ));
        e.set(this, ImpactData::sTargetWorldObjectIndex, index);
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.byte_add(0x2A)),
            2u32,
            0u32
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.byte_add(0x2C)),
            2u32,
            0u32
        )
    );
    let collidee = e.get(this, ImpactData::pCollidee);
    typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(collidee), 0u32)
    );
}

// Typed from 009bba90
pub fn projectile_impact_data_load_game(e: &mut Engine, this: Ptr<ImpactData>, buffer: Ptr) {
    for (offset, size) in [(0x04, 0xC), (0x10, 0xC), (0x20, 4), (0x24, 4), (0x28, 1)] {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.byte_add(offset)),
                crate::word_as(size)
            )
        );
    }
    let version = e.vcall(buffer.addr(), 0, &args![]).u8();
    if version >= 0x11 {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.byte_add(0x2A)),
                2u32
            )
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.byte_add(0x2C)),
                2u32
            )
        );
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this)
        )
    );
}

// Typed from 009bbb40
pub fn fn_009bbb40(e: &mut Engine, this: Ptr<ImpactData>, _unused_1: u32) {
    let count = e.get(this, ImpactData::sTargetWorldObjectCount);
    if count == 0
        || e.get(this, ImpactData::sTargetWorldObjectIndex) == -1
        || e.get(this, ImpactData::pCollidee) == 0
    {
        return;
    }
    let collidee = e.get(this, ImpactData::pCollidee);
    let root = e.vcall(collidee, 0x1D0, &args![]).u32();
    let current = crate::word_as::<i16>(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_6ae0,
        crate::forms::file_records::get_havok_world_object_count_in_scene_graph(
            e,
            crate::word_as(root)
        )
    ));
    if count != current {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, collidee));
        let name = e.vcall(collidee, 0x130, &args![]).u32();
        e.call(
            0x0084_5cc0,
            &args![0x0109_0088u32, name, form_id, count as i32, current as i32],
        );
        return;
    }
    let index = e.get(this, ImpactData::sTargetWorldObjectIndex);
    if index == -1 {
        return;
    }
    let root = e.vcall(collidee, 0x1D0, &args![]).u32();
    let target = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_6c20,
        crate::forms::file_records::globalfunc_update_walk_scene_graph_4(
            e,
            crate::word_as(root),
            crate::word_as(index as i32)
        )
    );
    e.set(this, ImpactData::pTargetWorldObject, target);
    if target != 0 {
        e.call(0x00c9_0510, &args![target]);
    }
}

// Typed from 009bbc40
pub fn fn_009bbc40(e: &mut Engine, this: Ptr<Projectile>, flags: u32) -> Ptr<Projectile> {
    typed_call!(FAMILY, 0x009b_c470, fn_009bc470(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

/// The member constructors both projectile constructors run after
/// `MobileObject::MobileObject` (`0092eb50`).
fn construct_members(e: &mut Engine, this: Ptr<Projectile>) {
    typed_call!(
        super::FAMILY,
        0x0092_eb50,
        super::mobile_object::constructor(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + 0x18, CHILD_CELL_VTABLE);
    typed_call!(
        super::FAMILY,
        0x0096_a2d0,
        super::playercharacter_p4::fn_0096a2d0(e, crate::word_as(this.byte_add(IMPACT_LIST)))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0047_6a80,
        crate::dispatch::math::transform_new(e, crate::word_as(this.byte_add(FOLLOW_OFFSET)))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(MOVEMENT_DIRECTION))
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(LIGHT)),
            engine_core::Ptr::new(0)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(this.byte_add(PICK_CACHE)),
            engine_core::Ptr::new(0)
        )
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f730,
        crate::extra_data::arrays::actor_cause_handle_new(
            e,
            crate::word_as(this.byte_add(ACTOR_CAUSE)),
            0u32
        )
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(
            e,
            crate::word_as(this.byte_add(SOUND_HANDLE))
        )
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(
            e,
            crate::word_as(this.byte_add(COUNTDOWN_SOUND))
        )
    );
    e.set(this, Projectile::pCurrentProcess, 0);
}

// Typed from 009bbc70
pub fn projectile_ctor(e: &mut Engine, this: Ptr<Projectile>, _unused_1: u32) -> Ptr<Projectile> {
    construct_members(e, this);
    e.set(this, Projectile::iFlags, 0);
    e.set(this, Projectile::fPower, 1.0);
    e.set(this, Projectile::fSpeedMult, 1.0);
    e.set(this, Projectile::fRange, 0.0);
    e.set(this, Projectile::fAge, 0.0);
    e.set(this, Projectile::fDamage, 0.0);
    e.set(this, Projectile::fAlpha, 1.0);
    e.set(this, Projectile::fDistanceMoved, 0.0);
    e.set(this, Projectile::fSpreadHeading, 0.0);
    e.set(this, Projectile::fSpreadLooking, 0.0);
    copy_point(e, this.addr() + MOVEMENT_DIRECTION, ZERO_POINT);
    e.set(this, Projectile::pWeaponSource, 0);
    e.set(this, Projectile::pShooter, 0);
    e.set(this, Projectile::pDesiredTarget, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(LIGHT)),
            engine_core::Ptr::new(0)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(PICK_CACHE)),
            engine_core::Ptr::new(0)
        )
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f780,
        crate::extra_data::arrays::actor_cause_assign(
            e,
            crate::word_as(this.byte_add(ACTOR_CAUSE)),
            0u32
        )
    );
    e.set(this, Projectile::bSendAlarm, false);
    e.set(this, Projectile::fDecalSize, 0.0);
    let timer = float_global(e, FLOAT_MAX);
    e.set(this, Projectile::fExplosionTimer, timer);
    e.set(this, Projectile::fBlinkTimer, 0.0);
    e.set(this, Projectile::bImpactProcessed, false);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a8_6bf0,
        crate::dispatch::math::make_identity(e, crate::word_as(this.byte_add(FOLLOW_OFFSET)))
    );
    e.set(this, Projectile::pTarget, 0);
    e.set(this, Projectile::pSecondaryItemChange, 0);
    e.set(this, Projectile::fWeaponCondition, 1.0);
    e.set(this, Projectile::bSoundFired, false);
    let distance = float_global(e, INITIAL_SOUND_DISTANCE);
    e.set(this, Projectile::fSoundDist, distance);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), false)
    );
    this
}

// Typed from 009bbef0
#[allow(clippy::too_many_arguments)]
pub fn fn_009bbef0(
    e: &mut Engine,
    this: Ptr<Projectile>,
    base_object: Ptr,
    shooter: u32,
    weapon: u32,
    x: u32,
    y: u32,
    z: u32,
    angle_z: f32,
    angle_x: f32,
) -> Ptr<Projectile> {
    construct_members(e, this);
    e.with_stack(NI_POINT3_SIZE, |e, location| {
        e.mem.set_u32(location.addr(), x);
        e.mem.set_u32(location.addr() + 4, y);
        e.mem.set_u32(location.addr() + 8, z);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5830,
            crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                e,
                crate::word_as(this),
                crate::word_as(location)
            )
        );
    });
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_57d0,
        crate::cell_refs::components::z_angle(
            e,
            crate::word_as(this),
            crate::word_as(x87_quiet(angle_z))
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5770,
        crate::cell_refs::methods::x_angle(
            e,
            crate::word_as(this),
            crate::word_as(x87_quiet(angle_x))
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_57a0,
        crate::cell_refs::methods::tes_object_refr_set_angle_on_reference_y(
            e,
            crate::word_as(this),
            0.0f32
        )
    );
    e.set(this, Projectile::pShooter, shooter);
    e.set(this, Projectile::pDesiredTarget, 0);
    e.set(this, Projectile::pWeaponSource, 0);
    e.set(this, Projectile::fPower, 1.0);
    e.set(this, Projectile::fSpeedMult, 1.0);
    e.set(this, Projectile::fDamage, 0.0);
    e.set(this, Projectile::fRange, 0.0);
    e.set(this, Projectile::fAlpha, 1.0);
    let timer = float_global(e, FLOAT_MAX);
    e.set(this, Projectile::fExplosionTimer, timer);
    e.set(this, Projectile::fBlinkTimer, 0.0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(PICK_CACHE)),
            engine_core::Ptr::new(0)
        )
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f780,
        crate::extra_data::arrays::actor_cause_assign(
            e,
            crate::word_as(this.byte_add(ACTOR_CAUSE)),
            0u32
        )
    );
    e.set(this, Projectile::bImpactProcessed, false);
    e.set(this, Projectile::pTarget, 0);
    e.set(this, Projectile::pSecondaryItemChange, 0);
    e.set(this, Projectile::fWeaponCondition, 1.0);
    e.set(this, Projectile::bSoundFired, false);
    let distance = float_global(e, INITIAL_SOUND_DISTANCE);
    e.set(this, Projectile::fSoundDist, distance);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5690,
        crate::cell_refs::operations::tes_object_refr_set_object_reference(
            e,
            crate::word_as(this),
            crate::word_as(base_object)
        )
    );

    if weapon != 0 {
        let mut mod_active = false;
        e.set(this, Projectile::pWeaponSource, weapon);
        let weapon_form = typed_call!(
            crate::scene::FAMILY,
            0x0047_6c90,
            crate::scene::frame::word_at_f8(e, crate::word_as(this))
        );
        let damage_form = weapon_form + 0x9C;
        let base_damage = e.vcall(damage_form, 0x10, &args![]).u16();
        e.set(this, Projectile::fDamage, base_damage as f32);
        let mut actor = 0u32;
        if typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        ) != 0
        {
            let shooter = typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(this))
            );
            if is_actor(e, shooter) {
                actor = typed_call!(
                    crate::setup::FAMILY,
                    0x0087_4480,
                    crate::setup::pass::word_fc(e, crate::word_as(this))
                );
                if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    let item = e.vcall(process, 0x148, &args![]).u32();
                    if item != 0 {
                        let health = f64::from(engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x004b_cdb0,
                            crate::forms::component_queries::item_change_get_item_health(
                                e,
                                crate::word_as(item),
                                crate::word_as(0u32)
                            )
                        ));
                        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                        let form_health = typed_call!(
                            crate::forms::FAMILY,
                            0x0048_73d0,
                            crate::forms::methods::tes_health_form_get_form_health(
                                e,
                                crate::word_as(form)
                            )
                        );
                        e.set(
                            this,
                            Projectile::fWeaponCondition,
                            to_float(health / form_health as f64),
                        );
                        let owner = if actor != 0 { actor + 0xA4 } else { 0 };
                        let damage = f64::from(engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x004b_df00,
                            crate::forms::inventory_updates::item_change_get_modified_attack_damage(
                                e,
                                crate::word_as(item),
                                crate::word_as(owner),
                                crate::word_as(1.0f32),
                                crate::word_as(1u32)
                            )
                        ));
                        e.set(this, Projectile::fDamage, to_float(damage));
                        mod_active = e.call(0x004b_da70, &args![item, 0xCu32]).bool();
                    }
                }
            }
        }
        // 009bc241..009bc293: JIP's G117 (InitProjectileSetAmmoHook, a JIP fix) replaces the
        // projectile count, the division and the mod scale, and records the ammo, the split-beam
        // flag and the count in the projectile. Words: the projectile, the weapon argument, the
        // actor shooter (0 if none), the mod-0xC flag. One load while JIP is not installed.
        if e.jip_patches() & engine_core::extend::jip_patches::FIXES == 0
            || e.site(
                0x009b_c241,
                &[this.addr(), weapon, actor, u32::from(mod_active)],
            )
            .is_none()
        {
            let weapon_form = typed_call!(
                crate::scene::FAMILY,
                0x0047_6c90,
                crate::scene::frame::word_at_f8(e, crate::word_as(this))
            );
            let projectiles = e
                .call(0x0052_5b20, &args![weapon_form, mod_active, 0u32, actor])
                .u8();
            let damage = e.get(this, Projectile::fDamage);
            e.set(
                this,
                Projectile::fDamage,
                to_float(damage as f64 / projectiles as f64),
            );
            if mod_active {
                let scale: f64 = e.global(MOD_DAMAGE_SCALE);
                let damage = e.get(this, Projectile::fDamage);
                e.set(
                    this,
                    Projectile::fDamage,
                    (x87_step(damage as f64) * scale).single(),
                );
            }
        }
    }

    let player: u32 = e.global(PLAYER);
    if typed_call!(
        crate::setup::FAMILY,
        0x0087_4480,
        crate::setup::pass::word_fc(e, crate::word_as(this))
    ) == player
        && typed_call!(
            crate::scene::FAMILY,
            0x0047_6c90,
            crate::scene::frame::word_at_f8(e, crate::word_as(this))
        ) != 0
    {
        let weapon_form = typed_call!(
            crate::scene::FAMILY,
            0x0047_6c90,
            crate::scene::frame::word_at_f8(e, crate::word_as(this))
        );
        if typed_call!(
            crate::forms::FAMILY,
            0x0047_4a80,
            crate::forms::bgsammoform::bgs_ammo_form_is_rock_it_launcher(
                e,
                crate::word_as(weapon_form + 0xA4)
            )
        ) {
            let player: u32 = e.global(PLAYER);
            let item = typed_call!(
                super::FAMILY,
                0x0096_8f90,
                super::playercharacter_p4::fn_00968f90(e, crate::word_as(player))
            );
            if item != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x005f_a310,
                    crate::forms::records::set_tes_creature_p_body_part_data(
                        e,
                        crate::word_as(this),
                        crate::word_as(item)
                    )
                );
                if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item)) != 0 {
                    let scale = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(
                            e,
                            crate::word_as(SETTING_ROCKIT_DAMAGE)
                        )
                    );
                    let player: u32 = e.global(PLAYER);
                    // 009bc318 / 009bc32a: the byte `004d1360` answers is pushed first; it
                    // is the second word of the cdecl `0048ebc0` (ADD ESP,4 pops one, the
                    // slot is reused for the next call's argument).
                    let flag = u8::from(typed_call!(
                        crate::game_update::FAMILY,
                        0x004d_1360,
                        crate::game_update::readers::weight_mode_one(e, crate::word_as(player))
                    ));
                    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                    let weight = to_float(engine_core::typed_call!(
                        crate::forms::FAMILY, 0x0048_ebc0,
                        crate::forms::record_values::form_weight(e, crate::word_as(form), crate::word_as(u32::from(flag)));
                        registers form, u32::from(flag)
                    ).f64());
                    let limit = setting_float(e, SETTING_ROCKIT_WEIGHT);
                    let clamped = f64::from(typed_call!(
                        crate::draw_f::FAMILY,
                        0x0040_4010,
                        crate::draw_f::helpers::float_max(
                            e,
                            crate::word_as(limit),
                            crate::word_as(weight)
                        )
                    ));
                    let bonus = to_float(clamped * e.mem.f32(scale) as f64);
                    let bonus = f64::from(typed_call!(
                        crate::draw_f::FAMILY,
                        0x0040_4010,
                        crate::draw_f::helpers::float_max(e, 0.0f32, crate::word_as(bonus))
                    ));
                    let damage = e.get(this, Projectile::fDamage);
                    e.set(this, Projectile::fDamage, to_float(bonus + damage as f64));
                }
            }
        }
    }

    e.set(this, Projectile::iFlags, 0);
    e.set(this, Projectile::fAge, 0.0);
    e.set(this, Projectile::fDistanceMoved, 0.0);
    copy_point(e, this.addr() + MOVEMENT_DIRECTION, ZERO_POINT);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(LIGHT)),
            engine_core::Ptr::new(0)
        )
    );
    e.set(this, Projectile::fDecalSize, 0.0);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a8_6bf0,
        crate::dispatch::math::make_identity(e, crate::word_as(this.byte_add(FOLLOW_OFFSET)))
    );
    let shooter = e.get(this, Projectile::pShooter);
    if shooter != 0 && is_actor(e, shooter) {
        let shooter = e.get(this, Projectile::pShooter);
        if (typed_call!(
            crate::ai_queries::FAMILY,
            0x0049_3bb0,
            crate::ai_queries::queries::byte_at_104(e, crate::word_as(shooter))
        ) != 0)
        {
            set_flags(e, this, 0x80000, true);
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), false)
    );
    this
}

// Typed from 009bc470
pub fn fn_009bc470(e: &mut Engine, this: Ptr<Projectile>) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + 0x18, CHILD_CELL_VTABLE);
    let item = e.get(this, Projectile::pSecondaryItemChange);
    if item != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_59e0,
            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(
                e,
                crate::word_as(item),
                1u32
            )
        );
    }
    e.set(this, Projectile::pSecondaryItemChange, 0);
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(this))
    )
    .addr()
        != 0
    {
        let root = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(this))
        )
        .addr();
        if e.vcall(root, 0xC, &args![]).u32() != 0 {
            let root = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_fcd0,
                crate::dispatch::scene::reference_3d(e, crate::word_as(this))
            )
            .addr();
            let node = e.vcall(root, 0xC, &args![]).u32();
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_84b0,
                crate::cell_refs::methods::tes_object_refr_has_addon_flags(e, crate::word_as(node))
            ) {
                let root = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_fcd0,
                    crate::dispatch::scene::reference_3d(e, crate::word_as(this))
                )
                .addr();
                let node = e.vcall(root, 0xC, &args![]).u32();
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_8170, crate::cell_refs::scene_effects::tes_object_refr_remove_master_particle_addon_nodes(e, crate::word_as(node))));
            }
        }
    }
    e.call(0x0057_02e0, &args![this, 0u32, 1u32]);
    typed_call!(
        FAMILY,
        0x009c_4f90,
        projectile_stop_countdown_sound(e, this)
    );
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    ) != 0
    {
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        if !typed_call!(FAMILY, 0x009b_c870, fn_009bc870(e, Ptr::new(base))) {
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8da0,
                crate::bs_audio::handle::fade_out_and_release(
                    e,
                    crate::word_as(this.byte_add(SOUND_HANDLE)),
                    crate::word_as(1000u32)
                )
            );
        }
    }
    if typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(VATS))
    ) == this.addr()
    {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009c_8b90,
            crate::ai::combat_behavior::vats_update_p_camera(
                e,
                crate::word_as(VATS),
                crate::word_as(0u32)
            )
        );
    }
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, VATS)) == this.addr() {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009c_8c40,
            crate::ai::vats::fn_009c8c40(e, crate::word_as(VATS), crate::word_as(0u32))
        );
    }
    if test_flags(e, this, 0x80) {
        let list = typed_call!(
            crate::forms::FAMILY,
            0x0046_10f0,
            crate::forms::unplaced_members::member_70(e, crate::word_as(PROCESS_LISTS))
        );
        if list != 0 {
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), this.addr());
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(list),
                        crate::word_as(slot)
                    )
                );
            });
        }
    }
    if test_flags(e, this, 0x400)
        && typed_call!(
            super::FAMILY,
            0x009b_4440,
            super::run_009b36f0::attached_reference(e, crate::word_as(this))
        ) != 0
    {
        let target = typed_call!(
            super::FAMILY,
            0x009b_4440,
            super::run_009b36f0::attached_reference(e, crate::word_as(this))
        );
        if is_actor(e, target) {
            let actor = typed_call!(
                super::FAMILY,
                0x009b_4440,
                super::run_009b36f0::attached_reference(e, crate::word_as(this))
            );
            if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                e.vcall(process, 0x384, &args![0u32]);
            }
        }
        let target = typed_call!(
            super::FAMILY,
            0x009b_4440,
            super::run_009b36f0::attached_reference(e, crate::word_as(this))
        );
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        e.vcall(
            target,
            0x17C,
            &args![base, 0u32, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
        );
    }
    remove_light(e, this);
    let list = this.byte_add(IMPACT_LIST);
    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let head = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let impact = e.mem.u32(head);
        if impact != 0 {
            typed_call!(
                super::FAMILY,
                0x009b_3490,
                super::run_009b30b0::havok_object_scalar_deleting_destructor(
                    e,
                    crate::word_as(impact),
                    1u32
                )
            );
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
    let game: u32 = e.global(0x011c_3f2c);
    if !(typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(game))
    ) != 0)
    {
        typed_call!(
            super::FAMILY,
            0x0092_ed60,
            super::mobile_object::clean_up_other_mobile_objects(e, crate::word_as(this), 0u8)
        );
        let manager: u32 = e.global(0x011f_1958);
        let manager = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(manager))
        );
        typed_call!(
            super::FAMILY,
            0x009a_51e0,
            super::combat_threat_map::remove_threat(
                e,
                crate::word_as(manager),
                crate::word_as(this)
            )
        );
    }
    let target = e.get(this, Projectile::pTarget);
    if target != 0 {
        typed_call!(FAMILY, 0x009b_c890, fn_009bc890(e, Ptr::new(target), 1));
        e.set(this, Projectile::pTarget, 0);
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(PICK_CACHE)),
            engine_core::Ptr::new(0)
        )
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f780,
        crate::extra_data::arrays::actor_cause_assign(
            e,
            crate::word_as(this.byte_add(ACTOR_CAUSE)),
            0u32
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this.byte_add(COUNTDOWN_SOUND)))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this.byte_add(SOUND_HANDLE)))
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f760,
        crate::extra_data::arrays::actor_cause_handle_drop(
            e,
            crate::word_as(this.byte_add(ACTOR_CAUSE))
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.byte_add(PICK_CACHE)))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(this.byte_add(LIGHT)))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(this.byte_add(IMPACT_LIST)))
    );
    typed_call!(
        super::FAMILY,
        0x0092_ec40,
        super::mobile_object::destructor(e, crate::word_as(this))
    );
}

// Typed from 009bc870
/// Whether the base object has flag 0x80 (`004fd420`).
pub fn fn_009bc870(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        crate::forms::FAMILY,
        0x004f_d420,
        crate::forms::methods::has_flags(e, crate::word_as(this), 0x80u32)
    )
}

// Typed from 009bc890
pub fn fn_009bc890(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0080_0190,
        crate::pathing::path_messages::actor_pathing_message_destruct(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 009bc8c0
/// Whether the object's form id is known to the object at `011c3f2c`
/// (`00469860`).
pub fn fn_009bc8c0(e: &mut Engine, this: Ptr) -> bool {
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let game: u32 = e.global(0x011c_3f2c);
    typed_call!(
        crate::save::FAMILY,
        0x0046_9860,
        crate::save::refs::is_created_id(e, crate::word_as(game), crate::word_as(form_id))
    )
}

// Typed from 009bd540
pub fn fn_009bd540(e: &mut Engine, this: Ptr) -> f32 {
    x87_quiet(e.mem.f32(this.addr() + 0x730))
}

// Typed from 009bd560
/// Assigns `spPickCache` (`0066b0d0`).
pub fn fn_009bd560(e: &mut Engine, this: Ptr<Projectile>, cache: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(PICK_CACHE)),
            crate::word_as(cache)
        )
    );
}

// Typed from 009bd580
/// Sets `fSpreadHeading`.
pub fn fn_009bd580(e: &mut Engine, this: Ptr<Projectile>, value: f32) {
    e.set(this, Projectile::fSpreadHeading, x87_quiet(value));
}

// Typed from 009bd5a0
/// Sets `fSpreadLooking`.
pub fn fn_009bd5a0(e: &mut Engine, this: Ptr<Projectile>, value: f32) {
    e.set(this, Projectile::fSpreadLooking, x87_quiet(value));
}

// Typed from 009bd5c0
pub fn fn_009bd5c0(
    e: &mut Engine,
    base_object: Ptr,
    shooter: u32,
    target: u32,
    weapon: u32,
) -> Ptr<Projectile> {
    let mut projectile = 0u32;
    if !base_object.is_null()
        && typed_call!(
            crate::forms::FAMILY,
            0x004f_d4f0,
            crate::forms::fields::read_u32_at_60_1(e, crate::word_as(base_object))
        ) == 0x20000
    {
        let block = allocate(e, 0x154);
        projectile = if block != 0 {
            let [x, y, z] = point_words(e, ZERO_POINT);
            typed_call!(
                super::FAMILY,
                0x009b_4020,
                super::run_009b36f0::grenade_construct_with(
                    e,
                    crate::word_as(block),
                    crate::word_as(base_object),
                    crate::word_as(shooter),
                    crate::word_as(weapon),
                    crate::word_as(x),
                    crate::word_as(y),
                    crate::word_as(z),
                    0.0f32,
                    0.0f32
                )
            )
            .addr()
        } else {
            0
        };
    }
    if projectile != 0 {
        if shooter != 0 && is_actor(e, shooter) {
            let block = allocate(e, 0x1C);
            let cause = if block != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0066_e010,
                    crate::forms::component_queries::construct(
                        e,
                        crate::word_as(block),
                        crate::word_as(shooter)
                    )
                )
                .addr()
            } else {
                0
            };
            e.vcall(projectile, 0x164, &args![cause]);
        }
        set_flags(e, Ptr::new(projectile), 0x400, true);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_0ba0,
            crate::extra_data::rooms::portal_set_second_room(
                e,
                crate::word_as(projectile),
                crate::word_as(target)
            )
        );
        e.vcall(projectile, 0x308, &args![]);
        let timer = setting_float(e, SETTING_EXPLOSION_TIMER);
        typed_call!(
            FAMILY,
            0x009b_d760,
            fn_009bd760(e, Ptr::new(projectile), timer)
        );
    }
    Ptr::new(projectile)
}

// Typed from 009bd760
/// Sets `fExplosionTimer`.
pub fn fn_009bd760(e: &mut Engine, this: Ptr<Projectile>, value: f32) {
    e.set(this, Projectile::fExplosionTimer, x87_quiet(value));
}

// Typed from 009bd780
pub fn fn_009bd780(e: &mut Engine, shooter: u32, base_object: u32) -> Ptr<Projectile> {
    let mut found = 0u32;
    let mut index = 0u32;
    while found == 0 {
        let list = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, PROCESS_LISTS)
        );
        if index
            >= typed_call!(
                crate::process::FAMILY,
                0x005b_e5c0,
                crate::process::array::level_tail(e, crate::word_as(list), 0u32)
            )
        {
            break;
        }
        let list = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, PROCESS_LISTS)
        );
        let object = typed_call!(
            crate::dispatch::FAMILY,
            0x0096_8670,
            crate::dispatch::refs::array_item(e, crate::word_as(list), crate::word_as(index))
        );
        if object != 0
            && e.vcall(object, 0x224, &args![]).bool()
            && typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(object))
            ) == base_object
            && typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(object))
            ) == shooter
        {
            found = object;
        }
        index += 1;
    }
    Ptr::new(found)
}

// Typed from 009bd830
pub fn fn_009bd830(e: &mut Engine, this: Ptr, value: u32) -> bool {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_af90,
        crate::cell_refs::object_refr::tes_object_refr_load(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    )
}

// Typed from 009bd860
pub fn projectile_aim_projectile(e: &mut Engine, this: Ptr<Projectile>) {
    let mut aim = true;
    if test_flags(e, this, 4)
        && !test_flags(e, this, 8)
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS)) != 4
    {
        aim = false;
    }
    if !aim {
        return;
    }
    let player: u32 = e.global(PLAYER);
    let mut node = e.vcall(player, 0x20C, &args![]).u32();
    if node == 0 {
        node = e.vcall(this.addr(), 0x1D0, &args![]).u32();
    }
    let check_vats = test_flags(e, this, 0x40000) || !test_flags(e, this, 4);
    if check_vats
        && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS)) == 4
        && typed_call!(
            super::FAMILY,
            0x009c_71c0,
            super::components::vats_get_current_action(e, crate::word_as(VATS))
        ) != 0
    {
        let action = typed_call!(
            super::FAMILY,
            0x009c_71c0,
            super::components::vats_get_current_action(e, crate::word_as(VATS))
        );
        if e.mem.u8(action + 4) != 0 {
            let block = allocate(e, 0x14);
            let object = if block != 0 {
                typed_call!(FAMILY, 0x009c_5ee0, fn_009c5ee0(e, Ptr::new(block))).addr()
            } else {
                0
            };
            typed_call!(
                crate::dispatch::FAMILY,
                0x0081_26e0,
                crate::dispatch::lifecycle::set_field_140(
                    e,
                    crate::word_as(this),
                    crate::word_as(object)
                )
            );
        }
    }
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.byte_add(PICK_CACHE))
    ) == 0
    {
        let spread = float_global(e, 0x0102_efc4);
        let player: u32 = e.global(PLAYER);
        typed_call!(
            super::FAMILY,
            0x0096_5620,
            super::playercharacter_p3::fn_00965620(
                e,
                crate::word_as(player),
                crate::word_as(this),
                crate::word_as(node),
                crate::word_as(this.byte_add(REFR_ANGLE_Z)),
                crate::word_as(this.byte_add(REFR_ANGLE_X)),
                crate::word_as(this.byte_add(REFR_POSITION)),
                crate::word_as(spread),
                crate::word_as(spread)
            )
        );
    }
    typed_call!(
        FAMILY,
        0x009b_f470,
        projectile_sync_3d_with_reference(e, this, 1, 0)
    );
}

// Typed from 009bdff0
pub fn projectile_init_3d(e: &mut Engine, this: Ptr<Projectile>) {
    e.vcall(this.addr(), 0x1C8, &args![0u32]);
    let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
    if root == 0 {
        return;
    }
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0490,
        crate::animation::bone::set_scale(e, crate::word_as(root), 1.0f32)
    );
    typed_call!(
        FAMILY,
        0x009b_f470,
        projectile_sync_3d_with_reference(e, this, 1, 0)
    );
    if e.vcall(root, 0xC, &args![]).u32() != 0 {
        let node = e.vcall(root, 0xC, &args![]).u32();
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_84b0,
            crate::cell_refs::methods::tes_object_refr_has_addon_flags(e, crate::word_as(node))
        ) {
            let node = e.vcall(root, 0xC, &args![]).u32();
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_8060,
                crate::cell_refs::scene_effects::tes_object_refr_add_master_particle_addon_nodes(
                    e,
                    crate::word_as(node)
                )
            ));
        }
    }
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_d2d0, crate::nimain::time_controller::start_animations(e, crate::word_as(root)); registers root);
}

// Typed from 009beae0
pub fn fn_009beae0(e: &mut Engine, this: Ptr<Projectile>, value: u8) {
    e.mem.set_u8(this.addr() + 0x95, value);
}

// Typed from 009beb00
pub fn fn_009beb00(e: &mut Engine, this: Ptr<Projectile>) {
    if test_flags(e, this, 8) || !test_flags(e, this, 4) {
        return;
    }
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let game: u32 = e.global(0x011c_3f2c);
    if !typed_call!(
        crate::save::FAMILY,
        0x0046_9860,
        crate::save::refs::is_created_id(e, crate::word_as(game), crate::word_as(form_id))
    ) {
        return;
    }
    let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
    if root == 0 {
        return;
    }
    e.with_stack(2 * NI_POINT3_SIZE, |e, locals| {
        let zero = locals.addr();
        let velocity = locals.addr() + NI_POINT3_SIZE;
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a040,
            crate::havok::display_streams::set_request_byte(
                e,
                crate::word_as(root),
                crate::word_as(0u32),
                crate::word_as(1u32),
                crate::word_as(1u32)
            )
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(e, crate::word_as(zero), 0.0f32, 0u8, 0u8)
        );
        e.vcall(root, 0xB8, &args![zero]);
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a040,
            crate::havok::display_streams::set_request_byte(
                e,
                crate::word_as(root),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(1u32)
            )
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, velocity));
        let body = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(root))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9f50,
            crate::cell_refs::reference_updates::multibound_matrix_get_axis(
                e,
                crate::word_as(body),
                1u32,
                crate::word_as(velocity)
            )
        );
        let speed = to_float(f64::from(typed_call!(
            super::FAMILY,
            0x0096_69c0,
            super::playercharacter_p3::fn_009669c0(e, crate::word_as(this))
        )));
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9180,
            crate::pathing::point::scale_by(e, crate::word_as(velocity), crate::word_as(speed))
        );
        engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_b8d0,
            crate::env::velocity::change_linear(
                e,
                crate::word_as(root),
                crate::word_as(velocity),
                true
            )
        );
    });
    e.vcall(this.addr(), 0x48, &args![4u32]);
}

// Typed from 009bf190
pub fn fn_009bf190(e: &mut Engine, this: Ptr<Projectile>) {
    if !test_flags(e, this, 0x400) {
        return;
    }
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if typed_call!(
        crate::forms::FAMILY,
        0x004f_d420,
        crate::forms::methods::has_flags(e, crate::word_as(base), 0x400u32)
    ) {
        return;
    }
    let value = f64::from(typed_call!(
        super::FAMILY,
        0x0088_5bd0,
        super::actor_p2_speed::float_d8(e, crate::word_as(this))
    ));
    let threshold = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SETTING_ALARM_DISTANCE))
    );
    let threshold = e.mem.f32(threshold) as f64;
    if !(threshold < value) {
        return;
    }
    if test_flags(e, this, 0x800) {
        return;
    }
    set_flags(e, this, 0x800, true);
    let manager: u32 = e.global(0x011f_1958);
    let manager = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(manager))
    );
    typed_call!(
        super::FAMILY,
        0x009a_52f0,
        super::combat_threat_map::add_threat_from_ref(
            e,
            crate::word_as(manager),
            crate::word_as(this)
        )
    );
    if typed_call!(
        super::FAMILY,
        0x009b_4440,
        super::run_009b36f0::attached_reference(e, crate::word_as(this))
    ) == 0
    {
        return;
    }
    let target = typed_call!(
        super::FAMILY,
        0x009b_4440,
        super::run_009b36f0::attached_reference(e, crate::word_as(this))
    );
    if !is_actor(e, target) {
        return;
    }
    let actor = typed_call!(
        super::FAMILY,
        0x009b_4440,
        super::run_009b36f0::attached_reference(e, crate::word_as(this))
    );
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) == 0 {
        return;
    }
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(process, 0x384, &args![1u32]);
    let topic = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_a2d0,
        crate::forms::record_values::tes_topic_get_topic(
            e,
            crate::word_as(2u32),
            crate::word_as(5u32)
        )
    ))
    .u32();
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(process, 0x2A4, &args![actor, topic, 0u32, 0u32, 0u32, 0u32]);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
    e.vcall(process, 0x44, &args![actor, 0u32, 2u32, 1u32, 1u32, 1u32]);
}

// Typed from 009bf370
pub fn fn_009bf370(e: &mut Engine, this: Ptr<Projectile>, delta: f32, x: u32, y: u32, z: u32) {
    let position = e.vcall(this.addr(), 0x1F4, &args![]).u32();
    let before = point_words(e, position);
    let mut delta = delta;
    let shooter = e.get(this, Projectile::pShooter);
    if shooter != 0 && is_actor(e, shooter) {
        let shooter = e.get(this, Projectile::pShooter);
        let value = e.vcall(shooter + 0xA4, 8, &args![0x33u32]).i32();
        if value > 0 {
            let scale = f64::from(typed_call!(
                crate::interface::FAMILY,
                0x0071_6440,
                crate::interface::fields::interfacemanager_read_timer_rate(e)
            ));
            delta = ((x87_step(1.0) / scale) * delta as f64).single();
        }
    }
    e.with_stack(3 * NI_POINT3_SIZE + NI_POINT3_SIZE, |e, locals| {
        let target = locals.addr();
        let old = target + NI_POINT3_SIZE;
        let new = old + NI_POINT3_SIZE;
        let difference = new + NI_POINT3_SIZE;
        e.mem.set_u32(target, x);
        e.mem.set_u32(target + 4, y);
        e.mem.set_u32(target + 8, z);
        typed_call!(
            super::FAMILY,
            0x0092_f260,
            super::mobile_object::move_by(
                e,
                crate::word_as(this),
                crate::word_as(x87_quiet(delta)),
                crate::word_as(target),
                0xFu32
            )
        );
        for (i, word) in (0u32..).zip(before.iter()) {
            e.mem.set_u32(old + 4 * i, *word);
        }
        let position = e.vcall(this.addr(), 0x1F4, &args![]).u32();
        copy_point(e, new, position);
        let result = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(new),
                crate::word_as(difference),
                crate::word_as(old)
            )
        )
        .addr();
        let [dx, dy, dz] = point_words(e, result);
        typed_call!(FAMILY, 0x009c_4e60, fn_009c4e60(e, this, dx, dy, dz, true));
    });
}

/// Sets a debug colour (`NiColorA` constructor `00414430`: r, g, b, a) in a
/// temporary and copies it into `color`.
fn debug_color(e: &mut Engine, color: u32, rgba: [f32; 4]) {
    e.with_stack(0x10, |e, temporary| {
        let made = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(temporary),
                crate::word_as(rgba[0]),
                crate::word_as(rgba[1]),
                crate::word_as(rgba[2]),
                crate::word_as(rgba[3])
            )
        );
        for offset in [0, 4, 8, 12] {
            let word = e.mem.u32(made + offset);
            e.mem.set_u32(color + offset, word);
        }
    });
}

/// The name a reference reports for the VATS debug lines: virtual +0x130
/// when `00474cb0` returns nonzero, else `0055d520`.
fn debug_reference_name(e: &mut Engine, reference: u32) -> u32 {
    if e.call(0x0047_4cb0, &args![reference]).u32() != 0 {
        e.vcall(reference, 0x130, &args![]).u32()
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
        )
    }
}

/// The name of a scene-graph object for the VATS debug lines (`00413f40`,
/// then `0043b1b0`), or the empty string at `01011584` for null.
fn debug_part_name(e: &mut Engine, object: u32) -> u32 {
    if object == 0 {
        return 0x0101_1584;
    }
    let name = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(object))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(name))
    )
}

// Typed from 009bf5a0
#[allow(clippy::too_many_arguments)]
pub fn projectile_add_impact(
    e: &mut Engine,
    this: Ptr<Projectile>,
    collidee: u32,
    location: Ptr,
    normal: Ptr,
    collidable: u32,
    shape_key: u32,
    material: u32,
) -> bool {
    let block = allocate(e, 0x30);
    let impact = if block != 0 {
        typed_call!(FAMILY, 0x009b_ffb0, fn_009bffb0(e, Ptr::new(block))).addr()
    } else {
        0
    };
    let data: Ptr<ImpactData> = Ptr::new(impact);
    e.with_stack(4, |e, impact_slot| {
        e.mem.set_u32(impact_slot.addr(), impact);
        let desired = e.get(this, Projectile::pDesiredTarget);
        if test_flags(e, this, 0x1000)
            && desired != 0
            && e.get(data, ImpactData::pCollidee) != desired
        {
            redirect_impact_to_desired_target(e, this, data);
        } else {
            fill_impact(
                e, this, data, collidee, location, normal, collidable, shape_key, material,
            );
        }

        let mut vats_hit = true;
        if bool_setting(e, SETTING_DEBUG_VATS_TARGETING)
            && typed_call!(
                super::FAMILY,
                0x008d_8b80,
                super::fields::middle_high_process_get_current_furniture(e, crate::word_as(this))
            )
            .addr()
                != 0
        {
            vats_hit = log_vats_hit(e, this, collidee, collidable);
        }
        let hit = e.get(data, ImpactData::pCollidee);
        if hit != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_4db0,
                crate::cell_refs::refr_lifecycle::set_targeted(e, crate::word_as(hit), 1u8)
            );
        }
        if e.vcall(this.addr(), 0x304, &args![]).u32() == 5 && !this.is_null() {
            count_beam_hit(e, this, data);
        }
        if bool_setting(e, SETTING_DEBUG_IMPACTS) || bool_setting(e, SETTING_DEBUG_VATS_TARGETING) {
            draw_impact_debug(e, data, vats_hit);
        }
        crate::forms::unplaced_a_005::prepend(e, this.byte_add(IMPACT_LIST), impact_slot);
    });
    true
}

fn redirect_impact_to_desired_target(e: &mut Engine, this: Ptr<Projectile>, data: Ptr<ImpactData>) {
    let target = e.get(this, Projectile::pDesiredTarget);
    e.set(data, ImpactData::pCollidee, target);
    e.set(data, ImpactData::pTargetWorldObject, 0);
    let position = e.vcall(target, 0x1F4, &args![]).u32();
    copy_point(e, data.addr() + 4, position);
    e.with_stack(NI_POINT3_SIZE, |e, local| {
        let direction = typed_call!(
            crate::pathing::FAMILY,
            0x004a_0bd0,
            crate::pathing::point::negated(
                e,
                crate::word_as(this.byte_add(MOVEMENT_DIRECTION)),
                crate::word_as(local)
            )
        )
        .addr();
        copy_point(e, data.addr() + 0x10, direction);
    });
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_0c10,
        crate::dispatch::math::normalize(e, crate::word_as(data.byte_add(0x10)))
    );
    e.set(data, ImpactData::eDamageLimb, 0);
    e.set(data, ImpactData::eMaterial, 0);
    let target = e.get(this, Projectile::pDesiredTarget);
    if !is_actor(e, target) {
        return;
    }
    e.set(data, ImpactData::eMaterial, 6);
    let actor = e.get(this, Projectile::pDesiredTarget);
    let [lx, ly, lz] = point_words(e, data.addr() + 4);
    let part = e.with_stack(NI_POINT3_SIZE, |e, local| {
        let start = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(data.byte_add(4)),
                crate::word_as(local),
                crate::word_as(this.byte_add(MOVEMENT_DIRECTION))
            )
        )
        .addr();
        let [sx, sy, sz] = point_words(e, start);
        typed_call!(
            super::FAMILY,
            0x008b_3d70,
            super::actor_dismember::ray_hit_value(
                e,
                crate::word_as(actor),
                crate::word_as(sx),
                crate::word_as(sy),
                crate::word_as(sz),
                crate::word_as(lx),
                crate::word_as(ly),
                crate::word_as(lz)
            )
        )
    });
    if part != 0 {
        let limb = engine_core::abi::RetVal::into_ret(typed_call!(
            super::FAMILY,
            0x008b_3ef0,
            super::actor_dismember::hit_location_for_node(
                e,
                crate::word_as(actor),
                crate::word_as(part)
            )
        ))
        .u32();
        e.set(data, ImpactData::eDamageLimb, limb);
        let collision = typed_call!(
            crate::dispatch::FAMILY,
            0x0068_38b0,
            crate::dispatch::scene::collision_word(e, crate::word_as(part))
        );
        let world_object = if typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_a820,
            crate::distant_terrain::runs::held_at_10(e, crate::word_as(collision))
        ) != 0
        {
            let body = typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_a820,
                crate::distant_terrain::runs::held_at_10(e, crate::word_as(collision))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0062_0b80,
                crate::dispatch::scene::word_8(e, crate::word_as(body))
            )
        } else {
            0
        };
        e.set(data, ImpactData::pTargetWorldObject, world_object);
    }
    let world_object = e.get(data, ImpactData::pTargetWorldObject);
    if world_object != 0 {
        e.call(0x00c9_0510, &args![world_object]);
    }
}

#[allow(clippy::too_many_arguments)]
fn fill_impact(
    e: &mut Engine,
    _this: Ptr<Projectile>,
    data: Ptr<ImpactData>,
    collidee: u32,
    location: Ptr,
    normal: Ptr,
    collidable: u32,
    shape_key: u32,
    material: u32,
) {
    e.set(data, ImpactData::pCollidee, collidee);
    copy_point(e, data.addr() + 4, location.addr());
    copy_point(e, data.addr() + 0x10, normal.addr());
    let world_object = if collidable != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x004b_59d0,
            crate::forms::methods::globalfunc_get_step_2(e, crate::word_as(collidable))
        )
    } else {
        0
    };
    e.set(data, ImpactData::pTargetWorldObject, world_object);
    if world_object != 0 {
        e.call(0x00c9_0510, &args![world_object]);
        if collidee != 0
            && is_actor(e, collidee)
            && engine_core::abi::RetVal::into_ret(typed_call!(
                crate::forms::FAMILY,
                0x004b_5980,
                crate::forms::operations::globalfunc_query_step(e, crate::word_as(collidable))
            ))
            .u32()
                == 1
        {
            let shape = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b540,
                crate::dispatch::scene::handle_3d(e, crate::word_as(collidable))
            );
            let shape_holds = e.with_stack(4, |e, local| {
                let wrapped = typed_call!(
                    crate::dispatch::FAMILY,
                    0x008c_71b0,
                    crate::dispatch::refs::store_word(
                        e,
                        crate::word_as(local),
                        crate::word_as(shape)
                    )
                )
                .addr();
                typed_call!(
                    crate::havok::FAMILY,
                    0x0062_4070,
                    crate::havok::filter::biped_layer(e, crate::word_as(wrapped))
                )
            });
            if shape_holds {
                let node = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004b_5820,
                    crate::forms::file_records::get_av_object_for_collidable(
                        e,
                        crate::word_as(collidable)
                    )
                );
                let hit = e.vcall(node, 0xC, &args![]).u32();
                let limb = engine_core::abi::RetVal::into_ret(typed_call!(
                    super::FAMILY,
                    0x008b_3ef0,
                    super::actor_dismember::hit_location_for_node(
                        e,
                        crate::word_as(collidee),
                        crate::word_as(hit)
                    )
                ))
                .u32();
                e.set(data, ImpactData::eDamageLimb, limb);
            }
        }
    }
    let mut resolved = material;
    if collidable != 0 && material == 0x24 {
        let shape = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b540,
            crate::dispatch::scene::handle_3d(e, crate::word_as(collidable))
        );
        let type_one = e.with_stack(4, |e, local| {
            let wrapped = typed_call!(
                crate::dispatch::FAMILY,
                0x008c_71b0,
                crate::dispatch::refs::store_word(e, crate::word_as(local), crate::word_as(shape))
            )
            .addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3a20,
                crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(wrapped))
            ) == 1
        });
        if type_one {
            let tes: u32 = e.global(TES);
            resolved = typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_7880,
                crate::cell_refs::tes::fn_00457880(
                    e,
                    crate::word_as(tes),
                    crate::word_as(location)
                )
            );
        } else {
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, collidable));
            let shape = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3a40,
                crate::cell_refs::methods::bgsdecalmanager_get(e, crate::word_as(node))
            );
            if shape != 0 {
                resolved = typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_4f10,
                    crate::havok::methods::bhkshape_get_slot(
                        e,
                        crate::word_as(shape),
                        crate::word_as(shape_key)
                    )
                );
            }
        }
        let shape = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b540,
            crate::dispatch::scene::handle_3d(e, crate::word_as(collidable))
        );
        let kind = e.with_stack(4, |e, local| {
            let wrapped = typed_call!(
                crate::dispatch::FAMILY,
                0x008c_71b0,
                crate::dispatch::refs::store_word(e, crate::word_as(local), crate::word_as(shape))
            )
            .addr();
            typed_call!(
                crate::havok::FAMILY,
                0x0043_b4d0,
                crate::havok::filter::layer_of(e, crate::word_as(wrapped))
            )
        });
        if kind == 0xB {
            resolved = 8;
        }
    }
    e.set(data, ImpactData::eMaterial, resolved);
    if resolved == 8 {
        let size = float_global(e, 0x0101_3ea4);
        if !typed_call!(
            super::FAMILY,
            0x008c_7aa0,
            super::actor_update::thread_is_special(e)
        ) {
            let [x, y, z] = point_words(e, location.addr());
            let tes: u32 = e.global(TES);
            let water = typed_call!(
                crate::multibound::FAMILY,
                0x0070_ec90,
                crate::multibound::getters::word_at_64(e, crate::word_as(tes))
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_8510,
                crate::cell_refs::water::tes_water_system_add_ripple(
                    e,
                    crate::word_as(water),
                    crate::word_as(x),
                    crate::word_as(y),
                    crate::word_as(z),
                    crate::word_as(size)
                )
            );
        } else {
            let queue = typed_call!(
                super::FAMILY,
                0x0045_37b0,
                super::actor_update::current_object(e)
            );
            typed_call!(
                crate::task_queue::FAMILY,
                0x0087_b760,
                crate::task_queue::interface::task_queue_interface_queue_add_ripple(
                    e,
                    crate::word_as(queue),
                    crate::word_as(size),
                    crate::word_as(location)
                )
            );
        }
    }
}

/// The VATS targeting debug log; returns whether the hit reference and part
/// are the VATS target's.
fn log_vats_hit(e: &mut Engine, this: Ptr<Projectile>, collidee: u32, collidable: u32) -> bool {
    let hit_part = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_5820,
        crate::forms::file_records::get_av_object_for_collidable(e, crate::word_as(collidable))
    );
    let vats_target = typed_call!(
        super::FAMILY,
        0x008d_8b80,
        super::fields::middle_high_process_get_current_furniture(e, crate::word_as(this))
    )
    .addr();
    let node = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, vats_target + 4)
    );
    let first = { let arg0 = node; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5260, crate::forms::impact_records::find_first_collision_object(e, crate::word_as(arg0)); registers arg0) }.u32();
    let target_part = if first != 0 {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, first))
    } else {
        0
    };
    let vats_target = typed_call!(
        super::FAMILY,
        0x008d_8b80,
        super::fields::middle_high_process_get_current_furniture(e, crate::word_as(this))
    )
    .addr();
    let target = e.mem.u32(vats_target);
    let success = collidee == target && hit_part == target_part;
    let result = if success { 0x0109_048cu32 } else { 0x0109_045c };
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0109_0434u32, result);
    let name = debug_reference_name(e, target);
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, target));
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0109_041cu32, name, form_id);
    let part = debug_part_name(e, target_part);
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0109_040cu32, part);
    let hit_id = if collidee != 0 {
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, collidee))
    } else {
        0
    };
    let hit_name = if collidee != 0 {
        debug_reference_name(e, collidee)
    } else {
        0x0103_b168
    };
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0109_0474u32, hit_name, hit_id);
    let part = debug_part_name(e, hit_part);
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0109_0464u32, part);
    success
}

fn count_beam_hit(e: &mut Engine, this: Ptr<Projectile>, data: Ptr<ImpactData>) {
    let hits = typed_call!(FAMILY, 0x009c_0070, fn_009c0070(e, this.cast())) as i32;
    let limit = f64::from(typed_call!(
        super::FAMILY,
        0x0088_5bd0,
        super::actor_p2_speed::float_d8(e, crate::word_as(this))
    ));
    let weapon = typed_call!(
        crate::scene::FAMILY,
        0x0047_6c90,
        crate::scene::frame::word_at_f8(e, crate::word_as(this))
    );
    let rate = f64::from(typed_call!(
        crate::magic::FAMILY,
        0x0082_1640,
        crate::magic::fields::magicshaderhiteffect_read_f32_at_134(e, crate::word_as(weapon))
    ));
    if (x87_step(hits as f64) / rate).value() < limit {
        let shooter = typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        );
        if shooter != 0 {
            e.vcall(shooter, 0x3F0, &args![1u32]);
        }
        typed_call!(
            FAMILY,
            0x009c_0050,
            fn_009c0050(e, this.cast(), hits.wrapping_add(1) as u32)
        );
        let collidee = e.get(data, ImpactData::pCollidee);
        let do_damage = collidee != 0 && is_actor(e, collidee);
        e.set(data, ImpactData::bDoDamage, do_damage);
        if beam_ammo_count(e, shooter) < 1 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x009a_b9a0,
                crate::dispatch::forward::continuous_beam_projectile_set_kill(
                    e,
                    crate::word_as(this),
                    crate::word_as(shooter)
                )
            );
        }
    } else {
        e.set(data, ImpactData::bDoDamage, false);
    }
}

/// The shooter's loaded count after a beam's shot (`0x9BFD6B`, `Actor::GetAmmoCount` `008a88b0`).
fn beam_ammo_count(e: &mut Engine, shooter: u32) -> i32 {
    engine_core::abi::RetVal::into_ret(typed_call!(
        super::FAMILY,
        0x008a_88b0,
        super::actor_ammo::clip_count(e, crate::word_as(shooter))
    ))
    .i32()
}

fn draw_impact_debug(e: &mut Engine, data: Ptr<ImpactData>, vats_hit: bool) {
    let alpha = float_global(e, 0x0101_e2bc);
    let strong_alpha = float_global(e, 0x0102_3934);
    let half = float_global(e, 0x0101_6248);
    let marker_size = float_global(e, 0x0101_712c);
    let normal_length = float_global(e, 0x0104_e0e8);
    e.with_stack(0x10 + 2 * NI_POINT3_SIZE, |e, locals| {
        let color = locals.addr();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(color),
                0.0f32,
                0.0f32,
                1.0f32,
                crate::word_as(alpha)
            )
        );
        let collidee = e.get(data, ImpactData::pCollidee);
        if collidee != 0 && is_actor(e, collidee) {
            debug_color(e, color, [0.0, 1.0, 0.0, alpha]);
        }
        if !vats_hit {
            debug_color(e, color, [1.0, 0.0, 0.0, strong_alpha]);
        }
        if e.get(data, ImpactData::bDoDamage) {
            debug_color(e, color, [half, 0.0, 0.0, strong_alpha]);
        }
        let marker = { let arg0 = marker_size; let arg1 = color; let arg2 = 1u32; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_29b0, crate::forms::impact_records::make_tri_point(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2)); registers arg0, arg1, arg2) }.u32();
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(marker))
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(marker),
                crate::word_as(data.byte_add(4))
            )
        );
        let time = setting_float(e, SETTING_DEBUG_OBJECT_TIME);
        let tes: u32 = e.global(TES);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8e20,
            crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                e,
                crate::word_as(tes),
                crate::word_as(marker),
                crate::word_as(time)
            )
        );
        let scaled = color + 0x10;
        let end = scaled + NI_POINT3_SIZE;
        let scaled = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(data.byte_add(0x10)),
                crate::word_as(scaled),
                crate::word_as(normal_length)
            )
        )
        .addr();
        let end = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(data.byte_add(4)),
                crate::word_as(end),
                crate::word_as(scaled)
            )
        )
        .addr();
        let line = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_3890, crate::forms::impact_records::build_segment(e, crate::word_as(data.byte_add(4)), crate::word_as(color), crate::word_as(end), crate::word_as(color), crate::word_as(1u32)); words data.byte_add(4), color, end, color, 1u32)).u32();
        let time = setting_float(e, SETTING_DEBUG_OBJECT_TIME);
        let tes: u32 = e.global(TES);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8e20,
            crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                e,
                crate::word_as(tes),
                crate::word_as(line),
                crate::word_as(time)
            )
        );
    });
}

// Typed from 009bc8f0
pub fn fn_009bc8f0(e: &mut Engine, this: Ptr<Projectile>) {
    if bool_setting(e, SETTING_DEBUG_VATS_TARGETING)
        && typed_call!(
            leaf::FAMILY,
            0x0082_56d0,
            leaf::both_words_zero(e, this.byte_add(IMPACT_LIST))
        )
        && typed_call!(
            super::FAMILY,
            0x008d_8b80,
            super::fields::middle_high_process_get_current_furniture(e, crate::word_as(this))
        )
        .addr()
            != 0
    {
        let vats_target = typed_call!(
            super::FAMILY,
            0x008d_8b80,
            super::fields::middle_high_process_get_current_furniture(e, crate::word_as(this))
        )
        .addr();
        let node = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, vats_target + 4)
        );
        let first = { let arg0 = node; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5260, crate::forms::impact_records::find_first_collision_object(e, crate::word_as(arg0)); registers arg0) }.u32();
        let target_part = if first != 0 {
            typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, first))
        } else {
            0
        };
        let vats_target = typed_call!(
            super::FAMILY,
            0x008d_8b80,
            super::fields::middle_high_process_get_current_furniture(e, crate::word_as(this))
        )
        .addr();
        let target = e.mem.u32(vats_target);
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0109_0434u32, 0x0109_045cu32);
        let name = debug_reference_name(e, target);
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, target));
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0109_041cu32, name, form_id);
        let part = debug_part_name(e, target_part);
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0109_040cu32, part);
    }
    if u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(this))
    )) == 0x3E
    {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007f_6a20,
            crate::interface::vatsmenu::fn_007f6a20(e, crate::word_as(this))
        );
    }
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let game: u32 = e.global(0x011c_3f2c);
    if typed_call!(
        crate::save::FAMILY,
        0x0046_9860,
        crate::save::refs::is_created_id(e, crate::word_as(game), crate::word_as(form_id))
    ) {
        e.vcall(this.addr(), 0xC4, &args![1u32]);
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_4400,
            crate::cell_refs::object_refr_p4::tes_object_refr_disable(e, crate::word_as(this))
        );
    }
}

/// Allocates `size` bytes and runs the projectile subclass `constructor` on
/// them with the eight launch words; null when the allocation fails.
fn make_projectile(e: &mut Engine, size: u32, constructor: u32, launch: &[u32; 8]) -> u32 {
    let block = allocate(e, size);
    if block == 0 {
        return 0;
    }
    let mut words = vec![block];
    words.extend_from_slice(launch);
    e.call(constructor, &words).u32()
}

/// `00966a00(projectile, value)` with the product rounded to `float`.
fn set_speed(e: &mut Engine, projectile: u32, value: f64) {
    typed_call!(
        super::FAMILY,
        0x0096_6a00,
        super::playercharacter_p3::fn_00966a00(
            e,
            crate::word_as(projectile),
            crate::word_as(to_float(value))
        )
    );
}

// Typed from 009bca60
#[allow(clippy::too_many_arguments)]
pub fn fn_009bca60(
    e: &mut Engine,
    base_object: Ptr,
    shooter: u32,
    owner: u32,
    weapon: u32,
    x: u32,
    y: u32,
    z: u32,
    angle_z: f32,
    angle_x: f32,
    pick_cache: u32,
    desired_target: u32,
    flag_1000: u8,
    flag_20000: u8,
    spread_heading: f32,
    spread_looking: f32,
    slot_228_value: u32,
) -> Ptr<Projectile> {
    let mut projectile = 0u32;
    let mut fresh = true;
    let launch = [
        base_object.addr(),
        shooter,
        weapon,
        x,
        y,
        z,
        x87_quiet(angle_z).to_bits(),
        x87_quiet(angle_x).to_bits(),
    ];
    if !base_object.is_null() {
        match engine_core::abi::RetVal::into_ret(typed_call!(
            crate::forms::FAMILY,
            0x004f_d4f0,
            crate::forms::fields::read_u32_at_60_1(e, crate::word_as(base_object))
        ))
        .i32()
        {
            0x10000 => projectile = make_projectile(e, 0x160, 0x009b_7af0, &launch),
            0x20000 => projectile = make_projectile(e, 0x154, 0x009b_4020, &launch),
            0x40000 => projectile = make_projectile(e, 0x154, 0x0097_9070, &launch),
            0x100000 => projectile = make_projectile(e, 0x158, 0x009a_b090, &launch),
            0x80000 => {
                projectile = typed_call!(
                    FAMILY,
                    0x009b_d780,
                    fn_009bd780(e, shooter, base_object.addr())
                )
                .addr();
                if projectile != 0 {
                    typed_call!(
                        super::FAMILY,
                        0x009b_3400,
                        super::run_009b30b0::flame_clear_impacts(e, crate::word_as(projectile))
                    );
                    fresh = false;
                } else {
                    projectile = make_projectile(e, 0x158, 0x009b_31f0, &launch);
                }
            }
            _ => {}
        }
    }

    let player: u32 = e.global(PLAYER);
    if shooter == player && weapon != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
        let item = e.vcall(process, 0x148, &args![]).u32();
        if item != 0 && e.call(0x004b_da70, &args![item, 9u32]).bool() {
            let speed = f64::from(typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_3700,
                crate::cell_refs::tes::fn_00453700(e, crate::word_as(projectile))
            ));
            let value = f64::from(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_cf60,
                crate::forms::inventory_updates::tes_object_weap_get_mod_effect_value(
                    e,
                    crate::word_as(weapon),
                    crate::word_as(9u32),
                    crate::word_as(0u32)
                )
            ));
            set_speed(e, projectile, value * speed);
        }
        if engine_core::abi::RetVal::into_ret(typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6390,
            crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(weapon))
        ))
        .u32()
            == 0xD
        {
            let required = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::facegen::FAMILY,
                0x0066_3b60,
                crate::facegen::ninode::grouping(e, crate::word_as(weapon))
            ))
            .i32();
            let player: u32 = e.global(PLAYER);
            let skill = thrower_strength(e, player);
            let difference = skill.wrapping_sub(required) as f64;
            let per_point = setting_float(e, 0x011c_f9c8);
            let factor = (x87_step(per_point as f64) * difference + 1.0).single();
            let speed = f64::from(typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_3700,
                crate::cell_refs::tes::fn_00453700(e, crate::word_as(projectile))
            ));
            set_speed(e, projectile, (x87_step(speed) * factor as f64).value());
        }
    }

    if projectile != 0 && shooter != 0 && is_actor(e, shooter) {
        let factor = e.with_stack(4, |e, value| {
            e.mem.set_f32(value.addr(), 1.0);
            e.call(0x005e_58f0, &args![0x3Bu32, shooter, weapon, value]);
            e.mem.f32(value.addr())
        });
        if factor as f64 != 1.0 {
            let speed = f64::from(typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_3700,
                crate::cell_refs::tes::fn_00453700(e, crate::word_as(projectile))
            ));
            set_speed(e, projectile, (x87_step(speed) * factor as f64).value());
        }
        if e.vcall(shooter + 0xA4, 8, &args![0x33u32]).i32() > 0 {
            let speed = f64::from(typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_3700,
                crate::cell_refs::tes::fn_00453700(e, crate::word_as(projectile))
            ));
            let divisor = f64::from(typed_call!(
                crate::interface::FAMILY,
                0x0071_6440,
                crate::interface::fields::interfacemanager_read_timer_rate(e)
            ));
            set_speed(e, projectile, ((x87_step(1.0) / divisor) * speed).value());
        }
    }
    let this: Ptr<Projectile> = Ptr::new(projectile);
    if projectile != 0 {
        typed_call!(
            FAMILY,
            0x009b_d580,
            fn_009bd580(e, this, x87_quiet(spread_heading))
        );
        typed_call!(
            FAMILY,
            0x009b_d5a0,
            fn_009bd5a0(e, this, x87_quiet(spread_looking))
        );
    }
    if projectile != 0 {
        typed_call!(crate::scripts::FAMILY, 0x005d_e0a0, crate::scripts::methods::tesscriptfunctions_clear_offset_2(e, crate::word_as(this), 0x20000u32, crate::word_as(flag_20000 as u32)); words this, 0x20000u32, flag_20000 as u32);
    }
    if projectile != 0 && fresh {
        if shooter != 0 && is_actor(e, shooter) {
            let block = allocate(e, 0x1C);
            let cause = if block != 0 {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0066_e010,
                    crate::forms::component_queries::construct(
                        e,
                        crate::word_as(block),
                        crate::word_as(shooter)
                    )
                )
                .addr()
            } else {
                0
            };
            e.vcall(projectile, 0x164, &args![cause]);
        }
        typed_call!(FAMILY, 0x009b_d560, fn_009bd560(e, this, pick_cache));
        let player: u32 = e.global(PLAYER);
        if shooter == player {
            let object = typed_call!(
                crate::forms::FAMILY,
                0x0058_db10,
                crate::forms::bgs_default_object_manager::get_default_object(e, 6u32)
            );
            if object != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7ad0,
                    crate::cell_refs::refr_ownership::set_owner(
                        e,
                        crate::word_as(this),
                        crate::word_as(object)
                    )
                );
            }
            if typed_call!(
                crate::forms::FAMILY,
                0x004c_0bf0,
                crate::forms::operations::inventorychanges_test_in_order(e, crate::word_as(weapon))
            ) {
                let offset = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(e, 0x011c_f32cu32)
                );
                let scale = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(e, 0x011c_ee00u32)
                );
                let player: u32 = e.global(PLAYER);
                let value = typed_call!(FAMILY, 0x009b_d540, fn_009bd540(e, Ptr::new(player)));
                let value = (x87_step(value as f64) * e.mem.f32(scale) as f64
                    + e.mem.f32(offset) as f64)
                    .single();
                let clamped = to_float(f64::from(typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_ebd0,
                    crate::draw_f::helpers::float_min(e, 1.0f32, crate::word_as(value))
                )));
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0058_6130,
                    crate::cell_refs::records::set_tes_world_space_f_default_water_height(
                        e,
                        crate::word_as(this),
                        crate::word_as(clamped)
                    )
                );
            }
        }
        if owner != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0097_f720,
                crate::ai::combat_decisions::notify_combat_state(
                    e,
                    crate::word_as(owner),
                    crate::word_as(this)
                )
            );
        }
        if desired_target != 0 {
            e.set(this, Projectile::pDesiredTarget, desired_target);
        }
        if flag_1000 != 0 {
            set_flags(e, this, 0x1000, true);
        }
        if slot_228_value != 0 {
            e.vcall(projectile, 0x228, &args![slot_228_value]);
        }
        e.vcall(projectile, 0x308, &args![]);
    }

    if projectile != 0
        && !base_object.is_null()
        && typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(base_object))
        ) != 0
    {
        let silent = typed_call!(FAMILY, 0x009b_c870, fn_009bc870(e, base_object))
            || (typed_call!(
                super::FAMILY,
                0x0097_5300,
                super::process_lists::fn_00975300(e, crate::word_as(base_object))
            ) && !(f64::from(typed_call!(
                crate::game_update::FAMILY,
                0x0045_cd80,
                crate::game_update::tes_settings::world_space_water_height(
                    e,
                    crate::word_as(base_object)
                )
            )) <= 0.0));
        if !silent {
            start_launch_sound(e, this, base_object, shooter);
        }
        if test_flags(e, this, 1) {
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8830,
                crate::bs_audio::handle::play(
                    e,
                    crate::word_as(this.byte_add(SOUND_HANDLE)),
                    crate::word_as(1u32)
                )
            );
            e.set(this, Projectile::bSoundFired, true);
        }
    } else if projectile != 0 && test_flags(e, this, 1) {
        e.set(this, Projectile::bSoundFired, true);
    }

    if e.global::<u8>(0x011f_20a4) != 0
        && projectile != 0
        && e.vcall(projectile, 0x1D0, &args![]).u32() != 0
    {
        draw_launch_debug(e, this);
    }
    if projectile != 0 {
        let manager: u32 = e.global(0x011f_1958);
        let manager = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(manager))
        );
        typed_call!(
            super::FAMILY,
            0x009a_52f0,
            super::combat_threat_map::add_threat_from_ref(
                e,
                crate::word_as(manager),
                crate::word_as(this)
            )
        );
    }
    this
}

/// The player's Strength for a thrown weapon's speed (`009bca60`, `0x9BCEA7`: the actor value owner
/// +0xA4, slot 8 with 5).
fn thrower_strength(e: &mut Engine, player: u32) -> i32 {
    e.vcall(player + 0xA4, 8, &args![5u32]).i32()
}

/// The launch sound of `009bca60`: the base object's sound (`004fd3e0`)
/// through `BSAudio::GetSoundHandleByFilename` (`00ad7480` on the
/// instance `00453a70` returns, flags 0x40000012) into a temporary handle,
/// assigned to `sndHandle` (`00418900`), positioned at the shooter
/// (`0068a7d0`), following the 3D (`BSSoundHandle::SetObjectToFollow`),
/// with `fSoundDist` 100 times the sound's `00553b90` byte.
fn start_launch_sound(e: &mut Engine, this: Ptr<Projectile>, base_object: Ptr, shooter: u32) {
    let sound = typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(base_object))
    );
    let sound_again = typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(base_object))
    );
    let file = typed_call!(
        crate::dispatch::FAMILY,
        0x0051_1840,
        crate::dispatch::forward::forward_to_member_get_location_name(
            e,
            crate::word_as(sound_again)
        )
    );
    e.with_stack(0xC, |e, temporary| {
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let handle = typed_call!(
            crate::audio::FAMILY,
            0x00ad_7480,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_filename(
                e,
                crate::word_as(audio),
                crate::word_as(temporary),
                crate::word_as(file),
                0x4000_0012u32,
                crate::word_as(sound)
            )
        )
        .addr();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(this.byte_add(SOUND_HANDLE)),
                crate::word_as(handle)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
    });
    let position = e.vcall(shooter, 0x1F4, &args![]).u32();
    typed_call!(
        crate::magic::FAMILY,
        0x0068_a7d0,
        crate::magic::methods::bstempeffectparticle_invoke_bs_sound_handle_set_position(
            e,
            crate::word_as(this.byte_add(SOUND_HANDLE)),
            crate::word_as(position)
        )
    );
    let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8f20,
        crate::bs_audio::handle::set_object_to_follow(
            e,
            crate::word_as(this.byte_add(SOUND_HANDLE)),
            crate::word_as(root)
        )
    );
    let sound = typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(base_object))
    );
    let range = typed_call!(
        crate::game_update::FAMILY,
        0x0055_3b90,
        crate::game_update::cells::sound_range(e, crate::word_as(sound))
    );
    e.set(this, Projectile::fSoundDist, (range as i32 * 100) as f32);
}

/// The launch debug drawing of `009bca60`: a red marker at the 3D's
/// translation (`0045bb80`) and a yellow line from it along the rotation
/// `004a0c90` builds from virtual +0x2BC, length `01013974`.
fn draw_launch_debug(e: &mut Engine, this: Ptr<Projectile>) {
    let alpha = float_global(e, 0x0101_8180);
    let marker_size = float_global(e, 0x0101_e570);
    let length = float_global(e, 0x0101_3974);
    e.with_stack(0x10 + 0x24 + 3 * NI_POINT3_SIZE, |e, locals| {
        let color = locals.addr();
        let rotation = color + 0x10;
        let forward = rotation + 0x24;
        let direction = forward + NI_POINT3_SIZE;
        let end = direction + NI_POINT3_SIZE;
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(color),
                1.0f32,
                0.0f32,
                0.0f32,
                crate::word_as(alpha)
            )
        );
        let marker = { let arg0 = marker_size; let arg1 = color; let arg2 = 1u32; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_29b0, crate::forms::impact_records::make_tri_point(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2)); registers arg0, arg1, arg2) }.u32();
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(marker))
        );
        let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
        let position = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(root))
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(marker),
                crate::word_as(position)
            )
        );
        let time = setting_float(e, SETTING_DEBUG_OBJECT_TIME);
        let tes: u32 = e.global(TES);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8e20,
            crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                e,
                crate::word_as(tes),
                crate::word_as(marker),
                crate::word_as(time)
            )
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
        let heading = to_float(e.vcall(this.addr(), 0x2BC, &args![0u32]).f64());
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_0c90, crate::cell_refs::bgsdecalmanager::fn_004a0c90(e, crate::word_as(rotation), crate::word_as(heading)));
        debug_color(e, color, [1.0, 1.0, 0.0, alpha]);
        let forward = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, forward, 0.0f32, length, 0.0f32)
        );
        let direction = e
            .call(0x004b_4500, &args![rotation, direction, forward])
            .u32();
        let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
        let position = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(root))
        );
        let end = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(position),
                crate::word_as(end),
                crate::word_as(direction)
            )
        )
        .addr();
        let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
        let position = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(root))
        );
        let line = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_3890, crate::forms::impact_records::build_segment(e, crate::word_as(position), crate::word_as(color), crate::word_as(end), crate::word_as(color), crate::word_as(1u32)); words position, color, end, color, 1u32)).u32();
        let time = setting_float(e, SETTING_DEBUG_OBJECT_TIME);
        let tes: u32 = e.global(TES);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8e20,
            crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                e,
                crate::word_as(tes),
                crate::word_as(line),
                crate::word_as(time)
            )
        );
    });
}

// Typed from 009bda10
pub fn fn_009bda10(e: &mut Engine, this: Ptr<Projectile>) {
    let game: u32 = e.global(0x011d_df38);
    let loaded = typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(game))
    ) || typed_call!(leaf::FAMILY, 0x0057_6d30, leaf::form_flag_200000(e, this))
        || test_flags(e, this, 0x10000);
    if typed_call!(
        crate::scene::FAMILY,
        0x0047_6c90,
        crate::scene::frame::word_at_f8(e, crate::word_as(this))
    ) == 0
    {
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        let weapon = typed_call!(
            crate::forms::FAMILY,
            0x004f_d400,
            crate::forms::fields::read_u32_at_a0(e, crate::word_as(base))
        );
        typed_call!(FAMILY, 0x009b_df60, fn_009bdf60(e, this, weapon));
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_53d0,
        crate::forms::operations::bgs_destructible_object_form_is_destructible(
            e,
            crate::word_as(base)
        )
    ) {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_46a0,
            crate::forms::tesform::set_destructible(e, crate::word_as(this), true)
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), true)
    );
    set_flags(e, this, 0x10000, true);
    if typed_call!(
        crate::setup::FAMILY,
        0x0087_4480,
        crate::setup::pass::word_fc(e, crate::word_as(this))
    ) != 0
        && !loaded
    {
        let shooter = typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        );
        let value = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(shooter))
        );
        e.vcall(this.addr(), 0x228, &args![value]);
    }
    e.set(this, Projectile::bSendAlarm, false);
    let new_process = e.get(this, Projectile::pCurrentProcess) == 0;
    if new_process {
        let block = allocate(e, 0x46C);
        let process = if block != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008d_7510,
                crate::ai::high_process::high_process_high_process(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        e.set(this, Projectile::pCurrentProcess, process);
    }
    if !test_flags(e, this, 2) && e.get(this, Projectile::pCurrentProcess) != 0 {
        let process = e.get(this, Projectile::pCurrentProcess);
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process))
            .into_ret()
            .i32()
            <= 1
        {
            if e.vcall(this.addr(), 0x1D0, &args![]).u32() == 0 {
                typed_call!(FAMILY, 0x009b_dff0, projectile_init_3d(e, this));
            }
            e.vcall(this.addr(), 0x1C4, &args![]);
            if e.vcall(this.addr(), 0x1D0, &args![]).u32() != 0 {
                let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
                if e.vcall(root, 0x10, &args![]).u32() != 0 {
                    let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
                    let object = e.vcall(root, 0x10, &args![]).u32();
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_6ab0,
                        crate::forms::operations::bgsdestructibleobjectform_update_offset(
                            e,
                            crate::word_as(object)
                        )
                    );
                } else {
                    let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
                    let object = e.vcall(root, 0xC, &args![]).u32();
                    engine_core::typed_call!(
                        crate::shader::FAMILY,
                        0x00b6_bb30,
                        crate::shader::shader_util::fade_alpha(
                            e,
                            crate::word_as(object),
                            crate::word_as(1.0f32)
                        )
                    );
                }
            }
        }
    }
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    ) != 0
    {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_8230,
            crate::cell_refs::scene_effects::tes_object_cell_add_reference(
                e,
                crate::word_as(cell),
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
    }
    make_light(e, this);
    if !loaded {
        typed_call!(FAMILY, 0x009c_2ff0, fn_009c2ff0(e, this));
    }
    if new_process {
        typed_call!(
            super::FAMILY,
            0x0096_d450,
            super::process_lists::add_reference(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(this),
                0u32,
                0u32,
                0u32,
                0u32
            )
        );
    }
    if test_flags(e, this, 0x80) {
        let list = typed_call!(
            crate::forms::FAMILY,
            0x0046_10f0,
            crate::forms::unplaced_members::member_70(e, crate::word_as(PROCESS_LISTS))
        );
        if list != 0 {
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), this.addr());
                crate::forms::unplaced_a_005::prepend(e, list, slot);
            });
        }
    }
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let range = to_float(f64::from(typed_call!(
        super::FAMILY,
        0x009a_7c40,
        super::combat_utilities::los::float_at_6c(e, crate::word_as(base))
    )));
    e.set(this, Projectile::fRange, range);
    let shooter = e.get(this, Projectile::pShooter);
    if !loaded && shooter != 0 && is_actor(e, shooter) {
        let actor = e.get(this, Projectile::pShooter);
        if e.vcall(actor, 0x360, &args![]).bool()
            && (typed_call!(
                super::FAMILY,
                0x008b_bc10,
                super::actor_p6::iron_sights(e, crate::word_as(actor))
            ) != 0)
            && e.get(this, Projectile::pWeaponSource) != 0
        {
            let weapon = e.get(this, Projectile::pWeaponSource);
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_d010,
                crate::cell_refs::fields::bipedanim_test_bit_2_at_100(e, crate::word_as(weapon))
            ) {
                let scale = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(e, 0x011c_e5f4u32)
                );
                let range = e.get(this, Projectile::fRange);
                e.set(
                    this,
                    Projectile::fRange,
                    to_float(range as f64 * e.mem.f32(scale) as f64),
                );
            }
        }
    }
    let mut blocked = false;
    if !loaded && test_flags(e, this, 0x100) {
        blocked = typed_call!(
            FAMILY,
            0x009c_40c0,
            projectile_check_shot_behind_wall(e, this)
        );
    }
    if !typed_call!(FAMILY, 0x009b_df80, fn_009bdf80(e, this)) {
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        let timer = to_float(f64::from(typed_call!(
            crate::forms::FAMILY,
            0x0064_4790,
            crate::forms::fields::combatformulas_read_f32_at_80(e, crate::word_as(base))
        )));
        e.set(this, Projectile::fExplosionTimer, timer);
    }
    if !blocked && !loaded {
        typed_call!(FAMILY, 0x009c_0090, fn_009c0090(e, this));
        let player: u32 = e.global(PLAYER);
        if typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        ) == player
        {
            typed_call!(FAMILY, 0x009b_d860, projectile_aim_projectile(e, this));
        }
        typed_call!(FAMILY, 0x009b_eb00, fn_009beb00(e, this));
        if test_flags(e, this, 1) {
            typed_call!(FAMILY, 0x009b_ec90, fn_009bec90(e, this));
        }
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::forms::FAMILY,
        0x004f_d4f0,
        crate::forms::fields::read_u32_at_60_1(e, crate::word_as(base))
    ))
    .i32()
        == 0x40000
        || engine_core::abi::RetVal::into_ret(typed_call!(
            crate::forms::FAMILY,
            0x004f_d4f0,
            crate::forms::fields::read_u32_at_60_1(e, crate::word_as(base))
        ))
        .i32()
            == 0x100000
    {
        let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
        typed_call!(
            super::FAMILY,
            0x009a_be40,
            super::run_009ab9c0::mark_changed(e, crate::word_as(this), crate::word_as(root))
        );
    }
    e.vcall(this.addr(), 0x30C, &args![]);
    if e.vcall(this.addr(), 0x1D0, &args![]).u32() != 0 {
        let value = float_global(e, 0x011c_3c08);
        e.with_stack(NI_POINT3_SIZE, |e, local| {
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(local),
                    crate::word_as(value),
                    1u8,
                    0u8
                )
            );
            let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
            e.vcall(root, 0xA8, &args![local, 0u32]);
        });
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(PICK_CACHE)),
            engine_core::Ptr::new(0)
        )
    );
}

// Typed from 009bdf60
/// Sets `pWeaponSource`.
pub fn fn_009bdf60(e: &mut Engine, this: Ptr<Projectile>, weapon: u32) {
    e.set(this, Projectile::pWeaponSource, weapon);
}

// Typed from 009bdf80
pub fn fn_009bdf80(e: &mut Engine, this: Ptr<Projectile>) -> bool {
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if typed_call!(
        crate::dispatch::FAMILY,
        0x005d_e080,
        crate::dispatch::forward::tesscriptfunctions_forward_form_flag_test(
            e,
            crate::word_as(base)
        )
    ) {
        return true;
    }
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if !typed_call!(
        super::FAMILY,
        0x0097_5300,
        super::process_lists::fn_00975300(e, crate::word_as(base))
    ) {
        return false;
    }
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    f64::from(typed_call!(
        crate::game_update::FAMILY,
        0x0045_cd80,
        crate::game_update::tes_settings::world_space_water_height(e, crate::word_as(base))
    )) > 0.0
}

// Typed from 009be0a0
pub fn fn_009be0a0(e: &mut Engine, this: Ptr<Projectile>) {
    let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
    if root == 0 || e.get(this, Projectile::pCurrentProcess) == 0 {
        return;
    }
    let process = e.get(this, Projectile::pCurrentProcess);
    if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 0 {
        return;
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    let world = if cell != 0 {
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        )
    } else {
        0
    };
    if world == 0 {
        return;
    }
    if test_flags(e, this, 8) {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a0b0,
            crate::havok::display_streams::set_secondary_byte(
                e,
                crate::word_as(root),
                crate::word_as(0u32),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a350,
            crate::havok::display_streams::bhk_world_set_motion(
                e,
                crate::word_as(root),
                crate::word_as(4u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
        return;
    }
    let body = typed_call!(
        crate::forms::FAMILY,
        0x004a_8b00,
        crate::forms::methods::query_pointer_getter(e, crate::word_as(root))
    );
    if test_flags(e, this, 4) {
        add_physical_projectile(e, this, root, world, body);
    } else {
        add_character_controller(e, this, root, world, cell);
    }
}

/// The flag-4 branch of `009be0a0`.
fn add_physical_projectile(
    e: &mut Engine,
    this: Ptr<Projectile>,
    root: u32,
    world: u32,
    body: u32,
) {
    let mut body = body;
    let mut rigid_body = 0u32;
    let object = e.vcall(this.addr(), 0x1D0, &args![]).u32();
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_a350,
        crate::havok::display_streams::bhk_world_set_motion(
            e,
            crate::word_as(object),
            crate::word_as(1u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, 0x011c_e308u32)
    );
    if e.mem.f32(setting) as f64 != 0.0 {
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        let factor = f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x006d_2c20,
            crate::pathing::pathfind_accessors::min_distance(e, crate::word_as(base))
        ));
        if factor > 0.0 {
            let setting = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, 0x011c_e308u32)
            );
            let base = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            );
            let factor = f64::from(typed_call!(
                crate::pathing::FAMILY,
                0x006d_2c20,
                crate::pathing::pathfind_accessors::min_distance(e, crate::word_as(base))
            ));
            let value = to_float(factor * e.mem.f32(setting) as f64);
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_a120,
                crate::havok::display_streams::set_primary_float(
                    e,
                    crate::word_as(root),
                    crate::word_as(value),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        } else {
            let value = setting_float(e, 0x011c_e308);
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_a120,
                crate::havok::display_streams::set_primary_float(
                    e,
                    crate::word_as(root),
                    crate::word_as(value),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        }
    }
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, 0x011c_e5e8u32)
    );
    if e.mem.f32(setting) as f64 != 0.0 {
        let value = setting_float(e, 0x011c_e5e8);
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a190,
            crate::havok::display_streams::set_secondary_float(
                e,
                crate::word_as(root),
                crate::word_as(value),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_a4c0,
        crate::havok::display_streams::send_word_pair(
            e,
            crate::word_as(root),
            crate::word_as(6u32),
            crate::word_as(0u32),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
    if typed_call!(
        crate::setup::FAMILY,
        0x0087_4480,
        crate::setup::pass::word_fc(e, crate::word_as(this))
    ) != 0
    {
        let shooter = typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        );
        if is_actor(e, shooter) {
            let actor = typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(this))
            );
            let filter = e.with_stack(4, |e, local| {
                let info = typed_call!(
                    super::FAMILY,
                    0x0093_1ed0,
                    super::movement::controller_word(
                        e,
                        crate::word_as(actor),
                        crate::word_as(local)
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_3a20,
                    crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(info))
                )
            });
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_a3d0,
                crate::havok::display_streams::set_request_word(
                    e,
                    crate::word_as(root),
                    crate::word_as(filter),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        } else {
            let shooter = typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(this))
            );
            let shooter_root = e.vcall(shooter, 0x1D0, &args![]).u32();
            let first = { let arg0 = shooter_root; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5260, crate::forms::impact_records::find_first_collision_object(e, crate::word_as(arg0)); registers arg0) }.u32();
            let collision = if first != 0 {
                typed_call!(
                    crate::distant_terrain::FAMILY,
                    0x006f_a820,
                    crate::distant_terrain::runs::held_at_10(e, crate::word_as(first))
                )
            } else {
                0
            };
            if collision != 0 {
                let filter = e.with_stack(4, |e, local| {
                    let info = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b4f0,
                        crate::dispatch::scene::loaded_3d(
                            e,
                            crate::word_as(collision),
                            crate::word_as(local)
                        )
                    )
                    .addr();
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_3a20,
                        crate::cell_refs::methods::bgsdecalmanager_get_shift(
                            e,
                            crate::word_as(info)
                        )
                    )
                });
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_a3d0,
                    crate::havok::display_streams::set_request_word(
                        e,
                        crate::word_as(root),
                        crate::word_as(filter),
                        crate::word_as(1u32),
                        crate::word_as(0u32)
                    )
                );
            }
        }
    }
    e.vcall(world, 0xD0, &args![root, 1u32, 1u32, 0u32, 0u32]);
    if body != 0 {
        let collision = typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_a820,
            crate::distant_terrain::runs::held_at_10(e, crate::word_as(body))
        );
        let entity = typed_call!(
            crate::dispatch::FAMILY,
            0x0062_0b80,
            crate::dispatch::scene::word_8(e, crate::word_as(collision))
        );
        rigid_body = typed_call!(
            crate::forms::FAMILY,
            0x004b_5a80,
            crate::forms::operations::globalfunc_query_3(e, crate::word_as(entity))
        );
    } else if e.vcall(root, 0x10, &args![]).u32() != 0 {
        let node = root;
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0045_3470,
            crate::dispatch::scene::esize_of_children(e, crate::word_as(node))
        ) != 0
        {
            let mut index = 0u32;
            while index
                < typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_3470,
                    crate::dispatch::scene::esize_of_children(e, crate::word_as(node))
                )
            {
                let child = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4a0,
                    crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(index))
                )
                .addr();
                body = typed_call!(
                    crate::forms::FAMILY,
                    0x004a_8b00,
                    crate::forms::methods::query_pointer_getter(e, crate::word_as(child))
                );
                if body != 0 {
                    let collision = typed_call!(
                        crate::distant_terrain::FAMILY,
                        0x006f_a820,
                        crate::distant_terrain::runs::held_at_10(e, crate::word_as(body))
                    );
                    let entity = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0062_0b80,
                        crate::dispatch::scene::word_8(e, crate::word_as(collision))
                    );
                    rigid_body = typed_call!(
                        crate::forms::FAMILY,
                        0x004b_5a80,
                        crate::forms::operations::globalfunc_query_3(e, crate::word_as(entity))
                    );
                    break;
                }
                index += 1;
            }
        }
    }
    if rigid_body == 0 {
        return;
    }
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if !engine_core::abi::RetVal::into_ret(typed_call!(
        super::FAMILY,
        0x009b_88e0,
        super::run_009b88e0::flag_800(e, crate::word_as(base))
    ))
    .bool()
    {
        return;
    }
    let havok_body = typed_call!(
        crate::dispatch::FAMILY,
        0x0062_0b80,
        crate::dispatch::scene::word_8(e, crate::word_as(rigid_body))
    );
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let z = to_float(f64::from(typed_call!(
        super::FAMILY,
        0x009b_88c0,
        super::fields::low_process_get_tracked_damage(e, crate::word_as(base))
    )));
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let y = to_float(f64::from(typed_call!(
        super::FAMILY,
        0x009b_88a0,
        super::fields::low_process_get_death_time(e, crate::word_as(base))
    )));
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let x = to_float(f64::from(typed_call!(
        super::FAMILY,
        0x0081_2870,
        super::fields::low_process_get_essential_down_timer(e, crate::word_as(base))
    )));
    e.with_stack(
        3 * NI_POINT3_SIZE + 0x10 + 0x24 + NI_POINT3_SIZE,
        |e, locals| {
            let spin = locals.addr();
            let rotated = spin + NI_POINT3_SIZE;
            let velocity = rotated + NI_POINT3_SIZE;
            let matrix = velocity + 0x10;
            let zero = matrix + 0x24;
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, spin, x, y, z)
            );
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotated));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, velocity));
            let object = e.vcall(this.addr(), 0x1D0, &args![]).u32();
            let rotation = typed_call!(
                crate::forms::FAMILY,
                0x0046_1130,
                crate::forms::unplaced_members::member_68(e, crate::word_as(object))
            );
            for offset in (0..0x24).step_by(4) {
                let word = e.mem.u32(rotation + offset);
                e.mem.set_u32(matrix + offset, word);
            }
            let zero = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, zero, 0.0f32, 0.0f32, 0.0f32)
            );
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_82f0, crate::nimain::matrix3::transform_vertices(e, crate::word_as(matrix), crate::word_as(zero), crate::word_as(1u32), crate::word_as(spin), crate::word_as(rotated)); registers matrix, zero, 1u32, spin, rotated);
            let rx = x87_quiet(e.mem.f32(rotated));
            let ry = x87_quiet(e.mem.f32(rotated + 4));
            let rz = x87_quiet(e.mem.f32(rotated + 8));
            engine_core::typed_call!(crate::scene::FAMILY, 0x004b_4d50, crate::scene::unplaced_a_004::store_four_floats_raw(e, crate::word_as(velocity), crate::word_as(rx), crate::word_as(ry), crate::word_as(rz), crate::word_as(0.0f32)));
            typed_call!(
                crate::havok::FAMILY,
                0x0056_1800,
                crate::havok::keyframe::rigid_set_angular_velocity(
                    e,
                    crate::word_as(havok_body),
                    crate::word_as(velocity)
                )
            );
        },
    );
}

/// Size of the character-controller construction info `009be0a0` keeps on
/// its stack (from `EBP-0x190` to the controller pointer at `EBP-0xC4`).
const CONTROLLER_INFO_SIZE: u32 = 0xCC;

/// The character-controller branch of `009be0a0`.
fn add_character_controller(
    e: &mut Engine,
    this: Ptr<Projectile>,
    root: u32,
    world: u32,
    cell: u32,
) {
    let mut controller = typed_call!(
        super::FAMILY,
        0x0093_06d0,
        super::mobile_object::char_controller(e, crate::word_as(this))
    );
    if controller == 0 {
        controller = build_character_controller(e, this, root, world);
    }
    if controller == 0 {
        return;
    }
    if cell != 0 {
        let height = to_float(typed_call!(crate::cell_refs::FAMILY, 0x0054_71e0, crate::cell_refs::reference_updates::tes_object_cell_get_water_height(e, crate::word_as(cell)); registers cell).f64());
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_b1d0,
            crate::cell_refs::lifecycle::tesobjectrefr_update_field_53c(
                e,
                crate::word_as(controller),
                crate::word_as(height)
            )
        );
    } else {
        let height = float_global(e, 0x0101_5f5c);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_b1d0,
            crate::cell_refs::lifecycle::tesobjectrefr_update_field_53c(
                e,
                crate::word_as(controller),
                crate::word_as(height)
            )
        );
    }
    let old_world = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_1ad0,
        crate::havok::camera_caster::controller_world(e, crate::word_as(controller))
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_0c90,
        crate::havok::character_controller::bhk_character_controller_set_world(
            e,
            crate::word_as(controller),
            crate::word_as(world)
        )
    );
    let object = typed_call!(
        crate::magic::FAMILY,
        0x0081_0660,
        crate::magic::magic_ball_projectile::fn_00810660(e, crate::word_as(controller))
    );
    let mut reposition = true;
    if object != root {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_d7a0,
            crate::havok::character_controller::bhk_character_controller_set_ni_object(
                e,
                crate::word_as(controller),
                crate::word_as(root)
            )
        );
        if world != 0
            && (typed_call!(
                crate::game_update::FAMILY,
                0x004b_ae00,
                crate::game_update::grid_cell_array::fn_004bae00(e, crate::word_as(world))
            ) != 0)
        {
            e.vcall(controller, 0xD0, &args![0u32]);
            let object = typed_call!(
                crate::magic::FAMILY,
                0x0081_0660,
                crate::magic::magic_ball_projectile::fn_00810660(e, crate::word_as(controller))
            );
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_b910,
                crate::shader::shader_util::wireframe(e, crate::word_as(object), 1)
            );
        }
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a350,
            crate::havok::display_streams::bhk_world_set_motion(
                e,
                crate::word_as(root),
                crate::word_as(4u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
        reposition = true;
    }
    let position = e.vcall(this.addr(), 0x1F4, &args![]).u32();
    let [x, y, z] = point_words(e, position);
    let mut z = f32::from_bits(z);
    if old_world != world {
        if old_world != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_9ee0,
                crate::havok::display_streams::bhk_world_remove_objects(
                    e,
                    crate::word_as(root),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        }
        let lift: f64 = e.global(0x0102_40b0);
        z = (x87_step(z as f64) + lift).single();
        reposition = true;
    }
    if world == 0 {
        return;
    }
    e.with_stack(NI_POINT3_SIZE + 4, |e, locals| {
        let point = locals.addr();
        let filter_info = point + NI_POINT3_SIZE;
        e.mem.set_u32(point, x);
        e.mem.set_u32(point + 4, y);
        e.mem.set_f32(point + 8, z);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_20e0,
            crate::cell_refs::object_refr::bhk_character_controller_set_position(
                e,
                crate::word_as(controller),
                crate::word_as(point)
            )
        );
        if reposition {
            engine_core::typed_call!(
                crate::main_unit::FAMILY,
                0x0070_c440,
                crate::main_unit::activate_pick::fn_0070c440(
                    e,
                    crate::word_as(controller),
                    crate::word_as(filter_info)
                )
            );
            let filter = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3a20,
                crate::cell_refs::methods::bgsdecalmanager_get_shift(
                    e,
                    crate::word_as(filter_info)
                )
            );
            e.vcall(world, 0xD0, &args![root, 1u32, 0u32, filter, 0u32]);
        } else {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_9f50,
                crate::havok::display_streams::bhk_world_update_position(
                    e,
                    crate::word_as(root),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        }
    });
}

/// Builds the projectile's character controller (the part of `009be0a0`
/// between the construction-info constructor and destructor); returns it.
fn build_character_controller(e: &mut Engine, this: Ptr<Projectile>, root: u32, world: u32) -> u32 {
    e.with_stack(CONTROLLER_INFO_SIZE + 0x10 + 4, |e, locals| {
        let info = locals.addr();
        let box_local = info + CONTROLLER_INFO_SIZE;
        let filter_local = box_local + 0x10;
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_da50,
            crate::havok::character_controller::fn_00c6da50(e, crate::word_as(info), 1u8)
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0085_7230,
            crate::forms::records::set_tes_save_load_game_m_p_currently_saving_form_header(
                e,
                crate::word_as(info),
                crate::word_as(world)
            )
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0081_0550,
            crate::magic::magic_ball_projectile::fn_00810550(e, crate::word_as(info), 1.0f32)
        );
        typed_call!(
            super::FAMILY,
            0x008a_c890,
            super::actor_life_state::set_word_80(e, crate::word_as(info), crate::word_as(root))
        );
        let position = e.vcall(this.addr(), 0x1F4, &args![]).u32();
        typed_call!(
            crate::magic::FAMILY,
            0x0081_0510,
            crate::magic::magic_ball_projectile::fn_00810510(
                e,
                crate::word_as(info),
                crate::word_as(position)
            )
        );
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        let radius = if engine_core::abi::RetVal::into_ret(typed_call!(
            super::FAMILY,
            0x009b_88e0,
            super::run_009b88e0::flag_800(e, crate::word_as(base))
        ))
        .bool()
        {
            1.0
        } else {
            float_global(e, 0x0101_e2bc)
        };
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x14u32)
        );
        let shape = if block != 0 {
            typed_call!(crate::cell_refs::FAMILY, 0x0056_e950, crate::cell_refs::components::bhk_sphere_shape_bhk_sphere_shape(e, crate::word_as(block), crate::word_as(radius), 1u8); words block, radius, 1u32).addr()
        } else {
            0
        };
        typed_call!(
            crate::magic::FAMILY,
            0x0081_05c0,
            crate::magic::magic_ball_projectile::fn_008105c0(
                e,
                crate::word_as(info),
                crate::word_as(shape)
            )
        );
        typed_call!(FAMILY, 0x009b_eae0, fn_009beae0(e, Ptr::new(info), 0));
        typed_call!(
            crate::magic::FAMILY,
            0x0081_0530,
            crate::magic::magic_ball_projectile::fn_00810530(e, crate::word_as(info), 0u8)
        );
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        let mut speed = to_float(f64::from(typed_call!(
            super::FAMILY,
            0x0096_6980,
            super::playercharacter_p3::fn_00966980(e, crate::word_as(base))
        )));
        let shooter = e.get(this, Projectile::pShooter);
        if shooter != 0 && is_actor(e, shooter) {
            let actor = e.get(this, Projectile::pShooter);
            let filter_info = typed_call!(
                super::FAMILY,
                0x0093_1ed0,
                super::movement::controller_word(
                    e,
                    crate::word_as(actor),
                    crate::word_as(filter_local)
                )
            );
            let filter = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3a20,
                crate::cell_refs::methods::bgsdecalmanager_get_shift(
                    e,
                    crate::word_as(filter_info)
                )
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0081_0590,
                crate::magic::magic_ball_projectile::fn_00810590(
                    e,
                    crate::word_as(info),
                    6u32,
                    crate::word_as(filter)
                )
            );
            if e.vcall(actor + 0xA4, 8, &args![0x33u32]).i32() > 0 {
                let divisor = f64::from(typed_call!(
                    crate::interface::FAMILY,
                    0x0071_6440,
                    crate::interface::fields::interfacemanager_read_timer_rate(e)
                ));
                speed = ((x87_step(1.0) / divisor) * speed as f64).single();
            }
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0040_7860,
            crate::magic::effect_setting::set_float_90(
                e,
                crate::word_as(info),
                crate::word_as(x87_quiet(speed))
            )
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0081_0570,
            crate::magic::magic_ball_projectile::fn_00810570(e, crate::word_as(info), 6u32)
        );
        let block = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_3300,
            crate::cell_refs::operations::tesobjectcell_query_argument_1(e, 0x660u32)
        );
        let controller = if block != 0 {
            typed_call!(
                FAMILY,
                0x009c_6440,
                fn_009c6440(e, Ptr::new(block), info, this.addr())
            )
            .addr()
        } else {
            0
        };
        let layer = typed_call!(
            crate::forms::FAMILY,
            0x0052_5420,
            crate::forms::fields::tesobjectweap_read_global_u8(e)
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0081_0610,
            crate::magic::magic_ball_projectile::fn_00810610(
                e,
                crate::word_as(controller),
                crate::word_as(layer as u32)
            )
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0081_05e0,
            crate::magic::magic_ball_projectile::fn_008105e0(e, crate::word_as(controller), 1u8)
        );
        let extent = -float_global(e, 0x0109_0050);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x005532a0, crate::cell_refs::cell_state::create_vector(e, crate::word_as(box_local), crate::word_as(extent), crate::word_as(0.0f32), crate::word_as(0.0f32), crate::word_as(0.0f32)); registers box_local, extent, 0.0f32, 0.0f32, 0.0f32);
        typed_call!(
            crate::magic::FAMILY,
            0x0080_fb00,
            crate::magic::magic_ball_projectile::fn_0080fb00(
                e,
                crate::word_as(controller),
                crate::word_as(box_local)
            )
        );
        let argument = e.with_stack(4, |e, slot| {
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(slot),
                    crate::word_as(controller)
                )
            );
            e.mem.u32(slot.addr())
        });
        let process = e.get(this, Projectile::pCurrentProcess);
        e.vcall(process, 0x290, &args![argument]);
        typed_call!(
            crate::magic::FAMILY,
            0x0081_0640,
            crate::magic::magic_ball_projectile::fn_00810640(
                e,
                crate::word_as(controller),
                crate::word_as(this)
            )
        );
        typed_call!(crate::havok::FAMILY, 0x00c6_a0b0, crate::havok::display_streams::set_secondary_byte(e, crate::word_as(root), crate::word_as(0u32), crate::word_as(1u32), crate::word_as(0u32)));
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_de10,
            crate::havok::character_controller::fn_00c6de10(e, crate::word_as(info))
        );
        controller
    })
}

// Typed from 009bec10
/// Without flag 0x80, passes `value` to the projectile's virtual +0x2F8.
pub fn fn_009bec10(e: &mut Engine, this: Ptr<Projectile>, value: f32) {
    if !test_flags(e, this, 0x80) {
        e.vcall(this.addr(), 0x2F8, &args![x87_quiet(value)]);
    }
}

// Typed from 009bec50
pub fn fn_009bec50(e: &mut Engine, this: Ptr<Projectile>, value: f32) -> bool {
    if test_flags(e, this, 0x80) {
        e.vcall(this.addr(), 0x2F8, &args![x87_quiet(value)]);
    }
    false
}

// Typed from 009bec90
/// With flag 1, runs the projectile's virtual +0x328.
pub fn fn_009bec90(e: &mut Engine, this: Ptr<Projectile>) {
    if test_flags(e, this, 1) {
        e.vcall(this.addr(), 0x328, &args![]);
    }
}

// Typed from 009becc0
pub fn projectile_update(e: &mut Engine, this: Ptr<Projectile>, _unused_1: u32) {
    let mut time = to_float(typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, engine_core::Ptr::new(0x011f_6394))
    ));
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS)) == 4
        && !test_flags(e, this, 4)
    {
        let player: u32 = e.global(PLAYER);
        if typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        ) == player
        {
            let scale = f64::from(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009c_8cc0,
                crate::ai::actor_state::vats_get_player_update_mult(e, crate::word_as(VATS))
            ));
            time = to_float(scale * time as f64);
        } else {
            let target: u32 = e.global(0x011f_21cc);
            if typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(this))
            ) == target
            {
                let scale = f64::from(engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x009c_8d60,
                    crate::ai::actor_state::vats_get_target_update_mult(e, crate::word_as(VATS))
                ));
                time = to_float(scale * time as f64);
            }
        }
    }
    if test_flags(e, this, 0x20) {
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        let duration = to_float(f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x006c_a4e0,
            crate::pathing::builder_accessors::initial_heading(e, crate::word_as(base))
        )));
        let alpha = e.get(this, Projectile::fAlpha);
        let alpha = (x87_step(alpha as f64) - x87_step(time as f64) / duration as f64).single();
        e.set(this, Projectile::fAlpha, alpha);
        if e.get(this, Projectile::fAlpha) as f64 <= 0.0 {
            e.set(this, Projectile::fAlpha, 0.0);
        }
        if e.vcall(this.addr(), 0x1D0, &args![]).u32() != 0 {
            let alpha = x87_quiet(e.get(this, Projectile::fAlpha));
            let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_bb30,
                crate::shader::shader_util::fade_alpha(
                    e,
                    crate::word_as(root),
                    crate::word_as(alpha)
                )
            );
        }
    }
    if typed_call!(
        crate::setup::FAMILY,
        0x0087_4480,
        crate::setup::pass::word_fc(e, crate::word_as(this))
    ) != 0
    {
        let shooter = typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        );
        if is_actor(e, shooter) && test_flags(e, this, 4) {
            let actor = typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(this))
            );
            if e.vcall(actor + 0xA4, 8, &args![0x33u32]).i32() > 0
                && e.vcall(this.addr(), 0x1D0, &args![]).u32() != 0
            {
                apply_update_force(e, this, time);
            }
        }
    }
    if e.vcall(this.addr(), 0x304, &args![]).u32() != 5 {
        e.vcall(this.addr(), 0x310, &args![x87_quiet(time)]);
    }
    let age = e.get(this, Projectile::fAge);
    e.set(this, Projectile::fAge, to_float(age as f64 + time as f64));
    typed_call!(FAMILY, 0x009c_3e60, fn_009c3e60(e, this));
    if !e.get(this, Projectile::bSendAlarm) {
        let mut actor = 0u32;
        if typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        ) != 0
        {
            let shooter = typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(this))
            );
            if is_actor(e, shooter) {
                actor = typed_call!(
                    crate::setup::FAMILY,
                    0x0087_4480,
                    crate::setup::pass::word_fc(e, crate::word_as(this))
                );
            }
        }
        typed_call!(
            super::FAMILY,
            0x0097_7770,
            super::process_lists::fn_00977770(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(actor),
                crate::word_as(this)
            )
        );
        e.set(this, Projectile::bSendAlarm, true);
    }
    let player: u32 = e.global(PLAYER);
    if e.get(this, Projectile::bSoundFired)
        || test_flags(e, this, 1)
        || e.vcall(this.addr(), 0x1D0, &args![]).u32() == 0
        || player == 0
    {
        return;
    }
    let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
    let position = typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(root))
    );
    let distance = e.with_stack(NI_POINT3_SIZE, |e, offset| {
        let player: u32 = e.global(PLAYER);
        let player_root = e.vcall(player, 0x1D0, &args![]).u32();
        let player_position = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(player_root))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(player_position),
                crate::word_as(offset),
                crate::word_as(position)
            )
        );
        let length = to_float(f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(offset))
        )));
        f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x0040_8840,
            crate::pathing::point::abs(e, crate::word_as(length))
        ))
    });
    let range = e.get(this, Projectile::fSoundDist) as f64;
    if !(range >= distance) {
        return;
    }
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(
            e,
            crate::word_as(this.byte_add(SOUND_HANDLE)),
            crate::word_as(1u32)
        )
    );
    e.set(this, Projectile::bSoundFired, true);
    if e.global::<u8>(0x011f_20a4) == 0 {
        return;
    }
    let alpha = float_global(e, 0x0101_8180);
    let marker_size = float_global(e, 0x0101_712c);
    e.with_stack(0x10, |e, color| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(color),
                0.0f32,
                0.0f32,
                1.0f32,
                crate::word_as(alpha)
            )
        );
        let marker = { let arg0 = marker_size; let arg1 = color; let arg2 = 1u32; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_29b0, crate::forms::impact_records::make_tri_point(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2)); registers arg0, arg1, arg2) }.u32();
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(marker))
        );
        let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
        let position = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(root))
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(marker),
                crate::word_as(position)
            )
        );
        let time = setting_float(e, SETTING_DEBUG_OBJECT_TIME);
        let tes: u32 = e.global(TES);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8e20,
            crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                e,
                crate::word_as(tes),
                crate::word_as(marker),
                crate::word_as(time)
            )
        );
    });
}

/// The force `Projectile::Update` applies to a flag-4 projectile's rigid
/// body.
fn apply_update_force(e: &mut Engine, this: Ptr<Projectile>, time: f32) {
    let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
    let body = typed_call!(
        crate::forms::FAMILY,
        0x004a_8b00,
        crate::forms::methods::query_pointer_getter(e, crate::word_as(root))
    );
    let rigid_body = if body != 0 {
        let collision = typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_a820,
            crate::distant_terrain::runs::held_at_10(e, crate::word_as(body))
        );
        let entity = typed_call!(
            crate::dispatch::FAMILY,
            0x0062_0b80,
            crate::dispatch::scene::word_8(e, crate::word_as(collision))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004b_5a80,
            crate::forms::operations::globalfunc_query_3(e, crate::word_as(entity))
        )
    } else {
        0
    };
    if rigid_body == 0 {
        return;
    }
    let havok_body = typed_call!(
        crate::dispatch::FAMILY,
        0x0062_0b80,
        crate::dispatch::scene::word_8(e, crate::word_as(rigid_body))
    );
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    let world = typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
    );
    let strength = float_global(e, 0x0104_f754);
    let scale = float_global(e, 0x0101_62c0);
    e.with_stack(0x20, |e, locals| {
        let force = locals.addr();
        let factor = force + 0x10;
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x005532a0, crate::cell_refs::cell_state::create_vector(e, crate::word_as(force), crate::word_as(0.0f32), crate::word_as(0.0f32), crate::word_as(strength), crate::word_as(0.0f32)); registers force, 0.0f32, 0.0f32, strength, 0.0f32);
        let gravity = typed_call!(
            super::FAMILY,
            0x009a_6080,
            super::methods::query_called_around(e, crate::word_as(world))
        );
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3f10, crate::cell_refs::decal_picks::fn_004a3f10(e, crate::word_as(force), crate::word_as(gravity)));
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_bf20,
            crate::scripts::command_queries::axis_vector(
                e,
                crate::word_as(factor),
                crate::word_as(scale)
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x0062_7920,
            crate::havok::area_bound::scale_by(e, crate::word_as(force), crate::word_as(factor))
        );
        engine_core::typed_call!(crate::env::FAMILY, 0x0063_1100, crate::env::water::apply_force(e, havok_body, x87_quiet(time), force));
    });
}

// Typed from 009bf300
pub fn fn_009bf300(e: &mut Engine, this: Ptr<Projectile>, delta: f32) {
    let delta = x87_quiet(delta);
    let speed = f64::from(typed_call!(
        super::FAMILY,
        0x0096_69c0,
        super::playercharacter_p3::fn_009669c0(e, crate::word_as(this))
    ));
    let distance = to_float(speed * delta as f64);
    let [x, y, z] = e.with_stack(NI_POINT3_SIZE, |e, point| {
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, point, 0.0f32, distance, 0.0f32)
        );
        point_words(e, point.addr())
    });
    typed_call!(FAMILY, 0x009b_f370, fn_009bf370(e, this, delta, x, y, z));
}

// Typed from 009bf470
pub fn projectile_sync_3d_with_reference(
    e: &mut Engine,
    this: Ptr<Projectile>,
    rotate: u8,
    align: u8,
) {
    let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
    if root == 0 {
        return;
    }
    let position = e.vcall(this.addr(), 0x1F4, &args![]).u32();
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(root), crate::word_as(position))
    );
    if rotate != 0 {
        let angles = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(this))
        );
        let [x, y, z] = point_words(e, angles);
        e.with_stack(0x24, |e, matrix| {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9660, crate::nimain::matrix3::from_euler_angles_zxy(e, crate::word_as(matrix), crate::word_as(x87_quiet_bits(z)), crate::word_as(x87_quiet_bits(x)), crate::word_as(x87_quiet_bits(y))); registers matrix, x87_quiet_bits(z), x87_quiet_bits(x), x87_quiet_bits(y));
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(root),
                    crate::word_as(matrix)
                )
            );
        });
    }
    if align != 0 && test_flags(e, this, 0x40) {
        e.with_stack(0x24 + 3 * 4 + NI_POINT3_SIZE, |e, locals| {
            let matrix = locals.addr();
            let tilt = matrix + 0x24;
            let first = tilt + 4;
            let last = first + 4;
            let vector = last + 4;
            let rotation = typed_call!(
                crate::pathing::FAMILY,
                0x006a_9540,
                crate::pathing::search::at_34(e, crate::word_as(root))
            );
            for offset in (0..0x24).step_by(4) {
                let word = e.mem.u32(rotation + offset);
                e.mem.set_u32(matrix + offset, word);
            }
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9400, crate::nimain::matrix3::to_euler_angles_zxy(e, crate::word_as(matrix), crate::word_as(first), crate::word_as(tilt), crate::word_as(last)); registers matrix, first, tilt, last);
            let vector = engine_core::typed_call!(
                super::FAMILY,
                0x009b_7010,
                super::combat_groups::hitdata_initialize_count(
                    e,
                    crate::word_as(this),
                    crate::word_as(vector)
                )
            )
            .addr();
            let sine = x87_quiet(e.mem.f32(vector + 8));
            let angle = -engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_54c0,
                crate::forms::inventory_updates::ni_a_sin(e, crate::word_as(sine))
            );
            e.mem.set_f32(tilt, to_float(angle));
            let first = x87_quiet(e.mem.f32(first));
            let tilt = x87_quiet(e.mem.f32(tilt));
            let last = x87_quiet(e.mem.f32(last));
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9660, crate::nimain::matrix3::from_euler_angles_zxy(e, crate::word_as(matrix), crate::word_as(first), crate::word_as(tilt), crate::word_as(last)); registers matrix, first, tilt, last);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(root),
                    crate::word_as(matrix)
                )
            );
        });
    }
}

// Typed from 009bffb0
pub fn fn_009bffb0(e: &mut Engine, this: Ptr<ImpactData>) -> Ptr<ImpactData> {
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(4))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(0x10))
    );
    e.set(this, ImpactData::bDoDamage, true);
    e.set(this, ImpactData::pCollidee, 0);
    copy_point(e, this.addr() + 4, ZERO_POINT);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_90c0,
        crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
            e,
            crate::word_as(this.byte_add(0x10)),
            crate::word_as(ZERO_POINT)
        )
    );
    e.set(this, ImpactData::pTargetWorldObject, 0);
    e.set(this, ImpactData::eMaterial, 0x24);
    e.set(this, ImpactData::eDamageLimb, 0xFFFF_FFFF);
    e.set(this, ImpactData::bProcessed, false);
    e.set(this, ImpactData::sTargetWorldObjectCount, 0);
    e.set(this, ImpactData::sTargetWorldObjectIndex, 0);
    this
}

/// A word at +0x154, past the `Projectile` fields: a subclass's field (the
/// type-5 projectile's hit count in `Projectile::AddImpact`; the class is
/// unconfirmed).
const SUBCLASS_HIT_COUNT: u32 = 0x154;

// Typed from 009c0050
/// Sets the word at +0x154 (see [`SUBCLASS_HIT_COUNT`]).
pub fn fn_009c0050(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + SUBCLASS_HIT_COUNT, value);
}

// Typed from 009c0070
/// The word at +0x154 (see [`SUBCLASS_HIT_COUNT`]).
pub fn fn_009c0070(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + SUBCLASS_HIT_COUNT)
}

/// Size of the hit collector `009c0090` keeps on its stack (`EBP-0x490` to
/// `EBP-0x80`).
const HIT_COLLECTOR_SIZE: u32 = 0x410;

// Typed from 009c0090
pub fn fn_009c0090(e: &mut Engine, this: Ptr<Projectile>) -> bool {
    let mut found = false;
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if !engine_core::abi::RetVal::into_ret(typed_call!(
        super::FAMILY,
        0x009b_af30,
        super::run_009baee0::flag_test(e, crate::word_as(base))
    ))
    .bool()
    {
        return found;
    }
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let object = typed_call!(
        crate::pathing::FAMILY,
        0x006a_b360,
        crate::pathing::point::member_b4(e, crate::word_as(base))
    )
    .addr();
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(object))
    ) == 0
    {
        return found;
    }
    let world = if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    ) != 0
    {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        )
    } else {
        0
    };
    if world == 0 {
        return found;
    }
    let holder = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_1c80,
        crate::cell_refs::operations::tesobjectcell_query(e, crate::word_as(world))
    );
    let phantom = if holder != 0 {
        engine_core::abi::RetVal::into_ret(typed_call!(
            super::FAMILY,
            0x0062_86d0,
            super::methods::low_process_get_number_of_items_activated(e, crate::word_as(holder))
        ))
        .u32()
    } else {
        0
    };
    let scratch = 4 * NI_POINT3_SIZE + 0x20 + HIT_COLLECTOR_SIZE + 4;
    e.with_stack(scratch, |e, locals| {
        let half_a = locals.addr();
        let start = half_a + NI_POINT3_SIZE;
        let half_b = start + NI_POINT3_SIZE;
        let end = half_b + NI_POINT3_SIZE;
        let segment = end + NI_POINT3_SIZE;
        let collector = segment + 0x20;
        let shape_info = collector + HIT_COLLECTOR_SIZE;
        let half = typed_call!(
            crate::pathing::FAMILY,
            0x004a_3760,
            crate::pathing::point::scaled(
                e,
                crate::word_as(half_a),
                1.0f32,
                engine_core::Ptr::new(0x011a_9490)
            )
        )
        .addr();
        let position = e.vcall(this.addr(), 0x1F4, &args![]).u32();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(position),
                crate::word_as(start),
                crate::word_as(half)
            )
        );
        let half = typed_call!(
            crate::pathing::FAMILY,
            0x004a_3760,
            crate::pathing::point::scaled(
                e,
                crate::word_as(half_b),
                1.0f32,
                engine_core::Ptr::new(0x011a_9490)
            )
        )
        .addr();
        let position = e.vcall(this.addr(), 0x1F4, &args![]).u32();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(position),
                crate::word_as(end),
                crate::word_as(half)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7c10,
            crate::cell_refs::methods::extradataobjects_construct_2(e, crate::word_as(segment))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(segment), crate::word_as(start))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(
                e,
                crate::word_as(segment + 0x10),
                crate::word_as(end)
            )
        );
        typed_call!(
            super::FAMILY,
            0x009b_2e30,
            super::lifecycle::explosion_query_field_c(e, crate::word_as(collector), 0u32)
        );
        e.vcall(phantom, 0x44, &args![segment, collector]);
        let mut index = 0i32;
        while !found
            && index
                < typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, collector))
                    .into_ret()
                    .i32()
        {
            let hit = typed_call!(
                crate::havok::FAMILY,
                0x0062_6660,
                crate::havok::report_entries::element(
                    e,
                    crate::word_as(collector),
                    crate::word_as(index)
                )
            );
            let object = e.mem.u32(hit + 4);
            let collidable = typed_call!(
                super::FAMILY,
                0x009b_2c90,
                super::methods::explosion_get_offset_2(e, crate::word_as(object))
            )
            .addr();
            let node = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_5820,
                crate::forms::file_records::get_av_object_for_collidable(
                    e,
                    crate::word_as(collidable)
                )
            );
            let reference = typed_call!(
                crate::scene::FAMILY,
                0x0056_f930,
                crate::scene::helpers::reference_for_3d(e, crate::word_as(node))
            );
            let world_object = typed_call!(
                crate::forms::FAMILY,
                0x004b_5950,
                crate::forms::operations::globalfunc_query_limit(e, crate::word_as(collidable))
            );
            let entity = if world_object != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x004b_5a80,
                    crate::forms::operations::globalfunc_query_3(e, crate::word_as(world_object))
                )
            } else {
                0
            };
            if entity != 0 && reference != 0 {
                let info = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4f0,
                    crate::dispatch::scene::loaded_3d(
                        e,
                        crate::word_as(entity),
                        crate::word_as(shape_info)
                    )
                )
                .addr();
                let mut matches = typed_call!(
                    crate::havok::FAMILY,
                    0x0043_b4d0,
                    crate::havok::filter::layer_of(e, crate::word_as(info))
                ) == 0x17;
                if !matches {
                    let info = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b4f0,
                        crate::dispatch::scene::loaded_3d(
                            e,
                            crate::word_as(entity),
                            crate::word_as(shape_info)
                        )
                    )
                    .addr();
                    matches = typed_call!(
                        crate::havok::FAMILY,
                        0x0043_b4d0,
                        crate::havok::filter::layer_of(e, crate::word_as(info))
                    ) == 0x18;
                }
                if matches {
                    found = true;
                    let extra = typed_call!(
                        crate::scripts::FAMILY,
                        0x005d_43c0,
                        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                            e,
                            crate::word_as(reference)
                        )
                    );
                    e.call(0x005a_c750, &args![this, extra, 0x80u32]);
                    let extra = typed_call!(
                        crate::scripts::FAMILY,
                        0x005d_43c0,
                        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                            e,
                            crate::word_as(reference)
                        )
                    );
                    let script: u32 = e.global(0x011c_a288);
                    e.call(0x005a_c750, &args![script, extra, 0x100u32]);
                }
            }
            index += 1;
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x009b_2db0,
            crate::dispatch::forward::explosion_forward_3(e, crate::word_as(collector))
        );
    });
    found
}

/// `00404010(00408840(a), 00408840(b))` in the order `RunTargetPick` makes
/// the calls: `b` first.
fn pick_max_of_two(e: &mut Engine, a: f32, b: f32) -> f32 {
    let rb = to_float(f64::from(typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(b))
    )));
    let ra = to_float(f64::from(typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(a))
    )));
    to_float(f64::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(ra), crate::word_as(rb))
    )))
}

/// The largest-axis ratio `RunTargetPick` tests: each axis of `offset`
/// divided by the matching axis of `extent` (z, y, then x), combined through
/// `00408840` and `00404010`.
fn pick_axis_ratio(e: &mut Engine, offset: u32, extent: u32) -> f32 {
    let ratio = |e: &mut Engine, axis: u32| {
        to_float(e.mem.f32(offset + axis) as f64 / e.mem.f32(extent + axis) as f64)
    };
    let z = ratio(e, 8);
    let y = ratio(e, 4);
    let yz = pick_max_of_two(e, y, z);
    let x = ratio(e, 0);
    let rx = to_float(f64::from(typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(x))
    )));
    to_float(f64::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(rx), crate::word_as(yz))
    )))
}

/// Shortens `ray` (`00439180`) so that `start + ray` stays on the inner
/// side of `bound` on each axis: `greater` selects the upper bound test
/// (`bound < start + ray`) or the lower one (`bound > start + ray`).
fn pick_clamp_axis(e: &mut Engine, start: u32, ray: u32, bound: u32, axis: u32, upper: bool) {
    let reach = (x87_step(e.mem.f32(start + axis) as f64) + e.mem.f32(ray + axis) as f64).value();
    let limit = e.mem.f32(bound + axis) as f64;
    let outside = if upper { limit < reach } else { limit > reach };
    if outside {
        let scale = ((x87_step(limit) - e.mem.f32(start + axis) as f64)
            / e.mem.f32(ray + axis) as f64)
            .single();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9180,
            crate::pathing::point::scale_by(e, crate::word_as(ray), crate::word_as(scale))
        );
    }
}

/// Bytes of the `RunTargetPick` frame below `EBP` that the translation
/// models (its locals sit at their `EBP` offsets).
const PICK_FRAME: u32 = 0x5A0;

// Typed from 009c03f0
pub fn projectile_run_target_pick(e: &mut Engine, this: Ptr<Projectile>) -> bool {
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    ) == 0
    {
        return false;
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    if typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
    ) == 0
    {
        return false;
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    let world = typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
    );
    e.with_stack(PICK_FRAME, |e, frame| {
        let at = |offset: u32| frame.addr() + PICK_FRAME - offset;
        let pick = at(0xD0);
        let start = at(0xDC);
        let direction = at(0xE8);
        let heading = at(0x10C);
        let tilt = at(0x130);
        let product = at(0x154);
        let filter = at(0x158);
        let filter_out = at(0x15C);
        let filter_info = at(0x164);
        let ray = at(0x180);
        let origin = at(0x18C);
        let upper = at(0x19C);
        let lower = at(0x1A8);
        let extent = at(0x1B4);
        let start_offset = at(0x1C0);
        let end = at(0x1E4);
        let end_offset = at(0x1F0);
        let results = at(0x540);
        let distance = at(0x550);
        let color = at(0x58C);
        let line_end = at(0x598);

        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3c20, crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(pick)));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, start));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
        let position = e.vcall(this.addr(), 0x1F4, &args![]).u32();
        copy_point(e, start, position);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, heading));
        let angle = to_float(e.vcall(this.addr(), 0x2BC, &args![0u32]).f64());
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_0c90, crate::cell_refs::bgsdecalmanager::fn_004a0c90(e, crate::word_as(heading), crate::word_as(angle)));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, tilt));
        let looking = to_float(typed_call!(
            super::FAMILY,
            0x0093_1d70,
            super::movement::looking(e, crate::word_as(this))
        ));
        { let arg0 = tilt; let arg1 = looking; engine_core::typed_call!(crate::forms::FAMILY, 0x0052_4ac0, crate::forms::impact_records::nimatrix3_make_x_rotation(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1) };
        let rotation = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(heading),
                crate::word_as(product),
                crate::word_as(tilt)
            )
        )
        .addr();
        for offset in (0..0x24).step_by(4) {
            let word = e.mem.u32(rotation + offset);
            e.mem.set_u32(heading + offset, word);
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9f50,
            crate::cell_refs::reference_updates::multibound_matrix_get_axis(
                e,
                crate::word_as(heading),
                1u32,
                crate::word_as(direction)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(direction))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, crate::word_as(filter), 0u32)
        );
        if typed_call!(
            super::FAMILY,
            0x0093_06d0,
            super::mobile_object::char_controller(e, crate::word_as(this))
        ) != 0
        {
            let controller = typed_call!(
                super::FAMILY,
                0x0093_06d0,
                super::mobile_object::char_controller(e, crate::word_as(this))
            );
            let info = engine_core::typed_call!(crate::main_unit::FAMILY, 0x0070_c440, crate::main_unit::activate_pick::fn_0070c440(e, crate::word_as(controller), crate::word_as(filter_out))).addr();
            let word = e.mem.u32(info);
            e.mem.set_u32(filter, word);
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_39f0,
                crate::cell_refs::methods::bgsdecalmanager_set_mask(
                    e,
                    crate::word_as(filter),
                    6u32
                )
            );
            let mut actor_filter = false;
            if typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(this))
            ) != 0
            {
                let shooter = typed_call!(
                    crate::setup::FAMILY,
                    0x0087_4480,
                    crate::setup::pass::word_fc(e, crate::word_as(this))
                );
                if is_actor(e, shooter) {
                    let shooter = typed_call!(
                        crate::setup::FAMILY,
                        0x0087_4480,
                        crate::setup::pass::word_fc(e, crate::word_as(this))
                    );
                    let info = typed_call!(
                        super::FAMILY,
                        0x0093_1ed0,
                        super::movement::controller_word(
                            e,
                            crate::word_as(shooter),
                            crate::word_as(filter_info)
                        )
                    );
                    let value = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_3a20,
                        crate::cell_refs::methods::bgsdecalmanager_get_shift(
                            e,
                            crate::word_as(info)
                        )
                    );
                    typed_call!(
                        crate::scripts::FAMILY,
                        0x0059_ce80,
                        crate::scripts::conditions::fn_0059ce80(
                            e,
                            crate::word_as(filter),
                            crate::word_as(value)
                        )
                    );
                    actor_filter = true;
                }
            }
            if !actor_filter {
                let value = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_be10,
                    crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e)
                );
                typed_call!(
                    crate::scripts::FAMILY,
                    0x0059_ce80,
                    crate::scripts::conditions::fn_0059ce80(
                        e,
                        crate::word_as(filter),
                        crate::word_as(value)
                    )
                );
            }
        }
        let cache = this.byte_add(PICK_CACHE);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, cache)) != 0 {
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, cache));
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object)) != 0 {
                let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, cache));
                let target = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object));
                typed_call!(
                    crate::forms::FAMILY,
                    0x0050_0a20,
                    crate::forms::records::set_bgs_terminal_p_password(
                        e,
                        crate::word_as(pick),
                        crate::word_as(target)
                    )
                );
            }
        }
        let far = f64::from(typed_call!(
            super::FAMILY,
            0x0097_9260,
            super::fields::read_f32_at_d4(e, crate::word_as(this))
        ));
        let near = f64::from(typed_call!(
            crate::forms::FAMILY,
            0x0050_8070,
            crate::forms::fields::read_f32_at_110(e, crate::word_as(this))
        ));
        let length = to_float(far - near);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(direction),
                crate::word_as(ray),
                crate::word_as(length)
            )
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, origin));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00c6_6be0,
            crate::dispatch::forward::bhk_world_scale_origin(
                e,
                crate::word_as(world),
                crate::word_as(origin)
            )
        );
        let havok_world = typed_call!(
            crate::dispatch::FAMILY,
            0x0054_1cb0,
            crate::dispatch::forward::tesobjectcell_call_slot_94(e, crate::word_as(world))
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, upper));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(upper),
                crate::word_as(havok_world + 0x320)
            )
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, lower));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(lower),
                crate::word_as(havok_world + 0x310)
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(upper),
                crate::word_as(extent),
                crate::word_as(lower)
            )
        );
        let scale = float_global(e, 0x0101_62c0);
        typed_call!(
            crate::animation::FAMILY,
            0x0049_41c0,
            crate::animation::anim_object::vector_scale_inverse(
                e,
                crate::word_as(extent),
                crate::word_as(scale)
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(start),
                crate::word_as(start_offset),
                crate::word_as(origin)
            )
        );
        let one: f64 = e.global(0x0101_2070);
        let start_ratio = pick_axis_ratio(e, start_offset, extent);
        if start_ratio as f64 > one {
            let base = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            );
            let name = if e.call(0x0047_4cb0, &args![base]).u32() != 0 {
                let base = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(this))
                );
                e.vcall(base, 0x130, &args![]).u32()
            } else {
                let base = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(this))
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(
                        e,
                        crate::word_as(base + 0x30)
                    )
                )
            };
            e.call(0x005b_5e40, &args![0x0109_0494u32, name]);
        } else {
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(start),
                    crate::word_as(end),
                    crate::word_as(ray)
                )
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(end),
                    crate::word_as(end_offset),
                    crate::word_as(origin)
                )
            );
            let end_ratio = pick_axis_ratio(e, end_offset, extent);
            if end_ratio as f64 > one {
                for axis in [0, 4, 8] {
                    pick_clamp_axis(e, start, ray, upper, axis, true);
                }
                for axis in [0, 4, 8] {
                    pick_clamp_axis(e, start, ray, lower, axis, false);
                }
            }
        }
        let word = e.mem.u32(filter);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f70,
            crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
                e,
                crate::word_as(pick),
                crate::word_as(word)
            )
        );
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3da0, crate::cell_refs::decal_picks::fn_004a3da0(e, crate::word_as(pick), crate::word_as(start)));
        typed_call!(
            crate::interface::FAMILY,
            0x007f_68a0,
            crate::interface::framed::vatsmenu_invoke_convert_4_a3_e00(
                e,
                crate::word_as(pick),
                crate::word_as(ray)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a70,
            crate::cell_refs::operations::bgsdecalmanager_construct(e, crate::word_as(results))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3fb0,
            crate::cell_refs::lifecycle::clear_p_all_collector(
                e,
                crate::word_as(pick),
                crate::word_as(results)
            )
        );
        let previous = typed_call!(
            super::FAMILY,
            0x0088_8960,
            super::actor_p2_frame::pick_count_override(e)
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_6230,
            crate::havok::fields::bhk_world_set_pick_count_override(e, 1u8)
        );
        let player: u32 = e.global(PLAYER);
        let player_cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        );
        let player_world = typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(player_cell))
        );
        let mut hit = e.vcall(player_world, 0xC8, &args![pick]).u8();
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_6230,
            crate::havok::fields::bhk_world_set_pick_count_override(
                e,
                crate::word_as(previous as u32)
            )
        );
        let max = float_global(e, FLOAT_MAX);
        e.mem.set_f32(distance, max);
        let water = u8::from(typed_call!(
            super::FAMILY,
            0x009c_5af0,
            projectile_pick_auto_water(
                e,
                crate::word_as(this),
                crate::word_as(pick),
                crate::word_as(distance)
            )
        ));
        hit |= water;
        if hit != 0 {
            let reach = x87_quiet(e.mem.f32(distance));
            let base = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            );
            let processed = typed_call!(
                FAMILY,
                0x009c_0d80,
                fn_009c0d80(e, Ptr::new(pick), this, base, 0, 1, reach)
            );
            hit = u8::from(processed != 0);
        }
        if bool_setting(e, SETTING_DEBUG_IMPACTS) {
            let rgba = if engine_core::typed_call!(crate::env::FAMILY,0x0063_2ce0,crate::env::cast::pick_result(e,crate::word_as(pick))) != 0 {
                [1.0, 0.0, 0.0, 1.0]
            } else {
                [1.0, 1.0, 0.0, 1.0]
            };
            debug_color(e, color, rgba);
            let end = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(start),
                    crate::word_as(line_end),
                    crate::word_as(ray)
                )
            )
            .addr();
            let line = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_3890, crate::forms::impact_records::build_segment(e, crate::word_as(start), crate::word_as(color), crate::word_as(end), crate::word_as(color), crate::word_as(1u32)); words start, color, end, color, 1u32)).u32();
            let time = setting_float(e, SETTING_DEBUG_OBJECT_TIME);
            let tes: u32 = e.global(TES);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8e20,
                crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                    e,
                    crate::word_as(tes),
                    crate::word_as(line),
                    crate::word_as(time)
                )
            );
        }
        if engine_core::typed_call!(crate::env::FAMILY,0x0063_2ce0,crate::env::cast::pick_result(e,crate::word_as(pick))) != 0 {
            typed_call!(FAMILY, 0x009b_c8f0, fn_009bc8f0(e, this));
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3bc0,
            crate::cell_refs::operations::bgsdecalmanager_destruct_2(e, crate::word_as(results))
        );
        hit != 0
    })
}

/// Bytes of the `009c0d80` frame below `EBP` that the translation models
/// (its locals sit at their `EBP` offsets).
const IMPACT_PICK_FRAME: u32 = 0x600;

/// The `i`-th hit of a pick (`008cdd90`, `00460140`, `004a46b0`).
fn pick_hit(e: &mut Engine, pick: u32, index: i32) -> u32 {
    let collector = typed_call!(
        super::FAMILY,
        0x008c_dd90,
        super::run_008caa70::word_at_a8(e, crate::word_as(pick))
    );
    let hits = typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(collector))
    )
    .addr();
    typed_call!(
        crate::forms::FAMILY,
        0x004a_46b0,
        crate::forms::methods::get_stride(e, crate::word_as(hits), crate::word_as(index))
    )
}

/// The number of hits of a pick (`008cdd90`, `00460140`, `00726070`).
fn pick_hit_count(e: &mut Engine, pick: u32) -> i32 {
    let collector = typed_call!(
        super::FAMILY,
        0x008c_dd90,
        super::run_008caa70::word_at_a8(e, crate::word_as(pick))
    );
    let hits = typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(collector))
    )
    .addr();
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, hits))
        .into_ret()
        .i32()
}

/// The shape type of an entity (`0043b4f0` into `info`, `0043b4d0`).
fn shape_type(e: &mut Engine, entity: u32, info: u32) -> u32 {
    let shape = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4f0,
        crate::dispatch::scene::loaded_3d(e, crate::word_as(entity), crate::word_as(info))
    )
    .addr();
    typed_call!(
        crate::havok::FAMILY,
        0x0043_b4d0,
        crate::havok::filter::layer_of(e, crate::word_as(shape))
    )
}

/// A sound at a point: `BSAudio::GetSoundHandleByFilename` for the base
/// object's sound (flags 0x102) into `handle`, positioned
/// (`BSSoundHandle::SetPosition`) and played (`BSSoundHandle::Play(0)`).
fn play_impact_sound(e: &mut Engine, projectile: Ptr<Projectile>, handle: u32, point: u32) {
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(projectile))
    );
    let sound = typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(base))
    );
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(projectile))
    );
    let sound_again = typed_call!(
        crate::multibound::FAMILY,
        0x004f_d3e0,
        crate::multibound::getters::world_space(e, crate::word_as(base))
    );
    let file = typed_call!(
        crate::dispatch::FAMILY,
        0x0051_1840,
        crate::dispatch::forward::forward_to_member_get_location_name(
            e,
            crate::word_as(sound_again)
        )
    );
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    typed_call!(
        crate::audio::FAMILY,
        0x00ad_7480,
        crate::audio::bsaudio::bs_audio_get_sound_handle_by_filename(
            e,
            crate::word_as(audio),
            crate::word_as(handle),
            crate::word_as(file),
            0x102u32,
            crate::word_as(sound)
        )
    );
    let x = x87_quiet(e.mem.f32(point));
    let y = x87_quiet(e.mem.f32(point + 4));
    let z = x87_quiet(e.mem.f32(point + 8));
    e.call(0x00ad_8b60, &args![handle, x, y, z]);
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
    );
}

/// The cyan debug marker `009c0d80` draws at `position`.
fn impact_sound_marker(
    e: &mut Engine,
    color: u32,
    position: Option<u32>,
    projectile: Ptr<Projectile>,
) {
    let alpha = float_global(e, 0x0101_7870);
    let size = float_global(e, 0x0101_712c);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(color),
            0.0f32,
            1.0f32,
            1.0f32,
            crate::word_as(alpha)
        )
    );
    let marker = { let arg0 = size; let arg1 = color; let arg2 = 1u32; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_29b0, crate::forms::impact_records::make_tri_point(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2)); registers arg0, arg1, arg2) }.u32();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(marker))
    );
    let position = match position {
        Some(point) => point,
        None => {
            let root = e.vcall(projectile.addr(), 0x1D0, &args![]).u32();
            typed_call!(
                crate::draw::FAMILY,
                0x0045_bb80,
                crate::draw::packet::world_translate(e, crate::word_as(root))
            )
        }
    };
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(marker), crate::word_as(position))
    );
    let time = setting_float(e, SETTING_DEBUG_OBJECT_TIME);
    let tes: u32 = e.global(TES);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8e20,
        crate::cell_refs::tes_p2::tes_add_temp_debug_object(
            e,
            crate::word_as(tes),
            crate::word_as(marker),
            crate::word_as(time)
        )
    );
}

// Typed from 009c0d80
pub fn fn_009c0d80(
    e: &mut Engine,
    pick: Ptr,
    projectile: Ptr<Projectile>,
    base: u32,
    distance_out: u32,
    include_type_1e: u8,
    max_distance: f32,
) -> u32 {
    let mut base = base;
    if base == 0 && !projectile.is_null() {
        base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(projectile))
        );
    }
    let mut taken = false;
    let mut result = 0u32;
    let pick = pick.addr();
    if pick == 0
        || typed_call!(
            super::FAMILY,
            0x008c_dd90,
            super::run_008caa70::word_at_a8(e, crate::word_as(pick))
        ) == 0
    {
        return result;
    }
    e.with_stack(IMPACT_PICK_FRAME, |e, frame| {
        let at = |offset: u32| frame.addr() + IMPACT_PICK_FRAME - offset;
        let start = at(0x28);
        let direction = at(0x34);
        let hit = at(0xA0);
        let mut had_target = false;
        let mut target_reference = 0u32;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, start));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_85f0,
            crate::cell_refs::tes_p2::fn_004585f0(e, crate::word_as(pick), crate::word_as(start))
        );
        typed_call!(
            FAMILY,
            0x009c_1a20,
            fn_009c1a20(e, Ptr::new(pick), direction)
        );
        let mut index = 0i32;
        while !taken && index < pick_hit_count(e, pick) {
            let record = pick_hit(e, pick, index);
            typed_call!(
                crate::pathing::FAMILY,
                0x0069_6c30,
                crate::pathing::navmesh_misc::copy_assign_54(
                    e,
                    crate::word_as(hit),
                    crate::word_as(record)
                )
            );
            let distance = e.mem.f32(hit + 0x10) as f64;
            if !((max_distance as f64) < distance) {
                let collidable = e.mem.u32(hit + 0x50);
                let node = engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5820, crate::forms::file_records::get_av_object_for_collidable(e, crate::word_as(collidable)));
                let reference = typed_call!(
                    crate::scene::FAMILY,
                    0x0056_f930,
                    crate::scene::helpers::reference_for_3d(e, crate::word_as(node))
                );
                if node != 0 {
                    let mut take = true;
                    let world_object = typed_call!(crate::forms::FAMILY, 0x004b_5950, crate::forms::operations::globalfunc_query_limit(e, crate::word_as(collidable)));
                    let entity = if world_object != 0 {
                        typed_call!(crate::forms::FAMILY, 0x004b_5a80, crate::forms::operations::globalfunc_query_3(e, crate::word_as(world_object)))
                    } else {
                        0
                    };
                    if entity != 0 {
                        take = false;
                        if !projectile.is_null() && reference != 0 {
                            let mut flagged = shape_type(e, entity, at(0xBC)) == 0x17;
                            if !flagged {
                                flagged = shape_type(e, entity, at(0xC0)) == 0x18;
                            }
                            if flagged {
                                let extra = typed_call!(
                                    crate::scripts::FAMILY,
                                    0x005d_43c0,
                                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                                        e,
                                        crate::word_as(reference)
                                    )
                                );
                                e.call(0x005a_c750, &args![projectile, extra, 0x80u32]);
                                if typed_call!(
                                    crate::scene::FAMILY,
                                    0x0047_6c90,
                                    crate::scene::frame::word_at_f8(e, crate::word_as(projectile))
                                ) != 0
                                {
                                    let extra = typed_call!(
                                        crate::scripts::FAMILY,
                                        0x005d_43c0,
                                        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                                            e,
                                            crate::word_as(reference)
                                        )
                                    );
                                    let weapon = typed_call!(
                                        crate::scene::FAMILY,
                                        0x0047_6c90,
                                        crate::scene::frame::word_at_f8(
                                            e,
                                            crate::word_as(projectile)
                                        )
                                    );
                                    e.call(0x005a_c750, &args![weapon, extra, 0x100u32]);
                                }
                            }
                        }
                        let counts = typed_call!(
                            crate::draw_f::FAMILY,
                            0x0043_b300,
                            crate::draw_f::helpers::is_kind_of(
                                e,
                                0x0126_8444u32,
                                crate::word_as(entity)
                            )
                        ) || (include_type_1e != 0
                            && shape_type(e, entity, at(0xC4)) == 0x1E);
                        if counts {
                            had_target = true;
                            target_reference = reference;
                            take = refine_hit(e, frame.addr(), pick, node, take);
                        }
                    }
                    // 009c121d: the collidable is read again from the hit (`[EBP-0x50]`, its
                    // +0x50) after the short re-cast copied its first hit over it (009c11f7).
                    let collidable = e.mem.u32(hit + 0x50);
                    if !typed_call!(
                        FAMILY,
                        0x009c_2c80,
                        fn_009c2c80(e, reference, collidable, projectile.addr(), base)
                    ) {
                        take = false;
                    }
                    if take {
                        if !projectile.is_null() {
                            taken = add_hit_impact(e, frame.addr(), projectile, reference);
                            if taken {
                                result = node;
                            }
                        } else {
                            taken = true;
                            result = node;
                        }
                        if taken && distance_out != 0 {
                            let distance = x87_quiet(e.mem.f32(hit + 0x10));
                            e.mem.set_f32(distance_out, distance);
                        }
                    }
                }
            }
            index += 1;
        }
        if projectile.is_null() {
            return;
        }
        let unlimited: f64 = e.global(0x0102_31b0);
        if !taken && max_distance as f64 != unlimited {
            let scaled = at(0x50C);
            let end = at(0x518);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_bb20,
                crate::dispatch::math::times(
                    e,
                    crate::word_as(direction),
                    crate::word_as(scaled),
                    crate::word_as(x87_quiet(max_distance))
                )
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(start),
                    crate::word_as(end),
                    crate::word_as(scaled)
                )
            );
            if test_flags(e, projectile, 1) {
                let length = to_float(f64::from(typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, crate::word_as(scaled))
                )));
                typed_call!(super::FAMILY, 0x0097_95c0, super::methods::set_offset(e, crate::word_as(projectile), crate::word_as(length)));
                let [x, y, z] = point_words(e, scaled);
                typed_call!(
                    super::FAMILY,
                    0x009c_4e60,
                    fn_009c4e60(
                        e,
                        crate::word_as(projectile),
                        crate::word_as(x),
                        crate::word_as(y),
                        crate::word_as(z),
                        false
                    )
                );
            }
            e.vcall(
                projectile.addr(),
                0x32C,
                &args![0u32, end, 0x011a_9484u32, 0u32, 0xFFFF_FFFFu32, 8u32],
            );
        }
        if !taken && had_target {
            let player: u32 = e.global(PLAYER);
            if target_reference == 0 || target_reference != player {
                return;
            }
            let point = at(0x524);
            let handle = at(0x534);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
            typed_call!(crate::scripts::FAMILY, 0x005d_be60, crate::scripts::command_queries::store_interpolation(e, crate::word_as(pick), crate::word_as(point)));
            if typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(projectile))
            ) == 0
            {
                return;
            }
            let base = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(projectile))
            );
            if typed_call!(
                crate::multibound::FAMILY,
                0x004f_d3e0,
                crate::multibound::getters::world_space(e, crate::word_as(base))
            ) == 0
            {
                return;
            }
            play_impact_sound(e, projectile, handle, point);
            if e.global::<u8>(0x011f_20a4) != 0
                && e.vcall(projectile.addr(), 0x1D0, &args![]).u32() != 0
            {
                impact_sound_marker(e, at(0x544), None, projectile);
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
            );
            return;
        }
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(projectile))
        );
        if typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(base))
        ) == 0
        {
            return;
        }
        let player: u32 = e.global(PLAYER);
        if taken && target_reference == player {
            return;
        }
        if typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(projectile))
        ) == player
        {
            return;
        }
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        if typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(audio))
        ) == 0
        {
            return;
        }
        play_nearest_sound(e, frame.addr(), pick, projectile, target_reference);
    });
    result
}

/// The short re-cast of `009c0d80` for a target hit: returns whether the
/// hit is taken (`take` unchanged when the first collision object does not
/// qualify or nothing is hit).
fn refine_hit(e: &mut Engine, frame: u32, pick: u32, node: u32, take: bool) -> bool {
    let at = |offset: u32| frame + IMPACT_PICK_FRAME - offset;
    let first = { let arg0 = node; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5260, crate::forms::impact_records::find_first_collision_object(e, crate::word_as(arg0)); registers arg0) }.u32();
    let collision = if first != 0 {
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_a820,
            crate::distant_terrain::runs::held_at_10(e, crate::word_as(first))
        )
    } else {
        0
    };
    if collision == 0 {
        return take;
    }
    let info = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4f0,
        crate::dispatch::scene::loaded_3d(e, crate::word_as(collision), crate::word_as(at(0xD4)))
    )
    .addr();
    if !typed_call!(FAMILY, 0x009c_19e0, fn_009c19e0(e, Ptr::new(info)))
        && e.vcall(collision, 0x94, &args![]).u32() != 0
    {
        return take;
    }
    let mut take = take;
    let short_pick = at(0x190);
    let start = at(0x19C);
    let direction = at(0x1A8);
    let filter = at(0x1AC);
    let collector = at(0x4D0);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3c20,
        crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(short_pick))
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, start));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_85f0,
        crate::cell_refs::tes_p2::fn_004585f0(e, crate::word_as(pick), crate::word_as(start))
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
    typed_call!(
        FAMILY,
        0x009c_1a20,
        fn_009c1a20(e, Ptr::new(pick), direction)
    );
    let scale = float_global(e, 0x0101_62c0);
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9180,
        crate::pathing::point::scale_by(e, crate::word_as(at(0x34)), crate::word_as(scale))
    );
    let scale = float_global(e, 0x0101_62c0);
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9180,
        crate::pathing::point::scale_by(e, crate::word_as(direction), crate::word_as(scale))
    );
    let info = typed_call!(FAMILY, 0x009c_1a00, fn_009c1a00(e, Ptr::new(pick), filter));
    let word = e.mem.u32(info.addr());
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f70,
        crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
            e,
            crate::word_as(short_pick),
            crate::word_as(word)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3da0,
        crate::cell_refs::decal_picks::fn_004a3da0(
            e,
            crate::word_as(short_pick),
            crate::word_as(start)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x007f_68a0,
        crate::interface::framed::vatsmenu_invoke_convert_4_a3_e00(
            e,
            crate::word_as(short_pick),
            crate::word_as(direction)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3a70,
        crate::cell_refs::operations::bgsdecalmanager_construct(e, crate::word_as(collector))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3fb0,
        crate::cell_refs::lifecycle::clear_p_all_collector(
            e,
            crate::word_as(short_pick),
            crate::word_as(collector)
        )
    );
    let found = typed_call!(
        FAMILY,
        0x009c_5ba0,
        fn_009c5ba0(e, short_pick, node, 0u32, 1u32)
    );
    if found && pick_hit_count(e, short_pick) > 0 {
        let record = pick_hit(e, short_pick, 0);
        typed_call!(
            FAMILY,
            0x009c_1a70,
            fn_009c1a70(e, Ptr::new(at(0xA0)), record)
        );
        take = true;
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3bc0,
        crate::cell_refs::operations::bgsdecalmanager_destruct_2(e, crate::word_as(collector))
    );
    take
}

/// Adds the impact for a taken hit of `009c0d80` (virtual +0x32C); returns
/// its result.
fn add_hit_impact(e: &mut Engine, frame: u32, projectile: Ptr<Projectile>, reference: u32) -> bool {
    let at = |offset: u32| frame + IMPACT_PICK_FRAME - offset;
    let hit = at(0xA0);
    let scaled = at(0x4E0);
    let point = at(0x4EC);
    let normal = at(0x4F8);
    let distance = x87_quiet(e.mem.f32(hit + 0x10));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            crate::word_as(at(0x34)),
            crate::word_as(scaled),
            crate::word_as(distance)
        )
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(at(0x28)),
            crate::word_as(point),
            crate::word_as(scaled)
        )
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, normal));
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3970,
        crate::cell_refs::reference_lifecycle::bgsdecalmanager_initialize(
            e,
            crate::word_as(normal),
            crate::word_as(hit)
        )
    );
    if test_flags(e, projectile, 1) {
        let length = to_float(f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(scaled))
        )));
        typed_call!(
            super::FAMILY,
            0x0097_95c0,
            super::methods::set_offset(e, crate::word_as(projectile), crate::word_as(length))
        );
        let [x, y, z] = point_words(e, scaled);
        typed_call!(
            super::FAMILY,
            0x009c_4e60,
            fn_009c4e60(
                e,
                crate::word_as(projectile),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(z),
                false
            )
        );
    }
    let mut key = 0xFFFF_FFFFu32;
    for slot in 0..8 {
        let value = e.mem.u32(hit + 0x20 + 4 * slot);
        if value == 0xFFFF_FFFF {
            break;
        }
        key = value;
    }
    let collidable = e.mem.u32(hit + 0x50);
    e.vcall(
        projectile.addr(),
        0x32C,
        &args![reference, point, normal, collidable, key, 0x24u32],
    )
    .bool()
}

/// The near-miss sound of `009c0d80`: the point of the ray (pick start to
/// the hit reference's position, or the pick's `004587f0` end) nearest the
/// listener's position (its virtual +0xC), played when closer than the
/// `double` at `01088210`.
fn play_nearest_sound(
    e: &mut Engine,
    frame: u32,
    pick: u32,
    projectile: Ptr<Projectile>,
    target_reference: u32,
) {
    let at = |offset: u32| frame + IMPACT_PICK_FRAME - offset;
    let start = at(0x554);
    let end = at(0x560);
    let ray = at(0x56C);
    let to_listener = at(0x578);
    let listener_position = at(0x584);
    for local in [start, end, ray, to_listener, listener_position] {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local));
    }
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    let listener = typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(audio))
    );
    let position = e.vcall(listener, 0xC, &args![]).u32();
    copy_point(e, listener_position, position);
    if target_reference != 0 {
        let position = e.vcall(target_reference, 0x1F4, &args![]).u32();
        copy_point(e, end, position);
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_87f0,
            crate::cell_refs::tes_p2::fn_004587f0(e, crate::word_as(pick), crate::word_as(end))
        );
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_85f0,
        crate::cell_refs::tes_p2::fn_004585f0(e, crate::word_as(pick), crate::word_as(start))
    );
    let difference = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(end),
            crate::word_as(at(0x594)),
            crate::word_as(start)
        )
    )
    .addr();
    copy_point(e, ray, difference);
    let difference = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(listener_position),
            crate::word_as(at(0x5A0)),
            crate::word_as(start)
        )
    )
    .addr();
    copy_point(e, to_listener, difference);
    let along = typed_call!(
        leaf::FAMILY,
        0x004b_6190,
        leaf::point3_dot(e, ray, to_listener)
    )
    .into_ret()
    .f64();
    let length = typed_call!(leaf::FAMILY, 0x004b_6190, leaf::point3_dot(e, ray, ray))
        .into_ret()
        .f64();
    let fraction = to_float(along as f64 / length as f64);
    let nearest = at(0x5C4);
    let step = typed_call!(
        crate::pathing::FAMILY,
        0x004a_3760,
        crate::pathing::point::scaled(
            e,
            crate::word_as(at(0x5B8)),
            crate::word_as(fraction),
            crate::word_as(ray)
        )
    )
    .addr();
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(start),
            crate::word_as(nearest),
            crate::word_as(step)
        )
    );
    let offset = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(listener_position),
            crate::word_as(at(0x5D0)),
            crate::word_as(nearest)
        )
    )
    .addr();
    let distance = to_float(f64::from(typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(offset))
    )));
    let limit: f64 = e.global(0x0108_8210);
    if !((distance as f64) < limit) {
        return;
    }
    let handle = at(0x5E4);
    play_impact_sound(e, projectile, handle, nearest);
    if e.global::<u8>(0x011f_20a4) != 0 {
        impact_sound_marker(e, at(0x5F4), Some(nearest), projectile);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
    );
}

// Typed from 009c19e0
/// Whether bit 0x4000 of the first word is set.
pub fn fn_009c19e0(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr()) & 0x4000 != 0
}

// Typed from 009c1a00
pub fn fn_009c1a00(e: &mut Engine, this: Ptr, result: u32) -> Ptr {
    let word = e.mem.u32(this.addr() + 0x24);
    typed_call!(
        crate::dispatch::FAMILY,
        0x008c_71b0,
        crate::dispatch::refs::store_word(e, crate::word_as(result), crate::word_as(word))
    );
    Ptr::new(result)
}

// Typed from 009c1a20
/// Writes the vector at +0x90 (`009c1a50`) into `result` (`00458620`).
pub fn fn_009c1a20(e: &mut Engine, this: Ptr, result: u32) {
    let vector = typed_call!(FAMILY, 0x009c_1a50, fn_009c1a50(e, this));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8620,
        crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(result), crate::word_as(vector))
    );
}

// Typed from 009c1a50
/// The address of the vector at +0x90.
pub fn fn_009c1a50(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr() + 0x90
}

// Typed from 009c1a70
/// Copies a hit record (`009c1aa0`) and its word at +0x50; returns `this`.
pub fn fn_009c1a70(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    typed_call!(FAMILY, 0x009c_1aa0, fn_009c1aa0(e, this, source));
    let word = e.mem.u32(source + 0x50);
    e.mem.set_u32(this.addr() + 0x50, word);
    this
}

// Typed from 009c1aa0
pub fn fn_009c1aa0(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    typed_call!(FAMILY, 0x009c_1b00, fn_009c1b00(e, this, source));
    for index in 0..8 {
        let word = e.mem.u32(source + 0x20 + 4 * index);
        e.mem.set_u32(this.addr() + 0x20 + 4 * index, word);
    }
    let word = e.mem.u32(source + 0x40);
    e.mem.set_u32(this.addr() + 0x40, word);
    this
}

// Typed from 009c1b00
pub fn fn_009c1b00(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f10,
        crate::cell_refs::decal_picks::fn_004a3f10(e, crate::word_as(this), crate::word_as(source))
    );
    let fraction = x87_quiet(e.mem.f32(source + 0x10));
    e.mem.set_f32(this.addr() + 0x10, fraction);
    let word = e.mem.u32(source + 0x14);
    e.mem.set_u32(this.addr() + 0x14, word);
    for index in 0..2 {
        let word = e.mem.u32(source + 0x18 + 4 * index);
        e.mem.set_u32(this.addr() + 0x18 + 4 * index, word);
    }
    this
}

// Typed from 009c1b70
pub fn projectile_process_impacts(e: &mut Engine, this: Ptr<Projectile>) -> bool {
    let mut processed = false;
    let mut target_alive = false;
    if e.get(this, Projectile::bImpactProcessed)
        || typed_call!(
            leaf::FAMILY,
            0x0082_56d0,
            leaf::both_words_zero(e, this.byte_add(IMPACT_LIST))
        )
    {
        return processed;
    }
    let mut node = this.addr() + IMPACT_LIST;
    loop {
        if node == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            break;
        }
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let impact: Ptr<ImpactData> = Ptr::new(e.mem.u32(item));
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        let mut changed = false;
        let collidee = e.get(impact, ImpactData::pCollidee);
        if collidee != 0
            && f64::from(typed_call!(
                super::FAMILY,
                0x0088_5d70,
                super::actor_p2_speed::float_dc(e, crate::word_as(this))
            )) > 0.0
            && e.get(impact, ImpactData::bDoDamage)
        {
            let root_before = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_fcd0,
                crate::dispatch::scene::reference_3d(e, crate::word_as(collidee))
            )
            .addr();
            let mut combat_hit = false;
            if typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(this))
            ) != 0
            {
                let shooter = typed_call!(
                    crate::setup::FAMILY,
                    0x0087_4480,
                    crate::setup::pass::word_fc(e, crate::word_as(this))
                );
                if is_actor(e, shooter) && is_actor(e, collidee) {
                    let shooter = typed_call!(
                        crate::setup::FAMILY,
                        0x0087_4480,
                        crate::setup::pass::word_fc(e, crate::word_as(this))
                    );
                    combat_hit = !typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_7b90,
                        crate::cell_refs::fields::extradataobjects_test_u32_at_8(
                            e,
                            crate::word_as(shooter)
                        )
                    );
                }
            }
            if combat_hit {
                target_alive = !e.vcall(collidee, 0x22C, &args![0u32]).bool();
                typed_call!(
                    FAMILY,
                    0x009c_30d0,
                    projectile_combat_hit(e, this, collidee, 0)
                );
            } else {
                target_alive = damage_collidee(e, this, impact, collidee, target_alive);
            }
            if root_before
                != typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_fcd0,
                    crate::dispatch::scene::reference_3d(e, crate::word_as(collidee))
                )
                .addr()
            {
                changed = true;
            }
        }
        let protected = collidee != 0
            && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, collidee)) & 0x20 != 0;
        if !protected && !impact_skipped_by_base(e, this) && !changed {
            notify_vats_shooters(e, this, collidee, target_alive);
            let world_object = e.get(impact, ImpactData::pTargetWorldObject);
            let world_object = if world_object != 0 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0046_0140,
                    crate::dispatch::refs::at_10(e, crate::word_as(world_object))
                )
                .addr()
            } else {
                0
            };
            let material = e.get(impact, ImpactData::eMaterial);
            typed_call!(
                FAMILY,
                0x009c_20e0,
                fn_009c20e0(
                    e,
                    this,
                    collidee,
                    impact.byte_add(4),
                    impact.byte_add(0x10),
                    world_object,
                    material,
                )
            );
            let [vx, vy, vz] = e.with_stack(NI_POINT3_SIZE, |e, local| {
                let vector = engine_core::typed_call!(
                    super::FAMILY,
                    0x009b_7010,
                    super::combat_groups::hitdata_initialize_count(
                        e,
                        crate::word_as(this),
                        crate::word_as(local)
                    )
                )
                .addr();
                point_words(e, vector)
            });
            let [lx, ly, lz] = point_words(e, impact.addr() + 4);
            typed_call!(
                FAMILY,
                0x009c_2e80,
                fn_009c2e80(e, this, lx, ly, lz, vx, vy, vz, world_object)
            );
        }
        processed = true;
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_7b90,
            crate::cell_refs::fields::extradataobjects_test_u32_at_8(e, crate::word_as(this))
        ) {
            break;
        }
    }
    e.set(this, Projectile::bImpactProcessed, true);
    // The seam after that store (`0x9C20BF`, ADR-0016): JIP LN NVSE's ProjectileImpact hook,
    // which makes the same store and runs the projectile's impact events, with the projectile;
    // its answer is not used. While the hook has no user: one load.
    if e.hook_users(engine_core::extend::Hook::ProjectileImpact) != 0 {
        e.site(0x009c_20bf, &[this.addr()]);
    }
    processed
}

/// The non-combat damage of `Projectile::ProcessImpacts`; returns the new
/// "target alive" flag (unchanged when the collidee is not an actor).
fn damage_collidee(
    e: &mut Engine,
    this: Ptr<Projectile>,
    impact: Ptr<ImpactData>,
    collidee: u32,
    target_alive: bool,
) -> bool {
    let mut target_alive = target_alive;
    let world_object = e.get(impact, ImpactData::pTargetWorldObject);
    let body = typed_call!(
        crate::forms::FAMILY,
        0x004b_5a80,
        crate::forms::operations::globalfunc_query_3(e, crate::word_as(world_object))
    );
    if body != 0
        && engine_core::abi::RetVal::into_ret(typed_call!(
            crate::forms::FAMILY,
            0x0051_7630,
            crate::forms::operations::query_object_proxy(e, crate::word_as(body))
        ))
        .i32()
            < 4
    {
        let cause = e.vcall(this.addr(), 0x168, &args![]).u32();
        e.vcall(collidee, 0x164, &args![cause]);
    }
    let mut actor = 0u32;
    if typed_call!(
        crate::setup::FAMILY,
        0x0087_4480,
        crate::setup::pass::word_fc(e, crate::word_as(this))
    ) != 0
    {
        let shooter = typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        );
        if is_actor(e, shooter) {
            actor = typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(this))
            );
        }
    }
    let mut bonus = 0.0f32;
    if actor != 0
        && e.vcall(actor, 0x360, &args![]).bool()
        && typed_call!(
            crate::game_update::FAMILY,
            0x0052_5430,
            crate::game_update::readers::word_8_set(e, crate::word_as(VATS))
        )
        && typed_call!(
            crate::scene::FAMILY,
            0x0047_6c90,
            crate::scene::frame::word_at_f8(e, crate::word_as(this))
        ) != 0
    {
        let weapon = typed_call!(
            crate::scene::FAMILY,
            0x0047_6c90,
            crate::scene::frame::word_at_f8(e, crate::word_as(this))
        );
        bonus = typed_call!(
            crate::forms::FAMILY,
            0x0064_5c20,
            crate::forms::unplaced_a_009::weapon_critical_damage(e, crate::word_as(weapon))
        ) as f32;
    }
    let damage = to_float(
        f64::from(typed_call!(
            super::FAMILY,
            0x0088_5d70,
            super::actor_p2_speed::float_dc(e, crate::word_as(this))
        )) + bonus as f64,
    );
    if is_actor(e, collidee) {
        e.with_stack(4, |e, pointer| {
            let block = allocate(e, 0x64);
            let hit = if block != 0 {
                typed_call!(
                    super::FAMILY,
                    0x009b_4d90,
                    super::operations::hit_data_constructor(e, crate::word_as(block))
                )
                .addr()
            } else {
                0
            };
            typed_call!(
                super::FAMILY,
                0x008c_1c30,
                super::actor_p7::construct_hit_data_pointer(
                    e,
                    crate::word_as(pointer),
                    crate::word_as(hit)
                )
            );
            let hit = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009b_5650,
                crate::ai::hitdata::hit_data_initialize_hit_data_ov4(
                    e,
                    crate::word_as(hit),
                    crate::word_as(0u32),
                    crate::word_as(collidee),
                    crate::word_as(0u32),
                    crate::word_as(this)
                )
            );
            target_alive = !e.vcall(collidee, 0x22C, &args![0u32]).bool();
            let hit = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
            typed_call!(
                super::FAMILY,
                0x0089_a760,
                super::actor_p3::actor_hit_me(
                    e,
                    crate::word_as(collidee),
                    crate::word_as(hit),
                    0u8
                )
            );
            typed_call!(
                super::FAMILY,
                0x008c_1c60,
                super::actor_p7::release_hit_data_pointer(e, crate::word_as(pointer))
            );
        });
    } else {
        let collidee = e.get(impact, ImpactData::pCollidee);
        e.vcall(collidee, 0x144, &args![x87_quiet(damage), 0u32]);
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_7ba0,
        crate::forms::fields::test_bit_23_at_8(e, crate::word_as(collidee))
    ) {
        let player: u32 = e.global(PLAYER);
        if typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        ) == player
        {
            let strength = float_global(e, 0x0102_918c);
            let player: u32 = e.global(PLAYER);
            typed_call!(
                super::FAMILY,
                0x0096_3eb0,
                super::playercharacter_p3::fn_00963eb0(
                    e,
                    crate::word_as(player),
                    10u32,
                    crate::word_as(strength),
                    0u32
                )
            );
        }
    }
    target_alive
}

/// Whether the base object makes `Projectile::ProcessImpacts` skip the
/// impact's effects: `004fd360` holds while neither `00975300` nor
/// `005de080` does.
fn impact_skipped_by_base(e: &mut Engine, this: Ptr<Projectile>) -> bool {
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x004f_d360,
        crate::dispatch::forward::forward_4(e, crate::word_as(base))
    ) {
        return false;
    }
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if typed_call!(
        super::FAMILY,
        0x0097_5300,
        super::process_lists::fn_00975300(e, crate::word_as(base))
    ) {
        return false;
    }
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    !typed_call!(
        crate::dispatch::FAMILY,
        0x005d_e080,
        crate::dispatch::forward::tesscriptfunctions_forward_form_flag_test(
            e,
            crate::word_as(base)
        )
    )
}

/// Notifies VATS (`0082ee10`) when the shooter is the VATS shooter at
/// `011f21e8` hitting an actor, or the one at `011f21ec` hitting an actor
/// whose virtual +0x22C holds while the target was alive.
fn notify_vats_shooters(e: &mut Engine, this: Ptr<Projectile>, collidee: u32, target_alive: bool) {
    let first: u32 = e.global(0x011f_21e8);
    if first != 0
        && first
            == typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(this))
            )
        && collidee != 0
        && is_actor(e, collidee)
    {
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0082_ee10,
            crate::main_unit::resource_management::play_stranger_cue(e)
        );
    }
    let second: u32 = e.global(0x011f_21ec);
    if second != 0
        && second
            == typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(this))
            )
        && collidee != 0
        && is_actor(e, collidee)
        && e.vcall(collidee, 0x22C, &args![0u32]).bool()
        && target_alive
    {
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0082_ee10,
            crate::main_unit::resource_management::play_stranger_cue(e)
        );
    }
}

/// Bytes of the `009c20e0` frame below `EBP` that the translation models.
const IMPACT_EFFECTS_FRAME: u32 = 0x2F0;

/// A `float` the game stores and then pushes through the x87 stack.
fn rounded(value: f64) -> f32 {
    x87_quiet(to_float(value))
}

/// Plays a sound form at a point (`009c20e0`): handle from
/// `BSAudio::GetSoundHandleByFilename` (flags 0x4102), positioned, played,
/// released.
fn play_sound_at(e: &mut Engine, handle: u32, sound: u32, location: Ptr) {
    let file = typed_call!(
        crate::dispatch::FAMILY,
        0x0051_1840,
        crate::dispatch::forward::forward_to_member_get_location_name(e, crate::word_as(sound))
    );
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    typed_call!(
        crate::audio::FAMILY,
        0x00ad_7480,
        crate::audio::bsaudio::bs_audio_get_sound_handle_by_filename(
            e,
            crate::word_as(audio),
            crate::word_as(handle),
            crate::word_as(file),
            0x4102u32,
            crate::word_as(sound)
        )
    );
    let x = x87_quiet(e.mem.f32(location.addr()));
    let y = x87_quiet(e.mem.f32(location.addr() + 4));
    let z = x87_quiet(e.mem.f32(location.addr() + 8));
    e.call(0x00ad_8b60, &args![handle, x, y, z]);
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
    );
}

// Typed from 009c20e0
pub fn fn_009c20e0(
    e: &mut Engine,
    this: Ptr<Projectile>,
    collidee: u32,
    location: Ptr,
    normal: Ptr,
    _world_object: u32,
    material: u32,
) {
    let mut visible = true;
    let camera = typed_call!(
        crate::forms::FAMILY,
        0x0052_4c90,
        crate::forms::methods::tesobjectweap_read_global(e)
    );
    let camera_position = typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(camera))
    );
    e.with_stack(IMPACT_EFFECTS_FRAME, |e, frame| {
        let at = |offset: u32| frame.addr() + IMPACT_EFFECTS_FRAME - offset;
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(location),
                crate::word_as(at(0x1C)),
                crate::word_as(camera_position)
            )
        );
        if (typed_call!(
            crate::forms::FAMILY,
            0x0052_5420,
            crate::forms::fields::tesobjectweap_read_global_u8(e)
        ) != 0)
        {
            visible = false;
        } else {
            let distance = f64::from(typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(at(0x1C)))
            ));
            let limit = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, 0x011c_e26cu32)
            );
            if (e.mem.f32(limit) as f64) < distance {
                visible = false;
            } else {
                let size = float_global(e, 0x0101_e340);
                let camera = typed_call!(
                    crate::forms::FAMILY,
                    0x0052_4c90,
                    crate::forms::methods::tesobjectweap_read_global(e)
                );
                let [x, y, z] = point_words(e, location.addr());
                if !(engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x004b_61d0,
                    crate::scene::unplaced_a_004::test_point_in_frustum(
                        e,
                        crate::word_as(x),
                        crate::word_as(y),
                        crate::word_as(z),
                        crate::word_as(camera),
                        crate::word_as(size)
                    )
                ) != 0)
                {
                    visible = false;
                }
            }
        }
        if collidee != 0 && is_actor(e, collidee) {
            return;
        }
        if collidee != 0 {
            let extra = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(collidee)
                )
            );
            e.call(0x005a_c750, &args![this, extra, 0x80u32]);
            if e.get(this, Projectile::pWeaponSource) != 0 {
                let extra = typed_call!(
                    crate::scripts::FAMILY,
                    0x005d_43c0,
                    crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                        e,
                        crate::word_as(collidee)
                    )
                );
                let weapon = e.get(this, Projectile::pWeaponSource);
                e.call(0x005a_c750, &args![weapon, extra, 0x100u32]);
            }
        }
        let weapon = e.get(this, Projectile::pWeaponSource);
        let data = if weapon != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_2ba0,
                crate::forms::unplaced_a_005::weapons::weapon_impact_for_material(
                    e,
                    crate::word_as(weapon),
                    crate::word_as(material)
                )
            )
        } else {
            0
        };
        if data == 0 {
            return;
        }
        let texture = typed_call!(
            crate::multibound::FAMILY,
            0x0067_33e0,
            crate::multibound::getters::word_at_48(e, crate::word_as(data))
        );
        if texture != 0 {
            add_impact_decals(
                e,
                frame.addr(),
                this,
                location,
                normal,
                material,
                data,
                texture,
            );
        }
        if visible {
            add_impact_effect(e, frame.addr(), this, location, normal, data);
        }
        let cause = e.vcall(this.addr(), 0x168, &args![]).u32();
        if cause != 0 && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, cause)) != 0 {
            let actor = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, cause));
            if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                let value = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0058_e790,
                    crate::forms::entry_conditions::query_value_address(e, crate::word_as(data))
                );
                let [x, y, z] = point_words(e, location.addr());
                e.vcall(process, 0xFC, &args![actor, x, y, z, value, 0u32, 0u32]);
            }
        }
        let sound = typed_call!(
            crate::magic::FAMILY,
            0x0068_a810,
            crate::magic::fields::bstempeffectparticle_read_u32_at_4c(e, crate::word_as(data))
        );
        if sound != 0 {
            play_sound_at(e, at(0x26C), sound, location);
        }
        let sound = typed_call!(
            crate::magic::FAMILY,
            0x0068_a830,
            crate::magic::fields::bstempeffectparticle_read_u32_at_50(e, crate::word_as(data))
        );
        if sound != 0 {
            play_sound_at(e, at(0x278), sound, location);
        }
    });
}

/// The decal part of `009c20e0`.
#[allow(clippy::too_many_arguments)]
fn add_impact_decals(
    e: &mut Engine,
    frame: u32,
    this: Ptr<Projectile>,
    location: Ptr,
    normal: Ptr,
    material: u32,
    data: u32,
    texture: u32,
) {
    let at = |offset: u32| frame + IMPACT_EFFECTS_FRAME - offset;
    let unit_normal = at(0x50);
    let decal_location = at(0x40);
    copy_point(e, unit_normal, normal.addr());
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_0c10,
        crate::dispatch::math::normalize(e, crate::word_as(unit_normal))
    );
    copy_point(e, decal_location, location.addr());
    if e.get(this, Projectile::fDecalSize) as f64 == 0.0 {
        let high = to_float(typed_call!(crate::cell_refs::FAMILY, 0x004a_40c0, crate::cell_refs::operations::query_offset_2(e, crate::word_as(data)); registers data).f64());
        let low = to_float(typed_call!(crate::cell_refs::FAMILY, 0x004a_40a0, crate::cell_refs::operations::query_offset(e, crate::word_as(data)); registers data).f64());
        let size = to_float(typed_call!(crate::forms::FAMILY, 0x0047_6b70, crate::forms::operations::random_float(e, crate::word_as(low), crate::word_as(high)); registers low, high).f64());
        e.set(this, Projectile::fDecalSize, size);
    }
    let size = x87_quiet(e.get(this, Projectile::fDecalSize));
    let caster = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_2a70,
        crate::havok::decal_caster::cached_caster(e, size, 1u8)
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_33c0,
        crate::havok::decal_caster::choose_layers(e, crate::word_as(caster), 0)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_1a10,
        crate::dispatch::forward::bgsdecalmanager_forward_collision_call(
            e,
            crate::word_as(caster),
            8u32,
            0u8
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_1a10,
        crate::dispatch::forward::bgsdecalmanager_forward_collision_call(
            e,
            crate::word_as(caster),
            0x1Du32,
            0u8
        )
    );
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    let world = if cell != 0 {
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        )
    } else {
        0
    };
    if world == 0 {
        return;
    }
    typed_call!(
        crate::havok::FAMILY,
        0x0062_31a0,
        crate::havok::decal_caster::decal_caster_add(
            e,
            crate::word_as(caster),
            crate::word_as(world)
        )
    );
    let collector = at(0x184);
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_d350,
        crate::env::trap::construct_all_pairs(e, crate::word_as(collector))
    );
    typed_call!(
        crate::havok::FAMILY,
        0x0062_3090,
        crate::havok::decal_caster::pair_records(
            e,
            crate::word_as(caster),
            crate::word_as(location),
            crate::word_as(collector)
        )
    );
    let bodies = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(collector))
    );
    let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, bodies))
        .into_ret()
        .i32();
    let random_scale = to_float(typed_call!(crate::cell_refs::FAMILY, 0x004a_4240, crate::cell_refs::operations::query_elapsed_time_owner(e); registers ).f64());
    let range = float_global(e, 0x0101_e570);
    let random = to_float(typed_call!(crate::forms::FAMILY, 0x0047_6b70, crate::forms::operations::random_float(e, 0.0f32, crate::word_as(range)); registers 0.0f32, range).f64());
    let random = f64::from(typed_call!(
        crate::crt::FAMILY,
        0x0040_6cc0,
        crate::crt::game_wrappers::floor_float_copy(e, crate::word_as(random))
    ));
    let variant = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, random)
    ))
    .u8();
    let mut previous = 0u32;
    for index in 0..count {
        let bodies = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3f40,
            crate::extra_data::records::plane_center(e, crate::word_as(collector))
        );
        let pair = engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_e150,
            crate::env::trap::element_address(e, crate::word_as(bodies), crate::word_as(index))
        );
        let body = e.mem.u32(pair + 8);
        if body == 0 {
            continue;
        }
        let mut body_material = material;
        let bodies = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3f40,
            crate::extra_data::records::plane_center(e, crate::word_as(collector))
        );
        let pair = engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_e150,
            crate::env::trap::element_address(e, crate::word_as(bodies), crate::word_as(index))
        );
        let key = e.mem.u32(pair + 0xC);
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, body));
        let shape = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a40,
            crate::cell_refs::methods::bgsdecalmanager_get(e, crate::word_as(node))
        );
        if shape == 0 {
            continue;
        }
        if key != 0xFFFF_FFFF {
            let container = e.vcall(shape, 0xCC, &args![]).u32();
            if container != 0 {
                body_material = e.vcall(container, 0xE0, &args![key]).u32();
            }
        } else {
            body_material = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0062_05a0,
                crate::havok::zone_target::material_index(e, crate::word_as(shape))
            );
        }
        if body_material != material || body == previous {
            continue;
        }
        previous = body;
        let shape_kind = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b540,
            crate::dispatch::scene::handle_3d(e, crate::word_as(body))
        );
        let wrapped = typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(
                e,
                crate::word_as(at(0x27C)),
                crate::word_as(shape_kind)
            )
        )
        .addr();
        let single = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a20,
            crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(wrapped))
        ) == 1;
        let mut object = 0u32;
        if single {
            let entity = typed_call!(
                crate::forms::FAMILY,
                0x004b_59f0,
                crate::forms::operations::globalfunc_query_in_order(e, crate::word_as(body))
            );
            if entity != 0 {
                let property = e
                    .call(0x00c8_5ef0, &args![at(0x284), entity, 0x011f_4a20u32])
                    .u32();
                object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, property));
                if object != 0
                    && typed_call!(
                        super::FAMILY,
                        0x0096_11e0,
                        super::actor_frame::word_at_18(e, crate::word_as(object))
                    ) != 0
                {
                    object = typed_call!(
                        super::FAMILY,
                        0x0096_11e0,
                        super::actor_frame::word_at_18(e, crate::word_as(object))
                    );
                }
            }
        } else {
            object = typed_call!(
                crate::havok::FAMILY,
                0x00c7_fa90,
                crate::havok::world::scene_object_of(e, crate::word_as(body))
            );
        }
        let reference = typed_call!(
            crate::scene::FAMILY,
            0x0056_f930,
            crate::scene::helpers::reference_for_3d(e, crate::word_as(object))
        );
        if !single
            && !(reference != 0
                && engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_1060,
                    crate::cell_refs::bgsdecalmanager::fn_004a1060(
                        e,
                        crate::word_as(reference),
                        crate::word_as(1u32)
                    )
                ))
        {
            continue;
        }
        let [x, y, z] = point_words(e, location.addr());
        let tes: u32 = e.global(TES);
        let manager = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_19d0,
            crate::cell_refs::tes_rest::fn_004519d0(
                e,
                crate::word_as(tes),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(z)
            )
        );
        let decal = at(0x22C);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_37b0,
            crate::cell_refs::bgsdecalmanager::fn_004a37b0(e, crate::word_as(decal))
        );
        copy_point(e, decal, decal_location);
        copy_point(e, decal + 0xC, unit_normal);
        let size = x87_quiet(e.get(this, Projectile::fDecalSize));
        e.mem.set_f32(at(0x1F4), size);
        let size = x87_quiet(e.get(this, Projectile::fDecalSize));
        e.mem.set_f32(at(0x1F0), size);
        let depth = to_float(typed_call!(
            super::FAMILY,
            0x008a_ff10,
            super::actor_melee::impact_value_54(e, crate::word_as(data))
        ));
        e.mem.set_f32(at(0x1EC), depth);
        e.mem.set_u32(at(0x204), object);
        e.mem.set_u32(at(0x1FC), texture);
        e.mem.set_f32(at(0x1E8), x87_quiet(random_scale));
        e.mem.set_u8(at(0x1BC), variant);
        let value = typed_call!(crate::cell_refs::FAMILY, 0x004a_4140, crate::cell_refs::operations::test_offset_2(e, crate::word_as(data)); registers data).u8();
        e.mem.set_u8(at(0x1B7), value);
        let value = typed_call!(crate::cell_refs::FAMILY, 0x004a_4180, crate::cell_refs::operations::test_offset_3(e, crate::word_as(data)); registers data).u8();
        e.mem.set_u8(at(0x1B8), value);
        let value = typed_call!(crate::cell_refs::FAMILY, 0x004a_4100, crate::cell_refs::operations::test_offset(e, crate::word_as(data)); registers data).u8();
        e.mem.set_u8(at(0x1B9), value);
        let value = to_float(typed_call!(crate::cell_refs::FAMILY, 0x004a_41c0, crate::cell_refs::operations::virtual_actor_path_handler_query_offset(e, crate::word_as(data)); registers data).f64());
        e.mem.set_f32(at(0x1E0), value);
        let value = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_41e0,
            crate::cell_refs::operations::query_offset_3(e, crate::word_as(data)); registers data)
        .u8();
        e.mem.set_u8(at(0x1B6), value);
        let value = to_float(typed_call!(crate::cell_refs::FAMILY, 0x004a_40e0, crate::cell_refs::operations::tes_actor_base_data_query_offset(e, crate::word_as(data)); registers data).f64());
        e.mem.set_f32(at(0x1D8), value);
        let value = to_float(f64::from(typed_call!(
            super::FAMILY,
            0x009a_9350,
            super::combat_utilities::sectors::float_at_38(e, crate::word_as(data))
        )));
        e.mem.set_f32(at(0x1D4), value);
        let scale: f64 = e.global(0x0101_e568);
        let color = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4220,
            crate::cell_refs::operations::bgs_save_form_buffer_get_form(e, crate::word_as(data))
        );
        let red = rounded((x87_step(((color >> 16) & 0xFF) as f64) / scale).value());
        let color = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4220,
            crate::cell_refs::operations::bgs_save_form_buffer_get_form(e, crate::word_as(data))
        );
        let green = rounded((x87_step(((color >> 8) & 0xFF) as f64) / scale).value());
        let color = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4220,
            crate::cell_refs::operations::bgs_save_form_buffer_get_form(e, crate::word_as(data))
        );
        let blue = rounded((x87_step((color & 0xFF) as f64) / scale).value());
        let rgb = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, at(0x290), blue, green, red)
        );
        copy_point(e, at(0x1CC), rgb);
        if body_material == 3 {
            e.mem.set_u8(at(0x1B3), 1);
        }
        typed_call!(crate::cell_refs::FAMILY, 0x004a_3fe0, crate::cell_refs::methods::bgs_decal_emitter_update_decal_manager_instance(e, crate::word_as(manager), crate::word_as(decal), 1u32, 0u8); words manager, decal, 1u32, 0u32);
    }
    if count > 0 {
        e.set(this, Projectile::fDecalSize, 0.0);
    }
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_d4b0,
        crate::env::trap::destroy_all_pairs(e, crate::word_as(collector))
    );
}

/// The impact-effect part of `009c20e0`.
fn add_impact_effect(
    e: &mut Engine,
    frame: u32,
    this: Ptr<Projectile>,
    location: Ptr,
    normal: Ptr,
    data: u32,
) {
    let at = |offset: u32| frame + IMPACT_EFFECTS_FRAME - offset;
    let model = e.vcall(data + 0x18, 0x14, &args![]).u32();
    if model == 0 || e.mem.i8(model) == 0 {
        return;
    }
    let direction = at(0x244);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
    match typed_call!(
        super::FAMILY,
        0x005f_36f0,
        super::movement::word_at_34(e, crate::word_as(data))
    ) {
        1 => {
            let moving = typed_call!(
                crate::pathing::FAMILY,
                0x004a_0bd0,
                crate::pathing::point::negated(
                    e,
                    crate::word_as(this.byte_add(MOVEMENT_DIRECTION)),
                    crate::word_as(at(0x29C))
                )
            )
            .addr();
            copy_point(e, direction, moving);
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_0c10,
                crate::dispatch::math::normalize(e, crate::word_as(direction))
            );
        }
        2 => {
            let incoming = at(0x25C);
            let surface = at(0x250);
            typed_call!(
                crate::pathing::FAMILY,
                0x004a_0bd0,
                crate::pathing::point::negated(
                    e,
                    crate::word_as(this.byte_add(MOVEMENT_DIRECTION)),
                    crate::word_as(incoming)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_0c10,
                crate::dispatch::math::normalize(e, crate::word_as(incoming))
            );
            copy_point(e, surface, normal.addr());
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_0c10,
                crate::dispatch::math::normalize(e, crate::word_as(surface))
            );
            let dot = typed_call!(
                leaf::FAMILY,
                0x004b_6190,
                leaf::point3_dot(e, surface, incoming)
            )
            .into_ret()
            .f64();
            let twice: f64 = e.global(0x0101_1590);
            let factor = rounded((x87_step(dot) * twice).value());
            let scaled = typed_call!(
                crate::pathing::FAMILY,
                0x004a_3760,
                crate::pathing::point::scaled(
                    e,
                    crate::word_as(at(0x2A8)),
                    crate::word_as(factor),
                    crate::word_as(surface)
                )
            )
            .addr();
            let reflected = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(scaled),
                    crate::word_as(at(0x2B4)),
                    crate::word_as(incoming)
                )
            )
            .addr();
            copy_point(e, direction, reflected);
        }
        _ => {
            copy_point(e, direction, normal.addr());
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_0c10,
                crate::dispatch::math::normalize(e, crate::word_as(direction))
            );
        }
    }
    let [lx, ly, lz] = point_words(e, location.addr());
    let [dx, dy, dz] = point_words(e, direction);
    let scale = to_float(f64::from(typed_call!(
        crate::forms::FAMILY,
        0x0050_8100,
        crate::forms::fields::read_f32_at_30(e, crate::word_as(data))
    )));
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::magic::FAMILY, 0x006890b0, crate::magic::effect_updates::create_particle(e, crate::word_as(cell), crate::word_as(scale), crate::word_as(model), crate::word_as(dx), crate::word_as(dy), crate::word_as(dz), crate::word_as(lx), crate::word_as(ly), crate::word_as(lz), crate::word_as(1.0f32), crate::word_as(7u32), crate::word_as(0u32)); registers cell, scale, model, dx, dy, dz, lx, ly, lz, 1.0f32, 7u32, 0u32);
}

// Typed from 009c2c80
pub fn fn_009c2c80(
    e: &mut Engine,
    reference: u32,
    collidable: u32,
    _unused_2: u32,
    base_object: u32,
) -> bool {
    let world_object = if collidable != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x004b_5950,
            crate::forms::operations::globalfunc_query_limit(e, crate::word_as(collidable))
        )
    } else {
        0
    };
    let entity = if world_object != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x004b_5a80,
            crate::forms::operations::globalfunc_query_3(e, crate::word_as(world_object))
        )
    } else {
        0
    };
    if entity != 0 {
        if typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(e, 0x0126_8444u32, crate::word_as(entity))
        ) {
            return false;
        }
        let kind = e.with_stack(4, |e, info| shape_type(e, entity, info.addr()));
        if kind != 0x1E {
            return false;
        }
        let mut root = if reference != 0 {
            e.vcall(reference, 0x1D0, &args![]).u32()
        } else {
            0
        };
        let player: u32 = e.global(PLAYER);
        if reference == player {
            root = typed_call!(
                super::FAMILY,
                0x0095_0bb0,
                super::actor_update::player_3d(e, crate::word_as(player), 0u8)
            );
        }
        let first = { let arg0 = root; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5260, crate::forms::impact_records::find_first_collision_object(e, crate::word_as(arg0)); registers arg0) }.u32();
        let collision = if first != 0 {
            typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_a820,
                crate::distant_terrain::runs::held_at_10(e, crate::word_as(first))
            )
        } else {
            0
        };
        if collision != 0 {
            let flagged = e.with_stack(4, |e, local| {
                let info = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b4f0,
                    crate::dispatch::scene::loaded_3d(
                        e,
                        crate::word_as(collision),
                        crate::word_as(local)
                    )
                )
                .addr();
                typed_call!(FAMILY, 0x009c_19e0, fn_009c19e0(e, Ptr::new(info)))
            });
            if !flagged && e.vcall(collision, 0x94, &args![]).u32() != 0 {
                return false;
            }
        }
    }
    if base_object != 0 && collidable != 0 {
        let shape = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b540,
            crate::dispatch::scene::handle_3d(e, crate::word_as(collidable))
        );
        let mut kind = e.with_stack(4, |e, local| {
            let wrapped = typed_call!(
                crate::dispatch::FAMILY,
                0x008c_71b0,
                crate::dispatch::refs::store_word(e, crate::word_as(local), crate::word_as(shape))
            )
            .addr();
            typed_call!(
                crate::havok::FAMILY,
                0x0043_b4d0,
                crate::havok::filter::layer_of(e, crate::word_as(wrapped))
            )
        });
        if kind != 0x1A {
            let shape = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b540,
                crate::dispatch::scene::handle_3d(e, crate::word_as(collidable))
            );
            kind = e.with_stack(4, |e, local| {
                let wrapped = typed_call!(
                    crate::dispatch::FAMILY,
                    0x008c_71b0,
                    crate::dispatch::refs::store_word(
                        e,
                        crate::word_as(local),
                        crate::word_as(shape)
                    )
                )
                .addr();
                typed_call!(
                    crate::havok::FAMILY,
                    0x0043_b4d0,
                    crate::havok::filter::layer_of(e, crate::word_as(wrapped))
                )
            });
            if kind != 0x1C {
                return true;
            }
        }
        let form_type = typed_call!(
            crate::forms::FAMILY,
            0x004f_d4f0,
            crate::forms::fields::read_u32_at_60_1(e, crate::word_as(base_object))
        );
        if form_type == 0x20000 {
            return true;
        }
        if form_type != 0x10000 {
            return false;
        }
        if typed_call!(
            super::FAMILY,
            0x009a_7f80,
            super::combat_utilities::los::is_projectile_lobbed(e, crate::word_as(base_object))
        ) {
            return false;
        }
        return !typed_call!(FAMILY, 0x009c_2e60, fn_009c2e60(e, Ptr::new(base_object)));
    }
    true
}

// Typed from 009c2e60
/// Whether the base object has flag 0x200 (`004fd420`).
pub fn fn_009c2e60(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        crate::forms::FAMILY,
        0x004f_d420,
        crate::forms::methods::has_flags(e, crate::word_as(this), 0x200u32)
    )
}

// Typed from 009c2e80
#[allow(clippy::too_many_arguments)]
pub fn fn_009c2e80(
    e: &mut Engine,
    this: Ptr<Projectile>,
    x: u32,
    y: u32,
    z: u32,
    dx: u32,
    dy: u32,
    dz: u32,
    world_object: u32,
) {
    if world_object == 0 {
        return;
    }
    let inner = typed_call!(
        crate::forms::FAMILY,
        0x004b_59f0,
        crate::forms::operations::globalfunc_query_in_order(e, crate::word_as(world_object))
    );
    let entity = typed_call!(
        crate::forms::FAMILY,
        0x004b_5a80,
        crate::forms::operations::globalfunc_query_3(e, crate::word_as(inner))
    );
    let object = if entity != 0 {
        e.vcall(entity, 0x98, &args![]).u32()
    } else {
        0
    };
    if object == 0
        || engine_core::abi::RetVal::into_ret(typed_call!(
            crate::forms::FAMILY,
            0x0051_7630,
            crate::forms::operations::query_object_proxy(e, crate::word_as(entity))
        ))
        .i32()
            >= 4
    {
        return;
    }
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let impulse = to_float(f64::from(typed_call!(
        crate::forms::FAMILY,
        0x0064_4930,
        crate::forms::fields::combatformulas_read_f32_at_94(e, crate::word_as(base))
    )));
    let impulse = to_float(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_b520,
            crate::env::impact::scale_impulse(e, x87_quiet(impulse), crate::word_as(entity), true)
        ))
        .f64(),
    );
    if impulse as f64 == 0.0 {
        return;
    }
    e.with_stack(0x40 + 2 * NI_POINT3_SIZE, |e, locals| {
        let push = locals.addr();
        let point = push + 0x10;
        let length = point + 0x10;
        let factor = length + 0x10;
        let direction = factor + 0x10;
        let location = direction + NI_POINT3_SIZE;
        for (address, words) in [(direction, [dx, dy, dz]), (location, [x, y, z])] {
            for (i, word) in (0u32..).zip(words.iter()) {
                e.mem.set_u32(address + 4 * i, *word);
            }
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, push));
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(push), crate::word_as(direction))
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(point), crate::word_as(location))
        );
        let squared = engine_core::typed_call!(
            crate::env::FAMILY,
            0x0063_0b40,
            crate::env::water::vector_length(e, push, length)
        );
        if f64::from(typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_86d0,
            crate::cell_refs::tes_p2::fn_004586d0(e, crate::word_as(squared))
        )) > 0.0
        {
            engine_core::typed_call!(
                crate::env::FAMILY,
                0x0062_aea0,
                crate::env::vector::normalize(e, crate::word_as(push))
            );
        }
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_bf20,
            crate::scripts::command_queries::axis_vector(
                e,
                crate::word_as(factor),
                crate::word_as(x87_quiet(impulse))
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x0062_7920,
            crate::havok::area_bound::scale_by(e, crate::word_as(push), crate::word_as(factor))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(object))
        );
        let target = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_e750,
            crate::dispatch::scene::character_proxy(e, crate::word_as(entity))
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0081_f1e0,
            crate::magic::projectiles::activate_and_slot(
                e,
                crate::word_as(target),
                crate::word_as(push),
                crate::word_as(point)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(object))
        );
    });
}

// Typed from 009c2ff0
pub fn fn_009c2ff0(e: &mut Engine, this: Ptr<Projectile>) {
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if !engine_core::abi::RetVal::into_ret(typed_call!(
        super::FAMILY,
        0x009b_af30,
        super::run_009baee0::flag_test(e, crate::word_as(base))
    ))
    .bool()
    {
        return;
    }
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let object = typed_call!(
        crate::pathing::FAMILY,
        0x006a_b360,
        crate::pathing::point::member_b4(e, crate::word_as(base))
    )
    .addr();
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(object))
    ) == 0
    {
        return;
    }
    let shooter = typed_call!(
        crate::setup::FAMILY,
        0x0087_4480,
        crate::setup::pass::word_fc(e, crate::word_as(this))
    );
    let actor = if shooter != 0 && is_actor(e, shooter) {
        shooter
    } else {
        0
    };
    if shooter == 0
        || e.vcall(shooter, 0x22C, &args![0u32]).bool()
        || e.vcall(shooter, 0x230, &args![]).bool()
    {
        return;
    }
    if actor != 0
        && typed_call!(
            super::FAMILY,
            0x008a_8870,
            super::actor_ammo::is_reload_action(e, crate::word_as(actor))
        )
    {
        return;
    }
    typed_call!(
        super::FAMILY,
        0x009b_b6d0,
        super::components::muzzleflash_invoke_process_lists_muzzle_flash(
            e,
            crate::word_as(shooter),
            crate::word_as(this)
        )
    );
}

// Typed from 009c30d0
pub fn projectile_combat_hit(e: &mut Engine, this: Ptr<Projectile>, target: u32, flag: u8) {
    let shooter = e.get(this, Projectile::pShooter);
    if shooter == 0 || !is_actor(e, shooter) {
        return;
    }
    let mut report = true;
    let shooter = e.get(this, Projectile::pShooter);
    if !e.vcall(shooter, 0x360, &args![]).bool()
        && test_flags(e, this, 0x80000)
        && !typed_call!(
            super::FAMILY,
            0x008b_c700,
            super::actor_p6b::in_combat_with_actor(
                e,
                crate::word_as(shooter),
                crate::word_as(target)
            )
        )
    {
        report = false;
    }
    if report {
        typed_call!(
            super::FAMILY,
            0x0089_9cb0,
            super::actor_p3::actor_combat_hit(
                e,
                crate::word_as(shooter),
                crate::word_as(target),
                crate::word_as(flag as u32),
                crate::word_as(this),
                0u8
            )
        );
    }
}

/// The low word of a truncated double, as the exe compares it.
#[allow(clippy::cast_possible_truncation)]
fn low_word(value: i64) -> u32 {
    value as u32
}

// Typed from 009c3190
pub fn projectile_check_explosion(e: &mut Engine, this: Ptr<Projectile>, delta: f32) {
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x004f_d360,
        crate::dispatch::forward::forward_4(e, crate::word_as(base))
    ) {
        return;
    }
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(base))
    ) == 0
        || test_flags(e, this, 0x200)
    {
        return;
    }
    let mut explode = false;
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if typed_call!(
        super::FAMILY,
        0x0097_5300,
        super::process_lists::fn_00975300(e, crate::word_as(base))
    ) {
        let unlimited: f64 = e.global(0x0102_31b0);
        let mut waiting = false;
        if e.get(this, Projectile::fExplosionTimer) as f64 == unlimited {
            let base = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            );
            if f64::from(typed_call!(
                crate::game_update::FAMILY,
                0x0045_cd80,
                crate::game_update::tes_settings::world_space_water_height(e, crate::word_as(base))
            )) != 0.0
                && !typed_call!(FAMILY, 0x009c_39e0, fn_009c39e0(e, this))
            {
                waiting = true;
            }
        }
        if waiting {
            typed_call!(
                FAMILY,
                0x009c_4f90,
                projectile_stop_countdown_sound(e, this)
            );
        } else {
            let timer = e.get(this, Projectile::fExplosionTimer);
            let timer = to_float(timer as f64 - delta as f64);
            e.set(this, Projectile::fExplosionTimer, timer);
            if e.get(this, Projectile::fExplosionTimer) as f64 <= 0.0 {
                explode = true;
            } else {
                let blink = e.get(this, Projectile::fBlinkTimer);
                let blink = to_float(blink as f64 - delta as f64);
                e.set(this, Projectile::fBlinkTimer, blink);
                if e.get(this, Projectile::fBlinkTimer) as f64 <= 0.0 {
                    blink_countdown(e, this);
                }
            }
        }
    } else if test_flags(e, this, 0x100000) {
        explode = true;
    } else {
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        if !typed_call!(
            crate::dispatch::FAMILY,
            0x005d_e080,
            crate::dispatch::forward::tesscriptfunctions_forward_form_flag_test(
                e,
                crate::word_as(base)
            )
        ) && !typed_call!(
            leaf::FAMILY,
            0x0082_56d0,
            leaf::both_words_zero(e, this.byte_add(IMPACT_LIST))
        ) {
            explode = true;
        }
    }
    if explode {
        explode_projectile(e, this);
    }
}

/// The blink step of `Projectile::CheckExplosion`.
fn blink_countdown(e: &mut Engine, this: Ptr<Projectile>) {
    let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
    let light = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(root),
            engine_core::Ptr::new(0x0103_0e48)
        )
    )
    .addr();
    if light != 0 {
        let lit = u8::from(typed_call!(
            crate::forms::FAMILY,
            0x0045_6610,
            crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(light))
        ));
        let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_26e0,
            crate::refr_3d::queries::tes_object_refr_set_light(
                e,
                crate::word_as(this),
                crate::word_as(root),
                crate::word_as(lit as u32)
            )
        );
    }
    let threshold = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, 0x011c_e9e4u32)
    );
    let timer = e.get(this, Projectile::fExplosionTimer) as f64;
    if (e.mem.f32(threshold) as f64) < timer {
        let value = setting_float(e, 0x011c_ee78);
        e.set(this, Projectile::fBlinkTimer, value);
    } else {
        let fastest = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, 0x011c_e2ccu32)
        );
        let threshold = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, 0x011c_e9e4u32)
        );
        let ratio = (x87_step(e.get(this, Projectile::fExplosionTimer) as f64)
            / e.mem.f32(threshold) as f64)
            .value();
        let slowest = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, 0x011c_ee78u32)
        );
        let fastest_again = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, 0x011c_e2ccu32)
        );
        let value = ((x87_step(e.mem.f32(slowest) as f64) - e.mem.f32(fastest_again) as f64)
            * ratio
            + e.mem.f32(fastest) as f64)
            .value();
        e.set(this, Projectile::fBlinkTimer, to_float(value));
    }
    typed_call!(
        FAMILY,
        0x009c_4ec0,
        projectile_start_countdown_sound(e, this)
    );
}

/// The explosion of `Projectile::CheckExplosion`.
fn explode_projectile(e: &mut Engine, this: Ptr<Projectile>) {
    e.with_stack(NI_POINT3_SIZE + 3 * 0x24, |e, locals| {
        let position = locals.addr();
        let rotation = position + NI_POINT3_SIZE;
        let heading = rotation + 0x24;
        let normal_rotation = heading + 0x24;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
        let placed_at_impact = {
            let count = typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(e, engine_core::Ptr::new(0x011d_0fe4))
            );
            let use_impact = e.mem.i32(count) > 0 || test_flags(e, this, 0x2000);
            use_impact
                && !typed_call!(
                    leaf::FAMILY,
                    0x0082_56d0,
                    leaf::both_words_zero(e, this.byte_add(IMPACT_LIST))
                )
        };
        if placed_at_impact {
            let item = typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, this.byte_add(IMPACT_LIST))
            );
            let impact = e.mem.u32(item);
            let angle = to_float(typed_call!(crate::cell_refs::FAMILY, 0x004a_4240, crate::cell_refs::operations::query_elapsed_time_owner(e); registers ).f64());
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, heading));
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_0c90, crate::cell_refs::bgsdecalmanager::fn_004a0c90(e, crate::word_as(heading), crate::word_as(x87_quiet(angle))));
            let [nx, ny, nz] = point_words(e, impact + 0x10);
            let matrix = engine_core::typed_call!(crate::geometry::FAMILY, 0x00c4_b8a0, crate::geometry::utilities::rotation_transposed(e, crate::word_as(normal_rotation), crate::word_as(nx), crate::word_as(ny), crate::word_as(nz))).addr();
            for offset in (0..0x24).step_by(4) {
                let word = e.mem.u32(matrix + offset);
                e.mem.set_u32(rotation + offset, word);
            }
            copy_point(e, position, impact + 4);
        } else {
            let current = e.vcall(this.addr(), 0x1F4, &args![]).u32();
            copy_point(e, position, current);
            let source = if e.vcall(this.addr(), 0x1D0, &args![]).u32() != 0 {
                let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
                typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1130,
                    crate::forms::unplaced_members::member_68(e, crate::word_as(root))
                )
            } else {
                0x011a_9448
            };
            for offset in (0..0x24).step_by(4) {
                let word = e.mem.u32(source + offset);
                e.mem.set_u32(rotation + offset, word);
            }
            let root = e.vcall(this.addr(), 0x1D0, &args![]).u32();
            typed_call!(
                super::FAMILY,
                0x009c_6380,
                super::run_009c6380::find_first_blast_node(
                    e,
                    crate::word_as(this),
                    crate::word_as(root),
                    crate::word_as(position)
                )
            );
        }
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        );
        let owner = if test_flags(e, this, 0x400) {
            0
        } else {
            // 009c35f7: JIP's G27 (a fix) puts `mov eax, ecx` in place of the shooter call:
            // the explosion's source is the projectile itself. One load while JIP is not
            // installed.
            let source = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
                e.site(0x009c_35f7, &[this.addr()])
            } else {
                None
            };
            match source {
                Some(source) => source,
                None => typed_call!(
                    crate::setup::FAMILY,
                    0x0087_4480,
                    crate::setup::pass::word_fc(e, crate::word_as(this))
                ),
            }
        };
        let base = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        let form = typed_call!(
            crate::forms::FAMILY,
            0x004f_d3c0,
            crate::forms::fields::read_u32_at_84(e, crate::word_as(base))
        );
        let mut words = vec![form, owner, 0, cell];
        words.extend_from_slice(&point_words(e, position));
        for offset in (0..0x24).step_by(4) {
            words.push(e.mem.u32(rotation + offset));
        }
        let explosion = engine_core::typed_call!(crate::ai::FAMILY, 0x009a_c9c0, crate::ai::explosion::fn_009ac9c0(e, crate::word_as(words[0]), crate::word_as(words[1]), crate::word_as(words[2]), crate::word_as(words[3]), crate::word_as(words[4]), crate::word_as(words[5]), crate::word_as(words[6]), crate::word_as(words[7]), crate::word_as(words[8]), crate::word_as(words[9]), crate::word_as(words[10]), crate::word_as(words[11]), crate::word_as(words[12]), crate::word_as(words[13]), crate::word_as(words[14]), crate::word_as(words[15]))).addr();
        if explosion != 0
            && !typed_call!(
                leaf::FAMILY,
                0x0082_56d0,
                leaf::both_words_zero(e, this.byte_add(IMPACT_LIST))
            )
        {
            let base = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            );
            if typed_call!(
                crate::forms::FAMILY,
                0x004f_d4f0,
                crate::forms::fields::read_u32_at_60_1(e, crate::word_as(base))
            ) == 0x10000
            {
                let item = typed_call!(
                    leaf::FAMILY,
                    0x0068_15c0,
                    leaf::same_word(e, this.byte_add(IMPACT_LIST))
                );
                let impact = e.mem.u32(item);
                let [nx, ny, nz] = point_words(e, impact + 0x10);
                typed_call!(
                    super::FAMILY,
                    0x0089_d640,
                    super::actor_p3::fn_0089d640(
                        e,
                        crate::word_as(explosion),
                        crate::word_as(nx),
                        crate::word_as(ny),
                        crate::word_as(nz)
                    )
                );
            }
        }
        if explosion != 0
            && typed_call!(
                crate::scene::FAMILY,
                0x0047_6c90,
                crate::scene::frame::word_at_f8(e, crate::word_as(this))
            ) != 0
        {
            let weapon = typed_call!(
                crate::scene::FAMILY,
                0x0047_6c90,
                crate::scene::frame::word_at_f8(e, crate::word_as(this))
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0047_6c70,
                crate::forms::fields::bgsdestructibleobjectform_write_u32_at_e0(
                    e,
                    crate::word_as(explosion),
                    crate::word_as(weapon)
                )
            );
        }
    });
    if test_flags(e, this, 0x8000) {
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS)) == 4 {
            e.vcall(this.addr(), 0x314, &args![]);
        }
        typed_call!(FAMILY, 0x009b_c8f0, fn_009bc8f0(e, this));
    }
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let form = typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(base))
    );
    if !(f64::from(typed_call!(
        crate::pathing::FAMILY,
        0x006a_78f0,
        crate::pathing::navmesh_search::center_radius(e, crate::word_as(form))
    )) > 0.0)
        || !test_flags(e, this, 0x400)
    {
        return;
    }
    if typed_call!(
        super::FAMILY,
        0x009b_4440,
        super::run_009b36f0::attached_reference(e, crate::word_as(this))
    ) == 0
    {
        return;
    }
    let target = typed_call!(
        super::FAMILY,
        0x009b_4440,
        super::run_009b36f0::attached_reference(e, crate::word_as(this))
    );
    if !is_actor(e, target) {
        return;
    }
    let victim = typed_call!(
        super::FAMILY,
        0x009b_4440,
        super::run_009b36f0::attached_reference(e, crate::word_as(this))
    );
    let mut killer = 0u32;
    if typed_call!(
        crate::setup::FAMILY,
        0x0087_4480,
        crate::setup::pass::word_fc(e, crate::word_as(this))
    ) != 0
    {
        let shooter = typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        );
        if is_actor(e, shooter) {
            killer = typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(this))
            );
        }
    }
    if e.vcall(killer, 0x360, &args![]).bool() {
        typed_call!(
            crate::forms::FAMILY,
            0x004d_5c60,
            crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(0xEu32))
        );
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, victim)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, victim));
            let distance = float_global(e, INITIAL_SOUND_DISTANCE);
            let player: u32 = e.global(PLAYER);
            e.vcall(process, 0x72C, &args![player, distance]);
        }
    }
    typed_call!(
        super::FAMILY,
        0x0089_d900,
        super::actor_p3::actor_kill(e, crate::word_as(victim), crate::word_as(killer), 0.0f32)
    );
    let player: u32 = e.global(PLAYER);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let form = typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(base))
    );
    let level = typed_call!(
        crate::forms::FAMILY,
        0x004f_b810,
        crate::forms::bgs_explosion::get_sound_level_value(e, crate::word_as(form))
    );
    let position = e.vcall(victim, 0x1F4, &args![]).u32();
    let [x, y, z] = point_words(e, position);
    let player: u32 = e.global(PLAYER);
    e.vcall(process, 0xFC, &args![player, x, y, z, level, 2u32, victim]);
}

// Typed from 009c3930
pub fn projectile_get_mine_reacts_to_target(
    e: &mut Engine,
    this: Ptr<Projectile>,
    target: u32,
    owner_actor: u32,
    faction: u32,
) -> bool {
    let count = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, engine_core::Ptr::new(0x011c_ee48))
    );
    let friendly_fire = e.mem.i32(count) > 0;
    if !friendly_fire
        && target
            == typed_call!(
                crate::setup::FAMILY,
                0x0087_4480,
                crate::setup::pass::word_fc(e, crate::word_as(this))
            )
    {
        return false;
    }
    if e.vcall(target, 0x22C, &args![0u32]).bool() {
        return false;
    }
    if faction != 0
        && typed_call!(
            super::FAMILY,
            0x008b_8290,
            super::actor_factions::faction_rank(
                e,
                crate::word_as(target),
                crate::word_as(faction),
                1u32
            )
        ) != -1
    {
        return false;
    }
    let reaction = if owner_actor != 0 {
        e.with_stack(4, |e, flag| {
            engine_core::abi::RetVal::into_ret(typed_call!(
                super::FAMILY,
                0x008b_87a0,
                super::actor_factions::faction_fight_reaction(
                    e,
                    crate::word_as(owner_actor),
                    crate::word_as(target),
                    crate::word_as(flag)
                )
            ))
            .u32()
        })
    } else {
        0
    };
    reaction == 0 || reaction == 1
}

/// The squared distance between the projectile and `other` (`00439ef0` of
/// their positions, `004a7290`), rounded to `float`.
fn squared_distance_to(e: &mut Engine, this: Ptr<Projectile>, other: u32) -> f32 {
    e.with_stack(NI_POINT3_SIZE, |e, difference| {
        let own = e.vcall(this.addr(), 0x1F4, &args![]).u32();
        let theirs = e.vcall(other, 0x1F4, &args![]).u32();
        let offset = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(theirs),
                crate::word_as(difference),
                crate::word_as(own)
            )
        )
        .addr();
        to_float(f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x004a_7290,
            crate::pathing::point::length_squared(e, crate::word_as(offset))
        )))
    })
}

// Typed from 009c39e0
pub fn fn_009c39e0(e: &mut Engine, this: Ptr<Projectile>) -> bool {
    let base = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let mut radius = to_float(f64::from(typed_call!(
        crate::game_update::FAMILY,
        0x0045_cd80,
        crate::game_update::tes_settings::world_space_water_height(e, crate::word_as(base))
    )));
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    ) != 0
    {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        );
        if !typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        ) {
            let scale = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, 0x011c_f7e0u32)
            );
            radius = to_float(radius as f64 * e.mem.f32(scale) as f64);
        }
    }
    let radius_squared = to_float(radius as f64 * radius as f64);
    let mut candidate = 0u32;
    let mut triggered = false;
    // G127's roll triggered the mine (JIP jumps past the flag test).
    let mut rolled = false;
    let mut owner_actor = 0u32;
    let mut faction = 0u32;
    let shooter = e.get(this, Projectile::pShooter);
    if shooter != 0 && is_actor(e, shooter) {
        owner_actor = e.get(this, Projectile::pShooter);
    } else {
        let owner = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(this))
        );
        if owner != 0
            && u32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(owner))
            )) == 8
        {
            faction = owner;
        }
    }
    let mut index = 0u32;
    loop {
        let list = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, PROCESS_LISTS)
        );
        if index
            >= typed_call!(
                crate::process::FAMILY,
                0x005b_e5c0,
                crate::process::array::level_tail(e, crate::word_as(list), 0u32)
            )
        {
            break;
        }
        let list = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, PROCESS_LISTS)
        );
        candidate = typed_call!(
            crate::dispatch::FAMILY,
            0x0096_8670,
            crate::dispatch::refs::array_item(e, crate::word_as(list), crate::word_as(index))
        );
        index += 1;
        let actor = if candidate != 0 && is_actor(e, candidate) {
            candidate
        } else {
            0
        };
        if actor == 0
            || typed_call!(
                super::FAMILY,
                0x0087_f390,
                super::actor_core_values::base_flag_20(e, crate::word_as(actor))
            )
            || e.vcall(actor, 0x1A0, &args![0u32]).bool()
            || (typed_call!(
                super::FAMILY,
                0x008a_ce90,
                super::actor_life_state::is_ghost(e, crate::word_as(actor))
            ) != 0)
        {
            continue;
        }
        let distance = squared_distance_to(e, this, candidate);
        if (radius_squared as f64) > distance as f64
            && typed_call!(
                FAMILY,
                0x009c_3930,
                projectile_get_mine_reacts_to_target(e, this, actor, owner_actor, faction)
            )
        {
            // 009c3bd6: JIP's G127 (a fix) rolls the actor's explode chance (entry point 4);
            // the seam answers 1 to explode (straight on at 009c3cfa, past the flag test) or 0
            // for the next actor (words: the mine, the actor). One load while JIP is not
            // installed.
            let jip = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
                e.site(0x009c_3bd6, &[this.addr(), actor])
            } else {
                None
            };
            match jip {
                Some(explode) if explode & 0xff == 0 => continue,
                Some(_) => {
                    rolled = true;
                    triggered = true;
                }
                None => triggered = true,
            }
            break;
        }
    }
    if !rolled && !test_flags(e, this, 0x4000) && !triggered {
        candidate = e.global(PLAYER);
        let distance = squared_distance_to(e, this, candidate);
        let player: u32 = e.global(PLAYER);
        if (radius_squared as f64) > distance as f64
            && typed_call!(
                FAMILY,
                0x009c_3930,
                projectile_get_mine_reacts_to_target(e, this, player, owner_actor, faction)
            )
        {
            let chance = float_global(e, 0x0101_6410);
            let chance = e.with_stack(4, |e, value| {
                e.mem.set_f32(value.addr(), chance);
                let base = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_81e0,
                    crate::extra_data::access::save_form(e, crate::word_as(this))
                );
                let player: u32 = e.global(PLAYER);
                e.call(0x005e_58f0, &args![4u32, player, base, value]);
                e.mem.f32(value.addr())
            });
            let roll = typed_call!(
                crate::forms::FAMILY,
                0x0048_7f50,
                crate::forms::leveled_list::random_number(e)
            ) % 100;
            if roll < low_word(fistp_chop64(chance as f64)) {
                triggered = true;
            } else {
                set_flags(e, this, 0x4000, true);
            }
        }
    }
    if triggered && candidate != 0 {
        let player: u32 = e.global(PLAYER);
        if e.vcall(candidate, 0x218, &args![]).bool() || candidate == player {
            let offset = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, 0x011c_f7acu32)
            );
            let base = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_81e0,
                crate::extra_data::access::save_form(e, crate::word_as(this))
            );
            let per_point = f64::from(typed_call!(
                crate::forms::FAMILY,
                0x0064_4790,
                crate::forms::fields::combatformulas_read_f32_at_80(e, crate::word_as(base))
            ));
            let skill = typed_call!(
                crate::forms::FAMILY,
                0x0066_ef20,
                crate::forms::actorvalue::actor_value_owner_get_clamped_actor_value(
                    e,
                    crate::word_as(candidate + 0xA4),
                    0x23u32
                )
            );
            let divisor: f64 = e.global(0x0101_7a40);
            let timer =
                ((x87_step(skill as f64) * per_point) / divisor + e.mem.f32(offset) as f64).value();
            e.set(this, Projectile::fExplosionTimer, to_float(timer));
        } else {
            let timer = setting_float(e, 0x011c_f7ac);
            e.set(this, Projectile::fExplosionTimer, timer);
        }
    }
    triggered
}
