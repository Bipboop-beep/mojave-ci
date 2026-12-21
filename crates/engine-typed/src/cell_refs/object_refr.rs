use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TESObjectREFR` (Xbox PDB), 0x68 bytes on the PC; offsets are the Xbox
    /// ones minus 0x10 (see the module notes). The `TESForm` base is the first
    /// 0x18 bytes.
    pub struct TESObjectREFR: 0x68 {
        /// Vtable pointer of the `TESChildCell` base.
        0x18 vfptrTESChildCell: u32,
        /// `pRandomSound` (Xbox PDB): `TESSound*`.
        0x1C pRandomSound: Ptr,
        /// `data` (Xbox PDB): the embedded [`OBJ_REFR`].
        0x20 data: Inline<OBJ_REFR>,
        /// `fRefScale` (Xbox PDB).
        0x3C fRefScale: f32,
        /// `pParentCell` (Xbox PDB): `TESObjectCELL*`.
        0x40 pParentCell: Ptr,
        /// `pLoadedData` (Xbox PDB): `LOADED_REF_DATA*`.
        0x64 pLoadedData: Ptr,
    }
}

layout! {
    /// `OBJ_REFR` (Xbox PDB), 0x1C bytes: the reference's base object,
    /// rotation and position (two `NiPoint3`).
    #[allow(non_camel_case_types)]
    pub struct OBJ_REFR: 0x1c {
        /// `pObjectReference` (Xbox PDB): `TESBoundObject*`.
        0x00 pObjectReference: Ptr,
        /// `Angle` (Xbox PDB), `NiPoint3`.
        0x04 AngleX: f32,
        0x08 AngleY: f32,
        0x0C AngleZ: f32,
        /// `Location` (Xbox PDB), `NiPoint3`.
        0x10 LocationX: f32,
        0x14 LocationY: f32,
        0x18 LocationZ: f32,
    }
}

layout! {
    /// `LOADED_REF_DATA` (Xbox PDB), 0x1C bytes, only the fields used so far.
    #[allow(non_camel_case_types)]
    pub struct LOADED_REF_DATA: 0x1c {
        /// `pCurrentWaterObject` (Xbox PDB): `TESObjectREFR*`.
        0x00 pCurrentWaterObject: Ptr,
        /// `iUnderwaterCount` (Xbox PDB).
        0x04 iUnderwaterCount: i32,
        /// `fRelevantWaterHeight` (Xbox PDB).
        0x08 fRelevantWaterHeight: f32,
        /// `fCachedRadius` (Xbox PDB).
        0x0C fCachedRadius: f32,
        /// `spPhantom` (Xbox PDB): `NiPointer<bhkPhantom>`.
        0x18 spPhantom: Ptr,
    }
}

layout! {
    /// `BGSHavokSaveData` (Xbox PDB), 0x20 bytes: what the buffer-based save
    /// and load of a reference's rigid bodies keep while they walk its
    /// collision nodes. `cFlags`: 1 = active bodies only, 2 = the collision
    /// root's own body was seen, 4 = active and inactive bodies, or a
    /// keyframed one.
    pub struct BGSHavokSaveData: 0x20 {
        /// `cFlags` (Xbox PDB).
        0x00 cFlags: u8,
        /// `iActiveBoneCount` (Xbox PDB).
        0x04 iActiveBoneCount: u32,
        /// `iInactiveBoneCount` (Xbox PDB).
        0x08 iInactiveBoneCount: u32,
        /// `iKeyFramedBoneCount` (Xbox PDB).
        0x0C iKeyFramedBoneCount: u32,
        /// `pRef` (Xbox PDB): `TESObjectREFR*`.
        0x10 pRef: Ptr,
        /// `pObj3D` (Xbox PDB): `NiAVObject*`.
        0x14 pObj3D: Ptr,
        /// `pCollisionRoot` (Xbox PDB): `bhkNiCollisionObject*`.
        0x18 pCollisionRoot: Ptr,
        /// `pSaveLoadBuffer` (Xbox PDB): the save or load buffer the
        /// callbacks write to or read from.
        0x1C pSaveLoadBuffer: Ptr,
    }
}

layout! {
    /// The 0x10-byte record the game builds on its stack and hands to the
    /// walker over a node's collision objects (`00c68900`): it descends
    /// into the children when `bRecurse` is set, tests `iMode` only for
    /// zero, and passes the whole record to the callback. Not in the Xbox
    /// PDB (a local type); the names describe the use.
    pub struct CollisionWalkContext: 0x10 {
        /// Non-zero: descend into the children.
        0x04 bRecurse: u8,
        /// `0x12` in every use here.
        0x08 iMode: u32,
        /// The callback's own data (a [`HavokSaveData`]).
        0x0C pUserData: Ptr,
    }
}

layout! {
    /// The 0x1c-byte record `fn_00561860` builds on its stack and hands to
    /// the collision walker (`00c68900`) for the older Havok record: the same
    /// start as [`CollisionWalkContext`] (`bRecurse`, `iMode`), then the
    /// collision root, the reference and the flags `fn_00561b40` tests. Not
    /// in the Xbox PDB (a local type); the names describe the use.
    pub struct OldHavokLoadWalk: 0x1c {
        /// Non-zero: descend into the children.
        0x04 bRecurse: u8,
        /// `0x12`.
        0x08 iMode: u32,
        /// The reference's collision root (`004a8b00` of its 3D).
        0x0C pCollisionRoot: Ptr,
        /// The `TESObjectREFR` being loaded.
        0x10 pRef: Ptr,
        /// Bit 0: the saved record has velocities; bit 1: the pose is the
        /// reference's own (cleared once used).
        0x14 iFlags: u32,
        /// Always 0.
        0x18 iSpare: u32,
    }
}

layout! {
    /// `HavokSaveData` (Xbox PDB), 0x14 bytes: what the save and load of a
    /// reference's rigid bodies keep while they walk its collision nodes.
    /// `cFlags`: 1 = active bodies only, 2 = the collision root's own body
    /// was seen, 4 = both active and inactive bodies, 8 = a node of the
    /// type at `0126817c` was seen (the load message calls it the weapon
    /// bone).
    pub struct HavokSaveData: 0x14 {
        /// `cFlags` (Xbox PDB).
        0x00 cFlags: u8,
        /// `sActiveBoneCount` (Xbox PDB).
        0x02 sActiveBoneCount: u16,
        /// `sInactiveBoneCount` (Xbox PDB).
        0x04 sInactiveBoneCount: u16,
        /// `pRef` (Xbox PDB): `TESObjectREFR*`.
        0x08 pRef: Ptr,
        /// `pObj3D` (Xbox PDB): `NiAVObject*`.
        0x0C pObj3D: Ptr,
        /// `pCollisionRoot` (Xbox PDB): `bhkNiCollisionObject*`.
        0x10 pCollisionRoot: Ptr,
    }
}

/// `TESObjectREFR`'s vtable (`0102f55c`) and `TESChildCell`'s (`0102f550`).
pub(crate) const REFR_VTABLE: u32 = 0x0102_f55c;
pub(crate) const CHILD_CELL_VTABLE: u32 = 0x0102_f550;

/// `this + 0x44`: the reference's embedded `ExtraDataList` (also called on
/// other references and on list nodes; the game never inlines it).
pub(crate) const GET_EXTRA_LIST: u32 = 0x005d_43c0;
/// `__RTDynamicCast(object, 0, from, to, 0)` (cdecl).
pub(crate) const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// RTTI type descriptors the casts use (`.?AVTESForm@@` and so on).
pub(crate) const TYPE_TES_FORM: u32 = 0x0118_3028;
pub(crate) const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
pub(crate) const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
pub(crate) const TYPE_TES_CHILD_CELL: u32 = 0x0118_ac2c;
pub(crate) const TYPE_BS_EXTRA_DATA: u32 = 0x0118_3b2c;
pub(crate) const TYPE_EXTRA_TELEPORT: u32 = 0x0118_4430;
pub(crate) const TYPE_EXTRA_ENABLE_STATE_PARENT: u32 = 0x0118_4d7c;
pub(crate) const TYPE_EXTRA_RANDOM_TELEPORT_MARKER: u32 = 0x0118_4dcc;
pub(crate) const TYPE_EXTRA_LINKED_REF: u32 = 0x0118_4e1c;
pub(crate) const TYPE_EXTRA_ACTIVATE_REF: u32 = 0x0118_4e84;
pub(crate) const TYPE_EXTRA_DECAL_REFS: u32 = 0x0118_4ea4;
pub(crate) const TYPE_EXTRA_MERCHANT_CONTAINER: u32 = 0x0118_4ec4;
pub(crate) const TYPE_EXTRA_MULTI_BOUND_REF: u32 = 0x0118_4f50;

/// `BaseExtraList` methods (the receiver is the list, `this + 0x44` of a
/// reference).
pub(crate) const EXTRA_GET_DATA: u32 = 0x0041_0220; // GetExtraData(type) -> BSExtraData*
pub(crate) const EXTRA_REMOVE: u32 = 0x0041_0020; // RemoveExtra(extra, free)
pub(crate) const EXTRA_ADD: u32 = 0x0040_ff60; // AddExtra(extra)
pub(crate) const EXTRA_REMOVE_ALL: u32 = 0x0040_fae0; // RemoveAll(keep_defaults)
pub(crate) const EXTRA_REMOVE_TYPE: u32 = 0x0041_0140; // RemoveExtra_ov2(type)
pub(crate) const EXTRA_GET_PERSISTENT_CELL: u32 = 0x0041_d460;
pub(crate) const EXTRA_SET_PERSISTENT_CELL: u32 = 0x0041_d390;
/// `TESObjectCELL::RemoveReference(cell, ref)`.
pub(crate) const CELL_REMOVE_REFERENCE: u32 = 0x0054_ca90;
/// `BSSimpleList` helpers: the node's item slot (identity on the node), the
/// next node, whether a node is empty.
pub(crate) const LIST_ITEM_SLOT: u32 = 0x0068_15c0;
/// Removes the item at a pointer from a `BSSimpleList` (`list`, `&item`).
pub(crate) const LIST_REMOVE: u32 = 0x0090_5330;
/// `TESForm` accessors.
pub(crate) const FORM_TYPE: u32 = 0x0040_1170; // cFormType (byte at +4)
/// The reference's parent cell (`pParentCell`, +0x40).
pub(crate) const GET_PARENT_CELL: u32 = 0x008d_6f30;
/// `&this->data` (`OBJ_REFR`, +0x20).
pub(crate) const GET_DATA: u32 = 0x0089_1170;
/// Constructor/destructor of the 8-byte `BSStringT` the game keeps on its
/// stack, and `BSStringT::Format(fmt, ...)`.
pub(crate) const STRING_CONSTRUCT: u32 = 0x0040_37b0;
pub(crate) const STRING_DESTRUCT: u32 = 0x0040_37d0;
pub(crate) const STRING_FORMAT: u32 = 0x0040_6f60;
/// The CRT (called by address): `sprintf`, `memcmp`, `memset` (via the
/// wrapper at `00403d30`), `_finite` and `_isnan` (which take a `double`).
pub(crate) const SPRINTF: u32 = 0x00ec_623a;
pub(crate) const MEMSET: u32 = 0x0040_3d30;
pub(crate) const CRT_FINITE: u32 = 0x00ec_7595;
pub(crate) const CRT_ISNAN: u32 = 0x00ec_75b1;
pub(crate) const MESSAGE: u32 = 0x005b_5e40;
/// `TESObjectREFR::GetRefPersists` (translated later in this unit).
pub(crate) const GET_REF_PERSISTS: u32 = 0x0056_53d0;
/// Whether the current thread's loading flag (TLS +0x294 bit 2) is set; the
/// game calls it on `011ddf38`'s object (it does not use `this`).
pub(crate) const LOADING_FLAG: u32 = 0x0041_21b0;

/// Writers of the save record (`TESForm::AddChunk (value)` and
/// `__AddChunkData`), whether the build swaps endianness on save, and the
/// double `1.0`.
pub(crate) const ADD_CHUNK_VALUE: u32 = 0x0048_5910;
pub(crate) const ADD_CHUNK_DATA: u32 = 0x0048_5990;
pub(crate) const ENDIAN_SWAP_ON_SAVE: u32 = 0x0040_1500;
pub(crate) const CONSTANT_ONE: u32 = 0x0101_2070;

/// Globals the code reads.
pub(crate) const GLOBAL_PLAYER: u32 = 0x011d_ea3c; // PlayerCharacter *
pub(crate) const GLOBAL_SAVE_LOAD: u32 = 0x011d_e45c; // TESSaveLoadGame *
pub(crate) const GLOBAL_DATA_HANDLER: u32 = 0x011c_3f2c; // TESDataHandler *
pub(crate) const GLOBAL_LOADING_OBJECT: u32 = 0x011d_df38; // object whose 4121b0 flag says "loading"
pub(crate) const GLOBAL_TEMP_REFR_MANAGER: u32 = 0x011d_ea10;
pub(crate) const GLOBAL_STORED_BY_825C00: u32 = 0x011c_a28c;
pub(crate) const GLOBAL_IO_MANAGER: u32 = 0x0120_2d98;
pub(crate) const GLOBAL_DEBUG_SWITCHES: u32 = 0x011d_e4e8; // an object, passed as `this`
/// Static objects passed as `this`.
pub(crate) const OBJECT_PROCESS_LISTS: u32 = 0x011e_0e80; // ProcessLists
pub(crate) const OBJECT_FURNITURE_MANAGER: u32 = 0x011e_043c;
pub(crate) const OBJECT_ACTOR_LISTS: u32 = 0x011f_6394;
/// Getters (in `teswater.cpp`) that return the addresses of two global
/// lists (`011ca13c`, `011ca144`) the destructor removes the reference from.
pub(crate) const WATER_LIST_A_GETTER: u32 = 0x004e_3260;
pub(crate) const WATER_LIST_B_GETTER: u32 = 0x004e_c7b0;
/// The `float` the loaded-data water height is reset to.
pub(crate) const LOADED_DATA_DEFAULT_HEIGHT: u32 = 0x0101_5f5c;
/// The zero vector (three dwords) at `011f426c`.
pub(crate) const ZERO_VECTOR: u32 = 0x011f_426c;
/// The `float` tolerance `Copy` compares radii with (0.001).
pub(crate) const RADIUS_EPSILON: u32 = 0x0101_7d00;
/// The global holding the vtable address of the 0x14-byte group-data record
/// that `fn_0055e5e0` fills.
pub(crate) const GROUP_DATA_VTABLE_PTR: u32 = 0x0118_7020;
/// The empty string.
pub(crate) const EMPTY_STRING: u32 = 0x0101_1584;

/// Message and format strings in the exe.
pub(crate) const MISSING_BASE_FORMAT: u32 = 0x0102_f828;
pub(crate) const LOAD_TERMINATED_MESSAGE: u32 = 0x0102_f7ec;
pub(crate) const PATROL_NOT_COMPILED_FORMAT: u32 = 0x0102_f7a0;
pub(crate) const LEVELED_BASE_MESSAGE: u32 = 0x0102_fbb0;
pub(crate) const CORRUPT_LOCATION_MESSAGE: u32 = 0x0102_fb68;
pub(crate) const CORRUPT_ANGLE_MESSAGE: u32 = 0x0102_fb20;
pub(crate) const SHARED_DATA_REMOVED_MESSAGE: u32 = 0x0102_f870;
pub(crate) const INIT_ITEM_ERROR_CELL: u32 = 0x0102_fa78;
pub(crate) const INIT_ITEM_ERROR_WORLD: u32 = 0x0102_f9b0;
pub(crate) const INIT_ITEM_ERROR_NO_CELL: u32 = 0x0102_f910;
pub(crate) const DETAILED_FORMAT: u32 = 0x0102_f8b8;
pub(crate) const DETAILED_BASE_FORMAT: u32 = 0x0102_f8f8;
pub(crate) const DETAILED_WORLD_FORMAT: u32 = 0x0102_f8dc;
pub(crate) const SAVE_SIZE_FORMAT: u32 = 0x0101_2cb0;
pub(crate) const SAVE_SIZE_SHORT_FORMAT: u32 = 0x0101_2c78;
/// `"D:\_Fallout3\Platforms\Common\Code\Fallout Shared\TESObjectREFR.cpp"`
/// and the line `GetSaveSize` reports.
pub(crate) const SOURCE_FILE: u32 = 0x0102_fc20;
pub(crate) const SOURCE_LINE: u32 = 0x0ad0;

/// A four-character record or chunk tag as the game's 32-bit constant.
pub(crate) const fn tag(name: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*name)
}

/// The chunk kinds `Load` hands to `ExtraDataList::Load`.
pub(crate) const EXTRA_DATA_CHUNKS: [u32; 76] = [
    tag(b"XPPA"),
    tag(b"XRGB"),
    tag(b"XGLB"),
    tag(b"XLMB"),
    tag(b"XAMC"),
    tag(b"XLOC"),
    tag(b"XMRC"),
    tag(b"XRAD"),
    tag(b"XSED"),
    tag(b"XRGD"),
    tag(b"XLOD"),
    tag(b"XPOD"),
    tag(b"XAPD"),
    tag(b"XORD"),
    tag(b"XPRD"),
    tag(b"XSRD"),
    tag(b"XUSE"),
    tag(b"XSRF"),
    tag(b"XCHG"),
    tag(b"XTRG"),
    tag(b"XPCI"),
    tag(b"XEMI"),
    tag(b"XTRI"),
    tag(b"XRNK"),
    tag(b"AMRK"),
    tag(b"MMRK"),
    tag(b"XMRK"),
    tag(b"XEDL"),
    tag(b"XTEL"),
    tag(b"XSOL"),
    tag(b"XPSL"),
    tag(b"XPTL"),
    tag(b"RNAM"),
    tag(b"XCCM"),
    tag(b"XLCM"),
    tag(b"XCIM"),
    tag(b"XTIM"),
    tag(b"XCLM"),
    tag(b"XPRM"),
    tag(b"XRTM"),
    tag(b"XPSN"),
    tag(b"XOWN"),
    tag(b"XEZN"),
    tag(b"XMBO"),
    tag(b"XRDO"),
    tag(b"XCMO"),
    tag(b"XROO"),
    tag(b"XATO"),
    tag(b"XMBP"),
    tag(b"XOCP"),
    tag(b"XNDP"),
    tag(b"XCLP"),
    tag(b"XHLP"),
    tag(b"XESP"),
    tag(b"XNVP"),
    tag(b"XMBR"),
    tag(b"XACR"),
    tag(b"XDCR"),
    tag(b"XLKR"),
    tag(b"XCLR"),
    tag(b"XRMR"),
    tag(b"XAPR"),
    tag(b"XPWR"),
    tag(b"XCAS"),
    tag(b"XIBS"),
    tag(b"XRDS"),
    tag(b"XHRS"),
    tag(b"XACT"),
    tag(b"XCET"),
    tag(b"XHLT"),
    tag(b"XWLT"),
    tag(b"XAMT"),
    tag(b"XCMT"),
    tag(b"XCNT"),
    tag(b"XCWT"),
    tag(b"XLTW"),
];

/// `m_Extra` (Xbox PDB), the embedded `ExtraDataList`, at +0x44.
pub(crate) const EXTRA_OFFSET: u32 = 0x44;
/// `TESChildCell` base subobject, at +0x18.
pub(crate) const CHILD_CELL_OFFSET: u32 = 0x18;

pub(crate) fn extra_list(e: &mut Engine, refr: u32) -> u32 {
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(refr))
    )
    .into_ret()
    .u32()
}

pub(crate) fn dynamic_cast(e: &mut Engine, object: u32, to: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(to),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32()
}

/// `IsActor` (virtual at +0x100) on `actor`, false for a null pointer: the
/// guard these helpers all start with.
pub(crate) fn is_actor(e: &mut Engine, actor: u32) -> bool {
    actor != 0 && e.vcall(actor, 0x100, &args![]).bool()
}

/// The cell the `TESChildCell` base reports (its virtual at slot 0).
pub(crate) fn save_parent_cell(e: &mut Engine, refr: Ptr<TESObjectREFR>) -> u32 {
    e.vcall(refr.addr() + CHILD_CELL_OFFSET, 0, &args![]).u32()
}

pub(crate) fn global_ptr(e: &Engine, addr: u32) -> u32 {
    e.global::<u32>(addr)
}

/// `BGSSaveLoadReferencesMap::Lookup(old, &new)` (`00853130`, on the map):
/// the new pointer for `old`, 0 when it has none.
pub(crate) fn lookup_new_reference(e: &mut Engine, map: u32, old: u32) -> u32 {
    e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), 0);
        let found = typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(map),
                crate::word_as(old),
                crate::word_as(out)
            )
        )
        .into_ret()
        .bool();
        if found {
            e.mem.u32(out.addr())
        } else {
            0
        }
    })
}

/// [`lookup_new_reference`], cast to `TESObjectREFR`; 0 when either fails.
pub(crate) fn resolve_reference(e: &mut Engine, map: u32, old: u32) -> u32 {
    let new = lookup_new_reference(e, map, old);
    if new == 0 {
        return 0;
    }
    dynamic_cast(e, new, TYPE_TES_OBJECT_REFR)
}

/// The body of `TESObjectREFR::Load` (`0055af90`): `id_slot` is the stack word
/// `TESFile::GetChunkData` writes the base object's form ID to.
pub(crate) fn load_record(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
    file: u32,
    id_slot: u32,
) -> bool {
    let me = this.addr();
    let data = this.at(TESObjectREFR::data);
    e.with_stack(0x18, |e, scratch| {
        typed_call!(
            crate::pathing::FAMILY,
            0x0069_2710,
            crate::pathing::arrays::element_ctor_2710(e, crate::word_as(scratch))
        );
    });
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), crate::word_as(0u32))
    );
    let mut base_missing = false;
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

    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) {
        let cell = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_d460,
            crate::extra_data::packages::persistent_cell(e, crate::word_as(me + EXTRA_OFFSET))
        )
        .into_ret()
        .u32();
        let loading = global_ptr(e, GLOBAL_LOADING_OBJECT);
        if loading == 0
            || !typed_call!(
                crate::extra_data::FAMILY,
                0x0041_21b0,
                crate::extra_data::copy::thread_flag_4(e, crate::word_as(loading))
            )
            .into_ret()
            .bool()
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_b0b0,
                crate::cell_refs::refr_members::restore_leveled_creature_original_base(
                    e,
                    crate::word_as(this)
                )
            );
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_fae0,
            crate::cell_refs::extra_list::remove_all(
                e,
                crate::word_as(me + EXTRA_OFFSET),
                crate::word_as(1u32)
            )
        );
        if cell != 0 {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_d390,
                crate::extra_data::packages::set_persistent_cell(
                    e,
                    crate::word_as(me + EXTRA_OFFSET),
                    crate::word_as(cell)
                )
            );
        }
        return typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this)) != 0;
    }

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
        if EXTRA_DATA_CHUNKS.contains(&chunk) {
            let list = extra_list(e, me);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_44a0,
                crate::extra_data::load::load_chunk(
                    e,
                    crate::word_as(list),
                    crate::word_as(file),
                    crate::word_as(this)
                )
            );
        } else if chunk == tag(b"EDID") {
            let size = typed_call!(
                crate::forms::FAMILY,
                0x0040_1660,
                crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
            )
            .into_ret()
            .u32();
            // `_alloca(chunk size)`
            e.with_stack(size.max(1), |e, text| {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(text),
                        crate::word_as(0x200u32)
                    )
                );
                e.vcall(me, 0x134, &args![text]);
            });
        } else if chunk == tag(b"OBND") {
            e.vcall(me, 0xe0, &args![file]);
        } else if chunk == tag(b"XSCL") {
            typed_call!(
                crate::forms::FAMILY,
                0x0047_27f0,
                crate::forms::operations::tes_file_get_chunk_data(
                    e,
                    crate::word_as(file),
                    crate::word_as(me + 0x3c)
                )
            );
        } else if chunk == tag(b"NAME") {
            typed_call!(
                crate::forms::FAMILY,
                0x0047_27f0,
                crate::forms::operations::tes_file_get_chunk_data(
                    e,
                    crate::word_as(file),
                    crate::word_as(id_slot)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(id_slot),
                    crate::word_as(file)
                )
            );
            let form_id = e.mem.u32(id_slot);
            let form = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
            )
            .into_ret()
            .u32();
            let base = dynamic_cast(e, form, TYPE_TES_BOUND_OBJECT);
            let mut accept = true;
            let current = e.get(data, OBJ_REFR::pObjectReference);
            let loading = global_ptr(e, GLOBAL_LOADING_OBJECT);
            if !current.is_null()
                && typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_21b0,
                    crate::extra_data::copy::thread_flag_4(e, crate::word_as(loading))
                )
                .into_ret()
                .bool()
            {
                let current_id =
                    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, current));
                let handler = global_ptr(e, GLOBAL_DATA_HANDLER);
                if typed_call!(
                    crate::save::FAMILY,
                    0x0046_9860,
                    crate::save::refs::is_created_id(
                        e,
                        crate::word_as(handler),
                        crate::word_as(current_id)
                    )
                )
                .into_ret()
                .bool()
                {
                    accept = false;
                }
            }
            if accept {
                e.set(data, OBJ_REFR::pObjectReference, Ptr::new(base));
                if base == 0 {
                    let my_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                    e.call(MESSAGE, &args![MISSING_BASE_FORMAT, form_id, my_id]);
                    base_missing = true;
                }
            }
        } else if chunk == tag(b"ONAM") {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_2d50,
                crate::cell_refs::object_refr_p4::fn_00572d50(
                    e,
                    crate::word_as(this),
                    crate::word_as(8u32)
                )
            );
        } else if chunk == tag(b"DATA") {
            if !base_missing {
                e.with_stack(0x18, |e, buffer| {
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x0069_2710,
                        crate::pathing::arrays::element_ctor_2710(e, crate::word_as(buffer))
                    );
                    e.vcall(me, 0xc4, &args![0u32]);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(buffer),
                            crate::word_as(0x18u32)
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
                            crate::pathing::FAMILY,
                            0x0069_3dc0,
                            crate::pathing::navmesh_loadsave::data_chunk_byte_swap(
                                e,
                                crate::word_as(buffer)
                            )
                        );
                    }
                    for i in 0..3 {
                        let position = e.mem.u32(buffer.addr() + 4 * i);
                        e.mem.set_u32(me + 0x30 + 4 * i, position);
                        let rotation = e.mem.u32(buffer.addr() + 0xc + 4 * i);
                        e.mem.set_u32(me + 0x24 + 4 * i, rotation);
                    }
                });
            }
        } else if chunk == tag(b"RCLR") {
            // skipped
        } else {
            e.call(MESSAGE, &args![LOAD_TERMINATED_MESSAGE]);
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

    let list = extra_list(e, me);
    let patrol = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_fe90,
        crate::extra_data::rooms::patrol_ref_data(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    if patrol != 0 {
        let script = typed_call!(
            crate::ai::FAMILY,
            0x008d_0430,
            crate::ai::base_process::running_package_word(e, crate::word_as(patrol))
        )
        .into_ret()
        .u32();
        if script != 0 {
            let info = typed_call!(
                crate::scripts::FAMILY,
                0x0050_0940,
                crate::scripts::run::plus_18(e, crate::word_as(script))
            )
            .into_ret()
            .u32();
            if e.mem.u32(info + 8) == 0
                && typed_call!(
                    crate::ai_queries::FAMILY,
                    0x0055_b980,
                    crate::ai_queries::queries::word_at_2c(
                        e,
                        crate::word_as(Ptr::<()>::new(script))
                    )
                )
                .into_ret()
                .u32()
                    != 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_b9a0,
                    crate::cell_refs::fields::tesobjectrefr_read_u8_at_2a(
                        e,
                        crate::word_as(Ptr::<()>::new(script))
                    )
                )
                .into_ret()
                .u8()
                    == 0
            {
                e.with_stack(8, |e, text| {
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0040_37b0,
                        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
                    );
                    let name = e.vcall(me, 0x130, &args![]).u32();
                    e.call(
                        STRING_FORMAT,
                        &args![text, PATROL_NOT_COMPILED_FORMAT, name],
                    );
                    let line = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
                    e.call(MESSAGE, &args![line]);
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0040_37d0,
                        crate::magic::lifecycle::destruct(e, crate::word_as(text))
                    );
                });
            }
        }
    }
    !e.get(data, OBJ_REFR::pObjectReference).is_null()
}

/// `Get3D` (virtual at +0x1d0): the reference's loaded 3D, null when none.
pub(crate) fn get_3d(e: &mut Engine, refr: u32) -> u32 {
    e.vcall(refr, 0x1d0, &args![]).u32()
}

/// The reference's world position as `GetLocationOnReference`-style
/// accessor (virtual at +0x1f4, returns `&data.Location`).
pub(crate) fn location_of(e: &mut Engine, refr: u32) -> u32 {
    e.vcall(refr, 0x1f4, &args![]).u32()
}

/// The tail the collision reset shares between `Copy`'s places: resets the
/// 3D node's simulation (`00c6bd00(node, 1)`), then gives it a zero velocity
/// (`NiPoint3(0, 0, 0)` built at `scratch`, 12 bytes).
pub(crate) fn reset_collision(e: &mut Engine, refr: u32, scratch: u32) {
    let node = get_3d(e, refr);
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_bd00,
        crate::havok::shape_resources::bhk_ni_collision_object_reset_sim(
            e,
            crate::word_as(node),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0043_d410,
        crate::game_update::frame::update_data_new(
            e,
            crate::word_as(scratch),
            crate::word_as(0.0f32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let node = get_3d(e, refr);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_9c60,
        crate::scene::walk::update(e, crate::word_as(node), crate::word_as(scratch))
    );
}

/// One pass over the water-light list of `source`'s extra data for `Copy`:
/// every `(light owner, ...)` entry has its light moved: with `remove` the
/// light is taken out of the shadow scene (`ShadowSceneNode::RemoveLight`
/// after a membership test), without it the light is added
/// (`0057c730`). Each entry is finally pointed at `this`
/// (`ExtraDataList::SetWaterLightRef`, `0041f840`, with `remove` as flag).
pub(crate) fn move_water_lights(e: &mut Engine, this: u32, source_list: u32, remove: bool) {
    let list = extra_list(e, source_list);
    let mut node = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_f810,
        crate::extra_data::rooms::lit_water_refs(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    loop {
        if node == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let own_list = extra_list(e, this);
        let light = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8250,
            crate::extra_data::access::light(e, crate::word_as(own_list))
        )
        .into_ret()
        .u32();
        if light != 0 && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, light)) != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let owner = e.mem.u32(slot);
            if get_3d(e, owner) != 0 {
                let scene = global_ptr(e, GLOBAL_TEMP_REFR_MANAGER);
                if typed_call!(
                    crate::multibound::FAMILY,
                    0x0070_ec90,
                    crate::multibound::getters::word_at_64(e, crate::word_as(scene))
                )
                .into_ret()
                .u32()
                    != 0
                {
                    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                    let owner = e.mem.u32(slot);
                    let scene_node = typed_call!(
                        crate::multibound::FAMILY,
                        0x0070_ec90,
                        crate::multibound::getters::word_at_64(e, crate::word_as(scene))
                    )
                    .into_ret()
                    .u32();
                    let attached = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004e_8030,
                        crate::cell_refs::components::teswater_update_node_first_child(
                            e,
                            crate::word_as(scene_node),
                            crate::word_as(owner)
                        )
                    )
                    .into_ret()
                    .u32();
                    let parent = typed_call!(
                        crate::magic::FAMILY,
                        0x0040_30b0,
                        crate::magic::alchemy_item::addiction_item(e, crate::word_as(attached))
                    )
                    .into_ret()
                    .u32();
                    if parent != 0
                        && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, parent))
                            == 0xd
                    {
                        let lights = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x00a5_9d30,
                            crate::cell_refs::scenegraph::get_property(
                                e,
                                crate::word_as(attached),
                                crate::word_as(3u32)
                            )
                        )
                        .into_ret()
                        .u32();
                        let handle =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, light));
                        e.with_stack(4, |e, slot| {
                            e.mem.set_u32(slot.addr(), handle);
                            if remove {
                                if typed_call!(crate::dispatch::FAMILY, 0x0049_c680, crate::dispatch::refs::list_find(e, crate::word_as(lights + 0x128), crate::word_as(slot), crate::word_as(0u32))).into_ret().u32()
                                    == 0
                                {
                                    let handle = typed_call!(
                                        leaf::FAMILY,
                                        0x0055_9450,
                                        leaf::word_at_0(e, light)
                                    );
                                    e.mem.set_u32(slot.addr(), handle);
                                    typed_call!(crate::scene::FAMILY, 0x004e_d8c0, crate::scene::unplaced_a_004::list_push_item(e, crate::word_as(lights + 0x128), crate::word_as(slot)));
                                    e.mem.set_u8(lights + 0x83, 1);
                                }
                                let handle = typed_call!(
                                    leaf::FAMILY,
                                    0x0055_9450,
                                    leaf::word_at_0(e, light)
                                );
                                let manager = typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, crate::word_as(0u32))).into_ret().u32();
                                typed_call!(crate::scene_node::FAMILY, 0x00b5_eed0, crate::scene_node::lists::remove_light(e, crate::word_as(manager), crate::word_as(handle)));
                            } else {
                                typed_call!(crate::cell_refs::FAMILY, 0x0057_c730, crate::cell_refs::reference_lifecycle::tesobjectrefr_update_frame_bytes_3(e, crate::word_as(lights + 0x128), crate::word_as(slot)));
                            }
                        });
                    }
                }
            }
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        let item_extra = extra_list(e, item);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_f840,
            crate::extra_data::rooms::set_water_light_ref(
                e,
                crate::word_as(item_extra),
                crate::word_as(this),
                crate::word_as(remove as u32)
            )
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

/// Whether a `float` coordinate is finite and not a NaN, by the CRT's
/// `_finite` (`00ec7595`) and `_isnan` (`00ec75b1`), which take a `double`.
pub(crate) fn is_not_finite(e: &mut Engine, bits: u32) -> bool {
    let value = (f32::from_bits(bits) as f64).to_bits();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_7595,
        crate::crt::math::finite(e, value as u32, (value >> 32) as u32)
    ) == 0
}

pub(crate) fn is_nan_float(e: &mut Engine, bits: u32) -> bool {
    let value = (f32::from_bits(bits) as f64).to_bits();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_75b1,
        crate::crt::math::isnan(e, value as u32, (value >> 32) as u32)
    ) != 0
}

/// `_finite` on all three, then `_isnan` on all three, as `InitItem` tests
/// a position or a rotation; true when any is infinite or a NaN.
pub(crate) fn vector_is_corrupt(e: &mut Engine, at: u32) -> bool {
    let words = [e.mem.u32(at), e.mem.u32(at + 4), e.mem.u32(at + 8)];
    words.iter().any(|w| is_not_finite(e, *w)) || words.iter().any(|w| is_nan_float(e, *w))
}

/// Overwrites three dwords at `at` with the zero vector the game keeps at
/// `011f426c`.
pub(crate) fn reset_vector(e: &mut Engine, at: u32) {
    for i in 0..3 {
        let word = e.global::<u32>(ZERO_VECTOR + 4 * i);
        e.mem.set_u32(at + 4 * i, word);
    }
}

/// `00401280` on the reference (the editor id `InitItem`'s error text names), or the answer of
/// JohnnyGuitar NVSE's getter seam at that call (`site`) while its row is on.
fn ref_name_at(e: &mut Engine, site: u32, this: Ptr<TESObjectREFR>) -> u32 {
    match e.site(site, &[this.addr()]) {
        Some(name) => name,
        None => typed_call!(
            crate::ai::FAMILY,
            0x0040_1280,
            crate::ai::base_process::empty_name(e, crate::word_as(this))
        )
        .into_ret()
        .u32(),
    }
}

/// The error text `InitItem` writes when its warning count went up, in three
/// shapes: the cell is a plain one (`00425fd0` holds), the cell has
/// coordinates in a world, or there is no cell.
pub(crate) fn report_init_item_errors(e: &mut Engine, this: Ptr<TESObjectREFR>) {
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if cell != 0 {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        )
        .into_ret()
        .bool()
        {
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
            let cell_for_id = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let cell_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, cell_for_id));
            let cell_name = e.vcall(cell, 0x130, &args![]).u32();
            let ref_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
            // JohnnyGuitar NVSE's getter seam at the call `0x0055_df83`.
            let ref_name = ref_name_at(e, 0x0055_df83, this);
            let base_again = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
            let base_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base_again));
            let base_name = e.vcall(base, 0x130, &args![]).u32();
            e.call(
                MESSAGE,
                &args![
                    INIT_ITEM_ERROR_CELL,
                    base_name,
                    base_id,
                    ref_name,
                    ref_id,
                    cell_name,
                    cell_id
                ],
            );
            return;
        }
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if cell != 0 {
        let world = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        let world_again = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        let world_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, world_again));
        let world_name = e.vcall(world, 0x130, &args![]).u32();
        let cell_for_y = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let y = typed_call!(
            crate::game_update::FAMILY,
            0x0054_4c60,
            crate::game_update::frame::cell_grid_y(e, crate::word_as(cell_for_y))
        )
        .into_ret()
        .u32();
        let cell_for_x = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let x = typed_call!(
            crate::game_update::FAMILY,
            0x0054_4c30,
            crate::game_update::frame::cell_grid_x(e, crate::word_as(cell_for_x))
        )
        .into_ret()
        .u32();
        let cell_for_id = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let cell_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, cell_for_id));
        let cell_name = e.vcall(cell, 0x130, &args![]).u32();
        let ref_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        // JohnnyGuitar NVSE's getter seam at the call `0x0055_e076`.
        let ref_name = ref_name_at(e, 0x0055_e076, this);
        let base_again = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        let base_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base_again));
        let base_name = e.vcall(base, 0x130, &args![]).u32();
        e.call(
            MESSAGE,
            &args![
                INIT_ITEM_ERROR_WORLD,
                base_name,
                base_id,
                ref_name,
                ref_id,
                cell_name,
                cell_id,
                x,
                y,
                world_name,
                world_id
            ],
        );
    } else {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        let ref_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        // JohnnyGuitar NVSE's getter seam at the call `0x0055_e0cc`.
        let ref_name = ref_name_at(e, 0x0055_e0cc, this);
        let base_again = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        let base_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base_again));
        let base_name = e.vcall(base, 0x130, &args![]).u32();
        e.call(
            MESSAGE,
            &args![
                INIT_ITEM_ERROR_NO_CELL,
                base_name,
                base_id,
                ref_name,
                ref_id
            ],
        );
    }
}

// Typed from 0055a430
/// The body of `~TESObjectREFR` (the destructor `0055a3d0` calls). Resets the
/// vtables, takes the reference out of everything that tracks it (furniture
/// users, the garbage collector, the terrain tree, water lists, process
/// lists, the player's follower and enemy slots, `ExtraDataList`
/// cross-links, the parent and persistent cells and the navmesh obstacle
/// manager), clears the data (`0055ad20`) and runs the `ExtraDataList` and
/// `TESForm` destructors.
///
/// The compiler's exception-unwinding frame is not translated.
pub fn fn_0055a430(e: &mut Engine, this: Ptr<TESObjectREFR>) {
    let me = this.addr();
    e.mem.set_u32(me, REFR_VTABLE);
    e.set(this, TESObjectREFR::vfptrTESChildCell, CHILD_CELL_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0057_acc0,
        crate::dispatch::forward::tesobjectrefr_forward_7(e, crate::word_as(this))
    );

    // JIP LN NVSE's `DestroyRefrHook` (step 3.9 H24, JIP's own) replaces this call
    // (`0x55A488`): it drops the reference's own name, model path and aux variables and answers
    // the same furniture test; the seam answers it. One load while JIP is not installed.
    let jip = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x0055_a488, &[me])
    } else {
        None
    };
    let is_furniture = match jip {
        Some(answer) => answer & 0xff != 0,
        None => typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8680,
            crate::cell_refs::methods::tes_object_refr_is_furniture(e, crate::word_as(this))
        )
        .into_ret()
        .bool(),
    };
    if is_furniture {
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_38e0,
            crate::game_update::tes_helpers::enter_critical_section(
                e,
                crate::word_as(OBJECT_FURNITURE_MANAGER),
                crate::word_as(0u32)
            )
        );
        let stored = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(OBJECT_ACTOR_LISTS))
        )
        .into_ret()
        .u32();
        e.set_global(GLOBAL_STORED_BY_825C00, stored);
        let mut node = typed_call!(
            crate::ai::FAMILY,
            0x0096_e290,
            crate::ai::process_lists::alive_actor_list(e, crate::word_as(OBJECT_PROCESS_LISTS))
        )
        .into_ret()
        .u32();
        while node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let item = e.mem.u32(slot);
            if item != 0 && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, item)) != 0 {
                let target = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, item));
                e.vcall(target, 0x4cc, &args![this]);
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        typed_call!(
            crate::main_unit::FAMILY,
            0x0082_f1f0,
            crate::main_unit::lifecycle::invoke_leave_critical_section(
                e,
                crate::word_as(OBJECT_FURNITURE_MANAGER)
            )
        );
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(this))
    )
    .into_ret()
    .i32()
        == 0x27
    {
        let stored = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(OBJECT_ACTOR_LISTS))
        )
        .into_ret()
        .u32();
        e.set_global(GLOBAL_STORED_BY_825C00, stored);
    }
    // GarbageCollector::Remove (cdecl)
    e.call(0x0086_8270, &args![this]);

    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this)) != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_9580,
            crate::cell_refs::fields::tesobjectcell_test_bit_6_at_8(e, crate::word_as(base))
        )
        .into_ret()
        .bool()
        {
            let world = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .u32();
            if world != 0
                && typed_call!(
                    crate::game_update::FAMILY,
                    0x0058_6170,
                    crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world))
                )
                .into_ret()
                .u32()
                    != 0
            {
                let terrain = typed_call!(
                    crate::game_update::FAMILY,
                    0x0058_6170,
                    crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::distant_terrain::FAMILY,
                    0x006f_cf30,
                    crate::distant_terrain::terrain_manager::release_tree(
                        e,
                        crate::word_as(terrain),
                        crate::word_as(this)
                    )
                );
            }
        }
    }

    let loaded = e.get(this, TESObjectREFR::pLoadedData);
    if !loaded.is_null() {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let tes = if cell != 0 {
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::game_update::FAMILY,
                0x0045_43c0,
                crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
            )
            .into_ret()
            .u32()
        } else {
            0
        };
        if tes != 0 {
            let phantom = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, loaded.addr() + 0x18)
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0053_80d0,
                crate::forms::unplaced_a_005::creature_notes_misc::vcall_slot_a0_or_zero(
                    e,
                    crate::word_as(tes),
                    crate::word_as(phantom)
                )
            );
        }
        let loaded = e.get(this, TESObjectREFR::pLoadedData);
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(loaded.addr() + 0x18),
                crate::word_as(0u32)
            )
        );
    }

    let save_load = global_ptr(e, GLOBAL_SAVE_LOAD);
    let saved_version = typed_call!(
        crate::save::FAMILY,
        0x008a_81c0,
        crate::save::load_form_buffer::get_version(e, crate::word_as(save_load))
    )
    .into_ret()
    .u8();
    typed_call!(
        crate::dispatch::FAMILY,
        0x008a_8150,
        crate::dispatch::lifecycle::set_field_1c(
            e,
            crate::word_as(save_load),
            crate::word_as(0u32)
        )
    );

    if !typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_6760,
            crate::cell_refs::reference_updates::tes_object_refr_clean_up_traps(
                e,
                crate::word_as(this)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x008d_15b0,
            crate::ai::run_008d10e0::add_to_process_list(e, crate::word_as(this))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0086_23a0,
            crate::forms::record_streams::tessaveloadgame_invoke_array_remove_at(
                e,
                crate::word_as(save_load),
                crate::word_as(this)
            )
        );
        let data_handler = global_ptr(e, GLOBAL_DATA_HANDLER);
        if !typed_call!(
            crate::extra_data::FAMILY,
            0x0042_26e0,
            crate::extra_data::followers::clearing_data(e, crate::word_as(data_handler))
        )
        .into_ret()
        .bool()
        {
            let enable_parent = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_a9f0,
                crate::cell_refs::refr_members::enable_state_parent(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if enable_parent != 0 {
                let extra = extra_list(e, enable_parent);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_dda0,
                    crate::extra_data::links::remove_enable_child(
                        e,
                        crate::word_as(extra),
                        crate::word_as(this)
                    )
                );
            }
            let mut node = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_ac90,
                crate::cell_refs::refr_members::enable_children(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            while node != 0
                && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let child = e.mem.u32(slot);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_aa10,
                    crate::cell_refs::refr_members::set_enable_state_parent(
                        e,
                        crate::word_as(child),
                        crate::word_as(0u32)
                    )
                );
                node = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_ac90,
                    crate::cell_refs::refr_members::enable_children(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
            }
        }
        let extra = extra_list(e, me);
        let dropper = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_de00,
            crate::extra_data::links::item_dropper(e, crate::word_as(extra))
        )
        .into_ret()
        .u32();
        if dropper != 0 {
            let dropper_extra = extra_list(e, dropper);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_e0d0,
                crate::extra_data::links::remove_dropped_item(
                    e,
                    crate::word_as(dropper_extra),
                    crate::word_as(this)
                )
            );
        }
        let extra = extra_list(e, me);
        let mut node = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_df90,
            crate::extra_data::links::dropped_item_list(e, crate::word_as(extra))
        )
        .into_ret()
        .u32();
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let dropped = e.mem.u32(slot);
            let dropped_extra = extra_list(e, dropped);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_de40,
                crate::extra_data::links::add_dropped_item(
                    e,
                    crate::word_as(dropped_extra),
                    crate::word_as(0u32)
                )
            );
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let dropped = e.mem.u32(slot);
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7790,
                crate::cell_refs::refr_ownership::owner(e, crate::word_as(dropped))
            )
            .into_ret()
            .u32()
                == me
            {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let dropped = e.mem.u32(slot);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7c50,
                    crate::cell_refs::refr_ownership::clear_ownership(e, crate::word_as(dropped))
                );
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        let data_handler = global_ptr(e, GLOBAL_DATA_HANDLER);
        if !typed_call!(
            crate::extra_data::FAMILY,
            0x0042_26e0,
            crate::extra_data::followers::clearing_data(e, crate::word_as(data_handler))
        )
        .into_ret()
        .bool()
        {
            let extra = extra_list(e, me);
            let ash_pile = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_e310,
                crate::extra_data::links::ash_pile_ref(e, crate::word_as(extra))
            )
            .into_ret()
            .u32();
            if ash_pile != 0 {
                let ash_extra = extra_list(e, ash_pile);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_e340,
                    crate::extra_data::links::set_ash_pile_ref(
                        e,
                        crate::word_as(ash_extra),
                        crate::word_as(0u32)
                    )
                );
            }
            let extra = extra_list(e, me);
            let mut node = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_f170,
                crate::extra_data::rooms::reflector_refs(e, crate::word_as(extra))
            )
            .into_ret()
            .u32();
            while node != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                if e.mem.u32(slot) == 0 {
                    break;
                }
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let entry = e.mem.u32(slot);
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                let first = e.mem.u32(entry);
                let first_extra = extra_list(e, first);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_f4c0,
                    crate::extra_data::rooms::set_reflected_flag_1(
                        e,
                        crate::word_as(first_extra),
                        crate::word_as(this),
                        crate::word_as(0u32)
                    )
                );
                let first_extra = extra_list(e, first);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_f650,
                    crate::extra_data::rooms::set_reflected_flag_2(
                        e,
                        crate::word_as(first_extra),
                        crate::word_as(this),
                        crate::word_as(0u32)
                    )
                );
            }
            // Script::RemoveDelayedScriptActionReference (cdecl)
            typed_call!(
                crate::scripts::FAMILY,
                0x005a_a5d0,
                crate::scripts::tesscript::script_remove_delayed_script_action_reference(
                    e,
                    crate::word_as(this)
                )
            );
            for getter in [WATER_LIST_A_GETTER, WATER_LIST_B_GETTER] {
                let list = e.call(getter, &args![]).u32();
                e.with_stack(4, |e, local| {
                    e.mem.set_u32(local.addr(), me);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5330,
                        crate::ai::combat_behavior::remove_list_item_by_pointer(
                            e,
                            crate::word_as(list),
                            crate::word_as(local)
                        )
                    );
                });
            }
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_4d80,
                crate::cell_refs::refr_lifecycle::targeted(e, crate::word_as(this))
            )
            .into_ret()
            .bool()
            {
                let kind = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1170,
                    crate::dispatch::form_words::byte_at_4(e, crate::word_as(this))
                )
                .into_ret()
                .i32();
                let player = global_ptr(e, GLOBAL_PLAYER);
                if (0x3b..=0x3c).contains(&kind) {
                    e.call(0x0096_3d60, &args![player, this]);
                } else {
                    typed_call!(
                        crate::process::FAMILY,
                        0x0097_6680,
                        crate::process::forget::reference_destructed(
                            e,
                            crate::word_as(OBJECT_PROCESS_LISTS),
                            crate::word_as(this)
                        )
                    );
                    e.call(0x0096_3d60, &args![player, this]);
                    typed_call!(
                        crate::process::FAMILY,
                        0x0096_f600,
                        crate::process::forget::null_out_target_ref(
                            e,
                            crate::word_as(OBJECT_PROCESS_LISTS),
                            crate::word_as(this),
                            crate::word_as(1u32)
                        )
                    );
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0097_5320,
                        crate::ai::process_lists::fn_00975320(
                            e,
                            crate::word_as(OBJECT_PROCESS_LISTS),
                            crate::word_as(this)
                        )
                    );
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0097_8660,
                        crate::ai::process_lists::fn_00978660(
                            e,
                            crate::word_as(OBJECT_PROCESS_LISTS),
                            crate::word_as(this)
                        )
                    );
                }
            }
            if !typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_25b0,
                crate::cell_refs::kind_3d_to_40_or_69(e, crate::word_as(this))
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0097_49b0,
                    crate::ai::process_lists::fn_009749b0(
                        e,
                        crate::word_as(OBJECT_PROCESS_LISTS),
                        crate::word_as(this)
                    )
                );
            }
        }
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_abe0,
            crate::cell_refs::fields::tesobjectrefr_test_bit_22_at_8(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
        {
            let player = global_ptr(e, GLOBAL_PLAYER);
            e.inline_helper()
                .call(0x0055_ac40, &args![Ptr::<()>::new(player), this]);
        }
        let data_handler = global_ptr(e, GLOBAL_DATA_HANDLER);
        if !typed_call!(
            crate::extra_data::FAMILY,
            0x0042_26e0,
            crate::extra_data::followers::clearing_data(e, crate::word_as(data_handler))
        )
        .into_ret()
        .bool()
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8680,
                crate::cell_refs::methods::tes_object_refr_is_furniture(e, crate::word_as(this))
            )
            .into_ret()
            .bool()
        {
            let manager = global_ptr(e, GLOBAL_TEMP_REFR_MANAGER);
            let list: Ptr = typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_ac00,
                crate::cell_refs::fields::tesobjectrefr_member_address_at_94(
                    e,
                    crate::word_as(Ptr::<()>::new(manager))
                )
            )
            .into_ret()
            .ptr();
            e.with_stack(4, |e, local| {
                e.mem.set_u32(local.addr(), me);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(list),
                        crate::word_as(local)
                    )
                );
            });
        }
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_2370,
            crate::cell_refs::fields::tes_test_bit_24_at_8(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0047_7410,
                crate::dispatch::forward::bgsdestructibleobjectform_forward_map_remove_at(
                    e,
                    crate::word_as(this)
                )
            );
        }
    }

    let linked = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9b80,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .u32();
    if linked != 0 {
        let linked_extra = extra_list(e, linked);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_e600,
            crate::extra_data::links::remove_linked_ref_child(
                e,
                crate::word_as(linked_extra),
                crate::word_as(this)
            )
        );
    }
    let extra = extra_list(e, me);
    let mut node = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_e500,
        crate::extra_data::links::linked_ref_children(e, crate::word_as(extra))
    )
    .into_ret()
    .u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let child = e.mem.u32(slot);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9ba0,
            crate::cell_refs::reference_streams::tesobjectrefr_invoke_extra_set_link_c(
                e,
                crate::word_as(child),
                crate::word_as(0u32)
            )
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let extra = extra_list(e, me);
    let mut node = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_e780,
        crate::extra_data::links::activate_parents(e, crate::word_as(extra))
    )
    .into_ret()
    .u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(slot);
        let first = e.mem.u32(entry);
        let first_extra = extra_list(e, first);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_ef20,
            crate::extra_data::links::remove_activate_child(
                e,
                crate::word_as(first_extra),
                crate::word_as(this)
            )
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let extra = extra_list(e, me);
    let mut node = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_eda0,
        crate::extra_data::links::activate_children(e, crate::word_as(extra))
    )
    .into_ret()
    .u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(slot);
        let first = e.mem.u32(entry);
        let first_extra = extra_list(e, first);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_e960,
            crate::extra_data::links::remove_activate_parent(
                e,
                crate::word_as(first_extra),
                crate::word_as(this)
            )
        );
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }

    // TESObjectREFR::SetDelete(true), then ClearData (direct, not virtual)
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_4930,
        crate::cell_refs::refr_lifecycle::set_delete(e, crate::word_as(this), crate::word_as(1u32))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_ad20,
        crate::cell_refs::components::tes_object_refr_clear_data(e, crate::word_as(this))
    );

    let parent = e.get(this, TESObjectREFR::pParentCell);
    if !parent.is_null() {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ca90,
            crate::cell_refs::scene_effects::tes_object_cell_remove_reference(
                e,
                crate::word_as(parent),
                crate::word_as(this)
            )
        );
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_53d0,
        crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        let data_handler = global_ptr(e, GLOBAL_DATA_HANDLER);
        if data_handler != 0
            && !typed_call!(
                crate::extra_data::FAMILY,
                0x0042_26e0,
                crate::extra_data::followers::clearing_data(e, crate::word_as(data_handler))
            )
            .into_ret()
            .bool()
        {
            let persistent = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5dc0,
                crate::cell_refs::reference_streams::tes_child_cell_query_get_ref_persists(
                    e,
                    crate::word_as(me + CHILD_CELL_OFFSET)
                )
            )
            .into_ret()
            .u32();
            if persistent != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_ca90,
                    crate::cell_refs::scene_effects::tes_object_cell_remove_reference(
                        e,
                        crate::word_as(persistent),
                        crate::word_as(this)
                    )
                );
            }
        }
    }
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this)) != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_4bc0,
            crate::cell_refs::refr_lifecycle::base_slot_b0(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
    {
        let manager = typed_call!(
            crate::pathing::FAMILY,
            0x006c_0720,
            crate::pathing::obstacle_manager::instance(e)
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_0c80,
            crate::pathing::obstacle_ops::remove_obstacle_for_reference(
                e,
                crate::word_as(manager),
                crate::word_as(this)
            )
        );
    }
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this)) != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
        )
        .into_ret()
        .i32()
            == 0x1c
        {
            let manager = typed_call!(
                crate::pathing::FAMILY,
                0x006c_0720,
                crate::pathing::obstacle_manager::instance(e)
            )
            .addr();
            typed_call!(
                crate::pathing::FAMILY,
                0x006c_1060,
                crate::pathing::obstacle_ops::door_gone(
                    e,
                    crate::word_as(manager),
                    crate::word_as(this)
                )
            );
        }
    }
    // Interface::... (cdecl)
    e.call(0x0070_5b30, &args![this]);
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_ac70,
        crate::cell_refs::fields::tesobjectrefr_read_global_u32(e)
    ) == me
    {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_ac80,
            crate::cell_refs::methods::tesobjectrefr_initialize_globals_global_last_refr(e)
        );
    }
    let data_handler = global_ptr(e, GLOBAL_DATA_HANDLER);
    if !typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(data_handler))
    )
    .into_ret()
    .bool()
    {
        if e.call(0x0070_38d0, &args![]).u32() == me {
            // Interface::SetEnemyActor(0) (cdecl)
            e.call(0x0070_38b0, &args![0u32]);
        }
        let player = global_ptr(e, GLOBAL_PLAYER);
        if player != 0 {
            e.call(0x0096_2cd0, &args![player, this]);
        }
    }
    let player = global_ptr(e, GLOBAL_PLAYER);
    if typed_call!(
        crate::ai::FAMILY,
        0x0089_f4e0,
        crate::ai::actor_p3::fn_0089f4e0(e, crate::word_as(player))
    )
    .into_ret()
    .u32()
        == me
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_ac20,
            crate::cell_refs::fields::tesobjectrefr_write_u32_at_638(
                e,
                crate::word_as(Ptr::<()>::new(player))
            )
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x008a_8150,
        crate::dispatch::lifecycle::set_field_1c(
            e,
            crate::word_as(save_load),
            crate::word_as(saved_version as u32)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0041_03b0,
        crate::cell_refs::extra_list::data_list_drop(e, crate::word_as(me + EXTRA_OFFSET))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 0055ae70
/// `TESObjectREFR::Save` (Xbox PDB), virtual at +0x2c: writes the reference
/// into the open save record. A form flagged deleted (`iFormFlags & 0x20`)
/// is just closed. Otherwise it writes `NAME` (the base object's form ID),
/// the extra data (`00412970`), `XSCL` when the scale is not 1.0, `ONAM` when
/// the extra-data test `00572d30(8)` says so, and `DATA`: position then
/// rotation (24 bytes, byte-swapped around the write when the build swaps
/// endianness).
pub fn tes_object_refr_save(e: &mut Engine, this: Ptr<TESObjectREFR>) {
    let me = this.addr();
    typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5680,
            crate::forms::tesform::close_form(e, crate::word_as(this))
        );
        return;
    }
    let data = this.at(TESObjectREFR::data);
    let base = e.get(data, OBJ_REFR::pObjectReference);
    let base_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base));
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(
            e,
            crate::word_as(tag(b"NAME")),
            crate::word_as(base_id)
        )
    );
    let list = extra_list(e, me);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_2970,
        crate::extra_data::save::save_list(e, crate::word_as(list))
    );
    let scale = e.get(this, TESObjectREFR::fRefScale);
    let one: f64 = e.global(CONSTANT_ONE);
    if scale as f64 != one {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(
                e,
                crate::word_as(tag(b"XSCL")),
                crate::word_as(scale)
            )
        );
    }
    if typed_call!(
        crate::game_update::FAMILY,
        0x0057_2d30,
        crate::game_update::script_blocks::has_action(
            e,
            crate::word_as(this),
            crate::word_as(8u32)
        )
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_56d0,
            crate::forms::tesform::add_chunk(e, crate::word_as(tag(b"ONAM")))
        );
    }
    e.with_stack(0x18, |e, buffer| {
        typed_call!(
            crate::pathing::FAMILY,
            0x0069_2710,
            crate::pathing::arrays::element_ctor_2710(e, crate::word_as(buffer))
        );
        // Position (+0x30) first, then rotation (+0x24), as raw words.
        for i in 0..3 {
            let position = e.mem.u32(me + 0x30 + 4 * i);
            e.mem.set_u32(buffer.addr() + 4 * i, position);
            let rotation = e.mem.u32(me + 0x24 + 4 * i);
            e.mem.set_u32(buffer.addr() + 0xc + 4 * i, rotation);
        }
        if typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::pathing::FAMILY,
                0x0069_3dc0,
                crate::pathing::navmesh_loadsave::data_chunk_byte_swap(e, crate::word_as(buffer))
            );
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(tag(b"DATA")),
                crate::word_as(buffer),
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
                crate::pathing::FAMILY,
                0x0069_3dc0,
                crate::pathing::navmesh_loadsave::data_chunk_byte_swap(e, crate::word_as(buffer))
            );
        }
    });
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 0055af90
/// `TESObjectREFR::Load` (Xbox PDB), virtual at +0x20: reads the reference
/// record from `file`.
///
/// After `TESForm::LoadForm`, a form flagged deleted just drops its extras
/// (keeping the persistent cell) and returns whether it has a base object.
/// Otherwise it reads chunks until the record ends: `NAME` (base object,
/// looked up through the compile index; refused while loading when the
/// existing base is already known; a bad one logs `MASTERFILE: Missing/Invalid
/// base object` and ignores the `DATA` chunk), `XSCL` (scale), `ONAM`,
/// `DATA` (position then rotation, byte-swapped when the build does), `EDID`
/// (editor ID via the virtual at +0x134), `OBND` (virtual at +0xe0) and 76
/// extra-data chunk kinds ([`EXTRA_DATA_CHUNKS`]), which go to
/// `ExtraDataList::Load`. `RCLR` is skipped; an unknown chunk logs `abnormally
/// terminated`. Afterwards a patrol point script that has text but is not
/// compiled is reported. Returns whether the reference has a base object.
///
/// The compiler's exception-unwinding frame is not translated; a local the
/// code sets after `NAME` but never reads is left out. The body is
/// [`load_record`] (a helper kept at the top of the file).
pub fn tes_object_refr_load(e: &mut Engine, this: Ptr<TESObjectREFR>, file: Ptr) -> bool {
    e.with_stack(4, |e, id_slot| {
        load_record(e, this, file.addr(), id_slot.addr())
    })
}

