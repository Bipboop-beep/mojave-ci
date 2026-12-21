use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `BipedAnim` (Xbox PDB), 0x2b4 bytes: the root node at +0, the five
    /// bones at +4 (8 bytes each, [`bone`]), the 20 slots at +0x2c (16 bytes
    /// each, [`object`]), the 20 buffered slots at +0x16c ([`buffered`]), the
    /// weapon offset and the requester.
    pub struct BipedAnim: 0x2b4 {
        /// `root` (Xbox PDB): the skeleton's `NiNode*`.
        0x000 root: Ptr,
        /// `m_fWeaponOffset` (Xbox PDB).
        0x2ac m_fWeaponOffset: f32,
        /// `m_pRequester` (Xbox PDB): the `TESObjectREFR*` (an actor) the
        /// parts are loaded for.
        0x2b0 m_pRequester: Ptr,
    }
}

layout! {
    /// `BIPOBJECT` (Xbox PDB), 16 bytes: one biped slot.
    pub struct BipedObject: 0x10 {
        /// `pParent` (Xbox PDB): the form (`TESForm*`) filling the slot.
        0x00 pParent: Ptr,
        /// `pPart` (Xbox PDB): the model (`TESModel*`) of the part.
        0x04 pPart: Ptr,
        /// `pPartClone` (Xbox PDB): the loaded clone (`NiAVObject*`).
        0x08 pPartClone: Ptr,
        /// `bSkinned` (Xbox PDB).
        0x0C bSkinned: bool,
    }
}

layout! {
    /// `BIPBONE` (Xbox PDB), 8 bytes: one named bone of the skeleton.
    pub struct BipedBone: 0x08 {
        /// `cFlags` (Xbox PDB): bit 0 is set once the bone is found.
        0x00 cFlags: u8,
        /// `pParent` (Xbox PDB): the bone's node, where parts are attached.
        0x04 pParent: Ptr,
    }
}

/// Number of bones in [`BipedAnim`] (`BipedAnim::bone`).
pub(crate) const BONE_COUNT: u32 = 5;
/// Number of biped slots (and of buffered slots).
pub(crate) const SLOT_COUNT: u32 = 20;
/// Offsets of the three arrays inside [`BipedAnim`].
pub(crate) const BONES_OFFSET: u32 = 0x04;
pub(crate) const OBJECTS_OFFSET: u32 = 0x2c;
pub(crate) const BUFFERED_OFFSET: u32 = 0x16c;
/// The slot of the weapon.
pub(crate) const WEAPON_SLOT: u32 = 5;

/// Bone `index` of `this` (`BipedAnim::bone[index]`).
pub(crate) fn bone(this: Ptr<BipedAnim>, index: u32) -> Ptr<BipedBone> {
    Ptr::new(this.addr().wrapping_add(BONES_OFFSET + 8 * index))
}

/// Slot `slot` of `this` (`BipedAnim::object[slot]`).
pub(crate) fn object(this: Ptr<BipedAnim>, slot: u32) -> Ptr<BipedObject> {
    Ptr::new(
        this.addr()
            .wrapping_add(OBJECTS_OFFSET.wrapping_add(slot.wrapping_mul(0x10))),
    )
}

/// Buffered slot `slot` of `this` (`BipedAnim::bufferedObjects[slot]`).
pub(crate) fn buffered(this: Ptr<BipedAnim>, slot: u32) -> Ptr<BipedObject> {
    Ptr::new(
        this.addr()
            .wrapping_add(BUFFERED_OFFSET.wrapping_add(slot.wrapping_mul(0x10))),
    )
}

// ---- Globals and data of the exe ----------------------------------------------

/// The global holding the `ModelLoader` (`011c3b3c`).
pub(crate) const MODEL_LOADER: u32 = 0x011c_3b3c;
/// The global holding the player character (`011dea3c`).
pub(crate) const PLAYER: u32 = 0x011d_ea3c;
/// The global holding the `TES` object (`011dea10`), `this` of
/// `TES::CreateDeepCopySameTextures`.
const TES_GLOBAL: u32 = 0x011d_ea10;
/// The data handler singleton pointer (`011c3f2c`).
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The save-load object pointer (`011de45c`).
const SAVE_LOAD: u32 = 0x011d_e45c;
/// The object at `011ddf38` whose flags `0042ce10` reads.
const FLAGS_OBJECT: u32 = 0x011d_df38;
/// A byte global tested before the FaceGen body texture palette is cleared
/// and before skin complexion is adjusted (its meaning is not confirmed).
const PALETTE_FLAG: u32 = 0x011c_5cb4;
/// Setting objects whose string value (`00408d60` gives its address) the
/// biped code tests for "not empty" (which settings they are is not
/// confirmed): `SETTING_FACE` alone, and the pair `004abfa0` tests.
const SETTING_FACE: u32 = 0x011c_5ef0;
/// Three-word global (zero) copied into a cloned node's translation
/// (`00440460`), and the nine-word global (identity) copied into its
/// rotation (`0043fa80`).
const ZERO_TRANSLATION: u32 = 0x011f_426c;
const IDENTITY_ROTATION: u32 = 0x011a_9448;
/// `-pi / 2` as a `float` (`01016b78`): the angle of the rotation about Y
/// `LoadBipedParts` applies to a FaceGen part.
const QUARTER_TURN_BACK: u32 = 0x0101_6b78;
/// Class argument of `00653270` (the class `ApplySkinnedObjects` asks the
/// object about).
const SKINNED_CLASS: u32 = 0x011f_9140;

/// The bone names: five `char*` (`01188b74`).
const BONE_NAMES: u32 = 0x0118_8b74;
/// The three slots that carry skin (`01188b88`; slots 2, 3 and 4).
const SKIN_SLOTS: u32 = 0x0118_8b88;
/// The 20 slot names, `char*` each (`01188b98`).
const SLOT_NAMES: u32 = 0x0118_8b98;
/// For each slot, the bone index it attaches to, or -1 (`01188be8`).
const SLOT_BONES: u32 = 0x0118_8be8;

/// Type descriptors `__RTDynamicCast` is given: `TESForm`, `TESRace`,
/// `TESBoundObject` and `TESNPC`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_RACE: u32 = 0x0118_6370;
const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
const TYPE_TES_NPC: u32 = 0x0118_3a1c;

/// The form type (`TESForm::cFormType`) `004ab400` and `004ab750` require
/// (a weapon form) and the one `LoadBipedParts` requires of the requester's
/// base form (an NPC).
const FORM_TYPE_WEAPON: u32 = 0x28;
const FORM_TYPE_NPC: u32 = 0x2a;

/// Texts: the root node name (`Bip01`), the log formats, the weapon bone's
/// attachment node name, the backpack node, the normal map suffix (`_n`),
/// `NULL` and the prefixes of the pip-boy node names.
const ROOT_NODE_NAME: u32 = 0x0101_e460;
const MISSING_BONE_FORMAT: u32 = 0x0101_f684;
const BACKPACK_NAME: u32 = 0x0101_f5cc;
const SLOT_NAME_FORMAT: u32 = 0x0101_f6a8;
const SKIN_ATTACHMENT_NAME: u32 = 0x0101_f724;
const NON_GEOMETRY_FORMAT: u32 = 0x0101_f6f4;
const SHOULD_BE_SKINNED_FORMAT: u32 = 0x0101_f6bc;
const NORMAL_MAP_SUFFIX: u32 = 0x0101_f6b8;
const UNNAMED_BONE_FORMAT: u32 = 0x0101_f738;
const NULL_TEXT: u32 = 0x0101_f7a8;
const PIPBOY_OFF_PREFIX: u32 = 0x0101_f7bc;
const PIPBOY_ON_PREFIX: u32 = 0x0101_f7b0;

// ---- Callees outside this unit --------------------------------------------------

