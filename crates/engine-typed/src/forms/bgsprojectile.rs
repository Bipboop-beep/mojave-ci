use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `BGSProjectile` (Xbox PDB), 0xD0 bytes on the PC (0xE0 on the Xbox:
    /// its `TESForm` is 0x10 bytes larger, so every Xbox offset past the form
    /// is 0x10 higher). Only the parts this unit uses are named.
    pub struct BGSProjectile: 0xD0 {
        /// `BGSProjectileData Data` (Xbox PDB `+0x70`).
        0x60 Data: Inline<BGSProjectileData>,
        /// `eSoundLevel` (Xbox PDB `SOUND_LEVEL`).
        0xCC eSoundLevel: u32,
    }
}

layout! {
    /// `BGSProjectileData` (Xbox PDB), 0x54 bytes: the record's `DATA` chunk.
    /// Offsets are relative to the block; in the projectile it starts at
    /// `+0x60`.
    pub struct BGSProjectileData: 0x54 {
        /// `iFlags` (Xbox PDB). Bits `0x1F0000` are the projectile type
        /// (`0x20000`, `0x40000`, `0x80000` and `0x100000` are tested by the
        /// code here); `0x20`, `0x40`, `0x100` and `0x2` are tested too.
        0x00 iFlags: u32,
        /// `fGravity` (Xbox PDB).
        0x04 fGravity: f32,
        /// `fSpeed` (Xbox PDB).
        0x08 fSpeed: f32,
        /// `fRange` (Xbox PDB).
        0x0C fRange: f32,
        /// `pLight` (Xbox PDB, `TESObjectLIGH*`; a form id in the record).
        0x10 pLight: u32,
        /// `pMuzzleFlashLight` (Xbox PDB, `TESObjectLIGH*`).
        0x14 pMuzzleFlashLight: u32,
        /// `fTracerChance` (Xbox PDB).
        0x18 fTracerChance: f32,
        /// `fExplosionProximity` (Xbox PDB).
        0x1C fExplosionProximity: f32,
        /// `fExplosionTimer` (Xbox PDB).
        0x20 fExplosionTimer: f32,
        /// `pExplosionType` (Xbox PDB, `BGSExplosion*`).
        0x24 pExplosionType: u32,
        /// `pActiveSoundLoop` (Xbox PDB, `TESSound*`).
        0x28 pActiveSoundLoop: u32,
        /// `fMuzzleFlashDuration` (Xbox PDB).
        0x2C fMuzzleFlashDuration: f32,
        /// `fFadeOutTime` (Xbox PDB).
        0x30 fFadeOutTime: f32,
        /// `fForce` (Xbox PDB).
        0x34 fForce: f32,
        /// `pCountdownSound` (Xbox PDB, `TESSound*`).
        0x38 pCountdownSound: u32,
        /// `pDeactivateSound` (Xbox PDB, `TESSound*`).
        0x3C pDeactivateSound: u32,
        /// `pDefaultWeaponSource` (Xbox PDB, `TESObjectWEAP*`).
        0x40 pDefaultWeaponSource: u32,
        /// `fRotationX` (Xbox PDB).
        0x44 fRotationX: f32,
        /// `fRotationY` (Xbox PDB).
        0x48 fRotationY: f32,
        /// `fRotationZ` (Xbox PDB).
        0x4C fRotationZ: f32,
        /// `fBounceMultiplier` (Xbox PDB).
        0x50 fBounceMultiplier: f32,
    }
}

/// Offsets of the component bases and of the data block in the projectile.
const FULL_NAME: u32 = 0x30;
const MODEL: u32 = 0x3C;
const DESTRUCTIBLE: u32 = 0x58;
const DATA: u32 = 0x60;
const MUZZLE_FLASH_MODEL: u32 = 0xB4;
const SOUND_LEVEL: u32 = 0xCC;
/// Size of the `DATA` chunk.
const DATA_SIZE: u32 = 0x54;

/// The form type byte of a projectile record (`0x33`).
const FORM_TYPE_PROJECTILE: u32 = 0x33;

/// The four-character code of a chunk, as the file stores it.
const fn tag(name: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*name)
}

const CHUNK_DATA: u32 = tag(b"DATA");
const CHUNK_EDID: u32 = tag(b"EDID");
const CHUNK_OBND: u32 = tag(b"OBND");
const CHUNK_FULL: u32 = tag(b"FULL");
const CHUNK_MODL: u32 = tag(b"MODL");
const CHUNK_MODT: u32 = tag(b"MODT");
const CHUNK_DEST: u32 = tag(b"DEST");
const CHUNK_DSTD: u32 = tag(b"DSTD");
const CHUNK_NAM1: u32 = tag(b"NAM1");
const CHUNK_NAM2: u32 = tag(b"NAM2");
const CHUNK_VNAM: u32 = tag(b"VNAM");