// Typed from 0055b9c0
/// Virtual at +0x44 (`PostDuplicateProcess` in the Xbox PDB order): after a
/// reference has been duplicated through the save/load references map `map`
/// (`BGSSaveLoadReferencesMap`), rewires the duplicate's cross references.
/// For this reference's duplicate `target`: its enable parent (and the
/// parent's children), its other linked reference, the two sets of extra
/// references by slot (0 and 1; 0 to 3), the activate-ref children (with
/// their float), the decal refs, the multi-bound reference, and finally the
/// teleport data (door link), whose destination position is the linked
/// door's position plus the offset of this door's teleport point.
pub fn fn_0055b9c0(e: &mut Engine, this: Ptr<TESObjectREFR>, map: Ptr) {
    let me = this.addr();
    let map = map.addr();
    if map == 0 {
        return;
    }
    let old = lookup_new_reference(e, map, me);
    if old == 0 {
        return;
    }
    let target = dynamic_cast(e, old, TYPE_TES_OBJECT_REFR);
    if target == 0 {
        return;
    }

    let enable_parent = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_a9f0,
        crate::cell_refs::refr_members::enable_state_parent(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if enable_parent != 0 {
        let parent = resolve_reference(e, map, enable_parent);
        if parent != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_aa10,
                crate::cell_refs::refr_members::set_enable_state_parent(
                    e,
                    crate::word_as(target),
                    crate::word_as(parent)
                )
            );
            let flag = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_aa70,
                crate::cell_refs::refr_members::parent_flag_0(e, crate::word_as(this))
            )
            .into_ret()
            .u8();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_aa90,
                crate::cell_refs::refr_members::set_parent_flag_0(
                    e,
                    crate::word_as(target),
                    crate::word_as(flag as u32)
                )
            );
            let parent_extra = extra_list(e, parent);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_dcd0,
                crate::extra_data::links::add_enable_child(
                    e,
                    crate::word_as(parent_extra),
                    crate::word_as(target)
                )
            );
        }
    }

    let linked = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9b20,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_b(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .u32();
    if linked != 0 {
        let resolved = resolve_reference(e, map, linked);
        if resolved != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9b40,
                crate::cell_refs::reference_streams::tesobjectrefr_invoke_extra_set_link_b(
                    e,
                    crate::word_as(target),
                    crate::word_as(resolved)
                )
            );
        }
    }

    let parent_ref = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9b80,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .u32();
    if parent_ref != 0 {
        let resolved = resolve_reference(e, map, parent_ref);
        if resolved != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9ba0,
                crate::cell_refs::reference_streams::tesobjectrefr_invoke_extra_set_link_c(
                    e,
                    crate::word_as(target),
                    crate::word_as(resolved)
                )
            );
            let resolved_extra = extra_list(e, resolved);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_e530,
                crate::extra_data::links::add_linked_ref_child(
                    e,
                    crate::word_as(resolved_extra),
                    crate::word_as(target)
                )
            );
        }
    }

    for slot in 0..2u32 {
        let list = extra_list(e, me);
        let old_ref = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_0bc0,
            crate::extra_data::rooms::portal_word(e, crate::word_as(list), crate::word_as(slot))
        )
        .into_ret()
        .u32();
        if old_ref != 0 {
            let new = lookup_new_reference(e, map, old_ref);
            if new != 0 {
                let resolved = dynamic_cast(e, new, TYPE_TES_OBJECT_REFR);
                if resolved != 0 {
                    let target_extra = extra_list(e, target);
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0042_0a60,
                        crate::extra_data::rooms::set_portal_word(
                            e,
                            crate::word_as(target_extra),
                            crate::word_as(slot),
                            crate::word_as(resolved)
                        )
                    );
                }
            } else {
                // no mapping: the old reference stays
                let target_extra = extra_list(e, target);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_0a60,
                    crate::extra_data::rooms::set_portal_word(
                        e,
                        crate::word_as(target_extra),
                        crate::word_as(slot),
                        crate::word_as(old_ref)
                    )
                );
            }
        }
    }
    for slot in 0..4u32 {
        let list = extra_list(e, me);
        let old_ref = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_0130,
            crate::extra_data::rooms::occlusion_plane_word(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        )
        .into_ret()
        .u32();
        if old_ref != 0 {
            let resolved = resolve_reference(e, map, old_ref);
            if resolved != 0 {
                let target_extra = extra_list(e, target);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_0160,
                    crate::extra_data::rooms::set_occlusion_plane_word(
                        e,
                        crate::word_as(target_extra),
                        crate::word_as(resolved),
                        crate::word_as(slot)
                    )
                );
            }
        }
    }

    let list = extra_list(e, me);
    let mut node = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_e780,
        crate::extra_data::links::activate_parents(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    let mut any = false;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        let old_child = e.mem.u32(entry);
        let child = resolve_reference(e, map, old_child);
        if child != 0 {
            let target_extra = extra_list(e, target);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_e7f0,
                crate::extra_data::links::add_activate_parent(
                    e,
                    crate::word_as(target_extra),
                    crate::word_as(child)
                )
            );
            let value = e.mem.f32(entry + 4);
            let target_extra = extra_list(e, target);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_ea30,
                crate::extra_data::links::set_activate_delay(
                    e,
                    crate::word_as(target_extra),
                    crate::word_as(child),
                    crate::word_as(value)
                )
            );
            any = true;
            let child_extra = extra_list(e, child);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_edd0,
                crate::extra_data::links::add_activate_child(
                    e,
                    crate::word_as(child_extra),
                    crate::word_as(target)
                )
            );
        }
    }
    if any {
        let list = extra_list(e, me);
        let flag = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_eb60,
            crate::extra_data::links::activate_flag(e, crate::word_as(list))
        )
        .into_ret()
        .u8();
        let target_extra = extra_list(e, target);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_eba0,
            crate::extra_data::links::set_activate_flag(
                e,
                crate::word_as(target_extra),
                crate::word_as(flag as u32)
            )
        );
    }

    let list = extra_list(e, me);
    let mut node = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_f050,
        crate::extra_data::links::decal_refs(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(slot);
        let old_decal = e.mem.u32(entry);
        let decal = resolve_reference(e, map, old_decal);
        if decal != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_a470,
                crate::cell_refs::reference_streams::tesobjectrefr_invoke_extra_set_three_words(
                    e,
                    crate::word_as(target),
                    crate::word_as(decal),
                    crate::word_as(entry + 4),
                    crate::word_as(entry + 0x10)
                )
            );
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }

    let bound = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_a990,
        crate::cell_refs::refr_members::merchant_container(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if bound != 0 {
        let resolved = resolve_reference(e, map, bound);
        if resolved != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_a9b0,
                crate::cell_refs::refr_members::set_merchant_container(
                    e,
                    crate::word_as(target),
                    crate::word_as(resolved)
                )
            );
        }
    }

    let teleport = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .u32();
    if teleport == 0 {
        return;
    }
    let door = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, teleport));
    if door == 0 {
        return;
    }
    let resolved = resolve_reference(e, map, door);
    if resolved == 0 {
        return;
    }
    let new_teleport = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e70,
        crate::cell_refs::reference_streams::tes_object_refr_add_teleport(
            e,
            crate::word_as(target)
        )
    )
    .into_ret()
    .u32();
    e.call(0x0053_7e90, &args![new_teleport, resolved]);
    let point = typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(teleport))
    )
    .addr();
    e.with_stack(0x24, |e, frame| {
        let offset = frame.addr();
        let moved = frame.addr() + 0xc;
        let point_copy = frame.addr() + 0x18;
        for i in 0..3 {
            let value = e.mem.u32(point + 4 * i);
            e.mem.set_u32(point_copy + 4 * i, value);
        }
        let door = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, teleport));
        // NiPoint3 offset = (teleport + 4) - door->Location
        let door_location = e.vcall(door, 0x1f4, &args![]).u32();
        let teleport_base = typed_call!(
            crate::ai::FAMILY,
            0x0071_7e50,
            crate::ai::baseprocess::fn_00717e50(e, crate::word_as(teleport))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(teleport_base),
                crate::word_as(offset),
                crate::word_as(door_location)
            )
        );
        // NiPoint3 moved = resolved->Location + offset
        let location = e.vcall(resolved, 0x1f4, &args![]).u32();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(location),
                crate::word_as(moved),
                crate::word_as(offset)
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x006f_4ed0,
            crate::pathing::virtual_node::copy_point_to_location(
                e,
                crate::word_as(new_teleport),
                crate::word_as(moved)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_a280,
            crate::cell_refs::reference_updates::teleportdata_initialize_offset(
                e,
                crate::word_as(new_teleport),
                crate::word_as(point_copy)
            )
        );
    });
}

// Typed from 0055c050
/// `TESObjectREFR::CreateDuplicateForm` (Xbox PDB), virtual at +0x40: sets
/// aside eight of the reference's extras (teleport, enable-state parent,
/// random teleport marker, two kinds of type 0x51, decal refs, merchant
/// container and multi-bound ref), clears its parent cell, duplicates the
/// form through `TESForm::CreateDuplicateForm` (`004867a0`, with the second
/// argument `map`) and puts the extras and the parent cell back. The copy
/// gets its 3D dropped (`Set3D(0, 1)`) and is made non-persistent.
pub fn tes_object_refr_create_duplicate_form(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
    _unused: u32,
    map: Ptr,
) -> Ptr<TESObjectREFR> {
    let me = this.addr();
    const SET_ASIDE: [(u32, u32); 8] = [
        (0x2b, TYPE_EXTRA_TELEPORT),
        (0x37, TYPE_EXTRA_ENABLE_STATE_PARENT),
        (0x3b, TYPE_EXTRA_RANDOM_TELEPORT_MARKER),
        (0x51, TYPE_EXTRA_LINKED_REF),
        (0x51, TYPE_EXTRA_ACTIVATE_REF),
        (0x57, TYPE_EXTRA_DECAL_REFS),
        (0x3c, TYPE_EXTRA_MERCHANT_CONTAINER),
        (0x63, TYPE_EXTRA_MULTI_BOUND_REF),
    ];
    let mut held = [0u32; 8];
    for (i, (kind, descriptor)) in SET_ASIDE.iter().enumerate() {
        let list = extra_list(e, me);
        let extra = typed_call!(
            crate::dispatch::FAMILY,
            0x0041_0220,
            crate::dispatch::extra::get_extra_data(e, crate::word_as(list), crate::word_as(*kind))
        )
        .addr();
        let typed = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(extra),
                crate::word_as(0u32),
                crate::word_as(TYPE_BS_EXTRA_DATA),
                crate::word_as(*descriptor),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        held[i] = typed;
        if typed != 0 {
            let list = extra_list(e, me);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0041_0020,
                crate::cell_refs::extra_list::remove_extra(
                    e,
                    crate::word_as(list),
                    crate::word_as(typed),
                    crate::word_as(0u32)
                )
            );
        }
    }
    let parent_cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    e.vcall(me, 0x228, &args![0u32]);
    let duplicate = typed_call!(
        crate::forms::FAMILY,
        0x0048_67a0,
        crate::forms::tesform::copy_form(
            e,
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(map)
        )
    )
    .into_ret()
    .u32();
    let duplicate = dynamic_cast(e, duplicate, TYPE_TES_OBJECT_REFR);
    for extra in held {
        if extra != 0 {
            let list = extra_list(e, me);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_ff60,
                crate::cell_refs::extra_list::add_extra(
                    e,
                    crate::word_as(list),
                    crate::word_as(extra)
                )
            );
        }
    }
    e.vcall(me, 0x228, &args![parent_cell]);
    e.vcall(duplicate, 0x1cc, &args![0u32, 1u32]);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_5480,
        crate::cell_refs::refr_animation::set_ref_persists(
            e,
            crate::word_as(duplicate),
            crate::word_as(0u32)
        )
    );
    Ptr::new(duplicate)
}