/// `memset(destination, value, size)` (`00403d30`, cdecl).
const MEMSET: u32 = 0x0040_3d30;
/// `operator new(size)` (`00401000`).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `NiMemObject::operator new(size)` (`00aa13e0`).
const NI_OPERATOR_NEW: u32 = 0x00aa_13e0;
/// `__RTDynamicCast(object, 0, source type, target type, 0)`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// `__ehvec_ctor` and `__ehvec_dtor` (`00ec782f`, `00ec5fce`).
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;
/// `_strnicmp`-style `(a, b, count)` compare (`00ec7ec0`), and the string
/// compare `(a, b)` (`00404dc0`).
const COMPARE_PREFIX: u32 = 0x00ec_7ec0;
const COMPARE_TEXT: u32 = 0x0040_4dc0;
/// `strlen` (`0044a670`, cdecl).
const TEXT_LENGTH: u32 = 0x0044_a670;
/// The log function `(format, ...)` (`005b5e40`, cdecl) and `sprintf` into a
/// `BSString` (`00406f60`: `(string, format, ...)`).
const LOG: u32 = 0x005b_5e40;
const SPRINTF: u32 = 0x0040_6f60;
/// `BSString` (8 bytes) constructor and destructor.
const STRING_INIT: u32 = 0x0040_37b0;
const STRING_FREE: u32 = 0x0040_37d0;
/// `BSString::BSString(const char *)` (`0040c0e0`).
const STRING_FROM_TEXT: u32 = 0x0040_c0e0;
/// `NiFixedString` constructor from `const char *` (`00438170`, returns the
/// fixed string) and destructor (`004381b0`).
const FIXED_STRING_INIT: u32 = 0x0043_8170;
const FIXED_STRING_FREE: u32 = 0x0043_81b0;
/// `NiObjectNET::SetName(const NiFixedString &)` (`00a5b950`).
const SET_NAME: u32 = 0x00a5_b950;
/// `NiPointer` operations: init from a pointer, assign, release, and the
/// folded getter `00559450`.
const NI_POINTER_INIT: u32 = 0x0063_3c90;
const NI_POINTER_SET: u32 = 0x0066_b0d0;
const NI_POINTER_RELEASE: u32 = 0x0045_cec0;
/// `NiNode` child accessors: the count of the child array (`0043b480`) and
/// the child at an index (`0043b4a0`).
const CHILD_COUNT: u32 = 0x0043_b480;
const CHILD_AT: u32 = 0x0043_b4a0;
/// `00413f40(node)` gives the address of the node's name field (`this+8`)
/// and `0043b1b0` turns it into the name text.
const NAME_FIELD: u32 = 0x0041_3f40;
const NAME_TEXT: u32 = 0x0043_b1b0;
/// `0043fad0(node)`: the `NiPointer` at `+0xbc` of a geometry node (its
/// skin or property data); `0043b230(data)` and `005495f0(node)` read
/// further fields of such objects.
const NODE_DATA_POINTER: u32 = 0x0043_fad0;
const NODE_DATA_FIELD: u32 = 0x0043_b230;
const NODE_SKIN_DATA: u32 = 0x0054_95f0;
/// `NiObjectNET::GetExtraData(key)`, `AddExtraData(key, data)`,
/// `RemoveExtraData(key)`.
const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
const ADD_EXTRA_DATA: u32 = 0x00a5_bc40;
const REMOVE_EXTRA_DATA: u32 = 0x00a5_be90;
/// `NiObject::Clone(cloning process)`, `Clone_ov2` and
/// `CreateDeepCopy(out NiPointer)`.
const NI_OBJECT_CLONE: u32 = 0x00a5_d2c0;
const NI_OBJECT_CLONE_OV2: u32 = 0x00a5_d680;
const NI_OBJECT_DEEP_COPY: u32 = 0x00a5_d510;
/// `TES::CreateDeepCopySameTextures(model, cloning process)`.
const DEEP_COPY_SAME_TEXTURES: u32 = 0x0045_7ba0;
/// `HasMorpherController(model)`.
const HAS_MORPHER_CONTROLLER: u32 = 0x004b_5bf0;
/// `NiAVObject::UpdateProperties` (`00a5a040`), the `NiNode` constructor
/// `(this, 0)` (`00a5ecb0`) and `BSFadeNode::SetLODMultType` (`00b4dec0`).
const UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const NI_NODE_INIT: u32 = 0x00a5_ecb0;
const SET_LOD_MULT_TYPE: u32 = 0x00b4_dec0;
/// The form type getter (`TESForm::cFormType`, `00401170`) and the form id
/// getter (`0084e3a0`, `this+0xc`).
const FORM_TYPE: u32 = 0x0040_1170;
/// `TESBipedModelForm::GetFormAsBipedModel` (`00480db0`, cdecl),
/// `FillsBipedSlot(slot, flag, flag)` (`00480af0`) and the model path getter
/// `(this)` `00480ce0`.
const GET_FORM_AS_BIPED_MODEL: u32 = 0x0048_0db0;
const FILLS_BIPED_SLOT: u32 = 0x0048_0af0;
const BIPED_MODEL_PATH: u32 = 0x0048_0ce0;
/// `TESModelTextureSwap::SwapTextures(node)` and
/// `SwapPlatformLanguageTextures(node)`.
const SWAP_TEXTURES: u32 = 0x0048_afe0;
const SWAP_PLATFORM_TEXTURES: u32 = 0x004b_7660;
/// `0048cee0(model)`: whether a model has a path.
const MODEL_HAS_PATH: u32 = 0x0048_cee0;
/// The model loader methods: `LoadFile(path, 3, 1, 0, flag, 0)`,
/// `QueueTexture(path, a, b)`, the two `QueueModel(path, a, b, 3, 1, 0, 0)`
/// overloads and `0045a5e0(path)` (releases a queued model).
const LOAD_FILE: u32 = 0x0044_7080;
const QUEUE_TEXTURE: u32 = 0x0044_36c0;
const QUEUE_MODEL_FORM: u32 = 0x0044_3d30;
const QUEUE_MODEL: u32 = 0x0044_4040;
/// `BSShaderManager::GetModifiedTextureFilename(out, in, suffix, 1)`.
const MODIFIED_TEXTURE_FILENAME: u32 = 0x00b4_f5e0;
const SKIN_TEXTURE_PATH: u32 = 0x0061_4640;
/// `006151f0(form; arg, slot)`: the item a form gives for a slot.
const FORM_SLOT_ITEM: u32 = 0x0061_51f0;
/// The player: `GetBiped(first)` (`00950b00`), `Is1stPersonBiped(biped)`
/// (`00950b30`), `GetNode(first)` (`00950bb0`) and
/// `GetAnimation(first)` (`00950a60`).
const GET_BIPED: u32 = 0x0095_0b00;
const IS_FIRST_PERSON_BIPED: u32 = 0x0095_0b30;
const PLAYER_NODE: u32 = 0x0095_0bb0;
const PLAYER_ANIMATION: u32 = 0x0095_0a60;
const ACTOR_ANIMATION: u32 = 0x008b_70d0;
const IS_WEAPON_DRAWN: u32 = 0x008a_16d0;
const RELOAD_TARGETS: u32 = 0x008b_0b00;
/// `Animation::BlendOut(4, 0)` (`004994f0`) and `FindSkinnedNode(node)`
/// (`004910d0`).
const BLEND_OUT: u32 = 0x0049_94f0;
const FIND_SKINNED_NODE: u32 = 0x0049_10d0;
/// Tiny flag getters of other units: the data handler's flag (`004226e0`),
/// the save-load object's (`0047c850`), `0042ce10` of the flags object and
/// `0043faf0`/`00408d60` of the settings.
const DATA_HANDLER_FLAG: u32 = 0x0042_26e0;
const SAVE_LOAD_FLAG: u32 = 0x0047_c850;
const FLAGS_OBJECT_FLAG: u32 = 0x0042_ce10;
const SETTING_BYTE_VALUE: u32 = 0x0043_faf0;
const SETTING_BYTE_POINTER: u32 = 0x0040_8d60;
/// The weapon helper `00450f90(node, flag)`.
const SET_WEAPON_FLAG: u32 = 0x0045_0f90;
/// `ItemChange::GetModSlots` (`004bd820`) and `HasModEffectActive`
/// (`004bd8d0`).
const GET_MOD_SLOTS: u32 = 0x004b_d820;
const HAS_MOD_EFFECT_ACTIVE: u32 = 0x004b_d8d0;
/// `00504e60(form)` and `00709c20(value)` (cdecl).
const WEAPON_MODEL_VALUE: u32 = 0x0050_4e60;
const SHOW_WEAPON: u32 = 0x0070_9c20;
/// `00571760(actor; form)`.
const ACTOR_SET_WEAPON: u32 = 0x0057_1760;
/// The dismemberment: `005d43c0(actor)` gives the extra data list,
/// `GetDismembermentExtra` (`0042e8c0`), `Dismembered(limb)` (`004303e0`)
/// and `BGSBodyPart::HideLimb(limb, node)` (`005e4730`).
const ACTOR_EXTRA_LIST: u32 = 0x005d_43c0;
const GET_DISMEMBERMENT_EXTRA: u32 = 0x0042_e8c0;
const LIMB_DISMEMBERED: u32 = 0x0043_03e0;
const HIDE_LIMB: u32 = 0x005e_4730;
/// `0055d520(actor)`: the text naming the actor in a log line.
const ACTOR_LOG_NAME: u32 = 0x0055_d520;
/// `0043fcd0(actor)`: the actor's 3D root, `00440460(node, translation)`,
/// `0043fa80(node, rotation)`.
const ACTOR_ROOT: u32 = 0x0043_fcd0;
const SET_TRANSLATION: u32 = 0x0044_0460;
const SET_ROTATION: u32 = 0x0043_fa80;
/// `NiMatrix3::MakeYRotation(angle)` (`0043f850`), `NiMatrix3::operator*`
/// (`0043f8d0`: `this` is the left matrix, then the result and the right
/// matrix), `006a9540(node)`, the address of the node's rotation, and the
/// matrix constructor `006815c0`.
const MAKE_Y_ROTATION: u32 = 0x0043_f850;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const NODE_ROTATION: u32 = 0x006a_9540;
/// `TESNPC::GetFaceCoord(out)` (`00603ad0`) and the FaceGen model method
/// `0065a970(coords, node, 0)`.
const GET_FACE_COORD: u32 = 0x0060_3ad0;
const APPLY_FACE_COORDS: u32 = 0x0065_a970;
/// `BSFaceGenManager::ClearBodyTexturesFromPalette(form)`.
const CLEAR_BODY_PALETTE: u32 = 0x0065_70e0;
/// Constructor and destructor of one FaceGen coordinate (0x20 bytes).
const FACE_COORD_INIT: u32 = 0x0044_9610;
const FACE_COORD_FREE: u32 = 0x0044_9680;
/// `00653270(class, node)`.
const CAST_TO_CLASS: u32 = 0x0065_3270;
/// The shadow scene node table getter `00450b80(index)`, `RemoveObject`
/// (`00b5b1c0`), the node's parent (`009611e0`) and
/// `bhkWorld::RemoveObjects(node, 1, 0)` (`00c69ee0`).
const SHADOW_SCENE_NODE: u32 = 0x0045_0b80;
const NODE_PARENT: u32 = 0x0096_11e0;
/// `0049c680(list, &key, 0)` and `004700d0(list, &item)` (the weapon bone's
/// extra data list).
const FIND_IN_LIST: u32 = 0x0049_c680;
const ADD_TO_LIST: u32 = 0x0047_00d0;
/// `00528cb0(this, 0)` and `0044cbf0(this)` (a four-byte object built and
/// destroyed by `004abd30`), `0092c820(arg; object)`, `00437730(data; arg)`.
const QUEUE_OBJECT_INIT: u32 = 0x0052_8cb0;
const QUEUE_OBJECT_FREE: u32 = 0x0044_cbf0;
const QUEUE_OBJECT_USE: u32 = 0x0092_c820;
const SET_PARENT_OBJECT: u32 = 0x0043_7730;
/// The body part lights of a geometry's data: `005585e0(data)`,
/// `008041a0(owner)` (count) and `00825c00(data)` (array of items).
const BODY_PART_OWNER: u32 = 0x0055_85e0;
const BODY_PART_COUNT: u32 = 0x0080_41a0;
const BODY_PART_ARRAY: u32 = 0x0082_5c00;
/// Functions of this unit that session 1 called by address because they were
/// not translated yet. Session 2 translated them (`004add50` to `004afc50`),
/// but these call sites keep the address: session 1's tests stand in for the
/// functions. Session 2's own calls between functions of this file are direct.
const FN_004ADDA0: u32 = 0x004a_dda0;
const FN_004ADDC0: u32 = 0x004a_ddc0;
const FN_004ADDE0: u32 = 0x004a_dde0;
const FN_004ADE00: u32 = 0x004a_de00;
const FN_004ADE20: u32 = 0x004a_de20;
const FN_004ADD50: u32 = 0x004a_dd50;
const FN_004ADD70: u32 = 0x004a_dd70;
const FN_004AE250: u32 = 0x004a_e250;
const FN_004AE790: u32 = 0x004a_e790;
const FN_004AE8A0: u32 = 0x004a_e8a0;
const FN_004AEDE0: u32 = 0x004a_ede0;
const FN_004AEE60: u32 = 0x004a_ee60;
const FN_004AEED0: u32 = 0x004a_eed0;
const FN_004AF240: u32 = 0x004a_f240;
const FN_004AF490: u32 = 0x004a_f490;
const FN_004AF950: u32 = 0x004a_f950;
const FN_004AFA20: u32 = 0x004a_fa20;
const FN_004AFA50: u32 = 0x004a_fa50;
const FN_004AFAD0: u32 = 0x004a_fad0;
const FN_004AFC50: u32 = 0x004a_fc50;
const FN_004AFF00: u32 = 0x004a_ff00;
const FN_004B0220: u32 = 0x004b_0220;
/// Session 3: the callees of the array and map members below.
/// `NiPointer::operator!=` on two handles (`00631820(this, other)`: whether
/// the pointers differ), `NiPointer::operator=(NiPointer &)`
/// (`006e5cc0(this, other)`), the `NiPointer` constructor `__ehvec_ctor`
/// runs on each element (`006694e0`), `NiMemObject` allocation (`00aa1070`,
/// cdecl, size), `NiTMapBase::RemoveAll` (`00438af0`) and the two base map
/// destructors (`004b0000` for the clone map, `004b0100` for the process map).
const NI_POINTER_DIFFERS: u32 = 0x0063_1820;
const NI_POINTER_COPY: u32 = 0x006e_5cc0;
const NI_POINTER_ELEMENT_INIT: u32 = 0x0066_94e0;
/// Class arguments of `00653270`: the string extra data class (the log text
/// says `NiStringExtraData`) and the texture class `AdjustSkinComplexion`
/// asks the property's texture about.
const STRING_EXTRA_CLASS: u32 = 0x011f_4a38;
const TEXTURE_CLASS: u32 = 0x011f_444c;
/// An object at `011f6394` whose word at `+0x14` (read with `00825c00`)
/// `AttachToParent` turns into the float of a record.
const COUNT_OBJECT: u32 = 0x011f_6394;
/// `Scb`: the name of the node `AttachToParent` looks for under a part (the
/// scabbard the `RemoveScabard` call is named after), and `UPB`: the key of
/// the extra data on the backpack node.
const SCABBARD_NODE_NAME: u32 = 0x0101_fa04;
const BACKPACK_KEY_NAME: u32 = 0x0101_fa00;
/// The five skin part names (`char*` each, `01188c38`) `GetSkinBipedObject`
/// compares the property's name with, and the sex names (`01199e8c`).
const SKIN_PART_NAMES: u32 = 0x0118_8c38;
const SEX_NAMES: u32 = 0x0119_9e8c;
/// The form type for which a missing parent node makes `AttachToParent` call
/// `RemoveScabard` instead of logging (what type `0x2b` is has not been
/// confirmed from the exe).
const FORM_TYPE_REMOVES_SCABBARD: u32 = 0x2b;
/// The layer `AttachToParent` expects of a weapon's collision.
const WEAPON_LAYER: u32 = 5;
/// Log formats of session 2.
const BONE_IN_PART_FORMAT: u32 = 0x0101_f8d8;
const BONE_REQUESTED_FORMAT: u32 = 0x0101_f890;
const BONE_ONLY_FORMAT: u32 = 0x0101_f840;
const EXPORTED_WRONG_FORMAT: u32 = 0x0101_f7c8;
const PARENT_EXTRA_MISSING_FORMAT: u32 = 0x0101_fa08;
const EXTRA_NOT_STRING_FORMAT: u32 = 0x0101_fa40;
const PARENT_NOT_FOUND_FORMAT: u32 = 0x0101_fa80;
const NO_HAVOK_FORMAT: u32 = 0x0101_f944;
const WEAPON_LAYER_FORMAT: u32 = 0x0101_f980;
const NO_SHAPE_FORMAT: u32 = 0x0101_f9c4;
const ADD_ON_SKINNED_FORMAT: u32 = 0x0101_fac0;
const BAD_SKIN_NAME_FORMAT: u32 = 0x0101_fb04;
const MISSING_RACE_TEXTURE_FORMAT: u32 = 0x0101_fb38;
/// `0043b300(class, node)`: whether the node is of the class (a `bool`).
const IS_KIND_OF: u32 = 0x0043_b300;
/// `00453470(node)`: a test on the object at `+0x9c` of a node (which test
/// has not been confirmed).
const NODE_CHECK_9C: u32 = 0x0045_3470;
/// `0048d150(extra)`: the address of the text field (`+0xc`) of a string
/// extra data.
const STRING_EXTRA_TEXT: u32 = 0x0048_d150;
/// `0056f930(root)`: the reference whose 3D is under `root` (the Xbox name is
/// `TESObjectREFR::FindReferenceFor3D`), `004b5b20(node)`: `RemoveScabard`.
const FIND_REFERENCE_FOR_3D: u32 = 0x0056_f930;
const REMOVE_SCABBARD: u32 = 0x004b_5b20;
/// `009cdae0(node)`: the float at `+0x64` of a node (its scale), and
/// `00440490(node, scale)`: sets it.
const NODE_SCALE: u32 = 0x009c_dae0;
const SET_NODE_SCALE: u32 = 0x0044_0490;
/// `0043d410(record, float, byte, byte)`: builds the 9-byte record
/// `AttachToParent` passes to virtual slot 0xa4 of the part.
const BUILD_RECORD: u32 = 0x0043_d410;
/// `ShadowSceneNode::AddObject(object)` (`00b5eeb0`).
const SHADOW_ADD_OBJECT: u32 = 0x00b5_eeb0;
/// `00c6c0e0(parent, 1)` (called after attaching the scabbard node).
const NOTIFY_ATTACHED: u32 = 0x00c6_c0e0;
/// `bhkWorld::KillHavok(node, 1, 1)` (`00c6a2e0`) and
/// `bhkWorld::SetMotion(node, 4, 1, 1, 1)` (`00c6a350`).
const KILL_HAVOK: u32 = 0x00c6_a2e0;
const SET_MOTION: u32 = 0x00c6_a350;
/// The weapon's collision: `bhkCollisionObject::GetbhkCollisionObject(node)`
/// (`0043b610`), `006fa820(collision)` (the word at `+0x10`),
/// `004ae6a0(body)` (the shape), `0043b4f0(body, out)` (writes the layer
/// object and returns it) and `0043b4d0(layer)` (the layer: its low seven
/// bits).
const GET_COLLISION_OBJECT: u32 = 0x0043_b610;
const COLLISION_BODY: u32 = 0x006f_a820;
const BODY_SHAPE: u32 = 0x004a_e6a0;
const COPY_LAYER: u32 = 0x0043_b4f0;
const LAYER_OF: u32 = 0x0043_b4d0;
/// `NiObjectNET::RemoveAllExtraData` (`00a5bfa0`, named by its body) and
/// `TESObjectREFR::AddMasterParticleAddonNodes(node)` (`00578060`).
const REMOVE_ALL_EXTRA_DATA: u32 = 0x00a5_bfa0;
const ADD_MASTER_PARTICLE_ADDON_NODES: u32 = 0x0057_8060;
const PROPERTY_FLAG: u32 = 0x004a_2020;
const SET_SHADER_FLAG: u32 = 0x0044_1130;
/// The race body textures: `TESRace::GetBodyTexture(race; out, out, npc, slot,
/// first person)` (`006149b0`), the race name text `00408da0(race + 0x18)`,
/// `TESActorBase::GetSex` (`005f0cc0`), `00464f30(x, _)` (returns `x`) and
/// `BSShaderManager::GetTexture(path, flag, out, 1, 0)` (`00b55840`).
const GET_BODY_TEXTURE: u32 = 0x0061_49b0;
const RACE_NAME_TEXT: u32 = 0x0040_8da0;
const ACTOR_BASE_SEX: u32 = 0x005f_0cc0;
const IDENTITY_TEXT: u32 = 0x0046_4f30;
const GET_TEXTURE: u32 = 0x00b5_5840;
/// `006a9540(object)`: the address of the field at `+0x34` (the path of a
/// texture; the same body is the node's rotation, [`NODE_ROTATION`]).
const TEXTURE_PATH_FIELD: u32 = 0x006a_9540;

// ---- Small helpers --------------------------------------------------------------

/// `memset`.
fn memset(e: &mut Engine, destination: u32, value: u32, size: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(destination),
            crate::word_as(value),
            crate::word_as(size)
        )
    );
}

/// `NiPointer::NiPointer(T*)` on the four-byte `handle`.
fn ni_pointer_new(e: &mut Engine, handle: Ptr, value: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(handle), crate::word_as(value))
    );
}

/// `NiPointer::~NiPointer` on `handle`.
fn ni_pointer_release(e: &mut Engine, handle: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(handle))
    );
}

/// `NiPointer::operator T*` (`00559450`): the pointer held in `handle`.
pub(crate) fn ni_pointer_get(e: &mut Engine, handle: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, handle))
        .into_ret()
        .ptr()
}

/// `NiPointer::operator=(T*)` on `handle`.
fn ni_pointer_assign(e: &mut Engine, handle: Ptr, value: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(handle), crate::word_as(value))
    );
}

/// The number of children of `node` (`0043b480`).
fn child_count(e: &mut Engine, node: Ptr) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b480,
        crate::dispatch::scene::child_count(e, crate::word_as(node))
    )
    .into_ret()
    .u32()
}

/// The child of `node` at `index` (`0043b4a0`).
fn child_at(e: &mut Engine, node: Ptr, index: u32) -> Ptr {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4a0,
        crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(index))
    )
    .into_ret()
    .ptr()
}

/// The name text of `node` (`0043b1b0(00413f40(node))`).
fn node_name(e: &mut Engine, node: Ptr) -> Ptr {
    let field = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(field))
    )
    .into_ret()
    .ptr()
}

/// `__RTDynamicCast(object, 0, source, target, 0)`.
fn dynamic_cast(e: &mut Engine, object: Ptr, source: u32, target: u32) -> Ptr {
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
    .ptr()
}

/// The base form of `requester` cast to `TESNPC` (null when it is not one).
fn requester_npc(e: &mut Engine, requester: Ptr) -> Ptr {
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, requester))
        .into_ret()
        .ptr::<()>();
    dynamic_cast(e, form, TYPE_TES_BOUND_OBJECT, TYPE_TES_NPC)
}

/// `PlayerCharacter::GetBiped(first)`.
fn player_biped(e: &mut Engine, first: u8) -> u32 {
    let player = e.global::<u32>(PLAYER);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_0b00,
        crate::ai::methods::player_character_get_biped(
            e,
            crate::word_as(player),
            crate::word_as(first)
        )
    )
    .into_ret()
    .u32()
}

/// A block for a local the game keeps on its stack; `stack_free` releases it.
fn stack_alloc(e: &mut Engine, size: u32) -> Ptr {
    Ptr::new(e.mem.alloc(size))
}

fn stack_free(e: &mut Engine, block: Ptr) {
    e.mem.free(block.addr());
}

/// Whether the string setting object at `setting` holds a non-empty text.
fn setting_text_set(e: &mut Engine, setting: u32) -> bool {
    let text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.u8(text) != 0
}

/// `004ae8a0(this; slot)`: whether the slot holds FaceGen data (a function
/// of this unit, translated as [`fn_004ae8a0`], called by address as session 1 wrote it).
fn is_face_gen_slot(e: &mut Engine, this: Ptr<BipedAnim>, slot: u32) -> bool {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_e8a0,
        crate::cell_refs::components::bipedanim_test_p_part(
            e,
            crate::word_as(this),
            crate::word_as(slot)
        )
    )
    .into_ret()
    .bool()
}

/// Adds `item` to the array `array` (`NiTArray<NiPointer<NiAVObject>>::
/// Add`, `004afc50`) through a temporary `NiPointer`.
fn array_add(e: &mut Engine, array: Ptr, item: Ptr) {
    let handle = stack_alloc(e, 4);
    ni_pointer_new(e, handle, item);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_fc50,
        crate::cell_refs::methods::bipedanim_invoke_step(
            e,
            crate::word_as(array),
            crate::word_as(handle)
        )
    );
    ni_pointer_release(e, handle);
    stack_free(e, handle);
}

/// Names `node` `"<slot name> <form name> (<form id>)"` (the text built with
/// `sprintf` into a `BSString`, turned into an `NiFixedString`), as the
/// weapon and the other parts are named.
fn name_part_node(e: &mut Engine, node: Ptr, form: Ptr, slot: u32) {
    let text = stack_alloc(e, 8);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
    );
    name_part_node_with(e, node, form, slot, text);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(text))
    );
    stack_free(e, text);
}

/// [`name_part_node`] with the caller's `BSString` `text`.
fn name_part_node_with(e: &mut Engine, node: Ptr, form: Ptr, slot: u32, text: Ptr) {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    // Virtual slot 0x130 of the form: its name.
    let name = e.vcall(form.addr(), 0x130, &[]).u32();
    let slot_name = e.global::<u32>(SLOT_NAMES + 4 * slot);
    e.call(SPRINTF, &args![text, SLOT_NAME_FORMAT, slot_name, name, id]);
    let chars = ni_pointer_get(e, text);
    let fixed = stack_alloc(e, 4);
    let fixed_name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8170,
        crate::cell_refs::methods::fixed_string_construct(
            e,
            crate::word_as(fixed),
            crate::word_as(chars)
        )
    )
    .addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_b950,
        crate::nimain::object_net::set_name(e, crate::word_as(node), crate::word_as(fixed_name))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_81b0,
        crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(fixed))
    );
    stack_free(e, fixed);
}

/// Tells the actor's middle-high process (`008d8520`) whether the weapon is
/// drawn, with the biped, the animation and the actor (virtual slot 0x1cc;
/// the player's animation `00950a60(1)` when `this` is the player's first
/// person biped, `008b70d0` otherwise).
fn fire_weapon_state(e: &mut Engine, this: Ptr<BipedAnim>, requester: Ptr) {
    let player = e.global::<u32>(PLAYER);
    let on_player_biped = requester.addr() == player && player_biped(e, 1) == this.addr();
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, requester));
    let animation = if on_player_biped {
        typed_call!(
            crate::game_update::FAMILY,
            0x0095_0a60,
            crate::game_update::player_steps::animation(
                e,
                crate::word_as(player),
                crate::word_as(1u8)
            )
        )
        .into_ret()
        .u32()
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x008b_70d0,
            crate::ai::actor_frame::actor_animation(e, crate::word_as(requester))
        )
        .into_ret()
        .u32()
    };
    let drawn = u32::from(
        typed_call!(
            crate::ai::FAMILY,
            0x008a_16d0,
            crate::ai::actor_p3::actor_is_weapon_drawn(e, crate::word_as(requester))
        )
        .into_ret()
        .u8(),
    );
    e.vcall(process, 0x1cc, &args![drawn, this, animation, requester]);
}

/// The part shared by `RemoveBipedWeapon` and `004ab750`: when the actor has
/// a process and neither the data handler nor the save-load object says
/// otherwise, and `this` is not the player's first person biped, the
/// actor's targets are reloaded with `flag`.
fn reload_targets_unless_blocked(
    e: &mut Engine,
    this: Ptr<BipedAnim>,
    requester: Ptr,
    process: u32,
    flag: u8,
) {
    if process == 0 {
        return;
    }
    let handler = e.global::<u32>(DATA_HANDLER);
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(handler))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    let save_load = e.global::<u32>(SAVE_LOAD);
    if typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(save_load))
    )
    .into_ret()
    .bool()
    {
        return;
    }
    if this.addr() != player_biped(e, 1) {
        typed_call!(
            crate::ai::FAMILY,
            0x008b_0b00,
            crate::ai::actor_reactions::reload_targets(
                e,
                crate::word_as(requester),
                crate::word_as(flag)
            )
        );
    }
}

