use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TESObjectWEAP` (Xbox PDB) on PC: 0x388 bytes (0x398 on the Xbox).
    pub struct TesObjectWeap: 0x388 {
        /// `TESForm::iFormFlags` (Xbox PDB).
        0x08 iFormFlags: u32,
        /// `TESForm::iFormID` (Xbox PDB).
        0x0C iFormID: u32,
        /// `BGSAmmoForm::pFormAmmo` (Xbox PDB).
        0xA8 pFormAmmo: Ptr,
        /// `data` (Xbox PDB).
        0xF4 data: Inline<ObjWeap>,
        /// `criticalData` (Xbox PDB).
        0x1C0 criticalData: Inline<ObjWeapCritical>,
        /// `pScopeEffect` (Xbox PDB): a `TESEffectShader`.
        0x218 pScopeEffect: Ptr,
        /// `pAttackSound` (Xbox PDB): a `TESSound`.
        0x21C pAttackSound: Ptr,
        /// `pAttackSound2` (Xbox PDB).
        0x220 pAttackSound2: Ptr,
        /// `pAttackSound2D` (Xbox PDB).
        0x224 pAttackSound2D: Ptr,
        /// `pAttackLoop` (Xbox PDB).
        0x228 pAttackLoop: Ptr,
        /// `pAttackFailSound` (Xbox PDB).
        0x22C pAttackFailSound: Ptr,
        /// `pMeleeBlockSound` (Xbox PDB).
        0x230 pMeleeBlockSound: Ptr,
        /// `pIdleSound` (Xbox PDB).
        0x234 pIdleSound: Ptr,
        /// `pEquipSound` (Xbox PDB).
        0x238 pEquipSound: Ptr,
        /// `pUnEquipSound` (Xbox PDB).
        0x23C pUnEquipSound: Ptr,
        /// `pModSilencedSound` (Xbox PDB).
        0x240 pModSilencedSound: Ptr,
        /// `pModSilencedSound2` (Xbox PDB).
        0x244 pModSilencedSound2: Ptr,
        /// `pModSilencedSound2D` (Xbox PDB).
        0x248 pModSilencedSound2D: Ptr,
        /// `pImpactDataSet` (Xbox PDB): a `BGSImpactDataSet`.
        0x24C pImpactDataSet: Ptr,
        /// `p1stPersonObject` (Xbox PDB): a `TESObjectSTAT`.
        0x250 p1stPersonObject: Ptr,
        /// `p1stPersonMod1Object` (Xbox PDB).
        0x254 p1stPersonMod1Object: Ptr,
        /// `p1stPersonMod2Object` (Xbox PDB).
        0x258 p1stPersonMod2Object: Ptr,
        /// `p1stPersonMod3Object` (Xbox PDB).
        0x25C p1stPersonMod3Object: Ptr,
        /// `p1stPersonMod12Object` (Xbox PDB).
        0x260 p1stPersonMod12Object: Ptr,
        /// `p1stPersonMod23Object` (Xbox PDB).
        0x264 p1stPersonMod23Object: Ptr,
        /// `p1stPersonMod13Object` (Xbox PDB).
        0x268 p1stPersonMod13Object: Ptr,
        /// `p1stPersonMod123Object` (Xbox PDB).
        0x26C p1stPersonMod123Object: Ptr,
        /// `pModObjectOne` (Xbox PDB): a `TESObjectIMOD`.
        0x350 pModObjectOne: Ptr,
        /// `pModObjectTwo` (Xbox PDB).
        0x354 pModObjectTwo: Ptr,
        /// `pModObjectThree` (Xbox PDB).
        0x358 pModObjectThree: Ptr,
        /// `eSoundLevel` (Xbox PDB).
        0x364 eSoundLevel: u32,
        /// `specialVATSData` (Xbox PDB).
        0x370 specialVATSData: Inline<ObjWeapVatsSpecial>,
        /// `bIsLoopingReload` (Xbox PDB).
        0x384 bIsLoopingReload: u8,
    }
}

layout! {
    /// `OBJ_WEAP_CRITICAL` (Xbox PDB): 0x10 bytes, embedded at +0x1C0.
    pub struct ObjWeapCritical: 0x10 {
        /// `pEffect` (Xbox PDB): a form id until `InitItem` resolves it.
        0x0C pEffect: Ptr,
    }
}

layout! {
    /// `OBJ_WEAP_VATS_SPECIAL` (Xbox PDB): 0x14 bytes, embedded at +0x370.
    pub struct ObjWeapVatsSpecial: 0x14 {
        /// `pVATSSpecialEffect` (Xbox PDB): a form id until `InitItem`
        /// resolves it.
        0x00 pVATSSpecialEffect: Ptr,
    }
}

layout! {
    /// `OBJ_WEAP` (Xbox PDB): the weapon's DATA block, 0xCC bytes, embedded at
    /// +0xF4 of `TESObjectWEAP` on PC. Only the fields the translated code
    /// reads (offsets as the PDB, confirmed against the PC code).
    pub struct ObjWeap: 0xCC {
        /// `eType` (Xbox PDB): the weapon type, a signed `char`.
        0x00 eType: i8,
        /// `fSpeed` (Xbox PDB).
        0x04 fSpeed: f32,
        /// `cFlags` (Xbox PDB).
        0x0C cFlags: u8,
        /// `cHandGripAnim` (Xbox PDB).
        0x0D cHandGripAnim: u8,
        /// `cAmmoPerShot` (Xbox PDB).
        0x0E cAmmoPerShot: u8,
        /// `cReloadAnim` (Xbox PDB).
        0x0F cReloadAnim: u8,
        /// `fMinSpread` (Xbox PDB).
        0x10 fMinSpread: f32,
        /// `fSpread` (Xbox PDB).
        0x14 fSpread: f32,
        /// `pProjectile` (Xbox PDB): a form id until `InitItem` resolves it.
        0x24 pProjectile: Ptr,
        /// `cAttackAnim` (Xbox PDB).
        0x29 cAttackAnim: u8,
        /// `cNumProjectiles` (Xbox PDB).
        0x2A cNumProjectiles: u8,
        /// `iFlagsEx` (Xbox PDB); bit 1 (value 2) is set by `0051f590`.
        0x38 iFlagsEx: u32,
        /// `fAttackMult` (Xbox PDB).
        0x3C fAttackMult: f32,
        /// `eSkill` (Xbox PDB): an `ActorValue::Index`.
        0x68 eSkill: u32,
        /// `fLimbDamageMult` (Xbox PDB).
        0x74 fLimbDamageMult: f32,
        /// `eResistance` (Xbox PDB): an `ActorValue::Index`.
        0x78 eResistance: u32,
        /// `fSemiAutomaticFireDelayMin` (Xbox PDB).
        0x80 fSemiAutomaticFireDelayMin: f32,
        /// `fSemiAutomaticFireDelayMax` (Xbox PDB).
        0x84 fSemiAutomaticFireDelayMax: f32,
    }
}

/// Offsets of the embedded components inside `TESObjectWEAP` (see the module
/// documentation).
pub(crate) const FULL_NAME: u32 = 0x30;
pub(crate) const MODEL: u32 = 0x3C;
pub(crate) const ICON: u32 = 0x5C;
pub(crate) const SCRIPTABLE_FORM: u32 = 0x68;
pub(crate) const ENCHANTABLE_FORM: u32 = 0x74;
pub(crate) const AMMO_FORM: u32 = 0xA4;
pub(crate) const DESTRUCTIBLE_FORM: u32 = 0xB4;
pub(crate) const REPAIR_ITEM_LIST: u32 = 0xBC;
pub(crate) const EQUIP_TYPE: u32 = 0xC4;
pub(crate) const MESSAGE_ICON: u32 = 0xD0;
pub(crate) const BIPED_MODEL_LIST: u32 = 0xE0;
pub(crate) const PICKUP_PUTDOWN_SOUNDS: u32 = 0xE8;
pub(crate) const CRITICAL_DATA: u32 = 0x1C0;
pub(crate) const VATS_SPECIAL_DATA: u32 = 0x370;
/// The shell casing, scope and world `TESModel` objects.
pub(crate) const SHELL_CASING_MODEL: u32 = 0x1D0;
pub(crate) const SCOPE_MODEL: u32 = 0x1E8;
pub(crate) const WORLD_MODEL: u32 = 0x200;
/// World models for mod slots 1, 2, 3, 1+2, 1+3, 2+3 and 1+2+3.
pub(crate) const WORLD_MODEL_MOD_1: u32 = 0x270;
pub(crate) const WORLD_MODEL_MOD_2: u32 = 0x290;
pub(crate) const WORLD_MODEL_MOD_3: u32 = 0x2B0;
pub(crate) const WORLD_MODEL_MOD_12: u32 = 0x2D0;
pub(crate) const WORLD_MODEL_MOD_13: u32 = 0x2F0;
pub(crate) const WORLD_MODEL_MOD_23: u32 = 0x310;
pub(crate) const WORLD_MODEL_MOD_123: u32 = 0x330;
/// `EmbeddedWeaponNode` and `VATSAttackName` (`BSStringT<char>`, 8 bytes).
pub(crate) const EMBEDDED_WEAPON_NODE: u32 = 0x35C;
pub(crate) const VATS_ATTACK_NAME: u32 = 0x368;

/// The `OBJ_WEAP` DATA block of a weapon.
pub(crate) fn weapon_data(this: Ptr<TesObjectWeap>) -> Ptr<ObjWeap> {
    this.at(TesObjectWeap::data)
}
/// The weapon's projectile (`thiscall`, `this` and an actor, `RET 4`; no name
/// in the engine map): `GetCurrentAmmo(actor)`'s projectile (`008d80e0` on the
/// ammo) when there is one, else `data.pProjectile` (`this + 0x118`).
const GET_PROJECTILE: u32 = 0x00525a90;
/// Virtual slot `0x130` of a form: its object type name (`GetObjectTypeName`
/// in the Xbox PDB).
const FORM_GET_OBJECT_TYPE_NAME_SLOT: u32 = 0x130;
/// Logging function (`cdecl`, format and arguments).
const LOG_MESSAGE: u32 = 0x005b5e40;

/// `TESForm` type `AL` of a weapon reference test: virtual slot `0x100`
/// (`IsActor` in the Xbox PDB) of a reference.
const REFERENCE_IS_ACTOR_SLOT: u32 = 0x100;
/// The player character pointer.
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
/// The model-setter slot of a `TESModel` (`SetModel` in the Xbox PDB).
const MODEL_SET_MODEL_SLOT: u32 = 0x18;

/// `TypeDescriptor`s `InitItem` casts to (`.?AV...@@` names read from the
/// exe): the source is always `TESForm`.
const TYPE_TES_FORM: u32 = 0x0118_3028;

/// `0.0` as a `double` (`01012060`).
const ZERO: u32 = 0x0101_2060;

// ---- Save ----------------------------------------------------------------------------

/// The four-character code of a chunk, as the file stores it.
const fn tag(name: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*name)
}
/// Virtual slot `0x1ec` of an actor: its biped.
const ACTOR_GET_BIPED_SLOT: u32 = 0x1ec;
/// Virtual slot `0x190` of the actor's process (`biped`): the weapon node.
const PROCESS_GET_WEAPON_NODE_SLOT: u32 = 0x190;
/// Virtual slot `0x20c` of a reference: a node.
const REFERENCE_NODE_SLOT: u32 = 0x20c;
/// Virtual slot `0x1d0` of a reference: its 3D root.
const REFERENCE_GET_3D_SLOT: u32 = 0x1d0;

/// [`tes_object_weap_get_current_ammo`] through its address, as the exe's `CALL 0x525980`, so a
/// wrap of the function sees this file's calls too (JIP LN NVSE's InitRockItLauncher jumps from
/// its entry).
fn current_ammo(e: &mut Engine, this: Ptr<TesObjectWeap>, actor: Ptr) -> u32 {
    e.call(0x0052_5980, &args![this, actor]).u32()
}
/// `TESModel::LoadModelChunk` (Xbox PDB), `cdecl` (model, file).
const MODEL_LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
/// `TESModelTextureSwap::UnpackTextureSwapChunkData` (Xbox PDB), `thiscall`
/// (data, size, version).
const UNPACK_TEXTURE_SWAP: u32 = 0x0048_a7b0;
/// `TESTexture::LoadTextureChunk` (Xbox PDB), `cdecl` (texture, file).
const TEXTURE_LOAD_CHUNK: u32 = 0x0048_e3d0;
/// Stores a form id in a component (`thiscall`, one word, at `this + 4`;
/// the engine map names the folded body
/// `CombatProcedureAttackMelee::Initialize`).
const STORE_FORM_ID: u32 = 0x006e_cd40;
/// Stores the word at `this + 8` (`thiscall`, one word).
const STORE_WORD_AT_8: u32 = 0x0040_3550;
/// Virtual slot `0xe0` of a form (`LoadObjectBound` in the Xbox PDB).
const FORM_LOAD_OBJECT_BOUND_SLOT: u32 = 0xE0;
/// Virtual slot `0x134` of the weapon: the editor id setter (not named in
/// the Xbox PDB layout).
const FORM_SET_EDITOR_ID_SLOT: u32 = 0x134;
/// Setters on the weapon for the process-related chunks (`thiscall`, one
/// word; the engine map names the folded bodies `MiddleHighProcess::*`).
const LOAD_NAM_FACE_SKINNED: u32 = 0x008d_8ae0;
const LOAD_NAM_BOUND: u32 = 0x005c_8a30;
const LOAD_NAM_TNAM: u32 = 0x0052_1670;
const LOAD_NAM_UNAM: u32 = 0x0052_16b0;
const LOAD_NAM_NAM6: u32 = 0x0052_1690;
const LOAD_NAM_NAM7: u32 = 0x0052_1650;
const LOAD_NAM_NAM8: u32 = 0x0052_16f0;
const LOAD_NAM_NAM9: u32 = 0x0052_16d0;
const LOAD_NAM_WNAM: u32 = 0x0052_1710;
const LOAD_WMS2: u32 = 0x008d_8aa0;
/// `(this, number, id)` setters for the `WNM1..7` and `WMI1..3` chunks.
const LOAD_WNM: u32 = 0x0052_14d0;
const LOAD_WMI: u32 = 0x0052_1480;
/// `"MASTERFILE: Clearing invalid type on weapon '%s' (%08X)."`
const CLEARING_INVALID_TYPE_MESSAGE: u32 = 0x0102_ca5c;
/// The two default fire delays (`float` constants `0.1` and `0.5`).
const DEFAULT_FIRE_DELAY_MIN: u32 = 0x0101_e2bc;
const DEFAULT_FIRE_DELAY_MAX: u32 = 0x0101_6248;

/// Chunk codes `Load` handles.
const CHUNK_EDID: u32 = tag(b"EDID");
const CHUNK_OBND: u32 = tag(b"OBND");
const CHUNK_FULL: u32 = tag(b"FULL");
const CHUNK_MODL: u32 = tag(b"MODL");
const CHUNK_MODD: u32 = tag(b"MODD");
const CHUNK_MOSD: u32 = tag(b"MOSD");
const CHUNK_MODT: u32 = tag(b"MODT");
const CHUNK_MODS: u32 = tag(b"MODS");
const CHUNK_ICON: u32 = tag(b"ICON");
const CHUNK_MICO: u32 = tag(b"MICO");
const CHUNK_SCRI: u32 = tag(b"SCRI");
const CHUNK_EITM: u32 = tag(b"EITM");
const CHUNK_ENAM: u32 = tag(b"ENAM");
const CHUNK_ANAM: u32 = tag(b"ANAM");
const CHUNK_EAMT: u32 = tag(b"EAMT");
const CHUNK_NAM0: u32 = tag(b"NAM0");
const CHUNK_DSTD: u32 = tag(b"DSTD");
const CHUNK_DEST: u32 = tag(b"DEST");
const CHUNK_REPL: u32 = tag(b"REPL");
const CHUNK_ETYP: u32 = tag(b"ETYP");
const CHUNK_BIPL: u32 = tag(b"BIPL");
const CHUNK_YNAM: u32 = tag(b"YNAM");
const CHUNK_ZNAM: u32 = tag(b"ZNAM");
const CHUNK_DATA: u32 = tag(b"DATA");
const CHUNK_DNAM: u32 = tag(b"DNAM");
const CHUNK_INAM: u32 = tag(b"INAM");
const CHUNK_NNAM: u32 = tag(b"NNAM");
const CHUNK_SNAM: u32 = tag(b"SNAM");
const CHUNK_TNAM: u32 = tag(b"TNAM");
const CHUNK_UNAM: u32 = tag(b"UNAM");
const CHUNK_VNAM: u32 = tag(b"VNAM");
const CHUNK_WNAM: u32 = tag(b"WNAM");
const CHUNK_XNAM: u32 = tag(b"XNAM");
const CHUNK_NAM1: u32 = tag(b"NAM1");
const CHUNK_NAM6: u32 = tag(b"NAM6");
const CHUNK_NAM7: u32 = tag(b"NAM7");
const CHUNK_NAM8: u32 = tag(b"NAM8");
const CHUNK_NAM9: u32 = tag(b"NAM9");
const CHUNK_VANM: u32 = tag(b"VANM");
const CHUNK_EFSD: u32 = tag(b"EFSD");
const CHUNK_CRDT: u32 = tag(b"CRDT");
const CHUNK_VATS: u32 = tag(b"VATS");
const CHUNK_WMS1: u32 = tag(b"WMS1");
const CHUNK_WMS2: u32 = tag(b"WMS2");
const CHUNK_MOD2: u32 = tag(b"MOD2");
const CHUNK_MOD3: u32 = tag(b"MOD3");
const CHUNK_MOD4: u32 = tag(b"MOD4");
const CHUNK_MO2T: u32 = tag(b"MO2T");
const CHUNK_MO3T: u32 = tag(b"MO3T");
const CHUNK_MO4T: u32 = tag(b"MO4T");

/// A chunk that holds the form id of a mod model slot or a mod object, and
/// the setter slot it goes to: `(chunk, number)`.
const CHUNK_WNM: [(u32, u32); 7] = [
    (tag(b"WNM1"), 1),
    (tag(b"WNM2"), 2),
    (tag(b"WNM3"), 3),
    (tag(b"WNM4"), 4),
    (tag(b"WNM5"), 5),
    (tag(b"WNM6"), 6),
    (tag(b"WNM7"), 7),
];
const CHUNK_WMI: [(u32, u32); 3] = [(tag(b"WMI1"), 1), (tag(b"WMI2"), 2), (tag(b"WMI3"), 4)];
/// `TESModel` path chunks and the model each one fills: the shell casing
/// (`MOD2`, and the older `NAM1`), scope (`MOD3`), world model (`MOD4`) and the
/// seven mod models (`MWD1` to `MWD7`).
const MODEL_PATH_CHUNKS: [(u32, u32); 11] = [
    (CHUNK_MOD2, SHELL_CASING_MODEL),
    (CHUNK_NAM1, SHELL_CASING_MODEL),
    (CHUNK_MOD3, SCOPE_MODEL),
    (CHUNK_MOD4, WORLD_MODEL),
    (tag(b"MWD1"), WORLD_MODEL_MOD_1),
    (tag(b"MWD2"), WORLD_MODEL_MOD_2),
    (tag(b"MWD4"), WORLD_MODEL_MOD_3),
    (tag(b"MWD3"), WORLD_MODEL_MOD_12),
    (tag(b"MWD5"), WORLD_MODEL_MOD_13),
    (tag(b"MWD6"), WORLD_MODEL_MOD_23),
    (tag(b"MWD7"), WORLD_MODEL_MOD_123),
];
/// `TESModel` texture chunks and the model each one fills.
const MODEL_TEXTURE_CHUNKS: [(u32, u32); 10] = [
    (CHUNK_MO2T, SHELL_CASING_MODEL),
    (CHUNK_MO3T, SCOPE_MODEL),
    (CHUNK_MO4T, WORLD_MODEL),
    (tag(b"MWT1"), WORLD_MODEL_MOD_1),
    (tag(b"MWT2"), WORLD_MODEL_MOD_2),
    (tag(b"MWT4"), WORLD_MODEL_MOD_3),
    (tag(b"MWT3"), WORLD_MODEL_MOD_12),
    (tag(b"MWT5"), WORLD_MODEL_MOD_13),
    (tag(b"MWT6"), WORLD_MODEL_MOD_23),
    (tag(b"MWT7"), WORLD_MODEL_MOD_123),
];

/// A `u32` read with `TESFile::GetChunkData` into a fresh word that starts
/// as `initial`.
fn read_chunk_u32(e: &mut Engine, file: Ptr, initial: u32) -> u32 {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), initial);
        typed_call!(
            crate::forms::FAMILY,
            0x0047_27f0,
            crate::forms::operations::tes_file_get_chunk_data(
                e,
                crate::word_as(file),
                crate::word_as(slot)
            )
        );
        e.mem.u32(slot.addr())
    })
}

/// Reads the whole current chunk into a buffer (the game's stack buffer
/// from `__alloca_probe_16` is a heap block here) and calls `f` with the
/// buffer and the chunk size.
fn with_chunk_bytes<R>(
    e: &mut Engine,
    file: Ptr,
    requested: Option<u32>,
    f: impl FnOnce(&mut Engine, u32, u32) -> R,
) -> R {
    let size = typed_call!(
        crate::forms::FAMILY,
        0x0040_1660,
        crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
    )
    .into_ret()
    .u32();
    let buffer = e.mem.alloc(size.max(1));
    typed_call!(
        crate::forms::FAMILY,
        0x0047_2890,
        crate::forms::plugin_loading::read_sized_chunk(
            e,
            crate::word_as(file),
            crate::word_as(buffer),
            crate::word_as(requested.unwrap_or(size))
        )
    );
    let result = f(e, buffer, size);
    e.mem.free(buffer);
    result
}

/// A `TESModel` path chunk: when the chunk is not empty its bytes go to
/// the model's virtual `SetModel`, else `SetModel(0)`.
fn load_model_path(e: &mut Engine, file: Ptr, model: u32) {
    if typed_call!(
        crate::forms::FAMILY,
        0x0040_1660,
        crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
    )
    .into_ret()
    .u32()
        != 0
    {
        with_chunk_bytes(e, file, Some(0), |e, buffer, _| {
            e.vcall(model, MODEL_SET_MODEL_SLOT, &args![buffer]);
        });
    } else {
        e.vcall(model, MODEL_SET_MODEL_SLOT, &args![0u32]);
    }
}

/// The weapon's `u32` field store used by the setter chunks: the word read
/// from the chunk goes to `function(this, ...)`.
fn load_word_into(e: &mut Engine, file: Ptr, function: u32, leading: &[u32]) {
    let word = read_chunk_u32(e, file, 0);
    let mut words = leading.to_vec();
    words.push(word);
    e.call(function, &words);
}

/// Defaults the DATA block before it is read: zeroes all 0xCC bytes and
/// sets the two semi-automatic fire delays.
fn reset_data_block(e: &mut Engine, this: Ptr<TesObjectWeap>) {
    let data = weapon_data(this);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(data),
            crate::word_as(0u32),
            crate::word_as(0xCCu32)
        )
    );
    let minimum: f32 = e.global(DEFAULT_FIRE_DELAY_MIN);
    e.set(data, ObjWeap::fSemiAutomaticFireDelayMin, minimum);
    let maximum: f32 = e.global(DEFAULT_FIRE_DELAY_MAX);
    e.set(data, ObjWeap::fSemiAutomaticFireDelayMax, maximum);
}

/// The DATA chunk (`DNAM`): older records (version below 12 and 14) have a
/// shorter block and attack animation numbers from an older numbering,
/// which are shifted up; the newest records are validated field by field.
fn load_data_chunk(e: &mut Engine, this: Ptr<TesObjectWeap>, file: Ptr) {
    let data = weapon_data(this);
    let version = typed_call!(
        crate::magic::FAMILY,
        0x0040_3570,
        crate::magic::alchemy_item::form_version(e, crate::word_as(file))
    )
    .into_ret()
    .u16();
    if version < 12 {
        reset_data_block(e, this);
        let size = typed_call!(
            crate::forms::FAMILY,
            0x0040_1660,
            crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x0047_2890,
            crate::forms::plugin_loading::read_sized_chunk(
                e,
                crate::word_as(file),
                crate::word_as(data),
                crate::word_as(size)
            )
        );
        if typed_call!(
            crate::forms::FAMILY,
            0x0040_1680,
            crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
        {
            {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0052_0ff0,
                    crate::forms::impact_records::obj_weap_endian(e, crate::word_as(data))
                );
            };
        }
        let animation = e.get(data, ObjWeap::cAttackAnim);
        if (0x38..0xA8).contains(&animation) {
            let animation = animation.wrapping_add(0x12);
            e.set(data, ObjWeap::cAttackAnim, animation);
            if (0x56..0xA8).contains(&animation) {
                e.set(data, ObjWeap::cAttackAnim, animation.wrapping_add(6));
            }
        }
    } else if version < 14 {
        reset_data_block(e, this);
        let size = typed_call!(
            crate::forms::FAMILY,
            0x0040_1660,
            crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x0047_2890,
            crate::forms::plugin_loading::read_sized_chunk(
                e,
                crate::word_as(file),
                crate::word_as(data),
                crate::word_as(size)
            )
        );
        if typed_call!(
            crate::forms::FAMILY,
            0x0040_1680,
            crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
        {
            {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0052_0ff0,
                    crate::forms::impact_records::obj_weap_endian(e, crate::word_as(data))
                );
            };
        }
        let animation = e.get(data, ObjWeap::cAttackAnim);
        if (0x56..0xA8).contains(&animation) {
            e.set(data, ObjWeap::cAttackAnim, animation.wrapping_add(6));
        }
    } else {
        reset_data_block(e, this);
        typed_call!(
            crate::forms::FAMILY,
            0x0047_2890,
            crate::forms::plugin_loading::read_sized_chunk(
                e,
                crate::word_as(file),
                crate::word_as(data),
                crate::word_as(0xCCu32)
            )
        );
        if typed_call!(
            crate::forms::FAMILY,
            0x0040_1680,
            crate::forms::lifecycle::tes_file_get_b_must_endian_convert(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
        {
            {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0052_0ff0,
                    crate::forms::impact_records::obj_weap_endian(e, crate::word_as(data))
                );
            };
        }
        let zero: f64 = e.global(ZERO);
        if e.get(data, ObjWeap::fLimbDamageMult) as f64 <= zero {
            e.set(data, ObjWeap::fLimbDamageMult, 1.0f32);
        }
        let hand_grip = e.get(data, ObjWeap::cHandGripAnim);
        if !((0xE6..=0xEB).contains(&hand_grip) || hand_grip == 0xFF) {
            e.set(data, ObjWeap::cHandGripAnim, 0xFF);
        }
        let skill = e.get(data, ObjWeap::eSkill);
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_f060,
            crate::forms::ai_form::is_skill(e, crate::word_as(skill))
        )
        .into_ret()
        .bool()
        {
            e.set(data, ObjWeap::eSkill, 0x2D);
        }
        let resistance = e.get(data, ObjWeap::eResistance);
        if !typed_call!(
            crate::forms::FAMILY,
            0x0066_eba0,
            crate::forms::actorvalue::fn_0066eba0(e, crate::word_as(resistance))
        )
        .into_ret()
        .bool()
            && resistance != 0xFFFF_FFFF
        {
            e.set(data, ObjWeap::eResistance, 0xFFFF_FFFF);
        }
    }
}

// Typed from 0051f630
/// `TESObjectWEAP::Load` (Xbox PDB): reads a weapon record (form type 0x28)
/// from `file` and returns whether it did. Starts with the form header
/// (`TESForm::LoadForm`) and clears bit 3 of the form flags, then loops over
/// the record's chunks and handles each (editor id, name, models and their
/// texture swaps, icon, script, enchantment, ammo, destruction data, repair
/// list, equip type, biped model list, pickup and putdown sounds, the DATA
/// block with the fix-ups for older versions, the critical-hit and VATS
/// blocks, embedded weapon node and VATS attack name, sound level and the
/// form ids of the objects, sounds and mods); unknown chunks are skipped.
/// After the record, a weapon without projectiles but with a projectile
/// gets one, and a weapon type of 14 or more is logged and cleared.
///
/// Not translated: the stack-protector cookie of the compiled function and
/// the `alloca` buffers (heap blocks here).
pub fn tes_object_weap_load(e: &mut Engine, this: Ptr<TesObjectWeap>, file: Ptr) -> bool {
    let weapon = this.addr();
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    )
    .into_ret()
    .u8()
        != 0x28
    {
        return false;
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5110,
        crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), crate::word_as(0u32))
    );
    loop {
        let chunk = typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .u32();
        if chunk == 0 {
            break;
        }
        load_chunk(e, this, file, chunk);
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .bool()
        {
            break;
        }
    }
    let data = weapon_data(this);
    if e.call(0x0052_5b20, &args![this, false, true, Ptr::<()>::NULL])
        .u8()
        == 0
        && e.call(GET_PROJECTILE, &args![this, 0u32]).u32() != 0
    {
        typed_call!(
            crate::forms::FAMILY,
            0x0052_1580,
            crate::forms::operations::tesobjectweap_set_data_2(
                e,
                crate::word_as(this),
                crate::word_as(1u8)
            )
        );
    }
    if e.get(data, ObjWeap::eType) as i32 >= 0xE {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        let name = e.vcall(weapon, FORM_GET_OBJECT_TYPE_NAME_SLOT, &[]).u32();
        e.call(
            LOG_MESSAGE,
            &args![CLEARING_INVALID_TYPE_MESSAGE, name, form_id],
        );
        e.set(data, ObjWeap::eType, 0);
    }
    true
}

/// Handles one chunk of a weapon record.
fn load_chunk(e: &mut Engine, this: Ptr<TesObjectWeap>, file: Ptr, chunk: u32) {
    let weapon = this.addr();
    match chunk {
        CHUNK_EDID => {
            // The editor id goes to the weapon's virtual setter.
            with_chunk_bytes(e, file, Some(0x200), |e, buffer, _| {
                e.vcall(weapon, FORM_SET_EDITOR_ID_SLOT, &args![buffer]);
            });
        }
        CHUNK_OBND => {
            e.vcall(weapon, FORM_LOAD_OBJECT_BOUND_SLOT, &args![file]);
        }
        CHUNK_FULL => {
            let component = if weapon == 0 { 0 } else { weapon + FULL_NAME };
            typed_call!(
                crate::forms::FAMILY,
                0x0048_7050,
                crate::forms::form_components::load_full_name(
                    e,
                    crate::word_as(component),
                    crate::word_as(file)
                )
            );
        }
        CHUNK_MODL | CHUNK_MODD | CHUNK_MOSD | CHUNK_MODT => {
            let model = if weapon == 0 { 0 } else { weapon + MODEL };
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_92d0,
                crate::forms::models::load_model(e, crate::word_as(model), crate::word_as(file))
            );
        }
        CHUNK_MODS => {
            let size = typed_call!(
                crate::forms::FAMILY,
                0x0040_1660,
                crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
            )
            .into_ret()
            .u32();
            let buffer = e.mem.alloc(size.max(1));
            typed_call!(
                crate::forms::FAMILY,
                0x0047_2890,
                crate::forms::plugin_loading::read_sized_chunk(
                    e,
                    crate::word_as(file),
                    crate::word_as(buffer),
                    crate::word_as(size)
                )
            );
            let version = typed_call!(
                crate::magic::FAMILY,
                0x0040_3570,
                crate::magic::alchemy_item::form_version(e, crate::word_as(file))
            )
            .into_ret()
            .u16();
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_a7b0,
                crate::forms::texture_swaps::unpack(
                    e,
                    crate::word_as(weapon + MODEL),
                    crate::word_as(buffer),
                    crate::word_as(size),
                    crate::word_as(version)
                )
            );
            e.mem.free(buffer);
        }
        CHUNK_ICON => {
            let component = if weapon == 0 { 0 } else { weapon + ICON };
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_e3d0,
                crate::forms::record_loaders::load_texture(
                    e,
                    crate::word_as(component),
                    crate::word_as(file)
                )
            );
        }
        CHUNK_MICO => {
            let component = if weapon == 0 {
                0
            } else {
                weapon + MESSAGE_ICON
            };
            typed_call!(
                crate::forms::FAMILY,
                0x0047_a290,
                crate::forms::lifecycle::bgsmessageicon_load_texture_chunk(
                    e,
                    crate::word_as(component),
                    crate::word_as(file)
                )
            );
        }
        CHUNK_SCRI => {
            let id = read_chunk_u32(e, file, 0);
            typed_call!(
                crate::ai::FAMILY,
                0x006e_cd40,
                crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                    e,
                    crate::word_as(weapon + SCRIPTABLE_FORM),
                    crate::word_as(id)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0048_cd90,
                crate::forms::inventory_updates::tes_scriptable_form_init_item(
                    e,
                    crate::word_as(weapon + SCRIPTABLE_FORM),
                    crate::word_as(weapon)
                )
            );
        }
        CHUNK_EITM | CHUNK_ENAM => {
            load_word_into(e, file, STORE_FORM_ID, &[weapon + ENCHANTABLE_FORM]);
        }
        CHUNK_ANAM | CHUNK_EAMT => {
            let amount = e.with_stack(2, |e, slot| {
                e.mem.set_u16(slot.addr(), 0);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2840,
                    crate::forms::operations::tes_file_get_chunk_data_ov2(
                        e,
                        crate::word_as(file),
                        crate::word_as(slot)
                    )
                );
                e.mem.u16(slot.addr())
            });
            typed_call!(
                crate::forms::FAMILY,
                0x0048_3170,
                crate::forms::fields::tesenchantableform_write_u16_at_8(
                    e,
                    crate::word_as(weapon + ENCHANTABLE_FORM),
                    crate::word_as(amount as u32)
                )
            );
        }
        CHUNK_NAM0 => load_word_into(e, file, STORE_FORM_ID, &[weapon + AMMO_FORM]),
        CHUNK_DSTD | CHUNK_DEST => {
            let component = if weapon == 0 {
                0
            } else {
                weapon + DESTRUCTIBLE_FORM
            };
            typed_call!(
                crate::forms::FAMILY,
                0x0047_81e0,
                crate::forms::impact_records::bgs_destructible_object_form_load_chunk(
                    e,
                    crate::word_as(component),
                    crate::word_as(file)
                )
            );
        }
        CHUNK_REPL => load_word_into(e, file, STORE_FORM_ID, &[weapon + REPAIR_ITEM_LIST]),
        CHUNK_ETYP => load_word_into(e, file, STORE_FORM_ID, &[weapon + EQUIP_TYPE]),
        CHUNK_BIPL => load_word_into(e, file, STORE_FORM_ID, &[weapon + BIPED_MODEL_LIST]),
        CHUNK_YNAM => load_word_into(e, file, STORE_FORM_ID, &[weapon + PICKUP_PUTDOWN_SOUNDS]),
        CHUNK_ZNAM => load_word_into(e, file, STORE_WORD_AT_8, &[weapon + PICKUP_PUTDOWN_SOUNDS]),
        CHUNK_DATA => {
            typed_call!(
                crate::forms::FAMILY,
                0x0048_61f0,
                crate::forms::tesform::load_data(
                    e,
                    crate::word_as(this),
                    crate::word_as(file),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
        }
        CHUNK_DNAM => load_data_chunk(e, this, file),
        CHUNK_INAM => load_word_into(e, file, LOAD_NAM_FACE_SKINNED, &[weapon]),
        CHUNK_SNAM => {
            let id = read_chunk_u32(e, file, 0);
            if typed_call!(
                crate::forms::FAMILY,
                0x0052_15a0,
                crate::forms::unplaced_a_005::weapons::word_21c_or_240(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32()
                != 0
            {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0052_15f0,
                    crate::forms::unplaced_a_005::weapons::set_word_220(
                        e,
                        crate::word_as(this),
                        crate::word_as(id)
                    )
                );
            } else {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0052_15d0,
                    crate::forms::unplaced_a_005::weapons::set_word_21c(
                        e,
                        crate::word_as(this),
                        crate::word_as(id)
                    )
                );
            }
        }
        CHUNK_XNAM => load_word_into(e, file, LOAD_NAM_BOUND, &[weapon]),
        CHUNK_TNAM => load_word_into(e, file, LOAD_NAM_TNAM, &[weapon]),
        CHUNK_UNAM => load_word_into(e, file, LOAD_NAM_UNAM, &[weapon]),
        CHUNK_NAM6 => load_word_into(e, file, LOAD_NAM_NAM6, &[weapon]),
        CHUNK_NAM7 => load_word_into(e, file, LOAD_NAM_NAM7, &[weapon]),
        CHUNK_NAM8 => load_word_into(e, file, LOAD_NAM_NAM8, &[weapon]),
        CHUNK_NAM9 => load_word_into(e, file, LOAD_NAM_NAM9, &[weapon]),
        CHUNK_WNAM => load_word_into(e, file, LOAD_NAM_WNAM, &[weapon]),
        CHUNK_VNAM => {
            // The word is not cleared first; it is read straight from the
            // chunk.
            let level = read_chunk_u32(e, file, 0);
            let level = if level > 3 { 1 } else { level };
            e.set(this, TesObjectWeap::eSoundLevel, level);
        }
        CHUNK_NNAM => {
            with_chunk_bytes(e, file, Some(0), |e, buffer, _| {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37f0,
                    crate::magic::effect_processing::bs_string_set(
                        e,
                        crate::word_as(weapon + EMBEDDED_WEAPON_NODE),
                        crate::word_as(buffer),
                        crate::word_as(0u32)
                    )
                );
            });
        }
        CHUNK_VANM => {
            with_chunk_bytes(e, file, Some(0), |e, buffer, _| {
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37f0,
                    crate::magic::effect_processing::bs_string_set(
                        e,
                        crate::word_as(weapon + VATS_ATTACK_NAME),
                        crate::word_as(buffer),
                        crate::word_as(0u32)
                    )
                );
            });
        }
        CHUNK_EFSD => {
            let id = read_chunk_u32(e, file, 0);
            typed_call!(
                crate::forms::FAMILY,
                0x0051_f570,
                crate::forms::unplaced_a_005::weapons::set_word_218(
                    e,
                    crate::word_as(this),
                    crate::word_as(id)
                )
            );
        }
        CHUNK_CRDT => {
            let block = weapon + CRITICAL_DATA;
            typed_call!(
                crate::forms::FAMILY,
                0x0047_2890,
                crate::forms::plugin_loading::read_sized_chunk(
                    e,
                    crate::word_as(file),
                    crate::word_as(block),
                    crate::word_as(0x10u32)
                )
            );
            if typed_call!(
                crate::forms::FAMILY,
                0x0040_1680,
                crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                    e,
                    crate::word_as(file)
                )
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0053_5aa0,
                    crate::cell_refs::tesland::fn_00535aa0(e, crate::word_as(block))
                );
            }
        }
        CHUNK_VATS => {
            let block = weapon + VATS_SPECIAL_DATA;
            typed_call!(
                crate::forms::FAMILY,
                0x0047_2890,
                crate::forms::plugin_loading::read_sized_chunk(
                    e,
                    crate::word_as(file),
                    crate::word_as(block),
                    crate::word_as(0x14u32)
                )
            );
            if typed_call!(
                crate::forms::FAMILY,
                0x0040_1680,
                crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                    e,
                    crate::word_as(file)
                )
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0067_ff10,
                    crate::forms::schedule::swap_three_words(e, crate::word_as(block))
                );
            }
        }
        CHUNK_WMS1 => {
            let id = read_chunk_u32(e, file, 0);
            if typed_call!(
                crate::ai::FAMILY,
                0x0052_1630,
                crate::ai::fields::middle_high_process_get_last_hit_data(e, crate::word_as(this))
            )
            .addr()
                != 0
            {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008d_8a80,
                    crate::ai::lifecycle::middle_high_process_set_weapon_condition_stage(
                        e,
                        crate::word_as(this),
                        crate::word_as(id)
                    )
                );
            } else {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0052_1610,
                    crate::forms::unplaced_a_005::weapons::set_word_240(
                        e,
                        crate::word_as(this),
                        crate::word_as(id)
                    )
                );
            }
        }
        CHUNK_WMS2 => load_word_into(e, file, LOAD_WMS2, &[weapon]),
        _ => {
            for (id, number) in CHUNK_WNM {
                if chunk == id {
                    load_word_into(e, file, LOAD_WNM, &[weapon, number]);
                    return;
                }
            }
            for (id, number) in CHUNK_WMI {
                if chunk == id {
                    load_word_into(e, file, LOAD_WMI, &[weapon, number]);
                    return;
                }
            }
            for (path_chunk, model) in MODEL_PATH_CHUNKS {
                if chunk == path_chunk {
                    load_model_path(e, file, weapon + model);
                    return;
                }
            }
            for (texture_chunk, model) in MODEL_TEXTURE_CHUNKS {
                if chunk == texture_chunk {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0048_93e0,
                        crate::forms::components::tes_model_load_model_texture_chunk(
                            e,
                            crate::word_as(weapon + model),
                            crate::word_as(file)
                        )
                    );
                    return;
                }
            }
        }
    }
}

/// The three words at the vector `pointer`.
fn vector_words(e: &Engine, pointer: u32) -> [u32; 3] {
    [
        e.mem.u32(pointer),
        e.mem.u32(pointer + 4),
        e.mem.u32(pointer + 8),
    ]
}

/// The jump at `0x5248EE` in [`fn_00523150`] taken when the actor has no process (`[ebp-0x74]`):
/// the exe's lands on the weapon type tests (`0x524900`), and a thrown or placed weapon (types 11
/// to 13) then calls the missing process's ammo slot. JIP LN NVSE's G20 (a fix, the row
/// `NV_JIP_GAME_PATCHES`) writes the jump's byte `0x77` at `0x5248EF`, so it lands on `jmp
/// 0x5249A1`, past the block: the seam at `0x5248EF` answers whether to (any answer). Asked only
/// with no process; with the word's `FIXES` bit clear: one load, then no.
#[inline]
fn hand_held_block_skipped(e: &mut Engine) -> bool {
    e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(0x0052_48ef, &[]).is_some()
}
/// `BGSEntryPoint::HandleEntryPoint` (Xbox PDB), `cdecl` (entry point,
/// actor, item, pointer to the value).
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
/// The entry point the ammo effect chance goes through.
const ENTRY_POINT_AMMO_EFFECT_CHANCE: u32 = 0x39;
/// A random 32-bit number (`cdecl`, no arguments).
const RANDOM_INTEGER: u32 = 0x0048_7f50;
/// Virtual slot `0xe4` of the ammo's effect: whether it can be applied.
const EFFECT_CAN_APPLY_SLOT: u32 = 0xE4;
/// Virtual slot `0x190` of the player: applies a form (form, `0`, `1`).
const PLAYER_APPLY_FORM_SLOT: u32 = 0x190;
/// The `TypeDescriptor` of `TESFullName` (`.?AVTESFullName@@`) the code
/// casts the ammo effect to (the result is not used).
const TYPE_TES_FULL_NAME: u32 = 0x0118_3158;
/// A non-zero word at this offset of an actor stops the firing function.
const ACTOR_BLOCKS_FIRING_OFFSET: u32 = 0x1A0;
/// The global vector (`011a9484`) scaled by `96.0` (`float` at `0102cafc`)
/// and added to an actor's position to get the firing position.
const FIRING_OFFSET_VECTOR: u32 = 0x011a_9484;
const FIRING_OFFSET_SCALE: u32 = 0x0102_cafc;
/// Virtual slot `0x2bc` of an actor (one word): a `float` angle in `ST0`.
const ACTOR_GET_ANGLE_SLOT: u32 = 0x2BC;
/// Virtual slot `0x148` of an actor's process: the weapon item; slot
/// `0x14c`: the ammo item.
const PROCESS_WEAPON_ITEM_SLOT: u32 = 0x148;
const PROCESS_AMMO_ITEM_SLOT: u32 = 0x14c;
/// `ItemChange::HasModEffectActive_ov2` (Xbox PDB), `thiscall` (item,
/// effect).
const ITEM_HAS_MOD_EFFECT: u32 = 0x004b_da70;
/// Virtual slot `0xc` of a scene node: its `NiNode` view (`AsNode`).
const NODE_AS_NODE_SLOT: u32 = 0xC;
/// The VATS object (`011f2250`) and its getters: `00441110` is named
/// `PathingLocation::GetWorldspace` by the engine map (identical-code
/// folding), `0044ddc0` returns its mode, `009c71c0` its current action.
const VATS_OBJECT: u32 = 0x011f_2250;
/// The two actors that fire for the VATS object (`011f21e8`, `011f21ec`)
/// and the actor it acts for (`011f21f0`).
const VATS_ACTOR_A: u32 = 0x011f_21e8;
const VATS_ACTOR_B: u32 = 0x011f_21ec;
const VATS_ACTOR: u32 = 0x011f_21f0;
const VATS_FINISH_ATTACK: u32 = 0x009c_8c40;
/// A function-local static vector `(0, -5, 0)` (`011c950c`), its guard word
/// (`011c9518`, bit 0) and the `float` `-5.0` (`0102caf8`).
const SIGHT_OFFSET_VECTOR: u32 = 0x011c_950c;
const SIGHT_OFFSET_GUARD: u32 = 0x011c_9518;
const SIGHT_OFFSET_Y: u32 = 0x0102_caf8;
/// The game settings read by the firing code (names from the exe's static
/// initializers): the boolean `bLaserSights:Combat` and `bAimSights:Combat`
/// (`00408d60`, a byte) and the `float` `fGunReferenceSkill`,
/// `fGrenadeHighArcSpeedPercentage`, `fNPCMaxGunWobbleAngle`,
/// `fVATSShotBurstTime` and `fVATSShotLongBurstTime` (`00403e20`).
const SETTING_LASER_SIGHTS: u32 = 0x011c_94a0;
const SETTING_AIM_SIGHTS: u32 = 0x011c_94b0;
const SETTING_GUN_REFERENCE_SKILL: u32 = 0x011c_e23c;
const SETTING_GRENADE_HIGH_ARC_SPEED_PERCENTAGE: u32 = 0x011c_fb78;
const SETTING_NPC_MAX_GUN_WOBBLE_ANGLE: u32 = 0x011c_e034;
const SETTING_VATS_SHOT_BURST_TIME: u32 = 0x011c_f63c;
const SETTING_VATS_SHOT_LONG_BURST_TIME: u32 = 0x011c_f108;
/// The VATS fire-rate fraction accumulated across shots (`float`).
const VATS_FIRE_ACCUMULATOR: u32 = 0x011c_9508;
/// `float` and `double` constants: `1.0` (double), `2*pi`, `pi/2`,
/// `4096.0`, `1000.0` (double), `pi/180` (double) and `512.0`.
const DOUBLE_ONE: u32 = 0x0101_2070;
const TWO_PI: u32 = 0x0101_ff50;
const HALF_PI: u32 = 0x0101_ff38;
const CYLINDER_LENGTH: u32 = 0x0101_7a3c;
const DOUBLE_THOUSAND: u32 = 0x0101_7b70;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const AIM_DISTANCE: u32 = 0x0102_31a0;
const HALF: u32 = 0x0101_6248;
/// The controls manager (the word at `011dea0c` is its pointer), its
/// `Rumble` (`thiscall`: two `float`s, a duration, four zeros) and
/// `IsInMenuMode`.
const CONTROLS_MANAGER_POINTER: u32 = 0x011d_ea0c;
const IS_IN_MENU_MODE: u32 = 0x0070_2360;
/// Virtual slots of the actor's process: `0x440` (shots per trigger pull,
/// `AL`), `0x448` (one word), `0x42c` (recoil, `ST0`), `0x274` (the target
/// handle), `0x27c` (the package location).
const PROCESS_SHOT_COUNT_SLOT: u32 = 0x440;
const PROCESS_SET_SHOT_COUNT_SLOT: u32 = 0x448;
const PROCESS_RECOIL_SLOT: u32 = 0x42c;
const PROCESS_TARGET_HANDLE_SLOT: u32 = 0x274;
const PROCESS_PACKAGE_LOCATION_SLOT: u32 = 0x27c;
/// Virtual slots of the actor: `0x428` (its combat target), `0x3f0` (called
/// with the number of shots fired), `0x360` (`AL`), `0x3c8` (called with
/// the held item, a `float` and `0`), `0x1e4` (its current animation).
const ACTOR_COMBAT_TARGET_SLOT: u32 = 0x428;
const ACTOR_SHOTS_FIRED_SLOT: u32 = 0x3f0;
const ACTOR_IS_READY_TEST_SLOT: u32 = 0x360;
const ACTOR_SET_HELD_SLOT: u32 = 0x3c8;
const ACTOR_CURRENT_ANIMATION_SLOT: u32 = 0x1e4;
/// The projectile creation (`009bca60`, `cdecl`, 16 words).
const CREATE_PROJECTILE: u32 = 0x009b_ca60;
/// `cdecl` (weapon, shooter, node, is player): muzzle effects (`0083ac30`).
const FIRE_EFFECTS: u32 = 0x0083_ac30;
/// `cdecl` (actor): a `float` of the actor in `ST0` (`00646260`).
const ACTOR_GET_FIRE_FLOAT: u32 = 0x0064_6260;
/// Virtual slots of a scene node for the debug lines: find a child by name
/// (`0x9c`), attach (`0xdc`, child and a flag) and detach (`0xe8`).
const NODE_FIND_CHILD_SLOT: u32 = 0x9C;
const NODE_ATTACH_CHILD_SLOT: u32 = 0xDC;
const NODE_DETACH_CHILD_SLOT: u32 = 0xE8;