// Typed from 0055c3e0
/// `TESObjectREFR::Copy` (Xbox PDB), virtual at +0x108: makes this
/// reference a copy of the form `source` (cast to `TESObjectREFR`; anything
/// else does nothing).
///
/// It copies the form components, the 0x1c bytes of `OBJ_REFR` data, the
/// persistence flag and the extra-data list (`ExtraDataList::CopyList`),
/// sets the scale, moves the cell registration (`AddReference` to the
/// source's cell, `RemoveReference` from the old one), rebuilds the links
/// the extras hold (enable parent, linked refs, activate-ref children, the
/// water lights, the teleport door pair), and rebuilds the 3D when the
/// copied data differs (`dirty`: another base object, a different scale
/// for a non-actor, a different stack count for ammo, a different radius
/// or another `00569580`).
///
/// `Set3D` (virtual at +0x1cc) is called at `0055cde0` with only one
/// argument pushed: the exe lets the second argument be whatever lay in the
/// stack (the caller's saved `ESI`); the translation passes 0.
pub fn tes_object_refr_copy(e: &mut Engine, this: Ptr<TESObjectREFR>, source: Ptr) {
    let me = this.addr();
    let data = this.at(TESObjectREFR::data);
    let other = dynamic_cast(e, source.addr(), TYPE_TES_OBJECT_REFR);
    if other == 0 {
        return;
    }
    let mut dirty = false;
    if !typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        let parent = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_a9f0,
            crate::cell_refs::refr_members::enable_state_parent(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if parent != 0 {
            let parent = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_a9f0,
                crate::cell_refs::refr_members::enable_state_parent(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let parent_extra = extra_list(e, parent);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_dda0,
                crate::extra_data::links::remove_enable_child(
                    e,
                    crate::word_as(parent_extra),
                    crate::word_as(this)
                )
            );
        }
    }
    let persists = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_53d0,
        crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(other))
    )
    .into_ret()
    .u8();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_5480,
        crate::cell_refs::refr_animation::set_ref_persists(
            e,
            crate::word_as(this),
            crate::word_as(persists as u32)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this)) != 0 {
        let mine = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        let theirs = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, other));
        if mine != theirs {
            dirty = true;
        }
    }
    let other_data = typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(other))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(data),
            crate::word_as(other_data),
            crate::word_as(0x1cu32)
        )
    );

    'compare: {
        let mine = typed_call!(
            crate::forms::FAMILY,
            0x0059_8040,
            crate::forms::media::level_float(e, crate::word_as(this))
        )
        .into_ret()
        .f32() as f64;
        let theirs = typed_call!(
            crate::forms::FAMILY,
            0x0059_8040,
            crate::forms::media::level_float(e, crate::word_as(other))
        )
        .into_ret()
        .f32() as f64;
        if mine != theirs && !is_actor(e, me) {
            dirty = true;
            break 'compare;
        }
        if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this)) != 0 {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
            )
            .into_ret()
            .i32()
                == 0x29
            {
                let list = extra_list(e, me);
                let mine = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8770,
                    crate::extra_data::access::count(e, crate::word_as(list))
                )
                .into_ret()
                .u16() as i16;
                let other_list = extra_list(e, other);
                let theirs = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8770,
                    crate::extra_data::access::count(e, crate::word_as(other_list))
                )
                .into_ret()
                .u16() as i16;
                if mine != theirs {
                    dirty = true;
                    break 'compare;
                }
            }
        }
        let epsilon: f32 = e.global(RADIUS_EPSILON);
        let their_radius = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8cb0,
            crate::cell_refs::reference_streams::tes_object_refr_get_radius(
                e,
                crate::word_as(other)
            )
        )
        .into_ret()
        .f32();
        let my_radius = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8cb0,
            crate::cell_refs::reference_streams::tes_object_refr_get_radius(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .f32();
        if !typed_call!(
            crate::forms::FAMILY,
            0x0040_eb10,
            crate::forms::run_0040ea20::fn_0040eb10(
                e,
                crate::word_as(my_radius),
                crate::word_as(their_radius),
                crate::word_as(epsilon)
            )
        )
        .into_ret()
        .bool()
        {
            dirty = true;
            break 'compare;
        }
        let mine = typed_call!(
            crate::game_update::FAMILY,
            0x0056_9580,
            crate::game_update::cell_frame::reference_emittance_source(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        let theirs = typed_call!(
            crate::game_update::FAMILY,
            0x0056_9580,
            crate::game_update::cell_frame::reference_emittance_source(e, crate::word_as(other))
        )
        .into_ret()
        .u32();
        if mine != theirs {
            dirty = true;
        }
    }

    if get_3d(e, me) != 0 {
        let location = location_of(e, me);
        let node = get_3d(e, me);
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(node),
                crate::word_as(location)
            )
        );
        // a 3x3 matrix (0x30 bytes) and a point (12 bytes) on the stack
        e.with_stack(0x30 + 12, |e, frame| {
            let rotation = typed_call!(
                crate::refr_3d::FAMILY,
                0x0056_fa00,
                crate::refr_3d::collision::tes_object_refr_get_orientation(
                    e,
                    crate::word_as(this),
                    crate::word_as(frame)
                )
            )
            .addr();
            let node = get_3d(e, me);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(node),
                    crate::word_as(rotation)
                )
            );
            reset_collision(e, me, frame.addr() + 0x30);
        });
    }

    let their_cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(other))
    )
    .into_ret()
    .u32();
    if their_cell != 0 {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(other))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_8230,
            crate::cell_refs::scene_effects::tes_object_cell_add_reference(
                e,
                crate::word_as(cell),
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
        if get_3d(e, me) == 0 {
            let loader = e.global::<u32>(GLOBAL_IO_MANAGER);
            typed_call!(
                crate::io_tasks::FAMILY,
                0x0045_6520,
                crate::io_tasks::io_manager_load_queued_priority(e, crate::word_as(loader))
            );
        }
    } else if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        != 0
    {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ca90,
            crate::cell_refs::scene_effects::tes_object_cell_remove_reference(
                e,
                crate::word_as(cell),
                crate::word_as(this)
            )
        );
    }

    let teleport = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .u32();
    if teleport != 0 {
        let theirs = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8e50,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                e,
                crate::word_as(other)
            )
        )
        .into_ret()
        .u32();
        let same = theirs != 0
            && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, theirs))
                == typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, teleport));
        if !same {
            let door = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, teleport));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8f30,
                crate::cell_refs::reference_streams::tes_object_refr_remove_teleport(
                    e,
                    crate::word_as(door)
                )
            );
            e.call(0x0053_7e90, &args![teleport, 0u32]);
        }
    }

    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9b80,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .u32()
        != 0
    {
        let parent = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9b80,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        let parent_extra = extra_list(e, parent);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_e600,
            crate::extra_data::links::remove_linked_ref_child(
                e,
                crate::word_as(parent_extra),
                crate::word_as(this)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9be0,
            crate::cell_refs::reference_lifecycle::tes_object_refr_draw_ref_link(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
    }

    let list = extra_list(e, me);
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0041_e780,
        crate::extra_data::links::activate_parents(e, crate::word_as(list))
    )
    .into_ret()
    .u32()
        != 0
    {
        let list = extra_list(e, me);
        let mut node = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_e780,
            crate::extra_data::links::activate_parents(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let entry = e.mem.u32(slot);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            let first = e.mem.u32(entry);
            let first_extra = extra_list(e, first);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_ef20,
                crate::extra_data::links::remove_activate_child(
                    e,
                    crate::word_as(first_extra),
                    crate::word_as(this)
                )
            );
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9df0,
            crate::cell_refs::object_refr_p2::tes_object_refr_draw_activate_ref_link(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
    }

    if typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(other))
    )
    .into_ret()
    .bool()
    {
        let list = extra_list(e, me);
        let mut node = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_f170,
            crate::extra_data::rooms::reflector_refs(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        while node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(slot) == 0 {
                break;
            }
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let entry = e.mem.u32(slot);
            let first = e.mem.u32(entry);
            let first_extra = extra_list(e, first);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_f4c0,
                crate::extra_data::rooms::set_reflected_flag_1(
                    e,
                    crate::word_as(first_extra),
                    crate::word_as(this),
                    crate::word_as(0u32)
                )
            );
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let entry = e.mem.u32(slot);
            let first = e.mem.u32(entry);
            let first_extra = extra_list(e, first);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_f650,
                crate::extra_data::rooms::set_reflected_flag_2(
                    e,
                    crate::word_as(first_extra),
                    crate::word_as(this),
                    crate::word_as(0u32)
                )
            );
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        move_water_lights(e, me, me, false);
    }

    let other_extra = extra_list(e, other);
    let my_extra = extra_list(e, me);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_1ec0,
        crate::extra_data::copy::copy_list(
            e,
            crate::word_as(my_extra),
            crate::word_as(other_extra)
        )
    );

    if typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(other))
    )
    .into_ret()
    .bool()
    {
        let other_extra = extra_list(e, other);
        let mut node = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_f170,
            crate::extra_data::rooms::reflector_refs(e, crate::word_as(other_extra))
        )
        .into_ret()
        .u32();
        while node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(slot) == 0 {
                break;
            }
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let entry = e.mem.u32(slot);
            if e.mem.u32(entry + 4) & 1 != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let entry = e.mem.u32(slot);
                let first = e.mem.u32(entry);
                let first_extra = extra_list(e, first);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_f4c0,
                    crate::extra_data::rooms::set_reflected_flag_1(
                        e,
                        crate::word_as(first_extra),
                        crate::word_as(this),
                        crate::word_as(1u32)
                    )
                );
            }
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let entry = e.mem.u32(slot);
            if e.mem.u32(entry + 4) & 2 != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let entry = e.mem.u32(slot);
                let first = e.mem.u32(entry);
                let first_extra = extra_list(e, first);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_f650,
                    crate::extra_data::rooms::set_reflected_flag_2(
                        e,
                        crate::word_as(first_extra),
                        crate::word_as(this),
                        crate::word_as(1u32)
                    )
                );
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        move_water_lights(e, me, other, true);
    }

    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9b80,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .u32()
        != 0
    {
        let parent = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9b80,
            crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link_c(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        let parent_extra = extra_list(e, parent);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_e530,
            crate::extra_data::links::add_linked_ref_child(
                e,
                crate::word_as(parent_extra),
                crate::word_as(this)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9cb0,
            crate::cell_refs::object_refr_p2::tes_object_refr_redraw_ref_links(
                e,
                crate::word_as(this),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
    }

    if !typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        let list = extra_list(e, me);
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0041_e780,
            crate::extra_data::links::activate_parents(e, crate::word_as(list))
        )
        .into_ret()
        .u32()
            != 0
        {
            let list = extra_list(e, me);
            let mut node = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_e780,
                crate::extra_data::links::activate_parents(e, crate::word_as(list))
            )
            .into_ret()
            .u32();
            while node != 0
                && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let entry = e.mem.u32(slot);
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                let first = e.mem.u32(entry);
                let first_extra = extra_list(e, first);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_edd0,
                    crate::extra_data::links::add_activate_child(
                        e,
                        crate::word_as(first_extra),
                        crate::word_as(this)
                    )
                );
            }
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_a1e0,
                crate::cell_refs::reference_streams::tes_object_refr_redraw_activate_ref_links(
                    e,
                    crate::word_as(this),
                    crate::word_as(1u32)
                )
            );
        }
    }

    let scale = typed_call!(
        crate::forms::FAMILY,
        0x0059_8040,
        crate::forms::media::level_float(e, crate::word_as(other))
    )
    .into_ret()
    .f32();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7490,
        crate::cell_refs::refr_models::fn_00567490(e, crate::word_as(this), crate::word_as(scale))
    );
    if dirty {
        e.vcall(me, 0x1cc, &args![0u32, 1u32]);
    }

    if get_3d(e, other) == 0 {
        e.vcall(me, 0x1cc, &args![0u32, 1u32]);
    } else {
        if typed_call!(
            crate::game_update::FAMILY,
            0x0040_77c0,
            crate::game_update::changes::form_temporary(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
        {
            let base = e.get(data, OBJ_REFR::pObjectReference);
            if !base.is_null()
                && typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1170,
                    crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
                )
                .into_ret()
                .i32()
                    == 0x25
            {
                // 0055cdb9: `PUSH 1; PUSH 0; PUSH this`, then the base's +0x14c, which
                // pops two words (`this`, 0; TESBoundObject 0050ee50 is `RET 8`); the
                // 1 left on the stack is the second word of Set3D (+0x1cc, `RET 8`),
                // after the node pushed at 0055cde0.
                let node = e.vcall(base.addr(), 0x14c, &args![this, 0u32]).u32();
                e.vcall(me, 0x1cc, &args![node, 1u32]);
            }
        }
        let mut placed = false;
        if get_3d(e, me) == 0
            && typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
            )
            .into_ret()
            .u32()
                != 0
        {
            let scene = global_ptr(e, GLOBAL_TEMP_REFR_MANAGER);
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_11e0,
                crate::cell_refs::attach::is_cell_loaded(
                    e,
                    crate::word_as(scene),
                    crate::word_as(cell),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .bool()
            {
                let cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_1ef0,
                    crate::cell_refs::scene::load_reference(
                        e,
                        crate::word_as(scene),
                        crate::word_as(this),
                        crate::word_as(cell),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
                placed = true;
            }
        }
        if !placed {
            let base = e.get(data, OBJ_REFR::pObjectReference);
            if base.is_null()
                || typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1170,
                    crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
                )
                .into_ret()
                .i32()
                    != 0x25
            {
                e.with_stack(0x30 + 12, |e, frame| {
                    let node = e.vcall(me, 0x1c8, &args![0u32]).u32();
                    let location = location_of(e, me);
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0044_0460,
                        crate::animation::bone::set_translate(
                            e,
                            crate::word_as(node),
                            crate::word_as(location)
                        )
                    );
                    let rotation = typed_call!(
                        crate::refr_3d::FAMILY,
                        0x0056_fa00,
                        crate::refr_3d::collision::tes_object_refr_get_orientation(
                            e,
                            crate::word_as(this),
                            crate::word_as(frame)
                        )
                    )
                    .addr();
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_fa80,
                        crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                            e,
                            crate::word_as(node),
                            crate::word_as(rotation)
                        )
                    );
                    let scale = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_7400,
                        crate::cell_refs::refr_ownership::scale(e, crate::word_as(this))
                    )
                    .into_ret()
                    .f32();
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0044_0490,
                        crate::animation::bone::set_scale(
                            e,
                            crate::word_as(node),
                            crate::word_as(scale)
                        )
                    );
                    let node_of_other = get_3d(e, other);
                    if typed_call!(
                        crate::ai::FAMILY,
                        0x0096_11e0,
                        crate::ai::actor_frame::word_at_18(e, crate::word_as(node_of_other))
                    )
                    .into_ret()
                    .u32()
                        != 0
                    {
                        let node_of_other = get_3d(e, other);
                        let collision = typed_call!(
                            crate::ai::FAMILY,
                            0x0096_11e0,
                            crate::ai::actor_frame::word_at_18(e, crate::word_as(node_of_other))
                        )
                        .into_ret()
                        .u32();
                        e.vcall(collision, 0xdc, &args![node, 1u32]);
                    }
                });
            }
        }
        if get_3d(e, me) != 0
            && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this)) != 0
        {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
            )
            .into_ret()
            .i32()
                == 0x1e
            {
                let node = get_3d(e, me);
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0050_d810,
                    crate::forms::lights::generate(
                        e,
                        crate::word_as(base),
                        crate::word_as(this),
                        crate::word_as(node),
                        crate::word_as(0u32)
                    )
                );
            }
        }
        let open = typed_call!(
            crate::game_update::FAMILY,
            0x0057_2d30,
            crate::game_update::script_blocks::has_action(
                e,
                crate::word_as(this),
                crate::word_as(8u32)
            )
        )
        .into_ret()
        .bool();
        typed_call!(
            crate::forms::FAMILY,
            0x0047_aec0,
            crate::forms::bgsopencloseform::bgs_open_close_form_set_open_state(
                e,
                crate::word_as(this),
                crate::word_as(open as u32),
                crate::word_as(1u32)
            )
        );
        e.with_stack(0x18, |e, scratch| {
            reset_collision(e, me, scratch.addr());
        });
        let node = get_3d(e, me);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(node))
        );
    }

    if typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(other))
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_ada0,
            crate::cell_refs::scene_effects::copy_primitive_bounds(e, crate::word_as(this))
        );
    }
    let mut teleport = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8e50,
        crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
            e,
            crate::word_as(this)
        )
    )
    .into_ret()
    .u32();
    if teleport != 0
        && !typed_call!(
            crate::game_update::FAMILY,
            0x0040_77c0,
            crate::game_update::changes::form_temporary(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
    {
        let door = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, teleport));
        if door == 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8f30,
                crate::cell_refs::reference_streams::tes_object_refr_remove_teleport(
                    e,
                    crate::word_as(this)
                )
            );
            teleport = 0;
        } else {
            if !typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_53d0,
                crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(door))
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_5480,
                    crate::cell_refs::refr_animation::set_ref_persists(
                        e,
                        crate::word_as(door),
                        crate::word_as(1u32)
                    )
                );
            }
            let mut door_teleport = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8e50,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                    e,
                    crate::word_as(door)
                )
            )
            .into_ret()
            .u32();
            if door_teleport == 0 {
                door_teleport = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_8e70,
                    crate::cell_refs::reference_streams::tes_object_refr_add_teleport(
                        e,
                        crate::word_as(door)
                    )
                )
                .into_ret()
                .u32();
            }
            e.call(0x0053_7e90, &args![door_teleport, this]);
            let mut removed = false;
            if typed_call!(
                crate::extra_data::FAMILY,
                0x0056_9140,
                crate::extra_data::more_setters::lock_data_at_44(e, crate::word_as(this))
            )
            .into_ret()
            .u32()
                != 0
                && typed_call!(
                    crate::extra_data::FAMILY,
                    0x0056_9140,
                    crate::extra_data::more_setters::lock_data_at_44(e, crate::word_as(door))
                )
                .into_ret()
                .u32()
                    != 0
            {
                let door_extra = extra_list(e, door);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_ae70,
                    crate::extra_data::setters::remove_lock_ptr(e, crate::word_as(door_extra))
                );
                removed = true;
            }
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7770,
                crate::cell_refs::refr_ownership::own_owner(e, crate::word_as(this))
            )
            .into_ret()
            .u32()
                != 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7770,
                    crate::cell_refs::refr_ownership::own_owner(e, crate::word_as(door))
                )
                .into_ret()
                .u32()
                    != 0
            {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7c50,
                    crate::cell_refs::refr_ownership::clear_ownership(e, crate::word_as(door))
                );
                removed = true;
            }
            if removed {
                e.call(MESSAGE, &args![SHARED_DATA_REMOVED_MESSAGE]);
            }
        }
    }
    let _ = teleport;
    if !typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        let parent = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_a9f0,
            crate::cell_refs::refr_members::enable_state_parent(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if parent != 0 {
            let parent = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_a9f0,
                crate::cell_refs::refr_members::enable_state_parent(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let parent_extra = extra_list(e, parent);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_dcd0,
                crate::extra_data::links::add_enable_child(
                    e,
                    crate::word_as(parent_extra),
                    crate::word_as(this)
                )
            );
        }
    }
}

// Typed from 0055d480
/// Virtual at +0x130 (`GetObjectTypeName` in the Xbox PDB order): the name of
/// the reference. A reference for which `00474cb0` is true gives
/// `BaseProcess::GetCurrentHeadTrackTypeString`'s body (`00401280`). One
/// without a base object, or while the data handler says so (`004226e0`),
/// gives the empty string. Otherwise it is the base object's own name
/// (virtual +0x130), or, when that is empty, the leveled creature's original
/// base's.
pub fn fn_0055d480(e: &mut Engine, this: Ptr<TESObjectREFR>) -> u32 {
    if e.call(0x0047_4cb0, &args![this]).u32() != 0 {
        // JohnnyGuitar NVSE's getter seam at the call `0x55D498`.
        if let Some(name) = e.site(0x0055_d498, &[this.addr()]) {
            return name;
        }
        return typed_call!(
            crate::ai::FAMILY,
            0x0040_1280,
            crate::ai::base_process::empty_name(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
    }
    let data = this.at(TESObjectREFR::data);
    let base = e.get(data, OBJ_REFR::pObjectReference);
    let handler = global_ptr(e, GLOBAL_DATA_HANDLER);
    if base.is_null()
        || typed_call!(
            crate::extra_data::FAMILY,
            0x0042_26e0,
            crate::extra_data::followers::clearing_data(e, crate::word_as(handler))
        )
        .into_ret()
        .bool()
    {
        return EMPTY_STRING;
    }
    let mut name = e.vcall(base.addr(), 0x130, &args![]).u32();
    if name == 0 || e.mem.i8(name) == 0 {
        let list = extra_list(e, this.addr());
        let original = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_16f0,
            crate::extra_data::followers::lev_crea_original_base(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        if original != 0 {
            name = e.vcall(original, 0x130, &args![]).u32();
        }
    }
    name
}

// Typed from 0055d520
/// The reference's full name: `TESFullName::GetFullName` of the base object.
pub fn fn_0055d520(e: &mut Engine, this: Ptr<TESObjectREFR>) -> u32 {
    // The seam at the entry `0x0055D520` (JIP LN NVSE's GetRefName replaces the function): an
    // answer is the reference's own name.
    if e.hook_users(engine_core::extend::Hook::GetRefName) != 0 {
        if let Some(name) = e.site(0x0055_d520, &[this.addr()]) {
            return name;
        }
    }
    let data = typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let base = e.mem.u32(data);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_2720,
        crate::forms::methods::tes_full_name_get_full_name(e, crate::word_as(base))
    )
    .addr()
}

// Typed from 0055d540
/// `TESObjectREFR::GetFormDetailedString` (Xbox PDB), virtual at +0x90:
/// writes `"<kind> Form '<name>' (<id>)<to base...> in Cell <cell string>"`
/// into the `BSStringT` `out`. It builds a first fragment describing the base
/// object (`" to %s form '%s' (%08X)"`), a second describing the world space
/// (`" in WorldSpace '%s' (%08X)"`; formatted but not used in the final
/// text), asks the parent cell (virtual +0x90) for its own string, and
/// formats the lot with `BSStringT::Format`.
///
/// The compiler's exception-unwinding frame is not translated.
pub fn tes_object_refr_get_form_detailed_string(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
    out: Ptr,
) {
    // Two 0x110-byte `char` buffers on the stack.
    e.with_stack(0x220, |e, buffers| {
        let first = buffers.addr();
        let second = buffers.addr() + 0x110;
        e.mem.set_u8(first, 0);
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if base != 0 {
            let base_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base));
            let name = e.vcall(base, 0x130, &args![]).u32();
            let kind = typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_0e30,
                crate::cell_refs::reference_updates::modelloader_get_c_form_type(
                    e,
                    crate::word_as(base)
                )
            )
            .into_ret()
            .u32();
            e.call(
                SPRINTF,
                &args![first, DETAILED_BASE_FORMAT, kind, name, base_id],
            );
        }
        e.mem.set_u8(second, 0);
        let world = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        if world != 0 {
            let world_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, world));
            let name = e.vcall(world, 0x130, &args![]).u32();
            e.call(
                SPRINTF,
                &args![second, DETAILED_WORLD_FORMAT, name, world_id],
            );
        }
        e.with_stack(8, |e, cell_text| {
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37b0,
                crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(cell_text))
            );
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if cell != 0 {
                e.vcall(cell, 0x90, &args![cell_text]);
            }
            let cell_string = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, cell_text));
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
            // JohnnyGuitar NVSE's getter seam at the call `0x55D683`.
            let head_track = match e.site(0x0055_d683, &[this.addr()]) {
                Some(name) => name,
                None => typed_call!(
                    crate::ai::FAMILY,
                    0x0040_1280,
                    crate::ai::base_process::empty_name(e, crate::word_as(this))
                )
                .into_ret()
                .u32(),
            };
            let kind = typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_0e30,
                crate::cell_refs::reference_updates::modelloader_get_c_form_type(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .u32();
            e.call(
                STRING_FORMAT,
                &args![
                    out,
                    DETAILED_FORMAT,
                    kind,
                    head_track,
                    id,
                    first,
                    cell_string
                ],
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37d0,
                crate::magic::lifecycle::destruct(e, crate::word_as(cell_text))
            );
        });
    });
}

// Typed from 0055d760
/// `TESObjectREFR::InitItem` (Xbox PDB), virtual at +0x88: finishes loading
/// a reference. Unless `004013e0` says to skip: radio-station activators
/// get their station set up, warnings are counted (`MessageHandler::
/// IncDisableWarningCount`) while it runs, a leveled actor base is reported,
/// a deleted base marks the reference deleted, a corrupt position or rotation
/// (infinite or NaN) is reported and reset to the zero vector, and the
/// `ExtraDataList` is initialized (`00416be0`) with health scaled by the
/// base's health, ammo stacks of one counted from the base, a multi-bound
/// marker kept in step with a non-unit scale (and `TESWorldSpace::
/// AddMultiBoundRef`), actors given their life state, process-list entry,
/// guard flag and the player the camera-speed hook, non-actors told their
/// starting position, the enable-state parent propagated, the rotation
/// clamped, and the `MASTERFILE: Errors were encountered during InitItem`
/// message written (three shapes: with a cell and a world, a cell only, no
/// cell) when warnings were raised meanwhile. Finally it initializes the
/// inventory changes of a container, the script (`InitScript`) and hides the
/// terrain tree of a disabled landscape object.
///
/// The compiler's exception-unwinding frame is not translated.
pub fn tes_object_refr_init_item(e: &mut Engine, this: Ptr<TESObjectREFR>) {
    let me = this.addr();
    let data = this.at(TESObjectREFR::data);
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
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    if engine_core::typed_call!(crate::forms::FAMILY, 0x004f_ede0, crate::forms::operations::bgs_talking_activator_is_radio_station(e, crate::word_as(base)); words base ; unused 0u32)
    {
        typed_call!(
            crate::forms::FAMILY,
            0x004f_f150,
            crate::forms::file_records::bgstalkingactivator_update_list_add(
                e,
                crate::word_as(this)
            )
        );
    }
    let warnings_before = typed_call!(
        crate::forms::FAMILY,
        0x0046_e8a0,
        crate::forms::inventory_updates::tesdatahandler_get_offset(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_b2b0,
        crate::cell_refs::methods::message_handler_inc_disable_warning_count(
            e,
            crate::word_as(1u32)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_ffe0,
        crate::forms::terminal::set_thread_word(e, crate::word_as(0u32))
    );

    let base = e.get(data, OBJ_REFR::pObjectReference);
    if !base.is_null() {
        let kind = typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
        )
        .into_ret()
        .i32();
        if (0x2c..=0x2d).contains(&kind) {
            e.call(MESSAGE, &args![LEVELED_BASE_MESSAGE]);
        }
    }
    let base = e.get(data, OBJ_REFR::pObjectReference);
    if !base.is_null() && typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, base)) {
        e.vcall(me, 0xc4, &args![1u32]);
    }

    if vector_is_corrupt(e, me + 0x30) {
        e.call(MESSAGE, &args![CORRUPT_LOCATION_MESSAGE]);
        reset_vector(e, me + 0x30);
    }
    if vector_is_corrupt(e, me + 0x24) {
        e.call(MESSAGE, &args![CORRUPT_ANGLE_MESSAGE]);
        reset_vector(e, me + 0x24);
    }

    let list = extra_list(e, me);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_6be0,
        crate::extra_data::init_item::init_item(e, crate::word_as(list), crate::word_as(this))
    );
    let list = extra_list(e, me);
    let health_percent = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_b550,
        crate::extra_data::setters::health_perc(e, crate::word_as(list))
    )
    .into_ret()
    .f32();
    let one: f64 = e.global(CONSTANT_ONE);
    if health_percent as f64 != one {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        let health = typed_call!(
            crate::forms::FAMILY,
            0x0048_73d0,
            crate::forms::methods::tes_health_form_get_form_health(e, crate::word_as(base))
        )
        .into_ret()
        .u32();
        let health = health as f32;
        let new_health = (health_percent as f64 * health as f64) as f32;
        let list = extra_list(e, me);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_9970,
            crate::extra_data::access::set_health(
                e,
                crate::word_as(list),
                crate::word_as(new_health)
            )
        );
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
    )
    .into_ret()
    .i32()
        == 0x29
    {
        let list = extra_list(e, me);
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8770,
            crate::extra_data::access::count(e, crate::word_as(list))
        )
        .into_ret()
        .u16() as i16
            == 1
        {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
            let count = typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(base + 0x80))
            )
            .into_ret()
            .u32();
            let list = extra_list(e, me);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_9ad0,
                crate::extra_data::access::set_count(
                    e,
                    crate::word_as(list),
                    crate::word_as(count)
                )
            );
        }
    }

    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9f90,
        crate::cell_refs::methods::multi_bound_marker_data_is_marker_form(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        let scale = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7400,
            crate::cell_refs::refr_ownership::scale(e, crate::word_as(this))
        )
        .into_ret()
        .f32();
        if scale as f64 != one {
            let mut marker = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9840,
                crate::cell_refs::reference_streams::tesobjectrefr_query_has_multi_bound_data(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .u32();
            if marker == 0 {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
                )
                .into_ret()
                .u32();
                marker = if block != 0 {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_8f50,
                        crate::cell_refs::reference_lifecycle::multi_bound_marker_data_construct(
                            e,
                            crate::word_as(block)
                        )
                    )
                    .addr()
                } else {
                    0
                };
                let list = extra_list(e, me);
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_1f30,
                    crate::extra_data::followers::set_multibound_data(
                        e,
                        crate::word_as(list),
                        crate::word_as(marker)
                    )
                );
            }
            let position = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, marker));
            e.with_stack(12, |e, local| {
                for i in 0..3 {
                    let word = e.mem.u32(position + 4 * i);
                    e.mem.set_u32(local.addr() + 4 * i, word);
                }
                let scale = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7400,
                    crate::cell_refs::refr_ownership::scale(e, crate::word_as(this))
                )
                .into_ret()
                .f32();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9180,
                    crate::pathing::point::scale_by(
                        e,
                        crate::word_as(local),
                        crate::word_as(scale)
                    )
                );
                typed_call!(
                    crate::ai::FAMILY,
                    0x0098_ddd0,
                    crate::ai::combat_behavior::combatgroup_initialize(
                        e,
                        crate::word_as(marker),
                        crate::word_as(local)
                    )
                );
            });
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7490,
                crate::cell_refs::refr_models::fn_00567490(
                    e,
                    crate::word_as(this),
                    crate::word_as(1.0f32)
                )
            );
        }
        let world = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        if world != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_78d0,
                crate::cell_refs::world_terrain::add_multi_bound_ref(
                    e,
                    crate::word_as(world),
                    crate::word_as(this)
                )
            );
        }
    }

    let actor = if e.vcall(me, 0x100, &args![]).bool() {
        me
    } else {
        0
    };
    if actor == 0 {
        if typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_2c80,
            crate::refr_3d::queries::fn_00572c80(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
        {
            let zero = [
                e.global::<u32>(ZERO_VECTOR),
                e.global::<u32>(ZERO_VECTOR + 4),
                e.global::<u32>(ZERO_VECTOR + 8),
            ];
            e.vcall(me, 0x174, &args![zero[0], zero[1], zero[2]]);
        }
    } else {
        if !e.vcall(actor, 0x290, &args![]).bool() {
            e.vcall(actor, 0x46c, &args![]);
        }
        if !e.vcall(actor, 0x360, &args![]).bool()
            && typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_22c0,
                crate::refr_3d::queries::tes_object_refr_is_dead(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .bool()
        {
            typed_call!(
                crate::ai::FAMILY,
                0x008a_1800,
                crate::ai::actor_p3::actor_set_life_state(
                    e,
                    crate::word_as(actor),
                    crate::word_as(2u32)
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x0096_d470,
                crate::ai::process_lists::remove_reference(
                    e,
                    crate::word_as(OBJECT_PROCESS_LISTS),
                    crate::word_as(actor),
                    crate::word_as(3u32)
                )
            );
        }
        if e.vcall(actor, 0x218, &args![]).bool() {
            let class = typed_call!(
                crate::ai::FAMILY,
                0x0088_4350,
                crate::ai::actor_core_packages::class(e, crate::word_as(actor))
            )
            .into_ret()
            .u32();
            let mut guard = 0u8;
            if class != 0 {
                guard = typed_call!(
                    crate::forms::FAMILY,
                    0x005f_6e60,
                    crate::forms::records::tes_class_is_guard(e, crate::word_as(class))
                )
                .into_ret()
                .u8();
            }
            e.vcall(actor, 0x308, &args![guard as u32]);
        }
        let actor_data = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let base_data = actor_data + 0x30;
        if typed_call!(
            crate::forms::FAMILY,
            0x0047_cdb0,
            crate::forms::actor_base_data::has_actor_template_again(e, crate::word_as(base_data))
        )
        .into_ret()
        .bool()
            && !typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_afc0,
                crate::cell_refs::refr_members::has_leveled_creature(e, crate::word_as(this))
            )
            .into_ret()
            .bool()
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0047_ce10,
                crate::forms::actor_base_data::apply_template(
                    e,
                    crate::word_as(base_data),
                    crate::word_as(this)
                )
            );
        }
        let flag = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_e200,
            crate::cell_refs::methods::tesobjectrefr_test_argument(
                e,
                crate::word_as(Ptr::<()>::new(base_data))
            )
        )
        .into_ret()
        .bool();
        e.vcall(actor, 0x1f8, &args![flag as u32]);
        let player = global_ptr(e, GLOBAL_PLAYER);
        if actor == player {
            let movement = if player != 0 { player + 0xa4 } else { 0 };
            let speed = typed_call!(
                crate::forms::FAMILY,
                0x0064_7f00,
                crate::forms::entry_conditions::query_setting(
                    e,
                    crate::word_as(movement),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(1u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .f32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_e230,
                crate::cell_refs::reference_updates::tesobjectrefr_set_zero_double(
                    e,
                    crate::word_as(speed)
                )
            );
        }
    }

    let saved = {
        let loading = global_ptr(e, GLOBAL_LOADING_OBJECT);
        typed_call!(
            crate::forms::FAMILY,
            0x0046_23f0,
            crate::forms::inventory_updates::tesdatahandler_clear(
                e,
                crate::word_as(loading),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u8()
    };
    let save_load = global_ptr(e, GLOBAL_SAVE_LOAD);
    let first = typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(save_load))
    )
    .into_ret()
    .bool();
    let run = !first
        || typed_call!(
            crate::draw::FAMILY,
            0x0047_c850,
            crate::draw::shapes::answers_false(e, crate::word_as(save_load))
        )
        .into_ret()
        .bool();
    if run {
        let enable_parent = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_a9f0,
            crate::cell_refs::refr_members::enable_state_parent(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if enable_parent != 0 {
            let previous = typed_call!(
                crate::draw::FAMILY,
                0x0047_c850,
                crate::draw::shapes::answers_false(e, crate::word_as(save_load))
            )
            .into_ret()
            .u8();
            if !typed_call!(
                crate::draw::FAMILY,
                0x0047_c850,
                crate::draw::shapes::answers_false(e, crate::word_as(save_load))
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_34f0,
                    crate::dispatch::refs::nothing_2(
                        e,
                        crate::word_as(save_load),
                        crate::word_as(0u32)
                    )
                );
            }
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_aa70,
                crate::cell_refs::refr_members::parent_flag_0(e, crate::word_as(this))
            )
            .into_ret()
            .bool()
            {
                let disabled = typed_call!(
                    leaf::FAMILY,
                    0x0044_0da0,
                    leaf::form_flag_800(e, enable_parent)
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_4af0,
                    crate::forms::tesform::set_disabled(
                        e,
                        crate::word_as(this),
                        crate::word_as((!disabled) as u32)
                    )
                );
            } else {
                let disabled = typed_call!(
                    leaf::FAMILY,
                    0x0044_0da0,
                    leaf::form_flag_800(e, enable_parent)
                )
                .into_ret()
                .u8();
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_4af0,
                    crate::forms::tesform::set_disabled(
                        e,
                        crate::word_as(this),
                        crate::word_as(disabled as u32)
                    )
                );
            }
            if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, this))
                && typed_call!(
                    crate::forms::FAMILY,
                    0x0056_4e60,
                    crate::forms::fallout_shared::flag_8000_or_related(e, crate::word_as(this))
                )
                .into_ret()
                .bool()
                && typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
                )
                .into_ret()
                .u32()
                    != 0
            {
                let cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_e1d0,
                    crate::cell_refs::lifecycle::tesobjectrefr_set_field_a8(
                        e,
                        crate::word_as(Ptr::<()>::new(cell))
                    )
                );
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_34f0,
                crate::dispatch::refs::nothing_2(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(previous as u32)
                )
            );
        }
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_ac00,
        crate::cell_refs::refr_members::update_enable_state_children_flags(e, crate::word_as(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0046_23f0,
        crate::forms::inventory_updates::tesdatahandler_clear(
            e,
            crate::word_as(global_ptr(e, GLOBAL_LOADING_OBJECT)),
            crate::word_as(saved as u32)
        )
    );
    let base = e.get(data, OBJ_REFR::pObjectReference);
    let destructible = typed_call!(
        crate::forms::FAMILY,
        0x0047_53d0,
        crate::forms::operations::bgs_destructible_object_form_is_destructible(
            e,
            crate::word_as(base)
        )
    )
    .into_ret()
    .u8();
    typed_call!(
        crate::forms::FAMILY,
        0x0048_46a0,
        crate::forms::tesform::set_destructible(
            e,
            crate::word_as(this),
            crate::word_as(destructible as u32)
        )
    );
    let angle = e.mem.f32(me + 0x2c);
    let clamped = typed_call!(
        crate::forms::FAMILY,
        0x004b_1480,
        crate::forms::inventory_updates::clamp_angle(e, crate::word_as(angle))
    )
    .into_ret()
    .f32();
    e.mem.set_f32(me + 0x2c, clamped);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), crate::word_as(1u32))
    );
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this)) != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
        )
        .into_ret()
        .i32()
            != 0x28
        {
            let list = extra_list(e, me);
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0041_0220,
                crate::dispatch::extra::get_extra_data(
                    e,
                    crate::word_as(list),
                    crate::word_as(0x6eu32)
                )
            )
            .addr()
                != 0
            {
                let list = extra_list(e, me);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0041_0140,
                    crate::cell_refs::extra_list::remove_extra_of_type(
                        e,
                        crate::word_as(list),
                        crate::word_as(0x6eu32)
                    )
                );
            }
        }
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_b2b0,
        crate::cell_refs::methods::message_handler_inc_disable_warning_count(
            e,
            crate::word_as(0u32)
        )
    );
    let warnings = typed_call!(
        crate::forms::FAMILY,
        0x0046_e8a0,
        crate::forms::inventory_updates::tesdatahandler_get_offset(e)
    )
    .into_ret()
    .u32();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_ffe0,
        crate::forms::terminal::set_thread_word(e, crate::word_as(warnings_before))
    );
    if warnings != 0 {
        report_init_item_errors(e, this);
    }

    let container = typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d310,
        crate::cell_refs::script::has_container(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if container != 0 {
        let changes = typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x004d_1440,
            crate::forms::inventory_stacks::collect_leveled_objects(e, crate::word_as(changes))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004d_1610,
            crate::forms::inventory_stacks::convert_container_objects(e, crate::word_as(changes))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004d_1960,
            crate::forms::inventory_stacks::collect_scripted_stacks(e, crate::word_as(changes))
        );
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0042_cde0,
            crate::extra_data::classes::list_at_is_empty(e, crate::word_as(changes))
        )
        .into_ret()
        .bool()
        {
            let list = extra_list(e, me);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_aeb0,
                crate::extra_data::setters::remove_container_changes(e, crate::word_as(list))
            );
        }
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_5730,
        crate::cell_refs::script::init_script(e, crate::word_as(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0046_a010,
        crate::forms::methods::tesdatahandler_clear_offset(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_9580,
        crate::cell_refs::fields::tesobjectcell_test_bit_6_at_8(e, crate::word_as(base))
    )
    .into_ret()
    .bool()
        && typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, this))
    {
        let world = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        if world != 0 {
            let terrain = typed_call!(
                crate::game_update::FAMILY,
                0x0058_6170,
                crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_cfa0,
                crate::distant_terrain::terrain_manager::hide_tree(
                    e,
                    crate::word_as(terrain),
                    crate::word_as(this),
                    crate::word_as(1u32)
                )
            );
        }
    }
}