// Typed from 004aad00
/// `BipedAnim::InitRoot` (Xbox PDB): stores the node named `Bip01` under
/// `root`, then looks up the five bones by name; a bone found (and a node)
/// gets flag bit 0 and its node stored, one that is missing is logged.
pub fn biped_anim_init_root(e: &mut Engine, this: Ptr<BipedAnim>, root: Ptr) {
    let root_node = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(root),
            crate::word_as(Ptr::<()>::new(ROOT_NODE_NAME))
        )
    )
    .into_ret()
    .ptr::<()>();
    e.set(this, BipedAnim::root, root_node);
    for index in 0..BONE_COUNT {
        let name = e.global::<u32>(BONE_NAMES + 4 * index);
        let found = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(root),
                crate::word_as(Ptr::<()>::new(name))
            )
        )
        .into_ret()
        .ptr::<()>();
        let handle = stack_alloc(e, 4);
        ni_pointer_new(e, handle, found);
        let mut is_node = false;
        if !ni_pointer_get(e, handle).is_null() {
            let object = ni_pointer_get(e, handle);
            // Virtual slot 0xc of the object: non-zero for a node.
            if e.vcall(object.addr(), 0x0c, &[]).u32() != 0 {
                is_node = true;
            }
        }
        if is_node {
            let flags = e.get(bone(this, index), BipedBone::cFlags);
            e.set(bone(this, index), BipedBone::cFlags, flags | 1);
            let object = ni_pointer_get(e, handle);
            e.set(bone(this, index), BipedBone::pParent, object);
        } else {
            let owner = node_name(e, root);
            e.call(LOG, &args![MISSING_BONE_FORMAT, name, owner]);
        }
        ni_pointer_release(e, handle);
        stack_free(e, handle);
    }
}

// Typed from 004ab130
/// `BipedAnim::RecursivelyRemoveAllDecalPlacementVectorDataFromWeaponBone`
/// (Xbox PDB): looks up the extra data the weapon bone (bone 1) keeps under
/// the key at `011c61e4`; for a geometry node (virtual slot 0x1c) that has
/// data (`0043fad0`) and is found in that extra data's list (at `+0x34`),
/// removes the extra data from the bone; otherwise recurses through the
/// node's children (virtual slot 0xc gives the node).
pub fn biped_anim_recursively_remove_all_decal_placement_vector_data_from_weapon_bone(
    e: &mut Engine,
    this: Ptr<BipedAnim>,
    node: Ptr,
) {
    if node.is_null() {
        return;
    }
    let weapon_bone = e
        .inline_helper()
        .call(0x004a_b230, &args![this, 1u32])
        .ptr::<()>();
    let key: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_b220,
        crate::cell_refs::fields::bipedanim_read_extra_data_key(e)
    ))
    .ptr::<()>();
    let extra = typed_call!(
        crate::scene::FAMILY,
        0x00a5_bdd0,
        crate::scene::extra::get_extra_data(e, crate::word_as(weapon_bone), crate::word_as(key))
    )
    .into_ret()
    .ptr::<()>();
    if extra.is_null() {
        return;
    }
    if e.vcall(node.addr(), 0x1c, &[]).u32() != 0 {
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fad0,
            crate::cell_refs::operations::ni_pointer_address_of_offset(e, crate::word_as(node))
        )
        .addr()
            != 0
        {
            let key_slot = stack_alloc(e, 4);
            e.mem.set_u32(key_slot.addr(), node.addr());
            let found = typed_call!(
                crate::dispatch::FAMILY,
                0x0049_c680,
                crate::dispatch::refs::list_find(
                    e,
                    crate::word_as(extra.byte_add(0x34)),
                    crate::word_as(key_slot),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            stack_free(e, key_slot);
            if found != 0 {
                let key: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_b220,
                    crate::cell_refs::fields::bipedanim_read_extra_data_key(e)
                ))
                .ptr::<()>();
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a5_be90,
                    crate::nimain::object_net::remove_extra_data(
                        e,
                        crate::word_as(weapon_bone),
                        crate::word_as(key)
                    )
                );
            }
        }
    } else {
        let children = e.vcall(node.addr(), 0x0c, &[]).ptr::<()>();
        if !children.is_null() {
            let mut index = 0;
            while index < child_count(e, children) {
                let child = child_at(e, children, index);
                typed_call!(crate::cell_refs::FAMILY, 0x004a_b130, crate::cell_refs::biped_anim::biped_anim_recursively_remove_all_decal_placement_vector_data_from_weapon_bone(e, crate::word_as(this), crate::word_as(child)));
                index += 1;
            }
        }
    }
}

// Typed from 004ab250
/// Resets the slots and puts `form` into the three skin slots. When no
/// buffered slot is in use the slots are first copied to the buffered ones
/// (slot by slot for an actor whose virtual slot 0x1d0 is non-zero, the
/// slots are then cleared one by one; otherwise both arrays are cleared at
/// once). For each of the three skin slots that has no bone or whose bone
/// was found, the item `006151f0` gives for `form` is assigned by
/// `004abad0`.
pub fn fn_004ab250(e: &mut Engine, this: Ptr<BipedAnim>, form: Ptr, argument: u32) {
    if form.is_null() {
        return;
    }
    let mut buffer_empty = true;
    for slot in 0..SLOT_COUNT {
        if !e.get(buffered(this, slot), BipedObject::pParent).is_null() {
            buffer_empty = false;
        }
    }
    let requester = e.get(this, BipedAnim::m_pRequester);
    if !requester.is_null() && e.vcall(requester.addr(), 0x1d0, &[]).u32() != 0 {
        for slot in 0..SLOT_COUNT {
            if buffer_empty {
                let from = object(this, slot);
                let to = buffered(this, slot);
                for word in 0..4 {
                    let value = e.mem.u32(from.addr() + 4 * word);
                    e.mem.set_u32(to.addr() + 4 * word, value);
                }
            }
            memset(e, object(this, slot).addr(), 0, 0x10);
        }
    } else {
        if buffer_empty {
            memset(e, buffered(this, 0).addr(), 0, 0x140);
        }
        memset(e, object(this, 0).addr(), 0, 0x140);
    }
    for index in 0..3 {
        let slot = e.global::<u32>(SKIN_SLOTS + 4 * index);
        let bone_index = e.global::<u32>(SLOT_BONES + 4 * slot);
        if bone_index == 0xffff_ffff || e.get(bone(this, bone_index), BipedBone::cFlags) & 1 != 0 {
            let slot = e.global::<u32>(SKIN_SLOTS + 4 * index);
            let item = e
                .call(FORM_SLOT_ITEM, &args![form, argument, slot])
                .ptr::<()>();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_bad0,
                crate::cell_refs::biped_anim::fn_004abad0(
                    e,
                    crate::word_as(this),
                    crate::word_as(form),
                    crate::word_as(item),
                    crate::word_as(slot)
                )
            );
        }
    }
}

// Typed from 004ab500
/// The word of the weapon form `form` that the low three bits of `flags`
/// select among the eight words from `+0x250` to `+0x26c` (bit 0 and bit 1
/// and bit 2 each pick a variant).
pub fn fn_004ab500(e: &mut Engine, form: Ptr, flags: u8) -> u32 {
    let offset = match (flags & 1 != 0, flags & 2 != 0, flags & 4 != 0) {
        (false, false, false) => 0x250,
        (false, false, true) => 0x25c,
        (false, true, false) => 0x258,
        (false, true, true) => 0x264,
        (true, false, false) => 0x254,
        (true, false, true) => 0x268,
        (true, true, false) => 0x260,
        (true, true, true) => 0x26c,
    };
    e.mem.u32(form.addr() + offset)
}

// Typed from 004ab750
/// Loads the weapon `form` into slot 5: for a weapon form not already
/// loaded, chooses the form and model (`004ab400`), loads and attaches it
/// (`004aeed0`; for the player's own actor with the node `00950bb0` gives),
/// names the loaded node `"<slot name> <form name> (<form id>)"`, applies
/// the weapon flag and, for an actor, reloads its targets, blends out the
/// animation and tells the middle-high process the weapon state (virtual
/// slot 0x1cc).
pub fn fn_004ab750(e: &mut Engine, this: Ptr<BipedAnim>, form: Ptr, flags: u8) {
    if form.is_null() {
        return;
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32()
        != FORM_TYPE_WEAPON
    {
        return;
    }
    let weapon = object(this, WEAPON_SLOT);
    if form == e.get(weapon, BipedObject::pParent)
        && !e.get(weapon, BipedObject::pPartClone).is_null()
    {
        return;
    }
    // By address: JIP LN's G93 wraps `004ab400` (step 3.9, overridable.tsv).
    e.call(0x004a_b400, &args![this, form, u32::from(flags)]);
    let requester = e.get(this, BipedAnim::m_pRequester);
    let player = e.global::<u32>(PLAYER);
    let weapon_form = e.get(weapon, BipedObject::pParent);
    let weapon_model = e.get(weapon, BipedObject::pPart);
    let node = if requester.addr() == player {
        let first_person = typed_call!(
            crate::ai::FAMILY,
            0x0095_0b30,
            crate::ai::methods::player_character_is_1st_person_biped(
                e,
                crate::word_as(player),
                crate::word_as(this)
            )
        )
        .into_ret()
        .u8();
        typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(
                e,
                crate::word_as(player),
                crate::word_as(first_person)
            )
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    let loaded = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_eed0,
        crate::cell_refs::biped_anim::biped_anim_load_and_attach_add_on(
            e,
            crate::word_as(weapon_form),
            crate::word_as(weapon_model),
            crate::word_as(WEAPON_SLOT),
            crate::word_as(requester),
            crate::word_as(node)
        )
    )
    .into_ret()
    .ptr::<()>();
    e.set(weapon, BipedObject::pPartClone, loaded);
    if loaded.is_null() {
        return;
    }
    let weapon_form = e.get(weapon, BipedObject::pParent);
    name_part_node(e, loaded, weapon_form, WEAPON_SLOT);
    let weapon_clone = e.get(object(this, 7), BipedObject::pPartClone);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_b730,
        crate::cell_refs::fields::bipedanim_test_bit_4_at_100(e, crate::word_as(form))
    )
    .into_ret()
    .bool()
        && !weapon_clone.is_null()
    {
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(
                e,
                crate::word_as(weapon_clone),
                crate::word_as(1u32)
            )
        );
    }
    if e.vcall(requester.addr(), 0x100, &[]).bool() {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, requester));
        reload_targets_unless_blocked(e, this, requester, process, 1);
        let flags_object = e.global::<u32>(FLAGS_OBJECT);
        if process != 0
            && !typed_call!(
                crate::extra_data::FAMILY,
                0x0042_ce10,
                crate::extra_data::classes::flag_2_of_244(e, crate::word_as(flags_object))
            )
            .into_ret()
            .bool()
        {
            let on_player_biped = requester.addr() == player && player_biped(e, 1) == this.addr();
            let animation = if on_player_biped {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0095_0a60,
                    crate::game_update::player_steps::animation(
                        e,
                        crate::word_as(player),
                        crate::word_as(1u8)
                    )
                )
                .into_ret()
                .u32()
            } else {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008b_70d0,
                    crate::ai::actor_frame::actor_animation(e, crate::word_as(requester))
                )
                .into_ret()
                .u32()
            };
            if animation != 0 {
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
            fire_weapon_state(e, this, requester);
        }
    }
}

// Typed from 004abad0
/// Assigns `form` (with its item `item`) to biped slots. A form that is a
/// biped model (`GetFormAsBipedModel`) is put into the first slot it fills
/// (`FillsBipedSlot(slot, 1, 0)`), after the slots it fills that hold a
/// different form are emptied (by slot for a race, by form otherwise); a
/// race (`TESRace`) goes into slot `slot` alone. For the player's first
/// person biped the item may be replaced by the one `004afa20` gives for the
/// slot (when `004af950` says so).
pub fn fn_004abad0(e: &mut Engine, this: Ptr<BipedAnim>, form: Ptr, item: Ptr, slot: u32) {
    let mut item = item;
    let biped_model = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_0db0,
        crate::forms::biped::model_of(e, crate::word_as(form))
    ))
    .ptr::<()>();
    let race = dynamic_cast(e, form, TYPE_TES_FORM, TYPE_TES_RACE);
    let buffer = stack_alloc(e, 0x104);
    let mut replace_item = false;
    if !item.is_null() {
        let player = e.global::<u32>(PLAYER);
        if typed_call!(
            crate::ai::FAMILY,
            0x0095_0b30,
            crate::ai::methods::player_character_is_1st_person_biped(
                e,
                crate::word_as(player),
                crate::word_as(this)
            )
        )
        .into_ret()
        .bool()
        {
            replace_item = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_f950,
                crate::cell_refs::reference_streams::bipedanim_test_string_copy(
                    e,
                    crate::word_as(this),
                    crate::word_as(item),
                    crate::word_as(buffer)
                )
            )
            .into_ret()
            .bool();
        }
    }
    if !biped_model.is_null() {
        for index in 0..SLOT_COUNT {
            let fills = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_0af0,
                crate::forms::biped::fills_slot(
                    e,
                    crate::word_as(biped_model),
                    crate::word_as(index),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            if fills && e.get(object(this, index), BipedObject::pParent) != form {
                let current = e.get(object(this, index), BipedObject::pParent);
                if !current.is_null()
                    && !dynamic_cast(e, current, TYPE_TES_FORM, TYPE_TES_RACE).is_null()
                {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_aff0,
                        crate::cell_refs::operations::bipedanim_invoke_objects_offset(
                            e,
                            crate::word_as(this),
                            crate::word_as(index),
                            crate::word_as(1u8),
                            crate::word_as(Ptr::<()>::NULL)
                        )
                    );
                } else {
                    e.inline_helper()
                        .call(0x004a_af90, &engine_core::args![this, current]);
                }
            }
        }
        for index in 0..SLOT_COUNT {
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_0af0,
                crate::forms::biped::fills_slot(
                    e,
                    crate::word_as(biped_model),
                    crate::word_as(index),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            ) {
                if replace_item {
                    item = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_fa20,
                        crate::cell_refs::methods::bipedanim_query_set_path_entry(
                            e,
                            crate::word_as(this),
                            crate::word_as(index),
                            crate::word_as(buffer)
                        )
                    )
                    .into_ret()
                    .ptr::<()>();
                }
                e.set(object(this, index), BipedObject::pParent, form);
                e.set(object(this, index), BipedObject::pPart, item);
                break;
            }
        }
    } else if !race.is_null() {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_aff0,
            crate::cell_refs::operations::bipedanim_invoke_objects_offset(
                e,
                crate::word_as(this),
                crate::word_as(slot),
                crate::word_as(1u8),
                crate::word_as(Ptr::<()>::NULL)
            )
        );
        if replace_item {
            item = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_fa20,
                crate::cell_refs::methods::bipedanim_query_set_path_entry(
                    e,
                    crate::word_as(this),
                    crate::word_as(slot),
                    crate::word_as(buffer)
                )
            )
            .into_ret()
            .ptr::<()>();
        }
        e.set(object(this, slot), BipedObject::pParent, form);
        e.set(object(this, slot), BipedObject::pPart, item);
    }
    stack_free(e, buffer);
}

// Typed from 004abd30
/// Queues the models and textures of the parts with the model loader. For
/// each slot with a part, adds its part flags (`004abf80`) to a mask; when
/// the slot is a FaceGen slot (`004ae8a0`) and the settings ask for it the
/// FaceGen files are queued (`004aee60`), otherwise the part's model (and
/// the player's alternative `004afa50` gives) and the biped model's own path
/// are queued. Finally the object `0092c820` is told and the skin textures
/// of the mask are queued (`004abfe0`). `first` and `third` are the two
/// arguments passed on to every queueing call, `second` the object told at
/// the end.
pub fn fn_004abd30(e: &mut Engine, this: Ptr<BipedAnim>, first: u32, second: Ptr, third: u32) {
    let object_state = stack_alloc(e, 4);
    typed_call!(
        crate::forms::FAMILY,
        0x0052_8cb0,
        crate::forms::fallout_shared::store_counted(
            e,
            crate::word_as(object_state),
            crate::word_as(0u32)
        )
    );
    let mut flags = 0u32;
    let requester = e.get(this, BipedAnim::m_pRequester);
    let npc = requester_npc(e, requester);
    if !npc.is_null() {
        for slot in 0..SLOT_COUNT {
            let part = e.get(object(this, slot), BipedObject::pPart);
            if part.is_null() || part.addr() == 0xffff_ffff {
                continue;
            }
            flags |= typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_bf80,
                crate::cell_refs::methods::bipedanim_get_offset(e, crate::word_as(part))
            )
            .into_ret()
            .u32();
            if is_face_gen_slot(e, this, slot)
                && setting_text_set(e, SETTING_FACE)
                && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_faf0,
                    crate::cell_refs::methods::modelloader_query_setting_byte_pointer(e)
                ))
                .bool()
                && engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_bfa0,
                    crate::cell_refs::components::bipedanim_test_setting_pair_first(e)
                )
            {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_ee60,
                    crate::cell_refs::components::ni_pointer_invoke_queued_file_assign(
                        e,
                        crate::word_as(this),
                        crate::word_as(first),
                        crate::word_as(third),
                        crate::word_as(object_state),
                        crate::word_as(slot)
                    )
                );
                continue;
            }
            let loader = e.global::<u32>(MODEL_LOADER);
            if requester.addr() == e.global::<u32>(PLAYER) {
                let alternative = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_fa50,
                    crate::cell_refs::reference_streams::bipedanim_query_path_table(
                        e,
                        crate::word_as(this),
                        crate::word_as(slot),
                        crate::word_as(part)
                    )
                )
                .into_ret()
                .u32();
                if alternative != part.addr() {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_3d30,
                        crate::cell_refs::reference_queries::model_loader_queue_model(
                            e,
                            crate::word_as(loader),
                            crate::word_as(alternative),
                            crate::word_as(first),
                            crate::word_as(third),
                            crate::word_as(3u32),
                            crate::word_as(1u32),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    );
                }
            }
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_3d30,
                crate::cell_refs::reference_queries::model_loader_queue_model(
                    e,
                    crate::word_as(loader),
                    crate::word_as(part),
                    crate::word_as(first),
                    crate::word_as(third),
                    crate::word_as(3u32),
                    crate::word_as(1u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            let form = e.get(object(this, slot), BipedObject::pParent);
            let biped_model = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_0db0,
                crate::forms::biped::model_of(e, crate::word_as(form))
            )
            .addr();
            if biped_model != 0 {
                let path = typed_call!(
                    crate::forms::FAMILY,
                    0x0048_0ce0,
                    crate::forms::inventory_updates::tes_biped_model_form_constraint_template_name(
                        e,
                        crate::word_as(biped_model)
                    )
                )
                .into_ret()
                .u32();
                if e.mem.i8(path) != 0 {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_4040,
                        crate::cell_refs::reference_queries::model_loader_queue_model_by_name(
                            e,
                            crate::word_as(loader),
                            crate::word_as(path),
                            crate::word_as(first),
                            crate::word_as(third),
                            crate::word_as(3u32),
                            crate::word_as(1u32),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    );
                }
            }
        }
    }
    typed_call!(
        crate::lockfree::FAMILY,
        0x0092_c820,
        crate::lockfree::holder::assign(e, crate::word_as(second), crate::word_as(object_state))
    );
    e.inline_helper()
        .call(0x004a_bfe0, &engine_core::args![this, flags, first, third]);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_cbf0,
        crate::cell_refs::queue::task_pointer_release(e, crate::word_as(object_state))
    );
    stack_free(e, object_state);
}

