use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `MiddleHighProcess` (Xbox PDB), 0x25C bytes (base classes
    /// `MiddleLowProcess`, `LowProcess`, `BaseProcess`): the fields this
    /// unit uses, at the offsets the PC code reads.
    pub struct MiddleHighProcess: 0x25c {
        /// `LowProcess::pTarget` (Xbox PDB): `TESObjectREFR*`.
        0x040 pTarget: Ptr,
        /// `fRadiationDelta` (Xbox PDB).
        0x234 fRadiationDelta: f32,
    }
}

/// `operator new` (cdecl, the size).
pub(crate) const ALLOCATE: u32 = 0x0040_1000;
/// A form's type byte (`TESForm` +0x04), `(form)`.
pub(crate) const FORM_TYPE: u32 = 0x0040_1170;
/// The `ModelLoader` singleton pointer (`this` of
/// `ModelLoader::BuildKFFileList`).
pub(crate) const MODEL_LOADER: u32 = 0x011c_3b3c;
/// A `BSSimpleList`'s scalar deleting destructor `(list, 1)` (also used
/// on the KF file list).
pub(crate) const LIST_DELETE: u32 = 0x0047_02f0;
/// `Animation::GroupLoaded` (Xbox PDB), `(animation, group)`.
pub(crate) const ANIMATION_GROUP_LOADED: u32 = 0x0049_4710;
/// `BGSSaveGameBuffer::SaveFormID_ov2` (Xbox PDB), `(buffer, form, 0)`.
pub(crate) const SAVE_FORM_ID: u32 = 0x0086_5df0;
/// Writes bytes to the save buffer `(buffer, data, size, 0)`.
pub(crate) const SAVE_DATA: u32 = 0x0086_5e50;
/// `BGSLoadGameBuffer::LoadFormID` (Xbox PDB), `(buffer)`.
pub(crate) const LOAD_FORM_ID: u32 = 0x0086_48a0;
/// Reads bytes from the load buffer `(buffer, data, size)`.
pub(crate) const LOAD_DATA: u32 = 0x0086_4980;
/// Looks a form up by its id (cdecl, `(id)`; tesform.cpp).
pub(crate) const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `__RTDynamicCast` (cdecl, `(object, 0, source type, target type, 0)`).
pub(crate) const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The RTTI type descriptor of `TESForm`.
pub(crate) const TYPE_TES_FORM: u32 = 0x0118_3028;
/// The RTTI type descriptor of `TESBoundObject`.
pub(crate) const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
/// `(reference)`: its extra data list (tesscriptfunctions.cpp).
pub(crate) const REFERENCE_EXTRA_LIST: u32 = 0x005d_43c0;
/// `ExtraDataList::GetContainerChanges` (Xbox PDB), `(list)`.
pub(crate) const GET_CONTAINER_CHANGES: u32 = 0x0041_8520;
/// Releases an `NiPointer` member `(pointer)`.
pub(crate) const POINTER_RELEASE: u32 = 0x0045_cec0;
/// The `TESDataHandler` singleton pointer.
pub(crate) const DATA_HANDLER: u32 = 0x011c_3f2c;
/// `(data handler)`: its byte at +0x61D.
pub(crate) const DATA_HANDLER_BYTE_61D: u32 = 0x0042_26e0;
/// The `BGSSaveLoadGame` singleton pointer (`BGSSaveLoadGame::Create`).
pub(crate) const SAVE_LOAD_GAME: u32 = 0x011d_df38;
/// `(save/load game)`: bit 1 of its word at +0x244.
pub(crate) const SAVE_LOAD_FLAG_2: u32 = 0x0042_ce10;
/// `TESObjectREFR::SetMarkerReserved` (Xbox PDB), `(reference, slot,
/// reserved)`.
pub(crate) const SET_MARKER_RESERVED: u32 = 0x0056_8150;
/// `(process)`: the word at +0x04 (the current package's first word,
/// through `00726070`; baseprocess.cpp).
pub(crate) const PROCESS_PACKAGE: u32 = 0x008d_0430;

pub(crate) fn word(e: &Engine, object: u32, offset: u32) -> u32 {
    e.mem.u32(object.wrapping_add(offset))
}
/// A `BSSimpleList`'s constructor `(list)` (playercharacter.cpp).
pub(crate) const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
/// Empties a `BSSimpleList` `(list)`.
pub(crate) const LIST_CLEAR: u32 = 0x0047_0470;
/// Removes a `BSSimpleList`'s head `(list)`.
pub(crate) const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
/// An `NiPointer` constructor `(pointer, value)`.
pub(crate) const POINTER_INIT: u32 = 0x0063_3c90;
/// An `NiPointer` assignment `(pointer, value)` (`0066b0d0`).
pub(crate) const POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// `FurnitureMark::SetHeading` (Xbox PDB), `(mark, heading)`.
pub(crate) const FURNITURE_MARK_SET_HEADING: u32 = 0x00c5_4550;
/// Stores a byte at +0x0E `(object, value)` (tesobjectrefr.cpp).
pub(crate) const SET_BYTE_E: u32 = 0x0056_8ab0;
/// Copies three words `(destination, source)` (combatgroup.cpp).
pub(crate) const COPY_POINT: u32 = 0x0098_ddd0;
/// The point `COPY_POINT` copies into the furniture marker.
pub(crate) const FURNITURE_MARK_ORIGIN: u32 = 0x011f_426c;
/// The `BSCloneReserver` pointer assignment `(pointer, value)`
/// (`0092c8b0`, this unit).
pub(crate) const CLONE_RESERVER_ASSIGN: u32 = 0x0092_c8b0;
/// -1.0, the initial `fPackageIdleTimer`.
pub(crate) const MINUS_ONE: u32 = 0x0101_2054;
/// The `TESSaveLoadGame` singleton pointer.
pub(crate) const TES_SAVE_LOAD_GAME: u32 = 0x011d_e45c;
/// Adds the value at `item` to a `BSSimpleList` `(list, item)`.
pub(crate) const LIST_ADD: u32 = 0x005a_e3d0;
/// `(process, flag)`: sets or clears flag 0x40 of the process
/// (`008d7e00`; lowprocess.cpp).
pub(crate) const SET_PROCESS_FLAG_40: u32 = 0x0090_ac20;
/// Whether a queued file has finished `(file)` (modelloader.cpp).
pub(crate) const QUEUED_FILE_DONE: u32 = 0x0043_caa0;
/// Removes the value at `item` from a `BSSimpleList` `(list, item)`
/// (highprocess.cpp).
pub(crate) const LIST_REMOVE: u32 = 0x0090_5330;
/// `"D:\_Fallout3\Platforms\Common\Code\Fallout\ai\MiddleHighProcess.cpp"`.
pub(crate) const SOURCE_FILE: u32 = 0x0108_98c0;
/// A package's type (the signed byte at +0x20), `(package)`.
pub(crate) const PACKAGE_TYPE: u32 = 0x0041_ca90;
/// `TESCreature::InitDefaultWorn` (Xbox PDB), `(creature, actor, a, b, 1)`.
pub(crate) const CREATURE_INIT_DEFAULT_WORN: u32 = 0x005f_9e00;
/// The player character singleton pointer.
pub(crate) const PLAYER: u32 = 0x011d_ea3c;
/// `ItemChange::HasModEffectActive_ov2` (Xbox PDB), `(item, effect)`.
pub(crate) const ITEM_CHANGE_MOD_EFFECT_ACTIVE: u32 = 0x004b_da70;
/// `(actor)`: the actor's byte at +0x70 (actor.cpp, through `0097f2f0`).
pub(crate) const ACTOR_BYTE_70: u32 = 0x008b_3b90;
/// `TESObjectREFR::IsFurniture` (Xbox PDB), `(reference)`.
pub(crate) const REFERENCE_IS_FURNITURE: u32 = 0x0056_8680;
/// Two form pointers `ProcessActivate` compares the target's base form
/// with.
pub(crate) const ACTIVATE_FORM_A: u32 = 0x011c_a248;
/// `(point, out, other)`: `out = point - other` (three floats).
pub(crate) const POINT_SUBTRACT: u32 = 0x0043_9ef0;
/// `Actor::IsPathingComplete` (Xbox PDB), `(actor)`.
pub(crate) const ACTOR_IS_PATHING_COMPLETE: u32 = 0x008b_3bb0;
/// `TESObjectREFR::GetWorldSpace` (Xbox PDB), `(reference)`.
pub(crate) const REFERENCE_GET_WORLD_SPACE: u32 = 0x0057_5d70;
/// The word at +0x40 of a reference (its cell), `(reference)`.
pub(crate) const REFERENCE_CELL: u32 = 0x008d_6f30;
/// `Calendar::GetHour` (Xbox PDB), `(calendar)`.
pub(crate) const CALENDAR_GET_HOUR: u32 = 0x0086_7da0;
/// The `Calendar` object (its address).
pub(crate) const CALENDAR: u32 = 0x011d_e7b8;
/// `ExtraDataList::GetPackageExtra` (Xbox PDB), `(list)`.
pub(crate) const GET_PACKAGE_EXTRA: u32 = 0x0041_cb10;
/// `(package, actor)`: the package's radius as an unsigned integer
/// (package.cpp).
pub(crate) const PACKAGE_RADIUS: u32 = 0x0067_6280;
/// The RTTI type descriptor of `TESObjectREFR`.
pub(crate) const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// The RTTI type descriptor of `Actor`.
pub(crate) const TYPE_ACTOR: u32 = 0x0118_46d4;
/// Bit 0 of a cell's byte at +0x24, `(cell)`.
pub(crate) const CELL_FLAG: u32 = 0x0042_5fd0;
/// `(setting)`: the address of a float game setting's value.
pub(crate) const FLOAT_SETTING_VALUE: u32 = 0x0040_3e20;
/// The word at +0x2C of a package (its location data), `(package)`.
pub(crate) const PACKAGE_LOCATION: u32 = 0x0055_b980;
/// `TESPackage::GetLocationCoord` (Xbox PDB), `(package, out, actor)`.
pub(crate) const PACKAGE_GET_LOCATION_COORD: u32 = 0x0067_5de0;
/// `TESPackage::GetLocationWorld` (Xbox PDB), `(package, actor)`.
pub(crate) const PACKAGE_GET_LOCATION_WORLD: u32 = 0x0067_5a50;
/// `TESPackage::GetLocationCell` (Xbox PDB), `(package, actor)`.
pub(crate) const PACKAGE_GET_LOCATION_CELL: u32 = 0x0067_5c20;
/// `MiddleHighProcess::ClearFurnitureMarker` (Xbox PDB, this unit),
/// `(process)`.
pub(crate) const CLEAR_FURNITURE_MARKER: u32 = 0x0092_c680;
/// `TESObjectREFR::GetDistanceFromReference` (Xbox PDB), `(reference,
/// other, 0, 0)` (`ST0`).
pub(crate) const REFERENCE_GET_DISTANCE_FROM_REFERENCE: u32 = 0x0057_23b0;
/// The word at +0x84 of a package, `(package)`.
pub(crate) const PACKAGE_WORD_84: u32 = 0x004f_d3c0;
/// The float at +0x0C of an object (`ST0`), `(object)`.
pub(crate) const FLOAT_C: u32 = 0x0084_d030;
/// The global time data whose +0x0C is the seconds passed this frame.
pub(crate) const GLOBAL_TIME_DATA: u32 = 0x011f_6394;
/// `TESPackage::GetPackageRadiusActorToLocation` (Xbox PDB), `(package,
/// actor, 0)` (`ST0`).
pub(crate) const PACKAGE_GET_RADIUS_TO_LOCATION: u32 = 0x0067_8670;
/// The RTTI type descriptor of `TESFurniture`.
pub(crate) const TYPE_TES_FURNITURE: u32 = 0x0118_a220;
/// A furniture marker's heading (its `u16` at +0x0C over 1000, `ST0`),
/// `(mark)`.
pub(crate) const MARK_HEADING: u32 = 0x0056_8650;
/// A furniture marker's byte at +0x0E, `(mark)`.
pub(crate) const MARK_BYTE_E: u32 = 0x0050_94b0;
/// `TESObjectREFR::GetScale` (Xbox PDB), `(reference)` (`ST0`).
pub(crate) const REFERENCE_GET_SCALE: u32 = 0x0056_7400;
/// `TESFurniture::GetMarkerTargetOffset` (Xbox PDB), `(furniture, out,
/// marker, scale)`.
pub(crate) const FURNITURE_GET_MARKER_TARGET_OFFSET: u32 = 0x0050_9920;
/// A rotation matrix from a heading, `(matrix, heading)`
/// (bgsdecalmanager.cpp).
pub(crate) const ROTATION_FROM_HEADING: u32 = 0x004a_0c90;
/// `out = matrix * point`, `(matrix, out, point)` (globalfunc.cpp).
pub(crate) const ROTATE_POINT: u32 = 0x004b_4500;
/// `TESObjectREFR::SetMarkerUsed` (Xbox PDB), `(reference, index, 1)`.
pub(crate) const REFERENCE_SET_MARKER_USED: u32 = 0x0056_8020;
/// `out = point + other`, `(point, out, other)`.
pub(crate) const POINT_ADD: u32 = 0x0043_9e90;
/// `(furniture, marker)`: a marker's angle (`ST0`).
pub(crate) const FURNITURE_MARKER_ANGLE: u32 = 0x0050_99c0;
/// `(mobile object, angle)`: its slot 0x2C4 with slot 0x2BC plus `angle`
/// (mobileobject.cpp).
pub(crate) const MOBILE_TURN_BY: u32 = 0x0093_1d30;
/// `Actor::GetFaceAnimationData` (Xbox PDB), `(actor)`.
pub(crate) const ACTOR_GET_FACE_ANIMATION_DATA: u32 = 0x008a_dcb0;
/// The address of a reference's +0x24, `(reference)`.
pub(crate) const REFERENCE_PLUS_24: u32 = 0x0043_0830;
/// The word at +0x18 of a package, `(package)`.
pub(crate) const PACKAGE_WORD_18: u32 = 0x0096_11e0;
/// The table of procedure tables (`011a3ff0[kind]` points at the
/// procedure values of one package kind, by procedure index).
pub(crate) const PROCEDURE_TABLES: u32 = 0x011a_3ff0;
/// `PatrolActorPackageData::GetCurrentReference` (Xbox PDB), `(data)`.
pub(crate) const PATROL_GET_CURRENT_REFERENCE: u32 = 0x009f_3390;
/// The `ProcessLists` object (its address).
pub(crate) const PROCESS_LISTS: u32 = 0x011e_0e80;
/// Stores the value at `item` as a list node's item when it is not null,
/// `(node, item)`.
pub(crate) const NODE_SET_ITEM: u32 = 0x0072_6c60;
/// The RTTI type descriptor of `MobileObject`.
pub(crate) const TYPE_MOBILE_OBJECT: u32 = 0x0118_4920;

// ---------------------------------------------------------------------
// Constants and helpers of this part.
// ---------------------------------------------------------------------

/// `TESSaveLoadGame::UseSaveGameBlocks` (Xbox PDB), `(save/load game)`.
const USE_SAVE_GAME_BLOCKS: u32 = 0x0086_2110;
/// Reads `size` bytes of the save into an address `(save/load game, data,
/// size)`.
const READ_BYTES: u32 = 0x0085_79e0;
/// `TESSaveLoadGame::LoadNumericID` (Xbox PDB) `(save/load game, out, 4)`.
const READ_NUMERIC_ID: u32 = 0x0085_7aa0;
/// Skips `count` bytes of the save `(save/load game, count)`.
const SKIP_BYTES: u32 = 0x0085_7bd0;
/// The save/load object's buffer position `(save/load game)`.
const BUFFER_POSITION: u32 = 0x0082_5c00;
/// The save format version byte `(save/load game)`.
const CURRENT_VERSION: u32 = 0x008d_f040;
/// `005b5e40`, cdecl with variable arguments: the SAVELOAD warnings.
const SAVELOAD_WARNING: u32 = 0x005b_5e40;
/// The block tag (`KOLB`) written before and checked after a block.
const BLOCK_TAG: u32 = 0x424c_4f4b;
/// `SAVELOAD: (LoadGame Buffer error) Block Header is incorrect ...` with
/// the record being loaded, and without one.
const BAD_HEADER_FORM_FORMAT: u32 = 0x0101_5718;
const BAD_HEADER_FORMAT: u32 = 0x0101_56a8;
/// `SAVELOAD: LoadGame Buffer overrun of %i bytes ...` and `underrun`, with
/// the record being loaded and without one.
const OVERRUN_FORM_FORMAT: u32 = 0x0101_5588;
const UNDERRUN_FORM_FORMAT: u32 = 0x0101_5500;
const OVERRUN_FORMAT: u32 = 0x0101_54a0;
const UNDERRUN_FORMAT: u32 = 0x0101_5440;
/// `MiddleLowProcess::LoadGame` (Xbox PDB), `(process, flags, flags, object)`.
const MIDDLE_LOW_LOAD_GAME: u32 = 0x0092_e730;
/// `LowProcess::InitLoadGame` (Xbox PDB), `(process, a, b, object)`.
const LOW_INIT_LOAD_GAME: u32 = 0x0091_0250;
/// `MagicItem::GetMagicItemByNumericID` (Xbox PDB), cdecl `(id)`.
const MAGIC_ITEM_BY_NUMERIC_ID: u32 = 0x0040_a250;
/// `MagicTarget::GetMagicTargetByNumericID` (Xbox PDB), cdecl `(id)`.
const MAGIC_TARGET_BY_NUMERIC_ID: u32 = 0x0082_5550;
/// activeeffect.cpp, cdecl `(effect list, actor)`: resolves the saved
/// effects' references after a load.
const ACTIVE_EFFECTS_INIT_LOAD: u32 = 0x0080_60e0;
/// activeeffect.cpp, cdecl `(effect list, actor)`: reads the saved
/// effects.
const ACTIVE_EFFECTS_LOAD: u32 = 0x0080_5d40;
/// `Actor::ReloadTargets` (Xbox PDB), `(actor, 0)`.
const ACTOR_RELOAD_TARGETS: u32 = 0x008b_0b00;
/// `(reference)`: the reference's loaded 3D (the engine has it as
/// `fn_0043fcd0`; no engine-map name), 0 without one.
const REFERENCE_3D: u32 = 0x0043_fcd0;
/// teswater.cpp, `(player)`: tested for the player before its lighting
/// property is replaced.
const PLAYER_LIGHTING_TEST: u32 = 0x004e_af60;
/// tes.cpp, `(this, index)`: the pointer at `index` (0 when out of range).
const INDEXED_POINTER: u32 = 0x0045_bc00;
/// `Actor::InitLightingPropertyPtr` (Xbox PDB), `(actor, property)`.
const ACTOR_INIT_LIGHTING_PROPERTY: u32 = 0x008b_0bd0;
/// `RagDollData::RagDollData` (Xbox PDB), `(block)`.
const RAG_DOLL_DATA_CONSTRUCT: u32 = 0x004d_9330;
/// ragdolldata.cpp, `(ragdoll)`: reads the record from the save.
const RAG_DOLL_DATA_LOAD: u32 = 0x004d_a3f0;
/// extradataobjects.cpp, `(object, 1)`: the delete a ragdoll goes
/// through.
const RAG_DOLL_DATA_DELETE: u32 = 0x0043_2da0;
/// animation.cpp, cdecl `(actor, word)`: reads the animation block.
const ANIMATION_LOAD_BLOCK: u32 = 0x0049_ab00;

fn save_load(e: &Engine) -> u32 {
    e.global(TES_SAVE_LOAD_GAME)
}

fn use_save_game_blocks(e: &mut Engine) -> bool {
    let save = save_load(e);
    typed_call!(
        crate::forms::FAMILY,
        0x0086_2110,
        crate::forms::record_streams::tes_save_load_game_use_save_game_blocks(
            e,
            crate::word_as(save)
        )
    )
    .into_ret()
    .bool()
}

/// Reads `size` bytes of the save into `destination`.
fn read_bytes(e: &mut Engine, destination: u32, size: u32) {
    let save = save_load(e);
    typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(save),
            crate::word_as(destination),
            crate::word_as(size)
        )
    );
}

/// Reads a saved numeric id (4 bytes) and answers it.
fn read_numeric_id(e: &mut Engine) -> u32 {
    e.with_stack(4, |e, cell| {
        let save = save_load(e);
        typed_call!(
            crate::forms::FAMILY,
            0x0085_7aa0,
            crate::forms::actor_forms::tes_save_load_game_load_numeric_id(
                e,
                crate::word_as(save),
                crate::word_as(cell),
                crate::word_as(4u32)
            )
        );
        e.mem.u32(cell.addr())
    })
}

/// Reads `size` (at most 4) bytes of the save into a zeroed word.
fn read_value(e: &mut Engine, size: u32) -> u32 {
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), 0);
        read_bytes(e, cell.addr(), size);
        e.mem.u32(cell.addr())
    })
}

fn current_version(e: &mut Engine) -> u32 {
    let save = save_load(e);
    u32::from(
        typed_call!(
            crate::ai::FAMILY,
            0x008d_f040,
            crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save))
        )
        .into_ret()
        .u8(),
    )
}

fn buffer_position(e: &mut Engine) -> u32 {
    let save = save_load(e);
    typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(save))
    )
    .into_ret()
    .u32()
}

fn loading_record(e: &mut Engine) -> u32 {
    let save = save_load(e);
    typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(save))
    )
    .into_ret()
    .u32()
}

fn skip_bytes(e: &mut Engine, count: u32) {
    let save = save_load(e);
    typed_call!(
        crate::forms::FAMILY,
        0x0085_7bd0,
        crate::forms::methods::tessaveloadgame_set_m_p_buffer(
            e,
            crate::word_as(save),
            crate::word_as(count)
        )
    );
}

fn dynamic_cast(e: &mut Engine, object: u32, source: u32, target: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(object),
            crate::word_as(0u32),
            crate::word_as(source),
            crate::word_as(target),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32()
}

/// The form with `id` cast to `target` (a type descriptor):
/// `LOOKUP_FORM` then `__RTDynamicCast` from `TESForm`.
fn form_cast(e: &mut Engine, id: u32, target: u32) -> u32 {
    let form = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    )
    .into_ret()
    .u32();
    dynamic_cast(e, form, TYPE_TES_FORM, target)
}

/// The start of a save block: with save game blocks, reads the `KOLB` tag
/// (warning at `line` when it is wrong, with the record being loaded or the
/// current version), notes the buffer position and reads the 16-bit block
/// length. Answers the position and the length (0, 0 without blocks).
fn load_block_header(e: &mut Engine, line: u32) -> (u32, u16) {
    if !use_save_game_blocks(e) {
        return (0, 0);
    }
    if read_value(e, 4) != BLOCK_TAG {
        let record = loading_record(e);
        if record != 0 {
            let id = e.mem.u32(record);
            let form = typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            )
            .into_ret()
            .u32();
            let flags = e.mem.u32(record + 5);
            let version = u32::from(e.mem.u8(record + 9));
            let name = e.vcall(form, 0x130, &[]).u32();
            let id = e.mem.u32(record);
            e.call(
                SAVELOAD_WARNING,
                &args![
                    BAD_HEADER_FORM_FORMAT,
                    SOURCE_FILE,
                    line,
                    id,
                    name,
                    version,
                    flags
                ],
            );
        } else {
            let version = current_version(e);
            e.call(
                SAVELOAD_WARNING,
                &args![BAD_HEADER_FORMAT, SOURCE_FILE, line, version],
            );
        }
    }
    let start = buffer_position(e);
    let length = read_value(e, 2) as u16;
    (start, length)
}

/// The end of a save block: with save game blocks, compares the position
/// with where the block should end and warns of an overrun or underrun at
/// `line`.
fn check_block_end(e: &mut Engine, line: u32, start: u32, length: u16) {
    if !use_save_game_blocks(e) {
        return;
    }
    let end = buffer_position(e);
    let record = loading_record(e);
    let expected = u32::from(length).wrapping_add(start);
    if record != 0 {
        let id = e.mem.u32(record);
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        )
        .into_ret()
        .u32();
        let (format, bytes) = if end > expected {
            (OVERRUN_FORM_FORMAT, end.wrapping_sub(expected))
        } else if end < expected {
            (UNDERRUN_FORM_FORMAT, expected.wrapping_sub(end))
        } else {
            return;
        };
        let flags = e.mem.u32(record + 5);
        let version = u32::from(e.mem.u8(record + 9));
        let name = e.vcall(form, 0x130, &[]).u32();
        let id = e.mem.u32(record);
        e.call(
            SAVELOAD_WARNING,
            &args![format, bytes, SOURCE_FILE, line, id, name, version, flags],
        );
    } else {
        let (format, bytes) = if end > expected {
            (OVERRUN_FORMAT, end.wrapping_sub(expected))
        } else if end < expected {
            (UNDERRUN_FORMAT, expected.wrapping_sub(end))
        } else {
            return;
        };
        let version = current_version(e);
        e.call(
            SAVELOAD_WARNING,
            &args![format, bytes, SOURCE_FILE, line, version],
        );
    }
}

// Typed from 00924b90
/// `MiddleHighProcess::LoadGame` (Xbox PDB): `(process, flags, flags,
/// object)`. Loads the low part (`0092e730`), then inside a save block
/// (header line 0x1c20, end check line 0x1ccd) the process fields in save
/// order: the bytes at +0x134 and +0x135; from version 0x34 the byte at
/// +0x168 and the word at +0x170; from 0x4D the word at +0x174. When bit
/// 0x20 of either flag word is set the process's slot +0x544 is called,
/// the actor's targets are reloaded (`008b0b00`, 0) and its lighting
/// property is initialised (`008b0bd0`) from `0043fcd0` (the player gets
/// `0045bc00` when `004eaf60` is false). Then the numeric ids for +0x158
/// and +0x140, the fields +0x108 (4 bytes), +0x1DA, +0xFC (12 bytes),
/// +0xDC, +0x13D, +0x144, and the furniture mark (+0x148: heading, byte,
/// point). A zero byte makes the process's slot +0x420 run with the actor;
/// otherwise a ragdoll record of a save before version 0x2F is read and
/// dropped. The byte at +0x13C, the animation block (flag 0x10000000,
/// `0049ab00` with the word at +0x1C0), the numeric ids for +0x160 and
/// +0x1BC, the effect list `00805d40`, then the version-gated fields
/// (+0xE0 from 0x45, +0x188 and +0x189 from 0x49, the word at +0xD8 and
/// the id list of +0xC8 from 0x65, +0x18B from 0x6D, the numeric id +0x164
/// from 0x71). The package loading guarded by `flags & 0` is compiled out
/// and left out here.
pub fn middle_high_process_load_game(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    flags: u32,
    flags_2: u32,
    object: u32,
) {
    let p = this.addr();
    let actor = dynamic_cast(e, object, TYPE_MOBILE_OBJECT, TYPE_ACTOR);
    typed_call!(
        crate::ai::FAMILY,
        0x0092_e730,
        crate::ai::middle_low_process::load_game(
            e,
            crate::word_as(p),
            crate::word_as(flags),
            crate::word_as(flags_2),
            crate::word_as(object)
        )
    );
    let (start, length) = load_block_header(e, 0x1c20);
    read_bytes(e, p + 0x134, 1);
    read_bytes(e, p + 0x135, 1);
    if current_version(e) >= 0x34 {
        read_bytes(e, p + 0x168, 1);
        read_bytes(e, p + 0x170, 4);
    }
    if current_version(e) >= 0x4d {
        read_bytes(e, p + 0x174, 4);
    }
    if flags & 0x20 != 0 || flags_2 & 0x20 != 0 {
        e.vcall(p, 0x544, &args![object]);
        typed_call!(
            crate::ai::FAMILY,
            0x008b_0b00,
            crate::ai::actor_reactions::reload_targets(
                e,
                crate::word_as(actor),
                crate::word_as(0u32)
            )
        );
        let lighting = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(object))
        )
        .addr();
        if lighting != 0 {
            let mut property = lighting;
            if object == e.global::<u32>(PLAYER)
                && !typed_call!(
                    crate::game_update::FAMILY,
                    0x004e_af60,
                    crate::game_update::readers::third_person(e, crate::word_as(object))
                )
                .into_ret()
                .bool()
            {
                property = typed_call!(
                    crate::multibound::FAMILY,
                    0x0045_bc00,
                    crate::multibound::getters::node_child(
                        e,
                        crate::word_as(property),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .u32();
            }
            typed_call!(
                crate::ai::FAMILY,
                0x008b_0bd0,
                crate::ai::actor_reactions::init_lighting_property(
                    e,
                    crate::word_as(actor),
                    crate::word_as(property)
                )
            );
        }
    }
    let id = read_numeric_id(e);
    e.mem.set_u32(p + 0x158, id);
    read_bytes(e, p + 0x108, 4);
    read_bytes(e, p + 0x1da, 1);
    if current_version(e) < 0x18 {
        read_value(e, 1);
    }
    read_bytes(e, p + 0xfc, 0xc);
    read_bytes(e, p + 0xdc, 4);
    read_bytes(e, p + 0x13d, 1);
    read_bytes(e, p + 0x144, 1);
    let id = read_numeric_id(e);
    e.mem.set_u32(p + 0x140, id);
    e.with_stack(12, |e, point| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        let heading = read_value(e, 4);
        let mark_byte = read_value(e, 1);
        read_bytes(e, point.addr(), 0xc);
        // The heading passes through the x87 stack (`FLD`/`FSTP`).
        typed_call!(
            crate::scene::FAMILY,
            0x00c5_4550,
            crate::scene::bsfurnituremarker::furniture_mark_set_heading(
                e,
                crate::word_as(p + 0x148),
                crate::word_as(x87_quiet_bits(heading))
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8ab0,
            crate::cell_refs::fields::tesobjectrefr_write_u8_at_e(
                e,
                crate::word_as(p + 0x148),
                crate::word_as(mark_byte)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0098_ddd0,
            crate::ai::combat_behavior::combatgroup_initialize(
                e,
                crate::word_as(p + 0x148),
                crate::word_as(point)
            )
        );
    });
    let present = read_value(e, 1) as u8;
    if present == 0 {
        let actor = dynamic_cast(e, object, TYPE_MOBILE_OBJECT, TYPE_ACTOR);
        e.vcall(p, 0x420, &args![actor]);
    } else if flags & 4 == 0 && current_version(e) < 0x2f && read_value(e, 1) as u8 != 0 {
        // A ragdoll record of an old save: made, read and deleted.
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x14u32))
        )
        .into_ret()
        .u32();
        let ragdoll = if block == 0 {
            0
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_9330,
                crate::cell_refs::reference_lifecycle::rag_doll_data_rag_doll_data(
                    e,
                    crate::word_as(block)
                )
            )
            .addr()
        };
        typed_call!(
            crate::forms::FAMILY,
            0x004d_a3f0,
            crate::forms::run_004da3f0::fn_004da3f0(e, crate::word_as(ragdoll))
        );
        if ragdoll != 0 {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0043_2da0,
                crate::extra_data::object_refs::rag_doll_data_delete(
                    e,
                    crate::word_as(ragdoll),
                    crate::word_as(1u32)
                )
            );
        }
    }
    e.mem.set_u8(p + 0x13c, present);
    if flags & 0x1000_0000 != 0 {
        let word = e.mem.u32(p + 0x1c0);
        typed_call!(
            crate::animation::FAMILY,
            0x0049_ab00,
            crate::animation::save_game::fn_0049ab00(
                e,
                crate::word_as(object),
                crate::word_as(word)
            )
        );
    }
    let id = read_numeric_id(e);
    e.mem.set_u32(p + 0x160, id);
    let id = read_numeric_id(e);
    e.mem.set_u32(p + 0x1bc, id);
    let effects = e.mem.u32(p + 0x1b8);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_5d40,
        crate::magic::active_effect::fn_00805d40(e, crate::word_as(effects), crate::word_as(actor))
    );
    if current_version(e) >= 0x45 {
        read_bytes(e, p + 0xe0, 1);
    }
    if current_version(e) >= 0x49 {
        read_bytes(e, p + 0x188, 1);
        read_bytes(e, p + 0x189, 1);
    }
    if current_version(e) >= 0x65 {
        if current_version(e) < 0x68 {
            skip_bytes(e, 4);
        }
        read_bytes(e, p + 0xd8, 4);
        if current_version(e) < 0x68 {
            skip_bytes(e, 4);
        }
        let count = read_value(e, 2) as u16;
        for _ in 0..count {
            let id = read_numeric_id(e);
            e.with_stack(4, |e, cell| {
                e.mem.set_u32(cell.addr(), id);
                typed_call!(
                    crate::forms::FAMILY,
                    0x005a_e3d0,
                    crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                        e,
                        crate::word_as(p + 0xc8),
                        crate::word_as(cell)
                    )
                );
            });
        }
    }
    if current_version(e) >= 0x6d {
        read_bytes(e, p + 0x18b, 1);
    }
    if current_version(e) >= 0x71 {
        let id = read_numeric_id(e);
        e.mem.set_u32(p + 0x164, id);
    }
    check_block_end(e, 0x1ccd, start, length);
}