// Typed from 0055e250
/// Virtual at +0x3c (`SavesBefore` in the Xbox PDB order): whether this
/// reference's record is written before `form`'s in a save.
///
/// A form whose type `005548a0` rejects is left to the parent cell's own
/// virtual +0x3c. Otherwise `form` is cast to the child-cell interface and
/// asked for its cell: if that differs from this reference's cell, the cell
/// decides (virtual +0x3c on this reference's cell, given the other cell).
/// With the same cell, form types 0x3a to 0x40 and 0x69 are before only when
/// this reference persists and `form` (as a reference) does not; types 0x42
/// and 0x43 whenever this one persists; other types never.
pub fn fn_0055e250(e: &mut Engine, this: Ptr<TESObjectREFR>, form: Ptr) -> bool {
    let kind = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32();
    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_48a0,
        crate::cell_refs::cell_flags::fn_005548a0(e, crate::word_as(kind))
    ) {
        let cell = save_parent_cell(e, this);
        return e.vcall(cell, 0x3c, &args![form]).bool();
    }
    let child = dynamic_cast(e, form.addr(), TYPE_TES_CHILD_CELL);
    let their_cell = e.vcall(child, 0, &args![]).u32();
    let my_cell = save_parent_cell(e, this);
    if their_cell != my_cell {
        let cell = save_parent_cell(e, this);
        return e.vcall(cell, 0x3c, &args![their_cell]).bool();
    }
    let kind = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32();
    match kind {
        0x3a..=0x40 | 0x69 => {
            let as_reference = dynamic_cast(e, form.addr(), TYPE_TES_OBJECT_REFR);
            if !typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_53d0,
                crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(this))
            )
            .into_ret()
            .bool()
            {
                false
            } else {
                as_reference != 0
                    && !typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_53d0,
                        crate::cell_refs::refr_animation::get_ref_persists(
                            e,
                            crate::word_as(as_reference)
                        )
                    )
                    .into_ret()
                    .bool()
            }
        }
        0x42 | 0x43 => typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_53d0,
            crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(this))
        )
        .into_ret()
        .bool(),
        _ => false,
    }
}

// Typed from 0055e5e0
/// Virtual at +0x114 (`CreateGroupData` in the Xbox PDB order): fills the
/// group-data record `out` (0x14 bytes: vtable, +4, form ID +8, kind +0xc,
/// +0x10) for the group record `parent`. `out[0]` is cleared first. A parent
/// of kind 1 (when `005516c0` holds), 1, 3 or 5 whose form is the parent
/// cell's `00544210` gives kind 6; a parent of kind 6 whose form is this
/// reference's parent cell gives kind 8 when this reference persists, else 9.
pub fn fn_0055e5e0(e: &mut Engine, this: Ptr<TESObjectREFR>, out: Ptr, parent: Ptr) {
    if out.is_null() {
        return;
    }
    e.mem.set_u32(out.addr(), 0);
    if parent.is_null() {
        return;
    }
    let cell = save_parent_cell(e, this);
    let cell_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, cell));
    let fill = |e: &mut Engine, kind: u32| {
        let vtable = e.global::<u32>(GROUP_DATA_VTABLE_PTR);
        e.mem.set_u32(out.addr(), vtable);
        e.mem.set_u32(out.addr() + 0xc, kind);
        e.mem.set_u32(out.addr() + 8, cell_id);
        e.mem.set_u32(out.addr() + 4, 0);
        e.mem.set_u32(out.addr() + 0x10, 0);
    };
    let parent_kind = e.mem.u32(parent.addr() + 0xc).wrapping_sub(1);
    match parent_kind {
        0 | 2 | 4 => {
            let mut matches = false;
            if parent_kind == 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0055_16c0,
                    crate::cell_refs::cell_members::is_persistent(e, crate::word_as(cell))
                )
                .into_ret()
                .bool()
            {
                matches = true;
            }
            let wanted = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_4210,
                crate::cell_refs::cell_state::cell_sub_block_key(e, crate::word_as(cell))
            )
            .into_ret()
            .u32();
            if e.mem.u32(parent.addr() + 8) == wanted {
                matches = true;
            }
            if matches {
                fill(e, 6);
            }
        }
        5 if e.mem.u32(parent.addr() + 8) == cell_id => {
            let kind = if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_53d0,
                crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(this))
            )
            .into_ret()
            .bool()
            {
                8
            } else {
                9
            };
            fill(e, kind);
        }
        _ => {}
    }
}

// Typed from 0055e730
/// `TESObjectREFR::GetSaveSize` (Xbox PDB), virtual at +0x50: the number of
/// bytes `Save` writes for the change flags `flags` (16 bits, wrapping).
/// Starts from `TESForm`'s size (`00484bf0`) and adds: 6 when the game uses
/// save-game blocks, the container changes' size (flag 0x20), the actor
/// extras' size (for an actor), `2 +` `0055f880` (flag 0x10000000 on a
/// non-actor), `2 +` `00560350` (flag 4) and 4 (flag 0x10 with a save
/// version of 0x43 or more). With the debug switch (`011de4e8`'s byte) set it
/// logs the size it computed (`GetSaveSize(): ...`).
pub fn fn_0055e730(e: &mut Engine, this: Ptr<TESObjectREFR>, flags: u32) -> u16 {
    let me = this.addr();
    let base = typed_call!(
        crate::forms::FAMILY,
        0x0048_4bf0,
        crate::forms::tesform::flags_save_size(e, crate::word_as(this), crate::word_as(flags))
    )
    .into_ret()
    .u16();
    let mut total: u16 = base;
    let save_load = global_ptr(e, GLOBAL_SAVE_LOAD);
    if typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(save_load)
        )
    )
    .into_ret()
    .bool()
    {
        total = total.wrapping_add(4);
        total = total.wrapping_add(2);
    }
    if flags & 0x20 != 0 {
        let list = extra_list(e, me);
        let changes = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8520,
            crate::extra_data::access::container_changes(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        let size = typed_call!(
            crate::forms::FAMILY,
            0x004d_3960,
            crate::forms::inventory_stacks::inventory_save_size(e, crate::word_as(changes))
        )
        .into_ret()
        .u16();
        total = total.wrapping_add(size);
    }
    // (the code also tests `flags & 0`, which is never set)
    if is_actor(e, me) {
        let list = extra_list(e, me);
        let size = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2c40,
            crate::extra_data::save_game::save_size(
                e,
                crate::word_as(list),
                crate::word_as(flags),
                crate::word_as(this)
            )
        )
        .into_ret()
        .u16();
        total = total.wrapping_add(size);
    }
    if flags & 0x1000_0000 != 0 && !is_actor(e, me) {
        total = total.wrapping_add(2);
        let size = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_f880,
            crate::cell_refs::components::tesobjectrefr_query_in_order_2(e, crate::word_as(this))
        )
        .into_ret()
        .u16();
        total = total.wrapping_add(size);
    }
    if flags & 4 != 0 {
        total = total.wrapping_add(2);
        let size = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_0350,
            crate::cell_refs::object_refr::fn_00560350(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u16();
        total = total.wrapping_add(size);
    }
    let version = typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
    )
    .into_ret()
    .u8();
    if version >= 0x43 && flags & 0x10 != 0 {
        total = total.wrapping_add(4);
    }
    let switch = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(GLOBAL_DEBUG_SWITCHES))
    )
    .into_ret()
    .u32();
    if e.mem.u8(switch) != 0 {
        let world = typed_call!(
            crate::multibound::FAMILY,
            0x004f_d3e0,
            crate::multibound::getters::world_space(e, crate::word_as(save_load))
        )
        .into_ret()
        .u32();
        let written = (total as u32).wrapping_sub(base as u32);
        if world != 0 {
            let form_id = e.mem.u32(world);
            let form = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
            )
            .into_ret()
            .u32();
            let name = e.vcall(form, 0x130, &args![]).u32();
            let extra = e.mem.u32(world + 5);
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words SAVE_SIZE_FORMAT, written, form_id, name, extra, SOURCE_LINE, SOURCE_FILE);
        } else {
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words SAVE_SIZE_SHORT_FORMAT, written, SOURCE_LINE, SOURCE_FILE);
        }
    }
    total
}
pub(crate) const ZERO_DOUBLE: u32 = 0x0101_2060;
/// The `double` `-1.0` that marks "use the default blend time", and the
/// `float` default `011c3c08` replaces it with (the callers pass the
/// `float` `-1.0` at `01012054`).
pub(crate) const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
pub(crate) const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
pub(crate) const DEFAULT_BLEND_TIME: u32 = 0x011c_3c08;
/// `FLT_MAX` (`0102f510`), negated for the sequence's time offset.
pub(crate) const FLOAT_MAX: u32 = 0x0102_f510;
/// Doubles and the `float` of `fn_0055ffa0`'s time stepping: the divisor
/// `20.0`, the smallest step as a `double` and as a `float`.
pub(crate) const STEP_DIVISOR: u32 = 0x0102_fc70;
pub(crate) const MIN_STEP_DOUBLE: u32 = 0x0102_fc68;
pub(crate) const MIN_STEP_FLOAT: u32 = 0x0102_fc64;
/// The `float` constants of `fn_005612a0`: `0.5`, `3.0` and `0.0`.
pub(crate) const HALF: u32 = 0x0101_6248;
pub(crate) const THREE: u32 = 0x0101_7718;
pub(crate) const ZERO_FLOAT: u32 = 0x0101_1d78;

/// The game's `TESSaveLoadGame` stream (`this` is the object at
/// [`GLOBAL_SAVE_LOAD`]): write `size` bytes from a buffer
/// (`008579b0`), read `size` bytes into one (`008579e0`), skip `size`
/// bytes (`00857bd0`), the current position, a pointer into the buffer
/// (`00825c00`), and the current save version byte (`008df040`).
pub(crate) const SAVE_WRITE: u32 = 0x0085_79b0;
pub(crate) const SAVE_READ: u32 = 0x0085_79e0;
pub(crate) const SAVE_SKIP: u32 = 0x0085_7bd0;
pub(crate) const SAVE_POSITION: u32 = 0x0082_5c00;
pub(crate) const SAVE_VERSION: u32 = 0x008d_f040;
/// `TESSaveLoadGame::UseSaveGameBlocks` (Xbox PDB).
pub(crate) const USE_SAVE_GAME_BLOCKS: u32 = 0x0086_2110;
/// Returns false in this build (`XOR AL,AL`); the code asks it before
/// anything it keeps only for the Xbox.
pub(crate) const SAVE_LOAD_UNAVAILABLE: u32 = 0x0047_c850;
/// The form header of the form being saved (`[this + 0x88]`,
/// `m_pCurrentlySavingFormHeader`) and being loaded (`[this + 0x84]`,
/// `m_pCurrentlyLoadingFormHeader`); the header holds the form ID at +0,
/// the flags at +5 and the version byte at +9.
pub(crate) const SAVING_FORM_HEADER: u32 = 0x004f_d3e0;
pub(crate) const LOADING_FORM_HEADER: u32 = 0x004f_d3c0;
/// `TESForm::SaveGameDataOLD(buffer, size)` and
/// `TESForm::LoadGameDataOLD(buffer, size)` (Xbox PDB): write or read
/// through the game's stream.
pub(crate) const FORM_SAVE_DATA: u32 = 0x0048_4ce0;
pub(crate) const FORM_LOAD_DATA: u32 = 0x0048_4d00;
/// The form-level step `SaveGame` starts with (`0048xxx` counterpart of
/// `TESForm::LoadGame`, `00484c50`).
pub(crate) const FORM_SAVE_GAME: u32 = 0x0048_4c20;
pub(crate) const FORM_LOAD_GAME: u32 = 0x0048_4c50;
/// `TESForm::SetEmpty(empty)` and `TESForm::SetDisabled(disabled)`
/// (Xbox PDB).
pub(crate) const FORM_SET_EMPTY: u32 = 0x0048_4580;
pub(crate) const FORM_SET_DISABLED: u32 = 0x0048_4af0;
/// `ExtraDataList::SaveGame(flags, reference)` (`004235e0`) and
/// `ExtraDataList::LoadGame(flags, flags2, reference)` (`00424960`).
pub(crate) const EXTRA_SAVE_GAME: u32 = 0x0042_35e0;
pub(crate) const EXTRA_LOAD_GAME: u32 = 0x0042_4960;
/// `ExtraDataList::GetContainerChanges` (Xbox PDB), the save of those
/// changes (`004d3ab0`), and `InventoryChanges::GetInventoryChanges`
/// (Xbox PDB, cdecl: the reference).
pub(crate) const EXTRA_GET_CONTAINER_CHANGES: u32 = 0x0041_8520;
pub(crate) const CONTAINER_CHANGES_SAVE: u32 = 0x004d_3ab0;
pub(crate) const GET_INVENTORY_CHANGES: u32 = 0x004b_f220;
/// `InventoryChanges::LoadGame` (Xbox PDB).
pub(crate) const INVENTORY_CHANGES_LOAD: u32 = 0x004d_3cc0;
/// `BaseExtraList` flag test for `type` (`0041b3a0`, returns whether the
/// list has any of the bits), set (`0041b470`) and clear (`0041b440`).
pub(crate) const EXTRA_FLAG_TEST: u32 = 0x0041_b3a0;
pub(crate) const EXTRA_FLAG_SET: u32 = 0x0041_b470;
pub(crate) const EXTRA_FLAG_CLEAR: u32 = 0x0041_b440;
/// `ExtraDataList::RemoveLastFinishedSequence` (Xbox PDB) and
/// `ExtraDataList::GetLastFinishedSequence` (Xbox PDB).
pub(crate) const EXTRA_REMOVE_LAST_SEQUENCE: u32 = 0x0042_2920;
pub(crate) const EXTRA_GET_LAST_SEQUENCE: u32 = 0x0042_28f0;
/// `TESObjectREFR::RemoveWeapon` (Xbox PDB), and two helpers `LoadGame`
/// calls after it on the same reference.
pub(crate) const REMOVE_WEAPON: u32 = 0x0057_1b50;
pub(crate) const FORM_PREPARE: u32 = 0x0045_34f0;
pub(crate) const FORM_STEP: u32 = 0x0048_3710;
/// The functions of the reference's enable-state parent: `list`'s parent
/// (`0056a9f0`, a form or null) and whether this reference follows its
/// parent's state (`0056aa70`).
pub(crate) const ENABLE_PARENT: u32 = 0x0056_a9f0;
pub(crate) const FOLLOWS_ENABLE_PARENT: u32 = 0x0056_aa70;
/// `ProcessLists::PrintLists` is the name the map gives `008d0600`; the
/// body is `LoadGame`'s/`FinishInitLoadGame`'s first step (called with the
/// two flag words).
pub(crate) const LOAD_FIRST_STEP: u32 = 0x008d_0600;
/// `TESForm::...` flag tests: `IsDisabled`-like (`iFormFlags & 0x800`) is
/// [`FORM_IS_DISABLED`]; the deleted test is [`FORM_IS_DELETED`].
/// The Havok reference's loaded 3D: `0043fcd0(reference)` returns the
/// `NiAVObject` (the thread's cached one when it is the one being loaded,
/// else `pLoadedData->m_spData3D`).
pub(crate) const GET_LOADED_3D: u32 = 0x0043_fcd0;
/// `[this + 0xc]` of a 3D object (its first controller).
pub(crate) const GET_CONTROLLER: u32 = 0x0043_b230;
/// A checked cast: `(type record, object)`, cdecl, null for a null object.
/// With the record at [`MANAGER_TYPE`] it turns a controller into its
/// controller manager, with [`RIGID_BODY_TYPE`] a collision body reference
/// into its rigid body.
pub(crate) const CHECKED_CAST: u32 = 0x0065_3270;
pub(crate) const MANAGER_TYPE: u32 = 0x011f_36ac;
/// `NiControllerManager` methods (the map names two): `GetSequenceAt(i)`
/// (`00495d20`), the count (`00495d00`), `DeactivateAll(time)`
/// (`0048fef0`), `0047aa40(flag)`, `0047aab0(sequence, ...)`, "has
/// sequences to save" (`004f05a0`), and the lookup by `NiFixedString`
/// (`0047a520`).
pub(crate) const MANAGER_SEQUENCE_AT: u32 = 0x0049_5d20;
pub(crate) const MANAGER_SEQUENCE_COUNT: u32 = 0x0049_5d00;
pub(crate) const MANAGER_DEACTIVATE_ALL: u32 = 0x0048_fef0;
pub(crate) const MANAGER_SET_FLAG: u32 = 0x0047_aa40;
pub(crate) const MANAGER_ACTIVATE: u32 = 0x0047_aab0;
pub(crate) const MANAGER_FIND_SEQUENCE: u32 = 0x0047_a520;
/// `NiFixedString` constructor from a C string (`00438170`, `this`, the
/// text) and destructor (`004381b0`).
pub(crate) const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
pub(crate) const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
/// Pointers the exe keeps to the names of three sequences: "Unequip"
/// (`01197b5c`) and the entries 0 (`011977d8`) and 2 (`01197820`) of the
/// same table (stride 0x24, a name pointer first).
pub(crate) const NAME_UNEQUIP: u32 = 0x0119_7b5c;
pub(crate) const NAME_SEQUENCE_A: u32 = 0x0119_77d8;
pub(crate) const NAME_SEQUENCE_B: u32 = 0x0119_7820;
/// The table itself (`011977d8`, stride 0x24).
pub(crate) const NAME_TABLE: u32 = 0x0119_77d8;
/// A sequence's methods: its name holder (`00413f40` = `this + 8`),
/// the C string of a name holder (`0043b1b0`), `0044a670` (string
/// length, cdecl), whether it is a generic-location one (`008041a0`,
/// the map's `LowProcess::GetGenericLocation`), `004efb10` (bytes the
/// sequence's data takes), `004efb20(blend)` (saves it), `004efbc0(blend)`
/// (loads it), `004efaa0()` (the size of an empty record) and the time
/// offset (`00759450`, `[this + 0x2c]`, in ST0), `00639aa0` (`[this +
/// 0x48]`, in ST0), `0098adb0(offset)` (sets `[this + 0x48]`).
pub(crate) const SEQUENCE_NAME_HOLDER: u32 = 0x0041_3f40;
pub(crate) const NAME_TEXT: u32 = 0x0043_b1b0;
pub(crate) const SEQUENCE_IS_GENERIC: u32 = 0x0080_41a0;
pub(crate) const SEQUENCE_LOAD: u32 = 0x004e_fbc0;
pub(crate) const EMPTY_SEQUENCE_SIZE: u32 = 0x004e_faa0;
pub(crate) const SEQUENCE_OFFSET_TIME: u32 = 0x0075_9450;
pub(crate) const SEQUENCE_DURATION: u32 = 0x0063_9aa0;
pub(crate) const SEQUENCE_SET_OFFSET: u32 = 0x0098_adb0;
/// `strcmp`-like compare of two C strings (`00408b20`, cdecl, 0 when equal)
/// and `"Arrow"`.
pub(crate) const STRING_COMPARE: u32 = 0x0040_8b20;
pub(crate) const ARROW: u32 = 0x0102_031c;
/// `0043d410(this, value, a, b)`: the 9-byte record `00a59c60` and
/// `00a59c90` take (a `float` and two bytes), and the two functions that
/// take it on a 3D object.
pub(crate) const MAKE_VELOCITY: u32 = 0x0043_d410;
pub(crate) const SET_3D_VELOCITY: u32 = 0x00a5_9c60;
pub(crate) const ADD_3D_VELOCITY: u32 = 0x00a5_9c90;
/// `NiAVObject`-side functions of the Havok walk: the collision root of a
/// 3D (`004a8b00`), the walker over a node's collision objects
/// (`00c68900(node, visitor, callback)`), and `00c6a350(node, a, b, c, d)`
/// (the map's `bhkWorld::SetMotion`-like call), `00c8f210(node, a, b)`
/// and `00c9b670(node, vector, a, time, b)` (the knock-down), and
/// `00c7c150(controller, 1)` (disable a ragdoll animation).
pub(crate) const COLLISION_ROOT: u32 = 0x004a_8b00;
pub(crate) const WALK_COLLISION: u32 = 0x00c6_8900;
pub(crate) const SET_MOTION: u32 = 0x00c6_a350;
pub(crate) const SET_FIXED: u32 = 0x00c8_f210;
pub(crate) const KNOCK_DOWN: u32 = 0x00c9_b670;
pub(crate) const DISABLE_RAGDOLL_ANIM: u32 = 0x00c7_c150;
pub(crate) const SET_HAVOK_WEAPON: u32 = 0x008a_5f20;
pub(crate) const NODE_BODY_REF: u32 = 0x006f_a820;
pub(crate) const RIGID_BODY_TYPE: u32 = 0x0126_81c0;
/// `0043b300(type record, object)`: whether `object` is of that type
/// (cdecl); the two records the Havok callbacks test.
pub(crate) const IS_OF_TYPE: u32 = 0x0043_b300;
pub(crate) const WEAPON_NODE_TYPE: u32 = 0x0126_817c;
pub(crate) const SKIPPED_NODE_TYPE: u32 = 0x011f_9140;
/// The default constructors the compiler calls on a stack `NiPoint3` or
/// `hkVector4` (`006815c0`, which just returns `this`) and on a quaternion
/// (`006240d0`).
pub(crate) const VECTOR_CONSTRUCT: u32 = LIST_ITEM_SLOT;
/// `hkVector4` to `NiPoint3` (`00458620(dest, source)`, cdecl),
/// `NiPoint3` to `hkVector4` (`004a3e00(dest, source)`, cdecl),
/// `hkVector4` to `NiPoint3` for velocities (`004a3970(dest, source)`),
/// `NiQuaternion` to `hkQuaternion` (`00561500(dest, source)`, cdecl)
/// and the 16-byte copy (`004a3c90(dest, source)`).
pub(crate) const VECTOR_TO_NI: u32 = 0x0045_8620;
pub(crate) const NI_TO_VECTOR: u32 = 0x004a_3e00;
pub(crate) const COPY_16_BYTES: u32 = 0x004a_3c90;
/// The rigid-body functions the Havok callbacks use (a flag setter and two
/// vector setters; the save writes the two vectors in the order the load
/// reads them back):
/// `00561580(body, flag)`, `005615d0(body, vector)`, `00561630(body,
/// vector)`, the load handler for older saves (`00561860`) and
/// `00496080(x, 0x14, time)` / `004964d0(x)` (the animation group clear).
pub(crate) const BODY_FLAG_SETTER: u32 = 0x0056_1580;
pub(crate) const BODY_SET_FIRST_VECTOR: u32 = 0x0056_15d0;
pub(crate) const BODY_SET_SECOND_VECTOR: u32 = 0x0056_1630;
pub(crate) const LOAD_OLD_HAVOK: u32 = 0x0056_1860;
pub(crate) const CLEAR_ANIM_GROUP: u32 = 0x0049_6080;
pub(crate) const ANIM_FINISH: u32 = 0x0049_64d0;
/// `NiQuaternion::FromRotation(matrix)` (`00a6df40`, `this` the
/// quaternion) and `TESObjectREFR::GetOrientation(matrix)` (`0056fa00`).
pub(crate) const QUATERNION_FROM_ROTATION: u32 = 0x00a6_df40;
pub(crate) const GET_ORIENTATION: u32 = 0x0056_fa00;
/// The reference's location accessor, set functions of the 3D
/// (`00440460(node, location)`, `0043fa80(node, orientation)`),
/// `bhkWorld::UpdatePosition(node, a, b)` (`00c69f50`, cdecl) and
/// `0046a010(reference, flag)`.
pub(crate) const SET_3D_LOCATION: u32 = 0x0044_0460;
pub(crate) const SET_3D_ORIENTATION: u32 = 0x0043_fa80;
pub(crate) const UPDATE_POSITION: u32 = 0x00c6_9f50;
pub(crate) const FINISH_INIT_LAST: u32 = 0x0046_a010;
/// `TESObjectREFR` handlers `fn_0055f240` calls: `00574920(this, flag)`,
/// `BGSOpenCloseForm::IsOpenCloseForm(form)` (`0047a490`, cdecl),
/// `BGSOpenCloseForm::SetOpenState(reference, state, flag)`
/// (`0047aec0`, cdecl), the open-state getter (`00572d30(this, 8)`),
/// the "was in the middle of a transition" test (`00632ce0`),
/// `TESObjectREFR::RestoreRagDollData` (`00577330`), `00579ac0`, `00477ba0`.
pub(crate) const RESET_STATE: u32 = 0x0057_4920;
pub(crate) const IS_OPEN_CLOSE_FORM: u32 = 0x0047_a490;
pub(crate) const SET_OPEN_STATE: u32 = 0x0047_aec0;
pub(crate) const GET_OPEN_STATE: u32 = 0x0057_2d30;
pub(crate) const SAVE_LOAD_TEST_632CE0: u32 = 0x0063_2ce0;
pub(crate) const RESTORE_RAGDOLL_DATA: u32 = 0x0057_7330;
pub(crate) const REFR_DISABLE_FIX: u32 = 0x0057_9ac0;
pub(crate) const FORM_IS_KIND_477BA0: u32 = 0x0047_7ba0;
/// `0055f970`'s other callees: the head-controller test `004b5bf0`
/// (`HasMorpherController`, cdecl), `0040_4dc0(sequence name, "Unequip")`
/// (cdecl compare) and `004b5c80(object)` (cdecl, bool).
pub(crate) const HAS_MORPHER_CONTROLLER: u32 = 0x004b_5bf0;
pub(crate) const SEQUENCE_NAME_COMPARE: u32 = 0x0040_4dc0;
pub(crate) const IS_ACTOR_3D: u32 = 0x004b_5c80;
/// `0042_6020(list, flags, flags2, reference, base)`: the extra-data
/// handler `fn_0055f5f0` ends with.
pub(crate) const EXTRA_AFTER_LOAD: u32 = 0x0042_6020;
/// `InventoryChanges` handlers `fn_0055f5f0` and `FinishInitLoadGame`
/// call on the changes.
pub(crate) const INVENTORY_CHANGES_STEP_A: u32 = 0x004d_4030;
pub(crate) const INVENTORY_CHANGES_STEP_B: u32 = 0x004d_1960;
/// `00567490(reference, scale)`: the scale setter `LoadGame` calls.
pub(crate) const SET_SCALE: u32 = 0x0056_7490;
/// `0085f2b0(game, reference, size)` and `0085f5a0(game, reference,
/// size)`: the loaders of the older `0x10000000` and `4` records.
pub(crate) const LOAD_OLD_RECORD_A: u32 = 0x0085_f2b0;
pub(crate) const LOAD_OLD_RECORD_B: u32 = 0x0085_f5a0;

/// The tag the save game writes ahead of a reference's block: the constant
/// `0x424c4f4b` ("BLOK" read as a big-endian constant), which the file holds
/// as the bytes `KOLB`.
pub(crate) const BLOCK_TAG: u32 = tag(b"KOLB");
/// The source line the save and load of this unit report.
pub(crate) const SAVE_GAME_LINE: u32 = 0x0b01;
pub(crate) const LOAD_GAME_HEADER_LINE: u32 = 0x0b10;
pub(crate) const LOAD_GAME_END_LINE: u32 = 0x0b8f;
/// Message formats (exe strings) of `SaveGame`, `LoadGame` and the Havok
/// load.
pub(crate) const SAVE_GAME_FORMAT: u32 = 0x0101_53a0;
pub(crate) const SAVE_GAME_SHORT_FORMAT: u32 = 0x0101_536c;
pub(crate) const SAVE_BLOCK_TOO_LARGE_MESSAGE: u32 = 0x0101_5318;
pub(crate) const BLOCK_HEADER_FORM_FORMAT: u32 = 0x0101_5718;
pub(crate) const BLOCK_HEADER_FORMAT: u32 = 0x0101_56a8;
pub(crate) const LOAD_OVERRUN_FORM_FORMAT: u32 = 0x0101_5588;
pub(crate) const LOAD_UNDERRUN_FORM_FORMAT: u32 = 0x0101_5500;
pub(crate) const LOAD_OVERRUN_FORMAT: u32 = 0x0101_54a0;
pub(crate) const LOAD_UNDERRUN_FORMAT: u32 = 0x0101_5440;
pub(crate) const HAVOK_NO_3D_FORMAT: u32 = 0x0102_fc78;
pub(crate) const HAVOK_BONE_COUNT_FORMAT: u32 = 0x0102_fd38;
pub(crate) const HAVOK_WEAPON_BONE_FORMAT: u32 = 0x0102_fcc8;
pub(crate) const TRUE_TEXT: u32 = 0x0102_fd2c;
pub(crate) const FALSE_TEXT: u32 = 0x0102_fd24;

/// The reference's loaded 3D (`NiAVObject*`), null when it has none.
pub(crate) fn loaded_3d(e: &mut Engine, refr: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(refr))
    )
    .addr()
}

/// The first controller of a 3D object (`[obj + 0xc]`).
pub(crate) fn controller_of(e: &mut Engine, obj3d: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(obj3d))
    )
    .addr()
}

/// The controller manager the 3D's first controller casts to, or 0.
pub(crate) fn manager_of(e: &mut Engine, controller: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(
            e,
            crate::word_as(MANAGER_TYPE),
            crate::word_as(controller)
        )
    )
    .into_ret()
    .u32()
}

/// The C string of a sequence's name (`0043b1b0(00413f40(sequence))`).
pub(crate) fn sequence_name(e: &mut Engine, sequence: u32) -> u32 {
    let holder = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(sequence))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(holder))
    )
    .into_ret()
    .u32()
}

/// The sequence of `manager` whose name is the C string at the pointer
/// stored in the global `name_global`: builds the `NiFixedString`, looks
/// it up (`0047a520`) and destroys it.
pub(crate) fn find_sequence(e: &mut Engine, manager: u32, name_global: u32) -> u32 {
    let name = e.global::<u32>(name_global);
    e.with_stack(4, |e, fixed| {
        let handle = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(fixed),
                crate::word_as(name)
            )
        )
        .addr();
        let sequence = typed_call!(
            crate::forms::FAMILY,
            0x0047_a520,
            crate::forms::bgsopencloseform::fn_0047a520(
                e,
                crate::word_as(manager),
                crate::word_as(handle)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(fixed))
        );
        sequence
    })
}

/// The `float` result of a sequence getter in ST0.
pub(crate) fn float_of(e: &mut Engine, addr: u32, object: u32) -> f32 {
    e.call(addr, &args![object]).f32()
}

/// Gives a 3D object its velocity record: `0043d410(record, value, 1, 0)`
/// (`value` is the sequence's offset time) then `00a59c60(node, record)`.
pub(crate) fn set_velocity_record(e: &mut Engine, obj3d: u32, value: f32, a: u32, b: u32) {
    e.with_stack(0xc, |e, record| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(record),
                crate::word_as(value),
                crate::word_as(a),
                crate::word_as(b)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(obj3d), crate::word_as(record))
        );
    });
}

/// Drops the weapon of an actor that has one drawn: the sequence both
/// `LoadGame` and `fn_0055f240` run when the container changed.
pub(crate) fn drop_drawn_weapon(e: &mut Engine, this: Ptr<TESObjectREFR>) {
    let me = this.addr();
    if is_actor(e, me) && e.vcall(me, 0x21c, &args![]).bool() {
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_1b50,
            crate::refr_3d::equip::tes_object_refr_remove_weapon(e, crate::word_as(this))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_34f0,
            crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(1u32))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(this))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(this))
        );
    }
}

/// Sets the reference's disabled state from its enable-state parent
/// `parent` (`0056a9f0`'s result): the same as the parent's, or the
/// opposite when the reference follows it inverted (`0056aa70`).
pub(crate) fn follow_enable_parent(e: &mut Engine, this: Ptr<TESObjectREFR>, parent: u32) {
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_aa70,
        crate::cell_refs::refr_members::parent_flag_0(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        let disabled = typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, parent));
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4af0,
            crate::forms::tesform::set_disabled(e, crate::word_as(this), crate::word_as(!disabled))
        );
    } else {
        let disabled = typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, parent));
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4af0,
            crate::forms::tesform::set_disabled(e, crate::word_as(this), crate::word_as(disabled))
        );
    }
}

/// The open/close extra flag step `LoadGame`'s sibling `fn_0055f240` and
/// `LoadGame` share: if the list has bit 8, sets it (`0041b470`), else
/// clears it (`0041b440`).
pub(crate) fn copy_open_state_flag(e: &mut Engine, me: u32) {
    let list = extra_list(e, me);
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0041_b3a0,
        crate::extra_data::setters::has_action_flag(e, crate::word_as(list), crate::word_as(8u32))
    )
    .into_ret()
    .bool()
    {
        let list = extra_list(e, me);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_b470,
            crate::extra_data::setters::remove_action_flags(
                e,
                crate::word_as(list),
                crate::word_as(8u32)
            )
        );
    } else {
        let list = extra_list(e, me);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_b440,
            crate::extra_data::setters::add_action_flags(
                e,
                crate::word_as(list),
                crate::word_as(8u32)
            )
        );
    }
}

