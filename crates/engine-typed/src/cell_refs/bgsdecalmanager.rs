use engine_core::prelude::*;
use engine_core::types::{NiPoint3, NiTPointerList};
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `BGSDecalManager` (Xbox PDB), 0x28 bytes. One instance (`pInstance`).
    pub struct BGSDecalManager: 0x28 {
        /// `spQueryTexture` (Xbox PDB): `NiPointer<BSRenderedTexture>`.
        0x00 spQueryTexture: Ptr,
        /// `bClearQueryTexture` (Xbox PDB).
        0x04 bClearQueryTexture: bool,
        /// `PendingSimpleDecalList` (Xbox PDB):
        /// `NiTPointerList<NiPointer<BSTempEffectSimpleDecal>>`.
        0x08 PendingSimpleDecalList: Inline<NiTPointerList>,
        /// `DecalEmitterList` (Xbox PDB): `NiTPointerList<BGSDecalEmitter*>`.
        0x14 DecalEmitterList: Inline<NiTPointerList>,
        /// `spQueryAccum` (Xbox PDB): `NiPointer<BSShaderAccumulator>`.
        0x20 spQueryAccum: Ptr,
        /// `spQueryCamera` (Xbox PDB): `NiPointer<NiCamera>`.
        0x24 spQueryCamera: Ptr,
    }
}

layout! {
    /// The decal description `AddDecal` is given (no type for it in the
    /// Xbox PDB dump; the size is just past the last field its constructor
    /// `fn_004a37b0` writes). The names describe what the code does with
    /// each field.
    pub struct DecalPlacement: 0x7c {
        /// The point the decal is placed at (a `NiPoint3`).
        0x00 origin: Inline<NiPoint3>,
        /// The direction of the decal (a `NiPoint3`; the projected path
        /// normalizes it).
        0x0C direction: Inline<NiPoint3>,
        /// A third `NiPoint3`, set to the same default as the other two.
        0x18 third_vector: Inline<NiPoint3>,
        /// An object whose virtual at `+0x1d0` returns the node a type 2
        /// decal is projected onto.
        0x24 source_object: Ptr,
        /// The object (scene graph node) the decal is placed on.
        0x28 target: Ptr,
        /// A second node: `AddProjectedDecalRecurse` looks in its children
        /// for the first geometry.
        0x2C second_node: Ptr,
        /// An object whose sub-object at `+0x30` is asked (virtual `+0x90`)
        /// for the node the projected decal goes on.
        0x30 owner_object: Ptr,
        /// `AddProjectedDecalRecurse` counts it down while it is positive
        /// and reports "keep going" while it is negative.
        0x34 skip_count: i32,
        /// A size; the larger of this and `size_b` is the decal's reach.
        0x38 size_a: f32,
        /// The other size.
        0x3C size_b: f32,
        /// A float passed to the projected decal constructor.
        0x40 value_40: f32,
        /// A float passed to the projected decal constructor.
        0x44 value_44: f32,
        /// An object passed to the decal caster (texture set lookup);
        /// when non-null the new decal is also queued on the pending list.
        0x48 object_48: Ptr,
        /// A float the emitter fills.
        0x4C value_4c: f32,
        /// The node the skinned decals are attached to (created on first
        /// use).
        0x50 skin_node: Ptr,
        /// A float the emitter fills.
        0x54 value_54: f32,
        /// A float the emitter fills.
        0x58 value_58: f32,
        /// A float the reach test divides by; the test only runs when it
        /// is positive.
        0x5C value_5c: f32,
        /// A colour (a `NiPoint3`).
        0x60 colour: Inline<NiPoint3>,
        /// A word passed to the projected decal constructor.
        0x6C value_6c: u32,
        /// A byte the emitter fills.
        0x70 flag_70: u8,
        /// Set by `AddDecal` for type 4 before it adds the geometry decal.
        0x71 flag_71: u8,
        /// When set (and the occlusion setting is on) the new decal gets
        /// an occlusion query.
        0x72 occlusion_query_wanted: u8,
        /// A byte the emitter fills.
        0x73 flag_73: u8,
        /// A byte the emitter fills.
        0x74 flag_74: u8,
        /// A byte the emitter fills.
        0x75 flag_75: u8,
        /// A byte the emitter fills.
        0x76 flag_76: u8,
        /// When set, type 1 skips its distance limit.
        0x77 skip_distance_limit: u8,
    }
}

layout! {
    /// `BGSDecalEmitter` (Xbox PDB), 0x10 bytes.
    pub struct BGSDecalEmitter: 0x10 {
        /// `iDecalsToEmit` (Xbox PDB).
        0x00 iDecalsToEmit: i32,
        /// `bFinished` (Xbox PDB).
        0x04 bFinished: bool,
        /// `pDecalImpactData` (Xbox PDB): `BGSImpactData*`.
        0x08 pDecalImpactData: Ptr,
        /// `spParticleData` (Xbox PDB): `NiPointer<BSTempEffectParticle>`.
        0x0C spParticleData: Ptr,
    }
}

// `BSTempEffectSimpleDecal` fields (Xbox PDB names, PC offsets).
/// `bFinished`.
const DECAL_FINISHED: u32 = 0x18;
/// `bFinalize`.
const DECAL_FINALIZE: u32 = 0x19;
/// `bOcclusionQuery`.
const DECAL_QUERY_PENDING: u32 = 0x1a;
/// `bClearQueryTexture`.
const DECAL_CLEAR_QUERY_TEXTURE: u32 = 0x1b;
/// `pOcclusionQuery`.
const DECAL_QUERY: u32 = 0x1c;
/// `iCurrentOcclusionResult`.
const DECAL_QUERY_RESULT: u32 = 0x24;
/// Size of a `BSTempEffectSimpleDecal`.
const DECAL_SIZE: u32 = 0x144;
/// Slot of the decal's virtual that places it (`Initialize`, Xbox PDB).
const DECAL_VSLOT_INITIALIZE: u32 = 0x8c;
/// Advances an `NiTPointerList` iterator (`this` = the list, then the
/// address of the node pointer) and returns the address of the item slot
/// it left.
const LIST_ADVANCE: u32 = 0x0057_cbe0;
/// Appends an item (the address of the item slot) to the list.
const LIST_ADD_TAIL: u32 = 0x0057_c590;
/// Adds an item (the address of the item slot) at the head of the list.
const LIST_ADD_HEAD: u32 = 0x0076_b660;
/// Removes the node an iterator points at from the emitter list (`this` =
/// the list, then the address of the node pointer).
const EMITTER_LIST_REMOVE: u32 = 0x0049_f590;
/// Removes the node an iterator points at from the pending-decal list
/// (`this` = the list, then the address of a result slot, then the address
/// of the node pointer). Later in this unit.
const PENDING_LIST_REMOVE: u32 = 0x004a_4500;
/// Whether the list holds the item (`this` = the list, then the address
/// of the item, then 0).
const LIST_CONTAINS: u32 = 0x0049_c680;
/// Empties the list.
const LIST_REMOVE_ALL: u32 = 0x004e_d900;
/// Constructs an empty `NiTPointerList`.
const LIST_CONSTRUCTOR: u32 = 0x0048_f200;
/// `NiPointer` release (`this` = the pointer slot).
const NI_POINTER_RELEASE: u32 = 0x0045_cec0;
/// `NiPointer` assign (`this` = the slot, then the new pointer).
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// `NiPointer` constructor (`this` = the slot, then the pointer).
const NI_POINTER_INIT: u32 = 0x0063_3c90;
/// Allocator (cdecl, size).
const ALLOCATE: u32 = 0x0040_1000;
/// Allocator for the decal temp effect (cdecl, size).
const ALLOCATE_OBJECT: u32 = 0x00aa_13e0;
/// Returns the pointer to a setting's value (`this` = the setting).
const SETTING_VALUE_POINTER: u32 = 0x0040_8d60;
/// The same for an integer setting.
const SETTING_INT_POINTER: u32 = 0x0043_d4d0;
/// A float setting's value, returned in `ST0` (`this` = the setting).
const SETTING_FLOAT_VALUE: u32 = 0x0045_0410;
/// Log line (cdecl `printf`-style: format, arguments).
const LOG: u32 = 0x005b_5e40;
/// `sprintf_s`-style formatter (cdecl: buffer, size, format, arguments).
const FORMAT: u32 = 0x0040_6d00;
/// `strncmp` (cdecl).
const STRNCMP: u32 = 0x00ec_8a19;
/// `QueryPerformanceFrequency` import slot.
const QUERY_PERFORMANCE_FREQUENCY: u32 = 0x00fd_f0a4;
/// `QueryPerformanceCounter` import slot.
const QUERY_PERFORMANCE_COUNTER: u32 = 0x00fd_f0a0;
/// `NiPoint3::NiPoint3(x, y, z)` as the compiler emitted it a second
/// time, used for the zero point.
const POINT3_CONSTRUCTOR_ZERO: u32 = 0x0043_d410;
/// `sin` and `cos` of an angle (cdecl: angle, address of sin, address of
/// cos).
const SIN_COS: u32 = 0x0041_69a0;
/// Scales the vector in place by a float (`this`, scalar).
const POINT3_SCALE_IN_PLACE: u32 = 0x0043_9180;
/// `NiPoint3 + NiPoint3` (`this`, result, other): returns the result.
const POINT3_ADD: u32 = 0x0043_9e90;
/// `NiPoint3 - NiPoint3` (`this`, result, other): returns the result.
const POINT3_SUBTRACT: u32 = 0x0043_9ef0;
/// `NiPoint3 * float` (`this`, result, scalar): returns the result.
const POINT3_MULTIPLY: u32 = 0x0045_bb20;
/// The length of the vector at `this`, in `ST0`.
const POINT3_LENGTH: u32 = 0x0045_7990;
/// `NiMatrix3::operator*` (Xbox PDB `operatorP`; `this`, result, other):
/// returns the result.
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
/// Reads column `index` of a `NiMatrix3` into the vector (`this`, index,
/// vector).
const MATRIX_GET_COLUMN: u32 = 0x0047_6930;
/// Writes column `index` of a `NiMatrix3` from the vector (`this`,
/// index, vector).
const MATRIX_SET_COLUMN: u32 = 0x0047_69c0;
/// `BSUtilities::GetRotationZToVector` (Xbox PDB name; cdecl: matrix, then
/// the vector by value).
const ROTATION_Z_TO_VECTOR: u32 = 0x00c4_b600;
/// The camera's world direction (`this` = camera, result): returns it.
const CAMERA_DIRECTION: u32 = 0x0045_bba0;
/// Sets the camera's translation (`this`, vector).
const SET_TRANSLATE: u32 = 0x0044_0460;
/// Sets the camera's rotation (`this`, matrix).
const SET_ROTATE: u32 = 0x0043_fa80;
/// `NiCamera::SetViewFrustum` (Xbox PDB name; `this`, frustum).
const SET_VIEW_FRUSTUM: u32 = 0x00a6_faf0;
/// `NiFrustum::NiFrustum` (Xbox PDB name; `this`, one argument).
const FRUSTUM_CONSTRUCTOR: u32 = 0x00a7_1b70;
/// A call on the camera taking the address of a zeroed 12-byte object.
const UPDATE_WITH_ZERO: u32 = 0x00a5_9c60;
/// `NiColorA` constructor (`this`, r, g, b, a): returns `this`.
const COLOR_CONSTRUCTOR: u32 = 0x0041_4430;
/// Creates a debug line object (cdecl: start, start colour, end, end
/// colour, 1): returns the object.
const MAKE_DEBUG_LINE: u32 = 0x004b_3890;
/// `TES::AddTempDebugObject` (Xbox PDB name; `this`, object, seconds).
const ADD_TEMP_DEBUG_OBJECT: u32 = 0x0045_8e20;
/// The global `TES` object.
const TES_OBJECT: u32 = 0x011d_ea10;
/// A global object whose virtual at [`CAMERA_POSITION_SLOT`] returns the
/// address of the player's camera position (a `NiPoint3`).
const CAMERA_POSITION_OWNER: u32 = 0x011d_ea3c;
/// Slot of that virtual.
const CAMERA_POSITION_SLOT: u32 = 0x1f4;
/// The name holder of a node (`this` = the node).
const NODE_NAME_HOLDER: u32 = 0x0041_3f40;
/// The text of a name holder.
const NAME_TEXT: u32 = 0x0043_b1b0;
/// `BSTempEffectSimpleDecal::CreateDebugBox` (Xbox PDB name; `this`,
/// colour, solid flag).
const CREATE_DEBUG_BOX: u32 = 0x0068_dea0;
/// `BSTempEffectSimpleDecal::FinalizeGeometry` (Xbox PDB name).
const FINALIZE_GEOMETRY: u32 = 0x0068_be90;
/// Whether the decal's occlusion query has finished.
const QUERY_FINISHED: u32 = 0x0068_de30;
/// `BSTempEffectSimpleDecal` constructor (`this`, geometry node, lifetime,
/// placement).
const DECAL_CONSTRUCTOR: u32 = 0x0068_ad20;
/// Returns the global object `0x011f4748`.
const GET_GLOBAL_OBJECT: u32 = 0x0043_c4b0;
/// Creates the query texture (`this` = the texture manager, 5 arguments).
const CREATE_QUERY_TEXTURE: u32 = 0x00b6_e110;
/// `BSRenderedTexture::StopOffscreen` (Xbox PDB name; `this` = texture).
const STOP_OFFSCREEN: u32 = 0x00b6_b260;
/// Starts rendering to a target (cdecl: target index, the value
/// `StopOffscreen` returned).
const START_OFFSCREEN: u32 = 0x00b6_b8d0;
/// `BSOcclusionQuery` constructor.
const QUERY_CONSTRUCTOR: u32 = 0x00c4_ecf0;
/// `BSOcclusionQuery::Begin`.
const QUERY_BEGIN: u32 = 0x00c4_ed70;
/// `BSOcclusionQuery::End` (Xbox PDB name).
const QUERY_END: u32 = 0x00c4_edb0;
/// `BSShaderUtil::AccumulateScene` (Xbox PDB name; cdecl: camera, node,
/// culling process).
const ACCUMULATE_SCENE: u32 = 0x00b6_bee0;
/// Renders the accumulated scene (cdecl: camera, accumulator, 0).
const RENDER_ACCUMULATED: u32 = 0x00b6_c0d0;
/// Ends the offscreen render.
const END_OFFSCREEN: u32 = 0x00b6_b790;
/// The accumulator's mode (cdecl, one argument).
const ACCUMULATOR_MODE: u32 = 0x0045_0b80;
/// The radius of a `NiBound` (`this` = bound), in `ST0`.
const BOUND_RADIUS: u32 = 0x0084_d030;
/// The scale of a node (`this` = the node), in `ST0`.
const TARGET_SCALE: u32 = 0x008d_01e0;
/// The rotation angle of a decal, in `ST0`.
const DECAL_ROTATION: u32 = 0x004e_3d00;
/// The width of a decal (`+0x118`), in `ST0`.
const DECAL_WIDTH_GETTER: u32 = 0x0050_7b20;
/// `max(a, b)` for floats (cdecl; ties and unordered give `b`), in `ST0`.
const FLOAT_MAX: u32 = 0x0040_4010;
/// Creates the decal caster (cdecl: radius, 1): returns the caster.
const DECAL_CASTER_CREATE: u32 = 0x0062_2a70;
/// Casts a probe (`this` = the decal caster, start, end, radius): returns
/// the number of hits.
const DECAL_CASTER_CAST: u32 = 0x0062_2f80;
/// The object hit by hit `index` (`this` = the decal caster, index).
const DECAL_CASTER_HIT_OBJECT: u32 = 0x0062_3290;
/// Copies hit `index`'s position and normal out (`this` = the decal
/// caster, index, position, normal).
const DECAL_CASTER_HIT_DATA: u32 = 0x0062_3370;
/// Sets the decal caster's texture set (`this`, set).
const DECAL_CASTER_SET_TEXTURE_SET: u32 = 0x0062_31a0;
/// The texture set of an object (`this` = the object).
const OBJECT_TEXTURE_SET: u32 = 0x0045_43c0;
/// `TESObjectREFR::FindReferenceFor3D` (cdecl, one argument).
const FIND_REFERENCE_FOR_3D: u32 = 0x0056_f930;
/// `NiNode::GetChildCount` (`this` = the node or list).
const CHILD_COUNT: u32 = 0x0043_b480;
/// `NiNode::GetAt` (`this`, index).
const CHILD_AT: u32 = 0x0043_b4a0;
/// Profiling scope constructor (`this` = 4-byte guard; 7, 1, file name,
/// line).
const SCOPE_BEGIN: u32 = 0x0040_4eb0;
/// Profiling scope destructor.
const SCOPE_END: u32 = 0x0040_4ee0;
/// Whether the emitter has finished.
const EMITTER_FINISHED: u32 = 0x004f_1540;
/// Whether an entry of a bound list is the end marker.
const BOUND_IS_END: u32 = 0x004a_4460;
/// Whether the node is a model node (cdecl: the filter object, the node).
const IS_MODEL_NODE: u32 = 0x0043_b300;
/// Whether the node is hidden (`this` = the node).
const NODE_IS_HIDDEN: u32 = 0x0045_6610;
/// The model data of a node (`this` = the node).
const NODE_MODEL_DATA: u32 = 0x0050_d100;
/// The model object of model data (`this` = the data).
const MODEL_DATA_OBJECT: u32 = 0x0043_b230;
/// The geometry list of a node (`this` = the node).
const NODE_GEOMETRY_LIST: u32 = 0x0096_11e0;
/// Whether the geometry is accepted (cdecl: the filter, the geometry).
const GEOMETRY_ACCEPTED: u32 = 0x0045_bad0;
/// The form type of a form (`this` = the form): the byte at `+4`.
const FORM_TYPE: u32 = 0x0040_1170;

