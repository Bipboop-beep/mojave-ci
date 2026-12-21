use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TESUseWeaponPackageData` (Xbox PDB), 0x24 bytes (the same on PC).
    pub struct TESUseWeaponPackageData: 0x24 {
        /// `pAttackTarget` (Xbox PDB): `PackageTarget*`.
        0x04 pAttackTarget: u32,
        /// `pTargetLocation` (Xbox PDB): `PackageLocation*`.
        0x08 pTargetLocation: u32,
        /// `bAlwaysHit` (Xbox PDB).
        0x0C bAlwaysHit: u8,
        /// `bDoNoDamage` (Xbox PDB).
        0x0D bDoNoDamage: u8,
        /// `bCrouch` (Xbox PDB).
        0x0E bCrouch: u8,
        /// `bHoldFire` (Xbox PDB).
        0x0F bHoldFire: u8,
        /// `bVolleyFire` (Xbox PDB).
        0x10 bVolleyFire: u8,
        /// `bRepeatFire` (Xbox PDB).
        0x11 bRepeatFire: u8,
        /// `sBurstCount` (Xbox PDB).
        0x12 sBurstCount: u16,
        /// `sVolleyShotsMin` (Xbox PDB).
        0x14 sVolleyShotsMin: u16,
        /// `sVolleyShotsMax` (Xbox PDB).
        0x16 sVolleyShotsMax: u16,
        /// `fVolleyWaitMin` (Xbox PDB), as stored bits.
        0x18 fVolleyWaitMin: u32,
        /// `fVolleyWaitMax` (Xbox PDB), as stored bits.
        0x1C fVolleyWaitMax: u32,
        /// `pWeapon` (Xbox PDB): `TESObjectWEAP*` (a form id until
        /// `InitItem`).
        0x20 pWeapon: u32,
    }
}

/// `TESUseWeaponPackageData`'s vtable (RTTI locator `01113fc8`).
const USE_WEAPON_DATA_VTABLE: u32 = 0x0106_8a64;
/// The `TESPackageData` base constructor (`0067ad20`) and destructor
/// (`0067ad70`), plain `RET`.
const PACKAGE_DATA_CONSTRUCT: u32 = 0x0067_ad20;
/// The `MemoryManager` allocation (`00401000`) and free (`00401030`)
/// wrappers, cdecl.
const ALLOCATE: u32 = 0x0040_1000;
/// `__RTDynamicCast` (`00ec43fb`, cdecl, five words).
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// Looks up a form by id (`004839c0`, cdecl, one word).
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// RTTI type descriptors `.?AVTESForm@@` and `.?AVTESObjectWEAP@@`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_WEAP: u32 = 0x0118_3998;

// Typed from 0067cb70
/// A `TESUseWeaponPackageData` constructor from the record's data
/// (`PACK_USE_WEAPON_DATA_PKW3`, Xbox PDB, 0x18 bytes, passed by value as
/// six words; `RET 0x18`): the `TESPackageData` base (`0067ad20`), the
/// vtable, no target or location, then the flag bytes, the three counts,
/// the two waits (`FLD`/`FSTP`) and the weapon word copied as they are.
/// Returns `this`.
pub fn fn_0067cb70(
    e: &mut Engine,
    this: Ptr<TESUseWeaponPackageData>,
    flags_low: u32,
    flags_high_and_burst: u32,
    volley_shots: u32,
    wait_min: u32,
    wait_max: u32,
    weapon: u32,
) -> Ptr<TESUseWeaponPackageData> {
    typed_call!(
        crate::forms::FAMILY,
        0x0067_ad20,
        crate::forms::package_data::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), USE_WEAPON_DATA_VTABLE);
    e.set(this, TESUseWeaponPackageData::pAttackTarget, 0);
    e.set(this, TESUseWeaponPackageData::pTargetLocation, 0);
    e.set(this, TESUseWeaponPackageData::pWeapon, weapon);
    let [always_hit, no_damage, crouch, hold_fire] = flags_low.to_le_bytes();
    e.set(this, TESUseWeaponPackageData::bAlwaysHit, always_hit);
    e.set(this, TESUseWeaponPackageData::bDoNoDamage, no_damage);
    e.set(this, TESUseWeaponPackageData::bCrouch, crouch);
    e.set(this, TESUseWeaponPackageData::bHoldFire, hold_fire);
    let [volley_fire, repeat_fire, _, _] = flags_high_and_burst.to_le_bytes();
    e.set(this, TESUseWeaponPackageData::bVolleyFire, volley_fire);
    e.set(this, TESUseWeaponPackageData::bRepeatFire, repeat_fire);
    let burst = (flags_high_and_burst >> 16) as u16;
    e.set(this, TESUseWeaponPackageData::sBurstCount, burst);
    e.set(
        this,
        TESUseWeaponPackageData::sVolleyShotsMin,
        volley_shots as u16,
    );
    e.set(
        this,
        TESUseWeaponPackageData::sVolleyShotsMax,
        (volley_shots >> 16) as u16,
    );
    e.set(
        this,
        TESUseWeaponPackageData::fVolleyWaitMin,
        x87_quiet_bits(wait_min),
    );
    e.set(
        this,
        TESUseWeaponPackageData::fVolleyWaitMax,
        x87_quiet_bits(wait_max),
    );
    this
}

/// The RTTI type descriptors of `TESPackageData` and
/// `TESUseWeaponPackageData` (read from the exe).
const TYPE_TES_PACKAGE_DATA: u32 = 0x0119_bdec;
const TYPE_TES_USE_WEAPON_PACKAGE_DATA: u32 = 0x0119_bf00;
/// `PackageTarget::PackageTarget` (engine map, `0067ff70`), `::Copy`
/// (`006801a0`, `RET 4`), `::Compare` (`00680220`, `RET 4`), `::Save`
/// (`006802f0`, `RET 4`: the chunk type), `::SaveGame` (`00680720`),
/// `::LoadGame` (`006807b0`) and `::InitLoadGame` (`00680830`, each `RET
/// 4`: the buffer), all `thiscall`; `007b3fa0` (`thiscall`, `RET 4`) deletes
/// a target when given 1.
const TARGET_CONSTRUCT: u32 = 0x0067_ff70;
const TARGET_COPY: u32 = 0x0068_01a0;
const TARGET_SAVE: u32 = 0x0068_02f0;
const TARGET_LOAD_GAME: u32 = 0x0068_07b0;
const TARGET_DELETE: u32 = 0x007b_3fa0;
/// `PackageLocation::PackageLocation` (engine map, `0067f030`), `::Copy`
/// (`0067f4d0`, `RET 8`: the other, a word), `::Compare` (`0067f600`),
/// `::Save` (`0067f6c0`), `::SaveGame` (`0067fb60`), `::LoadGame`
/// (`0067fbe0`) and `::InitLoadGame` (`0067fc50`, each `RET 4`), all
/// `thiscall`; `00670b30` (`RET 4`) deletes a location when given 1.
const LOCATION_CONSTRUCT: u32 = 0x0067_f030;
const LOCATION_COPY: u32 = 0x0067_f4d0;
const LOCATION_SAVE: u32 = 0x0067_f6c0;
const LOCATION_LOAD_GAME: u32 = 0x0067_fbe0;
const LOCATION_DELETE: u32 = 0x0067_0b30;
/// `00403d30` (`cdecl`: destination, value, count): fills bytes.
const FILL_BYTES: u32 = 0x0040_3d30;
/// `00401500` (no parameters): whether saved data is byte-swapped (`AL`).
const NEEDS_SWAP: u32 = 0x0040_1500;
/// `0067ca10` (`thiscall`, no stack word): byte-swaps the `PKW3` record.
const RECORD_SWAP: u32 = 0x0067_ca10;
/// `TESForm::__AddChunkData` (engine map, `00485990`, `cdecl`: type, data,
/// size).
const ADD_CHUNK_DATA: u32 = 0x0048_5990;
const LOAD_READ: u32 = 0x0086_4980;
const LOAD_FORM_ID: u32 = 0x0086_48a0;