// Typed from 0055e940
/// `TESObjectREFR::SaveGame` (Xbox PDB), virtual: writes the change flags
/// `flags` of the reference into the save game.
///
/// Starts with the form's own step (`00484c20`). With save blocks
/// (`TESSaveLoadGame::UseSaveGameBlocks`) it frames its data in a block:
/// the tag `BLOK`, then a 16-bit size that it patches at the end (and
/// reports, as a message, when the block is larger than 0xFFFF bytes).
/// In the block: the container changes (flag 0x20), the extra data of an
/// actor, the controller data (flag 0x10000000, non-actors) with its
/// 16-bit size, the Havok record (flag 4) with its size, and the scale
/// (flag 0x10, version 0x43 or later). With the debug switch set it logs
/// the size it wrote (`SaveGame(): ...`).
pub fn tes_object_refr_save_game(e: &mut Engine, this: Ptr<TESObjectREFR>, flags: u32) {
    let me = this.addr();
    let save_load = global_ptr(e, GLOBAL_SAVE_LOAD);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4c20,
        crate::forms::tesform::save_flags(e, crate::word_as(this), crate::word_as(flags))
    );
    e.with_stack(0x30, |e, frame| {
        // The game's locals: the block size, the tag, a size word and the
        // Havok record.
        let size_slot = frame.addr();
        let tag_slot = frame.addr() + 4;
        let word_slot = frame.addr() + 8;
        let record: Ptr<HavokSaveData> = Ptr::new(frame.addr() + 0x10);
        let mut size_field = 0u32;
        let mut entry_position = typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(save_load))).into_ret().u32();
        let switches = typed_call!(crate::game_update::FAMILY, 0x0040_8d60, crate::game_update::readers::setting_byte(e, crate::word_as(GLOBAL_DEBUG_SWITCHES))).into_ret().u32();
        if e.mem.u8(switches) != 0 {
            entry_position = typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(save_load))).into_ret().u32();
        }
        if typed_call!(crate::forms::FAMILY, 0x0086_2110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(save_load))).into_ret().bool() {
            e.mem.set_u32(tag_slot, BLOCK_TAG);
            typed_call!(crate::forms::FAMILY, 0x0085_79b0, crate::forms::operations::tessaveloadgame_invoke_memcpy(e, crate::word_as(save_load), crate::word_as(tag_slot), crate::word_as(4u32)));
            size_field = typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(save_load))).into_ret().u32();
            typed_call!(crate::forms::FAMILY, 0x0085_79b0, crate::forms::operations::tessaveloadgame_invoke_memcpy(e, crate::word_as(save_load), crate::word_as(size_slot), crate::word_as(2u32)));
        }
        if flags & 0x20 != 0 {
            let list = extra_list(e, me);
            let changes = typed_call!(crate::extra_data::FAMILY, 0x0041_8520, crate::extra_data::access::container_changes(e, crate::word_as(list))).into_ret().u32();
            typed_call!(crate::forms::FAMILY, 0x004d_3ab0, crate::forms::inventory_stacks::save_entries(e, crate::word_as(changes)));
        }
        // (the code also tests `flags & 0`, which is never set)
        if is_actor(e, me) {
            let list = extra_list(e, me);
            typed_call!(crate::extra_data::FAMILY, 0x0042_35e0, crate::extra_data::save_game::save_game(e, crate::word_as(list), crate::word_as(flags), crate::word_as(this)));
        }
        if flags & 0x1000_0000 != 0 && !is_actor(e, me) {
            let size = typed_call!(crate::cell_refs::FAMILY, 0x0055_f880, crate::cell_refs::components::tesobjectrefr_query_in_order_2(e, crate::word_as(this))).into_ret().u16();
            e.mem.set_u16(word_slot, size);
            typed_call!(crate::forms::FAMILY, 0x0048_4ce0, crate::forms::tesform::save_game_data_old(e, crate::word_as(this), crate::word_as(word_slot), crate::word_as(2u32)));
            if e.mem.u16(word_slot) != 0 {
                typed_call!(crate::cell_refs::FAMILY, 0x0055_f900, crate::cell_refs::components::tesobjectrefr_invoke_minus_one_float(e, crate::word_as(this)));
            }
        }
        if flags & 4 != 0 {
            typed_call!(crate::cell_refs::FAMILY, 0x0055_ebf0, crate::cell_refs::lifecycle::tesobjectrefr_construct(e, crate::word_as(record)));
            let size = typed_call!(crate::cell_refs::FAMILY, 0x0056_0350, crate::cell_refs::object_refr::fn_00560350(e, crate::word_as(this), crate::word_as(record))).into_ret().u16();
            e.mem.set_u16(word_slot, size);
            typed_call!(crate::forms::FAMILY, 0x0048_4ce0, crate::forms::tesform::save_game_data_old(e, crate::word_as(this), crate::word_as(word_slot), crate::word_as(2u32)));
            if e.mem.u16(word_slot) != 0 {
                e.inline_helper().call(0x0056_04b0, &args![this, record]);
            }
        }
        if typed_call!(crate::ai::FAMILY, 0x008d_f040, crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))).into_ret().u8() >= 0x43 && flags & 0x10 != 0 {
            typed_call!(crate::forms::FAMILY, 0x0048_4ce0, crate::forms::tesform::save_game_data_old(e, crate::word_as(this), crate::word_as(me + TESObjectREFR::fRefScale.off), crate::word_as(4u32)));
        }
        let switches = typed_call!(crate::game_update::FAMILY, 0x0040_8d60, crate::game_update::readers::setting_byte(e, crate::word_as(GLOBAL_DEBUG_SWITCHES))).into_ret().u32();
        if e.mem.u8(switches) != 0 {
            let position = typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(save_load))).into_ret().u32();
            let header = typed_call!(crate::multibound::FAMILY, 0x004f_d3e0, crate::multibound::getters::world_space(e, crate::word_as(save_load))).into_ret().u32();
            let written = position.wrapping_sub(entry_position);
            if header != 0 {
                let form_id = e.mem.u32(header);
                let form = typed_call!(crate::forms::FAMILY, 0x0048_39c0, crate::forms::tesform::form_by_id(e, crate::word_as(form_id))).into_ret().u32();
                let name = e.vcall(form, 0x130, &args![]).u32();
                let extra = e.mem.u32(header + 5);
                typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words SAVE_GAME_FORMAT, written, form_id, name, extra, SAVE_GAME_LINE, SOURCE_FILE);
            } else {
                typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words SAVE_GAME_SHORT_FORMAT, written, SAVE_GAME_LINE, SOURCE_FILE);
            }
        }
        if typed_call!(crate::forms::FAMILY, 0x0086_2110, crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(e, crate::word_as(save_load))).into_ret().bool() {
            let position = typed_call!(crate::scene::FAMILY, 0x0082_5c00, crate::scene::frame::word_at_14(e, crate::word_as(save_load))).into_ret().u32();
            if position > size_field.wrapping_add(0xffff) {
                e.call(
                    MESSAGE,
                    &args![SAVE_BLOCK_TOO_LARGE_MESSAGE, SOURCE_FILE, SAVE_GAME_LINE],
                );
            }
            e.mem
                .set_u16(size_field, position.wrapping_sub(size_field) as u16);
        }
    });
}

// Typed from 0055ec40
/// `TESObjectREFR::LoadGame` (Xbox PDB), virtual: reads the change flags
/// `flags` of the reference back from the save game (`flags2` is the
/// second flag word the callers pass).
///
/// Reads and checks the `BLOK` block header when save blocks are in use
/// (messages `SAVELOAD: (LoadGame Buffer error) ...` on a bad tag), then
/// follows the order of `SaveGame`: the base form step, the disabled
/// state from the enable-state parent, the container changes, the extra
/// data, the controller data, the Havok record, the scale and the
/// open/close flags. It ends by clearing the loaded water data and, with
/// blocks, reports a read that ended before (underrun) or after (overrun)
/// the block's recorded size.
pub fn tes_object_refr_load_game(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
    flags: u32,
    flags2: u32,
) {
    let me = this.addr();
    let save_load = global_ptr(e, GLOBAL_SAVE_LOAD);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4c50,
        crate::forms::tesform::load_game(
            e,
            crate::word_as(this),
            crate::word_as(flags),
            crate::word_as(flags2)
        )
    );
    if !is_actor(e, me) && flags & 0x20_0000 != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4580,
            crate::forms::tesform::set_empty(e, crate::word_as(this), crate::word_as(1u32))
        );
    }
    e.with_stack(0x10, |e, frame| {
        let tag_slot = frame.addr();
        let size_slot = frame.addr() + 4;
        let word_slot = frame.addr() + 8;
        e.mem.set_u16(size_slot, 0);
        let mut block_start = 0u32;
        if typed_call!(
            crate::forms::FAMILY,
            0x0086_2110,
            crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
                e,
                crate::word_as(save_load)
            )
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(tag_slot),
                    crate::word_as(4u32)
                )
            );
            if e.mem.u32(tag_slot) != BLOCK_TAG {
                let header = typed_call!(
                    crate::forms::FAMILY,
                    0x004f_d3c0,
                    crate::forms::fields::read_u32_at_84(e, crate::word_as(save_load))
                )
                .into_ret()
                .u32();
                if header != 0 {
                    let form_id = e.mem.u32(header);
                    let form = typed_call!(
                        crate::forms::FAMILY,
                        0x0048_39c0,
                        crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
                    )
                    .into_ret()
                    .u32();
                    let name = e.vcall(form, 0x130, &args![]).u32();
                    let version = u32::from(e.mem.u8(header + 9));
                    let header_flags = e.mem.u32(header + 5);
                    e.call(
                        MESSAGE,
                        &args![
                            BLOCK_HEADER_FORM_FORMAT,
                            SOURCE_FILE,
                            LOAD_GAME_HEADER_LINE,
                            form_id,
                            name,
                            version,
                            header_flags
                        ],
                    );
                } else {
                    let version = u32::from(
                        typed_call!(
                            crate::ai::FAMILY,
                            0x008d_f040,
                            crate::ai::fields::highprocess_read_u8_at_80(
                                e,
                                crate::word_as(save_load)
                            )
                        )
                        .into_ret()
                        .u8(),
                    );
                    e.call(
                        MESSAGE,
                        &args![
                            BLOCK_HEADER_FORMAT,
                            SOURCE_FILE,
                            LOAD_GAME_HEADER_LINE,
                            version
                        ],
                    );
                }
            }
            block_start = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(save_load))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(size_slot),
                    crate::word_as(2u32)
                )
            );
        }
        if typed_call!(
            crate::draw::FAMILY,
            0x0047_c850,
            crate::draw::shapes::answers_false(e, crate::word_as(save_load))
        )
        .into_ret()
        .bool()
        {
            let parent = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_a9f0,
                crate::cell_refs::refr_members::enable_state_parent(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if parent != 0 {
                follow_enable_parent(e, this, parent);
            }
        }
        if flags & 1 != 0
            && (typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, this))
                || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)))
        {
            e.vcall(me, 0x1cc, &args![0u32, 1u32]);
        }
        if flags & 0x20 != 0
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d310,
                crate::cell_refs::script::has_container(e, crate::word_as(this))
            )
            .into_ret()
            .u32()
                != 0
        {
            drop_drawn_weapon(e, this);
            let list = extra_list(e, me);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_aeb0,
                crate::extra_data::setters::remove_container_changes(e, crate::word_as(list))
            );
            let actor = if is_actor(e, me) { me } else { 0 };
            if actor != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008a_dc50,
                    crate::ai::actor_life_state::process_slots_160_168(e, crate::word_as(actor))
                );
            }
            let changes = typed_call!(
                crate::forms::FAMILY,
                0x004b_f220,
                crate::forms::component_queries::inventory_changes_get_inventory_changes(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::forms::FAMILY,
                0x004d_3cc0,
                crate::forms::actor_inventory::inventory_changes_load_game(
                    e,
                    crate::word_as(changes)
                )
            );
        }
        let list = extra_list(e, me);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0042_69c0,
            crate::cell_refs::components::tesobjectrefr_invoke_extra_get_persistent_cell(
                e,
                crate::word_as(Ptr::<()>::new(list)),
                crate::word_as(flags | flags2),
                crate::word_as(this.cast::<()>())
            )
        );
        let mut mask = 0u32;
        if typed_call!(
            crate::ai::FAMILY,
            0x008d_f040,
            crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
        )
        .into_ret()
        .u8()
            < 0x43
        {
            mask |= 0x10;
        }
        if flags & mask != 0 || is_actor(e, me) {
            let list = extra_list(e, me);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_4960,
                crate::extra_data::save_game::load_game(
                    e,
                    crate::word_as(list),
                    crate::word_as(flags),
                    crate::word_as(flags2),
                    crate::word_as(this)
                )
            );
        }
        if flags & 0x1000_0000 != 0 && !is_actor(e, me) {
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(word_slot),
                    crate::word_as(2u32)
                )
            );
            let size = e.mem.u16(word_slot);
            if size != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0085_f2b0,
                    crate::forms::operations::tessaveloadgame_invoke_m_p_attached_animation_map(
                        e,
                        crate::word_as(save_load),
                        crate::word_as(this),
                        crate::word_as(u32::from(size))
                    )
                );
            }
        }
        if flags & 4 != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(word_slot),
                    crate::word_as(2u32)
                )
            );
            let size = e.mem.u16(word_slot);
            if size != 0 {
                // (the code also tests `flags & 0`, which is never set)
                typed_call!(
                    crate::forms::FAMILY,
                    0x0085_f5a0,
                    crate::forms::operations::tessaveloadgame_invoke_m_p_havok_data_map(
                        e,
                        crate::word_as(save_load),
                        crate::word_as(this),
                        crate::word_as(u32::from(size))
                    )
                );
            }
        }
        if typed_call!(
            crate::ai::FAMILY,
            0x008d_f040,
            crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
        )
        .into_ret()
        .u8()
            >= 0x43
            && flags & 0x10 != 0
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(me + TESObjectREFR::fRefScale.off),
                    crate::word_as(4u32)
                )
            );
            let scale = e.get(this, TESObjectREFR::fRefScale);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7490,
                crate::cell_refs::refr_models::fn_00567490(
                    e,
                    crate::word_as(this),
                    crate::word_as(scale)
                )
            );
        }
        if flags & 0x40_0000 != 0 {
            copy_open_state_flag(e, me);
        }
        if flags & 0x80_0000 != 0 {
            let list = extra_list(e, me);
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_2920,
                crate::extra_data::followers::remove_last_finished_sequence(
                    e,
                    crate::word_as(list)
                )
            );
        }
        let loaded: Ptr<LOADED_REF_DATA> = e.get(this, TESObjectREFR::pLoadedData).cast();
        if !loaded.is_null() {
            let height: f32 = e.global(LOADED_DATA_DEFAULT_HEIGHT);
            e.set(loaded, LOADED_REF_DATA::fRelevantWaterHeight, height);
            e.set(loaded, LOADED_REF_DATA::iUnderwaterCount, 0);
            e.set(loaded, LOADED_REF_DATA::pCurrentWaterObject, Ptr::NULL);
        }
        if typed_call!(
            crate::forms::FAMILY,
            0x0086_2110,
            crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
                e,
                crate::word_as(save_load)
            )
        )
        .into_ret()
        .bool()
        {
            let position = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(save_load))
            )
            .into_ret()
            .u32();
            let header = typed_call!(
                crate::forms::FAMILY,
                0x004f_d3c0,
                crate::forms::fields::read_u32_at_84(e, crate::word_as(save_load))
            )
            .into_ret()
            .u32();
            let expected = u32::from(e.mem.u16(size_slot)).wrapping_add(block_start);
            if header != 0 {
                let form_id = e.mem.u32(header);
                let form = typed_call!(
                    crate::forms::FAMILY,
                    0x0048_39c0,
                    crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
                )
                .into_ret()
                .u32();
                if position > expected {
                    let name = e.vcall(form, 0x130, &args![]).u32();
                    let version = u32::from(e.mem.u8(header + 9));
                    let header_flags = e.mem.u32(header + 5);
                    e.call(
                        MESSAGE,
                        &args![
                            LOAD_OVERRUN_FORM_FORMAT,
                            position.wrapping_sub(expected),
                            SOURCE_FILE,
                            LOAD_GAME_END_LINE,
                            form_id,
                            name,
                            version,
                            header_flags
                        ],
                    );
                } else if position < expected {
                    let name = e.vcall(form, 0x130, &args![]).u32();
                    let version = u32::from(e.mem.u8(header + 9));
                    let header_flags = e.mem.u32(header + 5);
                    e.call(
                        MESSAGE,
                        &args![
                            LOAD_UNDERRUN_FORM_FORMAT,
                            expected.wrapping_sub(position),
                            SOURCE_FILE,
                            LOAD_GAME_END_LINE,
                            form_id,
                            name,
                            version,
                            header_flags
                        ],
                    );
                }
            } else if position > expected {
                let version = u32::from(
                    typed_call!(
                        crate::ai::FAMILY,
                        0x008d_f040,
                        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
                    )
                    .into_ret()
                    .u8(),
                );
                e.call(
                    MESSAGE,
                    &args![
                        LOAD_OVERRUN_FORMAT,
                        position.wrapping_sub(expected),
                        SOURCE_FILE,
                        LOAD_GAME_END_LINE,
                        version
                    ],
                );
            } else if position < expected {
                let version = u32::from(
                    typed_call!(
                        crate::ai::FAMILY,
                        0x008d_f040,
                        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
                    )
                    .into_ret()
                    .u8(),
                );
                e.call(
                    MESSAGE,
                    &args![
                        LOAD_UNDERRUN_FORMAT,
                        expected.wrapping_sub(position),
                        SOURCE_FILE,
                        LOAD_GAME_END_LINE,
                        version
                    ],
                );
            }
        }
    });
}

// Typed from 0055f240
/// The second step of loading a reference (`flags` as in `LoadGame`),
/// virtual: the form's own step (`004534f0`), the controller data
/// (`fn_0055f970`, flag 0x10000000, non-actors), the actor extras
/// (`fn_004267d0`), the weapon and state reset after a container change
/// (flag 0x20), and, for open/close forms, the open state; then the
/// ragdoll data, and the disabled/deleted fix for three form types.
///
/// Branches that test `flags & 0` are compiled out and not translated;
/// the call to `0047c850`, whose result only feeds them, is kept.
pub fn fn_0055f240(e: &mut Engine, this: Ptr<TESObjectREFR>, flags: u32) {
    let me = this.addr();
    let save_load = global_ptr(e, GLOBAL_SAVE_LOAD);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(flags))
    );
    if !is_actor(e, me) && flags & 0x20_0000 != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4580,
            crate::forms::tesform::set_empty(e, crate::word_as(this), crate::word_as(0u32))
        );
    }
    typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(save_load))
    );
    if flags & 0x1000_0000 != 0 && !is_actor(e, me) {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_f970,
            crate::cell_refs::object_refr::fn_0055f970(e, crate::word_as(this))
        );
    }
    if is_actor(e, me) {
        let list = extra_list(e, me);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0042_67d0,
            crate::cell_refs::components::tesobjectrefr_invoke_extra_remove_type(
                e,
                crate::word_as(Ptr::<()>::new(list)),
                crate::word_as(flags),
                crate::word_as(this.cast::<()>())
            )
        );
    }
    if flags & 0x20 != 0 {
        drop_drawn_weapon(e, this);
        if !typed_call!(
            crate::draw::FAMILY,
            0x0047_c850,
            crate::draw::shapes::answers_false(e, crate::word_as(save_load))
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0057_4920,
                crate::forms::unplaced_a_005::inventory::ref_reset_inventory(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u32)
                )
            );
        } else {
            e.vcall(me, 0x208, &args![0u32]);
        }
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_a490,
        crate::forms::bgsopencloseform::bgs_open_close_form_is_open_close_form(
            e,
            crate::word_as(base)
        )
    )
    .into_ret()
    .bool()
    {
        if flags & 0x40_0000 != 0
            && !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::env::FAMILY,
                0x0063_2ce0,
                crate::env::cast::pick_result(e, crate::word_as(save_load))
            ))
            .bool()
        {
            copy_open_state_flag(e, me);
        }
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_f5b0,
            crate::cell_refs::fields::tes_save_load_game_read_u32_at_48(
                e,
                crate::word_as(Ptr::<()>::new(save_load))
            )
        )
        .into_ret()
        .bool()
        {
            let state = typed_call!(
                crate::game_update::FAMILY,
                0x0057_2d30,
                crate::game_update::script_blocks::has_action(
                    e,
                    crate::word_as(this),
                    crate::word_as(8u32)
                )
            )
            .into_ret()
            .u8();
            typed_call!(
                crate::forms::FAMILY,
                0x0047_aec0,
                crate::forms::bgsopencloseform::bgs_open_close_form_set_open_state(
                    e,
                    crate::word_as(this),
                    crate::word_as(u32::from(state)),
                    crate::word_as(1u32)
                )
            );
        }
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_f5b0,
        crate::cell_refs::fields::tes_save_load_game_read_u32_at_48(
            e,
            crate::word_as(Ptr::<()>::new(save_load))
        )
    )
    .into_ret()
    .bool()
        && e.vcall(me, 0x22c, &args![0u32]).bool()
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_7330,
            crate::cell_refs::reference_lifecycle::tes_object_refr_restore_rag_doll_data(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_f5b0,
        crate::cell_refs::fields::tes_save_load_game_read_u32_at_48(
            e,
            crate::word_as(Ptr::<()>::new(save_load))
        )
    )
    .into_ret()
    .bool()
        && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this)) != 0
    {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        let kind = typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
        )
        .into_ret()
        .i32();
        if (kind == 0x15 || kind == 0xd || kind == 0x1c)
            && (typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, this))
                || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this))
                || (kind == 0x1c
                    && typed_call!(
                        crate::forms::FAMILY,
                        0x0047_7ba0,
                        crate::forms::fields::test_bit_23_at_8(e, crate::word_as(this))
                    )
                    .into_ret()
                    .bool()))
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_9ac0,
                crate::cell_refs::scene_effects::play_door_sound(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u32)
                )
            );
        }
    }
}

// Typed from 0055f5f0
/// The load step after the references exist (`flags`, `flags2` as in
/// `LoadGame`): the base step (`008d0600`), the disabled state from the
/// enable-state parent, the container changes' step (flag 0x20), the
/// virtual at +0xfc (whose result only feeds compiled-out code), and, for
/// an actor, the extra-data handler `00426020`.
pub fn fn_0055f5f0(e: &mut Engine, this: Ptr<TESObjectREFR>, flags: u32, flags2: u32) {
    let me = this.addr();
    typed_call!(
        crate::ai::FAMILY,
        0x008d_0600,
        crate::ai::process_lists::print_lists(
            e,
            crate::word_as(this),
            crate::word_as(flags),
            crate::word_as(flags2)
        )
    );
    let parent = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_a9f0,
        crate::cell_refs::refr_members::enable_state_parent(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if parent != 0 {
        follow_enable_parent(e, this, parent);
    }
    if (flags & 1 != 0 || parent != 0)
        && (typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, this))
            || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)))
    {
        e.vcall(me, 0x1cc, &args![0u32, 1u32]);
    }
    if flags & 0x20 != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d310,
            crate::cell_refs::script::has_container(e, crate::word_as(this))
        )
        .into_ret()
        .u32()
            != 0
    {
        let changes = typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x004d_4030,
            crate::forms::record_streams::inventorychanges_invoke_in_order(
                e,
                crate::word_as(changes)
            )
        );
    }
    // The result of the virtual at +0xfc only decides branches that test
    // `flags & 0` (compiled out).
    e.vcall(me, 0xfc, &args![]);
    if is_actor(e, me) {
        let list = extra_list(e, me);
        let base = e.get(this.at(TESObjectREFR::data), OBJ_REFR::pObjectReference);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_6020,
            crate::extra_data::save_game::init_loaded(
                e,
                crate::word_as(list),
                crate::word_as(flags),
                crate::word_as(flags2),
                crate::word_as(this),
                crate::word_as(base)
            )
        );
    }
}

// Typed from 0055f780
/// `TESObjectREFR::FinishInitLoadGame` (Xbox PDB): the base step
/// (`008d0600`), the container changes' step (flag 0x20), moves the
/// loaded 3D to the reference's location and orientation, updates its
/// Havok position and gives it a zero velocity, runs `SetUnderwater` for
/// actors, and ends with `0046a010(this, 0)`.
pub fn tes_object_refr_finish_init_load_game(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
    flags: u32,
    flags2: u32,
) {
    let me = this.addr();
    typed_call!(
        crate::ai::FAMILY,
        0x008d_0600,
        crate::ai::process_lists::print_lists(
            e,
            crate::word_as(this),
            crate::word_as(flags),
            crate::word_as(flags2)
        )
    );
    if flags & 0x20 != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d310,
            crate::cell_refs::script::has_container(e, crate::word_as(this))
        )
        .into_ret()
        .u32()
            != 0
    {
        let changes = typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x004d_1960,
            crate::forms::inventory_stacks::collect_scripted_stacks(e, crate::word_as(changes))
        );
    }
    let obj3d = loaded_3d(e, me);
    if obj3d != 0 {
        let location = location_of(e, me);
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(obj3d),
                crate::word_as(location)
            )
        );
        e.with_stack(0x24, |e, matrix| {
            let orientation = typed_call!(
                crate::refr_3d::FAMILY,
                0x0056_fa00,
                crate::refr_3d::collision::tes_object_refr_get_orientation(
                    e,
                    crate::word_as(this),
                    crate::word_as(matrix)
                )
            )
            .addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(obj3d),
                    crate::word_as(orientation)
                )
            );
        });
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_9f50,
            crate::havok::display_streams::bhk_world_update_position(
                e,
                crate::word_as(obj3d),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
        set_velocity_record(e, obj3d, 0.0, 0, 0);
    }
    // (the code also tests `flags & 0`, which is never set)
    if is_actor(e, me) {
        let list = extra_list(e, me);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0042_6720,
            crate::cell_refs::components::tes_form_invoke_mask(
                e,
                crate::word_as(Ptr::<()>::new(list)),
                crate::word_as(flags),
                crate::word_as(flags2),
                crate::word_as(this.cast::<()>())
            )
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0046_a010,
        crate::forms::methods::tesdatahandler_clear_offset(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
}

// Typed from 0055f970
/// Puts the animation of a freshly loaded reference back in its rest
/// state. If the last finished sequence of the reference is not named
/// "Unequip", or its controller manager has a sequence named "Unequip"
/// that is a generic-location one, or its 3D has a morpher controller, the
/// reference's location is set from its base object (virtual +0x178) and
/// the virtuals +0x1cc and +0x1c4 run. Then the two table entries 0 and 2
/// are looked up in the manager: the manager is deactivated and the found
/// sequences are restarted with the offset `-FLT_MAX`, their offset time
/// as the 3D's velocity record; with neither found the manager's
/// sequence 0 is restarted instead. It ends by deactivating the manager
/// again.
///
/// The compiler's exception-unwinding frame is not translated.
pub fn fn_0055f970(e: &mut Engine, this: Ptr<TESObjectREFR>) {
    let me = this.addr();
    let obj3d = loaded_3d(e, me);
    if obj3d != 0 {
        let mut reset = false;
        let list = extra_list(e, me);
        let last = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_28f0,
            crate::extra_data::followers::last_finished_sequence(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        if last != 0 {
            let unequip = e.global::<u32>(NAME_UNEQUIP);
            if e.call(SEQUENCE_NAME_COMPARE, &args![last, unequip]).u32() == 0 {
                reset = true;
            }
        }
        if !reset && controller_of(e, obj3d) != 0 {
            let controller = controller_of(e, obj3d);
            let manager = manager_of(e, controller);
            if manager != 0 {
                let sequence = find_sequence(e, manager, NAME_UNEQUIP);
                if sequence != 0
                    && typed_call!(
                        crate::ai::FAMILY,
                        0x0080_41a0,
                        crate::ai::actor_frame::generic_location(e, crate::word_as(sequence))
                    )
                    .into_ret()
                    .u32()
                        != 0
                {
                    reset = true;
                }
            }
        }
        if !reset
            && typed_call!(
                crate::forms::FAMILY,
                0x004b_5bf0,
                crate::forms::impact_records::has_morpher_controller(e, crate::word_as(obj3d))
            )
            .into_ret()
            .bool()
        {
            reset = true;
        }
        if reset {
            let base = e.get(this.at(TESObjectREFR::data), OBJ_REFR::pObjectReference);
            let location = e.vcall(base.addr(), 0x178, &args![this]).u32();
            e.vcall(me, 0x1cc, &args![location, 1u32]);
            e.vcall(me, 0x1c4, &args![]);
        }
    }
    let obj3d = loaded_3d(e, me);
    if obj3d != 0 && controller_of(e, obj3d) != 0 {
        let controller = controller_of(e, obj3d);
        let manager = manager_of(e, controller);
        if manager != 0 {
            let first = find_sequence(e, manager, NAME_SEQUENCE_A);
            let second = find_sequence(e, manager, NAME_SEQUENCE_B);
            typed_call!(
                crate::animation::FAMILY,
                0x0048_fef0,
                crate::animation::anim_object::deactivate_all(
                    e,
                    crate::word_as(manager),
                    crate::word_as(0.0f32)
                )
            );
            if first != 0 || second != 0 {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0047_aa40,
                    crate::game_update::cell_frame::manager_set_active(
                        e,
                        crate::word_as(manager),
                        crate::word_as(1u32)
                    )
                );
                for sequence in [first, second] {
                    if sequence != 0 {
                        if typed_call!(
                            crate::ai::FAMILY,
                            0x0080_41a0,
                            crate::ai::actor_frame::generic_location(e, crate::word_as(sequence))
                        )
                        .into_ret()
                        .u32()
                            == 0
                        {
                            typed_call!(
                                crate::forms::FAMILY,
                                0x0047_aab0,
                                crate::forms::components::bgsopencloseform_invoke_sequence_activate(
                                    e,
                                    crate::word_as(manager),
                                    crate::word_as(sequence),
                                    crate::word_as(0u32),
                                    crate::word_as(0u32),
                                    crate::word_as(1.0f32),
                                    crate::word_as(0.0f32),
                                    crate::word_as(0u32)
                                )
                            );
                        }
                        restart_offset(e, obj3d, sequence);
                    }
                }
            } else {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0047_aa40,
                    crate::game_update::cell_frame::manager_set_active(
                        e,
                        crate::word_as(manager),
                        crate::word_as(1u32)
                    )
                );
                let sequence = typed_call!(
                    crate::game_update::FAMILY,
                    0x0049_5d20,
                    crate::game_update::cell_frame::manager_sequence_at(
                        e,
                        crate::word_as(manager),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .u32();
                if sequence != 0 {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_aab0,
                        crate::forms::components::bgsopencloseform_invoke_sequence_activate(
                            e,
                            crate::word_as(manager),
                            crate::word_as(sequence),
                            crate::word_as(0u32),
                            crate::word_as(0u32),
                            crate::word_as(1.0f32),
                            crate::word_as(0.0f32),
                            crate::word_as(0u32)
                        )
                    );
                    restart_offset(e, obj3d, sequence);
                }
                typed_call!(
                    crate::animation::FAMILY,
                    0x0048_fef0,
                    crate::animation::anim_object::deactivate_all(
                        e,
                        crate::word_as(manager),
                        crate::word_as(0.0f32)
                    )
                );
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0047_aa40,
                    crate::game_update::cell_frame::manager_set_active(
                        e,
                        crate::word_as(manager),
                        crate::word_as(0u32)
                    )
                );
            }
        }
    }
    let controller = if obj3d != 0 {
        controller_of(e, obj3d)
    } else {
        0
    };
    let manager = manager_of(e, controller);
    if manager != 0 {
        typed_call!(
            crate::animation::FAMILY,
            0x0048_fef0,
            crate::animation::anim_object::deactivate_all(
                e,
                crate::word_as(manager),
                crate::word_as(0.0f32)
            )
        );
    }
}

/// The tail `fn_0055f970` runs for a restarted sequence: sets its offset
/// to `-FLT_MAX` and gives the 3D a velocity record made from the
/// sequence's offset time (`00759450`).
pub(crate) fn restart_offset(e: &mut Engine, obj3d: u32, sequence: u32) {
    let minimum: f32 = e.global(FLOAT_MAX);
    typed_call!(
        crate::ai::FAMILY,
        0x0098_adb0,
        crate::ai::fields::combatgroup_write_f32_at_48(
            e,
            crate::word_as(sequence),
            crate::word_as(-minimum)
        )
    );
    let time = float_of(e, SEQUENCE_OFFSET_TIME, sequence);
    set_velocity_record(e, obj3d, time, 1, 0);
}

// Typed from 0055ffa0
/// Loads what `fn_0055fe70` saved: a 16-bit count (0 when above 65000)
/// and, per entry, the name (an index into the table at `011977d8` in
/// saves of versions 0x15 and 0x16, a length-prefixed text otherwise) and
/// the sequence's own data. The entry's sequence is found in `manager` by
/// name (`00408b20`), restarted if it is a generic-location one, loaded
/// (`004efbc0(blend)`), and, when `object` passes `004b5c80`, the object is
/// given a run of velocity records stepping through the sequence's
/// duration; an entry without a sequence is skipped in the stream
/// (`004efaa0` bytes). `blend` of `-1.0` stands for `011c3c08`. After the
/// entries the object gets one more record with the blend time.
///
/// The stack-protector cookie of the compiled function is not translated.
pub fn fn_0055ffa0(e: &mut Engine, manager: Ptr, object: Ptr, blend: f32) {
    let manager = manager.addr();
    let object = object.addr();
    let save_load = global_ptr(e, GLOBAL_SAVE_LOAD);
    let mut blend = blend;
    let marker: f64 = e.global(MINUS_ONE_DOUBLE);
    if blend as f64 == marker {
        blend = e.global(DEFAULT_BLEND_TIME);
    }
    e.with_stack(0x140, |e, frame| {
        let count_slot = frame.addr();
        let index_slot = frame.addr() + 4;
        let length_slot = frame.addr() + 8;
        let record = frame.addr() + 0x10;
        let buffer = frame.addr() + 0x20;
        typed_call!(crate::forms::FAMILY, 0x0085_79e0, crate::forms::operations::tessaveloadgame_invoke_memcpy_2(e, crate::word_as(save_load), crate::word_as(count_slot), crate::word_as(2u32)));
        if u32::from(e.mem.u16(count_slot)) > 65000 {
            e.mem.set_u16(count_slot, 0);
        }
        let mut sequence_count = 0u32;
        if manager != 0 {
            sequence_count = typed_call!(crate::animation::FAMILY, 0x0049_5d00, crate::animation::controllers::sequence_count(e, crate::word_as(manager))).into_ret().u32();
            if e.mem.u16(count_slot) != 0 {
                typed_call!(crate::game_update::FAMILY, 0x0047_aa40, crate::game_update::cell_frame::manager_set_active(e, crate::word_as(manager), crate::word_as(1u32)));
            }
        }
        let mut any = false;
        let mut entry = 0i32;
        while entry < i32::from(e.mem.u16(count_slot)) {
            if typed_call!(crate::ai::FAMILY, 0x008d_f040, crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))).into_ret().u8() >= 0x15
                && typed_call!(crate::ai::FAMILY, 0x008d_f040, crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))).into_ret().u8() < 0x17
            {
                typed_call!(crate::forms::FAMILY, 0x0085_79e0, crate::forms::operations::tessaveloadgame_invoke_memcpy_2(e, crate::word_as(save_load), crate::word_as(index_slot), crate::word_as(4u32)));
                let index = e.mem.i32(index_slot);
                if index < 0xf5 {
                    let text = e
                        .mem
                        .u32(NAME_TABLE.wrapping_add((index as u32).wrapping_mul(0x24)));
                    typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(buffer), crate::word_as(0x104u32), crate::word_as(text)));
                } else {
                    typed_call!(crate::crt::FAMILY, 0x0040_3d30, crate::crt::mem::memset_wrapper(e, crate::word_as(buffer), crate::word_as(0u32), crate::word_as(0x104u32)));
                }
            }
            if typed_call!(crate::ai::FAMILY, 0x008d_f040, crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))).into_ret().u8() < 0x15
                || typed_call!(crate::ai::FAMILY, 0x008d_f040, crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))).into_ret().u8() >= 0x17
            {
                typed_call!(crate::forms::FAMILY, 0x0085_79e0, crate::forms::operations::tessaveloadgame_invoke_memcpy_2(e, crate::word_as(save_load), crate::word_as(length_slot), crate::word_as(1u32)));
                typed_call!(crate::crt::FAMILY, 0x0040_3d30, crate::crt::mem::memset_wrapper(e, crate::word_as(buffer), crate::word_as(0u32), crate::word_as(0x104u32)));
                let length = u32::from(e.mem.u8(length_slot));
                typed_call!(crate::forms::FAMILY, 0x0085_79e0, crate::forms::operations::tessaveloadgame_invoke_memcpy_2(e, crate::word_as(save_load), crate::word_as(buffer), crate::word_as(length)));
            }
            let mut found = false;
            if manager != 0 {
                let mut position = 0u32;
                while position < sequence_count {
                    let sequence = typed_call!(crate::game_update::FAMILY, 0x0049_5d20, crate::game_update::cell_frame::manager_sequence_at(e, crate::word_as(manager), crate::word_as(position))).into_ret().u32();
                    if sequence != 0 {
                        let name = sequence_name(e, sequence);
                        if typed_call!(crate::dispatch::FAMILY, 0x0040_8b20, crate::dispatch::forward::forward_strcmp(e, crate::word_as(name), crate::word_as(buffer))).into_ret().u32() == 0 {
                            if typed_call!(crate::ai::FAMILY, 0x0080_41a0, crate::ai::actor_frame::generic_location(e, crate::word_as(sequence))).into_ret().u32() == 0 {
                                typed_call!(crate::forms::FAMILY, 0x0047_aab0, crate::forms::components::bgsopencloseform_invoke_sequence_activate(e, crate::word_as(manager), crate::word_as(sequence), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(1.0f32), crate::word_as(0.0f32), crate::word_as(0u32)));
                            }
                            typed_call!(crate::animation::FAMILY, 0x004e_fbc0, crate::animation::anim_group_sequence::load(e, crate::word_as(sequence), crate::word_as(blend)));
                            if object != 0 && typed_call!(crate::forms::FAMILY, 0x004b_5c80, crate::forms::impact_records::find_class_on_object(e, crate::word_as(object))).into_ret().bool() {
                                let duration = float_of(e, SEQUENCE_DURATION, sequence);
                                let total = (duration as f64 + blend as f64) as f32;
                                let mut start = (blend as f64 - total as f64) as f32;
                                let zero: f64 = e.global(ZERO_DOUBLE);
                                if (start as f64) < zero {
                                    start = 0.0;
                                }
                                let divisor: f64 = e.global(STEP_DIVISOR);
                                let mut step = (total as f64 / divisor) as f32;
                                let smallest: f64 = e.global(MIN_STEP_DOUBLE);
                                if (step as f64) < smallest {
                                    step = e.global(MIN_STEP_FLOAT);
                                }
                                let mut time = start;
                                while (time as f64) < blend as f64 {
                                    typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(record), crate::word_as(time), crate::word_as(0u32), crate::word_as(0u32)));
                                    typed_call!(crate::nimain::FAMILY, 0x00a5_9c90, crate::nimain::misc::update_slot_a8_and_child(e, crate::word_as(object), crate::word_as(record)));
                                    time = (time as f64 + step as f64) as f32;
                                }
                            }
                            found = true;
                            any = true;
                            break;
                        }
                    }
                    position += 1;
                }
            }
            if !found {
                let size = typed_call!(crate::animation::FAMILY, 0x004e_faa0, crate::animation::anim_group_sequence::save_size(e)).into_ret().u16();
                typed_call!(crate::forms::FAMILY, 0x0085_7bd0, crate::forms::methods::tessaveloadgame_set_m_p_buffer(e, crate::word_as(save_load), crate::word_as(u32::from(size))));
            }
            entry += 1;
        }
        if any && object != 0 {
            typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(record), crate::word_as(blend), crate::word_as(1u32), crate::word_as(0u32)));
            typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(object), crate::word_as(record)));
        }
    });
}

