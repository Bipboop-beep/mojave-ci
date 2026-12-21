use engine_core::prelude::*;
use engine_core::types::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TESNPC` (Xbox PDB), `0x20c` bytes on PC. Offsets are the PC ones (see
    /// the module notes); only the fields the translations use are listed.
    pub struct TESNPC: 0x20c {
        /// `TESForm::cFormType` (Xbox PDB): `0x2a` for an NPC.
        0x04 cFormType: u8,
        /// `TESForm::iFormFlags` (Xbox PDB).
        0x08 iFormFlags: u32,
        /// `TESForm::iFormID` (Xbox PDB).
        0x0C iFormID: u32,
        /// `TESActorBaseData::actorData.iActorBaseFlags` (Xbox PDB), PC
        /// `+0x34`: the `TESActorBaseData` component starts at `+0x30`.
        0x34 iActorBaseFlags: u32,
        /// `TESHealthForm::iHealth` (Xbox PDB); the component starts at `+0xb0`.
        0xB4 iHealth: u32,
        /// `TESRaceForm::pFormRace` (Xbox PDB); the component starts at `+0x10c`.
        0x110 pFormRace: Ptr,
        /// `data` (Xbox PDB, `NPC_DATA`, `0x1c` bytes: `cSkill[14]`, then
        /// `cOffset[14]`).
        0x114 data: Inline<NpcData>,
        /// `pCl` (Xbox PDB): the NPC's `TESClass *` (a form id until `InitItem`
        /// resolves it).
        0x130 pCl: Ptr,
        /// `RaceFaceOffsetCoord` (Xbox PDB): four `0x20`-byte matrices on PC.
        0x134 RaceFaceOffsetCoord: Inline<FaceGenCoord>,
        /// `pAlternateFaceOffsetCoord` (Xbox PDB).
        0x1B4 pAlternateFaceOffsetCoord: Ptr,
        /// `pHair` (Xbox PDB): `TESHair *`.
        0x1B8 pHair: Ptr,
        /// `fHairLength` (Xbox PDB).
        0x1BC fHairLength: f32,
        /// `pEyeColor` (Xbox PDB): `TESEyes *`.
        0x1C0 pEyeColor: Ptr,
        /// `spHeadBiped` (Xbox PDB): `NiPointer<BSFaceGenNiNode>`.
        0x1C4 spHeadBiped: Ptr,
        /// `spHeadSkinned` (Xbox PDB): `NiPointer<BSFaceGenNiNode>`.
        0x1C8 spHeadSkinned: Ptr,
        /// `spBodyModTexture` (Xbox PDB): `NiPointer<NiTexture>`.
        0x1CC spBodyModTexture: Ptr,
        /// `sLastRaceFaceNum` (Xbox PDB).
        0x1D0 sLastRaceFaceNum: u16,
        /// `pCombatStyle` (Xbox PDB): `TESCombatStyle *` (a form id until
        /// `InitItem` resolves it).
        0x1D4 pCombatStyle: Ptr,
        /// `iHairColor` (Xbox PDB).
        0x1D8 iHairColor: u32,
        /// `listHeadParts` (Xbox PDB): `BSSimpleList<BGSHeadPart *>`.
        0x1DC listHeadParts: Inline<BSSimpleList>,
        /// `eBloodImpactMaterial` (Xbox PDB).
        0x1E4 eBloodImpactMaterial: u32,
        /// `iFileOffset` (Xbox PDB).
        0x1E8 iFileOffset: u32,
        /// `pOriginalRace` (Xbox PDB): `TESRace *`.
        0x1EC pOriginalRace: Ptr,
        /// `pFaceNPC` (Xbox PDB): `TESNPC *`.
        0x1F0 pFaceNPC: Ptr,
        /// `fHeight` (Xbox PDB).
        0x1F4 fHeight: f32,
        /// `fWeight` (Xbox PDB).
        0x1F8 fWeight: f32,
        /// `FaceGenUndoStates` (Xbox PDB): `NiTPrimitiveArray<FaceGenUndo *>`.
        0x1FC FaceGenUndoStates: Inline<NiTArray>,
    }
}

layout! {
    /// `NPC_DATA` (Xbox PDB), `0x1c` bytes.
    pub struct NpcData: 0x1c {
        /// `cSkill` (Xbox PDB): 14 bytes.
        0x00 cSkill: u8,
        /// `cOffset` (Xbox PDB): 14 bytes.
        0x0E cOffset: u8,
    }
}

layout! {
    /// One face-gen coordinate: four `0x20`-byte matrices (`FR2MatrixVTC`).
    pub struct FaceGenCoord: 0x80 {
        0x00 matrices: u8,
    }
}

// Offsets of the components inside a `TESNPC` (PC).
/// `TESActorBaseData` (vtable pointer at `+0x30`).
pub(crate) const COMPONENT_ACTOR_BASE_DATA: u32 = 0x30;
/// `TESContainer`.
pub(crate) const COMPONENT_CONTAINER: u32 = 0x64;
/// `BGSTouchSpellForm`.
pub(crate) const COMPONENT_TOUCH_SPELL: u32 = 0x70;
/// `TESSpellList`.
pub(crate) const COMPONENT_SPELL_LIST: u32 = 0x7c;
/// `TESAIForm`.
pub(crate) const COMPONENT_AI_FORM: u32 = 0x90;
/// `TESAnimation`.
pub(crate) const COMPONENT_ANIMATION: u32 = 0xc4;
/// `TESFullName`.
pub(crate) const COMPONENT_FULL_NAME: u32 = 0xd0;
/// `TESModel`.
pub(crate) const COMPONENT_MODEL: u32 = 0xdc;
/// `TESScriptableForm`.
pub(crate) const COMPONENT_SCRIPTABLE: u32 = 0xf4;
/// `BGSDestructibleObjectForm`.
pub(crate) const COMPONENT_DESTRUCTIBLE: u32 = 0x104;
/// `TESRaceForm`.
pub(crate) const COMPONENT_RACE: u32 = 0x10c;
/// The player character singleton pointer (`011dea3c`).
pub(crate) const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
/// The `double` `0.0` the float tests compare with.
pub(crate) const ZERO_DOUBLE: u32 = 0x0101_2060;

/// Type descriptors `__RTDynamicCast` takes: `TESForm` and the targets.
pub(crate) const TYPE_TES_FORM: u32 = 0x0118_3028;
pub(crate) const TYPE_TES_NPC: u32 = 0x0118_3a1c;
/// The combat style getter/setter slots of `TESActorBase`.
pub(crate) const VSLOT_GET_COMBAT_STYLE: u32 = 0x188;
pub(crate) const VSLOT_SET_COMBAT_STYLE: u32 = 0x18c;
/// Virtual slot `0x130`: the form name (a `const char *`; the base `TESForm`
/// version returns the empty string).
pub(crate) const VSLOT_GET_FORM_NAME: u32 = 0x130;
/// `TESActorBaseData::GetBloodImpactMaterial` / `SetBloodImpactMaterial`.
pub(crate) const VSLOT_GET_BLOOD_IMPACT_MATERIAL: u32 = 0x58;

// Typed from 00603880
/// `TESNPC::Compare` (virtual `0x10c`): true when `other` (cast to `TESNPC`
/// with `__RTDynamicCast`) is not an NPC or differs from this one: in its
/// components (`TESForm::CompareAllComponents`, `00485270`), the `0x1c`
/// bytes of NPC data, class, hair, hair length, eye colour, hair colour,
/// face-gen coordinate (`00652900`), combat style, blood impact material,
/// head-part count and every head part of this NPC being in `other`'s list
/// (`005f65d0`), height and weight.
pub fn tesnpc_compare(e: &mut Engine, this: Ptr<TESNPC>, other: Ptr) -> bool {
    let cast = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_NPC),
            crate::word_as(0u32)
        )
    );
    let other = Ptr::<TESNPC>::new(cast);
    if other.is_null() {
        return true;
    }
    let base = this.addr();
    let theirs = other.addr();
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    )
    .into_ret()
    .bool()
    {
        return true;
    }
    let other_data = typed_call!(
        crate::sky::FAMILY,
        0x0063_4890,
        crate::sky::clouds::sky_texture_field(e, crate::word_as(other))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(base + 0x114),
            crate::word_as(other_data),
            crate::word_as(0x1cu32)
        )
    )
    .into_ret()
    .i32()
        != 0
    {
        return true;
    }
    if e.get(this, TESNPC::pCl).addr()
        != typed_call!(
            crate::ai::FAMILY,
            0x0050_2430,
            crate::ai::actor_step::fire_node(e, crate::word_as(other))
        )
        .into_ret()
        .u32()
    {
        return true;
    }
    if e.get(this, TESNPC::pHair)
        != typed_call!(
            crate::forms::FAMILY,
            0x0060_3b50,
            crate::forms::components::tesnpc_query_get_sex(e, crate::word_as(other))
        )
        .into_ret()
        .ptr()
    {
        return true;
    }
    let other_length = typed_call!(
        crate::forms::FAMILY,
        0x0060_2130,
        crate::forms::records::get_tesnpc_f_hair_length(e, crate::word_as(other))
    )
    .into_ret()
    .f32();
    if e.get(this, TESNPC::fHairLength) != other_length {
        return true;
    }
    if e.get(this, TESNPC::pEyeColor).addr()
        != typed_call!(
            crate::ai::FAMILY,
            0x0060_2150,
            crate::ai::actor_frame::process_animation(e, crate::word_as(other))
        )
        .into_ret()
        .u32()
    {
        return true;
    }
    if e.get(this, TESNPC::iHairColor)
        != typed_call!(
            crate::extra_data::FAMILY,
            0x0041_69d0,
            crate::extra_data::records::word_1d8(e, crate::word_as(other))
        )
        .into_ret()
        .u32()
    {
        return true;
    }
    let own_coord = typed_call!(
        crate::forms::FAMILY,
        0x0060_1800,
        crate::forms::methods::race_face_offset_coord_get_p_alternate_face_offset_coord(
            e,
            crate::word_as(this)
        )
    )
    .addr();
    let other_coord = typed_call!(
        crate::forms::FAMILY,
        0x0060_1800,
        crate::forms::methods::race_face_offset_coord_get_p_alternate_face_offset_coord(
            e,
            crate::word_as(other)
        )
    )
    .addr();
    if typed_call!(
        crate::facegen::FAMILY,
        0x0065_2900,
        crate::facegen::coords::coordinates_differ(
            e,
            crate::word_as(own_coord),
            crate::word_as(other_coord)
        )
    )
    .into_ret()
    .bool()
    {
        return true;
    }
    let own_style = e.vcall(base, VSLOT_GET_COMBAT_STYLE, &args![]).u32();
    let other_style = e.vcall(theirs, VSLOT_GET_COMBAT_STYLE, &args![]).u32();
    if own_style != other_style {
        return true;
    }
    let own_blood = e
        .vcall(
            base + COMPONENT_ACTOR_BASE_DATA,
            VSLOT_GET_BLOOD_IMPACT_MATERIAL,
            &args![],
        )
        .u32();
    let other_blood = e
        .vcall(
            theirs + COMPONENT_ACTOR_BASE_DATA,
            VSLOT_GET_BLOOD_IMPACT_MATERIAL,
            &args![],
        )
        .u32();
    if own_blood != other_blood {
        return true;
    }
    let own_parts = typed_call!(
        crate::forms::FAMILY,
        0x0060_2170,
        crate::forms::unplaced_a_006::member_at_1dc(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let own_count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(own_parts))
    ))
    .u32();
    let other_parts = typed_call!(
        crate::forms::FAMILY,
        0x0060_2170,
        crate::forms::unplaced_a_006::member_at_1dc(e, crate::word_as(other))
    )
    .into_ret()
    .u32();
    let other_count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(other_parts))
    ))
    .u32();
    if own_count != other_count {
        return true;
    }
    let mut node = typed_call!(
        crate::forms::FAMILY,
        0x0060_2170,
        crate::forms::unplaced_a_006::member_at_1dc(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let other_parts = typed_call!(
            crate::forms::FAMILY,
            0x0060_2170,
            crate::forms::unplaced_a_006::member_at_1dc(e, crate::word_as(other))
        )
        .into_ret()
        .u32();
        if !typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::get_offset(
                e,
                crate::word_as(other_parts),
                crate::word_as(item)
            )
        )
        .into_ret()
        .bool()
        {
            return true;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    if e.get(this, TESNPC::fHeight) != e.get(other, TESNPC::fHeight) {
        return true;
    }
    e.get(this, TESNPC::fWeight) != e.get(other, TESNPC::fWeight)
}
/// The form id of the player's base NPC form.
const PLAYER_BASE_FORM_ID: u32 = 7;
/// `sprintf_s(buffer, size, format, ...)` (`00406d00`, cdecl).
const SPRINTF_S: u32 = 0x0040_6d00;
/// `"FalloutNV.ESM"`, `"update"` and the three file-name formats of the
/// face-mod textures.
const MASTER_FILE_NAME: u32 = 0x0104_a704;
const UPDATE_PREFIX: u32 = 0x0104_a714;
const FORMAT_FACE_MOD_ANY_RACE: u32 = 0x0104_a660;
const FORMAT_FACE_MOD_MALE: u32 = 0x0104_a694;
const FORMAT_FACE_MOD_FEMALE: u32 = 0x0104_a6cc;

// Typed from 00604310
/// `TESNPC::GetHeadPartModTextureFileName` (Xbox PDB): writes into `buffer`
/// (`size` bytes) the path of the face-mod texture number `index`:
/// `data\Textures\Characters\FaceMods\<plugin>\[F|M]<race id>_<npc id>_<index>.dds`
/// (the race id only for NPCs that can be of any race, with `F` or `M`
/// by sex; otherwise `<npc id>_<index>.dds`), ids reduced to their low 24
/// bits and the plugin the form's owner master (`FalloutNV.ESM` when that
/// file's name starts with `update`). An NPC with a face NPC defers to the
/// last NPC of its face-NPC chain. False when the form has no master.
pub fn tesnpc_get_head_part_mod_texture_file_name(
    e: &mut Engine,
    this: Ptr<TESNPC>,
    index: i32,
    buffer: Ptr,
    size: u32,
) -> bool {
    let face_npc = e.get(this, TESNPC::pFaceNPC);
    if face_npc != Ptr::NULL {
        let mut npc = face_npc.cast::<TESNPC>();
        while npc != Ptr::NULL {
            let next = typed_call!(
                crate::forms::FAMILY,
                0x0060_44c0,
                crate::forms::methods::tesnpc_address_of_p_face_npc(e, crate::word_as(npc))
            )
            .into_ret()
            .ptr();
            if next == Ptr::NULL {
                break;
            }
            npc = next;
        }
        return typed_call!(
            crate::forms::FAMILY,
            0x0060_4310,
            crate::forms::npc::tesnpc_get_head_part_mod_texture_file_name(
                e,
                crate::word_as(npc),
                crate::word_as(index),
                crate::word_as(buffer),
                crate::word_as(size)
            )
        )
        .into_ret()
        .bool();
    }
    let file = typed_call!(
        crate::forms::FAMILY,
        0x0048_4ee0,
        crate::forms::tesform::get_owner_master(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if file == 0 {
        return false;
    }
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this)) & 0x00ff_ffff;
    let race = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_c110,
        crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let race_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, race)) & 0x00ff_ffff;
    let file_name = typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(file))
    )
    .into_ret()
    .u32();
    let is_update = typed_call!(
        crate::game_update::FAMILY,
        0x0045_64f0,
        crate::game_update::tes_helpers::strnicmp(
            e,
            crate::word_as(file_name),
            crate::word_as(UPDATE_PREFIX),
            crate::word_as(6u32)
        )
    )
    .into_ret()
    .i32()
        == 0;
    let base = this.addr();
    let name = if is_update {
        MASTER_FILE_NAME
    } else {
        typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, crate::word_as(file))
        )
        .into_ret()
        .u32()
    };
    if e.vcall(base + COMPONENT_ACTOR_BASE_DATA, 0x2c, &args![])
        .bool()
    {
        let format = if typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(this))
        )
        .into_ret()
        .i32()
            == 1
        {
            FORMAT_FACE_MOD_FEMALE
        } else {
            FORMAT_FACE_MOD_MALE
        };
        e.call(
            SPRINTF_S,
            &args![buffer, size, format, name, race_id, form_id, index],
        );
    } else {
        e.call(
            SPRINTF_S,
            &args![buffer, size, FORMAT_FACE_MOD_ANY_RACE, name, form_id, index],
        );
    }
    true
}

/// `source ? source + offset : 0`: the compiler's null-checked address of a
/// component (`&source->component`).
fn component_of(source: u32, offset: u32) -> u32 {
    if source != 0 {
        source + offset
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// Loading an NPC record

/// A record chunk tag as the exe compares it: the four characters as a
/// little-endian word.
const fn chunk_tag(name: &[u8; 4]) -> u32 {
    u32::from_le_bytes(*name)
}

const TAG_ACBS: u32 = chunk_tag(b"ACBS");
const TAG_AIDT: u32 = chunk_tag(b"AIDT");
const TAG_CNAM: u32 = chunk_tag(b"CNAM");
const TAG_CNTO: u32 = chunk_tag(b"CNTO");
const TAG_COED: u32 = chunk_tag(b"COED");
const TAG_DATA: u32 = chunk_tag(b"DATA");
const TAG_DEST: u32 = chunk_tag(b"DEST");
const TAG_DNAM: u32 = chunk_tag(b"DNAM");
const TAG_DSTD: u32 = chunk_tag(b"DSTD");
const TAG_EAMT: u32 = chunk_tag(b"EAMT");
const TAG_EDID: u32 = chunk_tag(b"EDID");
const TAG_EITM: u32 = chunk_tag(b"EITM");
const TAG_ENAM: u32 = chunk_tag(b"ENAM");
const TAG_FGGA: u32 = chunk_tag(b"FGGA");
const TAG_FGGS: u32 = chunk_tag(b"FGGS");
const TAG_FGTS: u32 = chunk_tag(b"FGTS");
const TAG_FNAM: u32 = chunk_tag(b"FNAM");
const TAG_FULL: u32 = chunk_tag(b"FULL");
const TAG_HCLR: u32 = chunk_tag(b"HCLR");
const TAG_HNAM: u32 = chunk_tag(b"HNAM");
const TAG_INAM: u32 = chunk_tag(b"INAM");
const TAG_KFFZ: u32 = chunk_tag(b"KFFZ");
const TAG_LNAM: u32 = chunk_tag(b"LNAM");
const TAG_MODL: u32 = chunk_tag(b"MODL");
const TAG_MODT: u32 = chunk_tag(b"MODT");
const TAG_NAM0: u32 = chunk_tag(b"NAM0");
const TAG_NAM1: u32 = chunk_tag(b"NAM1");
const TAG_NAM2: u32 = chunk_tag(b"NAM2");
const TAG_NAM3: u32 = chunk_tag(b"NAM3");
const TAG_NAM4: u32 = chunk_tag(b"NAM4");
const TAG_NAM6: u32 = chunk_tag(b"NAM6");
const TAG_NAM7: u32 = chunk_tag(b"NAM7");
const TAG_NAM9: u32 = chunk_tag(b"NAM9");
const TAG_OBND: u32 = chunk_tag(b"OBND");
const TAG_PKID: u32 = chunk_tag(b"PKID");
const TAG_PNAM: u32 = chunk_tag(b"PNAM");
const TAG_RNAM: u32 = chunk_tag(b"RNAM");
const TAG_SCRI: u32 = chunk_tag(b"SCRI");
const TAG_SNAM: u32 = chunk_tag(b"SNAM");
const TAG_SPLO: u32 = chunk_tag(b"SPLO");
const TAG_TPLT: u32 = chunk_tag(b"TPLT");
const TAG_VTCK: u32 = chunk_tag(b"VTCK");
const TAG_ZNAM: u32 = chunk_tag(b"ZNAM");
/// The log function with a format string (`005b5e40`, cdecl).
const LOG_MESSAGE: u32 = 0x005b_5e40;
/// The container item `CNTO` created and `COED` is waiting to extend
/// (exe global `011cb7d8`).
const CONTAINER_ITEM_BEING_LOADED: u32 = 0x011c_b7d8;
const MODEL_LOAD_CHUNK: u32 = 0x0048_92d0;
/// The `TESForm` virtual slots `Load` calls: `LoadObjectBound(file)`
/// (`0xe0`) and the editor id setter (`0x134`, `const char *`).
const VSLOT_LOAD_OBJECT_BOUND: u32 = 0xe0;
const VSLOT_SET_EDITOR_ID: u32 = 0x134;

/// The `__RTDynamicCast` type descriptors of the forms `Load` casts to.
const TYPE_TES_EYES: u32 = 0x0118_6388;
const TYPE_TES_HAIR: u32 = 0x0118_63a0;
const TYPE_BGS_HEAD_PART: u32 = 0x0118_63b8;

/// The messages `Load` logs (exe strings).
const MESSAGE_INVALID_DATA_FORMAT: u32 = 0x0104_a5d0;
const MESSAGE_FACE_TEXTURE_FOUND: u32 = 0x0104_a4d8;
const MESSAGE_NO_EYES: u32 = 0x0104_a518;
const MESSAGE_NO_HAIR: u32 = 0x0104_a554;
const MESSAGE_NO_HEAD_PART: u32 = 0x0104_a590;
const MESSAGE_SPEED_ZERO: u32 = 0x0104_a498;

// Typed from 00602190
/// `TESNPC::Load` (Xbox PDB, virtual `0x20`): reads an NPC record from
/// `file`. False without further reading when the file's current record is
/// not an NPC (form type `0x2a`). Otherwise it stores the record's file
/// offset, loads the common form header (`TESForm::LoadForm`), clears form
/// flag `8`, and handles each chunk until there are no more: `EDID`
/// (editor id, up to `0x200` bytes), `OBND`, `FULL`, `MODL`/`MODT`,
/// `SCRI`, `CNTO`/`COED` (container items and their extras, the item under
/// construction kept in the global `011cb7d8`), `ACBS` (`0x18` bytes into
/// the actor-base data; the template-use flags are cleared for versions
/// before 8), `SNAM` (factions), `SPLO`, `EITM`, `EAMT`, `AIDT` (`0x14`
/// bytes, converted for versions before 4, 6 and 7), `PKID`, `VTCK`, `INAM`,
/// `TPLT`, `RNAM`, `KFFZ`, `DEST`/`DSTD`, `DATA` (`0x1c` bytes of NPC data,
/// or a shorter old format), `CNAM`, `HNAM`, `ENAM`, `PNAM` (forms looked
/// up by id and cast), `LNAM` (hair length clamped to `0..=1`), `HCLR`/
/// `NAM9`, `NAM4`, `NAM6`/`NAM7` (height and weight), `FNAM`, `ZNAM`, and the
/// face-gen coordinates `FGGS`, `FGGA`, `FGTS` (floats into the matrix of
/// the race coordinate at `[0][0]`, `[0][1]` and `[1][0]`); `NAM0` to
/// `NAM3` only log that face textures were found (once). Afterwards the
/// player's base form (form id 7) is set as the player reference's object
/// when that has none, and a speed multiplier of zero is logged. Returns
/// true.
pub fn tesnpc_load(e: &mut Engine, this: Ptr<TESNPC>, file: Ptr) -> bool {
    let base = this.addr();
    let file_addr = file.addr();
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    )
    .into_ret()
    .u8()
        != 0x2a
    {
        return false;
    }
    let record_offset = typed_call!(
        crate::forms::FAMILY,
        0x0046_7bb0,
        crate::forms::fields::tesdatahandler_read_u32_at_264(e, crate::word_as(file))
    )
    .into_ret()
    .u32();
    e.set(this, TESNPC::iFileOffset, record_offset);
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
    let mut logged_face_texture = false;
    loop {
        let tag = typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        )
        .into_ret()
        .u32();
        if tag == 0 {
            break;
        }
        match tag {
            TAG_CNAM => {
                let class = chunk_word(e, file_addr);
                e.set(this, TESNPC::pCl, Ptr::new(class));
            }
            TAG_DATA => load_data_chunk(e, this, file),
            TAG_NAM4 => {
                let material = chunk_word(e, file_addr);
                e.set(this, TESNPC::eBloodImpactMaterial, material);
            }
            TAG_NAM0 | TAG_NAM1 | TAG_NAM2 | TAG_NAM3 => {
                if !logged_face_texture {
                    let file_name = typed_call!(
                        crate::scene::FAMILY,
                        0x0089_1170,
                        crate::scene::frame::member_at_20(e, crate::word_as(file))
                    )
                    .into_ret()
                    .u32();
                    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                    let name = e.vcall(base, VSLOT_GET_FORM_NAME, &args![]).u32();
                    e.call(
                        LOG_MESSAGE,
                        &args![MESSAGE_FACE_TEXTURE_FOUND, name, form_id, file_name],
                    );
                    logged_face_texture = true;
                }
            }
            TAG_NAM9 | TAG_HCLR => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_27f0,
                    crate::forms::operations::tes_file_get_chunk_data(
                        e,
                        crate::word_as(file),
                        crate::word_as(base + 0x1d8)
                    )
                );
            }
            TAG_NAM6 => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_27f0,
                    crate::forms::operations::tes_file_get_chunk_data(
                        e,
                        crate::word_as(file),
                        crate::word_as(base + 0x1f4)
                    )
                );
            }
            TAG_NAM7 => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_27f0,
                    crate::forms::operations::tes_file_get_chunk_data(
                        e,
                        crate::word_as(file),
                        crate::word_as(base + 0x1f8)
                    )
                );
            }
            TAG_FGGS | TAG_FGGA | TAG_FGTS => {
                let (matrix_row, matrix_column) = match tag {
                    TAG_FGGS => (0, 0),
                    TAG_FGGA => (0, 1),
                    _ => (1, 0),
                };
                load_face_gen_coordinate(e, this, file, matrix_row, matrix_column);
            }
            TAG_DSTD | TAG_DEST => {
                let component = component_of(base, COMPONENT_DESTRUCTIBLE);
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
            TAG_PKID => {
                let package = chunk_word(e, file_addr);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_f500,
                    crate::forms::ai_form::add_package(
                        e,
                        crate::word_as(base + COMPONENT_AI_FORM),
                        crate::word_as(package)
                    )
                );
            }
            TAG_COED | TAG_CNTO => load_container_chunk(e, this, file),
            TAG_EDID => {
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
                    e.vcall(base, VSLOT_SET_EDITOR_ID, &args![text]);
                });
            }
            TAG_OBND => {
                e.vcall(base, VSLOT_LOAD_OBJECT_BOUND, &args![file]);
            }
            TAG_FULL => {
                let component = component_of(base, COMPONENT_FULL_NAME);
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
            TAG_MODL | TAG_MODT => {
                let component = component_of(base, COMPONENT_MODEL);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_92d0,
                    crate::forms::models::load_model(
                        e,
                        crate::word_as(component),
                        crate::word_as(file)
                    )
                );
            }
            TAG_SCRI => {
                let script = chunk_word(e, file_addr);
                typed_call!(
                    crate::ai::FAMILY,
                    0x006e_cd40,
                    crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                        e,
                        crate::word_as(base + COMPONENT_SCRIPTABLE),
                        crate::word_as(script)
                    )
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_cd90,
                    crate::forms::inventory_updates::tes_scriptable_form_init_item(
                        e,
                        crate::word_as(base + COMPONENT_SCRIPTABLE),
                        crate::word_as(this)
                    )
                );
            }
            TAG_VTCK => {
                let voice = chunk_word(e, file_addr);
                e.mem.set_u32(base + 0x50, voice);
            }
            TAG_EITM => {
                let spell = chunk_word(e, file_addr);
                typed_call!(
                    crate::ai::FAMILY,
                    0x006e_cd40,
                    crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                        e,
                        crate::word_as(base + COMPONENT_TOUCH_SPELL),
                        crate::word_as(spell)
                    )
                );
            }
            TAG_AIDT => load_ai_data_chunk(e, this, file),
            TAG_ACBS => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(base + 0x34),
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
                        crate::forms::FAMILY,
                        0x0047_cb90,
                        crate::forms::actor_base_data::swap_data(e, crate::word_as(base + 0x34))
                    );
                }
                if typed_call!(
                    crate::magic::FAMILY,
                    0x0040_3570,
                    crate::magic::alchemy_item::form_version(e, crate::word_as(file))
                )
                .into_ret()
                .u16()
                    < 8
                {
                    e.mem.set_u16(base + 0x4a, 0);
                }
                e.mem.set_u16(base + 0x3a, 0);
            }
            TAG_SPLO => {
                let spell = chunk_word(e, file_addr);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_d290,
                    crate::forms::file_records::tes_spell_list_add_spell_ov3(
                        e,
                        crate::word_as(base + COMPONENT_SPELL_LIST),
                        crate::word_as(spell)
                    )
                );
            }
            TAG_EAMT => {
                let animation = chunk_u16(e, file_addr);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_3170,
                    crate::forms::fields::tesenchantableform_write_u16_at_8(
                        e,
                        crate::word_as(base + COMPONENT_TOUCH_SPELL),
                        crate::word_as(animation as u32)
                    )
                );
            }
            TAG_TPLT => {
                let template = chunk_word(e, file_addr);
                e.mem.set_u32(base + 0x54, template);
            }
            TAG_INAM => {
                let item = chunk_word(e, file_addr);
                e.mem.set_u32(base + 0x4c, item);
            }
            TAG_SNAM => {
                e.with_stack(8, |e, entry| {
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_3d30,
                        crate::crt::mem::memset_wrapper(
                            e,
                            crate::word_as(entry),
                            crate::word_as(0u32),
                            crate::word_as(8u32)
                        )
                    );
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(entry),
                            crate::word_as(8u32)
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
                            0x0050_3210,
                            crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(entry))
                        );
                    }
                    let faction = e.mem.u32(entry.addr());
                    let rank = e.mem.u8(entry.addr() + 4);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_d800,
                        crate::forms::actor_base_data::set_faction_rank(
                            e,
                            crate::word_as(base + COMPONENT_ACTOR_BASE_DATA),
                            crate::word_as(faction),
                            crate::word_as(rank as u32)
                        )
                    );
                });
            }
            TAG_RNAM => {
                let race = chunk_word(e, file_addr);
                typed_call!(
                    crate::ai::FAMILY,
                    0x006e_cd40,
                    crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                        e,
                        crate::word_as(base + COMPONENT_RACE),
                        crate::word_as(race)
                    )
                );
            }
            TAG_KFFZ => {
                let component = component_of(base, COMPONENT_ANIMATION);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_faa0,
                    crate::forms::animation::load_names(
                        e,
                        crate::word_as(base + COMPONENT_ANIMATION),
                        crate::word_as(component),
                        crate::word_as(file)
                    )
                );
            }
            TAG_DNAM => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(base + 0x114),
                        crate::word_as(0x1cu32)
                    )
                );
            }
            TAG_ENAM => {
                let (eyes, id) = lookup_chunk_form(e, file, TYPE_TES_EYES);
                if eyes.is_null() {
                    log_missing_form(e, this, MESSAGE_NO_EYES, id);
                } else {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0060_3200,
                        crate::forms::records::set_tesnpc_p_eye_color(
                            e,
                            crate::word_as(this),
                            crate::word_as(eyes)
                        )
                    );
                }
            }
            TAG_FNAM => {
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
                    >= 2
                {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2840,
                        crate::forms::operations::tes_file_get_chunk_data_ov2(
                            e,
                            crate::word_as(file),
                            crate::word_as(base + 0x1d0)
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
                            crate::magic::FAMILY,
                            0x0040_7a90,
                            crate::magic::effect_setting::swap_half(
                                e,
                                crate::word_as(base + 0x1d0),
                                crate::word_as(0u32)
                            )
                        );
                    }
                }
            }
            TAG_HNAM => {
                let (hair, id) = lookup_chunk_form(e, file, TYPE_TES_HAIR);
                if hair.is_null() {
                    log_missing_form(e, this, MESSAGE_NO_HAIR, id);
                } else {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0060_31e0,
                        crate::forms::records::set_tesnpc_p_hair(
                            e,
                            crate::word_as(this),
                            crate::word_as(hair)
                        )
                    );
                }
            }
            TAG_LNAM => {
                let length = e.with_stack(4, |e, slot| {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_27f0,
                        crate::forms::operations::tes_file_get_chunk_data(
                            e,
                            crate::word_as(file),
                            crate::word_as(slot)
                        )
                    );
                    e.mem.f32(slot.addr())
                });
                let zero: f64 = e.global(ZERO_DOUBLE);
                let one: f64 = e.global(ONE_DOUBLE);
                let mut length = length;
                if (length as f64) < zero {
                    length = 0.0;
                }
                if (length as f64) > one {
                    length = 1.0;
                }
                typed_call!(
                    crate::forms::FAMILY,
                    0x0060_1c10,
                    crate::forms::records::set_tesnpc_f_hair_length(
                        e,
                        crate::word_as(this),
                        crate::word_as(length)
                    )
                );
            }
            TAG_PNAM => {
                let (part, id) = lookup_chunk_form(e, file, TYPE_BGS_HEAD_PART);
                if part.is_null() {
                    log_missing_form(e, this, MESSAGE_NO_HEAD_PART, id);
                } else {
                    let list = typed_call!(
                        crate::forms::FAMILY,
                        0x0060_2170,
                        crate::forms::unplaced_a_006::member_at_1dc(e, crate::word_as(this))
                    )
                    .into_ret()
                    .u32();
                    e.with_stack(4, |e, slot| {
                        e.mem.set_u32(slot.addr(), part.addr());
                        typed_call!(
                            crate::forms::FAMILY,
                            0x005a_e3d0,
                            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                                e,
                                crate::word_as(list),
                                crate::word_as(slot)
                            )
                        );
                    });
                }
            }
            TAG_ZNAM => {
                let style = chunk_word(e, file_addr);
                e.vcall(base, VSLOT_SET_COMBAT_STYLE, &args![style]);
            }
            _ => {}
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

    if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this)) == PLAYER_BASE_FORM_ID {
        let player = e.global::<u32>(PLAYER_SINGLETON);
        if player != 0 && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player)) == 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5690,
                crate::cell_refs::operations::tes_object_refr_set_object_reference(
                    e,
                    crate::word_as(player),
                    crate::word_as(this)
                )
            );
        }
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x008f_21d0,
        crate::ai::fields::highprocess_read_u16_at_12(
            e,
            crate::word_as(base + COMPONENT_ACTOR_BASE_DATA)
        )
    )
    .into_ret()
    .u16()
        == 0
    {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        let name = e.vcall(base, VSLOT_GET_FORM_NAME, &args![]).u32();
        e.call(LOG_MESSAGE, &args![MESSAGE_SPEED_ZERO, name, form_id]);
    }
    true
}

/// The `double` `1.0`.
const ONE_DOUBLE: u32 = 0x0101_2070;

/// Reads the current chunk as one word (`TESFile::GetChunkData`).
fn chunk_word(e: &mut Engine, file: u32) -> u32 {
    e.with_stack(4, |e, slot| {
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

/// Reads the current chunk as a 16-bit value (`GetChunkData_ov2`).
fn chunk_u16(e: &mut Engine, file: u32) -> u16 {
    e.with_stack(4, |e, slot| {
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
    })
}

/// The chunk handlers `HNAM`, `ENAM` and `PNAM` share: read the form id,
/// fix it up for the plugin load order (`AddCompileIndex`), look the form
/// up and cast it from `TESForm` to `target`. Returns the form (null when it
/// does not exist or has another type) and the fixed-up id.
fn lookup_chunk_form(e: &mut Engine, file: Ptr, target: u32) -> (Ptr, u32) {
    let (form, id) = e.with_stack(4, |e, slot| {
        typed_call!(
            crate::forms::FAMILY,
            0x0047_27f0,
            crate::forms::operations::tes_file_get_chunk_data(
                e,
                crate::word_as(file),
                crate::word_as(slot)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(slot), crate::word_as(file))
        );
        let id = e.mem.u32(slot.addr());
        (
            typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            )
            .into_ret()
            .u32(),
            id,
        )
    });
    let cast = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(target),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .ptr();
    (cast, id)
}

/// Logs that a form named by a chunk was not found: `format` takes the form
/// id, the NPC name and the NPC form id.
fn log_missing_form(e: &mut Engine, this: Ptr<TESNPC>, format: u32, id: u32) {
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let name = e.vcall(this.addr(), VSLOT_GET_FORM_NAME, &args![]).u32();
    e.call(LOG_MESSAGE, &args![format, id, name, form_id]);
}

/// The `DATA` chunk: its size beyond the form's own header (`00486620`) is
/// the size of the NPC data. Nothing beyond the header means no NPC data
/// (only the header is loaded); `0x1c` or `0xe` (half the size) is accepted
/// silently, anything else is logged; then the data is loaded into the
/// `NPC_DATA` at `+0x114`.
fn load_data_chunk(e: &mut Engine, this: Ptr<TESNPC>, file: Ptr) {
    let size = typed_call!(
        crate::forms::FAMILY,
        0x0040_1660,
        crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
    )
    .into_ret()
    .u32();
    let header = typed_call!(
        crate::forms::FAMILY,
        0x0048_6620,
        crate::forms::tesform::components_data_size(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    let data_size = size.wrapping_sub(header);
    if data_size == 0 {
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
        return;
    }
    if data_size != 0x1c && data_size.wrapping_shl(1) != 0x1c {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
        let name = e.vcall(this.addr(), VSLOT_GET_FORM_NAME, &args![]).u32();
        e.call(
            LOG_MESSAGE,
            &args![MESSAGE_INVALID_DATA_FORMAT, name, form_id],
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_61f0,
        crate::forms::tesform::load_data(
            e,
            crate::word_as(this),
            crate::word_as(file),
            crate::word_as(this.addr() + 0x114),
            crate::word_as(data_size & 0xffff)
        )
    );
}

/// A face-gen coordinate chunk: `size / 4` floats read into the matrix
/// `[row][column]` of the race coordinate (resized first), byte-swapped
/// when the file needs it.
fn load_face_gen_coordinate(e: &mut Engine, this: Ptr<TESNPC>, file: Ptr, row: u32, column: u32) {
    let size = typed_call!(
        crate::forms::FAMILY,
        0x0040_1660,
        crate::forms::records::get_tes_file_m_actual_chunk_size(e, crate::word_as(file))
    )
    .into_ret()
    .u32();
    let count = size >> 2;
    let matrix = this.addr() + 0x134 + row * 0x40 + column * 0x20;
    typed_call!(
        crate::forms::FAMILY,
        0x0060_b340,
        crate::forms::operations::tesnpc_update_nrows(
            e,
            crate::word_as(matrix),
            crate::word_as(count),
            crate::word_as(1u32)
        )
    );
    e.with_stack(size.max(1), |e, buffer| {
        let data = buffer.addr();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(buffer),
                crate::word_as(0u32),
                crate::word_as(size)
            )
        );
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
        for index in 0..count {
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
                    crate::crt::FAMILY,
                    0x0040_1080,
                    crate::crt::game_wrappers::swap_word_in_place(
                        e,
                        crate::word_as(data + index * 4),
                        crate::word_as(0u32)
                    )
                );
            }
            let element = e.with_stack(0x10, |e, iterator| {
                let at = typed_call!(
                    crate::forms::FAMILY,
                    0x0060_b370,
                    crate::forms::methods::tesnpc_construct(
                        e,
                        crate::word_as(matrix),
                        crate::word_as(iterator),
                        crate::word_as(index)
                    )
                )
                .addr();
                typed_call!(
                    crate::env::FAMILY,
                    0x0062_9ab0,
                    crate::env::loadedareabound::fn_00629ab0(
                        e,
                        crate::word_as(at),
                        crate::word_as(0u32)
                    )
                )
                .addr()
            });
            let value = e.mem.f32(data + index * 4);
            e.mem.set_f32(element, value);
        }
    });
}

/// The `CNTO` and `COED` chunks: a `CNTO` (8 bytes: item and count) adds a
/// container entry and remembers it in the global `011cb7d8`; the `COED`
/// that follows creates the entry's extra data (`0xc` bytes) and loads it
/// from the chunk, then forgets the entry.
fn load_container_chunk(e: &mut Engine, this: Ptr<TESNPC>, file: Ptr) {
    let chunk = typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
    )
    .into_ret()
    .u32();
    if chunk == TAG_COED {
        let entry = e.global::<u32>(CONTAINER_ITEM_BEING_LOADED);
        if entry != 0 {
            let memory = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
            )
            .into_ret()
            .u32();
            let extra = if memory != 0 {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0040_e690,
                    crate::forms::container_item_extra::construct(e, crate::word_as(memory))
                )
                .into_ret()
                .u32()
            } else {
                0
            };
            e.mem.set_u32(entry + 8, extra);
            typed_call!(
                crate::forms::FAMILY,
                0x0040_e780,
                crate::forms::container_item_extra::load(
                    e,
                    crate::word_as(extra),
                    crate::word_as(file)
                )
            );
            e.set_global(CONTAINER_ITEM_BEING_LOADED, 0u32);
        }
    } else if chunk == TAG_CNTO {
        e.with_stack(8, |e, buffer| {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(0u32),
                    crate::word_as(8u32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0047_2890,
                crate::forms::plugin_loading::read_sized_chunk(
                    e,
                    crate::word_as(file),
                    crate::word_as(buffer),
                    crate::word_as(8u32)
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
                    0x0046_2230,
                    crate::forms::lifecycle::tesdatahandler_invoke_swap_word(
                        e,
                        crate::word_as(buffer)
                    )
                );
            }
            let item = typed_call!(
                crate::forms::FAMILY,
                0x0048_17f0,
                crate::forms::actor_inventory::add_record_item(
                    e,
                    crate::word_as(this.addr() + COMPONENT_CONTAINER),
                    crate::word_as(buffer)
                )
            )
            .addr();
            e.set_global(CONTAINER_ITEM_BEING_LOADED, item);
        });
    }
}

/// The `AIDT` chunk: `0x14` bytes of AI data (byte-swapped when the file
/// needs it). Files of version below 4 get their first byte raised by one
/// when it is above 1; below 6 the first byte is split into itself and the
/// byte at `+0xe`; below 7 the second byte is mirrored (`4 - value`).
fn load_ai_data_chunk(e: &mut Engine, this: Ptr<TESNPC>, file: Ptr) {
    e.with_stack(0x14, |e, buffer| {
        let data = buffer.addr();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(buffer),
                crate::word_as(0u32),
                crate::word_as(0x14u32)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0047_2890,
            crate::forms::plugin_loading::read_sized_chunk(
                e,
                crate::word_as(file),
                crate::word_as(buffer),
                crate::word_as(0x14u32)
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
            typed_call!(
                crate::forms::FAMILY,
                0x0050_3240,
                crate::forms::unplaced_a_004::ammo_swap_dat2(e, crate::word_as(buffer))
            );
        }
        if typed_call!(
            crate::magic::FAMILY,
            0x0040_3570,
            crate::magic::alchemy_item::form_version(e, crate::word_as(file))
        )
        .into_ret()
        .u16()
            < 4
            && e.mem.u8(data) > 1
        {
            let first = e.mem.u8(data).wrapping_add(1);
            e.mem.set_u8(data, first);
        }
        if typed_call!(
            crate::magic::FAMILY,
            0x0040_3570,
            crate::magic::alchemy_item::form_version(e, crate::word_as(file))
        )
        .into_ret()
        .u16()
            < 6
        {
            match e.mem.u8(data) {
                0 => e.mem.set_u8(data + 0xe, 0),
                1 => {
                    e.mem.set_u8(data, 0);
                    e.mem.set_u8(data + 0xe, 1);
                }
                2 => {
                    e.mem.set_u8(data, 1);
                    e.mem.set_u8(data + 0xe, 1);
                }
                3 => {
                    e.mem.set_u8(data, 1);
                    e.mem.set_u8(data + 0xe, 2);
                }
                4 => {
                    e.mem.set_u8(data, 2);
                    e.mem.set_u8(data + 0xe, 2);
                }
                5 => {
                    e.mem.set_u8(data, 3);
                    e.mem.set_u8(data + 0xe, 0);
                }
                _ => {}
            }
        }
        if typed_call!(
            crate::magic::FAMILY,
            0x0040_3570,
            crate::magic::alchemy_item::form_version(e, crate::word_as(file))
        )
        .into_ret()
        .u16()
            < 7
        {
            let second = 4u8.wrapping_sub(e.mem.u8(data + 1));
            e.mem.set_u8(data + 1, second);
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0047_f0b0,
            crate::forms::ai_form::load_data(
                e,
                crate::word_as(this.addr() + COMPONENT_AI_FORM),
                crate::word_as(buffer)
            )
        );
    });
}

// ---------------------------------------------------------------------------
// Session 2 (b0016): from `ReplaceRefModel` (00605d70) to the end of the
// block at 0060b1f0. The functions that read or write the change-flag
// buffers of the save/load code share the helper below.

/// `TESObjectREFR` (RTTI type descriptor), the source type of the actor casts.
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// `Actor` (RTTI type descriptor).
const TYPE_ACTOR: u32 = 0x0118_46d4;

/// `MiddleHighProcess::GetSavedAcquireObject`-style getter (`008d8520`): the
/// process of an actor.
fn process_of(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

// Typed from 00606540
/// Rebuilds the model of an actor (`actor`) with its biped (`biped`). Unless
/// `force` is set, it stops when any of the 20 entries of the biped's part table
/// (`fn_00606800`, entries `0x10` bytes apart) is in use. Then, in this order: the
/// race and sex go to the biped (`004ab250`); the actor's process gets virtual
/// `0x468(1)` unless the extra data `0042e8c0` has an entry (`00441420`) with the
/// first byte 0 and the second not; when the actor has no 3D yet or `force` is
/// set, the default worn items are equipped (`fn_006047c0`) if `005f1590` or
/// `force` allow it and the player's base form being this NPC has nothing worn;
/// `fn_00606820` loads the head unless `004abfa0` says not to; `tesnpc_init_worn`
/// equips the inventory; and `fn_006062e0` runs unless the biped is the player's
/// first-person one (`00950b00(player, 1)`).
///
/// Two seams (ADR-0016) for JIP LN NVSE's LockEquipment hook, which re-equips differently when
/// `fn_006047c0` is called from here while this call came from the `SetCombatStyle` command (its
/// hook reads the return addresses): at the entry (`0x606540`, the command's mark at `0x5CD736`
/// taken: this call is the one it made), and, for such a call only, around the call of
/// `fn_006047c0` (`0x60678F`, marked by a guard). While the hook has no user: one load.
pub fn fn_00606540(e: &mut Engine, this: Ptr<TESNPC>, actor: Ptr, biped: Ptr, force: u8) {
    let from_combat_style = e.hook_users(engine_core::extend::Hook::LockEquipment) != 0
        && e.take_caller_mark(0x005c_d736);
    if !biped.is_null() {
        if force == 0 {
            for index in 0..0x14u32 {
                let table = typed_call!(
                    crate::forms::FAMILY,
                    0x0060_6800,
                    crate::forms::fields::tesnpc_member_address_at_16c(e, crate::word_as(biped))
                )
                .into_ret()
                .u32();
                if e.mem.u32(table + index * 0x10) != 0 {
                    return;
                }
            }
        }
        let female = e.get(this, TESNPC::iActorBaseFlags) & 1 != 0;
        let race = typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, this.addr() + COMPONENT_RACE)
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_b250,
            crate::cell_refs::biped_anim::fn_004ab250(
                e,
                crate::word_as(biped),
                crate::word_as(race),
                crate::word_as(female)
            )
        );
    }
    let cast = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(actor),
            crate::word_as(0u32),
            crate::word_as(TYPE_TES_OBJECT_REFR),
            crate::word_as(TYPE_ACTOR),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    if cast != 0 && process_of(e, cast) != 0 {
        let mut notify = true;
        let owner = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(cast)
            )
        )
        .into_ret()
        .u32();
        let extra = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_e8c0,
            crate::extra_data::more_setters::dismemberment(e, crate::word_as(owner))
        )
        .into_ret()
        .u32();
        if extra != 0
            && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, extra + 0x20)) != 0
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_1420,
                crate::cell_refs::methods::modelloader_query_array_element_address(
                    e,
                    crate::word_as(extra),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32()
                != 0
        {
            let mut index = 0u32;
            while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, extra + 0x20)) {
                let flags = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_1420,
                    crate::cell_refs::methods::modelloader_query_array_element_address(
                        e,
                        crate::word_as(extra),
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u32();
                if e.mem.u8(flags) == 0 && e.mem.u8(flags + 1) != 0 {
                    notify = false;
                }
                index += 1;
            }
        }
        if notify {
            let process = process_of(e, cast);
            e.vcall(process, 0x468, &args![1u32]);
        }
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
    )
    .addr()
        == 0
        || force != 0
    {
        let mut equip = typed_call!(
            crate::forms::FAMILY,
            0x005f_1590,
            crate::forms::actor_base::should_run_init_default_worn(
                e,
                crate::word_as(this),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u8()
            | force;
        let player = e.global::<u32>(PLAYER_SINGLETON);
        let player_base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, player));
        if this.addr() == player_base {
            let changes = typed_call!(
                crate::forms::FAMILY,
                0x004b_f220,
                crate::forms::component_queries::inventory_changes_get_inventory_changes(
                    e,
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u32();
            if changes != 0 {
                for slot in 0..0x14i32 {
                    let worn = typed_call!(
                        crate::forms::FAMILY,
                        0x004c_8c10,
                        crate::forms::inventory_stacks::worn_item_at_slot(
                            e,
                            crate::word_as(changes),
                            crate::word_as(slot),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    if worn != 0 {
                        equip = 0;
                        if worn != 0 {
                            typed_call!(crate::cell_refs::FAMILY, 0x0044_59e0, crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_12(e, crate::word_as(worn), crate::word_as(1u32)));
                        }
                        break;
                    }
                }
            }
        }
        if equip != 0 {
            let mut weapon_out = true;
            let package = typed_call!(
                crate::ai_queries::FAMILY,
                0x0093_44a0,
                crate::ai_queries::queries::current_package(e, crate::word_as(cast))
            )
            .into_ret()
            .u32();
            if package != 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_1b00,
                    crate::cell_refs::fields::modelloader_test_bit_21_at_1c(
                        e,
                        crate::word_as(package)
                    )
                )
                .into_ret()
                .bool()
            {
                weapon_out = false;
            }
            let mark = if from_combat_style {
                Some(e.mark_caller(engine_core::extend::Hook::LockEquipment, 0x0060_678f))
            } else {
                None
            };
            e.call(0x0060_47c0, &args![this, actor, 1, weapon_out, 0, false]);
            drop(mark);
        }
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_bfa0,
        crate::cell_refs::components::bipedanim_test_setting_pair_first(e)
    )
    .into_ret()
    .u8()
        == 0
    {
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0060_6820,
                crate::forms::actor_inventory::tesnpc_linear_face_gen_head_load(
                    e,
                    crate::word_as(this),
                    crate::word_as(actor),
                    crate::word_as(biped)
                )
            );
        };
    }
    {
        typed_call!(
            crate::forms::FAMILY,
            0x0060_6050,
            crate::forms::actor_inventory::tesnpc_init_worn(
                e,
                crate::word_as(this),
                crate::word_as(actor),
                crate::word_as(biped)
            )
        );
    };
    let mut recolour = true;
    let player = e.global::<u32>(PLAYER_SINGLETON);
    if biped.addr()
        == typed_call!(
            crate::ai::FAMILY,
            0x0095_0b00,
            crate::ai::methods::player_character_get_biped(
                e,
                crate::word_as(player),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32()
    {
        recolour = false;
    }
    if recolour {
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0060_62e0,
                crate::forms::actor_inventory::update_face_visibility(
                    e,
                    crate::word_as(this),
                    crate::word_as(actor),
                    crate::word_as(Ptr::<()>::NULL)
                )
            );
        };
    }
}
/// Overload-selection tag function (`0065e750`): returns an uninitialised byte.
const OVERLOAD_TAG: u32 = 0x0065_e750;
/// Returns its first argument (`0065fd70`).
const RETURN_FIRST_ARGUMENT: u32 = 0x0065_fd70;
/// `_Copy_backward(first, last, destinationEnd, ...)` (`0060c290`).
const COPY_BACKWARD: u32 = 0x0060_c290;

/// Runs `body` with `words` stored one after the other in game memory (the
/// exe's wrappers take the address of their own arguments); `extra` more
/// zeroed bytes follow for locals. The closure receives the address of the
/// first word.
fn with_argument_words<R>(
    e: &mut Engine,
    words: &[u32],
    extra: u32,
    body: impl FnOnce(&mut Engine, u32) -> R,
) -> R {
    e.with_stack(words.len() as u32 * 4 + extra, |e, block| {
        let base = block.addr();
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(base + 4 * i as u32, *word);
        }
        for i in 0..extra {
            e.mem.set_u8(base + words.len() as u32 * 4 + i, 0);
        }
        body(e, base)
    })
}

/// `*mut (element pointers)` read through the exe's `0065fe40` wrapper.
fn unwrap_iterator(e: &mut Engine, pointer_to_word: u32) -> u32 {
    typed_call!(
        crate::facegen::FAMILY,
        0x0065_fe40,
        crate::facegen::vectors::unwrap(e, crate::word_as(pointer_to_word))
    )
    .into_ret()
    .u32()
}

/// The overload tag byte the exe's `0065e750` returns.
fn overload_tag(e: &mut Engine, pointers: &[u32]) -> u32 {
    e.call(OVERLOAD_TAG, pointers).u32() & 0xff
}

// Typed from 0060bb70
/// `fill(first, last, &value)` with unchecked iterators: unwraps both ends
/// (`0065fe40`) and runs `fn_0060be50`.
pub fn fn_0060bb70(e: &mut Engine, first: u32, last: u32, value: u32) {
    with_argument_words(e, &[first, last], 0, |e, words| {
        let last_unwrapped = unwrap_iterator(e, words + 4);
        let first_unwrapped = unwrap_iterator(e, words);
        e.inline_helper()
            .call(0x0060_be50, &args![first_unwrapped, last_unwrapped, value]);
    });
}

// Typed from 0060bba0
/// `copy_backward(first, last, destinationEnd)` with unchecked iterators:
/// picks the overload tag (`0065e750`, `0065fd70`), unwraps both ends and runs
/// `fn_0060be80`.
pub fn fn_0060bba0(e: &mut Engine, first: u32, last: u32, destination_end: u32) {
    with_argument_words(e, &[first, last, destination_end], 4, |e, words| {
        let tag = overload_tag(e, &[words + 8]);
        let local = e
            .call(
                RETURN_FIRST_ARGUMENT,
                &args![words + 12, words, words + 8, tag, 0u32],
            )
            .u32();
        let local_tag = u32::from(e.mem.u8(local));
        let last_unwrapped = unwrap_iterator(e, words + 4);
        let first_unwrapped = unwrap_iterator(e, words);
        typed_call!(
            crate::forms::FAMILY,
            0x0060_be80,
            crate::forms::npc::fn_0060be80(
                e,
                crate::word_as(first_unwrapped),
                crate::word_as(last_unwrapped),
                crate::word_as(destination_end),
                crate::word_as(local_tag),
                crate::word_as(tag),
                crate::word_as(0)
            )
        );
    });
}

// Typed from 0060bc10
/// `_Uninitialized_fill_n(first, count, &value, allocator)`: takes the overload
/// tag (`0065e750`) and runs `fn_0060bed0`.
pub fn fn_0060bc10(e: &mut Engine, first: u32, count: u32, value: u32, allocator: u32) {
    with_argument_words(e, &[first], 0, |e, words| {
        let tag = overload_tag(e, &[words, words]);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0060_bed0,
            crate::dispatch::forward::tesnpc_forward_uninitialized_fill(
                e,
                crate::word_as(first),
                crate::word_as(count),
                crate::word_as(value),
                crate::word_as(allocator),
                crate::word_as(tag),
                crate::word_as(0u32)
            )
        );
    });
}

// Typed from 0060be00
/// `_Uninitialized_copy(first, last, destination, allocator)` with unchecked
/// iterators: takes the overload tag (`0065e750`), unwraps both ends and runs
/// `0060c270`; returns its result (the end of the copy).
pub fn fn_0060be00(e: &mut Engine, first: u32, last: u32, destination: u32, allocator: u32) -> u32 {
    with_argument_words(e, &[first, last, destination], 0, |e, words| {
        let tag = overload_tag(e, &[words + 8]);
        let last_unwrapped = unwrap_iterator(e, words + 4);
        let first_unwrapped = unwrap_iterator(e, words);
        typed_call!(
            crate::scripts::FAMILY,
            0x0060_c270,
            crate::scripts::quest::fn_0060c270(
                e,
                crate::word_as(first_unwrapped),
                crate::word_as(last_unwrapped),
                crate::word_as(destination),
                crate::word_as(allocator),
                crate::word_as(tag),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32()
    })
}

// Typed from 0060be80
/// `_Copy_backward(first, last, destinationEnd, ...)` with unchecked iterators:
/// takes the overload tag (`0065e750(&first, &destinationEnd)`) and runs
/// `0060c290`. `tag_byte` is read as a byte; the last two words are never read.
pub fn fn_0060be80(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination_end: u32,
    tag_byte: u32,
    _unused_5: u32,
    _unused_6: u32,
) {
    with_argument_words(e, &[first, last, destination_end], 0, |e, words| {
        let tag = overload_tag(e, &[words, words + 8]);
        engine_core::typed_call!(crate::scripts::FAMILY, 0x0060_c290, crate::scripts::quest::fn_0060c290(e, crate::word_as(first), crate::word_as(last), crate::word_as(destination_end)); words first, last, destination_end ; unused tag_byte & 0xff, tag, 0u32);
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0060_2190, tesnpc_load(Ptr<TESNPC>, Ptr) -> bool),
        entry!(0x0060_3880, tesnpc_compare(Ptr<TESNPC>, Ptr) -> bool),
        entry!(
            0x0060_4310,
            tesnpc_get_head_part_mod_texture_file_name(Ptr<TESNPC>, i32, Ptr, u32) -> bool
        ),
        entry!(0x0060_6540, fn_00606540(Ptr<TESNPC>, Ptr, Ptr, u8)),
        entry!(0x0060_bb70, fn_0060bb70(u32, u32, u32)),
        entry!(0x0060_bba0, fn_0060bba0(u32, u32, u32)),
        entry!(0x0060_bc10, fn_0060bc10(u32, u32, u32, u32)),
        entry!(0x0060_be00, fn_0060be00(u32, u32, u32, u32) -> u32),
        entry!(0x0060_be80, fn_0060be80(u32, u32, u32, u32, u32, u32)),
    ]
}