// Typed from 004ac130
/// `BipedAnim::QueueSkinTexture` (Xbox PDB): when the NPC's race has a skin
/// texture for `slot` (`00614640`), queues it with the model loader and the
/// matching normal map (the path `GetModifiedTextureFilename` gives for the
/// suffix `_n`, when it is not empty).
pub fn biped_anim_queue_skin_texture(
    e: &mut Engine,
    _this: Ptr<BipedAnim>,
    npc: Ptr,
    slot: u32,
    first: u32,
    second: u32,
) {
    let path = stack_alloc(e, 0x104);
    let normal = stack_alloc(e, 0x104);
    let race = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_c110,
        crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(npc))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::forms::FAMILY,
        0x0061_4640,
        crate::forms::component_queries::tesrace_test_get_sex(
            e,
            crate::word_as(race),
            crate::word_as(npc),
            crate::word_as(slot),
            crate::word_as(path)
        )
    )
    .into_ret()
    .bool()
    {
        let loader = e.global::<u32>(MODEL_LOADER);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_36c0,
            crate::cell_refs::model_requests::model_loader_queue_texture(
                e,
                crate::word_as(loader),
                crate::word_as(path),
                crate::word_as(first),
                crate::word_as(second)
            )
        );
        typed_call!(
            crate::shader::FAMILY,
            0x00b4_f5e0,
            crate::shader::manager::modified_texture_filename(
                e,
                crate::word_as(normal),
                crate::word_as(path),
                crate::word_as(NORMAL_MAP_SUFFIX),
                crate::word_as(1u32)
            )
        );
        if e.mem.i8(normal.addr()) != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_36c0,
                crate::cell_refs::model_requests::model_loader_queue_texture(
                    e,
                    crate::word_as(loader),
                    crate::word_as(normal),
                    crate::word_as(first),
                    crate::word_as(second)
                )
            );
        }
    }
    stack_free(e, normal);
    stack_free(e, path);
}

// Typed from 004ac1e0
/// `BipedAnim::LoadBipedParts` (Xbox PDB): for each of the 20 slots, brings
/// the loaded 3D in line with the slot's form and model. A slot whose form
/// and part equal the buffered slot's (and that has a buffered clone) takes
/// the buffered clone over; the other slots are loaded: the file is loaded
/// with the model loader and cloned, textures swapped, skinned or attached
/// to its bone or the root, named, its add-on nodes added and limbs hidden
/// as dismembered. Slot 5 (the weapon) is loaded through `004ab750`
/// instead. With `flag` zero a FaceGen slot may be handled by `004aede0`.
/// The actor's 3D properties are updated at the end.
pub fn biped_anim_load_biped_parts(e: &mut Engine, this: Ptr<BipedAnim>, flag: u8) {
    let requester = e.get(this, BipedAnim::m_pRequester);
    let player = e.global::<u32>(PLAYER);
    let mut first_person = false;
    let has_slot_6 = !e.get(object(this, 6), BipedObject::pParent).is_null();
    if requester.addr() == player
        && typed_call!(
            crate::ai::FAMILY,
            0x0095_0b30,
            crate::ai::methods::player_character_is_1st_person_biped(
                e,
                crate::word_as(player),
                crate::word_as(this)
            )
        )
        .into_ret()
        .bool()
    {
        first_person = true;
    }
    if e.global::<u8>(PALETTE_FLAG) != 0 {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, requester));
        typed_call!(
            crate::facegen::FAMILY,
            0x0065_70e0,
            crate::facegen::model_files::clear_body_textures(e, crate::word_as(form))
        );
    }
    for slot in 0..SLOT_COUNT {
        load_parts_step(e, this, flag, slot, first_person, has_slot_6);
    }
    let requester = e.get(this, BipedAnim::m_pRequester);
    let root = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(requester))
    )
    .addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(root))
    );
}

/// One pass of `LoadBipedParts`' loop (slot `slot`).
fn load_parts_step(
    e: &mut Engine,
    this: Ptr<BipedAnim>,
    flag: u8,
    slot: u32,
    first_person: bool,
    has_slot_6: bool,
) {
    let current = object(this, slot);
    let previous = buffered(this, slot);
    let part = e.get(current, BipedObject::pPart);
    let reuse = !part.is_null()
        && part == e.get(previous, BipedObject::pPart)
        && e.get(current, BipedObject::pParent) == e.get(previous, BipedObject::pParent)
        && !e.get(previous, BipedObject::pPartClone).is_null();
    if reuse {
        // The buffered slot becomes the slot, the buffered slot is cleared.
        for word in 0..4 {
            let value = e.mem.u32(previous.addr() + 4 * word);
            e.mem.set_u32(current.addr() + 4 * word, value);
        }
        memset(e, previous.addr(), 0, 0x10);
        let clone = e.get(current, BipedObject::pPartClone);
        if e.global::<u8>(PALETTE_FLAG) != 0 && !clone.is_null() {
            // Virtual slot 0xc of the clone: its node.
            let node = e.vcall(clone.addr(), 0x0c, &[]).ptr::<()>();
            if !node.is_null() {
                let mut index = 0;
                while index < child_count(e, node) {
                    let child = child_at(e, node, index);
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_f490,
                        crate::cell_refs::biped_anim::biped_anim_adjust_skin_complexion(
                            e,
                            crate::word_as(this),
                            crate::word_as(child),
                            crate::word_as(0u32)
                        )
                    );
                    index += 1;
                }
            } else {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_f490,
                    crate::cell_refs::biped_anim::biped_anim_adjust_skin_complexion(
                        e,
                        crate::word_as(this),
                        crate::word_as(clone),
                        crate::word_as(0u32)
                    )
                );
            }
        }
        let weapon_form = e.get(object(this, WEAPON_SLOT), BipedObject::pParent);
        if slot == 7
            && !weapon_form.is_null()
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_b730,
                crate::cell_refs::fields::bipedanim_test_bit_4_at_100(
                    e,
                    crate::word_as(weapon_form)
                )
            )
            .into_ret()
            .bool()
        {
            let clone = e.get(current, BipedObject::pPartClone);
            if !clone.is_null() {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_0f90,
                    crate::scene::trees::set_app_culled(
                        e,
                        crate::word_as(clone),
                        crate::word_as(1u32)
                    )
                );
            }
        }
        return;
    }
    if !e.get(previous, BipedObject::pPartClone).is_null() {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_b020,
            crate::cell_refs::operations::bipedanim_update_must_defer(
                e,
                crate::word_as(this),
                crate::word_as(previous),
                crate::word_as(1u8),
                crate::word_as(Ptr::<()>::NULL)
            )
        );
    } else {
        memset(e, previous.addr(), 0, 0x10);
    }
    load_part(e, this, flag, slot, first_person, has_slot_6);
}

/// The second half of one pass of `LoadBipedParts`' loop: loads the part of
/// slot `slot` (after the buffered slot was dealt with).
fn load_part(
    e: &mut Engine,
    this: Ptr<BipedAnim>,
    flag: u8,
    slot: u32,
    first_person: bool,
    has_slot_6: bool,
) {
    let current = object(this, slot);
    let requester = e.get(this, BipedAnim::m_pRequester);
    let player = e.global::<u32>(PLAYER);
    let form = e.get(current, BipedObject::pParent);
    if slot == WEAPON_SLOT && !form.is_null() {
        if requester.addr() == player {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, player));
            // Virtual slot 0x148 of the process: the item change of the
            // equipped weapon.
            let item_change = e.vcall(process, 0x148, &[]).u32();
            let mod_slots = e.call(GET_MOD_SLOTS, &args![item_change]).u8();
            let effect = stack_alloc(e, 4);
            e.mem.set_f32(effect.addr(), 0.0);
            let has_effect = typed_call!(
                crate::forms::FAMILY,
                0x004b_d8d0,
                crate::forms::component_queries::item_change_has_mod_effect_active(
                    e,
                    crate::word_as(item_change),
                    crate::word_as(0x0eu32),
                    crate::word_as(effect)
                )
            )
            .into_ret()
            .bool();
            stack_free(e, effect);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_b750,
                crate::cell_refs::biped_anim::fn_004ab750(
                    e,
                    crate::word_as(this),
                    crate::word_as(form),
                    crate::word_as(mod_slots)
                )
            );
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_d010,
                crate::cell_refs::fields::bipedanim_test_bit_2_at_100(e, crate::word_as(form))
            )
            .into_ret()
            .bool()
                && player_biped(e, 0) == this.addr()
                && (!typed_call!(
                    crate::game_update::FAMILY,
                    0x004a_d030,
                    crate::game_update::readers::biped_flag_2000(e, crate::word_as(form))
                )
                .into_ret()
                .bool()
                    || has_effect)
            {
                let value = typed_call!(
                    crate::forms::FAMILY,
                    0x0050_4e60,
                    crate::forms::fields::member_address_at_1e8(e, crate::word_as(form))
                )
                .into_ret()
                .u32();
                e.call(SHOW_WEAPON, &args![value]);
            }
        } else {
            typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_1760,
                crate::refr_3d::equip::fn_00571760(
                    e,
                    crate::word_as(requester),
                    crate::word_as(form)
                )
            );
        }
        return;
    }
    let part = e.get(current, BipedObject::pPart);
    if part.is_null() || part.addr() == 0xffff_ffff {
        return;
    }
    // Seam (JIP's H15, its slot visibility mask at `0x4AC645`): words: the slot; an answer is whether
    // the slot's part loads in first person (the game's: slots 2 to 6).
    if first_person {
        let shown = match e.site(0x004a_c645, &[slot]) {
            Some(answer) => answer != 0,
            None => (2..=6).contains(&slot),
        };
        if !shown {
            return;
        }
    }
    if flag == 0
        && is_face_gen_slot(e, this, slot)
        && requester.addr() != player
        && setting_text_set(e, SETTING_FACE)
        && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_faf0,
            crate::cell_refs::methods::modelloader_query_setting_byte_pointer(e)
        ))
        .bool()
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_bfa0,
            crate::cell_refs::components::bipedanim_test_setting_pair_first(e)
        )
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_ede0,
            crate::cell_refs::reference_streams::bipedanim_invoke_queue_object_init(
                e,
                crate::word_as(this),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(slot)
            )
        );
        return;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(part))
    )
    .into_ret()
    .u32()
        == 0
    {
        return;
    }
    let bone_index = e.global::<u32>(SLOT_BONES + 4 * slot);
    let face_slot = is_face_gen_slot(e, this, slot);
    // Virtual slot 0x14 of the model: its path.
    let path = e.vcall(part.addr(), 0x14, &[]).u32();
    let loader = e.global::<u32>(MODEL_LOADER);
    let file = typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_7080,
        crate::cell_refs::model_requests::model_loader_load_file(
            e,
            crate::word_as(loader),
            crate::word_as(path),
            crate::word_as(3u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(face_slot),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .ptr::<()>();
    let cloning = stack_alloc(e, 0x1c);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_d050,
        crate::cell_refs::operations::bipedanim_query_argument(
            e,
            crate::word_as(cloning),
            crate::word_as(1.0f32)
        )
    );
    let handle = stack_alloc(e, 4);
    ni_pointer_new(e, handle, Ptr::NULL);
    let copy = if typed_call!(
        crate::forms::FAMILY,
        0x004b_5bf0,
        crate::forms::impact_records::has_morpher_controller(e, crate::word_as(file))
    )
    .into_ret()
    .bool()
    {
        let tes = e.global::<u32>(TES_GLOBAL);
        let deep = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7ba0,
            crate::cell_refs::tes_p2::tes_create_deep_copy_same_textures(
                e,
                crate::word_as(tes),
                crate::word_as(file),
                crate::word_as(cloning)
            )
        )
        .into_ret()
        .ptr::<()>();
        ni_pointer_assign(e, handle, deep);
        ni_pointer_get(e, handle)
    } else {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_d2c0,
            crate::nimain::object::clone_with_process(
                e,
                crate::word_as(file),
                crate::word_as(cloning)
            )
        )
        .into_ret()
        .ptr()
    };
    // Virtual slot 0xc of the copy: its node.
    let node = e.vcall(copy.addr(), 0x0c, &[]).ptr::<()>();
    let mut result = Ptr::NULL;
    if !node.is_null() {
        let part = e.get(current, BipedObject::pPart);
        let swap = if part.is_null() {
            0
        } else {
            e.vcall(part.addr(), 0x1c, &[]).u32()
        };
        if swap != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_afe0,
                crate::forms::texture_swaps::apply(e, crate::word_as(swap), crate::word_as(node))
            );
        }
        let parent_form = e.get(current, BipedObject::pParent);
        if !parent_form.is_null() && e.vcall(parent_form.addr(), 0xac, &[]).bool() {
            typed_call!(
                crate::forms::FAMILY,
                0x004b_7660,
                crate::forms::impact_records::swap_platform_language_textures(
                    e,
                    crate::word_as(node)
                )
            );
        }
        // Virtual slot 0x10 of the node: the fade node, if it is one.
        let fade = e.vcall(node.addr(), 0x10, &[]).u32();
        if fade != 0 {
            typed_call!(
                crate::culling::FAMILY,
                0x00b4_dec0,
                crate::culling::fade::set_lod_type(e, crate::word_as(fade), crate::word_as(7u32))
            );
        }
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(node),
                crate::word_as(ZERO_TRANSLATION)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(node),
                crate::word_as(IDENTITY_ROTATION)
            )
        );
        result = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_d290,
            crate::cell_refs::biped_anim::biped_anim_apply_skinned_objects(
                e,
                crate::word_as(this),
                crate::word_as(node),
                crate::word_as(slot),
                crate::word_as(first_person as u8),
                crate::word_as(has_slot_6 as u8),
                crate::word_as(Ptr::<()>::NULL)
            )
        )
        .into_ret()
        .ptr::<()>();
        if result.is_null() {
            result = node;
            if !this.is_null() && is_face_gen_slot(e, this, slot) {
                let face = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_e790,
                    crate::cell_refs::reference_streams::biped_anim_load_face_gen_model(
                        e,
                        crate::word_as(this),
                        crate::word_as(slot)
                    )
                )
                .into_ret()
                .ptr::<()>();
                if !face.is_null() {
                    let mut index = 0;
                    while index < child_count(e, node) {
                        let child = child_at(e, node, index);
                        // Virtual slot 0x1c of the child: its geometry.
                        let geometry = e.vcall(child.addr(), 0x1c, &[]).ptr::<()>();
                        if !child.is_null() && geometry.is_null() {
                            let part = e.get(current, BipedObject::pPart);
                            let name = e.vcall(part.addr(), 0x14, &[]).u32();
                            e.call(LOG, &args![NON_GEOMETRY_FORMAT, name]);
                        }
                        if !geometry.is_null()
                            && typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0054_95f0,
                                crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                                    e,
                                    crate::word_as(geometry)
                                )
                            )
                            .addr()
                                != 0
                            && !requester.is_null()
                            && typed_call!(
                                leaf::FAMILY,
                                0x007a_f430,
                                leaf::word_at_20(e, requester)
                            ) != 0
                        {
                            let base = typed_call!(
                                leaf::FAMILY,
                                0x007a_f430,
                                leaf::word_at_20(e, requester)
                            )
                            .into_ret();
                            if typed_call!(
                                crate::dispatch::FAMILY,
                                0x0040_1170,
                                crate::dispatch::form_words::byte_at_4(
                                    e,
                                    crate::word_as(base.u32())
                                )
                            )
                            .into_ret()
                            .u32()
                                == FORM_TYPE_NPC
                            {
                                apply_face_gen(e, requester, face, geometry);
                            }
                        }
                        index += 1;
                    }
                }
            }
            let root = e.get(this, BipedAnim::root);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_e250,
                crate::cell_refs::biped_anim::biped_anim_attach_to_parent(
                    e,
                    crate::word_as(root),
                    crate::word_as(node),
                    crate::word_as(0u32),
                    crate::word_as(this),
                    crate::word_as(slot),
                    crate::word_as(0u32)
                )
            );
            let save_load = e.global::<u32>(SAVE_LOAD);
            if !typed_call!(
                crate::draw::FAMILY,
                0x0047_c850,
                crate::draw::shapes::answers_false(e, crate::word_as(save_load))
            )
            .into_ret()
            .bool()
                && slot == WEAPON_SLOT
            {
                let requester = e.get(this, BipedAnim::m_pRequester);
                let process =
                    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, requester));
                if process != 0 {
                    fire_weapon_state(e, this, requester);
                }
            }
        }
    }
    if !result.is_null() {
        finish_part(e, this, slot, node, file, result, bone_index, first_person);
    }
    ni_pointer_release(e, handle);
    stack_free(e, handle);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_d270,
        crate::cell_refs::operations::ni_cloning_process_destructor(
            e,
            crate::word_as(cloning.cast::<()>())
        )
    );
    stack_free(e, cloning);
}