// ---------------------------------------------------------------------
// Callees of `AddProjectedDecalRecurse` and the emitter update

/// The value pointer of a float setting (`this` = the setting): `this + 4`,
/// or the address of a zeroed float when `this` is null.
const SETTING_FLOAT_POINTER: u32 = 0x0040_3e20;
/// `NiAVObject::GetProperty` (Xbox PDB name; `this` = the object, then the
/// property type).
const GET_PROPERTY: u32 = 0x00a5_9d30;
/// The dword at `+0xc0` of a geometry (`this` = the geometry).
const GEOMETRY_DATA: u32 = 0x0040_30b0;
/// The first word of the `NiPointer` at `+0xbc` of an object (`this` = the
/// object).
const OBJECT_LINK: u32 = 0x0043_fad0;
/// The dword at `+0x18` of an object (`this` = the object): the child list
/// the projected decal looks in.
const OBJECT_CHILD_LIST: u32 = 0x0096_11e0;
/// `BGSDecalNode::BGSDecalNode` (Xbox PDB name; `this` = the memory, then
/// the list, then 1).
const DECAL_NODE_CONSTRUCTOR: u32 = 0x004e_e120;
/// The number of decals on a decal node (`this` = the node).
const DECAL_NODE_COUNT: u32 = 0x0045_3470;
/// Constructor of the 0x64-byte temp effect the skinned decals use (Xbox
/// PDB `BSTempEffectGeometryDecal`, size 0x64): `this` = the memory, then
/// 13 words (the placement's `+0x48`, the lifetime, the placement, the
/// node, the origin, the direction, two floats and the placement's `+0x6c`).
const GEOMETRY_DECAL_CONSTRUCTOR: u32 = 0x0068_3900;
/// The dword at `+0x5c` of a temp effect (`this` = the effect).
const TEMP_EFFECT_COUNT: u32 = 0x0059_e300;
/// `NiNode` constructor (`this` = the 0xac bytes of memory, then 0).
const NODE_CONSTRUCTOR: u32 = 0x00a5_ecb0;
/// Sets a value on the new skin node (`this` = the node, then the value
/// `fn_004a2c60` returns).
const NODE_SET_VALUE: u32 = 0x00a5_b950;
/// Takes the temp effect (`this` = the dword at `+0xac` of the decal node,
/// then the address of a `NiPointer` holding the effect).
const NODE_ATTACH_EFFECT: u32 = 0x0063_1540;
/// `ProcessLists::AddTempEffect` (Xbox PDB name; `this` = [`PROCESS_LISTS`],
/// then the effect).
const ADD_TEMP_EFFECT: u32 = 0x0097_3fd0;
/// The global `ProcessLists` object.
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// The filter `IS_MODEL_NODE` tests the node the owner object returns
/// against.
const OWNER_NODE_FILTER: u32 = 0x011f_444c;
/// Integer setting: the maximum of skinned decals per frame.
const SETTING_MAX_SKINNED_DECALS_PER_FRAME: u32 = 0x011c_5858;
/// Integer setting: the number of decals a decal node takes.
const SETTING_MAX_DECALS_PER_NODE: u32 = 0x011c_589c;
/// The counter of skinned decals this frame.
const SKINNED_DECALS_THIS_FRAME: u32 = 0x011c_57e8;
/// Node-name prefixes `AddProjectedDecalRecurse` never puts a decal on, in
/// the order it tests them: (address of the text, length compared).
const PROJECTED_SKIPPED_NAME_PREFIXES: [(u32, u32); 5] = [
    (0x0101_e47c, 5), // "Decal"
    (0x0101_e474, 7), // "FaceGen"
    (0x0101_e460, 5), // "Bip01"
    (0x0101_e468, 9), // "BSFaceGen"
    (0x0101_e520, 4), // "Hair"
];
const TEXT_SKINNED_FRAME_LIMIT: u32 = 0x0101_e528;
const TEXT_SKINNED_FRAME_COUNT: u32 = 0x0101_e4f4;
const TEXT_PLACING_SKIN_DECAL: u32 = 0x0101_e4d4;

/// `MenuConsole::Instance` (Xbox PDB name; cdecl, one argument).
const MENU_CONSOLE_INSTANCE: u32 = 0x0071_b160;
/// Whether the console's byte at `+0x38` is positive (`this` = the
/// console).
const MENU_CONSOLE_ACTIVE: u32 = 0x004a_4020;
/// Whether the game state forbids new decals (no parameters).
const DECALS_BLOCKED: u32 = 0x004a_4040;
/// The first word of the `NiPointer` at `+0x18` (`this` = the object).
const EFFECT_NODE: u32 = 0x0049_0e40;
/// The float at `+0x10` (`this` = the effect), in `ST0`.
const EFFECT_END_TIME: u32 = 0x0062_1b00;
/// The float at `+8` (`this` = the effect), in `ST0`.
const EFFECT_TIME: u32 = 0x0048_8d50;
/// The address of the rotation matrix at `+0x34` of a node (`this` = the
/// node).
const NODE_ROTATION: u32 = 0x006a_9540;
/// The address of the world translation at `+0x58` of a node (`this` = the
/// node).
const NODE_WORLD_TRANSLATION: u32 = 0x0043_c490;
/// `RandomFloat` (Xbox PDB name; cdecl: lowest, highest), in `ST0`.
const RANDOM_FLOAT: u32 = 0x0047_6b70;
/// The lower size bound of the emitter's impact data (`this` = the data),
/// in `ST0`.
const IMPACT_SIZE_MINIMUM: u32 = 0x004a_40a0;
/// The upper size bound of the emitter's impact data, in `ST0`.
const IMPACT_SIZE_MAXIMUM: u32 = 0x004a_40c0;
/// Sets a flag word on the decal caster (`this` = the caster, 0).
const DECAL_CASTER_SET_FLAG: u32 = 0x0062_33c0;
/// Constructs the ray cast command (an `hkpWorldRayCastCommand` on Xbox).
const RAY_COMMAND_CONSTRUCTOR: u32 = 0x004a_3c20;
/// Stores the filter word in the command's input (`this`, filter).
const RAY_COMMAND_SET_FILTER: u32 = 0x004a_3f70;
/// Stores the start of the ray (`this`, address of a `NiPoint3`).
const RAY_COMMAND_SET_FROM: u32 = 0x004a_3da0;
/// Stores the end of the ray (`this`, address of a `NiPoint3`).
const RAY_COMMAND_SET_TO: u32 = 0x004a_3eb0;
/// Stores the result collector (`this`, collector).
const RAY_COMMAND_SET_RESULTS: u32 = 0x004a_3fb0;
/// Stores a dword (`this` = the address, then the value): returns `this`.
const STORE_WORD: u32 = 0x008c_71b0;
/// The collector of a command (`this` = the command): `+0xa8`.
const COMMAND_COLLECTOR: u32 = 0x008c_dd90;
/// The hit array of a collector (`this` = the collector): `+0x10`.
const COLLECTOR_HITS: u32 = 0x0046_0140;
/// Entry `index` of the hit array (`this` = the array, then the index):
/// `[this] + index * 0x60`.
const HITS_ENTRY: u32 = 0x004a_46b0;
/// The count of the item list at `+0x14` of a collidable's owner (`this` =
/// the owner).
const OWNER_LIST_COUNT: u32 = 0x0043_b540;
/// Looks something up from a count and a layer (`this` = the count, then
/// the layer).
const LAYER_LOOKUP: u32 = 0x00c8_4f10;
/// The dword at `+0x48` (`this` = the emitter's impact data).
const IMPACT_DATA_OBJECT: u32 = 0x0067_33e0;
/// Finds the object at a point (`this` = the `TES` object, then the address
/// of a `NiPoint3`).
const TES_OBJECT_AT_POINT: u32 = 0x0045_7620;
/// `bhkUtilFunctions::GetNiAVObject` (Xbox PDB name; cdecl, one argument).
const GET_NI_AV_OBJECT: u32 = 0x00c7_fa90;
/// The cell at a point (`this` = the `TES` object, then the point by value).
const TES_CELL_AT_POINT: u32 = 0x0045_19d0;
/// Adds the decal placement (`this` = the cell, then the placement, 1, 0).
const ADD_PLACEMENT: u32 = 0x004a_3fe0;
/// Float getters of the emitter's impact data (`this` = the data), in
/// `ST0`.
const IMPACT_FLOAT_4C: u32 = 0x004a_41c0;
const IMPACT_FLOAT_54: u32 = 0x004a_40e0;
const IMPACT_FLOAT_58: u32 = 0x009a_9350;
const IMPACT_FLOAT_5C: u32 = 0x0059_8040;
/// The decal's scale (`this` = the data), in `ST0`.
const IMPACT_SCALE: u32 = 0x004a_4240;
/// Byte getters of the impact data (`this` = the data).
const IMPACT_BYTE_73: u32 = 0x004a_4100;
const IMPACT_BYTE_74: u32 = 0x004a_4180;
const IMPACT_BYTE_75: u32 = 0x004a_4140;
const IMPACT_BYTE_76: u32 = 0x004a_41e0;
/// The packed colour of the impact data (`this` = the data).
const IMPACT_COLOUR: u32 = 0x004a_4220;
/// Float to float helper (cdecl, one argument), in `ST0`.
const ROUND_HELPER: u32 = 0x0040_6cc0;
/// `_ftol2` (the value as a leading `f64`).
const FTOL2: u32 = 0x00ec_62c0;
/// The `NiPoint3` the placement constructor copies three times.
const DEFAULT_POINT: u32 = 0x011f_426c;
/// Floats the placement constructor copies: `+0x54`, `+0x58`, `+0x5c`.
const PLACEMENT_DEFAULT_54: u32 = 0x0101_e570;
const PLACEMENT_DEFAULT_58: u32 = 0x0101_e580;
const PLACEMENT_DEFAULT_5C: u32 = 0x0101_e57c;
/// 48.0 (float): the emitter placement's `value_40`.
const EMITTER_VALUE_40: u32 = 0x0101_e574;
/// 4.0 (float): the highest value the emitter's random byte draws.
const EMITTER_RANDOM_MAXIMUM: u32 = 0x0101_e570;
/// -20.0 and 20.0 (floats): the random offset of the ray end.
const RAY_JITTER_MINIMUM: u32 = 0x0101_e578;
const RAY_JITTER_MAXIMUM: u32 = 0x0101_7868;
/// 255.0 (double).
const COLOUR_SCALE: u32 = 0x0101_e568;
/// Float setting: the ray length of the emitter.
const SETTING_RAY_LENGTH: u32 = 0x011c_5818;
/// Float setting: the ray end's drop per unit of effect progress.
const SETTING_RAY_DROP: u32 = 0x011c_584c;
/// Integer setting: when positive the emitter draws its ray.
const SETTING_DRAW_RAY: u32 = 0x011c_5868;
/// `iDecalDebugFlags` (Xbox PDB static): bit 0 wireframe box, bit 1 solid
/// alpha box, bit 2 occlusion query camera direction, bit 4 display
/// failed.
const DECAL_DEBUG_FLAGS: u32 = 0x011c_57f4;
/// The counter printed by "Placing Simple Decal #%d" (the Xbox PDB static
/// `iDecalCount`, matched by use).
const DECAL_COUNT: u32 = 0x011c_57ec;
/// `iDecalsThisFrame` (Xbox PDB static, matched by use).
const DECALS_THIS_FRAME: u32 = 0x011c_57e4;
/// `iSkinnedDecalCount` (Xbox PDB static, matched by use).
const SKINNED_DECAL_COUNT: u32 = 0x011c_57f0;
/// `pDecalCaster` (Xbox PDB static).
const DECAL_CASTER: u32 = 0x011c_57e0;
/// A setting whose byte switches the `DECAL:` log lines on (probably
/// `bDebugDecals`).
const SETTING_DEBUG_LOG: u32 = 0x011c_5904;
/// A setting whose byte switches the timing of type 1 on (probably
/// `bProfileDecals`).
const SETTING_PROFILE: u32 = 0x011c_5884;
/// A setting whose byte enables the geometry decals (probably `bDecals`).
const SETTING_DECALS: u32 = 0x011c_5834;
/// A setting whose byte enables the projected decals (probably
/// `bSkinnedDecals`).
const SETTING_SKINNED_DECALS: u32 = 0x011c_58bc;
/// A setting whose byte enables the occlusion query (probably
/// `bDecalOcclusionQuery`).
const SETTING_OCCLUSION_QUERY: u32 = 0x011c_58a8;
/// Integer setting: the maximum of non-skinned decals per frame (probably
/// `iMaxDecalsPerFrame`).
const SETTING_MAX_DECALS_PER_FRAME: u32 = 0x011c_5890;
/// Integer setting: the maximum number of skinned decals (probably
/// `iMaxSkinDecals`).
const SETTING_MAX_SKIN_DECALS: u32 = 0x011c_58e4;
/// Float setting: the decal lifetime (probably `fDecalLifetime`).
const SETTING_DECAL_LIFETIME: u32 = 0x011c_5874;
/// The filter object `GEOMETRY_ACCEPTED` tests against.
const GEOMETRY_FILTER: u32 = 0x011c_7d34;
/// The object `IS_MODEL_NODE` tests against.
const MODEL_FILTER: u32 = 0x011f_4a20;
/// A global `NiPoint3` the fallback probe of type 2 is aimed along
/// (negated).
const FALLBACK_VECTOR: u32 = 0x011a_9484;
/// The flag bit `fn_004a19d0` tests.
const FLAG_HIDDEN: u32 = 0x400;
/// 0.25 (float): the alpha of the translucent debug box.
const DEBUG_BOX_ALPHA: u32 = 0x0101_622c;
/// 2.0 (double).
const TWO: u32 = 0x0101_1590;
/// 50.0 (double): the margin added to the decal depth for the far plane.
const FAR_MARGIN: u32 = 0x0101_e2c0;
/// 0.1 (float): the near plane.
const NEAR_PLANE: u32 = 0x0101_e2bc;
/// 50.0 (float): the factor the decal direction is scaled by.
const DIRECTION_SCALE: u32 = 0x0101_b268;
/// 30.0 (float): seconds the debug line stays.
const DEBUG_LINE_SECONDS: u32 = 0x0101_8f5c;
/// 0.0 (double).
const ZERO: u32 = 0x0101_2060;
/// 1000.0 (double) and 1e-6 (double): the tick scale defaults.
const THOUSAND: u32 = 0x0101_7b70;
const MICROSECOND: u32 = 0x0101_e3d0;
/// 80.0 and 32.0 (floats): the decal caster's probe length and radius.
const PROBE_LENGTH: u32 = 0x0101_e33c;
const PROBE_RADIUS: u32 = 0x0101_e340;
/// 2.0 (float): the length of the fallback probe's shift.
const FALLBACK_SCALE: u32 = 0x0101_62c0;
/// Text constants.
const TEXT_QUERY_FAILED: u32 = 0x0101_e19c;
const TEXT_QUERY_SUCCEEDED: u32 = 0x0101_e1c8;
const TEXT_PLACING: u32 = 0x0101_e174;
const TEXT_ISSUING: u32 = 0x0101_e298;
const TEXT_ORIGIN: u32 = 0x0101_e274;
const TEXT_DIRECTION: u32 = 0x0101_e24c;
const TEXT_FRUSTUM: u32 = 0x0101_e1f8;
const TEXT_INSTANTIATED: u32 = 0x0101_e3a8;
const TEXT_TICKS: u32 = 0x0101_e370;
const TEXT_SKIN_LIMIT: u32 = 0x0101_e344;
const TEXT_FRAME_COUNT: u32 = 0x0101_e420;
const TEXT_FRAME_LIMIT: u32 = 0x0101_e490;
const TEXT_SOURCE_FILE: u32 = 0x0101_e3d8;
/// Node-name prefixes `AddGeometryDecalRecurse` never puts a decal on:
/// (address of the text, length compared).
const SKIPPED_NAME_PREFIXES: [(u32, u32); 6] = [
    (0x0101_e484, 10), // "Decal Node"
    (0x0101_e47c, 5),  // "Decal"
    (0x0101_e474, 7),  // "FaceGen"
    (0x0101_e468, 9),  // "BSFaceGen"
    (0x0101_e460, 5),  // "Bip01"
    (0x0101_e450, 15), // "Debug Decal Box"
];
/// Source line passed to the profiling scope of `AddDecal`.
const ADD_DECAL_SOURCE_LINE: u32 = 0x1b8;