// Typed from 00560350
/// The size of the Havok record `fn_005604b0` saves for the reference
/// (16-bit sum), and a fill of `out` (a [`HavokSaveData`], or a local one
/// when `out` is null): 0 when the reference has no loaded 3D. Otherwise
/// 3, plus per active body `0x18` (when any) and `0x1c` per body, with the
/// counts and flags `fn_00560870` collects while it walks the 3D's
/// collision nodes; the root's own body is not counted twice (flag 2).
/// `out`'s flags get 4 when there are active and inactive bodies, or 1 when
/// only active ones.
pub fn fn_00560350(e: &mut Engine, this: Ptr<TESObjectREFR>, out: Ptr<HavokSaveData>) -> u16 {
    let mut total: u16 = 0;
    let obj3d = loaded_3d(e, this.addr());
    if obj3d != 0 {
        total = total.wrapping_add(1);
        total = total.wrapping_add(2);
        e.with_stack(0x14 + 0x10, |e, scratch| {
            let local: Ptr<HavokSaveData> = scratch.cast();
            let walk: Ptr<CollisionWalkContext> = Ptr::new(scratch.addr() + 0x14);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_ebf0,
                crate::cell_refs::lifecycle::tesobjectrefr_construct(e, crate::word_as(local))
            );
            let record = if out.is_null() { local } else { out };
            e.set(record, HavokSaveData::pRef, this.cast());
            e.set(record, HavokSaveData::pObj3D, Ptr::new(obj3d));
            let root = typed_call!(
                crate::forms::FAMILY,
                0x004a_8b00,
                crate::forms::methods::query_pointer_getter(e, crate::word_as(obj3d))
            )
            .into_ret()
            .u32();
            e.set(record, HavokSaveData::pCollisionRoot, Ptr::new(root));
            e.set(walk, CollisionWalkContext::iMode, 0x12);
            e.set(walk, CollisionWalkContext::bRecurse, 1);
            e.set(walk, CollisionWalkContext::pUserData, record.cast());
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_8900,
                crate::havok::display_streams::visit_request_targets(
                    e,
                    crate::word_as(obj3d),
                    crate::word_as(walk),
                    crate::word_as(0x0056_0870u32)
                )
            );
            let active = e.get(record, HavokSaveData::sActiveBoneCount);
            let inactive = e.get(record, HavokSaveData::sInactiveBoneCount);
            let bones = active.wrapping_add(inactive);
            if active != 0 && inactive != 0 {
                let flags = e.get(record, HavokSaveData::cFlags);
                e.set(record, HavokSaveData::cFlags, flags | 4);
                total = total.wrapping_add(bones);
            } else if active != 0 {
                let flags = e.get(record, HavokSaveData::cFlags);
                e.set(record, HavokSaveData::cFlags, flags | 1);
            }
            if active != 0 {
                total = total.wrapping_add((u32::from(active) * 0x18) as u16);
            }
            let mut counted = bones;
            if e.get(record, HavokSaveData::cFlags) & 2 != 0 {
                counted = counted.wrapping_sub(1);
            }
            total = total.wrapping_add((u32::from(counted) * 0x1c) as u16);
        });
    }
    total
}

// Typed from 00560530
/// Loads the Havok record of the reference (`size` is the record's size in
/// the save game). Saves older than version 0x51 go to `00561860`. Without
/// a loaded 3D the record is skipped (with a message). Otherwise it reads
/// the flag byte and the saved body count, tells an actor whether it had
/// its weapon bone (flag 8), and compares the saved count with the
/// current one (`fn_00560350`): a different count skips the rest of the
/// record (`size - 3` bytes), logs why, and knocks an actor down
/// (disabling its ragdoll animation first); the same count walks the
/// collision nodes with `fn_00560e70`, which reads each body, freezes an
/// actor's rigid bodies when it is fixed, and gives the 3D a zero velocity
/// record.
pub fn fn_00560530(e: &mut Engine, this: Ptr<TESObjectREFR>, size: u16) {
    let me = this.addr();
    let save_load = global_ptr(e, GLOBAL_SAVE_LOAD);
    if typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
    )
    .into_ret()
    .u8()
        < 0x51
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_1860,
            crate::cell_refs::object_refr::fn_00561860(
                e,
                crate::word_as(this),
                crate::word_as(u32::from(size))
            )
        );
        return;
    }
    let obj3d = loaded_3d(e, me);
    if obj3d == 0 {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        let name = e.vcall(me, 0x130, &args![]).u32();
        e.call(MESSAGE, &args![HAVOK_NO_3D_FORMAT, name, form_id]);
        typed_call!(
            crate::forms::FAMILY,
            0x0085_7bd0,
            crate::forms::methods::tessaveloadgame_set_m_p_buffer(
                e,
                crate::word_as(save_load),
                crate::word_as(u32::from(size))
            )
        );
        return;
    }
    e.with_stack(0x80, |e, frame| {
        let saved: Ptr<HavokSaveData> = frame.cast();
        let current: Ptr<HavokSaveData> = Ptr::new(frame.addr() + 0x20);
        let count_slot = frame.addr() + 0x40;
        let vector = frame.addr() + 0x50;
        let walk: Ptr<CollisionWalkContext> = Ptr::new(frame.addr() + 0x60);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_ebf0,
            crate::cell_refs::lifecycle::tesobjectrefr_construct(e, crate::word_as(saved))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4d00,
            crate::forms::tesform::load_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(saved),
                crate::word_as(1u32)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4d00,
            crate::forms::tesform::load_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(count_slot),
                crate::word_as(2u32)
            )
        );
        let actor = if is_actor(e, me) { me } else { 0 };
        if actor != 0 {
            let had_weapon = e.get(saved, HavokSaveData::cFlags) & 8 != 0;
            typed_call!(
                crate::ai::FAMILY,
                0x008a_5f20,
                crate::ai::actor_alert::set_havok_weapon_mode(
                    e,
                    crate::word_as(actor),
                    crate::word_as(had_weapon)
                )
            );
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_ebf0,
            crate::cell_refs::lifecycle::tesobjectrefr_construct(e, crate::word_as(current))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_0350,
            crate::cell_refs::object_refr::fn_00560350(
                e,
                crate::word_as(this),
                crate::word_as(current)
            )
        )
        .into_ret()
        .u16();
        let current_count = e
            .get(current, HavokSaveData::sActiveBoneCount)
            .wrapping_add(e.get(current, HavokSaveData::sInactiveBoneCount));
        let saved_count = e.mem.u16(count_slot);
        if saved_count != current_count {
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
            let name = e.vcall(me, 0x130, &args![]).u32();
            e.call(
                MESSAGE,
                &args![
                    HAVOK_BONE_COUNT_FORMAT,
                    name,
                    form_id,
                    u32::from(saved_count),
                    u32::from(current_count)
                ],
            );
            let saved_weapon = e.get(saved, HavokSaveData::cFlags) & 8;
            let current_weapon = e.get(current, HavokSaveData::cFlags) & 8;
            if saved_weapon != current_weapon {
                let current_text = if current_weapon != 0 {
                    TRUE_TEXT
                } else {
                    FALSE_TEXT
                };
                let saved_text = if saved_weapon != 0 {
                    TRUE_TEXT
                } else {
                    FALSE_TEXT
                };
                e.call(
                    MESSAGE,
                    &args![HAVOK_WEAPON_BONE_FORMAT, saved_text, current_text],
                );
            }
            typed_call!(
                crate::forms::FAMILY,
                0x0085_7bd0,
                crate::forms::methods::tessaveloadgame_set_m_p_buffer(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(u32::from(size).wrapping_sub(3))
                )
            );
            if actor != 0 {
                let ragdoll = e.mem.u32(actor + 0xac);
                if ragdoll != 0 {
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00c7_c150,
                        crate::havok::ragdoll_motion::disable_ragdoll_anim(
                            e,
                            crate::word_as(ragdoll),
                            crate::word_as(1u32)
                        )
                    );
                }
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_b670,
                    crate::havok::blend_controller::bhk_blend_controller_do_knock_down(
                        e,
                        crate::word_as(obj3d),
                        crate::word_as(ZERO_VECTOR),
                        crate::word_as(1u32),
                        crate::word_as(0.0f32),
                        crate::word_as(0u32)
                    )
                );
            }
        } else {
            e.set(saved, HavokSaveData::pRef, this.cast());
            e.set(saved, HavokSaveData::pObj3D, Ptr::new(obj3d));
            let root = typed_call!(
                crate::forms::FAMILY,
                0x004a_8b00,
                crate::forms::methods::query_pointer_getter(e, crate::word_as(obj3d))
            )
            .into_ret()
            .u32();
            e.set(saved, HavokSaveData::pCollisionRoot, Ptr::new(root));
            e.set(walk, CollisionWalkContext::iMode, 0x12);
            e.set(walk, CollisionWalkContext::bRecurse, 1);
            e.set(walk, CollisionWalkContext::pUserData, saved.cast());
            if is_actor(e, me) {
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_a350,
                    crate::havok::display_streams::bhk_world_set_motion(
                        e,
                        crate::word_as(obj3d),
                        crate::word_as(1u32),
                        crate::word_as(1u32),
                        crate::word_as(0u32),
                        crate::word_as(1u32)
                    )
                );
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0043_d410,
                    crate::game_update::frame::update_data_new(
                        e,
                        crate::word_as(vector),
                        crate::word_as(0.0f32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_9c60,
                    crate::scene::walk::update(e, crate::word_as(obj3d), crate::word_as(vector))
                );
            }
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_8900,
                crate::havok::display_streams::visit_request_targets(
                    e,
                    crate::word_as(obj3d),
                    crate::word_as(walk),
                    crate::word_as(0x0056_0e70u32)
                )
            );
            if actor != 0 && e.vcall(actor, 0x234, &args![]).bool() {
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_f210,
                    crate::havok::ragdoll_motion::set_fixed(
                        e,
                        crate::word_as(obj3d),
                        crate::word_as(1u32),
                        crate::word_as(1u32)
                    )
                );
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_a350,
                    crate::havok::display_streams::bhk_world_set_motion(
                        e,
                        crate::word_as(obj3d),
                        crate::word_as(1u32),
                        crate::word_as(1u32),
                        crate::word_as(0u32),
                        crate::word_as(1u32)
                    )
                );
                let group = e.vcall(actor, 0x1e4, &args![]).u32();
                if group != 0 {
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0049_6080,
                        crate::animation::anim_object::clear_group(
                            e,
                            crate::word_as(group),
                            crate::word_as(0x14u32),
                            crate::word_as(0.0f32)
                        )
                    );
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0049_64d0,
                        crate::animation::helpers::reset_accum_root_translate(
                            e,
                            crate::word_as(group)
                        )
                    );
                }
            }
            if !is_actor(e, me) {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0043_d410,
                    crate::game_update::frame::update_data_new(
                        e,
                        crate::word_as(vector),
                        crate::word_as(0.0f32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_9c60,
                    crate::scene::walk::update(e, crate::word_as(obj3d), crate::word_as(vector))
                );
            }
        }
    });
}

/// The test the three Havok callbacks start with, after finding the
/// node's object: `true` means ignore this node. A node that is not the
/// collision root and whose object is named "Arrow" is ignored; so is one
/// whose object is of the type at `011f9140` while the reference is an
/// actor.
pub(crate) fn skip_collision_node(
    e: &mut Engine,
    node: u32,
    object: u32,
    state: Ptr<HavokSaveData>,
) -> bool {
    let root = e.get(state, HavokSaveData::pCollisionRoot).addr();
    if node != root && object != 0 && sequence_name(e, object) != 0 {
        let name = sequence_name(e, object);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0040_8b20,
            crate::dispatch::forward::forward_strcmp(
                e,
                crate::word_as(name),
                crate::word_as(ARROW)
            )
        )
        .into_ret()
        .u32()
            == 0
        {
            return true;
        }
    }
    let reference = e.get(state, HavokSaveData::pRef).addr();
    e.vcall(reference, 0x100, &args![]).bool()
        && typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(SKIPPED_NODE_TYPE),
                crate::word_as(object)
            )
        )
        .into_ret()
        .bool()
}

/// The rigid body of a collision node: its body reference (`006fa820`)
/// cast to a rigid body, 0 when either is missing.
pub(crate) fn node_rigid_body(e: &mut Engine, body_ref: u32) -> u32 {
    if body_ref == 0 {
        return 0;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(
            e,
            crate::word_as(RIGID_BODY_TYPE),
            crate::word_as(body_ref)
        )
    )
    .into_ret()
    .u32()
}

// Typed from 00560870
/// The callback `fn_00560350` hands to the collision walker (`00c68900`)
/// to count the bodies: for each collision node `node` (with the walk's
/// context, whose user data is the [`HavokSaveData`]) that is not skipped,
/// finds its rigid body and counts it as active or inactive. Sets flag 8
/// when the node is of the type at `0126817c`, and flag 2 when it is the
/// collision root.
pub fn fn_00560870(e: &mut Engine, node: Ptr, walk: Ptr<CollisionWalkContext>) {
    let state: Ptr<HavokSaveData> = e.get(walk, CollisionWalkContext::pUserData).cast();
    if typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(
            e,
            crate::word_as(WEAPON_NODE_TYPE),
            crate::word_as(node)
        )
    )
    .into_ret()
    .bool()
    {
        let flags = e.get(state, HavokSaveData::cFlags);
        e.set(state, HavokSaveData::cFlags, flags | 8);
    }
    let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, node));
    if skip_collision_node(e, node.addr(), object, state) {
        return;
    }
    let body_ref = typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_a820,
        crate::distant_terrain::runs::held_at_10(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    if body_ref == 0 {
        return;
    }
    let body = node_rigid_body(e, body_ref);
    if body == 0 {
        return;
    }
    if node == e.get(state, HavokSaveData::pCollisionRoot) {
        let flags = e.get(state, HavokSaveData::cFlags);
        e.set(state, HavokSaveData::cFlags, flags | 2);
    }
    if e.inline_helper()
        .call(0x0056_09b0, &args![Ptr::<()>::new(body)])
        .bool()
    {
        let active = e.get(state, HavokSaveData::sActiveBoneCount);
        e.set(
            state,
            HavokSaveData::sActiveBoneCount,
            active.wrapping_add(1),
        );
    } else {
        let inactive = e.get(state, HavokSaveData::sInactiveBoneCount);
        e.set(
            state,
            HavokSaveData::sInactiveBoneCount,
            inactive.wrapping_add(1),
        );
    }
}

// Typed from 00560a10
/// The callback `fn_005604b0` hands to the collision walker to save the
/// bodies: for each collision node that is not skipped and has a rigid
/// body it writes (except for the collision root) the body's position (12
/// bytes) and rotation (16), then, if flag 4 of the record is set, a byte
/// telling whether the body is active, and for an active body its two
/// velocity vectors (12 bytes each).
pub fn fn_00560a10(e: &mut Engine, node: Ptr, walk: Ptr<CollisionWalkContext>) {
    let save_load = global_ptr(e, GLOBAL_SAVE_LOAD);
    let state: Ptr<HavokSaveData> = e.get(walk, CollisionWalkContext::pUserData).cast();
    let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, node));
    if skip_collision_node(e, node.addr(), object, state) {
        return;
    }
    let body_ref = typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_a820,
        crate::distant_terrain::runs::held_at_10(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    if body_ref == 0 {
        return;
    }
    let body = node_rigid_body(e, body_ref);
    if body == 0 {
        return;
    }
    if node != e.get(state, HavokSaveData::pCollisionRoot) {
        e.with_stack(0x20, |e, scratch| {
            let position = scratch.addr();
            let rotation = scratch.addr() + 0x10;
            e.call(VECTOR_CONSTRUCT, &args![position]);
            e.call(VECTOR_CONSTRUCT, &args![rotation]);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_0bc0,
                crate::cell_refs::object_refr::bhk_rigid_body_get_position(
                    e,
                    crate::word_as(Ptr::<()>::new(body)),
                    crate::word_as(Ptr::<()>::new(position))
                )
            );
            e.inline_helper().call(
                0x0056_0c20,
                &args![Ptr::<()>::new(body), Ptr::<()>::new(rotation)],
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(position),
                    crate::word_as(0xcu32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(rotation),
                    crate::word_as(0x10u32)
                )
            );
        });
    }
    let active = e
        .inline_helper()
        .call(0x0056_09b0, &args![Ptr::<()>::new(body)])
        .bool();
    if e.get(state, HavokSaveData::cFlags) & 4 != 0 {
        e.with_stack(4, |e, byte| {
            e.mem.set_u8(byte.addr(), active as u8);
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(byte),
                    crate::word_as(1u32)
                )
            );
        });
    }
    if active {
        e.with_stack(0x20, |e, scratch| {
            let first = scratch.addr();
            let second = scratch.addr() + 0x10;
            e.call(VECTOR_CONSTRUCT, &args![first]);
            e.call(VECTOR_CONSTRUCT, &args![second]);
            e.inline_helper()
                .call(0x0056_0d50, &engine_core::args![body, first]);
            e.inline_helper()
                .call(0x0056_0de0, &engine_core::args![body, second]);
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(first),
                    crate::word_as(0xcu32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(second),
                    crate::word_as(0xcu32)
                )
            );
        });
    }
}

// Typed from 00560bc0
/// `bhkRigidBody::GetPosition` (Xbox PDB): the body's position (the
/// virtual at +0xd4 fills an `hkVector4`) converted to the `NiPoint3` at
/// `result`.
///
/// The stack-protector cookie of the compiled function is not translated.
pub fn bhk_rigid_body_get_position(e: &mut Engine, this: Ptr, result: Ptr) {
    e.with_stack(0x18, |e, vector| {
        e.call(VECTOR_CONSTRUCT, &args![vector]);
        let position = e.vcall(this.addr(), 0xd4, &args![vector]).u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(result),
                crate::word_as(position)
            )
        );
    });
}

// Typed from 00560e70
/// The callback `fn_00560530` hands to the collision walker to load the
/// bodies, the reverse of `fn_00560a10`: for each collision node that is
/// not skipped and has a rigid body, sets the body's position and rotation
/// from the stream (for the collision root, from the reference's own
/// location and orientation, clearing flag 2), then reads the active byte
/// (flag 4) and, for an active body, the two velocity vectors; an
/// inactive one gets zero velocities.
pub fn fn_00560e70(e: &mut Engine, node: Ptr, walk: Ptr<CollisionWalkContext>) {
    let save_load = global_ptr(e, GLOBAL_SAVE_LOAD);
    let state: Ptr<HavokSaveData> = e.get(walk, CollisionWalkContext::pUserData).cast();
    let body_ref = typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_a820,
        crate::distant_terrain::runs::held_at_10(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_9fa0,
        crate::cell_refs::operations::ragdolldata_invoke_argument(
            e,
            crate::word_as(node),
            crate::word_as(0u32)
        )
    );
    let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, node));
    if skip_collision_node(e, node.addr(), object, state) || body_ref == 0 {
        return;
    }
    let body = node_rigid_body(e, body_ref);
    if body == 0 {
        return;
    }
    let was_set = e.vcall(body, 0x94, &args![]).u32() != 0;
    if was_set {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_1580,
            crate::cell_refs::methods::tesobjectrefr_invoke_body_entity(
                e,
                crate::word_as(body),
                crate::word_as(0u32)
            )
        );
    }
    e.with_stack(0xa0, |e, frame| {
        if e.get(state, HavokSaveData::cFlags) & 2 != 0 {
            let flags = e.get(state, HavokSaveData::cFlags);
            e.set(state, HavokSaveData::cFlags, flags & 0xfd);
            let reference = e.get(state, HavokSaveData::pRef).addr();
            let location = e.vcall(reference, 0x1f4, &args![]).u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_10f0,
                crate::cell_refs::object_refr::fn_005610f0(
                    e,
                    crate::word_as(Ptr::<()>::new(body)),
                    crate::word_as(Ptr::<()>::new(location))
                )
            );
            let quaternion = frame.addr();
            let matrix = frame.addr() + 0x20;
            e.call(VECTOR_CONSTRUCT, &args![quaternion]);
            let orientation = typed_call!(
                crate::refr_3d::FAMILY,
                0x0056_fa00,
                crate::refr_3d::collision::tes_object_refr_get_orientation(
                    e,
                    crate::word_as(reference),
                    crate::word_as(matrix)
                )
            )
            .addr();
            typed_call!(
                crate::collision::FAMILY,
                0x00a6_df40,
                crate::collision::body::quaternion_from_rotation(
                    e,
                    crate::word_as(quaternion),
                    crate::word_as(orientation)
                )
            );
            e.inline_helper().call(
                0x0056_1150,
                &args![Ptr::<()>::new(body), Ptr::<()>::new(quaternion)],
            );
        } else {
            let position = frame.addr() + 0x50;
            let rotation = frame.addr() + 0x60;
            e.call(VECTOR_CONSTRUCT, &args![position]);
            e.call(VECTOR_CONSTRUCT, &args![rotation]);
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(position),
                    crate::word_as(0xcu32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(rotation),
                    crate::word_as(0x10u32)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_10f0,
                crate::cell_refs::object_refr::fn_005610f0(
                    e,
                    crate::word_as(Ptr::<()>::new(body)),
                    crate::word_as(Ptr::<()>::new(position))
                )
            );
            e.inline_helper().call(
                0x0056_1150,
                &args![Ptr::<()>::new(body), Ptr::<()>::new(rotation)],
            );
        }
        let mut active = 0u8;
        if e.get(state, HavokSaveData::cFlags) & 4 != 0 {
            let byte = frame.addr() + 0x48;
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(byte),
                    crate::word_as(1u32)
                )
            );
            active = e.mem.u8(byte);
        } else if e.get(state, HavokSaveData::cFlags) & 1 != 0 {
            active = 1;
        }
        if active != 0 {
            let first = frame.addr() + 0x70;
            let second = frame.addr() + 0x80;
            e.call(VECTOR_CONSTRUCT, &args![first]);
            e.call(VECTOR_CONSTRUCT, &args![second]);
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(first),
                    crate::word_as(0xcu32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(second),
                    crate::word_as(0xcu32)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_15d0,
                crate::cell_refs::object_refr::fn_005615d0(
                    e,
                    crate::word_as(body),
                    crate::word_as(first)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_1630,
                crate::cell_refs::object_refr::fn_00561630(
                    e,
                    crate::word_as(body),
                    crate::word_as(second)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_1580,
                crate::cell_refs::methods::tesobjectrefr_invoke_body_entity(
                    e,
                    crate::word_as(body),
                    crate::word_as(1u32)
                )
            );
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_15d0,
                crate::cell_refs::object_refr::fn_005615d0(
                    e,
                    crate::word_as(body),
                    crate::word_as(ZERO_VECTOR)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_1630,
                crate::cell_refs::object_refr::fn_00561630(
                    e,
                    crate::word_as(body),
                    crate::word_as(ZERO_VECTOR)
                )
            );
            if was_set {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_1580,
                    crate::cell_refs::methods::tesobjectrefr_invoke_body_entity(
                        e,
                        crate::word_as(body),
                        crate::word_as(0u32)
                    )
                );
            }
        }
    });
}

// Typed from 005610f0
/// Sets the body's position (virtual +0xdc) from the `NiPoint3` at
/// `vector`, converted to an `hkVector4` (`004a3e00`).
///
/// The stack-protector cookie of the compiled function is not translated.
pub fn fn_005610f0(e: &mut Engine, this: Ptr, vector: Ptr) {
    e.with_stack(0x18, |e, scratch| {
        e.call(VECTOR_CONSTRUCT, &args![scratch]);
        let converted = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(scratch), crate::word_as(vector))
        )
        .addr();
        e.vcall(this.addr(), 0xdc, &args![converted]);
    });
}

// Typed from 005612a0
/// The factor that normalizes the four-lane vector at `this`: with `s` the
/// squared length (the first lane of `00561440(this, out, this)`, whose
/// four lanes all hold the dot product), `r = rsqrt(s)` (the `RSQRTSS`
/// estimate; 0 when `s` is 0) and `r * 0.5 * (3 - s * r * r)`, one Newton
/// step. Written to the first lane of `out` (the others are zero) through
/// `004a3c90`; returns `out`. All in single precision (SSE).
///
/// `RSQRTSS` is an estimate that differs between CPUs: the translation
/// uses the host's instruction on x86_64 (exact elsewhere).
///
/// The stack-protector cookie of the compiled function is not translated.
pub fn fn_005612a0(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let half: f32 = e.global(HALF);
    let three: f32 = e.global(THREE);
    let zero: f32 = e.global(ZERO_FLOAT);
    e.with_stack(0x20, |e, scratch| {
        let dot = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_1440,
            crate::cell_refs::object_refr::fn_00561440(
                e,
                crate::word_as(this),
                crate::word_as(scratch),
                crate::word_as(this)
            )
        )
        .addr();
        let dot = e.call(VECTOR_CONSTRUCT, &args![dot]).u32();
        let squared = e.mem.f32(dot);
        let estimate = rsqrt_estimate(squared);
        let times = squared * estimate;
        let times = estimate * times;
        let correction = three - times;
        let scaled = half * estimate;
        let newton = scaled * correction;
        let result = scratch.addr() + 0x10;
        e.mem
            .set_f32(result, if squared == zero { 0.0 } else { newton });
        for lane in 1..4 {
            e.mem.set_u32(result + 4 * lane, 0);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3c90,
            crate::dispatch::math::copy_16(e, crate::word_as(out), crate::word_as(result))
        );
    });
    out
}
/// `NiPoint3` to `hkVector4` for the angular velocity
/// (`00553fc0(dest, source)`, cdecl): copies three floats and zeroes the
/// fourth lane.
pub(crate) const NI_POINT_TO_VECTOR_ZERO_W: u32 = 0x0055_3fc0;
/// The four component getters `fn_00561500` calls on the `NiQuaternion`
/// (each returns a `float` in `ST0`: the values at +4, +8, +0xc and +0, in
/// the order the `hkQuaternion` takes them).
pub(crate) const QUATERNION_COMPONENTS: [u32; 4] =
    [0x006b_9130, 0x0048_8d50, 0x0084_d030, 0x006a_7f50];
/// `bhkCharacterController::SetPosition_ov2` (`00c6e390`, takes an
/// `hkVector4`) and `MobileObject::GetCharController` (`009306d0`).
pub(crate) const CONTROLLER_SET_POSITION: u32 = 0x00c6_e390;
pub(crate) const GET_WORLD_SPACE: u32 = 0x0057_5d70;
pub(crate) const CELL_TEST: u32 = 0x0042_5fd0;
/// The `TES` singleton and `TES::IsCellLoaded(TES; cell, flag)`
/// (`004511e0`).
pub(crate) const GLOBAL_TES: u32 = 0x011d_ea10;
pub(crate) const TES_IS_CELL_LOADED: u32 = 0x0045_11e0;
/// `GetLocationCellOrWorld(form, &cell, &world)` (`00846190`, cdecl),
/// `TESWorldSpace::GetCellFromWorldCoord(world; position)` (`00587550`),
/// `TESObjectREFR::SetLocationOnReference(this; position)` (`00575830`), the
/// rotation setter (`00575700`, three `float`s by value) and
/// `TESObjectREFR::MoveRefToNewSpace(this, cell, world)` (`00573800`, cdecl).
pub(crate) const GET_LOCATION_CELL_OR_WORLD: u32 = 0x0084_6190;
pub(crate) const WORLD_CELL_FROM_COORD: u32 = 0x0058_7550;
pub(crate) const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
pub(crate) const SET_ROTATION: u32 = 0x0057_5700;
pub(crate) const MOVE_REF_TO_NEW_SPACE: u32 = 0x0057_3800;
/// The `BGSSaveLoadGame` singleton (`iGlobalFlags` at +0x244, Xbox PDB) and
/// `BGSSaveLoadGame::GetChange(this; reference, change flags)`
/// (`0084a6d0`), with the change flags built by `008c71b0(cell; value)`.
pub(crate) const GLOBAL_SAVE_LOAD_GAME: u32 = 0x011d_df38;
pub(crate) const CHANGE_FLAGS_CONSTRUCT: u32 = 0x008c_71b0;
/// `BGSLoadFormBuffer::Header.iChangeFlags` (`00428110(buffer; out)`
/// copies the `BGSChangeFlags` at +0x17) and `iOldChangeFlags`
/// (`0042ce30(buffer; out)` copies the one at +0x2c); both return `out`.
/// `004280f0(flags; mask)` tells whether any bit of `mask` is set.
pub(crate) const BUFFER_CHANGE_FLAGS: u32 = 0x0042_8110;
pub(crate) const BUFFER_OLD_CHANGE_FLAGS: u32 = 0x0042_ce30;
pub(crate) const CHANGE_FLAGS_TEST: u32 = 0x0042_80f0;
/// The steps `SaveGame` and `LoadGame` of this unit start with:
/// `TESForm::SaveGame(buffer)` (`00484d60`), `TESForm::LoadGame(buffer)`
/// (`00484da0`) and the empty step `004534f0(this; buffer)`.
pub(crate) const FORM_SAVE_GAME_BUFFER: u32 = 0x0048_4d60;
pub(crate) const FORM_LOAD_GAME_BUFFER: u32 = 0x0048_4da0;
pub(crate) const EMPTY_BUFFER_STEP: u32 = 0x0045_34f0;
/// Buffer functions: `BGSSaveGameBuffer::SaveData(buffer; source, size, 0)`
/// (`00865e50`), `BGSLoadGameBuffer::LoadData(buffer; dest, size)`
/// (`00864980`), `BGSSaveGameBuffer::SaveString(buffer; text, 0)`
/// (`00865e70`), `BGSLoadGameBuffer::LoadString(buffer; dest)` (`008649a0`),
/// `StartVariableSizedValue` (`00865f20`), `SaveVariableSizedValue(buffer;
/// value)` (`00865f60`), `SaveVariableSizedValue_ov2(buffer; size, token)`
/// (`00865ff0`), `LoadVariableSizedValue` (`00864a60`) and
/// `BGSLoadGameSubBuffer::SaveGame(sub buffer; buffer)` (`00865510`).
pub(crate) const BUFFER_SAVE_DATA: u32 = 0x0086_5e50;
pub(crate) const BUFFER_LOAD_DATA: u32 = 0x0086_4980;
pub(crate) const BUFFER_START_VARIABLE: u32 = 0x0086_5f20;
pub(crate) const BUFFER_SAVE_VARIABLE_OV2: u32 = 0x0086_5ff0;
pub(crate) const BUFFER_LOAD_VARIABLE: u32 = 0x0086_4a60;
pub(crate) const SUB_BUFFER_SAVE_GAME: u32 = 0x0086_5510;
/// `SaveGameWarning(format, ...)` (`00845cc0`, cdecl): the buffer-based
/// loaders report with it where the older ones use [`MESSAGE`].
pub(crate) const SAVE_GAME_WARNING: u32 = 0x0084_5cc0;
/// `BGSSaveLoadGame::QueueSubBuffer(this; 0, buffer, 0)` (`0084a810`).
pub(crate) const QUEUE_SUB_BUFFER: u32 = 0x0084_a810;
/// `ExtraDataList` handlers: `SaveGame_ov2(list; buffer)` (`00426a30`),
/// `LoadGame_ov2(list; buffer)` (`00428150`), `0042ceb0(list; buffer, base)`,
/// `FinishLoadGame(list; buffer)` (`0042d9e0`), `0042dae0(list; buffer)`,
/// `0042dd90(list; buffer)`, `0041aeb0(list)`, `GetSavedAnimation(list)`
/// (`00422a10`) and `00422850(list; name)`, which stores the name of the last
/// finished sequence.
pub(crate) const EXTRA_SAVE_GAME_OV2: u32 = 0x0042_6a30;
pub(crate) const EXTRA_LOAD_GAME_OV2: u32 = 0x0042_8150;
pub(crate) const EXTRA_LOAD_GAME_WITH_BASE: u32 = 0x0042_ceb0;
pub(crate) const EXTRA_FINISH_LOAD_GAME: u32 = 0x0042_d9e0;
pub(crate) const EXTRA_LOAD_STEP: u32 = 0x0042_dae0;
pub(crate) const EXTRA_LOAD_LAST_STEP: u32 = 0x0042_dd90;
pub(crate) const EXTRA_STEP_BEFORE_CHANGES: u32 = 0x0041_aeb0;
pub(crate) const EXTRA_GET_SAVED_ANIMATION: u32 = 0x0042_2a10;
/// `InventoryChanges` handlers taking the buffer (`this` is the result of
/// [`GET_INVENTORY_CHANGES`]): `SaveGame` (`004d4090`), `LoadGame`
/// (`004d4160`) and `004d42f0`.
pub(crate) const INVENTORY_CHANGES_SAVE_GAME: u32 = 0x004d_4090;
pub(crate) const INVENTORY_CHANGES_LOAD_GAME: u32 = 0x004d_4160;
pub(crate) const INVENTORY_CHANGES_FINISH: u32 = 0x004d_42f0;
/// `00452370(this)`, the test the load handlers apply to a reference before
/// the destruction stage.
pub(crate) const REFR_HEALTH_GATE: u32 = 0x0045_2370;
/// `ExtraDataList::GetObjectHealth` (`0041b6b0`, `float` in `ST0`),
/// `BGSDestructibleObjectForm::GetDestructionForm(base)` (`00475400`,
/// cdecl), `UpdateCurrentDamageStage(form; reference, flag)` (`00476f50`)
/// and `TESObjectREFR::UpdateAddonNodeSounds(this, flag)` (`0057a3c0`).
pub(crate) const EXTRA_GET_OBJECT_HEALTH: u32 = 0x0041_b6b0;
pub(crate) const GET_DESTRUCTION_FORM: u32 = 0x0047_5400;
pub(crate) const UPDATE_DAMAGE_STAGE: u32 = 0x0047_6f50;
pub(crate) const UPDATE_ADDON_NODE_SOUNDS: u32 = 0x0057_a3c0;
/// `TESHavokUtilities::Should3DRagDoll(reference, 3D)` (`0062c3c0`, cdecl).
pub(crate) const SHOULD_3D_RAGDOLL: u32 = 0x0062_c3c0;
/// `TESObjectCELL::AddActivatingRef(cell; reference)` (`005455c0`),
/// `00545670(cell; reference)` and `TESObjectCELL::AttachReference3D(cell;
/// reference, flag)` (`00548880`).
pub(crate) const CELL_ADD_ACTIVATING_REF: u32 = 0x0054_55c0;
pub(crate) const CELL_REFERENCE_STEP: u32 = 0x0054_5670;
pub(crate) const CELL_ATTACH_REFERENCE_3D: u32 = 0x0054_8880;
/// `TESObjectREFR::ClearAction(this, 4)` (`00572db0`), `00572d50(this, 4)`,
/// `BGSOpenCloseForm::SnapHavokTo3D(reference)` (`0047b360`, cdecl) and the
/// navmesh obstacle manager (`006c0720` returns it; `OnDoorClose`
/// `006c0f10` and `006c0dc0` take the reference).
pub(crate) const REFR_CLEAR_ACTION: u32 = 0x0057_2db0;
pub(crate) const REFR_SET_ACTION: u32 = 0x0057_2d50;
pub(crate) const SNAP_HAVOK_TO_3D: u32 = 0x0047_b360;
pub(crate) const GET_OBSTACLE_MANAGER: u32 = 0x006c_0720;
pub(crate) const OBSTACLE_ON_DOOR_CLOSE: u32 = 0x006c_0f10;
pub(crate) const OBSTACLE_ON_DOOR_OPEN: u32 = 0x006c_0dc0;
/// `0042ce10(BGSSaveLoadGame)`, `00437b90(reference)`, `00450ff0(cell)`,
/// `TES::GetCellPriority(TES; cell, 0)` (`00458be0`) and
/// `ModelLoader::QueueReference(loader; reference, priority, 1)`
/// (`00444850`, loader at `011c3b3c`).
pub(crate) const SAVE_LOAD_GAME_TEST: u32 = 0x0042_ce10;
pub(crate) const REFR_3D_TEST: u32 = 0x0043_7b90;
pub(crate) const CELL_PRIORITY_TEST: u32 = 0x0045_0ff0;
pub(crate) const TES_GET_CELL_PRIORITY: u32 = 0x0045_8be0;
pub(crate) const GLOBAL_MODEL_LOADER: u32 = 0x011c_3b3c;
pub(crate) const MODEL_LOADER_QUEUE_REFERENCE: u32 = 0x0044_4850;
/// `00549580(base)`, `TESWorldSpace::GetTerrainManager(world)` (`00586170`)
/// and `BGSTerrainManager::HideTree(manager; reference, 1)` (`006fcfa0`).
pub(crate) const BASE_FORM_TEST: u32 = 0x0054_9580;
pub(crate) const WORLD_GET_TERRAIN_MANAGER: u32 = 0x0058_6170;
pub(crate) const TERRAIN_HIDE_TREE: u32 = 0x006f_cfa0;
/// `00517630(body)` is compared with 4 (the Xbox name of the counter it
/// feeds, `iKeyFramedBoneCount`, suggests the keyframed motion type);
/// `004d9fa0(node, 0)` is the step all three loading callbacks take first;
/// `00437bd0(reference)` is the first of four tests `LoadHavokData` makes
/// of an actor.
pub(crate) const BODY_MOTION_KIND: u32 = 0x0051_7630;
pub(crate) const RAGDOLL_NODE_STEP: u32 = 0x004d_9fa0;
pub(crate) const REFR_STATE_TEST: u32 = 0x0043_7bd0;
/// A `bhkRigidBody` virtual (`+0xe4`) that `fn_00563380` calls with 4 when
/// bit 2 of a body's saved kind byte is set.
pub(crate) const BODY_SLOT_SET_KIND: u32 = 0xe4;
/// `0047ab40(reference, sequence)` (cdecl), the shadow-scene getter
/// `00450b80(0)` and `ShadowSceneNode::AddObject(scene; object)`
/// (`00b5eeb0`).
pub(crate) const GENERIC_SEQUENCE_STEP: u32 = 0x0047_ab40;
pub(crate) const SCENE_GETTER: u32 = 0x0045_0b80;
pub(crate) const SCENE_ADD_OBJECT: u32 = 0x00b5_eeb0;
/// The address of `LOADED_REF_DATA::m_spData3D` inside the loaded data, which
/// `00559450` dereferences.
pub(crate) const LOADED_DATA_3D_OFFSET: u32 = 0x14;