/// The FaceGen block of `LoadBipedParts`: a copy of the geometry's skin data
/// (`005495f0`) is made and set on the geometry (virtual slot 0xe4), the
/// NPC's face coordinates are fetched and applied to the FaceGen model
/// `face`; when they are (or the setting `0043faf0` is off) the geometry's
/// rotation is turned by a quarter turn about Y.
fn apply_face_gen(e: &mut Engine, requester: Ptr, face: Ptr, geometry: Ptr) {
    let npc = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, requester))
        .into_ret()
        .ptr::<()>();
    let coords = stack_alloc(e, 0x80);
    e.call(
        VECTOR_CONSTRUCT,
        &args![coords, 0x20u32, 4u32, FACE_COORD_INIT, FACE_COORD_FREE],
    );
    let first = stack_alloc(e, 4);
    ni_pointer_new(e, first, Ptr::NULL);
    let second = stack_alloc(e, 4);
    ni_pointer_new(e, second, Ptr::NULL);
    let skin = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(geometry))
    )
    .into_ret()
    .ptr::<()>();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d510,
        crate::nimain::object::create_deep_copy(e, crate::word_as(skin), crate::word_as(first))
    );
    let copy = ni_pointer_get(e, first);
    ni_pointer_assign(e, second, copy);
    let copy = ni_pointer_get(e, second);
    e.vcall(geometry.addr(), 0xe4, &args![copy]);
    typed_call!(
        crate::forms::FAMILY,
        0x0060_3ad0,
        crate::forms::methods::tesnpc_get_face_coord(
            e,
            crate::word_as(npc),
            crate::word_as(coords)
        )
    );
    let setting_on = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_faf0,
        crate::cell_refs::methods::modelloader_query_setting_byte_pointer(e)
    ))
    .bool();
    if !setting_on
        || typed_call!(
            crate::facegen::FAMILY,
            0x0065_a970,
            crate::facegen::head::apply_coordinates(
                e,
                crate::word_as(face),
                crate::word_as(coords),
                crate::word_as(geometry),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .bool()
    {
        let turn = stack_alloc(e, 0x24);
        let product = stack_alloc(e, 0x24);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, turn));
        let angle = e.global::<f32>(QUARTER_TURN_BACK);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_f850,
            crate::cell_refs::model_requests::ni_matrix3_make_y_rotation(
                e,
                crate::word_as(turn),
                crate::word_as(angle)
            )
        );
        let rotation = typed_call!(
            crate::pathing::FAMILY,
            0x006a_9540,
            crate::pathing::search::at_34(e, crate::word_as(geometry))
        )
        .into_ret()
        .u32();
        let result = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(rotation),
                crate::word_as(product),
                crate::word_as(turn)
            )
        )
        .addr();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(geometry),
                crate::word_as(result)
            )
        );
        stack_free(e, product);
        stack_free(e, turn);
    }
    ni_pointer_release(e, second);
    stack_free(e, second);
    ni_pointer_release(e, first);
    stack_free(e, first);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(coords),
            crate::word_as(0x20u32),
            crate::word_as(4u32),
            crate::word_as(FACE_COORD_FREE)
        )
    );
    stack_free(e, coords);
}

/// The last part of loading slot `slot`: names the node `result`
/// (`"<slot name> <form name> (<form id>)"`), adds the add-on nodes of the
/// model `file`, attaches an unskinned node to its bone (or the root, or
/// logs when the slot has no bone), hides dismembered limbs, flags the
/// weapon and stores `result` as the slot's clone.
// One argument per word the seam passes (first person, as the exe keeps it in its frame).
#[allow(clippy::too_many_arguments)]
fn finish_part(
    e: &mut Engine,
    this: Ptr<BipedAnim>,
    slot: u32,
    node: Ptr,
    file: Ptr,
    result: Ptr,
    bone_index: u32,
    first_person: bool,
) {
    let current = object(this, slot);
    let requester = e.get(this, BipedAnim::m_pRequester);
    let mut result = result;
    let form = e.get(current, BipedObject::pParent);
    // Seam (JIP's H10, `LoadBip01SlotHook` at `0x4ACCF1` up to `0x4ACD8C`): words: the form, the
    // clone, the model's root, the slot, first person; an answer means the clone is named (and
    // JIP's inserted objects and lights put in) by the handler.
    let words = [
        form.addr(),
        result.addr(),
        node.addr(),
        slot,
        u32::from(first_person),
    ];
    if e.site(0x004a_ccf1, &words).is_none() {
        name_part_node(e, result, form, slot);
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_f240,
        crate::cell_refs::methods::bipedanim_add_addon_nodes(
            e,
            crate::word_as(file),
            crate::word_as(node),
            crate::word_as(slot),
            crate::word_as(requester)
        )
    );
    if !e.get(current, BipedObject::bSkinned) && e.vcall(result.addr(), 0x0c, &[]).u32() != 0 {
        let world = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(result))
        )
        .into_ret()
        .u32();
        if bone_index == 0xffff_ffff {
            let actor_name = typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(requester))
            )
            .into_ret()
            .u32();
            let part = e.get(current, BipedObject::pPart);
            let path = e.vcall(part.addr(), 0x14, &[]).u32();
            e.call(LOG, &args![SHOULD_BE_SKINNED_FORMAT, path, actor_name]);
            if world != 0 {
                e.vcall(world, 0xe8, &args![result]);
            } else {
                let handle = stack_alloc(e, 4);
                ni_pointer_new(e, handle, result);
                ni_pointer_release(e, handle);
                stack_free(e, handle);
            }
            result = Ptr::NULL;
        } else if !e
            .inline_helper()
            .call(0x004a_b230, &args![this, bone_index])
            .ptr::<()>()
            .is_null()
        {
            let target = e
                .inline_helper()
                .call(0x004a_b230, &args![this, bone_index])
                .ptr::<()>();
            e.vcall(target.addr(), 0xdc, &args![result, 1u32]);
        } else if typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(result))
        )
        .into_ret()
        .u32()
            != 0
        {
            let root = e.get(this, BipedAnim::root);
            e.vcall(root.addr(), 0xdc, &args![result, 1u32]);
        }
    }
    let list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(requester)
        )
    )
    .into_ret()
    .u32();
    let extra = typed_call!(
        crate::extra_data::FAMILY,
        0x0042_e8c0,
        crate::extra_data::more_setters::dismemberment(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    if extra != 0 {
        for limb in 0..15u32 {
            if typed_call!(
                crate::extra_data::FAMILY,
                0x0043_03e0,
                crate::extra_data::objects::limbs_dismembered(
                    e,
                    crate::word_as(extra),
                    crate::word_as(limb)
                )
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::forms::FAMILY,
                    0x005e_4730,
                    crate::forms::bgsbodypart::bgs_body_part_hide_limb(
                        e,
                        crate::word_as(limb),
                        crate::word_as(result)
                    )
                );
            }
        }
    }
    let weapon_form = e.get(object(this, WEAPON_SLOT), BipedObject::pParent);
    if slot == 7
        && !weapon_form.is_null()
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_b730,
            crate::cell_refs::fields::bipedanim_test_bit_4_at_100(e, crate::word_as(weapon_form))
        )
        .into_ret()
        .bool()
        && !result.is_null()
    {
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(e, crate::word_as(result), crate::word_as(1u32))
        );
    }
    e.set(current, BipedObject::pPartClone, result);
}

// Typed from 004ad290
/// `BipedAnim::ApplySkinnedObjects` (Xbox PDB): for the loaded node `node`
/// of slot `slot`, records whether it holds skinned nodes (`FindSkinnedNode`)
/// in the slot's skinned flag and, when it does and the biped has a root,
/// attaches them under the root's `SkinAttachment` node (or the root's
/// parent) with [`biped_anim_attach_skinned_object`]: once for `node`, or for
/// each child when `00653270` says the object is of the skinned class.
/// Returns the attached node; 0 when the node is not skinned, `node` itself
/// when the biped has no root (or `node` is null).
pub fn biped_anim_apply_skinned_objects(
    e: &mut Engine,
    this: Ptr<BipedAnim>,
    node: Ptr,
    slot: u32,
    first_flag: u8,
    second_flag: u8,
    face_model: Ptr,
) -> Ptr {
    let skinned_class = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, crate::word_as(SKINNED_CLASS), crate::word_as(node))
    )
    .into_ret()
    .ptr::<()>();
    let handle = stack_alloc(e, 4);
    ni_pointer_new(e, handle, Ptr::NULL);
    let result;
    if node.is_null() {
        result = node;
    } else {
        let skinned = typed_call!(
            crate::animation::FAMILY,
            0x0049_10d0,
            crate::animation::anim_object::find_skinned_node(e, crate::word_as(node))
        )
        .into_ret()
        .u8();
        e.mem.set_u8(object(this, slot).addr() + 0xc, skinned);
        if e.get(this, BipedAnim::root).is_null() {
            result = node;
        } else if e.get(object(this, slot), BipedObject::bSkinned) {
            let attachment = stack_alloc(e, 4);
            ni_pointer_new(e, attachment, Ptr::NULL);
            let root = e.get(this, BipedAnim::root);
            let found = typed_call!(
                crate::dispatch::FAMILY,
                0x004a_ae30,
                crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                    e,
                    crate::word_as(root),
                    crate::word_as(Ptr::<()>::new(SKIN_ATTACHMENT_NAME))
                )
            )
            .into_ret()
            .ptr::<()>();
            if !found.is_null() {
                ni_pointer_assign(e, attachment, found);
            } else {
                let parent = typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(root))
                )
                .into_ret()
                .ptr::<()>();
                ni_pointer_assign(e, attachment, parent);
            }
            let mut attached = Ptr::NULL;
            if skinned_class.is_null() {
                let parent_object = ni_pointer_get(e, attachment);
                attached = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_d4a0,
                    crate::cell_refs::biped_anim::biped_anim_attach_skinned_object(
                        e,
                        crate::word_as(this),
                        crate::word_as(node),
                        crate::word_as(parent_object),
                        crate::word_as(slot),
                        crate::word_as(first_flag),
                        crate::word_as(second_flag),
                        crate::word_as(face_model)
                    )
                )
                .into_ret()
                .ptr::<()>();
            } else {
                let mut index = 0;
                while index < child_count(e, skinned_class) {
                    let child = child_at(e, skinned_class, index);
                    attached = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_d4a0,
                        crate::cell_refs::biped_anim::biped_anim_attach_skinned_object(
                            e,
                            crate::word_as(this),
                            crate::word_as(child),
                            crate::word_as(Ptr::<()>::NULL),
                            crate::word_as(slot),
                            crate::word_as(first_flag),
                            crate::word_as(second_flag),
                            crate::word_as(face_model)
                        )
                    )
                    .into_ret()
                    .ptr::<()>();
                    index += 1;
                }
            }
            result = attached;
            if attached != node {
                // A reference is taken on `node` and given back at once.
                let extra = stack_alloc(e, 4);
                ni_pointer_new(e, extra, node);
                ni_pointer_release(e, extra);
                stack_free(e, extra);
            }
            ni_pointer_release(e, attachment);
            stack_free(e, attachment);
        } else {
            result = Ptr::NULL;
        }
    }
    ni_pointer_release(e, handle);
    stack_free(e, handle);
    result
}

// Typed from 004ad4a0
/// `BipedAnim::AttachSkinnedObject` (Xbox PDB): attaches the skinned parts
/// of `node`. A node `parent_object` is given: when `node`'s second child
/// has a geometry (virtual slot 0x18), a new `NiNode` is made, added to
/// `parent_object` (virtual slot 0xdc) and becomes the node the parts go
/// to. The weapon bone keeps the node's extra data (`011c61e4`) and the
/// list of its geometries. Children without a geometry (and, per the flags,
/// those named like the pip-boy or the third slot) are collected and
/// removed from `node`; each child with data has its FaceGen data prepared,
/// its skin copied, its body part lights bound to the skeleton's bones by
/// name and is added to the node. Returns the node made, else the first
/// child with data, else 0.
#[allow(clippy::too_many_arguments)]
pub fn biped_anim_attach_skinned_object(
    e: &mut Engine,
    this: Ptr<BipedAnim>,
    node: Ptr,
    parent_object: Ptr,
    slot: u32,
    flag_a: u8,
    flag_b: u8,
    face_model: Ptr,
) -> Ptr {
    let mut result = Ptr::NULL;
    let mut attach_to = parent_object;
    let handle = stack_alloc(e, 4);
    ni_pointer_new(e, handle, Ptr::NULL);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_dd70,
        crate::cell_refs::lifecycle::bipedanim_call_member_field_9c(e, crate::word_as(node))
    );
    let mut face = face_model;
    if face.is_null() && is_face_gen_slot(e, this, slot) {
        face = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_e790,
            crate::cell_refs::reference_streams::biped_anim_load_face_gen_model(
                e,
                crate::word_as(this),
                crate::word_as(slot)
            )
        )
        .into_ret()
        .ptr::<()>();
    }
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(
            e,
            crate::word_as(node),
            crate::word_as(ZERO_TRANSLATION)
        )
    );
    if !parent_object.is_null() && child_count(e, node) >= 2 {
        let second = child_at(e, node, 1);
        if !second.is_null() {
            let second = child_at(e, node, 1);
            // Virtual slot 0x18: the geometry of a node.
            if e.vcall(second.addr(), 0x18, &[]).u32() != 0 {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_13e0,
                    crate::crt::ni_file::allocate(e, crate::word_as(0xacu32))
                )
                .into_ret()
                .u32();
                attach_to = if block != 0 {
                    typed_call!(
                        crate::scene::FAMILY,
                        0x00a5_ecb0,
                        crate::scene::node::node_new(
                            e,
                            crate::word_as(block),
                            crate::word_as(0u32)
                        )
                    )
                    .into_ret()
                    .ptr()
                } else {
                    Ptr::NULL
                };
                e.vcall(parent_object.addr(), 0xdc, &args![attach_to, 1u32]);
                result = attach_to;
            }
        }
    }
    let key: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_b220,
        crate::cell_refs::fields::bipedanim_read_extra_data_key(e)
    ))
    .ptr::<()>();
    let extra = typed_call!(
        crate::scene::FAMILY,
        0x00a5_bdd0,
        crate::scene::extra::get_extra_data(e, crate::word_as(node), crate::word_as(key))
    )
    .into_ret()
    .ptr::<()>();
    if !extra.is_null() {
        let weapon_bone = e
            .inline_helper()
            .call(0x004a_b230, &args![this, 1u32])
            .ptr::<()>();
        if !weapon_bone.is_null() {
            let key: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_b220,
                crate::cell_refs::fields::bipedanim_read_extra_data_key(e)
            ))
            .ptr::<()>();
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_be90,
                crate::nimain::object_net::remove_extra_data(
                    e,
                    crate::word_as(weapon_bone),
                    crate::word_as(key)
                )
            );
        }
        let key: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_b220,
            crate::cell_refs::fields::bipedanim_read_extra_data_key(e)
        ))
        .ptr::<()>();
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_bc40,
            crate::nimain::object_net::add_extra_data(
                e,
                crate::word_as(weapon_bone),
                crate::word_as(key),
                crate::word_as(extra)
            )
        );
        let mut index = 0;
        while index < child_count(e, node) {
            let child = child_at(e, node, index);
            if e.vcall(child.addr(), 0x18, &[]).u32() != 0 {
                let geometry = e.vcall(child.addr(), 0x18, &[]).u32();
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_fad0,
                    crate::cell_refs::operations::ni_pointer_address_of_offset(
                        e,
                        crate::word_as(geometry)
                    )
                )
                .addr()
                    != 0
                {
                    let item = stack_alloc(e, 4);
                    let child = child_at(e, node, index);
                    e.mem.set_u32(item.addr(), child.addr());
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0047_00d0,
                        crate::scene::containers::list_add_head(
                            e,
                            crate::word_as(extra.byte_add(0x34)),
                            crate::word_as(item)
                        )
                    );
                    stack_free(e, item);
                }
            }
            index += 1;
        }
    }
    let collected = stack_alloc(e, 0x10);
    typed_call!(
        crate::forms::FAMILY,
        0x004a_ff00,
        crate::forms::lifecycle::construct_2(
            e,
            crate::word_as(collected),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    let mut index = 0;
    while index < child_count(e, node) {
        let child = child_at(e, node, index);
        if !child.is_null() && e.vcall(child.addr(), 0x18, &[]).u32() == 0 {
            array_add(e, collected, child);
            e.vcall(node.addr(), 0xe8, &args![child]);
            index += 1;
            continue;
        }
        if flag_a != 0 {
            let name = node_name(e, child);
            if !name.is_null() {
                let prefix = e.global::<u32>(SLOT_NAMES + 8);
                let length = typed_call!(
                    crate::forms::FAMILY,
                    0x0044_a670,
                    crate::forms::debug_string::text_length(e, crate::word_as(prefix))
                )
                .into_ret()
                .u32();
                let name = node_name(e, child);
                if typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_7ec0,
                    crate::crt::string::strnicmp(
                        e,
                        crate::word_as(name),
                        crate::word_as(prefix),
                        crate::word_as(length)
                    )
                )
                .into_ret()
                .i32()
                    == 0
                {
                    array_add(e, collected, child);
                    e.vcall(node.addr(), 0xe8, &args![child]);
                    index += 1;
                    continue;
                }
            }
        }
        let name = node_name(e, child);
        if !name.is_null() {
            let name = node_name(e, child);
            let text = stack_alloc(e, 8);
            typed_call!(
                crate::magic::FAMILY,
                0x0040_c0e0,
                crate::magic::lifecycle::construct(e, crate::word_as(text), crate::word_as(name))
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_fad0,
                crate::cell_refs::operations::bipedanim_invoke_step(e, crate::word_as(text))
            );
            let prefix = stack_alloc(e, 12);
            let chars = ni_pointer_get(e, text);
            let (count, wanted) = if flag_b != 0 {
                (9u32, PIPBOY_OFF_PREFIX)
            } else {
                (8u32, PIPBOY_ON_PREFIX)
            };
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_dd50,
                crate::dispatch::forward::bipedanim_forward_to_member_strncpy_s(
                    e,
                    crate::word_as(prefix),
                    crate::word_as(chars),
                    crate::word_as(count)
                )
            );
            e.mem.set_u8(prefix.addr() + count, 0);
            let matched = e.call(COMPARE_TEXT, &args![prefix, wanted]).i32() == 0;
            stack_free(e, prefix);
            if matched {
                array_add(e, collected, child);
                e.vcall(node.addr(), 0xe8, &args![child]);
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37d0,
                    crate::magic::lifecycle::destruct(e, crate::word_as(text))
                );
                stack_free(e, text);
                index += 1;
                continue;
            }
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37d0,
                crate::magic::lifecycle::destruct(e, crate::word_as(text))
            );
            stack_free(e, text);
        }
        if !child.is_null() {
            let requester = e.get(this, BipedAnim::m_pRequester);
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_95f0,
                crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                    e,
                    crate::word_as(child)
                )
            )
            .addr()
                != 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_fad0,
                    crate::cell_refs::operations::ni_pointer_address_of_offset(
                        e,
                        crate::word_as(child)
                    )
                )
                .addr()
                    != 0
                && !face.is_null()
                && !requester.is_null()
                && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, requester)) != 0
            {
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, requester));
                if typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1170,
                    crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
                )
                .into_ret()
                .u32()
                    == FORM_TYPE_NPC
                {
                    attach_face_gen(e, requester, face, child, handle);
                }
            }
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_f490,
            crate::cell_refs::biped_anim::biped_anim_adjust_skin_complexion(
                e,
                crate::word_as(this),
                crate::word_as(child),
                crate::word_as(0u32)
            )
        );
        let data = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fad0,
            crate::cell_refs::operations::ni_pointer_address_of_offset(e, crate::word_as(child))
        )
        .into_ret()
        .ptr::<()>();
        if !data.is_null() {
            if result.is_null() {
                result = child;
            }
            let owner = typed_call!(
                crate::scene::FAMILY,
                0x0055_85e0,
                crate::scene::frame::held_at_8(e, crate::word_as(data))
            )
            .into_ret()
            .u32();
            let count = typed_call!(
                crate::ai::FAMILY,
                0x0080_41a0,
                crate::ai::actor_frame::generic_location(e, crate::word_as(owner))
            )
            .into_ret()
            .u32();
            let items = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(data))
            )
            .into_ret()
            .u32();
            let mut light = 0;
            while light < count {
                let item = e.mem.u32(items + 4 * light);
                if node_name(e, Ptr::new(item)).is_null() {
                    let parent_name = if typed_call!(
                        crate::ai::FAMILY,
                        0x0096_11e0,
                        crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
                    )
                    .into_ret()
                    .u32()
                        != 0
                    {
                        let parent = typed_call!(
                            crate::ai::FAMILY,
                            0x0096_11e0,
                            crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
                        )
                        .into_ret()
                        .ptr::<()>();
                        node_name(e, parent)
                    } else {
                        Ptr::new(NULL_TEXT)
                    };
                    let own_name = node_name(e, node);
                    e.call(
                        LOG,
                        &args![UNNAMED_BONE_FORMAT, light, parent_name, own_name],
                    );
                    light += 1;
                    continue;
                }
                let root = e.get(this, BipedAnim::root);
                let field = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_3f40,
                    crate::extra_data::records::plane_center(e, crate::word_as(item))
                )
                .into_ret()
                .u32();
                let bone_node = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_de00,
                    crate::dispatch::forward::ni_fixed_string_forward_get_object_by_name(
                        e,
                        crate::word_as(root),
                        crate::word_as(field)
                    )
                )
                .addr();
                if bone_node != 0 {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_dda0,
                        crate::cell_refs::components::bipedanim_set_step(
                            e,
                            crate::word_as(data),
                            crate::word_as(light),
                            crate::word_as(bone_node)
                        )
                    );
                }
                light += 1;
            }
            if !attach_to.is_null() {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_7730,
                    crate::cell_refs::records::set_extra_say_to_topic_info_p_topic(
                        e,
                        crate::word_as(data),
                        crate::word_as(parent_object)
                    )
                );
                e.vcall(attach_to.addr(), 0xdc, &args![child, 1u32]);
            }
        }
        index += 1;
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_dd70,
        crate::cell_refs::lifecycle::bipedanim_call_member_field_9c(e, crate::word_as(node))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_de20,
        crate::cell_refs::operations::bipedanim_invoke_2(e, crate::word_as(collected))
    );
    stack_free(e, collected);
    ni_pointer_release(e, handle);
    stack_free(e, handle);
    result
}