// ---------------------------------------------------------------------
// Helpers

/// The byte a setting object's value pointer points at.
fn setting_flag(e: &mut Engine, setting: u32) -> bool {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.u8(value) != 0
}

/// The integer a setting object's value pointer points at.
fn setting_int(e: &mut Engine, setting: u32) -> i32 {
    let value = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    e.mem.i32(value)
}

/// Copies `words` dwords.
fn copy_words(e: &mut Engine, to: u32, from: u32, words: u32) {
    for i in 0..words {
        let value = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, value);
    }
}

/// `printf`-style log call whose arguments are floats passed as `double`s.
fn log_floats(e: &mut Engine, format: u32, values: &[f32]) {
    let mut words = vec![format];
    for value in values {
        (*value as f64).put(&mut words);
    }
    e.call(LOG, &words);
}

/// The name text of a decal's target node, as the log lines print it.
fn target_name(e: &mut Engine, decal: Ptr) -> u32 {
    let node = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0330,
        crate::cell_refs::methods::ni_pointer_address_of_decal_target_node(
            e,
            crate::word_as(decal)
        )
    )
    .into_ret()
    .u32();
    let holder = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(node))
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

/// Copies the player camera's position (the `NiPoint3` the camera object's
/// virtual at `+0x1f4` returns) to `to`.
fn load_camera_position(e: &mut Engine, to: u32) {
    let owner = e.global::<u32>(CAMERA_POSITION_OWNER);
    let source = e.vcall(owner, CAMERA_POSITION_SLOT, &args![]).u32();
    copy_words(e, to, source, 3);
}

// Typed from 004a0030
// ---------------------------------------------------------------------
// Translations

/// `BGSDecalManager::UpdateSimpleDecals` (Xbox PDB): for every decal on the
/// pending list, issues its occlusion query if one is wanted, places it
/// (or marks it finished when the query failed) and removes it from the
/// list. Logs when the debug setting is on and draws the debug boxes the
/// `iDecalDebugFlags` ask for.
pub fn bgs_decal_manager_update_simple_decals(e: &mut Engine, this: Ptr<BGSDecalManager>) {
    let pending = this.at(BGSDecalManager::PendingSimpleDecalList);
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, pending)) == 0 {
        return;
    }
    let object = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .ptr::<()>();
    e.call(0x004a_0370, &args![object]);
    e.with_stack(0x40, |e, frame| {
        // The iterator, the copy of it before it advances, the result slot
        // of the list removal, and the colour of the debug boxes.
        let iterator = frame.addr();
        let node = iterator + 4;
        let removed = iterator + 8;
        let colour = iterator + 0x10;
        let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pending));
        e.mem.set_u32(iterator, first);
        while e.mem.u32(iterator) != 0 {
            let current = e.mem.u32(iterator);
            e.mem.set_u32(node, current);
            let slot = typed_call!(crate::scene::FAMILY, 0x0057_cbe0, crate::scene::frame::list_step(e, crate::word_as(pending), crate::word_as(iterator))).into_ret().u32();
            let decal = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
            if decal == 0 {
                continue;
            }
            let decal_ptr = Ptr::<()>::new(decal);
            if e.mem.u8(decal + DECAL_QUERY_PENDING) != 0 {
                typed_call!(crate::cell_refs::FAMILY, 0x004a_04c0, crate::cell_refs::bgsdecalmanager::bgs_decal_manager_issue_decal_occlusion_query(e, crate::word_as(this), crate::word_as(decal_ptr)));
                e.mem.set_u8(decal + DECAL_QUERY_PENDING, 0);
            }
            if e.mem.u32(decal + DECAL_QUERY) == 0 {
                e.vcall(decal, DECAL_VSLOT_INITIALIZE, &args![]);
            } else if typed_call!(crate::magic::FAMILY, 0x0068_de30, crate::magic::effect_updates::poll_occlusion_query(e, crate::word_as(decal))).into_ret().bool() {
                if e.mem.u32(decal + DECAL_QUERY_RESULT) > 0 {
                    if setting_flag(e, SETTING_DEBUG_LOG) {
                        let name = target_name(e, decal_ptr);
                        e.call(LOG, &args![TEXT_QUERY_SUCCEEDED, name]);
                    }
                    e.vcall(decal, DECAL_VSLOT_INITIALIZE, &args![]);
                } else {
                    if setting_flag(e, SETTING_DEBUG_LOG) {
                        let name = target_name(e, decal_ptr);
                        e.call(LOG, &args![TEXT_QUERY_FAILED, name]);
                    }
                    e.mem.set_u8(decal + DECAL_FINISHED, 1);
                }
            }
            if e.mem.u8(decal + DECAL_FINALIZE) != 0 && e.mem.u8(decal + DECAL_FINISHED) == 0 {
                typed_call!(crate::magic::FAMILY, 0x0068_be90, crate::magic::effect_updates::bstempeffectsimpledecal_finalize_geometry(e, crate::word_as(decal)));
            }
            if e.mem.u8(decal + DECAL_FINISHED) != 0 {
                if typed_call!(crate::cell_refs::FAMILY, 0x004a_0350, crate::cell_refs::fields::bgsdecalmanager_read_u8_at_2d(e, crate::word_as(decal_ptr))).into_ret().u8() != 0 {
                    let count = e.global::<u32>(DECAL_COUNT).wrapping_add(1);
                    e.set_global(DECAL_COUNT, count);
                    if setting_flag(e, SETTING_DEBUG_LOG) {
                        let name = target_name(e, decal_ptr);
                        e.call(LOG, &args![TEXT_PLACING, count, name]);
                    }
                    if e.global::<u32>(DECAL_DEBUG_FLAGS) & 1 != 0 {
                        debug_box(e, decal, colour, [0.0, 1.0, 0.0, 1.0], true);
                    }
                    if e.global::<u32>(DECAL_DEBUG_FLAGS) & 2 != 0 {
                        let alpha = e.global::<f32>(DEBUG_BOX_ALPHA);
                        debug_box(e, decal, colour, [0.0, 1.0, 0.0, alpha], false);
                    }
                } else if e.global::<u32>(DECAL_DEBUG_FLAGS) & 0x10 != 0 {
                    if e.global::<u32>(DECAL_DEBUG_FLAGS) & 1 != 0 {
                        debug_box(e, decal, colour, [1.0, 0.0, 0.0, 1.0], true);
                    }
                    if e.global::<u32>(DECAL_DEBUG_FLAGS) & 2 != 0 {
                        let alpha = e.global::<f32>(DEBUG_BOX_ALPHA);
                        debug_box(e, decal, colour, [1.0, 0.0, 0.0, alpha], false);
                    }
                }
                typed_call!(crate::forms::FAMILY, 0x004a_4500, crate::forms::file_records::initialize(e, crate::word_as(pending), crate::word_as(removed), crate::word_as(node)));
                typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(removed)));
            }
        }
    });
    let object = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .ptr::<()>();
    e.call(0x004a_03c0, &args![object]);
}

/// Builds a colour in `slot` and draws the decal's debug box with it.
fn debug_box(e: &mut Engine, decal: u32, slot: u32, rgba: [f32; 4], solid: bool) {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(slot),
            crate::word_as(rgba[0]),
            crate::word_as(rgba[1]),
            crate::word_as(rgba[2]),
            crate::word_as(rgba[3])
        )
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0068_dea0,
        crate::magic::effect_updates::bstempeffectsimpledecal_create_debug_box(
            e,
            crate::word_as(decal),
            crate::word_as(slot),
            crate::word_as(solid as u32)
        )
    );
}

// Typed from 004a03f0
/// Walks the `DecalEmitterList` (`this + 0x14`): updates every emitter and
/// removes and destroys the ones that report they are finished.
pub fn fn_004a03f0(e: &mut Engine, this: Ptr<BGSDecalManager>) {
    let emitters = this.at(BGSDecalManager::DecalEmitterList);
    e.with_stack(8, |e, frame| {
        let iterator = frame.addr();
        let node = iterator + 4;
        let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, emitters));
        e.mem.set_u32(iterator, first);
        while e.mem.u32(iterator) != 0 {
            let current = e.mem.u32(iterator);
            e.mem.set_u32(node, current);
            let slot = typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(
                    e,
                    crate::word_as(emitters),
                    crate::word_as(iterator)
                )
            )
            .into_ret()
            .u32();
            let emitter = e.mem.u32(slot);
            if emitter == 0 {
                continue;
            }
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_2d50,
                crate::cell_refs::bgsdecalmanager::fn_004a2d50(
                    e,
                    crate::word_as(Ptr::<()>::new(emitter))
                )
            );
            if typed_call!(
                crate::dispatch::FAMILY,
                0x004f_1540,
                crate::dispatch::refs::extra_kind(e, crate::word_as(emitter))
            )
            .into_ret()
            .bool()
            {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0049_f590,
                    crate::cell_refs::methods::bgsautowater_update_step_2(
                        e,
                        crate::word_as(emitters),
                        crate::word_as(node)
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_0490,
                    crate::cell_refs::destroy::bgsdecalmanager_scalar_deleting_destructor_1(
                        e,
                        crate::word_as(Ptr::<()>::new(emitter)),
                        crate::word_as(1u32)
                    )
                );
            }
        }
    });
}