/// Type bits of `Data.iFlags` (`0x1F0000`) the code here tests.
const TYPE_0X20000: u32 = 0x2_0000;
const TYPE_0X40000: u32 = 0x4_0000;
const TYPE_0X80000: u32 = 0x8_0000;
const TYPE_0X100000: u32 = 0x10_0000;
const FLAG_0X100: u32 = 0x100;

// ---- Globals --------------------------------------------------------------------------

/// The data handler (`TESDataHandler*`).
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// An object whose flag word at `+0x244` bit 1 is tested by `0042ce10`
/// during `Clone3D` (its identity is not confirmed).
const CLONE_GATE_OBJECT: u32 = 0x011d_df38;
/// `100.0` (`double`, `01017a40`): the tracer roll multiplies the chance by it.
const TRACER_CHANCE_SCALE: u32 = 0x0101_7a40;
/// `Data.iFlags & 0x1F0000`, `thiscall` (`004fd4f0`).
const PROJECTILE_TYPE: u32 = 0x004f_d4f0;
/// `Data.iFlags & argument != 0` (`AL`), `thiscall`, `RET 4` (`004fd420`).
const FLAGS_TEST: u32 = 0x004f_d420;
/// `Data.iFlags & 2 != 0` (`AL`), `thiscall` (`004fd360`).
const FLAG_0X2_TEST: u32 = 0x004f_d360;
/// Getters of the form pointers in the data block, `thiscall`: `pLight`
/// (`+0x70`), `pMuzzleFlashLight` (`+0x74`), `pExplosionType` (`+0x84`),
/// `pActiveSoundLoop` (`+0x88`), `pCountdownSound` (`+0x98`),
/// `pDeactivateSound` (`+0x9C`), `pDefaultWeaponSource` (`+0xA0`).
const GET_LIGHT: u32 = 0x004f_d380;
const GET_MUZZLE_FLASH_LIGHT: u32 = 0x004f_d3a0;
const GET_EXPLOSION: u32 = 0x004f_d3c0;
const GET_ACTIVE_SOUND_LOOP: u32 = 0x004f_d3e0;
const GET_COUNTDOWN_SOUND: u32 = 0x0081_0fd0;
const GET_DEACTIVATE_SOUND: u32 = 0x0058_6150;
const GET_DEFAULT_WEAPON_SOURCE: u32 = 0x004f_d400;
/// The matching setters, `thiscall` (projectile, form), `RET 4`.
const SET_LIGHT: u32 = 0x0057_bd60;
const SET_MUZZLE_FLASH_LIGHT: u32 = 0x004f_ebb0;
const SET_EXPLOSION: u32 = 0x004f_b090;
const SET_ACTIVE_SOUND_LOOP: u32 = 0x0085_7230;
const SET_COUNTDOWN_SOUND: u32 = 0x0040_78a0;
const SET_DEACTIVATE_SOUND: u32 = 0x0081_0570;
const SET_DEFAULT_WEAPON_SOURCE: u32 = 0x0050_0a20;
/// `BGSDestructibleObjectForm::InitItem` (Xbox PDB), `thiscall` (component,
/// form).
const DESTRUCTIBLE_INIT_ITEM: u32 = 0x0047_8be0;
/// `BGSDestructibleObjectForm::Save` (Xbox PDB), `thiscall` (component).
const DESTRUCTIBLE_SAVE: u32 = 0x0047_7f20;
/// `BGSDestructibleObjectForm::LoadChunk` (Xbox PDB), `cdecl` (component,
/// file).
const DESTRUCTIBLE_LOAD_CHUNK: u32 = 0x0047_81e0;
/// `TESFullName::Save` (Xbox PDB), `thiscall` (component).
const FULL_NAME_SAVE: u32 = 0x0048_7010;
/// The `TESFullName` loader (`cdecl`, component, file; `00487050`).
const FULL_NAME_LOAD: u32 = 0x0048_7050;
/// `TESModel::Save` (Xbox PDB), `thiscall` (model, model chunk, texture
/// chunk).
const MODEL_SAVE: u32 = 0x0048_91d0;
/// `TESModel::LoadModelChunk` (Xbox PDB), `cdecl` (model, file).
const MODEL_LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
/// `TESModel::LoadModelTextureChunk` (Xbox PDB), `cdecl` (model, file).
const MODEL_LOAD_TEXTURE_CHUNK: u32 = 0x0048_93e0;
/// The length of a model's path (`thiscall` on the `TESModel`; the string at
/// `+4`).
const MODEL_PATH_LENGTH: u32 = 0x0048_cee0;
const MODEL_GET_PATH_SLOT: u32 = 0x14;
const MODEL_SET_PATH_SLOT: u32 = 0x18;
/// `TESForm::LoadForm` (Xbox PDB), `thiscall` (form, file).
const FORM_LOAD_FORM: u32 = 0x0048_5110;
/// `TESForm::LoadData` (Xbox PDB), `thiscall` (form, file, buffer, size).
const FORM_LOAD_DATA: u32 = 0x0048_61f0;
/// `TESForm::__SaveData` (Xbox PDB), `thiscall` (form, buffer, size).
const FORM_SAVE_DATA: u32 = 0x0048_5e20;
/// `TESForm::StartForm` and `TESForm::CloseForm` (Xbox PDB), `thiscall`.
const FORM_START_FORM: u32 = 0x0048_55a0;
const FORM_CLOSE_FORM: u32 = 0x0048_5680;
/// A chunk holding one word (`cdecl`, chunk, value), and
/// `TESForm::AddChunkArray` (`cdecl`, chunk, data, size).
const ADD_CHUNK_WORD: u32 = 0x0048_5910;
const ADD_CHUNK_ARRAY: u32 = 0x0048_56f0;
/// Save-side byte-swap switch (`cdecl`, no arguments, `AL`).
const SWAP_ON_SAVE: u32 = 0x0040_1500;
/// `TESForm` "initialized" bit setter (bit 3 of `iFormFlags`), `thiscall`
/// (form, value), and its test (`AL`).
const FORM_SET_FLAG_8: u32 = 0x0048_4ab0;
const FORM_FLAG_8_TEST: u32 = 0x0040_13e0;
/// `TESForm::GetFile` (Xbox PDB), `thiscall` (form, `-1`).
const FORM_GET_FILE: u32 = 0x0048_4e60;
/// `TESForm::AddCompileIndex` (Xbox PDB), `cdecl` (pointer to the form id,
/// file).
const FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
/// Form lookup by id (`cdecl`, one word).
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `__RTDynamicCast(object, 0, source type, target type, 0)`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `TESFile::GetTESForm` (Xbox PDB): the form type of the record being read.
const FILE_GET_FORM_TYPE: u32 = 0x0047_2660;
/// `TESFile::GetTESChunk` (Xbox PDB): the current chunk's code, 0 at the end.
const FILE_GET_CHUNK: u32 = 0x0047_26b0;
/// Moves to the next chunk (`AL`: true while there is one), `thiscall`.
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
/// `TESFile::GetChunkData_ov3` (Xbox PDB): `thiscall` (file, buffer, size).
const FILE_GET_CHUNK_BYTES: u32 = 0x0047_2890;
/// `TESFile::GetChunkData` (Xbox PDB): `thiscall` (file, pointer to a word).
const FILE_GET_CHUNK_WORD: u32 = 0x0047_27f0;
/// The size of the current chunk, `thiscall` (file; `+0x25C`).
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
/// Whether the file's data are byte-swapped (`AL`, `thiscall`; `+0x299`).
const FILE_SWAPS: u32 = 0x0040_1680;
/// `TESBoundObject::Clone3D` (Xbox PDB), `thiscall` (object, reference,
/// flag).
const BOUND_OBJECT_CLONE3D: u32 = 0x0050_ee50;
/// A reference's word at `+0x144` (`009d9f00`) and the word at `+8` of an
/// object (`0044ddc0`), both `thiscall`.
const GET_WORD_144: u32 = 0x009d_9f00;
/// `NiCloningProcess` constructor (`thiscall`, process, scale; `004ad050`)
/// and `NiCloningProcess::~NiCloningProcess` (Xbox PDB), and
/// `NiObject::Clone` (Xbox PDB, `thiscall`, object, process).
const CLONING_PROCESS_CONSTRUCTOR: u32 = 0x004a_d050;
const CLONING_PROCESS_DESTRUCTOR: u32 = 0x004a_d270;
const NI_OBJECT_CLONE: u32 = 0x00a5_d2c0;
/// `NiCloningProcess` is 0x1C bytes on the stack of `Clone3D`.
const CLONING_PROCESS_SIZE: u32 = 0x1c;
/// `thiscall` on the data handler (`00469860`): true when the form id is
/// `0xFF000000` or above.
const ID_AT_OR_ABOVE_DYNAMIC: u32 = 0x0046_9860;
/// `thiscall` on `CLONE_GATE_OBJECT`: its flag word `+0x244` bit 1.
const CLONE_GATE_TEST: u32 = 0x0042_ce10;
/// Returns the singleton at `011c5f40`, creating it first when the byte
/// argument is set (`cdecl`, `004b0e20`); and the lookup in it (`thiscall`
/// on the singleton, `RET 4`: the object; `004b0ba0`).
const CLONE_POOL_GET: u32 = 0x004b_0e20;
const CLONE_POOL_LOOKUP: u32 = 0x004b_0ba0;
/// `thiscall` (object, reference): undoes what `Clone3D` set up on the
/// object when the pooled copy was not used (`0050fbf0`).
const CLONE_FALLBACK_CLEANUP: u32 = 0x0050_fbf0;
/// `thiscall`, `RET 4` (node, flag; `0049ee60`).
const NODE_SET_FLAG: u32 = 0x0049_ee60;
/// The float a weapon holds at `+0x134` (`ST0`, `thiscall`; `00821640`).
const WEAPON_FLOAT_134: u32 = 0x0082_1640;
/// `_ftol2_sse` (`00ec62c0`): truncates the float in ST0 to an integer in
/// EAX; the value is passed as an `f64` argument.
const FTOL: u32 = 0x00ec_62c0;
/// `TESObjectWEAP::GetNumProjectiles` (Xbox PDB), `thiscall` (weapon,
/// with-mod, skip-ammo, actor).
const WEAPON_GET_NUM_PROJECTILES: u32 = 0x0052_5b20;
/// `min(a, b)` of two signed integers (`cdecl`; `004a8f20`).
const MIN_INT: u32 = 0x004a_8f20;
/// `TESObjectWEAP::GetModEffectValue` (Xbox PDB), `thiscall` (mod effect, 0),
/// result in `ST0`.
const WEAPON_GET_MOD_EFFECT_VALUE: u32 = 0x004b_cf60;
/// `BGSClipRoundsForm::cClipRounds` getter (`thiscall`, the byte at `+4`).
const CLIP_ROUNDS_GET: u32 = 0x0040_1170;
/// The explosion's float at `+0x78` (`ST0`, `thiscall`; `006a78f0`; the
/// engine map names a navmesh function because the code is shared); for a
/// projectile it is `fTracerChance` (data `+0x18`).
const GET_FLOAT_78: u32 = 0x006a_78f0;
/// Returns a random number (`cdecl`, no arguments; `00487f50`).
const RANDOM: u32 = 0x0048_7f50;