/// The FaceGen block of `AttachSkinnedObject` (see [`apply_face_gen`] for the
/// part it shares): the geometry's skin copy is set, then its property data
/// is cloned and attached, the NPC's face coordinates are fetched and, when
/// the setting `0043faf0` is on, applied to `face`. `handle` is the
/// function's `NiPointer` the deep copies are written to.
fn attach_face_gen(e: &mut Engine, requester: Ptr, face: Ptr, child: Ptr, handle: Ptr) {
    let npc = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, requester))
        .into_ret()
        .ptr::<()>();
    let coords = stack_alloc(e, 0x80);
    e.call(
        VECTOR_CONSTRUCT,
        &args![coords, 0x20u32, 4u32, FACE_COORD_INIT, FACE_COORD_FREE],
    );
    let copy_handle = stack_alloc(e, 4);
    ni_pointer_new(e, copy_handle, Ptr::NULL);
    let skin = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(child))
    )
    .into_ret()
    .ptr::<()>();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d510,
        crate::nimain::object::create_deep_copy(e, crate::word_as(skin), crate::word_as(handle))
    );
    let copy = ni_pointer_get(e, handle);
    ni_pointer_assign(e, copy_handle, copy);
    let copy = ni_pointer_get(e, copy_handle);
    e.vcall(child.addr(), 0xe4, &args![copy]);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fad0,
        crate::cell_refs::operations::ni_pointer_address_of_offset(e, crate::word_as(child))
    )
    .addr()
        != 0
    {
        let data = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fad0,
            crate::cell_refs::operations::ni_pointer_address_of_offset(e, crate::word_as(child))
        )
        .addr();
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(data))
        )
        .addr()
            != 0
        {
            let data = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fad0,
                crate::cell_refs::operations::ni_pointer_address_of_offset(
                    e,
                    crate::word_as(child)
                )
            )
            .addr();
            let field = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b230,
                crate::dispatch::scene::first_controller(e, crate::word_as(data))
            )
            .addr();
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_d510,
                crate::nimain::object::create_deep_copy(
                    e,
                    crate::word_as(field),
                    crate::word_as(handle)
                )
            );
            let copied = ni_pointer_get(e, handle);
            let property_handle = stack_alloc(e, 4);
            ni_pointer_new(e, property_handle, copied);
            let data = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fad0,
                crate::cell_refs::operations::ni_pointer_address_of_offset(
                    e,
                    crate::word_as(child)
                )
            )
            .addr();
            let cloned = typed_call!(
                crate::nimain::FAMILY,
                0x00a5_d680,
                crate::nimain::object::clone_default(e, crate::word_as(data))
            )
            .addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_dde0,
                crate::cell_refs::components::ni_pointer_call_member_offset_2(
                    e,
                    crate::word_as(child),
                    crate::word_as(cloned)
                )
            );
            let kept = ni_pointer_get(e, property_handle);
            let data = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fad0,
                crate::cell_refs::operations::ni_pointer_address_of_offset(
                    e,
                    crate::word_as(child)
                )
            )
            .addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_ddc0,
                crate::cell_refs::components::ni_pointer_call_member_offset(
                    e,
                    crate::word_as(data),
                    crate::word_as(kept)
                )
            );
            ni_pointer_release(e, property_handle);
            stack_free(e, property_handle);
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0060_3ad0,
        crate::forms::methods::tesnpc_get_face_coord(
            e,
            crate::word_as(npc),
            crate::word_as(coords)
        )
    );
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_faf0,
        crate::cell_refs::methods::modelloader_query_setting_byte_pointer(e)
    ))
    .bool()
    {
        typed_call!(
            crate::facegen::FAMILY,
            0x0065_a970,
            crate::facegen::head::apply_coordinates(
                e,
                crate::word_as(face),
                crate::word_as(coords),
                crate::word_as(child),
                crate::word_as(0u32)
            )
        );
    }
    ni_pointer_release(e, copy_handle);
    stack_free(e, copy_handle);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(coords),
            crate::word_as(0x20u32),
            crate::word_as(4u32),
            crate::word_as(FACE_COORD_FREE)
        )
    );
    stack_free(e, coords);
}

// Typed from 004ade40
/// `BipedAnim::AttachToSkeleton` (Xbox PDB): binds the bone table of the
/// geometry `node` to the objects named in it under `skeleton` (a bone not
/// found is replaced by `skeleton` itself and, with `flag`, logged), attaches
/// the geometry to `parent` (virtual slot 0xdc) when given and, for a `node`
/// with children, attaches every child the same way (a child that is not a
/// geometry is moved out of `node`, after an incorrect export is logged once).
/// The children of the skinned class are attached with `flag` 1.
pub fn biped_anim_attach_to_skeleton(
    e: &mut Engine,
    skeleton: Ptr,
    node: Ptr,
    parent: Ptr,
    flag: u8,
) {
    if node.is_null() {
        return;
    }
    // Virtual slot 0xc of the node: its `NiNode`, if it is one.
    let as_node = e.vcall(node.addr(), 0x0c, &[]).ptr::<()>();
    // Virtual slot 0x18: its geometry, if it is one.
    if e.vcall(node.addr(), 0x18, &[]).u32() != 0 {
        let data = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fad0,
            crate::cell_refs::operations::ni_pointer_address_of_offset(e, crate::word_as(node))
        )
        .into_ret()
        .ptr::<()>();
        if !data.is_null() {
            let owner = typed_call!(
                crate::scene::FAMILY,
                0x0055_85e0,
                crate::scene::frame::held_at_8(e, crate::word_as(data))
            )
            .into_ret()
            .u32();
            let count = typed_call!(
                crate::ai::FAMILY,
                0x0080_41a0,
                crate::ai::actor_frame::generic_location(e, crate::word_as(owner))
            )
            .into_ret()
            .u32();
            let items = typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(data))
            )
            .into_ret()
            .u32();
            for index in 0..count {
                let item = e.mem.u32(items.wrapping_add(index.wrapping_mul(4)));
                if item == 0 {
                    continue;
                }
                let name = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_3f40,
                    crate::extra_data::records::plane_center(e, crate::word_as(item))
                )
                .into_ret()
                .u32();
                let found: Ptr = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_de00,
                    crate::dispatch::forward::ni_fixed_string_forward_get_object_by_name(
                        e,
                        crate::word_as(skeleton),
                        crate::word_as(Ptr::<()>::new(name))
                    )
                )
                .into_ret()
                .ptr::<()>();
                if !found.is_null() {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_dda0,
                        crate::cell_refs::components::bipedanim_set_step(
                            e,
                            crate::word_as(data),
                            crate::word_as(index),
                            crate::word_as(found)
                        )
                    );
                    continue;
                }
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_dda0,
                    crate::cell_refs::components::bipedanim_set_step(
                        e,
                        crate::word_as(data),
                        crate::word_as(index),
                        crate::word_as(skeleton)
                    )
                );
                if flag == 0 {
                    continue;
                }
                if !as_node.is_null() {
                    let bone_text = node_name(e, Ptr::new(item));
                    let length = typed_call!(
                        crate::forms::FAMILY,
                        0x0044_a670,
                        crate::forms::debug_string::text_length(e, crate::word_as(bone_text))
                    )
                    .into_ret()
                    .u32();
                    let bone_text = node_name(e, Ptr::new(item));
                    let node_text = node_name(e, node);
                    if typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_7ec0,
                        crate::crt::string::strnicmp(
                            e,
                            crate::word_as(node_text),
                            crate::word_as(bone_text),
                            crate::word_as(length)
                        )
                    )
                    .into_ret()
                    .u32()
                        == 0
                    {
                        let as_node_name = node_name(e, as_node);
                        let above = typed_call!(
                            crate::ai::FAMILY,
                            0x0096_11e0,
                            crate::ai::actor_frame::word_at_18(e, crate::word_as(as_node))
                        )
                        .into_ret()
                        .ptr::<()>();
                        let above_name = node_name(e, above);
                        let bone_name = node_name(e, Ptr::new(item));
                        e.call(
                            LOG,
                            &args![BONE_IN_PART_FORMAT, bone_name, above_name, as_node_name],
                        );
                        continue;
                    }
                }
                if !as_node.is_null() && !skeleton.is_null() {
                    let skeleton_name = node_name(e, skeleton);
                    let as_node_name = node_name(e, as_node);
                    let bone_name = node_name(e, Ptr::new(item));
                    e.call(
                        LOG,
                        &args![
                            BONE_REQUESTED_FORMAT,
                            bone_name,
                            as_node_name,
                            skeleton_name
                        ],
                    );
                } else {
                    let bone_name = node_name(e, Ptr::new(item));
                    e.call(LOG, &args![BONE_ONLY_FORMAT, bone_name]);
                }
            }
            if !parent.is_null() {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_7730,
                    crate::cell_refs::records::set_extra_say_to_topic_info_p_topic(
                        e,
                        crate::word_as(data),
                        crate::word_as(parent)
                    )
                );
                e.vcall(parent.addr(), 0xdc, &args![node, 1u32]);
            }
        }
    }
    if as_node.is_null() {
        return;
    }
    let mut reported = false;
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_dd70,
        crate::cell_refs::lifecycle::bipedanim_call_member_field_9c(e, crate::word_as(as_node))
    );
    let moved = stack_alloc(e, 0x10);
    typed_call!(
        crate::forms::FAMILY,
        0x004a_ff00,
        crate::forms::lifecycle::construct_2(
            e,
            crate::word_as(moved),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    let mut index = 0;
    // The child count is read again on every round: children are removed.
    while index < child_count(e, as_node) {
        let child = child_at(e, as_node, index);
        index += 1;
        if child.is_null() {
            continue;
        }
        let child_node = e.vcall(child.addr(), 0x0c, &[]).ptr::<()>();
        if typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(SKINNED_CLASS),
                crate::word_as(as_node)
            )
        )
        .into_ret()
        .bool()
            && !child_node.is_null()
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_de40,
                crate::cell_refs::biped_anim::biped_anim_attach_to_skeleton(
                    e,
                    crate::word_as(skeleton),
                    crate::word_as(child),
                    crate::word_as(parent),
                    crate::word_as(1)
                )
            );
        } else if e.vcall(child.addr(), 0x18, &[]).u32() == 0 {
            if !reported
                && !child_node.is_null()
                && typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_3470,
                    crate::dispatch::scene::esize_of_children(e, crate::word_as(child))
                )
                .into_ret()
                .u32()
                    != 0
            {
                let skeleton_name = node_name(e, skeleton);
                let as_node_name = node_name(e, as_node);
                let above = typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(as_node))
                )
                .into_ret()
                .ptr::<()>();
                let above_name = node_name(e, above);
                e.call(
                    LOG,
                    &args![
                        EXPORTED_WRONG_FORMAT,
                        above_name,
                        as_node_name,
                        skeleton_name
                    ],
                );
                reported = true;
            }
            array_add(e, moved, child);
            e.vcall(as_node.addr(), 0xe8, &args![child]);
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_de40,
                crate::cell_refs::biped_anim::biped_anim_attach_to_skeleton(
                    e,
                    crate::word_as(skeleton),
                    crate::word_as(child),
                    crate::word_as(parent),
                    crate::word_as(flag)
                )
            );
        }
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_dd70,
        crate::cell_refs::lifecycle::bipedanim_call_member_field_9c(e, crate::word_as(as_node))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_de20,
        crate::cell_refs::operations::bipedanim_invoke_2(e, crate::word_as(moved))
    );
    stack_free(e, moved);
}