// Typed from 00925490
/// `MiddleHighProcess::InitLoadGame` (Xbox PDB): `(process, a, b, object)`.
/// Runs `LowProcess::InitLoadGame` (`00910250`) and the process's slot
/// +0x20C (its result only guarded a compiled-out package call), then
/// turns the saved form ids into pointers: +0x158 into an `Actor`, +0x140
/// into a `TESObjectREFR`, +0x160 and (from version 0x71) +0x164 into
/// magic items, +0x1BC into a magic target; resolves the effect list at
/// +0x1B8 (`008060e0`); and from version 0x65 walks the id list at +0xC8,
/// replacing each id by its `TESObjectREFR` and dropping the entries that
/// no longer resolve.
pub fn middle_high_process_init_load_game(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    flags: u32,
    flags_2: u32,
    object: u32,
) {
    let p = this.addr();
    let actor = dynamic_cast(e, object, TYPE_MOBILE_OBJECT, TYPE_ACTOR);
    typed_call!(
        crate::ai::FAMILY,
        0x0091_0250,
        crate::ai::low_process::init_load_game(
            e,
            crate::word_as(p),
            crate::word_as(flags),
            crate::word_as(flags_2),
            crate::word_as(object)
        )
    );
    e.vcall(p, 0x20c, &[]);
    let id = e.mem.u32(p + 0x158);
    if id != 0 {
        let resolved = form_cast(e, id, TYPE_ACTOR);
        e.mem.set_u32(p + 0x158, resolved);
    }
    let id = e.mem.u32(p + 0x140);
    if id != 0 {
        let resolved = form_cast(e, id, TYPE_TES_OBJECT_REFR);
        e.mem.set_u32(p + 0x140, resolved);
    }
    let id = e.mem.u32(p + 0x160);
    if id != 0 {
        let resolved = typed_call!(
            crate::magic::FAMILY,
            0x0040_a250,
            crate::magic::effect_processing::magic_item_get_magic_item_by_numeric_id(
                e,
                crate::word_as(id)
            )
        )
        .into_ret()
        .u32();
        e.mem.set_u32(p + 0x160, resolved);
    }
    let id = e.mem.u32(p + 0x1bc);
    if id != 0 {
        let resolved = typed_call!(
            crate::magic::FAMILY,
            0x0082_5550,
            crate::magic::magic_target::target_by_form_id(e, crate::word_as(id))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(p + 0x1bc, resolved);
    }
    let effects = e.mem.u32(p + 0x1b8);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_60e0,
        crate::magic::active_effect::fn_008060e0(e, crate::word_as(effects), crate::word_as(actor))
    );
    if current_version(e) >= 0x65 {
        let mut node = p + 0xc8;
        let mut previous = 0;
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let id = e.mem.u32(slot);
            let mut resolved = 0;
            if id != 0 {
                resolved = form_cast(e, id, TYPE_TES_OBJECT_REFR);
                e.with_stack(4, |e, cell| {
                    e.mem.set_u32(cell.addr(), resolved);
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0072_6c60,
                        crate::interface::small_units::fn_00726c60(
                            e,
                            crate::word_as(node),
                            crate::word_as(cell)
                        )
                    );
                });
            }
            if resolved == 0 {
                if previous == 0 {
                    typed_call!(
                        crate::sky::FAMILY,
                        0x0063_f7b0,
                        crate::sky::runs::pop_first_node(e, crate::word_as(node))
                    );
                } else {
                    e.with_stack(4, |e, cell| {
                        e.mem.set_u32(cell.addr(), id);
                        typed_call!(
                            crate::ai::FAMILY,
                            0x0090_5330,
                            crate::ai::combat_behavior::remove_list_item_by_pointer(
                                e,
                                crate::word_as(previous),
                                crate::word_as(cell)
                            )
                        );
                    });
                    node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, previous));
                }
            } else {
                previous = node;
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
        }
    }
    if current_version(e) >= 0x71 {
        let id = e.mem.u32(p + 0x164);
        if id != 0 {
            let resolved = typed_call!(
                crate::magic::FAMILY,
                0x0040_a250,
                crate::magic::effect_processing::magic_item_get_magic_item_by_numeric_id(
                    e,
                    crate::word_as(id)
                )
            )
            .into_ret()
            .u32();
            e.mem.set_u32(p + 0x164, resolved);
        }
    }
}

/// `BaseProcess::FinishInitLoadGame` (Xbox PDB), `(process, a, b, object)`.
const BASE_FINISH_INIT_LOAD_GAME: u32 = 0x008d_0e80;
/// `PlayerCharacter::GetAnimation` (Xbox PDB), `(player, first person)`.
const PLAYER_GET_ANIMATION: u32 = 0x0095_0a60;
/// `PlayerCharacter::GetBiped` (Xbox PDB), `(player, first person)`.
const PLAYER_GET_BIPED: u32 = 0x0095_0b00;
/// playercharacter.cpp, `(player, 0)`: the player's 3D (the reference's for 0,
/// the other for 1).
const PLAYER_GET_3D: u32 = 0x0095_0bb0;
/// `PlayerCharacter::SetFirstPerson` (Xbox PDB), `(player, flag)`.
const PLAYER_SET_FIRST_PERSON: u32 = 0x0095_0110;
/// tesfurniture.cpp, `(markers)`: the number of markers.
const MARKER_COUNT: u32 = 0x0050_9490;
/// tesfurniture.cpp, `(markers, index)`: the address of the marker's 16
/// byte entry.
const MARKER_ENTRY: u32 = 0x0050_94d0;
/// `BSFurnitureMarker::Find` (Xbox PDB), cdecl `(model)`.
const FURNITURE_MARKER_FIND: u32 = 0x00c5_4400;
/// `NiMatrix3::TransformVertices` (Xbox PDB), cdecl `(matrix, a, count, in,
/// out)`.
const TRANSFORM_VERTICES: u32 = 0x00a5_82f0;
/// `TESObjectREFR::GetOrientation` (Xbox PDB), `(reference, out)`.
const REFERENCE_GET_ORIENTATION: u32 = 0x0056_fa00;
/// `MobileObject::GetCharController` (Xbox PDB), `(actor)`.
const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
/// `bhkCharacterController::SetPosition` (Xbox PDB), `(controller, point)`.
const CONTROLLER_SET_POSITION: u32 = 0x0056_20e0;
/// tesfurniture.cpp, `(player)`: clears the player's furniture state.
const PLAYER_CLEAR_FURNITURE: u32 = 0x0050_98c0;
/// `bhkWorld::AdjustForceAddCount` (Xbox PDB), cdecl `(object_3d, 1, 1, 0)`.
const WORLD_ADJUST_FORCE_ADD_COUNT: u32 = 0x00c6_9fc0;
/// `bhkWorld::SetMotion` (Xbox PDB), cdecl `(object_3d, 1, 1, 0, 1)`.
const WORLD_SET_MOTION: u32 = 0x00c6_a350;
/// modelloader.cpp, `(out, 0.0, 0, 0)`: builds the 12 byte value the next
/// call takes.
const MOTION_VALUE_CONSTRUCT: u32 = 0x0043_d410;
/// `(3D object, value)` (`00a59c60`).
const WORLD_APPLY_MOTION_VALUE: u32 = 0x00a5_9c60;
/// activeeffect.cpp, cdecl `(effect list, actor)`.
const ACTIVE_EFFECTS_FINISH_LOAD: u32 = 0x0080_6130;
/// `TESSaveLoadGame::AddFormToDeferredDeletionsList` (Xbox PDB), `(save/load
/// game, form)`.
const ADD_FORM_TO_DEFERRED_DELETIONS: u32 = 0x0085_a3d0;

/// Gets the player into a furniture mark's pose at load: sets the
/// actor's marker state and sit/sleep state through the process's slot
/// +0x4D8, for the player also the first person flag.
fn finish_load_enter_furniture(e: &mut Engine, p: u32, actor: u32, reference: u32) {
    let player: u32 = e.global(PLAYER);
    let index = u32::from(e.mem.u8(p + 0x144));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8020,
        crate::cell_refs::object_refr_p2::tes_object_refr_set_marker_used(
            e,
            crate::word_as(reference),
            crate::word_as(index),
            crate::word_as(1u32)
        )
    );
    if actor == player {
        for _ in 0..2 {
            e.vcall(p, 0x4d8, &args![player]);
            let flag = typed_call!(
                crate::game_update::FAMILY,
                0x004e_af60,
                crate::game_update::readers::third_person(e, crate::word_as(player))
            )
            .into_ret()
            .u8();
            typed_call!(
                crate::game_update::FAMILY,
                0x0095_0110,
                crate::game_update::player_steps::set_first_person(
                    e,
                    crate::word_as(player),
                    crate::word_as(u32::from(flag))
                )
            );
        }
    } else {
        e.vcall(p, 0x4d8, &args![actor]);
    }
}

// Typed from 00925700
/// `MiddleHighProcess::FinishInitLoadGame` (Xbox PDB): `(process, a, b,
/// object)`. After `BaseProcess::FinishInitLoadGame` (`008d0e80`): the
/// object's slot +0x1B8 answers an animation object whose slot +0xD8
/// gets (1, 0) when the signed byte at +0x13C is 1 to 4 and (0, 0) when it
/// is any other non-zero value; the process's slot +0x1CC is run for the
/// actor (twice for the player, with the first person and the third
/// person animation and biped) with the byte at +0x135. Then, when the
/// actor is in the same cell as the saved furniture reference (+0x140) and
/// is not running a package that stops it (slot +0x22C), the furniture
/// state (+0x13D: 1 to 4 become 1, 6 to 9 become 6) is applied through
/// slot +0x4D8, the marker is taken, and for the states 4 and 9 the actor
/// is moved to the marker (heading, rotated target offset, character
/// controller position); otherwise the furniture reference and state are
/// cleared (and the player's furniture state for the player). A state
/// without a reference is cleared. The 3D object (see `PLAYER_GET_3D`) gets its motion set
/// for the states 1 and 2, the active effects are finished
/// (`00806130`), `+0x180` is set, slot +0x580 is called with (1, 0, 0),
/// the process is queued for deferred deletion when +0x18B is set
/// without an actor (+0x158) and slot +0x7A8 is called with the actor.
pub fn middle_high_process_finish_init_load_game(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    flags: u32,
    flags_2: u32,
    object: u32,
) {
    let p = this.addr();
    let player: u32 = e.global(PLAYER);
    typed_call!(
        crate::ai::FAMILY,
        0x008d_0e80,
        crate::ai::base_process::finish_init_load_game(
            e,
            crate::word_as(p),
            crate::word_as(flags),
            crate::word_as(flags_2),
            crate::word_as(object)
        )
    );
    let actor = dynamic_cast(e, object, TYPE_MOBILE_OBJECT, TYPE_ACTOR);
    let animation = e.vcall(object, 0x1b8, &args![0u32]).u32();
    let state = e.mem.u8(p + 0x13c) as i8;
    if animation != 0 && state != 0 {
        if state > 0 && state <= 4 {
            e.vcall(animation, 0xd8, &args![1u32, 0u32]);
        } else {
            e.vcall(animation, 0xd8, &args![0u32, 0u32]);
        }
    }
    if actor != 0 {
        let first = u32::from(e.mem.u8(p + 0x135));
        if actor == player {
            for view in [1u32, 0] {
                let animation = typed_call!(
                    crate::game_update::FAMILY,
                    0x0095_0a60,
                    crate::game_update::player_steps::animation(
                        e,
                        crate::word_as(player),
                        crate::word_as(view)
                    )
                )
                .into_ret()
                .u32();
                let biped = typed_call!(
                    crate::ai::FAMILY,
                    0x0095_0b00,
                    crate::ai::methods::player_character_get_biped(
                        e,
                        crate::word_as(player),
                        crate::word_as(view)
                    )
                )
                .into_ret()
                .u32();
                e.vcall(p, 0x1cc, &args![first, biped, animation, player]);
            }
        } else {
            let value = e.vcall(actor, 0x1e8, &[]).u32();
            if e.vcall(p, 0x190, &args![value]).u32() != 0 {
                let second = e.vcall(actor, 0x1e4, &[]).u32();
                let third = e.vcall(actor, 0x1e8, &[]).u32();
                e.vcall(p, 0x1cc, &args![first, third, second, actor]);
            }
        }
    }
    let object_3d = if object == player {
        typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), crate::word_as(0u32))
        )
        .into_ret()
        .u32()
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(object))
        )
        .addr()
    };
    if actor != 0
        && typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
        )
        .addr()
            != 0
        && e.mem.u32(p + 0x140) != 0
        && !e.vcall(actor, 0x22c, &args![0u32]).bool()
    {
        let mut keep = true;
        let reference = e.mem.u32(p + 0x140);
        let actor_cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let reference_cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        )
        .into_ret()
        .u32();
        if actor_cell == reference_cell {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            let furniture = dynamic_cast(e, base, TYPE_TES_BOUND_OBJECT, TYPE_TES_FURNITURE);
            let mut markers = 0;
            if furniture != 0 {
                let model = e.vcall(reference, 0x1d0, &[]).u32();
                markers = typed_call!(
                    crate::scene::FAMILY,
                    0x00c5_4400,
                    crate::scene::bsfurnituremarker::bs_furniture_marker_find(
                        e,
                        crate::word_as(model)
                    )
                )
                .into_ret()
                .u32();
                let index = u32::from(e.mem.u8(p + 0x144));
                if markers == 0
                    || index
                        >= typed_call!(
                            crate::forms::FAMILY,
                            0x0050_9490,
                            crate::forms::lifecycle::tesfurniture_query_forward(
                                e,
                                crate::word_as(markers)
                            )
                        )
                        .into_ret()
                        .u32()
                {
                    keep = false;
                }
            }
            if keep {
                let saved = e.mem.u8(p + 0x13d);
                match saved {
                    1..=4 => e.mem.set_u8(p + 0x13d, 1),
                    6..=9 => e.mem.set_u8(p + 0x13d, 6),
                    _ => {}
                }
                if e.mem.u8(p + 0x13d) != 0 {
                    finish_load_enter_furniture(e, p, actor, reference);
                }
                e.mem.set_u8(p + 0x13d, saved);
                let state = e.mem.u8(p + 0x13d);
                if (state == 4 || state == 9) && furniture != 0 {
                    finish_load_place_on_marker(e, p, actor, reference, furniture, markers, true);
                }
            }
        } else {
            keep = false;
        }
        if !keep {
            e.mem.set_u32(p + 0x140, 0);
            e.mem.set_u8(p + 0x13d, 0);
            if actor == player {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0050_98c0,
                    crate::forms::lifecycle::tesfurniture_set_field_6e4(e, crate::word_as(player))
                );
            }
        } else {
            let state = e.mem.u8(p + 0x13d);
            if state == 9 || state == 4 {
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_9fc0,
                    crate::havok::display_streams::bhk_world_adjust_force_add_count(
                        e,
                        crate::word_as(object_3d),
                        crate::word_as(1u32),
                        crate::word_as(1u32),
                        crate::word_as(0u32)
                    )
                );
            }
        }
    }
    if actor != 0 && e.mem.u8(p + 0x13d) != 0 && e.mem.u32(p + 0x140) == 0 {
        e.mem.set_u8(p + 0x13d, 0);
        if actor == player {
            typed_call!(
                crate::forms::FAMILY,
                0x0050_98c0,
                crate::forms::lifecycle::tesfurniture_set_field_6e4(e, crate::word_as(player))
            );
        }
    }
    let state = e.mem.u8(p + 0x13c) as i8;
    if (object_3d != 0 && state == 2) || state == 1 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a350,
            crate::havok::display_streams::bhk_world_set_motion(
                e,
                crate::word_as(object_3d),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
        e.with_stack(12, |e, value| {
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(value),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(object_3d), crate::word_as(value))
            );
        });
    }
    let effects = e.mem.u32(p + 0x1b8);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_6130,
        crate::magic::active_effect::fn_00806130(e, crate::word_as(effects), crate::word_as(actor))
    );
    e.mem.set_u8(p + 0x180, 1);
    if actor != 0 {
        e.vcall(p, 0x580, &args![1u32, 0u32, 0u32]);
    }
    if e.mem.u8(p + 0x18b) != 0 && e.mem.u32(p + 0x158) == 0 {
        let save = save_load(e);
        typed_call!(
            crate::forms::FAMILY,
            0x0085_a3d0,
            crate::forms::record_streams::tes_save_load_game_add_form_to_deferred_deletions_list(
                e,
                crate::word_as(save),
                crate::word_as(object)
            )
        );
    }
    if actor != 0 {
        e.vcall(p, 0x7a8, &args![actor]);
    }
}

/// The part of `FinishInitLoadGame` and `FinishLoadGame` for the furniture
/// states 4 and 9: the
/// marker's entry (when the saved index is inside the markers, which
/// `FinishLoadGame` does not check: `check_index`) gives the
/// mark its heading and offset, the mark's rotated target offset moves the
/// actor (slot +0x2A8), and the actor is turned and put in the character
/// controller.
fn finish_load_place_on_marker(
    e: &mut Engine,
    p: u32,
    actor: u32,
    reference: u32,
    furniture: u32,
    markers: u32,
    check_index: bool,
) {
    let player: u32 = e.global(PLAYER);
    let mark = p + 0x148;
    e.with_stack(0xc0, |e, locals| {
        let entry_copy = locals.addr();
        let base_point = entry_copy + 0x10;
        let out_point = entry_copy + 0x1c;
        let orientation = entry_copy + 0x28;
        let offset = entry_copy + 0x50;
        let matrix = entry_copy + 0x5c;
        let scratch_a = entry_copy + 0x80;
        let scratch_b = entry_copy + 0x8c;
        let index = u32::from(e.mem.u8(p + 0x144));
        if markers != 0
            && (!check_index
                || index
                    < typed_call!(
                        crate::forms::FAMILY,
                        0x0050_9490,
                        crate::forms::lifecycle::tesfurniture_query_forward(
                            e,
                            crate::word_as(markers)
                        )
                    )
                    .into_ret()
                    .u32())
        {
            let entry = typed_call!(
                crate::dispatch::FAMILY,
                0x0050_94d0,
                crate::dispatch::forward::tesfurniture_forward_to_member(
                    e,
                    crate::word_as(markers),
                    crate::word_as(index)
                )
            )
            .addr();
            for word_index in 0..4u32 {
                let value = e.mem.u32(entry + word_index * 4);
                e.mem.set_u32(entry_copy + word_index * 4, value);
            }
            let source = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, entry_copy));
            for word_index in 0..3u32 {
                let value = e.mem.u32(source + word_index * 4);
                e.mem.set_u32(base_point + word_index * 4, value);
            }
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, out_point));
            let reference_data = e.vcall(reference, 0x1f4, &[]).u32();
            let reference_orientation = typed_call!(
                crate::refr_3d::FAMILY,
                0x0056_fa00,
                crate::refr_3d::collision::tes_object_refr_get_orientation(
                    e,
                    crate::word_as(reference),
                    crate::word_as(orientation)
                )
            )
            .addr();
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_82f0,
                crate::nimain::matrix3::transform_vertices(
                    e,
                    crate::word_as(reference_orientation),
                    crate::word_as(reference_data),
                    crate::word_as(1u32),
                    crate::word_as(base_point),
                    crate::word_as(out_point)
                )
            );
            let marker_byte = typed_call!(
                crate::forms::FAMILY,
                0x0050_94b0,
                crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(entry_copy))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8ab0,
                crate::cell_refs::fields::tesobjectrefr_write_u8_at_e(
                    e,
                    crate::word_as(mark),
                    crate::word_as(marker_byte)
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x0098_ddd0,
                crate::ai::combat_behavior::combatgroup_initialize(
                    e,
                    crate::word_as(mark),
                    crate::word_as(out_point)
                )
            );
            let entry_heading = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8650,
                crate::cell_refs::reference_updates::tesobjectrefr_get_offset(
                    e,
                    crate::word_as(entry_copy)
                )
            )
            .into_ret()
            .f64();
            let extra = typed_call!(
                crate::extra_data::FAMILY,
                0x0043_0830,
                crate::extra_data::objects::angles_of(e, crate::word_as(reference))
            )
            .into_ret()
            .u32();
            // `FLD` of the stored `float`, added to the heading in double
            // precision and stored back as a `float`.
            let loaded = x87_quiet(e.mem.f32(extra + 8));
            let heading = (f64::from(loaded) + entry_heading) as f32;
            typed_call!(
                crate::scene::FAMILY,
                0x00c5_4550,
                crate::scene::bsfurnituremarker::furniture_mark_set_heading(
                    e,
                    crate::word_as(mark),
                    crate::word_as(x87_quiet_bits(heading.to_bits()))
                )
            );
        }
        let scale = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7400,
            crate::cell_refs::refr_ownership::scale(e, crate::word_as(actor))
        )
        .into_ret()
        .f64() as f32;
        let marker_byte = typed_call!(
            crate::forms::FAMILY,
            0x0050_94b0,
            crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(mark))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x0050_9920,
            crate::forms::record_values::tes_furniture_get_marker_target_offset(
                e,
                crate::word_as(furniture),
                crate::word_as(offset),
                crate::word_as(marker_byte),
                crate::word_as(scale.to_bits())
            )
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        let heading = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8650,
            crate::cell_refs::reference_updates::tesobjectrefr_get_offset(e, crate::word_as(mark))
        )
        .into_ret()
        .f64() as f32;
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(matrix),
                crate::word_as(heading.to_bits())
            )
        );
        let rotated = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(matrix),
                crate::word_as(scratch_a),
                crate::word_as(offset)
            )
        )
        .addr();
        for word_index in 0..3u32 {
            let value = e.mem.u32(rotated + word_index * 4);
            e.mem.set_u32(offset + word_index * 4, value);
        }
        let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, mark));
        let sum = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(point),
                crate::word_as(scratch_b),
                crate::word_as(offset)
            )
        )
        .addr();
        e.vcall(actor, 0x2a8, &args![sum]);
        let state = e.mem.u8(p + 0x13d);
        e.mem.set_u8(p + 0x13d, 0);
        if actor != player {
            let heading = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8650,
                crate::cell_refs::reference_updates::tesobjectrefr_get_offset(
                    e,
                    crate::word_as(mark)
                )
            )
            .into_ret()
            .f64() as f32;
            e.vcall(actor, 0x2c4, &args![heading.to_bits()]);
            let marker_byte = typed_call!(
                crate::forms::FAMILY,
                0x0050_94b0,
                crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(mark))
            )
            .into_ret()
            .u32();
            let angle = typed_call!(
                crate::forms::FAMILY,
                0x0050_99c0,
                crate::forms::record_values::query_limit(
                    e,
                    crate::word_as(furniture),
                    crate::word_as(marker_byte)
                )
            )
            .into_ret()
            .f64() as f32;
            typed_call!(
                crate::ai::FAMILY,
                0x0093_1d30,
                crate::ai::mobile_object::turn_by(
                    e,
                    crate::word_as(actor),
                    crate::word_as(angle.to_bits())
                )
            );
        }
        e.mem.set_u8(p + 0x13d, state);
    });
    if typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(actor))
    )
    .into_ret()
    .u32()
        != 0
    {
        let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, mark));
        let controller = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_20e0,
            crate::cell_refs::object_refr::bhk_character_controller_set_position(
                e,
                crate::word_as(controller),
                crate::word_as(point)
            )
        );
    }
}

/// `MiddleLowProcess::Revert` (Xbox PDB), `(process, flags, object)`.
const MIDDLE_LOW_REVERT: u32 = 0x0092_e9f0;
/// `(save/load game)`: 1 when the word at +0x48 of the save/load object is
/// 0 (the check that guards the field reset in `Revert`).
const SAVE_LOAD_GAME_FLAG: u32 = 0x0055_f5b0;
/// animation.cpp, `(animation, object)`: the animation's revert.
const ANIMATION_REVERT: u32 = 0x0049_a920;
/// activeeffect.cpp, cdecl `(effect list, actor)`.
const ACTIVE_EFFECTS_REVERT: u32 = 0x0080_61b0;