/// Where the firing function keeps the locals whose address it passes: the
/// muzzle position and aim angles, temporaries of the vector helpers, the
/// target point and aim deltas, the shot's `NiPointer`, the debug lines'
/// pointers, colour, matrix and update data.
const FIRE_MUZZLE: u32 = 0x00;
const FIRE_ANGLE_Z: u32 = 0x10;
const FIRE_ANGLE_X: u32 = 0x14;
const FIRE_ANGLE_Y: u32 = 0x18;
const FIRE_OFFSET_TEMP: u32 = 0x20;
const FIRE_SUM_TEMP: u32 = 0x30;
const FIRE_SIGHT_POINT: u32 = 0x40;
const FIRE_AMMO_CHANCE: u32 = 0x50;
const FIRE_TARGET_POINT: u32 = 0x60;
const FIRE_DELTA: u32 = 0x70;
const FIRE_PROJECTED_TEMP: u32 = 0x80;
const FIRE_AIM_DELTA: u32 = 0xA0;
const FIRE_AIM_SUM_TEMP: u32 = 0xB0;
const FIRE_SHOT_POINTER: u32 = 0xC0;
const FIRE_DEBUG_POINTER: u32 = 0xC4;
const FIRE_COLOR: u32 = 0xD0;
const FIRE_MATRIX: u32 = 0xE0;
const FIRE_UPDATE_DATA: u32 = 0x110;
const FIRE_MOD_VALUE: u32 = 0x120;
const FIRE_FRAME_SIZE: u32 = 0x130;