// Typed from 004a04c0
/// `BGSDecalManager::IssueDecalOcclusionQuery` (Xbox PDB): renders the decal's
/// target from a camera placed near the decal, into the query texture,
/// between `BSOcclusionQuery::Begin` and `End`, and stores the query on the
/// decal.
///
/// The camera sits at `pOrigin + normalized(pVector) * 50`; its rotation is
/// `GetRotationZToVector` of the negated scaled direction, turned by the
/// decal's rotation about Z, with its columns
/// permuted. The frustum is orthographic: near plane 0.1, far plane the
/// decal depth + 50, half width and half height scaled by the target's
/// scale. Debug draw (flag bit 2) and the log lines are included. The
/// stack-unwinding frame is not translated.
pub fn bgs_decal_manager_issue_decal_occlusion_query(
    e: &mut Engine,
    this: Ptr<BGSDecalManager>,
    decal: Ptr,
) {
    // Named offsets inside the frame holding the function's locals.
    const DIRECTION: u32 = 0x00; // NiPoint3
    const POSITION: u32 = 0x0c; // NiPoint3: the camera position
    const ORIGIN: u32 = 0x18; // NiPoint3: copy of the decal's origin
    const NEGATED: u32 = 0x24; // NiPoint3
    const ROTATION: u32 = 0x30; // NiMatrix3
    const SPIN: u32 = 0x54; // NiMatrix3
    const PRODUCT: u32 = 0x78; // NiMatrix3
    const COLUMN_A: u32 = 0x9c; // NiPoint3
    const COLUMN_B: u32 = 0xa8; // NiPoint3
    const CAMERA_ROTATION: u32 = 0xb4; // NiMatrix3
    const LINE_START: u32 = 0xd8; // NiPoint3
    const LINE_END: u32 = 0xe4; // NiPoint3
    const FRUSTUM: u32 = 0xf0; // NiFrustum, 0x1c bytes
    const ZERO_POINT: u32 = 0x10c; // NiPoint3
    const VIEW_DIRECTION: u32 = 0x118; // NiPoint3
    const AIM: u32 = 0x124; // NiPoint3
    const AIM_SCALED: u32 = 0x130; // NiPoint3
    const AIM_END: u32 = 0x13c; // NiPoint3
    const RED: u32 = 0x148; // NiColorA
    const BLUE: u32 = 0x158; // NiColorA
    const CULLING: u32 = 0x180; // BSCullingProcess

    let camera_slot = this.byte_add(0x24); // spQueryCamera
    let accum_slot = this.byte_add(0x20); // spQueryAccum
    let decal_addr = decal.addr();
    e.with_stack(0x300, |e, frame| {
        let f = frame.addr();
        let direction = f + DIRECTION;
        let position = f + POSITION;
        let origin = f + ORIGIN;
        e.inline_helper().call(
            0x004a_0d60,
            &engine_core::args![decal, Ptr::<()>::new(direction)],
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(Ptr::<()>::new(direction)))
        );
        let scale = e.global::<f32>(DIRECTION_SCALE);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9180,
            crate::pathing::point::scale_by(e, crate::word_as(direction), crate::word_as(scale))
        );
        let copy = e
            .inline_helper()
            .call(
                0x004a_0d30,
                &engine_core::args![decal, Ptr::<()>::new(origin)],
            )
            .u32();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(copy),
                crate::word_as(position),
                crate::word_as(direction)
            )
        );

        let negated = typed_call!(
            crate::pathing::FAMILY,
            0x004a_0bd0,
            crate::pathing::point::negated(
                e,
                crate::word_as(Ptr::<()>::new(direction)),
                crate::word_as(Ptr::<()>::new(f + NEGATED))
            )
        )
        .into_ret()
        .ptr::<()>()
        .addr();
        let (nx, ny, nz) = (
            e.mem.u32(negated),
            e.mem.u32(negated + 4),
            e.mem.u32(negated + 8),
        );
        let rotation = f + ROTATION;
        typed_call!(
            crate::geometry::FAMILY,
            0x00c4_b600,
            crate::geometry::utilities::rotation(
                e,
                crate::word_as(rotation),
                crate::word_as(nx),
                crate::word_as(ny),
                crate::word_as(nz)
            )
        );

        let spin = f + SPIN;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, spin));
        let angle = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_3d00,
            crate::cell_refs::records::get_tes_water_form_f_underwater_fog_dist_near(
                e,
                crate::word_as(decal)
            )
        )
        .into_ret()
        .f32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(Ptr::<()>::new(spin)),
                crate::word_as(angle)
            )
        );
        let product = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(spin),
                crate::word_as(f + PRODUCT),
                crate::word_as(rotation)
            )
        )
        .addr();
        copy_words(e, rotation, product, 9);

        let column_a = f + COLUMN_A;
        let column_b = f + COLUMN_B;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, column_a));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, column_b));
        typed_call!(
            crate::dispatch::FAMILY,
            0x0047_6930,
            crate::dispatch::math::row(
                e,
                crate::word_as(rotation),
                crate::word_as(0u32),
                crate::word_as(column_a)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0047_6930,
            crate::dispatch::math::row(
                e,
                crate::word_as(rotation),
                crate::word_as(1u32),
                crate::word_as(column_b)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0047_6930,
            crate::dispatch::math::row(
                e,
                crate::word_as(rotation),
                crate::word_as(2u32),
                crate::word_as(direction)
            )
        );
        let camera_rotation = f + CAMERA_ROTATION;
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, camera_rotation)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0047_69c0,
            crate::dispatch::math::set_column(
                e,
                crate::word_as(camera_rotation),
                crate::word_as(0u32),
                crate::word_as(direction)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0047_69c0,
            crate::dispatch::math::set_column(
                e,
                crate::word_as(camera_rotation),
                crate::word_as(1u32),
                crate::word_as(column_a)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0047_69c0,
            crate::dispatch::math::set_column(
                e,
                crate::word_as(camera_rotation),
                crate::word_as(2u32),
                crate::word_as(column_b)
            )
        );
        let line_start = f + LINE_START;
        let line_end = f + LINE_END;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, line_start));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, line_end));

        // Frustum: half width and half height scaled by the target's scale.
        let two = e.global::<f64>(TWO);
        let width = typed_call!(
            crate::forms::FAMILY,
            0x0050_7b20,
            crate::forms::fields::teseffectshader_read_f32_at_118(e, crate::word_as(decal))
        )
        .into_ret()
        .f32();
        let half_width = (x87_step(width as f64) / two).value();
        let node = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0330,
            crate::cell_refs::methods::ni_pointer_address_of_decal_target_node(
                e,
                crate::word_as(decal)
            )
        )
        .into_ret()
        .u32();
        let target_scale = typed_call!(
            crate::ai::FAMILY,
            0x008d_01e0,
            crate::ai::run_008cfbc0::speed(e, crate::word_as(node))
        )
        .into_ret()
        .f32();
        let right = ((x87_step(1.0) / target_scale as f64) * half_width).single();
        let height = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0d90,
            crate::cell_refs::fields::bgsdecalmanager_read_f32_at_11c(e, crate::word_as(decal))
        )
        .into_ret()
        .f32();
        let half_height = (x87_step(height as f64) / two).value();
        let node = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0330,
            crate::cell_refs::methods::ni_pointer_address_of_decal_target_node(
                e,
                crate::word_as(decal)
            )
        )
        .into_ret()
        .u32();
        let target_scale = typed_call!(
            crate::ai::FAMILY,
            0x008d_01e0,
            crate::ai::run_008cfbc0::speed(e, crate::word_as(node))
        )
        .into_ret()
        .f32();
        let top = ((x87_step(1.0) / target_scale as f64) * half_height).single();
        let depth = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0db0,
            crate::cell_refs::fields::bgsdecalmanager_read_f32_at_120(e, crate::word_as(decal))
        )
        .into_ret()
        .f32();
        let far = (x87_step(depth as f64) + e.global::<f64>(FAR_MARGIN)).single();
        let frustum = f + FRUSTUM;
        typed_call!(
            crate::culling::FAMILY,
            0x00a7_1b70,
            crate::culling::camera::frustum_new(e, crate::word_as(frustum), crate::word_as(0u32))
        );
        e.mem.set_u8(frustum + 0x18, 1);
        let near = e.global::<f32>(NEAR_PLANE);
        e.mem.set_f32(frustum + 0x10, near);
        e.mem.set_f32(frustum, -right);
        e.mem.set_f32(frustum + 4, right);
        e.mem.set_f32(frustum + 8, top);
        e.mem.set_f32(frustum + 0xc, -top);
        e.mem.set_f32(frustum + 0x14, far);

        let camera = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, camera_slot));
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(camera),
                crate::word_as(position)
            )
        );
        let camera = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, camera_slot));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(camera),
                crate::word_as(camera_rotation)
            )
        );
        let camera = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, camera_slot));
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_faf0,
            crate::culling::camera::set_view_frustum(
                e,
                crate::word_as(camera),
                crate::word_as(frustum)
            )
        );
        let zero_point = f + ZERO_POINT;
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(zero_point),
                crate::word_as(0.0f32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        let camera = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, camera_slot));
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(camera), crate::word_as(zero_point))
        );

        if e.global::<u32>(DECAL_DEBUG_FLAGS) & 4 != 0 {
            copy_words(e, line_start, position, 3);
            let camera = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, camera_slot));
            let view = typed_call!(
                crate::draw::FAMILY,
                0x0045_bba0,
                crate::draw::packet::rotation_column_0(
                    e,
                    crate::word_as(camera),
                    crate::word_as(f + AIM)
                )
            )
            .into_ret()
            .u32();
            let scaled = typed_call!(
                crate::dispatch::FAMILY,
                0x0045_bb20,
                crate::dispatch::math::times(
                    e,
                    crate::word_as(view),
                    crate::word_as(f + AIM_SCALED),
                    crate::word_as(far)
                )
            )
            .addr();
            let end = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(position),
                    crate::word_as(f + AIM_END),
                    crate::word_as(scaled)
                )
            )
            .addr();
            copy_words(e, line_end, end, 3);
            let first_colour = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_4430,
                crate::extra_data::records::color_new(
                    e,
                    crate::word_as(f + RED),
                    crate::word_as(1.0f32),
                    crate::word_as(0.0f32),
                    crate::word_as(0.0f32),
                    crate::word_as(1.0f32)
                )
            )
            .into_ret()
            .u32();
            let second_colour = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_4430,
                crate::extra_data::records::color_new(
                    e,
                    crate::word_as(f + BLUE),
                    crate::word_as(0.0f32),
                    crate::word_as(0.0f32),
                    crate::word_as(1.0f32),
                    crate::word_as(1.0f32)
                )
            )
            .into_ret()
            .u32();
            let line = typed_call!(
                crate::forms::FAMILY,
                0x004b_3890,
                crate::forms::impact_records::build_segment(
                    e,
                    crate::word_as(line_start),
                    crate::word_as(second_colour),
                    crate::word_as(line_end),
                    crate::word_as(first_colour),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .u32();
            let seconds = e.global::<f32>(DEBUG_LINE_SECONDS);
            let tes = e.global::<u32>(TES_OBJECT);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8e20,
                crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                    e,
                    crate::word_as(tes),
                    crate::word_as(line),
                    crate::word_as(seconds)
                )
            );
        }

        if setting_flag(e, SETTING_DEBUG_LOG) {
            let view_direction = f + VIEW_DIRECTION;
            let camera = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, camera_slot));
            typed_call!(
                crate::draw::FAMILY,
                0x0045_bba0,
                crate::draw::packet::rotation_column_0(
                    e,
                    crate::word_as(camera),
                    crate::word_as(view_direction)
                )
            );
            let name = target_name(e, decal);
            e.call(LOG, &args![TEXT_ISSUING, name]);
            let origin_values = [
                e.mem.f32(position),
                e.mem.f32(position + 4),
                e.mem.f32(position + 8),
            ];
            log_floats(e, TEXT_ORIGIN, &origin_values);
            let direction_values = [
                e.mem.f32(view_direction),
                e.mem.f32(view_direction + 4),
                e.mem.f32(view_direction + 8),
            ];
            log_floats(e, TEXT_DIRECTION, &direction_values);
            log_floats(e, TEXT_FRUSTUM, &[far, -right, right, top, -top]);
        }

        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this)) == 0 {
            let format = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_0e90,
                crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
            );
            let manager = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_0ea0,
                crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
            );
            let texture = typed_call!(
                crate::shader::FAMILY,
                0x00b6_e110,
                crate::shader::texture_lists::by_kind(
                    e,
                    crate::word_as(manager),
                    crate::word_as(format),
                    crate::word_as(0x33u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(this),
                    crate::word_as(texture)
                )
            );
        }
        let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this));
        let stopped = typed_call!(
            crate::scene::FAMILY,
            0x00b6_b260,
            crate::scene::frame::render_target_group(e, crate::word_as(texture))
        )
        .into_ret()
        .u32();
        let target = if e.mem.u8(decal_addr + DECAL_CLEAR_QUERY_TEXTURE) != 0 {
            7u32
        } else {
            0u32
        };
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_b8d0,
            crate::shader::render_targets::begin_default(
                e,
                crate::word_as(target),
                crate::word_as(stopped)
            )
        );

        let query_memory = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(4u32))
        )
        .into_ret()
        .u32();
        let query = if query_memory != 0 {
            typed_call!(
                crate::multibound::FAMILY,
                0x00c4_ecf0,
                crate::multibound::portals::new_query(e, crate::word_as(query_memory))
            )
            .addr()
        } else {
            0
        };
        e.mem.set_u32(decal_addr + DECAL_QUERY, query);
        typed_call!(
            crate::multibound::FAMILY,
            0x00c4_ed70,
            crate::multibound::portals::begin_query(e, crate::word_as(query))
        );
        let camera = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, camera_slot));
        let camera_frustum = typed_call!(
            crate::draw::FAMILY,
            0x004a_0d10,
            crate::draw::packet::camera_frustum(e, crate::word_as(Ptr::<()>::new(camera)))
        )
        .into_ret()
        .ptr();
        let global_object = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        )
        .into_ret()
        .ptr::<()>();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0dd0,
            crate::cell_refs::operations::bgsdecalmanager_invoke_text_set_screen_space_camera_data(
                e,
                crate::word_as(global_object),
                crate::word_as(camera_frustum.addr())
            )
        );

        let culling = f + CULLING;
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0eb0,
            crate::cell_refs::lifecycle::ni_pointer_construct(
                e,
                crate::word_as(Ptr::<()>::new(culling)),
                crate::word_as(0u32)
            )
        );
        let accumulator = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, accum_slot));
        typed_call!(
            crate::scene::FAMILY,
            0x004a_0fd0,
            crate::scene::frame::set_accumulator(
                e,
                crate::word_as(culling),
                crate::word_as(accumulator)
            )
        );
        let mode = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, crate::word_as(0u32))
        )
        .into_ret()
        .u32();
        let accumulator = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, accum_slot));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_1020,
            crate::cell_refs::fields::bgsdecalmanager_write_u32_at_194(
                e,
                crate::word_as(Ptr::<()>::new(accumulator)),
                crate::word_as(mode)
            )
        );
        let accumulator = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, accum_slot));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_1040,
            crate::cell_refs::fields::bgsdecalmanager_write_u32_at_19c(
                e,
                crate::word_as(Ptr::<()>::new(accumulator)),
                crate::word_as(0xfu32)
            )
        );
        let node = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0330,
            crate::cell_refs::methods::ni_pointer_address_of_decal_target_node(
                e,
                crate::word_as(decal)
            )
        )
        .into_ret()
        .u32();
        let camera = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, camera_slot));
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_bee0,
            crate::shader::shader_util::accumulate_scene(
                e,
                crate::word_as(camera),
                crate::word_as(node),
                crate::word_as(culling)
            )
        );
        let accumulator = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, accum_slot));
        let camera = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, camera_slot));
        engine_core::typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(camera), crate::word_as(accumulator)); words camera, accumulator ; unused 0u32);
        typed_call!(
            crate::scene::FAMILY,
            0x004a_0fd0,
            crate::scene::frame::set_accumulator(e, crate::word_as(culling), crate::word_as(0u32))
        );
        let query = e.mem.u32(decal_addr + DECAL_QUERY);
        typed_call!(
            crate::multibound::FAMILY,
            0x00c4_edb0,
            crate::multibound::portals::end_query(e, crate::word_as(query))
        );
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_b790,
            crate::shader::render_targets::leave_mode(e)
        );
        typed_call!(
            crate::scene::FAMILY,
            0x004a_0f60,
            crate::scene::frame::culling_process_destruct(e, crate::word_as(culling))
        );
    });
}

// Typed from 004a0c90
/// Writes the 3x3 rotation about Z by `angle` into the matrix at `this`:
/// `[cos sin 0; -sin cos 0; 0 0 1]`.
pub fn fn_004a0c90(e: &mut Engine, this: Ptr, angle: f32) {
    let (sine, cosine) = e.with_stack(8, |e, slot| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_69a0,
            crate::extra_data::records::sincos(
                e,
                crate::word_as(angle),
                crate::word_as(slot),
                crate::word_as(slot.byte_add(4))
            )
        );
        (e.mem.f32(slot.addr()), e.mem.f32(slot.addr() + 4))
    });
    let at = this.addr();
    e.mem.set_f32(at, cosine);
    e.mem.set_f32(at + 0x04, sine);
    e.mem.set_f32(at + 0x08, 0.0);
    e.mem.set_f32(at + 0x0c, -sine);
    e.mem.set_f32(at + 0x10, cosine);
    e.mem.set_f32(at + 0x14, 0.0);
    e.mem.set_f32(at + 0x18, 0.0);
    e.mem.set_f32(at + 0x1c, 0.0);
    e.mem.set_f32(at + 0x20, 1.0);
}

// Typed from 004a1060
/// Whether a decal may be placed on the reference: false when its base
/// form's type byte (`+4`) is `0x23`, `0x2a`, `0x2b` or `0x33`, true
/// otherwise. The second parameter is not read.
pub fn fn_004a1060(e: &mut Engine, reference: Ptr, _unused_1: u32) -> bool {
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let form_type = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )
    .into_ret()
    .u32();
    !matches!(form_type, 0x23 | 0x2a | 0x2b | 0x33)
}

// Typed from 004a10d0
/// `BGSDecalManager::AddDecal` (Xbox PDB): marks the query texture to be
/// cleared and, by `decal_type` (the Xbox PDB `DECAL_TYPE`: 1 simple, 2
/// projected, 4 permanent simple), adds the decal described by `placement`:
///
/// - types 1 and 4: with the geometry-decal setting on, a target, and a
///   target that passes `fn_004a19d0` (flag `0x400` clear), adds a
///   geometry decal. Type 1 does it when the distance from the camera is
///   within the limit (`fn_004a19f0`), or `skip_distance_limit` or `force`
///   is set, and times the call when the profile setting is on; type 4 sets
///   `flag_71` first and has no distance test.
/// - type 2: with the projected-decal setting on, projects onto the
///   target's world bound (when it passes `fn_004a19d0`), or onto the node
///   `source_object` returns, in both cases only when the distance from
///   the camera to the bound is within the limit (`fn_004a1a00`) and under
///   the skinned-decal cap, or `force` is set. Otherwise, with the
///   geometry-decal setting on, casts probes with the decal caster and
///   adds a geometry decal at every hit that is a reference accepted by
///   `fn_004a1060`.
///
/// The profiling scope's begin and end calls are made; the
/// stack-unwinding frame is not translated.
pub fn bgs_decal_manager_add_decal(
    e: &mut Engine,
    this: Ptr<BGSDecalManager>,
    placement: Ptr<DecalPlacement>,
    decal_type: u32,
    force: bool,
) {
    let p = placement.addr();
    e.with_stack(4, |e, scope| {
        typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(scope), crate::word_as(7u32), crate::word_as(1u32), crate::word_as(TEXT_SOURCE_FILE), crate::word_as(ADD_DECAL_SOURCE_LINE)));
        e.set(this, BGSDecalManager::bClearQueryTexture, true);
        match decal_type {
            1 => add_decal_type_1(e, this, placement, force),
            4 => {
                let target = e.mem.u32(p + 0x28);
                if setting_flag(e, SETTING_DECALS)
                    && target != 0
                    && !typed_call!(crate::cell_refs::FAMILY, 0x004a_19d0, crate::cell_refs::bgsdecalmanager::fn_004a19d0(e, crate::word_as(Ptr::<()>::new(target)))).into_ret().bool()
                {
                    e.mem.set_u8(p + 0x71, 1);
                    typed_call!(crate::cell_refs::FAMILY, 0x004a_1a70, crate::cell_refs::bgsdecalmanager::bgs_decal_manager_add_geometry_decal_recurse(e, crate::word_as(this), crate::word_as(placement))).into_ret().bool();
                }
            }
            2 => add_decal_type_2(e, this, placement, force),
            _ => {}
        }
        typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(scope)));
    });
}

/// Type 1 of `AddDecal`.
fn add_decal_type_1(
    e: &mut Engine,
    this: Ptr<BGSDecalManager>,
    placement: Ptr<DecalPlacement>,
    force: bool,
) {
    let p = placement.addr();
    if !setting_flag(e, SETTING_DECALS) {
        return;
    }
    let target = e.mem.u32(p + 0x28);
    if target == 0
        || typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_19d0,
            crate::cell_refs::bgsdecalmanager::fn_004a19d0(
                e,
                crate::word_as(Ptr::<()>::new(target))
            )
        )
        .into_ret()
        .bool()
    {
        return;
    }
    // 8 bytes each for the frequency and the two counters, 12 for the
    // camera position copy and 12 for the offset.
    e.with_stack(0x40, |e, frame| {
        let f = frame.addr();
        let (frequency, start, end) = (f, f + 8, f + 0x10);
        let (camera, offset) = (f + 0x18, f + 0x24);
        load_camera_position(e, camera);
        let difference = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(p),
                crate::word_as(offset),
                crate::word_as(camera)
            )
        )
        .addr();
        let length = typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(difference))
        )
        .into_ret()
        .f32();
        let mut ticks_per_microsecond = e.global::<f64>(THOUSAND);
        e.mem.set_u64(start, 0);
        if setting_flag(e, SETTING_PROFILE) {
            e.call(QUERY_PERFORMANCE_FREQUENCY, &args![frequency]);
            ticks_per_microsecond =
                e.mem.u64(frequency) as i64 as f64 * e.global::<f64>(MICROSECOND);
            e.call(QUERY_PERFORMANCE_COUNTER, &args![start]);
        }
        let limit = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_19f0,
            crate::dispatch::forward::bgsdecalmanager_forward_setting_float_value(e)
        );
        let within = (length < limit) != (length == limit);
        if within || e.mem.u8(p + 0x77) != 0 || force {
            if setting_flag(e, SETTING_DEBUG_LOG) {
                e.call(LOG, &args![TEXT_INSTANTIATED]);
            }
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_1a70,
                crate::cell_refs::bgsdecalmanager::bgs_decal_manager_add_geometry_decal_recurse(
                    e,
                    crate::word_as(this),
                    crate::word_as(placement)
                )
            )
            .into_ret()
            .bool();
        }
        if setting_flag(e, SETTING_PROFILE) {
            e.call(QUERY_PERFORMANCE_COUNTER, &args![end]);
            let ticks = e.mem.u64(end).wrapping_sub(e.mem.u64(start));
            let microseconds = ticks as i64 as f64 / ticks_per_microsecond;
            let buffer = e.mem.alloc(0x100);
            let mut words = vec![buffer, 0xff, TEXT_TICKS, ticks as u32, (ticks >> 32) as u32];
            microseconds.put(&mut words);
            e.call(FORMAT, &words);
            typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words buffer, 0u32);
            e.mem.free(buffer);
        }
    });
}