/// `dynamic_cast` of `other` to `TESUseWeaponPackageData`.
fn cast_use_weapon(e: &mut Engine, other: Ptr) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_PACKAGE_DATA),
            crate::word_as(TYPE_TES_USE_WEAPON_PACKAGE_DATA),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32()
}

/// A new object of `size` bytes from `00401000` constructed by
/// `construct`; 0 when the allocation fails.
fn new_object(e: &mut Engine, size: u32, construct: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .into_ret()
    .u32();
    if block != 0 {
        e.call(construct, &args![block]).u32()
    } else {
        0
    }
}

/// The flag bytes (+0xc to +0x11) and 16-bit counts (+0x12 to +0x16).
const FLAG_BYTES: [u32; 6] = [0xc, 0xd, 0xe, 0xf, 0x10, 0x11];
const COUNTS: [u32; 3] = [0x12, 0x14, 0x16];

// Typed from 0067cc20
/// `TESUseWeaponPackageData`'s constructor from values (`thiscall`, `RET
/// 0x14`; the engine map gives it no name): the `TESPackageData` base
/// (`0067ad20`), the vtable `01068a64`, no target, location or weapon; the
/// four bytes of `flags` into +0xc to +0xf; the low byte of `fire` into
/// `bVolleyFire` and its high 16 bits into `sBurstCount`, `bRepeatFire`
/// being whether those are 0; the two halves of `shots` into
/// `sVolleyShotsMin` and `sVolleyShotsMax`; the two waits (`float`s,
/// loaded and stored through the x87). Returns `this`.
pub fn fn_0067cc20(
    e: &mut Engine,
    this: Ptr<TESUseWeaponPackageData>,
    flags: u32,
    fire: u32,
    shots: u32,
    wait_min: u32,
    wait_max: u32,
) -> Ptr<TESUseWeaponPackageData> {
    typed_call!(
        crate::forms::FAMILY,
        0x0067_ad20,
        crate::forms::package_data::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), USE_WEAPON_DATA_VTABLE);
    e.set(this, TESUseWeaponPackageData::pAttackTarget, 0);
    e.set(this, TESUseWeaponPackageData::pTargetLocation, 0);
    e.set(this, TESUseWeaponPackageData::pWeapon, 0);
    for (i, offset) in FLAG_BYTES[..4].iter().enumerate() {
        e.mem.set_u8(this.addr() + offset, (flags >> (8 * i)) as u8);
    }
    e.set(this, TESUseWeaponPackageData::bVolleyFire, fire as u8);
    let burst = (fire >> 16) as u16;
    e.set(
        this,
        TESUseWeaponPackageData::bRepeatFire,
        u8::from(burst == 0),
    );
    e.set(this, TESUseWeaponPackageData::sBurstCount, burst);
    e.set(this, TESUseWeaponPackageData::sVolleyShotsMin, shots as u16);
    e.set(
        this,
        TESUseWeaponPackageData::sVolleyShotsMax,
        (shots >> 16) as u16,
    );
    e.set(
        this,
        TESUseWeaponPackageData::fVolleyWaitMin,
        x87_quiet_bits(wait_min),
    );
    e.set(
        this,
        TESUseWeaponPackageData::fVolleyWaitMax,
        x87_quiet_bits(wait_max),
    );
    this
}