/// The state of one call of the firing function.
struct Fire {
    this: Ptr<TesObjectWeap>,
    reference: Ptr,
    /// The reference when it is an actor, else null.
    actor: Ptr,
    player: u32,
    is_player: bool,
    /// The actor's process (`+0x68`), or 0.
    process: u32,
    /// The process's weapon item, or 0.
    held: u32,
    /// The scene node the shot leaves from, or 0.
    node: u32,
    /// The frame holding the address-taken locals.
    frame: u32,
}

/// Stores three words at `vector`.
fn store_vector(e: &mut Engine, vector: u32, words: [u32; 3]) {
    for (index, word) in words.into_iter().enumerate() {
        e.mem.set_u32(vector + 4 * index as u32, word);
    }
}

/// The value of a boolean setting object (`00408d60`).
fn setting_flag(e: &mut Engine, setting: u32) -> bool {
    let pointer = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.u8(pointer) != 0
}

/// `NiPointer::Get` of the pointer object at `pointer`.
fn ni_pointer_get(e: &mut Engine, pointer: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer))
}

// Typed from 00523150
/// The weapon's fire function (`thiscall`, `reference` is the shooter).
/// For the player it first applies the ammo's chance-based effect. It then
/// finds where the shot leaves from (the held weapon's node for hand-held
/// weapons of types 10 to 13, else the weapon's fire node; the iron sights
/// move the player's shot to the camera), the aim angles (from the
/// reference, or towards the combat target or package location for other
/// actors), the spread (from the weapon, the actor's stat and the ammo),
/// rumbles the controller for the player, creates the projectiles
/// (`009bca60`) with the VATS bookkeeping, hands the number of shots to the
/// actor, drops a thrown weapon that has no ammo left and expels a shell
/// casing.
///
/// Not translated: the C++ exception frame of the compiled function
/// (cleanup of its `NiPointer` locals on unwinding).
pub fn fn_00523150(e: &mut Engine, this: Ptr<TesObjectWeap>, reference: Ptr) {
    if reference.is_null() {
        return;
    }
    e.with_stack(FIRE_FRAME_SIZE, |e, frame| {
        fire(e, this, reference, frame.addr());
    });
}