/// The distance test of the projected paths of type 2: the distance is
/// within the limit (`fn_004a1a00`) and the skinned-decal count is under
/// its cap, or `force` is set.
fn projected_decal_allowed(e: &mut Engine, distance: f32, force: bool) -> bool {
    let limit = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_1a00,
        crate::dispatch::forward::bgsdecalmanager_forward_setting_float_value_2(e)
    );
    let within = (distance < limit) != (distance == limit);
    if within {
        let cap = setting_int(e, SETTING_MAX_SKIN_DECALS) as u32;
        if e.global::<u32>(SKINNED_DECAL_COUNT) < cap {
            return true;
        }
    }
    force
}

/// The "Reached Max Skin Decal Limit" log of the projected paths.
fn log_skin_limit(e: &mut Engine) {
    let cap = setting_int(e, SETTING_MAX_SKIN_DECALS) as u32;
    if e.global::<u32>(SKINNED_DECAL_COUNT) >= cap && setting_flag(e, SETTING_DEBUG_LOG) {
        let cap = setting_int(e, SETTING_MAX_SKIN_DECALS);
        e.call(LOG, &args![TEXT_SKIN_LIMIT, cap]);
    }
}

/// Distance from the camera position stored at `f` (12 bytes) to the near
/// surface of the `NiBound` at `bound_source`: the length of the vector
/// from the bound's centre to the camera minus the radius. `f + 0x0c`
/// receives a copy of the bound and `f + 0x1c` the difference vector.
fn distance_to_bound(e: &mut Engine, f: u32, bound_source: u32) -> f32 {
    let (camera, bound, offset) = (f, f + 0x0c, f + 0x1c);
    copy_words(e, bound, bound_source, 4);
    let centre = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
    let difference = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(centre),
            crate::word_as(offset),
            crate::word_as(camera)
        )
    )
    .addr();
    let length = typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(difference))
    )
    .into_ret()
    .f32();
    let radius = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(bound))
    )
    .into_ret()
    .f32();
    (length as f64 - radius as f64) as f32
}

/// Type 2 of `AddDecal`.
fn add_decal_type_2(
    e: &mut Engine,
    this: Ptr<BGSDecalManager>,
    placement: Ptr<DecalPlacement>,
    force: bool,
) {
    let p = placement.addr();
    let target = e.mem.u32(p + 0x28);
    if setting_flag(e, SETTING_SKINNED_DECALS)
        && target != 0
        && !typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_19d0,
            crate::cell_refs::bgsdecalmanager::fn_004a19d0(
                e,
                crate::word_as(Ptr::<()>::new(target))
            )
        )
        .into_ret()
        .bool()
    {
        e.with_stack(0x30, |e, frame| {
            let f = frame.addr();
            load_camera_position(e, f);
            let bound_source = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, target));
            let distance = distance_to_bound(e, f, bound_source);
            if projected_decal_allowed(e, distance, force) {
                typed_call!(crate::cell_refs::FAMILY, 0x004a_2070, crate::cell_refs::bgsdecalmanager::bgs_decal_manager_add_projected_decal_recurse(e, crate::word_as(this), crate::word_as(placement))).into_ret().bool();
            } else {
                log_skin_limit(e);
            }
        });
        return;
    }
    let source_object = e.mem.u32(p + 0x24);
    if setting_flag(e, SETTING_SKINNED_DECALS) && source_object != 0 {
        e.with_stack(0x30, |e, frame| {
            let f = frame.addr();
            load_camera_position(e, f);
            let node = e.vcall(source_object, 0x1d0, &args![]).u32();
            let bound_source = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
            let distance = distance_to_bound(e, f, bound_source);
            let node = e.vcall(source_object, 0x1d0, &args![]).u32();
            let projected = if node != 0 {
                e.vcall(node, 0xc, &args![]).u32()
            } else {
                0
            };
            if projected != 0 && !typed_call!(crate::cell_refs::FAMILY, 0x004a_19d0, crate::cell_refs::bgsdecalmanager::fn_004a19d0(e, crate::word_as(Ptr::<()>::new(node)))).into_ret().bool() {
                e.mem.set_u32(p + 0x28, projected);
                if projected_decal_allowed(e, distance, force) {
                    typed_call!(crate::cell_refs::FAMILY, 0x004a_2070, crate::cell_refs::bgsdecalmanager::bgs_decal_manager_add_projected_decal_recurse(e, crate::word_as(this), crate::word_as(placement))).into_ret().bool();
                } else {
                    log_skin_limit(e);
                }
            }
        });
        return;
    }
    if !setting_flag(e, SETTING_DECALS) {
        return;
    }
    // Neither projection applies: probe with the decal caster.
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_0c10,
        crate::dispatch::math::normalize(e, crate::word_as(Ptr::<()>::new(p + 0x0c)))
    );
    if e.global::<u32>(DECAL_CASTER) == 0 {
        let size_b = e.mem.f32(p + 0x3c);
        let size_a = e.mem.f32(p + 0x38);
        let radius = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(e, crate::word_as(size_b), crate::word_as(size_a))
        )
        .into_ret()
        .f32();
        let caster = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_2a70,
            crate::havok::decal_caster::cached_caster(
                e,
                crate::word_as(radius),
                crate::word_as(1u32)
            )
        );
        e.set_global(DECAL_CASTER, caster);
    }
    let caster = e.global::<u32>(DECAL_CASTER);
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_1a10,
        crate::dispatch::forward::bgsdecalmanager_forward_collision_call(
            e,
            crate::word_as(Ptr::<()>::new(caster)),
            crate::word_as(8u32),
            crate::word_as(0u8)
        )
    );
    let caster = e.global::<u32>(DECAL_CASTER);
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_1a10,
        crate::dispatch::forward::bgsdecalmanager_forward_collision_call(
            e,
            crate::word_as(Ptr::<()>::new(caster)),
            crate::word_as(0x1du32),
            crate::word_as(0u8)
        )
    );
    let object_48 = e.mem.u32(p + 0x48);
    let texture_set = typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(object_48))
    )
    .into_ret()
    .u32();
    let caster = e.global::<u32>(DECAL_CASTER);
    typed_call!(
        crate::havok::FAMILY,
        0x0062_31a0,
        crate::havok::decal_caster::decal_caster_add(
            e,
            crate::word_as(caster),
            crate::word_as(texture_set)
        )
    );
    e.with_stack(0x80, |e, frame| {
        let f = frame.addr();
        // Vectors of the two probes, then the list of objects already
        // hit, one hit's position and normal, and the item slot.
        let (scaled, offset) = (f, f + 0x0c);
        let (negated, shifted, sum) = (f + 0x18, f + 0x24, f + 0x30);
        let (aim, aim_end) = (f + 0x3c, f + 0x48);
        let (list, position, normal, slot) = (f + 0x54, f + 0x60, f + 0x6c, f + 0x78);
        let probe_length = e.global::<f32>(PROBE_LENGTH);
        let probe_radius = e.global::<f32>(PROBE_RADIUS);
        let direction = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(p + 0x0c),
                crate::word_as(scaled),
                crate::word_as(probe_length)
            )
        )
        .addr();
        let end = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(p),
                crate::word_as(offset),
                crate::word_as(direction)
            )
        )
        .addr();
        let caster = e.global::<u32>(DECAL_CASTER);
        let mut hits = typed_call!(
            crate::havok::FAMILY,
            0x0062_2f80,
            crate::havok::decal_caster::cast_target(
                e,
                crate::word_as(caster),
                crate::word_as(p),
                crate::word_as(end),
                crate::word_as(probe_radius)
            )
        )
        .into_ret()
        .u32() as i32;
        if hits == 0 {
            // Probe again from the direction shifted by the negated
            // fallback vector.
            let opposite = typed_call!(
                crate::pathing::FAMILY,
                0x004a_0bd0,
                crate::pathing::point::negated(
                    e,
                    crate::word_as(Ptr::<()>::new(FALLBACK_VECTOR)),
                    crate::word_as(Ptr::<()>::new(negated))
                )
            )
            .into_ret()
            .ptr::<()>()
            .addr();
            let fallback_scale = e.global::<f32>(FALLBACK_SCALE);
            let pushed = typed_call!(
                crate::dispatch::FAMILY,
                0x0045_bb20,
                crate::dispatch::math::times(
                    e,
                    crate::word_as(opposite),
                    crate::word_as(shifted),
                    crate::word_as(fallback_scale)
                )
            )
            .addr();
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(p + 0x0c),
                    crate::word_as(sum),
                    crate::word_as(pushed)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_0c10,
                crate::dispatch::math::normalize(e, crate::word_as(Ptr::<()>::new(sum)))
            );
            copy_words(e, p + 0x0c, sum, 3);
            let direction = typed_call!(
                crate::dispatch::FAMILY,
                0x0045_bb20,
                crate::dispatch::math::times(
                    e,
                    crate::word_as(sum),
                    crate::word_as(aim),
                    crate::word_as(probe_length)
                )
            )
            .addr();
            let end = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(p),
                    crate::word_as(aim_end),
                    crate::word_as(direction)
                )
            )
            .addr();
            let caster = e.global::<u32>(DECAL_CASTER);
            hits = typed_call!(
                crate::havok::FAMILY,
                0x0062_2f80,
                crate::havok::decal_caster::cast_target(
                    e,
                    crate::word_as(caster),
                    crate::word_as(p),
                    crate::word_as(end),
                    crate::word_as(probe_radius)
                )
            )
            .into_ret()
            .u32() as i32;
        }
        typed_call!(
            crate::animation::FAMILY,
            0x0048_f200,
            crate::animation::anim_object::list_construct(e, crate::word_as(list))
        );
        for index in 0..hits {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, normal));
            let caster = e.global::<u32>(DECAL_CASTER);
            let object = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0062_3290,
                crate::havok::decal_caster::hit_object(
                    e,
                    crate::word_as(caster),
                    crate::word_as(index)
                )
            );
            if object == 0 {
                continue;
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0062_3370,
                crate::havok::decal_caster::copy_hit_vectors(
                    e,
                    crate::word_as(caster),
                    crate::word_as(index),
                    crate::word_as(position),
                    crate::word_as(normal)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_0c10,
                crate::dispatch::math::normalize(e, crate::word_as(Ptr::<()>::new(normal)))
            );
            let reference = typed_call!(
                crate::scene::FAMILY,
                0x0056_f930,
                crate::scene::helpers::reference_for_3d(e, crate::word_as(object))
            )
            .into_ret()
            .u32();
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_19d0,
                crate::cell_refs::bgsdecalmanager::fn_004a19d0(
                    e,
                    crate::word_as(Ptr::<()>::new(object))
                )
            )
            .into_ret()
            .bool()
                || reference == 0
                || !typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_1060,
                    crate::cell_refs::bgsdecalmanager::fn_004a1060(
                        e,
                        crate::word_as(Ptr::<()>::new(reference)),
                        crate::word_as(1)
                    )
                )
                .into_ret()
                .bool()
            {
                continue;
            }
            e.mem.set_u32(slot, object);
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0049_c680,
                crate::dispatch::refs::list_find(
                    e,
                    crate::word_as(list),
                    crate::word_as(slot),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u32()
                != 0
            {
                continue;
            }
            copy_words(e, p, position, 3);
            copy_words(e, p + 0x0c, normal, 3);
            e.mem.set_u32(p + 0x28, object);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_1a70,
                crate::cell_refs::bgsdecalmanager::bgs_decal_manager_add_geometry_decal_recurse(
                    e,
                    crate::word_as(this),
                    crate::word_as(placement)
                )
            )
            .into_ret()
            .bool();
            typed_call!(
                crate::main_unit::FAMILY,
                0x0076_b660,
                crate::main_unit::methods::ni_t_pointer_list_base_add_head(
                    e,
                    crate::word_as(list),
                    crate::word_as(slot)
                )
            );
        }
        e.call(LIST_REMOVE_ALL, &args![list]);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_1a30,
            crate::cell_refs::operations::bgsdecalmanager_destruct(
                e,
                crate::word_as(Ptr::<()>::new(list))
            )
        );
    });
}

// Typed from 004a19d0
/// Whether the object has flag bit `0x400` set (`00456630` with the mask).
pub fn fn_004a19d0(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        leaf::FAMILY,
        0x0045_6630,
        leaf::flags_at_30_any(e, this, FLAG_HIDDEN)
    )
}