// Typed from 00926000
/// `MiddleHighProcess::Revert` (Xbox PDB): `(process, flags, object)`.
/// After `MiddleLowProcess::Revert` (`0092e9f0`): with flag 0x20, reloads
/// the actor's targets when +0x114 is set, calls the process's slots
/// +0x160 (0, 0, 0), +0x168, +0x16C and +0x164 with 0 and clears +0x16C.
/// When `0055f5b0` answers true on the save/load object, resets the
/// process: the animation (`0049a920`, for flag 0x10000000 with +0x1C0
/// set), the active effects (`008061b0`), slot +0x294 with the actor, and
/// every saved field to its initial value (the lists at +0xC8, +0xD0 and
/// +0x1AC emptied, the last one deleted). The package revert guarded by
/// `flags & 0` is compiled out and left out here. Always clears +0x248,
/// +0x24C and +0x250.
pub fn middle_high_process_revert(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    flags: u32,
    object: u32,
) {
    let p = this.addr();
    let actor = dynamic_cast(e, object, TYPE_MOBILE_OBJECT, TYPE_ACTOR);
    typed_call!(
        crate::ai::FAMILY,
        0x0092_e9f0,
        crate::ai::middle_low_process::revert(
            e,
            crate::word_as(p),
            crate::word_as(flags),
            crate::word_as(object)
        )
    );
    if flags & 0x20 != 0 {
        if e.mem.u32(p + 0x114) != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x008b_0b00,
                crate::ai::actor_reactions::reload_targets(
                    e,
                    crate::word_as(actor),
                    crate::word_as(0u32)
                )
            );
        }
        e.vcall(p, 0x160, &args![0u32, 0u32, 0u32]);
        e.vcall(p, 0x168, &args![0u32]);
        e.vcall(p, 0x16c, &args![0u32]);
        e.vcall(p, 0x164, &args![0u32]);
        e.mem.set_u32(p + 0x16c, 0);
    }
    let save = save_load(e);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_f5b0,
        crate::cell_refs::fields::tes_save_load_game_read_u32_at_48(e, crate::word_as(save))
    )
    .into_ret()
    .bool()
    {
        if flags & 0x1000_0000 != 0 && e.mem.u32(p + 0x1c0) != 0 {
            let animation = e.mem.u32(p + 0x1c0);
            typed_call!(
                crate::animation::FAMILY,
                0x0049_a920,
                crate::animation::save_game::fn_0049a920(
                    e,
                    crate::word_as(animation),
                    crate::word_as(object)
                )
            );
        }
        let effects = e.mem.u32(p + 0x1b8);
        typed_call!(
            crate::magic::FAMILY,
            0x0080_61b0,
            crate::magic::active_effect::fn_008061b0(
                e,
                crate::word_as(effects),
                crate::word_as(actor)
            )
        );
        if actor != 0 {
            e.vcall(p, 0x294, &args![actor]);
        }
        e.mem.set_u8(p + 0x134, 0);
        e.vcall(p, 0x4c0, &args![actor, 0u32, 0u32, 0x7fu32]);
        e.mem.set_u32(p + 0x140, 0);
        e.mem.set_u8(p + 0x144, 0x7f);
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(p + 0xc8))
        );
        e.mem.set_u8(p + 0x124, 0);
        e.mem.set_u8(p + 0x125, 0);
        e.mem.set_u8(p + 0x126, 0);
        e.mem.set_u32(p + 0x158, 0);
        e.mem.set_u32(p + 0x15c, 0);
        e.vcall(p, 0x218, &args![0u32]);
        e.mem.set_u8(p + 0x135, 0);
        e.mem.set_u32(p + 0x58, 0);
        e.mem.set_f32(p + 0xd8, 0.0);
        e.mem.set_u8(p + 0x1da, 0);
        e.mem.set_u32(p + 0x108, 0);
        e.mem.set_f32(p + 0xdc, 0.0);
        e.mem.set_u8(p + 0x168, 0);
        e.mem.set_u32(p + 0x16c, 0);
        e.mem.set_f32(p + 0x170, 1.0);
        e.mem.set_f32(p + 0x174, 0.0);
        e.mem.set_u32(p + 0x184, 0);
        e.mem.set_u8(p + 0x180, 0);
        e.mem.set_u8(p + 0xe0, 0);
        e.mem.set_f32(p + 0xa4, 0.0);
        e.mem.set_u8(p + 0x188, 0);
        e.mem.set_u8(p + 0x189, 0);
        e.mem.set_u8(p + 0x17c, 0);
        e.mem.set_u8(p + 0x17d, 0);
        e.mem.set_u8(p + 0x17e, 0);
        e.mem.set_u8(p + 0x17f, 0);
        e.mem.set_u32(p + 0x68, 0);
        e.mem.set_u8(p + 0x18a, 0);
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(p + 0xd0))
        );
        let list = e.mem.u32(p + 0x1ac);
        if list != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, crate::word_as(list))
            );
            let list = e.mem.u32(p + 0x1ac);
            if list != 0 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0047_02f0,
                    crate::scene::containers::list_delete(
                        e,
                        crate::word_as(list),
                        crate::word_as(1u32)
                    )
                );
            }
            e.mem.set_u32(p + 0x1ac, 0);
        }
    }
    e.mem.set_u32(p + 0x248, 0);
    e.mem.set_u32(p + 0x24c, 0);
    e.mem.set_u32(p + 0x250, 0);
}
/// `(controller area, mask)`: the flag bits of the character controller's
/// state at +0x410 that are set in `mask` (all of them for -1).
const CONTROLLER_STATE_FLAGS: u32 = 0x0062_1270;
/// `(controller area)`: the word the character controller saves first,
/// answered by `00ca9600` (at +0x3E0 of the controller).
const CONTROLLER_SAVED_WORD: u32 = 0x00ca_9600;
/// `bhkCharacterController::GetPosition` (Xbox PDB), `(controller, out)`.
const CONTROLLER_GET_POSITION: u32 = 0x0081_2b00;
/// `bhkCharacterProxy::GetLinearVelocity` (Xbox PDB), `(controller, out)`.
const CONTROLLER_GET_LINEAR_VELOCITY: u32 = 0x0066_ca00;
/// `Actor::DoesFly` (Xbox PDB) as the exe has it on a controller:
/// `(controller, value)` stores the loaded movement mode.
const CONTROLLER_SET_MOVE_MODE: u32 = 0x008e_2680;
/// `(controller area, mask)`: sets the controller state flags in the
/// area at +0x410 to the value (`006296b0` clears with -1,
/// `00629670` sets `(value, 1)`).
const CONTROLLER_CLEAR_STATE_FLAGS: u32 = 0x0062_96b0;
const CONTROLLER_SET_STATE_FLAGS: u32 = 0x0062_9670;
/// `MobileObject::SetChaseBip` (Xbox PDB), `(actor, 0)`.
const SET_CHASE_BIP: u32 = 0x0093_1fb0;
/// `TES::GetWaterHeight` (Xbox PDB) as the exe has it on a controller:
/// `(controller)`.
const CONTROLLER_IS_IN_WATER: u32 = 0x0088_b0c0;

/// The state flag test of the controller state at `controller + 0x410`.
fn controller_state_flags(e: &mut Engine, controller: u32, mask: u32) -> u32 {
    typed_call!(
        crate::havok::FAMILY,
        0x0062_1270,
        crate::havok::bodies::flags_masked(
            e,
            crate::word_as(controller + 0x410),
            crate::word_as(mask)
        )
    )
    .into_ret()
    .u32()
}

// Typed from 00926690
/// Reads what `SaveCharController` wrote back into the character
/// controller (the engine map has no name; the counterpart of
/// [`middle_high_process_save_char_controller`]): `(process, actor)`. With a
/// controller (slot +0x28C) and an actor whose slot +0x22C is false: reads
/// the movement mode (`008e2680`), +0x520, the state flags (cleared with
/// -1, set to the read value, `006296b0`/`00629670`), from version 0x23 the
/// position (kept as read, or replaced by the slot +0x4D4 point when slots
/// +0x4BC and +0x4D4 answer non-zero and the actor's slot +0x100 is false)
/// which is set on the controller, `SetChaseBip(0)` when slot +0x4BC
/// answers 0, the 16 byte values at +0x4F0 and +0x500, the linear velocity
/// (`00926980`), +0x540/+0x544/+0x548 (actor slot +0x100) or, from version
/// 0x20, +0x54C/+0x548; with movement mode 2 the float at +0x544 is cleared
/// when the controller is in water (`0088b0c0`) or has state flag 0x200
/// (`009269f0`); from version 0x77 +0x550 and +0x558.
pub fn fn_00926690(e: &mut Engine, this: Ptr<MiddleHighProcess>, actor: u32) {
    let p = this.addr();
    let controller = e.vcall(p, 0x28c, &[]).u32();
    if controller == 0 || e.vcall(actor, 0x22c, &args![0u32]).bool() {
        return;
    }
    let mode = read_value(e, 4);
    typed_call!(
        crate::ai::FAMILY,
        0x008e_2680,
        crate::ai::actor_p7::set_word_3f0(e, crate::word_as(controller), crate::word_as(mode))
    );
    read_bytes(e, controller + 0x520, 4);
    let flags = read_value(e, 4);
    typed_call!(
        crate::env::FAMILY,
        0x0062_96b0,
        crate::env::loadedareabound::fn_006296b0(
            e,
            crate::word_as(controller + 0x410),
            crate::word_as(u32::MAX)
        )
    );
    typed_call!(
        crate::env::FAMILY,
        0x0062_9670,
        crate::env::loadedareabound::fn_00629670(
            e,
            crate::word_as(controller + 0x410),
            crate::word_as(flags),
            crate::word_as(1u32)
        )
    );
    if flags & 0x800 != 0 && current_version(e) >= 0x23 {
        e.with_stack(12, |e, position| {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
            read_bytes(e, position.addr(), 0xc);
            if e.vcall(p, 0x4bc, &[]).u32() != 0 && e.vcall(p, 0x4d4, &[]).u32() != 0 {
                let mut chosen = 0;
                if e.vcall(actor, 0x100, &[]).bool() {
                    chosen = actor;
                }
                if chosen == 0 {
                    let point = e.vcall(p, 0x4d4, &[]).u32();
                    for offset in [0u32, 4, 8] {
                        let value = e.mem.u32(point + offset);
                        e.mem.set_u32(position.addr() + offset, value);
                    }
                }
            }
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_20e0,
                crate::cell_refs::object_refr::bhk_character_controller_set_position(
                    e,
                    crate::word_as(controller),
                    crate::word_as(position)
                )
            );
        });
    }
    if e.vcall(p, 0x4bc, &[]).u32() == 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0093_1fb0,
            crate::ai::mobile_object::set_chase_bip(e, crate::word_as(actor), crate::word_as(0u32))
        );
    }
    read_bytes(e, controller + 0x4f0, 0x10);
    read_bytes(e, controller + 0x500, 0x10);
    e.with_stack(12, |e, velocity| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, velocity));
        read_bytes(e, velocity.addr(), 0xc);
        e.inline_helper().call(
            0x0092_6980,
            &engine_core::args![controller, velocity.addr()],
        );
    });
    if e.vcall(actor, 0x100, &[]).bool() {
        read_bytes(e, controller + 0x540, 4);
        read_bytes(e, controller + 0x544, 4);
        read_bytes(e, controller + 0x548, 4);
    } else if current_version(e) >= 0x20 {
        read_bytes(e, controller + 0x54c, 4);
        read_bytes(e, controller + 0x548, 4);
    }
    if mode == 2
        && (typed_call!(
            crate::cell_refs::FAMILY,
            0x0088_b0c0,
            crate::cell_refs::methods::tes_test_offset(e, crate::word_as(controller))
        )
        .into_ret()
        .bool()
            || typed_call!(
                crate::ai::FAMILY,
                0x0092_69f0,
                crate::ai::components::middlehighprocess_test_argument(
                    e,
                    crate::word_as(controller)
                )
            )
            .into_ret()
            .bool())
    {
        e.mem.set_f32(controller + 0x544, 0.0);
    }
    if current_version(e) >= 0x77 {
        read_bytes(e, controller + 0x550, 4);
        read_bytes(e, controller + 0x558, 4);
    }
}

/// `MiddleLowProcess::SaveGame_ov2` (Xbox PDB), `(process, buffer)`.
const MIDDLE_LOW_SAVE_GAME_OV2: u32 = 0x0092_ea30;
/// `BGSSaveGameBuffer::SaveFormID` (Xbox PDB), `(buffer, form id, 0)`.
const SAVE_FORM_ID_VALUE: u32 = 0x0086_5db0;
/// `BGSSaveGameBuffer::StartVariableSizedValue` (Xbox PDB), `(buffer)`:
/// the position to patch the size at.
const START_VARIABLE_SIZED_VALUE: u32 = 0x0086_5f20;
/// `BGSSaveGameBuffer::SaveVariableSizedValue_ov2` (Xbox PDB), `(buffer,
/// size, position)`.
const SAVE_VARIABLE_SIZED_VALUE: u32 = 0x0086_5ff0;
/// `ActorPackage::SaveGame` (Xbox PDB), `(package, buffer)`.
const ACTOR_PACKAGE_SAVE_GAME: u32 = 0x008c_65d0;
/// extradatalist.cpp, `(buffer, out)`: the save kind word at +0x17 of the
/// buffer, stored in `out`, which is answered.
const BUFFER_SAVE_KIND: u32 = 0x0042_8110;
/// extradatalist.cpp, `(kinds, mask)`: whether the word has a bit of
/// `mask`.
const KIND_HAS_BITS: u32 = 0x0042_80f0;
/// animation.cpp, `(animation, buffer)`: saves the animation block.
const ANIMATION_SAVE_GAME: u32 = 0x0049_ab40;
/// `ActiveEffect::SaveActiveEffectList` (Xbox PDB), cdecl `(buffer, list)`.
const ACTIVE_EFFECTS_SAVE: u32 = 0x0080_6a10;
/// `MagicItem::GetMagicItemFormID` (Xbox PDB), `(item)`.
const MAGIC_ITEM_FORM_ID: u32 = 0x0040_a1e0;
/// `MagicTarget::GetMagicTargetFormID` (Xbox PDB), `(target)`.
const MAGIC_TARGET_FORM_ID: u32 = 0x0082_54c0;
/// `QueuedItem::SaveGame` (Xbox PDB), `(item, buffer)`.
const QUEUED_ITEM_SAVE_GAME: u32 = 0x0091_3d60;

/// Saves `size` bytes of the process at `offset`.
fn save_field(e: &mut Engine, buffer: u32, address: u32, size: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(address),
            crate::word_as(size),
            crate::word_as(0u32)
        )
    );
}

// Typed from 00926a20
/// `MiddleHighProcess::SaveGame_ov2` (Xbox PDB): `(process, buffer)`.
/// After `MiddleLowProcess::SaveGame_ov2` (`0092ea30`) writes the
/// process's fields in save order (+0x134, +0x135, +0x168, +0x170,
/// +0x174, +0x108, +0x1DA, +0xFC (12 bytes), +0xDC, +0x13D, +0x144,
/// +0x156, +0x154 (2 bytes), +0x148 (12 bytes), +0x13C, +0xE0, +0x188,
/// +0x189, +0xD8, +0x18B, +0x1D0, +0x1D4, +0x1D8, +0x1D9, +0x228, +0x22A
/// (2 bytes), +0x1A8, +0xE1, +0x190, +0x198, +0x19C, +0x19D, +0x234,
/// +0x238, +0x23C, +0x244, +0x110), the form ids at +0x10C, +0x194,
/// +0x158 and +0x140, the word after the head node of +0x118 and the
/// counted id list at +0xC8 (the count patched in afterwards). Then the
/// package (`008c65d0`), the animation block as a counted value when the
/// buffer's reference (slot +0x08) exists and the buffer's save kind has
/// bit 0x10000000, the active effects (`00806a10` with +0x1B8), the form
/// ids of the magic items at +0x164 and +0x160 and the magic target at
/// +0x1BC (0 for none), and the queued items of the list at +0x230
/// (`QueuedItem::SaveGame`) as a counted value.
pub fn middle_high_process_save_game_ov2(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    buffer: u32,
) {
    let p = this.addr();
    let reference = e.vcall(buffer, 0x8, &[]).u32();
    typed_call!(
        crate::ai::FAMILY,
        0x0092_ea30,
        crate::ai::middle_low_process::save_game_buffer(
            e,
            crate::word_as(p),
            crate::word_as(buffer)
        )
    );
    for (offset, size) in [
        (0x134u32, 1u32),
        (0x135, 1),
        (0x168, 1),
        (0x170, 4),
        (0x174, 4),
        (0x108, 4),
        (0x1da, 1),
        (0xfc, 0xc),
        (0xdc, 4),
        (0x13d, 1),
        (0x144, 1),
        (0x156, 1),
        (0x154, 2),
        (0x148, 0xc),
        (0x13c, 1),
        (0xe0, 1),
        (0x188, 1),
        (0x189, 1),
        (0xd8, 4),
        (0x18b, 1),
        (0x1d0, 4),
        (0x1d4, 4),
        (0x1d8, 1),
        (0x1d9, 1),
        (0x228, 1),
        (0x22a, 2),
        (0x1a8, 4),
        (0xe1, 1),
        (0x190, 4),
        (0x198, 4),
        (0x19c, 1),
        (0x19d, 1),
        (0x234, 4),
        (0x238, 4),
        (0x23c, 4),
        (0x244, 4),
        (0x110, 1),
    ] {
        save_field(e, buffer, p + offset, size);
    }
    for offset in [0x10cu32, 0x194, 0x158, 0x140] {
        let form = e.mem.u32(p + offset);
        typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(
                e,
                crate::word_as(buffer),
                crate::word_as(form),
                crate::word_as(0u32)
            )
        );
    }
    e.with_stack(4, |e, head_next| {
        e.mem.set_u32(head_next.addr(), 0);
        if e.mem.u32(p + 0x118) != 0 {
            let head = e.mem.u32(p + 0x118);
            let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, head));
            e.mem.set_u32(head_next.addr(), next);
        }
        save_field(e, buffer, head_next.addr(), 4);
    });
    let mut count = 0u32;
    let position = typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    )
    .into_ret()
    .u32();
    let mut node = p + 0xc8;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        if item != 0 {
            typed_call!(
                crate::save::FAMILY,
                0x0086_5df0,
                crate::save::refs::save_form_id(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(item),
                    crate::word_as(0u32)
                )
            );
            count = count.wrapping_add(1);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(position)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008c_65d0,
        crate::ai::actor_package::save_game(e, crate::word_as(p + 0xe4), crate::word_as(buffer))
    );
    if reference != 0 {
        let kind = e.with_stack(4, |e, out| {
            let out = typed_call!(
                crate::extra_data::FAMILY,
                0x0042_8110,
                crate::extra_data::classes::save_kind_to(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(out)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_80f0,
                crate::extra_data::classes::has_any(
                    e,
                    crate::word_as(out),
                    crate::word_as(0x1000_0000u32)
                )
            )
            .into_ret()
            .bool()
        });
        if kind {
            let position = typed_call!(
                crate::save::FAMILY,
                0x0086_5f20,
                crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
            )
            .into_ret()
            .u32();
            let before = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, buffer));
            let animation = e.mem.u32(p + 0x1c0);
            typed_call!(
                crate::animation::FAMILY,
                0x0049_ab40,
                crate::animation::buffers::fn_0049ab40(
                    e,
                    crate::word_as(animation),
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
                    crate::word_as(position)
                )
            );
        }
    }
    let effects = e.mem.u32(p + 0x1b8);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_6a10,
        crate::magic::active_effect::active_effect_save_active_effect_list(
            e,
            crate::word_as(buffer),
            crate::word_as(effects)
        )
    );
    for (offset, id_function) in [
        (0x164u32, MAGIC_ITEM_FORM_ID),
        (0x160, MAGIC_ITEM_FORM_ID),
        (0x1bc, MAGIC_TARGET_FORM_ID),
    ] {
        let object = e.mem.u32(p + offset);
        let id = if object != 0 {
            e.call(id_function, &args![object]).u32()
        } else {
            0
        };
        typed_call!(
            crate::save::FAMILY,
            0x0086_5db0,
            crate::save::refs::save_numeric_form_id(
                e,
                crate::word_as(buffer),
                crate::word_as(id),
                crate::word_as(0u32)
            )
        );
    }
    let mut count = 0u32;
    let position = typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    )
    .into_ret()
    .u32();
    let mut node = e.mem.u32(p + 0x230);
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        if item != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0091_3d60,
                crate::ai::process_tasks::queued_item_save_game(
                    e,
                    crate::word_as(item),
                    crate::word_as(buffer)
                )
            );
            count = count.wrapping_add(1);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(position)
        )
    );
}

/// `MiddleLowProcess::LoadGame_ov2` (Xbox PDB), `(process, buffer)`.
const MIDDLE_LOW_LOAD_GAME_OV2: u32 = 0x0092_eaa0;
/// `BGSLoadGameBuffer::LoadFormID` (Xbox PDB), `(buffer)`: the next form id.
const LOAD_FORM_ID_VALUE: u32 = LOAD_FORM_ID;
/// `BGSLoadGameBuffer::LoadFormID_ov2` (Xbox PDB), `(buffer, destination)`.
const LOAD_FORM_ID_INTO: u32 = 0x0086_48e0;
/// `BGSLoadGameBuffer::LoadVariableSizedValue` (Xbox PDB), `(buffer)`.
const LOAD_VARIABLE_SIZED_VALUE: u32 = 0x0086_4a60;
/// `ActorPackage::LoadGame_ov2` (Xbox PDB), `(package, buffer)`.
const ACTOR_PACKAGE_LOAD_GAME_OV2: u32 = 0x008c_6730;
/// middlehighprocess.cpp, `(actor, state)`: called with the saved state
/// byte +0x13D.
const ACTOR_APPLY_FURNITURE_STATE: u32 = 0x0092_0fb0;
/// `BGSSaveLoadGame::QueueSubBuffer` (Xbox PDB), `(save/load game, 0,
/// buffer, 0)`.
const QUEUE_SUB_BUFFER: u32 = 0x0084_a810;
/// `InventoryChanges::GetWornItem` (Xbox PDB), `(changes, 5, 0)`.
const GET_WORN_ITEM: u32 = 0x004c_8c10;
/// `TESObjectREFR` method (tesobjectrefr.cpp), `(actor, item form)`.
const ACTOR_EQUIP_WORN: u32 = 0x0057_1760;
/// `InventoryChanges::GetInventoryChanges` (Xbox PDB), cdecl `(reference)`.
const GET_INVENTORY_CHANGES: u32 = 0x004b_f220;
/// `InventoryChanges::GetObjectCount` (Xbox PDB), `(changes, form)`.
const INVENTORY_GET_OBJECT_COUNT: u32 = 0x004c_8f30;
/// `CombatProcedureAttackMelee::Initialize` (Xbox PDB) as the exe has it
/// on the item change: `(item change, count)`.
const ITEM_CHANGE_SET_COUNT: u32 = 0x006e_cd40;
/// The reference's name text `(reference)` (`0055d520`), and `strstr`
/// (CRT, cdecl `(text, pattern)`) with the text `"Lily"` (`0102fdc8`).
const REFERENCE_NAME: u32 = 0x0055_d520;
const STRSTR: u32 = 0x00ec_7750;
const LILY_TEXT: u32 = 0x0102_fdc8;
/// `Actor::GetAnimation` (Xbox PDB), `(actor)`.
const ACTOR_GET_ANIMATION: u32 = 0x008b_70d0;
/// `Actor::IsWeaponDrawn` (Xbox PDB), `(actor)`.
const ACTOR_IS_WEAPON_DRAWN: u32 = 0x008a_16d0;
/// The global object `0078d200` tests and `0040fba0` releases
/// (`011f11a0`, the lock `Actor::Resurrect` uses).
const ANIMATION_LOCK: u32 = 0x011f_11a0;
const ANIMATION_LOCK_TEST: u32 = 0x0078_d200;
const ANIMATION_LOCK_RELEASE: u32 = 0x0040_fba0;
/// `TESObjectREFR::InitAnimation` (Xbox PDB), `(reference)`.
const REFERENCE_INIT_ANIMATION: u32 = 0x0056_59f0;
/// `ActiveEffect::LoadActiveEffectList` (Xbox PDB), cdecl `(buffer, list)`.
const ACTIVE_EFFECTS_LOAD_OV2: u32 = 0x0080_6a90;
/// A player-character list header constructor `(block)` (`0096a2d0`).
const PLAYER_LIST_CONSTRUCT: u32 = LIST_CONSTRUCT;
/// `QueuedItem::QueuedItem` (this unit, `009139b0`), `(block)`.
const QUEUED_ITEM_CONSTRUCT: u32 = 0x0091_39b0;
/// `QueuedItem::LoadGame` (Xbox PDB), `(item, buffer)`.
const QUEUED_ITEM_LOAD_GAME: u32 = 0x0091_3e80;
/// The RTTI type descriptor of the class `LoadGame_ov2` casts the saved
/// form ids at +0x10C and +0x194 to (`01186a18`).
const TYPE_SAVED_FORM_CLASS: u32 = 0x0118_6a18;

/// Reads `size` bytes of the load buffer into `destination`.
fn load_field(e: &mut Engine, buffer: u32, destination: u32, size: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(destination),
            crate::word_as(size)
        )
    );
}

/// The next form id of the load buffer looked up and cast to the class at
/// `01186a18`.
fn load_cast_form(e: &mut Engine, buffer: u32) -> u32 {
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
    dynamic_cast(e, form, TYPE_TES_FORM, TYPE_SAVED_FORM_CLASS)
}

/// Whether the reference's name contains `"Lily"`.
fn name_has_lily(e: &mut Engine, reference: u32) -> bool {
    let name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(reference))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_7750,
        crate::crt::unplaced_b_g5::strstr(e, crate::word_as(name), crate::word_as(LILY_TEXT))
    )
    .addr()
        != 0
}