/// The ammo effect step: the chance goes through the ammo-effect entry
/// point, a random number from 0 to 99 is compared with it, and the effect
/// is applied to the player when it can be.
fn apply_ammo_effect(e: &mut Engine, this: Ptr<TesObjectWeap>, ammo: u32, player: u32, frame: u32) {
    let effect = typed_call!(
        crate::ai::FAMILY,
        0x0097_ae90,
        crate::ai::fields::combatactions_read_u32_at_bc(e, crate::word_as(ammo))
    )
    .into_ret()
    .u32();
    let chance = typed_call!(
        crate::pathing::FAMILY,
        0x006d_6d90,
        crate::pathing::pathfind_request_fields::crouch_height(e, crate::word_as(ammo))
    )
    .into_ret()
    .f32();
    e.mem.set_f32(frame + FIRE_AMMO_CHANCE, chance);
    e.call(
        HANDLE_ENTRY_POINT,
        &args![
            ENTRY_POINT_AMMO_EFFECT_CHANCE,
            player,
            this,
            frame + FIRE_AMMO_CHANCE
        ],
    );
    let roll = (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7f50,
        crate::forms::leveled_list::random_number(e)
    ) % 100) as f32;
    if effect == 0 {
        return;
    }
    let chance = e.mem.f32(frame + FIRE_AMMO_CHANCE);
    if (chance as f64) < roll as f64 || chance.is_nan() {
        return;
    }
    if e.vcall(effect, EFFECT_CAN_APPLY_SLOT, &[]).bool() {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(effect),
                crate::word_as(0u32),
                crate::word_as(TYPE_TES_FORM),
                crate::word_as(TYPE_TES_FULL_NAME),
                crate::word_as(0u32)
            )
        );
        e.vcall(player, PLAYER_APPLY_FORM_SLOT, &args![effect, 0u32, 1u32]);
    }
}