/// Runs the default constructor the compiler calls on each stack
/// `NiPoint3` or `hkVector4` in `vectors`.
pub(crate) fn construct_vectors(e: &mut Engine, vectors: &[u32]) {
    for vector in vectors {
        e.call(VECTOR_CONSTRUCT, &args![*vector]);
    }
}

/// Whether the change flags `reader` copies out of `buffer`
/// ([`BUFFER_CHANGE_FLAGS`] or [`BUFFER_OLD_CHANGE_FLAGS`]) have any bit of
/// `mask`: the game copies them into a 4-byte local (`reader` returns it) and
/// asks `004280f0(flags; mask)`.
pub(crate) fn buffer_changed(e: &mut Engine, reader: u32, buffer: u32, mask: u32) -> bool {
    e.with_stack(4, |e, local| {
        let flags = e.call(reader, &args![buffer, local]).u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(e, crate::word_as(flags), crate::word_as(mask))
        )
        .into_ret()
        .bool()
    })
}

/// The change-flag mask for the extra data of a reference: `0xa4021c40`,
/// plus `0x3fc00` added (not or-ed) for an actor, which gives `0xa4061840`.
pub(crate) fn extra_change_mask(actor: bool) -> u32 {
    let extra = if actor { 0x3_fc00 } else { 0 };
    0xa402_1c40u32.wrapping_add(extra)
}

/// The save version byte of the save-load stream (`008df040`).
pub(crate) fn save_version(e: &mut Engine, save_load: u32) -> u8 {
    typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
    )
    .into_ret()
    .u8()
}

/// The part of the destruction-stage step the load handlers share: the
/// reference has loaded data (`00452370` holds) whose pointer at +0x14 is
/// set.
pub(crate) fn has_loaded_3d_data(e: &mut Engine, this: Ptr<TESObjectREFR>) -> bool {
    if !typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_2370,
        crate::cell_refs::fields::tes_test_bit_24_at_8(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        return false;
    }
    let loaded = e.get(this, TESObjectREFR::pLoadedData);
    !loaded.is_null()
        && typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, loaded.addr() + LOADED_DATA_3D_OFFSET)
        ) != 0
}

/// Updates the damage stage from the base form's destruction form
/// (`UpdateCurrentDamageStage(reference, flag)`); when it changed, the
/// addon node sounds are updated.
pub(crate) fn update_damage_stage(e: &mut Engine, this: Ptr<TESObjectREFR>, flag: u32) {
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    let destruction = typed_call!(
        crate::forms::FAMILY,
        0x0047_5400,
        crate::forms::impact_records::bgs_destructible_object_form_get_destruction_form(
            e,
            crate::word_as(base)
        )
    )
    .addr();
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_6f50,
        crate::forms::inventory_updates::bgs_destructible_object_form_update_current_damage_stage(
            e,
            crate::word_as(destruction),
            crate::word_as(this),
            crate::word_as(flag)
        )
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_a3c0,
            crate::cell_refs::operations::tes_object_refr_update_addon_node_sounds(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
    }
}

// Typed from 00561440
/// The dot product of the two four-lane vectors `this` and `other`
/// (`MULPS`, then two shuffle-and-add steps), written to all four lanes of
/// the vector at `out` through `004a3c90` (the 16-byte copy); returns `out`.
/// The sums are added in the order `(p3 + p1) + (p2 + p0)` the shuffles give.
///
/// The stack-protector cookie of the compiled function is not translated.
pub fn fn_00561440(e: &mut Engine, this: Ptr, out: Ptr, other: Ptr) -> Ptr {
    let mut products = [0f32; 4];
    for (lane, product) in products.iter_mut().enumerate() {
        let at = 4 * lane as u32;
        *product = e.mem.f32(this.addr() + at) * e.mem.f32(other.addr() + at);
    }
    let low = products[2] + products[0];
    let high = products[3] + products[1];
    let sum = high + low;
    e.with_stack(0x10, |e, result| {
        for lane in 0..4 {
            e.mem.set_f32(result.addr() + 4 * lane, sum);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3c90,
            crate::dispatch::math::copy_16(e, crate::word_as(out), crate::word_as(result))
        );
    });
    out
}

// Typed from 00561500
/// Converts the `NiQuaternion` at `source` into the `hkQuaternion` at
/// `dest` (cdecl): the component getters of [`QUATERNION_COMPONENTS`]
/// (`ST0`, rounded to `float`) are stored into elements 0 to 3 of `dest`;
/// returns `dest`.
pub fn fn_00561500(e: &mut Engine, dest: Ptr, source: Ptr) -> Ptr {
    for (index, getter) in QUATERNION_COMPONENTS.iter().enumerate() {
        let value = e.call(*getter, &args![source]).f32();
        let at = typed_call!(
            crate::dispatch::FAMILY,
            0x0056_0d30,
            crate::dispatch::math::lane(e, crate::word_as(dest), crate::word_as(index as u32))
        )
        .into_ret()
        .ptr::<()>();
        e.mem.set_f32(at.addr(), value);
    }
    dest
}

// Typed from 005615d0
/// Sets the body's linear velocity from the `NiPoint3` at `vector`:
/// converted to an `hkVector4` (`004a3e00`) and handed to `fn_00561690`.
///
/// The stack-protector cookie of the compiled function is not translated.
pub fn fn_005615d0(e: &mut Engine, this: Ptr, vector: Ptr) {
    e.with_stack(0x10, |e, converted| {
        e.call(VECTOR_CONSTRUCT, &args![converted]);
        let result = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(
                e,
                crate::word_as(converted),
                crate::word_as(vector)
            )
        )
        .addr();
        typed_call!(
            crate::havok::FAMILY,
            0x0056_1690,
            crate::havok::keyframe::object_set_linear_velocity(
                e,
                crate::word_as(this),
                crate::word_as(result)
            )
        );
    });
}

// Typed from 00561630
/// Sets the body's angular velocity from the `NiPoint3` at `vector`:
/// converted to an `hkVector4` with a zero fourth lane (`00553fc0`) and
/// handed to `fn_005617c0`.
///
/// The stack-protector cookie of the compiled function is not translated.
pub fn fn_00561630(e: &mut Engine, this: Ptr, vector: Ptr) {
    e.with_stack(0x10, |e, converted| {
        e.call(VECTOR_CONSTRUCT, &args![converted]);
        let result = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_3fc0,
            crate::cell_refs::reference_lifecycle::tesobjectcell_initialize(
                e,
                crate::word_as(converted),
                crate::word_as(vector)
            )
        )
        .addr();
        typed_call!(
            crate::havok::FAMILY,
            0x0056_17c0,
            crate::havok::keyframe::object_set_angular_velocity(
                e,
                crate::word_as(this),
                crate::word_as(result)
            )
        );
    });
}

// Typed from 00561860
/// Loads the Havok record of a reference from a save older than version
/// 0x51 (`fn_00560530` sends them here); `size` is the record's size.
///
/// Without a loaded 3D the record is skipped, with a message. Otherwise it
/// reads the flags: saves before version 0x16 and 0x16 to 0x2a read a single
/// byte that sets bit 0 when it is non-zero (before 0x16 it is read before
/// the 3D is looked up), 0x2b and later read the flags byte itself. From
/// version 0x18 it reads the saved bone count and compares it with the
/// current one (`fn_00560350`): a different count skips the rest of the
/// record (`size - 2`), logs why and knocks an actor down. The same count
/// walks the collision nodes with `fn_00561b40`, freezes an actor's rigid
/// bodies when it is fixed (virtual +0x234) and gives the 3D a zero
/// velocity record.
pub fn fn_00561860(e: &mut Engine, this: Ptr<TESObjectREFR>, size: u16) {
    let me = this.addr();
    let save_load = global_ptr(e, GLOBAL_SAVE_LOAD);
    e.with_stack(0x80, |e, frame| {
        let flags_slot = frame.addr();
        let legacy_slot = frame.addr() + 1;
        let saved_count_slot = frame.addr() + 2;
        let record: Ptr<HavokSaveData> = Ptr::new(frame.addr() + 0x10);
        let walk: Ptr<OldHavokLoadWalk> = Ptr::new(frame.addr() + 0x30);
        let vector = frame.addr() + 0x50;
        if save_version(e, save_load) < 0x16 {
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(legacy_slot),
                    crate::word_as(1u32)
                )
            );
            if e.mem.u8(legacy_slot) != 0 {
                let flags = e.mem.u8(flags_slot);
                e.mem.set_u8(flags_slot, flags | 1);
            }
        }
        let obj3d = loaded_3d(e, me);
        if obj3d == 0 {
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
            let name = e.vcall(me, 0x130, &args![]).u32();
            e.call(MESSAGE, &args![HAVOK_NO_3D_FORMAT, name, form_id]);
            typed_call!(
                crate::forms::FAMILY,
                0x0085_7bd0,
                crate::forms::methods::tessaveloadgame_set_m_p_buffer(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(u32::from(size))
                )
            );
            return;
        }
        let actor = if is_actor(e, me) { me } else { 0 };
        if save_version(e, save_load) >= 0x2b {
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(flags_slot),
                    crate::word_as(1u32)
                )
            );
        }
        if save_version(e, save_load) >= 0x16 && save_version(e, save_load) < 0x2b {
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(legacy_slot),
                    crate::word_as(1u32)
                )
            );
            if e.mem.u8(legacy_slot) != 0 {
                let flags = e.mem.u8(flags_slot);
                e.mem.set_u8(flags_slot, flags | 1);
            }
        }
        if save_version(e, save_load) >= 0x18 {
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(saved_count_slot),
                    crate::word_as(1u32)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_ebf0,
                crate::cell_refs::lifecycle::tesobjectrefr_construct(e, crate::word_as(record))
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_0350,
                crate::cell_refs::object_refr::fn_00560350(
                    e,
                    crate::word_as(this),
                    crate::word_as(record)
                )
            )
            .into_ret()
            .u16();
            let active = e.get(record, HavokSaveData::sActiveBoneCount);
            let inactive = e.get(record, HavokSaveData::sInactiveBoneCount);
            let current = (u32::from(active) + u32::from(inactive)) as u8;
            let saved = e.mem.u8(saved_count_slot);
            if current != saved {
                let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                let name = e.vcall(me, 0x130, &args![]).u32();
                e.call(
                    MESSAGE,
                    &args![
                        HAVOK_BONE_COUNT_FORMAT,
                        name,
                        form_id,
                        u32::from(saved),
                        u32::from(current)
                    ],
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x0085_7bd0,
                    crate::forms::methods::tessaveloadgame_set_m_p_buffer(
                        e,
                        crate::word_as(save_load),
                        crate::word_as(u32::from(size).wrapping_sub(2))
                    )
                );
                if actor != 0 {
                    let ragdoll = e.mem.u32(actor + 0xac);
                    if ragdoll != 0 {
                        typed_call!(
                            crate::havok::FAMILY,
                            0x00c7_c150,
                            crate::havok::ragdoll_motion::disable_ragdoll_anim(
                                e,
                                crate::word_as(ragdoll),
                                crate::word_as(1u32)
                            )
                        );
                    }
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00c9_b670,
                        crate::havok::blend_controller::bhk_blend_controller_do_knock_down(
                            e,
                            crate::word_as(obj3d),
                            crate::word_as(ZERO_VECTOR),
                            crate::word_as(1u32),
                            crate::word_as(0.0f32),
                            crate::word_as(0u32)
                        )
                    );
                }
                return;
            }
        }
        e.set(walk, OldHavokLoadWalk::iMode, 0x12);
        e.set(walk, OldHavokLoadWalk::bRecurse, 1);
        let root = typed_call!(
            crate::forms::FAMILY,
            0x004a_8b00,
            crate::forms::methods::query_pointer_getter(e, crate::word_as(obj3d))
        )
        .into_ret()
        .u32();
        e.set(walk, OldHavokLoadWalk::pCollisionRoot, Ptr::new(root));
        e.set(walk, OldHavokLoadWalk::pRef, this.cast());
        let flags = u32::from(e.mem.u8(flags_slot));
        e.set(walk, OldHavokLoadWalk::iFlags, flags);
        e.set(walk, OldHavokLoadWalk::iSpare, 0);
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_8900,
            crate::havok::display_streams::visit_request_targets(
                e,
                crate::word_as(obj3d),
                crate::word_as(walk),
                crate::word_as(0x0056_1b40u32)
            )
        );
        if actor != 0 && e.vcall(actor, 0x234, &args![]).bool() {
            typed_call!(
                crate::havok::FAMILY,
                0x00c8_f210,
                crate::havok::ragdoll_motion::set_fixed(
                    e,
                    crate::word_as(obj3d),
                    crate::word_as(1u32),
                    crate::word_as(1u32)
                )
            );
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_a350,
                crate::havok::display_streams::bhk_world_set_motion(
                    e,
                    crate::word_as(obj3d),
                    crate::word_as(1u32),
                    crate::word_as(1u32),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
            let group = e.vcall(actor, 0x1e4, &args![]).u32();
            if group != 0 {
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_6080,
                    crate::animation::anim_object::clear_group(
                        e,
                        crate::word_as(group),
                        crate::word_as(0x14u32),
                        crate::word_as(0.0f32)
                    )
                );
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_64d0,
                    crate::animation::helpers::reset_accum_root_translate(e, crate::word_as(group))
                );
            }
        }
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(vector),
                crate::word_as(0.0f32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(obj3d), crate::word_as(vector))
        );
    });
}

// Typed from 00561b40
/// The callback `fn_00561860` hands to the collision walker (`walk` is its
/// [`OldHavokLoadWalk`]): for each collision node `node` that is not skipped
/// and has a rigid body it reads the pose and the velocities from the save
/// game. A node whose object is named "Arrow" is skipped, and for an
/// actor so is one of the type at `011f9140`; an actor otherwise gets the
/// node's virtual +0xb0 (1, 0, 0) first.
///
/// The pose comes from the stream, unless flag 2 is set (saves from
/// version 0x2b) or, in older saves, the node is the collision root: then
/// it is the reference's own location and orientation and flag 2 is
/// cleared. The velocities are the two vectors of the stream and the body
/// is activated when bit 0 of the flags is set, else zero vectors.
pub fn fn_00561b40(e: &mut Engine, node: Ptr, walk: Ptr<OldHavokLoadWalk>) {
    let save_load = global_ptr(e, GLOBAL_SAVE_LOAD);
    let body_ref = typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_a820,
        crate::distant_terrain::runs::held_at_10(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_9fa0,
        crate::cell_refs::operations::ragdolldata_invoke_argument(
            e,
            crate::word_as(node),
            crate::word_as(0u32)
        )
    );
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, node)) != 0 {
        let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, node));
        if sequence_name(e, object) != 0 {
            let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, node));
            let name = sequence_name(e, object);
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0040_8b20,
                crate::dispatch::forward::forward_strcmp(
                    e,
                    crate::word_as(name),
                    crate::word_as(ARROW)
                )
            )
            .into_ret()
            .u32()
                == 0
            {
                return;
            }
        }
    }
    let reference = e.get(walk, OldHavokLoadWalk::pRef).addr();
    if e.vcall(reference, 0x100, &args![]).bool() {
        let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, node));
        if typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(SKIPPED_NODE_TYPE),
                crate::word_as(object)
            )
        )
        .into_ret()
        .bool()
        {
            return;
        }
        e.vcall(node.addr(), 0xb0, &args![1u32, 0u32, 0u32]);
    }
    if body_ref == 0 {
        return;
    }
    let body = node_rigid_body(e, body_ref);
    if body == 0 {
        return;
    }
    let body = Ptr::<()>::new(body);
    e.with_stack(0x80, |e, frame| {
        let position = frame.addr();
        let first = frame.addr() + 0x10;
        let second = frame.addr() + 0x20;
        let rotation = frame.addr() + 0x30;
        let quaternion = frame.addr() + 0x40;
        let matrix = frame.addr() + 0x50;
        construct_vectors(e, &[position, first, second, rotation]);
        let flags = e.get(walk, OldHavokLoadWalk::iFlags);
        let mut from_stream = flags & 2 == 0;
        if save_version(e, save_load) < 0x2b {
            from_stream = node != e.get(walk, OldHavokLoadWalk::pCollisionRoot);
        }
        if from_stream {
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(position),
                    crate::word_as(0xcu32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(rotation),
                    crate::word_as(0x10u32)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_10f0,
                crate::cell_refs::object_refr::fn_005610f0(
                    e,
                    crate::word_as(body),
                    crate::word_as(Ptr::<()>::new(position))
                )
            );
            e.inline_helper()
                .call(0x0056_1150, &args![body, Ptr::<()>::new(rotation)]);
        } else {
            e.set(walk, OldHavokLoadWalk::iFlags, flags & !2);
            let location = e.vcall(reference, 0x1f4, &args![]).u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_10f0,
                crate::cell_refs::object_refr::fn_005610f0(
                    e,
                    crate::word_as(body),
                    crate::word_as(Ptr::<()>::new(location))
                )
            );
            e.call(VECTOR_CONSTRUCT, &args![quaternion]);
            let orientation = typed_call!(
                crate::refr_3d::FAMILY,
                0x0056_fa00,
                crate::refr_3d::collision::tes_object_refr_get_orientation(
                    e,
                    crate::word_as(reference),
                    crate::word_as(matrix)
                )
            )
            .addr();
            typed_call!(
                crate::collision::FAMILY,
                0x00a6_df40,
                crate::collision::body::quaternion_from_rotation(
                    e,
                    crate::word_as(quaternion),
                    crate::word_as(orientation)
                )
            );
            e.inline_helper()
                .call(0x0056_1150, &args![body, Ptr::<()>::new(quaternion)]);
        }
        if e.get(walk, OldHavokLoadWalk::iFlags) & 1 == 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_15d0,
                crate::cell_refs::object_refr::fn_005615d0(
                    e,
                    crate::word_as(body),
                    crate::word_as(Ptr::<()>::new(ZERO_VECTOR))
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_1630,
                crate::cell_refs::object_refr::fn_00561630(
                    e,
                    crate::word_as(body),
                    crate::word_as(Ptr::<()>::new(ZERO_VECTOR))
                )
            );
        } else {
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(first),
                    crate::word_as(0xcu32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79e0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                    e,
                    crate::word_as(save_load),
                    crate::word_as(second),
                    crate::word_as(0xcu32)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_15d0,
                crate::cell_refs::object_refr::fn_005615d0(
                    e,
                    crate::word_as(body),
                    crate::word_as(Ptr::<()>::new(first))
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_1630,
                crate::cell_refs::object_refr::fn_00561630(
                    e,
                    crate::word_as(body),
                    crate::word_as(Ptr::<()>::new(second))
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_1580,
                crate::cell_refs::methods::tesobjectrefr_invoke_body_entity(
                    e,
                    crate::word_as(body),
                    crate::word_as(1u8)
                )
            );
        }
    });
}

// Typed from 00561ef0
/// `TESObjectREFR::MoveToEditorLocation` (Xbox PDB): puts the reference
/// back where the editor placed it. Asks the editor location (virtual
/// +0x138) and resolves the cell it is in (`GetLocationCellOrWorld`, and
/// `GetCellFromWorldCoord` for an exterior). A reference that does not
/// persist needs that cell to be loaded. Sets the location, then the
/// rotation, moves the reference to its cell (an interior one, by
/// `00425fd0`) or world space and updates its 3D position. False when the
/// reference has no editor location or its cell is not loaded.
pub fn tes_object_refr_move_to_editor_location(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
    default_cell: Ptr,
) -> bool {
    let me = this.addr();
    e.with_stack(0x30, |e, frame| {
        let position = frame.addr();
        let rotation = frame.addr() + 0xc;
        let space = frame.addr() + 0x18;
        let cell_slot = frame.addr() + 0x1c;
        let world_slot = frame.addr() + 0x20;
        construct_vectors(e, &[position, rotation]);
        e.mem.set_u32(space, 0);
        let found = e
            .vcall(me, 0x138, &args![position, rotation, space, default_cell])
            .bool();
        if !found {
            return false;
        }
        e.mem.set_u32(cell_slot, 0);
        e.mem.set_u32(world_slot, 0);
        let target = e.mem.u32(space);
        typed_call!(
            crate::save::FAMILY,
            0x0084_6190,
            crate::save::defines::get_location_cell_or_world(
                e,
                crate::word_as(target),
                crate::word_as(cell_slot),
                crate::word_as(world_slot)
            )
        );
        if e.mem.u32(world_slot) != 0 {
            let world = e.mem.u32(world_slot);
            let cell = typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_7550,
                crate::cell_refs::components::tes_world_space_get_cell_from_world_coord(
                    e,
                    crate::word_as(world),
                    crate::word_as(position)
                )
            )
            .addr();
            e.mem.set_u32(cell_slot, cell);
        }
        if !typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_53d0,
            crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(this))
        )
        .into_ret()
        .bool()
        {
            let cell = e.mem.u32(cell_slot);
            if cell == 0 {
                return false;
            }
            let tes = global_ptr(e, GLOBAL_TES);
            if !typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_11e0,
                crate::cell_refs::attach::is_cell_loaded(
                    e,
                    crate::word_as(tes),
                    crate::word_as(cell),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .bool()
            {
                return false;
            }
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5830,
            crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                e,
                crate::word_as(this),
                crate::word_as(position)
            )
        );
        let words = [
            e.mem.u32(rotation),
            e.mem.u32(rotation + 4),
            e.mem.u32(rotation + 8),
        ];
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5700,
            crate::cell_refs::components::tesobjectrefr_angle(
                e,
                crate::word_as(this),
                crate::word_as(words[0]),
                crate::word_as(words[1]),
                crate::word_as(words[2])
            )
        );
        let cell = e.mem.u32(cell_slot);
        if cell != 0
            && typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3800,
                crate::cell_refs::object_refr_p4::tes_object_refr_move_ref_to_new_space(
                    e,
                    crate::word_as(this),
                    crate::word_as(cell),
                    crate::word_as(0u32)
                )
            );
        } else {
            let world = e.mem.u32(world_slot);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3800,
                crate::cell_refs::object_refr_p4::tes_object_refr_move_ref_to_new_space(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u32),
                    crate::word_as(world)
                )
            );
        }
        e.inline_helper().call(0x0056_2020, &args![this]);
        true
    })
}

// Typed from 005620e0
/// `bhkCharacterController::SetPosition` (Xbox PDB): converts the `NiPoint3`
/// at `position` to an `hkVector4` (`004a3e00`) and sets it as the
/// controller's position (`SetPosition_ov2`, `00c6e390`).
///
/// The stack-protector cookie of the compiled function is not translated.
pub fn bhk_character_controller_set_position(e: &mut Engine, this: Ptr, position: Ptr) {
    e.with_stack(0x10, |e, converted| {
        e.call(VECTOR_CONSTRUCT, &args![converted]);
        let result = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(
                e,
                crate::word_as(converted),
                crate::word_as(position)
            )
        )
        .addr();
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_e390,
            crate::havok::character_controller::bhk_character_controller_set_position_ov2(
                e,
                crate::word_as(this),
                crate::word_as(result)
            )
        );
    });
}

// Typed from 00562140
/// After the empty step `004534f0`, when the buffer's change flags have
/// `0x10000000`, the reference is not an actor, has a loaded 3D, the
/// save-load game's global flags do not have bit 4 (`fn_005621d0`) and
/// `fn_00563530` is false: clears `0x10000000` from the buffer's change
/// flags (`fn_005621f0`).
pub fn fn_00562140(e: &mut Engine, this: Ptr<TESObjectREFR>, buffer: Ptr) {
    let me = this.addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(buffer))
    );
    if !buffer_changed(e, BUFFER_CHANGE_FLAGS, buffer.addr(), 0x1000_0000) {
        return;
    }
    if is_actor(e, me) || loaded_3d(e, me) == 0 {
        return;
    }
    let save_load_game = global_ptr(e, GLOBAL_SAVE_LOAD_GAME);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_21d0,
        crate::cell_refs::fields::tesobjectrefr_test_bit_2_at_244(
            e,
            crate::word_as(Ptr::<()>::new(save_load_game))
        )
    )
    .into_ret()
    .bool()
    {
        return;
    }
    if e.inline_helper()
        .call(0x0056_3530, &engine_core::args![this])
        .bool()
    {
        return;
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_21f0,
        crate::cell_refs::operations::tesobjectrefr_invoke_offset(
            e,
            crate::word_as(buffer),
            crate::word_as(0x1000_0000u32)
        )
    );
}

// Typed from 00562230
/// `TESObjectREFR::SaveGame` (Xbox PDB, the overload taking the save
/// buffer): after the form's own step (`00484d60`) writes, for the change
/// flags of `buffer`: the scale (flag 0x10, 4 bytes at +0x3c), the extra data
/// (`0xa4021c40`, plus `0x3fc00` for an actor), the inventory changes
/// (`0x8000020`) and, for a non-actor with flag 0x10000000, the animation:
/// the saved animation of the extra data is either handed to a sub buffer
/// when the reference has no 3D (`00865510`) or written as a sized value
/// around `SaveAnimation` (`tes_object_refr_save_animation`).
pub fn tes_object_refr_save_game_ov2(e: &mut Engine, this: Ptr<TESObjectREFR>, buffer: Ptr) {
    let me = this.addr();
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    if buffer_changed(e, BUFFER_CHANGE_FLAGS, buffer.addr(), 0x10) {
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(me + 0x3c),
                crate::word_as(4u32),
                crate::word_as(0u32)
            )
        );
    }
    let actor = e.vcall(me, 0x100, &args![]).bool();
    let mask = extra_change_mask(actor);
    if buffer_changed(e, BUFFER_CHANGE_FLAGS, buffer.addr(), mask) {
        let list = extra_list(e, me);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_6a30,
            crate::extra_data::buffered::save_game_buffered(
                e,
                crate::word_as(list),
                crate::word_as(buffer)
            )
        );
    }
    if buffer_changed(e, BUFFER_CHANGE_FLAGS, buffer.addr(), 0x0800_0020) {
        let changes = typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x004d_4090,
            crate::forms::inventory_stacks::save_inventory_buffer(
                e,
                crate::word_as(changes),
                crate::word_as(buffer)
            )
        );
    }
    if buffer_changed(e, BUFFER_CHANGE_FLAGS, buffer.addr(), 0x1000_0000) && !is_actor(e, me) {
        let list = extra_list(e, me);
        let animation = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_2a10,
            crate::extra_data::followers::saved_animation(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        e.with_stack(4, |e, cell| {
            typed_call!(
                crate::dispatch::FAMILY,
                0x008c_71b0,
                crate::dispatch::refs::store_word(
                    e,
                    crate::word_as(cell),
                    crate::word_as(animation)
                )
            );
            if loaded_3d(e, me) == 0
                && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, cell)) != 0
            {
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_5510,
                    crate::save::load_game_sub_buffer::bgs_load_game_sub_buffer_save_game(
                        e,
                        crate::word_as(cell),
                        crate::word_as(buffer)
                    )
                );
            } else {
                let token = typed_call!(
                    crate::save::FAMILY,
                    0x0086_5f20,
                    crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
                )
                .into_ret()
                .u32();
                let before = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, buffer));
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_3650,
                    crate::cell_refs::components::tes_object_refr_save_animation(
                        e,
                        crate::word_as(this),
                        crate::word_as(buffer)
                    )
                );
                let after = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, buffer));
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_5ff0,
                    crate::save::savegame_buffer::finish_variable_value(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(after.wrapping_sub(before)),
                        crate::word_as(token)
                    )
                );
            }
        });
    }
}

// Typed from 005623d0
/// `TESObjectREFR::LoadGame` (the overload taking the load buffer; the map
/// has no name for it): after the form's own step (`00484da0`), for the
/// change flags of `buffer`: 0x200000 empties a non-actor form, 0x10 reads
/// the scale (4 bytes at +0x3c) and applies it (`00567490`), the extra data
/// (`0xa4021c40`, plus `0x3fc00` for an actor), the inventory changes
/// (`0x8000020`), a queued sub buffer (0x10000000, non-actors) and the
/// open-state flag (0x400000, non-actors). It then applies a destruction
/// stage when the reference has loaded data and its health is not -1, and
/// ends with `fn_0055d6d0` on the loaded 3D.
pub fn fn_005623d0(e: &mut Engine, this: Ptr<TESObjectREFR>, buffer: Ptr) {
    let me = this.addr();
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4da0,
        crate::forms::tesform::read_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    let actor = e.vcall(me, 0x100, &args![]).bool();
    if !actor && buffer_changed(e, BUFFER_CHANGE_FLAGS, buffer.addr(), 0x0020_0000) {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4580,
            crate::forms::tesform::set_empty(e, crate::word_as(this), crate::word_as(1u32))
        );
    }
    if buffer_changed(e, BUFFER_CHANGE_FLAGS, buffer.addr(), 0x10) {
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(me + 0x3c),
                crate::word_as(4u32)
            )
        );
        let scale = e.mem.f32(me + 0x3c);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7490,
            crate::cell_refs::refr_models::fn_00567490(
                e,
                crate::word_as(this),
                crate::word_as(scale)
            )
        );
    }
    let mask = extra_change_mask(actor);
    if buffer_changed(e, BUFFER_CHANGE_FLAGS, buffer.addr(), mask) {
        let list = extra_list(e, me);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8150,
            crate::extra_data::buffered::load_game_buffered(
                e,
                crate::word_as(list),
                crate::word_as(buffer)
            )
        );
    }
    if buffer_changed(e, BUFFER_CHANGE_FLAGS, buffer.addr(), 0x0800_0020) {
        let list = extra_list(e, me);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_aeb0,
            crate::extra_data::setters::remove_container_changes(e, crate::word_as(list))
        );
        let changes = typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x004d_4160,
            crate::forms::inventory_stacks::load_inventory_buffer(
                e,
                crate::word_as(changes),
                crate::word_as(buffer)
            )
        );
    }
    if buffer_changed(e, BUFFER_CHANGE_FLAGS, buffer.addr(), 0x1000_0000) && !is_actor(e, me) {
        let save_load_game = global_ptr(e, GLOBAL_SAVE_LOAD_GAME);
        typed_call!(
            crate::save::FAMILY,
            0x0084_a810,
            crate::save::game::bgssaveloadgame_queue_sub_buffer(
                e,
                crate::word_as(save_load_game),
                crate::word_as(0u32),
                crate::word_as(buffer),
                crate::word_as(0u32)
            )
        );
    }
    if !is_actor(e, me) && buffer_changed(e, BUFFER_CHANGE_FLAGS, buffer.addr(), 0x0040_0000) {
        copy_open_state_flag(e, me);
    }
    if has_loaded_3d_data(e, this) {
        let list = extra_list(e, me);
        let health = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_b6b0,
            crate::extra_data::setters::object_health(e, crate::word_as(list))
        )
        .into_ret()
        .f32();
        let marker: f64 = e.global(MINUS_ONE_DOUBLE);
        if health as f64 != marker
            && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this)) != 0
        {
            update_damage_stage(e, this, 0);
        }
    }
    let obj3d = get_3d(e, me);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d6d0,
        crate::cell_refs::methods::tesobjectrefr_invoke_slot(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(obj3d))
        )
    );
}

// Typed from 00562660
/// After the empty step (`004534f0`): takes the disabled state from the
/// enable-state parent (`follow_enable_parent`); loads the extra data
/// (`0042ceb0`, flags `0xa4021c40` plus `0x3fc00` for an actor, with the
/// base object) and the inventory changes (`0x8000020`, `004d42f0`); and
/// hides the terrain tree of a disabled exterior object whose base form
/// passes `00549580`.
pub fn fn_00562660(e: &mut Engine, this: Ptr<TESObjectREFR>, buffer: Ptr) {
    let me = this.addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(buffer))
    );
    let parent = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_a9f0,
        crate::cell_refs::refr_members::enable_state_parent(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if parent != 0 {
        follow_enable_parent(e, this, parent);
    }
    let actor = e.vcall(me, 0x100, &args![]).bool();
    let mask = extra_change_mask(actor);
    if buffer_changed(e, BUFFER_CHANGE_FLAGS, buffer.addr(), mask) {
        let base = e.get(this.at(TESObjectREFR::data), OBJ_REFR::pObjectReference);
        let list = extra_list(e, me);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ceb0,
            crate::extra_data::buffered::fix_up_loaded(
                e,
                crate::word_as(list),
                crate::word_as(buffer),
                crate::word_as(base)
            )
        );
    }
    if buffer_changed(e, BUFFER_CHANGE_FLAGS, buffer.addr(), 0x0800_0020) {
        let changes = typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x004d_42f0,
            crate::forms::inventory_stacks::after_buffer_load(
                e,
                crate::word_as(changes),
                crate::word_as(buffer)
            )
        );
    }
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this)) != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_9580,
            crate::cell_refs::fields::tesobjectcell_test_bit_6_at_8(e, crate::word_as(base))
        )
        .into_ret()
        .bool()
            && typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, this))
        {
            let world = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .u32();
            if world != 0 {
                let manager = typed_call!(
                    crate::game_update::FAMILY,
                    0x0058_6170,
                    crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::distant_terrain::FAMILY,
                    0x006f_cfa0,
                    crate::distant_terrain::terrain_manager::hide_tree(
                        e,
                        crate::word_as(manager),
                        crate::word_as(this),
                        crate::word_as(1u32)
                    )
                );
            }
        }
    }
}