// Typed from 004a1a70
/// `BGSDecalManager::AddGeometryDecalRecurse` (Xbox PDB): adds a decal on
/// the placement's target node, or recurses into its children. Returns
/// false when the per-frame limit is reached or a reach test fails, true
/// otherwise.
///
/// A target whose name starts with one of `SKIPPED_NAME_PREFIXES` gets no
/// decal. A target that is a model node and not hidden gets one: the first
/// accepted geometry of its geometry list becomes the decal's geometry;
/// when `value_5c` is positive, every entry of that geometry's bound list
/// is tested, and the decal is refused when `(max(size_a, size_b) +
/// entry width)^2 / value_5c` is not below the squared offset to the
/// entry's origin summed over the axes. The new `BSTempEffectSimpleDecal`
/// is flagged for an occlusion query when the occlusion setting is on,
/// `fn_004a1ff0` of the target is above 1000 and `occlusion_query_wanted`
/// is set, and is queued on the pending list when `object_48` is set.
pub fn bgs_decal_manager_add_geometry_decal_recurse(
    e: &mut Engine,
    this: Ptr<BGSDecalManager>,
    placement: Ptr<DecalPlacement>,
) -> bool {
    let p = placement.addr();
    let limit = setting_int(e, SETTING_MAX_DECALS_PER_FRAME);
    if e.global::<i32>(DECALS_THIS_FRAME) >= limit {
        if setting_flag(e, SETTING_DEBUG_LOG) {
            e.call(LOG, &args![TEXT_FRAME_LIMIT]);
        }
        return false;
    }
    let node = e.mem.u32(p + 0x28);
    if node == 0 {
        return true;
    }
    let holder = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    let name = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(holder))
    )
    .into_ret()
    .u32();
    if name != 0 {
        for (prefix, length) in SKIPPED_NAME_PREFIXES {
            if typed_call!(
                crate::crt::FAMILY,
                0x00ec_8a19,
                crate::crt::string::strncmp(
                    e,
                    crate::word_as(name),
                    crate::word_as(prefix),
                    crate::word_as(length)
                )
            )
            .into_ret()
            .u32()
                == 0
            {
                return true;
            }
        }
    }
    let is_model = typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(e, crate::word_as(MODEL_FILTER), crate::word_as(node))
    )
    .into_ret()
    .bool();
    if !(is_model
        && !typed_call!(
            crate::forms::FAMILY,
            0x0045_6610,
            crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(node))
        )
        .into_ret()
        .bool())
    {
        // Not a geometry leaf: recurse into the children.
        if e.vcall(node, 0xc, &args![]).u32() == 0 {
            return true;
        }
        if typed_call!(
            crate::forms::FAMILY,
            0x0045_6610,
            crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(node))
        )
        .into_ret()
        .bool()
        {
            return true;
        }
        let mut index = 0u32;
        while index
            < typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b480,
                crate::dispatch::scene::child_count(e, crate::word_as(node))
            )
            .into_ret()
            .u32()
        {
            let child = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(index))
            )
            .addr();
            if child != 0 {
                e.mem.set_u32(p + 0x28, child);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_1a70,
                    crate::cell_refs::bgsdecalmanager::bgs_decal_manager_add_geometry_decal_recurse(
                        e,
                        crate::word_as(this),
                        crate::word_as(placement)
                    )
                )
                .into_ret()
                .bool();
            }
            index += 1;
        }
        return true;
    }

    let model_data = typed_call!(
        crate::forms::FAMILY,
        0x0050_d100,
        crate::forms::fields::teslight_member_address_at_9c(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    let model_object = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(model_data))
    )
    .addr();
    if model_object != 0
        && typed_call!(
            crate::render::FAMILY,
            0x004a_2020,
            crate::render::passes::has_flag(
                e,
                crate::word_as(Ptr::<()>::new(model_object)),
                crate::word_as(0x1a)
            )
        )
        .into_ret()
        .bool()
    {
        return true;
    }
    let geometry_list = typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    if geometry_list == 0 {
        return false;
    }
    let mut picked = 0u32;
    let mut index = 0u32;
    while index
        < typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b480,
            crate::dispatch::scene::child_count(e, crate::word_as(geometry_list))
        )
        .into_ret()
        .u32()
    {
        let geometry = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(geometry_list), crate::word_as(index))
        )
        .addr();
        if geometry != 0
            && typed_call!(
                crate::multibound::FAMILY,
                0x0045_bad0,
                crate::multibound::getters::is_exactly(
                    e,
                    crate::word_as(GEOMETRY_FILTER),
                    crate::word_as(geometry)
                )
            )
            .into_ret()
            .bool()
        {
            picked = geometry;
            break;
        }
        index += 1;
    }

    let value_5c = e.mem.f32(p + 0x5c);
    if picked != 0 && value_5c as f64 > e.global::<f64>(ZERO) {
        let mut bound = e.mem.u32(picked + 0xac);
        while bound != 0
            && !typed_call!(
                crate::scene::FAMILY,
                0x004a_4460,
                crate::scene::frame::list_is_empty(e, crate::word_as(bound))
            )
            .into_ret()
            .bool()
        {
            let entry_holder = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound));
            let entry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry_holder));
            bound = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, bound));
            let refused = e.with_stack(0x30, |e, frame| {
                let f = frame.addr();
                let (entry_origin, offset, squared) = (f, f + 0x0c, f + 0x18);
                e.inline_helper().call(
                    0x004a_0d30,
                    &engine_core::args![Ptr::<()>::new(entry), Ptr::<()>::new(entry_origin)],
                );
                let extent = typed_call!(
                    crate::forms::FAMILY,
                    0x0050_7b20,
                    crate::forms::fields::teseffectshader_read_f32_at_118(e, crate::word_as(entry))
                )
                .into_ret()
                .f32();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        crate::word_as(p),
                        crate::word_as(offset),
                        crate::word_as(entry_origin)
                    )
                );
                let result = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_1f90,
                    crate::cell_refs::bgsdecalmanager::fn_004a1f90(
                        e,
                        crate::word_as(Ptr::<()>::new(squared)),
                        crate::word_as(Ptr::<()>::new(offset)),
                        crate::word_as(Ptr::<()>::new(offset))
                    )
                )
                .into_ret()
                .ptr::<()>();
                copy_words(e, offset, result.addr(), 3);
                let size_a = e.mem.f32(p + 0x38);
                let size_b = e.mem.f32(p + 0x3c);
                let larger = if size_b < size_a { size_a } else { size_b };
                let reach = (x87_step(larger as f64) + extent as f64).value();
                let sum = ((x87_step(e.mem.f32(offset) as f64) + e.mem.f32(offset + 4) as f64)
                    + e.mem.f32(offset + 8) as f64)
                    .value();
                let quotient = reach * reach / value_5c as f64;
                // TEST AH,1; JNZ: below and NaN go on to the next entry (004a1d99).
                quotient >= sum
            });
            if refused {
                return false;
            }
        }
    }

    let count = e.global::<i32>(DECALS_THIS_FRAME).wrapping_add(1);
    e.set_global(DECALS_THIS_FRAME, count);
    if setting_flag(e, SETTING_DEBUG_LOG) {
        e.call(LOG, &args![TEXT_FRAME_COUNT, count]);
    }
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(DECAL_SIZE))
    )
    .into_ret()
    .u32();
    let decal = if memory != 0 {
        let lifetime = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_0410,
            crate::cell_refs::methods::tes_query_setting_value_address_float(
                e,
                crate::word_as(SETTING_DECAL_LIFETIME)
            )
        )
        .into_ret()
        .f32();
        typed_call!(
            crate::magic::FAMILY,
            0x0068_ad20,
            crate::magic::effect_updates::copy_decal_parameters(
                e,
                crate::word_as(memory),
                crate::word_as(picked),
                crate::word_as(lifetime),
                crate::word_as(placement)
            )
        )
        .addr()
    } else {
        0
    };
    let target = e.mem.u32(p + 0x28);
    let query_size = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1ff0,
        crate::cell_refs::methods::bgsdecalmanager_query_object_of_node(
            e,
            crate::word_as(Ptr::<()>::new(target))
        )
    )
    .into_ret()
    .u16();
    if query_size > 1000 && setting_flag(e, SETTING_OCCLUSION_QUERY) && e.mem.u8(p + 0x72) != 0 {
        e.mem.set_u8(decal + DECAL_QUERY_PENDING, 1);
        let clear = e
            .mem
            .u8(this.addr() + BGSDecalManager::bClearQueryTexture.off);
        e.mem.set_u8(decal + DECAL_CLEAR_QUERY_TEXTURE, clear);
        e.set(this, BGSDecalManager::bClearQueryTexture, false);
    }
    if e.mem.u32(p + 0x48) != 0 {
        e.with_stack(4, |e, slot| {
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(slot),
                    crate::word_as(decal)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_c590,
                crate::cell_refs::lifecycle::ni_t_pointer_list_base_add_tail(
                    e,
                    crate::word_as(this.at(BGSDecalManager::PendingSimpleDecalList)),
                    crate::word_as(slot)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(slot))
            );
        });
    }
    true
}

// Typed from 004a1f90
/// Component-wise product of the vectors `a` and `b` into `result` (through
/// the `NiPoint3` constructor); returns `result`.
pub fn fn_004a1f90(e: &mut Engine, result: Ptr, a: Ptr, b: Ptr) -> Ptr {
    let z = e.mem.f32(a.addr() + 8) * e.mem.f32(b.addr() + 8);
    let y = e.mem.f32(a.addr() + 4) * e.mem.f32(b.addr() + 4);
    let x = e.mem.f32(a.addr()) * e.mem.f32(b.addr());
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, result, x, y, z)
    );
    result
}

// Typed from 004a2070
/// `BGSDecalManager::AddProjectedDecalRecurse` (Xbox PDB): adds the
/// skinned (projected) decals for the placement's target, or recurses into
/// the children of a node target. Returns false when the target was
/// handled and the caller should stop, true when it should go on.
///
/// Nothing happens (false) while the decal lifetime setting is not
/// positive, and the per-frame limit of skinned decals ends the call with
/// true. The node `owner_object` returns (when it passes the model filter)
/// is held in a `NiPointer`; without one the call returns false. A target
/// whose name starts with one of `PROJECTED_SKIPPED_NAME_PREFIXES`, or
/// that is hidden, gets no decal (true). A geometry target first spends
/// `skip_count`; otherwise it needs a skin property and geometry data,
/// finds or creates the `BGSDecalNode` among its parent's children (full
/// nodes end the call with true), creates the skinned decal temp effect
/// (and the placement's `skin_node` on first use), attaches it and hands it
/// to `ProcessLists::AddTempEffect`; a first geometry found in
/// `second_node` gets a second decal the same way. A node target
/// recurses into its children, hanging the skin node on the first accepted
/// child of the failing one.
pub fn bgs_decal_manager_add_projected_decal_recurse(
    e: &mut Engine,
    this: Ptr<BGSDecalManager>,
    placement: Ptr<DecalPlacement>,
) -> bool {
    let p = placement.addr();
    let pointer = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SETTING_DECAL_LIFETIME))
    )
    .into_ret()
    .u32();
    let lifetime = e.mem.f32(pointer) as f64;
    // Greater than zero, or unordered.
    if !(lifetime > e.global::<f64>(ZERO) || lifetime.is_nan()) {
        return false;
    }
    let limit = setting_int(e, SETTING_MAX_SKINNED_DECALS_PER_FRAME);
    if e.global::<i32>(SKINNED_DECALS_THIS_FRAME) >= limit {
        if setting_flag(e, SETTING_DEBUG_LOG) {
            e.call(LOG, &args![TEXT_SKINNED_FRAME_LIMIT]);
        }
        return true;
    }
    e.with_stack(8, |e, frame| {
        let found_slot = frame.addr();
        let scratch_slot = frame.addr() + 4;
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(found_slot),
                crate::word_as(0u32)
            )
        );
        let result = projected_with_found_slot(e, this, p, found_slot, scratch_slot);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(found_slot))
        );
        result
    })
}

/// The part of `AddProjectedDecalRecurse` that runs with the `NiPointer`
/// slot `found_slot` constructed.
fn projected_with_found_slot(
    e: &mut Engine,
    this: Ptr<BGSDecalManager>,
    p: u32,
    found_slot: u32,
    scratch_slot: u32,
) -> bool {
    let placement: Ptr<DecalPlacement> = Ptr::new(p);
    let owner = e.mem.u32(p + 0x30);
    if owner != 0 {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(scratch_slot),
                crate::word_as(0u32)
            )
        );
        // The sub-object at `+0x30` of the owner has its own vtable.
        e.vcall(owner + 0x30, 0x90, &args![0u32, scratch_slot]);
        let candidate = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, scratch_slot));
        if typed_call!(
            crate::draw_f::FAMILY,
            0x0043_b300,
            crate::draw_f::helpers::is_kind_of(
                e,
                crate::word_as(OWNER_NODE_FILTER),
                crate::word_as(candidate)
            )
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(found_slot),
                    crate::word_as(candidate)
                )
            );
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(scratch_slot))
        );
    }
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, found_slot)) == 0 {
        return false;
    }
    let target = e.mem.u32(p + 0x28);
    if target == 0 {
        return true;
    }
    let holder = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(target))
    )
    .into_ret()
    .u32();
    let name = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(holder))
    )
    .into_ret()
    .u32();
    if name != 0 {
        for (prefix, length) in PROJECTED_SKIPPED_NAME_PREFIXES {
            if typed_call!(
                crate::crt::FAMILY,
                0x00ec_8a19,
                crate::crt::string::strncmp(
                    e,
                    crate::word_as(name),
                    crate::word_as(prefix),
                    crate::word_as(length)
                )
            )
            .into_ret()
            .u32()
                == 0
            {
                return true;
            }
        }
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0045_6610,
        crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(target))
    )
    .into_ret()
    .bool()
    {
        return true;
    }
    if e.vcall(target, 0x1c, &args![]).u32() != 0 {
        return projected_geometry(e, p, target);
    }
    if e.vcall(target, 0xc, &args![]).u32() == 0 {
        return true;
    }
    let mut index = 0u32;
    while index
        < typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b480,
            crate::dispatch::scene::child_count(e, crate::word_as(target))
        )
        .into_ret()
        .u32()
    {
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(target), crate::word_as(index))
        )
        .addr();
        if child != 0 {
            e.mem.set_u32(p + 0x28, child);
            let keep_going = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_2070,
                crate::cell_refs::bgsdecalmanager::bgs_decal_manager_add_projected_decal_recurse(
                    e,
                    crate::word_as(this),
                    crate::word_as(placement)
                )
            )
            .into_ret()
            .bool();
            if !keep_going && e.mem.u32(p + 0x28) != 0 {
                let skin_node = e.mem.u32(p + 0x50);
                if skin_node != 0 {
                    let list = typed_call!(
                        crate::ai::FAMILY,
                        0x0096_11e0,
                        crate::ai::actor_frame::word_at_18(e, crate::word_as(e.mem.u32(p + 0x28)))
                    )
                    .into_ret()
                    .u32();
                    if let Some(accepted) = first_accepted_child(e, list) {
                        e.vcall(accepted, 0xdc, &args![skin_node, 1u32]);
                    }
                }
                return false;
            }
        }
        index += 1;
    }
    true
}

/// The first child of `list` the geometry filter accepts.
fn first_accepted_child(e: &mut Engine, list: u32) -> Option<u32> {
    let mut index = 0u32;
    while index
        < typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b480,
            crate::dispatch::scene::child_count(e, crate::word_as(list))
        )
        .into_ret()
        .u32()
    {
        let child = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(list), crate::word_as(index))
        )
        .addr();
        if child != 0
            && typed_call!(
                crate::multibound::FAMILY,
                0x0045_bad0,
                crate::multibound::getters::is_exactly(
                    e,
                    crate::word_as(GEOMETRY_FILTER),
                    crate::word_as(child)
                )
            )
            .into_ret()
            .bool()
        {
            return Some(child);
        }
        index += 1;
    }
    None
}

/// The geometry branch of `AddProjectedDecalRecurse`: `target` answers its
/// virtual at `+0x1c` with true.
fn projected_geometry(e: &mut Engine, p: u32, target: u32) -> bool {
    let skip_count = e.mem.i32(p + 0x34);
    if skip_count > 0 {
        e.mem.set_i32(p + 0x34, skip_count - 1);
        return true;
    }
    let property = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(target), crate::word_as(3u32))
    )
    .into_ret()
    .u32();
    let geometry_data = typed_call!(
        crate::magic::FAMILY,
        0x0040_30b0,
        crate::magic::alchemy_item::addiction_item(e, crate::word_as(target))
    )
    .into_ret()
    .u32();
    if property != 0 && geometry_data != 0 {
        let outcome = e.with_stack(4, |e, second_slot| {
            let second = second_slot.addr();
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(second),
                    crate::word_as(0u32)
                )
            );
            let outcome = projected_decals(e, p, target, second);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(second))
            );
            outcome
        });
        if let Some(result) = outcome {
            return result;
        }
    }
    e.mem.i32(p + 0x34) < 0
}