/// The body of the firing function.
fn fire(e: &mut Engine, this: Ptr<TesObjectWeap>, reference: Ptr, frame: u32) {
    let player: u32 = e.global(PLAYER_CHARACTER);
    let is_actor = e
        .vcall(reference.addr(), REFERENCE_IS_ACTOR_SLOT, &[])
        .bool();
    let actor = if is_actor { reference } else { Ptr::NULL };
    if actor.addr() == player {
        let ammo = current_ammo(e, this, Ptr::new(player));
        if ammo != 0 {
            apply_ammo_effect(e, this, ammo, player, frame);
        }
    }
    if !actor.is_null() && e.mem.u32(actor.addr() + ACTOR_BLOCKS_FIRING_OFFSET) != 0 {
        return;
    }
    let process = if actor.is_null() {
        0
    } else {
        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
    };
    let held = if process != 0 {
        e.vcall(process, PROCESS_WEAPON_ITEM_SLOT, &[]).u32()
    } else {
        0
    };
    let mut shot = Fire {
        this,
        reference,
        actor,
        player,
        is_player: actor.addr() == player,
        process,
        held,
        node: 0,
        frame,
    };
    fire_locate(e, &mut shot);
    let mut spread = fire_base_spread(e, &shot);
    let mut target = 0u32;
    if !shot.is_player && !shot.actor.is_null() {
        match fire_aim_at_target(e, &mut shot, &mut spread) {
            Some(found) => target = found,
            None => return,
        }
    }
    fire_rumble(e, &shot);
    fire_shots(e, &mut shot, spread, target);
}

/// Finds the shot's origin node, muzzle position and aim angles.
fn fire_locate(e: &mut Engine, shot: &mut Fire) {
    let frame = shot.frame;
    let origin = if shot.actor.is_null() {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0043_6aa0,
            crate::dispatch::refs::position(e, crate::word_as(shot.reference))
        )
        .addr()
    } else {
        let scale: f32 = e.global(FIRING_OFFSET_SCALE);
        let offset = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(FIRING_OFFSET_VECTOR),
                crate::word_as(frame + FIRE_OFFSET_TEMP),
                crate::word_as(scale)
            )
        )
        .addr();
        let position = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_6aa0,
            crate::dispatch::refs::position(e, crate::word_as(shot.reference))
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(position),
                crate::word_as(frame + FIRE_SUM_TEMP),
                crate::word_as(offset)
            )
        )
        .addr()
    };
    let words = vector_words(e, origin);
    store_vector(e, frame + FIRE_MUZZLE, words);
    let angle_x = if shot.actor.is_null() {
        let angles = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(shot.reference))
        )
        .into_ret()
        .u32();
        e.mem.f32(angles)
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x0093_1d70,
            crate::ai::movement::looking(e, crate::word_as(shot.actor))
        )
        .into_ret()
        .f32()
    };
    e.mem.set_f32(frame + FIRE_ANGLE_X, angle_x);
    let angle_z = if shot.actor.is_null() {
        let angles = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0830,
            crate::extra_data::objects::angles_of(e, crate::word_as(shot.reference))
        )
        .into_ret()
        .u32();
        e.mem.f32(angles + 8)
    } else {
        e.vcall(shot.actor.addr(), ACTOR_GET_ANGLE_SLOT, &args![0u32])
            .f32()
    };
    e.mem.set_f32(frame + FIRE_ANGLE_Z, angle_z);

    let weapon_type = typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6390,
        crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(shot.this))
    )
    .into_ret()
    .u32();
    if shot.process != 0 && (10..=13).contains(&weapon_type) {
        fire_locate_held_weapon(e, shot);
        return;
    }
    shot.node = if shot.process != 0 {
        e.vcall(shot.reference.addr(), REFERENCE_NODE_SLOT, &[])
            .u32()
    } else {
        let root = if shot.is_player {
            typed_call!(
                crate::ai::FAMILY,
                0x0095_0be0,
                crate::ai::operations::player_character_get_current_3d(
                    e,
                    crate::word_as(shot.player)
                )
            )
            .into_ret()
            .u32()
        } else {
            e.vcall(shot.reference.addr(), REFERENCE_GET_3D_SLOT, &[])
                .u32()
        };
        typed_call!(
            crate::forms::FAMILY,
            0x0052_5700,
            crate::forms::components::tes_object_weap_get_fire_node(
                e,
                crate::word_as(shot.this),
                crate::word_as(Ptr::<()>::new(root))
            )
        )
        .addr()
    };
    if shot.node != 0 {
        fire_from_node(e, shot);
    }
}

/// A hand-held weapon (types 10 to 13): the node comes from the actor's
/// process.
fn fire_locate_held_weapon(e: &mut Engine, shot: &mut Fire) {
    let frame = shot.frame;
    if shot.is_player {
        let ammo_item = e.vcall(shot.process, PROCESS_AMMO_ITEM_SLOT, &[]).u32();
        if ammo_item != 0 {
            let item = e.vcall(shot.process, PROCESS_AMMO_ITEM_SLOT, &[]).u32();
            if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item))
                .into_ret()
                .i32()
                > 1
            {
                let flag = typed_call!(
                    crate::game_update::FAMILY,
                    0x004e_af60,
                    crate::game_update::readers::third_person(e, crate::word_as(shot.player))
                )
                .into_ret()
                .u8();
                let biped = typed_call!(
                    crate::ai::FAMILY,
                    0x0095_0b00,
                    crate::ai::methods::player_character_get_biped(
                        e,
                        crate::word_as(shot.player),
                        crate::word_as(flag)
                    )
                )
                .into_ret()
                .u32();
                shot.node = e
                    .vcall(shot.process, PROCESS_GET_WEAPON_NODE_SLOT, &args![biped])
                    .u32();
                if shot.node != 0 && e.vcall(shot.node, NODE_AS_NODE_SLOT, &[]).u32() != 0 {
                    let as_node = e.vcall(shot.node, NODE_AS_NODE_SLOT, &[]).u32();
                    if typed_call!(
                        crate::multibound::FAMILY,
                        0x0045_bc00,
                        crate::multibound::getters::node_child(
                            e,
                            crate::word_as(as_node),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .u32()
                        != 0
                    {
                        let as_node = e.vcall(shot.node, NODE_AS_NODE_SLOT, &[]).u32();
                        let next = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0043_b4a0,
                            crate::dispatch::scene::child(
                                e,
                                crate::word_as(as_node),
                                crate::word_as(0u32)
                            )
                        )
                        .addr();
                        typed_call!(
                            crate::scene::FAMILY,
                            0x0045_0f90,
                            crate::scene::trees::set_app_culled(
                                e,
                                crate::word_as(next),
                                crate::word_as(1u32)
                            )
                        );
                    }
                }
            }
        }
    }
    let biped = e.vcall(shot.actor.addr(), ACTOR_GET_BIPED_SLOT, &[]).u32();
    shot.node = e
        .vcall(shot.process, PROCESS_GET_WEAPON_NODE_SLOT, &args![biped])
        .u32();
    if shot.node != 0 {
        let translation = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(shot.node))
        )
        .into_ret()
        .u32();
        let words = vector_words(e, translation);
        store_vector(e, frame + FIRE_MUZZLE, words);
    }
    if shot.is_player {
        e.inline_helper()
            .call(0x0052_4d70, &engine_core::args![shot.player]);
    }
}

/// With the fire node found: the muzzle position (moved to the camera when
/// the player aims down the sights), the aim angles from the node's
/// rotation, the debug fire-node cylinder, and the muzzle effects.
fn fire_from_node(e: &mut Engine, shot: &mut Fire) {
    let frame = shot.frame;
    let translation = typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(shot.node))
    )
    .into_ret()
    .u32();
    let words = vector_words(e, translation);
    store_vector(e, frame + FIRE_MUZZLE, words);
    let mode = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT))
        .into_ret()
        .i32();
    if mode != 4
        && shot.actor.addr() == shot.player
        && typed_call!(
            crate::ai::FAMILY,
            0x008b_bc10,
            crate::ai::actor_p6::iron_sights(e, crate::word_as(shot.player))
        )
        .into_ret()
        .bool()
    {
        let sight_model = typed_call!(
            crate::forms::FAMILY,
            0x0050_4e60,
            crate::forms::fields::member_address_at_1e8(e, crate::word_as(shot.this))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(sight_model))
        )
        .into_ret()
        .u32()
            != 0
        {
            let mut aiming = false;
            if !typed_call!(
                crate::game_update::FAMILY,
                0x004a_d030,
                crate::game_update::readers::biped_flag_2000(e, crate::word_as(shot.this))
            )
            .into_ret()
            .bool()
            {
                aiming = true;
            } else {
                let process =
                    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, shot.player));
                if process != 0 && e.vcall(process, PROCESS_WEAPON_ITEM_SLOT, &[]).u32() != 0 {
                    let item = e.vcall(process, PROCESS_WEAPON_ITEM_SLOT, &[]).u32();
                    if e.call(ITEM_HAS_MOD_EFFECT, &args![item, 0xEu32]).bool() {
                        aiming = true;
                    }
                }
            }
            let camera = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_4c90,
                crate::forms::methods::tesobjectweap_read_global(e)
            );
            if aiming && camera != 0 {
                if e.global::<u32>(SIGHT_OFFSET_GUARD) & 1 == 0 {
                    let guard: u32 = e.global(SIGHT_OFFSET_GUARD);
                    e.set_global(SIGHT_OFFSET_GUARD, guard | 1);
                    let y: f32 = e.global(SIGHT_OFFSET_Y);
                    typed_call!(
                        leaf::FAMILY,
                        0x0041_6870,
                        leaf::point3_new(e, SIGHT_OFFSET_VECTOR, 0.0f32, y, 0.0f32)
                    );
                }
                let transform = typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1130,
                    crate::forms::unplaced_members::member_68(e, crate::word_as(camera))
                )
                .into_ret()
                .u32();
                let moved = e
                    .inline_helper()
                    .call(
                        0x0052_4c40,
                        &engine_core::args![
                            transform,
                            frame + FIRE_SIGHT_POINT,
                            SIGHT_OFFSET_VECTOR
                        ],
                    )
                    .ptr::<()>();
                let words = vector_words(e, moved.addr());
                store_vector(e, frame + FIRE_MUZZLE, words);
            }
        }
    }
    let reference = shot.reference.addr();
    if reference != 0
        && reference == shot.player
        && typed_call!(
            crate::forms::FAMILY,
            0x0052_4d10,
            crate::forms::fields::tesobjectweap_read_u8_at_64b(
                e,
                crate::word_as(Ptr::<()>::new(shot.player))
            )
        )
        .into_ret()
        .u8()
            == 0
    {
        let angle = e
            .vcall(shot.player, ACTOR_GET_ANGLE_SLOT, &args![0u32])
            .f32();
        e.mem.set_f32(frame + FIRE_ANGLE_Z, angle);
        let looking = typed_call!(
            crate::ai::FAMILY,
            0x0093_1d70,
            crate::ai::movement::looking(e, crate::word_as(shot.player))
        )
        .into_ret()
        .f32();
        e.mem.set_f32(frame + FIRE_ANGLE_X, looking);
    } else {
        let rotation = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(shot.node))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_9400,
            crate::nimain::matrix3::to_euler_angles_zxy(
                e,
                crate::word_as(rotation),
                crate::word_as(frame + FIRE_ANGLE_Z),
                crate::word_as(frame + FIRE_ANGLE_X),
                crate::word_as(frame + FIRE_ANGLE_Y)
            )
        );
    }
    if setting_flag(e, SETTING_LASER_SIGHTS) {
        fire_debug_cylinder(e, shot);
    }
    engine_core::typed_call!(
        crate::audio::FAMILY,
        0x0083_ac30,
        crate::audio::impactmixer::fn_0083ac30(
            e,
            crate::word_as(shot.this),
            crate::word_as(shot.reference),
            crate::word_as(shot.node),
            crate::word_as(shot.is_player as u32)
        )
    );
}