// Typed from 00927000
/// `MiddleHighProcess::LoadGame_ov2` (Xbox PDB): `(process, buffer)`.
/// The counterpart of [`middle_high_process_save_game_ov2`]: after
/// `MiddleLowProcess::LoadGame_ov2` (`0092eaa0`) reads the same fields in
/// the same order, with the loaded-version gates (buffer version byte:
/// +0x23C from 10, +0x244 from 3, +0x110 from 7), the form ids at +0x10C
/// and +0x194 (looked up and cast), +0x158 and +0x140, the word at the
/// local, the counted id list at +0xC8 and the package (`008c6730`). When
/// the buffer's reference (slot +0x0C) exists: a sub buffer is queued when
/// the save kind has bit 0x10000000, and when it has bit 0x8000020 and
/// the reference has container changes the worn item is restored through
/// slot +0x160, the item change at +0x114 is equipped (`00571760`,
/// slot +0x3EC), the count of +0x118 is limited to what the player has;
/// for a creature whose name contains `"Lily"` the default worn is
/// initialised instead. Then the active effects, the form ids of +0x164,
/// +0x160 and +0x1BC and, from buffer version 15, the counted queued
/// items of the list at +0x230.
pub fn middle_high_process_load_game_ov2(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    buffer: u32,
) {
    let p = this.addr();
    let actor = e.vcall(buffer, 0xc, &[]).u32();
    typed_call!(
        crate::ai::FAMILY,
        0x0092_eaa0,
        crate::ai::middle_low_process::load_game_buffer(
            e,
            crate::word_as(p),
            crate::word_as(buffer)
        )
    );
    for (offset, size) in [
        (0x134u32, 1u32),
        (0x135, 1),
        (0x168, 1),
        (0x170, 4),
        (0x174, 4),
        (0x108, 4),
        (0x1da, 1),
        (0xfc, 0xc),
        (0xdc, 4),
        (0x13d, 1),
    ] {
        load_field(e, buffer, p + offset, size);
    }
    if actor != 0 {
        let state = u32::from(e.mem.u8(p + 0x13d));
        typed_call!(
            crate::ai::FAMILY,
            0x0092_0fb0,
            crate::ai::fields::middlehighprocess_write_u32_at_1ac(
                e,
                crate::word_as(actor),
                crate::word_as(state)
            )
        );
    }
    for (offset, size) in [(0x144u32, 1u32), (0x156, 1), (0x154, 2), (0x148, 0xc)] {
        load_field(e, buffer, p + offset, size);
    }
    let present = e.with_stack(4, |e, cell| {
        e.mem.set_u8(cell.addr(), 0);
        load_field(e, buffer, cell.addr(), 1);
        e.mem.u8(cell.addr())
    });
    if actor != 0 && present as i8 == 0 && e.mem.u8(p + 0x13c) as i8 != 0 {
        e.vcall(p, 0x420, &args![actor]);
    }
    e.mem.set_u8(p + 0x13c, present);
    for (offset, size) in [
        (0xe0u32, 1u32),
        (0x188, 1),
        (0x189, 1),
        (0xd8, 4),
        (0x18b, 1),
        (0x1d0, 4),
        (0x1d4, 4),
        (0x1d8, 1),
        (0x1d9, 1),
        (0x228, 1),
        (0x22a, 2),
        (0x1a8, 4),
        (0xe1, 1),
        (0x190, 4),
        (0x198, 4),
        (0x19c, 1),
        (0x19d, 1),
        (0x234, 4),
        (0x238, 4),
    ] {
        load_field(e, buffer, p + offset, size);
    }
    if e.vcall(buffer, 0x0, &[]).u8() >= 10 {
        load_field(e, buffer, p + 0x23c, 4);
    }
    if e.vcall(buffer, 0x0, &[]).u8() >= 3 {
        load_field(e, buffer, p + 0x244, 4);
    }
    if e.vcall(buffer, 0x0, &[]).u8() >= 7 {
        load_field(e, buffer, p + 0x110, 1);
    }
    let form = load_cast_form(e, buffer);
    e.mem.set_u32(p + 0x10c, form);
    let form = load_cast_form(e, buffer);
    e.mem.set_u32(p + 0x194, form);
    typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(p + 0x158)
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(p + 0x140)
        )
    );
    let remembered = e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), 0);
        load_field(e, buffer, cell.addr(), 4);
        e.mem.u32(cell.addr())
    });
    let count = typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    )
    .into_ret()
    .u32();
    for _ in 0..count {
        e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), 0);
            typed_call!(
                crate::save::FAMILY,
                0x0086_48e0,
                crate::save::load_game_buffer::load_form_id_into(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(cell)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(p + 0xc8),
                    crate::word_as(cell)
                )
            );
        });
    }
    typed_call!(
        crate::ai::FAMILY,
        0x008c_6730,
        crate::ai::actor_package::load_game_buffer(
            e,
            crate::word_as(p + 0xe4),
            crate::word_as(buffer)
        )
    );
    if actor != 0 {
        let has_sub_buffer = e.with_stack(4, |e, out| {
            let out = typed_call!(
                crate::extra_data::FAMILY,
                0x0042_8110,
                crate::extra_data::classes::save_kind_to(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(out)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_80f0,
                crate::extra_data::classes::has_any(
                    e,
                    crate::word_as(out),
                    crate::word_as(0x1000_0000u32)
                )
            )
            .into_ret()
            .bool()
        });
        if has_sub_buffer {
            let queue: u32 = e.global(SAVE_LOAD_GAME);
            typed_call!(
                crate::save::FAMILY,
                0x0084_a810,
                crate::save::game::bgssaveloadgame_queue_sub_buffer(
                    e,
                    crate::word_as(queue),
                    crate::word_as(0u32),
                    crate::word_as(buffer),
                    crate::word_as(0u32)
                )
            );
        }
    }
    let wants_worn = e.with_stack(4, |e, out| {
        let out = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(out)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(
                e,
                crate::word_as(out),
                crate::word_as(0x0800_0020u32)
            )
        )
        .into_ret()
        .bool()
    });
    if wants_worn {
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
        let changes = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8520,
            crate::extra_data::access::container_changes(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        if changes != 0 {
            let worn = typed_call!(
                crate::forms::FAMILY,
                0x004c_8c10,
                crate::forms::inventory_stacks::worn_item_at_slot(
                    e,
                    crate::word_as(changes),
                    crate::word_as(5u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            // 0092752b: slot 0x1d0 takes no stack word; the pushed 0 is the
            // third word of slot 0x160.
            let model = e.vcall(actor, 0x1d0, &args![]).u32();
            e.vcall(p, 0x160, &args![worn, model, 0u32]);
            let item = e.mem.u32(p + 0x114);
            let form = if item != 0 {
                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item))
            } else {
                0
            };
            // Equip the item change when the actor has a model and is not
            // the "Lily" creature; otherwise (and for a missing item
            // change or model) look at the "Lily" case below.
            let mut equipped = false;
            let has_3d = item != 0 && e.vcall(actor, 0x1d0, &[]).u32() != 0;
            if has_3d {
                let skip = e.vcall(actor, 0x21c, &[]).bool() && name_has_lily(e, actor);
                if !skip {
                    equipped = true;
                    typed_call!(
                        crate::refr_3d::FAMILY,
                        0x0057_1760,
                        crate::refr_3d::equip::fn_00571760(
                            e,
                            crate::word_as(actor),
                            crate::word_as(form)
                        )
                    );
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    e.vcall(process, 0x168, &args![0u32]);
                    let item = e.mem.u32(p + 0x114);
                    let flag = e
                        .call(ITEM_CHANGE_MOD_EFFECT_ACTIVE, &args![item, 2u32])
                        .u8();
                    e.vcall(actor, 0x3ec, &args![form, 0u32, u32::from(flag), 1u32]);
                    if e.mem.u32(p + 0x118) != 0 {
                        let mut wanted = remembered;
                        let player: u32 = e.global(PLAYER);
                        let changes = typed_call!(crate::forms::FAMILY, 0x004b_f220, crate::forms::component_queries::inventory_changes_get_inventory_changes(e, crate::word_as(player))).into_ret().u32();
                        if changes != 0 {
                            let held = e.mem.u32(p + 0x118);
                            let held_form =
                                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held));
                            wanted = typed_call!(
                                crate::dispatch::FAMILY,
                                0x004c_8f30,
                                crate::dispatch::refs::item_count(
                                    e,
                                    crate::word_as(changes),
                                    crate::word_as(held_form)
                                )
                            )
                            .into_ret()
                            .u32();
                        }
                        let held = e.mem.u32(p + 0x118);
                        if wanted < remembered {
                            typed_call!(
                                crate::ai::FAMILY,
                                0x006e_cd40,
                                crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                                    e,
                                    crate::word_as(held),
                                    crate::word_as(wanted)
                                )
                            );
                            // The exe also stores `wanted` into the remembered count here; nothing reads it afterwards.
                        } else {
                            typed_call!(
                                crate::ai::FAMILY,
                                0x006e_cd40,
                                crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                                    e,
                                    crate::word_as(held),
                                    crate::word_as(remembered)
                                )
                            );
                        }
                    }
                }
            }
            if !equipped
                && e.mem.u32(p + 0x114) != 0
                && e.vcall(actor, 0x1d0, &[]).u32() != 0
                && e.vcall(actor, 0x21c, &[]).bool()
                && name_has_lily(e, actor)
            {
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005f_9e00,
                    crate::forms::creature::init_default_worn(
                        e,
                        crate::word_as(base),
                        crate::word_as(actor),
                        crate::word_as(1u32),
                        crate::word_as(1u32),
                        crate::word_as(0u32)
                    )
                );
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                let animation = typed_call!(
                    crate::ai::FAMILY,
                    0x008b_70d0,
                    crate::ai::actor_frame::actor_animation(e, crate::word_as(actor))
                )
                .into_ret()
                .u32();
                let drawn = typed_call!(
                    crate::ai::FAMILY,
                    0x008a_16d0,
                    crate::ai::actor_p3::actor_is_weapon_drawn(e, crate::word_as(actor))
                )
                .into_ret()
                .u8();
                e.vcall(
                    process,
                    0x1cc,
                    &args![u32::from(drawn), 0u32, animation, actor],
                );
                if typed_call!(
                    crate::interface::FAMILY,
                    0x0078_d200,
                    crate::interface::methods::loadingmenu_test_current_thread_id(
                        e,
                        crate::word_as(ANIMATION_LOCK)
                    )
                )
                .into_ret()
                .bool()
                {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_59f0,
                        crate::cell_refs::refr_animation::init_animation(e, crate::word_as(actor))
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_fba0,
                        crate::dispatch::refs::unlock(e, crate::word_as(ANIMATION_LOCK))
                    );
                }
            }
        }
    }
    let effects = e.mem.u32(p + 0x1b8);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_6a90,
        crate::magic::active_effect::active_effect_load_active_effect_list(
            e,
            crate::word_as(buffer),
            crate::word_as(effects)
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(p + 0x164)
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(p + 0x160)
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(p + 0x1bc)
        )
    );
    if e.vcall(buffer, 0x0, &[]).u8() >= 0xf {
        let queued = typed_call!(
            crate::save::FAMILY,
            0x0086_4a60,
            crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
        )
        .into_ret()
        .u32();
        if queued != 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
            )
            .into_ret()
            .u32();
            let list = if block != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_a2d0,
                    crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
                )
                .addr()
            } else {
                0
            };
            e.mem.set_u32(p + 0x230, list);
            for _ in 0..queued {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(0x18u32))
                )
                .into_ret()
                .u32();
                let item = if block != 0 {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0091_39b0,
                        crate::ai::lifecycle::middlehighprocess_construct(e, crate::word_as(block))
                    )
                    .addr()
                } else {
                    0
                };
                typed_call!(
                    crate::ai::FAMILY,
                    0x0091_3e80,
                    crate::ai::middle_high_process::queued_item_load_game(
                        e,
                        crate::word_as(item),
                        crate::word_as(buffer)
                    )
                );
                e.with_stack(4, |e, cell| {
                    e.mem.set_u32(cell.addr(), item);
                    let queue = e.mem.u32(p + 0x230);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005a_e3d0,
                        crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                            e,
                            crate::word_as(queue),
                            crate::word_as(cell)
                        )
                    );
                });
            }
        }
    }
}

/// `LowProcess::InitLoadGame_ov2` (Xbox PDB), `(process, buffer)`.
const LOW_INIT_LOAD_GAME_OV2: u32 = 0x0091_0820;
/// `ActorPackage::InitLoadGame_ov2` (Xbox PDB), `(package, buffer)`.
const ACTOR_PACKAGE_INIT_LOAD_GAME_OV2: u32 = 0x008c_6970;
/// activeeffect.cpp, cdecl `(buffer, effect list)`.
const ACTIVE_EFFECTS_INIT_LOAD_OV2: u32 = 0x0080_6b00;
/// `MiddleHighProcess::SetWeaponFlags` (Xbox PDB, this unit), `(process)`.
const SET_WEAPON_FLAGS: u32 = 0x0091_e780;
/// `QueuedItem` scalar deleting destructor shape (this unit, `00915790`),
/// `(item, 1)`.
const QUEUED_ITEM_DELETE: u32 = 0x0091_5790;
/// `QueuedItem` preload for the buffer's reference (this unit,
/// `00913fb0`), `(item, buffer)`.
const QUEUED_ITEM_PRELOAD: u32 = 0x0091_3fb0;
/// `BaseProcess::FinishLoadGame` (Xbox PDB), `(process, buffer)`.
const BASE_FINISH_LOAD_GAME: u32 = 0x008d_1050;
/// `ActorPackage::FinishLoadGame` (Xbox PDB), `(package, buffer)`.
const ACTOR_PACKAGE_FINISH_LOAD_GAME: u32 = 0x008c_6b20;
/// activeeffect.cpp, cdecl `(buffer, effect list)`.
const ACTIVE_EFFECTS_FINISH_LOAD_OV2: u32 = 0x0080_6b50;
/// The form type byte of a furniture-like form.
const FORM_TYPE_27: u32 = 0x27;

/// Walks the list headed at `head`, keeping the entries `keep` accepts and
/// removing the others (the head with `LIST_REMOVE_HEAD`, the others with
/// `LIST_REMOVE` after the previous kept entry, whose next node is taken
/// afterwards). `keep` gets the node and the item stored in it.
fn filter_list(e: &mut Engine, head: u32, mut keep: impl FnMut(&mut Engine, u32, u32) -> bool) {
    let mut node = head;
    let mut previous = 0;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        if keep(e, node, item) {
            previous = node;
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        } else if previous == 0 {
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(node))
            );
        } else {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(previous),
                    crate::word_as(slot)
                )
            );
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, previous));
        }
    }
}

// Typed from 009278d0
/// `MiddleHighProcess::InitLoadGame_ov2` (Xbox PDB): `(process, buffer)`.
/// With the buffer's reference (slot +0x0C) as the actor: runs
/// `LowProcess::InitLoadGame_ov2` (`00910820`), turns the saved form ids
/// at +0x158 (an `Actor`) and +0x140 (a `TESObjectREFR`) into pointers,
/// resolves the id list at +0xC8 (dropping what does not resolve), runs
/// the package (`008c6970`) and the active effects (`00806b00`). A
/// furniture reference (+0x140) of form type 0x27 in the actor's cell
/// stays; any other, or one in another cell or for an actor that fails
/// slot +0x22C, is dropped through the process's slot +0x84; without a
/// reference the furniture state (+0x13D) is cleared (and the player's
/// furniture state). A reserved marker slot (+0x1A8) is reserved on the
/// target (+0x40). With an actor `SetWeaponFlags` (`0091e780`) runs, then
/// slots +0x6E4 and +0x7A8. The magic items at +0x164 and +0x160 and the
/// target at +0x1BC are resolved by id; from buffer version 15 the queued
/// items of +0x230 are kept when their object is set and preloaded, and
/// deleted otherwise.
pub fn middle_high_process_init_load_game_ov2(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    buffer: u32,
) {
    let p = this.addr();
    let actor = e.vcall(buffer, 0xc, &[]).u32();
    typed_call!(
        crate::ai::FAMILY,
        0x0091_0820,
        crate::ai::low_process::init_load_game_buffer(e, crate::word_as(p), crate::word_as(buffer))
    );
    let id = e.mem.u32(p + 0x158);
    let resolved = if id == 0 {
        0
    } else {
        form_cast(e, id, TYPE_ACTOR)
    };
    e.mem.set_u32(p + 0x158, resolved);
    let id = e.mem.u32(p + 0x140);
    let resolved = if id == 0 {
        0
    } else {
        form_cast(e, id, TYPE_TES_OBJECT_REFR)
    };
    e.mem.set_u32(p + 0x140, resolved);
    filter_list(e, p + 0xc8, |e, node, id| {
        if id == 0 {
            return false;
        }
        let resolved = form_cast(e, id, TYPE_TES_OBJECT_REFR);
        if resolved == 0 {
            return false;
        }
        e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), resolved);
            typed_call!(
                crate::interface::FAMILY,
                0x0072_6c60,
                crate::interface::small_units::fn_00726c60(
                    e,
                    crate::word_as(node),
                    crate::word_as(cell)
                )
            );
        });
        true
    });
    typed_call!(
        crate::ai::FAMILY,
        0x008c_6970,
        crate::ai::actor_package::init_load_game_buffer(
            e,
            crate::word_as(p + 0xe4),
            crate::word_as(buffer)
        )
    );
    let effects = e.mem.u32(p + 0x1b8);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_6b00,
        crate::magic::active_effect::fn_00806b00(
            e,
            crate::word_as(buffer),
            crate::word_as(effects)
        )
    );
    let reference = e.mem.u32(p + 0x140);
    if reference != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
        )
        .into_ret()
        .u32()
            == FORM_TYPE_27
        {
            if actor != 0 {
                let mut drop_reference = e.vcall(actor, 0x22c, &args![0u32]).bool();
                if !drop_reference {
                    let actor_cell = typed_call!(
                        crate::ai_queries::FAMILY,
                        0x008d_6f30,
                        crate::ai_queries::queries::word_at_40(e, crate::word_as(actor))
                    )
                    .into_ret()
                    .u32();
                    let reference = e.mem.u32(p + 0x140);
                    let reference_cell = typed_call!(
                        crate::ai_queries::FAMILY,
                        0x008d_6f30,
                        crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
                    )
                    .into_ret()
                    .u32();
                    drop_reference = actor_cell != reference_cell;
                }
                if drop_reference {
                    e.vcall(p, 0x84, &args![actor]);
                }
            }
        } else {
            e.vcall(p, 0x84, &args![actor]);
        }
    } else if e.mem.u8(p + 0x13d) != 0 {
        e.mem.set_u8(p + 0x13d, 0);
        let player: u32 = e.global(PLAYER);
        if actor == player {
            typed_call!(
                crate::forms::FAMILY,
                0x0050_98c0,
                crate::forms::lifecycle::tesfurniture_set_field_6e4(e, crate::word_as(player))
            );
        }
    }
    let slot = e.mem.u32(p + 0x1a8);
    if (slot as i32) >= 0 && e.mem.u32(p + 0x40) != 0 {
        let target = e.mem.u32(p + 0x40);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8150,
            crate::cell_refs::reference_streams::tes_object_refr_set_marker_reserved(
                e,
                crate::word_as(target),
                crate::word_as(slot),
                crate::word_as(1u32)
            )
        );
    }
    if actor != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0091_e780,
            crate::ai::process_actions::middle_high_process_set_weapon_flags(e, crate::word_as(p))
        );
        e.vcall(p, 0x6e4, &args![actor]);
    }
    if actor != 0 {
        e.vcall(p, 0x7a8, &args![actor]);
    }
    for offset in [0x164u32, 0x160] {
        let id = e.mem.u32(p + offset);
        let resolved = if id == 0 {
            0
        } else {
            typed_call!(
                crate::magic::FAMILY,
                0x0040_a250,
                crate::magic::effect_processing::magic_item_get_magic_item_by_numeric_id(
                    e,
                    crate::word_as(id)
                )
            )
            .into_ret()
            .u32()
        };
        e.mem.set_u32(p + offset, resolved);
    }
    let id = e.mem.u32(p + 0x1bc);
    let resolved = if id == 0 {
        0
    } else {
        typed_call!(
            crate::magic::FAMILY,
            0x0082_5550,
            crate::magic::magic_target::target_by_form_id(e, crate::word_as(id))
        )
        .into_ret()
        .u32()
    };
    e.mem.set_u32(p + 0x1bc, resolved);
    if e.vcall(buffer, 0x0, &[]).u8() >= 0xf {
        let head = e.mem.u32(p + 0x230);
        filter_list(e, head, |e, _node, item| {
            if item == 0 {
                return false;
            }
            if e.mem.u32(item) == 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0091_5790,
                    crate::ai::destroy::middlehighprocess_scalar_deleting_destructor_2(
                        e,
                        crate::word_as(item),
                        crate::word_as(1u32)
                    )
                );
                return false;
            }
            typed_call!(
                crate::ai::FAMILY,
                0x0091_3fb0,
                crate::ai::operations::middlehighprocess_invoke_slot(
                    e,
                    crate::word_as(item),
                    crate::word_as(buffer)
                )
            );
            true
        });
    }
}

// Typed from 00927d70
/// `MiddleHighProcess::FinishLoadGame` (Xbox PDB): `(process, buffer)`.
/// With the buffer's reference (slot +0x0C) as the actor: runs
/// `BaseProcess::FinishLoadGame` (`008d1050`), the package
/// (`008c6b20`) and the active effects (`00806b50`). With a furniture
/// reference (+0x140) in state 4 or 9 the actor is placed on the
/// furniture's marker as `FinishInitLoadGame` does (no check of the
/// index against the marker count); the process's slot +0x84 is called
/// with the actor when the furniture has no markers.
pub fn middle_high_process_finish_load_game(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    buffer: u32,
) {
    let p = this.addr();
    let actor = e.vcall(buffer, 0xc, &[]).u32();
    typed_call!(
        crate::ai::FAMILY,
        0x008d_1050,
        crate::ai::base_process::finish_load_game(e, crate::word_as(p), crate::word_as(buffer))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008c_6b20,
        crate::ai::actor_package::finish_load_game(
            e,
            crate::word_as(p + 0xe4),
            crate::word_as(buffer)
        )
    );
    let effects = e.mem.u32(p + 0x1b8);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_6b50,
        crate::magic::active_effect::active_effect_finish_load_active_effect_list(
            e,
            crate::word_as(buffer),
            crate::word_as(effects)
        )
    );
    let reference = e.mem.u32(p + 0x140);
    if reference != 0 {
        let state = e.mem.u8(p + 0x13d);
        if state == 4 || state == 9 {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
            let model = e.vcall(reference, 0x1d0, &[]).u32();
            let markers = typed_call!(
                crate::scene::FAMILY,
                0x00c5_4400,
                crate::scene::bsfurnituremarker::bs_furniture_marker_find(e, crate::word_as(model))
            )
            .into_ret()
            .u32();
            if markers == 0 {
                e.vcall(p, 0x84, &args![actor]);
            } else {
                finish_load_place_on_marker(e, p, actor, reference, base, markers, false);
            }
        }
    }
}

/// `MiddleLowProcess::Revert_ov2` (Xbox PDB), `(process, reverter)`.
const MIDDLE_LOW_REVERT_OV2: u32 = 0x0092_eb00;
/// `(buffer, out)`: stores the word at +0x2C of the object in `out` and
/// answers `out` (the engine has it as `fn_0042ce30`).
const BUFFER_FLAGS_B: u32 = 0x0042_ce30;
/// `ActorPackage::Revert_ov2` shape (actorpackage.cpp), `(package,
/// reverter)`.
const ACTOR_PACKAGE_REVERT_OV2: u32 = 0x008c_6c80;
/// animation.cpp, `(animation, reverter)`.
const ANIMATION_REVERT_OV2: u32 = 0x0049_bb70;
/// activeeffect.cpp, cdecl `(reverter, effect list)`.
const ACTIVE_EFFECTS_REVERT_OV2: u32 = 0x0080_6ba0;
/// `(object)`: whether bit 2 of the word at +0x28 is set (tesobjectrefr.cpp).
const OBJECT_FLAG_4: u32 = 0x0056_2d00;
/// The deferred-hide-limb entry destructor `(entry, 1)` (this unit,
/// [`fn_00914ab0`]).
const DEFERRED_HIDE_LIMB_DELETE: u32 = 0x0091_4ab0;

// Typed from 009280f0
/// `MiddleHighProcess::Revert_ov2` (Xbox PDB): `(process, reverter)`.
/// After `MiddleLowProcess::Revert_ov2` (`0092eb00`): when the reverter's
/// word at +0x2C has a bit of 0x8000020 the process's slots +0x160 (0, 0,
/// 0), +0x168, +0x16C and +0x164 run with 0 and +0x16C is cleared. Reverts
/// the package (`008c6c80`), takes the reverter's slot +0x0C as the actor
/// (slot +0x4C0 with (actor, 0, 0, 0x7F) for one), resets every saved
/// field to its initial value (the lists at +0xC8 and +0xD0 emptied,
/// -1.0 for the float at +0x198, three words at +0x1C4 cleared), reverts
/// the animation (`0049bb70`, for bit 0x10000000 with +0x1C0 set) and the
/// active effects (`00806ba0`), deletes the entries of the deferred hide
/// limb list at +0x1B0, and runs slot +0x180; with an actor and the
/// reverter's flag `00562d00` slot +0x420 runs with the actor.
pub fn middle_high_process_revert_ov2(e: &mut Engine, this: Ptr<MiddleHighProcess>, reverter: u32) {
    let p = this.addr();
    typed_call!(
        crate::ai::FAMILY,
        0x0092_eb00,
        crate::ai::middle_low_process::revert_buffer(
            e,
            crate::word_as(p),
            crate::word_as(reverter)
        )
    );
    let wants_reset = e.with_stack(4, |e, out| {
        let out = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce30,
            crate::extra_data::classes::buffer_flags_to(
                e,
                crate::word_as(reverter),
                crate::word_as(out)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(
                e,
                crate::word_as(out),
                crate::word_as(0x0800_0020u32)
            )
        )
        .into_ret()
        .bool()
    });
    if wants_reset {
        e.vcall(p, 0x160, &args![0u32, 0u32, 0u32]);
        e.vcall(p, 0x168, &args![0u32]);
        e.vcall(p, 0x16c, &args![0u32]);
        e.vcall(p, 0x164, &args![0u32]);
        e.mem.set_u32(p + 0x16c, 0);
    }
    typed_call!(
        crate::ai::FAMILY,
        0x008c_6c80,
        crate::ai::actor_package::revert(e, crate::word_as(p + 0xe4), crate::word_as(reverter))
    );
    let actor = e.vcall(reverter, 0xc, &[]).u32();
    if actor != 0 {
        e.vcall(p, 0x4c0, &args![actor, 0u32, 0u32, 0x7fu32]);
    }
    e.mem.set_u32(p + 0x140, 0);
    e.mem.set_u8(p + 0x144, 0x7f);
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(p + 0xc8))
    );
    e.mem.set_u8(p + 0x124, 0);
    e.mem.set_u8(p + 0x125, 0);
    e.mem.set_u8(p + 0x126, 0);
    e.mem.set_u32(p + 0x158, 0);
    e.mem.set_u32(p + 0x15c, 0);
    e.mem.set_u8(p + 0x135, 0);
    e.mem.set_u8(p + 0x134, 0);
    e.mem.set_f32(p + 0xd8, 0.0);
    e.mem.set_u8(p + 0x1da, 0);
    e.mem.set_u32(p + 0x108, 0);
    e.mem.set_f32(p + 0xdc, 0.0);
    e.mem.set_u8(p + 0x168, 0);
    e.mem.set_u32(p + 0x16c, 0);
    e.mem.set_f32(p + 0x170, 1.0);
    e.mem.set_f32(p + 0x174, 0.0);
    e.mem.set_u32(p + 0x184, 0);
    e.mem.set_u8(p + 0x180, 0);
    e.mem.set_u8(p + 0xe0, 0);
    e.mem.set_u8(p + 0x188, 0);
    e.mem.set_u8(p + 0x189, 0);
    e.mem.set_u8(p + 0x17c, 0);
    e.mem.set_u8(p + 0x17d, 0);
    e.mem.set_u8(p + 0x17e, 0);
    e.mem.set_u8(p + 0x17f, 0);
    e.mem.set_u32(p + 0x68, 0);
    e.mem.set_u8(p + 0x18a, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(p + 0xd0))
    );
    e.mem.set_u16(p + 0x22a, 2);
    e.mem.set_u32(p + 0x1a8, u32::MAX);
    e.mem.set_u32(p + 0x22c, 0);
    e.mem.set_u8(p + 0xe1, 0);
    e.mem.set_u32(p + 0x190, u32::MAX);
    // The float is copied through the x87 stack (`FLD`/`FSTP`).
    let minus_one = x87_quiet(e.global::<f32>(MINUS_ONE));
    e.mem.set_f32(p + 0x198, minus_one);
    e.mem.set_u8(p + 0x19c, 0);
    e.mem.set_u8(p + 0x19d, 0);
    e.mem.set_u32(p + 0x1a4, 0);
    e.mem.set_f32(p + 0x234, 0.0);
    e.mem.set_f32(p + 0x238, 0.0);
    e.mem.set_f32(p + 0x23c, 0.0);
    e.mem.set_u32(p + 0x244, u32::MAX);
    e.mem.set_u8(p + 0x110, 0);
    e.mem.set_u32(p + 0x248, 0);
    e.mem.set_u32(p + 0x24c, 0);
    e.mem.set_u32(p + 0x250, 0);
    e.mem.set_u32(p + 0x10c, 0);
    e.mem.set_u32(p + 0x194, 0);
    for index in 0..3u32 {
        e.mem.set_u32(p + 0x1c4 + index * 4, 0);
    }
    let reverts_animation = e.with_stack(4, |e, out| {
        let out = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce30,
            crate::extra_data::classes::buffer_flags_to(
                e,
                crate::word_as(reverter),
                crate::word_as(out)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(
                e,
                crate::word_as(out),
                crate::word_as(0x1000_0000u32)
            )
        )
        .into_ret()
        .bool()
    });
    if reverts_animation && e.mem.u32(p + 0x1c0) != 0 {
        let animation = e.mem.u32(p + 0x1c0);
        typed_call!(
            crate::animation::FAMILY,
            0x0049_bb70,
            crate::animation::bs_group::fn_0049bb70(
                e,
                crate::word_as(animation),
                crate::word_as(reverter)
            )
        );
    }
    let effects = e.mem.u32(p + 0x1b8);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_6ba0,
        crate::magic::active_effect::active_effect_revert_active_effect_list(
            e,
            crate::word_as(reverter),
            crate::word_as(effects)
        )
    );
    while !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, p + 0x1b0)
    ) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p + 0x1b0));
        let entry = e.mem.u32(slot);
        if entry != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0091_4ab0,
                crate::ai::destroy::middlehighprocess_scalar_deleting_destructor_1(
                    e,
                    crate::word_as(entry),
                    crate::word_as(1u32)
                )
            );
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(p + 0x1b0))
        );
    }
    e.vcall(p, 0x180, &[]);
    if actor != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_2d00,
            crate::cell_refs::fields::tesobjectrefr_test_bit_2_at_28(e, crate::word_as(reverter))
        )
        .into_ret()
        .bool()
    {
        e.vcall(p, 0x420, &args![actor]);
    }
}

// Typed from 00928880
/// `MiddleHighProcess::SaveCharController_ov2` (Xbox PDB): `(process,
/// buffer)`. The same record as [`middle_high_process_save_char_controller`]
/// written through the save buffer (`SAVE_DATA` with the buffer's reference,
/// slot +0x08, as the actor): the controller's saved word (1 byte), +0x520
/// (1 byte), the state flags (4), the position (12, when flag 0x800 is set),
/// the 16 byte values at +0x4F0 and +0x500, the linear velocity (12), then
/// +0x540/+0x544 (with an actor) or +0x54C, and +0x548, +0x550, +0x558.
/// Nothing is written without a controller (slot +0x28C) or for an actor
/// whose slot +0x22C is true.
pub fn middle_high_process_save_char_controller_ov2(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    buffer: u32,
) {
    let p = this.addr();
    let actor = e.vcall(buffer, 0x8, &[]).u32();
    let controller = e.vcall(p, 0x28c, &[]).u32();
    if controller == 0 {
        return;
    }
    if actor != 0 && e.vcall(actor, 0x22c, &args![0u32]).bool() {
        return;
    }
    e.with_stack(0x24, |e, locals| {
        let cell = locals.addr();
        let position = cell + 4;
        let velocity = cell + 0x10;
        let saved = typed_call!(
            crate::dispatch::FAMILY,
            0x00ca_9600,
            crate::dispatch::lifecycle::get_field_10(e, crate::word_as(controller + 0x3e0))
        )
        .into_ret()
        .u8();
        e.mem.set_u8(cell, saved);
        save_field(e, buffer, cell, 1);
        let value = e.mem.u8(controller + 0x520);
        e.mem.set_u8(cell, value);
        save_field(e, buffer, cell, 1);
        let flags = controller_state_flags(e, controller, u32::MAX);
        e.mem.set_u32(cell, flags);
        save_field(e, buffer, cell, 4);
        if flags & 0x800 != 0 {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
            typed_call!(
                crate::magic::FAMILY,
                0x0081_2b00,
                crate::magic::magic_bolt_projectile::bhk_character_controller_get_position(
                    e,
                    crate::word_as(controller),
                    crate::word_as(position)
                )
            );
            save_field(e, buffer, position, 0xc);
        }
        save_field(e, buffer, controller + 0x4f0, 0x10);
        save_field(e, buffer, controller + 0x500, 0x10);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, velocity));
        typed_call!(
            crate::scene::FAMILY,
            0x0066_ca00,
            crate::scene::tree_contacts::character_velocity(
                e,
                crate::word_as(controller),
                crate::word_as(velocity)
            )
        );
        save_field(e, buffer, velocity, 0xc);
        if actor != 0 {
            save_field(e, buffer, controller + 0x540, 4);
            save_field(e, buffer, controller + 0x544, 4);
        } else {
            save_field(e, buffer, controller + 0x54c, 4);
        }
        save_field(e, buffer, controller + 0x548, 4);
        save_field(e, buffer, controller + 0x550, 4);
        save_field(e, buffer, controller + 0x558, 4);
    });
}
/// `MobileObject` reference position getter used on the controller: the
/// value `00458b20` answers (no arguments; the engine map has no name).
const CONTROLLER_NEXT_VALUE: u32 = 0x0045_8b20;
/// `(controller, value)` (`0080fb00`, the engine map has no name); the
/// answer is not used here.
const CONTROLLER_APPLY_VALUE: u32 = 0x0080_fb00;
/// `(out, x, y, z, w)` constructor of a 16 byte value (`005532a0`, the
/// engine map has no name).
const CONSTRUCT_QUATERNION: u32 = 0x0055_32a0;