/// Virtual slot `0x134` of a form: the editor id setter `Load` calls for the
/// `EDID` chunk.
const FORM_SET_EDITOR_ID_SLOT: u32 = 0x134;
/// Virtual slot `0xE0` of a form (`LoadObjectBound` in the Xbox PDB).
const FORM_LOAD_OBJECT_BOUND_SLOT: u32 = 0xe0;
/// Virtual slot `0x18` of a form (`ClearData` in the Xbox PDB).
const FORM_CLEAR_DATA_SLOT: u32 = 0x18;
/// Slot `0x174` of the projectile's vtable (`0050fe50`, the model loader for
/// a reference), `thiscall`.
const LOAD_3D_SLOT: u32 = 0x174;
/// Slot `0x10` of an `NiObject` (returns a pointer, none of the arguments are
/// read).
const NI_OBJECT_SLOT_10: u32 = 0x10;

/// Type descriptors: `TESForm`, `TESObjectLIGH`, `BGSExplosion`, `TESSound`,
/// `TESObjectWEAP`, `BGSProjectile`, `TESObjectREFR`, `Actor` and
/// `Projectile`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_LIGH: u32 = 0x0118_3938;
const TYPE_BGS_EXPLOSION: u32 = 0x0118_620c;
const TYPE_TES_SOUND: u32 = 0x0118_32fc;
const TYPE_TES_OBJECT_WEAP: u32 = 0x0118_3998;