/// Builds the skinned decal the placement's target gets, and the one for
/// the first geometry under `second_node`. `second` is the constructed
/// `NiPointer` slot the first temp effect is stored in. Returns `Some`
/// when the call ends early.
fn projected_decals(e: &mut Engine, p: u32, target: u32, second: u32) -> Option<bool> {
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fad0,
        crate::cell_refs::operations::ni_pointer_address_of_offset(e, crate::word_as(target))
    )
    .addr()
        != 0
    {
        let placement_target = e.mem.u32(p + 0x28);
        let list = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(placement_target))
        )
        .into_ret()
        .u32();
        let mut decal_node = first_accepted_child(e, list).unwrap_or(0);
        if decal_node == 0 {
            let memory = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0xb4u32))
            )
            .into_ret()
            .u32();
            decal_node = if memory != 0 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004e_e120,
                    crate::dispatch::decal_node::construct_from(
                        e,
                        crate::word_as(memory),
                        crate::word_as(list),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .u32()
            } else {
                0
            };
        } else {
            let count = typed_call!(
                crate::dispatch::FAMILY,
                0x0045_3470,
                crate::dispatch::scene::esize_of_children(e, crate::word_as(decal_node))
            )
            .into_ret()
            .u32();
            let maximum = typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(
                    e,
                    crate::word_as(SETTING_MAX_DECALS_PER_NODE)
                )
            )
            .into_ret()
            .u32();
            if count >= e.mem.u32(maximum) {
                return Some(true);
            }
        }
        let count = e.global::<i32>(SKINNED_DECALS_THIS_FRAME).wrapping_add(1);
        e.set_global(SKINNED_DECALS_THIS_FRAME, count);
        if setting_flag(e, SETTING_DEBUG_LOG) {
            e.call(LOG, &args![TEXT_SKINNED_FRAME_COUNT, count]);
        }
        let memory = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(0x64u32))
        )
        .into_ret()
        .u32();
        let effect = if memory != 0 {
            let lifetime = typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_0410,
                crate::cell_refs::methods::tes_query_setting_value_address_float(
                    e,
                    crate::word_as(SETTING_DECAL_LIFETIME)
                )
            )
            .into_ret()
            .f32();
            let mut words = vec![memory, e.mem.u32(p + 0x48)];
            lifetime.put(&mut words);
            words.push(p);
            words.push(target);
            for i in 0..3 {
                words.push(e.mem.u32(p + 4 * i));
            }
            for i in 0..3 {
                words.push(e.mem.u32(p + 0x0c + 4 * i));
            }
            words.push(e.mem.u32(p + 0x38));
            words.push(e.mem.u32(p + 0x44));
            words.push(e.mem.u32(p + 0x6c));
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0068_3900,
                crate::magic::geometry_decal::fn_00683900(
                    e,
                    crate::word_as(words[0]),
                    crate::word_as(words[1]),
                    crate::word_as(words[2]),
                    crate::word_as(words[3]),
                    crate::word_as(words[4]),
                    crate::word_as(words[5]),
                    crate::word_as(words[6]),
                    crate::word_as(words[7]),
                    crate::word_as(words[8]),
                    crate::word_as(words[9]),
                    crate::word_as(words[10]),
                    crate::word_as(words[11]),
                    crate::word_as(words[12]),
                    crate::word_as(words[13])
                )
            )
            .addr()
        } else {
            0
        };
        let ended = e.with_stack(4, |e, slot| {
            let effect_slot = slot.addr();
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(effect_slot),
                    crate::word_as(effect)
                )
            );
            let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, effect_slot));
            e.vcall(held, 0x8c, &args![]);
            let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, effect_slot));
            if typed_call!(
                crate::scripts::FAMILY,
                0x0059_e300,
                crate::scripts::conditions::fn_0059e300(e, crate::word_as(held))
            )
            .into_ret()
            .i32()
                <= 0
            {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_cec0,
                    crate::dispatch::refs::release_held(e, crate::word_as(effect_slot))
                );
                return true;
            }
            if e.mem.u32(p + 0x50) == 0 {
                let memory = typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_13e0,
                    crate::crt::ni_file::allocate(e, crate::word_as(0xacu32))
                )
                .into_ret()
                .u32();
                let skin_node = if memory != 0 {
                    typed_call!(
                        crate::scene::FAMILY,
                        0x00a5_ecb0,
                        crate::scene::node::node_new(
                            e,
                            crate::word_as(memory),
                            crate::word_as(0u32)
                        )
                    )
                    .addr()
                } else {
                    0
                };
                e.mem.set_u32(p + 0x50, skin_node);
                let value = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_2c60,
                    crate::cell_refs::fields::bgsdecalmanager_read_skin_node_value(e)
                );
                let skin_node = e.mem.u32(p + 0x50);
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a5_b950,
                    crate::nimain::object_net::set_name(
                        e,
                        crate::word_as(skin_node),
                        crate::word_as(value)
                    )
                );
                e.vcall(decal_node, 0xdc, &args![e.mem.u32(p + 0x50), 1u32]);
                let placed = e.global::<i32>(SKINNED_DECAL_COUNT).wrapping_add(1);
                e.set_global(SKINNED_DECAL_COUNT, placed);
                if setting_flag(e, SETTING_DEBUG_LOG) {
                    e.call(LOG, &args![TEXT_PLACING_SKIN_DECAL, placed]);
                }
            }
            let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, effect_slot));
            // 004a2636-004a2663: the 1 pushed first is AttachChild's second word (slot 0xdc,
            // `00a5ed10`, `RET 8`); the effect's slot 0x98 (its decal geometry) takes none.
            let geometry = e.vcall(held, 0x98, &args![]).u32();
            let skin_node = e.mem.u32(p + 0x50);
            e.vcall(skin_node, 0xdc, &args![geometry, 1u32]);
            let skin_node = e.mem.u32(p + 0x50);
            let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, effect_slot));
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_2c00,
                crate::dispatch::forward::ni_pointer_forward_to_member_ni_pointer_assign_2(
                    e,
                    crate::word_as(Ptr::<()>::new(held)),
                    crate::word_as(skin_node)
                )
            );
            let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, effect_slot));
            e.with_stack(4, |e, temporary| {
                let temporary = temporary.addr();
                typed_call!(
                    crate::animation::FAMILY,
                    0x0063_3c90,
                    crate::animation::queued::pointer_init(
                        e,
                        crate::word_as(temporary),
                        crate::word_as(held)
                    )
                );
                let attach_to = e.mem.u32(decal_node + 0xac);
                typed_call!(
                    crate::havok::FAMILY,
                    0x0063_1540,
                    crate::havok::unplaced_a_006::ni_pointer_list_push_front(
                        e,
                        crate::word_as(attach_to),
                        crate::word_as(temporary)
                    )
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_cec0,
                    crate::dispatch::refs::release_held(e, crate::word_as(temporary))
                );
            });
            e.with_stack(0x0c, |e, zero| {
                let zero = zero.addr();
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0043_d410,
                    crate::game_update::frame::update_data_new(
                        e,
                        crate::word_as(zero),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_9c60,
                    crate::scene::walk::update(e, crate::word_as(decal_node), crate::word_as(zero))
                );
            });
            let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, effect_slot));
            typed_call!(
                crate::ai::FAMILY,
                0x0097_3fd0,
                crate::ai::process_lists::add_temp_effect(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(held)
                )
            );
            let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, effect_slot));
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(second),
                    crate::word_as(held)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(effect_slot))
            );
            false
        });
        if ended {
            return Some(true);
        }
    }

    let second_node = e.mem.u32(p + 0x2c);
    if second_node != 0 {
        let mut geometry = 0u32;
        let mut index = 0u32;
        while index
            < typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b480,
                crate::dispatch::scene::child_count(e, crate::word_as(second_node))
            )
            .into_ret()
            .u32()
            && geometry == 0
        {
            let child = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(
                    e,
                    crate::word_as(second_node),
                    crate::word_as(index)
                )
            )
            .addr();
            if child != 0 {
                if e.vcall(child, 0x1c, &args![]).u32() != 0 {
                    geometry = child;
                } else if e.vcall(child, 0xc, &args![]).u32() != 0 {
                    let mut inner = 0u32;
                    while inner
                        < typed_call!(
                            crate::dispatch::FAMILY,
                            0x0043_b480,
                            crate::dispatch::scene::child_count(e, crate::word_as(child))
                        )
                        .into_ret()
                        .u32()
                        && geometry == 0
                    {
                        let grandchild = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0043_b4a0,
                            crate::dispatch::scene::child(
                                e,
                                crate::word_as(child),
                                crate::word_as(inner)
                            )
                        )
                        .addr();
                        if grandchild != 0 && e.vcall(grandchild, 0x1c, &args![]).u32() != 0 {
                            geometry = grandchild;
                        }
                        inner += 1;
                    }
                }
            }
            index += 1;
        }
        if geometry != 0 {
            let property = typed_call!(
                crate::cell_refs::FAMILY,
                0x00a5_9d30,
                crate::cell_refs::scenegraph::get_property(
                    e,
                    crate::word_as(geometry),
                    crate::word_as(3u32)
                )
            )
            .into_ret()
            .u32();
            let geometry_data = typed_call!(
                crate::magic::FAMILY,
                0x0040_30b0,
                crate::magic::alchemy_item::addiction_item(e, crate::word_as(geometry))
            )
            .into_ret()
            .u32();
            if property != 0 && geometry_data != 0 {
                let masked = if e.inline_helper().call(0x004a_2c20, &args![property]).bool() {
                    property
                } else {
                    0
                };
                if masked != 0 {
                    e.with_stack(4, |e, slot| {
                        let slot = slot.addr();
                        typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(slot), crate::word_as(0u32)));
                        if typed_call!(crate::cell_refs::FAMILY, 0x0043_fad0, crate::cell_refs::operations::ni_pointer_address_of_offset(e, crate::word_as(target))).addr() != 0 {
                            let memory = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0x64u32))).into_ret().u32();
                            let effect = if memory != 0 {
                                e.with_stack(0x0c, |e, direction| {
                                    let direction = direction.addr();
                                    let adjusted =
                                        typed_call!(crate::pathing::FAMILY, 0x004a_0bd0, crate::pathing::point::negated(e, crate::word_as(Ptr::<()>::new(p + 0x0c)), crate::word_as(Ptr::<()>::new(direction)))).into_ret().ptr::<()>()
                                            .addr();
                                    let lifetime = typed_call!(crate::cell_refs::FAMILY, 0x0045_0410, crate::cell_refs::methods::tes_query_setting_value_address_float(e, crate::word_as(SETTING_DECAL_LIFETIME))).into_ret().f32();
                                    let mut words = vec![memory, e.mem.u32(p + 0x48)];
                                    lifetime.put(&mut words);
                                    words.push(p);
                                    words.push(geometry);
                                    for i in 0..3 {
                                        words.push(e.mem.u32(p + 4 * i));
                                    }
                                    for i in 0..3 {
                                        words.push(e.mem.u32(adjusted + 4 * i));
                                    }
                                    1.0f32.put(&mut words);
                                    words.push(e.mem.u32(p + 0x44));
                                    words.push(e.mem.u32(p + 0x6c));
                                    engine_core::typed_call!(crate::magic::FAMILY, 0x0068_3900, crate::magic::geometry_decal::fn_00683900(e, crate::word_as(words[0]), crate::word_as(words[1]), crate::word_as(words[2]), crate::word_as(words[3]), crate::word_as(words[4]), crate::word_as(words[5]), crate::word_as(words[6]), crate::word_as(words[7]), crate::word_as(words[8]), crate::word_as(words[9]), crate::word_as(words[10]), crate::word_as(words[11]), crate::word_as(words[12]), crate::word_as(words[13]))).addr()
                                })
                            } else {
                                0
                            };
                            typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(effect)));
                            e.vcall(effect, 0x8c, &args![]);
                        }
                        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) != 0 {
                            let held =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                            typed_call!(crate::ai::FAMILY, 0x0097_3fd0, crate::ai::process_lists::add_temp_effect(e, crate::word_as(PROCESS_LISTS), crate::word_as(held)));
                        }
                        typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(slot)));
                    });
                }
            }
        }
    }
    None
}

/// Reads entry `index` of the hit array of `command`'s collector.
fn ray_hit(e: &mut Engine, command: u32, index: u32) -> u32 {
    let collector = typed_call!(
        crate::ai::FAMILY,
        0x008c_dd90,
        crate::ai::run_008caa70::word_at_a8(e, crate::word_as(command))
    )
    .into_ret()
    .u32();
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
    .into_ret()
    .u32()
}

// Typed from 004a2d50
/// Updates one `BGSDecalEmitter`: while its particle effect runs, casts a
/// ray from the effect's node (along its Z column, jittered, and lowered
/// as the effect progresses) with a decal caster, and for the first hit
/// builds a `DecalPlacement` (the hit point, the hit normal, a random size
/// from the impact data, the hit object and the impact data's colour and
/// flags) and hands it to the cell at the hit through `004a3fe0`; one
/// decal done counts `iDecalsToEmit` down.
///
/// Nothing happens while the console is up or the game state blocks
/// decals. The emitter is marked finished when the effect has no parent or
/// node, when it has no decals left or no impact data, or when the effect's
/// time (`+8`) is below its end time (`+0x10`). With the draw setting on, a
/// debug line shows the ray.
pub fn fn_004a2d50(e: &mut Engine, this: Ptr<BGSDecalEmitter>) {
    let t = this.addr();
    let console = typed_call!(
        crate::interface::FAMILY,
        0x0071_b160,
        crate::interface::menu_console::menu_console_instance(e, crate::word_as(1u32))
    )
    .addr();
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4020,
        crate::cell_refs::methods::get_offset(e, crate::word_as(console))
    )
    .into_ret()
    .bool()
        || typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4040,
            crate::cell_refs::operations::interface_manager_read_global(e)
        )
        .into_ret()
        .bool()
    {
        return;
    }
    let effect_slot = t + 0x0c;
    let effect = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, effect_slot));
    let mut ready = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect)) != 0;
    if ready {
        let effect = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, effect_slot));
        ready = typed_call!(
            crate::animation::FAMILY,
            0x0049_0e40,
            crate::animation::anim_object::idle_sequence(e, crate::word_as(effect))
        )
        .addr()
            != 0;
    }
    if !ready {
        e.set(this, BGSDecalEmitter::bFinished, true);
        return;
    }
    let impact = e.get(this, BGSDecalEmitter::pDecalImpactData).addr();
    if e.get(this, BGSDecalEmitter::iDecalsToEmit) <= 0 || impact == 0 {
        e.set(this, BGSDecalEmitter::bFinished, true);
        return;
    }
    let effect = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, effect_slot));
    let end_time = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_1b00,
        crate::havok::decal_caster::float_at_10(e, crate::word_as(effect))
    ))
    .f64();
    let effect = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, effect_slot));
    let time = typed_call!(
        crate::facegen::FAMILY,
        0x0048_8d50,
        crate::facegen::keyframe::get_time(e, crate::word_as(effect))
    )
    .into_ret()
    .f64();
    // Finished when the time is below the end time (or unordered).
    if time < end_time || time.is_nan() || end_time.is_nan() {
        e.set(this, BGSDecalEmitter::bFinished, true);
        return;
    }
    e.with_stack(0x600, |e, frame| {
        // The game's frame, addressed by the offsets below its frame
        // pointer.
        let ebp = frame.addr() + 0x5f0;
        let forward = ebp - 0x2c;
        let position = ebp - 0x38;
        let ray_end = ebp - 0x11c;
        let command = ebp - 0x100;
        let collector = ebp - 0x480;

        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, forward));
        let effect = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, effect_slot));
        let node = typed_call!(
            crate::animation::FAMILY,
            0x0049_0e40,
            crate::animation::anim_object::idle_sequence(e, crate::word_as(effect))
        )
        .addr();
        let rotation = typed_call!(
            crate::pathing::FAMILY,
            0x006a_9540,
            crate::pathing::search::at_34(e, crate::word_as(node))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::dispatch::FAMILY,
            0x0047_6930,
            crate::dispatch::math::row(
                e,
                crate::word_as(rotation),
                crate::word_as(2u32),
                crate::word_as(forward)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(Ptr::<()>::new(forward)))
        );
        let effect = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, effect_slot));
        let node = typed_call!(
            crate::animation::FAMILY,
            0x0049_0e40,
            crate::animation::anim_object::idle_sequence(e, crate::word_as(effect))
        )
        .addr();
        let translation = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(node))
        )
        .addr();
        copy_words(e, position, translation, 3);

        let size_maximum = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_40c0,
            crate::cell_refs::operations::query_offset_2(e, crate::word_as(impact))
        )
        .into_ret()
        .f32();
        let size_minimum = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_40a0,
            crate::cell_refs::operations::query_offset(e, crate::word_as(impact))
        )
        .into_ret()
        .f32();
        let size = typed_call!(
            crate::forms::FAMILY,
            0x0047_6b70,
            crate::forms::operations::random_float(
                e,
                crate::word_as(size_minimum),
                crate::word_as(size_maximum)
            )
        )
        .into_ret()
        .f32();
        let caster = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_2a70,
            crate::havok::decal_caster::cached_caster(
                e,
                crate::word_as(size),
                crate::word_as(1u32)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_33c0,
            crate::havok::decal_caster::choose_layers(
                e,
                crate::word_as(caster),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_1a10,
            crate::dispatch::forward::bgsdecalmanager_forward_collision_call(
                e,
                crate::word_as(Ptr::<()>::new(caster)),
                crate::word_as(8u32),
                crate::word_as(0u8)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_1a10,
            crate::dispatch::forward::bgsdecalmanager_forward_collision_call(
                e,
                crate::word_as(Ptr::<()>::new(caster)),
                crate::word_as(0x1du32),
                crate::word_as(0u8)
            )
        );
        let effect = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, effect_slot));
        let parent = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, effect));
        let world = if parent != 0 {
            typed_call!(
                crate::game_update::FAMILY,
                0x0045_43c0,
                crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(parent))
            )
            .into_ret()
            .u32()
        } else {
            0
        };
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3c20,
            crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(command))
        );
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

        // The ray: along the effect's Z column, jittered, lowered with the
        // effect's progress.
        let pointer = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_RAY_LENGTH))
        )
        .into_ret()
        .u32();
        let length = e.mem.f32(pointer);
        let scaled = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(forward),
                crate::word_as(ebp - 0x110),
                crate::word_as(length)
            )
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(position),
                crate::word_as(ray_end),
                crate::word_as(scaled)
            )
        );
        for axis in 0..3u32 {
            let low = e.global::<f32>(RAY_JITTER_MINIMUM);
            let high = e.global::<f32>(RAY_JITTER_MAXIMUM);
            let jitter = typed_call!(
                crate::forms::FAMILY,
                0x0047_6b70,
                crate::forms::operations::random_float(
                    e,
                    crate::word_as(low),
                    crate::word_as(high)
                )
            )
            .into_ret()
            .f32();
            let value = e.mem.f32(ray_end + 4 * axis);
            e.mem
                .set_f32(ray_end + 4 * axis, (jitter as f64 + value as f64) as f32);
        }
        let pointer = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_RAY_DROP))
        )
        .into_ret()
        .u32();
        let drop = -(e.mem.f32(pointer) as f64);
        let effect = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, effect_slot));
        let end_time = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_1b00,
            crate::havok::decal_caster::float_at_10(e, crate::word_as(effect))
        ))
        .f64();
        let effect = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, effect_slot));
        let time = typed_call!(
            crate::facegen::FAMILY,
            0x0048_8d50,
            crate::facegen::keyframe::get_time(e, crate::word_as(effect))
        )
        .into_ret()
        .f64();
        let lowered = ((x87_step(end_time) / time) * drop).single();
        let z = e.mem.f32(ray_end + 8);
        e.mem
            .set_f32(ray_end + 8, (z as f64 + lowered as f64) as f32);

        let draw = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(SETTING_DRAW_RAY))
        )
        .into_ret()
        .u32();
        if e.mem.i32(draw) > 0 {
            let end_colour = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_4430,
                crate::extra_data::records::color_new(
                    e,
                    crate::word_as(ebp - 0x144),
                    crate::word_as(0.0f32),
                    crate::word_as(1.0f32),
                    crate::word_as(1.0f32),
                    crate::word_as(1.0f32)
                )
            )
            .into_ret()
            .u32();
            let start_colour = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_4430,
                crate::extra_data::records::color_new(
                    e,
                    crate::word_as(ebp - 0x154),
                    crate::word_as(0.0f32),
                    crate::word_as(1.0f32),
                    crate::word_as(0.0f32),
                    crate::word_as(1.0f32)
                )
            )
            .into_ret()
            .u32();
            let line = typed_call!(
                crate::forms::FAMILY,
                0x004b_3890,
                crate::forms::impact_records::build_segment(
                    e,
                    crate::word_as(position),
                    crate::word_as(start_colour),
                    crate::word_as(ray_end),
                    crate::word_as(end_colour),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .u32();
            let seconds = e.global::<f32>(DEBUG_LINE_SECONDS);
            let tes = e.global::<u32>(TES_OBJECT);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8e20,
                crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                    e,
                    crate::word_as(tes),
                    crate::word_as(line),
                    crate::word_as(seconds)
                )
            );
        }

        let filter = ebp - 0x15c;
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, crate::word_as(filter), crate::word_as(0u32))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_39f0,
            crate::cell_refs::methods::bgsdecalmanager_set_mask(
                e,
                crate::word_as(Ptr::<()>::new(filter)),
                crate::word_as(0x27u32)
            )
        );
        let filter_word = e.mem.u32(filter);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f70,
            crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
                e,
                crate::word_as(command),
                crate::word_as(filter_word)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3da0,
            crate::cell_refs::decal_picks::fn_004a3da0(
                e,
                crate::word_as(command),
                crate::word_as(position)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3eb0,
            crate::cell_refs::decal_picks::fn_004a3eb0(
                e,
                crate::word_as(command),
                crate::word_as(ray_end)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a70,
            crate::cell_refs::operations::bgsdecalmanager_construct(
                e,
                crate::word_as(Ptr::<()>::new(collector))
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3fb0,
            crate::cell_refs::lifecycle::clear_p_all_collector(
                e,
                crate::word_as(command),
                crate::word_as(collector)
            )
        );
        // The result byte of the cast is not used.
        e.vcall(world, 0xc8, &args![command]);

        let collector_now = typed_call!(
            crate::ai::FAMILY,
            0x008c_dd90,
            crate::ai::run_008caa70::word_at_a8(e, crate::word_as(command))
        )
        .into_ret()
        .u32();
        let hits = typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(collector_now))
        )
        .addr();
        let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, hits))
            .into_ret()
            .i32();
        let mut placed = false;
        let mut index = 0i32;
        while !placed && index < count {
            let index_word = index as u32;
            let hit = ray_hit(e, command, index_word);
            let collidable = e.mem.u32(hit + 0x50);
            if collidable != 0 {
                // The last used shape key layer of the hit.
                let mut layer = u32::MAX;
                for key in 0..8u32 {
                    let hit = ray_hit(e, command, index_word);
                    if e.mem.u32(hit + 0x20 + key * 4) == u32::MAX {
                        break;
                    }
                    let hit = ray_hit(e, command, index_word);
                    layer = e.mem.u32(hit + 0x20 + key * 4);
                }
                let owner = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, collidable));
                let owner_count = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_3a40,
                    crate::cell_refs::methods::bgsdecalmanager_get(e, crate::word_as(owner))
                )
                .into_ret()
                .u32();
                if owner_count != 0 {
                    let _layer_object = typed_call!(
                        crate::havok::FAMILY,
                        0x00c8_4f10,
                        crate::havok::methods::bhkshape_get_slot(
                            e,
                            crate::word_as(owner_count),
                            crate::word_as(layer)
                        )
                    )
                    .into_ret()
                    .u32();
                    let impact_object = if impact != 0 {
                        typed_call!(
                            crate::multibound::FAMILY,
                            0x0067_33e0,
                            crate::multibound::getters::word_at_48(e, crate::word_as(impact))
                        )
                        .into_ret()
                        .u32()
                    } else {
                        0
                    };
                    if impact_object != 0 {
                        placed = emit_decal(
                            e,
                            ebp,
                            (command, position, ray_end),
                            (index_word, collidable),
                            (size, impact, impact_object),
                        );
                    }
                }
            }
            index += 1;
        }
        if placed {
            let remaining = e.get(this, BGSDecalEmitter::iDecalsToEmit);
            e.set(
                this,
                BGSDecalEmitter::iDecalsToEmit,
                remaining.wrapping_sub(1),
            );
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3bc0,
            crate::cell_refs::operations::bgsdecalmanager_destruct_2(
                e,
                crate::word_as(Ptr::<()>::new(collector))
            )
        );
    });
}