// Typed from 004ae250
/// `BipedAnim::AttachToParent` (Xbox PDB): attaches the part `node` to the
/// node its parent-node extra data (`Prn`, a string extra data, from
/// `source` or else from `node`) names under `root`; logs when the extra data
/// or the parent is missing (for form type `0x2b`, `RemoveScabard` instead).
/// With a parent: takes its scale, attaches `node`, records it with the
/// shadow scene and attaches the `Scb` child. Then handles the `Backpack`
/// child (the player's first person node gets the weapon flag, the others
/// the scale and an `UPB` parent), and finally either kills the Havok of the
/// first person biped or checks a weapon's collision (slot 5: data, shape
/// and layer, each logged when wrong) and sets the motion of `node`.
/// `_unused_5` is a word the callers pass and the function never reads.
pub fn biped_anim_attach_to_parent(
    e: &mut Engine,
    root: Ptr,
    node: Ptr,
    source: Ptr,
    biped: Ptr<BipedAnim>,
    slot: u32,
    _unused_5: u32,
) {
    let mut extra: Ptr = Ptr::NULL;
    let mut parent: Ptr = Ptr::NULL;
    if !source.is_null() {
        let key: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_e780,
            crate::cell_refs::fields::bipedanim_read_parent_node_key(e)
        ))
        .ptr::<()>();
        extra = typed_call!(
            crate::scene::FAMILY,
            0x00a5_bdd0,
            crate::scene::extra::get_extra_data(e, crate::word_as(source), crate::word_as(key))
        )
        .into_ret()
        .ptr::<()>();
    }
    if extra.is_null() {
        let key: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_e780,
            crate::cell_refs::fields::bipedanim_read_parent_node_key(e)
        ))
        .ptr::<()>();
        extra = typed_call!(
            crate::scene::FAMILY,
            0x00a5_bdd0,
            crate::scene::extra::get_extra_data(e, crate::word_as(node), crate::word_as(key))
        )
        .into_ret()
        .ptr::<()>();
    }
    if extra.is_null() {
        let name = node_name(e, node);
        e.call(LOG, &args![PARENT_EXTRA_MISSING_FORMAT, name]);
    } else {
        let text_extra = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(
                e,
                crate::word_as(STRING_EXTRA_CLASS),
                crate::word_as(extra)
            )
        )
        .into_ret()
        .ptr::<()>();
        if text_extra.is_null() {
            let name = node_name(e, node);
            e.call(LOG, &args![EXTRA_NOT_STRING_FORMAT, name]);
        } else {
            let field = typed_call!(
                crate::animation::FAMILY,
                0x0048_d150,
                crate::animation::transform::rotate_of(e, crate::word_as(text_extra))
            )
            .addr();
            parent = typed_call!(
                crate::dispatch::FAMILY,
                0x004a_de00,
                crate::dispatch::forward::ni_fixed_string_forward_get_object_by_name(
                    e,
                    crate::word_as(root),
                    crate::word_as(Ptr::<()>::new(field))
                )
            )
            .into_ret()
            .ptr::<()>();
            if parent.is_null() {
                let reference = typed_call!(
                    crate::scene::FAMILY,
                    0x0056_f930,
                    crate::scene::helpers::reference_for_3d(e, crate::word_as(root))
                )
                .into_ret()
                .ptr::<()>();
                let mut scabbard = false;
                if !reference.is_null()
                    && !typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
                        .into_ret()
                        .ptr::<()>()
                        .is_null()
                {
                    let form =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
                    if typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_1170,
                        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
                    )
                    .into_ret()
                    .u32()
                        == FORM_TYPE_REMOVES_SCABBARD
                    {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x004b_5b20,
                            crate::forms::impact_records::remove_scabard(e, crate::word_as(node))
                        );
                        scabbard = true;
                    }
                }
                if !scabbard {
                    let node_text = node_name(e, node);
                    let field = typed_call!(
                        crate::animation::FAMILY,
                        0x0048_d150,
                        crate::animation::transform::rotate_of(e, crate::word_as(text_extra))
                    )
                    .addr();
                    let parent_text = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b1b0,
                        crate::dispatch::forward::modelloader_forward(e, crate::word_as(field))
                    )
                    .into_ret()
                    .ptr::<()>();
                    e.call(LOG, &args![PARENT_NOT_FOUND_FORMAT, parent_text, node_text]);
                }
            }
        }
    }
    let mut scale = 1.0f32;
    if !parent.is_null() {
        scale = typed_call!(
            crate::ai::FAMILY,
            0x009c_dae0,
            crate::ai::fields::combatprocedureattackmelee_read_f32_at_64(e, crate::word_as(parent))
        )
        .into_ret()
        .f32();
        e.vcall(parent.addr(), 0xdc, &args![node, 1u32]);
        let count = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(COUNT_OBJECT))
        )
        .into_ret()
        .u32();
        let record = stack_alloc(e, 0x10);
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(record),
                crate::word_as(count as f32),
                crate::word_as(0u8),
                crate::word_as(0u8)
            )
        );
        e.vcall(node.addr(), 0xa4, &args![record, 0u32]);
        stack_free(e, record);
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
            crate::cell_refs::lighting::add_object(e, crate::word_as(scene), crate::word_as(node))
        );
        let scabbard_node: Ptr = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_ae30,
            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                e,
                crate::word_as(node),
                crate::word_as(Ptr::<()>::new(SCABBARD_NODE_NAME))
            )
        )
        .into_ret()
        .ptr::<()>();
        if !scabbard_node.is_null() {
            e.vcall(parent.addr(), 0xdc, &args![scabbard_node, 1u32]);
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_c0e0,
                crate::havok::methods::bhknicollisionobject_invoke_world_object_set_flag(
                    e,
                    crate::word_as(parent),
                    crate::word_as(1u32)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_a040,
                crate::scene::properties::update_properties(e, crate::word_as(scabbard_node))
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_dd70,
                crate::cell_refs::lifecycle::bipedanim_call_member_field_9c(
                    e,
                    crate::word_as(node)
                )
            );
        }
    }
    let backpack: Ptr = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_ae30,
        crate::dispatch::forward::bipedanim_forward_find_object_by_name(
            e,
            crate::word_as(node),
            crate::word_as(Ptr::<()>::new(BACKPACK_NAME))
        )
    )
    .into_ret()
    .ptr::<()>();
    if !backpack.is_null() {
        let player = e.global::<u32>(PLAYER);
        let player_node = typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), crate::word_as(1u32))
        )
        .into_ret()
        .u32();
        if root.addr() == player_node {
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(
                    e,
                    crate::word_as(backpack),
                    crate::word_as(1u32)
                )
            );
        } else {
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0490,
                crate::animation::bone::set_scale(
                    e,
                    crate::word_as(backpack),
                    crate::word_as(scale)
                )
            );
            let fixed = stack_alloc(e, 4);
            let key = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_8170,
                crate::cell_refs::methods::fixed_string_construct(
                    e,
                    crate::word_as(fixed),
                    crate::word_as(BACKPACK_KEY_NAME)
                )
            )
            .addr();
            extra = typed_call!(
                crate::scene::FAMILY,
                0x00a5_bdd0,
                crate::scene::extra::get_extra_data(
                    e,
                    crate::word_as(backpack),
                    crate::word_as(key)
                )
            )
            .into_ret()
            .ptr::<()>();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_81b0,
                crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(fixed))
            );
            stack_free(e, fixed);
            if !extra.is_null() {
                let text_extra = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0065_3270,
                    crate::dispatch::scene::cast_if(
                        e,
                        crate::word_as(STRING_EXTRA_CLASS),
                        crate::word_as(extra)
                    )
                )
                .into_ret()
                .ptr::<()>();
                if !text_extra.is_null() {
                    let field = typed_call!(
                        crate::animation::FAMILY,
                        0x0048_d150,
                        crate::animation::transform::rotate_of(e, crate::word_as(text_extra))
                    )
                    .addr();
                    parent = typed_call!(
                        crate::dispatch::FAMILY,
                        0x004a_de00,
                        crate::dispatch::forward::ni_fixed_string_forward_get_object_by_name(
                            e,
                            crate::word_as(root),
                            crate::word_as(Ptr::<()>::new(field))
                        )
                    )
                    .into_ret()
                    .ptr::<()>();
                    if !parent.is_null() {
                        e.vcall(parent.addr(), 0xdc, &args![backpack, 1u32]);
                    }
                }
            }
        }
    }
    if !biped.is_null() && biped.addr() == player_biped(e, 1) {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a2e0,
            crate::havok::display_streams::bhk_world_kill_havok(
                e,
                crate::word_as(node),
                crate::word_as(1u32),
                crate::word_as(1u32)
            )
        );
    } else {
        if slot == WEAPON_SLOT {
            let collision = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b610,
                crate::dispatch::scene::collision_object(e, crate::word_as(node))
            )
            .addr();
            if collision == 0 {
                let name = node_name(e, node);
                e.call(LOG, &args![NO_HAVOK_FORMAT, name]);
            } else {
                // The code tests `collision` for null again here; it cannot be.
                let body = typed_call!(
                    crate::distant_terrain::FAMILY,
                    0x006f_a820,
                    crate::distant_terrain::runs::held_at_10(e, crate::word_as(collision))
                )
                .into_ret()
                .u32();
                let shape = if body == 0 {
                    0
                } else {
                    typed_call!(
                        crate::scene::FAMILY,
                        0x004a_e6a0,
                        crate::scene::containers::proxy_list_count(e, crate::word_as(body))
                    )
                    .into_ret()
                    .u32()
                };
                if shape == 0 {
                    let name = node_name(e, node);
                    e.call(LOG, &args![NO_SHAPE_FORMAT, name]);
                }
                if body != 0 {
                    let out = stack_alloc(e, 4);
                    let layer = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0043_b4f0,
                        crate::dispatch::scene::loaded_3d(
                            e,
                            crate::word_as(body),
                            crate::word_as(out)
                        )
                    )
                    .addr();
                    if typed_call!(
                        crate::havok::FAMILY,
                        0x0043_b4d0,
                        crate::havok::filter::layer_of(e, crate::word_as(layer))
                    )
                    .into_ret()
                    .u32()
                        != WEAPON_LAYER
                    {
                        let name = node_name(e, node);
                        e.call(LOG, &args![WEAPON_LAYER_FORMAT, name]);
                    }
                    stack_free(e, out);
                }
            }
        }
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a350,
            crate::havok::display_streams::bhk_world_set_motion(
                e,
                crate::word_as(node),
                crate::word_as(4u32),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(1u32)
            )
        );
    }
}

// Typed from 004aeb20
/// `BipedAnim::AttachHelmet` (Xbox PDB): for `node` (given `face_model`),
/// applies the skinned objects like `LoadBipedParts` does (the first person
/// player flags as there) or else attaches it with
/// [`biped_anim_attach_to_parent`]; the result is named after the slot and
/// the form, gets its add-on nodes and, when the slot is not skinned, is
/// attached to the bone of the slot (the root when there is no such bone and
/// the result has a parent). Stored as the slot's clone. At the end the
/// actor's 3D properties are updated.
pub fn biped_anim_attach_helmet(
    e: &mut Engine,
    this: Ptr<BipedAnim>,
    face_model: Ptr,
    node: Ptr,
    slot: u32,
) {
    let requester = e.get(this, BipedAnim::m_pRequester);
    if !face_model.is_null() && !node.is_null() {
        let bone_index = e.global::<u32>(SLOT_BONES + 4 * slot);
        // The result of this first test is not used.
        if requester.addr() == e.global::<u32>(PLAYER) {
            let player = e.global::<u32>(PLAYER);
            typed_call!(
                crate::ai::FAMILY,
                0x0095_0b30,
                crate::ai::methods::player_character_is_1st_person_biped(
                    e,
                    crate::word_as(player),
                    crate::word_as(this)
                )
            );
        }
        let has_slot_6 = !e.get(object(this, 6), BipedObject::pParent).is_null();
        let mut first_person = false;
        if requester.addr() == e.global::<u32>(PLAYER) {
            let player = e.global::<u32>(PLAYER);
            if typed_call!(
                crate::ai::FAMILY,
                0x0095_0b30,
                crate::ai::methods::player_character_is_1st_person_biped(
                    e,
                    crate::word_as(player),
                    crate::word_as(this)
                )
            )
            .into_ret()
            .bool()
            {
                first_person = true;
            }
        }
        let mut result = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_d290,
            crate::cell_refs::biped_anim::biped_anim_apply_skinned_objects(
                e,
                crate::word_as(this),
                crate::word_as(node),
                crate::word_as(slot),
                crate::word_as(first_person as u8),
                crate::word_as(has_slot_6 as u8),
                crate::word_as(face_model)
            )
        )
        .into_ret()
        .ptr::<()>();
        if result.is_null() {
            result = node;
            let root = e.get(this, BipedAnim::root);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_e250,
                crate::cell_refs::biped_anim::biped_anim_attach_to_parent(
                    e,
                    crate::word_as(root),
                    crate::word_as(node),
                    crate::word_as(Ptr::<()>::NULL),
                    crate::word_as(this),
                    crate::word_as(slot),
                    crate::word_as(face_model.addr())
                )
            );
        }
        if !result.is_null() {
            let form = e.get(object(this, slot), BipedObject::pParent);
            name_part_node(e, result, form, slot);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_f240,
                crate::cell_refs::methods::bipedanim_add_addon_nodes(
                    e,
                    crate::word_as(node),
                    crate::word_as(node),
                    crate::word_as(slot),
                    crate::word_as(requester.addr())
                )
            );
            let skinned = e.get(object(this, slot), BipedObject::bSkinned);
            if !skinned && e.vcall(result.addr(), 0x0c, &[]).u32() != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(result))
                );
                // `bone[bone_index].pParent`, whose address wraps for index -1.
                let bone_node: Ptr = Ptr::new(
                    e.mem.u32(
                        this.addr()
                            .wrapping_add(bone_index.wrapping_mul(8))
                            .wrapping_add(8),
                    ),
                );
                if !bone_node.is_null() {
                    e.vcall(bone_node.addr(), 0xdc, &args![result, 1u32]);
                } else if !typed_call!(
                    crate::ai::FAMILY,
                    0x0096_11e0,
                    crate::ai::actor_frame::word_at_18(e, crate::word_as(result))
                )
                .into_ret()
                .ptr::<()>()
                .is_null()
                {
                    let root = e.get(this, BipedAnim::root);
                    e.vcall(root.addr(), 0xdc, &args![result, 1u32]);
                }
            }
            e.set(object(this, slot), BipedObject::pPartClone, result);
        }
    }
    if !requester.is_null() {
        let actor_root = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(requester))
        )
        .into_ret()
        .ptr::<()>();
        if !actor_root.is_null() {
            let actor_root = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_fcd0,
                crate::dispatch::scene::reference_3d(e, crate::word_as(requester))
            )
            .into_ret()
            .ptr::<()>();
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_a040,
                crate::scene::properties::update_properties(e, crate::word_as(actor_root))
            );
        }
    }
}

// Typed from 004aeed0
/// `BipedAnim::LoadAndAttachAddOn` (Xbox PDB): loads the model `model` (not
/// null, with a path) for `requester` and clones it (like `LoadBipedParts`),
/// swaps its textures (the model's and, when `form` asks, the platform
/// ones), adds the add-on nodes, puts back the extra data of the clone under
/// the key `004ab220` gives after removing all of it, resets its
/// translation and rotation and, unless it is skinned (then logged),
/// attaches it with [`biped_anim_attach_to_parent`] and, when it has no
/// parent yet, under the bone of `slot` or the root (`root_override`, else
/// the actor's 3D root). Returns the clone, or 0.
pub fn biped_anim_load_and_attach_add_on(
    e: &mut Engine,
    form: Ptr,
    model: Ptr,
    slot: u32,
    requester: Ptr,
    root_override: Ptr,
) -> Ptr {
    if model.is_null() || requester.is_null() {
        return Ptr::NULL;
    }
    // Virtual slot 0x14 of the model: its path.
    let path = e.vcall(model.addr(), 0x14, &[]).ptr::<()>();
    if path.is_null() || e.mem.i8(path.addr()) == 0 {
        return Ptr::NULL;
    }
    let mut root = root_override;
    if root.is_null() {
        root = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(requester))
        )
        .into_ret()
        .ptr::<()>();
    }
    if root.is_null() {
        return Ptr::NULL;
    }
    let loader = e.global::<u32>(MODEL_LOADER);
    let file = typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_7080,
        crate::cell_refs::model_requests::model_loader_load_file(
            e,
            crate::word_as(loader),
            crate::word_as(path),
            crate::word_as(3u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .ptr::<()>();
    let cloning = stack_alloc(e, 0x1c);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_d050,
        crate::cell_refs::operations::bipedanim_query_argument(
            e,
            crate::word_as(cloning),
            crate::word_as(1.0f32)
        )
    );
    let handle = stack_alloc(e, 4);
    ni_pointer_new(e, handle, Ptr::NULL);
    let copy = if typed_call!(
        crate::forms::FAMILY,
        0x004b_5bf0,
        crate::forms::impact_records::has_morpher_controller(e, crate::word_as(file))
    )
    .into_ret()
    .bool()
    {
        let tes = e.global::<u32>(TES_GLOBAL);
        let deep = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7ba0,
            crate::cell_refs::tes_p2::tes_create_deep_copy_same_textures(
                e,
                crate::word_as(tes),
                crate::word_as(file),
                crate::word_as(cloning)
            )
        )
        .into_ret()
        .ptr::<()>();
        ni_pointer_assign(e, handle, deep);
        ni_pointer_get(e, handle)
    } else {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_d2c0,
            crate::nimain::object::clone_with_process(
                e,
                crate::word_as(file),
                crate::word_as(cloning)
            )
        )
        .into_ret()
        .ptr()
    };
    let mut skinned = false;
    // Virtual slot 0x1c of the model: the texture swap.
    let swap = e.vcall(model.addr(), 0x1c, &[]).u32();
    if swap != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_afe0,
            crate::forms::texture_swaps::apply(e, crate::word_as(swap), crate::word_as(copy))
        );
    }
    if !form.is_null() && e.vcall(form.addr(), 0xac, &[]).bool() {
        typed_call!(
            crate::forms::FAMILY,
            0x004b_7660,
            crate::forms::impact_records::swap_platform_language_textures(e, crate::word_as(copy))
        );
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_f240,
        crate::cell_refs::methods::bipedanim_add_addon_nodes(
            e,
            crate::word_as(file),
            crate::word_as(copy),
            crate::word_as(slot),
            crate::word_as(requester.addr())
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_8060,
        crate::cell_refs::scene_effects::tes_object_refr_add_master_particle_addon_nodes(
            e,
            crate::word_as(copy)
        )
    );
    let key: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_b220,
        crate::cell_refs::fields::bipedanim_read_extra_data_key(e)
    ))
    .ptr::<()>();
    let extra = typed_call!(
        crate::scene::FAMILY,
        0x00a5_bdd0,
        crate::scene::extra::get_extra_data(e, crate::word_as(copy), crate::word_as(key))
    )
    .into_ret()
    .ptr::<()>();
    let held = stack_alloc(e, 4);
    ni_pointer_new(e, held, extra);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_bfa0,
        crate::nimain::object_net::remove_all_extra_data(e, crate::word_as(copy))
    );
    if !ni_pointer_get(e, held).is_null() {
        let value = ni_pointer_get(e, held);
        let key: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_b220,
            crate::cell_refs::fields::bipedanim_read_extra_data_key(e)
        ))
        .ptr::<()>();
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_bc40,
            crate::nimain::object_net::add_extra_data(
                e,
                crate::word_as(copy),
                crate::word_as(key),
                crate::word_as(value)
            )
        );
        ni_pointer_assign(e, held, Ptr::NULL);
    }
    if !copy.is_null() {
        if typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(SKINNED_CLASS),
                crate::word_as(copy)
            )
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::culling::FAMILY,
                0x00b4_dec0,
                crate::culling::fade::set_lod_type(e, crate::word_as(copy), crate::word_as(7u32))
            );
        }
        // Seam (JIP's H10, `LoadWeaponSlotHook` at `0x4AF0DE` up to `0x4AF0F8`): words: the clone, the
        // form, the root override; an answer means the clone's rotation and translation were reset
        // (and JIP's inserted objects and lights put in) by the handler.
        if e.site(
            0x004a_f0de,
            &[copy.addr(), form.addr(), root_override.addr()],
        )
        .is_none()
        {
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(copy),
                    crate::word_as(ZERO_TRANSLATION)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(copy),
                    crate::word_as(IDENTITY_ROTATION)
                )
            );
        }
        if typed_call!(
            crate::animation::FAMILY,
            0x0049_10d0,
            crate::animation::anim_object::find_skinned_node(e, crate::word_as(copy))
        )
        .into_ret()
        .u8()
            != 0
        {
            skinned = true;
        }
        if skinned {
            let name = node_name(e, copy);
            e.call(LOG, &args![ADD_ON_SKINNED_FORMAT, name]);
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_e250,
                crate::cell_refs::biped_anim::biped_anim_attach_to_parent(
                    e,
                    crate::word_as(root),
                    crate::word_as(copy),
                    crate::word_as(file),
                    crate::word_as(Ptr::<()>::NULL),
                    crate::word_as(slot),
                    crate::word_as(0)
                )
            );
        }
        if !skinned && e.vcall(copy.addr(), 0x0c, &[]).u32() != 0 {
            let above = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(copy))
            )
            .into_ret()
            .ptr::<()>();
            if above.is_null() {
                let mut bone_node: Ptr = Ptr::NULL;
                if slot != 0xffff_ffff {
                    let bone_index = e.global::<u32>(SLOT_BONES + 4 * slot);
                    if bone_index != 0xffff_ffff {
                        let name = e.global::<u32>(BONE_NAMES + 4 * bone_index);
                        bone_node = typed_call!(
                            crate::dispatch::FAMILY,
                            0x004a_ae30,
                            crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                                e,
                                crate::word_as(root),
                                crate::word_as(Ptr::<()>::new(name))
                            )
                        )
                        .into_ret()
                        .ptr::<()>();
                    }
                }
                if !bone_node.is_null() {
                    e.vcall(bone_node.addr(), 0xdc, &args![copy, 1u32]);
                } else {
                    e.vcall(root.addr(), 0xdc, &args![copy, 1u32]);
                }
            }
        }
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(copy))
        );
    }
    ni_pointer_release(e, held);
    stack_free(e, held);
    ni_pointer_release(e, handle);
    stack_free(e, handle);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_d270,
        crate::cell_refs::operations::ni_cloning_process_destructor(
            e,
            crate::word_as(cloning.cast::<()>())
        )
    );
    stack_free(e, cloning);
    copy
}