// Typed from 0067cd90
/// `TESUseWeaponPackageData::Copy` (Xbox PDB name in the engine map;
/// `thiscall`, `RET 4`): nothing unless `other` is a
/// `TESUseWeaponPackageData`. The target is deleted (`007b3fa0` with 1) and
/// cleared, and, when the other has one, a new 0x10-byte target
/// (`0067ff70`) takes a copy of it (`006801a0`); the weapon is copied; the
/// location likewise (`00670b30`; a new 0xc-byte one, `0067f030`,
/// `0067f4d0` with 0); then the flags, counts and waits (the waits through
/// the x87).
pub fn tes_use_weapon_package_data_copy(
    e: &mut Engine,
    this: Ptr<TESUseWeaponPackageData>,
    other: Ptr,
) {
    let cast = cast_use_weapon(e, other);
    if cast == 0 {
        return;
    }
    let other = Ptr::<TESUseWeaponPackageData>::new(cast);
    let target = e.get(this, TESUseWeaponPackageData::pAttackTarget);
    if target != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x007b_3fa0,
            crate::interface::methods::racesexmenu_destruct_2(
                e,
                crate::word_as(target),
                crate::word_as(1u32)
            )
        );
    }
    e.set(this, TESUseWeaponPackageData::pAttackTarget, 0);
    if e.get(other, TESUseWeaponPackageData::pAttackTarget) != 0 {
        let target = new_object(e, 0x10, TARGET_CONSTRUCT);
        e.set(this, TESUseWeaponPackageData::pAttackTarget, target);
        let theirs = e.get(other, TESUseWeaponPackageData::pAttackTarget);
        let mine = e.get(this, TESUseWeaponPackageData::pAttackTarget);
        typed_call!(
            crate::forms::FAMILY,
            0x0068_01a0,
            crate::forms::package_target::copy(e, crate::word_as(mine), crate::word_as(theirs))
        );
    }
    let weapon = e.get(other, TESUseWeaponPackageData::pWeapon);
    e.set(this, TESUseWeaponPackageData::pWeapon, weapon);
    let location = e.get(this, TESUseWeaponPackageData::pTargetLocation);
    if location != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0067_0b30,
            crate::forms::destroy::package_location_destructor(
                e,
                crate::word_as(location),
                crate::word_as(1u32)
            )
        );
    }
    e.set(this, TESUseWeaponPackageData::pTargetLocation, 0);
    if e.get(other, TESUseWeaponPackageData::pTargetLocation) != 0 {
        let location = new_object(e, 0xc, LOCATION_CONSTRUCT);
        e.set(this, TESUseWeaponPackageData::pTargetLocation, location);
        let theirs = e.get(other, TESUseWeaponPackageData::pTargetLocation);
        let mine = e.get(this, TESUseWeaponPackageData::pTargetLocation);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f4d0,
            crate::forms::package_location::copy_location(
                e,
                crate::word_as(mine),
                crate::word_as(theirs),
                crate::word_as(0u32)
            )
        );
    }
    for offset in FLAG_BYTES {
        let value = e.mem.u8(cast + offset);
        e.mem.set_u8(this.addr() + offset, value);
    }
    for offset in COUNTS {
        let value = e.mem.u16(cast + offset);
        e.mem.set_u16(this.addr() + offset, value);
    }
    for offset in [0x18u32, 0x1c] {
        let value = x87_quiet_bits(e.mem.u32(cast + offset));
        e.mem.set_u32(this.addr() + offset, value);
    }
}