// Typed from 00928a50
/// `MiddleHighProcess::LoadCharController` (Xbox PDB): `(process, buffer)`,
/// reading what [`middle_high_process_save_char_controller_ov2`] wrote
/// (`LOAD_DATA` on the buffer; the buffer's reference, slot +0x0C, is the
/// actor). With a controller (slot +0x28C): sets the movement mode
/// (`008e2680`) from a byte, reads +0x520 (a byte), the state flags
/// (cleared with -1, then set), the position (12, when flag 0x800 is set,
/// set with `005620e0`), `SetChaseBip(0)` for an actor whose slot +0x214
/// answers 0, the 16 byte values at +0x4F0 and +0x500, the linear velocity
/// (`00926980`), +0x540/+0x544 (with an actor) or +0x54C, then +0x548,
/// +0x550 and +0x558. For an actor in state 4 or 9 (slot +0x214) the flag
/// 0x8000000 is set when slot +0x2B4 answers true for the furniture marker,
/// the movement mode reset to 0, and `00928d00` receives the 16 byte value
/// built by `005532a0` with (0.0, 0.0, 1.0, 0.0) after `0080fb00` ran with
/// `00458b20`'s answer.
pub fn middle_high_process_load_char_controller(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    buffer: u32,
) {
    let p = this.addr();
    let actor = e.vcall(buffer, 0xc, &[]).u32();
    let controller = e.vcall(p, 0x28c, &[]).u32();
    if controller == 0 {
        return;
    }
    e.with_stack(0x40, |e, locals| {
        let cell = locals.addr();
        let position = cell + 8;
        let velocity = cell + 0x14;
        let value = cell + 0x20;
        e.mem.set_u8(cell, 0);
        typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(cell), crate::word_as(1u32)));
        let mode = e.mem.u8(cell) as u32;
        typed_call!(crate::ai::FAMILY, 0x008e_2680, crate::ai::actor_p7::set_word_3f0(e, crate::word_as(controller), crate::word_as(mode)));
        e.mem.set_u8(cell, 0);
        typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(cell), crate::word_as(1u32)));
        let word = e.mem.u8(cell) as u32;
        e.mem.set_u32(controller + 0x520, word);
        e.mem.set_u32(cell, 0);
        typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(cell), crate::word_as(4u32)));
        let flags = e.mem.u32(cell);
        typed_call!(crate::env::FAMILY, 0x0062_96b0, crate::env::loadedareabound::fn_006296b0(e, crate::word_as(controller + 0x410), crate::word_as(u32::MAX)));
        typed_call!(crate::env::FAMILY, 0x0062_9670, crate::env::loadedareabound::fn_00629670(e, crate::word_as(controller + 0x410), crate::word_as(flags), crate::word_as(1u32)));
        if flags & 0x800 != 0 {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
            typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(position), crate::word_as(0xcu32)));
            typed_call!(crate::cell_refs::FAMILY, 0x0056_20e0, crate::cell_refs::object_refr::bhk_character_controller_set_position(e, crate::word_as(controller), crate::word_as(position)));
        }
        if actor != 0 && e.vcall(actor, 0x214, &[]).u32() == 0 {
            typed_call!(crate::ai::FAMILY, 0x0093_1fb0, crate::ai::mobile_object::set_chase_bip(e, crate::word_as(actor), crate::word_as(0u32)));
        }
        typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(controller + 0x4f0), crate::word_as(0x10u32)));
        typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(controller + 0x500), crate::word_as(0x10u32)));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, velocity));
        typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(velocity), crate::word_as(0xcu32)));
        e.inline_helper()
            .call(0x0092_6980, &engine_core::args![controller, velocity]);
        if actor != 0 {
            typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(controller + 0x540), crate::word_as(4u32)));
            typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(controller + 0x544), crate::word_as(4u32)));
        } else {
            typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(controller + 0x54c), crate::word_as(4u32)));
        }
        typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(controller + 0x548), crate::word_as(4u32)));
        typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(controller + 0x550), crate::word_as(4u32)));
        typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(controller + 0x558), crate::word_as(4u32)));
        let state = if actor != 0 {
            e.vcall(actor, 0x214, &[]).u32()
        } else {
            0
        };
        if state == 4 || state == 9 {
            let marker_byte = typed_call!(crate::forms::FAMILY, 0x0050_94b0, crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(p + 0x148))).into_ret().u32();
            let reference = e.mem.u32(p + 0x140);
            if e.vcall(p, 0x2b4, &args![reference, marker_byte]).u8() != 0 {
                typed_call!(crate::env::FAMILY, 0x0062_9670, crate::env::loadedareabound::fn_00629670(e, crate::word_as(controller + 0x410), crate::word_as(0x0800_0000u32), crate::word_as(1u32)));
            }
            typed_call!(crate::ai::FAMILY, 0x008e_2680, crate::ai::actor_p7::set_word_3f0(e, crate::word_as(controller), crate::word_as(0u32)));
            let next = engine_core::typed_call!(crate::scene::FAMILY, 0x0045_8b20, crate::scene::frame::zero_vector(e)).addr();
            typed_call!(crate::magic::FAMILY, 0x0080_fb00, crate::magic::magic_ball_projectile::fn_0080fb00(e, crate::word_as(controller), crate::word_as(next)));
            typed_call!(crate::cell_refs::FAMILY, 0x0055_32a0, crate::cell_refs::cell_state::create_vector(e, crate::word_as(value), crate::word_as(0.0f32), crate::word_as(0.0f32), crate::word_as(1.0f32), crate::word_as(0.0f32)));
            typed_call!(crate::dispatch::FAMILY, 0x0092_8d00, crate::dispatch::forward::middlehighprocess_forward_to_member_controller_set_value_450(e, crate::word_as(controller), crate::word_as(value)));
        }
    });
}

/// `(process lists, actor)`: the magic shader effect found for the actor
/// (`00974cb0`, the engine map has no name); 0 for none.
const PROCESS_LISTS_FIND_EFFECT: u32 = 0x0097_4cb0;
/// `ProcessLists::FindAndCleanupWeaponShaderHitEffect` (Xbox PDB),
/// `(process lists, actor, effect form)`.
const PROCESS_LISTS_FIND_WEAPON_EFFECT: u32 = 0x0097_4db0;
/// `ProcessLists::AddTempEffect` (Xbox PDB), `(process lists, effect)`.
const PROCESS_LISTS_ADD_TEMP_EFFECT: u32 = 0x0097_3fd0;
/// `TESEnchantableForm::GetFormEnchanting` (Xbox PDB), cdecl `(form)`.
const FORM_ENCHANTING: u32 = 0x004b_e330;
/// `(item change)`: the float the enchantment is checked against (answers
/// in ST0; the engine map has no name).
const ITEM_CHARGE: u32 = 0x004b_d350;
/// `MagicItem::GetAVEffect` (Xbox PDB), `(enchantment + 0x18, 0)`.
const MAGIC_ITEM_GET_AV_EFFECT: u32 = 0x0040_a300;
/// `(effect setting)`: its form (`00407840`, the engine map has no name).
const EFFECT_SETTING_FORM: u32 = 0x0040_7840;
/// The allocator of the effect objects, `(size)`.
const EFFECT_ALLOCATE: u32 = 0x00aa_13e0;
/// Constructor of the 0x6C byte shader hit effect `(object, actor, effect
/// form, -1.0)` (`0081f580`, the engine map has no name).
const SHADER_EFFECT_CONSTRUCT: u32 = 0x0081_f580;
/// `(player)`: whether the player has a shader effect slot (`00490f80`, the
/// engine map has no name).
const PLAYER_HAS_SHADER_SLOT: u32 = 0x0049_0f80;
/// `(player)`: the player's current shader effect (`00820bf0`, the engine
/// map has no name).
const PLAYER_SHADER_EFFECT: u32 = 0x0082_0bf0;
/// The float 100.0 the effect's timer is set to.
const SHADER_EFFECT_TIMER: u32 = 0x0101_6410;

/// Calls the object's deleting destructor (slot 0 with 1).
fn delete_object(e: &mut Engine, object: u32) {
    if object != 0 {
        e.vcall(object, 0x0, &args![1u32]);
    }
}

// Typed from 00928d90
/// `MiddleHighProcess::RefreshMagicShaderEffects` (Xbox PDB): `(process,
/// actor)`. With +0x17D set, slot +0xC4 of the actor's magic shader effect
/// (`00974cb0`) runs. With +0x17E set: slot +0x578 runs with 0 and, when the
/// actor's saved acquire object (`008d8520`) has a slot +0x148 answer whose
/// change form has an enchantment with a charge check (slot +8 of the
/// enchantment's object at +0x24 with the actor, answering at most
/// `004bd350`) and an effect setting form, slot +0x578 runs with that form.
/// The weapon shader hit effect of slot +0x574 (`00974db0`) is refreshed, or
/// a new one (0x6C bytes, `0081f580`, flag set with `00929260`, timer 100.0
/// when +0x17F is set) is started and added (`00973fd0`). For the player
/// (when `00490f80` says so) the shader effect kept at the player
/// (`00820bf0`, `00929220`) is replaced, created or deleted to match slot
/// +0x574. All four flags +0x17C to +0x17F are cleared.
pub fn middle_high_process_refresh_magic_shader_effects(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) {
    let p = this.addr();
    if e.mem.u8(p + 0x17d) != 0 {
        let effect = typed_call!(
            crate::ai::FAMILY,
            0x0097_4cb0,
            crate::ai::process_lists::fn_00974cb0(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u32();
        if effect != 0 {
            e.vcall(effect, 0xc4, &[]);
        }
    }
    if e.mem.u8(p + 0x17e) != 0 {
        e.vcall(p, 0x578, &args![0u32]);
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
            let acquired = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            if e.vcall(acquired, 0x148, &[]).u32() != 0 {
                let item = e.vcall(p, 0x148, &[]).u32();
                let change_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
                let enchanting = typed_call!(
                    crate::forms::FAMILY,
                    0x004b_e330,
                    crate::forms::methods::tes_enchantable_form_get_form_enchanting(
                        e,
                        crate::word_as(change_form)
                    )
                )
                .into_ret()
                .u32();
                if enchanting != 0 {
                    let acquired =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                    let item = e.vcall(acquired, 0x148, &[]).u32();
                    let charge = typed_call!(
                        crate::forms::FAMILY,
                        0x004b_d350,
                        crate::forms::component_queries::item_change_get_charge(
                            e,
                            crate::word_as(item)
                        )
                    )
                    .into_ret()
                    .f64();
                    let value = e.vcall(enchanting + 0x24, 8, &args![actor]).f64();
                    if value <= charge {
                        let av_effect = typed_call!(
                            crate::magic::FAMILY,
                            0x0040_a300,
                            crate::magic::effect_updates::magic_item_get_av_effect(
                                e,
                                crate::word_as(enchanting + 0x18),
                                crate::word_as(0u32)
                            )
                        )
                        .into_ret()
                        .u32();
                        if av_effect != 0
                            && typed_call!(
                                crate::magic::FAMILY,
                                0x0040_7840,
                                crate::magic::effect_setting::enchant_effect(
                                    e,
                                    crate::word_as(av_effect)
                                )
                            )
                            .into_ret()
                            .u32()
                                != 0
                        {
                            let form = typed_call!(
                                crate::magic::FAMILY,
                                0x0040_7840,
                                crate::magic::effect_setting::enchant_effect(
                                    e,
                                    crate::word_as(av_effect)
                                )
                            )
                            .into_ret()
                            .u32();
                            e.vcall(p, 0x578, &args![form]);
                        }
                    }
                }
            }
        }
        let mut started_untimed = false;
        let form = e.vcall(p, 0x574, &[]).u32();
        let existing = typed_call!(
            crate::ai::FAMILY,
            0x0097_4db0,
            crate::ai::process_lists::processlists_find_and_cleanup_weapon_shader_hit_effect(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(actor),
                crate::word_as(form)
            )
        )
        .into_ret()
        .u32();
        if existing != 0 {
            e.vcall(existing, 0xc4, &[]);
        } else if e.vcall(p, 0x574, &[]).u32() != 0 {
            let memory = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x6cu32))
            )
            .into_ret()
            .u32();
            let effect = if memory != 0 {
                let rate = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
                let form = e.vcall(p, 0x574, &[]).u32();
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0081_f580,
                    crate::magic::shader_hit_effect::fn_0081f580(
                        e,
                        crate::word_as(memory),
                        crate::word_as(actor),
                        crate::word_as(form),
                        crate::word_as(rate)
                    )
                )
                .addr()
            } else {
                0
            };
            typed_call!(
                crate::game_update::FAMILY,
                0x0092_9260,
                crate::game_update::cell_frame::terrain_set_flag(
                    e,
                    crate::word_as(effect),
                    crate::word_as(1u8)
                )
            );
            if e.mem.u8(p + 0x17f) != 0 {
                let timer = x87_quiet(e.global::<f32>(SHADER_EFFECT_TIMER));
                typed_call!(
                    crate::ai::FAMILY,
                    0x0092_9240,
                    crate::ai::fields::middlehighprocess_write_f32_at_34(
                        e,
                        crate::word_as(effect),
                        crate::word_as(timer)
                    )
                );
            }
            if e.vcall(effect, 0xc4, &[]).u8() != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0097_3fd0,
                    crate::ai::process_lists::add_temp_effect(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(effect)
                    )
                );
                if e.mem.u8(p + 0x17f) == 0 {
                    started_untimed = true;
                }
            }
        }
        let player: u32 = e.global(PLAYER);
        if actor == player
            && typed_call!(
                crate::animation::FAMILY,
                0x0049_0f80,
                crate::animation::anim_object::player_pointer_at_69c(e, crate::word_as(player))
            )
            .addr()
                != 0
        {
            let wanted = e.vcall(p, 0x574, &[]).u32();
            let mut current = typed_call!(
                crate::magic::FAMILY,
                0x0082_0bf0,
                crate::magic::fields::magicshaderhiteffect_read_u32_at_6a4(
                    e,
                    crate::word_as(player)
                )
            )
            .into_ret()
            .u32();
            if wanted == 0 {
                if current != 0 {
                    delete_object(e, current);
                    current = 0;
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0092_9220,
                        crate::ai::fields::middlehighprocess_write_u32_at_6a4(
                            e,
                            crate::word_as(player),
                            crate::word_as(0u32)
                        )
                    );
                }
            } else {
                if current != 0
                    && typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, current))
                        != wanted
                {
                    delete_object(e, current);
                    current = 0;
                }
                if current == 0 {
                    let memory = typed_call!(
                        crate::crt::FAMILY,
                        0x00aa_13e0,
                        crate::crt::ni_file::allocate(e, crate::word_as(0x6cu32))
                    )
                    .into_ret()
                    .u32();
                    current = if memory != 0 {
                        let rate = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
                        engine_core::typed_call!(
                            crate::magic::FAMILY,
                            0x0081_f580,
                            crate::magic::shader_hit_effect::fn_0081f580(
                                e,
                                crate::word_as(memory),
                                crate::word_as(player),
                                crate::word_as(wanted),
                                crate::word_as(rate)
                            )
                        )
                        .addr()
                    } else {
                        0
                    };
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0092_9260,
                        crate::game_update::cell_frame::terrain_set_flag(
                            e,
                            crate::word_as(current),
                            crate::word_as(1u8)
                        )
                    );
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0092_9220,
                        crate::ai::fields::middlehighprocess_write_u32_at_6a4(
                            e,
                            crate::word_as(player),
                            crate::word_as(current)
                        )
                    );
                    if !started_untimed {
                        let timer = x87_quiet(e.global::<f32>(SHADER_EFFECT_TIMER));
                        typed_call!(
                            crate::ai::FAMILY,
                            0x0092_9240,
                            crate::ai::fields::middlehighprocess_write_f32_at_34(
                                e,
                                crate::word_as(current),
                                crate::word_as(timer)
                            )
                        );
                    }
                }
            }
            if current != 0 && e.vcall(current, 0xc4, &[]).u8() == 0 {
                delete_object(e, current);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0092_9220,
                    crate::ai::fields::middlehighprocess_write_u32_at_6a4(
                        e,
                        crate::word_as(player),
                        crate::word_as(0u32)
                    )
                );
            }
        }
    }
    e.mem.set_u8(p + 0x17c, 0);
    e.mem.set_u8(p + 0x17d, 0);
    e.mem.set_u8(p + 0x17e, 0);
    e.mem.set_u8(p + 0x17f, 0);
}

/// `(cell, reference)`: moves the reference into the cell (`00548740`, the
/// engine map has no name).
const CELL_MOVE_REFERENCE: u32 = 0x0054_8740;
/// `(process lists, reference)`: updates the lists for a moved reference
/// (`0096e870`, the engine map has no name).
const PROCESS_LISTS_REFERENCE_MOVED: u32 = 0x0096_e870;

// Typed from 009294b0
/// `MiddleHighProcess::MoveAttachedArrowsToParentCell` (Xbox PDB):
/// `(process, parent)`. For every attached arrow (+0x1AC) that is not in
/// the parent reference's cell, moves it into that cell (`00548740`) and
/// tells the process lists (`0096e870`). Nothing happens without a parent,
/// without the list or with an empty one.
pub fn middle_high_process_move_attached_arrows_to_parent_cell(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    parent: u32,
) {
    let p = this.addr();
    if parent == 0 || e.mem.u32(p + 0x1ac) == 0 {
        return;
    }
    let head = e.mem.u32(p + 0x1ac);
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, head)) {
        return;
    }
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(parent))
    )
    .into_ret()
    .u32();
    let mut node = e.mem.u32(p + 0x1ac);
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let arrow = e.mem.u32(slot);
        if arrow != 0
            && typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(arrow))
            )
            .into_ret()
            .u32()
                != cell
            && cell != 0
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_8740,
                crate::cell_refs::reference_queries::tesobjectcell_update_cell_persistent_flag(
                    e,
                    crate::word_as(cell),
                    crate::word_as(arrow)
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x0096_e870,
                crate::ai::process_lists::add_to_temp_change_list(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(arrow)
                )
            );
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

/// `(animation, value)`: sets the blend value of an aim sequence
/// (`00495480`, the engine map has no name).
const SEQUENCE_SET_VALUE: u32 = 0x0049_5480;

/// The aim sequence speed settings (objects at these addresses).
const AIM_SETTING_A: u32 = 0x011e_0474;
const AIM_SETTING_B: u32 = 0x011c_5724;
const AIM_SETTING_LEFT: u32 = 0x011e_048c;
const AIM_SETTING_RIGHT: u32 = 0x011e_0498;
/// `MobileObject::GetLooking` (Xbox PDB), `(actor)`, answered in ST0.
const MOBILE_GET_LOOKING: u32 = 0x0093_1d70;
/// cdecl `(a, b)` answering in ST0 (`0040ebd0`, the engine map has no name;
/// called with (1.0, value) here).
const MIN_OF_FLOATS: u32 = 0x0040_ebd0;
/// cdecl `(a, b)` answering in ST0 (`00404010`, the engine map has no name).
const MAX_OF_FLOATS: u32 = 0x0040_4010;
/// The float -1e-6 widened to double (exe double at `0x01089b18`, bytes
/// 0xbeb0c6f7a0000000, not the exact double -1e-6).
const MINUS_EPSILON: f64 = -1.0e-6_f32 as f64;
/// The float 1e-6 widened to double (exe double at `0x01017cf8`, bytes
/// 0x3eb0c6f7a0000000, not the exact double 1e-6).
const EPSILON: f64 = 1.0e-6_f32 as f64;
/// The double 0.017453292 (exe double at `0x01023128`), degrees to
/// radians.
const DEGREES_TO_RADIANS: f64 = 0.017453292_f32 as f64;

/// The float a setting object answers (`00403e20` then the load).
fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let address = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.f32(address)
}

// Typed from 009295c0
/// `MiddleHighProcess::UpdateAimSequences` (Xbox PDB): `(process, actor)`.
/// Moves the aim angle (+0x1D0) towards zero by the frame time times the two
/// speed settings, snapping it to 0 when it crosses zero or ends strictly
/// within the float 1e-6 (widened to double) of it. The blend of the left
/// (+0x1C8) and right (+0x1CC) aim sequences is derived from the actor's
/// looking angle plus the aim angle
/// (divided by the side's setting times a degree in radians, limited with
/// `0040ebd0` to 1.0) and the base sequence (+0x1C4) gets `1 -` the
/// combined weight (`00404010`); each existing sequence's value is set with
/// `00495480`.
pub fn middle_high_process_update_aim_sequences(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) {
    let p = this.addr();
    let mut left = 0.0f32;
    let mut right = 0.0f32;
    let frame_time = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(GLOBAL_TIME_DATA))
    )
    .into_ret()
    .f64();
    let angle = e.mem.f32(p + 0x1d0);
    let scaled = (x87_step(frame_time) * f64::from(angle)).value();
    let first = f64::from(setting_float(e, AIM_SETTING_A)) * scaled;
    let second = f64::from(setting_float(e, AIM_SETTING_B)) * first;
    let next = (f64::from(e.mem.f32(p + 0x1d0)) - second) as f32;
    let angle = e.mem.f32(p + 0x1d0);
    // The exe has three separate branches that each store 0.0 (00929650,
    // 00929683, 009296c0); kept as written.
    #[allow(clippy::if_same_then_else)]
    if angle > 0.0 && next < 0.0 {
        e.mem.set_f32(p + 0x1d0, 0.0);
    } else if angle < 0.0 && next > 0.0 {
        e.mem.set_f32(p + 0x1d0, 0.0);
    } else if next != 0.0 && f64::from(next) > MINUS_EPSILON && f64::from(next) < EPSILON {
        // 009296a3/009296b3: both compares are strict against the widened
        // float, so a `next` of exactly 0x358637bd (or 0xb58637bd) is kept.
        e.mem.set_f32(p + 0x1d0, 0.0);
    } else {
        e.mem.set_f32(p + 0x1d0, x87_quiet(next));
    }
    let looking = typed_call!(
        crate::ai::FAMILY,
        0x0093_1d70,
        crate::ai::movement::looking(e, crate::word_as(actor))
    )
    .into_ret()
    .f64();
    let angle = e.mem.f32(p + 0x1d0);
    let total = (x87_step(looking) + f64::from(angle)).single();
    if total < 0.0 && e.mem.u32(p + 0x1c8) != 0 {
        let setting = setting_float(e, AIM_SETTING_LEFT);
        let divisor = (x87_step(f64::from(setting)) * -DEGREES_TO_RADIANS).value();
        let ratio = (x87_step(f64::from(total)) / divisor).single();
        let ratio_bits = x87_quiet_bits(ratio.to_bits());
        left = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(
                e,
                crate::word_as(1.0f32),
                crate::word_as(ratio_bits)
            )
        )
        .into_ret()
        .f64() as f32;
    } else if total > 0.0 && e.mem.u32(p + 0x1cc) != 0 {
        let setting = setting_float(e, AIM_SETTING_RIGHT);
        let divisor = (x87_step(f64::from(setting)) * DEGREES_TO_RADIANS).value();
        let ratio = (f64::from(total) / divisor) as f32;
        let ratio_bits = x87_quiet_bits(ratio.to_bits());
        right = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(
                e,
                crate::word_as(1.0f32),
                crate::word_as(ratio_bits)
            )
        )
        .into_ret()
        .f64() as f32;
    }
    let weight = (f64::from(left) + f64::from(right)) as f32;
    let combined = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(
            e,
            crate::word_as(x87_quiet_bits(weight.to_bits())),
            crate::word_as(0.0f32)
        )
    )
    .into_ret()
    .f64();
    let base = (x87_step(1.0) - combined).single();
    let sequence = e.mem.u32(p + 0x1c4);
    if sequence != 0 {
        typed_call!(
            crate::animation::FAMILY,
            0x0049_5480,
            crate::animation::anim_object::set_sequence_weight(
                e,
                crate::word_as(sequence),
                crate::word_as(x87_quiet_bits(base.to_bits()))
            )
        );
    }
    let sequence = e.mem.u32(p + 0x1c8);
    if sequence != 0 {
        typed_call!(
            crate::animation::FAMILY,
            0x0049_5480,
            crate::animation::anim_object::set_sequence_weight(
                e,
                crate::word_as(sequence),
                crate::word_as(x87_quiet_bits(left.to_bits()))
            )
        );
    }
    let sequence = e.mem.u32(p + 0x1cc);
    if sequence != 0 {
        typed_call!(
            crate::animation::FAMILY,
            0x0049_5480,
            crate::animation::anim_object::set_sequence_weight(
                e,
                crate::word_as(sequence),
                crate::word_as(x87_quiet_bits(right.to_bits()))
            )
        );
    }
}

/// `(process)`: whether the process's package check says it is idle
/// (`008e7c00`, the engine map has no name).
const PROCESS_BLOCKS_IDLE: u32 = 0x008e_7c00;
/// `(extra)`: the package type an extra answers (`009f4640`).
const EXTRA_PACKAGE_TYPE: u32 = 0x009f_4640;

// Typed from 00929820
/// Whether the actor is ready to play an idle for the process's package
/// (the engine map has no name): `(process, actor)`. False when
/// `008e7c00` says so; otherwise looks up the package's entry (slot +0x27C
/// package, slot +0x280 index in the table of its type, replaced for 0x2A
/// by `009f4640` of slot +0x274) and, for the 14 listed entries (0, 1, 4,
/// 5, 6, 7, 0x1B, 0x1C, 0x1E, 0x22, 0x2C, 0x2F, 0x31, 0x36), answers the
/// package's slot +0x13C with (actor, 0, -1.0, 0) when its type is 0 and
/// whether the actor's path is complete (`008b3bb0`) otherwise.
pub fn fn_00929820(e: &mut Engine, this: Ptr<MiddleHighProcess>, actor: u32) -> bool {
    let p = this.addr();
    if typed_call!(
        crate::ai::FAMILY,
        0x008e_7c00,
        crate::ai::operations::highprocess_test_argument(e, crate::word_as(p))
    )
    .into_ret()
    .bool()
    {
        return false;
    }
    let package = e.vcall(p, 0x27c, &[]).u32();
    let mut ready = false;
    let package_type = typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(package))
    )
    .into_ret()
    .u32();
    let index = e.vcall(p, 0x280, &[]).u32();
    let table = e.mem.u32(PROCEDURE_TABLES + package_type.wrapping_mul(4));
    let mut entry = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
    if entry == 0x2a {
        let extra = e.vcall(p, 0x274, &[]).u32();
        if extra != 0 {
            entry = typed_call!(
                crate::ai::FAMILY,
                0x009f_4640,
                crate::ai::actor_state::sandboxpackage_get_procedure_types(
                    e,
                    crate::word_as(extra)
                )
            )
            .into_ret()
            .u32();
        }
    }
    if matches!(
        entry,
        0 | 1 | 4 | 5 | 6 | 7 | 0x1b | 0x1c | 0x1e | 0x22 | 0x2c | 0x2f | 0x31 | 0x36
    ) {
        if typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(package))
        )
        .into_ret()
        .u32()
            == 0
        {
            let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
            ready = e
                .vcall(package, 0x13c, &args![actor, 0u32, minus_one, 0u32])
                .bool();
        } else if typed_call!(
            crate::ai::FAMILY,
            0x008b_3bb0,
            crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
        {
            ready = true;
        }
    }
    ready
}

/// `(package)`: the idle collection of the package (`005f36f0`, the engine
/// map names it `ActorMover::GetPreferredMoveMode`, which does not fit
/// the use here).
const PACKAGE_IDLE_COLLECTION: u32 = 0x005f_36f0;
/// `Animation::SpecialIdleDonePlaying` (Xbox PDB), `(animation)`.
const SPECIAL_IDLE_DONE_PLAYING: u32 = 0x0049_85f0;
/// `(collection)`: the play mode of the idle collection (`00479e80`), 0 for
/// random and 1 for sequential in the use here.
const IDLE_COLLECTION_MODE: u32 = 0x0047_9e80;
/// `BGSIdleCollection::GetIdlesForActor` (Xbox PDB), `(collection, actor,
/// target, list)`: fills the list (a 10 entry array object) and answers
/// the idle count.
const GET_IDLES_FOR_ACTOR: u32 = 0x0047_a030;
/// Constructor `(array, capacity)` and destructor `(array)` of the idle
/// array object (16 bytes).
const IDLE_ARRAY_CONSTRUCT: u32 = 0x0090_58e0;
const IDLE_ARRAY_DESTRUCT: u32 = 0x0090_5910;
/// `(package)`: the idle the package last played (`00546930`, the engine
/// map has no name).
const PACKAGE_LAST_IDLE: u32 = 0x0054_6930;
/// The CRT `rand`.
const RAND: u32 = 0x00ec_adb8;
/// The float 0.8 (exe float at `0x01030ff0`): the idle timer for a random
/// idle.
const RANDOM_IDLE_TIMER: u32 = 0x0103_0ff0;

/// Picks the idle `index` of the array as the process's idle (+0x194) and
/// remembers the index (+0x190).
fn select_idle(e: &mut Engine, p: u32, array: u32, index: u32) {
    let address = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    );
    let idle = e.mem.u32(address);
    e.mem.set_u32(p + 0x194, idle);
    e.mem.set_u32(p + 0x190, index);
}