// ---- Data block helpers ---------------------------------------------------------------

/// The data block of a projectile.
fn data_block(this: Ptr<BGSProjectile>) -> Ptr<BGSProjectileData> {
    this.at(BGSProjectile::Data)
}

// ---- InitItem ---------------------------------------------------------------------------

/// The form pointers `InitItem` resolves, in order: getter, setter and the
/// type the form is cast to.
const RESOLVED_FORMS: [(u32, u32, u32); 7] = [
    (GET_LIGHT, SET_LIGHT, TYPE_TES_OBJECT_LIGH),
    (
        GET_MUZZLE_FLASH_LIGHT,
        SET_MUZZLE_FLASH_LIGHT,
        TYPE_TES_OBJECT_LIGH,
    ),
    (GET_EXPLOSION, SET_EXPLOSION, TYPE_BGS_EXPLOSION),
    (GET_ACTIVE_SOUND_LOOP, SET_ACTIVE_SOUND_LOOP, TYPE_TES_SOUND),
    (GET_COUNTDOWN_SOUND, SET_COUNTDOWN_SOUND, TYPE_TES_SOUND),
    (GET_DEACTIVATE_SOUND, SET_DEACTIVATE_SOUND, TYPE_TES_SOUND),
    (
        GET_DEFAULT_WEAPON_SOURCE,
        SET_DEFAULT_WEAPON_SOURCE,
        TYPE_TES_OBJECT_WEAP,
    ),
];