// Typed from 005627c0
/// `TESObjectREFR::FinishLoadGame` (Xbox PDB): after the empty step
/// (`004534f0`), finishes the extra data (`0xa4021c40`, plus `0x3fc00` for an
/// actor); for a non-actor with change flag 0x800000 puts the open/close
/// state back (`tes_object_refr_get_original_open_by_default_state` picks
/// which way: `ClearAction(4)` or `00572d50(4)`, then `SnapHavokTo3D` and
/// the navmesh obstacle manager's `OnDoorClose` or its open counterpart);
/// adds the reference to its cell's activating references (flag
/// 0x4000000); and, unless the save-load game says so (`0042ce10`), either
/// runs the virtual +0x1cc (when `00437b90` holds) or queues the reference
/// for loading (`ModelLoader::QueueReference`) when it has no 3D and its
/// cell passes `00450ff0`.
pub fn tes_object_refr_finish_load_game(e: &mut Engine, this: Ptr<TESObjectREFR>, buffer: Ptr) {
    let me = this.addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(buffer))
    );
    let actor = e.vcall(me, 0x100, &args![]).bool();
    let mask = extra_change_mask(actor);
    if buffer_changed(e, BUFFER_CHANGE_FLAGS, buffer.addr(), mask) {
        let list = extra_list(e, me);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_d9e0,
            crate::extra_data::buffered::finish_load_game(
                e,
                crate::word_as(list),
                crate::word_as(buffer)
            )
        );
    }
    if !is_actor(e, me) && buffer_changed(e, BUFFER_CHANGE_FLAGS, buffer.addr(), 0x0080_0000) {
        if e.inline_helper().call(0x0056_1d90, &args![this]).u8() != 0 {
            typed_call!(
                crate::game_update::FAMILY,
                0x0057_2db0,
                crate::game_update::script_blocks::clear_action(
                    e,
                    crate::word_as(this),
                    crate::word_as(4u32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0047_b360,
                crate::forms::bgsopencloseform::bgs_open_close_form_snap_havok_to_3d(
                    e,
                    crate::word_as(this)
                )
            );
            let manager = typed_call!(
                crate::pathing::FAMILY,
                0x006c_0720,
                crate::pathing::obstacle_manager::instance(e)
            )
            .addr();
            typed_call!(
                crate::pathing::FAMILY,
                0x006c_0f10,
                crate::pathing::obstacle_ops::on_door_close(
                    e,
                    crate::word_as(manager),
                    crate::word_as(this)
                )
            );
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_2d50,
                crate::cell_refs::object_refr_p4::fn_00572d50(
                    e,
                    crate::word_as(this),
                    crate::word_as(4u32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0047_b360,
                crate::forms::bgsopencloseform::bgs_open_close_form_snap_havok_to_3d(
                    e,
                    crate::word_as(this)
                )
            );
            let manager = typed_call!(
                crate::pathing::FAMILY,
                0x006c_0720,
                crate::pathing::obstacle_manager::instance(e)
            )
            .addr();
            typed_call!(
                crate::pathing::FAMILY,
                0x006c_0dc0,
                crate::pathing::obstacle_ops::door_opened(
                    e,
                    crate::word_as(manager),
                    crate::word_as(this)
                )
            );
        }
    }
    let parent = e.get(this, TESObjectREFR::pParentCell);
    if !parent.is_null() && buffer_changed(e, BUFFER_CHANGE_FLAGS, buffer.addr(), 0x0400_0000) {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_55c0,
            crate::cell_refs::cell_state::tes_object_cell_add_activating_ref(
                e,
                crate::word_as(parent),
                crate::word_as(this)
            )
        );
    }
    let save_load_game = global_ptr(e, GLOBAL_SAVE_LOAD_GAME);
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(save_load_game))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7b90,
        crate::cell_refs::fields::extradataobjects_test_u32_at_8(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
    {
        e.vcall(me, 0x1cc, &args![0u32, 0u32]);
    } else if get_3d(e, me) == 0 {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        if cell != 0 {
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::game_update::FAMILY,
                0x0045_0ff0,
                crate::game_update::cells::cell_is_loaded(e, crate::word_as(cell))
            )
            .into_ret()
            .bool()
            {
                let cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
                )
                .into_ret()
                .u32();
                let tes = global_ptr(e, GLOBAL_TES);
                let priority = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_8be0,
                    crate::cell_refs::tes_p2::tes_get_cell_priority(
                        e,
                        crate::word_as(tes),
                        crate::word_as(cell),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .u32();
                let loader = global_ptr(e, GLOBAL_MODEL_LOADER);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_4850,
                    crate::cell_refs::queue::queue_reference(
                        e,
                        crate::word_as(loader),
                        crate::word_as(this),
                        crate::word_as(priority),
                        crate::word_as(1u32)
                    )
                );
            }
        }
    }
}

// Typed from 005629a0
/// The second step of loading a reference from the buffer, with the
/// buffer's old change flags (`BGSLoadFormBuffer::iOldChangeFlags`). After
/// the empty step (`004534f0`) it resets the loaded data's cached radius
/// to -1.0 (+0xc); empties a non-actor form for flag 0x200000
/// (`SetEmpty(0)`); remembers whether the extra data has a health other
/// than -1; loads the extra data (`0042dae0`); applies the destruction
/// stage when it had a health; runs `fn_00563890` for flag 0x10000000 on a
/// non-actor; runs `0042dd90`; for flag 0x8000020 either calls the virtual
/// +0x208 (when the buffer has bit 4 in its `iFlags`, `fn_00562d00`) or
/// resets the state (`00574920`, with 0 when flag 0x20 is set, else 1); for
/// a non-actor copies the open-state flag (0x400000) and sets the open
/// state; restores the rag doll data of a non-actor whose 3D should be a
/// rag doll; adds the reference to its cell's activating references
/// (0x4000000) and ends with `fn_0055d6d0`.
pub fn fn_005629a0(e: &mut Engine, this: Ptr<TESObjectREFR>, buffer: Ptr) {
    let me = this.addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(buffer))
    );
    let loaded = e.get(this, TESObjectREFR::pLoadedData);
    if !loaded.is_null() {
        let marker: f32 = e.global(MINUS_ONE_FLOAT);
        e.set(
            loaded.cast::<LOADED_REF_DATA>(),
            LOADED_REF_DATA::fCachedRadius,
            marker,
        );
    }
    let actor = e.vcall(me, 0x100, &args![]).bool();
    if !actor && buffer_changed(e, BUFFER_OLD_CHANGE_FLAGS, buffer.addr(), 0x0020_0000) {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4580,
            crate::forms::tesform::set_empty(e, crate::word_as(this), crate::word_as(0u32))
        );
    }
    let list = extra_list(e, me);
    let health = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_b6b0,
        crate::extra_data::setters::object_health(e, crate::word_as(list))
    )
    .into_ret()
    .f32();
    let marker: f64 = e.global(MINUS_ONE_DOUBLE);
    let has_health = health as f64 != marker;
    let mask = extra_change_mask(actor);
    if buffer_changed(e, BUFFER_OLD_CHANGE_FLAGS, buffer.addr(), mask) {
        let list = extra_list(e, me);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_dae0,
            crate::extra_data::buffered::clean_up_loaded(
                e,
                crate::word_as(list),
                crate::word_as(buffer)
            )
        );
    }
    if has_health && has_loaded_3d_data(e, this) {
        update_damage_stage(e, this, 1);
    }
    if buffer_changed(e, BUFFER_OLD_CHANGE_FLAGS, buffer.addr(), 0x1000_0000) && !is_actor(e, me) {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_3890,
            crate::cell_refs::object_refr::fn_00563890(e, crate::word_as(this))
        );
    }
    let list = extra_list(e, me);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_dd90,
        crate::extra_data::more_setters::drop_saved_state(
            e,
            crate::word_as(list),
            crate::word_as(buffer)
        )
    );
    if buffer_changed(e, BUFFER_OLD_CHANGE_FLAGS, buffer.addr(), 0x0800_0020) {
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_2d00,
            crate::cell_refs::fields::tesobjectrefr_test_bit_2_at_28(e, crate::word_as(buffer))
        )
        .into_ret()
        .bool()
        {
            e.vcall(me, 0x208, &args![0u32]);
        } else if buffer_changed(e, BUFFER_OLD_CHANGE_FLAGS, buffer.addr(), 0x20) {
            typed_call!(
                crate::forms::FAMILY,
                0x0057_4920,
                crate::forms::unplaced_a_005::inventory::ref_reset_inventory(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u32)
                )
            );
        } else {
            typed_call!(
                crate::forms::FAMILY,
                0x0057_4920,
                crate::forms::unplaced_a_005::inventory::ref_reset_inventory(
                    e,
                    crate::word_as(this),
                    crate::word_as(1u32)
                )
            );
        }
    }
    if !is_actor(e, me) {
        if buffer_changed(e, BUFFER_OLD_CHANGE_FLAGS, buffer.addr(), 0x0040_0000) {
            copy_open_state_flag(e, me);
        }
        let state = typed_call!(
            crate::game_update::FAMILY,
            0x0057_2d30,
            crate::game_update::script_blocks::has_action(
                e,
                crate::word_as(this),
                crate::word_as(8u32)
            )
        )
        .into_ret()
        .u8();
        typed_call!(
            crate::forms::FAMILY,
            0x0047_aec0,
            crate::forms::bgsopencloseform::bgs_open_close_form_set_open_state(
                e,
                crate::word_as(this),
                crate::word_as(u32::from(state)),
                crate::word_as(1u32)
            )
        );
    }
    if get_3d(e, me) != 0 {
        let obj3d = get_3d(e, me);
        if engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_c3c0,
            crate::env::cast::should_ragdoll(e, crate::word_as(this), crate::word_as(obj3d))
        ) && !is_actor(e, me)
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_7330,
                crate::cell_refs::reference_lifecycle::tes_object_refr_restore_rag_doll_data(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u32)
                )
            );
        }
    }
    let parent = e.get(this, TESObjectREFR::pParentCell);
    if !parent.is_null() && buffer_changed(e, BUFFER_OLD_CHANGE_FLAGS, buffer.addr(), 0x0400_0000) {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_5670,
            crate::cell_refs::cell_state::remove_activating_reference(
                e,
                crate::word_as(parent),
                crate::word_as(this)
            )
        );
    }
    let obj3d = get_3d(e, me);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d6d0,
        crate::cell_refs::methods::tesobjectrefr_invoke_slot(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(obj3d))
        )
    );
}

// Typed from 00562ed0
/// `TESObjectREFR::LoadHavokData` (Xbox PDB): reads the Havok record
/// `tes_object_refr_save_havok_data` wrote. Without a loaded 3D only warns
/// (`SaveGameWarning`). Otherwise reads the flags byte and the saved body
/// count and compares it with the current one (`fn_00562d20`): a different
/// count warns and knocks an actor down (disabling its ragdoll animation
/// first); the same count sets the 3D's motion (`SetMotion`, kind 4 for an
/// actor that fails all four of `00437bd0`, virtual +0x22c(0), +0x2e8 and
/// +0x230, else 1), gives it a zero velocity record and walks the collision
/// nodes with `fn_00563380`, ending with the zero velocity record again.
pub fn tes_object_refr_load_havok_data(e: &mut Engine, this: Ptr<TESObjectREFR>, buffer: Ptr) {
    let me = this.addr();
    let obj3d = loaded_3d(e, me);
    if obj3d == 0 {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        let name = e.vcall(me, 0x130, &args![]).u32();
        e.call(SAVE_GAME_WARNING, &args![HAVOK_NO_3D_FORMAT, name, form_id]);
        return;
    }
    e.with_stack(0x60, |e, frame| {
        let flags_slot = frame.addr();
        let record: Ptr<BGSHavokSaveData> = Ptr::new(frame.addr() + 0x10);
        let walk: Ptr<CollisionWalkContext> = Ptr::new(frame.addr() + 0x30);
        let velocity = frame.addr() + 0x40;
        typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(flags_slot),
                crate::word_as(1u32)
            )
        );
        let saved = typed_call!(
            crate::save::FAMILY,
            0x0086_4a60,
            crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
        )
        .into_ret()
        .u32();
        e.inline_helper().call(0x0056_2e70, &args![record]);
        e.set(record, BGSHavokSaveData::pSaveLoadBuffer, buffer);
        e.inline_helper().call(0x0056_2d20, &args![this, record]);
        let current = e
            .get(record, BGSHavokSaveData::iActiveBoneCount)
            .wrapping_add(e.get(record, BGSHavokSaveData::iInactiveBoneCount));
        if saved != current {
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
            let name = e.vcall(me, 0x130, &args![]).u32();
            e.call(
                SAVE_GAME_WARNING,
                &args![HAVOK_BONE_COUNT_FORMAT, name, form_id, saved, current],
            );
            let actor = if is_actor(e, me) { me } else { 0 };
            if actor != 0 {
                let ragdoll = e.mem.u32(actor + 0xac);
                if ragdoll != 0 {
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00c7_c150,
                        crate::havok::ragdoll_motion::disable_ragdoll_anim(
                            e,
                            crate::word_as(ragdoll),
                            crate::word_as(1u32)
                        )
                    );
                }
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_b670,
                    crate::havok::blend_controller::bhk_blend_controller_do_knock_down(
                        e,
                        crate::word_as(obj3d),
                        crate::word_as(ZERO_VECTOR),
                        crate::word_as(1u32),
                        crate::word_as(0.0f32),
                        crate::word_as(0u32)
                    )
                );
            }
            return;
        }
        let flags = e.mem.u8(flags_slot);
        e.set(record, BGSHavokSaveData::cFlags, flags);
        e.set(walk, CollisionWalkContext::iMode, 0x12);
        e.set(walk, CollisionWalkContext::bRecurse, 1);
        e.set(walk, CollisionWalkContext::pUserData, record.cast());
        let mut motion = 1u32;
        if is_actor(e, me) {
            let moving = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_7bd0,
                crate::cell_refs::methods::extradataobjects_test_reference_kind(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .bool()
                || e.vcall(me, 0x22c, &args![0u32]).bool()
                || e.vcall(me, 0x2e8, &args![]).bool()
                || e.vcall(me, 0x230, &args![]).bool();
            if !moving {
                motion = 4;
            }
        }
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a350,
            crate::havok::display_streams::bhk_world_set_motion(
                e,
                crate::word_as(obj3d),
                crate::word_as(motion),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(velocity),
                crate::word_as(0.0f32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(obj3d), crate::word_as(velocity))
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_8900,
            crate::havok::display_streams::visit_request_targets(
                e,
                crate::word_as(obj3d),
                crate::word_as(walk),
                crate::word_as(0x0056_3380u32)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(obj3d), crate::word_as(velocity))
        );
    });
}

// Typed from 00563120
/// The callback `fn_00562d20` hands to the collision walker to count the
/// bodies into the [`BGSHavokSaveData`] in the walk's user data: for each
/// collision node with a rigid body it sets flag 2 when the node is the
/// collision root, counts the body as active or inactive and, when its
/// motion kind (`00517630`) is 4 and `fn_005631e0(0x200)` is false, as a
/// keyframed one.
pub fn fn_00563120(e: &mut Engine, node: Ptr, walk: Ptr<CollisionWalkContext>) {
    let state: Ptr<BGSHavokSaveData> = e.get(walk, CollisionWalkContext::pUserData).cast();
    let body_ref = typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_a820,
        crate::distant_terrain::runs::held_at_10(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    if body_ref == 0 {
        return;
    }
    let body = node_rigid_body(e, body_ref);
    if body == 0 {
        return;
    }
    if node == e.get(state, BGSHavokSaveData::pCollisionRoot) {
        let flags = e.get(state, BGSHavokSaveData::cFlags);
        e.set(state, BGSHavokSaveData::cFlags, flags | 2);
    }
    if e.inline_helper()
        .call(0x0056_09b0, &args![Ptr::<()>::new(body)])
        .bool()
    {
        let count = e.get(state, BGSHavokSaveData::iActiveBoneCount);
        e.set(
            state,
            BGSHavokSaveData::iActiveBoneCount,
            count.wrapping_add(1),
        );
    } else {
        let count = e.get(state, BGSHavokSaveData::iInactiveBoneCount);
        e.set(
            state,
            BGSHavokSaveData::iInactiveBoneCount,
            count.wrapping_add(1),
        );
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0051_7630,
        crate::forms::operations::query_object_proxy(e, crate::word_as(body))
    )
    .into_ret()
    .u32()
        == 4
        && !typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_31e0,
            crate::cell_refs::operations::tesobjectrefr_test(
                e,
                crate::word_as(Ptr::<()>::new(body)),
                crate::word_as(0x200u32)
            )
        )
        .into_ret()
        .bool()
    {
        let count = e.get(state, BGSHavokSaveData::iKeyFramedBoneCount);
        e.set(
            state,
            BGSHavokSaveData::iKeyFramedBoneCount,
            count.wrapping_add(1),
        );
    }
}

// Typed from 00563220
/// The callback `tes_object_refr_save_havok_data` hands to the collision
/// walker to write the bodies into the buffer of the [`BGSHavokSaveData`]
/// in the walk's user data: for each collision node with a rigid body it
/// writes (except for the collision root) the position (12 bytes) and
/// rotation (16); if flag 4 is set a kind byte (bit 0: active; bit 1:
/// motion kind 4 and `fn_005631e0(0x200)` false); and for an active body
/// its two velocity vectors (12 bytes each).
pub fn fn_00563220(e: &mut Engine, node: Ptr, walk: Ptr<CollisionWalkContext>) {
    let state: Ptr<BGSHavokSaveData> = e.get(walk, CollisionWalkContext::pUserData).cast();
    let buffer = e.get(state, BGSHavokSaveData::pSaveLoadBuffer).addr();
    let body_ref = typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_a820,
        crate::distant_terrain::runs::held_at_10(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    if body_ref == 0 {
        return;
    }
    let body = node_rigid_body(e, body_ref);
    if body == 0 {
        return;
    }
    let body = Ptr::<()>::new(body);
    if node != e.get(state, BGSHavokSaveData::pCollisionRoot) {
        e.with_stack(0x20, |e, frame| {
            let position = frame.addr();
            let rotation = frame.addr() + 0x10;
            construct_vectors(e, &[position, rotation]);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_0bc0,
                crate::cell_refs::object_refr::bhk_rigid_body_get_position(
                    e,
                    crate::word_as(body),
                    crate::word_as(Ptr::<()>::new(position))
                )
            );
            e.inline_helper()
                .call(0x0056_0c20, &args![body, Ptr::<()>::new(rotation)]);
            typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(position),
                    crate::word_as(0xcu32),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(rotation),
                    crate::word_as(0x10u32),
                    crate::word_as(0u32)
                )
            );
        });
    }
    let active = e.inline_helper().call(0x0056_09b0, &args![body]).bool();
    if e.get(state, BGSHavokSaveData::cFlags) & 4 != 0 {
        e.with_stack(4, |e, kind| {
            let mut bits = 0u8;
            if active {
                bits |= 1;
            }
            if typed_call!(
                crate::forms::FAMILY,
                0x0051_7630,
                crate::forms::operations::query_object_proxy(e, crate::word_as(body))
            )
            .into_ret()
            .u32()
                == 4
                && !typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_31e0,
                    crate::cell_refs::operations::tesobjectrefr_test(
                        e,
                        crate::word_as(body),
                        crate::word_as(0x200u32)
                    )
                )
                .into_ret()
                .bool()
            {
                bits |= 2;
            }
            e.mem.set_u8(kind.addr(), bits);
            typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(kind),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        });
    }
    if active {
        e.with_stack(0x20, |e, frame| {
            let first = frame.addr();
            let second = frame.addr() + 0x10;
            construct_vectors(e, &[first, second]);
            e.inline_helper()
                .call(0x0056_0d50, &engine_core::args![body, first]);
            e.inline_helper()
                .call(0x0056_0de0, &engine_core::args![body, second]);
            typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(first),
                    crate::word_as(0xcu32),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(second),
                    crate::word_as(0xcu32),
                    crate::word_as(0u32)
                )
            );
        });
    }
}

// Typed from 00563380
/// The callback `tes_object_refr_load_havok_data` hands to the collision
/// walker to read the bodies, the reverse of `fn_00563220`: for each
/// collision node with a rigid body it sets the pose from the buffer (for
/// the collision root, when flag 2 is set, from the reference's own location
/// and orientation, clearing the flag), then reads the kind byte if flag 4
/// is set (bit 0 makes the body active, bit 1 calls the body's virtual
/// +0xe4 with 4) and, for an active body (flag 1 or bit 0), the two
/// velocity vectors, and activates the body.
pub fn fn_00563380(e: &mut Engine, node: Ptr, walk: Ptr<CollisionWalkContext>) {
    let state: Ptr<BGSHavokSaveData> = e.get(walk, CollisionWalkContext::pUserData).cast();
    let buffer = e.get(state, BGSHavokSaveData::pSaveLoadBuffer).addr();
    let body_ref = typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_a820,
        crate::distant_terrain::runs::held_at_10(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_9fa0,
        crate::cell_refs::operations::ragdolldata_invoke_argument(
            e,
            crate::word_as(node),
            crate::word_as(0u32)
        )
    );
    if body_ref == 0 {
        return;
    }
    let body = node_rigid_body(e, body_ref);
    if body == 0 {
        return;
    }
    let body = Ptr::<()>::new(body);
    e.with_stack(0x80, |e, frame| {
        let position = frame.addr();
        let rotation = frame.addr() + 0x10;
        let matrix = frame.addr() + 0x20;
        let kind = frame.addr() + 0x50;
        let first = frame.addr() + 0x60;
        let second = frame.addr() + 0x70;
        construct_vectors(e, &[position, rotation]);
        let flags = e.get(state, BGSHavokSaveData::cFlags);
        if flags & 2 != 0 {
            e.set(state, BGSHavokSaveData::cFlags, flags & !2);
            let reference = e.get(state, BGSHavokSaveData::pRef).addr();
            let location = e.vcall(reference, 0x1f4, &args![]).u32();
            for word in 0..3 {
                let value = e.mem.u32(location + 4 * word);
                e.mem.set_u32(position + 4 * word, value);
            }
            let orientation = typed_call!(
                crate::refr_3d::FAMILY,
                0x0056_fa00,
                crate::refr_3d::collision::tes_object_refr_get_orientation(
                    e,
                    crate::word_as(reference),
                    crate::word_as(matrix)
                )
            )
            .addr();
            typed_call!(
                crate::collision::FAMILY,
                0x00a6_df40,
                crate::collision::body::quaternion_from_rotation(
                    e,
                    crate::word_as(rotation),
                    crate::word_as(orientation)
                )
            );
        } else {
            typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(position),
                    crate::word_as(0xcu32)
                )
            );
            typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(rotation),
                    crate::word_as(0x10u32)
                )
            );
        }
        e.inline_helper()
            .call(0x0056_1150, &args![body, Ptr::<()>::new(rotation)]);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_10f0,
            crate::cell_refs::object_refr::fn_005610f0(
                e,
                crate::word_as(body),
                crate::word_as(Ptr::<()>::new(position))
            )
        );
        let mut active = e.get(state, BGSHavokSaveData::cFlags) & 1 != 0;
        if e.get(state, BGSHavokSaveData::cFlags) & 4 != 0 {
            e.mem.set_u8(kind, 0);
            typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(kind),
                    crate::word_as(1u32)
                )
            );
            let bits = e.mem.u8(kind);
            if bits & 1 != 0 {
                active = true;
            }
            if bits & 2 != 0 {
                e.vcall(body.addr(), BODY_SLOT_SET_KIND, &args![4u32]);
            }
        }
        if active {
            construct_vectors(e, &[first, second]);
            typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(first),
                    crate::word_as(0xcu32)
                )
            );
            typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(second),
                    crate::word_as(0xcu32)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_15d0,
                crate::cell_refs::object_refr::fn_005615d0(
                    e,
                    crate::word_as(body),
                    crate::word_as(Ptr::<()>::new(first))
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_1630,
                crate::cell_refs::object_refr::fn_00561630(
                    e,
                    crate::word_as(body),
                    crate::word_as(Ptr::<()>::new(second))
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_1580,
                crate::cell_refs::methods::tesobjectrefr_invoke_body_entity(
                    e,
                    crate::word_as(body),
                    crate::word_as(1u8)
                )
            );
        }
    });
}

// Typed from 00563890
/// Puts the animation of a freshly loaded reference back in its rest
/// state, like `fn_0055f970` with a different second half. If the last
/// finished sequence of the reference is "Unequip", or its controller
/// manager has a generic-location sequence named "Unequip", or its 3D has
/// a morpher controller, the reference's location is set from its base
/// object (virtual +0x178), the virtuals +0x1cc and +0x1c4 run, and a
/// loaded parent cell re-attaches the 3D (`AttachReference3D`). Then, for
/// the manager: each generic sequence is handled by `0047ab40`, the manager
/// is deactivated, its sequence 0 is restarted with the offset -`FLT_MAX`
/// (its offset time is the 3D's velocity record), the manager is deactivated
/// again and the two table sequences (`011977d8`, `01197820`) found by name
/// are restarted the same way. It ends by deactivating the manager once
/// more and, for a reference reset in the first part, adding its 3D to the
/// shadow scene (`ShadowSceneNode::AddObject`).
///
/// The compiler's exception-unwinding frame is not translated.
pub fn fn_00563890(e: &mut Engine, this: Ptr<TESObjectREFR>) {
    let me = this.addr();
    let mut reset = false;
    let obj3d = loaded_3d(e, me);
    if obj3d != 0 {
        let list = extra_list(e, me);
        let last = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_28f0,
            crate::extra_data::followers::last_finished_sequence(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        if last != 0 {
            let unequip = e.global::<u32>(NAME_UNEQUIP);
            if e.call(SEQUENCE_NAME_COMPARE, &args![last, unequip]).u32() == 0 {
                reset = true;
            }
        }
        if !reset && controller_of(e, obj3d) != 0 {
            let controller = controller_of(e, obj3d);
            let manager = manager_of(e, controller);
            if manager != 0 {
                let sequence = find_sequence(e, manager, NAME_UNEQUIP);
                if sequence != 0
                    && typed_call!(
                        crate::ai::FAMILY,
                        0x0080_41a0,
                        crate::ai::actor_frame::generic_location(e, crate::word_as(sequence))
                    )
                    .into_ret()
                    .u32()
                        != 0
                {
                    reset = true;
                }
            }
        }
        if !reset
            && typed_call!(
                crate::forms::FAMILY,
                0x004b_5bf0,
                crate::forms::impact_records::has_morpher_controller(e, crate::word_as(obj3d))
            )
            .into_ret()
            .bool()
        {
            reset = true;
        }
        if reset {
            let base = e.get(this.at(TESObjectREFR::data), OBJ_REFR::pObjectReference);
            let location = e.vcall(base.addr(), 0x178, &args![this]).u32();
            e.vcall(me, 0x1cc, &args![location, 1u32]);
            e.vcall(me, 0x1c4, &args![]);
            let parent = e.get(this, TESObjectREFR::pParentCell);
            if !parent.is_null() {
                let tes = global_ptr(e, GLOBAL_TES);
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_11e0,
                    crate::cell_refs::attach::is_cell_loaded(
                        e,
                        crate::word_as(tes),
                        crate::word_as(parent),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .bool()
                {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0054_8880,
                        crate::cell_refs::scene_effects::tes_object_cell_attach_reference_3d(
                            e,
                            crate::word_as(parent),
                            crate::word_as(this),
                            crate::word_as(0u32)
                        )
                    );
                }
            }
        }
    }
    let obj3d = loaded_3d(e, me);
    if obj3d != 0 && controller_of(e, obj3d) != 0 {
        let controller = controller_of(e, obj3d);
        let manager = manager_of(e, controller);
        if manager != 0 {
            let mut index = 0u32;
            while index
                < typed_call!(
                    crate::animation::FAMILY,
                    0x0049_5d00,
                    crate::animation::controllers::sequence_count(e, crate::word_as(manager))
                )
                .into_ret()
                .u32()
            {
                let sequence = typed_call!(
                    crate::game_update::FAMILY,
                    0x0049_5d20,
                    crate::game_update::cell_frame::manager_sequence_at(
                        e,
                        crate::word_as(manager),
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u32();
                if sequence != 0
                    && typed_call!(
                        crate::ai::FAMILY,
                        0x0080_41a0,
                        crate::ai::actor_frame::generic_location(e, crate::word_as(sequence))
                    )
                    .into_ret()
                    .u32()
                        != 0
                {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_ab40,
                        crate::forms::record_values::bgsopencloseform_query_use_task_queue(
                            e,
                            crate::word_as(this),
                            crate::word_as(sequence)
                        )
                    );
                }
                index += 1;
            }
            typed_call!(
                crate::animation::FAMILY,
                0x0048_fef0,
                crate::animation::anim_object::deactivate_all(
                    e,
                    crate::word_as(manager),
                    crate::word_as(0.0f32)
                )
            );
            typed_call!(
                crate::game_update::FAMILY,
                0x0047_aa40,
                crate::game_update::cell_frame::manager_set_active(
                    e,
                    crate::word_as(manager),
                    crate::word_as(1u32)
                )
            );
            let first_sequence = typed_call!(
                crate::game_update::FAMILY,
                0x0049_5d20,
                crate::game_update::cell_frame::manager_sequence_at(
                    e,
                    crate::word_as(manager),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            if first_sequence != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_aab0,
                    crate::forms::components::bgsopencloseform_invoke_sequence_activate(
                        e,
                        crate::word_as(manager),
                        crate::word_as(first_sequence),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(1.0f32),
                        crate::word_as(0.0f32),
                        crate::word_as(0u32)
                    )
                );
                restart_offset(e, obj3d, first_sequence);
            }
            typed_call!(
                crate::animation::FAMILY,
                0x0048_fef0,
                crate::animation::anim_object::deactivate_all(
                    e,
                    crate::word_as(manager),
                    crate::word_as(0.0f32)
                )
            );
            typed_call!(
                crate::game_update::FAMILY,
                0x0047_aa40,
                crate::game_update::cell_frame::manager_set_active(
                    e,
                    crate::word_as(manager),
                    crate::word_as(0u32)
                )
            );
            let first = find_sequence(e, manager, NAME_SEQUENCE_A);
            let second = find_sequence(e, manager, NAME_SEQUENCE_B);
            if first != 0 || second != 0 {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0047_aa40,
                    crate::game_update::cell_frame::manager_set_active(
                        e,
                        crate::word_as(manager),
                        crate::word_as(1u32)
                    )
                );
                for sequence in [first, second] {
                    if sequence != 0 {
                        if typed_call!(
                            crate::ai::FAMILY,
                            0x0080_41a0,
                            crate::ai::actor_frame::generic_location(e, crate::word_as(sequence))
                        )
                        .into_ret()
                        .u32()
                            == 0
                        {
                            typed_call!(
                                crate::forms::FAMILY,
                                0x0047_aab0,
                                crate::forms::components::bgsopencloseform_invoke_sequence_activate(
                                    e,
                                    crate::word_as(manager),
                                    crate::word_as(sequence),
                                    crate::word_as(0u32),
                                    crate::word_as(0u32),
                                    crate::word_as(1.0f32),
                                    crate::word_as(0.0f32),
                                    crate::word_as(0u32)
                                )
                            );
                        }
                        restart_offset(e, obj3d, sequence);
                    }
                }
            }
        }
    }
    let controller = if obj3d != 0 {
        controller_of(e, obj3d)
    } else {
        0
    };
    let manager = manager_of(e, controller);
    if manager != 0 {
        typed_call!(
            crate::animation::FAMILY,
            0x0048_fef0,
            crate::animation::anim_object::deactivate_all(
                e,
                crate::word_as(manager),
                crate::word_as(0.0f32)
            )
        );
    }
    if reset && obj3d != 0 {
        let scene = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, crate::word_as(0u32))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x00b5_eeb0,
            crate::cell_refs::lighting::add_object(e, crate::word_as(scene), crate::word_as(obj3d))
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0055_a430, fn_0055a430(Ptr<TESObjectREFR>)),
        entry!(0x0055_ae70, tes_object_refr_save(Ptr<TESObjectREFR>)),
        entry!(
            0x0055_af90,
            tes_object_refr_load(Ptr<TESObjectREFR>, Ptr) -> bool
        ),
        entry!(0x0055_b9c0, fn_0055b9c0(Ptr<TESObjectREFR>, Ptr)),
        entry!(
            0x0055_c050,
            tes_object_refr_create_duplicate_form(
                Ptr<TESObjectREFR>,
                u32,
                Ptr,
            ) -> Ptr<TESObjectREFR>
        ),
        entry!(0x0055_c3e0, tes_object_refr_copy(Ptr<TESObjectREFR>, Ptr)),
        entry!(0x0055_d480, fn_0055d480(Ptr<TESObjectREFR>) -> u32),
        entry!(0x0055_d520, fn_0055d520(Ptr<TESObjectREFR>) -> u32),
        entry!(
            0x0055_d540,
            tes_object_refr_get_form_detailed_string(Ptr<TESObjectREFR>, Ptr)
        ),
        entry!(0x0055_d760, tes_object_refr_init_item(Ptr<TESObjectREFR>)),
        entry!(0x0055_e250, fn_0055e250(Ptr<TESObjectREFR>, Ptr) -> bool),
        entry!(0x0055_e5e0, fn_0055e5e0(Ptr<TESObjectREFR>, Ptr, Ptr)),
        entry!(0x0055_e730, fn_0055e730(Ptr<TESObjectREFR>, u32) -> u16),
        entry!(
            0x0055_e940,
            tes_object_refr_save_game(Ptr<TESObjectREFR>, u32)
        ),
        entry!(
            0x0055_ec40,
            tes_object_refr_load_game(Ptr<TESObjectREFR>, u32, u32)
        ),
        entry!(0x0055_f240, fn_0055f240(Ptr<TESObjectREFR>, u32)),
        entry!(0x0055_f5f0, fn_0055f5f0(Ptr<TESObjectREFR>, u32, u32)),
        entry!(
            0x0055_f780,
            tes_object_refr_finish_init_load_game(Ptr<TESObjectREFR>, u32, u32)
        ),
        entry!(0x0055_f970, fn_0055f970(Ptr<TESObjectREFR>)),
        entry!(0x0055_ffa0, fn_0055ffa0(Ptr, Ptr, f32)),
        entry!(
            0x0056_0350,
            fn_00560350(Ptr<TESObjectREFR>, Ptr<HavokSaveData>) -> u16
        ),
        entry!(0x0056_0530, fn_00560530(Ptr<TESObjectREFR>, u16)),
        entry!(0x0056_0870, fn_00560870(Ptr, Ptr<CollisionWalkContext>)),
        entry!(0x0056_0a10, fn_00560a10(Ptr, Ptr<CollisionWalkContext>)),
        entry!(0x0056_0bc0, bhk_rigid_body_get_position(Ptr, Ptr)),
        entry!(0x0056_0e70, fn_00560e70(Ptr, Ptr<CollisionWalkContext>)),
        entry!(0x0056_10f0, fn_005610f0(Ptr, Ptr)),
        entry!(0x0056_12a0, fn_005612a0(Ptr, Ptr) -> Ptr),
        entry!(0x0056_1440, fn_00561440(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x0056_1500, fn_00561500(Ptr, Ptr) -> Ptr),
        entry!(0x0056_15d0, fn_005615d0(Ptr, Ptr)),
        entry!(0x0056_1630, fn_00561630(Ptr, Ptr)),
        entry!(0x0056_1860, fn_00561860(Ptr<TESObjectREFR>, u16)),
        entry!(0x0056_1b40, fn_00561b40(Ptr, Ptr<OldHavokLoadWalk>)),
        entry!(
            0x0056_1ef0,
            tes_object_refr_move_to_editor_location(Ptr<TESObjectREFR>, Ptr) -> bool
        ),
        entry!(0x0056_20e0, bhk_character_controller_set_position(Ptr, Ptr)),
        entry!(0x0056_2140, fn_00562140(Ptr<TESObjectREFR>, Ptr)),
        entry!(
            0x0056_2230,
            tes_object_refr_save_game_ov2(Ptr<TESObjectREFR>, Ptr)
        ),
        entry!(0x0056_23d0, fn_005623d0(Ptr<TESObjectREFR>, Ptr)),
        entry!(0x0056_2660, fn_00562660(Ptr<TESObjectREFR>, Ptr)),
        entry!(
            0x0056_27c0,
            tes_object_refr_finish_load_game(Ptr<TESObjectREFR>, Ptr)
        ),
        entry!(0x0056_29a0, fn_005629a0(Ptr<TESObjectREFR>, Ptr)),
        entry!(
            0x0056_2ed0,
            tes_object_refr_load_havok_data(Ptr<TESObjectREFR>, Ptr)
        ),
        entry!(0x0056_3120, fn_00563120(Ptr, Ptr<CollisionWalkContext>)),
        entry!(0x0056_3220, fn_00563220(Ptr, Ptr<CollisionWalkContext>)),
        entry!(0x0056_3380, fn_00563380(Ptr, Ptr<CollisionWalkContext>)),
        entry!(0x0056_3890, fn_00563890(Ptr<TESObjectREFR>)),
    ]
}