// Typed from 0067d350
/// `TESUseWeaponPackageData::Save` (Xbox PDB name in the engine map; no
/// stack word): a 0x18-byte `PKW3` record (`00485990`; a stack block
/// cleared by `00403d30`) of the six flag bytes, the three counts, the two
/// waits (through the x87) and the weapon's id (`0084e3a0`, 0 without
/// one), byte-swapped before and after (`0067ca10`) when `00401500` says
/// so; then the target as `PTD2` (`006802f0`) and the location as `PLD2`
/// (`0067f6c0`) when there are.
pub fn tes_use_weapon_package_data_save(e: &mut Engine, this: Ptr<TESUseWeaponPackageData>) {
    e.with_stack(0x18, |e, record| {
        let record = record.addr();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(record),
                crate::word_as(0u32),
                crate::word_as(0x18u32)
            )
        );
        for (i, offset) in FLAG_BYTES.iter().enumerate() {
            let value = e.mem.u8(this.addr() + offset);
            e.mem.set_u8(record + i as u32, value);
        }
        for (i, offset) in COUNTS.iter().enumerate() {
            let value = e.mem.u16(this.addr() + offset);
            e.mem.set_u16(record + 6 + 2 * i as u32, value);
        }
        let wait_min = x87_quiet_bits(e.get(this, TESUseWeaponPackageData::fVolleyWaitMin));
        e.mem.set_u32(record + 0xc, wait_min);
        let wait_max = x87_quiet_bits(e.get(this, TESUseWeaponPackageData::fVolleyWaitMax));
        e.mem.set_u32(record + 0x10, wait_max);
        let weapon = e.get(this, TESUseWeaponPackageData::pWeapon);
        let id = if weapon != 0 {
            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, weapon))
        } else {
            0
        };
        e.mem.set_u32(record + 0x14, id);
        if typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0067_ca10,
                crate::forms::package_data::use_weapon_swap_endian(e, crate::word_as(record))
            );
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(0x3357_4b50u32),
                crate::word_as(record),
                crate::word_as(0x18u32)
            )
        );
        if typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0067_ca10,
                crate::forms::package_data::use_weapon_swap_endian(e, crate::word_as(record))
            );
        }
    });
    let target = e.get(this, TESUseWeaponPackageData::pAttackTarget);
    if target != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0068_02f0,
            crate::forms::package_target::save(
                e,
                crate::word_as(target),
                crate::word_as(0x3244_5450u32)
            )
        );
    }
    let location = e.get(this, TESUseWeaponPackageData::pTargetLocation);
    if location != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0067_f6c0,
            crate::forms::actor_forms::package_location_save(
                e,
                crate::word_as(location),
                crate::word_as(0x3244_4c50u32)
            )
        );
    }
}