// Typed from 004fd0c0
/// `BGSProjectile::InitItem` (Xbox PDB), vtable slot `0x88`: unless bit 3 of
/// the form flags is set, initializes the destructible component, then turns
/// the form ids in the data block (light, muzzle flash light, explosion,
/// active sound loop, countdown sound, deactivate sound, default weapon
/// source) into forms of the expected class (the id is moved to the running
/// game's load order with the projectile's file first; one that does not
/// resolve becomes null, nothing is logged). A projectile without data flag
/// `2` loses its explosion. Marks the form initialized.
pub fn bgs_projectile_init_item(e: &mut Engine, this: Ptr<BGSProjectile>) {
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0047_8be0,
        crate::forms::impact_records::bgs_destructible_object_form_init_item(
            e,
            crate::word_as(this.addr() + DESTRUCTIBLE),
            crate::word_as(this)
        )
    );
    for (getter, setter, target_type) in RESOLVED_FORMS {
        let id = e.call(getter, &args![this]).u32();
        if id != 0 {
            let file = typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(
                    e,
                    crate::word_as(this),
                    crate::word_as(0xffff_ffffu32)
                )
            )
            .into_ret()
            .u32();
            let id = e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), id);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_5d50,
                    crate::forms::tesform::add_compile_index(
                        e,
                        crate::word_as(slot),
                        crate::word_as(file)
                    )
                );
                e.mem.u32(slot.addr())
            });
            let form = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            )
            .into_ret()
            .u32();
            let cast = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    crate::word_as(form),
                    crate::word_as(0u32),
                    crate::word_as(TYPE_TES_FORM),
                    crate::word_as(target_type),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            e.call(setter, &args![this, cast]);
        }
    }
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x004f_d360,
        crate::dispatch::forward::forward_4(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::forms::FAMILY,
            0x004f_b090,
            crate::forms::bgs_explosion::set_word_84(e, crate::word_as(this), crate::word_as(0u32))
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), crate::word_as(1u32))
    );
}

// Typed from 004fd510
// ---- Clone3D ----------------------------------------------------------------------------

/// `BGSProjectile::Clone3D` (Xbox PDB), vtable slot `0x14C`: makes the 3D
/// model of `reference` (zero for no reference).
///
/// Projectile types `0x40000` and `0x100000` use `TESBoundObject::Clone3D`
/// directly. Otherwise, when the reference has the two linked objects
/// (`+0x144`, then `+8`), the model comes from clone of the object that
/// virtual slot `0x174` of that second object loads (`NiObject::Clone` with
/// a fresh `NiCloningProcess`); else the projectile's own slot `0x174` is
/// tried, looked up in the clone pool when the reference's id is
/// `0xFF000000` or above and the gate object allows it; and failing that
/// `TESBoundObject::Clone3D` with `flag` is used (with its fallback
/// cleanup when slot `0x174` produced something). The result then gets
/// its node flag set (`0049ee60`, 1) when its virtual slot `0x10` answers.
///
/// Not translated: the exception unwinding frame (destroys the cloning
/// process if a call throws).
pub fn bgs_projectile_clone3d(
    e: &mut Engine,
    this: Ptr<BGSProjectile>,
    reference: u32,
    flag: u8,
) -> u32 {
    let mut result = 0u32;
    'clone: {
        if reference == 0 {
            break 'clone;
        }
        let kind = typed_call!(
            crate::forms::FAMILY,
            0x004f_d4f0,
            crate::forms::fields::read_u32_at_60_1(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if kind == TYPE_0X40000 || kind == TYPE_0X100000 {
            result = typed_call!(
                crate::forms::FAMILY,
                0x0050_ee50,
                crate::forms::object::bound_object_clone_3d(
                    e,
                    crate::word_as(this),
                    crate::word_as(reference),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .u32();
            break 'clone;
        }
        let first = typed_call!(
            crate::dispatch::FAMILY,
            0x009d_9f00,
            crate::dispatch::lifecycle::get_field_144(e, crate::word_as(reference))
        )
        .into_ret()
        .u32();
        if first != 0 {
            let second = typed_call!(
                crate::dispatch::FAMILY,
                0x009d_9f00,
                crate::dispatch::lifecycle::get_field_144(e, crate::word_as(reference))
            )
            .into_ret()
            .u32();
            if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, second)) != 0 {
                let third = typed_call!(
                    crate::dispatch::FAMILY,
                    0x009d_9f00,
                    crate::dispatch::lifecycle::get_field_144(e, crate::word_as(reference))
                )
                .into_ret()
                .u32();
                let loader = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, third));
                let model = e.vcall(loader, LOAD_3D_SLOT, &args![0u32]).u32();
                e.with_stack(CLONING_PROCESS_SIZE, |e, process| {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_d050,
                        crate::cell_refs::operations::bipedanim_query_argument(
                            e,
                            crate::word_as(process),
                            crate::word_as(1.0f32)
                        )
                    );
                    if model != 0 {
                        result = typed_call!(
                            crate::nimain::FAMILY,
                            0x00a5_d2c0,
                            crate::nimain::object::clone_with_process(
                                e,
                                crate::word_as(model),
                                crate::word_as(process)
                            )
                        )
                        .addr();
                    }
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_d270,
                        crate::cell_refs::operations::ni_cloning_process_destructor(
                            e,
                            crate::word_as(process)
                        )
                    );
                });
                break 'clone;
            }
        }
        let model = e.vcall(this.addr(), LOAD_3D_SLOT, &args![reference]).u32();
        if model != 0 {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
            let handler = e.global::<u32>(DATA_HANDLER);
            if typed_call!(
                crate::save::FAMILY,
                0x0046_9860,
                crate::save::refs::is_created_id(e, crate::word_as(handler), crate::word_as(id))
            )
            .into_ret()
            .bool()
            {
                let gate = e.global::<u32>(CLONE_GATE_OBJECT);
                if !typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_ce10,
                    crate::extra_data::classes::flag_2_of_244(e, crate::word_as(gate))
                )
                .into_ret()
                .bool()
                {
                    let pool = typed_call!(
                        crate::forms::FAMILY,
                        0x004b_0e20,
                        crate::forms::methods::update_singleton(e, crate::word_as(1u32))
                    )
                    .into_ret()
                    .u32();
                    result = typed_call!(
                        crate::forms::FAMILY,
                        0x004b_0ba0,
                        crate::forms::run_004b0aa0::fn_004b0ba0(
                            e,
                            crate::word_as(pool),
                            crate::word_as(model)
                        )
                    )
                    .into_ret()
                    .u32();
                }
            }
        }
        if result == 0 {
            result = typed_call!(
                crate::forms::FAMILY,
                0x0050_ee50,
                crate::forms::object::bound_object_clone_3d(
                    e,
                    crate::word_as(this),
                    crate::word_as(reference),
                    crate::word_as(flag as u32)
                )
            )
            .into_ret()
            .u32();
            if model != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0050_fbf0,
                    crate::forms::object::register_form_model(
                        e,
                        crate::word_as(this),
                        crate::word_as(reference)
                    )
                );
            }
        }
    }
    if result != 0 && e.vcall(result, NI_OBJECT_SLOT_10, &[]).u32() != 0 {
        let node = e.vcall(result, NI_OBJECT_SLOT_10, &[]).u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0049_ee60,
            crate::cell_refs::operations::bgsautowater_invoke(
                e,
                crate::word_as(node),
                crate::word_as(1u32)
            )
        );
    }
    result
}