// Typed from 004af360
/// `BipedAnim::GetSkinBipedObject` (Xbox PDB): the slot a geometry's skin
/// belongs to, or -1. Takes the lighting property (`property`, or
/// [`biped_anim_get_lighting_property`] when null); without one, or without
/// its bit 10, -1. Otherwise the geometry's name is compared (case
/// insensitively, by prefix) with the five skin part names: 0, 1 and 4 give
/// slot 2, 2 gives 3 and 3 gives 4; no match logs the name and gives 2.
pub fn biped_anim_get_skin_biped_object(e: &mut Engine, node: Ptr, property: Ptr) -> u32 {
    let mut property = property;
    if property.is_null() {
        property = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_f290,
            crate::cell_refs::methods::biped_anim_get_lighting_property(e, crate::word_as(node))
        )
        .into_ret()
        .ptr::<()>();
    }
    if property.is_null()
        || !typed_call!(
            crate::render::FAMILY,
            0x004a_2020,
            crate::render::passes::has_flag(e, crate::word_as(property), crate::word_as(10u32))
        )
        .into_ret()
        .bool()
    {
        return 0xffff_ffff;
    }
    let text = node_name(e, node);
    let mut result = 2;
    let mut index = 0;
    while index < 5 {
        if !text.is_null() {
            let part_name = e.global::<u32>(SKIN_PART_NAMES + 4 * index);
            let length = typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(part_name))
            )
            .into_ret()
            .u32();
            let part_name = e.global::<u32>(SKIN_PART_NAMES + 4 * index);
            if typed_call!(
                crate::crt::FAMILY,
                0x00ec_7ec0,
                crate::crt::string::strnicmp(
                    e,
                    crate::word_as(text),
                    crate::word_as(part_name),
                    crate::word_as(length)
                )
            )
            .into_ret()
            .u32()
                == 0
            {
                break;
            }
        }
        index += 1;
    }
    match index {
        0 | 1 | 4 => result = 2,
        2 => result = 3,
        3 => result = 4,
        _ => {
            let above = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
            )
            .into_ret()
            .ptr::<()>();
            let above_name = node_name(e, above);
            e.call(LOG, &args![BAD_SKIN_NAME_FORMAT, text, above_name]);
        }
    }
    result
}

// Typed from 004af490
/// `BipedAnim::AdjustSkinComplexion` (Xbox PDB): for a geometry `node` with a
/// lighting property and a skin slot, fetches the requester's NPC (its face
/// coordinates are read but not used further) and the race's body textures
/// for that slot (`GetBodyTexture`, with `flag` as the first person
/// argument). Missing race textures are logged. Otherwise the property gets
/// the textures: the base one in slot 0 of virtual method 0xfc (and a normal
/// map, from the base texture's path with `_n`, in slot 0 of method 0x100),
/// the second in slot 1 of method 0xfc, [`fn_004af8a0`] in slot 1 of method
/// 0x100, and its shader flag 10 is set.
pub fn biped_anim_adjust_skin_complexion(
    e: &mut Engine,
    this: Ptr<BipedAnim>,
    node: Ptr,
    flag: u8,
) {
    let property = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_f290,
        crate::cell_refs::methods::biped_anim_get_lighting_property(e, crate::word_as(node))
    )
    .into_ret()
    .ptr::<()>();
    if property.is_null() {
        return;
    }
    let skin = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_f360,
        crate::cell_refs::biped_anim::biped_anim_get_skin_biped_object(
            e,
            crate::word_as(node),
            crate::word_as(property)
        )
    )
    .into_ret()
    .u32();
    if skin == 0xffff_ffff {
        return;
    }
    let coords = stack_alloc(e, 0x80);
    e.call(
        VECTOR_CONSTRUCT,
        &args![coords, 0x20u32, 4u32, FACE_COORD_INIT, FACE_COORD_FREE],
    );
    let requester = e.get(this, BipedAnim::m_pRequester);
    let npc = requester_npc(e, requester);
    let base = stack_alloc(e, 4);
    ni_pointer_new(e, base, Ptr::NULL);
    let second = stack_alloc(e, 4);
    ni_pointer_new(e, second, Ptr::NULL);
    if !npc.is_null() {
        typed_call!(
            crate::forms::FAMILY,
            0x0060_3ad0,
            crate::forms::methods::tesnpc_get_face_coord(
                e,
                crate::word_as(npc),
                crate::word_as(coords)
            )
        );
    }
    let race = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_c110,
        crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(npc))
    )
    .into_ret()
    .u32();
    let first_person = (flag != 0) as u32;
    let found = e
        .call(
            GET_BODY_TEXTURE,
            &args![race, base, second, npc, skin, first_person],
        )
        .bool();
    if !npc.is_null() && !found {
        let race = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_c110,
            crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(npc))
        )
        .into_ret()
        .u32();
        let race_name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(
                e,
                crate::word_as(race.wrapping_add(0x18))
            )
        )
        .into_ret()
        .u32();
        let slot_name = e.global::<u32>(SLOT_NAMES.wrapping_add(skin.wrapping_mul(4)));
        let slot_text = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(slot_name)); words slot_name ; unused 1u32);
        let sex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x005f_0cc0, crate::forms::actor_base::get_sex(e, crate::word_as(npc)); words npc ; unused 0u32, slot_text)).u32();
        let sex_name = e.global::<u32>(SEX_NAMES.wrapping_add(sex.wrapping_mul(4)));
        let sex_text = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(sex_name)); words sex_name ; unused 0u32);
        e.call(
            LOG,
            &args![MISSING_RACE_TEXTURE_FORMAT, sex_text, slot_text, race_name],
        );
    } else {
        let texture = ni_pointer_get(e, base);
        e.vcall(property.addr(), 0xfc, &args![0u32, texture]);
        let texture = ni_pointer_get(e, base);
        let typed = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(
                e,
                crate::word_as(TEXTURE_CLASS),
                crate::word_as(texture)
            )
        )
        .into_ret()
        .ptr::<()>();
        let mut path_text: Ptr = Ptr::NULL;
        let mut mipmaps = 1u32;
        if !typed.is_null() {
            let hidden = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_f860,
                crate::cell_refs::fields::bipedanim_return_false(e, crate::word_as(typed))
            )
            .into_ret()
            .bool();
            mipmaps = if hidden { 0 } else { 1 };
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_f880,
                crate::cell_refs::lifecycle::bipedanim_set_field_43(e, crate::word_as(typed))
            );
            let field = typed_call!(
                crate::pathing::FAMILY,
                0x006a_9540,
                crate::pathing::search::at_34(e, crate::word_as(typed))
            )
            .into_ret()
            .u32();
            path_text = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b1b0,
                crate::dispatch::forward::modelloader_forward(e, crate::word_as(field))
            )
            .into_ret()
            .ptr::<()>();
        }
        let normal = stack_alloc(e, 0x104);
        typed_call!(
            crate::shader::FAMILY,
            0x00b4_f5e0,
            crate::shader::manager::modified_texture_filename(
                e,
                crate::word_as(normal),
                crate::word_as(path_text),
                crate::word_as(NORMAL_MAP_SUFFIX),
                crate::word_as(1u32)
            )
        );
        if e.mem.i8(normal.addr()) != 0 {
            let handle = stack_alloc(e, 4);
            ni_pointer_new(e, handle, Ptr::NULL);
            typed_call!(
                crate::shader::FAMILY,
                0x00b5_5840,
                crate::shader::manager::get_texture(
                    e,
                    crate::word_as(normal),
                    crate::word_as(mipmaps),
                    crate::word_as(handle),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
            if !ni_pointer_get(e, handle).is_null() {
                let loaded = ni_pointer_get(e, handle);
                e.vcall(property.addr(), 0x100, &args![0u32, loaded]);
            }
            ni_pointer_release(e, handle);
            stack_free(e, handle);
        }
        stack_free(e, normal);
        let texture = ni_pointer_get(e, second);
        e.vcall(property.addr(), 0xfc, &args![1u32, texture]);
        let owner_texture = e
            .inline_helper()
            .call(0x004a_f8a0, &engine_core::args![])
            .u32();
        e.vcall(property.addr(), 0x100, &args![1u32, owner_texture]);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_1130,
            crate::cell_refs::model_requests::bs_shader_property_set_flag(
                e,
                crate::word_as(property),
                crate::word_as(10u32),
                crate::word_as(1u32)
            )
        );
    }
    ni_pointer_release(e, second);
    stack_free(e, second);
    ni_pointer_release(e, base);
    stack_free(e, base);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(coords),
            crate::word_as(0x20u32),
            crate::word_as(4u32),
            crate::word_as(FACE_COORD_FREE)
        )
    );
    stack_free(e, coords);
}

// Typed from 004afc80
/// `NiTArray<NiPointer<NiAVObject>,NiTNewInterface<NiPointer<NiAVObject>>>::
/// Compact` (Xbox PDB): when the number of non-null elements (`+0xc`) differs
/// from the size (`+0xa`), moves the non-null elements to the front, then
/// reallocates the block to exactly that many elements (copying them
/// `NiPointer` by `NiPointer`) and releases the old block (`004b0220`). With
/// no elements, the block becomes null. The exception frame is not
/// translated.
pub fn fn_004afc80(e: &mut Engine, this: Ptr) {
    let block_at = this.addr().wrapping_add(4);
    let size_at = this.addr().wrapping_add(0x0a);
    let element_count_at = this.addr().wrapping_add(0x0c);
    if e.mem.u16(element_count_at) == e.mem.u16(size_at) {
        return;
    }
    if e.mem.u16(element_count_at) != 0 {
        let mut kept: u32 = 0;
        let mut index: u32 = 0;
        while index < e.mem.u16(size_at) as u32 {
            let base = e.mem.u32(block_at);
            let null_handle = stack_alloc(e, 4);
            ni_pointer_new(e, null_handle, Ptr::new(0));
            let slot = base.wrapping_add(index * 4);
            let present = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::env::FAMILY,
                0x0063_1820,
                crate::env::water_listener::first_words_differ(
                    e,
                    crate::word_as(slot),
                    crate::word_as(null_handle)
                )
            ))
            .bool();
            ni_pointer_release(e, null_handle);
            stack_free(e, null_handle);
            if present {
                let base = e.mem.u32(block_at);
                let target = base.wrapping_add((kept & 0xffff) * 4);
                let source = base.wrapping_add(index * 4);
                if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::env::FAMILY,
                    0x0063_1820,
                    crate::env::water_listener::first_words_differ(
                        e,
                        crate::word_as(target),
                        crate::word_as(source)
                    )
                ))
                .bool()
                {
                    typed_call!(
                        crate::ai::FAMILY,
                        0x006e_5cc0,
                        crate::ai::movement::ni_pointer_assign(
                            e,
                            crate::word_as(target),
                            crate::word_as(source)
                        )
                    );
                }
                kept = kept.wrapping_add(1);
            }
            index += 1;
        }
    }
    let old_block = e.mem.u32(block_at);
    let count = e.mem.u16(element_count_at);
    e.mem.set_u16(size_at, count);
    e.mem.set_u16(this.addr().wrapping_add(8), count);
    if count == 0 {
        e.mem.set_u32(block_at, 0);
    } else {
        let block = typed_call!(
            crate::cell_refs::FAMILY,
            0x005e_0ba0,
            crate::cell_refs::biped_anim::fn_005e0ba0(e, crate::word_as(count as u32))
        )
        .into_ret()
        .ptr::<()>();
        e.mem.set_u32(block_at, block.addr());
        let mut index: u32 = 0;
        while index < e.mem.u16(size_at) as u32 {
            let target = block.addr().wrapping_add(index * 4);
            let source = old_block.wrapping_add(index * 4);
            typed_call!(
                crate::ai::FAMILY,
                0x006e_5cc0,
                crate::ai::movement::ni_pointer_assign(
                    e,
                    crate::word_as(target),
                    crate::word_as(source)
                )
            );
            index += 1;
        }
    }
    e.call(FN_004B0220, &args![old_block]);
}

// Typed from 005e0ba0
/// `NiTNewInterface<NiPointer<NiAVObject>>::Allocate` (Xbox PDB): a block of
/// `count` `NiPointer`s. `operator new` gets `4 * count + 4` bytes (all ones
/// when that overflows); the block stores `count` at its start and its
/// elements are constructed after it (`__ehvec_ctor`). Returns the address of
/// the first element, or null when the allocation failed.
pub fn fn_005e0ba0(e: &mut Engine, count: u32) -> Ptr {
    let (bytes, overflow) = count.overflowing_mul(4);
    let bytes = if overflow { u32::MAX } else { bytes };
    let (total, carry) = bytes.overflowing_add(4);
    let total = if carry { u32::MAX } else { total };
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(total))
    )
    .into_ret()
    .u32();
    if block == 0 {
        return Ptr::new(0);
    }
    e.mem.set_u32(block, count);
    let first = block.wrapping_add(4);
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            first,
            4u32,
            count,
            NI_POINTER_ELEMENT_INIT,
            NI_POINTER_RELEASE
        ],
    );
    Ptr::new(first)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004a_ad00, biped_anim_init_root(Ptr<BipedAnim>, Ptr)),
        entry!(
            0x004a_b130,
            biped_anim_recursively_remove_all_decal_placement_vector_data_from_weapon_bone(
                Ptr<BipedAnim>,
                Ptr,
            )
        ),
        entry!(0x004a_b250, fn_004ab250(Ptr<BipedAnim>, Ptr, u32)),
        entry!(0x004a_b500, fn_004ab500(Ptr, u8) -> u32),
        entry!(0x004a_b750, fn_004ab750(Ptr<BipedAnim>, Ptr, u8)),
        entry!(0x004a_bad0, fn_004abad0(Ptr<BipedAnim>, Ptr, Ptr, u32)),
        entry!(0x004a_bd30, fn_004abd30(Ptr<BipedAnim>, u32, Ptr, u32)),
        entry!(
            0x004a_c130,
            biped_anim_queue_skin_texture(Ptr<BipedAnim>, Ptr, u32, u32, u32)
        ),
        entry!(0x004a_c1e0, biped_anim_load_biped_parts(Ptr<BipedAnim>, u8)),
        entry!(
            0x004a_d290,
            biped_anim_apply_skinned_objects(Ptr<BipedAnim>, Ptr, u32, u8, u8, Ptr) -> Ptr
        ),
        entry!(
            0x004a_d4a0,
            biped_anim_attach_skinned_object(Ptr<BipedAnim>, Ptr, Ptr, u32, u8, u8, Ptr) -> Ptr
        ),
        entry!(
            0x004a_de40,
            biped_anim_attach_to_skeleton(Ptr, Ptr, Ptr, u8)
        ),
        entry!(
            0x004a_e250,
            biped_anim_attach_to_parent(Ptr, Ptr, Ptr, Ptr<BipedAnim>, u32, u32)
        ),
        entry!(
            0x004a_eb20,
            biped_anim_attach_helmet(Ptr<BipedAnim>, Ptr, Ptr, u32)
        ),
        entry!(0x004a_eed0, biped_anim_load_and_attach_add_on(Ptr, Ptr, u32, Ptr, Ptr) -> Ptr),
        entry!(0x004a_f360, biped_anim_get_skin_biped_object(Ptr, Ptr) -> u32),
        entry!(
            0x004a_f490,
            biped_anim_adjust_skin_complexion(Ptr<BipedAnim>, Ptr, u8)
        ),
        entry!(0x004a_fc80, fn_004afc80(Ptr)),
        entry!(0x005e_0ba0, fn_005e0ba0(u32) -> Ptr),
    ]
}