// Typed from 0067d470
/// `TESUseWeaponPackageData::SetAttackTarget` (Xbox PDB name in the engine
/// map; `thiscall`, `RET 4`): a null `target` deletes the target
/// (`007b3fa0` with 1) and clears it; otherwise the target, made when
/// missing (0x10 bytes, `0067ff70`), takes a copy of `target`
/// (`006801a0`).
pub fn tes_use_weapon_package_data_set_attack_target(
    e: &mut Engine,
    this: Ptr<TESUseWeaponPackageData>,
    target: u32,
) {
    if target == 0 {
        let mine = e.get(this, TESUseWeaponPackageData::pAttackTarget);
        if mine != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x007b_3fa0,
                crate::interface::methods::racesexmenu_destruct_2(
                    e,
                    crate::word_as(mine),
                    crate::word_as(1u32)
                )
            );
        }
        e.set(this, TESUseWeaponPackageData::pAttackTarget, 0);
        return;
    }
    if e.get(this, TESUseWeaponPackageData::pAttackTarget) == 0 {
        let made = new_object(e, 0x10, TARGET_CONSTRUCT);
        e.set(this, TESUseWeaponPackageData::pAttackTarget, made);
    }
    let mine = e.get(this, TESUseWeaponPackageData::pAttackTarget);
    typed_call!(
        crate::forms::FAMILY,
        0x0068_01a0,
        crate::forms::package_target::copy(e, crate::word_as(mine), crate::word_as(target))
    );
}

/// The sizes of the saved fields from +0xc on, in order.
const SAVED_FIELDS: [(u32, u32); 11] = [
    (0xc, 1),
    (0xd, 1),
    (0xe, 1),
    (0xf, 1),
    (0x10, 1),
    (0x11, 1),
    (0x12, 2),
    (0x14, 2),
    (0x16, 2),
    (0x18, 4),
    (0x1c, 4),
];

// Typed from 0067d6b0
/// `TESUseWeaponPackageData::LoadGame` (Xbox PDB name in the engine map;
/// `thiscall`, `RET 4`, the load buffer): the fields from +0xc to +0x1f
/// (`00864980`, each its own size), the weapon (`LoadFormID`, the form
/// looked up, `004839c0`, and cast to `TESObjectWEAP`), then a byte (from
/// 0) saying whether a target follows: a new 0x10-byte target (`0067ff70`)
/// loads it (`006807b0`); and the same for the location (0xc bytes,
/// `0067f030`, `0067fbe0`).
pub fn tes_use_weapon_package_data_load_game(
    e: &mut Engine,
    this: Ptr<TESUseWeaponPackageData>,
    buffer: u32,
) {
    for (offset, size) in SAVED_FIELDS {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + offset),
                crate::word_as(size)
            )
        );
    }
    let id = typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    )
    .into_ret()
    .u32();
    let form = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    )
    .into_ret()
    .u32();
    let weapon = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_WEAP),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    e.set(this, TESUseWeaponPackageData::pWeapon, weapon);
    e.with_stack(4, |e, flags| {
        let has_target = flags.addr();
        let has_location = flags.addr() + 1;
        e.mem.set_u8(has_target, 0);
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(has_target),
                crate::word_as(1u32)
            )
        );
        if e.mem.u8(has_target) != 0 {
            let target = new_object(e, 0x10, TARGET_CONSTRUCT);
            e.set(this, TESUseWeaponPackageData::pAttackTarget, target);
            let target = e.get(this, TESUseWeaponPackageData::pAttackTarget);
            typed_call!(
                crate::forms::FAMILY,
                0x0068_07b0,
                crate::forms::package_target::load_game(
                    e,
                    crate::word_as(target),
                    crate::word_as(buffer)
                )
            );
        }
        e.mem.set_u8(has_location, 0);
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(has_location),
                crate::word_as(1u32)
            )
        );
        if e.mem.u8(has_location) != 0 {
            let location = new_object(e, 0xc, LOCATION_CONSTRUCT);
            e.set(this, TESUseWeaponPackageData::pTargetLocation, location);
            let location = e.get(this, TESUseWeaponPackageData::pTargetLocation);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_fbe0,
                crate::forms::location_save::load_game(
                    e,
                    crate::word_as(location),
                    crate::word_as(buffer)
                )
            );
        }
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0067_cb70,
            fn_0067cb70(
                Ptr<TESUseWeaponPackageData>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> Ptr<TESUseWeaponPackageData>
        ),
        entry!(
            0x0067_cc20,
            fn_0067cc20(
                Ptr<TESUseWeaponPackageData>,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> Ptr<TESUseWeaponPackageData>
        ),
        entry!(
            0x0067_cd90,
            tes_use_weapon_package_data_copy(Ptr<TESUseWeaponPackageData>, Ptr)
        ),
        entry!(
            0x0067_d350,
            tes_use_weapon_package_data_save(Ptr<TESUseWeaponPackageData>)
        ),
        entry!(
            0x0067_d470,
            tes_use_weapon_package_data_set_attack_target(Ptr<TESUseWeaponPackageData>, u32)
        ),
        entry!(
            0x0067_d6b0,
            tes_use_weapon_package_data_load_game(Ptr<TESUseWeaponPackageData>, u32)
        ),
    ]
}