// ---- Load, Save ---------------------------------------------------------------------------

/// A component pointer, or null when the object itself is null.
fn component(object: u32, offset: u32) -> u32 {
    if object == 0 {
        0
    } else {
        object + offset
    }
}

// Typed from 004fd6f0
/// `BGSProjectile::Load` (Xbox PDB), vtable slot `0x20`: reads a projectile
/// record (form type `0x33`) from `file` and returns whether it did. Clears
/// the data (virtual slot `0x18`), reads the form header
/// (`TESForm::LoadForm`), clears bit 3 of the form flags and loops over the
/// chunks: `EDID` (editor id, virtual slot `0x134`), `OBND` (object bound,
/// slot `0xE0`), `FULL` (name), `MODL`/`MODT` (model), `DEST`/`DSTD`
/// (destruction data), `DATA` (the 0x54-byte data block, byte-swapped when
/// the file is), `NAM1` (the muzzle flash model path, when not empty), `NAM2`
/// (its texture chunk, when not empty) and `VNAM` (the sound level: the
/// word when it is 0 to 3, else 1). Unknown chunks are skipped.
///
/// Not translated: the stack-protector cookie of the compiled function. The
/// `alloca` buffers are heap blocks here.
pub fn bgs_projectile_load(e: &mut Engine, this: Ptr<BGSProjectile>, file: Ptr) -> bool {
    let object = this.addr();
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    )
    .into_ret()
    .u8() as u32
        != FORM_TYPE_PROJECTILE
    {
        return false;
    }
    e.vcall(object, FORM_CLEAR_DATA_SLOT, &[]);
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
        match chunk {
            CHUNK_DSTD | CHUNK_DEST => {
                let destructible = component(object, DESTRUCTIBLE);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_81e0,
                    crate::forms::impact_records::bgs_destructible_object_form_load_chunk(
                        e,
                        crate::word_as(destructible),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_DATA => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_61f0,
                    crate::forms::tesform::load_data(
                        e,
                        crate::word_as(this),
                        crate::word_as(file),
                        crate::word_as(object + DATA),
                        crate::word_as(DATA_SIZE)
                    )
                );
            }
            CHUNK_NAM1 => {
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                )
                .into_ret()
                .u32()
                    != 0
                {
                    let size = typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1660,
                        crate::forms::records::get_tes_file_m_actual_chunk_size(
                            e,
                            crate::word_as(file)
                        )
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
                            crate::word_as(0u32)
                        )
                    );
                    e.vcall(
                        object + MUZZLE_FLASH_MODEL,
                        MODEL_SET_PATH_SLOT,
                        &args![buffer],
                    );
                    e.mem.free(buffer);
                }
            }
            CHUNK_NAM2 => {
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                )
                .into_ret()
                .u32()
                    != 0
                {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0048_93e0,
                        crate::forms::components::tes_model_load_model_texture_chunk(
                            e,
                            crate::word_as(object + MUZZLE_FLASH_MODEL),
                            crate::word_as(file)
                        )
                    );
                }
            }
            CHUNK_EDID => {
                // The game takes a stack buffer as large as the chunk and reads
                // at most 0x200 bytes into it.
                let size = typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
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
                        crate::word_as(0x200u32)
                    )
                );
                e.vcall(object, FORM_SET_EDITOR_ID_SLOT, &args![buffer]);
                e.mem.free(buffer);
            }
            CHUNK_OBND => {
                e.vcall(object, FORM_LOAD_OBJECT_BOUND_SLOT, &args![file]);
            }
            CHUNK_FULL => {
                let name = component(object, FULL_NAME);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_7050,
                    crate::forms::form_components::load_full_name(
                        e,
                        crate::word_as(name),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_MODL | CHUNK_MODT => {
                let model = component(object, MODEL);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_92d0,
                    crate::forms::models::load_model(
                        e,
                        crate::word_as(model),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_VNAM => {
                let level = e.with_stack(4, |e, slot| {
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
                });
                e.mem
                    .set_u32(object + SOUND_LEVEL, if level <= 3 { level } else { 1 });
            }
            _ => {}
        }
        if chunk == CHUNK_DATA
            && typed_call!(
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
            e.inline_helper()
                .call(0x004f_ccf0, &engine_core::args![data_block(this)]);
        }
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
    true
}

// Typed from 004fda00
/// `BGSProjectile::Save` (Xbox PDB), vtable slot `0x2C`: writes the record:
/// the name (`FULL`), the model (`MODL`/`MODT`), the destruction data, the
/// 0x54-byte data block (with the seven form pointers replaced by their form
/// ids while it is written and the numbers byte-swapped around the write when
/// the save swaps), then the muzzle flash model (`NAM1`/`NAM2`; an empty path
/// is written as a one-byte `NAM1`) and the sound level (`VNAM`).
pub fn bgs_projectile_save(e: &mut Engine, this: Ptr<BGSProjectile>) {
    let object = this.addr();
    typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(object + FULL_NAME))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_91d0,
        crate::forms::components::tes_model_save(
            e,
            crate::word_as(object + MODEL),
            crate::word_as(CHUNK_MODL),
            crate::word_as(CHUNK_MODT)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_7f20,
        crate::forms::impact_records::bgs_destructible_object_form_save(
            e,
            crate::word_as(object + DESTRUCTIBLE)
        )
    );

    // The pointers become form ids for the write and are restored after.
    const POINTERS: [u32; 7] = [0x70, 0x74, 0x84, 0x88, 0x98, 0x9c, 0xa0];
    let mut saved = [0u32; 7];
    for (slot, offset) in POINTERS.into_iter().enumerate() {
        let pointer = e.mem.u32(object + offset);
        saved[slot] = pointer;
        let id = if pointer != 0 {
            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, pointer))
        } else {
            0
        };
        e.mem.set_u32(object + offset, id);
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ))
    .bool()
    {
        e.inline_helper()
            .call(0x004f_ccf0, &engine_core::args![data_block(this)]);
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5e20,
        crate::forms::tesform::save_data_chunk(
            e,
            crate::word_as(this),
            crate::word_as(object + DATA),
            crate::word_as(DATA_SIZE)
        )
    );
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ))
    .bool()
    {
        e.inline_helper()
            .call(0x004f_ccf0, &engine_core::args![data_block(this)]);
    }
    for (slot, offset) in POINTERS.into_iter().enumerate() {
        e.mem.set_u32(object + offset, saved[slot]);
    }

    let muzzle = object + MUZZLE_FLASH_MODEL;
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(muzzle))
    )
    .into_ret()
    .u32()
        == 0
    {
        let length = typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(muzzle))
        )
        .into_ret()
        .u32();
        let path = e.vcall(muzzle, MODEL_GET_PATH_SLOT, &[]).u32();
        typed_call!(
            crate::forms::FAMILY,
            0x0048_56f0,
            crate::forms::tesform::add_chunk_array(
                e,
                crate::word_as(CHUNK_NAM1),
                crate::word_as(path),
                crate::word_as(length.wrapping_add(1))
            )
        );
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_91d0,
            crate::forms::components::tes_model_save(
                e,
                crate::word_as(muzzle),
                crate::word_as(CHUNK_NAM1),
                crate::word_as(CHUNK_NAM2)
            )
        );
    }
    let sound_level = e.mem.u32(object + SOUND_LEVEL);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(
            e,
            crate::word_as(CHUNK_VNAM),
            crate::word_as(sound_level)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 004fdf60
/// The tracer roll: true when a random number modulo 100 is below
/// `fTracerChance * 100` (the product truncated to an integer, compared as
/// unsigned).
pub fn fn_004fdf60(e: &mut Engine, this: Ptr<BGSProjectile>) -> bool {
    let chance = typed_call!(
        crate::pathing::FAMILY,
        0x006a_78f0,
        crate::pathing::navmesh_search::center_radius(e, crate::word_as(this))
    )
    .into_ret()
    .f64();
    let scale: f64 = e.global(TRACER_CHANCE_SCALE);
    let threshold = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, chance * scale)
    )
    .into_ret()
    .u32();
    let random = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7f50,
        crate::forms::leveled_list::random_number(e)
    );
    random % 100 < threshold
}