// Typed from 00929960
/// Plays the next idle of the package's idle collection on the actor (the
/// engine map has no name): `(process, actor, force)`. The package is slot
/// +0x27C (a type 0x1C package comes from the actor's extra data
/// instead). Nothing happens without a package. With the idle flag (+0x110)
/// set `force` becomes true and the timer (+0x198) is cleared. The idle is
/// only changed when `fn_00929820` is true, the package has an idle
/// collection, the actor an animation (slot +0x1E4) whose special idle is
/// done (or `force`), and the actor's slot +0x234 is false. While the timer
/// is positive it is reduced by the frame time. Otherwise the idles of the
/// collection for the actor and the target (+0x40) are listed and, by the
/// collection's mode (`00479e80`), one is chosen at random (not the one
/// played before when there is a choice; timer 0.8) or the next in order
/// (timer -1.0), cleared when it is the package's last idle (`00546930`);
/// the idle is played through the process's slot +0x44 with (actor, idle,
/// 2, 1, 0, 1), and `0090ac20` runs when the collection (`fn_00929d20`) asks
/// for it at the end of the list.
pub fn fn_00929960(e: &mut Engine, this: Ptr<MiddleHighProcess>, actor: u32, force: u8) {
    let p = this.addr();
    let mut force = force != 0;
    let mut package = e.vcall(p, 0x27c, &[]).u32();
    if package != 0
        && typed_call!(
            crate::ai_queries::FAMILY,
            0x0041_ca90,
            crate::ai_queries::queries::package_type(e, crate::word_as(package))
        )
        .into_ret()
        .u32()
            == 0x1c
    {
        let extra = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u32();
        package = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_cb10,
            crate::extra_data::packages::package(e, crate::word_as(extra))
        )
        .into_ret()
        .u32();
    }
    let animation = e.vcall(actor, 0x1e4, &[]).u32();
    if package == 0 {
        return;
    }
    if e.mem.u8(p + 0x110) != 0 {
        force = true;
        e.mem.set_f32(p + 0x198, 0.0);
    }
    if !typed_call!(
        crate::ai::FAMILY,
        0x0092_9820,
        crate::ai::middle_high_process_p2::fn_00929820(
            e,
            crate::word_as(this),
            crate::word_as(actor)
        )
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let collection = typed_call!(
        crate::ai::FAMILY,
        0x005f_36f0,
        crate::ai::movement::word_at_34(e, crate::word_as(package))
    )
    .into_ret()
    .u32();
    if collection == 0 || animation == 0 {
        return;
    }
    if !typed_call!(
        crate::animation::FAMILY,
        0x0049_85f0,
        crate::animation::special::special_idle_done_playing(e, crate::word_as(animation))
    )
    .into_ret()
    .bool()
        && !force
    {
        return;
    }
    if e.vcall(actor, 0x234, &[]).bool() {
        return;
    }
    let timer = e.mem.f32(p + 0x198);
    if timer > 0.0 || timer.is_nan() {
        let frame_time = typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(GLOBAL_TIME_DATA))
        )
        .into_ret()
        .f64();
        let timer = e.mem.f32(p + 0x198);
        e.mem.set_f32(
            p + 0x198,
            (x87_step(f64::from(timer)) - frame_time).single(),
        );
        return;
    }
    e.mem.set_u8(p + 0x110, 0);
    let previous = e.mem.u32(p + 0x194);
    e.mem.set_u32(p + 0x194, 0);
    let mode = typed_call!(
        crate::forms::FAMILY,
        0x0047_9e80,
        crate::forms::bgs_idle_collection::flags_bit_0(e, crate::word_as(collection))
    )
    .into_ret()
    .u32();
    e.with_stack(0x10, |e, array| {
        let array = array.addr();
        typed_call!(
            crate::ai::FAMILY,
            0x0090_58e0,
            crate::ai::lifecycle::highprocess_destruct_2(
                e,
                crate::word_as(array),
                crate::word_as(0xau32)
            )
        );
        let target = e.mem.u32(p + 0x40);
        let count = typed_call!(
            crate::forms::FAMILY,
            0x0047_a030,
            crate::forms::bgs_idle_collection::get_idles_for_actor(
                e,
                crate::word_as(collection),
                crate::word_as(actor),
                crate::word_as(target),
                crate::word_as(array)
            )
        )
        .into_ret()
        .u32();
        if count == 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x0090_5910,
                crate::ai::lifecycle::highprocess_destruct_3(e, crate::word_as(array))
            );
            return;
        }
        if mode == 1 {
            let index = e.mem.u32(p + 0x190);
            if index == u32::MAX || index.wrapping_add(1) >= count {
                e.mem.set_u32(p + 0x190, 0);
            } else {
                e.mem.set_u32(p + 0x190, index + 1);
            }
            let index = e.mem.u32(p + 0x190);
            select_idle(e, p, array, index);
            let last = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6930,
                crate::cell_refs::operations::tesobjectcell_address_of_offset(
                    e,
                    crate::word_as(package)
                )
            )
            .addr();
            if last == e.mem.u32(p + 0x194) {
                e.mem.set_u32(p + 0x194, 0);
            }
            if e.mem.u32(p + 0x190).wrapping_add(1) >= count
                && typed_call!(
                    crate::ai::FAMILY,
                    0x0092_9d20,
                    crate::ai::fields::middlehighprocess_test_bit_2_at_4(
                        e,
                        crate::word_as(collection)
                    )
                )
                .into_ret()
                .bool()
            {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0090_ac20,
                    crate::ai::low_process::set_flag_40(e, crate::word_as(p), crate::word_as(1u32))
                );
            }
            let minus_one = x87_quiet(e.global::<f32>(MINUS_ONE));
            e.mem.set_f32(p + 0x198, minus_one);
        } else if mode == 0 {
            e.mem.set_u32(p + 0x194, previous);
            if previous == 0 {
                let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_adb8,
                    crate::crt::math::rand(e)
                ))
                .u32()
                    % count;
                select_idle(e, p, array, index);
            } else {
                while previous == e.mem.u32(p + 0x194) && count > 1 {
                    let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_adb8,
                        crate::crt::math::rand(e)
                    ))
                    .u32()
                        % count;
                    select_idle(e, p, array, index);
                }
            }
            let last = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_6930,
                crate::cell_refs::operations::tesobjectcell_address_of_offset(
                    e,
                    crate::word_as(package)
                )
            )
            .addr();
            if last == e.mem.u32(p + 0x194) {
                e.mem.set_u32(p + 0x194, 0);
            }
            if e.mem.u32(p + 0x194) != 0 {
                let timer = x87_quiet(e.global::<f32>(RANDOM_IDLE_TIMER));
                e.mem.set_f32(p + 0x198, timer);
                if typed_call!(
                    crate::ai::FAMILY,
                    0x0092_9d20,
                    crate::ai::fields::middlehighprocess_test_bit_2_at_4(
                        e,
                        crate::word_as(collection)
                    )
                )
                .into_ret()
                .bool()
                {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0090_ac20,
                        crate::ai::low_process::set_flag_40(
                            e,
                            crate::word_as(p),
                            crate::word_as(1u32)
                        )
                    );
                }
            }
        }
        let idle = e.mem.u32(p + 0x194);
        if idle != 0 {
            e.vcall(p, 0x44, &args![actor, idle, 2u32, 1u32, 0u32, 1u32]);
        }
        typed_call!(
            crate::ai::FAMILY,
            0x0090_5910,
            crate::ai::lifecycle::highprocess_destruct_3(e, crate::word_as(array))
        );
    });
}

/// `(form)`: whether the weapon form fires automatically (`00524b40`, the
/// engine map has no name; the use here is the automatic shot count).
const FORM_IS_AUTOMATIC: u32 = 0x0052_4b40;
/// `(form)`: the form's base value answered in ST0 (`00821640`, the engine
/// map has no name).
const FORM_BASE_RATE: u32 = 0x0082_1640;
/// `TESObjectWEAP::GetAttackSpeed` (Xbox PDB), `(weapon, flag)`, answered in
/// ST0.
const WEAPON_ATTACK_SPEED: u32 = 0x0064_6020;
/// `(actor)`: a rate scale answered in ST0 (`004e3d00`, the engine map has
/// no name).
const ACTOR_RATE_SCALE: u32 = 0x004e_3d00;
/// `VATS::GetPlayerUpdateMult` (Xbox PDB), on the VATS object.
const VATS_PLAYER_UPDATE_MULT: u32 = 0x009c_8cc0;
/// `VATS::GetTargetUpdateMult` (Xbox PDB), on the VATS object.
const VATS_TARGET_UPDATE_MULT: u32 = 0x009c_8d60;
/// The VATS object.
const VATS: u32 = 0x011f_2250;
/// The VATS target reference (word at this address).
const VATS_TARGET: u32 = 0x011f_21cc;

/// The attack rate of the process's weapon for the shot counters:
/// `1 / (GetAttackSpeed(form, HasModEffectActive(item, 8)) * base rate)`.
fn automatic_shot_interval(e: &mut Engine, p: u32, form: u32) -> f32 {
    let base = typed_call!(
        crate::magic::FAMILY,
        0x0082_1640,
        crate::magic::fields::magicshaderhiteffect_read_f32_at_134(e, crate::word_as(form))
    )
    .into_ret()
    .f64();
    let item = e.mem.u32(p + 0x114);
    let mod_active = e
        .call(ITEM_CHANGE_MOD_EFFECT_ACTIVE, &args![item, 8u32])
        .u8();
    let speed = typed_call!(
        crate::forms::FAMILY,
        0x0064_6020,
        crate::forms::entry_conditions::tes_object_weap_get_attack_speed(
            e,
            crate::word_as(form),
            crate::word_as(mod_active as u32)
        )
    )
    .into_ret()
    .f64();
    (speed * base) as f32
}

// Typed from 00929d40
/// `MiddleHighProcess::ClearAutomaticShotsToFire` (Xbox PDB): `(process,
/// clear)`. The shot counter (+0x1D4) is set to 0.0 without a weapon item
/// (+0x114) and list (+0x118), or when the item's form is not automatic or
/// `clear` is false; otherwise it is set to `1 / (attack speed times the
/// base rate)` (the time between automatic shots).
pub fn middle_high_process_clear_automatic_shots_to_fire(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    clear: u8,
) {
    let p = this.addr();
    if e.mem.u32(p + 0x114) == 0 || e.mem.u32(p + 0x118) == 0 {
        e.mem.set_f32(p + 0x1d4, 0.0);
        return;
    }
    let item = e.mem.u32(p + 0x114);
    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
    if typed_call!(
        crate::forms::FAMILY,
        0x0052_4b40,
        crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(form))
    )
    .into_ret()
    .bool()
        && clear != 0
    {
        let interval = automatic_shot_interval(e, p, form);
        e.mem.set_f32(p + 0x1d4, (1.0 / f64::from(interval)) as f32);
    } else {
        e.mem.set_f32(p + 0x1d4, 0.0);
    }
}

// Typed from 00929df0
/// `MiddleHighProcess::GetAutomaticShotsToFire` (Xbox PDB): `(process,
/// actor)`. 0 without a weapon item (+0x114) or when its form is not
/// automatic. Otherwise the shot counter (+0x1D4) is reduced by the frame
/// time times the setting and the process's rate scale (slot +0x1B8, 1.0
/// without one), times the VATS update multiplier when the actor is the
/// player or the VATS target (the player's `GetPlayerUpdateMult`, the
/// target's `GetTargetUpdateMult`), and the number of intervals
/// (`1 / (attack speed times base rate)`) needed to bring it to zero or
/// above is added back and answered.
pub fn middle_high_process_get_automatic_shots_to_fire(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) -> u8 {
    let p = this.addr();
    if e.mem.u32(p + 0x114) == 0 {
        return 0;
    }
    let item = e.mem.u32(p + 0x114);
    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
    if !typed_call!(
        crate::forms::FAMILY,
        0x0052_4b40,
        crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(form))
    )
    .into_ret()
    .bool()
    {
        return 0;
    }
    let frame_time = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(GLOBAL_TIME_DATA))
    )
    .into_ret()
    .f64();
    let setting = f64::from(setting_float(e, AIM_SETTING_B));
    let scaled = (x87_step(setting) * frame_time).single();
    let scale_source = e.vcall(p, 0x1b8, &[]).u32();
    let scale_value = if scale_source != 0 {
        let source = e.vcall(p, 0x1b8, &[]).u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_3d00,
            crate::cell_refs::records::get_tes_water_form_f_underwater_fog_dist_near(
                e,
                crate::word_as(source)
            )
        )
        .into_ret()
        .f64() as f32
    } else {
        1.0
    };
    let scale = x87_quiet(scale_value);
    let counter = f64::from(e.mem.f32(p + 0x1d4));
    let player: u32 = e.global(PLAYER);
    let target: u32 = e.global(VATS_TARGET);
    let reduction = if actor == player {
        let mult = typed_call!(
            crate::ai::FAMILY,
            0x009c_8cc0,
            crate::ai::actor_state::vats_get_player_update_mult(e, crate::word_as(VATS))
        )
        .into_ret()
        .f64();
        (x87_step(mult) * f64::from(scaled) * f64::from(scale)).value()
    } else if actor == target {
        let frame_time = typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(GLOBAL_TIME_DATA))
        )
        .into_ret()
        .f64();
        let setting = f64::from(setting_float(e, AIM_SETTING_B));
        let step = (x87_step(setting) * frame_time * f64::from(scale)).value();
        let mult = typed_call!(
            crate::ai::FAMILY,
            0x009c_8d60,
            crate::ai::actor_state::vats_get_target_update_mult(e, crate::word_as(VATS))
        )
        .into_ret()
        .f64();
        mult * step
    } else {
        let frame_time = typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(GLOBAL_TIME_DATA))
        )
        .into_ret()
        .f64();
        let setting = f64::from(setting_float(e, AIM_SETTING_B));
        (x87_step(setting) * frame_time * f64::from(scale)).value()
    };
    e.mem.set_f32(p + 0x1d4, (counter - reduction) as f32);
    let interval = automatic_shot_interval(e, p, form);
    let mut count = 0u8;
    let step = (1.0 / f64::from(interval)) as f32;
    while e.mem.f32(p + 0x1d4) < 0.0 {
        let counter = f64::from(e.mem.f32(p + 0x1d4));
        e.mem.set_f32(p + 0x1d4, (counter + f64::from(step)) as f32);
        count = count.wrapping_add(1);
    }
    count
}

/// `(sandbox data, actor, radius)`: whether the actor is at its sandbox
/// target (`009f56b0`, the engine map has no name).
const SANDBOX_AT_TARGET: u32 = 0x009f_56b0;
/// Sandbox data accessors (`data + 0x10`, `data + 0x3C`, `data + 8`;
/// the engine map names `0044edb0` `BaseProcess::GetCurrentProcedureIndex`
/// which does not describe the use here).
const SANDBOX_WORD_10: u32 = 0x0044_edb0;
const SANDBOX_WORD_3C: u32 = 0x0063_9b40;
/// `Actor::IsPathing` (Xbox PDB), `(actor)`.
const ACTOR_IS_PATHING: u32 = 0x008b_3bd0;
/// 150.0 (exe float at `0x010231d0`): the sandbox distance slack.
const SANDBOX_SLACK: u32 = 0x0102_31d0;
/// `SandBoxActorPackageData::ForgetTargetAndPickProcedure` (Xbox PDB),
/// `(data, actor, package)`.
const SANDBOX_FORGET_TARGET: u32 = 0x009f_4680;
/// `(actor path handle word)`: the path handle's pointer (`006838b0`), and
/// the constructor `(handle, pointer)`, accessor `(handle)` and destructor
/// `(handle)` of the 8 byte handle object (`00633c90`, `00559450`,
/// `0045cec0`); none has an engine map name.
const PATH_HANDLE_POINTER: u32 = 0x0068_38b0;
/// `(path object)`: the path's location (`006a9540`), its worldspace
/// (`PathingLocation::GetWorldspace`, `00441110`) and cell
/// (`PathingLocation::GetCell`, `006dd4f0`).
const PATH_LOCATION: u32 = 0x006a_9540;
const PATH_LOCATION_WORLDSPACE: u32 = 0x0044_1110;
const PATH_LOCATION_CELL: u32 = 0x006d_d4f0;
/// `(location, out)`: the position of the path location (`005c3420`).
const PATH_LOCATION_POSITION: u32 = 0x005c_3420;
/// `(vector)`: the vector's length value (ST0; `004a7290`).
const VECTOR_LENGTH_VALUE: u32 = 0x004a_7290;
/// `()`: a float in ST0 (`006e25d0`, the engine map has no name).
const PATHING_SPEED_LIMIT: u32 = 0x006e_25d0;
/// `PathingRequest::PathingRequest` (Xbox PDB), `(request)`, and its
/// destructor (`006e2620`).
const PATHING_REQUEST_CONSTRUCT: u32 = 0x006e_2420;
const PATHING_REQUEST_RELEASE: u32 = 0x006e_2620;
/// `(request, 0)` (`008e7c50`, the engine map has no name).
const PATHING_REQUEST_SET_FLAG: u32 = 0x008e_7c50;
/// `Actor::BuildRequest` (Xbox PDB), `(actor, request, position, cell,
/// worldspace, speed, 0)`.
const ACTOR_BUILD_REQUEST: u32 = 0x008b_3880;
/// `Actor::SetPathfindingGoal` (Xbox PDB), `(actor, request)`.
const ACTOR_SET_GOAL_FROM_REQUEST: u32 = 0x008b_3630;
/// `(data, actor, package)` and `(data, actor, x)` sandbox state changes
/// (`009f4700`, `009f3af0`; the engine map names the first nothing).
const SANDBOX_PICK_PROCEDURE: u32 = 0x009f_4700;
const SANDBOX_START: u32 = 0x009f_3af0;
/// `(data, actor, 1)` (`009f4300`, the engine map has no name): whether the
/// actor reached the sandbox location.
const SANDBOX_REACHED: u32 = 0x009f_4300;
/// `SandBoxActorPackageData::ShouldPickNewProcedure` (Xbox PDB), `(data,
/// actor)`.
const SANDBOX_SHOULD_PICK: u32 = 0x009f_43c0;
/// `SandBoxActorPackageData::MoveToNextLocation` (Xbox PDB), `(data)`.
const SANDBOX_MOVE_TO_NEXT: u32 = 0x009f_3c10;
/// `Actor::ClearLookAtTarget` (Xbox PDB), `(actor)`.
const ACTOR_CLEAR_LOOK_AT_TARGET: u32 = 0x008b_3d30;
/// `(object)`: whether the sandbox target object is finished (`009de420`).
const SANDBOX_TARGET_DONE: u32 = 0x009d_e420;

/// Builds a pathing request for the actor towards the reference (or, for
/// none, the package's location) and makes it the actor's goal; the
/// sandbox state (+4) becomes 1. `package` is slot +0x22C's package, used
/// for the location when there is no reference.
fn sandbox_start_path(e: &mut Engine, p: u32, actor: u32, data: u32, reference: u32, package: u32) {
    let location_package = e.vcall(p, 0x27c, &[]).u32();
    let radius = typed_call!(
        crate::forms::FAMILY,
        0x0067_6280,
        crate::forms::package_place::location_radius_for(
            e,
            crate::word_as(location_package),
            crate::word_as(actor)
        )
    )
    .into_ret()
    .u32() as f32;
    let limit = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_25d0,
        crate::pathing::requests::default_target_radius(e)
    ))
    .f64() as f32;
    let speed = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(
            e,
            crate::word_as(radius.to_bits()),
            crate::word_as(limit.to_bits())
        )
    )
    .into_ret()
    .f64() as f32;
    e.with_stack(0xc0, |e, area| {
        let request = area.addr();
        let coordinate = request + 0xb0;
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_2420,
            crate::pathing::requests::request_construct(e, crate::word_as(request))
        );
        if reference != 0 {
            let worldspace = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(reference)
                )
            )
            .into_ret()
            .u32();
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
            )
            .into_ret()
            .u32();
            let position = e.vcall(reference, 0x1f4, &[]).u32();
            typed_call!(
                crate::ai::FAMILY,
                0x008b_3880,
                crate::ai::actor_pathing::build_request(
                    e,
                    crate::word_as(actor),
                    crate::word_as(request),
                    crate::word_as(position),
                    crate::word_as(cell),
                    crate::word_as(worldspace),
                    crate::word_as(speed.to_bits()),
                    crate::word_as(0u32)
                )
            );
        } else {
            let worldspace = typed_call!(
                crate::forms::FAMILY,
                0x0067_5a50,
                crate::forms::package_place::location_world(
                    e,
                    crate::word_as(package),
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u32();
            let cell = typed_call!(
                crate::forms::FAMILY,
                0x0067_5c20,
                crate::forms::package_place::location_cell(
                    e,
                    crate::word_as(package),
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u32();
            let position = typed_call!(
                crate::forms::FAMILY,
                0x0067_5de0,
                crate::forms::package_place::location_coord(
                    e,
                    crate::word_as(package),
                    crate::word_as(coordinate),
                    crate::word_as(actor)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::ai::FAMILY,
                0x008b_3880,
                crate::ai::actor_pathing::build_request(
                    e,
                    crate::word_as(actor),
                    crate::word_as(request),
                    crate::word_as(position),
                    crate::word_as(cell),
                    crate::word_as(worldspace),
                    crate::word_as(speed.to_bits()),
                    crate::word_as(0u32)
                )
            );
        }
        typed_call!(
            crate::ai::FAMILY,
            0x008e_7c50,
            crate::ai::fields::pathing_request_write_u8_at_9c(
                e,
                crate::word_as(request),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x008b_3630,
            crate::ai::actor_pathing::set_pathfinding_goal(
                e,
                crate::word_as(actor),
                crate::word_as(request)
            )
        );
        e.mem.set_u32(data + 4, 1);
        typed_call!(
            crate::pathing::FAMILY,
            0x006e_2620,
            crate::pathing::requests::request_dtor(e, crate::word_as(request))
        );
    });
}

// Typed from 00929fc0
/// `MiddleHighProcess::ProcessSandBox` (Xbox PDB): `(process, actor)`.
/// Without sandbox data (`008d0430`) slot +0x288 runs with (actor, 1).
/// Otherwise decides whether a new path is needed: with a move target
/// (`0044edb0`) and an anchor (`00639b40`) when the target is farther than
/// the package radius (`00676280`, as a float) plus 150.0 from the anchor
/// (the sandbox target is forgotten, `009f4680`); else, when the actor is
/// not pathing, when it is not at its target (`009f56b0`); else when it is
/// pathing to a target in the same place as its path's last point and the
/// target is farther than that radius plus 150.0 from the path location.
/// A new path (`PathingRequest` through `Actor::BuildRequest` to the target
/// or the package's location, `Actor::SetPathfindingGoal`) ends the call
/// with state 1. Otherwise the state machine on the sandbox data's state
/// (+4): 0 starts (`009f3af0`) and continues as 1; 1 moves the actor
/// (slot +0x418 in furniture states 4 and 9, `009f4300` to state 2); 2
/// moves to state 3 by the data's type (`0044ddc0`, the actor's slot +0x214
/// furniture state) and continues as 3; 3 picks a new procedure when
/// `ShouldPickNewProcedure` says so (a new path to the next location, the
/// look-at target cleared, state 1) and runs the type's action (slots
/// +0x844, +0x7BC, +0x84C, +0x868, +0x850) or forgets the target, then
/// slot +0x350 runs with (actor, 0x101, 1) while the actor is pathing.
pub fn middle_high_process_process_sand_box(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) {
    let p = this.addr();
    let data = typed_call!(
        crate::ai::FAMILY,
        0x008d_0430,
        crate::ai::base_process::running_package_word(e, crate::word_as(p))
    )
    .into_ret()
    .u32();
    if data == 0 {
        e.vcall(p, 0x288, &args![actor, 1u32]);
        return;
    }
    let package = e.vcall(p, 0x22c, &[]).u32();
    let radius = typed_call!(
        crate::forms::FAMILY,
        0x0067_6280,
        crate::forms::package_place::location_radius_for(
            e,
            crate::word_as(package),
            crate::word_as(actor)
        )
    )
    .into_ret()
    .u32() as f32;
    let at_target = typed_call!(
        crate::ai::FAMILY,
        0x009f_56b0,
        crate::ai::combat_coordination::move_to_sandbox_location(
            e,
            crate::word_as(data),
            crate::word_as(actor),
            crate::word_as(radius.to_bits())
        )
    )
    .into_ret()
    .u8();
    let reference = typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(data))
    )
    .into_ret()
    .u32();
    let slack = x87_quiet(e.global::<f32>(SANDBOX_SLACK));
    let mut needs_path = false;
    if reference != 0
        && typed_call!(
            crate::sky::FAMILY,
            0x0063_9b40,
            crate::sky::precipitation::word_at_3c(e, crate::word_as(data))
        )
        .into_ret()
        .u32()
            != 0
    {
        let anchor = typed_call!(
            crate::sky::FAMILY,
            0x0063_9b40,
            crate::sky::precipitation::word_at_3c(e, crate::word_as(data))
        )
        .into_ret()
        .u32();
        let distance = typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_23b0,
            crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                e,
                crate::word_as(reference),
                crate::word_as(anchor),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .f64();
        needs_path = f64::from(radius) + f64::from(slack) < distance;
        if needs_path {
            typed_call!(crate::ai::FAMILY, 0x009f_4680, crate::ai::combat_groups::sand_box_actor_package_data_forget_target_and_pick_procedure(e, crate::word_as(data), crate::word_as(actor), crate::word_as(package)));
        }
    } else if !typed_call!(
        crate::ai::FAMILY,
        0x008b_3bd0,
        crate::ai::actor_update::is_pathing(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        needs_path = at_target == 0;
    } else if reference != 0 {
        let path_word = e.mem.u32(actor + 0x190);
        let handle_pointer = typed_call!(
            crate::dispatch::FAMILY,
            0x0068_38b0,
            crate::dispatch::scene::collision_word(e, crate::word_as(path_word))
        )
        .into_ret()
        .u32();
        e.with_stack(0x40, |e, area| {
            let handle = area.addr();
            let vector = handle + 0x10;
            let scratch = handle + 0x20;
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(handle),
                    crate::word_as(handle_pointer)
                )
            );
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, handle)) != 0 {
                let path = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, handle));
                let location = typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_9540,
                    crate::pathing::search::at_34(e, crate::word_as(path))
                )
                .into_ret()
                .u32();
                let path_worldspace = typed_call!(
                    crate::pathing::FAMILY,
                    0x0044_1110,
                    crate::pathing::location::world_space(e, crate::word_as(location))
                )
                .into_ret()
                .u32();
                let mut path_cell = typed_call!(
                    crate::pathing::FAMILY,
                    0x006d_d4f0,
                    crate::pathing::location::cell(e, crate::word_as(location))
                )
                .into_ret()
                .u32();
                if path_cell != 0
                    && !typed_call!(
                        crate::game_update::FAMILY,
                        0x0042_5fd0,
                        crate::game_update::frame::cell_is_interior(e, crate::word_as(path_cell))
                    )
                    .into_ret()
                    .bool()
                {
                    path_cell = 0;
                }
                let worldspace = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5d70,
                    crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                        e,
                        crate::word_as(reference)
                    )
                )
                .into_ret()
                .u32();
                let mut cell = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
                )
                .into_ret()
                .u32();
                if cell != 0
                    && !typed_call!(
                        crate::game_update::FAMILY,
                        0x0042_5fd0,
                        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
                    )
                    .into_ret()
                    .bool()
                {
                    cell = 0;
                }
                let same_place = if cell != 0 || path_cell != 0 {
                    cell == path_cell
                } else {
                    worldspace == path_worldspace
                };
                let limit = (f64::from(radius) + f64::from(slack)) as f32;
                if same_place && radius >= 0.0 {
                    let position = typed_call!(
                        crate::scripts::FAMILY,
                        0x005c_3420,
                        crate::scripts::quest_commands::copy_position_words(
                            e,
                            crate::word_as(location),
                            crate::word_as(scratch)
                        )
                    )
                    .addr();
                    let from = e.vcall(reference, 0x1f4, &[]).u32();
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x0043_9ef0,
                        crate::pathing::point::subtract(
                            e,
                            crate::word_as(from),
                            crate::word_as(vector),
                            crate::word_as(position)
                        )
                    );
                    let length = typed_call!(
                        crate::pathing::FAMILY,
                        0x004a_7290,
                        crate::pathing::point::length_squared(e, crate::word_as(vector))
                    )
                    .into_ret()
                    .f64();
                    needs_path = f64::from(limit) * f64::from(limit) < length;
                }
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(handle))
            );
        });
    }
    if needs_path {
        sandbox_start_path(e, p, actor, data, reference, package);
        return;
    }
    let state = e.mem.u32(data + 4);
    if state > 3 {
        return;
    }
    if state <= 1 {
        if state == 0 {
            e.mem.set_u32(data + 4, 1);
            let word = typed_call!(
                crate::ai_queries::FAMILY,
                0x0055_b980,
                crate::ai_queries::queries::word_at_2c(e, crate::word_as(package))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::ai::FAMILY,
                0x009f_3af0,
                crate::ai::combat_coordination::resolve_sandbox_location(
                    e,
                    crate::word_as(data),
                    crate::word_as(actor),
                    crate::word_as(word)
                )
            );
        }
        let furniture_state = e.vcall(actor, 0x214, &[]).u32();
        if furniture_state == 9 || e.vcall(actor, 0x214, &[]).u32() == 4 {
            e.vcall(actor, 0x418, &[]);
        } else if typed_call!(
            crate::ai::FAMILY,
            0x009f_4300,
            crate::ai::combat_behavior::sandboxpackage_test_actor_get_anim_action(
                e,
                crate::word_as(data),
                crate::word_as(actor),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .bool()
        {
            e.mem.set_u32(data + 4, 2);
        }
        return;
    }
    if state == 2 {
        match typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, data)) {
            0 | 2 => {
                if (e.vcall(actor, 0x214, &[]).u32() as i32) >= 1
                    && (e.vcall(actor, 0x214, &[]).u32() as i32) <= 4
                {
                    e.mem.set_u32(data + 4, 3);
                }
            }
            1 => {
                if (e.vcall(actor, 0x214, &[]).u32() as i32) >= 6
                    && (e.vcall(actor, 0x214, &[]).u32() as i32) <= 9
                {
                    e.mem.set_u32(data + 4, 3);
                }
            }
            3 => e.mem.set_u32(data + 4, 3),
            4 if !typed_call!(
                crate::ai::FAMILY,
                0x008b_3bd0,
                crate::ai::actor_update::is_pathing(e, crate::word_as(actor))
            )
            .into_ret()
            .bool()
                && e.mem.u32(p + 0x194) != 0 =>
            {
                e.mem.set_u32(data + 4, 3);
            }
            _ => {}
        }
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x009f_43c0,
        crate::ai::combat_coordination::sand_box_actor_package_data_should_pick_new_procedure(
            e,
            crate::word_as(data),
            crate::word_as(actor)
        )
    )
    .into_ret()
    .bool()
    {
        if typed_call!(
            crate::ai::FAMILY,
            0x009f_3c10,
            crate::ai::components::sand_box_actor_package_data_move_to_next_location(
                e,
                crate::word_as(data)
            )
        )
        .into_ret()
        .bool()
        {
            let next = typed_call!(
                crate::facegen::FAMILY,
                0x0044_edb0,
                crate::facegen::keyframe::word_at_10(e, crate::word_as(data))
            )
            .into_ret()
            .u32();
            if next != 0 {
                sandbox_start_path(e, p, actor, data, next, package);
            }
        }
        e.vcall(p, 0x244, &[]);
        typed_call!(
            crate::ai::FAMILY,
            0x008b_3d30,
            crate::ai::actor_pathing::clear_look_at_target(e, crate::word_as(actor))
        );
        let package = e.vcall(p, 0x22c, &[]).u32();
        typed_call!(
            crate::ai::FAMILY,
            0x009f_4700,
            crate::ai::combat_coordination::choose_scored_procedure(
                e,
                crate::word_as(data),
                crate::word_as(actor),
                crate::word_as(package)
            )
        );
        e.mem.set_u32(data + 4, 1);
    }
    let anchor = typed_call!(
        crate::sky::FAMILY,
        0x0063_9b40,
        crate::sky::precipitation::word_at_3c(e, crate::word_as(data))
    )
    .into_ret()
    .u32();
    let mut acts = true;
    if anchor == 0 {
        let kind = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, data));
        if e.inline_helper().call(0x0092_a980, &args![kind]).bool() {
            acts = false;
        }
    }
    let mut result = acts;
    if acts {
        match typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, data)) {
            0 | 1 => result = e.vcall(p, 0x844, &args![actor, anchor]).u8() != 0,
            2 => {
                let index = typed_call!(
                    crate::facegen::FAMILY,
                    0x0044_edb0,
                    crate::facegen::keyframe::word_at_10(e, crate::word_as(data))
                )
                .into_ret()
                .u32();
                e.vcall(p, 0x7bc, &args![actor, index]);
            }
            3 => {
                let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
                e.vcall(p, 0x84c, &args![actor, 0u32, minus_one]);
            }
            4 => {
                e.vcall(p, 0x868, &args![actor, anchor]);
            }
            5 => {
                if e.vcall(p, 0x850, &args![actor, anchor]).u8() != 0 {
                    let package = e.vcall(p, 0x22c, &[]).u32();
                    typed_call!(
                        crate::ai::FAMILY,
                        0x009f_4700,
                        crate::ai::combat_coordination::choose_scored_procedure(
                            e,
                            crate::word_as(data),
                            crate::word_as(actor),
                            crate::word_as(package)
                        )
                    );
                    e.mem.set_u32(data + 4, 2);
                }
            }
            _ => result = false,
        }
    }
    let target = e.mem.u32(actor + 0x190);
    if !result
        || (target != 0
            && typed_call!(
                crate::ai::FAMILY,
                0x009d_e420,
                crate::ai::actor_mover::path_byte_40(e, crate::word_as(target))
            )
            .into_ret()
            .bool())
    {
        let package = e.vcall(p, 0x22c, &[]).u32();
        typed_call!(
            crate::ai::FAMILY,
            0x009f_4680,
            crate::ai::combat_groups::sand_box_actor_package_data_forget_target_and_pick_procedure(
                e,
                crate::word_as(data),
                crate::word_as(actor),
                crate::word_as(package)
            )
        );
        e.mem.set_u32(data + 4, 1);
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x008b_3bd0,
        crate::ai::actor_update::is_pathing(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        e.vcall(p, 0x350, &args![actor, 0x101u32, 1u32]);
    }
}