/// The per-hit part of the emitter update: builds the placement for the hit
/// `index` and hands it over. Returns whether a decal was placed (false
/// when the hit's object has no reference).
fn emit_decal(
    e: &mut Engine,
    ebp: u32,
    ray: (u32, u32, u32),
    hit: (u32, u32),
    decal: (f32, u32, u32),
) -> bool {
    let (command, position, ray_end) = ray;
    let (index, collidable) = hit;
    let (size, impact, impact_object) = decal;
    let difference = ebp - 0x4b8;
    let scaled = ebp - 0x4c4;
    let hit_point = ebp - 0x4d0;
    let normal = ebp - 0x4dc;
    let flags_word = ebp - 0x4e0;
    let placement = ebp - 0x570;

    let span = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(ray_end),
            crate::word_as(difference),
            crate::word_as(position)
        )
    )
    .addr();
    let entry = ray_hit(e, command, index);
    let fraction = e.mem.f32(entry + 0x10);
    let scaled_ptr = typed_call!(
        crate::pathing::FAMILY,
        0x004a_3760,
        crate::pathing::point::scaled(
            e,
            crate::word_as(Ptr::<()>::new(scaled)),
            crate::word_as(fraction),
            crate::word_as(Ptr::<()>::new(span))
        )
    )
    .into_ret()
    .ptr::<()>()
    .addr();
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(position),
            crate::word_as(hit_point),
            crate::word_as(scaled_ptr)
        )
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, normal));
    let entry = ray_hit(e, command, index);
    e.inline_helper()
        .call(
            0x004a_3970,
            &args![Ptr::<()>::new(normal), Ptr::<()>::new(entry)],
        )
        .ptr::<()>();
    let items = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b540,
        crate::dispatch::scene::handle_3d(e, crate::word_as(collidable))
    )
    .into_ret()
    .u32();
    let stored = typed_call!(
        crate::dispatch::FAMILY,
        0x008c_71b0,
        crate::dispatch::refs::store_word(e, crate::word_as(flags_word), crate::word_as(items))
    )
    .addr();
    let is_terrain = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3a20,
        crate::cell_refs::methods::bgsdecalmanager_get_shift(
            e,
            crate::word_as(Ptr::<()>::new(stored))
        )
    )
    .into_ret()
    .u32()
        == 1;
    let tes = e.global::<u32>(TES_OBJECT);
    let mut object;
    if is_terrain {
        object = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_7620,
            crate::cell_refs::tes::fn_00457620(e, crate::word_as(tes), crate::word_as(hit_point))
        )
        .into_ret()
        .u32();
        if object != 0
            && typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(object))
            )
            .into_ret()
            .u32()
                != 0
        {
            object = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(object))
            )
            .into_ret()
            .u32();
        }
    } else {
        object = typed_call!(
            crate::havok::FAMILY,
            0x00c7_fa90,
            crate::havok::world::scene_object_of(e, crate::word_as(collidable))
        )
        .into_ret()
        .u32();
    }
    let reference = typed_call!(
        crate::scene::FAMILY,
        0x0056_f930,
        crate::scene::helpers::reference_for_3d(e, crate::word_as(object))
    )
    .into_ret()
    .u32();
    if !is_terrain
        && (reference == 0
            || !typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_1060,
                crate::cell_refs::bgsdecalmanager::fn_004a1060(
                    e,
                    crate::word_as(Ptr::<()>::new(reference)),
                    crate::word_as(1)
                )
            )
            .into_ret()
            .bool())
    {
        return false;
    }
    let (x, y, z) = (
        e.mem.u32(hit_point),
        e.mem.u32(hit_point + 4),
        e.mem.u32(hit_point + 8),
    );
    let cell = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_19d0,
        crate::cell_refs::tes_rest::fn_004519d0(
            e,
            crate::word_as(tes),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z)
        )
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_37b0,
        crate::cell_refs::bgsdecalmanager::fn_004a37b0(
            e,
            crate::word_as(Ptr::<()>::new(placement))
        )
    )
    .into_ret()
    .ptr();
    copy_words(e, placement, hit_point, 3);
    copy_words(e, placement + 0x0c, normal, 3);
    e.mem.set_f32(placement + 0x38, size);
    e.mem.set_f32(placement + 0x3c, size);
    let value_40 = e.global::<f32>(EMITTER_VALUE_40);
    e.mem.set_f32(placement + 0x40, value_40);
    let scale = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4240,
        crate::cell_refs::operations::query_elapsed_time_owner(e)
    )
    .into_ret()
    .f32();
    e.mem.set_f32(placement + 0x44, scale);
    let maximum = e.global::<f32>(EMITTER_RANDOM_MAXIMUM);
    let random = typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(e, crate::word_as(0.0f32), crate::word_as(maximum))
    )
    .into_ret()
    .f32();
    let rounded = typed_call!(
        crate::crt::FAMILY,
        0x0040_6cc0,
        crate::crt::game_wrappers::floor_float_copy(e, crate::word_as(random))
    )
    .into_ret()
    .f32();
    let byte = typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, rounded as f64)
    )
    .into_ret()
    .u32() as u8;
    e.mem.set_u8(placement + 0x70, byte);
    e.mem.set_u32(placement + 0x28, object);
    e.mem.set_u32(placement + 0x30, impact_object);
    let byte_73 = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4100,
        crate::cell_refs::operations::test_offset(e, crate::word_as(impact))
    )
    .into_ret()
    .u8();
    e.mem.set_u8(placement + 0x73, byte_73);
    let float_4c = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_41c0,
        crate::cell_refs::operations::virtual_actor_path_handler_query_offset(
            e,
            crate::word_as(impact)
        )
    )
    .into_ret()
    .f32();
    e.mem.set_f32(placement + 0x4c, float_4c);
    let byte_76 = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_41e0,
        crate::cell_refs::operations::query_offset_3(e, crate::word_as(impact))
    )
    .into_ret()
    .u8();
    e.mem.set_u8(placement + 0x76, byte_76);
    let byte_74 = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4180,
        crate::cell_refs::operations::test_offset_3(e, crate::word_as(impact))
    )
    .into_ret()
    .u8();
    e.mem.set_u8(placement + 0x74, byte_74);
    let byte_75 = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4140,
        crate::cell_refs::operations::test_offset_2(e, crate::word_as(impact))
    )
    .into_ret()
    .u8();
    e.mem.set_u8(placement + 0x75, byte_75);
    let float_54 = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_40e0,
        crate::cell_refs::operations::tes_actor_base_data_query_offset(e, crate::word_as(impact))
    )
    .into_ret()
    .f32();
    e.mem.set_f32(placement + 0x54, float_54);
    let float_58 = typed_call!(
        crate::ai::FAMILY,
        0x009a_9350,
        crate::ai::combat_utilities::sectors::float_at_38(e, crate::word_as(impact))
    )
    .into_ret()
    .f32();
    e.mem.set_f32(placement + 0x58, float_58);
    let float_5c = typed_call!(
        crate::forms::FAMILY,
        0x0059_8040,
        crate::forms::media::level_float(e, crate::word_as(impact))
    )
    .into_ret()
    .f32();
    e.mem.set_f32(placement + 0x5c, float_5c);
    // The packed colour: blue, green and red bytes become x, y and z.
    let colour_scale = e.global::<f64>(COLOUR_SCALE);
    let packed = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4220,
        crate::cell_refs::operations::bgs_save_form_buffer_get_form(e, crate::word_as(impact))
    )
    .into_ret()
    .u32();
    let red = ((((packed >> 16) & 0xff) as f64) / colour_scale) as f32;
    let packed = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4220,
        crate::cell_refs::operations::bgs_save_form_buffer_get_form(e, crate::word_as(impact))
    )
    .into_ret()
    .u32();
    let green = (((((packed & 0xffff) as i32) >> 8) & 0xff) as f64 / colour_scale) as f32;
    let packed = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4220,
        crate::cell_refs::operations::bgs_save_form_buffer_get_form(e, crate::word_as(impact))
    )
    .into_ret()
    .u32();
    let blue = (((packed & 0xff) as f64) / colour_scale) as f32;
    let point = ebp - 0x594;
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, point, blue, green, red)
    );
    copy_words(e, placement + 0x60, point, 3);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3fe0,
        crate::cell_refs::methods::bgs_decal_emitter_update_decal_manager_instance(
            e,
            crate::word_as(cell),
            crate::word_as(placement),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
    true
}

// Typed from 004a37b0
/// `DecalPlacement` constructor: empty vectors at `+0`, `+0xc` and `+0x18`
/// (then each set to the global point `0x011f426c`), a zero point at
/// `+0x60` (then set to (1, 1, 1)), and the defaults of the other fields.
/// Returns `this`.
pub fn fn_004a37b0(e: &mut Engine, this: Ptr<DecalPlacement>) -> Ptr<DecalPlacement> {
    let t = this.addr();
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, t));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, t + 0x0c));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, t + 0x18));
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, t + 0x60, 0.0f32, 0.0f32, 0.0f32)
    );
    for offset in [0u32, 0x0c, 0x18] {
        copy_words(e, t + offset, DEFAULT_POINT, 3);
    }
    for offset in [0x24u32, 0x28, 0x2c, 0x30] {
        e.mem.set_u32(t + offset, 0);
    }
    e.mem.set_u32(t + 0x34, 0xffff_ffff);
    for offset in [0x38u32, 0x3c, 0x40, 0x44] {
        e.mem.set_f32(t + offset, 0.0);
    }
    e.mem.set_u8(t + 0x70, 0);
    e.mem.set_u8(t + 0x71, 0);
    e.mem.set_u8(t + 0x72, 1);
    e.mem.set_u32(t + 0x48, 0);
    e.mem.set_u8(t + 0x73, 0);
    e.mem.set_f32(t + 0x4c, 0.0);
    e.mem.set_u8(t + 0x76, 0);
    e.mem.set_u32(t + 0x50, 0);
    e.mem.set_u8(t + 0x74, 1);
    e.mem.set_u8(t + 0x75, 0);
    copy_words(e, t + 0x54, PLACEMENT_DEFAULT_54, 1);
    copy_words(e, t + 0x58, PLACEMENT_DEFAULT_58, 1);
    copy_words(e, t + 0x5c, PLACEMENT_DEFAULT_5C, 1);
    e.with_stack(0x0c, |e, temporary| {
        let temporary = temporary.addr();
        let ones = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, temporary, 1.0f32, 1.0f32, 1.0f32)
        );
        copy_words(e, t + 0x60, ones, 3);
    });
    e.mem.set_u8(t + 0x77, 0);
    e.mem.set_u8(t + 0x78, 0);
    e.mem.set_u8(t + 0x79, 0);
    e.mem.set_u32(t + 0x6c, 0);
    this
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x004a_0030,
            bgs_decal_manager_update_simple_decals(Ptr<BGSDecalManager>)
        ),
        entry!(0x004a_03f0, fn_004a03f0(Ptr<BGSDecalManager>)),
        entry!(
            0x004a_04c0,
            bgs_decal_manager_issue_decal_occlusion_query(Ptr<BGSDecalManager>, Ptr)
        ),
        entry!(0x004a_0c90, fn_004a0c90(Ptr, f32)),
        entry!(0x004a_1060, fn_004a1060(Ptr, u32) -> bool),
        entry!(
            0x004a_10d0,
            bgs_decal_manager_add_decal(Ptr<BGSDecalManager>, Ptr<DecalPlacement>, u32, bool)
        ),
        entry!(0x004a_19d0, fn_004a19d0(Ptr) -> bool),
        entry!(
            0x004a_1a70,
            bgs_decal_manager_add_geometry_decal_recurse(
                Ptr<BGSDecalManager>,
                Ptr<DecalPlacement>,
            ) -> bool
        ),
        entry!(0x004a_1f90, fn_004a1f90(Ptr, Ptr, Ptr) -> Ptr),
        entry!(
            0x004a_2070,
            bgs_decal_manager_add_projected_decal_recurse(
                Ptr<BGSDecalManager>,
                Ptr<DecalPlacement>,
            ) -> bool
        ),
        entry!(0x004a_2d50, fn_004a2d50(Ptr<BGSDecalEmitter>)),
        entry!(
            0x004a_37b0,
            fn_004a37b0(Ptr<DecalPlacement>) -> Ptr<DecalPlacement>
        ),
    ]
}