// Typed from 004fe080
/// `BGSProjectile::GetPreCloneCount` (Xbox PDB): how many clones of the
/// projectile's model to prepare for `weapon`. 0 for projectile types
/// `0x40000`, `0x100000` and `0x80000`; 5 without a weapon. Otherwise the
/// weapon's float at `+0x134` truncated, times its projectile count, times
/// 3; limited to the weapon's clip rounds unless the type is `0x20000`;
/// times 4 when data flag `0x100` is set.
pub fn bgs_projectile_get_pre_clone_count(
    e: &mut Engine,
    this: Ptr<BGSProjectile>,
    weapon: u32,
) -> i32 {
    if typed_call!(
        crate::forms::FAMILY,
        0x004f_d4f0,
        crate::forms::fields::read_u32_at_60_1(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        == TYPE_0X40000
        || typed_call!(
            crate::forms::FAMILY,
            0x004f_d4f0,
            crate::forms::fields::read_u32_at_60_1(e, crate::word_as(this))
        )
        .into_ret()
        .u32()
            == TYPE_0X100000
        || typed_call!(
            crate::forms::FAMILY,
            0x004f_d4f0,
            crate::forms::fields::read_u32_at_60_1(e, crate::word_as(this))
        )
        .into_ret()
        .u32()
            == TYPE_0X80000
    {
        return 0;
    }
    if weapon == 0 {
        return 5;
    }
    let value = typed_call!(
        crate::magic::FAMILY,
        0x0082_1640,
        crate::magic::fields::magicshaderhiteffect_read_f32_at_134(e, crate::word_as(weapon))
    )
    .into_ret()
    .f64();
    let truncated = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    )
    .into_ret()
    .i32();
    let projectiles = e
        .call(WEAPON_GET_NUM_PROJECTILES, &args![weapon, 0u32, 0u32, 0u32])
        .u8();
    let mut count = truncated.wrapping_mul(projectiles as i32).wrapping_mul(3);
    if typed_call!(
        crate::forms::FAMILY,
        0x004f_d4f0,
        crate::forms::fields::read_u32_at_60_1(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        != TYPE_0X20000
    {
        let clip = typed_call!(
            crate::forms::FAMILY,
            0x004f_e160,
            crate::forms::bgsprojectile::tes_object_weap_get_form_clip_rounds(
                e,
                crate::word_as(Ptr::<()>::new(weapon)),
                crate::word_as(0)
            )
        )
        .into_ret()
        .i32();
        count = typed_call!(
            crate::forms::FAMILY,
            0x004a_8f20,
            crate::forms::methods::object_get_2(e, crate::word_as(count), crate::word_as(clip))
        )
        .into_ret()
        .i32();
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x004f_d420,
        crate::forms::methods::has_flags(e, crate::word_as(this), crate::word_as(FLAG_0X100))
    )
    .into_ret()
    .bool()
    {
        count = count.wrapping_shl(2);
    }
    count
}

// Typed from 004fe160
/// `TESObjectWEAP::GetFormClipRounds` (Xbox PDB; the body reads the
/// `BGSClipRoundsForm` at `+0xAC` of the weapon, `cClipRounds`): the clip
/// rounds, plus when `with_mod` the weapon's mod effect value `2` truncated
/// to an integer and to its low byte.
pub fn tes_object_weap_get_form_clip_rounds(e: &mut Engine, this: Ptr, with_mod: u8) -> i32 {
    let clip_rounds_form = this.addr() + 0xac;
    if with_mod != 0 {
        let effect = typed_call!(
            crate::forms::FAMILY,
            0x004b_cf60,
            crate::forms::inventory_updates::tes_object_weap_get_mod_effect_value(
                e,
                crate::word_as(this),
                crate::word_as(2u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .f64();
        // `FISTP` with the rounding mode forced to truncation (004fe190); the low byte
        // (004fe196) of the integer indefinite for a value out of range is 0.
        let bonus = engine_core::x87::fistp_chop(effect) as u8 as i32;
        let rounds = typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(clip_rounds_form))
        )
        .into_ret()
        .u32() as i32;
        rounds.wrapping_add(bonus)
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(clip_rounds_form))
        )
        .into_ret()
        .u32() as i32
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004f_d0c0, bgs_projectile_init_item(Ptr<BGSProjectile>)),
        entry!(
            0x004f_d510,
            bgs_projectile_clone3d(Ptr<BGSProjectile>, u32, u8) -> u32
        ),
        entry!(
            0x004f_d6f0,
            bgs_projectile_load(Ptr<BGSProjectile>, Ptr) -> bool
        ),
        entry!(0x004f_da00, bgs_projectile_save(Ptr<BGSProjectile>)),
        entry!(0x004f_df60, fn_004fdf60(Ptr<BGSProjectile>) -> bool),
        entry!(
            0x004f_e080,
            bgs_projectile_get_pre_clone_count(Ptr<BGSProjectile>, u32) -> i32
        ),
        entry!(0x004f_e160, tes_object_weap_get_form_clip_rounds(Ptr, u8) -> i32),
    ]
}