/// `TESFurniture::CanSitOn` (Xbox PDB), `(furniture)`.
const FURNITURE_CAN_SIT_ON: u32 = 0x0050_93f0;

// Typed from 0092a9b0
/// `MiddleHighProcess::ProcessUseFurniture` (Xbox PDB): `(process, actor,
/// furniture)`. False when the furniture is not a furniture reference.
/// When it is not the process's furniture (+0x140) and the actor already is
/// in a furniture state, that state's slot +0x418 runs (states 4 and 9) and
/// true is answered; otherwise it becomes the process's furniture
/// (`0092c680`). The wanted furniture state is 4 when `CanSitOn` says so,
/// else 9; an actor in another state whose slot +0x218 is true enters it
/// (slot +0x12C with the furniture when the target (+0x40) is missing, slot
/// +0x7C8 with (actor, 0)); in the wanted state slot +0x118 runs with 1.
/// When `fn_00915ef0` accepts the actor the furniture is dropped (heading
/// cleared, marker cleared, slots +0x294 and +0x288) and false is
/// answered. In state 9 the actor's face animation data's slot +0xD4
/// decides whether slot +0xD8 runs with (1, 0).
pub fn middle_high_process_process_use_furniture(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    furniture: u32,
) -> bool {
    let p = this.addr();
    e.vcall(p, 0x27c, &[]);
    if furniture == 0
        || !typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8680,
            crate::cell_refs::methods::tes_object_refr_is_furniture(e, crate::word_as(furniture))
        )
        .into_ret()
        .bool()
    {
        return false;
    }
    if e.mem.u32(p + 0x140) != furniture {
        if e.vcall(actor, 0x214, &[]).u32() != 0 {
            if e.vcall(actor, 0x214, &[]).u32() == 4 || e.vcall(actor, 0x214, &[]).u32() == 9 {
                e.vcall(actor, 0x418, &[]);
            }
            return true;
        }
        e.mem.set_u32(p + 0x140, furniture);
        typed_call!(
            crate::ai::FAMILY,
            0x0092_c680,
            crate::ai::middle_high_process_p2::middle_high_process_clear_furniture_marker(
                e,
                crate::word_as(p)
            )
        );
    }
    if e.mem.u32(p + 0x140) == 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0092_c680,
            crate::ai::middle_high_process_p2::middle_high_process_clear_furniture_marker(
                e,
                crate::word_as(p)
            )
        );
    }
    let current = e.mem.u32(p + 0x140);
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, current));
    let can_sit = typed_call!(
        crate::forms::FAMILY,
        0x0050_93f0,
        crate::forms::records::tes_furniture_can_sit_on(e, crate::word_as(base))
    )
    .into_ret()
    .u8();
    let wanted = if can_sit != 0 { 4 } else { 9 };
    if e.vcall(actor, 0x214, &[]).u32() != wanted && e.vcall(actor, 0x218, &[]).bool() {
        if e.mem.u32(p + 0x40) == 0 {
            let current = e.mem.u32(p + 0x140);
            e.vcall(p, 0x12c, &args![current]);
        }
        e.vcall(p, 0x7c8, &args![actor, 0u32]);
    }
    if e.vcall(actor, 0x214, &[]).u32() == wanted {
        e.vcall(p, 0x118, &args![1u32]);
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0091_5ef0,
        crate::dispatch::forward::middlehighprocess_forward_actor_byte_70(
            e,
            crate::word_as(p),
            crate::word_as(actor)
        )
    )
    .into_ret()
    .bool()
    {
        e.mem.set_u32(p + 0x140, 0);
        typed_call!(
            crate::scene::FAMILY,
            0x00c5_4550,
            crate::scene::bsfurnituremarker::furniture_mark_set_heading(
                e,
                crate::word_as(p + 0x148),
                crate::word_as(0.0f32)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8ab0,
            crate::cell_refs::fields::tesobjectrefr_write_u8_at_e(
                e,
                crate::word_as(p + 0x148),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0098_ddd0,
            crate::ai::combat_behavior::combatgroup_initialize(
                e,
                crate::word_as(p + 0x148),
                crate::word_as(FURNITURE_MARK_ORIGIN)
            )
        );
        e.vcall(p, 0x294, &args![actor]);
        e.vcall(p, 0x288, &args![actor, 1u32]);
        return false;
    }
    if e.vcall(actor, 0x214, &[]).u32() == 9 {
        let face = typed_call!(
            crate::ai::FAMILY,
            0x008a_dcb0,
            crate::ai::actor_life_state::face_animation_data(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        if face != 0 && !e.vcall(face, 0xd4, &[]).bool() {
            e.vcall(face, 0xd8, &args![1u32, 0u32]);
        }
    }
    true
}

/// `(process, actor)`: whether the actor should leave the furniture
/// (`00915ef0`, this unit; the engine map has no name).
const PROCESS_FURNITURE_DROP: u32 = 0x0091_5ef0;
/// The Calendar's hour-of-day accessor reading a process time value:
/// `(process area)` answered in ST0 (`00621b00`, the engine map has no name).
const PROCESS_TIME_VALUE: u32 = 0x0062_1b00;
/// `(float)`: `fabs` on a float (`00408860`; `00408840` wraps it).
const FLOAT_ABS_WRAPPER: u32 = 0x0040_8840;
const FLOAT_ABS: u32 = 0x0040_8860;
/// The double 0.05 (exe double at `0x0103c7c8`, the float 0.05 widened).
const MOVEMENT_BLOCKED_TIME: f64 = 0.05_f32 as f64;
/// `TESPackage::SetIsCreated` (Xbox PDB), `(package, 1)`.
const PACKAGE_SET_IS_CREATED: u32 = 0x0067_4d70;
/// `Actor::ClearLookAtTarget` is the same getter as [`ACTOR_CLEAR_LOOK_AT_TARGET`].
/// `(actor)`: sets the actor's special-idle stopped state (`008b3ab0`, the
/// engine map has no name).
const ACTOR_STOP_SPECIAL_IDLE: u32 = 0x008b_3ab0;

// Typed from 0092ac10
/// `MiddleHighProcess::ProcessMovementBlocked` (Xbox PDB): `(process,
/// actor)`. Takes the time value of the process area (the one at +0xE4 when
/// slot +0x20C answers non-zero, else the one at +4) and compares the
/// absolute difference between the calendar's hour and that value with
/// 0.05: when at least that, slot +0x288 runs with (actor, 1) and the
/// package behind the area (+4) is marked created (`TESPackage::SetIsCreated`
/// with 1); otherwise `008b3ab0` runs on the actor.
pub fn middle_high_process_process_movement_blocked(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) {
    let p = this.addr();
    let area = if e.vcall(p, 0x20c, &[]).u32() != 0 {
        p + 0xe4
    } else {
        p + 4
    };
    let hour = typed_call!(
        crate::save::FAMILY,
        0x0086_7da0,
        crate::save::calendar::calendar_get_hour(e, crate::word_as(CALENDAR))
    )
    .into_ret()
    .f64();
    let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_1b00,
        crate::havok::decal_caster::float_at_10(e, crate::word_as(area))
    ))
    .f64();
    let difference = (hour - value) as f32;
    let difference_bits = x87_quiet_bits(difference.to_bits());
    let distance = typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(difference_bits))
    )
    .into_ret()
    .f64() as f32;
    if f64::from(distance) >= MOVEMENT_BLOCKED_TIME {
        e.vcall(p, 0x288, &args![actor, 1u32]);
        let package = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, p + 4));
        typed_call!(
            crate::forms::FAMILY,
            0x0067_4d70,
            crate::forms::package::set_is_created(e, crate::word_as(package), crate::word_as(1u32))
        );
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x008b_3ab0,
            crate::ai::actor_pathing::stop_moving(e, crate::word_as(actor))
        );
    }
}

/// 32.0 (exe float at `0x0101e340`): the patrol arrival radius used when
/// the package gives none.
const PATROL_DEFAULT_RADIUS: u32 = 0x0101_e340;
/// `(package)`: whether the package allows travelling at speed
/// (`0067a480`, the engine map has no name).
const PACKAGE_ALLOWS_SPEED: u32 = 0x0067_a480;
/// 64.0 (exe float at `0x0101e6ec`): the distance above which a patrol
/// target is chased faster.
const PATROL_RUN_DISTANCE: u32 = 0x0101_e6ec;
/// `ActorMover::GetCurrentPercent` (Xbox PDB), `(actor path handle word)`,
/// answered in ST0.
const PATH_PROGRESS: u32 = 0x009d_cbf0;
/// 0.925 (exe float at `0x01089b28`).
const PATH_PROGRESS_LIMIT: u32 = 0x0108_9b28;
/// The double 50.0 (exe double at `0x0101e2c0`).
const PATROL_RADIUS_MARGIN: f64 = 50.0;
/// The double 32400.0 (exe double at `0x01089b20`), 180 squared.
const PATROL_HEIGHT_LIMIT_SQUARED: f64 = 32400.0;
/// `(extra data list)`: the word at +0xC of the list's extra of type 0x6F
/// (`0041fe90`, 0 for none), and `(object)`: the float at its start
/// (`006a7f50`); the engine map has no names.
const EXTRA_LIST_TYPE_6F_WORD: u32 = 0x0041_fe90;
const FLOAT_AT_START: u32 = 0x006a_7f50;
/// `(vector)`: the squared length of the first two components (`00595c80`,
/// answered in ST0; the engine map has no name).
const VECTOR_LENGTH_2D_SQUARED: u32 = 0x0059_5c80;

/// The distance (at `reference`) the patrol travel and arrival checks use:
/// 32.0 by default, the speed limit (`006e25d0`) for type 0x30 bases or the
/// patrol base form, combined with the package radius by max (`00404010`).
fn patrol_radius(e: &mut Engine, p: u32, actor: u32, reference: u32) -> f32 {
    let mut radius = x87_quiet(e.global::<f32>(PATROL_DEFAULT_RADIUS));
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
    )
    .into_ret()
    .u32()
        == 0x30
    {
        radius = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_25d0,
            crate::pathing::requests::default_target_radius(e)
        ))
        .f64() as f32;
        return radius;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    if base == e.global::<u32>(ACTIVATE_FORM_A) {
        radius = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_25d0,
            crate::pathing::requests::default_target_radius(e)
        ))
        .f64() as f32;
    }
    let package = e.vcall(p, 0x22c, &[]).u32();
    if package != 0 {
        let integer = typed_call!(
            crate::forms::FAMILY,
            0x0067_6280,
            crate::forms::package_place::location_radius_for(
                e,
                crate::word_as(package),
                crate::word_as(actor)
            )
        )
        .into_ret()
        .u32() as f32;
        radius = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(
                e,
                crate::word_as(x87_quiet_bits(radius.to_bits())),
                crate::word_as(integer.to_bits())
            )
        )
        .into_ret()
        .f64() as f32;
    }
    radius
}

/// `PatrolActorPackageData::SetNextReferenceForPatrol` (Xbox PDB), `(data,
/// 1)`.
const PATROL_SET_NEXT_REFERENCE: u32 = 0x009f_2ea0;

/// The squared horizontal distance between the actor and the patrol
/// reference and the vertical offset: the actor's point (slot +0x1F4) minus
/// the reference's, written to `vector`.
fn patrol_offset(e: &mut Engine, actor: u32, reference: u32, vector: u32) -> (f32, f32) {
    let reference_point = e.vcall(reference, 0x1f4, &[]).u32();
    let actor_point = e.vcall(actor, 0x1f4, &[]).u32();
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(actor_point),
            crate::word_as(vector),
            crate::word_as(reference_point)
        )
    );
    let length = typed_call!(
        crate::pathing::FAMILY,
        0x0059_5c80,
        crate::pathing::point::length_xy_squared(e, crate::word_as(vector))
    )
    .into_ret()
    .f64() as f32;
    let height = e.mem.f32(vector + 8);
    (length, height)
}

/// The wait value of the reference's type 0x6F extra data (0.0 for none).
fn patrol_wait(e: &mut Engine, reference: u32) -> f32 {
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32();
    let mut wait = 0.0f32;
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0041_fe90,
        crate::extra_data::rooms::patrol_ref_data(e, crate::word_as(list))
    )
    .into_ret()
    .u32()
        != 0
    {
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        )
        .into_ret()
        .u32();
        let extra = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_fe90,
            crate::extra_data::rooms::patrol_ref_data(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        wait = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7f50,
            crate::pathing::search::first_float(e, crate::word_as(extra))
        )
        .into_ret()
        .f64() as f32;
    }
    wait
}

// Typed from 0092b030
/// `MiddleHighProcess::ProcessPatrolTravelingToNextRef` (Xbox PDB):
/// `(process, actor, data)`. When the actor waits on a path (`008b3b90`)
/// slot +0x858 runs with (actor, data). With a patrol reference the
/// movement is set: mode 0x101, or, when `0067a480` allows it for the
/// package and the reference is farther than 64.0, the mode of slot
/// +0x34C with (actor, distance, the package radius from the actor to its
/// location (`TESPackage::GetPackageRadiusActorToLocation`, Xbox PDB), twice
/// that, 0, 0);
/// then slot +0x350 runs with (actor, mode, running). A furniture
/// reference (form type 0x27) is used through slot +0x844 and, when it is
/// the process's furniture in furniture state 3 or 8, slot +0x860 runs; the
/// call ends. Otherwise the arrival is decided from the horizontal offset
/// to the reference (against the squared patrol radius, plus 50.0 and a
/// wait of 0 while the actor still travels) and the height offset (against
/// 180 squared): slot +0x860 runs on arrival and slot +0x858 while still
/// travelling.
pub fn middle_high_process_process_patrol_traveling_to_next_ref(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    data: u32,
) {
    let p = this.addr();
    if typed_call!(
        crate::ai::FAMILY,
        0x008b_3b90,
        crate::ai::actor_pathing::is_pathing_failed(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        e.vcall(p, 0x858, &args![actor, data]);
        return;
    }
    let reference = typed_call!(
        crate::ai::FAMILY,
        0x009f_3390,
        crate::ai::components::patrol_actor_package_data_get_current_reference(
            e,
            crate::word_as(data)
        )
    )
    .into_ret()
    .u32();
    if reference != 0 {
        let mut mode = 0x101u32;
        let package = e.vcall(p, 0x27c, &[]).u32();
        let allows_speed = typed_call!(
            crate::forms::FAMILY,
            0x0067_a480,
            crate::forms::package_flags::pack_flag_2000(e, crate::word_as(package))
        )
        .into_ret()
        .u8();
        let mut running = false;
        if allows_speed != 0 {
            let distance = typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_23b0,
                crate::refr_3d::queries::tes_object_refr_get_distance_from_reference(
                    e,
                    crate::word_as(actor),
                    crate::word_as(reference),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .f64() as f32;
            let run_distance = x87_quiet(e.global::<f32>(PATROL_RUN_DISTANCE));
            running = f64::from(run_distance) < f64::from(distance);
            if running {
                let speed = typed_call!(
                    crate::forms::FAMILY,
                    0x0067_8670,
                    crate::forms::package_place::radius_actor_to_location(
                        e,
                        crate::word_as(package),
                        crate::word_as(actor),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .f64() as f32;
                let doubled = (f64::from(speed) + f64::from(speed)) as f32;
                mode = e
                    .vcall(
                        p,
                        0x34c,
                        &args![
                            actor,
                            x87_quiet_bits(distance.to_bits()),
                            x87_quiet_bits(speed.to_bits()),
                            x87_quiet_bits(doubled.to_bits()),
                            0u32,
                            0u32
                        ],
                    )
                    .u32();
            }
        }
        e.vcall(p, 0x350, &args![actor, mode, running as u32]);
    }
    if reference != 0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
        )
        .into_ret()
        .u32()
            == 0x27
        {
            e.vcall(p, 0x844, &args![actor, reference]);
            if reference == e.mem.u32(p + 0x140) {
                let state = e.vcall(p, 0x4bc, &[]).u32();
                if state == 3 || e.vcall(p, 0x4bc, &[]).u32() == 8 {
                    e.vcall(p, 0x860, &args![actor, data]);
                }
            }
            return;
        }
    }
    let mut has_idles = false;
    let package = e.vcall(p, 0x27c, &[]).u32();
    if package != 0 {
        let collection = typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(package))
        )
        .into_ret()
        .u32();
        if collection != 0
            && (typed_call!(
                crate::ai::FAMILY,
                0x0092_b440,
                crate::ai::methods::middlehighprocess_get_offset(e, crate::word_as(collection))
            )
            .into_ret()
            .u32() as i32)
                > 0
        {
            has_idles = true;
        }
    }
    let path_complete = typed_call!(
        crate::ai::FAMILY,
        0x008b_3bb0,
        crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
    )
    .into_ret()
    .u8();
    let path_word = e.mem.u32(actor + 0x190);
    let progress = typed_call!(
        crate::ai::FAMILY,
        0x009d_cbf0,
        crate::ai::actor_mover::current_percent(e, crate::word_as(path_word))
    )
    .into_ret()
    .f64() as f32;
    let progress_limit = x87_quiet(e.global::<f32>(PATH_PROGRESS_LIMIT));
    if path_complete == 0 {
        if has_idles {
            return;
        }
        if f64::from(progress_limit) >= f64::from(progress) || progress.is_nan() {
            return;
        }
    }
    e.with_stack(0x10, |e, vector| {
        let vector = vector.addr();
        let (length, height) = patrol_offset(e, actor, reference, vector);
        let radius = patrol_radius(e, p, actor, reference);
        let radius_squared = (f64::from(radius) * f64::from(radius)) as f32;
        let height_squared = f64::from(height) * f64::from(height);
        let mut waiting_done = false;
        if path_complete == 0 {
            let margin = (f64::from(radius) + PATROL_RADIUS_MARGIN) as f32;
            let margin_squared = (f64::from(margin) * f64::from(margin)) as f32;
            if f64::from(margin_squared) < f64::from(length) {
                return;
            }
            if height_squared > PATROL_HEIGHT_LIMIT_SQUARED {
                return;
            }
            if patrol_wait(e, reference) != 0.0 {
                return;
            }
            waiting_done = true;
        }
        let travelling = f64::from(radius_squared) < f64::from(length)
            && height_squared < PATROL_HEIGHT_LIMIT_SQUARED;
        if waiting_done || !travelling {
            e.vcall(p, 0x860, &args![actor, data]);
        } else {
            e.vcall(p, 0x858, &args![actor, data]);
        }
    });
}

/// The double 180.0 (exe double at `0x0104ed58`): the height limit of
/// `ProcessPatrolAtRef`.
const AT_REF_HEIGHT_LIMIT: f64 = 180.0;
/// `Actor::IsPlayingLowerBodySpecialIdle` (Xbox PDB), `(actor)`.
const ACTOR_PLAYING_LOWER_BODY_IDLE: u32 = 0x008b_a530;

// Typed from 0092b570
/// `MiddleHighProcess::ProcessPatrolAtRef` (Xbox PDB): `(process, actor,
/// data)`. Without a patrol reference: slot +0x858 runs with (actor, data)
/// when `SetNextReferenceForPatrol(data, 1)` finds another, else slot
/// +0x284 with -1. With one, when the actor's path is complete and the
/// actor is farther from the reference than the patrol radius (squared) or
/// above the height limit (180), slot +0x858 runs and the call ends.
/// Otherwise the wait value of the reference's extra data decides: when it
/// is positive for a type 0x30 reference slot +0x868 runs with (actor,
/// reference); the elapsed time (data +8) grows by the frame time and,
/// once at least the wait and unless the actor is playing a lower body
/// special idle (`008ba530`), the next reference is taken (slot +0x858) or
/// slot +0x288 runs with (actor, 1).
pub fn middle_high_process_process_patrol_at_ref(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    data: u32,
) {
    let p = this.addr();
    let reference = typed_call!(
        crate::ai::FAMILY,
        0x009f_3390,
        crate::ai::components::patrol_actor_package_data_get_current_reference(
            e,
            crate::word_as(data)
        )
    )
    .into_ret()
    .u32();
    if reference == 0 {
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009f_2ea0,
            crate::ai::ai_059::patrol_actor_package_data_set_next_reference_for_patrol(
                e,
                crate::word_as(data),
                crate::word_as(1u32)
            )
        ))
        .bool()
        {
            e.vcall(p, 0x858, &args![actor, data]);
        } else {
            e.vcall(p, 0x284, &args![u32::MAX]);
        }
        return;
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x008b_3bb0,
        crate::ai::actor_pathing::is_pathing_complete(e, crate::word_as(actor))
    )
    .into_ret()
    .bool()
    {
        let leaves = e.with_stack(0x10, |e, vector| {
            let vector = vector.addr();
            let (length, height) = patrol_offset(e, actor, reference, vector);
            let radius = patrol_radius(e, p, actor, reference);
            let radius_squared = (f64::from(radius) * f64::from(radius)) as f32;
            if f64::from(radius_squared) < f64::from(length) {
                return true;
            }
            let absolute = typed_call!(
                crate::magic::FAMILY,
                0x0040_8860,
                crate::magic::effect_setting::float_abs(
                    e,
                    crate::word_as(x87_quiet_bits(height.to_bits()))
                )
            )
            .into_ret()
            .f64();
            absolute > AT_REF_HEIGHT_LIMIT
        });
        if leaves {
            e.vcall(p, 0x858, &args![actor, data]);
            return;
        }
    }
    let wait = patrol_wait(e, reference);
    if wait > 0.0 {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
        )
        .into_ret()
        .u32()
            == 0x30
        {
            e.vcall(p, 0x868, &args![actor, reference]);
        }
    }
    let frame_time = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(GLOBAL_TIME_DATA))
    )
    .into_ret()
    .f64();
    let elapsed = (x87_step(frame_time) + f64::from(e.mem.f32(data + 8))).single();
    e.mem.set_f32(data + 8, elapsed);
    let elapsed = e.mem.f32(data + 8);
    if f64::from(wait) <= f64::from(elapsed) {
        if typed_call!(
            crate::ai::FAMILY,
            0x008b_a530,
            crate::ai::actor_p6::playing_lower_body_special_idle(e, crate::word_as(actor))
        )
        .into_ret()
        .bool()
        {
            return;
        }
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009f_2ea0,
            crate::ai::ai_059::patrol_actor_package_data_set_next_reference_for_patrol(
                e,
                crate::word_as(data),
                crate::word_as(1u32)
            )
        ))
        .bool()
        {
            e.vcall(p, 0x858, &args![actor, data]);
        } else {
            e.vcall(p, 0x288, &args![actor, 1u32]);
        }
    }
}

/// `(object)`: the object's damage node array at +0x34 (`006a9540`, the
/// same getter as the path location).
/// `(node)`: the node's name data (`007fa950`) and `(root, name)` the node
/// found under the root (`004aae30`, cdecl); `(node)` the node's slot index
/// (`005e5300`); `BGSBodyPartData::GetBodyPart` (Xbox PDB) `(data, flag)`;
/// `(part)` its node name (`0043b230`). None has an engine map name except
/// `GetBodyPart`.
const NODE_NAME: u32 = 0x007f_a950;
const FIND_NODE: u32 = 0x004a_ae30;
const NODE_SLOT: u32 = 0x005e_5300;
const BODY_PART_DATA_GET_BODY_PART: u32 = 0x005e_50f0;
const BODY_PART_NODE_NAME: u32 = 0x0043_b230;

// Typed from 0092b830
/// `MiddleHighProcess::StoreDamageNodes` (Xbox PDB): `(process, root,
/// data)`. For each of the 15 body part entries of `data` (`006a9540`, the
/// array at +0x34) that exists, finds its node under `root` (`004aae30`
/// with the entry's name, `007fa950`) and stores it at the entry's slot
/// (`005e5300`, +0x1DC + 4 * slot). The data's body parts 1 and 0
/// (`BGSBodyPartData::GetBodyPart`) with a node name (`0043b230`) have
/// their nodes found under `root` and stored at +0x218 and +0x21C.
pub fn middle_high_process_store_damage_nodes(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    root: u32,
    data: u32,
) {
    let p = this.addr();
    let entries = typed_call!(
        crate::pathing::FAMILY,
        0x006a_9540,
        crate::pathing::search::at_34(e, crate::word_as(data))
    )
    .into_ret()
    .u32();
    for index in 0..15u32 {
        let entry = e.mem.u32(entries + index * 4);
        if entry == 0 {
            continue;
        }
        let name = typed_call!(
            crate::ai_queries::FAMILY,
            0x007f_a950,
            crate::ai_queries::queries::held_package(e, crate::word_as(entry))
        )
        .into_ret()
        .u32();
        let node = if name != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_ae30,
                crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                    e,
                    crate::word_as(root),
                    crate::word_as(name)
                )
            )
            .addr()
        } else {
            0
        };
        let slot = typed_call!(
            crate::forms::FAMILY,
            0x005e_5300,
            crate::forms::bgsbodypartdata::fn_005e5300(e, crate::word_as(entry))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(
            p.wrapping_add(slot.wrapping_mul(4)).wrapping_add(0x1dc),
            node,
        );
    }
    let first = if data != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x005e_50f0,
            crate::forms::bgsbodypartdata::bgs_body_part_data_get_body_part(
                e,
                crate::word_as(data),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    if first != 0
        && typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(first))
        )
        .addr()
            != 0
    {
        let name = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(first))
        )
        .addr();
        let node = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(root),
                crate::word_as(name)
            )
        )
        .addr();
        e.mem.set_u32(p + 0x218, node);
    }
    let second = if data != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x005e_50f0,
            crate::forms::bgsbodypartdata::bgs_body_part_data_get_body_part(
                e,
                crate::word_as(data),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    if second != 0
        && typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(second))
        )
        .addr()
            != 0
    {
        let name = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(second))
        )
        .addr();
        let node = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(root),
                crate::word_as(name)
            )
        )
        .addr();
        e.mem.set_u32(p + 0x21c, node);
    }
}