/// The debug line along the fire node: finds or creates a red cylinder
/// named by `011c621c` under the node's parent and attaches it.
fn fire_debug_cylinder(e: &mut Engine, shot: &Fire) {
    let frame = shot.frame;
    let pointer = frame + FIRE_DEBUG_POINTER;
    let mut parent = e.vcall(shot.node, NODE_AS_NODE_SLOT, &[]).u32();
    if parent == 0 {
        let node_parent = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(shot.node))
        )
        .into_ret()
        .u32();
        parent = e.vcall(node_parent, NODE_AS_NODE_SLOT, &[]).u32();
    }
    if parent == 0 {
        return;
    }
    let name = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_4cb0,
        crate::forms::fields::tesobjectweap_read_global_u32_1(e)
    );
    let existing = e.vcall(parent, NODE_FIND_CHILD_SLOT, &args![name]).u32();
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(pointer),
            crate::word_as(existing)
        )
    );
    if ni_pointer_get(e, pointer) == 0 {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(frame + FIRE_COLOR),
                crate::word_as(1.0f32),
                crate::word_as(0.0f32),
                crate::word_as(0.0f32),
                crate::word_as(1.0f32)
            )
        );
        let length: f32 = e.global(CYLINDER_LENGTH);
        let cylinder = typed_call!(
            crate::geometry::FAMILY,
            0x00c5_84a0,
            crate::geometry::test_objects::cylinder(
                e,
                crate::word_as(1.0f32),
                crate::word_as(1.0f32),
                crate::word_as(length),
                crate::word_as(10u32),
                crate::word_as(10u32),
                crate::word_as(frame + FIRE_COLOR)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(pointer),
                crate::word_as(cylinder)
            )
        );
        let name = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_4cb0,
            crate::forms::fields::tesobjectweap_read_global_u32_1(e)
        );
        let object = ni_pointer_get(e, pointer);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(e, crate::word_as(object), crate::word_as(name))
        );
        let angle: f32 = e.global(HALF_PI);
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0052_4ac0,
                crate::forms::impact_records::nimatrix3_make_x_rotation(
                    e,
                    crate::word_as(Ptr::<()>::new(frame + FIRE_MATRIX)),
                    crate::word_as(angle)
                )
            );
        };
        let object = ni_pointer_get(e, pointer);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(object),
                crate::word_as(frame + FIRE_MATRIX)
            )
        );
        let object = ni_pointer_get(e, pointer);
        typed_call!(
            crate::forms::FAMILY,
            0x004b_6e90,
            crate::forms::impact_records::add_no_lighting_property_recurse(
                e,
                crate::word_as(object)
            )
        );
        let object = ni_pointer_get(e, pointer);
        typed_call!(
            crate::shader::FAMILY,
            0x00b5_7e30,
            crate::shader::manager::prepare_object(
                e,
                crate::word_as(object),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        let object = ni_pointer_get(e, pointer);
        e.vcall(parent, NODE_ATTACH_CHILD_SLOT, &args![object, 1u32]);
        let object = ni_pointer_get(e, pointer);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(object))
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(frame + FIRE_UPDATE_DATA),
                crate::word_as(0.0f32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        let object = ni_pointer_get(e, pointer);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(
                e,
                crate::word_as(object),
                crate::word_as(frame + FIRE_UPDATE_DATA)
            )
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(pointer))
    );
}

/// The spread from the weapon: the actor's stat (a setting without an
/// actor) and the weapon's two spread values (reduced by mod effect 3 when
/// the weapon item has it), converted to radians, then adjusted by the
/// ammo.
fn fire_base_spread(e: &mut Engine, shot: &Fire) -> f32 {
    let stat = if shot.actor.is_null() {
        let pointer = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(
                e,
                crate::word_as(SETTING_GUN_REFERENCE_SKILL)
            )
        )
        .into_ret()
        .u32();
        e.mem.f32(pointer)
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x008b_0dd0,
            crate::ai::actor_reactions::gun_skill(
                e,
                crate::word_as(shot.actor),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .f32()
    };
    let mut use_mod = false;
    if !shot.actor.is_null()
        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, shot.actor)) != 0
        && shot.held != 0
        && e.call(ITEM_HAS_MOD_EFFECT, &args![shot.held, 3u32]).bool()
    {
        use_mod = true;
    }
    let minimum = e
        .inline_helper()
        .call(0x0052_4b80, &args![shot.this, use_mod])
        .f32();
    let range = e
        .inline_helper()
        .call(0x0052_4be0, &args![shot.this, use_mod])
        .f32();
    let radians: f64 = e.global(DEGREES_TO_RADIANS);
    let mut spread = ((x87_step(range as f64) * stat as f64 + minimum as f64) * radians).single();
    if !shot.actor.is_null()
        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, shot.actor)) != 0
    {
        let ammo = current_ammo(e, shot.this, shot.actor);
        let word = if ammo != 0 {
            let ammo = current_ammo(e, shot.this, shot.actor);
            typed_call!(
                crate::ai::FAMILY,
                0x0092_3000,
                crate::ai::actor_step::member_at_d4(e, crate::word_as(ammo))
            )
            .into_ret()
            .u32()
        } else {
            0
        };
        spread = typed_call!(
            crate::forms::FAMILY,
            0x0059_a030,
            crate::forms::media::ammo_effects_apply(
                e,
                crate::word_as(3u32),
                crate::word_as(word),
                crate::word_as(spread)
            )
        )
        .into_ret()
        .f32();
    }
    spread
}

/// For an actor other than the player: aims at the combat target (or the
/// package location when it has none) and adds the actor's stat and recoil
/// to the spread. Returns the combat target, or `None` when the function
/// ends here (a target without a firing point).
fn fire_aim_at_target(e: &mut Engine, shot: &mut Fire, spread: &mut f32) -> Option<u32> {
    let frame = shot.frame;
    let target = e
        .vcall(shot.actor.addr(), ACTOR_COMBAT_TARGET_SLOT, &[])
        .u32();
    if target != 0 {
        let has_point = typed_call!(
            crate::ai::FAMILY,
            0x0098_07f0,
            crate::ai::methods::combatcontroller_get_p_action_procedure(
                e,
                crate::word_as(target),
                crate::word_as(frame + FIRE_TARGET_POINT),
                crate::word_as(frame + FIRE_MUZZLE)
            )
        )
        .into_ret()
        .bool();
        if !has_point {
            if typed_call!(
                crate::forms::FAMILY,
                0x004c_0bf0,
                crate::forms::operations::inventorychanges_test_in_order(
                    e,
                    crate::word_as(shot.this)
                )
            )
            .into_ret()
            .bool()
            {
                let animation = e
                    .vcall(shot.actor.addr(), ACTOR_CURRENT_ANIMATION_SLOT, &[])
                    .u32();
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_94f0,
                    crate::animation::clear::blend_out(
                        e,
                        crate::word_as(animation),
                        crate::word_as(4u32),
                        crate::word_as(0u32)
                    )
                );
            }
            return None;
        }
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(frame + FIRE_TARGET_POINT),
                crate::word_as(frame + FIRE_DELTA),
                crate::word_as(frame + FIRE_MUZZLE)
            )
        );
        fire_angles_from_delta(e, frame, FIRE_DELTA);
        if setting_flag(e, SETTING_AIM_SIGHTS) {
            fire_debug_box(e, shot);
        }
    } else if shot.process != 0 {
        fire_aim_at_package(e, shot)?;
    }
    // Seam (JIP's H19, its gun wobble at `0x524014`, up to `0x524072`): words: the actor, the spread
    // so far (`f32` bits); an answer is the new spread (`f32` bits), the steps below passed over.
    if let Some(bits) = e.site(0x0052_4014, &[shot.actor.addr(), spread.to_bits()]) {
        *spread = f32::from_bits(bits);
        return Some(target);
    }
    // The actor's second stat widens the spread; the process adds recoil.
    let stat = typed_call!(
        crate::ai::FAMILY,
        0x008b_0dd0,
        crate::ai::actor_reactions::gun_skill(e, crate::word_as(shot.actor), crate::word_as(2u32))
    )
    .into_ret()
    .f32();
    // Seam (JohnnyGuitar's NPCAccuracy, its call detour at `0x524019`): words: the actor, the mode
    // (2), the stat the call answered (`f32` bits); an answer is the stat to use.
    let stat = e
        .site(0x0052_4019, &[shot.actor.addr(), 2, stat.to_bits()])
        .map_or(stat, f32::from_bits);
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(
            e,
            crate::word_as(SETTING_NPC_MAX_GUN_WOBBLE_ANGLE)
        )
    )
    .into_ret()
    .u32();
    let setting = e.mem.f32(setting);
    let radians: f64 = e.global(DEGREES_TO_RADIANS);
    *spread =
        ((x87_step(stat as f64) * setting as f64) * radians + x87_step(*spread as f64)).single();
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, shot.actor));
    let recoil = e.vcall(process, PROCESS_RECOIL_SLOT, &[]).f32();
    *spread = (x87_step(*spread as f64) + recoil as f64).single();
    Some(target)
}

/// Aim angles from the vector at `frame + vector`: the Z angle, and minus
/// the arc sine of its `z` over its length for the X angle.
fn fire_angles_from_delta(e: &mut Engine, frame: u32, vector: u32) {
    let angle_z = typed_call!(
        crate::forms::FAMILY,
        0x004b_1550,
        crate::forms::component_queries::get_unclamped_z_angle_from_vector(
            e,
            crate::word_as(frame + vector)
        )
    )
    .into_ret()
    .f32();
    e.mem.set_f32(frame + FIRE_ANGLE_Z, angle_z);
    let length = typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(frame + vector))
    )
    .into_ret()
    .f64();
    let z = e.mem.f32(frame + vector + 8);
    let ratio = (z as f64 / length) as f32;
    let arc = typed_call!(
        crate::forms::FAMILY,
        0x004b_54c0,
        crate::forms::inventory_updates::ni_a_sin(e, crate::word_as(ratio))
    )
    .into_ret()
    .f64();
    e.mem.set_f32(frame + FIRE_ANGLE_X, (-arc) as f32);
}

/// The debug box from the muzzle to the target point (a green box with the
/// name of `011c6220`, replacing the previous one) under the actor's
/// holder.
fn fire_debug_box(e: &mut Engine, shot: &Fire) {
    let frame = shot.frame;
    let pointer = frame + FIRE_DEBUG_POINTER;
    let word = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(shot.actor))
    )
    .into_ret()
    .u32();
    let holder = typed_call!(
        crate::dispatch::FAMILY,
        0x0052_4cf0,
        crate::dispatch::forward::tesobjectweap_forward(e, crate::word_as(Ptr::<()>::new(word)))
    )
    .into_ret()
    .u32();
    if holder == 0 {
        return;
    }
    let name = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_4cc0,
        crate::forms::fields::tesobjectweap_read_global_u32_2(e)
    );
    let existing = e.vcall(holder, NODE_FIND_CHILD_SLOT, &args![name]).u32();
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(pointer),
            crate::word_as(existing)
        )
    );
    if ni_pointer_get(e, pointer) != 0 {
        let object = ni_pointer_get(e, pointer);
        let parent = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(object))
        )
        .into_ret()
        .u32();
        let object = ni_pointer_get(e, pointer);
        e.vcall(parent, NODE_DETACH_CHILD_SLOT, &args![object]);
    }
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(frame + FIRE_COLOR),
            crate::word_as(0.0f32),
            crate::word_as(1.0f32),
            crate::word_as(0.0f32),
            crate::word_as(1.0f32)
        )
    );
    let half: f32 = e.global(HALF);
    let line = typed_call!(
        crate::geometry::FAMILY,
        0x00c5_5d50,
        crate::geometry::test_objects::oriented_box(
            e,
            crate::word_as(frame + FIRE_MUZZLE),
            crate::word_as(frame + FIRE_TARGET_POINT),
            crate::word_as(half),
            crate::word_as(half),
            crate::word_as(half),
            crate::word_as(half),
            crate::word_as(frame + FIRE_COLOR),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(pointer), crate::word_as(line))
    );
    let name = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_4cc0,
        crate::forms::fields::tesobjectweap_read_global_u32_2(e)
    );
    let object = ni_pointer_get(e, pointer);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_b950,
        crate::nimain::object_net::set_name(e, crate::word_as(object), crate::word_as(name))
    );
    let object = ni_pointer_get(e, pointer);
    e.vcall(holder, NODE_ATTACH_CHILD_SLOT, &args![object, 1u32]);
    let object = ni_pointer_get(e, pointer);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(object))
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0043_d410,
        crate::game_update::frame::update_data_new(
            e,
            crate::word_as(frame + FIRE_UPDATE_DATA),
            crate::word_as(0.0f32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let object = ni_pointer_get(e, pointer);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_9c60,
        crate::scene::walk::update(
            e,
            crate::word_as(object),
            crate::word_as(frame + FIRE_UPDATE_DATA)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(pointer))
    );
}