/// `TESBipedModelForm` accessors on the armor's biped data at +0x70:
/// `(biped)` bit 4 of its byte at +8 (`00480d30`), `(biped)`
/// `IsPowerArmor` (`00480d10`, Xbox PDB), `(biped, slot, a, b)`
/// `FillsBipedSlot` (`00480af0`, Xbox PDB) and `(biped)` bit 0x80 of the
/// byte at +8 (`004c0bd0`).
const BIPED_FLAG_4: u32 = 0x0048_0d30;
const BIPED_IS_POWER_ARMOR: u32 = 0x0048_0d10;
const BIPED_FILLS_SLOT: u32 = 0x0048_0af0;
const BIPED_FLAG_80: u32 = 0x004c_0bd0;
/// `ItemChange::GetWorn` (Xbox PDB), `(item change, 0)`.
const ITEM_CHANGE_GET_WORN: u32 = 0x004b_ddd0;
/// `(actor)`: the actor's word at +0x1B4 (`005d9f90`, the engine map has no
/// name).
const ACTOR_WORD_1B4: u32 = 0x005d_9f90;

// Typed from 0092baa0
// `Actor::GetInventoryChanges` (`004bf220`, `(actor)`): the actor's
// inventory change list holder; the engine map has no name.
// `(actor)`: a word of the actor (`008b70d0`, the engine map has no name).

/// `MiddleHighProcess::UpdateArmorWorn` (Xbox PDB): `(process, actor)`.
/// Recomputes the worn armor flags +0x127..+0x12A from the actor's worn
/// armor forms (type 0x18): +0x12A when the biped data has flag 4, +0x129
/// or +0x128 for power armor depending on whether it fills slot 1 or 0,
/// +0x127 for biped data with flag 0x80 filling neither. The walk stops when
/// +0x128, +0x129 and +0x12A are all set. When the gate object
/// (`0042ce10` on the word at `0x011ddf38`) is false, +0x12A or +0x128
/// changed, +0x135 is clear, an item is held (+0x114) and the actor's slot
/// +0x218 is true, slot +0x1CC runs with (0, actor word at +0x1B4,
/// actor word `008b70d0`, actor).
pub fn middle_high_process_update_armor_worn(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) {
    let p = this.addr();
    let old_power = e.mem.u8(p + 0x128);
    let old_flag = e.mem.u8(p + 0x12a);
    e.mem.set_u8(p + 0x127, 0);
    e.mem.set_u8(p + 0x128, 0);
    e.mem.set_u8(p + 0x129, 0);
    e.mem.set_u8(p + 0x12a, 0);
    let inventory = typed_call!(
        crate::forms::FAMILY,
        0x004b_f220,
        crate::forms::component_queries::inventory_changes_get_inventory_changes(
            e,
            crate::word_as(actor)
        )
    )
    .into_ret()
    .u32();
    let mut node = e.mem.u32(inventory);
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        if e.mem.u8(p + 0x128) != 0 && e.mem.u8(p + 0x129) != 0 && e.mem.u8(p + 0x12a) != 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(slot);
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        if typed_call!(
            crate::forms::FAMILY,
            0x004b_ddd0,
            crate::forms::record_streams::item_change_get_worn(
                e,
                crate::word_as(entry),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u8()
            != 0
            && typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
            )
            .into_ret()
            .u32()
                == 0x18
        {
            let biped = form + 0x70;
            if typed_call!(
                crate::forms::FAMILY,
                0x0048_0d30,
                crate::forms::fields::tesbipedmodelform_test_bit_2_at_8(e, crate::word_as(biped))
            )
            .into_ret()
            .u8()
                != 0
            {
                e.mem.set_u8(p + 0x12a, 1);
            }
            if typed_call!(
                crate::forms::FAMILY,
                0x0048_0d10,
                crate::forms::fields::tes_biped_model_form_is_power_armor(e, crate::word_as(biped))
            )
            .into_ret()
            .u8()
                != 0
            {
                let fills_first = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_0af0,
                    crate::forms::biped::fills_slot(
                        e,
                        crate::word_as(biped),
                        crate::word_as(1u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                ))
                .u8();
                if fills_first != 0
                    || engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0048_0af0,
                        crate::forms::biped::fills_slot(
                            e,
                            crate::word_as(biped),
                            crate::word_as(0u32),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    ))
                    .u8()
                        != 0
                {
                    e.mem.set_u8(p + 0x129, 1);
                } else {
                    e.mem.set_u8(p + 0x128, 1);
                }
            }
            if typed_call!(
                crate::forms::FAMILY,
                0x004c_0bd0,
                crate::forms::fields::inventorychanges_test_bit_7_at_8(e, crate::word_as(biped))
            )
            .into_ret()
            .u8()
                != 0
                && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_0af0,
                    crate::forms::biped::fills_slot(
                        e,
                        crate::word_as(biped),
                        crate::word_as(1u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                ))
                .u8()
                    == 0
                && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_0af0,
                    crate::forms::biped::fills_slot(
                        e,
                        crate::word_as(biped),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                ))
                .u8()
                    == 0
            {
                e.mem.set_u8(p + 0x127, 1);
            }
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let gate = e.global::<u32>(SAVE_LOAD_GAME);
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(gate))
    )
    .into_ret()
    .u8()
        != 0
    {
        return;
    }
    let changed = old_flag != e.mem.u8(p + 0x12a) || old_power != e.mem.u8(p + 0x128);
    if changed
        && e.mem.u8(p + 0x135) == 0
        && e.mem.u32(p + 0x114) != 0
        && e.vcall(actor, 0x218, &[]).u8() != 0
    {
        let word = typed_call!(
            crate::ai::FAMILY,
            0x008b_70d0,
            crate::ai::actor_frame::actor_animation(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        let base = typed_call!(
            crate::scripts::FAMILY,
            0x005d_9f90,
            crate::scripts::fields::tesscriptfunctions_read_u32_at_1b4(e, crate::word_as(actor))
        )
        .into_ret()
        .u32();
        e.vcall(p, 0x1cc, &args![0u32, base, word, actor]);
    }
}

/// `(weapon form, actor)`: the projectile entry of the form (`00525a90`, the
/// engine map has no name) and `BGSProjectile::GetPreCloneCount` (Xbox
/// PDB), `(entry, weapon form)` (RET 4).
const FORM_PROJECTILE: u32 = 0x0052_5a90;
const PROJECTILE_GET_PRE_CLONE_COUNT: u32 = 0x004f_e080;
/// `ModelLoader::FindModel` (Xbox PDB), `(model loader, the model's +0x14 answer,
/// handle address)` (RET 8); the model loader is the word at `0x011c3b3c`.
const MODEL_LOADER_FIND_MODEL: u32 = 0x0044_72a0;
/// `(node name holder, count)`: constructs a 12 byte object (`004b0da0`) and
/// `(list, object)` takes it (`0092c8b0`); the engine map has no names.
const PROJECTILE_CLONE_CONSTRUCT: u32 = 0x004b_0da0;
/// The destructor of the handle `NiPointer` (`0040c110`).
const HANDLE_DESTRUCT: u32 = 0x0040_c110;

// Typed from 0092bd00
/// `MiddleHighProcess::TryReserveProjectileClones` (Xbox PDB): `(process,
/// actor)`. Does nothing when the word list at +0x120 already has a first
/// word, or the one at +0x11C has none or fails `0043caa0`. The items
/// behind slots +0x148 and +0x14C must both exist; the inventory entry of
/// the first item's form for the actor (`00525a90`) gives a count
/// (`004fe080`); when positive the entry's object at +0x3C answers (slot
/// +0x14 with a handle) and `004472a0` runs with the word at `0x011c3b3c`;
/// with the handle's object having a node name (`0043b230`) a 12 byte
/// clone object is built (`004b0da0` with the name and the count) and taken
/// by the list at +0x120 (`0092c8b0`). The handle is destructed.
pub fn middle_high_process_try_reserve_projectile_clones(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) {
    let p = this.addr();
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, p + 0x120)) != 0 {
        return;
    }
    let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, p + 0x11c));
    if first == 0
        || typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_caa0,
            crate::cell_refs::methods::modelloader_test_finished_count_getter(
                e,
                crate::word_as(first)
            )
        )
        .into_ret()
        .u8()
            == 0
    {
        return;
    }
    let slot_first = e.vcall(p, 0x148, &[]).u32();
    let slot_second = e.vcall(p, 0x14c, &[]).u32();
    let item_form = if slot_first != 0 {
        let item = e.vcall(p, 0x148, &[]).u32();
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item))
    } else {
        0
    };
    let second_form = if slot_second != 0 {
        let item = e.vcall(p, 0x14c, &[]).u32();
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item))
    } else {
        0
    };
    if item_form == 0 || second_form == 0 {
        return;
    }
    if e.call(FORM_PROJECTILE, &args![item_form, actor]).u32() == 0 {
        return;
    }
    let entry = e.call(FORM_PROJECTILE, &args![item_form, actor]).u32();
    // 0092be32: `00525a90` takes one word (RET 4, the actor); the item form pushed
    // before it is the word of `004fe080` (RET 4).
    let count = typed_call!(
        crate::forms::FAMILY,
        0x004f_e080,
        crate::forms::bgsprojectile::bgs_projectile_get_pre_clone_count(
            e,
            crate::word_as(entry),
            crate::word_as(item_form)
        )
    )
    .into_ret()
    .u32() as i32;
    if count <= 0 {
        return;
    }
    e.with_stack(4, |e, handle| {
        let handle = handle.addr();
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(e, crate::word_as(handle), crate::word_as(0u32))
        );
        let entry = e.call(FORM_PROJECTILE, &args![item_form, actor]).u32();
        let object = entry + 0x3c;
        // 0092be76: the model's +0x14 (`00408da0`, plain RET) takes no stack word; the
        // pushed handle address is the last word of `004472a0` (RET 8).
        let answer = e.vcall(object, 0x14, &args![]).u32();
        let target = e.global::<u32>(MODEL_LOADER);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_72a0,
            crate::cell_refs::model_requests::model_loader_find_model(
                e,
                crate::word_as(target),
                crate::word_as(answer),
                crate::word_as(handle)
            )
        );
        let handle_object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, handle));
        if handle_object != 0
            && typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b230,
                crate::dispatch::scene::first_controller(e, crate::word_as(handle_object))
            )
            .addr()
                != 0
        {
            let memory = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(0xcu32))
            )
            .into_ret()
            .u32();
            let clone = if memory != 0 {
                let handle_object =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, handle));
                let name = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b230,
                    crate::dispatch::scene::first_controller(e, crate::word_as(handle_object))
                )
                .addr();
                typed_call!(
                    crate::forms::FAMILY,
                    0x004b_0da0,
                    crate::forms::operations::construct(
                        e,
                        crate::word_as(memory),
                        crate::word_as(name),
                        crate::word_as(count as u32)
                    )
                )
                .addr()
            } else {
                0
            };
            typed_call!(
                crate::ai::FAMILY,
                0x0092_c8b0,
                crate::ai::methods::middlehighprocess_update_cell_release(
                    e,
                    crate::word_as(p + 0x120),
                    crate::word_as(clone)
                )
            );
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0040_c110,
            crate::magic::operations::invoke_2(e, crate::word_as(handle))
        );
    });
}

/// `(this)`: the constructor of a hide-dismembered-limb entry
/// (`0092c0c0`, 0x14 bytes, in the next part of this unit).
const DEFERRED_HIDE_CONSTRUCT: u32 = 0x0092_c0c0;

// Typed from 0092bff0
/// `MiddleHighProcess::DeferHideDismemberedLimb` (Xbox PDB): `(process, a,
/// b, c, d)`. Builds a 0x14 byte entry (`0092c0c0`): float at +0 set to 0.0,
/// `a` at +4, `b` and `c` assigned to the pointers at +8 and +0xC, byte `d`
/// at +0x10; the entry is appended to the list at +0x1B0.
pub fn middle_high_process_defer_hide_dismembered_limb(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    a: u32,
    b: u32,
    c: u32,
    d: u8,
) {
    let p = this.addr();
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x14u32))
    )
    .into_ret()
    .u32();
    let entry = if memory != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0092_c0c0,
            crate::ai::actor_state::middlehighprocess_construct(e, crate::word_as(memory))
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    e.mem.set_f32(entry, 0.0);
    e.mem.set_u8(entry + 0x10, d);
    e.mem.set_u32(entry + 4, a);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(entry + 8), crate::word_as(b))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(entry + 0xc), crate::word_as(c))
    );
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), entry);
        typed_call!(
            crate::forms::FAMILY,
            0x005a_e3d0,
            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                e,
                crate::word_as(p + 0x1b0),
                crate::word_as(cell.addr())
            )
        );
    });
}
/// The float game setting object `UpdateDeferredHideDismemberedLimbs`
/// reads while the VATS mode is 4.
const HIDE_DELAY_SETTING_VATS: u32 = 0x011c_f9e0;
/// The float game setting object it reads otherwise.
const HIDE_DELAY_SETTING: u32 = 0x011c_f338;
/// `Actor::FillBoneArray` (Xbox PDB), `(actor, first word of the entry's
/// +8 pointer, 0)`.
const ACTOR_FILL_BONE_ARRAY: u32 = 0x008b_6ff0;
/// `Actor::HideDismemberedLimb` (Xbox PDB), `(actor, entry word +4, the
/// +8 pointer's first word, the +0xC pointer's first word, entry byte
/// +0x10)`.
const ACTOR_HIDE_DISMEMBERED_LIMB: u32 = 0x008b_6290;

// Typed from 0092c120
/// `MiddleHighProcess::UpdateDeferredHideDismemberedLimbs` (Xbox PDB):
/// `(process, actor, delta)`. Walks the list at +0x1B0 of entries made by
/// `DeferHideDismemberedLimb`. An entry whose +8 pointer is null or points
/// at something whose second word is at most 1 (or likewise for its +0xC
/// pointer) is finished; otherwise, once its float at +0 (grown by `delta`)
/// exceeds the game setting (the VATS-mode setting while the VATS object's
/// mode is 4), the actor's bone array is filled and the limb hidden, and
/// the entry is finished. A finished entry is deleted and removed from the
/// list.
pub fn middle_high_process_update_deferred_hide_dismembered_limbs(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
    delta: f32,
) {
    let mode = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, VATS));
    let setting = if mode == 4 {
        HIDE_DELAY_SETTING_VATS
    } else {
        HIDE_DELAY_SETTING
    };
    let slot = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    let threshold = x87_quiet(e.mem.f32(slot));
    let mut list = this.addr() + 0x1b0;
    let mut previous = 0u32;
    loop {
        if list == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            return;
        }
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let entry = e.mem.u32(item);
        let mut finished = false;
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry + 8)) == 0 {
            finished = true;
        } else {
            let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry + 8));
            if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, first)) <= 1 {
                finished = true;
            } else if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry + 0xc)) != 0 {
                let second =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry + 0xc));
                if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, second)) <= 1 {
                    finished = true;
                }
            }
        }
        let grown = (f64::from(x87_quiet(e.mem.f32(entry))) + f64::from(x87_quiet(delta))) as f32;
        e.mem.set_f32(entry, grown);
        // `FCOMPP` of the setting against the entry's float, then the
        // parity test: the body runs only when the setting is below it.
        if !finished && f64::from(threshold) < f64::from(e.mem.f32(entry)) {
            let bones = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry + 8));
            typed_call!(
                crate::ai::FAMILY,
                0x008b_6ff0,
                crate::ai::actor_limbs::fill_bone_array(
                    e,
                    crate::word_as(actor),
                    crate::word_as(bones),
                    crate::word_as(0u32)
                )
            );
            let flag = u32::from(e.mem.u8(entry + 0x10));
            let second = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry + 0xc));
            let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry + 8));
            let word = e.mem.u32(entry + 4);
            typed_call!(
                crate::ai::FAMILY,
                0x008b_6290,
                crate::ai::actor_limbs::hide_dismembered_limb(
                    e,
                    crate::word_as(actor),
                    crate::word_as(word),
                    crate::word_as(first),
                    crate::word_as(second),
                    crate::word_as(flag)
                )
            );
            finished = true;
        }
        if !finished {
            previous = list;
            list = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
        } else {
            if entry != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0091_4ab0,
                    crate::ai::destroy::middlehighprocess_scalar_deleting_destructor_1(
                        e,
                        crate::word_as(entry),
                        crate::word_as(1u32)
                    )
                );
            }
            if previous == 0 {
                typed_call!(
                    crate::sky::FAMILY,
                    0x0063_f7b0,
                    crate::sky::runs::pop_first_node(e, crate::word_as(list))
                );
            } else {
                e.with_stack(4, |e, cell| {
                    e.mem.set_u32(cell.addr(), entry);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5330,
                        crate::ai::combat_behavior::remove_list_item_by_pointer(
                            e,
                            crate::word_as(previous),
                            crate::word_as(cell.addr())
                        )
                    );
                });
                list = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, previous));
            }
        }
    }
}

/// `(object)`: true when `0082_56d0` (`LIST_IS_EMPTY`) of the object is
/// false (`00493830`).
const NOT_EMPTY: u32 = 0x0049_3830;

// Typed from 0092c340
/// `MiddleHighProcess::HasMovementAnim` (Xbox PDB): `(process, group)`.
/// Without the object at +0x1C0, or when `00493830` of it is true, or for
/// a group outside the cached range, the answer is yes. Otherwise a
/// two-bit cache at +0x22C per group (1 loaded, 2 not loaded) answers,
/// and a miss asks `Animation::GroupLoaded` of that object, records it and answers its byte
/// as it is (92c3c3, 92c3ee).
pub fn middle_high_process_has_movement_anim(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    group: u32,
) -> u8 {
    let p = this.addr();
    let animation = e.mem.u32(p + 0x1c0);
    if animation == 0
        || typed_call!(
            crate::forms::FAMILY,
            0x0049_3830,
            crate::forms::methods::get_offset_2(e, crate::word_as(animation))
        )
        .into_ret()
        .eax as u8
            != 0
    {
        return 1;
    }
    let shift = group.wrapping_mul(2).wrapping_sub(6);
    if shift > 0x20 {
        return 1;
    }
    let cached = e.mem.u32(p + 0x22c) >> (shift & 31);
    if cached & 1 != 0 {
        return 1;
    }
    if cached & 2 != 0 {
        return 0;
    }
    let loaded = typed_call!(
        crate::animation::FAMILY,
        0x0049_4710,
        crate::animation::anim_object::group_loaded(
            e,
            crate::word_as(animation),
            crate::word_as(group & 0xffff)
        )
    )
    .into_ret()
    .eax as u8;
    let state: u32 = if loaded != 0 { 1 } else { 2 };
    let flags = (state << (shift & 31)) | e.mem.u32(p + 0x22c);
    e.mem.set_u32(p + 0x22c, flags);
    loaded
}

/// `HitData::HitData` (Xbox PDB), `(hit data)`.
const HIT_DATA_CONSTRUCT: u32 = 0x009b_4d90;
/// `HitData::ClearData` (Xbox PDB), `(hit data)`.
const HIT_DATA_CLEAR: u32 = 0x009b_4dc0;

/// Makes the `HitData` (0x64 bytes) at `process + offset` when it does not
/// exist yet; returns whether it was made.
fn make_hit_data(e: &mut Engine, process: u32, offset: u32) -> bool {
    if e.mem.u32(process + offset) != 0 {
        return false;
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x64u32))
    )
    .into_ret()
    .u32();
    let hit = if block != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x009b_4d90,
            crate::ai::operations::hit_data_constructor(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(process + offset, hit);
    true
}

// Typed from 0092c4a0
/// `MiddleHighProcess::ClearLastHitData` (Xbox PDB): makes the `HitData` at
/// +0x240 when missing (a fresh one is left as constructed), otherwise
/// clears it.
pub fn middle_high_process_clear_last_hit_data(e: &mut Engine, this: Ptr<MiddleHighProcess>) {
    let p = this.addr();
    if !make_hit_data(e, p, 0x240) {
        let data = e.mem.u32(p + 0x240);
        typed_call!(
            crate::ai::FAMILY,
            0x009b_4dc0,
            crate::ai::combat_procedures::hit_data_clear_data(e, crate::word_as(data))
        );
    }
}

// Typed from 0092c5e0
/// `MiddleHighProcess::ClearLastAttackHitData` (Xbox PDB): as
/// `ClearLastHitData` for the `HitData` at +0x254.
pub fn middle_high_process_clear_last_attack_hit_data(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
) {
    let p = this.addr();
    if !make_hit_data(e, p, 0x254) {
        let data = e.mem.u32(p + 0x254);
        typed_call!(
            crate::ai::FAMILY,
            0x009b_4dc0,
            crate::ai::combat_procedures::hit_data_clear_data(e, crate::word_as(data))
        );
    }
}

// Typed from 0092c680
/// `MiddleHighProcess::ClearFurnitureMarker` (Xbox PDB): unless the
/// save/load object's flag (`0042ce10`) or the data handler's byte
/// (`004226e0`) is set, un-reserves the marker slot (byte +0x144) of the
/// furniture reference at +0x140; then resets the slot to 0x7F, the
/// furniture mark at +0x148 to heading 0.0, its byte +0xE to 0 and its
/// origin point.
pub fn middle_high_process_clear_furniture_marker(e: &mut Engine, this: Ptr<MiddleHighProcess>) {
    let p = this.addr();
    let save_load = e.global::<u32>(SAVE_LOAD_GAME);
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(save_load))
    )
    .into_ret()
    .eax as u8
        == 0
        && e.mem.u32(p + 0x140) != 0
    {
        let handler = e.global::<u32>(DATA_HANDLER);
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0042_26e0,
            crate::extra_data::followers::clearing_data(e, crate::word_as(handler))
        )
        .into_ret()
        .eax as u8
            == 0
        {
            let reference = e.mem.u32(p + 0x140);
            let slot = u32::from(e.mem.u8(p + 0x144));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8150,
                crate::cell_refs::reference_streams::tes_object_refr_set_marker_reserved(
                    e,
                    crate::word_as(reference),
                    crate::word_as(slot),
                    crate::word_as(0u32)
                )
            );
        }
    }
    e.mem.set_u8(p + 0x144, 0x7f);
    typed_call!(
        crate::scene::FAMILY,
        0x00c5_4550,
        crate::scene::bsfurnituremarker::furniture_mark_set_heading(
            e,
            crate::word_as(p + 0x148),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_8ab0,
        crate::cell_refs::fields::tesobjectrefr_write_u8_at_e(
            e,
            crate::word_as(p + 0x148),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0098_ddd0,
        crate::ai::combat_behavior::combatgroup_initialize(
            e,
            crate::word_as(p + 0x148),
            crate::word_as(FURNITURE_MARK_ORIGIN)
        )
    );
}

/// `(this, mask, value)` (actor.cpp): sets or clears the flag `mask`
/// according to `value` when the word at +0x2C of `this` is non-null.
const CACHED_FLAG_SET: u32 = 0x008a_cf70;
/// `(extra data list)`: a byte (extradatalist.cpp).
const EXTRA_LIST_BYTE: u32 = 0x0041_8a80;

// Typed from 0092c720
/// `MiddleHighProcess::CheckCachedValueFlags` (Xbox PDB): `(this, actor)`.
/// Sets flag 0x20000000 of `this` to whether the value 0x10 read through
/// slot +0x20 of the object at the actor's +0xA4 exceeds the one read
/// through slot +0xC (each a float in `ST0`), flag 0x40000000 the same for
/// the value 0x16, and flag 0x10000000 from `00418a80` of the actor's
/// extra data list (`005d43c0`), all through `008acf70`.
pub fn middle_high_process_check_cached_value_flags(
    e: &mut Engine,
    this: Ptr<MiddleHighProcess>,
    actor: u32,
) {
    let p = this.addr();
    let part = actor + 0xa4;
    let base_10 = e.vcall(part, 0xc, &args![0x10u32]).f64();
    let current_10 = e.vcall(part, 0x20, &args![0x10u32]).f64();
    let low = current_10 > base_10;
    let base_16 = e.vcall(part, 0xc, &args![0x16u32]).f64();
    let current_16 = e.vcall(part, 0x20, &args![0x16u32]).f64();
    let high = current_16 > base_16;
    typed_call!(
        crate::ai::FAMILY,
        0x008a_cf70,
        crate::ai::actor_life_state::set_process_flag(
            e,
            crate::word_as(p),
            crate::word_as(0x2000_0000u32),
            crate::word_as(u32::from(low))
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008a_cf70,
        crate::ai::actor_life_state::set_process_flag(
            e,
            crate::word_as(p),
            crate::word_as(0x4000_0000u32),
            crate::word_as(u32::from(high))
        )
    );
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    )
    .into_ret()
    .u32();
    let flag = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8a80,
        crate::extra_data::access::is_ghost(e, crate::word_as(list))
    )
    .into_ret()
    .eax as u8;
    typed_call!(
        crate::ai::FAMILY,
        0x008a_cf70,
        crate::ai::actor_life_state::set_process_flag(
            e,
            crate::word_as(p),
            crate::word_as(0x1000_0000u32),
            crate::word_as(u32::from(flag))
        )
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0092_4b90,
            middle_high_process_load_game(Ptr<MiddleHighProcess>, u32, u32, u32)
        ),
        entry!(
            0x0092_5490,
            middle_high_process_init_load_game(Ptr<MiddleHighProcess>, u32, u32, u32)
        ),
        entry!(
            0x0092_5700,
            middle_high_process_finish_init_load_game(Ptr<MiddleHighProcess>, u32, u32, u32)
        ),
        entry!(
            0x0092_6000,
            middle_high_process_revert(Ptr<MiddleHighProcess>, u32, u32)
        ),
        entry!(0x0092_6690, fn_00926690(Ptr<MiddleHighProcess>, u32)),
        entry!(
            0x0092_6a20,
            middle_high_process_save_game_ov2(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0092_7000,
            middle_high_process_load_game_ov2(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0092_78d0,
            middle_high_process_init_load_game_ov2(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0092_7d70,
            middle_high_process_finish_load_game(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0092_80f0,
            middle_high_process_revert_ov2(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0092_8880,
            middle_high_process_save_char_controller_ov2(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0092_8a50,
            middle_high_process_load_char_controller(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0092_8d90,
            middle_high_process_refresh_magic_shader_effects(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0092_94b0,
            middle_high_process_move_attached_arrows_to_parent_cell(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0092_95c0,
            middle_high_process_update_aim_sequences(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0092_9820,
            fn_00929820(Ptr<MiddleHighProcess>, u32) -> bool
        ),
        entry!(0x0092_9960, fn_00929960(Ptr<MiddleHighProcess>, u32, u8)),
        entry!(
            0x0092_9d40,
            middle_high_process_clear_automatic_shots_to_fire(Ptr<MiddleHighProcess>, u8)
        ),
        entry!(
            0x0092_9df0,
            middle_high_process_get_automatic_shots_to_fire(Ptr<MiddleHighProcess>, u32) -> u8
        ),
        entry!(
            0x0092_9fc0,
            middle_high_process_process_sand_box(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0092_a9b0,
            middle_high_process_process_use_furniture(Ptr<MiddleHighProcess>, u32, u32) -> bool
        ),
        entry!(
            0x0092_ac10,
            middle_high_process_process_movement_blocked(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0092_b030,
            middle_high_process_process_patrol_traveling_to_next_ref(
                Ptr<MiddleHighProcess>,
                u32,
                u32,
            )
        ),
        entry!(
            0x0092_b570,
            middle_high_process_process_patrol_at_ref(Ptr<MiddleHighProcess>, u32, u32)
        ),
        entry!(
            0x0092_b830,
            middle_high_process_store_damage_nodes(Ptr<MiddleHighProcess>, u32, u32)
        ),
        entry!(
            0x0092_baa0,
            middle_high_process_update_armor_worn(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0092_bd00,
            middle_high_process_try_reserve_projectile_clones(Ptr<MiddleHighProcess>, u32)
        ),
        entry!(
            0x0092_bff0,
            middle_high_process_defer_hide_dismembered_limb(
                Ptr<MiddleHighProcess>,
                u32,
                u32,
                u32,
                u8,
            )
        ),
        entry!(
            0x0092_c120,
            middle_high_process_update_deferred_hide_dismembered_limbs(
                Ptr<MiddleHighProcess>,
                u32,
                f32,
            )
        ),
        entry!(
            0x0092_c340,
            middle_high_process_has_movement_anim(Ptr<MiddleHighProcess>, u32) -> u8
        ),
        entry!(
            0x0092_c4a0,
            middle_high_process_clear_last_hit_data(Ptr<MiddleHighProcess>)
        ),
        entry!(
            0x0092_c5e0,
            middle_high_process_clear_last_attack_hit_data(Ptr<MiddleHighProcess>)
        ),
        entry!(
            0x0092_c680,
            middle_high_process_clear_furniture_marker(Ptr<MiddleHighProcess>)
        ),
        entry!(
            0x0092_c720,
            middle_high_process_check_cached_value_flags(Ptr<MiddleHighProcess>, u32)
        ),
    ]
}