/// Aiming without a combat target: the actor's package location, when its
/// type is `0x10` and the target handle resolves, gives the point to aim at
/// (the projected point for the weapon's projectile, else the target's
/// firing location); a location that is the package's own reference aims a
/// fixed distance along the actor's heading. Returns `None` when the handle
/// does not resolve (the function ends).
fn fire_aim_at_package(e: &mut Engine, shot: &mut Fire) -> Option<()> {
    let frame = shot.frame;
    let process = shot.process;
    if e.vcall(process, PROCESS_PACKAGE_LOCATION_SLOT, &[]).u32() == 0 {
        return Some(());
    }
    let location = e.vcall(process, PROCESS_PACKAGE_LOCATION_SLOT, &[]).u32();
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x0041_ca90,
        crate::ai_queries::queries::package_type(e, crate::word_as(location))
    )
    .into_ret()
    .u32()
        != 0x10
    {
        return Some(());
    }
    let handle = e.vcall(process, PROCESS_TARGET_HANDLE_SLOT, &[]).u32();
    if handle == 0 {
        return Some(());
    }
    let resolved = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, handle));
    if resolved == 0 {
        return None;
    }
    let projectile = e.call(GET_PROJECTILE, &args![shot.this, 0u32]).u32();
    let point = if projectile == 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x009a_8600,
            crate::ai::combat_utilities::projection::get_target_firing_location(
                e,
                crate::word_as(frame + FIRE_PROJECTED_TEMP),
                crate::word_as(resolved),
                crate::word_as(1u32)
            )
        )
        .addr()
    } else {
        let flag = false;
        let scale = if flag {
            let pointer = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(
                    e,
                    crate::word_as(SETTING_GRENADE_HIGH_ARC_SPEED_PERCENTAGE)
                )
            )
            .into_ret()
            .u32();
            e.mem.f32(pointer)
        } else {
            1.0f32
        };
        let speed = typed_call!(
            crate::pathing::FAMILY,
            0x0069_ef80,
            crate::pathing::search::request_radius(e, crate::word_as(projectile))
        )
        .into_ret()
        .f64();
        let speed = (speed * scale as f64) as f32;
        typed_call!(
            crate::ai::FAMILY,
            0x009a_8bf0,
            crate::ai::combat_utilities::projection::get_projected_point_for_target(
                e,
                crate::word_as(frame + FIRE_PROJECTED_TEMP),
                crate::word_as(shot.actor),
                crate::word_as(resolved),
                crate::word_as(0u32),
                crate::word_as(projectile),
                crate::word_as(speed),
                crate::word_as(flag as u32)
            )
        )
        .addr()
    };
    let words = vector_words(e, point);
    store_vector(e, frame + FIRE_TARGET_POINT, words);
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(frame + FIRE_TARGET_POINT),
            crate::word_as(frame + FIRE_AIM_DELTA),
            crate::word_as(frame + FIRE_MUZZLE)
        )
    );
    let location = e.vcall(process, PROCESS_PACKAGE_LOCATION_SLOT, &[]).u32();
    let reference = typed_call!(
        crate::forms::FAMILY,
        0x0067_6140,
        crate::forms::package_place::location_reference(
            e,
            crate::word_as(location),
            crate::word_as(shot.actor)
        )
    )
    .into_ret()
    .u32();
    if reference == resolved {
        e.mem.set_f32(frame + FIRE_AIM_DELTA + 8, 0.0);
        let heading = e
            .vcall(shot.actor.addr(), ACTOR_GET_ANGLE_SLOT, &args![0u32])
            .f32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_69a0,
            crate::extra_data::records::sincos(
                e,
                crate::word_as(heading),
                crate::word_as(frame + FIRE_AIM_DELTA),
                crate::word_as(frame + FIRE_AIM_DELTA + 4)
            )
        );
        let distance: f32 = e.global(AIM_DISTANCE);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9180,
            crate::pathing::point::scale_by(
                e,
                crate::word_as(frame + FIRE_AIM_DELTA),
                crate::word_as(distance)
            )
        );
        let sum = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(frame + FIRE_MUZZLE),
                crate::word_as(frame + FIRE_AIM_SUM_TEMP),
                crate::word_as(frame + FIRE_AIM_DELTA)
            )
        )
        .addr();
        let words = vector_words(e, sum);
        store_vector(e, frame + FIRE_TARGET_POINT, words);
    }
    fire_angles_from_delta(e, frame, FIRE_AIM_DELTA);
    Some(())
}

/// Rumbles the controller for the player's shot (two strengths) when the
/// shooter is the player holding a weapon item or the ammo is a Rock-It
/// launcher's, outside menu mode.
fn fire_rumble(e: &mut Engine, shot: &Fire) {
    let by_player = shot.reference.addr() == shot.player
        && shot.process != 0
        && e.vcall(shot.process, PROCESS_AMMO_ITEM_SLOT, &[]).u32() != 0;
    let launcher = by_player
        || typed_call!(
            crate::forms::FAMILY,
            0x0047_4a80,
            crate::forms::bgsammoform::bgs_ammo_form_is_rock_it_launcher(
                e,
                crate::word_as(shot.this.addr() + AMMO_FORM)
            )
        )
        .into_ret()
        .bool();
    if !(by_player || launcher) || e.call(IS_IN_MENU_MODE, &[]).bool() {
        return;
    }
    let manager_word: u32 = e.global(CONTROLS_MANAGER_POINTER);
    let controls = typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(manager_word))
    )
    .into_ret()
    .u32();
    let zero: f64 = e.global(ZERO);
    if typed_call!(
        crate::magic::FAMILY,
        0x0081_33b0,
        crate::magic::magic_bolt_projectile::fn_008133b0(e, crate::word_as(shot.this))
    )
    .into_ret()
    .f64()
        > zero
    {
        let strength = typed_call!(
            crate::magic::FAMILY,
            0x0081_33b0,
            crate::magic::magic_bolt_projectile::fn_008133b0(e, crate::word_as(shot.this))
        )
        .into_ret()
        .f64();
        let scale: f64 = e.global(DOUBLE_THOUSAND);
        let duration = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, strength * scale)
        )
        .into_ret()
        .u32();
        let first = typed_call!(
            crate::magic::FAMILY,
            0x0082_1680,
            crate::magic::fields::magicshaderhiteffect_read_f32_at_140(
                e,
                crate::word_as(shot.this)
            )
        )
        .into_ret()
        .f32();
        let second = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7470,
            crate::cell_refs::refr_ownership::base_scale(e, crate::word_as(shot.this))
        )
        .into_ret()
        .f32();
        typed_call!(
            crate::bs_core::FAMILY,
            0x00a2_55b0,
            crate::bs_core::xcontrols::controls_rumble(
                e,
                crate::word_as(controls),
                crate::word_as(second),
                crate::word_as(first),
                crate::word_as(duration),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
    if typed_call!(
        crate::magic::FAMILY,
        0x0081_33b0,
        crate::magic::magic_bolt_projectile::fn_008133b0(e, crate::word_as(shot.this))
    )
    .into_ret()
    .f64()
        > zero
    {
        let half: f32 = e.global(HALF);
        typed_call!(
            crate::bs_core::FAMILY,
            0x00a2_55b0,
            crate::bs_core::xcontrols::controls_rumble(
                e,
                crate::word_as(controls),
                crate::word_as(half),
                crate::word_as(1.0f32),
                crate::word_as(0x14Au32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
}

/// The VATS action record the firing code updates: byte `+8` is the number
/// of normal shots left, byte `+9` the number of action-point shots left,
/// the word at `+0` the action and the word at `+0xC` a target handle.
const VATS_ACTION_SHOTS: u32 = 8;
const VATS_ACTION_AP_SHOTS: u32 = 9;
const VATS_ACTION_TARGET: u32 = 0xC;

/// Whether the action word of the VATS action is an attack action.
fn vats_action_is_attack(e: &mut Engine, vats_action: u32) -> bool {
    let action = e.mem.u32(vats_action);
    typed_call!(
        crate::forms::FAMILY,
        0x0066_dde0,
        crate::forms::actionpoints::action_points_is_attack_action(e, crate::word_as(action))
    )
    .into_ret()
    .bool()
}

/// Whether the VATS action has shots left and its action is an attack.
fn vats_attack_pending(e: &mut Engine, vats_action: u32) -> bool {
    if vats_action == 0 {
        return false;
    }
    if e.mem.u8(vats_action + VATS_ACTION_SHOTS) == 0
        && e.mem.u8(vats_action + VATS_ACTION_AP_SHOTS) == 0
    {
        return false;
    }
    vats_action_is_attack(e, vats_action)
}

/// What the firing function keeps between the shots of one pull of the
/// trigger.
struct Shots {
    /// The VATS action being fired, or 0.
    vats_action: u32,
    /// Whether the actor's package uses the weapon with the package data's
    /// flag (`[ebp-0x15]`), and the data's own flag (`[ebp-0x4d]`).
    package_flag: bool,
    use_weapon_flag: bool,
    /// The target handle (`[ebp-0x28]`) handed to the projectile.
    target_handle: u32,
    /// Whether the weapon item has mod effect `0xC`.
    has_spread_mod: bool,
}

/// Creates the projectiles of one shot and the VATS bookkeeping after each;
/// returns the last projectile.
fn fire_one_shot(
    e: &mut Engine,
    shot: &Fire,
    state: &Shots,
    spread: f32,
    target: u32,
    ap_shot: bool,
) -> u32 {
    let frame = shot.frame;
    let mut first_projectile = true;
    let mut projectile = 0u32;
    let mut count = e
        .call(
            0x0052_5b20,
            &args![shot.this, state.has_spread_mod, false, shot.actor],
        )
        .u8();
    while count != 0 {
        let mut angle_x = e.mem.f32(frame + FIRE_ANGLE_X);
        let mut angle_z = e.mem.f32(frame + FIRE_ANGLE_Z);
        let mut offset_x = 0.0f32;
        let mut offset_z = 0.0f32;
        if !state.package_flag {
            let radius = typed_call!(
                crate::forms::FAMILY,
                0x0047_6b70,
                crate::forms::operations::random_float(
                    e,
                    crate::word_as(0.0f32),
                    crate::word_as(spread)
                )
            )
            .into_ret()
            .f32();
            let two_pi: f32 = e.global(TWO_PI);
            let around = typed_call!(
                crate::forms::FAMILY,
                0x0047_6b70,
                crate::forms::operations::random_float(
                    e,
                    crate::word_as(0.0f32),
                    crate::word_as(two_pi)
                )
            )
            .into_ret()
            .f32();
            offset_x = (typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_44b0,
                crate::cell_refs::operations::teswater_query_3(e, crate::word_as(around))
            )
            .into_ret()
            .f64()
                * radius as f64) as f32;
            offset_z = (typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_4470,
                crate::cell_refs::operations::teswater_query_2(e, crate::word_as(around))
            )
            .into_ret()
            .f64()
                * radius as f64) as f32;
            angle_x = (angle_x as f64 + offset_x as f64) as f32;
            angle_z = (angle_z as f64 + offset_z as f64) as f32;
        }
        let shooter = if e
            .vcall(shot.reference.addr(), REFERENCE_IS_ACTOR_SLOT, &[])
            .bool()
        {
            shot.reference
        } else {
            Ptr::NULL
        };
        let skips_ap = state.use_weapon_flag || ap_shot;
        let pointer = ni_pointer_get(e, frame + FIRE_SHOT_POINTER);
        let muzzle = vector_words(e, frame + FIRE_MUZZLE);
        let kind = e.call(GET_PROJECTILE, &args![shot.this, shooter]).u32();
        projectile = e
            .call(
                CREATE_PROJECTILE,
                &args![
                    kind,
                    shot.reference,
                    target,
                    shot.this,
                    muzzle[0],
                    muzzle[1],
                    muzzle[2],
                    angle_z,
                    angle_x,
                    pointer,
                    state.target_handle,
                    state.package_flag as u32,
                    skips_ap as u32,
                    offset_z,
                    offset_x,
                    0u32
                ],
            )
            .u32();
        let vats_action = state.vats_action;
        if vats_action != 0
            && (e.mem.u8(vats_action + VATS_ACTION_SHOTS) != 0
                || e.mem.u8(vats_action + VATS_ACTION_AP_SHOTS) != 0)
            && vats_action_is_attack(e, vats_action)
            && !ap_shot
            && (!typed_call!(
                crate::forms::FAMILY,
                0x0052_4b40,
                crate::forms::operations::tesobjectweap_address_of_data(
                    e,
                    crate::word_as(shot.this)
                )
            )
            .into_ret()
            .bool()
                || (typed_call!(
                    crate::pathing::FAMILY,
                    0x0044_1110,
                    crate::pathing::location::world_space(e, crate::word_as(VATS_OBJECT))
                )
                .into_ret()
                .u32()
                    == 0
                    && typed_call!(
                        crate::forms::FAMILY,
                        0x0052_4b40,
                        crate::forms::operations::tesobjectweap_address_of_data(
                            e,
                            crate::word_as(shot.this)
                        )
                    )
                    .into_ret()
                    .bool()))
        {
            typed_call!(
                crate::ai::FAMILY,
                0x009c_8b90,
                crate::ai::combat_behavior::vats_update_p_camera(
                    e,
                    crate::word_as(VATS_OBJECT),
                    crate::word_as(projectile)
                )
            );
        }
        if first_projectile {
            first_projectile = false;
        } else {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0081_26e0,
                crate::dispatch::lifecycle::set_field_140(
                    e,
                    crate::word_as(projectile),
                    crate::word_as(0u32)
                )
            );
        }
        count = count.wrapping_sub(1);
    }
    projectile
}

/// The shots of one pull of the trigger and what follows them: the
/// projectiles with their VATS bookkeeping, the player's shot counter, the
/// actor's shots-fired call, dropping a hand-held weapon that has run out,
/// the aim of a held ranged weapon, and the shell casing.
fn fire_shots(e: &mut Engine, shot: &mut Fire, mut spread: f32, target: u32) {
    let frame = shot.frame;
    let mut shots: u8 = if shot.process != 0 {
        e.vcall(shot.process, PROCESS_SHOT_COUNT_SLOT, &[]).u8()
    } else {
        1
    };
    let mut state = Shots {
        vats_action: 0,
        package_flag: false,
        use_weapon_flag: false,
        target_handle: 0,
        has_spread_mod: false,
    };
    if shot.held != 0 {
        state.has_spread_mod = e
            .call(ITEM_HAS_MOD_EFFECT, &args![shot.held, 0xCu32])
            .bool();
    }
    if state.has_spread_mod {
        let effect = typed_call!(
            crate::forms::FAMILY,
            0x004b_cf60,
            crate::forms::inventory_updates::tes_object_weap_get_mod_effect_value(
                e,
                crate::word_as(shot.this),
                crate::word_as(0xCu32),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .f64();
        spread = (x87_step(effect) * spread as f64).single();
    }
    let per_pull = e
        .call(0x0052_5b20, &args![shot.this, false, false, shot.actor])
        .u8();
    let total = per_pull as i32 * (shots as i8 as i32);
    let mut fired = 0i32;
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(frame + FIRE_SHOT_POINTER),
            crate::word_as(0u32)
        )
    );
    let vats_actor: u32 = e.global(VATS_ACTOR);
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS_OBJECT))
        .into_ret()
        .i32()
        == 4
        && shot.actor.addr() == vats_actor
    {
        state.vats_action = typed_call!(
            crate::ai::FAMILY,
            0x009c_71c0,
            crate::ai::components::vats_get_current_action(e, crate::word_as(VATS_OBJECT))
        )
        .into_ret()
        .u32();
    }
    let package = if shot.actor.is_null() {
        0
    } else {
        typed_call!(
            crate::ai_queries::FAMILY,
            0x0093_44a0,
            crate::ai_queries::queries::current_package(e, crate::word_as(shot.actor))
        )
        .into_ret()
        .u32()
    };
    if package != 0 {
        let data = typed_call!(
            crate::forms::FAMILY,
            0x0067_58f0,
            crate::forms::package::use_weapon_data_held(e, crate::word_as(package))
        )
        .into_ret()
        .u32();
        if data != 0 {
            state.package_flag = typed_call!(
                crate::extra_data::FAMILY,
                0x0042_4940,
                crate::extra_data::classes::byte_at_c(e, crate::word_as(data))
            )
            .into_ret()
            .bool();
            state.use_weapon_flag = typed_call!(
                crate::forms::FAMILY,
                0x0052_4cd0,
                crate::forms::fields::tesobjectweap_read_u8_at_d(
                    e,
                    crate::word_as(Ptr::<()>::new(data))
                )
            )
            .into_ret()
            .u8()
                != 0;
        }
    }
    let vats_action = state.vats_action;
    let mut attack_ap = false;
    if vats_action != 0 && e.mem.u8(vats_action + VATS_ACTION_AP_SHOTS) != 0 {
        let action = e.mem.u32(vats_action);
        if typed_call!(
            crate::forms::FAMILY,
            0x0066_dde0,
            crate::forms::actionpoints::action_points_is_attack_action(e, crate::word_as(action))
        )
        .into_ret()
        .bool()
        {
            attack_ap = true;
        }
    }
    if !shot.actor.is_null() && shot.process != 0 {
        e.vcall(
            shot.process,
            PROCESS_SET_SHOT_COUNT_SLOT,
            &args![total as u32],
        );
    }
    let mut vats_actor_shot = false;
    if vats_action != 0 && !shot.actor.is_null() {
        let a: u32 = e.global(VATS_ACTOR_A);
        let b: u32 = e.global(VATS_ACTOR_B);
        if shot.actor.addr() == a || shot.actor.addr() == b {
            vats_actor_shot = true;
            state.package_flag = true;
            state.target_handle = e.mem.u32(vats_action + VATS_ACTION_TARGET);
        }
    }
    if state.package_flag && !vats_actor_shot {
        let handle = e.vcall(shot.process, PROCESS_TARGET_HANDLE_SLOT, &[]).u32();
        if handle != 0 && e.vcall(handle, 8, &[]).u32() == 0x10 {
            state.target_handle =
                typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, handle));
        }
    }

    while shots != 0 {
        let ap_shot = attack_ap && {
            let accumulator: f32 = e.global(VATS_FIRE_ACCUMULATOR);
            let zero: f64 = e.global(ZERO);
            ((accumulator as f64) < zero && e.mem.u8(vats_action + VATS_ACTION_AP_SHOTS) > 0)
                || e.mem.u8(vats_action + VATS_ACTION_SHOTS) == 0
        };
        let projectile = fire_one_shot(e, shot, &state, spread, target, ap_shot);
        if !ap_shot {
            fired += 1;
        }
        if vats_attack_pending(e, vats_action) {
            fire_vats_cost(e, shot, vats_action, ap_shot, projectile);
        }
        shots = shots.wrapping_sub(1);
    }

    fire_after_shots(e, shot, fired);
}

/// After a VATS shot: takes the shot from the action's counters, adds the
/// fire-rate fraction of the settings to the accumulator (dropping a whole
/// one), and finishes the attack when the last normal shot is gone.
fn fire_vats_cost(e: &mut Engine, shot: &Fire, vats_action: u32, ap_shot: bool, projectile: u32) {
    let ap_shots = e.mem.u8(vats_action + VATS_ACTION_AP_SHOTS);
    if ap_shot && ap_shots != 0 {
        e.mem
            .set_u8(vats_action + VATS_ACTION_AP_SHOTS, ap_shots - 1);
    } else {
        let cost = (typed_call!(
            crate::game_update::FAMILY,
            0x0052_4b60,
            crate::game_update::readers::ammo_per_shot(e, crate::word_as(shot.this))
        )
        .into_ret()
        .u8() as i32)
            .max(1);
        let left = e.mem.u8(vats_action + VATS_ACTION_SHOTS) as i32;
        e.mem
            .set_u8(vats_action + VATS_ACTION_SHOTS, (left - cost) as u8);
    }
    let numerator = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SETTING_VATS_SHOT_BURST_TIME))
    )
    .into_ret()
    .u32();
    let rate_b = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(
            e,
            crate::word_as(SETTING_VATS_SHOT_LONG_BURST_TIME)
        )
    )
    .into_ret()
    .u32();
    let rate_b = e.mem.f32(rate_b);
    let rate_a = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SETTING_VATS_SHOT_BURST_TIME))
    )
    .into_ret()
    .u32();
    let rate_a = e.mem.f32(rate_a);
    let divisor = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(rate_a), crate::word_as(rate_b))
    )
    .into_ret()
    .f64();
    let step = (e.mem.f32(numerator) as f64 / divisor) as f32;
    let accumulator: f32 = e.global(VATS_FIRE_ACCUMULATOR);
    let accumulator = (accumulator as f64 + step as f64) as f32;
    e.set_global(VATS_FIRE_ACCUMULATOR, accumulator);
    if step as f64 <= accumulator as f64 {
        let one: f64 = e.global(DOUBLE_ONE);
        e.set_global(VATS_FIRE_ACCUMULATOR, (accumulator as f64 - one) as f32);
    }
    if !ap_shot && e.mem.u8(vats_action + VATS_ACTION_SHOTS) == 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009c_8c40,
            crate::ai::vats::fn_009c8c40(
                e,
                crate::word_as(VATS_OBJECT),
                crate::word_as(projectile)
            )
        );
    }
}

/// The end of the firing function, after the shots: the player's shot
/// counter (when the weapon item has mod effect 5), the actor's
/// shots-fired call, the hand-held weapon that has run out of ammo, the
/// aim of a held ranged weapon and the shell casing.
fn fire_after_shots(e: &mut Engine, shot: &mut Fire, fired: i32) {
    let frame = shot.frame;
    if !shot.actor.is_null() {
        let mut adjust = 0i32;
        if shot.actor.addr() == shot.player {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, shot.player));
            if process != 0 && e.vcall(process, PROCESS_WEAPON_ITEM_SLOT, &[]).u32() != 0 {
                e.mem.set_f32(frame + FIRE_MOD_VALUE, 0.0);
                let item = e.vcall(process, PROCESS_WEAPON_ITEM_SLOT, &[]).u32();
                if typed_call!(
                    crate::forms::FAMILY,
                    0x004b_d8d0,
                    crate::forms::component_queries::item_change_has_mod_effect_active(
                        e,
                        crate::word_as(item),
                        crate::word_as(5u32),
                        crate::word_as(frame + FIRE_MOD_VALUE)
                    )
                )
                .into_ret()
                .bool()
                {
                    let counter = typed_call!(
                        crate::forms::FAMILY,
                        0x0052_4d50,
                        crate::forms::fields::tesobjectweap_read_u8_at_1f8(
                            e,
                            crate::word_as(Ptr::<()>::new(shot.player))
                        )
                    )
                    .into_ret()
                    .u8() as i8 as i32;
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0052_4d30,
                        crate::forms::fields::tesobjectweap_write_u8_at_1f8(
                            e,
                            crate::word_as(Ptr::<()>::new(shot.player)),
                            crate::word_as((counter + fired) as u8)
                        )
                    );
                    if typed_call!(
                        crate::forms::FAMILY,
                        0x0052_4d50,
                        crate::forms::fields::tesobjectweap_read_u8_at_1f8(
                            e,
                            crate::word_as(Ptr::<()>::new(shot.player))
                        )
                    )
                    .into_ret()
                    .u8() as i8 as i32
                        >= 4
                    {
                        let counter = typed_call!(
                            crate::forms::FAMILY,
                            0x0052_4d50,
                            crate::forms::fields::tesobjectweap_read_u8_at_1f8(
                                e,
                                crate::word_as(Ptr::<()>::new(shot.player))
                            )
                        )
                        .into_ret()
                        .u8() as i8 as i32;
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0052_4d30,
                            crate::forms::fields::tesobjectweap_write_u8_at_1f8(
                                e,
                                crate::word_as(Ptr::<()>::new(shot.player)),
                                crate::word_as((counter - 4) as u8)
                            )
                        );
                        adjust = 1;
                    }
                }
            }
        }
        e.vcall(
            shot.actor.addr(),
            ACTOR_SHOTS_FIRED_SLOT,
            &args![(fired - adjust) as u32],
        );
    }
    let hand_held = if shot.process == 0 && hand_held_block_skipped(e) {
        false
    } else {
        let weapon_type = typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6390,
            crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(shot.this))
        )
        .into_ret()
        .u32();
        (shot.process != 0 && weapon_type == 10) || (11..=13).contains(&weapon_type)
    };
    if hand_held {
        let mut ammo_left = false;
        if e.vcall(shot.process, PROCESS_AMMO_ITEM_SLOT, &[]).u32() != 0 {
            let item = e.vcall(shot.process, PROCESS_AMMO_ITEM_SLOT, &[]).u32();
            ammo_left = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item))
                .into_ret()
                .i32()
                > 0;
        }
        if !ammo_left {
            typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_1b50,
                crate::refr_3d::equip::tes_object_refr_remove_weapon(e, crate::word_as(shot.actor))
            );
        } else if shot.node != 0 {
            let as_node = e.vcall(shot.node, NODE_AS_NODE_SLOT, &[]).u32();
            let step = typed_call!(
                crate::multibound::FAMILY,
                0x0045_bc00,
                crate::multibound::getters::node_child(
                    e,
                    crate::word_as(as_node),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            if step != 0 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_0f90,
                    crate::scene::trees::set_app_culled(
                        e,
                        crate::word_as(step),
                        crate::word_as(1u32)
                    )
                );
            }
        }
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(frame + FIRE_SHOT_POINTER),
            crate::word_as(0u32)
        )
    );
    let weapon_type = typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6390,
        crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(shot.this))
    )
    .into_ret()
    .i32();
    if (3..=9).contains(&weapon_type)
        && !shot.actor.is_null()
        && e.vcall(shot.actor.addr(), ACTOR_IS_READY_TEST_SLOT, &[])
            .bool()
        && shot.process != 0
        && e.vcall(shot.process, PROCESS_WEAPON_ITEM_SLOT, &[]).u32() != 0
        && !typed_call!(
            crate::forms::FAMILY,
            0x0046_e8c0,
            crate::forms::fields::tesdatahandler_test_bit_5_at_100(e, crate::word_as(shot.this))
        )
        .into_ret()
        .bool()
    {
        let value = e.call(ACTOR_GET_FIRE_FLOAT, &args![shot.actor]).f32();
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, shot.actor));
        let item = e.vcall(process, PROCESS_WEAPON_ITEM_SLOT, &[]).u32();
        e.vcall(
            shot.actor.addr(),
            ACTOR_SET_HELD_SLOT,
            &args![item, value, 0u32],
        );
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0052_4b40,
        crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(shot.this))
    )
    .into_ret()
    .bool()
    {
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0052_4db0,
                crate::forms::impact_records::tes_object_weap_expel_shell_casing(
                    e,
                    crate::word_as(shot.this),
                    crate::word_as(shot.reference)
                )
            );
        };
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(frame + FIRE_SHOT_POINTER))
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0051_f630,
            tes_object_weap_load(Ptr<TesObjectWeap>, Ptr) -> bool
        ),
        entry!(0x0052_3150, fn_00523150(Ptr<TesObjectWeap>, Ptr)),
    ]
}
